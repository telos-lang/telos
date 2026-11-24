//! Canonical type-member signatures, selectors, and compiler-intrinsic operations.

use crate::identity::DeclarationId;
use crate::scalar::StaticInt;
use crate::types::id::{KindId, TypeId};
use crate::types::store::TypeStore;
use telos_ast::ast::TypeMemberSelectorSyntax;
use telos_common::modifier::ImplementationKind;

/// Canonical selector for a type-level member or projection.
#[derive(Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub enum TypeMemberSelector {
    Named(Box<str>),
    Subscript,
}

impl TypeMemberSelector {
    pub fn named(name: impl Into<Box<str>>) -> Self {
        Self::Named(name.into())
    }

    pub fn subscript() -> Self {
        Self::Subscript
    }

    pub fn from_syntax(syntax: &TypeMemberSelectorSyntax) -> Self {
        match syntax {
            TypeMemberSelectorSyntax::Named { name, .. } => {
                if name == "At" {
                    Self::Subscript
                } else {
                    Self::Named(name.clone().into_boxed_str())
                }
            }
            TypeMemberSelectorSyntax::Subscript { .. } => Self::Subscript,
        }
    }

    pub fn name(&self) -> &str {
        match self {
            Self::Named(name) => name,
            Self::Subscript => "[]",
        }
    }
}

/// The domain requirement for a type-member parameter or return result.
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub enum TypeMemberDomain {
    Kind(KindId),
    ValueType(TypeId),
}

impl From<KindId> for TypeMemberDomain {
    #[inline]
    fn from(kind: KindId) -> Self {
        Self::Kind(kind)
    }
}

impl From<crate::static_domain::StaticValueDomain> for TypeMemberDomain {
    #[inline]
    fn from(domain: crate::static_domain::StaticValueDomain) -> Self {
        match domain {
            crate::static_domain::StaticValueDomain::Kind(k) => Self::Kind(k),
            crate::static_domain::StaticValueDomain::ValueType(t) => Self::ValueType(t),
        }
    }
}

impl From<TypeMemberDomain> for crate::static_domain::StaticValueDomain {
    #[inline]
    fn from(domain: TypeMemberDomain) -> Self {
        domain.to_static_value_domain()
    }
}

impl TypeMemberDomain {
    #[inline]
    pub fn is_kind(&self) -> bool {
        matches!(self, Self::Kind(_))
    }

    #[inline]
    pub fn is_value_type(&self) -> bool {
        matches!(self, Self::ValueType(_))
    }

    #[inline]
    pub fn as_kind(&self) -> Option<KindId> {
        match self {
            Self::Kind(k) => Some(*k),
            Self::ValueType(_) => None,
        }
    }

    #[inline]
    pub fn as_value_type(&self) -> Option<TypeId> {
        match self {
            Self::ValueType(t) => Some(*t),
            Self::Kind(_) => None,
        }
    }

    #[inline]
    pub fn to_static_value_domain(&self) -> crate::static_domain::StaticValueDomain {
        match self {
            Self::Kind(kind) => crate::static_domain::StaticValueDomain::Kind(*kind),
            Self::ValueType(ty) => crate::static_domain::StaticValueDomain::ValueType(*ty),
        }
    }
}

/// Stable declaration identity for a source type member.
///
/// Unlike `TypeMemberId`, this identity is independent of interner allocation order and
/// remains stable across semantic snapshots. `At` is canonicalized to `Subscript` in the
/// selector before constructing this identity.
#[derive(Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct TypeMemberDeclarationId {
    pub owner: DeclarationId,
    pub selector: TypeMemberSelector,
}

impl TypeMemberDeclarationId {
    pub fn new(owner: DeclarationId, selector: TypeMemberSelector) -> Self {
        Self { owner, selector }
    }

    pub(crate) fn clone_with_allocation_budget(
        &self,
        allocations: &mut telos_type_meta::allocation::AllocationBudget,
    ) -> Result<Self, telos_type_meta::allocation::AllocationError> {
        Ok(Self {
            owner: self.owner.clone_with_allocation_budget(allocations)?,
            selector: match &self.selector {
                TypeMemberSelector::Named(name) => TypeMemberSelector::Named(allocations.boxed_str(name)?),
                TypeMemberSelector::Subscript => TypeMemberSelector::Subscript,
            },
        })
    }
}

