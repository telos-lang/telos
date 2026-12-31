//! Interned, immutable static values with snapshot-stable store-qualified refs.

use crate::data_semantics::DataInfo;
use crate::enum_semantics::VariantInfo;
use crate::field_key::FieldKey;
use crate::identity::{DataComponentId, DataConstructorId, VariantId};
pub use crate::scalar::StaticInt;
use crate::static_domain::StaticValueDomain;
use crate::types::evidence::{EvidenceOrigin, TypeKnowledge};
use crate::types::id::{KindId, TypeId};
use crate::types::relation::{Assignability, TypeHierarchy};
use crate::types::row::{RecordRowField, RecordRowTail};
use crate::types::store::{TupleTypeElement, TypeStore};
use im::{HashMap, Vector};
use num_bigint::BigInt;
use std::hash::{Hash, Hasher};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, OnceLock};

/// Lazily allocated persistent-map overlay. Frozen artifact stores begin with
/// no local interner roots; the first session-local insertion creates only the
/// affected map.
#[derive(Clone)]
struct LazyHashMap<K, V>(Option<HashMap<K, V>>);

impl<K, V> std::fmt::Debug for LazyHashMap<K, V> {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str("LazyHashMap(..)")
    }
}

impl<K, V> Default for LazyHashMap<K, V> {
    fn default() -> Self {
        Self(None)
    }
}

impl<K, V> LazyHashMap<K, V> {
    fn get<Q>(&self, key: &Q) -> Option<&V>
    where
        K: std::borrow::Borrow<Q> + Hash + Eq,
        Q: ?Sized + Hash + Eq,
    {
        self.0.as_ref().and_then(|map| map.get(key))
    }

    fn insert(&mut self, key: K, value: V) -> Option<V>
    where
        K: Hash + Eq + Clone,
        V: Clone,
    {
        self.0.get_or_insert_with(HashMap::new).insert(key, value)
    }

    #[cfg(test)]
    fn ptr_eq(&self, other: &Self) -> bool {
        match (&self.0, &other.0) {
            (Some(left), Some(right)) => left.ptr_eq(right),
            (None, None) => true,
            _ => false,
        }
    }
}

static NEXT_STATIC_VALUE_STORE_ID: AtomicU64 = AtomicU64::new(1);

/// Identity of one append-only static-value store lineage.
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct StaticValueStoreId(u64);

impl StaticValueStoreId {
    /// Returns the globally unique raw identity.
    pub const fn raw(self) -> u64 {
        self.0
    }
}

/// Index of a value within its allocating [`StaticValueStore`].
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct StaticValueId(pub u32);

impl StaticValueId {
    /// Creates a store-local index from raw value.
    pub const fn from_raw(raw: u32) -> Self {
        Self(raw)
    }

    /// Returns this value's store-local index.
    pub const fn raw(self) -> u32 {
        self.0
    }
}

/// Reference that remains meaningful across clones of one static-value store.
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct StaticValueRef {
    pub(crate) store: StaticValueStoreId,
    pub(crate) value: StaticValueId,
}

impl StaticValueRef {
    /// Creates a new static value reference.
    pub const fn new(store: StaticValueStoreId, value: StaticValueId) -> Self {
        Self { store, value }
    }

    /// Returns the store lineage that owns this reference.
    pub const fn store_id(self) -> StaticValueStoreId {
        self.store
    }

    /// Returns the value's index within that lineage.
    pub const fn value_id(self) -> StaticValueId {
        self.value
    }
}

/// Store-local identity for interned UTF-8 string contents.
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct StaticStringId(pub u32);

impl StaticStringId {
    /// Returns the store-local string index.
    pub const fn raw(self) -> u32 {
        self.0
    }
}

/// Store-local identity for an interned symbol spelling.
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct StaticSymbolId(pub u32);

impl StaticSymbolId {
    /// Returns the store-local symbol index.
    pub const fn raw(self) -> u32 {
        self.0
    }
}

macro_rules! structural_id {
    ($name:ident) => {
        #[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
        pub struct $name(pub u32);
        impl $name {
            /// Returns this store-local structural node index.
            pub const fn raw(self) -> u32 {
                self.0
            }
        }
    };
}

structural_id!(StaticTupleBackingId);
structural_id!(StaticTupleId);

impl StaticTupleId {
    const VIEW_TAG: u32 = 1 << 31;

    #[inline]
    pub const fn from_backing(id: StaticTupleBackingId) -> Self {
        debug_assert!(id.0 < Self::VIEW_TAG);
        Self(id.0)
    }

    #[inline]
    pub const fn from_view_index(index: u32) -> Self {
        debug_assert!(index < Self::VIEW_TAG);
        Self(index | Self::VIEW_TAG)
    }

    #[inline]
    pub const fn is_view(self) -> bool {
        (self.0 & Self::VIEW_TAG) != 0
    }

    #[inline]
    pub const fn index(self) -> usize {
        (self.0 & !Self::VIEW_TAG) as usize
    }
}

structural_id!(StaticSequenceId);
structural_id!(StaticRecordId);
structural_id!(StaticDataValueId);
structural_id!(StaticVariantValueId);
structural_id!(StaticPackBackingId);
structural_id!(StaticPackId);
structural_id!(StaticLayoutSlotId);

#[derive(Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct StaticLayoutSlotValue {
    pub application: crate::attribute_analysis::AttributeApplicationId,
    pub key: Box<str>,
    pub result_type: TypeId,
}

const TUPLE_M61: u64 = (1u64 << 61) - 1;
const TUPLE_POS_BASE: u64 = 0x1_2345_6789_abcd;
const TUPLE_LAB_BASE: u64 = 0x1_fedc_ba98_7654;

#[inline]
const fn mod_m61(x: u128) -> u64 {
    let lo = (x as u64) & TUPLE_M61;
    let hi = (x >> 61) as u64;
    let sum = lo + hi;
    if sum >= TUPLE_M61 { sum - TUPLE_M61 } else { sum }
}

#[inline]
const fn mul_m61(a: u64, b: u64) -> u64 {
    mod_m61((a as u128) * (b as u128))
}

#[inline]
const fn sub_m61(a: u64, b: u64) -> u64 {
    if a >= b { a - b } else { TUPLE_M61 - (b - a) }
}

#[inline]
const fn mix64_tuple(mut x: u64) -> u64 {
    x = (x ^ (x >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
    x = (x ^ (x >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
    x ^ (x >> 31)
}

#[inline]
const fn pos_token_m61(vid: StaticValueId) -> u64 {
    mix64_tuple((vid.0 as u64).wrapping_add(1)) & TUPLE_M61
}

#[inline]
const fn lab_token_m61(sym: StaticSymbolId, vid: StaticValueId) -> u64 {
    let packed = ((sym.0 as u64) << 32) | (vid.0 as u64);
    mix64_tuple(packed ^ 0x9e37_79b9_7f4a_7c15) & TUPLE_M61
}

#[inline]
const fn combine_tuple_visible_hash(pos_hash: u64, pos_len: usize, lab_hash: u64, lab_len: usize) -> u64 {
    let left = mix64_tuple(pos_hash ^ ((pos_len as u64) << 32));
    let right = mix64_tuple(lab_hash ^ ((lab_len as u64) << 32) ^ 0x517c_c1b7_2722_0a95);
    left ^ right.rotate_left(17)
}

fn compute_tuple_visible_hash_direct(positionals: &[StaticValueId], labels: &[StaticSymbolId], labeled_values: &[StaticValueId]) -> u64 {
    let mut pos_hash = 0u64;
    for &vid in positionals {
        pos_hash = mod_m61((pos_hash as u128) * (TUPLE_POS_BASE as u128) + (pos_token_m61(vid) as u128));
    }
    let mut lab_hash = 0u64;
    for (&sym, &vid) in labels.iter().zip(labeled_values.iter()) {
        lab_hash = mod_m61((lab_hash as u128) * (TUPLE_LAB_BASE as u128) + (lab_token_m61(sym, vid) as u128));
    }
    combine_tuple_visible_hash(pos_hash, positionals.len(), lab_hash, labeled_values.len())
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct TuplePrefixHashes {
    pos_prefix: Box<[u64]>,
    pos_pow: Box<[u64]>,
    lab_prefix: Box<[u64]>,
    lab_pow: Box<[u64]>,
}

impl TuplePrefixHashes {
    fn build(positionals: &[StaticValueId], labels: &[StaticSymbolId], labeled_values: &[StaticValueId]) -> Self {
        let mut pos_prefix = Vec::with_capacity(positionals.len() + 1);
        let mut pos_pow = Vec::with_capacity(positionals.len() + 1);
        pos_prefix.push(0);
        pos_pow.push(1);
        let mut acc = 0u64;
        let mut pow = 1u64;
        for &vid in positionals {
            acc = mod_m61((acc as u128) * (TUPLE_POS_BASE as u128) + (pos_token_m61(vid) as u128));
            pow = mul_m61(pow, TUPLE_POS_BASE);
            pos_prefix.push(acc);
            pos_pow.push(pow);
        }

        let mut lab_prefix = Vec::with_capacity(labeled_values.len() + 1);
        let mut lab_pow = Vec::with_capacity(labeled_values.len() + 1);
        lab_prefix.push(0);
        lab_pow.push(1);
        let mut acc = 0u64;
        let mut pow = 1u64;
        for (&sym, &vid) in labels.iter().zip(labeled_values.iter()) {
            acc = mod_m61((acc as u128) * (TUPLE_LAB_BASE as u128) + (lab_token_m61(sym, vid) as u128));
            pow = mul_m61(pow, TUPLE_LAB_BASE);
            lab_prefix.push(acc);
            lab_pow.push(pow);
        }

        Self {
            pos_prefix: pos_prefix.into_boxed_slice(),
            pos_pow: pos_pow.into_boxed_slice(),
            lab_prefix: lab_prefix.into_boxed_slice(),
            lab_pow: lab_pow.into_boxed_slice(),
        }
    }

    #[inline]
    fn slice_hash(&self, ps: usize, pe: usize, ls: usize, le: usize) -> u64 {
        let pos_hash = sub_m61(self.pos_prefix[pe], mul_m61(self.pos_prefix[ps], self.pos_pow[pe - ps]));
        let lab_hash = sub_m61(self.lab_prefix[le], mul_m61(self.lab_prefix[ls], self.lab_pow[le - ls]));
        combine_tuple_visible_hash(pos_hash, pe - ps, lab_hash, le - ls)
    }
}

#[derive(Clone, Debug)]
pub struct StaticTupleBacking {
    pub positionals: Box<[StaticValueId]>,
    pub labels: Box<[StaticSymbolId]>,
    pub labeled_values: Box<[StaticValueId]>,
    pub root_visible_hash: u64,
    prefix_hashes: OnceLock<Box<TuplePrefixHashes>>,
}

impl StaticTupleBacking {
    pub fn new(positionals: Box<[StaticValueId]>, labels: Box<[StaticSymbolId]>, labeled_values: Box<[StaticValueId]>) -> Self {
        let root_visible_hash = compute_tuple_visible_hash_direct(&positionals, &labels, &labeled_values);
        Self {
            positionals,
            labels,
            labeled_values,
            root_visible_hash,
            prefix_hashes: OnceLock::new(),
        }
    }

    pub fn slice_visible_hash(&self, ps: usize, pe: usize, ls: usize, le: usize) -> u64 {
        if ps == 0 && pe == self.positionals.len() && ls == 0 && le == self.labeled_values.len() {
            return self.root_visible_hash;
        }
        if self.positionals.len() + self.labeled_values.len() <= 64 {
            return compute_tuple_visible_hash_direct(&self.positionals[ps..pe], &self.labels[ls..le], &self.labeled_values[ls..le]);
        }
        let prefix = self
            .prefix_hashes
            .get_or_init(|| Box::new(TuplePrefixHashes::build(&self.positionals, &self.labels, &self.labeled_values)));
        prefix.slice_hash(ps, pe, ls, le)
    }
}

impl PartialEq for StaticTupleBacking {
    fn eq(&self, other: &Self) -> bool {
        self.root_visible_hash == other.root_visible_hash
            && self.positionals == other.positionals
            && self.labels == other.labels
            && self.labeled_values == other.labeled_values
    }
}

impl Eq for StaticTupleBacking {}

impl PartialOrd for StaticTupleBacking {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for StaticTupleBacking {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        self.positionals
            .cmp(&other.positionals)
            .then_with(|| self.labels.cmp(&other.labels))
            .then_with(|| self.labeled_values.cmp(&other.labeled_values))
    }
}

impl Hash for StaticTupleBacking {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.root_visible_hash.hash(state);
        self.positionals.hash(state);
        self.labels.hash(state);
        self.labeled_values.hash(state);
    }
}

#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct StaticTupleView {
    pub backing: StaticTupleBackingId,
    pub positional_start: u32,
    pub positional_len: u32,
    pub labeled_start: u32,
    pub labeled_len: u32,
}

#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct StaticTupleData {
    pub backing: StaticTupleBackingId,
    pub positional_start: u32,
    pub positional_len: u32,
    pub labeled_start: u32,
    pub labeled_len: u32,
}

impl StaticTupleData {
    pub fn arity(&self) -> usize {
        self.positional_len as usize + self.labeled_len as usize
    }

    pub fn is_positional_only(&self) -> bool {
        self.labeled_len == 0
    }
}

#[derive(Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct StaticPackBacking {
    pub positionals: Box<[StaticValueRef]>,
    pub labels: Box<[StaticSymbolId]>,
    pub labeled_values: Box<[StaticValueRef]>,
}

#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct StaticPackData {
    pub backing: StaticPackBackingId,
    pub positional_start: u32,
    pub positional_len: u32,
    pub labeled_start: u32,
    pub labeled_len: u32,
}

#[derive(Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct StaticRecordField {
    pub key: FieldKey,
    pub value: StaticValueRef,
}

/// Canonical family retained from a checked homogeneous sequence result type.
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub enum StaticSequenceFamily {
    Array,
    Vector,
}

/// Immutable homogeneous sequence value with its already-checked ordinary type.
#[derive(Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct StaticSequenceData {
    pub family: StaticSequenceFamily,
    pub result_type: TypeId,
    pub elements: Box<[StaticValueRef]>,
}

impl StaticSequenceData {
    /// Returns the canonical checked collection family.
    pub const fn family(&self) -> StaticSequenceFamily {
        self.family
    }

    /// Returns the canonical `Array<T>` or `Vector<T, N>` result type.
    pub const fn result_type(&self) -> TypeId {
        self.result_type
    }

    /// Returns the immutable logical contents in source order.
    pub fn elements(&self) -> &[StaticValueRef] {
        &self.elements
    }
}

#[derive(Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct StaticDataValue {
    pub owner: crate::identity::DeclarationId,
    pub constructor: DataConstructorId,
    pub result_type: TypeId,
    pub components: Box<[(DataComponentId, StaticValueRef)]>,
}

#[derive(Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct StaticVariantValue {
    pub variant: VariantId,
    pub result_type: TypeId,
    pub fields: Box<[(crate::identity::VariantFieldId, StaticValueRef)]>,
}

/// A live bound Family constructed during static evaluation.
///
/// `members` are checked acquisition evidence, not frozen implementation
/// handles. Runtime activation continues to dispatch through `spec`.
#[derive(Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct StaticBoundFamily {
    /// Primary sort key for allocation lookup in the frozen value index.
    pub allocation: crate::static_eval::StaticAllocationId,
    pub receiver: StaticValueRef,
    pub receiver_type: TypeId,
    pub family_type: TypeId,
    pub spec: crate::checker::associated::BehavioralFamilySpec,
    pub viewer: crate::identity::ModuleId,
    pub members: Box<[crate::identity::CallableId]>,
}

impl StaticBoundFamily {
    /// Checks the structural part of an acquisition against its canonical type.
    /// This is not a visibility proof: the checked producer/import authority
    /// must separately authenticate the callable identities and viewer.
    pub(crate) fn validate_shape(&self, types: &TypeStore) -> Result<(), StaticValueStoreError> {
        use crate::checker::associated::BehavioralFamilySpec;
        use crate::types::family::FamilyMemberTypeKind;
        use crate::types::store::TypeData;
        use telos_common::selector::SelectorKind;
        if types.try_get(self.family_type).is_some()
            && let Some(fragment) = crate::types::family::bound_family_fragment(types, self.family_type)
        {
            use crate::types::row::SurfaceRowTail;
            let Some(TypeData::Surface(row)) = types.try_get(fragment) else {
                return Err(StaticValueStoreError::InvalidBoundFamily);
            };
            let row = types.surface_row(*row);
            if types.try_get(self.receiver_type).is_none()
                || types.kind_of(self.receiver_type) != KindId::TYPE
                || row.tail != SurfaceRowTail::Closed
                || !row.rest_entries.is_empty()
                || row.entries.len() != self.members.len()
                || row.entries.iter().any(|entry| entry.optional || entry.arms.len() != 1)
                || row.entries.iter().zip(self.members.iter()).any(|(entry, member)| {
                    entry.selector != member.selector
                        || !match &self.spec {
                            BehavioralFamilySpec::Exact(exact) => exact == &member.selector,
                            BehavioralFamilySpec::Pattern(pattern) => pattern.matches(&member.selector),
                        }
                })
            {
                return Err(StaticValueStoreError::InvalidBoundFamily);
            }
            return Ok(());
        }
        let Some(TypeData::Family(id)) = types.try_get(self.family_type) else {
            return Err(StaticValueStoreError::InvalidBoundFamily);
        };
        if types.try_get(self.receiver_type).is_none() || types.kind_of(self.receiver_type) != KindId::TYPE {
            return Err(StaticValueStoreError::InvalidBoundFamily);
        }
        let shape = types.get_family(*id);
        if shape.members.len() != self.members.len() {
            return Err(StaticValueStoreError::InvalidBoundFamily);
        }
        // Acquisitions enumerate one selector base in canonical selector order;
        // the structural Family orders the same inventory by kind and slots.
        for (entry, callable) in shape.members.iter().zip(self.members.iter()) {
            let selector = &callable.selector;
            let admitted = match &self.spec {
                BehavioralFamilySpec::Exact(exact) => exact == selector,
                BehavioralFamilySpec::Pattern(pattern) => pattern.matches(selector),
            };
            let expected_kind = if selector.kind == SelectorKind::Getter {
                FamilyMemberTypeKind::Value
            } else {
                FamilyMemberTypeKind::Callable
            };
            if !admitted || entry.operation.kind != selector.kind || entry.operation.slots != selector.slots || entry.member_kind != expected_kind {
                return Err(StaticValueStoreError::InvalidBoundFamily);
            }
        }
        Ok(())
    }

