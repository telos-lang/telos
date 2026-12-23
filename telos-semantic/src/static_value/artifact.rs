//! Semantic-owned static-value graph relocation (`PERF003.C2.P7.T6`).
//!
//! Import reconstructs every canonical value through the ordinary validated
//! factories in dependency order, so a loaded store has fresh lineage and
//! participates in normal interning. Wire validation is owned by the artifact
//! crate; declaration/type resolution is supplied by the loader.

use crate::data_semantics::{DataInfo, DataSemanticTable};
use crate::enum_semantics::{EnumSemanticTable, VariantInfo};
use crate::field_key::FieldKey;
use crate::identity::{DeclarationId, VariantId};
use crate::metadata::stable_identity::{
    StableIdentityContext, to_stable_callable_with_context, to_stable_declaration_with_context, to_stable_module_with_context, to_stable_variant_with_context,
};
use crate::static_value::store::{
    FrozenStaticValuePrefix, StaticDataValue, StaticDataValueId, StaticFloat, StaticPackBacking, StaticPackBackingId, StaticPackData, StaticPackId,
    StaticRecordField, StaticRecordId, StaticSequenceData, StaticSequenceFamily, StaticSequenceId, StaticStringId, StaticSymbolId, StaticTupleBacking,
    StaticTupleBackingId, StaticTupleId, StaticValueData, StaticValueId, StaticValueRef, StaticValueStore, StaticValueStoreError, StaticValueStoreId,
    StaticVariantValue, StaticVariantValueId,
};
use crate::types::id::TypeId;
use crate::types::store::artifact::{TypeExportContext, TypeRelocation};
use std::collections::{BTreeMap, BTreeSet};
use telos_compiler_artifact::semantic::static_value::*;
use telos_compiler_artifact::semantic::type_store::ArtifactTypeId;
use telos_compiler_artifact::semantic::type_store::{CanonicalTypeRootKey, FieldKeyV1};
use telos_compiler_artifact::{ArtifactError, ValidationError, ValidationLimits};
use telos_type_meta::allocation::AllocationBudget;
use telos_type_meta::identity::{StableCallableRef, StableDeclarationRef, StableModuleRef, StableVariantRef};

/// Relocation from artifact-local static identities into one fresh store lineage.
#[derive(Clone, Debug)]
pub struct StaticRelocation {
    store_id: StaticValueStoreId,
    values: Box<[StaticValueRef]>,
    symbols: Box<[StaticSymbolId]>,
}

/// Borrowed structural contracts authenticated by already-loaded artifacts.
///
/// Static-value artifact import consults the current artifact's local
/// structural tables first, then this lookup for values whose canonical owner
/// belongs to an admitted dependency. Implementations must resolve exact
/// semantic identities and must not synthesize contracts from names or wire
/// shapes.
pub trait StaticValueContractLookup {
    /// Exact authenticated runtime-class authority for TestCarrier import.
    /// A missing or type-only owner cannot authorize a test witness.
    fn runtime_test_nominal(&self, _owner: &DeclarationId) -> bool {
        false
    }

    /// Returns the authenticated contract for an exact data declaration.
    fn data_info(&self, owner: &DeclarationId) -> Option<&DataInfo>;

    /// Returns the authenticated contract for an exact enum variant.
    fn variant_info(&self, variant: &VariantId) -> Option<&VariantInfo>;

    /// Declaration-level capability of an authenticated borrowed enum owner.
    /// Missing authority is not evidence that a static value is admissible.
    fn enum_static_capability(&self, _owner: &DeclarationId) -> Option<crate::algebraic_semantics::AlgebraicStaticCapability> {
        None
    }
}

/// Empty external contract authority used by standalone/local-only import APIs.
#[derive(Clone, Copy, Debug, Default)]
pub struct EmptyStaticValueContractLookup;

impl StaticValueContractLookup for EmptyStaticValueContractLookup {
    fn data_info(&self, _owner: &DeclarationId) -> Option<&DataInfo> {
        None
    }

    fn variant_info(&self, _variant: &VariantId) -> Option<&VariantInfo> {
        None
    }
}

fn require_static_enum_owner(
    enums: &EnumSemanticTable,
    upstream: &dyn StaticValueContractLookup,
    owner: &DeclarationId,
) -> Result<crate::algebraic_semantics::AlgebraicStaticCapability, ArtifactError> {
    let capability = enums
        .enum_info(owner)
        .map(|info| info.static_capability)
        .or_else(|| upstream.enum_static_capability(owner))
        .ok_or_else(|| referential("static variant owner has no loaded static capability"))?;
    if !capability.is_static_capable() {
        return Err(referential("runtime-only variant owner cannot authorize a static value"));
    }
    Ok(capability)
}

impl StaticRelocation {
    /// Returns the relocated reference for one artifact value identity.
    pub fn value(&self, id: ArtifactStaticValueId) -> Result<StaticValueRef, ArtifactError> {
        self.values
            .get(id.0 as usize)
            .copied()
            .ok_or_else(|| referential(format!("unrelocated static value {}", id.0)))
    }

    /// Returns the relocated symbol identity for one artifact symbol identity.
    pub fn symbol(&self, id: ArtifactStaticSymbolId) -> Result<StaticSymbolId, ArtifactError> {
        self.symbols
            .get(id.0 as usize)
            .copied()
            .ok_or_else(|| referential(format!("unrelocated static symbol {}", id.0)))
    }

    /// Fails when used against a foreign store lineage.
    pub fn verify_store(&self, store: &StaticValueStore) -> Result<(), ArtifactError> {
        if self.store_id != store.id() {
            return Err(referential("static relocation belongs to a different store lineage"));
        }
        Ok(())
    }
}

/// The type-graph identities a static-value projection refers to.
///
/// A world value graph maps types through the shared [`TypeExportContext`]; a type
/// graph's paired value graph maps them through the type graph being closed.
pub(crate) trait StaticTypeExport {
    /// The artifact identity of an exported type.
    fn export_type(&self, ty: TypeId) -> Result<ArtifactTypeId, ArtifactError>;
    /// The stable owner authority for declaration and variant references.
    fn export_identity(&self) -> StableIdentityContext<'_>;
}

impl StaticTypeExport for TypeExportContext<'_> {
    fn export_type(&self, ty: TypeId) -> Result<ArtifactTypeId, ArtifactError> {
        self.ty(ty)
    }

    fn export_identity(&self) -> StableIdentityContext<'_> {
        *self.identity_context()
    }
}

/// Guarded export context for projecting static values into a portable graph.
#[derive(Debug)]
pub struct StaticExportContext {
    store_id: StaticValueStoreId,
    closed: bool,
    roots: BTreeMap<CanonicalTypeRootKey, StaticValueRef>,
    value_ids: BTreeMap<StaticValueId, ArtifactStaticValueId>,
    string_ids: BTreeMap<StaticStringId, ArtifactStaticStringId>,
    symbol_ids: BTreeMap<StaticSymbolId, ArtifactStaticSymbolId>,
    tuple_ids: BTreeMap<StaticTupleId, ArtifactStaticTupleId>,
    sequence_ids: BTreeMap<StaticSequenceId, ArtifactStaticSequenceId>,
    record_ids: BTreeMap<StaticRecordId, ArtifactStaticRecordId>,
    data_ids: BTreeMap<StaticDataValueId, ArtifactStaticDataId>,
    variant_ids: BTreeMap<StaticVariantValueId, ArtifactStaticVariantId>,
    pack_backing_ids: BTreeMap<StaticPackBackingId, ArtifactStaticPackBackingId>,
    pack_ids: BTreeMap<StaticPackId, ArtifactStaticPackId>,
    value_order: Vec<StaticValueId>,
    string_order: Vec<StaticStringId>,
    symbol_order: Vec<StaticSymbolId>,
    tuple_order: Vec<StaticTupleId>,
    sequence_order: Vec<StaticSequenceId>,
    record_order: Vec<StaticRecordId>,
    data_order: Vec<StaticDataValueId>,
    variant_order: Vec<StaticVariantValueId>,
    pack_backing_order: Vec<StaticPackBackingId>,
    pack_order: Vec<StaticPackId>,
}

impl StaticExportContext {
    pub fn new(store: &StaticValueStore) -> Self {
        Self {
            store_id: store.id(),
            closed: false,
            roots: BTreeMap::new(),
            value_ids: BTreeMap::new(),
            string_ids: BTreeMap::new(),
            symbol_ids: BTreeMap::new(),
            tuple_ids: BTreeMap::new(),
            sequence_ids: BTreeMap::new(),
            record_ids: BTreeMap::new(),
            data_ids: BTreeMap::new(),
            variant_ids: BTreeMap::new(),
            pack_backing_ids: BTreeMap::new(),
            pack_ids: BTreeMap::new(),
            value_order: Vec::new(),
            string_order: Vec::new(),
            symbol_order: Vec::new(),
            tuple_order: Vec::new(),
            sequence_order: Vec::new(),
            record_order: Vec::new(),
            data_order: Vec::new(),
            variant_order: Vec::new(),
            pack_backing_order: Vec::new(),
            pack_order: Vec::new(),
        }
    }

    pub fn expected_lineage(&self) -> StaticValueStoreId {
        self.store_id
    }

    pub fn verify_store(&self, store: &StaticValueStore) -> Result<(), ArtifactError> {
        if self.store_id != store.id() {
            return Err(referential("foreign static value store lineage"));
        }
        Ok(())
    }

    pub fn register_root(&mut self, key: CanonicalTypeRootKey, reference: StaticValueRef) -> Result<(), ArtifactError> {
        if self.store_id != reference.store_id() {
            return Err(referential("registered static root belongs to foreign store lineage"));
        }
        if self.closed {
            return Err(referential("static export graph is already closed"));
        }
        if self.roots.get(&key).is_some_and(|previous| *previous != reference) {
            return Err(referential("conflicting stable static root"));
        }
        self.roots.insert(key, reference);
        Ok(())
    }

    /// Register result and embedded type references from reachable static values
    /// before the shared type graph closes.
    pub fn register_type_roots(&self, store: &StaticValueStore, types: &mut TypeExportContext<'_>, limits: &ValidationLimits) -> Result<(), ArtifactError> {
        self.verify_store(store)?;
        fn visit(
            store: &StaticValueStore,
            value: StaticValueRef,
            key: &CanonicalTypeRootKey,
            ordinal: &mut u32,
            types: &mut TypeExportContext<'_>,
            active: &mut BTreeSet<StaticValueId>,
            depth: usize,
            limits: &ValidationLimits,
        ) -> Result<(), ArtifactError> {
            if depth > limits.max_recursion_depth || !active.insert(value.value_id()) {
                return Err(referential("cyclic or too deep static root"));
            }
            let data = store.get_value(value.value_id()).ok_or_else(|| referential("unknown static root"))?;
            let mut children = Vec::new();
            let mut type_roots = [None, None];
            match data {
                StaticValueData::Type(ty) | StaticValueData::TestCarrier(ty) => type_roots[0] = Some(*ty),
                StaticValueData::Tuple(id) => {
                    children.extend(store.tuple_positionals(*id).map_err(store_error)?.iter().copied());
                    children.extend(store.tuple_labeled_values(*id).map_err(store_error)?.iter().copied());
                }
                StaticValueData::Sequence(id) => {
                    let s = store.get_sequence(*id).map_err(store_error)?;
                    children.extend(s.elements().iter().copied());
                    type_roots[0] = Some(s.result_type());
                }
                StaticValueData::Record(id) => {
                    children.extend(store.get_record(*id).map_err(store_error)?.iter().map(|f| f.value));
                }
                StaticValueData::Data(id) => {
                    let d = store.get_data(*id).map_err(store_error)?;
                    children.extend(d.components.iter().map(|(_, v)| *v));
                    type_roots[0] = Some(d.result_type);
                }
                StaticValueData::Variant(id) => {
                    let v = store.get_variant(*id).map_err(store_error)?;
                    children.extend(v.fields.iter().map(|(_, v)| *v));
                    type_roots[0] = Some(v.result_type);
                }
                StaticValueData::Pack(id) => {
                    let (_, backing) = store.get_pack(*id).map_err(store_error)?;
                    children.extend(backing.positionals.iter().copied());
                    children.extend(backing.labeled_values.iter().copied());
                }
                StaticValueData::BoundFamily(family) => {
                    children.push(family.receiver);
                    type_roots = [Some(family.receiver_type), Some(family.family_type)];
                }
                StaticValueData::LayoutSlot(id) => {
                    let slot = store.get_layout_slot(*id).map_err(store_error)?;
                    type_roots[0] = Some(slot.result_type);
                }
                StaticValueData::Unit
                | StaticValueData::Bool(_)
                | StaticValueData::Char(_)
                | StaticValueData::Int(_)
                | StaticValueData::Float(_)
                | StaticValueData::Range(_)
                | StaticValueData::String(_)
                | StaticValueData::Symbol(_)
                | StaticValueData::SelectorPattern(_) => {}
            }
            for ty in type_roots.into_iter().flatten() {
                let mut key = key.clone();
                key.family_tag = telos_compiler_artifact::semantic::type_store::CanonicalRootFamilyTag::StaticValue;
                key.product_subkey = *ordinal;
                *ordinal = ordinal.checked_add(1).ok_or_else(|| referential("static type root ordinal overflow"))?;
                types.register_type_root(types.expected_lineage(), key, ty)?;
            }
            for child in children {
                visit(store, child, key, ordinal, types, active, depth + 1, limits)?;
            }
            active.remove(&value.value_id());
            Ok(())
        }
        // Nested type roots share the `StaticValue` family and owner with the
        // per-constant roots allocated densely from zero, so they number from a
        // disjoint upper range instead of colliding with those subkeys.
        const NESTED_TYPE_ROOT_BASE: u32 = 1 << 31;
        let mut ordinals = BTreeMap::new();
        for (key, &value) in &self.roots {
            let ordinal = ordinals.entry(key.owner.clone()).or_insert(NESTED_TYPE_ROOT_BASE);
            visit(store, value, key, ordinal, types, &mut BTreeSet::new(), 0, limits)?;
        }
        Ok(())
    }

    pub fn close_graph(&mut self, store: &StaticValueStore, type_export: &TypeExportContext<'_>, limits: &ValidationLimits) -> Result<(), ArtifactError> {
        let roots: Vec<StaticValueId> = self.roots.values().map(|r| r.value_id()).collect();
        self.close_graph_with(store, &roots, type_export, limits)
    }

    /// Closes a type graph's paired value graph over the values its types mention (P2 §5.1).
    /// `roots` come from the type walk, so the graph needs no stable root keys.
    pub(crate) fn close_paired_graph(
        &mut self,
        store: &StaticValueStore,
        roots: &[StaticValueId],
        type_export: &dyn StaticTypeExport,
        limits: &ValidationLimits,
    ) -> Result<(), ArtifactError> {
        self.close_graph_with(store, roots, type_export, limits)
    }

    fn close_graph_with(
        &mut self,
        store: &StaticValueStore,
        roots: &[StaticValueId],
        type_export: &dyn StaticTypeExport,
        limits: &ValidationLimits,
    ) -> Result<(), ArtifactError> {
        self.verify_store(store)?;
        if self.closed {
            return Err(referential("static export graph is already closed"));
        }

        struct Walker<'borrow> {
            store: &'borrow StaticValueStore,
            type_export: &'borrow dyn StaticTypeExport,
            limits: &'borrow ValidationLimits,
            seen: BTreeSet<StaticValueId>,
            context: &'borrow mut StaticExportContext,
        }

