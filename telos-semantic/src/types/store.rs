//! Canonical type storage, interning and representation formation.
//!
//! Each type key includes its structural data and kind. Live persistent arenas
//! extend an optional immutable artifact prefix without renumbering inherited
//! coordinates. Formation establishes representation-specific preconditions;
//! raw interning does not prove semantic equivalence or subtype relations.
//!
//! Current binder selections are separate from historical binder meanings.
//! Paired static values and the lambda arena have their own local coordinates.
//!
//! Architecture: `docs/spec/arch/semantic/foundations/type-store-interning.md`.

use super::application::TypeApplicationError;
use super::family::{FamilyMemberType, FamilyMemberTypeKind, FamilyType, FamilyTypeError, FamilyTypeId};
use super::id::{
    AlgebraicStaticConstructorId, KindId, ProperTypeId, RecordRowId, StaticDomainId, SurfaceRowId, TypeId, TypeLambdaId, TypeParameterId, TypeStoreId,
    VariantTypeId,
};
use super::kind::{BinderMode, KindApplicationError, KindData, PackLane, ParameterClassifier};
use super::outcome::{DiscoveryControl, DiscoveryStop};
use super::overlay::PersistentHashMapOverlay;
use super::parameter::{SelfTypeTerm, TypeParameterData, TypeParameterOwner};
pub use super::row::{
    AnonymousRecordRemainder, DuplicateSurfaceSelectorError, RecordRowData, RecordRowField, RecordRowTail, StructuralMemberPresence, SurfaceRestEntry,
    SurfaceRouteArm, SurfaceRowData, SurfaceRowEntry, SurfaceRowTail,
};
use super::type_lambda::FrozenTypeLambdaPrefix;
use super::type_lambda::{BetaReductionError, BetaResult, TypeLambdaArena};
use super::type_member::{ProjectionSubject, TypeLevelProjection, TypeMemberDeclarationId, TypeMemberSelector};
use super::variance::Variance;
use crate::identity::{AssociatedStaticDomainDeclarationId, DeclarationId, VariantId};
use crate::scalar::StaticInt;
use crate::static_domain::StaticValueDomain;
use crate::static_value::{StaticSequenceFamily, StaticValueData, StaticValueId, StaticValueRef, StaticValueStore, StaticValueStoreError};
use crate::traits::{AssociatedTypeRequirementId, TraitRef};
use im::Vector;
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};
use telos_common::selector::{SelectorKind, SelectorSlot};
use telos_modules::ModuleId;
use telos_type_meta::allocation::BudgetedSortedMap;

fn canonical_complete_pack_source_member(selector: &TypeMemberSelector) -> TypeMemberDeclarationId {
    TypeMemberDeclarationId::new(
        crate::core_surface::StructuralDomainUniverseIds::canonical().complete_type_pack.clone(),
        selector.clone(),
    )
}

/// Source-less lane projections are emitted only by the internal TypeStore helpers.
/// Source-authored projections must retain the exact published intrinsic declaration identity.
pub(crate) fn is_complete_pack_lane_projection(projection: &TypeLevelProjection, selector: &TypeMemberSelector) -> bool {
    if &projection.selector != selector || !projection.arguments.is_empty() || projection.viewer.is_some() {
        return false;
    }

    match &projection.source_declaration {
        None => true,
        Some(source_declaration) => source_declaration == &canonical_complete_pack_source_member(selector),
    }
}

static NEXT_TYPE_STORE_ID: AtomicU64 = AtomicU64::new(1);

#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub enum AnonymousTupleRemainder {
    None,
    Unconstrained,
    Typed(TypeId),
}

#[derive(Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct TupleTypeElement {
    pub label: Option<Box<str>>,
    pub ty: TypeId,
}

impl TupleTypeElement {
    pub fn unlabeled(ty: TypeId) -> Self {
        Self { label: None, ty }
    }

    pub fn labeled(label: Box<str>, ty: TypeId) -> Self {
        Self { label: Some(label), ty }
    }
}

#[derive(Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct TupleType {
    pub elements: Box<[TupleTypeElement]>,
    pub positional_remainder: AnonymousTupleRemainder,
    pub labeled_remainder: AnonymousTupleRemainder,
}

impl TupleType {
    pub fn closed(elements: Box<[TupleTypeElement]>) -> Self {
        Self {
            elements,
            positional_remainder: AnonymousTupleRemainder::None,
            labeled_remainder: AnonymousTupleRemainder::None,
        }
    }

    pub fn is_closed(&self) -> bool {
        self.positional_remainder == AnonymousTupleRemainder::None && self.labeled_remainder == AnonymousTupleRemainder::None
    }
}

/// Borrowed interpretation of a canonical proper Tuple (including Unit).
/// This is structural shape data, not executable projection authority.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct TupleShapeRef<'a> {
    pub positional_fixed: &'a [TupleTypeElement],
    pub labeled_fixed: &'a [TupleTypeElement],
    pub positional_tail: AnonymousTupleRemainder,
    pub labeled_tail: AnonymousTupleRemainder,
}

impl<'a> TupleShapeRef<'a> {
    fn empty() -> Self {
        Self {
            positional_fixed: &[],
            labeled_fixed: &[],
            positional_tail: AnonymousTupleRemainder::None,
            labeled_tail: AnonymousTupleRemainder::None,
        }
    }

    pub fn is_closed(self) -> bool {
        self.positional_tail == AnonymousTupleRemainder::None && self.labeled_tail == AnonymousTupleRemainder::None
    }

    pub fn fixed(self, lane: TupleLane, index: u32) -> Option<&'a TupleTypeElement> {
        match lane {
            TupleLane::Positional => self.positional_fixed.get(index as usize),
            TupleLane::Labeled => self.labeled_fixed.get(index as usize),
        }
    }
}

pub type PackTypeElement = TupleTypeElement;

#[derive(Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct PackType {
    pub elements: Box<[PackTypeElement]>,
    pub positional_remainder: AnonymousTupleRemainder,
    pub labeled_remainder: AnonymousTupleRemainder,
}

impl PackType {
    pub fn closed(elements: Box<[PackTypeElement]>) -> Self {
        Self {
            elements,
            positional_remainder: AnonymousTupleRemainder::None,
            labeled_remainder: AnonymousTupleRemainder::None,
        }
    }

    pub fn is_closed(&self) -> bool {
        self.positional_remainder == AnonymousTupleRemainder::None && self.labeled_remainder == AnonymousTupleRemainder::None
    }
}

pub type RecordTypeField = RecordRowField;

use telos_ast::ast::RestMode;

#[derive(Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct CallableParameterType {
    pub label: Option<Box<str>>,
    pub ty: TypeId,
    pub rest: RestMode,
    /// None on a fixed slot, or on a legacy rest slot whose role is unproved.
    pub rest_value: Option<telos_type_meta::declaration::RestValueKindRef>,
}

impl CallableParameterType {
    pub fn new(ty: TypeId) -> Self {
        Self {
            label: None,
            ty,
            rest: RestMode::None,
            rest_value: None,
        }
    }

    pub fn with_label(mut self, label: impl Into<Box<str>>) -> Self {
        self.label = Some(label.into());
        self
    }

    pub fn with_rest(mut self, rest: RestMode) -> Self {
        if self.rest != rest {
            self.rest_value = (rest != RestMode::None).then_some(telos_type_meta::declaration::RestValueKindRef::Element);
        }
        self.rest = rest;
        self
    }

    pub fn with_rest_value(mut self, rest: RestMode, value: telos_type_meta::declaration::RestValueKindRef) -> Self {
        assert_ne!(rest, RestMode::None);
        self.rest = rest;
        self.rest_value = Some(value);
        self
    }

    pub fn is_rest(&self) -> bool {
        self.rest != RestMode::None
    }
}

#[derive(Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct CallableType {
    pub parameters: Box<[CallableParameterType]>,
    pub return_type: TypeId,
}

/// Canonical contextual associated-type projection.
///
/// The subject, relevant trait application, and trait-owned requirement
/// identity together determine the projection. Source spelling and ranges are
/// intentionally not part of this semantic type node.
#[derive(Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct AssociatedTypeProjection {
    pub subject: TypeId,
    pub trait_ref: TraitRef,
    pub requirement: AssociatedTypeRequirementId,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum TupleLane {
    Positional,
    Labeled,
}

/// Failure before publishing a proper canonical Tuple form.
#[derive(Clone, Debug, Eq, PartialEq, thiserror::Error)]
pub enum TupleFormationError {
    #[error("tuple element {index} references unknown type {ty:?}")]
    UnknownElementType { index: usize, ty: TypeId },
    #[error("tuple element {index} ({ty:?}) has kind {kind:?}, expected proper type")]
    InvalidElementKind { index: usize, ty: TypeId, kind: KindId },
    #[error("positional tuple element {index} follows a labeled element")]
    PositionalAfterLabel { index: usize },
    #[error("duplicate tuple label: {0}")]
    DuplicateLabel(Box<str>),
    #[error("{lane:?} tuple remainder references unknown type {ty:?}")]
    UnknownTailType { lane: TupleLane, ty: TypeId },
    #[error("{lane:?} tuple remainder {ty:?} has kind {kind:?}, expected proper type")]
    InvalidTailKind { lane: TupleLane, ty: TypeId, kind: KindId },
    #[error("tuple fixed arity exceeds the encoded coordinate domain")]
    EncodedArityOverflow,
}

#[derive(Clone, Debug, Eq, PartialEq, thiserror::Error)]
pub enum PackFormationError {
    #[error("pack element {ty:?} has invalid kind {kind:?}, expected proper type")]
    ElementNotProperType { ty: TypeId, kind: KindId },
    #[error("duplicate label in labeled type pack: {0}")]
    DuplicateLabel(String),
    #[error("invalid tuple pack component {ty:?} with kind {kind:?}")]
    InvalidTuplePackComponent { ty: TypeId, kind: KindId },
    #[error("invalid callable pack component {ty:?} with kind {kind:?}")]
    InvalidCallablePackComponent { ty: TypeId, kind: KindId },
    #[error("invalid complete pack component {ty:?} with kind {kind:?}")]
    InvalidCompletePackComponent { ty: TypeId, kind: KindId },
    #[error("invalid pack concat component {ty:?} with kind {kind:?}, expected {expected:?}")]
    InvalidPackConcatComponent { ty: TypeId, kind: KindId, expected: KindId },
    #[error("cannot project {lane} lane from {ty:?} with kind {kind:?}")]
    InvalidPackProjection { ty: TypeId, kind: KindId, lane: &'static str },
    #[error("cannot project closed {lane} lane from open {ty:?}")]
    OpenLaneProjection { ty: TypeId, lane: &'static str },
}

/// A checked pack operation can fail semantically or stop operationally.
#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) enum ControlledPackError {
    Formation(PackFormationError),
    Stopped(DiscoveryStop),
}

impl From<PackFormationError> for ControlledPackError {
    fn from(error: PackFormationError) -> Self {
        Self::Formation(error)
    }
}

impl From<DiscoveryStop> for ControlledPackError {
    fn from(stop: DiscoveryStop) -> Self {
        Self::Stopped(stop)
    }
}

impl ControlledPackError {
    /// Compatibility and speculative matching may recover from a formation
    /// error, but never from an incomplete traversal.
    pub(crate) fn separate<T>(result: Result<T, Self>) -> Result<Result<T, PackFormationError>, DiscoveryStop> {
        match result {
            Ok(value) => Ok(Ok(value)),
            Err(Self::Formation(error)) => Ok(Err(error)),
            Err(Self::Stopped(stop)) => Err(stop),
        }
    }
}

#[derive(Clone, Debug, Eq, PartialEq, thiserror::Error)]
pub enum StaticDataFormationError {
    #[error("unknown static constructor {constructor:?}")]
    UnknownConstructor { constructor: AlgebraicStaticConstructorId },
    #[error("static constructor domain mismatch: expected {expected:?}, got {actual:?}")]
    DomainMismatch { expected: StaticDomainId, actual: StaticDomainId },
    #[error("static constructor arity mismatch: expected {expected}, got {actual}")]
    ArityMismatch { expected: usize, actual: usize },
    #[error("static constructor argument {index} has kind {actual:?}, expected {expected:?}")]
    ArgumentKindMismatch { index: usize, expected: KindId, actual: KindId },
}

#[derive(Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct LabeledTypePackElement {
    pub label: Box<str>,
    pub element: TypeId,
}

/// Structural representation of a type-level form.
///
/// The interning key additionally includes its assigned kind. Embedded IDs
/// refer to the owning store's arenas; the payload is not a portable type.
#[derive(Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub enum TypeData {
    /// Canonical bottom type (inhabited by no values).
    Never,
    /// Canonical unit type (inhabited by single unit value).
    Unit,
    /// Canonical top type (inhabited by all proper values).
    Any,
    /// `TypeForm<k>` for a concrete or body-scope kind `k`. The proper type `Type` is
    /// `TypeForm(KindId::TYPE)`. Never formed as an `Applied` node (AD-1).
    TypeForm(KindId),
    /// `BoundType<level>`: an earlier arrow parameter classified by `Type`. Phase 3.
    BoundType(u32),
    /// Proper static value type of a runtime class object (internal semantic representation).
    ClassObject { declaration: DeclarationId },
    /// Canonical nominal class declaration type or constructor form.
    Nominal { declaration: DeclarationId },
    /// Denotation of an associated static domain, distinct from its owner type.
    StaticDomainForm { domain: StaticDomainId },
    /// Heterogeneous generic/static application (e.g. `List<Int>` or
    /// `Tensor<Float, Shape::Vector(3)>`).
    ///
    /// Record rows remain outside the `TypeId` domain, so they travel through
    /// the same application envelope as static terms without becoming types.
    Applied { origin: TypeId, arguments: Box<[StaticArgument]> },
    /// Open application of a Type-returning static definition. This is a
    /// distinct form from nominal constructor application: its identity is the
    /// static definition plus its checked kinded arguments, and it is reduced
    /// by the static evaluator once specialization makes those arguments exact.
    StaticApplication {
        definition: DeclarationId,
        arguments: Box<[StaticArgument]>,
        result_kind: KindId,
    },
    /// Exact static enum case type (e.g. `ExactCase<Option::Some(_), Option<Int>>`).
    ExactCase { variant: VariantTypeId, enum_type: TypeId },
    /// Flat, deduplicated, sorted union of two or more distinct proper types.
    Union(Box<[TypeId]>),
    /// Flat, deduplicated, sorted intersection of two or more distinct proper
    /// types. Formation performs only representation-safe normalization
    /// (flattening, identities and exact duplicate removal); hierarchy-aware
    /// subtype absorption belongs to the bounded intersection kernel.
    Intersection(Box<[TypeId]>),
    /// Tuple type.
    Tuple(TupleType),
    /// Record / structural property map backed by a canonical record row.
    Record(RecordRowId),
    /// Structural behavioral surface type (`protocol { ... }`), kind `Type`.
    Surface(SurfaceRowId),
    /// First-class structural selector row of kind `KindId::SELECTOR_ROW`.
    SurfaceRow(SurfaceRowId),
    /// Mu-recursive structural behavioral surface type (`mu(self) Surface(row)`), kind `Type`.
    RecursiveSurface(SurfaceRowId),
    /// Recursive self-reference binder inside `RecursiveSurface` (`binder` = De Bruijn / scope depth, 0 = innermost).
    SurfaceSelf(u32),
    /// Flat, ordered pack of types (kind TypePack).
    TypePack(Box<[TypeId]>),
    /// Private open positional type-pack lane. This is kinded inference
    /// machinery, not a proper public Pack identity.
    OpenTypePack { fixed: Box<[TypeId]>, remainder: AnonymousTupleRemainder },
    /// Flat, ordered pack of labeled types (kind LabeledTypePack).
    LabeledTypePack(Box<[LabeledTypePackElement]>),
    /// Private open labeled type-pack lane. Labels on the fixed prefix remain
    /// ordered and exact; the remainder describes only later entries.
    OpenLabeledTypePack {
        fixed: Box<[LabeledTypePackElement]>,
        remainder: AnonymousTupleRemainder,
    },
    /// Exact type-level product of positional and labeled pack lanes.
    CompleteTypePack { positionals: TypeId, labeled: TypeId },
    /// Flat ordered composition of positional pack contributions.
    TypePackConcat(Box<[TypeId]>),
    /// Flat ordered composition of labeled pack contributions.
    LabeledTypePackConcat(Box<[TypeId]>),
    /// Tuple type formed from symbolic positional and labeled packs.
    TupleFromPacks { positionals: TypeId, labeled: TypeId },
    /// First-class proper Pack type.
    Pack(PackType),
    /// Proper Pack type formed from symbolic positional and labeled packs.
    PackFromPacks { positionals: TypeId, labeled: TypeId },
    /// Callable type formed from symbolic positional and labeled packs with a return type.
    CallableFromPacks {
        positionals: TypeId,
        labeled: TypeId,
        return_type: TypeId,
    },
    /// Callable / block signature.
    Callable(CallableType),
    /// First-class structural associated member family.
    Family(FamilyTypeId),
    /// Type variable parameter in generic declaration.
    Parameter(TypeParameterId),
    /// First-class type lambda form.
    Lambda(TypeLambdaId),
    /// Owner-relative `Self` type term.
    SelfType(SelfTypeTerm),
    /// Contextual associated-type projection.
    AssociatedProjection(AssociatedTypeProjection),
    /// Compiler-intrinsic or domain-native type-member projection.
    TypeMemberProjection(TypeLevelProjection),
    /// Canonical compile-time integer constant (static term, not a proper type).
    ///
    /// `ConstInt(n)` has kind `KindData::StaticDomain(CONST_INT_DOMAIN_ID)` and
    /// must never be accepted by `ProperTypeId`-guarded APIs.
    ConstInt(StaticInt),
    /// Canonical structural static algebraic data term (static term, not a proper type).
    ///
    /// Represents one constructor application within a nominal `type data` static
    /// domain. Has kind `KindData::StaticDomain(domain_id)` and must never be
    /// accepted by `ProperTypeId`-guarded APIs.
    StaticData(AlgebraicStaticTerm),
    /// `exact(v)`: the singleton type of a static value of this store's paired value
    /// store (P2 §5.1, TDR-0098 §5). Kind `Type`.
    Exact(StaticValueId),
    /// Dispatchable existential trait type `any Tr` (kind `Type`).
    ///
    /// Identity is the exact [`TraitRef`] plus any associated-type bindings the
    /// existential fixes, sorted by requirement id. Two existentials are equal
    /// iff both match; `any Child` and `any Parent` are distinct types related
    /// only by the supertrait-closure subtype rule.
    Existential {
        /// The exact trait application this existential packs.
        trait_ref: TraitRef,
        /// Associated-type requirements fixed by the existential, sorted by id.
        associated: Box<[(AssociatedTypeRequirementId, TypeId)]>,
    },
}

/// Semantic canonical data for a nominal static domain.
///
/// Two static domains are identical iff their `StaticDomainData` representations
/// are structurally equal. Raw `StaticDomainId` integers must not be serialized
/// as durable identity; use the `declaration` field or a `ConstInt` marker instead.
#[derive(Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub enum StaticDomainData {
    /// The built-in domain of compile-time integer constants.
    ConstInt,
    /// A nominal static domain introduced by a `type data` declaration.
    Nominal { declaration: DeclarationId },
    /// An associated static domain specialized by its owner's canonical arguments.
    Associated {
        declaration: AssociatedStaticDomainDeclarationId,
        owner_arguments: Box<[StaticArgument]>,
    },
}

/// A canonical static algebraic term: one constructor application within a
/// nominal `type data` static domain.
#[derive(Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct AlgebraicStaticTerm {
    /// The static domain this term belongs to.
    pub domain: StaticDomainId,
    /// The specific constructor or case within the domain.
    pub constructor: AlgebraicStaticConstructorId,
    /// Canonical static arguments to the constructor.
    pub arguments: Box<[StaticArgument]>,
}

/// An argument to a static algebraic constructor.
///
/// Static constructors may accept static type-level terms or record-row terms.
/// Arbitrary runtime expressions are not accepted; only terms whose identity
/// is deterministic at compile time may appear here.
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub enum StaticArgument {
    /// A static term argument (itself a `TypeId` with a static-domain kind).
    Term(TypeId),
    /// A record-row argument (for future structural static row domains; P2).
    RecordRow(RecordRowId),
    /// Dynamic type argument (represented explicitly in generic application without making Dynamic a proper TypeId).
    DynamicType,
    /// A static value of this store's paired value store (P2 §5.1, AD-2), e.g. the `3` of
    /// `Vector<Float, 3>`.
    Value(StaticValueId),
}

impl StaticArgument {
    #[inline]
    pub fn as_type_id(self) -> Option<TypeId> {
        match self {
            Self::Term(ty) => Some(ty),
            Self::RecordRow(_) | Self::DynamicType | Self::Value(_) => None,
        }
    }
}

/// Canonical semantic data for a registered static algebraic constructor.
///
/// One constructor corresponds to one product `type data` primary constructor,
/// or to one case/variant within a sum `type data`.
#[derive(Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct AlgebraicStaticConstructorData {
    /// The domain this constructor belongs to.
    pub domain: StaticDomainId,
    /// Stable declaration reference for the owning `type data`.
    pub declaration: DeclarationId,
    /// Case name within a sum `type data`, or the type name for a product
    /// `type data` primary constructor.
    pub case_name: Box<str>,
    /// Canonical kinds accepted by this constructor's static arguments.
    pub parameter_kinds: Box<[KindId]>,
}

/// Immutable arena prefix reconstructed from a compiler artifact.
///
/// Payload arrays retain coordinate order. Reverse indices contain coordinates
/// sorted by their record keys, so binary search does not renumber payloads.
/// Current binder selection and historical binder lookup have separate indices.
/// Construct through validated reconstruction, not unchecked wire data.
#[derive(Debug)]
pub struct FrozenTypeStorePrefix {
    pub id: TypeStoreId,
    pub types: Box<[TypeData]>,
    pub type_to_id: Box<[TypeId]>,
    pub kinds: Box<[KindData]>,
    pub kind_to_id: Box<[KindId]>,
    pub type_kinds: Box<[KindId]>,
    pub type_parameters: Box<[TypeParameterData]>,
    pub parameter_to_id: Box<[TypeParameterId]>,
    pub parameter_history_to_id: Box<[TypeParameterId]>,
    pub parameter_variances: BudgetedSortedMap<(DeclarationId, u32), Variance>,
    pub lambda_arena: Arc<FrozenTypeLambdaPrefix>,
    pub row_arena: Box<[RecordRowData]>,
    pub row_interner: Box<[RecordRowId]>,
    pub surface_row_arena: Box<[SurfaceRowData]>,
    pub surface_row_interner: Box<[SurfaceRowId]>,
    pub family_arena: Box<[FamilyType]>,
    pub family_interner: Box<[FamilyTypeId]>,
    pub variant_identities: Box<[VariantId]>,
    pub variant_identity_to_id: Box<[VariantTypeId]>,
    pub static_domains: Box<[StaticDomainData]>,
    pub static_domain_to_id: Box<[StaticDomainId]>,
    pub static_constructors: Box<[AlgebraicStaticConstructorData]>,
    pub static_constructor_to_id: Box<[AlgebraicStaticConstructorId]>,
    pub const_int_domain: StaticDomainId,
    pub type_classifier_id: TypeId,
    pub never_id: TypeId,
    pub unit_id: TypeId,
    pub any_id: TypeId,
    /// The paired static values the prefix's `Exact` nodes and value arguments refer to.
    pub values: StaticValueStore,
}

impl FrozenTypeStorePrefix {
    pub fn find_type(&self, data: &TypeData, kind: KindId) -> Option<TypeId> {
        let idx = self
            .type_to_id
            .binary_search_by(|&id| (&self.types[id.index()], self.type_kinds[id.index()]).cmp(&(data, kind)))
            .ok()?;
        Some(self.type_to_id[idx])
    }

    pub fn find_kind(&self, key: &KindData) -> Option<KindId> {
        let idx = self.kind_to_id.binary_search_by(|&id| self.kinds[id.index()].cmp(key)).ok()?;
        Some(self.kind_to_id[idx])
    }

    pub fn find_parameter(&self, owner: &TypeParameterOwner, index: u32) -> Option<TypeParameterId> {
        let idx = self
            .parameter_to_id
            .binary_search_by(|&id| {
                let p = &self.type_parameters[id.index()];
                (&p.owner, p.index).cmp(&(owner, index))
            })
            .ok()?;
        Some(self.parameter_to_id[idx])
    }

    pub fn find_parameter_by_semantics(&self, candidate: &TypeParameterData) -> Option<TypeParameterId> {
        let target = parameter_semantic_key_parts(candidate);
        let idx = self
            .parameter_history_to_id
            .partition_point(|&id| parameter_semantic_key_parts(&self.type_parameters[id.index()]) < target);
        self.parameter_history_to_id
            .get(idx)
            .copied()
            .filter(|&id| parameter_semantic_key_parts(&self.type_parameters[id.index()]) == target)
    }

    pub fn find_row(&self, key: &RecordRowData) -> Option<RecordRowId> {
        let idx = self.row_interner.binary_search_by(|&id| self.row_arena[id.index()].cmp(key)).ok()?;
        Some(self.row_interner[idx])
    }

    pub fn find_surface_row(&self, key: &SurfaceRowData) -> Option<SurfaceRowId> {
        let idx = self
            .surface_row_interner
            .binary_search_by(|&id| self.surface_row_arena[id.index()].cmp(key))
            .ok()?;
        Some(self.surface_row_interner[idx])
    }

    pub fn find_family(&self, key: &FamilyType) -> Option<FamilyTypeId> {
        let idx = self.family_interner.binary_search_by(|&id| self.family_arena[id.index()].cmp(key)).ok()?;
        Some(self.family_interner[idx])
    }

    pub fn find_variant(&self, key: &VariantId) -> Option<VariantTypeId> {
        let idx = self
            .variant_identity_to_id
            .binary_search_by(|&id| self.variant_identities[id.index()].cmp(key))
            .ok()?;
        Some(self.variant_identity_to_id[idx])
    }

    pub fn find_static_domain(&self, key: &StaticDomainData) -> Option<StaticDomainId> {
        let idx = self.static_domain_to_id.binary_search_by(|&id| self.static_domains[id.index()].cmp(key)).ok()?;
        Some(self.static_domain_to_id[idx])
    }

    pub fn find_static_constructor(&self, key: &AlgebraicStaticConstructorData) -> Option<AlgebraicStaticConstructorId> {
        let idx = self
            .static_constructor_to_id
            .binary_search_by(|&id| self.static_constructors[id.index()].cmp(key))
            .ok()?;
        Some(self.static_constructor_to_id[idx])
    }
}

/// Complete structural key for a type form: payload and assigned kind.
/// A changed kind selects a different identity rather than rewriting history.
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
struct TypeInternKey {
    data: TypeData,
    kind: KindId,
}

/// Shared key projection for owned and borrowed interner probes.
/// Equality and hashing must agree with the owned key on both components.
trait TypeInternLookup {
    fn key_parts(&self) -> (&TypeData, KindId);
}

impl TypeInternLookup for TypeInternKey {
    fn key_parts(&self) -> (&TypeData, KindId) {
        (&self.data, self.kind)
    }
}

struct TypeInternKeyRef<'a> {
    data: &'a TypeData,
    kind: KindId,
}

impl TypeInternLookup for TypeInternKeyRef<'_> {
    fn key_parts(&self) -> (&TypeData, KindId) {
        (self.data, self.kind)
    }
}

impl PartialEq for dyn TypeInternLookup + '_ {
    fn eq(&self, other: &Self) -> bool {
        self.key_parts() == other.key_parts()
    }
}

impl Eq for dyn TypeInternLookup + '_ {}

impl std::hash::Hash for dyn TypeInternLookup + '_ {
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        let (data, kind) = self.key_parts();
        data.hash(state);
        kind.hash(state);
    }
}

impl<'a> std::borrow::Borrow<dyn TypeInternLookup + 'a> for TypeInternKey {
    fn borrow(&self) -> &(dyn TypeInternLookup + 'a) {
        self
    }
}

/// Historical binder meaning, including logical owner/index but not source span.
/// Keep this key aligned with the frozen history ordering and borrowed lookup.
#[derive(Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
struct TypeParameterSemanticKey {
    owner: TypeParameterOwner,
    index: u32,
    name: Box<str>,
    kind: KindId,
    value_classifier: Option<TypeId>,
    variance: crate::types::variance::Variance,
    mode: crate::types::parameter::GenericParameterMode,
}

impl From<&TypeParameterData> for TypeParameterSemanticKey {
    fn from(data: &TypeParameterData) -> Self {
        Self {
            owner: data.owner.clone(),
            index: data.index,
            name: data.name.clone(),
            kind: data.kind,
            value_classifier: data.value_classifier,
            variance: data.variance,
            mode: data.mode,
        }
    }
}

/// Shared semantic key projection for frozen history and live lookup.
/// Source provenance is excluded; the value classifier and mode are included.
pub(crate) fn parameter_semantic_key_parts(
    data: &TypeParameterData,
) -> (
    &TypeParameterOwner,
    u32,
    &str,
    KindId,
    Option<TypeId>,
    Variance,
    crate::types::parameter::GenericParameterMode,
) {
    (
        &data.owner,
        data.index,
        data.name.as_ref(),
        data.kind,
        data.value_classifier,
        data.variance,
        data.mode,
    )
}

trait TypeParameterSemanticLookup {
    fn key_parts(
        &self,
    ) -> (
        &TypeParameterOwner,
        u32,
        &str,
        KindId,
        Option<TypeId>,
        Variance,
        crate::types::parameter::GenericParameterMode,
    );
}

impl TypeParameterSemanticLookup for TypeParameterSemanticKey {
    fn key_parts(
        &self,
    ) -> (
        &TypeParameterOwner,
        u32,
        &str,
        KindId,
        Option<TypeId>,
        Variance,
        crate::types::parameter::GenericParameterMode,
    ) {
        (
            &self.owner,
            self.index,
            self.name.as_ref(),
            self.kind,
            self.value_classifier,
            self.variance,
            self.mode,
        )
    }
}