    /// Project an instance capability's immutable acquisition facts into the
    /// ordinary checker. Do not rediscover members from a consumer's scope.
    /// Class-side acquisition requires explicit receiver-application evidence
    /// and is not reconstructed by this instance-only projection.
    pub(crate) fn instance_denotation(&self) -> Option<crate::types::denotation::SemanticDenotation> {
        use crate::types::denotation::{BehavioralFamilyDenotation, CapturedBehavioralMember, SemanticDenotation};
        use crate::types::family::FamilyOperationShape;
        if self.members.iter().any(|member| member.side != crate::identity::DispatchSide::Instance) {
            return None;
        }
        let mut members = self
            .members
            .iter()
            .map(|member| CapturedBehavioralMember {
                operation: FamilyOperationShape::new(member.selector.kind, member.selector.slots.clone()),
                target: crate::identity::InvocationTargetId::Behavioral(member.clone()),
                conditional: None,
            })
            .collect::<Vec<_>>();
        members.sort();
        Some(SemanticDenotation::BehavioralFamily(Box::new(BehavioralFamilyDenotation {
            receiver_type: self.receiver_type,
            receiver_application: None,
            spec: self.spec.clone(),
            members: members.into(),
        })))
    }
}

/// IEEE-754 binary64 representation retained exactly for materialization.
///
/// Equality and hashing on this wrapper describe representation identity.
/// Use [`static_float_eq`] and [`static_float_hash`] for Telos Float semantics.
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct StaticFloat {
    bits: u64,
}

impl StaticFloat {
    /// Stores a float without changing its payload or signed-zero bits.
    pub const fn from_bits(bits: u64) -> Self {
        Self { bits }
    }

    /// Captures the exact IEEE-754 representation of `value`.
    pub fn from_f64(value: f64) -> Self {
        Self::from_bits(value.to_bits())
    }

    /// Returns the retained IEEE-754 bits.
    pub const fn bits(self) -> u64 {
        self.bits
    }

    /// Reconstructs the represented binary64 value.
    pub fn to_f64(self) -> f64 {
        f64::from_bits(self.bits)
    }
}

/// Canonical semantic value node. Float `Eq`/`Hash` here preserve representation bits.
#[derive(Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub enum StaticValueData {
    /// The sole unit value.
    Unit,
    /// Boolean value.
    Bool(bool),
    /// Unicode scalar value, represented by Rust's validated `char`.
    Char(char),
    /// Exact integer value.
    Int(StaticInt),
    /// Exact IEEE-754 representation.
    Float(StaticFloat),
    /// UTF-8 string contents in the owning store.
    String(StaticStringId),
    /// Symbol spelling in the owning store.
    Symbol(StaticSymbolId),
    /// Canonical selector pattern value (`SelectorPattern`).
    SelectorPattern(telos_common::selector::SelectorPattern),
    /// Type-level value (proper type or other kinded term).
    Type(TypeId),
    /// Certified runtime-testable proper type carrier (`TestOf<B>`).
    /// Shares type denotation and `==` identity with `Type(ty)`, while
    /// retaining explicit `TestOf` membership and materialization authority.
    TestCarrier(TypeId),
    /// Ordered immutable tuple value.
    Tuple(StaticTupleId),
    /// Immutable homogeneous `Array` or `Vector` value.
    Sequence(StaticSequenceId),
    /// Immutable Record value with canonical heterogeneous FieldKey keys.
    Record(StaticRecordId),
    /// Immutable declared data product.
    Data(StaticDataValueId),
    /// Immutable exact enum variant value.
    Variant(StaticVariantValueId),
    /// Immutable first-class Pack value (whole or slice).
    Pack(StaticPackId),
    /// A live Family with generative identity and a captured receiver.
    BoundFamily(Box<StaticBoundFamily>),
    /// Compiler-issued hidden layout slot capability handle (`LayoutSlot<R, T>`).
    LayoutSlot(StaticLayoutSlotId),
    /// Exact native Range payload, independent of Tuple/data identity.
    Range(Box<telos_type_meta::range_value::StaticRange>),
}

/// One edge out of a stored value: a child value or a type the value mentions.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum StaticValueEdgeRef {
    /// A child value in the same store.
    Value(StaticValueId),
    /// A type in the paired type store.
    Type(TypeId),
}

/// Invalid operation on a store-qualified static-value reference.
#[derive(Clone, Debug, Eq, PartialEq, thiserror::Error)]
pub enum StaticValueStoreError {
    /// The ref belongs to another store lineage.
    #[error("static value belongs to store {actual:?}, expected {expected:?}")]
    StoreMismatch { expected: StaticValueStoreId, actual: StaticValueStoreId },
    /// The store-local value or text index is absent.
    #[error("unknown static value index {0}")]
    UnknownValue(u32),
    /// The TypeId is outside the supplied TypeStore.
    #[error("type id {0:?} is not present in the supplied TypeStore")]
    UnknownType(TypeId),
    /// A Type-valued static value must have proper kind `Type`.
    #[error("type id {ty:?} has kind {kind:?}, expected proper kind Type")]
    NonProperType { ty: TypeId, kind: KindId },
    /// A type-level static value must not be a pack representation.
    #[error("type id {0:?} is a pack representation and cannot be stored as a static type value")]
    PackRepresentationAsType(TypeId),
    /// The value's shape cannot be a type argument (P2 §5.1).
    #[error("static value of this shape cannot be a type argument")]
    NotATypeArgument,
    /// A structural value needs declaration products to derive its ordinary type.
    #[error("structural static value type requires semantic declaration products")]
    StructuralValueNeedsSemanticProducts,
    /// Structural record type formation was rejected by the canonical row store.
    #[error("static record could not form a canonical closed record type")]
    InvalidRecordType,
    /// One allocation identity was imported with conflicting payloads.
    #[error("static allocation identity has conflicting values")]
    ConflictingAllocation,
    /// A retained Family disagrees with its exact structural member inventory.
    #[error("static bound Family disagrees with its canonical selector and type")]
    InvalidBoundFamily,
    /// A child ref was allocated by another store lineage.
    #[error("structural child belongs to another static-value store")]
    ForeignChild,
    /// The same record key occurred more than once.
    #[error("duplicate static record key `{0}`")]
    DuplicateRecordKey(FieldKey),
    /// A reduced static value is outside the closed FieldKey domain.
    #[error("static value is not a valid Record field key")]
    NotAFieldKey,
    /// The same static Tuple label occurred more than once.
    #[error("duplicate static Tuple label `{0}`")]
    DuplicateTupleLabel(Box<str>),
    /// A legacy positional-only Tuple adapter was used for a labeled Tuple.
    #[error("labeled static Tuple requires lane-aware access")]
    LabeledTupleRequiresLaneAccess,
    /// The same static pack label occurred more than once.
    #[error("duplicate static pack label `{0}`")]
    DuplicatePackLabel(Box<str>),
    /// A static pack slice range is invalid.
    #[error("invalid static pack slice range")]
    InvalidPackSliceRange,
    /// The canonical data declaration/constructor metadata is inconsistent.
    #[error("static data components do not match canonical declaration metadata")]
    InvalidDataComponents,
    /// An ordinary nominal data declaration has not authorized static construction.
    #[error("runtime-only data cannot enter the static value store")]
    RuntimeOnlyData,
    /// A data value has the wrong constructor identity or result type.
    #[error("static data constructor/result type does not match canonical declaration metadata")]
    InvalidDataIdentity,
    /// The variant payload does not match the exact canonical variant fields.
    #[error("static variant payload does not match canonical variant metadata")]
    InvalidVariantPayload,
    /// The retained sequence type is not a canonical applied Array or Vector type.
    #[error("type {0:?} is not a canonical Array or Vector sequence type")]
    InvalidSequenceType(TypeId),
    /// A Vector sequence type does not carry a closed exact static integer extent.
    #[error("Vector sequence type {0:?} does not carry a closed exact static Int extent")]
    InvalidSequenceExtent(TypeId),
    /// A closed Vector extent cannot be negative.
    #[error("Vector sequence extent {0} cannot be negative")]
    NegativeSequenceExtent(StaticInt),
    /// The closed Vector extent does not equal the sequence's logical element count.
    #[error("Vector sequence extent {extent} does not match logical element count {actual}")]
    SequenceExtentMismatch { extent: StaticInt, actual: usize },
}

/// Frozen immutable prefix for StaticValueStore loaded from a compiler artifact.
#[derive(Debug)]
pub struct FrozenStaticValuePrefix {
    pub id: StaticValueStoreId,
    pub values: Box<[StaticValueData]>,
    pub value_to_id: Box<[StaticValueId]>,
    pub strings: Box<[Box<str>]>,
    pub string_to_id: Box<[StaticStringId]>,
    pub symbols: Box<[Box<str>]>,
    pub symbol_to_id: Box<[StaticSymbolId]>,
    pub tuple_backings: Box<[Arc<StaticTupleBacking>]>,
    pub tuple_views: Box<[StaticTupleView]>,
    pub tuple_visible_to_id: Box<[(u64, StaticTupleId)]>,
    pub sequences: Box<[StaticSequenceData]>,
    pub sequence_to_id: Box<[StaticSequenceId]>,
    pub records: Box<[Box<[StaticRecordField]>]>,
    pub record_to_id: Box<[StaticRecordId]>,
    pub data_values: Box<[StaticDataValue]>,
    pub data_value_to_id: Box<[StaticDataValueId]>,
    pub variant_values: Box<[StaticVariantValue]>,
    pub variant_value_to_id: Box<[StaticVariantValueId]>,
    pub pack_backings: Box<[StaticPackBacking]>,
    pub pack_backing_to_id: Box<[StaticPackBackingId]>,
    pub packs: Box<[StaticPackData]>,
    pub pack_to_id: Box<[StaticPackId]>,
}

impl FrozenStaticValuePrefix {
    pub fn find_value(&self, data: &StaticValueData) -> Option<StaticValueId> {
        let idx = self.value_to_id.binary_search_by(|&id| self.values[id.0 as usize].cmp(data)).ok()?;
        Some(self.value_to_id[idx])
    }

    pub fn find_string(&self, data: &str) -> Option<StaticStringId> {
        let idx = self.string_to_id.binary_search_by(|&id| self.strings[id.0 as usize].as_ref().cmp(data)).ok()?;
        Some(self.string_to_id[idx])
    }

    pub fn find_symbol(&self, data: &str) -> Option<StaticSymbolId> {
        let idx = self.symbol_to_id.binary_search_by(|&id| self.symbols[id.0 as usize].as_ref().cmp(data)).ok()?;
        Some(self.symbol_to_id[idx])
    }

    pub fn find_tuple_visible(&self, hash: u64) -> &[(u64, StaticTupleId)] {
        let start = self.tuple_visible_to_id.partition_point(|&(h, _)| h < hash);
        let end = start + self.tuple_visible_to_id[start..].partition_point(|&(h, _)| h == hash);
        &self.tuple_visible_to_id[start..end]
    }

    pub fn find_sequence(&self, data: &StaticSequenceData) -> Option<StaticSequenceId> {
        let idx = self.sequence_to_id.binary_search_by(|&id| self.sequences[id.0 as usize].cmp(data)).ok()?;
        Some(self.sequence_to_id[idx])
    }

    pub fn find_record(&self, data: &[StaticRecordField]) -> Option<StaticRecordId> {
        let idx = self.record_to_id.binary_search_by(|&id| self.records[id.0 as usize].as_ref().cmp(data)).ok()?;
        Some(self.record_to_id[idx])
    }

    pub fn find_data_value(&self, data: &StaticDataValue) -> Option<StaticDataValueId> {
        let idx = self.data_value_to_id.binary_search_by(|&id| self.data_values[id.0 as usize].cmp(data)).ok()?;
        Some(self.data_value_to_id[idx])
    }

    pub fn find_variant_value(&self, data: &StaticVariantValue) -> Option<StaticVariantValueId> {
        let idx = self
            .variant_value_to_id
            .binary_search_by(|&id| self.variant_values[id.0 as usize].cmp(data))
            .ok()?;
        Some(self.variant_value_to_id[idx])
    }

    pub fn find_pack_backing(&self, data: &StaticPackBacking) -> Option<StaticPackBackingId> {
        let idx = self
            .pack_backing_to_id
            .binary_search_by(|&id| self.pack_backings[id.0 as usize].cmp(data))
            .ok()?;
        Some(self.pack_backing_to_id[idx])
    }

    pub fn find_pack(&self, data: &StaticPackData) -> Option<StaticPackId> {
        let idx = self.pack_to_id.binary_search_by(|&id| self.packs[id.0 as usize].cmp(data)).ok()?;
        Some(self.pack_to_id[idx])
    }
}

/// Append-only canonical arena for semantic compile-time values.
///
/// Cloning the store preserves its identity and all existing indices, matching
/// the `TypeStore` clone-on-write snapshot model.
#[derive(Clone, Debug)]
pub struct StaticValueStore {
    id: StaticValueStoreId,
    frozen: Option<Arc<FrozenStaticValuePrefix>>,
    values: Vector<StaticValueData>,
    interner: LazyHashMap<StaticValueData, StaticValueId>,
    family_allocations: LazyHashMap<crate::static_eval::StaticAllocationId, StaticValueId>,
    strings: Vector<Box<str>>,
    string_ids: LazyHashMap<Box<str>, StaticStringId>,
    symbols: Vector<Box<str>>,
    symbol_ids: LazyHashMap<Box<str>, StaticSymbolId>,
    tuple_backings: Vector<Arc<StaticTupleBacking>>,
    tuple_views: Vector<StaticTupleView>,
    tuple_visible_interner: LazyHashMap<u64, Vec<StaticTupleId>>,
    sequences: Vector<StaticSequenceData>,
    sequence_ids: LazyHashMap<StaticSequenceData, StaticSequenceId>,
    records: Vector<Box<[StaticRecordField]>>,
    record_ids: LazyHashMap<Box<[StaticRecordField]>, StaticRecordId>,
    data_values: Vector<StaticDataValue>,
    data_value_ids: LazyHashMap<StaticDataValue, StaticDataValueId>,
    variant_values: Vector<StaticVariantValue>,
    variant_value_ids: LazyHashMap<StaticVariantValue, StaticVariantValueId>,
    pack_backings: Vector<StaticPackBacking>,
    pack_backing_ids: LazyHashMap<StaticPackBacking, StaticPackBackingId>,
    packs: Vector<StaticPackData>,
    pack_ids: LazyHashMap<StaticPackData, StaticPackId>,
    layout_slots: Vector<StaticLayoutSlotValue>,
    layout_slot_ids: LazyHashMap<StaticLayoutSlotValue, StaticLayoutSlotId>,
}

impl Default for StaticValueStore {
    fn default() -> Self {
        Self::new()
    }
}

impl StaticValueStore {
    pub fn fresh_id() -> StaticValueStoreId {
        StaticValueStoreId(NEXT_STATIC_VALUE_STORE_ID.fetch_add(1, Ordering::Relaxed))
    }

    /// Validates all indices of a retained immutable root in this lineage.
    /// Equal store IDs alone do not prove that two independently extended forks
    /// contain the same values at a canonical index.
    pub fn extends_canonical_prefix(&self, prefix: &Self) -> bool {
        (self.id == prefix.id || self.frozen.as_ref().is_some_and(|f| f.id == prefix.id))
            && self.value_count() >= prefix.value_count()
            && (0..prefix.value_count()).all(|i| self.get_value(StaticValueId(i as u32)) == prefix.get_value(StaticValueId(i as u32)))
            && self.string_count() >= prefix.string_count()
            && (0..prefix.string_count()).all(|i| self.get_string(StaticStringId(i as u32)) == prefix.get_string(StaticStringId(i as u32)))
            && self.symbol_count() >= prefix.symbol_count()
            && (0..prefix.symbol_count()).all(|i| self.get_symbol(StaticSymbolId(i as u32)) == prefix.get_symbol(StaticSymbolId(i as u32)))
            && self.tuple_backing_count() >= prefix.tuple_backing_count()
            && (0..prefix.tuple_backing_count())
                .all(|i| self.get_tuple_backing(StaticTupleBackingId(i as u32)) == prefix.get_tuple_backing(StaticTupleBackingId(i as u32)))
            && self.tuple_view_count() >= prefix.tuple_view_count()
            && (0..prefix.tuple_view_count()).all(|i| self.get_tuple_view(i) == prefix.get_tuple_view(i))
            && self.sequence_count() >= prefix.sequence_count()
            && (0..prefix.sequence_count()).all(|i| self.get_sequence(StaticSequenceId(i as u32)) == prefix.get_sequence(StaticSequenceId(i as u32)))
            && self.record_count() >= prefix.record_count()
            && (0..prefix.record_count()).all(|i| self.get_record(StaticRecordId(i as u32)) == prefix.get_record(StaticRecordId(i as u32)))
            && self.data_value_count() >= prefix.data_value_count()
            && (0..prefix.data_value_count()).all(|i| self.get_data(StaticDataValueId(i as u32)) == prefix.get_data(StaticDataValueId(i as u32)))
            && self.variant_value_count() >= prefix.variant_value_count()
            && (0..prefix.variant_value_count()).all(|i| self.get_variant(StaticVariantValueId(i as u32)) == prefix.get_variant(StaticVariantValueId(i as u32)))
            && self.pack_backing_count() >= prefix.pack_backing_count()
            && (0..prefix.pack_backing_count())
                .all(|i| self.get_pack_backing(StaticPackBackingId(i as u32)) == prefix.get_pack_backing(StaticPackBackingId(i as u32)))
            && self.pack_count() >= prefix.pack_count()
            && (0..prefix.pack_count()).all(|i| self.get_pack_data(StaticPackId(i as u32)) == prefix.get_pack_data(StaticPackId(i as u32)))
    }

    /// Validates every ordinary nominal node against admitted declaration authority.
    /// Run this at a publication boundary when graph reconstruction precedes
    /// declaration import. The entire arena is checked, including nested values.
    pub(crate) fn validate_nominal_static_capabilities(
        &self,
        capability: impl Fn(&crate::identity::DeclarationId) -> Option<crate::algebraic_semantics::AlgebraicStaticCapability>,
    ) -> Result<(), StaticValueStoreError> {
        for index in 0..self.value_count() {
            let id = StaticValueId::from_raw(u32::try_from(index).map_err(|_| StaticValueStoreError::UnknownValue(u32::MAX))?);
            let owner = match self.get_value(id).ok_or(StaticValueStoreError::UnknownValue(id.raw()))? {
                StaticValueData::Data(data) => &self.get_data(*data)?.owner,
                StaticValueData::Variant(variant) => &self.get_variant(*variant)?.variant.owner,
                _ => continue,
            };
            if !capability(owner).is_some_and(crate::algebraic_semantics::AlgebraicStaticCapability::is_static_capable) {
                return Err(StaticValueStoreError::RuntimeOnlyData);
            }
        }
        Ok(())
    }

    /// Imports `reference` from `source` into this store, preserving value identity.
    ///
    /// Both stores must classify their `TypeId`s against the same `TypeStore` lineage; this
    /// is how a value evaluated in a scratch store becomes a type argument of its paired
    /// store (P2 §5.1). Collections, records, and packs are not top-level type
    /// arguments yet; packs can occur inside structural data and variants.
    pub fn import_value(&mut self, source: &StaticValueStore, reference: StaticValueRef) -> Result<StaticValueRef, StaticValueStoreError> {
        self.import_value_nested(source, reference, false)
    }