        impl Walker<'_> {
            fn walk(&mut self, val_id: StaticValueId, depth: usize) -> Result<(), ArtifactError> {
                if depth > self.limits.max_recursion_depth {
                    return Err(referential("static value graph recursion limit exceeded"));
                }
                if self.context.value_ids.contains_key(&val_id) {
                    return Ok(());
                }
                if !self.seen.insert(val_id) {
                    return Err(referential("cycle detected in static value graph"));
                }
                let data = self
                    .store
                    .get_value(val_id)
                    .ok_or_else(|| referential(format!("unknown static value id {}", val_id.raw())))?;

                match data {
                    StaticValueData::Range(_) => {}
                    StaticValueData::Unit | StaticValueData::Bool(_) | StaticValueData::Char(_) | StaticValueData::Int(_) | StaticValueData::Float(_) => {}
                    StaticValueData::String(sid) => {
                        if !self.context.string_ids.contains_key(sid) {
                            let wid = ArtifactStaticStringId(self.context.string_order.len() as u32);
                            self.context.string_ids.insert(*sid, wid);
                            self.context.string_order.push(*sid);
                        }
                    }
                    StaticValueData::Symbol(sym) => {
                        if !self.context.symbol_ids.contains_key(sym) {
                            let wid = ArtifactStaticSymbolId(self.context.symbol_order.len() as u32);
                            self.context.symbol_ids.insert(*sym, wid);
                            self.context.symbol_order.push(*sym);
                        }
                    }
                    StaticValueData::SelectorPattern(_) => {}
                    StaticValueData::Type(ty) | StaticValueData::TestCarrier(ty) => {
                        self.type_export.export_type(*ty)?;
                    }
                    StaticValueData::Tuple(tid) => {
                        let positionals = self.store.tuple_positionals(*tid).map_err(store_error)?.to_vec();
                        let labels = self.store.tuple_labels(*tid).map_err(store_error)?.to_vec();
                        let labeled_values = self.store.tuple_labeled_values(*tid).map_err(store_error)?.to_vec();
                        for child in positionals.iter().chain(labeled_values.iter()) {
                            self.walk(child.value_id(), depth + 1)?;
                        }
                        for label in labels {
                            if !self.context.symbol_ids.contains_key(&label) {
                                let wid = ArtifactStaticSymbolId(self.context.symbol_order.len() as u32);
                                self.context.symbol_ids.insert(label, wid);
                                self.context.symbol_order.push(label);
                            }
                        }
                        if !self.context.tuple_ids.contains_key(tid) {
                            let wid = ArtifactStaticTupleId(self.context.tuple_order.len() as u32);
                            self.context.tuple_ids.insert(*tid, wid);
                            self.context.tuple_order.push(*tid);
                        }
                    }
                    StaticValueData::Sequence(sid) => {
                        let seq = self.store.get_sequence(*sid).map_err(store_error)?;
                        self.type_export.export_type(seq.result_type())?;
                        for child in seq.elements().iter() {
                            self.walk(child.value_id(), depth + 1)?;
                        }
                        if !self.context.sequence_ids.contains_key(sid) {
                            let wid = ArtifactStaticSequenceId(self.context.sequence_order.len() as u32);
                            self.context.sequence_ids.insert(*sid, wid);
                            self.context.sequence_order.push(*sid);
                        }
                    }
                    StaticValueData::Record(rid) => {
                        let rec = self.store.get_record(*rid).map_err(store_error)?;
                        for field in rec.iter() {
                            self.walk(field.value.value_id(), depth + 1)?;
                        }
                        if !self.context.record_ids.contains_key(rid) {
                            let wid = ArtifactStaticRecordId(self.context.record_order.len() as u32);
                            self.context.record_ids.insert(*rid, wid);
                            self.context.record_order.push(*rid);
                        }
                    }
                    StaticValueData::Data(did) => {
                        let data_val = self.store.get_data(*did).map_err(store_error)?;
                        self.type_export.export_type(data_val.result_type)?;
                        for (_, child) in data_val.components.iter() {
                            self.walk(child.value_id(), depth + 1)?;
                        }
                        if !self.context.data_ids.contains_key(did) {
                            let wid = ArtifactStaticDataId(self.context.data_order.len() as u32);
                            self.context.data_ids.insert(*did, wid);
                            self.context.data_order.push(*did);
                        }
                    }
                    StaticValueData::Variant(vid) => {
                        let var_val = self.store.get_variant(*vid).map_err(store_error)?;
                        self.type_export.export_type(var_val.result_type)?;
                        for (_, child) in var_val.fields.iter() {
                            self.walk(child.value_id(), depth + 1)?;
                        }
                        if !self.context.variant_ids.contains_key(vid) {
                            let wid = ArtifactStaticVariantId(self.context.variant_order.len() as u32);
                            self.context.variant_ids.insert(*vid, wid);
                            self.context.variant_order.push(*vid);
                        }
                    }
                    StaticValueData::Pack(pid) => {
                        let (pack_data, backing) = self.store.get_pack(*pid).map_err(store_error)?;
                        for p in backing.positionals.iter() {
                            self.walk(p.value_id(), depth + 1)?;
                        }
                        for l in backing.labels.iter() {
                            if !self.context.symbol_ids.contains_key(l) {
                                let wid = ArtifactStaticSymbolId(self.context.symbol_order.len() as u32);
                                self.context.symbol_ids.insert(*l, wid);
                                self.context.symbol_order.push(*l);
                            }
                        }
                        for lv in backing.labeled_values.iter() {
                            self.walk(lv.value_id(), depth + 1)?;
                        }
                        if !self.context.pack_backing_ids.contains_key(&pack_data.backing) {
                            let wid = ArtifactStaticPackBackingId(self.context.pack_backing_order.len() as u32);
                            self.context.pack_backing_ids.insert(pack_data.backing, wid);
                            self.context.pack_backing_order.push(pack_data.backing);
                        }
                        if !self.context.pack_ids.contains_key(pid) {
                            let wid = ArtifactStaticPackId(self.context.pack_order.len() as u32);
                            self.context.pack_ids.insert(*pid, wid);
                            self.context.pack_order.push(*pid);
                        }
                    }
                    StaticValueData::BoundFamily(family) => {
                        self.type_export.export_type(family.receiver_type)?;
                        self.type_export.export_type(family.family_type)?;
                        self.walk(family.receiver.value_id(), depth + 1)?;
                    }
                    StaticValueData::LayoutSlot(_) => {
                        return Err(referential("layout slot handles cannot be encoded in V1 static value artifacts"));
                    }
                }
                self.seen.remove(&val_id);
                let wid = ArtifactStaticValueId(self.context.value_order.len() as u32);
                self.context.value_ids.insert(val_id, wid);
                self.context.value_order.push(val_id);
                Ok(())
            }
        }

        let mut walker = Walker {
            store,
            type_export,
            limits,
            seen: BTreeSet::new(),
            context: self,
        };

        for &root in roots {
            walker.walk(root, 0)?;
        }

        self.closed = true;
        Ok(())
    }

    pub fn value(&self, reference: StaticValueRef) -> Result<ArtifactStaticValueId, ArtifactError> {
        if reference.store_id() != self.store_id {
            return Err(referential("static value reference belongs to foreign store lineage"));
        }
        self.value_ids
            .get(&reference.value_id())
            .copied()
            .ok_or_else(|| referential(format!("unregistered static value reference {}", reference.value_id().raw())))
    }

    /// The artifact identity of a value in this context's own store.
    pub(crate) fn value_id(&self, value: StaticValueId) -> Result<ArtifactStaticValueId, ArtifactError> {
        self.value_ids
            .get(&value)
            .copied()
            .ok_or_else(|| referential(format!("unregistered paired static value {}", value.raw())))
    }

    pub fn symbol(&self, symbol: StaticSymbolId) -> Result<ArtifactStaticSymbolId, ArtifactError> {
        self.symbol_ids
            .get(&symbol)
            .copied()
            .ok_or_else(|| referential(format!("unregistered static symbol reference {}", symbol.raw())))
    }

    pub fn project_graph(
        &self,
        store: &StaticValueStore,
        type_export: &TypeExportContext<'_>,
        limits: &ValidationLimits,
    ) -> Result<StaticValueGraphV1, ArtifactError> {
        self.project_graph_with(store, type_export, limits)
    }

    /// Projects a closed graph whose type references go through `type_export`.
    pub(crate) fn project_graph_with(
        &self,
        store: &StaticValueStore,
        type_export: &dyn StaticTypeExport,
        limits: &ValidationLimits,
    ) -> Result<StaticValueGraphV1, ArtifactError> {
        self.verify_store(store)?;
        if !self.closed {
            return Err(referential("static export graph is not closed"));
        }

        let strings: Vec<String> = self
            .string_order
            .iter()
            .map(|sid| {
                store
                    .get_string(*sid)
                    .map(|s| s.to_string())
                    .ok_or_else(|| referential("unknown static string"))
            })
            .collect::<Result<_, _>>()?;

        let symbols: Vec<String> = self
            .symbol_order
            .iter()
            .map(|sym| {
                store
                    .get_symbol(*sym)
                    .map(|s| s.to_string())
                    .ok_or_else(|| referential("unknown static symbol"))
            })
            .collect::<Result<_, _>>()?;

        let mut tuples = Vec::<Vec<ArtifactStaticValueId>>::with_capacity(self.tuple_order.len());
        let mut tuple_lanes = Vec::<StaticTupleLaneV1>::new();
        for (ordinal, tid) in self.tuple_order.iter().enumerate() {
            let positionals = store.tuple_positionals(*tid).map_err(store_error)?;
            let labels = store.tuple_labels(*tid).map_err(store_error)?;
            let labeled_values = store.tuple_labeled_values(*tid).map_err(store_error)?;
            let mut flattened = Vec::with_capacity(positionals.len() + labeled_values.len());
            for value in positionals.iter().chain(labeled_values.iter()) {
                flattened.push(self.value(*value)?);
            }
            if !labels.is_empty() {
                tuple_lanes.push(StaticTupleLaneV1 {
                    tuple: ArtifactStaticTupleId(ordinal as u32),
                    positional_len: u32::try_from(positionals.len()).map_err(|_| referential("static Tuple positional extent exceeds artifact range"))?,
                    labels: labels.iter().map(|label| self.symbol(*label)).collect::<Result<Vec<_>, _>>()?,
                });
            }
            tuples.push(flattened);
        }

        let sequences: Vec<StaticSequenceV1> = self
            .sequence_order
            .iter()
            .map(|sid| {
                let seq = store.get_sequence(*sid).map_err(store_error)?;
                let family = match seq.family() {
                    StaticSequenceFamily::Array => SequenceFamilyV1::Array,
                    StaticSequenceFamily::Vector => SequenceFamilyV1::Vector,
                };
                let result_type = type_export.export_type(seq.result_type())?;
                let elements = seq.elements().iter().map(|&v| self.value(v)).collect::<Result<Vec<_>, _>>()?;
                Ok(StaticSequenceV1 { family, result_type, elements })
            })
            .collect::<Result<Vec<StaticSequenceV1>, ArtifactError>>()?;

        let records: Vec<Vec<StaticRecordFieldV1>> = self
            .record_order
            .iter()
            .map(|rid| {
                let rec = store.get_record(*rid).map_err(store_error)?;
                rec.iter()
                    .map(|f| {
                        Ok(StaticRecordFieldV1 {
                            key: key_to_wire(&f.key),
                            value: self.value(f.value)?,
                        })
                    })
                    .collect::<Result<Vec<_>, ArtifactError>>()
            })
            .collect::<Result<Vec<_>, ArtifactError>>()?;

        let data_values: Vec<StaticDataValueV1> = self
            .data_order
            .iter()
            .map(|did| {
                let d = store.get_data(*did).map_err(store_error)?;
                let owner = to_stable_declaration_with_context(&d.owner, &type_export.export_identity());
                let constructor_owner = to_stable_declaration_with_context(&d.constructor.owner, &type_export.export_identity());
                let result_type = type_export.export_type(d.result_type)?;
                let components = d
                    .components
                    .iter()
                    .map(|(cid, v)| {
                        Ok(StaticDataComponentV1 {
                            index: cid.index,
                            value: self.value(*v)?,
                        })
                    })
                    .collect::<Result<Vec<_>, ArtifactError>>()?;
                Ok(StaticDataValueV1 {
                    owner,
                    constructor_owner,
                    result_type,
                    components,
                })
            })
            .collect::<Result<Vec<StaticDataValueV1>, ArtifactError>>()?;

        let variant_values: Vec<StaticVariantValueV1> = self
            .variant_order
            .iter()
            .map(|vid| {
                let v = store.get_variant(*vid).map_err(store_error)?;
                let variant = to_stable_variant_with_context(&v.variant, &type_export.export_identity());
                let result_type = type_export.export_type(v.result_type)?;
                let fields = v
                    .fields
                    .iter()
                    .map(|(fid, val)| {
                        Ok(StaticVariantFieldV1 {
                            index: fid.index,
                            value: self.value(*val)?,
                        })
                    })
                    .collect::<Result<Vec<_>, ArtifactError>>()?;
                Ok(StaticVariantValueV1 { variant, result_type, fields })
            })
            .collect::<Result<Vec<StaticVariantValueV1>, ArtifactError>>()?;

        let pack_backings: Vec<StaticPackBackingV1> = self
            .pack_backing_order
            .iter()
            .map(|bid| {
                let b = store.get_pack_backing(*bid).map_err(store_error)?;
                let positionals = b.positionals.iter().map(|&v| self.value(v)).collect::<Result<Vec<_>, _>>()?;
                let labels = b.labels.iter().map(|&s| self.symbol(s)).collect::<Result<Vec<_>, _>>()?;
                let labeled_values = b.labeled_values.iter().map(|&v| self.value(v)).collect::<Result<Vec<_>, _>>()?;
                Ok(StaticPackBackingV1 {
                    positionals,
                    labels,
                    labeled_values,
                })
            })
            .collect::<Result<Vec<StaticPackBackingV1>, ArtifactError>>()?;

        let packs: Vec<StaticPackSliceV1> = self
            .pack_order
            .iter()
            .map(|pid| {
                let p = store.get_pack_data(*pid).map_err(store_error)?;
                let backing = *self.pack_backing_ids.get(&p.backing).ok_or_else(|| referential("unrelocated pack backing"))?;
                Ok(StaticPackSliceV1 {
                    backing,
                    positional_start: p.positional_start,
                    positional_len: p.positional_len,
                    labeled_start: p.labeled_start,
                    labeled_len: p.labeled_len,
                })
            })
            .collect::<Result<Vec<StaticPackSliceV1>, ArtifactError>>()?;

        let values: Vec<StaticValueV1> = self
            .value_order
            .iter()
            .map(|vid| {
                let data = store.get_value(*vid).ok_or_else(|| referential("unknown static value"))?;
                Ok(match data {
                    StaticValueData::Unit => StaticValueV1::Unit,
                    StaticValueData::Bool(b) => StaticValueV1::Bool { value: *b },
                    StaticValueData::Char(c) => StaticValueV1::Char { scalar: *c as u32 },
                    StaticValueData::Int(i) => StaticValueV1::Int { decimal: i.to_string() },
                    StaticValueData::Float(f) => StaticValueV1::Float { bits: f.bits() },
                    StaticValueData::Range(range) => StaticValueV1::Range {
                        lower: range.lower().map(Into::into),
                        upper: range.upper().map(Into::into),
                        inclusive: range.upper_inclusive(),
                    },
                    StaticValueData::String(sid) => StaticValueV1::String {
                        id: *self.string_ids.get(sid).ok_or_else(|| referential("missing string id"))?,
                    },
                    StaticValueData::Symbol(sym) => StaticValueV1::Symbol {
                        id: *self.symbol_ids.get(sym).ok_or_else(|| referential("missing symbol id"))?,
                    },
                    StaticValueData::SelectorPattern(pattern) => StaticValueV1::SelectorPattern { encoded: pattern.encode() },
                    StaticValueData::Type(ty) => StaticValueV1::Type {
                        ty: type_export.export_type(*ty)?,
                    },
                    StaticValueData::TestCarrier(ty) => StaticValueV1::TestCarrier {
                        ty: type_export.export_type(*ty)?,
                    },
                    StaticValueData::Tuple(tid) => StaticValueV1::Tuple {
                        id: *self.tuple_ids.get(tid).ok_or_else(|| referential("missing tuple id"))?,
                    },
                    StaticValueData::Sequence(sid) => StaticValueV1::Sequence {
                        id: *self.sequence_ids.get(sid).ok_or_else(|| referential("missing sequence id"))?,
                    },
                    StaticValueData::Record(rid) => StaticValueV1::Record {
                        id: *self.record_ids.get(rid).ok_or_else(|| referential("missing record id"))?,
                    },
                    StaticValueData::Data(did) => StaticValueV1::Data {
                        id: *self.data_ids.get(did).ok_or_else(|| referential("missing data id"))?,
                    },
                    StaticValueData::Variant(vid) => StaticValueV1::Variant {
                        id: *self.variant_ids.get(vid).ok_or_else(|| referential("missing variant id"))?,
                    },
                    StaticValueData::Pack(pid) => StaticValueV1::Pack {
                        id: *self.pack_ids.get(pid).ok_or_else(|| referential("missing pack id"))?,
                    },
                    StaticValueData::BoundFamily(family) => {
                        let identity = type_export.export_identity();
                        StaticValueV1::BoundFamily {
                            allocation_module: to_stable_module_with_context(&family.allocation.root.owner_module, &identity),
                            allocation_owner: family.allocation.root.owner,
                            allocation_revision: family.allocation.root.revision,
                            ordinal: family.allocation.ordinal,
                            receiver: self.value(family.receiver)?,
                            receiver_type: type_export.export_type(family.receiver_type)?,
                            family_type: type_export.export_type(family.family_type)?,
                            spec: match &family.spec {
                                crate::checker::associated::BehavioralFamilySpec::Exact(selector) => {
                                    telos_compiler_artifact::semantic::world::BehavioralFamilySpecV1::Exact {
                                        selector: crate::artifact::export::export_exact_selector(selector),
                                    }
                                }
                                crate::checker::associated::BehavioralFamilySpec::Pattern(pattern) => {
                                    telos_compiler_artifact::semantic::world::BehavioralFamilySpecV1::Pattern {
                                        pattern: crate::artifact::export::export_selector_pattern(pattern),
                                    }
                                }
                            },
                            viewer: to_stable_module_with_context(&family.viewer, &identity),
                            members: family.members.iter().map(|member| to_stable_callable_with_context(member, &identity)).collect(),
                        }
                    }
                    StaticValueData::LayoutSlot(_) => {
                        return Err(referential("layout slot handles cannot be encoded in V1 static value artifacts"));
                    }
                })
            })
            .collect::<Result<_, ArtifactError>>()?;

        let graph = StaticValueGraphV1 {
            values,
            strings,
            symbols,
            tuples,
            sequences,
            records,
            data_values,
            variant_values,
            pack_backings,
            packs,
            tuple_lanes: StaticTupleLaneRowsV1 {
                rows: tuple_lanes,
                present: true,
            },
        };
        graph.validate(limits)?;
        Ok(graph)
    }
}

