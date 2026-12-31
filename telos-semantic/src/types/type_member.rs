//! Canonical type-member signatures, selectors, and compiler-intrinsic operations.

use crate::declarations::DeclarationTypeTable;
use crate::identity::DeclarationId;
use crate::scalar::StaticInt;
use crate::types::id::{KindId, TypeId};
use crate::types::store::TypeStore;
use crate::types::type_lambda::{ScopedProjectionSubject, ScopedTypeData, ScopedTypeMemberArgument};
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
    ProtocolOpen,
    ProtocolRequirements,
}

impl IntrinsicTypeOperation {
    pub const ALL: [Self; 33] = [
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
        Self::ProtocolOpen,
        Self::ProtocolRequirements,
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
            | Self::ProtocolOpen
            | Self::ProtocolRequirements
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
            Self::ProtocolOpen => "Protocol::Open",
            Self::ProtocolRequirements => "Protocol::Requirements",
            Self::ProtocolMapResults => "Protocol::MapResults",
            Self::ProtocolMapArguments => "Protocol::MapArguments",
        }
    }

    /// Returns the declared parameter and result kinds implemented by this evaluator.
    pub fn signature_kinds(self, store: &mut TypeStore) -> (Box<[KindId]>, KindId) {
        let type_to_type = store.arrow_kind_from_kinds(&[KindId::TYPE], KindId::TYPE);
        match self {
            Self::TuplePositionals => (Box::new([]), KindId::TYPE),
            Self::TupleLabeled => (Box::new([]), KindId::TYPE),
            Self::TupleEntries => (Box::new([]), KindId::TYPE),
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
            Self::ProtocolAllOptional | Self::ProtocolClosed | Self::ProtocolOpen | Self::ProtocolRequirements => (Box::new([]), KindId::TYPE),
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

/// Maps a canonical Universe structural declaration back to its
/// `IntrinsicTypeOwner`, returning `None` for noncanonical or ordinary declarations.
pub(crate) fn canonical_intrinsic_owner_for_declaration(declaration: &DeclarationId) -> Option<IntrinsicTypeOwner> {
    let ids = crate::core_surface::StructuralDomainUniverseIds::canonical();
    if declaration == &ids.tuple {
        Some(IntrinsicTypeOwner::Tuple)
    } else if declaration == &ids.record {
        Some(IntrinsicTypeOwner::Record)
    } else if declaration == &ids.type_pack {
        Some(IntrinsicTypeOwner::TypePack)
    } else if declaration == &ids.labeled_type_pack {
        Some(IntrinsicTypeOwner::LabeledTypePack)
    } else if declaration == &ids.complete_type_pack {
        Some(IntrinsicTypeOwner::CompleteTypePack)
    } else if declaration == &ids.record_fields {
        Some(IntrinsicTypeOwner::RecordRow)
    } else if declaration == &crate::core_surface::StructuralUniverseIds::new().unordered_shape {
        Some(IntrinsicTypeOwner::UnorderedShape)
    } else {
        None
    }
}

/// The compiler-derived `Behavioral` / `Protocol` operation named by `selector`.
pub(crate) fn derived_surface_operation(selector: &TypeMemberSelector) -> Option<IntrinsicTypeOperation> {
    [IntrinsicTypeOwner::Behavioral, IntrinsicTypeOwner::Protocol]
        .into_iter()
        .find_map(|owner| lookup_intrinsic_type_operation(owner, selector))
}

fn nominal_intrinsic_owner(declarations: Option<&DeclarationTypeTable>, declaration: &DeclarationId) -> Option<IntrinsicTypeOwner> {
    let canonical = canonical_intrinsic_owner_for_declaration(declaration)?;
    match declarations {
        Some(table) => match table.intrinsic_type_owner(declaration) {
            Some(registered) if registered == canonical => Some(canonical),
            Some(_) => None,
            None => None,
        },
        None => Some(canonical),
    }
}

/// Classifies a type expression into its structural or source-registered
/// compiler intrinsic operation family, independent of whether the type
/// currently has enough concrete structure to reduce.
pub(crate) fn intrinsic_owner_for_type(store: &TypeStore, declarations: Option<&DeclarationTypeTable>, subject: TypeId) -> Option<IntrinsicTypeOwner> {
    use crate::types::store::TypeData;

    if let Some(owner) = IntrinsicTypeOwner::from_static_domain(store.kind_of(subject)) {
        return Some(owner);
    }
    match store.get(subject) {
        TypeData::Tuple(_) | TypeData::TupleFromPacks { .. } | TypeData::Unit => Some(IntrinsicTypeOwner::Tuple),
        TypeData::Union(members)
            if members
                .iter()
                .all(|&member| matches!(store.get(member), TypeData::Tuple(_) | TypeData::TupleFromPacks { .. } | TypeData::Unit)) =>
        {
            Some(IntrinsicTypeOwner::Tuple)
        }
        TypeData::Record(_) => Some(IntrinsicTypeOwner::Record),
        TypeData::Nominal { declaration } => nominal_intrinsic_owner(declarations, declaration),
        TypeData::Applied { .. } => store
            .nominal_origin_declaration(subject)
            .and_then(|declaration| nominal_intrinsic_owner(declarations, declaration)),
        TypeData::SelfType(term) => nominal_intrinsic_owner(declarations, &term.owner),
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

/// Authenticated intrinsic projection authority resolved from `(subject, source_declaration, selector, arguments, result_kind)`.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ResolvedIntrinsicTypeOperation {
    pub owner: IntrinsicTypeOwner,
    pub operation: IntrinsicTypeOperation,
    pub source_declaration: Option<TypeMemberDeclarationId>,
    pub signature: TypeMemberSignature,
}

/// A checked member application failed its declared arity or argument-domain contract,
/// or failed intrinsic projection authority/kind authentication.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum TypeMemberApplicationError {
    NotIntrinsic,
    SelectorMismatch {
        projection_selector: TypeMemberSelector,
        source_selector: TypeMemberSelector,
    },
    DerivedOperationCannotHaveSourceDeclaration {
        operation: IntrinsicTypeOperation,
        source_declaration: TypeMemberDeclarationId,
    },
    UnauthorizedSourceDeclaration {
        owner: IntrinsicTypeOwner,
        expected: DeclarationId,
        actual: DeclarationId,
    },
    OwnerSubjectMismatch {
        source_owner: IntrinsicTypeOwner,
        subject_owner: Option<IntrinsicTypeOwner>,
    },
    UnknownIntrinsicOperation {
        owner: IntrinsicTypeOwner,
        selector: TypeMemberSelector,
    },
    ArityMismatch {
        expected: usize,
        actual: usize,
    },
    ArgumentDomainMismatch {
        index: usize,
        expected: TypeMemberDomain,
        actual: TypeMemberDomain,
    },
    ResultKindMismatch {
        operation: IntrinsicTypeOperation,
        expected: KindId,
        actual: KindId,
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
        crate::types::store::TypeData::Parameter(parameter) => TypeMemberDomain::ValueType(store.type_parameter(*parameter).value_classifier.unwrap_or(ty)),
        _ => TypeMemberDomain::ValueType(ty),
    }
}

fn is_exact_int_value_type(store: &TypeStore, ty: TypeId) -> bool {
    match store.get(ty) {
        crate::types::store::TypeData::Exact(value) => matches!(store.value_data(*value), Some(crate::static_value::StaticValueData::Int(_))),
        _ => false,
    }
}

pub(crate) fn is_int_value_classified_parameter(store: &TypeStore, ty: TypeId) -> bool {
    let crate::types::store::TypeData::Parameter(parameter) = store.get(ty) else {
        return false;
    };
    let Some(classifier) = store.type_parameter(*parameter).value_classifier else {
        return false;
    };
    let int_decl = crate::core_surface::universe_declaration(telos_native_meta::UniverseKey::Int);
    matches!(store.get(classifier), crate::types::store::TypeData::Nominal { declaration } if declaration == &int_decl)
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
    let const_int_kind = store.static_domain_kind(store.const_int_domain());
    for (index, (parameter, argument)) in signature.parameters.iter().zip(arguments).enumerate() {
        match &parameter.domain {
            TypeMemberDomain::Kind(expected) => {
                // An exact integer value is a value term, not a type term: it classifies
                // under the legacy static Int domain, never under a proper kind by
                // `kind_of` alone.
                let actual = match argument {
                    TypeMemberArgument::Type(ty) => {
                        if is_exact_int_value_type(store, *ty) || (*expected == const_int_kind && is_int_value_classified_parameter(store, *ty)) {
                            const_int_kind
                        } else {
                            store.kind_of(*ty)
                        }
                    }
                    TypeMemberArgument::Const(ConstTerm::Int(_)) => const_int_kind,
                    TypeMemberArgument::Const(ConstTerm::SelectorPattern(_)) => {
                        let classifier = store.nominal(crate::core_surface::universe_declaration(telos_native_meta::UniverseKey::SelectorPattern));
                        return Err(TypeMemberApplicationError::ArgumentDomainMismatch {
                            index,
                            expected: TypeMemberDomain::Kind(*expected),
                            actual: TypeMemberDomain::ValueType(classifier),
                        });
                    }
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
                    TypeMemberArgument::Const(ConstTerm::SelectorPattern(_)) => {
                        TypeMemberDomain::ValueType(store.nominal(crate::core_surface::universe_declaration(telos_native_meta::UniverseKey::SelectorPattern)))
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

fn authenticate_intrinsic_source_owner(
    owner: IntrinsicTypeOwner,
    declarations: Option<&DeclarationTypeTable>,
    actual: &DeclarationId,
) -> Result<(), TypeMemberApplicationError> {
    let Some(expected) = canonical_structural_owner_declaration(owner) else {
        unreachable!("universe-declared intrinsic owner must have a canonical declaration");
    };
    if actual != &expected {
        return Err(TypeMemberApplicationError::UnauthorizedSourceDeclaration {
            owner,
            expected,
            actual: actual.clone(),
        });
    }
    if let Some(table) = declarations
        && let Some(registered) = table.intrinsic_type_owner_declaration(owner)
        && (actual != &registered || table.intrinsic_type_owner(actual) != Some(owner))
    {
        return Err(TypeMemberApplicationError::UnauthorizedSourceDeclaration {
            owner,
            expected: registered,
            actual: actual.clone(),
        });
    }
    Ok(())
}

fn intrinsic_operation_signature(store: &mut TypeStore, operation: IntrinsicTypeOperation, selector: &TypeMemberSelector) -> (TypeMemberSignature, KindId) {
    let (param_kinds, expected_result_kind) = operation.signature_kinds(store);
    let pattern_type = (operation == IntrinsicTypeOperation::ProtocolPick)
        .then(|| store.nominal(crate::core_surface::universe_declaration(telos_native_meta::UniverseKey::SelectorPattern)));
    let parameters = param_kinds
        .iter()
        .enumerate()
        .map(|(index, &kind)| TypeMemberParameter {
            name: format!("arg{index}").into_boxed_str(),
            domain: pattern_type.map_or(TypeMemberDomain::Kind(kind), TypeMemberDomain::ValueType),
        })
        .collect::<Vec<_>>()
        .into_boxed_slice();
    let signature = TypeMemberSignature {
        selector: selector.clone(),
        parameters,
        result_domain: TypeMemberDomain::Kind(expected_result_kind),
        intrinsic: Some(operation),
        implementation: ImplementationKind::Intrinsic,
        associated_data: None,
    };
    (signature, expected_result_kind)
}

/// Single semantic authority resolver for compiler-intrinsic type-member projections.
///
/// Performs identity lookup, source-declaration owner authentication, selector
/// agreement, arity/domain argument checking, and result-kind checking without
/// reducing any projection values.
pub fn resolve_intrinsic_projection_operation(
    store: &mut TypeStore,
    declarations: Option<&DeclarationTypeTable>,
    subject: &ProjectionSubject,
    selector: &TypeMemberSelector,
    arguments: &[TypeMemberArgument],
    source_declaration: Option<&TypeMemberDeclarationId>,
    result_kind: KindId,
) -> Result<ResolvedIntrinsicTypeOperation, TypeMemberApplicationError> {
    if let Some(source) = source_declaration
        && &source.selector != selector
    {
        return Err(TypeMemberApplicationError::SelectorMismatch {
            projection_selector: selector.clone(),
            source_selector: source.selector.clone(),
        });
    }

    let (subject_owner, subject_is_type_kind) = match subject {
        ProjectionSubject::Type(ty) => (intrinsic_owner_for_type(store, declarations, *ty), store.kind_of(*ty) == KindId::TYPE),
        ProjectionSubject::RecordRow(_) => (Some(IntrinsicTypeOwner::RecordRow), false),
    };

    let source_claimed_owner = source_declaration.and_then(|source| {
        canonical_intrinsic_owner_for_declaration(&source.owner).or_else(|| declarations.and_then(|table| table.intrinsic_type_owner(&source.owner)))
    });

    let operation = if let Some(source) = source_declaration {
        if let Some(subj_owner) = subject_owner {
            if let Some(operation) = lookup_intrinsic_type_operation(subj_owner, selector) {
                authenticate_intrinsic_source_owner(subj_owner, declarations, &source.owner)?;
                operation
            } else if let Some(src_owner) = source_claimed_owner {
                if src_owner != subj_owner {
                    return Err(TypeMemberApplicationError::OwnerSubjectMismatch {
                        source_owner: src_owner,
                        subject_owner: Some(subj_owner),
                    });
                }
                return Err(TypeMemberApplicationError::UnknownIntrinsicOperation {
                    owner: src_owner,
                    selector: selector.clone(),
                });
            } else if let Some(derived_op) = derived_surface_operation(selector) {
                return Err(TypeMemberApplicationError::DerivedOperationCannotHaveSourceDeclaration {
                    operation: derived_op,
                    source_declaration: source.clone(),
                });
            } else {
                return Err(TypeMemberApplicationError::NotIntrinsic);
            }
        } else if let Some(src_owner) = source_claimed_owner {
            return Err(TypeMemberApplicationError::OwnerSubjectMismatch {
                source_owner: src_owner,
                subject_owner: None,
            });
        } else {
            return Err(TypeMemberApplicationError::NotIntrinsic);
        }
    } else if let Some(subj_owner) = subject_owner {
        if let Some(operation) = lookup_intrinsic_type_operation(subj_owner, selector) {
            operation
        } else if let Some(operation) = derived_surface_operation(selector) {
            if !subject_is_type_kind {
                return Err(TypeMemberApplicationError::OwnerSubjectMismatch {
                    source_owner: operation.owner(),
                    subject_owner: Some(subj_owner),
                });
            }
            operation
        } else {
            return Err(TypeMemberApplicationError::NotIntrinsic);
        }
    } else if let Some(operation) = derived_surface_operation(selector) {
        if !subject_is_type_kind {
            return Err(TypeMemberApplicationError::OwnerSubjectMismatch {
                source_owner: operation.owner(),
                subject_owner: None,
            });
        }
        operation
    } else {
        return Err(TypeMemberApplicationError::NotIntrinsic);
    };

    let (signature, expected_result_kind) = intrinsic_operation_signature(store, operation, selector);
    validate_type_member_arguments(store, &signature, arguments)?;
    if result_kind != expected_result_kind {
        return Err(TypeMemberApplicationError::ResultKindMismatch {
            operation,
            expected: expected_result_kind,
            actual: result_kind,
        });
    }

    Ok(ResolvedIntrinsicTypeOperation {
        owner: operation.owner(),
        operation,
        source_declaration: source_declaration.cloned(),
        signature,
    })
}

#[allow(dead_code)]
fn scoped_type_known_kind(store: &mut TypeStore, scoped: crate::types::id::ScopedTypeId) -> Option<KindId> {
    match store.arena().get_scoped(scoped) {
        ScopedTypeData::Free(ty) => Some(store.kind_of(*ty)),
        ScopedTypeData::Tuple(_)
        | ScopedTypeData::OpenTuple(_)
        | ScopedTypeData::Record(_)
        | ScopedTypeData::OpenRecord(_)
        | ScopedTypeData::Callable(_)
        | ScopedTypeData::Union(_)
        | ScopedTypeData::Pack(_)
        | ScopedTypeData::TupleFromPacks { .. }
        | ScopedTypeData::PackFromPacks { .. }
        | ScopedTypeData::CallableFromPacks { .. }
        | ScopedTypeData::Surface(_)
        | ScopedTypeData::RecursiveSurface(_)
        | ScopedTypeData::ExactCase { .. } => Some(KindId::TYPE),
        ScopedTypeData::RecordRow(_) => Some(KindId::RECORD_ROW),
        ScopedTypeData::SurfaceRow(_) => Some(KindId::SELECTOR_ROW),
        ScopedTypeData::TypePack(_) | ScopedTypeData::OpenTypePack { .. } | ScopedTypeData::TypePackConcat(_) => Some(KindId::TYPE_PACK),
        ScopedTypeData::LabeledTypePack(_) | ScopedTypeData::OpenLabeledTypePack { .. } | ScopedTypeData::LabeledTypePackConcat(_) => {
            Some(KindId::LABELED_TYPE_PACK)
        }
        ScopedTypeData::CompleteTypePack { .. } => Some(KindId::COMPLETE_TYPE_PACK),
        ScopedTypeData::PackProjection { lane, .. } => Some(match lane {
            crate::types::type_lambda::ScopedPackProjectionLane::Positionals => KindId::TYPE_PACK,
            crate::types::type_lambda::ScopedPackProjectionLane::Labeled => KindId::LABELED_TYPE_PACK,
            crate::types::type_lambda::ScopedPackProjectionLane::Complete => KindId::COMPLETE_TYPE_PACK,
        }),
        ScopedTypeData::TypeMemberProjection(proj) => Some(proj.result_kind),
        ScopedTypeData::StaticApplication { result_kind, .. } => Some(*result_kind),
        ScopedTypeData::Lambda(lambda_id) => {
            let lambda = store.arena().get_lambda(*lambda_id).clone();
            Some(if lambda.parameter_kinds.is_empty() {
                lambda.result_kind
            } else {
                store.arrow_kind_from_kinds(&lambda.parameter_kinds, lambda.result_kind)
            })
        }
        ScopedTypeData::Bound { .. } | ScopedTypeData::Applied { .. } | ScopedTypeData::SurfaceSelf(_) => None,
    }
}

#[allow(dead_code)]
fn scoped_subject_intrinsic_owner_and_kind(
    store: &mut TypeStore,
    declarations: Option<&DeclarationTypeTable>,
    subject: &ScopedProjectionSubject,
) -> (Option<IntrinsicTypeOwner>, Option<KindId>) {
    match subject {
        ScopedProjectionSubject::RecordRow(_) => (Some(IntrinsicTypeOwner::RecordRow), Some(KindId::RECORD_ROW)),
        ScopedProjectionSubject::Type(scoped_ty) => match store.arena().get_scoped(*scoped_ty) {
            ScopedTypeData::Free(ty) => (intrinsic_owner_for_type(store, declarations, *ty), Some(store.kind_of(*ty))),
            ScopedTypeData::Applied { origin, .. } => {
                let mut current = *origin;
                let mut origin_decl = None;
                loop {
                    match store.arena().get_scoped(current) {
                        ScopedTypeData::Free(ty) => {
                            origin_decl = store.nominal_origin_declaration(*ty);
                            break;
                        }
                        ScopedTypeData::Applied { origin: inner, .. } => current = *inner,
                        _ => break,
                    }
                }
                let owner = origin_decl.and_then(|decl| nominal_intrinsic_owner(declarations, decl));
                let kind = owner.map(|_| KindId::TYPE);
                (owner, kind)
            }
            ScopedTypeData::Union(members) => {
                // Scoped unions may carry bound payloads. Their owner is
                // nevertheless known when every alternative is structurally
                // a Tuple. Do not accept an arbitrary proper bound as Tuple.
                let members = members.clone();
                let all_tuples = !members.is_empty()
                    && members.iter().all(|&member| {
                        let (owner, kind) = scoped_subject_intrinsic_owner_and_kind(store, declarations, &ScopedProjectionSubject::Type(member));
                        owner == Some(IntrinsicTypeOwner::Tuple) && kind == Some(KindId::TYPE)
                    });
                (all_tuples.then_some(IntrinsicTypeOwner::Tuple), Some(KindId::TYPE))
            }
            _ => {
                let kind = scoped_type_known_kind(store, *scoped_ty);
                let owner = match store.arena().get_scoped(*scoped_ty) {
                    ScopedTypeData::Tuple(_) | ScopedTypeData::OpenTuple(_) | ScopedTypeData::TupleFromPacks { .. } => Some(IntrinsicTypeOwner::Tuple),
                    ScopedTypeData::Record(_) | ScopedTypeData::OpenRecord(_) => Some(IntrinsicTypeOwner::Record),
                    _ => kind.and_then(IntrinsicTypeOwner::from_static_domain),
                };
                (owner, kind)
            }
        },
    }
}

/// Shared authority validator for scoped `TypeMemberProjection` nodes where the
/// subject or arguments may still contain lambda-bound variables (`Bound`).
///
/// Validates all substitution-independent invariants (selector agreement, source owner,
/// operation identity, argument arity, statically knowable argument kinds/domains, and
/// `result_kind`) while leaving genuinely substitution-dependent facts deferred.
#[allow(dead_code)]
pub(crate) fn resolve_scoped_intrinsic_projection_operation(
    store: &mut TypeStore,
    declarations: Option<&DeclarationTypeTable>,
    subject: &ScopedProjectionSubject,
    selector: &TypeMemberSelector,
    arguments: &[ScopedTypeMemberArgument],
    source_declaration: Option<&TypeMemberDeclarationId>,
    result_kind: KindId,
) -> Result<ResolvedIntrinsicTypeOperation, TypeMemberApplicationError> {
    if let Some(source) = source_declaration
        && &source.selector != selector
    {
        return Err(TypeMemberApplicationError::SelectorMismatch {
            projection_selector: selector.clone(),
            source_selector: source.selector.clone(),
        });
    }

    let (subject_owner, subject_kind) = scoped_subject_intrinsic_owner_and_kind(store, declarations, subject);
    let source_claimed_owner = source_declaration.and_then(|source| {
        canonical_intrinsic_owner_for_declaration(&source.owner).or_else(|| declarations.and_then(|table| table.intrinsic_type_owner(&source.owner)))
    });

    let operation = if let Some(source) = source_declaration {
        if let Some(subj_owner) = subject_owner {
            if let Some(operation) = lookup_intrinsic_type_operation(subj_owner, selector) {
                authenticate_intrinsic_source_owner(subj_owner, declarations, &source.owner)?;
                operation
            } else if let Some(src_owner) = source_claimed_owner {
                if src_owner != subj_owner {
                    return Err(TypeMemberApplicationError::OwnerSubjectMismatch {
                        source_owner: src_owner,
                        subject_owner: Some(subj_owner),
                    });
                }
                return Err(TypeMemberApplicationError::UnknownIntrinsicOperation {
                    owner: src_owner,
                    selector: selector.clone(),
                });
            } else if let Some(derived_op) = derived_surface_operation(selector) {
                return Err(TypeMemberApplicationError::DerivedOperationCannotHaveSourceDeclaration {
                    operation: derived_op,
                    source_declaration: source.clone(),
                });
            } else {
                return Err(TypeMemberApplicationError::NotIntrinsic);
            }
        } else if let Some(src_owner) = source_claimed_owner {
            if subject_kind.is_some() {
                return Err(TypeMemberApplicationError::OwnerSubjectMismatch {
                    source_owner: src_owner,
                    subject_owner: None,
                });
            }
            // Subject is substitution-dependent (`Bound`), so validate the claimed
            // canonical source operation, arity, statically known args, and result_kind.
            let Some(operation) = lookup_intrinsic_type_operation(src_owner, selector) else {
                return Err(TypeMemberApplicationError::UnknownIntrinsicOperation {
                    owner: src_owner,
                    selector: selector.clone(),
                });
            };
            authenticate_intrinsic_source_owner(src_owner, declarations, &source.owner)?;
            operation
        } else {
            return Err(TypeMemberApplicationError::NotIntrinsic);
        }
    } else if let Some(subj_owner) = subject_owner {
        if let Some(operation) = lookup_intrinsic_type_operation(subj_owner, selector) {
            operation
        } else if let Some(operation) = derived_surface_operation(selector) {
            if subject_kind != Some(KindId::TYPE) {
                return Err(TypeMemberApplicationError::OwnerSubjectMismatch {
                    source_owner: operation.owner(),
                    subject_owner: Some(subj_owner),
                });
            }
            operation
        } else {
            return Err(TypeMemberApplicationError::NotIntrinsic);
        }
    } else if (subject_kind.is_none() || subject_kind == Some(KindId::TYPE))
        && let Some(operation) = derived_surface_operation(selector)
    {
        operation
    } else if subject_kind.is_some()
        && let Some(derived_op) = derived_surface_operation(selector)
    {
        return Err(TypeMemberApplicationError::OwnerSubjectMismatch {
            source_owner: derived_op.owner(),
            subject_owner: None,
        });
    } else {
        return Err(TypeMemberApplicationError::NotIntrinsic);
    };

    let (signature, expected_result_kind) = intrinsic_operation_signature(store, operation, selector);
    if arguments.len() != signature.parameters.len() {
        return Err(TypeMemberApplicationError::ArityMismatch {
            expected: signature.parameters.len(),
            actual: arguments.len(),
        });
    }

    for (index, (parameter, argument)) in signature.parameters.iter().zip(arguments).enumerate() {
        let single_sig = TypeMemberSignature {
            selector: selector.clone(),
            parameters: Box::new([parameter.clone()]),
            result_domain: signature.result_domain,
            intrinsic: signature.intrinsic,
            implementation: signature.implementation,
            associated_data: None,
        };
        let check_result = match argument {
            ScopedTypeMemberArgument::Type(scoped_ty) => match *store.arena().get_scoped(*scoped_ty) {
                ScopedTypeData::Free(free_ty) => validate_type_member_arguments(store, &single_sig, &[TypeMemberArgument::Type(free_ty)]),
                _ => match scoped_type_known_kind(store, *scoped_ty) {
                    Some(actual_kind) => match &parameter.domain {
                        TypeMemberDomain::Kind(expected_kind) if actual_kind == *expected_kind => Ok(()),
                        TypeMemberDomain::Kind(expected_kind) => Err(TypeMemberApplicationError::ArgumentDomainMismatch {
                            index: 0,
                            expected: TypeMemberDomain::Kind(*expected_kind),
                            actual: TypeMemberDomain::Kind(actual_kind),
                        }),
                        TypeMemberDomain::ValueType(expected_ty) => Err(TypeMemberApplicationError::ArgumentDomainMismatch {
                            index: 0,
                            expected: TypeMemberDomain::ValueType(*expected_ty),
                            actual: TypeMemberDomain::Kind(actual_kind),
                        }),
                    },
                    None => Ok(()),
                },
            },
            ScopedTypeMemberArgument::Const(constant) => validate_type_member_arguments(store, &single_sig, &[TypeMemberArgument::Const(constant.clone())]),
            ScopedTypeMemberArgument::RecordRow(_) => match &parameter.domain {
                TypeMemberDomain::Kind(KindId::RECORD_ROW) => Ok(()),
                TypeMemberDomain::Kind(expected_kind) => Err(TypeMemberApplicationError::ArgumentDomainMismatch {
                    index: 0,
                    expected: TypeMemberDomain::Kind(*expected_kind),
                    actual: TypeMemberDomain::Kind(KindId::RECORD_ROW),
                }),
                TypeMemberDomain::ValueType(expected_ty) => Err(TypeMemberApplicationError::ArgumentDomainMismatch {
                    index: 0,
                    expected: TypeMemberDomain::ValueType(*expected_ty),
                    actual: TypeMemberDomain::Kind(KindId::RECORD_ROW),
                }),
            },
        };
        if let Err(err) = check_result {
            return Err(match err {
                TypeMemberApplicationError::ArgumentDomainMismatch { expected, actual, .. } => {
                    TypeMemberApplicationError::ArgumentDomainMismatch { index, expected, actual }
                }
                other => other,
            });
        }
    }

    if result_kind != expected_result_kind {
        return Err(TypeMemberApplicationError::ResultKindMismatch {
            operation,
            expected: expected_result_kind,
            actual: result_kind,
        });
    }

    Ok(ResolvedIntrinsicTypeOperation {
        owner: operation.owner(),
        operation,
        source_declaration: source_declaration.cloned(),
        signature,
    })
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
            TypeMemberSelector::Named(name) if name.as_ref() == "Open" => Some(IntrinsicTypeOperation::ProtocolOpen),
            TypeMemberSelector::Named(name) if name.as_ref() == "Requirements" => Some(IntrinsicTypeOperation::ProtocolRequirements),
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
    /// Canonical selector-pattern value, including exact selector patterns.
    SelectorPattern(telos_common::selector::SelectorPattern),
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