    /// Imports the same shapes as `import_value`, using an iterative traversal.
    /// `charge` runs before visiting each distinct source node; it may stop the
    /// import for cancellation or resource exhaustion. No charge is needed
    /// when the reference already belongs to this store.
    pub(crate) fn import_value_metered<E>(
        &mut self,
        source: &StaticValueStore,
        reference: StaticValueRef,
        mut charge: impl FnMut(&StaticValueStore, StaticValueRef) -> Result<(), E>,
        mut check: impl FnMut() -> Result<(), E>,
    ) -> Result<StaticValueRef, E>
    where
        E: From<StaticValueStoreError>,
    {
        check()?;
        source.get(reference)?;
        let shared_frozen = match (&self.frozen, &source.frozen) {
            (None, None) => true,
            (Some(left), Some(right)) => std::sync::Arc::ptr_eq(left, right),
            _ => false,
        };
        let shared_value = shared_frozen
            && (self.values.ptr_eq(&source.values)
                || self
                    .frozen
                    .as_ref()
                    .is_some_and(|prefix| (reference.value_id().raw() as usize) < prefix.values.len()));
        if reference.store == self.id && shared_value {
            self.get(reference)?;
            return Ok(reference);
        }
        // The stores are persistent snapshots. Stage into the same lineage and
        // publish only after the whole graph is copied successfully.
        let mut staging = self.clone();
        let mut imported = std::collections::HashMap::new();
        let mut pending = vec![(reference, false, false)];
        while let Some((current, allow_pack, finish)) = pending.pop() {
            check()?;
            let data = source.get(current)?;
            // Check admissibility even for a node previously visited through a
            // different path, since packs are allowed only within data values.
            if matches!(data, StaticValueData::Sequence(_) | StaticValueData::Record(_) | StaticValueData::LayoutSlot(_))
                || (!allow_pack && matches!(data, StaticValueData::Pack(_)))
            {
                return Err(StaticValueStoreError::NotATypeArgument.into());
            }
            if imported.contains_key(&current.value_id()) {
                continue;
            }
            if !finish {
                charge(source, current)?;
                pending.push((current, allow_pack, true));
                let child_pack = allow_pack || matches!(data, StaticValueData::Data(_) | StaticValueData::Variant(_) | StaticValueData::BoundFamily(_));
                for edge in source.value_edges(current.value_id())? {
                    if let StaticValueEdgeRef::Value(child) = edge {
                        pending.push((StaticValueRef::new(source.id, child), child_pack, false));
                    }
                }
                continue;
            }
            let child = |value: StaticValueRef| {
                imported
                    .get(&value.value_id())
                    .copied()
                    .ok_or(StaticValueStoreError::UnknownValue(value.value_id().raw()))
            };
            let result = match data {
                StaticValueData::Tuple(id) => {
                    let positionals = source.tuple_positionals(*id)?.iter().copied().map(child).collect::<Result<Vec<_>, _>>()?;
                    let labeled = source
                        .tuple_labels(*id)?
                        .iter()
                        .copied()
                        .zip(source.tuple_labeled_values(*id)?.iter().copied())
                        .map(|(label, value)| {
                            let spelling = source.get_symbol(label).ok_or(StaticValueStoreError::UnknownValue(label.0))?;
                            Ok((staging.intern_symbol_id(spelling), child(value)?))
                        })
                        .collect::<Result<Vec<_>, StaticValueStoreError>>()?;
                    staging.intern_tuple_lanes(positionals, labeled)?
                }
                StaticValueData::Data(id) => {
                    let data = source.get_data(*id)?;
                    let components = data
                        .components
                        .iter()
                        .map(|(id, value)| Ok((id.clone(), child(*value)?)))
                        .collect::<Result<Vec<_>, StaticValueStoreError>>()?;
                    staging.intern_data_reconstructed(data.owner.clone(), data.constructor.clone(), data.result_type, components)?
                }
                StaticValueData::Variant(id) => {
                    let data = source.get_variant(*id)?;
                    let fields = data
                        .fields
                        .iter()
                        .map(|(id, value)| Ok((id.clone(), child(*value)?)))
                        .collect::<Result<Vec<_>, StaticValueStoreError>>()?;
                    staging.intern_variant_reconstructed(data.variant.clone(), data.result_type, fields)?
                }
                StaticValueData::BoundFamily(family) => {
                    let mut family = (**family).clone();
                    family.receiver = child(family.receiver)?;
                    staging.intern_bound_family(family)?
                }
                StaticValueData::Pack(id) => {
                    let (slice, backing) = source.get_pack(*id)?;
                    let positionals = backing.positionals.iter().copied().map(child).collect::<Result<Vec<_>, _>>()?;
                    let labeled = backing
                        .labels
                        .iter()
                        .zip(backing.labeled_values.iter())
                        .map(|(label, value)| {
                            let spelling = source.get_symbol(*label).ok_or(StaticValueStoreError::UnknownValue(label.0))?;
                            Ok((staging.intern_symbol_id(spelling), child(*value)?))
                        })
                        .collect::<Result<Vec<_>, StaticValueStoreError>>()?;
                    let pack = staging.intern_pack(positionals, labeled)?;
                    staging.intern_pack_slice(pack, slice.positional_start, slice.positional_len, slice.labeled_start, slice.labeled_len)?
                }
                StaticValueData::Unit => staging.intern_unit(),
                StaticValueData::Bool(value) => staging.intern_bool(*value),
                StaticValueData::Char(value) => staging.intern_char(*value),
                StaticValueData::Int(value) => staging.intern_int(value.to_bigint()),
                StaticValueData::Float(value) => staging.intern_float(*value),
                StaticValueData::Range(value) => staging.intern_range((**value).clone()),
                StaticValueData::String(id) => staging.intern_string(source.get_string(*id).ok_or(StaticValueStoreError::UnknownValue(id.0))?),
                StaticValueData::Symbol(id) => staging.intern_symbol(source.get_symbol(*id).ok_or(StaticValueStoreError::UnknownValue(id.0))?),
                StaticValueData::SelectorPattern(pattern) => staging.intern_selector_pattern(pattern.clone()),
                StaticValueData::Type(ty) => staging.intern_type_reconstructed(*ty),
                StaticValueData::TestCarrier(ty) => staging.intern_test_carrier_reconstructed(*ty),
                StaticValueData::Sequence(_) | StaticValueData::Record(_) | StaticValueData::LayoutSlot(_) => {
                    return Err(StaticValueStoreError::NotATypeArgument.into());
                }
            };
            imported.insert(current.value_id(), result);
        }
        let result = imported
            .get(&reference.value_id())
            .copied()
            .ok_or(StaticValueStoreError::UnknownValue(reference.value_id().raw()))?;
        check()?;
        *self = staging;
        Ok(result)
    }

    fn import_value_nested(&mut self, source: &StaticValueStore, reference: StaticValueRef, allow_pack: bool) -> Result<StaticValueRef, StaticValueStoreError> {
        if reference.store == self.id {
            self.get(reference)?;
            return Ok(reference);
        }
        Ok(match source.get(reference)?.clone() {
            StaticValueData::Unit => self.intern_unit(),
            StaticValueData::Bool(value) => self.intern_bool(value),
            StaticValueData::Char(value) => self.intern_char(value),
            StaticValueData::Int(value) => self.intern_int(value.to_bigint()),
            StaticValueData::Float(value) => self.intern_float(value),
            StaticValueData::Range(value) => self.intern_range(*value),
            StaticValueData::String(id) => self.intern_string(source.get_string(id).ok_or(StaticValueStoreError::UnknownValue(id.0))?),
            StaticValueData::Symbol(id) => self.intern_symbol(source.get_symbol(id).ok_or(StaticValueStoreError::UnknownValue(id.0))?),
            StaticValueData::SelectorPattern(pattern) => self.intern_selector_pattern(pattern),
            StaticValueData::Type(ty) => self.intern(StaticValueData::Type(ty)),
            StaticValueData::TestCarrier(ty) => self.intern(StaticValueData::TestCarrier(ty)),
            StaticValueData::BoundFamily(family) => {
                let mut family = *family;
                family.receiver = self.import_value_nested(source, family.receiver, true)?;
                self.intern_bound_family(family)?
            }
            StaticValueData::Tuple(id) => {
                let src_positionals = source.tuple_positionals(id)?.to_vec();
                let src_labeled = source.tuple_labeled(id)?;
                let positionals = src_positionals
                    .into_iter()
                    .map(|element| self.import_value_nested(source, element, allow_pack))
                    .collect::<Result<Vec<_>, _>>()?;
                let mut labeled = Vec::with_capacity(src_labeled.len());
                for (label, value) in src_labeled {
                    let spelling = source.get_symbol(label).ok_or(StaticValueStoreError::UnknownValue(label.0))?;
                    let label = self.intern_symbol_id(spelling);
                    let value = self.import_value_nested(source, value, allow_pack)?;
                    labeled.push((label, value));
                }
                self.intern_tuple_lanes(positionals, labeled)?
            }
            StaticValueData::Data(id) => {
                let data = source.get_data(id)?.clone();
                let components = data
                    .components
                    .iter()
                    .map(|(component, value)| Ok((component.clone(), self.import_value_nested(source, *value, true)?)))
                    .collect::<Result<Vec<_>, StaticValueStoreError>>()?;
                self.intern_data_reconstructed(data.owner, data.constructor, data.result_type, components)?
            }
            StaticValueData::Variant(id) => {
                let variant = source.get_variant(id)?.clone();
                let fields = variant
                    .fields
                    .iter()
                    .map(|(field, value)| Ok((field.clone(), self.import_value_nested(source, *value, true)?)))
                    .collect::<Result<Vec<_>, StaticValueStoreError>>()?;
                self.intern_variant_reconstructed(variant.variant, variant.result_type, fields)?
            }
            StaticValueData::Pack(id) if allow_pack => {
                let (slice, backing) = source.get_pack(id)?;
                let slice = *slice;
                let positionals = backing
                    .positionals
                    .iter()
                    .map(|value| self.import_value_nested(source, *value, true))
                    .collect::<Result<Vec<_>, _>>()?;
                let mut labeled = Vec::with_capacity(backing.labels.len());
                for (label, value) in backing.labels.iter().zip(backing.labeled_values.iter()) {
                    let spelling = source.get_symbol(*label).ok_or(StaticValueStoreError::UnknownValue(label.0))?;
                    let label = self.intern_symbol_id(spelling);
                    let value = self.import_value_nested(source, *value, true)?;
                    labeled.push((label, value));
                }
                let root = self.intern_pack(positionals, labeled)?;
                self.intern_pack_slice(root, slice.positional_start, slice.positional_len, slice.labeled_start, slice.labeled_len)?
            }
            StaticValueData::Sequence(_) | StaticValueData::Record(_) | StaticValueData::Pack(_) | StaticValueData::LayoutSlot(_) => {
                return Err(StaticValueStoreError::NotATypeArgument);
            }
        })
    }

    /// Creates a fresh store lineage.
    pub fn new() -> Self {
        Self {
            id: Self::fresh_id(),
            frozen: None,
            values: Vector::new(),
            interner: LazyHashMap::default(),
            family_allocations: LazyHashMap::default(),
            strings: Vector::new(),
            string_ids: LazyHashMap::default(),
            symbols: Vector::new(),
            symbol_ids: LazyHashMap::default(),
            tuple_backings: Vector::new(),
            tuple_views: Vector::new(),
            tuple_visible_interner: LazyHashMap::default(),
            sequences: Vector::new(),
            sequence_ids: LazyHashMap::default(),
            records: Vector::new(),
            record_ids: LazyHashMap::default(),
            data_values: Vector::new(),
            data_value_ids: LazyHashMap::default(),
            variant_values: Vector::new(),
            variant_value_ids: LazyHashMap::default(),
            pack_backings: Vector::new(),
            pack_backing_ids: LazyHashMap::default(),
            packs: Vector::new(),
            pack_ids: LazyHashMap::default(),
            layout_slots: Vector::new(),
            layout_slot_ids: LazyHashMap::default(),
        }
    }

    /// Initializes a store from a frozen immutable prefix.
    pub fn from_frozen(prefix: Arc<FrozenStaticValuePrefix>) -> Self {
        Self {
            id: prefix.id,
            frozen: Some(prefix),
            values: Vector::new(),
            interner: LazyHashMap::default(),
            family_allocations: LazyHashMap::default(),
            strings: Vector::new(),
            string_ids: LazyHashMap::default(),
            symbols: Vector::new(),
            symbol_ids: LazyHashMap::default(),
            tuple_backings: Vector::new(),
            tuple_views: Vector::new(),
            tuple_visible_interner: LazyHashMap::default(),
            sequences: Vector::new(),
            sequence_ids: LazyHashMap::default(),
            records: Vector::new(),
            record_ids: LazyHashMap::default(),
            data_values: Vector::new(),
            data_value_ids: LazyHashMap::default(),
            variant_values: Vector::new(),
            variant_value_ids: LazyHashMap::default(),
            pack_backings: Vector::new(),
            pack_backing_ids: LazyHashMap::default(),
            packs: Vector::new(),
            pack_ids: LazyHashMap::default(),
            layout_slots: Vector::new(),
            layout_slot_ids: LazyHashMap::default(),
        }
    }

    /// Create a fork from a canonical prefix.
    pub fn fork_from_baseline(&self) -> Self {
        let mut fork = self.clone();
        fork.id = Self::fresh_id();
        fork
    }

    /// Returns this store's lineage identity.
    pub const fn id(&self) -> StaticValueStoreId {
        self.id
    }

    #[inline]
    pub fn value_count(&self) -> usize {
        let frozen_len = self.frozen.as_ref().map_or(0, |f| f.values.len());
        frozen_len + self.values.len()
    }

    #[inline]
    pub fn string_count(&self) -> usize {
        let frozen_len = self.frozen.as_ref().map_or(0, |f| f.strings.len());
        frozen_len + self.strings.len()
    }

    #[inline]
    pub fn symbol_count(&self) -> usize {
        let frozen_len = self.frozen.as_ref().map_or(0, |f| f.symbols.len());
        frozen_len + self.symbols.len()
    }

    #[inline]
    pub fn tuple_backing_count(&self) -> usize {
        self.frozen.as_ref().map_or(0, |f| f.tuple_backings.len()) + self.tuple_backings.len()
    }

    #[inline]
    pub fn tuple_view_count(&self) -> usize {
        self.frozen.as_ref().map_or(0, |f| f.tuple_views.len()) + self.tuple_views.len()
    }

    pub fn tuple_count(&self) -> usize {
        self.tuple_backing_count() + self.tuple_view_count()
    }

    #[inline]
    pub fn sequence_count(&self) -> usize {
        let frozen_len = self.frozen.as_ref().map_or(0, |f| f.sequences.len());
        frozen_len + self.sequences.len()
    }

    #[inline]
    pub fn record_count(&self) -> usize {
        let frozen_len = self.frozen.as_ref().map_or(0, |f| f.records.len());
        frozen_len + self.records.len()
    }

    #[inline]
    pub fn data_value_count(&self) -> usize {
        let frozen_len = self.frozen.as_ref().map_or(0, |f| f.data_values.len());
        frozen_len + self.data_values.len()
    }

    #[inline]
    pub fn variant_value_count(&self) -> usize {
        let frozen_len = self.frozen.as_ref().map_or(0, |f| f.variant_values.len());
        frozen_len + self.variant_values.len()
    }

    #[inline]
    pub fn pack_backing_count(&self) -> usize {
        let frozen_len = self.frozen.as_ref().map_or(0, |f| f.pack_backings.len());
        frozen_len + self.pack_backings.len()
    }

    #[inline]
    pub fn pack_count(&self) -> usize {
        let frozen_len = self.frozen.as_ref().map_or(0, |f| f.packs.len());
        frozen_len + self.packs.len()
    }

    /// Returns the number of interned value nodes.
    pub fn len(&self) -> usize {
        self.value_count()
    }

    /// Returns whether this store has no interned value nodes.
    pub fn is_empty(&self) -> bool {
        self.value_count() == 0
    }

    /// Interns and returns the unit value.
    pub fn intern_unit(&mut self) -> StaticValueRef {
        self.intern(StaticValueData::Unit)
    }

    /// Interns a boolean value.
    pub fn intern_bool(&mut self, value: bool) -> StaticValueRef {
        self.intern(StaticValueData::Bool(value))
    }

    /// Interns a Unicode scalar value.
    pub fn intern_char(&mut self, value: char) -> StaticValueRef {
        self.intern(StaticValueData::Char(value))
    }

    /// Interns an exact integer, normalizing values back to `i64` when possible.
    pub fn intern_int(&mut self, value: impl Into<BigInt>) -> StaticValueRef {
        self.intern(StaticValueData::Int(StaticInt::new(value.into())))
    }

    /// Interns a float by exact representation bits.
    pub fn intern_float(&mut self, value: StaticFloat) -> StaticValueRef {
        self.intern(StaticValueData::Float(value))
    }

    /// Interns an already validated native numeric Range payload.
    pub fn intern_range(&mut self, value: telos_type_meta::range_value::StaticRange) -> StaticValueRef {
        self.intern(StaticValueData::Range(Box::new(value)))
    }

    /// Interns UTF-8 string contents by value.
    pub fn intern_string(&mut self, value: impl AsRef<str>) -> StaticValueRef {
        let text = value.as_ref();
        let id = if let Some(&id) = self.string_ids.get(text) {
            id
        } else if let Some(id) = self.frozen.as_ref().and_then(|f| f.find_string(text)) {
            id
        } else {
            let frozen_len = self.frozen.as_ref().map_or(0, |f| f.strings.len());
            let id = StaticStringId((frozen_len + self.strings.len()) as u32);
            let text: Box<str> = text.into();
            self.strings.push_back(text.clone());
            self.string_ids.insert(text, id);
            id
        };
        self.intern(StaticValueData::String(id))
    }

    /// Interns a symbol spelling and returns its store-local `StaticSymbolId`.
    pub fn intern_symbol_id(&mut self, spelling: impl AsRef<str>) -> StaticSymbolId {
        let text = spelling.as_ref();
        if let Some(&id) = self.symbol_ids.get(text) {
            id
        } else if let Some(id) = self.frozen.as_ref().and_then(|f| f.find_symbol(text)) {
            id
        } else {
            let frozen_len = self.frozen.as_ref().map_or(0, |f| f.symbols.len());
            let id = StaticSymbolId((frozen_len + self.symbols.len()) as u32);
            let text: Box<str> = text.into();
            self.symbols.push_back(text.clone());
            self.symbol_ids.insert(text, id);
            id
        }
    }

    /// Interns a symbol spelling by content, independently of VM symbol identity.
    pub fn intern_symbol(&mut self, spelling: impl AsRef<str>) -> StaticValueRef {
        let id = self.intern_symbol_id(spelling);
        self.intern(StaticValueData::Symbol(id))
    }

    /// Interns a canonical selector pattern value.
    pub fn intern_selector_pattern(&mut self, pattern: telos_common::selector::SelectorPattern) -> StaticValueRef {
        self.intern(StaticValueData::SelectorPattern(pattern))
    }

    /// Interns a positional-only Tuple through the canonical lane-aware representation.
    pub fn intern_tuple(&mut self, elements: Vec<StaticValueRef>) -> Result<StaticValueRef, StaticValueStoreError> {
        self.intern_tuple_lanes(elements, Vec::new())
    }