pub fn key_to_wire(key: &FieldKey) -> FieldKeyV1 {
    match key {
        FieldKey::Symbol(s) => FieldKeyV1::Symbol { value: s.to_string() },
        FieldKey::String(s) => FieldKeyV1::String { value: s.to_string() },
        FieldKey::Int(i) => FieldKeyV1::Int { decimal: i.to_string() },
        FieldKey::Bool(b) => FieldKeyV1::Bool { value: *b },
    }
}

/// Resolves stable declaration owners against loaded canonical authority.
pub type DeclarationResolver<'a> = &'a dyn Fn(&StableDeclarationRef) -> Result<DeclarationId, ArtifactError>;
/// Resolves stable exact-case owners against loaded canonical authority.
pub type VariantResolver<'a> = &'a dyn Fn(&StableVariantRef) -> Result<VariantId, ArtifactError>;

/// Reconstructs a validated static-value graph into a fresh store lineage.
///
/// `graph` must already be decoded (the artifact codec validates local edges,
/// canonical scalar encodings, and acyclicity, and returns dependency-first
/// value order). Type references relocate through `type_relocation`; data and
/// variant payloads resolve through the supplied structural tables so
/// `intern_data`/`intern_variant` retain full owner/type/index validation.
pub type BudgetedDeclarationResolver<'a> = &'a dyn Fn(&StableDeclarationRef, &mut AllocationBudget) -> Result<DeclarationId, ArtifactError>;
pub type BudgetedVariantResolver<'a> = &'a dyn Fn(&StableVariantRef, &mut AllocationBudget) -> Result<VariantId, ArtifactError>;

/// Flatten a Selector's slot view under the enclosing artifact allocation budget.
/// Whole Selector packs take the existing allocation-free normalization path.
pub(crate) fn normalize_selector_slots_budgeted(
    store: &mut StaticValueStore,
    owner: &DeclarationId,
    components: &mut [(crate::identity::DataComponentId, StaticValueRef)],
    allocations: &mut AllocationBudget,
) -> Result<(), ArtifactError> {
    if let Some((index, pack)) = store.selector_slots_to_flatten(owner, components).map_err(store_error)? {
        let slots = store.pack_positionals(pack).map_err(store_error)?;
        let mut visible = allocations.vector::<StaticValueRef>(slots.len()).map_err(ArtifactError::Allocation)?;
        visible.extend_from_slice(slots);
        // `intern_pack` clones the backing when it creates a new entry.
        let count = visible.len();
        allocations.reserve_array::<StaticValueRef>(count).map_err(ArtifactError::Allocation)?;
        components[index].1 = store.intern_pack(visible, Vec::new()).map_err(store_error)?;
    }
    Ok(())
}

/// Reconstructs a validated static-value graph into a fresh store lineage with allocation budgeting.
pub fn import_static_value_graph_with_allocation_budget(
    graph: &StaticValueGraphV1,
    _types: &crate::types::store::TypeStore,
    type_relocation: &TypeRelocation,
    data: &DataSemanticTable,
    enums: &EnumSemanticTable,
    resolve_declaration: BudgetedDeclarationResolver<'_>,
    resolve_variant: BudgetedVariantResolver<'_>,
    limits: &ValidationLimits,
    allocations: &mut AllocationBudget,
) -> Result<(StaticValueStore, StaticRelocation), ArtifactError> {
    import_static_value_graph_with_allocation_budget_and_contract_lookup(
        graph,
        _types,
        type_relocation,
        data,
        enums,
        &EmptyStaticValueContractLookup,
        resolve_declaration,
        resolve_variant,
        limits,
        allocations,
    )
}

/// Like [`import_static_value_graph_with_allocation_budget`], with borrowed
/// dependency contracts available for static values owned by authenticated
/// upstream artifacts.
pub fn import_static_value_graph_with_allocation_budget_and_contract_lookup(
    graph: &StaticValueGraphV1,
    types: &crate::types::store::TypeStore,
    type_relocation: &TypeRelocation,
    data: &DataSemanticTable,
    enums: &EnumSemanticTable,
    upstream: &dyn StaticValueContractLookup,
    resolve_declaration: BudgetedDeclarationResolver<'_>,
    resolve_variant: BudgetedVariantResolver<'_>,
    limits: &ValidationLimits,
    allocations: &mut AllocationBudget,
) -> Result<(StaticValueStore, StaticRelocation), ArtifactError> {
    if graph.uses_test_carrier() {
        return Err(referential("static TestCarrier requires semantic-world declaration authority"));
    }
    relocate_static_value_graph_for_semantic_world(
        graph,
        types,
        type_relocation,
        data,
        enums,
        upstream,
        resolve_declaration,
        resolve_variant,
        limits,
        allocations,
    )
}