/// A formal parameter of a type member.
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub struct TypeMemberParameter {
    pub name: Box<str>,
    pub domain: TypeMemberDomain,
}

/// Known compiler-intrinsic type operations.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub enum IntrinsicTypeOperation {
    TuplePositionals,
    TupleLabeled,
    TupleEntries,
    TupleElement,
    TupleAt,
    TupleMap,
    RecordFields,
    RecordValue,
    RecordMap,
    TypePackMap,
    LabeledTypePackMap,
    RecordRowMap,
    CompleteTypePackPositionals,
    CompleteTypePackLabeled,
    CompleteTypePackMap,
    UnorderedShapeLookup,
    UnorderedShapeView,
    UnorderedShapeTail,
    BehavioralSurface,
    BehavioralAssociated,
    ProtocolLookup,
    ProtocolResolve,
    ProtocolPick,
    ProtocolOmit,
    ProtocolMerge,
    ProtocolOverride,
    ProtocolOptional,
    ProtocolAllOptional,
    ProtocolClosed,
    ProtocolMapResults,
    ProtocolMapArguments,
}

impl IntrinsicTypeOperation {
    pub const ALL: [Self; 31] = [
        Self::TuplePositionals,
        Self::TupleLabeled,
        Self::TupleEntries,
        Self::TupleElement,
        Self::TupleAt,
        Self::TupleMap,
        Self::RecordFields,
        Self::RecordValue,
        Self::RecordMap,
        Self::TypePackMap,
        Self::LabeledTypePackMap,
        Self::RecordRowMap,
        Self::CompleteTypePackPositionals,
        Self::CompleteTypePackLabeled,
        Self::CompleteTypePackMap,
        Self::UnorderedShapeLookup,
        Self::UnorderedShapeView,
        Self::UnorderedShapeTail,
        Self::BehavioralSurface,
        Self::BehavioralAssociated,
        Self::ProtocolLookup,
        Self::ProtocolResolve,
        Self::ProtocolPick,
        Self::ProtocolOmit,
        Self::ProtocolMerge,
        Self::ProtocolOverride,
        Self::ProtocolOptional,
        Self::ProtocolAllOptional,
        Self::ProtocolClosed,
        Self::ProtocolMapResults,
        Self::ProtocolMapArguments,
    ];

    pub const fn owner(self) -> IntrinsicTypeOwner {
        match self {
            Self::TuplePositionals | Self::TupleLabeled | Self::TupleEntries | Self::TupleElement | Self::TupleAt | Self::TupleMap => IntrinsicTypeOwner::Tuple,
            Self::RecordFields | Self::RecordValue | Self::RecordMap => IntrinsicTypeOwner::Record,
            Self::TypePackMap => IntrinsicTypeOwner::TypePack,
            Self::LabeledTypePackMap => IntrinsicTypeOwner::LabeledTypePack,
            Self::RecordRowMap => IntrinsicTypeOwner::RecordRow,
            Self::CompleteTypePackPositionals | Self::CompleteTypePackLabeled | Self::CompleteTypePackMap => IntrinsicTypeOwner::CompleteTypePack,
            Self::UnorderedShapeLookup | Self::UnorderedShapeView | Self::UnorderedShapeTail => IntrinsicTypeOwner::UnorderedShape,
            Self::BehavioralSurface | Self::BehavioralAssociated => IntrinsicTypeOwner::Behavioral,
            Self::ProtocolLookup
            | Self::ProtocolResolve
            | Self::ProtocolPick
            | Self::ProtocolOmit
            | Self::ProtocolMerge
            | Self::ProtocolOverride
            | Self::ProtocolOptional
            | Self::ProtocolAllOptional
            | Self::ProtocolClosed
            | Self::ProtocolMapResults
            | Self::ProtocolMapArguments => IntrinsicTypeOwner::Protocol,
        }
    }