    /// Interns a canonical finite Tuple root with independent positional and labeled lanes.
    ///
    /// Labels retain encounter order and must be unique by canonical Symbol spelling.
    /// Zero total arity canonicalizes to Unit.
    fn find_existing_tuple_by_visible(
        &self,
        visible_hash: u64,
        pos: &[StaticValueId],
        labs: &[StaticSymbolId],
        lab_vals: &[StaticValueId],
    ) -> Option<StaticTupleId> {
        if let Some(cands) = self.tuple_visible_interner.get(&visible_hash) {
            for &cand in cands {
                if self.tuple_positional_ids(cand).ok() == Some(pos)
                    && self.tuple_labels(cand).ok() == Some(labs)
                    && self.tuple_labeled_value_ids(cand).ok() == Some(lab_vals)
                {
                    return Some(cand);
                }
            }
        }
        if let Some(frozen) = &self.frozen {
            for &(_, cand) in frozen.find_tuple_visible(visible_hash) {
                if self.tuple_positional_ids(cand).ok() == Some(pos)
                    && self.tuple_labels(cand).ok() == Some(labs)
                    && self.tuple_labeled_value_ids(cand).ok() == Some(lab_vals)
                {
                    return Some(cand);
                }
            }
        }
        None
    }

    pub fn intern_tuple_lanes(
        &mut self,
        positionals: Vec<StaticValueRef>,
        labeled: Vec<(StaticSymbolId, StaticValueRef)>,
    ) -> Result<StaticValueRef, StaticValueStoreError> {
        if positionals.is_empty() && labeled.is_empty() {
            return Ok(self.intern_unit());
        }
        self.check_children(positionals.iter().copied().chain(labeled.iter().map(|(_, value)| *value)))?;

        let mut seen_labels = std::collections::HashSet::new();
        for (symbol, _) in &labeled {
            let spelling = self.get_symbol(*symbol).ok_or(StaticValueStoreError::UnknownValue(symbol.0))?;
            if !seen_labels.insert(spelling) {
                return Err(StaticValueStoreError::DuplicateTupleLabel(spelling.into()));
            }
        }

        let _pos_len = u32::try_from(positionals.len()).map_err(|_| StaticValueStoreError::InvalidPackSliceRange)?;
        let _lab_len = u32::try_from(labeled.len()).map_err(|_| StaticValueStoreError::InvalidPackSliceRange)?;
        let pos_ids: Box<[StaticValueId]> = positionals.into_iter().map(StaticValueRef::value_id).collect();
        let mut labels = Vec::with_capacity(labeled.len());
        let mut lab_val_ids = Vec::with_capacity(labeled.len());
        for (sym, val) in labeled {
            labels.push(sym);
            lab_val_ids.push(val.value_id());
        }
        let labels = labels.into_boxed_slice();
        let lab_val_ids = lab_val_ids.into_boxed_slice();

        let visible_hash = compute_tuple_visible_hash_direct(&pos_ids, &labels, &lab_val_ids);
        let id = if let Some(existing) = self.find_existing_tuple_by_visible(visible_hash, &pos_ids, &labels, &lab_val_ids) {
            existing
        } else {
            let backing_node = Arc::new(StaticTupleBacking {
                positionals: pos_ids,
                labels,
                labeled_values: lab_val_ids,
                root_visible_hash: visible_hash,
                prefix_hashes: OnceLock::new(),
            });
            let frozen_len = self.frozen.as_ref().map_or(0, |f| f.tuple_backings.len());
            let backing_id = StaticTupleBackingId((frozen_len + self.tuple_backings.len()) as u32);
            self.tuple_backings.push_back(backing_node);
            let id = StaticTupleId::from_backing(backing_id);
            let entry = self
                .tuple_visible_interner
                .0
                .get_or_insert_with(im::HashMap::new)
                .entry(visible_hash)
                .or_default();
            entry.push(id);
            id
        };
        Ok(self.intern(StaticValueData::Tuple(id)))
    }

    /// Interns an O(1) slice of an existing static Tuple over the same backing,
    /// canonicalized by visible content so `slice_id == direct_id`.
    ///
    /// Empty slices canonicalize to `Unit` after validating bounds; whole-range
    /// slices reuse the existing `StaticValueRef`.
    pub fn intern_tuple_slice(
        &mut self,
        tuple_ref: StaticValueRef,
        pos_offset: u32,
        pos_len: u32,
        lab_offset: u32,
        lab_len: u32,
    ) -> Result<StaticValueRef, StaticValueStoreError> {
        let data = match *self.get(tuple_ref)? {
            StaticValueData::Unit => {
                if pos_offset == 0 && pos_len == 0 && lab_offset == 0 && lab_len == 0 {
                    return Ok(tuple_ref);
                }
                return Err(StaticValueStoreError::InvalidPackSliceRange);
            }
            StaticValueData::Tuple(id) => self.get_tuple_data(id)?,
            _ => return Err(StaticValueStoreError::InvalidPackSliceRange),
        };
        if pos_offset.checked_add(pos_len).ok_or(StaticValueStoreError::InvalidPackSliceRange)? > data.positional_len
            || lab_offset.checked_add(lab_len).ok_or(StaticValueStoreError::InvalidPackSliceRange)? > data.labeled_len
        {
            return Err(StaticValueStoreError::InvalidPackSliceRange);
        }
        if pos_len == 0 && lab_len == 0 {
            return Ok(self.intern_unit());
        }
        if pos_offset == 0 && pos_len == data.positional_len && lab_offset == 0 && lab_len == data.labeled_len {
            return Ok(tuple_ref);
        }
        let ps = (data.positional_start + pos_offset) as usize;
        let pe = ps + pos_len as usize;
        let ls = (data.labeled_start + lab_offset) as usize;
        let le = ls + lab_len as usize;

        let backing_arc = self.get_tuple_backing(data.backing)?.clone();
        let visible_hash = backing_arc.slice_visible_hash(ps, pe, ls, le);
        let pos_slice = &backing_arc.positionals[ps..pe];
        let lab_slice = &backing_arc.labels[ls..le];
        let lab_val_slice = &backing_arc.labeled_values[ls..le];

        let id = if let Some(existing) = self.find_existing_tuple_by_visible(visible_hash, pos_slice, lab_slice, lab_val_slice) {
            existing
        } else {
            let new_view = StaticTupleView {
                backing: data.backing,
                positional_start: ps as u32,
                positional_len: pos_len,
                labeled_start: ls as u32,
                labeled_len: lab_len,
            };
            let frozen_len = self.frozen.as_ref().map_or(0, |f| f.tuple_views.len());
            let view_idx = (frozen_len + self.tuple_views.len()) as u32;
            self.tuple_views.push_back(new_view);
            let id = StaticTupleId::from_view_index(view_idx);
            let entry = self
                .tuple_visible_interner
                .0
                .get_or_insert_with(im::HashMap::new)
                .entry(visible_hash)
                .or_default();
            entry.push(id);
            id
        };
        Ok(self.intern(StaticValueData::Tuple(id)))
    }

    /// Interns an immutable homogeneous Array or Vector value.
    ///
    /// Family selection and element assignability are owned by semantic
    /// checking. This boundary validates only the retained canonical type and
    /// the static representation's store and extent invariants.
    ///
    /// The production caller must supply the checked result type and expanded
    /// children from a committed `SequenceLiteralResolution`; this method does
    /// not implement a second element-subtyping check.
    pub fn intern_sequence(&mut self, result_type: TypeId, elements: Vec<StaticValueRef>, types: &TypeStore) -> Result<StaticValueRef, StaticValueStoreError> {
        self.check_children(elements.iter().copied())?;
        let result_kind = self.checked_kind(result_type, types)?;
        if result_kind != KindId::TYPE {
            return Err(StaticValueStoreError::NonProperType {
                ty: result_type,
                kind: result_kind,
            });
        }

        let (declaration, arguments) = match types.get(result_type) {
            crate::types::store::TypeData::Applied { origin, arguments } => {
                if origin.index() >= types.len() {
                    return Err(StaticValueStoreError::UnknownType(*origin));
                }
                let crate::types::store::TypeData::Nominal { declaration } = types.get(*origin) else {
                    return Err(StaticValueStoreError::InvalidSequenceType(result_type));
                };
                (declaration.clone(), arguments.to_vec())
            }
            _ => return Err(StaticValueStoreError::InvalidSequenceType(result_type)),
        };
        let _element_type = match arguments.first() {
            Some(crate::types::store::StaticArgument::Term(element_type)) => {
                let kind = self.checked_kind(*element_type, types)?;
                if kind != KindId::TYPE {
                    return Err(StaticValueStoreError::NonProperType { ty: *element_type, kind });
                }
                *element_type
            }
            _ => return Err(StaticValueStoreError::InvalidSequenceType(result_type)),
        };
        let declarations = crate::core_surface::CoreDeclarationIds::default();

        let family = if declaration == declarations.array {
            if arguments.len() != 1 {
                return Err(StaticValueStoreError::InvalidSequenceType(result_type));
            }
            StaticSequenceFamily::Array
        } else if declaration == declarations.vector {
            if arguments.len() != 2 {
                return Err(StaticValueStoreError::InvalidSequenceType(result_type));
            }
            let Some(extent) = types.int_argument_value(arguments[1]) else {
                return Err(StaticValueStoreError::InvalidSequenceExtent(result_type));
            };
            if extent.to_bigint().sign() == num_bigint::Sign::Minus {
                return Err(StaticValueStoreError::NegativeSequenceExtent(extent.clone()));
            }
            if extent.to_bigint() != BigInt::from(elements.len()) {
                return Err(StaticValueStoreError::SequenceExtentMismatch {
                    extent,
                    actual: elements.len(),
                });
            }
            StaticSequenceFamily::Vector
        } else {
            return Err(StaticValueStoreError::InvalidSequenceType(result_type));
        };

        let node = StaticSequenceData {
            family,
            result_type,
            elements: elements.into_boxed_slice(),
        };
        let id = if let Some(&id) = self.sequence_ids.get(&node) {
            id
        } else if let Some(id) = self.frozen.as_ref().and_then(|f| f.find_sequence(&node)) {
            id
        } else {
            let frozen_len = self.frozen.as_ref().map_or(0, |f| f.sequences.len());
            let id = StaticSequenceId((frozen_len + self.sequences.len()) as u32);
            self.sequences.push_back(node.clone());
            self.sequence_ids.insert(node, id);
            id
        };
        Ok(self.intern(StaticValueData::Sequence(id)))
    }

    /// Looks up immutable homogeneous sequence data.
    pub fn get_sequence(&self, id: StaticSequenceId) -> Result<&StaticSequenceData, StaticValueStoreError> {
        let index = id.0 as usize;
        if let Some(frozen) = &self.frozen {
            if index < frozen.sequences.len() {
                return Ok(&frozen.sequences[index]);
            }
            self.sequences
                .get(index - frozen.sequences.len())
                .ok_or(StaticValueStoreError::UnknownValue(id.0))
        } else {
            self.sequences.get(index).ok_or(StaticValueStoreError::UnknownValue(id.0))
        }
    }

    /// Looks up a Tuple's immutable backing.
    pub fn get_tuple_backing(&self, id: StaticTupleBackingId) -> Result<&Arc<StaticTupleBacking>, StaticValueStoreError> {
        let index = id.0 as usize;
        if let Some(frozen) = &self.frozen {
            if index < frozen.tuple_backings.len() {
                return Ok(&frozen.tuple_backings[index]);
            }
            self.tuple_backings
                .get(index - frozen.tuple_backings.len())
                .ok_or(StaticValueStoreError::UnknownValue(id.0))
        } else {
            self.tuple_backings.get(index).ok_or(StaticValueStoreError::UnknownValue(id.0))
        }
    }

    pub fn get_tuple_view(&self, index: usize) -> Result<StaticTupleView, StaticValueStoreError> {
        if let Some(frozen) = &self.frozen {
            if index < frozen.tuple_views.len() {
                return Ok(frozen.tuple_views[index]);
            }
            self.tuple_views
                .get(index - frozen.tuple_views.len())
                .copied()
                .ok_or(StaticValueStoreError::UnknownValue(index as u32))
        } else {
            self.tuple_views.get(index).copied().ok_or(StaticValueStoreError::UnknownValue(index as u32))
        }
    }

    /// Looks up the canonical lane-aware Tuple view descriptor.
    pub fn get_tuple_data(&self, id: StaticTupleId) -> Result<StaticTupleData, StaticValueStoreError> {
        if id.is_view() {
            let view = self.get_tuple_view(id.index())?;
            Ok(StaticTupleData {
                backing: view.backing,
                positional_start: view.positional_start,
                positional_len: view.positional_len,
                labeled_start: view.labeled_start,
                labeled_len: view.labeled_len,
            })
        } else {
            let backing_id = StaticTupleBackingId(id.0);
            let backing = self.get_tuple_backing(backing_id)?;
            Ok(StaticTupleData {
                backing: backing_id,
                positional_start: 0,
                positional_len: backing.positionals.len() as u32,
                labeled_start: 0,
                labeled_len: backing.labeled_values.len() as u32,
            })
        }
    }

    /// Legacy positional-only adapter. Labeled Tuples must use lane-aware accessors.
    pub fn get_tuple(&self, id: StaticTupleId) -> Result<Vec<StaticValueRef>, StaticValueStoreError> {
        let tuple = self.get_tuple_data(id)?;
        if tuple.labeled_len != 0 {
            return Err(StaticValueStoreError::LabeledTupleRequiresLaneAccess);
        }
        self.tuple_positionals(id)
    }

    /// Zero-allocation slice of positional `StaticValueId`s.
    pub fn tuple_positional_ids(&self, id: StaticTupleId) -> Result<&[StaticValueId], StaticValueStoreError> {
        let data = self.get_tuple_data(id)?;
        let backing = self.get_tuple_backing(data.backing)?;
        let start = data.positional_start as usize;
        let end = start + data.positional_len as usize;
        backing.positionals.get(start..end).ok_or(StaticValueStoreError::InvalidPackSliceRange)
    }

    pub fn tuple_positionals(&self, id: StaticTupleId) -> Result<Vec<StaticValueRef>, StaticValueStoreError> {
        Ok(self.tuple_positional_ids(id)?.iter().map(|&vid| StaticValueRef::new(self.id, vid)).collect())
    }

    pub fn tuple_labels(&self, id: StaticTupleId) -> Result<&[StaticSymbolId], StaticValueStoreError> {
        let data = self.get_tuple_data(id)?;
        let backing = self.get_tuple_backing(data.backing)?;
        let start = data.labeled_start as usize;
        let end = start + data.labeled_len as usize;
        backing.labels.get(start..end).ok_or(StaticValueStoreError::InvalidPackSliceRange)
    }

    /// Zero-allocation slice of labeled value `StaticValueId`s.
    pub fn tuple_labeled_value_ids(&self, id: StaticTupleId) -> Result<&[StaticValueId], StaticValueStoreError> {
        let data = self.get_tuple_data(id)?;
        let backing = self.get_tuple_backing(data.backing)?;
        let start = data.labeled_start as usize;
        let end = start + data.labeled_len as usize;
        backing.labeled_values.get(start..end).ok_or(StaticValueStoreError::InvalidPackSliceRange)
    }

    pub fn tuple_labeled_values(&self, id: StaticTupleId) -> Result<Vec<StaticValueRef>, StaticValueStoreError> {
        Ok(self.tuple_labeled_value_ids(id)?.iter().map(|&vid| StaticValueRef::new(self.id, vid)).collect())
    }

    pub fn tuple_labeled(&self, id: StaticTupleId) -> Result<Vec<(StaticSymbolId, StaticValueRef)>, StaticValueStoreError> {
        let labels = self.tuple_labels(id)?;
        let values = self.tuple_labeled_value_ids(id)?;
        Ok(labels
            .iter()
            .copied()
            .zip(values.iter().map(|&vid| StaticValueRef::new(self.id, vid)))
            .collect())
    }

    pub fn tuple_value_at(&self, id: StaticTupleId, index: usize) -> Result<StaticValueRef, StaticValueStoreError> {
        let positionals = self.tuple_positional_ids(id)?;
        if index < positionals.len() {
            return Ok(StaticValueRef::new(self.id, positionals[index]));
        }
        self.tuple_labeled_value_ids(id)?
            .get(index - positionals.len())
            .map(|&vid| StaticValueRef::new(self.id, vid))
            .ok_or(StaticValueStoreError::UnknownValue(id.0))
    }

    /// Looks up the ordered fields of an immutable record.
    pub fn get_record(&self, id: StaticRecordId) -> Result<&[StaticRecordField], StaticValueStoreError> {
        let index = id.0 as usize;
        if let Some(frozen) = &self.frozen {
            if index < frozen.records.len() {
                return Ok(&frozen.records[index]);
            }
            self.records
                .get(index - frozen.records.len())
                .map(Box::as_ref)
                .ok_or(StaticValueStoreError::UnknownValue(id.0))
        } else {
            self.records.get(index).map(Box::as_ref).ok_or(StaticValueStoreError::UnknownValue(id.0))
        }
    }

    /// Looks up the components and metadata of an interned data value.
    pub fn get_data(&self, id: StaticDataValueId) -> Result<&StaticDataValue, StaticValueStoreError> {
        let index = id.0 as usize;
        if let Some(frozen) = &self.frozen {
            if index < frozen.data_values.len() {
                return Ok(&frozen.data_values[index]);
            }
            self.data_values
                .get(index - frozen.data_values.len())
                .ok_or(StaticValueStoreError::UnknownValue(id.0))
        } else {
            self.data_values.get(index).ok_or(StaticValueStoreError::UnknownValue(id.0))
        }
    }

    /// Looks up the fields and metadata of an interned variant value.
    pub fn get_variant(&self, id: StaticVariantValueId) -> Result<&StaticVariantValue, StaticValueStoreError> {
        let index = id.0 as usize;
        if let Some(frozen) = &self.frozen {
            if index < frozen.variant_values.len() {
                return Ok(&frozen.variant_values[index]);
            }
            self.variant_values
                .get(index - frozen.variant_values.len())
                .ok_or(StaticValueStoreError::UnknownValue(id.0))
        } else {
            self.variant_values.get(index).ok_or(StaticValueStoreError::UnknownValue(id.0))
        }
    }

    /// Interns a closed Record with canonical FieldKey ordering and exact duplicate rejection.
    pub fn intern_record(&mut self, fields: Vec<(FieldKey, StaticValueRef)>) -> Result<StaticValueRef, StaticValueStoreError> {
        self.check_children(fields.iter().map(|(_, value)| *value))?;
        let mut fields = fields.into_iter().map(|(key, value)| StaticRecordField { key, value }).collect::<Vec<_>>();
        fields.sort_by(|a, b| a.key.canonical_cmp(&b.key));
        for pair in fields.windows(2) {
            if pair[0].key == pair[1].key {
                return Err(StaticValueStoreError::DuplicateRecordKey(pair[0].key.clone()));
            }
        }
        let fields = fields.into_boxed_slice();
        let id = if let Some(&id) = self.record_ids.get(fields.as_ref()) {
            id
        } else if let Some(id) = self.frozen.as_ref().and_then(|f| f.find_record(&fields)) {
            id
        } else {
            let frozen_len = self.frozen.as_ref().map_or(0, |f| f.records.len());
            let id = StaticRecordId((frozen_len + self.records.len()) as u32);
            self.records.push_back(fields.clone());
            self.record_ids.insert(fields, id);
            id
        };
        Ok(self.intern(StaticValueData::Record(id)))
    }