/// Internal reconstruction after the semantic-world carrier certification gate.
#[allow(clippy::too_many_arguments)]
pub(crate) fn relocate_static_value_graph_for_semantic_world(
    graph: &StaticValueGraphV1,
    types: &crate::types::store::TypeStore,
    type_relocation: &TypeRelocation,
    data: &DataSemanticTable,
    enums: &EnumSemanticTable,
    upstream: &dyn StaticValueContractLookup,
    resolve_declaration: BudgetedDeclarationResolver<'_>,
    resolve_variant: BudgetedVariantResolver<'_>,
    limits: &ValidationLimits,
    allocations: &mut AllocationBudget,
) -> Result<(StaticValueStore, StaticRelocation), ArtifactError> {
    let _order = graph.validate_with_allocation_budget(limits, allocations)?;
    let store_id = StaticValueStore::fresh_id();

    // 1. Strings
    let mut strings_buf = allocations.vector(graph.strings.len()).map_err(ArtifactError::Allocation)?;
    for s in &graph.strings {
        strings_buf.push(allocations.boxed_str(s).map_err(ArtifactError::Allocation)?);
    }
    let strings = allocations.boxed_slice(strings_buf).map_err(ArtifactError::Allocation)?;

    let mut string_to_id_vec = allocations.vector(graph.strings.len()).map_err(ArtifactError::Allocation)?;
    for i in 0..graph.strings.len() {
        string_to_id_vec.push(StaticStringId(i as u32));
    }
    string_to_id_vec.sort_unstable_by(|&a, &b| strings[a.0 as usize].cmp(&strings[b.0 as usize]));
    if string_to_id_vec
        .windows(2)
        .any(|pair| strings[pair[0].0 as usize] == strings[pair[1].0 as usize])
    {
        return Err(referential("duplicate canonical static string node"));
    }
    let string_to_id = allocations.boxed_slice(string_to_id_vec).map_err(ArtifactError::Allocation)?;

    // 2. Symbols
    let mut symbols_buf = allocations.vector(graph.symbols.len()).map_err(ArtifactError::Allocation)?;
    for s in &graph.symbols {
        symbols_buf.push(allocations.boxed_str(s).map_err(ArtifactError::Allocation)?);
    }
    let symbols = allocations.boxed_slice(symbols_buf).map_err(ArtifactError::Allocation)?;

    let mut symbol_to_id_vec = allocations.vector(graph.symbols.len()).map_err(ArtifactError::Allocation)?;
    for i in 0..graph.symbols.len() {
        symbol_to_id_vec.push(StaticSymbolId(i as u32));
    }
    symbol_to_id_vec.sort_unstable_by(|&a, &b| symbols[a.0 as usize].cmp(&symbols[b.0 as usize]));
    if symbol_to_id_vec
        .windows(2)
        .any(|pair| symbols[pair[0].0 as usize] == symbols[pair[1].0 as usize])
    {
        return Err(referential("duplicate canonical static symbol node"));
    }
    let symbol_to_id = allocations.boxed_slice(symbol_to_id_vec).map_err(ArtifactError::Allocation)?;

    let mut relocation_symbols_vec = allocations.vector(graph.symbols.len()).map_err(ArtifactError::Allocation)?;
    for i in 0..graph.symbols.len() {
        relocation_symbols_vec.push(StaticSymbolId(i as u32));
    }
    let relocation_symbols = allocations.boxed_slice(relocation_symbols_vec).map_err(ArtifactError::Allocation)?;

    // 3. Relocation values (dense pre-allocated)
    let mut relocation_values_vec = allocations.vector(graph.values.len()).map_err(ArtifactError::Allocation)?;
    for i in 0..graph.values.len() {
        relocation_values_vec.push(StaticValueRef {
            store: store_id,
            value: StaticValueId(i as u32),
        });
    }
    let relocation_values = allocations.boxed_slice(relocation_values_vec).map_err(ArtifactError::Allocation)?;
    let relocation = StaticRelocation {
        store_id,
        values: relocation_values,
        symbols: relocation_symbols,
    };

    // 4. Tuples
    let mut tuple_backings_buf = allocations.vector(graph.tuples.len()).map_err(ArtifactError::Allocation)?;
    let mut tuple_visible_to_id_vec = allocations.vector(graph.tuples.len()).map_err(ArtifactError::Allocation)?;
    let mut lane_index = 0usize;
    for (tuple_ordinal, tuple) in graph.tuples.iter().enumerate() {
        let lanes = graph.tuple_lanes.rows.get(lane_index).filter(|lanes| lanes.tuple.0 as usize == tuple_ordinal);
        let positional_len = lanes.map_or(tuple.len(), |lanes| lanes.positional_len as usize);
        let mut positionals_vec = allocations.vector(positional_len).map_err(ArtifactError::Allocation)?;
        for &child in &tuple[..positional_len] {
            positionals_vec.push(relocation.value(child)?.value_id());
        }
        let positionals = allocations.boxed_slice(positionals_vec).map_err(ArtifactError::Allocation)?;

        let (labels, labeled_values) = if let Some(lanes) = lanes {
            let mut labels_vec = allocations.vector(lanes.labels.len()).map_err(ArtifactError::Allocation)?;
            for label in lanes.labels.iter().copied() {
                labels_vec.push(relocation.symbol(label)?);
            }
            let labels = allocations.boxed_slice(labels_vec).map_err(ArtifactError::Allocation)?;
            let mut values_vec = allocations.vector(tuple.len() - positional_len).map_err(ArtifactError::Allocation)?;
            for &child in &tuple[positional_len..] {
                values_vec.push(relocation.value(child)?.value_id());
            }
            let values = allocations.boxed_slice(values_vec).map_err(ArtifactError::Allocation)?;
            lane_index += 1;
            (labels, values)
        } else {
            (
                Vec::<StaticSymbolId>::new().into_boxed_slice(),
                Vec::<crate::static_value::StaticValueId>::new().into_boxed_slice(),
            )
        };
        let _pos_len = u32::try_from(positionals.len()).map_err(|_| referential("static Tuple positional extent exceeds artifact range"))?;
        let _lab_len = u32::try_from(labeled_values.len()).map_err(|_| referential("static Tuple labeled extent exceeds artifact range"))?;
        let backing = StaticTupleBacking::new(positionals, labels, labeled_values);
        let visible_hash = backing.root_visible_hash;
        tuple_backings_buf.push(allocations.arc(backing).map_err(ArtifactError::Allocation)?);
        tuple_visible_to_id_vec.push((visible_hash, StaticTupleId::from_backing(StaticTupleBackingId(tuple_ordinal as u32))));
    }
    if lane_index != graph.tuple_lanes.rows.len() {
        return Err(referential("static Tuple lane authority references absent Tuple root"));
    }
    let tuple_backings = allocations.boxed_slice(tuple_backings_buf).map_err(ArtifactError::Allocation)?;
    tuple_visible_to_id_vec.sort_unstable_by(|a, b| a.cmp(b));
    for pair in tuple_visible_to_id_vec.windows(2) {
        if pair[0].0 == pair[1].0 {
            let left = &tuple_backings[pair[0].1.index()];
            let right = &tuple_backings[pair[1].1.index()];
            if left.positionals == right.positionals && left.labels == right.labels && left.labeled_values == right.labeled_values {
                return Err(referential("duplicate canonical static tuple node"));
            }
        }
    }
    let tuple_visible_to_id = allocations.boxed_slice(tuple_visible_to_id_vec).map_err(ArtifactError::Allocation)?;
    let tuple_views = allocations.boxed_slice(Vec::new()).map_err(ArtifactError::Allocation)?;

    // 5. Sequences
    let mut sequences_buf = allocations.vector(graph.sequences.len()).map_err(ArtifactError::Allocation)?;
    for seq in &graph.sequences {
        let result_type = type_relocation.ty(seq.result_type)?;
        let mut elements_vec = allocations.vector(seq.elements.len()).map_err(ArtifactError::Allocation)?;
        for &child in &seq.elements {
            elements_vec.push(relocation.value(child)?);
        }
        let family = match seq.family {
            SequenceFamilyV1::Array => StaticSequenceFamily::Array,
            SequenceFamilyV1::Vector => StaticSequenceFamily::Vector,
        };
        let elements = allocations.boxed_slice(elements_vec).map_err(ArtifactError::Allocation)?;
        sequences_buf.push(StaticSequenceData { family, result_type, elements });
    }
    let sequences = allocations.boxed_slice(sequences_buf).map_err(ArtifactError::Allocation)?;

    let mut sequence_to_id_vec = allocations.vector(graph.sequences.len()).map_err(ArtifactError::Allocation)?;
    for i in 0..graph.sequences.len() {
        sequence_to_id_vec.push(StaticSequenceId(i as u32));
    }
    sequence_to_id_vec.sort_unstable_by(|&a, &b| sequences[a.0 as usize].cmp(&sequences[b.0 as usize]));
    if sequence_to_id_vec
        .windows(2)
        .any(|pair| sequences[pair[0].0 as usize] == sequences[pair[1].0 as usize])
    {
        return Err(referential("duplicate canonical static sequence node"));
    }
    let sequence_to_id = allocations.boxed_slice(sequence_to_id_vec).map_err(ArtifactError::Allocation)?;

    // 6. Records
    let mut records_buf = allocations.vector(graph.records.len()).map_err(ArtifactError::Allocation)?;
    for record in &graph.records {
        let mut fields_vec = allocations.vector(record.len()).map_err(ArtifactError::Allocation)?;
        for field in record {
            let key = key_from_wire_budgeted(&field.key, limits, allocations)?;
            let value = relocation.value(field.value)?;
            fields_vec.push(StaticRecordField { key, value });
        }
        let fields = allocations.boxed_slice(fields_vec).map_err(ArtifactError::Allocation)?;
        records_buf.push(fields);
    }
    let records = allocations.boxed_slice(records_buf).map_err(ArtifactError::Allocation)?;

    let mut record_to_id_vec = allocations.vector(graph.records.len()).map_err(ArtifactError::Allocation)?;
    for i in 0..graph.records.len() {
        record_to_id_vec.push(StaticRecordId(i as u32));
    }
    record_to_id_vec.sort_unstable_by(|&a, &b| records[a.0 as usize].cmp(&records[b.0 as usize]));
    if record_to_id_vec
        .windows(2)
        .any(|pair| records[pair[0].0 as usize] == records[pair[1].0 as usize])
    {
        return Err(referential("duplicate canonical static record node"));
    }
    let record_to_id = allocations.boxed_slice(record_to_id_vec).map_err(ArtifactError::Allocation)?;

    // 7. Data values
    let mut data_values_buf = allocations.vector(graph.data_values.len()).map_err(ArtifactError::Allocation)?;
    for value in &graph.data_values {
        let owner = resolve_declaration(&value.owner, allocations)?;
        let info = data
            .data_info(&owner)
            .map(AsRef::as_ref)
            .or_else(|| upstream.data_info(&owner))
            .ok_or_else(|| referential("static data owner has no loaded contract"))?;
        if !info.is_static_capable() {
            return Err(referential("runtime-only data owner cannot authorize a static value"));
        }
        if value.components.len() != info.components.len() {
            return Err(referential("static data component count disagrees with loaded contract"));
        }
        let result_type = type_relocation.ty(value.result_type)?;
        let mut components_vec = allocations.vector(info.components.len()).map_err(ArtifactError::Allocation)?;
        for (component, wire) in info.components.iter().zip(value.components.iter()) {
            let child_ref = relocation.value(wire.value)?;
            components_vec.push((
                component.id.clone_with_allocation_budget(allocations).map_err(ArtifactError::Allocation)?,
                child_ref,
            ));
        }
        let components = allocations.boxed_slice(components_vec).map_err(ArtifactError::Allocation)?;
        let owner_cloned = owner.clone_with_allocation_budget(allocations).map_err(ArtifactError::Allocation)?;
        let constructor_cloned = info
            .constructor
            .constructor
            .clone_with_allocation_budget(allocations)
            .map_err(ArtifactError::Allocation)?;
        data_values_buf.push(StaticDataValue {
            owner: owner_cloned,
            constructor: constructor_cloned,
            result_type,
            components,
        });
    }
    let data_values = allocations.boxed_slice(data_values_buf).map_err(ArtifactError::Allocation)?;

    let mut data_value_to_id_vec = allocations.vector(graph.data_values.len()).map_err(ArtifactError::Allocation)?;
    for i in 0..graph.data_values.len() {
        data_value_to_id_vec.push(StaticDataValueId(i as u32));
    }
    data_value_to_id_vec.sort_unstable_by(|&a, &b| data_values[a.0 as usize].cmp(&data_values[b.0 as usize]));
    if data_value_to_id_vec
        .windows(2)
        .any(|pair| data_values[pair[0].0 as usize] == data_values[pair[1].0 as usize])
    {
        return Err(referential("duplicate canonical static data node"));
    }
    let data_value_to_id = allocations.boxed_slice(data_value_to_id_vec).map_err(ArtifactError::Allocation)?;

    // 8. Variant values
    let mut variant_values_buf = allocations.vector(graph.variant_values.len()).map_err(ArtifactError::Allocation)?;
    for value in &graph.variant_values {
        let variant = resolve_variant(&value.variant, allocations)?;
        let info = enums
            .variant_info(&variant)
            .or_else(|| upstream.variant_info(&variant))
            .ok_or_else(|| referential("static variant has no loaded contract"))?;
        require_static_enum_owner(enums, upstream, &variant.owner)?;
        if value.fields.len() != info.fields.len() {
            return Err(referential("static variant field count disagrees with loaded contract"));
        }
        let result_type = type_relocation.ty(value.result_type)?;
        let mut fields_vec = allocations.vector(info.fields.len()).map_err(ArtifactError::Allocation)?;
        for (field, wire) in info.fields.iter().zip(value.fields.iter()) {
            let child_ref = relocation.value(wire.value)?;
            fields_vec.push((
                field.id.clone_with_allocation_budget(allocations).map_err(ArtifactError::Allocation)?,
                child_ref,
            ));
        }
        let fields = allocations.boxed_slice(fields_vec).map_err(ArtifactError::Allocation)?;
        variant_values_buf.push(StaticVariantValue { variant, result_type, fields });
    }
    let variant_values = allocations.boxed_slice(variant_values_buf).map_err(ArtifactError::Allocation)?;

    let mut variant_value_to_id_vec = allocations.vector(graph.variant_values.len()).map_err(ArtifactError::Allocation)?;
    for i in 0..graph.variant_values.len() {
        variant_value_to_id_vec.push(StaticVariantValueId(i as u32));
    }
    variant_value_to_id_vec.sort_unstable_by(|&a, &b| variant_values[a.0 as usize].cmp(&variant_values[b.0 as usize]));
    if variant_value_to_id_vec
        .windows(2)
        .any(|pair| variant_values[pair[0].0 as usize] == variant_values[pair[1].0 as usize])
    {
        return Err(referential("duplicate canonical static variant node"));
    }
    let variant_value_to_id = allocations.boxed_slice(variant_value_to_id_vec).map_err(ArtifactError::Allocation)?;

    // 9. Pack backings
    let mut pack_backings_buf = allocations.vector(graph.pack_backings.len()).map_err(ArtifactError::Allocation)?;
    for backing in &graph.pack_backings {
        let mut pos_vec = allocations.vector(backing.positionals.len()).map_err(ArtifactError::Allocation)?;
        for &p in &backing.positionals {
            pos_vec.push(relocation.value(p)?);
        }
        let positionals = allocations.boxed_slice(pos_vec).map_err(ArtifactError::Allocation)?;

        let mut lab_sym_vec = allocations.vector(backing.labels.len()).map_err(ArtifactError::Allocation)?;
        for &l in &backing.labels {
            lab_sym_vec.push(relocation.symbol(l)?);
        }
        let labels = allocations.boxed_slice(lab_sym_vec).map_err(ArtifactError::Allocation)?;

        let mut lab_val_vec = allocations.vector(backing.labeled_values.len()).map_err(ArtifactError::Allocation)?;
        for &v in &backing.labeled_values {
            lab_val_vec.push(relocation.value(v)?);
        }
        let labeled_values = allocations.boxed_slice(lab_val_vec).map_err(ArtifactError::Allocation)?;

        pack_backings_buf.push(StaticPackBacking {
            positionals,
            labels,
            labeled_values,
        });
    }
    let pack_backings = allocations.boxed_slice(pack_backings_buf).map_err(ArtifactError::Allocation)?;

    let mut pack_backing_to_id_vec = allocations.vector(graph.pack_backings.len()).map_err(ArtifactError::Allocation)?;
    for i in 0..graph.pack_backings.len() {
        pack_backing_to_id_vec.push(StaticPackBackingId(i as u32));
    }
    pack_backing_to_id_vec.sort_unstable_by(|&a, &b| pack_backings[a.0 as usize].cmp(&pack_backings[b.0 as usize]));
    if pack_backing_to_id_vec
        .windows(2)
        .any(|pair| pack_backings[pair[0].0 as usize] == pack_backings[pair[1].0 as usize])
    {
        return Err(referential("duplicate canonical static pack backing node"));
    }
    let pack_backing_to_id = allocations.boxed_slice(pack_backing_to_id_vec).map_err(ArtifactError::Allocation)?;

    // 10. Packs
    let mut packs_buf = allocations.vector(graph.packs.len()).map_err(ArtifactError::Allocation)?;
    for pack in &graph.packs {
        packs_buf.push(StaticPackData {
            backing: StaticPackBackingId(pack.backing.0),
            positional_start: pack.positional_start,
            positional_len: pack.positional_len,
            labeled_start: pack.labeled_start,
            labeled_len: pack.labeled_len,
        });
    }
    let packs = allocations.boxed_slice(packs_buf).map_err(ArtifactError::Allocation)?;

    let mut pack_to_id_vec = allocations.vector(graph.packs.len()).map_err(ArtifactError::Allocation)?;
    for i in 0..graph.packs.len() {
        pack_to_id_vec.push(StaticPackId(i as u32));
    }
    pack_to_id_vec.sort_unstable_by(|&a, &b| packs[a.0 as usize].cmp(&packs[b.0 as usize]));
    if pack_to_id_vec.windows(2).any(|pair| packs[pair[0].0 as usize] == packs[pair[1].0 as usize]) {
        return Err(referential("duplicate canonical static pack node"));
    }
    let pack_to_id = allocations.boxed_slice(pack_to_id_vec).map_err(ArtifactError::Allocation)?;

    // 11. Values
    let mut values_buf = allocations.vector(graph.values.len()).map_err(ArtifactError::Allocation)?;
    for val in &graph.values {
        let data = match val {
            StaticValueV1::Unit => StaticValueData::Unit,
            StaticValueV1::Bool { value } => StaticValueData::Bool(*value),
            StaticValueV1::Char { scalar } => {
                let scalar = char::from_u32(*scalar).ok_or_else(|| referential("invalid static character scalar"))?;
                StaticValueData::Char(scalar)
            }
            StaticValueV1::Int { decimal } => {
                let value = crate::types::store::artifact::integer_in_with_allocation_budget(decimal, limits, allocations)?;
                StaticValueData::Int(value)
            }
            StaticValueV1::Float { bits } => StaticValueData::Float(StaticFloat::from_bits(*bits)),
            StaticValueV1::Range { lower, upper, inclusive } => {
                let range = decode_static_range(lower.as_ref(), upper.as_ref(), *inclusive, limits, allocations)?;
                StaticValueData::Range(allocations.boxed(range).map_err(ArtifactError::Allocation)?)
            }
            StaticValueV1::String { id } => StaticValueData::String(StaticStringId(id.0)),
            StaticValueV1::Symbol { id } => StaticValueData::Symbol(StaticSymbolId(id.0)),
            StaticValueV1::SelectorPattern { encoded } => {
                let pattern =
                    telos_common::selector::SelectorPattern::try_decode_pattern(encoded).map_err(|_| referential("invalid static selector pattern"))?;
                StaticValueData::SelectorPattern(pattern)
            }
            StaticValueV1::Type { ty } => StaticValueData::Type(type_relocation.ty(*ty)?),
            StaticValueV1::TestCarrier { ty } => StaticValueData::TestCarrier(type_relocation.ty(*ty)?),
            // Legacy: imported StaticTerm values are now unified into Type.
            StaticValueV1::StaticTerm { ty } => StaticValueData::Type(type_relocation.ty(*ty)?),
            StaticValueV1::Tuple { id } => StaticValueData::Tuple(StaticTupleId(id.0)),
            StaticValueV1::Sequence { id } => StaticValueData::Sequence(StaticSequenceId(id.0)),
            StaticValueV1::Record { id } => StaticValueData::Record(StaticRecordId(id.0)),
            StaticValueV1::Data { id } => StaticValueData::Data(StaticDataValueId(id.0)),
            StaticValueV1::Variant { id } => StaticValueData::Variant(StaticVariantValueId(id.0)),
            StaticValueV1::Pack { id } => StaticValueData::Pack(StaticPackId(id.0)),
            StaticValueV1::BoundFamily {
                allocation_module,
                allocation_owner,
                allocation_revision,
                ordinal,
                receiver,
                receiver_type,
                family_type,
                spec,
                viewer,
                members,
            } => {
                let mut relocated_members = allocations
                    .vector::<crate::identity::CallableId>(members.len())
                    .map_err(ArtifactError::Allocation)?;
                for member in members {
                    relocated_members.push(crate::artifact::import::import_stable_callable_with_allocation_budget(member, allocations)?);
                }
                let family = crate::static_value::StaticBoundFamily {
                    allocation: crate::static_eval::StaticAllocationId {
                        root: crate::static_eval::StaticEvaluationRoot {
                            owner_module: crate::artifact::import::import_stable_module_with_allocation_budget(allocation_module, allocations)?,
                            owner: *allocation_owner,
                            revision: *allocation_revision,
                        },
                        ordinal: *ordinal,
                    },
                    receiver: relocation.value(*receiver)?,
                    receiver_type: type_relocation.ty(*receiver_type)?,
                    family_type: type_relocation.ty(*family_type)?,
                    spec: crate::artifact::import::import_behavioral_family_spec_with_allocation_budget(spec, allocations)?,
                    viewer: crate::artifact::import::import_stable_module_with_allocation_budget(viewer, allocations)?,
                    members: allocations.boxed_slice(relocated_members).map_err(ArtifactError::Allocation)?,
                };
                family.validate_shape(types).map_err(store_error)?;
                StaticValueData::BoundFamily(allocations.boxed(family).map_err(ArtifactError::Allocation)?)
            }
        };
        values_buf.push(data);
    }
    let values = allocations.boxed_slice(values_buf).map_err(ArtifactError::Allocation)?;

    // Dense wire IDs are the IDs of the frozen prefix. A noncanonical Selector
    // cannot be repaired here without relocating every dependent row.
    let selector_owner = crate::core_surface::universe_declaration(telos_native_meta::UniverseKey::Selector);
    for data in data_values.iter().filter(|data| data.owner == selector_owner) {
        let slots = data
            .components
            .iter()
            .find(|(id, _)| id.owner == selector_owner && id.index == 2)
            .ok_or_else(|| referential("Selector slot component is missing"))?;
        let Some(StaticValueData::Pack(id)) = values.get(slots.1.value_id().0 as usize) else {
            return Err(referential("Selector slots are not a Pack"));
        };
        let pack = packs.get(id.0 as usize).ok_or_else(|| referential("Selector slot Pack is out of range"))?;
        let backing = pack_backings
            .get(pack.backing.0 as usize)
            .ok_or_else(|| referential("Selector slot backing is out of range"))?;
        if pack.positional_start != 0
            || pack.positional_len as usize != backing.positionals.len()
            || pack.labeled_start != 0
            || pack.labeled_len != 0
            || !backing.labels.is_empty()
        {
            return Err(referential("noncanonical Selector slot Pack in frozen static value graph"));
        }
    }

    let mut value_to_id_vec = allocations.vector(graph.values.len()).map_err(ArtifactError::Allocation)?;
    for i in 0..graph.values.len() {
        value_to_id_vec.push(StaticValueId(i as u32));
    }
    value_to_id_vec.sort_unstable_by(|&a, &b| values[a.0 as usize].cmp(&values[b.0 as usize]));
    if value_to_id_vec.windows(2).any(|pair| values[pair[0].0 as usize] == values[pair[1].0 as usize]) {
        return Err(referential("duplicate canonical static value node"));
    }
    let value_to_id = allocations.boxed_slice(value_to_id_vec).map_err(ArtifactError::Allocation)?;

    // 12. Create FrozenStaticValuePrefix and StaticValueStore
    let prefix = FrozenStaticValuePrefix {
        id: store_id,
        values,
        value_to_id,
        strings,
        string_to_id,
        symbols,
        symbol_to_id,
        tuple_backings,
        tuple_views,
        tuple_visible_to_id,
        sequences,
        sequence_to_id,
        records,
        record_to_id,
        data_values,
        data_value_to_id,
        variant_values,
        variant_value_to_id,
        pack_backings,
        pack_backing_to_id,
        packs,
        pack_to_id,
    };
    let frozen_arc = allocations.arc(prefix).map_err(ArtifactError::Allocation)?;
    let store = StaticValueStore::from_frozen(frozen_arc);
    Ok((store, relocation))
}

