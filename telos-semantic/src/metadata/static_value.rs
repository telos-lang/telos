//! Projection from session-local `StaticValueStore` into durable `StaticValueNodeEntry` table.

use crate::metadata::export::MetadataExportError;
use crate::metadata::stable_identity::{
    StableIdentityContext, to_field_key_ref, to_stable_data_component_with_context, to_stable_declaration_with_context, to_stable_variant_field_with_context,
    to_stable_variant_with_context,
};
use crate::static_value::{StaticSequenceFamily, StaticValueData, StaticValueRef, StaticValueStore};
use crate::types::id::TypeId;
use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;
use telos_type_meta::fingerprint::Fingerprint128;
use telos_type_meta::static_value::{StaticSequenceFamilyRef, StaticValueNode, StaticValueNodeEntry, StaticValueNodeId, compute_static_value_fingerprint};
use telos_type_meta::type_node::TypeNodeId;

#[derive(Default)]
struct StaticValueTableState {
    projected: HashMap<StaticValueNode, StaticValueNodeId>,
    entries: Vec<StaticValueNodeEntry>,
    ref_map: HashMap<StaticValueRef, StaticValueNodeId>,
    type_fingerprints: HashMap<TypeNodeId, Fingerprint128>,
}

/// The deduplicated value table of one metadata export.
///
/// Constants and type arguments share one table, and exporting a value can export types that carry
/// value arguments, which re-enter the table mid-export. State therefore sits behind a `RefCell`
/// and no borrow is held across a type-export callback.
#[derive(Default)]
pub struct StaticValueTable {
    state: RefCell<StaticValueTableState>,
}

impl StaticValueTable {
    /// Creates an empty, shareable table.
    pub fn new() -> Rc<Self> {
        Rc::new(Self::default())
    }

    /// Structural fingerprint of one already exported node.
    pub fn fingerprint(&self, id: StaticValueNodeId) -> Fingerprint128 {
        self.state.borrow().entries[id.0 as usize].structural_fingerprint
    }

    /// Whether no node has been exported.
    pub fn is_empty(&self) -> bool {
        self.state.borrow().entries.is_empty()
    }

    /// Takes the exported entries, leaving the table empty.
    pub fn take_entries(&self) -> Vec<StaticValueNodeEntry> {
        let mut state = self.state.borrow_mut();
        state.projected.clear();
        state.ref_map.clear();
        std::mem::take(&mut state.entries)
    }

    /// Seeds the table with already exported entries.
    pub fn seed(&self, entries: Vec<StaticValueNodeEntry>) {
        let mut state = self.state.borrow_mut();
        state.projected = entries
            .iter()
            .enumerate()
            .map(|(index, entry)| (entry.node.clone(), StaticValueNodeId(index as u32)))
            .collect();
        state.entries = entries;
    }
}

/// Exports values of one [`StaticValueStore`] into a shared [`StaticValueTable`].
pub struct StaticValueTableExporter<'a> {
    store: &'a StaticValueStore,
    context: StableIdentityContext<'a>,
    table: Rc<StaticValueTable>,
}

impl<'a> StaticValueTableExporter<'a> {
    pub fn new(store: &'a StaticValueStore, context: StableIdentityContext<'a>) -> Self {
        Self::sharing(store, context, StaticValueTable::new())
    }

    /// An exporter of `store`'s values into an existing table.
    pub fn sharing(store: &'a StaticValueStore, context: StableIdentityContext<'a>, table: Rc<StaticValueTable>) -> Self {
        Self { store, context, table }
    }