    /// Interns a validated pack backing without manufacturing a top-level
    /// StaticValueData::Pack. Artifact relocation needs backing identity before
    /// it can reconstruct one or more wire slices over that backing.
    pub(crate) fn intern_pack_backing_reconstructed(&mut self, backing: StaticPackBacking) -> Result<StaticPackBackingId, StaticValueStoreError> {
        self.check_children(backing.positionals.iter().copied().chain(backing.labeled_values.iter().copied()))?;
        if backing.labels.len() != backing.labeled_values.len() {
            return Err(StaticValueStoreError::InvalidPackSliceRange);
        }
        let mut seen = std::collections::HashSet::new();
        for symbol in backing.labels.iter().copied() {
            let spelling = self.get_symbol(symbol).ok_or(StaticValueStoreError::UnknownValue(symbol.0))?;
            if !seen.insert(spelling) {
                return Err(StaticValueStoreError::DuplicatePackLabel(spelling.into()));
            }
        }
        if let Some(&id) = self.pack_backing_ids.get(&backing) {
            return Ok(id);
        }
        if let Some(id) = self.frozen.as_ref().and_then(|f| f.find_pack_backing(&backing)) {
            return Ok(id);
        }
        let frozen_len = self.frozen.as_ref().map_or(0, |f| f.pack_backings.len());
        let id = StaticPackBackingId((frozen_len + self.pack_backings.len()) as u32);
        self.pack_backings.push_back(backing.clone());
        self.pack_backing_ids.insert(backing, id);
        Ok(id)
    }

    /// Interns one validated slice descriptor over an already-interned backing
    /// and returns its canonical top-level static reference.
    pub(crate) fn intern_pack_slice_reconstructed(&mut self, data: StaticPackData) -> Result<StaticValueRef, StaticValueStoreError> {
        let backing = self.get_pack_backing(data.backing)?;
        let positional_end = data
            .positional_start
            .checked_add(data.positional_len)
            .ok_or(StaticValueStoreError::InvalidPackSliceRange)?;
        let labeled_end = data
            .labeled_start
            .checked_add(data.labeled_len)
            .ok_or(StaticValueStoreError::InvalidPackSliceRange)?;
        if positional_end as usize > backing.positionals.len()
            || labeled_end as usize > backing.labels.len()
            || labeled_end as usize > backing.labeled_values.len()
        {
            return Err(StaticValueStoreError::InvalidPackSliceRange);
        }
        let id = if let Some(&id) = self.pack_ids.get(&data) {
            id
        } else if let Some(id) = self.frozen.as_ref().and_then(|f| f.find_pack(&data)) {
            id
        } else {
            let frozen_len = self.frozen.as_ref().map_or(0, |f| f.packs.len());
            let id = StaticPackId((frozen_len + self.packs.len()) as u32);
            self.packs.push_back(data);
            self.pack_ids.insert(data, id);
            id
        };
        Ok(self.intern(StaticValueData::Pack(id)))
    }

    /// Interns an immutable StaticPack from whole positional and labeled sequences.
    /// Labels must be unique and preserve their encounter order.
    pub fn intern_pack(
        &mut self,
        positionals: Vec<StaticValueRef>,
        labeled: Vec<(StaticSymbolId, StaticValueRef)>,
    ) -> Result<StaticValueRef, StaticValueStoreError> {
        self.check_children(positionals.iter().copied().chain(labeled.iter().map(|(_, v)| *v)))?;

        // Validate duplicate labels in labeled sequence
        let mut seen_labels = std::collections::HashSet::new();
        for (sym_id, _) in &labeled {
            let spelling = self.get_symbol(*sym_id).ok_or(StaticValueStoreError::UnknownValue(sym_id.0))?;
            if !seen_labels.insert(spelling.to_string()) {
                return Err(StaticValueStoreError::DuplicatePackLabel(spelling.into()));
            }
        }

        let pos_len = positionals.len() as u32;
        let lab_len = labeled.len() as u32;

        let (labels, labeled_values): (Vec<_>, Vec<_>) = labeled.into_iter().unzip();

        let backing_node = StaticPackBacking {
            positionals: positionals.into_boxed_slice(),
            labels: labels.into_boxed_slice(),
            labeled_values: labeled_values.into_boxed_slice(),
        };

        let backing_id = if let Some(&id) = self.pack_backing_ids.get(&backing_node) {
            id
        } else if let Some(id) = self.frozen.as_ref().and_then(|f| f.find_pack_backing(&backing_node)) {
            id
        } else {
            let frozen_len = self.frozen.as_ref().map_or(0, |f| f.pack_backings.len());
            let id = StaticPackBackingId((frozen_len + self.pack_backings.len()) as u32);
            self.pack_backings.push_back(backing_node.clone());
            self.pack_backing_ids.insert(backing_node, id);
            id
        };

        let pack_data = StaticPackData {
            backing: backing_id,
            positional_start: 0,
            positional_len: pos_len,
            labeled_start: 0,
            labeled_len: lab_len,
        };

        let pack_id = if let Some(&id) = self.pack_ids.get(&pack_data) {
            id
        } else if let Some(id) = self.frozen.as_ref().and_then(|f| f.find_pack(&pack_data)) {
            id
        } else {
            let frozen_len = self.frozen.as_ref().map_or(0, |f| f.packs.len());
            let id = StaticPackId((frozen_len + self.packs.len()) as u32);
            self.packs.push_back(pack_data);
            self.pack_ids.insert(pack_data, id);
            id
        };

        Ok(self.intern(StaticValueData::Pack(pack_id)))
    }

    /// Interns an O(1) slice of an existing StaticPack over the same backing.
    pub fn intern_pack_slice(
        &mut self,
        pack_ref: StaticValueRef,
        pos_offset: u32,
        pos_len: u32,
        lab_offset: u32,
        lab_len: u32,
    ) -> Result<StaticValueRef, StaticValueStoreError> {
        let pack_id = match *self.get(pack_ref)? {
            StaticValueData::Pack(id) => id,
            _ => return Err(StaticValueStoreError::InvalidPackSliceRange),
        };
        let pack_data = *self.get_pack_data(pack_id)?;

        if pos_offset.checked_add(pos_len).ok_or(StaticValueStoreError::InvalidPackSliceRange)? > pack_data.positional_len
            || lab_offset.checked_add(lab_len).ok_or(StaticValueStoreError::InvalidPackSliceRange)? > pack_data.labeled_len
        {
            return Err(StaticValueStoreError::InvalidPackSliceRange);
        }

        let new_pos_start = pack_data.positional_start + pos_offset;
        let new_lab_start = pack_data.labeled_start + lab_offset;

        let new_pack_data = StaticPackData {
            backing: pack_data.backing,
            positional_start: new_pos_start,
            positional_len: pos_len,
            labeled_start: new_lab_start,
            labeled_len: lab_len,
        };

        let id = if let Some(&id) = self.pack_ids.get(&new_pack_data) {
            id
        } else if let Some(id) = self.frozen.as_ref().and_then(|f| f.find_pack(&new_pack_data)) {
            id
        } else {
            let frozen_len = self.frozen.as_ref().map_or(0, |f| f.packs.len());
            let id = StaticPackId((frozen_len + self.packs.len()) as u32);
            self.packs.push_back(new_pack_data);
            self.pack_ids.insert(new_pack_data, id);
            id
        };

        Ok(self.intern(StaticValueData::Pack(id)))
    }

    /// Looks up a pack's backing.
    pub fn get_pack_backing(&self, id: StaticPackBackingId) -> Result<&StaticPackBacking, StaticValueStoreError> {
        let index = id.0 as usize;
        if let Some(frozen) = &self.frozen {
            if index < frozen.pack_backings.len() {
                return Ok(&frozen.pack_backings[index]);
            }
            self.pack_backings
                .get(index - frozen.pack_backings.len())
                .ok_or(StaticValueStoreError::UnknownValue(id.0))
        } else {
            self.pack_backings.get(index).ok_or(StaticValueStoreError::UnknownValue(id.0))
        }
    }

    /// Looks up a pack's slice descriptor.
    pub fn get_pack_data(&self, id: StaticPackId) -> Result<&StaticPackData, StaticValueStoreError> {
        let index = id.0 as usize;
        if let Some(frozen) = &self.frozen {
            if index < frozen.packs.len() {
                return Ok(&frozen.packs[index]);
            }
            self.packs.get(index - frozen.packs.len()).ok_or(StaticValueStoreError::UnknownValue(id.0))
        } else {
            self.packs.get(index).ok_or(StaticValueStoreError::UnknownValue(id.0))
        }
    }

    /// Looks up a pack's slice descriptor and backing.
    pub fn get_pack(&self, id: StaticPackId) -> Result<(&StaticPackData, &StaticPackBacking), StaticValueStoreError> {
        let pack_data = self.get_pack_data(id)?;
        let backing = self.get_pack_backing(pack_data.backing)?;
        Ok((pack_data, backing))
    }

    /// Returns the visible positional slice for a pack.
    pub fn pack_positionals(&self, id: StaticPackId) -> Result<&[StaticValueRef], StaticValueStoreError> {
        let (data, backing) = self.get_pack(id)?;
        let start = data.positional_start as usize;
        let end = start + data.positional_len as usize;
        backing.positionals.get(start..end).ok_or(StaticValueStoreError::InvalidPackSliceRange)
    }

    /// Returns the visible labeled slice for a pack as an iterator of `(StaticSymbolId, StaticValueRef)`.
    pub fn pack_labeled(&self, id: StaticPackId) -> Result<Vec<(StaticSymbolId, StaticValueRef)>, StaticValueStoreError> {
        let (data, backing) = self.get_pack(id)?;
        let start = data.labeled_start as usize;
        let end = start + data.labeled_len as usize;
        let labels = backing.labels.get(start..end).ok_or(StaticValueStoreError::InvalidPackSliceRange)?;
        let values = backing.labeled_values.get(start..end).ok_or(StaticValueStoreError::InvalidPackSliceRange)?;
        Ok(labels.iter().copied().zip(values.iter().copied()).collect())
    }

    /// Reads one visible labeled value without materializing the Pack's labeled lane.
    pub fn pack_labeled_value_at(&self, id: StaticPackId, index: usize) -> Result<StaticValueRef, StaticValueStoreError> {
        let (data, backing) = self.get_pack(id)?;
        if index >= data.labeled_len as usize {
            return Err(StaticValueStoreError::InvalidPackSliceRange);
        }
        let absolute = (data.labeled_start as usize)
            .checked_add(index)
            .ok_or(StaticValueStoreError::InvalidPackSliceRange)?;
        backing
            .labeled_values
            .get(absolute)
            .copied()
            .ok_or(StaticValueStoreError::InvalidPackSliceRange)
    }

    /// Interns a declared data value using canonical component/constructor products.
    /// `result_type` is the already-resolved ordinary type from semantic checking.
    pub fn intern_data(
        &mut self,
        info: &DataInfo,
        result_type: TypeId,
        components: Vec<(DataComponentId, StaticValueRef)>,
        types: &TypeStore,
    ) -> Result<StaticValueRef, StaticValueStoreError> {
        if !info.is_static_capable() {
            return Err(StaticValueStoreError::RuntimeOnlyData);
        }
        self.check_children(components.iter().map(|(_, value)| *value))?;
        let result_kind = self.checked_kind(result_type, types)?;
        if result_kind != KindId::TYPE {
            return Err(StaticValueStoreError::NonProperType {
                ty: result_type,
                kind: result_kind,
            });
        }
        if info.constructor.constructor.owner != info.owner
            || types.nominal_origin_declaration(result_type) != Some(&info.owner)
            || info.shape_template.has_expansions()
            || components.len() != info.components.len()
            || info.constructor.parameters.len() != info.components.len()
            || info
                .constructor
                .parameters
                .iter()
                .zip(info.components.iter())
                .any(|(parameter, component)| parameter.component != component.id)
        {
            return Err(StaticValueStoreError::InvalidDataIdentity);
        }
        let mut by_id = components.into_iter().collect::<HashMap<_, _>>();
        let mut ordered = Vec::with_capacity(info.components.len());
        for component in info.components.iter() {
            let value = by_id.remove(&component.id).ok_or(StaticValueStoreError::InvalidDataComponents)?;
            ordered.push((component.id.clone(), value));
        }
        if !by_id.is_empty() {
            return Err(StaticValueStoreError::InvalidDataComponents);
        }
        self.normalize_selector_slots(&info.owner, &mut ordered)?;
        let node = StaticDataValue {
            owner: info.owner.clone(),
            constructor: info.constructor.constructor.clone(),
            result_type,
            components: ordered.into_boxed_slice(),
        };
        Ok(self.intern_data_node(node))
    }

    /// Interns a value for one exact canonical enum variant identity.
    /// The caller supplies the authenticated capability of `info.id.owner`;
    /// case shape alone is not static construction authority.
    pub fn intern_variant(
        &mut self,
        info: &VariantInfo,
        owner_capability: crate::algebraic_semantics::AlgebraicStaticCapability,
        result_type: TypeId,
        fields: Vec<(crate::identity::VariantFieldId, StaticValueRef)>,
        types: &TypeStore,
    ) -> Result<StaticValueRef, StaticValueStoreError> {
        let result_kind = self.checked_kind(result_type, types)?;
        let exact_variant_matches = match types.get(result_type) {
            crate::types::store::TypeData::ExactCase { variant, .. } => types.variant_identity(*variant) == &info.id,
            _ => false,
        };
        let nominal_origin = types.nominal_origin_declaration(result_type);
        self.intern_variant_with_checked_result(info, owner_capability, result_type, fields, result_kind, exact_variant_matches, nominal_origin)
    }

    pub(crate) fn intern_variant_with_checked_result(
        &mut self,
        info: &VariantInfo,
        owner_capability: crate::algebraic_semantics::AlgebraicStaticCapability,
        result_type: TypeId,
        fields: Vec<(crate::identity::VariantFieldId, StaticValueRef)>,
        result_kind: KindId,
        exact_variant_matches: bool,
        nominal_origin: Option<&crate::identity::DeclarationId>,
    ) -> Result<StaticValueRef, StaticValueStoreError> {
        if !owner_capability.is_static_capable() {
            return Err(StaticValueStoreError::RuntimeOnlyData);
        }
        self.check_children(fields.iter().map(|(_, value)| *value))?;
        if result_kind != KindId::TYPE {
            return Err(StaticValueStoreError::NonProperType {
                ty: result_type,
                kind: result_kind,
            });
        }
        if nominal_origin != Some(&info.id.owner) || !exact_variant_matches || fields.len() != info.fields.len() {
            return Err(StaticValueStoreError::InvalidVariantPayload);
        }
        let mut by_id = fields.into_iter().collect::<HashMap<_, _>>();
        let mut ordered = Vec::with_capacity(info.fields.len());
        for field in info.fields.iter() {
            let value = by_id.remove(&field.id).ok_or(StaticValueStoreError::InvalidVariantPayload)?;
            ordered.push((field.id.clone(), value));
        }
        if !by_id.is_empty() {
            return Err(StaticValueStoreError::InvalidVariantPayload);
        }
        let node = StaticVariantValue {
            variant: info.id.clone(),
            result_type,
            fields: ordered.into_boxed_slice(),
        };
        let id = if let Some(&id) = self.variant_value_ids.get(&node) {
            id
        } else if let Some(id) = self.frozen.as_ref().and_then(|f| f.find_variant_value(&node)) {
            id
        } else {
            let frozen_len = self.frozen.as_ref().map_or(0, |f| f.variant_values.len());
            let id = StaticVariantValueId((frozen_len + self.variant_values.len()) as u32);
            self.variant_values.push_back(node.clone());
            self.variant_value_ids.insert(node, id);
            id
        };
        Ok(self.intern(StaticValueData::Variant(id)))
    }

    /// Lists the child values and the types that one stored value mentions, in wire order.
    pub(crate) fn value_edges(&self, id: StaticValueId) -> Result<Vec<StaticValueEdgeRef>, StaticValueStoreError> {
        let values = |refs: &mut dyn Iterator<Item = StaticValueRef>| refs.map(|child| StaticValueEdgeRef::Value(child.value_id())).collect::<Vec<_>>();
        Ok(match self.get_value(id).ok_or(StaticValueStoreError::UnknownValue(id.0))? {
            StaticValueData::Unit
            | StaticValueData::Bool(_)
            | StaticValueData::Char(_)
            | StaticValueData::Int(_)
            | StaticValueData::Float(_)
            | StaticValueData::Range(_)
            | StaticValueData::String(_)
            | StaticValueData::Symbol(_)
            | StaticValueData::SelectorPattern(_) => Vec::new(),
            StaticValueData::Type(ty) | StaticValueData::TestCarrier(ty) => vec![StaticValueEdgeRef::Type(*ty)],
            StaticValueData::BoundFamily(family) => vec![
                StaticValueEdgeRef::Value(family.receiver.value_id()),
                StaticValueEdgeRef::Type(family.receiver_type),
                StaticValueEdgeRef::Type(family.family_type),
            ],
            StaticValueData::Tuple(tuple) => {
                let positionals = self.tuple_positionals(*tuple)?;
                let labeled_values = self.tuple_labeled_values(*tuple)?;
                values(&mut positionals.iter().copied().chain(labeled_values.iter().copied()))
            }
            StaticValueData::Sequence(sequence) => {
                let sequence = self.get_sequence(*sequence)?;
                let mut edges = values(&mut sequence.elements.iter().copied());
                edges.push(StaticValueEdgeRef::Type(sequence.result_type));
                edges
            }
            StaticValueData::Record(record) => values(&mut self.get_record(*record)?.iter().map(|field| field.value)),
            StaticValueData::Data(data) => {
                let data = self.get_data(*data)?;
                let mut edges = values(&mut data.components.iter().map(|(_, value)| *value));
                edges.push(StaticValueEdgeRef::Type(data.result_type));
                edges
            }
            StaticValueData::Variant(variant) => {
                let variant = self.get_variant(*variant)?;
                let mut edges = values(&mut variant.fields.iter().map(|(_, value)| *value));
                edges.push(StaticValueEdgeRef::Type(variant.result_type));
                edges
            }
            StaticValueData::Pack(pack) => {
                let (_, backing) = self.get_pack(*pack)?;
                values(&mut backing.positionals.iter().chain(backing.labeled_values.iter()).copied())
            }
            StaticValueData::LayoutSlot(slot) => {
                let slot = self.get_layout_slot(*slot)?;
                vec![StaticValueEdgeRef::Type(slot.result_type)]
            }
        })
    }