/// Relocates one validated static-value graph into an existing receiving
/// store lineage. Reconstruction uses the same checked factories as ordinary
/// semantic evaluation and commits only after the entire artifact graph passes.
pub fn import_static_value_graph_into_store_with_allocation_budget(
    receiver: &mut StaticValueStore,
    graph: &StaticValueGraphV1,
    types: &crate::types::store::TypeStore,
    type_relocation: &TypeRelocation,
    data: &DataSemanticTable,
    enums: &EnumSemanticTable,
    resolve_declaration: BudgetedDeclarationResolver<'_>,
    resolve_variant: BudgetedVariantResolver<'_>,
    limits: &ValidationLimits,
    allocations: &mut AllocationBudget,
) -> Result<StaticRelocation, ArtifactError> {
    import_static_value_graph_into_store_with_allocation_budget_and_contract_lookup(
        receiver,
        graph,
        types,
        type_relocation,
        data,
        enums,
        &EmptyStaticValueContractLookup,
        resolve_declaration,
        resolve_variant,
        limits,
        allocations,
    )
}

/// Like [`import_static_value_graph_into_store_with_allocation_budget`], with
/// borrowed dependency contracts available for static values owned by
/// authenticated upstream artifacts.
#[allow(clippy::too_many_arguments)]
pub fn import_static_value_graph_into_store_with_allocation_budget_and_contract_lookup(
    receiver: &mut StaticValueStore,
    graph: &StaticValueGraphV1,
    types: &crate::types::store::TypeStore,
    type_relocation: &TypeRelocation,
    data: &DataSemanticTable,
    enums: &EnumSemanticTable,
    upstream: &dyn StaticValueContractLookup,
    resolve_declaration: BudgetedDeclarationResolver<'_>,
    resolve_variant: BudgetedVariantResolver<'_>,
    limits: &ValidationLimits,
    allocations: &mut AllocationBudget,
) -> Result<StaticRelocation, ArtifactError> {
    if graph.uses_test_carrier() {
        return Err(referential("static TestCarrier requires semantic-world declaration authority"));
    }
    relocate_static_value_graph_into_store_for_semantic_world(
        receiver,
        graph,
        types,
        type_relocation,
        data,
        enums,
        upstream,
        resolve_declaration,
        resolve_variant,
        limits,
        allocations,
    )
}

/// Internal reconstruction after the semantic-world carrier certification gate.
#[allow(clippy::too_many_arguments)]
pub(crate) fn relocate_static_value_graph_into_store_for_semantic_world(
    receiver: &mut StaticValueStore,
    graph: &StaticValueGraphV1,
    types: &crate::types::store::TypeStore,
    type_relocation: &TypeRelocation,
    data: &DataSemanticTable,
    enums: &EnumSemanticTable,
    upstream: &dyn StaticValueContractLookup,
    resolve_declaration: BudgetedDeclarationResolver<'_>,
    resolve_variant: BudgetedVariantResolver<'_>,
    limits: &ValidationLimits,
    allocations: &mut AllocationBudget,
) -> Result<StaticRelocation, ArtifactError> {
    type_relocation.verify_store(types).map_err(|error| referential(error.to_string()))?;
    let order = graph.validate_with_allocation_budget(limits, allocations)?;
    let mut candidate = receiver.clone();
    let store_id = candidate.id();

    let mut symbols = allocations.vector::<StaticSymbolId>(graph.symbols.len()).map_err(ArtifactError::Allocation)?;
    for spelling in &graph.symbols {
        symbols.push(candidate.intern_symbol_id(spelling));
    }

    let mut values = allocations
        .vector::<Option<StaticValueRef>>(graph.values.len())
        .map_err(ArtifactError::Allocation)?;
    values.resize(graph.values.len(), None);

    let relocated = |values: &[Option<StaticValueRef>], id: ArtifactStaticValueId| -> Result<StaticValueRef, ArtifactError> {
        values
            .get(id.0 as usize)
            .and_then(|value| *value)
            .ok_or_else(|| referential("static dependency was not reconstructed before its consumer"))
    };

    for artifact_id in order {
        let value = match &graph.values[artifact_id.0 as usize] {
            StaticValueV1::Unit => candidate.intern_unit(),
            StaticValueV1::Bool { value } => candidate.intern_bool(*value),
            StaticValueV1::Char { scalar } => {
                let value = char::from_u32(*scalar).ok_or_else(|| referential("invalid static character scalar"))?;
                candidate.intern_char(value)
            }
            StaticValueV1::Int { decimal } => {
                let value = crate::types::store::artifact::integer_in_with_allocation_budget(decimal, limits, allocations)?;
                candidate.intern_int(value.to_bigint())
            }
            StaticValueV1::Float { bits } => candidate.intern_float(StaticFloat::from_bits(*bits)),
            StaticValueV1::Range { lower, upper, inclusive } => {
                let range = decode_static_range(lower.as_ref(), upper.as_ref(), *inclusive, limits, allocations)?;
                allocations
                    .reserve_array::<telos_type_meta::range_value::StaticRange>(1)
                    .map_err(ArtifactError::Allocation)?;
                candidate.intern_range(range)
            }
            StaticValueV1::String { id } => {
                let spelling = graph
                    .strings
                    .get(id.0 as usize)
                    .ok_or_else(|| referential("static string identity is out of range"))?;
                candidate.intern_string(spelling)
            }
            StaticValueV1::Symbol { id } => {
                let spelling = graph
                    .symbols
                    .get(id.0 as usize)
                    .ok_or_else(|| referential("static symbol identity is out of range"))?;
                candidate.intern_symbol(spelling)
            }
            StaticValueV1::SelectorPattern { encoded } => {
                let pattern =
                    telos_common::selector::SelectorPattern::try_decode_pattern(encoded).map_err(|_| referential("invalid static selector pattern"))?;
                candidate.intern_selector_pattern(pattern)
            }
            StaticValueV1::Type { ty } => candidate.intern_type(type_relocation.ty(*ty)?, types).map_err(store_error)?,
            StaticValueV1::TestCarrier { ty } => candidate.intern_test_carrier_imported(type_relocation.ty(*ty)?, types).map_err(store_error)?,
            StaticValueV1::StaticTerm { ty } => candidate.intern_static_term(type_relocation.ty(*ty)?, types).map_err(store_error)?,
            StaticValueV1::Tuple { id } => {
                let wire = graph
                    .tuples
                    .get(id.0 as usize)
                    .ok_or_else(|| referential("static tuple identity is out of range"))?;
                let lanes = tuple_lane_row(graph, *id);
                let positional_len = lanes.map_or(wire.len(), |lanes| lanes.positional_len as usize);
                let mut positionals = allocations.vector(positional_len).map_err(ArtifactError::Allocation)?;
                for child in &wire[..positional_len] {
                    positionals.push(relocated(&values, *child)?);
                }
                let mut labeled = allocations
                    .vector(lanes.map_or(0, |lanes| lanes.labels.len()))
                    .map_err(ArtifactError::Allocation)?;
                if let Some(lanes) = lanes {
                    for (label, child) in lanes.labels.iter().zip(&wire[positional_len..]) {
                        let spelling = graph
                            .symbols
                            .get(label.0 as usize)
                            .ok_or_else(|| referential("static Tuple label identity is out of range"))?;
                        let symbol = candidate.intern_symbol_id(spelling);
                        labeled.push((symbol, relocated(&values, *child)?));
                    }
                }
                candidate.intern_tuple_lanes(positionals, labeled).map_err(store_error)?
            }
            StaticValueV1::Sequence { id } => {
                let wire = graph
                    .sequences
                    .get(id.0 as usize)
                    .ok_or_else(|| referential("static sequence identity is out of range"))?;
                let mut children = allocations.vector(wire.elements.len()).map_err(ArtifactError::Allocation)?;
                for child in &wire.elements {
                    children.push(relocated(&values, *child)?);
                }
                let value = candidate
                    .intern_sequence(type_relocation.ty(wire.result_type)?, children, types)
                    .map_err(store_error)?;
                let StaticValueData::Sequence(sequence_id) = candidate.get(value).map_err(store_error)? else {
                    return Err(referential("sequence factory did not return a sequence value"));
                };
                let sequence = candidate.get_sequence(*sequence_id).map_err(store_error)?;
                let expected = match wire.family {
                    SequenceFamilyV1::Array => StaticSequenceFamily::Array,
                    SequenceFamilyV1::Vector => StaticSequenceFamily::Vector,
                };
                if sequence.family != expected {
                    return Err(referential("static sequence family disagrees with relocated result type"));
                }
                value
            }
            StaticValueV1::Record { id } => {
                let wire = graph
                    .records
                    .get(id.0 as usize)
                    .ok_or_else(|| referential("static record identity is out of range"))?;
                let mut fields = allocations.vector(wire.len()).map_err(ArtifactError::Allocation)?;
                for field in wire {
                    fields.push((key_from_wire_budgeted(&field.key, limits, allocations)?, relocated(&values, field.value)?));
                }
                candidate.intern_record(fields).map_err(store_error)?
            }
            StaticValueV1::Data { id } => {
                let wire = graph
                    .data_values
                    .get(id.0 as usize)
                    .ok_or_else(|| referential("static data identity is out of range"))?;
                let owner = resolve_declaration(&wire.owner, allocations)?;
                let info = data
                    .data_info(&owner)
                    .map(AsRef::as_ref)
                    .or_else(|| upstream.data_info(&owner))
                    .ok_or_else(|| referential("static data owner has no loaded contract"))?;
                if !info.is_static_capable() {
                    return Err(referential("runtime-only data owner cannot authorize a static value"));
                }
                if wire.components.len() != info.components.len() {
                    return Err(referential("static data component count disagrees with loaded contract"));
                }
                let mut components = allocations.vector(info.components.len()).map_err(ArtifactError::Allocation)?;
                for (component, wire_component) in info.components.iter().zip(wire.components.iter()) {
                    components.push((
                        component.id.clone_with_allocation_budget(allocations).map_err(ArtifactError::Allocation)?,
                        relocated(&values, wire_component.value)?,
                    ));
                }
                normalize_selector_slots_budgeted(&mut candidate, &owner, &mut components, allocations)?;
                candidate
                    .intern_data(info, type_relocation.ty(wire.result_type)?, components, types)
                    .map_err(store_error)?
            }
            StaticValueV1::Variant { id } => {
                let wire = graph
                    .variant_values
                    .get(id.0 as usize)
                    .ok_or_else(|| referential("static variant identity is out of range"))?;
                let variant = resolve_variant(&wire.variant, allocations)?;
                let info = enums
                    .variant_info(&variant)
                    .or_else(|| upstream.variant_info(&variant))
                    .ok_or_else(|| referential("static variant has no loaded contract"))?;
                let capability = require_static_enum_owner(enums, upstream, &variant.owner)?;
                if wire.fields.len() != info.fields.len() {
                    return Err(referential("static variant field count disagrees with loaded contract"));
                }
                let mut fields = allocations.vector(info.fields.len()).map_err(ArtifactError::Allocation)?;
                for (field, wire_field) in info.fields.iter().zip(wire.fields.iter()) {
                    fields.push((
                        field.id.clone_with_allocation_budget(allocations).map_err(ArtifactError::Allocation)?,
                        relocated(&values, wire_field.value)?,
                    ));
                }
                candidate
                    .intern_variant(info, capability, type_relocation.ty(wire.result_type)?, fields, types)
                    .map_err(store_error)?
            }
            StaticValueV1::Pack { id } => {
                let wire = graph
                    .packs
                    .get(id.0 as usize)
                    .ok_or_else(|| referential("static pack identity is out of range"))?;
                let backing = graph
                    .pack_backings
                    .get(wire.backing.0 as usize)
                    .ok_or_else(|| referential("static pack backing identity is out of range"))?;
                let mut positionals = allocations.vector(backing.positionals.len()).map_err(ArtifactError::Allocation)?;
                for child in &backing.positionals {
                    positionals.push(relocated(&values, *child)?);
                }
                let mut labels = allocations.vector(backing.labels.len()).map_err(ArtifactError::Allocation)?;
                for label in &backing.labels {
                    labels.push(
                        *symbols
                            .get(label.0 as usize)
                            .ok_or_else(|| referential("static pack label identity is out of range"))?,
                    );
                }
                let mut labeled_values = allocations.vector(backing.labeled_values.len()).map_err(ArtifactError::Allocation)?;
                for child in &backing.labeled_values {
                    labeled_values.push(relocated(&values, *child)?);
                }
                let backing_id = candidate
                    .intern_pack_backing_reconstructed(StaticPackBacking {
                        positionals: allocations.boxed_slice(positionals).map_err(ArtifactError::Allocation)?,
                        labels: allocations.boxed_slice(labels).map_err(ArtifactError::Allocation)?,
                        labeled_values: allocations.boxed_slice(labeled_values).map_err(ArtifactError::Allocation)?,
                    })
                    .map_err(store_error)?;
                candidate
                    .intern_pack_slice_reconstructed(StaticPackData {
                        backing: backing_id,
                        positional_start: wire.positional_start,
                        positional_len: wire.positional_len,
                        labeled_start: wire.labeled_start,
                        labeled_len: wire.labeled_len,
                    })
                    .map_err(store_error)?
            }
            StaticValueV1::BoundFamily {
                allocation_module,
                allocation_owner,
                allocation_revision,
                ordinal,
                receiver,
                receiver_type,
                family_type,
                spec,
                viewer,
                members,
            } => {
                let mut relocated_members = allocations
                    .vector::<crate::identity::CallableId>(members.len())
                    .map_err(ArtifactError::Allocation)?;
                for member in members {
                    relocated_members.push(crate::artifact::import::import_stable_callable_with_allocation_budget(member, allocations)?);
                }
                let family = crate::static_value::StaticBoundFamily {
                    allocation: crate::static_eval::StaticAllocationId {
                        root: crate::static_eval::StaticEvaluationRoot {
                            owner_module: crate::artifact::import::import_stable_module_with_allocation_budget(allocation_module, allocations)?,
                            owner: *allocation_owner,
                            revision: *allocation_revision,
                        },
                        ordinal: *ordinal,
                    },
                    receiver: relocated(&values, *receiver)?,
                    receiver_type: type_relocation.ty(*receiver_type)?,
                    family_type: type_relocation.ty(*family_type)?,
                    spec: crate::artifact::import::import_behavioral_family_spec_with_allocation_budget(spec, allocations)?,
                    viewer: crate::artifact::import::import_stable_module_with_allocation_budget(viewer, allocations)?,
                    members: allocations.boxed_slice(relocated_members).map_err(ArtifactError::Allocation)?,
                };
                family.validate_shape(types).map_err(store_error)?;
                candidate.intern_bound_family(family).map_err(store_error)?
            }
        };
        values[artifact_id.0 as usize] = Some(value);
    }

    let mut relocated_values = allocations.vector::<StaticValueRef>(values.len()).map_err(ArtifactError::Allocation)?;
    for value in values {
        relocated_values.push(value.ok_or_else(|| referential("incomplete shared static-value relocation"))?);
    }

    let relocation = StaticRelocation {
        store_id,
        values: allocations.boxed_slice(relocated_values).map_err(ArtifactError::Allocation)?,
        symbols: allocations.boxed_slice(symbols).map_err(ArtifactError::Allocation)?,
    };
    *receiver = candidate;
    Ok(relocation)
}

pub fn import_static_value_graph(
    graph: &StaticValueGraphV1,
    types: &crate::types::store::TypeStore,
    type_relocation: &TypeRelocation,
    data: &DataSemanticTable,
    enums: &EnumSemanticTable,
    resolve_declaration: DeclarationResolver<'_>,
    resolve_variant: VariantResolver<'_>,
    limits: &ValidationLimits,
) -> Result<(StaticValueStore, StaticRelocation), ArtifactError> {
    let mut allocations = AllocationBudget::new(limits.max_decoded_section_bytes as usize);
    import_static_value_graph_with_allocation_budget(
        graph,
        types,
        type_relocation,
        data,
        enums,
        &|decl, _| resolve_declaration(decl),
        &|var, _| resolve_variant(var),
        limits,
        &mut allocations,
    )
}