    pub fn export_value<F>(&mut self, val_ref: StaticValueRef, export_type: &mut F) -> Result<StaticValueNodeId, MetadataExportError>
    where
        F: FnMut(TypeId) -> Result<(TypeNodeId, Fingerprint128), MetadataExportError>,
    {
        if let Some(&existing) = self.table.state.borrow().ref_map.get(&val_ref) {
            return Ok(existing);
        }

        let val_data = self.store.get(val_ref).map_err(|e| MetadataExportError::StaticValue(e.to_string()))?;

        let node = match val_data {
            StaticValueData::Unit => StaticValueNode::Unit,
            StaticValueData::Bool(b) => StaticValueNode::Bool(*b),
            StaticValueData::Char(c) => StaticValueNode::Char(*c),
            StaticValueData::Int(i) => StaticValueNode::Int(i.clone()),
            StaticValueData::Float(f) => StaticValueNode::FloatBits(f.bits()),
            StaticValueData::Range(range) => StaticValueNode::Range(range.clone()),
            StaticValueData::String(id) => {
                let s = self
                    .store
                    .get_string(*id)
                    .ok_or_else(|| MetadataExportError::StaticValue("unknown static string".into()))?;
                StaticValueNode::String(s.into())
            }
            StaticValueData::Symbol(id) => {
                let s = self
                    .store
                    .get_symbol(*id)
                    .ok_or_else(|| MetadataExportError::StaticValue("unknown static symbol".into()))?;
                StaticValueNode::Symbol(s.into())
            }
            StaticValueData::SelectorPattern(pattern) => StaticValueNode::SelectorPattern(pattern.encode().into()),
            StaticValueData::Type(ty) => {
                let (node_id, fp) = export_type(*ty)?;
                self.table.state.borrow_mut().type_fingerprints.insert(node_id, fp);
                StaticValueNode::Type(node_id)
            }
            StaticValueData::TestCarrier(_) => {
                return Err(MetadataExportError::StaticValue(
                    "runtime-test carrier cannot enter metadata static value node".into(),
                ));
            }
            StaticValueData::Tuple(id) => {
                let src_positionals = self
                    .store
                    .tuple_positionals(*id)
                    .map_err(|e| MetadataExportError::StaticValue(e.to_string()))?
                    .to_vec();
                let src_labeled = self.store.tuple_labeled(*id).map_err(|e| MetadataExportError::StaticValue(e.to_string()))?;
                let mut positionals = Vec::with_capacity(src_positionals.len());
                for value in src_positionals {
                    positionals.push(self.export_value(value, export_type)?);
                }
                if src_labeled.is_empty() {
                    StaticValueNode::Tuple(positionals.into_boxed_slice())
                } else {
                    let mut labeled = Vec::with_capacity(src_labeled.len());
                    for (label, value) in src_labeled {
                        let spelling = self
                            .store
                            .get_symbol(label)
                            .ok_or_else(|| MetadataExportError::StaticValue("unknown Tuple label Symbol".into()))?;
                        labeled.push((spelling.into(), self.export_value(value, export_type)?));
                    }
                    StaticValueNode::LabeledTuple {
                        positionals: positionals.into_boxed_slice(),
                        labeled: labeled.into_boxed_slice(),
                    }
                }
            }
            StaticValueData::Sequence(id) => {
                let seq = self.store.get_sequence(*id).map_err(|e| MetadataExportError::StaticValue(e.to_string()))?;
                let family = match seq.family() {
                    StaticSequenceFamily::Array => StaticSequenceFamilyRef::Array,
                    StaticSequenceFamily::Vector => StaticSequenceFamilyRef::Vector,
                };
                let (result_type, fp) = export_type(seq.result_type())?;
                self.table.state.borrow_mut().type_fingerprints.insert(result_type, fp);
                let elements = seq.elements().to_vec();
                let mut child_ids = Vec::with_capacity(elements.len());
                for elem in elements {
                    child_ids.push(self.export_value(elem, export_type)?);
                }
                StaticValueNode::Sequence {
                    family,
                    result_type,
                    elements: child_ids.into_boxed_slice(),
                }
            }
            StaticValueData::Record(id) => {
                let fields = self
                    .store
                    .get_record(*id)
                    .map_err(|e| MetadataExportError::StaticValue(e.to_string()))?
                    .to_vec();
                let mut pairs = Vec::with_capacity(fields.len());
                for field in fields {
                    let key_ref = to_field_key_ref(&field.key);
                    let val_id = self.export_value(field.value, export_type)?;
                    pairs.push((key_ref, val_id));
                }
                StaticValueNode::Record(pairs.into_boxed_slice())
            }
            StaticValueData::Pack(id) => {
                let pos_slice = self
                    .store
                    .pack_positionals(*id)
                    .map_err(|e| MetadataExportError::StaticValue(e.to_string()))?
                    .to_vec();
                let lab_slice = self.store.pack_labeled(*id).map_err(|e| MetadataExportError::StaticValue(e.to_string()))?;
                let mut pos_ids = Vec::with_capacity(pos_slice.len());
                for pos in pos_slice {
                    pos_ids.push(self.export_value(pos, export_type)?);
                }
                let mut lab_pairs = Vec::with_capacity(lab_slice.len());
                for (sym, val) in lab_slice {
                    let name = self
                        .store
                        .get_symbol(sym)
                        .ok_or_else(|| MetadataExportError::StaticValue("unknown pack symbol".into()))?
                        .into();
                    let val_id = self.export_value(val, export_type)?;
                    lab_pairs.push((name, val_id));
                }
                StaticValueNode::Pack {
                    positionals: pos_ids.into_boxed_slice(),
                    labeled: lab_pairs.into_boxed_slice(),
                }
            }
            StaticValueData::BoundFamily(_) => {
                return Err(MetadataExportError::StaticValue(
                    "bound Family values require executable graph transport".into(),
                ));
            }
            StaticValueData::LayoutSlot(_) => {
                return Err(MetadataExportError::StaticValue("layout slot handles cannot be exported as metadata".into()));
            }
            StaticValueData::Data(id) => {
                let data_val = self.store.get_data(*id).map_err(|e| MetadataExportError::StaticValue(e.to_string()))?.clone();
                let owner = to_stable_declaration_with_context(&data_val.owner, &self.context);
                let (result_type, fp) = export_type(data_val.result_type)?;
                self.table.state.borrow_mut().type_fingerprints.insert(result_type, fp);
                let mut comp_pairs = Vec::with_capacity(data_val.components.len());
                for (comp_id, val) in data_val.components {
                    let comp_ref = to_stable_data_component_with_context(&comp_id, &self.context);
                    let val_id = self.export_value(val, export_type)?;
                    comp_pairs.push((comp_ref, val_id));
                }
                StaticValueNode::Data {
                    owner,
                    result_type,
                    components: comp_pairs.into_boxed_slice(),
                }
            }
            StaticValueData::Variant(id) => {
                let var_val = self
                    .store
                    .get_variant(*id)
                    .map_err(|e| MetadataExportError::StaticValue(e.to_string()))?
                    .clone();
                let variant = to_stable_variant_with_context(&var_val.variant, &self.context);
                let (result_type, fp) = export_type(var_val.result_type)?;
                self.table.state.borrow_mut().type_fingerprints.insert(result_type, fp);
                let mut field_pairs = Vec::with_capacity(var_val.fields.len());
                for (field_id, val) in var_val.fields {
                    let field_ref = to_stable_variant_field_with_context(&field_id, &self.context);
                    let val_id = self.export_value(val, export_type)?;
                    field_pairs.push((field_ref, val_id));
                }
                StaticValueNode::Variant {
                    variant,
                    result_type,
                    fields: field_pairs.into_boxed_slice(),
                }
            }
        };

        let mut state = self.table.state.borrow_mut();
        let existing = state.projected.get(&node).copied();
        let node_id = if let Some(existing) = existing {
            existing
        } else {
            let fp = compute_static_value_fingerprint(
                &node,
                |child_id| state.entries[child_id.0 as usize].structural_fingerprint,
                |type_id| *state.type_fingerprints.get(&type_id).unwrap_or(&Fingerprint128::ZERO),
            );
            let id = StaticValueNodeId(state.entries.len() as u32);
            state.entries.push(StaticValueNodeEntry {
                node: node.clone(),
                structural_fingerprint: fp,
            });
            state.projected.insert(node, id);
            id
        };

        state.ref_map.insert(val_ref, node_id);
        Ok(node_id)
    }

    /// Structural fingerprint of an exported node.
    pub fn fingerprint(&self, id: StaticValueNodeId) -> Fingerprint128 {
        self.table.fingerprint(id)
    }

    /// Takes the exported entries.
    pub fn finish(self) -> Vec<StaticValueNodeEntry> {
        self.table.take_entries()
    }
}