struct TypeParameterSemanticKeyRef<'a>(&'a TypeParameterData);

impl TypeParameterSemanticLookup for TypeParameterSemanticKeyRef<'_> {
    fn key_parts(
        &self,
    ) -> (
        &TypeParameterOwner,
        u32,
        &str,
        KindId,
        Option<TypeId>,
        Variance,
        crate::types::parameter::GenericParameterMode,
    ) {
        parameter_semantic_key_parts(self.0)
    }
}

impl PartialEq for dyn TypeParameterSemanticLookup + '_ {
    fn eq(&self, other: &Self) -> bool {
        self.key_parts() == other.key_parts()
    }
}

impl Eq for dyn TypeParameterSemanticLookup + '_ {}

impl std::hash::Hash for dyn TypeParameterSemanticLookup + '_ {
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        self.key_parts().hash(state);
    }
}

impl<'a> std::borrow::Borrow<dyn TypeParameterSemanticLookup + 'a> for TypeParameterSemanticKey {
    fn borrow(&self) -> &(dyn TypeParameterSemanticLookup + 'a) {
        self
    }
}

/// Conservative substitution dependency summary of a canonical form.
/// Unknown must not justify skipping substitution.
#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) enum FreeTypeDeps {
    Closed,
    Params(Arc<[TypeParameterId]>),
    Unknown,
}

/// Canonical type-form authority and its supporting arenas.
///
/// Live persistent vectors and reverse indices extend an optional shared frozen
/// prefix. Type records and kind assignments use aligned coordinates. Ordinary
/// interning appends new keys; historical binder records retain their meaning
/// independently of current owner/index selections.
///
/// Cloning retains the store ID and shares persistent backing; an independent
/// baseline fork receives a fresh ID. Derived caches need not share backing.
///
/// Architecture: `docs/spec/arch/semantic/foundations/type-store-interning.md`.
#[derive(Clone, Debug)]
pub struct TypeStore {
    id: TypeStoreId,
    frozen: Option<Arc<FrozenTypeStorePrefix>>,
    types: Vector<TypeData>,
    type_to_id: PersistentHashMapOverlay<TypeInternKey, TypeId>,
    kinds: Vector<KindData>,
    kind_to_id: PersistentHashMapOverlay<KindData, KindId>,
    type_kinds: Vector<KindId>,
    type_parameters: Vector<TypeParameterData>,
    parameter_to_id: PersistentHashMapOverlay<(TypeParameterOwner, u32), TypeParameterId>,
    parameter_history_to_id: PersistentHashMapOverlay<TypeParameterSemanticKey, TypeParameterId>,
    parameter_variances: PersistentHashMapOverlay<(DeclarationId, u32), Variance>,
    lambda_arena: TypeLambdaArena,
    row_arena: Vector<RecordRowData>,
    row_interner: PersistentHashMapOverlay<RecordRowData, RecordRowId>,
    surface_row_arena: Vector<SurfaceRowData>,
    surface_row_interner: PersistentHashMapOverlay<SurfaceRowData, SurfaceRowId>,
    family_arena: Vector<FamilyType>,
    family_interner: PersistentHashMapOverlay<FamilyType, FamilyTypeId>,
    variant_identities: Vector<VariantId>,
    variant_identity_to_id: PersistentHashMapOverlay<VariantId, VariantTypeId>,
    static_domains: Vector<StaticDomainData>,
    static_domain_to_id: PersistentHashMapOverlay<StaticDomainData, StaticDomainId>,
    static_constructors: Vector<AlgebraicStaticConstructorData>,
    static_constructor_to_id: PersistentHashMapOverlay<AlgebraicStaticConstructorData, AlgebraicStaticConstructorId>,
    const_int_domain: StaticDomainId,
    type_classifier_id: TypeId,
    never_id: TypeId,
    unit_id: TypeId,
    any_id: TypeId,
    free_type_deps_cache: std::collections::HashMap<TypeId, FreeTypeDeps>,
    /// The paired static-value store (P2 AD-2, amended): value arguments and `exact(v)`
    /// refer to values interned here, so a type and the values it mentions share one owner.
    values: StaticValueStore,
    /// Bumped whenever `set_parameter_variance` mutates parameter variances in place.
    variance_epoch: u64,
    #[cfg(feature = "perf-observability")]
    forked_from_baseline: bool,
}

#[derive(Clone, Copy)]
enum TypeStoreMutationCategory {
    Type,
    Kind,
    Parameter,
    Row,
    SurfaceRow,
    Family,
    StaticDomain,
    StaticConstructor,
    Variant,
}

impl Default for TypeStore {
    fn default() -> Self {
        Self::new()
    }
}

/// Conversion trait for parameter collections passed to `TypeStore::arrow_kind`.
pub trait IntoParameterClassifiers {
    /// Converts `self` into boxed parameter classifiers using the provided store.
    fn into_parameter_classifiers(self, store: &mut TypeStore) -> Box<[ParameterClassifier]>;
}

impl IntoParameterClassifiers for Box<[ParameterClassifier]> {
    fn into_parameter_classifiers(self, _store: &mut TypeStore) -> Box<[ParameterClassifier]> {
        self
    }
}

impl IntoParameterClassifiers for Box<[KindId]> {
    fn into_parameter_classifiers(self, store: &mut TypeStore) -> Box<[ParameterClassifier]> {
        self.as_ref().into_parameter_classifiers(store)
    }
}

impl IntoParameterClassifiers for &[KindId] {
    fn into_parameter_classifiers(self, store: &mut TypeStore) -> Box<[ParameterClassifier]> {
        // Kind-only arrows retain the exact lane. The open Pack value
        // classifier would introduce a retired wire identity.
        self.iter()
            .map(|&kind| ParameterClassifier::single(store.type_form(kind)))
            .collect::<Vec<_>>()
            .into_boxed_slice()
    }
}

impl IntoParameterClassifiers for &[TypeParameterId] {
    fn into_parameter_classifiers(self, store: &mut TypeStore) -> Box<[ParameterClassifier]> {
        self.iter()
            .map(|&param_id| {
                let data = store.type_parameter(param_id).clone();
                let classifier = match data.value_classifier {
                    Some(ty) => ty,
                    None => store.type_form(data.kind),
                };
                ParameterClassifier::single(classifier)
            })
            .collect::<Vec<_>>()
            .into_boxed_slice()
    }
}

impl IntoParameterClassifiers for Box<[TypeParameterId]> {
    fn into_parameter_classifiers(self, store: &mut TypeStore) -> Box<[ParameterClassifier]> {
        self.as_ref().into_parameter_classifiers(store)
    }
}

impl<const N: usize> IntoParameterClassifiers for [KindId; N] {
    fn into_parameter_classifiers(self, store: &mut TypeStore) -> Box<[ParameterClassifier]> {
        self.as_slice().into_parameter_classifiers(store)
    }
}

impl<const N: usize> IntoParameterClassifiers for &[KindId; N] {
    fn into_parameter_classifiers(self, store: &mut TypeStore) -> Box<[ParameterClassifier]> {
        self.as_slice().into_parameter_classifiers(store)
    }
}

impl<const N: usize> IntoParameterClassifiers for Box<[KindId; N]> {
    fn into_parameter_classifiers(self, store: &mut TypeStore) -> Box<[ParameterClassifier]> {
        self.as_slice().into_parameter_classifiers(store)
    }
}

impl<const N: usize> IntoParameterClassifiers for Box<[ParameterClassifier; N]> {
    fn into_parameter_classifiers(self, _store: &mut TypeStore) -> Box<[ParameterClassifier]> {
        self.to_vec().into_boxed_slice()
    }
}

impl IntoParameterClassifiers for Vec<KindId> {
    fn into_parameter_classifiers(self, store: &mut TypeStore) -> Box<[ParameterClassifier]> {
        self.into_boxed_slice().into_parameter_classifiers(store)
    }
}

impl IntoParameterClassifiers for Vec<ParameterClassifier> {
    fn into_parameter_classifiers(self, _store: &mut TypeStore) -> Box<[ParameterClassifier]> {
        self.into_boxed_slice()
    }
}

/// Conversion trait for the result classifier passed to `TypeStore::arrow_kind`.
pub trait IntoClassifier {
    /// Converts `self` into a result classifier `TypeId` using the provided store.
    fn into_classifier(self, store: &mut TypeStore) -> TypeId;
}

impl IntoClassifier for TypeId {
    fn into_classifier(self, _store: &mut TypeStore) -> TypeId {
        self
    }
}

impl IntoClassifier for KindId {
    fn into_classifier(self, store: &mut TypeStore) -> TypeId {
        store.type_form(self)
    }
}

impl TypeStore {
    pub fn fresh_id() -> TypeStoreId {
        TypeStoreId(NEXT_TYPE_STORE_ID.fetch_add(1, Ordering::Relaxed))
    }

    /// Creates a fresh store and establishes reserved kind/classifier coordinates.
    /// Never, Unit, Any and the built-in static domain are cached after interning.
    pub fn new() -> Self {
        let mut store = Self {
            id: TypeStoreId(NEXT_TYPE_STORE_ID.fetch_add(1, Ordering::Relaxed)),
            frozen: None,
            types: Vector::new(),
            type_to_id: PersistentHashMapOverlay::default(),
            kinds: Vector::new(),
            kind_to_id: PersistentHashMapOverlay::default(),
            type_kinds: Vector::new(),
            type_parameters: Vector::new(),
            parameter_to_id: PersistentHashMapOverlay::default(),
            parameter_history_to_id: PersistentHashMapOverlay::default(),
            parameter_variances: PersistentHashMapOverlay::default(),
            lambda_arena: TypeLambdaArena::new(),
            row_arena: Vector::new(),
            row_interner: PersistentHashMapOverlay::default(),
            surface_row_arena: Vector::new(),
            surface_row_interner: PersistentHashMapOverlay::default(),
            family_arena: Vector::new(),
            family_interner: PersistentHashMapOverlay::default(),
            variant_identities: Vector::new(),
            variant_identity_to_id: PersistentHashMapOverlay::default(),
            static_domains: Vector::new(),
            static_domain_to_id: PersistentHashMapOverlay::default(),
            static_constructors: Vector::new(),
            static_constructor_to_id: PersistentHashMapOverlay::default(),
            const_int_domain: StaticDomainId::from_index(0),
            type_classifier_id: TypeId::DUMMY,
            never_id: TypeId::DUMMY,
            unit_id: TypeId::DUMMY,
            any_id: TypeId::DUMMY,
            free_type_deps_cache: std::collections::HashMap::new(),
            values: StaticValueStore::new(),
            variance_epoch: 0,
            #[cfg(feature = "perf-observability")]
            forked_from_baseline: false,
        };

        // Kind::Type is KindId(0)
        let type_kind = store.intern_kind(KindData::Type);
        assert_eq!(type_kind, KindId::TYPE);

        // Type is TypeForm(KindId::TYPE) with kind KindId::TYPE (id 0)
        let type_classifier = store.intern_with_kind(TypeData::TypeForm(KindId::TYPE), KindId::TYPE);
        assert_eq!(type_classifier, TypeId(0));
        store.type_classifier_id = type_classifier;

        // Row of Type is KindId(1)
        let row_kind = store.intern_kind(KindData::Row { field: type_classifier });
        assert_eq!(row_kind, KindId::ROW_OF_TYPE);

        // PositionalTypePack is KindId(2)
        let type_pack_kind = store.intern_kind(KindData::PackRepr {
            lane: PackLane::Positional,
            element: type_classifier,
        });
        assert_eq!(type_pack_kind, KindId::POSITIONAL_TYPE_PACK);

        // LabeledTypePack is KindId(3)
        let labeled_type_pack_kind = store.intern_kind(KindData::PackRepr {
            lane: PackLane::Labeled,
            element: type_classifier,
        });
        assert_eq!(labeled_type_pack_kind, KindId::LABELED_TYPE_PACK);

        // CompleteTypePack is KindId(4)
        let complete_type_pack_kind = store.intern_kind(KindData::PackRepr {
            lane: PackLane::Complete,
            element: type_classifier,
        });
        assert_eq!(complete_type_pack_kind, KindId::COMPLETE_TYPE_PACK);

        // SelectorRow is KindId(5)
        let selector_row_kind = store.intern_kind(KindData::SelectorRow);
        assert_eq!(selector_row_kind, KindId::SELECTOR_ROW);

        store.const_int_domain = store.intern_static_domain(StaticDomainData::ConstInt);

        store.never_id = store.intern_with_kind(TypeData::Never, KindId::TYPE);
        store.unit_id = store.intern_with_kind(TypeData::Unit, KindId::TYPE);
        store.any_id = store.intern_with_kind(TypeData::Any, KindId::TYPE);

        store
    }

    /// Adopts an established immutable prefix and its store identity.
    /// Live arenas and reverse indices start empty; inherited coordinates are
    /// served directly by the prefix. This constructor does not validate an
    /// arbitrary caller-constructed prefix.
    pub fn from_frozen(prefix: Arc<FrozenTypeStorePrefix>) -> Self {
        Self {
            id: prefix.id,
            types: Vector::new(),
            type_to_id: PersistentHashMapOverlay::default(),
            kinds: Vector::new(),
            kind_to_id: PersistentHashMapOverlay::default(),
            type_kinds: Vector::new(),
            type_parameters: Vector::new(),
            parameter_to_id: PersistentHashMapOverlay::default(),
            parameter_history_to_id: PersistentHashMapOverlay::default(),
            parameter_variances: PersistentHashMapOverlay::default(),
            lambda_arena: TypeLambdaArena::from_frozen(prefix.lambda_arena.clone()),
            row_arena: Vector::new(),
            row_interner: PersistentHashMapOverlay::default(),
            surface_row_arena: Vector::new(),
            surface_row_interner: PersistentHashMapOverlay::default(),
            family_arena: Vector::new(),
            family_interner: PersistentHashMapOverlay::default(),
            variant_identities: Vector::new(),
            variant_identity_to_id: PersistentHashMapOverlay::default(),
            static_domains: Vector::new(),
            static_domain_to_id: PersistentHashMapOverlay::default(),
            static_constructors: Vector::new(),
            static_constructor_to_id: PersistentHashMapOverlay::default(),
            const_int_domain: prefix.const_int_domain,
            type_classifier_id: prefix.type_classifier_id,
            never_id: prefix.never_id,
            unit_id: prefix.unit_id,
            any_id: prefix.any_id,
            free_type_deps_cache: std::collections::HashMap::new(),
            values: prefix.values.clone(),
            frozen: Some(prefix),
            variance_epoch: 0,
            #[cfg(feature = "perf-observability")]
            forked_from_baseline: false,
        }
    }

    /// Creates a lightweight query overlay sharing all persistent arena/map
    /// handles with `self` while starting with an empty `free_type_deps_cache`
    /// so read-only snapshot queries avoid cloning the entire dependency cache.
    pub(crate) fn fork_query_overlay(&self) -> Self {
        Self {
            id: self.id,
            frozen: self.frozen.clone(),
            types: self.types.clone(),
            type_to_id: self.type_to_id.clone(),
            kinds: self.kinds.clone(),
            kind_to_id: self.kind_to_id.clone(),
            type_kinds: self.type_kinds.clone(),
            type_parameters: self.type_parameters.clone(),
            parameter_to_id: self.parameter_to_id.clone(),
            parameter_history_to_id: self.parameter_history_to_id.clone(),
            parameter_variances: self.parameter_variances.clone(),
            lambda_arena: self.lambda_arena.clone(),
            row_arena: self.row_arena.clone(),
            row_interner: self.row_interner.clone(),
            surface_row_arena: self.surface_row_arena.clone(),
            surface_row_interner: self.surface_row_interner.clone(),
            family_arena: self.family_arena.clone(),
            family_interner: self.family_interner.clone(),
            variant_identities: self.variant_identities.clone(),
            variant_identity_to_id: self.variant_identity_to_id.clone(),
            static_domains: self.static_domains.clone(),
            static_domain_to_id: self.static_domain_to_id.clone(),
            static_constructors: self.static_constructors.clone(),
            static_constructor_to_id: self.static_constructor_to_id.clone(),
            const_int_domain: self.const_int_domain,
            type_classifier_id: self.type_classifier_id,
            never_id: self.never_id,
            unit_id: self.unit_id,
            any_id: self.any_id,
            free_type_deps_cache: std::collections::HashMap::new(),
            values: self.values.clone(),
            variance_epoch: self.variance_epoch,
            #[cfg(feature = "perf-observability")]
            forked_from_baseline: self.forked_from_baseline,
        }
    }

    /// Create a fork from a canonical prefix.
    ///
    /// All node IDs allocated in `self` are preserved with identical numeric
    /// values in the fork. The fork receives a fresh `TypeStoreId` so that
    /// type references qualified by store identity remain unambiguous.
    /// Coordinate preservation is not permission to treat the two stores as
    /// one namespace.
    ///
    /// The fork starts fully independent: mutations to the fork do not affect
    /// `self` or any other fork derived from `self`.
    ///
    /// Architecture: `docs/spec/arch/semantic/foundations/semantic-identity.md`.
    pub fn fork_from_baseline(&self) -> Self {
        #[cfg(feature = "perf-observability")]
        {
            use telos_observability::{PerfContext, PerfCounter, PerfOutcome, PerfPhase};
            let context = PerfContext::current_thread();
            let span = context.span(PerfPhase::TypeStoreBaselineFork);
            context.record_counter(PerfCounter::TypeStorePersistentRootForks, 1);
            context.record_counter(PerfCounter::TypeStoreForkTypeEntries, self.type_count() as u64);
            context.record_counter(PerfCounter::TypeStoreForkKindEntries, self.kind_count() as u64);
            context.record_counter(PerfCounter::TypeStoreForkParameterEntries, self.parameter_count() as u64);
            context.record_counter(PerfCounter::TypeStoreForkRowEntries, self.row_count() as u64);
            context.record_counter(PerfCounter::TypeStoreForkFamilyEntries, self.family_count() as u64);
            context.record_counter(PerfCounter::TypeStoreForkStaticDomainEntries, self.static_domain_count() as u64);
            context.record_counter(PerfCounter::TypeStoreForkStaticConstructorEntries, self.static_constructor_count() as u64);
            context.record_counter(PerfCounter::TypeStoreForkVariantEntries, self.variant_count() as u64);
            context.record_counter(PerfCounter::TypeStorePhysicalCowMeasurementUnavailable, 1);
            let mut fork = self.clone();
            fork.id = TypeStoreId(NEXT_TYPE_STORE_ID.fetch_add(1, Ordering::Relaxed));
            fork.forked_from_baseline = true;
            span.finish(PerfOutcome::Success);
            fork
        }
        #[cfg(not(feature = "perf-observability"))]
        {
            let mut fork = self.clone();
            fork.id = TypeStoreId(NEXT_TYPE_STORE_ID.fetch_add(1, Ordering::Relaxed));
            fork
        }
    }

    /// Checks the meaning of every arena index in a finalized canonical prefix.
    /// This also accepts a persistent fork with a fresh store ID, but rejects
    /// changed generic variance or lambda meaning. It is a reader-binding check,
    /// not a hot-path substitute for query currentness.
    ///
    /// The check is directional and compares full parameter records, including
    /// source attachment. It does not compare current binder selection maps or
    /// independently validate the paired static-value prefix.
    pub fn extends_canonical_prefix(&self, prefix: &Self) -> bool {
        self.type_count() >= prefix.type_count()
            && (0..prefix.type_count()).all(|i| self.get(TypeId(i as u32)) == prefix.get(TypeId(i as u32)))
            && self.kind_count() >= prefix.kind_count()
            && (0..prefix.kind_count()).all(|i| self.get_kind(KindId(i as u32)) == prefix.get_kind(KindId(i as u32)))
            && self.type_kind_count() >= prefix.type_kind_count()
            && (0..prefix.type_kind_count()).all(|i| self.kind_of(TypeId(i as u32)) == prefix.kind_of(TypeId(i as u32)))
            && self.parameter_count() >= prefix.parameter_count()
            && (0..prefix.parameter_count()).all(|i| self.type_parameter(TypeParameterId(i as u32)) == prefix.type_parameter(TypeParameterId(i as u32)))
            && self.row_count() >= prefix.row_count()
            && (0..prefix.row_count()).all(|i| self.record_row(RecordRowId(i as u32)) == prefix.record_row(RecordRowId(i as u32)))
            && self.surface_row_count() >= prefix.surface_row_count()
            && (0..prefix.surface_row_count()).all(|i| self.surface_row(SurfaceRowId(i as u32)) == prefix.surface_row(SurfaceRowId(i as u32)))
            && self.family_count() >= prefix.family_count()
            && (0..prefix.family_count()).all(|i| self.get_family(FamilyTypeId(i as u32)) == prefix.get_family(FamilyTypeId(i as u32)))
            && self.variant_count() >= prefix.variant_count()
            && (0..prefix.variant_count()).all(|i| self.variant_identity(VariantTypeId(i as u32)) == prefix.variant_identity(VariantTypeId(i as u32)))
            && self.static_domain_count() >= prefix.static_domain_count()
            && (0..prefix.static_domain_count()).all(|i| self.static_domain(StaticDomainId(i as u32)) == prefix.static_domain(StaticDomainId(i as u32)))
            && self.static_constructor_count() >= prefix.static_constructor_count()
            && (0..prefix.static_constructor_count())
                .all(|i| self.static_constructor(AlgebraicStaticConstructorId(i as u32)) == prefix.static_constructor(AlgebraicStaticConstructorId(i as u32)))
            && self.lambda_arena.extends_prefix(&prefix.lambda_arena)
            && prefix
                .parameter_variance_bindings()
                .all(|(key, value)| self.get_parameter_variance(&key.0, key.1) == Some(value))
    }

    fn record_post_fork_mutation(&self, category: TypeStoreMutationCategory) {
        #[cfg(feature = "perf-observability")]
        if self.forked_from_baseline {
            use telos_observability::{PerfContext, PerfCounter};
            let context = PerfContext::current_thread();
            context.record_counter(PerfCounter::TypeStorePostForkMutationOperations, 1);
            let counter = match category {
                TypeStoreMutationCategory::Type => PerfCounter::TypeStorePostForkTypeMutationOperations,
                TypeStoreMutationCategory::Kind => PerfCounter::TypeStorePostForkKindMutationOperations,
                TypeStoreMutationCategory::Parameter => PerfCounter::TypeStorePostForkParameterMutationOperations,
                TypeStoreMutationCategory::Row | TypeStoreMutationCategory::SurfaceRow => PerfCounter::TypeStorePostForkRowMutationOperations,
                TypeStoreMutationCategory::Family => PerfCounter::TypeStorePostForkFamilyMutationOperations,
                TypeStoreMutationCategory::StaticDomain => PerfCounter::TypeStorePostForkStaticDomainMutationOperations,
                TypeStoreMutationCategory::StaticConstructor => PerfCounter::TypeStorePostForkStaticConstructorMutationOperations,
                TypeStoreMutationCategory::Variant => PerfCounter::TypeStorePostForkVariantMutationOperations,
            };
            context.record_counter(counter, 1);
        }
        #[cfg(not(feature = "perf-observability"))]
        let _ = category;
    }

    pub fn id(&self) -> TypeStoreId {
        self.id
    }

    /// Epoch of effective declaration variance changes, plus explicit setter calls.
    /// Binder interning advances it when it changes the effective variance;
    /// other store mutations do not generally advance this field.
    pub fn variance_epoch(&self) -> u64 {
        self.variance_epoch
    }

    pub fn type_count(&self) -> usize {
        let frozen_len = self.frozen.as_ref().map_or(0, |f| f.types.len());
        frozen_len + self.types.len()
    }

    #[inline]
    pub fn kind_count(&self) -> usize {
        let frozen_len = self.frozen.as_ref().map_or(0, |f| f.kinds.len());
        frozen_len + self.kinds.len()
    }

    #[inline]
    pub fn type_kind_count(&self) -> usize {
        let frozen_len = self.frozen.as_ref().map_or(0, |f| f.type_kinds.len());
        frozen_len + self.type_kinds.len()
    }

    #[inline]
    pub fn parameter_count(&self) -> usize {
        let frozen_len = self.frozen.as_ref().map_or(0, |f| f.type_parameters.len());
        frozen_len + self.type_parameters.len()
    }

    #[inline]
    pub fn row_count(&self) -> usize {
        let frozen_len = self.frozen.as_ref().map_or(0, |f| f.row_arena.len());
        frozen_len + self.row_arena.len()
    }

    #[inline]
    pub fn surface_row_count(&self) -> usize {
        let frozen_len = self.frozen.as_ref().map_or(0, |f| f.surface_row_arena.len());
        frozen_len + self.surface_row_arena.len()
    }

    #[inline]
    pub fn variant_count(&self) -> usize {
        let frozen_len = self.frozen.as_ref().map_or(0, |f| f.variant_identities.len());
        frozen_len + self.variant_identities.len()
    }

    #[inline]
    pub fn static_domain_count(&self) -> usize {
        let frozen_len = self.frozen.as_ref().map_or(0, |f| f.static_domains.len());
        frozen_len + self.static_domains.len()
    }

    /// Establishes the proper-type kind invariant for an existing type ID.
    /// The input must already belong to this store and be available in it.
    pub fn proper_type(&self, id: TypeId) -> Result<ProperTypeId, KindId> {
        let kind = self.kind_of(id);
        if kind == KindId::TYPE { Ok(ProperTypeId(id)) } else { Err(kind) }
    }

    /// Interns a type parameter binder for `(owner, index)`.
    ///
    /// The binder with identical semantics (name, kind, value classifier,
    /// variance and mode) is returned when one exists, so interning is a
    /// function of the binder's meaning. A different meaning selects a new
    /// binder while earlier ones stay immutable history; returning to a meaning
    /// that history already holds reselects that binder instead of minting a
    /// duplicate. Resumed sessions depend on this: bootstrap re-derives binders
    /// over a prior arena, and retained query products keep their original
    /// parameter ids, so the final meaning must resolve to the same id.
    ///
    /// Selection probes the current binder, frozen history, then live history.
    /// Matching live records refresh source provenance locally; frozen records
    /// remain immutable. Historical reselection updates the current slot.
    pub fn intern_type_parameter(&mut self, data: TypeParameterData) -> TypeParameterId {
        let key = (data.owner.clone(), data.index);
        if let TypeParameterOwner::Declaration(ref decl) = data.owner {
            if self.get_parameter_variance(decl, data.index) != Some(data.variance) {
                self.set_parameter_variance(decl.clone(), data.index, data.variance);
            }
        }

        let current = self.find_type_parameter_id(&data.owner, data.index);
        let selected = current
            .filter(|&id| same_parameter_semantics(self.type_parameter(id), &data))
            .or_else(|| self.frozen.as_ref().and_then(|f| f.find_parameter_by_semantics(&data)))
            .or_else(|| {
                let lookup = TypeParameterSemanticKeyRef(&data);
                self.parameter_history_to_id.get_borrowed(&lookup as &dyn TypeParameterSemanticLookup).copied()
            });
        if let Some(id) = selected {
            let frozen_len = self.frozen.as_ref().map_or(0, |f| f.type_parameters.len());
            if id.index() >= frozen_len {
                self.type_parameters[id.index() - frozen_len].source = data.source;
                self.record_post_fork_mutation(TypeStoreMutationCategory::Parameter);
            }
            if current != Some(id) {
                self.parameter_to_id.insert(key, id);
                self.record_post_fork_mutation(TypeStoreMutationCategory::Parameter);
            }
            return id;
        }

        let frozen_len = self.frozen.as_ref().map_or(0, |f| f.type_parameters.len());
        let id = TypeParameterId((frozen_len + self.type_parameters.len()) as u32);
        let history_key = TypeParameterSemanticKey::from(&data);
        self.type_parameters.push_back(data);
        self.parameter_to_id.insert(key, id);
        if self.parameter_history_to_id.get(&history_key).is_none() {
            self.parameter_history_to_id.insert(history_key, id);
        }
        self.record_post_fork_mutation(TypeStoreMutationCategory::Parameter);
        id
    }

    /// Updates the effective declaration variance and advances its explicit epoch.
    pub fn set_parameter_variance(&mut self, decl: DeclarationId, index: u32, variance: Variance) {
        self.parameter_variances.insert((decl, index), variance);
        self.variance_epoch = self.variance_epoch.wrapping_add(1);
        self.record_post_fork_mutation(TypeStoreMutationCategory::Parameter);
    }

    pub fn get_parameter_variance(&self, decl: &DeclarationId, index: u32) -> Option<Variance> {
        if let Some(&variance) = self.parameter_variances.get(&(decl.clone(), index)) {
            return Some(variance);
        }
        if let Some(frozen) = &self.frozen {
            if let Ok(idx) = frozen
                .parameter_variances
                .as_entries()
                .binary_search_by(|((d, i), _)| (d, *i).cmp(&(decl, index)))
            {
                return Some(frozen.parameter_variances.as_entries()[idx].1);
            }
        }
        None
    }

    /// Looks up the current logical binder selection, not a historical meaning.
    /// Live slot overrides take precedence over the frozen selection.
    pub fn find_type_parameter_id(&self, owner: &TypeParameterOwner, index: u32) -> Option<TypeParameterId> {
        // Artifact-loaded stores keep their canonical parameter index in the
        // frozen prefix and leave this overlay empty. Avoid cloning a
        // potentially allocating owner just to probe an empty local map.
        if !self.parameter_to_id.is_empty() {
            if let Some(&id) = self.parameter_to_id.get(&(owner.clone(), index)) {
                return Some(id);
            }
        }
        if let Some(frozen) = &self.frozen {
            if let Some(id) = frozen.find_parameter(owner, index) {
                return Some(id);
            }
        }
        None
    }