/// Relocation callbacks for one type graph's paired value graph (P2 §5.1).
///
/// Each type-graph reader memoizes values and types and rejects cycles that pass
/// through both graphs; [`reconstruct_paired_value`] builds one node from them.
pub(crate) trait PairedValueSource {
    /// The relocated child value.
    fn paired_value(&mut self, id: ArtifactStaticValueId) -> Result<StaticValueRef, ArtifactError>;
    /// The relocated type a value mentions.
    fn paired_type(&mut self, id: ArtifactTypeId) -> Result<TypeId, ArtifactError>;
    /// The declaration a data value belongs to.
    fn paired_declaration(&mut self, reference: &StableDeclarationRef) -> Result<DeclarationId, ArtifactError>;
    /// An authenticated module identity retained by an identity-bearing value.
    fn paired_module(&mut self, reference: &StableModuleRef) -> Result<crate::identity::ModuleId, ArtifactError>;
    /// An authenticated callable identity retained as acquisition evidence.
    fn paired_callable(&mut self, reference: &StableCallableRef) -> Result<crate::identity::CallableId, ArtifactError>;
    /// The variant identity of an enum value.
    fn paired_variant(&mut self, reference: &StableVariantRef) -> Result<VariantId, ArtifactError>;
    /// The allocation budget of the enclosing import.
    fn paired_budget(&mut self) -> &mut AllocationBudget;
    fn paired_normalize_selector_slots(
        &mut self,
        owner: &DeclarationId,
        components: &mut [(crate::identity::DataComponentId, StaticValueRef)],
    ) -> Result<(), ArtifactError>;
    /// The store that receives the reconstructed values.
    fn paired_store(&mut self) -> &mut StaticValueStore;
}

/// Reconstructs one value of a type graph's paired value graph.
///
/// Type references are checked afterwards by `TypeStore::validate_paired_values`,
/// because a value can be relocated before the types it mentions are complete.
pub(crate) fn reconstruct_paired_value(
    graph: &StaticValueGraphV1,
    id: ArtifactStaticValueId,
    source: &mut dyn PairedValueSource,
    limits: &ValidationLimits,
) -> Result<StaticValueRef, ArtifactError> {
    fn row<'rows, T>(rows: &'rows [T], index: u32, family: &str) -> Result<&'rows T, ArtifactError> {
        rows.get(index as usize)
            .ok_or_else(|| referential(format!("paired static {family} {index} is out of range")))
    }
    fn children(source: &mut dyn PairedValueSource, ids: impl IntoIterator<Item = ArtifactStaticValueId>) -> Result<Vec<StaticValueRef>, ArtifactError> {
        ids.into_iter().map(|child| source.paired_value(child)).collect()
    }
    Ok(match row(&graph.values, id.0, "value")? {
        StaticValueV1::Unit => source.paired_store().intern_unit(),
        StaticValueV1::Bool { value } => source.paired_store().intern_bool(*value),
        StaticValueV1::Char { scalar } => {
            let value = char::from_u32(*scalar).ok_or_else(|| referential("invalid static character scalar"))?;
            source.paired_store().intern_char(value)
        }
        StaticValueV1::Int { decimal } => {
            let value = crate::types::store::artifact::integer_in_with_allocation_budget(decimal, limits, source.paired_budget())?;
            source.paired_store().intern_int(value.to_bigint())
        }
        StaticValueV1::Float { bits } => source.paired_store().intern_float(StaticFloat::from_bits(*bits)),
        StaticValueV1::Range { .. } => return Err(referential("native Range is not admitted as a paired type value")),
        StaticValueV1::String { id } => {
            let spelling = row(&graph.strings, id.0, "string")?;
            source.paired_store().intern_string(spelling)
        }
        StaticValueV1::Symbol { id } => {
            let spelling = row(&graph.symbols, id.0, "symbol")?;
            source.paired_store().intern_symbol(spelling)
        }
        StaticValueV1::SelectorPattern { encoded } => {
            let pattern = telos_common::selector::SelectorPattern::try_decode_pattern(encoded).map_err(|_| referential("invalid static selector pattern"))?;
            source.paired_store().intern_selector_pattern(pattern)
        }
        StaticValueV1::Type { ty } | StaticValueV1::StaticTerm { ty } => {
            let ty = source.paired_type(*ty)?;
            source.paired_store().intern_type_reconstructed(ty)
        }
        StaticValueV1::TestCarrier { ty } => {
            let ty = source.paired_type(*ty)?;
            source.paired_store().intern_test_carrier_reconstructed(ty)
        }
        StaticValueV1::Tuple { id } => {
            let wire = row(&graph.tuples, id.0, "tuple")?;
            let lanes = tuple_lane_row(graph, *id);
            let positional_len = lanes.map_or(wire.len(), |lanes| lanes.positional_len as usize);
            let positionals = children(source, wire[..positional_len].iter().copied())?;
            let mut labeled = Vec::with_capacity(lanes.map_or(0, |lanes| lanes.labels.len()));
            if let Some(lanes) = lanes {
                for (label, child) in lanes.labels.iter().zip(&wire[positional_len..]) {
                    let value = source.paired_value(*child)?;
                    let spelling = row(&graph.symbols, label.0, "Tuple label")?;
                    let symbol = source.paired_store().intern_symbol_id(spelling);
                    labeled.push((symbol, value));
                }
            }
            source.paired_store().intern_tuple_lanes(positionals, labeled).map_err(store_error)?
        }
        StaticValueV1::Sequence { id } => {
            let wire = row(&graph.sequences, id.0, "sequence")?;
            let elements = children(source, wire.elements.iter().copied())?;
            let result_type = source.paired_type(wire.result_type)?;
            let family = match wire.family {
                SequenceFamilyV1::Array => StaticSequenceFamily::Array,
                SequenceFamilyV1::Vector => StaticSequenceFamily::Vector,
            };
            source
                .paired_store()
                .intern_sequence_reconstructed(family, result_type, elements)
                .map_err(store_error)?
        }
        StaticValueV1::Record { id } => {
            let wire = row(&graph.records, id.0, "record")?;
            let mut fields = Vec::with_capacity(wire.len());
            for field in wire {
                let value = source.paired_value(field.value)?;
                fields.push((key_from_wire_budgeted(&field.key, limits, source.paired_budget())?, value));
            }
            source.paired_store().intern_record(fields).map_err(store_error)?
        }
        StaticValueV1::Data { id } => {
            let wire = row(&graph.data_values, id.0, "data")?;
            if wire.owner != wire.constructor_owner {
                return Err(referential("paired static data constructor has a foreign owner"));
            }
            let owner = source.paired_declaration(&wire.owner)?;
            let values = children(source, wire.components.iter().map(|component| component.value))?;
            let mut components: Vec<_> = wire
                .components
                .iter()
                .zip(values)
                .map(|(component, value)| (crate::identity::DataComponentId::new(owner.clone(), component.index), value))
                .collect();
            let result_type = source.paired_type(wire.result_type)?;
            source.paired_normalize_selector_slots(&owner, &mut components)?;
            source
                .paired_store()
                .intern_data_reconstructed(owner.clone(), crate::identity::DataConstructorId::new(owner), result_type, components)
                .map_err(store_error)?
        }
        StaticValueV1::Variant { id } => {
            let wire = row(&graph.variant_values, id.0, "variant")?;
            let variant = source.paired_variant(&wire.variant)?;
            let values = children(source, wire.fields.iter().map(|field| field.value))?;
            let fields = wire
                .fields
                .iter()
                .zip(values)
                .map(|(field, value)| (crate::identity::VariantFieldId::new(variant.clone(), field.index), value))
                .collect();
            let result_type = source.paired_type(wire.result_type)?;
            source
                .paired_store()
                .intern_variant_reconstructed(variant, result_type, fields)
                .map_err(store_error)?
        }
        StaticValueV1::Pack { id } => {
            let slice = row(&graph.packs, id.0, "pack")?;
            let backing = row(&graph.pack_backings, slice.backing.0, "pack backing")?;
            let positionals = children(source, backing.positionals.iter().copied())?;
            let labeled_values = children(source, backing.labeled_values.iter().copied())?;
            let mut labels = Vec::with_capacity(backing.labels.len());
            for label in &backing.labels {
                let spelling = row(&graph.symbols, label.0, "pack label")?;
                labels.push(source.paired_store().intern_symbol_id(spelling));
            }
            let store = source.paired_store();
            let backing = store
                .intern_pack_backing_reconstructed(StaticPackBacking {
                    positionals: positionals.into_boxed_slice(),
                    labels: labels.into_boxed_slice(),
                    labeled_values: labeled_values.into_boxed_slice(),
                })
                .map_err(store_error)?;
            store
                .intern_pack_slice_reconstructed(StaticPackData {
                    backing,
                    positional_start: slice.positional_start,
                    positional_len: slice.positional_len,
                    labeled_start: slice.labeled_start,
                    labeled_len: slice.labeled_len,
                })
                .map_err(store_error)?
        }
        StaticValueV1::BoundFamily {
            allocation_module,
            allocation_owner,
            allocation_revision,
            ordinal,
            receiver,
            receiver_type,
            family_type,
            spec,
            viewer,
            members,
        } => {
            let receiver = source.paired_value(*receiver)?;
            let receiver_type = source.paired_type(*receiver_type)?;
            let family_type = source.paired_type(*family_type)?;
            let allocation_module = source.paired_module(allocation_module)?;
            let viewer = source.paired_module(viewer)?;
            let spec = crate::artifact::import::import_behavioral_family_spec_with_allocation_budget(spec, source.paired_budget())?;
            let mut relocated_members = source
                .paired_budget()
                .vector::<crate::identity::CallableId>(members.len())
                .map_err(ArtifactError::Allocation)?;
            for member in members {
                relocated_members.push(source.paired_callable(member)?);
            }
            let members = source.paired_budget().boxed_slice(relocated_members).map_err(ArtifactError::Allocation)?;
            source
                .paired_store()
                .intern_bound_family(crate::static_value::StaticBoundFamily {
                    allocation: crate::static_eval::StaticAllocationId {
                        root: crate::static_eval::StaticEvaluationRoot {
                            owner_module: allocation_module,
                            owner: *allocation_owner,
                            revision: *allocation_revision,
                        },
                        ordinal: *ordinal,
                    },
                    receiver,
                    receiver_type,
                    family_type,
                    spec,
                    viewer,
                    members,
                })
                .map_err(store_error)?
        }
    })
}

fn key_from_wire_budgeted(key: &FieldKeyV1, limits: &ValidationLimits, allocations: &mut AllocationBudget) -> Result<FieldKey, ArtifactError> {
    Ok(match key {
        FieldKeyV1::Symbol { value } => FieldKey::Symbol(allocations.arc_str(value).map_err(ArtifactError::Allocation)?),
        FieldKeyV1::String { value } => FieldKey::String(allocations.arc_str(value).map_err(ArtifactError::Allocation)?),
        FieldKeyV1::Int { decimal } => {
            let value = crate::types::store::artifact::integer_in_with_allocation_budget(decimal, limits, allocations)?;
            FieldKey::int(value)
        }
        FieldKeyV1::Bool { value } => FieldKey::bool(*value),
    })
}

fn tuple_lane_row(graph: &StaticValueGraphV1, id: ArtifactStaticTupleId) -> Option<&StaticTupleLaneV1> {
    graph
        .tuple_lanes
        .rows
        .binary_search_by_key(&id.0, |row| row.tuple.0)
        .ok()
        .and_then(|index| graph.tuple_lanes.rows.get(index))
}

fn referential(message: impl Into<String>) -> ArtifactError {
    ValidationError::ReferentialIntegrity(message.into()).into()
}

fn store_error(error: StaticValueStoreError) -> ArtifactError {
    ValidationError::ReferentialIntegrity(error.to_string()).into()
}

#[cfg(test)]
mod shared_static_store_tests {
    use super::*;
    use crate::data_semantics::{
        DataComponentSemantic, DataConstructorParameter, DataConstructorSignature, DataProductContribution, DataProductShapeTemplate, DataShape,
    };
    use crate::declaration_type::{DeclaredTypeBasis, DeclaredTypeFact};
    use crate::enum_semantics::{AlgebraicCasePayloadKind, VariantShape, VariantVisibility};
    use crate::identity::DataConstructorId;
    use crate::metadata::stable_identity::{to_stable_declaration_with_context, to_stable_variant_with_context};
    use crate::types::evidence::{EvidenceOrigin, TypeKnowledge};
    use crate::types::store::TypeStore;
    use crate::types::store::artifact::TypeExportContext;
    use telos_common::{modifier::Visibility, selector::Selector};
    use telos_compiler_artifact::semantic::type_store::{CanonicalRootFamilyTag, StableOwnerRef, TypeGraphV1};
    use telos_modules::ModuleId;

    fn shared_types(limits: &ValidationLimits, allocations: &mut AllocationBudget) -> (TypeStore, TypeRelocation) {
        let source = TypeStore::new();
        let project_identity_projects_1 = telos_modules::ProjectUniverse::new();
        let graph = source
            .project_artifact(
                limits,
                crate::metadata::stable_identity::StableIdentityContext::new(&project_identity_projects_1),
            )
            .unwrap();
        let mut receiver = TypeStore::new();
        let relocation =
            TypeStore::import_type_graph_into_store_with_owner_catalog_and_allocation_budget(&mut receiver, &graph, None, limits, allocations).unwrap();
        (receiver, relocation)
    }

    fn no_declaration(stable: &StableDeclarationRef, allocations: &mut AllocationBudget) -> Result<DeclarationId, ArtifactError> {
        crate::artifact::import::import_stable_declaration_with_allocation_budget(stable, allocations)
    }

    fn no_variant(stable: &StableVariantRef, allocations: &mut AllocationBudget) -> Result<VariantId, ArtifactError> {
        crate::artifact::import::import_stable_variant_with_allocation_budget(stable, allocations)
    }

    fn selector_test_variant(
        types: &mut TypeStore,
        values: &mut StaticValueStore,
        key: telos_native_meta::UniverseKey,
        name: &str,
    ) -> (VariantInfo, StaticValueRef) {
        let owner = crate::core_surface::universe_declaration(key);
        let enum_type = types.nominal_type(owner.clone());
        let variant = VariantId::new(owner, Selector::getter(name).unwrap());
        let exact_case = types.exact_case_type(&variant, enum_type).unwrap();
        let info = VariantInfo {
            id: variant.clone(),
            type_handle: types.intern_variant_identity(variant),
            family: None,
            shape: VariantShape::Singleton,
            payload_kind: AlgebraicCasePayloadKind::Singleton,
            fields: Vec::new().into_boxed_slice(),
            result_type_template: enum_type,
            exact_case_template: exact_case,
            case_environment: crate::types::case_environment::CaseTypeEnvironment::default(),
            constructor: None,
            visibility: VariantVisibility::default(),
            source: None,
        };
        let value = values
            .intern_variant(
                &info,
                crate::algebraic_semantics::AlgebraicStaticCapability::DeclaredConst,
                exact_case,
                Vec::new(),
                types,
            )
            .unwrap();
        (info, value)
    }