    /// Publishes a family under its generative allocation identity.
    /// Repeated imports of the same allocation must agree on its payload.
    pub fn intern_bound_family(&mut self, family: StaticBoundFamily) -> Result<StaticValueRef, StaticValueStoreError> {
        self.check_store(family.receiver)?;
        let allocation = family.allocation.clone();
        let node = StaticValueData::BoundFamily(Box::new(family));
        let existing = self.family_allocations.get(&allocation).copied().or_else(|| {
            let prefix = self.frozen.as_ref()?;
            // BoundFamily sorts first by allocation in the existing frozen
            // index. Search that prefix key without allocating another table.
            let index = prefix
                .value_to_id
                .binary_search_by(|id| match &prefix.values[id.0 as usize] {
                    StaticValueData::BoundFamily(other) => other.allocation.cmp(&allocation),
                    other => other.cmp(&node),
                })
                .ok()?;
            Some(prefix.value_to_id[index])
        });
        if let Some(id) = existing {
            return if self.get_value(id) == Some(&node) {
                Ok(StaticValueRef::new(self.id, id))
            } else {
                Err(StaticValueStoreError::ConflictingAllocation)
            };
        }
        let id = StaticValueId(self.value_count() as u32);
        self.values.push_back(node);
        self.family_allocations.insert(allocation, id);
        Ok(StaticValueRef::new(self.id, id))
    }

    /// Interns a type value reconstructed from a type graph before its paired type store exists.
    /// [`TypeStore::validate_paired_values`] checks the type reference once the store is complete.
    pub(crate) fn intern_type_reconstructed(&mut self, ty: TypeId) -> StaticValueRef {
        self.intern(StaticValueData::Type(ty))
    }

    /// Interns a certified runtime-testable carrier value from a witness minted
    /// by [`crate::static_value::testability::StaticTestability`].
    pub(crate) fn intern_test_carrier(
        &mut self,
        witness: crate::static_value::testability::CertifiedTestCarrier,
        types: &TypeStore,
    ) -> Result<StaticValueRef, StaticValueStoreError> {
        let ty = witness.ty();
        let kind = self.checked_kind(ty, types)?;
        if kind != KindId::TYPE {
            return Err(StaticValueStoreError::NonProperType { ty, kind });
        }
        Ok(self.intern(StaticValueData::TestCarrier(ty)))
    }

    /// Interns a `TestCarrier` decoded from a validated artifact before/during
    /// semantic import certification (`StaticTestability::for_import`).
    pub(crate) fn intern_test_carrier_imported(&mut self, ty: TypeId, types: &TypeStore) -> Result<StaticValueRef, StaticValueStoreError> {
        let kind = self.checked_kind(ty, types)?;
        if kind != KindId::TYPE {
            return Err(StaticValueStoreError::NonProperType { ty, kind });
        }
        Ok(self.intern(StaticValueData::TestCarrier(ty)))
    }

    pub(crate) fn intern_test_carrier_reconstructed(&mut self, ty: TypeId) -> StaticValueRef {
        self.intern(StaticValueData::TestCarrier(ty))
    }

    /// Interns a sequence reconstructed from a type graph without consulting its result type.
    /// [`TypeStore::validate_paired_values`] checks the family and extent against the completed store.
    pub(crate) fn intern_sequence_reconstructed(
        &mut self,
        family: StaticSequenceFamily,
        result_type: TypeId,
        elements: Vec<StaticValueRef>,
    ) -> Result<StaticValueRef, StaticValueStoreError> {
        self.check_children(elements.iter().copied())?;
        let node = StaticSequenceData {
            family,
            result_type,
            elements: elements.into_boxed_slice(),
        };
        let id = if let Some(&id) = self.sequence_ids.get(&node) {
            id
        } else if let Some(id) = self.frozen.as_ref().and_then(|f| f.find_sequence(&node)) {
            id
        } else {
            let frozen_len = self.frozen.as_ref().map_or(0, |f| f.sequences.len());
            let id = StaticSequenceId((frozen_len + self.sequences.len()) as u32);
            self.sequences.push_back(node.clone());
            self.sequence_ids.insert(node, id);
            id
        };
        Ok(self.intern(StaticValueData::Sequence(id)))
    }

    /// Interns an application-owned `LayoutSlot<R, T>` handle.
    pub fn intern_layout_slot(&mut self, application: crate::attribute_analysis::AttributeApplicationId, key: &str, result_type: TypeId) -> StaticValueRef {
        let node = StaticLayoutSlotValue {
            application,
            key: key.into(),
            result_type,
        };
        let id = if let Some(&id) = self.layout_slot_ids.get(&node) {
            id
        } else {
            let id = StaticLayoutSlotId(self.layout_slots.len() as u32);
            self.layout_slots.push_back(node.clone());
            self.layout_slot_ids.insert(node, id);
            id
        };
        self.intern(StaticValueData::LayoutSlot(id))
    }

    /// Reads an interned `LayoutSlot<R, T>` handle descriptor.
    pub fn get_layout_slot(&self, id: StaticLayoutSlotId) -> Result<&StaticLayoutSlotValue, StaticValueStoreError> {
        self.layout_slots.get(id.0 as usize).ok_or(StaticValueStoreError::UnknownValue(id.0))
    }

    /// Interns a data value reconstructed from durable metadata without re-checking declaration tables.
    pub fn intern_data_reconstructed(
        &mut self,
        owner: crate::identity::DeclarationId,
        constructor: crate::identity::DataConstructorId,
        result_type: TypeId,
        mut components: Vec<(crate::identity::DataComponentId, StaticValueRef)>,
    ) -> Result<StaticValueRef, StaticValueStoreError> {
        self.check_children(components.iter().map(|(_, value)| *value))?;
        self.normalize_selector_slots(&owner, &mut components)?;
        let node = StaticDataValue {
            owner,
            constructor,
            result_type,
            components: components.into_boxed_slice(),
        };
        Ok(self.intern_data_node(node))
    }

    fn intern_data_node(&mut self, node: StaticDataValue) -> StaticValueRef {
        let id = if let Some(&id) = self.data_value_ids.get(&node) {
            id
        } else if let Some(id) = self.frozen.as_ref().and_then(|f| f.find_data_value(&node)) {
            id
        } else {
            let frozen_len = self.frozen.as_ref().map_or(0, |f| f.data_values.len());
            let id = StaticDataValueId((frozen_len + self.data_values.len()) as u32);
            self.data_values.push_back(node.clone());
            self.data_value_ids.insert(node, id);
            id
        };
        self.intern(StaticValueData::Data(id))
    }

    /// Decodes a canonical `Selector` value (`StaticValueData::Data` owned by
    /// `UniverseKey::Selector`) into `telos_common::selector::Selector` without
    /// exposing its internal `StaticPackId` slots lane.
    pub fn decode_selector_value(&self, value: StaticValueRef) -> Option<telos_common::selector::Selector> {
        let selector_owner = crate::core_surface::universe_declaration(telos_native_meta::UniverseKey::Selector);
        let StaticValueData::Data(data_id) = self.get(value).ok()? else {
            return None;
        };
        let data = self.get_data(*data_id).ok()?;
        if data.owner != selector_owner || data.components.len() != 3 {
            return None;
        }
        let mut base_val = None;
        let mut kind_val = None;
        let mut slots_val = None;
        for (comp_id, comp_val) in data.components.iter() {
            if comp_id.owner != selector_owner {
                return None;
            }
            match comp_id.index {
                0 => base_val = Some(*comp_val),
                1 => kind_val = Some(*comp_val),
                2 => slots_val = Some(*comp_val),
                _ => return None,
            }
        }
        let base_val = base_val?;
        let kind_val = kind_val?;
        let slots_val = slots_val?;

        // Decode SelectorBase (Named(name: String) | Subscript)
        let base = {
            let StaticValueData::Variant(vid) = self.get(base_val).ok()? else {
                return None;
            };
            let v = self.get_variant(*vid).ok()?;
            match v.variant.selector.name()? {
                "Subscript" => telos_common::selector::SelectorBase::Subscript,
                "Named" if v.fields.len() == 1 => {
                    let StaticValueData::String(sid) = self.get(v.fields[0].1).ok()? else {
                        return None;
                    };
                    telos_common::selector::SelectorBase::Named(self.get_string(*sid)?.to_string())
                }
                _ => return None,
            }
        };

        // Decode SelectorKind (Getter | Setter | Method | SubscriptGet | SubscriptSet)
        let kind = {
            let StaticValueData::Variant(vid) = self.get(kind_val).ok()? else {
                return None;
            };
            let v = self.get_variant(*vid).ok()?;
            match v.variant.selector.name()? {
                "Getter" => telos_common::selector::SelectorKind::Getter,
                "Setter" => telos_common::selector::SelectorKind::Setter,
                "Method" => telos_common::selector::SelectorKind::Method,
                "SubscriptGet" => telos_common::selector::SelectorKind::SubscriptGet,
                "SubscriptSet" => telos_common::selector::SelectorKind::SubscriptSet,
                _ => return None,
            }
        };

        // Decode slots pack (Positional | Label(name: String))
        let slots = {
            let StaticValueData::Pack(pack_id) = self.get(slots_val).ok()? else {
                return None;
            };
            let items = self.pack_positionals(*pack_id).ok()?;
            let mut decoded = Vec::with_capacity(items.len());
            for &item in items {
                let StaticValueData::Variant(vid) = self.get(item).ok()? else {
                    return None;
                };
                let v = self.get_variant(*vid).ok()?;
                match v.variant.selector.name()? {
                    "Positional" => decoded.push(telos_common::selector::SelectorSlot::Positional),
                    "Label" if v.fields.len() == 1 => {
                        let StaticValueData::String(sid) = self.get(v.fields[0].1).ok()? else {
                            return None;
                        };
                        decoded.push(telos_common::selector::SelectorSlot::Label(self.get_string(*sid)?.to_string()));
                    }
                    _ => return None,
                }
            }
            decoded.into_boxed_slice()
        };

        telos_common::selector::Selector::new(base, kind, slots).ok()
    }

    /// Returns the Selector component and Pack needing a visible-lane copy.
    /// The canonical Universe declaration has three components: base, kind, slots.
    pub(crate) fn selector_slots_to_flatten(
        &self,
        owner: &crate::identity::DeclarationId,
        components: &[(DataComponentId, StaticValueRef)],
    ) -> Result<Option<(usize, StaticPackId)>, StaticValueStoreError> {
        if owner.name.as_ref() != "Selector" || *owner != crate::core_surface::universe_declaration(telos_native_meta::UniverseKey::Selector) {
            return Ok(None);
        }
        let mut slots = components.iter().enumerate().filter(|(_, (id, _))| id.owner == *owner && id.index == 2);
        let (index, (_, value)) = slots.next().ok_or(StaticValueStoreError::InvalidDataComponents)?;
        if slots.next().is_some() || components.len() != 3 {
            return Err(StaticValueStoreError::InvalidDataComponents);
        }
        let StaticValueData::Pack(pack) = *self.get(*value)? else {
            return Err(StaticValueStoreError::InvalidDataComponents);
        };
        let (view, backing) = self.get_pack(pack)?;
        if view.labeled_len != 0 {
            return Err(StaticValueStoreError::InvalidDataComponents);
        }
        let _ = self.pack_positionals(pack)?;
        if view.positional_start == 0 && view.positional_len as usize == backing.positionals.len() && view.labeled_start == 0 && backing.labels.is_empty() {
            return Ok(None);
        }
        Ok(Some((index, pack)))
    }

    fn normalize_selector_slots(
        &mut self,
        owner: &crate::identity::DeclarationId,
        components: &mut [(DataComponentId, StaticValueRef)],
    ) -> Result<(), StaticValueStoreError> {
        if let Some((index, pack)) = self.selector_slots_to_flatten(owner, components)? {
            let visible = self.pack_positionals(pack)?.to_vec();
            components[index].1 = self.intern_pack(visible, Vec::new())?;
        }
        Ok(())
    }

    /// Interns a variant value reconstructed from durable metadata without re-checking declaration tables.
    pub fn intern_variant_reconstructed(
        &mut self,
        variant: crate::identity::VariantId,
        result_type: TypeId,
        fields: Vec<(crate::identity::VariantFieldId, StaticValueRef)>,
    ) -> Result<StaticValueRef, StaticValueStoreError> {
        self.check_children(fields.iter().map(|(_, value)| *value))?;
        let node = StaticVariantValue {
            variant,
            result_type,
            fields: fields.into_boxed_slice(),
        };
        let id = if let Some(&id) = self.variant_value_ids.get(&node) {
            id
        } else if let Some(id) = self.frozen.as_ref().and_then(|f| f.find_variant_value(&node)) {
            id
        } else {
            let frozen_len = self.frozen.as_ref().map_or(0, |f| f.variant_values.len());
            let id = StaticVariantValueId((frozen_len + self.variant_values.len()) as u32);
            self.variant_values.push_back(node.clone());
            self.variant_value_ids.insert(node, id);
            id
        };
        Ok(self.intern(StaticValueData::Variant(id)))
    }

    /// Derives the ordinary Telos type for a static value through `TypeStore`
    /// and the supplied canonical declaration products.
    pub fn static_value_type(
        &mut self,
        reference: StaticValueRef,
        types: &mut TypeStore,
        data: &crate::data_semantics::DataSemanticTable,
        enums: &crate::enum_semantics::EnumSemanticTable,
    ) -> Result<TypeId, StaticValueStoreError> {
        let value = self.get(reference)?.clone();
        Ok(match value {
            StaticValueData::Unit => types.unit(),
            StaticValueData::Bool(_) => self.builtin_type(types, telos_native_meta::UniverseKey::Bool)?,
            StaticValueData::Char(_) => self.builtin_type(types, telos_native_meta::UniverseKey::Char)?,
            StaticValueData::Int(_) => self.builtin_type(types, telos_native_meta::UniverseKey::Int)?,
            StaticValueData::Float(_) => self.builtin_type(types, telos_native_meta::UniverseKey::Float)?,
            StaticValueData::Range(_) => self.builtin_type(types, telos_native_meta::UniverseKey::Range)?,
            StaticValueData::String(_) => self.builtin_type(types, telos_native_meta::UniverseKey::String)?,
            StaticValueData::Symbol(_) => self.builtin_type(types, telos_native_meta::UniverseKey::Symbol)?,
            StaticValueData::SelectorPattern(_) => self.builtin_type(types, telos_native_meta::UniverseKey::SelectorPattern)?,
            StaticValueData::Type(ty) => {
                self.checked_kind(ty, types)?;
                ty
            }
            StaticValueData::TestCarrier(ty) => {
                let kind = self.checked_kind(ty, types)?;
                if kind != KindId::TYPE {
                    return Err(StaticValueStoreError::NonProperType { ty, kind });
                }
                let test_of = crate::typing_builtins::TypingBuiltins::shared()
                    .map(|builtins| builtins.test_of.clone())
                    .ok_or(StaticValueStoreError::StructuralValueNeedsSemanticProducts)?;
                let form_kind = types.arrow_kind(Box::new([KindId::TYPE]), KindId::TYPE);
                let origin = types.nominal_form(test_of, form_kind);
                types
                    .apply_type_form(origin, &[ty])
                    .map_err(|_| StaticValueStoreError::StructuralValueNeedsSemanticProducts)?
            }
            StaticValueData::Tuple(id) => {
                let positionals = self.tuple_positionals(id)?.to_vec();
                let labeled = self.tuple_labeled(id)?;
                let mut elements = Vec::with_capacity(positionals.len() + labeled.len());
                for child in positionals {
                    elements.push(TupleTypeElement::unlabeled(self.static_value_type(child, types, data, enums)?));
                }
                for (label, child) in labeled {
                    let spelling = self.get_symbol(label).ok_or(StaticValueStoreError::UnknownValue(label.0))?.to_owned();
                    elements.push(TupleTypeElement {
                        label: Some(spelling.into_boxed_str()),
                        ty: self.static_value_type(child, types, data, enums)?,
                    });
                }
                types.tuple(elements.into_boxed_slice())
            }
            StaticValueData::Sequence(id) => {
                let sequence = self.get_sequence(id)?;
                let kind = self.checked_kind(sequence.result_type, types)?;
                if kind != KindId::TYPE {
                    return Err(StaticValueStoreError::NonProperType {
                        ty: sequence.result_type,
                        kind,
                    });
                }
                sequence.result_type
            }
            StaticValueData::Record(id) => {
                let fields = self.get_record(id)?.to_vec();
                let fields = fields
                    .iter()
                    .map(|field| {
                        self.static_value_type(field.value, types, data, enums)
                            .map(|ty| RecordRowField::required(field.key.clone(), ty))
                    })
                    .collect::<Result<Vec<_>, _>>()?;
                types
                    .record_row_type_checked(fields, RecordRowTail::Closed)
                    .map_err(|_| StaticValueStoreError::InvalidRecordType)?
            }
            StaticValueData::Data(id) => {
                let node = self.get_data(id)?;
                let info = data.data_info(&node.owner).ok_or(StaticValueStoreError::InvalidDataIdentity)?;
                if !info.is_static_capable() {
                    return Err(StaticValueStoreError::RuntimeOnlyData);
                }
                if info.owner != node.owner
                    || info.constructor.constructor != node.constructor
                    || info.components.len() != node.components.len()
                    || info
                        .components
                        .iter()
                        .zip(node.components.iter())
                        .any(|(expected, (actual, _))| expected.id != *actual)
                {
                    return Err(StaticValueStoreError::InvalidDataIdentity);
                }
                self.checked_kind(node.result_type, types)?;
                node.result_type
            }
            StaticValueData::Variant(id) => {
                let node = self.get_variant(id)?;
                let info = enums.variant_info(&node.variant).ok_or(StaticValueStoreError::InvalidVariantPayload)?;
                if !enums.enum_info(&node.variant.owner).is_some_and(|owner| owner.is_static_capable()) {
                    return Err(StaticValueStoreError::RuntimeOnlyData);
                }
                if info.id != node.variant
                    || info.fields.len() != node.fields.len()
                    || info.fields.iter().zip(node.fields.iter()).any(|(expected, (actual, _))| expected.id != *actual)
                {
                    return Err(StaticValueStoreError::InvalidVariantPayload);
                }
                self.checked_kind(node.result_type, types)?;
                node.result_type
            }
            StaticValueData::Pack(id) => {
                let pos = self.pack_positionals(id)?.to_vec();
                let lab = self.pack_labeled(id)?;
                let mut elements = Vec::with_capacity(pos.len() + lab.len());
                for p in pos {
                    let ty = self.static_value_type(p, types, data, enums)?;
                    elements.push(crate::types::store::PackTypeElement::unlabeled(ty));
                }
                for (sym_id, val) in lab {
                    let spelling: Box<str> = self.get_symbol(sym_id).ok_or(StaticValueStoreError::UnknownValue(sym_id.0))?.into();
                    let ty = self.static_value_type(val, types, data, enums)?;
                    elements.push(crate::types::store::PackTypeElement::labeled(spelling, ty));
                }
                types
                    .pack(elements.into_boxed_slice())
                    .map_err(|_| StaticValueStoreError::StructuralValueNeedsSemanticProducts)?
            }
            StaticValueData::BoundFamily(ref family) => {
                family.validate_shape(types)?;
                family.family_type
            }
            StaticValueData::LayoutSlot(id) => {
                let slot = self.get_layout_slot(id)?;
                self.checked_kind(slot.result_type, types)?;
                slot.result_type
            }
        })
    }