    /// Enumerates current binder selections, suppressing shadowed frozen slots.
    pub fn parameter_bindings(&self) -> impl Iterator<Item = (&TypeParameterOwner, u32, TypeParameterId)> {
        let frozen_bindings = self.frozen.as_ref().map(|f| {
            f.parameter_to_id.iter().filter_map(|&id| {
                let param = &f.type_parameters[id.index()];
                if !self.parameter_to_id.is_empty() && self.parameter_to_id.get(&(param.owner.clone(), param.index)).is_some() {
                    None
                } else {
                    Some((&param.owner, param.index, id))
                }
            })
        });
        let overlay_bindings = self.parameter_to_id.iter().map(|((owner, index), id)| (owner, *index, *id));
        frozen_bindings.into_iter().flatten().chain(overlay_bindings)
    }

    /// Enumerates effective variance bindings, suppressing shadowed frozen keys.
    /// The result agrees with live-first `get_parameter_variance` lookup.
    pub fn parameter_variance_bindings(&self) -> impl Iterator<Item = ((DeclarationId, u32), Variance)> + '_ {
        let frozen_iter = self.frozen.as_ref().map(|f| {
            f.parameter_variances
                .iter()
                .filter(|&(k, _)| self.parameter_variances.get(k).is_none())
                .map(|(k, v)| (k.clone(), *v))
        });
        let overlay_iter = self.parameter_variances.iter().map(|(k, v)| (k.clone(), *v));
        frozen_iter.into_iter().flatten().chain(overlay_iter)
    }

    #[inline]
    pub fn arena(&self) -> &TypeLambdaArena {
        &self.lambda_arena
    }

    #[inline]
    pub fn arena_mut(&mut self) -> &mut TypeLambdaArena {
        &mut self.lambda_arena
    }

    /// Interns a type lambda form into the store.
    pub fn lambda(&mut self, parameter_kinds: Box<[KindId]>, body: super::id::ScopedTypeId, result_kind: KindId) -> TypeId {
        let lambda_id = self.lambda_arena.intern_lambda(parameter_kinds, body, result_kind, None);
        self.type_lambda(lambda_id)
    }

    /// Interns an existing `TypeLambdaId` into the `TypeStore` with its computed arrow kind.
    pub fn type_lambda(&mut self, lambda_id: TypeLambdaId) -> TypeId {
        let lambda = self.lambda_arena.get_lambda(lambda_id).clone();
        let kind = if lambda.parameter_kinds.is_empty() {
            lambda.result_kind
        } else {
            self.arrow_kind_from_kinds(&lambda.parameter_kinds, lambda.result_kind)
        };
        self.intern_with_kind(TypeData::Lambda(lambda_id), kind)
    }

    /// Returns a canonical lambda with its captured free types specialized.
    pub fn substitute_type_lambda(&mut self, lambda_id: TypeLambdaId, substitution: &super::substitution::TypeSubstitution) -> TypeId {
        let specialized = self.with_active_lambda_arena(|store, arena| arena.substitute_free_types(lambda_id, substitution, store));
        self.type_lambda(specialized)
    }

    /// Interns an owner-relative `Self` type term.
    pub fn self_type(&mut self, term: SelfTypeTerm) -> TypeId {
        self.intern_with_kind(TypeData::SelfType(term), KindId::TYPE)
    }

    /// Interns a canonical contextual associated-type projection.
    pub fn associated_projection(&mut self, subject: TypeId, trait_ref: TraitRef, requirement: AssociatedTypeRequirementId) -> TypeId {
        debug_assert_eq!(
            requirement.owner, trait_ref.declaration,
            "associated projection requirement must belong to its trait"
        );
        self.intern_with_kind(
            TypeData::AssociatedProjection(AssociatedTypeProjection {
                subject,
                trait_ref,
                requirement,
            }),
            KindId::TYPE,
        )
    }

    pub fn type_member_projection(&mut self, projection: TypeLevelProjection, kind: KindId) -> TypeId {
        if kind == KindId::TYPE
            && projection.arguments.is_empty()
            && matches!(projection.selector, super::type_member::TypeMemberSelector::Named(ref name) if name.as_ref() == "Surface")
            && let super::type_member::ProjectionSubject::Type(subject_ty) = projection.subject
            && super::projection::is_protocol_form(self, subject_ty)
        {
            return subject_ty;
        }
        // `ConstTerm::Int` is retained as a compatibility input only.  Store
        // projections in the same canonical term universe used by static
        // applications and inference.
        let arguments = projection
            .arguments
            .iter()
            .map(|argument| match argument {
                super::type_member::TypeMemberArgument::Const(super::type_member::ConstTerm::Int(value)) => {
                    super::type_member::TypeMemberArgument::Type(self.exact_int(value.clone()))
                }
                super::type_member::TypeMemberArgument::Type(ty) => match self.get(*ty) {
                    TypeData::ConstInt(value) => super::type_member::TypeMemberArgument::Type(self.exact_int(value.clone())),
                    _ => argument.clone(),
                },
                other => other.clone(),
            })
            .collect::<Vec<_>>()
            .into_boxed_slice();
        let projection = TypeLevelProjection { arguments, ..projection };
        self.intern_with_kind(TypeData::TypeMemberProjection(projection), kind)
    }

    pub(crate) fn is_selector_pattern_type(&self, ty: TypeId) -> bool {
        matches!(
            self.get(ty),
            TypeData::Nominal { declaration }
                if *declaration == crate::core_surface::universe_declaration(telos_native_meta::UniverseKey::SelectorPattern)
        )
    }

    #[inline]
    /// Number of type parameters owned by the frozen prefix, if any.
    pub(crate) fn frozen_type_parameter_count(&self) -> usize {
        self.frozen.as_ref().map_or(0, |frozen| frozen.type_parameters.len())
    }

    pub fn type_parameter(&self, id: TypeParameterId) -> &TypeParameterData {
        let index = id.index();
        if let Some(frozen) = &self.frozen {
            if index < frozen.type_parameters.len() {
                return &frozen.type_parameters[index];
            }
            &self.type_parameters[index - frozen.type_parameters.len()]
        } else {
            &self.type_parameters[index]
        }
    }

    pub fn try_type_parameter(&self, id: TypeParameterId) -> Option<&TypeParameterData> {
        let index = id.index();
        if let Some(frozen) = &self.frozen {
            if index < frozen.type_parameters.len() {
                return Some(&frozen.type_parameters[index]);
            }
            self.type_parameters.get(index - frozen.type_parameters.len())
        } else {
            self.type_parameters.get(index)
        }
    }

    pub fn parameter_form(&mut self, id: TypeParameterId) -> TypeId {
        let kind = self.type_parameter(id).kind;
        assert_ne!(
            kind,
            KindId::RECORD_ROW,
            "RecordRow-kinded type parameters must never produce TypeData::Parameter"
        );
        self.intern_with_kind(TypeData::Parameter(id), kind)
    }

    /// Returns an already-interned canonical form for a type parameter without
    /// mutating the store. This is useful when projecting signatures from an
    /// immutable semantic snapshot.
    pub fn find_parameter_form(&self, id: TypeParameterId) -> Option<TypeId> {
        let kind = self.type_parameter(id).kind;
        if kind == KindId::RECORD_ROW {
            return None;
        }
        let data = TypeData::Parameter(id);
        if let Some(frozen) = &self.frozen
            && let Some(form) = frozen.find_type(&data, kind)
        {
            return Some(form);
        }
        self.type_to_id
            .get_borrowed(&TypeInternKeyRef { data: &data, kind } as &dyn TypeInternLookup)
            .copied()
    }

    pub fn contains_parameter_type(&self, parameter: TypeParameterId) -> bool {
        if let Some(frozen) = &self.frozen {
            if frozen.types.iter().any(|ty| matches!(ty, TypeData::Parameter(id) if *id == parameter)) {
                return true;
            }
        }
        self.types.iter().any(|ty| matches!(ty, TypeData::Parameter(id) if *id == parameter))
    }

    #[inline]
    pub fn never(&self) -> TypeId {
        if let Some(frozen) = &self.frozen { frozen.never_id } else { self.never_id }
    }

    #[inline]
    pub fn unit(&self) -> TypeId {
        if let Some(frozen) = &self.frozen { frozen.unit_id } else { self.unit_id }
    }

    /// Canonical top type (inhabited by all proper values).
    #[inline]
    pub fn any(&self) -> TypeId {
        if let Some(frozen) = &self.frozen { frozen.any_id } else { self.any_id }
    }

    /// The proper type classifier `Type = TypeForm<Kind::Type>`.
    #[inline]
    pub fn type_classifier(&self) -> TypeId {
        if let Some(frozen) = &self.frozen {
            frozen.type_classifier_id
        } else {
            self.type_classifier_id
        }
    }

    /// `TypeForm<k>`; interns once per kind.
    pub fn type_form(&mut self, kind: KindId) -> TypeId {
        self.intern_with_kind(TypeData::TypeForm(kind), KindId::TYPE)
    }

    /// Derived internal split (TDR-0101 §1): `Kind(k)` exactly for `TypeForm(k)`, else `ValueType(classifier)`.
    pub fn split_classifier(&self, classifier: TypeId) -> StaticValueDomain {
        match self.get(classifier) {
            TypeData::TypeForm(kind) => StaticValueDomain::Kind(*kind),
            _ => StaticValueDomain::ValueType(classifier),
        }
    }

    /// Classifier of an entity of kind `k`: `TypeForm<k>`; for `PackRepr`, the open pack classifier.
    pub fn classifier_of_kind(&mut self, kind: KindId) -> TypeId {
        match self.get_kind(kind).clone() {
            KindData::PackRepr { lane, element } => {
                let elem_classifier = element;
                let (pos_rem, lab_rem) = match lane {
                    PackLane::Positional => (AnonymousTupleRemainder::Typed(elem_classifier), AnonymousTupleRemainder::None),
                    PackLane::Labeled => (AnonymousTupleRemainder::None, AnonymousTupleRemainder::Typed(elem_classifier)),
                    PackLane::Complete => (AnonymousTupleRemainder::Typed(elem_classifier), AnonymousTupleRemainder::Typed(elem_classifier)),
                };
                self.open_pack(Box::new([]), pos_rem, lab_rem).expect("valid open pack classifier")
            }
            _ => self.type_form(kind),
        }
    }

    /// Hash-conses a kind record, reusing live or frozen identity before append.
    pub fn intern_kind(&mut self, data: KindData) -> KindId {
        if let Some(&id) = self.kind_to_id.get(&data) {
            return id;
        }
        if let Some(frozen) = &self.frozen {
            if let Some(id) = frozen.find_kind(&data) {
                return id;
            }
        }
        let frozen_len = self.frozen.as_ref().map_or(0, |f| f.kinds.len());
        let id = KindId((frozen_len + self.kinds.len()) as u32);
        self.kinds.push_back(data.clone());
        self.kind_to_id.insert(data, id);
        self.record_post_fork_mutation(TypeStoreMutationCategory::Kind);
        id
    }

    pub fn get_kind(&self, id: KindId) -> &KindData {
        let index = id.index();
        if let Some(frozen) = &self.frozen {
            if index < frozen.kinds.len() {
                return &frozen.kinds[index];
            }
            &self.kinds[index - frozen.kinds.len()]
        } else {
            &self.kinds[index]
        }
    }

    pub fn format_kind(&self, id: KindId) -> String {
        match self.get_kind(id) {
            KindData::Type => "Type".to_string(),
            KindData::SelectorRow => "SelectorRow".to_string(),
            KindData::Row { field } => format!("Row({})", self.format_type(*field)),
            KindData::Arrow { parameters, result } => {
                let params = parameters
                    .iter()
                    .map(|p| match p.mode {
                        BinderMode::Single => self.format_type(p.element),
                        BinderMode::Positional => format!("*{}", self.format_type(p.element)),
                        BinderMode::Labeled => format!("**{}", self.format_type(p.element)),
                        BinderMode::Complete => format!("***{}", self.format_type(p.element)),
                        BinderMode::Fields => format!("fields {}", self.format_type(p.element)),
                    })
                    .collect::<Vec<_>>()
                    .join(", ");
                format!("({params}) -> {}", self.format_type(*result))
            }
            KindData::Bound { level } => format!("Bound({level})"),
            KindData::Parameter(param) => format!("Parameter({param:?})"),
            KindData::PackRepr { lane, element } => {
                let lane_name = match lane {
                    PackLane::Positional => "PositionalPack",
                    PackLane::Labeled => "LabeledPack",
                    PackLane::Complete => "CompletePack",
                };
                format!("{lane_name}<{}>", self.format_type(*element))
            }
            KindData::StaticDomain(_) => "StaticDomain".to_string(),
        }
    }

    /// Forms a canonical arrow kind over parameter classifiers and a result classifier.
    pub fn arrow_kind<P: IntoParameterClassifiers, R: IntoClassifier>(&mut self, parameters: P, result: R) -> KindId {
        let params = parameters.into_parameter_classifiers(self);
        let res = result.into_classifier(self);
        if params.is_empty() {
            return match self.get(res) {
                TypeData::TypeForm(k) => *k,
                _ => self.kind_of(res),
            };
        }
        self.intern_kind(KindData::Arrow {
            parameters: params,
            result: res,
        })
    }

    /// Helper for constructing arrow kinds from kind IDs (where parameters are Single-mode TypeForms).
    pub fn arrow_kind_from_kinds(&mut self, parameters: &[KindId], result: KindId) -> KindId {
        self.arrow_kind(parameters, result)
    }

    /// Helper for constructing arrow kinds from type parameter IDs, preserving `value_classifier` when present.
    pub fn arrow_kind_for_parameters(&mut self, parameters: &[TypeParameterId], result: impl IntoClassifier) -> KindId {
        self.arrow_kind(parameters, result)
    }

    pub fn apply_kind(&mut self, callee: KindId, arguments: &[KindId]) -> Result<KindId, KindApplicationError> {
        if arguments.is_empty() {
            return Ok(callee);
        }

        let callee_data = self.get_kind(callee).clone();
        match callee_data {
            KindData::Arrow { parameters, result } => {
                if arguments.len() > parameters.len() {
                    return Err(KindApplicationError::TooManyArguments {
                        supplied: arguments.len(),
                        accepted: parameters.len(),
                    });
                }
                for (i, (&arg, param)) in arguments.iter().zip(parameters.iter()).enumerate() {
                    // This API consumes already-collected kinded arguments.
                    // The compatibility arrow uses a Single classifier for a
                    // pack aggregate, expressed as an open Pack of Type. Do not
                    // confuse its proper-type classifier kind with the kind
                    // of the argument that inhabits it.
                    let expected_kind = match self.get(param.element) {
                        TypeData::TypeForm(k) => *k,
                        TypeData::Pack(pack) if pack.elements.is_empty() => {
                            let typed = AnonymousTupleRemainder::Typed(self.type_classifier());
                            match (pack.positional_remainder, pack.labeled_remainder) {
                                (p, AnonymousTupleRemainder::None) if p == typed => KindId::TYPE_PACK,
                                (AnonymousTupleRemainder::None, l) if l == typed => KindId::LABELED_TYPE_PACK,
                                (p, l) if p == typed && l == typed => KindId::COMPLETE_TYPE_PACK,
                                _ => KindId::TYPE,
                            }
                        }
                        _ => KindId::TYPE,
                    };
                    let classified_by_pack = matches!(self.get(param.element), TypeData::Pack(_))
                        && matches!(self.get_kind(arg), KindData::PackRepr { .. })
                        && self.classifier_of_kind(arg) == param.element;
                    if arg != expected_kind && !classified_by_pack {
                        return Err(KindApplicationError::ArgumentKindMismatch {
                            index: i,
                            expected: expected_kind,
                            actual: arg,
                        });
                    }
                }
                if arguments.len() == parameters.len() {
                    match self.get(result) {
                        TypeData::TypeForm(k) => Ok(*k),
                        _ => Ok(KindId::TYPE),
                    }
                } else {
                    let remaining = parameters[arguments.len()..].to_vec().into_boxed_slice();
                    Ok(self.arrow_kind(remaining, result))
                }
            }
            _ => Err(KindApplicationError::NotApplicable { kind: callee }),
        }
    }

    /// Finds an already interned canonical key without extending the store.
    /// The input payload must already be normalized (including ConstInt).
    pub fn find_interned_type(&self, data: &TypeData, kind: KindId) -> Option<TypeId> {
        self.frozen
            .as_ref()
            .and_then(|frozen| frozen.find_type(data, kind))
            .or_else(|| self.type_to_id.get_borrowed(&TypeInternKeyRef { data, kind } as &dyn TypeInternLookup).copied())
    }

    /// Interns a structural type representation under its supplied kind.
    ///
    /// Normalizes ConstInt payloads, probes the frozen and live indices, then
    /// appends aligned type/kind records only on a miss. Existing coordinates
    /// retain their stored meaning. This low-level operation assumes established
    /// operands and does not perform general checked formation or subtype proof.
    ///
    /// Architecture: `docs/spec/arch/semantic/foundations/type-store-interning.md`.
    pub fn intern_with_kind(&mut self, data: TypeData, kind: KindId) -> TypeId {
        #[cfg(feature = "perf-observability")]
        telos_observability::PerfContext::current_thread().record_counter(telos_observability::PerfCounter::TypeStoreInternRequests, 1);
        let data = match data {
            TypeData::ConstInt(value) => TypeData::ConstInt(value.normalized()),
            other => other,
        };
        // Kind is part of a canonical type form's identity. This matters for a
        // persistent store: the same declaration or parameter payload can acquire a
        // different kind in a later semantic revision, and the old TypeId must retain
        // its original denotation for cached products and retained snapshots.
        if let Some(frozen) = &self.frozen {
            if let Some(id) = frozen.find_type(&data, kind) {
                #[cfg(feature = "perf-observability")]
                telos_observability::PerfContext::current_thread().record_counter(telos_observability::PerfCounter::TypeStoreInternHits, 1);
                return id;
            }
        }
        if let Some(&id) = self.type_to_id.get_borrowed(&TypeInternKeyRef { data: &data, kind } as &dyn TypeInternLookup) {
            #[cfg(feature = "perf-observability")]
            telos_observability::PerfContext::current_thread().record_counter(telos_observability::PerfCounter::TypeStoreInternHits, 1);
            return id;
        }
        #[cfg(feature = "perf-observability")]
        telos_observability::PerfContext::current_thread().record_counter(telos_observability::PerfCounter::TypeStoreInternMisses, 1);

        let frozen_len = self.frozen.as_ref().map_or(0, |f| f.types.len());
        let id = TypeId((frozen_len + self.types.len()) as u32);
        self.types.push_back(data.clone());
        self.type_kinds.push_back(kind);
        self.type_to_id.insert(TypeInternKey { data, kind }, id);
        self.record_post_fork_mutation(TypeStoreMutationCategory::Type);
        debug_assert_eq!(self.types.len(), self.type_kinds.len());
        id
    }

    #[inline]
    /// Reads the kind aligned with an existing local type coordinate.
    /// The input must belong to this store and be available in its state.
    pub fn kind_of(&self, ty: TypeId) -> KindId {
        let index = ty.index();
        if let Some(frozen) = &self.frozen {
            if index < frozen.type_kinds.len() {
                return frozen.type_kinds[index];
            }
            self.type_kinds[index - frozen.type_kinds.len()]
        } else {
            self.type_kinds[index]
        }
    }

    #[inline]
    pub fn is_proper_type(&self, form: TypeId) -> bool {
        self.kind_of(form) == KindId::TYPE
    }

    #[inline]
    pub fn len(&self) -> usize {
        self.type_count()
    }

    #[inline]
    pub fn is_empty(&self) -> bool {
        self.type_count() == 0
    }

    /// Interns one nominal or built-in static domain in this type store.
    pub fn intern_static_domain(&mut self, data: StaticDomainData) -> StaticDomainId {
        if let Some(frozen) = &self.frozen {
            if let Some(id) = frozen.find_static_domain(&data) {
                return id;
            }
        }
        if let Some(&id) = self.static_domain_to_id.get(&data) {
            return id;
        }
        let frozen_len = self.frozen.as_ref().map_or(0, |f| f.static_domains.len());
        let id = StaticDomainId::from_index(frozen_len + self.static_domains.len());
        self.static_domains.push_back(data.clone());
        self.static_domain_to_id.insert(data, id);
        self.record_post_fork_mutation(TypeStoreMutationCategory::StaticDomain);
        id
    }

    /// Returns the built-in compile-time integer domain.
    pub fn const_int_domain(&self) -> StaticDomainId {
        self.const_int_domain
    }

    pub fn static_domain(&self, id: StaticDomainId) -> Option<&StaticDomainData> {
        let index = id.index();
        if let Some(frozen) = &self.frozen {
            if index < frozen.static_domains.len() {
                return Some(&frozen.static_domains[index]);
            }
            self.static_domains.get(index - frozen.static_domains.len())
        } else {
            self.static_domains.get(index)
        }
    }

    /// Enumerates canonical static-domain identities registered in this store.
    pub fn static_domain_ids(&self) -> impl Iterator<Item = StaticDomainId> + '_ {
        (0..self.static_domain_count()).map(StaticDomainId::from_index)
    }

    /// Returns declaration parameters in source order for metadata validation.
    pub fn type_parameters_for_owner(&self, owner: &TypeParameterOwner) -> Vec<TypeParameterId> {
        let mut parameters = self
            .parameter_bindings()
            .filter(|(parameter_owner, _, _)| *parameter_owner == owner)
            .map(|(_, index, parameter)| (index, parameter))
            .collect::<Vec<_>>();
        parameters.sort_by_key(|(index, _)| *index);
        parameters.into_iter().map(|(_, parameter)| parameter).collect()
    }

    pub fn static_constructor_count(&self) -> usize {
        let frozen_len = self.frozen.as_ref().map_or(0, |f| f.static_constructors.len());
        frozen_len + self.static_constructors.len()
    }

    /// Returns the canonical static kind for a domain.
    pub fn static_domain_kind(&mut self, domain: StaticDomainId) -> KindId {
        self.intern_kind(KindData::StaticDomain(domain))
    }

    /// Interns the nominal static domain owned by one declaration.
    pub fn nominal_static_domain(&mut self, declaration: DeclarationId) -> StaticDomainId {
        self.intern_static_domain(StaticDomainData::Nominal { declaration })
    }

    /// Interns one canonical specialization of an associated static domain.
    pub fn associated_static_domain(&mut self, declaration: AssociatedStaticDomainDeclarationId, owner_arguments: Box<[StaticArgument]>) -> StaticDomainId {
        self.intern_static_domain(StaticDomainData::Associated { declaration, owner_arguments })
    }

    /// Interns the type-level form denoting one concrete associated static domain.
    pub fn associated_static_domain_form(&mut self, domain: StaticDomainId) -> TypeId {
        let kind = self.static_domain_kind(domain);
        self.intern_with_kind(TypeData::StaticDomainForm { domain }, kind)
    }

    /// Registers one static constructor or case and returns its store-local identity.
    pub fn intern_static_constructor(
        &mut self,
        domain: StaticDomainId,
        declaration: DeclarationId,
        case_name: impl Into<Box<str>>,
        parameter_kinds: Box<[KindId]>,
    ) -> AlgebraicStaticConstructorId {
        let data = AlgebraicStaticConstructorData {
            domain,
            declaration,
            case_name: case_name.into(),
            parameter_kinds,
        };
        if let Some(frozen) = &self.frozen {
            if let Some(id) = frozen.find_static_constructor(&data) {
                return id;
            }
        }
        if let Some(&id) = self.static_constructor_to_id.get(&data) {
            return id;
        }
        let frozen_len = self.frozen.as_ref().map_or(0, |f| f.static_constructors.len());
        let id = AlgebraicStaticConstructorId::from_index(frozen_len + self.static_constructors.len());
        self.static_constructors.push_back(data.clone());
        self.static_constructor_to_id.insert(data, id);
        self.record_post_fork_mutation(TypeStoreMutationCategory::StaticConstructor);
        id
    }

    pub fn static_constructor(&self, id: AlgebraicStaticConstructorId) -> Option<&AlgebraicStaticConstructorData> {
        let index = id.index();
        if let Some(frozen) = &self.frozen {
            if index < frozen.static_constructors.len() {
                return Some(&frozen.static_constructors[index]);
            }
            self.static_constructors.get(index - frozen.static_constructors.len())
        } else {
            self.static_constructors.get(index)
        }
    }

    /// Returns the canonical static constructors declared by one domain.
    /// This is an internal enumeration for metadata and diagnostics. Source
    /// case membership is owned by `StaticDomainCaseCatalogProduct`.
    pub fn static_constructor_ids_for_domain(&self, domain: StaticDomainId) -> Vec<AlgebraicStaticConstructorId> {
        (0..self.static_constructor_count())
            .map(AlgebraicStaticConstructorId::from_index)
            .filter(|&id| self.static_constructor(id).is_some_and(|c| c.domain == domain))
            .collect()
    }

    /// The paired static-value store that owns every value this store's types mention.
    pub fn values(&self) -> &StaticValueStore {
        &self.values
    }

    /// Mutable access to the paired value store for artifact reconstruction.
    pub(crate) fn values_mut(&mut self) -> &mut StaticValueStore {
        &mut self.values
    }

    /// Checks every paired value's type references against this store.
    ///
    /// Artifact readers reconstruct paired values before their types are complete, so
    /// they run this check once the whole type graph is relocated (P2 §5.1).
    pub(crate) fn validate_paired_values(&self) -> Result<(), StaticValueStoreError> {
        let proper = |ty: TypeId| -> Result<(), StaticValueStoreError> {
            if ty.index() >= self.len() {
                return Err(StaticValueStoreError::UnknownType(ty));
            }
            let kind = self.kind_of(ty);
            if kind != KindId::TYPE {
                return Err(StaticValueStoreError::NonProperType { ty, kind });
            }
            Ok(())
        };
        for index in 0..self.values.value_count() {
            let id = StaticValueId::from_raw(u32::try_from(index).map_err(|_| StaticValueStoreError::UnknownValue(u32::MAX))?);
            match self.values.get_value(id).ok_or(StaticValueStoreError::UnknownValue(id.raw()))? {
                StaticValueData::Type(ty) => {
                    if ty.index() >= self.len() {
                        return Err(StaticValueStoreError::UnknownType(*ty));
                    }
                    if matches!(self.get_kind(self.kind_of(*ty)), KindData::PackRepr { .. }) {
                        return Err(StaticValueStoreError::PackRepresentationAsType(*ty));
                    }
                }
                StaticValueData::TestCarrier(ty) => {
                    if ty.index() >= self.len() {
                        return Err(StaticValueStoreError::UnknownType(*ty));
                    }
                    let kind = self.kind_of(*ty);
                    if kind != KindId::TYPE {
                        return Err(StaticValueStoreError::NonProperType { ty: *ty, kind });
                    }
                }
                StaticValueData::Sequence(sequence) => {
                    let sequence = self.values.get_sequence(*sequence)?;
                    proper(sequence.result_type)?;
                    let invalid = StaticValueStoreError::InvalidSequenceType(sequence.result_type);
                    let TypeData::Applied { origin, arguments } = self.get(sequence.result_type) else {
                        return Err(invalid);
                    };
                    let TypeData::Nominal { declaration } = self.get(*origin) else {
                        return Err(invalid);
                    };
                    let declarations = crate::core_surface::CoreDeclarationIds::default();
                    match sequence.family {
                        StaticSequenceFamily::Array if *declaration == declarations.array && arguments.len() == 1 => {}
                        StaticSequenceFamily::Vector if *declaration == declarations.vector && arguments.len() == 2 => {
                            let extent = self
                                .int_argument_value(arguments[1])
                                .ok_or(StaticValueStoreError::InvalidSequenceExtent(sequence.result_type))?;
                            if extent.to_bigint() != num_bigint::BigInt::from(sequence.elements.len()) {
                                return Err(StaticValueStoreError::SequenceExtentMismatch {
                                    extent,
                                    actual: sequence.elements.len(),
                                });
                            }
                        }
                        _ => return Err(invalid),
                    }
                }
                StaticValueData::Data(data) => {
                    let data = self.values.get_data(*data)?;
                    proper(data.result_type)?;
                    if data.constructor.owner != data.owner
                        || self.nominal_origin_declaration(data.result_type) != Some(&data.owner)
                        || data
                            .components
                            .iter()
                            .enumerate()
                            .any(|(index, (component, _))| component.owner != data.owner || component.index as usize != index)
                    {
                        return Err(StaticValueStoreError::InvalidDataIdentity);
                    }
                }
                StaticValueData::Variant(variant) => {
                    let variant = self.values.get_variant(*variant)?;
                    proper(variant.result_type)?;
                    let exact =
                        matches!(self.get(variant.result_type), TypeData::ExactCase { variant: case, .. } if self.variant_identity(*case) == &variant.variant);
                    if !exact
                        || self.nominal_origin_declaration(variant.result_type) != Some(&variant.variant.owner)
                        || variant
                            .fields
                            .iter()
                            .enumerate()
                            .any(|(index, (field, _))| field.variant != variant.variant || field.index as usize != index)
                    {
                        return Err(StaticValueStoreError::InvalidVariantPayload);
                    }
                }
                StaticValueData::BoundFamily(family) => {
                    proper(family.receiver_type)?;
                    proper(family.family_type)?;
                    family.validate_shape(self)?;
                    self.values.get(family.receiver)?;
                }
                StaticValueData::Range(_) => return Err(StaticValueStoreError::NotATypeArgument),
                StaticValueData::Unit
                | StaticValueData::Bool(_)
                | StaticValueData::Char(_)
                | StaticValueData::Int(_)
                | StaticValueData::Float(_)
                | StaticValueData::String(_)
                | StaticValueData::Symbol(_)
                | StaticValueData::SelectorPattern(_)
                | StaticValueData::Tuple(_)
                | StaticValueData::Record(_)
                | StaticValueData::Pack(_)
                | StaticValueData::LayoutSlot(_) => {}
            }
        }
        Ok(())
    }

    /// The paired value data of a value argument or `exact(v)` node.
    pub fn value_data(&self, value: StaticValueId) -> Option<&StaticValueData> {
        self.values.get_value(value)
    }

    /// Converts a static value into a type argument (P2 §5.1).
    ///
    /// A value of the paired store is used as is; a value of another store is imported
    /// canonically into the paired store first, so identity stays value identity.
    pub fn value_argument(&mut self, source: &StaticValueStore, value: StaticValueRef) -> Result<StaticArgument, StaticValueStoreError> {
        Ok(StaticArgument::Value(self.paired_value(source, value)?))
    }

    /// `exact(v)`: the singleton type of `value` (P2 §5.1, TDR-0098 §5). Kind `Type`.
    pub fn exact(&mut self, source: &StaticValueStore, value: StaticValueRef) -> Result<TypeId, StaticValueStoreError> {
        let value = self.paired_value(source, value)?;
        Ok(self.intern_with_kind(TypeData::Exact(value), KindId::TYPE))
    }

    /// A static `Int` type argument, e.g. the extent of `Vector<Float, 3>`.
    pub fn int_argument(&mut self, value: impl Into<StaticInt>) -> StaticArgument {
        let value: StaticInt = value.into();
        StaticArgument::Value(self.values.intern_int(value.to_bigint()).value_id())
    }

    /// Interns `exact(n)` for a static `Int` value, e.g. a concrete sequence extent.
    pub fn exact_int(&mut self, value: impl Into<StaticInt>) -> TypeId {
        let value: StaticInt = value.into();
        let value_id = self.values.intern_int(value.to_bigint()).value_id();
        self.intern_with_kind(TypeData::Exact(value_id), KindId::TYPE)
    }

    /// Interns the canonical static value for an already-checked `const data`
    /// singleton enum variant into this store's paired value arena.
    pub fn intern_const_singleton_variant(
        &mut self,
        enum_info: &crate::enum_semantics::EnumInfo,
        variant_info: &crate::enum_semantics::VariantInfo,
        result_type: TypeId,
    ) -> Result<StaticValueId, StaticValueStoreError> {
        if result_type.index() >= self.len() {
            return Err(StaticValueStoreError::UnknownType(result_type));
        }
        if variant_info.id.owner != enum_info.owner || variant_info.shape != crate::enum_semantics::VariantShape::Singleton || !variant_info.fields.is_empty() {
            return Err(StaticValueStoreError::InvalidVariantPayload);
        }
        let result_kind = self.kind_of(result_type);
        let exact_variant_matches = match self.get(result_type) {
            TypeData::ExactCase { variant, .. } => self.variant_identity(*variant) == &variant_info.id,
            _ => false,
        };
        let nominal_origin = self.nominal_origin_declaration(result_type).cloned();
        let value_ref = self.values.intern_variant_with_checked_result(
            variant_info,
            enum_info.static_capability,
            result_type,
            Vec::new(),
            result_kind,
            exact_variant_matches,
            nominal_origin.as_ref(),
        )?;
        Ok(value_ref.value_id())
    }

    /// Interns the existential trait type `any Tr` with its fixed associated
    /// bindings. Bindings are sorted by requirement id so identity is
    /// independent of source order.
    pub fn existential(&mut self, trait_ref: TraitRef, associated: impl IntoIterator<Item = (AssociatedTypeRequirementId, TypeId)>) -> TypeId {
        let mut associated = associated.into_iter().collect::<Vec<_>>();
        associated.sort();
        associated.dedup();
        self.intern_with_kind(
            TypeData::Existential {
                trait_ref,
                associated: associated.into_boxed_slice(),
            },
            KindId::TYPE,
        )
    }

    /// Rebuilds an existential after mapping every type it mentions (trait
    /// arguments and associated bindings) through `map`.
    pub fn map_existential(
        &mut self,
        trait_ref: &TraitRef,
        associated: &[(AssociatedTypeRequirementId, TypeId)],
        mut map: impl FnMut(&mut Self, TypeId) -> TypeId,
    ) -> TypeId {
        let arguments = trait_ref.arguments.iter().map(|&argument| map(self, argument)).collect::<Vec<_>>();
        let associated = associated
            .iter()
            .map(|(requirement, ty)| (requirement.clone(), map(self, *ty)))
            .collect::<Vec<_>>();
        self.existential(TraitRef::new(trait_ref.declaration.clone(), arguments.into_boxed_slice()), associated)
    }

    /// The `Int` carried by an `Exact` (or legacy `ConstInt`) type node, if it is one.
    pub fn exact_int_value(&self, ty: TypeId) -> Option<StaticInt> {
        match self.get(ty) {
            TypeData::Exact(value) => match self.value_data(*value)? {
                StaticValueData::Int(int) => Some(int.clone()),
                _ => None,
            },
            TypeData::ConstInt(int) => Some(int.clone()),
            _ => None,
        }
    }

    /// The `Int` carried by a value argument, if it is one.
    pub fn int_argument_value(&self, argument: StaticArgument) -> Option<StaticInt> {
        match argument {
            StaticArgument::Value(value) => match self.value_data(value)? {
                StaticValueData::Int(value) => Some(value.clone()),
                _ => None,
            },
            StaticArgument::Term(term) => match self.get(term) {
                TypeData::ConstInt(value) => Some(value.clone()),
                _ => None,
            },
            StaticArgument::RecordRow(_) | StaticArgument::DynamicType => None,
        }
    }

    /// Canonical classifier of a paired static value. Structural classifiers
    /// preserve child value domains (in particular TypeForm for type-valued
    /// pack elements), not the types denoted by those values.
    pub fn value_classifier(&mut self, value: StaticValueId) -> Option<TypeId> {
        self.value_classifier_cached(value, &mut std::collections::HashMap::new())
    }

    fn value_classifier_cached(&mut self, value: StaticValueId, memo: &mut std::collections::HashMap<StaticValueId, TypeId>) -> Option<TypeId> {
        if let Some(&classifier) = memo.get(&value) {
            return Some(classifier);
        }
        let classifier = self.compute_value_classifier(value, memo)?;
        memo.insert(value, classifier);
        Some(classifier)
    }

    fn compute_value_classifier(&mut self, value: StaticValueId, memo: &mut std::collections::HashMap<StaticValueId, TypeId>) -> Option<TypeId> {
        use telos_native_meta::UniverseKey;
        let key = match self.value_data(value)?.clone() {
            StaticValueData::Unit => return Some(self.unit()),
            StaticValueData::Bool(_) => UniverseKey::Bool,
            StaticValueData::Char(_) => UniverseKey::Char,
            StaticValueData::Int(_) => UniverseKey::Int,
            StaticValueData::Float(_) => UniverseKey::Float,
            StaticValueData::Range(_) => UniverseKey::Range,
            StaticValueData::String(_) => UniverseKey::String,
            StaticValueData::Symbol(_) => UniverseKey::Symbol,
            StaticValueData::SelectorPattern(_) => UniverseKey::SelectorPattern,
            StaticValueData::Data(id) => return self.values.get_data(id).ok().map(|data| data.result_type),
            StaticValueData::Variant(id) => return self.values.get_variant(id).ok().map(|variant| variant.result_type),
            StaticValueData::Sequence(id) => return self.values.get_sequence(id).ok().map(|sequence| sequence.result_type),
            StaticValueData::LayoutSlot(id) => return self.values.get_layout_slot(id).ok().map(|slot| slot.result_type),
            StaticValueData::BoundFamily(family) => return Some(family.family_type),
            StaticValueData::Type(ty) => return Some(self.classifier_of_kind(self.kind_of(ty))),
            StaticValueData::TestCarrier(ty) => {
                if let Some(builtins) = crate::typing_builtins::TypingBuiltins::shared() {
                    let form_kind = self.arrow_kind(Box::new([KindId::TYPE]), KindId::TYPE);
                    let origin = self.nominal_form(builtins.test_of.clone(), form_kind);
                    if let Ok(applied) = self.apply_type_form(origin, &[ty]) {
                        return Some(applied);
                    }
                }
                return Some(self.classifier_of_kind(self.kind_of(ty)));
            }
            StaticValueData::Tuple(id) => {
                let positionals = self.values.tuple_positionals(id).ok()?;
                let labeled = self.values.tuple_labeled(id).ok()?;
                let mut elements = Vec::with_capacity(positionals.len() + labeled.len());
                for child in positionals {
                    elements.push(TupleTypeElement::unlabeled(self.value_classifier_cached(child.value_id(), memo)?));
                }
                for (label, child) in labeled {
                    let label: Box<str> = self.values.get_symbol(label)?.into();
                    elements.push(TupleTypeElement::labeled(label, self.value_classifier_cached(child.value_id(), memo)?));
                }
                return Some(self.tuple(elements.into_boxed_slice()));
            }
            StaticValueData::Pack(id) => {
                let positionals = self.values.pack_positionals(id).ok()?.to_vec();
                let labeled = self.values.pack_labeled(id).ok()?;
                let mut elements = Vec::with_capacity(positionals.len() + labeled.len());
                for child in positionals {
                    elements.push(PackTypeElement::unlabeled(self.value_classifier_cached(child.value_id(), memo)?));
                }
                for (label, child) in labeled {
                    let label: Box<str> = self.values.get_symbol(label)?.into();
                    let classifier = self.value_classifier_cached(child.value_id(), memo)?;
                    elements.push(PackTypeElement::labeled(label, classifier));
                }
                return self.pack(elements.into_boxed_slice()).ok();
            }
            StaticValueData::Record(id) => {
                let fields = self.values.get_record(id).ok()?.to_vec();
                let fields = fields
                    .into_iter()
                    .map(|field| {
                        Some(crate::types::row::RecordRowField::required(
                            field.key,
                            self.value_classifier_cached(field.value.value_id(), memo)?,
                        ))
                    })
                    .collect::<Option<Vec<_>>>()?;
                return self.record_row_type_checked(fields, crate::types::row::RecordRowTail::Closed).ok();
            }
        };
        Some(self.nominal(crate::core_surface::universe_declaration(key)))
    }

    /// Validates a same-lineage reference or relocates it into paired values.
    fn paired_value(&mut self, source: &StaticValueStore, value: StaticValueRef) -> Result<StaticValueId, StaticValueStoreError> {
        // Ordinary static Range constants are supported, but the paired
        // type graph does not yet admit Range, even inside a product value.
        // Walk only composite roots; scalar arguments retain their fast path.
        use crate::static_value::store::StaticValueEdgeRef;
        match source.get(value)? {
            StaticValueData::Range(_) => return Err(StaticValueStoreError::NotATypeArgument),
            StaticValueData::Tuple(_)
            | StaticValueData::Record(_)
            | StaticValueData::Pack(_)
            | StaticValueData::Sequence(_)
            | StaticValueData::Data(_)
            | StaticValueData::Variant(_)
            | StaticValueData::BoundFamily(_) => {
                let mut pending = vec![value.value_id()];
                let mut seen = std::collections::HashSet::new();
                while let Some(id) = pending.pop() {
                    if !seen.insert(id) {
                        continue;
                    }
                    if matches!(source.get_value(id), Some(StaticValueData::Range(_))) {
                        return Err(StaticValueStoreError::NotATypeArgument);
                    }
                    pending.extend(source.value_edges(id)?.into_iter().filter_map(|edge| match edge {
                        StaticValueEdgeRef::Value(child) => Some(child),
                        StaticValueEdgeRef::Type(_) => None,
                    }));
                }
            }
            _ => {}
        }
        if value.store_id() == self.values.id() {
            self.values.get(value)?;
            return Ok(value.value_id());
        }
        Ok(self.values.import_value(source, value)?.value_id())
    }

    /// Renders a static value of the paired store for type display.
    pub fn format_value(&self, value: StaticValueId) -> String {
        match self.value_data(value) {
            Some(StaticValueData::Unit) => "()".to_string(),
            Some(StaticValueData::Bool(value)) => value.to_string(),
            Some(StaticValueData::Char(value)) => format!("{value:?}"),
            Some(StaticValueData::Int(value)) => value.to_string(),
            Some(StaticValueData::Float(value)) => value.to_f64().to_string(),
            Some(StaticValueData::Range(value)) => {
                let bound = |bound: Option<&telos_type_meta::range_value::StaticRangeBound>| match bound {
                    None => String::new(),
                    Some(telos_type_meta::range_value::StaticRangeBound::Int(value)) => value.to_string(),
                    Some(telos_type_meta::range_value::StaticRangeBound::FloatBits(bits)) => format!("{:?}", f64::from_bits(*bits)),
                };
                format!(
                    "{}{}{}",
                    bound(value.lower()),
                    if value.upper_inclusive() { "..=" } else { ".." },
                    bound(value.upper())
                )
            }
            Some(StaticValueData::String(id)) => format!("{:?}", self.values.get_string(*id).unwrap_or_default()),
            Some(StaticValueData::Symbol(id)) => format!("#{}", self.values.get_symbol(*id).unwrap_or_default()),
            Some(StaticValueData::SelectorPattern(pattern)) => format!("#{pattern}"),
            Some(StaticValueData::Type(ty)) | Some(StaticValueData::TestCarrier(ty)) => self.format_type(*ty),
            Some(StaticValueData::Variant(id)) => match self.values.get_variant(*id) {
                Ok(variant) if variant.fields.is_empty() => format!("{}::{}", variant.variant.owner.name, variant.variant.selector),
                Ok(variant) => {
                    let fields = variant.fields.iter().map(|(_, field)| self.format_value(field.value_id())).collect::<Vec<_>>();
                    format!("{}::{}({})", variant.variant.owner.name, variant.variant.selector, fields.join(", "))
                }
                Err(_) => format!("value#{}", value.raw()),
            },
            Some(StaticValueData::Data(id)) => match self.values.get_data(*id) {
                Ok(data) => {
                    let components = data
                        .components
                        .iter()
                        .map(|(_, component)| self.format_value(component.value_id()))
                        .collect::<Vec<_>>();
                    format!("{}({})", data.owner.name, components.join(", "))
                }
                Err(_) => format!("value#{}", value.raw()),
            },
            _ => format!("value#{}", value.raw()),
        }
    }

    /// Forms a canonical compile-time integer term.
    pub fn const_int(&mut self, value: impl Into<StaticInt>) -> TypeId {
        let kind = self.static_domain_kind(self.const_int_domain);
        self.intern_with_kind(TypeData::ConstInt(value.into()), kind)
    }

    /// Forms and validates a canonical type-data constructor/case term.
    pub fn static_data(
        &mut self,
        domain: StaticDomainId,
        constructor: AlgebraicStaticConstructorId,
        arguments: Box<[StaticArgument]>,
    ) -> Result<TypeId, StaticDataFormationError> {
        let Some(metadata) = self.static_constructor(constructor).cloned() else {
            return Err(StaticDataFormationError::UnknownConstructor { constructor });
        };
        if metadata.domain != domain {
            return Err(StaticDataFormationError::DomainMismatch {
                expected: metadata.domain,
                actual: domain,
            });
        }
        if metadata.parameter_kinds.len() != arguments.len() {
            return Err(StaticDataFormationError::ArityMismatch {
                expected: metadata.parameter_kinds.len(),
                actual: arguments.len(),
            });
        }
        for (index, (argument, &expected)) in arguments.iter().zip(metadata.parameter_kinds.iter()).enumerate() {
            let actual = match argument {
                StaticArgument::Term(ty) => self.kind_of(*ty),
                StaticArgument::RecordRow(_) => KindId::RECORD_ROW,
                StaticArgument::DynamicType | StaticArgument::Value(_) => KindId::TYPE,
            };
            if actual != expected {
                return Err(StaticDataFormationError::ArgumentKindMismatch { index, expected, actual });
            }
        }
        let kind = self.static_domain_kind(domain);
        Ok(self.intern_with_kind(
            TypeData::StaticData(AlgebraicStaticTerm {
                domain,
                constructor,
                arguments,
            }),
            kind,
        ))
    }

    #[inline]
    /// Resolves a known local coordinate through prefix/suffix indexing.
    /// Invalid indices panic; an in-range foreign coordinate is not detected.
    pub fn get(&self, id: TypeId) -> &TypeData {
        let index = id.index();
        if let Some(frozen) = &self.frozen {
            if index < frozen.types.len() {
                return &frozen.types[index];
            }
            &self.types[index - frozen.types.len()]
        } else {
            &self.types[index]
        }
    }

    /// Returns the entry for `id`, or `None` if the coordinate is unavailable.
    /// This bounds check does not authenticate its originating store.
    pub fn try_get(&self, id: TypeId) -> Option<&TypeData> {
        let index = id.index();
        if let Some(frozen) = &self.frozen {
            if index < frozen.types.len() {
                return frozen.types.get(index);
            }
            self.types.get(index - frozen.types.len())
        } else {
            self.types.get(index)
        }
    }

    pub fn nominal_form(&mut self, declaration: DeclarationId, kind: KindId) -> TypeId {
        if declaration == crate::core_surface::universe_declaration(telos_native_meta::UniverseKey::Any) && kind == KindId::TYPE {
            return self.any();
        }
        self.intern_with_kind(TypeData::Nominal { declaration }, kind)
    }

    pub fn nominal_type(&mut self, declaration: DeclarationId) -> TypeId {
        self.nominal_form(declaration, KindId::TYPE)
    }

    /// Returns an already-interned proper nominal type without mutating the store.
    pub fn nominal_type_id(&self, declaration: &DeclarationId) -> Option<TypeId> {
        if declaration == &crate::core_surface::universe_declaration(telos_native_meta::UniverseKey::Any) {
            return Some(self.any());
        }
        let data = TypeData::Nominal {
            declaration: declaration.clone(),
        };
        if let Some(frozen) = &self.frozen {
            if let Some(id) = frozen.find_type(&data, KindId::TYPE) {
                return Some(id);
            }
        }
        self.type_to_id
            .get_borrowed(&TypeInternKeyRef {
                data: &data,
                kind: KindId::TYPE,
            } as &dyn TypeInternLookup)
            .copied()
    }

    /// Returns an already-interned class-object type without mutating the store.
    pub(crate) fn class_object_type_id_with_allocation_budget(
        &self,
        declaration: &DeclarationId,
        allocations: &mut telos_type_meta::allocation::AllocationBudget,
    ) -> Result<Option<TypeId>, telos_type_meta::allocation::AllocationError> {
        let data = TypeData::ClassObject {
            declaration: declaration.clone_with_allocation_budget(allocations)?,
        };
        if let Some(frozen) = &self.frozen
            && let Some(id) = frozen.find_type(&data, KindId::TYPE)
        {
            return Ok(Some(id));
        }
        Ok(self
            .type_to_id
            .get_borrowed(&TypeInternKeyRef {
                data: &data,
                kind: KindId::TYPE,
            } as &dyn TypeInternLookup)
            .copied())
    }

    /// Returns an already-interned class-object type without mutating the store.
    pub fn class_object_type_id(&self, declaration: &DeclarationId) -> Option<TypeId> {
        let data = TypeData::ClassObject {
            declaration: declaration.clone(),
        };
        if let Some(frozen) = &self.frozen {
            if let Some(id) = frozen.find_type(&data, KindId::TYPE) {
                return Some(id);
            }
        }
        self.type_to_id
            .get_borrowed(&TypeInternKeyRef {
                data: &data,
                kind: KindId::TYPE,
            } as &dyn TypeInternLookup)
            .copied()
    }

    pub fn class_object_type(&mut self, declaration: DeclarationId) -> TypeId {
        self.intern_with_kind(TypeData::ClassObject { declaration }, KindId::TYPE)
    }

    /// Legacy compatibility helper for tests / callers expecting nominal type.
    pub fn nominal(&mut self, declaration: DeclarationId) -> TypeId {
        self.nominal_type(declaration)
    }

    /// Interns a heterogeneous generic/static application with checked kinding
    /// and beta-reduction for type lambdas.
    pub fn apply_static_form(&mut self, origin: TypeId, arguments: &[StaticArgument]) -> Result<TypeId, TypeApplicationError> {
        if arguments.is_empty() {
            return Ok(origin);
        }

        self.with_active_lambda_arena(|store, arena| store.apply_static_form_with_arena(arena, origin, arguments))
    }

    /// Runs one semantic operation with the store's lambda arena temporarily
    /// moved out, restoring it on every ordinary return path.
    pub(crate) fn with_active_lambda_arena<R>(&mut self, operation: impl FnOnce(&mut TypeStore, &mut TypeLambdaArena) -> R) -> R {
        let mut arena = std::mem::take(&mut self.lambda_arena);
        let result = operation(self, &mut arena);
        self.lambda_arena = arena;
        result
    }

    /// Applies a form while retaining the caller's active lambda arena through
    /// recursive beta-reduction. Callers that move the arena out of the store
    /// must use this entry point for every nested application.
    pub(crate) fn apply_static_form_with_arena(
        &mut self,
        arena: &mut TypeLambdaArena,
        origin: TypeId,
        arguments: &[StaticArgument],
    ) -> Result<TypeId, TypeApplicationError> {
        if arguments.is_empty() {
            return Ok(origin);
        }

        // If origin is a TypeLambda, perform beta-reduction directly
        if let TypeData::Lambda(lambda_id) = self.get(origin).clone() {
            let res = arena.beta_reduce_static(lambda_id, arguments, self);
            match res {
                Ok(BetaResult::Canonical(can)) => return Ok(can),
                Ok(BetaResult::ResidualLambda(res_id)) => {
                    let residual = arena.get_lambda(res_id).clone();
                    let kind = if residual.parameter_kinds.is_empty() {
                        residual.result_kind
                    } else {
                        self.arrow_kind_from_kinds(&residual.parameter_kinds, residual.result_kind)
                    };
                    return Ok(self.intern_with_kind(TypeData::Lambda(res_id), kind));
                }
                Err(BetaReductionError::TooManyArguments { expected, actual }) => {
                    return Err(TypeApplicationError::TooManyArguments {
                        supplied: actual,
                        accepted: expected,
                    });
                }
                Err(BetaReductionError::KindMismatch {
                    parameter_index,
                    expected,
                    actual,
                }) => {
                    return Err(TypeApplicationError::ArgumentKindMismatch {
                        index: parameter_index as usize,
                        expected,
                        actual,
                    });
                }
                Err(BetaReductionError::UnboundVariable { .. }) => return Err(TypeApplicationError::MalformedLambda),
                Err(BetaReductionError::Application(error)) => return Err(error),
                Err(
                    BetaReductionError::UnsupportedRecordRowArgument
                    | BetaReductionError::RecordRowFormation(_)
                    | BetaReductionError::PackFormation(_)
                    | BetaReductionError::TupleFormation(_)
                    | BetaReductionError::ExactCaseFormation(_),
                ) => {
                    return Err(TypeApplicationError::MalformedLambda);
                }
            }
        }

        let origin_kind = self.kind_of(origin);
        // Static values never inhabit class types, so class-hierarchy subtyping cannot affect a fit.
        let residual_kind = match super::fits::apply_to_arguments(self, &super::fits::NoHierarchy, origin_kind, arguments) {
            Ok(super::fits::ApplicationClassifier::Kind(k)) => k,
            // A value-typed result still forms a `Type`-kinded application term until P2 gives values their own forms.
            Ok(super::fits::ApplicationClassifier::Value(_)) => KindId::TYPE,
            Err(KindApplicationError::NotApplicable { kind }) => {
                return Err(TypeApplicationError::NotAConstructor { origin, kind });
            }
            Err(KindApplicationError::TooManyArguments { supplied, accepted }) => {
                return Err(TypeApplicationError::TooManyArguments { supplied, accepted });
            }
            Err(KindApplicationError::ArgumentKindMismatch { index, expected, actual }) => {
                return Err(TypeApplicationError::ArgumentKindMismatch { index, expected, actual });
            }
            Err(KindApplicationError::ValueNotInClassifier { index, .. }) => {
                return Err(TypeApplicationError::ArgumentKindMismatch {
                    index,
                    expected: KindId::TYPE,
                    actual: KindId::TYPE,
                });
            }
        };

        let (final_origin, final_args) = match self.get(origin).clone() {
            TypeData::Applied {
                origin: base,
                arguments: old_args,
            } => {
                let mut combined = old_args.to_vec();
                combined.extend_from_slice(arguments);
                (base, combined.into_boxed_slice())
            }
            _ => (origin, arguments.to_vec().into_boxed_slice()),
        };

        Ok(self.intern_with_kind(
            TypeData::Applied {
                origin: final_origin,
                arguments: final_args,
            },
            residual_kind,
        ))
    }

    /// Type-only compatibility wrapper for callers whose arguments are all
    /// proper/static `TypeId` terms rather than record-row terms.
    pub fn apply_type_form(&mut self, origin: TypeId, arguments: &[TypeId]) -> Result<TypeId, TypeApplicationError> {
        let arguments = arguments.iter().copied().map(StaticArgument::Term).collect::<Vec<_>>();
        self.apply_static_form(origin, &arguments)
    }

    #[allow(dead_code)]
    pub(crate) fn apply_type_form_with_arena(
        &mut self,
        arena: &mut TypeLambdaArena,
        origin: TypeId,
        arguments: &[TypeId],
    ) -> Result<TypeId, TypeApplicationError> {
        let arguments = arguments.iter().copied().map(StaticArgument::Term).collect::<Vec<_>>();
        self.apply_static_form_with_arena(arena, origin, &arguments)
    }

    /// Borrows the fixed lanes without cloning or allocating. Canonical
    /// producers validate kinds and label uniqueness before publication.
    /// Refuse malformed lane order even for legacy direct interning callers.
    /// The partition is computed once per view; no fixed-slot proof follows
    /// merely from acquiring this structural descriptor.
    pub fn tuple_shape(&self, ty: TypeId) -> Option<TupleShapeRef<'_>> {
        let data = self.try_get(ty)?;
        if !self.is_proper_type(ty) {
            return None;
        }
        match data {
            TypeData::Unit => Some(TupleShapeRef::empty()),
            TypeData::Tuple(tuple) => {
                let split = tuple
                    .elements
                    .iter()
                    .position(|element| element.label.is_some())
                    .unwrap_or(tuple.elements.len());
                let (positional_fixed, labeled_fixed) = tuple.elements.split_at(split);
                if labeled_fixed.iter().any(|element| element.label.is_none()) {
                    return None;
                }
                let never = self.never();
                if (tuple.elements.is_empty() && tuple.is_closed())
                    || [tuple.positional_remainder, tuple.labeled_remainder].contains(&AnonymousTupleRemainder::Typed(never))
                {
                    return None;
                }
                Some(TupleShapeRef {
                    positional_fixed,
                    labeled_fixed,
                    positional_tail: tuple.positional_remainder,
                    labeled_tail: tuple.labeled_remainder,
                })
            }
            _ => None,
        }
    }

    /// Interns a closed tuple from trusted, validated inputs.
    pub fn tuple(&mut self, elements: Box<[TupleTypeElement]>) -> TypeId {
        self.open_tuple(elements, AnonymousTupleRemainder::None, AnonymousTupleRemainder::None)
    }

    /// Checked closed Tuple formation for external producers.
    pub fn try_tuple(&mut self, elements: Box<[TupleTypeElement]>) -> Result<TypeId, TupleFormationError> {
        self.try_open_tuple(elements, AnonymousTupleRemainder::None, AnonymousTupleRemainder::None)
    }

    /// Interns a Tuple from trusted inputs, normalizing its remainder states.
    /// Source and imported inputs should use the fallible entry point.
    pub fn open_tuple(
        &mut self,
        elements: Box<[TupleTypeElement]>,
        positional_remainder: AnonymousTupleRemainder,
        labeled_remainder: AnonymousTupleRemainder,
    ) -> TypeId {
        self.try_open_tuple(elements, positional_remainder, labeled_remainder)
            .expect("invalid trusted tuple formation")
    }

    /// Validates the ordered fixed lanes and independently normalizes both
    /// remainder states before publishing any canonical proper type.
    pub fn try_open_tuple(
        &mut self,
        elements: Box<[TupleTypeElement]>,
        positional_remainder: AnonymousTupleRemainder,
        labeled_remainder: AnonymousTupleRemainder,
    ) -> Result<TypeId, TupleFormationError> {
        use AnonymousTupleRemainder as R;
        use TupleFormationError as E;
        u32::try_from(elements.len()).map_err(|_| E::EncodedArityOverflow)?;
        let type_count = self.type_count();
        let mut seen_labels = std::collections::HashSet::<&str>::new();
        let mut seen_labeled = false;
        for (index, elem) in elements.iter().enumerate() {
            if elem.ty.index() >= type_count {
                return Err(E::UnknownElementType { index, ty: elem.ty });
            }
            let kind = self.kind_of(elem.ty);
            if kind != KindId::TYPE {
                return Err(E::InvalidElementKind { index, ty: elem.ty, kind });
            }
            match elem.label.as_deref() {
                Some(label) => {
                    seen_labeled = true;
                    if !seen_labels.insert(label) {
                        return Err(E::DuplicateLabel(label.into()));
                    }
                }
                None if seen_labeled => return Err(E::PositionalAfterLabel { index }),
                None => {}
            }
        }

        let normalize = |lane, remainder| match remainder {
            R::Typed(ty) if ty.index() >= type_count => Err(E::UnknownTailType { lane, ty }),
            R::Typed(ty) if !self.is_proper_type(ty) => Err(E::InvalidTailKind {
                lane,
                ty,
                kind: self.kind_of(ty),
            }),
            R::Typed(ty) if ty == self.never() => Ok(R::None),
            remainder => Ok(remainder),
        };
        let positional_remainder = normalize(TupleLane::Positional, positional_remainder)?;
        let labeled_remainder = normalize(TupleLane::Labeled, labeled_remainder)?;
        if elements.is_empty() && positional_remainder == R::None && labeled_remainder == R::None {
            return Ok(self.unit());
        }
        Ok(self.intern_with_kind(
            TypeData::Tuple(TupleType {
                elements,
                positional_remainder,
                labeled_remainder,
            }),
            KindId::TYPE,
        ))
    }

    /// Interns a closed proper Pack type with full validation.
    pub fn pack(&mut self, elements: Box<[PackTypeElement]>) -> Result<TypeId, PackFormationError> {
        self.open_pack(elements, AnonymousTupleRemainder::None, AnonymousTupleRemainder::None)
    }

    /// Interns a proper Pack type with optional lane remainders and full validation.
    pub fn open_pack(
        &mut self,
        elements: Box<[PackTypeElement]>,
        positional_remainder: AnonymousTupleRemainder,
        labeled_remainder: AnonymousTupleRemainder,
    ) -> Result<TypeId, PackFormationError> {
        let mut seen_labels = std::collections::HashSet::new();
        let mut seen_labeled = false;
        for elem in elements.iter() {
            if !self.is_proper_type(elem.ty) {
                return Err(PackFormationError::ElementNotProperType {
                    ty: elem.ty,
                    kind: self.kind_of(elem.ty),
                });
            }
            if let Some(ref l) = elem.label {
                seen_labeled = true;
                if !seen_labels.insert(l.clone()) {
                    return Err(PackFormationError::DuplicateLabel(l.to_string()));
                }
            } else if seen_labeled {
                return Err(PackFormationError::ElementNotProperType {
                    ty: elem.ty,
                    kind: self.kind_of(elem.ty),
                });
            }
        }
        if let AnonymousTupleRemainder::Typed(ty) = positional_remainder {
            if !self.is_proper_type(ty) {
                return Err(PackFormationError::ElementNotProperType { ty, kind: self.kind_of(ty) });
            }
        }
        if let AnonymousTupleRemainder::Typed(ty) = labeled_remainder {
            if !self.is_proper_type(ty) {
                return Err(PackFormationError::ElementNotProperType { ty, kind: self.kind_of(ty) });
            }
        }
        Ok(self.intern_with_kind(
            TypeData::Pack(PackType {
                elements,
                positional_remainder,
                labeled_remainder,
            }),
            KindId::TYPE,
        ))
    }

    /// Interns a TypePack into the store after validation.
    pub fn type_pack(&mut self, elements: Box<[TypeId]>) -> Result<TypeId, PackFormationError> {
        ControlledPackError::separate(self.type_pack_controlled(elements, &mut DiscoveryControl::unbounded())).expect("unbounded pack formation cannot stop")
    }

    pub(crate) fn type_pack_controlled(&mut self, elements: Box<[TypeId]>, control: &mut DiscoveryControl<'_>) -> Result<TypeId, ControlledPackError> {
        control.poll()?;
        for &elem in elements.iter() {
            control.step()?;
            if !self.is_proper_type(elem) {
                return Err(PackFormationError::ElementNotProperType {
                    ty: elem,
                    kind: self.kind_of(elem),
                }
                .into());
            }
        }
        control.poll()?;
        Ok(self.intern_with_kind(TypeData::TypePack(elements), KindId::TYPE_PACK))
    }

    /// Interns a private open positional type-pack lane.
    ///
    /// This carrier has kind TypePack but is never itself a proper value type.
    /// A bottom typed remainder normalizes to the ordinary closed pack.
    pub fn open_type_pack(&mut self, fixed: Box<[TypeId]>, remainder: AnonymousTupleRemainder) -> Result<TypeId, PackFormationError> {
        for &elem in fixed.iter() {
            if !self.is_proper_type(elem) {
                return Err(PackFormationError::ElementNotProperType {
                    ty: elem,
                    kind: self.kind_of(elem),
                });
            }
        }
        let remainder = match remainder {
            AnonymousTupleRemainder::Typed(ty) if !self.is_proper_type(ty) => {
                return Err(PackFormationError::ElementNotProperType { ty, kind: self.kind_of(ty) });
            }
            AnonymousTupleRemainder::Typed(ty) if ty == self.never() => AnonymousTupleRemainder::None,
            remainder => remainder,
        };
        if remainder == AnonymousTupleRemainder::None {
            return self.type_pack(fixed);
        }
        Ok(self.intern_with_kind(TypeData::OpenTypePack { fixed, remainder }, KindId::TYPE_PACK))
    }

    /// Interns a LabeledTypePack into the store after validation.
    pub fn labeled_type_pack(&mut self, elements: Box<[LabeledTypePackElement]>) -> Result<TypeId, PackFormationError> {
        ControlledPackError::separate(self.labeled_type_pack_controlled(elements, &mut DiscoveryControl::unbounded()))
            .expect("unbounded pack formation cannot stop")
    }

    pub(crate) fn labeled_type_pack_controlled(
        &mut self,
        elements: Box<[LabeledTypePackElement]>,
        control: &mut DiscoveryControl<'_>,
    ) -> Result<TypeId, ControlledPackError> {
        control.poll()?;
        let mut seen = std::collections::HashSet::new();
        for elem in elements.iter() {
            control.step()?;
            if !seen.insert(elem.label.clone()) {
                return Err(PackFormationError::DuplicateLabel(elem.label.to_string()).into());
            }
            if !self.is_proper_type(elem.element) {
                return Err(PackFormationError::ElementNotProperType {
                    ty: elem.element,
                    kind: self.kind_of(elem.element),
                }
                .into());
            }
        }
        control.poll()?;
        Ok(self.intern_with_kind(TypeData::LabeledTypePack(elements), KindId::LABELED_TYPE_PACK))
    }

    /// Interns a private open labeled type-pack lane.
    pub fn open_labeled_type_pack(&mut self, fixed: Box<[LabeledTypePackElement]>, remainder: AnonymousTupleRemainder) -> Result<TypeId, PackFormationError> {
        let mut seen = std::collections::HashSet::new();
        for elem in fixed.iter() {
            if !seen.insert(elem.label.clone()) {
                return Err(PackFormationError::DuplicateLabel(elem.label.to_string()));
            }
            if !self.is_proper_type(elem.element) {
                return Err(PackFormationError::ElementNotProperType {
                    ty: elem.element,
                    kind: self.kind_of(elem.element),
                });
            }
        }
        let remainder = match remainder {
            AnonymousTupleRemainder::Typed(ty) if !self.is_proper_type(ty) => {
                return Err(PackFormationError::ElementNotProperType { ty, kind: self.kind_of(ty) });
            }
            AnonymousTupleRemainder::Typed(ty) if ty == self.never() => AnonymousTupleRemainder::None,
            remainder => remainder,
        };
        if remainder == AnonymousTupleRemainder::None {
            return self.labeled_type_pack(fixed);
        }
        Ok(self.intern_with_kind(TypeData::OpenLabeledTypePack { fixed, remainder }, KindId::LABELED_TYPE_PACK))
    }

    /// Interns the exact two-lane type-level pack product.
    pub fn complete_type_pack(&mut self, positionals: TypeId, labeled: TypeId) -> Result<TypeId, PackFormationError> {
        let positional_kind = self.kind_of(positionals);
        if positional_kind != KindId::TYPE_PACK {
            return Err(PackFormationError::InvalidCompletePackComponent {
                ty: positionals,
                kind: positional_kind,
            });
        }
        let labeled_kind = self.kind_of(labeled);
        if labeled_kind != KindId::LABELED_TYPE_PACK {
            return Err(PackFormationError::InvalidCompletePackComponent {
                ty: labeled,
                kind: labeled_kind,
            });
        }
        // Reassembling the two canonical lanes of one abstract complete pack
        // is a product round trip.
        if let Some(subject) = self.canonical_complete_pack_subject(positionals, labeled) {
            return Ok(subject);
        }
        Ok(self.intern_with_kind(TypeData::CompleteTypePack { positionals, labeled }, KindId::COMPLETE_TYPE_PACK))
    }

    /// Recognizes the canonical two-lane round trip of an abstract complete pack:
    /// Complete(Positionals(P), Labeled(P)) ≡ P
    pub fn canonical_complete_pack_subject(&self, positionals: TypeId, labeled: TypeId) -> Option<TypeId> {
        if self.kind_of(positionals) != KindId::TYPE_PACK || self.kind_of(labeled) != KindId::LABELED_TYPE_PACK {
            return None;
        }

        let (TypeData::TypeMemberProjection(pos), TypeData::TypeMemberProjection(lab)) = (self.get(positionals), self.get(labeled)) else {
            return None;
        };
        let positionals_selector = TypeMemberSelector::named("Positionals");
        let labeled_selector = TypeMemberSelector::named("Labeled");
        if !is_complete_pack_lane_projection(pos, &positionals_selector) || !is_complete_pack_lane_projection(lab, &labeled_selector) {
            return None;
        }

        match (&pos.subject, &lab.subject) {
            (ProjectionSubject::Type(pos_subject), ProjectionSubject::Type(lab_subject))
                if pos_subject == lab_subject && self.kind_of(*pos_subject) == KindId::COMPLETE_TYPE_PACK =>
            {
                Some(*pos_subject)
            }
            _ => None,
        }
    }

    /// Returns the positional lane of a complete pack, closed Tuple/Pack lane,
    /// or canonical pack composition without discarding open remainders.
    pub fn try_project_closed_positionals(&mut self, ty: TypeId) -> Result<TypeId, PackFormationError> {
        ControlledPackError::separate(self.try_project_closed_positionals_controlled(ty, &mut DiscoveryControl::unbounded(), 0, &mut 0))
            .expect("unbounded lane projection cannot stop")
    }

    fn try_project_closed_positionals_controlled(
        &mut self,
        ty: TypeId,
        control: &mut DiscoveryControl<'_>,
        depth: u64,
        peak: &mut u16,
    ) -> Result<TypeId, ControlledPackError> {
        control.enter(depth, peak)?;
        if self.kind_of(ty) == KindId::TYPE_PACK {
            return Ok(ty);
        }
        match self.get(ty) {
            TypeData::CompleteTypePack { positionals, .. } | TypeData::TupleFromPacks { positionals, .. } | TypeData::PackFromPacks { positionals, .. } => {
                Ok(*positionals)
            }
            TypeData::Tuple(tuple) => {
                if tuple.positional_remainder != AnonymousTupleRemainder::None {
                    return Err(PackFormationError::OpenLaneProjection { ty, lane: "positional" }.into());
                }
                let mut elements = Vec::new();
                for element in tuple.elements.iter() {
                    control.step()?;
                    if element.label.is_none() {
                        elements.push(element.ty);
                    }
                }
                self.type_pack_controlled(elements.into_boxed_slice(), control)
            }
            TypeData::Pack(pack) => {
                if pack.positional_remainder != AnonymousTupleRemainder::None {
                    return Err(PackFormationError::OpenLaneProjection { ty, lane: "positional" }.into());
                }
                let mut elements = Vec::new();
                for element in pack.elements.iter() {
                    control.step()?;
                    if element.label.is_none() {
                        elements.push(element.ty);
                    }
                }
                self.type_pack_controlled(elements.into_boxed_slice(), control)
            }
            TypeData::Unit => self.type_pack_controlled(Box::new([]), control),
            _ => Err(PackFormationError::InvalidPackProjection {
                ty,
                kind: self.kind_of(ty),
                lane: "positional",
            }
            .into()),
        }
    }

    /// Returns the positional lane of a complete pack or closed-lane Tuple-shaped type.
    ///
    /// Rejects open Tuple/Pack positional remainders instead of silently omitting them.
    pub fn project_positionals(&mut self, ty: TypeId) -> Result<TypeId, PackFormationError> {
        ControlledPackError::separate(self.project_positionals_controlled(ty, &mut DiscoveryControl::unbounded(), 0, &mut 0))
            .expect("unbounded lane projection cannot stop")
    }

    pub(crate) fn project_positionals_controlled(
        &mut self,
        ty: TypeId,
        control: &mut DiscoveryControl<'_>,
        depth: u64,
        peak: &mut u16,
    ) -> Result<TypeId, ControlledPackError> {
        match self.try_project_closed_positionals_controlled(ty, control, depth, peak) {
            Ok(pack) => Ok(pack),
            Err(ControlledPackError::Formation(PackFormationError::InvalidPackProjection { .. })) if self.kind_of(ty) == KindId::COMPLETE_TYPE_PACK => {
                control.poll()?;
                Ok(self.type_member_projection(
                    TypeLevelProjection {
                        subject: ProjectionSubject::Type(ty),
                        selector: TypeMemberSelector::named("Positionals"),
                        arguments: Box::new([]),
                        source_declaration: None,
                        viewer: None,
                    },
                    KindId::TYPE_PACK,
                ))
            }
            Err(error) => Err(error),
        }
    }

    /// Returns the labeled lane of a complete pack, closed Tuple/Pack lane,
    /// or canonical pack composition without discarding open remainders.
    pub fn try_project_closed_labeled(&mut self, ty: TypeId) -> Result<TypeId, PackFormationError> {
        ControlledPackError::separate(self.try_project_closed_labeled_controlled(ty, &mut DiscoveryControl::unbounded(), 0, &mut 0))
            .expect("unbounded lane projection cannot stop")
    }

    fn try_project_closed_labeled_controlled(
        &mut self,
        ty: TypeId,
        control: &mut DiscoveryControl<'_>,
        depth: u64,
        peak: &mut u16,
    ) -> Result<TypeId, ControlledPackError> {
        control.enter(depth, peak)?;
        if self.kind_of(ty) == KindId::LABELED_TYPE_PACK {
            return Ok(ty);
        }
        match self.get(ty) {
            TypeData::CompleteTypePack { labeled, .. } | TypeData::TupleFromPacks { labeled, .. } | TypeData::PackFromPacks { labeled, .. } => Ok(*labeled),
            TypeData::Tuple(tuple) => {
                if tuple.labeled_remainder != AnonymousTupleRemainder::None {
                    return Err(PackFormationError::OpenLaneProjection { ty, lane: "labeled" }.into());
                }
                let mut elements = Vec::new();
                for element in tuple.elements.iter() {
                    control.step()?;
                    if let Some(label) = &element.label {
                        elements.push(LabeledTypePackElement {
                            label: label.clone(),
                            element: element.ty,
                        });
                    }
                }
                self.labeled_type_pack_controlled(elements.into_boxed_slice(), control)
            }
            TypeData::Pack(pack) => {
                if pack.labeled_remainder != AnonymousTupleRemainder::None {
                    return Err(PackFormationError::OpenLaneProjection { ty, lane: "labeled" }.into());
                }
                let mut elements = Vec::new();
                for element in pack.elements.iter() {
                    control.step()?;
                    if let Some(label) = &element.label {
                        elements.push(LabeledTypePackElement {
                            label: label.clone(),
                            element: element.ty,
                        });
                    }
                }
                self.labeled_type_pack_controlled(elements.into_boxed_slice(), control)
            }
            TypeData::Unit => self.labeled_type_pack_controlled(Box::new([]), control),
            _ => Err(PackFormationError::InvalidPackProjection {
                ty,
                kind: self.kind_of(ty),
                lane: "labeled",
            }
            .into()),
        }
    }

    /// Returns the labeled lane of a complete pack or closed-lane Tuple-shaped type.
    ///
    /// Rejects open Tuple/Pack labeled remainders instead of silently omitting them.
    pub fn project_labeled(&mut self, ty: TypeId) -> Result<TypeId, PackFormationError> {
        ControlledPackError::separate(self.project_labeled_controlled(ty, &mut DiscoveryControl::unbounded(), 0, &mut 0))
            .expect("unbounded lane projection cannot stop")
    }

    pub(crate) fn project_labeled_controlled(
        &mut self,
        ty: TypeId,
        control: &mut DiscoveryControl<'_>,
        depth: u64,
        peak: &mut u16,
    ) -> Result<TypeId, ControlledPackError> {
        match self.try_project_closed_labeled_controlled(ty, control, depth, peak) {
            Ok(pack) => Ok(pack),
            Err(ControlledPackError::Formation(PackFormationError::InvalidPackProjection { .. })) if self.kind_of(ty) == KindId::COMPLETE_TYPE_PACK => {
                control.poll()?;
                Ok(self.type_member_projection(
                    TypeLevelProjection {
                        subject: ProjectionSubject::Type(ty),
                        selector: TypeMemberSelector::named("Labeled"),
                        arguments: Box::new([]),
                        source_declaration: None,
                        viewer: None,
                    },
                    KindId::LABELED_TYPE_PACK,
                ))
            }
            Err(error) => Err(error),
        }
    }

    /// Returns a complete pack only from a complete pack or Tuple-shaped type.
    /// Whether `ty` can stand as a whole-pack rest lane operand: an abstract
    /// proper type (a type parameter, `Self`, or a projection) whose lanes are
    /// unknown until instantiation. Concrete products project eagerly instead.
    pub fn is_abstract_whole_pack_operand(&self, ty: TypeId) -> bool {
        self.kind_of(ty) == KindId::TYPE
            && matches!(
                self.get(ty),
                TypeData::Parameter(_) | TypeData::SelfType(_) | TypeData::AssociatedProjection(_) | TypeData::TypeMemberProjection(_)
            )
    }

    /// Project a concrete proper Pack value contract, retaining open remainders.
    /// Abstract operands must be authenticated separately by retained evidence.
    pub fn project_proper_rest_pack(&mut self, ty: TypeId, mode: RestMode) -> Option<Result<TypeId, PackFormationError>> {
        match self.get(ty).clone() {
            TypeData::Tuple(tuple) => {
                let (pos, lab) = match mode {
                    RestMode::Positional => (true, false),
                    RestMode::Labeled => (false, true),
                    RestMode::Complete => return Some(Ok(ty)),
                    RestMode::None => return None,
                };
                Some(Ok(self.open_tuple(
                    tuple
                        .elements
                        .iter()
                        .filter(|element| if element.label.is_none() { pos } else { lab })
                        .cloned()
                        .collect(),
                    if pos { tuple.positional_remainder } else { AnonymousTupleRemainder::None },
                    if lab { tuple.labeled_remainder } else { AnonymousTupleRemainder::None },
                )))
            }
            TypeData::Pack(pack) => {
                let (pos, lab) = match mode {
                    RestMode::Positional => (true, false),
                    RestMode::Labeled => (false, true),
                    RestMode::Complete => return Some(Ok(ty)),
                    RestMode::None => return None,
                };
                Some(
                    self.open_pack(
                        pack.elements
                            .iter()
                            .filter(|element| if element.label.is_none() { pos } else { lab })
                            .cloned()
                            .collect(),
                        if pos { pack.positional_remainder } else { AnonymousTupleRemainder::None },
                        if lab { pack.labeled_remainder } else { AnonymousTupleRemainder::None },
                    ),
                )
            }
            _ => None,
        }
    }

    /// Whether a rest lane contract holds a proper Tuple/Pack-typed term rather than
    /// a projected lane (see [`Self::is_abstract_whole_pack_operand`]).
    pub fn is_whole_pack_lane(&self, lane: TypeId) -> bool {
        self.kind_of(lane) == KindId::TYPE
    }

    /// Representation screening for structural whole-lane contracts. A
    /// concrete operand must be a proper Tuple or Pack, not merely any proper type.
    /// Abstract operands still require their declaration-owned bounds
    /// and a proven relation at the eventual admission boundary.
    pub fn is_structural_rest_lane_operand(&self, ty: TypeId) -> bool {
        matches!(
            self.get(ty),
            TypeData::Tuple(_) | TypeData::TupleFromPacks { .. } | TypeData::Pack(_) | TypeData::PackFromPacks { .. }
        ) || self.is_abstract_whole_pack_operand(ty)
    }

    pub fn project_complete(&mut self, ty: TypeId) -> Result<TypeId, PackFormationError> {
        ControlledPackError::separate(self.project_complete_controlled(ty, &mut DiscoveryControl::unbounded(), 0, &mut 0))
            .expect("unbounded complete projection cannot stop")
    }

    pub(crate) fn project_complete_controlled(
        &mut self,
        ty: TypeId,
        control: &mut DiscoveryControl<'_>,
        depth: u64,
        peak: &mut u16,
    ) -> Result<TypeId, ControlledPackError> {
        control.enter(depth, peak)?;
        if self.kind_of(ty) == KindId::COMPLETE_TYPE_PACK {
            return Ok(ty);
        }
        match self.get(ty) {
            TypeData::Tuple(_) | TypeData::TupleFromPacks { .. } | TypeData::Pack(_) | TypeData::PackFromPacks { .. } | TypeData::Unit => {
                let positionals = self.try_project_closed_positionals_controlled(ty, control, depth + 1, peak)?;
                let labeled = self.try_project_closed_labeled_controlled(ty, control, depth + 1, peak)?;
                control.poll()?;
                Ok(self.complete_type_pack(positionals, labeled)?)
            }
            _ => Err(PackFormationError::InvalidPackProjection {
                ty,
                kind: self.kind_of(ty),
                lane: "complete",
            }
            .into()),
        }
    }

    /// Canonically composes positional pack contributions into one flat term.
    pub fn type_pack_concat(&mut self, segments: &[TypeId]) -> Result<TypeId, PackFormationError> {
        ControlledPackError::separate(self.type_pack_concat_controlled(segments, &mut DiscoveryControl::unbounded(), 0, &mut 0))
            .expect("unbounded pack composition cannot stop")
    }

    pub(crate) fn type_pack_concat_controlled(
        &mut self,
        segments: &[TypeId],
        control: &mut DiscoveryControl<'_>,
        depth: u64,
        peak: &mut u16,
    ) -> Result<TypeId, ControlledPackError> {
        control.enter(depth, peak)?;
        let mut flattened = Vec::new();
        for &segment in segments {
            self.collect_type_pack_concat_segments(segment, &mut flattened, control, depth + 1, peak)?;
        }
        let mut normalized = Vec::new();
        let mut concrete = Vec::new();
        for segment in flattened {
            control.step()?;
            match self.get(segment) {
                TypeData::TypePack(elements) => {
                    for &element in elements.iter() {
                        control.step()?;
                        concrete.push(element);
                    }
                }
                _ => {
                    if !concrete.is_empty() {
                        normalized.push(self.type_pack_controlled(std::mem::take(&mut concrete).into_boxed_slice(), control)?);
                    }
                    normalized.push(segment);
                }
            }
        }
        if !concrete.is_empty() {
            normalized.push(self.type_pack_controlled(concrete.into_boxed_slice(), control)?);
        }
        control.poll()?;
        match normalized.len() {
            0 => self.type_pack_controlled(Box::new([]), control),
            1 => Ok(normalized[0]),
            _ => Ok(self.intern_with_kind(TypeData::TypePackConcat(normalized.into_boxed_slice()), KindId::TYPE_PACK)),
        }
    }

    fn collect_type_pack_concat_segments(
        &self,
        segment: TypeId,
        output: &mut Vec<TypeId>,
        control: &mut DiscoveryControl<'_>,
        depth: u64,
        peak: &mut u16,
    ) -> Result<(), ControlledPackError> {
        control.enter(depth, peak)?;
        let kind = self.kind_of(segment);
        if kind != KindId::TYPE_PACK {
            return Err(PackFormationError::InvalidPackConcatComponent {
                ty: segment,
                kind,
                expected: KindId::TYPE_PACK,
            }
            .into());
        }
        match self.get(segment) {
            TypeData::TypePackConcat(children) => {
                for &child in children.iter() {
                    self.collect_type_pack_concat_segments(child, output, control, depth + 1, peak)?;
                }
            }
            TypeData::TypePack(elements) if elements.is_empty() => {}
            _ => output.push(segment),
        }
        Ok(())
    }

    /// Canonically composes labeled pack contributions while preserving unresolved overlap.
    pub fn labeled_type_pack_concat(&mut self, segments: &[TypeId]) -> Result<TypeId, PackFormationError> {
        ControlledPackError::separate(self.labeled_type_pack_concat_controlled(segments, &mut DiscoveryControl::unbounded(), 0, &mut 0))
            .expect("unbounded pack composition cannot stop")
    }

    pub(crate) fn labeled_type_pack_concat_controlled(
        &mut self,
        segments: &[TypeId],
        control: &mut DiscoveryControl<'_>,
        depth: u64,
        peak: &mut u16,
    ) -> Result<TypeId, ControlledPackError> {
        control.enter(depth, peak)?;
        let mut flattened = Vec::new();
        for &segment in segments {
            self.collect_labeled_type_pack_concat_segments(segment, &mut flattened, control, depth + 1, peak)?;
        }
        let mut normalized = Vec::new();
        let mut concrete = Vec::new();
        let mut labels = std::collections::HashSet::new();
        for segment in flattened {
            control.step()?;
            match self.get(segment) {
                TypeData::LabeledTypePack(elements) => {
                    for element in elements.iter() {
                        control.step()?;
                        if !labels.insert(element.label.clone()) {
                            return Err(PackFormationError::DuplicateLabel(element.label.to_string()).into());
                        }
                        concrete.push(element.clone());
                    }
                }
                _ => {
                    if !concrete.is_empty() {
                        normalized.push(self.labeled_type_pack_controlled(std::mem::take(&mut concrete).into_boxed_slice(), control)?);
                    }
                    normalized.push(segment);
                }
            }
        }
        if !concrete.is_empty() {
            normalized.push(self.labeled_type_pack_controlled(concrete.into_boxed_slice(), control)?);
        }
        control.poll()?;
        match normalized.len() {
            0 => self.labeled_type_pack_controlled(Box::new([]), control),
            1 => Ok(normalized[0]),
            _ => Ok(self.intern_with_kind(TypeData::LabeledTypePackConcat(normalized.into_boxed_slice()), KindId::LABELED_TYPE_PACK)),
        }
    }

    fn collect_labeled_type_pack_concat_segments(
        &self,
        segment: TypeId,
        output: &mut Vec<TypeId>,
        control: &mut DiscoveryControl<'_>,
        depth: u64,
        peak: &mut u16,
    ) -> Result<(), ControlledPackError> {
        control.enter(depth, peak)?;
        let kind = self.kind_of(segment);
        if kind != KindId::LABELED_TYPE_PACK {
            return Err(PackFormationError::InvalidPackConcatComponent {
                ty: segment,
                kind,
                expected: KindId::LABELED_TYPE_PACK,
            }
            .into());
        }
        match self.get(segment) {
            TypeData::LabeledTypePackConcat(children) => {
                for &child in children.iter() {
                    self.collect_labeled_type_pack_concat_segments(child, output, control, depth + 1, peak)?;
                }
            }
            TypeData::LabeledTypePack(elements) if elements.is_empty() => {}
            _ => output.push(segment),
        }
        Ok(())
    }

    /// Interns a tuple formed from symbolic positional and labeled packs.
    pub fn tuple_from_packs(&mut self, positionals: TypeId, labeled: TypeId) -> Result<TypeId, PackFormationError> {
        let pos_kind = self.kind_of(positionals);
        if pos_kind != KindId::TYPE_PACK {
            return Err(PackFormationError::InvalidTuplePackComponent {
                ty: positionals,
                kind: pos_kind,
            });
        }
        let lab_kind = self.kind_of(labeled);
        if lab_kind != KindId::LABELED_TYPE_PACK {
            return Err(PackFormationError::InvalidTuplePackComponent { ty: labeled, kind: lab_kind });
        }

        let pos_data = self.get(positionals).clone();
        let lab_data = self.get(labeled).clone();
        let positional_lane = match pos_data {
            TypeData::TypePack(fixed) => Some((fixed, AnonymousTupleRemainder::None)),
            TypeData::OpenTypePack { fixed, remainder } => Some((fixed, remainder)),
            _ => None,
        };
        let labeled_lane = match lab_data {
            TypeData::LabeledTypePack(fixed) => Some((fixed, AnonymousTupleRemainder::None)),
            TypeData::OpenLabeledTypePack { fixed, remainder } => Some((fixed, remainder)),
            _ => None,
        };
        if let (Some((pos_elems, positional_remainder)), Some((lab_elems, labeled_remainder))) = (positional_lane, labeled_lane) {
            let mut elements = Vec::with_capacity(pos_elems.len() + lab_elems.len());
            for &elem in pos_elems.iter() {
                elements.push(TupleTypeElement::unlabeled(elem));
            }
            for elem in lab_elems.iter() {
                elements.push(TupleTypeElement::labeled(elem.label.clone(), elem.element));
            }
            return self
                .try_open_tuple(elements.into_boxed_slice(), positional_remainder, labeled_remainder)
                .map_err(|error| match error {
                    TupleFormationError::DuplicateLabel(label) => PackFormationError::DuplicateLabel(label.to_string()),
                    _ => PackFormationError::InvalidTuplePackComponent {
                        ty: positionals,
                        kind: KindId::TYPE_PACK,
                    },
                });
        }

        Ok(self.intern_with_kind(TypeData::TupleFromPacks { positionals, labeled }, KindId::TYPE))
    }

    /// Interns a proper Pack type formed from symbolic positional and labeled packs.
    ///
    /// If both lanes are concrete, normalizes directly into `TypeData::Pack(PackType)`.
    /// Note that unlike `TupleFromPacks`, which collapses `() + {}` to `Unit`, empty Pack
    /// normalizes to empty `TypeData::Pack(PackType)` (never `Unit` or `EmptyRecord`).
    pub fn pack_from_packs(&mut self, positionals: TypeId, labeled: TypeId) -> Result<TypeId, PackFormationError> {
        let pos_kind = self.kind_of(positionals);
        if pos_kind != KindId::TYPE_PACK {
            return Err(PackFormationError::InvalidTuplePackComponent {
                ty: positionals,
                kind: pos_kind,
            });
        }
        let lab_kind = self.kind_of(labeled);
        if lab_kind != KindId::LABELED_TYPE_PACK {
            return Err(PackFormationError::InvalidTuplePackComponent { ty: labeled, kind: lab_kind });
        }

        let pos_data = self.get(positionals).clone();
        let lab_data = self.get(labeled).clone();
        if let (TypeData::TypePack(pos_elems), TypeData::LabeledTypePack(lab_elems)) = (pos_data, lab_data) {
            let mut elements = Vec::with_capacity(pos_elems.len() + lab_elems.len());
            for &elem in pos_elems.iter() {
                elements.push(PackTypeElement::unlabeled(elem));
            }
            for elem in lab_elems.iter() {
                elements.push(PackTypeElement::labeled(elem.label.clone(), elem.element));
            }
            return self.pack(elements.into_boxed_slice());
        }

        Ok(self.intern_with_kind(TypeData::PackFromPacks { positionals, labeled }, KindId::TYPE))
    }

    /// Interns a callable type formed from symbolic positional and labeled packs and a return type.
    pub fn callable_from_packs(&mut self, positionals: TypeId, labeled: TypeId, return_type: TypeId) -> Result<TypeId, PackFormationError> {
        let pos_kind = self.kind_of(positionals);
        if pos_kind != KindId::TYPE_PACK {
            return Err(PackFormationError::InvalidCallablePackComponent {
                ty: positionals,
                kind: pos_kind,
            });
        }
        let lab_kind = self.kind_of(labeled);
        if lab_kind != KindId::LABELED_TYPE_PACK {
            return Err(PackFormationError::InvalidCallablePackComponent { ty: labeled, kind: lab_kind });
        }
        let ret_kind = self.kind_of(return_type);
        if ret_kind != KindId::TYPE {
            return Err(PackFormationError::InvalidCallablePackComponent {
                ty: return_type,
                kind: ret_kind,
            });
        }

        let pos_data = self.get(positionals).clone();
        let lab_data = self.get(labeled).clone();
        if let (TypeData::TypePack(pos_elems), TypeData::LabeledTypePack(lab_elems)) = (pos_data, lab_data) {
            let mut parameters = Vec::with_capacity(pos_elems.len() + lab_elems.len());
            for &elem in pos_elems.iter() {
                parameters.push(CallableParameterType::new(elem));
            }
            for elem in lab_elems.iter() {
                parameters.push(CallableParameterType::new(elem.element).with_label(elem.label.clone()));
            }
            return Ok(self.callable(CallableType {
                parameters: parameters.into_boxed_slice(),
                return_type,
            }));
        }

        Ok(self.intern_with_kind(
            TypeData::CallableFromPacks {
                positionals,
                labeled,
                return_type,
            },
            KindId::TYPE,
        ))
    }

    /// Synthesizes the canonical `FieldKey = Symbol | String | Int | Bool` union.
    pub fn field_key_type(&mut self, declarations: &crate::declarations::DeclarationTypeTable) -> TypeId {
        let core = crate::core_surface::CoreDeclarationIds::default();
        let sym = declarations.form(&core.symbol).unwrap_or_else(|| self.nominal_type(core.symbol.clone()));
        let str = declarations.form(&core.string).unwrap_or_else(|| self.nominal_type(core.string.clone()));
        let int = declarations.form(&core.int).unwrap_or_else(|| self.nominal_type(core.int.clone()));
        let bool = declarations.form(&core.bool_).unwrap_or_else(|| self.nominal_type(core.bool_.clone()));
        self.union(&[sym, str, int, bool])
    }

    /// Synthesizes `FieldKey` using nominal universe declarations without requiring a declaration table.
    pub fn field_key_type_from_core(&mut self) -> TypeId {
        let core = crate::core_surface::CoreDeclarationIds::default();
        let sym = self.nominal_type(core.symbol);
        let str = self.nominal_type(core.string);
        let int = self.nominal_type(core.int);
        let bool = self.nominal_type(core.bool_);
        self.union(&[sym, str, int, bool])
    }

    /// Interns a record row into the store.
    pub fn record_row_checked(&mut self, fields: Vec<RecordRowField>, tail: RecordRowTail) -> Result<RecordRowId, crate::types::row::RecordRowFormationError> {
        for field in &fields {
            if !self.is_proper_type(field.ty) {
                return Err(crate::types::row::RecordRowFormationError::FieldNotProperType {
                    field: field.key.clone(),
                    ty: field.ty,
                });
            }
        }

        match tail {
            RecordRowTail::Closed => {}
            RecordRowTail::Anonymous(AnonymousRecordRemainder::Unconstrained { key_type }) => {
                if !self.is_proper_type(key_type) {
                    return Err(crate::types::row::RecordRowFormationError::TailKeyDomainInvalid(key_type));
                }
            }
            RecordRowTail::Anonymous(AnonymousRecordRemainder::Typed { key_type, value_type }) => {
                if !self.is_proper_type(key_type) {
                    return Err(crate::types::row::RecordRowFormationError::TailKeyDomainInvalid(key_type));
                }
                if !self.is_proper_type(value_type) {
                    return Err(crate::types::row::RecordRowFormationError::TailValueNotProperType(value_type));
                }
            }
            RecordRowTail::Parameter(parameter) => {
                let Some(data) = self.try_type_parameter(parameter) else {
                    return Err(crate::types::row::RecordRowFormationError::TailParameterMissing(parameter));
                };
                if data.kind != KindId::RECORD_ROW {
                    return Err(crate::types::row::RecordRowFormationError::TailParameterWrongKind { parameter, actual: data.kind });
                }
            }
            RecordRowTail::Projection(_) => {}
        }

        let row = RecordRowData::new_with_tail(fields, tail)
            .map_err(|crate::types::row::DuplicateFieldError(field)| crate::types::row::RecordRowFormationError::DuplicateField(field))?;
        Ok(self.intern_record_row(row))
    }

    pub fn record_row_type_checked(&mut self, fields: Vec<RecordRowField>, tail: RecordRowTail) -> Result<TypeId, crate::types::row::RecordRowFormationError> {
        let row = self.record_row_checked(fields, tail)?;
        Ok(self.record_type(row))
    }

    pub(crate) fn intern_record_row(&mut self, data: RecordRowData) -> RecordRowId {
        if let Some(frozen) = &self.frozen {
            if let Some(id) = frozen.find_row(&data) {
                return id;
            }
        }
        if let Some(&id) = self.row_interner.get(&data) {
            return id;
        }
        let frozen_len = self.frozen.as_ref().map_or(0, |f| f.row_arena.len());
        let id = RecordRowId((frozen_len + self.row_arena.len()) as u32);
        self.row_arena.push_back(data.clone());
        self.row_interner.insert(data, id);
        self.record_post_fork_mutation(TypeStoreMutationCategory::Row);
        id
    }

    /// Accesses a record row by its ID.
    #[inline]
    pub fn record_row(&self, id: RecordRowId) -> &RecordRowData {
        let index = id.index();
        if let Some(frozen) = &self.frozen {
            if index < frozen.row_arena.len() {
                return &frozen.row_arena[index];
            }
            &self.row_arena[index - frozen.row_arena.len()]
        } else {
            &self.row_arena[index]
        }
    }

    /// Looks up an already-interned record row.
    pub fn find_record_row(&self, data: &RecordRowData) -> Option<RecordRowId> {
        if let Some(frozen) = &self.frozen {
            if let Some(id) = frozen.find_row(data) {
                return Some(id);
            }
        }
        self.row_interner.get(data).copied()
    }

    /// Returns the number of interned record rows.
    #[inline]
    pub fn record_row_count(&self) -> usize {
        let frozen_len = self.frozen.as_ref().map_or(0, |f| f.row_arena.len());
        frozen_len + self.row_arena.len()
    }

    /// Interns a record type backed by a canonical closed row.
    pub fn record(&mut self, fields: Box<[RecordRowField]>) -> TypeId {
        self.record_row_type_checked(fields.into_vec(), RecordRowTail::Closed)
            .expect("internal closed Record construction must satisfy canonical row invariants")
    }

    /// Interns a record type from an already-interned row.
    pub(crate) fn record_type(&mut self, row_id: RecordRowId) -> TypeId {
        self.intern_with_kind(TypeData::Record(row_id), KindId::TYPE)
    }

    /// Interns a canonical structural surface row.
    pub fn intern_surface_row(&mut self, data: SurfaceRowData) -> SurfaceRowId {
        if let Some(frozen) = &self.frozen {
            if let Some(id) = frozen.find_surface_row(&data) {
                return id;
            }
        }
        if let Some(&id) = self.surface_row_interner.get(&data) {
            return id;
        }
        let frozen_len = self.frozen.as_ref().map_or(0, |f| f.surface_row_arena.len());
        let id = SurfaceRowId((frozen_len + self.surface_row_arena.len()) as u32);
        self.surface_row_arena.push_back(data.clone());
        self.surface_row_interner.insert(data, id);
        self.record_post_fork_mutation(TypeStoreMutationCategory::SurfaceRow);
        id
    }

    /// Accesses a structural surface row by its ID.
    #[inline]
    pub fn surface_row(&self, id: SurfaceRowId) -> &SurfaceRowData {
        let index = id.index();
        if let Some(frozen) = &self.frozen {
            if index < frozen.surface_row_arena.len() {
                return &frozen.surface_row_arena[index];
            }
            &self.surface_row_arena[index - frozen.surface_row_arena.len()]
        } else {
            &self.surface_row_arena[index]
        }
    }

    /// Interns a structural protocol/surface proper type (`protocol { ... }`).
    pub fn surface(&mut self, row: SurfaceRowData) -> TypeId {
        let row_id = self.intern_surface_row(row);
        self.surface_from_row(row_id)
    }

    /// Interns a structural protocol/surface proper type from an already-interned row.
    pub fn surface_from_row(&mut self, row_id: SurfaceRowId) -> TypeId {
        self.intern_with_kind(TypeData::Surface(row_id), KindId::TYPE)
    }

    /// Interns a bare selector row of kind `KindId::SELECTOR_ROW`.
    pub fn surface_row_type(&mut self, row_id: SurfaceRowId) -> TypeId {
        self.intern_with_kind(TypeData::SurfaceRow(row_id), KindId::SELECTOR_ROW)
    }

    /// Interns a mu-recursive structural surface type (`KindId::TYPE`).
    pub fn recursive_surface(&mut self, row_id: SurfaceRowId) -> TypeId {
        self.intern_with_kind(TypeData::RecursiveSurface(row_id), KindId::TYPE)
    }

    /// Interns a recursive self-reference binder (`KindId::TYPE`).
    pub fn surface_self(&mut self, binder: u32) -> TypeId {
        self.intern_with_kind(TypeData::SurfaceSelf(binder), KindId::TYPE)
    }

    /// Transforms all signature types and tails in `row_id`, splicing a resolved `SurfaceRow`/`Surface` tail.
    pub(crate) fn map_surface_row<E>(
        &mut self,
        row_id: SurfaceRowId,
        mut map_ty: impl FnMut(&mut Self, TypeId) -> Result<TypeId, E>,
        mut map_tail_param: impl FnMut(&mut Self, TypeParameterId) -> Result<SurfaceRowTail, E>,
    ) -> Result<SurfaceRowId, E> {
        let row = self.surface_row(row_id).clone();
        let mut entries = Vec::with_capacity(row.entries.len());
        for entry in row.entries.iter() {
            let mut arms = Vec::with_capacity(entry.arms.len());
            for arm in entry.arms.iter() {
                arms.push(SurfaceRouteArm {
                    signature: map_ty(self, arm.signature)?,
                    is_final: arm.is_final,
                    routable: arm.routable,
                });
            }
            entries.push(SurfaceRowEntry {
                selector: entry.selector.clone(),
                optional: entry.optional,
                arms: arms.into_boxed_slice(),
            });
        }
        let mut rest_entries = Vec::with_capacity(row.rest_entries.len());
        for rest in row.rest_entries.iter() {
            let mut arms = Vec::with_capacity(rest.arms.len());
            for arm in rest.arms.iter() {
                arms.push(SurfaceRouteArm {
                    signature: map_ty(self, arm.signature)?,
                    is_final: arm.is_final,
                    routable: arm.routable,
                });
            }
            rest_entries.push(SurfaceRestEntry {
                domain: rest.domain.clone(),
                optional: rest.optional,
                arms: arms.into_boxed_slice(),
            });
        }
        let mut tail = match row.tail {
            SurfaceRowTail::Closed => SurfaceRowTail::Closed,
            SurfaceRowTail::Open => SurfaceRowTail::Open,
            SurfaceRowTail::Parameter(p) => map_tail_param(self, p)?,
            SurfaceRowTail::Projection(ty) => SurfaceRowTail::Projection(map_ty(self, ty)?),
        };
        if let SurfaceRowTail::Projection(tail_ty) = tail {
            if let TypeData::SurfaceRow(tail_row_id) | TypeData::Surface(tail_row_id) = *self.get(tail_ty) {
                let tail_row = self.surface_row(tail_row_id).clone();
                for tail_entry in tail_row.entries.iter() {
                    if !entries.iter().any(|existing| existing.selector == tail_entry.selector) {
                        entries.push(tail_entry.clone());
                    }
                }
                for tail_rest in tail_row.rest_entries.iter() {
                    rest_entries.push(tail_rest.clone());
                }
                tail = tail_row.tail;
            }
        }
        Ok(match SurfaceRowData::new(entries, rest_entries, tail) {
            Ok(canonical) => self.intern_surface_row(canonical),
            Err(_) => row_id,
        })
    }

    /// Interns a callable type.
    pub fn callable(&mut self, callable: CallableType) -> TypeId {
        for param in callable.parameters.iter() {
            debug_assert!(self.is_proper_type(param.ty), "callable parameter must be a proper type");
        }
        debug_assert!(self.is_proper_type(callable.return_type), "callable return type must be a proper type");
        self.intern_with_kind(TypeData::Callable(callable), KindId::TYPE)
    }

    /// Interns a structural associated family type.
    pub fn family_type(&mut self, members: impl IntoIterator<Item = FamilyMemberType>) -> Result<TypeId, FamilyTypeError> {
        let member_vec: Vec<FamilyMemberType> = members.into_iter().collect();
        for member in &member_vec {
            if member.member_kind == FamilyMemberTypeKind::Callable && !matches!(self.get(member.ty), TypeData::Callable(_)) {
                return Err(FamilyTypeError::CallableMemberNotCallable {
                    operation: member.operation.clone(),
                    ty: member.ty,
                });
            }
        }

        let mut sorted_members = member_vec;
        sorted_members.sort_by(|a, b| a.operation.cmp(&b.operation));

        let mut deduped: Vec<FamilyMemberType> = Vec::with_capacity(sorted_members.len());
        for member in sorted_members {
            if let Some(last) = deduped.last() {
                if last.operation == member.operation {
                    if last == &member {
                        continue;
                    } else {
                        return Err(FamilyTypeError::DuplicateOperationShape { operation: member.operation });
                    }
                }
            }
            deduped.push(member);
        }

        let family = FamilyType::new(deduped.into_boxed_slice());
        let family_id = self.intern_family_data(family);
        Ok(self.intern_with_kind(TypeData::Family(family_id), KindId::TYPE))
    }

    /// Interns a fully validated family node without also allocating its
    /// TypeData::Family wrapper. Artifact relocation needs the compact family
    /// identity before it imports the corresponding type node.
    pub(crate) fn intern_family_data(&mut self, family: FamilyType) -> FamilyTypeId {
        if let Some(frozen) = &self.frozen {
            if let Some(id) = frozen.find_family(&family) {
                return id;
            }
        }
        if let Some(&id) = self.family_interner.get(&family) {
            return id;
        }
        let frozen_len = self.frozen.as_ref().map_or(0, |f| f.family_arena.len());
        let id = FamilyTypeId::new((frozen_len + self.family_arena.len()) as u32);
        self.family_arena.push_back(family.clone());
        self.family_interner.insert(family, id);
        self.record_post_fork_mutation(TypeStoreMutationCategory::Family);
        id
    }

    #[inline]
    pub fn get_family(&self, id: FamilyTypeId) -> &FamilyType {
        let index = id.index();
        if let Some(frozen) = &self.frozen {
            if index < frozen.family_arena.len() {
                return &frozen.family_arena[index];
            }
            &self.family_arena[index - frozen.family_arena.len()]
        } else {
            &self.family_arena[index]
        }
    }

    pub fn family_count(&self) -> usize {
        let frozen_len = self.frozen.as_ref().map_or(0, |f| f.family_arena.len());
        frozen_len + self.family_arena.len()
    }

    /// Interns a `List<T>` applied type.
    pub fn list_of(&mut self, list_form: TypeId, element: TypeId) -> Result<TypeId, TypeApplicationError> {
        self.apply_type_form(list_form, &[element])
    }

    /// Interns an `Array<T>` applied type.
    pub fn array_of(&mut self, array_form: TypeId, element: TypeId) -> Result<TypeId, TypeApplicationError> {
        self.apply_type_form(array_form, &[element])
    }

    /// Interns a `Map<K, V>` applied type.
    pub fn map_of(&mut self, map_form: TypeId, key: TypeId, value: TypeId) -> Result<TypeId, TypeApplicationError> {
        self.apply_type_form(map_form, &[key, value])
    }

    /// Interns a `Set<T>` applied type.
    pub fn set_of(&mut self, set_form: TypeId, element: TypeId) -> Result<TypeId, TypeApplicationError> {
        self.apply_type_form(set_form, &[element])
    }

    /// Normalizes and interns a union type.
    ///
    /// Rules:
    /// 1. Flatten nested unions.
    /// 2. Remove duplicates.
    /// 3. Remove `Never` when other members exist.
    /// 4. Sort into a store-local canonical order by TypeId. This order is not
    ///    a persistent semantic identity.
    /// 5. Zero members -> `Never`.
    /// 6. One member -> member TypeId.
    pub fn union(&mut self, members: &[TypeId]) -> TypeId {
        for &m in members {
            debug_assert!(self.is_proper_type(m), "union member must be a proper type");
        }
        let mut flattened = Vec::new();
        self.collect_union_members(members, &mut flattened);

        // Deduplicate and sort
        flattened.sort_unstable_by_key(|t| t.0);
        flattened.dedup();

        // Any absorbs all proper types in a union: Any | T -> Any (T0203)
        if flattened.iter().any(|&t| t == self.any()) {
            return self.any();
        }

        // Remove Never if other types present
        if flattened.len() > 1 {
            flattened.retain(|&t| t != self.never());
        }

        match flattened.len() {
            0 => self.never(),
            1 => flattened[0],
            _ => self.intern_with_kind(TypeData::Union(flattened.into_boxed_slice()), KindId::TYPE),
        }
    }

    fn collect_union_members(&self, members: &[TypeId], out: &mut Vec<TypeId>) {
        for &m in members {
            match self.get(m) {
                TypeData::Union(nested) => self.collect_union_members(nested, out),
                _ => out.push(m),
            }
        }
    }

    /// Normalizes and interns a semantic intersection representation.
    ///
    /// This deliberately does not decide arbitrary disjointness or hierarchy
    /// absorption. Those facts require relation authority and a bounded query.
    /// The store performs only representation-exact laws: nested intersections
    /// flatten, duplicates disappear, Any is identity, Never is absorbing, and
    /// zero/one-member products collapse.
    pub fn intersection(&mut self, members: &[TypeId]) -> TypeId {
        for &member in members {
            debug_assert!(self.is_proper_type(member), "intersection member must be a proper type");
        }
        let mut flattened = Vec::new();
        self.collect_intersection_members(members, &mut flattened);
        flattened.sort_unstable_by_key(|ty| ty.0);
        flattened.dedup();

        if flattened.iter().any(|&ty| ty == self.never()) {
            return self.never();
        }
        flattened.retain(|&ty| ty != self.any());

        match flattened.len() {
            0 => self.any(),
            1 => flattened[0],
            _ => self.intern_with_kind(TypeData::Intersection(flattened.into_boxed_slice()), KindId::TYPE),
        }
    }

    fn collect_intersection_members(&self, members: &[TypeId], out: &mut Vec<TypeId>) {
        for &member in members {
            match self.get(member) {
                TypeData::Intersection(nested) => self.collect_intersection_members(nested, out),
                _ => out.push(member),
            }
        }
    }

    /// Formats a canonical TypeId into human-readable type syntax.
    pub fn format_type(&self, ty: TypeId) -> String {
        match self.get(ty) {
            TypeData::Never => "Never".to_string(),
            TypeData::Unit => "Unit".to_string(),
            TypeData::Any => "Any".to_string(),
            TypeData::TypeForm(kind) => {
                if *kind == KindId::TYPE {
                    "Type".to_string()
                } else {
                    format!("TypeForm<{}>", self.format_kind(*kind))
                }
            }
            TypeData::BoundType(level) => format!("BoundType({level})"),
            TypeData::ConstInt(value) => format!("{value}#const"),
            TypeData::StaticData(term) => format!("StaticData({:?}, {:?})", term.domain, term.constructor),
            TypeData::Exact(value) => format!("exact({})", self.format_value(*value)),
            TypeData::Existential { trait_ref, associated } => {
                let mut text = format!("any {}", trait_ref.declaration.name);
                if !trait_ref.arguments.is_empty() || !associated.is_empty() {
                    let mut parts = trait_ref.arguments.iter().map(|argument| self.format_type(*argument)).collect::<Vec<_>>();
                    parts.extend(
                        associated
                            .iter()
                            .map(|(requirement, ty)| format!("#{}={}", requirement.index, self.format_type(*ty))),
                    );
                    text.push('<');
                    text.push_str(&parts.join(", "));
                    text.push('>');
                }
                text
            }
            TypeData::ClassObject { declaration } => format!("class {}", declaration.name),
            TypeData::Nominal { declaration } => declaration.name.to_string(),
            TypeData::StaticDomainForm { domain } => format!("StaticDomain({domain:?})"),
            TypeData::Applied { origin, arguments } => {
                let orig_str = self.format_type(*origin);
                let args_str = arguments
                    .iter()
                    .map(|argument| match argument {
                        StaticArgument::Term(argument) => self.format_type(*argument),
                        StaticArgument::RecordRow(row) => format!("{row:?}"),
                        StaticArgument::DynamicType => "Dynamic".to_string(),
                        StaticArgument::Value(value) => self.format_value(*value),
                    })
                    .collect::<Vec<_>>()
                    .join(", ");
                format!("{orig_str}<{args_str}>")
            }
            TypeData::StaticApplication { definition, arguments, .. } => format!(
                "{}<{}>",
                definition.name,
                arguments
                    .iter()
                    .map(|argument| match argument {
                        StaticArgument::Term(ty) => self.format_type(*ty),
                        StaticArgument::RecordRow(row) => format!("{row:?}"),
                        StaticArgument::DynamicType => "Dynamic".to_string(),
                        StaticArgument::Value(value) => self.format_value(*value),
                    })
                    .collect::<Vec<_>>()
                    .join(", ")
            ),
            TypeData::Union(types) => types.iter().map(|&t| self.format_type(t)).collect::<Vec<_>>().join(" | "),
            TypeData::Intersection(types) => types.iter().map(|&t| self.format_type(t)).collect::<Vec<_>>().join(" & "),
            TypeData::Tuple(tuple) => {
                let mut parts = Vec::new();
                for elem in tuple.elements.iter() {
                    let t_str = self.format_type(elem.ty);
                    if let Some(ref l) = elem.label {
                        parts.push(format!("{l}: {t_str}"));
                    } else {
                        parts.push(t_str);
                    }
                }
                match tuple.positional_remainder {
                    AnonymousTupleRemainder::None => {}
                    AnonymousTupleRemainder::Unconstrained => parts.push("*:".to_string()),
                    AnonymousTupleRemainder::Typed(t) => parts.push(format!("*: {}", self.format_type(t))),
                }
                match tuple.labeled_remainder {
                    AnonymousTupleRemainder::None => {}
                    AnonymousTupleRemainder::Unconstrained => parts.push("**:".to_string()),
                    AnonymousTupleRemainder::Typed(t) => parts.push(format!("**: {}", self.format_type(t))),
                }
                format!("({})", parts.join(", "))
            }
            TypeData::Record(row_id) => {
                let row = self.record_row(*row_id);
                let mut fields: Vec<String> = row
                    .fields
                    .iter()
                    .map(|f| {
                        let opt = if f.presence.is_optional() { "?" } else { "" };
                        match &f.key {
                            crate::field_key::FieldKey::Symbol(name) => {
                                format!("{}{opt}: {}", name, self.format_type(f.ty))
                            }
                            other => {
                                format!("[{other}]{opt}: {}", self.format_type(f.ty))
                            }
                        }
                    })
                    .collect();
                match row.tail {
                    RecordRowTail::Closed => format!("{{{}}}", fields.join(", ")),
                    RecordRowTail::Anonymous(AnonymousRecordRemainder::Unconstrained { key_type }) => {
                        let k_str = self.format_type(key_type);
                        if k_str == "FieldKey" || k_str == "Symbol | String | Int | Bool" {
                            fields.push("...".to_string());
                        } else {
                            fields.push(format!("**[{k_str}]: ..."));
                        }
                        format!("{{{}}}", fields.join(", "))
                    }
                    RecordRowTail::Anonymous(AnonymousRecordRemainder::Typed { key_type, value_type }) => {
                        let k_str = self.format_type(key_type);
                        let v_str = self.format_type(value_type);
                        if k_str == "FieldKey" || k_str == "Symbol | String | Int | Bool" {
                            fields.push(format!("**: {v_str}"));
                        } else {
                            fields.push(format!("**[{k_str}]: {v_str}"));
                        }
                        format!("{{{}}}", fields.join(", "))
                    }
                    RecordRowTail::Parameter(p) => {
                        let p_name = &self.type_parameter(p).name;
                        fields.push(format!("**{p_name}"));
                        format!("{{{}}}", fields.join(", "))
                    }
                    RecordRowTail::Projection(proj) => {
                        let proj_name = self.format_type(proj);
                        fields.push(format!("**{proj_name}"));
                        format!("{{{}}}", fields.join(", "))
                    }
                }
            }
            TypeData::Surface(row_id) | TypeData::RecursiveSurface(row_id) => {
                let row = self.surface_row(*row_id);
                let mut parts: Vec<String> = row
                    .entries
                    .iter()
                    .map(|e| {
                        let opt = if e.optional { "optional " } else { "" };
                        let sig = e.arms.first().map(|arm| self.format_type(arm.signature)).unwrap_or_else(|| "()".to_string());
                        format!("{opt}{}: {sig}", e.selector.encode())
                    })
                    .collect();
                for rest in row.rest_entries.iter() {
                    let opt = if rest.optional { "optional " } else { "" };
                    let sig = rest.arms.first().map(|arm| self.format_type(arm.signature)).unwrap_or_else(|| "()".to_string());
                    parts.push(format!("{opt}{}: {sig}", rest.domain.encode()));
                }
                match row.tail {
                    SurfaceRowTail::Closed => {}
                    SurfaceRowTail::Open => parts.push("...".to_string()),
                    SurfaceRowTail::Parameter(p) => {
                        parts.push(format!("**{}", self.type_parameter(p).name));
                    }
                    SurfaceRowTail::Projection(proj) => {
                        parts.push(format!("**{}", self.format_type(proj)));
                    }
                }
                if parts.is_empty() {
                    "protocol {}".to_string()
                } else {
                    format!("protocol {{ {} }}", parts.join("; "))
                }
            }
            TypeData::SurfaceRow(row_id) => {
                let row = self.surface_row(*row_id);
                format!("SelectorRow({} entries)", row.entries.len())
            }
            TypeData::SurfaceSelf(binder) => {
                if *binder == 0 {
                    "Self".to_string()
                } else {
                    format!("Self@{binder}")
                }
            }
            TypeData::Callable(callable) => {
                let params = callable
                    .parameters
                    .iter()
                    .map(|p| {
                        let t_str = self.format_type(p.ty);
                        let prefix = match p.rest {
                            RestMode::None => "",
                            RestMode::Positional => "...",
                            RestMode::Labeled => "...#",
                            RestMode::Complete => "...*",
                        };
                        if let Some(ref l) = p.label {
                            format!("{prefix}{l}: {t_str}")
                        } else {
                            format!("{prefix}{t_str}")
                        }
                    })
                    .collect::<Vec<_>>()
                    .join(", ");
                let ret = self.format_type(callable.return_type);
                format!("({params}) -> {ret}")
            }
            TypeData::Family(fid) => {
                let family = self.get_family(*fid);
                let member_strs = family
                    .members
                    .iter()
                    .map(|m| {
                        let kind_str = match m.operation.kind {
                            SelectorKind::Method => "method",
                            SelectorKind::Getter => "getter",
                            SelectorKind::Setter => "setter",
                            SelectorKind::SubscriptGet => "subscript_get",
                            SelectorKind::SubscriptSet => "subscript_set",
                        };
                        let mut slots_str = String::new();
                        if m.operation.kind == SelectorKind::Method {
                            let slots = m
                                .operation
                                .slots
                                .iter()
                                .map(|s| match s {
                                    SelectorSlot::Positional => "_",
                                    SelectorSlot::Label(l) => l.as_str(),
                                })
                                .collect::<Vec<_>>()
                                .join(", ");
                            slots_str = format!("({slots})");
                        }
                        let t_str = self.format_type(m.ty);
                        format!("{kind_str}{slots_str}: {t_str}")
                    })
                    .collect::<Vec<_>>()
                    .join("; ");
                format!("family {{{member_strs}}}")
            }
            TypeData::ExactCase { variant, enum_type } => {
                let variant_id = self.variant_identity(*variant);
                let enum_str = self.format_type(*enum_type);
                format!("{enum_str}::{}", variant_id.selector.encode())
            }
            TypeData::Parameter(param_id) => self.type_parameter(*param_id).name.to_string(),
            TypeData::Lambda(_) => "[TypeLambda]".to_string(),
            TypeData::SelfType(_) => "Self".to_string(),
            TypeData::TypePack(elements) => {
                let elems = elements.iter().map(|&t| self.format_type(t)).collect::<Vec<_>>().join(", ");
                format!("[{elems}]")
            }
            TypeData::OpenTypePack { fixed, remainder } => {
                let mut elems = fixed.iter().map(|&t| self.format_type(t)).collect::<Vec<_>>();
                match remainder {
                    AnonymousTupleRemainder::None => {}
                    AnonymousTupleRemainder::Unconstrained => elems.push("*:".into()),
                    AnonymousTupleRemainder::Typed(ty) => elems.push(format!("*: {}", self.format_type(*ty))),
                }
                format!("OpenTypePack([{}])", elems.join(", "))
            }
            TypeData::LabeledTypePack(elements) => {
                let elems = elements
                    .iter()
                    .map(|e| format!("{}: {}", e.label, self.format_type(e.element)))
                    .collect::<Vec<_>>()
                    .join(", ");
                format!("[{elems}]")
            }
            TypeData::OpenLabeledTypePack { fixed, remainder } => {
                let mut elems = fixed
                    .iter()
                    .map(|e| format!("{}: {}", e.label, self.format_type(e.element)))
                    .collect::<Vec<_>>();
                match remainder {
                    AnonymousTupleRemainder::None => {}
                    AnonymousTupleRemainder::Unconstrained => elems.push("**:".into()),
                    AnonymousTupleRemainder::Typed(ty) => elems.push(format!("**: {}", self.format_type(*ty))),
                }
                format!("OpenLabeledTypePack([{}])", elems.join(", "))
            }
            TypeData::CompleteTypePack { positionals, labeled } => {
                format!("CompleteTypePack({}, {})", self.format_type(*positionals), self.format_type(*labeled))
            }
            TypeData::TypePackConcat(segments) => {
                let segments = segments.iter().map(|&segment| self.format_type(segment)).collect::<Vec<_>>().join(" ++ ");
                format!("TypePackConcat({segments})")
            }
            TypeData::LabeledTypePackConcat(segments) => {
                let segments = segments.iter().map(|&segment| self.format_type(segment)).collect::<Vec<_>>().join(" ++ ");
                format!("LabeledTypePackConcat({segments})")
            }
            TypeData::TupleFromPacks { positionals, labeled } => {
                format!("TupleFromPacks({}, {})", self.format_type(*positionals), self.format_type(*labeled))
            }
            TypeData::Pack(pack) => {
                let mut parts = Vec::new();
                for elem in pack.elements.iter() {
                    let t_str = self.format_type(elem.ty);
                    if let Some(ref l) = elem.label {
                        parts.push(format!("{l}: {t_str}"));
                    } else {
                        parts.push(t_str);
                    }
                }
                match pack.positional_remainder {
                    AnonymousTupleRemainder::None => {}
                    AnonymousTupleRemainder::Unconstrained => parts.push("*:".to_string()),
                    AnonymousTupleRemainder::Typed(t) => parts.push(format!("*: {}", self.format_type(t))),
                }
                match pack.labeled_remainder {
                    AnonymousTupleRemainder::None => {}
                    AnonymousTupleRemainder::Unconstrained => parts.push("**:".to_string()),
                    AnonymousTupleRemainder::Typed(t) => parts.push(format!("**: {}", self.format_type(t))),
                }
                format!("Pack<{}>", parts.join(", "))
            }
            TypeData::PackFromPacks { positionals, labeled } => {
                format!("PackFromPacks({}, {})", self.format_type(*positionals), self.format_type(*labeled))
            }
            TypeData::CallableFromPacks {
                positionals,
                labeled,
                return_type,
            } => {
                format!(
                    "CallableFromPacks({}, {}, {})",
                    self.format_type(*positionals),
                    self.format_type(*labeled),
                    self.format_type(*return_type)
                )
            }
            TypeData::AssociatedProjection(projection) => {
                format!(
                    "<{} as {}>::{}",
                    self.format_type(projection.subject),
                    projection.trait_ref.declaration.name,
                    projection.requirement.index
                )
            }
            TypeData::TypeMemberProjection(projection) => {
                let subject_str = match &projection.subject {
                    super::type_member::ProjectionSubject::Type(ty) => self.format_type(*ty),
                    super::type_member::ProjectionSubject::RecordRow(r) => format!("{r:?}"),
                };
                let args_str = if projection.arguments.is_empty() {
                    String::new()
                } else {
                    let formatted_args = projection
                        .arguments
                        .iter()
                        .map(|arg| match arg {
                            super::type_member::TypeMemberArgument::Type(ty) => self.format_type(*ty),
                            super::type_member::TypeMemberArgument::Const(super::type_member::ConstTerm::Int(i)) => i.to_string(),
                            super::type_member::TypeMemberArgument::Const(super::type_member::ConstTerm::SelectorPattern(pattern)) => format!("#{pattern}"),
                            super::type_member::TypeMemberArgument::RecordRow(r) => format!("{r:?}"),
                        })
                        .collect::<Vec<_>>()
                        .join(", ");
                    format!("<{formatted_args}>")
                };
                format!("{subject_str}::{}{args_str}", projection.selector.name())
            }
        }
    }

    /// Interns a [`VariantId`] into a compact store-relative [`VariantTypeId`].
    pub fn intern_variant_identity(&mut self, variant: VariantId) -> VariantTypeId {
        if let Some(frozen) = &self.frozen {
            if let Some(id) = frozen.find_variant(&variant) {
                return id;
            }
        }
        if let Some(&id) = self.variant_identity_to_id.get(&variant) {
            return id;
        }
        let frozen_len = self.frozen.as_ref().map_or(0, |f| f.variant_identities.len());
        let id = VariantTypeId::from_index(frozen_len + self.variant_identities.len());
        self.variant_identities.push_back(variant.clone());
        self.variant_identity_to_id.insert(variant, id);
        self.record_post_fork_mutation(TypeStoreMutationCategory::Variant);
        id
    }

    /// Returns the stable [`VariantId`] corresponding to a [`VariantTypeId`].
    pub fn variant_identity(&self, id: VariantTypeId) -> &VariantId {
        let index = id.index();
        if let Some(frozen) = &self.frozen {
            if index < frozen.variant_identities.len() {
                return &frozen.variant_identities[index];
            }
            &self.variant_identities[index - frozen.variant_identities.len()]
        } else {
            &self.variant_identities[index]
        }
    }

    /// Returns the store-local handle for an already-interned stable variant identity.
    pub fn variant_type_id(&self, variant: &VariantId) -> Option<VariantTypeId> {
        if let Some(frozen) = &self.frozen {
            if let Some(id) = frozen.find_variant(variant) {
                return Some(id);
            }
        }
        self.variant_identity_to_id.get(variant).copied()
    }

    /// Returns nominal origin declaration of `ty` if it is a nominal type or applied generic nominal type.
    pub fn nominal_origin_declaration(&self, ty: TypeId) -> Option<&DeclarationId> {
        match self.get(ty) {
            TypeData::Nominal { declaration } => Some(declaration),
            TypeData::Applied { origin, .. } => self.nominal_origin_declaration(*origin),
            TypeData::ExactCase { enum_type, .. } => self.nominal_origin_declaration(*enum_type),
            _ => None,
        }
    }

    /// Computes or reuses a local conservative free-parameter summary.
    /// Unknown leaves substitution on its ordinary traversal path.
    pub(crate) fn free_type_deps(&mut self, ty: TypeId) -> FreeTypeDeps {
        if let Some(cached) = self.free_type_deps_cache.get(&ty) {
            return cached.clone();
        }
        #[cfg(feature = "perf-observability")]
        telos_observability::PerfContext::current_thread().record_counter(telos_observability::PerfCounter::TypeSubstitutionSummaryComputations, 1);

        let computed = match self.get(ty).clone() {
            TypeData::Parameter(param_id) => FreeTypeDeps::Params(Arc::from([param_id])),
            TypeData::ConstInt(_)
            | TypeData::Exact(_)
            | TypeData::SelfType(_)
            | TypeData::Never
            | TypeData::Unit
            | TypeData::Any
            | TypeData::Nominal { .. }
            | TypeData::StaticDomainForm { .. }
            | TypeData::ClassObject { .. }
            | TypeData::TypeForm(_)
            | TypeData::BoundType(_) => FreeTypeDeps::Closed,
            TypeData::ExactCase { enum_type, .. } => self.free_type_deps(enum_type),
            TypeData::Union(members) | TypeData::Intersection(members) => {
                let mut params = Vec::new();
                let mut unknown = false;
                for member in members.iter().copied() {
                    match self.free_type_deps(member) {
                        FreeTypeDeps::Closed => {}
                        FreeTypeDeps::Params(p) => params.extend(p.iter().copied()),
                        FreeTypeDeps::Unknown => {
                            unknown = true;
                            break;
                        }
                    }
                }
                if unknown {
                    FreeTypeDeps::Unknown
                } else if params.is_empty() {
                    FreeTypeDeps::Closed
                } else {
                    params.sort_unstable();
                    params.dedup();
                    FreeTypeDeps::Params(params.into())
                }
            }
            TypeData::Applied { origin, arguments } => {
                let mut params = Vec::new();
                let mut unknown = false;
                match self.free_type_deps(origin) {
                    FreeTypeDeps::Closed => {}
                    FreeTypeDeps::Params(p) => params.extend(p.iter().copied()),
                    FreeTypeDeps::Unknown => unknown = true,
                }
                if !unknown {
                    for arg in arguments.iter() {
                        match arg {
                            StaticArgument::Term(t) => match self.free_type_deps(*t) {
                                FreeTypeDeps::Closed => {}
                                FreeTypeDeps::Params(p) => params.extend(p.iter().copied()),
                                FreeTypeDeps::Unknown => {
                                    unknown = true;
                                    break;
                                }
                            },
                            StaticArgument::DynamicType | StaticArgument::Value(_) => {}
                            StaticArgument::RecordRow(_) => {
                                unknown = true;
                                break;
                            }
                        }
                    }
                }
                if unknown {
                    FreeTypeDeps::Unknown
                } else if params.is_empty() {
                    FreeTypeDeps::Closed
                } else {
                    params.sort_unstable();
                    params.dedup();
                    FreeTypeDeps::Params(params.into())
                }
            }
            TypeData::Tuple(tuple) => {
                let mut params = Vec::new();
                let mut unknown = false;
                for elem in tuple.elements.iter() {
                    match self.free_type_deps(elem.ty) {
                        FreeTypeDeps::Closed => {}
                        FreeTypeDeps::Params(p) => params.extend(p.iter().copied()),
                        FreeTypeDeps::Unknown => {
                            unknown = true;
                            break;
                        }
                    }
                }
                if !unknown {
                    match tuple.positional_remainder {
                        AnonymousTupleRemainder::None => {}
                        AnonymousTupleRemainder::Typed(t) => match self.free_type_deps(t) {
                            FreeTypeDeps::Closed => {}
                            FreeTypeDeps::Params(p) => params.extend(p.iter().copied()),
                            FreeTypeDeps::Unknown => unknown = true,
                        },
                        _ => unknown = true,
                    }
                }
                if !unknown {
                    match tuple.labeled_remainder {
                        AnonymousTupleRemainder::None => {}
                        AnonymousTupleRemainder::Typed(t) => match self.free_type_deps(t) {
                            FreeTypeDeps::Closed => {}
                            FreeTypeDeps::Params(p) => params.extend(p.iter().copied()),
                            FreeTypeDeps::Unknown => unknown = true,
                        },
                        _ => unknown = true,
                    }
                }
                if unknown {
                    FreeTypeDeps::Unknown
                } else if params.is_empty() {
                    FreeTypeDeps::Closed
                } else {
                    params.sort_unstable();
                    params.dedup();
                    FreeTypeDeps::Params(params.into())
                }
            }
            _ => FreeTypeDeps::Unknown,
        };
        self.free_type_deps_cache.insert(ty, computed.clone());
        computed
    }

    /// Decomposes a nominal or applied nominal type into `(declaration, type_arguments)`.
    pub fn applied_nominal_parts(&self, ty: TypeId) -> Option<(DeclarationId, Vec<TypeId>)> {
        let (declaration, arguments) = self.applied_nominal_static_parts(ty)?;
        let arguments = arguments.into_iter().map(StaticArgument::as_type_id).collect::<Option<Vec<_>>>()?;
        Some((declaration, arguments))
    }

    /// Decomposes a nominal application without erasing record-row arguments.
    pub fn applied_nominal_static_parts(&self, ty: TypeId) -> Option<(DeclarationId, Vec<StaticArgument>)> {
        match self.get(ty) {
            TypeData::Nominal { declaration } => Some((declaration.clone(), Vec::new())),
            TypeData::Applied { origin, arguments } => {
                let decl = self.nominal_origin_declaration(*origin)?;
                Some((decl.clone(), arguments.to_vec()))
            }
            TypeData::ExactCase { enum_type, .. } => self.applied_nominal_static_parts(*enum_type),
            _ => None,
        }
    }

    /// Validates and interns a canonical exact static case type `ExactCase(variant, enum_type)`.
    pub fn exact_case_type(&mut self, variant: &VariantId, mut enum_type: TypeId) -> Result<TypeId, ExactCaseTypeError> {
        while let TypeData::ExactCase { enum_type: inner, .. } = self.get(enum_type) {
            enum_type = *inner;
        }
        let enum_kind = self.kind_of(enum_type);
        if enum_kind != KindId::TYPE {
            return Err(ExactCaseTypeError::EnumTypeMalformed);
        }
        let Some(origin) = self.nominal_origin_declaration(enum_type) else {
            return Err(ExactCaseTypeError::NominalOriginMissing);
        };
        if *origin != variant.owner {
            return Err(ExactCaseTypeError::WrongOwner {
                expected: variant.owner.clone(),
                got: origin.clone(),
            });
        }
        let variant_type_id = self.intern_variant_identity(variant.clone());
        Ok(self.intern_with_kind(
            TypeData::ExactCase {
                variant: variant_type_id,
                enum_type,
            },
            KindId::TYPE,
        ))
    }

    /// Checks if a type contains a specific type parameter.
    pub fn contains_type_parameter(&self, ty: TypeId, target: TypeParameterId) -> bool {
        match self.get(ty) {
            TypeData::Parameter(p) => *p == target,
            TypeData::Applied { origin, arguments } => {
                self.contains_type_parameter(*origin, target)
                    || arguments
                        .iter()
                        .any(|argument| argument.as_type_id().is_some_and(|a| self.contains_type_parameter(a, target)))
            }
            TypeData::StaticApplication { arguments, .. } => arguments
                .iter()
                .any(|argument| argument.as_type_id().is_some_and(|a| self.contains_type_parameter(a, target))),
            TypeData::Union(members) | TypeData::Intersection(members) => members.iter().any(|&m| self.contains_type_parameter(m, target)),
            TypeData::Tuple(tuple) => {
                tuple.elements.iter().any(|e| self.contains_type_parameter(e.ty, target))
                    || match tuple.positional_remainder {
                        AnonymousTupleRemainder::Typed(t) => self.contains_type_parameter(t, target),
                        _ => false,
                    }
                    || match tuple.labeled_remainder {
                        AnonymousTupleRemainder::Typed(t) => self.contains_type_parameter(t, target),
                        _ => false,
                    }
            }
            TypeData::Pack(pack) => {
                pack.elements.iter().any(|e| self.contains_type_parameter(e.ty, target))
                    || match pack.positional_remainder {
                        AnonymousTupleRemainder::Typed(t) => self.contains_type_parameter(t, target),
                        _ => false,
                    }
                    || match pack.labeled_remainder {
                        AnonymousTupleRemainder::Typed(t) => self.contains_type_parameter(t, target),
                        _ => false,
                    }
            }
            TypeData::PackFromPacks { positionals, labeled } => {
                self.contains_type_parameter(*positionals, target) || self.contains_type_parameter(*labeled, target)
            }
            TypeData::Record(row_id) => {
                let row = self.record_row(*row_id);
                row.fields.iter().any(|f| self.contains_type_parameter(f.ty, target))
                    || match row.tail {
                        RecordRowTail::Closed => false,
                        RecordRowTail::Parameter(parameter) => parameter == target,
                        RecordRowTail::Anonymous(AnonymousRecordRemainder::Unconstrained { key_type }) => self.contains_type_parameter(key_type, target),
                        RecordRowTail::Anonymous(AnonymousRecordRemainder::Typed { key_type, value_type }) => {
                            self.contains_type_parameter(key_type, target) || self.contains_type_parameter(value_type, target)
                        }
                        RecordRowTail::Projection(proj) => self.contains_type_parameter(proj, target),
                    }
            }
            TypeData::Surface(row_id) | TypeData::SurfaceRow(row_id) | TypeData::RecursiveSurface(row_id) => {
                let row = self.surface_row(*row_id);
                row.entries
                    .iter()
                    .flat_map(|e| e.arms.iter().map(|arm| arm.signature))
                    .chain(row.rest_entries.iter().flat_map(|e| e.arms.iter().map(|arm| arm.signature)))
                    .any(|sig| self.contains_type_parameter(sig, target))
                    || match row.tail {
                        SurfaceRowTail::Closed | SurfaceRowTail::Open => false,
                        SurfaceRowTail::Parameter(parameter) => parameter == target,
                        SurfaceRowTail::Projection(proj) => self.contains_type_parameter(proj, target),
                    }
            }
            TypeData::Callable(call) => {
                call.parameters.iter().any(|p| self.contains_type_parameter(p.ty, target)) || self.contains_type_parameter(call.return_type, target)
            }
            TypeData::ExactCase { enum_type, .. } => self.contains_type_parameter(*enum_type, target),
            TypeData::AssociatedProjection(projection) => {
                self.contains_type_parameter(projection.subject, target)
                    || projection
                        .trait_ref
                        .arguments
                        .iter()
                        .any(|&argument| self.contains_type_parameter(argument, target))
            }
            TypeData::TypeMemberProjection(projection) => {
                let subject_has = match &projection.subject {
                    super::type_member::ProjectionSubject::Type(ty) => self.contains_type_parameter(*ty, target),
                    super::type_member::ProjectionSubject::RecordRow(row_id) => {
                        let row = self.record_row(*row_id);
                        row.fields.iter().any(|f| self.contains_type_parameter(f.ty, target)) || matches!(row.tail, RecordRowTail::Parameter(p) if p == target)
                    }
                };
                subject_has
                    || projection.arguments.iter().any(|arg| match arg {
                        super::type_member::TypeMemberArgument::Type(ty) => self.contains_type_parameter(*ty, target),
                        super::type_member::TypeMemberArgument::RecordRow(row_id) => {
                            let row = self.record_row(*row_id);
                            row.fields.iter().any(|f| self.contains_type_parameter(f.ty, target))
                                || matches!(row.tail, RecordRowTail::Parameter(p) if p == target)
                        }
                        super::type_member::TypeMemberArgument::Const(_) => false,
                    })
            }
            TypeData::OpenTypePack { fixed, remainder } => {
                fixed.iter().any(|&element| self.contains_type_parameter(element, target))
                    || matches!(remainder, AnonymousTupleRemainder::Typed(ty) if self.contains_type_parameter(*ty, target))
            }
            TypeData::OpenLabeledTypePack { fixed, remainder } => {
                fixed.iter().any(|element| self.contains_type_parameter(element.element, target))
                    || matches!(remainder, AnonymousTupleRemainder::Typed(ty) if self.contains_type_parameter(*ty, target))
            }
            TypeData::CompleteTypePack { positionals, labeled } | TypeData::TupleFromPacks { positionals, labeled } => {
                self.contains_type_parameter(*positionals, target) || self.contains_type_parameter(*labeled, target)
            }
            TypeData::TypePackConcat(segments) | TypeData::LabeledTypePackConcat(segments) => {
                segments.iter().any(|&segment| self.contains_type_parameter(segment, target))
            }
            _ => false,
        }
    }

    /// Checks if a type contains any type parameter.
    pub fn contains_any_type_parameter(&self, ty: TypeId) -> bool {
        match self.get(ty) {
            TypeData::Parameter(_) => true,
            TypeData::Applied { origin, arguments } => {
                self.contains_any_type_parameter(*origin)
                    || arguments
                        .iter()
                        .any(|argument| argument.as_type_id().is_some_and(|a| self.contains_any_type_parameter(a)))
            }
            TypeData::StaticApplication { arguments, .. } => arguments
                .iter()
                .any(|argument| argument.as_type_id().is_some_and(|a| self.contains_any_type_parameter(a))),
            TypeData::Union(members) | TypeData::Intersection(members) => members.iter().any(|&m| self.contains_any_type_parameter(m)),
            TypeData::Tuple(tuple) => {
                tuple.elements.iter().any(|e| self.contains_any_type_parameter(e.ty))
                    || match tuple.positional_remainder {
                        AnonymousTupleRemainder::Typed(t) => self.contains_any_type_parameter(t),
                        _ => false,
                    }
                    || match tuple.labeled_remainder {
                        AnonymousTupleRemainder::Typed(t) => self.contains_any_type_parameter(t),
                        _ => false,
                    }
            }
            TypeData::Pack(pack) => {
                pack.elements.iter().any(|e| self.contains_any_type_parameter(e.ty))
                    || match pack.positional_remainder {
                        AnonymousTupleRemainder::Typed(t) => self.contains_any_type_parameter(t),
                        _ => false,
                    }
                    || match pack.labeled_remainder {
                        AnonymousTupleRemainder::Typed(t) => self.contains_any_type_parameter(t),
                        _ => false,
                    }
            }
            TypeData::Record(row_id) => {
                let row = self.record_row(*row_id);
                row.fields.iter().any(|f| self.contains_any_type_parameter(f.ty)) || matches!(row.tail, RecordRowTail::Parameter(_))
            }
            TypeData::Surface(row_id) | TypeData::SurfaceRow(row_id) | TypeData::RecursiveSurface(row_id) => {
                let row = self.surface_row(*row_id);
                row.entries
                    .iter()
                    .flat_map(|e| e.arms.iter().map(|arm| arm.signature))
                    .chain(row.rest_entries.iter().flat_map(|e| e.arms.iter().map(|arm| arm.signature)))
                    .any(|sig| self.contains_any_type_parameter(sig))
                    || match row.tail {
                        SurfaceRowTail::Closed | SurfaceRowTail::Open => false,
                        SurfaceRowTail::Parameter(_) => true,
                        SurfaceRowTail::Projection(proj) => self.contains_any_type_parameter(proj),
                    }
            }
            TypeData::Callable(call) => {
                call.parameters.iter().any(|p| self.contains_any_type_parameter(p.ty)) || self.contains_any_type_parameter(call.return_type)
            }
            TypeData::ExactCase { enum_type, .. } => self.contains_any_type_parameter(*enum_type),
            TypeData::AssociatedProjection(projection) => {
                self.contains_any_type_parameter(projection.subject)
                    || projection
                        .trait_ref
                        .arguments
                        .iter()
                        .any(|&argument| self.contains_any_type_parameter(argument))
            }
            TypeData::TypeMemberProjection(projection) => {
                let subject_has = match &projection.subject {
                    super::type_member::ProjectionSubject::Type(ty) => self.contains_any_type_parameter(*ty),
                    super::type_member::ProjectionSubject::RecordRow(row_id) => {
                        let row = self.record_row(*row_id);
                        row.fields.iter().any(|f| self.contains_any_type_parameter(f.ty)) || matches!(row.tail, RecordRowTail::Parameter(_))
                    }
                };
                subject_has
                    || projection.arguments.iter().any(|arg| match arg {
                        super::type_member::TypeMemberArgument::Type(ty) => self.contains_any_type_parameter(*ty),
                        super::type_member::TypeMemberArgument::RecordRow(row_id) => {
                            let row = self.record_row(*row_id);
                            row.fields.iter().any(|f| self.contains_any_type_parameter(f.ty)) || matches!(row.tail, RecordRowTail::Parameter(_))
                        }
                        super::type_member::TypeMemberArgument::Const(_) => false,
                    })
            }
            TypeData::TypePack(elements) => elements.iter().any(|&element| self.contains_any_type_parameter(element)),
            TypeData::LabeledTypePack(elements) => elements.iter().any(|element| self.contains_any_type_parameter(element.element)),
            TypeData::OpenTypePack { fixed, remainder } => {
                fixed.iter().any(|&element| self.contains_any_type_parameter(element))
                    || matches!(remainder, AnonymousTupleRemainder::Typed(ty) if self.contains_any_type_parameter(*ty))
            }
            TypeData::OpenLabeledTypePack { fixed, remainder } => {
                fixed.iter().any(|element| self.contains_any_type_parameter(element.element))
                    || matches!(remainder, AnonymousTupleRemainder::Typed(ty) if self.contains_any_type_parameter(*ty))
            }
            TypeData::CompleteTypePack { positionals, labeled }
            | TypeData::TupleFromPacks { positionals, labeled }
            | TypeData::PackFromPacks { positionals, labeled } => self.contains_any_type_parameter(*positionals) || self.contains_any_type_parameter(*labeled),
            TypeData::CallableFromPacks {
                positionals,
                labeled,
                return_type,
            } => self.contains_any_type_parameter(*positionals) || self.contains_any_type_parameter(*labeled) || self.contains_any_type_parameter(*return_type),
            TypeData::TypePackConcat(segments) | TypeData::LabeledTypePackConcat(segments) => {
                segments.iter().any(|&segment| self.contains_any_type_parameter(segment))
            }
            _ => false,
        }
    }

    /// Formats TypeKnowledge into human-readable type syntax.
    pub fn format_knowledge(&self, knowledge: &crate::types::evidence::TypeKnowledge) -> String {
        match knowledge {
            crate::types::evidence::TypeKnowledge::Known(ev) => self.format_type(ev.ty()),
            crate::types::evidence::TypeKnowledge::Dynamic(_) => "Dynamic".to_string(),
            crate::types::evidence::TypeKnowledge::Unknown(_) => "Unknown".to_string(),
        }
    }
}