    #[test]
    fn selector_frozen_graph_round_trips_and_rejects_a_slot_view() {
        let limits = ValidationLimits::default();
        let owner = crate::core_surface::universe_declaration(telos_native_meta::UniverseKey::Selector);
        let mut types = TypeStore::new();
        let ty = types.nominal_type(owner.clone());
        let mut values = StaticValueStore::new();
        let (base_info, base) = selector_test_variant(&mut types, &mut values, telos_native_meta::UniverseKey::SelectorBase, "Subscript");
        let (kind_info, kind) = selector_test_variant(&mut types, &mut values, telos_native_meta::UniverseKey::SelectorKind, "SubscriptGet");
        let (slot_info, slot) = selector_test_variant(&mut types, &mut values, telos_native_meta::UniverseKey::SelectorSlot, "Positional");
        let slots_type = types
            .pack(vec![crate::types::store::TupleTypeElement::unlabeled(slot_info.result_type_template)].into_boxed_slice())
            .unwrap();
        let component_types = [base_info.result_type_template, kind_info.result_type_template, slots_type];
        let mut enums = EnumSemanticTable::new();
        for variant in [base_info, kind_info, slot_info] {
            enums.insert_enum(std::sync::Arc::new(crate::enum_semantics::EnumInfo {
                owner: variant.id.owner.clone(),
                root_form: variant.result_type_template,
                generic_signature: None,
                static_data: None,
                static_capability: crate::algebraic_semantics::AlgebraicStaticCapability::DeclaredConst,
                default_result_type: variant.result_type_template,
                variants: vec![variant.id.clone()].into_boxed_slice(),
                variant_families: Box::new([]),
                source: None,
            }));
            enums.insert_variant(std::sync::Arc::new(variant));
        }
        let components: Vec<_> = ["base", "kind", "slots"]
            .into_iter()
            .enumerate()
            .map(|(index, name)| DataComponentSemantic {
                id: crate::identity::DataComponentId::new(owner.clone(), index as u32),
                local_name: name.into(),
                external_label: Some(name.into()),
                declared_type: DeclaredTypeFact::from_knowledge_with_basis(
                    &TypeKnowledge::established(component_types[index], EvidenceOrigin::DeclarationSemantics),
                    DeclaredTypeBasis::DeclarationSemantics,
                ),
                source: None,
            })
            .collect();
        let parameters = components
            .iter()
            .map(|component| DataConstructorParameter {
                component: component.id.clone(),
                external_label: component.external_label.clone(),
                local_name: component.local_name.clone(),
                declared_type: component.declared_type.clone(),
            })
            .collect::<Vec<_>>();
        let info = DataInfo {
            owner: owner.clone(),
            root_form: ty,
            generic_signature: None,
            static_data: None,
            static_capability: crate::algebraic_semantics::AlgebraicStaticCapability::DeclaredConst,
            shape: DataShape::Record,
            components: components.clone().into_boxed_slice(),
            constructor: DataConstructorSignature {
                constructor: DataConstructorId::new(owner.clone()),
                visibility: Visibility::Internal,
                parameters: parameters.into_boxed_slice(),
                result_type_template: ty,
                source: None,
            },
            shape_template: DataProductShapeTemplate {
                shape: DataShape::Record,
                contributions: components
                    .iter()
                    .cloned()
                    .map(DataProductContribution::Component)
                    .collect::<Vec<_>>()
                    .into_boxed_slice(),
            },
            constructor_template: None,
            source: None,
        };
        let slots = values.intern_pack(vec![slot], vec![]).unwrap();
        let selector = values
            .intern_data(
                &info,
                ty,
                vec![
                    (components[0].id.clone(), base),
                    (components[1].id.clone(), kind),
                    (components[2].id.clone(), slots),
                ],
                &types,
            )
            .unwrap();
        let projects = telos_modules::ProjectUniverse::new();
        let identity = StableIdentityContext::new(&projects);
        let mut type_export = TypeExportContext::new(&types, identity);
        let mut static_export = StaticExportContext::new(&values);
        static_export
            .register_root(
                CanonicalTypeRootKey {
                    family_tag: CanonicalRootFamilyTag::StaticValue,
                    owner: StableOwnerRef::Declaration(to_stable_declaration_with_context(&owner, &identity)),
                    product_subkey: 0,
                },
                selector,
            )
            .unwrap();
        static_export.register_type_roots(&values, &mut type_export, &limits).unwrap();
        type_export.close_graph(&types, &limits).unwrap();
        static_export.close_graph(&values, &type_export, &limits).unwrap();
        let type_graph = type_export.project_graph(&types, &limits).unwrap();
        let graph = static_export.project_graph(&values, &type_export, &limits).unwrap();
        let mut allocations = AllocationBudget::new(16 * 1024 * 1024);
        let mut receiver_types = types.clone();
        let relocation =
            TypeStore::import_type_graph_into_store_with_owner_catalog_and_allocation_budget(&mut receiver_types, &type_graph, None, &limits, &mut allocations)
                .unwrap();
        let lookup = TestContractLookup {
            data: Some((&owner, &info)),
            variant: None,
            variant_capability: crate::algebraic_semantics::AlgebraicStaticCapability::DeclaredConst,
        };
        let load = |graph: &StaticValueGraphV1, budget: &mut AllocationBudget| {
            import_static_value_graph_with_allocation_budget_and_contract_lookup(
                graph,
                &receiver_types,
                &relocation,
                &DataSemanticTable::new(),
                &enums,
                &lookup,
                &no_declaration,
                &no_variant,
                &limits,
                budget,
            )
        };
        let (loaded, map) = load(&graph, &mut allocations).unwrap();
        let root = graph.values.iter().position(|v| matches!(v, StaticValueV1::Data { .. })).unwrap();
        assert!(matches!(
            loaded.get(map.value(ArtifactStaticValueId(root as u32)).unwrap()).unwrap(),
            StaticValueData::Data(_)
        ));
        let mut legacy = graph.clone();
        let pack = &mut legacy.packs[0];
        let backing = &mut legacy.pack_backings[pack.backing.0 as usize];
        backing.positionals.insert(0, backing.positionals[0]);
        pack.positional_start = 1;
        let error = load(&legacy, &mut allocations).unwrap_err();
        assert!(error.to_string().contains("noncanonical Selector slot Pack"), "{error}");

        let mut receiving_values = StaticValueStore::new();
        let mut import = |input: &StaticValueGraphV1| {
            import_static_value_graph_into_store_with_allocation_budget_and_contract_lookup(
                &mut receiving_values,
                input,
                &receiver_types,
                &relocation,
                &DataSemanticTable::new(),
                &enums,
                &lookup,
                &no_declaration,
                &no_variant,
                &limits,
                &mut allocations,
            )
            .unwrap()
            .value(ArtifactStaticValueId(root as u32))
            .unwrap()
        };
        assert_eq!(import(&graph), import(&legacy));

        let backing = values.intern_pack(vec![slot, slot], vec![]).unwrap();
        let view = values.intern_pack_slice(backing, 1, 1, 0, 0).unwrap();
        let mut flat_components = vec![
            (components[0].id.clone(), base),
            (components[1].id.clone(), kind),
            (components[2].id.clone(), slots),
        ];
        let mut slice_components = vec![
            (components[0].id.clone(), base),
            (components[1].id.clone(), kind),
            (components[2].id.clone(), view),
        ];
        let mut empty_budget = AllocationBudget::new(0);
        normalize_selector_slots_budgeted(&mut values, &owner, &mut flat_components, &mut empty_budget).unwrap();
        assert!(matches!(
            normalize_selector_slots_budgeted(&mut values, &owner, &mut slice_components, &mut empty_budget),
            Err(ArtifactError::Allocation(_))
        ));
    }