    /// Whether this operation is declared in canonical Universe source rather
    /// than being a compiler-derived `Behavioral` / `Protocol` surface operator.
    pub const fn is_universe_declared(self) -> bool {
        self.owner().is_universe_declared()
    }

    pub fn name(&self) -> &'static str {
        match self {
            Self::TuplePositionals => "Tuple::Positionals",
            Self::TupleLabeled => "Tuple::Labeled",
            Self::TupleEntries => "Tuple::Entries",
            Self::TupleElement => "Tuple::Element",
            Self::TupleAt => "Tuple::At",
            Self::TupleMap => "Tuple::Map",
            Self::RecordFields => "Record::Fields",
            Self::RecordValue => "Record::Value",
            Self::RecordMap => "Record::Map",
            Self::TypePackMap => "TypePack::Map",
            Self::LabeledTypePackMap => "LabeledTypePack::Map",
            Self::RecordRowMap => "RecordFields::Map",
            Self::CompleteTypePackPositionals => "CompleteTypePack::Positionals",
            Self::CompleteTypePackLabeled => "CompleteTypePack::Labeled",
            Self::CompleteTypePackMap => "CompleteTypePack::Map",
            Self::UnorderedShapeLookup => "UnorderedShape::Lookup",
            Self::UnorderedShapeView => "UnorderedShape::View",
            Self::UnorderedShapeTail => "UnorderedShape::Tail",
            Self::BehavioralSurface => "Behavioral::Surface",
            Self::BehavioralAssociated => "Behavioral::Associated",
            Self::ProtocolLookup => "Protocol::Lookup",
            Self::ProtocolResolve => "Protocol::Resolve",
            Self::ProtocolPick => "Protocol::Pick",
            Self::ProtocolOmit => "Protocol::Omit",
            Self::ProtocolMerge => "Protocol::Merge",
            Self::ProtocolOverride => "Protocol::Override",
            Self::ProtocolOptional => "Protocol::Optional",
            Self::ProtocolAllOptional => "Protocol::AllOptional",
            Self::ProtocolClosed => "Protocol::Closed",
            Self::ProtocolMapResults => "Protocol::MapResults",
            Self::ProtocolMapArguments => "Protocol::MapArguments",
        }
    }

    /// Returns the declared parameter and result kinds implemented by this evaluator.
    pub fn signature_kinds(self, store: &mut TypeStore) -> (Box<[KindId]>, KindId) {
        let type_to_type = store.arrow_kind_from_kinds(&[KindId::TYPE], KindId::TYPE);
        match self {
            Self::TuplePositionals => (Box::new([]), KindId::TYPE_PACK),
            Self::TupleLabeled => (Box::new([]), KindId::LABELED_TYPE_PACK),
            Self::TupleEntries => (Box::new([]), KindId::COMPLETE_TYPE_PACK),
            Self::TupleElement => (Box::new([]), KindId::TYPE),
            Self::TupleAt => {
                let const_int = store.static_domain_kind(store.const_int_domain());
                (Box::new([const_int]), KindId::TYPE)
            }
            Self::TupleMap => (Box::new([type_to_type]), KindId::TYPE),
            Self::RecordFields => (Box::new([]), KindId::RECORD_ROW),
            Self::RecordValue => (Box::new([]), KindId::TYPE),
            Self::RecordMap => (Box::new([type_to_type]), KindId::TYPE),
            Self::TypePackMap => (Box::new([type_to_type]), KindId::TYPE_PACK),
            Self::LabeledTypePackMap => (Box::new([type_to_type]), KindId::LABELED_TYPE_PACK),
            Self::RecordRowMap => (Box::new([type_to_type]), KindId::RECORD_ROW),
            Self::CompleteTypePackPositionals => (Box::new([]), KindId::TYPE_PACK),
            Self::CompleteTypePackLabeled => (Box::new([]), KindId::LABELED_TYPE_PACK),
            Self::CompleteTypePackMap => (Box::new([type_to_type]), KindId::COMPLETE_TYPE_PACK),
            Self::UnorderedShapeLookup => (Box::new([]), KindId::TYPE),
            Self::UnorderedShapeView => (Box::new([]), KindId::TYPE),
            Self::UnorderedShapeTail => (Box::new([]), KindId::TYPE),
            Self::BehavioralSurface | Self::BehavioralAssociated => (Box::new([]), KindId::TYPE),
            Self::ProtocolLookup
            | Self::ProtocolResolve
            | Self::ProtocolPick
            | Self::ProtocolOmit
            | Self::ProtocolMerge
            | Self::ProtocolOverride
            | Self::ProtocolOptional => (Box::new([KindId::TYPE]), KindId::TYPE),
            Self::ProtocolAllOptional | Self::ProtocolClosed => (Box::new([]), KindId::TYPE),
            Self::ProtocolMapResults | Self::ProtocolMapArguments => (Box::new([type_to_type]), KindId::TYPE),
        }
    }
}