/// Error returned when constructing an invalid exact-case static type.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ExactCaseTypeError {
    EnumTypeMalformed,
    NominalOriginMissing,
    WrongOwner { expected: DeclarationId, got: DeclarationId },
}

impl std::fmt::Display for ExactCaseTypeError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::EnumTypeMalformed => f.write_str("exact-case owner must be a proper type"),
            Self::NominalOriginMissing => f.write_str("exact-case owner has no nominal origin declaration"),
            Self::WrongOwner { expected, got } => {
                write!(f, "exact-case variant belongs to `{}`, not `{}`", expected.name, got.name)
            }
        }
    }
}

impl std::error::Error for ExactCaseTypeError {}

/// Whether two binders for the same `(owner, index)` slot mean the same thing.
/// Provenance (`source`) is deliberately excluded.
fn same_parameter_semantics(existing: &TypeParameterData, candidate: &TypeParameterData) -> bool {
    let (_, _, en, ek, ec, ev, em) = parameter_semantic_key_parts(existing);
    let (_, _, cn, ck, cc, cv, cm) = parameter_semantic_key_parts(candidate);
    en == cn && ek == ck && ec == cc && ev == cv && em == cm
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::identity::DispatchSide;
    use crate::types::environment::{TypeEnvironment, TypeView};
    use crate::types::parameter::{SelfRole, SelfTypeTerm};
    use telos_modules::identity::ModuleId;

    fn test_decl(name: &str) -> DeclarationId {
        let module = ModuleId::universe_root();
        DeclarationId::new(module, name.into())
    }

    #[test]
    fn static_range_is_not_admitted_through_nested_value_arguments() {
        use telos_type_meta::range_value::{StaticRange, StaticRangeBound};
        let mut values = StaticValueStore::new();
        let range = values.intern_range(StaticRange::try_new(None, Some(StaticRangeBound::Int(StaticInt::Small(2))), false).unwrap());
        let integer = values.intern_int(1);
        let inner = values.intern_tuple(vec![integer, range]).unwrap();
        let outer = values.intern_tuple(vec![inner, inner]).unwrap();
        let control = values.intern_tuple(vec![integer, integer]).unwrap();
        let mut types = TypeStore::new();
        for value in [range, inner, outer] {
            assert_eq!(types.exact(&values, value), Err(StaticValueStoreError::NotATypeArgument));
            assert_eq!(types.value_argument(&values, value), Err(StaticValueStoreError::NotATypeArgument));
        }
        assert!(types.exact(&values, control).is_ok());
        assert!(types.value_argument(&values, control).is_ok());
    }

    #[test]
    fn controlled_pack_projection_charges_filtering_and_validation() {
        use super::ControlledPackError as E;
        use crate::types::outcome::{BudgetKind, BudgetReport, CancellationToken, DiscoveryControl, DiscoveryStop, QueryBudget};
        let mut store = TypeStore::new();
        let a = store.nominal(test_decl("ProjectionElement"));
        let tuple = store.tuple(
            vec![
                TupleTypeElement::unlabeled(a),
                TupleTypeElement::unlabeled(a),
                TupleTypeElement::labeled("first".into(), a),
                TupleTypeElement::labeled("second".into(), a),
            ]
            .into_boxed_slice(),
        );
        let cancel = CancellationToken::new();
        for lane in 0..3 {
            let expected = match lane {
                0 => store.project_positionals(tuple),
                1 => store.project_labeled(tuple),
                _ => store.project_complete(tuple),
            }
            .unwrap();
            let mut run = |budget: &mut QueryBudget, peak: &mut u16| {
                let mut control = DiscoveryControl::new(budget, &cancel);
                match lane {
                    0 => store.project_positionals_controlled(tuple, &mut control, 4, peak),
                    1 => store.project_labeled_controlled(tuple, &mut control, 4, peak),
                    _ => store.project_complete_controlled(tuple, &mut control, 4, peak),
                }
            };
            let mut budget = QueryBudget::default();
            let mut peak = 0;
            assert_eq!(run(&mut budget, &mut peak), Ok(expected));
            let consumed = budget.steps_taken;
            assert!(consumed >= 7, "all four elements and retained validation must be charged");
            for limit in 0..consumed {
                let mut budget = QueryBudget::new(limit);
                assert_eq!(
                    run(&mut budget, &mut 0),
                    Err(E::Stopped(DiscoveryStop::BudgetExceeded(BudgetReport::new(
                        BudgetKind::Steps,
                        limit,
                        limit + 1
                    ))))
                );
            }
            if lane == 2 {
                let mut budget = QueryBudget {
                    max_type_depth: 4,
                    ..QueryBudget::default()
                };
                assert_eq!(
                    run(&mut budget, &mut 0),
                    Err(E::Stopped(DiscoveryStop::BudgetExceeded(BudgetReport::new(BudgetKind::TypeDepth, 4, 5))))
                );
            }
        }
        let open = store.open_tuple(Box::new([]), AnonymousTupleRemainder::Unconstrained, AnonymousTupleRemainder::None);
        let mut budget = QueryBudget::default();
        assert_eq!(
            store.project_positionals_controlled(open, &mut DiscoveryControl::new(&mut budget, &cancel), 0, &mut 0),
            Err(E::Formation(PackFormationError::OpenLaneProjection { ty: open, lane: "positional" }))
        );
        cancel.cancel();
        let mut budget = QueryBudget::default();
        assert_eq!(
            store.project_complete_controlled(tuple, &mut DiscoveryControl::new(&mut budget, &cancel), 0, &mut 0),
            Err(E::Stopped(DiscoveryStop::Cancelled))
        );
        assert_eq!(budget.steps_taken, 0);
    }

    #[test]
    fn controlled_pack_concat_distinguishes_recursive_flattening_and_duplicates() {
        use super::ControlledPackError as E;
        use crate::types::outcome::{BudgetKind, BudgetReport, CancellationToken, DiscoveryControl, DiscoveryStop, QueryBudget};
        let mut store = TypeStore::new();
        let a = store.nominal(test_decl("ConcatElement"));
        let pack = store.type_pack(Box::new([a, a])).unwrap();
        // Deliberately retain nested structural input to exercise recursive
        // flattening, even though the public constructor canonicalizes it.
        let inner = store.intern_with_kind(TypeData::TypePackConcat(Box::new([pack, pack])), KindId::TYPE_PACK);
        let outer = store.intern_with_kind(TypeData::TypePackConcat(Box::new([inner, pack])), KindId::TYPE_PACK);
        let expected = store.type_pack(Box::new([a; 6])).unwrap();
        let cancel = CancellationToken::new();
        let mut budget = QueryBudget::default();
        let mut peak = 0;
        assert_eq!(
            store.type_pack_concat_controlled(&[outer], &mut DiscoveryControl::new(&mut budget, &cancel), 3, &mut peak),
            Ok(expected)
        );
        assert_eq!(peak, 6);
        let consumed = budget.steps_taken;
        for limit in 0..consumed {
            let mut budget = QueryBudget::new(limit);
            assert_eq!(
                store.type_pack_concat_controlled(&[outer], &mut DiscoveryControl::new(&mut budget, &cancel), 3, &mut 0),
                Err(E::Stopped(DiscoveryStop::BudgetExceeded(BudgetReport::new(
                    BudgetKind::Steps,
                    limit,
                    limit + 1
                ))))
            );
        }
        let mut budget = QueryBudget {
            max_type_depth: 5,
            ..QueryBudget::default()
        };
        assert_eq!(
            store.type_pack_concat_controlled(&[outer], &mut DiscoveryControl::new(&mut budget, &cancel), 3, &mut 0),
            Err(E::Stopped(DiscoveryStop::BudgetExceeded(BudgetReport::new(BudgetKind::TypeDepth, 5, 6))))
        );
        let labeled = store
            .labeled_type_pack(Box::new([LabeledTypePackElement {
                label: "duplicate".into(),
                element: a,
            }]))
            .unwrap();
        let mut budget = QueryBudget::default();
        assert_eq!(
            store.labeled_type_pack_concat_controlled(&[labeled, labeled], &mut DiscoveryControl::new(&mut budget, &cancel), 0, &mut 0),
            Err(E::Formation(PackFormationError::DuplicateLabel("duplicate".into())))
        );
        let limit = budget.steps_taken - 1;
        let mut budget = QueryBudget::new(limit);
        assert_eq!(
            store.labeled_type_pack_concat_controlled(&[labeled, labeled], &mut DiscoveryControl::new(&mut budget, &cancel), 0, &mut 0),
            Err(E::Stopped(DiscoveryStop::BudgetExceeded(BudgetReport::new(
                BudgetKind::Steps,
                limit,
                limit + 1
            ))))
        );
    }

    #[test]
    fn reinterning_a_historical_parameter_meaning_reselects_its_binder() {
        let owner = TypeParameterOwner::Declaration(test_decl("ReselectedOwner"));
        let invariant = || TypeParameterData::new(owner.clone(), 0, "T", KindId::TYPE);
        let covariant = || {
            let mut data = invariant();
            data.variance = Variance::Covariant;
            data
        };

        let mut committed = TypeStore::new();
        let original = committed.intern_type_parameter(covariant());

        // A resumed arena first re-derives the bootstrap meaning, then the
        // elaborated one. The final meaning must land on the original binder,
        // which retained query products still reference.
        let mut resumed = committed.fork_from_baseline();
        let bootstrap = resumed.intern_type_parameter(invariant());
        assert_ne!(bootstrap, original, "a different meaning selects a new binder");
        assert_eq!(resumed.find_type_parameter_id(&owner, 0), Some(bootstrap));
        let elaborated = resumed.intern_type_parameter(covariant());
        assert_eq!(elaborated, original, "the original meaning reselects the original binder");
        assert_eq!(resumed.find_type_parameter_id(&owner, 0), Some(original));
        assert_eq!(resumed.type_parameters_for_owner(&owner), vec![original]);
        assert_eq!(resumed.intern_type_parameter(invariant()), bootstrap, "overlay history is reselected too");
        assert_eq!(resumed.parameter_count(), committed.parameter_count() + 1, "no duplicate binders are minted");
    }

    #[test]
    fn persistent_root_clone_shares_type_store_and_refreshes_provenance_locally() {
        let mut committed = TypeStore::new();
        for index in 0..96 {
            committed.nominal_type(test_decl(&format!("Shared{index}")));
        }
        let owner = test_decl("GenericOwner");
        let first_source = crate::diagnostic::SemanticSourceSpan::new(ModuleId::universe_root(), telos_common::range::SourceRange::new(1, 2));
        let parameter = committed.intern_type_parameter(
            TypeParameterData::new(TypeParameterOwner::Declaration(owner.clone()), 0, "T", KindId::TYPE).with_source(first_source.clone()),
        );

        let mut candidate = committed.clone();
        let committed_id = committed.id();
        let committed_type_id = committed.unit();
        let first_type_address = &committed.types[0] as *const TypeData;
        assert!(committed.types.ptr_eq(&candidate.types));
        assert!(committed.type_to_id.ptr_eq(&candidate.type_to_id));
        assert!(committed.lambda_arena.shares_backing_with(&candidate.lambda_arena));

        let new_type = candidate.nominal_type(test_decl("CandidateOnly"));
        let second_source = crate::diagnostic::SemanticSourceSpan::new(ModuleId::universe_root(), telos_common::range::SourceRange::new(5, 7));
        let same_parameter = candidate
            .intern_type_parameter(TypeParameterData::new(TypeParameterOwner::Declaration(owner), 0, "T", KindId::TYPE).with_source(second_source.clone()));

        assert_eq!(candidate.id(), committed_id);
        assert_eq!(candidate.unit(), committed_type_id);
        assert_eq!(same_parameter, parameter);
        assert_eq!(candidate.type_parameter(parameter).source, Some(second_source));
        assert_eq!(committed.type_parameter(parameter).source, Some(first_source));
        assert!(new_type.index() >= committed.type_count());
        assert!(std::ptr::eq(first_type_address, &candidate.types[0] as *const TypeData));
        assert!(committed.kind_to_id.ptr_eq(&candidate.kind_to_id));
        assert!(committed.family_interner.ptr_eq(&candidate.family_interner));
    }

    #[test]
    fn type_parameter_value_classifier_participates_in_semantic_identity() {
        let mut store = TypeStore::new();
        let owner = TypeParameterOwner::Declaration(test_decl("ClassifierOwner"));
        let int = store.nominal(test_decl("Int"));
        let bool_ = store.nominal(test_decl("Bool"));

        let int_parameter = store.intern_type_parameter(TypeParameterData::new(owner.clone(), 0, "N", KindId::TYPE).with_value_classifier(int));
        let same_int_parameter = store.intern_type_parameter(TypeParameterData::new(owner.clone(), 0, "N", KindId::TYPE).with_value_classifier(int));
        let bool_parameter = store.intern_type_parameter(TypeParameterData::new(owner, 0, "N", KindId::TYPE).with_value_classifier(bool_));

        assert_eq!(same_int_parameter, int_parameter);
        assert_ne!(bool_parameter, int_parameter);
        assert_eq!(store.type_parameter(bool_parameter).value_classifier, Some(bool_));
        assert_ne!(store.parameter_form(int_parameter), store.parameter_form(bool_parameter));
    }

    #[test]
    fn declaration_binder_variance_changes_advance_relation_authority() {
        let mut store = TypeStore::new();
        let declaration = test_decl("VarianceEpoch");
        let owner = TypeParameterOwner::Declaration(declaration.clone());
        let initial = TypeParameterData::new(owner, 0, "T", KindId::TYPE);
        let original = store.intern_type_parameter(initial.clone());
        let first_epoch = store.variance_epoch();
        assert_eq!(store.intern_type_parameter(initial.clone()), original);
        assert_eq!(store.variance_epoch(), first_epoch);
        let mut changed = initial.clone();
        changed.variance = Variance::Covariant;
        let replacement = store.intern_type_parameter(changed.clone());
        assert_ne!(replacement, original);
        assert_ne!(store.variance_epoch(), first_epoch);
        assert_eq!(store.get_parameter_variance(&declaration, 0), Some(Variance::Covariant));
        let changed_epoch = store.variance_epoch();
        assert_eq!(store.intern_type_parameter(changed), replacement);
        assert_eq!(store.variance_epoch(), changed_epoch);
        assert_eq!(store.intern_type_parameter(initial), original);
        assert_ne!(store.variance_epoch(), changed_epoch);
        assert_eq!(store.get_parameter_variance(&declaration, 0), Some(Variance::Invariant));
    }

    #[test]
    fn nominal_interning_is_canonical() {
        let mut store = TypeStore::new();
        let decl = test_decl("User");
        let t1 = store.nominal(decl.clone());
        let t2 = store.nominal(decl);
        assert_eq!(t1, t2);
    }

    #[test]
    fn union_normalization_flattens_deduplicates_and_sorts() {
        let mut store = TypeStore::new();
        let d_a = test_decl("A");
        let d_b = test_decl("B");
        let d_c = test_decl("C");
        let t_a = store.nominal(d_a);
        let t_b = store.nominal(d_b);
        let t_c = store.nominal(d_c);

        let u1 = store.union(&[t_a, t_b]);
        let u2 = store.union(&[t_b, t_a]);
        assert_eq!(u1, u2, "union order invariant");

        let u3 = store.union(&[u1, t_c]);
        let u4 = store.union(&[t_c, t_a, t_b, t_a]);
        assert_eq!(u3, u4, "nested and duplicated union invariant");

        let with_never = store.union(&[t_a, store.never()]);
        assert_eq!(with_never, t_a, "never removed from nonempty union");

        let empty_union = store.union(&[]);
        assert_eq!(empty_union, store.never(), "empty union is never");
    }

    #[test]
    fn empty_tuple_normalizes_to_unit() {
        let mut store = TypeStore::new();
        assert_eq!(store.tuple(Box::new([])), store.unit());
    }

    #[test]
    fn open_kinded_lanes_reassemble_exact_open_tuple_shape() {
        let mut store = TypeStore::new();
        let positional_head = store.nominal(test_decl("OpenLanePosHead"));
        let positional_tail = store.nominal(test_decl("OpenLanePosTail"));
        let labeled_head = store.nominal(test_decl("OpenLaneLabelHead"));
        let labeled_tail = store.nominal(test_decl("OpenLaneLabelTail"));

        let positionals = store
            .open_type_pack(vec![positional_head].into_boxed_slice(), AnonymousTupleRemainder::Typed(positional_tail))
            .expect("open positional lane");
        let labeled = store
            .open_labeled_type_pack(
                vec![LabeledTypePackElement {
                    label: "name".into(),
                    element: labeled_head,
                }]
                .into_boxed_slice(),
                AnonymousTupleRemainder::Typed(labeled_tail),
            )
            .expect("open labeled lane");

        assert_eq!(store.kind_of(positionals), KindId::TYPE_PACK);
        assert_eq!(store.kind_of(labeled), KindId::LABELED_TYPE_PACK);

        let assembled = store.tuple_from_packs(positionals, labeled).expect("open Tuple from kinded lanes");
        let expected = store
            .try_open_tuple(
                vec![
                    TupleTypeElement::unlabeled(positional_head),
                    TupleTypeElement::labeled("name".into(), labeled_head),
                ]
                .into_boxed_slice(),
                AnonymousTupleRemainder::Typed(positional_tail),
                AnonymousTupleRemainder::Typed(labeled_tail),
            )
            .expect("canonical open Tuple");
        assert_eq!(assembled, expected);

        let TypeData::Tuple(tuple) = store.get(assembled) else {
            panic!("open kinded lanes must materialize as a proper Tuple");
        };
        assert_eq!(tuple.positional_remainder, AnonymousTupleRemainder::Typed(positional_tail));
        assert_eq!(tuple.labeled_remainder, AnonymousTupleRemainder::Typed(labeled_tail));
    }

    #[test]
    fn open_kinded_lane_bottom_tail_normalizes_closed() {
        let mut store = TypeStore::new();
        let head = store.nominal(test_decl("OpenLaneClosedHead"));
        let never = store.never();
        let positionals = store
            .open_type_pack(vec![head].into_boxed_slice(), AnonymousTupleRemainder::Typed(never))
            .expect("bottom tail normalizes");
        assert!(matches!(store.get(positionals), TypeData::TypePack(elements) if elements.as_ref() == [head]));
    }

    #[test]
    fn complete_pack_reassembles_only_its_own_intrinsic_lanes() {
        use super::super::type_member::TypeMemberDeclarationId;

        let mut store = TypeStore::new();
        let owner = test_decl("PackOwner");
        let pack = |store: &mut TypeStore, index, name| {
            let parameter = store.intern_type_parameter(TypeParameterData::new(
                TypeParameterOwner::Declaration(owner.clone()),
                index,
                name,
                KindId::COMPLETE_TYPE_PACK,
            ));
            store.parameter_form(parameter)
        };
        let first = pack(&mut store, 0, "First");
        let second = pack(&mut store, 1, "Second");
        let first_pos = store.project_positionals(first).expect("positional lane");
        let first_lab = store.project_labeled(first).expect("labeled lane");
        let second_lab = store.project_labeled(second).expect("second labeled lane");

        let complete_pack_owner = crate::core_surface::StructuralDomainUniverseIds::canonical().complete_type_pack.clone();
        let positionals_selector = TypeMemberSelector::named("Positionals");
        let labeled_selector = TypeMemberSelector::named("Labeled");
        let positionals_member = TypeMemberDeclarationId::new(complete_pack_owner.clone(), positionals_selector.clone());
        let labeled_member = TypeMemberDeclarationId::new(complete_pack_owner, labeled_selector.clone());
        let source_projection =
            |store: &mut TypeStore, subject: TypeId, selector: TypeMemberSelector, source_declaration: Option<TypeMemberDeclarationId>, kind: KindId| {
                store.type_member_projection(
                    TypeLevelProjection {
                        subject: ProjectionSubject::Type(subject),
                        selector,
                        arguments: Box::new([]),
                        source_declaration,
                        viewer: None,
                    },
                    kind,
                )
            };
        let source_pos = source_projection(
            &mut store,
            first,
            positionals_selector.clone(),
            Some(positionals_member.clone()),
            KindId::TYPE_PACK,
        );
        let source_lab = source_projection(
            &mut store,
            first,
            labeled_selector.clone(),
            Some(labeled_member.clone()),
            KindId::LABELED_TYPE_PACK,
        );

        // Internal projections preserve the established round trip.
        assert_eq!(store.complete_type_pack(first_pos, first_lab).expect("internal lanes"), first);
        // Published source members obey the same law while retaining their identity.
        assert_eq!(store.complete_type_pack(source_pos, source_lab).expect("source-backed lanes"), first);
        assert_eq!(
            store.complete_type_pack(first_pos, source_lab).expect("internal positional + source labeled"),
            first
        );
        assert_eq!(
            store.complete_type_pack(source_pos, first_lab).expect("source positional + internal labeled"),
            first
        );
        assert_ne!(source_pos, first_pos, "source declaration remains part of projection identity");
        assert_ne!(source_lab, first_lab, "source declaration remains part of projection identity");
        let TypeData::TypeMemberProjection(source_pos_data) = store.get(source_pos) else {
            panic!("expected source-backed positional projection");
        };
        assert_eq!(source_pos_data.source_declaration.as_ref(), Some(&positionals_member));
        let TypeData::TypeMemberProjection(source_lab_data) = store.get(source_lab) else {
            panic!("expected source-backed labeled projection");
        };
        assert_eq!(source_lab_data.source_declaration.as_ref(), Some(&labeled_member));

        // A pair over distinct subjects is not congruent.
        assert_eq!(store.canonical_complete_pack_subject(first_pos, second_lab), None);
        assert_ne!(store.complete_type_pack(first_pos, second_lab).expect("distinct lanes"), first);

        // User-owned members with the same selector spelling are not intrinsic lanes.
        let foreign_owner = test_decl("ForeignPack");
        let foreign_pos = source_projection(
            &mut store,
            first,
            positionals_selector.clone(),
            Some(TypeMemberDeclarationId::new(foreign_owner.clone(), positionals_selector.clone())),
            KindId::TYPE_PACK,
        );
        let foreign_lab = source_projection(
            &mut store,
            first,
            labeled_selector.clone(),
            Some(TypeMemberDeclarationId::new(foreign_owner, labeled_selector.clone())),
            KindId::LABELED_TYPE_PACK,
        );
        assert_eq!(store.canonical_complete_pack_subject(foreign_pos, foreign_lab), None);
        assert_ne!(store.complete_type_pack(foreign_pos, foreign_lab).expect("user-owned lanes"), first);

        // Intrinsic lane recognition is constrained by the declared result kind and arity.
        let wrong_kind_pos = store.type_member_projection(
            TypeLevelProjection {
                subject: ProjectionSubject::Type(first),
                selector: positionals_selector.clone(),
                arguments: Box::new([]),
                source_declaration: None,
                viewer: None,
            },
            KindId::TYPE,
        );
        assert_eq!(store.canonical_complete_pack_subject(wrong_kind_pos, first_lab), None);

        let unit = store.unit();
        let argument_pos = store.type_member_projection(
            TypeLevelProjection {
                subject: ProjectionSubject::Type(first),
                selector: positionals_selector,
                arguments: vec![super::super::type_member::TypeMemberArgument::Type(unit)].into_boxed_slice(),
                source_declaration: None,
                viewer: None,
            },
            KindId::TYPE_PACK,
        );
        assert_eq!(store.canonical_complete_pack_subject(argument_pos, first_lab), None);
    }

    #[test]
    fn associated_projection_interning_uses_trait_and_requirement_identity() {
        let mut store = TypeStore::new();
        let subject = store.nominal_type(test_decl("Subject"));
        let first_trait = test_decl("First");
        let second_trait = test_decl("Second");
        let first_requirement = AssociatedTypeRequirementId::new(first_trait.clone(), 0);
        let second_requirement = AssociatedTypeRequirementId::new(second_trait.clone(), 0);
        let first_ref = TraitRef::new(first_trait, Vec::<TypeId>::new().into_boxed_slice());
        let second_ref = TraitRef::new(second_trait, Vec::<TypeId>::new().into_boxed_slice());

        let first = store.associated_projection(subject, first_ref.clone(), first_requirement.clone());
        assert_eq!(first, store.associated_projection(subject, first_ref, first_requirement));
        assert_ne!(first, store.associated_projection(subject, second_ref, second_requirement));
        assert_eq!(store.kind_of(first), KindId::TYPE);
    }

    #[test]
    fn associated_projection_structural_materialization_rewrites_subject_only() {
        let mut store = TypeStore::new();
        let owner = test_decl("Iter");
        let self_type = store.self_type(SelfTypeTerm {
            owner: owner.clone(),
            side: DispatchSide::Instance,
            role: SelfRole::InstanceType,
        });
        let subject = store.nominal_type(test_decl("List"));
        let requirement = AssociatedTypeRequirementId::new(owner.clone(), 0);
        let projection = store.associated_projection(self_type, TraitRef::new(owner, Vec::<TypeId>::new().into_boxed_slice()), requirement.clone());
        let nested = store.tuple(vec![TupleTypeElement::unlabeled(projection)].into_boxed_slice());
        let mut environment = TypeEnvironment::new();
        environment.bind_self(subject).expect("type projection environment is source mutable");
        let materialized = TypeView::new(nested, environment).materialize(&mut store);
        let TypeData::Tuple(elements) = store.get(materialized) else {
            panic!("expected tuple")
        };
        let TypeData::AssociatedProjection(projected) = store.get(elements.elements[0].ty) else {
            panic!("expected projection")
        };
        assert_eq!(projected.subject, subject);
        assert_eq!(projected.requirement, requirement);
    }

    #[test]
    fn const_int_is_canonical_static_data_and_not_a_proper_type() {
        let mut store = TypeStore::new();

        let first = store.const_int(7);
        let second = store.const_int(7);
        assert_eq!(first, second);
        assert_eq!(store.kind_of(first), store.static_domain_kind(store.const_int_domain()));
        assert!(matches!(store.get_kind(store.kind_of(first)), KindData::StaticDomain(_)));
        assert_eq!(store.proper_type(first), Err(store.kind_of(first)));
    }

    #[test]
    fn nominal_static_domains_and_constructors_are_canonical_and_validated() {
        let mut store = TypeStore::new();
        let declaration = test_decl("Shape");
        let other_declaration = test_decl("OtherShape");
        let domain = store.nominal_static_domain(declaration.clone());
        let same_domain = store.nominal_static_domain(declaration.clone());
        let other_domain = store.nominal_static_domain(other_declaration);
        assert_eq!(domain, same_domain);
        assert_ne!(domain, other_domain);

        let const_int = store.const_int(3);
        let parameter_kinds = vec![store.kind_of(const_int)].into_boxed_slice();
        let constructor = store.intern_static_constructor(domain, declaration, "Point", parameter_kinds);
        let same_constructor = store.intern_static_constructor(domain, test_decl("Shape"), "Point", vec![store.kind_of(const_int)].into_boxed_slice());
        assert_eq!(constructor, same_constructor);

        let formed = store
            .static_data(domain, constructor, vec![StaticArgument::Term(const_int)].into_boxed_slice())
            .expect("matching static constructor arguments should form");
        let formed_again = store
            .static_data(domain, constructor, vec![StaticArgument::Term(const_int)].into_boxed_slice())
            .expect("matching static constructor arguments should be canonical");
        assert_eq!(formed, formed_again);
        assert!(matches!(store.get(formed), TypeData::StaticData(_)));
        assert!(matches!(store.get_kind(store.kind_of(formed)), KindData::StaticDomain(_)));

        assert!(matches!(
            store.static_data(domain, constructor, Box::new([])),
            Err(StaticDataFormationError::ArityMismatch { expected: 1, actual: 0 })
        ));
        assert!(matches!(
            store.static_data(other_domain, constructor, vec![StaticArgument::Term(const_int)].into_boxed_slice()),
            Err(StaticDataFormationError::DomainMismatch { .. })
        ));
        let runtime_type = store.nominal_type(test_decl("Runtime"));
        assert!(matches!(
            store.static_data(domain, constructor, vec![StaticArgument::Term(runtime_type)].into_boxed_slice()),
            Err(StaticDataFormationError::ArgumentKindMismatch { index: 0, .. })
        ));
    }

    #[test]
    fn associated_static_domain_identity_is_stable_and_specialization_is_canonical() {
        let mut store = TypeStore::new();
        let declaration = AssociatedStaticDomainDeclarationId::new(test_decl("Container"), "State");
        let int = store.nominal_type(test_decl("Int"));
        let string = store.nominal_type(test_decl("String"));

        let int_domain = store.associated_static_domain(declaration.clone(), vec![StaticArgument::Term(int)].into_boxed_slice());
        let same_int_domain = store.associated_static_domain(declaration.clone(), vec![StaticArgument::Term(int)].into_boxed_slice());
        let string_domain = store.associated_static_domain(declaration.clone(), vec![StaticArgument::Term(string)].into_boxed_slice());

        assert_eq!(int_domain, same_int_domain);
        assert_ne!(int_domain, string_domain);
        assert_eq!(
            store.static_domain(int_domain),
            Some(&StaticDomainData::Associated {
                declaration: declaration.clone(),
                owner_arguments: vec![StaticArgument::Term(int)].into_boxed_slice(),
            })
        );
        assert_eq!(declaration.owner.name.as_ref(), "Container");
        assert_eq!(declaration.name.as_ref(), "State");

        let owner = test_decl("RowOwner");
        let kind = store.arrow_kind_from_kinds(&[KindId::TYPE, KindId::ROW_OF_TYPE], KindId::TYPE);
        let form = store.nominal_form(owner.clone(), kind);
        let row = store.record_row_checked(Vec::new(), RecordRowTail::Closed).expect("closed row");
        let applied = store
            .apply_static_form(form, &[StaticArgument::Term(int), StaticArgument::RecordRow(row)])
            .expect("heterogeneous owner application");
        assert_eq!(
            store.applied_nominal_static_parts(applied),
            Some((owner, vec![StaticArgument::Term(int), StaticArgument::RecordRow(row)]))
        );
    }

    #[test]
    fn type_lambda_record_fields_application_splices_rows_and_rebases_fixed_prefix() {
        use crate::field_key::FieldKey;
        use crate::types::parameter::GenericParameterMode;
        use crate::types::row::StructuralMemberPresence;
        use crate::types::type_lambda::{ScopedOpenRecord, ScopedRecordField, ScopedRecordTail, ScopedTypeData};

        let mut store = TypeStore::new();
        let int = store.nominal_type(test_decl("Int"));
        let string = store.nominal_type(test_decl("String"));
        let bound = store.arena_mut().intern_scoped(ScopedTypeData::Bound { depth: 0, index: 0 });
        let body = store.arena_mut().intern_scoped(ScopedTypeData::OpenRecord(ScopedOpenRecord {
            fields: vec![ScopedRecordField {
                key: FieldKey::symbol("id"),
                ty: bound,
                presence: StructuralMemberPresence::Required,
            }]
            .into_boxed_slice(),
            tail: ScopedRecordTail::Bound { depth: 0, index: 1 },
        }));
        let lambda = store.arena_mut().intern_lambda_with_modes(
            vec![KindId::TYPE, KindId::RECORD_ROW].into_boxed_slice(),
            vec![GenericParameterMode::Single, GenericParameterMode::LabeledPack].into_boxed_slice(),
            body,
            KindId::TYPE,
            None,
        );
        let form = store.type_lambda(lambda);
        let field = |name, ty, presence| RecordTypeField {
            key: FieldKey::symbol(name),
            ty,
            presence,
        };
        let id = field("id", int, StructuralMemberPresence::Required);
        let z = field("z", int, StructuralMemberPresence::Required);
        let a = field("a", string, StructuralMemberPresence::Optional);
        let row = store.record_row_checked(vec![z.clone(), a.clone()], RecordRowTail::Closed).unwrap();
        let expected = store.record_row_type_checked(vec![id.clone(), a, z], RecordRowTail::Closed).unwrap();

        assert_eq!(
            store
                .apply_static_form(form, &[StaticArgument::Term(int), StaticArgument::RecordRow(row)])
                .unwrap(),
            expected
        );
        let partial = store.apply_type_form(form, &[int]).unwrap();
        assert_eq!(store.apply_static_form(partial, &[StaticArgument::RecordRow(row)]).unwrap(), expected);

        let empty = store.record_row_checked(Vec::new(), RecordRowTail::Closed).unwrap();
        let prefix = store.record_row_type_checked(vec![id.clone()], RecordRowTail::Closed).unwrap();
        assert_eq!(store.apply_static_form(partial, &[StaticArgument::RecordRow(empty)]).unwrap(), prefix);

        let duplicate = store.record_row_checked(vec![id], RecordRowTail::Closed).unwrap();
        assert!(matches!(
            store.apply_static_form(partial, &[StaticArgument::RecordRow(duplicate)]),
            Err(TypeApplicationError::MalformedLambda)
        ));
        assert!(matches!(
            store.apply_static_form(partial, &[StaticArgument::Term(expected)]),
            Err(TypeApplicationError::ArgumentKindMismatch {
                expected: KindId::RECORD_ROW,
                actual: KindId::TYPE,
                ..
            })
        ));
    }

    #[test]
    fn type_classifiers_and_type_forms_roundtrip_and_split() {
        let mut store = TypeStore::new();
        let type_classifier = store.type_classifier();
        assert_eq!(store.kind_of(type_classifier), KindId::TYPE);
        assert_eq!(type_classifier, TypeId(0));

        // split_classifier(type_form(k)) == Kind(k) for TYPE
        assert_eq!(
            store.split_classifier(type_classifier),
            crate::static_domain::StaticValueDomain::Kind(KindId::TYPE)
        );

        // split_classifier for arrow
        let arrow_kind = store.arrow_kind_from_kinds(&[KindId::TYPE], KindId::TYPE);
        let arrow_form = store.type_form(arrow_kind);
        assert_eq!(store.split_classifier(arrow_form), crate::static_domain::StaticValueDomain::Kind(arrow_kind));

        // split_classifier for Parameter kind
        let param_id = store.intern_type_parameter(crate::types::parameter::TypeParameterData {
            owner: crate::types::parameter::TypeParameterOwner::Declaration(test_decl("Owner")),
            index: 0,
            name: "K".into(),
            kind: KindId::TYPE,
            value_classifier: None,
            variance: crate::types::Variance::Invariant,
            mode: crate::types::parameter::GenericParameterMode::Single,
            source: None,
        });
        let param_kind = store.intern_kind(KindData::Parameter(param_id));
        let param_form = store.type_form(param_kind);
        assert_eq!(store.split_classifier(param_form), crate::static_domain::StaticValueDomain::Kind(param_kind));

        // split_classifier(Int) == ValueType(Int)
        let int = store.nominal_type(test_decl("Int"));
        assert_eq!(store.split_classifier(int), crate::static_domain::StaticValueDomain::ValueType(int));

        // type_form interns once
        let form1 = store.type_form(KindId::TYPE);
        let form2 = store.type_form(KindId::TYPE);
        assert_eq!(form1, form2);
        assert_eq!(form1, type_classifier);
    }
}

/// Portable type-graph conversion is a child of its owning store boundary.
#[path = "artifact.rs"]
pub mod artifact;
