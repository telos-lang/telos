//! Compile-time materialization descriptors for static constants (LANG007.C4).
//!
//! Bridges canonical semantic static values into closed, self-contained descriptors
//! consumed by backend codegen / lowering without retaining VM or heap pointers.

use crate::static_value::{StaticFloat, StaticInt, StaticSequenceFamily, StaticValueData, StaticValueRef, StaticValueStore};
use std::sync::Arc;

/// Materialization capability classification.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)]
pub enum MaterializationCapability {
    /// Primitive value materializable in P2 directly to bytecode constants.
    P2Primitive,
    /// Structural or advanced value whose runtime materialization is deferred to its owning plan.
    DeferredStructural,
    /// Immutable sequence recursively materializable by the collections runtime path.
    Sequence,
    /// Payload-free enum variant materializable as an immediate runtime singleton.
    NullaryVariant,
    /// Enum variant with a payload, materialized as one immutable instance (or the
    /// immediate `Some` encoding for `Option`) over its materialized fields (TDR-0098 §2).
    Variant,
    /// Non-materializable runtime value (e.g. Type / StaticTerm without runtime term form).
    Unsupported,
}

/// Category of structural value not yet projected into a runtime descriptor.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)]
pub enum DeferredStructuralKind {
    Tuple,
    Sequence,
    Record,
    Data,
    Variant,
    Pack,
    Type,
}

/// Runtime representation chosen from the canonical checked sequence family.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)]
pub enum SequenceMaterializationKind {
    Vector,
    FrozenArray,
}

/// Standalone materialization descriptor for one evaluated static constant value.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum MaterializationDescriptor {
    Unit,
    Bool(bool),
    Char(char),
    Int(StaticInt),
    Float(StaticFloat),
    Range(telos_type_meta::range_value::StaticRange),
    String(Arc<str>),
    Symbol(Arc<str>),
    Sequence {
        kind: SequenceMaterializationKind,
        elements: Arc<[MaterializationDescriptor]>,
    },
    Tuple(Arc<[MaterializationDescriptor]>),
    LabeledTuple {
        positionals: Arc<[MaterializationDescriptor]>,
        labeled: Arc<[(Arc<str>, MaterializationDescriptor)]>,
    },
    Record(Arc<[(crate::field_key::FieldKey, MaterializationDescriptor)]>),
    Pack {
        positionals: Arc<[MaterializationDescriptor]>,
        labeled: Arc<[(Arc<str>, MaterializationDescriptor)]>,
    },
    /// Payload-free variant, resolved to its runtime singleton by semantic identity.
    NullaryVariant(crate::identity::VariantId),
    /// Variant with a payload: the exact variant and its fields in declaration order.
    Variant {
        /// Exact semantic variant identity, resolved through the runtime ADT registry.
        variant: crate::identity::VariantId,
        /// Field descriptors ordered by declared field index.
        payload: Arc<[MaterializationDescriptor]>,
    },
    DeferredStructural(DeferredStructuralKind),
    Unsupported(String),
}

impl MaterializationDescriptor {
    pub fn capability(&self) -> MaterializationCapability {
        match self {
            Self::Unit | Self::Bool(_) | Self::Char(_) | Self::Int(_) | Self::Float(_) | Self::String(_) | Self::Symbol(_) => {
                MaterializationCapability::P2Primitive
            }
            Self::Sequence { .. } | Self::Tuple(_) | Self::LabeledTuple { .. } | Self::Record(_) | Self::Pack { .. } | Self::Range(_) => {
                MaterializationCapability::Sequence
            }
            Self::NullaryVariant(_) => MaterializationCapability::NullaryVariant,
            Self::Variant { .. } => MaterializationCapability::Variant,
            Self::DeferredStructural(_) => MaterializationCapability::DeferredStructural,
            Self::Unsupported(_) => MaterializationCapability::Unsupported,
        }
    }

    pub fn is_primitive(&self) -> bool {
        matches!(self.capability(), MaterializationCapability::P2Primitive)
    }