/// Canonical compiler authority that owns a structural type-member family.
/// Source declaration names are deliberately absent from dispatch decisions.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub enum IntrinsicTypeOwner {
    Tuple,
    Record,
    TypePack,
    LabeledTypePack,
    CompleteTypePack,
    RecordRow,
    UnorderedShape,
    Behavioral,
    Protocol,
}

impl IntrinsicTypeOwner {
    /// Whether this owner corresponds to a canonical Universe type declaration
    /// rather than a compiler-derived surface/protocol operator family.
    pub const fn is_universe_declared(self) -> bool {
        !matches!(self, Self::Behavioral | Self::Protocol)
    }

    /// Maps a compiler-owned static-domain kind to its intrinsic type-member family.
    pub const fn from_static_domain(kind: KindId) -> Option<Self> {
        match kind {
            KindId::TYPE_PACK => Some(Self::TypePack),
            KindId::LABELED_TYPE_PACK => Some(Self::LabeledTypePack),
            KindId::COMPLETE_TYPE_PACK => Some(Self::CompleteTypePack),
            KindId::RECORD_ROW => Some(Self::RecordRow),
            _ => None,
        }
    }
}

/// Canonical Universe source declaration expected for a Universe-declared
/// `IntrinsicTypeOwner`. Returns `None` for compiler-derived owners.
pub(crate) fn canonical_structural_owner_declaration(owner: IntrinsicTypeOwner) -> Option<DeclarationId> {
    let ids = crate::core_surface::StructuralDomainUniverseIds::canonical();
    match owner {
        IntrinsicTypeOwner::Tuple => Some(ids.tuple.clone()),
        IntrinsicTypeOwner::Record => Some(ids.record.clone()),
        IntrinsicTypeOwner::TypePack => Some(ids.type_pack.clone()),
        IntrinsicTypeOwner::LabeledTypePack => Some(ids.labeled_type_pack.clone()),
        IntrinsicTypeOwner::CompleteTypePack => Some(ids.complete_type_pack.clone()),
        IntrinsicTypeOwner::RecordRow => Some(ids.record_fields.clone()),
        IntrinsicTypeOwner::UnorderedShape => Some(crate::core_surface::StructuralUniverseIds::new().unordered_shape),
        IntrinsicTypeOwner::Behavioral | IntrinsicTypeOwner::Protocol => None,
    }
}

/// Classifies a type expression into its structural or source-registered
/// compiler intrinsic operation family, independent of whether the type
/// currently has enough concrete structure to reduce.
pub(crate) fn intrinsic_owner_for_type(
    store: &TypeStore,
    declarations: Option<&crate::declarations::DeclarationTypeTable>,
    subject: TypeId,
) -> Option<IntrinsicTypeOwner> {
    use crate::types::store::TypeData;

    if let Some(owner) = IntrinsicTypeOwner::from_static_domain(store.kind_of(subject)) {
        return Some(owner);
    }
    let fallback_nominal_owner = |declaration: &DeclarationId| {
        let ids = crate::core_surface::StructuralDomainUniverseIds::canonical();
        if declaration == &ids.tuple {
            Some(IntrinsicTypeOwner::Tuple)
        } else if declaration == &ids.record {
            Some(IntrinsicTypeOwner::Record)
        } else {
            None
        }
    };
    match store.get(subject) {
        TypeData::Tuple(_) | TypeData::TupleFromPacks { .. } | TypeData::Unit => Some(IntrinsicTypeOwner::Tuple),
        TypeData::Record(_) => Some(IntrinsicTypeOwner::Record),
        TypeData::Nominal { declaration } => match declarations {
            Some(table) => table.intrinsic_type_owner(declaration),
            None => fallback_nominal_owner(declaration),
        },
        TypeData::Applied { .. } => store.nominal_origin_declaration(subject).and_then(|declaration| match declarations {
            Some(table) => table.intrinsic_type_owner(declaration),
            None => fallback_nominal_owner(declaration),
        }),
        _ => None,
    }
}