    struct TestContractLookup<'a> {
        data: Option<(&'a DeclarationId, &'a DataInfo)>,
        variant: Option<(&'a VariantId, &'a VariantInfo)>,
        variant_capability: crate::algebraic_semantics::AlgebraicStaticCapability,
    }

    impl StaticValueContractLookup for TestContractLookup<'_> {
        fn data_info(&self, owner: &DeclarationId) -> Option<&DataInfo> {
            self.data.filter(|(candidate, _)| *candidate == owner).map(|(_, info)| info)
        }

        fn variant_info(&self, variant: &VariantId) -> Option<&VariantInfo> {
            self.variant.filter(|(candidate, _)| *candidate == variant).map(|(_, info)| info)
        }

        fn enum_static_capability(&self, owner: &DeclarationId) -> Option<crate::algebraic_semantics::AlgebraicStaticCapability> {
            self.variant.filter(|(variant, _)| &variant.owner == owner).map(|_| self.variant_capability)
        }
    }

    fn dependency_value_graph(limits: &ValidationLimits) -> (TypeStore, TypeGraphV1, StaticValueGraphV1, DataInfo, VariantInfo, DeclarationId, VariantId) {
        let mut types = TypeStore::new();
        let data_owner = DeclarationId::new(ModuleId::universe_root(), "DependencyRecord".into());
        let data_type = types.nominal_type(data_owner.clone());
        let enum_owner = DeclarationId::new(ModuleId::universe_root(), "DependencyChoice".into());
        let enum_type = types.nominal_type(enum_owner.clone());
        let variant = VariantId::new(enum_owner.clone(), Selector::getter("Empty").unwrap());
        let exact_case = types.exact_case_type(&variant, enum_type).unwrap();

        let data_info = DataInfo {
            owner: data_owner.clone(),
            root_form: data_type,
            generic_signature: None,
            static_data: None,
            static_capability: crate::algebraic_semantics::AlgebraicStaticCapability::DeclaredConst,
            shape: DataShape::Tuple,
            components: Vec::new().into_boxed_slice(),
            constructor: DataConstructorSignature {
                constructor: DataConstructorId::new(data_owner.clone()),
                visibility: Visibility::Public,
                parameters: Vec::new().into_boxed_slice(),
                result_type_template: data_type,
                source: None,
            },
            shape_template: DataProductShapeTemplate {
                shape: DataShape::Tuple,
                contributions: Vec::new().into_boxed_slice(),
            },
            constructor_template: None,
            source: None,
        };
        let variant_info = VariantInfo {
            id: variant.clone(),
            type_handle: types.intern_variant_identity(variant.clone()),
            family: None,
            shape: VariantShape::Singleton,
            payload_kind: AlgebraicCasePayloadKind::Singleton,
            fields: Vec::new().into_boxed_slice(),
            result_type_template: enum_type,
            exact_case_template: exact_case,
            case_environment: crate::types::case_environment::CaseTypeEnvironment::default(),
            constructor: None,
            visibility: VariantVisibility::default(),
            source: None,
        };
        let mut values = StaticValueStore::new();
        let data_value = values.intern_data(&data_info, data_type, Vec::new(), &types).unwrap();
        let variant_value = values
            .intern_variant(
                &variant_info,
                crate::algebraic_semantics::AlgebraicStaticCapability::DeclaredConst,
                exact_case,
                Vec::new(),
                &types,
            )
            .unwrap();

        let projects = telos_modules::ProjectUniverse::new();
        let identity = StableIdentityContext::new(&projects);
        let mut type_export = TypeExportContext::new(&types, identity);
        let mut static_export = StaticExportContext::new(&values);
        static_export
            .register_root(
                CanonicalTypeRootKey {
                    family_tag: CanonicalRootFamilyTag::StaticValue,
                    owner: StableOwnerRef::Declaration(to_stable_declaration_with_context(&data_owner, &identity)),
                    product_subkey: 0,
                },
                data_value,
            )
            .unwrap();
        static_export
            .register_root(
                CanonicalTypeRootKey {
                    family_tag: CanonicalRootFamilyTag::StaticValue,
                    owner: StableOwnerRef::Variant(to_stable_variant_with_context(&variant, &identity)),
                    product_subkey: 1,
                },
                variant_value,
            )
            .unwrap();
        static_export.register_type_roots(&values, &mut type_export, limits).unwrap();
        type_export.close_graph(&types, limits).unwrap();
        static_export.close_graph(&values, &type_export, limits).unwrap();
        let type_graph = type_export.project_graph(&types, limits).unwrap();
        let static_graph = static_export.project_graph(&values, &type_export, limits).unwrap();
        (types, type_graph, static_graph, data_info, variant_info, data_owner, variant)
    }

    fn imported_dependency_value_graph(
        limits: &ValidationLimits,
        allocations: &mut AllocationBudget,
    ) -> (TypeStore, TypeRelocation, StaticValueGraphV1, DataInfo, VariantInfo, DeclarationId, VariantId) {
        let (source_types, type_graph, static_graph, data_info, variant_info, data_owner, variant) = dependency_value_graph(limits);
        let mut receiving_types = source_types.clone();
        let type_relocation =
            TypeStore::import_type_graph_into_store_with_owner_catalog_and_allocation_budget(&mut receiving_types, &type_graph, None, limits, allocations)
                .unwrap();
        (receiving_types, type_relocation, static_graph, data_info, variant_info, data_owner, variant)
    }

    #[test]
    fn bound_family_graph_round_trip_preserves_allocations_and_aliases() {
        let module = ModuleId::universe_root();
        let source: std::sync::Arc<str> = std::sync::Arc::from(
            r#"
const data Counter(_ count: Int)
const counter = Counter(42)
const first = &counter.count
const second = &counter.count
const alias = first
"#,
        );
        let parsed = telos_ast::parse_source(&source, 0).unwrap();
        let snapshot = crate::analyze_single_module(module.clone(), source, std::sync::Arc::new(parsed))
            .unwrap()
            .snapshot;
        assert!(!snapshot.has_errors());
        let root = |name| {
            snapshot
                .static_constant(&crate::static_constant::StaticConstantId::new(module.clone(), name))
                .and_then(|product| product.value)
                .expect("reduced Family")
        };
        let roots = [root("first"), root("second"), root("alias")];
        let limits = ValidationLimits::default();
        let projects = telos_modules::ProjectUniverse::new();
        let identity = StableIdentityContext::new(&projects);
        let types = snapshot.store.as_ref();
        let values = snapshot.static_values.as_ref();
        let mut type_export = TypeExportContext::new(types, identity);
        let mut static_export = StaticExportContext::new(values);
        let owner = StableOwnerRef::Declaration(to_stable_declaration_with_context(
            &DeclarationId::new(module.clone(), "Counter".into()),
            &identity,
        ));
        for (index, value) in roots.iter().enumerate() {
            static_export
                .register_root(
                    CanonicalTypeRootKey {
                        family_tag: CanonicalRootFamilyTag::StaticValue,
                        owner: owner.clone(),
                        product_subkey: index as u32,
                    },
                    *value,
                )
                .unwrap();
        }
        static_export.register_type_roots(values, &mut type_export, &limits).unwrap();
        type_export.close_graph(types, &limits).unwrap();
        static_export.close_graph(values, &type_export, &limits).unwrap();
        let type_graph = type_export.project_graph(types, &limits).unwrap();
        let graph = static_export.project_graph(values, &type_export, &limits).unwrap();
        let ids = roots.map(|value| static_export.value(value).unwrap());
        assert_eq!(ids[0], ids[2]);
        assert_ne!(ids[0], ids[1]);
        let bytes = graph.encode().unwrap();
        let graph = StaticValueGraphV1::decode(&bytes, &limits).unwrap();
        let mut budget = AllocationBudget::new(16 * 1024 * 1024);
        let mut receiving_types = types.clone();
        let relocation =
            TypeStore::import_type_graph_into_store_with_owner_catalog_and_allocation_budget(&mut receiving_types, &type_graph, None, &limits, &mut budget)
                .unwrap();
        let mut receiving_values = StaticValueStore::new();
        let import = |receiver: &mut StaticValueStore, budget: &mut AllocationBudget| {
            import_static_value_graph_into_store_with_allocation_budget(
                receiver,
                &graph,
                &receiving_types,
                &relocation,
                &snapshot.data_semantics,
                &snapshot.enum_semantics,
                &no_declaration,
                &no_variant,
                &limits,
                budget,
            )
            .unwrap()
        };
        let map = import(&mut receiving_values, &mut budget);
        let relocated = ids.map(|id| map.value(id).unwrap());
        assert_eq!(relocated[0], relocated[2]);
        assert_ne!(relocated[0], relocated[1]);
        for (original, imported) in roots.iter().zip(relocated) {
            let StaticValueData::BoundFamily(expected) = values.get(*original).unwrap() else {
                unreachable!()
            };
            let StaticValueData::BoundFamily(actual) = receiving_values.get(imported).unwrap() else {
                unreachable!()
            };
            assert_eq!(actual.allocation, expected.allocation);
            assert_eq!(actual.viewer, expected.viewer);
            assert_eq!(actual.spec, expected.spec);
            assert_eq!(actual.members, expected.members);
            assert_eq!(actual.family_type, expected.family_type);
            assert_eq!(actual.receiver_type, expected.receiver_type);
        }
        let map = import(&mut receiving_values, &mut budget);
        assert_eq!(ids.map(|id| map.value(id).unwrap()), relocated);

        // A conflicting allocation must not publish even the receiver copied
        // before the conflict is discovered.
        let StaticValueData::BoundFamily(original) = values.get(roots[0]).unwrap() else {
            panic!("expected Family")
        };
        let mut conflicting_values = StaticValueStore::new();
        let mut conflicting_family = (**original).clone();
        conflicting_family.receiver = conflicting_values.intern_unit();
        let conflicting = conflicting_values.intern_bound_family(conflicting_family).unwrap();
        let before = receiving_values.len();
        let retained = receiving_values.get(relocated[0]).unwrap().clone();
        let result = receiving_values.import_value_metered(
            &conflicting_values,
            conflicting,
            |_, _| Ok::<_, crate::static_value::StaticValueStoreError>(()),
            || Ok(()),
        );
        assert_eq!(result, Err(crate::static_value::StaticValueStoreError::ConflictingAllocation));
        assert_eq!(receiving_values.len(), before);
        assert_eq!(receiving_values.get(relocated[0]).unwrap(), &retained);

        let (frozen, frozen_map) = import_static_value_graph_with_allocation_budget(
            &graph,
            &receiving_types,
            &relocation,
            &snapshot.data_semantics,
            &snapshot.enum_semantics,
            &no_declaration,
            &no_variant,
            &limits,
            &mut budget,
        )
        .unwrap();
        for (mut store, id) in [(receiving_values, relocated[0]), (frozen, frozen_map.value(ids[0]).unwrap())] {
            let StaticValueData::BoundFamily(node) = store.get(id).unwrap() else {
                panic!("expected Family")
            };
            let mut family = (**node).clone();
            assert_eq!(store.intern_bound_family(family.clone()).unwrap(), id);
            family.receiver = store.intern_unit();
            assert_eq!(
                store.intern_bound_family(family),
                Err(crate::static_value::StaticValueStoreError::ConflictingAllocation)
            );
        }
    }

    #[test]
    fn static_range_sv6_relocates_and_reuses_exact_payload() {
        use telos_compiler_artifact::semantic::static_value::{StaticRangeBoundV1, StaticTupleLaneRowsV1};
        use telos_type_meta::range_value::{StaticRange, StaticRangeBound};
        let limits = ValidationLimits::default();
        let mut allocations = AllocationBudget::new(16 * 1024 * 1024);
        let (mut types, relocation) = shared_types(&limits, &mut allocations);
        let range_ty = types.nominal_type(crate::core_surface::universe_declaration(telos_native_meta::UniverseKey::Range));
        let decimal = "-184467440737095516160000";
        let payload = StaticRange::try_new(
            Some(StaticRangeBound::Int(decimal.parse().unwrap())),
            Some(StaticRangeBound::FloatBits((-0.0f64).to_bits())),
            true,
        )
        .unwrap();
        let graph = StaticValueGraphV1 {
            values: vec![StaticValueV1::Range {
                lower: Some(StaticRangeBoundV1::Int { decimal: decimal.into() }),
                upper: Some(StaticRangeBoundV1::Float { bits: (-0.0f64).to_bits() }),
                inclusive: true,
            }],
            tuple_lanes: StaticTupleLaneRowsV1 { rows: vec![], present: true },
            ..Default::default()
        };
        let graph = StaticValueGraphV1::decode(&graph.encode().unwrap(), &limits).unwrap();
        let mut receiver = StaticValueStore::new();
        let data = DataSemanticTable::new();
        let enums = EnumSemanticTable::new();
        let load = |receiver: &mut StaticValueStore, graph: &StaticValueGraphV1, budget: &mut AllocationBudget| {
            import_static_value_graph_into_store_with_allocation_budget(
                receiver,
                graph,
                &types,
                &relocation,
                &data,
                &enums,
                &no_declaration,
                &no_variant,
                &limits,
                budget,
            )
        };
        let first = load(&mut receiver, &graph, &mut allocations).unwrap().value(ArtifactStaticValueId(0)).unwrap();
        assert_eq!(receiver.get(first).unwrap(), &StaticValueData::Range(Box::new(payload.clone())));
        let second = load(&mut receiver, &graph, &mut allocations).unwrap().value(ArtifactStaticValueId(0)).unwrap();
        assert_eq!(first, second);
        let before = receiver.value_count();
        let mut hostile = graph.clone();
        hostile.values[0] = StaticValueV1::Range {
            lower: None,
            upper: None,
            inclusive: true,
        };
        assert!(load(&mut receiver, &hostile, &mut allocations).is_err());
        assert_eq!(receiver.value_count(), before);
        let mut zero = AllocationBudget::new(0);
        assert!(load(&mut receiver, &graph, &mut zero).is_err());
        assert_eq!(receiver.value_count(), before);
        assert_eq!(receiver.static_value_type(first, &mut types, &data, &enums).unwrap(), range_ty);
        assert_eq!(types.value_argument(&receiver, first), Err(StaticValueStoreError::NotATypeArgument));
        assert_eq!(types.exact(&receiver, first), Err(StaticValueStoreError::NotATypeArgument));

        // Re-export the relocated leaf through the production graph root
        // census rather than relying solely on synthetic wire rows.
        let projects = telos_modules::ProjectUniverse::new();
        let identity = crate::metadata::stable_identity::StableIdentityContext::new(&projects);
        let owner = crate::core_surface::universe_declaration(telos_native_meta::UniverseKey::Range);
        let mut type_export = TypeExportContext::new(&types, identity);
        let mut static_export = StaticExportContext::new(&receiver);
        static_export
            .register_root(
                CanonicalTypeRootKey {
                    family_tag: CanonicalRootFamilyTag::StaticValue,
                    owner: StableOwnerRef::Declaration(to_stable_declaration_with_context(&owner, &identity)),
                    product_subkey: 0,
                },
                first,
            )
            .unwrap();
        static_export.register_type_roots(&receiver, &mut type_export, &limits).unwrap();
        type_export.close_graph(&types, &limits).unwrap();
        static_export.close_graph(&receiver, &type_export, &limits).unwrap();
        let exported = static_export.project_graph(&receiver, &type_export, &limits).unwrap();
        assert_eq!(exported, graph);
        let (frozen, mapping) = import_static_value_graph_with_allocation_budget(
            &exported,
            &types,
            &relocation,
            &data,
            &enums,
            &no_declaration,
            &no_variant,
            &limits,
            &mut allocations,
        )
        .unwrap();
        assert_eq!(
            frozen.get(mapping.value(ArtifactStaticValueId(0)).unwrap()).unwrap(),
            &StaticValueData::Range(Box::new(payload))
        );
    }

    #[test]
    fn shared_static_receiver_reuses_native_values_on_reimport() {
        let limits = ValidationLimits::default();
        let mut allocations = AllocationBudget::new(16 * 1024 * 1024);
        let (types, type_relocation) = shared_types(&limits, &mut allocations);
        let graph = StaticValueGraphV1 {
            values: vec![
                StaticValueV1::Unit,
                StaticValueV1::Bool { value: true },
                StaticValueV1::Tuple { id: ArtifactStaticTupleId(0) },
            ],
            strings: vec![],
            symbols: vec![],
            tuples: vec![vec![ArtifactStaticValueId(0), ArtifactStaticValueId(1)]],
            sequences: vec![],
            records: vec![],
            data_values: vec![],
            variant_values: vec![],
            pack_backings: vec![],
            packs: vec![],
            tuple_lanes: Default::default(),
        };
        let data = DataSemanticTable::new();
        let enums = EnumSemanticTable::new();
        let mut receiver = StaticValueStore::new();

        let first = import_static_value_graph_into_store_with_allocation_budget(
            &mut receiver,
            &graph,
            &types,
            &type_relocation,
            &data,
            &enums,
            &no_declaration,
            &no_variant,
            &limits,
            &mut allocations,
        )
        .unwrap();
        let tuple = first.value(ArtifactStaticValueId(2)).unwrap();
        let counts = (receiver.value_count(), receiver.tuple_count(), receiver.symbol_count());

        let second = import_static_value_graph_into_store_with_allocation_budget(
            &mut receiver,
            &graph,
            &types,
            &type_relocation,
            &data,
            &enums,
            &no_declaration,
            &no_variant,
            &limits,
            &mut allocations,
        )
        .unwrap();
        assert_eq!(second.value(ArtifactStaticValueId(2)).unwrap(), tuple);
        assert_eq!(counts, (receiver.value_count(), receiver.tuple_count(), receiver.symbol_count()));
        first.verify_store(&receiver).unwrap();
        second.verify_store(&receiver).unwrap();
    }

    #[test]
    fn failed_shared_static_import_does_not_publish_partial_values() {
        let limits = ValidationLimits::default();
        let mut allocations = AllocationBudget::new(16 * 1024 * 1024);
        let (types, type_relocation) = shared_types(&limits, &mut allocations);
        let missing = crate::metadata::stable_identity::to_stable_declaration(&DeclarationId::new(ModuleId::universe_root(), "MissingStaticDataOwner".into()));
        let graph = StaticValueGraphV1 {
            values: vec![StaticValueV1::Unit, StaticValueV1::Data { id: ArtifactStaticDataId(0) }],
            strings: vec![],
            symbols: vec![],
            tuples: vec![],
            sequences: vec![],
            records: vec![],
            data_values: vec![StaticDataValueV1 {
                owner: missing.clone(),
                constructor_owner: missing,
                result_type: telos_compiler_artifact::semantic::type_store::ArtifactTypeId(0),
                components: vec![],
            }],
            variant_values: vec![],
            pack_backings: vec![],
            packs: vec![],
            tuple_lanes: Default::default(),
        };
        let data = DataSemanticTable::new();
        let enums = EnumSemanticTable::new();
        let mut receiver = StaticValueStore::new();
        let before = (
            receiver.value_count(),
            receiver.tuple_count(),
            receiver.data_value_count(),
            receiver.pack_count(),
        );

        assert!(
            import_static_value_graph_into_store_with_allocation_budget(
                &mut receiver,
                &graph,
                &types,
                &type_relocation,
                &data,
                &enums,
                &no_declaration,
                &no_variant,
                &limits,
                &mut allocations,
            )
            .is_err()
        );
        assert_eq!(
            before,
            (
                receiver.value_count(),
                receiver.tuple_count(),
                receiver.data_value_count(),
                receiver.pack_count(),
            ),
        );
    }

    #[test]
    fn imported_dependency_static_values_require_exact_borrowed_data_and_variant_contracts() {
        let limits = ValidationLimits::default();
        let mut allocations = AllocationBudget::new(16 * 1024 * 1024);
        let (types, type_relocation, graph, data_info, variant_info, data_owner, variant) = imported_dependency_value_graph(&limits, &mut allocations);
        let data = DataSemanticTable::new();
        let enums = EnumSemanticTable::new();
        let resolver = TestContractLookup {
            data: Some((&data_owner, &data_info)),
            variant: Some((&variant, &variant_info)),
            variant_capability: crate::algebraic_semantics::AlgebraicStaticCapability::DeclaredConst,
        };
        let data_value_id = ArtifactStaticValueId(
            u32::try_from(
                graph
                    .values
                    .iter()
                    .position(|value| matches!(value, StaticValueV1::Data { .. }))
                    .expect("data value row"),
            )
            .expect("artifact data value index"),
        );
        let variant_value_id = ArtifactStaticValueId(
            u32::try_from(
                graph
                    .values
                    .iter()
                    .position(|value| matches!(value, StaticValueV1::Variant { .. }))
                    .expect("variant value row"),
            )
            .expect("artifact variant value index"),
        );
        let mut receiver = StaticValueStore::new();

        let relocation = import_static_value_graph_into_store_with_allocation_budget_and_contract_lookup(
            &mut receiver,
            &graph,
            &types,
            &type_relocation,
            &data,
            &enums,
            &resolver,
            &no_declaration,
            &no_variant,
            &limits,
            &mut allocations,
        )
        .expect("exact borrowed dependency contracts authorize both static values");
        assert!(matches!(
            receiver.get(relocation.value(data_value_id).unwrap()).unwrap(),
            StaticValueData::Data(_)
        ));
        assert!(matches!(
            receiver.get(relocation.value(variant_value_id).unwrap()).unwrap(),
            StaticValueData::Variant(_)
        ));

        let mut runtime_data = data_info.clone();
        runtime_data.static_capability = crate::algebraic_semantics::AlgebraicStaticCapability::RuntimeOnly;
        let runtime_data_lookup = TestContractLookup {
            data: Some((&data_owner, &runtime_data)),
            variant: Some((&variant, &variant_info)),
            variant_capability: crate::algebraic_semantics::AlgebraicStaticCapability::DeclaredConst,
        };
        let runtime_variant_lookup = TestContractLookup {
            data: Some((&data_owner, &data_info)),
            variant: Some((&variant, &variant_info)),
            variant_capability: crate::algebraic_semantics::AlgebraicStaticCapability::RuntimeOnly,
        };
        for (lookup, expected) in [
            (&runtime_data_lookup, "runtime-only data owner"),
            (&runtime_variant_lookup, "runtime-only variant owner"),
        ] {
            let mut rejected_receiver = StaticValueStore::new();
            let error = import_static_value_graph_into_store_with_allocation_budget_and_contract_lookup(
                &mut rejected_receiver,
                &graph,
                &types,
                &type_relocation,
                &data,
                &enums,
                lookup,
                &no_declaration,
                &no_variant,
                &limits,
                &mut allocations,
            )
            .unwrap_err();
            assert!(error.to_string().contains(expected), "{error}");
        }

        let mut empty_receiver = StaticValueStore::new();
        let error = import_static_value_graph_into_store_with_allocation_budget_and_contract_lookup(
            &mut empty_receiver,
            &graph,
            &types,
            &type_relocation,
            &data,
            &enums,
            &EmptyStaticValueContractLookup,
            &no_declaration,
            &no_variant,
            &limits,
            &mut allocations,
        )
        .unwrap_err();
        assert!(error.to_string().contains("static data owner has no loaded contract"));

        let wrong_data_owner = DeclarationId::new(ModuleId::universe_root(), "WrongDependencyRecord".into());
        let wrong_variant = VariantId::new(variant.owner.clone(), Selector::getter("WrongCase").unwrap());
        let wrong_data_lookup = TestContractLookup {
            data: Some((&wrong_data_owner, &data_info)),
            variant: Some((&variant, &variant_info)),
            variant_capability: crate::algebraic_semantics::AlgebraicStaticCapability::DeclaredConst,
        };
        let mut wrong_data_receiver = StaticValueStore::new();
        let error = import_static_value_graph_into_store_with_allocation_budget_and_contract_lookup(
            &mut wrong_data_receiver,
            &graph,
            &types,
            &type_relocation,
            &data,
            &enums,
            &wrong_data_lookup,
            &no_declaration,
            &no_variant,
            &limits,
            &mut allocations,
        )
        .unwrap_err();
        assert!(error.to_string().contains("static data owner has no loaded contract"));

        let wrong_variant_lookup = TestContractLookup {
            data: Some((&data_owner, &data_info)),
            variant: Some((&wrong_variant, &variant_info)),
            variant_capability: crate::algebraic_semantics::AlgebraicStaticCapability::DeclaredConst,
        };
        let mut wrong_variant_receiver = StaticValueStore::new();
        let error = import_static_value_graph_into_store_with_allocation_budget_and_contract_lookup(
            &mut wrong_variant_receiver,
            &graph,
            &types,
            &type_relocation,
            &data,
            &enums,
            &wrong_variant_lookup,
            &no_declaration,
            &no_variant,
            &limits,
            &mut allocations,
        )
        .unwrap_err();
        assert!(error.to_string().contains("static variant has no loaded contract"));
    }
}

// Decode ordinary static Range rows using the same bounded integer relocation
// as the existing scalar Int domain. Presence and representation are retained.
pub(crate) fn decode_static_range(
    lower: Option<&telos_compiler_artifact::semantic::static_value::StaticRangeBoundV1>,
    upper: Option<&telos_compiler_artifact::semantic::static_value::StaticRangeBoundV1>,
    inclusive: bool,
    limits: &ValidationLimits,
    allocations: &mut AllocationBudget,
) -> Result<telos_type_meta::range_value::StaticRange, ArtifactError> {
    use telos_compiler_artifact::semantic::static_value::StaticRangeBoundV1;
    use telos_type_meta::range_value::{StaticRange, StaticRangeBound};
    let mut bound = |bound: &StaticRangeBoundV1| -> Result<StaticRangeBound, ArtifactError> {
        Ok(match bound {
            StaticRangeBoundV1::Int { decimal } => {
                StaticRangeBound::Int(crate::types::store::artifact::integer_in_with_allocation_budget(decimal, limits, allocations)?)
            }
            StaticRangeBoundV1::Float { bits } => StaticRangeBound::FloatBits(*bits),
        })
    };
    let lower = lower.map(&mut bound).transpose()?;
    let upper = upper.map(&mut bound).transpose()?;
    StaticRange::try_new(lower, upper, inclusive).map_err(|e| referential(e.to_string()))
}