    /// Converts a static value in the store into a self-contained materialization descriptor.
    pub fn from_static_value(store: &StaticValueStore, val_ref: StaticValueRef) -> Option<Self> {
        let data = store.get(val_ref).ok()?;
        let descriptor = match data {
            StaticValueData::Unit => Self::Unit,
            StaticValueData::Bool(b) => Self::Bool(*b),
            StaticValueData::Char(c) => Self::Char(*c),
            StaticValueData::Int(i) => Self::Int(i.clone()),
            StaticValueData::Float(f) => Self::Float(*f),
            StaticValueData::Range(range) => Self::Range((**range).clone()),
            StaticValueData::String(str_id) => {
                let s = store.get_string(*str_id)?;
                Self::String(Arc::from(s))
            }
            StaticValueData::Symbol(sym_id) => {
                let s = store.get_symbol(*sym_id)?;
                Self::Symbol(Arc::from(s))
            }
            StaticValueData::Tuple(id) => {
                let positionals = store
                    .tuple_positionals(*id)
                    .ok()?
                    .into_iter()
                    .map(|elem| Self::from_static_value(store, elem))
                    .collect::<Option<Vec<_>>>()?;
                let labeled = store
                    .tuple_labeled(*id)
                    .ok()?
                    .into_iter()
                    .map(|(label, elem)| Some((Arc::from(store.get_symbol(label)?), Self::from_static_value(store, elem)?)))
                    .collect::<Option<Vec<_>>>()?;
                if labeled.is_empty() {
                    Self::Tuple(positionals.into())
                } else {
                    Self::LabeledTuple {
                        positionals: positionals.into(),
                        labeled: labeled.into(),
                    }
                }
            }
            StaticValueData::Sequence(sequence_id) => {
                let sequence = store.get_sequence(*sequence_id).ok()?;
                let kind = match sequence.family() {
                    StaticSequenceFamily::Vector => SequenceMaterializationKind::Vector,
                    StaticSequenceFamily::Array => SequenceMaterializationKind::FrozenArray,
                };
                let mut elements = Vec::with_capacity(sequence.elements().len());
                for child in sequence.elements() {
                    let descriptor = Self::from_static_value(store, *child)?;
                    if matches!(
                        descriptor.capability(),
                        MaterializationCapability::DeferredStructural | MaterializationCapability::Unsupported
                    ) {
                        return Some(Self::DeferredStructural(DeferredStructuralKind::Sequence));
                    }
                    elements.push(descriptor);
                }
                Self::Sequence {
                    kind,
                    elements: Arc::from(elements),
                }
            }
            StaticValueData::Record(id) => {
                let fields = store.get_record(*id).ok()?;
                let mut descs = Vec::with_capacity(fields.len());
                for f in fields {
                    let val = Self::from_static_value(store, f.value)?;
                    descs.push((f.key.clone(), val));
                }
                Self::Record(Arc::from(descs))
            }
            StaticValueData::Data(_) => Self::DeferredStructural(DeferredStructuralKind::Data),
            StaticValueData::Variant(id) => {
                let variant = store.get_variant(*id).ok()?;
                if variant.fields.is_empty() {
                    Self::NullaryVariant(variant.variant.clone())
                } else {
                    let mut fields = variant.fields.iter().collect::<Vec<_>>();
                    fields.sort_by_key(|(field, _)| field.index);
                    let mut payload = Vec::with_capacity(fields.len());
                    for (_, value) in fields {
                        let descriptor = Self::from_static_value(store, *value)?;
                        if matches!(
                            descriptor.capability(),
                            MaterializationCapability::DeferredStructural | MaterializationCapability::Unsupported
                        ) {
                            return Some(Self::DeferredStructural(DeferredStructuralKind::Variant));
                        }
                        payload.push(descriptor);
                    }
                    Self::Variant {
                        variant: variant.variant.clone(),
                        payload: Arc::from(payload),
                    }
                }
            }
            StaticValueData::Pack(id) => {
                let pos_slice = store.pack_positionals(*id).ok()?;
                let lab_slice = store.pack_labeled(*id).ok()?;
                let mut pos = Vec::with_capacity(pos_slice.len());
                for p in pos_slice {
                    pos.push(Self::from_static_value(store, *p)?);
                }
                let mut lab = Vec::with_capacity(lab_slice.len());
                for (sym, v) in lab_slice {
                    let s = store.get_symbol(sym)?;
                    let val = Self::from_static_value(store, v)?;
                    lab.push((Arc::from(s), val));
                }
                Self::Pack {
                    positionals: Arc::from(pos),
                    labeled: Arc::from(lab),
                }
            }
            StaticValueData::Type(ty) => Self::Unsupported(format!("type value {ty:?} cannot be materialized at runtime in P2")),
            StaticValueData::TestCarrier(_) => Self::DeferredStructural(DeferredStructuralKind::Type),
            StaticValueData::BoundFamily(_) => Self::Unsupported("bound Family requires identity-aware graph materialization".into()),
            StaticValueData::LayoutSlot(_) => Self::Unsupported("layout slot handle requires descriptor lowering".into()),
            StaticValueData::SelectorPattern(_) => Self::Unsupported("selector pattern static value cannot be materialized as a P2 constant".into()),
        };
        Some(descriptor)
    }
}