/// Canonical signature for a domain-native or compiler-intrinsic type member.
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub struct TypeMemberSignature {
    pub selector: TypeMemberSelector,
    pub parameters: Box<[TypeMemberParameter]>,
    pub result_domain: TypeMemberDomain,
    pub intrinsic: Option<IntrinsicTypeOperation>,
    pub implementation: ImplementationKind,
    /// When set, this type member denotes an associated data declaration whose
    /// nominal type is specialised by the owner's type arguments. The projection
    /// resolves directly to `Applied(nominal(associated_data), owner_args)` and
    /// never persists as a symbolic projection term.
    pub associated_data: Option<DeclarationId>,
}

/// A checked member application failed its declared arity or argument-domain contract.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum TypeMemberApplicationError {
    ArityMismatch {
        expected: usize,
        actual: usize,
    },
    ArgumentDomainMismatch {
        index: usize,
        expected: TypeMemberDomain,
        actual: TypeMemberDomain,
    },
}

/// The value-classifier domain a type term occupies when applied to a value parameter.
///
/// An exact value fits through its value classifier, and legacy `ConstInt` carriers
/// classify as `Int` values; a non-type term reports its kind instead.
fn value_term_domain(store: &mut TypeStore, ty: TypeId) -> TypeMemberDomain {
    if store.kind_of(ty) != KindId::TYPE {
        return TypeMemberDomain::Kind(store.kind_of(ty));
    }
    match store.get(ty) {
        crate::types::store::TypeData::Exact(value) => TypeMemberDomain::ValueType(store.value_classifier(*value).unwrap_or(ty)),
        crate::types::store::TypeData::ConstInt(_) => {
            let int = crate::core_surface::universe_declaration(telos_native_meta::UniverseKey::Int);
            TypeMemberDomain::ValueType(store.nominal(int))
        }
        _ => TypeMemberDomain::ValueType(ty),
    }
}

/// Validates arguments against an already-selected declaration signature.
///
/// This helper performs no name lookup. Callers must first select a member through its
/// owning semantic surface, then retrieve this signature by declaration identity.
pub fn validate_type_member_arguments(
    store: &mut TypeStore,
    signature: &TypeMemberSignature,
    arguments: &[TypeMemberArgument],
) -> Result<(), TypeMemberApplicationError> {
    if arguments.len() != signature.parameters.len() {
        return Err(TypeMemberApplicationError::ArityMismatch {
            expected: signature.parameters.len(),
            actual: arguments.len(),
        });
    }
    for (index, (parameter, argument)) in signature.parameters.iter().zip(arguments).enumerate() {
        match &parameter.domain {
            TypeMemberDomain::Kind(expected) => {
                // An exact integer value is a value term, not a type term: it classifies
                // under the legacy static Int domain, never under a proper kind by
                // `kind_of` alone.
                let actual = match argument {
                    TypeMemberArgument::Type(ty) => match store.get(*ty) {
                        crate::types::store::TypeData::Exact(_) => store.static_domain_kind(store.const_int_domain()),
                        _ => store.kind_of(*ty),
                    },
                    TypeMemberArgument::Const(ConstTerm::Int(_)) => store.static_domain_kind(store.const_int_domain()),
                    TypeMemberArgument::RecordRow(_) => KindId::RECORD_ROW,
                };
                if actual != *expected {
                    return Err(TypeMemberApplicationError::ArgumentDomainMismatch {
                        index,
                        expected: TypeMemberDomain::Kind(*expected),
                        actual: TypeMemberDomain::Kind(actual),
                    });
                }
            }
            TypeMemberDomain::ValueType(expected_ty) => {
                let actual = match argument {
                    TypeMemberArgument::Type(ty) => value_term_domain(store, *ty),
                    TypeMemberArgument::Const(ConstTerm::Int(value)) => {
                        let integer = store.exact_int(value.clone());
                        value_term_domain(store, integer)
                    }
                    TypeMemberArgument::RecordRow(_) => TypeMemberDomain::Kind(KindId::RECORD_ROW),
                };
                if actual != TypeMemberDomain::ValueType(*expected_ty) {
                    return Err(TypeMemberApplicationError::ArgumentDomainMismatch {
                        index,
                        expected: TypeMemberDomain::ValueType(*expected_ty),
                        actual,
                    });
                }
            }
        }
    }
    Ok(())
}

