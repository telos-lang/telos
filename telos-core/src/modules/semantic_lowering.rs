//! Semantic-to-Codegen Lowering Projection (Part 4).
//!
//! Bridges the formal `SemanticSnapshot` products to compact, immutable,
//! backend-facing lowering specifications attached by `LoweringSite` keys.

use crate::typing::{RuntimeCallEnvironmentRecipe, RuntimeTypeRecipe, RuntimeTypeRef};
use std::collections::BTreeMap;
use std::collections::BTreeSet;
use std::sync::Arc;
use telos_ast::ast::{InterpolationSiteId, MemberBody};
use telos_common::range::SourceRange;
use telos_common::selector::Selector;
use telos_modules::{DeclarationId, ModuleId, SourceId};
use telos_semantic::associated::AssociatedMemberId;
use telos_semantic::checker::associated::{
    AssociatedResolution, AssociatedResolutionKind, BehavioralFamilySpec, CallableReferenceResolution, CallableReferenceResolutionKind, FamilyApplicationKind,
    FamilyApplicationResolution, FamilyApplicationSelection,
};
use telos_semantic::enum_semantics::VariantShape;
use telos_semantic::identity::{
    BindingId, CallableId, DataComponentId, DataConstructorId, ExpressionId, ImplId, InvocationTargetId, SemanticTargetId, VariantFieldId, VariantId,
};
use telos_semantic::snapshot::SemanticSnapshot;
use telos_semantic::types::denotation::{AssociatedValueDenotation, SemanticDenotation};
use telos_semantic::types::family::{FamilyMemberTypeKind, FamilyOperationShape};
use telos_semantic::types::id::TypeId;
use telos_semantic::types::store::{TypeData, TypeStore};
use telos_type_meta::type_node::TypeNodeId;
use thiserror::Error;

// One immutable lookup pass per module, created only for nonempty attachments.
type BindingOccurrenceIndex<'a> = BTreeMap<&'a telos_semantic::identity::SourceSiteId, Vec<(usize, SourceRange)>>;

fn index_binding_occurrences(occurrences: &telos_semantic::source_index::OccurrenceIndex) -> BindingOccurrenceIndex<'_> {
    let mut index = BindingOccurrenceIndex::new();
    for (ordinal, occurrence) in occurrences.all().iter().enumerate() {
        if let Some(SemanticTargetId::Binding(site)) = occurrences.target_for(&occurrence.site) {
            index.entry(site).or_default().push((ordinal, occurrence.range));
        }
    }
    index
}

fn ordered_binding_occurrences(
    index: &BindingOccurrenceIndex<'_>,
    bindings: &BTreeMap<&telos_semantic::identity::SourceSiteId, BindingId>,
) -> Vec<(usize, SourceRange, BindingId)> {
    let mut rows = Vec::new();
    for (site, binding) in bindings {
        if let Some(occurrences) = index.get(site) {
            rows.extend(occurrences.iter().map(|&(ordinal, range)| (ordinal, range, *binding)));
        }
    }
    // Distinct target sites may share a range; preserve the original last write.
    rows.sort_unstable_by_key(|row| row.0);
    rows
}

/// Classification of an AST expression site for lowering attachment.
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub enum LoweringSiteKind {
    AssociatedLookup,
    AssociatedInvoke,
    CallableReference,
    FamilyApplication,
    Match,
    ConditionalInvoke,
    /// Conditional member of a bilateral operator's non-selected orientation.
    AlternateConditionalInvoke,
    TraitInvoke,
    TraitRequirementInvoke,
    ExistentialRequirementInvoke,
    ExistentialPack,
    IfLetPattern,
    WhileLetPattern,
    ForLanePattern,
    DeclarationPattern,
    MatchTest,
    ResolvedInvoke,
}

/// Compiler-facing lowering attachment key.
/// Keyed by source identity, source range, and site kind (no semantic IDs in AST).
#[derive(Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct LoweringSite {
    pub source: SourceId,
    pub range: SourceRange,
    pub kind: LoweringSiteKind,
    /// Parser-local identity for generated interpolation getters whose public
    /// source range is shared by sibling holes.
    pub interpolation_site: Option<InterpolationSiteId>,
}

impl LoweringSite {
    pub fn new(source: SourceId, range: SourceRange, kind: LoweringSiteKind) -> Self {
        Self {
            source,
            range,
            kind,
            interpolation_site: None,
        }
    }

    pub fn for_expression(source: SourceId, expression: &telos_semantic::checker::analysis::ExpressionAnalysis, kind: LoweringSiteKind) -> Self {
        Self {
            source,
            range: expression.range,
            kind,
            interpolation_site: expression.interpolation_site,
        }
    }

    pub fn call_environment_site(&self) -> CallEnvironmentSite {
        self.interpolation_site
            .map_or_else(|| CallEnvironmentSite::source_range(self.range), CallEnvironmentSite::interpolation)
    }
}

/// Exact compiler attachment identity for a call-environment recipe.
/// Ordinary source calls use their range; generated interpolation getters use
/// their parser-local syntax-site ID while retaining the whole-string range
/// for diagnostics and emitted bytecode.
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub enum CallEnvironmentSite {
    SourceRange(SourceRange),
    Interpolation(InterpolationSiteId),
}

/// Which operand orientation owns one bilateral executable send-site row.
///
/// The bytecode instruction remains unchanged; the compiler uses this key to
/// project the two typed-call boundaries onto their distinct instruction
/// positions before the VM attaches the rows to the chunk.
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub enum BilateralOrientation {
    Direct,
    Reflected,
}

/// Rich compiler-facing attachment key for a semantically proven
/// runtime-intrinsic site.
///
/// Preserves full [`LoweringSite`] provenance plus optional bilateral
/// orientation so distinct direct/reflected edges sharing one source range
/// never collide.
#[derive(Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct RuntimeIntrinsicSiteKey {
    pub site: LoweringSite,
    pub orientation: Option<BilateralOrientation>,
}

/// Compiler-facing semantic lowering specification for one runtime-intrinsic
/// site (opt.proof.runtime-intrinsic-identity-and-proof).
///
/// The compiler consumes this fact verbatim; it never re-discovers intrinsic
/// eligibility from selector spelling or runtime heuristics.
#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) struct CertifiedWrapperLoweringEntry {
    pub(crate) certificate: telos_compiler_artifact::executable::wrapper::PortableRuntimeIntrinsicWrapperCertificateV1,
    pub(crate) delegated_callable: CallableId,
    pub(crate) shape: telos_common::runtime_intrinsic::RuntimeIntrinsicFastShape,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct RuntimeIntrinsicLoweringSpec {
    pub operation: telos_common::runtime_intrinsic::RuntimeIntrinsicOperation,
    pub callable: CallableId,
    pub representation: telos_common::runtime_intrinsic::RuntimeRepresentationProof,
    pub authority: telos_common::runtime_intrinsic::RuntimeIntrinsicAuthoritySpec,
    pub coverage: telos_common::runtime_intrinsic::RuntimeIntrinsicCoverage,
    pub native_key: Option<telos_native_meta::PrimitiveKey>,
    pub orientation: Option<BilateralOrientation>,
    pub wrapper_certificate: Option<telos_compiler_artifact::executable::wrapper::PortableRuntimeIntrinsicWrapperCertificateV1>,
}

impl CallEnvironmentSite {
    pub const fn source_range(range: SourceRange) -> Self {
        Self::SourceRange(range)
    }

    pub const fn interpolation(site: InterpolationSiteId) -> Self {
        Self::Interpolation(site)
    }

    pub fn for_expression(expression: &telos_semantic::checker::analysis::ExpressionAnalysis) -> Self {
        expression
            .interpolation_site
            .map_or_else(|| Self::source_range(expression.range), Self::interpolation)
    }

    pub fn stable_label(self) -> String {
        match self {
            Self::SourceRange(range) => format!("{}-{}", range.start, range.end),
            Self::Interpolation(site) => format!("interpolation-{}", site.get()),
        }
    }
}

/// Executable rest lane handling mode.
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub enum ExecutableRestMode {
    None,
    Positional,
    Labeled,
    Complete,
}

/// Exact resolved invocation target specification.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum ExecutableInvocationTarget {
    Behavioral {
        lookup_owner: DeclarationId,
        callable: CallableId,
        operation: FamilyOperationShape,
        rest_mode: ExecutableRestMode,
    },
    VariantConstructor {
        variant: VariantId,
    },
    DataConstructor {
        constructor: DataConstructorId,
        construction: Arc<DataConstructionLoweringSpec>,
    },
    DataComponent {
        component: DataComponentId,
        logical_index: u32,
    },
    /// First-class direct target for compiler-owned console intrinsics
    /// (`&print`, `&eprint`, `&dbg`, `&pprint`, `&epprint`, `&format`, `&pformat`).
    Intrinsic {
        callable: CallableId,
        intrinsic: telos_semantic::console_intrinsic::ConsoleIntrinsicId,
    },
}

/// Semantic executable projection of a type-form expression. An ordinary
/// nominal form uses its class object, whereas a proper nominal application
/// retains its arguments in a reified descriptor outside class-side dispatch.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum RuntimeTypeFormValueSpec {
    ClassObject {
        declaration: DeclarationId,
    },
    /// An applied form retains its denotation in ordinary value position,
    /// while a certified class-side receiver uses the origin class. A missing
    /// recipe prevents value emission; it must never imply the erased origin.
    ReifiedApplication {
        declaration: DeclarationId,
        recipe: Option<RuntimeTypeRecipe>,
    },
    /// A generic parameter classified by a static value domain. Runtime
    /// execution loads the exact static value binding, never a TypeDescriptor
    /// approximation of the value.
    StaticValueParameter {
        parameter: telos_type_meta::StableTypeParameterRef,
    },
    /// Stable proper-type runtime parameter identity. In class-side receiver
    /// position this resolves to the nominal class object bound to `parameter`;
    /// in ordinary value position it reifies the exact bound runtime type.
    TypeParameter {
        parameter: telos_type_meta::StableTypeParameterRef,
        recipe: Option<RuntimeTypeRecipe>,
    },
    /// Structural, compound, higher-kinded, or exact-case type form reified
    /// through `Bytecode::ReifyTypeForm` in value position.
    ReifiedTypeForm {
        recipe: Option<RuntimeTypeRecipe>,
    },
    StaticOnlyProjection {
        projection: telos_semantic::types::id::TypeId,
    },
}

/// Target of a member entry in an executable family descriptor.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum ExecutableFamilyTarget {
    Singleton {
        variant: VariantId,
        construction: Option<Arc<VariantConstructionLoweringSpec>>,
    },
    Behavioral {
        target: ExecutableInvocationTarget,
    },
    VariantConstructor {
        variant: VariantId,
        construction: Option<Arc<VariantConstructionLoweringSpec>>,
    },
    DataConstructor {
        constructor: DataConstructorId,
        construction: Arc<DataConstructionLoweringSpec>,
    },
    DataComponent {
        component: DataComponentId,
        logical_index: u32,
    },
}

/// One executable member entry in a frozen family descriptor.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ExecutableFamilyEntry {
    pub operation: FamilyOperationShape,
    pub member_kind: FamilyMemberTypeKind,
    pub target: ExecutableFamilyTarget,
}

/// Frozen executable family descriptor.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct ExecutableFamilyDescriptor {
    pub entries: Box<[ExecutableFamilyEntry]>,
}

/// Candidate for dynamic family pack invocation.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ExecutableFamilyCandidate {
    pub operation: FamilyOperationShape,
    pub target: Option<ExecutableInvocationTarget>,
}

/// Candidate set for dynamic family pack invocation.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct ExecutableFamilyCandidateSet {
    pub candidates: Box<[ExecutableFamilyCandidate]>,
}

/// Immutable acquisition inventory entry. The callable identity authenticates
/// the admitted declaration; it is not a frozen runtime method handle.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ExecutableAcquiredFamilyMember {
    pub callable: CallableId,
    pub domain: telos_common::selector::SelectorDomain,
}

/// Semantic selection evidence for one conditional member retained by a
/// receiver-bound behavior family. The compiler turns the canonical callable
/// into a fallback method handle; it does not re-solve the impl domain.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ExecutableConditionalFamilyEntry {
    pub operation: FamilyOperationShape,
    pub impl_id: ImplId,
    pub callable: CallableId,
    pub declaring_owner: DeclarationId,
    pub side: telos_semantic::identity::DispatchSide,
    /// Semantic-owned exact environment recipe for the captured callable.
    pub call_environment_recipe: Option<Arc<RuntimeCallEnvironmentRecipe>>,
}

/// Variant construction lowering specification.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct VariantConstructionLoweringSpec {
    pub variant: VariantId,
    pub arity: u8,
    pub exact_type: Option<Arc<telos_type_meta::SemanticMetadataBundle>>,
    pub type_recipe: RuntimeTypeRecipe,
}

/// Lowering specification for an associated expression site.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum AssociatedLoweringSpec {
    /// Canonical singleton variant load (immediate value).
    SingletonLoad {
        variant: VariantId,
        construction: Option<Arc<VariantConstructionLoweringSpec>>,
    },
    /// Fresh constructor case allocation.
    ConstructVariant {
        variant: VariantId,
        arity: u8,
        construction: Option<Arc<VariantConstructionLoweringSpec>>,
    },
    /// Data object construction.
    ConstructData {
        constructor: DataConstructorId,
        arity: u8,
        construction: Arc<DataConstructionLoweringSpec>,
    },
    /// Data component projection.
    GetDataComponent { component: DataComponentId, logical_index: u32 },
    /// Checked case-owned slot read, not a callable activation.
    GetVariantSlot { field: VariantFieldId, slot: u16 },
    /// Exact projection of a specialization-only product slot. This has no
    /// declaration component identity and bypasses declaration-slot mapping.
    GetDataProductSlot { logical_index: u32 },
    GetTupleSlot {
        labeled: bool,
        index: u32,
        owner: Arc<telos_type_meta::identity::StableCallableRef>,
    },
    /// Direct resolved behavioral call (no hierarchy walk, no dNU).
    InvokeResolvedAssociated { target: ExecutableInvocationTarget, arity: u8 },
    /// Exact behavioral member reification as BoundMethod.
    MakeResolvedBoundMethod { target: ExecutableInvocationTarget },
    /// Exact variant constructor reification as closure thunk.
    MakeVariantConstructorThunk {
        variant: VariantId,
        operation: FamilyOperationShape,
        construction: Option<Arc<VariantConstructionLoweringSpec>>,
    },
    /// Exact data constructor reification as closure thunk.
    MakeDataConstructorThunk {
        constructor: DataConstructorId,
        operation: FamilyOperationShape,
        construction: Arc<DataConstructionLoweringSpec>,
    },
    /// Exact data component reification as closure thunk.
    MakeDataComponentThunk { component: DataComponentId, logical_index: u32 },
    /// Frozen whole-family capture.
    MakeAssociatedFamily { descriptor: Arc<ExecutableFamilyDescriptor> },
    /// Dynamic associated invocation over frozen candidate set.
    DynamicInvoke { candidates: Box<[ExecutableFamilyCandidate]> },
    /// `P::Sel`: the exact selector of the ground call key bound to stable
    /// type parameter `P` in the active runtime type environment.
    LoadCallKeySelector { parameter: telos_type_meta::StableTypeParameterRef },
}

/// Canonical data component lowering specification.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct DataComponentLoweringSpec {
    pub id: DataComponentId,
    pub local_name: Box<str>,
    pub logical_index: u32,
}

/// Data declaration lowering specification.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct DataDeclarationLoweringSpec {
    pub owner: DeclarationId,
    /// Fixed non-generic layouts may be registered at declaration time.
    /// Shape-generic declarations defer every concrete layout to construction.
    pub layout: Option<crate::product::ProductLayoutSpec>,
    pub components: Box<[DataComponentLoweringSpec]>,
}

/// Canonical source declaration bound to an existing runtime structural owner.
/// The compiler uses this association to reuse the preinstalled Universe class.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct IntrinsicRuntimeFacadeLoweringSpec {
    pub declaration: DeclarationId,
    pub owner: telos_semantic::declarations::IntrinsicRuntimeOwner,
}

/// Data construction lowering specification.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct DataConstructionLoweringSpec {
    pub constructor: DataConstructorId,
    /// Source-compilation metadata used to establish the exact runtime root.
    /// Validated executable artifacts relocate the canonical `type_recipe`
    /// directly and therefore carry no duplicate metadata bundle here.
    pub exact_type: Option<Arc<telos_type_meta::SemanticMetadataBundle>>,
    /// Closed constructions can cache their descriptor. Generic source
    /// methods carry a template which is instantiated against the active
    /// runtime type environment at each construction site.
    pub type_recipe: RuntimeTypeRecipe,
    pub layout: crate::product::ProductLayoutSpec,
    pub argument_to_component: Box<[u32]>,
    /// Stable fixed-component ordinal to exact logical slot. Expanded fields
    /// have no stable declaration ordinal and are omitted from this map.
    pub component_to_logical: Box<[u32]>,
}

/// Recursive VM-facing recipe for a static constant that contains a declared
/// data value. The semantic descriptor remains the authority for values that
/// need no Data construction; this companion carries exact runtime recipes
/// only where a Data node occurs in the canonical static-value graph.
#[derive(Clone, Debug, PartialEq)]
pub enum StaticConstantRuntimeDescriptor {
    /// A subtree representable by the canonical semantic descriptor without
    /// any nested declared Data construction.
    Materialized(telos_semantic::materialization::MaterializationDescriptor),
    Sequence {
        kind: telos_semantic::materialization::SequenceMaterializationKind,
        elements: Arc<[StaticConstantRuntimeDescriptor]>,
    },
    Tuple(Arc<[StaticConstantRuntimeDescriptor]>),
    LabeledTuple {
        positionals: Arc<[StaticConstantRuntimeDescriptor]>,
        labeled: Arc<[(Arc<str>, StaticConstantRuntimeDescriptor)]>,
    },
    Record(Arc<[(telos_semantic::field_key::FieldKey, StaticConstantRuntimeDescriptor)]>),
    Pack {
        positionals: Arc<[StaticConstantRuntimeDescriptor]>,
        labeled: Arc<[(Arc<str>, StaticConstantRuntimeDescriptor)]>,
    },
    Variant {
        variant: VariantId,
        payload: Arc<[StaticConstantRuntimeDescriptor]>,
    },
    Data {
        construction: Arc<DataConstructionLoweringSpec>,
        components: Arc<[StaticConstantRuntimeDescriptor]>,
    },
    /// Identity-bearing static capability; its receiver is materialized
    /// recursively but the Family allocation itself is owner-cached.
    BoundFamily {
        allocation: telos_semantic::static_eval::StaticAllocationId,
        receiver: Arc<StaticConstantRuntimeDescriptor>,
        callable: CallableId,
    },
    LayoutSlot {
        application: telos_semantic::attribute_analysis::AttributeApplicationId,
        key: Arc<str>,
        dynamic_type: Option<RuntimeTypeRef>,
    },
    /// Ground reified type value or certified `TestOf<B>` carrier materialized
    /// from a static constant.
    TypeValue {
        recipe: RuntimeTypeRecipe,
        certify_test: bool,
    },
}

/// Lowering specification for an accepted member defined in an inherent `impl` block.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct InherentImplMemberLowering {
    pub callable: CallableId,
    pub source_member_index: usize,
    /// Canonical target field for a generated direct-field accessor. This is
    /// present only for accepted `via` members; the compiler uses it as the
    /// authorization/projection fact rather than rebuilding it from source.
    pub delegation_target_field: Option<Box<str>>,
}

/// Target entity of an inherent `impl` block.
#[derive(Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
pub enum InherentImplLoweringTarget {
    Declaration(DeclarationId),
    ExactEnumCase(VariantId),
}

/// Inherent `impl` declaration lowering specification.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct InherentImplLoweringSpec {
    pub id: ImplId,
    pub target: InherentImplLoweringTarget,
    pub members: Box<[InherentImplMemberLowering]>,
    pub is_conditional: bool,
}

/// Kind of an anonymous product construction whose shape is statically known.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum AnonymousProductConstructionKind {
    Tuple {
        positional_len: u32,
        labels: Box<[Box<str>]>,
    },
    Record {
        logical_keys: Box<[telos_semantic::field_key::FieldKey]>,
        source_to_logical: Box<[u32]>,
    },
    Pack {
        positional_len: u32,
        labels: Box<[Box<str>]>,
    },
}

/// Compiler-executable specification for a statically closed anonymous product.
///
/// Labels remain source-owned strings at this boundary. The VM interns them
/// exactly once while materializing the shared runtime shape; labels are never
/// pushed as component values for this construction path.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct AnonymousProductConstructionLoweringSpec {
    pub kind: AnonymousProductConstructionKind,
    pub layout: crate::product::ProductLayoutSpec,
    pub type_recipe: RuntimeTypeRecipe,
}

/// Lowering specification for a prefix-`&` callable reference.
#[allow(clippy::large_enum_variant)]
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum CallableReferenceLoweringSpec {
    /// Ordinary receiver-bound family capture. Runtime retains the captured
    /// receiver and performs live behavioral dispatch on future invocation.
    /// When `trait_invocation` is present, this exact Family carries proven
    /// trait-dispatch evidence and still constructs a live `Object::Family`.
    MakeBoundFamily {
        spec: BehavioralFamilySpec,
        /// Exact checked nominal `Family<P>` result retained on the runtime capability.
        result_type: Option<RuntimeTypeRecipe>,
        admitted_members: Box<[ExecutableAcquiredFamilyMember]>,
        conditional_members: Box<[ExecutableConditionalFamilyEntry]>,
        trait_invocation: Option<Box<TraitInvocationSpec>>,
        pattern_trait_invocations: Box<[(u16, TraitInvocationSpec)]>,
        pattern_assumed_invocations: Box<[(u16, TraitRequirementInvocationSpec)]>,
        pattern_existential_invocations: Box<[(u16, ExistentialRequirementInvocationSpec)]>,
    },
    /// Receiver-independent live family acquisition (`&Type#selector`). The
    /// inventory/evidence layout intentionally mirrors `MakeBoundFamily`, but
    /// emission never evaluates or captures a receiver.
    MakeUnboundFamily {
        spec: BehavioralFamilySpec,
        callable: bool,
        admitted_members: Box<[ExecutableAcquiredFamilyMember]>,
        conditional_members: Box<[ExecutableConditionalFamilyEntry]>,
        trait_invocation: Option<Box<TraitInvocationSpec>>,
        pattern_trait_invocations: Box<[(u16, TraitInvocationSpec)]>,
        pattern_assumed_invocations: Box<[(u16, TraitRequirementInvocationSpec)]>,
        pattern_existential_invocations: Box<[(u16, ExistentialRequirementInvocationSpec)]>,
    },
    /// Exact Family acquired from the caller's proven generic or abstract `Self` requirement slot.
    MakeAssumedFamily {
        invocation: TraitRequirementInvocationSpec,
        result_type: Option<RuntimeTypeRecipe>,
    },
    /// Exact Family acquired from an existential carrier's packed evidence.
    MakeExistentialFamily {
        invocation: ExistentialRequirementInvocationSpec,
        result_type: Option<RuntimeTypeRecipe>,
    },
    /// Exact associated behavioral member reification as a bound method.
    MakeResolvedBoundMethod { target: ExecutableInvocationTarget },
    /// Exact associated variant constructor reification as a closure thunk.
    MakeVariantConstructorThunk {
        variant: VariantId,
        operation: FamilyOperationShape,
        construction: Option<Arc<VariantConstructionLoweringSpec>>,
    },
    /// Exact associated data constructor reification as a closure thunk.
    MakeDataConstructorThunk {
        constructor: DataConstructorId,
        operation: FamilyOperationShape,
        construction: Arc<DataConstructionLoweringSpec>,
    },
    /// Exact associated data component reification as a closure thunk.
    MakeDataComponentThunk { component: DataComponentId, logical_index: u32 },
    /// Frozen associated family capture.
    MakeAssociatedFamily { descriptor: Arc<ExecutableFamilyDescriptor> },
}

/// Lowering specification for an application on a first-class family value.
#[derive(Clone, Debug, Eq, PartialEq)]
#[allow(clippy::large_enum_variant)]
pub enum FamilyApplicationLoweringSpec {
    /// Statically known operation invocation on family.
    Static {
        kind: FamilyApplicationKind,
        selector: Option<telos_common::selector::Selector>,
        operation: FamilyOperationShape,
        target: Option<ExecutableInvocationTarget>,
        arity: u8,
    },
    /// Dynamic pack invocation restricted to frozen candidates.
    DynamicPack {
        kind: FamilyApplicationKind,
        selector: Option<telos_common::selector::Selector>,
        candidates: Box<[ExecutableFamilyCandidate]>,
    },
}

/// Canonical payload field lowering specification.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct VariantFieldLoweringSpec {
    pub id: VariantFieldId,
    pub local_name: Box<str>,
    pub slot: u16,
}

/// Variant lowering specification.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct VariantLoweringSpec {
    pub id: VariantId,
    pub shape: VariantShape,
    pub payload_fields: Box<[VariantFieldLoweringSpec]>,
    pub layout: Option<crate::product::ProductLayoutSpec>,
}

/// Enum declaration lowering specification.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct EnumLoweringSpec {
    pub owner: DeclarationId,
    pub representation: crate::adt::RuntimeAdtRepresentation,
    pub variants: Box<[VariantLoweringSpec]>,
}

/// Executable binding specification for an arm or pattern context.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ExecutableBindingSpec {
    pub binding: telos_semantic::identity::BindingId,
    pub name: Box<str>,
    pub range: SourceRange,
}

/// Field projection for an exact variant candidate.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ExecutableFieldProjection {
    pub field_id: VariantFieldId,
    pub slot: u16,
    pub child: ExecutablePattern,
}

/// Exact resolved variant candidate in an executable pattern.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ExecutableVariantCandidate {
    pub variant: VariantId,
    pub fields: Box<[ExecutableFieldProjection]>,
}

/// One tuple coordinate retained for runtime pattern access. Labels stay
/// explicit even when semantic analysis also knows a canonical component slot.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum ExecutableTupleCoordinate {
    Positional { index: usize },
    Labeled { label: Box<str> },
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ExecutableTuplePatternEntry {
    pub coordinate: ExecutableTupleCoordinate,
    /// Canonical flat slot when semantic tuple shape is known. Runtime label
    /// reads still use `coordinate` to preserve exact-label lookup semantics.
    pub component_index: Option<usize>,
    pub child: ExecutablePattern,
}

/// Backend executable pattern structure.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum ExecutablePattern {
    Wildcard,
    Bool(bool),
    Char(char),
    Int(telos_semantic::scalar::StaticInt),
    String(Box<str>),
    Symbol(Box<str>),
    IntRange {
        lower: Option<telos_semantic::scalar::StaticInt>,
        upper: Option<telos_semantic::scalar::StaticInt>,
        inclusive_upper: bool,
    },
    CharRange {
        min_scalar: u32,
        max_scalar: u32,
    },
    /// Exact selector or wildcard/named/subscript selector pattern (`MATCH-I18`).
    SelectorPattern(telos_common::selector::SelectorPattern),
    Binding {
        binding_index: u32,
        name: Box<str>,
    },
    /// Positive semantic membership pattern `P is T` / `is T` / `(P is T) is U`.
    /// The operation is projected from the same checker classification as expression `is`.
    TypeTest {
        target_binding: Option<(Box<str>, SourceRange)>,
        operation: TypeTestLoweringOperation,
        inner: Box<ExecutablePattern>,
    },
    Variant {
        candidates: Box<[ExecutableVariantCandidate]>,
    },
    Product {
        owner: DeclarationId,
        membership: Option<Arc<crate::typing::membership::ReifiedTypeTestSpec>>,
        fields: Box<[(u16, ExecutablePattern)]>,
    },
    Or {
        alternatives: Box<[ExecutablePattern]>,
    },
    Tuple {
        entries: Box<[ExecutableTuplePatternEntry]>,
        pos_rest: Option<Box<ExecutablePattern>>,
        lab_rest: Option<Box<ExecutablePattern>>,
        complete_rest: Option<Box<ExecutablePattern>>,
    },
    List {
        owner_mask: u8,
        elements: Box<[ExecutablePattern]>,
        rest: Option<Box<ExecutablePattern>>,
    },
    Record {
        entries: Box<[(telos_semantic::field_key::FieldKey, ExecutablePattern)]>,
        rest: Option<Box<ExecutablePattern>>,
    },
    Map {
        mode: telos_semantic::match_semantics::MapPatternMode,
        entries: Box<[(telos_ast::ast::MapPatternKey, ExecutablePattern)]>,
    },
}

/// Executable match arm lowering specification.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ExecutableMatchArm {
    pub arm_index: u32,
    pub pattern: ExecutablePattern,
    pub bindings: Box<[ExecutableBindingSpec]>,
    pub guard: Option<telos_semantic::match_semantics::GuardClassification>,
}

/// Match expression lowering specification.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct MatchLoweringSpec {
    /// Exact semantic owner of this match's executable lowering.
    pub callable: CallableId,
    /// Exact match expression identity within `callable`.
    pub expression: telos_semantic::identity::ExpressionId,
    /// Exact expression whose value is tested by this match, when checker
    /// analysis retained that relation.
    pub scrutinee_expression: Option<ExpressionId>,
    pub scrutinee_range: Option<SourceRange>,
    /// Direct binding identity when the exact scrutinee expression is a
    /// checker-certified local binding read.
    pub scrutinee_binding_read: Option<BindingId>,
    pub arms: Box<[ExecutableMatchArm]>,
}

/// Frozen semantic projection for an executable pattern site outside `match`
/// (`if let`, `while let`, `for` lane).
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct PatternSiteLoweringSpec {
    pub pattern: ExecutablePattern,
    pub bindings: Box<[ExecutableBindingSpec]>,
}

/// Frozen semantic projection for a compiler-owned `x matches P` / `x not matches P`
/// predicate expression (`MATCH-I19`).
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct MatchTestLoweringSpec {
    pub negated: bool,
    /// Statically decided outcome (already incorporating `negated`). Subject MUST
    /// still be evaluated once before returning this constant (`MATCH-I02`).
    pub constant_result: Option<bool>,
    pub pattern: ExecutablePattern,
}

/// Case evidence attached to one exact source arm and operation.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CaseTraitInvocationSpec {
    /// Exact semantic owner of the operation and its match.
    pub callable: CallableId,
    /// Exact operator expression identity within `callable`.
    pub operation: telos_semantic::identity::ExpressionId,
    pub operator: telos_semantic::checker::analysis::CaseTraitOperator,
    /// Exact match expression identity within `callable`.
    pub match_expression: telos_semantic::identity::ExpressionId,
    pub match_range: SourceRange,
    pub arm_index: u32,
    pub variant: telos_semantic::identity::VariantId,
    pub constructor_parameter: telos_semantic::types::id::TypeParameterId,
    pub trait_declaration: DeclarationId,
    pub left: CaseTraitOperandSpec,
    pub right: CaseTraitOperandSpec,
    pub invocation: TraitRequirementInvocationSpec,
}

/// Exact semantic operand identity and the only source producer profiles the
/// compiler can attach directly to one instruction.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CaseTraitOperandSpec {
    pub expression: telos_semantic::identity::ExpressionId,
    pub range: SourceRange,
    pub producer: CaseTraitOperandProducer,
}

/// Exact binding-read expression within a fixed checked-call argument list.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CaseCallArgumentReadSpec {
    pub expression: ExpressionId,
    pub range: SourceRange,
    pub binding: BindingId,
}

/// Exact producer site for one checked call that transfers a case-local rigid.
/// Producer indexing is independent from the later operand reads that consume
/// the value, so one call can be anchored once and read by several operations.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CheckedCaseCallSiteSpec {
    pub callable: CallableId,
    pub expression: ExpressionId,
    pub range: SourceRange,
    pub match_expression: ExpressionId,
    pub match_range: SourceRange,
    pub arm_index: u32,
    pub variant: telos_semantic::identity::VariantId,
    pub constructor_parameter: telos_semantic::types::id::TypeParameterId,
    pub transfer: telos_semantic::checker::analysis::CheckedCaseCallTransfer,
    pub argument_reads: Box<[CaseCallArgumentReadSpec]>,
}

/// Exact immutable local initialization that carries a checked call result
/// into a case-trait operand. The binding identity is semantic authority;
/// `declaration_range` is only the compiler's source attachment key.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CheckedCaseResultInitializationSpec {
    pub callable: CallableId,
    pub binding: BindingId,
    pub producer: ExpressionId,
    pub declaration_range: SourceRange,
    pub match_expression: ExpressionId,
    pub match_range: SourceRange,
    pub arm_index: u32,
    pub variant: telos_semantic::identity::VariantId,
    pub constructor_parameter: telos_semantic::types::id::TypeParameterId,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum CaseTraitOperandProducer {
    BindingRead {
        binding: BindingId,
    },
    /// References the independently indexed exact producer invocation.
    CheckedCall {
        producer: ExpressionId,
    },
    Unsupported,
}

/// Conditional inherent method invocation lowering specification.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ConditionalInvocationSpec {
    pub callable: CallableId,
    /// Canonical semantic owner whose runtime behavior participates in the
    /// override check. Keep the complete declaration identity: a leaf name is
    /// not sufficient in a module-scoped class namespace.
    pub declaring_owner: DeclarationId,
    pub side: telos_semantic::identity::DispatchSide,
    /// Semantic-owned exact environment recipe for this selected call edge.
    pub call_environment_recipe: Option<Arc<RuntimeCallEnvironmentRecipe>>,
}

/// Exact semantic trait selection attached to an ordinary call/reference site.
/// The compiler projects this product; it never performs trait discovery.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct TraitInvocationSpec {
    pub selection: telos_semantic::trait_dispatch::TraitDispatchSelection,
    pub requirement_slot: u16,
    pub requirement_slots: Box<[(telos_semantic::traits::TraitRequirementId, u16)]>,
    pub antecedent_slots: Box<[(u16, telos_semantic::impls::RequirementSelectionTemplate, telos_common::selector::Selector)]>,
    /// Runtime bindings owned by the exact selected conformance/witness.
    /// These are projected from semantic evidence; the VM never reconstructs
    /// them from the receiver or from the selected method's class.
    pub type_bindings: Box<[(telos_type_meta::StableTypeParameterRef, RuntimeTypeRecipe)]>,
    /// Method-local type arguments and checked conformance obligations for this
    /// call edge. Kept separate from the selected impl's owner environment.
    pub call_environment_recipe: Option<Arc<RuntimeCallEnvironmentRecipe>>,
    /// Exact call-site selector when invoking a rest requirement with a shape
    /// distinct from `selection.requirement.selector`.
    pub call_selector: Option<telos_common::selector::Selector>,
}

/// Compiler-projected late generic roles for canonical typed-interception
/// handler requirements.
///
/// These are the selected witness callable's own stable binders. The runtime
/// must bind them to the actual ground Site/Arm call keys; it must not infer
/// the roles from parameter names, arity, or current source spelling.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct InterceptionHandlerGroundBindings {
    pub site_parameter: telos_type_meta::StableTypeParameterRef,
    pub arm_parameter: telos_type_meta::StableTypeParameterRef,
}

/// Canonical typed-interception handler mode selected by the compiler.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum InterceptionHandlerKind {
    Interceptor,
    Transformer,
}

/// Projects the canonical handler `<Site, Arm>` late-binding roles through the
/// already-proven trait witness generic correspondence.
///
/// This function performs no witness search. It accepts only an existing exact
/// `TraitDispatchSelection` for canonical `Intercept` `intercept(around:)` or
/// `TransformSend` `transformSend(around:)`. Witness compatibility has already established one-to-one
/// callable-generic arity/kind correspondence, so canonical requirement
/// generic ordinal 0/1 (Site/Arm) maps to the selected callable's ordinal 0/1.
/// The exported identities belong to the selected callable itself and are
/// therefore suitable as `RuntimeTypeEnvironment` keys.
pub(crate) fn project_interception_handler_ground_bindings(
    selection: &telos_semantic::trait_dispatch::TraitDispatchSelection,
    snapshot: &SemanticSnapshot,
    projects: &telos_modules::ProjectUniverse,
) -> Result<Option<InterceptionHandlerGroundBindings>, ProjectionError> {
    let ids = telos_semantic::core_surface::identity::DispatchUniverseIds::new();
    if !ids.is_interception_handler_trait(&selection.requirement.owner) {
        return Ok(None);
    }
    // `Intercept<S>` declares `intercept(around:)`; `TransformSend<S, T>`
    // declares `transformSend(around:)`. Any other requirement of these
    // traits is not a handler entry.
    let handler_selector = if selection.requirement.owner == ids.interceptor {
        "intercept(around)"
    } else {
        "transformSend(around)"
    };
    if selection.requirement.side != telos_semantic::identity::DispatchSide::Instance || selection.requirement.selector.encode() != handler_selector {
        return Ok(None);
    }
    if selection.exact_trait_ref.declaration != selection.requirement.owner {
        return Err(ProjectionError::InvalidInterceptionHandlerGroundBindings(
            "canonical interception requirement is not owned by the selected exact trait application".into(),
        ));
    }

    let selected_callable = selection.callable.as_ref().ok_or_else(|| {
        ProjectionError::InvalidInterceptionHandlerGroundBindings("canonical interception handler requirement selected no callable witness".into())
    })?;
    let selected_signature = snapshot.callable_signatures.get(selected_callable).ok_or_else(|| {
        ProjectionError::InvalidInterceptionHandlerGroundBindings(format!(
            "selected interception handler callable {selected_callable:?} has no canonical signature"
        ))
    })?;
    let required_generics = selection.signature.generics.as_ref().ok_or_else(|| {
        ProjectionError::InvalidInterceptionHandlerGroundBindings("canonical interception around requirement lost its Site/Arm generic signature".into())
    })?;
    let selected_generics = selected_signature.generics.as_ref().ok_or_else(|| {
        ProjectionError::InvalidInterceptionHandlerGroundBindings("selected interception handler callable lost its Site/Arm generic signature".into())
    })?;
    if required_generics.parameters.len() != 2 || selected_generics.parameters.len() != 2 {
        return Err(ProjectionError::InvalidInterceptionHandlerGroundBindings(format!(
            "canonical interception around generic correspondence must be exactly Site/Arm (required {}, selected {})",
            required_generics.parameters.len(),
            selected_generics.parameters.len(),
        )));
    }

    for (&required, &selected) in required_generics.parameters.iter().zip(selected_generics.parameters.iter()) {
        let required_data = snapshot.store.type_parameter(required);
        let selected_data = snapshot.store.type_parameter(selected);
        if required_data.kind != selected_data.kind {
            return Err(ProjectionError::InvalidInterceptionHandlerGroundBindings(
                "selected interception handler generic kind no longer matches the proven requirement correspondence".into(),
            ));
        }
        if !matches!(
            &selected_data.owner,
            telos_semantic::types::parameter::TypeParameterOwner::Callable(owner)
                if owner == selected_callable
        ) {
            return Err(ProjectionError::InvalidInterceptionHandlerGroundBindings(
                "selected interception handler role is not owned by the selected callable".into(),
            ));
        }
    }

    let mut exporter =
        telos_semantic::metadata::MetadataExporter::new(&snapshot.store, None, None, None, telos_type_meta::header::MetadataProfile::RuntimePublic)
            .with_project_universe(projects);
    let site_parameter = exporter
        .export_type_parameter(selected_generics.parameters[0])
        .map_err(|error| ProjectionError::DataTypeMetadata(error.to_string()))?;
    let arm_parameter = exporter
        .export_type_parameter(selected_generics.parameters[1])
        .map_err(|error| ProjectionError::DataTypeMetadata(error.to_string()))?;

    Ok(Some(InterceptionHandlerGroundBindings { site_parameter, arm_parameter }))
}

/// Exact compiler-owned handler invocation plus the selected callable's late
/// Site/Arm binding roles.
///
/// This is the transport payload future proxy/stub synthesis should retain.
/// It contains no runtime target/interceptor object and performs no VM lookup.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct InterceptionHandlerInvocationSpec {
    pub kind: InterceptionHandlerKind,
    pub handler_invocation: TraitInvocationSpec,
    pub ground_bindings: InterceptionHandlerGroundBindings,
    /// Live handler resolution data (PROXY-HANDLER-LIVE); empty when the
    /// proven handler type is not a nominal class.
    pub live: InterceptionHandlerLiveSpec,
}

/// Compiler-certified data for live per-send handler resolution
/// (PROXY-HANDLER-LIVE, XFORM-HANDLER-LIVE).
///
/// Creation proves `I |= Intercept<S>` (or `TransformSend<...>`) for the
/// handler's static class. Class inheritance and trait conformance are
/// separate, so a subclass of that class may carry its own exact conformance
/// to the same trait. Each delivery walks the handler's runtime class chain
/// up to `proven_target` and runs the nearest such conformance, never a
/// method found by selector text.
#[derive(Clone, Debug, Default, Eq, Hash, PartialEq)]
pub struct InterceptionHandlerLiveSpec {
    /// Nominal class targeted by the proven conformance, if any.
    pub proven_target: Option<DeclarationId>,
    /// Exact conformances of other classes that apply to every application
    /// the proven conformance applies to.
    pub overrides: Box<[InterceptionHandlerOverrideSpec]>,
}

/// One candidate exact conformance for live handler resolution.
///
/// Only a conformance whose trait arguments are distinct, unconstrained impl
/// binders and whose target is a non-generic nominal class qualifies: it is
/// applicable to every application of the trait, so selecting it never needs
/// a proof the creating site did not make.
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub struct InterceptionHandlerOverrideSpec {
    /// Nominal class the conformance targets.
    pub target: DeclarationId,
    /// Conformance-owned witness callable of the handler requirement.
    pub callable: CallableId,
    /// Impl binders of this conformance paired with the proven conformance's
    /// impl binder at the same trait-argument position.
    pub binder_renames: Box<[(telos_type_meta::StableTypeParameterRef, telos_type_meta::StableTypeParameterRef)]>,
}

/// Projects the complete exact handler product required by typed interception.
///
/// The selected trait witness and all conformance slots come from the existing
/// canonical trait-invocation projector; the only interception-specific
/// addition is the stable Site/Arm late-binding role map. Returning `None`
/// means the supplied selection is not a canonical Interceptor/Transformer
/// around requirement.
pub(crate) fn project_interception_handler_invocation_spec(
    selection: &telos_semantic::trait_dispatch::TraitDispatchSelection,
    snapshot: &SemanticSnapshot,
    projects: &telos_modules::ProjectUniverse,
) -> Result<Option<InterceptionHandlerInvocationSpec>, ProjectionError> {
    let Some(ground_bindings) = project_interception_handler_ground_bindings(selection, snapshot, projects)? else {
        return Ok(None);
    };
    let ids = telos_semantic::core_surface::identity::DispatchUniverseIds::new();
    let kind = if selection.requirement.owner == ids.interceptor {
        InterceptionHandlerKind::Interceptor
    } else if selection.requirement.owner == ids.transformer {
        InterceptionHandlerKind::Transformer
    } else {
        return Err(ProjectionError::InvalidInterceptionHandlerGroundBindings(
            "interception handler role projection admitted a noncanonical handler owner".into(),
        ));
    };
    let handler_invocation = project_trait_invocation_spec(selection, snapshot)?;
    let live = project_interception_handler_live_spec(selection, snapshot, projects)?;
    Ok(Some(InterceptionHandlerInvocationSpec {
        kind,
        handler_invocation,
        ground_bindings,
        live,
    }))
}

/// Projects the live handler candidates of one proven handler conformance
/// (PROXY-HANDLER-LIVE).
///
/// The candidates are exact conformances of the same trait whose trait
/// arguments are distinct, unconstrained impl binders over a non-generic
/// nominal class. Such a conformance applies to every application of the
/// trait, in particular to the one the creating site proved. Any other shape
/// is omitted, so delivery falls back to the proven conformance, which holds
/// for every subclass by subsumption. Runtime delivery chooses among the
/// candidates by the handler's class chain only.
fn project_interception_handler_live_spec(
    selection: &telos_semantic::trait_dispatch::TraitDispatchSelection,
    snapshot: &SemanticSnapshot,
    projects: &telos_modules::ProjectUniverse,
) -> Result<InterceptionHandlerLiveSpec, ProjectionError> {
    use telos_semantic::types::parameter::TypeParameterOwner;

    let store = &snapshot.store;
    let TypeData::Nominal { declaration: proven_target } = store.get(selection.exact_target) else {
        return Ok(InterceptionHandlerLiveSpec::default());
    };
    let Some(proven) = snapshot.conformance_index.get(&selection.source_head) else {
        return Ok(InterceptionHandlerLiveSpec::default());
    };
    let binder_of = |ty: TypeId, owner: &ImplId| match store.get(ty) {
        TypeData::Parameter(parameter) => {
            matches!(&store.type_parameter(*parameter).owner, TypeParameterOwner::Impl(impl_id) if impl_id == owner).then_some(*parameter)
        }
        _ => None,
    };
    let mut exporter = telos_semantic::metadata::MetadataExporter::new(store, None, None, None, telos_type_meta::header::MetadataProfile::RuntimePublic)
        .with_project_universe(projects);
    let mut overrides = Vec::new();
    for (head_id, contribution) in snapshot.conformance_index.iter() {
        if *head_id == selection.source_head
            || !contribution.is_lookup_eligible()
            || contribution.trait_ref.declaration != selection.exact_trait_ref.declaration
            || contribution.trait_ref.arguments.len() != proven.trait_ref.arguments.len()
        {
            continue;
        }
        let TypeData::Nominal { declaration: target } = store.get(contribution.target_head) else {
            continue;
        };
        if target == proven_target {
            continue;
        }
        let Some(signature) = contribution.generic_signature.as_ref() else {
            continue;
        };
        if !signature.constraints.is_empty() || signature.parameters.len() != contribution.trait_ref.arguments.len() {
            continue;
        }
        let binders = contribution
            .trait_ref
            .arguments
            .iter()
            .map(|&argument| binder_of(argument, &contribution.impl_id))
            .collect::<Option<Vec<_>>>();
        let Some(binders) = binders else {
            continue;
        };
        if binders.iter().collect::<std::collections::BTreeSet<_>>().len() != binders.len() {
            continue;
        }
        let Some(plan) = snapshot.conformance_witness_plans.get(head_id) else {
            continue;
        };
        if !matches!(plan.completeness, telos_semantic::impls::ConformanceCompleteness::Complete) {
            continue;
        }
        let Some(telos_semantic::impls::RequirementSelectionTemplate::ConformanceCallable { callable }) = plan.requirements.get(&selection.requirement) else {
            continue;
        };
        let mut binder_renames = Vec::new();
        for (&binder, &proven_argument) in binders.iter().zip(proven.trait_ref.arguments.iter()) {
            let Some(proven_binder) = binder_of(proven_argument, &proven.impl_id) else {
                continue;
            };
            let renamed = exporter
                .export_type_parameter(binder)
                .map_err(|error| ProjectionError::DataTypeMetadata(error.to_string()))?;
            let original = exporter
                .export_type_parameter(proven_binder)
                .map_err(|error| ProjectionError::DataTypeMetadata(error.to_string()))?;
            binder_renames.push((renamed, original));
        }
        overrides.push(InterceptionHandlerOverrideSpec {
            target: target.clone(),
            callable: callable.clone(),
            binder_renames: binder_renames.into_boxed_slice(),
        });
    }
    overrides.sort_by(|left, right| left.target.cmp(&right.target));
    Ok(InterceptionHandlerLiveSpec {
        proven_target: Some(proven_target.clone()),
        overrides: overrides.into_boxed_slice(),
    })
}

/// Compiler-facing projection of one checked contextual algebraic
/// realization. The selected class-side capabilities remain ordinary
/// semantic trait invocations; this record only supplies their canonical
/// receivers and the source-owned basis constructor for suffix literals.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ContextualRealizationLoweringSpec {
    pub source_expression: ExpressionId,
    pub source_range: SourceRange,
    pub target_receiver: ContextualClassReceiver,
    pub realization: ForIterationRequirementSpec,
    pub operation: ContextualRealizationOperationLowering,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum ContextualRealizationOperationLowering {
    Basis {
        basis_construction: Arc<DataConstructionLoweringSpec>,
        coefficient: Box<telos_semantic::checker::analysis::RealizationCoefficientSource>,
        evaluation: telos_semantic::checker::analysis::RealizationEvaluationPlan,
        coefficient_receiver: Option<ContextualClassReceiver>,
        coefficient_one: Option<Box<ForIterationRequirementSpec>>,
    },
    RealEmbedding {
        value: ExpressionId,
        scalar_type: TypeId,
    },
}

/// The class-side receiver for a contextual coefficient capability. Generic
/// receivers are projected from the active runtime type environment.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum ContextualClassReceiver {
    Declaration(DeclarationId),
    TypeParameter(telos_type_meta::StableTypeParameterRef),
}

pub type RuntimeTraitEnvironmentKey = (
    CallEnvironmentSite,
    telos_semantic::identity::ConformanceHeadId,
    telos_semantic::traits::TraitRequirementId,
);
pub type RuntimeTraitEnvironmentBindings = BTreeMap<RuntimeTraitEnvironmentKey, Box<[(telos_type_meta::StableTypeParameterRef, RuntimeTypeRecipe)]>>;

/// Abstract requirement call inside a trait default or assumed conformance dispatch.
/// The active runtime conformance environment supplies the selected target for
/// `requirement_slot`, and `call_environment_recipe` supplies any method-level
/// generic type and conformance bindings for the requirement itself.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct TraitRequirementInvocationSpec {
    pub requirement: telos_semantic::traits::TraitRequirementId,
    pub requirement_slot: u16,
    pub call_environment_recipe: Option<Arc<RuntimeCallEnvironmentRecipe>>,
    /// Exact call-site selector when invoking a rest requirement with a shape
    /// distinct from `requirement.selector`.
    pub call_selector: Option<telos_common::selector::Selector>,
}

/// Trait requirement invocation through an existential receiver (`any Tr`).
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub struct ExistentialRequirementInvocationSpec {
    pub trait_ref: telos_semantic::traits::TraitRef,
    pub requirement: telos_semantic::traits::TraitRequirementId,
    pub view_hint: u16,
    pub slot: u16,
    pub erases_self_result: bool,
    /// Exact call-site selector when invoking a rest requirement with a shape
    /// distinct from `requirement.selector`.
    pub call_selector: Option<telos_common::selector::Selector>,
}

/// Runtime discriminator for union-member selection during existential pack.
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub enum RuntimeDiscriminator {
    Class(telos_type_meta::StableDeclarationRef),
    Any,
}

impl RuntimeDiscriminator {
    pub fn matches(&self, vm: &crate::vm::VM, value: crate::value::Value) -> bool {
        match self {
            Self::Class(decl) => {
                let Some(class_id) = vm.typing_registry.resolve_nominal(decl) else {
                    return false;
                };
                crate::typing::membership::value_in_class_ancestry(vm, value, class_id)
            }
            Self::Any => true,
        }
    }
}

/// Executable view recipe for one trait application within an existential bundle.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ExistentialViewRecipe {
    pub trait_ref: telos_semantic::traits::TraitRef,
    pub slots: Box<[Option<crate::typing::RuntimeConformanceSlotRecipe>]>,
}

/// Executable evidence recipe for constructing a `RuntimeExistentialEvidence` bundle.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ExistentialEvidenceRecipe {
    pub views: Box<[ExistentialViewRecipe]>,
}

/// Lowered recipe for packing a value into an existential type carrier.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum ExistentialPackRecipe {
    Exact(ExistentialEvidenceRecipe),
    Assumed(ExistentialEvidenceRecipe),
    Derived(ExistentialEvidenceRecipe),
    Union {
        alternatives: Box<[(RuntimeDiscriminator, ExistentialEvidenceRecipe)]>,
    },
}

/// Complete spec for an existential pack operation.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ExistentialPackSpec {
    pub target_trait_ref: telos_semantic::traits::TraitRef,
    pub recipe: ExistentialPackRecipe,
}

/// Lowered opening of a `Dynamic` value at `any Tr`.
///
/// It names the obligation only. The VM proves the actual receiver against the
/// trait and materializes that receiver's witness, or raises a boundary error.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CheckedExistentialPackSpec {
    /// Trait whose evidence the packed carrier must hold.
    pub target_trait_ref: telos_semantic::traits::TraitRef,
    /// The `any Tr` type itself, reported as the expected type on rejection.
    pub target: RuntimeTypeRecipe,
}

/// One executable requirement used by the canonical `for` lowering.
/// Exact/derived evidence is lowered through the selected-trait path; an
/// assumed generic obligation is lowered through the active conformance slot.
#[allow(clippy::large_enum_variant)]
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum ForIterationRequirementSpec {
    Selected(TraitInvocationSpec),
    Requirement(TraitRequirementInvocationSpec),
}

/// Frozen semantic projection for one canonical iteration source.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ForIterationLoweringSpec {
    pub source: SourceRange,
    pub item_type: TypeId,
    pub iterator_type: TypeId,
    pub iterator: ForIterationRequirementSpec,
    pub next: ForIterationRequirementSpec,
}

/// Frozen semantic projection for one canonical positional expansion source.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct PositionalExpansionLoweringSpec {
    pub source: SourceRange,
    pub item_type: TypeId,
    pub iterator_type: TypeId,
    pub iterator: ForIterationRequirementSpec,
    pub next: ForIterationRequirementSpec,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum DetachedMethodSource {
    ConformanceWitness {
        impl_id: ImplId,
        source_member_index: usize,
    },
    TraitDefault {
        trait_declaration: DeclarationId,
        source_member_index: usize,
    },
    ModuleFunction {
        module: ModuleId,
        selector: Selector,
    },
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct DetachedMethodSpec {
    pub callable: CallableId,
    pub source: DetachedMethodSource,
}

/// Exact resolved invocation lowering specification for module functions and
/// other statically selected behavioral callables.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ResolvedInvocationSpec {
    pub target: ExecutableInvocationTarget,
    pub arity: u8,
    pub call_environment_recipe: Option<Arc<RuntimeCallEnvironmentRecipe>>,
}

/// Materialization specification for one evaluated compile-time static constant.
#[derive(Clone, Debug, PartialEq)]
pub struct StaticConstantLoweringSpec {
    pub id: telos_semantic::static_constant::StaticConstantId,
    pub descriptor: telos_semantic::materialization::MaterializationDescriptor,
    /// Core-owned recursive recipe when the canonical static value contains
    /// one or more declared Data products.
    pub runtime_descriptor: Option<Arc<StaticConstantRuntimeDescriptor>>,
}

/// Preselected executable witness for one canonical privileged-attribute
/// protocol requirement.
///
/// This is the same runtime conformance-slot representation used by ordinary
/// generic calls. The VM consumes it without trait discovery.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct AttributeProtocolWitnessLoweringSpec {
    pub requirement: telos_semantic::traits::TraitRequirementId,
    pub recipe: crate::typing::RuntimeConformanceSlotRecipe,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AttributeConformanceBindingLoweringSpec {
    pub trait_owner: DeclarationId,
    pub trait_args: Box<[RuntimeTypeRecipe]>,
    pub slot_recipe: crate::typing::RuntimeConformanceSlotRecipe,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct AttributeCallEvidenceLoweringSpec {
    pub type_bindings: Box<[(telos_type_meta::StableTypeParameterRef, RuntimeTypeRecipe)]>,
    pub conformance_slots: Box<[AttributeConformanceBindingLoweringSpec]>,
}

/// One committed typed registration with every static payload projected into
/// an executable runtime materialization recipe.
///
/// This remains a declaration-registration product: target is the existing
/// canonical callable identity and no dispatch entry is synthesized.
#[derive(Clone, Debug, PartialEq)]
pub struct AttributeRegistrationLoweringSpec {
    pub application: telos_semantic::attribute_analysis::AttributeApplicationId,
    pub target: CallableId,
    pub key: Arc<StaticConstantRuntimeDescriptor>,
    pub metadata: Arc<StaticConstantRuntimeDescriptor>,
    pub evidence: AttributeCallEvidenceLoweringSpec,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AttributeApplicationReflectionLoweringSpec {
    pub source_ordinal: u32,
    pub stage: telos_semantic::attribute_publication::AttributeStageKind,
    pub effects: Box<[telos_semantic::attribute_publication::AttributeEffectKind]>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StorageMemberReflectionLoweringSpec {
    pub source_index: u32,
    pub name: Box<str>,
    pub is_property: bool,
    pub is_mutable: bool,
    pub visibility: telos_common::modifier::Visibility,
    pub logical_type: Option<crate::typing::RuntimeTypeRecipe>,
    pub applications: Box<[AttributeApplicationReflectionLoweringSpec]>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DataComponentReflectionLoweringSpec {
    pub source_index: u32,
    pub name: Option<Box<str>>,
    pub logical_type: Option<crate::typing::RuntimeTypeRecipe>,
    pub applications: Box<[AttributeApplicationReflectionLoweringSpec]>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DataVariantReflectionLoweringSpec {
    pub source_index: u32,
    pub name: Box<str>,
    pub applications: Box<[AttributeApplicationReflectionLoweringSpec]>,
    pub components: Box<[DataComponentReflectionLoweringSpec]>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DeclarationReflectionLoweringSpec {
    pub owner: DeclarationId,
    pub applications: Box<[AttributeApplicationReflectionLoweringSpec]>,
    pub storage_members: Box<[StorageMemberReflectionLoweringSpec]>,
    pub components: Box<[DataComponentReflectionLoweringSpec]>,
    pub variants: Box<[DataVariantReflectionLoweringSpec]>,
    pub callable_applications: BTreeMap<CallableId, Box<[AttributeApplicationReflectionLoweringSpec]>>,
}

/// One physical-storage representation already reduced to a runtime payload.
///
/// This is still an installation recipe, not a physical slot decision:
/// class/data layout remains the sole authority that maps logical storage to
/// actual runtime backing.
#[derive(Clone, Debug, PartialEq)]
pub struct AttributeRepresentationLoweringSpec {
    pub application: telos_semantic::attribute_analysis::AttributeApplicationId,
    pub range: SourceRange,
    pub storage: telos_semantic::attribute_analysis::AttributeStorageId,
    pub representation: Arc<StaticConstantRuntimeDescriptor>,
    pub evidence: AttributeCallEvidenceLoweringSpec,
    /// Exact runtime recipe for the checked `StorageRepresentation.Physical`
    /// type. This is projected from the conformance proof and cross-checked
    /// against its instantiated `initialize(_)` result contract.
    pub physical_type: RuntimeTypeRecipe,
    pub initialize_witness: AttributeProtocolWitnessLoweringSpec,
    pub read_witness: AttributeProtocolWitnessLoweringSpec,
    pub write_witness: AttributeProtocolWitnessLoweringSpec,
}

/// One executable wrapper in a frozen attribute chain.
#[derive(Clone, Debug, PartialEq)]
pub struct AttributeMediatorLoweringSpec {
    pub application: telos_semantic::attribute_analysis::AttributeApplicationId,
    pub range: SourceRange,
    pub tier: crate::compiler::attribute_plan::MediationTier,
    pub frame: telos_semantic::attribute_context::WrapperFrame,
    pub value: Arc<StaticConstantRuntimeDescriptor>,
    pub evidence: AttributeCallEvidenceLoweringSpec,
    pub witness: AttributeProtocolWitnessLoweringSpec,
}

/// The effective base body under one frozen wrapper chain.
#[derive(Clone, Debug, PartialEq)]
pub enum AttributeChainBodyLoweringSpec {
    Declared,
    Provided {
        application: telos_semantic::attribute_analysis::AttributeApplicationId,
        range: SourceRange,
        frame: telos_semantic::attribute_context::WrapperFrame,
        body: Arc<StaticConstantRuntimeDescriptor>,
        evidence: AttributeCallEvidenceLoweringSpec,
        witness: AttributeProtocolWitnessLoweringSpec,
    },
}

/// Runtime-ready payload projection of one frozen executable chain.
///
/// Route/selector identity is deliberately absent from the payload itself:
/// target is the already-existing canonical callable whose installation is
/// being elaborated.
#[derive(Clone, Debug, PartialEq)]
pub struct AttributeExecutableChainLoweringSpec {
    pub target: CallableId,
    /// Declared logical argument contract for a dynamic rest arm.
    pub rest_arm_pack: Option<RuntimeTypeRecipe>,
    pub mediators: Box<[AttributeMediatorLoweringSpec]>,
    pub body: AttributeChainBodyLoweringSpec,
    pub forward_recipes: AttributeForwardRecipes,
}

/// A candidate may have one recipe independent of the receiver or recipes
/// certified for exact receiver declarations. An empty list is unavailable.
pub type AttributeForwardRecipes = Arc<BTreeMap<telos_type_meta::identity::StableCallableRef, Box<[AttributeForwardRecipe]>>>;

#[derive(Clone, Debug, PartialEq)]
pub struct AttributeForwardRecipe {
    pub environment: Arc<RuntimeCallEnvironmentRecipe>,
    pub receiver: Option<AttributeForwardReceiver>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct AttributeForwardReceiver {
    pub declaration: telos_type_meta::identity::StableDeclarationRef,
    pub parameters: Box<[telos_type_meta::StableTypeParameterRef]>,
    /// Required when the proof reused assumptions about these same parameters
    /// from the initiating declaration.
    pub matches_initiating: bool,
    /// Layout consumed by Forwarded slots in the call environment recipe.
    pub evidence: Box<[Option<AttributeForwardEvidence>]>,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum AttributeForwardEvidence {
    Initiating(u16),
    Receiver(u16),
}

fn attribute_runtime_value(
    values: &BTreeMap<telos_semantic::static_value::StaticValueRef, Arc<StaticConstantRuntimeDescriptor>>,
    value: telos_semantic::static_value::StaticValueRef,
    role: &str,
) -> Result<Arc<StaticConstantRuntimeDescriptor>, ProjectionError> {
    values
        .get(&value)
        .cloned()
        .ok_or_else(|| ProjectionError::StaticDataProjection(format!("{role} {:?} has no projected runtime descriptor", value)))
}

fn attribute_protocol_requirement(
    snapshot: &SemanticSnapshot,
    trait_name: &str,
    selector_text: &str,
) -> Result<telos_semantic::traits::TraitRequirementId, ProjectionError> {
    let owner = telos_semantic::attribute_context::attribute_declaration(trait_name);
    let selector = telos_common::selector::Selector::try_decode_exact(selector_text)
        .map_err(|error| ProjectionError::GenericEvidenceLayout(format!("invalid canonical attribute protocol selector {selector_text}: {error}")))?;
    let requirement = telos_semantic::traits::TraitRequirementId {
        owner: owner.clone(),
        selector,
        side: telos_semantic::identity::DispatchSide::Instance,
    };
    if snapshot.trait_surfaces.get(&owner).and_then(|surface| surface.get(&requirement)).is_none() {
        return Err(ProjectionError::GenericEvidenceLayout(format!(
            "canonical attribute protocol {trait_name} has no requirement {selector_text}"
        )));
    }
    Ok(requirement)
}

fn attribute_protocol_conformance<'a>(
    evidence: &'a telos_semantic::attribute_context::StagedCallEvidence,
    requirement: &telos_semantic::traits::TraitRequirementId,
) -> Result<
    (
        &'a telos_semantic::generic_evidence::GenericConformanceKey,
        &'a telos_semantic::generic_evidence::GenericConformanceEvidence,
    ),
    ProjectionError,
> {
    let mut matches = evidence.conformances.iter().filter(|(key, _)| key.trait_ref.declaration == requirement.owner);
    let first = matches.next().ok_or_else(|| {
        ProjectionError::GenericEvidenceLayout(format!(
            "privileged attribute operation retained no checked conformance for {}",
            requirement.owner.name
        ))
    })?;
    if matches.next().is_some() {
        return Err(ProjectionError::GenericEvidenceLayout(format!(
            "privileged attribute operation retained ambiguous conformances for {}",
            requirement.owner.name
        )));
    }
    Ok((&first.0, &first.1))
}

fn checked_attribute_physical_type(
    binding: &telos_semantic::impls::AssociatedTypeBindingValue,
    initialize_result: Option<TypeId>,
    store: &TypeStore,
) -> Result<TypeId, ProjectionError> {
    let physical_type = match binding {
        telos_semantic::impls::AssociatedTypeBindingValue::Type(ty) => *ty,
        telos_semantic::impls::AssociatedTypeBindingValue::Dynamic => {
            return Err(ProjectionError::GenericEvidenceLayout(
                "storage representation Physical associated type is Dynamic".into(),
            ));
        }
    };
    let initialize_result = initialize_result
        .ok_or_else(|| ProjectionError::GenericEvidenceLayout("storage representation initialize(_) has no canonical instantiated result type".into()))?;
    if physical_type != initialize_result {
        return Err(ProjectionError::GenericEvidenceLayout(format!(
            "storage representation Physical type {} disagrees with instantiated initialize(_) result {}",
            store.format_type(physical_type),
            store.format_type(initialize_result),
        )));
    }
    if !telos_semantic::metadata::export::MetadataExporter::is_type_form_exportable(store, physical_type) {
        return Err(ProjectionError::GenericEvidenceLayout(format!(
            "storage representation Physical type {} has no portable runtime type form",
            store.format_type(physical_type),
        )));
    }
    Ok(physical_type)
}

/// Applies the checked substitutions of a guarded conformance rule to both
/// its associated-type template and the corresponding initialized-result
/// template. The snapshot store is immutable here, so use a compatible clone
/// for canonical substitution and retain the result only when that exact
/// canonical form already belongs to the snapshot's type graph. That keeps
/// runtime roots anchored to the semantic store rather than a projection-only
/// type arena.
fn instantiate_guarded_attribute_physical_types(
    binding: &telos_semantic::impls::AssociatedTypeBindingValue,
    initialize_result: Option<TypeId>,
    impl_bindings: &telos_semantic::types::substitution::TypeSubstitution,
    store: &TypeStore,
) -> Result<(TypeId, TypeId), ProjectionError> {
    let physical_template = match binding {
        telos_semantic::impls::AssociatedTypeBindingValue::Type(ty) => *ty,
        telos_semantic::impls::AssociatedTypeBindingValue::Dynamic => {
            return Err(ProjectionError::GenericEvidenceLayout(
                "guarded StorageRepresentation Physical associated type is Dynamic".into(),
            ));
        }
    };
    let initialize_template = initialize_result
        .ok_or_else(|| ProjectionError::GenericEvidenceLayout("guarded StorageRepresentation initialize(_) has no canonical result template".into()))?;

    let mut substitution_store = store.clone();
    let physical_type = impl_bindings
        .try_apply(&mut substitution_store, physical_template)
        .map_err(|error| ProjectionError::GenericEvidenceLayout(format!("guarded Physical substitution failed: {error}")))?;
    let initialize_result = impl_bindings
        .try_apply(&mut substitution_store, initialize_template)
        .map_err(|error| ProjectionError::GenericEvidenceLayout(format!("guarded initialize(_) substitution failed: {error}")))?;

    if physical_type.index() >= store.type_count() || initialize_result.index() >= store.type_count() {
        return Err(ProjectionError::GenericEvidenceLayout(format!(
            "guarded StorageRepresentation substitution produced a type outside the semantic snapshot: Physical template {}, initialize template {}",
            store.format_type(physical_template),
            store.format_type(initialize_template),
        )));
    }
    Ok((physical_type, initialize_result))
}

/// Resolves the physical type from the checked StorageRepresentation proof.
/// The associated binding is authoritative; the instantiated initialize
/// result is an independent checked contract that must agree exactly.
fn attribute_storage_physical_type(
    evidence: &telos_semantic::attribute_context::StagedCallEvidence,
    snapshot: &SemanticSnapshot,
) -> Result<TypeId, ProjectionError> {
    use telos_semantic::generic_evidence::{DerivedConformanceOrigin, GenericConformanceEvidence};

    let trait_owner = telos_semantic::attribute_context::attribute_declaration("StorageRepresentation");
    let surface = snapshot
        .trait_surfaces
        .get(&trait_owner)
        .ok_or_else(|| ProjectionError::GenericEvidenceLayout("canonical StorageRepresentation trait surface is missing".into()))?;
    let mut physical_requirements = surface.associated_types_by_name("Physical");
    let physical_requirement = physical_requirements
        .next()
        .ok_or_else(|| ProjectionError::GenericEvidenceLayout("canonical StorageRepresentation trait has no Physical associated type".into()))?;
    if physical_requirements.next().is_some() || physical_requirement.requirement.owner != trait_owner {
        return Err(ProjectionError::GenericEvidenceLayout(
            "canonical StorageRepresentation Physical associated type is ambiguous".into(),
        ));
    }

    let initialize_requirement = attribute_protocol_requirement(snapshot, "StorageRepresentation", "initialize(_)")?;
    let (conformance, proof) = attribute_protocol_conformance(evidence, &initialize_requirement)?;
    if proof.key() != conformance.clone() {
        return Err(ProjectionError::GenericEvidenceLayout(
            "StorageRepresentation proof key disagrees with its staged conformance key".into(),
        ));
    }

    let (binding, initialize_result) = match proof {
        GenericConformanceEvidence::Exact(exact) => {
            let binding = exact
                .associated_types
                .get(&physical_requirement.requirement)
                .ok_or_else(|| ProjectionError::GenericEvidenceLayout("exact StorageRepresentation proof omits Physical".into()))?;
            if binding.requirement != physical_requirement.requirement {
                return Err(ProjectionError::GenericEvidenceLayout(
                    "exact StorageRepresentation Physical binding has a mismatched identity".into(),
                ));
            }
            let view = exact
                .requirement_views
                .get(&initialize_requirement)
                .ok_or_else(|| ProjectionError::MissingTraitRequirementSlot(initialize_requirement.clone()))?;
            (binding.value.clone(), view.signature.declared_return.canonical_type())
        }
        GenericConformanceEvidence::Derived(derived) => match &derived.origin {
            DerivedConformanceOrigin::ConditionalSource { exact_source } => {
                let binding = exact_source
                    .associated_types
                    .get(&physical_requirement.requirement)
                    .ok_or_else(|| ProjectionError::GenericEvidenceLayout("derived StorageRepresentation proof omits exact Physical evidence".into()))?;
                if binding.requirement != physical_requirement.requirement {
                    return Err(ProjectionError::GenericEvidenceLayout(
                        "derived StorageRepresentation Physical binding has a mismatched identity".into(),
                    ));
                }
                let view = exact_source
                    .requirement_views
                    .get(&initialize_requirement)
                    .ok_or_else(|| ProjectionError::MissingTraitRequirementSlot(initialize_requirement.clone()))?;
                (binding.value.clone(), view.signature.declared_return.canonical_type())
            }
            DerivedConformanceOrigin::GuardedRule { rule, .. } => {
                let binding = rule
                    .associated_type_plan
                    .bindings
                    .get(&physical_requirement.requirement)
                    .ok_or_else(|| ProjectionError::GenericEvidenceLayout("guarded StorageRepresentation rule omits Physical".into()))?;
                let view = derived
                    .requirement_views()
                    .get(&initialize_requirement)
                    .ok_or_else(|| ProjectionError::MissingTraitRequirementSlot(initialize_requirement.clone()))?;
                let (physical_type, initialize_result) = instantiate_guarded_attribute_physical_types(
                    &binding.value_template,
                    view.signature.declared_return.canonical_type(),
                    &derived.impl_bindings,
                    snapshot.store(),
                )?;
                (telos_semantic::impls::AssociatedTypeBindingValue::Type(physical_type), Some(initialize_result))
            }
        },
        GenericConformanceEvidence::Assumed(_) => {
            return Err(ProjectionError::GenericEvidenceLayout(
                "StorageRepresentation Physical type depends on assumed conformance evidence".into(),
            ));
        }
        GenericConformanceEvidence::CompilerDerived(_) => {
            return Err(ProjectionError::GenericEvidenceLayout(
                "compiler-derived evidence cannot determine StorageRepresentation Physical".into(),
            ));
        }
    };

    checked_attribute_physical_type(&binding, initialize_result, snapshot.store())
}

fn conformance_type_bindings(
    proof: &telos_semantic::generic_evidence::GenericConformanceEvidence,
    snapshot: &SemanticSnapshot,
    projects: &telos_modules::ProjectUniverse,
    runtime_type_roots: &BTreeMap<TypeId, RuntimeTypeRef>,
) -> Result<BTreeMap<(telos_semantic::types::id::TypeParameterId, TypeId), (telos_type_meta::StableTypeParameterRef, RuntimeTypeRecipe)>, ProjectionError> {
    let mut pairs = Vec::new();
    visit_attribute_conformance_bindings(proof, &mut |parameter, ty| pairs.push((parameter, ty)));
    pairs.sort();
    pairs.dedup();

    let mut exporter = telos_semantic::metadata::MetadataExporter::new(
        snapshot.store(),
        Some(snapshot.declarations()),
        Some(snapshot.callable_signatures().as_ref()),
        None,
        telos_type_meta::header::MetadataProfile::RuntimePublic,
    )
    .with_project_universe(projects);
    let mut bindings = BTreeMap::new();
    for (parameter, ty) in pairs {
        let root = runtime_type_roots.get(&ty).copied().ok_or_else(|| {
            ProjectionError::GenericEvidenceLayout(format!(
                "conformance proof type {} has no runtime metadata root",
                snapshot.store.format_type(ty)
            ))
        })?;
        let stable_parameter = exporter
            .export_type_parameter(parameter)
            .map_err(|error| ProjectionError::GenericEvidenceLayout(format!("conformance parameter export failed: {error}")))?;
        let recipe = if telos_semantic::checker::associated::contains_type_parameter_through_projections(snapshot.store(), ty) {
            RuntimeTypeRecipe::Template(root)
        } else {
            RuntimeTypeRecipe::Closed(root)
        };
        bindings.insert((parameter, ty), (stable_parameter, recipe));
    }
    Ok(bindings)
}

#[derive(Clone, Copy)]
enum AttributeWitnessAmbientScope<'a> {
    Callable(&'a CallableId),
    Storage(&'a DeclarationId),
}

fn project_attribute_protocol_slot(
    conformance: &telos_semantic::generic_evidence::GenericConformanceKey,
    proof: &telos_semantic::generic_evidence::GenericConformanceEvidence,
    requirement: &telos_semantic::traits::TraitRequirementId,
    trait_name: &str,
    scope: AttributeWitnessAmbientScope<'_>,
    snapshot: &SemanticSnapshot,
    projects: &telos_modules::ProjectUniverse,
    runtime_type_roots: &BTreeMap<TypeId, RuntimeTypeRef>,
) -> Result<crate::typing::RuntimeConformanceSlotRecipe, ProjectionError> {
    use telos_semantic::generic_evidence::{GenericConformanceEvidence, GenericEvidenceEnvironment, GenericEvidenceSlotKey};

    let selected_callable = match proof {
        GenericConformanceEvidence::Exact(exact) => exact.requirements.get(requirement).and_then(telos_semantic::trait_dispatch::selected_callable),
        GenericConformanceEvidence::Derived(derived) => derived
            .requirements()
            .get(requirement)
            .and_then(telos_semantic::trait_dispatch::selected_callable),
        GenericConformanceEvidence::Assumed(_) => None,
        GenericConformanceEvidence::CompilerDerived(_) => {
            return Err(ProjectionError::GenericEvidenceLayout(format!(
                "compiler-derived evidence cannot install runtime attribute protocol witness {trait_name}"
            )));
        }
    };
    let caller = match (scope, proof) {
        (AttributeWitnessAmbientScope::Callable(caller), _) => caller,
        (AttributeWitnessAmbientScope::Storage(_), GenericConformanceEvidence::Assumed(_)) => {
            return Err(ProjectionError::GenericEvidenceLayout(format!(
                "storage attribute protocol witness {trait_name} depends on caller-forwarded evidence"
            )));
        }
        (AttributeWitnessAmbientScope::Storage(_), _) => selected_callable
            .as_ref()
            .ok_or_else(|| ProjectionError::GenericEvidenceLayout(format!("attribute protocol witness {trait_name} selected no executable callable")))?,
    };
    let (caller_evidence, allows_templates) = match scope {
        AttributeWitnessAmbientScope::Callable(caller) => (
            super::compile::callable_generic_evidence(snapshot, caller).map_err(|error| ProjectionError::GenericEvidenceLayout(error.to_string()))?,
            true,
        ),
        AttributeWitnessAmbientScope::Storage(owner_decl) => {
            if let Some(owner_sig) = snapshot.declarations.generic_signature(owner_decl) {
                let env = GenericEvidenceEnvironment::try_from_constraints(&owner_sig.constraints, owner_sig.owner.clone(), &snapshot.trait_surfaces)
                    .map_err(|error| ProjectionError::GenericEvidenceLayout(format!("{error:?}")))?;
                (env, !owner_sig.parameters.is_empty())
            } else {
                // Closed storage representation witnesses have no ambient callable
                // evidence environment. Exact/derived proofs remain installable;
                // any nested assumed prerequisite fails closed in the shared projector.
                (GenericEvidenceEnvironment::empty(), false)
            }
        }
    };
    let type_bindings = conformance_type_bindings(proof, snapshot, projects, runtime_type_roots)?;
    if !allows_templates && type_bindings.values().any(|(_, recipe)| matches!(recipe, RuntimeTypeRecipe::Template(_))) {
        return Err(ProjectionError::GenericEvidenceLayout(format!(
            "closed storage attribute protocol witness {trait_name} requires an ambient runtime type environment"
        )));
    }
    let key = GenericEvidenceSlotKey::new(conformance.clone(), requirement.clone());
    super::compile::project_checked_conformance_slot(snapshot, caller, &caller_evidence, proof, &key, &|parameter, ty| {
        type_bindings.get(&(parameter, ty)).cloned()
    })
    .map_err(|error| ProjectionError::GenericEvidenceLayout(error.to_string()))
}

fn project_attribute_protocol_witness(
    evidence: &telos_semantic::attribute_context::StagedCallEvidence,
    trait_name: &str,
    selector_text: &str,
    scope: AttributeWitnessAmbientScope<'_>,
    snapshot: &SemanticSnapshot,
    projects: &telos_modules::ProjectUniverse,
    runtime_type_roots: &BTreeMap<TypeId, RuntimeTypeRef>,
) -> Result<AttributeProtocolWitnessLoweringSpec, ProjectionError> {
    let requirement = attribute_protocol_requirement(snapshot, trait_name, selector_text)?;
    let (conformance, proof) = attribute_protocol_conformance(evidence, &requirement)?;
    let recipe = project_attribute_protocol_slot(conformance, proof, &requirement, trait_name, scope, snapshot, projects, runtime_type_roots)?;
    Ok(AttributeProtocolWitnessLoweringSpec { requirement, recipe })
}

fn project_attribute_call_evidence(
    evidence: &telos_semantic::attribute_context::StagedCallEvidence,
    scope: AttributeWitnessAmbientScope<'_>,
    snapshot: &SemanticSnapshot,
    projects: &telos_modules::ProjectUniverse,
    runtime_type_roots: &BTreeMap<TypeId, RuntimeTypeRef>,
) -> Result<AttributeCallEvidenceLoweringSpec, ProjectionError> {
    use telos_semantic::generic_evidence::GenericConformanceEvidence;

    let mut exporter = telos_semantic::metadata::MetadataExporter::new(
        snapshot.store(),
        Some(snapshot.declarations()),
        Some(snapshot.callable_signatures().as_ref()),
        None,
        telos_type_meta::header::MetadataProfile::RuntimePublic,
    )
    .with_project_universe(projects);

    let mut type_bindings = Vec::with_capacity(evidence.type_bindings.len());
    for &(parameter, ty) in evidence.type_bindings.iter() {
        let root = runtime_type_roots.get(&ty).copied().ok_or_else(|| {
            ProjectionError::GenericEvidenceLayout(format!(
                "attribute call evidence type {} has no runtime metadata root",
                snapshot.store.format_type(ty)
            ))
        })?;
        let stable_parameter = exporter
            .export_type_parameter(parameter)
            .map_err(|error| ProjectionError::GenericEvidenceLayout(format!("attribute call evidence parameter export failed: {error}")))?;
        let recipe = runtime_type_recipe_for(&snapshot.store, ty, root);
        type_bindings.push((stable_parameter, recipe));
    }

    let mut conformance_slots = Vec::new();
    for (conformance, proof) in evidence.conformances.iter() {
        if matches!(proof, GenericConformanceEvidence::CompilerDerived(_)) {
            continue;
        }
        let trait_owner = conformance.trait_ref.declaration.clone();
        let mut trait_args = Vec::with_capacity(conformance.trait_ref.arguments.len());
        for &arg_ty in &conformance.trait_ref.arguments {
            let root = runtime_type_roots.get(&arg_ty).copied().ok_or_else(|| {
                ProjectionError::GenericEvidenceLayout(format!(
                    "attribute call evidence trait argument {} has no runtime metadata root",
                    snapshot.store.format_type(arg_ty)
                ))
            })?;
            trait_args.push(runtime_type_recipe_for(&snapshot.store, arg_ty, root));
        }
        let trait_args = trait_args.into_boxed_slice();
        let Some(surface) = snapshot.trait_surfaces.get(&trait_owner) else {
            continue;
        };
        let mut requirements = surface.members.keys().cloned().collect::<Vec<_>>();
        requirements.sort_by(|left, right| (left.side, &left.selector).cmp(&(right.side, &right.selector)));
        for requirement in requirements {
            let slot_recipe = project_attribute_protocol_slot(
                conformance,
                proof,
                &requirement,
                &trait_owner.name,
                scope,
                snapshot,
                projects,
                runtime_type_roots,
            )?;
            conformance_slots.push(AttributeConformanceBindingLoweringSpec {
                trait_owner: trait_owner.clone(),
                trait_args: trait_args.clone(),
                slot_recipe,
            });
        }
    }

    Ok(AttributeCallEvidenceLoweringSpec {
        type_bindings: type_bindings.into_boxed_slice(),
        conformance_slots: conformance_slots.into_boxed_slice(),
    })
}

fn implementation_protocol_for_frame(
    frame: telos_semantic::attribute_context::WrapperFrame,
    provider: bool,
) -> Result<(&'static str, &'static str), ProjectionError> {
    use telos_semantic::attribute_context::WrapperFrame;
    match (provider, frame) {
        (false, WrapperFrame::Callable) => Ok(("ImplementationTransform", "invoke(_)")),
        (false, WrapperFrame::Getter) => Ok(("GetterImplementationTransform", "invoke(_)")),
        (false, WrapperFrame::Setter) => Ok(("SetterImplementationTransform", "invoke(_)")),
        (true, WrapperFrame::Callable) => Ok(("ImplementationBody", "invoke(_)")),
        (true, WrapperFrame::Getter) => Ok(("GetterImplementationBody", "invoke(_)")),
        (true, WrapperFrame::Setter) => Err(ProjectionError::GenericEvidenceLayout(
            "setter declarations cannot be supplied by an attribute provider".into(),
        )),
    }
}

fn project_attribute_chain(
    target: &CallableId,
    chain: &crate::compiler::attribute_plan::ExecutableChain,
    values: &BTreeMap<telos_semantic::static_value::StaticValueRef, Arc<StaticConstantRuntimeDescriptor>>,
    snapshot: &SemanticSnapshot,
    projects: &telos_modules::ProjectUniverse,
    runtime_type_roots: &BTreeMap<TypeId, RuntimeTypeRef>,
) -> Result<AttributeExecutableChainLoweringSpec, ProjectionError> {
    use crate::compiler::attribute_plan::ChainBody;

    let mediators = chain
        .mediators
        .iter()
        .map(|mediator| {
            let (trait_name, selector) = match mediator.tier {
                crate::compiler::attribute_plan::MediationTier::Dynamic => ("DeclarationIntercept", "intercept(around)"),
                crate::compiler::attribute_plan::MediationTier::Implementation => implementation_protocol_for_frame(mediator.frame, false)?,
            };
            let witness = project_attribute_protocol_witness(
                &mediator.evidence,
                trait_name,
                selector,
                AttributeWitnessAmbientScope::Callable(target),
                snapshot,
                projects,
                runtime_type_roots,
            )?;
            let evidence = project_attribute_call_evidence(
                &mediator.evidence,
                AttributeWitnessAmbientScope::Callable(target),
                snapshot,
                projects,
                runtime_type_roots,
            )?;
            Ok(AttributeMediatorLoweringSpec {
                application: mediator.application.id.clone(),
                range: mediator.application.range,
                tier: mediator.tier,
                frame: mediator.frame,
                value: attribute_runtime_value(values, mediator.value, "attribute mediator")?,
                evidence,
                witness,
            })
        })
        .collect::<Result<Vec<_>, ProjectionError>>()?
        .into_boxed_slice();
    let body = match &chain.body {
        ChainBody::Declared => AttributeChainBodyLoweringSpec::Declared,
        ChainBody::Provided {
            application,
            frame,
            body,
            evidence,
        } => {
            let (trait_name, selector) = implementation_protocol_for_frame(*frame, true)?;
            let witness = project_attribute_protocol_witness(
                evidence,
                trait_name,
                selector,
                AttributeWitnessAmbientScope::Callable(target),
                snapshot,
                projects,
                runtime_type_roots,
            )?;
            let projected_evidence =
                project_attribute_call_evidence(evidence, AttributeWitnessAmbientScope::Callable(target), snapshot, projects, runtime_type_roots)?;
            AttributeChainBodyLoweringSpec::Provided {
                application: application.id.clone(),
                range: application.range,
                frame: *frame,
                body: attribute_runtime_value(values, *body, "attribute provided body")?,
                evidence: projected_evidence,
                witness,
            }
        }
    };
    Ok(AttributeExecutableChainLoweringSpec {
        target: target.clone(),
        rest_arm_pack: if chain
            .mediators
            .iter()
            .any(|mediator| mediator.tier == crate::compiler::attribute_plan::MediationTier::Dynamic)
            && snapshot
                .callable_signatures
                .get(target)
                .is_some_and(|signature| signature.parameters.iter().any(|parameter| parameter.rest != telos_ast::ast::RestMode::None))
        {
            let ty = snapshot
                .attribute_argument_packs
                .get(target)
                .copied()
                .ok_or_else(|| ProjectionError::StaticDataProjection(format!("missing declared argument Pack for {target:?}")))?;
            let root = runtime_type_roots
                .get(&ty)
                .copied()
                .ok_or_else(|| ProjectionError::StaticDataProjection(format!("missing runtime argument Pack root for {target:?}")))?;
            Some(runtime_type_recipe_for(&snapshot.store, ty, root))
        } else {
            None
        },
        mediators,
        body,
        forward_recipes: Arc::default(),
    })
}

/// Snapshot-local literal block target nominated for higher-order optimization.
///
/// This is deliberately not execution authority: code generation must still
/// validate body availability and block control/environment requirements before
/// specializing an invocation.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct HigherOrderBlockTargetLoweringSpec {
    pub site: telos_semantic::identity::SourceSiteId,
    pub module: ModuleId,
    pub range: SourceRange,
    /// Present only for the deliberately narrow first specialization lane:
    /// fixed parameters, one expression body, and no runtime variable reads
    /// except those parameters.
    pub specialization: Option<HigherOrderBlockSpecializationSpec>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct HigherOrderBlockSpecializationSpec {
    pub fixed_arity: u16,
}

/// Closed advisory target set attached to one higher-order `call(...)` source site.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct HigherOrderCallCandidateLoweringSpec {
    pub targets: Box<[HigherOrderBlockTargetLoweringSpec]>,
}

/// Source-side projected scalar contribution. The recipe describes the
/// actual operand; the producer coordinates are carried independently of the
/// formal call contract for subsequent bytecode-flow authentication.
#[derive(Clone, Debug, PartialEq)]
pub struct ActualScalarArgumentLoweringSpec {
    pub producer: telos_semantic::identity::ExpressionId,
    pub producer_ordinal: u32,
    pub producer_range: SourceRange,
    pub label: Option<Box<str>>,
    pub recipe: Option<RuntimeTypeRecipe>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct ActualScalarArgumentsLoweringSpec {
    /// Keep source and source-free execution in the same initial proof profile.
    pub runtime_eligible: bool,
    pub owner: telos_semantic::identity::CallableId,
    pub call: telos_semantic::identity::ExpressionId,
    pub call_ordinal: u32,
    pub target: telos_semantic::identity::CallableId,
    pub contributions: Box<[ActualScalarArgumentLoweringSpec]>,
}

/// Complete compiled lowering semantics for a single module.
#[derive(Clone, Debug, PartialEq)]
pub struct ModuleLoweringSemantics {
    pub module: ModuleId,
    /// Evaluated compile-time static constants projected for runtime materialization.
    pub static_constants: BTreeMap<String, StaticConstantLoweringSpec>,
    /// Closed, statically accepted attribute configurations attached by source lowering.
    pub attribute_configurations: BTreeMap<SourceRange, Arc<StaticConstantRuntimeDescriptor>>,
    /// Canonical callable signatures used to materialize compiler-only
    /// constructor projections without rebuilding signature authority.
    pub callable_signatures: Arc<telos_semantic::signature::CallableSignatureTable>,
    /// Canonical trait surfaces used to match rest call selectors against trait
    /// requirements during code generation.
    pub trait_surfaces: Arc<telos_semantic::traits::TraitSurfaceTable>,
    /// Canonical constructor/initializer identities shared by semantic checking and code generation.
    pub constructor_initializations: Arc<telos_semantic::signature::ConstructorInitializationTable>,
    /// Canonical stored-property relationships grouped by their declaring class.
    pub stored_properties: BTreeMap<DeclarationId, Vec<telos_semantic::signature::StoredPropertyProduct>>,
    /// Frozen privileged-attribute installation plans of this module's
    /// declarations, with provider-preflight pending callables and aborted
    /// declaration transactions.
    pub attribute_plans: Arc<crate::compiler::attribute_elaboration::ModuleAttributePlans>,
    /// Committed physical-representation products with their static payloads
    /// projected into runtime construction recipes.
    pub attribute_representations: BTreeMap<telos_semantic::attribute_analysis::AttributeStorageId, AttributeRepresentationLoweringSpec>,
    /// Frozen callable chains with every mediator/provider payload projected
    /// into runtime construction recipes.
    pub attribute_chains: BTreeMap<CallableId, AttributeExecutableChainLoweringSpec>,
    /// Receiver-qualified class-wide publication chains for inherited
    /// executables. These are distinct from source-callable chains so a child
    /// publication cannot mutate an ancestor's MethodObject.
    pub attribute_publication_chains: BTreeMap<(DeclarationId, CallableId), AttributeExecutableChainLoweringSpec>,
    /// Ordinary inherited selectors that need descendant-local aliases solely
    /// to host a publication-local class-wide chain.
    pub inherited_direct_aliases: BTreeMap<DeclarationId, Box<[InheritedDirectAliasLoweringSpec]>>,
    /// Committed registration products with key/metadata payloads already
    /// projected for atomic publication after successful module initialization.
    pub attribute_registrations: Box<[AttributeRegistrationLoweringSpec]>,
    /// Compact pure-data reflection provenance for declarations and callables.
    pub declaration_reflections: BTreeMap<DeclarationId, Arc<DeclarationReflectionLoweringSpec>>,
    /// Semantic direct-parent initializer selections keyed by their exact
    /// explicit `super` call sites.
    pub constructor_super_initializers: BTreeMap<SourceRange, CallableId>,
    /// Canonical `ConstructorOrigin::PrimaryHeader` factory selections keyed by
    /// call-site range, enabling single-schema omission, `_` default selection,
    /// and order-independent labeled arguments without exponential overloads.
    pub primary_header_calls: BTreeMap<SourceRange, CallableId>,
    /// Direct superclass declaration identity for classes declared in this module.
    pub class_superclasses: BTreeMap<DeclarationId, DeclarationId>,
    /// Canonical local-binding attachments keyed by their current source
    /// ranges. The compiler may use these facts to classify AST uses, but it
    /// never resolves names or scopes independently.
    pub bindings: BTreeMap<SourceRange, BindingId>,
    /// Reserved bottom intrinsic identities published by semantic checking.
    pub bottom_intrinsics: BTreeMap<SourceRange, telos_semantic::bottom_intrinsic::BottomIntrinsic>,
    /// Complete bilateral dispatch plans for binary operator sites, keyed by the
    /// site's source range. Lowering executes the plan; it does not rediscover
    /// candidate viability, preference, or result rules.
    pub bilateral_plans: BTreeMap<SourceRange, Arc<telos_semantic::bilateral::BilateralDispatchPlan>>,
    /// Semantically proven runtime-intrinsic lowering specifications keyed by
    /// rich lowering site and optional bilateral orientation (opt.proof.runtime-intrinsic-identity-and-proof).
    pub runtime_intrinsics: BTreeMap<RuntimeIntrinsicSiteKey, RuntimeIntrinsicLoweringSpec>,
    /// Read safety classifications for binding reads published by static flow analysis.
    pub binding_read_safeties: BTreeMap<SourceRange, telos_semantic::checker::flow::BindingReadSafety>,
    pub(crate) tuple_key_producers: BTreeMap<CallEnvironmentSite, (crate::chunk::tuple_key::KeyProducer, Option<num_bigint::BigInt>)>,
    pub type_form_values: BTreeMap<SourceRange, RuntimeTypeFormValueSpec>,
    /// Exact compiler-owned first-class TypeForm operations selected by
    /// semantic checking. Runtime lowering consumes this exact-call authority;
    /// it never intercepts by selector spelling.
    pub runtime_type_form_operations: BTreeMap<CallEnvironmentSite, RuntimeTypeFormOperation>,
    /// Checked class-side call sites, including ordinary dispatch.
    pub class_side_type_form_calls: BTreeSet<CallEnvironmentSite>,
    pub anonymous_products: BTreeMap<SourceRange, Arc<AnonymousProductConstructionLoweringSpec>>,
    /// Checker-issued source-ordered Tuple construction authority. Runtime code generation
    /// consumes this product and uses the AST only to locate the already-authorized operands.
    pub tuple_constructions: BTreeMap<SourceRange, Arc<telos_semantic::checker::TupleConstructionResolution>>,
    /// Canonical contextual algebraic realization facts keyed by their AST
    /// source range. The compiler consumes these without repeating semantic
    /// capability discovery.
    pub contextual_realizations: BTreeMap<SourceRange, Arc<ContextualRealizationLoweringSpec>>,
    /// Checked calls whose constructor belongs to the canonical intrinsic Pack.
    pub pack_constructions: BTreeSet<SourceRange>,
    pub call_environment_recipes: BTreeMap<CallEnvironmentSite, Arc<RuntimeCallEnvironmentRecipe>>,
    /// Call shapes admitted by the rest callable selected at a recipe's site.
    /// The recipe itself names only the callable's declared minimum selector.
    pub call_environment_rest_domains: BTreeMap<CallEnvironmentSite, telos_common::selector::SelectorDomain>,
    /// Conditional selected-call recipes keyed by source edge and exact
    /// callable identity; one bound family source may capture several entries.
    pub conditional_call_environment_recipes: BTreeMap<(CallEnvironmentSite, telos_semantic::identity::CallableId), Arc<RuntimeCallEnvironmentRecipe>>,
    pub enums: Box<[EnumLoweringSpec]>,
    pub data_decls: Box<[DataDeclarationLoweringSpec]>,
    pub intrinsic_runtime_facades: Box<[IntrinsicRuntimeFacadeLoweringSpec]>,
    pub inherent_impls: Box<[InherentImplLoweringSpec]>,
    pub associated: BTreeMap<LoweringSite, AssociatedLoweringSpec>,
    pub callable_references: BTreeMap<LoweringSite, CallableReferenceLoweringSpec>,
    pub family_values: BTreeSet<LoweringSite>,
    pub family_application_sites: BTreeSet<LoweringSite>,
    pub family_applications: BTreeMap<LoweringSite, FamilyApplicationLoweringSpec>,
    pub matches: BTreeMap<LoweringSite, MatchLoweringSpec>,
    pub pattern_sites: BTreeMap<LoweringSite, PatternSiteLoweringSpec>,
    pub match_tests: BTreeMap<LoweringSite, MatchTestLoweringSpec>,
    pub conditional_invocations: BTreeMap<LoweringSite, ConditionalInvocationSpec>,
    pub trait_invocations: BTreeMap<LoweringSite, TraitInvocationSpec>,
    pub trait_requirement_invocations: BTreeMap<LoweringSite, TraitRequirementInvocationSpec>,
    /// Checked call producers reachable from case-trait operations, keyed by
    /// exact semantic expression identity. The range index is only for AST
    /// compilation-site attachment and must be unique within this module.
    pub checked_case_call_sites: BTreeMap<(CallableId, ExpressionId), CheckedCaseCallSiteSpec>,
    pub checked_case_call_site_ranges: BTreeMap<SourceRange, (CallableId, ExpressionId)>,
    /// Case-correlated immutable binding initializers, keyed by semantic
    /// binding identity and separately indexed by declaration source range.
    pub checked_case_result_initializations: BTreeMap<(CallableId, BindingId), CheckedCaseResultInitializationSpec>,
    pub checked_case_result_initialization_ranges: BTreeMap<SourceRange, (CallableId, BindingId)>,
    pub case_trait_invocations: BTreeMap<SourceRange, CaseTraitInvocationSpec>,
    pub existential_requirement_invocations: BTreeMap<LoweringSite, ExistentialRequirementInvocationSpec>,
    pub existential_packs: BTreeMap<SourceRange, ExistentialPackSpec>,
    /// Runtime-checked openings of `Dynamic` values, keyed by operand range.
    pub checked_existential_packs: BTreeMap<SourceRange, CheckedExistentialPackSpec>,
    pub for_iteration_lanes: BTreeMap<SourceRange, ForIterationLoweringSpec>,
    pub positional_expansions: BTreeMap<SourceRange, PositionalExpansionLoweringSpec>,
    pub known_invalid_positional_expansions: BTreeMap<SourceRange, TypeId>,
    pub sequence_literals: BTreeMap<SourceRange, SequenceLiteralLoweringSpec>,
    /// Certified reified closure/block types keyed by `Expr::Block` range.
    pub block_types: BTreeMap<SourceRange, RuntimeTypeRecipe>,
    /// Same-snapshot higher-order call candidates projected from advisory
    /// block-target flow. These nominate optimization only; they do not
    /// authorize bypassing ordinary Function-call semantics.
    pub higher_order_call_candidates: BTreeMap<SourceRange, HigherOrderCallCandidateLoweringSpec>,
    /// Certified type-test operations keyed by the test's source range.
    pub type_tests: BTreeMap<SourceRange, TypeTestLoweringSpec>,
    /// Statements the checker proved unreachable and never analyzed. They carry
    /// no lowering facts, so the compiler must not lower them.
    pub unreachable_statements: BTreeSet<SourceRange>,
    pub detached_methods: BTreeMap<CallableId, DetachedMethodSpec>,
    pub resolved_invocations: BTreeMap<LoweringSite, ResolvedInvocationSpec>,
    /// Certified typed route arms declared by this module, keyed by the exact
    /// source callable that realizes each arm.
    pub route_arms: BTreeMap<CallableId, RouteArmLoweringSpec>,
    /// Receiver-relative effective route arm contracts. The publication
    /// receiver is part of the key so one inherited source callable can occupy
    /// different ranks in different descendants without mutating its declared
    /// route metadata.
    pub effective_route_arms: BTreeMap<(DeclarationId, CallableId), RouteArmLoweringSpec>,
    /// Generated descendant-local aliases for surviving inherited route arms.
    pub inherited_route_aliases: BTreeMap<DeclarationId, Box<[InheritedRouteAliasLoweringSpec]>>,
    /// Canonical effective abstractness of every class this module declares,
    /// taken from the snapshot's class-instantiation product. The class
    /// compiler consumes it instead of re-deriving abstractness from member
    /// symbols. Absence of a class means the fact is unavailable.
    pub abstract_classes: BTreeMap<telos_modules::DeclarationId, bool>,
    /// Attribute sites with a checked ordinary construction and marker conformance.
    pub runtime_attributes: BTreeSet<SourceRange>,
    /// Local classes with canonical marker conformance, for tier-hook validation.
    pub attribute_classes: BTreeSet<DeclarationId>,
    /// Explicit boundary classifications (`Proven` or `Checked`) for send
    /// expressions in this module, keyed by send site. Checked sites always carry
    /// the exact `Message<A, R>` construction projected from the checker.
    pub send_sites: BTreeMap<CallEnvironmentSite, crate::chunk::ExecutableSendSite>,
    pub actual_scalar_arguments: BTreeMap<CallEnvironmentSite, ActualScalarArgumentsLoweringSpec>,
    /// Orientation-specific caller-boundary rows for bilateral sends. These
    /// use the existing instruction-indexed executable side table; no
    /// bytecode operand carries the distinction.
    pub bilateral_send_sites: BTreeMap<(CallEnvironmentSite, BilateralOrientation), crate::chunk::ExecutableSendSite>,
    /// Creation evidence of generated-proxy creation sends, keyed by send
    /// site. Each is projected from the checker's static surface, never from
    /// the target's class (CAP-CLOSED, G-VM2).
    pub proxy_creation_sites: BTreeMap<CallEnvironmentSite, Arc<ProxyCreationSpec>>,
    /// Compiler-certified Family restriction evidence keyed by the exact
    /// restriction send. Ground structural protocols carry a closed selector
    /// scope; generic restrictions carry a symbolic protocol scope recipe that
    /// is instantiated only in the certified call environment.
    pub family_restriction_sites: BTreeMap<CallEnvironmentSite, Arc<FamilyRestrictionSpec>>,
    /// Compiler-certified runtime test carrier operations (`SubtypeOf<B>.asTest`,
    /// `TestOf<B>.admits(_)`, `TestOf<B>.narrow(_)`) keyed by exact call site.
    /// Lowering emits dedicated carrier bytecodes directly rather than ordinary
    /// selector dispatch.
    pub runtime_test_carrier_ops: BTreeMap<CallEnvironmentSite, RuntimeTestCarrierLoweringSpec>,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum RuntimeTypeFormOperation {
    Equal,
    Hash,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct RuntimeTestCarrierLoweringSpec {
    pub operation: telos_semantic::core_surface::RuntimeTestCarrierOperation,
    pub spec: Arc<crate::typing::membership::RuntimeTestCarrierSpec>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct FamilyRestrictionSpec {
    pub scope: telos_common::selector::SelectorScope,
    /// Compiler-certified symbolic protocol recipe used when the required
    /// selector domain cannot be enumerated until a generic caller binds Q.
    /// `None` means `scope` is already the complete certified domain.
    pub scope_type: Option<RuntimeTypeRecipe>,
    /// Exact or template runtime identity of the restricted Family result.
    /// This is carried by the certified site so runtime type identity is
    /// explicit. The protocol parameter may also be present as reification
    /// evidence, but never acts as capability authority on its own.
    pub result_type: RuntimeTypeRecipe,
}

/// Compiler-certified creation evidence for one generated-proxy creation send.
///
/// Attenuation lowers its static surface `S` to the selectors of `S`'s
/// required, routable, non-reserved entries. Its surface parameter remains
/// static-only and the VM builds the attenuation stub shape from that evidence.
///
/// Handler-bearing Proxy creation is different: ordinary and transforming
/// Proxy retain the selected source `S` in runtime generic slot 0. Ground
/// structural creation may additionally carry a finite selector projection;
/// a symbolic generic structural `S` is projected from its grounded runtime
/// surface metadata during synthesis. Neither path substitutes target `T`
/// for the selected interception source.
///
/// A handler-bearing creation (`Proxy(of:via:)`,
/// `Proxy.transforming(of:via:)`) also carries the exact handler
/// invocation the checker proved for its `Intercept`/`TransformSend` bound,
/// with the selected callable's stable `Site`/`Arm` roles. Generated proxies
/// require it: no generated stub resolves its handler by lookup.
/// Handler evidence proved at a handler-bearing proxy-creation send.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum ProxyCreationHandlerSpec {
    /// Exact conformance witness proved at this creating send.
    Exact {
        handler: Arc<InterceptionHandlerInvocationSpec>,
        coordinate: ProxyHandlerEvidenceCoordinate,
    },
    /// Statically verified forwarded/derived `Intercept` or `TransformSend`
    /// bound (for example inside a generic wrapper like `Weaver.with<I>`).
    /// Runtime resolves the exact witness from `Proxy`'s activation
    /// `conformance_environment`.
    Forwarded {
        kind: InterceptionHandlerKind,
        coordinate: ProxyHandlerEvidenceCoordinate,
    },
}

/// The wrapper identity authenticates the coordinate system. The handler
/// kind determines its unique canonical requirement and conformance obligation.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ProxyHandlerEvidenceCoordinate {
    pub wrapper: telos_type_meta::identity::StableCallableRef,
    pub slot: u16,
}

/// Shared lowering/admission authority; never used by runtime activation.
pub(crate) fn canonical_proxy_handler_coordinate(
    snapshot: &SemanticSnapshot,
    kind: InterceptionHandlerKind,
) -> Result<(ProxyHandlerEvidenceCoordinate, telos_semantic::traits::TraitRequirementId), ProjectionError> {
    use telos_semantic::identity::DispatchSide;
    let ids = telos_semantic::core_surface::identity::DispatchUniverseIds::new();
    let (wrapper, trait_owner, requirement) = match kind {
        InterceptionHandlerKind::Interceptor => ("call(of,via)", ids.interceptor, "intercept(around)"),
        InterceptionHandlerKind::Transformer => ("transforming(of,via)", ids.transformer, "transformSend(around)"),
    };
    let callable = CallableId::new(
        telos_semantic::core_surface::identity::universe_declaration(telos_native_meta::UniverseKey::Proxy),
        Selector::try_decode_exact(wrapper).expect("canonical proxy wrapper selector"),
        DispatchSide::Class,
    );
    let layout =
        crate::modules::compile::callable_generic_evidence(snapshot, &callable).map_err(|error| ProjectionError::GenericEvidenceLayout(error.to_string()))?;
    let mut matches = layout.layout().slots.iter().filter(|(key, _)| {
        key.conformance.trait_ref.declaration == trait_owner
            && key.requirement.owner == trait_owner
            && key.requirement.side == DispatchSide::Instance
            && key.requirement.selector.encode() == requirement
    });
    let Some((key, slot)) = matches.next() else {
        return Err(ProjectionError::GenericEvidenceLayout(
            "proxy wrapper is missing canonical handler evidence".into(),
        ));
    };
    if matches.next().is_some() {
        return Err(ProjectionError::GenericEvidenceLayout("proxy wrapper handler evidence is ambiguous".into()));
    }
    Ok((
        ProxyHandlerEvidenceCoordinate {
            wrapper: telos_semantic::metadata::stable_identity::to_stable_callable(&callable),
            slot: *slot,
        },
        key.requirement.clone(),
    ))
}

/// Compiler-certified creation evidence attached to a generated-proxy send.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ProxyCreationSpec {
    /// Final method exposed by the source capability, delivered through interception.
    pub final_route: Option<CallableId>,
    /// Encoded selectors that receive stubs, sorted and unique, when the
    /// creating send already has a ground structural row. `None` for a
    /// nominal surface and for a structural surface that remains symbolic in
    /// a generic wrapper; the VM shapes the former from its reified nominal
    /// class and recovers the latter from the grounded runtime surface row.
    pub selectors: Option<Box<[Box<str>]>>,
    /// Handler evidence proved at this creating send.
    pub handler: Option<ProxyCreationHandlerSpec>,
    /// Runtime recipe of the result map `F` of a transforming creation
    /// (`Closed` when ground, `Template` when forwarded through a generic wrapper).
    pub transform: Option<RuntimeTypeRecipe>,
    /// Whether the argument map `FA` of a transforming creation is an
    /// identity recipe (TMAP-IDENTITY). `false` for every other creation.
    pub argument_map_identity: bool,
}

/// The closed reserved root selector set (surfaces.md, "The implicit routed
/// `Any` base"). Reserved operations act on the proxy itself and never
/// receive a forwarding stub.
pub(crate) use telos_common::selector::RESERVED_ROOT_SELECTOR_ENCODINGS as RESERVED_ROOT_SELECTORS;

/// Whether `selector` names the instance-side body of an initializer.
///
/// An initializer `init Name(...)` lowers to a class-side factory and a paired
/// instance-side body whose selector base is `init <factory>`. That base is
/// not a source identifier, so no send can name it: the body is construction
/// machinery, not behavior. It is never a behavioral surface entry and never
/// receives a generated proxy stub.
pub(crate) fn is_initializer_body_selector(selector: &str) -> bool {
    selector.starts_with("init ")
}

/// Index of the static-only surface parameter of a generated-proxy creation
/// callable, identified by Universe identity rather than by name text.
///
/// `Capability.attenuate<P, T>(_)` returns `P`'s closed surface; `P` is
/// creation evidence only and is never bound in a runtime type environment.
pub(crate) fn proxy_creation_surface_parameter(callable: &telos_semantic::identity::CallableId) -> Option<u32> {
    telos_semantic::core_surface::attenuation_surface_parameter(callable)
}

/// Index of the type parameter whose binding supplies the promised surface
/// of a generated-proxy creation call: attenuation's static-only `P`, or the
/// handler-bearing proxy's selected source protocol `S`.
pub(crate) fn proxy_creation_evidence_parameter(callable: &telos_semantic::identity::CallableId) -> Option<u32> {
    proxy_creation_surface_parameter(callable).or_else(|| telos_semantic::core_surface::proxy_handler_surface_parameter(callable))
}

/// The argument map `FA` bound at a `Proxy.transforming<S, T, FA, FR, X>`
/// call. `None` for every other call.
pub fn proxy_argument_map_argument(
    store: &telos_semantic::types::store::TypeStore,
    specialization: &telos_semantic::checker::analysis::CallSpecialization,
) -> Option<TypeId> {
    let index = telos_semantic::core_surface::proxy_argument_map_parameter(&specialization.callable)?;
    specialization.bindings.iter().find_map(|(parameter, argument)| match argument {
        telos_semantic::types::store::StaticArgument::Term(ty) if store.type_parameter(*parameter).index == index => Some(*ty),
        _ => None,
    })
}

/// The closed result map `FR` bound at a `Proxy.transforming<S, T, FA, FR, X>`
/// call, when it is an exportable runtime type form. `None` for every other
/// call.
pub fn proxy_transform_argument(
    store: &telos_semantic::types::store::TypeStore,
    specialization: &telos_semantic::checker::analysis::CallSpecialization,
) -> Option<TypeId> {
    let index = telos_semantic::core_surface::proxy_transform_parameter(&specialization.callable)?;
    specialization.bindings.iter().find_map(|(parameter, argument)| match argument {
        telos_semantic::types::store::StaticArgument::Term(ty)
            if store.type_parameter(*parameter).index == index && telos_semantic::metadata::export::MetadataExporter::is_type_form_exportable(store, *ty) =>
        {
            Some(*ty)
        }
        _ => None,
    })
}

/// Whether `parameter` of `callable` is proxy-creation surface evidence
/// that must not become a runtime call-environment binding.
///
/// Attenuation's `P` remains static-only. A transforming Proxy's argument
/// map `FA` also remains creation-site evidence, but its source protocol `S`
/// is retained in the runtime generic environment exactly like ordinary
/// `Proxy<S, T, I>`: `rawTransform` and `rawSynthesize` both reify generic
/// slot 0 as their selected source surface. Ordinary default `T::Surface`
/// can therefore remain symbolic until runtime instantiation.
pub(crate) fn is_static_only_proxy_surface(
    store: &telos_semantic::types::store::TypeStore,
    callable: &telos_semantic::identity::CallableId,
    parameter: telos_semantic::types::id::TypeParameterId,
    _argument: &telos_semantic::types::store::StaticArgument,
) -> bool {
    let index = store.type_parameter(parameter).index;
    if proxy_creation_surface_parameter(callable) == Some(index) {
        return true;
    }
    // Transforming Proxy keeps source S reified but treats its argument map
    // FA as creation-site-only evidence. FA is consumed while synthesizing the
    // exposed surface/stub contract and must not become an ordinary runtime
    // call-environment binding.
    telos_semantic::core_surface::proxy_transforming_callable(callable) && Some(index) == telos_semantic::core_surface::proxy_argument_map_parameter(callable)
}

pub(crate) fn family_restriction_requested_type(
    specialization: &telos_semantic::checker::analysis::CallSpecialization,
    store: &telos_semantic::types::store::TypeStore,
) -> Option<TypeId> {
    use telos_semantic::types::parameter::TypeParameterOwner;
    use telos_semantic::types::store::StaticArgument;

    let index = telos_semantic::core_surface::family_restriction_protocol_parameter(&specialization.callable)?;
    specialization
        .bindings
        .iter()
        .find_map(|(parameter, argument)| {
            let parameter_data = store.type_parameter(*parameter);
            (parameter_data.index == index && matches!(&parameter_data.owner, TypeParameterOwner::Callable(owner) if owner == &specialization.callable))
                .then_some(*argument)
        })
        .and_then(|argument| match argument {
            StaticArgument::Term(ty) => Some(ty),
            _ => None,
        })
}

pub(crate) fn project_family_restriction_scope(
    specialization: &telos_semantic::checker::analysis::CallSpecialization,
    store: &telos_semantic::types::store::TypeStore,
) -> Option<telos_common::selector::SelectorScope> {
    use telos_semantic::types::store::TypeData;

    let requested = family_restriction_requested_type(specialization, store)?;
    let TypeData::Surface(row_id) = store.get(requested) else {
        return None;
    };
    store.surface_row(*row_id).confined_selector_scope(store)
}

pub(crate) fn project_family_restriction(
    specialization: &telos_semantic::checker::analysis::CallSpecialization,
    store: &telos_semantic::types::store::TypeStore,
    runtime_data_type_roots: &BTreeMap<TypeId, RuntimeTypeRef>,
    result_type: RuntimeTypeRecipe,
) -> Option<Arc<FamilyRestrictionSpec>> {
    if let Some(scope) = project_family_restriction_scope(specialization, store) {
        return Some(Arc::new(FamilyRestrictionSpec {
            scope,
            scope_type: None,
            result_type,
        }));
    }
    let requested = family_restriction_requested_type(specialization, store)?;
    let runtime_type = runtime_data_type_roots.get(&requested).copied()?;
    let scope_type = runtime_type_recipe_for(store, requested, runtime_type);
    Some(Arc::new(FamilyRestrictionSpec {
        scope: telos_common::selector::SelectorScope::default(),
        scope_type: Some(scope_type),
        result_type,
    }))
}

/// Projects the creation evidence of one proxy-creation call.
///
/// Returns `None` when the call is not a creation call, or when no
/// creation-site selector projection is available. Exact-only ground
/// structural surfaces project here. A required rest entry is intentionally
/// left symbolic rather than flattened into exact selectors; ordinary and
/// transforming Proxy retain runtime `S` so the grounded surface row remains
/// available to generated-stub synthesis. For ordinary `Proxy<S, T, I>`, a
/// non-ground `S` is likewise retained as runtime generic evidence. Evidence
/// is also absent when another argument is bound to
/// `Dynamic` (PROXY-TARGET-NOT-DYNAMIC; the checker rejects that call, and
/// this keeps lowering fail-closed regardless). An attenuation without
/// evidence, or an ordinary Proxy with neither selector evidence nor a
/// reifiable `S`, fails closed at runtime.
fn project_proxy_creation(
    specialization: &telos_semantic::checker::analysis::CallSpecialization,
    snapshot: &SemanticSnapshot,
    projects: &telos_modules::ProjectUniverse,
    runtime_data_type_roots: &BTreeMap<TypeId, RuntimeTypeRef>,
) -> Result<Option<Arc<ProxyCreationSpec>>, ProjectionError> {
    let store = &snapshot.store;
    let selectors = project_proxy_creation_selectors(specialization, store);
    let handler = project_proxy_creation_handler(specialization, snapshot, projects)?;
    let transform = proxy_transform_argument(store, specialization).and_then(|ty| {
        let runtime_ty = runtime_data_type_roots.get(&ty).copied()?;
        Some(if telos_semantic::checker::associated::contains_any_type_parameter(store, ty) {
            RuntimeTypeRecipe::Template(runtime_ty)
        } else {
            RuntimeTypeRecipe::Closed(runtime_ty)
        })
    });
    let argument_map_identity =
        proxy_argument_map_argument(store, specialization).is_some_and(|ty| telos_semantic::types::projection::is_identity_type_map(store, ty));
    if selectors.is_none() && handler.is_none() && transform.is_none() {
        return Ok(None);
    }
    Ok(Some(Arc::new(ProxyCreationSpec {
        final_route: snapshot.proxy_final_route(specialization),
        selectors,
        handler,
        transform,
        argument_map_identity,
    })))
}

/// Selector-set evidence of a structural creation surface (see
/// [`project_proxy_creation`]).
pub(crate) fn project_proxy_creation_selectors(
    specialization: &telos_semantic::checker::analysis::CallSpecialization,
    store: &telos_semantic::types::store::TypeStore,
) -> Option<Box<[Box<str>]>> {
    use telos_semantic::types::store::StaticArgument;

    let index = proxy_creation_evidence_parameter(&specialization.callable)?;
    let surface = specialization
        .bindings
        .iter()
        .find_map(|(parameter, argument)| (store.type_parameter(*parameter).index == index).then_some(*argument))?;
    if specialization
        .bindings
        .iter()
        .any(|(parameter, argument)| store.type_parameter(*parameter).index != index && matches!(argument, StaticArgument::DynamicType))
    {
        return None;
    }
    let StaticArgument::Term(surface) = surface else {
        return None;
    };
    let row_id = if proxy_creation_surface_parameter(&specialization.callable).is_some() {
        telos_semantic::core_surface::ground_capability_attenuation_surface(store, surface)?
    } else {
        telos_semantic::core_surface::ground_attenuation_surface(store, surface)?
    };
    let row = store.surface_row(row_id);
    let mut selectors = row
        .entries
        .iter()
        .filter(|entry| !entry.optional && entry.arms.iter().any(|arm| arm.routable))
        .map(|entry| entry.selector.encode())
        .chain(
            row.rest_entries
                .iter()
                .filter(|entry| !entry.optional && entry.arms.iter().any(|arm| arm.routable))
                .map(|entry| entry.domain.encode()),
        )
        .filter(|selector| !RESERVED_ROOT_SELECTORS.contains(&selector.as_str()))
        .map(String::into_boxed_str)
        .collect::<Vec<_>>();
    selectors.sort();
    selectors.dedup();
    Some(selectors.into_boxed_slice())
}

/// Handler evidence proved for the `Intercept`/`TransformSend` bound of a
/// handler-bearing creation call.
///
/// Exact conformance evidence carries the selected handler invocation, its
/// requirement targets and stable `Site`/`Arm` roles. Forwarded or derived
/// generic evidence carries the handler kind and canonical wrapper coordinate;
/// runtime reads the exact witness from the creating activation's environment. No
/// handler is rediscovered by name or by target inspection.
fn project_proxy_creation_handler(
    specialization: &telos_semantic::checker::analysis::CallSpecialization,
    snapshot: &SemanticSnapshot,
    projects: &telos_modules::ProjectUniverse,
) -> Result<Option<ProxyCreationHandlerSpec>, ProjectionError> {
    if telos_semantic::core_surface::proxy_handler_surface_parameter(&specialization.callable).is_none() {
        return Ok(None);
    }
    let kind = if telos_semantic::core_surface::proxy_transforming_callable(&specialization.callable) {
        InterceptionHandlerKind::Transformer
    } else {
        InterceptionHandlerKind::Interceptor
    };
    let (coordinate, requirement) = canonical_proxy_handler_coordinate(snapshot, kind)?;
    if coordinate.wrapper != telos_semantic::metadata::stable_identity::to_stable_callable(&specialization.callable) {
        return Err(ProjectionError::GenericEvidenceLayout(
            "proxy handler coordinate belongs to a different callable".into(),
        ));
    }
    let mut bindings = specialization
        .conformances
        .iter()
        .filter(|binding| binding.callee_conformance.trait_ref.declaration == requirement.owner);
    let Some(binding) = bindings.next() else {
        return Ok(None);
    };
    if bindings.next().is_some() {
        return Err(ProjectionError::GenericEvidenceLayout(
            "proxy creation carries ambiguous handler conformance bindings".into(),
        ));
    }
    match &binding.source {
        telos_semantic::checker::analysis::GenericCallConformanceSource::Exact { evidence } => {
            let template = evidence
                .requirements
                .get(&requirement)
                .ok_or_else(|| ProjectionError::MissingTraitRequirementSlot(requirement.clone()))?;
            let view = evidence
                .requirement_views
                .get(&requirement)
                .ok_or_else(|| ProjectionError::MissingTraitRequirementSlot(requirement.clone()))?;
            let selection = telos_semantic::trait_dispatch::TraitDispatchSelection {
                source_impl: evidence.source_impl.clone(),
                source_head: evidence.source_head.clone(),
                exact_target: evidence.exact_target,
                exact_trait_ref: evidence.exact_trait_ref.clone(),
                requirement: requirement.clone(),
                callable: telos_semantic::trait_dispatch::selected_callable(template),
                signature: view.signature.clone(),
                evidence_fingerprint: evidence.fingerprint,
                evidence: telos_semantic::generic_evidence::GenericConformanceEvidence::Exact(Arc::clone(evidence)),
                selection: template.clone(),
                requirement_targets: evidence.requirements.clone(),
            };
            Ok(
                project_interception_handler_invocation_spec(&selection, snapshot, projects)?.map(|handler| ProxyCreationHandlerSpec::Exact {
                    handler: Arc::new(handler),
                    coordinate,
                }),
            )
        }
        telos_semantic::checker::analysis::GenericCallConformanceSource::Forwarded { .. }
        | telos_semantic::checker::analysis::GenericCallConformanceSource::Derived { .. } => Ok(Some(ProxyCreationHandlerSpec::Forwarded { kind, coordinate })),
        telos_semantic::checker::analysis::GenericCallConformanceSource::CompilerDerived { .. } => Ok(None),
    }
}

/// Semantic expected-type atoms for one route slot, projected to runtime handles.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct RouteExpectedSlotLoweringSpec {
    pub slot: u16,
    pub atoms: Box<[RuntimeTypeRef]>,
    pub subtype_of: Box<[Box<[u16]>]>,
    pub arm_atoms: Box<[Box<[u16]>]>,
    pub arm_always: Box<[bool]>,
}

/// Executable projection of one certified typed route arm.
///
/// The compiler attaches it to the arm's method object; the runtime assembles
/// one route head per selector entry whose arms are ordered by `rank`, the
/// canonical specificity-respecting arm order. Selection evaluates `slots`
/// in order and never re-derives route semantics.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct RouteArmLoweringSpec {
    /// Canonical rank of the arm within its route entry.
    pub rank: u16,
    /// Number of arms in the entry.
    pub arm_count: u16,
    /// Fixed runtime-tested slots with the runtime classes admitted by this arm.
    ///
    /// This includes shared entry-contract slots as well as the discriminating
    /// subset. An empty class list admits every value.
    pub slots: Box<[(u16, Box<[DeclarationId]>)]>,
    /// Shared certified diagnostic data in canonical slot and arm order.
    pub expected: Arc<[RouteExpectedSlotLoweringSpec]>,
}

/// Descendant-local executable alias for one surviving inherited effective
/// route arm. The source callable remains owned by its declaring ancestor;
/// receiver is the publication owner whose local route head contains the
/// alias. parent_rank names the exact arm of the immediate parent's effective
/// route and is intentionally independent of the descendant rank.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct InheritedRouteAliasLoweringSpec {
    pub receiver: DeclarationId,
    pub side: telos_semantic::identity::DispatchSide,
    pub selector: Selector,
    pub source_callable: CallableId,
    pub parent: telos_semantic::routes::EffectiveRouteKey,
    pub parent_rank: u16,
}

/// Descendant-local alias for one ordinary inherited selector when a
/// publication-local class-wide mediator must wrap the inherited behavior.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct InheritedDirectAliasLoweringSpec {
    pub receiver: DeclarationId,
    pub side: telos_semantic::identity::DispatchSide,
    pub selector: Selector,
    pub source_callable: CallableId,
}

/// Certified lowering of one `is` / `is not` expression
/// (`docs/spec/lang/typing/type-tests.md` §29.1). The compiler evaluates the
/// subject exactly once and then executes this operation; it never sends
/// `is`, compiles the target as a value, or re-derives membership.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct TypeTestLoweringSpec {
    /// `true` for `is not`; applied to the runtime membership result.
    pub negated: bool,
    /// The checker-certified membership operation.
    pub operation: TypeTestLoweringOperation,
}

/// Executable membership operation for one certified type test.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum TypeTestLoweringOperation {
    /// Statically decided membership; the payload is the observed result
    /// after negation. The subject is still evaluated and discarded.
    Constant(bool),
    /// Runtime class ancestry against these canonical class declarations.
    NominalAncestry { classes: Box<[DeclarationId]> },
    /// Membership against a target instantiated from the current generic frame.
    Reified(Arc<crate::typing::membership::ReifiedTypeTestSpec>),
    /// Runtime structural surface membership against ground protocol types.
    Surface(Arc<crate::typing::membership::SurfaceTestSpec>),
    /// Membership against a runtime-selected `TestOf<B>` / `Meta<B>` carrier
    /// value evaluated after the subject.
    RuntimeCarrier(Arc<crate::typing::membership::RuntimeTestCarrierSpec>),
}

/// Checked sequence literal lowering specification (COLL006.C1.P1).
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SequenceLiteralLoweringSpec {
    pub family: telos_semantic::checker::SequenceLiteralFamily,
    pub construction: telos_semantic::checker::SequenceConstructionPlan,
    pub extent: Option<TypeId>,
    pub exact_expansions: std::collections::BTreeMap<SourceRange, telos_semantic::checker::SequenceExpansionResolution>,
    /// Checked host encoding of canonical extent for construction bytecodes.
    pub expected_extent: Option<u32>,
    pub exact_expansion_counts: BTreeMap<SourceRange, u32>,
    /// Exact runtime type recipe (`List<T>`, `Array<T>`, `Vector<T, N>`) to retain when exportable.
    pub exact_type: Option<RuntimeTypeRecipe>,
}

pub(crate) fn attach_runtime_trait_environments(lowering: &mut ModuleLoweringSemantics, environments: &RuntimeTraitEnvironmentBindings) {
    for (site, spec) in lowering.trait_invocations.iter_mut() {
        let key = (
            site.call_environment_site(),
            spec.selection.source_head.clone(),
            spec.selection.requirement.clone(),
        );
        if let Some(bindings) = environments.get(&key) {
            spec.type_bindings = bindings.clone();
        }
    }

    for (site, spec) in lowering.callable_references.iter_mut() {
        if let CallableReferenceLoweringSpec::MakeBoundFamily {
            trait_invocation,
            pattern_trait_invocations,
            ..
        }
        | CallableReferenceLoweringSpec::MakeUnboundFamily {
            trait_invocation,
            pattern_trait_invocations,
            ..
        } = spec
        {
            for invocation in trait_invocation
                .iter_mut()
                .map(Box::as_mut)
                .chain(pattern_trait_invocations.iter_mut().map(|(_, invocation)| invocation))
            {
                let key = (
                    site.call_environment_site(),
                    invocation.selection.source_head.clone(),
                    invocation.selection.requirement.clone(),
                );
                if let Some(bindings) = environments.get(&key) {
                    invocation.type_bindings = bindings.clone();
                }
            }
        }
    }

    fn attach_requirement(requirement: &mut ForIterationRequirementSpec, range: SourceRange, environments: &RuntimeTraitEnvironmentBindings) {
        let ForIterationRequirementSpec::Selected(spec) = requirement else { return };
        let key = (
            CallEnvironmentSite::source_range(range),
            spec.selection.source_head.clone(),
            spec.selection.requirement.clone(),
        );
        if let Some(bindings) = environments.get(&key) {
            spec.type_bindings = bindings.clone();
        }
    }

    for spec in lowering.for_iteration_lanes.values_mut() {
        let range = spec.source;
        attach_requirement(&mut spec.iterator, range, environments);
        attach_requirement(&mut spec.next, range, environments);
    }

    for spec in lowering.positional_expansions.values_mut() {
        let range = spec.source;
        attach_requirement(&mut spec.iterator, range, environments);
        attach_requirement(&mut spec.next, range, environments);
    }

    for realization in lowering.contextual_realizations.values_mut() {
        let spec = Arc::make_mut(realization);
        attach_requirement(&mut spec.realization, spec.source_range, environments);
        if let ContextualRealizationOperationLowering::Basis {
            coefficient_one: Some(invocation),
            ..
        } = &mut spec.operation
        {
            attach_requirement(invocation, spec.source_range, environments);
        }
    }
}

impl ModuleLoweringSemantics {
    pub fn new(module: ModuleId) -> Self {
        Self {
            module,
            static_constants: BTreeMap::new(),
            attribute_configurations: BTreeMap::new(),
            callable_signatures: Arc::new(telos_semantic::signature::CallableSignatureTable::default()),
            trait_surfaces: Arc::new(telos_semantic::traits::TraitSurfaceTable::default()),
            constructor_initializations: Arc::new(telos_semantic::signature::ConstructorInitializationTable::default()),
            stored_properties: BTreeMap::new(),
            attribute_plans: Arc::default(),
            attribute_representations: BTreeMap::new(),
            attribute_chains: BTreeMap::new(),
            attribute_publication_chains: BTreeMap::new(),
            inherited_direct_aliases: BTreeMap::new(),
            attribute_registrations: Box::new([]),
            declaration_reflections: BTreeMap::new(),
            constructor_super_initializers: BTreeMap::new(),
            primary_header_calls: BTreeMap::new(),
            class_superclasses: BTreeMap::new(),
            bindings: BTreeMap::new(),
            bottom_intrinsics: BTreeMap::new(),
            bilateral_plans: BTreeMap::new(),
            runtime_intrinsics: BTreeMap::new(),
            binding_read_safeties: BTreeMap::new(),
            tuple_key_producers: BTreeMap::new(),
            type_form_values: BTreeMap::new(),
            class_side_type_form_calls: BTreeSet::new(),
            anonymous_products: BTreeMap::new(),
            tuple_constructions: BTreeMap::new(),
            contextual_realizations: BTreeMap::new(),
            pack_constructions: BTreeSet::new(),
            call_environment_recipes: BTreeMap::new(),
            call_environment_rest_domains: BTreeMap::new(),
            conditional_call_environment_recipes: BTreeMap::new(),
            enums: Box::new([]),
            data_decls: Box::new([]),
            intrinsic_runtime_facades: Box::new([]),
            inherent_impls: Box::new([]),
            associated: BTreeMap::new(),
            callable_references: BTreeMap::new(),
            family_values: BTreeSet::new(),
            family_application_sites: BTreeSet::new(),
            family_applications: BTreeMap::new(),
            matches: BTreeMap::new(),
            pattern_sites: BTreeMap::new(),
            match_tests: BTreeMap::new(),
            conditional_invocations: BTreeMap::new(),
            trait_invocations: BTreeMap::new(),
            trait_requirement_invocations: BTreeMap::new(),
            checked_case_call_sites: BTreeMap::new(),
            checked_case_call_site_ranges: BTreeMap::new(),
            checked_case_result_initializations: BTreeMap::new(),
            checked_case_result_initialization_ranges: BTreeMap::new(),
            case_trait_invocations: BTreeMap::new(),
            existential_requirement_invocations: BTreeMap::new(),
            existential_packs: BTreeMap::new(),
            checked_existential_packs: BTreeMap::new(),
            for_iteration_lanes: BTreeMap::new(),
            positional_expansions: BTreeMap::new(),
            known_invalid_positional_expansions: BTreeMap::new(),
            sequence_literals: BTreeMap::new(),
            block_types: BTreeMap::new(),
            higher_order_call_candidates: BTreeMap::new(),
            type_tests: BTreeMap::new(),
            unreachable_statements: BTreeSet::new(),
            detached_methods: BTreeMap::new(),
            resolved_invocations: BTreeMap::new(),
            route_arms: BTreeMap::new(),
            effective_route_arms: BTreeMap::new(),
            inherited_route_aliases: BTreeMap::new(),
            abstract_classes: BTreeMap::new(),
            runtime_attributes: BTreeSet::new(),
            attribute_classes: BTreeSet::new(),
            send_sites: BTreeMap::new(),
            actual_scalar_arguments: BTreeMap::new(),
            bilateral_send_sites: BTreeMap::new(),
            proxy_creation_sites: BTreeMap::new(),
            family_restriction_sites: BTreeMap::new(),
            runtime_type_form_operations: BTreeMap::new(),
            runtime_test_carrier_ops: BTreeMap::new(),
        }
    }
}

/// Errors occurring during semantic-to-lowering projection.
#[derive(Clone, Debug, Error, PartialEq)]
pub enum ProjectionError {
    /// A send through an existential receiver (`any Tr`) reached lowering
    /// before the runtime existential representation exists.
    #[error("dispatch through an existential `any` receiver has no runtime representation yet (requirement {0:?})")]
    ExistentialDispatchUnsupported(telos_semantic::traits::TraitRequirementId),
    #[error("generic evidence layout error: {0}")]
    GenericEvidenceLayout(String),
    #[error("contextual realization cannot lower this generic evidence shape: {0}")]
    UnsupportedContextualRealizationEvidence(&'static str),
    #[error("data type metadata projection failed: {0}")]
    DataTypeMetadata(String),
    #[error("mandatory Tuple at result has no exact executable site at {0:?}")]
    MissingMandatoryTupleAtSite(ExpressionId),
    #[error("ambiguous lowering site attachment at {0:?}")]
    AmbiguousLoweringSiteAttachment(LoweringSite),
    #[error("ambiguous constructor super-initializer attachment at {0:?}")]
    AmbiguousConstructorSuperInitializerAttachment(SourceRange),
    #[error("ambiguous contextual algebraic realization at {0:?}")]
    AmbiguousContextualRealization(SourceRange),
    /// Two certified type tests at one source range disagree.
    #[error("ambiguous certified type test at {0:?}")]
    AmbiguousTypeTest(SourceRange),
    #[error("contextual algebraic realization {0:?} requires runtime reification for an assumed class-side receiver")]
    AssumedContextualRealizationReceiver(ExpressionId),
    #[error("contextual algebraic realization {0:?} has no canonical type-parameter receiver")]
    MissingContextualRealizationTypeParameter(ExpressionId),
    #[error("contextual algebraic realization {0:?} has no canonical nominal class receiver")]
    MissingContextualRealizationClass(ExpressionId),
    #[error("missing source range for expression {0:?}")]
    MissingSourceRange(ExpressionId),
    #[error("missing variant metadata for {0:?}")]
    MissingVariantMetadata(VariantId),
    #[error("missing field layout for field {0:?} in variant {1:?}")]
    MissingFieldLayout(Box<VariantFieldId>, Box<VariantId>),
    #[error("missing pattern binding for {0:?}")]
    MissingPatternBinding(telos_semantic::identity::BindingId),
    #[error("pattern binding index overflow for {0}")]
    PatternBindingIndexOverflow(usize),
    #[error("arity overflow for length {0}")]
    ArityOverflow(usize),
    #[error("slot overflow for index {0}")]
    SlotOverflow(usize),
    #[error("non-proven match reached executable lowering for expression {0:?}")]
    NonProvenMatch(ExpressionId),
    #[error("invalid case-trait lowering authority: {0}")]
    InvalidCaseTraitInvocation(String),
    #[error("callable reference carried an invalid lowering specification")]
    InvalidCallableReferenceSpec,
    #[error("missing constructor metadata for variant {0:?}")]
    MissingConstructorMetadata(VariantId),
    #[error("missing data metadata for {0:?}")]
    MissingDataMetadata(DeclarationId),
    #[error("invalid executable type-pattern specification")]
    InvalidTypePatternSpec,
    #[error("invalid anonymous product construction specification")]
    InvalidAnonymousProductSpec,
    #[error("open or unrepresentable data construction type {result_type:?} for {constructor:?}")]
    OpenDataConstructionType { constructor: DataConstructorId, result_type: TypeId },
    #[error("data constructor {constructor:?} did not materialize an exact product shape")]
    SymbolicDataProductShape { constructor: DataConstructorId },
    #[error("data constructor {constructor:?} is missing a complete argument mapping")]
    MissingDataArgumentMapping { constructor: DataConstructorId },
    /// A Data-construction type root required by the module's census is absent
    /// from portable metadata (or the source-side root map), so projection fails closed.
    #[error("portable metadata is missing runtime Data type root `{key}` for module {module}")]
    MissingRuntimeDataTypeRoot { module: ModuleId, key: String },
    /// The number of exported Data-construction roots for a module differs from the number of
    /// census entries it must bind, so ordinal binding would be ambiguous.
    #[error("module {module} exports {found} runtime Data type roots but its census requires {expected}")]
    RuntimeDataTypeRootCountMismatch { module: ModuleId, expected: usize, found: usize },
    #[error("static Data value graph could not be projected: {0}")]
    StaticDataProjection(String),
    #[error("missing executable slot for trait requirement {0:?}")]
    MissingTraitRequirementSlot(telos_semantic::traits::TraitRequirementId),
    #[error("missing conformance metadata for callable owner {0:?}")]
    MissingConformanceMetadata(ImplId),
    #[error("static associated result cannot be lowered as a runtime value")]
    StaticAssociatedResultInRuntimeContext,
    #[error("invalid canonical interception handler ground-binding projection: {0}")]
    InvalidInterceptionHandlerGroundBindings(String),
    #[error("ambiguous checked/proven send site at {0:?}")]
    AmbiguousSendSite(CallEnvironmentSite),
}

fn contains_exact_case(store: &telos_semantic::types::TypeStore, ty: TypeId) -> bool {
    use telos_semantic::types::store::TypeData;
    match store.get(ty) {
        TypeData::ExactCase { .. } => true,
        TypeData::Applied { origin, arguments } => {
            contains_exact_case(store, *origin)
                || arguments.iter().any(|argument| match argument {
                    telos_semantic::types::store::StaticArgument::Term(argument) => contains_exact_case(store, *argument),
                    telos_semantic::types::store::StaticArgument::RecordRow(row) => contains_exact_case_in_row(store, *row),
                    telos_semantic::types::store::StaticArgument::DynamicType | telos_semantic::types::store::StaticArgument::Value(_) => false,
                })
        }
        TypeData::Union(members) => members.iter().any(|&m| contains_exact_case(store, m)),
        TypeData::Tuple(elems) => elems.elements.iter().any(|e| contains_exact_case(store, e.ty)),
        TypeData::Record(row_id) => contains_exact_case_in_row(store, *row_id),
        TypeData::Callable(call) => call.parameters.iter().any(|p| contains_exact_case(store, p.ty)) || contains_exact_case(store, call.return_type),
        TypeData::Lambda(lambda_id) => {
            let mut free_types = Vec::new();
            let lambda = store.arena().get_lambda(*lambda_id);
            store.arena().collect_free_types(lambda.body, &mut free_types);
            free_types.into_iter().any(|free_type| contains_exact_case(store, free_type))
        }
        TypeData::TypeMemberProjection(projection) => {
            let subject_contains_exact_case = match projection.subject {
                telos_semantic::types::type_member::ProjectionSubject::Type(subject) => contains_exact_case(store, subject),
                telos_semantic::types::type_member::ProjectionSubject::RecordRow(row) => contains_exact_case_in_row(store, row),
            };
            subject_contains_exact_case
                || projection.arguments.iter().any(|argument| match argument {
                    telos_semantic::types::type_member::TypeMemberArgument::Type(argument) => contains_exact_case(store, *argument),
                    telos_semantic::types::type_member::TypeMemberArgument::RecordRow(row) => contains_exact_case_in_row(store, *row),
                    telos_semantic::types::type_member::TypeMemberArgument::Const(_) => false,
                })
        }
        _ => false,
    }
}

fn contains_exact_case_in_row(store: &telos_semantic::types::TypeStore, row_id: telos_semantic::types::RecordRowId) -> bool {
    let row = store.record_row(row_id);
    row.fields.iter().any(|field| contains_exact_case(store, field.ty))
        || match row.tail {
            telos_semantic::types::RecordRowTail::Projection(projection) => contains_exact_case(store, projection),
            telos_semantic::types::RecordRowTail::Closed | telos_semantic::types::RecordRowTail::Parameter(_) => false,
            telos_semantic::types::RecordRowTail::Anonymous(telos_semantic::types::row::AnonymousRecordRemainder::Unconstrained { key_type }) => {
                contains_exact_case(store, key_type)
            }
            telos_semantic::types::RecordRowTail::Anonymous(telos_semantic::types::row::AnonymousRecordRemainder::Typed { key_type, value_type }) => {
                contains_exact_case(store, key_type) || contains_exact_case(store, value_type)
            }
        }
}

fn build_variant_construction_spec(
    snapshot: &SemanticSnapshot,
    projects: &telos_modules::ProjectUniverse,
    variant: &VariantId,
    result_type: TypeId,
    arity: u8,
    portable_runtime_type: Option<RuntimeTypeRef>,
) -> Result<Arc<VariantConstructionLoweringSpec>, ProjectionError> {
    let exporter = telos_semantic::metadata::MetadataExporter::new(&snapshot.store, None, None, None, telos_type_meta::header::MetadataProfile::RuntimePublic)
        .with_project_universe(projects)
        .with_algebraic_semantics(&snapshot.data_semantics, &snapshot.enum_semantics)
        .with_class_instantiation(&snapshot.class_instantiation)
        .with_associated_static_domains(snapshot.associated_static_domains.as_ref());
    let metadata = exporter
        .build_bundle(&[(&variant.owner.module, "variant", result_type)])
        .map_err(|error| ProjectionError::DataTypeMetadata(error.to_string()))?;
    let runtime_root = metadata
        .runtime_roots
        .first()
        .ok_or_else(|| ProjectionError::DataTypeMetadata("missing runtime sum type root".to_string()))?;
    let runtime_type = portable_runtime_type.unwrap_or(RuntimeTypeRef::Base {
        pool: crate::typing::MetadataPoolId(u32::MAX),
        node: runtime_root.form,
    });
    let type_recipe = if telos_semantic::checker::associated::contains_type_parameter_through_projections(&snapshot.store, result_type) {
        RuntimeTypeRecipe::Template(runtime_type)
    } else {
        RuntimeTypeRecipe::Closed(runtime_type)
    };
    Ok(Arc::new(VariantConstructionLoweringSpec {
        variant: variant.clone(),
        arity,
        exact_type: Some(Arc::new(metadata)),
        type_recipe,
    }))
}

fn build_data_construction_spec(
    snapshot: &SemanticSnapshot,
    projects: &telos_modules::ProjectUniverse,
    constructor: &DataConstructorId,
    result_type: TypeId,
    arity: u8,
    argument_mapping: Option<Box<[u32]>>,
    portable_runtime_type: Option<RuntimeTypeRef>,
) -> Result<Arc<DataConstructionLoweringSpec>, ProjectionError> {
    let info = snapshot
        .data_semantics
        .data_info(&constructor.owner)
        .ok_or_else(|| ProjectionError::MissingDataMetadata(constructor.owner.clone()))?;
    build_data_construction_spec_with_info(
        snapshot,
        projects,
        constructor,
        info,
        result_type,
        arity,
        argument_mapping,
        portable_runtime_type,
    )
}

pub(super) fn build_data_construction_spec_with_info(
    snapshot: &SemanticSnapshot,
    projects: &telos_modules::ProjectUniverse,
    constructor: &DataConstructorId,
    info: &telos_semantic::DataInfo,
    result_type: TypeId,
    arity: u8,
    argument_mapping: Option<Box<[u32]>>,
    portable_runtime_type: Option<RuntimeTypeRef>,
) -> Result<Arc<DataConstructionLoweringSpec>, ProjectionError> {
    if contains_exact_case(&snapshot.store, result_type) {
        return Err(ProjectionError::OpenDataConstructionType {
            constructor: constructor.clone(),
            result_type,
        });
    }
    let mut shape_store = (*snapshot.store).clone();
    let materialized_shape = telos_semantic::data_semantics::materialize_data_product_shape(&mut shape_store, info, result_type)
        .map_err(|error| ProjectionError::DataTypeMetadata(format!("{}: {}: {error}", constructor.owner.name, snapshot.store.format_type(result_type))))?;
    if materialized_shape.state != telos_semantic::data_semantics::DataProductShapeState::Concrete {
        return Err(ProjectionError::SymbolicDataProductShape {
            constructor: constructor.clone(),
        });
    }
    let exporter = telos_semantic::metadata::MetadataExporter::new(&snapshot.store, None, None, None, telos_type_meta::header::MetadataProfile::RuntimePublic)
        .with_project_universe(projects)
        .with_algebraic_semantics(&snapshot.data_semantics, &snapshot.enum_semantics)
        .with_class_instantiation(&snapshot.class_instantiation)
        .with_associated_static_domains(snapshot.associated_static_domains.as_ref());
    let metadata = exporter
        .build_bundle(&[(&constructor.owner.module, "data", result_type)])
        .map_err(|error| ProjectionError::DataTypeMetadata(error.to_string()))?;
    let argument_to_component = match argument_mapping {
        Some(mapping) => mapping,
        None if !info.shape_template.has_expansions() => (0..u32::from(arity)).collect(),
        None => {
            return Err(ProjectionError::MissingDataArgumentMapping {
                constructor: constructor.clone(),
            });
        }
    };
    if argument_to_component.len() != usize::from(arity) {
        return Err(ProjectionError::MissingDataArgumentMapping {
            constructor: constructor.clone(),
        });
    }
    let mut component_to_logical = vec![u32::MAX; info.components.len()];
    for (logical_index, component) in materialized_shape.components.iter().enumerate() {
        if let Some(component_id) = component.component.as_ref() {
            let component_index = component_id.index as usize;
            let Some(slot) = component_to_logical.get_mut(component_index) else {
                return Err(ProjectionError::SymbolicDataProductShape {
                    constructor: constructor.clone(),
                });
            };
            *slot = u32::try_from(logical_index).map_err(|_| ProjectionError::SlotOverflow(logical_index))?;
        }
    }
    if component_to_logical.contains(&u32::MAX) {
        return Err(ProjectionError::SymbolicDataProductShape {
            constructor: constructor.clone(),
        });
    }
    // Pool 0 is reserved here for roots owned by the program's persisted
    // RuntimePublic metadata bundle. A source-only exact bundle is deliberately
    // marked with an impossible placeholder so materialization cannot
    // accidentally reinterpret its node index as a P7 node.
    let runtime_root = metadata
        .runtime_roots
        .first()
        .ok_or_else(|| ProjectionError::DataTypeMetadata("missing runtime data type root".to_string()))?;
    let runtime_type = portable_runtime_type.unwrap_or(RuntimeTypeRef::Base {
        pool: crate::chunk::EXACT_BUNDLE_PLACEHOLDER_POOL,
        node: runtime_root.form,
    });
    let type_recipe = if telos_semantic::checker::associated::contains_type_parameter_through_projections(&snapshot.store, result_type) {
        RuntimeTypeRecipe::Template(runtime_type)
    } else {
        RuntimeTypeRecipe::Closed(runtime_type)
    };

    Ok(Arc::new(DataConstructionLoweringSpec {
        constructor: constructor.clone(),
        exact_type: Some(Arc::new(metadata)),
        type_recipe,
        layout: crate::product::ProductLayoutSpec::new(
            materialized_shape
                .components
                .iter()
                .enumerate()
                .map(|(logical_index, component)| crate::product::ProductComponentSpec {
                    logical_index: logical_index as u32,
                    // A concrete shape leaves `ty` empty only for a `Dynamic` component.
                    repr: component
                        .ty
                        .map_or(crate::product::ProductSlotRepr::Value, |ty| project_slot_repr_type(ty, &shape_store)),
                })
                .collect(),
        ),
        argument_to_component,
        component_to_logical: component_to_logical.into_boxed_slice(),
    }))
}

fn project_data_constructor_target(
    snapshot: &SemanticSnapshot,
    projects: &telos_modules::ProjectUniverse,
    constructor: &DataConstructorId,
    callable_type: TypeId,
    argument_mapping: Option<Box<[u32]>>,
    runtime_data_type_roots: &BTreeMap<TypeId, RuntimeTypeRef>,
) -> Result<ExecutableInvocationTarget, ProjectionError> {
    use telos_semantic::types::store::TypeData;
    let (result_type, signature_arity) = match snapshot.store.get(callable_type) {
        TypeData::Callable(call) => (call.return_type, call.parameters.len()),
        _ => {
            let info = snapshot
                .data_semantics
                .data_info(&constructor.owner)
                .ok_or_else(|| ProjectionError::MissingDataMetadata(constructor.owner.clone()))?;
            (info.constructor.result_type_template, info.components.len())
        }
    };
    let arity = argument_mapping.as_ref().map_or(signature_arity, |mapping| mapping.len());
    let arity_u8 = u8::try_from(arity).map_err(|_| ProjectionError::ArityOverflow(arity))?;
    let construction = build_data_construction_spec(
        snapshot,
        projects,
        constructor,
        result_type,
        arity_u8,
        argument_mapping,
        runtime_data_type_roots.get(&result_type).copied(),
    )?;
    Ok(ExecutableInvocationTarget::DataConstructor {
        constructor: constructor.clone(),
        construction,
    })
}

fn collect_block_target_sites(shape: &telos_semantic::advisory::ValueShape, out: &mut Vec<telos_semantic::identity::SourceSiteId>) -> bool {
    match shape {
        telos_semantic::advisory::ValueShape::BlockSite(site) => {
            out.push(site.clone());
            true
        }
        telos_semantic::advisory::ValueShape::Union(alternatives) => {
            !alternatives.is_empty() && alternatives.iter().all(|shape| collect_block_target_sites(shape, out))
        }
        _ => false,
    }
}

fn source_site_owner_module(owner: &telos_semantic::identity::SourceOwner) -> ModuleId {
    match owner {
        telos_semantic::identity::SourceOwner::Module(module) => module.clone(),
        telos_semantic::identity::SourceOwner::Callable(callable) => callable.module().clone(),
    }
}

fn project_higher_order_call_candidates(
    module: &ModuleId,
    snapshot: &SemanticSnapshot,
    block_specializations: &BTreeMap<SourceRange, HigherOrderBlockSpecializationSpec>,
) -> BTreeMap<SourceRange, HigherOrderCallCandidateLoweringSpec> {
    let Some(shard) = snapshot.advisory().module(module) else {
        return BTreeMap::new();
    };
    let mut projected = BTreeMap::new();
    for (call_site_id, fact) in shard.higher_order_calls.iter() {
        let Some(call_site) = snapshot.source_site(call_site_id) else {
            continue;
        };
        let mut target_ids = Vec::new();
        if !collect_block_target_sites(&fact.shape, &mut target_ids) {
            continue;
        }
        target_ids.sort();
        target_ids.dedup();
        let mut targets = Vec::with_capacity(target_ids.len());
        let mut complete = true;
        for target_id in target_ids {
            let Some(target_site) = snapshot.source_site(&target_id) else {
                complete = false;
                break;
            };
            targets.push(HigherOrderBlockTargetLoweringSpec {
                module: source_site_owner_module(&target_id.owner),
                range: target_site.range,
                specialization: block_specializations.get(&target_site.range).cloned(),
                site: target_id,
            });
        }
        if complete && !targets.is_empty() {
            projected.insert(
                call_site.range,
                HigherOrderCallCandidateLoweringSpec {
                    targets: targets.into_boxed_slice(),
                },
            );
        }
    }
    projected
}

/// Projects formal snapshot products into an immutable `ModuleLoweringSemantics` bundle.
pub fn build_module_lowering_semantics(
    module: &ModuleId,
    snapshot: &SemanticSnapshot,
    projects: &telos_modules::ProjectUniverse,
) -> Result<ModuleLoweringSemantics, ProjectionError> {
    build_module_lowering_semantics_with_runtime_types_and_calls(module, snapshot, projects, &BTreeMap::new(), &BTreeMap::new())
}

pub fn build_module_lowering_semantics_with_runtime_types(
    module: &ModuleId,
    snapshot: &SemanticSnapshot,
    projects: &telos_modules::ProjectUniverse,
    runtime_type_roots: &BTreeMap<SourceRange, RuntimeTypeRef>,
) -> Result<ModuleLoweringSemantics, ProjectionError> {
    build_module_lowering_semantics_with_runtime_types_and_calls(module, snapshot, projects, runtime_type_roots, &BTreeMap::new())
}

pub fn build_module_lowering_semantics_with_runtime_types_and_calls(
    module: &ModuleId,
    snapshot: &SemanticSnapshot,
    projects: &telos_modules::ProjectUniverse,
    runtime_type_roots: &BTreeMap<SourceRange, RuntimeTypeRef>,
    runtime_call_environment_recipes: &BTreeMap<SourceRange, Arc<RuntimeCallEnvironmentRecipe>>,
) -> Result<ModuleLoweringSemantics, ProjectionError> {
    build_module_lowering_semantics_with_runtime_types_calls_and_conditional_calls(
        module,
        snapshot,
        projects,
        runtime_type_roots,
        &BTreeMap::new(),
        runtime_call_environment_recipes,
        &BTreeMap::new(),
    )
}

pub fn build_module_lowering_semantics_with_runtime_types_calls_and_conditional_calls(
    module: &ModuleId,
    snapshot: &SemanticSnapshot,
    projects: &telos_modules::ProjectUniverse,
    runtime_type_roots: &BTreeMap<SourceRange, RuntimeTypeRef>,
    runtime_data_type_roots: &BTreeMap<TypeId, RuntimeTypeRef>,
    runtime_call_environment_recipes: &BTreeMap<SourceRange, Arc<RuntimeCallEnvironmentRecipe>>,
    conditional_call_environment_recipes: &BTreeMap<(SourceRange, telos_semantic::identity::CallableId), Arc<RuntimeCallEnvironmentRecipe>>,
) -> Result<ModuleLoweringSemantics, ProjectionError> {
    let runtime_call_environment_recipes = runtime_call_environment_recipes
        .iter()
        .map(|(range, recipe)| (CallEnvironmentSite::source_range(*range), recipe.clone()))
        .collect::<BTreeMap<_, _>>();
    let conditional_call_environment_recipes = conditional_call_environment_recipes
        .iter()
        .map(|((range, callable), recipe)| ((CallEnvironmentSite::source_range(*range), callable.clone()), recipe.clone()))
        .collect::<BTreeMap<_, _>>();
    project_module_lowering_with_source(
        module,
        snapshot,
        projects,
        runtime_type_roots,
        runtime_data_type_roots,
        &runtime_call_environment_recipes,
        &conditional_call_environment_recipes,
        snapshot.sources.get(module).map(|source| source.program.as_ref()),
    )
}

/// Projects formal products using the compilation's current syntax input.
/// Artifact snapshots deliberately do not retain source ASTs.
#[allow(
    clippy::too_many_arguments,
    reason = "Lowering receives canonical products and the current source AST as separate inputs"
)]
pub(crate) fn project_case_trait_invocations(
    module: &ModuleId,
    snapshot: &SemanticSnapshot,
) -> Result<BTreeMap<SourceRange, CaseTraitInvocationSpec>, ProjectionError> {
    let source_id = snapshot
        .sources
        .get(module)
        .and_then(|parsed_unit| parsed_unit.source.as_ref())
        .map(|source| source.source_id.clone())
        .unwrap_or_else(|| SourceId(module.to_string().into_boxed_str()));
    let mut projected = BTreeMap::new();
    for (caller, analysis) in snapshot.executable_analyses() {
        if caller.owner.module() != module {
            continue;
        }
        if caller != &analysis.callable {
            return Err(ProjectionError::InvalidCaseTraitInvocation(format!(
                "executable analysis owner {:?} disagrees with its index owner {:?}",
                analysis.callable, caller
            )));
        }
        for (operation, expression) in analysis.expressions.iter() {
            let Some(selection) = &expression.case_trait_dispatch else {
                continue;
            };
            if expression.id != *operation {
                return Err(ProjectionError::InvalidCaseTraitInvocation(format!(
                    "case operation index {operation:?} disagrees with expression identity {:?}",
                    expression.id
                )));
            }
            let match_analysis = analysis
                .expressions
                .get(&selection.match_expression)
                .ok_or(ProjectionError::MissingSourceRange(selection.match_expression))?;
            let left_analysis = analysis
                .expressions
                .get(&selection.left_expression)
                .ok_or(ProjectionError::MissingSourceRange(selection.left_expression))?;
            let right_analysis = analysis
                .expressions
                .get(&selection.right_expression)
                .ok_or(ProjectionError::MissingSourceRange(selection.right_expression))?;
            if [selection.match_expression, selection.left_expression, selection.right_expression]
                .iter()
                .any(|id| id.owner != operation.owner)
            {
                return Err(ProjectionError::InvalidCaseTraitInvocation(format!(
                    "operation {operation:?} and its match/operand references have different body owners"
                )));
            }
            let project_operand = |expression_id: ExpressionId,
                                   operand: &telos_semantic::checker::analysis::ExpressionAnalysis|
             -> Result<CaseTraitOperandSpec, ProjectionError> {
                if operand.id != expression_id {
                    return Err(ProjectionError::InvalidCaseTraitInvocation(format!(
                        "case operand index {expression_id:?} disagrees with expression identity {:?}",
                        operand.id
                    )));
                }
                let producer = if let Some(transfer) = &operand.checked_case_call_transfer {
                    if !operand.status.is_ready() || operand.causal_invalidity != telos_semantic::checker::causal::CausalInvalidity::Clean {
                        return Err(ProjectionError::InvalidCaseTraitInvocation(format!(
                            "checked case-call operand {expression_id:?} is not ready and causally clean"
                        )));
                    }
                    let specialization = operand.call_specialization.as_ref();
                    let target_matches = operand.callable.as_ref() == Some(&transfer.target)
                        && specialization.is_some_and(|specialization| {
                            specialization.callable == transfer.target
                                && specialization.bindings.iter().filter(|(parameter, _)| *parameter == transfer.binder).count() == 1
                        });
                    let case_subject_matches = transfer.match_expression == selection.match_expression
                        && transfer.arm_index == selection.arm_index
                        && transfer.variant == selection.variant
                        && transfer.constructor_parameter == selection.constructor_parameter;
                    let carrier_is_exact_argument = transfer.argument_bindings.iter().filter(|binding| **binding == transfer.carrier).count() == 1;
                    if !target_matches || !case_subject_matches || !carrier_is_exact_argument {
                        return Err(ProjectionError::InvalidCaseTraitInvocation(format!(
                            "checked case-call transfer for operand {expression_id:?} disagrees with its exact call or active case subject"
                        )));
                    }
                    CaseTraitOperandProducer::CheckedCall { producer: expression_id }
                } else if let Some(binding) = operand.binding_read {
                    CaseTraitOperandProducer::BindingRead { binding }
                } else {
                    CaseTraitOperandProducer::Unsupported
                };
                Ok(CaseTraitOperandSpec {
                    expression: expression_id,
                    range: operand.range,
                    producer,
                })
            };
            let spec = CaseTraitInvocationSpec {
                callable: caller.clone(),
                operation: *operation,
                operator: selection.operator,
                match_expression: selection.match_expression,
                match_range: match_analysis.range,
                arm_index: selection.arm_index,
                variant: selection.variant.clone(),
                constructor_parameter: selection.constructor_parameter,
                trait_declaration: selection.trait_declaration.clone(),
                left: project_operand(selection.left_expression, left_analysis)?,
                right: project_operand(selection.right_expression, right_analysis)?,
                invocation: TraitRequirementInvocationSpec {
                    requirement: selection.requirement.clone(),
                    requirement_slot: selection.slot,
                    call_environment_recipe: None,
                    call_selector: None,
                },
            };
            if projected.insert(expression.range, spec).is_some() {
                return Err(ProjectionError::AmbiguousLoweringSiteAttachment(LoweringSite::for_expression(
                    source_id.clone(),
                    expression,
                    LoweringSiteKind::TraitRequirementInvoke,
                )));
            }
        }
    }
    Ok(projected)
}

/// Projects only the checked-call producers and immutable result bindings that
/// are reachable from certified case-trait operands. Consumer operands retain
/// their own identities; these indices locate the original producer and its
/// exact initialization independently.
fn project_case_provenance_sites(
    module: &ModuleId,
    snapshot: &SemanticSnapshot,
    case_trait_invocations: &BTreeMap<SourceRange, CaseTraitInvocationSpec>,
) -> Result<
    (
        BTreeMap<(CallableId, ExpressionId), CheckedCaseCallSiteSpec>,
        BTreeMap<SourceRange, (CallableId, ExpressionId)>,
        BTreeMap<(CallableId, BindingId), CheckedCaseResultInitializationSpec>,
        BTreeMap<SourceRange, (CallableId, BindingId)>,
    ),
    ProjectionError,
> {
    use crate::modules::semantic_lowering::CaseTraitOperandProducer;
    use telos_semantic::checker::analysis::AnalysisStatus;
    use telos_semantic::checker::causal::CausalInvalidity;
    use telos_semantic::checker::flow::InitializationState;

    let mut call_sites = BTreeMap::new();
    let mut call_site_ranges = BTreeMap::new();
    let mut result_initializations = BTreeMap::new();
    let mut initialization_ranges = BTreeMap::new();

    for (caller, analysis) in snapshot.executable_analyses() {
        if caller.owner.module() != module {
            continue;
        }
        if caller != &analysis.callable {
            return Err(ProjectionError::InvalidCaseTraitInvocation(format!(
                "executable analysis owner {:?} disagrees with its index owner {:?}",
                analysis.callable, caller
            )));
        }

        for case_site in case_trait_invocations.values().filter(|site| &site.callable == caller) {
            let mut producer_ids = BTreeSet::new();
            for operand in [&case_site.left, &case_site.right] {
                match &operand.producer {
                    CaseTraitOperandProducer::CheckedCall { producer } => {
                        if *producer != operand.expression {
                            return Err(ProjectionError::InvalidCaseTraitInvocation(format!(
                                "checked case-call operand {:?} names a different producer {:?}",
                                operand.expression, producer
                            )));
                        }
                        producer_ids.insert(*producer);
                    }
                    CaseTraitOperandProducer::BindingRead { binding } => {
                        let Some(relation) = analysis.checked_case_result_bindings.get(binding) else {
                            continue;
                        };
                        if relation.binding != *binding
                            || relation.match_expression != case_site.match_expression
                            || relation.arm_index != case_site.arm_index
                            || relation.variant != case_site.variant
                            || relation.constructor_parameter != case_site.constructor_parameter
                            || relation.producer.owner != case_site.match_expression.owner
                        {
                            return Err(ProjectionError::InvalidCaseTraitInvocation(format!(
                                "case-result binding {binding:?} disagrees with its consuming case operation"
                            )));
                        }
                        let Some(binding_state) = analysis.bindings.get(binding) else {
                            return Err(ProjectionError::InvalidCaseTraitInvocation(format!(
                                "case-result binding {binding:?} has no callable binding state"
                            )));
                        };
                        if binding_state.binding != *binding
                            || binding_state.mutable
                            || binding_state.initialization != InitializationState::DefinitelyInitialized
                            || binding_state.causal_invalidity != CausalInvalidity::Clean
                        {
                            return Err(ProjectionError::InvalidCaseTraitInvocation(format!(
                                "case-result binding {binding:?} is not a clean, immutable, initialized local"
                            )));
                        }
                        let initialization = CheckedCaseResultInitializationSpec {
                            callable: caller.clone(),
                            binding: *binding,
                            producer: relation.producer,
                            declaration_range: binding_state.range,
                            match_expression: relation.match_expression,
                            match_range: case_site.match_range,
                            arm_index: relation.arm_index,
                            variant: relation.variant.clone(),
                            constructor_parameter: relation.constructor_parameter,
                        };
                        let init_key = (caller.clone(), *binding);
                        if let Some(previous) = result_initializations.insert(init_key.clone(), initialization.clone())
                            && previous != initialization
                        {
                            return Err(ProjectionError::InvalidCaseTraitInvocation(format!(
                                "case-result binding {binding:?} has conflicting initialization authority"
                            )));
                        }
                        if let Some(previous) = initialization_ranges.insert(binding_state.range, init_key.clone())
                            && previous != init_key
                        {
                            return Err(ProjectionError::InvalidCaseTraitInvocation(format!(
                                "case-result declaration range {:?} identifies both {previous:?} and {init_key:?}",
                                binding_state.range
                            )));
                        }
                        producer_ids.insert(relation.producer);
                    }
                    CaseTraitOperandProducer::Unsupported => {}
                }
            }

            for producer_id in producer_ids {
                let Some(producer) = analysis.expressions.get(&producer_id) else {
                    return Err(ProjectionError::MissingSourceRange(producer_id));
                };
                if producer.id != producer_id || !matches!(&producer.status, AnalysisStatus::Ready) || producer.causal_invalidity != CausalInvalidity::Clean {
                    return Err(ProjectionError::InvalidCaseTraitInvocation(format!(
                        "checked case-call producer {producer_id:?} is not a clean ready expression"
                    )));
                }
                let Some(transfer) = producer.checked_case_call_transfer.as_ref() else {
                    return Err(ProjectionError::InvalidCaseTraitInvocation(format!(
                        "case-result producer {producer_id:?} has no checked call transfer"
                    )));
                };
                let specialization = producer.call_specialization.as_ref();
                let target_matches = producer.callable.as_ref() == Some(&transfer.target)
                    && specialization.is_some_and(|specialization| {
                        specialization.callable == transfer.target
                            && specialization.bindings.iter().filter(|(parameter, _)| *parameter == transfer.binder).count() == 1
                    });
                if !target_matches
                    || transfer.match_expression != case_site.match_expression
                    || transfer.arm_index != case_site.arm_index
                    || transfer.variant != case_site.variant
                    || transfer.constructor_parameter != case_site.constructor_parameter
                    || transfer.argument_bindings.iter().filter(|argument| **argument == transfer.carrier).count() != 1
                {
                    return Err(ProjectionError::InvalidCaseTraitInvocation(format!(
                        "checked case-call producer {producer_id:?} disagrees with its exact target or active case subject"
                    )));
                }
                let match_analysis = analysis
                    .expressions
                    .get(&transfer.match_expression)
                    .ok_or(ProjectionError::MissingSourceRange(transfer.match_expression))?;
                if match_analysis.range != case_site.match_range {
                    return Err(ProjectionError::InvalidCaseTraitInvocation(format!(
                        "checked case-call producer {producer_id:?} has a stale match source range"
                    )));
                }

                let mut argument_reads = Vec::new();
                for argument in transfer.argument_bindings.iter() {
                    let actual = analysis
                        .expressions
                        .get(&argument.argument_expression)
                        .ok_or(ProjectionError::MissingSourceRange(argument.argument_expression))?;
                    if actual.id != argument.argument_expression
                        || !matches!(&actual.status, AnalysisStatus::Ready)
                        || actual.causal_invalidity != CausalInvalidity::Clean
                    {
                        return Err(ProjectionError::InvalidCaseTraitInvocation(format!(
                            "checked case-call argument {:?} is not a clean ready expression",
                            argument.argument_expression
                        )));
                    }
                    if let Some(binding) = actual.binding_read {
                        argument_reads.push(CaseCallArgumentReadSpec {
                            expression: actual.id,
                            range: actual.range,
                            binding,
                        });
                    }
                }
                if !argument_reads.iter().any(|read| read.expression == transfer.carrier.argument_expression) {
                    return Err(ProjectionError::InvalidCaseTraitInvocation(format!(
                        "checked case-call carrier {:?} has no exact binding read",
                        transfer.carrier.argument_expression
                    )));
                }

                let call_site = CheckedCaseCallSiteSpec {
                    callable: caller.clone(),
                    expression: producer_id,
                    range: producer.range,
                    match_expression: case_site.match_expression,
                    match_range: case_site.match_range,
                    arm_index: case_site.arm_index,
                    variant: case_site.variant.clone(),
                    constructor_parameter: case_site.constructor_parameter,
                    transfer: transfer.clone(),
                    argument_reads: argument_reads.into_boxed_slice(),
                };
                let call_key = (caller.clone(), producer_id);
                if let Some(previous) = call_sites.insert(call_key.clone(), call_site.clone())
                    && previous != call_site
                {
                    return Err(ProjectionError::InvalidCaseTraitInvocation(format!(
                        "checked case-call producer {producer_id:?} has conflicting case-site authority"
                    )));
                }
                if let Some(previous) = call_site_ranges.insert(producer.range, call_key.clone())
                    && previous != call_key
                {
                    return Err(ProjectionError::InvalidCaseTraitInvocation(format!(
                        "checked case-call source range {:?} identifies both {previous:?} and {call_key:?}",
                        producer.range
                    )));
                }
            }
        }
    }

    Ok((call_sites, call_site_ranges, result_initializations, initialization_ranges))
}

pub(crate) fn project_module_lowering_with_source(
    module: &ModuleId,
    snapshot: &SemanticSnapshot,
    projects: &telos_modules::ProjectUniverse,
    runtime_type_roots: &BTreeMap<SourceRange, RuntimeTypeRef>,
    runtime_data_type_roots: &BTreeMap<TypeId, RuntimeTypeRef>,
    runtime_call_environment_recipes: &BTreeMap<CallEnvironmentSite, Arc<RuntimeCallEnvironmentRecipe>>,
    conditional_call_environment_recipes: &BTreeMap<(CallEnvironmentSite, telos_semantic::identity::CallableId), Arc<RuntimeCallEnvironmentRecipe>>,
    source_program: Option<&telos_ast::ast::Program>,
) -> Result<ModuleLoweringSemantics, ProjectionError> {
    let module_analyses: Vec<_> = snapshot
        .executable_analyses()
        .filter(|(callable, _)| *callable.owner.module() == *module)
        .collect();
    project_module_lowering_with_source_and_analyses(
        module,
        snapshot,
        projects,
        runtime_type_roots,
        runtime_data_type_roots,
        runtime_call_environment_recipes,
        conditional_call_environment_recipes,
        source_program,
        &module_analyses,
    )
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn project_module_lowering_with_source_and_analyses(
    module: &ModuleId,
    snapshot: &SemanticSnapshot,
    projects: &telos_modules::ProjectUniverse,
    runtime_type_roots: &BTreeMap<SourceRange, RuntimeTypeRef>,
    runtime_data_type_roots: &BTreeMap<TypeId, RuntimeTypeRef>,
    runtime_call_environment_recipes: &BTreeMap<CallEnvironmentSite, Arc<RuntimeCallEnvironmentRecipe>>,
    conditional_call_environment_recipes: &BTreeMap<(CallEnvironmentSite, telos_semantic::identity::CallableId), Arc<RuntimeCallEnvironmentRecipe>>,
    source_program: Option<&telos_ast::ast::Program>,
    module_analyses: &[(&telos_semantic::identity::CallableId, &Arc<telos_semantic::checker::CallableAnalysis>)],
) -> Result<ModuleLoweringSemantics, ProjectionError> {
    project_module_lowering_with_source_analyses_and_wrappers(
        module,
        snapshot,
        projects,
        runtime_type_roots,
        runtime_data_type_roots,
        runtime_call_environment_recipes,
        conditional_call_environment_recipes,
        source_program,
        module_analyses,
        &BTreeMap::new(),
    )
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn project_module_lowering_with_source_analyses_and_wrappers(
    module: &ModuleId,
    snapshot: &SemanticSnapshot,
    projects: &telos_modules::ProjectUniverse,
    runtime_type_roots: &BTreeMap<SourceRange, RuntimeTypeRef>,
    runtime_data_type_roots: &BTreeMap<TypeId, RuntimeTypeRef>,
    runtime_call_environment_recipes: &BTreeMap<CallEnvironmentSite, Arc<RuntimeCallEnvironmentRecipe>>,
    conditional_call_environment_recipes: &BTreeMap<(CallEnvironmentSite, telos_semantic::identity::CallableId), Arc<RuntimeCallEnvironmentRecipe>>,
    source_program: Option<&telos_ast::ast::Program>,
    module_analyses: &[(&telos_semantic::identity::CallableId, &Arc<telos_semantic::checker::CallableAnalysis>)],
    certified_wrappers: &BTreeMap<CallableId, CertifiedWrapperLoweringEntry>,
) -> Result<ModuleLoweringSemantics, ProjectionError> {
    #[cfg(feature = "perf-observability")]
    telos_observability::PerfContext::current_thread().record_counter(telos_observability::PerfCounter::CompilerModulesLowered, 1);
    // Canonical relowering consumes a relocated formal image, not the
    // source-only call-boundary products. Replay the current semantic
    // authority once before reconstructing any mandatory Tuple sites.
    let replayed_tuple_rows = module_analyses.iter().any(|(_, analysis)| {
        analysis.expressions.values().any(|expr| {
            expr.tuple_at_source_observation.as_ref().is_some_and(|row| {
                row.requires_executable_result()
                    && row.evidence_origin() == telos_semantic::core_surface::tuple_calls::TupleAtEvidenceOrigin::RelocatedCandidate
            })
        })
    });
    if replayed_tuple_rows {
        if module == &telos_semantic::core_surface::universe_declaration(telos_native_meta::UniverseKey::Tuple).module {
            telos_semantic::core_surface::tuple_calls::validate_canonical_tuple_endpoint_obligations(snapshot).map_err(ProjectionError::DataTypeMetadata)?;
        }
        let mut budget = telos_semantic::types::outcome::QueryBudget::artifact_validation_default();
        let cancel = telos_semantic::types::outcome::CancellationToken::new();
        telos_semantic::core_surface::tuple_calls::validate_tuple_at_observation_prefix(snapshot, snapshot, &mut budget, &cancel)
            .map_err(ProjectionError::DataTypeMetadata)?;
    }

    let source_id = if let Some(parsed_unit) = snapshot.sources.get(module) {
        parsed_unit
            .source
            .as_ref()
            .map(|s| s.source_id.clone())
            .unwrap_or_else(|| SourceId(module.to_string().into_boxed_str()))
    } else {
        SourceId(module.to_string().into_boxed_str())
    };

    let mut constructor_super_initializers = BTreeMap::new();
    let mut primary_header_calls = BTreeMap::new();
    let mut call_environment_rest_domains = BTreeMap::new();
    for (_, analysis) in module_analyses {
        if let Some(resolution) = analysis.constructor_super_initializer.as_ref() {
            if constructor_super_initializers
                .insert(resolution.call_range, resolution.initializer.clone())
                .is_some()
            {
                return Err(ProjectionError::AmbiguousConstructorSuperInitializerAttachment(resolution.call_range));
            }
        }
        for expression in analysis.expressions.values() {
            if let Some(domain) = expression
                .call_specialization
                .as_ref()
                .and_then(|specialization| snapshot.callable_signatures.get(&specialization.callable))
                .map(telos_semantic::signature::CallableSemanticSignature::selector_domain)
                .filter(|domain| domain.positional_rest() || domain.labeled_rest())
            {
                call_environment_rest_domains.insert(CallEnvironmentSite::for_expression(expression), domain);
            }
            if let Some(callable) = &expression.callable
                && snapshot
                    .constructor_initializations
                    .get(callable)
                    .is_some_and(|product| product.origin == telos_semantic::signature::ConstructorOrigin::PrimaryHeader)
            {
                primary_header_calls.insert(expression.range, callable.clone());
            }
        }
    }
    let class_superclasses: BTreeMap<DeclarationId, DeclarationId> = snapshot
        .hierarchy
        .superclasses
        .iter()
        .filter(|(child, _)| child.module == *module)
        .map(|(child, parent)| (child.clone(), parent.clone()))
        .collect();

    // Project canonical binding identity once at the semantic/codegen
    // boundary. Declaration sites come from the formal callable attachment;
    // variable occurrences come from the source-index target attachments.
    // Both paths are keyed by source-site identity, so this projection does
    // not recreate lexical name resolution in the optimizer.
    let mut bindings = BTreeMap::new();
    let mut bottom_intrinsics = BTreeMap::new();
    let mut bilateral_plans = BTreeMap::new();
    if let Some(module_index) = snapshot.source_index().module(module) {
        #[cfg(feature = "perf-observability")]
        let scan_control = std::env::var_os("TELOS_PERF_SCAN_BINDING_OCCURRENCES").as_deref() == Some(std::ffi::OsStr::new("1"));
        #[cfg(not(feature = "perf-observability"))]
        let scan_control = false;
        let mut occurrences_by_binding = None;
        // Filter the attachment stream before peeking, preserving the original callable order.
        // A module with only one nonempty attachment does not amortize index construction.
        let mut attachments = snapshot
            .callable_analyses
            .keys()
            .filter(|callable| callable.owner.module() == module)
            .filter_map(|callable| snapshot.source_index().formal_attachment(callable))
            .filter(|attachment| scan_control || !attachment.formal_bindings.is_empty())
            .peekable();
        let mut first = true;
        let mut indexed = false;
        while let Some(attachment) = attachments.next() {
            if first {
                indexed = !scan_control && attachments.peek().is_some();
                first = false;
            }
            let binding_by_site = attachment
                .formal_bindings
                .iter()
                .map(|(binding, site)| (site, *binding))
                .collect::<BTreeMap<_, _>>();

            for (binding, site) in &attachment.formal_bindings {
                if let Some(source_site) = snapshot.source_index().source_site(site) {
                    bindings.insert(source_site.range, *binding);
                }
            }

            if indexed {
                let occurrences = occurrences_by_binding.get_or_insert_with(|| {
                    crate::perf_counter!(telos_observability::PerfCounter::LoweringBindingTargetLookups, module_index.occurrences.len());
                    index_binding_occurrences(&module_index.occurrences)
                });
                let rows = ordered_binding_occurrences(occurrences, &binding_by_site);
                crate::perf_counter!(telos_observability::PerfCounter::LoweringBindingOccurrenceWrites, rows.len());
                for (_, range, binding) in rows {
                    bindings.insert(range, binding);
                }
            } else {
                crate::perf_counter!(telos_observability::PerfCounter::LoweringBindingTargetLookups, module_index.occurrences.len());
                #[cfg(feature = "perf-observability")]
                let mut writes = 0;
                for occurrence in module_index.occurrences.all() {
                    let Some(SemanticTargetId::Binding(site)) = module_index.occurrences.target_for(&occurrence.site) else {
                        continue;
                    };
                    if let Some(binding) = binding_by_site.get(site) {
                        bindings.insert(occurrence.range, *binding);
                        #[cfg(feature = "perf-observability")]
                        {
                            writes += 1;
                        }
                    }
                }
                crate::perf_counter!(telos_observability::PerfCounter::LoweringBindingOccurrenceWrites, writes);
            }
        }
    }

    let mut binding_read_safeties = BTreeMap::new();
    let mut tuple_key_producers = BTreeMap::new();
    for (_, analysis) in module_analyses {
        for expr in analysis.expressions.values() {
            if let Some(safety) = expr.binding_read_safety {
                binding_read_safeties.insert(expr.range, safety);
            }
        }
    }

    // 1. Project Enums in this module
    let core_ids = telos_semantic::core_surface::CoreDeclarationIds::default();
    let mut enums = Vec::new();
    for (owner, enum_info) in snapshot.enum_semantics.enums.iter() {
        if owner.module != *module {
            continue;
        }
        let mut variants = Vec::new();
        for variant_id in enum_info.variants.iter() {
            let vinfo = snapshot
                .enum_semantics
                .variant_info(variant_id)
                .ok_or_else(|| ProjectionError::MissingVariantMetadata(variant_id.clone()))?;
            let shape = vinfo.shape;
            let mut payload_fields = Vec::new();
            for (idx, field) in vinfo.fields.iter().enumerate() {
                let slot = u16::try_from(idx).map_err(|_| ProjectionError::SlotOverflow(idx))?;
                payload_fields.push(VariantFieldLoweringSpec {
                    id: field.id.clone(),
                    local_name: field.local_name.clone(),
                    slot,
                });
            }
            variants.push(VariantLoweringSpec {
                id: variant_id.clone(),
                shape,
                layout: (!core_ids.is_option(owner)).then(|| {
                    crate::product::ProductLayoutSpec::new(
                        vinfo
                            .fields
                            .iter()
                            .enumerate()
                            .map(|(index, field)| crate::product::ProductComponentSpec {
                                logical_index: index as u32,
                                repr: project_slot_repr(&field.declared_type, snapshot),
                            })
                            .collect(),
                    )
                }),
                payload_fields: payload_fields.into_boxed_slice(),
            });
        }
        let representation = if core_ids.is_option(owner) {
            crate::adt::RuntimeAdtRepresentation::NativeOption
        } else if core_ids.is_bool(owner) {
            crate::adt::RuntimeAdtRepresentation::NativeBool
        } else {
            crate::adt::RuntimeAdtRepresentation::General
        };
        enums.push(EnumLoweringSpec {
            owner: owner.clone(),
            representation,
            variants: variants.into_boxed_slice(),
        });
    }
    enums.sort_by(|a, b| a.owner.cmp(&b.owner));

    // 2. Project Data Declarations in this module
    let mut data_decls = Vec::new();
    for (owner, data_info) in snapshot.data_semantics.data_decls.iter() {
        if owner.module != *module {
            continue;
        }
        let mut components = Vec::new();
        let mut component_specs = Vec::new();
        for (idx, comp) in data_info.components.iter().enumerate() {
            let logical_index = comp.id.index;
            components.push(DataComponentLoweringSpec {
                id: comp.id.clone(),
                local_name: comp.local_name.clone(),
                logical_index,
            });
            let repr = project_slot_repr(&comp.declared_type, snapshot);
            component_specs.push(crate::product::ProductComponentSpec { logical_index, repr });
        }
        let layout = (!data_info.shape_template.has_expansions() && data_info.generic_signature.is_none())
            .then(|| crate::product::ProductLayoutSpec::new(component_specs));
        data_decls.push(DataDeclarationLoweringSpec {
            owner: owner.clone(),
            layout,
            components: components.into_boxed_slice(),
        });
    }
    data_decls.sort_by(|a, b| a.owner.cmp(&b.owner));

    let mut intrinsic_runtime_facades = snapshot
        .declarations
        .intrinsic_runtime_declarations()
        .filter(|(declaration, _)| &declaration.module == module)
        .map(|(declaration, owner)| IntrinsicRuntimeFacadeLoweringSpec {
            declaration: declaration.clone(),
            owner,
        })
        .collect::<Vec<_>>();
    intrinsic_runtime_facades.sort_by(|a, b| a.declaration.cmp(&b.declaration));

    // 2b. Project the semantic owner's exact accepted inherent definitions.
    // Source locations locate bodies; they never establish authorization.
    let mut inherent_impls_by_id = BTreeMap::<ImplId, (InherentImplLoweringTarget, Vec<InherentImplMemberLowering>)>::new();
    for definition in snapshot.callable_definitions.values() {
        let telos_semantic::impls::CallableDefinitionOrigin::InherentImpl(impl_id) = &definition.origin else {
            continue;
        };
        if impl_id.module != *module {
            continue;
        }
        let is_generated_delegation = source_program
            .and_then(|program| program.statements.get(impl_id.local.0 as usize))
            .and_then(|statement| match statement {
                telos_ast::ast::Statement::Impl(impl_def) => impl_def.members.get(definition.source_member_index),
                _ => None,
            })
            .is_some_and(|member| matches!(member, telos_ast::ast::ImplMember::Delegation(_)));
        if !snapshot.callable_analyses.contains_key(&definition.callable) && !is_generated_delegation {
            continue;
        }
        let target = match &definition.callable.owner {
            telos_semantic::identity::CallableOwnerId::Declaration(decl) => InherentImplLoweringTarget::Declaration(decl.clone()),
            telos_semantic::identity::CallableOwnerId::Variant(var) => InherentImplLoweringTarget::ExactEnumCase(var.clone()),
            // Conformance-local witnesses are detached semantic behavior. They
            // are projected by the trait-dispatch lane, never installed as
            // target-owned inherent members.
            telos_semantic::identity::CallableOwnerId::Conformance(_) => continue,
        };
        let entry = inherent_impls_by_id.entry(impl_id.clone()).or_insert_with(|| (target.clone(), Vec::new()));
        debug_assert_eq!(entry.0, target, "one inherent impl cannot contribute to multiple targets");
        entry.1.push(InherentImplMemberLowering {
            callable: definition.callable.clone(),
            source_member_index: definition.source_member_index,
            delegation_target_field: source_program
                .and_then(|program| program.statements.get(impl_id.local.0 as usize))
                .and_then(|statement| match statement {
                    telos_ast::ast::Statement::Impl(impl_def) => impl_def.members.get(definition.source_member_index),
                    _ => None,
                })
                .and_then(|member| match member {
                    telos_ast::ast::ImplMember::Delegation(delegation) => Some(delegation.target_field.clone().into_boxed_str()),
                    _ => None,
                }),
        });
    }
    let mut inherent_impls = inherent_impls_by_id
        .into_iter()
        .map(|(id, (target, mut members))| {
            members.sort_by_key(|member| member.source_member_index);
            let is_conditional = match &target {
                InherentImplLoweringTarget::Declaration(decl) => snapshot
                    .dispatch
                    .get_conditional_members(&telos_semantic::impls::InherentImplTarget::Declaration(decl.clone()))
                    .is_some_and(|set| set.members.iter().any(|m| m.impl_id == id && m.is_conditionally_applicable)),
                InherentImplLoweringTarget::ExactEnumCase(var) => snapshot
                    .dispatch
                    .get_conditional_members(&telos_semantic::impls::InherentImplTarget::ExactEnumCase(var.clone()))
                    .is_some_and(|set| set.members.iter().any(|m| m.impl_id == id && m.is_conditionally_applicable)),
            };
            InherentImplLoweringSpec {
                id,
                target,
                members: members.into_boxed_slice(),
                is_conditional,
            }
        })
        .collect::<Vec<_>>();
    inherent_impls.sort_by(|a, b| a.id.cmp(&b.id));

    // 3. Project Associated Expressions & Family Applications
    let mut associated = BTreeMap::new();
    let mut pack_constructions = BTreeSet::new();
    let mut callable_references = BTreeMap::new();
    let mut family_values = BTreeSet::new();
    let mut family_application_sites = BTreeSet::new();
    let mut family_applications = BTreeMap::new();
    let mut matches = BTreeMap::new();
    let mut pattern_sites = BTreeMap::new();
    let mut match_tests = BTreeMap::new();
    let mut conditional_invocations = BTreeMap::new();
    let mut trait_invocations = BTreeMap::new();
    let mut trait_requirement_invocations = BTreeMap::new();
    let case_trait_invocations = project_case_trait_invocations(module, snapshot)?;
    let (checked_case_call_sites, checked_case_call_site_ranges, checked_case_result_initializations, checked_case_result_initialization_ranges) =
        project_case_provenance_sites(module, snapshot, &case_trait_invocations)?;
    let mut existential_requirement_invocations = BTreeMap::new();
    let mut existential_packs = BTreeMap::new();
    let mut checked_existential_packs = BTreeMap::new();
    let mut contextual_realizations = BTreeMap::new();
    let mut for_iteration_lanes = BTreeMap::new();
    let mut positional_expansions = BTreeMap::new();
    let mut known_invalid_positional_expansions = BTreeMap::new();
    let mut sequence_literals = BTreeMap::new();
    let mut block_types = BTreeMap::new();
    let mut type_tests = BTreeMap::new();
    let mut send_sites = BTreeMap::new();
    let mut actual_scalar_arguments = BTreeMap::new();
    let mut bilateral_send_sites = BTreeMap::new();
    let mut proxy_creation_sites = BTreeMap::<CallEnvironmentSite, Option<Arc<ProxyCreationSpec>>>::new();
    let mut family_restriction_sites = BTreeMap::<CallEnvironmentSite, Option<Arc<FamilyRestrictionSpec>>>::new();
    let mut runtime_test_carrier_ops = BTreeMap::<CallEnvironmentSite, Option<RuntimeTestCarrierLoweringSpec>>::new();
    // First checked message type seen per send site, used to fail closed if
    // repeated analysis of the same site produces conflicting contracts.
    let mut checked_send_site_types = BTreeMap::new();
    let mut unreachable_statements = BTreeSet::new();
    let mut detached_methods = BTreeMap::new();
    let mut resolved_invocations = BTreeMap::new();

    for definition in snapshot
        .callable_definitions
        .values()
        .filter(|definition| definition.callable.module() == module)
    {
        if let telos_semantic::impls::CallableDefinitionOrigin::ConformanceWitness(impl_id) = &definition.origin {
            detached_methods.insert(
                definition.callable.clone(),
                DetachedMethodSpec {
                    callable: definition.callable.clone(),
                    source: DetachedMethodSource::ConformanceWitness {
                        impl_id: impl_id.clone(),
                        source_member_index: definition.source_member_index,
                    },
                },
            );
        }
    }
    if let Some(program) = source_program {
        for statement in &program.statements {
            if let telos_ast::ast::Statement::Function(function) = statement
                && let Some(callable) = telos_semantic::module_functions::callable_id_for_function_in(module.clone(), &program.statements, function)
            {
                let is_bodyless_universe_intrinsic = !function.behavior.body().is_executable()
                    && function.behavior.implementation() == telos_common::modifier::ImplementationKind::Intrinsic
                    && module.project.is_universe();
                if is_bodyless_universe_intrinsic {
                    continue;
                }
                let authorized = if let Some(table) = snapshot.module_function_tables.get(module) {
                    table
                        .by_selector(&callable.selector)
                        .is_some_and(|decl| decl.callable().is_some_and(|entry| entry.same_entry(&callable)))
                } else if snapshot.sources.is_empty() && snapshot.is_source_free_artifact_complete() && snapshot.callable_signatures.get(&callable).is_some() {
                    // Source-free worlds don't transport the source-only
                    // function table. During relowering require either an
                    // analyzed executable body or an exact canonical native
                    // module-function registration.
                    if function.behavior.body().is_executable() {
                        snapshot.callable_analyses.get(&callable).is_some_and(|analysis| analysis.callable == callable)
                    } else {
                        function.behavior.implementation() == telos_common::modifier::ImplementationKind::Native
                            && crate::native::module_function_primitive_for_callable(&callable).is_some()
                    }
                } else {
                    false
                };
                if authorized {
                    detached_methods.insert(
                        callable.clone(),
                        DetachedMethodSpec {
                            callable: callable.clone(),
                            source: DetachedMethodSource::ModuleFunction {
                                module: module.clone(),
                                selector: callable.selector.clone(),
                            },
                        },
                    );
                }
            }
            let telos_ast::ast::Statement::Trait(trait_def) = statement else { continue };
            let trait_declaration = DeclarationId::new(module.clone(), trait_def.name.clone().into());
            let Some(surface) = snapshot.trait_surfaces.get(&trait_declaration) else {
                continue;
            };
            for (source_member_index, trait_member) in trait_def.members.iter().enumerate() {
                let Some(member) = trait_member.behavior() else {
                    continue;
                };
                let member_range = match member {
                    telos_ast::ast::BehaviorMember::Method(member) => member.range,
                    telos_ast::ast::BehaviorMember::Getter(member) => member.range,
                    telos_ast::ast::BehaviorMember::Setter(member) => member.range,
                    telos_ast::ast::BehaviorMember::Index(member) => member.range,
                };
                let Some((_, surface_member)) = surface.iter().find(|(_, member)| member.source.range == member_range) else {
                    continue;
                };
                if surface_member.default_present {
                    detached_methods.insert(
                        surface_member.callable.clone(),
                        DetachedMethodSpec {
                            callable: surface_member.callable.clone(),
                            source: DetachedMethodSource::TraitDefault {
                                trait_declaration: trait_declaration.clone(),
                                source_member_index,
                            },
                        },
                    );
                }
            }
        }
    }

    let requirement_slots = trait_default_requirement_slots(snapshot)?;

    for &(callable_id, analysis) in module_analyses {
        // Associated resolutions
        for (expr_id, resolution) in analysis.associated_resolutions.iter() {
            let expr_analysis = analysis.expressions.get(expr_id);
            let range = match expr_analysis {
                Some(ea) => ea.range,
                None => return Err(ProjectionError::MissingSourceRange(*expr_id)),
            };

            if let AssociatedResolutionKind::StaticInvoke {
                target: InvocationTargetId::DataConstructor(constructor),
                ..
            } = &resolution.kind
                && snapshot.declarations.intrinsic_runtime_owner(&constructor.owner) == Some(telos_semantic::declarations::IntrinsicRuntimeOwner::Pack)
            {
                pack_constructions.insert(range);
                continue;
            }
            if let AssociatedResolutionKind::VariantSlotRead { field, .. } = &resolution.kind
                && (callable_id.side != telos_semantic::identity::DispatchSide::Instance
                    || callable_id.owner != telos_semantic::identity::CallableOwnerId::Variant(field.variant.clone()))
            {
                return Err(ProjectionError::MissingFieldLayout(Box::new(field.clone()), Box::new(field.variant.clone())));
            }
            let (kind, spec) = project_associated_resolution(resolution, snapshot, projects, runtime_data_type_roots, Some(&analysis.callable))?;
            let site = LoweringSite::new(source_id.clone(), range, kind);

            if let Some(previous) = associated.get(&site) {
                if previous != &spec {
                    return Err(ProjectionError::AmbiguousLoweringSiteAttachment(site));
                }
                // Multiple semantic expression ids can refer to the same
                // source span after contextual analysis. Coalesce only when
                // projection produces exactly the same executable meaning.
                continue;
            }
            associated.insert(site, spec);
        }

        let generic_evidence =
            super::compile::callable_generic_evidence(snapshot, callable_id).map_err(|error| ProjectionError::GenericEvidenceLayout(error.to_string()))?;

        // Prefix-`&` callable references have a separate semantic product and
        // lowering lane. Their receiver expression is compiled by the
        // expression visitor at the attached source range.
        for (expr_id, resolution) in analysis.callable_reference_resolutions.iter() {
            let Some(expr_analysis) = analysis.expressions.get(expr_id) else {
                return Err(ProjectionError::MissingSourceRange(*expr_id));
            };
            let range = expr_analysis.range;
            let spec = project_callable_reference_resolution(
                resolution,
                snapshot,
                projects,
                expr_analysis,
                &requirement_slots,
                &generic_evidence,
                callable_id,
                runtime_data_type_roots,
                runtime_call_environment_recipes,
                conditional_call_environment_recipes,
            )?;
            let site = LoweringSite::for_expression(source_id.clone(), expr_analysis, LoweringSiteKind::CallableReference);
            if callable_references.contains_key(&site) {
                return Err(ProjectionError::AmbiguousLoweringSiteAttachment(site));
            }
            callable_references.insert(site, spec);
        }

        for lane in analysis.for_iteration_lanes.values() {
            let iterator = project_for_iteration_requirement(&lane.iterator, &generic_evidence, &requirement_slots, snapshot)?;
            let next = project_for_iteration_requirement(&lane.next, &generic_evidence, &requirement_slots, snapshot)?;
            if for_iteration_lanes
                .insert(
                    lane.source_range,
                    ForIterationLoweringSpec {
                        source: lane.source_range,
                        item_type: lane.item_type,
                        iterator_type: lane.iterator_type,
                        iterator,
                        next,
                    },
                )
                .is_some()
            {
                return Err(ProjectionError::AmbiguousLoweringSiteAttachment(LoweringSite::new(
                    source_id.clone(),
                    lane.source_range,
                    LoweringSiteKind::TraitInvoke,
                )));
            }
        }
        for expansion in analysis.positional_expansions.values() {
            let iterator = project_for_iteration_requirement(&expansion.iterator, &generic_evidence, &requirement_slots, snapshot)?;
            let next = project_for_iteration_requirement(&expansion.next, &generic_evidence, &requirement_slots, snapshot)?;
            if positional_expansions
                .insert(
                    expansion.source_range,
                    PositionalExpansionLoweringSpec {
                        source: expansion.source_range,
                        item_type: expansion.item_type,
                        iterator_type: expansion.iterator_type,
                        iterator,
                        next,
                    },
                )
                .is_some()
            {
                return Err(ProjectionError::AmbiguousLoweringSiteAttachment(LoweringSite::new(
                    source_id.clone(),
                    expansion.source_range,
                    LoweringSiteKind::TraitInvoke,
                )));
            }
        }
        for expansion in analysis.known_invalid_positional_expansions.values() {
            known_invalid_positional_expansions.insert(expansion.source_range, expansion.source_type);
        }
        unreachable_statements.extend(analysis.unreachable_statements.iter().copied());
        for test in analysis.type_tests.values() {
            let spec = project_type_test(test, &snapshot.store, runtime_data_type_roots)?;
            if type_tests.insert(test.source_range, spec.clone()).is_some_and(|previous| previous != spec) {
                return Err(ProjectionError::AmbiguousTypeTest(test.source_range));
            }
        }
        for literal in analysis.sequence_literals.values() {
            let exact_type = telos_semantic::metadata::export::MetadataExporter::is_type_form_exportable(&snapshot.store, literal.result_type)
                .then(|| runtime_data_type_roots.get(&literal.result_type).copied())
                .flatten()
                .map(|runtime_type| runtime_type_recipe_for(&snapshot.store, literal.result_type, runtime_type));
            sequence_literals.insert(
                literal.source_range,
                SequenceLiteralLoweringSpec {
                    family: literal.family,
                    construction: literal.construction,
                    extent: literal.extent,
                    exact_expansions: literal.exact_expansions.iter().map(|(range, expansion)| (*range, *expansion)).collect(),
                    expected_extent: literal
                        .extent
                        .and_then(|extent| snapshot.store.exact_int_value(extent).and_then(|value| u32::try_from(value.to_bigint()).ok())),
                    exact_expansion_counts: literal
                        .exact_expansions
                        .iter()
                        .filter_map(|(range, expansion)| {
                            let extent = match expansion {
                                telos_semantic::checker::SequenceExpansionResolution::TuplePositionals { extent }
                                | telos_semantic::checker::SequenceExpansionResolution::VectorStorage { extent } => *extent,
                            };
                            snapshot
                                .store
                                .exact_int_value(extent)
                                .and_then(|value| u32::try_from(value.to_bigint()).ok())
                                .map(|count| (*range, count))
                        })
                        .collect(),
                    exact_type,
                },
            );
        }
        let tuple_ordinals = std::cell::OnceCell::new();
        // Family-valued expressions
        for expression in analysis.expressions.values() {
            if let Some(spec) = project_actual_scalar_arguments(&tuple_ordinals, snapshot, analysis, expression, runtime_data_type_roots) {
                let site = CallEnvironmentSite::for_expression(expression);
                if actual_scalar_arguments.insert(site, spec.clone()).is_some_and(|prior| prior != spec) {
                    return Err(ProjectionError::AmbiguousSendSite(site));
                }
            }
            if let Some(intrinsic) = expression.bottom_intrinsic {
                bottom_intrinsics.insert(expression.range, intrinsic);
            }
            if let Some(boundary) = expression.call_boundary.as_ref() {
                project_send_site(
                    &tuple_ordinals,
                    expression,
                    analysis,
                    boundary,
                    snapshot,
                    projects,
                    runtime_data_type_roots,
                    &mut send_sites,
                    &mut checked_send_site_types,
                )?;
            } else if replayed_tuple_rows
                && expression.tuple_at_source_observation.as_ref().is_some_and(|row| {
                    row.requires_executable_result()
                        && row.evidence_origin() == telos_semantic::core_surface::tuple_calls::TupleAtEvidenceOrigin::RelocatedCandidate
                })
            {
                let row = expression.tuple_at_source_observation.as_ref().unwrap();
                let fail = || ProjectionError::MissingMandatoryTupleAtSite(expression.id);
                let at =
                    project_tuple_at_literal_site(&tuple_ordinals, expression, analysis, snapshot, projects, runtime_data_type_roots, true).ok_or_else(fail)?;
                let arguments = analysis
                    .expressions
                    .get(&row.key_expression())
                    .and_then(|key| key.knowledge.ty())
                    .and_then(|ty| telos_semantic::core_surface::tuple_calls::tuple_at_argument_pack(&snapshot.store, ty))
                    .ok_or_else(fail)?;
                let arguments = runtime_data_type_roots.get(&arguments).copied().ok_or_else(fail)?;
                let site = CallEnvironmentSite::for_expression(expression);
                let projected = crate::chunk::ExecutableSendSite::Proven {
                    actual_scalar_candidate: None,
                    caller_surface: Some(at.recipes.receiver),
                    caller_contract: Some(crate::chunk::ProvenCallSiteSpec {
                        arguments: RuntimeTypeRecipe::Closed(arguments),
                        result: at.recipes.result,
                        tuple_at: Some(at),
                    }),
                };
                if checked_send_site_types.contains_key(&site) || send_sites.get(&site).is_some_and(|previous| previous != &projected) {
                    return Err(ProjectionError::AmbiguousSendSite(site));
                }
                send_sites.insert(site, projected);
            }
            if expression
                .tuple_at_source_observation
                .as_ref()
                .is_some_and(|row| row.requires_executable_result())
                && !send_sites
                    .get(&CallEnvironmentSite::for_expression(expression))
                    .and_then(|site| site.tuple_at())
                    .is_some_and(|at| {
                        at.mandatory
                            && at.owner.as_ref()
                                == &telos_semantic::metadata::stable_identity::to_stable_callable_with_context(
                                    &analysis.callable,
                                    &telos_semantic::metadata::stable_identity::StableIdentityContext::new(projects),
                                )
                    })
            {
                return Err(ProjectionError::MissingMandatoryTupleAtSite(expression.id));
            }
            if expression
                .tuple_at_source_observation
                .as_ref()
                .is_some_and(|row| row.requires_executable_result())
            {
                let producer = expression
                    .tuple_at_source_observation
                    .as_deref()
                    .and_then(|row| crate::chunk::tuple_key::KeyProducer::checked(&snapshot.store, row))
                    .ok_or(ProjectionError::MissingMandatoryTupleAtSite(expression.id))?;
                let magnitude = match expression.tuple_at_source_observation.as_ref().unwrap().key() {
                    telos_semantic::core_surface::tuple_calls::TupleAtSourceKey::Exact { value, .. } => producer.magnitude(Some(&value.to_bigint())),
                    _ => None,
                };
                tuple_key_producers.insert(CallEnvironmentSite::for_expression(expression), (producer, magnitude));
            }
            if let Some(specialization) = expression.call_specialization.as_ref()
                && proxy_creation_evidence_parameter(&specialization.callable).is_some()
            {
                // A site analyzed twice with disagreeing evidence keeps none,
                // so the creation fails closed.
                let spec = project_proxy_creation(specialization, snapshot, projects, runtime_data_type_roots)?;
                proxy_creation_sites
                    .entry(CallEnvironmentSite::for_expression(expression))
                    .and_modify(|previous: &mut Option<Arc<ProxyCreationSpec>>| {
                        if *previous != spec {
                            *previous = None;
                        }
                    })
                    .or_insert(spec);
            }
            if let Some(specialization) = expression.call_specialization.as_ref()
                && telos_semantic::core_surface::family_restriction_protocol_parameter(&specialization.callable).is_some()
            {
                let spec = expression
                    .knowledge
                    .ty()
                    .and_then(|ty| {
                        runtime_type_roots
                            .get(&expression.range)
                            .copied()
                            .map(|root| runtime_type_recipe_for(&snapshot.store, ty, root))
                    })
                    .and_then(|result_type| project_family_restriction(specialization, &snapshot.store, runtime_data_type_roots, result_type));
                family_restriction_sites
                    .entry(CallEnvironmentSite::for_expression(expression))
                    .and_modify(|previous: &mut Option<Arc<FamilyRestrictionSpec>>| {
                        if *previous != spec {
                            *previous = None;
                        }
                    })
                    .or_insert(spec);
            }
            if let Some((operation, bound, result_carrier)) = runtime_test_carrier_types(expression, &snapshot.store) {
                let spec = runtime_data_type_roots.get(&bound).copied().and_then(|bound_root| {
                    let bound_recipe = runtime_type_recipe_for(&snapshot.store, bound, bound_root);
                    let result_recipe = match result_carrier {
                        Some(carrier_ty) => {
                            let root = runtime_data_type_roots.get(&carrier_ty).copied()?;
                            Some(runtime_type_recipe_for(&snapshot.store, carrier_ty, root))
                        }
                        None => None,
                    };
                    Some(RuntimeTestCarrierLoweringSpec {
                        operation,
                        spec: Arc::new(crate::typing::membership::RuntimeTestCarrierSpec {
                            bound: bound_recipe,
                            result_carrier: result_recipe,
                            viewer: module.clone(),
                        }),
                    })
                });
                runtime_test_carrier_ops
                    .entry(CallEnvironmentSite::for_expression(expression))
                    .and_modify(|previous| {
                        if *previous != spec {
                            *previous = None;
                        }
                    })
                    .or_insert(spec);
            }
            if let Some(plan) = expression.bilateral_dispatch.as_deref() {
                bilateral_plans.insert(expression.range, Arc::new(plan.clone()));
                project_bilateral_send_sites(expression, plan, snapshot, projects, runtime_data_type_roots, &mut bilateral_send_sites)?;
            }
            let is_associated_family = matches!(
                expression.denotation.as_ref(),
                Some(SemanticDenotation::AssociatedValue(assoc))
                    if matches!(&**assoc, AssociatedValueDenotation::Family { .. })
            );
            if is_associated_family
                && let Some(ty) = expression.knowledge.ty()
                && matches!(snapshot.store.get(ty), TypeData::Family(_))
            {
                family_values.insert(LoweringSite::new(source_id.clone(), expression.range, LoweringSiteKind::FamilyApplication));
            }

            if let Some(realization) = expression.contextual_realization.as_ref() {
                let spec = project_contextual_realization(realization, &generic_evidence, snapshot, projects, runtime_data_type_roots)?;
                if contextual_realizations.insert(realization.source_range, Arc::new(spec)).is_some() {
                    return Err(ProjectionError::AmbiguousContextualRealization(realization.source_range));
                }
            }

            match expression.trait_dispatch.as_ref() {
                Some(telos_semantic::trait_dispatch::TraitDispatchSite::Evidenced(selection)) => {
                    let call_site = CallEnvironmentSite::for_expression(expression);
                    let spec = project_evidenced_trait_invocation_spec(
                        selection,
                        call_site,
                        &requirement_slots,
                        runtime_call_environment_recipes,
                        &generic_evidence,
                        callable_id,
                        snapshot,
                        projects,
                    )?;
                    let site = LoweringSite::for_expression(source_id.clone(), expression, LoweringSiteKind::TraitInvoke);
                    trait_invocations.insert(site, spec);
                }
                Some(telos_semantic::trait_dispatch::TraitDispatchSite::AbstractRequirement { requirement }) => {
                    let Some(raw_slot) = trait_default_surface_slot(callable_id, requirement, &requirement_slots, snapshot) else {
                        return Err(ProjectionError::MissingTraitRequirementSlot(requirement.clone()));
                    };
                    let prefix = evidence_prefix_with_header_suffix(&generic_evidence, snapshot)?;
                    let requirement_slot = u16::try_from(prefix)
                        .ok()
                        .and_then(|prefix| prefix.checked_add(raw_slot))
                        .ok_or(ProjectionError::SlotOverflow(prefix + usize::from(raw_slot)))?;
                    let call_site = CallEnvironmentSite::for_expression(expression);
                    let req_selector = requirement.selector.to_string();
                    let call_environment_recipe = runtime_call_environment_recipes
                        .get(&call_site)
                        .filter(|recipe| recipe.callable.selector.as_ref() == req_selector)
                        .cloned();
                    let site = LoweringSite::for_expression(source_id.clone(), expression, LoweringSiteKind::TraitRequirementInvoke);
                    trait_requirement_invocations.insert(
                        site,
                        TraitRequirementInvocationSpec {
                            requirement: requirement.clone(),
                            requirement_slot,
                            call_environment_recipe,
                            call_selector: None,
                        },
                    );
                }
                Some(telos_semantic::trait_dispatch::TraitDispatchSite::Assumed(selection)) => {
                    let slot_key = telos_semantic::generic_evidence::GenericEvidenceSlotKey::new(selection.conformance.clone(), selection.requirement.clone());
                    let requirement_slot = caller_evidence_slot_for(&generic_evidence, callable_id, &slot_key, snapshot)
                        .ok_or_else(|| ProjectionError::MissingTraitRequirementSlot(selection.requirement.clone()))?;
                    let call_site = CallEnvironmentSite::for_expression(expression);
                    let req_selector = selection.requirement.selector.to_string();
                    let call_environment_recipe = runtime_call_environment_recipes
                        .get(&call_site)
                        .filter(|recipe| recipe.callable.selector.as_ref() == req_selector)
                        .cloned();
                    let site = LoweringSite::new(source_id.clone(), expression.range, LoweringSiteKind::TraitRequirementInvoke);
                    trait_requirement_invocations.insert(
                        site,
                        TraitRequirementInvocationSpec {
                            requirement: selection.requirement.clone(),
                            requirement_slot,
                            call_environment_recipe,
                            call_selector: None,
                        },
                    );
                }
                Some(site @ telos_semantic::trait_dispatch::TraitDispatchSite::HeaderAssumed { .. }) => {
                    let mut spec = project_trait_requirement_invocation_for_site(site, &requirement_slots, &generic_evidence, callable_id, snapshot)?.ok_or(
                        ProjectionError::UnsupportedContextualRealizationEvidence("header witness dispatch did not project an executable requirement slot"),
                    )?;
                    let call_site = CallEnvironmentSite::for_expression(expression);
                    let req_selector = spec.requirement.selector.to_string();
                    spec.call_environment_recipe = runtime_call_environment_recipes
                        .get(&call_site)
                        .filter(|recipe| recipe.callable.selector.as_ref() == req_selector)
                        .cloned();
                    let lowering_site = LoweringSite::new(source_id.clone(), expression.range, LoweringSiteKind::TraitRequirementInvoke);
                    trait_requirement_invocations.insert(lowering_site, spec);
                }
                Some(telos_semantic::trait_dispatch::TraitDispatchSite::Existential(selection)) => {
                    let spec = project_existential_requirement_invocation_spec(selection, &requirement_slots, snapshot)?;
                    let site = LoweringSite::for_expression(source_id.clone(), expression, LoweringSiteKind::ExistentialRequirementInvoke);
                    existential_requirement_invocations.insert(site, spec);
                }
                None => {}
            }
        }

        // Family applications
        for (expr_id, fam_app) in analysis.family_applications.iter() {
            let expr_analysis = analysis.expressions.get(expr_id);
            let range = match expr_analysis {
                Some(ea) => ea.range,
                None => return Err(ProjectionError::MissingSourceRange(*expr_id)),
            };

            let spec = project_family_application(snapshot, projects, fam_app, runtime_data_type_roots)?;
            let site = LoweringSite::new(source_id.clone(), range, LoweringSiteKind::FamilyApplication);
            family_application_sites.insert(site.clone());

            if let Some(previous) = family_applications.get(&site) {
                if previous != &spec {
                    return Err(ProjectionError::AmbiguousLoweringSiteAttachment(site));
                }
                // Distinct semantic expression ids can share one source range
                // when the same family call is observed through more than one
                // analysis path. Identical projections have one unambiguous
                // lowering meaning, so coalesce them at the source site.
                continue;
            }
            family_applications.insert(site, spec);
        }

        // 3. Project Match expressions
        for (expr_id, match_resolution) in analysis.match_resolutions.iter() {
            let expr_analysis = analysis.expressions.get(expr_id);
            let range = match expr_analysis {
                Some(ea) => ea.range,
                None => return Err(ProjectionError::MissingSourceRange(*expr_id)),
            };

            let (scrutinee_expression, scrutinee_range, scrutinee_binding_read) = if let Some(scrutinee_expression) = match_resolution.scrutinee_expression {
                let scrutinee = analysis
                    .expressions
                    .get(&scrutinee_expression)
                    .ok_or(ProjectionError::MissingSourceRange(scrutinee_expression))?;
                if scrutinee_expression.owner != expr_id.owner {
                    return Err(ProjectionError::InvalidCaseTraitInvocation(format!(
                        "match {expr_id:?} and its scrutinee {scrutinee_expression:?} have different body owners"
                    )));
                }
                (
                    Some(scrutinee_expression),
                    Some(scrutinee.range),
                    scrutinee.call.is_none().then_some(scrutinee.binding_read).flatten(),
                )
            } else {
                (None, None, None)
            };

            let spec = project_match_resolution(
                callable_id.clone(),
                *expr_id,
                scrutinee_expression,
                scrutinee_range,
                scrutinee_binding_read,
                match_resolution,
                &analysis.bindings,
                snapshot,
                module,
                runtime_data_type_roots,
            )?;
            let site = LoweringSite::new(source_id.clone(), range, LoweringSiteKind::Match);

            if matches.contains_key(&site) {
                return Err(ProjectionError::AmbiguousLoweringSiteAttachment(site));
            }
            matches.insert(site, spec);
        }

        // 3b. Project standalone executable pattern sites (if let, while let, for lane)
        for (site_key, site_res) in analysis.pattern_site_resolutions.iter() {
            let kind = match site_key.kind {
                telos_semantic::match_semantics::PatternSiteKind::IfLet => LoweringSiteKind::IfLetPattern,
                telos_semantic::match_semantics::PatternSiteKind::WhileLet => LoweringSiteKind::WhileLetPattern,
                telos_semantic::match_semantics::PatternSiteKind::ForLane => LoweringSiteKind::ForLanePattern,
                telos_semantic::match_semantics::PatternSiteKind::Declaration => LoweringSiteKind::DeclarationPattern,
            };
            let site = LoweringSite::new(source_id.clone(), site_key.range, kind);
            let spec = project_pattern_site_resolution(site_res, &analysis.bindings, snapshot, module, runtime_data_type_roots)?;
            if pattern_sites.contains_key(&site) {
                return Err(ProjectionError::AmbiguousLoweringSiteAttachment(site));
            }
            pattern_sites.insert(site, spec);
        }

        // 3c. Project compiler-owned `matches` / `not matches` predicates (`MATCH-I19`)
        for match_test in analysis.match_test_resolutions.values() {
            let site = LoweringSite::new(source_id.clone(), match_test.source_range, LoweringSiteKind::MatchTest);
            let constant_result = match_test.observed_constant_bool();
            let pattern = project_pattern_resolution(&match_test.pattern, &[], &analysis.bindings, snapshot, module, runtime_data_type_roots)?;
            let spec = MatchTestLoweringSpec {
                negated: match_test.negated,
                constant_result,
                pattern,
            };
            if match_tests.contains_key(&site) {
                return Err(ProjectionError::AmbiguousLoweringSiteAttachment(site));
            }
            match_tests.insert(site, spec);
        }

        // 4. Project Conditional Inherent Invocations & Resolved Module Function Invocations
        for expression in analysis.expressions.values() {
            if let Some(selection) = &expression.conditional_dispatch {
                let site = LoweringSite::for_expression(source_id.clone(), expression, LoweringSiteKind::ConditionalInvoke);
                conditional_invocations.insert(
                    site,
                    ConditionalInvocationSpec {
                        callable: selection.callable.clone(),
                        declaring_owner: selection.declaring_owner.clone(),
                        side: selection.side,
                        call_environment_recipe: conditional_call_environment_recipes
                            .get(&(CallEnvironmentSite::for_expression(expression), selection.callable.clone()))
                            .cloned()
                            .or_else(|| runtime_call_environment_recipes.get(&CallEnvironmentSite::for_expression(expression)).cloned()),
                    },
                );
            }
            if let Some(capability) = &expression.alternate_conditional_capability {
                let selection = &capability.selection;
                let site = LoweringSite::for_expression(source_id.clone(), expression, LoweringSiteKind::AlternateConditionalInvoke);
                conditional_invocations.insert(
                    site,
                    ConditionalInvocationSpec {
                        callable: selection.callable.clone(),
                        declaring_owner: selection.declaring_owner.clone(),
                        side: selection.side,
                        call_environment_recipe: conditional_call_environment_recipes
                            .get(&(CallEnvironmentSite::for_expression(expression), selection.callable.clone()))
                            .cloned(),
                    },
                );
            }
            if let Some(callable) = expression.callable.as_ref()
                && telos_semantic::artifact::projection::is_module_behavior_callable(callable)
                && module_function_call_is_statically_bound(&expression.status)
            {
                let arity = u8::try_from(callable.selector.slots.len()).map_err(|_| ProjectionError::ArityOverflow(callable.selector.slots.len()))?;
                let spec = ResolvedInvocationSpec {
                    target: ExecutableInvocationTarget::Behavioral {
                        lookup_owner: callable.declaration_owner().clone(),
                        callable: callable.clone(),
                        operation: behavioral_operation(callable),
                        rest_mode: executable_rest_mode(snapshot, callable),
                    },
                    arity,
                    call_environment_recipe: runtime_call_environment_recipes.get(&CallEnvironmentSite::for_expression(expression)).cloned(),
                };
                let site = LoweringSite::for_expression(source_id.clone(), expression, LoweringSiteKind::ResolvedInvoke);
                if let Some(previous) = resolved_invocations.get(&site) {
                    if previous != &spec {
                        return Err(ProjectionError::AmbiguousLoweringSiteAttachment(site));
                    }
                    continue;
                }
                resolved_invocations.insert(site, spec);
            }
        }

        for (range, coercion) in analysis.existential_coercions.iter() {
            use telos_semantic::checker::existential_coercion::ExistentialCoercionKind;
            match coercion.kind {
                ExistentialCoercionKind::Pack => {
                    let spec = project_existential_pack(coercion, callable_id, &generic_evidence, snapshot, projects, runtime_data_type_roots)?;
                    existential_packs.insert(*range, spec);
                }
                ExistentialCoercionKind::Checked => {
                    let spec = project_checked_existential_pack(coercion, runtime_data_type_roots, snapshot)?;
                    checked_existential_packs.insert(*range, spec);
                }
                // An upcast value already carries evidence for every supertrait.
                ExistentialCoercionKind::Upcast => {}
            }
        }
    }

    let tuple_constructions = project_tuple_constructions(module_analyses)?;
    let anonymous_products = source_program
        .map(|program| project_anonymous_products(module, snapshot, program, runtime_type_roots, module_analyses, &tuple_constructions))
        .unwrap_or_default();
    let type_form_values = project_type_form_values(module, snapshot, projects, runtime_data_type_roots, module_analyses);
    let runtime_type_form_operations = project_runtime_type_form_operations(module_analyses);
    let class_side_type_form_calls = module_analyses
        .iter()
        .flat_map(|(_, analysis)| analysis.expressions.values())
        .filter(|expression| {
            expression
                .call_specialization
                .as_ref()
                .map(|specialization| &specialization.callable)
                .or(expression.callable.as_ref())
                .is_some_and(|callable| callable.side == telos_semantic::identity::DispatchSide::Class)
        })
        .map(CallEnvironmentSite::for_expression)
        .collect();

    let static_constants = project_static_constants(
        module,
        snapshot,
        projects,
        runtime_data_type_roots,
        &telos_semantic::static_value::EmptyStaticValueContractLookup,
        None,
    )?;
    let attribute_values = privileged_attribute_static_values(module, snapshot)
        .into_iter()
        .map(|value| {
            project_static_constant_runtime_descriptor(
                module,
                snapshot,
                projects,
                runtime_data_type_roots,
                &telos_semantic::static_value::EmptyStaticValueContractLookup,
                StaticProjection::Source,
                value,
            )
            .map(|descriptor| (value, Arc::new(descriptor)))
        })
        .collect::<Result<BTreeMap<_, _>, _>>()?;
    let attribute_configurations = attached_static_attribute_configurations(module, snapshot)
        .map(|(range, value)| {
            let descriptor = attribute_values.get(&value).cloned().ok_or_else(|| {
                ProjectionError::StaticDataProjection(format!("accepted attribute configuration {:?} has no projected runtime descriptor", value))
            })?;
            Ok((range, descriptor))
        })
        .collect::<Result<BTreeMap<_, _>, ProjectionError>>()?;
    let stored_properties = snapshot
        .surfaces
        .values()
        .filter_map(|surface| {
            let owner = surface.id.as_ref()?;
            (owner.module == *module).then_some((owner.clone(), surface))
        })
        .flat_map(|(owner, surface)| {
            let owner = owner.clone();
            [telos_semantic::identity::DispatchSide::Instance, telos_semantic::identity::DispatchSide::Class]
                .into_iter()
                .flat_map(move |side| {
                    let owner = owner.clone();
                    surface
                        .surface(side)
                        .stored_properties
                        .values()
                        .cloned()
                        .map(move |product| (owner.clone(), product))
                })
        })
        .fold(
            BTreeMap::<DeclarationId, Vec<telos_semantic::signature::StoredPropertyProduct>>::new(),
            |mut by_owner, (owner, product)| {
                by_owner.entry(owner).or_default().push(product);
                by_owner
            },
        );

    let attribute_plans = Arc::new(crate::compiler::attribute_elaboration::elaborate_module(snapshot, module));
    let mut attribute_representations = BTreeMap::new();
    let mut attribute_chains = BTreeMap::new();
    let mut attribute_publication_chains = BTreeMap::new();
    let mut inherited_direct_aliases = BTreeMap::<DeclarationId, Vec<InheritedDirectAliasLoweringSpec>>::new();
    let mut attribute_registrations = Vec::new();
    for plan in attribute_plans.plans.values() {
        for (storage, application, representation, evidence) in plan.representations() {
            let physical_type = attribute_storage_physical_type(evidence, snapshot)?;
            let physical_root = runtime_data_type_roots.get(&physical_type).copied().ok_or_else(|| {
                ProjectionError::GenericEvidenceLayout(format!(
                    "storage representation Physical type {} has no runtime metadata root",
                    snapshot.store.format_type(physical_type)
                ))
            })?;
            let storage_owner = match storage {
                telos_semantic::attribute_analysis::AttributeStorageId::Field(field) => &field.owner,
                telos_semantic::attribute_analysis::AttributeStorageId::DataComponent(component) => &component.owner,
            };
            let storage_witness = |selector| {
                project_attribute_protocol_witness(
                    evidence,
                    "StorageRepresentation",
                    selector,
                    AttributeWitnessAmbientScope::Storage(storage_owner),
                    snapshot,
                    projects,
                    runtime_data_type_roots,
                )
            };
            let projected_evidence = project_attribute_call_evidence(
                evidence,
                AttributeWitnessAmbientScope::Storage(storage_owner),
                snapshot,
                projects,
                runtime_data_type_roots,
            )?;
            let spec = AttributeRepresentationLoweringSpec {
                application: application.id.clone(),
                range: application.range,
                storage: storage.clone(),
                representation: attribute_runtime_value(&attribute_values, representation, "attribute storage representation")?,
                evidence: projected_evidence,
                physical_type: runtime_type_recipe_for(&snapshot.store, physical_type, physical_root),
                initialize_witness: storage_witness("initialize(_)")?,
                read_witness: storage_witness("read(_)")?,
                write_witness: storage_witness("write(_,_)")?,
            };
            if attribute_representations.insert(storage.clone(), spec).is_some() {
                return Err(ProjectionError::StaticDataProjection(format!(
                    "duplicate committed attribute representation for storage {storage}"
                )));
            }
        }
        for (target, chain) in plan.chains() {
            let spec = project_attribute_chain(target, chain, &attribute_values, snapshot, projects, runtime_data_type_roots)?;
            if attribute_chains.insert(target.clone(), spec).is_some() {
                return Err(ProjectionError::StaticDataProjection(format!(
                    "duplicate committed attribute chain for callable {}",
                    target.selector.encode()
                )));
            }
        }
        if !plan.class_wide_mediators().is_empty() {
            let publication_chain = crate::compiler::attribute_plan::ExecutableChain {
                mediators: plan.class_wide_mediators().to_vec().into_boxed_slice(),
                body: crate::compiler::attribute_plan::ChainBody::Declared,
            };
            let receiver = plan.owner();
            let class_wide_targets = snapshot
                .class_wide_attribute_targets
                .get(receiver)
                .ok_or_else(|| ProjectionError::StaticDataProjection(format!("missing class-wide publication closure for {receiver:?}")))?;

            for target in class_wide_targets {
                if target.try_declaration_owner() == Some(receiver) {
                    continue;
                }
                let spec = project_attribute_chain(target, &publication_chain, &attribute_values, snapshot, projects, runtime_data_type_roots)?;
                attribute_publication_chains.insert((receiver.clone(), target.clone()), spec);

                if snapshot.dispatch.effective_route(receiver, target.side, &target.selector).is_none() {
                    inherited_direct_aliases
                        .entry(receiver.clone())
                        .or_default()
                        .push(InheritedDirectAliasLoweringSpec {
                            receiver: receiver.clone(),
                            side: target.side,
                            selector: target.selector.clone(),
                            source_callable: target.clone(),
                        });
                }
            }
        }

        for registration in plan.registrations() {
            let projected_evidence = project_attribute_call_evidence(
                &registration.evidence,
                AttributeWitnessAmbientScope::Callable(&registration.target),
                snapshot,
                projects,
                runtime_data_type_roots,
            )?;
            attribute_registrations.push(AttributeRegistrationLoweringSpec {
                application: registration.application.id.clone(),
                target: registration.target.clone(),
                key: attribute_runtime_value(&attribute_values, registration.key, "registration key")?,
                metadata: attribute_runtime_value(&attribute_values, registration.metadata, "registration metadata")?,
                evidence: projected_evidence,
            });
        }
    }

    let inherited_direct_aliases = inherited_direct_aliases
        .into_iter()
        .map(|(receiver, mut aliases)| {
            aliases.sort_by(|left, right| (left.side, &left.selector, &left.source_callable).cmp(&(right.side, &right.selector, &right.source_callable)));
            (receiver, aliases.into_boxed_slice())
        })
        .collect();

    let route_arms = project_route_arms(snapshot, module, runtime_data_type_roots)?;
    let (effective_route_arms, inherited_route_aliases) =
        project_effective_route_arms(snapshot, module, runtime_data_type_roots, &route_arms, &attribute_publication_chains)?;

    if let Some(program) = source_program {
        for (range, ty) in block_literal_type_roots(module, snapshot, program) {
            if let Some(&runtime_type) = runtime_data_type_roots.get(&ty) {
                block_types.insert(range, runtime_type_recipe_for(&snapshot.store, ty, runtime_type));
            }
        }
    }

    let higher_order_block_specializations = source_program.map(higher_order_block_specializations).unwrap_or_default();
    let higher_order_call_candidates = project_higher_order_call_candidates(module, snapshot, &higher_order_block_specializations);

    let runtime_intrinsics = project_runtime_intrinsics(
        module.project.is_universe(),
        &source_id,
        module_analyses,
        snapshot,
        runtime_call_environment_recipes,
        conditional_call_environment_recipes,
        &attribute_chains,
        &attribute_publication_chains,
        &proxy_creation_sites,
        &family_restriction_sites,
        certified_wrappers,
    );

    let declaration_reflections = build_declaration_reflections(module, snapshot, runtime_data_type_roots);

    Ok(ModuleLoweringSemantics {
        module: module.clone(),
        static_constants,
        attribute_configurations,
        callable_signatures: snapshot.callable_signatures.clone(),
        trait_surfaces: snapshot.trait_surfaces.clone(),
        constructor_initializations: snapshot.constructor_initializations.clone(),
        stored_properties,
        attribute_plans,
        attribute_representations,
        attribute_chains,
        attribute_publication_chains,
        inherited_direct_aliases,
        attribute_registrations: attribute_registrations.into_boxed_slice(),
        declaration_reflections,
        constructor_super_initializers,
        primary_header_calls,
        class_superclasses,
        bindings,
        bottom_intrinsics,
        bilateral_plans,
        runtime_intrinsics,
        binding_read_safeties,
        tuple_key_producers,
        type_form_values,
        class_side_type_form_calls,
        anonymous_products,
        tuple_constructions,
        contextual_realizations,
        pack_constructions,
        call_environment_recipes: runtime_call_environment_recipes.clone(),
        call_environment_rest_domains,
        conditional_call_environment_recipes: conditional_call_environment_recipes.clone(),
        enums: enums.into_boxed_slice(),
        data_decls: data_decls.into_boxed_slice(),
        intrinsic_runtime_facades: intrinsic_runtime_facades.into_boxed_slice(),
        inherent_impls: inherent_impls.into_boxed_slice(),
        associated,
        callable_references,
        family_values,
        family_application_sites,
        family_applications,
        matches,
        pattern_sites,
        match_tests,
        conditional_invocations,
        trait_invocations,
        trait_requirement_invocations,
        checked_case_call_sites,
        checked_case_call_site_ranges,
        checked_case_result_initializations,
        checked_case_result_initialization_ranges,
        case_trait_invocations,
        existential_requirement_invocations,
        existential_packs,
        checked_existential_packs,
        for_iteration_lanes,
        positional_expansions,
        known_invalid_positional_expansions,
        sequence_literals,
        block_types,
        higher_order_call_candidates,
        type_tests,
        unreachable_statements,
        detached_methods,
        resolved_invocations,
        route_arms,
        effective_route_arms,
        inherited_route_aliases,
        runtime_attributes: snapshot
            .attribute_analyses
            .values()
            .filter(|product| product.id.module() == module && product.id.is_construction())
            .filter(|product| {
                !product
                    .analysis
                    .diagnostics
                    .iter()
                    .any(|diagnostic| diagnostic.severity == telos_semantic::diagnostic::DiagnosticSeverity::Error)
            })
            .map(|product| product.analysis.body_range)
            .collect(),
        attribute_classes: snapshot
            .declarations
            .iter()
            .filter(|(declaration, _)| &declaration.module == module)
            .filter(|(_, info)| {
                snapshot
                    .conformance_evidence_for(
                        info.form,
                        &telos_semantic::traits::TraitRef::new(telos_semantic::attribute_analysis::attribute_trait_declaration(), Vec::new()),
                    )
                    .is_some()
            })
            .map(|(declaration, _)| declaration.clone())
            .collect(),
        abstract_classes: snapshot
            .class_instantiation
            .iter()
            .filter(|(declaration, _)| &declaration.module == module)
            .map(|(declaration, product)| (declaration.clone(), product.is_effectively_abstract()))
            .collect(),
        send_sites,
        actual_scalar_arguments,
        bilateral_send_sites,
        proxy_creation_sites: proxy_creation_sites
            .into_iter()
            .filter_map(|(site, spec)| spec.map(|spec| (site, spec)))
            .collect(),
        family_restriction_sites: family_restriction_sites
            .into_iter()
            .filter_map(|(site, spec)| spec.map(|spec| (site, spec)))
            .collect(),
        runtime_type_form_operations,
        runtime_test_carrier_ops: runtime_test_carrier_ops
            .into_iter()
            .filter_map(|(site, spec)| spec.map(|spec| (site, spec)))
            .collect(),
    })
}

fn project_call_boundary_send_site(
    caller_surface: Option<RuntimeTypeRecipe>,
    boundary: &telos_semantic::caller_contract::CallBoundaryAnalysis,
    snapshot: &SemanticSnapshot,
    projects: &telos_modules::ProjectUniverse,
    runtime_data_type_roots: &BTreeMap<TypeId, RuntimeTypeRef>,
) -> Result<crate::chunk::ExecutableSendSite, ProjectionError> {
    match boundary {
        telos_semantic::caller_contract::CallBoundaryAnalysis::Proven(contract) => {
            let caller_contract = match (contract.arguments, contract.result) {
                (Some(arguments), Some(result)) => match (runtime_data_type_roots.get(&arguments), runtime_data_type_roots.get(&result)) {
                    (Some(&arg_root), Some(&res_root)) => Some(crate::chunk::ProvenCallSiteSpec {
                        arguments: runtime_type_recipe_for(&snapshot.store, arguments, arg_root),
                        result: runtime_type_recipe_for(&snapshot.store, result, res_root),
                        tuple_at: None,
                    }),
                    _ => None,
                },
                _ => None,
            };
            Ok(crate::chunk::ExecutableSendSite::Proven {
                caller_surface,
                caller_contract,
                actual_scalar_candidate: None,
            })
        }
        telos_semantic::caller_contract::CallBoundaryAnalysis::Checked(contract) => {
            let constructor = DataConstructorId::new(telos_semantic::caller_contract::message_declaration());
            let construction = build_data_construction_spec(
                snapshot,
                projects,
                &constructor,
                contract.message_type,
                MESSAGE_COMPONENT_COUNT,
                None,
                runtime_data_type_roots.get(&contract.message_type).copied(),
            )?;
            // Split `A` and `R` out of the caller Message once, here, so no
            // send has to reverse-inspect the Message type.
            let caller_contract = crate::chunk::CheckedCallSiteSpec::from_exact_message(construction).map_err(ProjectionError::DataTypeMetadata)?;
            Ok(crate::chunk::ExecutableSendSite::Checked {
                caller_contract: Arc::new(caller_contract),
                caller_surface,
            })
        }
    }
}

/// Projects one expression's [`CallBoundaryAnalysis`] into an explicit
/// [`crate::chunk::ExecutableSendSite`] (`Proven` or `Checked { caller_contract }`),
/// failing closed whenever a Checked contract cannot be projected or two
/// analyses of the same site disagree.
fn project_send_site(
    tuple_ordinals: &std::cell::OnceCell<Option<telos_semantic::artifact::export::CallableAnalysisIdentityOrdinals>>,
    expression: &telos_semantic::checker::analysis::ExpressionAnalysis,
    analysis: &telos_semantic::checker::analysis::CallableAnalysis,
    boundary: &telos_semantic::caller_contract::CallBoundaryAnalysis,
    snapshot: &SemanticSnapshot,
    projects: &telos_modules::ProjectUniverse,
    runtime_data_type_roots: &BTreeMap<TypeId, RuntimeTypeRef>,
    send_sites: &mut BTreeMap<CallEnvironmentSite, crate::chunk::ExecutableSendSite>,
    checked_send_site_types: &mut BTreeMap<CallEnvironmentSite, TypeId>,
) -> Result<(), ProjectionError> {
    let site = CallEnvironmentSite::for_expression(expression);
    let caller_surface = expression.caller_surface.and_then(|surface| {
        runtime_data_type_roots
            .get(&surface)
            .map(|&root| runtime_type_recipe_for(&snapshot.store, surface, root))
    });
    match boundary {
        telos_semantic::caller_contract::CallBoundaryAnalysis::Proven(_) => {
            if checked_send_site_types.contains_key(&site) {
                return Err(ProjectionError::AmbiguousSendSite(site));
            }
        }
        telos_semantic::caller_contract::CallBoundaryAnalysis::Checked(contract) => match checked_send_site_types.get(&site) {
            Some(previous) if *previous == contract.message_type => return Ok(()),
            Some(_) => return Err(ProjectionError::AmbiguousSendSite(site)),
            None => {
                if matches!(send_sites.get(&site), Some(crate::chunk::ExecutableSendSite::Proven { .. })) {
                    return Err(ProjectionError::AmbiguousSendSite(site));
                }
                checked_send_site_types.insert(site, contract.message_type);
            }
        },
    }
    let mut projected = project_call_boundary_send_site(caller_surface, boundary, snapshot, projects, runtime_data_type_roots)?;
    if let crate::chunk::ExecutableSendSite::Proven {
        caller_contract: Some(contract),
        ..
    } = &mut projected
    {
        if let Some(at) = project_tuple_at_literal_site(tuple_ordinals, expression, analysis, snapshot, projects, runtime_data_type_roots, false) {
            // Both the mandatory and optional profiles use the already
            // published closed result, never the pre-normalization boundary projection.
            contract.result = at.recipes.result;
            contract.tuple_at = Some(at);
        }
    }
    if expression
        .tuple_at_source_observation
        .as_ref()
        .is_some_and(|row| row.requires_executable_result())
        && projected.tuple_at().is_none()
    {
        return Err(ProjectionError::MissingMandatoryTupleAtSite(expression.id));
    }
    if send_sites.get(&site).and_then(|row| row.tuple_at()).is_some_and(|at| at.mandatory) && send_sites.get(&site) != Some(&projected) {
        return Err(ProjectionError::AmbiguousSendSite(site));
    }
    send_sites.insert(site, projected);
    Ok(())
}

/// Project only the narrow producer profile, initially when the existing
/// published result already equals the candidate. The compiler then checks
/// the actual emitted operand instructions before attaching the descriptor.
fn project_tuple_at_literal_site(
    tuple_ordinals: &std::cell::OnceCell<Option<telos_semantic::artifact::export::CallableAnalysisIdentityOrdinals>>,
    expression: &telos_semantic::checker::analysis::ExpressionAnalysis,
    analysis: &telos_semantic::checker::analysis::CallableAnalysis,
    snapshot: &SemanticSnapshot,
    projects: &telos_modules::ProjectUniverse,
    roots: &BTreeMap<TypeId, RuntimeTypeRef>,
    replayed_relocated: bool,
) -> Option<crate::chunk::TupleAtLiteralSiteSpec> {
    use telos_semantic::core_surface::tuple_calls::{TupleAtEvidenceOrigin, TupleExecutableKey, tuple_at_literal_body_profile};
    let observation = expression.tuple_at_source_observation.as_ref()?;
    if analysis.expressions.len() != 3 && !observation.requires_executable_result() {
        return None;
    }
    if observation.evidence_origin() != TupleAtEvidenceOrigin::CheckedSource && !(replayed_relocated && observation.requires_executable_result()) {
        return None;
    }
    let receiver = analysis.expressions.get(&observation.receiver_expression())?;
    let key = analysis.expressions.get(&observation.key_expression())?;
    let binding = receiver.binding_read.and_then(|id| analysis.bindings.get(&id));
    let caller = snapshot.callable_signatures.get(&analysis.callable);
    let (receiver_slot, literal, payload, result) = tuple_at_literal_body_profile(
        &snapshot.store,
        observation,
        receiver,
        key,
        binding,
        &analysis.callable,
        caller,
        &snapshot.declarations,
        snapshot.callable_definitions.get(&analysis.callable),
    )?;
    if expression.knowledge.ty() != Some(result) {
        return None;
    }
    let ordinals = tuple_ordinals
        .get_or_init(|| telos_semantic::artifact::export::callable_analysis_identity_ordinals(&analysis.callable, analysis).ok())
        .as_ref()?;
    let recipe = |ty| roots.get(&ty).copied().map(|root| runtime_type_recipe_for(&snapshot.store, ty, root));
    use telos_semantic::tuple_calls::CanonicalTupleCallOperation;
    let operation = match observation.contract().operation() {
        CanonicalTupleCallOperation::SafeIntegerLookup => crate::primitive::tuple::TupleCheckedOperation::SafeInteger,
        CanonicalTupleCallOperation::SafeSymbolLookup => crate::primitive::tuple::TupleCheckedOperation::SafeSymbol,
        CanonicalTupleCallOperation::RaisingIntegerLookup => crate::primitive::tuple::TupleCheckedOperation::RaisingInteger,
        CanonicalTupleCallOperation::RaisingSymbolLookup => crate::primitive::tuple::TupleCheckedOperation::RaisingSymbol,
        CanonicalTupleCallOperation::RangeSlice => crate::primitive::tuple::TupleCheckedOperation::RangeSlice,
    };
    Some(crate::chunk::TupleAtLiteralSiteSpec {
        owner: std::sync::Arc::new(telos_semantic::metadata::stable_identity::to_stable_callable_with_context(
            &analysis.callable,
            &telos_semantic::metadata::stable_identity::StableIdentityContext::new(projects),
        )),
        mandatory: observation.requires_executable_result(),
        expression: ordinals.expression(expression.id)?,
        receiver_slot,
        operation,
        legacy_literal_bits: match &literal {
            TupleExecutableKey::Integer(Some(value)) => Some(i64::try_from(value.clone()).unwrap_or_default() as u64),
            _ => None,
        },
        recipes: std::sync::Arc::new(crate::primitive::tuple::TupleAtCheckedResultRecipes {
            receiver: recipe(observation.receiver())?,
            key: match literal {
                TupleExecutableKey::Integer(_) => crate::primitive::tuple::TupleCheckedKeyRecipe::Integer(*roots.get(&observation.key_term()?)?),
                TupleExecutableKey::Symbol(value) => crate::primitive::tuple::TupleCheckedKeyRecipe::Symbol(std::sync::Arc::from(value)),
                TupleExecutableKey::Range { lower, upper, inclusive } => crate::primitive::tuple::TupleCheckedKeyRecipe::Range {
                    lower: match lower {
                        Some(term) => Some(*roots.get(&term)?),
                        None => None,
                    },
                    upper: match upper {
                        Some(term) => Some(*roots.get(&term)?),
                        None => None,
                    },
                    upper_inclusive: inclusive,
                },
            },
            payload: recipe(payload)?,
            result: recipe(result)?,
        }),
    })
}

fn checked_actual_scalar_arguments<'a>(
    analysis: &telos_semantic::checker::analysis::CallableAnalysis,
    expression: &'a telos_semantic::checker::analysis::ExpressionAnalysis,
) -> Option<&'a telos_semantic::caller_contract::ActualScalarArguments> {
    let shape = expression.actual_scalar_arguments.as_deref()?;
    (expression.status.is_ready()
        && expression.causal_invalidity == telos_semantic::checker::causal::CausalInvalidity::Clean
        && expression.callable.as_ref() == Some(&shape.target)
        && expression.call_boundary.as_ref().is_some_and(|boundary| boundary.proven().is_some())
        && shape.matches_producers(expression.id, expression.range, &analysis.expressions))
    .then_some(shape)
}

pub(super) fn collect_actual_scalar_argument_roots(
    analysis: &telos_semantic::checker::analysis::CallableAnalysis,
    expression: &telos_semantic::checker::analysis::ExpressionAnalysis,
    roots: &mut BTreeSet<TypeId>,
) {
    if let Some(shape) = checked_actual_scalar_arguments(analysis, expression) {
        roots.extend(shape.contributions.iter().filter_map(|slot| slot.ty));
    }
}

/// This is a source-side candidate only. The executable producer-flow
/// validator must independently authorize any future serialized consumer.
/// Missing a required root discards the entire candidate rather than
/// silently changing established type authority to an unavailable slot.
fn project_actual_scalar_arguments(
    ordinals: &std::cell::OnceCell<Option<telos_semantic::artifact::export::CallableAnalysisIdentityOrdinals>>,
    snapshot: &SemanticSnapshot,
    analysis: &telos_semantic::checker::analysis::CallableAnalysis,
    expression: &telos_semantic::checker::analysis::ExpressionAnalysis,
    roots: &BTreeMap<TypeId, RuntimeTypeRef>,
) -> Option<ActualScalarArgumentsLoweringSpec> {
    let store = &snapshot.store;
    let shape = checked_actual_scalar_arguments(analysis, expression)?;
    let ordinals = ordinals
        .get_or_init(|| telos_semantic::artifact::export::callable_analysis_identity_ordinals(&analysis.callable, analysis).ok())
        .as_ref()?;
    let call_ordinal = ordinals.expression(expression.id)?;
    let contributions = shape
        .contributions
        .iter()
        .map(|slot| {
            let producer = analysis.expressions.get(&slot.producer)?;
            let recipe = match slot.ty {
                Some(ty) => Some(runtime_type_recipe_for(store, ty, *roots.get(&ty)?)),
                None => None,
            };
            Some(ActualScalarArgumentLoweringSpec {
                producer: slot.producer,
                producer_ordinal: ordinals.expression(slot.producer)?,
                producer_range: producer.range,
                label: slot.label.clone(),
                recipe,
            })
        })
        .collect::<Option<Vec<_>>>()?;
    let caller_signature = snapshot.callable_signatures.get(&analysis.callable);
    let runtime_eligible = shape.target.owner.module() == analysis.callable.owner.module()
        && snapshot
            .callable_signatures
            .get(&shape.target)
            .is_some_and(|signature| shape.matches_module_lane(store, signature, expression.call_specialization.as_ref()))
        && !contributions.is_empty()
        && shape.contributions.iter().zip(&contributions).all(|(checked, slot)| {
            checked
                .ty
                .zip(analysis.expressions.get(&checked.producer))
                .is_some_and(|(ty, expr)| crate::artifact::validate::scalar_source_operand_eligible(store, analysis, caller_signature, expr, ty, slot.recipe))
        });
    Some(ActualScalarArgumentsLoweringSpec {
        runtime_eligible,
        owner: analysis.callable.clone(),
        call: expression.id,
        call_ordinal,
        target: shape.target.clone(),
        contributions: contributions.into_boxed_slice(),
    })
}

pub(super) fn collect_tuple_at_literal_roots(
    store: &telos_semantic::types::store::TypeStore,
    analysis: &telos_semantic::checker::analysis::CallableAnalysis,
    expression: &telos_semantic::checker::analysis::ExpressionAnalysis,
    roots: &mut BTreeSet<TypeId>,
) {
    use telos_semantic::core_surface::tuple_calls::{TupleAtKeyOrigin, TupleAtSourceKey};
    let Some(observation) = &expression.tuple_at_source_observation else {
        return;
    };
    if !observation.requires_executable_result()
        && !matches!(
            observation.key(),
            TupleAtSourceKey::Exact {
                origin: TupleAtKeyOrigin::Literal,
                ..
            }
        )
    {
        return;
    }
    let Some((payload, result)) = observation.recipe_types() else {
        return;
    };
    if expression.knowledge.ty() != Some(result) {
        return;
    }
    roots.extend([observation.receiver(), payload, result]);
    if let Some(key) = observation.key_term() {
        roots.insert(key);
    }
    if let TupleAtSourceKey::ExactRange { lower, upper, .. } = observation.key() {
        if let Some(endpoint) = lower {
            roots.insert(endpoint.term);
        }
        if let Some(endpoint) = upper {
            roots.insert(endpoint.term);
        }
    }
    if let TupleAtSourceKey::RangeConstant { lower_term, upper_term, .. } = observation.key() {
        roots.extend([*lower_term, *upper_term].into_iter().flatten());
    }
    if observation.requires_executable_result()
        && let Some(arguments) = analysis
            .expressions
            .get(&observation.key_expression())
            .and_then(|key| key.knowledge.ty())
            .and_then(|ty| telos_semantic::core_surface::tuple_calls::tuple_at_argument_pack(store, ty))
    {
        roots.insert(arguments);
    }
}

fn project_bilateral_send_sites(
    expression: &telos_semantic::checker::analysis::ExpressionAnalysis,
    plan: &telos_semantic::bilateral::BilateralDispatchPlan,
    snapshot: &SemanticSnapshot,
    projects: &telos_modules::ProjectUniverse,
    runtime_data_type_roots: &BTreeMap<TypeId, RuntimeTypeRef>,
    send_sites: &mut BTreeMap<(CallEnvironmentSite, BilateralOrientation), crate::chunk::ExecutableSendSite>,
) -> Result<(), ProjectionError> {
    let site = CallEnvironmentSite::for_expression(expression);
    let direct_surface = plan
        .left_type
        .and_then(|ty| runtime_data_type_roots.get(&ty).copied())
        .map(|root| runtime_type_recipe_for(&snapshot.store, plan.left_type.expect("surface type was used to obtain the root"), root));
    let reflected_surface = plan
        .right_type
        .and_then(|ty| runtime_data_type_roots.get(&ty).copied())
        .map(|root| runtime_type_recipe_for(&snapshot.store, plan.right_type.expect("surface type was used to obtain the root"), root));
    if let Some(boundary) = plan.direct_boundary.as_ref() {
        let projected = project_call_boundary_send_site(direct_surface, boundary, snapshot, projects, runtime_data_type_roots)?;
        send_sites.insert((site, BilateralOrientation::Direct), projected);
    }
    if let Some(boundary) = plan.reflected_boundary.as_ref() {
        let projected = project_call_boundary_send_site(reflected_surface, boundary, snapshot, projects, runtime_data_type_roots)?;
        send_sites.insert((site, BilateralOrientation::Reflected), projected);
    }
    Ok(())
}

/// Returns whether `ty` is statically proven to inhabit the canonical `Int`
/// semantic domain (excluding existential carriers, open numeric supertypes,
/// unions, and unrelated types).
fn is_canonical_int_operand_type(store: &TypeStore, ty: TypeId) -> bool {
    let int_decl = telos_semantic::core_surface::universe_declaration(telos_native_meta::UniverseKey::Int);
    match store.get(ty) {
        TypeData::Nominal { declaration } => *declaration == int_decl,
        TypeData::Exact(val_id) => {
            let values = store.values();
            values
                .get(telos_semantic::static_value::StaticValueRef::new(values.id(), *val_id))
                .is_ok_and(|data| matches!(data, telos_semantic::static_value::StaticValueData::Int(_)))
        }
        _ => false,
    }
}

fn is_canonical_float_operand_type(store: &TypeStore, ty: TypeId) -> bool {
    let float_decl = telos_semantic::core_surface::universe_declaration(telos_native_meta::UniverseKey::Float);
    match store.get(ty) {
        TypeData::Nominal { declaration } => *declaration == float_decl,
        TypeData::Exact(val_id) => {
            let values = store.values();
            values
                .get(telos_semantic::static_value::StaticValueRef::new(values.id(), *val_id))
                .is_ok_and(|data| matches!(data, telos_semantic::static_value::StaticValueData::Float(_)))
        }
        _ => false,
    }
}

fn is_canonical_char_operand_type(store: &TypeStore, ty: TypeId) -> bool {
    let char_decl = telos_semantic::core_surface::universe_declaration(telos_native_meta::UniverseKey::Char);
    match store.get(ty) {
        TypeData::Nominal { declaration } => *declaration == char_decl,
        TypeData::Exact(val_id) => {
            let values = store.values();
            values
                .get(telos_semantic::static_value::StaticValueRef::new(values.id(), *val_id))
                .is_ok_and(|data| matches!(data, telos_semantic::static_value::StaticValueData::Char(_)))
        }
        _ => false,
    }
}

fn is_canonical_bool_operand_type(store: &TypeStore, ty: TypeId) -> bool {
    let bool_decl = telos_semantic::core_surface::universe_declaration(telos_native_meta::UniverseKey::Bool);
    match store.get(ty) {
        TypeData::Nominal { declaration } => *declaration == bool_decl,
        TypeData::Exact(val_id) => {
            let values = store.values();
            values
                .get(telos_semantic::static_value::StaticValueRef::new(values.id(), *val_id))
                .is_ok_and(|data| matches!(data, telos_semantic::static_value::StaticValueData::Bool(_)))
        }
        _ => false,
    }
}

/// Closed canonical receiver domains for storage operations. A generic
/// application is accepted only through its exact nominal origin.
fn is_canonical_storage_receiver(store: &TypeStore, ty: TypeId, owner: telos_native_meta::UniverseKey) -> bool {
    use telos_native_meta::UniverseKey;
    let canonical = telos_semantic::core_surface::universe_declaration(owner);
    match store.get(ty) {
        TypeData::Nominal { declaration } => *declaration == canonical,
        TypeData::Applied { origin, .. } => matches!(store.get(*origin),TypeData::Nominal { declaration } if *declaration == canonical),
        TypeData::ExactCase { enum_type, .. } if owner == UniverseKey::Option => is_canonical_storage_receiver(store, *enum_type, owner),
        TypeData::Tuple(_) | TypeData::Unit if owner == UniverseKey::Tuple => true,
        TypeData::Exact(id) if owner == UniverseKey::String => {
            let values = store.values();
            values
                .get(telos_semantic::static_value::StaticValueRef::new(values.id(), *id))
                .is_ok_and(|v| matches!(v, telos_semantic::static_value::StaticValueData::String(_)))
        }
        _ => false,
    }
}

/// Returns whether bypassing callable activation for `callable` would skip any
/// committed attribute mediation/interception chain.
fn callable_has_attribute_interception(
    callable: &CallableId,
    snapshot: &SemanticSnapshot,
    attribute_chains: &BTreeMap<CallableId, AttributeExecutableChainLoweringSpec>,
    attribute_publication_chains: &BTreeMap<(DeclarationId, CallableId), AttributeExecutableChainLoweringSpec>,
) -> bool {
    if attribute_chains.contains_key(callable) || attribute_publication_chains.keys().any(|(_, target)| target == callable) {
        return true;
    }
    callable.try_declaration_owner().is_some_and(|owner| {
        snapshot
            .attribute_publications
            .get(owner)
            .is_some_and(|publication| publication.class_wide_targets.iter().any(|target| target == callable) || !publication.applications.is_empty())
    })
}

/// Projects guarded runtime-intrinsic proofs from canonical selected-call
/// evidence and `BilateralDispatchPlan` facts (opt.proof.runtime-intrinsic-identity-and-proof, opt.call.selected-call-intrinsic-lowering).
///
/// Authority flows exclusively through exact `CallableId` lookup in
/// [`telos_semantic::RuntimeIntrinsicRegistry::canonical`]. Selector spelling
/// never participates.
#[allow(clippy::too_many_arguments)]
fn project_runtime_intrinsics(
    universe_authority: bool,
    source_id: &SourceId,
    module_analyses: &[(&CallableId, &Arc<telos_semantic::checker::analysis::CallableAnalysis>)],
    snapshot: &SemanticSnapshot,
    runtime_call_environment_recipes: &BTreeMap<CallEnvironmentSite, Arc<RuntimeCallEnvironmentRecipe>>,
    conditional_call_environment_recipes: &BTreeMap<(CallEnvironmentSite, CallableId), Arc<RuntimeCallEnvironmentRecipe>>,
    attribute_chains: &BTreeMap<CallableId, AttributeExecutableChainLoweringSpec>,
    attribute_publication_chains: &BTreeMap<(DeclarationId, CallableId), AttributeExecutableChainLoweringSpec>,
    proxy_creation_sites: &BTreeMap<CallEnvironmentSite, Option<Arc<ProxyCreationSpec>>>,
    family_restriction_sites: &BTreeMap<CallEnvironmentSite, Option<Arc<FamilyRestrictionSpec>>>,
    certified_wrappers: &BTreeMap<CallableId, CertifiedWrapperLoweringEntry>,
) -> BTreeMap<RuntimeIntrinsicSiteKey, RuntimeIntrinsicLoweringSpec> {
    use telos_common::runtime_intrinsic::{
        RuntimeIntrinsicAuthoritySpec, RuntimeIntrinsicCoverage, RuntimeIntrinsicFastShape, RuntimeIntrinsicTotality, RuntimeRepresentationProof,
    };
    use telos_semantic::bilateral::{CandidateBinding, CandidatePreference, DeclineEvidence, EntryEvidence, OrientationPlan, ResultEvidence};
    use telos_semantic::caller_contract::CallBoundaryAnalysis;
    use telos_semantic::checker::analysis::AnalysisStatus;

    let registry = telos_semantic::RuntimeIntrinsicRegistry::canonical();
    let mut runtime_intrinsics = BTreeMap::new();

    for &(_, analysis) in module_analyses {
        for expression in analysis.expressions.values() {
            if !matches!(expression.status, AnalysisStatus::Ready) {
                continue;
            }
            if expression.trait_dispatch.is_some()
                || expression.case_trait_dispatch.is_some()
                || expression.conditional_dispatch.is_some()
                || expression.conditional_capability.is_some()
                || expression.alternate_conditional_capability.is_some()
                || expression.checked_case_call_transfer.is_some()
                || matches!(expression.call_boundary, Some(CallBoundaryAnalysis::Checked(_)))
            {
                continue;
            }

            let Some(plan) = expression.bilateral_dispatch.as_deref() else {
                // Ordinary selected calls: a proven closed numeric receiver fixes the
                // canonical native callable (no subclass override). The exact
                // binding authorizes the operation, not the operator spelling.
                // A Number argument is permitted by the selected signature;
                // the paired representation guard proves the actual raw
                // lane, otherwise the original selected send executes unchanged.
                let (Some(callable), Some(receiver), Some(CallBoundaryAnalysis::Proven(_))) =
                    (expression.callable.as_ref(), expression.caller_surface, expression.call_boundary.as_ref())
                else {
                    continue;
                };
                if callable_has_attribute_interception(callable, snapshot, attribute_chains, attribute_publication_chains)
                    || expression.interpolation_site.is_some()
                {
                    continue;
                }
                let call_site = CallEnvironmentSite::for_expression(expression);
                if conditional_call_environment_recipes.contains_key(&(call_site, callable.clone()))
                    || proxy_creation_sites.contains_key(&call_site)
                    || family_restriction_sites.contains_key(&call_site)
                {
                    continue;
                }
                let has_specialization = expression.call_specialization.is_some() || runtime_call_environment_recipes.contains_key(&call_site);
                if let Some(binding) = registry.binding_for_callable(callable) {
                    let Some(native_key) = binding.native_key else {
                        continue;
                    };
                    let Some(native) = telos_native_surface::NATIVE_SURFACE_CATALOG.find(native_key) else {
                        continue;
                    };
                    if native.visibility() != telos_native_meta::NativeVisibility::Public
                        && !(universe_authority && native.visibility() == telos_native_meta::NativeVisibility::Internal)
                    {
                        continue;
                    }

                    let shape = if is_canonical_int_operand_type(&snapshot.store, receiver) {
                        RuntimeIntrinsicFastShape::ImmediateIntImmediateInt
                    } else if is_canonical_float_operand_type(&snapshot.store, receiver) {
                        if binding.operation.descriptor().operands == 1 {
                            RuntimeIntrinsicFastShape::Float
                        } else {
                            RuntimeIntrinsicFastShape::FloatFloat
                        }
                    } else if is_canonical_bool_operand_type(&snapshot.store, receiver) {
                        RuntimeIntrinsicFastShape::Bool
                    } else if is_canonical_char_operand_type(&snapshot.store, receiver) {
                        RuntimeIntrinsicFastShape::Char
                    } else if is_canonical_storage_receiver(&snapshot.store, receiver, native_key.owner) && binding.supported_shapes.len() == 1 {
                        binding.supported_shapes[0]
                    } else {
                        continue;
                    };
                    let coverage = if registry
                        .execution_lane_contract(binding, shape, RuntimeIntrinsicCoverage::CompleteSemanticDomain)
                        .is_some()
                    {
                        RuntimeIntrinsicCoverage::CompleteSemanticDomain
                    } else {
                        RuntimeIntrinsicCoverage::FastShapeOnly
                    };
                    let Some(contract) = registry.execution_lane_contract(binding, shape, coverage) else {
                        continue;
                    };
                    if !matches!(
                        contract.totality,
                        RuntimeIntrinsicTotality::TotalOnFastShape | RuntimeIntrinsicTotality::TotalOnSemanticDomain
                    ) || contract.may_decline
                        || contract.requires_call_environment
                        || contract.requires_caller_authority
                        || contract.requires_native_context
                    {
                        continue;
                    }
                    if has_specialization && !specialization_is_irrelevant_to_lane(snapshot, expression, callable, &contract) {
                        continue;
                    }
                    // Only the canonical exact unary receiver domain may publish
                    // this guarantee. The selected-call boundary is proven above,
                    // and all interception/environment/authority gates still apply.
                    // A loader can recompute domain legality, but not arbitrary
                    // operand provenance; the unconditional executor therefore
                    // retains a defensive representation check (opt.proof.guaranteed-representation-proofs).
                    let representation = if binding.operation.descriptor().operands == 1
                        && binding.proves_canonical_domain(shape)
                        && !contract.may_decline
                        && !contract.may_reenter
                    {
                        RuntimeRepresentationProof::Guaranteed {
                            shape,
                            basis: telos_common::runtime_intrinsic::RuntimeRepresentationGuaranteeBasis::CanonicalDomain,
                        }
                    } else {
                        RuntimeRepresentationProof::Guarded(shape)
                    };
                    let site = LoweringSite::for_expression(source_id.clone(), expression, LoweringSiteKind::ResolvedInvoke);
                    runtime_intrinsics.insert(
                        RuntimeIntrinsicSiteKey { site, orientation: None },
                        RuntimeIntrinsicLoweringSpec {
                            operation: binding.operation,
                            callable: callable.clone(),
                            representation,
                            authority: RuntimeIntrinsicAuthoritySpec::ExactCallable,
                            coverage,
                            native_key: binding.native_key,
                            orientation: None,
                            wrapper_certificate: None,
                        },
                    );
                } else if let Some(wrapper_entry) = certified_wrappers.get(callable) {
                    let Some(binding) = registry.binding_for_callable(&wrapper_entry.delegated_callable) else {
                        continue;
                    };
                    let Some(native_key) = binding.native_key else {
                        continue;
                    };
                    let shape = wrapper_entry.shape;
                    if !is_canonical_storage_receiver(&snapshot.store, receiver, native_key.owner) || !binding.supports_shape(shape) {
                        continue;
                    }
                    let coverage = RuntimeIntrinsicCoverage::FastShapeOnly;
                    let Some(contract) = registry.execution_lane_contract(binding, shape, coverage) else {
                        continue;
                    };
                    if !matches!(
                        contract.totality,
                        RuntimeIntrinsicTotality::TotalOnFastShape | RuntimeIntrinsicTotality::TotalOnSemanticDomain
                    ) || contract.may_decline
                        || contract.may_raise
                        || contract.may_reenter
                        || contract.requires_call_environment
                        || contract.requires_caller_authority
                        || contract.requires_native_context
                    {
                        continue;
                    }
                    if has_specialization && !specialization_is_irrelevant_to_lane(snapshot, expression, callable, &contract) {
                        continue;
                    }
                    let site = LoweringSite::for_expression(source_id.clone(), expression, LoweringSiteKind::ResolvedInvoke);
                    runtime_intrinsics.insert(
                        RuntimeIntrinsicSiteKey { site, orientation: None },
                        RuntimeIntrinsicLoweringSpec {
                            operation: binding.operation,
                            callable: callable.clone(),
                            representation: RuntimeRepresentationProof::Guarded(shape),
                            authority: RuntimeIntrinsicAuthoritySpec::CertifiedWrapper,
                            coverage,
                            native_key: binding.native_key,
                            orientation: None,
                            wrapper_certificate: Some(wrapper_entry.certificate.clone()),
                        },
                    );
                }
                continue;
            };

            // First-wave bilateral admission:
            // - Single executable orientation (direct-only or reflected-only); OR
            // - Both orientations admitted with `DirectFirst` when `direct` is an
            //   exact, proven, non-declining fast-shape lane (e.g. `Int * Int`
            //   where `Number` defines `*(from left: Int) = unsupported()`).
            //   `Exact` proves `left` is closed (cannot be subclassed, so
            //   runtime RHS-subtype preference cannot trigger); `DirectFirst`
            //   proves direct runs first; `TotalOnFastShape && !may_decline`
            //   proves reflected is unreachable on a fast-shape hit while shape
            //   misses still enter the full generic bilateral fallback.
            let (orientation, orientation_plan, boundary, requires_non_declining_direct_first) =
                match (plan.direct.is_executable(), plan.reflected.is_executable()) {
                    (true, false) => (BilateralOrientation::Direct, &plan.direct, plan.direct_boundary.as_ref(), false),
                    (false, true) => (BilateralOrientation::Reflected, &plan.reflected, plan.reflected_boundary.as_ref(), false),
                    (true, true) if plan.preference == CandidatePreference::DirectFirst && matches!(plan.reflected, OrientationPlan::Admitted { .. }) => {
                        (BilateralOrientation::Direct, &plan.direct, plan.direct_boundary.as_ref(), true)
                    }
                    _ => continue,
                };

            let OrientationPlan::Admitted {
                binding: CandidateBinding::Exact(callable),
                entry: EntryEvidence::Proven,
                result: ResultEvidence::StaticallyProven(_),
                decline,
                ..
            } = orientation_plan
            else {
                continue;
            };

            // Defense in depth: confirm the expression's exact selected
            // callable agrees with the bilateral orientation binding (preserving
            // exact typed-arm identity on multi-arm routes).
            if expression.callable.as_ref() != Some(callable) {
                continue;
            }

            // Reject checked/intercepted/attributed activation boundaries.
            if matches!(boundary, Some(CallBoundaryAnalysis::Checked(_))) {
                continue;
            }
            if callable_has_attribute_interception(callable, snapshot, attribute_chains, attribute_publication_chains) {
                continue;
            }

            let call_site = CallEnvironmentSite::for_expression(expression);
            if runtime_call_environment_recipes.contains_key(&call_site)
                || conditional_call_environment_recipes.contains_key(&(call_site, callable.clone()))
                || proxy_creation_sites.get(&call_site).is_some_and(Option::is_some)
                || family_restriction_sites.get(&call_site).is_some_and(Option::is_some)
            {
                continue;
            }

            // Exact callable identity is the sole authority root.
            let Some(binding) = registry.binding_for_callable(callable) else {
                continue;
            };

            // Both bilateral operands must be statically closed in the same
            // numeric domain. No mixed promotion or existential-carrier proof.
            let (Some(left_ty), Some(right_ty)) = (plan.left_type, plan.right_type) else {
                continue;
            };
            let shape = if is_canonical_int_operand_type(&snapshot.store, left_ty) && is_canonical_int_operand_type(&snapshot.store, right_ty) {
                RuntimeIntrinsicFastShape::ImmediateIntImmediateInt
            } else if is_canonical_float_operand_type(&snapshot.store, left_ty) && is_canonical_float_operand_type(&snapshot.store, right_ty) {
                RuntimeIntrinsicFastShape::FloatFloat
            } else {
                continue;
            };
            let coverage = if registry
                .execution_lane_contract(binding, shape, RuntimeIntrinsicCoverage::CompleteSemanticDomain)
                .is_some()
            {
                RuntimeIntrinsicCoverage::CompleteSemanticDomain
            } else {
                RuntimeIntrinsicCoverage::FastShapeOnly
            };
            let Some(lane_contract) = registry.execution_lane_contract(binding, shape, coverage) else {
                continue;
            };

            if lane_contract.requires_call_environment || lane_contract.requires_caller_authority || lane_contract.requires_native_context {
                continue;
            }

            let non_declining_fast_shape = matches!(
                lane_contract.totality,
                RuntimeIntrinsicTotality::TotalOnFastShape | RuntimeIntrinsicTotality::TotalOnSemanticDomain
            ) && !lane_contract.may_decline;
            let decline_discharged = if requires_non_declining_direct_first {
                non_declining_fast_shape
            } else {
                (*decline == DeclineEvidence::ProvenNever) || non_declining_fast_shape
            };
            if !decline_discharged {
                continue;
            }

            let site = LoweringSite::for_expression(source_id.clone(), expression, LoweringSiteKind::ResolvedInvoke);
            let key = RuntimeIntrinsicSiteKey {
                site,
                orientation: Some(orientation),
            };
            let spec = RuntimeIntrinsicLoweringSpec {
                operation: binding.operation,
                callable: callable.clone(),
                representation: RuntimeRepresentationProof::Guarded(shape),
                authority: RuntimeIntrinsicAuthoritySpec::ExactCallable,
                coverage,
                native_key: binding.native_key,
                orientation: Some(orientation),
                wrapper_certificate: None,
            };
            runtime_intrinsics.insert(key, spec);
        }
    }

    runtime_intrinsics
}

/// Narrow environment-irrelevance proof for specialized calls (`opt.runtime.immediate-value-fast-paths`).
///
/// Permits eliding an owner-only specialization environment only when the lane
/// contract explicitly declares `ignores_owner_specialization`, the exact
/// selected callable is unchanged, no conformance witnesses or callable-owned
/// generics exist, and every binding belongs to the receiver declaration.
fn specialization_is_irrelevant_to_lane(
    snapshot: &SemanticSnapshot,
    expression: &telos_semantic::checker::analysis::ExpressionAnalysis,
    callable: &CallableId,
    contract: &telos_common::runtime_intrinsic::RuntimeIntrinsicExecutionLaneContract,
) -> bool {
    if !contract.ignores_owner_specialization
        || contract.requires_call_environment
        || contract.requires_caller_authority
        || contract.requires_native_context
        || contract.may_reenter
    {
        return false;
    }
    let Some(specialization) = expression.call_specialization.as_ref() else {
        return false;
    };
    if &specialization.callable != callable || !specialization.conformances.is_empty() {
        return false;
    }
    let Some(signature) = snapshot.callable_signatures.get(callable) else {
        return false;
    };
    if signature.generics.is_some() {
        return false;
    }
    let Some(owner) = callable.try_declaration_owner() else {
        return false;
    };
    specialization
        .bindings
        .iter()
        .all(|(param, _)| snapshot.store.type_parameter(*param).owner == telos_semantic::types::parameter::TypeParameterOwner::Declaration(owner.clone()))
}

/// Component count of `Message<TSel, A, R>`: selector, fixed G, arguments.
pub(crate) const MESSAGE_COMPONENT_COUNT: u8 = 3;

/// Projects every certified declared route arm owned by `module`.
pub(crate) fn project_route_arms(
    snapshot: &telos_semantic::snapshot::SemanticSnapshot,
    module: &ModuleId,
    runtime_type_roots: &BTreeMap<TypeId, RuntimeTypeRef>,
) -> Result<BTreeMap<CallableId, RouteArmLoweringSpec>, ProjectionError> {
    let mut arms = BTreeMap::new();
    for (declaration, surface) in snapshot.surfaces.iter() {
        if &declaration.module != module {
            continue;
        }
        for side in [telos_semantic::identity::DispatchSide::Instance, telos_semantic::identity::DispatchSide::Class] {
            for signature in surface.surface(side).callable_signatures.values() {
                let Some(route) = signature.route.as_ref() else { continue };
                if route.entry.module() != module {
                    continue;
                }
                // Receiver-relative effective rows can retain inherited source
                // arm identities. Those belong in effective_route_arms; a
                // descendant rank must never overwrite declaration-owned arm
                // metadata keyed only by source callable.
                if route.arms.iter().any(|arm| arm.id.entry != route.entry) {
                    continue;
                }
                project_route_set(route, &mut arms, runtime_type_roots)?;
            }
        }
    }
    for (entry, route) in snapshot.module_routes.iter() {
        if entry.module() == module {
            project_route_set(route, &mut arms, runtime_type_roots)?;
        }
    }
    Ok(arms)
}

/// Projects the canonical receiver-relative route authority used by ordinary
/// runtime dispatch. Source identity and publication identity remain separate.
pub(crate) fn project_effective_route_arms(
    snapshot: &telos_semantic::snapshot::SemanticSnapshot,
    module: &ModuleId,
    runtime_type_roots: &BTreeMap<TypeId, RuntimeTypeRef>,
    declared_arms: &BTreeMap<CallableId, RouteArmLoweringSpec>,
    attribute_publication_chains: &BTreeMap<(DeclarationId, CallableId), AttributeExecutableChainLoweringSpec>,
) -> Result<
    (
        BTreeMap<(DeclarationId, CallableId), RouteArmLoweringSpec>,
        BTreeMap<DeclarationId, Box<[InheritedRouteAliasLoweringSpec]>>,
    ),
    ProjectionError,
> {
    use telos_semantic::routes::EffectiveRouteArmBinding;

    let mut projected = BTreeMap::new();
    // Imported compiler images recertify declaration-local routes on their
    // surfaces. Use those certified arms when no effective publication exists.
    for (callable, spec) in declared_arms {
        let Some(receiver) = callable.try_declaration_owner() else { continue };
        if snapshot.dispatch.effective_route(receiver, callable.side, &callable.selector).is_none() {
            projected.insert((receiver.clone(), callable.clone()), spec.clone());
        }
    }
    let mut aliases = BTreeMap::<DeclarationId, Vec<InheritedRouteAliasLoweringSpec>>::new();

    for (receiver, _) in snapshot.surfaces.iter() {
        if &receiver.module != module {
            continue;
        }
        for side in [telos_semantic::identity::DispatchSide::Instance, telos_semantic::identity::DispatchSide::Class] {
            for effective in snapshot.dispatch.effective_routes_for(receiver, side) {
                let has_local_arm = effective.arms.iter().any(|arm| matches!(arm.binding, EffectiveRouteArmBinding::Local { .. }));
                let has_class_wide_mediation = effective
                    .arms
                    .iter()
                    .any(|arm| attribute_publication_chains.contains_key(&(receiver.clone(), arm.arm.source_callable.clone())));
                if !has_local_arm && !has_class_wide_mediation {
                    continue;
                }
                let route = effective.surface_route();
                let mut route_specs = BTreeMap::new();
                project_route_set(&route, &mut route_specs, runtime_type_roots)?;

                for arm in effective.arms.iter() {
                    let source_callable = arm.arm.source_callable.clone();
                    let spec = route_specs.remove(&source_callable).ok_or_else(|| {
                        ProjectionError::StaticDataProjection(format!(
                            "effective typed route {} for {:?} lost lowering metadata for {:?}",
                            effective.key.selector.encode(),
                            receiver,
                            source_callable
                        ))
                    })?;
                    if projected.insert((receiver.clone(), source_callable.clone()), spec).is_some() {
                        return Err(ProjectionError::StaticDataProjection(format!(
                            "duplicate effective typed-route publication for {:?}::{:?}",
                            receiver, source_callable
                        )));
                    }

                    if let EffectiveRouteArmBinding::Inherited { parent, parent_rank } = &arm.binding {
                        if parent.side != side || parent.selector != effective.key.selector {
                            return Err(ProjectionError::StaticDataProjection(format!(
                                "inherited typed-route binding for {} has a mismatched parent key",
                                effective.key.selector.encode()
                            )));
                        }
                        aliases.entry(receiver.clone()).or_default().push(InheritedRouteAliasLoweringSpec {
                            receiver: receiver.clone(),
                            side,
                            selector: effective.key.selector.clone(),
                            source_callable,
                            parent: parent.clone(),
                            parent_rank: *parent_rank,
                        });
                    }
                }
            }
        }
    }

    let aliases = aliases
        .into_iter()
        .map(|(receiver, mut rows)| {
            rows.sort_by(|left, right| {
                (left.side, &left.selector, left.parent_rank, &left.source_callable).cmp(&(
                    right.side,
                    &right.selector,
                    right.parent_rank,
                    &right.source_callable,
                ))
            });
            (receiver, rows.into_boxed_slice())
        })
        .collect();

    Ok((projected, aliases))
}

/// Projects every arm of one certified route set into its lowering spec.
fn project_route_set(
    route: &telos_semantic::routes::DeclaredRouteSet,
    arms: &mut BTreeMap<CallableId, RouteArmLoweringSpec>,
    roots: &BTreeMap<TypeId, RuntimeTypeRef>,
) -> Result<(), ProjectionError> {
    use telos_semantic::routes::RouteSlotPredicate;
    let expected: Arc<[RouteExpectedSlotLoweringSpec]> = route
        .expected_slots
        .iter()
        .map(|slot| {
            let atoms = slot
                .atoms
                .iter()
                .map(|atom| {
                    roots.get(&atom.ty).copied().ok_or_else(|| ProjectionError::MissingRuntimeDataTypeRoot {
                        module: route.entry.module().clone(),
                        key: "typed-route expected atom".into(),
                    })
                })
                .collect::<Result<Vec<_>, _>>()?
                .into_boxed_slice();
            Ok(RouteExpectedSlotLoweringSpec {
                slot: slot.slot,
                atoms,
                subtype_of: slot.atoms.iter().map(|atom| atom.subtype_of.clone()).collect(),
                arm_atoms: slot.arm_atoms.clone(),
                arm_always: slot.arm_always.clone(),
            })
        })
        .collect::<Result<Vec<_>, ProjectionError>>()?
        .into();
    let arm_count = u16::try_from(route.arms.len()).unwrap_or(u16::MAX);
    for (rank, arm) in route.arms.iter().enumerate() {
        let slots = route
            .expected_slots
            .iter()
            .map(|expected_slot| {
                let slot = expected_slot.slot;
                let classes = match arm.predicates.get(usize::from(slot)) {
                    Some(RouteSlotPredicate::NominalAncestry { first, rest }) => std::iter::once(first.clone()).chain(rest.iter().cloned()).collect(),
                    Some(RouteSlotPredicate::Always) => Box::default(),
                    None => unreachable!("certified route predicate missing for runtime-tested slot"),
                };
                (slot, classes)
            })
            .collect::<Vec<_>>()
            .into_boxed_slice();
        arms.insert(
            arm.source_callable.clone(),
            RouteArmLoweringSpec {
                rank: u16::try_from(rank).unwrap_or(u16::MAX),
                arm_count,
                slots,
                expected: Arc::clone(&expected),
            },
        );
    }
    Ok(())
}

/// Projects a certified type-test product into its executable operation.
/// This is a representation change only: membership was decided by the
/// semantic checker and is never re-solved here.
fn record_row_contains_surface(
    store: &telos_semantic::types::store::TypeStore,
    row_id: telos_semantic::types::id::RecordRowId,
    visited: &mut std::collections::HashSet<TypeId>,
) -> bool {
    use telos_semantic::types::row::{AnonymousRecordRemainder, RecordRowTail};

    let row = store.record_row(row_id);
    if row.fields.iter().any(|field| type_contains_surface(store, field.ty, visited)) {
        return true;
    }
    match row.tail {
        RecordRowTail::Closed | RecordRowTail::Parameter(_) => false,
        RecordRowTail::Projection(ty) => type_contains_surface(store, ty, visited),
        RecordRowTail::Anonymous(AnonymousRecordRemainder::Unconstrained { key_type }) => type_contains_surface(store, key_type, visited),
        RecordRowTail::Anonymous(AnonymousRecordRemainder::Typed { key_type, value_type }) => {
            type_contains_surface(store, key_type, visited) || type_contains_surface(store, value_type, visited)
        }
    }
}

fn static_value_contains_surface(
    store: &telos_semantic::types::store::TypeStore,
    val_id: telos_semantic::static_value::StaticValueId,
    visited: &mut std::collections::HashSet<TypeId>,
) -> bool {
    use telos_semantic::static_value::{StaticValueData, StaticValueRef};

    let values = store.values();
    let Ok(data) = values.get(StaticValueRef::new(values.id(), val_id)) else {
        return false;
    };
    match data {
        StaticValueData::Unit
        | StaticValueData::Bool(_)
        | StaticValueData::Char(_)
        | StaticValueData::Int(_)
        | StaticValueData::Float(_)
        | StaticValueData::Range(_)
        | StaticValueData::String(_)
        | StaticValueData::Symbol(_)
        | StaticValueData::SelectorPattern(_) => false,
        StaticValueData::Type(ty) | StaticValueData::TestCarrier(ty) => type_contains_surface(store, *ty, visited),
        StaticValueData::Tuple(tid) => {
            values
                .tuple_positionals(*tid)
                .is_ok_and(|elems| elems.iter().any(|e| static_value_contains_surface(store, e.value_id(), visited)))
                || values
                    .tuple_labeled_values(*tid)
                    .is_ok_and(|elems| elems.iter().any(|e| static_value_contains_surface(store, e.value_id(), visited)))
        }
        StaticValueData::Sequence(sid) => values.get_sequence(*sid).is_ok_and(|seq| {
            type_contains_surface(store, seq.result_type, visited) || seq.elements.iter().any(|e| static_value_contains_surface(store, e.value_id(), visited))
        }),
        StaticValueData::Record(rid) => values
            .get_record(*rid)
            .is_ok_and(|fields| fields.iter().any(|f| static_value_contains_surface(store, f.value.value_id(), visited))),
        StaticValueData::Data(did) => values.get_data(*did).is_ok_and(|d| {
            type_contains_surface(store, d.result_type, visited)
                || d.components.iter().any(|(_, v)| static_value_contains_surface(store, v.value_id(), visited))
        }),
        StaticValueData::Variant(vid) => values.get_variant(*vid).is_ok_and(|v| {
            type_contains_surface(store, v.result_type, visited)
                || v.fields.iter().any(|(_, val)| static_value_contains_surface(store, val.value_id(), visited))
        }),
        StaticValueData::Pack(pid) => {
            let pos = values
                .pack_positionals(*pid)
                .is_ok_and(|elems| elems.iter().any(|e| static_value_contains_surface(store, e.value_id(), visited)));
            let lab = values
                .pack_labeled(*pid)
                .is_ok_and(|elems| elems.iter().any(|(_, e)| static_value_contains_surface(store, e.value_id(), visited)));
            pos || lab
        }
        StaticValueData::BoundFamily(family) => {
            type_contains_surface(store, family.receiver_type, visited)
                || type_contains_surface(store, family.family_type, visited)
                || static_value_contains_surface(store, family.receiver.value_id(), visited)
        }
        StaticValueData::LayoutSlot(id) => values
            .get_layout_slot(*id)
            .is_ok_and(|slot| type_contains_surface(store, slot.result_type, visited)),
    }
}

fn type_contains_surface(store: &telos_semantic::types::store::TypeStore, ty: TypeId, visited: &mut std::collections::HashSet<TypeId>) -> bool {
    use telos_semantic::types::store::{AnonymousTupleRemainder, StaticArgument, TypeData};

    if !visited.insert(ty) {
        return false;
    }
    let result = match store.get(ty) {
        TypeData::Surface(_) | TypeData::RecursiveSurface(_) | TypeData::SurfaceRow(_) | TypeData::SurfaceSelf(_) => true,
        TypeData::Union(members) | TypeData::TypePack(members) | TypeData::TypePackConcat(members) | TypeData::LabeledTypePackConcat(members) => {
            members.iter().any(|&m| type_contains_surface(store, m, visited))
        }
        TypeData::Applied { origin, arguments } => {
            type_contains_surface(store, *origin, visited)
                || arguments.iter().any(|arg| match arg {
                    StaticArgument::Term(t) => type_contains_surface(store, *t, visited),
                    StaticArgument::RecordRow(row_id) => record_row_contains_surface(store, *row_id, visited),
                    StaticArgument::Value(val_id) => static_value_contains_surface(store, *val_id, visited),
                    StaticArgument::DynamicType => false,
                })
        }
        TypeData::ExactCase { enum_type, .. } => type_contains_surface(store, *enum_type, visited),
        TypeData::Tuple(tuple) => {
            tuple.elements.iter().any(|e| type_contains_surface(store, e.ty, visited))
                || matches!(tuple.positional_remainder, AnonymousTupleRemainder::Typed(rem) if type_contains_surface(store, rem, visited))
                || matches!(tuple.labeled_remainder, AnonymousTupleRemainder::Typed(rem) if type_contains_surface(store, rem, visited))
        }
        TypeData::Pack(pack) => {
            pack.elements.iter().any(|e| type_contains_surface(store, e.ty, visited))
                || matches!(pack.positional_remainder, AnonymousTupleRemainder::Typed(rem) if type_contains_surface(store, rem, visited))
                || matches!(pack.labeled_remainder, AnonymousTupleRemainder::Typed(rem) if type_contains_surface(store, rem, visited))
        }
        TypeData::Record(row_id) => record_row_contains_surface(store, *row_id, visited),
        TypeData::Callable(callable) => {
            callable.parameters.iter().any(|p| type_contains_surface(store, p.ty, visited)) || type_contains_surface(store, callable.return_type, visited)
        }
        TypeData::Exact(val_id) => static_value_contains_surface(store, *val_id, visited),
        TypeData::LabeledTypePack(elems) => elems.iter().any(|e| type_contains_surface(store, e.element, visited)),
        TypeData::CompleteTypePack { positionals, labeled }
        | TypeData::TupleFromPacks { positionals, labeled }
        | TypeData::PackFromPacks { positionals, labeled } => {
            type_contains_surface(store, *positionals, visited) || type_contains_surface(store, *labeled, visited)
        }
        TypeData::CallableFromPacks {
            positionals,
            labeled,
            return_type,
        } => {
            type_contains_surface(store, *positionals, visited)
                || type_contains_surface(store, *labeled, visited)
                || type_contains_surface(store, *return_type, visited)
        }
        TypeData::StaticApplication { arguments, .. } => arguments.iter().any(|arg| match arg {
            telos_semantic::types::store::StaticArgument::Term(ty) => type_contains_surface(store, *ty, visited),
            telos_semantic::types::store::StaticArgument::RecordRow(row) => {
                let r = store.record_row(*row);
                r.fields.iter().any(|f| type_contains_surface(store, f.ty, visited))
            }
            telos_semantic::types::store::StaticArgument::DynamicType => false,
            telos_semantic::types::store::StaticArgument::Value(val_id) => static_value_contains_surface(store, *val_id, visited),
        }),
        _ => false,
    };
    visited.remove(&ty);
    result
}

fn collect_static_value_non_surface_roots(
    store: &telos_semantic::types::store::TypeStore,
    val_id: telos_semantic::static_value::StaticValueId,
    out: &mut BTreeSet<TypeId>,
    visited: &mut std::collections::HashSet<TypeId>,
) {
    use telos_semantic::static_value::{StaticValueData, StaticValueRef};

    let values = store.values();
    let Ok(data) = values.get(StaticValueRef::new(values.id(), val_id)) else {
        return;
    };
    match data {
        StaticValueData::Unit
        | StaticValueData::Bool(_)
        | StaticValueData::Char(_)
        | StaticValueData::Int(_)
        | StaticValueData::Float(_)
        | StaticValueData::Range(_)
        | StaticValueData::String(_)
        | StaticValueData::Symbol(_)
        | StaticValueData::SelectorPattern(_) => {}
        StaticValueData::Type(ty) | StaticValueData::TestCarrier(ty) => collect_maximal_non_surface_roots(store, *ty, out, visited),
        StaticValueData::Tuple(tid) => {
            for lane in [values.tuple_positionals(*tid), values.tuple_labeled_values(*tid)] {
                let Ok(elems) = lane else { continue };
                for elem in elems {
                    collect_static_value_non_surface_roots(store, elem.value_id(), out, visited);
                }
            }
        }
        StaticValueData::Sequence(sid) => {
            if let Ok(seq) = values.get_sequence(*sid) {
                collect_maximal_non_surface_roots(store, seq.result_type, out, visited);
                for elem in &seq.elements {
                    collect_static_value_non_surface_roots(store, elem.value_id(), out, visited);
                }
            }
        }
        StaticValueData::Record(rid) => {
            if let Ok(fields) = values.get_record(*rid) {
                for field in fields {
                    collect_static_value_non_surface_roots(store, field.value.value_id(), out, visited);
                }
            }
        }
        StaticValueData::Data(did) => {
            if let Ok(d) = values.get_data(*did) {
                collect_maximal_non_surface_roots(store, d.result_type, out, visited);
                for (_, val) in &d.components {
                    collect_static_value_non_surface_roots(store, val.value_id(), out, visited);
                }
            }
        }
        StaticValueData::Variant(vid) => {
            if let Ok(v) = values.get_variant(*vid) {
                collect_maximal_non_surface_roots(store, v.result_type, out, visited);
                for (_, val) in &v.fields {
                    collect_static_value_non_surface_roots(store, val.value_id(), out, visited);
                }
            }
        }
        StaticValueData::Pack(pid) => {
            if let Ok(pos) = values.pack_positionals(*pid) {
                for elem in pos {
                    collect_static_value_non_surface_roots(store, elem.value_id(), out, visited);
                }
            }
            if let Ok(lab) = values.pack_labeled(*pid) {
                for (_, elem) in lab {
                    collect_static_value_non_surface_roots(store, elem.value_id(), out, visited);
                }
            }
        }
        StaticValueData::BoundFamily(family) => {
            collect_maximal_non_surface_roots(store, family.receiver_type, out, visited);
            collect_maximal_non_surface_roots(store, family.family_type, out, visited);
            collect_static_value_non_surface_roots(store, family.receiver.value_id(), out, visited);
        }
        StaticValueData::LayoutSlot(id) => {
            if let Ok(slot) = values.get_layout_slot(*id) {
                collect_maximal_non_surface_roots(store, slot.result_type, out, visited);
            }
        }
    }
}

fn collect_record_row_non_surface_roots(
    store: &telos_semantic::types::store::TypeStore,
    row_id: telos_semantic::types::id::RecordRowId,
    out: &mut BTreeSet<TypeId>,
    visited: &mut std::collections::HashSet<TypeId>,
) {
    use telos_semantic::types::row::{AnonymousRecordRemainder, RecordRowTail};

    let row = store.record_row(row_id);
    for field in row.fields.iter() {
        collect_maximal_non_surface_roots(store, field.ty, out, visited);
    }
    match row.tail {
        RecordRowTail::Closed | RecordRowTail::Parameter(_) => {}
        RecordRowTail::Projection(ty) => collect_maximal_non_surface_roots(store, ty, out, visited),
        RecordRowTail::Anonymous(AnonymousRecordRemainder::Unconstrained { key_type }) => {
            collect_maximal_non_surface_roots(store, key_type, out, visited);
        }
        RecordRowTail::Anonymous(AnonymousRecordRemainder::Typed { key_type, value_type }) => {
            collect_maximal_non_surface_roots(store, key_type, out, visited);
            collect_maximal_non_surface_roots(store, value_type, out, visited);
        }
    }
}

fn collect_surface_row_non_surface_roots(
    store: &telos_semantic::types::store::TypeStore,
    row_id: telos_semantic::types::id::SurfaceRowId,
    out: &mut BTreeSet<TypeId>,
    visited: &mut std::collections::HashSet<TypeId>,
) {
    use telos_semantic::types::store::TypeData;

    let row = store.surface_row(row_id);
    for arm_sig in row
        .entries
        .iter()
        .flat_map(|e| e.arms.iter().map(|a| a.signature))
        .chain(row.rest_entries.iter().flat_map(|r| r.arms.iter().map(|a| a.signature)))
    {
        if let TypeData::Callable(callable) = store.get(arm_sig) {
            for param in callable.parameters.iter() {
                collect_maximal_non_surface_roots(store, param.ty, out, visited);
            }
            collect_maximal_non_surface_roots(store, callable.return_type, out, visited);
        } else {
            collect_maximal_non_surface_roots(store, arm_sig, out, visited);
        }
    }
}

fn collect_maximal_non_surface_roots(
    store: &telos_semantic::types::store::TypeStore,
    ty: TypeId,
    out: &mut BTreeSet<TypeId>,
    visited: &mut std::collections::HashSet<TypeId>,
) {
    use telos_semantic::types::store::{AnonymousTupleRemainder, StaticArgument, TypeData};

    if !type_contains_surface(store, ty, &mut std::collections::HashSet::new()) {
        out.insert(ty);
        return;
    }
    if !visited.insert(ty) {
        return;
    }
    match store.get(ty) {
        TypeData::Surface(row_id) | TypeData::RecursiveSurface(row_id) | TypeData::SurfaceRow(row_id) => {
            collect_surface_row_non_surface_roots(store, *row_id, out, visited);
        }
        TypeData::SurfaceSelf(_) => {}
        TypeData::Union(members) => {
            for &member in members.iter() {
                collect_maximal_non_surface_roots(store, member, out, visited);
            }
        }
        TypeData::Applied { origin, arguments } => {
            collect_maximal_non_surface_roots(store, *origin, out, visited);
            for arg in arguments.iter() {
                match arg {
                    StaticArgument::Term(t) => collect_maximal_non_surface_roots(store, *t, out, visited),
                    StaticArgument::RecordRow(row_id) => collect_record_row_non_surface_roots(store, *row_id, out, visited),
                    StaticArgument::Value(val_id) => collect_static_value_non_surface_roots(store, *val_id, out, visited),
                    StaticArgument::DynamicType => {}
                }
            }
        }
        TypeData::ExactCase { enum_type, .. } => collect_maximal_non_surface_roots(store, *enum_type, out, visited),
        TypeData::Tuple(tuple) => {
            for elem in tuple.elements.iter() {
                collect_maximal_non_surface_roots(store, elem.ty, out, visited);
            }
            if let AnonymousTupleRemainder::Typed(rem) = tuple.positional_remainder {
                collect_maximal_non_surface_roots(store, rem, out, visited);
            }
            if let AnonymousTupleRemainder::Typed(rem) = tuple.labeled_remainder {
                collect_maximal_non_surface_roots(store, rem, out, visited);
            }
        }
        TypeData::Pack(pack) => {
            for elem in pack.elements.iter() {
                collect_maximal_non_surface_roots(store, elem.ty, out, visited);
            }
            if let AnonymousTupleRemainder::Typed(rem) = pack.positional_remainder {
                collect_maximal_non_surface_roots(store, rem, out, visited);
            }
            if let AnonymousTupleRemainder::Typed(rem) = pack.labeled_remainder {
                collect_maximal_non_surface_roots(store, rem, out, visited);
            }
        }
        TypeData::Record(row_id) => collect_record_row_non_surface_roots(store, *row_id, out, visited),
        TypeData::Callable(callable) => {
            for param in callable.parameters.iter() {
                collect_maximal_non_surface_roots(store, param.ty, out, visited);
            }
            collect_maximal_non_surface_roots(store, callable.return_type, out, visited);
        }
        _ => {}
    }
}

fn collect_type_test_classification_runtime_roots(
    store: &telos_semantic::types::store::TypeStore,
    classification: &telos_semantic::checker::type_test::TypeTestClassification,
    out: &mut BTreeSet<TypeId>,
) {
    use telos_semantic::checker::type_test::{TypeTestClassification, TypeTestRuntimeEvidence};

    let mut visited = std::collections::HashSet::new();
    match classification {
        TypeTestClassification::Runtime(TypeTestRuntimeEvidence::Reified { target, .. }) => {
            collect_maximal_non_surface_roots(store, *target, out, &mut visited);
        }
        TypeTestClassification::Runtime(TypeTestRuntimeEvidence::Surface { surfaces, .. }) => {
            for &surface_ty in surfaces.iter() {
                collect_maximal_non_surface_roots(store, surface_ty, out, &mut visited);
            }
        }
        TypeTestClassification::Runtime(TypeTestRuntimeEvidence::RuntimeCarrier { bound, .. }) => {
            if telos_semantic::metadata::export::MetadataExporter::is_type_form_exportable(store, *bound) {
                out.insert(*bound);
            }
        }
        TypeTestClassification::ProvenTrue
        | TypeTestClassification::ProvenFalse
        | TypeTestClassification::Runtime(TypeTestRuntimeEvidence::NominalAncestry { .. }) => {}
    }
}

/// Extracts the canonical carrier operation (`asTest`, `admits`, `narrow`), its
/// checked upper bound `B`, and (for `asTest`) its exact `TestOf<B>` result
/// classifier from a checked expression.
pub(crate) fn runtime_test_carrier_types(
    expression: &telos_semantic::checker::analysis::ExpressionAnalysis,
    store: &telos_semantic::types::store::TypeStore,
) -> Option<(telos_semantic::core_surface::RuntimeTestCarrierOperation, TypeId, Option<TypeId>)> {
    use telos_semantic::core_surface::{CoreDeclarationIds, RuntimeTestCarrierOperation, runtime_test_carrier_operation};
    use telos_semantic::types::parameter::TypeParameterOwner;
    use telos_semantic::types::store::{StaticArgument, TypeData};

    let specialization = expression.call_specialization.as_ref()?;
    let (operation, owner) = runtime_test_carrier_operation(&specialization.callable)?;
    let bound = specialization.bindings.iter().find_map(|(parameter, argument)| {
        let data = store.type_parameter(*parameter);
        if data.index == 0 && matches!(&data.owner, TypeParameterOwner::Declaration(decl) if decl == &owner) {
            match *argument {
                StaticArgument::Term(ty) => Some(ty),
                _ => None,
            }
        } else {
            None
        }
    })?;
    let result_carrier = match operation {
        RuntimeTestCarrierOperation::AsTest => {
            let result_ty = expression.knowledge.ty()?;
            let TypeData::Applied { origin, arguments } = store.get(result_ty) else {
                return None;
            };
            let TypeData::Nominal { declaration } = store.get(*origin) else {
                return None;
            };
            if !CoreDeclarationIds::default().is_option(declaration) {
                return None;
            }
            let [StaticArgument::Term(inner)] = arguments.as_ref() else {
                return None;
            };
            if telos_semantic::types::classifier::exact_test_of_bound(store, *inner) != Some(bound) {
                return None;
            }
            Some(*inner)
        }
        RuntimeTestCarrierOperation::Admits | RuntimeTestCarrierOperation::Narrow => None,
    };
    Some((operation, bound, result_carrier))
}

pub(super) fn collect_runtime_test_carrier_roots(
    store: &telos_semantic::types::store::TypeStore,
    expression: &telos_semantic::checker::analysis::ExpressionAnalysis,
    out: &mut BTreeSet<TypeId>,
) {
    if let Some(form) = reifiable_type_form_root(store, expression)
        && telos_semantic::metadata::export::MetadataExporter::is_type_form_exportable(store, form)
    {
        out.insert(form);
    }
    let Some((_, bound, result_carrier)) = runtime_test_carrier_types(expression, store) else {
        return;
    };
    if telos_semantic::metadata::export::MetadataExporter::is_type_form_exportable(store, bound) {
        out.insert(bound);
    }
    if let Some(carrier) = result_carrier
        && telos_semantic::metadata::export::MetadataExporter::is_type_form_exportable(store, carrier)
    {
        out.insert(carrier);
    }
}

pub(super) fn collect_type_test_runtime_roots(
    store: &telos_semantic::types::store::TypeStore,
    test: &telos_semantic::checker::type_test::TypeTestAnalysis,
) -> BTreeSet<TypeId> {
    let mut out = BTreeSet::new();
    collect_type_test_classification_runtime_roots(store, &test.classification, &mut out);
    out
}

/// Checked rejection targets and selected implementation bindings used by existential packs.
pub(super) fn collect_checked_existential_roots<'a>(
    analysis: &'a telos_semantic::checker::CallableAnalysis,
    snapshot: &'a SemanticSnapshot,
    callable: &'a CallableId,
) -> impl Iterator<Item = (SourceRange, TypeId)> + 'a {
    use telos_semantic::checker::existential_coercion::ExistentialCoercionKind;
    analysis.existential_coercions.iter().flat_map(move |(range, coercion)| {
        let mut roots = BTreeSet::new();
        match coercion.kind {
            ExistentialCoercionKind::Checked => {
                roots.insert(coercion.target_type);
            }
            ExistentialCoercionKind::Pack => {
                if let TypeData::Existential { trait_ref, .. } = snapshot.store.get(coercion.target_type)
                    && let Some(views) = existential_view_trait_refs(trait_ref, snapshot)
                {
                    let subjects: &[TypeId] = match snapshot.store.get(coercion.subject_type) {
                        TypeData::Union(members) => members,
                        _ => std::slice::from_ref(&coercion.subject_type),
                    };
                    for &subject in subjects {
                        for view in &views {
                            let Some(exact) = snapshot.conformance_evidence_for(subject, view) else {
                                continue;
                            };
                            // Use the same proof census for metadata dependencies and
                            // executable roots. Open subjects forward their caller slots.
                            let caller = super::compile::callable_generic_evidence(snapshot, callable).ok();
                            let Some(proof) = snapshot.checked_implementation_evidence(&exact, caller.as_ref()) else {
                                continue;
                            };
                            visit_attribute_conformance_bindings(&proof, &mut |_, ty| {
                                roots.insert(ty);
                            });
                            if let Some(prerequisites) = &exact.trait_header_conformance_proofs {
                                for prerequisite in prerequisites.values() {
                                    visit_attribute_conformance_bindings(prerequisite, &mut |_, ty| {
                                        roots.insert(ty);
                                    });
                                }
                            }
                        }
                    }
                }
            }
            ExistentialCoercionKind::Upcast => {}
        }
        roots.into_iter().map(move |ty| (*range, ty))
    })
}

/// Collect applied product and type-test targets recursively, including nested observations.
pub(super) fn collect_product_pattern_type_roots<R, S, K>(
    store: &telos_semantic::types::store::TypeStore,
    pattern: &telos_semantic::match_semantics::PatternResolution<R, S, K>,
    out: &mut BTreeSet<TypeId>,
) {
    use telos_semantic::match_semantics::PatternResolution as P;
    let mut visit = |child: &P<R, S, K>| collect_product_pattern_type_roots(store, child, out);
    match pattern {
        P::TypeTest(pattern) => {
            if let Ok(classification) = &pattern.classification {
                collect_type_test_classification_runtime_roots(store, classification, out);
            }
        }
        P::Product(product) => {
            if product.blocked.is_none() && matches!(store.get(product.ty), telos_semantic::types::store::TypeData::Applied { .. }) {
                out.insert(product.ty);
            }
            for field in &product.fields {
                collect_product_pattern_type_roots(store, &field.child, out);
            }
        }
        P::Variant(variant) => {
            for candidate in &variant.candidates {
                for field in &candidate.fields {
                    visit(&field.child);
                }
            }
        }
        P::Or(or) => {
            for alt in &or.alternatives {
                visit(&alt.pattern);
            }
        }
        P::Tuple(tuple) => {
            for entry in &tuple.positional {
                visit(&entry.child);
            }
            if let Some(telos_semantic::match_semantics::TupleRestResolution::Capture { pattern, .. }) = &tuple.positional_rest {
                visit(pattern);
            }
            for entry in &tuple.labeled {
                visit(&entry.child);
            }
            if let Some(telos_semantic::match_semantics::TupleRestResolution::Capture { pattern, .. }) = &tuple.labeled_rest {
                visit(pattern);
            }
            if let Some(telos_semantic::match_semantics::TupleRestResolution::Capture { pattern, .. }) = &tuple.complete_rest {
                visit(pattern);
            }
        }
        P::Sequence(seq) => {
            for child in &seq.prefix {
                visit(child);
            }
            if let Some(telos_semantic::match_semantics::SequenceRestResolution::Capture { pattern, .. }) = &seq.rest {
                visit(pattern);
            }
        }
        P::Record(rec) => {
            for entry in &rec.fields {
                visit(&entry.child);
            }
            if let Some(telos_semantic::match_semantics::RecordRestResolution::Capture { pattern, .. }) = &rec.rest {
                visit(pattern);
            }
        }
        P::Map(map) => {
            for entry in &map.entries {
                visit(&entry.child);
            }
        }
        P::Wildcard | P::Literal(_) | P::Range(_) | P::Selector(_) | P::SelectorPattern(_) | P::Binding { .. } => {}
    }
}

fn flatten_surface_union_members(store: &telos_semantic::types::store::TypeStore, ty: TypeId, out: &mut Vec<TypeId>) {
    use telos_semantic::types::store::TypeData;

    if let TypeData::Union(members) = store.get(ty) {
        for &m in members.iter() {
            flatten_surface_union_members(store, m, out);
        }
    } else {
        out.push(ty);
    }
}

fn push_surface_member(
    store: &telos_semantic::types::store::TypeStore,
    runtime_types: &BTreeMap<TypeId, RuntimeTypeRef>,
    member: TypeId,
    reified: &mut Vec<RuntimeTypeRecipe>,
    surfaces: &mut Vec<crate::typing::membership::SurfaceRowSpec>,
    terms: &mut Vec<crate::typing::membership::SurfaceTypeTerm>,
) -> Result<(), ProjectionError> {
    use telos_semantic::types::store::TypeData;

    if !type_contains_surface(store, member, &mut std::collections::HashSet::new()) {
        let ty = runtime_types
            .get(&member)
            .copied()
            .ok_or_else(|| ProjectionError::DataTypeMetadata(format!("missing reified union member {}", store.format_type(member))))?;
        reified.push(RuntimeTypeRecipe::Template(ty));
    } else if matches!(store.get(member), TypeData::Surface(_) | TypeData::RecursiveSurface(_)) {
        surfaces.push(project_surface_row_spec(store, runtime_types, member)?);
    } else {
        terms.push(project_surface_type_term(store, runtime_types, member)?);
    }
    Ok(())
}

fn project_type_test_operation(
    classification: &telos_semantic::checker::type_test::TypeTestClassification,
    store: &telos_semantic::types::store::TypeStore,
    runtime_types: &BTreeMap<TypeId, RuntimeTypeRef>,
) -> Result<TypeTestLoweringOperation, ProjectionError> {
    use telos_semantic::checker::type_test::{TypeTestClassification, TypeTestRuntimeEvidence};

    Ok(match classification {
        TypeTestClassification::ProvenTrue => TypeTestLoweringOperation::Constant(true),
        TypeTestClassification::ProvenFalse => TypeTestLoweringOperation::Constant(false),
        TypeTestClassification::Runtime(TypeTestRuntimeEvidence::Reified { target, viewer }) => {
            if !type_contains_surface(store, *target, &mut std::collections::HashSet::new()) {
                let ty = runtime_types
                    .get(target)
                    .copied()
                    .ok_or_else(|| ProjectionError::DataTypeMetadata(format!("missing reified type-test target {}", store.format_type(*target))))?;
                TypeTestLoweringOperation::Reified(Arc::new(crate::typing::membership::ReifiedTypeTestSpec {
                    target: RuntimeTypeRecipe::Template(ty),
                    viewer: viewer.clone(),
                }))
            } else {
                let mut flat = Vec::new();
                flatten_surface_union_members(store, *target, &mut flat);
                let mut reified = Vec::new();
                let mut surfaces = Vec::new();
                let mut terms = Vec::new();
                for member in flat {
                    push_surface_member(store, runtime_types, member, &mut reified, &mut surfaces, &mut terms)?;
                }
                TypeTestLoweringOperation::Surface(Arc::new(crate::typing::membership::SurfaceTestSpec {
                    classes: Box::new([]),
                    reified: reified.into_boxed_slice(),
                    surfaces: surfaces.into_boxed_slice(),
                    terms: terms.into_boxed_slice(),
                    viewer: viewer.clone(),
                }))
            }
        }
        TypeTestClassification::Runtime(TypeTestRuntimeEvidence::NominalAncestry { classes }) => {
            TypeTestLoweringOperation::NominalAncestry { classes: classes.clone() }
        }
        TypeTestClassification::Runtime(TypeTestRuntimeEvidence::Surface { classes, surfaces, viewer }) => {
            let classes = classes.iter().map(telos_semantic::metadata::stable_identity::to_stable_declaration).collect();
            let mut reified = Vec::new();
            let mut projected_surfaces = Vec::new();
            let mut terms = Vec::new();
            for &member in surfaces.iter() {
                push_surface_member(store, runtime_types, member, &mut reified, &mut projected_surfaces, &mut terms)?;
            }
            TypeTestLoweringOperation::Surface(Arc::new(crate::typing::membership::SurfaceTestSpec {
                classes,
                reified: reified.into_boxed_slice(),
                surfaces: projected_surfaces.into_boxed_slice(),
                terms: terms.into_boxed_slice(),
                viewer: viewer.clone(),
            }))
        }
        TypeTestClassification::Runtime(TypeTestRuntimeEvidence::RuntimeCarrier { bound, viewer, .. }) => {
            let ty = runtime_types
                .get(bound)
                .copied()
                .ok_or_else(|| ProjectionError::DataTypeMetadata(format!("missing runtime-carrier bound {}", store.format_type(*bound))))?;
            TypeTestLoweringOperation::RuntimeCarrier(Arc::new(crate::typing::membership::RuntimeTestCarrierSpec {
                bound: runtime_type_recipe_for(store, *bound, ty),
                result_carrier: None,
                viewer: viewer.clone(),
            }))
        }
    })
}

fn project_type_test(
    test: &telos_semantic::checker::type_test::TypeTestAnalysis,
    store: &telos_semantic::types::store::TypeStore,
    runtime_types: &BTreeMap<TypeId, RuntimeTypeRef>,
) -> Result<TypeTestLoweringSpec, ProjectionError> {
    let operation = project_type_test_operation(&test.classification, store, runtime_types)?;
    Ok(TypeTestLoweringSpec {
        negated: test.negated,
        operation,
    })
}

fn project_surface_row_spec(
    store: &telos_semantic::types::store::TypeStore,
    runtime_types: &BTreeMap<TypeId, RuntimeTypeRef>,
    ty: TypeId,
) -> Result<crate::typing::membership::SurfaceRowSpec, ProjectionError> {
    use telos_semantic::types::row::SurfaceRowTail;
    use telos_semantic::types::store::TypeData;

    let (is_recursive, row_id) = match store.get(ty) {
        TypeData::Surface(row_id) => (false, *row_id),
        TypeData::RecursiveSurface(row_id) => (true, *row_id),
        _ => {
            return Err(ProjectionError::DataTypeMetadata(format!(
                "expected structural surface row, got {}",
                store.format_type(ty)
            )));
        }
    };
    let row = store.surface_row(row_id);
    if !matches!(row.tail, SurfaceRowTail::Closed | SurfaceRowTail::Open) {
        return Err(ProjectionError::DataTypeMetadata(format!(
            "surface row tail in {} is not ground for type test",
            store.format_type(ty)
        )));
    }
    let mut entries = Vec::with_capacity(row.entries.len());
    for entry in row.entries.iter() {
        let mut arms = Vec::with_capacity(entry.arms.len());
        for arm in entry.arms.iter() {
            arms.push(project_surface_arm_spec(store, runtime_types, arm.is_final, arm.routable, arm.signature)?);
        }
        entries.push(crate::typing::membership::SurfaceEntrySpec {
            selector: entry.selector.encode().into_boxed_str(),
            optional: entry.optional,
            arms: arms.into_boxed_slice(),
        });
    }
    let mut rest_entries = Vec::with_capacity(row.rest_entries.len());
    for rest in row.rest_entries.iter() {
        let mut arms = Vec::with_capacity(rest.arms.len());
        for arm in rest.arms.iter() {
            arms.push(project_surface_arm_spec(store, runtime_types, arm.is_final, arm.routable, arm.signature)?);
        }
        rest_entries.push(crate::typing::membership::SurfaceRestEntrySpec {
            domain: rest.domain.clone(),
            optional: rest.optional,
            arms: arms.into_boxed_slice(),
        });
    }
    Ok(crate::typing::membership::SurfaceRowSpec {
        is_recursive,
        entries: entries.into_boxed_slice(),
        rest_entries: rest_entries.into_boxed_slice(),
        closed: row.tail == SurfaceRowTail::Closed,
    })
}

fn project_surface_rest_mode(rest: telos_ast::ast::RestMode) -> crate::typing::membership::SurfaceRestMode {
    use telos_ast::ast::RestMode;
    match rest {
        RestMode::None => crate::typing::membership::SurfaceRestMode::None,
        RestMode::Positional => crate::typing::membership::SurfaceRestMode::Positional,
        RestMode::Labeled => crate::typing::membership::SurfaceRestMode::Labeled,
        RestMode::Complete => crate::typing::membership::SurfaceRestMode::Complete,
    }
}

fn project_surface_arm_spec(
    store: &telos_semantic::types::store::TypeStore,
    runtime_types: &BTreeMap<TypeId, RuntimeTypeRef>,
    is_final: bool,
    routable: bool,
    sig_ty: TypeId,
) -> Result<crate::typing::membership::SurfaceArmSpec, ProjectionError> {
    use telos_semantic::types::store::TypeData;

    match store.get(sig_ty) {
        TypeData::Callable(callable) => {
            let mut parameters = Vec::with_capacity(callable.parameters.len());
            for param in callable.parameters.iter() {
                parameters.push(crate::typing::membership::SurfaceParamSpec {
                    label: param.label.clone(),
                    rest: project_surface_rest_mode(param.rest),
                    rest_value: param.rest_value,
                    ty: project_surface_type_term(store, runtime_types, param.ty)?,
                });
            }
            Ok(crate::typing::membership::SurfaceArmSpec {
                is_final,
                routable,
                parameters: parameters.into_boxed_slice(),
                return_type: project_surface_type_term(store, runtime_types, callable.return_type)?,
            })
        }
        _ => Err(ProjectionError::DataTypeMetadata(format!(
            "surface arm signature {} is not a callable type",
            store.format_type(sig_ty)
        ))),
    }
}

fn project_surface_tuple_remainder(
    store: &telos_semantic::types::store::TypeStore,
    runtime_types: &BTreeMap<TypeId, RuntimeTypeRef>,
    remainder: telos_semantic::types::store::AnonymousTupleRemainder,
) -> Result<crate::typing::membership::SurfaceTupleRemainderSpec, ProjectionError> {
    use telos_semantic::types::store::AnonymousTupleRemainder;

    match remainder {
        AnonymousTupleRemainder::None => Ok(crate::typing::membership::SurfaceTupleRemainderSpec::None),
        AnonymousTupleRemainder::Unconstrained => Ok(crate::typing::membership::SurfaceTupleRemainderSpec::Unconstrained),
        AnonymousTupleRemainder::Typed(ty) => Ok(crate::typing::membership::SurfaceTupleRemainderSpec::Typed(Box::new(
            project_surface_type_term(store, runtime_types, ty)?,
        ))),
    }
}

fn project_surface_record_spec(
    store: &telos_semantic::types::store::TypeStore,
    runtime_types: &BTreeMap<TypeId, RuntimeTypeRef>,
    row_id: telos_semantic::types::id::RecordRowId,
) -> Result<crate::typing::membership::SurfaceRecordSpec, ProjectionError> {
    use telos_semantic::types::row::{AnonymousRecordRemainder, RecordRowTail};

    let row = store.record_row(row_id);
    let mut fields = Vec::with_capacity(row.fields.len());
    for field in row.fields.iter() {
        fields.push(crate::typing::membership::SurfaceRecordFieldSpec {
            key: field.key.clone(),
            ty: project_surface_type_term(store, runtime_types, field.ty)?,
            optional: field.presence.is_optional(),
        });
    }
    let tail = match row.tail {
        RecordRowTail::Closed => crate::typing::membership::SurfaceRecordTailSpec::Closed,
        RecordRowTail::Anonymous(AnonymousRecordRemainder::Unconstrained { key_type }) => {
            crate::typing::membership::SurfaceRecordTailSpec::AnonymousUnconstrained {
                key_type: Box::new(project_surface_type_term(store, runtime_types, key_type)?),
            }
        }
        RecordRowTail::Anonymous(AnonymousRecordRemainder::Typed { key_type, value_type }) => {
            crate::typing::membership::SurfaceRecordTailSpec::AnonymousTyped {
                key_type: Box::new(project_surface_type_term(store, runtime_types, key_type)?),
                value_type: Box::new(project_surface_type_term(store, runtime_types, value_type)?),
            }
        }
        RecordRowTail::Parameter(_) | RecordRowTail::Projection(_) => {
            return Err(ProjectionError::DataTypeMetadata("surface record row tail is not ground for type test".into()));
        }
    };
    Ok(crate::typing::membership::SurfaceRecordSpec {
        fields: fields.into_boxed_slice(),
        tail,
    })
}

fn project_surface_static_value(
    store: &telos_semantic::types::store::TypeStore,
    runtime_types: &BTreeMap<TypeId, RuntimeTypeRef>,
    val_id: telos_semantic::static_value::StaticValueId,
) -> Result<crate::typing::membership::SurfaceStaticValueSpec, ProjectionError> {
    use crate::typing::membership::SurfaceStaticValueSpec;
    use telos_semantic::metadata::stable_identity::{to_stable_declaration, to_stable_variant};
    use telos_semantic::static_value::{StaticValueData, StaticValueRef};

    let values = store.values();
    let data = values
        .get(StaticValueRef::new(values.id(), val_id))
        .map_err(|e| ProjectionError::DataTypeMetadata(e.to_string()))?;
    match data {
        StaticValueData::Unit => Ok(SurfaceStaticValueSpec::Unit),
        StaticValueData::Bool(b) => Ok(SurfaceStaticValueSpec::Bool(*b)),
        StaticValueData::Char(c) => Ok(SurfaceStaticValueSpec::Char(*c)),
        StaticValueData::Int(i) => Ok(SurfaceStaticValueSpec::Int(i.clone())),
        StaticValueData::Float(f) => Ok(SurfaceStaticValueSpec::FloatBits(f.bits())),
        StaticValueData::Range(_) => Err(ProjectionError::DataTypeMetadata("native Range surface value is not admitted".into())),
        StaticValueData::String(sid) => Ok(SurfaceStaticValueSpec::String(
            values
                .get_string(*sid)
                .ok_or_else(|| ProjectionError::DataTypeMetadata("missing static string value".into()))?
                .into(),
        )),
        StaticValueData::Symbol(sid) => Ok(SurfaceStaticValueSpec::Symbol(
            values
                .get_symbol(*sid)
                .ok_or_else(|| ProjectionError::DataTypeMetadata("missing static symbol value".into()))?
                .into(),
        )),
        StaticValueData::SelectorPattern(pattern) => Ok(SurfaceStaticValueSpec::SelectorPattern(pattern.encode().into())),
        StaticValueData::Type(ty) | StaticValueData::TestCarrier(ty) => {
            Ok(SurfaceStaticValueSpec::Type(Box::new(project_surface_type_term(store, runtime_types, *ty)?)))
        }
        StaticValueData::Tuple(tid) => {
            let elems = values.get_tuple(*tid).map_err(|e| ProjectionError::DataTypeMetadata(e.to_string()))?;
            let projected = elems
                .iter()
                .map(|e| project_surface_static_value(store, runtime_types, e.value_id()))
                .collect::<Result<Box<[_]>, _>>()?;
            Ok(SurfaceStaticValueSpec::Tuple(projected))
        }
        StaticValueData::Sequence(sid) => {
            let seq = values.get_sequence(*sid).map_err(|e| ProjectionError::DataTypeMetadata(e.to_string()))?;
            let result_type = Box::new(project_surface_type_term(store, runtime_types, seq.result_type)?);
            let elements = seq
                .elements
                .iter()
                .map(|e| project_surface_static_value(store, runtime_types, e.value_id()))
                .collect::<Result<Box<[_]>, _>>()?;
            Ok(SurfaceStaticValueSpec::Sequence { result_type, elements })
        }
        StaticValueData::Record(rid) => {
            let rec = values.get_record(*rid).map_err(|e| ProjectionError::DataTypeMetadata(e.to_string()))?;
            let fields = rec
                .iter()
                .map(|f| Ok((f.key.clone(), project_surface_static_value(store, runtime_types, f.value.value_id())?)))
                .collect::<Result<Box<[_]>, ProjectionError>>()?;
            Ok(SurfaceStaticValueSpec::Record(fields))
        }
        StaticValueData::Data(did) => {
            let d = values.get_data(*did).map_err(|e| ProjectionError::DataTypeMetadata(e.to_string()))?;
            let result_type = Box::new(project_surface_type_term(store, runtime_types, d.result_type)?);
            let components = d
                .components
                .iter()
                .map(|(comp, val)| Ok((comp.index, project_surface_static_value(store, runtime_types, val.value_id())?)))
                .collect::<Result<Box<[_]>, ProjectionError>>()?;
            Ok(SurfaceStaticValueSpec::Data {
                declaration: to_stable_declaration(&d.owner),
                result_type,
                components,
            })
        }
        StaticValueData::Variant(vid) => {
            let v = values.get_variant(*vid).map_err(|e| ProjectionError::DataTypeMetadata(e.to_string()))?;
            let result_type = Box::new(project_surface_type_term(store, runtime_types, v.result_type)?);
            let fields = v
                .fields
                .iter()
                .map(|(field, val)| Ok((field.index, project_surface_static_value(store, runtime_types, val.value_id())?)))
                .collect::<Result<Box<[_]>, ProjectionError>>()?;
            Ok(SurfaceStaticValueSpec::Variant {
                variant: to_stable_variant(&v.variant),
                result_type,
                fields,
            })
        }
        StaticValueData::Pack(pid) => {
            let pos = values.pack_positionals(*pid).map_err(|e| ProjectionError::DataTypeMetadata(e.to_string()))?;
            let lab = values.pack_labeled(*pid).map_err(|e| ProjectionError::DataTypeMetadata(e.to_string()))?;
            let positionals = pos
                .iter()
                .map(|e| project_surface_static_value(store, runtime_types, e.value_id()))
                .collect::<Result<Box<[_]>, _>>()?;
            let labeled = lab
                .iter()
                .map(|(sym, val)| {
                    let name: Box<str> = values
                        .get_symbol(*sym)
                        .ok_or_else(|| ProjectionError::DataTypeMetadata("missing pack label symbol".into()))?
                        .into();
                    Ok((name, project_surface_static_value(store, runtime_types, val.value_id())?))
                })
                .collect::<Result<Box<[_]>, ProjectionError>>()?;
            Ok(SurfaceStaticValueSpec::Pack { positionals, labeled })
        }
        StaticValueData::BoundFamily(_) => Err(ProjectionError::DataTypeMetadata(
            "identity-bearing static Family cannot be projected as a structural surface value".into(),
        )),
        StaticValueData::LayoutSlot(_) => Err(ProjectionError::DataTypeMetadata(
            "layout slot handle cannot be projected as surface value".into(),
        )),
    }
}

fn project_surface_type_term(
    store: &telos_semantic::types::store::TypeStore,
    runtime_types: &BTreeMap<TypeId, RuntimeTypeRef>,
    ty: TypeId,
) -> Result<crate::typing::membership::SurfaceTypeTerm, ProjectionError> {
    use crate::typing::membership::{SurfaceParamSpec, SurfaceStaticArgument, SurfaceTupleElementSpec, SurfaceTypeTerm};
    use telos_semantic::types::store::{StaticArgument, TypeData};

    if !type_contains_surface(store, ty, &mut std::collections::HashSet::new()) {
        let reified = runtime_types
            .get(&ty)
            .copied()
            .ok_or_else(|| ProjectionError::DataTypeMetadata(format!("missing reified type-test subterm {}", store.format_type(ty))))?;
        return Ok(SurfaceTypeTerm::Reified(RuntimeTypeRecipe::Template(reified)));
    }

    match store.get(ty) {
        TypeData::Surface(_) | TypeData::RecursiveSurface(_) => Ok(SurfaceTypeTerm::Surface(project_surface_row_spec(store, runtime_types, ty)?)),
        TypeData::SurfaceSelf(depth) => Ok(SurfaceTypeTerm::RecursiveSelf(*depth)),
        TypeData::Union(members) => {
            let projected = members
                .iter()
                .map(|&m| project_surface_type_term(store, runtime_types, m))
                .collect::<Result<Box<[_]>, _>>()?;
            Ok(SurfaceTypeTerm::Union(projected))
        }
        TypeData::Applied { origin, arguments } => {
            let origin = Box::new(project_surface_type_term(store, runtime_types, *origin)?);
            let mut projected_args = Vec::with_capacity(arguments.len());
            for arg in arguments.iter() {
                match arg {
                    StaticArgument::Term(t) => {
                        projected_args.push(SurfaceStaticArgument::Term(project_surface_type_term(store, runtime_types, *t)?));
                    }
                    StaticArgument::RecordRow(row_id) => {
                        projected_args.push(SurfaceStaticArgument::RecordRow(project_surface_record_spec(store, runtime_types, *row_id)?));
                    }
                    StaticArgument::Value(val_id) => {
                        projected_args.push(SurfaceStaticArgument::Value(project_surface_static_value(store, runtime_types, *val_id)?));
                    }
                    StaticArgument::DynamicType => {
                        return Err(ProjectionError::DataTypeMetadata(
                            "erased Dynamic type argument is not supported in type-test term".into(),
                        ));
                    }
                }
            }
            Ok(SurfaceTypeTerm::Applied {
                origin,
                arguments: projected_args.into_boxed_slice(),
            })
        }
        TypeData::ExactCase { variant, enum_type } => {
            let variant_id = store.variant_identity(*variant);
            Ok(SurfaceTypeTerm::ExactCase {
                declaration: telos_semantic::metadata::stable_identity::to_stable_declaration(&variant_id.owner),
                selector: variant_id.selector.encode().into_boxed_str(),
                enum_type: Box::new(project_surface_type_term(store, runtime_types, *enum_type)?),
            })
        }
        TypeData::Tuple(tuple) => {
            let elements = tuple
                .elements
                .iter()
                .map(|elem| {
                    Ok(SurfaceTupleElementSpec {
                        label: elem.label.clone(),
                        ty: project_surface_type_term(store, runtime_types, elem.ty)?,
                    })
                })
                .collect::<Result<Box<[_]>, ProjectionError>>()?;
            let positional_remainder = project_surface_tuple_remainder(store, runtime_types, tuple.positional_remainder)?;
            let labeled_remainder = project_surface_tuple_remainder(store, runtime_types, tuple.labeled_remainder)?;
            Ok(SurfaceTypeTerm::Tuple {
                elements,
                positional_remainder,
                labeled_remainder,
            })
        }
        TypeData::Pack(pack) => {
            let elements = pack
                .elements
                .iter()
                .map(|elem| {
                    Ok(SurfaceTupleElementSpec {
                        label: elem.label.clone(),
                        ty: project_surface_type_term(store, runtime_types, elem.ty)?,
                    })
                })
                .collect::<Result<Box<[_]>, ProjectionError>>()?;
            let positional_remainder = project_surface_tuple_remainder(store, runtime_types, pack.positional_remainder)?;
            let labeled_remainder = project_surface_tuple_remainder(store, runtime_types, pack.labeled_remainder)?;
            Ok(SurfaceTypeTerm::Pack {
                elements,
                positional_remainder,
                labeled_remainder,
            })
        }
        TypeData::Record(row_id) => Ok(SurfaceTypeTerm::Record(project_surface_record_spec(store, runtime_types, *row_id)?)),
        TypeData::Callable(c) => {
            let parameters = c
                .parameters
                .iter()
                .map(|param| {
                    Ok(SurfaceParamSpec {
                        label: param.label.clone(),
                        rest: project_surface_rest_mode(param.rest),
                        rest_value: param.rest_value,
                        ty: project_surface_type_term(store, runtime_types, param.ty)?,
                    })
                })
                .collect::<Result<Box<[_]>, ProjectionError>>()?;
            let return_type = Box::new(project_surface_type_term(store, runtime_types, c.return_type)?);
            Ok(SurfaceTypeTerm::Callable { parameters, return_type })
        }
        _ => Err(ProjectionError::DataTypeMetadata(format!(
            "unsupported surface-bearing type-test term {}",
            store.format_type(ty)
        ))),
    }
}

fn packed_self_constraint(constraint: &telos_semantic::types::parameter::GenericConstraint, snapshot: &SemanticSnapshot) -> bool {
    use telos_semantic::types::parameter::{GenericConstraint, TypeTerm};
    match constraint {
        GenericConstraint::Conforms {
            subject: TypeTerm::SelfType(_),
            ..
        } => true,
        GenericConstraint::Conforms {
            subject: TypeTerm::Canonical(ty),
            ..
        } => matches!(snapshot.store.get(*ty), TypeData::SelfType(_)),
        _ => false,
    }
}

/// Keep one-hop Self prerequisites behind the selected trait's own
/// requirements. These are private coordinates of that witness, never
/// extra public views on the existential.
pub(crate) fn packed_header_plan(
    snapshot: &SemanticSnapshot,
    store: &mut telos_semantic::types::store::TypeStore,
    subject: TypeId,
    view: &telos_semantic::traits::TraitRef,
    caller: &telos_semantic::generic_evidence::GenericEvidenceEnvironment,
    evidence: Option<telos_semantic::generic_evidence::GenericConformanceEvidence>,
) -> Result<Option<telos_semantic::generic_evidence::HeaderWitnessEntryPlan>, ProjectionError> {
    use telos_semantic::generic_evidence::{GenericConformanceKey, GenericEvidenceEnvironment};
    use telos_semantic::types::parameter::{GenericConstraint, TypeParameterOwner, TypeTerm};
    let Some(signature) = snapshot.trait_surfaces.get(&view.declaration).and_then(|s| s.generic_signature.as_ref()) else {
        return Ok(None);
    };
    if !signature.constraints.iter().any(|constraint| packed_self_constraint(constraint, snapshot)) {
        return Ok(None);
    }
    let subject = TypeTerm::Canonical(subject);
    let key = GenericConformanceKey::new(subject.clone(), view.clone());
    let layout = GenericEvidenceEnvironment::try_from_constraints(
        &[GenericConstraint::Conforms {
            subject,
            trait_ref: view.clone(),
        }],
        TypeParameterOwner::Declaration(view.declaration.clone()),
        &snapshot.trait_surfaces,
    )
    .map_err(|error| ProjectionError::GenericEvidenceLayout(format!("packed header layout: {error:?}")))?;
    let sources = evidence.map(|proof| (key, proof)).into_iter().collect();
    layout
        .plan_header_witness_entry_with_source_evidence(
            caller,
            &Default::default(),
            &sources,
            snapshot,
            store,
            &mut super::compile::package_semantic_query_budget(),
            &telos_semantic::types::outcome::CancellationToken::new(),
        )
        .map(Some)
        .map_err(|error| ProjectionError::GenericEvidenceLayout(format!("packed header witness: {error:?}")))
}

pub(crate) fn packed_header_requirement(
    snapshot: &SemanticSnapshot,
    view: &telos_semantic::traits::TraitRef,
    constraint_index: usize,
    requirement: &telos_semantic::traits::TraitRequirementId,
) -> Result<ExistentialRequirementInvocationSpec, ProjectionError> {
    use telos_semantic::generic_evidence::GenericEvidenceEnvironment;
    use telos_semantic::types::parameter::GenericConstraint;
    let missing = || ProjectionError::MissingTraitRequirementSlot(requirement.clone());
    let surface = snapshot.trait_surfaces.get(&view.declaration).ok_or_else(missing)?;
    let signature = surface.generic_signature.as_ref().ok_or_else(missing)?;
    let Some(GenericConstraint::Conforms { trait_ref, .. }) = signature.constraints.get(constraint_index).filter(|c| packed_self_constraint(c, snapshot))
    else {
        return Err(missing());
    };
    let mut spec = packed_requirement(snapshot, trait_ref, requirement)?;
    let layout = GenericEvidenceEnvironment::try_for_trait_default(surface, &snapshot.store, &snapshot.trait_surfaces)
        .map_err(|error| ProjectionError::GenericEvidenceLayout(format!("packed view layout: {error:?}")))?;
    let headers = layout
        .plan_header_witness_layout(
            &mut snapshot.store.as_ref().clone(),
            &snapshot.trait_surfaces,
            &mut super::compile::package_semantic_query_budget(),
            &telos_semantic::types::outcome::CancellationToken::new(),
        )
        .map_err(|error| ProjectionError::GenericEvidenceLayout(format!("packed view suffix: {error:?}")))?;
    let ordinal = headers
        .slots()
        .iter()
        .position(|(coordinate, _)| {
            coordinate.header.source.trait_ref.declaration == view.declaration
                && coordinate.header.constraint_index == constraint_index
                && coordinate.requirement == *requirement
        })
        .ok_or_else(missing)?;
    spec.trait_ref = view.clone();
    spec.view_hint = 0;
    let index = surface.requirement_layout.ordered_requirements().len() + ordinal;
    spec.slot = u16::try_from(index).map_err(|_| ProjectionError::SlotOverflow(index))?;
    Ok(spec)
}

fn project_existential_evidence_for_subject(
    subj_ty: TypeId,
    all_views: &[telos_semantic::traits::TraitRef],
    caller_callable: &CallableId,
    caller_evidence: &telos_semantic::generic_evidence::GenericEvidenceEnvironment,
    snapshot: &SemanticSnapshot,
    projects: &telos_modules::ProjectUniverse,
    runtime_type_roots: &BTreeMap<TypeId, RuntimeTypeRef>,
) -> Result<ExistentialEvidenceRecipe, ProjectionError> {
    let mut views = Vec::with_capacity(all_views.len());
    for view_trait_ref in all_views {
        let view_surface = snapshot
            .trait_surfaces
            .get(&view_trait_ref.declaration)
            .ok_or_else(|| ProjectionError::GenericEvidenceLayout(format!("missing trait surface for {:?}", view_trait_ref.declaration)))?;
        let max_slot = view_surface.requirement_layout.ordered_requirements().len();
        let mut slots: Vec<Option<crate::typing::RuntimeConformanceSlotRecipe>> = vec![None; max_slot];

        let exact = snapshot.conformance_evidence_for(subj_ty, view_trait_ref);
        if view_surface.generic_signature.as_ref().is_some_and(|sig| !sig.constraints.is_empty())
            && let Some(plan) = packed_header_plan(
                snapshot,
                &mut snapshot.store.as_ref().clone(),
                // A case keeps its exact payload, while an implementation
                // on its enclosing sum owns the checked header contract.
                exact.as_ref().map_or(subj_ty, |proof| proof.exact_target),
                view_trait_ref,
                caller_evidence,
                exact.clone().map(telos_semantic::generic_evidence::GenericConformanceEvidence::Exact),
            )?
        {
            use telos_semantic::generic_evidence::{GenericConformanceEvidence, GenericEvidenceSlotKey, HeaderWitnessEntrySource};
            for entry in plan.entries() {
                let prerequisite = match &entry.source {
                    HeaderWitnessEntrySource::Forwarded { caller_slot, .. } => {
                        slots.push(Some(crate::typing::RuntimeConformanceSlotRecipe::Forwarded(*caller_slot)));
                        continue;
                    }
                    HeaderWitnessEntrySource::Exact(proof) => GenericConformanceEvidence::Exact(proof.prerequisite.clone()),
                    HeaderWitnessEntrySource::Evidenced(proof) => proof.prerequisite.clone(),
                    HeaderWitnessEntrySource::Packed { .. } => return Err(ProjectionError::GenericEvidenceLayout("cannot nest a packed witness".into())),
                };
                let key = GenericEvidenceSlotKey::new(prerequisite.key(), entry.coordinate.requirement.clone());
                let bindings = conformance_type_bindings(&prerequisite, snapshot, projects, runtime_type_roots)?;
                let recipe =
                    super::compile::project_checked_conformance_slot(snapshot, caller_callable, caller_evidence, &prerequisite, &key, &|parameter, ty| {
                        bindings.get(&(parameter, ty)).cloned()
                    })
                    .map_err(|error| ProjectionError::GenericEvidenceLayout(format!("packed prerequisite: {error}")))?;
                slots.push(Some(recipe));
            }
        }
        if let Some(evidence) = exact {
            use telos_semantic::generic_evidence::GenericEvidenceSlotKey;
            use telos_semantic::impls::RequirementSelectionTemplate;
            let implementation = snapshot.checked_implementation_evidence(&evidence, Some(caller_evidence)).ok_or_else(|| {
                ProjectionError::GenericEvidenceLayout(format!("packed implementation has no checked premises for {:?}", evidence.source_head))
            })?;
            let bindings = conformance_type_bindings(&implementation, snapshot, projects, runtime_type_roots)?;
            // Project each selected method once. A default can call any sibling
            // implementation, including one with its own conditional environment.
            let mut selected = BTreeMap::new();
            for (requirement, selection) in evidence.requirements.iter() {
                if matches!(selection, RequirementSelectionTemplate::DataComponent { .. }) {
                    continue;
                }
                let key = GenericEvidenceSlotKey::new(implementation.key(), requirement.clone());
                let recipe =
                    super::compile::project_checked_conformance_slot(snapshot, caller_callable, caller_evidence, &implementation, &key, &|parameter, ty| {
                        bindings.get(&(parameter, ty)).cloned()
                    })
                    .map_err(|error| ProjectionError::GenericEvidenceLayout(format!("packed method: {error}")))?;
                selected.insert(requirement.clone(), recipe);
            }
            for (req_id, recipe) in &selected {
                let Some(slot_idx) = view_surface.requirement_slot(req_id) else {
                    return Err(ProjectionError::MissingTraitRequirementSlot(req_id.clone()));
                };
                let mut recipe = recipe.clone();
                if let Some(RequirementSelectionTemplate::TraitDefault { callable }) = evidence.requirements.get(req_id)
                    && let crate::typing::RuntimeConformanceSlotRecipe::Selection { nested_slots, .. } = &mut recipe
                {
                    let layout = trait_default_body_evidence_layout(callable, snapshot)?;
                    let prefix = evidence_prefix_with_header_suffix(&layout, snapshot)?;
                    let self_term = telos_semantic::types::parameter::TypeTerm::SelfType(telos_semantic::types::parameter::SelfTypeTerm {
                        owner: view_trait_ref.declaration.clone(),
                        side: telos_semantic::identity::DispatchSide::Instance,
                        role: telos_semantic::types::parameter::SelfRole::InstanceType,
                    });
                    let self_conformance = telos_semantic::generic_evidence::GenericConformanceKey::new(self_term, view_trait_ref.clone());
                    let mut nested = Vec::new();
                    for (sibling, binding) in &selected {
                        if let Some(raw) = view_surface.requirement_slot(sibling) {
                            let i = prefix + raw as usize;
                            nested.push((u16::try_from(i).map_err(|_| ProjectionError::SlotOverflow(i))?, binding.clone()));
                        }
                        let key = GenericEvidenceSlotKey::new(self_conformance.clone(), sibling.clone());
                        if let Some(slot) = layout.slot_for(&key) {
                            nested.push((slot, binding.clone()));
                        }
                    }
                    *nested_slots = nested.into_boxed_slice();
                }
                slots[slot_idx as usize] = Some(recipe);
            }
        } else {
            for (req_id, _) in view_surface.members.iter() {
                let slot_key = telos_semantic::generic_evidence::GenericEvidenceSlotKey::new(
                    telos_semantic::generic_evidence::GenericConformanceKey::new(
                        telos_semantic::types::parameter::TypeTerm::Canonical(subj_ty),
                        view_trait_ref.clone(),
                    ),
                    req_id.clone(),
                );
                if let Some(caller_slot) = caller_evidence_slot_for(caller_evidence, caller_callable, &slot_key, snapshot) {
                    if let Some(slot_idx) = view_surface.requirement_slot(req_id) {
                        let idx = slot_idx as usize;
                        if idx < slots.len() {
                            slots[idx] = Some(crate::typing::RuntimeConformanceSlotRecipe::Forwarded(caller_slot));
                        }
                    }
                }
            }
        }

        views.push(ExistentialViewRecipe {
            trait_ref: view_trait_ref.clone(),
            slots: slots.into_boxed_slice(),
        });
    }
    Ok(ExistentialEvidenceRecipe {
        views: views.into_boxed_slice(),
    })
}

fn substitute_supertrait_ref(
    surface: &telos_semantic::traits::TraitSurface,
    applied_args: &[TypeId],
    supertrait_ref: &telos_semantic::traits::TraitRef,
    store: &TypeStore,
) -> telos_semantic::traits::TraitRef {
    let Some(signature) = &surface.generic_signature else {
        return supertrait_ref.clone();
    };
    if signature.parameters.is_empty() || applied_args.is_empty() {
        return supertrait_ref.clone();
    }
    let mut subst = telos_semantic::types::substitution::TypeSubstitution::new();
    for (&param, &arg) in signature.parameters.iter().zip(applied_args.iter()) {
        subst.bind(param, arg);
    }
    let mut store = (*store).clone();
    telos_semantic::generic_evidence::substitute_trait_ref(supertrait_ref, &subst, &mut store)
}

/// Trait applications held by one `any Tr` evidence bundle: `Tr` itself, then
/// its transitive supertraits in surface order. Requirement invocations address
/// views by this order. Returns `None` when `Tr` has no published surface.
pub(crate) fn existential_view_trait_refs(
    target_trait_ref: &telos_semantic::traits::TraitRef,
    snapshot: &SemanticSnapshot,
) -> Option<Vec<telos_semantic::traits::TraitRef>> {
    let surface = snapshot.trait_surfaces.get(&target_trait_ref.declaration)?;
    let mut views = Vec::with_capacity(1 + surface.transitive_supertraits.len());
    views.push(target_trait_ref.clone());
    for supertrait in surface.transitive_supertraits.iter() {
        views.push(substitute_supertrait_ref(surface, &target_trait_ref.arguments, supertrait, &snapshot.store));
    }
    Some(views)
}

fn project_checked_existential_pack(
    coercion: &telos_semantic::checker::existential_coercion::ExistentialCoercionAnalysis,
    runtime_types: &BTreeMap<TypeId, RuntimeTypeRef>,
    snapshot: &SemanticSnapshot,
) -> Result<CheckedExistentialPackSpec, ProjectionError> {
    // The portable row names only the trait declaration, so an applied or
    // associated-bound target could not be checked faithfully after loading.
    let target_trait_ref = match snapshot.store.get(coercion.target_type) {
        TypeData::Existential { trait_ref, associated } if trait_ref.arguments.is_empty() && associated.is_empty() => trait_ref.clone(),
        _ => {
            return Err(ProjectionError::GenericEvidenceLayout(
                "checked existential pack requires an unapplied `any Tr` target".into(),
            ));
        }
    };
    let target = runtime_types
        .get(&coercion.target_type)
        .copied()
        .ok_or_else(|| ProjectionError::DataTypeMetadata(format!("missing checked pack target {}", snapshot.store.format_type(coercion.target_type))))?;
    Ok(CheckedExistentialPackSpec {
        target_trait_ref,
        target: RuntimeTypeRecipe::Template(target),
    })
}

fn project_existential_pack(
    coercion: &telos_semantic::checker::existential_coercion::ExistentialCoercionAnalysis,
    caller_callable: &CallableId,
    caller_evidence: &telos_semantic::generic_evidence::GenericEvidenceEnvironment,
    snapshot: &SemanticSnapshot,
    projects: &telos_modules::ProjectUniverse,
    runtime_type_roots: &BTreeMap<TypeId, RuntimeTypeRef>,
) -> Result<ExistentialPackSpec, ProjectionError> {
    let target_trait_ref = match snapshot.store.get(coercion.target_type) {
        TypeData::Existential { trait_ref, .. } => trait_ref.clone(),
        _ => {
            return Err(ProjectionError::GenericEvidenceLayout(
                "target type of existential pack is not an existential".into(),
            ));
        }
    };
    let all_views = existential_view_trait_refs(&target_trait_ref, snapshot)
        .ok_or_else(|| ProjectionError::GenericEvidenceLayout(format!("missing trait surface for target trait {:?}", target_trait_ref.declaration)))?;

    let recipe = match snapshot.store.get(coercion.subject_type) {
        TypeData::Union(members) => {
            let mut alternatives = Vec::with_capacity(members.len());
            for &member_ty in members.iter() {
                let nominal_decl = match snapshot.store.get(member_ty) {
                    TypeData::Nominal { declaration } | TypeData::ClassObject { declaration } => Some(declaration.clone()),
                    TypeData::Applied { origin, .. } => match snapshot.store.get(*origin) {
                        TypeData::Nominal { declaration } | TypeData::ClassObject { declaration } => Some(declaration.clone()),
                        _ => None,
                    },
                    _ => None,
                };
                let discriminator = match nominal_decl {
                    Some(decl) => RuntimeDiscriminator::Class(telos_semantic::metadata::stable_identity::to_stable_declaration(&decl)),
                    None => RuntimeDiscriminator::Any,
                };
                let evidence =
                    project_existential_evidence_for_subject(member_ty, &all_views, caller_callable, caller_evidence, snapshot, projects, runtime_type_roots)?;
                alternatives.push((discriminator, evidence));
            }
            ExistentialPackRecipe::Union {
                alternatives: alternatives.into_boxed_slice(),
            }
        }
        _ => {
            let evidence = project_existential_evidence_for_subject(
                coercion.subject_type,
                &all_views,
                caller_callable,
                caller_evidence,
                snapshot,
                projects,
                runtime_type_roots,
            )?;
            ExistentialPackRecipe::Exact(evidence)
        }
    };

    Ok(ExistentialPackSpec { target_trait_ref, recipe })
}

#[derive(Clone, Copy)]
enum StaticProjection {
    Source,
    Artifact {
        getter: Option<telos_semantic::static_value::StaticValueRef>,
    },
}

pub(crate) fn project_static_constants(
    module: &ModuleId,
    snapshot: &SemanticSnapshot,
    projects: &telos_modules::ProjectUniverse,
    runtime_data_type_roots: &BTreeMap<TypeId, RuntimeTypeRef>,
    upstream_contracts: &dyn telos_semantic::static_value::StaticValueContractLookup,
    certified: Option<&BTreeMap<telos_semantic::static_constant::StaticConstantId, telos_semantic::static_value::StaticValueRef>>,
) -> Result<BTreeMap<String, StaticConstantLoweringSpec>, ProjectionError> {
    let mut projected = BTreeMap::new();
    let static_constants_table = snapshot.static_constants();
    let store = snapshot.static_values();
    for product in static_constants_table.module_constants(module) {
        if product.is_successful() {
            if let Some(descriptor) = product.materialization_descriptor(store) {
                let runtime_descriptor = match product.value {
                    Some(value)
                        if static_value_requires_runtime_registration_with_roots(
                            store,
                            Some(runtime_data_type_roots),
                            value,
                            &mut BTreeSet::new(),
                            &mut BTreeMap::new(),
                        )? =>
                    {
                        Some(Arc::new(project_static_constant_runtime_descriptor(
                            module,
                            snapshot,
                            projects,
                            runtime_data_type_roots,
                            upstream_contracts,
                            match certified {
                                Some(getters) => StaticProjection::Artifact {
                                    getter: getters.get(&product.id).copied(),
                                },
                                None => StaticProjection::Source,
                            },
                            value,
                        )?))
                    }
                    _ => None,
                };
                projected.insert(
                    product.id.name().to_string(),
                    StaticConstantLoweringSpec {
                        id: product.id.clone(),
                        descriptor,
                        runtime_descriptor,
                    },
                );
            }
        }
    }
    Ok(projected)
}

fn static_value_children(
    store: &telos_semantic::static_value::StaticValueStore,
    value: telos_semantic::static_value::StaticValueRef,
) -> Result<Vec<telos_semantic::static_value::StaticValueRef>, ProjectionError> {
    use telos_semantic::static_value::StaticValueData;

    let children = match store.get(value).map_err(|error| ProjectionError::StaticDataProjection(error.to_string()))? {
        StaticValueData::Tuple(id) => store
            .tuple_positionals(*id)
            .map_err(|error| ProjectionError::StaticDataProjection(error.to_string()))?
            .into_iter()
            .chain(
                store
                    .tuple_labeled_values(*id)
                    .map_err(|error| ProjectionError::StaticDataProjection(error.to_string()))?,
            )
            .collect(),
        StaticValueData::Sequence(id) => store
            .get_sequence(*id)
            .map_err(|error| ProjectionError::StaticDataProjection(error.to_string()))?
            .elements()
            .to_vec(),
        StaticValueData::Record(id) => store
            .get_record(*id)
            .map_err(|error| ProjectionError::StaticDataProjection(error.to_string()))?
            .iter()
            .map(|field| field.value)
            .collect(),
        StaticValueData::Data(id) => {
            let data = store.get_data(*id).map_err(|error| ProjectionError::StaticDataProjection(error.to_string()))?;
            let mut components = data.components.iter().collect::<Vec<_>>();
            components.sort_by_key(|(component, _)| component.index);
            components.iter().map(|(_, child)| *child).collect()
        }
        StaticValueData::Variant(id) => {
            let variant = store
                .get_variant(*id)
                .map_err(|error| ProjectionError::StaticDataProjection(error.to_string()))?;
            let mut fields = variant.fields.iter().collect::<Vec<_>>();
            fields.sort_by_key(|(field, _)| field.index);
            fields.iter().map(|(_, child)| *child).collect()
        }
        StaticValueData::Pack(id) => store
            .pack_positionals(*id)
            .map_err(|error| ProjectionError::StaticDataProjection(error.to_string()))?
            .iter()
            .copied()
            .chain(
                store
                    .pack_labeled(*id)
                    .map_err(|error| ProjectionError::StaticDataProjection(error.to_string()))?
                    .into_iter()
                    .map(|(_, child)| child),
            )
            .collect(),
        StaticValueData::BoundFamily(family) => vec![family.receiver],
        StaticValueData::Unit
        | StaticValueData::Bool(_)
        | StaticValueData::Char(_)
        | StaticValueData::Int(_)
        | StaticValueData::Float(_)
        | StaticValueData::Range(_)
        | StaticValueData::String(_)
        | StaticValueData::Symbol(_)
        | StaticValueData::SelectorPattern(_)
        | StaticValueData::Type(_)
        | StaticValueData::TestCarrier(_)
        | StaticValueData::LayoutSlot(_) => Vec::new(),
    };
    Ok(children)
}

#[cfg(test)]
fn static_value_requires_runtime_registration(
    store: &telos_semantic::static_value::StaticValueStore,
    value: telos_semantic::static_value::StaticValueRef,
    active: &mut BTreeSet<telos_semantic::static_value::StaticValueId>,
    memo: &mut BTreeMap<telos_semantic::static_value::StaticValueId, bool>,
) -> Result<bool, ProjectionError> {
    static_value_requires_runtime_registration_with_roots(store, None, value, active, memo)
}

fn static_value_requires_runtime_registration_with_roots(
    store: &telos_semantic::static_value::StaticValueStore,
    runtime_data_type_roots: Option<&BTreeMap<TypeId, RuntimeTypeRef>>,
    value: telos_semantic::static_value::StaticValueRef,
    active: &mut BTreeSet<telos_semantic::static_value::StaticValueId>,
    memo: &mut BTreeMap<telos_semantic::static_value::StaticValueId, bool>,
) -> Result<bool, ProjectionError> {
    use telos_semantic::static_value::StaticValueData;

    let id = value.value_id();
    if let Some(contains_data) = memo.get(&id) {
        return Ok(*contains_data);
    }
    if !active.insert(id) {
        return Err(ProjectionError::StaticDataProjection("cyclic static-value graph".to_string()));
    }
    let requires_registration = match store.get(value) {
        Ok(StaticValueData::Data(_) | StaticValueData::Variant(_) | StaticValueData::BoundFamily(_) | StaticValueData::TestCarrier(_)) => true,
        Ok(StaticValueData::Type(ty)) => runtime_data_type_roots.is_some_and(|roots| roots.contains_key(ty)),
        _ => false,
    };
    let mut requires_registration = requires_registration;
    for child in static_value_children(store, value)? {
        requires_registration |= static_value_requires_runtime_registration_with_roots(store, runtime_data_type_roots, child, active, memo)?;
    }
    active.remove(&id);
    memo.insert(id, requires_registration);
    Ok(requires_registration)
}

fn project_static_constant_runtime_descriptor(
    module: &ModuleId,
    snapshot: &SemanticSnapshot,
    projects: &telos_modules::ProjectUniverse,
    runtime_data_type_roots: &BTreeMap<TypeId, RuntimeTypeRef>,
    upstream_contracts: &dyn telos_semantic::static_value::StaticValueContractLookup,
    origin: StaticProjection,
    value: telos_semantic::static_value::StaticValueRef,
) -> Result<StaticConstantRuntimeDescriptor, ProjectionError> {
    use telos_semantic::materialization::{MaterializationDescriptor, SequenceMaterializationKind};
    use telos_semantic::static_value::StaticValueData;

    let store = snapshot.static_values();
    let data = store.get(value).map_err(|error| ProjectionError::StaticDataProjection(error.to_string()))?;
    let child = |value| project_static_constant_runtime_descriptor(module, snapshot, projects, runtime_data_type_roots, upstream_contracts, origin, value);
    let projected = match data {
        StaticValueData::Tuple(id) => {
            let positionals = store
                .tuple_positionals(*id)
                .map_err(|error| ProjectionError::StaticDataProjection(error.to_string()))?
                .into_iter()
                .map(child)
                .collect::<Result<Vec<_>, _>>()?;
            let labeled = store
                .tuple_labeled(*id)
                .map_err(|error| ProjectionError::StaticDataProjection(error.to_string()))?
                .into_iter()
                .map(|(symbol, value)| {
                    let label = store
                        .get_symbol(symbol)
                        .ok_or_else(|| ProjectionError::StaticDataProjection("static Tuple label is missing".into()))?;
                    Ok((Arc::from(label), child(value)?))
                })
                .collect::<Result<Vec<_>, ProjectionError>>()?;
            if labeled.is_empty() {
                StaticConstantRuntimeDescriptor::Tuple(positionals.into())
            } else {
                StaticConstantRuntimeDescriptor::LabeledTuple {
                    positionals: positionals.into(),
                    labeled: labeled.into(),
                }
            }
        }
        StaticValueData::Sequence(id) => {
            let sequence = store
                .get_sequence(*id)
                .map_err(|error| ProjectionError::StaticDataProjection(error.to_string()))?;
            let kind = match sequence.family() {
                telos_semantic::static_value::StaticSequenceFamily::Vector => SequenceMaterializationKind::Vector,
                telos_semantic::static_value::StaticSequenceFamily::Array => SequenceMaterializationKind::FrozenArray,
            };
            StaticConstantRuntimeDescriptor::Sequence {
                kind,
                elements: sequence.elements().iter().map(|value| child(*value)).collect::<Result<Vec<_>, _>>()?.into(),
            }
        }
        StaticValueData::Record(id) => StaticConstantRuntimeDescriptor::Record(
            store
                .get_record(*id)
                .map_err(|error| ProjectionError::StaticDataProjection(error.to_string()))?
                .iter()
                .map(|field| Ok((field.key.clone(), child(field.value)?)))
                .collect::<Result<Vec<_>, ProjectionError>>()?
                .into(),
        ),
        StaticValueData::Pack(id) => {
            let positionals = store
                .pack_positionals(*id)
                .map_err(|error| ProjectionError::StaticDataProjection(error.to_string()))?
                .iter()
                .map(|value| child(*value))
                .collect::<Result<Vec<_>, _>>()?;
            let labeled = store
                .pack_labeled(*id)
                .map_err(|error| ProjectionError::StaticDataProjection(error.to_string()))?
                .into_iter()
                .map(|(symbol, value)| {
                    let label = store
                        .get_symbol(symbol)
                        .ok_or_else(|| ProjectionError::StaticDataProjection("static Pack label is missing".to_string()))?;
                    Ok((Arc::from(label), child(value)?))
                })
                .collect::<Result<Vec<_>, ProjectionError>>()?;
            StaticConstantRuntimeDescriptor::Pack {
                positionals: positionals.into(),
                labeled: labeled.into(),
            }
        }
        StaticValueData::Variant(id) => {
            let variant = store
                .get_variant(*id)
                .map_err(|error| ProjectionError::StaticDataProjection(error.to_string()))?;
            let info = snapshot
                .enum_semantics
                .variant_info(&variant.variant)
                .or_else(|| upstream_contracts.variant_info(&variant.variant))
                .ok_or_else(|| ProjectionError::MissingVariantMetadata(variant.variant.clone()))?;
            if info.fields.len() != variant.fields.len()
                || info
                    .fields
                    .iter()
                    .zip(variant.fields.iter())
                    .any(|(expected, (actual, _))| expected.id != *actual)
            {
                return Err(ProjectionError::StaticDataProjection(format!(
                    "static variant value does not match its canonical contract {:?}",
                    variant.variant
                )));
            }
            if variant.fields.is_empty() {
                let descriptor = MaterializationDescriptor::NullaryVariant(variant.variant.clone());
                return Ok(StaticConstantRuntimeDescriptor::Materialized(descriptor));
            }
            let mut fields = variant.fields.iter().collect::<Vec<_>>();
            fields.sort_by_key(|(field, _)| field.index);
            StaticConstantRuntimeDescriptor::Variant {
                variant: variant.variant.clone(),
                payload: fields.iter().map(|(_, value)| child(*value)).collect::<Result<Vec<_>, _>>()?.into(),
            }
        }
        StaticValueData::Data(id) => {
            let data = store.get_data(*id).map_err(|error| ProjectionError::StaticDataProjection(error.to_string()))?;
            let info = snapshot
                .data_semantics
                .data_info(&data.owner)
                .map(AsRef::as_ref)
                .or_else(|| upstream_contracts.data_info(&data.owner))
                .ok_or_else(|| ProjectionError::MissingDataMetadata(data.owner.clone()))?;
            if info.constructor.constructor != data.constructor {
                return Err(ProjectionError::StaticDataProjection(format!(
                    "static Data value does not match its canonical declaration {:?}",
                    data.owner
                )));
            }
            // Both source and artifact projection require the census root: a static Data
            // value must never fall back to a source-only placeholder recipe.
            let portable_runtime_type = static_data_runtime_root(module, runtime_data_type_roots, data.result_type, &data.constructor)?;
            let arity = u8::try_from(data.components.len()).map_err(|_| ProjectionError::ArityOverflow(data.components.len()))?;
            // Static data values retain their declaration-component IDs, not
            // the order in which a constructor call happened to supply them.
            // Pass those IDs through the common builder, then translate each
            // one to this exact specialization's logical slot below.
            let declared_component_mapping = data
                .components
                .iter()
                .map(|(component, _)| component.index)
                .collect::<Vec<_>>()
                .into_boxed_slice();
            let mut construction = (*build_data_construction_spec_with_info(
                snapshot,
                projects,
                &data.constructor,
                info,
                data.result_type,
                arity,
                Some(declared_component_mapping),
                Some(portable_runtime_type),
            )?)
            .clone();
            let actual_component_ids = data.components.iter().map(|(component, _)| component.clone()).collect::<Vec<_>>();
            let canonical_component_ids = info.components.iter().map(|component| component.id.clone()).collect::<Vec<_>>();
            let constructor_parameter_ids = info
                .constructor
                .parameters
                .iter()
                .map(|parameter| parameter.component.clone())
                .collect::<Vec<_>>();
            construction.argument_to_component = static_data_argument_mapping(
                &data.owner,
                &data.constructor,
                &actual_component_ids,
                &canonical_component_ids,
                &constructor_parameter_ids,
                &construction.component_to_logical,
                construction.layout.components.len(),
            )?;
            if matches!(origin, StaticProjection::Artifact { .. }) {
                construction.exact_type = None;
            }
            StaticConstantRuntimeDescriptor::Data {
                construction: Arc::new(construction),
                components: data.components.iter().map(|(_, value)| child(*value)).collect::<Result<Vec<_>, _>>()?.into(),
            }
        }
        StaticValueData::BoundFamily(family) => {
            // First executable checkpoint: ordinary exact instance capability.
            // Never reconstruct class/trait/conditional authority from a module
            // viewer or portable member list alone.
            let [callable] = family.members.as_ref() else {
                return Err(ProjectionError::StaticDataProjection(
                    "static Family materialization requires one exact instance operation".into(),
                ));
            };
            let BehavioralFamilySpec::Exact(selector) = &family.spec else {
                return Err(ProjectionError::StaticDataProjection(
                    "static pattern Family materialization is not supported yet".into(),
                ));
            };
            let owner = callable
                .try_declaration_owner()
                .ok_or_else(|| ProjectionError::StaticDataProjection("static Family requires a declaration-owned operation".into()))?;
            let signature = snapshot
                .callable_signatures()
                .get(callable)
                .ok_or_else(|| ProjectionError::StaticDataProjection("static Family callable has no authenticated signature".into()))?;
            if callable.side != telos_semantic::identity::DispatchSide::Instance
                || !callable.local.is_primary()
                || selector != &callable.selector
                || snapshot.store.nominal_origin_declaration(family.receiver_type) != Some(owner)
                || signature.generics.is_some()
                || signature.parameters.iter().any(|parameter| parameter.rest != telos_ast::ast::RestMode::None)
            {
                return Err(ProjectionError::StaticDataProjection(
                    "static Family requires an ordinary exact nominal instance operation".into(),
                ));
            }
            if let StaticProjection::Artifact { getter } = origin
                && getter != Some(value)
            {
                return Err(ProjectionError::StaticDataProjection(
                    "static Family lacks checked getter acquisition evidence".into(),
                ));
            }
            StaticConstantRuntimeDescriptor::BoundFamily {
                allocation: family.allocation.clone(),
                receiver: Arc::new(child(family.receiver)?),
                callable: callable.clone(),
            }
        }
        StaticValueData::LayoutSlot(id) => {
            let slot = store
                .get_layout_slot(*id)
                .map_err(|error| ProjectionError::StaticDataProjection(error.to_string()))?;
            let dynamic = snapshot.store.nominal_origin_declaration(slot.result_type)
                == Some(&telos_semantic::core_surface::universe_declaration(
                    telos_native_meta::UniverseKey::DynamicLayoutSlot,
                ));
            let dynamic_type = if dynamic {
                Some(
                    *runtime_data_type_roots
                        .get(&slot.result_type)
                        .ok_or_else(|| ProjectionError::StaticDataProjection("dynamic layout slot has no exact runtime type".into()))?,
                )
            } else {
                None
            };
            StaticConstantRuntimeDescriptor::LayoutSlot {
                application: slot.application.clone(),
                key: Arc::from(slot.key.as_ref()),
                dynamic_type,
            }
        }
        StaticValueData::TestCarrier(ty) => {
            let root = runtime_data_type_roots
                .get(ty)
                .copied()
                .ok_or_else(|| ProjectionError::StaticDataProjection("static TestOf carrier has no exportable runtime type".into()))?;
            StaticConstantRuntimeDescriptor::TypeValue {
                recipe: runtime_type_recipe_for(&snapshot.store, *ty, root),
                certify_test: true,
            }
        }
        StaticValueData::Type(ty) => {
            if let Some(&root) = runtime_data_type_roots.get(ty) {
                StaticConstantRuntimeDescriptor::TypeValue {
                    recipe: runtime_type_recipe_for(&snapshot.store, *ty, root),
                    certify_test: false,
                }
            } else {
                let descriptor = MaterializationDescriptor::from_static_value(store, value)
                    .ok_or_else(|| ProjectionError::StaticDataProjection("static value has no materialization descriptor".to_string()))?;
                StaticConstantRuntimeDescriptor::Materialized(descriptor)
            }
        }
        _ => {
            let descriptor = MaterializationDescriptor::from_static_value(store, value)
                .ok_or_else(|| ProjectionError::StaticDataProjection("static value has no materialization descriptor".to_string()))?;
            StaticConstantRuntimeDescriptor::Materialized(descriptor)
        }
    };
    Ok(projected)
}

pub(super) fn static_data_argument_mapping(
    owner: &DeclarationId,
    constructor: &DataConstructorId,
    actual_components: &[DataComponentId],
    canonical_components: &[DataComponentId],
    constructor_parameters: &[DataComponentId],
    component_to_logical: &[u32],
    runtime_component_count: usize,
) -> Result<Box<[u32]>, ProjectionError> {
    let invalid = || ProjectionError::StaticDataProjection(format!("static Data components do not match their canonical constructor for {constructor:?}"));
    if &constructor.owner != owner
        || actual_components.len() != canonical_components.len()
        || constructor_parameters.len() != canonical_components.len()
        || component_to_logical.len() != canonical_components.len()
        || runtime_component_count != canonical_components.len()
    {
        return Err(invalid());
    }

    for (ordinal, (component, parameter)) in canonical_components.iter().zip(constructor_parameters).enumerate() {
        if &component.owner != owner || usize::try_from(component.index).ok() != Some(ordinal) || parameter != component {
            return Err(invalid());
        }
    }

    let mut seen_components = BTreeSet::new();
    let mut seen_logical_slots = BTreeSet::new();
    let mut argument_mapping = Vec::with_capacity(actual_components.len());
    for component in actual_components {
        let ordinal = usize::try_from(component.index).map_err(|_| invalid())?;
        if &component.owner != owner || canonical_components.get(ordinal) != Some(component) || !seen_components.insert(component.index) {
            return Err(invalid());
        }
        let logical_slot = *component_to_logical.get(ordinal).ok_or_else(&invalid)?;
        if logical_slot as usize >= runtime_component_count || !seen_logical_slots.insert(logical_slot) {
            return Err(invalid());
        }
        argument_mapping.push(logical_slot);
    }
    if seen_components.len() != canonical_components.len() || seen_logical_slots.len() != runtime_component_count {
        return Err(invalid());
    }
    Ok(argument_mapping.into_boxed_slice())
}

/// A checked proper nominal application is distinct from its dispatch origin,
/// even when the membership kernel cannot certify its concrete arguments.
fn applied_type_form(store: &TypeStore, expression: &telos_semantic::checker::analysis::ExpressionAnalysis) -> Option<TypeId> {
    let Some(SemanticDenotation::TypeForm(form) | SemanticDenotation::StaticTerm(form)) = expression.denotation.as_ref() else {
        return None;
    };
    let TypeData::Applied { origin, .. } = store.get(*form) else {
        return None;
    };
    (store.is_proper_type(*form) && matches!(store.get(*origin), TypeData::Nominal { .. })).then_some(*form)
}

/// Returns the canonical `TypeId` needing a portable runtime type root when an
/// expression denotes a non-bare-nominal reifiable type form (applied,
/// structural tuple/pack/record, union, exact-case, higher-kinded form, or
/// type parameter in value position).
fn reifiable_type_form_root(store: &TypeStore, expression: &telos_semantic::checker::analysis::ExpressionAnalysis) -> Option<TypeId> {
    let Some(SemanticDenotation::TypeForm(form) | SemanticDenotation::StaticTerm(form)) = expression.denotation.as_ref() else {
        return None;
    };
    // A static-domain term is not a runtime type descriptor. The only
    // StaticTerm exception here is a checked proper nominal application.
    if matches!(expression.denotation.as_ref(), Some(SemanticDenotation::StaticTerm(_))) {
        return applied_type_form(store, expression);
    }
    match store.get(*form) {
        TypeData::Any
        | TypeData::Never
        | TypeData::Applied { .. }
        | TypeData::Existential { .. }
        | TypeData::ExactCase { .. }
        | TypeData::Tuple(_)
        | TypeData::Record(_)
        | TypeData::Pack(_)
        | TypeData::TupleFromPacks { .. }
        | TypeData::PackFromPacks { .. }
        | TypeData::Union(_)
        | TypeData::TypeForm(_)
        | TypeData::Parameter(_)
        | TypeData::Lambda(_) => Some(*form),
        _ => None,
    }
}

fn project_runtime_type_form_operations(
    module_analyses: &[(&telos_semantic::identity::CallableId, &Arc<telos_semantic::checker::CallableAnalysis>)],
) -> BTreeMap<CallEnvironmentSite, RuntimeTypeFormOperation> {
    let mut projected = BTreeMap::new();
    for (_, analysis) in module_analyses {
        for expression in analysis.expressions.values() {
            // Dispatch-shape metadata is not authority here: the canonical
            // TypeForm implementation can be reached through the generic
            // inherent/trait machinery. The exact selected CallableId is the
            // authority. User-defined equality/hash callables cannot alias it.
            let Some(callable) = expression.callable.as_ref() else {
                continue;
            };
            let operation = match telos_semantic::const_native::ConstNativeRegistry::canonical().operation(callable) {
                Some(telos_semantic::const_native::ConstNativeOperation::TypeFormEqual) => RuntimeTypeFormOperation::Equal,
                Some(telos_semantic::const_native::ConstNativeOperation::TypeFormHash) => RuntimeTypeFormOperation::Hash,
                _ => continue,
            };
            projected.insert(CallEnvironmentSite::for_expression(expression), operation);
        }
    }
    projected
}

fn project_type_form_values(
    module: &ModuleId,
    snapshot: &SemanticSnapshot,
    projects: &telos_modules::ProjectUniverse,
    runtime_data_type_roots: &BTreeMap<TypeId, RuntimeTypeRef>,
    module_analyses: &[(&telos_semantic::identity::CallableId, &Arc<telos_semantic::checker::CallableAnalysis>)],
) -> BTreeMap<SourceRange, RuntimeTypeFormValueSpec> {
    let mut projected = BTreeMap::new();
    for &(callable, analysis) in module_analyses {
        let _ = callable;
        for expression in analysis.expressions.values() {
            let Some(SemanticDenotation::TypeForm(form) | SemanticDenotation::StaticTerm(form)) = expression.denotation.as_ref() else {
                continue;
            };
            if matches!(expression.denotation.as_ref(), Some(SemanticDenotation::StaticTerm(_))) && applied_type_form(&snapshot.store, expression).is_none() {
                continue;
            }
            let recipe_for_form = || {
                runtime_data_type_roots
                    .get(form)
                    .copied()
                    .map(|root| runtime_type_recipe_for(&snapshot.store, *form, root))
            };
            match snapshot.store.get(*form) {
                TypeData::ExactCase { .. } => {
                    projected.insert(expression.range, RuntimeTypeFormValueSpec::ReifiedTypeForm { recipe: recipe_for_form() });
                }
                TypeData::Nominal { declaration } => {
                    projected.insert(
                        expression.range,
                        RuntimeTypeFormValueSpec::ClassObject {
                            declaration: declaration.clone(),
                        },
                    );
                }
                TypeData::Applied { .. } if applied_type_form(&snapshot.store, expression).is_some() => {
                    if let Some(declaration) = snapshot.store.nominal_origin_declaration(*form).cloned() {
                        projected.insert(
                            expression.range,
                            RuntimeTypeFormValueSpec::ReifiedApplication {
                                declaration,
                                recipe: recipe_for_form(),
                            },
                        );
                    } else {
                        projected.insert(expression.range, RuntimeTypeFormValueSpec::ReifiedTypeForm { recipe: recipe_for_form() });
                    }
                }
                TypeData::Parameter(parameter) => {
                    let stable = telos_semantic::metadata::MetadataExporter::new(
                        &snapshot.store,
                        None,
                        None,
                        None,
                        telos_type_meta::header::MetadataProfile::RuntimePublic,
                    )
                    .with_project_universe(projects)
                    .export_type_parameter(*parameter);
                    match stable {
                        Ok(stable) => {
                            let spec = if snapshot.store.type_parameter(*parameter).value_classifier.is_some() {
                                RuntimeTypeFormValueSpec::StaticValueParameter { parameter: stable }
                            } else {
                                RuntimeTypeFormValueSpec::TypeParameter {
                                    parameter: stable,
                                    recipe: recipe_for_form(),
                                }
                            };
                            projected.insert(expression.range, spec);
                        }
                        Err(_) => {
                            projected.insert(expression.range, RuntimeTypeFormValueSpec::StaticOnlyProjection { projection: *form });
                        }
                    }
                }
                TypeData::AssociatedProjection(_) | TypeData::TypeMemberProjection(_) | TypeData::StaticApplication { .. } => {
                    projected.insert(expression.range, RuntimeTypeFormValueSpec::StaticOnlyProjection { projection: *form });
                }
                _ if reifiable_type_form_root(&snapshot.store, expression).is_some() => {
                    if let Some(recipe) = recipe_for_form() {
                        projected.insert(expression.range, RuntimeTypeFormValueSpec::ReifiedTypeForm { recipe: Some(recipe) });
                    }
                }
                _ => {}
            }
        }
    }
    projected
}

fn project_header_witness_slot(
    coordinate: &telos_semantic::generic_evidence::HeaderWitnessCoordinate,
    generic_evidence: &telos_semantic::generic_evidence::GenericEvidenceEnvironment,
    snapshot: &SemanticSnapshot,
) -> Result<u16, ProjectionError> {
    let mut store = (*snapshot.store).clone();
    let mut budget = super::compile::package_semantic_query_budget();
    let layout = generic_evidence
        .plan_header_witness_layout(
            &mut store,
            &snapshot.trait_surfaces,
            &mut budget,
            &telos_semantic::types::outcome::CancellationToken::new(),
        )
        .map_err(|error| ProjectionError::GenericEvidenceLayout(format!("header witness layout: {error:?}")))?;
    layout
        .slot_for(coordinate)
        .ok_or_else(|| ProjectionError::MissingTraitRequirementSlot(coordinate.requirement.clone()))
}

fn project_for_iteration_requirement(
    requirement: &telos_semantic::checker::ForIterationRequirementResolution,
    generic_evidence: &telos_semantic::generic_evidence::GenericEvidenceEnvironment,
    requirement_slots: &BTreeMap<telos_semantic::traits::TraitRequirementId, u16>,
    snapshot: &SemanticSnapshot,
) -> Result<ForIterationRequirementSpec, ProjectionError> {
    match requirement {
        telos_semantic::checker::ForIterationRequirementResolution::HeaderAssumed { coordinate, .. } => {
            Ok(ForIterationRequirementSpec::Requirement(TraitRequirementInvocationSpec {
                requirement: coordinate.requirement.clone(),
                requirement_slot: project_header_witness_slot(coordinate, generic_evidence, snapshot)?,
                call_environment_recipe: None,
                call_selector: None,
            }))
        }
        telos_semantic::checker::ForIterationRequirementResolution::AbstractRequirement { requirement, .. } => {
            let raw_slot = requirement_slots
                .get(requirement)
                .copied()
                .ok_or_else(|| ProjectionError::MissingTraitRequirementSlot(requirement.clone()))?;
            let prefix = evidence_prefix_with_header_suffix(generic_evidence, snapshot)?;
            let requirement_slot = u16::try_from(prefix)
                .ok()
                .and_then(|prefix| prefix.checked_add(raw_slot))
                .ok_or(ProjectionError::SlotOverflow(prefix + usize::from(raw_slot)))?;
            Ok(ForIterationRequirementSpec::Requirement(TraitRequirementInvocationSpec {
                requirement: requirement.clone(),
                requirement_slot,
                call_environment_recipe: None,
                call_selector: None,
            }))
        }
        telos_semantic::checker::ForIterationRequirementResolution::Evidence {
            conformance,
            evidence,
            requirement,
            signature,
        } => match evidence {
            telos_semantic::generic_evidence::GenericConformanceEvidence::Assumed(assumed) => {
                if !assumed.has_direct_runtime_authority() {
                    return Err(ProjectionError::MissingTraitRequirementSlot(requirement.clone()));
                }
                let key = telos_semantic::generic_evidence::GenericEvidenceSlotKey::new(conformance.clone(), requirement.clone());
                let requirement_slot = generic_evidence
                    .slot_for(&key)
                    .ok_or_else(|| ProjectionError::MissingTraitRequirementSlot(requirement.clone()))?;
                Ok(ForIterationRequirementSpec::Requirement(TraitRequirementInvocationSpec {
                    requirement: requirement.clone(),
                    requirement_slot,
                    call_environment_recipe: None,
                    call_selector: None,
                }))
            }
            telos_semantic::generic_evidence::GenericConformanceEvidence::Exact(exact) => {
                let selection = exact
                    .requirements
                    .get(requirement)
                    .cloned()
                    .ok_or_else(|| ProjectionError::MissingTraitRequirementSlot(requirement.clone()))?;
                let selection = telos_semantic::trait_dispatch::TraitDispatchSelection {
                    source_head: exact.source_head.clone(),
                    source_impl: exact.source_impl.clone(),
                    exact_target: exact.exact_target,
                    exact_trait_ref: exact.exact_trait_ref.clone(),
                    requirement: requirement.clone(),
                    callable: Some(signature.callable.clone()),
                    signature: signature.clone(),
                    evidence_fingerprint: exact.fingerprint,
                    evidence: evidence.clone(),
                    selection,
                    requirement_targets: exact.requirements.clone(),
                };
                let raw_slot = requirement_slots
                    .get(requirement)
                    .copied()
                    .ok_or_else(|| ProjectionError::MissingTraitRequirementSlot(requirement.clone()))?;
                let callee_generic_evidence_len = match &selection.selection {
                    telos_semantic::impls::RequirementSelectionTemplate::TraitDefault { callable } => {
                        let layout = trait_default_body_evidence_layout(callable, snapshot)?;
                        let prefix = evidence_prefix_with_header_suffix(&layout, snapshot)?;
                        u16::try_from(prefix).map_err(|_| ProjectionError::SlotOverflow(prefix))?
                    }
                    _ => 0,
                };
                let requirement_slot = callee_generic_evidence_len + raw_slot;
                let req_slots = requirement_slots
                    .iter()
                    .filter(|(id, _)| id.owner == requirement.owner)
                    .map(|(id, slot)| (id.clone(), callee_generic_evidence_len + *slot))
                    .collect();
                let antecedent_slots = require_concrete_antecedent_slots(project_antecedent_slots(evidence, snapshot)?)?;
                Ok(ForIterationRequirementSpec::Selected(TraitInvocationSpec {
                    selection,
                    requirement_slot,
                    requirement_slots: req_slots,
                    antecedent_slots,
                    type_bindings: Box::new([]),
                    call_environment_recipe: None,
                    call_selector: None,
                }))
            }
            telos_semantic::generic_evidence::GenericConformanceEvidence::Derived(derived) => {
                let (source_head, exact_target, exact_trait_ref, evidence_fingerprint) = match &derived.origin {
                    telos_semantic::generic_evidence::DerivedConformanceOrigin::ConditionalSource { exact_source } => (
                        exact_source.source_head.clone(),
                        exact_source.exact_target,
                        exact_source.exact_trait_ref.clone(),
                        exact_source.fingerprint,
                    ),
                    telos_semantic::generic_evidence::DerivedConformanceOrigin::GuardedRule {
                        rule,
                        exact_subject,
                        exact_trait_ref,
                    } => (rule.head_id.clone(), *exact_subject, exact_trait_ref.clone(), rule.fingerprint),
                };
                let selection = derived
                    .requirements()
                    .get(requirement)
                    .cloned()
                    .ok_or_else(|| ProjectionError::MissingTraitRequirementSlot(requirement.clone()))?;
                let selection = telos_semantic::trait_dispatch::TraitDispatchSelection {
                    source_impl: source_head.source_impl.clone(),
                    source_head,
                    exact_target,
                    exact_trait_ref,
                    requirement: requirement.clone(),
                    callable: Some(signature.callable.clone()),
                    signature: signature.clone(),
                    evidence_fingerprint,
                    evidence: evidence.clone(),
                    selection,
                    requirement_targets: derived.requirements().clone(),
                };
                let raw_slot = requirement_slots
                    .get(requirement)
                    .copied()
                    .ok_or_else(|| ProjectionError::MissingTraitRequirementSlot(requirement.clone()))?;
                let callee_generic_evidence_len = match &selection.selection {
                    telos_semantic::impls::RequirementSelectionTemplate::TraitDefault { callable } => {
                        let layout = trait_default_body_evidence_layout(callable, snapshot)?;
                        let prefix = evidence_prefix_with_header_suffix(&layout, snapshot)?;
                        u16::try_from(prefix).map_err(|_| ProjectionError::SlotOverflow(prefix))?
                    }
                    _ => 0,
                };
                let requirement_slot = callee_generic_evidence_len + raw_slot;
                let req_slots = requirement_slots
                    .iter()
                    .filter(|(id, _)| id.owner == requirement.owner)
                    .map(|(id, slot)| (id.clone(), callee_generic_evidence_len + *slot))
                    .collect();
                let antecedent_slots = require_concrete_antecedent_slots(project_antecedent_slots(evidence, snapshot)?)?;
                Ok(ForIterationRequirementSpec::Selected(TraitInvocationSpec {
                    selection,
                    requirement_slot,
                    requirement_slots: req_slots,
                    antecedent_slots,
                    type_bindings: Box::new([]),
                    call_environment_recipe: None,
                    call_selector: None,
                }))
            }
            telos_semantic::generic_evidence::GenericConformanceEvidence::CompilerDerived(_) => {
                Err(ProjectionError::MissingTraitRequirementSlot(requirement.clone()))
            }
        },
    }
}

fn project_slot_repr(declared_type: &telos_semantic::DeclaredTypeFact, snapshot: &SemanticSnapshot) -> crate::product::ProductSlotRepr {
    let core_ids = telos_semantic::core_surface::CoreDeclarationIds::default();
    if let Some(ty) = declared_type.canonical_type() {
        if let TypeData::Nominal { declaration } = snapshot.store.get(ty) {
            if declaration == &core_ids.int {
                // Int includes heap-backed arbitrary-precision values; only a range proof permits Int64.
                return crate::product::ProductSlotRepr::Value;
            } else if declaration == &core_ids.float {
                return crate::product::ProductSlotRepr::Float64;
            } else if declaration == &core_ids.bool_ {
                return crate::product::ProductSlotRepr::Bool;
            } else if declaration == &core_ids.symbol {
                return crate::product::ProductSlotRepr::Symbol;
            }
        }
    }
    crate::product::ProductSlotRepr::Value
}

#[derive(Clone, Debug)]
enum AnonymousProductSource {
    Tuple {
        range: SourceRange,
        #[allow(dead_code)]
        positional_len: u32,
        #[allow(dead_code)]
        labels: Vec<Box<str>>,
        component_ranges: Vec<SourceRange>,
    },
    Record {
        range: SourceRange,
        labels: Vec<Box<str>>,
        component_ranges: Vec<SourceRange>,
    },
    Pack {
        range: SourceRange,
        positional_len: u32,
        labels: Vec<Box<str>>,
        component_ranges: Vec<SourceRange>,
    },
}

fn static_product_label(label: &telos_ast::ast::ProductLabel) -> Option<Box<str>> {
    match label {
        telos_ast::ast::ProductLabel::Static { symbol, .. } => telos_ast::selector::exact_symbol_spelling(symbol).ok().map(String::into_boxed_str),
        _ => None,
    }
}

trait AstSiteSink {
    fn push(&mut self, source: AnonymousProductSource);
    fn record_block(&mut self, _block: &telos_ast::ast::BlockExpr) {}
    fn include_declarations(&self) -> bool {
        false
    }
}

impl AstSiteSink for Vec<AnonymousProductSource> {
    fn push(&mut self, source: AnonymousProductSource) {
        self.push(source);
    }
}

#[derive(Default)]
struct BlockRangeSink {
    ranges: BTreeSet<SourceRange>,
}

impl AstSiteSink for BlockRangeSink {
    fn push(&mut self, _: AnonymousProductSource) {}
    fn record_block(&mut self, block: &telos_ast::ast::BlockExpr) {
        self.ranges.insert(block.range);
    }
    fn include_declarations(&self) -> bool {
        true
    }
}

#[derive(Default)]
struct HigherOrderBlockSpecializationSink {
    specs: BTreeMap<SourceRange, HigherOrderBlockSpecializationSpec>,
}

impl AstSiteSink for HigherOrderBlockSpecializationSink {
    fn push(&mut self, _: AnonymousProductSource) {}
    fn record_block(&mut self, block: &telos_ast::ast::BlockExpr) {
        if let Some(spec) = classify_higher_order_block_specialization(block) {
            self.specs.insert(block.range, spec);
        }
    }
    fn include_declarations(&self) -> bool {
        true
    }
}

fn classify_higher_order_block_specialization(block: &telos_ast::ast::BlockExpr) -> Option<HigherOrderBlockSpecializationSpec> {
    if block.params.positional_rest.is_some() || block.body.len() != 1 {
        return None;
    }
    let telos_ast::ast::Statement::Expr { expr, .. } = &block.body[0] else {
        return None;
    };
    if !higher_order_expr_reads_only_parameters(expr, &block.params) {
        return None;
    }
    Some(HigherOrderBlockSpecializationSpec {
        fixed_arity: u16::try_from(block.params.fixed.len()).ok()?,
    })
}

fn higher_order_expr_reads_only_parameters(expr: &telos_ast::ast::Expr, params: &telos_ast::ast::ClosureParameters) -> bool {
    use telos_ast::ast::Expr;
    match expr {
        Expr::Char { .. } | Expr::Int { .. } | Expr::Float { .. } | Expr::Imaginary { .. } | Expr::String { .. } | Expr::Boolean { .. } | Expr::Symbol(_) => {
            true
        }
        Expr::Var { value, .. } => params.fixed.iter().any(|parameter| parameter.name == *value),
        // Removing a real block frame changes traceback provenance if the
        // inlined body can raise. Until inline-origin metadata exists, keep
        // the executable lane to leaves that cannot perform user/runtime
        // operations after argument evaluation.
        _ => false,
    }
}

fn higher_order_block_specializations(program: &telos_ast::ast::Program) -> BTreeMap<SourceRange, HigherOrderBlockSpecializationSpec> {
    let mut sink = HigherOrderBlockSpecializationSink::default();
    collect_anonymous_product_statements(&program.statements, &mut sink);
    sink.specs
}

fn collect_anonymous_product_expr<S: AstSiteSink>(expr: &telos_ast::ast::Expr, out: &mut S) {
    use telos_ast::ast::{BracketLiteralElement, Expr, MapLiteralEntry, RecordLiteralEntry, SetLiteralEntry, TupleLiteralEntry};
    match expr {
        Expr::TupleLiteral(tuple) => {
            let mut positional_len = 0u32;
            let mut labels = Vec::new();
            let mut component_ranges = Vec::new();
            let mut eligible = true;
            for entry in &tuple.entries {
                match entry {
                    TupleLiteralEntry::Positional { expr, range } => {
                        positional_len = positional_len.saturating_add(1);
                        let _ = range;
                        component_ranges.push(expr.range());
                        collect_anonymous_product_expr(expr, out);
                    }
                    TupleLiteralEntry::Labeled { label, value, range } => {
                        let Some(label) = static_product_label(label) else {
                            eligible = false;
                            if let telos_ast::ast::ProductLabel::Computed { expr, .. } = label {
                                collect_anonymous_product_expr(expr, out);
                            }
                            collect_anonymous_product_expr(value, out);
                            continue;
                        };
                        labels.push(label);
                        let _ = range;
                        component_ranges.push(value.range());
                        collect_anonymous_product_expr(value, out);
                    }
                    TupleLiteralEntry::Expand { expr, .. } => {
                        eligible = false;
                        collect_anonymous_product_expr(expr, out);
                    }
                }
            }
            if eligible {
                out.push(AnonymousProductSource::Tuple {
                    range: tuple.range,
                    positional_len,
                    labels,
                    component_ranges,
                });
            }
        }
        Expr::RecordLiteral(record) => {
            let mut labels = Vec::new();
            let mut component_ranges = Vec::new();
            let mut eligible = true;
            for entry in &record.entries {
                match entry {
                    RecordLiteralEntry::Field(field) => {
                        let Some(label) = static_product_label(&field.label) else {
                            eligible = false;
                            continue;
                        };
                        labels.push(label);
                        component_ranges.push(field.value.range());
                        collect_anonymous_product_expr(&field.value, out);
                    }
                    RecordLiteralEntry::Expansion { expr, .. } => {
                        eligible = false;
                        collect_anonymous_product_expr(expr, out);
                    }
                }
            }
            if eligible {
                out.push(AnonymousProductSource::Record {
                    range: record.range,
                    labels,
                    component_ranges,
                });
            }
        }
        Expr::Assignment(e) => {
            collect_anonymous_product_expr(&e.name, out);
            collect_anonymous_product_expr(&e.value, out);
        }
        Expr::Range(e) => {
            if let Some(lower) = &e.lower {
                collect_anonymous_product_expr(lower, out);
            }
            if let Some(upper) = &e.upper {
                collect_anonymous_product_expr(upper, out);
            }
        }
        Expr::Unary(e) => collect_anonymous_product_expr(&e.expr, out),
        Expr::Binary(e) => {
            collect_anonymous_product_expr(&e.left, out);
            collect_anonymous_product_expr(&e.right, out);
        }
        Expr::ComparisonChain(e) => e.operands.iter().for_each(|operand| collect_anonymous_product_expr(operand, out)),
        Expr::IfLet(e) => {
            collect_anonymous_product_expr(&e.value, out);
            collect_anonymous_product_expr(&e.then_branch, out);
            if let Some(branch) = &e.else_branch {
                collect_anonymous_product_expr(branch, out);
            }
        }
        Expr::If(e) => {
            collect_anonymous_product_expr(&e.condition, out);
            collect_anonymous_product_expr(&e.then_branch, out);
            if let Some(branch) = &e.else_branch {
                collect_anonymous_product_expr(branch, out);
            }
        }
        Expr::WhileLet(e) => {
            collect_anonymous_product_expr(&e.value, out);
            collect_anonymous_product_expr(&e.body, out);
        }
        Expr::While(e) => {
            collect_anonymous_product_expr(&e.condition, out);
            collect_anonymous_product_expr(&e.body, out);
        }
        Expr::LexicalBlock(block) => collect_anonymous_product_statements(&block.body, out),
        Expr::Let(e) => {
            collect_anonymous_product_expr(&e.initializer, out);
            collect_anonymous_product_expr(&e.body, out);
        }
        Expr::UnqualifiedCall(e) => {
            let mut positional_len = 0u32;
            let mut labels = Vec::new();
            let mut component_ranges = Vec::new();
            let mut eligible = true;
            for arg in &e.args {
                match arg {
                    telos_ast::ast::PackItem::Positional { expr, .. } => {
                        positional_len = positional_len.saturating_add(1);
                        component_ranges.push(expr.range());
                    }
                    telos_ast::ast::PackItem::Labeled { label, value, .. } => {
                        let label_str = match label {
                            telos_ast::ast::PackLabel::Static { text, .. } => Some(text.clone().into_boxed_str()),
                            telos_ast::ast::PackLabel::Computed { .. } => None,
                        };
                        let Some(label_str) = label_str else {
                            eligible = false;
                            continue;
                        };
                        labels.push(label_str);
                        component_ranges.push(value.range());
                    }
                    telos_ast::ast::PackItem::Expand { .. } => {
                        eligible = false;
                        break;
                    }
                }
            }
            if eligible {
                out.push(AnonymousProductSource::Pack {
                    range: e.range,
                    positional_len,
                    labels,
                    component_ranges,
                });
            }
            collect_anonymous_product_pack(&e.args, out);
        }
        Expr::MethodCall(e) => {
            collect_anonymous_product_expr(&e.object, out);
            collect_anonymous_product_pack(&e.args, out);
        }
        Expr::GetProperty(e) => collect_anonymous_product_expr(&e.object, out),
        Expr::SetProperty(e) => {
            collect_anonymous_product_expr(&e.object, out);
            collect_anonymous_product_expr(&e.value, out);
        }
        Expr::Index(e) => {
            collect_anonymous_product_expr(&e.object, out);
            collect_anonymous_product_pack(&e.args, out);
        }
        Expr::SetIndex(e) => {
            collect_anonymous_product_expr(&e.object, out);
            collect_anonymous_product_pack(&e.args, out);
            collect_anonymous_product_expr(&e.value, out);
        }
        Expr::Block(e) => {
            out.record_block(e);
            collect_anonymous_product_statements(&e.body, out);
        }
        Expr::AssociatedLookup(e) => collect_anonymous_product_expr(&e.receiver, out),
        Expr::AssociatedInvoke(e) => {
            collect_anonymous_product_expr(&e.receiver, out);
            collect_anonymous_product_pack(&e.args, out);
        }
        Expr::CallableReference(e) => match &e.target {
            telos_ast::ast::CallableReferenceTarget::Bound { receiver, .. }
            | telos_ast::ast::CallableReferenceTarget::Unbound { receiver, .. }
            | telos_ast::ast::CallableReferenceTarget::Associated { receiver, .. } => collect_anonymous_product_expr(receiver, out),
            telos_ast::ast::CallableReferenceTarget::PrimaryDataConstructor { receiver, .. } => collect_anonymous_product_expr(receiver, out),
        },
        Expr::RecordConstruction(e) => e.entries.iter().for_each(|entry| collect_anonymous_product_expr(&entry.value, out)),
        Expr::MapLiteral(e) => e.entries.iter().for_each(|entry| match entry {
            MapLiteralEntry::Association { key, value, .. } => {
                if let telos_ast::ast::MapLiteralKey::Computed { expr, .. } = key {
                    collect_anonymous_product_expr(expr, out);
                }
                collect_anonymous_product_expr(value, out);
            }
            MapLiteralEntry::Expansion { expr, .. } => collect_anonymous_product_expr(expr, out),
        }),
        Expr::SetLiteral(e) => e.entries.iter().for_each(|entry| match entry {
            SetLiteralEntry::Element { expr, .. } | SetLiteralEntry::Expansion { expr, .. } => collect_anonymous_product_expr(expr, out),
        }),
        Expr::BracketLiteral(e) => e.elements.iter().for_each(|entry| match entry {
            BracketLiteralElement::Element { expr, .. } | BracketLiteralElement::Expansion { expr, .. } => collect_anonymous_product_expr(expr, out),
        }),
        Expr::Match(e) => {
            collect_anonymous_product_expr(&e.value, out);
            e.arms.iter().for_each(|arm| match &arm.branch {
                telos_ast::ast::MatchArmBody::Expression(expr) => collect_anonymous_product_expr(expr, out),
                telos_ast::ast::MatchArmBody::Block(block) => collect_anonymous_product_statements(&block.body, out),
            });
        }
        Expr::Int { .. }
        | Expr::Float { .. }
        | Expr::Imaginary { .. }
        | Expr::String { .. }
        | Expr::Char { .. }
        | Expr::Boolean { .. }
        | Expr::Var { .. }
        | Expr::Field { .. }
        | Expr::SelfVar { .. }
        | Expr::SelfClass { .. }
        | Expr::CurrentModule { .. }
        | Expr::CatchAllTarget { .. }
        | Expr::SuperVar { .. }
        | Expr::Ellipsis { .. }
        | Expr::Symbol(_)
        | Expr::TypeForm(_)
        | Expr::Membership(_)
        | Expr::IsMembership(_) => {}
        Expr::TypeTest(e) => collect_anonymous_product_expr(&e.subject, out),
        Expr::MatchTest(e) => collect_anonymous_product_expr(&e.subject, out),
    }
}

fn collect_anonymous_product_pack<S: AstSiteSink>(items: &[telos_ast::ast::PackItem], out: &mut S) {
    for item in items {
        match item {
            telos_ast::ast::PackItem::Positional { expr, .. }
            | telos_ast::ast::PackItem::Expand { expr, .. }
            | telos_ast::ast::PackItem::Labeled { value: expr, .. } => collect_anonymous_product_expr(expr, out),
        }
    }
}

#[allow(deprecated)]
fn collect_anonymous_product_statements<S: AstSiteSink>(statements: &[telos_ast::ast::Statement], out: &mut S) {
    use telos_ast::ast::{ClassMember, Statement};
    for statement in statements {
        match statement {
            Statement::Let(binding) => {
                if let Some(value) = &binding.value {
                    collect_anonymous_product_expr(value, out);
                }
            }
            Statement::Return(return_statement) => {
                if let Some(value) = &return_statement.value {
                    collect_anonymous_product_expr(value, out);
                }
            }
            Statement::Expr { expr, .. } | Statement::Throw { expr, .. } => collect_anonymous_product_expr(expr, out),
            Statement::For(for_statement) => {
                for lane in &for_statement.lanes {
                    collect_anonymous_product_expr(&lane.iter, out);
                }
                collect_anonymous_product_expr(&for_statement.body, out);
            }
            Statement::Class(class) => {
                for invariant in &class.invariants {
                    collect_anonymous_product_expr(&invariant.0, out);
                }
                for member in &class.members {
                    match member {
                        ClassMember::Method(method) => {
                            collect_anonymous_product_body(&method.body, out);
                        }
                        ClassMember::Initializer(initializer) => {
                            collect_anonymous_product_body(&initializer.body, out);
                        }
                        ClassMember::Getter(getter) => {
                            collect_anonymous_product_body(&getter.body, out);
                        }
                        ClassMember::Setter(setter) => {
                            collect_anonymous_product_body(&setter.body, out);
                        }
                        ClassMember::Index(index) => {
                            collect_anonymous_product_body(&index.body, out);
                        }
                        ClassMember::Field(field) => {
                            if let Some(default) = &field.default {
                                collect_anonymous_product_expr(default, out);
                            }
                        }
                        ClassMember::StoredProperty(property) => {
                            if let Some(default) = &property.default {
                                collect_anonymous_product_expr(default, out);
                            }
                        }
                        ClassMember::Delegation(_) => {}
                        ClassMember::TypeMember(_) => {}
                    }
                }
            }
            Statement::Impl(impl_def) => {
                for impl_member in &impl_def.members {
                    if let Some(member) = impl_member.behavior() {
                        collect_behavior_member(member, out);
                    }
                }
            }
            Statement::Trait(trait_def) if out.include_declarations() => {
                for trait_member in &trait_def.members {
                    if let telos_ast::ast::TraitMember::Behavior(member) = trait_member {
                        collect_behavior_member(member, out);
                    }
                }
            }
            Statement::Function(function) if out.include_declarations() => {
                collect_behavior_member(function.behavior(), out);
            }
            Statement::TypeAlias(_)
            | Statement::TypeDefinition(_)
            | Statement::Data(_)
            | Statement::Trait(_)
            | Statement::Protocol(_)
            | Statement::Function(_)
            | Statement::Break { .. }
            | Statement::Continue { .. }
            | Statement::Semicolon { .. }
            | Statement::Export(_) => {}
        }
    }
}

fn collect_behavior_member<S: AstSiteSink>(member: &telos_ast::ast::BehaviorMember, out: &mut S) {
    match member {
        telos_ast::ast::BehaviorMember::Method(method) => collect_anonymous_product_body(&method.body, out),
        telos_ast::ast::BehaviorMember::Getter(getter) => collect_anonymous_product_body(&getter.body, out),
        telos_ast::ast::BehaviorMember::Setter(setter) => collect_anonymous_product_body(&setter.body, out),
        telos_ast::ast::BehaviorMember::Index(index) => collect_anonymous_product_body(&index.body, out),
    }
}

fn collect_anonymous_product_body<S: AstSiteSink>(body: &MemberBody, out: &mut S) {
    match body {
        MemberBody::Block(statements) => collect_anonymous_product_statements(statements, out),
        MemberBody::Expression(expression) => collect_anonymous_product_expr(expression, out),
        MemberBody::Declaration => {}
    }
}

fn runtime_type_recipe_for(store: &telos_semantic::types::store::TypeStore, ty: TypeId, runtime_type: RuntimeTypeRef) -> RuntimeTypeRecipe {
    if telos_semantic::checker::associated::contains_type_parameter_through_projections(store, ty) {
        RuntimeTypeRecipe::Template(runtime_type)
    } else {
        RuntimeTypeRecipe::Closed(runtime_type)
    }
}

fn collect_module_expression_types_from_analyses(
    module_analyses: &[(&telos_semantic::identity::CallableId, &Arc<telos_semantic::checker::CallableAnalysis>)],
) -> BTreeMap<SourceRange, Option<TypeId>> {
    let mut expression_facts = BTreeMap::<SourceRange, Option<TypeId>>::new();
    for (_, analysis) in module_analyses {
        for expression in analysis.expressions.values() {
            expression_facts
                .entry(expression.range)
                .and_modify(|fact| {
                    *fact = (*fact).or_else(|| expression.knowledge.ty());
                })
                .or_insert_with(|| expression.knowledge.ty());
        }
    }
    expression_facts
}

fn collect_module_expression_types(module: &ModuleId, snapshot: &SemanticSnapshot) -> BTreeMap<SourceRange, Option<TypeId>> {
    let module_analyses: Vec<_> = snapshot
        .executable_analyses()
        .filter(|(callable, _)| callable.owner.module() == module)
        .collect();
    collect_module_expression_types_from_analyses(&module_analyses)
}

/// Returns exportable semantic `Callable` type roots needed by `Expr::Block` literals.
pub fn block_literal_type_roots(module: &ModuleId, snapshot: &SemanticSnapshot, program: &telos_ast::ast::Program) -> Vec<(SourceRange, TypeId)> {
    let mut sink = BlockRangeSink::default();
    collect_anonymous_product_statements(&program.statements, &mut sink);
    if sink.ranges.is_empty() {
        return Vec::new();
    }
    let expression_facts = collect_module_expression_types(module, snapshot);
    let mut roots = Vec::new();
    for range in sink.ranges {
        if let Some(ty) = expression_facts.get(&range).copied().flatten()
            && matches!(snapshot.store.get(ty), telos_semantic::types::store::TypeData::Callable(_))
            && telos_semantic::metadata::export::MetadataExporter::is_type_form_exportable(&snapshot.store, ty)
        {
            roots.push((range, ty));
        }
    }
    roots
}

pub(crate) fn block_literal_type_roots_for_analyses(
    snapshot: &SemanticSnapshot,
    program: &telos_ast::ast::Program,
    module_analyses: &[(&telos_semantic::identity::CallableId, &Arc<telos_semantic::checker::CallableAnalysis>)],
) -> Vec<(SourceRange, TypeId)> {
    let mut sink = BlockRangeSink::default();
    collect_anonymous_product_statements(&program.statements, &mut sink);
    if sink.ranges.is_empty() {
        return Vec::new();
    }
    let expression_facts = collect_module_expression_types_from_analyses(module_analyses);
    let mut roots = Vec::new();
    for range in sink.ranges {
        if let Some(ty) = expression_facts.get(&range).copied().flatten()
            && matches!(snapshot.store.get(ty), telos_semantic::types::store::TypeData::Callable(_))
            && telos_semantic::metadata::export::MetadataExporter::is_type_form_exportable(&snapshot.store, ty)
        {
            roots.push((range, ty));
        }
    }
    roots
}

/// Collects only direct module-body product expressions. Callable bodies are
/// analyzed separately and are intentionally left on the conservative dynamic
/// path until their callable-local expression attachment is available here.
#[allow(dead_code)]
fn collect_anonymous_product_module_roots(program: &telos_ast::ast::Program) -> Vec<AnonymousProductSource> {
    let mut out = Vec::new();
    for statement in &program.statements {
        let expression = match statement {
            telos_ast::ast::Statement::Let(binding) => binding.value.as_ref(),
            telos_ast::ast::Statement::Return(return_statement) => return_statement.value.as_ref(),
            telos_ast::ast::Statement::Expr { expr, .. } | telos_ast::ast::Statement::Throw { expr, .. } => Some(expr),
            _ => None,
        };
        let Some(expression) = expression else { continue };
        match expression {
            telos_ast::ast::Expr::TupleLiteral(tuple) if tuple.entries.iter().all(|entry| {
                matches!(entry, telos_ast::ast::TupleLiteralEntry::Positional { .. } | telos_ast::ast::TupleLiteralEntry::Labeled {
                    label: telos_ast::ast::ProductLabel::Static { .. }, ..
                })
            }) => {
                let positional_len = tuple.entries.iter().filter(|entry| matches!(entry, telos_ast::ast::TupleLiteralEntry::Positional { .. })).count() as u32;
                let labels = tuple
                    .entries
                    .iter()
                    .filter_map(|entry| match entry {
                        telos_ast::ast::TupleLiteralEntry::Labeled { label, .. } => static_product_label(label),
                        _ => None,
                    })
                    .collect();
                let component_ranges = tuple
                    .entries
                    .iter()
                    .map(|entry| match entry {
                        telos_ast::ast::TupleLiteralEntry::Positional { expr, .. } => expr.range(),
                        telos_ast::ast::TupleLiteralEntry::Labeled { value, .. } => value.range(),
                        telos_ast::ast::TupleLiteralEntry::Expand { .. } => unreachable!(),
                    })
                    .collect();
                out.push(AnonymousProductSource::Tuple { range: tuple.range, positional_len, labels, component_ranges });
            }
            telos_ast::ast::Expr::RecordLiteral(record) if record.entries.iter().all(|entry| {
                matches!(entry, telos_ast::ast::RecordLiteralEntry::Field(field) if matches!(field.label, telos_ast::ast::ProductLabel::Static { .. }))
            }) => {
                let mut labels = Vec::new();
                let mut component_ranges = Vec::new();
                for entry in &record.entries {
                    let telos_ast::ast::RecordLiteralEntry::Field(field) = entry else { unreachable!() };
                    let Some(label) = static_product_label(&field.label) else { unreachable!() };
                    labels.push(label);
                    component_ranges.push(field.value.range());
                }
                out.push(AnonymousProductSource::Record { range: record.range, labels, component_ranges });
            }
            _ => {}
        }
    }
    out
}

fn canonical_pack_construction_ranges(module: &ModuleId, snapshot: &SemanticSnapshot) -> BTreeSet<SourceRange> {
    snapshot
        .callable_analyses
        .iter()
        .filter(|(callable, _)| callable.owner.module() == module)
        .flat_map(|(_, analysis)| {
            analysis.associated_resolutions.iter().filter_map(|(expression, resolution)| {
                let AssociatedResolutionKind::StaticInvoke {
                    target: InvocationTargetId::DataConstructor(constructor),
                    ..
                } = &resolution.kind
                else {
                    return None;
                };
                (snapshot.declarations.intrinsic_runtime_owner(&constructor.owner) == Some(telos_semantic::declarations::IntrinsicRuntimeOwner::Pack))
                    .then(|| analysis.expressions.get(expression).map(|expression| expression.range))
                    .flatten()
            })
        })
        .collect()
}

fn project_tuple_constructions(
    module_analyses: &[(&telos_semantic::identity::CallableId, &Arc<telos_semantic::checker::CallableAnalysis>)],
) -> Result<BTreeMap<SourceRange, Arc<telos_semantic::checker::TupleConstructionResolution>>, ProjectionError> {
    let mut projected = BTreeMap::new();
    for (_, analysis) in module_analyses {
        for (expression_id, construction) in analysis.tuple_constructions.iter() {
            if construction.source_expression != *expression_id {
                return Err(ProjectionError::StaticDataProjection(
                    "Tuple construction authority has mismatched expression identity".into(),
                ));
            }
            let Some(expression) = analysis.expressions.get(expression_id) else {
                return Err(ProjectionError::StaticDataProjection(
                    "Tuple construction authority references a missing checked expression".into(),
                ));
            };
            if expression.range != construction.source_range {
                return Err(ProjectionError::StaticDataProjection(
                    "Tuple construction authority has mismatched source coordinates".into(),
                ));
            }
            let candidate = Arc::new(construction.clone());
            if let Some(previous) = projected.insert(construction.source_range, candidate.clone())
                && previous.as_ref() != candidate.as_ref()
            {
                return Err(ProjectionError::StaticDataProjection(format!(
                    "conflicting Tuple construction authority at {:?}",
                    construction.source_range
                )));
            }
        }
    }
    Ok(projected)
}

fn project_anonymous_products(
    module: &ModuleId,
    snapshot: &SemanticSnapshot,
    program: &telos_ast::ast::Program,
    runtime_type_roots: &BTreeMap<SourceRange, RuntimeTypeRef>,
    module_analyses: &[(&telos_semantic::identity::CallableId, &Arc<telos_semantic::checker::CallableAnalysis>)],
    tuple_constructions: &BTreeMap<SourceRange, Arc<telos_semantic::checker::TupleConstructionResolution>>,
) -> BTreeMap<SourceRange, Arc<AnonymousProductConstructionLoweringSpec>> {
    let mut sources = Vec::new();
    collect_anonymous_product_statements(&program.statements, &mut sources);
    let expression_facts = collect_module_expression_types_from_analyses(module_analyses);
    let pack_sites = canonical_pack_construction_ranges(module, snapshot);
    let mut projected = BTreeMap::new();

    for source in sources {
        let (range, component_ranges, kind, type_id) = match &source {
            AnonymousProductSource::Tuple { range, component_ranges, .. } => {
                let Some(type_id) = expression_facts.get(range).copied().flatten() else {
                    continue;
                };
                (*range, component_ranges.clone(), 0u8, type_id)
            }
            AnonymousProductSource::Record { range, component_ranges, .. } => {
                let Some(type_id) = expression_facts.get(range).copied().flatten() else {
                    continue;
                };
                (*range, component_ranges.clone(), 1u8, type_id)
            }
            AnonymousProductSource::Pack { range, component_ranges, .. } => {
                if !pack_sites.contains(range) {
                    continue;
                }
                let Some(type_id) = expression_facts.get(range).copied().flatten() else {
                    continue;
                };
                (*range, component_ranges.clone(), 2u8, type_id)
            }
        };
        let Some(runtime_type) = runtime_type_roots.get(&range).copied() else {
            continue;
        };
        let type_recipe = if telos_semantic::checker::associated::contains_type_parameter_through_projections(&snapshot.store, type_id) {
            RuntimeTypeRecipe::Template(runtime_type)
        } else {
            RuntimeTypeRecipe::Closed(runtime_type)
        };
        let spec = if kind == 0 {
            let AnonymousProductSource::Tuple { .. } = source else { unreachable!() };
            let Some(construction) = tuple_constructions.get(&range) else {
                continue;
            };
            if construction.result_type != Some(type_id) || construction.contributions.len() != component_ranges.len() {
                continue;
            }
            let mut positional_len = 0u32;
            let mut labels = Vec::new();
            let mut statically_layoutable = true;
            for contribution in construction.contributions.iter() {
                match contribution {
                    telos_semantic::checker::TupleConstructionContribution::Positional { .. } => {
                        let Some(next) = positional_len.checked_add(1) else {
                            statically_layoutable = false;
                            break;
                        };
                        positional_len = next;
                    }
                    telos_semantic::checker::TupleConstructionContribution::Labeled {
                        label: telos_semantic::checker::TupleConstructionLabelEvidence::Exact { symbol, key_expression: None },
                        ..
                    } => labels.push(symbol.clone()),
                    _ => {
                        // Computed labels must still execute their key expression, and
                        // expansions require the checked builder path.
                        statically_layoutable = false;
                        break;
                    }
                }
            }
            if !statically_layoutable {
                continue;
            }
            let telos_semantic::types::store::TypeData::Tuple(tuple) = snapshot.store.get(type_id) else {
                continue;
            };
            if tuple.elements.len() != component_ranges.len() || tuple.elements.len() != (positional_len as usize + labels.len()) {
                continue;
            }
            AnonymousProductConstructionLoweringSpec {
                kind: AnonymousProductConstructionKind::Tuple {
                    positional_len,
                    labels: labels.into_boxed_slice(),
                },
                layout: crate::product::ProductLayoutSpec::new(
                    tuple
                        .elements
                        .iter()
                        .enumerate()
                        .map(|(index, element)| crate::product::ProductComponentSpec {
                            logical_index: index as u32,
                            repr: project_slot_repr_type(element.ty, &snapshot.store),
                        })
                        .collect(),
                ),
                type_recipe,
            }
        } else if kind == 1 {
            let AnonymousProductSource::Record { labels, .. } = source else {
                unreachable!()
            };
            let telos_semantic::types::store::TypeData::Record(row_id) = snapshot.store.get(type_id) else {
                continue;
            };
            let row = snapshot.store.record_row(*row_id);
            if !matches!(row.tail, telos_semantic::types::row::RecordRowTail::Closed) || row.fields.len() != labels.len() {
                continue;
            }
            let mut source_to_logical = Vec::with_capacity(labels.len());
            for label in &labels {
                let key = telos_semantic::field_key::FieldKey::symbol(label.as_ref());
                let Ok(index) = row.fields.binary_search_by(|field| field.key.canonical_cmp(&key)) else {
                    source_to_logical.clear();
                    break;
                };
                source_to_logical.push(index as u32);
            }
            if source_to_logical.len() != labels.len() || {
                let mut seen = BTreeSet::new();
                source_to_logical.iter().any(|index| !seen.insert(*index))
            } {
                continue;
            }
            let logical_keys = row.fields.iter().map(|field| field.key.clone()).collect::<Vec<_>>();
            AnonymousProductConstructionLoweringSpec {
                kind: AnonymousProductConstructionKind::Record {
                    logical_keys: logical_keys.into_boxed_slice(),
                    source_to_logical: source_to_logical.into_boxed_slice(),
                },
                layout: crate::product::ProductLayoutSpec::new(
                    row.fields
                        .iter()
                        .enumerate()
                        .map(|(index, field)| crate::product::ProductComponentSpec {
                            logical_index: index as u32,
                            repr: project_slot_repr_type(field.ty, &snapshot.store),
                        })
                        .collect(),
                ),
                type_recipe,
            }
        } else {
            let AnonymousProductSource::Pack { positional_len, labels, .. } = source else {
                unreachable!()
            };
            let telos_semantic::types::store::TypeData::Pack(pack) = snapshot.store.get(type_id) else {
                continue;
            };
            if pack.elements.len() != component_ranges.len() || pack.elements.len() != (positional_len as usize + labels.len()) {
                continue;
            }
            AnonymousProductConstructionLoweringSpec {
                kind: AnonymousProductConstructionKind::Pack {
                    positional_len,
                    labels: labels.into_boxed_slice(),
                },
                layout: crate::product::ProductLayoutSpec::new(
                    pack.elements
                        .iter()
                        .enumerate()
                        .map(|(index, element)| crate::product::ProductComponentSpec {
                            logical_index: index as u32,
                            repr: project_slot_repr_type(element.ty, &snapshot.store),
                        })
                        .collect(),
                ),
                type_recipe,
            }
        };
        projected.insert(range, Arc::new(spec));
    }
    projected
}

/// Returns the semantic type roots needed by runtime product descriptors.
/// The compiler uses these roots to build metadata-backed runtime references;
/// it does not reconstruct product types from AST payloads.
pub fn anonymous_product_type_roots(module: &ModuleId, snapshot: &SemanticSnapshot, program: &telos_ast::ast::Program) -> Vec<(SourceRange, TypeId)> {
    let module_analyses: Vec<_> = snapshot
        .executable_analyses()
        .filter(|(callable, _)| callable.owner.module() == module)
        .collect();
    anonymous_product_type_roots_for_analyses(module, snapshot, program, &module_analyses)
}

pub(crate) fn anonymous_product_type_roots_for_analyses(
    module: &ModuleId,
    snapshot: &SemanticSnapshot,
    program: &telos_ast::ast::Program,
    module_analyses: &[(&telos_semantic::identity::CallableId, &Arc<telos_semantic::checker::CallableAnalysis>)],
) -> Vec<(SourceRange, TypeId)> {
    let mut sources = Vec::new();
    collect_anonymous_product_statements(&program.statements, &mut sources);
    let expression_facts = collect_module_expression_types_from_analyses(module_analyses);
    let pack_sites = canonical_pack_construction_ranges(module, snapshot);
    sources
        .into_iter()
        .filter_map(|source| {
            if let AnonymousProductSource::Pack { range, .. } = &source {
                if !pack_sites.contains(range) {
                    return None;
                }
            }
            let (range, component_count) = match &source {
                AnonymousProductSource::Tuple { range, component_ranges, .. }
                | AnonymousProductSource::Record { range, component_ranges, .. }
                | AnonymousProductSource::Pack { range, component_ranges, .. } => (*range, component_ranges.len()),
            };
            let ty = expression_facts.get(&range).copied().flatten()?;
            match snapshot.store.get(ty) {
                TypeData::Tuple(tuple) if tuple.elements.len() == component_count => Some((range, ty)),
                TypeData::Record(row_id) => {
                    let row = snapshot.store.record_row(*row_id);
                    if matches!(row.tail, telos_semantic::types::row::RecordRowTail::Closed) && row.fields.len() == component_count {
                        Some((range, ty))
                    } else {
                        None
                    }
                }
                TypeData::Pack(pack) if pack.elements.len() == component_count => Some((range, ty)),
                _ => None,
            }
        })
        .collect()
}

fn data_constructor_result_type(snapshot: &SemanticSnapshot, constructor: &DataConstructorId, callable_type: TypeId) -> Result<TypeId, ProjectionError> {
    match snapshot.store.get(callable_type) {
        TypeData::Callable(call) => Ok(call.return_type),
        _ => snapshot
            .data_semantics
            .data_info(&constructor.owner)
            .map(|info| info.constructor.result_type_template)
            .ok_or_else(|| ProjectionError::MissingDataMetadata(constructor.owner.clone())),
    }
}

fn push_data_construction_root(ty: TypeId, seen: &mut BTreeSet<TypeId>, roots: &mut Vec<TypeId>) {
    // TypeId is a store-local coordinate. It is valid for duplicate detection
    // within one snapshot, but must never determine portable runtime-root order.
    if seen.insert(ty) {
        roots.push(ty);
    }
}

fn push_variant_construction_root(ty: TypeId, snapshot: &SemanticSnapshot, seen: &mut BTreeSet<TypeId>, roots: &mut Vec<TypeId>) {
    if telos_semantic::metadata::export::MetadataExporter::is_type_form_exportable(&snapshot.store, ty) {
        push_data_construction_root(ty, seen, roots);
    }
}

fn collect_associated_data_construction_roots(
    resolution: &AssociatedResolution,
    snapshot: &SemanticSnapshot,
    seen: &mut BTreeSet<TypeId>,
    roots: &mut Vec<TypeId>,
) -> Result<(), ProjectionError> {
    match &resolution.kind {
        AssociatedResolutionKind::ExactValue {
            member: AssociatedMemberId::DataConstructor(_),
            value_type,
        } => {
            push_data_construction_root(*value_type, seen, roots);
        }
        AssociatedResolutionKind::ExactValue {
            member: AssociatedMemberId::Variant(_),
            value_type,
        } => {
            push_variant_construction_root(*value_type, snapshot, seen, roots);
        }
        AssociatedResolutionKind::ExactCallable {
            target: InvocationTargetId::DataConstructor(constructor),
            callable_type,
            ..
        } => {
            let result_type = data_constructor_result_type(snapshot, constructor, *callable_type)?;
            push_data_construction_root(result_type, seen, roots);
        }
        AssociatedResolutionKind::ExactCallable {
            target: InvocationTargetId::VariantConstructor(_),
            callable_type,
            ..
        } => {
            let result_type = match snapshot.store.get(*callable_type) {
                telos_semantic::types::store::TypeData::Callable(call) => call.return_type,
                _ => *callable_type,
            };
            push_variant_construction_root(result_type, snapshot, seen, roots);
        }
        AssociatedResolutionKind::Family { members, .. } => {
            for member in members.iter() {
                let constructor = match (&member.member, &member.target) {
                    (AssociatedMemberId::DataConstructor(constructor), _) => Some(constructor),
                    (_, Some(InvocationTargetId::DataConstructor(constructor))) => Some(constructor),
                    _ => None,
                };
                if let Some(constructor) = constructor {
                    let result_type = data_constructor_result_type(snapshot, constructor, member.value_type)?;
                    push_data_construction_root(result_type, seen, roots);
                } else if matches!((&member.member, &member.target), (AssociatedMemberId::Variant(_), None)) {
                    push_variant_construction_root(member.value_type, snapshot, seen, roots);
                } else if matches!(&member.target, Some(InvocationTargetId::VariantConstructor(_))) {
                    let result_type = match snapshot.store.get(member.value_type) {
                        telos_semantic::types::store::TypeData::Callable(call) => call.return_type,
                        _ => member.value_type,
                    };
                    push_variant_construction_root(result_type, snapshot, seen, roots);
                }
            }
        }
        AssociatedResolutionKind::StaticInvoke {
            target: InvocationTargetId::DataConstructor(_),
            result_type,
            ..
        } => {
            push_data_construction_root(*result_type, seen, roots);
        }
        AssociatedResolutionKind::StaticInvoke {
            target: InvocationTargetId::VariantConstructor(_),
            result_type,
            ..
        } => {
            push_variant_construction_root(*result_type, snapshot, seen, roots);
        }
        AssociatedResolutionKind::DynamicInvoke { candidates, .. } => {
            for candidate in candidates.iter() {
                if let Some(InvocationTargetId::DataConstructor(constructor)) = &candidate.target {
                    let result_type = data_constructor_result_type(snapshot, constructor, candidate.value_type)?;
                    push_data_construction_root(result_type, seen, roots);
                }
            }
        }
        _ => {}
    }
    Ok(())
}

/// Canonical nominal atoms needed by this module's route-miss diagnostics.
/// Ordering is based on declaration identity, never store-local type IDs.
pub fn route_expected_type_roots(module: &ModuleId, snapshot: &SemanticSnapshot) -> Vec<TypeId> {
    let mut atoms = BTreeMap::<DeclarationId, TypeId>::new();
    let mut collect = |route: &telos_semantic::routes::DeclaredRouteSet| {
        if route.entry.module() == module {
            collect_route_expected_atoms(&route.expected_slots, snapshot, &mut atoms);
        }
    };
    for (declaration, surface) in snapshot.surfaces.iter() {
        if &declaration.module != module {
            continue;
        }
        for side in [telos_semantic::identity::DispatchSide::Instance, telos_semantic::identity::DispatchSide::Class] {
            for signature in surface.surface(side).callable_signatures.values() {
                if let Some(route) = signature.route.as_ref() {
                    collect(route);
                }
            }
        }
    }
    for route in snapshot.module_routes.values() {
        collect(route);
    }
    atoms.into_values().collect()
}

/// Receiver-relative routes can need atoms from a parent module even when
/// the receiver has no declared route row of its own.
pub(crate) fn effective_route_expected_type_roots(module: &ModuleId, snapshot: &SemanticSnapshot) -> Vec<TypeId> {
    let mut atoms = BTreeMap::new();
    for (receiver, _) in snapshot.surfaces.iter().filter(|(receiver, _)| &receiver.module == module) {
        for side in [telos_semantic::identity::DispatchSide::Instance, telos_semantic::identity::DispatchSide::Class] {
            for route in snapshot.dispatch.effective_routes_for(receiver, side) {
                collect_route_expected_atoms(&route.expected_slots, snapshot, &mut atoms);
            }
        }
    }
    atoms.into_values().collect()
}

fn collect_route_expected_atoms(slots: &[telos_semantic::routes::RouteExpectedSlot], snapshot: &SemanticSnapshot, atoms: &mut BTreeMap<DeclarationId, TypeId>) {
    for atom in slots.iter().flat_map(|slot| slot.atoms.iter()) {
        if let TypeData::Nominal { declaration } = snapshot.store.get(atom.ty) {
            atoms.insert(declaration.clone(), atom.ty);
        }
    }
}

/// Stable module-local key for a certified route expected-type atom.
pub(crate) fn route_expected_runtime_root_key(ordinal: usize) -> String {
    format!("route-expected-{ordinal}")
}

/// Select the checked contextual callable only for a singleton ordinary
/// canonical Tuple acquisition. Otherwise retain the nominal Family type.
fn retained_bound_family_type(
    snapshot: &SemanticSnapshot,
    family_type: TypeId,
    spec: &BehavioralFamilySpec,
    members: &[telos_semantic::checker::associated::BoundBehavioralMember],
    expression_type: Option<TypeId>,
) -> Result<TypeId, ProjectionError> {
    let Some(ty) = expression_type else {
        return Ok(family_type);
    };
    if telos_semantic::types::family::bound_family_fragment(&snapshot.store, ty).is_some() {
        return Ok(ty);
    }
    if !matches!(snapshot.store.get(ty), TypeData::Callable(_)) {
        return Ok(family_type);
    }
    use telos_semantic::core_surface::tuple_calls::{self, CanonicalTupleCallOperation};
    let (BehavioralFamilySpec::Exact(selector), [member]) = (spec, members) else {
        return Err(ProjectionError::InvalidCallableReferenceSpec);
    };
    let InvocationTargetId::Behavioral(selected) = &member.target else {
        return Err(ProjectionError::InvalidCallableReferenceSpec);
    };
    if &selected.selector != selector || member.conditional.is_some() || member.conditional_capability.is_some() || member.trait_dispatch.is_some() {
        return Err(ProjectionError::InvalidCallableReferenceSpec);
    }
    let contract = snapshot
        .callable_signatures
        .get(selected)
        .and_then(|signature| tuple_calls::tuple_callable_contract(&snapshot.store, selected, signature));
    if !contract.is_some_and(|contract| {
        matches!(
            contract.operation(),
            CanonicalTupleCallOperation::SafeIntegerLookup | CanonicalTupleCallOperation::SafeSymbolLookup
        )
    }) {
        return Err(ProjectionError::InvalidCallableReferenceSpec);
    }
    Ok(ty)
}

/// Returns every exact data-construction result type that executable *body*
/// lowering may materialize in this module, derived from the module's
/// executable analyses. Root order follows canonical semantic
/// traversal/first occurrence. Store-local TypeId values are used only for
/// same-snapshot duplicate detection and never as a portable ordering key.
///
/// These roots are exported under `data_construction_runtime_root_key` and
/// consumed only by source-backed lowering, which bakes their portable
/// runtime type references into the executable image. A source-free load has
/// no executable analyses to recompute this census from, so it never rebinds
/// these roots to `TypeId`s; it only checks their key shape. Static constants
/// have their own census, [`static_data_construction_type_roots`].
pub fn data_construction_type_roots(module: &ModuleId, snapshot: &SemanticSnapshot) -> Result<Vec<TypeId>, ProjectionError> {
    let mut seen = BTreeSet::new();
    let mut roots = Vec::new();
    // Source callable analyses are hash-backed; artifact-frozen tables are
    // ordered. Canonicalize this module's traversal before assigning root
    // ordinals so source insertion order cannot change the portable keys.
    let mut analyses = snapshot
        .executable_analyses()
        .filter(|(callable, _)| callable.owner.module() == module)
        .collect::<Vec<_>>();
    analyses.sort_by_key(|(left, _)| *left);
    for (_, analysis) in analyses {
        for resolution in analysis.associated_resolutions.values() {
            collect_associated_data_construction_roots(resolution, snapshot, &mut seen, &mut roots)?;
        }
        for (expr_id, resolution) in analysis.callable_reference_resolutions.iter() {
            match &resolution.kind {
                CallableReferenceResolutionKind::Associated(associated) => {
                    collect_associated_data_construction_roots(associated, snapshot, &mut seen, &mut roots)?;
                }
                CallableReferenceResolutionKind::BoundFamily { family_type, spec, members } => {
                    let retained_family_type = retained_bound_family_type(
                        snapshot,
                        *family_type,
                        spec,
                        members,
                        analysis.expressions.get(expr_id).and_then(|expression| expression.knowledge.ty()),
                    )?;
                    if telos_semantic::metadata::export::MetadataExporter::is_type_form_exportable(&snapshot.store, retained_family_type) {
                        push_data_construction_root(retained_family_type, &mut seen, &mut roots);
                    }
                }
                CallableReferenceResolutionKind::UnboundFamily { .. } => {}
            }
        }
        for family in analysis.family_applications.values() {
            match &family.selection {
                FamilyApplicationSelection::Static {
                    target: Some(InvocationTargetId::DataConstructor(constructor)),
                    callable_type,
                    ..
                } => {
                    let result_type = data_constructor_result_type(snapshot, constructor, *callable_type)?;
                    push_data_construction_root(result_type, &mut seen, &mut roots);
                }
                FamilyApplicationSelection::Dynamic { candidates, .. } => {
                    for candidate in candidates.iter() {
                        if let Some(InvocationTargetId::DataConstructor(constructor)) = &candidate.target {
                            let result_type = data_constructor_result_type(snapshot, constructor, candidate.callable_type)?;
                            push_data_construction_root(result_type, &mut seen, &mut roots);
                        }
                    }
                }
                _ => {}
            }
        }
        for expression in analysis.expressions.values() {
            if let Some(realization) = expression.contextual_realization.as_ref()
                && let telos_semantic::checker::analysis::ContextualRealizationOperation::Basis { basis_type, .. } = &realization.operation
            {
                push_data_construction_root(*basis_type, &mut seen, &mut roots);
            }
            let mut push_boundary_roots = |boundary: &telos_semantic::caller_contract::CallBoundaryAnalysis| {
                if let Some(contract) = boundary.checked() {
                    push_data_construction_root(contract.message_type, &mut seen, &mut roots);
                }
                if let Some(contract) = boundary.proven() {
                    if let Some(arguments) = contract.arguments {
                        push_data_construction_root(arguments, &mut seen, &mut roots);
                    }
                    if let Some(result) = contract.result {
                        push_data_construction_root(result, &mut seen, &mut roots);
                    }
                }
            };
            if let Some(boundary) = expression.call_boundary.as_ref() {
                push_boundary_roots(boundary);
            }
            if let Some(plan) = expression.bilateral_dispatch.as_deref() {
                if let Some(boundary) = plan.direct_boundary.as_ref() {
                    push_boundary_roots(boundary);
                }
                if let Some(boundary) = plan.reflected_boundary.as_ref() {
                    push_boundary_roots(boundary);
                }
            }
        }
    }
    Ok(roots)
}

/// Returns every exact Data result type reachable from this module's
/// successful static-constant values, in canonical value-graph order.
///
/// This census is independent of `data_construction_type_roots`: it reads
/// only the static-constant table and static-value store, both of which a
/// source-free artifact snapshot reconstructs. Source compilation exports
/// these roots under `static_data_construction_runtime_root_key`, and both
/// the source and the artifact path bind them by ordinal, so a static Data
/// value's portable runtime type is recovered without source.
pub fn static_data_construction_type_roots(module: &ModuleId, snapshot: &SemanticSnapshot) -> Result<Vec<TypeId>, ProjectionError> {
    let values = snapshot.static_values();
    let mut seen_values = BTreeSet::new();
    let mut seen = BTreeSet::new();
    let mut roots = Vec::new();
    for product in snapshot.static_constants().module_constants(module) {
        if !product.is_successful() {
            continue;
        }
        if let Some(value) = product.value {
            collect_static_data_construction_roots(value, values, Some(&snapshot.store), &mut seen_values, &mut seen, &mut roots)?;
        }
    }
    Ok(roots)
}

fn privileged_attribute_static_values(module: &ModuleId, snapshot: &SemanticSnapshot) -> Vec<telos_semantic::static_value::StaticValueRef> {
    use telos_semantic::attribute_context::{HookOutcome, StagedHookEffect as Effect};

    let mut seen = BTreeSet::new();
    let mut values = Vec::new();
    let mut push = |value| {
        if seen.insert(value) {
            values.push(value);
        }
    };

    for application in snapshot
        .privileged_attributes
        .values()
        .filter(|application| application.id.module() == module && application.is_admitted())
    {
        if let Some(configuration) = application.configuration {
            push(configuration);
        }
        for hook in application.hooks.iter() {
            let HookOutcome::Completed(effects) = &hook.outcome else {
                continue;
            };
            for effect in effects.iter() {
                match effect {
                    Effect::Represent { representation: value, .. }
                    | Effect::Transform { transformer: value, .. }
                    | Effect::Provide { body: value, .. }
                    | Effect::Intercept { interceptor: value, .. } => push(*value),
                    Effect::Publish { key, metadata, .. } => {
                        push(*key);
                        push(*metadata);
                    }
                    Effect::Reserve { .. } | Effect::LayoutLookup { .. } => {}
                }
            }
        }
    }

    values
}

fn attached_static_attribute_configurations<'a>(
    module: &'a ModuleId,
    snapshot: &'a SemanticSnapshot,
) -> impl Iterator<Item = (SourceRange, telos_semantic::static_value::StaticValueRef)> + 'a {
    use telos_semantic::attribute_analysis::AttributeOwnerId;
    snapshot
        .privileged_attributes
        .values()
        .filter(move |application| application.id.module() == module && application.is_admitted())
        .filter(|application| {
            matches!(
                application.id.owner,
                AttributeOwnerId::Declaration(_)
                    | AttributeOwnerId::Callable(_)
                    | AttributeOwnerId::Field(_)
                    | AttributeOwnerId::StoredProperty(_)
                    | AttributeOwnerId::DataComponent(_)
            )
        })
        .filter_map(|application| Some((application.range, application.configuration?)))
}

fn visit_attribute_conformance_bindings(
    evidence: &telos_semantic::generic_evidence::GenericConformanceEvidence,
    visit: &mut impl FnMut(telos_semantic::types::id::TypeParameterId, TypeId),
) {
    use telos_semantic::generic_evidence::{GenericConformanceEvidence, NestedGenericEvidence};

    match evidence {
        GenericConformanceEvidence::Exact(exact) => {
            for (&parameter, &ty) in exact.impl_environment.bindings.iter() {
                visit(parameter, ty);
            }
        }
        GenericConformanceEvidence::Derived(derived) => {
            for (&parameter, &ty) in derived.impl_bindings.bindings().iter() {
                visit(parameter, ty);
            }
            for nested in derived.nested.iter() {
                if let NestedGenericEvidence::Conformance(proof) = nested {
                    visit_attribute_conformance_bindings(proof, visit);
                }
            }
        }
        GenericConformanceEvidence::Assumed(_) | GenericConformanceEvidence::CompilerDerived(_) => {}
    }
}

fn collect_attribute_conformance_type_roots(
    evidence: &telos_semantic::generic_evidence::GenericConformanceEvidence,
    seen: &mut BTreeSet<TypeId>,
    roots: &mut Vec<TypeId>,
) {
    visit_attribute_conformance_bindings(evidence, &mut |_, ty| {
        if seen.insert(ty) {
            roots.push(ty);
        }
    });
}

fn collect_attribute_call_evidence_type_roots(
    evidence: &telos_semantic::attribute_context::StagedCallEvidence,
    seen: &mut BTreeSet<TypeId>,
    roots: &mut Vec<TypeId>,
) {
    for &(_, ty) in evidence.type_bindings.iter() {
        if seen.insert(ty) {
            roots.push(ty);
        }
    }
    for (key, proof) in evidence.conformances.iter() {
        for &arg_ty in &key.trait_ref.arguments {
            if seen.insert(arg_ty) {
                roots.push(arg_ty);
            }
        }
        collect_attribute_conformance_type_roots(proof, seen, roots);
    }
}

/// Runtime type roots referenced by accepted privileged attribute
/// configurations, normalized effect payloads, and their checked protocol
/// witness evidence.
///
/// The historical function name is retained because these roots share the
/// existing Data-construction runtime-root namespace and TypeId-indexed map.
/// The census now also contains the impl/generic bindings required to
/// materialize preselected attribute protocol witnesses.
pub(crate) fn attribute_data_construction_type_roots(module: &ModuleId, snapshot: &SemanticSnapshot) -> Result<Vec<TypeId>, ProjectionError> {
    let values = snapshot.static_values();
    let mut seen_values = BTreeSet::new();
    let mut seen = BTreeSet::new();
    let mut roots = Vec::new();
    for (callable, &pack) in snapshot.attribute_argument_packs.iter() {
        if callable.module() == module && seen.insert(pack) {
            roots.push(pack);
        }
    }
    for (_, targets) in snapshot.class_wide_attribute_targets.iter().filter(|(owner, _)| &owner.module == module) {
        for target in targets {
            if let Some(&pack) = snapshot.attribute_argument_packs.get(target)
                && seen.insert(pack)
            {
                roots.push(pack);
            }
        }
    }
    for value in privileged_attribute_static_values(module, snapshot) {
        collect_static_data_construction_roots(value, values, Some(&snapshot.store), &mut seen_values, &mut seen, &mut roots)?;
    }

    use telos_semantic::attribute_context::{HookOutcome, StagedHookEffect as Effect};
    for application in snapshot
        .privileged_attributes
        .values()
        .filter(|application| application.id.module() == module && application.is_admitted())
    {
        for hook in application.hooks.iter() {
            let HookOutcome::Completed(effects) = &hook.outcome else {
                continue;
            };
            for effect in effects.iter() {
                let evidence = match effect {
                    Effect::Represent { evidence, .. }
                    | Effect::Transform { evidence, .. }
                    | Effect::Provide { evidence, .. }
                    | Effect::Intercept { evidence, .. }
                    | Effect::Publish { evidence, .. } => evidence,
                    Effect::Reserve { .. } | Effect::LayoutLookup { .. } => continue,
                };
                collect_attribute_call_evidence_type_roots(evidence, &mut seen, &mut roots);
                if matches!(effect, Effect::Represent { .. }) {
                    let physical_type = attribute_storage_physical_type(evidence, snapshot)?;
                    if seen.insert(physical_type) {
                        roots.push(physical_type);
                    }
                }
            }
        }
    }
    Ok(roots)
}

pub(crate) fn declaration_reflection_type_roots(module: &ModuleId, snapshot: &SemanticSnapshot) -> Vec<TypeId> {
    let mut seen = BTreeSet::new();
    let mut roots = Vec::new();
    let mut push = |ty: TypeId| {
        if telos_semantic::metadata::export::MetadataExporter::is_type_form_exportable(&snapshot.store, ty) && seen.insert(ty) {
            roots.push(ty);
        }
    };
    for (_, sig) in snapshot.field_signatures.iter_module(module) {
        if let Some(ty) = sig.declared_type.canonical_type() {
            push(ty);
        }
    }
    for (decl_id, surface) in snapshot.surfaces.iter() {
        if &decl_id.module != module {
            continue;
        }
        for side in [telos_semantic::identity::DispatchSide::Instance, telos_semantic::identity::DispatchSide::Class] {
            for product in surface.surface(side).stored_properties.values() {
                if let Some(sig) = snapshot.callable_signatures.get(&product.getter)
                    && let Some(ty) = sig.declared_return.canonical_type()
                {
                    push(ty);
                }
            }
        }
    }
    for (_, data_info) in snapshot.data_semantics.iter_module(module) {
        for comp in data_info.components.iter() {
            if let Some(ty) = comp.declared_type.canonical_type() {
                push(ty);
            }
        }
    }
    for (_, enum_info) in snapshot.enum_semantics.iter_module(module) {
        for variant_id in enum_info.variants.iter() {
            if let Some(variant_info) = snapshot.enum_semantics.variant_info(variant_id) {
                for field in variant_info.fields.iter() {
                    if let Some(ty) = field.declared_type.canonical_type() {
                        push(ty);
                    }
                }
            }
        }
    }
    roots
}

fn build_declaration_reflections(
    module: &ModuleId,
    snapshot: &SemanticSnapshot,
    runtime_type_roots: &BTreeMap<TypeId, RuntimeTypeRef>,
) -> BTreeMap<DeclarationId, Arc<DeclarationReflectionLoweringSpec>> {
    use telos_semantic::attribute_analysis::AttributeOwnerId;
    use telos_semantic::identity::DispatchSide;
    use telos_semantic::signature::StoredPropertyBackingOrigin;

    let recipe_for = |ty: Option<TypeId>| -> Option<crate::typing::RuntimeTypeRecipe> {
        let ty = ty?;
        let root = *runtime_type_roots.get(&ty)?;
        Some(runtime_type_recipe_for(&snapshot.store, ty, root))
    };

    let convert_app = |app: &telos_semantic::attribute_publication::AttributePublicationApplication| AttributeApplicationReflectionLoweringSpec {
        source_ordinal: app.source_ordinal,
        stage: app.stage,
        effects: app.effects.clone(),
    };

    let mut result = BTreeMap::new();
    let mut owners = BTreeSet::new();
    for (decl_id, _) in snapshot.declarations.iter() {
        if &decl_id.module == module {
            owners.insert(decl_id.clone());
        }
    }
    for decl_id in snapshot.attribute_publications.keys() {
        if &decl_id.module == module {
            owners.insert(decl_id.clone());
        }
    }

    for decl_id in owners {
        let publication = snapshot.attribute_publications.get(&decl_id);
        let pub_apps = publication.map(|p| p.applications.as_ref()).unwrap_or(&[]);

        let applications = pub_apps
            .iter()
            .filter(|app| matches!(&app.application_id.owner, AttributeOwnerId::Declaration(d) if d == &decl_id))
            .map(convert_app)
            .collect::<Vec<_>>()
            .into_boxed_slice();

        let mut callable_map: BTreeMap<CallableId, Vec<AttributeApplicationReflectionLoweringSpec>> = BTreeMap::new();
        for app in pub_apps {
            if let AttributeOwnerId::Callable(callable) | AttributeOwnerId::StoredProperty(callable) = &app.application_id.owner {
                callable_map.entry(callable.clone()).or_default().push(convert_app(app));
            }
        }
        let callable_applications = callable_map.into_iter().map(|(k, v)| (k, v.into_boxed_slice())).collect();

        // Storage members (fields & stored properties on class declarations)
        let mut raw_storage_members = Vec::new();
        if let Some(surface) = snapshot.surfaces.get(&decl_id) {
            for side in [DispatchSide::Instance, DispatchSide::Class] {
                let member_surface = surface.surface(side);
                let mut owned_backing_fields = BTreeSet::new();
                for product in member_surface.stored_properties.values() {
                    if matches!(
                        product.backing_origin,
                        StoredPropertyBackingOrigin::Implicit | StoredPropertyBackingOrigin::Fused
                    ) {
                        owned_backing_fields.insert(product.backing_field.clone());
                    }
                }
                for product in member_surface.stored_properties.values() {
                    let backing_sig = snapshot.field_signatures.get(&product.backing_field);
                    let span_start = backing_sig.and_then(|s| s.source.as_ref()).map(|s| s.range.start).unwrap_or(usize::MAX);
                    let visibility = member_surface
                        .callable_visibility
                        .get(&product.getter.selector)
                        .copied()
                        .or_else(|| member_surface.field_visibility.get(product.backing_field.name.as_ref()).copied())
                        .unwrap_or_default();
                    let is_mutable = product.setter.is_some();
                    let logical_type_id = backing_sig.and_then(|s| s.declared_type.canonical_type()).or_else(|| {
                        snapshot
                            .callable_signatures
                            .get(&product.getter)
                            .and_then(|s| s.declared_return.canonical_type())
                    });
                    let member_apps = pub_apps
                        .iter()
                        .filter(|app| {
                            matches!(&app.application_id.owner, AttributeOwnerId::StoredProperty(c) if c == &product.getter)
                                || (matches!(
                                    product.backing_origin,
                                    StoredPropertyBackingOrigin::Implicit | StoredPropertyBackingOrigin::Fused
                                ) && matches!(&app.application_id.owner, AttributeOwnerId::Field(f) if f == &product.backing_field))
                        })
                        .map(convert_app)
                        .collect::<Vec<_>>()
                        .into_boxed_slice();
                    raw_storage_members.push((
                        (span_start, side, product.property_name.clone(), true),
                        StorageMemberReflectionLoweringSpec {
                            source_index: 0,
                            name: product.property_name.clone(),
                            is_property: true,
                            is_mutable,
                            visibility,
                            logical_type: recipe_for(logical_type_id),
                            applications: member_apps,
                        },
                    ));
                }
                for (field_name, field_id) in &member_surface.fields_by_name {
                    if owned_backing_fields.contains(field_id) {
                        continue;
                    }
                    let field_sig = snapshot.field_signatures.get(field_id);
                    let span_start = field_sig.and_then(|s| s.source.as_ref()).map(|s| s.range.start).unwrap_or(usize::MAX);
                    let visibility = member_surface.field_visibility.get(field_name).copied().unwrap_or_default();
                    let is_mutable = field_sig.map(|s| s.mutable).unwrap_or(true);
                    let logical_type_id = field_sig.and_then(|s| s.declared_type.canonical_type());
                    let member_apps = pub_apps
                        .iter()
                        .filter(|app| matches!(&app.application_id.owner, AttributeOwnerId::Field(f) if f == field_id))
                        .map(convert_app)
                        .collect::<Vec<_>>()
                        .into_boxed_slice();
                    let name_box: Box<str> = field_name.as_str().into();
                    raw_storage_members.push((
                        (span_start, side, name_box.clone(), false),
                        StorageMemberReflectionLoweringSpec {
                            source_index: 0,
                            name: name_box,
                            is_property: false,
                            is_mutable,
                            visibility,
                            logical_type: recipe_for(logical_type_id),
                            applications: member_apps,
                        },
                    ));
                }
            }
        }
        raw_storage_members.sort_by(|left, right| left.0.cmp(&right.0));
        let storage_members = raw_storage_members
            .into_iter()
            .enumerate()
            .map(|(idx, (_, mut spec))| {
                spec.source_index = idx as u32;
                spec
            })
            .collect::<Vec<_>>()
            .into_boxed_slice();

        // Product data components
        let mut components = Vec::new();
        if let Some(data_info) = snapshot.data_semantics.get(&decl_id) {
            for (idx, comp) in data_info.components.iter().enumerate() {
                let comp_apps = pub_apps
                    .iter()
                    .filter(|app| matches!(&app.application_id.owner, AttributeOwnerId::DataComponent(c) if c == &comp.id))
                    .map(convert_app)
                    .collect::<Vec<_>>()
                    .into_boxed_slice();
                let name = (comp.local_name.as_ref() != "_" && !comp.local_name.is_empty()).then(|| comp.local_name.clone());
                components.push(DataComponentReflectionLoweringSpec {
                    source_index: idx as u32,
                    name,
                    logical_type: recipe_for(comp.declared_type.canonical_type()),
                    applications: comp_apps,
                });
            }
        }

        // Sum data variants & variant components
        let mut variants = Vec::new();
        if let Some(enum_info) = snapshot.enum_semantics.enum_info(&decl_id) {
            for (v_idx, variant_id) in enum_info.variants.iter().enumerate() {
                let variant_name: Box<str> = variant_id.selector.name().unwrap_or("").into();
                let variant_callable = CallableId::method(decl_id.clone(), variant_id.selector.clone(), DispatchSide::Class);
                let variant_apps = pub_apps
                    .iter()
                    .filter(|app| matches!(&app.application_id.owner, AttributeOwnerId::Callable(c) if c == &variant_callable))
                    .map(convert_app)
                    .collect::<Vec<_>>()
                    .into_boxed_slice();
                let mut variant_components = Vec::new();
                if let Some(variant_info) = snapshot.enum_semantics.variant_info(variant_id) {
                    for (c_idx, field) in variant_info.fields.iter().enumerate() {
                        let name = (field.local_name.as_ref() != "_" && !field.local_name.is_empty()).then(|| field.local_name.clone());
                        variant_components.push(DataComponentReflectionLoweringSpec {
                            source_index: c_idx as u32,
                            name,
                            logical_type: recipe_for(field.declared_type.canonical_type()),
                            applications: Box::from([]),
                        });
                    }
                }
                variants.push(DataVariantReflectionLoweringSpec {
                    source_index: v_idx as u32,
                    name: variant_name,
                    applications: variant_apps,
                    components: variant_components.into_boxed_slice(),
                });
            }
        }

        result.insert(
            decl_id.clone(),
            Arc::new(DeclarationReflectionLoweringSpec {
                owner: decl_id,
                applications,
                storage_members,
                components: components.into_boxed_slice(),
                variants: variants.into_boxed_slice(),
                callable_applications,
            }),
        );
    }

    result
}

fn collect_static_data_construction_roots(
    value: telos_semantic::static_value::StaticValueRef,
    values: &telos_semantic::static_value::StaticValueStore,
    type_store: Option<&telos_semantic::types::store::TypeStore>,
    seen_values: &mut BTreeSet<telos_semantic::static_value::StaticValueId>,
    seen_types: &mut BTreeSet<TypeId>,
    roots: &mut Vec<TypeId>,
) -> Result<(), ProjectionError> {
    use telos_semantic::static_value::StaticValueData;

    if !seen_values.insert(value.value_id()) {
        return Ok(());
    }
    let result_type = match values.get(value).map_err(|error| ProjectionError::StaticDataProjection(error.to_string()))? {
        StaticValueData::Data(id) => Some(
            values
                .get_data(*id)
                .map_err(|error| ProjectionError::StaticDataProjection(error.to_string()))?
                .result_type,
        ),
        StaticValueData::LayoutSlot(id) => Some(
            values
                .get_layout_slot(*id)
                .map_err(|error| ProjectionError::StaticDataProjection(error.to_string()))?
                .result_type,
        ),
        StaticValueData::Type(ty) | StaticValueData::TestCarrier(ty) => {
            if type_store.is_some_and(|store| telos_semantic::metadata::export::MetadataExporter::is_type_form_exportable(store, *ty)) {
                Some(*ty)
            } else {
                None
            }
        }
        _ => None,
    };
    if let Some(result_type) = result_type {
        push_data_construction_root(result_type, seen_types, roots);
    }
    for child in static_value_children(values, value)? {
        collect_static_data_construction_roots(child, values, type_store, seen_values, seen_types, roots)?;
    }
    Ok(())
}

/// Returns the canonical metadata root key for one module-local Data recipe
/// from the body census ([`data_construction_type_roots`]).
pub(crate) fn data_construction_runtime_root_key(ordinal: usize) -> String {
    format!("data-construction-{ordinal}")
}

/// Returns the canonical metadata root key shared by source projection and
/// source-free artifact reconstruction for one module-local static Data
/// recipe from [`static_data_construction_type_roots`].
pub(crate) fn static_data_construction_runtime_root_key(ordinal: usize) -> String {
    format!("static-data-construction-{ordinal}")
}

/// Rebinds a module's static-constant Data root census to the exact runtime
/// roots carried by a validated artifact metadata bundle.
///
/// Only the static census is rebound: it is the only Data census a
/// source-free snapshot can recompute, and static-constant projection is the
/// only load-time consumer. Body-derived roots were already resolved into the
/// executable image at compile time; they are still checked to form the
/// exact ordinal key set `data-construction-0..n`, so a hostile artifact
/// cannot smuggle gapped or duplicated body roots past the loader.
pub(crate) fn runtime_data_type_roots_from_metadata(
    module: &ModuleId,
    snapshot: &SemanticSnapshot,
    identity: &telos_semantic::metadata::stable_identity::StableIdentityContext<'_>,
    metadata: &telos_type_meta::SemanticMetadataBundle,
) -> Result<BTreeMap<TypeId, RuntimeTypeRef>, ProjectionError> {
    let stable_module = telos_semantic::metadata::stable_identity::to_stable_module_with_context(module, identity);
    let prefixed_roots = |prefix: &str| {
        metadata
            .runtime_roots
            .iter()
            .filter(|root| root.module == stable_module && root.local_key.0.starts_with(prefix))
            .map(|root| (root.local_key.0.as_ref(), root.form))
            .collect::<Vec<_>>()
    };
    require_ordinal_root_keys(module, &prefixed_roots(DATA_CONSTRUCTION_ROOT_PREFIX), data_construction_runtime_root_key)?;
    let census = static_data_construction_type_roots(module, snapshot)?;
    bind_data_construction_roots(
        module,
        &census,
        &prefixed_roots(STATIC_DATA_CONSTRUCTION_ROOT_PREFIX),
        static_data_construction_runtime_root_key,
    )
}

/// Rebinds a module's canonical route expected-atom census
/// ([`route_expected_type_roots`]) to the exact runtime roots carried by a
/// validated artifact metadata bundle, with the same fail-closed shape check
/// as the Data-construction census.
pub(crate) fn runtime_route_type_roots_from_metadata(
    module: &ModuleId,
    snapshot: &SemanticSnapshot,
    identity: &telos_semantic::metadata::stable_identity::StableIdentityContext<'_>,
    metadata: &telos_type_meta::SemanticMetadataBundle,
) -> Result<BTreeMap<TypeId, RuntimeTypeRef>, ProjectionError> {
    let stable_module = telos_semantic::metadata::stable_identity::to_stable_module_with_context(module, identity);
    let census = route_expected_type_roots(module, snapshot);
    let module_roots = metadata
        .runtime_roots
        .iter()
        .filter(|root| root.module == stable_module && root.local_key.0.starts_with(ROUTE_EXPECTED_ROOT_PREFIX))
        .map(|root| (root.local_key.0.as_ref(), root.form))
        .collect::<Vec<_>>();
    bind_data_construction_roots(module, &census, &module_roots, route_expected_runtime_root_key)
}

/// Key prefix shared by every ordinal key from [`route_expected_runtime_root_key`].
const ROUTE_EXPECTED_ROOT_PREFIX: &str = "route-expected-";

/// Key prefix shared by every ordinal key from [`data_construction_runtime_root_key`].
const DATA_CONSTRUCTION_ROOT_PREFIX: &str = "data-construction-";

/// Key prefix shared by every ordinal key from [`static_data_construction_runtime_root_key`].
/// It does not start with [`DATA_CONSTRUCTION_ROOT_PREFIX`], so the two censuses never mix.
const STATIC_DATA_CONSTRUCTION_ROOT_PREFIX: &str = "static-data-construction-";

/// Checks that a module's prefixed roots form exactly the ordinal key set
/// `root_key(0)..root_key(n)`, where `n` is the number of roots.
///
/// With `n` roots, any duplicated or out-of-range key leaves some ordinal
/// below `n` without a root, which fails closed with
/// [`ProjectionError::MissingRuntimeDataTypeRoot`].
fn require_ordinal_root_keys(module: &ModuleId, module_roots: &[(&str, TypeNodeId)], root_key: fn(usize) -> String) -> Result<(), ProjectionError> {
    for ordinal in 0..module_roots.len() {
        let key = root_key(ordinal);
        if !module_roots.iter().any(|(candidate, _)| *candidate == key.as_str()) {
            return Err(ProjectionError::MissingRuntimeDataTypeRoot { module: module.clone(), key });
        }
    }
    Ok(())
}

/// Binds a module's Data-construction census to its exported runtime roots, by ordinal.
///
/// A root carries a type-node form, not a stable type identity, so the census order is the
/// only link between a `TypeId` and its root. The check therefore requires exactly
/// `census.len()` prefixed roots for the module (no extras, no duplicates) and a root for
/// every ordinal key. Any other shape fails closed.
fn bind_data_construction_roots(
    module: &ModuleId,
    census: &[TypeId],
    module_roots: &[(&str, TypeNodeId)],
    root_key: fn(usize) -> String,
) -> Result<BTreeMap<TypeId, RuntimeTypeRef>, ProjectionError> {
    if module_roots.len() != census.len() {
        return Err(ProjectionError::RuntimeDataTypeRootCountMismatch {
            module: module.clone(),
            expected: census.len(),
            found: module_roots.len(),
        });
    }
    let mut roots = BTreeMap::new();
    for (ordinal, &ty) in census.iter().enumerate() {
        let key = root_key(ordinal);
        let (_, form) = module_roots
            .iter()
            .find(|(root_key, _)| *root_key == key.as_str())
            .ok_or_else(|| ProjectionError::MissingRuntimeDataTypeRoot {
                module: module.clone(),
                key: key.clone(),
            })?;
        roots.insert(
            ty,
            RuntimeTypeRef::Base {
                pool: crate::typing::MetadataPoolId(0),
                node: *form,
            },
        );
    }
    Ok(roots)
}

/// The portable runtime root a static Data value's result type must have.
///
/// Fails closed with [`ProjectionError::MissingRuntimeDataTypeRoot`] when the census-derived
/// root map has no entry, on both the source and artifact paths.
fn static_data_runtime_root(
    module: &ModuleId,
    roots: &BTreeMap<TypeId, RuntimeTypeRef>,
    result_type: TypeId,
    constructor: &DataConstructorId,
) -> Result<RuntimeTypeRef, ProjectionError> {
    roots.get(&result_type).copied().ok_or_else(|| ProjectionError::MissingRuntimeDataTypeRoot {
        module: module.clone(),
        key: format!("data-construction root for {constructor:?}"),
    })
}

fn project_slot_repr_type(ty: TypeId, store: &TypeStore) -> crate::product::ProductSlotRepr {
    let core_ids = telos_semantic::core_surface::CoreDeclarationIds::default();
    match store.get(ty) {
        TypeData::Nominal { declaration } if declaration == &core_ids.float => crate::product::ProductSlotRepr::Float64,
        TypeData::Nominal { declaration } if declaration == &core_ids.bool_ => crate::product::ProductSlotRepr::Bool,
        TypeData::Nominal { declaration } if declaration == &core_ids.symbol => crate::product::ProductSlotRepr::Symbol,
        _ => crate::product::ProductSlotRepr::Value,
    }
}

fn project_match_resolution<R, S, K: LoweringPatternRecordKey>(
    callable: CallableId,
    expression: ExpressionId,
    scrutinee_expression: Option<ExpressionId>,
    scrutinee_range: Option<SourceRange>,
    scrutinee_binding_read: Option<BindingId>,
    resolution: &telos_semantic::match_semantics::MatchResolution<R, S, K>,
    analysis_bindings: &telos_semantic::checker::analysis::BindingAnalysisIndex,
    snapshot: &SemanticSnapshot,
    viewer: &ModuleId,
    runtime_types: &BTreeMap<TypeId, RuntimeTypeRef>,
) -> Result<MatchLoweringSpec, ProjectionError> {
    if resolution.expression != expression {
        return Err(ProjectionError::InvalidCaseTraitInvocation(format!(
            "match resolution identity {:?} disagrees with callable-local index {:?}",
            resolution.expression, expression
        )));
    }
    if !matches!(resolution.exhaustiveness, telos_semantic::match_semantics::ExhaustivenessResult::Proven) {
        return Err(ProjectionError::NonProvenMatch(resolution.expression));
    }

    let mut arms = Vec::with_capacity(resolution.arms.len());
    for arm in resolution.arms.iter() {
        let bindings = arm
            .bindings
            .iter()
            .map(|b| ExecutableBindingSpec {
                binding: b.binding,
                name: b.name.clone(),
                range: b.source,
            })
            .collect::<Vec<_>>()
            .into_boxed_slice();

        let pattern = project_pattern_resolution(&arm.pattern, &arm.bindings, analysis_bindings, snapshot, viewer, runtime_types)?;

        arms.push(ExecutableMatchArm {
            arm_index: arm.arm_index,
            pattern,
            bindings,
            guard: arm.guard.as_ref().map(|g| g.classification),
        });
    }

    Ok(MatchLoweringSpec {
        callable,
        expression,
        scrutinee_expression,
        scrutinee_range,
        scrutinee_binding_read,
        arms: arms.into_boxed_slice(),
    })
}

fn project_pattern_site_resolution<R, S, K: LoweringPatternRecordKey>(
    site: &telos_semantic::match_semantics::PatternSiteResolution<R, S, K>,
    analysis_bindings: &telos_semantic::checker::analysis::BindingAnalysisIndex,
    snapshot: &SemanticSnapshot,
    viewer: &ModuleId,
    runtime_types: &BTreeMap<TypeId, RuntimeTypeRef>,
) -> Result<PatternSiteLoweringSpec, ProjectionError> {
    let bindings = site
        .bindings
        .iter()
        .map(|b| ExecutableBindingSpec {
            binding: b.binding,
            name: b.name.clone(),
            range: b.source,
        })
        .collect::<Vec<_>>()
        .into_boxed_slice();

    let pattern = project_pattern_resolution(&site.pattern, &site.bindings, analysis_bindings, snapshot, viewer, runtime_types)?;

    Ok(PatternSiteLoweringSpec { pattern, bindings })
}

trait LoweringPatternRecordKey {
    fn to_field_key(&self) -> telos_semantic::field_key::FieldKey;
}

impl LoweringPatternRecordKey for telos_semantic::field_key::FieldKey {
    fn to_field_key(&self) -> telos_semantic::field_key::FieldKey {
        self.clone()
    }
}

impl LoweringPatternRecordKey for telos_semantic::types::proof::ProofFieldKey {
    fn to_field_key(&self) -> telos_semantic::field_key::FieldKey {
        match self {
            Self::Symbol(s) => telos_semantic::field_key::FieldKey::symbol(s.as_ref()),
            Self::String(s) => telos_semantic::field_key::FieldKey::string(s.as_ref()),
            Self::Int(s) => {
                let cleaned = s.replace('_', "");
                let parsed = num_bigint::BigInt::parse_bytes(cleaned.as_bytes(), 10)
                    .map(telos_semantic::scalar::StaticInt::new)
                    .unwrap_or(telos_semantic::scalar::StaticInt::Small(0));
                telos_semantic::field_key::FieldKey::Int(parsed)
            }
            Self::Bool(b) => telos_semantic::field_key::FieldKey::Bool(*b),
        }
    }
}

fn project_pattern_resolution<R, S, K: LoweringPatternRecordKey>(
    pattern: &telos_semantic::match_semantics::PatternResolution<R, S, K>,
    bindings: &[telos_semantic::match_semantics::PatternBindingResolution<R, K>],
    analysis_bindings: &telos_semantic::checker::analysis::BindingAnalysisIndex,
    snapshot: &SemanticSnapshot,
    viewer: &ModuleId,
    runtime_types: &BTreeMap<TypeId, RuntimeTypeRef>,
) -> Result<ExecutablePattern, ProjectionError> {
    match pattern {
        telos_semantic::match_semantics::PatternResolution::Wildcard => Ok(ExecutablePattern::Wildcard),
        telos_semantic::match_semantics::PatternResolution::Literal(telos_semantic::match_semantics::ResolvedLiteralPattern::Bool(value)) => {
            Ok(ExecutablePattern::Bool(*value))
        }
        telos_semantic::match_semantics::PatternResolution::Literal(telos_semantic::match_semantics::ResolvedLiteralPattern::Char(value)) => {
            Ok(ExecutablePattern::Char(*value))
        }
        telos_semantic::match_semantics::PatternResolution::Literal(telos_semantic::match_semantics::ResolvedLiteralPattern::Int(value)) => {
            Ok(ExecutablePattern::Int(value.clone()))
        }
        telos_semantic::match_semantics::PatternResolution::Literal(telos_semantic::match_semantics::ResolvedLiteralPattern::String(value)) => {
            Ok(ExecutablePattern::String(value.clone()))
        }
        telos_semantic::match_semantics::PatternResolution::Literal(telos_semantic::match_semantics::ResolvedLiteralPattern::Symbol(value)) => {
            Ok(ExecutablePattern::Symbol(value.clone()))
        }
        telos_semantic::match_semantics::PatternResolution::Literal(telos_semantic::match_semantics::ResolvedLiteralPattern::Unit) => {
            Ok(ExecutablePattern::Tuple {
                entries: Box::new([]),
                pos_rest: None,
                lab_rest: None,
                complete_rest: None,
            })
        }
        telos_semantic::match_semantics::PatternResolution::Range(telos_semantic::match_semantics::ResolvedRangePattern::Int { start, end, inclusive }) => {
            Ok(ExecutablePattern::IntRange {
                lower: start.clone(),
                upper: end.clone(),
                inclusive_upper: *inclusive,
            })
        }
        telos_semantic::match_semantics::PatternResolution::Range(telos_semantic::match_semantics::ResolvedRangePattern::Char { start, end, inclusive }) => {
            let min_scalar = start.map_or(0, |c| c as u32);
            let max_scalar = match end {
                Some(hi) if *inclusive => *hi as u32,
                Some(hi) => {
                    let s = *hi as u32;
                    if s == 0xE000 {
                        0xD7FF
                    } else {
                        s.checked_sub(1).ok_or(ProjectionError::InvalidTypePatternSpec)?
                    }
                }
                None => 0x10_FFFF,
            };
            if min_scalar > max_scalar {
                return Err(ProjectionError::InvalidTypePatternSpec);
            }
            Ok(ExecutablePattern::CharRange { min_scalar, max_scalar })
        }
        telos_semantic::match_semantics::PatternResolution::Selector(selector) => {
            Ok(ExecutablePattern::SelectorPattern(telos_common::selector::SelectorPattern::exact(selector)))
        }
        telos_semantic::match_semantics::PatternResolution::SelectorPattern(pattern) => Ok(ExecutablePattern::SelectorPattern(pattern.clone())),
        telos_semantic::match_semantics::PatternResolution::Binding { binding, name, .. } => {
            let index = bindings
                .iter()
                .position(|b| b.binding == *binding)
                .ok_or(ProjectionError::MissingPatternBinding(*binding))?;
            let binding_index = u32::try_from(index).map_err(|_| ProjectionError::PatternBindingIndexOverflow(index))?;
            Ok(ExecutablePattern::Binding {
                binding_index,
                name: name.clone(),
            })
        }
        telos_semantic::match_semantics::PatternResolution::TypeTest(pattern) => {
            let classification = pattern.classification.as_ref().map_err(|_| ProjectionError::InvalidTypePatternSpec)?;
            let inner = project_pattern_resolution(&pattern.inner, bindings, analysis_bindings, snapshot, viewer, runtime_types)?;
            let target_binding = match classification {
                telos_semantic::checker::type_test::TypeTestClassification::Runtime(
                    telos_semantic::checker::type_test::TypeTestRuntimeEvidence::RuntimeCarrier { binding, .. },
                ) => {
                    let state = analysis_bindings.get(binding).ok_or(ProjectionError::MissingPatternBinding(*binding))?;
                    Some((Box::<str>::from(state.name.as_str()), state.range))
                }
                _ => None,
            };
            let operation = project_type_test_operation(classification, &snapshot.store, runtime_types)?;
            Ok(ExecutablePattern::TypeTest {
                target_binding,
                operation,
                inner: Box::new(inner),
            })
        }
        telos_semantic::match_semantics::PatternResolution::Variant(var_pat) => {
            let mut candidates = Vec::with_capacity(var_pat.candidates.len());
            for candidate in var_pat.candidates.iter() {
                let vinfo = snapshot
                    .enum_semantics
                    .variant_info(&candidate.variant)
                    .ok_or_else(|| ProjectionError::MissingVariantMetadata(candidate.variant.clone()))?;
                let mut field_projections = Vec::with_capacity(candidate.fields.len());
                for field in candidate.fields.iter() {
                    let idx = vinfo
                        .fields
                        .iter()
                        .position(|f| f.id == field.field)
                        .ok_or_else(|| ProjectionError::MissingFieldLayout(Box::new(field.field.clone()), Box::new(candidate.variant.clone())))?;
                    let slot = u16::try_from(idx).map_err(|_| ProjectionError::SlotOverflow(idx))?;

                    let child = project_pattern_resolution(&field.child, bindings, analysis_bindings, snapshot, viewer, runtime_types)?;
                    field_projections.push(ExecutableFieldProjection {
                        field_id: field.field.clone(),
                        slot,
                        child,
                    });
                }

                candidates.push(ExecutableVariantCandidate {
                    variant: candidate.variant.clone(),
                    fields: field_projections.into_boxed_slice(),
                });
            }

            Ok(ExecutablePattern::Variant {
                candidates: candidates.into_boxed_slice(),
            })
        }
        telos_semantic::match_semantics::PatternResolution::Product(product) => {
            let info = snapshot
                .data_semantics
                .data_info(&product.owner)
                .ok_or_else(|| ProjectionError::MissingDataMetadata(product.owner.clone()))?;
            if product.blocked.is_some()
                || info.shape_template.has_expansions()
                || snapshot
                    .store
                    .applied_nominal_static_parts(product.ty)
                    .is_none_or(|(owner, _)| owner != product.owner)
                || (!product.has_rest && product.fields.len() != info.components.iter().filter(|component| component.is_projectable()).count())
            {
                return Err(ProjectionError::InvalidAnonymousProductSpec);
            }
            let mut fields = Vec::with_capacity(product.fields.len());
            let mut seen_components = std::collections::HashSet::with_capacity(product.fields.len());
            for field in product.fields.iter() {
                if !seen_components.insert(field.component.index) {
                    return Err(ProjectionError::InvalidAnonymousProductSpec);
                }
                let component = info
                    .components
                    .get(field.component.index as usize)
                    .filter(|component| component.id == field.component && component.is_projectable())
                    .ok_or(ProjectionError::InvalidAnonymousProductSpec)?;
                let slot = u16::try_from(component.id.index).map_err(|_| ProjectionError::SlotOverflow(component.id.index as usize))?;
                fields.push((
                    slot,
                    project_pattern_resolution(&field.child, bindings, analysis_bindings, snapshot, viewer, runtime_types)?,
                ));
            }
            let membership = if matches!(snapshot.store.get(product.ty), telos_semantic::types::store::TypeData::Applied { .. }) {
                let target = runtime_types
                    .get(&product.ty)
                    .copied()
                    .ok_or_else(|| ProjectionError::DataTypeMetadata("missing applied product pattern type root".into()))?;
                Some(Arc::new(crate::typing::membership::ReifiedTypeTestSpec {
                    target: runtime_type_recipe_for(&snapshot.store, product.ty, target),
                    viewer: viewer.clone(),
                }))
            } else {
                None
            };
            Ok(ExecutablePattern::Product {
                owner: product.owner.clone(),
                membership,
                fields: fields.into_boxed_slice(),
            })
        }
        telos_semantic::match_semantics::PatternResolution::Or(or_pat) => {
            let mut alts = Vec::with_capacity(or_pat.alternatives.len());
            for alt in or_pat.alternatives.iter() {
                alts.push(project_pattern_resolution(
                    &alt.pattern,
                    bindings,
                    analysis_bindings,
                    snapshot,
                    viewer,
                    runtime_types,
                )?);
            }
            Ok(ExecutablePattern::Or {
                alternatives: alts.into_boxed_slice(),
            })
        }
        telos_semantic::match_semantics::PatternResolution::Tuple(tuple) => {
            let mut projected = Vec::with_capacity(tuple.positional.len() + tuple.labeled.len());
            for entry in tuple.positional.iter() {
                projected.push(ExecutableTuplePatternEntry {
                    coordinate: ExecutableTupleCoordinate::Positional { index: entry.index },
                    component_index: entry.component_index,
                    child: project_pattern_resolution(&entry.child, bindings, analysis_bindings, snapshot, viewer, runtime_types)?,
                });
            }
            for entry in tuple.labeled.iter() {
                projected.push(ExecutableTuplePatternEntry {
                    coordinate: ExecutableTupleCoordinate::Labeled { label: entry.label.clone() },
                    component_index: entry.component_index,
                    child: project_pattern_resolution(&entry.child, bindings, analysis_bindings, snapshot, viewer, runtime_types)?,
                });
            }
            let pos_rest = match &tuple.positional_rest {
                None => None,
                Some(telos_semantic::match_semantics::TupleRestResolution::Discard) => Some(Box::new(ExecutablePattern::Wildcard)),
                Some(telos_semantic::match_semantics::TupleRestResolution::Capture { pattern, .. }) => Some(Box::new(project_pattern_resolution(
                    pattern,
                    bindings,
                    analysis_bindings,
                    snapshot,
                    viewer,
                    runtime_types,
                )?)),
            };
            let lab_rest = match &tuple.labeled_rest {
                None => None,
                Some(telos_semantic::match_semantics::TupleRestResolution::Discard) => Some(Box::new(ExecutablePattern::Wildcard)),
                Some(telos_semantic::match_semantics::TupleRestResolution::Capture { pattern, .. }) => Some(Box::new(project_pattern_resolution(
                    pattern,
                    bindings,
                    analysis_bindings,
                    snapshot,
                    viewer,
                    runtime_types,
                )?)),
            };
            let complete_rest = match &tuple.complete_rest {
                None => None,
                Some(telos_semantic::match_semantics::TupleRestResolution::Discard) => Some(Box::new(ExecutablePattern::Wildcard)),
                Some(telos_semantic::match_semantics::TupleRestResolution::Capture { pattern, .. }) => Some(Box::new(project_pattern_resolution(
                    pattern,
                    bindings,
                    analysis_bindings,
                    snapshot,
                    viewer,
                    runtime_types,
                )?)),
            };
            Ok(ExecutablePattern::Tuple {
                entries: projected.into_boxed_slice(),
                pos_rest,
                lab_rest,
                complete_rest,
            })
        }
        telos_semantic::match_semantics::PatternResolution::Sequence(seq_pat) => {
            let mut elems = Vec::with_capacity(seq_pat.prefix.len());
            for elem in seq_pat.prefix.iter() {
                elems.push(project_pattern_resolution(elem, bindings, analysis_bindings, snapshot, viewer, runtime_types)?);
            }
            let rest = match &seq_pat.rest {
                Some(telos_semantic::match_semantics::SequenceRestResolution::Discard) => Some(Box::new(ExecutablePattern::Wildcard)),
                Some(telos_semantic::match_semantics::SequenceRestResolution::Capture { pattern, .. }) => Some(Box::new(project_pattern_resolution(
                    pattern,
                    bindings,
                    analysis_bindings,
                    snapshot,
                    viewer,
                    runtime_types,
                )?)),
                None => None,
            };
            Ok(ExecutablePattern::List {
                owner_mask: seq_pat.admitted_owners.0,
                elements: elems.into_boxed_slice(),
                rest,
            })
        }
        telos_semantic::match_semantics::PatternResolution::Record(rec) => {
            let mut entries = Vec::with_capacity(rec.fields.len());
            for f in rec.fields.iter() {
                let child = project_pattern_resolution(&f.child, bindings, analysis_bindings, snapshot, viewer, runtime_types)?;
                entries.push((f.key.to_field_key(), child));
            }
            let rest = match &rec.rest {
                None => None,
                Some(telos_semantic::match_semantics::RecordRestResolution::Discard) => Some(Box::new(ExecutablePattern::Wildcard)),
                Some(telos_semantic::match_semantics::RecordRestResolution::Capture { pattern, .. }) => Some(Some(Box::new(project_pattern_resolution(
                    pattern,
                    bindings,
                    analysis_bindings,
                    snapshot,
                    viewer,
                    runtime_types,
                )?)))
                .flatten(),
            };
            Ok(ExecutablePattern::Record {
                entries: entries.into_boxed_slice(),
                rest,
            })
        }
        telos_semantic::match_semantics::PatternResolution::Map(map) => {
            let mut entries = Vec::with_capacity(map.entries.len());
            for e in map.entries.iter() {
                let child = project_pattern_resolution(&e.child, bindings, analysis_bindings, snapshot, viewer, runtime_types)?;
                let key = match &e.key {
                    telos_semantic::match_semantics::ResolvedMapKey::Symbol(s) => telos_ast::ast::MapPatternKey::Symbol(s.to_string()),
                    telos_semantic::match_semantics::ResolvedMapKey::String(s) => telos_ast::ast::MapPatternKey::String(s.to_string()),
                    telos_semantic::match_semantics::ResolvedMapKey::Int(v) => {
                        let s = v.to_string();
                        let (negative, digits) = match s.strip_prefix('-') {
                            Some(rest) => (true, rest.to_string()),
                            None => (false, s),
                        };
                        telos_ast::ast::MapPatternKey::Int { digits, radix: 10, negative }
                    }
                    telos_semantic::match_semantics::ResolvedMapKey::Bool(b) => telos_ast::ast::MapPatternKey::Bool(*b),
                };
                entries.push((key, child));
            }
            Ok(ExecutablePattern::Map {
                mode: map.mode,
                entries: entries.into_boxed_slice(),
            })
        }
    }
}

fn project_associated_resolution(
    resolution: &AssociatedResolution,
    snapshot: &SemanticSnapshot,
    projects: &telos_modules::ProjectUniverse,
    runtime_data_type_roots: &BTreeMap<TypeId, RuntimeTypeRef>,
    caller: Option<&telos_semantic::identity::CallableId>,
) -> Result<(LoweringSiteKind, AssociatedLoweringSpec), ProjectionError> {
    match &resolution.kind {
        AssociatedResolutionKind::ExactValue { member, value_type } => {
            let spec = match member {
                AssociatedMemberId::Variant(v) => {
                    // A nongeneric case has the same canonical singleton
                    // whether it comes from source, a native, or a constant.
                    let construction = match snapshot.enum_semantics.enum_info(&v.owner) {
                        Some(info) if info.generic_signature.is_none() => None,
                        _ => build_variant_construction_spec(snapshot, projects, v, *value_type, 0, runtime_data_type_roots.get(value_type).copied()).ok(),
                    };
                    AssociatedLoweringSpec::SingletonLoad {
                        variant: v.clone(),
                        construction,
                    }
                }
                AssociatedMemberId::DataComponent(dc) => AssociatedLoweringSpec::GetDataComponent {
                    component: dc.clone(),
                    logical_index: dc.index,
                },
                AssociatedMemberId::DataConstructor(dc) => {
                    let dinfo = snapshot
                        .data_semantics
                        .data_info(&dc.owner)
                        .ok_or_else(|| ProjectionError::MissingDataMetadata(dc.owner.clone()))?;
                    let arity = u8::try_from(dinfo.components.len()).map_err(|_| ProjectionError::ArityOverflow(dinfo.components.len()))?;
                    let construction = build_data_construction_spec(
                        snapshot,
                        projects,
                        dc,
                        *value_type,
                        arity,
                        None,
                        runtime_data_type_roots.get(value_type).copied(),
                    )?;
                    AssociatedLoweringSpec::ConstructData {
                        constructor: dc.clone(),
                        arity,
                        construction,
                    }
                }
                AssociatedMemberId::StaticDomain(_) | AssociatedMemberId::TypeMember(_) => {
                    return Err(ProjectionError::StaticAssociatedResultInRuntimeContext);
                }
            };
            Ok((LoweringSiteKind::AssociatedLookup, spec))
        }
        AssociatedResolutionKind::VariantSlotRead { field, .. } => {
            let info = snapshot
                .enum_semantics
                .variant_info(&field.variant)
                .ok_or_else(|| ProjectionError::MissingVariantMetadata(field.variant.clone()))?;
            let index = info
                .fields
                .iter()
                .position(|candidate| candidate.id == *field)
                .ok_or_else(|| ProjectionError::MissingFieldLayout(Box::new(field.clone()), Box::new(field.variant.clone())))?;
            let slot = u16::try_from(index).map_err(|_| ProjectionError::SlotOverflow(index))?;
            Ok((
                LoweringSiteKind::AssociatedLookup,
                AssociatedLoweringSpec::GetVariantSlot { field: field.clone(), slot },
            ))
        }
        AssociatedResolutionKind::TupleProjection { slot, .. } => Ok((
            LoweringSiteKind::AssociatedLookup,
            AssociatedLoweringSpec::GetTupleSlot {
                owner: Arc::new(telos_semantic::metadata::stable_identity::to_stable_callable_with_context(
                    caller.ok_or(ProjectionError::StaticAssociatedResultInRuntimeContext)?,
                    &telos_semantic::metadata::stable_identity::StableIdentityContext::new(projects),
                )),
                labeled: matches!(slot.lane, telos_semantic::types::store::TupleLane::Labeled),
                index: slot.index,
            },
        )),
        AssociatedResolutionKind::DataExpansionField { logical_index, .. } => Ok((
            LoweringSiteKind::AssociatedLookup,
            AssociatedLoweringSpec::GetDataProductSlot { logical_index: *logical_index },
        )),
        AssociatedResolutionKind::ExactCallable { target, callable_type, .. } => {
            let spec = match target {
                InvocationTargetId::Behavioral(c) => AssociatedLoweringSpec::MakeResolvedBoundMethod {
                    target: ExecutableInvocationTarget::Behavioral {
                        lookup_owner: resolution.lookup_owner.clone(),
                        callable: c.clone(),
                        operation: behavioral_operation(c),
                        rest_mode: executable_rest_mode(snapshot, c),
                    },
                },
                InvocationTargetId::VariantConstructor(vc) => {
                    let vinfo = snapshot.enum_semantics.variant_info(&vc.variant);
                    let arity = vinfo.map_or(0, |i| i.fields.len() as u8);
                    let result_type = match snapshot.store.get(*callable_type) {
                        telos_semantic::types::store::TypeData::Callable(call) => call.return_type,
                        _ => *callable_type,
                    };
                    let construction = build_variant_construction_spec(
                        snapshot,
                        projects,
                        &vc.variant,
                        result_type,
                        arity,
                        runtime_data_type_roots.get(&result_type).copied(),
                    )
                    .ok();
                    AssociatedLoweringSpec::MakeVariantConstructorThunk {
                        variant: vc.variant.clone(),
                        operation: variant_constructor_operation(snapshot, &vc.variant)?,
                        construction,
                    }
                }
                InvocationTargetId::DataConstructor(dc) => {
                    let target = project_data_constructor_target(snapshot, projects, dc, *callable_type, None, runtime_data_type_roots)?;
                    let construction = match target {
                        ExecutableInvocationTarget::DataConstructor { construction, .. } => construction,
                        _ => unreachable!(),
                    };
                    AssociatedLoweringSpec::MakeDataConstructorThunk {
                        constructor: dc.clone(),
                        operation: data_constructor_operation(snapshot, dc)?,
                        construction,
                    }
                }
                InvocationTargetId::DataComponent(dc) => AssociatedLoweringSpec::MakeDataComponentThunk {
                    component: dc.clone(),
                    logical_index: dc.index,
                },
            };
            Ok((LoweringSiteKind::AssociatedLookup, spec))
        }
        AssociatedResolutionKind::Family { members, .. } => {
            let mut entries = Vec::new();
            for member in members.iter() {
                let (target, member_kind) = match (&member.member, &member.target) {
                    (AssociatedMemberId::Variant(variant), None) => {
                        let construction = build_variant_construction_spec(
                            snapshot,
                            projects,
                            variant,
                            member.value_type,
                            0,
                            runtime_data_type_roots.get(&member.value_type).copied(),
                        )
                        .ok();
                        (
                            ExecutableFamilyTarget::Singleton {
                                variant: variant.clone(),
                                construction,
                            },
                            FamilyMemberTypeKind::Value,
                        )
                    }
                    (AssociatedMemberId::DataConstructor(dc), _) | (_, Some(InvocationTargetId::DataConstructor(dc))) => {
                        let target = project_data_constructor_target(snapshot, projects, dc, member.value_type, None, runtime_data_type_roots)?;
                        let construction = match target {
                            ExecutableInvocationTarget::DataConstructor { construction, .. } => construction,
                            _ => unreachable!(),
                        };
                        (
                            ExecutableFamilyTarget::DataConstructor {
                                constructor: dc.clone(),
                                construction,
                            },
                            FamilyMemberTypeKind::Callable,
                        )
                    }
                    (AssociatedMemberId::DataComponent(dc), _) | (_, Some(InvocationTargetId::DataComponent(dc))) => (
                        ExecutableFamilyTarget::DataComponent {
                            component: dc.clone(),
                            logical_index: dc.index,
                        },
                        FamilyMemberTypeKind::Callable,
                    ),
                    (AssociatedMemberId::StaticDomain(_) | AssociatedMemberId::TypeMember(_), _) => {
                        continue;
                    }
                    (_, Some(InvocationTargetId::VariantConstructor(vc))) => {
                        let vinfo = snapshot.enum_semantics.variant_info(&vc.variant);
                        let arity = vinfo.map_or(0, |i| i.fields.len() as u8);
                        let result_type = match snapshot.store.get(member.value_type) {
                            telos_semantic::types::store::TypeData::Callable(call) => call.return_type,
                            _ => member.value_type,
                        };
                        let construction = build_variant_construction_spec(
                            snapshot,
                            projects,
                            &vc.variant,
                            result_type,
                            arity,
                            runtime_data_type_roots.get(&result_type).copied(),
                        )
                        .ok();
                        (
                            ExecutableFamilyTarget::VariantConstructor {
                                variant: vc.variant.clone(),
                                construction,
                            },
                            FamilyMemberTypeKind::Callable,
                        )
                    }
                    (_, Some(InvocationTargetId::Behavioral(c))) => (
                        ExecutableFamilyTarget::Behavioral {
                            target: ExecutableInvocationTarget::Behavioral {
                                lookup_owner: resolution.lookup_owner.clone(),
                                callable: c.clone(),
                                operation: member.operation.clone(),
                                rest_mode: executable_rest_mode(snapshot, c),
                            },
                        },
                        FamilyMemberTypeKind::Callable,
                    ),
                };
                entries.push(ExecutableFamilyEntry {
                    operation: member.operation.clone(),
                    member_kind,
                    target,
                });
            }
            let desc = ExecutableFamilyDescriptor {
                entries: entries.into_boxed_slice(),
            };
            Ok((
                LoweringSiteKind::AssociatedLookup,
                AssociatedLoweringSpec::MakeAssociatedFamily { descriptor: Arc::new(desc) },
            ))
        }
        AssociatedResolutionKind::StaticInvoke {
            target,
            result_type,
            argument_mapping,
            ..
        } => {
            let spec = match target {
                InvocationTargetId::VariantConstructor(vc) => {
                    let vinfo = snapshot
                        .enum_semantics
                        .variant_info(&vc.variant)
                        .ok_or_else(|| ProjectionError::MissingVariantMetadata(vc.variant.clone()))?;
                    let arity = u8::try_from(vinfo.fields.len()).map_err(|_| ProjectionError::ArityOverflow(vinfo.fields.len()))?;
                    let construction = build_variant_construction_spec(
                        snapshot,
                        projects,
                        &vc.variant,
                        *result_type,
                        arity,
                        runtime_data_type_roots.get(result_type).copied(),
                    )
                    .ok();
                    AssociatedLoweringSpec::ConstructVariant {
                        variant: vc.variant.clone(),
                        arity,
                        construction,
                    }
                }
                InvocationTargetId::DataConstructor(dc) => {
                    let dinfo = snapshot
                        .data_semantics
                        .data_info(&dc.owner)
                        .ok_or_else(|| ProjectionError::MissingDataMetadata(dc.owner.clone()))?;
                    let arity = u8::try_from(argument_mapping.as_ref().map_or(dinfo.components.len(), |mapping| mapping.len()))
                        .map_err(|_| ProjectionError::ArityOverflow(argument_mapping.as_ref().map_or(dinfo.components.len(), |mapping| mapping.len())))?;
                    let construction = build_data_construction_spec(
                        snapshot,
                        projects,
                        dc,
                        *result_type,
                        arity,
                        argument_mapping.clone(),
                        runtime_data_type_roots.get(result_type).copied(),
                    )?;
                    AssociatedLoweringSpec::ConstructData {
                        constructor: dc.clone(),
                        arity,
                        construction,
                    }
                }
                InvocationTargetId::Behavioral(c) => {
                    let arity = u8::try_from(c.selector.slots.len()).map_err(|_| ProjectionError::ArityOverflow(c.selector.slots.len()))?;
                    AssociatedLoweringSpec::InvokeResolvedAssociated {
                        target: ExecutableInvocationTarget::Behavioral {
                            lookup_owner: resolution.lookup_owner.clone(),
                            callable: c.clone(),
                            operation: behavioral_operation(c),
                            rest_mode: executable_rest_mode(snapshot, c),
                        },
                        arity,
                    }
                }
                InvocationTargetId::DataComponent(_) => {
                    return Err(ProjectionError::InvalidCallableReferenceSpec);
                }
            };
            Ok((LoweringSiteKind::AssociatedInvoke, spec))
        }
        AssociatedResolutionKind::DynamicInvoke { candidates, .. } => {
            let mut exec_candidates = Vec::new();
            for c in candidates.iter() {
                let target = match &c.target {
                    Some(InvocationTargetId::Behavioral(cid)) => Some(ExecutableInvocationTarget::Behavioral {
                        lookup_owner: resolution.lookup_owner.clone(),
                        callable: cid.clone(),
                        operation: c.operation.clone(),
                        rest_mode: executable_rest_mode(snapshot, cid),
                    }),
                    Some(InvocationTargetId::VariantConstructor(vc)) => Some(ExecutableInvocationTarget::VariantConstructor { variant: vc.variant.clone() }),
                    Some(InvocationTargetId::DataConstructor(dc)) => Some(project_data_constructor_target(
                        snapshot,
                        projects,
                        dc,
                        c.value_type,
                        None,
                        runtime_data_type_roots,
                    )?),
                    Some(InvocationTargetId::DataComponent(dc)) => Some(ExecutableInvocationTarget::DataComponent {
                        component: dc.clone(),
                        logical_index: dc.index,
                    }),
                    None => None,
                };
                exec_candidates.push(ExecutableFamilyCandidate {
                    operation: c.operation.clone(),
                    target,
                });
            }
            let spec = AssociatedLoweringSpec::DynamicInvoke {
                candidates: exec_candidates.into_boxed_slice(),
            };
            Ok((LoweringSiteKind::AssociatedInvoke, spec))
        }
        AssociatedResolutionKind::StaticDomain { .. } | AssociatedResolutionKind::StaticTerm { .. } => {
            Err(ProjectionError::StaticAssociatedResultInRuntimeContext)
        }
        AssociatedResolutionKind::CallKeySelector { parameter, .. } => {
            let parameter =
                telos_semantic::metadata::MetadataExporter::new(&snapshot.store, None, None, None, telos_type_meta::header::MetadataProfile::RuntimePublic)
                    .with_project_universe(projects)
                    .export_type_parameter(*parameter)
                    .map_err(|error| ProjectionError::DataTypeMetadata(error.to_string()))?;
            Ok((LoweringSiteKind::AssociatedLookup, AssociatedLoweringSpec::LoadCallKeySelector { parameter }))
        }
    }
}

/// Canonical acquisition inventory projection shared by emission and artifact
/// verification. Never reconstruct the inventory from runtime method tables.
pub(crate) fn project_acquired_family_members(
    spec: &BehavioralFamilySpec,
    members: &[telos_semantic::checker::associated::BoundBehavioralMember],
    snapshot: &SemanticSnapshot,
) -> Result<Box<[ExecutableAcquiredFamilyMember]>, ProjectionError> {
    Ok(members
        .iter()
        .map(|member| {
            let InvocationTargetId::Behavioral(callable) = &member.target else {
                return Err(ProjectionError::InvalidCallableReferenceSpec);
            };
            let domain = match spec {
                BehavioralFamilySpec::Exact(selector) => telos_common::selector::SelectorDomain::exact(selector.clone()),
                BehavioralFamilySpec::Pattern(pattern) => {
                    let TypeData::Callable(ty) = snapshot.store.get(member.callable_type) else {
                        return Err(ProjectionError::InvalidCallableReferenceSpec);
                    };
                    use telos_ast::ast::RestMode;
                    let positional = ty.parameters.iter().any(|p| matches!(p.rest, RestMode::Positional | RestMode::Complete));
                    let labeled = ty.parameters.iter().any(|p| matches!(p.rest, RestMode::Labeled | RestMode::Complete));
                    let base = match &pattern.base {
                        telos_common::selector::SelectorBasePattern::Named(name) => telos_common::selector::SelectorBase::Named(name.clone()),
                        telos_common::selector::SelectorBasePattern::Subscript => telos_common::selector::SelectorBase::Subscript,
                        telos_common::selector::SelectorBasePattern::Any => return Err(ProjectionError::InvalidCallableReferenceSpec),
                    };
                    let selector = Selector::new(base, member.operation.kind, member.operation.slots.clone())
                        .map_err(|_| ProjectionError::InvalidCallableReferenceSpec)?;
                    let domain = if positional || labeled {
                        telos_common::selector::SelectorDomain::with_rest(selector, positional, labeled)
                    } else {
                        telos_common::selector::SelectorDomain::exact(selector)
                    };
                    if !domain.intersects(pattern) {
                        return Err(ProjectionError::InvalidCallableReferenceSpec);
                    }
                    domain
                }
            };
            Ok(ExecutableAcquiredFamilyMember {
                callable: callable.clone(),
                domain,
            })
        })
        .collect::<Result<Vec<_>, _>>()?
        .into_boxed_slice())
}

fn trait_default_surface_slot(
    callable_id: &telos_semantic::identity::CallableId,
    requirement: &telos_semantic::traits::TraitRequirementId,
    requirement_slots: &BTreeMap<telos_semantic::traits::TraitRequirementId, u16>,
    snapshot: &SemanticSnapshot,
) -> Option<u16> {
    if let Some(owner) = callable_id.owner.try_declaration()
        && let Some(surface) = snapshot.trait_surfaces.get(owner)
        && let Some(slot) = surface.requirement_slot(requirement)
    {
        return u16::try_from(slot).ok();
    }
    requirement_slots.get(requirement).copied()
}

/// Projects an `Assumed` or `AbstractRequirement` trait dispatch site into its
/// canonical `TraitRequirementInvocationSpec` (without call-site generics).
pub(crate) fn project_trait_requirement_invocation_for_site(
    site: &telos_semantic::trait_dispatch::TraitDispatchSite,
    requirement_slots: &BTreeMap<telos_semantic::traits::TraitRequirementId, u16>,
    generic_evidence: &telos_semantic::generic_evidence::GenericEvidenceEnvironment,
    callable_id: &telos_semantic::identity::CallableId,
    snapshot: &SemanticSnapshot,
) -> Result<Option<TraitRequirementInvocationSpec>, ProjectionError> {
    match site {
        telos_semantic::trait_dispatch::TraitDispatchSite::Assumed(selection) => {
            let key = telos_semantic::generic_evidence::GenericEvidenceSlotKey::new(selection.conformance.clone(), selection.requirement.clone());
            let requirement_slot = caller_evidence_slot_for(generic_evidence, callable_id, &key, snapshot)
                .ok_or_else(|| ProjectionError::MissingTraitRequirementSlot(selection.requirement.clone()))?;
            Ok(Some(TraitRequirementInvocationSpec {
                requirement: selection.requirement.clone(),
                requirement_slot,
                call_environment_recipe: None,
                call_selector: None,
            }))
        }
        telos_semantic::trait_dispatch::TraitDispatchSite::HeaderAssumed { coordinate, .. } => {
            let requirement_slot = project_header_witness_slot(coordinate, generic_evidence, snapshot)?;
            Ok(Some(TraitRequirementInvocationSpec {
                requirement: coordinate.requirement.clone(),
                requirement_slot,
                call_environment_recipe: None,
                call_selector: None,
            }))
        }
        telos_semantic::trait_dispatch::TraitDispatchSite::AbstractRequirement { requirement } => {
            let Some(raw_slot) = trait_default_surface_slot(callable_id, requirement, requirement_slots, snapshot) else {
                return Err(ProjectionError::MissingTraitRequirementSlot(requirement.clone()));
            };
            let prefix = evidence_prefix_with_header_suffix(generic_evidence, snapshot)?;
            let requirement_slot = u16::try_from(prefix)
                .ok()
                .and_then(|prefix| prefix.checked_add(raw_slot))
                .ok_or(ProjectionError::SlotOverflow(prefix + usize::from(raw_slot)))?;
            Ok(Some(TraitRequirementInvocationSpec {
                requirement: requirement.clone(),
                requirement_slot,
                call_environment_recipe: None,
                call_selector: None,
            }))
        }
        _ => Ok(None),
    }
}

/// A generic self-conformance points at the same trait view and slot as
/// direct existential dispatch. A missing surface cannot use a fallback.
pub(crate) fn packed_requirement(
    snapshot: &SemanticSnapshot,
    trait_ref: &telos_semantic::traits::TraitRef,
    requirement: &telos_semantic::traits::TraitRequirementId,
) -> Result<ExistentialRequirementInvocationSpec, ProjectionError> {
    let member = snapshot
        .trait_surfaces
        .get(&trait_ref.declaration)
        .and_then(|surface| surface.get(requirement))
        .ok_or_else(|| ProjectionError::MissingTraitRequirementSlot(requirement.clone()))?;
    project_existential_requirement_invocation_spec(
        &telos_semantic::trait_dispatch::ExistentialDispatchSelection {
            trait_ref: trait_ref.clone(),
            requirement: requirement.clone(),
            signature: member.signature.clone(),
        },
        &BTreeMap::new(),
        snapshot,
    )
}

/// Projects an `ExistentialDispatchSelection` into its canonical
/// `ExistentialRequirementInvocationSpec`, preserving supertrait view index,
/// requirement slot, and `Self`-result erasure flag.
pub(crate) fn project_existential_requirement_invocation_spec(
    selection: &telos_semantic::trait_dispatch::ExistentialDispatchSelection,
    requirement_slots: &BTreeMap<telos_semantic::traits::TraitRequirementId, u16>,
    snapshot: &SemanticSnapshot,
) -> Result<ExistentialRequirementInvocationSpec, ProjectionError> {
    let surface = snapshot
        .trait_surfaces
        .get(&selection.trait_ref.declaration)
        .ok_or_else(|| ProjectionError::GenericEvidenceLayout(format!("missing trait surface for target trait {:?}", selection.trait_ref.declaration)))?;
    let (view_hint, target_trait_ref) = if selection.requirement.owner == selection.trait_ref.declaration {
        (0u16, selection.trait_ref.clone())
    } else {
        let supertrait_match = surface
            .transitive_supertraits
            .iter()
            .enumerate()
            .find(|(_, st)| st.declaration == selection.requirement.owner);
        if let Some((idx, st)) = supertrait_match {
            let substituted_st = substitute_supertrait_ref(surface, &selection.trait_ref.arguments, st, &snapshot.store);
            ((idx + 1) as u16, substituted_st)
        } else {
            (0u16, selection.trait_ref.clone())
        }
    };
    let req_surface = snapshot
        .trait_surfaces
        .get(&selection.requirement.owner)
        .ok_or_else(|| ProjectionError::GenericEvidenceLayout(format!("missing trait surface for requirement owner {:?}", selection.requirement.owner)))?;
    let slot = req_surface
        .requirement_slot(&selection.requirement)
        .map(|s| s as u16)
        .or_else(|| requirement_slots.get(&selection.requirement).copied())
        .ok_or_else(|| ProjectionError::MissingTraitRequirementSlot(selection.requirement.clone()))?;
    let erases_self_result = selection
        .signature
        .declared_return
        .canonical_type()
        .is_some_and(|ret_ty| matches!(snapshot.store.get(ret_ty), TypeData::Existential { .. } | TypeData::SelfType(_)));
    Ok(ExistentialRequirementInvocationSpec {
        trait_ref: target_trait_ref,
        requirement: selection.requirement.clone(),
        view_hint,
        slot,
        erases_self_result,
        call_selector: None,
    })
}

#[allow(clippy::too_many_arguments)]
fn project_callable_reference_resolution(
    resolution: &CallableReferenceResolution,
    snapshot: &SemanticSnapshot,
    projects: &telos_modules::ProjectUniverse,
    expr_analysis: &telos_semantic::checker::analysis::ExpressionAnalysis,
    requirement_slots: &BTreeMap<telos_semantic::traits::TraitRequirementId, u16>,
    generic_evidence: &telos_semantic::generic_evidence::GenericEvidenceEnvironment,
    callable_id: &telos_semantic::identity::CallableId,
    runtime_data_type_roots: &BTreeMap<TypeId, RuntimeTypeRef>,
    runtime_call_environment_recipes: &BTreeMap<CallEnvironmentSite, Arc<RuntimeCallEnvironmentRecipe>>,
    conditional_call_environment_recipes: &BTreeMap<(CallEnvironmentSite, telos_semantic::identity::CallableId), Arc<RuntimeCallEnvironmentRecipe>>,
) -> Result<CallableReferenceLoweringSpec, ProjectionError> {
    let range = expr_analysis.range;
    match &resolution.kind {
        CallableReferenceResolutionKind::BoundFamily { family_type, spec, members } => {
            let retained_family_type = retained_bound_family_type(snapshot, *family_type, spec, members, expr_analysis.knowledge.ty())?;
            let result_type = if telos_semantic::metadata::export::MetadataExporter::is_type_form_exportable(&snapshot.store, retained_family_type) {
                let runtime_type = runtime_data_type_roots
                    .get(&retained_family_type)
                    .copied()
                    .ok_or(ProjectionError::InvalidCallableReferenceSpec)?;
                Some(runtime_type_recipe_for(&snapshot.store, retained_family_type, runtime_type))
            } else {
                None
            };
            if let BehavioralFamilySpec::Exact(selector) = spec
                && members.len() == 1
                && let Some(site) = members[0].trait_dispatch.as_ref()
            {
                match site {
                    telos_semantic::trait_dispatch::TraitDispatchSite::Assumed(_)
                    | telos_semantic::trait_dispatch::TraitDispatchSite::HeaderAssumed { .. }
                    | telos_semantic::trait_dispatch::TraitDispatchSite::AbstractRequirement { .. } => {
                        let invocation = project_trait_requirement_invocation_for_site(site, requirement_slots, generic_evidence, callable_id, snapshot)?
                            .ok_or(ProjectionError::InvalidCallableReferenceSpec)?;
                        if selector != &invocation.requirement.selector {
                            return Err(ProjectionError::InvalidCallableReferenceSpec);
                        }
                        return Ok(CallableReferenceLoweringSpec::MakeAssumedFamily { invocation, result_type });
                    }
                    telos_semantic::trait_dispatch::TraitDispatchSite::Existential(selection) => {
                        if selector != &selection.requirement.selector {
                            return Err(ProjectionError::InvalidCallableReferenceSpec);
                        }
                        let invocation = project_existential_requirement_invocation_spec(selection, requirement_slots, snapshot)?;
                        return Ok(CallableReferenceLoweringSpec::MakeExistentialFamily { invocation, result_type });
                    }
                    telos_semantic::trait_dispatch::TraitDispatchSite::Evidenced(_) => {}
                }
            }
            let admitted_members = project_acquired_family_members(spec, members, snapshot)?;
            let trait_invocation = if matches!(spec, BehavioralFamilySpec::Exact(_))
                && members.len() == 1
                && let Some(telos_semantic::trait_dispatch::TraitDispatchSite::Evidenced(selection)) = members[0].trait_dispatch.as_ref()
            {
                let call_site = CallEnvironmentSite::for_expression(expr_analysis);
                Some(Box::new(project_evidenced_trait_invocation_spec(
                    selection,
                    call_site,
                    requirement_slots,
                    runtime_call_environment_recipes,
                    generic_evidence,
                    callable_id,
                    snapshot,
                    projects,
                )?))
            } else {
                None
            };
            let mut pattern_trait_invocations = Vec::new();
            let mut pattern_assumed_invocations = Vec::new();
            let mut pattern_existential_invocations = Vec::new();
            if matches!(spec, BehavioralFamilySpec::Pattern(_)) {
                for (index, member) in members.iter().enumerate() {
                    let Some(site) = &member.trait_dispatch else { continue };
                    let index = u16::try_from(index).map_err(|_| ProjectionError::SlotOverflow(index))?;
                    match site {
                        telos_semantic::trait_dispatch::TraitDispatchSite::Evidenced(selection) => {
                            // A pattern acquisition has no single method specialization.
                            // Project each selected member independently.
                            let invocation = project_evidenced_trait_invocation_spec(
                                selection,
                                CallEnvironmentSite::for_expression(expr_analysis),
                                requirement_slots,
                                &BTreeMap::new(),
                                generic_evidence,
                                callable_id,
                                snapshot,
                                projects,
                            )?;
                            pattern_trait_invocations.push((index, invocation));
                        }
                        telos_semantic::trait_dispatch::TraitDispatchSite::Assumed(_)
                        | telos_semantic::trait_dispatch::TraitDispatchSite::HeaderAssumed { .. }
                        | telos_semantic::trait_dispatch::TraitDispatchSite::AbstractRequirement { .. } => {
                            if let Some(invocation) =
                                project_trait_requirement_invocation_for_site(site, requirement_slots, generic_evidence, callable_id, snapshot)?
                            {
                                pattern_assumed_invocations.push((index, invocation));
                            }
                        }
                        telos_semantic::trait_dispatch::TraitDispatchSite::Existential(selection) => {
                            let invocation = project_existential_requirement_invocation_spec(selection, requirement_slots, snapshot)?;
                            pattern_existential_invocations.push((index, invocation));
                        }
                    }
                }
            }
            let conditional_members = members
                .iter()
                .filter_map(|member| {
                    let selection = member.conditional.as_ref()?;
                    Some(ExecutableConditionalFamilyEntry {
                        operation: member.operation.clone(),
                        impl_id: selection.impl_id.clone(),
                        callable: selection.callable.clone(),
                        declaring_owner: selection.declaring_owner.clone(),
                        side: selection.side,
                        call_environment_recipe: conditional_call_environment_recipes
                            .get(&(CallEnvironmentSite::source_range(range), selection.callable.clone()))
                            .cloned()
                            .or_else(|| runtime_call_environment_recipes.get(&CallEnvironmentSite::source_range(range)).cloned()),
                    })
                })
                .collect::<Vec<_>>()
                .into_boxed_slice();
            Ok(CallableReferenceLoweringSpec::MakeBoundFamily {
                spec: spec.clone(),
                result_type,
                admitted_members,
                conditional_members,
                trait_invocation,
                pattern_trait_invocations: pattern_trait_invocations.into_boxed_slice(),
                pattern_assumed_invocations: pattern_assumed_invocations.into_boxed_slice(),
                pattern_existential_invocations: pattern_existential_invocations.into_boxed_slice(),
            })
        }
        CallableReferenceResolutionKind::UnboundFamily {
            callable_type, spec, members, ..
        } => {
            let admitted_members = project_acquired_family_members(spec, members, snapshot)?;
            let trait_invocation = if matches!(spec, BehavioralFamilySpec::Exact(_))
                && members.len() == 1
                && let Some(telos_semantic::trait_dispatch::TraitDispatchSite::Evidenced(selection)) = members[0].trait_dispatch.as_ref()
            {
                Some(Box::new(project_evidenced_trait_invocation_spec(
                    selection,
                    CallEnvironmentSite::for_expression(expr_analysis),
                    requirement_slots,
                    runtime_call_environment_recipes,
                    generic_evidence,
                    callable_id,
                    snapshot,
                    projects,
                )?))
            } else {
                None
            };
            let mut pattern_trait_invocations = Vec::new();
            let mut pattern_assumed_invocations = Vec::new();
            let mut pattern_existential_invocations = Vec::new();
            for (index, member) in members.iter().enumerate() {
                let Some(site) = &member.trait_dispatch else { continue };
                let index = u16::try_from(index).map_err(|_| ProjectionError::SlotOverflow(index))?;
                match site {
                    telos_semantic::trait_dispatch::TraitDispatchSite::Evidenced(selection) => {
                        if trait_invocation.is_some() && index == 0 {
                            continue;
                        }
                        let invocation = project_evidenced_trait_invocation_spec(
                            selection,
                            CallEnvironmentSite::for_expression(expr_analysis),
                            requirement_slots,
                            &BTreeMap::new(),
                            generic_evidence,
                            callable_id,
                            snapshot,
                            projects,
                        )?;
                        pattern_trait_invocations.push((index, invocation));
                    }
                    telos_semantic::trait_dispatch::TraitDispatchSite::Assumed(_)
                    | telos_semantic::trait_dispatch::TraitDispatchSite::HeaderAssumed { .. }
                    | telos_semantic::trait_dispatch::TraitDispatchSite::AbstractRequirement { .. } => {
                        if let Some(invocation) =
                            project_trait_requirement_invocation_for_site(site, requirement_slots, generic_evidence, callable_id, snapshot)?
                        {
                            pattern_assumed_invocations.push((index, invocation));
                        }
                    }
                    telos_semantic::trait_dispatch::TraitDispatchSite::Existential(selection) => {
                        pattern_existential_invocations.push((index, project_existential_requirement_invocation_spec(selection, requirement_slots, snapshot)?));
                    }
                }
            }
            let conditional_members = members
                .iter()
                .filter_map(|member| {
                    let selection = member.conditional.as_ref()?;
                    Some(ExecutableConditionalFamilyEntry {
                        operation: member.operation.clone(),
                        impl_id: selection.impl_id.clone(),
                        callable: selection.callable.clone(),
                        declaring_owner: selection.declaring_owner.clone(),
                        side: selection.side,
                        call_environment_recipe: conditional_call_environment_recipes
                            .get(&(CallEnvironmentSite::source_range(range), selection.callable.clone()))
                            .cloned()
                            .or_else(|| runtime_call_environment_recipes.get(&CallEnvironmentSite::source_range(range)).cloned()),
                    })
                })
                .collect::<Vec<_>>()
                .into_boxed_slice();
            Ok(CallableReferenceLoweringSpec::MakeUnboundFamily {
                spec: spec.clone(),
                callable: callable_type.is_some(),
                admitted_members,
                conditional_members,
                trait_invocation,
                pattern_trait_invocations: pattern_trait_invocations.into_boxed_slice(),
                pattern_assumed_invocations: pattern_assumed_invocations.into_boxed_slice(),
                pattern_existential_invocations: pattern_existential_invocations.into_boxed_slice(),
            })
        }
        CallableReferenceResolutionKind::Associated(associated) => {
            let (_, spec) = project_associated_resolution(associated, snapshot, projects, runtime_data_type_roots, None)?;
            match spec {
                AssociatedLoweringSpec::MakeResolvedBoundMethod { target } => Ok(CallableReferenceLoweringSpec::MakeResolvedBoundMethod { target }),
                AssociatedLoweringSpec::MakeVariantConstructorThunk {
                    variant,
                    operation,
                    construction,
                } => Ok(CallableReferenceLoweringSpec::MakeVariantConstructorThunk {
                    variant,
                    operation,
                    construction,
                }),
                AssociatedLoweringSpec::MakeDataConstructorThunk {
                    constructor,
                    operation,
                    construction,
                } => Ok(CallableReferenceLoweringSpec::MakeDataConstructorThunk {
                    constructor,
                    operation,
                    construction,
                }),
                AssociatedLoweringSpec::MakeDataComponentThunk { component, logical_index } => {
                    Ok(CallableReferenceLoweringSpec::MakeDataComponentThunk { component, logical_index })
                }
                AssociatedLoweringSpec::MakeAssociatedFamily { descriptor } => Ok(CallableReferenceLoweringSpec::MakeAssociatedFamily { descriptor }),
                _ => Err(ProjectionError::InvalidCallableReferenceSpec),
            }
        }
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) enum ProjectedAntecedentSlot {
    Selection {
        slot: u16,
        selection: telos_semantic::impls::RequirementSelectionTemplate,
        selector: telos_common::selector::Selector,
        nested: Box<[ProjectedAntecedentSlot]>,
    },
    Assumed {
        slot: u16,
        conformance: telos_semantic::generic_evidence::GenericConformanceKey,
        requirement: telos_semantic::traits::TraitRequirementId,
        selector: telos_common::selector::Selector,
    },
}

impl ProjectedAntecedentSlot {
    pub(crate) fn requires_call_environment_recipe(&self) -> bool {
        match self {
            Self::Assumed { .. } => true,
            Self::Selection { nested, .. } => !nested.is_empty(),
        }
    }
}

const MAX_ANTECEDENT_PROJECTION_DEPTH: usize = 32;

pub(crate) fn exact_prerequisite_has_flat_runtime_environment(exact: &telos_semantic::impls::ConformanceEvidence) -> bool {
    !exact
        .trait_header_contract
        .iter()
        .any(|constraint| matches!(constraint, telos_semantic::types::parameter::GenericConstraint::Conforms { .. }))
        && exact.trait_header_conformance_proofs.as_ref().is_some_and(|proofs| proofs.is_empty())
}

/// Whether a derived prerequisite carries a runtime environment of its own.
pub(crate) fn derived_prerequisite_has_runtime_environment(derived: &telos_semantic::generic_evidence::DerivedConformanceEvidence) -> bool {
    !derived.nested.is_empty() || !derived.impl_bindings.bindings().is_empty()
}

/// Whether every layout slot that `derived` fills for `conformance` selects a
/// callable that never reads the impl's runtime environment.
///
/// A non-conditional inherent callable dispatches on the receiver and takes its
/// class instantiation from it. A trait default sees only the trait's own
/// `Self` contract, never the impl's type bindings or nested proofs. Impl-body
/// callables (`ConformanceCallable`) and conditional inherent selections do read
/// that environment, so they are not receiver-dispatched.
pub(crate) fn derived_prerequisite_slots_are_receiver_dispatched(
    derived: &telos_semantic::generic_evidence::DerivedConformanceEvidence,
    conformance: &telos_semantic::generic_evidence::GenericConformanceKey,
    layout: &telos_semantic::generic_evidence::GenericEvidenceLayout,
) -> bool {
    layout
        .slots
        .iter()
        .filter(|(slot_key, _)| slot_key.conformance == *conformance)
        .all(|(slot_key, _)| {
            matches!(
                derived.requirements().get(&slot_key.requirement),
                Some(
                    telos_semantic::impls::RequirementSelectionTemplate::InherentCallable { conditional_impl: None, .. }
                        | telos_semantic::impls::RequirementSelectionTemplate::TraitDefault { .. }
                )
            )
        })
}

fn project_derived_antecedent_slots_inner(
    constraints: &[telos_semantic::types::parameter::GenericConstraint],
    nested: &[telos_semantic::generic_evidence::NestedGenericEvidence],
    layout: &telos_semantic::generic_evidence::GenericEvidenceLayout,
    snapshot: Option<&SemanticSnapshot>,
    active: &mut BTreeSet<telos_semantic::generic_evidence::GenericConformanceKey>,
    depth: usize,
) -> Result<Box<[ProjectedAntecedentSlot]>, ProjectionError> {
    use telos_semantic::generic_evidence::{GenericConformanceEvidence, GenericConformanceKey, NestedGenericEvidence};
    use telos_semantic::types::parameter::GenericConstraint;

    if constraints.len() != nested.len() {
        return Err(ProjectionError::GenericEvidenceLayout(format!(
            "derived nested proof count {} does not match source constraint count {}",
            nested.len(),
            constraints.len()
        )));
    }

    let mut antecedent_slots = Vec::new();
    for (index, (constraint, nested_item)) in constraints.iter().zip(nested.iter()).enumerate() {
        match (constraint, nested_item) {
            (GenericConstraint::Conforms { subject, trait_ref }, NestedGenericEvidence::Conformance(nested_conformance)) => {
                let source_conformance_key = GenericConformanceKey::new(subject.clone(), trait_ref.clone());
                let actual_conformance_key = nested_conformance.key();
                if actual_conformance_key.trait_ref != *trait_ref {
                    return Err(ProjectionError::GenericEvidenceLayout(format!(
                        "derived nested proof at source constraint {index} trait {:?} does not match expected source constraint trait {:?}",
                        actual_conformance_key.trait_ref, trait_ref
                    )));
                }

                let nested_exact_slots: Box<[ProjectedAntecedentSlot]> = match nested_conformance {
                    GenericConformanceEvidence::Exact(exact) if !exact_prerequisite_has_flat_runtime_environment(exact) => {
                        let Some(snapshot) = snapshot else {
                            return Err(ProjectionError::UnsupportedContextualRealizationEvidence(
                                "recursive exact trait-header runtime environments require a semantic snapshot",
                            ));
                        };
                        project_antecedent_slots_inner(nested_conformance, snapshot, active, depth + 1)?
                    }
                    GenericConformanceEvidence::Derived(derived)
                        // A derived prerequisite whose impl carries its own
                        // runtime environment (type bindings or nested proofs)
                        // can only fill an antecedent slot when no slot it fills
                        // reads that environment (see
                        // `derived_prerequisite_slots_are_receiver_dispatched`).
                        if derived_prerequisite_has_runtime_environment(derived)
                            && !derived_prerequisite_slots_are_receiver_dispatched(derived, &source_conformance_key, layout)
                        => {
                            return Err(ProjectionError::UnsupportedContextualRealizationEvidence(
                                "nested derived conformance runtime environments with non-empty nested evidence or type bindings are not supported",
                            ));
                        }
                    _ => Box::new([]),
                };

                for (slot_key, target_slot) in layout.slots.iter().filter(|(slot_key, _)| slot_key.conformance == source_conformance_key) {
                    match nested_conformance {
                        GenericConformanceEvidence::Exact(exact) => {
                            let selection = exact.requirements.get(&slot_key.requirement).cloned().ok_or_else(|| {
                                ProjectionError::GenericEvidenceLayout(format!(
                                    "derived conformance at source constraint {index} lacks selected requirement {:?}",
                                    slot_key.requirement
                                ))
                            })?;
                            if telos_semantic::trait_dispatch::selected_callable(&selection).is_none() {
                                return Err(ProjectionError::GenericEvidenceLayout(format!(
                                    "derived conformance at source constraint {index} selects non-callable runtime requirement {:?}",
                                    slot_key.requirement
                                )));
                            }
                            if matches!(selection, telos_semantic::impls::RequirementSelectionTemplate::ConditionalInherent { .. })
                                || matches!(
                                    selection,
                                    telos_semantic::impls::RequirementSelectionTemplate::InherentCallable { conditional_impl: Some(_), .. }
                                )
                            {
                                return Err(ProjectionError::UnsupportedContextualRealizationEvidence(
                                    "conditional inherent selections in derived antecedent slots are not supported without specialized runtime environment",
                                ));
                            }
                            antecedent_slots.push(ProjectedAntecedentSlot::Selection {
                                slot: *target_slot,
                                selection,
                                selector: slot_key.requirement.selector.clone(),
                                nested: nested_exact_slots.clone(),
                            });
                        }
                        GenericConformanceEvidence::Derived(derived) => {
                            let selection = derived.requirements().get(&slot_key.requirement).cloned().ok_or_else(|| {
                                ProjectionError::GenericEvidenceLayout(format!(
                                    "derived conformance at source constraint {index} lacks selected requirement {:?}",
                                    slot_key.requirement
                                ))
                            })?;
                            if telos_semantic::trait_dispatch::selected_callable(&selection).is_none() {
                                return Err(ProjectionError::GenericEvidenceLayout(format!(
                                    "derived conformance at source constraint {index} selects non-callable runtime requirement {:?}",
                                    slot_key.requirement
                                )));
                            }
                            if matches!(selection, telos_semantic::impls::RequirementSelectionTemplate::ConditionalInherent { .. })
                                || matches!(
                                    selection,
                                    telos_semantic::impls::RequirementSelectionTemplate::InherentCallable { conditional_impl: Some(_), .. }
                                )
                            {
                                return Err(ProjectionError::UnsupportedContextualRealizationEvidence(
                                    "conditional inherent selections in derived antecedent slots are not supported without specialized runtime environment",
                                ));
                            }
                            antecedent_slots.push(ProjectedAntecedentSlot::Selection {
                                slot: *target_slot,
                                selection,
                                selector: slot_key.requirement.selector.clone(),
                                nested: Box::new([]),
                            });
                        }
                        GenericConformanceEvidence::Assumed(assumed) => {
                            if !assumed.has_direct_runtime_authority() {
                                return Err(ProjectionError::UnsupportedContextualRealizationEvidence(
                                    "assumed prerequisite has no direct transport authority",
                                ));
                            }
                            antecedent_slots.push(ProjectedAntecedentSlot::Assumed {
                                slot: *target_slot,
                                conformance: assumed.key.clone(),
                                requirement: slot_key.requirement.clone(),
                                selector: slot_key.requirement.selector.clone(),
                            });
                        }
                        GenericConformanceEvidence::CompilerDerived(_) => {
                            return Err(ProjectionError::UnsupportedContextualRealizationEvidence(
                                "compiler-derived antecedent evidence has no runtime witness table",
                            ));
                        }
                    }
                }
            }
            (GenericConstraint::Equivalent { .. }, NestedGenericEvidence::Equivalent) | (GenericConstraint::Subtype { .. }, NestedGenericEvidence::Subtype) => {
            }
            _ => {
                return Err(ProjectionError::GenericEvidenceLayout(format!(
                    "derived nested proof at source constraint {index} does not align with its source constraint"
                )));
            }
        }
    }
    Ok(antecedent_slots.into_boxed_slice())
}

/// Authenticate the complete normalized header proof table before selecting
/// any executable prerequisite. A correctly keyed map entry is not by itself
/// authority: the contained evidence must prove that exact proposition.
fn checked_exact_header_proofs(
    exact: &telos_semantic::impls::ConformanceEvidence,
) -> Result<
    &telos_semantic::checker::analysis_map::AnalysisMap<
        telos_semantic::generic_evidence::GenericConformanceKey,
        telos_semantic::generic_evidence::GenericConformanceEvidence,
    >,
    ProjectionError,
> {
    use telos_semantic::generic_evidence::GenericConformanceKey;
    use telos_semantic::types::parameter::GenericConstraint;
    let proofs = exact
        .trait_header_conformance_proofs
        .as_ref()
        .ok_or(ProjectionError::UnsupportedContextualRealizationEvidence(
            "exact trait-header evidence was not proof-complete",
        ))?;
    let expected = exact
        .trait_header_contract
        .iter()
        .filter_map(|constraint| match constraint {
            GenericConstraint::Conforms { subject, trait_ref } => Some(GenericConformanceKey::new(subject.clone(), trait_ref.clone())),
            _ => None,
        })
        .collect::<std::collections::BTreeSet<_>>();
    if expected.len() != proofs.len() || !expected.iter().all(|key| proofs.contains_key(key)) {
        return Err(ProjectionError::GenericEvidenceLayout(
            "published exact trait-header proofs do not match the normalized obligations".into(),
        ));
    }
    for (key, proof) in proofs.iter() {
        if proof.key() != *key {
            return Err(ProjectionError::GenericEvidenceLayout(
                "published trait-header proof payload does not authenticate its normalized proposition".into(),
            ));
        }
    }
    Ok(proofs)
}

pub(crate) fn project_antecedent_slots(
    evidence: &telos_semantic::generic_evidence::GenericConformanceEvidence,
    snapshot: &SemanticSnapshot,
) -> Result<Box<[ProjectedAntecedentSlot]>, ProjectionError> {
    let mut active = BTreeSet::new();
    project_antecedent_slots_inner(evidence, snapshot, &mut active, 0)
}

fn project_antecedent_slots_inner(
    evidence: &telos_semantic::generic_evidence::GenericConformanceEvidence,
    snapshot: &SemanticSnapshot,
    active: &mut BTreeSet<telos_semantic::generic_evidence::GenericConformanceKey>,
    depth: usize,
) -> Result<Box<[ProjectedAntecedentSlot]>, ProjectionError> {
    if depth > MAX_ANTECEDENT_PROJECTION_DEPTH {
        return Err(ProjectionError::GenericEvidenceLayout(
            "antecedent conformance projection exceeded maximum recursion depth".into(),
        ));
    }
    let evidence_key = evidence.key();
    if !active.insert(evidence_key.clone()) {
        return Err(ProjectionError::GenericEvidenceLayout(format!(
            "cyclic antecedent conformance evidence for {evidence_key:?}"
        )));
    }
    let result = match evidence {
        telos_semantic::generic_evidence::GenericConformanceEvidence::Derived(derived) => {
            let nested_signature = match &derived.origin {
                telos_semantic::generic_evidence::DerivedConformanceOrigin::ConditionalSource { exact_source } => snapshot
                    .conformance_witness_plans
                    .get(&exact_source.source_head)
                    .and_then(|plan| plan.generic_signature.as_ref()),
                telos_semantic::generic_evidence::DerivedConformanceOrigin::GuardedRule { rule, .. } => Some(&rule.generic_signature),
            };
            if let Some(nested_sig) = nested_signature {
                let nested_layout = telos_semantic::generic_evidence::GenericEvidenceEnvironment::try_from_constraints(
                    &nested_sig.constraints,
                    nested_sig.owner.clone(),
                    &snapshot.trait_surfaces,
                )
                .map_err(|error| ProjectionError::GenericEvidenceLayout(format!("{error:?}")))?;
                project_derived_antecedent_slots_inner(&nested_sig.constraints, &derived.nested, nested_layout.layout(), Some(snapshot), active, depth)
            } else if derived.nested.is_empty() {
                Ok(Box::new([]) as Box<[_]>)
            } else {
                Err(ProjectionError::GenericEvidenceLayout(
                    "derived conformance has nested proofs but no published source signature".into(),
                ))
            }
        }
        telos_semantic::generic_evidence::GenericConformanceEvidence::Exact(exact) => (|| -> Result<Box<[ProjectedAntecedentSlot]>, ProjectionError> {
            let trait_sig = snapshot
                .trait_headers
                .get(&exact.exact_trait_ref.declaration)
                .and_then(|h| h.generic_signature.as_ref());
            let Some(trait_sig) = trait_sig else {
                if exact.trait_header_contract.is_empty() {
                    return Ok(Box::new([]));
                }
                return Err(ProjectionError::GenericEvidenceLayout(
                    "proof-complete exact evidence has trait-header obligations but no current trait signature".into(),
                ));
            };
            let prerequisite_proofs = checked_exact_header_proofs(exact)?;
            if trait_sig.constraints.len() != exact.trait_header_contract.len() {
                return Err(ProjectionError::GenericEvidenceLayout(
                    "normalized exact trait-header contract does not align with its declared signature".into(),
                ));
            }
            let nested_layout = telos_semantic::generic_evidence::GenericEvidenceEnvironment::try_from_constraints(
                &trait_sig.constraints,
                trait_sig.owner.clone(),
                &snapshot.trait_surfaces,
            )
            .map_err(|error| ProjectionError::GenericEvidenceLayout(format!("{error:?}")))?;

            let mut antecedent_slots = Vec::new();
            for (declared, normalized) in trait_sig.constraints.iter().zip(exact.trait_header_contract.iter()) {
                match (declared, normalized) {
                    (
                        telos_semantic::types::parameter::GenericConstraint::Conforms { subject, trait_ref },
                        telos_semantic::types::parameter::GenericConstraint::Conforms {
                            subject: normalized_subject,
                            trait_ref: normalized_trait_ref,
                        },
                    ) => {
                        let layout_key = telos_semantic::generic_evidence::GenericConformanceKey::new(subject.clone(), trait_ref.clone());
                        let proof_key = telos_semantic::generic_evidence::GenericConformanceKey::new(normalized_subject.clone(), normalized_trait_ref.clone());
                        let prerequisite = prerequisite_proofs
                            .get(&proof_key)
                            .ok_or_else(|| ProjectionError::GenericEvidenceLayout(format!("missing published exact proof for {proof_key:?}")))?;
                        match prerequisite {
                            telos_semantic::generic_evidence::GenericConformanceEvidence::Exact(prerequisite_exact) => {
                                let nested = if exact_prerequisite_has_flat_runtime_environment(prerequisite_exact) {
                                    Box::new([])
                                } else {
                                    project_antecedent_slots_inner(prerequisite, snapshot, active, depth + 1)?
                                };
                                for (slot_key, target_slot) in nested_layout.layout().slots.iter().filter(|(slot_key, _)| slot_key.conformance == layout_key) {
                                    let selection = prerequisite_exact
                                        .requirements
                                        .get(&slot_key.requirement)
                                        .cloned()
                                        .ok_or_else(|| ProjectionError::MissingTraitRequirementSlot(slot_key.requirement.clone()))?;
                                    if matches!(selection, telos_semantic::impls::RequirementSelectionTemplate::ConditionalInherent { .. })
                                        || matches!(
                                            selection,
                                            telos_semantic::impls::RequirementSelectionTemplate::InherentCallable { conditional_impl: Some(_), .. }
                                        )
                                    {
                                        return Err(ProjectionError::UnsupportedContextualRealizationEvidence(
                                            "conditional inherent selections in exact antecedent slots are not supported without specialized runtime environment",
                                        ));
                                    }
                                    antecedent_slots.push(ProjectedAntecedentSlot::Selection {
                                        slot: *target_slot,
                                        selection,
                                        selector: slot_key.requirement.selector.clone(),
                                        nested: nested.clone(),
                                    });
                                }
                            }
                            telos_semantic::generic_evidence::GenericConformanceEvidence::Derived(prerequisite_derived) => {
                                if derived_prerequisite_has_runtime_environment(prerequisite_derived)
                                    && !derived_prerequisite_slots_are_receiver_dispatched(prerequisite_derived, &layout_key, nested_layout.layout())
                                {
                                    return Err(ProjectionError::UnsupportedContextualRealizationEvidence(
                                        "nested derived conformance runtime environments with non-empty nested evidence or type bindings are not supported",
                                    ));
                                }
                                for (slot_key, target_slot) in nested_layout.layout().slots.iter().filter(|(slot_key, _)| slot_key.conformance == layout_key) {
                                    let selection = prerequisite_derived
                                        .requirements()
                                        .get(&slot_key.requirement)
                                        .cloned()
                                        .ok_or_else(|| ProjectionError::MissingTraitRequirementSlot(slot_key.requirement.clone()))?;
                                    if telos_semantic::trait_dispatch::selected_callable(&selection).is_none() {
                                        return Err(ProjectionError::GenericEvidenceLayout(format!(
                                            "exact trait-header derived prerequisite selects non-callable runtime requirement {:?}",
                                            slot_key.requirement
                                        )));
                                    }
                                    if matches!(selection, telos_semantic::impls::RequirementSelectionTemplate::ConditionalInherent { .. })
                                        || matches!(
                                            selection,
                                            telos_semantic::impls::RequirementSelectionTemplate::InherentCallable { conditional_impl: Some(_), .. }
                                        )
                                    {
                                        return Err(ProjectionError::UnsupportedContextualRealizationEvidence(
                                            "conditional inherent selections in derived antecedent slots are not supported without specialized runtime environment",
                                        ));
                                    }
                                    antecedent_slots.push(ProjectedAntecedentSlot::Selection {
                                        slot: *target_slot,
                                        selection,
                                        selector: slot_key.requirement.selector.clone(),
                                        nested: Box::new([]),
                                    });
                                }
                            }
                            _ => {
                                return Err(ProjectionError::UnsupportedContextualRealizationEvidence(
                                    "exact trait-header projection requires direct exact or receiver-dispatched derived prerequisite proofs",
                                ));
                            }
                        }
                    }
                    (
                        telos_semantic::types::parameter::GenericConstraint::Equivalent { .. },
                        telos_semantic::types::parameter::GenericConstraint::Equivalent { .. },
                    )
                    | (
                        telos_semantic::types::parameter::GenericConstraint::Subtype { .. },
                        telos_semantic::types::parameter::GenericConstraint::Subtype { .. },
                    ) => {}
                    _ => {
                        return Err(ProjectionError::GenericEvidenceLayout(
                            "normalized exact trait-header obligations changed constraint kind".into(),
                        ));
                    }
                }
            }
            Ok(antecedent_slots.into_boxed_slice())
        })(),
        _ => Ok(Box::new([]) as Box<[_]>),
    };
    active.remove(&evidence_key);
    result
}

#[cfg(test)]
fn project_derived_antecedent_slots(
    constraints: &[telos_semantic::types::parameter::GenericConstraint],
    nested: &[telos_semantic::generic_evidence::NestedGenericEvidence],
    layout: &telos_semantic::generic_evidence::GenericEvidenceLayout,
) -> Result<Box<[ProjectedAntecedentSlot]>, ProjectionError> {
    let mut active = BTreeSet::new();
    project_derived_antecedent_slots_inner(constraints, nested, layout, None, &mut active, 0)
}

/// Builds the call-entry environment for an evidenced trait invocation whose
/// conditional-conformance antecedents include evidence assumed from the
/// caller's own generic bounds.
///
/// Concrete antecedents select their witness callable; assumed antecedents
/// forward the caller frame's runtime slot for the same conformance and
/// requirement. The recipe must cover every antecedent slot contiguously.
fn build_antecedent_slot_recipe(
    antecedent: &ProjectedAntecedentSlot,
    caller_evidence: &telos_semantic::generic_evidence::GenericEvidenceEnvironment,
    caller_callable: &CallableId,
    snapshot: &SemanticSnapshot,
) -> Result<(u16, crate::typing::RuntimeConformanceSlotRecipe), ProjectionError> {
    use crate::typing::RuntimeConformanceSlotRecipe;
    match antecedent {
        ProjectedAntecedentSlot::Selection {
            slot,
            selection,
            selector,
            nested,
        } => {
            let callable = telos_semantic::trait_dispatch::selected_callable(selection)
                .ok_or_else(|| ProjectionError::GenericEvidenceLayout(format!("antecedent slot {slot} selects a non-callable runtime requirement")))?;
            let nested_slots = nested
                .iter()
                .map(|child| build_antecedent_slot_recipe(child, caller_evidence, caller_callable, snapshot))
                .collect::<Result<Vec<_>, _>>()?
                .into_boxed_slice();
            Ok((
                *slot,
                RuntimeConformanceSlotRecipe::Selection {
                    callable,
                    selector: selector.clone(),
                    nested_slots,
                },
            ))
        }
        ProjectedAntecedentSlot::Assumed {
            slot,
            conformance,
            requirement,
            ..
        } => {
            let key = telos_semantic::generic_evidence::GenericEvidenceSlotKey::new(conformance.clone(), requirement.clone());
            let caller_slot = caller_evidence_slot_for(caller_evidence, caller_callable, &key, snapshot)
                .ok_or_else(|| ProjectionError::GenericEvidenceLayout(format!("assumed antecedent slot {slot} has no caller slot for {key:?}")))?;
            Ok((*slot, RuntimeConformanceSlotRecipe::Forwarded(caller_slot)))
        }
    }
}

fn forwarding_antecedent_recipe(
    selection: &telos_semantic::impls::RequirementSelectionTemplate,
    projected: &[ProjectedAntecedentSlot],
    caller_evidence: &telos_semantic::generic_evidence::GenericEvidenceEnvironment,
    caller_callable: &CallableId,
    snapshot: &SemanticSnapshot,
    projects: &telos_modules::ProjectUniverse,
) -> Result<Arc<RuntimeCallEnvironmentRecipe>, ProjectionError> {
    let callable = telos_semantic::trait_dispatch::selected_callable(selection).ok_or(ProjectionError::UnsupportedContextualRealizationEvidence(
        "forwarded antecedent evidence requires a selected callable",
    ))?;
    let len = projected
        .iter()
        .map(|slot| match slot {
            ProjectedAntecedentSlot::Selection { slot, .. } | ProjectedAntecedentSlot::Assumed { slot, .. } => *slot as usize + 1,
        })
        .max()
        .unwrap_or(0);
    let mut slots = vec![None; len];
    for antecedent in projected {
        let (slot, recipe) = build_antecedent_slot_recipe(antecedent, caller_evidence, caller_callable, snapshot)?;
        slots[slot as usize] = Some(recipe);
    }
    let conformance_slots = slots
        .into_iter()
        .enumerate()
        .map(|(slot, recipe)| recipe.ok_or_else(|| ProjectionError::GenericEvidenceLayout(format!("missing antecedent recipe for slot {slot}"))))
        .collect::<Result<Vec<_>, _>>()?
        .into_boxed_slice();
    Ok(Arc::new(RuntimeCallEnvironmentRecipe {
        callable: telos_semantic::metadata::stable_identity::to_stable_callable_with_context(
            &callable,
            &telos_semantic::metadata::stable_identity::StableIdentityContext::new(projects),
        ),
        bindings: Box::new([]),
        conformance_slots,
    }))
}

#[track_caller]
fn require_concrete_antecedent_slots(
    slots: Box<[ProjectedAntecedentSlot]>,
) -> Result<Box<[(u16, telos_semantic::impls::RequirementSelectionTemplate, telos_common::selector::Selector)]>, ProjectionError> {
    let mut concrete = Vec::with_capacity(slots.len());
    for slot in slots.into_vec() {
        match slot {
            ProjectedAntecedentSlot::Selection {
                slot,
                selection,
                selector,
                nested,
            } => {
                if !nested.is_empty() {
                    return Err(ProjectionError::UnsupportedContextualRealizationEvidence(
                        "recursive antecedent evidence requires a call-environment recipe",
                    ));
                }
                concrete.push((slot, selection, selector));
            }
            ProjectedAntecedentSlot::Assumed { .. } => {
                if std::env::var_os("TELOS_DEBUG_MATCH").is_some() {
                    eprintln!("DEBUGLOWER {:?} at {}", slot, std::panic::Location::caller());
                }
                return Err(ProjectionError::UnsupportedContextualRealizationEvidence(
                    "assumed antecedent evidence requires a caller generic context",
                ));
            }
        }
    }
    Ok(concrete.into_boxed_slice())
}

/// Default bodies and their callers may be compiled in different import
/// closures. Requirement slots must depend only on the owning trait surface,
/// never on unrelated traits present in the surrounding snapshot.
pub(crate) fn trait_default_requirement_slots(
    snapshot: &SemanticSnapshot,
) -> Result<BTreeMap<telos_semantic::traits::TraitRequirementId, u16>, ProjectionError> {
    let mut slots = BTreeMap::new();
    for (_, surface) in snapshot.trait_surfaces.iter() {
        for (slot, (requirement, _)) in surface.iter().enumerate() {
            slots.insert(requirement.clone(), u16::try_from(slot).map_err(|_| ProjectionError::SlotOverflow(slot))?);
        }
    }
    Ok(slots)
}

/// Returns the canonical evidence layout used while compiling a trait-default
/// callable body. Abstract requirement slots are offset by this complete
/// layout, including owner bounds, the implicit receiver conformance, and
/// callable-local bounds.
pub(crate) fn trait_default_body_evidence_layout(
    callable: &telos_semantic::identity::CallableId,
    snapshot: &SemanticSnapshot,
) -> Result<telos_semantic::generic_evidence::GenericEvidenceEnvironment, ProjectionError> {
    use telos_semantic::generic_evidence::GenericEvidenceEnvironment;
    use telos_semantic::identity::{CallableOwnerId, DispatchSide};

    let CallableOwnerId::Declaration(owner) = &callable.owner else {
        return Err(ProjectionError::GenericEvidenceLayout(format!(
            "trait-default callable {callable:?} has no declaration owner"
        )));
    };
    let owner_signature = snapshot
        .declarations
        .generic_signature(owner)
        .or_else(|| snapshot.trait_headers.get(owner).and_then(|header| header.generic_signature.as_ref()));
    let receiver = if callable.side == DispatchSide::Instance
        && let Some(surface) = snapshot.trait_surfaces.get(owner)
    {
        Some(
            GenericEvidenceEnvironment::try_for_trait_default(surface, snapshot.store.as_ref(), &snapshot.trait_surfaces)
                .map_err(|error| ProjectionError::GenericEvidenceLayout(format!("{error:?}")))?,
        )
    } else {
        None
    };
    let method = snapshot.callable_signatures.get(callable).and_then(|signature| signature.generics.as_ref());
    GenericEvidenceEnvironment::try_for_callable_parts(owner_signature, receiver, None, method, &snapshot.trait_surfaces)
        .map_err(|error| ProjectionError::GenericEvidenceLayout(format!("{error:?}")))
}

/// Total executable evidence prefix before a trait default body's own
/// requirement witness slots:
/// - `[0 .. direct_len]`: direct conformance evidence slots (`evidence.len()`)
/// - `[direct_len .. direct_len + header_suffix_len]`: header witness suffix
///   slots planned by `plan_header_witness_layout`
/// - `[prefix .. prefix + surface.members.len()]`: the trait default's own
///   requirement witness slots.
pub(crate) fn evidence_prefix_with_header_suffix(
    evidence: &telos_semantic::generic_evidence::GenericEvidenceEnvironment,
    snapshot: &SemanticSnapshot,
) -> Result<usize, ProjectionError> {
    let mut store = (*snapshot.store).clone();
    let mut budget = super::compile::package_semantic_query_budget();
    let header_layout = evidence
        .plan_header_witness_layout(
            &mut store,
            &snapshot.trait_surfaces,
            &mut budget,
            &telos_semantic::types::outcome::CancellationToken::new(),
        )
        .map_err(|error| ProjectionError::GenericEvidenceLayout(format!("header witness layout: {error:?}")))?;
    header_layout
        .direct_len()
        .checked_add(header_layout.slots().len())
        .ok_or(ProjectionError::SlotOverflow(usize::MAX))
}

/// Canonical selected trait call layout, also used to recertify portable
/// pattern acquisitions. An unspecialized acquisition has no method-local
/// call environment; forwarded owner antecedents do not change this layout.
pub(crate) fn project_trait_invocation_requirement_layout(
    selection: &telos_semantic::trait_dispatch::TraitDispatchSelection,
    requirement_slots: &BTreeMap<telos_semantic::traits::TraitRequirementId, u16>,
    call_environment_len: Option<usize>,
    snapshot: &SemanticSnapshot,
) -> Result<(u16, Box<[(telos_semantic::traits::TraitRequirementId, u16)]>), ProjectionError> {
    let default_surface = match &selection.selection {
        telos_semantic::impls::RequirementSelectionTemplate::TraitDefault { callable } => {
            callable.owner.try_declaration().and_then(|decl| snapshot.trait_surfaces.get(decl))
        }
        _ => None,
    }
    .or_else(|| snapshot.trait_surfaces.get(&selection.requirement.owner));
    let Some(raw_slot) = default_surface
        .and_then(|surface| surface.requirement_slot(&selection.requirement))
        .and_then(|slot| u16::try_from(slot).ok())
        .or_else(|| requirement_slots.get(&selection.requirement).copied())
    else {
        return Err(ProjectionError::MissingTraitRequirementSlot(selection.requirement.clone()));
    };
    let callee_generic_evidence_len = if let Some(len) = call_environment_len {
        u16::try_from(len).map_err(|_| ProjectionError::SlotOverflow(len))?
    } else if let telos_semantic::impls::RequirementSelectionTemplate::TraitDefault { callable } = &selection.selection {
        let layout = trait_default_body_evidence_layout(callable, snapshot)?;
        let prefix = evidence_prefix_with_header_suffix(&layout, snapshot)?;
        u16::try_from(prefix).map_err(|_| ProjectionError::SlotOverflow(prefix))?
    } else {
        snapshot
            .trait_headers
            .get(&selection.requirement.owner)
            .and_then(|h| h.generic_signature.as_ref())
            .and_then(|sig| {
                telos_semantic::generic_evidence::GenericEvidenceEnvironment::try_from_constraints(
                    &sig.constraints,
                    sig.owner.clone(),
                    &snapshot.trait_surfaces,
                )
                .ok()
            })
            .map_or(0, |env| env.len() as u16)
    };
    let offset_slot = |slot: u16| {
        callee_generic_evidence_len
            .checked_add(slot)
            .ok_or(ProjectionError::SlotOverflow(usize::from(callee_generic_evidence_len) + usize::from(slot)))
    };
    let requirement_slot = offset_slot(raw_slot)?;
    let req_slots = if let Some(surface) = default_surface {
        surface
            .iter()
            .enumerate()
            .map(|(slot, (requirement, _))| {
                let slot = u16::try_from(slot).map_err(|_| ProjectionError::SlotOverflow(slot))?;
                Ok((requirement.clone(), offset_slot(slot)?))
            })
            .collect::<Result<Vec<_>, ProjectionError>>()?
            .into_boxed_slice()
    } else {
        requirement_slots
            .iter()
            .filter(|(requirement, _)| requirement.owner == selection.requirement.owner)
            .map(|(requirement, slot)| Ok((requirement.clone(), offset_slot(*slot)?)))
            .collect::<Result<Vec<_>, ProjectionError>>()?
            .into_boxed_slice()
    };
    Ok((requirement_slot, req_slots))
}

/// Implementation premises and the trait default's declared header are
/// different layouts. For a conditional source the default's own concrete
/// Self proof is materialized by the checked method-entry planner.
fn selected_antecedents(
    selection: &telos_semantic::trait_dispatch::TraitDispatchSelection,
    snapshot: &SemanticSnapshot,
) -> Result<Box<[ProjectedAntecedentSlot]>, ProjectionError> {
    if matches!(selection.selection, telos_semantic::impls::RequirementSelectionTemplate::TraitDefault { .. })
        && matches!(selection.evidence, telos_semantic::generic_evidence::GenericConformanceEvidence::Derived(_))
    {
        return Ok(Box::new([]));
    }
    project_antecedent_slots(&selection.evidence, snapshot)
}

#[allow(clippy::too_many_arguments)]
fn project_evidenced_trait_invocation_spec(
    selection: &telos_semantic::trait_dispatch::TraitDispatchSelection,
    call_site: CallEnvironmentSite,
    requirement_slots: &BTreeMap<telos_semantic::traits::TraitRequirementId, u16>,
    runtime_call_environment_recipes: &BTreeMap<CallEnvironmentSite, Arc<RuntimeCallEnvironmentRecipe>>,
    generic_evidence: &telos_semantic::generic_evidence::GenericEvidenceEnvironment,
    callable_id: &telos_semantic::identity::CallableId,
    snapshot: &SemanticSnapshot,
    projects: &telos_modules::ProjectUniverse,
) -> Result<TraitInvocationSpec, ProjectionError> {
    let call_environment_recipe = runtime_call_environment_recipes.get(&call_site).cloned();
    let (requirement_slot, req_slots) = project_trait_invocation_requirement_layout(
        selection,
        requirement_slots,
        call_environment_recipe.as_ref().map(|recipe| recipe.conformance_slots.len()),
        snapshot,
    )?;
    // A checked call-entry recipe already supplies the complete selected
    // callable generic prefix (owner and method bounds). Project trait-header
    // antecedents only for unspecialized edges, so they cannot overwrite
    // method-local proof slots.
    let (antecedent_slots, call_environment_recipe) = if call_environment_recipe.is_some() {
        (Box::new([]) as Box<[_]>, call_environment_recipe)
    } else {
        let projected = selected_antecedents(selection, snapshot)?;
        if projected.iter().any(ProjectedAntecedentSlot::requires_call_environment_recipe) {
            // Antecedents proven by the caller's own generic bounds or carrying
            // nested recursive antecedent slots use the call-environment recipe.
            let recipe = forwarding_antecedent_recipe(&selection.selection, &projected, generic_evidence, callable_id, snapshot, projects)?;
            (Box::new([]) as Box<[_]>, Some(recipe))
        } else {
            (require_concrete_antecedent_slots(projected)?, None)
        }
    };
    Ok(TraitInvocationSpec {
        selection: selection.clone(),
        requirement_slot,
        requirement_slots: req_slots,
        antecedent_slots,
        type_bindings: Box::new([]),
        call_environment_recipe,
        call_selector: None,
    })
}

fn project_trait_invocation_spec(
    selection: &telos_semantic::trait_dispatch::TraitDispatchSelection,
    snapshot: &SemanticSnapshot,
) -> Result<TraitInvocationSpec, ProjectionError> {
    let default_requirement_slots = trait_default_requirement_slots(snapshot)?;
    let Some(&raw_slot) = default_requirement_slots.get(&selection.requirement) else {
        return Err(ProjectionError::MissingTraitRequirementSlot(selection.requirement.clone()));
    };
    let callee_generic_evidence_len = match &selection.selection {
        telos_semantic::impls::RequirementSelectionTemplate::TraitDefault { callable } => {
            let layout = trait_default_body_evidence_layout(callable, snapshot)?;
            let prefix = evidence_prefix_with_header_suffix(&layout, snapshot)?;
            u16::try_from(prefix).map_err(|_| ProjectionError::SlotOverflow(prefix))?
        }
        _ => 0,
    };
    let requirement_slot = callee_generic_evidence_len + raw_slot;
    let requirement_slots = default_requirement_slots
        .into_iter()
        .filter(|(req, _)| req.owner == selection.requirement.owner)
        .map(|(req, slot)| (req, callee_generic_evidence_len + slot))
        .collect();
    let antecedent_slots = require_concrete_antecedent_slots(selected_antecedents(selection, snapshot)?)?;
    Ok(TraitInvocationSpec {
        selection: selection.clone(),
        requirement_slot,
        requirement_slots,
        antecedent_slots,
        type_bindings: Box::new([]),
        call_environment_recipe: None,
        call_selector: None,
    })
}

fn project_contextual_realization(
    realization: &telos_semantic::checker::analysis::ContextualRealization,
    generic_evidence: &telos_semantic::generic_evidence::GenericEvidenceEnvironment,
    snapshot: &SemanticSnapshot,
    projects: &telos_modules::ProjectUniverse,
    runtime_data_type_roots: &BTreeMap<TypeId, RuntimeTypeRef>,
) -> Result<ContextualRealizationLoweringSpec, ProjectionError> {
    use telos_semantic::checker::analysis::{ContextualRealizationOperation, RealizationCapabilitySelection, RealizationCoefficientSource};

    fn project_capability(
        expression: ExpressionId,
        receiver_type: TypeId,
        selection: &RealizationCapabilitySelection,
        generic_evidence: &telos_semantic::generic_evidence::GenericEvidenceEnvironment,
        snapshot: &SemanticSnapshot,
        projects: &telos_modules::ProjectUniverse,
    ) -> Result<(ContextualClassReceiver, ForIterationRequirementSpec), ProjectionError> {
        match selection {
            RealizationCapabilitySelection::Evidenced(selection) => {
                let target_class = snapshot
                    .store
                    .nominal_origin_declaration(selection.exact_target)
                    .cloned()
                    .ok_or(ProjectionError::MissingContextualRealizationClass(expression))?;
                // Validate the evidence shape before ordinary invocation projection. That
                // projection still has a legacy partial antecedent path, which cannot
                // represent every nested generic proof environment.
                let call_environment_recipe = project_realization_prerequisite_recipe(selection, generic_evidence, snapshot, projects)?;
                let mut invocation = project_trait_invocation_spec(selection, snapshot)?;
                invocation.call_environment_recipe = call_environment_recipe;
                if invocation.call_environment_recipe.is_some() {
                    // The recipe supplies the selected impl's complete evidence
                    // layout, including forwarded assumptions. Do not overwrite
                    // those slots with the legacy concrete antecedent projection.
                    invocation.antecedent_slots = Box::new([]);
                }
                Ok((
                    ContextualClassReceiver::Declaration(target_class),
                    ForIterationRequirementSpec::Selected(invocation),
                ))
            }
            RealizationCapabilitySelection::Assumed(selection) => {
                let TypeData::Parameter(parameter) = snapshot.store.get(receiver_type) else {
                    return Err(ProjectionError::MissingContextualRealizationTypeParameter(expression));
                };
                let slot_key = telos_semantic::generic_evidence::GenericEvidenceSlotKey::new(selection.conformance.clone(), selection.requirement.clone());
                let requirement_slot = generic_evidence
                    .slot_for(&slot_key)
                    .ok_or_else(|| ProjectionError::MissingTraitRequirementSlot(selection.requirement.clone()))?;
                let stable_parameter =
                    telos_semantic::metadata::MetadataExporter::new(&snapshot.store, None, None, None, telos_type_meta::header::MetadataProfile::RuntimePublic)
                        .with_project_universe(projects)
                        .export_type_parameter(*parameter)
                        .map_err(|error| ProjectionError::DataTypeMetadata(error.to_string()))?;
                Ok((
                    ContextualClassReceiver::TypeParameter(stable_parameter),
                    ForIterationRequirementSpec::Requirement(TraitRequirementInvocationSpec {
                        requirement: selection.requirement.clone(),
                        requirement_slot,
                        call_environment_recipe: None,
                        call_selector: None,
                    }),
                ))
            }
        }
    }

    let (target_receiver, realization_invocation) = project_capability(
        realization.source_expression,
        realization.target_type,
        &realization.realization,
        generic_evidence,
        snapshot,
        projects,
    )?;
    let operation = match &realization.operation {
        ContextualRealizationOperation::Basis {
            basis_type,
            coefficient,
            evaluation,
            ..
        } => {
            let basis_class = snapshot
                .store
                .nominal_origin_declaration(*basis_type)
                .cloned()
                .ok_or(ProjectionError::MissingContextualRealizationClass(realization.source_expression))?;
            let basis_construction = build_data_construction_spec(
                snapshot,
                projects,
                &DataConstructorId::new(basis_class),
                *basis_type,
                0,
                Some(Box::new([])),
                runtime_data_type_roots.get(basis_type).copied(),
            )?;
            let (coefficient_receiver, coefficient_one) = match coefficient {
                RealizationCoefficientSource::One { scalar_type, one } => {
                    let (receiver, invocation) = project_capability(realization.source_expression, *scalar_type, one, generic_evidence, snapshot, projects)?;
                    (Some(receiver), Some(invocation))
                }
                RealizationCoefficientSource::IntegerLiteral { .. }
                | RealizationCoefficientSource::FloatLiteral { .. }
                | RealizationCoefficientSource::Expression { .. } => (None, None),
            };
            ContextualRealizationOperationLowering::Basis {
                basis_construction,
                coefficient: Box::new(coefficient.clone()),
                evaluation: evaluation.clone(),
                coefficient_receiver,
                coefficient_one: coefficient_one.map(Box::new),
            }
        }
        ContextualRealizationOperation::RealEmbedding { value, scalar_type } => ContextualRealizationOperationLowering::RealEmbedding {
            value: *value,
            scalar_type: *scalar_type,
        },
    };

    Ok(ContextualRealizationLoweringSpec {
        source_expression: realization.source_expression,
        source_range: realization.source_range,
        target_receiver,
        realization: realization_invocation,
        operation,
    })
}

fn classify_realization_prerequisite_projection(
    selection: &telos_semantic::impls::RequirementSelectionTemplate,
    evidence: &telos_semantic::generic_evidence::GenericConformanceEvidence,
    trait_header_has_conformance_constraints: bool,
) -> Result<bool, ProjectionError> {
    use telos_semantic::generic_evidence::{GenericConformanceEvidence, NestedGenericEvidence};
    use telos_semantic::impls::RequirementSelectionTemplate;

    if trait_header_has_conformance_constraints {
        let GenericConformanceEvidence::Exact(exact) = evidence else {
            return Err(ProjectionError::UnsupportedContextualRealizationEvidence(
                "trait-header conformance prerequisites require exact canonical proof slots",
            ));
        };
        let proofs = checked_exact_header_proofs(exact)?;
        if proofs.is_empty() {
            return Err(ProjectionError::UnsupportedContextualRealizationEvidence(
                "exact trait-header proof slots do not match the declared contract",
            ));
        }
        for proof in proofs.values() {
            let GenericConformanceEvidence::Exact(prerequisite) = proof else {
                return Err(ProjectionError::UnsupportedContextualRealizationEvidence(
                    "exact trait-header projection requires direct exact prerequisite proofs",
                ));
            };
            if !exact_prerequisite_has_flat_runtime_environment(prerequisite) {
                return Err(ProjectionError::UnsupportedContextualRealizationEvidence(
                    "recursive exact trait-header runtime environments are not supported",
                ));
            }
        }
    }

    match evidence {
        GenericConformanceEvidence::Exact(_) => Ok(false),
        GenericConformanceEvidence::Assumed(_) => Err(ProjectionError::UnsupportedContextualRealizationEvidence(
            "assumed evidence must use the canonical assumed-capability projection",
        )),
        GenericConformanceEvidence::CompilerDerived(_) => Err(ProjectionError::UnsupportedContextualRealizationEvidence(
            "compiler-derived structural evidence has no runtime witness table",
        )),
        GenericConformanceEvidence::Derived(derived) => {
            if !matches!(selection, RequirementSelectionTemplate::ConformanceCallable { .. }) {
                return Err(ProjectionError::UnsupportedContextualRealizationEvidence(
                    "derived evidence requires a selected conformance callable",
                ));
            }

            let mut has_assumed_prerequisite = false;
            for nested in derived.nested.iter() {
                match nested {
                    NestedGenericEvidence::Conformance(GenericConformanceEvidence::Assumed(_)) => {
                        has_assumed_prerequisite = true;
                    }
                    NestedGenericEvidence::Conformance(
                        GenericConformanceEvidence::Exact(_) | GenericConformanceEvidence::Derived(_) | GenericConformanceEvidence::CompilerDerived(_),
                    ) => {
                        return Err(ProjectionError::UnsupportedContextualRealizationEvidence(
                            "only caller-assumed prerequisites can be forwarded safely",
                        ));
                    }
                    NestedGenericEvidence::Equivalent | NestedGenericEvidence::Subtype => {}
                }
            }

            if !has_assumed_prerequisite {
                return Err(ProjectionError::UnsupportedContextualRealizationEvidence(
                    "derived evidence has no caller-assumed prerequisite to forward",
                ));
            }
            Ok(true)
        }
    }
}

fn project_realization_prerequisite_recipe(
    selection: &telos_semantic::trait_dispatch::TraitDispatchSelection,
    caller_evidence: &telos_semantic::generic_evidence::GenericEvidenceEnvironment,
    snapshot: &SemanticSnapshot,
    projects: &telos_modules::ProjectUniverse,
) -> Result<Option<Arc<RuntimeCallEnvironmentRecipe>>, ProjectionError> {
    use crate::typing::RuntimeConformanceSlotRecipe;
    use telos_semantic::generic_evidence::{
        DerivedConformanceOrigin, GenericConformanceEvidence, GenericConformanceKey, GenericEvidenceEnvironment, GenericEvidenceSlotKey, NestedGenericEvidence,
    };
    use telos_semantic::impls::RequirementSelectionTemplate;
    use telos_semantic::types::parameter::GenericConstraint;

    let trait_header_has_conformance_constraints = snapshot
        .trait_headers
        .get(&selection.exact_trait_ref.declaration)
        .and_then(|header| header.generic_signature.as_ref())
        .is_some_and(|signature| {
            signature
                .constraints
                .iter()
                .any(|constraint| matches!(constraint, GenericConstraint::Conforms { .. }))
        });
    let needs_recipe = classify_realization_prerequisite_projection(&selection.selection, &selection.evidence, trait_header_has_conformance_constraints)?;
    if !needs_recipe {
        return Ok(None);
    }
    let RequirementSelectionTemplate::ConformanceCallable { callable } = &selection.selection else {
        return Err(ProjectionError::UnsupportedContextualRealizationEvidence(
            "derived evidence requires a selected conformance callable",
        ));
    };
    let GenericConformanceEvidence::Derived(evidence) = &selection.evidence else {
        return Err(ProjectionError::UnsupportedContextualRealizationEvidence(
            "forwarded prerequisites require derived evidence",
        ));
    };
    let signature = match &evidence.origin {
        DerivedConformanceOrigin::ConditionalSource { exact_source } => snapshot
            .conformance_witness_plans
            .get(&exact_source.source_head)
            .and_then(|plan| plan.generic_signature.as_ref()),
        DerivedConformanceOrigin::GuardedRule { rule, .. } => Some(&rule.generic_signature),
    }
    .ok_or_else(|| ProjectionError::GenericEvidenceLayout("selected realization lacks its prerequisite signature".into()))?;
    if signature.constraints.len() != evidence.nested.len() {
        return Err(ProjectionError::GenericEvidenceLayout(
            "realization prerequisite proofs do not match source constraints".into(),
        ));
    }
    let layout = GenericEvidenceEnvironment::try_from_constraints(&signature.constraints, signature.owner.clone(), &snapshot.trait_surfaces)
        .map_err(|error| ProjectionError::GenericEvidenceLayout(format!("{error:?}")))?;
    let mut slots = vec![None; layout.len()];
    for (constraint, nested) in signature.constraints.iter().zip(evidence.nested.iter()) {
        match (constraint, nested) {
            (GenericConstraint::Conforms { subject, trait_ref }, NestedGenericEvidence::Conformance(proof)) => {
                let conformance = GenericConformanceKey::new(subject.clone(), trait_ref.clone());
                for (key, target_slot) in layout.layout().slots.iter().filter(|(key, _)| key.conformance == conformance) {
                    let recipe = match proof {
                        GenericConformanceEvidence::Assumed(assumed) => {
                            if !assumed.has_direct_runtime_authority() {
                                return Err(ProjectionError::UnsupportedContextualRealizationEvidence(
                                    "assumed prerequisite has no direct transport authority",
                                ));
                            }
                            let caller_key = GenericEvidenceSlotKey::new(assumed.key.clone(), key.requirement.clone());
                            let caller_slot = caller_evidence.slot_for(&caller_key).ok_or_else(|| {
                                ProjectionError::GenericEvidenceLayout(format!("realization prerequisite has no caller slot: {caller_key:?}"))
                            })?;
                            RuntimeConformanceSlotRecipe::Forwarded(caller_slot)
                        }
                        GenericConformanceEvidence::Exact(_) => {
                            return Err(ProjectionError::UnsupportedContextualRealizationEvidence(
                                "exact nested prerequisites require their complete canonical runtime environment",
                            ));
                        }
                        GenericConformanceEvidence::Derived(_) => {
                            return Err(ProjectionError::UnsupportedContextualRealizationEvidence(
                                "nested derived prerequisites require recursive runtime materialization",
                            ));
                        }
                        GenericConformanceEvidence::CompilerDerived(_) => {
                            return Err(ProjectionError::UnsupportedContextualRealizationEvidence(
                                "compiler-derived structural evidence has no runtime witness table",
                            ));
                        }
                    };
                    slots[*target_slot as usize] = Some(recipe);
                }
            }
            (GenericConstraint::Equivalent { .. }, NestedGenericEvidence::Equivalent) | (GenericConstraint::Subtype { .. }, NestedGenericEvidence::Subtype) => {
            }
            _ => {
                return Err(ProjectionError::GenericEvidenceLayout(
                    "realization prerequisite proof does not align with its source constraint".into(),
                ));
            }
        }
    }
    let conformance_slots = slots
        .into_iter()
        .enumerate()
        .map(|(slot, recipe)| recipe.ok_or_else(|| ProjectionError::GenericEvidenceLayout(format!("missing realization prerequisite recipe for slot {slot}"))))
        .collect::<Result<Vec<_>, _>>()?
        .into_boxed_slice();
    Ok(Some(Arc::new(RuntimeCallEnvironmentRecipe {
        callable: telos_semantic::metadata::stable_identity::to_stable_callable_with_context(
            callable,
            &telos_semantic::metadata::stable_identity::StableIdentityContext::new(projects),
        ),
        bindings: Box::new([]),
        conformance_slots,
    })))
}

pub(crate) fn behavioral_operation(callable: &CallableId) -> FamilyOperationShape {
    FamilyOperationShape::new(callable.selector.kind, callable.selector.slots.clone())
}

fn variant_constructor_operation(snapshot: &SemanticSnapshot, variant: &VariantId) -> Result<FamilyOperationShape, ProjectionError> {
    let info = snapshot
        .enum_semantics
        .variant_info(variant)
        .ok_or_else(|| ProjectionError::MissingVariantMetadata(variant.clone()))?;
    let constructor = info
        .constructor
        .as_ref()
        .ok_or_else(|| ProjectionError::MissingConstructorMetadata(variant.clone()))?;
    let slots = constructor
        .parameters
        .iter()
        .map(|parameter| match &parameter.external_label {
            Some(label) => telos_common::selector::SelectorSlot::Label(label.to_string()),
            None => telos_common::selector::SelectorSlot::Positional,
        })
        .collect::<Vec<_>>();
    Ok(FamilyOperationShape::method(slots.into_boxed_slice()))
}

fn executable_rest_mode(snapshot: &SemanticSnapshot, callable: &CallableId) -> ExecutableRestMode {
    snapshot
        .callable_signatures
        .get(callable)
        .and_then(|signature| signature.parameters.iter().find(|parameter| parameter.rest != telos_ast::ast::RestMode::None))
        .map(|parameter| match parameter.rest {
            telos_ast::ast::RestMode::None => ExecutableRestMode::None,
            telos_ast::ast::RestMode::Positional => ExecutableRestMode::Positional,
            telos_ast::ast::RestMode::Labeled => ExecutableRestMode::Labeled,
            telos_ast::ast::RestMode::Complete => ExecutableRestMode::Complete,
        })
        .unwrap_or(ExecutableRestMode::None)
}

fn project_family_application(
    snapshot: &SemanticSnapshot,
    projects: &telos_modules::ProjectUniverse,
    fam_app: &FamilyApplicationResolution,
    runtime_data_type_roots: &BTreeMap<TypeId, RuntimeTypeRef>,
) -> Result<FamilyApplicationLoweringSpec, ProjectionError> {
    match &fam_app.selection {
        FamilyApplicationSelection::Static {
            operation,
            target,
            callable_type,
            ..
        } => {
            let exec_target = match target {
                Some(target) => Some(executable_invocation_target(
                    snapshot,
                    projects,
                    target,
                    operation,
                    *callable_type,
                    runtime_data_type_roots,
                )?),
                None => None,
            };
            let arity = u8::try_from(operation.slots.len()).map_err(|_| ProjectionError::ArityOverflow(operation.slots.len()))?;
            Ok(FamilyApplicationLoweringSpec::Static {
                kind: fam_app.kind,
                selector: fam_app.selector.clone(),
                operation: operation.clone(),
                target: exec_target,
                arity,
            })
        }
        FamilyApplicationSelection::Dynamic { candidates, .. } => {
            let exec_candidates = candidates
                .iter()
                .map(|candidate| {
                    let target = match &candidate.target {
                        Some(target) => Some(executable_invocation_target(
                            snapshot,
                            projects,
                            target,
                            &candidate.operation,
                            candidate.callable_type,
                            runtime_data_type_roots,
                        )?),
                        None => None,
                    };
                    Ok(ExecutableFamilyCandidate {
                        operation: candidate.operation.clone(),
                        target,
                    })
                })
                .collect::<Result<Vec<_>, ProjectionError>>()?
                .into_boxed_slice();
            Ok(FamilyApplicationLoweringSpec::DynamicPack {
                kind: fam_app.kind,
                selector: fam_app.selector.clone(),
                candidates: exec_candidates,
            })
        }
    }
}

fn executable_invocation_target(
    snapshot: &SemanticSnapshot,
    projects: &telos_modules::ProjectUniverse,
    target: &InvocationTargetId,
    operation: &FamilyOperationShape,
    callable_type: TypeId,
    runtime_data_type_roots: &BTreeMap<TypeId, RuntimeTypeRef>,
) -> Result<ExecutableInvocationTarget, ProjectionError> {
    match target {
        InvocationTargetId::Behavioral(c) => {
            let lookup_owner = c
                .try_declaration_owner()
                .cloned()
                .or_else(|| {
                    c.conformance_owner()
                        .and_then(|impl_id| {
                            snapshot
                                .conformance_index
                                .iter()
                                .find_map(|(_, contribution)| (&contribution.impl_id == impl_id).then_some(contribution))
                        })
                        .map(|contribution| contribution.target.declaration().clone())
                })
                .ok_or_else(|| {
                    c.conformance_owner()
                        .cloned()
                        .map_or_else(|| ProjectionError::InvalidCallableReferenceSpec, ProjectionError::MissingConformanceMetadata)
                })?;
            Ok(ExecutableInvocationTarget::Behavioral {
                lookup_owner,
                callable: c.clone(),
                operation: operation.clone(),
                rest_mode: executable_rest_mode(snapshot, c),
            })
        }
        InvocationTargetId::VariantConstructor(vc) => Ok(ExecutableInvocationTarget::VariantConstructor { variant: vc.variant.clone() }),
        InvocationTargetId::DataConstructor(dc) => project_data_constructor_target(snapshot, projects, dc, callable_type, None, runtime_data_type_roots),
        InvocationTargetId::DataComponent(dc) => Ok(ExecutableInvocationTarget::DataComponent {
            component: dc.clone(),
            logical_index: dc.index,
        }),
    }
}

fn data_constructor_operation(snapshot: &SemanticSnapshot, constructor: &DataConstructorId) -> Result<FamilyOperationShape, ProjectionError> {
    let dinfo = snapshot
        .data_semantics
        .data_info(&constructor.owner)
        .ok_or_else(|| ProjectionError::MissingDataMetadata(constructor.owner.clone()))?;
    let slots = dinfo
        .constructor
        .parameters
        .iter()
        .map(|parameter| match &parameter.external_label {
            Some(label) => telos_common::selector::SelectorSlot::Label(label.to_string()),
            None => telos_common::selector::SelectorSlot::Positional,
        })
        .collect::<Vec<_>>();
    Ok(FamilyOperationShape::method(slots.into_boxed_slice()))
}

/// Re-keys an assumed conformance whose subject is an inherent-impl parameter
/// or projection over an inherent-impl parameter onto the owner declaration parameter
/// at the same position and name, or via covering substitution when present.
///
/// Bodies inside `impl<N> Owner<N>` are checked against impl-owned binders,
/// while the published callable signature states its `where` clauses over the
/// declaration's binders; both name the same receiver argument.
pub(crate) fn impl_subject_as_declaration_parameter(
    conformance: &telos_semantic::generic_evidence::GenericConformanceKey,
    callable_id: &CallableId,
    snapshot: &SemanticSnapshot,
) -> Option<telos_semantic::generic_evidence::GenericConformanceKey> {
    use telos_semantic::types::parameter::{TypeParameterOwner, TypeTerm};
    let inherent_context = snapshot
        .callable_definitions
        .get(callable_id)
        .and_then(|def| def.inherent_body_context.as_ref());
    let covering = inherent_context.and_then(|ctx| ctx.covering.as_ref());

    let mut subst = telos_semantic::types::substitution::TypeSubstitution::new();
    if let Some(covering) = covering {
        for (&impl_param, &decl_param) in &covering.impl_to_decl {
            if let Some(decl_form) = snapshot.store.find_parameter_form(decl_param) {
                subst.bind(impl_param, decl_form);
            }
        }
    }
    if let Some(owner) = callable_id.try_declaration_owner() {
        if let Some(owner_sig) = snapshot.declarations.generic_signature(owner) {
            if let Some(impl_sig) = inherent_context.and_then(|ctx| ctx.generic_signature.as_ref()) {
                for &impl_param in impl_sig.parameters.iter() {
                    let data = snapshot.store.type_parameter(impl_param);
                    if matches!(data.owner, TypeParameterOwner::Impl(_)) {
                        if let Some(&decl_param) = owner_sig.parameters.get(data.index as usize) {
                            if snapshot.store.type_parameter(decl_param).name == data.name {
                                if let Some(decl_form) = snapshot.store.find_parameter_form(decl_param) {
                                    subst.bind(impl_param, decl_form);
                                }
                            }
                        }
                    }
                }
            }
        }
    }

    if subst.is_empty() {
        return None;
    }

    let mut store = (*snapshot.store).clone();
    let mut subject_changed = false;
    let subject = match &conformance.subject {
        TypeTerm::Canonical(subject_id) => {
            let subst_subject = subst.apply(&mut store, *subject_id);
            if subst_subject != *subject_id {
                subject_changed = true;
                TypeTerm::Canonical(subst_subject)
            } else {
                conformance.subject.clone()
            }
        }
        _ => conformance.subject.clone(),
    };

    let mut mapped_arguments = Vec::with_capacity(conformance.trait_ref.arguments.len());
    let mut arguments_changed = false;
    for &arg in conformance.trait_ref.arguments.iter() {
        let subst_arg = subst.apply(&mut store, arg);
        if subst_arg != arg {
            arguments_changed = true;
            mapped_arguments.push(subst_arg);
        } else {
            mapped_arguments.push(arg);
        }
    }

    if !subject_changed && !arguments_changed {
        return None;
    }

    let trait_ref = if arguments_changed {
        telos_semantic::traits::TraitRef::new(conformance.trait_ref.declaration.clone(), mapped_arguments.into_boxed_slice())
    } else {
        conformance.trait_ref.clone()
    };

    Some(telos_semantic::generic_evidence::GenericConformanceKey::new(subject, trait_ref))
}

pub(crate) fn caller_evidence_slot_for(
    caller_evidence: &telos_semantic::generic_evidence::GenericEvidenceEnvironment,
    callable_id: &CallableId,
    slot_key: &telos_semantic::generic_evidence::GenericEvidenceSlotKey,
    snapshot: &SemanticSnapshot,
) -> Option<u16> {
    if let Some(slot) = caller_evidence.slot_for(slot_key) {
        return Some(slot);
    }
    let rekeyed_conformance = impl_subject_as_declaration_parameter(&slot_key.conformance, callable_id, snapshot)?;
    let rekeyed_slot_key = telos_semantic::generic_evidence::GenericEvidenceSlotKey::new(rekeyed_conformance, slot_key.requirement.clone());
    caller_evidence.slot_for(&rekeyed_slot_key)
}

#[cfg(test)]
mod tests {
    use super::{
        ProjectedAntecedentSlot, ProjectionError, attribute_protocol_conformance, checked_attribute_physical_type,
        classify_realization_prerequisite_projection, contains_exact_case, instantiate_guarded_attribute_physical_types, project_derived_antecedent_slots,
        runtime_type_recipe_for, static_data_argument_mapping, static_value_children,
    };
    use crate::typing::RuntimeTypeRef;
    use std::collections::BTreeMap;
    use std::collections::BTreeSet;
    use std::sync::Arc;
    use telos_common::selector::{Selector, SelectorSlot};
    use telos_modules::identity::ModuleId;
    use telos_semantic::generic_evidence::{
        AssumedConformanceEvidence, AssumedConformanceOrigin, DerivedConformanceEvidence, DerivedConformanceOrigin, GenericConformanceEvidence,
        GenericConformanceKey, GenericEvidenceLayout, GenericEvidenceSlotKey, NestedGenericEvidence,
    };
    use telos_semantic::identity::{
        CallableId, DataComponentId, DataConstructorId, DeclarationId, DispatchSide, ImplId, ImplLocalId, VariantFieldId, VariantId,
    };
    use telos_semantic::impls::{ConformanceEvidence, RequirementSelectionTemplate};
    use telos_semantic::static_value::StaticValueStore;
    use telos_semantic::traits::{TraitRef, TraitRequirementId};
    use telos_semantic::types::environment::TypeEnvironment;
    use telos_semantic::types::id::TypeId;
    use telos_semantic::types::parameter::{GenericConstraint, TypeParameterOwner, TypeTerm};
    use telos_semantic::types::row::{RecordRowField, RecordRowTail, StructuralMemberPresence};
    use telos_semantic::types::store::StaticArgument;
    use telos_semantic::types::type_member::{ProjectionSubject, TypeLevelProjection, TypeMemberSelector};
    use telos_semantic::types::{KindId, ScopedTypeData, TypeStore};

    #[test]
    fn optimization_binding_join_preserves_order_and_empty_inputs() {
        use super::{index_binding_occurrences, ordered_binding_occurrences};
        use telos_semantic::identity::{BindingId, SemanticTargetId, SourceOwner, SourceSiteId, SourceSiteLocalId};
        use telos_semantic::source_index::{OccurrenceIndex, OccurrenceKind, OccurrenceRole, SemanticOccurrence};
        let owner = SourceOwner::Module(ModuleId::universe_root());
        let site = |n| SourceSiteId {
            owner: owner.clone(),
            local: SourceSiteLocalId(n),
        };
        let first = site(90);
        let second = site(91);
        let missing = site(92);
        let rows = (0..4096)
            .map(|n| SemanticOccurrence {
                site: site(n),
                range: ((n as usize % 32)..(n as usize % 32 + 1)).into(),
                kind: OccurrenceKind::Binding,
                role: OccurrenceRole::Read,
                owner: owner.clone(),
                hint: None,
            })
            .collect();
        let targets = (0..4096)
            .filter(|n| n % 7 != 0)
            .map(|n| (site(n), SemanticTargetId::Binding(if n % 2 == 0 { first.clone() } else { second.clone() })))
            .collect();
        let occurrences = OccurrenceIndex::new(rows, targets);
        let mut scan_ns = 0;
        let mut empty_scan_ns = 0;
        let mut indexed_ns = 0;
        let started = std::time::Instant::now();
        let index = index_binding_occurrences(&occurrences);
        indexed_ns += started.elapsed().as_nanos();
        for n in 0..64 {
            let bindings = match n % 4 {
                0 => BTreeMap::new(),
                1 => BTreeMap::from([(&first, BindingId(n)), (&missing, BindingId(100))]),
                2 => BTreeMap::from([(&second, BindingId(n))]),
                _ => BTreeMap::from([(&first, BindingId(n)), (&second, BindingId(n + 1))]),
            };
            let start = std::time::Instant::now();
            let expected = occurrences
                .all()
                .iter()
                .enumerate()
                .filter_map(|(ordinal, occurrence)| {
                    let SemanticTargetId::Binding(target) = occurrences.target_for(&occurrence.site)? else {
                        return None;
                    };
                    Some((ordinal, occurrence.range, *bindings.get(target)?))
                })
                .collect::<Vec<_>>();
            let elapsed = start.elapsed().as_nanos();
            scan_ns += elapsed;
            if bindings.is_empty() {
                empty_scan_ns += elapsed;
            }
            let start = std::time::Instant::now();
            let actual = if bindings.is_empty() {
                Vec::new()
            } else {
                ordered_binding_occurrences(&index, &bindings)
            };
            indexed_ns += start.elapsed().as_nanos();
            assert_eq!(actual, expected);
        }
        println!(
            "binding join scan_ms={:.3} empty_scan_ms={:.3} nonempty_scan_ms={:.3} indexed_ms={:.3} (including construction)",
            scan_ns as f64 / 1e6,
            empty_scan_ns as f64 / 1e6,
            (scan_ns - empty_scan_ns) as f64 / 1e6,
            indexed_ns as f64 / 1e6
        );
    }

    #[test]
    fn checked_attribute_physical_type_matches_initialize_and_rejects_dynamic() {
        let store = TypeStore::new();
        let physical = store.never();
        assert_eq!(
            checked_attribute_physical_type(&telos_semantic::impls::AssociatedTypeBindingValue::Type(physical), Some(physical), &store,)
                .expect("exact reifiable Physical type"),
            physical,
        );
        assert!(checked_attribute_physical_type(&telos_semantic::impls::AssociatedTypeBindingValue::Dynamic, Some(physical), &store,).is_err());
        assert!(checked_attribute_physical_type(&telos_semantic::impls::AssociatedTypeBindingValue::Type(physical), Some(store.unit()), &store,).is_err());
    }

    #[test]
    fn guarded_attribute_physical_type_substitutes_to_a_runtime_template() {
        use crate::typing::{MetadataPoolId, RuntimeTypeRecipe, RuntimeTypeRef};
        use telos_semantic::impls::AssociatedTypeBindingValue;
        use telos_semantic::types::parameter::TypeParameterData;
        use telos_semantic::types::substitution::TypeSubstitution;
        use telos_type_meta::type_node::TypeNodeId;

        let module = ModuleId::universe_root();
        let mut store = TypeStore::new();
        let rule_owner = TypeParameterOwner::Declaration(DeclarationId::new(module.clone(), "StorageRule".into()));
        let host_owner = TypeParameterOwner::Declaration(DeclarationId::new(module, "GenericHost".into()));
        let rule_parameter = store.intern_type_parameter(TypeParameterData::new(rule_owner, 0, "R", KindId::TYPE));
        let host_parameter = store.intern_type_parameter(TypeParameterData::new(host_owner, 0, "T", KindId::TYPE));
        let rule_type = store.parameter_form(rule_parameter);
        let host_type = store.parameter_form(host_parameter);
        let bindings = TypeSubstitution::from_bindings(std::collections::HashMap::from([(rule_parameter, host_type)]));

        let (physical_type, initialize_result) =
            instantiate_guarded_attribute_physical_types(&AssociatedTypeBindingValue::Type(rule_type), Some(rule_type), &bindings, &store)
                .expect("checked guarded substitution preserves the generic physical parameter");
        assert_eq!(physical_type, host_type);
        assert_eq!(initialize_result, host_type);
        assert_eq!(
            runtime_type_recipe_for(
                &store,
                physical_type,
                RuntimeTypeRef::Base {
                    pool: MetadataPoolId(0),
                    node: TypeNodeId(7),
                },
            ),
            RuntimeTypeRecipe::Template(RuntimeTypeRef::Base {
                pool: MetadataPoolId(0),
                node: TypeNodeId(7),
            }),
        );
        assert!(instantiate_guarded_attribute_physical_types(&AssociatedTypeBindingValue::Dynamic, Some(rule_type), &bindings, &store,).is_err());
    }

    #[test]
    fn attribute_protocol_conformance_rejects_ambiguous_staged_evidence() {
        use telos_semantic::attribute_context::StagedCallEvidence;
        use telos_semantic::generic_evidence::{AssumedConformanceEvidence, AssumedConformanceOrigin, GenericConformanceEvidence, GenericConformanceKey};
        use telos_semantic::identity::DispatchSide;
        use telos_semantic::traits::{TraitRef, TraitRequirementId};

        let module = ModuleId::universe_root();
        let trait_owner = DeclarationId::new(module.clone(), "StorageRepresentation".into());
        let caller_owner = TypeParameterOwner::Declaration(DeclarationId::new(module, "Caller".into()));
        let trait_ref = TraitRef::new(trait_owner.clone(), Box::<[TypeId]>::default());
        let first_key = GenericConformanceKey::new(TypeTerm::Canonical(TypeId(1)), trait_ref.clone());
        let second_key = GenericConformanceKey::new(TypeTerm::Canonical(TypeId(2)), trait_ref);
        let assumed = |key: GenericConformanceKey| {
            GenericConformanceEvidence::Assumed(AssumedConformanceEvidence {
                key,
                origin: AssumedConformanceOrigin::GenericParameter { owner: caller_owner.clone() },
            })
        };
        let evidence = StagedCallEvidence {
            conformances: vec![(first_key.clone(), assumed(first_key)), (second_key.clone(), assumed(second_key))].into_boxed_slice(),
            ..StagedCallEvidence::default()
        };
        let requirement = TraitRequirementId {
            owner: trait_owner,
            selector: Selector::try_decode_exact("initialize(_)").expect("canonical selector"),
            side: DispatchSide::Instance,
        };

        assert!(attribute_protocol_conformance(&evidence, &requirement).is_err());
    }

    fn exact_conformance_evidence_with_requirements(
        trait_declaration: DeclarationId,
        requirements: BTreeMap<TraitRequirementId, RequirementSelectionTemplate>,
    ) -> Arc<ConformanceEvidence> {
        let module = ModuleId::universe_root();
        let source_impl = ImplId::new(module, ImplLocalId(0));
        let source_head = telos_semantic::identity::ConformanceHeadId::new(source_impl.clone(), 0);
        Arc::new(ConformanceEvidence {
            source_head,
            source_impl,
            exact_target: TypeId::DUMMY,
            exact_trait_ref: TraitRef::new(trait_declaration, Box::<[TypeId]>::default()),
            impl_environment: TypeEnvironment::default(),
            requirement_views: BTreeMap::new().into(),
            requirements: requirements.into(),
            associated_types: BTreeMap::new().into(),
            trait_header_contract: Box::default(),
            trait_header_conformance_proofs: Some(BTreeMap::new().into()),
            fingerprint: Default::default(),
        })
    }

    fn exact_conformance_evidence() -> Arc<ConformanceEvidence> {
        exact_conformance_evidence_with_requirements(DeclarationId::new(ModuleId::universe_root(), "Prerequisite".into()), BTreeMap::new())
    }

    fn assumed_prerequisite() -> NestedGenericEvidence {
        let module = ModuleId::universe_root();
        let owner = DeclarationId::new(module.clone(), "Caller".into());
        let trait_declaration = DeclarationId::new(module, "Prerequisite".into());
        let key = GenericConformanceKey::new(TypeTerm::Canonical(TypeId::DUMMY), TraitRef::new(trait_declaration, Box::<[TypeId]>::default()));
        NestedGenericEvidence::Conformance(GenericConformanceEvidence::Assumed(AssumedConformanceEvidence {
            key,
            origin: AssumedConformanceOrigin::GenericParameter {
                owner: TypeParameterOwner::Declaration(owner),
            },
        }))
    }

    fn derived_evidence(nested: Vec<NestedGenericEvidence>) -> GenericConformanceEvidence {
        GenericConformanceEvidence::Derived(Arc::new(DerivedConformanceEvidence {
            origin: DerivedConformanceOrigin::ConditionalSource {
                exact_source: exact_conformance_evidence(),
            },
            impl_bindings: Default::default(),
            nested: nested.into_boxed_slice(),
        }))
    }

    fn conformance_callable() -> RequirementSelectionTemplate {
        let owner = DeclarationId::new(ModuleId::universe_root(), "Realizable".into());
        let callable = CallableId::method(owner, Selector::getter("basis").expect("selector"), DispatchSide::Class);
        RequirementSelectionTemplate::ConformanceCallable { callable }
    }

    fn evidence_layout_for(requirement: TraitRequirementId, trait_ref: TraitRef) -> GenericEvidenceLayout {
        let conformance = GenericConformanceKey::new(TypeTerm::Canonical(TypeId::DUMMY), trait_ref);
        GenericEvidenceLayout::new(vec![(GenericEvidenceSlotKey::new(conformance, requirement), 4)].into_boxed_slice())
    }

    #[test]
    fn derived_antecedent_projection_validates_order_and_runtime_selections() {
        let module = ModuleId::universe_root();
        let trait_declaration = DeclarationId::new(module.clone(), "Prerequisite".into());
        let requirement = TraitRequirementId {
            owner: trait_declaration.clone(),
            selector: Selector::getter("basis").expect("selector"),
            side: DispatchSide::Class,
        };
        let trait_ref = TraitRef::new(trait_declaration.clone(), Box::<[TypeId]>::default());
        let constraints = [
            GenericConstraint::Conforms {
                subject: TypeTerm::Canonical(TypeId::DUMMY),
                trait_ref: trait_ref.clone(),
            },
            GenericConstraint::Equivalent {
                left: TypeTerm::Canonical(TypeId::DUMMY),
                right: TypeTerm::Canonical(TypeId::DUMMY),
            },
            GenericConstraint::Subtype {
                lower: TypeTerm::Canonical(TypeId::DUMMY),
                upper: TypeTerm::Canonical(TypeId::DUMMY),
            },
        ];
        let selection = conformance_callable();
        let exact = exact_conformance_evidence_with_requirements(trait_declaration, BTreeMap::from([(requirement.clone(), selection.clone())]));
        let nested = [
            NestedGenericEvidence::Conformance(GenericConformanceEvidence::Exact(exact)),
            NestedGenericEvidence::Equivalent,
            NestedGenericEvidence::Subtype,
        ];

        let projected = project_derived_antecedent_slots(&constraints, &nested, &evidence_layout_for(requirement.clone(), trait_ref.clone()))
            .expect("well-aligned conformance/equivalence/subtype proofs project completely");
        assert_eq!(projected.len(), 1, "static proof placeholders do not create runtime slots");
        assert_eq!(
            projected[0],
            ProjectedAntecedentSlot::Selection {
                slot: 4,
                selection: selection.clone(),
                selector: requirement.selector.clone(),
                nested: Box::new([]),
            },
            "the original layout slot and selected callable are preserved"
        );

        let owner = DeclarationId::new(module.clone(), "Caller".into());
        let assumed_conformance_key = GenericConformanceKey::new(TypeTerm::Canonical(TypeId::DUMMY), trait_ref.clone());
        let assumed_nested = [
            NestedGenericEvidence::Conformance(GenericConformanceEvidence::Assumed(AssumedConformanceEvidence {
                key: assumed_conformance_key.clone(),
                origin: AssumedConformanceOrigin::GenericParameter {
                    owner: TypeParameterOwner::Declaration(owner.clone()),
                },
            })),
            NestedGenericEvidence::Equivalent,
            NestedGenericEvidence::Subtype,
        ];
        let assumed_projected = project_derived_antecedent_slots(&constraints, &assumed_nested, &evidence_layout_for(requirement.clone(), trait_ref.clone()))
            .expect("assumed antecedent evidence projects with forwarded provenance");
        assert_eq!(
            assumed_projected[0],
            ProjectedAntecedentSlot::Assumed {
                slot: 4,
                conformance: assumed_conformance_key,
                requirement: requirement.clone(),
                selector: requirement.selector.clone(),
            }
        );

        // Even a matching implied proposition/requirement must not be
        // lowered through the legacy direct-slot forwarding route.
        use telos_semantic::generic_evidence::{HeaderAssumptionSource, HeaderConformanceCoordinate};
        let implied = GenericConformanceKey::new(TypeTerm::Canonical(TypeId::DUMMY), trait_ref.clone());
        let header_source = GenericConformanceKey::new(
            TypeTerm::Canonical(TypeId::DUMMY),
            TraitRef::new(DeclarationId::new(module.clone(), "HeaderSource".into()), Box::<[TypeId]>::default()),
        );
        let header_nested = [
            NestedGenericEvidence::Conformance(GenericConformanceEvidence::Assumed(AssumedConformanceEvidence {
                key: implied.clone(),
                origin: AssumedConformanceOrigin::Header {
                    coordinate: Arc::new(HeaderConformanceCoordinate {
                        source: header_source,
                        constraint_index: 1,
                        instantiated: implied,
                    }),
                    source: HeaderAssumptionSource::GenericParameter {
                        owner: TypeParameterOwner::Declaration(owner.clone()),
                    },
                },
            })),
            NestedGenericEvidence::Equivalent,
            NestedGenericEvidence::Subtype,
        ];
        assert_eq!(
            project_derived_antecedent_slots(&constraints, &header_nested, &evidence_layout_for(requirement.clone(), trait_ref.clone())),
            Err(ProjectionError::UnsupportedContextualRealizationEvidence(
                "assumed prerequisite has no direct transport authority"
            )),
        );

        let wrong_trait_ref = TraitRef::new(DeclarationId::new(module, "OtherTrait".into()), Box::<[TypeId]>::default());
        let wrong_exact = exact_conformance_evidence_with_requirements(requirement.owner.clone(), BTreeMap::from([(requirement.clone(), selection)]));
        let wrong_nested = [
            NestedGenericEvidence::Conformance(GenericConformanceEvidence::Exact(wrong_exact)),
            NestedGenericEvidence::Equivalent,
            NestedGenericEvidence::Subtype,
        ];
        let wrong_constraints = [
            GenericConstraint::Conforms {
                subject: TypeTerm::Canonical(TypeId::DUMMY),
                trait_ref: wrong_trait_ref,
            },
            GenericConstraint::Equivalent {
                left: TypeTerm::Canonical(TypeId::DUMMY),
                right: TypeTerm::Canonical(TypeId::DUMMY),
            },
            GenericConstraint::Subtype {
                lower: TypeTerm::Canonical(TypeId::DUMMY),
                upper: TypeTerm::Canonical(TypeId::DUMMY),
            },
        ];
        assert!(
            project_derived_antecedent_slots(&wrong_constraints, &wrong_nested, &GenericEvidenceLayout::empty()).is_err(),
            "mismatched nested evidence conformance key must be rejected"
        );

        assert!(
            project_derived_antecedent_slots(&constraints[..1], &nested, &GenericEvidenceLayout::empty()).is_err(),
            "nested evidence count must match the source constraint count"
        );

        let mismatched = [NestedGenericEvidence::Subtype];
        assert!(
            project_derived_antecedent_slots(&constraints[1..2], &mismatched, &GenericEvidenceLayout::empty()).is_err(),
            "a subtype proof cannot stand in for an equivalence constraint"
        );

        let missing_selection = exact_conformance_evidence_with_requirements(requirement.owner.clone(), BTreeMap::new());
        let missing = [NestedGenericEvidence::Conformance(GenericConformanceEvidence::Exact(missing_selection))];
        assert!(
            project_derived_antecedent_slots(&constraints[..1], &missing, &evidence_layout_for(requirement.clone(), trait_ref.clone())).is_err(),
            "every required conformance slot must have a selected requirement"
        );

        let component = DataComponentId::new(requirement.owner.clone(), 0);
        let data_selection = RequirementSelectionTemplate::DataComponent {
            component,
            specialized_type: TypeId::DUMMY,
        };
        let data_evidence = exact_conformance_evidence_with_requirements(requirement.owner.clone(), BTreeMap::from([(requirement.clone(), data_selection)]));
        let data_nested = [NestedGenericEvidence::Conformance(GenericConformanceEvidence::Exact(data_evidence))];
        assert!(
            project_derived_antecedent_slots(&constraints[..1], &data_nested, &evidence_layout_for(requirement, trait_ref)).is_err(),
            "a data-component selection cannot leave a runtime conformance slot empty"
        );
    }

    #[test]
    fn static_data_component_mapping_tracks_ids_and_rejects_unrepresented_expansions() {
        let owner = DeclarationId::new(ModuleId::universe_root(), "Point".into());
        let constructor = DataConstructorId::new(owner.clone());
        let first = DataComponentId::new(owner.clone(), 0);
        let second = DataComponentId::new(owner.clone(), 1);
        let canonical = [first.clone(), second.clone()];

        let reordered = static_data_argument_mapping(&owner, &constructor, &[second.clone(), first.clone()], &canonical, &canonical, &[0, 1], 2)
            .expect("out-of-order reconstructed components map by canonical ID");
        assert_eq!(&*reordered, &[1, 0]);

        assert!(
            static_data_argument_mapping(&owner, &constructor, &[first.clone(), first.clone()], &canonical, &canonical, &[0, 1], 2).is_err(),
            "duplicate component IDs cannot hide a missing component"
        );
        assert!(
            static_data_argument_mapping(&owner, &constructor, std::slice::from_ref(&first), &canonical, &canonical, &[0, 1], 2).is_err(),
            "component arity must match the declaration"
        );
        assert!(
            static_data_argument_mapping(&owner, &constructor, &[first.clone(), second.clone()], &canonical, &canonical, &[0, 1], 3).is_err(),
            "expanded logical slots without corresponding static component values fail closed"
        );

        let other_owner = DeclarationId::new(ModuleId::universe_root(), "Other".into());
        let foreign_component = DataComponentId::new(other_owner, 1);
        assert!(
            static_data_argument_mapping(&owner, &constructor, &[first, foreign_component], &canonical, &canonical, &[0, 1], 2).is_err(),
            "static component IDs must belong to the exact Data declaration"
        );

        let mut values = StaticValueStore::default();
        let first_value = values.intern_int(10);
        let second_value = values.intern_int(20);
        let reconstructed = values
            .intern_data_reconstructed(
                owner,
                constructor,
                TypeId::DUMMY,
                vec![(second, second_value), (canonical[0].clone(), first_value)],
            )
            .expect("source-free reconstruction accepts component vectors for semantic validation later");
        assert_eq!(
            static_value_children(&values, reconstructed).expect("canonical Data children"),
            vec![first_value, second_value],
            "portable root traversal follows component IDs instead of wire order"
        );
    }

    #[test]
    fn contextual_realization_prerequisite_projection_fails_closed_outside_assumed_forwarding() {
        let selection = conformance_callable();
        assert_eq!(
            classify_realization_prerequisite_projection(
                &selection,
                &derived_evidence(vec![
                    assumed_prerequisite(),
                    NestedGenericEvidence::Equivalent,
                    assumed_prerequisite(),
                    NestedGenericEvidence::Subtype,
                ]),
                false,
            ),
            Ok(true),
            "all conformance prerequisites may be forwarded alongside static equality/subtype proofs"
        );
        for nested in [
            vec![
                assumed_prerequisite(),
                NestedGenericEvidence::Conformance(GenericConformanceEvidence::Exact(exact_conformance_evidence())),
            ],
            vec![NestedGenericEvidence::Conformance(GenericConformanceEvidence::Exact(
                exact_conformance_evidence(),
            ))],
            vec![NestedGenericEvidence::Conformance(derived_evidence(vec![assumed_prerequisite()]))],
            vec![assumed_prerequisite(), NestedGenericEvidence::Conformance(derived_evidence(vec![]))],
        ] {
            assert_eq!(
                classify_realization_prerequisite_projection(&selection, &derived_evidence(nested), false),
                Err(ProjectionError::UnsupportedContextualRealizationEvidence(
                    "only caller-assumed prerequisites can be forwarded safely"
                )),
                "mixed and nested exact/derived proofs must not reach partial legacy projection"
            );
        }
        for nested in [vec![], vec![NestedGenericEvidence::Equivalent, NestedGenericEvidence::Subtype]] {
            assert_eq!(
                classify_realization_prerequisite_projection(&selection, &derived_evidence(nested), false),
                Err(ProjectionError::UnsupportedContextualRealizationEvidence(
                    "derived evidence has no caller-assumed prerequisite to forward"
                )),
                "derived evidence without a forwardable prerequisite must not use the legacy path"
            );
        }

        let RequirementSelectionTemplate::ConformanceCallable { callable } = &selection else {
            unreachable!();
        };
        for unsupported_selection in [
            RequirementSelectionTemplate::TraitDefault { callable: callable.clone() },
            RequirementSelectionTemplate::InherentCallable {
                callable: callable.clone(),
                conditional_impl: None,
                applicability: None,
            },
            RequirementSelectionTemplate::DataComponent {
                component: telos_semantic::identity::DataComponentId::new(DeclarationId::new(ModuleId::universe_root(), "Realizable".into()), 0),
                specialized_type: TypeId::DUMMY,
            },
        ] {
            assert_eq!(
                classify_realization_prerequisite_projection(&unsupported_selection, &derived_evidence(vec![assumed_prerequisite()]), false),
                Err(ProjectionError::UnsupportedContextualRealizationEvidence(
                    "derived evidence requires a selected conformance callable"
                )),
                "unsupported selection forms must fail before invocation projection"
            );
        }

        let mut raw_exact = (*exact_conformance_evidence()).clone();
        raw_exact.trait_header_conformance_proofs = None;
        let exact = GenericConformanceEvidence::Exact(Arc::new(raw_exact));
        assert_eq!(classify_realization_prerequisite_projection(&selection, &exact, false), Ok(false));
        assert_eq!(
            classify_realization_prerequisite_projection(&selection, &exact, true),
            Err(ProjectionError::UnsupportedContextualRealizationEvidence(
                "exact trait-header evidence was not proof-complete"
            )),
            "a raw exact witness must not stand in for its trait-header proofs"
        );
        assert_eq!(
            classify_realization_prerequisite_projection(&selection, &derived_evidence(vec![assumed_prerequisite()]), true),
            Err(ProjectionError::UnsupportedContextualRealizationEvidence(
                "trait-header conformance prerequisites require exact canonical proof slots"
            )),
            "derived parent evidence does not use the exact trait-header projection path"
        );

        let gate_ref = TraitRef::new(DeclarationId::new(ModuleId::universe_root(), "Gate".into()), Box::<[TypeId]>::default());
        let gate_key = GenericConformanceKey::new(TypeTerm::Canonical(TypeId::DUMMY), gate_ref);
        let mut completed_prerequisite = (*exact_conformance_evidence()).clone();
        completed_prerequisite.exact_trait_ref = gate_key.trait_ref.clone();
        completed_prerequisite.trait_header_conformance_proofs = Some(BTreeMap::new().into());
        let mut completed_parent = (*exact_conformance_evidence()).clone();
        completed_parent.trait_header_contract = Box::new([telos_semantic::types::parameter::GenericConstraint::Conforms {
            subject: TypeTerm::Canonical(TypeId::DUMMY),
            trait_ref: gate_key.trait_ref.clone(),
        }]);
        completed_parent.trait_header_conformance_proofs =
            Some(BTreeMap::from([(gate_key, GenericConformanceEvidence::Exact(Arc::new(completed_prerequisite)))]).into());
        assert_eq!(
            classify_realization_prerequisite_projection(&selection, &GenericConformanceEvidence::Exact(Arc::new(completed_parent)), true),
            Ok(false),
            "one-level direct exact prerequisites with a complete empty nested environment are projectable"
        );

        let mut recursive_prerequisite = (*exact_conformance_evidence()).clone();
        recursive_prerequisite.exact_trait_ref = TraitRef::new(DeclarationId::new(ModuleId::universe_root(), "Gate".into()), Box::<[TypeId]>::default());
        recursive_prerequisite.trait_header_conformance_proofs = Some(
            BTreeMap::from([(
                GenericConformanceKey::new(
                    TypeTerm::Canonical(TypeId::DUMMY),
                    TraitRef::new(DeclarationId::new(ModuleId::universe_root(), "Nested".into()), Box::<[TypeId]>::default()),
                ),
                GenericConformanceEvidence::Exact(exact_conformance_evidence()),
            )])
            .into(),
        );
        let mut recursive_parent = (*exact_conformance_evidence()).clone();
        recursive_parent.trait_header_contract = Box::new([telos_semantic::types::parameter::GenericConstraint::Conforms {
            subject: TypeTerm::Canonical(TypeId::DUMMY),
            trait_ref: TraitRef::new(DeclarationId::new(ModuleId::universe_root(), "Gate".into()), Box::<[TypeId]>::default()),
        }]);
        recursive_parent.trait_header_conformance_proofs = Some(
            BTreeMap::from([(
                GenericConformanceKey::new(
                    TypeTerm::Canonical(TypeId::DUMMY),
                    TraitRef::new(DeclarationId::new(ModuleId::universe_root(), "Gate".into()), Box::<[TypeId]>::default()),
                ),
                GenericConformanceEvidence::Exact(Arc::new(recursive_prerequisite)),
            )])
            .into(),
        );
        assert_eq!(
            classify_realization_prerequisite_projection(&selection, &GenericConformanceEvidence::Exact(Arc::new(recursive_parent)), true),
            Err(ProjectionError::UnsupportedContextualRealizationEvidence(
                "recursive exact trait-header runtime environments are not supported"
            )),
            "recursive exact environments remain fail-closed"
        );
        let NestedGenericEvidence::Conformance(assumed) = assumed_prerequisite() else {
            unreachable!();
        };
        assert_eq!(
            classify_realization_prerequisite_projection(&selection, &assumed, false),
            Err(ProjectionError::UnsupportedContextualRealizationEvidence(
                "assumed evidence must use the canonical assumed-capability projection"
            )),
            "top-level assumptions must use their established capability path"
        );
    }

    #[test]
    fn exact_header_proof_census_rejects_substituted_payload_and_missing_key() {
        let valid = exact_conformance_evidence();
        let key = valid.conformance_key();
        let mut parent = (*valid).clone();
        parent.trait_header_contract = Box::new([
            GenericConstraint::Equivalent {
                left: key.subject.clone(),
                right: key.subject.clone(),
            },
            GenericConstraint::Conforms {
                subject: key.subject.clone(),
                trait_ref: key.trait_ref.clone(),
            },
        ]);
        parent.trait_header_conformance_proofs = Some(BTreeMap::from([(key.clone(), GenericConformanceEvidence::Exact(valid.clone()))]).into());
        assert_eq!(super::checked_exact_header_proofs(&parent).unwrap().len(), 1);

        let wrong_trait = DeclarationId::new(ModuleId::universe_root(), "UnrelatedWitness".into());
        let wrong = exact_conformance_evidence_with_requirements(wrong_trait, BTreeMap::new());
        let mut substituted = parent.clone();
        substituted.trait_header_conformance_proofs = Some(BTreeMap::from([(key.clone(), GenericConformanceEvidence::Exact(wrong.clone()))]).into());
        assert!(matches!(super::checked_exact_header_proofs(&substituted),
            Err(ProjectionError::GenericEvidenceLayout(message)) if message.contains("payload")));

        substituted.trait_header_conformance_proofs = Some(BTreeMap::from([(wrong.conformance_key(), GenericConformanceEvidence::Exact(wrong))]).into());
        assert!(matches!(super::checked_exact_header_proofs(&substituted),
            Err(ProjectionError::GenericEvidenceLayout(message)) if message.contains("normalized obligations")));

        substituted.trait_header_conformance_proofs = None;
        assert!(matches!(
            super::checked_exact_header_proofs(&substituted),
            Err(ProjectionError::UnsupportedContextualRealizationEvidence(_))
        ));

        // The complete map is proposition-keyed, while the declaration
        // coordinate counts every occurrence. Duplicate exact propositions
        // require one authenticated proof, not an invented second map entry.
        let duplicate = parent.trait_header_contract[1].clone();
        parent.trait_header_contract = parent.trait_header_contract.into_vec().into_iter().chain([duplicate]).collect();
        assert_eq!(super::checked_exact_header_proofs(&parent).unwrap().len(), 1);
    }

    #[test]
    fn exact_case_detection_descends_into_type_lambda_free_types() {
        let mut store = TypeStore::new();
        let owner = DeclarationId::new(ModuleId::universe_root(), "Choice".into());
        let choice = store.nominal_type(owner.clone());
        let variant = VariantId::new(owner, Selector::method("A", []).expect("variant selector"));
        let exact_case = store.exact_case_type(&variant, choice).expect("exact case");
        let body = store.arena_mut().intern_scoped(ScopedTypeData::Free(exact_case));
        let lambda = store.arena_mut().intern_lambda(Box::new([KindId::TYPE]), body, KindId::TYPE, None);
        let lambda = store.type_lambda(lambda);

        assert!(contains_exact_case(&store, lambda));
    }

    #[test]
    fn exact_case_detection_descends_into_applied_record_rows_and_projection_tails() {
        let mut store = TypeStore::new();
        let choice_owner = DeclarationId::new(ModuleId::universe_root(), "Choice".into());
        let choice = store.nominal_type(choice_owner.clone());
        let variant = VariantId::new(choice_owner, Selector::method("A", []).expect("variant selector"));
        let exact_case = store.exact_case_type(&variant, choice).expect("exact case");

        let applied_owner = DeclarationId::new(ModuleId::universe_root(), "RowBox".into());
        let row_box_kind = store.arrow_kind(Box::new([KindId::RECORD_ROW]), KindId::TYPE);
        let row_box = store.nominal_form(applied_owner, row_box_kind);
        let field_row = store
            .record_row_checked(
                vec![RecordRowField {
                    key: telos_semantic::FieldKey::symbol("payload"),
                    ty: exact_case,
                    presence: StructuralMemberPresence::Required,
                }],
                RecordRowTail::Closed,
            )
            .expect("row with exact case field");
        let applied_field = store
            .apply_static_form(row_box, &[StaticArgument::RecordRow(field_row)])
            .expect("applied row field");
        assert!(contains_exact_case(&store, applied_field));

        let projected_row = store.type_member_projection(
            TypeLevelProjection {
                subject: ProjectionSubject::Type(exact_case),
                selector: TypeMemberSelector::Named("Fields".into()),
                arguments: Box::new([]),
                source_declaration: None,
                viewer: None,
            },
            KindId::RECORD_ROW,
        );
        let projected_tail = store
            .record_row_checked(Vec::new(), RecordRowTail::Projection(projected_row))
            .expect("projected row tail");
        let applied_tail = store
            .apply_static_form(row_box, &[StaticArgument::RecordRow(projected_tail)])
            .expect("applied projected tail");
        assert!(contains_exact_case(&store, applied_tail));
    }

    fn census_types() -> (TypeId, TypeId) {
        let store = TypeStore::new();
        (store.unit(), store.never())
    }

    fn root_node(index: u32) -> telos_type_meta::type_node::TypeNodeId {
        telos_type_meta::type_node::TypeNodeId(index)
    }

    #[test]
    fn source_static_data_without_census_root_fails_closed() {
        let module = ModuleId::universe_root();
        let (ty, _) = census_types();
        let constructor = DataConstructorId::new(DeclarationId::new(module.clone(), "Point".into()));

        let missing = super::static_data_runtime_root(&module, &BTreeMap::new(), ty, &constructor);
        assert!(matches!(missing, Err(ProjectionError::MissingRuntimeDataTypeRoot { .. })));

        let mut roots = BTreeMap::new();
        roots.insert(
            ty,
            RuntimeTypeRef::Base {
                pool: crate::typing::MetadataPoolId(0),
                node: root_node(3),
            },
        );
        assert!(super::static_data_runtime_root(&module, &roots, ty, &constructor).is_ok());
    }

    #[test]
    fn census_roots_bind_by_ordinal_key_independent_of_listing_order() {
        let module = ModuleId::universe_root();
        let (unit, never) = census_types();
        let roots = super::bind_data_construction_roots(
            &module,
            &[unit, never],
            &[("data-construction-1", root_node(5)), ("data-construction-0", root_node(4))],
            super::data_construction_runtime_root_key,
        )
        .expect("complete census binds");

        assert_eq!(
            roots.get(&unit),
            Some(&RuntimeTypeRef::Base {
                pool: crate::typing::MetadataPoolId(0),
                node: root_node(4)
            })
        );
        assert_eq!(
            roots.get(&never),
            Some(&RuntimeTypeRef::Base {
                pool: crate::typing::MetadataPoolId(0),
                node: root_node(5)
            })
        );
    }

    #[test]
    fn census_root_count_mismatch_fails_closed() {
        let module = ModuleId::universe_root();
        let (unit, never) = census_types();
        let result = super::bind_data_construction_roots(
            &module,
            &[unit, never],
            &[("data-construction-0", root_node(4))],
            super::data_construction_runtime_root_key,
        );
        assert!(matches!(
            result,
            Err(ProjectionError::RuntimeDataTypeRootCountMismatch { expected: 2, found: 1, .. })
        ));

        let extra = super::bind_data_construction_roots(
            &module,
            &[unit],
            &[("data-construction-0", root_node(4)), ("data-construction-1", root_node(5))],
            super::data_construction_runtime_root_key,
        );
        assert!(matches!(
            extra,
            Err(ProjectionError::RuntimeDataTypeRootCountMismatch { expected: 1, found: 2, .. })
        ));
    }

    #[test]
    fn census_duplicate_key_leaves_an_ordinal_unbound_and_fails_closed() {
        let module = ModuleId::universe_root();
        let (unit, never) = census_types();
        let result = super::bind_data_construction_roots(
            &module,
            &[unit, never],
            &[("data-construction-0", root_node(4)), ("data-construction-0", root_node(6))],
            super::data_construction_runtime_root_key,
        );
        match result {
            Err(ProjectionError::MissingRuntimeDataTypeRoot { key, .. }) => assert_eq!(key, "data-construction-1"),
            other => panic!("expected missing ordinal-1 root, got {other:?}"),
        }
    }

    #[test]
    fn body_root_keys_must_form_exact_ordinal_set() {
        let module = ModuleId::universe_root();
        assert!(super::require_ordinal_root_keys(&module, &[], super::data_construction_runtime_root_key).is_ok());
        assert!(
            super::require_ordinal_root_keys(
                &module,
                &[("data-construction-1", root_node(5)), ("data-construction-0", root_node(4))],
                super::data_construction_runtime_root_key,
            )
            .is_ok()
        );
        for hostile in [
            &[("data-construction-0", root_node(4)), ("data-construction-2", root_node(5))][..],
            &[("data-construction-0", root_node(4)), ("data-construction-0", root_node(5))][..],
        ] {
            match super::require_ordinal_root_keys(&module, hostile, super::data_construction_runtime_root_key) {
                Err(ProjectionError::MissingRuntimeDataTypeRoot { key, .. }) => assert_eq!(key, "data-construction-1"),
                other => panic!("expected missing ordinal-1 body root, got {other:?}"),
            }
        }
    }

    #[test]
    fn static_and_body_root_prefixes_are_disjoint() {
        let static_key = super::static_data_construction_runtime_root_key(0);
        assert!(static_key.starts_with(super::STATIC_DATA_CONSTRUCTION_ROOT_PREFIX));
        assert!(!static_key.starts_with(super::DATA_CONSTRUCTION_ROOT_PREFIX));
        let body_key = super::data_construction_runtime_root_key(0);
        assert!(body_key.starts_with(super::DATA_CONSTRUCTION_ROOT_PREFIX));
        assert!(!body_key.starts_with(super::STATIC_DATA_CONSTRUCTION_ROOT_PREFIX));
    }

    /// A reconstructed user-enum variant value. `intern_variant_reconstructed` checks neither
    /// the enum table nor the result kind, so the value needs no VM.
    fn user_variant(
        values: &mut StaticValueStore,
        name: &str,
        fields: Vec<telos_semantic::static_value::StaticValueRef>,
    ) -> telos_semantic::static_value::StaticValueRef {
        let owner = DeclarationId::new(ModuleId::universe_root(), "UserEnum".into());
        let slots = vec![SelectorSlot::Positional; fields.len()];
        let variant = VariantId::new(owner, Selector::method(name, slots).expect("variant selector"));
        let result_type = TypeStore::new().unit();
        let fields = fields
            .into_iter()
            .enumerate()
            .map(|(index, value)| (VariantFieldId::new(variant.clone(), index as u32), value))
            .collect();
        values
            .intern_variant_reconstructed(variant, result_type, fields)
            .expect("reconstructed user variant")
    }

    fn requires_registration(
        values: &StaticValueStore,
        value: telos_semantic::static_value::StaticValueRef,
        memo: &mut BTreeMap<telos_semantic::static_value::StaticValueId, bool>,
    ) -> Result<bool, ProjectionError> {
        super::static_value_requires_runtime_registration(values, value, &mut BTreeSet::new(), memo)
    }

    #[test]
    fn plain_immediates_and_structures_do_not_require_runtime_registration() {
        let mut values = StaticValueStore::default();
        let three = values.intern_int(3);
        let text = values.intern_string("x");
        let pair = values.intern_tuple(vec![three, text]).expect("tuple");

        assert!(!requires_registration(&values, three, &mut BTreeMap::new()).expect("immediate"));
        assert!(!requires_registration(&values, pair, &mut BTreeMap::new()).expect("plain tuple"));
    }

    #[test]
    fn unregistered_user_variant_inside_a_product_child_requires_runtime_registration() {
        let mut values = StaticValueStore::default();
        let three = values.intern_int(3);
        let wrapped = user_variant(&mut values, "Wrap", vec![three]);
        let nullary = user_variant(&mut values, "Nil", vec![]);
        let tuple = values.intern_tuple(vec![three, wrapped]).expect("tuple with variant child");
        let nested = values.intern_tuple(vec![three, tuple]).expect("nested tuple");
        let record = values
            .intern_record(vec![(telos_semantic::field_key::FieldKey::symbol("pair"), nullary)])
            .expect("record with nullary variant child");

        assert!(requires_registration(&values, wrapped, &mut BTreeMap::new()).expect("payload variant"));
        assert!(requires_registration(&values, nullary, &mut BTreeMap::new()).expect("nullary variant"));
        assert!(requires_registration(&values, tuple, &mut BTreeMap::new()).expect("tuple child"));
        assert!(requires_registration(&values, nested, &mut BTreeMap::new()).expect("deep tuple child"));
        assert!(requires_registration(&values, record, &mut BTreeMap::new()).expect("record child"));
    }

    #[test]
    fn labeled_tuple_children_include_registered_values_in_lane_order() {
        let mut values = StaticValueStore::default();
        let one = values.intern_int(1);
        let wrapped = user_variant(&mut values, "Wrap", vec![one]);
        let z = values.intern_symbol_id("z");
        let a = values.intern_symbol_id("a");
        let tuple = values.intern_tuple_lanes(vec![one], vec![(z, wrapped), (a, one)]).unwrap();
        assert_eq!(static_value_children(&values, tuple).unwrap(), vec![one, wrapped, one]);
        assert!(requires_registration(&values, tuple, &mut BTreeMap::new()).unwrap());
    }

    #[test]
    fn requirement_is_memoized_and_a_memo_entry_is_authoritative() {
        let mut values = StaticValueStore::default();
        let three = values.intern_int(3);
        let wrapped = user_variant(&mut values, "Wrap", vec![three]);
        let shared = values.intern_tuple(vec![wrapped, wrapped]).expect("shared child tuple");

        let mut memo = BTreeMap::new();
        assert!(requires_registration(&values, shared, &mut memo).expect("shared structure"));
        assert_eq!(memo.get(&wrapped.value_id()), Some(&true));
        assert_eq!(memo.get(&shared.value_id()), Some(&true));

        let mut poisoned = BTreeMap::from([(three.value_id(), true)]);
        assert!(requires_registration(&values, three, &mut poisoned).expect("memo hit is returned without classification"));
    }

    #[test]
    fn value_already_on_the_active_path_is_reported_as_a_cycle() {
        let mut values = StaticValueStore::default();
        let three = values.intern_int(3);
        let mut active = BTreeSet::from([three.value_id()]);

        let result = super::static_value_requires_runtime_registration(&values, three, &mut active, &mut BTreeMap::new());
        assert!(matches!(result, Err(ProjectionError::StaticDataProjection(message)) if message.contains("cyclic")));
    }

    #[test]
    fn static_data_mapping_rejects_wrong_constructor_owner_and_component_identity() {
        let owner = DeclarationId::new(ModuleId::universe_root(), "Point".into());
        let other = DeclarationId::new(ModuleId::universe_root(), "Other".into());
        let first = DataComponentId::new(owner.clone(), 0);
        let second = DataComponentId::new(owner.clone(), 1);
        let canonical = [first.clone(), second.clone()];
        let constructor = DataConstructorId::new(owner.clone());
        let foreign_constructor = DataConstructorId::new(other.clone());
        let is_projection_error = |result: Result<Box<[u32]>, ProjectionError>| matches!(result, Err(ProjectionError::StaticDataProjection(_)));

        assert!(
            static_data_argument_mapping(&owner, &constructor, &[first.clone(), second.clone()], &canonical, &canonical, &[0, 1], 2).is_ok(),
            "well-formed inputs are accepted"
        );
        assert!(is_projection_error(static_data_argument_mapping(
            &owner,
            &foreign_constructor,
            &[first.clone(), second.clone()],
            &canonical,
            &canonical,
            &[0, 1],
            2,
        )));

        let foreign = DataComponentId::new(other, 1);
        let foreign_canonical = [first.clone(), foreign.clone()];
        assert!(is_projection_error(static_data_argument_mapping(
            &owner,
            &constructor,
            &[first.clone(), foreign.clone()],
            &foreign_canonical,
            &foreign_canonical,
            &[0, 1],
            2,
        )));

        assert!(is_projection_error(static_data_argument_mapping(
            &owner,
            &constructor,
            &[first.clone(), second.clone()],
            &canonical,
            &[second.clone(), first.clone()],
            &[0, 1],
            2,
        )));
    }

    #[test]
    fn data_construction_without_constructor_metadata_fails_closed() {
        use std::sync::Arc;
        use telos_modules::ProjectUniverse;
        use telos_semantic::snapshot::SemanticSnapshot;

        let store = TypeStore::new();
        let result_type = store.unit();
        let snapshot = SemanticSnapshot::new(
            telos_semantic::identity::WorkspaceId(0),
            Default::default(),
            0,
            Arc::new(store),
            Arc::default(),
            Arc::default(),
            Arc::default(),
            Arc::default(),
            Arc::default(),
            Arc::default(),
            Arc::default(),
            Arc::default(),
        );
        let projects = ProjectUniverse::new();
        let owner = DeclarationId::new(ModuleId::universe_root(), "Point".into());
        let constructor = DataConstructorId::new(owner);

        let result = super::build_data_construction_spec(&snapshot, &projects, &constructor, result_type, 0, None, None);
        assert!(matches!(result, Err(ProjectionError::MissingDataMetadata(_))));
    }

    #[test]
    fn data_constructor_target_with_more_than_255_arguments_overflows_arity() {
        use std::sync::Arc;
        use telos_modules::ProjectUniverse;
        use telos_semantic::snapshot::SemanticSnapshot;
        use telos_semantic::types::store::{CallableParameterType, CallableType};

        let mut store = TypeStore::new();
        let unit = store.unit();
        let parameters = vec![CallableParameterType::new(unit); 256].into_boxed_slice();
        let callable_type = store.callable(CallableType { parameters, return_type: unit });
        let snapshot = SemanticSnapshot::new(
            telos_semantic::identity::WorkspaceId(0),
            Default::default(),
            0,
            Arc::new(store),
            Arc::default(),
            Arc::default(),
            Arc::default(),
            Arc::default(),
            Arc::default(),
            Arc::default(),
            Arc::default(),
            Arc::default(),
        );
        let projects = ProjectUniverse::new();
        let owner = DeclarationId::new(ModuleId::universe_root(), "Point".into());
        let constructor = DataConstructorId::new(owner);
        // A 256-slot argument mapping is rejected before any Data metadata is consulted.
        let mapping: Box<[u32]> = (0..256u32).collect();

        let result = super::project_data_constructor_target(&snapshot, &projects, &constructor, callable_type, Some(mapping), &BTreeMap::new());
        assert!(matches!(result, Err(ProjectionError::ArityOverflow(256))));
    }

    #[test]
    fn module_function_selection_projects_resolved_invocation_and_generic_call_recipe() {
        use std::sync::Arc;
        use telos_common::range::SourceRange;
        use telos_common::selector::{Selector, SelectorSlot};
        use telos_modules::{ModuleId, ProjectUniverse, SourceId};
        use telos_semantic::checker::analysis::{
            BodyExitFacts, CallableAnalysis, CallableAnalysisStatus, CallableAnalysisTable, ExpressionAnalysis, ExpressionAnalysisIndex,
        };
        use telos_semantic::identity::{BodyId, CallableId, DispatchSide, ExpressionId, LocalExpressionId, module_behavior_declaration};
        use telos_semantic::metadata::stable_identity::to_stable_callable;
        use telos_semantic::snapshot::SemanticSnapshot;
        use telos_semantic::types::evidence::{EvidenceOrigin, TypeKnowledge};

        let store = TypeStore::new();
        let int_ty = store.unit();
        let module = ModuleId::universe_root();
        let owner = module_behavior_declaration(module.clone());
        let identity_callable = CallableId::new(
            owner.clone(),
            Selector::method("identity", vec![SelectorSlot::Positional]).expect("method selector"),
            DispatchSide::Instance,
        );
        let init_callable = CallableId::new(owner.clone(), Selector::getter("<module-init>").expect("init selector"), DispatchSide::Instance);
        let call_range = SourceRange { start: 10, end: 21 };

        let expr_id = ExpressionId::new(BodyId(0), LocalExpressionId(1));
        let mut expr_analysis = ExpressionAnalysis::ready(expr_id, call_range, TypeKnowledge::established(int_ty, EvidenceOrigin::GenericInference));
        expr_analysis.callable = Some(identity_callable.clone());
        let mut expressions = ExpressionAnalysisIndex::default();
        expressions.insert_source(expr_id, expr_analysis).expect("insert expression");

        let analysis = Arc::new(CallableAnalysis {
            callable: init_callable.clone(),
            body_range: call_range,
            body_source_owner: None,
            expressions,
            bindings: Default::default(),
            checked_case_result_bindings: Arc::new(Default::default()),
            binding_origins: Default::default(),
            for_iteration_lanes: Default::default(),
            positional_expansions: Default::default(),
            known_invalid_positional_expansions: Default::default(),
            sequence_literals: Default::default(),
            tuple_constructions: Default::default(),
            type_tests: Default::default(),
            existential_coercions: Default::default(),
            unreachable_statements: Default::default(),
            proof_predicates: Default::default(),
            static_applications: Default::default(),
            associated_resolutions: Default::default(),
            callable_reference_resolutions: Default::default(),
            family_applications: Default::default(),
            match_resolutions: Default::default(),
            pattern_site_resolutions: Default::default(),
            match_test_resolutions: Default::default(),
            local_proof_graph: Default::default(),
            flow_graph: Default::default(),
            entry_flow: Default::default(),
            exits: BodyExitFacts::default(),
            return_validation: telos_semantic::signature::ReturnContractValidation::Unchecked,
            diagnostics: Arc::new([]),
            internal_incidents: Arc::new([]),
            explanations: Default::default(),
            return_explanation: None,
            dependencies: Arc::new([]),
            semantic_dependencies: Arc::new([]),
            constructor_super_initializer: None,
            dependency_fingerprint: telos_semantic::db::ProductFingerprint::new(0),
            status: CallableAnalysisStatus::Complete,
            observed_import_phases: Default::default(),
        });
        let mut callable_analyses = CallableAnalysisTable::default();
        callable_analyses.insert_source(init_callable, analysis).expect("insert callable analysis");

        let mut snapshot = SemanticSnapshot::new(
            telos_semantic::identity::WorkspaceId(0),
            Default::default(),
            0,
            Arc::new(store),
            Arc::default(),
            Arc::default(),
            Arc::default(),
            Arc::default(),
            Arc::default(),
            Arc::default(),
            Arc::default(),
            Arc::default(),
        );
        snapshot.callable_analyses = Arc::new(callable_analyses);
        let recipe = Arc::new(crate::typing::RuntimeCallEnvironmentRecipe {
            callable: to_stable_callable(&identity_callable),
            bindings: Box::new([(
                telos_type_meta::StableTypeParameterRef {
                    owner: telos_type_meta::StableTypeParameterOwnerRef::Callable(to_stable_callable(&identity_callable)),
                    index: 0,
                },
                crate::typing::RuntimeTypeRecipe::Closed(crate::typing::RuntimeTypeRef::Base {
                    pool: crate::typing::MetadataPoolId(0),
                    node: telos_type_meta::type_node::TypeNodeId(0),
                }),
            )]),
            conformance_slots: Box::new([]),
        });
        let recipes = BTreeMap::from([(call_range, recipe.clone())]);

        let lowering =
            super::build_module_lowering_semantics_with_runtime_types_and_calls(&module, &snapshot, &ProjectUniverse::new(), &BTreeMap::new(), &recipes)
                .expect("lowering projection should succeed");

        let site = super::LoweringSite::new(
            SourceId(module.to_string().into_boxed_str()),
            call_range,
            super::LoweringSiteKind::ResolvedInvoke,
        );
        let spec = lowering.resolved_invocations.get(&site).expect("resolved invocation projected");
        assert_eq!(spec.arity, 1);
        assert_eq!(spec.call_environment_recipe, Some(recipe));
        assert_eq!(
            spec.target,
            super::ExecutableInvocationTarget::Behavioral {
                lookup_owner: owner,
                callable: identity_callable.clone(),
                operation: super::behavioral_operation(&identity_callable),
                rest_mode: super::ExecutableRestMode::None,
            }
        );
    }

    #[test]
    fn checked_send_site_with_unprojectable_contract_fails_projection() {
        use std::sync::Arc;
        use telos_common::range::SourceRange;
        use telos_common::selector::Selector;
        use telos_modules::{ModuleId, ProjectUniverse};
        use telos_semantic::checker::analysis::{
            BodyExitFacts, CallableAnalysis, CallableAnalysisStatus, CallableAnalysisTable, ExpressionAnalysis, ExpressionAnalysisIndex,
        };
        use telos_semantic::identity::{BodyId, CallableId, DispatchSide, ExpressionId, LocalExpressionId, module_behavior_declaration};
        use telos_semantic::snapshot::SemanticSnapshot;
        use telos_semantic::types::evidence::{DynamicReason, TypeKnowledge};

        let store = TypeStore::new();
        let any_ty = store.any();
        let module = ModuleId::universe_root();
        let owner = module_behavior_declaration(module.clone());
        let callable = CallableId::new(owner, Selector::method("run", vec![]).expect("selector parses"), DispatchSide::Instance);
        let range = SourceRange { start: 10, end: 20 };
        let expr_id = ExpressionId::new(BodyId(0), LocalExpressionId(1));
        let mut expr = ExpressionAnalysis::ready(expr_id, range, TypeKnowledge::Dynamic(DynamicReason::ExplicitEscape));
        expr.call_boundary = Some(telos_semantic::caller_contract::CallBoundaryAnalysis::Checked(
            telos_semantic::caller_contract::CallerSendContract {
                message_type: any_ty,
                arguments: any_ty,
                result: any_ty,
            },
        ));
        let mut expressions = ExpressionAnalysisIndex::default();
        expressions.insert_source(expr_id, expr).expect("insert expression");
        let analysis = Arc::new(CallableAnalysis {
            callable: callable.clone(),
            body_range: range,
            body_source_owner: None,
            expressions,
            bindings: Default::default(),
            checked_case_result_bindings: Arc::new(Default::default()),
            binding_origins: Default::default(),
            for_iteration_lanes: Default::default(),
            positional_expansions: Default::default(),
            known_invalid_positional_expansions: Default::default(),
            sequence_literals: Default::default(),
            tuple_constructions: Default::default(),
            type_tests: Default::default(),
            existential_coercions: Default::default(),
            unreachable_statements: Default::default(),
            proof_predicates: Default::default(),
            static_applications: Default::default(),
            associated_resolutions: Default::default(),
            callable_reference_resolutions: Default::default(),
            family_applications: Default::default(),
            match_resolutions: Default::default(),
            pattern_site_resolutions: Default::default(),
            match_test_resolutions: Default::default(),
            local_proof_graph: Default::default(),
            flow_graph: Default::default(),
            entry_flow: Default::default(),
            exits: BodyExitFacts::default(),
            return_validation: telos_semantic::signature::ReturnContractValidation::Unchecked,
            diagnostics: Arc::new([]),
            internal_incidents: Arc::new([]),
            explanations: Default::default(),
            return_explanation: None,
            dependencies: Arc::new([]),
            semantic_dependencies: Arc::new([]),
            constructor_super_initializer: None,
            dependency_fingerprint: telos_semantic::db::ProductFingerprint::new(0),
            status: CallableAnalysisStatus::Complete,
            observed_import_phases: Default::default(),
        });
        let mut callable_analyses = CallableAnalysisTable::default();
        callable_analyses.insert_source(callable, analysis).expect("insert callable analysis");

        let mut snapshot = SemanticSnapshot::new(
            telos_semantic::identity::WorkspaceId(0),
            Default::default(),
            0,
            Arc::new(store),
            Arc::default(),
            Arc::default(),
            Arc::default(),
            Arc::default(),
            Arc::default(),
            Arc::default(),
            Arc::default(),
            Arc::default(),
        );
        snapshot.callable_analyses = Arc::new(callable_analyses);

        let err = super::build_module_lowering_semantics_with_runtime_types_and_calls(
            &module,
            &snapshot,
            &ProjectUniverse::new(),
            &BTreeMap::new(),
            &BTreeMap::new(),
        )
        .expect_err("unprojectable Checked contract must fail projection rather than be omitted");
        assert!(
            matches!(err, super::ProjectionError::MissingDataMetadata(_)),
            "expected MissingDataMetadata failure, got {err:?}"
        );
    }

    fn lower_source_for_runtime_intrinsic_test(source: &str) -> super::ModuleLoweringSemantics {
        use std::sync::Arc;
        use telos_modules::{ModuleId, ProjectUniverse};

        let module = ModuleId::resolved(
            telos_modules::identity::ResolvedProjectId::from_raw(42),
            telos_modules::identity::ModulePath::root(),
        );
        let parsed = telos_ast::parse(source, 0);
        assert!(parsed.errors.is_empty(), "test source must parse cleanly: {:?}", parsed.errors);
        let analysis = telos_semantic::analyze_single_module(module.clone(), Arc::from(source), Arc::new(parsed.program)).expect("test source must analyze");
        super::build_module_lowering_semantics(&module, &analysis.snapshot, &ProjectUniverse::new()).expect("lowering projection must succeed")
    }

    fn canonical_number_mul_int_callable() -> telos_semantic::identity::CallableId {
        let key = telos_native_meta::PrimitiveKey {
            owner: telos_native_meta::UniverseKey::Number,
            side: telos_native_meta::NativeDispatch::Instance,
            selector: "*(_)",
            arm: "Int",
        };
        telos_semantic::RuntimeIntrinsicRegistry::canonical()
            .iter_callables()
            .find(|(_, binding)| binding.native_key == Some(key))
            .map(|(callable, _)| callable.clone())
            .expect("canonical Number::*(_) Int arm must exist in runtime intrinsic registry")
    }

    #[test]
    fn tuple_actual_scalar_recipes_project_only_from_matching_producers() {
        use std::sync::Arc;
        use telos_modules::{ModuleId, ProjectUniverse};
        let module = ModuleId::resolved(
            telos_modules::identity::ResolvedProjectId::from_raw(42),
            telos_modules::identity::ModulePath::root(),
        );
        let source = r#"
class Capture() {
    capture(_ head: Int, ***tail: Any) -> (***: Any) = tail
}
class Probe() {
    Self.run(_ flag: Bool) -> Unit {
        let result = Capture().capture(0, "text", ready: flag, name: #key)
    }
}
"#;
        let parsed = telos_ast::parse(source, 0);
        assert!(parsed.errors.is_empty());
        let result = telos_semantic::analyze_single_module(module.clone(), Arc::from(source), Arc::new(parsed.program)).unwrap();
        let snapshot = &result.snapshot;
        let (analysis, call) = snapshot
            .executable_analyses()
            .filter(|(id, _)| id.owner.module() == &module)
            .find_map(|(_, analysis)| {
                analysis
                    .expressions
                    .values()
                    .find(|e| e.actual_scalar_arguments.is_some())
                    .map(|e| (analysis, e))
            })
            .expect("checked scalar argument authority");
        let mut types = std::collections::BTreeSet::new();
        super::collect_actual_scalar_argument_roots(analysis, call, &mut types);
        assert_eq!(types.len(), 4);
        let roots: BTreeMap<_, _> = types
            .iter()
            .copied()
            .enumerate()
            .map(|(i, ty)| {
                (
                    ty,
                    crate::typing::RuntimeTypeRef::Base {
                        pool: crate::typing::MetadataPoolId(0),
                        node: telos_type_meta::type_node::TypeNodeId(i as u32),
                    },
                )
            })
            .collect();
        let ordinals = std::cell::OnceCell::new();
        assert!(super::project_actual_scalar_arguments(&ordinals, snapshot, analysis, call, &BTreeMap::new()).is_none());
        let spec = super::project_actual_scalar_arguments(&ordinals, snapshot, analysis, call, &roots).unwrap();
        assert_eq!(spec.contributions.len(), 4);
        let flag = &spec.contributions[2];
        assert_eq!(flag.label.as_deref(), Some("ready"));
        assert_eq!(&source[flag.producer_range.start..flag.producer_range.end], "flag");
        let flag_ty = analysis.expressions.get(&flag.producer).unwrap().knowledge.ty().unwrap();
        assert_eq!(flag.recipe, Some(crate::typing::RuntimeTypeRecipe::Closed(roots[&flag_ty])));
        let mut invalid = call.clone();
        let shape = Arc::make_mut(invalid.actual_scalar_arguments.as_mut().unwrap());
        shape.contributions[2].ty = shape.contributions[1].ty;
        assert!(super::project_actual_scalar_arguments(&ordinals, snapshot, analysis, &invalid, &roots).is_none());
        let _ = ProjectUniverse::new();
    }

    #[test]
    fn higher_order_call_candidates_project_snapshot_local_block_targets() {
        let source = r#"
class Service {
  init Self() { }
  apply(_ f: (Int) -> Int) -> Int { f.call(1) }
}
class Probe {
  run() -> Int { Service().apply(|x| { x }) }
}
"#;
        let lowering = lower_source_for_runtime_intrinsic_test(source);
        assert_eq!(lowering.higher_order_call_candidates.len(), 1, "{:#?}", lowering.higher_order_call_candidates);
        let (call_range, candidate) = lowering.higher_order_call_candidates.iter().next().expect("one HOF call candidate");
        let call_offset = source.find("f.call").expect("higher-order call source");
        assert!(
            call_range.start <= call_offset && call_offset < call_range.end,
            "call range {call_range:?} must cover f.call"
        );
        assert_eq!(candidate.targets.len(), 1);
        let target = &candidate.targets[0];
        assert_eq!(target.specialization.as_ref().map(|spec| spec.fixed_arity), Some(1));
        let block_offset = source.find("|x| { x }").expect("block literal source");
        assert!(
            target.range.start <= block_offset && block_offset < target.range.end,
            "target range {:?} must cover callback block",
            target.range
        );
    }

    #[test]
    fn higher_order_call_candidate_keeps_potentially_raising_arithmetic_block_out_of_frame_elision() {
        let source = r#"
class Service {
  init Self() { }
  apply(_ f: (Int) -> Int) -> Int { f.call(1) }
}
class Probe {
  run() -> Int { Service().apply(|x| { x + 1 }) }
}
"#;
        let lowering = lower_source_for_runtime_intrinsic_test(source);
        assert_eq!(lowering.higher_order_call_candidates.len(), 1);
        let candidate = lowering.higher_order_call_candidates.values().next().expect("one HOF call candidate");
        assert_eq!(candidate.targets.len(), 1);
        assert!(
            candidate.targets[0].specialization.is_none(),
            "arithmetic callback must retain its real block frame until inline traceback provenance exists"
        );
    }

    #[test]
    fn higher_order_call_candidate_keeps_captured_block_out_of_specialization_lane() {
        let source = r#"
class Service {
  init Self() { }
  apply(_ f: (Int) -> Int) -> Int { f.call(1) }
}
class Probe {
  run() -> Int {
    let offset = 7
    Service().apply(|x| { x + offset })
  }
}
"#;
        let lowering = lower_source_for_runtime_intrinsic_test(source);
        assert_eq!(lowering.higher_order_call_candidates.len(), 1);
        let candidate = lowering.higher_order_call_candidates.values().next().expect("one HOF call candidate");
        assert_eq!(candidate.targets.len(), 1);
        assert!(
            candidate.targets[0].specialization.is_none(),
            "captured block must retain ordinary closure environment"
        );
    }

    #[test]
    fn runtime_intrinsics_source_positive_exact_number_mul_int_arm() {
        use telos_common::runtime_intrinsic::{
            RuntimeIntrinsicAuthoritySpec, RuntimeIntrinsicCoverage, RuntimeIntrinsicFastShape, RuntimeIntrinsicOperation, RuntimeRepresentationProof,
        };
        use telos_native_meta::{NativeDispatch, PrimitiveKey, UniverseKey};

        let lowering = lower_source_for_runtime_intrinsic_test(
            r#"
fn mul_ints(_ a: Int, _ b: Int) -> Int {
    a * b
}
"#,
        );

        assert_eq!(
            lowering.runtime_intrinsics.len(),
            1,
            "Int * Int must publish exactly one runtime_intrinsic site, got: {:?}",
            lowering.runtime_intrinsics
        );
        let (key, spec) = lowering.runtime_intrinsics.iter().next().expect("site present");
        let expected_callable = canonical_number_mul_int_callable();
        let expected_native_key = PrimitiveKey {
            owner: UniverseKey::Number,
            side: NativeDispatch::Instance,
            selector: "*(_)",
            arm: "Int",
        };
        assert_eq!(key.orientation, Some(super::BilateralOrientation::Direct));
        assert_eq!(key.site.kind, super::LoweringSiteKind::ResolvedInvoke);
        assert_eq!(spec.operation, RuntimeIntrinsicOperation::NumberMul);
        assert_eq!(spec.callable, expected_callable);
        assert_eq!(
            spec.representation,
            RuntimeRepresentationProof::Guarded(RuntimeIntrinsicFastShape::ImmediateIntImmediateInt)
        );
        assert_eq!(spec.authority, RuntimeIntrinsicAuthoritySpec::ExactCallable);
        assert_eq!(spec.coverage, RuntimeIntrinsicCoverage::CompleteSemanticDomain);
        assert_eq!(spec.native_key, Some(expected_native_key));
        assert_eq!(spec.orientation, Some(super::BilateralOrientation::Direct));
    }

    #[test]
    fn runtime_intrinsics_source_negative_wrong_arm_unregistered_open_and_user_selector() {
        // Mixed numeric operands do not authorize the same-domain lane.
        let mixed_lowering = lower_source_for_runtime_intrinsic_test(
            r#"
fn mul_mixed(_ a: Float, _ b: Int) -> Float { a * b }
"#,
        );
        assert!(mixed_lowering.runtime_intrinsics.is_empty(), "mixed numeric operation must remain generic");

        // Int / Int remains unregistered in this slice.
        let div_lowering = lower_source_for_runtime_intrinsic_test(
            r#"
fn div_ints(_ a: Int, _ b: Int) -> Float {
    a / b
}
"#,
        );
        assert!(
            div_lowering.runtime_intrinsics.is_empty(),
            "unregistered Number::/(_) must not publish runtime_intrinsic: {:?}",
            div_lowering.runtime_intrinsics
        );

        // Open Number receiver cannot prove exact callable or canonical Int operands.
        let open_lowering = lower_source_for_runtime_intrinsic_test(
            r#"
fn mul_number(_ a: Number, _ b: Int) -> Number {
    a * b
}
"#,
        );
        assert!(
            open_lowering.runtime_intrinsics.is_empty(),
            "open Number * Int must not publish runtime_intrinsic: {:?}",
            open_lowering.runtime_intrinsics
        );

        // Open base class receiver stays virtual and must stay generic.
        let virtual_user_lowering = lower_source_for_runtime_intrinsic_test(
            r#"
base class OpenBoxed {
    *(_ other: OpenBoxed) -> OpenBoxed {
        self
    }
    *(from left: OpenBoxed) -> OpenBoxed {
        self
    }
}
fn mul_open(_ a: OpenBoxed, _ b: OpenBoxed) -> OpenBoxed {
    a * b
}
"#,
        );
        assert!(
            virtual_user_lowering.runtime_intrinsics.is_empty(),
            "open base class `*(_)` must not publish runtime_intrinsic: {:?}",
            virtual_user_lowering.runtime_intrinsics
        );

        // Unrelated closed user `data` type defining exact `*(_)` must never match by selector spelling.
        let user_lowering = lower_source_for_runtime_intrinsic_test(
            r#"
data Boxed(value: Int)
impl Boxed {
    *(_ other: Boxed) -> Boxed {
        self
    }
}
fn mul_boxed(_ a: Boxed, _ b: Boxed) -> Boxed {
    a * b
}
"#,
        );
        assert!(
            user_lowering.runtime_intrinsics.is_empty(),
            "unrelated user `*(_)` must never publish runtime_intrinsic: {:?}",
            user_lowering.runtime_intrinsics
        );
    }

    #[test]
    fn runtime_intrinsics_synthetic_bilateral_eligibility_matrix() {
        use std::sync::Arc;
        use telos_common::range::SourceRange;
        use telos_common::runtime_intrinsic::{
            RuntimeIntrinsicAuthoritySpec, RuntimeIntrinsicCoverage, RuntimeIntrinsicFastShape, RuntimeIntrinsicOperation, RuntimeRepresentationProof,
        };
        use telos_common::selector::{Selector, SelectorSlot};
        use telos_modules::{ModuleId, ProjectUniverse};
        use telos_semantic::bilateral::{
            BilateralDispatchPlan, BilateralResultTransform, CandidateBinding, CandidatePreference, DeclineEvidence, EntryEvidence, OrientationPlan,
            PlanValidity, RefutationEvidence, ResidualReason, ResultEvidence,
        };
        use telos_semantic::caller_contract::{CallBoundaryAnalysis, CallerSendContract, ProvenSendContract};
        use telos_semantic::checker::analysis::{
            BodyExitFacts, CallableAnalysis, CallableAnalysisStatus, CallableAnalysisTable, ExpressionAnalysis, ExpressionAnalysisIndex,
        };
        use telos_semantic::identity::{BodyId, CallableId, DispatchSide, ExpressionId, LocalExpressionId, module_behavior_declaration};
        use telos_semantic::snapshot::SemanticSnapshot;
        use telos_semantic::types::evidence::{EvidenceOrigin, TypeKnowledge};

        let mut store = TypeStore::new();
        let int_decl = telos_semantic::core_surface::universe_declaration(telos_native_meta::UniverseKey::Int);
        let int_ty = store.nominal_type(int_decl.clone());
        let any_ty = store.any();
        let trait_decl = DeclarationId::new(ModuleId::universe_root(), "NumericTrait".into());
        let existential_ty = store.existential(telos_semantic::traits::TraitRef::new(trait_decl, Vec::new()), Box::new([]));

        let int_mul_callable = canonical_number_mul_int_callable();
        let float_mul_callable = int_mul_callable.with_local(telos_semantic::identity::CallableLocalId(int_mul_callable.local.0 + 1));
        let mul_selector = Selector::method("*", vec![SelectorSlot::Positional]).expect("valid selector");
        let reflected_selector = Selector::method("*", vec![SelectorSlot::Label("from".into())]).expect("valid selector");

        let module = ModuleId::universe_root();
        let owner = module_behavior_declaration(module.clone());
        let host_callable = CallableId::new(owner, Selector::method("run", vec![]).expect("selector"), DispatchSide::Instance);
        let range = SourceRange { start: 10, end: 20 };

        let make_valid_plan = || BilateralDispatchPlan {
            operator: "*",
            left_type: Some(int_ty),
            right_type: Some(int_ty),
            result_type: Some(int_ty),
            direct: OrientationPlan::Admitted {
                selector: mul_selector.clone(),
                binding: CandidateBinding::Exact(int_mul_callable.clone()),
                entry: EntryEvidence::Proven,
                result: ResultEvidence::StaticallyProven(int_ty),
                decline: DeclineEvidence::MayDecline,
            },
            reflected: OrientationPlan::Refuted {
                proof: RefutationEvidence::ClosedReceiverMiss { receiver: int_decl.clone() },
            },
            preference: CandidatePreference::DirectFirst,
            reflected_transform: BilateralResultTransform::Identity,
            direct_boundary: Some(CallBoundaryAnalysis::Proven(ProvenSendContract {
                arguments: Some(int_ty),
                result: Some(int_ty),
            })),
            reflected_boundary: None,
            validity: PlanValidity::default(),
        };

        let project_plan = |plan: BilateralDispatchPlan,
                            recipes: BTreeMap<SourceRange, Arc<crate::typing::RuntimeCallEnvironmentRecipe>>,
                            intercept_number: bool|
         -> BTreeMap<super::RuntimeIntrinsicSiteKey, super::RuntimeIntrinsicLoweringSpec> {
            let expr_id = ExpressionId::new(BodyId(0), LocalExpressionId(1));
            let mut expr = ExpressionAnalysis::ready(expr_id, range, TypeKnowledge::established(int_ty, EvidenceOrigin::CallableSignature));
            expr.callable = match (&plan.direct, &plan.reflected) {
                (OrientationPlan::Admitted { binding, .. }, OrientationPlan::Refuted { .. }) => Some(binding.callable().clone()),
                (OrientationPlan::Refuted { .. }, OrientationPlan::Admitted { binding, .. }) => Some(binding.callable().clone()),
                (OrientationPlan::Admitted { binding, .. }, _) if plan.preference == CandidatePreference::DirectFirst => Some(binding.callable().clone()),
                (_, OrientationPlan::Admitted { binding, .. }) => Some(binding.callable().clone()),
                _ => None,
            };
            expr.bilateral_dispatch = Some(Box::new(plan));
            let mut expressions = ExpressionAnalysisIndex::default();
            expressions.insert_source(expr_id, expr).expect("insert expression");
            let analysis = Arc::new(CallableAnalysis {
                callable: host_callable.clone(),
                body_range: range,
                body_source_owner: None,
                expressions,
                bindings: Default::default(),
                checked_case_result_bindings: Arc::new(Default::default()),
                binding_origins: Default::default(),
                for_iteration_lanes: Default::default(),
                positional_expansions: Default::default(),
                known_invalid_positional_expansions: Default::default(),
                sequence_literals: Default::default(),
                tuple_constructions: Default::default(),
                type_tests: Default::default(),
                existential_coercions: Default::default(),
                unreachable_statements: Default::default(),
                proof_predicates: Default::default(),
                static_applications: Default::default(),
                associated_resolutions: Default::default(),
                callable_reference_resolutions: Default::default(),
                family_applications: Default::default(),
                match_resolutions: Default::default(),
                pattern_site_resolutions: Default::default(),
                match_test_resolutions: Default::default(),
                local_proof_graph: Default::default(),
                flow_graph: Default::default(),
                entry_flow: Default::default(),
                exits: BodyExitFacts::default(),
                return_validation: telos_semantic::signature::ReturnContractValidation::Unchecked,
                diagnostics: Arc::new([]),
                internal_incidents: Arc::new([]),
                explanations: Default::default(),
                return_explanation: None,
                dependencies: Arc::new([]),
                semantic_dependencies: Arc::new([]),
                constructor_super_initializer: None,
                dependency_fingerprint: telos_semantic::db::ProductFingerprint::new(0),
                status: CallableAnalysisStatus::Complete,
                observed_import_phases: Default::default(),
            });
            let mut callable_analyses = CallableAnalysisTable::default();
            callable_analyses.insert_source(host_callable.clone(), analysis).expect("insert analysis");

            let mut snapshot = SemanticSnapshot::new(
                telos_semantic::identity::WorkspaceId(0),
                Default::default(),
                0,
                Arc::new(store.clone()),
                Arc::default(),
                Arc::default(),
                Arc::default(),
                Arc::default(),
                Arc::default(),
                Arc::default(),
                Arc::default(),
                Arc::default(),
            );
            snapshot.callable_analyses = Arc::new(callable_analyses);
            if intercept_number {
                let number_decl = telos_semantic::core_surface::universe_declaration(telos_native_meta::UniverseKey::Number);
                let mut pub_prod = telos_semantic::attribute_publication::AttributePublicationProduct::empty(number_decl.clone());
                pub_prod.class_wide_targets = Arc::from([int_mul_callable.clone()]);
                snapshot.attribute_publications = Arc::new(BTreeMap::from([(number_decl, Arc::new(pub_prod))]));
            }

            let mut runtime_roots = BTreeMap::new();
            runtime_roots.insert(
                any_ty,
                crate::typing::RuntimeTypeRef::Base {
                    pool: crate::typing::MetadataPoolId(0),
                    node: telos_type_meta::type_node::TypeNodeId(0),
                },
            );
            runtime_roots.insert(
                int_ty,
                crate::typing::RuntimeTypeRef::Base {
                    pool: crate::typing::MetadataPoolId(0),
                    node: telos_type_meta::type_node::TypeNodeId(1),
                },
            );
            let lowering = super::build_module_lowering_semantics_with_runtime_types_calls_and_conditional_calls(
                &module,
                &snapshot,
                &ProjectUniverse::new(),
                &BTreeMap::new(),
                &runtime_roots,
                &recipes,
                &BTreeMap::new(),
            )
            .expect("projection succeeds");
            lowering.runtime_intrinsics
        };

        // 1. Positive direct orientation
        let direct_res = project_plan(make_valid_plan(), BTreeMap::new(), false);
        assert_eq!(direct_res.len(), 1);
        let (k, s) = direct_res.iter().next().unwrap();
        assert_eq!(k.orientation, Some(super::BilateralOrientation::Direct));
        assert_eq!(s.operation, RuntimeIntrinsicOperation::NumberMul);
        assert_eq!(
            s.representation,
            RuntimeRepresentationProof::Guarded(RuntimeIntrinsicFastShape::ImmediateIntImmediateInt)
        );
        assert_eq!(s.authority, RuntimeIntrinsicAuthoritySpec::ExactCallable);
        assert_eq!(s.coverage, RuntimeIntrinsicCoverage::CompleteSemanticDomain);

        // 2. Positive reflected-only orientation preserves Reflected in key and spec
        let mut reflected_only = make_valid_plan();
        reflected_only.direct = OrientationPlan::Refuted {
            proof: RefutationEvidence::ClosedReceiverMiss { receiver: int_decl.clone() },
        };
        reflected_only.direct_boundary = None;
        reflected_only.reflected = OrientationPlan::Admitted {
            selector: reflected_selector.clone(),
            binding: CandidateBinding::Exact(int_mul_callable.clone()),
            entry: EntryEvidence::Proven,
            result: ResultEvidence::StaticallyProven(int_ty),
            decline: DeclineEvidence::ProvenNever,
        };
        let reflected_res = project_plan(reflected_only, BTreeMap::new(), false);
        assert_eq!(reflected_res.len(), 1);
        let (rk, rs) = reflected_res.iter().next().unwrap();
        assert_eq!(rk.orientation, Some(super::BilateralOrientation::Reflected));
        assert_eq!(rs.orientation, Some(super::BilateralOrientation::Reflected));

        // 3. Negative: CandidateBinding::Virtual
        let mut virtual_plan = make_valid_plan();
        virtual_plan.direct = OrientationPlan::Admitted {
            selector: mul_selector.clone(),
            binding: CandidateBinding::Virtual {
                declared: int_mul_callable.clone(),
            },
            entry: EntryEvidence::Proven,
            result: ResultEvidence::StaticallyProven(int_ty),
            decline: DeclineEvidence::ProvenNever,
        };
        assert!(project_plan(virtual_plan, BTreeMap::new(), false).is_empty());

        // 4. Negative: OrientationPlan::Residual
        let mut residual_plan = make_valid_plan();
        residual_plan.direct = OrientationPlan::Residual {
            selector: mul_selector.clone(),
            reason: ResidualReason::DynamicReceiver,
            result: ResultEvidence::StaticallyProven(int_ty),
            decline: DeclineEvidence::MayDecline,
        };
        assert!(project_plan(residual_plan, BTreeMap::new(), false).is_empty());

        // 5. Negative: both orientations executable with reflected Residual
        let mut both_exec_residual = make_valid_plan();
        both_exec_residual.reflected = OrientationPlan::Residual {
            selector: reflected_selector.clone(),
            reason: ResidualReason::NoStaticRoute,
            result: ResultEvidence::RuntimeChecked { expected: Some(int_ty) },
            decline: DeclineEvidence::MayDecline,
        };
        assert!(project_plan(both_exec_residual, BTreeMap::new(), false).is_empty());

        // 5b. Negative: both orientations Admitted with ReflectedFirst preference
        let mut both_exec_reflected_first = make_valid_plan();
        both_exec_reflected_first.preference = CandidatePreference::ReflectedFirst;
        both_exec_reflected_first.reflected = OrientationPlan::Admitted {
            selector: reflected_selector.clone(),
            binding: CandidateBinding::Exact(int_mul_callable.clone()),
            entry: EntryEvidence::Proven,
            result: ResultEvidence::StaticallyProven(int_ty),
            decline: DeclineEvidence::MayDecline,
        };
        assert!(project_plan(both_exec_reflected_first, BTreeMap::new(), false).is_empty());

        // 5c. Positive: DirectFirst with both orientations Admitted (exact closed direct
        // + non-declining fast-shape lane, matching canonical `Int * Int` where
        // `Number::*(from left: Int) = unsupported()` is also admitted)
        let mut both_exec_direct_first = make_valid_plan();
        both_exec_direct_first.preference = CandidatePreference::DirectFirst;
        both_exec_direct_first.reflected = OrientationPlan::Admitted {
            selector: reflected_selector,
            binding: CandidateBinding::Exact(int_mul_callable.clone()),
            entry: EntryEvidence::Proven,
            result: ResultEvidence::RuntimeChecked { expected: Some(int_ty) },
            decline: DeclineEvidence::MayDecline,
        };
        let both_direct_res = project_plan(both_exec_direct_first, BTreeMap::new(), false);
        assert_eq!(both_direct_res.len(), 1);
        assert_eq!(both_direct_res.iter().next().unwrap().0.orientation, Some(super::BilateralOrientation::Direct));

        // 6. Negative: EntryEvidence::RuntimeGuard
        let mut runtime_guard = make_valid_plan();
        runtime_guard.direct = OrientationPlan::Admitted {
            selector: mul_selector.clone(),
            binding: CandidateBinding::Exact(int_mul_callable.clone()),
            entry: EntryEvidence::RuntimeGuard,
            result: ResultEvidence::StaticallyProven(int_ty),
            decline: DeclineEvidence::ProvenNever,
        };
        assert!(project_plan(runtime_guard, BTreeMap::new(), false).is_empty());

        // 7. Negative: ResultEvidence::RuntimeChecked
        let mut checked_result = make_valid_plan();
        checked_result.direct = OrientationPlan::Admitted {
            selector: mul_selector.clone(),
            binding: CandidateBinding::Exact(int_mul_callable.clone()),
            entry: EntryEvidence::Proven,
            result: ResultEvidence::RuntimeChecked { expected: Some(int_ty) },
            decline: DeclineEvidence::ProvenNever,
        };
        assert!(project_plan(checked_result, BTreeMap::new(), false).is_empty());

        // 8. Negative: CallBoundaryAnalysis::Checked
        {
            let mut checked_boundary = make_valid_plan();
            checked_boundary.direct_boundary = Some(CallBoundaryAnalysis::Checked(CallerSendContract {
                message_type: any_ty,
                arguments: any_ty,
                result: any_ty,
            }));
            let expr_id = ExpressionId::new(BodyId(0), LocalExpressionId(1));
            let mut expr = ExpressionAnalysis::ready(expr_id, range, TypeKnowledge::established(int_ty, EvidenceOrigin::CallableSignature));
            expr.callable = Some(int_mul_callable.clone());
            expr.bilateral_dispatch = Some(Box::new(checked_boundary));
            let mut expressions = ExpressionAnalysisIndex::default();
            expressions.insert_source(expr_id, expr).expect("insert expression");
            let analysis = Arc::new(CallableAnalysis {
                callable: host_callable.clone(),
                body_range: range,
                body_source_owner: None,
                expressions,
                bindings: Default::default(),
                checked_case_result_bindings: Arc::new(Default::default()),
                binding_origins: Default::default(),
                for_iteration_lanes: Default::default(),
                positional_expansions: Default::default(),
                known_invalid_positional_expansions: Default::default(),
                sequence_literals: Default::default(),
                tuple_constructions: Default::default(),
                type_tests: Default::default(),
                existential_coercions: Default::default(),
                unreachable_statements: Default::default(),
                proof_predicates: Default::default(),
                static_applications: Default::default(),
                associated_resolutions: Default::default(),
                callable_reference_resolutions: Default::default(),
                family_applications: Default::default(),
                match_resolutions: Default::default(),
                pattern_site_resolutions: Default::default(),
                match_test_resolutions: Default::default(),
                local_proof_graph: Default::default(),
                flow_graph: Default::default(),
                entry_flow: Default::default(),
                exits: BodyExitFacts::default(),
                return_validation: telos_semantic::signature::ReturnContractValidation::Unchecked,
                diagnostics: Arc::new([]),
                internal_incidents: Arc::new([]),
                explanations: Default::default(),
                return_explanation: None,
                dependencies: Arc::new([]),
                semantic_dependencies: Arc::new([]),
                constructor_super_initializer: None,
                dependency_fingerprint: telos_semantic::db::ProductFingerprint::new(0),
                status: CallableAnalysisStatus::Complete,
                observed_import_phases: Default::default(),
            });
            let snapshot = SemanticSnapshot::new(
                telos_semantic::identity::WorkspaceId(0),
                Default::default(),
                0,
                Arc::new(store.clone()),
                Arc::default(),
                Arc::default(),
                Arc::default(),
                Arc::default(),
                Arc::default(),
                Arc::default(),
                Arc::default(),
                Arc::default(),
            );
            let source_id = telos_modules::SourceId(module.to_string().into_boxed_str());
            let projected = super::project_runtime_intrinsics(
                false,
                &source_id,
                &[(&host_callable, &analysis)],
                &snapshot,
                &BTreeMap::new(),
                &BTreeMap::new(),
                &BTreeMap::new(),
                &BTreeMap::new(),
                &BTreeMap::new(),
                &BTreeMap::new(),
                &BTreeMap::new(),
            );
            assert!(projected.is_empty(), "Checked boundary must suppress runtime_intrinsic");
        }

        // 9. Negative: intercepted/attributed boundary
        assert!(project_plan(make_valid_plan(), BTreeMap::new(), true).is_empty());

        // 10. Negative: invocation-dependent RuntimeCallEnvironmentRecipe
        let recipe = Arc::new(crate::typing::RuntimeCallEnvironmentRecipe {
            callable: telos_semantic::metadata::stable_identity::to_stable_callable(&int_mul_callable),
            bindings: Box::new([]),
            conformance_slots: Box::new([]),
        });
        let recipes = BTreeMap::from([(range, recipe)]);
        assert!(project_plan(make_valid_plan(), recipes, false).is_empty());

        // 11. Negative: wrong typed arm (Float arm CallableId)
        let mut wrong_arm = make_valid_plan();
        wrong_arm.direct = OrientationPlan::Admitted {
            selector: mul_selector.clone(),
            binding: CandidateBinding::Exact(float_mul_callable),
            entry: EntryEvidence::Proven,
            result: ResultEvidence::StaticallyProven(int_ty),
            decline: DeclineEvidence::ProvenNever,
        };
        assert!(project_plan(wrong_arm, BTreeMap::new(), false).is_empty());

        // 12. Negative: existential carrier operand
        let mut existential_plan = make_valid_plan();
        existential_plan.left_type = Some(existential_ty);
        assert!(project_plan(existential_plan, BTreeMap::new(), false).is_empty());
    }

    #[test]
    fn recursive_exact_antecedent_projection_builds_nested_slots_and_rejects_cycles() {
        use super::{project_antecedent_slots, require_concrete_antecedent_slots};
        use telos_common::modifier::ImplementationKind;
        use telos_common::range::SourceRange;
        use telos_native_surface::{EffectSpec, NativeLifecycleSpec, RaisesSpec, ReturnFlowSpec};
        use telos_semantic::declaration_type::DeclaredTypeFact;
        use telos_semantic::generic_evidence::{GenericConformanceEvidence, GenericConformanceKey};
        use telos_semantic::identity::{ConformanceHeadId, ImplId, SemanticRevision, WorkspaceId};
        use telos_semantic::impls::{ConformanceEvidence, RequirementSelectionTemplate};
        use telos_semantic::signature::{CallableSemanticSignature, ReturnContractValidation, StaticCallContract};
        use telos_semantic::surface::MemberVisibility;
        use telos_semantic::traits::{TraitHeader, TraitRequirementId, TraitRequirementOrigin, TraitSurface, TraitSurfaceMember};
        use telos_semantic::types::evidence::UnknownReason;
        use telos_semantic::types::parameter::{GenericConstraint, GenericSignature, TypeParameterOwner};
        use telos_semantic::{SemanticSnapshot, SemanticSourceSpan};

        let module = ModuleId::universe_root();
        let source = SemanticSourceSpan::new(module.clone(), SourceRange::default());
        let trait_a = DeclarationId::new(module.clone(), "ChainA".into());
        let trait_b = DeclarationId::new(module.clone(), "ChainB".into());
        let trait_c = DeclarationId::new(module.clone(), "ChainC".into());
        let req_b = TraitRequirementId {
            owner: trait_b.clone(),
            selector: Selector::getter("stepB").expect("selector"),
            side: DispatchSide::Instance,
        };
        let req_c = TraitRequirementId {
            owner: trait_c.clone(),
            selector: Selector::getter("stepC").expect("selector"),
            side: DispatchSide::Instance,
        };
        let callable_b = CallableId::method(trait_b.clone(), req_b.selector.clone(), DispatchSide::Instance);
        let callable_c = CallableId::method(trait_c.clone(), req_c.selector.clone(), DispatchSide::Instance);
        let sel_b = RequirementSelectionTemplate::ConformanceCallable { callable: callable_b.clone() };
        let sel_c = RequirementSelectionTemplate::ConformanceCallable { callable: callable_c.clone() };
        let trait_ref_a = TraitRef::new(trait_a.clone(), Box::<[TypeId]>::default());
        let trait_ref_b = TraitRef::new(trait_b.clone(), Box::<[TypeId]>::default());
        let trait_ref_c = TraitRef::new(trait_c.clone(), Box::<[TypeId]>::default());

        let make_member = |req: &TraitRequirementId, callable: &CallableId| -> TraitSurfaceMember {
            TraitSurfaceMember {
                requirement: req.clone(),
                callable: callable.clone(),
                signature: CallableSemanticSignature {
                    callable: callable.clone(),
                    owner: req.owner.clone(),
                    side: req.side,
                    selector: req.selector.clone(),
                    generics: None,
                    parameters: Box::new([]),
                    declared_return: DeclaredTypeFact::unknown(UnknownReason::NoTypeEvidence),
                    return_validation: ReturnContractValidation::NotApplicable,
                    inferred_return: None,
                    source: Some(source.clone()),
                    implementation: ImplementationKind::Telos,
                    native_id: None,
                    effects: EffectSpec::Unknown,
                    raises: RaisesSpec::Unknown,
                    flow: ReturnFlowSpec::Value,
                    lifecycle: NativeLifecycleSpec::UNKNOWN,
                    static_call_contract: StaticCallContract::RuntimeOrdinary,
                    is_final: false,
                    is_intrinsic: false,
                },
                visibility: MemberVisibility::Public,
                source: source.clone(),
                source_member_index: 0,
                default_present: false,
                default_source: None,
                origin: TraitRequirementOrigin::Declared,
            }
        };

        let mut snapshot = SemanticSnapshot::new(
            WorkspaceId::from_raw(1),
            SemanticRevision::default(),
            0,
            Arc::new(telos_semantic::types::store::TypeStore::new()),
            Default::default(),
            Default::default(),
            Default::default(),
            Default::default(),
            Default::default(),
            Default::default(),
            Default::default(),
            Default::default(),
        );
        let sig_a = GenericSignature::with_constraints(
            TypeParameterOwner::Declaration(trait_a.clone()),
            Box::new([]),
            Box::new([GenericConstraint::Conforms {
                subject: TypeTerm::Canonical(TypeId::DUMMY),
                trait_ref: trait_ref_b.clone(),
            }]),
        );
        let sig_b = GenericSignature::with_constraints(
            TypeParameterOwner::Declaration(trait_b.clone()),
            Box::new([]),
            Box::new([GenericConstraint::Conforms {
                subject: TypeTerm::Canonical(TypeId::DUMMY),
                trait_ref: trait_ref_c.clone(),
            }]),
        );
        let mut surface_b = TraitSurface::new(trait_b.clone(), Some(sig_b.clone()));
        surface_b.members.insert(req_b.clone(), make_member(&req_b, &callable_b));
        surface_b.finalize_requirement_layout();
        let mut surface_c = TraitSurface::new(trait_c.clone(), None);
        surface_c.members.insert(req_c.clone(), make_member(&req_c, &callable_c));
        surface_c.finalize_requirement_layout();
        Arc::make_mut(&mut snapshot.trait_surfaces).insert(Arc::new(surface_b));
        Arc::make_mut(&mut snapshot.trait_surfaces).insert(Arc::new(surface_c));
        Arc::make_mut(&mut snapshot.trait_headers).insert(Arc::new(TraitHeader {
            declaration: trait_a.clone(),
            generic_signature: Some(sig_a),
            source: source.clone(),
        }));
        Arc::make_mut(&mut snapshot.trait_headers).insert(Arc::new(TraitHeader {
            declaration: trait_b.clone(),
            generic_signature: Some(sig_b),
            source: source.clone(),
        }));

        let key_b = GenericConformanceKey::new(TypeTerm::Canonical(TypeId::DUMMY), trait_ref_b.clone());
        let key_c = GenericConformanceKey::new(TypeTerm::Canonical(TypeId::DUMMY), trait_ref_c.clone());
        let source_impl = ImplId::new(module, ImplLocalId(1));
        let ev_c = Arc::new(ConformanceEvidence {
            source_impl: source_impl.clone(),
            source_head: ConformanceHeadId::new(source_impl.clone(), 0),
            exact_target: TypeId::DUMMY,
            exact_trait_ref: trait_ref_c.clone(),
            impl_environment: TypeEnvironment::default(),
            associated_types: Default::default(),
            requirement_views: Default::default(),
            requirements: BTreeMap::from([(req_c.clone(), sel_c.clone())]).into(),
            trait_header_contract: Box::new([]),
            trait_header_conformance_proofs: Some(Default::default()),
            fingerprint: Default::default(),
        });
        let proofs_b = BTreeMap::from([(key_c, GenericConformanceEvidence::Exact(ev_c))]).into();
        let ev_b = Arc::new(ConformanceEvidence {
            source_impl: source_impl.clone(),
            source_head: ConformanceHeadId::new(source_impl.clone(), 1),
            exact_target: TypeId::DUMMY,
            exact_trait_ref: trait_ref_b.clone(),
            impl_environment: TypeEnvironment::default(),
            associated_types: Default::default(),
            requirement_views: Default::default(),
            requirements: BTreeMap::from([(req_b.clone(), sel_b.clone())]).into(),
            trait_header_contract: Box::new([GenericConstraint::Conforms {
                subject: TypeTerm::Canonical(TypeId::DUMMY),
                trait_ref: trait_ref_c,
            }]),
            trait_header_conformance_proofs: Some(proofs_b),
            fingerprint: Default::default(),
        });
        let proofs_a = BTreeMap::from([(key_b, GenericConformanceEvidence::Exact(ev_b))]).into();
        let ev_a = Arc::new(ConformanceEvidence {
            source_impl: source_impl.clone(),
            source_head: ConformanceHeadId::new(source_impl, 2),
            exact_target: TypeId::DUMMY,
            exact_trait_ref: trait_ref_a,
            impl_environment: TypeEnvironment::default(),
            associated_types: Default::default(),
            requirement_views: Default::default(),
            requirements: Default::default(),
            trait_header_contract: Box::new([GenericConstraint::Conforms {
                subject: TypeTerm::Canonical(TypeId::DUMMY),
                trait_ref: trait_ref_b,
            }]),
            trait_header_conformance_proofs: Some(proofs_a),
            fingerprint: Default::default(),
        });

        let projected = project_antecedent_slots(&GenericConformanceEvidence::Exact(ev_a), &snapshot)
            .expect("finite 3-tier exact chain must project nested antecedent slots");
        assert_eq!(projected.len(), 1);
        assert!(projected[0].requires_call_environment_recipe());
        assert_eq!(
            projected[0],
            ProjectedAntecedentSlot::Selection {
                slot: 0,
                selection: sel_b,
                selector: req_b.selector,
                nested: Box::new([ProjectedAntecedentSlot::Selection {
                    slot: 0,
                    selection: sel_c,
                    selector: req_c.selector,
                    nested: Box::new([]),
                }]),
            }
        );

        // Flat-only lowering rejects nested selections rather than dropping descendants.
        assert!(require_concrete_antecedent_slots(projected).is_err());
    }
}

/// Whether a module-function call site has a statically selected callable.
///
/// A module function is bound by name at compile time, so unknown or dynamic
/// argument typing (which blocks the call's result type) must not demote the
/// call to a bare global lookup, which fails at runtime.
fn module_function_call_is_statically_bound(status: &telos_semantic::checker::analysis::AnalysisStatus) -> bool {
    use telos_semantic::checker::analysis::AnalysisStatus;
    use telos_semantic::types::outcome::BlockReason;
    matches!(
        status,
        AnalysisStatus::Ready | AnalysisStatus::DynamicBoundary(_) | AnalysisStatus::Blocked(BlockReason::UnknownType(_))
    )
}

#[cfg(test)]
#[path = "semantic_lowering/attribute_physical_type_tests.rs"]
mod attribute_physical_type_tests;