    /// Interns a type-level value (proper type or other kinded term) after
    /// validating it against the supplied type store.  Rejects pack
    /// representations, which are not first-class type-level values.
    pub fn intern_type(&mut self, ty: TypeId, types: &TypeStore) -> Result<StaticValueRef, StaticValueStoreError> {
        let kind = self.checked_kind(ty, types)?;
        if matches!(types.get_kind(kind), crate::types::KindData::PackRepr { .. }) {
            return Err(StaticValueStoreError::PackRepresentationAsType(ty));
        }
        Ok(self.intern(StaticValueData::Type(ty)))
    }

    /// Compatibility alias — redirects to `intern_type` which now accepts all
    /// non-PackRepr kinded terms.
    #[inline]
    pub fn intern_static_term(&mut self, ty: TypeId, types: &TypeStore) -> Result<StaticValueRef, StaticValueStoreError> {
        self.intern_type(ty, types)
    }

    /// Looks up a value, rejecting refs from another store lineage.
    pub fn get(&self, reference: StaticValueRef) -> Result<&StaticValueData, StaticValueStoreError> {
        self.check_store(reference)?;
        self.get_value(reference.value).ok_or(StaticValueStoreError::UnknownValue(reference.value.0))
    }

    /// Looks up value data by id.
    pub fn get_value(&self, id: StaticValueId) -> Option<&StaticValueData> {
        let index = id.0 as usize;
        if let Some(frozen) = &self.frozen {
            if index < frozen.values.len() {
                return Some(&frozen.values[index]);
            }
            self.values.get(index - frozen.values.len())
        } else {
            self.values.get(index)
        }
    }

    /// Looks up interned string contents by id.
    pub fn get_string(&self, id: StaticStringId) -> Option<&str> {
        let index = id.0 as usize;
        if let Some(frozen) = &self.frozen {
            if index < frozen.strings.len() {
                return Some(&frozen.strings[index]);
            }
            self.strings.get(index - frozen.strings.len()).map(|s| s.as_ref())
        } else {
            self.strings.get(index).map(|s| s.as_ref())
        }
    }

    /// Looks up interned symbol spelling by id.
    pub fn get_symbol(&self, id: StaticSymbolId) -> Option<&str> {
        let index = id.0 as usize;
        if let Some(frozen) = &self.frozen {
            if index < frozen.symbols.len() {
                return Some(&frozen.symbols[index]);
            }
            self.symbols.get(index - frozen.symbols.len()).map(|s| s.as_ref())
        } else {
            self.symbols.get(index).map(|s| s.as_ref())
        }
    }

    /// Converts a reduced static value into an owned canonical Record key.
    /// String and Symbol contents are copied out of store-local intern tables.
    pub fn field_key_of(&self, reference: StaticValueRef) -> Result<FieldKey, StaticValueStoreError> {
        match self.get(reference)? {
            StaticValueData::String(id) => self.get_string(*id).map(FieldKey::string).ok_or(StaticValueStoreError::UnknownValue(id.0)),
            StaticValueData::Symbol(id) => self.get_symbol(*id).map(FieldKey::symbol).ok_or(StaticValueStoreError::UnknownValue(id.0)),
            StaticValueData::Int(value) => Ok(FieldKey::int(value.clone())),
            StaticValueData::Bool(value) => Ok(FieldKey::bool(*value)),
            _ => Err(StaticValueStoreError::NotAFieldKey),
        }
    }

    /// Returns a value's semantic domain using the paired canonical type store.
    pub fn domain_of(&self, reference: StaticValueRef, types: &TypeStore) -> Result<StaticValueDomain, StaticValueStoreError> {
        let domain = match self.get(reference)? {
            StaticValueData::Unit => StaticValueDomain::ValueType(types.unit()),
            StaticValueData::Bool(_) => StaticValueDomain::ValueType(self.builtin_type(types, telos_native_meta::UniverseKey::Bool)?),
            StaticValueData::Char(_) => StaticValueDomain::ValueType(self.builtin_type(types, telos_native_meta::UniverseKey::Char)?),
            StaticValueData::Int(_) => StaticValueDomain::ValueType(self.builtin_type(types, telos_native_meta::UniverseKey::Int)?),
            StaticValueData::Float(_) => StaticValueDomain::ValueType(self.builtin_type(types, telos_native_meta::UniverseKey::Float)?),
            StaticValueData::Range(_) => StaticValueDomain::ValueType(self.builtin_type(types, telos_native_meta::UniverseKey::Range)?),
            StaticValueData::String(_) => StaticValueDomain::ValueType(self.builtin_type(types, telos_native_meta::UniverseKey::String)?),
            StaticValueData::Symbol(_) => StaticValueDomain::ValueType(self.builtin_type(types, telos_native_meta::UniverseKey::Symbol)?),
            StaticValueData::SelectorPattern(_) => StaticValueDomain::ValueType(self.builtin_type(types, telos_native_meta::UniverseKey::SelectorPattern)?),
            StaticValueData::Type(ty) | StaticValueData::TestCarrier(ty) => StaticValueDomain::Kind(self.checked_kind(*ty, types)?),
            StaticValueData::Tuple(_)
            | StaticValueData::Sequence(_)
            | StaticValueData::Record(_)
            | StaticValueData::Data(_)
            | StaticValueData::Variant(_)
            | StaticValueData::Pack(_)
            | StaticValueData::BoundFamily(_)
            | StaticValueData::LayoutSlot(_) => {
                return Err(StaticValueStoreError::StructuralValueNeedsSemanticProducts);
            }
        };
        Ok(domain)
    }

    /// Compares values by Telos value equality, separate from representation identity.
    pub fn semantic_eq(&self, left: StaticValueRef, right: StaticValueRef) -> Result<bool, StaticValueStoreError> {
        let left = self.get(left)?;
        let right = self.get(right)?;
        Ok(match (left, right) {
            (StaticValueData::Unit, StaticValueData::Unit) => true,
            (StaticValueData::Bool(a), StaticValueData::Bool(b)) => a == b,
            (StaticValueData::Char(a), StaticValueData::Char(b)) => a == b,
            (StaticValueData::Int(a), StaticValueData::Int(b)) => a.to_bigint() == b.to_bigint(),
            (StaticValueData::Float(a), StaticValueData::Float(b)) => static_float_eq(a, b),
            (StaticValueData::Range(a), StaticValueData::Range(b)) => a.semantic_eq(b),
            (StaticValueData::String(a), StaticValueData::String(b)) => self.get_string(*a) == self.get_string(*b),
            (StaticValueData::Symbol(a), StaticValueData::Symbol(b)) => self.get_symbol(*a) == self.get_symbol(*b),
            (StaticValueData::SelectorPattern(a), StaticValueData::SelectorPattern(b)) => a == b,
            (StaticValueData::Type(a) | StaticValueData::TestCarrier(a), StaticValueData::Type(b) | StaticValueData::TestCarrier(b)) => a == b,
            (StaticValueData::Tuple(a), StaticValueData::Tuple(b)) => {
                let left_pos = self.tuple_positional_ids(*a)?;
                let right_pos = self.tuple_positional_ids(*b)?;
                let left_labels = self.tuple_labels(*a)?;
                let right_labels = self.tuple_labels(*b)?;
                let left_lab_vals = self.tuple_labeled_value_ids(*a)?;
                let right_lab_vals = self.tuple_labeled_value_ids(*b)?;
                if left_pos.len() != right_pos.len() || left_labels.len() != right_labels.len() {
                    return Ok(false);
                }
                for (&left_value, &right_value) in left_pos.iter().zip(right_pos.iter()) {
                    if !self.semantic_eq(StaticValueRef::new(self.id, left_value), StaticValueRef::new(self.id, right_value))? {
                        return Ok(false);
                    }
                }
                for ((left_label, left_value), (right_label, right_value)) in left_labels
                    .iter()
                    .copied()
                    .zip(left_lab_vals.iter().copied())
                    .zip(right_labels.iter().copied().zip(right_lab_vals.iter().copied()))
                {
                    let left_spelling = self.get_symbol(left_label).ok_or(StaticValueStoreError::UnknownValue(left_label.0))?;
                    let right_spelling = self.get_symbol(right_label).ok_or(StaticValueStoreError::UnknownValue(right_label.0))?;
                    if left_spelling != right_spelling
                        || !self.semantic_eq(StaticValueRef::new(self.id, left_value), StaticValueRef::new(self.id, right_value))?
                    {
                        return Ok(false);
                    }
                }
                true
            }
            (StaticValueData::Sequence(a), StaticValueData::Sequence(b)) => {
                let left = self.get_sequence(*a)?;
                let right = self.get_sequence(*b)?;
                left.result_type == right.result_type
                    && left.elements.len() == right.elements.len()
                    && left
                        .elements
                        .iter()
                        .zip(right.elements.iter())
                        .try_fold(true, |same, (a, b)| Ok::<_, StaticValueStoreError>(same && self.semantic_eq(*a, *b)?))?
            }
            (StaticValueData::Record(a), StaticValueData::Record(b)) => {
                let left = self.get_record(*a)?;
                let right = self.get_record(*b)?;
                left.len() == right.len()
                    && left.iter().zip(right.iter()).try_fold(true, |same, (a, b)| {
                        Ok::<_, StaticValueStoreError>(same && a.key == b.key && self.semantic_eq(a.value, b.value)?)
                    })?
            }
            (StaticValueData::Data(a), StaticValueData::Data(b)) => {
                let a = self.get_data(*a)?;
                let b = self.get_data(*b)?;
                a.owner == b.owner
                    && a.constructor == b.constructor
                    && a.result_type == b.result_type
                    && a.components.len() == b.components.len()
                    && a.components.iter().zip(b.components.iter()).try_fold(true, |same, ((aid, av), (bid, bv))| {
                        Ok::<_, StaticValueStoreError>(same && aid == bid && self.semantic_eq(*av, *bv)?)
                    })?
            }
            (StaticValueData::Variant(a), StaticValueData::Variant(b)) => {
                let a = self.get_variant(*a)?;
                let b = self.get_variant(*b)?;
                a.variant == b.variant
                    && a.result_type == b.result_type
                    && a.fields.len() == b.fields.len()
                    && a.fields.iter().zip(b.fields.iter()).try_fold(true, |same, ((aid, av), (bid, bv))| {
                        Ok::<_, StaticValueStoreError>(same && aid == bid && self.semantic_eq(*av, *bv)?)
                    })?
            }
            (StaticValueData::Pack(a), StaticValueData::Pack(b)) => {
                let pos_a = self.pack_positionals(*a)?;
                let pos_b = self.pack_positionals(*b)?;
                if pos_a.len() != pos_b.len() {
                    return Ok(false);
                }
                for (&va, &vb) in pos_a.iter().zip(pos_b.iter()) {
                    if !self.semantic_eq(va, vb)? {
                        return Ok(false);
                    }
                }
                let lab_a = self.pack_labeled(*a)?;
                let lab_b = self.pack_labeled(*b)?;
                if lab_a.len() != lab_b.len() {
                    return Ok(false);
                }
                for ((sa, va), (sb, vb)) in lab_a.into_iter().zip(lab_b) {
                    let text_a = self.get_symbol(sa).ok_or(StaticValueStoreError::UnknownValue(sa.0))?;
                    let text_b = self.get_symbol(sb).ok_or(StaticValueStoreError::UnknownValue(sb.0))?;
                    if text_a != text_b || !self.semantic_eq(va, vb)? {
                        return Ok(false);
                    }
                }
                true
            }
            (StaticValueData::BoundFamily(a), StaticValueData::BoundFamily(b)) => a.allocation == b.allocation,
            (StaticValueData::LayoutSlot(a), StaticValueData::LayoutSlot(b)) => self.get_layout_slot(*a)? == self.get_layout_slot(*b)?,
            _ => false,
        })
    }

    /// Returns a deterministic content fingerprint for this primitive value.
    pub fn content_fingerprint(&self, reference: StaticValueRef) -> Result<u64, StaticValueStoreError> {
        let value = self.get(reference)?;
        let mut hash = StableFnv64::new();
        match value {
            StaticValueData::Unit => hash.byte(0),
            StaticValueData::Bool(value) => {
                hash.byte(1);
                hash.byte(u8::from(*value));
            }
            StaticValueData::Char(value) => {
                hash.byte(13);
                hash.u32(*value as u32);
            }
            StaticValueData::Int(value) => {
                hash.byte(2);
                hash.bytes(&value.to_bigint().to_signed_bytes_le());
            }
            StaticValueData::Float(value) => {
                hash.byte(3);
                hash.u64(value.bits());
            }
            StaticValueData::Range(value) => {
                hash.byte(18);
                let mut fp = telos_type_meta::fingerprint::FingerprintBuilder::new();
                value.write_fingerprint(&mut fp);
                fp.finish().hash(&mut hash);
            }
            StaticValueData::String(id) => {
                hash.byte(4);
                let s = self.get_string(*id).ok_or(StaticValueStoreError::UnknownValue(id.0))?;
                hash.bytes(s.as_bytes());
            }
            StaticValueData::Symbol(id) => {
                hash.byte(5);
                let s = self.get_symbol(*id).ok_or(StaticValueStoreError::UnknownValue(id.0))?;
                hash.bytes(s.as_bytes());
            }
            StaticValueData::SelectorPattern(pattern) => {
                hash.byte(16);
                hash.bytes(pattern.encode().as_bytes());
            }
            StaticValueData::Type(ty) => {
                hash.byte(6);
                hash.u32(ty.0);
            }
            StaticValueData::TestCarrier(ty) => {
                hash.byte(17);
                hash.u32(ty.0);
            }
            StaticValueData::Tuple(id) => {
                hash.byte(8);
                let positionals = self.tuple_positional_ids(*id)?;
                let labels = self.tuple_labels(*id)?;
                let labeled_values = self.tuple_labeled_value_ids(*id)?;
                hash.u64(positionals.len() as u64);
                hash.u64(labels.len() as u64);
                for &child in positionals {
                    hash.u64(self.content_fingerprint(StaticValueRef::new(self.id, child))?);
                }
                for (&label, &child) in labels.iter().zip(labeled_values.iter()) {
                    let spelling = self.get_symbol(label).ok_or(StaticValueStoreError::UnknownValue(label.0))?;
                    hash.bytes(spelling.as_bytes());
                    hash.u64(self.content_fingerprint(StaticValueRef::new(self.id, child))?);
                }
            }
            StaticValueData::Sequence(id) => {
                hash.byte(14);
                let sequence = self.get_sequence(*id)?;
                hash.u32(sequence.result_type.0);
                hash.u64(sequence.elements.len() as u64);
                for child in sequence.elements.iter() {
                    hash.u64(self.content_fingerprint(*child)?);
                }
            }
            StaticValueData::Record(id) => {
                hash.byte(9);
                let fields = self.get_record(*id)?;
                hash.u64(fields.len() as u64);
                for field in fields.iter() {
                    hash.bytes(&field.key.stable_fingerprint_bytes());
                    hash.u64(self.content_fingerprint(field.value)?);
                }
            }
            StaticValueData::Data(id) => {
                hash.byte(10);
                let node = self.get_data(*id)?;
                node.owner.hash(&mut hash);
                node.constructor.hash(&mut hash);
                hash.u32(node.result_type.0);
                for (component, value) in node.components.iter() {
                    component.hash(&mut hash);
                    hash.u64(self.content_fingerprint(*value)?);
                }
            }
            StaticValueData::Variant(id) => {
                hash.byte(11);
                let node = self.get_variant(*id)?;
                node.variant.hash(&mut hash);
                hash.u32(node.result_type.0);
                for (field, value) in node.fields.iter() {
                    field.hash(&mut hash);
                    hash.u64(self.content_fingerprint(*value)?);
                }
            }
            StaticValueData::Pack(id) => {
                hash.byte(12);
                let pos = self.pack_positionals(*id)?;
                hash.u64(pos.len() as u64);
                let lab = self.pack_labeled(*id)?;
                hash.u64(lab.len() as u64);
                for &child in pos {
                    hash.u64(self.content_fingerprint(child)?);
                }
                for (sym_id, child) in lab {
                    let spelling = self.get_symbol(sym_id).ok_or(StaticValueStoreError::UnknownValue(sym_id.0))?;
                    hash.bytes(spelling.as_bytes());
                    hash.u64(self.content_fingerprint(child)?);
                }
            }
            StaticValueData::BoundFamily(family) => {
                hash.byte(15);
                family.allocation.hash(&mut hash);
                hash.u64(self.content_fingerprint(family.receiver)?);
                hash.u32(family.receiver_type.0);
                hash.u32(family.family_type.0);
                family.spec.hash(&mut hash);
                family.viewer.hash(&mut hash);
                family.members.hash(&mut hash);
            }
            StaticValueData::LayoutSlot(id) => {
                hash.byte(13);
                let slot = self.get_layout_slot(*id)?;
                slot.application.hash(&mut hash);
                hash.bytes(slot.key.as_bytes());
                hash.u32(slot.result_type.0);
            }
        }
        Ok(hash.finish())
    }

    /// Hashes a value by Telos equality, so semantically equal values have equal hashes.
    pub fn semantic_hash(&self, reference: StaticValueRef) -> Result<u64, StaticValueStoreError> {
        let value = self.get(reference)?;
        let mut hash = StableFnv64::new();
        match value {
            StaticValueData::Unit => hash.byte(0),
            StaticValueData::Bool(value) => {
                hash.byte(1);
                hash.byte(u8::from(*value));
            }
            StaticValueData::Char(value) => {
                hash.byte(13);
                hash.u32(*value as u32);
            }
            StaticValueData::Int(value) => {
                hash.byte(2);
                hash.bytes(&value.to_bigint().to_signed_bytes_le());
            }
            StaticValueData::Float(value) => {
                hash.byte(3);
                hash.u64(static_float_hash(value));
            }
            StaticValueData::Range(value) => {
                hash.byte(18);
                value.hash_semantic(&mut hash);
            }
            StaticValueData::String(id) => {
                hash.byte(4);
                let s = self.get_string(*id).ok_or(StaticValueStoreError::UnknownValue(id.0))?;
                hash.bytes(s.as_bytes());
            }
            StaticValueData::Symbol(id) => {
                hash.byte(5);
                let s = self.get_symbol(*id).ok_or(StaticValueStoreError::UnknownValue(id.0))?;
                hash.bytes(s.as_bytes());
            }
            StaticValueData::SelectorPattern(pattern) => {
                hash.byte(16);
                hash.bytes(pattern.encode().as_bytes());
            }
            StaticValueData::Type(ty) | StaticValueData::TestCarrier(ty) => {
                hash.byte(6);
                hash.u32(ty.0);
            }
            StaticValueData::Tuple(id) => {
                hash.byte(8);
                let positionals = self.tuple_positional_ids(*id)?;
                let labels = self.tuple_labels(*id)?;
                let labeled_values = self.tuple_labeled_value_ids(*id)?;
                hash.u64(positionals.len() as u64);
                hash.u64(labels.len() as u64);
                for &child in positionals {
                    hash.u64(self.semantic_hash(StaticValueRef::new(self.id, child))?);
                }
                for (&label, &child) in labels.iter().zip(labeled_values.iter()) {
                    let spelling = self.get_symbol(label).ok_or(StaticValueStoreError::UnknownValue(label.0))?;
                    hash.bytes(spelling.as_bytes());
                    hash.u64(self.semantic_hash(StaticValueRef::new(self.id, child))?);
                }
            }
            StaticValueData::Sequence(id) => {
                hash.byte(14);
                let sequence = self.get_sequence(*id)?;
                hash.u32(sequence.result_type.0);
                hash.u64(sequence.elements.len() as u64);
                for child in sequence.elements.iter() {
                    hash.u64(self.semantic_hash(*child)?);
                }
            }
            StaticValueData::Record(id) => {
                hash.byte(9);
                let fields = self.get_record(*id)?;
                hash.u64(fields.len() as u64);
                for field in fields.iter() {
                    hash.bytes(&field.key.stable_fingerprint_bytes());
                    hash.u64(self.semantic_hash(field.value)?);
                }
            }
            StaticValueData::Data(id) => {
                hash.byte(10);
                let node = self.get_data(*id)?;
                node.owner.hash(&mut hash);
                node.constructor.hash(&mut hash);
                hash.u32(node.result_type.0);
                for (component, value) in node.components.iter() {
                    component.hash(&mut hash);
                    hash.u64(self.semantic_hash(*value)?);
                }
            }
            StaticValueData::Variant(id) => {
                hash.byte(11);
                let node = self.get_variant(*id)?;
                node.variant.hash(&mut hash);
                hash.u32(node.result_type.0);
                for (field, value) in node.fields.iter() {
                    field.hash(&mut hash);
                    hash.u64(self.semantic_hash(*value)?);
                }
            }
            StaticValueData::Pack(id) => {
                hash.byte(12);
                let pos = self.pack_positionals(*id)?;
                hash.u64(pos.len() as u64);
                let lab = self.pack_labeled(*id)?;
                hash.u64(lab.len() as u64);
                for &child in pos {
                    hash.u64(self.semantic_hash(child)?);
                }
                for (sym_id, child) in lab {
                    let spelling = self.get_symbol(sym_id).ok_or(StaticValueStoreError::UnknownValue(sym_id.0))?;
                    hash.bytes(spelling.as_bytes());
                    hash.u64(self.semantic_hash(child)?);
                }
            }
            StaticValueData::BoundFamily(family) => {
                hash.byte(15);
                family.allocation.hash(&mut hash);
            }
            StaticValueData::LayoutSlot(id) => {
                hash.byte(13);
                let slot = self.get_layout_slot(*id)?;
                slot.application.hash(&mut hash);
                hash.bytes(slot.key.as_bytes());
                hash.u32(slot.result_type.0);
            }
        }
        Ok(hash.finish())
    }