/// Unique identifier for an interned type member.
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct TypeMemberId(pub u32);

/// Lookup an intrinsic type operation for a target domain and selector.
pub fn lookup_intrinsic_type_operation(owner: IntrinsicTypeOwner, selector: &TypeMemberSelector) -> Option<IntrinsicTypeOperation> {
    match owner {
        IntrinsicTypeOwner::Tuple => match selector {
            TypeMemberSelector::Named(name) if name.as_ref() == "Positionals" => Some(IntrinsicTypeOperation::TuplePositionals),
            TypeMemberSelector::Named(name) if name.as_ref() == "Labeled" => Some(IntrinsicTypeOperation::TupleLabeled),
            TypeMemberSelector::Named(name) if name.as_ref() == "Entries" => Some(IntrinsicTypeOperation::TupleEntries),
            TypeMemberSelector::Named(name) if name.as_ref() == "Element" => Some(IntrinsicTypeOperation::TupleElement),
            TypeMemberSelector::Named(name) if name.as_ref() == "Map" => Some(IntrinsicTypeOperation::TupleMap),
            TypeMemberSelector::Named(name) if name.as_ref() == "At" => Some(IntrinsicTypeOperation::TupleAt),
            TypeMemberSelector::Subscript => Some(IntrinsicTypeOperation::TupleAt),
            _ => None,
        },
        IntrinsicTypeOwner::Record => match selector {
            TypeMemberSelector::Named(name) if name.as_ref() == "Fields" => Some(IntrinsicTypeOperation::RecordFields),
            TypeMemberSelector::Named(name) if name.as_ref() == "Value" => Some(IntrinsicTypeOperation::RecordValue),
            TypeMemberSelector::Named(name) if name.as_ref() == "Map" => Some(IntrinsicTypeOperation::RecordMap),
            _ => None,
        },
        IntrinsicTypeOwner::TypePack => match selector {
            TypeMemberSelector::Named(name) if name.as_ref() == "Map" => Some(IntrinsicTypeOperation::TypePackMap),
            _ => None,
        },
        IntrinsicTypeOwner::LabeledTypePack => match selector {
            TypeMemberSelector::Named(name) if name.as_ref() == "Map" => Some(IntrinsicTypeOperation::LabeledTypePackMap),
            _ => None,
        },
        IntrinsicTypeOwner::RecordRow => match selector {
            TypeMemberSelector::Named(name) if name.as_ref() == "Map" => Some(IntrinsicTypeOperation::RecordRowMap),
            _ => None,
        },
        IntrinsicTypeOwner::CompleteTypePack => match selector {
            TypeMemberSelector::Named(name) if name.as_ref() == "Positionals" => Some(IntrinsicTypeOperation::CompleteTypePackPositionals),
            TypeMemberSelector::Named(name) if name.as_ref() == "Labeled" => Some(IntrinsicTypeOperation::CompleteTypePackLabeled),
            TypeMemberSelector::Named(name) if name.as_ref() == "Map" => Some(IntrinsicTypeOperation::CompleteTypePackMap),
            _ => None,
        },
        IntrinsicTypeOwner::UnorderedShape => match selector {
            TypeMemberSelector::Named(name) if name.as_ref() == "Lookup" => Some(IntrinsicTypeOperation::UnorderedShapeLookup),
            TypeMemberSelector::Named(name) if name.as_ref() == "View" => Some(IntrinsicTypeOperation::UnorderedShapeView),
            TypeMemberSelector::Named(name) if name.as_ref() == "Tail" => Some(IntrinsicTypeOperation::UnorderedShapeTail),
            _ => None,
        },
        IntrinsicTypeOwner::Behavioral => match selector {
            TypeMemberSelector::Named(name) if name.as_ref() == "Surface" => Some(IntrinsicTypeOperation::BehavioralSurface),
            TypeMemberSelector::Named(name) if name.as_ref() == "Associated" => Some(IntrinsicTypeOperation::BehavioralAssociated),
            _ => None,
        },
        IntrinsicTypeOwner::Protocol => match selector {
            TypeMemberSelector::Named(name) if name.as_ref() == "Lookup" => Some(IntrinsicTypeOperation::ProtocolLookup),
            TypeMemberSelector::Named(name) if name.as_ref() == "Resolve" => Some(IntrinsicTypeOperation::ProtocolResolve),
            TypeMemberSelector::Named(name) if name.as_ref() == "Pick" => Some(IntrinsicTypeOperation::ProtocolPick),
            TypeMemberSelector::Named(name) if name.as_ref() == "Omit" => Some(IntrinsicTypeOperation::ProtocolOmit),
            TypeMemberSelector::Named(name) if name.as_ref() == "Merge" => Some(IntrinsicTypeOperation::ProtocolMerge),
            TypeMemberSelector::Named(name) if name.as_ref() == "Override" => Some(IntrinsicTypeOperation::ProtocolOverride),
            TypeMemberSelector::Named(name) if name.as_ref() == "Optional" => Some(IntrinsicTypeOperation::ProtocolOptional),
            TypeMemberSelector::Named(name) if name.as_ref() == "AllOptional" => Some(IntrinsicTypeOperation::ProtocolAllOptional),
            TypeMemberSelector::Named(name) if name.as_ref() == "Closed" || name.as_ref() == "Exact" => Some(IntrinsicTypeOperation::ProtocolClosed),
            TypeMemberSelector::Named(name) if name.as_ref() == "MapResults" => Some(IntrinsicTypeOperation::ProtocolMapResults),
            TypeMemberSelector::Named(name) if name.as_ref() == "MapArguments" => Some(IntrinsicTypeOperation::ProtocolMapArguments),
            _ => None,
        },
    }
}

/// A constant value passed as a type-member argument.
#[derive(Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub enum ConstTerm {
    Int(StaticInt),
}

/// The subject of a generalized type-level projection.
#[derive(Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub enum ProjectionSubject {
    Type(TypeId),
    RecordRow(crate::types::id::RecordRowId),
}

/// An argument passed to a type member application/projection.
#[derive(Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub enum TypeMemberArgument {
    Type(TypeId),
    Const(ConstTerm),
    RecordRow(crate::types::id::RecordRowId),
}

/// Canonical semantic type-level member projection.
#[derive(Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct TypeLevelProjection {
    pub subject: ProjectionSubject,
    pub selector: TypeMemberSelector,
    pub arguments: Box<[TypeMemberArgument]>,
    /// Present when this projection selected a checked source declaration via
    /// the owner's AssociatedSurface, including a source declaration backed by
    /// a compiler intrinsic evaluator. Source-authored public intrinsic
    /// projections must retain this identity; `None` is reserved for internal
    /// synthetic semantic projections. Legacy wire omission is handled by the
    /// optional metadata field, not by importing source-less values here.
    pub source_declaration: Option<TypeMemberDeclarationId>,
    /// Spelling site module when this projection is a `Behavioral::{Surface, Associated}`
    /// view (`VIEW-SITES`); `None` for non-behavioral or synthetic projections.
    pub viewer: Option<crate::identity::ModuleId>,
}