    /// Checks a static value's derived ordinary type with the canonical relation engine.
    pub fn check_value_type(
        &mut self,
        reference: StaticValueRef,
        expected: TypeId,
        types: &mut TypeStore,
        data: &crate::data_semantics::DataSemanticTable,
        enums: &crate::enum_semantics::EnumSemanticTable,
        hierarchy: &dyn TypeHierarchy,
    ) -> Result<Assignability, StaticValueStoreError> {
        let actual = self.static_value_type(reference, types, data, enums)?;
        Ok(crate::types::relation::check_assignability(
            types,
            hierarchy,
            &TypeKnowledge::established(actual, EvidenceOrigin::ContextualDerivation),
            &TypeKnowledge::established(expected, EvidenceOrigin::DeclarationSemantics),
        ))
    }

    fn intern(&mut self, data: StaticValueData) -> StaticValueRef {
        let id = if let Some(&id) = self.interner.get(&data) {
            id
        } else if let Some(id) = self.frozen.as_ref().and_then(|f| f.find_value(&data)) {
            id
        } else {
            let frozen_len = self.frozen.as_ref().map_or(0, |f| f.values.len());
            let id = StaticValueId((frozen_len + self.values.len()) as u32);
            self.values.push_back(data.clone());
            self.interner.insert(data, id);
            id
        };
        StaticValueRef { store: self.id, value: id }
    }

    fn lookup_data(&self, data: &StaticValueData) -> Option<StaticValueRef> {
        let id = self
            .interner
            .get(data)
            .copied()
            .or_else(|| self.frozen.as_ref().and_then(|f| f.find_value(data)))?;
        Some(StaticValueRef { store: self.id, value: id })
    }

    /// Looks up an already-interned boolean without mutating the store.
    pub fn lookup_bool(&self, value: bool) -> Option<StaticValueRef> {
        self.lookup_data(&StaticValueData::Bool(value))
    }

    /// Looks up an already-interned char without mutating the store.
    pub fn lookup_char(&self, value: char) -> Option<StaticValueRef> {
        self.lookup_data(&StaticValueData::Char(value))
    }

    /// Looks up an already-interned integer without mutating the store.
    pub fn lookup_int(&self, value: impl Into<BigInt>) -> Option<StaticValueRef> {
        self.lookup_data(&StaticValueData::Int(StaticInt::new(value.into())))
    }

    /// Looks up an already-interned float without mutating the store.
    pub fn lookup_float(&self, value: StaticFloat) -> Option<StaticValueRef> {
        self.lookup_data(&StaticValueData::Float(value))
    }

    /// Looks up an already-interned UTF-8 string without mutating the store.
    pub fn lookup_string(&self, value: &str) -> Option<StaticValueRef> {
        let id = self
            .string_ids
            .get(value)
            .copied()
            .or_else(|| self.frozen.as_ref().and_then(|f| f.find_string(value)))?;
        self.lookup_data(&StaticValueData::String(id))
    }

    /// Looks up an already-interned symbol without mutating the store.
    pub fn lookup_symbol(&self, spelling: &str) -> Option<StaticValueRef> {
        let id = self
            .symbol_ids
            .get(spelling)
            .copied()
            .or_else(|| self.frozen.as_ref().and_then(|f| f.find_symbol(spelling)))?;
        self.lookup_data(&StaticValueData::Symbol(id))
    }

    fn check_store(&self, reference: StaticValueRef) -> Result<(), StaticValueStoreError> {
        if reference.store == self.id {
            return Ok(());
        }
        if let Some(frozen) = &self.frozen {
            if reference.store == frozen.id && (reference.value.0 as usize) < frozen.values.len() {
                return Ok(());
            }
        }
        Err(StaticValueStoreError::StoreMismatch {
            expected: self.id,
            actual: reference.store,
        })
    }

    fn check_children(&self, children: impl IntoIterator<Item = StaticValueRef>) -> Result<(), StaticValueStoreError> {
        for child in children {
            self.get(child)?;
        }
        Ok(())
    }

    fn checked_kind(&self, ty: TypeId, types: &TypeStore) -> Result<KindId, StaticValueStoreError> {
        if ty.index() >= types.len() {
            return Err(StaticValueStoreError::UnknownType(ty));
        }
        Ok(types.kind_of(ty))
    }

    fn builtin_type(&self, types: &TypeStore, key: telos_native_meta::UniverseKey) -> Result<TypeId, StaticValueStoreError> {
        let declaration = crate::core_surface::universe_declaration(key);
        let ty = types.nominal_type_id(&declaration).ok_or(StaticValueStoreError::UnknownType(TypeId::DUMMY))?;
        self.checked_kind(ty, types)?;
        Ok(ty)
    }
}

/// Telos Float equality: NaN is unequal to all values and both zeros compare equal.
pub fn static_float_eq(left: &StaticFloat, right: &StaticFloat) -> bool {
    left.to_f64() == right.to_f64()
}

/// Coherent Telos Float hash that normalizes signed zero and NaN payloads.
pub fn static_float_hash(value: &StaticFloat) -> u64 {
    let float = value.to_f64();
    if float == 0.0 {
        0
    } else if float.is_nan() {
        0x7ff8_0000_0000_0000
    } else {
        float.to_bits()
    }
}

#[derive(Clone, Copy)]
struct StableFnv64(u64);

impl StableFnv64 {
    const OFFSET: u64 = 0xcbf2_9ce4_8422_2325;
    const PRIME: u64 = 0x0000_0100_0000_01b3;

    const fn new() -> Self {
        Self(Self::OFFSET)
    }

    fn byte(&mut self, byte: u8) {
        self.0 ^= u64::from(byte);
        self.0 = self.0.wrapping_mul(Self::PRIME);
    }

    fn bytes(&mut self, bytes: &[u8]) {
        self.u64(bytes.len() as u64);
        for byte in bytes {
            self.byte(*byte);
        }
    }

    fn u32(&mut self, value: u32) {
        for byte in value.to_le_bytes() {
            self.byte(byte);
        }
    }

    fn u64(&mut self, value: u64) {
        for byte in value.to_le_bytes() {
            self.byte(byte);
        }
    }
}

impl Hasher for StableFnv64 {
    fn finish(&self) -> u64 {
        self.0
    }
    fn write(&mut self, bytes: &[u8]) {
        self.bytes(bytes);
    }
}

#[cfg(test)]
mod persistent_root_tests {
    use super::{StaticValueData, StaticValueStore, StaticValueStoreError};
    use std::ptr;

    #[test]
    fn static_range_leaf_identity_relocation_and_metering() {
        use telos_type_meta::range_value::{StaticRange, StaticRangeBound};
        use telos_type_meta::scalar::StaticInt;
        let range = StaticRange::try_new(Some(StaticRangeBound::Int(StaticInt::Small(-2))), None, false).unwrap();
        let equal = StaticRange::try_new(Some(StaticRangeBound::FloatBits((-2.0f64).to_bits())), None, false).unwrap();
        let mut source = StaticValueStore::new();
        let int = source.intern_range(range.clone());
        assert_eq!(int, source.intern_range(range));
        let float = source.intern_range(equal);
        assert_ne!(int, float);
        assert!(source.semantic_eq(int, float).unwrap());
        assert_eq!(source.semantic_hash(int).unwrap(), source.semantic_hash(float).unwrap());
        assert_ne!(source.content_fingerprint(int).unwrap(), source.content_fingerprint(float).unwrap());
        assert!(source.value_edges(int.value_id()).unwrap().is_empty());

        let mut destination = StaticValueStore::new();
        destination.intern_bool(false);
        let mut charged = 0;
        let imported = destination
            .import_value_metered(
                &source,
                int,
                |_, _| {
                    charged += 1;
                    Ok::<_, StaticValueStoreError>(())
                },
                || Ok(()),
            )
            .unwrap();
        assert_eq!(charged, 1);
        assert_eq!(source.get(int).unwrap(), destination.get(imported).unwrap());
        assert_eq!(source.content_fingerprint(int).unwrap(), destination.content_fingerprint(imported).unwrap());
        assert_eq!(destination.import_value(&source, int).unwrap(), imported);
        let before = destination.len();
        let result = destination.import_value_metered(&source, float, |_, _| Err(StaticValueStoreError::NotATypeArgument), || Ok(()));
        assert_eq!(result, Err(StaticValueStoreError::NotATypeArgument));
        assert_eq!(destination.len(), before);
        let mut fork = destination.clone();
        let forked = fork.import_value(&source, float).unwrap();
        assert!(fork.get(forked).is_ok());
        assert!(destination.get(forked).is_err());
    }

    #[test]
    fn static_value_store_clone_shares_arenas_and_candidate_appends_are_isolated() {
        let mut committed = StaticValueStore::new();
        for value in 0..96 {
            committed.intern_int(value);
        }
        for index in 0..96 {
            committed.intern_string(format!("retained{index}"));
        }
        let committed_id = committed.id();
        let committed_len = committed.len();
        let first_value_address = &committed.values[0] as *const _;
        let mut candidate = committed.clone();

        assert!(committed.values.ptr_eq(&candidate.values));
        assert!(committed.interner.ptr_eq(&candidate.interner));
        let candidate_value = candidate.intern_int(10_000);

        assert_eq!(candidate.id(), committed_id);
        assert_eq!(committed.len(), committed_len);
        assert_eq!(candidate.len(), committed_len + 1);
        assert!(ptr::eq(first_value_address, &candidate.values[0] as *const _));
        assert!(committed.strings.ptr_eq(&candidate.strings));
        assert!(committed.string_ids.ptr_eq(&candidate.string_ids));
        assert!(candidate.get(candidate_value).is_ok());
        assert!(committed.get(candidate_value).is_err());
    }

    #[test]
    fn metered_import_distinguishes_forks_and_reuses_shared_roots() {
        let base = StaticValueStore::new();
        let mut source = base.clone();
        let mut destination = base;
        let expected = source.intern_int(11);
        let other = destination.intern_int(12);
        assert_eq!(expected, other);
        let mut charged = 0;
        let imported = destination
            .import_value_metered(
                &source,
                expected,
                |_, _| {
                    charged += 1;
                    Ok::<_, StaticValueStoreError>(())
                },
                || Ok(()),
            )
            .unwrap();
        assert_eq!(charged, 1);
        assert_ne!(imported, other);
        assert_eq!(destination.get(imported).unwrap(), source.get(expected).unwrap());

        let shared = destination.clone();
        charged = 0;
        let reused = destination
            .import_value_metered(
                &shared,
                imported,
                |_, _| {
                    charged += 1;
                    Ok::<_, StaticValueStoreError>(())
                },
                || Ok(()),
            )
            .unwrap();
        assert_eq!(reused, imported);
        assert_eq!(charged, 0);
    }

    #[test]
    fn metered_import_is_iterative_and_failure_is_transactional() {
        let mut source = StaticValueStore::new();
        let mut root = source.intern_int(7);
        let leaf = root;
        for _ in 0..512 {
            root = source.intern_tuple(vec![root]).unwrap();
        }
        let mut destination = StaticValueStore::new();
        let before = destination.len();
        let second = source.intern_int(8);
        let failure_root = source.intern_tuple(vec![leaf, second]).unwrap();
        let mut visits = 0;
        let failed = destination.import_value_metered(
            &source,
            failure_root,
            |_, _| {
                visits += 1;
                if visits == 3 { Err(StaticValueStoreError::NotATypeArgument) } else { Ok(()) }
            },
            || Ok(()),
        );
        assert!(matches!(failed, Err(StaticValueStoreError::NotATypeArgument)));
        assert_eq!(destination.len(), before);

        let mut imported = destination
            .import_value_metered(&source, root, |_, _| Ok::<_, StaticValueStoreError>(()), || Ok(()))
            .unwrap();
        for _ in 0..512 {
            let StaticValueData::Tuple(id) = destination.get(imported).unwrap() else {
                panic!("expected tuple")
            };
            imported = destination.get_tuple(*id).unwrap()[0];
        }
        assert_eq!(destination.get(imported).unwrap(), source.get(leaf).unwrap());
    }

    #[test]
    fn metered_import_preserves_nested_pack_views_and_variant_identity() {
        use crate::identity::{DeclarationId, ModuleId, VariantFieldId, VariantId};
        let mut source = StaticValueStore::new();
        let first = source.intern_int(1);
        let second = source.intern_int(2);
        let label = source.intern_symbol_id("tag");
        let root = source.intern_pack(vec![first, second], vec![(label, first)]).unwrap();
        let view = source.intern_pack_slice(root, 1, 1, 0, 1).unwrap();
        let owner = DeclarationId::new(ModuleId::universe_root(), "Choice".into());
        let selector = telos_common::selector::Selector::try_decode_exact("Box(_)").unwrap();
        let variant = VariantId::new(owner, selector);
        let result_type = crate::types::TypeStore::new().any();
        let value = source
            .intern_variant_reconstructed(variant.clone(), result_type, vec![(VariantFieldId::new(variant.clone(), 0), view)])
            .unwrap();
        let mut destination = StaticValueStore::new();
        let imported = destination
            .import_value_metered(&source, value, |_, _| Ok::<_, StaticValueStoreError>(()), || Ok(()))
            .unwrap();
        let StaticValueData::Variant(id) = destination.get(imported).unwrap() else {
            panic!("expected variant")
        };
        let data = destination.get_variant(*id).unwrap();
        assert_eq!(data.variant, variant);
        assert_eq!(data.result_type, result_type);
        let StaticValueData::Pack(id) = destination.get(data.fields[0].1).unwrap() else {
            panic!("expected pack")
        };
        let (slice, backing) = destination.get_pack(*id).unwrap();
        assert_eq!(
            (slice.positional_start, slice.positional_len, slice.labeled_start, slice.labeled_len),
            (1, 1, 0, 1)
        );
        assert_eq!(destination.get(backing.positionals[1]).unwrap(), source.get(second).unwrap());
        assert_eq!(destination.get_symbol(backing.labels[0]), Some("tag"));
        let rejected = destination.import_value_metered(&source, view, |_, _| Ok::<_, StaticValueStoreError>(()), || Ok(()));
        assert!(matches!(rejected, Err(StaticValueStoreError::NotATypeArgument)));
    }

    #[test]
    fn static_tuple_slice_reuses_backing_and_preserves_semantic_identity() {
        let mut store = StaticValueStore::new();
        let a = store.intern_int(10);
        let b = store.intern_int(20);
        let c = store.intern_int(30);
        let ready = store.intern_symbol_id("ready");
        let name = store.intern_symbol_id("name");
        let t_true = store.intern_bool(true);
        let t_str = store.intern_string("telos");
        let root = store.intern_tuple_lanes(vec![a, b, c], vec![(ready, t_true), (name, t_str)]).unwrap();
        let whole = store.intern_tuple_slice(root, 0, 3, 0, 2).unwrap();
        assert_eq!(whole, root, "whole-range slice must reuse existing StaticValueRef");
        let empty = store.intern_tuple_slice(root, 1, 0, 1, 0).unwrap();
        assert_eq!(empty, store.intern_unit(), "empty slice must canonicalize to Unit");
        let sub = store.intern_tuple_slice(root, 1, 2, 0, 1).unwrap();
        let direct = store.intern_tuple_lanes(vec![b, c], vec![(ready, t_true)]).unwrap();
        assert!(
            store.semantic_eq(sub, direct).unwrap(),
            "slice and direct tuple with equal visible elements must be semantically equal"
        );
        assert_eq!(
            store.semantic_hash(sub).unwrap(),
            store.semantic_hash(direct).unwrap(),
            "semantic_hash must depend on visible elements, not backing ID"
        );
        assert_eq!(
            store.content_fingerprint(sub).unwrap(),
            store.content_fingerprint(direct).unwrap(),
            "content_fingerprint must depend on visible elements, not backing ID"
        );
        assert_eq!(
            sub, direct,
            "canonical visible-content interner must yield identical StaticValueRef for slice and direct tuple"
        );
        let StaticValueData::Tuple(sub_id) = store.get(sub).unwrap() else {
            panic!("expected Tuple");
        };
        let StaticValueData::Tuple(root_id) = store.get(root).unwrap() else {
            panic!("expected Tuple");
        };
        assert_eq!(
            store.get_tuple_data(*sub_id).unwrap().backing,
            store.get_tuple_data(*root_id).unwrap().backing,
            "O(1) slice must share backing"
        );
        // Also test reverse order: direct created before slice!
        let direct2 = store.intern_tuple_lanes(vec![a, b], vec![(name, t_str)]).unwrap();
        let root2 = store.intern_tuple_lanes(vec![c, a, b], vec![(ready, t_true), (name, t_str)]).unwrap();
        let sub2 = store.intern_tuple_slice(root2, 1, 2, 1, 1).unwrap();
        assert_eq!(sub2, direct2, "slice of existing direct tuple must canonicalize to direct2");
        assert!(store.intern_tuple_slice(root, 3, 1, 0, 0).is_err());
    }
}
