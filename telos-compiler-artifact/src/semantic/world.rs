//! Combined semantic world section payload (`PERF003.C2.P7.T7.B/T8`).

mod callable_owner;
mod explanation;
mod proof;
pub use explanation::*;
pub use proof::*;

use crate::module_world::SpanV1;
use crate::module_world::{Decode, Wire, invalid, record, tagged};
use crate::semantic::aggregates::{
    DeclaredTypeFactV1, GenericSignatureV1, StructuralPrimaryContractsV1, StructuralPrimaryContractsV2, TraitRefV1, TypeTermV1, UnknownReasonV1,
};
use crate::semantic::operational::OperationalOpV1;
use crate::semantic::static_value::{ArtifactStaticValueId, StaticRangeBoundV1, StaticValueGraphV1, StaticValueV1};
use crate::semantic::type_store::{
    ArtifactKindId, ArtifactStaticConstructorId, ArtifactStaticDomainId, ArtifactTypeId, ArtifactTypeParameterId, StaticArgumentV1, TypeGraphV1,
    TypeMemberSelectorV1,
};
use crate::{ArtifactError, BinaryReader, BinaryWriter, ValidationLimits};
use telos_type_meta::allocation::{AllocationBudget, AllocationError};
use telos_type_meta::fingerprint::Fingerprint128;
use telos_type_meta::identity::{
    StableAssociatedStaticDomainDeclarationRef, StableCallableOwnerRef, StableCallableRef, StableDeclarationRef, StableDispatchSide, StableFieldRef,
    StableImplRef, StableModuleRef, StableProjectRef, StableVariantRef,
};

pub const SEMANTIC_WORLD_SCHEMA_V3: u32 = 3;

/// Stable reference to one conformance head within a shared source `impl`.
///
/// Schemas before V14 represented only single-head implementations, so their
/// missing index is interpreted as zero. Writers always encode the index.
#[derive(Clone, Debug, Eq, PartialEq, Ord, PartialOrd, Hash, serde::Deserialize, serde::Serialize)]
pub struct StableConformanceHeadRefV1 {
    pub source_impl: StableImplRef,
    pub index: u32,
}

impl Wire for StableConformanceHeadRefV1 {
    fn write(&self, out: &mut BinaryWriter) -> Result<(), ArtifactError> {
        self.source_impl.write(out)?;
        self.index.write(out)
    }

    fn read(input: &mut Decode<'_>) -> Result<Self, ArtifactError> {
        input.nested(|input| {
            let source_impl = StableImplRef::read(input)?;
            let index = match input.semantic_world_schema {
                Some(schema) if schema < SEMANTIC_WORLD_SCHEMA_V14 => 0,
                // Query images carry their own schema and decode without a
                // semantic-world schema context. The new query owner tag only
                // appears in QUERY_IMAGE_SCHEMA_V5, so it always has an index.
                _ => u32::read(input)?,
            };
            Ok(Self { source_impl, index })
        })
    }
}

tagged!(ConformanceTargetV1 {
    0 => Declaration { declaration: StableDeclarationRef },
    1 => ExactEnumCase { variant: StableVariantRef },
});

record!(ConformanceHeadRecordV1 {
    head_id: StableConformanceHeadRefV1,
    source_module: StableModuleRef,
    target: ConformanceTargetV1,
    target_type: ArtifactTypeId,
    trait_ref: TraitRefV1,
    generic_signature: Option<GenericSignatureV1>,
    authorized: bool,
    eligible: bool,
});

tagged!(RequirementSelectionV1 {
    0 => ConformanceCallable { callable: StableCallableRef },
    1 => InherentCallable { callable: StableCallableRef },
    2 => TraitDefault { callable: StableCallableRef },
    3 => DataComponent { owner: StableDeclarationRef, index: u32, specialized_type: ArtifactTypeId },
});

record!(RequirementEntryV1 {
    selector: Box<str>,
    side: u8,
    selection: RequirementSelectionV1,
});

tagged!(AssociatedBindingValueV1 {
    0 => Type { ty: ArtifactTypeId },
    1 => Dynamic,
});

record!(AssociatedBindingEntryV1 {
    index: u32,
    value: AssociatedBindingValueV1,
});

record!(WitnessPlanV1 {
    head_id: StableConformanceHeadRefV1,
    source_module: StableModuleRef,
    trait_ref_template: TraitRefV1,
    target_template: ArtifactTypeId,
    generic_signature: Option<GenericSignatureV1>,
    requirement_views: Vec<CallableRequirementViewV1>,
    requirements: Vec<CallableRequirementSelectionEntryV1>,
    associated_type_plan: CallableConformanceAssociatedTypePlanV1,
    invalid_explicit_members: bool,
    completeness: CallableConformanceCompletenessV1,
    diagnostics: Vec<CallableEvidenceDiagnosticV1>,
    conformance_evidence: Vec<CallableConformanceEvidenceNodeV1>,
    fingerprint: u64,
    ordered_selected_callables: Vec<StableCallableRef>,
    slot_layout_fingerprint: [u8; 32],
});

record!(CallableParameterV1 {
    callable: StableCallableRef,
    index: u32,
    local_name: Box<str>,
    external_label: Option<Box<str>>,
    declared_type: DeclaredTypeFactV1,
    rest_mode: u8,
    contract: ParameterContractV1,
    source: Option<EnumRequirementSourceV1>,
});

tagged!(RestValueContractV1 {
    0 => Unconstrained,
    1 => Element { fact: DeclaredTypeFactV1 },
    2 => Lane { ty: ArtifactTypeId },
    3 => Invalid { reason: crate::semantic::aggregates::UnknownReasonV1 },
});

tagged!(ParameterContractV1 {
    0 => Fixed { fact: DeclaredTypeFactV1 },
    1 => Rest { mode: u8, contract: RestValueContractV1 },
});

tagged!(ReturnFlowV1 {
    0 => Value,
    1 => Receiver,
    2 => Argument { index: u64 },
    3 => Never,
    4 => Unknown,
});

tagged!(EvidenceStatusV1 { 0 => Established, 1 => Assumed });

tagged!(EvidenceOriginV1 {
    0 => Syntax,
    1 => DeclarationSemantics,
    2 => ConstructorSemantics,
    3 => CallableSignature,
    4 => NativeSignature,
    5 => DeveloperAnnotation,
    6 => GenericInference,
    7 => Flow,
    8 => FieldLifecycle,
    9 => ContextualDerivation,
    10 => PatternDecomposition,
});

record!(EvidenceSetV1 {
    ranges: Vec<SpanV1>,
    descriptions: Vec<Box<str>>,
});

tagged!(TypeKnowledgeV1 {
    0 => Known { ty: ArtifactTypeId, status: EvidenceStatusV1, origin: EvidenceOriginV1, provenance: EvidenceSetV1 },
    1 => Unknown { reason: crate::semantic::aggregates::UnknownReasonV1 },
    2 => Dynamic { reason: crate::semantic::aggregates::DynamicReasonV1 },
});

tagged!(ReturnContractValidationV1 {
    0 => NotApplicable,
    1 => Unchecked,
    2 => Satisfied { status: EvidenceStatusV1 },
    3 => Refuted,
    4 => Blocked,
    5 => DynamicBoundary,
});

tagged!(ImplementationKindV1 { 0 => Telos, 1 => Native, 2 => Foreign, 3 => Intrinsic });

// Native static descriptors carry borrowed data in telos-native-meta. The
// portable representation stores their complete symbolic content and key;
// semantic import must match both against the compatible native catalog.
tagged!(TypeExprSpecV1 {
    0 => Unknown,
    1 => Never,
    2 => SelfType,
    3 => Universe { owner: Box<str> },
    4 => Parameter { name: Box<str> },
    5 => Applied { origin: Box<TypeExprSpecV1>, arguments: Vec<TypeExprSpecV1> },
    6 => Union { members: Vec<TypeExprSpecV1> },
    7 => Tuple { tuple: ParameterTupleSpecV1 },
    8 => OpenCompletePack { elem: Box<TypeExprSpecV1> },
    9 => Member { subject: Box<TypeExprSpecV1>, name: Box<str> },
    10 => OpenTuple { positional_rest: Option<Box<TypeExprSpecV1>>, labeled_rest: Option<Box<TypeExprSpecV1>> },
});

record!(LabeledParameterSpecV1 { label: Box<str>, ty: Box<TypeExprSpecV1> });

record!(RestParameterSpecV1 { ty: Option<Box<TypeExprSpecV1>> });

record!(ParameterTupleSpecV1 {
    positional: Vec<TypeExprSpecV1>,
    labeled: Vec<LabeledParameterSpecV1>,
    rest: Option<RestParameterSpecV1>,
});

tagged!(NativeEffectV1 { 0 => Mutation, 1 => Io, 2 => Scheduling, 3 => Reflection, 4 => Nondeterminism, 5 => Blocking });

tagged!(EffectSpecV1 {
    0 => Unknown,
    1 => Pure,
    2 => Known { effects: Vec<NativeEffectV1> },
});

tagged!(RaisesSpecV1 {
    0 => Unknown,
    1 => Known { types: Vec<TypeExprSpecV1> },
});

record!(NativeSurfaceIdV1 {
    owner: Box<str>,
    side: u8,
    selector: Box<str>,
});

// V1 remains the frozen owner/side/selector wire identity used through V15.
record!(NativeSurfaceIdV2 {
    owner: Box<str>,
    side: u8,
    selector: Box<str>,
    arm: Box<str>,
});

fn read_native_surface_id(input: &mut Decode<'_>) -> Result<Option<NativeSurfaceIdV2>, ArtifactError> {
    if input.semantic_world_schema.is_some_and(|schema| schema < SEMANTIC_WORLD_SCHEMA_V16) {
        Ok(Option::<NativeSurfaceIdV1>::read(input)?.map(|legacy| NativeSurfaceIdV2 {
            owner: legacy.owner,
            side: legacy.side,
            selector: legacy.selector,
            arm: Box::default(),
        }))
    } else {
        Option::<NativeSurfaceIdV2>::read(input)
    }
}

record!(NativeLifecycleSpecV1 {
    since: Option<Box<str>>,
    deprecated_since: Option<Box<str>>,
    replacement: Option<Box<str>>,
});

// Declaration contract of one callable. Absence is not representable, so a
// reader can never infer `DeclaredConst` from a missing field.
tagged!(StaticCallContractV1 {
    0 => RuntimeOrdinary,
    1 => DeclaredConst,
});

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CallableSignatureRecordV1 {
    pub callable: StableCallableRef,
    pub owner: StableDeclarationRef,
    pub side: u8,
    pub selector: Box<str>,
    pub generics: Option<GenericSignatureV1>,
    pub parameters: Vec<CallableParameterV1>,
    pub declared_return: DeclaredTypeFactV1,
    pub return_validation: ReturnContractValidationV1,
    pub inferred_return: Option<TypeKnowledgeV1>,
    pub source: Option<EnumRequirementSourceV1>,
    pub implementation: ImplementationKindV1,
    pub native_id: Option<NativeSurfaceIdV2>,
    pub effects: EffectSpecV1,
    pub raises: RaisesSpecV1,
    pub flow: ReturnFlowV1,
    pub lifecycle: NativeLifecycleSpecV1,
    pub static_call_contract: StaticCallContractV1,
    /// Whether source or compiler metadata prevents replacement of this member.
    pub is_final: bool,
    /// Independent compiler ownership marker; it may coexist with `Native`.
    pub is_intrinsic: bool,
}

impl Wire for CallableSignatureRecordV1 {
    fn write(&self, out: &mut BinaryWriter) -> Result<(), ArtifactError> {
        self.callable.write(out)?;
        self.owner.write(out)?;
        self.side.write(out)?;
        self.selector.write(out)?;
        self.generics.write(out)?;
        self.parameters.write(out)?;
        self.declared_return.write(out)?;
        self.return_validation.write(out)?;
        self.inferred_return.write(out)?;
        self.source.write(out)?;
        self.implementation.write(out)?;
        if out.legacy_native_identity {
            match &self.native_id {
                None => 0u8.write(out)?,
                Some(native) => {
                    if !native.arm.is_empty() && !out.allow_legacy_typed_native {
                        return Err(invalid("typed native arms require semantic world schema V16"));
                    }
                    1u8.write(out)?;
                    native.owner.write(out)?;
                    native.side.write(out)?;
                    native.selector.write(out)?;
                }
            }
        } else {
            self.native_id.write(out)?;
        }
        self.effects.write(out)?;
        self.raises.write(out)?;
        self.flow.write(out)?;
        self.lifecycle.write(out)?;
        self.static_call_contract.write(out)?;
        if !out.legacy_v3_world {
            self.is_final.write(out)?;
            self.is_intrinsic.write(out)?;
        }
        Ok(())
    }

    fn read(input: &mut Decode<'_>) -> Result<Self, ArtifactError> {
        input.nested(|input| {
            let callable = StableCallableRef::read(input)?;
            let owner = StableDeclarationRef::read(input)?;
            let side = u8::read(input)?;
            let selector = Box::<str>::read(input)?;
            let generics = Option::<GenericSignatureV1>::read(input)?;
            let parameters = Vec::<CallableParameterV1>::read(input)?;
            let declared_return = DeclaredTypeFactV1::read(input)?;
            let return_validation = ReturnContractValidationV1::read(input)?;
            let inferred_return = Option::<TypeKnowledgeV1>::read(input)?;
            let source = Option::<EnumRequirementSourceV1>::read(input)?;
            let implementation = ImplementationKindV1::read(input)?;
            let native_id = read_native_surface_id(input)?;
            let effects = EffectSpecV1::read(input)?;
            let raises = RaisesSpecV1::read(input)?;
            let flow = ReturnFlowV1::read(input)?;
            let lifecycle = NativeLifecycleSpecV1::read(input)?;
            let static_call_contract = StaticCallContractV1::read(input)?;
            let (is_final, is_intrinsic) = if input.semantic_world_schema.is_some_and(|schema| schema >= SEMANTIC_WORLD_SCHEMA_V13) {
                (bool::read(input)?, bool::read(input)?)
            } else {
                (false, matches!(&implementation, ImplementationKindV1::Intrinsic))
            };
            Ok(Self {
                callable,
                owner,
                side,
                selector,
                generics,
                parameters,
                declared_return,
                return_validation,
                inferred_return,
                source,
                implementation,
                native_id,
                effects,
                raises,
                flow,
                lifecycle,
                static_call_contract,
                is_final,
                is_intrinsic,
            })
        })
    }
}

tagged!(CallableDefinitionOriginV1 {
    0 => PrimaryDeclaration,
    1 => InherentImpl { impl_id: StableImplRef },
    2 => ConformanceWitness { impl_id: StableImplRef },
});

tagged!(CallableDefinitionBodyProvenanceV1 {
    0 => SourceBody,
    1 => GeneratedDelegation { target_field: Box<str> },
    2 => GeneratedDataComponentProjection { owner: StableDeclarationRef, index: u32 },
});

record!(CoveringImplParameterBindingV1 {
    impl_parameter: ArtifactTypeParameterId,
    declaration_parameter: ArtifactTypeParameterId,
});

record!(CoveringImplSubstitutionV1 {
    impl_to_decl: Vec<CoveringImplParameterBindingV1>,
    decl_to_impl: Vec<CoveringImplParameterBindingV1>,
});

record!(InherentBodyContextV1 {
    generic_signature: Option<GenericSignatureV1>,
    covering: Option<CoveringImplSubstitutionV1>,
    source_target_head: ArtifactTypeId,
});

record!(CallableDefinitionRecordV1 {
    callable: StableCallableRef,
    origin: CallableDefinitionOriginV1,
    source_member_index: u32,
    signature: CallableSignatureRecordV1,
    body_provenance: CallableDefinitionBodyProvenanceV1,
    inherent_body_context: Option<InherentBodyContextV1>,
});

tagged!(CallableAnalysisStatusV1 {
    0 => Complete,
    1 => Partial,
    2 => Blocked,
    3 => Cancelled,
    4 => BudgetExceeded,
});

tagged!(CallableSuppressionCauseV1 { 0 => One { cause: u32 }, 1 => Multiple });

// InternalFailure remains ineligible while its incident owner has no callable wire row.
tagged!(CallableExpressionStatusV1 {
    0 => Ready,
    1 => Invalid { cause: u32 },
    2 => Suppressed { cause: CallableSuppressionCauseV1 },
    3 => Blocked { reason: CallableBlockReasonV1 },
    4 => DynamicBoundary { reason: crate::semantic::aggregates::DynamicReasonV1 },
    5 => Cancelled,
    6 => BudgetExceeded { report: CallableBudgetReportV1 },
});

tagged!(CallableBindingReadSafetyV1 {
    0 => ProvenInitialized,
    1 => DefinitelyUninitialized,
    2 => RuntimeCheckRequired,
});

// Query identities nested in callable facts have a callable-local portable
// contract. This is intentionally separate from the shared query-image wire:
// it serializes only owner identity, not cached query state or dependencies.
record!(CallableFieldRefV1 {
    owner: StableDeclarationRef,
    side: StableDispatchSide,
    name: Box<str>,
});

tagged!(CallableQueryOwnerV1 {
    0 => CallableSignature { callable: StableCallableRef },
    1 => FieldSignature { field: CallableFieldRefV1 },
    2 => GenericConformance { subject: TypeTermV1, trait_ref: TraitRefV1 },
    3 => TraitDispatchBucket { target_family: ConformanceTargetV1, selector: ExactSelectorV1, side: StableDispatchSide },
});

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum CallableBudgetKindV1 {
    Steps,
    RelationPairs,
    SccIterations,
    TypeDepth,
    DiagnosticNotes,
    ResidualNodes,
    StaticFuel,
    StaticSemanticBytes,
    StaticCallDepth,
}

impl Wire for CallableBudgetKindV1 {
    fn write(&self, out: &mut BinaryWriter) -> Result<(), ArtifactError> {
        out.write_u8(match self {
            Self::Steps => 0,
            Self::RelationPairs => 1,
            Self::SccIterations => 2,
            Self::TypeDepth => 3,
            Self::DiagnosticNotes => 4,
            Self::ResidualNodes => 5,
            Self::StaticFuel => 6,
            Self::StaticSemanticBytes => 7,
            Self::StaticCallDepth => 8,
        });
        Ok(())
    }

    fn read(input: &mut Decode<'_>) -> Result<Self, ArtifactError> {
        input.nested(|input| {
            let tag = input.reader.read_u8()?;
            Ok(match tag {
                0 => Self::Steps,
                1 => Self::RelationPairs,
                2 => Self::SccIterations,
                3 => Self::TypeDepth,
                4 => Self::DiagnosticNotes,
                5 => Self::ResidualNodes,
                6 if input.semantic_world_schema.is_some_and(|schema| schema >= SEMANTIC_WORLD_SCHEMA_V9) => Self::StaticFuel,
                7 if input.semantic_world_schema.is_some_and(|schema| schema >= SEMANTIC_WORLD_SCHEMA_V9) => Self::StaticSemanticBytes,
                8 if input.semantic_world_schema.is_some_and(|schema| schema >= SEMANTIC_WORLD_SCHEMA_V9) => Self::StaticCallDepth,
                _ => {
                    return Err(crate::CodecError::CorruptedData("invalid CallableBudgetKindV1 tag for semantic-world schema".into()).into());
                }
            })
        })
    }
}

record!(CallableBudgetReportV1 {
    kind: CallableBudgetKindV1,
    limit: u64,
    used: u64
});

tagged!(CallableBlockReasonV1 {
    0 => UnknownType { reason: UnknownReasonV1 },
    1 => UnresolvedDependency { project_source: Box<str>, module_path: Vec<Box<str>> },
    2 => InvalidAnnotation { diagnostic_code: Box<str> },
    3 => RecursiveFixpoint,
    4 => InferenceDidNotConverge,
    5 => OpaqueNative { message: Box<str> },
    6 => ReflectionBoundary,
    7 => UnavailableSemanticOwner { owner: CallableQueryOwnerV1 },
    8 => BudgetExceeded { report: CallableBudgetReportV1 },
    9 => SuppressedDependency,
});

tagged!(CallableBindingAssumptionBasisV1 {
    0 => MissingValueEvidence { reason: UnknownReasonV1 },
    1 => CallableParameterContract,
    2 => ContextualParameterContract,
    3 => DerivedEvidence { origin: EvidenceOriginV1 },
});

tagged!(CallableRefutationReasonV1 { 0 => IncompatibleNominal, 1 => TypeMismatch, 2 => UnionMemberMismatch });

tagged!(CallableBindingConsistencyV1 {
    0 => Unconstrained,
    1 => Validated,
    2 => Assumed { basis: CallableBindingAssumptionBasisV1 },
    3 => Refuted { actual: ArtifactTypeId, expected: ArtifactTypeId, reason: CallableRefutationReasonV1 },
    4 => DynamicBoundary { reason: Box<str> },
    5 => Blocked { reason: CallableBlockReasonV1 },
    6 => Cancelled,
    7 => BudgetExceeded { report: CallableBudgetReportV1 },
    8 => InternalFailure { message: Box<str> },
});

tagged!(CallableBindingContractOriginV1 {
    0 => SourceAnnotation,
    1 => InferredInitializer,
    2 => CallableParameter,
    3 => ContextualBlockParameter,
    4 => PatternBinding,
    5 => StaticParameter,
});

record!(CallableBindingContractV1 { ty: ArtifactTypeId, origin: CallableBindingContractOriginV1, source: Option<SpanV1> });

tagged!(CallableCausalInvalidityV1 { 0 => Clean, 1 => One { cause: u32 }, 2 => Multiple });

tagged!(CallableInitializationStateV1 { 0 => Uninitialized, 1 => MaybeInitialized, 2 => DefinitelyInitialized });

record!(CallableParameterIdentityV1 {
    callable: StableCallableRef,
    index: u32
});

tagged!(CallableGeneratedBindingReasonV1 { 0 => ImplicitReceiver });

tagged!(CallableBindingAuthorityV1 {
    0 => BodyLocalSource { site_owner: CallableAnalysisSourceOwnerV1, site_local: u32, declaration_range: SpanV1 },
    1 => BodyLocalGenerated { reason: CallableGeneratedBindingReasonV1 },
    2 => ModuleValue { module: StableModuleRef, name: String, import_binding: Option<u32> },
});

record!(ConstructorSuperInitializerV1 {
    call_range: SpanV1,
    initializer: StableCallableRef,
});

tagged!(CallableAnalysisSourceOwnerV1 {
    0 => Module { module: StableModuleRef },
    1 => Callable { callable: StableCallableRef },
});

record!(CallableBindingRowV1 {
    ordinal: u32,
    name: String,
    parameter: Option<CallableParameterIdentityV1>,
    range: SpanV1,
    contract: Option<CallableBindingContractV1>,
    current: TypeKnowledgeV1,
    denotation: Option<SemanticDenotationV1>,
    consistency: CallableBindingConsistencyV1,
    causal_invalidity: CallableCausalInvalidityV1,
    mutable: bool,
    initialization: CallableInitializationStateV1,
    version: u32,
    explanation: Option<u32>,
    authority: CallableBindingAuthorityV1,
});

record!(CallableExpressionRowV1 {
    ordinal: u32,
    range: SpanV1,
    knowledge: TypeKnowledgeV1,
    callable: Option<StableCallableRef>,
    conditional_dispatch: Option<ConditionalDispatchSelectionV1>,
    conditional_capability: Option<CallableConditionalSelectedCallCapabilityV1>,
    trait_dispatch: Option<Box<CallableTraitDispatchSiteV1>>,
    trait_dispatch_candidates: Option<Vec<CallableTraitDispatchCandidateV1>>,
    contextual_realization: Option<Box<CallableContextualRealizationV1>>,
    status: CallableExpressionStatusV1,
    causal_invalidity: CallableCausalInvalidityV1,
    explanation: Option<u32>,
    binding_read_safety: Option<CallableBindingReadSafetyV1>,
    binding_read: Option<u32>,
    binding_write: Option<u32>,
    denotation: Option<SemanticDenotationV1>,
    call_specialization: Option<CallableCallSpecializationV1>,
});

record!(CallableConditionalSelectedCallCapabilityV1 {
    selection: ConditionalDispatchSelectionV1,
    applicability: CallableInherentImplSpecializationV1,
});

/// Ordinal in the complete source trait header, including equality constraints.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct HeaderConstraintOrdinalV1(pub u32);

impl Wire for HeaderConstraintOrdinalV1 {
    fn write(&self, out: &mut BinaryWriter) -> Result<(), ArtifactError> {
        if out.legacy_pre_v75_world {
            return Err(invalid("header dispatch requires V75"));
        }
        self.0.write(out)
    }

    fn read(input: &mut Decode<'_>) -> Result<Self, ArtifactError> {
        if input.semantic_world_schema.is_some_and(|schema| schema < SEMANTIC_WORLD_SCHEMA_V75) {
            return Err(invalid("header dispatch requires V75"));
        }
        Ok(Self(u32::read(input)?))
    }
}

tagged!(CallableTraitDispatchSiteV1 {
    0 => AbstractRequirement { requirement: CallableRequirementIdentityV1 },
    1 => Evidenced { selection: CallableTraitDispatchSelectionV1 },
    2 => Assumed {
        conformance: GenericConformanceKeyV1,
        requirement: CallableRequirementIdentityV1,
        signature: CallableSignatureRecordV1
    },
    3 => Existential {
        trait_ref: TraitRefV1,
        requirement: CallableRequirementIdentityV1,
        signature: CallableSignatureRecordV1
    },
    4 => HeaderAssumed {
        ordinal: HeaderConstraintOrdinalV1,
        source: GenericConformanceKeyV1,
        instantiated: GenericConformanceKeyV1,
        requirement: CallableRequirementIdentityV1,
        signature: CallableSignatureRecordV1
    },
});

record!(CallableTraitDispatchSelectionV1 {
    source_head: StableConformanceHeadRefV1,
    exact_target: ArtifactTypeId,
    exact_trait_ref: TraitRefV1,
    requirement: CallableRequirementIdentityV1,
    callable: Option<StableCallableRef>,
    signature: CallableSignatureRecordV1,
    evidence: u32,
    selection: CallableRequirementSelectionV1,
    requirement_targets: Vec<CallableRequirementSelectionEntryV1>,
});

record!(CallableTraitDispatchCandidateV1 {
    source_head: StableConformanceHeadRefV1,
    exact_target: ArtifactTypeId,
    exact_trait_ref: TraitRefV1,
    requirement: CallableRequirementIdentityV1,
    signature: CallableSignatureRecordV1,
    evidence: u32,
    selection: CallableRequirementSelectionV1,
    requirement_targets: Vec<CallableRequirementSelectionEntryV1>,
    convergence: CallableTraitDispatchConvergenceV1,
});

tagged!(CallableTraitDispatchConvergenceV1 {
    0 => Inherent { callable: StableCallableRef },
    1 => ConditionalInherent { callable: StableCallableRef, implementation: StableImplRef, applicability_fingerprint: u64 },
    2 => DataComponent { owner: StableDeclarationRef, index: u32 },
    3 => ConformanceCallable { callable: StableCallableRef },
    4 => TraitDefault { callable: StableCallableRef, evidence_fingerprint: u64 },
});

tagged!(CallableRealizationCapabilityV1 {
    0 => Evidenced { selection: CallableTraitDispatchSelectionV1 },
    1 => Assumed {
        conformance: GenericConformanceKeyV1,
        requirement: CallableRequirementIdentityV1,
        signature: CallableSignatureRecordV1
    },
});

tagged!(CallableAlgebraicBasisAxisV1 { 0 => I, 1 => J, 2 => K });

tagged!(CallableRealizationCoefficientV1 {
    0 => One { scalar_type: ArtifactTypeId, capability: CallableRealizationCapabilityV1 },
    1 => IntegerLiteral { digits: Box<str>, radix: u32 },
    2 => FloatLiteral { bits: u64 },
    3 => Expression { expression: u32, scalar_type: ArtifactTypeId },
});

tagged!(CallableRealizationEvaluationV1 {
    0 => LiteralCoefficientThenAxis,
    1 => MultiplicativeIdentityThenSourceBasis,
    2 => SourceOperands { first: u32, second: u32, coefficient: u32, basis: u32 },
});

tagged!(CallableContextualRealizationOperationV1 {
    0 => Basis {
        basis_type: ArtifactTypeId,
        axis: CallableAlgebraicBasisAxisV1,
        coefficient: CallableRealizationCoefficientV1,
        evaluation: CallableRealizationEvaluationV1
    },
    1 => RealEmbedding { value: u32, scalar_type: ArtifactTypeId },
});

record!(CallableContextualRealizationV1 {
    source_expression: u32,
    source_range: SpanV1,
    source_type: ArtifactTypeId,
    target_type: ArtifactTypeId,
    operation: CallableContextualRealizationOperationV1,
    realization: CallableRealizationCapabilityV1,
});

/// Ordinal in the complete source trait header, including equality constraints.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct IterationHeaderOrdinalV1(pub u32);

impl Wire for IterationHeaderOrdinalV1 {
    fn write(&self, out: &mut BinaryWriter) -> Result<(), ArtifactError> {
        if out.legacy_pre_v76_world {
            return Err(invalid("header iteration requires V76"));
        }
        self.0.write(out)
    }

    fn read(input: &mut Decode<'_>) -> Result<Self, ArtifactError> {
        if input.semantic_world_schema.is_some_and(|schema| schema < SEMANTIC_WORLD_SCHEMA_V76) {
            return Err(invalid("header iteration requires V76"));
        }
        Ok(Self(u32::read(input)?))
    }
}

tagged!(CallableForIterationRequirementV1 {
    0 => Evidence {
        conformance: GenericConformanceKeyV1,
        evidence: u32,
        requirement: CallableRequirementIdentityV1,
        signature: CallableSignatureRecordV1
    },
    1 => AbstractRequirement {
        requirement: CallableRequirementIdentityV1,
        signature: CallableSignatureRecordV1
    },
    2 => HeaderAssumed {
        ordinal: IterationHeaderOrdinalV1,
        source: GenericConformanceKeyV1,
        instantiated: GenericConformanceKeyV1,
        requirement: CallableRequirementIdentityV1,
        signature: CallableSignatureRecordV1
    },
});

record!(CallableForIterationLaneV1 {
    expression: u32,
    source_range: SpanV1,
    source_type: ArtifactTypeId,
    item_type: ArtifactTypeId,
    iterator_type: ArtifactTypeId,
    iterator: CallableForIterationRequirementV1,
    next: CallableForIterationRequirementV1,
});

// Positional expansion has the same checked iteration payload. The callable
// owner retains it in a separate expression-keyed family from `for` lanes.
pub type CallablePositionalExpansionV1 = CallableForIterationLaneV1;

record!(CallableKnownInvalidPositionalExpansionV1 {
    expression: u32,
    source_range: SpanV1,
    source_type: ArtifactTypeId,
});

// Certified membership decision of one `is` / `is not` expression
// (type-tests.md). Lowering consumes it without re-solving membership.
#[allow(clippy::large_enum_variant)]
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum CallableTypeTestClassificationV1 {
    ProvenTrue,
    ProvenFalse,
    NominalAncestry {
        classes: Vec<StableDeclarationRef>,
    },
    Surface {
        classes: Vec<StableDeclarationRef>,
        surfaces: Vec<ArtifactTypeId>,
        viewer: StableModuleRef,
    },
    Reified {
        target: ArtifactTypeId,
        viewer: StableModuleRef,
    },
    RuntimeCarrier {
        binding: u32,
        carrier_type: ArtifactTypeId,
        bound: ArtifactTypeId,
        viewer: StableModuleRef,
    },
}

impl Wire for CallableTypeTestClassificationV1 {
    fn collection_limit(limits: &ValidationLimits) -> usize {
        limits.max_semantic_entries_per_family
    }

    fn write(&self, out: &mut BinaryWriter) -> Result<(), ArtifactError> {
        match self {
            Self::ProvenTrue => out.write_u8(0),
            Self::ProvenFalse => out.write_u8(1),
            Self::NominalAncestry { classes } => {
                out.write_u8(2);
                classes.write(out)?;
            }
            Self::Surface { classes, surfaces, viewer } => {
                out.write_u8(3);
                classes.write(out)?;
                surfaces.write(out)?;
                viewer.write(out)?;
            }
            Self::Reified { target, viewer } => {
                out.write_u8(4);
                target.write(out)?;
                viewer.write(out)?;
            }
            Self::RuntimeCarrier {
                binding,
                carrier_type,
                bound,
                viewer,
            } => {
                out.write_u8(5);
                binding.write(out)?;
                carrier_type.write(out)?;
                bound.write(out)?;
                viewer.write(out)?;
            }
        }
        Ok(())
    }

    fn read(input: &mut Decode<'_>) -> Result<Self, ArtifactError> {
        input.nested(|input| {
            let tag = input.reader.read_u8()?;
            Ok(match tag {
                0 => Self::ProvenTrue,
                1 => Self::ProvenFalse,
                2 => Self::NominalAncestry {
                    classes: Vec::<StableDeclarationRef>::read(input)?,
                },
                3 => Self::Surface {
                    classes: Vec::<StableDeclarationRef>::read(input)?,
                    surfaces: Vec::<ArtifactTypeId>::read(input)?,
                    viewer: StableModuleRef::read(input)?,
                },
                4 => Self::Reified {
                    target: ArtifactTypeId::read(input)?,
                    viewer: StableModuleRef::read(input)?,
                },
                5 if input.semantic_world_schema.is_some_and(|schema| schema >= SEMANTIC_WORLD_SCHEMA_V37) => Self::RuntimeCarrier {
                    binding: u32::read(input)?,
                    carrier_type: ArtifactTypeId::read(input)?,
                    bound: ArtifactTypeId::read(input)?,
                    viewer: StableModuleRef::read(input)?,
                },
                _ => {
                    return Err(crate::CodecError::CorruptedData("invalid CallableTypeTestClassificationV1 tag for semantic-world schema".into()).into());
                }
            })
        })
    }
}

record!(CallableTypeTestV1 {
    expression: u32,
    source_range: SpanV1,
    subject_type: Option<ArtifactTypeId>,
    target_type: ArtifactTypeId,
    negated: bool,
    classification: CallableTypeTestClassificationV1,
});

// Conversion of a value into `any Tr`. `Pack` carries a value of a concrete
// type, whose conformance to the trait is the pack's evidence; `Upcast` widens
// an existing `any Child` to `any Parent`; `Checked` (schema V80) proves a
// `Dynamic` value at runtime. Rows are keyed by the converted
// value's source range; lowering attaches by that range.
tagged!(CallableExistentialCoercionKindV1 {
    0 => Pack,
    1 => Upcast,
    2 => Checked,
});

record!(CallableExistentialCoercionV1 {
    source_range: SpanV1,
    subject_type: ArtifactTypeId,
    target_type: ArtifactTypeId,
    kind: CallableExistentialCoercionKindV1,
});

tagged!(CallableSequenceFamilyV1 {
    0 => List,
    1 => Array,
    2 => Vector,
});

tagged!(CallableSequenceConstructionV1 {
    0 => Fixed { element_count: u64 },
    1 => Expanded,
    2 => VectorIdentitySpread { source_range: SpanV1, extent: ArtifactTypeId },
});

tagged!(CallableSequenceExpansionV1 {
    0 => TuplePositionals { extent: ArtifactTypeId },
    1 => VectorStorage { extent: ArtifactTypeId },
});

record!(CallableSequenceExpansionEntryV1 {
    source_range: SpanV1,
    expansion: CallableSequenceExpansionV1,
});

record!(CallableSequenceLiteralV1 {
    expression: u32,
    source_range: SpanV1,
    family: CallableSequenceFamilyV1,
    result_type: ArtifactTypeId,
    element_type: ArtifactTypeId,
    extent: Option<ArtifactTypeId>,
    construction: CallableSequenceConstructionV1,
    exact_expansions: Vec<CallableSequenceExpansionEntryV1>,
});

record!(CallableAssociatedResolutionV1 {
    expression: u32,
    owner_form: ArtifactTypeId,
    lookup_owner: StableDeclarationRef,
    family: Option<AssociatedFamilyIdentityV1>,
    kind: CallableAssociatedResolutionKindV1,
});

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum CallableAssociatedResolutionKindV1 {
    TupleProjection {
        receiver: u32,
        named: bool,
        key: String,
        slot: CallableTupleAtSlotV1,
        value_type: ArtifactTypeId,
    },
    ExactValue {
        member: AssociatedMemberV1,
        value_type: ArtifactTypeId,
    },
    StaticInvoke {
        member: AssociatedMemberV1,
        target: InvocationTargetV1,
        result_type: ArtifactTypeId,
        argument_mapping: Option<Vec<u32>>,
    },
    VariantSlotRead {
        variant: StableVariantRef,
        index: u32,
        value_type: ArtifactTypeId,
    },
    DataExpansionField {
        logical_index: u32,
        value_type: ArtifactTypeId,
    },
}

impl Wire for CallableAssociatedResolutionKindV1 {
    fn write(&self, out: &mut BinaryWriter) -> Result<(), ArtifactError> {
        match self {
            Self::ExactValue { member, value_type } => {
                out.write_u8(0);
                member.write(out)?;
                value_type.write(out)
            }
            Self::StaticInvoke {
                member,
                target,
                result_type,
                argument_mapping,
            } => {
                out.write_u8(1);
                member.write(out)?;
                target.write(out)?;
                result_type.write(out)?;
                argument_mapping.write(out)
            }
            Self::VariantSlotRead { variant, index, value_type } => {
                out.write_u8(2);
                variant.write(out)?;
                index.write(out)?;
                value_type.write(out)
            }
            Self::TupleProjection {
                receiver,
                named,
                key,
                slot,
                value_type,
            } => {
                if out.legacy_v60_world {
                    return Err(invalid("Tuple projection requires semantic world V63"));
                }
                out.write_u8(4);
                receiver.write(out)?;
                named.write(out)?;
                key.write(out)?;
                slot.write(out)?;
                value_type.write(out)
            }
            Self::DataExpansionField { logical_index, value_type } => {
                out.write_u8(3);
                logical_index.write(out)?;
                value_type.write(out)
            }
        }
    }

    fn read(input: &mut Decode<'_>) -> Result<Self, ArtifactError> {
        input.nested(|input| {
            Ok(match input.reader.read_u8()? {
                0 => Self::ExactValue {
                    member: AssociatedMemberV1::read(input)?,
                    value_type: ArtifactTypeId::read(input)?,
                },
                1 => Self::StaticInvoke {
                    member: AssociatedMemberV1::read(input)?,
                    target: InvocationTargetV1::read(input)?,
                    result_type: ArtifactTypeId::read(input)?,
                    argument_mapping: Option::<Vec<u32>>::read(input)?,
                },
                2 => Self::VariantSlotRead {
                    variant: StableVariantRef::read(input)?,
                    index: u32::read(input)?,
                    value_type: ArtifactTypeId::read(input)?,
                },
                4 if input.semantic_world_schema.is_none_or(|schema| schema >= SEMANTIC_WORLD_SCHEMA_V63) => Self::TupleProjection {
                    receiver: u32::read(input)?,
                    named: bool::read(input)?,
                    key: String::read(input)?,
                    slot: CallableTupleAtSlotV1::read(input)?,
                    value_type: ArtifactTypeId::read(input)?,
                },
                3 if input.semantic_world_schema.is_none_or(|schema| schema >= SEMANTIC_WORLD_SCHEMA_V47) => Self::DataExpansionField {
                    logical_index: u32::read(input)?,
                    value_type: ArtifactTypeId::read(input)?,
                },
                _ => return Err(crate::CodecError::CorruptedData("invalid CallableAssociatedResolutionKindV1 tag for semantic-world schema".into()).into()),
            })
        })
    }
}

fn nominal_data_expansion_field_is_valid(
    structural: StructuralValidationAuthority<'_>,
    type_graph: &crate::semantic::type_store::TypeGraphV1,
    owner: &StableDeclarationRef,
    family: Option<&AssociatedFamilyIdentityV1>,
    owner_form: &crate::semantic::type_store::TypeV1,
    logical_index: u32,
    value_type: ArtifactTypeId,
) -> bool {
    use crate::semantic::aggregates::{DataProductContributionV1, DataShapeV1, DeclaredTypeStateV1, ExpansionModeV1, TypeTermV1};
    use crate::semantic::type_store::{FieldKeyV1, PresenceV1, RowTailV1, StaticArgumentV1, TypeV1};

    if family.is_some() {
        return false;
    }
    let Some(data) = structural
        .data_contracts()
        .iter()
        .find(|data| &data.owner == owner && data.shape == DataShapeV1::Record)
    else {
        return false;
    };
    let Some(signature) = data.generic_signature.as_ref() else {
        return false;
    };
    let TypeV1::Applied { origin, arguments } = owner_form else {
        return false;
    };
    if *origin != data.root_form || arguments.len() != signature.parameters.len() {
        return false;
    }
    if !type_graph
        .types
        .get(origin.0 as usize)
        .is_some_and(|entry| matches!(&entry.form, TypeV1::Nominal { declaration } if declaration == owner))
    {
        return false;
    }

    let argument_for_parameter = |parameter| {
        signature
            .parameters
            .iter()
            .position(|candidate| *candidate == parameter)
            .and_then(|index| arguments.get(index))
    };

    let expansion_row = |operand: &crate::semantic::aggregates::DeclaredTypeFactV1| {
        let DeclaredTypeStateV1::Known {
            term: TypeTermV1::Canonical { ty },
        } = &operand.state
        else {
            return None;
        };
        let TypeV1::Record { row } = &type_graph.types.get(ty.0 as usize)?.form else {
            return None;
        };
        let template = type_graph.rows.get(row.0 as usize)?;
        if !template.fields.is_empty() {
            return None;
        }
        match template.tail {
            RowTailV1::Closed => Some(*row),
            RowTailV1::Parameter { parameter } => match argument_for_parameter(parameter)? {
                StaticArgumentV1::RecordRow { row } => Some(*row),
                _ => None,
            },
            _ => None,
        }
    };

    let mut next_logical = 0u32;
    let mut labels = std::collections::HashSet::<&str>::new();
    for contribution in &data.shape_contributions {
        match contribution {
            DataProductContributionV1::Component { component } => {
                let label = component.external_label.as_deref().unwrap_or(component.local_name.as_ref());
                if !labels.insert(label) {
                    return false;
                }
                if next_logical == logical_index {
                    return false;
                }
                next_logical = match next_logical.checked_add(1) {
                    Some(next) => next,
                    None => return false,
                };
            }
            DataProductContributionV1::Expansion { mode, operand } => {
                if *mode != ExpansionModeV1::Labeled {
                    return false;
                }
                let Some(row) = expansion_row(operand) else {
                    return false;
                };
                let Some(row) = type_graph.rows.get(row.0 as usize) else {
                    return false;
                };
                if !matches!(row.tail, RowTailV1::Closed) {
                    return false;
                }
                for field in &row.fields {
                    let FieldKeyV1::Symbol { value: label } = &field.key else {
                        return false;
                    };
                    if !labels.insert(label.as_str()) || field.presence != PresenceV1::Required {
                        return false;
                    }
                    if next_logical == logical_index {
                        return field.ty == value_type;
                    }
                    next_logical = match next_logical.checked_add(1) {
                        Some(next) => next,
                        None => return false,
                    };
                }
            }
        }
    }
    false
}

fn closed_record_field_is_valid(
    type_graph: &crate::semantic::type_store::TypeGraphV1,
    owner: &StableDeclarationRef,
    family: Option<&AssociatedFamilyIdentityV1>,
    owner_form: &crate::semantic::type_store::TypeV1,
    logical_index: u32,
    value_type: ArtifactTypeId,
) -> bool {
    use crate::semantic::type_store::{FieldKeyV1, PresenceV1, RowTailV1, TypeV1};
    let project_is_universe = matches!(&owner.module.project, StableProjectRef::Builtin { namespace, version }
        if namespace.as_ref() == telos_common::identity::BUILTIN_UNIVERSE.namespace
            && version.as_ref() == telos_common::identity::BUILTIN_UNIVERSE.version);
    let row = match owner_form {
        TypeV1::Record { row } => *row,
        TypeV1::Applied { origin, arguments } => {
            let Some(origin) = type_graph.types.get(origin.0 as usize) else {
                return false;
            };
            let TypeV1::Nominal { declaration } = &origin.form else {
                return false;
            };
            if declaration != owner {
                return false;
            }
            match arguments.as_slice() {
                [crate::semantic::type_store::StaticArgumentV1::RecordRow { row }] => *row,
                _ => return false,
            }
        }
        _ => return false,
    };
    let Some(row) = type_graph.rows.get(row.0 as usize) else {
        return false;
    };
    project_is_universe
        && owner.module.path.iter().map(AsRef::as_ref).eq(["record"])
        && owner.path.iter().map(AsRef::as_ref).eq(["Record"])
        && family.is_none()
        && matches!(row.tail, RowTailV1::Closed)
        && row
            .fields
            .get(logical_index as usize)
            .is_some_and(|field| matches!(field.key, FieldKeyV1::Symbol { .. }) && field.presence == PresenceV1::Required && field.ty == value_type)
}

fn closed_pack_field_is_valid(
    owner: &StableDeclarationRef,
    family: Option<&AssociatedFamilyIdentityV1>,
    owner_form: &crate::semantic::type_store::TypeV1,
    logical_index: u32,
    value_type: ArtifactTypeId,
) -> bool {
    use crate::semantic::type_store::{TupleRemainderV1, TypeV1};
    let project_is_universe = matches!(&owner.module.project, StableProjectRef::Builtin { namespace, version }
        if namespace.as_ref() == telos_common::identity::BUILTIN_UNIVERSE.namespace
            && version.as_ref() == telos_common::identity::BUILTIN_UNIVERSE.version);
    let TypeV1::Pack { pack } = owner_form else { return false };
    project_is_universe
        && owner.module.path.iter().map(AsRef::as_ref).eq(["pack"])
        && owner.path.iter().map(AsRef::as_ref).eq(["Pack"])
        && family.is_none()
        && matches!(pack.positionals, TupleRemainderV1::None)
        && matches!(pack.labeled, TupleRemainderV1::None)
        && pack
            .elements
            .get(logical_index as usize)
            .is_some_and(|element| element.label.is_some() && element.ty == value_type)
}

tagged!(CallableFamilyMemberKindV1 {
    0 => Value,
    1 => Callable,
});

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CallableBoundBehavioralMemberV1 {
    pub operation: FamilyOperationShapeV1,
    pub member_kind: CallableFamilyMemberKindV1,
    pub target: InvocationTargetV1,
    pub callable_type: ArtifactTypeId,
    pub conditional: Option<ConditionalDispatchSelectionV1>,
    pub conditional_capability: Option<CallableConditionalSelectedCallCapabilityV1>,
    pub trait_dispatch: Option<CallableTraitDispatchSiteV1>,
}

impl Wire for CallableBoundBehavioralMemberV1 {
    fn write(&self, out: &mut BinaryWriter) -> Result<(), ArtifactError> {
        self.operation.write(out)?;
        self.member_kind.write(out)?;
        self.target.write(out)?;
        self.callable_type.write(out)?;
        self.conditional.write(out)?;
        self.conditional_capability.write(out)?;
        self.trait_dispatch.write(out)
    }

    fn read(input: &mut Decode<'_>) -> Result<Self, ArtifactError> {
        input.nested(|input| {
            let operation = FamilyOperationShapeV1::read(input)?;
            let member_kind = CallableFamilyMemberKindV1::read(input)?;
            let target = InvocationTargetV1::read(input)?;
            let callable_type = ArtifactTypeId::read(input)?;
            let conditional = Option::<ConditionalDispatchSelectionV1>::read(input)?;
            let conditional_capability = Option::<CallableConditionalSelectedCallCapabilityV1>::read(input)?;
            let trait_dispatch = match input.semantic_world_schema {
                Some(schema) if schema < SEMANTIC_WORLD_SCHEMA_V28 => {
                    Option::<CallableTraitDispatchSelectionV1>::read(input)?.map(|selection| CallableTraitDispatchSiteV1::Evidenced { selection })
                }
                _ => Option::<CallableTraitDispatchSiteV1>::read(input)?,
            };
            Ok(Self {
                operation,
                member_kind,
                target,
                callable_type,
                conditional,
                conditional_capability,
                trait_dispatch,
            })
        })
    }
}

record!(CallableSpecializedAssociatedMemberV1 {
    member: AssociatedMemberV1,
    operation: FamilyOperationShapeV1,
    value_type: ArtifactTypeId,
    target: Option<InvocationTargetV1>,
});

tagged!(CallableReferenceAssociatedKindV1 {
    0 => ExactCallable {
        member: AssociatedMemberV1,
        target: InvocationTargetV1,
        callable_type: ArtifactTypeId
    },
    1 => Family {
        family_type: ArtifactTypeId,
        members: Vec<CallableSpecializedAssociatedMemberV1>
    },
});

record!(CallableReferenceAssociatedResolutionV1 {
    owner_form: ArtifactTypeId,
    lookup_owner: StableDeclarationRef,
    family: Option<AssociatedFamilyIdentityV1>,
    kind: CallableReferenceAssociatedKindV1,
});

tagged!(CallableReferenceResolutionKindV1 {
    0 => BoundFamily {
        family_type: ArtifactTypeId,
        spec: BehavioralFamilySpecV1,
        members: Vec<CallableBoundBehavioralMemberV1>
    },
    1 => Associated {
        resolution: CallableReferenceAssociatedResolutionV1
    },
    2 => UnboundFamily {
        receiver_type: ArtifactTypeId,
        protocol_type: ArtifactTypeId,
        callable_type: Option<ArtifactTypeId>,
        spec: BehavioralFamilySpecV1,
        members: Vec<CallableBoundBehavioralMemberV1>
    },
});

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CallableReferenceResolutionV1 {
    pub expression: u32,
    pub kind: CallableReferenceResolutionKindV1,
}

impl Wire for CallableReferenceResolutionV1 {
    fn write(&self, out: &mut BinaryWriter) -> Result<(), ArtifactError> {
        self.expression.write(out)?;
        self.kind.write(out)
    }

    fn read(input: &mut Decode<'_>) -> Result<Self, ArtifactError> {
        input.nested(|input| {
            let expression = u32::read(input)?;
            let kind = match input.semantic_world_schema {
                Some(schema) if schema < SEMANTIC_WORLD_SCHEMA_V22 => {
                    let family_type = ArtifactTypeId::read(input)?;
                    let spec = BehavioralFamilySpecV1::read(input)?;
                    let members = Vec::<CallableBoundBehavioralMemberV1>::read(input)?;
                    CallableReferenceResolutionKindV1::BoundFamily { family_type, spec, members }
                }
                _ => CallableReferenceResolutionKindV1::read(input)?,
            };
            Ok(Self { expression, kind })
        })
    }
}

tagged!(CallableFamilyApplicationKindV1 {
    0 => Associated,
    1 => Behavioral,
});

record!(CallableFamilyApplicationCandidateV1 {
    operation: FamilyOperationShapeV1,
    target: Option<InvocationTargetV1>,
    callable_type: ArtifactTypeId,
});

tagged!(CallableFamilyApplicationSelectionV1 {
    0 => Static {
        operation: FamilyOperationShapeV1,
        target: Option<InvocationTargetV1>,
        callable_type: ArtifactTypeId,
        result_type: ArtifactTypeId
    },
    1 => Dynamic {
        candidates: Vec<CallableFamilyApplicationCandidateV1>,
        result_type: Option<ArtifactTypeId>
    },
    2 => StaticSelected {
        selector: ExactSelectorV1,
        operation: FamilyOperationShapeV1,
        target: Option<InvocationTargetV1>,
        callable_type: ArtifactTypeId,
        result_type: ArtifactTypeId
    },
    3 => DynamicSelected {
        selector: ExactSelectorV1,
        candidates: Vec<CallableFamilyApplicationCandidateV1>,
        result_type: Option<ArtifactTypeId>
    },
});

record!(CallableFamilyApplicationV1 {
    expression: u32,
    family_type: ArtifactTypeId,
    kind: CallableFamilyApplicationKindV1,
    selection: CallableFamilyApplicationSelectionV1,
});

record!(CallableFlowBindingSummaryV1 {
    binding: u32,
    knowledge: TypeKnowledgeV1,
    contract: Option<CallableBindingContractV1>,
    consistency: CallableBindingConsistencyV1,
    mutable: bool,
    initialization: CallableInitializationStateV1,
});

tagged!(CallableFieldContractValidityV1 {
    0 => Unchecked,
    1 => Validated,
    2 => Assumed,
    3 => Refuted,
    4 => Blocked { reason: CallableBlockReasonV1 },
    5 => DynamicBoundary { reason: Box<str> },
});

record!(CallableFlowFieldSummaryV1 {
    field: StaticFieldDependencyV1,
    contract: TypeKnowledgeV1,
    current: TypeKnowledgeV1,
    initialization: CallableInitializationStateV1,
    validity: CallableFieldContractValidityV1,
    causal_invalidity: CallableCausalInvalidityV1,
});

record!(CallableFlowStateSummaryV1 {
    bindings: Vec<CallableFlowBindingSummaryV1>,
    fields: Vec<CallableFlowFieldSummaryV1>,
    fact_count: u64,
});

record!(CallableNormalReturnV1 {
    knowledge: TypeKnowledgeV1,
    flow: CallableFlowStateSummaryV1,
    status: CallableExpressionStatusV1,
    causal_invalidity: CallableCausalInvalidityV1,
    direct_result_dependency: Option<StableCallableRef>,
});

record!(CallableStaticArgumentBindingV1 {
    parameter: ArtifactTypeParameterId,
    argument: StaticArgumentV1,
});

record!(CallableCallSpecializationV1 {
    callable: StableCallableRef,
    bindings: Vec<CallableStaticArgumentBindingV1>,
    conformances: Vec<CallableGenericCallConformanceBindingV1>,
});

record!(GenericConformanceKeyV1 {
    subject: TypeTermV1,
    trait_ref: TraitRefV1,
});

record!(CallableGenericCallConformanceBindingV1 {
    callee_conformance: GenericConformanceKeyV1,
    source: CallableGenericCallConformanceSourceV1,
});

tagged!(CallableGenericCallConformanceSourceV1 {
    0 => Exact { evidence: u32 },
    1 => Forwarded { caller_conformance: GenericConformanceKeyV1 },
    2 => Derived { evidence: u32 },
    3 => CompilerDerived { evidence: u32 },
});

// Evidence ordinals are local to one CallableAnalysisRecordV1 and are never
// semantic identities. Recursive proof edges are represented as ordinals so
// the validator can bound and reject cyclic graphs before native construction.
tagged!(CallableConformanceEvidenceNodeV1 {
    0 => Exact { evidence: CallableExactConformanceEvidenceV1 },
    1 => Assumed { key: GenericConformanceKeyV1, owner: crate::semantic::type_store::ParameterOwnerV1 },
    2 => Derived { evidence: CallableDerivedConformanceEvidenceV1 },
    3 => CompilerDerived { evidence: CallableCompilerDerivedConformanceEvidenceV1 },
});

record!(CallableExactConformanceEvidenceV1 {
    source_head: StableConformanceHeadRefV1,
    exact_target: ArtifactTypeId,
    exact_trait_ref: TraitRefV1,
    impl_environment: CallableTypeEnvironmentV1,
    requirement_views: Vec<CallableRequirementViewV1>,
    requirements: Vec<CallableRequirementSelectionEntryV1>,
    associated_types: Vec<CallableExactAssociatedTypeBindingV1>,
    trait_header_contract: Vec<crate::semantic::aggregates::GenericConstraintV1>,
    trait_header_conformance_proofs: Option<Vec<CallableGenericConformanceProofRefV1>>,
});

record!(CallableTypeEnvironmentV1 {
    bindings: Vec<CallableStaticArgumentBindingV1>,
    self_binding: Option<ArtifactTypeId>,
});

record!(CallableGenericConformanceProofRefV1 {
    key: GenericConformanceKeyV1,
    evidence: u32,
});

record!(CallableRequirementIdentityV1 {
    owner: StableDeclarationRef,
    selector: Box<str>,
    side: u8,
});

record!(CallableAssociatedTypeRequirementIdentityV1 {
    owner: StableDeclarationRef,
    index: u32,
});

record!(CallableRequirementViewV1 {
    requirement: CallableRequirementIdentityV1,
    callable: StableCallableRef,
    signature: CallableSignatureRecordV1,
    visibility: crate::semantic::aggregates::VisibilityV1,
    default_callable: Option<StableCallableRef>,
});

record!(CallableRequirementSelectionEntryV1 {
    requirement: CallableRequirementIdentityV1,
    selection: CallableRequirementSelectionV1,
});

tagged!(CallableRequirementSelectionV1 {
    0 => ConformanceCallable { callable: StableCallableRef },
    1 => InherentCallable {
        callable: StableCallableRef,
        conditional_impl: Option<StableImplRef>,
        applicability: Option<CallableInherentImplSpecializationV1>
    },
    2 => ConditionalInherent {
        candidate: CallableEffectiveInherentWitnessV1,
        pending: CallableConformanceCompletenessV1,
        fallback: Option<Box<CallableRequirementSelectionV1>>
    },
    3 => DataComponent { owner: StableDeclarationRef, index: u32, specialized_type: ArtifactTypeId },
    4 => TraitDefault { callable: StableCallableRef },
});

record!(CallableInherentImplSpecializationV1 {
    impl_id: StableImplRef,
    receiver: ArtifactTypeId,
    owner_view: ArtifactTypeId,
    bindings: Vec<CallableTypeBindingV1>,
    environment: CallableTypeEnvironmentV1,
    conformance_provenance: Option<Vec<CallableGenericCallConformanceBindingV1>>,
});

record!(CallableTypeBindingV1 {
    parameter: ArtifactTypeParameterId,
    ty: ArtifactTypeId,
});

record!(CallableEffectiveInherentWitnessV1 {
    callable: StableCallableRef,
    signature: CallableSignatureRecordV1,
    visibility: crate::semantic::aggregates::VisibilityV1,
    owner: StableDeclarationRef,
    conditional_impl: Option<StableImplRef>,
    applicability: Option<CallableInherentImplSpecializationV1>,
    conditional_domain: Option<CallableInherentImplDomainV1>,
});

record!(CallableInherentImplDomainV1 {
    impl_id: StableImplRef,
    target: CallableInherentImplTargetV1,
    head_type: ArtifactTypeId,
    generic_signature: Option<crate::semantic::aggregates::GenericSignatureV1>,
    constraints: Vec<crate::semantic::aggregates::GenericConstraintV1>,
});

tagged!(CallableInherentImplTargetV1 {
    0 => Declaration { declaration: StableDeclarationRef },
    1 => ExactEnumCase { variant: StableVariantRef },
});

record!(CallableExactAssociatedTypeBindingV1 {
    requirement: CallableAssociatedTypeRequirementIdentityV1,
    value: CallableAssociatedTypeBindingValueV1,
    source_impl: StableImplRef,
    source: EnumRequirementSourceV1,
});

record!(CallableAssociatedTypeBindingTemplateV1 {
    requirement: CallableAssociatedTypeRequirementIdentityV1,
    value: CallableAssociatedTypeBindingValueV1,
    source_impl: StableImplRef,
    source: EnumRequirementSourceV1,
});

tagged!(CallableAssociatedTypeBindingValueV1 {
    0 => Type { ty: ArtifactTypeId },
    1 => Dynamic,
});

record!(CallableAssociatedTypeBindingFailureV1 {
    kind: CallableAssociatedTypeBindingFailureKindV1,
    name: Box<str>,
    reason: Box<str>,
    source: EnumRequirementSourceV1,
    requirement: Option<CallableAssociatedTypeRequirementIdentityV1>,
});

tagged!(CallableAssociatedTypeBindingFailureKindV1 {
    0 => Missing,
    1 => Duplicate,
    2 => Unknown,
    3 => Invalid,
});

record!(CallableConformanceAssociatedTypePlanV1 {
    impl_id: StableImplRef,
    bindings: Vec<CallableAssociatedTypeBindingTemplateV1>,
    failures: Vec<CallableAssociatedTypeBindingFailureV1>,
    diagnostics: Vec<CallableEvidenceDiagnosticV1>,
});

tagged!(CallableConformanceCompletenessV1 {
    0 => Complete,
    1 => Incomplete { failures: Vec<CallableConformanceFailureV1> },
    2 => Unknown { reason: crate::semantic::aggregates::UnknownReasonV1 },
    3 => Blocked { reason: CallableBlockReasonV1 },
    4 => Dynamic { reason: Box<str> },
    5 => Cancelled,
    6 => BudgetExceeded { report: CallableBudgetReportV1 },
    7 => InternalFailure { message: Box<str> },
});

tagged!(CallableConformanceFailureV1 {
    0 => Behavioral { requirement: CallableRequirementIdentityV1, reason: Box<str> },
    1 => AssociatedType { failure: CallableAssociatedTypeBindingFailureV1 },
});

record!(CallableDerivedConformanceEvidenceV1 {
    origin: CallableDerivedConformanceOriginV1,
    impl_bindings: Vec<CallableStaticArgumentBindingV1>,
    nested: Vec<CallableNestedGenericEvidenceV1>,
});

tagged!(CallableDerivedConformanceOriginV1 {
    0 => ConditionalSource { exact_source: u32 },
    1 => GuardedRule {
        rule: CallableDerivedConformanceRuleV1,
        exact_subject: ArtifactTypeId,
        exact_trait_ref: TraitRefV1
    },
});

record!(CallableDerivedConformanceRuleV1 {
    head_id: StableConformanceHeadRefV1,
    source_module: StableModuleRef,
    target_parameter: ArtifactTypeParameterId,
    target_template: ArtifactTypeId,
    trait_ref: TraitRefV1,
    generic_signature: crate::semantic::aggregates::GenericSignatureV1,
    associated_type_plan: CallableConformanceAssociatedTypePlanV1,
    requirement_views: Vec<CallableRequirementViewV1>,
    requirements: Vec<CallableRequirementSelectionEntryV1>,
    source: EnumRequirementSourceV1,
});

record!(DerivedConformanceRuleRecordV1 {
    rule: CallableDerivedConformanceRuleV1,
    conformance_evidence: Vec<CallableConformanceEvidenceNodeV1>,
});

tagged!(CallableNestedGenericEvidenceV1 {
    0 => Conformance { evidence: u32 },
    1 => Equivalent,
    2 => Subtype,
});

record!(CallableCompilerDerivedConformanceEvidenceV1 {
    key: GenericConformanceKeyV1,
    kind: CallableCompilerDerivedConformanceKindV1,
    classification: CallableStructuralClassificationV1,
});

tagged!(CallableCompilerDerivedConformanceKindV1 {
    0 => Product,
    1 => OrderedProduct,
    2 => UnorderedProduct,
    3 => Sum,
    4 => Behavioral,
    5 => Protocol,
});

tagged!(CallableStructuralClassificationV1 {
    0 => Unsupported,
    1 => OrderedProduct { form: CallableOrderedProductFormV1 },
    2 => UnorderedProduct { form: CallableUnorderedProductFormV1 },
    3 => Sum { owner: StableDeclarationRef },
});

tagged!(CallableOrderedProductFormV1 {
    0 => Unit,
    1 => Tuple,
    2 => TupleFromPacks,
    3 => Pack,
    4 => PackFromPacks,
    5 => Data { owner: StableDeclarationRef },
});

tagged!(CallableUnorderedProductFormV1 {
    0 => Record,
    1 => Data { owner: StableDeclarationRef },
});

record!(CallableEvidenceDiagnosticV1 {
    code: Box<str>,
    severity: CallableDiagnosticSeverityV1,
    message: Box<str>,
    primary: EnumRequirementSourceV1,
    primary_range: SpanV1,
    labels: Vec<CallableEvidenceDiagnosticLabelV1>,
    notes: Vec<Box<str>>,
    helps: Vec<Box<str>>,
    guidance: Vec<CallableEvidenceDiagnosticGuidanceV1>,
    explanations: Vec<CallableEvidenceExplanationRefV1>,
    fixes: Vec<CallableEvidenceDiagnosticFixV1>,
    root_cause: Option<u32>,
});

tagged!(CallableDiagnosticSeverityV1 {
    0 => Error,
    1 => Warning,
    2 => Information,
    3 => Hint,
});

record!(CallableEvidenceDiagnosticLabelV1 {
    source: EnumRequirementSourceV1,
    range: SpanV1,
    message: Box<str>,
});

tagged!(CallableEvidenceDiagnosticGuidanceV1 {
    0 => ChangeAnnotation { range: SpanV1, ty: ArtifactTypeId },
    1 => SupplyAssignableValue { expected: ArtifactTypeId },
    2 => UseCallableShape { callable: StableCallableRef },
    3 => EstablishTypeEvidence { range: SpanV1, expected: Option<ArtifactTypeId> },
    4 => ResolveGenericParameter { parameter: ArtifactTypeParameterId },
});

record!(CallableEvidenceExplanationRefV1 {
    callable: StableCallableRef,
    ordinal: u32,
});

record!(CallableEvidenceDiagnosticFixV1 {
    message: Box<str>,
    replacement: Option<CallableEvidenceDiagnosticReplacementV1>,
});

record!(CallableEvidenceDiagnosticReplacementV1 {
    range: SpanV1,
    text: Box<str>,
});

tagged!(CallableFlowNodeKindV1 {
    0 => Entry,
    1 => Exit,
    2 => Statement { index: u32 },
    3 => BranchCondition,
    4 => LoopHeader,
    5 => Join,
    6 => Throw,
    7 => Unreachable,
});

tagged!(CallableFlowEdgeKindV1 {
    0 => Normal,
    1 => TrueBranch,
    2 => FalseBranch,
    3 => BackEdge,
    4 => Break,
    5 => Continue,
    6 => Return,
    7 => Throw,
    8 => Unreachable,
});

record!(CallableFlowNodeV1 {
    kind: CallableFlowNodeKindV1,
    range: SpanV1,
});

record!(CallableFlowEdgeV1 {
    source: u32,
    target: u32,
    kind: CallableFlowEdgeKindV1,
});

// Flow graph rows are sorted by owner-local ordinal. Edges reconstruct node
// predecessor/successor indexes in edge-ordinal order from canonical endpoints.
record!(CallableFlowGraphV1 {
    nodes: Vec<CallableFlowNodeV1>,
    edges: Vec<CallableFlowEdgeV1>,
    entry: Option<u32>,
    exits: Vec<u32>,
});

record!(CallableAnalysisRecordV1 {
    callable: StableCallableRef,
    body_source_owner: Option<CallableAnalysisSourceOwnerV1>,
    body_range: SpanV1,
    status: CallableAnalysisStatusV1,
    exits_unreachable: bool,
    flow_graph: CallableFlowGraphV1,
    constructor_super_initializer: Option<ConstructorSuperInitializerV1>,
    expressions: Vec<CallableExpressionRowV1>,
    conformance_evidence: Vec<CallableConformanceEvidenceNodeV1>,
    bindings: Vec<CallableBindingRowV1>,
    for_iteration_lanes: Vec<CallableForIterationLaneV1>,
    positional_expansions: Vec<CallablePositionalExpansionV1>,
    known_invalid_positional_expansions: Vec<CallableKnownInvalidPositionalExpansionV1>,
    type_tests: Vec<CallableTypeTestV1>,
    existential_coercions: Vec<CallableExistentialCoercionV1>,
    sequence_literals: Vec<CallableSequenceLiteralV1>,
    associated_resolutions: Vec<CallableAssociatedResolutionV1>,
    callable_reference_resolutions: Vec<CallableReferenceResolutionV1>,
    family_applications: Vec<CallableFamilyApplicationV1>,
    local_proof_graph: Option<CallableProofGraphV1>,
    match_resolutions: Vec<CallableMatchResolutionV1>,
    pattern_site_resolutions: Vec<CallablePatternSiteResolutionV1>,
    entry_flow: CallableFlowStateSummaryV1,
    normal_returns: Vec<CallableNormalReturnV1>,
    throws: Vec<CallableFlowStateSummaryV1>,
    return_validation: ReturnContractValidationV1,
    explanations: Vec<CallableExplanationNodeV1>,
    return_explanation: Option<u32>,
    diagnostic_cause_count: u32,
    diagnostics: Vec<CallableEvidenceDiagnosticV1>,
    dependencies: Vec<StableCallableRef>,
    semantic_dependencies: Vec<StaticSemanticDependencyV1>,
    match_test_resolutions: CallableMatchTestTableV1,
});

tagged!(DependencyPhaseV1 {
    0 => InterfaceOnly,
    1 => Runtime,
});

tagged!(PhaseEvidenceCoverageV1 {
    0 => Full,
    1 => Incomplete,
});

record!(ImportPhaseSummaryV1 {
    phase: DependencyPhaseV1,
    observed: bool,
});

record!(ModuleImportPhaseBindingV1 {
    binding: u32,
    summary: ImportPhaseSummaryV1,
});

record!(ModuleImportPhaseProductV1 {
    module: StableModuleRef,
    bindings: Vec<ModuleImportPhaseBindingV1>,
    site_binding_counts: Vec<u32>,
    coverage: PhaseEvidenceCoverageV1,
});

impl ModuleImportPhaseProductV1 {
    /// Total expanded binding count represented by `site_binding_counts`.
    pub fn expanded_binding_count(&self) -> Result<u32, ArtifactError> {
        self.site_binding_counts.iter().try_fold(0u32, |acc, &count| {
            acc.checked_add(count).ok_or_else(|| invalid("expanded import binding count exceeds u32"))
        })
    }

    /// Maps `(site, local)` to the module-relative binding ordinal using `site_binding_counts`.
    pub fn expanded_binding_ordinal(&self, site: u32, local: u32) -> Result<Option<u32>, ArtifactError> {
        let mut base = 0u32;
        for (site_index, &count) in self.site_binding_counts.iter().enumerate() {
            let site_index = u32::try_from(site_index).map_err(|_| invalid("source import site ordinal exceeds u32"))?;
            if site_index == site {
                return if local < count {
                    base.checked_add(local)
                        .map(Some)
                        .ok_or_else(|| invalid("source import binding ordinal exceeds u32"))
                } else {
                    Ok(None)
                };
            }
            base = base.checked_add(count).ok_or_else(|| invalid("source import binding ordinal exceeds u32"))?;
        }
        Ok(None)
    }

    /// Decodes a module-relative binding ordinal into `(site, local)` using `site_binding_counts`.
    pub fn expanded_binding_at(&self, ordinal: u32) -> Result<Option<(u32, u32)>, ArtifactError> {
        let mut base = 0u32;
        for (site_index, &count) in self.site_binding_counts.iter().enumerate() {
            let site_index = u32::try_from(site_index).map_err(|_| invalid("source import site ordinal exceeds u32"))?;
            let end = base.checked_add(count).ok_or_else(|| invalid("source import binding ordinal exceeds u32"))?;
            if ordinal >= base && ordinal < end {
                return Ok(Some((site_index, ordinal - base)));
            }
            base = end;
        }
        Ok(None)
    }
}

tagged!(RuntimeDependencyReasonV1 {
    0 => WholeModuleImport,
    1 => SelectiveValueImport,
    2 => ReExport,
    3 => RuntimeDeclarationReference,
});

tagged!(LinkedReadSpecV1 {
    0 => Module { module: StableModuleRef },
    1 => Binding { symbol: StableDeclarationRef },
});

tagged!(RuntimeRequirementProductV1 {
    0 => CanonicalIdentity,
    1 => MetadataDescriptor,
    2 => RuntimeObject,
    3 => SourceInitializedValue,
});

tagged!(RuntimeRequirementTimingV1 {
    0 => BeforeSourceExecution,
    1 => DuringModuleInitializer,
    2 => AfterBootstrap,
});

tagged!(RuntimeRequirementProducerV1 {
    0 => DeclarationRead,
    1 => ImportRead,
    2 => CompilerGeneratedRead,
    3 => CallableOwner,
    4 => PatternOwner,
    5 => ConformanceTypeOwner,
    6 => ContextualReceiverRead,
    7 => MetadataTypeOwner,
    8 => StaticConstantRead,
});

tagged!(RuntimeRequirementTargetV1 {
    0 => Module { module: StableModuleRef },
    1 => Binding { module: StableModuleRef, name: Box<str> },
});

record!(RuntimeRequirementProvenanceV1 {
    consumer: StableModuleRef,
    producer: RuntimeRequirementProducerV1,
    target: RuntimeRequirementTargetV1,
    product: RuntimeRequirementProductV1,
    timing: RuntimeRequirementTimingV1,
});

record!(RuntimeDependencyRequirementV1 {
    importer: StableModuleRef,
    dependency: StableModuleRef,
    range: SpanV1,
    reason: RuntimeDependencyReasonV1,
    read_target: Option<LinkedReadSpecV1>,
    provenance: RuntimeRequirementProvenanceV1,
});

/// Semantic obligation identity; the producer records an observation mechanism,
/// while the consumer is independently required to equal the importer.
#[derive(Eq, PartialEq, Ord, PartialOrd)]
enum RuntimeRequirementReadTargetKey<'a> {
    Module(&'a StableModuleRef),
    Binding(&'a StableDeclarationRef),
}

#[derive(Eq, PartialEq, Ord, PartialOrd)]
enum RuntimeRequirementTargetKey<'a> {
    Module(&'a StableModuleRef),
    Binding(&'a StableModuleRef, &'a str),
}

#[derive(Eq, PartialEq, Ord, PartialOrd)]
struct RuntimeRequirementObligationKey<'a> {
    importer: &'a StableModuleRef,
    dependency: &'a StableModuleRef,
    start: u64,
    end: u64,
    reason: u8,
    read_target: Option<RuntimeRequirementReadTargetKey<'a>>,
    target: RuntimeRequirementTargetKey<'a>,
    product: u8,
    timing: u8,
}

impl RuntimeDependencyRequirementV1 {
    fn obligation_key(&self) -> RuntimeRequirementObligationKey<'_> {
        RuntimeRequirementObligationKey {
            importer: &self.importer,
            dependency: &self.dependency,
            start: self.range.start,
            end: self.range.end,
            reason: match self.reason {
                RuntimeDependencyReasonV1::WholeModuleImport => 0,
                RuntimeDependencyReasonV1::SelectiveValueImport => 1,
                RuntimeDependencyReasonV1::ReExport => 2,
                RuntimeDependencyReasonV1::RuntimeDeclarationReference => 3,
            },
            read_target: self.read_target.as_ref().map(|read| match read {
                LinkedReadSpecV1::Module { module } => RuntimeRequirementReadTargetKey::Module(module),
                LinkedReadSpecV1::Binding { symbol } => RuntimeRequirementReadTargetKey::Binding(symbol),
            }),
            target: match &self.provenance.target {
                RuntimeRequirementTargetV1::Module { module } => RuntimeRequirementTargetKey::Module(module),
                RuntimeRequirementTargetV1::Binding { module, name } => RuntimeRequirementTargetKey::Binding(module, name),
            },
            product: match self.provenance.product {
                RuntimeRequirementProductV1::CanonicalIdentity => 0,
                RuntimeRequirementProductV1::MetadataDescriptor => 1,
                RuntimeRequirementProductV1::RuntimeObject => 2,
                RuntimeRequirementProductV1::SourceInitializedValue => 3,
            },
            timing: match self.provenance.timing {
                RuntimeRequirementTimingV1::BeforeSourceExecution => 0,
                RuntimeRequirementTimingV1::DuringModuleInitializer => 1,
                RuntimeRequirementTimingV1::AfterBootstrap => 2,
            },
        }
    }

    /// Orders complete records deterministically, retaining producer provenance
    /// as a tie-breaker without treating it as a separate runtime obligation.
    pub fn canonical_cmp(&self, other: &Self) -> std::cmp::Ordering {
        fn producer_tag(producer: &RuntimeRequirementProducerV1) -> u8 {
            match producer {
                RuntimeRequirementProducerV1::DeclarationRead => 0,
                RuntimeRequirementProducerV1::ImportRead => 1,
                RuntimeRequirementProducerV1::CompilerGeneratedRead => 2,
                RuntimeRequirementProducerV1::CallableOwner => 3,
                RuntimeRequirementProducerV1::PatternOwner => 4,
                RuntimeRequirementProducerV1::ConformanceTypeOwner => 5,
                RuntimeRequirementProducerV1::ContextualReceiverRead => 6,
                RuntimeRequirementProducerV1::MetadataTypeOwner => 7,
                RuntimeRequirementProducerV1::StaticConstantRead => 8,
            }
        }
        self.obligation_key()
            .cmp(&other.obligation_key())
            .then_with(|| self.provenance.consumer.cmp(&other.provenance.consumer))
            .then_with(|| producer_tag(&self.provenance.producer).cmp(&producer_tag(&other.provenance.producer)))
    }
}

record!(ModuleExecutionAuthorityV1 {
    import_phase_products: Vec<ModuleImportPhaseProductV1>,
    runtime_requirements: Vec<RuntimeDependencyRequirementV1>,
});

record!(CallableObservedImportPhaseV1 {
    binding: u32,
    phase: DependencyPhaseV1,
});

record!(CallableCaseTraitDispatchV1 {
    expression: u32,
    operator: CaseTraitOperatorV1,
    match_expression: u32,
    arm_index: u32,
    variant: StableVariantRef,
    constructor_parameter: ArtifactTypeParameterId,
    trait_declaration: StableDeclarationRef,
    requirement: CallableRequirementIdentityV1,
    slot: u16,
    left_expression: u32,
    right_expression: u32,
});

/// Operator identity for a checked case-local trait operation. V50 adds `Equal`;
/// readers for earlier semantic worlds reject that tag.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum CaseTraitOperatorV1 {
    LessThan,
    LessThanOrEqual,
    GreaterThan,
    GreaterThanOrEqual,
    Compare,
    Equal,
}

impl Wire for CaseTraitOperatorV1 {
    fn write(&self, out: &mut BinaryWriter) -> Result<(), ArtifactError> {
        out.write_u8(match self {
            Self::LessThan => 0,
            Self::LessThanOrEqual => 1,
            Self::GreaterThan => 2,
            Self::GreaterThanOrEqual => 3,
            Self::Compare => 4,
            Self::Equal => 5,
        });
        Ok(())
    }

    fn read(input: &mut Decode<'_>) -> Result<Self, ArtifactError> {
        input.nested(|input| {
            Ok(match input.reader.read_u8()? {
                0 => Self::LessThan,
                1 => Self::LessThanOrEqual,
                2 => Self::GreaterThan,
                3 => Self::GreaterThanOrEqual,
                4 => Self::Compare,
                5 if input.semantic_world_schema.is_none_or(|schema| schema >= SEMANTIC_WORLD_SCHEMA_V50) => Self::Equal,
                _ => return Err(crate::CodecError::CorruptedData("invalid CaseTraitOperatorV1 tag for semantic-world schema".into()).into()),
            })
        })
    }
}

/// Schema-gated side table for checked case-local trait operations.
///
/// The wrapper keeps the generated record codec schema-aware: older semantic
/// worlds decode this family as empty, while current writers always emit it.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct CallableCaseTraitDispatchRowsV1(pub Vec<CallableCaseTraitDispatchV1>);

impl CallableCaseTraitDispatchRowsV1 {
    pub fn rows(&self) -> &[CallableCaseTraitDispatchV1] {
        &self.0
    }

    pub fn rows_mut(&mut self) -> &mut Vec<CallableCaseTraitDispatchV1> {
        &mut self.0
    }
}

impl std::ops::Deref for CallableCaseTraitDispatchRowsV1 {
    type Target = [CallableCaseTraitDispatchV1];

    fn deref(&self) -> &Self::Target {
        self.rows()
    }
}

impl Wire for CallableCaseTraitDispatchRowsV1 {
    fn write(&self, out: &mut BinaryWriter) -> Result<(), ArtifactError> {
        self.0.write(out)
    }

    fn read(input: &mut Decode<'_>) -> Result<Self, ArtifactError> {
        input.nested(|input| {
            let rows = if input.semantic_world_schema.is_some_and(|schema| schema < SEMANTIC_WORLD_SCHEMA_V48) {
                Vec::new()
            } else {
                Vec::<CallableCaseTraitDispatchV1>::read(input)?
            };
            Ok(Self(rows))
        })
    }
}

record!(CallableCheckedCaseOperatorV1 {
    expression: u32,
    operator: CaseTraitOperatorV1,
});

/// V51 expression-keyed operator identities. The legacy marker is decoder
/// state only, never written; it distinguishes older records from current
/// records that omit required authority.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct CallableCheckedCaseOperatorRowsV1 {
    pub rows: Vec<CallableCheckedCaseOperatorV1>,
    pub legacy: bool,
}

impl Wire for CallableCheckedCaseOperatorRowsV1 {
    fn write(&self, out: &mut BinaryWriter) -> Result<(), ArtifactError> {
        self.rows.write(out)
    }

    fn read(input: &mut Decode<'_>) -> Result<Self, ArtifactError> {
        input.nested(|input| {
            if input.semantic_world_schema.is_some_and(|schema| schema < SEMANTIC_WORLD_SCHEMA_V51) {
                Ok(Self {
                    rows: Vec::new(),
                    legacy: true,
                })
            } else {
                Ok(Self {
                    rows: Vec::<CallableCheckedCaseOperatorV1>::read(input)?,
                    legacy: false,
                })
            }
        })
    }
}

record!(CallableCheckedCaseCallArgumentV1 {
    expression: u32,
    argument_index: u32,
    formal_index: u32,
});

// A durable carrier relation for an exact checked call used as a case operand.
// The local rigid itself is recovered from the named case instantiation.
record!(CallableCheckedCaseCallTransferV1 {
    expression: u32,
    target: StableCallableRef,
    binder: ArtifactTypeParameterId,
    match_expression: u32,
    arm_index: u32,
    variant: StableVariantRef,
    constructor_parameter: ArtifactTypeParameterId,
    arguments: Vec<CallableCheckedCaseCallArgumentV1>,
    carrier_argument_index: u32,
});

#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct CallableCheckedCaseCallRowsV1(pub Vec<CallableCheckedCaseCallTransferV1>);

impl Wire for CallableCheckedCaseCallRowsV1 {
    fn write(&self, out: &mut BinaryWriter) -> Result<(), ArtifactError> {
        self.0.write(out)
    }

    fn read(input: &mut Decode<'_>) -> Result<Self, ArtifactError> {
        input.nested(|input| {
            if input.semantic_world_schema.is_some_and(|schema| schema < SEMANTIC_WORLD_SCHEMA_V51) {
                Ok(Self::default())
            } else {
                Ok(Self(Vec::<CallableCheckedCaseCallTransferV1>::read(input)?))
            }
        })
    }
}

// V52 binds an immutable local binding to the exact checked case-call
// producer that initialized it. The row uses callable-local ordinals and
// stable semantic identities; it contains no checker-local IDs or VM slots.
record!(CallableCheckedCaseResultBindingV1 {
    binding: u32,
    producer_expression: u32,
    match_expression: u32,
    arm_index: u32,
    variant: StableVariantRef,
    constructor_parameter: ArtifactTypeParameterId,
});

#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct CallableCheckedCaseResultBindingRowsV1(pub Vec<CallableCheckedCaseResultBindingV1>);

impl Wire for CallableCheckedCaseResultBindingRowsV1 {
    fn write(&self, out: &mut BinaryWriter) -> Result<(), ArtifactError> {
        self.0.write(out)
    }

    fn read(input: &mut Decode<'_>) -> Result<Self, ArtifactError> {
        input.nested(|input| {
            if input.semantic_world_schema.is_some_and(|schema| schema < SEMANTIC_WORLD_SCHEMA_V52) {
                Ok(Self::default())
            } else {
                Ok(Self(Vec::<CallableCheckedCaseResultBindingV1>::read(input)?))
            }
        })
    }
}

// V57: exact callable-local checked static application authority.
tagged!(CallableStaticApplicationArgumentV1 {
    0 => Kinded { parameter_index: u32, term: ArtifactTypeId },
    1 => KindedExpression { parameter_index: u32, expression: u32 },
    2 => Value { parameter_index: u32, expression: u32 },
});

record!(CallableStaticApplicationV1 {
    expression: u32,
    source: SpanV1,
    target: StableDeclarationRef,
    signature: StaticDefinitionSignatureV1,
    arguments: Vec<CallableStaticApplicationArgumentV1>,
});

#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct CallableStaticApplicationRowsV1(pub Vec<CallableStaticApplicationV1>);

impl Wire for CallableStaticApplicationRowsV1 {
    fn write(&self, out: &mut BinaryWriter) -> Result<(), ArtifactError> {
        self.0.write(out)
    }
    fn read(input: &mut Decode<'_>) -> Result<Self, ArtifactError> {
        input.nested(|input| {
            if input.semantic_world_schema.is_some_and(|schema| schema < SEMANTIC_WORLD_SCHEMA_V57) {
                Ok(Self::default())
            } else {
                Ok(Self(Vec::<CallableStaticApplicationV1>::read(input)?))
            }
        })
    }
}

// V58: durable source-ordered Tuple construction authority.
tagged!(CallableTupleConstructionLabelV1 {
    0 => Exact { symbol: String, key_expression: Option<u32> },
    1 => Runtime { key_expression: u32 },
});

tagged!(CallableTupleExpansionModeV1 {
    0 => Positional,
    1 => Labeled,
    2 => Complete,
});

tagged!(CallableTupleExpansionAdmissionV1 {
    0 => Tuple,
    1 => LegacyPack,
    2 => Record,
    3 => Map,
    4 => Iteration { item_type: ArtifactTypeId },
});

// V58/V59 carried exact Tuple construction types unconditionally. V60
// separates execution authority from optional type evidence; retain the old
// wire shape so already-emitted V58/V59 artifacts remain decodable.
tagged!(CallableTupleConstructionContributionV58 {
    0 => Positional {
        source: SpanV1,
        value_expression: u32,
        value_type: ArtifactTypeId
    },
    1 => Labeled {
        source: SpanV1,
        label: CallableTupleConstructionLabelV1,
        value_expression: u32,
        value_type: ArtifactTypeId
    },
    2 => Expand {
        source: SpanV1,
        mode: CallableTupleExpansionModeV1,
        value_expression: u32,
        source_type: ArtifactTypeId,
        admission: CallableTupleExpansionAdmissionV1
    },
});

record!(CallableTupleConstructionV58 {
    expression: u32,
    source: SpanV1,
    result_type: ArtifactTypeId,
    contributions: Vec<CallableTupleConstructionContributionV58>,
});

tagged!(CallableTupleConstructionContributionV1 {
    0 => Positional {
        source: SpanV1,
        value_expression: u32,
        value_type: Option<ArtifactTypeId>
    },
    1 => Labeled {
        source: SpanV1,
        label: CallableTupleConstructionLabelV1,
        value_expression: u32,
        value_type: Option<ArtifactTypeId>
    },
    2 => Expand {
        source: SpanV1,
        mode: CallableTupleExpansionModeV1,
        value_expression: u32,
        source_type: ArtifactTypeId,
        admission: CallableTupleExpansionAdmissionV1
    },
});

record!(CallableTupleConstructionV1 {
    expression: u32,
    source: SpanV1,
    result_type: Option<ArtifactTypeId>,
    contributions: Vec<CallableTupleConstructionContributionV1>,
});

#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct CallableTupleConstructionRowsV1(pub Vec<CallableTupleConstructionV1>);

impl Wire for CallableTupleConstructionRowsV1 {
    fn write(&self, out: &mut BinaryWriter) -> Result<(), ArtifactError> {
        self.0.write(out)
    }

    fn read(input: &mut Decode<'_>) -> Result<Self, ArtifactError> {
        input.nested(|input| {
            let schema = input.semantic_world_schema.unwrap_or(SEMANTIC_WORLD_SCHEMA_CURRENT);
            if schema < SEMANTIC_WORLD_SCHEMA_V58 {
                return Ok(Self::default());
            }
            if schema < SEMANTIC_WORLD_SCHEMA_V60 {
                let legacy = Vec::<CallableTupleConstructionV58>::read(input)?;
                let rows = legacy
                    .into_iter()
                    .map(|row| CallableTupleConstructionV1 {
                        expression: row.expression,
                        source: row.source,
                        result_type: Some(row.result_type),
                        contributions: row
                            .contributions
                            .into_iter()
                            .map(|contribution| match contribution {
                                CallableTupleConstructionContributionV58::Positional {
                                    source,
                                    value_expression,
                                    value_type,
                                } => CallableTupleConstructionContributionV1::Positional {
                                    source,
                                    value_expression,
                                    value_type: Some(value_type),
                                },
                                CallableTupleConstructionContributionV58::Labeled {
                                    source,
                                    label,
                                    value_expression,
                                    value_type,
                                } => CallableTupleConstructionContributionV1::Labeled {
                                    source,
                                    label,
                                    value_expression,
                                    value_type: Some(value_type),
                                },
                                CallableTupleConstructionContributionV58::Expand {
                                    source,
                                    mode,
                                    value_expression,
                                    source_type,
                                    admission,
                                } => CallableTupleConstructionContributionV1::Expand {
                                    source,
                                    mode,
                                    value_expression,
                                    source_type,
                                    admission,
                                },
                            })
                            .collect(),
                    })
                    .collect();
                Ok(Self(rows))
            } else {
                Ok(Self(Vec::<CallableTupleConstructionV1>::read(input)?))
            }
        })
    }
}

#[doc(hidden)]
pub fn encode_v60_tuple_construction_rows(rows: &CallableTupleConstructionRowsV1) -> Result<Vec<u8>, ArtifactError> {
    let mut writer = BinaryWriter::new();
    rows.write(&mut writer)?;
    Ok(writer.into_vec())
}

#[doc(hidden)]
pub fn encode_legacy_tuple_construction_rows(rows: &CallableTupleConstructionRowsV1, schema: u32) -> Result<Vec<u8>, ArtifactError> {
    if schema != SEMANTIC_WORLD_SCHEMA_V58 && schema != SEMANTIC_WORLD_SCHEMA_V59 {
        return Err(invalid("legacy Tuple construction encoding requires schema V58 or V59"));
    }
    let mut legacy = Vec::with_capacity(rows.0.len());
    for row in &rows.0 {
        let result_type = row.result_type.ok_or_else(|| invalid("V58/V59 Tuple construction requires result_type"))?;
        let mut contributions = Vec::with_capacity(row.contributions.len());
        for contribution in &row.contributions {
            contributions.push(match contribution {
                CallableTupleConstructionContributionV1::Positional {
                    source,
                    value_expression,
                    value_type,
                } => CallableTupleConstructionContributionV58::Positional {
                    source: source.clone(),
                    value_expression: *value_expression,
                    value_type: value_type.ok_or_else(|| invalid("V58/V59 Tuple positional contribution requires value_type"))?,
                },
                CallableTupleConstructionContributionV1::Labeled {
                    source,
                    label,
                    value_expression,
                    value_type,
                } => CallableTupleConstructionContributionV58::Labeled {
                    source: source.clone(),
                    label: label.clone(),
                    value_expression: *value_expression,
                    value_type: value_type.ok_or_else(|| invalid("V58/V59 Tuple labeled contribution requires value_type"))?,
                },
                CallableTupleConstructionContributionV1::Expand {
                    source,
                    mode,
                    value_expression,
                    source_type,
                    admission,
                } => CallableTupleConstructionContributionV58::Expand {
                    source: source.clone(),
                    mode: mode.clone(),
                    value_expression: *value_expression,
                    source_type: *source_type,
                    admission: admission.clone(),
                },
            });
        }
        legacy.push(CallableTupleConstructionV58 {
            expression: row.expression,
            source: row.source.clone(),
            result_type,
            contributions,
        });
    }
    let mut writer = BinaryWriter::new();
    legacy.write(&mut writer)?;
    Ok(writer.into_vec())
}

// V68: exact integral Range endpoints reuse StaticValueGraphV1 exact Int terms.
tagged!(CallableTupleRangeEndpointV1 {
    0 => Literal { term: ArtifactTypeId },
    1 => SignedLiteral { term: ArtifactTypeId, callable: StableCallableRef },
    2 => ModuleConstant { term: ArtifactTypeId, symbol: StaticConstantSymbolV1 },
});
// V61: semantic lookup candidates only. No native invocation or
// executable result-recipe authority is encoded by this row family.
tagged!(CallableTupleAtKeyV1 {
    0 => Literal { term: ArtifactTypeId },
    1 => SignedLiteral { term: ArtifactTypeId, callable: StableCallableRef },
    2 => StaticTerm { term: ArtifactTypeId },
    3 => ModuleConstant { term: ArtifactTypeId, symbol: StaticConstantSymbolV1 },
    4 => Dependent { term: ArtifactTypeId },
    5 => Runtime,
    6 => UnavailableStatic,
    // V65: exact Symbol keys carry canonical spelling; their operation is
    // authenticated independently by CallableTupleOperationV1.
    7 => SymbolLiteral { value: String },
    8 => SymbolModuleConstant { value: String, symbol: StaticConstantSymbolV1 },
    9 => SymbolRuntime,
    10 => SymbolUnavailableStatic,
    // V68: exact integral Range keys and runtime/unavailable Range slices.
    11 => RangeExact {
        lower: Option<CallableTupleRangeEndpointV1>,
        upper: Option<CallableTupleRangeEndpointV1>,
        inclusive: bool
    },
    12 => RangeRuntime,
    13 => RangeUnavailableStatic,
    // V72: one static constant read, with original representation and
    // independently normalized integral coordinates.
    14 => RangeModuleConstant {
        symbol: StaticConstantSymbolV1,
        lower: Option<StaticRangeBoundV1>,
        upper: Option<StaticRangeBoundV1>,
        inclusive: bool,
        lower_term: Option<ArtifactTypeId>,
        upper_term: Option<ArtifactTypeId>
    },
});
tagged!(CallableTupleOperationV1 {
    0 => SafeIntegerLookup,
    1 => SafeSymbolLookup,
    2 => RaisingIntegerLookup,
    3 => RaisingSymbolLookup,
    4 => RangeSlice,
});
tagged!(CallableTupleAtPresenceV1 { 0 => Guaranteed, 1 => Conditional, 2 => Impossible });
tagged!(CallableTupleAtSlotV1 {
    0 => Positional { index: u32 },
    1 => Labeled { index: u32 },
});
tagged!(CallableTupleAtResultV1 {
    0 => Absent,
    1 => Uninhabited,
    2 => Resolved { payload: ArtifactTypeId, result: ArtifactTypeId, presence: CallableTupleAtPresenceV1, slot: Option<CallableTupleAtSlotV1> },
    3 => Symbolic { payload: ArtifactTypeId, result: ArtifactTypeId },
    // V62: mandatory executable result, not merely a semantic candidate.
    4 => RequiredResolved { payload: ArtifactTypeId, result: ArtifactTypeId, presence: CallableTupleAtPresenceV1, slot: Option<CallableTupleAtSlotV1> },
    5 => RequiredSymbolic { payload: ArtifactTypeId, result: ArtifactTypeId },
    // V68: RangeSlice result shapes (non-mandatory and mandatory).
    6 => Slice { result: ArtifactTypeId },
    7 => RequiredSlice { result: ArtifactTypeId },
});
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CallableTupleAtV1 {
    pub expression: u32,
    pub receiver_expression: u32,
    pub key_expression: u32,
    pub receiver: ArtifactTypeId,
    pub callable: StableCallableRef,
    pub declaration_revision: Fingerprint128,
    pub option_origin: Option<ArtifactTypeId>,
    pub key: CallableTupleAtKeyV1,
    pub result: CallableTupleAtResultV1,
    pub operation: CallableTupleOperationV1,
}
impl Wire for CallableTupleAtV1 {
    fn write(&self, out: &mut BinaryWriter) -> Result<(), ArtifactError> {
        self.expression.write(out)?;
        self.receiver_expression.write(out)?;
        self.key_expression.write(out)?;
        self.receiver.write(out)?;
        self.callable.write(out)?;
        self.declaration_revision.write(out)?;
        let schema = out.tuple_fixture_schema.unwrap_or(SEMANTIC_WORLD_SCHEMA_CURRENT);
        if schema < SEMANTIC_WORLD_SCHEMA_V67 {
            self.option_origin
                .ok_or_else(|| invalid("pre-V67 Tuple lookup requires Option origin"))?
                .write(out)?;
        } else {
            self.option_origin.write(out)?;
        }
        self.key.write(out)?;
        self.result.write(out)?;
        if schema >= SEMANTIC_WORLD_SCHEMA_V65 {
            self.operation.write(out)?;
        } else if !matches!(self.operation, CallableTupleOperationV1::SafeIntegerLookup) {
            return Err(invalid("pre-V65 Tuple lookup requires safe integer operation"));
        }
        Ok(())
    }
    fn read(input: &mut Decode<'_>) -> Result<Self, ArtifactError> {
        input.nested(|input| {
            let expression = u32::read(input)?;
            let receiver_expression = u32::read(input)?;
            let key_expression = u32::read(input)?;
            let receiver = ArtifactTypeId::read(input)?;
            let callable = StableCallableRef::read(input)?;
            let declaration_revision = Fingerprint128::read(input)?;
            let option_origin = if input.semantic_world_schema.is_none_or(|schema| schema >= SEMANTIC_WORLD_SCHEMA_V67) {
                Option::<ArtifactTypeId>::read(input)?
            } else {
                Some(ArtifactTypeId::read(input)?)
            };
            let key = CallableTupleAtKeyV1::read(input)?;
            let result = CallableTupleAtResultV1::read(input)?;
            let operation = if input.semantic_world_schema.is_some_and(|schema| schema >= SEMANTIC_WORLD_SCHEMA_V65) {
                CallableTupleOperationV1::read(input)?
            } else {
                CallableTupleOperationV1::SafeIntegerLookup
            };
            Ok(Self {
                expression,
                receiver_expression,
                key_expression,
                receiver,
                callable,
                declaration_revision,
                option_origin,
                key,
                result,
                operation,
            })
        })
    }
}
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct CallableTupleAtRowsV1(pub Vec<CallableTupleAtV1>);
impl Wire for CallableTupleAtRowsV1 {
    fn write(&self, out: &mut BinaryWriter) -> Result<(), ArtifactError> {
        if out.legacy_v60_world {
            if !self.0.is_empty() {
                return Err(invalid("V60 cannot encode Tuple lookup rows"));
            }
            return Ok(());
        }
        self.0.write(out)
    }
    fn read(input: &mut Decode<'_>) -> Result<Self, ArtifactError> {
        if input.semantic_world_schema.is_some_and(|schema| schema < SEMANTIC_WORLD_SCHEMA_V61) {
            return Ok(Self::default());
        }
        let schema = input.semantic_world_schema.unwrap_or(SEMANTIC_WORLD_SCHEMA_CURRENT);
        let rows = Vec::<CallableTupleAtV1>::read(input)?;
        if schema < SEMANTIC_WORLD_SCHEMA_V65
            && rows.iter().any(|row| {
                !matches!(row.operation, CallableTupleOperationV1::SafeIntegerLookup)
                    || matches!(
                        row.key,
                        CallableTupleAtKeyV1::SymbolLiteral { .. }
                            | CallableTupleAtKeyV1::SymbolModuleConstant { .. }
                            | CallableTupleAtKeyV1::SymbolRuntime
                            | CallableTupleAtKeyV1::SymbolUnavailableStatic
                    )
            })
        {
            return Err(invalid("generalized Tuple lookup rows require semantic world schema V65"));
        }
        if schema < SEMANTIC_WORLD_SCHEMA_V67
            && rows.iter().any(|row| {
                row.option_origin.is_none()
                    || matches!(
                        row.operation,
                        CallableTupleOperationV1::RaisingIntegerLookup | CallableTupleOperationV1::RaisingSymbolLookup
                    )
            })
        {
            return Err(invalid("raising Tuple lookup rows require semantic world schema V67"));
        }
        if schema < SEMANTIC_WORLD_SCHEMA_V68
            && rows.iter().any(|row| {
                matches!(row.operation, CallableTupleOperationV1::RangeSlice)
                    || matches!(
                        row.key,
                        CallableTupleAtKeyV1::RangeExact { .. } | CallableTupleAtKeyV1::RangeRuntime | CallableTupleAtKeyV1::RangeUnavailableStatic
                    )
                    || matches!(
                        row.result,
                        CallableTupleAtResultV1::Slice { .. } | CallableTupleAtResultV1::RequiredSlice { .. }
                    )
            })
        {
            return Err(invalid("RangeSlice Tuple observations require semantic world schema V68"));
        }
        if schema < SEMANTIC_WORLD_SCHEMA_V72 && rows.iter().any(|row| matches!(row.key, CallableTupleAtKeyV1::RangeModuleConstant { .. })) {
            return Err(invalid("whole-constant Range keys require semantic world schema V72"));
        }
        Ok(Self(rows))
    }
}

// Owner-local actual scalar operands, not an admitted parameter contract.
// These rows are semantic candidates; executable consumption requires
// separate instruction-level producer and label authentication.
record!(CallableActualScalarArgumentV1 {
    producer: u32,
    label: Option<Box<str>>,
    ty: Option<ArtifactTypeId>,
});

record!(CallableActualScalarArgumentsV1 {
    expression: u32,
    target: StableCallableRef,
    contributions: Vec<CallableActualScalarArgumentV1>,
});

#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct CallableActualScalarArgumentRowsV1(pub Vec<CallableActualScalarArgumentsV1>);

impl Wire for CallableActualScalarArgumentRowsV1 {
    fn write(&self, out: &mut BinaryWriter) -> Result<(), ArtifactError> {
        if out.legacy_pre_v70_world {
            if !self.0.is_empty() {
                return Err(invalid("pre-V70 world cannot encode actual scalar argument evidence"));
            }
            return Ok(());
        }
        self.0.write(out)
    }

    fn read(input: &mut Decode<'_>) -> Result<Self, ArtifactError> {
        if input.semantic_world_schema.is_some_and(|schema| schema < SEMANTIC_WORLD_SCHEMA_V70) {
            return Ok(Self::default());
        }
        Ok(Self(Vec::<CallableActualScalarArgumentsV1>::read(input)?))
    }
}

// V73 records the mandatory source call census separately from optional
// scalar type candidates. These are body-local checked operand identities.
tagged!(CallableCheckedPackContributionKindV1 {
    0 => Positional,
    1 => Labeled { label: Box<str> },
    2 => ExpandPositionals,
    3 => ExpandLabels,
    4 => ExpandComplete,
});
tagged!(CallableCheckedPackLiteralV1 {
    0 => Bool { value: bool },
    1 => Int { decimal: Box<str> },
    2 => Float { bits: u64 },
    3 => Char { scalar: u32 },
    4 => String { text: Box<str> },
    5 => Symbol { text: Box<str> },
});
tagged!(CallableCheckedPackProjectionKindV1 {
    0 => Positionals,
    1 => Labeled,
    2 => RangeSlice,
});
record!(CallableCheckedPackProjectionV1 {
    expression: u32,
    kind: CallableCheckedPackProjectionKindV1,
});
tagged!(CallableCheckedPackProducerProofV1 {
    0 => Literal { literal: CallableCheckedPackLiteralV1 },
    1 => Projection { root: u32, steps: Vec<CallableCheckedPackProjectionV1> },
    2 => LocalAlias { initializer: u32 },
});
/// V74 extension. V73 rows with no evidence retain their original encoding.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct CallableCheckedPackProducerEvidenceV1(pub Option<CallableCheckedPackProducerProofV1>);
impl Wire for CallableCheckedPackProducerEvidenceV1 {
    fn write(&self, out: &mut BinaryWriter) -> Result<(), ArtifactError> {
        if out.legacy_pre_v74_world {
            if self.0.is_some() {
                return Err(invalid("checked pack producer evidence requires V74"));
            }
            return Ok(());
        }
        self.0.write(out)
    }
    fn read(input: &mut Decode<'_>) -> Result<Self, ArtifactError> {
        if input.semantic_world_schema.is_some_and(|schema| schema < SEMANTIC_WORLD_SCHEMA_V74) {
            return Ok(Self::default());
        }
        Ok(Self(Option::<CallableCheckedPackProducerProofV1>::read(input)?))
    }
}
record!(CallableCheckedPackContributionV1 {
    producer: u32,
    kind: CallableCheckedPackContributionKindV1,
    proof: CallableCheckedPackProducerEvidenceV1,
});
record!(CallableCheckedPackArgumentsV1 {
    expression: u32,
    target: StableCallableRef,
    contributions: Vec<CallableCheckedPackContributionV1>,
});
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct CallableCheckedPackArgumentRowsV1(pub Vec<CallableCheckedPackArgumentsV1>);
impl Wire for CallableCheckedPackArgumentRowsV1 {
    fn write(&self, out: &mut BinaryWriter) -> Result<(), ArtifactError> {
        if out.legacy_pre_v73_world {
            if !self.0.is_empty() {
                return Err(invalid("pre-V73 world cannot encode checked pack obligations"));
            }
            return Ok(());
        }
        self.0.write(out)
    }
    fn read(input: &mut Decode<'_>) -> Result<Self, ArtifactError> {
        if input.semantic_world_schema.is_some_and(|schema| schema < SEMANTIC_WORLD_SCHEMA_V73) {
            return Ok(Self::default());
        }
        Ok(Self(Vec::<CallableCheckedPackArgumentsV1>::read(input)?))
    }
}

record!(CallableAnalysisRecordV2 {
    callable: StableCallableRef,
    body_source_owner: Option<CallableAnalysisSourceOwnerV1>,
    body_range: SpanV1,
    status: CallableAnalysisStatusV1,
    exits_unreachable: bool,
    flow_graph: CallableFlowGraphV1,
    constructor_super_initializer: Option<ConstructorSuperInitializerV1>,
    expressions: Vec<CallableExpressionRowV1>,
    conformance_evidence: Vec<CallableConformanceEvidenceNodeV1>,
    bindings: Vec<CallableBindingRowV1>,
    for_iteration_lanes: Vec<CallableForIterationLaneV1>,
    positional_expansions: Vec<CallablePositionalExpansionV1>,
    known_invalid_positional_expansions: Vec<CallableKnownInvalidPositionalExpansionV1>,
    type_tests: Vec<CallableTypeTestV1>,
    existential_coercions: Vec<CallableExistentialCoercionV1>,
    sequence_literals: Vec<CallableSequenceLiteralV1>,
    associated_resolutions: Vec<CallableAssociatedResolutionV1>,
    callable_reference_resolutions: Vec<CallableReferenceResolutionV1>,
    family_applications: Vec<CallableFamilyApplicationV1>,
    local_proof_graph: Option<CallableProofGraphV1>,
    match_resolutions: Vec<CallableMatchResolutionV1>,
    pattern_site_resolutions: Vec<CallablePatternSiteResolutionV1>,
    entry_flow: CallableFlowStateSummaryV1,
    normal_returns: Vec<CallableNormalReturnV1>,
    throws: Vec<CallableFlowStateSummaryV1>,
    return_validation: ReturnContractValidationV1,
    explanations: Vec<CallableExplanationNodeV1>,
    return_explanation: Option<u32>,
    diagnostic_cause_count: u32,
    diagnostics: Vec<CallableEvidenceDiagnosticV1>,
    dependencies: Vec<StableCallableRef>,
    semantic_dependencies: Vec<StaticSemanticDependencyV1>,
    observed_import_phases: Vec<CallableObservedImportPhaseV1>,
    case_trait_dispatches: CallableCaseTraitDispatchRowsV1,
    checked_case_operators: CallableCheckedCaseOperatorRowsV1,
    checked_case_calls: CallableCheckedCaseCallRowsV1,
    checked_case_result_bindings: CallableCheckedCaseResultBindingRowsV1,
    static_applications: CallableStaticApplicationRowsV1,
    tuple_constructions: CallableTupleConstructionRowsV1,
    tuple_at: CallableTupleAtRowsV1,
    actual_scalar_arguments: CallableActualScalarArgumentRowsV1,
    checked_pack_arguments: CallableCheckedPackArgumentRowsV1,
    match_test_resolutions: CallableMatchTestTableV1,
});

impl CallableAnalysisRecordV2 {
    /// Reuses the complete v1 callable payload while attaching phase evidence
    /// obtained from the current native `CallableAnalysis` product.
    pub fn from_v1_with_observed_import_phases(record: CallableAnalysisRecordV1, observed_import_phases: Vec<CallableObservedImportPhaseV1>) -> Self {
        Self {
            callable: record.callable,
            body_source_owner: record.body_source_owner,
            body_range: record.body_range,
            status: record.status,
            exits_unreachable: record.exits_unreachable,
            flow_graph: record.flow_graph,
            constructor_super_initializer: record.constructor_super_initializer,
            expressions: record.expressions,
            conformance_evidence: record.conformance_evidence,
            bindings: record.bindings,
            for_iteration_lanes: record.for_iteration_lanes,
            positional_expansions: record.positional_expansions,
            known_invalid_positional_expansions: record.known_invalid_positional_expansions,
            type_tests: record.type_tests,
            existential_coercions: record.existential_coercions,
            sequence_literals: record.sequence_literals,
            associated_resolutions: record.associated_resolutions,
            callable_reference_resolutions: record.callable_reference_resolutions,
            family_applications: record.family_applications,
            local_proof_graph: record.local_proof_graph,
            match_resolutions: record.match_resolutions,
            pattern_site_resolutions: record.pattern_site_resolutions,
            entry_flow: record.entry_flow,
            normal_returns: record.normal_returns,
            throws: record.throws,
            return_validation: record.return_validation,
            explanations: record.explanations,
            return_explanation: record.return_explanation,
            diagnostic_cause_count: record.diagnostic_cause_count,
            diagnostics: record.diagnostics,
            dependencies: record.dependencies,
            semantic_dependencies: record.semantic_dependencies,
            observed_import_phases,
            case_trait_dispatches: CallableCaseTraitDispatchRowsV1::default(),
            checked_case_operators: CallableCheckedCaseOperatorRowsV1::default(),
            checked_case_calls: CallableCheckedCaseCallRowsV1::default(),
            checked_case_result_bindings: CallableCheckedCaseResultBindingRowsV1::default(),
            static_applications: CallableStaticApplicationRowsV1::default(),
            tuple_constructions: CallableTupleConstructionRowsV1::default(),
            tuple_at: CallableTupleAtRowsV1::default(),
            actual_scalar_arguments: CallableActualScalarArgumentRowsV1::default(),
            checked_pack_arguments: CallableCheckedPackArgumentRowsV1::default(),
            match_test_resolutions: record.match_test_resolutions,
        }
    }

    /// This legacy conversion intentionally drops V48-V52 case-trait authority.
    /// Do not use it on a path that claims to preserve current semantic records.
    pub fn to_v1(&self) -> CallableAnalysisRecordV1 {
        CallableAnalysisRecordV1 {
            callable: self.callable.clone(),
            body_source_owner: self.body_source_owner.clone(),
            body_range: self.body_range.clone(),
            status: self.status.clone(),
            exits_unreachable: self.exits_unreachable,
            flow_graph: self.flow_graph.clone(),
            constructor_super_initializer: self.constructor_super_initializer.clone(),
            expressions: self.expressions.clone(),
            conformance_evidence: self.conformance_evidence.clone(),
            bindings: self.bindings.clone(),
            for_iteration_lanes: self.for_iteration_lanes.clone(),
            positional_expansions: self.positional_expansions.clone(),
            known_invalid_positional_expansions: self.known_invalid_positional_expansions.clone(),
            type_tests: self.type_tests.clone(),
            existential_coercions: self.existential_coercions.clone(),
            sequence_literals: self.sequence_literals.clone(),
            associated_resolutions: self.associated_resolutions.clone(),
            callable_reference_resolutions: self.callable_reference_resolutions.clone(),
            family_applications: self.family_applications.clone(),
            local_proof_graph: self.local_proof_graph.clone(),
            match_resolutions: self.match_resolutions.clone(),
            pattern_site_resolutions: self.pattern_site_resolutions.clone(),
            entry_flow: self.entry_flow.clone(),
            normal_returns: self.normal_returns.clone(),
            throws: self.throws.clone(),
            return_validation: self.return_validation.clone(),
            explanations: self.explanations.clone(),
            return_explanation: self.return_explanation,
            diagnostic_cause_count: self.diagnostic_cause_count,
            diagnostics: self.diagnostics.clone(),
            dependencies: self.dependencies.clone(),
            semantic_dependencies: self.semantic_dependencies.clone(),
            match_test_resolutions: self.match_test_resolutions.clone(),
        }
    }
}

record!(EnumRequirementSourceV1 {
    module: StableModuleRef,
    range: SpanV1,
});

record!(EnumRequirementRecordV1 {
    requirement: StableCallableRef,
    signature: CallableSignatureRecordV1,
    source_order: u32,
    source: Option<EnumRequirementSourceV1>,
});

tagged!(CaseRequirementStatusV1 {
    0 => Satisfied { implementation: StableCallableRef },
    1 => Missing,
    2 => Incompatible { implementation: StableCallableRef },
    3 => Blocked,
});

record!(CaseRequirementResultV1 {
    variant: StableVariantRef,
    requirement: StableCallableRef,
    requirement_order: u32,
    variant_order: u32,
    status: CaseRequirementStatusV1,
});

record!(EnumRequirementOwnerV1 {
    owner: StableDeclarationRef,
    requirements: Vec<EnumRequirementRecordV1>,
    case_statuses: Vec<CaseRequirementResultV1>,
});

record!(
    /// One additional supertrait application of an inherited trait requirement.
    InheritedRequirementContractV1 {
        application: TraitRefV1,
        signature: CallableSignatureRecordV1,
    }
);

tagged!(
    /// Provenance of one member of an elaborated trait surface.
    TraitRequirementOriginV1 {
        0 => Declared,
        1 => Inherited { application: TraitRefV1, additional: Vec<InheritedRequirementContractV1> },
    }
);

/// One requirement of an elaborated trait surface.
///
/// Declared members are owned by the surface trait. Inherited members keep the
/// requirement identity of the trait that declared them, carry their contract
/// specialized to the surface trait's parameters, and name the exact
/// supertrait applications they stand for. Schemas before V14 carried only
/// declared members, so their origin decodes as `Declared`.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct TraitSurfaceMemberV1 {
    /// Trait-owned requirement identity; its owner may be a supertrait.
    pub requirement: CallableRequirementIdentityV1,
    /// Canonical callable declared by the requirement owner.
    pub callable: StableCallableRef,
    /// Contract: the canonical row for a declared member, or the primary
    /// application's specialized contract for an inherited member.
    pub signature: CallableSignatureRecordV1,
    /// Promised access of the requirement.
    pub visibility: crate::semantic::aggregates::VisibilityV1,
    /// Declaration source in the owning trait.
    pub source: EnumRequirementSourceV1,
    /// Member position in the owning trait declaration.
    pub source_member_index: u32,
    /// Whether the owning trait supplies a default.
    pub default_present: bool,
    /// Source of that default.
    pub default_source: Option<EnumRequirementSourceV1>,
    /// Declared or inherited provenance.
    pub origin: TraitRequirementOriginV1,
}

impl Wire for TraitSurfaceMemberV1 {
    fn write(&self, out: &mut BinaryWriter) -> Result<(), ArtifactError> {
        self.requirement.write(out)?;
        self.callable.write(out)?;
        self.signature.write(out)?;
        self.visibility.write(out)?;
        self.source.write(out)?;
        self.source_member_index.write(out)?;
        self.default_present.write(out)?;
        self.default_source.write(out)?;
        self.origin.write(out)
    }

    fn read(input: &mut Decode<'_>) -> Result<Self, ArtifactError> {
        input.nested(|input| {
            let requirement = CallableRequirementIdentityV1::read(input)?;
            let callable = StableCallableRef::read(input)?;
            let signature = CallableSignatureRecordV1::read(input)?;
            let visibility = crate::semantic::aggregates::VisibilityV1::read(input)?;
            let source = EnumRequirementSourceV1::read(input)?;
            let source_member_index = u32::read(input)?;
            let default_present = bool::read(input)?;
            let default_source = Option::<EnumRequirementSourceV1>::read(input)?;
            let origin = if supports_supertrait_records(input) {
                TraitRequirementOriginV1::read(input)?
            } else {
                TraitRequirementOriginV1::Declared
            };
            Ok(Self {
                requirement,
                callable,
                signature,
                visibility,
                source,
                source_member_index,
                default_present,
                default_source,
                origin,
            })
        })
    }
}

/// Supertrait edges and inherited-member provenance were introduced in V14.
fn supports_supertrait_records(input: &Decode<'_>) -> bool {
    input.semantic_world_schema.is_some_and(|schema| schema >= SEMANTIC_WORLD_SCHEMA_V14)
}

record!(TraitAssociatedTypeRequirementV1 {
    requirement: CallableAssociatedTypeRequirementIdentityV1,
    name: Box<str>,
    domain: TypeMemberDomainV1,
    source: EnumRequirementSourceV1,
});

/// Elaborated, source-free trait surface.
///
/// `direct_supertraits` are the declared edges in source order;
/// `transitive_supertraits` is their canonical elaborated closure in the
/// trait's own parameter terms. Both are persisted so that importing a surface
/// never re-runs elaboration or interns new types. Schemas before V14 had no
/// supertraits, so both decode as empty.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct TraitSurfaceRecordV1 {
    /// Trait declaration that owns the surface.
    pub declaration: StableDeclarationRef,
    /// Trait header generic signature.
    pub generic_signature: Option<GenericSignatureV1>,
    /// Source of the trait header.
    pub header_source: EnumRequirementSourceV1,
    /// Declared supertrait applications.
    pub direct_supertraits: Vec<TraitRefV1>,
    /// Elaborated supertrait closure.
    pub transitive_supertraits: Vec<TraitRefV1>,
    /// Declared and inherited requirements, ordered by stable identity.
    pub members: Vec<TraitSurfaceMemberV1>,
    /// Declared and inherited associated types, ordered by `(owner, index)`.
    pub associated_types: Vec<TraitAssociatedTypeRequirementV1>,
    /// Surface diagnostics.
    pub diagnostics: Vec<CallableEvidenceDiagnosticV1>,
}

impl Wire for TraitSurfaceRecordV1 {
    fn write(&self, out: &mut BinaryWriter) -> Result<(), ArtifactError> {
        self.declaration.write(out)?;
        self.generic_signature.write(out)?;
        self.header_source.write(out)?;
        self.direct_supertraits.write(out)?;
        self.transitive_supertraits.write(out)?;
        self.members.write(out)?;
        self.associated_types.write(out)?;
        self.diagnostics.write(out)
    }

    fn read(input: &mut Decode<'_>) -> Result<Self, ArtifactError> {
        input.nested(|input| {
            let declaration = StableDeclarationRef::read(input)?;
            let generic_signature = Option::<GenericSignatureV1>::read(input)?;
            let header_source = EnumRequirementSourceV1::read(input)?;
            let (direct_supertraits, transitive_supertraits) = if supports_supertrait_records(input) {
                (Vec::<TraitRefV1>::read(input)?, Vec::<TraitRefV1>::read(input)?)
            } else {
                (Vec::new(), Vec::new())
            };
            Ok(Self {
                declaration,
                generic_signature,
                header_source,
                direct_supertraits,
                transitive_supertraits,
                members: Vec::<TraitSurfaceMemberV1>::read(input)?,
                associated_types: Vec::<TraitAssociatedTypeRequirementV1>::read(input)?,
                diagnostics: Vec::<CallableEvidenceDiagnosticV1>::read(input)?,
            })
        })
    }
}

record!(FieldSignatureV1 {
    owner: StableDeclarationRef,
    name: Box<str>,
    declared_type: Option<DeclaredTypeFactV1>,
    knowledge: TypeKnowledgeV1,
    mutable: Option<bool>,
    side: u8,
    visibility: crate::semantic::aggregates::VisibilityV1,
    source: Option<SpanV1>,
});

record!(DispatchCallableFactV1 {
    callable: StableCallableRef,
    knowledge: TypeKnowledgeV1,
    visibility: crate::semantic::aggregates::VisibilityV1,
});

tagged!(StoredPropertyBackingOriginV1 {
    0 => Implicit,
    1 => Existing,
    2 => Fused,
});

record!(StoredPropertyFactV1 {
    property_name: Box<str>,
    side: u8,
    backing_field: StableFieldRef,
    getter: StableCallableRef,
    setter: Option<StableCallableRef>,
    backing_origin: StoredPropertyBackingOriginV1,
});

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct DeclarationSurfaceRecordV1 {
    pub declaration: StableDeclarationRef,
    pub instance_callables: Vec<DispatchCallableFactV1>,
    pub class_callables: Vec<DispatchCallableFactV1>,
    pub fields: Vec<FieldSignatureV1>,
    /// Canonical property-to-backing/accessor identities (schema V11+).
    pub stored_properties: Vec<StoredPropertyFactV1>,
}

impl Wire for DeclarationSurfaceRecordV1 {
    fn collection_limit(limits: &ValidationLimits) -> usize {
        limits.max_semantic_entries_per_family
    }

    fn write(&self, out: &mut BinaryWriter) -> Result<(), ArtifactError> {
        self.declaration.write(out)?;
        self.instance_callables.write(out)?;
        self.class_callables.write(out)?;
        self.fields.write(out)?;
        self.stored_properties.write(out)
    }

    fn read(input: &mut Decode<'_>) -> Result<Self, ArtifactError> {
        input.nested(|input| {
            let declaration = StableDeclarationRef::read(input)?;
            let instance_callables = Vec::<DispatchCallableFactV1>::read(input)?;
            let class_callables = Vec::<DispatchCallableFactV1>::read(input)?;
            let fields = Vec::<FieldSignatureV1>::read(input)?;
            let stored_properties = if input.semantic_world_schema.is_some_and(|schema| schema >= SEMANTIC_WORLD_SCHEMA_V11) {
                Vec::<StoredPropertyFactV1>::read(input)?
            } else {
                Vec::new()
            };
            Ok(Self {
                declaration,
                instance_callables,
                class_callables,
                fields,
                stored_properties,
            })
        })
    }
}

tagged!(InherentImplTargetV1 {
    0 => Declaration { declaration: StableDeclarationRef },
    1 => ExactEnumCase { variant: StableVariantRef },
});

record!(InherentImplDomainV1 {
    impl_id: StableImplRef,
    target: InherentImplTargetV1,
    head_type: ArtifactTypeId,
    generic_signature: Option<GenericSignatureV1>,
    constraints: Vec<crate::semantic::aggregates::GenericConstraintV1>,
});

record!(ConditionalInherentMemberV1 {
    impl_id: StableImplRef,
    member_order: u32,
    is_conditionally_applicable: bool,
    callable: StableCallableRef,
    signature: CallableSignatureRecordV1,
    visibility: crate::semantic::aggregates::VisibilityV1,
    source_member_index: u32,
    is_requirement: bool,
});

record!(ConditionalInherentSetV1 {
    target: InherentImplTargetV1,
    domains: Vec<InherentImplDomainV1>,
    members: Vec<ConditionalInherentMemberV1>,
});

record!(ConstructorParamFieldV1 {
    parameter_index: u32,
    field_name: Box<str>,
    field_side: u8,
});

record!(ConstructorInitializationRecordV1 {
    factory: StableCallableRef,
    initializer: StableCallableRef,
    origin: u8,
    field_input_fingerprint: u64,
    default_fields: Vec<Box<str>>,
    parameter_fields: Vec<ConstructorParamFieldV1>,
});

/// V15 constructor initialization record with a full-width dependency fingerprint.
/// V14's u64 field is widened by the schema-aware decoder into this in-memory
/// form.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ConstructorInitializationRecordV2 {
    pub factory: StableCallableRef,
    pub initializer: StableCallableRef,
    pub origin: u8,
    pub field_input_fingerprint: Fingerprint128,
    pub default_fields: Vec<Box<str>>,
    pub parameter_fields: Vec<ConstructorParamFieldV1>,
    /// Sorted unique factory parameter indices carrying primary-header defaults
    /// (including forwarded defaulted parent parameters; schema V78+).
    pub defaulted_parameters: Vec<u32>,
}

impl Wire for ConstructorInitializationRecordV2 {
    fn write(&self, out: &mut BinaryWriter) -> Result<(), ArtifactError> {
        self.factory.write(out)?;
        self.initializer.write(out)?;
        self.origin.write(out)?;
        self.field_input_fingerprint.write(out)?;
        self.default_fields.write(out)?;
        self.parameter_fields.write(out)?;
        if out.legacy_pre_v78_world {
            if !self.defaulted_parameters.is_empty() {
                return Err(invalid("primary-constructor parameter defaults require semantic world schema V78"));
            }
            return Ok(());
        }
        self.defaulted_parameters.write(out)
    }

    fn read(input: &mut Decode<'_>) -> Result<Self, ArtifactError> {
        input.nested(|input| {
            let factory = StableCallableRef::read(input)?;
            let initializer = StableCallableRef::read(input)?;
            let origin = u8::read(input)?;
            let field_input_fingerprint = read_constructor_input_fingerprint(input)?;
            let default_fields = Vec::<Box<str>>::read(input)?;
            let parameter_fields = Vec::<ConstructorParamFieldV1>::read(input)?;
            let defaulted_parameters = if input.semantic_world_schema.is_some_and(|schema| schema < SEMANTIC_WORLD_SCHEMA_V78) {
                Vec::new()
            } else {
                Vec::<u32>::read(input)?
            };
            Ok(Self {
                factory,
                initializer,
                origin,
                field_input_fingerprint,
                default_fields,
                parameter_fields,
                defaulted_parameters,
            })
        })
    }
}

fn read_constructor_input_fingerprint(input: &mut Decode<'_>) -> Result<Fingerprint128, ArtifactError> {
    match input.semantic_world_schema {
        Some(schema) if schema < SEMANTIC_WORLD_SCHEMA_V15 => Ok(Fingerprint128::from_u128(u64::read(input)? as u128)),
        _ => Fingerprint128::read(input),
    }
}

tagged!(TypeMemberDomainV1 {
    0 => Kind { kind: ArtifactKindId },
    1 => ValueType { ty: ArtifactTypeId },
});

record!(TypeMemberParameterV1 {
    name: Box<str>,
    domain: TypeMemberDomainV1,
});

tagged!(IntrinsicTypeOperationV1 {
    0 => TuplePositionals,
    1 => TupleLabeled,
    2 => TupleEntries,
    3 => TupleElement,
    4 => TupleAt,
    5 => TupleMap,
    6 => RecordFields,
    7 => RecordValue,
    8 => RecordMap,
    9 => TypePackMap,
    10 => LabeledTypePackMap,
    11 => RecordRowMap,
    12 => CompleteTypePackPositionals,
    13 => CompleteTypePackLabeled,
    14 => CompleteTypePackMap,
    15 => UnorderedShapeLookup,
    16 => UnorderedShapeView,
    17 => UnorderedShapeTail,
    18 => BehavioralSurface,
    19 => BehavioralAssociated,
    20 => ProtocolLookup,
    21 => ProtocolResolve,
    22 => ProtocolPick,
    23 => ProtocolOmit,
    24 => ProtocolMerge,
    25 => ProtocolOverride,
    26 => ProtocolOptional,
    27 => ProtocolAllOptional,
    28 => ProtocolClosed,
    29 => ProtocolMapResults,
    30 => ProtocolMapArguments,
    31 => ProtocolOpen,
    32 => ProtocolRequirements,
});

tagged!(TypeMemberImplementationV1 {
    0 => Telos,
    1 => Native,
    2 => Foreign,
    3 => Intrinsic,
});

record!(TypeMemberDeclarationRecordV1 {
    owner: StableDeclarationRef,
    selector: TypeMemberSelectorV1,
    parameters: Vec<TypeMemberParameterV1>,
    result_domain: TypeMemberDomainV1,
    intrinsic: Option<IntrinsicTypeOperationV1>,
    implementation: TypeMemberImplementationV1,
});

record!(AssociatedStaticDomainRecordV1 {
    declaration: StableAssociatedStaticDomainDeclarationRef,
    domain: ArtifactStaticDomainId,
    constructors: Vec<ArtifactStaticConstructorId>,
});

tagged!(StaticCaseDomainV1 {
    0 => Nominal { declaration: StableDeclarationRef },
    1 => Associated { declaration: StableAssociatedStaticDomainDeclarationRef }
});

tagged!(StaticCaseShapeV1 {
    0 => Singleton,
    1 => Constructor { slots: Vec<SelectorSlotV1> }
});

record!(StaticCaseHeaderV1 {
    selector: ExactSelectorV1,
    shape: StaticCaseShapeV1,
    source: SpanV1,
});

record!(StaticDomainCaseCatalogRecordV1 {
    domain: StaticCaseDomainV1,
    cases: Vec<StaticCaseHeaderV1>,
});

record!(StaticCaseSignatureRecordV1 {
    domain: StaticCaseDomainV1,
    selector: ExactSelectorV1,
    parameter_kinds: Vec<ArtifactKindId>,
    source: SpanV1,
});

tagged!(StaticValueDomainV1 {
    0 => Kind { kind: ArtifactKindId },
    1 => ValueType { ty: ArtifactTypeId },
});

record!(StaticParameterV1 {
    name: Box<str>,
    domain: StaticValueDomainV1,
    mode: crate::semantic::type_store::ParameterModeV1,
    index: u32,
    type_parameter: Option<ArtifactTypeParameterId>,
    source: SpanV1,
});

record!(StaticDefinitionSignatureV1 {
    parameters: Vec<StaticParameterV1>,
    result_domain: StaticValueDomainV1,
    generic_signature: Option<GenericSignatureV1>,
});

tagged!(CanonicalStaticApplicationArgumentV1 {
    0 => KindedTerm { parameter_index: u32, term: ArtifactTypeId },
    1 => KindedExpression { parameter_index: u32, application_ordinal: u32 },
    2 => Value { parameter_index: u32 },
});

record!(CanonicalCheckedStaticApplicationV1 {
    ordinal: u32,
    source: SpanV1,
    target: StableDeclarationRef,
    signature: StaticDefinitionSignatureV1,
    arguments: Vec<CanonicalStaticApplicationArgumentV1>,
});

record!(StaticConstantSymbolV1 {
    module: StableModuleRef,
    name: Box<str>,
});

record!(StaticFieldDependencyV1 {
    owner: StableDeclarationRef,
    side: StableDispatchSide,
    name: Box<str>,
});

tagged!(StaticSemanticDependencyV1 {
    0 => DeclarationShell { owner: StableDeclarationRef },
    1 => TraitHeader { owner: StableDeclarationRef },
    2 => CallableSignature { callable: StableCallableRef },
    3 => FieldSignature { field: StaticFieldDependencyV1 },
    4 => DeclarationSurface { owner: StableDeclarationRef },
    5 => TraitSurface { owner: StableDeclarationRef },
    6 => ConformanceDispatch { implementation: StableImplRef },
    7 => TraitDispatchBucket { target: ConformanceTargetV1, selector: ExactSelectorV1, side: StableDispatchSide },
    8 => GenericConformance { subject: TypeTermV1, trait_ref: TraitRefV1 },
    9 => HierarchyEdge { owner: StableDeclarationRef },
    10 => LinkedInterface { module: StableModuleRef },
    11 => DataDeclaration { owner: StableDeclarationRef },
    12 => EnumDeclaration { owner: StableDeclarationRef },
    13 => AssociatedSurface { owner: StableDeclarationRef },
    14 => TypeMemberDeclaration { owner: StableDeclarationRef, selector: crate::semantic::type_store::TypeMemberSelectorV1 },
    15 => StaticDomainCaseCatalog { domain: StaticCaseDomainV1 },
    16 => StaticCaseSignature { domain: StaticCaseDomainV1, selector: ExactSelectorV1 },
    17 => StaticDefinition { owner: StableDeclarationRef },
    18 => StaticConstant { symbol: StaticConstantSymbolV1 },
    19 => ModuleStaticBindingCatalog { module: StableModuleRef },
    20 => ConstructorInitialization { owner: StableDeclarationRef },
    21 => ResolvedImport { module: StableModuleRef, local_id: u32 },
    22 => LinkedName { module: StableModuleRef, name: Box<str> },
    23 => PublicExport { module: StableModuleRef, name: Box<str> },
    24 => ModuleStaticBindings { module: StableModuleRef },
    25 => ConformanceHeadDispatch { head: StableConformanceHeadRefV1 },
    26 => ModuleBehaviorCatalog { module: StableModuleRef },
    27 => ModuleBehaviorRoute { module: StableModuleRef, selector: ExactSelectorV1 },
    28 => CallableDeclarationContract { callable: StableCallableRef },
});

impl StaticSemanticDependencyV1 {
    /// Exact portable ordering key. Dependency collections represent
    /// observations, not an execution sequence; order by the relocated wire
    /// identity instead of the producer's arena slots.
    pub fn canonical_order_key(&self) -> Result<Vec<u8>, ArtifactError> {
        let mut out = BinaryWriter::new();
        self.write(&mut out)?;
        Ok(out.into_vec())
    }
}

tagged!(StaticCallableBodyLaneV1 {
    0 => PublicEntry,
    1 => ReachableHelper,
});

tagged!(StaticCallableDispatchV1 {
    0 => Exact,
    1 => Assumed { conformance: GenericConformanceKeyV1, requirement: CallableRequirementIdentityV1 },
});

record!(StaticCallablePatternBindingV1 { binding: u32, slot: u32 });

record!(StaticCallablePatternV1 {
    match_expression: u32,
    arm_index: u32,
    bindings: Vec<StaticCallablePatternBindingV1>,
});

record!(StaticCallableCallSiteV1 {
    target: StableCallableRef,
    specialization: Option<CallableCallSpecializationV1>,
    dispatch: StaticCallableDispatchV1,
    conditional_capability: Option<CallableConditionalSelectedCallCapabilityV1>,
    result_type: Option<ArtifactTypeId>,
    source: SpanV1,
});

/// Parallel owner-local tables: executable application ordinal -> canonical
/// row and checked expression ordinal. Both are validated before publication.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct StaticCallableApplicationRowsV1 {
    pub rows: Vec<CanonicalCheckedStaticApplicationV1>,
    pub expressions: Vec<u32>,
}

impl Wire for StaticCallableApplicationRowsV1 {
    fn write(&self, out: &mut BinaryWriter) -> Result<(), ArtifactError> {
        self.rows.write(out)?;
        self.expressions.write(out)
    }
    fn read(input: &mut Decode<'_>) -> Result<Self, ArtifactError> {
        input.nested(|input| {
            if input.semantic_world_schema.is_some_and(|schema| schema < SEMANTIC_WORLD_SCHEMA_V57) {
                Ok(Self::default())
            } else {
                Ok(Self {
                    rows: Vec::<CanonicalCheckedStaticApplicationV1>::read(input)?,
                    expressions: Vec::<u32>::read(input)?,
                })
            }
        })
    }
}

record!(StaticCallableProgramV1 {
    parameter_count: u32,
    local_count: u32,
    root: crate::semantic::operational::OperationalOpV1,
    calls: Vec<StaticCallableCallSiteV1>,
    patterns: Vec<StaticCallablePatternV1>,
    conformance_evidence: Vec<CallableConformanceEvidenceNodeV1>,
    static_constant_reads: Vec<StaticConstantSymbolV1>,
    applications: StaticCallableApplicationRowsV1,
});

record!(StaticCallableBodyRecordV1 {
    callable: StableCallableRef,
    lane: StaticCallableBodyLaneV1,
    program: StaticCallableProgramV1,
});

record!(CanonicalStaticProgramV1 {
    owner: StableDeclarationRef,
    parameter_count: u32,
    local_count: u32,
    root: OperationalOpV1,
    applications: Vec<CanonicalCheckedStaticApplicationV1>,
    kinded_parameters: Vec<u32>,
    static_constant_reads: Vec<StaticConstantSymbolV1>,
    dependencies: Vec<StaticSemanticDependencyV1>,
    result: StaticValueDomainV1,
    input_fingerprint: u64,
    module_binding_fingerprint: Option<u64>,
    pattern_table: CanonicalStaticPatternTableV1,
});

record!(StaticDefinitionRecordV1 {
    id: StableDeclarationRef,
    signature: StaticDefinitionSignatureV1,
    source: SpanV1,
    alias_info: Option<StableDeclarationRef>,
    canonical_program: CanonicalStaticProgramV1,
    diagnostics: Vec<CallableEvidenceDiagnosticV1>,
});

tagged!(StaticConstantOutcomeV1 {
    0 => Reduced { value: ArtifactStaticValueId }
});

/// Input revision used by generative static evaluation. Older semantic worlds
/// retained only the low word of the initializer fingerprint.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct StaticConstantInputRevision(pub Fingerprint128);

impl Wire for StaticConstantInputRevision {
    fn write(&self, out: &mut BinaryWriter) -> Result<(), ArtifactError> {
        if out.legacy_v3_world {
            let low = u64::try_from(u128::from_be_bytes(self.0.0)).map_err(|_| invalid("static constant input revision does not fit semantic world V3"))?;
            low.write(out)
        } else {
            self.0.write(out)
        }
    }

    fn read(input: &mut Decode<'_>) -> Result<Self, ArtifactError> {
        match input.semantic_world_schema {
            Some(schema) if schema < SEMANTIC_WORLD_SCHEMA_V27 => Ok(Self(Fingerprint128::from_u128(u64::read(input)?.into()))),
            _ => Ok(Self(Fingerprint128::read(input)?)),
        }
    }
}

record!(StaticConstantRecordV1 {
    symbol: StaticConstantSymbolV1,
    declaration_source: SpanV1,
    initializer_source: SpanV1,
    input_fingerprint: StaticConstantInputRevision,
    dependencies: Vec<StaticSemanticDependencyV1>,
    static_constant_reads: Vec<StaticConstantSymbolV1>,
    record_key_static_constant_reads: Vec<StaticConstantSymbolV1>,
    result_type: Option<ArtifactTypeId>,
    outcome: StaticConstantOutcomeV1,
    lkg_value: Option<ArtifactStaticValueId>,
    diagnostics: Vec<CallableEvidenceDiagnosticV1>,
});

tagged!(ModuleStaticBindingPhaseV1 {
    0 => StaticConstant,
    1 => Runtime
});

record!(ModuleStaticBindingRecordV1 {
    symbol: StaticConstantSymbolV1,
    source_body: StableCallableRef,
    source_binding_ordinal: u32,
    phase: ModuleStaticBindingPhaseV1,
    declaration_source: SpanV1,
    initializer_source: Option<SpanV1>,
});

record!(ModuleStaticBindingVisibleNameV1 {
    name: Box<str>,
    symbol: StaticConstantSymbolV1,
});

record!(ModuleStaticBindingIndexV1 {
    module: StableModuleRef,
    bindings: Vec<ModuleStaticBindingRecordV1>,
    visible_names: Vec<ModuleStaticBindingVisibleNameV1>,
});

tagged!(AssociatedMemberV1 {
    0 => Variant { variant: StableVariantRef },
    1 => DataConstructor { owner: StableDeclarationRef },
    2 => DataComponent { owner: StableDeclarationRef, index: u32 },
    3 => StaticDomain { declaration: StableAssociatedStaticDomainDeclarationRef },
    4 => TypeMember { owner: StableDeclarationRef, selector: TypeMemberSelectorV1 },
});

tagged!(SemanticDenotationV1 {
    0 => TypeForm { ty: ArtifactTypeId },
    1 => Kind { kind: ArtifactKindId },
    2 => StaticDomain { domain: ArtifactStaticDomainId },
    3 => StaticTerm { term: ArtifactTypeId },
    4 => StaticApplication { body: StableDeclarationRef, ordinal: u32 },
    5 => AssociatedValue { value: AssociatedValueDenotationV1 },
    6 => BehavioralFamily { family: BehavioralFamilyDenotationV1 },
    7 => ModuleDescriptor { module: StableModuleRef },
});

tagged!(AssociatedValueDenotationV1 {
    0 => Exact {
        owner_form: ArtifactTypeId,
        lookup_owner: StableDeclarationRef,
        member: AssociatedMemberV1,
        target: Option<InvocationTargetV1>
    },
    1 => Family {
        owner_form: ArtifactTypeId,
        lookup_owner: StableDeclarationRef,
        family: AssociatedFamilyIdentityV1,
        members: Vec<CapturedAssociatedMemberV1>
    },
});

record!(AssociatedFamilyIdentityV1 {
    owner: StableDeclarationRef,
    selector: TypeMemberSelectorV1,
});

record!(CapturedAssociatedMemberV1 {
    operation: FamilyOperationShapeV1,
    member: AssociatedMemberV1,
    target: Option<InvocationTargetV1>,
});

record!(CapturedBehavioralMemberV1 {
    operation: FamilyOperationShapeV1,
    target: InvocationTargetV1,
    conditional: Option<ConditionalDispatchSelectionV1>,
});

record!(BehavioralFamilyDenotationV1 {
    receiver_type: ArtifactTypeId,
    receiver_application: Option<ArtifactTypeId>,
    spec: BehavioralFamilySpecV1,
    members: Vec<CapturedBehavioralMemberV1>,
});

tagged!(#[derive(serde::Serialize)] BehavioralFamilySpecV1 {
    0 => Exact { selector: ExactSelectorV1 },
    1 => Pattern { pattern: SelectorPatternSpecV1 }
});

record!(#[derive(serde::Serialize)] ExactSelectorV1 {
    base: TypeMemberSelectorV1,
    kind: SelectorKindV1,
    slots: Vec<SelectorSlotV1>,
});

tagged!(#[derive(serde::Serialize)] SelectorBasePatternV1 {
    0 => Named { name: Box<str> },
    1 => Subscript,
    // Tag 2 is permanently reserved for PortableSurfaceRestDomainV1::Declared (R2).
    3 => Any,
});

record!(#[derive(serde::Serialize)] SelectorPatternSpecV2 {
    base: SelectorBasePatternV1,
    kind: SelectorKindPatternV1,
    prefix: Vec<SelectorSlotV1>,
    suffix: Vec<SelectorSlotV1>,
    has_gap: bool,
});

record!(#[derive(serde::Serialize)] SelectorPatternSpecV1 {
    base: TypeMemberSelectorV1,
    kind: SelectorKindPatternV1,
    prefix: Vec<SelectorSlotV1>,
    suffix: Vec<SelectorSlotV1>,
    has_gap: bool,
});

tagged!(#[derive(serde::Serialize)] SelectorKindV1 {
    0 => Getter,
    1 => Setter,
    2 => Method,
    3 => SubscriptGet,
    4 => SubscriptSet,
});

#[derive(Clone, Debug, Eq, PartialEq, serde::Serialize)]
pub enum SelectorKindPatternV1 {
    AnyNamed,
    NamedAccessors,
    AnySubscript,
    Exact {
        kind: SelectorKindV1,
    },
    /// V79 wildcard selector kind (`tag 4`).
    Any,
}

impl Wire for SelectorKindPatternV1 {
    fn write(&self, out: &mut BinaryWriter) -> Result<(), ArtifactError> {
        match self {
            Self::AnyNamed => out.write_u8(0),
            Self::NamedAccessors => out.write_u8(1),
            Self::AnySubscript => out.write_u8(2),
            Self::Exact { kind } => {
                out.write_u8(3);
                kind.write(out)?;
            }
            Self::Any => {
                if out.legacy_pre_v79_world {
                    return Err(invalid("SelectorKindPatternV1::Any requires semantic world schema V79"));
                }
                out.write_u8(4);
            }
        }
        Ok(())
    }

    fn read(input: &mut Decode<'_>) -> Result<Self, ArtifactError> {
        input.nested(|input| {
            Ok(match input.reader.read_u8()? {
                0 => Self::AnyNamed,
                1 => Self::NamedAccessors,
                2 => Self::AnySubscript,
                3 => Self::Exact {
                    kind: SelectorKindV1::read(input)?,
                },
                4 if input.semantic_world_schema.is_none_or(|schema| schema >= SEMANTIC_WORLD_SCHEMA_V79) => Self::Any,
                _ => return Err(invalid("invalid SelectorKindPatternV1 tag for semantic-world schema")),
            })
        })
    }
}

tagged!(#[derive(serde::Serialize)] SelectorSlotV1 {
    0 => Positional,
    1 => Label { label: Box<str> }
});

record!(FamilyOperationShapeV1 {
    kind: SelectorKindV1,
    slots: Vec<SelectorSlotV1>,
});

tagged!(InvocationTargetV1 {
    0 => Behavioral { callable: StableCallableRef },
    1 => VariantConstructor { variant: StableVariantRef },
    2 => DataConstructor { owner: StableDeclarationRef },
    3 => DataComponent { owner: StableDeclarationRef, index: u32 }
});

record!(ConditionalDispatchSelectionV1 {
    impl_id: StableImplRef,
    callable: StableCallableRef,
    declaring_owner: StableDeclarationRef,
    side: u8,
});

tagged!(AssociatedFamilyKindV1 {
    0 => Variant,
    1 => DataConstructor,
    2 => StaticDomain,
    3 => TypeMember,
    4 => IntrinsicTypeMember,
});

record!(AssociatedFamilyRecordV1 {
    selector: TypeMemberSelectorV1,
    kind: AssociatedFamilyKindV1,
    members: Vec<AssociatedMemberV1>,
});

record!(AssociatedSurfaceRecordV1 {
    owner: StableDeclarationRef,
    families: Vec<AssociatedFamilyRecordV1>,
});

record!(SemanticWorldV3 {
    type_graph: TypeGraphV1,
    structural_contracts: StructuralPrimaryContractsV1,
    enum_requirements: Vec<EnumRequirementOwnerV1>,
    static_values: StaticValueGraphV1,
    static_definitions: Vec<StaticDefinitionRecordV1>,
    static_constants: Vec<StaticConstantRecordV1>,
    module_static_bindings: Vec<ModuleStaticBindingIndexV1>,
    witness_plans: Vec<WitnessPlanV1>,
    derived_conformance_rules: Vec<DerivedConformanceRuleRecordV1>,
    callable_signatures: Vec<CallableSignatureRecordV1>,
    callable_definitions: Vec<CallableDefinitionRecordV1>,
    callable_analyses: Vec<CallableAnalysisRecordV1>,
    trait_surfaces: Vec<TraitSurfaceRecordV1>,
    dispatch_surfaces: Vec<DeclarationSurfaceRecordV1>,
    conditional_inherent_sets: Vec<ConditionalInherentSetV1>,
    conformance_heads: Vec<ConformanceHeadRecordV1>,
    constructor_initializations: Vec<ConstructorInitializationRecordV2>,
    type_member_declarations: Vec<TypeMemberDeclarationRecordV1>,
    associated_static_domains: Vec<AssociatedStaticDomainRecordV1>,
    static_case_catalogs: Vec<StaticDomainCaseCatalogRecordV1>,
    static_case_signatures: Vec<StaticCaseSignatureRecordV1>,
    associated_surfaces: Vec<AssociatedSurfaceRecordV1>,
});

#[derive(Clone, Copy)]
pub(super) enum StructuralValidationAuthority<'a> {
    V1(&'a StructuralPrimaryContractsV1),
    V2(&'a StructuralPrimaryContractsV2),
    // Only constructed after successful structural validation.
    V2Ordered(&'a StructuralPrimaryContractsV2),
}

impl StructuralValidationAuthority<'_> {
    fn validate_with_allocation_budget(&self, limits: &ValidationLimits, allocations: &mut AllocationBudget) -> Result<(), ArtifactError> {
        match self {
            Self::V1(contracts) => contracts.validate_with_allocation_budget(limits, allocations),
            Self::V2(contracts) | Self::V2Ordered(contracts) => contracts.validate_with_allocation_budget(limits, allocations),
        }
    }

    pub(super) fn enum_contracts(&self) -> &[crate::semantic::aggregates::EnumInfoV1] {
        match self {
            Self::V1(contracts) => &contracts.enum_contracts,
            Self::V2(contracts) | Self::V2Ordered(contracts) => &contracts.enum_contracts,
        }
    }

    pub(super) fn data_contracts(&self) -> &[crate::semantic::aggregates::DataInfoV1] {
        match self {
            Self::V1(contracts) => &contracts.data_contracts,
            Self::V2(contracts) | Self::V2Ordered(contracts) => &contracts.data_contracts,
        }
    }

    pub(super) fn variant_contracts(&self) -> &[crate::semantic::aggregates::VariantInfoV1] {
        match self {
            Self::V1(contracts) => &contracts.variant_contracts,
            Self::V2(contracts) | Self::V2Ordered(contracts) => &contracts.variant_contracts,
        }
    }

    pub(super) fn has_declaration(&self, owner: &StableDeclarationRef) -> bool {
        let shell = match self {
            Self::V1(contracts) => contracts.declaration_shells.iter().any(|row| &row.declaration == owner),
            Self::V2(contracts) => contracts.declaration_shells.iter().any(|row| &row.declaration == owner),
            Self::V2Ordered(contracts) => contracts.declaration_shells.binary_search_by(|row| row.declaration.cmp(owner)).is_ok(),
        };
        shell || self.data_contracts().iter().any(|row| &row.owner == owner) || self.enum_contracts().iter().any(|row| &row.owner == owner)
    }

    /// Reports whether `owner` is local and present, or is owned by a project
    /// this world does not publish; upstream owners are checked when a
    /// package composes over its prefix authority.
    pub(super) fn has_declaration_or_upstream(&self, owner: &StableDeclarationRef) -> bool {
        self.has_declaration(owner) || self.is_upstream(owner)
    }

    /// Reports whether `owner` belongs to a project with no declaration shell
    /// in this world, i.e. an upstream authority this world only references.
    pub(super) fn is_upstream(&self, owner: &StableDeclarationRef) -> bool {
        self.is_upstream_project(&owner.module.project)
    }

    fn is_upstream_project(&self, project: &StableProjectRef) -> bool {
        let local = |declaration: &StableDeclarationRef| &declaration.module.project == project;
        let published = match self {
            Self::V1(contracts) => contracts.declaration_shells.iter().any(|row| local(&row.declaration)),
            Self::V2(contracts) => contracts.declaration_shells.iter().any(|row| local(&row.declaration)),
            // StableDeclarationRef orders by module, whose first key is
            // project. Project membership is therefore a contiguous range.
            Self::V2Ordered(contracts) => contracts
                .declaration_shells
                .binary_search_by(|row| row.declaration.module.project.cmp(project))
                .is_ok(),
        };
        !published
    }

    pub(super) fn declaration_generic_signature(&self, owner: &StableDeclarationRef) -> Option<&crate::semantic::aggregates::GenericSignatureV1> {
        use crate::semantic::type_store::ParameterOwnerV1;
        match self {
            Self::V1(contracts) => contracts
                .generic_signatures
                .iter()
                .find(|signature| matches!(&signature.owner, ParameterOwnerV1::Declaration { owner: candidate } if candidate == owner))
                .or_else(|| {
                    contracts
                        .data_contracts
                        .iter()
                        .find(|row| &row.owner == owner)
                        .and_then(|row| row.generic_signature.as_ref())
                })
                .or_else(|| {
                    contracts
                        .enum_contracts
                        .iter()
                        .find(|row| &row.owner == owner)
                        .and_then(|row| row.generic_signature.as_ref())
                }),
            Self::V2(contracts) | Self::V2Ordered(contracts) => {
                let shell = match self {
                    Self::V2Ordered(_) => contracts
                        .declaration_shells
                        .binary_search_by(|row| row.declaration.cmp(owner))
                        .ok()
                        .map(|index| &contracts.declaration_shells[index]),
                    _ => contracts.declaration_shells.iter().find(|row| &row.declaration == owner),
                };
                shell
                    .and_then(|row| row.generic_signature.as_ref())
                    .or_else(|| {
                        contracts
                            .generic_signatures
                            .iter()
                            .find(|signature| matches!(&signature.owner, ParameterOwnerV1::Declaration { owner: candidate } if candidate == owner))
                    })
                    .or_else(|| {
                        contracts
                            .data_contracts
                            .iter()
                            .find(|row| &row.owner == owner)
                            .and_then(|row| row.generic_signature.as_ref())
                    })
                    .or_else(|| {
                        contracts
                            .enum_contracts
                            .iter()
                            .find(|row| &row.owner == owner)
                            .and_then(|row| row.generic_signature.as_ref())
                    })
            }
        }
    }

    pub(super) fn alias_form(&self, owner: &StableDeclarationRef) -> Option<ArtifactTypeId> {
        match self {
            Self::V1(contracts) => contracts
                .hierarchy_and_aliases
                .iter()
                .find(|row| &row.declaration == owner)
                .and_then(|row| row.aliased_type),
            Self::V2(contracts) | Self::V2Ordered(contracts) => contracts.type_aliases.iter().find(|row| &row.declaration == owner).map(|row| row.form),
        }
    }
}

#[derive(Clone, Copy)]
pub(super) struct CallableAnalysisValidationView<'a> {
    pub(super) callable: &'a StableCallableRef,
    pub(super) body_range: &'a SpanV1,
    pub(super) status: &'a CallableAnalysisStatusV1,
    pub(super) flow_graph: &'a CallableFlowGraphV1,
    pub(super) constructor_super_initializer: Option<&'a ConstructorSuperInitializerV1>,
    pub(super) expressions: &'a [CallableExpressionRowV1],
    pub(super) case_trait_dispatches: &'a [CallableCaseTraitDispatchV1],
    pub(super) checked_case_operators: &'a [CallableCheckedCaseOperatorV1],
    pub(super) legacy_case_operators: bool,
    pub(super) checked_case_calls: &'a [CallableCheckedCaseCallTransferV1],
    pub(super) checked_case_result_bindings: &'a [CallableCheckedCaseResultBindingV1],
    pub(super) static_applications: &'a [CallableStaticApplicationV1],
    pub(super) tuple_constructions: &'a [CallableTupleConstructionV1],
    pub(super) tuple_at: &'a [CallableTupleAtV1],
    pub(super) actual_scalar_arguments: &'a [CallableActualScalarArgumentsV1],
    pub(super) checked_pack_arguments: &'a [CallableCheckedPackArgumentsV1],
    pub(super) conformance_evidence: &'a [CallableConformanceEvidenceNodeV1],
    pub(super) bindings: &'a [CallableBindingRowV1],
    pub(super) for_iteration_lanes: &'a [CallableForIterationLaneV1],
    pub(super) positional_expansions: &'a [CallablePositionalExpansionV1],
    pub(super) known_invalid_positional_expansions: &'a [CallableKnownInvalidPositionalExpansionV1],
    pub(super) type_tests: &'a [CallableTypeTestV1],
    pub(super) existential_coercions: &'a [CallableExistentialCoercionV1],
    pub(super) sequence_literals: &'a [CallableSequenceLiteralV1],
    pub(super) associated_resolutions: &'a [CallableAssociatedResolutionV1],
    pub(super) callable_reference_resolutions: &'a [CallableReferenceResolutionV1],
    pub(super) family_applications: &'a [CallableFamilyApplicationV1],
    pub(super) local_proof_graph: Option<&'a CallableProofGraphV1>,
    pub(super) match_resolutions: &'a [CallableMatchResolutionV1],
    pub(super) pattern_site_resolutions: &'a [CallablePatternSiteResolutionV1],
    pub(super) entry_flow: &'a CallableFlowStateSummaryV1,
    pub(super) normal_returns: &'a [CallableNormalReturnV1],
    pub(super) throws: &'a [CallableFlowStateSummaryV1],
    pub(super) explanations: &'a [CallableExplanationNodeV1],
    pub(super) return_explanation: Option<u32>,
    pub(super) diagnostic_cause_count: u32,
    pub(super) diagnostics: &'a [CallableEvidenceDiagnosticV1],
    pub(super) dependencies: &'a [StableCallableRef],
    pub(super) semantic_dependencies: &'a [StaticSemanticDependencyV1],
}

impl<'a> From<&'a CallableAnalysisRecordV1> for CallableAnalysisValidationView<'a> {
    fn from(record: &'a CallableAnalysisRecordV1) -> Self {
        Self {
            callable: &record.callable,
            body_range: &record.body_range,
            status: &record.status,
            flow_graph: &record.flow_graph,
            constructor_super_initializer: record.constructor_super_initializer.as_ref(),
            expressions: &record.expressions,
            case_trait_dispatches: &[],
            checked_case_operators: &[],
            legacy_case_operators: true,
            checked_case_calls: &[],
            checked_case_result_bindings: &[],
            static_applications: &[],
            tuple_constructions: &[],
            tuple_at: &[],
            actual_scalar_arguments: &[],
            checked_pack_arguments: &[],
            conformance_evidence: &record.conformance_evidence,
            bindings: &record.bindings,
            for_iteration_lanes: &record.for_iteration_lanes,
            positional_expansions: &record.positional_expansions,
            known_invalid_positional_expansions: &record.known_invalid_positional_expansions,
            type_tests: &record.type_tests,
            existential_coercions: &record.existential_coercions,
            sequence_literals: &record.sequence_literals,
            associated_resolutions: &record.associated_resolutions,
            callable_reference_resolutions: &record.callable_reference_resolutions,
            family_applications: &record.family_applications,
            local_proof_graph: record.local_proof_graph.as_ref(),
            match_resolutions: &record.match_resolutions,
            pattern_site_resolutions: &record.pattern_site_resolutions,
            entry_flow: &record.entry_flow,
            normal_returns: &record.normal_returns,
            throws: &record.throws,
            explanations: &record.explanations,
            return_explanation: record.return_explanation,
            diagnostic_cause_count: record.diagnostic_cause_count,
            diagnostics: &record.diagnostics,
            dependencies: &record.dependencies,
            semantic_dependencies: &record.semantic_dependencies,
        }
    }
}

impl<'a> From<&'a CallableAnalysisRecordV2> for CallableAnalysisValidationView<'a> {
    fn from(record: &'a CallableAnalysisRecordV2) -> Self {
        Self {
            callable: &record.callable,
            body_range: &record.body_range,
            status: &record.status,
            flow_graph: &record.flow_graph,
            constructor_super_initializer: record.constructor_super_initializer.as_ref(),
            expressions: &record.expressions,
            case_trait_dispatches: record.case_trait_dispatches.rows(),
            checked_case_operators: &record.checked_case_operators.rows,
            legacy_case_operators: record.checked_case_operators.legacy,
            checked_case_calls: &record.checked_case_calls.0,
            checked_case_result_bindings: &record.checked_case_result_bindings.0,
            static_applications: &record.static_applications.0,
            tuple_constructions: &record.tuple_constructions.0,
            tuple_at: &record.tuple_at.0,
            actual_scalar_arguments: &record.actual_scalar_arguments.0,
            checked_pack_arguments: &record.checked_pack_arguments.0,
            conformance_evidence: &record.conformance_evidence,
            bindings: &record.bindings,
            for_iteration_lanes: &record.for_iteration_lanes,
            positional_expansions: &record.positional_expansions,
            known_invalid_positional_expansions: &record.known_invalid_positional_expansions,
            type_tests: &record.type_tests,
            existential_coercions: &record.existential_coercions,
            sequence_literals: &record.sequence_literals,
            associated_resolutions: &record.associated_resolutions,
            callable_reference_resolutions: &record.callable_reference_resolutions,
            family_applications: &record.family_applications,
            local_proof_graph: record.local_proof_graph.as_ref(),
            match_resolutions: &record.match_resolutions,
            pattern_site_resolutions: &record.pattern_site_resolutions,
            entry_flow: &record.entry_flow,
            normal_returns: &record.normal_returns,
            throws: &record.throws,
            explanations: &record.explanations,
            return_explanation: record.return_explanation,
            diagnostic_cause_count: record.diagnostic_cause_count,
            diagnostics: &record.diagnostics,
            dependencies: &record.dependencies,
            semantic_dependencies: &record.semantic_dependencies,
        }
    }
}

#[derive(Clone, Copy)]
pub(super) enum CallableAnalysisValidationSet<'a> {
    V1(&'a [CallableAnalysisRecordV1]),
    V2(&'a [CallableAnalysisRecordV2]),
}

pub(super) enum CallableAnalysisValidationIter<'a> {
    V1(std::slice::Iter<'a, CallableAnalysisRecordV1>),
    V2(std::slice::Iter<'a, CallableAnalysisRecordV2>),
}

impl<'a> Iterator for CallableAnalysisValidationIter<'a> {
    type Item = CallableAnalysisValidationView<'a>;

    fn next(&mut self) -> Option<Self::Item> {
        match self {
            Self::V1(records) => records.next().map(Into::into),
            Self::V2(records) => records.next().map(Into::into),
        }
    }
}

impl CallableAnalysisValidationSet<'_> {
    pub(super) fn len(&self) -> usize {
        match self {
            Self::V1(records) => records.len(),
            Self::V2(records) => records.len(),
        }
    }

    pub(super) fn iter(&self) -> CallableAnalysisValidationIter<'_> {
        match self {
            Self::V1(records) => CallableAnalysisValidationIter::V1(records.iter()),
            Self::V2(records) => CallableAnalysisValidationIter::V2(records.iter()),
        }
    }

    pub(super) fn is_strictly_sorted(&self) -> bool {
        let mut previous = None;
        for record in self.iter() {
            if previous.is_some_and(|owner| owner >= record.callable) {
                return false;
            }
            previous = Some(record.callable);
        }
        true
    }

    pub(super) fn find_by_callable(&self, callable: &StableCallableRef) -> Option<CallableAnalysisValidationView<'_>> {
        match self {
            Self::V1(records) => records
                .binary_search_by(|record| record.callable.cmp(callable))
                .ok()
                .map(|index| (&records[index]).into()),
            Self::V2(records) => records
                .binary_search_by(|record| record.callable.cmp(callable))
                .ok()
                .map(|index| (&records[index]).into()),
        }
    }
}

pub(super) type UpstreamCallableAuthorityFn<'a> = &'a dyn Fn(&StableCallableRef, &mut AllocationBudget) -> Result<(), ArtifactError>;
type UpstreamInvocationAuthorityFn<'a> = &'a dyn Fn(&InvocationTargetV1, &mut AllocationBudget) -> Result<(), ArtifactError>;

#[derive(Clone, Copy)]
struct SemanticWorldValidationView<'a> {
    pub(super) type_graph: &'a TypeGraphV1,
    pub(super) structural: StructuralValidationAuthority<'a>,
    pub(super) enum_requirements: &'a [EnumRequirementOwnerV1],
    pub(super) static_values: &'a StaticValueGraphV1,
    pub(super) static_definitions: &'a [StaticDefinitionRecordV1],
    pub(super) static_constants: &'a [StaticConstantRecordV1],
    pub(super) module_static_bindings: &'a [ModuleStaticBindingIndexV1],
    pub(super) witness_plans: &'a [WitnessPlanV1],
    pub(super) derived_conformance_rules: &'a [DerivedConformanceRuleRecordV1],
    pub(super) callable_signatures: &'a [CallableSignatureRecordV1],
    pub(super) callable_definitions: &'a [CallableDefinitionRecordV1],
    pub(super) callable_analyses: CallableAnalysisValidationSet<'a>,
    pub(super) trait_surfaces: &'a [TraitSurfaceRecordV1],
    pub(super) dispatch_surfaces: &'a [DeclarationSurfaceRecordV1],
    pub(super) conditional_inherent_sets: &'a [ConditionalInherentSetV1],
    pub(super) conformance_heads: &'a [ConformanceHeadRecordV1],
    pub(super) type_member_declarations: &'a [TypeMemberDeclarationRecordV1],
    pub(super) associated_static_domains: &'a [AssociatedStaticDomainRecordV1],
    pub(super) static_case_catalogs: &'a [StaticDomainCaseCatalogRecordV1],
    pub(super) static_case_signatures: &'a [StaticCaseSignatureRecordV1],
    pub(super) associated_surfaces: &'a [AssociatedSurfaceRecordV1],
    pub(super) static_callable_bodies: Option<&'a [StaticCallableBodyRecordV1]>,
    upstream_callable_authority: Option<UpstreamCallableAuthorityFn<'a>>,
    external_callable_projects: Option<&'a [StableProjectRef]>,
    upstream_structural_invocation_authority: Option<UpstreamInvocationAuthorityFn<'a>>,
    #[cfg(test)]
    scan_callable_signatures: bool,
    #[cfg(test)]
    scan_declaration_shells: bool,
}

impl<'a> From<&'a SemanticWorldV3> for SemanticWorldValidationView<'a> {
    fn from(world: &'a SemanticWorldV3) -> Self {
        Self {
            type_graph: &world.type_graph,
            structural: StructuralValidationAuthority::V1(&world.structural_contracts),
            enum_requirements: &world.enum_requirements,
            static_values: &world.static_values,
            static_definitions: &world.static_definitions,
            static_constants: &world.static_constants,
            module_static_bindings: &world.module_static_bindings,
            witness_plans: &world.witness_plans,
            derived_conformance_rules: &world.derived_conformance_rules,
            callable_signatures: &world.callable_signatures,
            callable_definitions: &world.callable_definitions,
            callable_analyses: CallableAnalysisValidationSet::V1(&world.callable_analyses),
            trait_surfaces: &world.trait_surfaces,
            dispatch_surfaces: &world.dispatch_surfaces,
            conditional_inherent_sets: &world.conditional_inherent_sets,
            conformance_heads: &world.conformance_heads,
            type_member_declarations: &world.type_member_declarations,
            associated_static_domains: &world.associated_static_domains,
            static_case_catalogs: &world.static_case_catalogs,
            static_case_signatures: &world.static_case_signatures,
            associated_surfaces: &world.associated_surfaces,
            static_callable_bodies: None,
            upstream_callable_authority: None,
            external_callable_projects: None,
            upstream_structural_invocation_authority: None,
            #[cfg(test)]
            scan_callable_signatures: false,
            #[cfg(test)]
            scan_declaration_shells: false,
        }
    }
}

impl SemanticWorldV3 {
    pub fn encode(&self) -> Result<Vec<u8>, ArtifactError> {
        if self.type_graph.uses_scoped_open_tuples() {
            return Err(invalid("scoped open Tuple terms require semantic world schema V56"));
        }
        if self.type_graph.uses_open_kinded_lanes() {
            return Err(invalid("open kinded lane terms require semantic world schema V59"));
        }
        if self.type_graph.uses_wildcard_selector_patterns() {
            return Err(invalid("wildcard selector patterns require semantic world schema V79"));
        }
        self.validate(&ValidationLimits::default())?;
        let mut out = BinaryWriter::new();
        out.write_u32(SEMANTIC_WORLD_SCHEMA_V3);
        out.legacy_native_identity = true;
        out.legacy_v3_world = true;
        out.legacy_pre_v58_world = true;
        self.write(&mut out)?;
        Ok(out.into_vec())
    }

    pub fn decode_with_allocation_budget(bytes: &[u8], limits: &ValidationLimits, transaction: &mut AllocationBudget) -> Result<Self, ArtifactError> {
        let section_limit = usize::try_from(limits.max_decoded_section_bytes).map_err(|_| allocation_error(AllocationError::Overflow))?;
        let mut section = transaction.child(section_limit);
        let world = {
            let mut input = Decode {
                reader: BinaryReader::new(bytes),
                limits: *limits,
                allocations: &mut section,
                items_left: limits.max_semantic_entries_per_family,
                depth: 0,
                semantic_world_schema: None,
            };
            let schema = input.reader.read_u32()?;
            if schema != SEMANTIC_WORLD_SCHEMA_V3 {
                return Err(invalid("unsupported semantic world schema"));
            }
            input.semantic_world_schema = Some(schema);
            let world = Self::read(&mut input)?;
            if world.type_graph.uses_scoped_open_tuples() {
                return Err(invalid("scoped open Tuple terms require semantic world schema V56"));
            }
            if world.type_graph.uses_open_kinded_lanes() {
                return Err(invalid("open kinded lane terms require semantic world schema V59"));
            }
            if world.type_graph.uses_wildcard_selector_patterns() {
                return Err(invalid("wildcard selector patterns require semantic world schema V79"));
            }
            if input.reader.has_remaining() {
                return Err(invalid("trailing semantic world bytes"));
            }
            world
        };
        world.validate_with_allocation_budget(limits, &mut section)?;
        transaction.commit_child(section).map_err(allocation_error)?;
        Ok(world)
    }

    pub fn decode_with_budget(bytes: &[u8], limits: &ValidationLimits, remaining_budget: &mut u64) -> Result<Self, ArtifactError> {
        let available = usize::try_from(*remaining_budget).map_err(|_| allocation_error(AllocationError::Overflow))?;
        let mut transaction = AllocationBudget::new(available);
        let world = Self::decode_with_allocation_budget(bytes, limits, &mut transaction)?;
        *remaining_budget = u64::try_from(transaction.remaining()).map_err(|_| allocation_error(AllocationError::Overflow))?;
        Ok(world)
    }

    pub fn decode(bytes: &[u8], limits: &ValidationLimits) -> Result<Self, ArtifactError> {
        let mut budget = limits.max_decoded_section_bytes;
        Self::decode_with_budget(bytes, limits, &mut budget)
    }

    pub fn validate(&self, limits: &ValidationLimits) -> Result<(), ArtifactError> {
        let limit = usize::try_from(limits.max_decoded_section_bytes).map_err(|_| allocation_error(AllocationError::Overflow))?;
        let mut allocations = AllocationBudget::new(limit);
        SemanticWorldValidationView::from(self).validate_inner(limits, &mut allocations)
    }

    /// Validates semantic references against the caller's load transaction.
    pub fn validate_with_allocation_budget(&self, limits: &ValidationLimits, transaction: &mut AllocationBudget) -> Result<(), ArtifactError> {
        let section_limit = usize::try_from(limits.max_decoded_section_bytes).map_err(|_| allocation_error(AllocationError::Overflow))?;
        let mut allocations = transaction.child(section_limit);
        SemanticWorldValidationView::from(self).validate_inner(limits, &mut allocations)?;
        transaction.commit_child(allocations).map_err(allocation_error)
    }
}

impl SemanticWorldValidationView<'_> {
    fn validate_inner(&self, limits: &ValidationLimits, allocations: &mut AllocationBudget) -> Result<(), ArtifactError> {
        self.type_graph.validate(limits)?;
        self.type_graph.validate_scoped_tuple_topology(allocations)?;
        self.type_graph.validate_scoped_binders(limits, allocations)?;
        self.structural.validate_with_allocation_budget(limits, allocations)?;
        let mut checked = *self;
        // Raw V1 and standalone proof-authority entry points retain their
        // original scans. The V2 shell table is ordered only after the
        // successful structural pass above, never merely because it is V2.
        let use_order = true;
        #[cfg(test)]
        let use_order = use_order && !self.scan_declaration_shells;
        if use_order && let StructuralValidationAuthority::V2(contracts) = checked.structural {
            checked.structural = StructuralValidationAuthority::V2Ordered(contracts);
        }
        checked.validate_after_structural(limits, allocations)
    }

    fn validate_after_structural(&self, limits: &ValidationLimits, allocations: &mut AllocationBudget) -> Result<(), ArtifactError> {
        self.static_values.validate_with_allocation_budget(limits, allocations)?;
        if self.witness_plans.len() > limits.max_semantic_entries_per_family
            || self.derived_conformance_rules.len() > limits.max_semantic_entries_per_family
            || self.callable_signatures.len() > limits.max_semantic_entries_per_family
            || self.callable_definitions.len() > limits.max_semantic_entries_per_family
            || self.callable_analyses.len() > limits.max_semantic_entries_per_family
            || self.trait_surfaces.len() > limits.max_semantic_entries_per_family
            || self.dispatch_surfaces.len() > limits.max_semantic_entries_per_family
            || self.conditional_inherent_sets.len() > limits.max_semantic_entries_per_family
            || self.conformance_heads.len() > limits.max_semantic_entries_per_family
            || self.type_member_declarations.len() > limits.max_semantic_entries_per_family
            || self.associated_static_domains.len() > limits.max_semantic_entries_per_family
            || self.static_case_catalogs.len() > limits.max_semantic_entries_per_family
            || self.static_case_signatures.len() > limits.max_semantic_entries_per_family
            || self.static_definitions.len() > limits.max_semantic_entries_per_family
            || self.static_constants.len() > limits.max_semantic_entries_per_family
            || self.module_static_bindings.len() > limits.max_semantic_entries_per_family
            || self.associated_surfaces.len() > limits.max_semantic_entries_per_family
            || self.enum_requirements.len() > limits.max_semantic_entries_per_family
        {
            return Err(invalid("primary family count budget exceeded"));
        }
        if self.callable_signatures.windows(2).any(|pair| pair[0].callable >= pair[1].callable) {
            return Err(invalid("callable signature owners must be unique and sorted"));
        }
        for signature in self.callable_signatures {
            validate_callable_signature(signature, limits)?;
        }
        // Static value graphs (including values paired with types) carry
        // executable acquisition evidence, not merely descriptive metadata.
        // Apply the same exact callable authority check as denotations.
        for graph in [self.static_values, &self.type_graph.values] {
            for value in &graph.values {
                if let StaticValueV1::BoundFamily { members, .. } = value {
                    for callable in members {
                        self.validate_behavioral_callable(callable, allocations)?;
                    }
                }
            }
        }
        validate_static_definitions(self, limits, allocations)?;
        validate_static_constants(self, limits)?;
        if self.callable_definitions.windows(2).any(|pair| pair[0].callable >= pair[1].callable) {
            return Err(invalid("callable definition owners must be unique and sorted"));
        }
        for definition in self.callable_definitions {
            validate_callable_definition(definition, self.type_graph, limits)?;
            if let CallableDefinitionBodyProvenanceV1::GeneratedDataComponentProjection { owner, index } = &definition.body_provenance {
                if let Some(data) = self.structural.data_contracts().iter().find(|data| &data.owner == owner) {
                    let component = data
                        .components
                        .get(*index as usize)
                        .ok_or_else(|| invalid("generated getter references an absent data component"))?;
                    if component.local_name.starts_with('_') || component.local_name.as_ref() != definition.signature.selector.as_ref() {
                        return Err(invalid("generated getter selector disagrees with its data component"));
                    }
                } else if !self.structural.is_upstream(owner) {
                    return Err(invalid("generated getter has no data declaration authority"));
                }
            }
            if let Ok(index) = self
                .callable_signatures
                .binary_search_by(|signature| signature.callable.cmp(&definition.callable))
                && self.callable_signatures[index] != definition.signature
            {
                let canonical = &self.callable_signatures[index];
                let embedded = &definition.signature;
                return Err(crate::ValidationError::ReferentialIntegrity(format!(
                    "callable definition signature disagrees with the canonical signature row for {:?}: return_validation canonical={:?} embedded={:?}; inferred_return differs={}; declaration fields differ={}",
                    definition.callable,
                    canonical.return_validation,
                    embedded.return_validation,
                    canonical.inferred_return != embedded.inferred_return,
                    !same_callable_declaration_fields(canonical, embedded),
                )).into());
            }
        }
        if self.trait_surfaces.windows(2).any(|pair| pair[0].declaration >= pair[1].declaration) {
            return Err(invalid("trait surface owners must be unique and sorted"));
        }
        let total_diagnostics = self.trait_surfaces.iter().map(|s| s.diagnostics.len()).sum::<usize>();
        let mut trait_diagnostic_causes = allocations.vector::<u32>(total_diagnostics).map_err(allocation_error)?;
        for surface in self.trait_surfaces {
            validate_trait_surface(surface, self.callable_signatures, self.type_graph, limits)?;
            for diagnostic in &surface.diagnostics {
                if let Some(cause) = diagnostic.root_cause {
                    trait_diagnostic_causes.push(cause);
                }
            }
        }
        trait_diagnostic_causes.sort_unstable();
        trait_diagnostic_causes.dedup();
        if trait_diagnostic_causes
            .iter()
            .copied()
            .enumerate()
            .any(|(expected, actual)| u32::try_from(expected).ok() != Some(actual))
        {
            return Err(invalid("trait diagnostic cause ordinals must be dense and owner-canonical"));
        }
        if self.witness_plans.windows(2).any(|pair| pair[0].head_id >= pair[1].head_id) {
            return Err(invalid("witness plans must be unique and sorted by conformance-head identity"));
        }
        for witness in self.witness_plans {
            validate_witness_plan(witness, self.trait_surfaces, self.callable_signatures, self.type_graph, limits, allocations)?;
        }
        if self
            .derived_conformance_rules
            .windows(2)
            .any(|pair| pair[0].rule.head_id >= pair[1].rule.head_id)
        {
            return Err(invalid("derived conformance rules must be unique and sorted by conformance-head identity"));
        }
        for record in self.derived_conformance_rules {
            validate_derived_conformance_rule(record, self.trait_surfaces, self.callable_signatures, self.type_graph, limits, allocations)?;
        }
        if self.conformance_heads.windows(2).any(|pair| pair[0].head_id >= pair[1].head_id) {
            return Err(invalid("conformance heads must be unique and sorted by stable head identity"));
        }
        for head in self.conformance_heads {
            validate_conformance_head(head, self.type_graph, limits)?;
        }
        if self.dispatch_surfaces.windows(2).any(|pair| pair[0].declaration >= pair[1].declaration) {
            return Err(invalid("declaration surface owners must be unique and sorted"));
        }
        for surface in self.dispatch_surfaces {
            validate_declaration_surface(surface, self.callable_signatures, self.type_graph, limits)?;
        }
        if self
            .conditional_inherent_sets
            .windows(2)
            .any(|pair| compare_inherent_targets(&pair[0].target, &pair[1].target).is_ge())
        {
            return Err(invalid("conditional inherent sets must be unique and target-sorted"));
        }
        for set in self.conditional_inherent_sets {
            validate_conditional_inherent_set(set, self.callable_signatures, self.type_graph, limits)?;
        }
        if self.enum_requirements.windows(2).any(|pair| pair[0].owner >= pair[1].owner) {
            return Err(invalid("enum requirement owners must be unique and sorted"));
        }
        if self.enum_requirements.len() != self.structural.enum_contracts().len() {
            return Err(invalid("enum requirement owners do not cover every enum contract"));
        }
        for (owner, enum_contract) in self.enum_requirements.iter().zip(self.structural.enum_contracts()) {
            if owner.owner != enum_contract.owner {
                return Err(invalid("enum requirement owner ordering disagrees with enum contracts"));
            }

            if owner.requirements.len() > limits.max_semantic_entries_per_family || owner.case_statuses.len() > limits.max_semantic_entries_per_family {
                return Err(invalid("enum requirement row budget exceeded"));
            }

            for pair in owner.requirements.windows(2) {
                if pair[0].requirement >= pair[1].requirement {
                    return Err(invalid("enum requirement callable owners must be unique and sorted"));
                }
            }

            for requirement in &owner.requirements {
                let StableCallableOwnerRef::Declaration(requirement_owner) = &requirement.requirement.owner else {
                    return Err(invalid("enum requirement must reference a declaration-owned callable"));
                };
                if requirement_owner != &owner.owner
                    || requirement.requirement.side != StableDispatchSide::Instance
                    || requirement.requirement.selector.is_empty()
                    || requirement.requirement.selector.len() > limits.max_string_bytes
                    || requirement.source_order as usize >= owner.requirements.len()
                {
                    return Err(invalid("enum requirement callable identity or source order is invalid"));
                }
                if let Some(source) = &requirement.source {
                    if source.module != owner.owner.module || source.range.start > source.range.end {
                        return Err(invalid("enum requirement source span is invalid"));
                    }
                }
                validate_callable_signature(&requirement.signature, limits)?;
                if requirement.signature.callable != requirement.requirement
                    || requirement.signature.owner != owner.owner
                    || requirement.signature.side != 0
                    || requirement.signature.selector.as_ref() != requirement.requirement.selector.as_ref()
                {
                    return Err(invalid("enum requirement disagrees with its callable signature identity"));
                }
                if let Ok(index) = self
                    .callable_signatures
                    .binary_search_by(|signature| signature.callable.cmp(&requirement.requirement))
                    && self.callable_signatures[index] != requirement.signature
                {
                    return Err(invalid("enum requirement signature disagrees with its ordinary callable owner row"));
                }
            }

            let expected_case_statuses = owner
                .requirements
                .len()
                .checked_mul(enum_contract.variants.len())
                .ok_or_else(|| invalid("enum requirement case status count overflow"))?;
            if owner.case_statuses.len() != expected_case_statuses {
                return Err(invalid("enum requirement case statuses do not cover requirements and variants"));
            }
            if !enum_contract.variants.is_empty() {
                for (index, result) in owner.case_statuses.iter().enumerate() {
                    let requirement_order = index / enum_contract.variants.len();
                    let variant_order = index % enum_contract.variants.len();
                    if result.requirement_order as usize != requirement_order
                        || result.variant_order as usize != variant_order
                        || result.variant != enum_contract.variants[variant_order]
                        || result.variant.owner != owner.owner
                    {
                        return Err(invalid("enum requirement case status order disagrees with enum source order"));
                    }
                    let requirement_index = owner
                        .requirements
                        .binary_search_by(|requirement| requirement.requirement.cmp(&result.requirement))
                        .map_err(|_| invalid("enum requirement case status references an absent requirement"))?;
                    if owner.requirements[requirement_index].source_order as usize != requirement_order {
                        return Err(invalid("enum requirement case status has a mismatched requirement order"));
                    }
                    let implementation = match &result.status {
                        CaseRequirementStatusV1::Satisfied { implementation } | CaseRequirementStatusV1::Incompatible { implementation } => {
                            Some(implementation)
                        }
                        CaseRequirementStatusV1::Missing | CaseRequirementStatusV1::Blocked => None,
                    };
                    if let Some(implementation) = implementation {
                        if !matches!(&implementation.owner, StableCallableOwnerRef::Variant(variant) if variant == &result.variant)
                            || implementation.side != StableDispatchSide::Instance
                            || implementation.selector != result.requirement.selector
                        {
                            return Err(invalid("enum requirement implementation does not match its exact case and selector"));
                        }
                        let implementation_index = self
                            .callable_signatures
                            .binary_search_by(|signature| signature.callable.cmp(implementation))
                            .map_err(|_| invalid("enum requirement implementation has no callable signature authority"))?;
                        if self.callable_signatures[implementation_index].side != 0
                            || self.callable_signatures[implementation_index].selector != implementation.selector
                        {
                            return Err(invalid("enum requirement implementation disagrees with its callable signature"));
                        }
                    }
                }
            }
        }
        for analysis in self.callable_analyses.iter() {
            if analysis.body_range.start > analysis.body_range.end {
                return Err(invalid("callable body source range is inverted"));
            }
            CallableAnalysisOrdinalContext::new(analysis).validate(limits, allocations)?;
            validate_callable_static_applications(self, analysis, limits)?;
            validate_callable_tuple_constructions(self, analysis, limits)?;
            validate_callable_tuple_at(self, analysis, limits)?;
            validate_callable_actual_scalar_arguments(self, analysis, limits)?;
            validate_callable_checked_pack_arguments(analysis, limits)?;
            if analysis.case_trait_dispatches.len() > limits.max_semantic_entries_per_family
                || analysis.case_trait_dispatches.windows(2).any(|pair| pair[0].expression >= pair[1].expression)
            {
                return Err(invalid("case-trait certificate rows exceed their limit or are not strictly sorted"));
            }
            if analysis.checked_case_operators.len() > limits.max_semantic_entries_per_family
                || analysis.checked_case_operators.windows(2).any(|pair| pair[0].expression >= pair[1].expression)
                || (analysis.legacy_case_operators && !analysis.checked_case_operators.is_empty())
            {
                return Err(invalid("checked case operator rows exceed their limit or are not canonical"));
            }
            for row in analysis.checked_case_operators {
                let expression = analysis
                    .expressions
                    .get(row.expression as usize)
                    .ok_or_else(|| invalid("checked case operator references an absent expression"))?;
                if !matches!(expression.status, CallableExpressionStatusV1::Ready) || !matches!(expression.causal_invalidity, CallableCausalInvalidityV1::Clean)
                {
                    return Err(invalid("checked case operator expression is not clean and ready"));
                }
            }
            for certificate in analysis.case_trait_dispatches {
                // V50 Eq certificates did not independently identify their
                // operation. Legacy direct ordering retains its old profile.
                if !analysis.legacy_case_operators || certificate.operator == CaseTraitOperatorV1::Equal {
                    let row = analysis
                        .checked_case_operators
                        .binary_search_by_key(&certificate.expression, |row| row.expression)
                        .ok()
                        .and_then(|index| analysis.checked_case_operators.get(index));
                    if !row.is_some_and(|row| row.operator == certificate.operator) {
                        return Err(invalid("case-trait certificate lacks matching independent operator identity"));
                    }
                }
                let operation = analysis
                    .expressions
                    .get(certificate.expression as usize)
                    .ok_or_else(|| invalid("case-trait certificate references an absent operation expression"))?;
                let match_expression = analysis
                    .expressions
                    .get(certificate.match_expression as usize)
                    .ok_or_else(|| invalid("case-trait certificate references an absent match expression"))?;
                let left = analysis
                    .expressions
                    .get(certificate.left_expression as usize)
                    .ok_or_else(|| invalid("case-trait certificate references an absent left operand expression"))?;
                let right = analysis
                    .expressions
                    .get(certificate.right_expression as usize)
                    .ok_or_else(|| invalid("case-trait certificate references an absent right operand expression"))?;
                if certificate.arm_index as usize >= limits.max_semantic_entries_per_family
                    || !matches!(&operation.status, CallableExpressionStatusV1::Ready)
                    || !case_match_result_status_supports_proof(&match_expression.status)
                    || !matches!(&left.status, CallableExpressionStatusV1::Ready)
                    || !matches!(&right.status, CallableExpressionStatusV1::Ready)
                    || !matches!(&operation.causal_invalidity, CallableCausalInvalidityV1::Clean)
                    || !matches!(&left.causal_invalidity, CallableCausalInvalidityV1::Clean)
                    || !matches!(&right.causal_invalidity, CallableCausalInvalidityV1::Clean)
                    || certificate.left_expression == certificate.right_expression
                {
                    return Err(invalid(format!(
                        "case-trait certificate has invalid owner-local expression authority: callable={:?}, operation={}, match={}, left={}, right={}, arm={}, operation_ready={}, match_status={:?}, match_status_supported={}, left_ready={}, right_ready={}, operation_clean={}, left_clean={}, right_clean={}, operands_distinct={}",
                        analysis.callable,
                        certificate.expression,
                        certificate.match_expression,
                        certificate.left_expression,
                        certificate.right_expression,
                        certificate.arm_index,
                        matches!(&operation.status, CallableExpressionStatusV1::Ready),
                        match_expression.status,
                        case_match_result_status_supports_proof(&match_expression.status),
                        matches!(&left.status, CallableExpressionStatusV1::Ready),
                        matches!(&right.status, CallableExpressionStatusV1::Ready),
                        matches!(&operation.causal_invalidity, CallableCausalInvalidityV1::Clean),
                        matches!(&left.causal_invalidity, CallableCausalInvalidityV1::Clean),
                        matches!(&right.causal_invalidity, CallableCausalInvalidityV1::Clean),
                        certificate.left_expression != certificate.right_expression,
                    )));
                }
                if self.type_graph.parameters.get(certificate.constructor_parameter.0 as usize).is_none() {
                    return Err(invalid("case-trait certificate references an absent constructor parameter"));
                }
                self.validate_declaration_reference(&certificate.variant.owner)?;
                self.validate_declaration_reference(&certificate.trait_declaration)?;
                self.validate_declaration_reference(&certificate.requirement.owner)?;
                if certificate.requirement.selector.is_empty()
                    || certificate.requirement.selector.len() > limits.max_string_bytes
                    || certificate.requirement.side > 1
                    || !is_canonical_requirement_selector(&certificate.requirement.selector)
                {
                    return Err(invalid("case-trait certificate requirement identity is invalid"));
                }
            }
            if analysis.checked_case_calls.len() > limits.max_semantic_entries_per_family
                || analysis.checked_case_calls.windows(2).any(|pair| pair[0].expression >= pair[1].expression)
            {
                return Err(invalid("checked case-call rows exceed their limit or are not strictly sorted"));
            }
            for transfer in analysis.checked_case_calls {
                use crate::semantic::type_store::{KindV1, ParameterModeV1, ParameterOwnerV1, TypeV1};
                let call = analysis
                    .expressions
                    .get(transfer.expression as usize)
                    .ok_or_else(|| invalid("checked case call references an absent expression"))?;
                if !matches!(call.status, CallableExpressionStatusV1::Ready)
                    || !matches!(call.causal_invalidity, CallableCausalInvalidityV1::Clean)
                    || call.callable.as_ref() != Some(&transfer.target)
                {
                    return Err(invalid("checked case call has no exact ready callable expression"));
                }
                let specialization = call
                    .call_specialization
                    .as_ref()
                    .filter(|specialization| specialization.callable == transfer.target)
                    .ok_or_else(|| invalid("checked case call has no matching call specialization"))?;
                let binder = self
                    .type_graph
                    .parameters
                    .get(transfer.binder.0 as usize)
                    .ok_or_else(|| invalid("checked case call binder is absent"))?;
                if !matches!(&binder.owner, ParameterOwnerV1::Callable { owner } if owner == &transfer.target)
                    || !matches!(self.type_graph.kinds.get(binder.kind.0 as usize), Some(KindV1::Type))
                    || binder.value_classifier.is_some()
                    || binder.mode != ParameterModeV1::Single
                {
                    return Err(invalid("checked case call binder is not an exact proper-type callee parameter"));
                }
                let mut bindings = specialization.bindings.iter().filter(|binding| binding.parameter == transfer.binder);
                let Some(binding) = bindings.next() else {
                    return Err(invalid("checked case call binder is absent from specialization"));
                };
                let StaticArgumentV1::Term { term } = &binding.argument else {
                    return Err(invalid("checked case call binder specialization is not a proper type"));
                };
                if bindings.next().is_some()
                    || !matches!(self.type_graph.types.get(term.0 as usize).map(|entry| &entry.form),
                        Some(TypeV1::Parameter { parameter }) if *parameter == transfer.constructor_parameter)
                    || !matches!(&call.knowledge, TypeKnowledgeV1::Known { ty, .. } if ty == term)
                {
                    return Err(invalid("checked case call specialization and result disagree with its case parameter"));
                }
                if transfer.arguments.is_empty()
                    || transfer.arguments.len() > limits.max_semantic_entries_per_family.min(u8::MAX as usize)
                    || transfer.carrier_argument_index as usize >= transfer.arguments.len()
                {
                    return Err(invalid("checked case call argument inventory or carrier is invalid"));
                }
                // Argument and formal coordinates are distinct; fixed calls
                // must provide a complete one-to-one mapping.
                for (index, argument) in transfer.arguments.iter().enumerate() {
                    if argument.argument_index as usize != index
                        || argument.formal_index as usize >= transfer.arguments.len()
                        || argument.expression == transfer.expression
                        || transfer.arguments[..index]
                            .iter()
                            .any(|previous| previous.formal_index == argument.formal_index || previous.expression == argument.expression)
                    {
                        return Err(invalid("checked case call argument mapping is not exact and unique"));
                    }
                    let actual = analysis
                        .expressions
                        .get(argument.expression as usize)
                        .ok_or_else(|| invalid("checked case call argument expression is absent"))?;
                    if !matches!(actual.status, CallableExpressionStatusV1::Ready) || !matches!(actual.causal_invalidity, CallableCausalInvalidityV1::Clean) {
                        return Err(invalid("checked case call argument expression is not clean and ready"));
                    }
                }
                let carrier = &transfer.arguments[transfer.carrier_argument_index as usize];
                let carrier_expression = &analysis.expressions[carrier.expression as usize];
                if carrier_expression.binding_read.is_none() {
                    return Err(invalid("checked case call carrier is not a binding read"));
                }
                let TypeKnowledgeV1::Known { ty: carrier_actual_ty, .. } = &carrier_expression.knowledge else {
                    return Err(invalid("checked case call carrier has no known canonical type"));
                };
                self.validate_checked_case_call_carrier_relation(transfer, *term, *carrier_actual_ty, carrier.formal_index)?;
                let direct_dependency = analysis.case_trait_dispatches.iter().any(|certificate| {
                    (certificate.left_expression == transfer.expression || certificate.right_expression == transfer.expression)
                        && certificate.match_expression == transfer.match_expression
                        && certificate.arm_index == transfer.arm_index
                        && certificate.variant == transfer.variant
                        && certificate.constructor_parameter == transfer.constructor_parameter
                });
                let binding_dependency = analysis.checked_case_result_bindings.iter().any(|result| {
                    result.producer_expression == transfer.expression
                        && result.match_expression == transfer.match_expression
                        && result.arm_index == transfer.arm_index
                        && result.variant == transfer.variant
                        && result.constructor_parameter == transfer.constructor_parameter
                        && analysis.case_trait_dispatches.iter().any(|certificate| {
                            certificate.match_expression == result.match_expression
                                && certificate.arm_index == result.arm_index
                                && certificate.variant == result.variant
                                && certificate.constructor_parameter == result.constructor_parameter
                                && [certificate.left_expression, certificate.right_expression].iter().any(|operand| {
                                    analysis
                                        .expressions
                                        .get(*operand as usize)
                                        .is_some_and(|expression| expression.binding_read == Some(result.binding))
                                })
                        })
                });
                if !direct_dependency && !binding_dependency {
                    return Err(invalid("checked case call is outside the exact case certificate dependency closure"));
                }
            }
            if analysis.checked_case_result_bindings.len() > limits.max_semantic_entries_per_family
                || analysis.checked_case_result_bindings.windows(2).any(|pair| pair[0].binding >= pair[1].binding)
            {
                return Err(invalid("checked case result binding rows exceed their limit or are not strictly sorted"));
            }
            for result in analysis.checked_case_result_bindings {
                use crate::semantic::type_store::TypeV1;

                let binding = analysis
                    .bindings
                    .get(result.binding as usize)
                    .ok_or_else(|| invalid("checked case result binding references an absent binding"))?;
                if binding.mutable
                    || !matches!(&binding.initialization, CallableInitializationStateV1::DefinitelyInitialized)
                    || !matches!(&binding.causal_invalidity, CallableCausalInvalidityV1::Clean)
                    || !matches!(
                        &binding.consistency,
                        CallableBindingConsistencyV1::Unconstrained | CallableBindingConsistencyV1::Validated
                    )
                    || !matches!(&binding.authority, CallableBindingAuthorityV1::BodyLocalSource { .. })
                {
                    return Err(invalid("checked case result binding lacks immutable, initialized, validated local authority"));
                }
                let TypeKnowledgeV1::Known { ty, .. } = &binding.current else {
                    return Err(invalid("checked case result binding has no canonical current type"));
                };
                if !matches!(self.type_graph.types.get(ty.0 as usize).map(|entry| &entry.form),
                    Some(TypeV1::Parameter { parameter }) if *parameter == result.constructor_parameter)
                    || self.type_graph.parameters.get(result.constructor_parameter.0 as usize).is_none()
                {
                    return Err(invalid("checked case result binding type does not match its constructor parameter"));
                }
                let transfer = analysis
                    .checked_case_calls
                    .binary_search_by_key(&result.producer_expression, |row| row.expression)
                    .ok()
                    .and_then(|index| analysis.checked_case_calls.get(index))
                    .ok_or_else(|| invalid("checked case result binding references an absent checked producer"))?;
                if transfer.match_expression != result.match_expression
                    || transfer.arm_index != result.arm_index
                    || transfer.variant != result.variant
                    || transfer.constructor_parameter != result.constructor_parameter
                {
                    return Err(invalid("checked case result binding disagrees with its exact producer subject"));
                }

                let mut reachable = false;
                for certificate in analysis.case_trait_dispatches {
                    for operand in [certificate.left_expression, certificate.right_expression] {
                        let expression = analysis
                            .expressions
                            .get(operand as usize)
                            .ok_or_else(|| invalid("case-trait certificate references an absent operand expression"))?;
                        if expression.binding_read != Some(result.binding) {
                            continue;
                        }
                        if certificate.match_expression != result.match_expression
                            || certificate.arm_index != result.arm_index
                            || certificate.variant != result.variant
                            || certificate.constructor_parameter != result.constructor_parameter
                        {
                            return Err(invalid("checked case result binding is consumed under a different case subject"));
                        }
                        reachable = true;
                    }
                }
                if !reachable {
                    return Err(invalid("checked case result binding is outside the exact case certificate dependency closure"));
                }
            }
            callable_owner::validate_callable_owner(analysis, self, limits, allocations)?;
            explanation::validate_explanations(analysis, self, limits, allocations)?;
            if analysis
                .constructor_super_initializer
                .as_ref()
                .is_some_and(|initializer| initializer.call_range.start > initializer.call_range.end)
            {
                return Err(invalid("constructor super-initializer range is inverted"));
            }
            for expression in analysis.expressions {
                if let Some(selection) = &expression.conditional_dispatch {
                    self.validate_conditional_dispatch_selection(selection)?;
                }
                if let Some(capability) = &expression.conditional_capability {
                    self.validate_conditional_dispatch_selection(&capability.selection)?;
                    if expression.conditional_dispatch.as_ref() != Some(&capability.selection)
                        || capability.selection.impl_id != capability.applicability.impl_id
                    {
                        return Err(invalid("conditional call capability disagrees with its expression selection or implementation"));
                    }
                    validate_witness_specialization(&capability.applicability, self.type_graph, limits)?;
                }
                if let Some(site) = expression.trait_dispatch.as_deref() {
                    self.validate_callable_trait_dispatch_site(site, limits)?;
                }
                let Some(call) = &expression.call_specialization else {
                    continue;
                };
                if call.bindings.len() > limits.max_semantic_entries_per_family || call.bindings.windows(2).any(|pair| pair[0].parameter >= pair[1].parameter) {
                    return Err(invalid("call specialization bindings are invalid or unsorted"));
                }
                for binding in &call.bindings {
                    let parameter = self
                        .type_graph
                        .parameters
                        .get(binding.parameter.0 as usize)
                        .ok_or_else(|| invalid("call specialization references an absent type parameter"))?;
                    let kind = self
                        .type_graph
                        .kinds
                        .get(parameter.kind.0 as usize)
                        .ok_or_else(|| invalid("call specialization parameter has an absent kind"))?;
                    let parameter_owner_matches_call = match (&parameter.owner, &call.callable.owner) {
                        (crate::semantic::type_store::ParameterOwnerV1::Callable { owner: parameter_owner }, _) => parameter_owner == &call.callable,
                        (
                            crate::semantic::type_store::ParameterOwnerV1::Declaration { owner: parameter_owner },
                            StableCallableOwnerRef::Declaration(call_owner),
                        ) => parameter_owner == call_owner,
                        (
                            crate::semantic::type_store::ParameterOwnerV1::Declaration { owner: parameter_owner },
                            StableCallableOwnerRef::Variant(call_owner),
                        ) => parameter_owner == &call_owner.owner,
                        (crate::semantic::type_store::ParameterOwnerV1::Impl { owner: parameter_owner }, StableCallableOwnerRef::Conformance(call_owner)) => {
                            parameter_owner == call_owner
                        }
                        _ => false,
                    };
                    if !parameter_owner_matches_call {
                        return Err(invalid("call specialization parameter is not owned by its selected callable"));
                    }
                    match &binding.argument {
                        StaticArgumentV1::Term { term } => {
                            if term.0 as usize >= self.type_graph.types.len() || is_record_row_kind(kind) {
                                return Err(invalid("call specialization term disagrees with its parameter kind or type graph"));
                            }
                        }
                        StaticArgumentV1::RecordRow { row } => {
                            if row.0 as usize >= self.type_graph.rows.len() || !is_record_row_kind(kind) {
                                return Err(invalid("call specialization row disagrees with its parameter kind or type graph"));
                            }
                        }
                        StaticArgumentV1::DynamicType => {
                            if !matches!(kind, crate::semantic::type_store::KindV1::Type) {
                                return Err(invalid("Dynamic call specialization argument requires a proper-type parameter"));
                            }
                        }
                        StaticArgumentV1::Value { value } => {
                            if value.0 as usize >= self.type_graph.values.values.len() || is_record_row_kind(kind) {
                                return Err(invalid("call specialization value disagrees with its parameter kind or paired value graph"));
                            }
                        }
                    }
                }
            }
            for lane in analysis.for_iteration_lanes.iter().chain(analysis.positional_expansions) {
                if lane.source_range.start > lane.source_range.end {
                    return Err(invalid("callable iteration source range is inverted"));
                }
                for ty in [lane.source_type, lane.item_type, lane.iterator_type] {
                    self.validate_denotation_type(ty)?;
                }
                for requirement in [&lane.iterator, &lane.next] {
                    match requirement {
                        CallableForIterationRequirementV1::HeaderAssumed {
                            instantiated,
                            requirement,
                            signature,
                            ..
                        } => {
                            if instantiated.trait_ref.declaration != requirement.owner || !is_canonical_requirement_selector(&requirement.selector) {
                                return Err(invalid("invalid header iteration requirement"));
                            }
                            validate_callable_signature(signature, limits)?;
                        }
                        CallableForIterationRequirementV1::Evidence {
                            conformance,
                            requirement,
                            signature,
                            ..
                        } => {
                            if !self.trait_reaches_requirement_owner(&conformance.trait_ref.declaration, &requirement.owner) {
                                return Err(invalid("for-iteration evidence requirement belongs to another trait"));
                            }
                            validate_callable_signature(signature, limits)?;
                        }
                        CallableForIterationRequirementV1::AbstractRequirement { requirement, signature } => {
                            if requirement.selector.is_empty() || !is_canonical_requirement_selector(&requirement.selector) {
                                return Err(invalid("for-iteration abstract requirement selector is invalid"));
                            }
                            validate_callable_signature(signature, limits)?;
                        }
                    }
                }
            }
            for expansion in analysis.known_invalid_positional_expansions {
                if expansion.source_range.start > expansion.source_range.end {
                    return Err(invalid("known-invalid positional expansion source range is inverted"));
                }
                self.validate_denotation_type(expansion.source_type)?;
            }
            for test in analysis.type_tests {
                if test.source_range.start > test.source_range.end {
                    return Err(invalid("type-test source range is inverted"));
                }
                for ty in [test.subject_type, Some(test.target_type)].into_iter().flatten() {
                    self.validate_denotation_type(ty)?;
                }
                match &test.classification {
                    CallableTypeTestClassificationV1::NominalAncestry { classes } if classes.is_empty() => {
                        return Err(invalid("type-test nominal ancestry names no runtime class"));
                    }
                    CallableTypeTestClassificationV1::Reified { target, .. } => {
                        self.validate_denotation_type(*target)?;
                        if *target != test.target_type {
                            return Err(invalid("reified type-test target disagrees with formed target"));
                        }
                    }
                    CallableTypeTestClassificationV1::Surface { surfaces, .. } => {
                        if surfaces.is_empty() {
                            return Err(invalid("type-test surface classification names no runtime surface"));
                        }
                        for surface in surfaces {
                            self.validate_denotation_type(*surface)?;
                        }
                    }
                    CallableTypeTestClassificationV1::RuntimeCarrier { carrier_type, bound, .. } => {
                        self.validate_denotation_type(*carrier_type)?;
                        self.validate_denotation_type(*bound)?;
                        if *bound != test.target_type {
                            return Err(invalid("runtime-carrier type-test bound disagrees with target type"));
                        }
                    }
                    _ => {}
                }
            }
            for coercion in analysis.existential_coercions {
                if coercion.source_range.start > coercion.source_range.end {
                    return Err(invalid("existential coercion source range is inverted"));
                }
                if coercion.subject_type == coercion.target_type {
                    return Err(invalid("existential coercion converts a type into itself"));
                }
                self.validate_denotation_type(coercion.subject_type)?;
                self.validate_denotation_type(coercion.target_type)?;
            }
            for literal in analysis.sequence_literals {
                if literal.source_range.start > literal.source_range.end {
                    return Err(invalid("sequence literal source range is inverted"));
                }
                for ty in [Some(literal.result_type), Some(literal.element_type), literal.extent].into_iter().flatten() {
                    self.validate_denotation_type(ty)?;
                }
                if let CallableSequenceConstructionV1::VectorIdentitySpread { source_range, extent } = &literal.construction {
                    if source_range.start > source_range.end {
                        return Err(invalid("sequence identity-spread range is inverted"));
                    }
                    self.validate_denotation_type(*extent)?;
                }
                for expansion in &literal.exact_expansions {
                    if expansion.source_range.start > expansion.source_range.end {
                        return Err(invalid("sequence expansion range is inverted"));
                    }
                    let extent = match expansion.expansion {
                        CallableSequenceExpansionV1::TuplePositionals { extent } | CallableSequenceExpansionV1::VectorStorage { extent } => extent,
                    };
                    self.validate_denotation_type(extent)?;
                }
            }
            for resolution in analysis.associated_resolutions {
                self.validate_denotation_type(resolution.owner_form)?;
                if resolution.family.as_ref().is_some_and(|family| family.owner != resolution.lookup_owner) {
                    return Err(invalid("associated resolution family belongs to another lookup owner"));
                }
                match &resolution.kind {
                    CallableAssociatedResolutionKindV1::ExactValue { member, value_type } => {
                        self.validate_associated_member_owner(&resolution.lookup_owner, member)?;
                        self.validate_denotation_type(*value_type)?;
                    }
                    CallableAssociatedResolutionKindV1::VariantSlotRead { variant, index, value_type } => {
                        if analysis.callable.side != StableDispatchSide::Instance
                            || !matches!(&analysis.callable.owner, StableCallableOwnerRef::Variant(owner) if owner == variant)
                            || resolution.lookup_owner != variant.owner
                            || resolution.family.is_some()
                        {
                            return Err(invalid("variant slot read lacks exact-case instance ownership"));
                        }
                        let matches_receiver = self.type_graph.types.get(resolution.owner_form.0 as usize).is_some_and(|entry| {
                            matches!(&entry.form, crate::semantic::type_store::TypeV1::ExactCase { variant: id, .. }
                                if self.type_graph.variants.get(id.0 as usize) == Some(variant))
                        });
                        if !matches_receiver {
                            return Err(invalid("variant slot read receiver is not the owning exact case"));
                        }
                        if !self
                            .structural
                            .variant_contracts()
                            .iter()
                            .any(|row| row.variant == *variant && (*index as usize) < row.fields.len())
                        {
                            return Err(invalid("variant slot read lacks canonical field authority"));
                        }
                        self.validate_denotation_type(*value_type)?;
                    }
                    CallableAssociatedResolutionKindV1::TupleProjection {
                        receiver,
                        named,
                        key,
                        slot,
                        value_type,
                    } => {
                        use crate::semantic::type_store::{TupleRemainderV1, TypeV1};
                        use CallableTupleAtSlotV1 as Slot;
                        let owner = &resolution.lookup_owner;
                        let known = |ordinal: u32, expected| {
                            analysis.expressions.get(ordinal as usize).is_some_and(|row| {
                                row.ordinal == ordinal
                                    && matches!(row.status, CallableExpressionStatusV1::Ready)
                                    && matches!(row.knowledge, TypeKnowledgeV1::Known { ty, .. } if ty == expected)
                            })
                        };
                        if !matches!(&owner.module.project, StableProjectRef::Builtin { namespace, version }
                            if namespace.as_ref() == telos_common::identity::BUILTIN_UNIVERSE.namespace
                                && version.as_ref() == telos_common::identity::BUILTIN_UNIVERSE.version)
                            || !owner.module.path.iter().map(AsRef::as_ref).eq(["tuple"])
                            || !owner.path.iter().map(AsRef::as_ref).eq(["Tuple"])
                            || resolution.family.is_some()
                            || *receiver == resolution.expression
                            || !known(*receiver, resolution.owner_form)
                            || !known(resolution.expression, *value_type)
                        {
                            return Err(invalid("Tuple projection lacks checked receiver or result authority"));
                        }
                        let read = &analysis.expressions[resolution.expression as usize];
                        let operand = &analysis.expressions[*receiver as usize];
                        if read.callable.is_some()
                            || read.call_specialization.is_some()
                            || read.range.start > operand.range.start
                            || read.range.end <= operand.range.end
                        {
                            return Err(invalid("Tuple projection site conflicts with its receiver or callable"));
                        }
                        let form = |id: ArtifactTypeId| self.type_graph.types.get(id.0 as usize).map(|entry| &entry.form);
                        let alternatives = match form(resolution.owner_form) {
                            Some(TypeV1::Tuple { .. }) => std::slice::from_ref(&resolution.owner_form),
                            Some(TypeV1::Union { members }) if !members.is_empty() => members.as_slice(),
                            _ => return Err(invalid("Tuple projection requires concrete Tuple alternatives")),
                        };
                        let mut payloads = std::collections::BTreeSet::new();
                        for &alternative in alternatives {
                            let Some(TypeV1::Tuple { tuple }) = form(alternative) else {
                                return Err(invalid("Tuple projection has a non-Tuple alternative"));
                            };
                            let positionals = tuple.elements.partition_point(|element| element.label.is_none());
                            let absolute = match slot {
                                Slot::Positional { index } if (*index as usize) < positionals => *index as usize,
                                Slot::Labeled { index } if *named || matches!(tuple.positionals, TupleRemainderV1::None) => {
                                    positionals.checked_add(*index as usize).ok_or_else(|| invalid("Tuple coordinate overflow"))?
                                }
                                _ => return Err(invalid("Tuple projection coordinate is unstable")),
                            };
                            let element = tuple.elements.get(absolute).ok_or_else(|| invalid("Tuple projection outside fixed lane"))?;
                            let matches_key = if *named {
                                element.label.as_ref() == Some(key) && !key.is_empty()
                            } else {
                                u32::try_from(absolute).is_ok() && absolute.to_string() == *key
                            };
                            if !matches_key {
                                return Err(invalid("Tuple projection key does not identify one common coordinate"));
                            }
                            payloads.insert(element.ty);
                        }
                        // Check the canonical union structurally before semantic
                        // prefix replay re-establishes inhabitance and the join.
                        if payloads.len() == 1 {
                            if !payloads.contains(value_type) {
                                return Err(invalid("Tuple projection payload disagrees with its shape"));
                            }
                        } else {
                            let mut flattened = std::collections::BTreeSet::new();
                            for payload in payloads {
                                match form(payload) {
                                    Some(TypeV1::Union { members }) => flattened.extend(members.iter().copied()),
                                    Some(TypeV1::Never) => {}
                                    Some(_) => {
                                        flattened.insert(payload);
                                    }
                                    None => return Err(invalid("Tuple projection alternative payload is absent")),
                                }
                            }
                            let exact = match form(*value_type) {
                                Some(TypeV1::Union { members }) => members.len() == flattened.len() && members.iter().all(|member| flattened.contains(member)),
                                Some(TypeV1::Any) => flattened.contains(value_type),
                                Some(_) => flattened.len() == 1 && flattened.contains(value_type),
                                None => false,
                            };
                            if !exact {
                                return Err(invalid("Tuple projection result disagrees with the common-slot payload union"));
                            }
                        }
                        self.validate_denotation_type(*value_type)?;
                    }
                    CallableAssociatedResolutionKindV1::DataExpansionField { logical_index, value_type } => {
                        let form = self
                            .type_graph
                            .types
                            .get(resolution.owner_form.0 as usize)
                            .ok_or_else(|| invalid("data expansion field owner type is unavailable"))?;
                        let pack_valid =
                            closed_pack_field_is_valid(&resolution.lookup_owner, resolution.family.as_ref(), &form.form, *logical_index, *value_type);
                        let record_valid = closed_record_field_is_valid(
                            self.type_graph,
                            &resolution.lookup_owner,
                            resolution.family.as_ref(),
                            &form.form,
                            *logical_index,
                            *value_type,
                        );
                        let nominal_valid = nominal_data_expansion_field_is_valid(
                            self.structural,
                            self.type_graph,
                            &resolution.lookup_owner,
                            resolution.family.as_ref(),
                            &form.form,
                            *logical_index,
                            *value_type,
                        );
                        if !pack_valid && !record_valid && !nominal_valid {
                            return Err(invalid(
                                "data expansion field lacks exact closed Pack, closed Record, or nominal data-product authority",
                            ));
                        }
                        if !analysis
                            .expressions
                            .get(resolution.expression as usize)
                            .is_some_and(|expression| matches!(expression.knowledge, TypeKnowledgeV1::Known { ty, .. } if ty == *value_type))
                        {
                            return Err(invalid("data expansion field projection disagrees with expression type authority"));
                        }
                        self.validate_denotation_type(*value_type)?;
                    }
                    CallableAssociatedResolutionKindV1::StaticInvoke {
                        member,
                        target,
                        result_type,
                        argument_mapping,
                    } => {
                        self.validate_associated_member_owner(&resolution.lookup_owner, member)?;
                        self.validate_invocation_target(target, allocations)?;
                        if !self.invocation_target_matches_associated_member(target, member)
                            || argument_mapping
                                .as_ref()
                                .is_some_and(|mapping| mapping.len() > limits.max_semantic_entries_per_family)
                        {
                            return Err(invalid("associated static invocation target or argument mapping is invalid"));
                        }
                        self.validate_denotation_type(*result_type)?;
                    }
                }
            }
            for resolution in analysis.callable_reference_resolutions {
                match &resolution.kind {
                    CallableReferenceResolutionKindV1::BoundFamily { family_type, spec, members } => {
                        self.validate_denotation_type(*family_type)?;
                        if members.len() > limits.max_semantic_entries_per_family {
                            return Err(invalid("callable reference member count exceeds its owner-local limit"));
                        }
                        match spec {
                            BehavioralFamilySpecV1::Exact { selector } => validate_static_case_selector(selector, limits)?,
                            BehavioralFamilySpecV1::Pattern { pattern } => {
                                validate_selector_base(&pattern.base, limits)?;
                                validate_selector_slots(&pattern.prefix, limits)?;
                                validate_selector_slots(&pattern.suffix, limits)?;
                            }
                        }
                        for member in members {
                            validate_family_operation_shape(&member.operation, limits)?;
                            self.validate_invocation_target(&member.target, allocations)?;
                            self.validate_denotation_type(member.callable_type)?;
                            if let Some(conditional) = &member.conditional {
                                self.validate_conditional_dispatch_selection(conditional)?;
                            }
                            if let Some(capability) = &member.conditional_capability {
                                self.validate_conditional_dispatch_selection(&capability.selection)?;
                                if member.conditional.as_ref() != Some(&capability.selection)
                                    || capability.selection.impl_id != capability.applicability.impl_id
                                {
                                    return Err(invalid("bound behavioral capability disagrees with its conditional selection"));
                                }
                                validate_witness_specialization(&capability.applicability, self.type_graph, limits)?;
                            }
                            if let Some(site) = &member.trait_dispatch {
                                self.validate_callable_trait_dispatch_site(site, limits)?;
                            }
                        }
                    }
                    CallableReferenceResolutionKindV1::UnboundFamily {
                        receiver_type,
                        protocol_type,
                        callable_type,
                        spec,
                        members,
                    } => {
                        self.validate_denotation_type(*receiver_type)?;
                        self.validate_denotation_type(*protocol_type)?;
                        if let Some(callable_type) = callable_type {
                            self.validate_denotation_type(*callable_type)?;
                        }
                        if members.len() > limits.max_semantic_entries_per_family {
                            return Err(invalid("unbound callable reference member count exceeds its owner-local limit"));
                        }
                        match spec {
                            BehavioralFamilySpecV1::Exact { selector } => validate_static_case_selector(selector, limits)?,
                            BehavioralFamilySpecV1::Pattern { pattern } => {
                                validate_selector_base(&pattern.base, limits)?;
                                validate_selector_slots(&pattern.prefix, limits)?;
                                validate_selector_slots(&pattern.suffix, limits)?;
                            }
                        }
                        for member in members {
                            validate_family_operation_shape(&member.operation, limits)?;
                            self.validate_invocation_target(&member.target, allocations)?;
                            self.validate_denotation_type(member.callable_type)?;
                            if let Some(conditional) = &member.conditional {
                                self.validate_conditional_dispatch_selection(conditional)?;
                            }
                            if let Some(capability) = &member.conditional_capability {
                                self.validate_conditional_dispatch_selection(&capability.selection)?;
                                if member.conditional.as_ref() != Some(&capability.selection)
                                    || capability.selection.impl_id != capability.applicability.impl_id
                                {
                                    return Err(invalid("unbound behavioral capability disagrees with its conditional selection"));
                                }
                                validate_witness_specialization(&capability.applicability, self.type_graph, limits)?;
                            }
                            if let Some(site) = &member.trait_dispatch {
                                self.validate_callable_trait_dispatch_site(site, limits)?;
                            }
                        }
                    }
                    CallableReferenceResolutionKindV1::Associated { resolution } => {
                        self.validate_denotation_type(resolution.owner_form)?;
                        if resolution.family.as_ref().is_some_and(|family| family.owner != resolution.lookup_owner) {
                            return Err(invalid("associated callable-reference family belongs to another lookup owner"));
                        }
                        match &resolution.kind {
                            CallableReferenceAssociatedKindV1::ExactCallable { member, target, callable_type } => {
                                self.validate_associated_member_owner(&resolution.lookup_owner, member)?;
                                if !self.invocation_target_matches_associated_member(target, member) {
                                    return Err(invalid("associated callable-reference target does not match its member"));
                                }
                                self.validate_invocation_target(target, allocations)?;
                                self.validate_denotation_type(*callable_type)?;
                            }
                            CallableReferenceAssociatedKindV1::Family { family_type, members } => {
                                self.validate_denotation_type(*family_type)?;
                                if members.len() > limits.max_semantic_entries_per_family {
                                    return Err(invalid("associated callable-reference member count exceeds its owner-local limit"));
                                }
                                for member in members {
                                    self.validate_associated_member_owner(&resolution.lookup_owner, &member.member)?;
                                    validate_family_operation_shape(&member.operation, limits)?;
                                    self.validate_denotation_type(member.value_type)?;
                                    if let Some(target) = &member.target {
                                        if !self.invocation_target_matches_associated_member(target, &member.member) {
                                            return Err(invalid("associated callable-reference family target does not match its member"));
                                        }
                                        self.validate_invocation_target(target, allocations)?;
                                    }
                                }
                            }
                        }
                    }
                }
            }
            for application in analysis.family_applications {
                self.validate_denotation_type(application.family_type)?;
                match &application.selection {
                    CallableFamilyApplicationSelectionV1::Static {
                        operation,
                        target,
                        callable_type,
                        result_type,
                    } => {
                        validate_family_operation_shape(operation, limits)?;
                        if let Some(target) = target {
                            self.validate_invocation_target(target, allocations)?;
                        }
                        self.validate_denotation_type(*callable_type)?;
                        self.validate_denotation_type(*result_type)?;
                    }
                    CallableFamilyApplicationSelectionV1::StaticSelected {
                        selector,
                        operation,
                        target,
                        callable_type,
                        result_type,
                    } => {
                        validate_static_case_selector(selector, limits)?;
                        validate_family_operation_shape(operation, limits)?;
                        if selector.kind != operation.kind || selector.slots != operation.slots {
                            return Err(invalid("selected Family selector disagrees with its operation shape"));
                        }
                        if let Some(target) = target {
                            self.validate_invocation_target(target, allocations)?;
                        }
                        self.validate_denotation_type(*callable_type)?;
                        self.validate_denotation_type(*result_type)?;
                    }
                    CallableFamilyApplicationSelectionV1::Dynamic { candidates, result_type }
                    | CallableFamilyApplicationSelectionV1::DynamicSelected { candidates, result_type, .. } => {
                        if let CallableFamilyApplicationSelectionV1::DynamicSelected { selector, .. } = &application.selection {
                            validate_static_case_selector(selector, limits)?;
                            if candidates
                                .iter()
                                .any(|candidate| selector.kind != candidate.operation.kind || selector.slots != candidate.operation.slots)
                            {
                                return Err(invalid("selected Family selector disagrees with a dynamic route candidate shape"));
                            }
                        }
                        if candidates.len() > limits.max_semantic_entries_per_family {
                            return Err(invalid("family application candidate count exceeds its owner-local limit"));
                        }
                        for candidate in candidates {
                            validate_family_operation_shape(&candidate.operation, limits)?;
                            if let Some(target) = &candidate.target {
                                self.validate_invocation_target(target, allocations)?;
                            }
                            self.validate_denotation_type(candidate.callable_type)?;
                        }
                        if let Some(result_type) = result_type {
                            self.validate_denotation_type(*result_type)?;
                        }
                    }
                }
            }
            proof::validate_callable_proofs(Some(self), analysis, limits)?;
            self.validate_callable_flow_state(analysis, analysis.entry_flow, limits)?;
            for exit in analysis.normal_returns {
                self.validate_callable_flow_state(analysis, &exit.flow, limits)?;
                if let CallableExpressionStatusV1::Blocked { reason } = &exit.status {
                    validate_callable_block_reason(reason, self.type_graph, limits)?;
                }
                if let TypeKnowledgeV1::Known { ty, .. } = &exit.knowledge {
                    self.validate_denotation_type(*ty)?;
                }
            }
            for flow in analysis.throws {
                self.validate_callable_flow_state(analysis, flow, limits)?;
            }
            for binding in analysis.bindings {
                if binding.range.start > binding.range.end {
                    return Err(invalid("callable binding range is inverted"));
                }
                if let Some(contract) = &binding.contract {
                    self.validate_denotation_type(contract.ty)?;
                    if contract.source.as_ref().is_some_and(|source| source.start > source.end) {
                        return Err(invalid("callable binding contract source range is inverted"));
                    }
                }
                if let TypeKnowledgeV1::Known { ty, provenance, .. } = &binding.current {
                    self.validate_denotation_type(*ty)?;
                    if provenance.ranges.iter().any(|range| range.start > range.end)
                        || provenance.ranges.len() > limits.max_semantic_entries_per_family
                        || provenance.descriptions.len() > limits.max_semantic_entries_per_family
                        || provenance.descriptions.iter().any(|description| description.len() > limits.max_string_bytes)
                    {
                        return Err(invalid("callable binding evidence provenance is invalid or exceeds its owner-local limit"));
                    }
                }
                match &binding.consistency {
                    CallableBindingConsistencyV1::Refuted { actual, expected, .. } => {
                        self.validate_denotation_type(*actual)?;
                        self.validate_denotation_type(*expected)?;
                    }
                    CallableBindingConsistencyV1::DynamicBoundary { reason } | CallableBindingConsistencyV1::InternalFailure { message: reason }
                        if reason.len() > limits.max_string_bytes =>
                    {
                        return Err(invalid("callable binding consistency text exceeds its string limit"));
                    }
                    CallableBindingConsistencyV1::Blocked { reason } => validate_callable_block_reason(reason, self.type_graph, limits)?,
                    _ => {}
                }
                match &binding.authority {
                    CallableBindingAuthorityV1::BodyLocalSource { declaration_range, .. } if declaration_range.start > declaration_range.end => {
                        return Err(invalid("callable binding source declaration range is inverted"));
                    }
                    CallableBindingAuthorityV1::ModuleValue { name, .. } if name.is_empty() || name.len() > limits.max_string_bytes => {
                        return Err(invalid("module-value binding symbol name is invalid"));
                    }
                    _ => {}
                }
                if let Some(denotation) = &binding.denotation {
                    self.validate_callable_denotation(denotation, limits, allocations)?;
                }
            }
            for expression in analysis.expressions {
                if expression.range.start > expression.range.end {
                    return Err(invalid("callable expression source range is inverted"));
                }
                for binding in [expression.binding_read, expression.binding_write].into_iter().flatten() {
                    if binding as usize >= analysis.bindings.len() {
                        return Err(invalid("callable expression references an absent binding ordinal"));
                    }
                }
                if let TypeKnowledgeV1::Known { ty, provenance, .. } = &expression.knowledge {
                    self.validate_denotation_type(*ty)?;
                    if provenance.ranges.iter().any(|range| range.start > range.end)
                        || provenance.ranges.len() > limits.max_semantic_entries_per_family
                        || provenance.descriptions.len() > limits.max_semantic_entries_per_family
                        || provenance.descriptions.iter().any(|description| description.len() > limits.max_string_bytes)
                    {
                        return Err(invalid("callable expression evidence provenance is invalid or exceeds its owner-local limit"));
                    }
                }
                if let CallableCausalInvalidityV1::One { cause } = &expression.causal_invalidity
                    && *cause as usize >= limits.max_semantic_entries_per_family
                {
                    return Err(invalid("callable expression causal cause exceeds its owner-local limit"));
                }
                match &expression.status {
                    CallableExpressionStatusV1::Invalid { cause }
                    | CallableExpressionStatusV1::Suppressed {
                        cause: CallableSuppressionCauseV1::One { cause },
                    } if *cause as usize >= limits.max_semantic_entries_per_family => {
                        return Err(invalid("callable expression cause ordinal exceeds its owner-local limit"));
                    }
                    CallableExpressionStatusV1::Blocked { reason } => validate_callable_block_reason(reason, self.type_graph, limits)?,
                    _ => {}
                }
                if let Some(denotation) = &expression.denotation {
                    self.validate_callable_denotation(denotation, limits, allocations)?;
                }
            }
        }
        if !self.callable_analyses.is_strictly_sorted() {
            return Err(invalid("callable analysis owners must be unique and sorted"));
        }
        if let Some(static_callable_bodies) = self.static_callable_bodies {
            self.validate_static_callable_bodies(static_callable_bodies, limits, allocations)?;
        }
        validate_module_static_bindings(self, limits)?;
        validate_static_case_owners(self, limits, allocations)?;
        Ok(())
    }

    fn validate_callable_flow_state(
        &self,
        analysis: CallableAnalysisValidationView<'_>,
        flow: &CallableFlowStateSummaryV1,
        limits: &ValidationLimits,
    ) -> Result<(), ArtifactError> {
        if flow.bindings.len() > limits.max_semantic_entries_per_family
            || flow.fields.len() > limits.max_semantic_entries_per_family
            || flow.fact_count > limits.max_semantic_entries_per_family as u64
            || flow.bindings.windows(2).any(|pair| pair[0].binding >= pair[1].binding)
            || flow.bindings.iter().any(|binding| binding.binding as usize >= analysis.bindings.len())
            || flow
                .fields
                .windows(2)
                .any(|pair| (&pair[0].field.owner, pair[0].field.side, &pair[0].field.name) >= (&pair[1].field.owner, pair[1].field.side, &pair[1].field.name))
        {
            return Err(invalid("callable flow summary is unsorted, dangling, or exceeds its limit"));
        }
        for binding in &flow.bindings {
            if let TypeKnowledgeV1::Known { ty, .. } = &binding.knowledge {
                self.validate_denotation_type(*ty)?;
            }
            if let Some(contract) = &binding.contract {
                self.validate_denotation_type(contract.ty)?;
            }
            if let CallableBindingConsistencyV1::Blocked { reason } = &binding.consistency {
                validate_callable_block_reason(reason, self.type_graph, limits)?;
            }
        }
        for field in &flow.fields {
            if field.field.name.is_empty() || field.field.name.len() > limits.max_string_bytes {
                return Err(invalid("callable flow field identity is invalid"));
            }
            for knowledge in [&field.contract, &field.current] {
                if let TypeKnowledgeV1::Known { ty, .. } = knowledge {
                    self.validate_denotation_type(*ty)?;
                }
            }
            match &field.validity {
                CallableFieldContractValidityV1::Blocked { reason } => validate_callable_block_reason(reason, self.type_graph, limits)?,
                CallableFieldContractValidityV1::DynamicBoundary { reason } if reason.len() > limits.max_string_bytes => {
                    return Err(invalid("callable flow field dynamic-boundary text exceeds its limit"));
                }
                _ => {}
            }
        }
        Ok(())
    }

    fn validate_callable_denotation(
        &self,
        denotation: &SemanticDenotationV1,
        limits: &ValidationLimits,
        allocations: &mut AllocationBudget,
    ) -> Result<(), ArtifactError> {
        match denotation {
            SemanticDenotationV1::TypeForm { ty } => self.validate_denotation_type(*ty),
            SemanticDenotationV1::Kind { kind } => self.validate_denotation_kind(*kind),
            SemanticDenotationV1::StaticDomain { domain } => {
                let domain_data = self
                    .type_graph
                    .static_domains
                    .get(domain.0 as usize)
                    .ok_or_else(|| invalid("static-domain denotation references an absent domain"))?;
                match domain_data {
                    crate::semantic::type_store::StaticDomainV1::ConstInt => Ok(()),
                    crate::semantic::type_store::StaticDomainV1::Nominal { declaration } => self.validate_declaration_reference(declaration),
                    crate::semantic::type_store::StaticDomainV1::Associated { declaration, .. } => {
                        let record = self
                            .associated_static_domains
                            .iter()
                            .find(|record| record.declaration == *declaration)
                            .ok_or_else(|| invalid("associated static-domain denotation has no declaration authority"))?;
                        if record.domain != *domain {
                            return Err(invalid("associated static-domain denotation disagrees with its declaration product"));
                        }
                        Ok(())
                    }
                }
            }
            SemanticDenotationV1::StaticTerm { term } => {
                let entry = self
                    .type_graph
                    .types
                    .get(term.0 as usize)
                    .ok_or_else(|| invalid("static-term denotation references an absent type"))?;
                let kind = self
                    .type_graph
                    .kinds
                    .get(entry.kind.0 as usize)
                    .ok_or_else(|| invalid("static-term denotation has an absent kind"))?;
                if matches!(kind, crate::semantic::type_store::KindV1::StaticDomain { .. }) {
                    Ok(())
                } else {
                    Err(invalid("static-term denotation does not have a static-domain kind"))
                }
            }
            SemanticDenotationV1::StaticApplication { body, ordinal } => {
                let definition = self
                    .static_definitions
                    .iter()
                    .find(|definition| &definition.id == body)
                    .ok_or_else(|| invalid("static-application denotation references an absent checked body"))?;
                if &definition.canonical_program.owner != body {
                    return Err(invalid("static-application denotation body disagrees with its canonical program owner"));
                }
                let application_index = usize::try_from(*ordinal).map_err(|_| invalid("static-application denotation ordinal exceeds address space"))?;
                if definition
                    .canonical_program
                    .applications
                    .get(application_index)
                    .filter(|application| application.ordinal == *ordinal)
                    .is_none()
                {
                    return Err(invalid("static-application denotation has no retained checked-body application row"));
                }
                Ok(())
            }
            SemanticDenotationV1::AssociatedValue { value } => match value {
                AssociatedValueDenotationV1::Exact {
                    owner_form,
                    lookup_owner,
                    member,
                    target,
                } => {
                    self.validate_denotation_type(*owner_form)?;
                    self.validate_associated_member_owner(lookup_owner, member)?;
                    if let Some(target) = target {
                        self.validate_invocation_target(target, allocations)?;
                        if !self.invocation_target_matches_associated_member(target, member) {
                            return Err(invalid("associated exact-value target disagrees with its captured member"));
                        }
                    }
                    Ok(())
                }
                AssociatedValueDenotationV1::Family {
                    owner_form,
                    lookup_owner,
                    family,
                    members,
                } => {
                    self.validate_denotation_type(*owner_form)?;
                    if family.owner != *lookup_owner {
                        return Err(invalid("associated-family identity disagrees with its lookup owner"));
                    }
                    let upstream = self.structural.is_upstream(lookup_owner);
                    let declared_family = if upstream {
                        None
                    } else {
                        let surface = self.associated_surface(lookup_owner)?;
                        Some(
                            surface
                                .families
                                .iter()
                                .find(|candidate| candidate.selector == family.selector)
                                .ok_or_else(|| invalid("associated-family capture references an absent declaration family"))?,
                        )
                    };
                    if members.len() > limits.max_semantic_entries_per_family {
                        return Err(invalid("associated-family capture exceeds its member limit"));
                    }
                    for member in members {
                        validate_family_operation_shape(&member.operation, limits)?;
                        self.validate_associated_member_owner(lookup_owner, &member.member)?;
                        if declared_family.is_some_and(|declared| !declared.members.contains(&member.member)) {
                            return Err(invalid("associated-family capture contains a member absent from its declaration family"));
                        }
                        if let Some(target) = &member.target {
                            self.validate_invocation_target(target, allocations)?;
                            if !self.invocation_target_matches_associated_member(target, &member.member) {
                                return Err(invalid("associated-family member target disagrees with its captured member"));
                            }
                        }
                    }
                    Ok(())
                }
            },
            SemanticDenotationV1::BehavioralFamily { family } => {
                self.validate_denotation_type(family.receiver_type)?;
                if let Some(application) = family.receiver_application {
                    self.validate_denotation_type(application)?;
                }
                validate_behavioral_family_spec(&family.spec, limits)?;
                if family.members.len() > limits.max_semantic_entries_per_family {
                    return Err(invalid("behavioral-family capture exceeds its member limit"));
                }
                for member in &family.members {
                    validate_family_operation_shape(&member.operation, limits)?;
                    self.validate_invocation_target(&member.target, allocations)?;
                    if let Some(conditional) = &member.conditional {
                        self.validate_conditional_dispatch_selection(conditional)?;
                        if !matches!(&member.target, InvocationTargetV1::Behavioral { callable } if callable == &conditional.callable) {
                            return Err(invalid("behavioral-family conditional selection disagrees with its captured target"));
                        }
                    }
                    if !behavioral_spec_matches_operation(&family.spec, &member.operation)
                        && !self.behavioral_rest_capture_intersects(&family.spec, member, allocations)?
                    {
                        return Err(invalid("behavioral-family capture contains an operation outside its selector specification"));
                    }
                }
                Ok(())
            }
            SemanticDenotationV1::ModuleDescriptor { module } => crate::semantic::operational::validate_module(module, limits),
        }
    }

    /// All invocation checks are reached after validate_inner has checked
    /// strict signature owner order and uniqueness. Reuse that existing
    /// canonical index rather than rescanning signatures for every call.
    /// Rest capture must use this exact signature, not a dispatch fact.
    fn invocation_signature(&self, callable: &StableCallableRef) -> Option<&CallableSignatureRecordV1> {
        #[cfg(test)]
        if self.scan_callable_signatures {
            return self.callable_signatures.iter().find(|row| &row.callable == callable);
        }
        self.callable_signatures
            .binary_search_by(|row| row.callable.cmp(callable))
            .ok()
            .map(|index| &self.callable_signatures[index])
    }

    /// A rest capture names the declaration minimum even when that minimum
    /// does not satisfy the acquisition pattern. Only the actual local
    /// callable signature may prove an intersecting declaration envelope.
    /// Upstream identity authority alone does not authenticate rest layout.
    fn behavioral_rest_capture_intersects(
        &self,
        spec: &BehavioralFamilySpecV1,
        member: &CapturedBehavioralMemberV1,
        allocations: &mut AllocationBudget,
    ) -> Result<bool, ArtifactError> {
        use telos_common::selector::{
            RestParameterShape as S, Selector, SelectorBase, SelectorDomain, SelectorKind, SelectorKindPattern, SelectorPattern, SelectorSlot,
        };
        let (BehavioralFamilySpecV1::Pattern { pattern }, InvocationTargetV1::Behavioral { callable }) = (spec, &member.target) else {
            return Ok(false);
        };
        if self
            .external_callable_projects
            .is_some_and(|projects| projects.contains(stable_callable_project(callable)))
        {
            return Ok(false);
        }
        let Some(signature) = self.invocation_signature(callable) else {
            return Ok(false);
        };
        let TypeMemberSelectorV1::Named { name } = &pattern.base else {
            return Ok(false);
        };
        let Ok(fixed) = Selector::try_decode_exact(&signature.selector) else {
            return Ok(false);
        };
        if fixed.kind != SelectorKind::Method
            || fixed.base != SelectorBase::Named(allocations.string(name).map_err(ArtifactError::Allocation)?)
            || member.operation.kind != SelectorKindV1::Method
            || member.operation.slots.len() != fixed.slots.len()
            || !member
                .operation
                .slots
                .iter()
                .zip(fixed.slots.iter())
                .all(|(portable, slot)| match (portable, slot) {
                    (SelectorSlotV1::Positional, SelectorSlot::Positional) => true,
                    (SelectorSlotV1::Label { label }, SelectorSlot::Label(actual)) => label.as_ref() == actual.as_str(),
                    _ => false,
                })
        {
            return Ok(false);
        }
        let positional = signature.parameters.iter().any(|p| matches!(p.rest_mode, 1 | 3));
        let labeled = signature.parameters.iter().any(|p| matches!(p.rest_mode, 2 | 3));
        if !(positional || labeled) {
            return Ok(false);
        }
        let Ok(domain) = SelectorDomain::try_with_rest(fixed, positional, labeled) else {
            return Ok(false);
        };
        if !domain.matches_parameter_layout(signature.parameters.iter().map(|p| {
            let shape = match (&p.contract, p.rest_mode) {
                (ParameterContractV1::Fixed { .. }, 0) => Some(S::Fixed),
                (ParameterContractV1::Rest { mode: 1, contract }, 1) if !matches!(contract, RestValueContractV1::Invalid { .. }) => Some(S::Positional),
                (ParameterContractV1::Rest { mode: 2, contract }, 2) if !matches!(contract, RestValueContractV1::Invalid { .. }) => Some(S::Labeled),
                (ParameterContractV1::Rest { mode: 3, contract }, 3) if !matches!(contract, RestValueContractV1::Invalid { .. }) => Some(S::Complete),
                _ => None,
            };
            (p.external_label.as_deref(), shape)
        })) {
            return Ok(false);
        }
        let kind = match pattern.kind {
            SelectorKindPatternV1::AnyNamed => SelectorKindPattern::AnyNamed,
            SelectorKindPatternV1::Exact { kind: SelectorKindV1::Method } => SelectorKindPattern::Exact(SelectorKind::Method),
            _ => return Ok(false),
        };
        let mut slots = |source: &[SelectorSlotV1]| -> Result<Box<[SelectorSlot]>, ArtifactError> {
            let mut result = allocations.vector(source.len()).map_err(ArtifactError::Allocation)?;
            for slot in source {
                result.push(match slot {
                    SelectorSlotV1::Positional => SelectorSlot::Positional,
                    SelectorSlotV1::Label { label } => SelectorSlot::Label(allocations.string(label).map_err(ArtifactError::Allocation)?),
                });
            }
            allocations.boxed_slice(result).map_err(ArtifactError::Allocation)
        };
        let prefix = slots(&pattern.prefix)?;
        let suffix = slots(&pattern.suffix)?;
        let Ok(pattern) = SelectorPattern::new(domain.fixed().base.clone().into(), kind, prefix, suffix, pattern.has_gap) else {
            return Ok(false);
        };
        Ok(domain.intersects(&pattern))
    }

    /// Returns whether a dispatch through `trait_declaration` may name a
    /// requirement owned by `owner`: the trait itself or one of its
    /// supertraits. Only trait surfaces in this world are visible here; a
    /// trait owned by a linked artifact is accepted structurally, and its
    /// closure is checked where that artifact's surface is validated.
    fn trait_reaches_requirement_owner(&self, trait_declaration: &StableDeclarationRef, owner: &StableDeclarationRef) -> bool {
        trait_declaration == owner
            || self
                .trait_surfaces
                .binary_search_by(|surface| surface.declaration.cmp(trait_declaration))
                .map_or(true, |index| trait_surface_reaches_owner(&self.trait_surfaces[index], owner))
    }

    fn validate_denotation_type(&self, ty: ArtifactTypeId) -> Result<(), ArtifactError> {
        if (ty.0 as usize) < self.type_graph.types.len() {
            Ok(())
        } else {
            Err(invalid("semantic denotation references an absent type"))
        }
    }

    fn validate_denotation_kind(&self, kind: ArtifactKindId) -> Result<(), ArtifactError> {
        if (kind.0 as usize) < self.type_graph.kinds.len() {
            Ok(())
        } else {
            Err(invalid("kind denotation references an absent kind"))
        }
    }

    fn validate_declaration_reference(&self, owner: &StableDeclarationRef) -> Result<(), ArtifactError> {
        // Module functions are held by the synthetic module-behavior owner,
        // which has no declaration row of its own.
        let synthetic_module_behavior = owner.path.len() == 1 && owner.path[0].as_ref() == "<module-behavior>";
        if synthetic_module_behavior
            || self.structural.has_declaration_or_upstream(owner)
            || self.trait_surfaces.iter().any(|row| &row.declaration == owner)
            || self.dispatch_surfaces.iter().any(|row| &row.declaration == owner)
            || self.associated_surfaces.iter().any(|row| &row.owner == owner)
            || self.type_member_declarations.iter().any(|row| &row.owner == owner)
            || self.associated_static_domains.iter().any(|row| &row.declaration.owner == owner)
        {
            Ok(())
        } else {
            Err(invalid(format!("semantic denotation references an absent declaration owner: {owner:?}")))
        }
    }

    fn associated_surface(&self, owner: &StableDeclarationRef) -> Result<&AssociatedSurfaceRecordV1, ArtifactError> {
        let surface = self
            .associated_surfaces
            .iter()
            .find(|surface| &surface.owner == owner)
            .ok_or_else(|| invalid("associated denotation has no associated-surface owner"))?;
        self.validate_declaration_reference(owner)?;
        Ok(surface)
    }

    fn validate_associated_member_owner(&self, owner: &StableDeclarationRef, member: &AssociatedMemberV1) -> Result<(), ArtifactError> {
        if associated_member_owner(member) != owner {
            return Err(invalid("associated member owner disagrees with its lookup owner"));
        }
        if self.structural.is_upstream(owner) && !self.associated_surfaces.iter().any(|surface| &surface.owner == owner) {
            return Ok(());
        }
        let has_primary_owner_authority = match member {
            AssociatedMemberV1::Variant { variant } => self.structural.variant_contracts().iter().any(|contract| contract.variant == *variant),
            AssociatedMemberV1::DataConstructor { owner } => self.structural.data_contracts().iter().any(|contract| contract.owner == *owner),
            AssociatedMemberV1::DataComponent { owner, index } => self
                .structural
                .data_contracts()
                .iter()
                .find(|contract| contract.owner == *owner)
                .is_some_and(|contract| (*index as usize) < contract.components.len()),
            AssociatedMemberV1::StaticDomain { declaration } => self.associated_static_domains.iter().any(|contract| contract.declaration == *declaration),
            AssociatedMemberV1::TypeMember { owner, selector } => self
                .type_member_declarations
                .iter()
                .any(|contract| contract.owner == *owner && contract.selector == *selector),
        };
        if !has_primary_owner_authority {
            return Err(invalid("associated member has no primary owner authority"));
        }
        let surface = self.associated_surface(owner)?;
        if matches!(member, AssociatedMemberV1::DataComponent { .. }) || surface.families.iter().any(|family| family.members.contains(member)) {
            Ok(())
        } else {
            Err(invalid(format!(
                "associated denotation member is absent from its declaration surface: owner={owner:?}, member={member:?}"
            )))
        }
    }

    fn is_unary_invariant_carrier_nominal(&self, declaration: &StableDeclarationRef) -> bool {
        use crate::semantic::type_store::{KindV1, ParameterModeV1, ParameterOwnerV1, VarianceV1};
        let is_valid_unary_param = |parameter: &crate::semantic::type_store::ParameterV1| {
            let variance = self
                .type_graph
                .variance_overrides
                .iter()
                .find(|entry| &entry.owner == declaration && entry.index == parameter.index)
                .map(|entry| &entry.variance)
                .unwrap_or(&parameter.variance);
            matches!(self.type_graph.kinds.get(parameter.kind.0 as usize), Some(KindV1::Type))
                && parameter.value_classifier.is_none()
                && parameter.mode == ParameterModeV1::Single
                && matches!(variance, VarianceV1::Invariant)
        };
        if let Some(signature) = self.structural.declaration_generic_signature(declaration) {
            let [parameter_id] = signature.parameters.as_slice() else {
                return false;
            };
            return self.type_graph.parameters.get(parameter_id.0 as usize).is_some_and(is_valid_unary_param);
        }
        if !self.structural.is_upstream(declaration) {
            return false;
        }
        let mut graph_parameters = self
            .type_graph
            .parameters
            .iter()
            .filter(|parameter| matches!(&parameter.owner, ParameterOwnerV1::Declaration { owner } if owner == declaration));
        match (graph_parameters.next(), graph_parameters.next()) {
            (Some(parameter), None) => is_valid_unary_param(parameter),
            (None, None) => true,
            _ => false,
        }
    }

    fn validate_checked_case_call_carrier_relation(
        &self,
        transfer: &CallableCheckedCaseCallTransferV1,
        case_parameter_type: ArtifactTypeId,
        carrier_actual_type: ArtifactTypeId,
        carrier_formal_index: u32,
    ) -> Result<(), ArtifactError> {
        use crate::semantic::aggregates::{DeclaredTypeStateV1, TypeTermV1};
        use crate::semantic::type_store::TypeV1;
        enum CarrierShape {
            Direct,
            AppliedInvariantNominal { origin: ArtifactTypeId },
        }

        let canonical_declared = |fact: &DeclaredTypeFactV1| match &fact.state {
            DeclaredTypeStateV1::Known {
                term: TypeTermV1::Canonical { ty },
            } => Some(*ty),
            _ => None,
        };
        let target_signature = self
            .callable_signatures
            .binary_search_by(|signature| signature.callable.cmp(&transfer.target))
            .ok()
            .map(|index| &self.callable_signatures[index]);

        if let Some(signature) = target_signature {
            if signature.parameters.len() != transfer.arguments.len() || signature.parameters.iter().any(|parameter| parameter.rest_mode != 0) {
                return Err(invalid("checked case call arity or rest parameters disagree with target signature"));
            }
            let Some(return_type) = canonical_declared(&signature.declared_return) else {
                return Err(invalid("checked case call target has no canonical declared return type"));
            };
            if !matches!(
                self.type_graph.types.get(return_type.0 as usize).map(|entry| &entry.form),
                Some(TypeV1::Parameter { parameter }) if *parameter == transfer.binder
            ) {
                return Err(invalid("checked case call target return type does not match its binder"));
            }

            let mut carrier_formal = None;
            for (formal_index, formal) in signature.parameters.iter().enumerate() {
                let Some(formal_type) = canonical_declared(&formal.declared_type) else {
                    return Err(invalid("checked case call target formal has no canonical declared type"));
                };
                let shape = match self.type_graph.types.get(formal_type.0 as usize).map(|entry| &entry.form) {
                    Some(TypeV1::Parameter { parameter }) if *parameter == transfer.binder => Some(CarrierShape::Direct),
                    Some(TypeV1::Applied { origin, arguments }) => {
                        let [StaticArgumentV1::Term { term: arg_type }] = arguments.as_slice() else {
                            if self.type_graph.contains_parameter(formal_type, transfer.binder) {
                                return Err(invalid("checked case call binder appears in an unsupported formal application"));
                            }
                            continue;
                        };
                        if !matches!(
                            self.type_graph.types.get(arg_type.0 as usize).map(|entry| &entry.form),
                            Some(TypeV1::Parameter { parameter }) if *parameter == transfer.binder
                        ) {
                            if self.type_graph.contains_parameter(formal_type, transfer.binder) {
                                return Err(invalid("checked case call binder appears in an unsupported formal application"));
                            }
                            continue;
                        }
                        let Some(TypeV1::Nominal { declaration }) = self.type_graph.types.get(origin.0 as usize).map(|entry| &entry.form) else {
                            return Err(invalid("checked case call carrier formal origin is not nominal"));
                        };
                        if !self.is_unary_invariant_carrier_nominal(declaration) {
                            return Err(invalid("checked case call carrier formal nominal is not unary invariant"));
                        }
                        Some(CarrierShape::AppliedInvariantNominal { origin: *origin })
                    }
                    _ => {
                        if self.type_graph.contains_parameter(formal_type, transfer.binder) {
                            return Err(invalid("checked case call binder appears in an unsupported formal position"));
                        }
                        None
                    }
                };
                if let Some(shape) = shape {
                    if carrier_formal.replace((formal_index, shape)).is_some() {
                        return Err(invalid("checked case call target has multiple carrier formals"));
                    }
                }
            }

            let Some((expected_formal_index, shape)) = carrier_formal else {
                return Err(invalid("checked case call target has no certified carrier formal"));
            };
            if carrier_formal_index as usize != expected_formal_index {
                return Err(invalid("checked case call carrier does not map to the target's certified carrier formal"));
            }
            let actual_matches = match shape {
                CarrierShape::Direct => carrier_actual_type == case_parameter_type,
                CarrierShape::AppliedInvariantNominal { origin } => matches!(
                    self.type_graph.types.get(carrier_actual_type.0 as usize).map(|entry| &entry.form),
                    Some(TypeV1::Applied { origin: actual_origin, arguments })
                        if *actual_origin == origin
                            && matches!(arguments.as_slice(), [StaticArgumentV1::Term { term }] if *term == case_parameter_type)
                ),
            };
            if !actual_matches {
                return Err(invalid("checked case call carrier actual type disagrees with the target's carrier formal"));
            }
            return Ok(());
        }

        let project = stable_callable_project(&transfer.target);
        let target_is_local = !self.external_callable_projects.is_some_and(|projects| projects.contains(project))
            && (!self.structural.is_upstream_project(project) || self.callable_signatures.iter().any(|row| stable_callable_project(&row.callable) == project));
        if target_is_local {
            return Err(invalid("checked case call target has no local canonical callable signature"));
        }

        let external_actual_matches = carrier_actual_type == case_parameter_type
            || matches!(
                self.type_graph.types.get(carrier_actual_type.0 as usize).map(|entry| &entry.form),
                Some(TypeV1::Applied { origin, arguments })
                    if matches!(arguments.as_slice(), [StaticArgumentV1::Term { term }] if *term == case_parameter_type)
                        && matches!(
                            self.type_graph.types.get(origin.0 as usize).map(|entry| &entry.form),
                            Some(TypeV1::Nominal { declaration }) if self.is_unary_invariant_carrier_nominal(declaration)
                        )
            );
        if !external_actual_matches {
            return Err(invalid("checked case call carrier actual type does not carry the exact case parameter"));
        }
        Ok(())
    }

    fn validate_behavioral_callable(&self, callable: &StableCallableRef, allocations: &mut AllocationBudget) -> Result<(), ArtifactError> {
        let project = stable_callable_project(callable);
        // A scoped admission must never treat a dependency's embedded row as
        // local authority. Only the authenticated prefix may admit that owner.
        if self.external_callable_projects.is_some_and(|projects| projects.contains(project)) {
            let validate = self
                .upstream_callable_authority
                .ok_or_else(|| invalid("external callable has no prefix authority"))?;
            return validate(callable, allocations);
        }
        let signature = self.invocation_signature(callable).is_some()
            || self
                .enum_requirements
                .iter()
                .any(|owner| owner.requirements.iter().any(|row| &row.requirement == callable))
            || self
                .trait_surfaces
                .iter()
                .any(|surface| surface.members.iter().any(|member| &member.callable == callable))
            || self.dispatch_surfaces.iter().any(|surface| {
                surface.instance_callables.iter().any(|fact| &fact.callable == callable)
                    || surface.class_callables.iter().any(|fact| &fact.callable == callable)
            });
        if signature {
            return Ok(());
        }
        // A package publishes only its own callable owners. A foreign
        // identity is a deferred reference, never a local declaration.
        // A standalone wire decode cannot authenticate the prefix.
        let local = !self.structural.is_upstream_project(project)
            || self.callable_signatures.iter().any(|row| stable_callable_project(&row.callable) == project)
            || self.callable_analyses.iter().any(|row| stable_callable_project(row.callable) == project)
            || self.module_static_bindings.iter().any(|row| &row.module.project == project);
        if local {
            return Err(invalid(format!("behavioral invocation target has no local callable authority: {callable:?}")));
        }
        if let Some(validate) = self.upstream_callable_authority {
            validate(callable, allocations)?;
        }
        Ok(())
    }

    fn validate_invocation_target(&self, target: &InvocationTargetV1, allocations: &mut AllocationBudget) -> Result<(), ArtifactError> {
        let owner = match target {
            InvocationTargetV1::Behavioral { callable } => return self.validate_behavioral_callable(callable, allocations),
            InvocationTargetV1::VariantConstructor { variant } => &variant.owner,
            InvocationTargetV1::DataConstructor { owner } | InvocationTargetV1::DataComponent { owner, .. } => owner,
        };
        // Explicit admission scope takes precedence over candidate-supplied rows.
        // Wire validation can defer a foreign owner, but cannot authenticate it.
        let external = self.external_callable_projects.map_or_else(
            || self.structural.is_upstream(owner) && !self.structural.has_declaration(owner),
            |projects| projects.contains(&owner.module.project),
        );
        if external {
            if let Some(validate) = self.upstream_structural_invocation_authority {
                return validate(target, allocations);
            }
            if self.external_callable_projects.is_some() || self.upstream_callable_authority.is_some() {
                return Err(invalid("external structural invocation has no authenticated prefix authority"));
            }
            return Ok(());
        }
        match target {
            InvocationTargetV1::Behavioral { .. } => unreachable!(),
            InvocationTargetV1::VariantConstructor { variant } => {
                if self
                    .structural
                    .variant_contracts()
                    .iter()
                    .any(|row| &row.variant == variant && row.constructor.is_some())
                {
                    Ok(())
                } else {
                    Err(invalid("variant-constructor target has no exact variant constructor authority"))
                }
            }
            InvocationTargetV1::DataConstructor { owner } => {
                if self.structural.data_contracts().iter().any(|row| &row.owner == owner) {
                    Ok(())
                } else {
                    Err(invalid("data-constructor target has no data declaration authority"))
                }
            }
            InvocationTargetV1::DataComponent { owner, index } => {
                if self
                    .structural
                    .data_contracts()
                    .iter()
                    .find(|row| &row.owner == owner)
                    .is_some_and(|row| (*index as usize) < row.components.len())
                {
                    Ok(())
                } else {
                    Err(invalid("data-component target has no data component authority"))
                }
            }
        }
    }

    fn invocation_target_matches_associated_member(&self, target: &InvocationTargetV1, member: &AssociatedMemberV1) -> bool {
        match (target, member) {
            (InvocationTargetV1::VariantConstructor { variant: target }, AssociatedMemberV1::Variant { variant: member }) => target == member,
            (InvocationTargetV1::DataConstructor { owner: target }, AssociatedMemberV1::DataConstructor { owner: member }) => target == member,
            (
                InvocationTargetV1::DataComponent {
                    owner: t_owner,
                    index: t_index,
                },
                AssociatedMemberV1::DataComponent {
                    owner: m_owner,
                    index: m_index,
                },
            ) => t_owner == m_owner && t_index == m_index,
            _ => false,
        }
    }

    fn validate_callable_trait_dispatch_site(&self, site: &CallableTraitDispatchSiteV1, limits: &ValidationLimits) -> Result<(), ArtifactError> {
        let validate_requirement = |requirement: &CallableRequirementIdentityV1| {
            if requirement.selector.is_empty()
                || requirement.selector.len() > limits.max_string_bytes
                || requirement.side > 1
                || !is_canonical_requirement_selector(&requirement.selector)
            {
                return Err(invalid("callable trait-dispatch requirement identity is invalid"));
            }
            Ok(())
        };
        match site {
            CallableTraitDispatchSiteV1::AbstractRequirement { requirement } => validate_requirement(requirement)?,
            CallableTraitDispatchSiteV1::HeaderAssumed {
                instantiated: conformance,
                requirement,
                signature,
                ..
            }
            | CallableTraitDispatchSiteV1::Assumed {
                conformance,
                requirement,
                signature,
            } => {
                validate_requirement(requirement)?;
                if !self.trait_reaches_requirement_owner(&conformance.trait_ref.declaration, &requirement.owner) {
                    return Err(invalid("assumed trait dispatch requirement belongs to another trait"));
                }
                validate_callable_signature(signature, limits)?;
            }
            CallableTraitDispatchSiteV1::Existential {
                trait_ref,
                requirement,
                signature,
            } => {
                validate_requirement(requirement)?;
                if !self.trait_reaches_requirement_owner(&trait_ref.declaration, &requirement.owner) {
                    return Err(invalid("existential trait dispatch requirement belongs to another trait"));
                }
                for argument in &trait_ref.arguments {
                    self.validate_denotation_type(*argument)?;
                }
                validate_callable_signature(signature, limits)?;
            }
            CallableTraitDispatchSiteV1::Evidenced { selection } => {
                validate_requirement(&selection.requirement)?;
                if selection.exact_target.0 as usize >= self.type_graph.types.len()
                    || !self.trait_reaches_requirement_owner(&selection.exact_trait_ref.declaration, &selection.requirement.owner)
                    || selection.requirement_targets.len() > limits.max_semantic_entries_per_family
                    || selection.requirement_targets.windows(2).any(|pair| {
                        (&pair[0].requirement.owner, &pair[0].requirement.selector, pair[0].requirement.side)
                            >= (&pair[1].requirement.owner, &pair[1].requirement.selector, pair[1].requirement.side)
                    })
                {
                    return Err(invalid("evidenced trait dispatch identity or requirement targets are invalid"));
                }
                for argument in &selection.exact_trait_ref.arguments {
                    self.validate_denotation_type(*argument)?;
                }
                validate_callable_signature(&selection.signature, limits)?;
                for target in &selection.requirement_targets {
                    validate_requirement(&target.requirement)?;
                }
            }
        }
        Ok(())
    }

    fn validate_conditional_dispatch_selection(&self, selection: &ConditionalDispatchSelectionV1) -> Result<(), ArtifactError> {
        if selection.side > 1
            || selection.callable.side
                != if selection.side == 0 {
                    StableDispatchSide::Instance
                } else {
                    StableDispatchSide::Class
                }
        {
            return Err(invalid("conditional dispatch selection has an invalid or inconsistent side"));
        }
        match &selection.callable.owner {
            StableCallableOwnerRef::Declaration(declaration) if declaration == &selection.declaring_owner => {}
            StableCallableOwnerRef::Variant(variant) if variant.owner == selection.declaring_owner => {}
            _ => return Err(invalid("conditional dispatch selection callable does not belong to its declaring owner")),
        }
        // A conditional member contributed by a dependency's impl is
        // serialized (and validated) by that dependency's artifact.
        let impl_project = &selection.impl_id.module.project;
        let is_local_project = !self.structural.is_upstream(&selection.declaring_owner)
            || self.module_static_bindings.iter().any(|index| &index.module.project == impl_project)
            || self
                .conformance_heads
                .iter()
                .any(|head| &head.head_id.source_impl.module.project == impl_project)
            || self.dispatch_surfaces.iter().any(|surface| &surface.declaration.module.project == impl_project)
            || self.callable_signatures.iter().any(|sig| &sig.owner.module.project == impl_project);
        if !is_local_project {
            return Ok(());
        }
        if self.conditional_inherent_sets.iter().any(|set| {
            let target_matches = match (&set.target, &selection.callable.owner) {
                (InherentImplTargetV1::Declaration { declaration }, StableCallableOwnerRef::Declaration(decl)) => declaration == decl,
                (InherentImplTargetV1::ExactEnumCase { variant }, StableCallableOwnerRef::Variant(var)) => variant == var,
                _ => false,
            };
            target_matches
                && set.members.iter().any(|member| {
                    member.impl_id == selection.impl_id
                        && member.callable == selection.callable
                        && member.signature.owner == selection.declaring_owner
                        && member.signature.side == selection.side
                })
        }) {
            Ok(())
        } else {
            Err(invalid("conditional dispatch selection has no serialized implementation-member authority"))
        }
    }

    fn validate_static_callable_bodies(
        &self,
        bodies: &[StaticCallableBodyRecordV1],
        limits: &ValidationLimits,
        allocations: &mut AllocationBudget,
    ) -> Result<(), ArtifactError> {
        if bodies.len() > limits.max_semantic_entries_per_family || bodies.windows(2).any(|pair| pair[0].callable >= pair[1].callable) {
            return Err(invalid("static callable body owners are duplicated, unsorted, or exceed their limit"));
        }
        for body in bodies {
            let signature_index = self
                .callable_signatures
                .binary_search_by(|signature| signature.callable.cmp(&body.callable))
                .map_err(|_| invalid("static callable body owner has no canonical callable signature"))?;
            let signature = &self.callable_signatures[signature_index];
            let analysis = self
                .callable_analyses
                .find_by_callable(&body.callable)
                .ok_or_else(|| invalid("static callable body owner has no checked callable analysis"))?;
            if body.program.parameter_count as usize != signature.parameters.len() || body.program.local_count as usize > limits.max_semantic_entries_per_family
            {
                return Err(invalid("static callable body frame layout disagrees with its callable signature or limit"));
            }
            if matches!(body.lane, StaticCallableBodyLaneV1::PublicEntry)
                && (signature.static_call_contract != StaticCallContractV1::DeclaredConst || signature.implementation != ImplementationKindV1::Telos)
            {
                return Err(invalid("static callable public entry lacks a declared-const Telos signature"));
            }
            let program = &body.program;
            if program.calls.len() > limits.max_semantic_entries_per_family
                || program.patterns.len() > limits.max_semantic_entries_per_family
                || program.conformance_evidence.len() > limits.max_semantic_entries_per_family
                || program.static_constant_reads.len() > limits.max_semantic_entries_per_family
                || program
                    .static_constant_reads
                    .windows(2)
                    .any(|pair| (&pair[0].module, &pair[0].name) >= (&pair[1].module, &pair[1].name))
            {
                return Err(invalid("static callable program table is unsorted or exceeds its owner-local limit"));
            }
            for read in &program.static_constant_reads {
                crate::semantic::operational::validate_module(&read.module, limits)?;
                if read.name.is_empty() || read.name.len() > limits.max_string_bytes {
                    return Err(invalid("static callable constant read has an invalid name"));
                }
            }
            validate_static_callable_application_rows(analysis, &program.applications, limits)?;
            crate::semantic::operational::validate_op(
                &program.root,
                program.parameter_count,
                program.local_count,
                &program.applications.rows,
                program.calls.len(),
                program.patterns.len(),
                0,
                limits,
                crate::semantic::operational::OperationalValidationContext {
                    type_graph: self.type_graph,
                    trait_surfaces: self.trait_surfaces,
                    callable: Some((analysis, &program.calls)),
                },
            )?;

            let mut pattern_provenance = allocations.vector::<(u32, u32)>(program.patterns.len()).map_err(allocation_error)?;
            for pattern in &program.patterns {
                let resolution = analysis
                    .match_resolutions
                    .iter()
                    .find(|resolution| resolution.expression == pattern.match_expression)
                    .ok_or_else(|| invalid("static callable pattern references an absent checked match expression"))?;
                let arm = resolution
                    .arms
                    .iter()
                    .find(|arm| arm.arm_index == pattern.arm_index)
                    .ok_or_else(|| invalid("static callable pattern references an absent checked match arm"))?;
                if pattern.bindings.len() > limits.max_semantic_entries_per_family
                    || pattern.bindings.windows(2).any(|pair| pair[0].binding >= pair[1].binding)
                    || pattern
                        .bindings
                        .iter()
                        .any(|binding| binding.binding as usize >= analysis.bindings.len() || binding.slot >= program.local_count)
                {
                    return Err(invalid("static callable pattern bindings are unsorted, dangling, or out of range"));
                }
                let mut checked_bindings = allocations.vector::<u32>(arm.bindings.len()).map_err(allocation_error)?;
                checked_bindings.extend(arm.bindings.iter().map(|binding| binding.binding));
                checked_bindings.sort_unstable();
                if checked_bindings.windows(2).any(|pair| pair[0] == pair[1])
                    || checked_bindings.len() != pattern.bindings.len()
                    || checked_bindings
                        .iter()
                        .zip(&pattern.bindings)
                        .any(|(checked, static_binding)| *checked != static_binding.binding)
                {
                    return Err(invalid("static callable pattern bindings disagree with the checked match arm"));
                }
                let mut slots = allocations.vector::<u32>(pattern.bindings.len()).map_err(allocation_error)?;
                slots.extend(pattern.bindings.iter().map(|binding| binding.slot));
                slots.sort_unstable();
                if slots.windows(2).any(|pair| pair[0] == pair[1]) {
                    return Err(invalid("static callable pattern local slots are duplicated"));
                }
                pattern_provenance.push((pattern.match_expression, pattern.arm_index));
            }
            pattern_provenance.sort_unstable();
            if pattern_provenance.windows(2).any(|pair| pair[0] == pair[1]) {
                return Err(invalid("static callable pattern provenance is duplicated"));
            }

            validate_callable_evidence_graph(&[], &program.conformance_evidence, limits, allocations)?;
            for call in &program.calls {
                if call.source.start > call.source.end || call.target.selector.is_empty() || call.target.selector.len() > limits.max_string_bytes {
                    return Err(invalid("static callable call-site identity or source range is invalid"));
                }
                if matches!(&call.dispatch, StaticCallableDispatchV1::Exact) && stable_callable_project(&call.target) == stable_callable_project(&body.callable)
                {
                    let target_signature_index = self
                        .callable_signatures
                        .binary_search_by(|signature| signature.callable.cmp(&call.target))
                        .map_err(|_| invalid("local exact static callable target has no canonical callable signature"))?;
                    let target_signature = &self.callable_signatures[target_signature_index];
                    let generated_static_getter = target_signature.static_call_contract == StaticCallContractV1::DeclaredConst
                        && self
                            .callable_definitions
                            .binary_search_by(|definition| definition.callable.cmp(&call.target))
                            .ok()
                            .is_some_and(|index| {
                                matches!(
                                    self.callable_definitions[index].body_provenance,
                                    CallableDefinitionBodyProvenanceV1::GeneratedDataComponentProjection { .. }
                                )
                            });
                    if target_signature.implementation == ImplementationKindV1::Telos
                        && !generated_static_getter
                        && bodies.binary_search_by(|target_body| target_body.callable.cmp(&call.target)).is_err()
                    {
                        return Err(invalid("local exact Telos static callable target has no portable body"));
                    }
                }
                if let Some(result_type) = call.result_type {
                    self.validate_denotation_type(result_type)?;
                }
                if let Some(specialization) = &call.specialization {
                    if specialization.bindings.len() > limits.max_semantic_entries_per_family
                        || specialization.bindings.windows(2).any(|pair| pair[0].parameter >= pair[1].parameter)
                        || specialization.conformances.len() > limits.max_semantic_entries_per_family
                    {
                        return Err(invalid("static callable specialization bindings are invalid or unsorted"));
                    }
                    for binding in &specialization.bindings {
                        let parameter = self
                            .type_graph
                            .parameters
                            .get(binding.parameter.0 as usize)
                            .ok_or_else(|| invalid("static callable specialization references an absent type parameter"))?;
                        let kind = self
                            .type_graph
                            .kinds
                            .get(parameter.kind.0 as usize)
                            .ok_or_else(|| invalid("static callable specialization parameter has an absent kind"))?;
                        let owner_matches = match (&parameter.owner, &specialization.callable.owner) {
                            (crate::semantic::type_store::ParameterOwnerV1::Callable { owner }, _) => owner == &specialization.callable,
                            (crate::semantic::type_store::ParameterOwnerV1::Declaration { owner }, StableCallableOwnerRef::Declaration(call_owner)) => {
                                owner == call_owner
                            }
                            (crate::semantic::type_store::ParameterOwnerV1::Declaration { owner }, StableCallableOwnerRef::Variant(call_owner)) => {
                                owner == &call_owner.owner
                            }
                            (crate::semantic::type_store::ParameterOwnerV1::Impl { owner }, StableCallableOwnerRef::Conformance(call_owner)) => {
                                owner == call_owner
                            }
                            _ => false,
                        };
                        if !owner_matches {
                            return Err(invalid("static callable specialization parameter is not owned by its selected callable"));
                        }
                        match &binding.argument {
                            StaticArgumentV1::Term { term } => {
                                if term.0 as usize >= self.type_graph.types.len() || is_record_row_kind(kind) {
                                    return Err(invalid("static callable specialization term disagrees with its parameter kind or type graph"));
                                }
                            }
                            StaticArgumentV1::RecordRow { row } => {
                                if row.0 as usize >= self.type_graph.rows.len() || !is_record_row_kind(kind) {
                                    return Err(invalid("static callable specialization row disagrees with its parameter kind or type graph"));
                                }
                            }
                            StaticArgumentV1::DynamicType => {
                                if !matches!(kind, crate::semantic::type_store::KindV1::Type) {
                                    return Err(invalid("Dynamic static callable argument requires a proper-type parameter"));
                                }
                            }
                            StaticArgumentV1::Value { value } => {
                                if value.0 as usize >= self.type_graph.values.values.len() || is_record_row_kind(kind) {
                                    return Err(invalid(
                                        "static callable specialization value disagrees with its parameter kind or paired value graph",
                                    ));
                                }
                            }
                        }
                    }
                    for binding in &specialization.conformances {
                        match &binding.source {
                            CallableGenericCallConformanceSourceV1::Exact { evidence } => {
                                validate_static_body_evidence_reference(&program.conformance_evidence, *evidence, Some(0))?;
                            }
                            CallableGenericCallConformanceSourceV1::Derived { evidence } => {
                                validate_static_body_evidence_reference(&program.conformance_evidence, *evidence, Some(2))?;
                            }
                            CallableGenericCallConformanceSourceV1::CompilerDerived { evidence } => {
                                validate_static_body_evidence_reference(&program.conformance_evidence, *evidence, Some(3))?;
                            }
                            CallableGenericCallConformanceSourceV1::Forwarded { .. } => {}
                        }
                    }
                }
                if let Some(capability) = &call.conditional_capability {
                    self.validate_conditional_dispatch_selection(&capability.selection)?;
                    validate_witness_specialization_references(&program.conformance_evidence, &capability.applicability)?;
                    if let Some(bindings) = &capability.applicability.conformance_provenance {
                        for binding in bindings {
                            let (ordinal, expected) = match &binding.source {
                                CallableGenericCallConformanceSourceV1::Exact { evidence } => (Some(*evidence), Some(0)),
                                CallableGenericCallConformanceSourceV1::Derived { evidence } => (Some(*evidence), Some(2)),
                                CallableGenericCallConformanceSourceV1::CompilerDerived { evidence } => (Some(*evidence), Some(3)),
                                CallableGenericCallConformanceSourceV1::Forwarded { .. } => (None, None),
                            };
                            if let Some(ordinal) = ordinal {
                                validate_static_body_evidence_reference(&program.conformance_evidence, ordinal, expected)?;
                            }
                        }
                    }
                }
                if let StaticCallableDispatchV1::Assumed { conformance, requirement } = &call.dispatch
                    && (!self.trait_reaches_requirement_owner(&conformance.trait_ref.declaration, &requirement.owner)
                        || requirement.selector.is_empty()
                        || requirement.selector.len() > limits.max_string_bytes
                        || requirement.side > 1
                        || !is_canonical_requirement_selector(&requirement.selector))
                {
                    return Err(invalid("static callable assumed dispatch requirement is invalid"));
                }
            }
        }
        Ok(())
    }
}

fn validate_conformance_head(head: &ConformanceHeadRecordV1, type_graph: &TypeGraphV1, limits: &ValidationLimits) -> Result<(), ArtifactError> {
    if head.head_id.source_impl.module != head.source_module {
        return Err(invalid("conformance head source implementation disagrees with its source module"));
    }
    if head.eligible && !head.authorized {
        return Err(invalid("ineligible conformance authorization cannot be published as eligible"));
    }
    let type_index = |ty: ArtifactTypeId| -> Result<usize, ArtifactError> {
        let index = usize::try_from(ty.0).map_err(|_| invalid("conformance head type index exceeds address space"))?;
        if index >= type_graph.types.len() {
            return Err(invalid("conformance head references an absent type"));
        }
        Ok(index)
    };
    type_index(head.target_type)?;
    if head.trait_ref.arguments.len() > limits.max_semantic_entries_per_family {
        return Err(invalid("conformance trait reference exceeds its argument limit"));
    }
    for argument in &head.trait_ref.arguments {
        type_index(*argument)?;
    }
    if let Some(signature) = &head.generic_signature
        && (signature.parameters.len() > limits.max_semantic_entries_per_family
            || signature.constraints.len() > limits.max_semantic_entries_per_family
            || !matches!(
                &signature.owner,
                crate::semantic::type_store::ParameterOwnerV1::Impl { owner } if owner == &head.head_id.source_impl
            ))
    {
        return Err(invalid("conformance head generic signature is malformed or exceeds its limits"));
    }
    Ok(())
}

fn stable_callable_project(callable: &StableCallableRef) -> &StableProjectRef {
    match &callable.owner {
        StableCallableOwnerRef::Declaration(owner) => &owner.module.project,
        StableCallableOwnerRef::Variant(variant) => &variant.owner.module.project,
        StableCallableOwnerRef::Conformance(implementation) => &implementation.module.project,
    }
}

pub const SEMANTIC_WORLD_SCHEMA_V4: u32 = 4;
pub const SEMANTIC_WORLD_SCHEMA_V5: u32 = 5;
/// The type graph carries its paired static values (P2 T5, type graph schema V3).
pub const SEMANTIC_WORLD_SCHEMA_V6: u32 = 6;
/// Callable signature records carry the declaration-owned static-call contract
/// (S01-R). V6 records have no such field, so V6 is rejected rather than read
/// with a default that could grant `DeclaredConst` by omission.
pub const SEMANTIC_WORLD_SCHEMA_V7: u32 = 7;
/// SEMANTIC_WORLD now carries portable static callable bodies and their checked call authority.
pub const SEMANTIC_WORLD_SCHEMA_V8: u32 = 8;
/// Budget reports distinguish static execution limits from query-complexity limits.
pub const SEMANTIC_WORLD_SCHEMA_V9: u32 = 9;
/// Schema V10 carries proof-predicate goals and labeled tuple-pattern coordinates.
pub const SEMANTIC_WORLD_SCHEMA_V10: u32 = 10;
/// Schema V11 carries canonical stored-property backing and accessor identities.
pub const SEMANTIC_WORLD_SCHEMA_V11: u32 = 11;
pub const SEMANTIC_WORLD_SCHEMA_V12: u32 = 12;
/// Schema V13 preserves member finality and independent intrinsic ownership.
pub const SEMANTIC_WORLD_SCHEMA_V13: u32 = 13;
/// Schema V14 preserves per-head conformance identity, supertrait edges, and
/// inherited trait-requirement provenance.
pub const SEMANTIC_WORLD_SCHEMA_V14: u32 = 14;
/// Schema V15 preserves the full 128-bit constructor input fingerprint.
pub const SEMANTIC_WORLD_SCHEMA_V15: u32 = 15;
/// Schema V16 preserves the exact typed arm of a native surface identity.
pub const SEMANTIC_WORLD_SCHEMA_V16: u32 = 16;
/// Schema V17 transports closed-by-default class hierarchy policy.
pub const SEMANTIC_WORLD_SCHEMA_V17: u32 = 17;
/// Schema V18 transports canonical class instantiation facts: declared
/// abstractness and unresolved abstract-member requirements.
pub const SEMANTIC_WORLD_SCHEMA_V18: u32 = 18;
/// Schema V19 records each type-graph parameter's value classifier
/// (`N: Int`, `Sel: Selector`); earlier schemas decode it as absent.
pub const SEMANTIC_WORLD_SCHEMA_V19: u32 = 19;
/// Schema V20 preserves declaration-contract observations as a distinct
/// callable-analysis semantic dependency. Physical callable contract storage
/// continues to reuse `CallableSignatureRecordV1`; only logical dependency
/// identity is new.
pub const SEMANTIC_WORLD_SCHEMA_V20: u32 = 20;
/// Schema V21 records the explicit compile-time capability of every ordinary
/// algebraic declaration. Earlier worlds predate `const data` and therefore
/// retain the historical implicit-static interpretation on import.
pub const SEMANTIC_WORLD_SCHEMA_V21: u32 = 21;
/// Schema V22 transports the full prefix-`&` callable-reference ownership
/// split. V8-V21 callable-reference rows are decoded as legacy bound families;
/// current rows can additionally carry declaration-associated exact/family
/// references without source reconstruction.
pub const SEMANTIC_WORLD_SCHEMA_V22: u32 = 22;
/// Schema V23 records the structural component projected by a generated getter.
pub const SEMANTIC_WORLD_SCHEMA_V23: u32 = 23;
/// Schema V24 transports canonical selector-pattern type-member arguments.
pub const SEMANTIC_WORLD_SCHEMA_V24: u32 = 24;
/// Schema V25 transports generative static bound Family values.
pub const SEMANTIC_WORLD_SCHEMA_V25: u32 = 25;
/// Schema V26 transports checked static Family acquisition and activation operations.
pub const SEMANTIC_WORLD_SCHEMA_V26: u32 = 26;
/// Static constant records retain the full evaluation input revision.
pub const SEMANTIC_WORLD_SCHEMA_V27: u32 = 27;
/// Schema V28 generalizes per-member `BoundFamily` trait dispatch evidence from
/// `Option<TraitDispatchSelection>` to `Option<TraitDispatchSite>`, supporting
/// evidenced, assumed, abstract-requirement, and existential family members.
pub const SEMANTIC_WORLD_SCHEMA_V28: u32 = 28;
/// Schema V29 transports first-class static `SelectorPattern` values and
/// operational `TypeMemberProjection` static definitions (`PickOf` / `PickAssociatedOf`).
pub const SEMANTIC_WORLD_SCHEMA_V29: u32 = 29;
/// Schema V30 transports typed live `UnboundFamily<S, P>` callable-reference
/// acquisition authority without a captured receiver.
pub const SEMANTIC_WORLD_SCHEMA_V30: u32 = 30;
/// Schema V31 preserves the exact selector proved for Family activation
/// separately from the legacy base-erased operation shape.
pub const SEMANTIC_WORLD_SCHEMA_V31: u32 = 31;
/// Schema V32 transports owner-authorized exact-case logical slot reads.
pub const SEMANTIC_WORLD_SCHEMA_V32: u32 = 32;
/// V33 introduces declaration-backed nominal product pattern evidence.
pub const SEMANTIC_WORLD_SCHEMA_V33: u32 = 33;
/// V34 adds statically irrefutable declaration product pattern sites.
pub const SEMANTIC_WORLD_SCHEMA_V34: u32 = 34;
/// V35 transports checked positive `name is T` pattern membership authority.
pub const SEMANTIC_WORLD_SCHEMA_V35: u32 = 35;
pub const SEMANTIC_WORLD_SCHEMA_V36: u32 = 36;
/// V37 transports runtime-selected `TestOf<B>` membership targets (`CallableTypeTestClassificationV1::RuntimeCarrier`).
pub const SEMANTIC_WORLD_SCHEMA_V37: u32 = 37;
/// V38 distinguishes operational descriptor values from kinded results.
pub const SEMANTIC_WORLD_SCHEMA_V38: u32 = 38;
/// V39 adds owned static-definition pattern tables, local proof graphs,
/// explicit kinded-to-descriptor reification, and value-domain static
/// application arguments in canonical type graphs.
pub const SEMANTIC_WORLD_SCHEMA_V39: u32 = 39;
/// V40 transports checked proper-type subtype and equivalence operations.
pub const SEMANTIC_WORLD_SCHEMA_V40: u32 = 40;
/// V41 transports compiler-owned first-class TypeForm equality and hashing.
pub const SEMANTIC_WORLD_SCHEMA_V41: u32 = 41;
/// V42 transports canonical proper-type intersection operations and graph nodes.
pub const SEMANTIC_WORLD_SCHEMA_V42: u32 = 42;
/// V43 transports branch-local/rigid intersection terms in proof evidence.
pub const SEMANTIC_WORLD_SCHEMA_V43: u32 = 43;
/// V44 transports compiler-owned proper-type union in canonical static operational programs.
pub const SEMANTIC_WORLD_SCHEMA_V44: u32 = 44;
/// V45 transports explicit first-class TypeForm-to-kinded-result denotation in canonical static programs.
pub const SEMANTIC_WORLD_SCHEMA_V45: u32 = 45;
/// Scoped conformance obligations on callable local proof constraints.
pub const SEMANTIC_WORLD_SCHEMA_V46: u32 = 46;
/// Closed labeled Pack field projections in callable analyses.
pub const SEMANTIC_WORLD_SCHEMA_V47: u32 = 47;
/// Durable checked case-local trait-operation authority.
pub const SEMANTIC_WORLD_SCHEMA_V48: u32 = 48;
/// Exact match-scrutinee expression identity for portable case provenance.
pub const SEMANTIC_WORLD_SCHEMA_V49: u32 = 49;
/// V50 transports checked case-local equality authority.
pub const SEMANTIC_WORLD_SCHEMA_V50: u32 = 50;
/// V51 independently authenticates checked case-operator expression identity
/// and transports the exact checked-call carrier relation.
pub const SEMANTIC_WORLD_SCHEMA_V51: u32 = 51;
/// V52 transports immutable case-call result bindings and their producer relation.
pub const SEMANTIC_WORLD_SCHEMA_V52: u32 = 52;
/// Exact scoped callable rest modes.
pub const SEMANTIC_WORLD_SCHEMA_V53: u32 = 53;
/// Structural callable value-contract roles.
pub const SEMANTIC_WORLD_SCHEMA_V54: u32 = 54;
/// Explicit declared structural rest domains.
pub const SEMANTIC_WORLD_SCHEMA_V55: u32 = 55;
/// Scoped open proper Tuple terms.
pub const SEMANTIC_WORLD_SCHEMA_V56: u32 = 56;
/// Callable-owned checked and executable static applications.
pub const SEMANTIC_WORLD_SCHEMA_V57: u32 = 57;
/// Durable source-ordered Tuple construction authority.
pub const SEMANTIC_WORLD_SCHEMA_V58: u32 = 58;
/// Private open positional/labeled kinded lanes for variadic inference.
pub const SEMANTIC_WORLD_SCHEMA_V59: u32 = 59;
/// V60 separates Tuple execution authority from optional exact type evidence.
pub const SEMANTIC_WORLD_SCHEMA_V60: u32 = 60;
/// V61 transports owner-local checked Tuple safe integer lookup candidates.
pub const SEMANTIC_WORLD_SCHEMA_V61: u32 = 61;
pub const SEMANTIC_WORLD_SCHEMA_V62: u32 = 62;
/// Lane-relative structural Tuple projection and its receiver/key evidence.
pub const SEMANTIC_WORLD_SCHEMA_V63: u32 = 63;
/// Mandatory symbolic Tuple result recipes.
pub const SEMANTIC_WORLD_SCHEMA_V64: u32 = 64;
/// Operation-tagged Tuple lookup evidence, including exact Symbol keys.
pub const SEMANTIC_WORLD_SCHEMA_V65: u32 = 65;
/// Native type metadata can express associated/member projections such as
/// `Self::Element` and `Self::Labeled::Element`.
pub const SEMANTIC_WORLD_SCHEMA_V66: u32 = 66;
/// Direct-value raising Tuple lookup observations (`RaisingIntegerLookup`, `RaisingSymbolLookup`).
pub const SEMANTIC_WORLD_SCHEMA_V67: u32 = 67;
/// Checked Tuple `RangeSlice` observations, exact integral Range endpoints, and Slice results.
pub const SEMANTIC_WORLD_SCHEMA_V68: u32 = 68;
/// Retires proper `Pack` identities and `Tuple::Entries` (`TM28`/`SV5`/`V69`/`V45`/`ABI21`).
pub const SEMANTIC_WORLD_SCHEMA_V69: u32 = 69;
/// Owner-local actual scalar argument candidates for rest invocation.
pub const SEMANTIC_WORLD_SCHEMA_V70: u32 = 70;
/// Native Range leaf values in the ordinary static-value graph.
pub const SEMANTIC_WORLD_SCHEMA_V71: u32 = 71;
/// Authenticated whole-module-constant Range slice candidates.
pub const SEMANTIC_WORLD_SCHEMA_V72: u32 = 72;
pub const SEMANTIC_WORLD_SCHEMA_V73: u32 = 73;
pub const SEMANTIC_WORLD_SCHEMA_V74: u32 = 74;
pub const SEMANTIC_WORLD_SCHEMA_V75: u32 = 75;
/// Lexical header witnesses in for loops and positional expansions.
pub const SEMANTIC_WORLD_SCHEMA_V76: u32 = 76;
/// Portable `@deprecated` metadata table (`TDEP\x01`).
pub const SEMANTIC_WORLD_SCHEMA_V77: u32 = 77;
/// Primary-constructor parameter defaultability (`defaulted_parameters`).
pub const SEMANTIC_WORLD_SCHEMA_V78: u32 = 78;
/// Pattern matching completion: literal/range/selector/product/collection/guard/match-test wire IR.
pub const SEMANTIC_WORLD_SCHEMA_V79: u32 = 79;
/// Runtime-checked openings of `Dynamic` values at an existential type.
pub const SEMANTIC_WORLD_SCHEMA_V80: u32 = 80;
pub const SEMANTIC_WORLD_SCHEMA_CURRENT: u32 = SEMANTIC_WORLD_SCHEMA_V80;

/// Opaque versioned wire envelope for `DeprecationTable` (`TDEP\x01`).
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct DeprecationTableWireV1(pub Vec<u8>);

impl Wire for DeprecationTableWireV1 {
    fn write(&self, out: &mut BinaryWriter) -> Result<(), ArtifactError> {
        if out.legacy_pre_v77_world {
            if !self.0.is_empty() {
                return Err(invalid("deprecation table requires semantic world schema V77"));
            }
            return Ok(());
        }
        out.write_bytes_with_len(&self.0);
        Ok(())
    }

    fn read(input: &mut Decode<'_>) -> Result<Self, ArtifactError> {
        if input.semantic_world_schema.is_some_and(|schema| schema < SEMANTIC_WORLD_SCHEMA_V77) {
            return Ok(Self::default());
        }
        let max_len = usize::try_from(input.limits.max_decoded_section_bytes).unwrap_or(usize::MAX);
        let bytes = input.reader.read_bytes_with_len(max_len)?;
        let mut owned = input.allocations.vector::<u8>(bytes.len())?;
        owned.extend_from_slice(bytes);
        Ok(Self(owned))
    }
}

/// The container directory and section decoder must accept the same versions.
/// Field-level feature gates use their introduction version, not an exhaustive
/// list of later schema versions.
pub(crate) fn semantic_world_schema_supported(schema: u32) -> bool {
    (SEMANTIC_WORLD_SCHEMA_V8..=SEMANTIC_WORLD_SCHEMA_CURRENT).contains(&schema)
}

record!(
    /// Canonical instantiation facts of one class declaration: declared
    /// abstractness plus the stable identities of every unresolved abstract
    /// member requirement, in canonical callable order.
    ClassInstantiationRecordV1 {
        declaration: StableDeclarationRef,
        declared_abstract: bool,
        requirements: Vec<StableCallableRef>,
    }
);

/// Class-instantiation rows of a semantic world.
///
/// Worlds before schema V18 carry no such facts. That absence is
/// [`Self::Unavailable`]; it must never be read as `declared_abstract = false`
/// with an empty requirement set, because that would relabel an unknown class
/// as concrete. Current worlds always carry [`Self::Available`].
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum ClassInstantiationRowsV1 {
    /// A legacy world that never recorded class instantiation facts.
    Unavailable,
    /// Complete rows, sorted by declaration.
    Available(Vec<ClassInstantiationRecordV1>),
}

impl ClassInstantiationRowsV1 {
    /// Rows when available.
    pub fn rows(&self) -> Option<&[ClassInstantiationRecordV1]> {
        match self {
            Self::Unavailable => None,
            Self::Available(rows) => Some(rows),
        }
    }
}

impl Wire for ClassInstantiationRowsV1 {
    fn write(&self, out: &mut BinaryWriter) -> Result<(), ArtifactError> {
        match self {
            Self::Unavailable => Err(invalid("current semantic worlds require class instantiation rows")),
            Self::Available(rows) => rows.write(out),
        }
    }

    fn read(input: &mut Decode<'_>) -> Result<Self, ArtifactError> {
        if input.semantic_world_schema.is_some_and(|schema| schema < SEMANTIC_WORLD_SCHEMA_V18) {
            return Ok(Self::Unavailable);
        }
        Ok(Self::Available(Vec::<ClassInstantiationRecordV1>::read(input)?))
    }
}

record!(SemanticWorldV4 {
    type_graph: TypeGraphV1,
    structural_contracts: StructuralPrimaryContractsV2,
    enum_requirements: Vec<EnumRequirementOwnerV1>,
    static_values: StaticValueGraphV1,
    static_definitions: Vec<StaticDefinitionRecordV1>,
    static_constants: Vec<StaticConstantRecordV1>,
    module_static_bindings: Vec<ModuleStaticBindingIndexV1>,
    witness_plans: Vec<WitnessPlanV1>,
    derived_conformance_rules: Vec<DerivedConformanceRuleRecordV1>,
    callable_signatures: Vec<CallableSignatureRecordV1>,
    callable_definitions: Vec<CallableDefinitionRecordV1>,
    callable_analyses: Vec<CallableAnalysisRecordV2>,
    trait_surfaces: Vec<TraitSurfaceRecordV1>,
    dispatch_surfaces: Vec<DeclarationSurfaceRecordV1>,
    conditional_inherent_sets: Vec<ConditionalInherentSetV1>,
    conformance_heads: Vec<ConformanceHeadRecordV1>,
    constructor_initializations: Vec<ConstructorInitializationRecordV2>,
    type_member_declarations: Vec<TypeMemberDeclarationRecordV1>,
    associated_static_domains: Vec<AssociatedStaticDomainRecordV1>,
    static_case_catalogs: Vec<StaticDomainCaseCatalogRecordV1>,
    static_case_signatures: Vec<StaticCaseSignatureRecordV1>,
    associated_surfaces: Vec<AssociatedSurfaceRecordV1>,
    module_execution_authority: ModuleExecutionAuthorityV1,
    static_callable_bodies: Vec<StaticCallableBodyRecordV1>,
    class_instantiations: ClassInstantiationRowsV1,
    deprecations: DeprecationTableWireV1,
});

impl<'a> From<&'a SemanticWorldV4> for SemanticWorldValidationView<'a> {
    fn from(world: &'a SemanticWorldV4) -> Self {
        Self {
            type_graph: &world.type_graph,
            structural: StructuralValidationAuthority::V2(&world.structural_contracts),
            enum_requirements: &world.enum_requirements,
            static_values: &world.static_values,
            static_definitions: &world.static_definitions,
            static_constants: &world.static_constants,
            module_static_bindings: &world.module_static_bindings,
            witness_plans: &world.witness_plans,
            derived_conformance_rules: &world.derived_conformance_rules,
            callable_signatures: &world.callable_signatures,
            callable_definitions: &world.callable_definitions,
            callable_analyses: CallableAnalysisValidationSet::V2(&world.callable_analyses),
            trait_surfaces: &world.trait_surfaces,
            dispatch_surfaces: &world.dispatch_surfaces,
            conditional_inherent_sets: &world.conditional_inherent_sets,
            conformance_heads: &world.conformance_heads,
            type_member_declarations: &world.type_member_declarations,
            associated_static_domains: &world.associated_static_domains,
            static_case_catalogs: &world.static_case_catalogs,
            static_case_signatures: &world.static_case_signatures,
            associated_surfaces: &world.associated_surfaces,
            static_callable_bodies: Some(&world.static_callable_bodies),
            upstream_callable_authority: None,
            external_callable_projects: None,
            upstream_structural_invocation_authority: None,
            #[cfg(test)]
            scan_callable_signatures: false,
            #[cfg(test)]
            scan_declaration_shells: false,
        }
    }
}

/// A case certificate names a match arm, while the enclosing expression's
/// status summarizes the joined result of every arm. DynamicBoundary keeps
/// that result runtime-checked without weakening the separately validated
/// arm/candidate proof. Other non-ready states cannot authorize a case site.
fn case_match_result_status_supports_proof(status: &CallableExpressionStatusV1) -> bool {
    matches!(status, CallableExpressionStatusV1::Ready | CallableExpressionStatusV1::DynamicBoundary { .. })
}

impl SemanticWorldV4 {
    fn uses_callable_declaration_contract_dependency(&self) -> bool {
        let has_contract_dependency = |dependencies: &[StaticSemanticDependencyV1]| {
            dependencies
                .iter()
                .any(|dependency| matches!(dependency, StaticSemanticDependencyV1::CallableDeclarationContract { .. }))
        };

        self.callable_analyses
            .iter()
            .any(|analysis| has_contract_dependency(&analysis.semantic_dependencies))
            || self
                .static_definitions
                .iter()
                .any(|definition| has_contract_dependency(&definition.canonical_program.dependencies))
            || self.static_constants.iter().any(|constant| has_contract_dependency(&constant.dependencies))
    }

    /// Compatibility fixture writer for a genuine minimal V17 world without
    /// post-V17 wire fields (`algebraic_static_capabilities`, `tuple_lanes`,
    /// `class_instantiations`).
    #[doc(hidden)]
    pub fn encode_legacy_v17_fixture(&self) -> Result<Vec<u8>, ArtifactError> {
        if self.static_values.uses_range() || self.type_graph.values.uses_range() {
            return Err(invalid("native Range requires semantic world schema V71"));
        }
        let mut out = BinaryWriter::new();
        out.legacy_pre_v58_world = true;
        out.legacy_v60_world = true;
        out.legacy_pre_v70_world = true;
        out.legacy_pre_v73_world = true;
        out.legacy_pre_v74_world = true;
        out.legacy_pre_v75_world = true;
        out.legacy_pre_v76_world = true;
        out.legacy_pre_v77_world = true;
        out.legacy_pre_v78_world = true;
        out.legacy_pre_v79_world = true;
        out.write_u32(SEMANTIC_WORLD_SCHEMA_V17);
        self.type_graph.write(&mut out)?;
        self.structural_contracts.write_legacy_pre_v21(&mut out)?;
        self.enum_requirements.write(&mut out)?;
        self.static_values.write_legacy_pre_v58(&mut out)?;
        self.static_definitions.write(&mut out)?;
        self.static_constants.write(&mut out)?;
        self.module_static_bindings.write(&mut out)?;
        self.witness_plans.write(&mut out)?;
        self.derived_conformance_rules.write(&mut out)?;
        self.callable_signatures.write(&mut out)?;
        self.callable_definitions.write(&mut out)?;
        self.callable_analyses.write(&mut out)?;
        self.trait_surfaces.write(&mut out)?;
        self.dispatch_surfaces.write(&mut out)?;
        self.conditional_inherent_sets.write(&mut out)?;
        self.conformance_heads.write(&mut out)?;
        self.constructor_initializations.write(&mut out)?;
        self.type_member_declarations.write(&mut out)?;
        self.associated_static_domains.write(&mut out)?;
        self.static_case_catalogs.write(&mut out)?;
        self.static_case_signatures.write(&mut out)?;
        self.associated_surfaces.write(&mut out)?;
        self.module_execution_authority.write(&mut out)?;
        self.static_callable_bodies.write(&mut out)?;
        Ok(out.into_vec())
    }

    /// Compatibility fixture writer for pre-V61 schemas that omits `tuple_lanes`
    /// when `schema < SEMANTIC_WORLD_SCHEMA_V58`.
    #[doc(hidden)]
    pub fn encode_for_legacy_schema_fixture(&self, schema: u32) -> Result<Vec<u8>, ArtifactError> {
        if schema < SEMANTIC_WORLD_SCHEMA_V72
            && self.callable_analyses.iter().any(|analysis| {
                analysis
                    .tuple_at
                    .0
                    .iter()
                    .any(|row| matches!(row.key, CallableTupleAtKeyV1::RangeModuleConstant { .. }))
            })
        {
            return Err(invalid("whole-constant Range keys require semantic world schema V72"));
        }
        if schema < SEMANTIC_WORLD_SCHEMA_V71 && (self.static_values.uses_range() || self.type_graph.values.uses_range()) {
            return Err(invalid("native Range requires semantic world schema V71"));
        }
        let mut out = BinaryWriter::new();
        out.tuple_fixture_schema = Some(schema);
        out.legacy_pre_v58_world = schema < SEMANTIC_WORLD_SCHEMA_V58;
        out.legacy_v60_world = schema <= SEMANTIC_WORLD_SCHEMA_V60;
        out.legacy_pre_v70_world = schema < SEMANTIC_WORLD_SCHEMA_V70;
        out.legacy_pre_v73_world = schema < SEMANTIC_WORLD_SCHEMA_V73;
        out.legacy_pre_v74_world = schema < SEMANTIC_WORLD_SCHEMA_V74;
        out.legacy_pre_v75_world = schema < SEMANTIC_WORLD_SCHEMA_V75;
        out.legacy_pre_v76_world = schema < SEMANTIC_WORLD_SCHEMA_V76;
        out.legacy_pre_v77_world = schema < SEMANTIC_WORLD_SCHEMA_V77;
        out.legacy_pre_v78_world = schema < SEMANTIC_WORLD_SCHEMA_V78;
        out.legacy_pre_v79_world = schema < SEMANTIC_WORLD_SCHEMA_V79;
        out.write_u32(schema);
        self.write(&mut out)?;
        Ok(out.into_vec())
    }

    /// Compatibility fixture writer for the previous world schema. Cannot
    /// silently discard any V61 authority.
    #[doc(hidden)]
    pub fn encode_v60_without_tuple_at(&self) -> Result<Vec<u8>, ArtifactError> {
        if self.static_values.uses_range() || self.type_graph.values.uses_range() {
            return Err(invalid("native Range requires semantic world schema V71"));
        }
        self.validate(&ValidationLimits::default())?;
        self.structural_contracts.validate_current_hierarchy_policy_coverage()?;
        self.structural_contracts.validate_current_algebraic_static_capability_coverage()?;
        let mut out = BinaryWriter::new();
        out.legacy_v60_world = true;
        out.legacy_pre_v70_world = true;
        out.legacy_pre_v73_world = true;
        out.legacy_pre_v74_world = true;
        out.legacy_pre_v75_world = true;
        out.legacy_pre_v76_world = true;
        out.legacy_pre_v77_world = true;
        out.legacy_pre_v78_world = true;
        out.legacy_pre_v79_world = true;
        out.write_u32(SEMANTIC_WORLD_SCHEMA_V60);
        self.write(&mut out)?;
        Ok(out.into_vec())
    }

    pub fn encode(&self) -> Result<Vec<u8>, ArtifactError> {
        self.validate(&ValidationLimits::default())?;
        let mut out = BinaryWriter::new();
        self.structural_contracts.validate_current_hierarchy_policy_coverage()?;
        self.structural_contracts.validate_current_algebraic_static_capability_coverage()?;
        out.write_u32(SEMANTIC_WORLD_SCHEMA_CURRENT);
        self.write(&mut out)?;
        Ok(out.into_vec())
    }

    /// Encodes the semantic world and inventories every stable project
    /// reference written anywhere in its canonical wire representation.
    pub fn encode_with_project_inventory(&self) -> Result<(Vec<u8>, std::collections::BTreeSet<StableProjectRef>), ArtifactError> {
        self.validate(&ValidationLimits::default())?;
        let mut out = BinaryWriter::collecting_project_refs();
        self.structural_contracts.validate_current_hierarchy_policy_coverage()?;
        self.structural_contracts.validate_current_algebraic_static_capability_coverage()?;
        out.write_u32(SEMANTIC_WORLD_SCHEMA_CURRENT);
        self.write(&mut out)?;
        Ok(out.into_vec_and_project_refs())
    }

    pub fn decode_with_allocation_budget(bytes: &[u8], limits: &ValidationLimits, transaction: &mut AllocationBudget) -> Result<Self, ArtifactError> {
        let section_limit = usize::try_from(limits.max_decoded_section_bytes).map_err(|_| allocation_error(AllocationError::Overflow))?;
        let mut section = transaction.child(section_limit);
        let world = {
            let mut input = Decode {
                reader: BinaryReader::new(bytes),
                limits: *limits,
                allocations: &mut section,
                items_left: limits.max_semantic_entries_per_family,
                depth: 0,
                semantic_world_schema: None,
            };
            let schema = input.reader.read_u32()?;
            if schema == SEMANTIC_WORLD_SCHEMA_V3 {
                return Err(ArtifactError::Validation(crate::ValidationError::IncompatibleWorld(
                    "unsupported semantic world schema: schema V3 is superseded by V4 for current-main authority".into(),
                )));
            }
            // Earlier schemas predate portable static callable bodies.
            if !semantic_world_schema_supported(schema) {
                return Err(invalid("unsupported semantic world schema"));
            }
            input.semantic_world_schema = Some(schema);
            let mut world = Self::read(&mut input)?;
            if schema < SEMANTIC_WORLD_SCHEMA_V71 && (world.static_values.uses_range() || world.type_graph.values.uses_range()) {
                return Err(invalid("native Range requires semantic world schema V71"));
            }
            if schema < SEMANTIC_WORLD_SCHEMA_V80
                && world.callable_analyses.iter().any(|analysis| {
                    analysis
                        .existential_coercions
                        .iter()
                        .any(|row| row.kind == CallableExistentialCoercionKindV1::Checked)
                })
            {
                return Err(invalid("checked existential coercions require semantic world schema V80"));
            }
            if schema < SEMANTIC_WORLD_SCHEMA_V62
                && world.callable_analyses.iter().any(|a| {
                    a.tuple_at
                        .0
                        .iter()
                        .any(|row| matches!(row.result, CallableTupleAtResultV1::RequiredResolved { .. }))
                })
            {
                return Err(invalid("mandatory Tuple at result requires semantic world schema V62"));
            }
            if schema < SEMANTIC_WORLD_SCHEMA_V64
                && world.callable_analyses.iter().any(|a| {
                    a.tuple_at
                        .0
                        .iter()
                        .any(|row| matches!(row.result, CallableTupleAtResultV1::RequiredSymbolic { .. }))
                })
            {
                return Err(invalid("mandatory symbolic Tuple at result requires semantic world schema V64"));
            }
            if schema < SEMANTIC_WORLD_SCHEMA_V66
                && world.callable_signatures.iter().any(|signature| {
                    matches!(&signature.raises, RaisesSpecV1::Known { types }
                    if types.iter().any(type_expr_uses_member))
                })
            {
                return Err(invalid("native type-member metadata requires semantic world schema V66"));
            }
            if schema < SEMANTIC_WORLD_SCHEMA_V39 && world.type_graph.uses_static_application_args() {
                return Err(invalid("general static application arguments require semantic world schema V39"));
            }
            if schema < SEMANTIC_WORLD_SCHEMA_V37
                && (world.static_values.uses_test_carrier()
                    || world.callable_analyses.iter().any(|analysis| {
                        analysis
                            .type_tests
                            .iter()
                            .any(|test| matches!(test.classification, CallableTypeTestClassificationV1::RuntimeCarrier { .. }))
                    }))
            {
                return Err(invalid("runtime-selected type-test carriers require semantic world schema V37"));
            }
            if schema < SEMANTIC_WORLD_SCHEMA_V32
                && world.callable_analyses.iter().any(|analysis| {
                    analysis
                        .associated_resolutions
                        .iter()
                        .any(|resolution| matches!(resolution.kind, CallableAssociatedResolutionKindV1::VariantSlotRead { .. }))
                })
            {
                return Err(invalid("variant slot reads require semantic world schema V32"));
            }
            if schema < SEMANTIC_WORLD_SCHEMA_V30
                && world.callable_analyses.iter().any(|analysis| {
                    analysis
                        .callable_reference_resolutions
                        .iter()
                        .any(|resolution| matches!(resolution.kind, CallableReferenceResolutionKindV1::UnboundFamily { .. }))
                })
            {
                return Err(invalid("unbound callable families require semantic world schema V30"));
            }
            if schema < SEMANTIC_WORLD_SCHEMA_V29 && (world.static_values.uses_selector_pattern() || world.type_graph.values.uses_selector_pattern()) {
                return Err(invalid("static selector pattern values require semantic world schema V29"));
            }
            if schema < SEMANTIC_WORLD_SCHEMA_V25 && (world.static_values.uses_bound_family() || world.type_graph.values.uses_bound_family()) {
                return Err(invalid("static bound families require semantic world schema V25"));
            }
            if schema < SEMANTIC_WORLD_SCHEMA_V56 && world.type_graph.uses_scoped_open_tuples() {
                return Err(invalid("scoped open Tuple terms require semantic world schema V56"));
            }
            if schema < SEMANTIC_WORLD_SCHEMA_V59 && world.type_graph.uses_open_kinded_lanes() {
                return Err(invalid("open kinded lane terms require semantic world schema V59"));
            }
            if schema < SEMANTIC_WORLD_SCHEMA_V79 && world.type_graph.uses_wildcard_selector_patterns() {
                return Err(invalid("wildcard selector patterns require semantic world schema V79"));
            }
            if schema < SEMANTIC_WORLD_SCHEMA_V55 && world.type_graph.uses_declared_rest_domains() {
                return Err(invalid("declared structural rest domains require semantic world schema V55"));
            }
            if schema < SEMANTIC_WORLD_SCHEMA_V54 && world.type_graph.uses_structural_rest_values() {
                return Err(invalid("structural rest value contracts require semantic world schema V54"));
            }
            if schema < SEMANTIC_WORLD_SCHEMA_V53 && world.type_graph.uses_exact_scoped_callables() {
                return Err(invalid("exact scoped callable modes require semantic world schema V53"));
            }
            if schema < SEMANTIC_WORLD_SCHEMA_V24 && world.type_graph.uses_selector_pattern_arguments() {
                return Err(invalid("selector-pattern type-member arguments require semantic world schema V24"));
            }
            if schema < SEMANTIC_WORLD_SCHEMA_V23
                && world.callable_definitions.iter().any(|definition| {
                    matches!(
                        definition.body_provenance,
                        CallableDefinitionBodyProvenanceV1::GeneratedDataComponentProjection { .. }
                    )
                })
            {
                return Err(invalid("generated data getter provenance requires semantic world schema V23"));
            }
            if schema < SEMANTIC_WORLD_SCHEMA_V20 && world.uses_callable_declaration_contract_dependency() {
                return Err(invalid("callable declaration-contract semantic dependencies require semantic world schema V20"));
            }
            if input.reader.has_remaining() {
                return Err(invalid("trailing semantic world bytes"));
            }
            if schema < SEMANTIC_WORLD_SCHEMA_V17 {
                world.structural_contracts.normalize_legacy_hierarchy_policy_rows(input.allocations)?;
            } else {
                world.structural_contracts.validate_current_hierarchy_policy_coverage()?;
            }
            if schema >= SEMANTIC_WORLD_SCHEMA_V21 {
                world.structural_contracts.validate_current_algebraic_static_capability_coverage()?;
            }
            // The tag decoders accept every variant regardless of schema, so
            // forms introduced in V14 are rejected here for older schemas.
            if schema < SEMANTIC_WORLD_SCHEMA_V14 && world.uses_existential_forms() {
                return Err(invalid("existential types and dispatch sites require semantic world schema V14"));
            }
            world
        };
        world.validate_with_allocation_budget(limits, &mut section)?;
        transaction.commit_child(section).map_err(allocation_error)?;
        Ok(world)
    }

    pub fn decode_with_budget(bytes: &[u8], limits: &ValidationLimits, remaining_budget: &mut u64) -> Result<Self, ArtifactError> {
        let available = usize::try_from(*remaining_budget).map_err(|_| allocation_error(AllocationError::Overflow))?;
        let mut transaction = AllocationBudget::new(available);
        let world = Self::decode_with_allocation_budget(bytes, limits, &mut transaction)?;
        *remaining_budget = u64::try_from(transaction.remaining()).map_err(|_| allocation_error(AllocationError::Overflow))?;
        Ok(world)
    }

    pub fn decode(bytes: &[u8], limits: &ValidationLimits) -> Result<Self, ArtifactError> {
        let mut budget = limits.max_decoded_section_bytes;
        Self::decode_with_budget(bytes, limits, &mut budget)
    }

    pub fn validate(&self, limits: &ValidationLimits) -> Result<(), ArtifactError> {
        let limit = usize::try_from(limits.max_decoded_section_bytes).map_err(|_| allocation_error(AllocationError::Overflow))?;
        let mut allocations = AllocationBudget::new(limit);
        self.validate_with_allocation_budget(limits, &mut allocations)
    }

    pub fn validate_with_allocation_budget(&self, limits: &ValidationLimits, transaction: &mut AllocationBudget) -> Result<(), ArtifactError> {
        self.validate_with_upstream_callable_authority(limits, transaction, None)
    }

    /// At semantic admission, resolve deferred behavioral references against
    /// authenticated dependency generations. Wire-only validation leaves them
    /// unresolved; it does not publish executable authority.
    pub fn validate_with_upstream_callable_authority(
        &self,
        limits: &ValidationLimits,
        transaction: &mut AllocationBudget,
        upstream: Option<UpstreamCallableAuthorityFn<'_>>,
    ) -> Result<(), ArtifactError> {
        self.validate_with_scoped_callable_authority(limits, transaction, None, upstream)
    }

    /// Like wire validation, but an explicit dependency project scope takes
    /// precedence over rows supplied by the candidate artifact.
    pub fn validate_with_scoped_callable_authority(
        &self,
        limits: &ValidationLimits,
        transaction: &mut AllocationBudget,
        external_projects: Option<&[StableProjectRef]>,
        upstream: Option<UpstreamCallableAuthorityFn<'_>>,
    ) -> Result<(), ArtifactError> {
        self.validate_with_scoped_invocation_authority(limits, transaction, external_projects, upstream, None)
    }

    /// Authenticate all invocation kinds against the admitted dependency prefix.
    /// With no prefix callbacks or explicit scope this is wire-only validation.
    pub fn validate_with_scoped_invocation_authority(
        &self,
        limits: &ValidationLimits,
        transaction: &mut AllocationBudget,
        external_projects: Option<&[StableProjectRef]>,
        upstream: Option<UpstreamCallableAuthorityFn<'_>>,
        upstream_structural: Option<UpstreamInvocationAuthorityFn<'_>>,
    ) -> Result<(), ArtifactError> {
        let section_limit = usize::try_from(limits.max_decoded_section_bytes).map_err(|_| allocation_error(AllocationError::Overflow))?;
        let mut allocations = transaction.child(section_limit);
        validate_module_execution_authority(&self.module_execution_authority, limits, &mut allocations)?;
        for analysis in &self.callable_analyses {
            let mut seen_phases = allocations.vector::<u32>(analysis.observed_import_phases.len()).map_err(allocation_error)?;
            for phase in &analysis.observed_import_phases {
                seen_phases.push(phase.binding);
            }
            seen_phases.sort_unstable();
            if seen_phases.windows(2).any(|pair| pair[0] == pair[1]) {
                return Err(invalid("duplicate binding in callable observed import phases"));
            }
        }
        let mut view = SemanticWorldValidationView::from(self);
        view.upstream_callable_authority = upstream;
        view.external_callable_projects = external_projects;
        view.upstream_structural_invocation_authority = upstream_structural;
        view.validate_inner(limits, &mut allocations)?;
        self.validate_class_instantiations(limits)?;
        if !self.deprecations.0.is_empty() && !self.deprecations.0.starts_with(b"TDEP\x01") {
            return Err(invalid("invalid deprecation table magic or version"));
        }
        transaction.commit_child(allocations).map_err(allocation_error)
    }

    /// Validates class-instantiation rows: canonical order, uniqueness, and
    /// that every row names a declaration with a hierarchy policy row.
    fn validate_class_instantiations(&self, limits: &ValidationLimits) -> Result<(), ArtifactError> {
        let Some(rows) = self.class_instantiations.rows() else {
            return Ok(());
        };
        if rows.len() > limits.max_semantic_entries_per_family {
            return Err(invalid("class instantiation row count exceeds the semantic entry limit"));
        }
        if rows.windows(2).any(|pair| pair[0].declaration >= pair[1].declaration) {
            return Err(invalid("class instantiation rows must be unique and sorted by declaration"));
        }
        let owners: std::collections::BTreeSet<_> = self.structural_contracts.hierarchy_edges.iter().map(|edge| &edge.declaration).collect();
        for row in rows {
            if !owners.contains(&row.declaration) {
                return Err(invalid("class instantiation row has no hierarchy policy row"));
            }
            if row.requirements.len() > limits.max_semantic_entries_per_family {
                return Err(invalid("class instantiation requirement count exceeds the semantic entry limit"));
            }
            if row.requirements.windows(2).any(|pair| pair[0] >= pair[1]) {
                return Err(invalid("class instantiation requirements must be unique and sorted"));
            }
        }
        Ok(())
    }

    /// Whether the world mentions an existential type or dispatches through an
    /// existential receiver; both forms exist only from schema V14.
    fn uses_existential_forms(&self) -> bool {
        self.type_graph
            .types
            .iter()
            .any(|entry| matches!(entry.form, crate::semantic::type_store::TypeV1::Existential { .. }))
            || self.callable_analyses.iter().any(|analysis| {
                analysis
                    .expressions
                    .iter()
                    .any(|expression| matches!(expression.trait_dispatch.as_deref(), Some(CallableTraitDispatchSiteV1::Existential { .. })))
                    || analysis.callable_reference_resolutions.iter().any(|resolution| {
                        let members = match &resolution.kind {
                            CallableReferenceResolutionKindV1::BoundFamily { members, .. }
                            | CallableReferenceResolutionKindV1::UnboundFamily { members, .. } => members,
                            CallableReferenceResolutionKindV1::Associated { .. } => return false,
                        };
                        members
                            .iter()
                            .any(|member| matches!(member.trait_dispatch.as_ref(), Some(CallableTraitDispatchSiteV1::Existential { .. })))
                    })
            })
    }

    pub fn to_v3_for_validation(&self) -> SemanticWorldV3 {
        let shells = self
            .structural_contracts
            .declaration_shells
            .iter()
            .map(|s| crate::semantic::aggregates::DeclarationShellV1 {
                declaration: s.declaration.clone(),
                self_type: s.self_type,
                parameters: s.parameters.clone(),
            })
            .collect();
        let mut ordered_hierarchy_edges = self.structural_contracts.hierarchy_edges.iter().collect::<Vec<_>>();
        ordered_hierarchy_edges.sort_by(|left, right| left.declaration.cmp(&right.declaration));
        let mut ordered_type_aliases = self.structural_contracts.type_aliases.iter().collect::<Vec<_>>();
        ordered_type_aliases.sort_by(|left, right| left.declaration.cmp(&right.declaration));
        let mut hierarchy_edges = ordered_hierarchy_edges.into_iter().peekable();
        let mut type_aliases = ordered_type_aliases.into_iter().peekable();
        let mut hierarchy = Vec::with_capacity(
            self.structural_contracts
                .hierarchy_edges
                .len()
                .saturating_add(self.structural_contracts.type_aliases.len()),
        );
        while hierarchy_edges.peek().is_some() || type_aliases.peek().is_some() {
            use std::cmp::Ordering;

            match (hierarchy_edges.peek(), type_aliases.peek()) {
                (Some(edge), Some(alias)) => match edge.declaration.cmp(&alias.declaration) {
                    Ordering::Less => {
                        let edge = hierarchy_edges.next().expect("peeked hierarchy edge");
                        hierarchy.push(crate::semantic::aggregates::HierarchyAndAliasV1 {
                            declaration: edge.declaration.clone(),
                            superclass: edge.superclass.clone(),
                            aliased_type: None,
                        });
                    }
                    Ordering::Equal => {
                        let edge = hierarchy_edges.next().expect("peeked hierarchy edge");
                        let alias = type_aliases.next().expect("peeked type alias");
                        hierarchy.push(crate::semantic::aggregates::HierarchyAndAliasV1 {
                            declaration: edge.declaration.clone(),
                            superclass: edge.superclass.clone(),
                            aliased_type: Some(alias.form),
                        });
                    }
                    Ordering::Greater => {
                        let alias = type_aliases.next().expect("peeked type alias");
                        hierarchy.push(crate::semantic::aggregates::HierarchyAndAliasV1 {
                            declaration: alias.declaration.clone(),
                            superclass: None,
                            aliased_type: Some(alias.form),
                        });
                    }
                },
                (Some(_), None) => {
                    let edge = hierarchy_edges.next().expect("peeked hierarchy edge");
                    hierarchy.push(crate::semantic::aggregates::HierarchyAndAliasV1 {
                        declaration: edge.declaration.clone(),
                        superclass: edge.superclass.clone(),
                        aliased_type: None,
                    });
                }
                (None, Some(_)) => {
                    let alias = type_aliases.next().expect("peeked type alias");
                    hierarchy.push(crate::semantic::aggregates::HierarchyAndAliasV1 {
                        declaration: alias.declaration.clone(),
                        superclass: None,
                        aliased_type: Some(alias.form),
                    });
                }
                (None, None) => break,
            }
        }
        let structural_contracts = StructuralPrimaryContractsV1 {
            declaration_shells: shells,
            hierarchy_and_aliases: hierarchy,
            generic_signatures: self.structural_contracts.generic_signatures.clone(),
            data_contracts: self.structural_contracts.data_contracts.clone(),
            enum_contracts: self.structural_contracts.enum_contracts.clone(),
            variant_contracts: self.structural_contracts.variant_contracts.clone(),
        };
        let callable_analyses = self.callable_analyses.iter().map(CallableAnalysisRecordV2::to_v1).collect();
        SemanticWorldV3 {
            type_graph: self.type_graph.clone(),
            structural_contracts,
            enum_requirements: self.enum_requirements.clone(),
            static_values: self.static_values.clone(),
            static_definitions: self.static_definitions.clone(),
            static_constants: self.static_constants.clone(),
            module_static_bindings: self.module_static_bindings.clone(),
            witness_plans: self.witness_plans.clone(),
            derived_conformance_rules: self.derived_conformance_rules.clone(),
            callable_signatures: self.callable_signatures.clone(),
            callable_definitions: self.callable_definitions.clone(),
            callable_analyses,
            trait_surfaces: self.trait_surfaces.clone(),
            dispatch_surfaces: self.dispatch_surfaces.clone(),
            conditional_inherent_sets: self.conditional_inherent_sets.clone(),
            conformance_heads: self.conformance_heads.clone(),
            constructor_initializations: self.constructor_initializations.clone(),
            type_member_declarations: self.type_member_declarations.clone(),
            associated_static_domains: self.associated_static_domains.clone(),
            static_case_catalogs: self.static_case_catalogs.clone(),
            static_case_signatures: self.static_case_signatures.clone(),
            associated_surfaces: self.associated_surfaces.clone(),
        }
    }
}

fn validate_module_execution_authority(
    authority: &ModuleExecutionAuthorityV1,
    limits: &ValidationLimits,
    allocations: &mut AllocationBudget,
) -> Result<(), ArtifactError> {
    if authority.import_phase_products.len() > limits.max_semantic_entries_per_family
        || authority.runtime_requirements.len() > limits.max_semantic_entries_per_family
    {
        return Err(invalid("module execution authority family limit exceeded"));
    }

    let mut seen_phase_modules = allocations
        .vector::<&StableModuleRef>(authority.import_phase_products.len())
        .map_err(allocation_error)?;
    for prod in &authority.import_phase_products {
        crate::semantic::operational::validate_module(&prod.module, limits)?;
        seen_phase_modules.push(&prod.module);
        if prod.bindings.len() > limits.max_semantic_entries_per_family {
            return Err(invalid("import phase bindings count exceeded"));
        }
        let mut seen_bindings = allocations.vector::<u32>(prod.bindings.len()).map_err(allocation_error)?;
        for binding in &prod.bindings {
            seen_bindings.push(binding.binding);
        }
        seen_bindings.sort_unstable();
        if seen_bindings.windows(2).any(|pair| pair[0] == pair[1]) {
            return Err(invalid("duplicate binding in module import phase product"));
        }
    }
    seen_phase_modules.sort_unstable();
    if seen_phase_modules.windows(2).any(|pair| pair[0] == pair[1]) {
        return Err(invalid("duplicate module in import phase products"));
    }

    let mut seen_reqs = allocations
        .vector::<&RuntimeDependencyRequirementV1>(authority.runtime_requirements.len())
        .map_err(allocation_error)?;
    for req in &authority.runtime_requirements {
        crate::semantic::operational::validate_module(&req.importer, limits)?;
        crate::semantic::operational::validate_module(&req.dependency, limits)?;
        if req.range.start > req.range.end {
            return Err(invalid("inverted source range in runtime dependency requirement"));
        }
        if req.provenance.consumer != req.importer {
            return Err(invalid("runtime requirement provenance consumer must match importer"));
        }
        if let Some(LinkedReadSpecV1::Module { module }) = &req.read_target {
            if module != &req.dependency {
                return Err(invalid("runtime requirement read target module mismatch"));
            }
        } else if let Some(LinkedReadSpecV1::Binding { symbol }) = &req.read_target {
            if symbol.module != req.dependency {
                return Err(invalid("runtime requirement read target symbol module mismatch"));
            }
        }
        let target_module = match &req.provenance.target {
            RuntimeRequirementTargetV1::Module { module } => module,
            RuntimeRequirementTargetV1::Binding { module, .. } => module,
        };
        if target_module != &req.dependency {
            return Err(invalid("runtime requirement provenance target module mismatch"));
        }
        let read_matches_target = match (&req.read_target, &req.provenance.target) {
            (None, _) => true,
            (Some(LinkedReadSpecV1::Module { module: read }), RuntimeRequirementTargetV1::Module { module: target }) => read == target,
            (Some(LinkedReadSpecV1::Binding { symbol }), RuntimeRequirementTargetV1::Binding { module, name }) => {
                &symbol.module == module && symbol.path.len() == 1 && symbol.path[0].as_ref() == name.as_ref()
            }
            _ => false,
        };
        if !read_matches_target {
            return Err(invalid("runtime requirement read target disagrees with provenance target"));
        }
        seen_reqs.push(req);
    }
    seen_reqs.sort_unstable_by(|left, right| left.obligation_key().cmp(&right.obligation_key()));
    if seen_reqs.windows(2).any(|pair| pair[0].obligation_key() == pair[1].obligation_key()) {
        return Err(invalid("duplicate runtime dependency requirement"));
    }
    Ok(())
}

fn compare_static_case_domain(left: &StaticCaseDomainV1, right: &StaticCaseDomainV1) -> std::cmp::Ordering {
    use StaticCaseDomainV1 as Domain;
    match (left, right) {
        (Domain::Nominal { declaration: left }, Domain::Nominal { declaration: right }) => left.cmp(right),
        (Domain::Nominal { .. }, Domain::Associated { .. }) => std::cmp::Ordering::Less,
        (Domain::Associated { .. }, Domain::Nominal { .. }) => std::cmp::Ordering::Greater,
        (Domain::Associated { declaration: left }, Domain::Associated { declaration: right }) => left.cmp(right),
    }
}

fn validate_static_value_domain(domain: &StaticValueDomainV1, graph: &TypeGraphV1) -> Result<(), ArtifactError> {
    match domain {
        StaticValueDomainV1::Kind { kind } if usize::try_from(kind.0).map_or(true, |index| index >= graph.kinds.len()) => {
            Err(invalid("static definition domain references an absent kind"))
        }
        StaticValueDomainV1::ValueType { ty } if usize::try_from(ty.0).map_or(true, |index| index >= graph.types.len()) => {
            Err(invalid("static definition domain references an absent type"))
        }
        StaticValueDomainV1::Kind { .. } | StaticValueDomainV1::ValueType { .. } => Ok(()),
    }
}

fn validate_static_definition_signature(
    signature: &StaticDefinitionSignatureV1,
    owner: &StableDeclarationRef,
    graph: &TypeGraphV1,
    limits: &ValidationLimits,
) -> Result<(), ArtifactError> {
    if signature.parameters.len() > limits.max_parameters {
        return Err(invalid("static definition parameter limit exceeded"));
    }
    validate_static_value_domain(&signature.result_domain, graph)?;
    let mut kinded_count = 0usize;
    for (index, parameter) in signature.parameters.iter().enumerate() {
        if usize::try_from(parameter.index).ok() != Some(index)
            || parameter.name.is_empty()
            || parameter.name.len() > limits.max_string_bytes
            || parameter.source.start > parameter.source.end
        {
            return Err(invalid("static definition parameter identity or source range is invalid"));
        }
        validate_static_value_domain(&parameter.domain, graph)?;
        if let Some(type_parameter) = parameter.type_parameter {
            if usize::try_from(type_parameter.0).map_or(true, |position| position >= graph.parameters.len())
                || !matches!(parameter.domain, StaticValueDomainV1::Kind { .. })
            {
                return Err(invalid("static definition parameter references an invalid kinded parameter"));
            }
            if signature
                .generic_signature
                .as_ref()
                .is_none_or(|generic| generic.parameters.get(kinded_count) != Some(&type_parameter))
            {
                return Err(invalid("static definition generic signature parameter order disagrees with its signature"));
            }
            kinded_count += 1;
        }
    }
    if let Some(signature) = &signature.generic_signature {
        crate::semantic::aggregates::validate_signature(signature, limits)?;
        if !matches!(&signature.owner, crate::semantic::type_store::ParameterOwnerV1::Declaration { owner: o } if o == owner)
            || signature.parameters.len() != kinded_count
            || signature
                .parameter_kinds
                .iter()
                .any(|kind| usize::try_from(kind.0).map_or(true, |index| index >= graph.kinds.len()))
        {
            return Err(invalid("static definition generic signature disagrees with its kinded parameters"));
        }
    } else if kinded_count != 0 {
        return Err(invalid("kinded static definition parameters lack a generic signature"));
    }
    Ok(())
}

fn validate_callable_tuple_at(
    world: &SemanticWorldValidationView<'_>,
    analysis: CallableAnalysisValidationView<'_>,
    limits: &ValidationLimits,
) -> Result<(), ArtifactError> {
    use crate::semantic::type_store::{KindV1, ProjectionSubjectV1, TypeMemberArgumentV1, TypeV1};
    use CallableTupleAtKeyV1 as K;
    use CallableTupleAtResultV1 as R;
    use CallableTupleOperationV1 as O;
    if analysis.tuple_at.len() > limits.max_semantic_entries_per_family || analysis.tuple_at.windows(2).any(|pair| pair[0].expression >= pair[1].expression) {
        return Err(invalid("Tuple at rows are not strictly sorted"));
    }
    let graph = world.type_graph;
    let ty = |id: ArtifactTypeId| graph.types.get(id.0 as usize).map(|entry| &entry.form);
    let proper = |id: ArtifactTypeId| {
        graph
            .types
            .get(id.0 as usize)
            .is_some_and(|entry| matches!(graph.kinds.get(entry.kind.0 as usize), Some(KindV1::Type)))
    };
    let canonical = |declaration: &StableDeclarationRef, module_path: &[&str], name: &str| {
        matches!(&declaration.module.project, StableProjectRef::Builtin { namespace, version }
            if namespace.as_ref() == telos_common::identity::BUILTIN_UNIVERSE.namespace
                && version.as_ref() == telos_common::identity::BUILTIN_UNIVERSE.version)
            && declaration.module.path.iter().map(AsRef::as_ref).eq(module_path.iter().copied())
            && declaration.path.iter().map(AsRef::as_ref).eq([name])
    };
    let nominal = |id, module_path: &[&str], name| matches!(ty(id), Some(TypeV1::Nominal { declaration }) if canonical(declaration, module_path, name));
    let selected = |callable: &StableCallableRef, module_path: &[&str], name, selector: &str| {
        matches!(&callable.owner, StableCallableOwnerRef::Declaration(declaration) if canonical(declaration, module_path, name))
            && callable.side == StableDispatchSide::Instance
            && callable.selector.as_ref() == selector
    };
    let exact = |term| match ty(term) {
        Some(TypeV1::Exact { value }) => match graph.values.values.get(value.0 as usize) {
            Some(StaticValueV1::Int { decimal }) => Some(decimal.as_str()),
            _ => None,
        },
        _ => None,
    };
    let checked = |ordinal: u32| -> Result<&CallableExpressionRowV1, ArtifactError> {
        let row = analysis
            .expressions
            .get(ordinal as usize)
            .ok_or_else(|| invalid("Tuple at references absent expression"))?;
        if row.ordinal != ordinal
            || !matches!(row.status, CallableExpressionStatusV1::Ready)
            || !matches!(row.causal_invalidity, CallableCausalInvalidityV1::Clean)
        {
            return Err(invalid("Tuple at expression is not ready and clean"));
        }
        Ok(row)
    };
    let known_type = |row: &CallableExpressionRowV1| match &row.knowledge {
        TypeKnowledgeV1::Known { ty, .. } => Some(*ty),
        _ => None,
    };
    // Source module bindings own their body-local slots. Imported/seeded
    // bindings are aliases. Both prove a constant read only through the
    // exact checked ordinal and canonical symbol, never name lookup.
    let exact_constant_binding = |ordinal: Option<u32>, symbol: &StaticConstantSymbolV1| {
        let Some(ordinal) = ordinal else { return false };
        let Some(binding) = analysis.bindings.get(ordinal as usize).filter(|row| row.ordinal == ordinal && !row.mutable) else {
            return false;
        };
        match &binding.authority {
            CallableBindingAuthorityV1::ModuleValue { module, name, .. } => module == &symbol.module && name == symbol.name.as_ref(),
            CallableBindingAuthorityV1::BodyLocalSource {
                site_owner: CallableAnalysisSourceOwnerV1::Module { module },
                ..
            } if module == &symbol.module => world
                .module_static_bindings
                .binary_search_by(|index| index.module.cmp(&symbol.module))
                .ok()
                .and_then(|i| {
                    let index = &world.module_static_bindings[i];
                    index
                        .bindings
                        .binary_search_by(|row| (&row.symbol.module, &row.symbol.name).cmp(&(&symbol.module, &symbol.name)))
                        .ok()
                        .map(|j| &index.bindings[j])
                })
                .is_some_and(|fact| {
                    fact.source_body == *analysis.callable
                        && fact.source_binding_ordinal == ordinal
                        && matches!(fact.phase, ModuleStaticBindingPhaseV1::StaticConstant)
                }),
            _ => false,
        }
    };
    for row in analysis.tuple_at {
        let call = checked(row.expression)?;
        let receiver = checked(row.receiver_expression)?;
        let key = checked(row.key_expression)?;
        let child =
            |operand: &CallableExpressionRowV1| operand.range.start >= call.range.start && operand.range.end <= call.range.end && operand.range != call.range;
        let (selector, key_module, key_name, is_subscript, is_raising) = match row.operation {
            O::SafeIntegerLookup => ("at(_)", &["int"][..], "Int", false, false),
            O::SafeSymbolLookup => ("get(_)", &["symbol"][..], "Symbol", false, false),
            O::RaisingIntegerLookup => ("[_]", &["int"][..], "Int", true, true),
            O::RaisingSymbolLookup => ("[_]", &["symbol"][..], "Symbol", true, true),
            O::RangeSlice => ("[_]", &["collection", "range"][..], "Range", true, false),
        };
        let key_family_matches = match row.operation {
            O::SafeIntegerLookup | O::RaisingIntegerLookup => matches!(
                row.key,
                K::Literal { .. }
                    | K::SignedLiteral { .. }
                    | K::StaticTerm { .. }
                    | K::ModuleConstant { .. }
                    | K::Dependent { .. }
                    | K::Runtime
                    | K::UnavailableStatic
            ),
            O::SafeSymbolLookup | O::RaisingSymbolLookup => matches!(
                row.key,
                K::SymbolLiteral { .. } | K::SymbolModuleConstant { .. } | K::SymbolRuntime | K::SymbolUnavailableStatic
            ),
            O::RangeSlice => matches!(
                row.key,
                K::RangeExact { .. } | K::RangeModuleConstant { .. } | K::RangeRuntime | K::RangeUnavailableStatic
            ),
        };
        let callable_matches = if is_subscript {
            matches!(&row.callable.owner, StableCallableOwnerRef::Declaration(declaration) if canonical(declaration, &["tuple"], "Tuple"))
                && row.callable.side == StableDispatchSide::Instance
                && (row.callable.selector.as_ref() == "[_]"
                    || row
                        .callable
                        .selector
                        .as_ref()
                        .strip_prefix("[_]\u{1f}")
                        .is_some_and(|rest| !rest.is_empty() && rest.bytes().all(|b| b.is_ascii_digit())))
        } else {
            selected(&row.callable, &["tuple"], "Tuple", selector)
        };
        let abi_matches = if is_subscript {
            row.option_origin.is_none()
        } else {
            row.option_origin.is_some_and(|origin| nominal(origin, &["option"], "Option"))
        };
        if row.expression == row.receiver_expression
            || row.expression == row.key_expression
            || row.receiver_expression == row.key_expression
            || !child(receiver)
            || !child(key)
            || receiver.range.end > key.range.start
            || known_type(receiver) != Some(row.receiver)
            || !proper(row.receiver)
            || !callable_matches
            || call.callable.as_ref() != Some(&row.callable)
            || call
                .call_specialization
                .as_ref()
                .is_some_and(|specialization| specialization.callable != row.callable)
            || row.declaration_revision == Fingerprint128::ZERO
            || !abi_matches
            || !known_type(key).is_some_and(|id| nominal(id, key_module, key_name))
            || !key_family_matches
        {
            return Err(invalid("Tuple lookup site, operands, operation, or selected arm disagree"));
        }
        let term = match &row.key {
            K::Literal { term } => {
                if exact(*term).is_none() || key.binding_read.is_some() || key.callable.is_some() {
                    return Err(invalid("Tuple at literal key is not an exact integer literal fact"));
                }
                Some(*term)
            }
            K::SignedLiteral { term, callable } => {
                if exact(*term).is_none()
                    || key.callable.as_ref() != Some(callable)
                    || !(selected(callable, &["number"], "Number", "+") || selected(callable, &["number"], "Number", "-"))
                    || key.binding_read.is_some()
                {
                    return Err(invalid("Tuple at signed literal key has no canonical selected unary operation"));
                }
                Some(*term)
            }
            K::StaticTerm { term } => {
                if exact(*term).is_none() || !matches!(key.denotation, Some(SemanticDenotationV1::StaticTerm { term: source }) if source == *term) {
                    return Err(invalid("Tuple at exact static term differs from checked denotation"));
                }
                Some(*term)
            }
            K::ModuleConstant { term, symbol } => {
                let Some(decimal) = exact(*term) else {
                    return Err(invalid("Tuple at module constant is not exact Int"));
                };
                if !exact_constant_binding(key.binding_read, symbol)
                    || !analysis
                        .semantic_dependencies
                        .iter()
                        .any(|dependency| matches!(dependency, StaticSemanticDependencyV1::StaticConstant { symbol: selected } if selected == symbol))
                {
                    return Err(invalid("Tuple at constant key lacks selected storage and dependency"));
                }
                if let Some(constant) = world.static_constants.iter().find(|constant| constant.symbol == *symbol) {
                    let StaticConstantOutcomeV1::Reduced { value } = constant.outcome;
                    if !matches!(world.static_values.values.get(value.0 as usize), Some(StaticValueV1::Int { decimal: actual }) if actual == decimal) {
                        return Err(invalid("Tuple at constant key differs from reduced owner value"));
                    }
                }
                Some(*term)
            }
            K::Dependent { term } => {
                let classifier = match ty(*term) {
                    Some(TypeV1::Parameter { parameter }) => graph.parameters.get(parameter.0 as usize).and_then(|p| p.value_classifier),
                    _ => None,
                };
                if !classifier.is_some_and(|id| nominal(id, &["int"], "Int"))
                    || !matches!(key.denotation, Some(SemanticDenotationV1::TypeForm { ty }) | Some(SemanticDenotationV1::StaticTerm { term: ty }) if ty == *term)
                {
                    return Err(invalid("Tuple at dependent key is not the checked Int parameter"));
                }
                Some(*term)
            }
            K::SymbolLiteral { value } => {
                if value.is_empty() || key.binding_read.is_some() || key.callable.is_some() {
                    return Err(invalid("Tuple get literal key is not an exact Symbol literal fact"));
                }
                None
            }
            K::SymbolModuleConstant { value, symbol } => {
                if value.is_empty() {
                    return Err(invalid("Tuple get module constant has empty Symbol spelling"));
                }
                if !exact_constant_binding(key.binding_read, symbol)
                    || !analysis
                        .semantic_dependencies
                        .iter()
                        .any(|dependency| matches!(dependency, StaticSemanticDependencyV1::StaticConstant { symbol: selected } if selected == symbol))
                {
                    return Err(invalid("Tuple get constant key lacks selected storage and dependency"));
                }
                if let Some(constant) = world.static_constants.iter().find(|constant| constant.symbol == *symbol) {
                    let StaticConstantOutcomeV1::Reduced { value: static_value } = constant.outcome;
                    let Some(StaticValueV1::Symbol { id }) = world.static_values.values.get(static_value.0 as usize) else {
                        return Err(invalid("Tuple get constant key is not a reduced Symbol"));
                    };
                    if world.static_values.symbols.get(id.0 as usize).map(String::as_str) != Some(value.as_str()) {
                        return Err(invalid("Tuple get constant key differs from reduced owner value"));
                    }
                }
                None
            }
            K::RangeModuleConstant {
                symbol,
                lower,
                upper,
                inclusive,
                lower_term,
                upper_term,
            } => {
                if (*inclusive && upper.is_none())
                    || key.callable.is_some()
                    || !exact_constant_binding(key.binding_read, symbol)
                    || !analysis
                        .semantic_dependencies
                        .iter()
                        .any(|dependency| matches!(dependency, StaticSemanticDependencyV1::StaticConstant { symbol: selected } if selected == symbol))
                {
                    return Err(invalid("whole-constant Range key lacks selected storage and dependency"));
                }
                let agrees = |bound: &Option<StaticRangeBoundV1>, term: Option<ArtifactTypeId>| -> Result<bool, ArtifactError> {
                    Ok(match (bound, term) {
                        (None, None) => true,
                        (Some(StaticRangeBoundV1::Int { decimal }), Some(term)) => {
                            if decimal.len() > limits.max_string_bytes {
                                return Err(invalid("whole-constant Range endpoint exceeds text limit"));
                            }
                            crate::semantic::static_value::validate_decimal(decimal)?;
                            exact(term) == Some(decimal.as_str())
                        }
                        (Some(StaticRangeBoundV1::Float { bits }), Some(term)) => {
                            telos_type_meta::range_value::integral_float_coordinate(*bits).is_some_and(|value| exact(term) == Some(value.to_string().as_str()))
                        }
                        _ => false,
                    })
                };
                if !agrees(lower, *lower_term)? || !agrees(upper, *upper_term)? {
                    return Err(invalid("whole-constant Range key coordinates disagree with payload"));
                }
                if let Some(constant) = world.static_constants.iter().find(|constant| constant.symbol == *symbol) {
                    let StaticConstantOutcomeV1::Reduced { value } = constant.outcome;
                    if !matches!(world.static_values.values.get(value.0 as usize),
                        Some(StaticValueV1::Range { lower: actual_lower, upper: actual_upper, inclusive: actual_inclusive })
                            if actual_lower == lower && actual_upper == upper && actual_inclusive == inclusive)
                    {
                        return Err(invalid("whole-constant Range key differs from reduced owner value"));
                    }
                }
                None
            }
            K::RangeExact { lower, upper, inclusive } => {
                if (*inclusive && upper.is_none()) || key.binding_read.is_some() || key.callable.is_some() {
                    return Err(invalid("Tuple range slice exact key has invalid range shape"));
                }
                let validate_endpoint = |endpoint: &CallableTupleRangeEndpointV1| -> Result<Vec<(u64, u64)>, ArtifactError> {
                    use CallableTupleRangeEndpointV1 as E;
                    let (term, expected_callable, expected_symbol) = match endpoint {
                        E::Literal { term } => (*term, None, None),
                        E::SignedLiteral { term, callable } => {
                            if !(selected(callable, &["number"], "Number", "+") || selected(callable, &["number"], "Number", "-")) {
                                return Err(invalid("Tuple range slice signed endpoint has no canonical unary operation"));
                            }
                            (*term, Some(callable), None)
                        }
                        E::ModuleConstant { term, symbol } => {
                            let Some(decimal) = exact(*term) else {
                                return Err(invalid("Tuple range slice module constant endpoint is not exact Int"));
                            };
                            if !analysis
                                .semantic_dependencies
                                .iter()
                                .any(|dependency| matches!(dependency, StaticSemanticDependencyV1::StaticConstant { symbol: selected } if selected == symbol))
                            {
                                return Err(invalid("Tuple range slice constant endpoint lacks dependency"));
                            }
                            if let Some(constant) = world.static_constants.iter().find(|constant| constant.symbol == *symbol) {
                                let StaticConstantOutcomeV1::Reduced { value } = constant.outcome;
                                if !matches!(world.static_values.values.get(value.0 as usize), Some(StaticValueV1::Int { decimal: actual }) if actual == decimal)
                                {
                                    return Err(invalid("Tuple range slice constant endpoint differs from reduced owner value"));
                                }
                            }
                            (*term, None, Some(symbol))
                        }
                    };
                    if exact(term).is_none() {
                        return Err(invalid("Tuple range slice endpoint is not an exact Int"));
                    }
                    let mut spans = Vec::new();
                    for candidate in analysis.expressions {
                        if candidate.ordinal == key.ordinal
                            || !matches!(candidate.status, CallableExpressionStatusV1::Ready)
                            || !matches!(candidate.causal_invalidity, CallableCausalInvalidityV1::Clean)
                            || candidate.range.start < key.range.start
                            || candidate.range.end > key.range.end
                            || candidate.range == key.range
                            || !known_type(candidate).is_some_and(|id| nominal(id, &["int"], "Int"))
                        {
                            continue;
                        }
                        let matches_origin = match (expected_callable, expected_symbol) {
                            (Some(callable), None) => candidate.callable.as_ref() == Some(callable) && candidate.binding_read.is_none(),
                            (None, Some(symbol)) => exact_constant_binding(candidate.binding_read, symbol),
                            (None, None) => candidate.binding_read.is_none() && candidate.callable.is_none(),
                            _ => false,
                        };
                        if matches_origin {
                            spans.push((candidate.range.start, candidate.range.end));
                        }
                    }
                    if spans.is_empty() {
                        return Err(invalid("Tuple range slice endpoint has no matching checked child expression"));
                    }
                    Ok(spans)
                };
                let lower_spans = lower.as_ref().map(validate_endpoint).transpose()?;
                let upper_spans = upper.as_ref().map(validate_endpoint).transpose()?;
                if let (Some(lowers), Some(uppers)) = (lower_spans.as_ref(), upper_spans.as_ref()) {
                    if !lowers.iter().any(|(_, l_end)| uppers.iter().any(|(u_start, _)| *l_end < *u_start)) {
                        return Err(invalid("Tuple range slice lower and upper child spans are not ordered"));
                    }
                }
                None
            }
            K::Runtime | K::UnavailableStatic | K::SymbolRuntime | K::SymbolUnavailableStatic | K::RangeRuntime | K::RangeUnavailableStatic => None,
        };
        let result_matches = |payload, result| {
            if !proper(payload) || !proper(result) {
                return false;
            }
            if let Some(option_origin) = row.option_origin {
                matches!(ty(result), Some(TypeV1::Applied { origin, arguments })
                    if *origin == option_origin && arguments.as_slice() == [StaticArgumentV1::Term { term: payload }])
            } else {
                payload == result
            }
        };
        let presence_valid = |payload, presence: &CallableTupleAtPresenceV1, slot: &Option<CallableTupleAtSlotV1>| {
            (matches!(presence, CallableTupleAtPresenceV1::Guaranteed) || slot.is_none())
                && (!is_raising || !matches!(presence, CallableTupleAtPresenceV1::Impossible))
                && (!matches!(presence, CallableTupleAtPresenceV1::Impossible) || matches!(ty(payload), Some(TypeV1::Never)))
        };
        match (&row.key, &row.result) {
            (K::Runtime | K::UnavailableStatic | K::SymbolRuntime | K::SymbolUnavailableStatic, R::Absent) => {}
            (K::RangeRuntime | K::RangeUnavailableStatic, R::Absent | R::Uninhabited) => {}
            (K::RangeExact { .. } | K::RangeModuleConstant { .. }, R::Uninhabited) => {}
            (K::RangeExact { .. } | K::RangeModuleConstant { .. }, R::Slice { result }) if proper(*result) => {}
            (K::RangeExact { .. } | K::RangeModuleConstant { .. }, R::RequiredSlice { result }) if proper(*result) && known_type(call) == Some(*result) => {}
            (
                K::Literal { .. }
                | K::SignedLiteral { .. }
                | K::StaticTerm { .. }
                | K::ModuleConstant { .. }
                | K::SymbolLiteral { .. }
                | K::SymbolModuleConstant { .. },
                R::Uninhabited,
            ) => {}
            (
                K::Literal { .. }
                | K::SignedLiteral { .. }
                | K::StaticTerm { .. }
                | K::ModuleConstant { .. }
                | K::SymbolLiteral { .. }
                | K::SymbolModuleConstant { .. },
                R::Resolved {
                    payload,
                    result,
                    presence,
                    slot,
                },
            ) if result_matches(*payload, *result) && presence_valid(*payload, presence, slot) => {}
            (
                K::Literal { .. } | K::SignedLiteral { .. } | K::ModuleConstant { .. } | K::SymbolLiteral { .. } | K::SymbolModuleConstant { .. },
                R::RequiredResolved {
                    payload,
                    result,
                    presence,
                    slot,
                },
            ) if result_matches(*payload, *result) && known_type(call) == Some(*result) && presence_valid(*payload, presence, slot) => {}
            (_, R::Symbolic { payload, result } | R::RequiredSymbolic { payload, result }) if term.is_some() && result_matches(*payload, *result) => {
                if matches!(row.result, R::RequiredSymbolic { .. })
                    && (!matches!(
                        row.key,
                        K::Literal { .. } | K::SignedLiteral { .. } | K::ModuleConstant { .. } | K::Dependent { .. }
                    ) || known_type(call) != Some(*result))
                {
                    return Err(invalid("mandatory symbolic Tuple at result lacks checked key or publication"));
                }
                let Some(TypeV1::TypeMemberProjection { projection }) = ty(*payload) else {
                    return Err(invalid("Tuple at symbolic result is not a type-member projection"));
                };
                if projection.subject != (ProjectionSubjectV1::Type { ty: row.receiver })
                    || projection.selector != TypeMemberSelectorV1::Subscript
                    || projection.arguments.as_slice() != [TypeMemberArgumentV1::Type { ty: term.unwrap() }]
                    || projection.viewer.is_some()
                    || !projection
                        .source
                        .as_ref()
                        .is_some_and(|source| canonical(&source.owner, &["tuple"], "Tuple") && source.selector.as_ref() == "[]")
                {
                    return Err(invalid("Tuple at symbolic projection disagrees with checked receiver or key"));
                }
            }
            _ => return Err(invalid("Tuple at result classification or Option payload is invalid")),
        }
    }
    Ok(())
}

fn validate_callable_checked_pack_arguments(analysis: CallableAnalysisValidationView<'_>, limits: &ValidationLimits) -> Result<(), ArtifactError> {
    use CallableCheckedPackContributionKindV1 as K;
    let rows = analysis.checked_pack_arguments;
    if rows.len() > limits.max_semantic_entries_per_family || rows.windows(2).any(|pair| pair[0].expression >= pair[1].expression) {
        return Err(invalid("checked pack obligations are not canonical"));
    }
    let checked = |ordinal: u32| -> Result<&CallableExpressionRowV1, ArtifactError> {
        let expression = analysis
            .expressions
            .get(ordinal as usize)
            .ok_or_else(|| invalid("checked pack obligation references absent expression"))?;
        if expression.ordinal != ordinal
            || !matches!(expression.status, CallableExpressionStatusV1::Ready)
            || !matches!(expression.causal_invalidity, CallableCausalInvalidityV1::Clean)
            || !matches!(expression.knowledge, TypeKnowledgeV1::Known { .. })
        {
            return Err(invalid("checked pack obligation expression is not ready, clean and typed"));
        }
        Ok(expression)
    };
    for row in rows {
        let call = checked(row.expression)?;
        if call.callable.as_ref() != Some(&row.target)
            || !matches!(&call.call_specialization, Some(spec) if spec.callable == row.target && spec.bindings.len() == 1 && spec.conformances.is_empty())
            || !matches!(&row.target.owner, StableCallableOwnerRef::Declaration(owner) if owner.is_module_behavior())
            || row.contributions.len() > limits.max_semantic_entries_per_family
        {
            return Err(invalid("checked pack call specialization disagrees"));
        }
        let mut previous_end = call.range.start;
        let mut labels = std::collections::BTreeSet::new();
        let mut expansion = false;
        for slot in &row.contributions {
            let producer = checked(slot.producer)?;
            if slot.producer == row.expression
                || producer.range.start < previous_end
                || producer.range.start >= producer.range.end
                || producer.range.end > call.range.end
                || producer.range == call.range
            {
                return Err(invalid("checked pack contribution order or containment disagrees"));
            }
            previous_end = producer.range.end;
            use CallableCheckedPackLiteralV1 as L;
            use CallableCheckedPackProducerProofV1 as P;
            match &slot.proof.0 {
                Some(P::Literal { literal }) => {
                    if producer.binding_read.is_some()
                        || producer.callable.is_some()
                        || producer.denotation.is_some()
                        || !matches!(
                            producer.knowledge,
                            TypeKnowledgeV1::Known {
                                status: EvidenceStatusV1::Established,
                                origin: EvidenceOriginV1::Syntax,
                                ..
                            }
                        )
                    {
                        return Err(invalid("detached checked literal producer"));
                    }
                    let valid = match literal {
                        L::Int { decimal } => {
                            !decimal.is_empty()
                                && decimal.len() <= limits.max_string_bytes
                                && decimal.bytes().all(|b| b.is_ascii_digit())
                                && (decimal.len() == 1 || !decimal.starts_with('0'))
                        }
                        L::Char { scalar } => char::from_u32(*scalar).is_some(),
                        L::String { text } | L::Symbol { text } => text.len() <= limits.max_string_bytes,
                        _ => true,
                    };
                    if !valid {
                        return Err(invalid("noncanonical checked literal payload"));
                    }
                }
                Some(P::LocalAlias { initializer }) => {
                    let init = checked(*initializer)?;
                    let binding = producer.binding_read.and_then(|id| analysis.bindings.get(id as usize));
                    let source = init.binding_read.and_then(|id| analysis.bindings.get(id as usize));
                    let (Some(binding), Some(source)) = (binding, source) else {
                        return Err(invalid("checked pack alias lacks binding identity"));
                    };
                    let TypeKnowledgeV1::Known { ty, .. } = producer.knowledge else {
                        unreachable!("checked knowledge");
                    };
                    if binding.mutable
                        || binding.parameter.is_some()
                        || binding.version != 0
                        || !matches!(binding.authority, CallableBindingAuthorityV1::BodyLocalSource { .. })
                        || !matches!(binding.initialization, CallableInitializationStateV1::DefinitelyInitialized)
                        || !matches!(binding.causal_invalidity, CallableCausalInvalidityV1::Clean)
                        || source.mutable
                        || source.parameter.as_ref().is_none_or(|p| p.callable != *analysis.callable)
                        || source.ordinal == binding.ordinal
                        || binding.range.end > init.range.start
                        || init.range.end > producer.range.start
                        || !matches!(init.knowledge, TypeKnowledgeV1::Known { ty: actual, .. } if actual == ty)
                        || !matches!(binding.current, TypeKnowledgeV1::Known { ty: actual, .. } if actual == ty)
                        || source.contract.as_ref().is_none_or(|contract| contract.ty != ty)
                    {
                        return Err(invalid("invalid checked pack local alias"));
                    }
                }
                Some(P::Projection { root, steps }) => {
                    if steps.is_empty()
                        || steps.len() > 16
                        || steps.last().map(|step| step.expression) != Some(slot.producer)
                        || checked(*root)?.binding_read.is_none()
                    {
                        return Err(invalid("invalid checked pack projection chain"));
                    }
                    let mut inner = checked(*root)?;
                    for step in steps {
                        let outer = checked(step.expression)?;
                        if inner.range == outer.range || inner.range.start < outer.range.start || inner.range.end > outer.range.end || outer.callable.is_none()
                        {
                            return Err(invalid("detached checked pack projection receiver"));
                        }
                        if matches!(step.kind, CallableCheckedPackProjectionKindV1::RangeSlice)
                            && !analysis.tuple_at.iter().any(|row| {
                                row.expression == step.expression
                                    && row.receiver_expression == inner.ordinal
                                    && row.operation == CallableTupleOperationV1::RangeSlice
                            })
                        {
                            return Err(invalid("checked pack Range slice observation absent"));
                        }
                        inner = outer;
                    }
                }
                None => {}
            }
            match &slot.kind {
                K::Labeled { label } if label.is_empty() || label.len() > limits.max_string_bytes || !labels.insert(label.as_ref()) => {
                    return Err(invalid("checked pack label is invalid or duplicated"));
                }
                K::ExpandPositionals | K::ExpandLabels | K::ExpandComplete => expansion = true,
                _ => {}
            }
        }
        if !expansion {
            return Err(invalid("checked pack obligation has no expansion"));
        }
    }
    Ok(())
}

fn validate_callable_actual_scalar_arguments(
    world: &SemanticWorldValidationView<'_>,
    analysis: CallableAnalysisValidationView<'_>,
    limits: &ValidationLimits,
) -> Result<(), ArtifactError> {
    use crate::semantic::type_store::KindV1;
    let rows = analysis.actual_scalar_arguments;
    if rows.len() > limits.max_semantic_entries_per_family || rows.windows(2).any(|pair| pair[0].expression >= pair[1].expression) {
        return Err(invalid("actual scalar argument rows are not canonical"));
    }
    let checked = |ordinal: u32| -> Result<&CallableExpressionRowV1, ArtifactError> {
        let row = analysis
            .expressions
            .get(ordinal as usize)
            .ok_or_else(|| invalid("actual scalar argument references absent expression"))?;
        if row.ordinal != ordinal
            || !matches!(row.status, CallableExpressionStatusV1::Ready)
            || !matches!(row.causal_invalidity, CallableCausalInvalidityV1::Clean)
        {
            return Err(invalid("actual scalar argument expression is not ready and clean"));
        }
        Ok(row)
    };
    for row in rows {
        let call = checked(row.expression)?;
        if call.callable.as_ref() != Some(&row.target) || row.contributions.len() > limits.max_semantic_entries_per_family {
            return Err(invalid("actual scalar argument call target or census disagrees"));
        }
        let mut previous_end = call.range.start;
        let mut saw_label = false;
        let mut labels = std::collections::BTreeSet::new();
        for slot in &row.contributions {
            let producer = checked(slot.producer)?;
            // Nonempty disjoint source intervals also exclude duplicate producers.
            if slot.producer == row.expression
                || producer.range.start < previous_end
                || producer.range.start >= producer.range.end
                || producer.range.end > call.range.end
                || producer.range == call.range
            {
                return Err(invalid("actual scalar argument producer order or containment disagrees"));
            }
            previous_end = producer.range.end;
            if let Some(label) = &slot.label {
                saw_label = true;
                if label.is_empty() || label.len() > limits.max_string_bytes || !labels.insert(label.as_ref()) {
                    return Err(invalid("actual scalar argument label is invalid or duplicated"));
                }
            } else if saw_label {
                return Err(invalid("actual scalar positional contribution follows labeled lane"));
            }
            if let Some(ty) = slot.ty {
                if !matches!(&producer.knowledge, TypeKnowledgeV1::Known { ty: actual, .. } if *actual == ty)
                    || !world
                        .type_graph
                        .types
                        .get(ty.0 as usize)
                        .is_some_and(|entry| matches!(world.type_graph.kinds.get(entry.kind.0 as usize), Some(KindV1::Type)))
                {
                    return Err(invalid("actual scalar argument type disagrees with checked producer"));
                }
            }
        }
    }
    Ok(())
}

fn validate_callable_tuple_constructions(
    world: &SemanticWorldValidationView<'_>,
    analysis: CallableAnalysisValidationView<'_>,
    limits: &ValidationLimits,
) -> Result<(), ArtifactError> {
    if analysis.tuple_constructions.len() > limits.max_semantic_entries_per_family
        || analysis.tuple_constructions.windows(2).any(|pair| pair[0].expression >= pair[1].expression)
    {
        return Err(invalid("callable Tuple construction rows are not canonical"));
    }

    let valid_type = |ty: ArtifactTypeId| world.type_graph.types.get(ty.0 as usize).is_some();
    let child = |ordinal: u32, root: &SpanV1| -> Result<&CallableExpressionRowV1, ArtifactError> {
        let expression = analysis
            .expressions
            .get(ordinal as usize)
            .ok_or_else(|| invalid("Tuple construction contribution references absent expression"))?;
        if expression.ordinal != ordinal
            || !matches!(
                expression.status,
                CallableExpressionStatusV1::Ready | CallableExpressionStatusV1::DynamicBoundary { .. }
            )
            || !matches!(expression.causal_invalidity, CallableCausalInvalidityV1::Clean)
            || expression.range.start < root.start
            || expression.range.end > root.end
            || expression.range == *root
        {
            return Err(invalid(format!(
                "Tuple construction contribution is not a successful child expression: ordinal={}, status={:?}, causal={:?}, range={:?}, root={:?}",
                ordinal, expression.status, expression.causal_invalidity, expression.range, root
            )));
        }
        Ok(expression)
    };

    for row in analysis.tuple_constructions {
        let expression = analysis
            .expressions
            .get(row.expression as usize)
            .ok_or_else(|| invalid("Tuple construction references absent expression"))?;
        if expression.ordinal != row.expression
            || !matches!(
                expression.status,
                CallableExpressionStatusV1::Ready | CallableExpressionStatusV1::DynamicBoundary { .. }
            )
            || !matches!(expression.causal_invalidity, CallableCausalInvalidityV1::Clean)
            || expression.range != row.source
            || row.result_type.is_some_and(|result_type| !valid_type(result_type))
            || row.contributions.len() > limits.max_semantic_entries_per_family
        {
            return Err(invalid(format!(
                "Tuple construction root authority disagrees with checked expression: row={}, expr={}, status={:?}, causal={:?}, row_source={:?}, expr_range={:?}, result={:?}, contributions={}",
                row.expression,
                expression.ordinal,
                expression.status,
                expression.causal_invalidity,
                row.source,
                expression.range,
                row.result_type,
                row.contributions.len()
            )));
        }
        let checked_result_type = match &expression.knowledge {
            TypeKnowledgeV1::Known { ty, .. } => Some(*ty),
            _ => None,
        };
        if let Some(result_type) = row.result_type
            && checked_result_type != Some(result_type)
        {
            return Err(invalid(format!(
                "Tuple construction result type disagrees with expression knowledge at ordinal {}: construction {:?}, expression {:?}",
                row.expression, row.result_type, checked_result_type
            )));
        }

        let mut previous_start = row.source.start;
        for contribution in &row.contributions {
            let (source, value_expression, value_type) = match contribution {
                CallableTupleConstructionContributionV1::Positional {
                    source,
                    value_expression,
                    value_type,
                } => (source, *value_expression, *value_type),
                CallableTupleConstructionContributionV1::Labeled {
                    source,
                    label,
                    value_expression,
                    value_type,
                } => {
                    match label {
                        CallableTupleConstructionLabelV1::Exact { symbol, key_expression } => {
                            if symbol.is_empty() || symbol.len() > limits.max_string_bytes {
                                return Err(invalid("Tuple construction exact label is invalid"));
                            }
                            if let Some(key) = key_expression {
                                child(*key, &row.source)?;
                            }
                        }
                        CallableTupleConstructionLabelV1::Runtime { key_expression } => {
                            child(*key_expression, &row.source)?;
                        }
                    }
                    (source, *value_expression, *value_type)
                }
                CallableTupleConstructionContributionV1::Expand {
                    source,
                    mode,
                    value_expression,
                    source_type,
                    admission,
                } => {
                    match (mode, admission) {
                        (CallableTupleExpansionModeV1::Labeled, CallableTupleExpansionAdmissionV1::Record | CallableTupleExpansionAdmissionV1::Map)
                        | (
                            CallableTupleExpansionModeV1::Positional | CallableTupleExpansionModeV1::Labeled | CallableTupleExpansionModeV1::Complete,
                            CallableTupleExpansionAdmissionV1::Tuple | CallableTupleExpansionAdmissionV1::LegacyPack,
                        ) => {}
                        (CallableTupleExpansionModeV1::Positional, CallableTupleExpansionAdmissionV1::Iteration { item_type }) => {
                            if !valid_type(*item_type) {
                                return Err(invalid("Tuple construction iteration admission has invalid item type"));
                            }
                            let iteration = analysis
                                .positional_expansions
                                .binary_search_by_key(value_expression, |row| row.expression)
                                .ok()
                                .map(|index| &analysis.positional_expansions[index])
                                .ok_or_else(|| invalid("Tuple construction iteration admission lacks checked positional-expansion authority"))?;
                            if iteration.source_type != *source_type || iteration.item_type != *item_type {
                                return Err(invalid(
                                    "Tuple construction iteration admission disagrees with checked positional-expansion authority",
                                ));
                            }
                        }
                        _ => return Err(invalid("Tuple construction expansion mode disagrees with checked admission")),
                    }
                    (source, *value_expression, Some(*source_type))
                }
            };
            if source.start < row.source.start
                || source.end > row.source.end
                || source.start > source.end
                || source.start < previous_start
                || value_type.is_some_and(|value_type| !valid_type(value_type))
            {
                return Err(invalid("Tuple construction contribution coordinates or type are invalid"));
            }
            let value = child(value_expression, &row.source)?;
            if value.range.start < source.start || value.range.end > source.end {
                return Err(invalid("Tuple construction contribution value lies outside its contribution range"));
            }
            let checked_value_type = match &value.knowledge {
                TypeKnowledgeV1::Known { ty, .. } => Some(*ty),
                _ => None,
            };
            if let Some(value_type) = value_type
                && checked_value_type != Some(value_type)
            {
                return Err(invalid("Tuple construction contribution type disagrees with checked child expression"));
            }
            previous_start = source.start;
        }
    }
    Ok(())
}

fn validate_callable_static_applications(
    world: &SemanticWorldValidationView<'_>,
    analysis: CallableAnalysisValidationView<'_>,
    limits: &ValidationLimits,
) -> Result<(), ArtifactError> {
    if analysis.static_applications.len() > limits.max_semantic_entries_per_family
        || analysis.static_applications.windows(2).any(|pair| pair[0].expression >= pair[1].expression)
    {
        return Err(invalid("callable static application rows are not canonical"));
    }
    for row in analysis.static_applications {
        let expression = analysis
            .expressions
            .get(row.expression as usize)
            .ok_or_else(|| invalid("callable static application references absent expression"))?;
        if !matches!(expression.status, CallableExpressionStatusV1::Ready)
            || !matches!(expression.causal_invalidity, CallableCausalInvalidityV1::Clean)
            || row.source != expression.range
            || !matches!(row.signature.result_domain, StaticValueDomainV1::ValueType { .. })
            || row.arguments.len() != row.signature.parameters.len()
        {
            return Err(invalid("callable static application expression or signature disagrees with checked row"));
        }
        crate::semantic::aggregates::validate_owner(&row.target, limits)?;
        validate_static_definition_signature(&row.signature, &row.target, world.type_graph, limits)?;
        let target = world
            .static_definitions
            .binary_search_by(|candidate| candidate.id.cmp(&row.target))
            .ok()
            .map(|index| &world.static_definitions[index])
            .ok_or_else(|| invalid("callable static application target lacks definition authority"))?;
        if target.signature != row.signature {
            return Err(invalid("callable static application target signature disagrees"));
        }
        if !analysis
            .semantic_dependencies
            .iter()
            .any(|dep| matches!(dep, StaticSemanticDependencyV1::StaticDefinition { owner } if owner == &row.target))
        {
            return Err(invalid("callable static application lacks semantic target observation"));
        }
        for (index, argument) in row.arguments.iter().enumerate() {
            let parameter = &row.signature.parameters[index];
            match argument {
                CallableStaticApplicationArgumentV1::Value {
                    parameter_index,
                    expression: arg,
                } if *parameter_index as usize == index && matches!(parameter.domain, StaticValueDomainV1::ValueType { .. }) => {
                    let arg = analysis
                        .expressions
                        .get(*arg as usize)
                        .ok_or_else(|| invalid("callable static application argument references absent expression"))?;
                    if !matches!(arg.status, CallableExpressionStatusV1::Ready)
                        || !matches!(arg.causal_invalidity, CallableCausalInvalidityV1::Clean)
                        || arg.range.start < row.source.start
                        || arg.range.end > row.source.end
                        || arg.range == row.source
                    {
                        return Err(invalid("callable static application argument is not a ready child expression"));
                    }
                }
                CallableStaticApplicationArgumentV1::Kinded { parameter_index, term } if *parameter_index as usize == index => {
                    let StaticValueDomainV1::Kind { kind } = parameter.domain else {
                        return Err(invalid("kinded application argument has a value parameter"));
                    };
                    if world.type_graph.types.get(term.0 as usize).is_none_or(|entry| entry.kind != kind) {
                        return Err(invalid("callable static application argument has incorrect kind"));
                    }
                }
                _ => return Err(invalid("unsupported or mismatched checked callable static application argument")),
            }
        }
    }
    Ok(())
}

fn validate_static_callable_application_rows(
    analysis: CallableAnalysisValidationView<'_>,
    applications: &StaticCallableApplicationRowsV1,
    limits: &ValidationLimits,
) -> Result<(), ArtifactError> {
    if applications.rows.len() != applications.expressions.len() || applications.rows.len() > limits.max_semantic_entries_per_family {
        return Err(invalid("static callable application table cardinality disagrees"));
    }
    for (ordinal, (row, expression)) in applications.rows.iter().zip(&applications.expressions).enumerate() {
        let checked = analysis
            .static_applications
            .binary_search_by_key(expression, |row| row.expression)
            .ok()
            .map(|index| &analysis.static_applications[index])
            .ok_or_else(|| invalid("static callable application lacks checked authority"))?;
        if row.ordinal as usize != ordinal
            || row.source != checked.source
            || row.target != checked.target
            || row.signature != checked.signature
            || row.arguments.len() != checked.arguments.len()
            || !row.arguments.iter().zip(&checked.arguments).all(|(actual, expected)| {
                matches!(
                    (actual, expected),
                    (CanonicalStaticApplicationArgumentV1::Value { parameter_index: a },
                     CallableStaticApplicationArgumentV1::Value { parameter_index: b, .. }) if a == b
                )
            })
        {
            return Err(invalid("static callable executable application disagrees with checked row"));
        }
    }
    Ok(())
}

fn validate_static_definitions(
    world: &SemanticWorldValidationView<'_>,
    limits: &ValidationLimits,
    allocations: &mut AllocationBudget,
) -> Result<(), ArtifactError> {
    for pair in world.static_definitions.windows(2) {
        if pair[0].id >= pair[1].id {
            return Err(invalid("static definition owners must be unique and sorted"));
        }
    }
    for definition in world.static_definitions {
        crate::semantic::aggregates::validate_owner(&definition.id, limits)?;
        if definition.source.start > definition.source.end
            || definition.alias_info.as_ref().is_some_and(|alias| alias != &definition.id)
            || definition.canonical_program.owner != definition.id
            || definition.canonical_program.result != definition.signature.result_domain
            || usize::try_from(definition.canonical_program.parameter_count).ok() != Some(definition.signature.parameters.len())
            || usize::try_from(definition.canonical_program.local_count).map_or(true, |count| count > limits.max_semantic_entries_per_family)
            || definition.diagnostics.len() > limits.max_semantic_entries_per_family
        {
            return Err(invalid("static definition owner fields disagree"));
        }
        validate_static_definition_signature(&definition.signature, &definition.id, world.type_graph, limits)?;
        let program = &definition.canonical_program;
        validate_static_definition_patterns(world, definition, limits, allocations)?;
        crate::semantic::operational::validate_op(
            &program.root,
            program.parameter_count,
            program.local_count,
            &program.applications,
            0,
            program.pattern_table.patterns.len(),
            0,
            limits,
            crate::semantic::operational::OperationalValidationContext {
                type_graph: world.type_graph,
                trait_surfaces: world.trait_surfaces,
                callable: None,
            },
        )?;
        if program.applications.len() > limits.max_semantic_entries_per_family
            || program.kinded_parameters.windows(2).any(|pair| pair[0] >= pair[1])
            || program.kinded_parameters.iter().any(|index| *index >= program.parameter_count)
            || program
                .static_constant_reads
                .windows(2)
                .any(|pair| (&pair[0].module, &pair[0].name) >= (&pair[1].module, &pair[1].name))
            || program.dependencies.len() > limits.max_semantic_entries_per_family
        {
            return Err(invalid("canonical static program rows are non-canonical or exceed limits"));
        }
        let mut kinded_position = 0usize;
        let kinded_parameters_match = definition
            .signature
            .parameters
            .iter()
            .filter(|parameter| parameter.type_parameter.is_some())
            .all(|parameter| {
                let matches = program.kinded_parameters.get(kinded_position) == Some(&parameter.index);
                kinded_position += 1;
                matches
            });
        if !kinded_parameters_match || kinded_position != program.kinded_parameters.len() {
            return Err(invalid(
                "canonical static program kinded parameter indexes disagree with the definition signature",
            ));
        }
        for (expected, application) in program.applications.iter().enumerate() {
            if usize::try_from(application.ordinal).ok() != Some(expected)
                || application.source.start > application.source.end
                || application.arguments.len() != application.signature.parameters.len()
            {
                return Err(invalid("canonical static application row is malformed"));
            }
            crate::semantic::aggregates::validate_owner(&application.target, limits)?;
            validate_static_definition_signature(&application.signature, &application.target, world.type_graph, limits)?;
            let target = world
                .static_definitions
                .binary_search_by(|candidate| candidate.id.cmp(&application.target))
                .ok()
                .map(|index| &world.static_definitions[index])
                .ok_or_else(|| invalid("canonical static application target has no static definition owner"))?;
            if target.signature != application.signature {
                return Err(invalid("canonical static application signature disagrees with its target definition"));
            }
            for (index, argument) in application.arguments.iter().enumerate() {
                let parameter = &application.signature.parameters[index];
                if parameter.index as usize != index {
                    return Err(invalid("canonical static application parameters are not in index order"));
                }
                match argument {
                    CanonicalStaticApplicationArgumentV1::KindedTerm { parameter_index, term } => {
                        let expected_kind = match &parameter.domain {
                            StaticValueDomainV1::Kind { kind } => *kind,
                            StaticValueDomainV1::ValueType { .. } => {
                                return Err(invalid("canonical static application argument disagrees with its parameter domain"));
                            }
                        };
                        if *parameter_index as usize != index {
                            return Err(invalid("canonical static application argument parameter index is invalid"));
                        }
                        let term_index = usize::try_from(term.0).map_err(|_| invalid("canonical static application term index exceeds address space"))?;
                        let entry = world
                            .type_graph
                            .types
                            .get(term_index)
                            .ok_or_else(|| invalid("canonical static application term references an absent type"))?;
                        if entry.kind != expected_kind {
                            return Err(invalid("canonical static application term kind disagrees with its parameter"));
                        }
                    }
                    CanonicalStaticApplicationArgumentV1::KindedExpression {
                        parameter_index,
                        application_ordinal,
                    } => {
                        let expected_kind = match &parameter.domain {
                            StaticValueDomainV1::Kind { kind } => *kind,
                            StaticValueDomainV1::ValueType { .. } => {
                                return Err(invalid("canonical static application argument disagrees with its parameter domain"));
                            }
                        };
                        if *parameter_index as usize != index {
                            return Err(invalid("canonical static application argument parameter index is invalid"));
                        }
                        let child_index =
                            usize::try_from(*application_ordinal).map_err(|_| invalid("kinded-expression application ordinal exceeds address space"))?;
                        let child = program
                            .applications
                            .get(child_index)
                            .ok_or_else(|| invalid("kinded-expression application references an absent checked row"))?;
                        if child.signature.result_domain != (StaticValueDomainV1::Kind { kind: expected_kind }) {
                            return Err(invalid("kinded-expression result kind disagrees with its parameter"));
                        }
                    }
                    CanonicalStaticApplicationArgumentV1::Value { parameter_index }
                        if *parameter_index as usize == index && matches!(parameter.domain, StaticValueDomainV1::ValueType { .. }) => {}
                    CanonicalStaticApplicationArgumentV1::Value { .. } => {
                        return Err(invalid("canonical static application argument disagrees with its parameter domain"));
                    }
                }
            }
        }
        validate_static_application_graph(&program.applications, allocations)?;
        if definition.alias_info.is_some() && world.structural.alias_form(&definition.id).is_none() {
            return Err(invalid("static definition alias projection lacks structural alias authority"));
        }
        for diagnostic in &definition.diagnostics {
            validate_witness_diagnostic(diagnostic, world.callable_signatures, world.type_graph, limits)?;
        }
    }
    Ok(())
}

fn validate_static_application_graph(applications: &[CanonicalCheckedStaticApplicationV1], allocations: &mut AllocationBudget) -> Result<(), ArtifactError> {
    let mut states = allocations.vector::<u8>(applications.len()).map_err(allocation_error)?;
    states.resize(applications.len(), 0);
    let mut stack = allocations.vector::<(usize, usize)>(applications.len()).map_err(allocation_error)?;

    for root in 0..applications.len() {
        if states[root] != 0 {
            continue;
        }
        states[root] = 1;
        stack.push((root, 0));
        while let Some((node, next_argument)) = stack.last().copied() {
            let arguments = &applications[node].arguments;
            if next_argument == arguments.len() {
                states[node] = 2;
                stack.pop();
                continue;
            }
            stack.last_mut().expect("the traversal stack is nonempty").1 += 1;
            let CanonicalStaticApplicationArgumentV1::KindedExpression { application_ordinal, .. } = arguments[next_argument] else {
                continue;
            };
            let child = usize::try_from(application_ordinal).map_err(|_| invalid("kinded-expression application ordinal exceeds address space"))?;
            let child_state = states
                .get(child)
                .copied()
                .ok_or_else(|| invalid("kinded-expression application references an absent checked row"))?;
            match child_state {
                0 => {
                    states[child] = 1;
                    stack.push((child, 0));
                }
                1 => return Err(invalid("canonical static application graph contains a cycle")),
                2 => {}
                _ => return Err(invalid("canonical static application graph has invalid traversal state")),
            }
        }
    }
    Ok(())
}

fn validate_static_constant_symbol(symbol: &StaticConstantSymbolV1, limits: &ValidationLimits) -> Result<(), ArtifactError> {
    let module = &symbol.module;
    crate::identity::validate_persistent_project_ref(&module.project, limits)?;
    let valid_project = match &module.project {
        StableProjectRef::Builtin { namespace, version } => {
            !namespace.is_empty() && namespace.len() <= limits.max_string_bytes && !version.is_empty() && version.len() <= limits.max_string_bytes
        }
        StableProjectRef::Package { package, version, .. } => {
            !package.is_empty() && package.len() <= limits.max_string_bytes && !version.is_empty() && version.len() <= limits.max_string_bytes
        }
        StableProjectRef::SourceArtifact { logical_uri, .. } => !logical_uri.is_empty() && logical_uri.len() <= limits.max_string_bytes,
        StableProjectRef::Session { .. } => false,
    };
    if !valid_project
        || module.path.len() > limits.max_semantic_entries_per_family
        || module.path.iter().any(|part| part.is_empty() || part.len() > limits.max_string_bytes)
        || symbol.name.is_empty()
        || symbol.name.len() > limits.max_string_bytes
    {
        return Err(invalid("static constant identity is invalid or exceeds limits"));
    }
    Ok(())
}

fn validate_static_constants(world: &SemanticWorldValidationView<'_>, limits: &ValidationLimits) -> Result<(), ArtifactError> {
    for pair in world.static_constants.windows(2) {
        let left = (&pair[0].symbol.module, &pair[0].symbol.name);
        let right = (&pair[1].symbol.module, &pair[1].symbol.name);
        if left >= right {
            return Err(invalid("static constant owners must be unique and sorted"));
        }
    }
    for constant in world.static_constants {
        validate_static_constant_symbol(&constant.symbol, limits)?;
        if constant.declaration_source.start > constant.declaration_source.end
            || constant.initializer_source.start > constant.initializer_source.end
            || constant.dependencies.len() > limits.max_semantic_entries_per_family
            || constant.static_constant_reads.len() > limits.max_semantic_entries_per_family
            || constant.record_key_static_constant_reads.len() > limits.max_semantic_entries_per_family
            || constant.diagnostics.len() > limits.max_semantic_entries_per_family
        {
            return Err(invalid("static constant owner fields are malformed or exceed limits"));
        }
        if constant
            .result_type
            .is_some_and(|ty| usize::try_from(ty.0).map_or(true, |index| index >= world.type_graph.types.len()))
        {
            return Err(invalid("static constant result type references an absent type"));
        }
        let reduced = match &constant.outcome {
            StaticConstantOutcomeV1::Reduced { value } => *value,
        };
        if usize::try_from(reduced.0).map_or(true, |index| index >= world.static_values.values.len())
            || constant
                .lkg_value
                .is_some_and(|value| usize::try_from(value.0).map_or(true, |index| index >= world.static_values.values.len()))
        {
            return Err(invalid("static constant value references an absent static value"));
        }
        for symbol in constant.static_constant_reads.iter().chain(&constant.record_key_static_constant_reads) {
            validate_static_constant_symbol(symbol, limits)?;
        }
        for symbol in &constant.record_key_static_constant_reads {
            if !constant.static_constant_reads.contains(symbol) {
                return Err(invalid("record-key constant reads are absent from the initializer read set"));
            }
        }
        for dependency in &constant.dependencies {
            if let StaticSemanticDependencyV1::StaticConstant { symbol } = dependency {
                validate_static_constant_symbol(symbol, limits)?;
            }
        }
        for diagnostic in &constant.diagnostics {
            validate_witness_diagnostic(diagnostic, world.callable_signatures, world.type_graph, limits)?;
        }
    }
    for constant in world.static_constants {
        for symbol in constant.static_constant_reads.iter() {
            // A package may reduce a constant by reading an exported constant
            // from one of its dependencies. That owner is validated against
            // the module world's external-project allowlist when the artifact
            // is loaded; only same-project reads must resolve in this local
            // semantic-world table.
            if symbol.module.project != constant.symbol.module.project {
                continue;
            }
            if world
                .static_constants
                .binary_search_by(|candidate| (&candidate.symbol.module, &candidate.symbol.name).cmp(&(&symbol.module, &symbol.name)))
                .is_err()
            {
                return Err(invalid("static constant read references an absent canonical owner"));
            }
        }
    }
    Ok(())
}

fn validate_module_static_bindings(world: &SemanticWorldValidationView<'_>, limits: &ValidationLimits) -> Result<(), ArtifactError> {
    for pair in world.module_static_bindings.windows(2) {
        if pair[0].module >= pair[1].module {
            return Err(invalid("module static-binding indexes must be unique and module-sorted"));
        }
    }
    for index in world.module_static_bindings {
        if index.module.path.len() > limits.max_semantic_entries_per_family
            || index.module.path.iter().any(|part| part.is_empty() || part.len() > limits.max_string_bytes)
            || index.bindings.len() > limits.max_semantic_entries_per_family
            || index.visible_names.len() > limits.max_semantic_entries_per_family
        {
            return Err(invalid("module static-binding index exceeds limits"));
        }
        for pair in index.bindings.windows(2) {
            let left = (&pair[0].symbol.module, &pair[0].symbol.name);
            let right = (&pair[1].symbol.module, &pair[1].symbol.name);
            if left >= right {
                return Err(invalid("module static-binding symbols must be unique and sorted"));
            }
        }
        for binding in &index.bindings {
            validate_static_constant_symbol(&binding.symbol, limits)?;
            if binding.declaration_source.start > binding.declaration_source.end
                || binding.initializer_source.as_ref().is_some_and(|source| source.start > source.end)
            {
                return Err(invalid("module static-binding source range is inverted"));
            }
            let analysis_index = world
                .callable_analyses
                .find_by_callable(&binding.source_body)
                .ok_or_else(|| invalid("module static binding references an absent source body"))?;
            let StableCallableOwnerRef::Declaration(body_owner) = &binding.source_body.owner else {
                return Err(invalid("module static-binding source body is not a module-owned declaration body"));
            };
            if body_owner.module != binding.symbol.module || !matches!(analysis_index.status, CallableAnalysisStatusV1::Complete) {
                return Err(invalid("module static-binding body owner or status disagrees with its symbol"));
            }
            let binding_row = analysis_index
                .bindings
                .get(binding.source_binding_ordinal as usize)
                .filter(|row| row.ordinal == binding.source_binding_ordinal)
                .ok_or_else(|| invalid("module static-binding ordinal references an absent body-local binding"))?;
            if binding_row.name != binding.symbol.name.as_ref() {
                return Err(invalid("module static-binding symbol disagrees with its owner-local binding"));
            }
            match (&binding_row.authority, &binding.phase) {
                (
                    CallableBindingAuthorityV1::BodyLocalSource {
                        site_owner: CallableAnalysisSourceOwnerV1::Module { module },
                        declaration_range,
                        ..
                    },
                    ModuleStaticBindingPhaseV1::StaticConstant | ModuleStaticBindingPhaseV1::Runtime,
                ) if module == &body_owner.module
                    && declaration_range.start >= binding.declaration_source.start
                    && declaration_range.end <= binding.declaration_source.end => {}
                (
                    CallableBindingAuthorityV1::ModuleValue {
                        module,
                        name,
                        import_binding: None,
                    },
                    ModuleStaticBindingPhaseV1::StaticConstant | ModuleStaticBindingPhaseV1::Runtime,
                ) if module == &body_owner.module
                    && name == binding.symbol.name.as_ref()
                    && binding_row.range.start >= binding.declaration_source.start
                    && binding_row.range.end <= binding.declaration_source.end => {}
                _ => {
                    return Err(invalid(format!(
                        "module static-binding state is not owned by its module source binding: symbol={:?}, phase={:?}, declaration_source={:?}, authority={:?}",
                        binding.symbol, binding.phase, binding.declaration_source, binding_row.authority
                    )));
                }
            }
            if matches!(binding.phase, ModuleStaticBindingPhaseV1::StaticConstant)
                && world
                    .static_constants
                    .binary_search_by(|constant| (&constant.symbol.module, &constant.symbol.name).cmp(&(&binding.symbol.module, &binding.symbol.name)))
                    .is_err()
            {
                return Err(invalid("static-constant module binding has no reduced static-constant owner"));
            }
        }
        for pair in index.visible_names.windows(2) {
            if pair[0].name >= pair[1].name {
                return Err(invalid("module visible binding names must be unique and sorted"));
            }
        }
        for visible in &index.visible_names {
            if visible.name.is_empty()
                || visible.name.len() > limits.max_string_bytes
                || index
                    .bindings
                    .binary_search_by(|binding| (&binding.symbol.module, &binding.symbol.name).cmp(&(&visible.symbol.module, &visible.symbol.name)))
                    .is_err()
            {
                return Err(invalid("module visible binding name references an invalid or absent symbol"));
            }
        }
    }
    Ok(())
}

fn selector_kind_order(kind: &SelectorKindV1) -> u8 {
    match kind {
        SelectorKindV1::Getter => 0,
        SelectorKindV1::Setter => 1,
        SelectorKindV1::Method => 2,
        SelectorKindV1::SubscriptGet => 3,
        SelectorKindV1::SubscriptSet => 4,
    }
}

fn compare_selector_slots(left: &[SelectorSlotV1], right: &[SelectorSlotV1]) -> std::cmp::Ordering {
    use SelectorSlotV1 as Slot;
    left.iter()
        .zip(right)
        .map(|(left, right)| match (left, right) {
            (Slot::Positional, Slot::Positional) => std::cmp::Ordering::Equal,
            (Slot::Positional, Slot::Label { .. }) => std::cmp::Ordering::Less,
            (Slot::Label { .. }, Slot::Positional) => std::cmp::Ordering::Greater,
            (Slot::Label { label: left }, Slot::Label { label: right }) => left.cmp(right),
        })
        .find(|ordering| !ordering.is_eq())
        .unwrap_or_else(|| left.len().cmp(&right.len()))
}

fn compare_exact_selectors(left: &ExactSelectorV1, right: &ExactSelectorV1) -> std::cmp::Ordering {
    use TypeMemberSelectorV1 as Base;
    let base_order = match (&left.base, &right.base) {
        (Base::Named { name: left }, Base::Named { name: right }) => left.cmp(right),
        (Base::Named { .. }, Base::Subscript | Base::Any) => std::cmp::Ordering::Less,
        (Base::Subscript, Base::Named { .. }) => std::cmp::Ordering::Greater,
        (Base::Subscript, Base::Subscript) => std::cmp::Ordering::Equal,
        (Base::Subscript, Base::Any) => std::cmp::Ordering::Less,
        (Base::Any, Base::Named { .. } | Base::Subscript) => std::cmp::Ordering::Greater,
        (Base::Any, Base::Any) => std::cmp::Ordering::Equal,
    };
    base_order
        .then_with(|| selector_kind_order(&left.kind).cmp(&selector_kind_order(&right.kind)))
        .then_with(|| compare_selector_slots(&left.slots, &right.slots))
}

fn validate_static_case_domain(world: &SemanticWorldValidationView<'_>, domain: &StaticCaseDomainV1) -> Result<(), ArtifactError> {
    use crate::semantic::type_store::StaticDomainV1;
    match domain {
        StaticCaseDomainV1::Nominal { declaration } => {
            if !world
                .type_graph
                .static_domains
                .iter()
                .any(|domain| matches!(domain, StaticDomainV1::Nominal { declaration: found } if found == declaration))
            {
                return Err(invalid("static-case catalog references a nominal domain absent from the type graph"));
            }
        }
        StaticCaseDomainV1::Associated { declaration } => {
            let record = world
                .associated_static_domains
                .iter()
                .find(|record| record.declaration == *declaration)
                .ok_or_else(|| invalid("static-case catalog references an absent associated static domain"))?;
            if !matches!(
                world.type_graph.static_domains.get(record.domain.0 as usize),
                Some(StaticDomainV1::Associated { declaration: found, .. }) if found == declaration
            ) {
                return Err(invalid("static-case catalog associated domain disagrees with its type-graph root"));
            }
        }
    }
    Ok(())
}

fn validate_static_case_selector(selector: &ExactSelectorV1, limits: &ValidationLimits) -> Result<(), ArtifactError> {
    validate_selector_base(&selector.base, limits)?;
    validate_selector_slots(&selector.slots, limits)?;
    if !selector_kind_compatible(&selector.base, &selector.kind)
        || matches!(selector.kind, SelectorKindV1::Getter | SelectorKindV1::Setter) && !selector.slots.is_empty()
    {
        return Err(invalid("static-case selector has an incompatible kind or slot shape"));
    }
    Ok(())
}

fn validate_static_case_owners(
    world: &SemanticWorldValidationView<'_>,
    limits: &ValidationLimits,
    allocations: &mut AllocationBudget,
) -> Result<(), ArtifactError> {
    if world
        .static_case_catalogs
        .windows(2)
        .any(|pair| !compare_static_case_domain(&pair[0].domain, &pair[1].domain).is_lt())
    {
        return Err(invalid("static-case catalog domains must be unique and canonically ordered"));
    }
    if world.static_case_signatures.windows(2).any(|pair| {
        compare_static_case_domain(&pair[0].domain, &pair[1].domain)
            .then_with(|| compare_exact_selectors(&pair[0].selector, &pair[1].selector))
            .is_ge()
    }) {
        return Err(invalid("static-case signature owners must be unique and canonically ordered"));
    }
    let max_case_count = world.static_case_catalogs.iter().map(|catalog| catalog.cases.len()).max().unwrap_or(0);
    let mut selector_order = allocations.vector::<usize>(max_case_count).map_err(allocation_error)?;
    let mut signature_index = 0usize;
    for catalog in world.static_case_catalogs {
        validate_static_case_domain(world, &catalog.domain)?;
        if catalog.cases.len() > limits.max_semantic_entries_per_family || catalog.cases.windows(2).any(|pair| pair[0].source.start >= pair[1].source.start) {
            return Err(invalid(
                "static-case catalog rows must preserve unique canonical source order and stay within limits",
            ));
        }
        selector_order.clear();
        for (case_index, case) in catalog.cases.iter().enumerate() {
            validate_static_case_selector(&case.selector, limits)?;
            if case.source.start > case.source.end {
                return Err(invalid("static-case source range is inverted"));
            }
            selector_order.push(case_index);
            match &case.shape {
                StaticCaseShapeV1::Singleton if !matches!(case.selector.kind, SelectorKindV1::Getter) || !case.selector.slots.is_empty() => {
                    return Err(invalid("singleton static case must use a slot-free getter selector"));
                }
                StaticCaseShapeV1::Constructor { slots } => {
                    validate_selector_slots(slots, limits)?;
                    if !matches!(case.selector.kind, SelectorKindV1::Method) || slots != &case.selector.slots {
                        return Err(invalid("constructor static-case shape disagrees with its method selector"));
                    }
                }
                StaticCaseShapeV1::Singleton => {}
            }
        }
        selector_order.sort_unstable_by(|left, right| compare_exact_selectors(&catalog.cases[*left].selector, &catalog.cases[*right].selector));
        if selector_order
            .windows(2)
            .any(|pair| compare_exact_selectors(&catalog.cases[pair[0]].selector, &catalog.cases[pair[1]].selector).is_eq())
        {
            return Err(invalid("static-case catalog contains a duplicate case identity"));
        }
        while let Some(signature) = world.static_case_signatures.get(signature_index) {
            match compare_static_case_domain(&signature.domain, &catalog.domain) {
                std::cmp::Ordering::Less => return Err(invalid("static-case signature has no matching catalog")),
                std::cmp::Ordering::Greater => break,
                std::cmp::Ordering::Equal => {}
            }
            validate_static_case_selector(&signature.selector, limits)?;
            if signature.source.start > signature.source.end || signature.parameter_kinds.len() > limits.max_semantic_entries_per_family {
                return Err(invalid("static-case signature source range or parameter count is invalid"));
            }
            let case_position = selector_order
                .binary_search_by(|case_index| compare_exact_selectors(&catalog.cases[*case_index].selector, &signature.selector))
                .map_err(|_| invalid("static-case signature references a case absent from its catalog"))?;
            let case = &catalog.cases[selector_order[case_position]];
            let StaticCaseShapeV1::Constructor { slots } = &case.shape else {
                return Err(invalid("singleton static case cannot own a constructor signature"));
            };
            if slots.len() != signature.parameter_kinds.len() {
                return Err(invalid("static-case constructor arity disagrees with its parameter-kind signature"));
            }
            for kind in &signature.parameter_kinds {
                if usize::try_from(kind.0).map_or(true, |index| index >= world.type_graph.kinds.len()) {
                    return Err(invalid("static-case signature references an absent kind"));
                }
            }
            signature_index += 1;
        }
    }
    if let Some(signature) = world.static_case_signatures.get(signature_index) {
        validate_static_case_domain(world, &signature.domain)?;
        return Err(invalid("static-case signature has no matching catalog"));
    }
    Ok(())
}

fn validate_callable_block_reason(
    reason: &CallableBlockReasonV1,
    type_graph: &crate::semantic::type_store::TypeGraphV1,
    limits: &ValidationLimits,
) -> Result<(), ArtifactError> {
    use crate::semantic::aggregates::TypeTermV1;

    match reason {
        CallableBlockReasonV1::UnknownType { .. }
        | CallableBlockReasonV1::RecursiveFixpoint
        | CallableBlockReasonV1::InferenceDidNotConverge
        | CallableBlockReasonV1::ReflectionBoundary
        | CallableBlockReasonV1::SuppressedDependency => Ok(()),
        CallableBlockReasonV1::UnresolvedDependency { project_source, module_path } => {
            if project_source.is_empty()
                || project_source.len() > limits.max_string_bytes
                || module_path.len() > limits.max_semantic_entries_per_family
                || module_path.iter().any(|part| part.is_empty() || part.len() > limits.max_string_bytes)
            {
                return Err(invalid("callable unresolved-dependency identity is invalid or exceeds its limits"));
            }
            Ok(())
        }
        CallableBlockReasonV1::InvalidAnnotation { diagnostic_code } if diagnostic_code.is_empty() || diagnostic_code.len() > limits.max_string_bytes => {
            Err(invalid("callable invalid-annotation diagnostic code is invalid"))
        }
        CallableBlockReasonV1::InvalidAnnotation { .. } => Ok(()),
        CallableBlockReasonV1::OpaqueNative { message } if message.len() > limits.max_string_bytes => {
            Err(invalid("callable opaque-native reason exceeds its string limit"))
        }
        CallableBlockReasonV1::OpaqueNative { .. } => Ok(()),
        CallableBlockReasonV1::BudgetExceeded { .. } => Ok(()),
        CallableBlockReasonV1::UnavailableSemanticOwner { owner } => match owner {
            CallableQueryOwnerV1::GenericConformance { subject, trait_ref } => {
                if let TypeTermV1::Canonical { ty } = subject
                    && ty.0 as usize >= type_graph.types.len()
                {
                    return Err(invalid("callable generic-conformance owner references an absent type"));
                }
                if trait_ref.arguments.iter().any(|argument| argument.0 as usize >= type_graph.types.len()) {
                    return Err(invalid("callable generic-conformance owner references an absent trait argument type"));
                }
                Ok(())
            }
            CallableQueryOwnerV1::TraitDispatchBucket { target_family, selector, .. } => {
                if let ConformanceTargetV1::ExactEnumCase { variant } = target_family
                    && !type_graph.variants.contains(variant)
                {
                    return Err(invalid("callable trait-dispatch owner references an absent exact-case identity"));
                }
                let base_too_long = matches!(
                    &selector.base,
                    crate::semantic::type_store::TypeMemberSelectorV1::Named { name } if name.len() > limits.max_string_bytes
                );
                if selector.slots.len() > limits.max_semantic_entries_per_family
                    || base_too_long
                    || selector
                        .slots
                        .iter()
                        .any(|slot| matches!(slot, SelectorSlotV1::Label { label } if label.len() > limits.max_string_bytes))
                {
                    return Err(invalid("callable trait-dispatch owner selector exceeds its limits"));
                }
                Ok(())
            }
            CallableQueryOwnerV1::CallableSignature { .. } | CallableQueryOwnerV1::FieldSignature { .. } => Ok(()),
        },
    }
}

fn associated_member_owner(member: &AssociatedMemberV1) -> &StableDeclarationRef {
    match member {
        AssociatedMemberV1::Variant { variant } => &variant.owner,
        AssociatedMemberV1::DataConstructor { owner } | AssociatedMemberV1::DataComponent { owner, .. } | AssociatedMemberV1::TypeMember { owner, .. } => owner,
        AssociatedMemberV1::StaticDomain { declaration } => &declaration.owner,
    }
}

fn validate_selector_base(base: &TypeMemberSelectorV1, limits: &ValidationLimits) -> Result<(), ArtifactError> {
    if let TypeMemberSelectorV1::Named { name } = base
        && (name.is_empty() || name.len() > limits.max_string_bytes || name.contains(['(', ')', '[', ']', ',']))
    {
        return Err(invalid("semantic denotation selector base is empty, oversized, or malformed"));
    }
    Ok(())
}

fn validate_selector_slots(slots: &[SelectorSlotV1], limits: &ValidationLimits) -> Result<(), ArtifactError> {
    if slots.len() > u8::MAX as usize || slots.len() > limits.max_semantic_entries_per_family {
        return Err(invalid("semantic denotation selector slot count exceeds limits"));
    }
    let mut saw_label = false;
    for slot in slots {
        match slot {
            SelectorSlotV1::Positional if saw_label => return Err(invalid("semantic denotation selector has a positional slot after a label")),
            SelectorSlotV1::Positional => {}
            SelectorSlotV1::Label { label } => {
                if label.is_empty() || label.len() > limits.max_string_bytes {
                    return Err(invalid("semantic denotation selector label is empty or oversized"));
                }
                saw_label = true;
            }
        }
    }
    Ok(())
}

fn selector_kind_compatible(base: &TypeMemberSelectorV1, kind: &SelectorKindV1) -> bool {
    matches!(
        (base, kind),
        (
            TypeMemberSelectorV1::Named { .. },
            SelectorKindV1::Getter | SelectorKindV1::Setter | SelectorKindV1::Method
        ) | (TypeMemberSelectorV1::Subscript, SelectorKindV1::SubscriptGet | SelectorKindV1::SubscriptSet)
    )
}

pub(crate) fn validate_family_operation_shape(shape: &FamilyOperationShapeV1, limits: &ValidationLimits) -> Result<(), ArtifactError> {
    validate_selector_slots(&shape.slots, limits)?;
    if matches!(shape.kind, SelectorKindV1::Getter | SelectorKindV1::Setter) && !shape.slots.is_empty() {
        return Err(invalid("getter or setter family operation has selector slots"));
    }
    Ok(())
}

pub(crate) fn validate_behavioral_family_spec(spec: &BehavioralFamilySpecV1, limits: &ValidationLimits) -> Result<(), ArtifactError> {
    match spec {
        BehavioralFamilySpecV1::Exact { selector } => {
            validate_selector_base(&selector.base, limits)?;
            validate_selector_slots(&selector.slots, limits)?;
            if !selector_kind_compatible(&selector.base, &selector.kind)
                || matches!(selector.kind, SelectorKindV1::Getter | SelectorKindV1::Setter) && !selector.slots.is_empty()
            {
                return Err(invalid("behavioral exact-selector specification is structurally invalid"));
            }
        }
        BehavioralFamilySpecV1::Pattern { pattern } => {
            validate_selector_base(&pattern.base, limits)?;
            validate_selector_slots(&pattern.prefix, limits)?;
            validate_selector_slots(&pattern.suffix, limits)?;
            if pattern.prefix.iter().any(|slot| matches!(slot, SelectorSlotV1::Label { .. }))
                && pattern.suffix.iter().any(|slot| matches!(slot, SelectorSlotV1::Positional))
            {
                return Err(invalid("behavioral selector pattern has impossible prefix/suffix slot order"));
            }
            let kind_valid = match (&pattern.base, &pattern.kind) {
                (TypeMemberSelectorV1::Named { .. }, SelectorKindPatternV1::AnyNamed | SelectorKindPatternV1::NamedAccessors) => true,
                (TypeMemberSelectorV1::Subscript, SelectorKindPatternV1::AnySubscript) => true,
                (base, SelectorKindPatternV1::Exact { kind }) => selector_kind_compatible(base, kind),
                _ => false,
            };
            if !kind_valid
                || (!pattern.has_gap && !matches!(pattern.kind, SelectorKindPatternV1::NamedAccessors))
                || matches!(
                    pattern.kind,
                    SelectorKindPatternV1::Exact {
                        kind: SelectorKindV1::Getter | SelectorKindV1::Setter
                    } | SelectorKindPatternV1::NamedAccessors
                ) && (!pattern.prefix.is_empty() || !pattern.suffix.is_empty())
            {
                return Err(invalid("behavioral selector-pattern specification is structurally invalid"));
            }
        }
    }
    Ok(())
}

fn behavioral_spec_matches_operation(spec: &BehavioralFamilySpecV1, operation: &FamilyOperationShapeV1) -> bool {
    match spec {
        BehavioralFamilySpecV1::Exact { selector } => selector.kind == operation.kind && selector.slots == operation.slots,
        BehavioralFamilySpecV1::Pattern { pattern } => {
            let kind_matches = match &pattern.kind {
                SelectorKindPatternV1::Any => true,
                SelectorKindPatternV1::AnyNamed => matches!(operation.kind, SelectorKindV1::Getter | SelectorKindV1::Setter | SelectorKindV1::Method),
                SelectorKindPatternV1::NamedAccessors => matches!(operation.kind, SelectorKindV1::Getter | SelectorKindV1::Setter),
                SelectorKindPatternV1::AnySubscript => matches!(operation.kind, SelectorKindV1::SubscriptGet | SelectorKindV1::SubscriptSet),
                SelectorKindPatternV1::Exact { kind } => *kind == operation.kind,
            };
            if !kind_matches {
                return false;
            }
            let fixed = pattern.prefix.len() + pattern.suffix.len();
            if (pattern.has_gap && operation.slots.len() < fixed) || (!pattern.has_gap && operation.slots.len() != fixed) {
                return false;
            }
            operation.slots.starts_with(&pattern.prefix) && operation.slots.ends_with(&pattern.suffix)
        }
    }
}

fn validate_callable_signature(signature: &CallableSignatureRecordV1, limits: &ValidationLimits) -> Result<(), ArtifactError> {
    let callable_side = match signature.callable.side {
        StableDispatchSide::Instance => 0,
        StableDispatchSide::Class => 1,
    };
    if signature.side != callable_side
        || signature.selector.is_empty()
        || signature.selector.len() > limits.max_string_bytes
        || *signature.selector != *signature.callable.selector.split('\u{1f}').next().unwrap_or_default()
        || signature.parameters.len() > limits.max_semantic_entries_per_family
    {
        return Err(invalid("callable signature identity or parameter count is invalid"));
    }
    if let StableCallableOwnerRef::Declaration(owner) = &signature.callable.owner {
        if owner != &signature.owner {
            return Err(invalid("callable signature declaration owner disagrees with callable identity"));
        }
    }
    if let Some(source) = &signature.source {
        if source.range.start > source.range.end {
            return Err(invalid("callable signature source span is inverted"));
        }
    }
    for (index, parameter) in signature.parameters.iter().enumerate() {
        if parameter.callable != signature.callable
            || usize::try_from(parameter.index).ok() != Some(index)
            || parameter.local_name.len() > limits.max_string_bytes
            || parameter.external_label.as_ref().is_some_and(|label| label.len() > limits.max_string_bytes)
        {
            return Err(invalid("callable parameter identity or string size is invalid"));
        }
        if let Some(source) = &parameter.source {
            if source.range.start > source.range.end {
                return Err(invalid("callable parameter source span is inverted"));
            }
        }
        match &parameter.contract {
            ParameterContractV1::Fixed { fact } => {
                if parameter.rest_mode != 0 || fact != &parameter.declared_type {
                    return Err(invalid("fixed callable parameter contract disagrees with its declared facts"));
                }
            }
            ParameterContractV1::Rest { mode, contract } => {
                if !(1..=3).contains(mode) || parameter.rest_mode != *mode {
                    return Err(invalid("rest callable parameter mode is invalid or inconsistent"));
                }
                match contract {
                    RestValueContractV1::Element { fact } if fact != &parameter.declared_type => {
                        return Err(invalid("rest element contract disagrees with its declared type"));
                    }
                    RestValueContractV1::Lane { .. }
                    | RestValueContractV1::Unconstrained
                    | RestValueContractV1::Invalid { .. }
                    | RestValueContractV1::Element { .. } => {}
                }
            }
        }
    }
    if let ReturnFlowV1::Argument { index } = signature.flow {
        let index = usize::try_from(index).map_err(|_| invalid("callable return flow index exceeds address space"))?;
        if index >= signature.parameters.len() {
            return Err(invalid("callable return flow references an absent parameter"));
        }
    }
    if let Some(TypeKnowledgeV1::Known { provenance, .. }) = &signature.inferred_return {
        if provenance.ranges.len() > limits.max_semantic_entries_per_family
            || provenance.descriptions.len() > limits.max_semantic_entries_per_family
            || provenance.descriptions.iter().any(|description| description.len() > limits.max_string_bytes)
            || provenance.ranges.iter().any(|range| range.start > range.end)
        {
            return Err(invalid("inferred callable return provenance exceeds limits or has an inverted range"));
        }
    }
    if let Some(native_id) = &signature.native_id {
        if native_id.owner.is_empty()
            || native_id.owner.len() > limits.max_string_bytes
            || native_id.selector.is_empty()
            || native_id.selector.len() > limits.max_string_bytes
            || native_id.arm.len() > limits.max_string_bytes
            || native_id.side > 1
        {
            return Err(invalid("native surface identity is invalid"));
        }
    }
    if signature.lifecycle.replacement.is_some() && signature.lifecycle.deprecated_since.is_none()
        || [
            signature.lifecycle.since.as_ref(),
            signature.lifecycle.deprecated_since.as_ref(),
            signature.lifecycle.replacement.as_ref(),
        ]
        .into_iter()
        .flatten()
        .any(|value| value.len() > limits.max_string_bytes)
    {
        return Err(invalid("callable native lifecycle metadata is inconsistent or oversized"));
    }
    validate_effects(&signature.effects, limits)?;
    validate_raises(&signature.raises, limits)?;
    Ok(())
}

// Used only for failure diagnostics. The validation itself still compares
// the entire wire record, including body-derived fields.
fn same_callable_declaration_fields(left: &CallableSignatureRecordV1, right: &CallableSignatureRecordV1) -> bool {
    left.callable == right.callable
        && left.owner == right.owner
        && left.side == right.side
        && left.selector == right.selector
        && left.generics == right.generics
        && left.parameters == right.parameters
        && left.declared_return == right.declared_return
        && left.source == right.source
        && left.implementation == right.implementation
        && left.native_id == right.native_id
        && left.effects == right.effects
        && left.raises == right.raises
        && left.flow == right.flow
        && left.lifecycle == right.lifecycle
        && left.static_call_contract == right.static_call_contract
        && left.is_final == right.is_final
        && left.is_intrinsic == right.is_intrinsic
}

fn validate_callable_definition(definition: &CallableDefinitionRecordV1, type_graph: &TypeGraphV1, limits: &ValidationLimits) -> Result<(), ArtifactError> {
    if definition.signature.callable != definition.callable {
        return Err(invalid("callable definition key disagrees with its complete signature"));
    }
    validate_callable_signature(&definition.signature, limits)?;

    match (&definition.origin, &definition.inherent_body_context, &definition.body_provenance) {
        (
            CallableDefinitionOriginV1::PrimaryDeclaration,
            None,
            CallableDefinitionBodyProvenanceV1::SourceBody | CallableDefinitionBodyProvenanceV1::GeneratedDataComponentProjection { .. },
        ) => {
            if matches!(&definition.callable.owner, StableCallableOwnerRef::Conformance(_)) {
                return Err(invalid("primary callable definition has a conformance-owned callable identity"));
            }
        }
        (CallableDefinitionOriginV1::InherentImpl { impl_id }, Some(context), _) => {
            if matches!(&definition.callable.owner, StableCallableOwnerRef::Conformance(_)) {
                return Err(invalid("inherent callable definition has a conformance-owned callable identity"));
            }
            if context.source_target_head.0 as usize >= type_graph.types.len() {
                return Err(invalid("inherent callable body context references an absent source target head"));
            }
            if let Some(signature) = &context.generic_signature
                && !matches!(&signature.owner, crate::semantic::type_store::ParameterOwnerV1::Impl { owner: o } if o == impl_id)
            {
                return Err(invalid("inherent callable body generic signature has the wrong impl owner"));
            }
            if let Some(covering) = &context.covering {
                validate_covering_impl_substitution(covering, impl_id, &definition.signature.owner, type_graph, limits)?;
            }
        }
        (CallableDefinitionOriginV1::ConformanceWitness { impl_id }, None, CallableDefinitionBodyProvenanceV1::SourceBody) if matches!(&definition.callable.owner, StableCallableOwnerRef::Conformance(owner) if owner == impl_id) =>
            {}
        _ => return Err(invalid("callable definition origin, body provenance, and body context are inconsistent")),
    }

    if let CallableDefinitionBodyProvenanceV1::GeneratedDelegation { target_field } = &definition.body_provenance
        && (target_field.is_empty() || target_field.len() > limits.max_string_bytes)
    {
        return Err(invalid("generated delegation target field is empty or oversized"));
    }
    if let CallableDefinitionBodyProvenanceV1::GeneratedDataComponentProjection { owner, .. } = &definition.body_provenance
        && (owner != &definition.signature.owner || definition.signature.side != 0 || !definition.signature.parameters.is_empty())
    {
        return Err(invalid("generated component getter has an inconsistent owner or signature"));
    }
    Ok(())
}

fn validate_covering_impl_substitution(
    covering: &CoveringImplSubstitutionV1,
    impl_id: &StableImplRef,
    declaration: &StableDeclarationRef,
    type_graph: &TypeGraphV1,
    limits: &ValidationLimits,
) -> Result<(), ArtifactError> {
    if covering.impl_to_decl.len() > limits.max_semantic_entries_per_family
        || covering.decl_to_impl.len() > limits.max_semantic_entries_per_family
        || covering.impl_to_decl.len() != covering.decl_to_impl.len()
    {
        return Err(invalid("covering impl substitution exceeds limits or is not a bijection"));
    }
    if covering.impl_to_decl.windows(2).any(|pair| pair[0].impl_parameter >= pair[1].impl_parameter)
        || covering
            .decl_to_impl
            .windows(2)
            .any(|pair| pair[0].declaration_parameter >= pair[1].declaration_parameter)
    {
        return Err(invalid("covering impl substitution rows must be strictly sorted and unique"));
    }

    for binding in &covering.impl_to_decl {
        let inverse = covering
            .decl_to_impl
            .binary_search_by_key(&binding.declaration_parameter, |entry| entry.declaration_parameter)
            .ok()
            .map(|index| &covering.decl_to_impl[index]);
        if !inverse.is_some_and(|inverse| inverse.impl_parameter == binding.impl_parameter) {
            return Err(invalid("covering impl substitution maps are not exact inverses"));
        }
        let impl_parameter = type_graph
            .parameters
            .get(binding.impl_parameter.0 as usize)
            .ok_or_else(|| invalid("covering impl substitution references an absent impl parameter"))?;
        let declaration_parameter = type_graph
            .parameters
            .get(binding.declaration_parameter.0 as usize)
            .ok_or_else(|| invalid("covering impl substitution references an absent declaration parameter"))?;
        if !matches!(&impl_parameter.owner, crate::semantic::type_store::ParameterOwnerV1::Impl { owner: o } if o == impl_id)
            || !matches!(&declaration_parameter.owner, crate::semantic::type_store::ParameterOwnerV1::Declaration { owner: o } if o == declaration)
            || impl_parameter.kind != declaration_parameter.kind
        {
            return Err(invalid("covering impl substitution parameter owner or kind is invalid"));
        }
    }
    for binding in &covering.decl_to_impl {
        let forward = covering
            .impl_to_decl
            .binary_search_by_key(&binding.impl_parameter, |entry| entry.impl_parameter)
            .ok()
            .map(|index| &covering.impl_to_decl[index]);
        if !forward.is_some_and(|forward| forward.declaration_parameter == binding.declaration_parameter) {
            return Err(invalid("covering impl substitution maps are not exact inverses"));
        }
    }
    Ok(())
}

fn validate_trait_surface(
    surface: &TraitSurfaceRecordV1,
    callable_signatures: &[CallableSignatureRecordV1],
    type_graph: &TypeGraphV1,
    limits: &ValidationLimits,
) -> Result<(), ArtifactError> {
    if surface.members.len() > limits.max_semantic_entries_per_family
        || surface.associated_types.len() > limits.max_semantic_entries_per_family
        || surface.diagnostics.len() > limits.max_semantic_entries_per_family
    {
        return Err(invalid("trait surface row budget exceeded"));
    }
    validate_trait_source(&surface.header_source, &surface.declaration)?;
    if let Some(signature) = &surface.generic_signature
        && !matches!(
            &signature.owner,
            crate::semantic::type_store::ParameterOwnerV1::Declaration { owner } if owner == &surface.declaration
        )
    {
        return Err(invalid("trait header generic signature has the wrong declaration owner"));
    }

    if surface.direct_supertraits.len() > limits.max_semantic_entries_per_family
        || surface.transitive_supertraits.len() > limits.max_semantic_entries_per_family
    {
        return Err(invalid("trait supertrait budget exceeded"));
    }
    let validate_trait_ref = |trait_ref: &TraitRefV1| -> Result<(), ArtifactError> {
        if trait_ref.declaration == surface.declaration {
            return Err(invalid("trait supertrait edge refers to its own trait"));
        }
        if trait_ref.arguments.len() > limits.max_semantic_entries_per_family {
            return Err(invalid("trait supertrait arguments exceed their limit"));
        }
        for argument in &trait_ref.arguments {
            let index = usize::try_from(argument.0).map_err(|_| invalid("trait supertrait argument index exceeds address space"))?;
            if index >= type_graph.types.len() {
                return Err(invalid("trait supertrait argument references an absent type"));
            }
        }
        Ok(())
    };
    // A trait whose supertrait graph was rejected (a cycle) keeps its direct
    // edges for diagnostics but publishes no closure. Otherwise every direct
    // edge belongs to the closure.
    let has_closure = !surface.transitive_supertraits.is_empty();
    for (index, edge) in surface.direct_supertraits.iter().enumerate() {
        validate_trait_ref(edge)?;
        if surface.direct_supertraits[..index].contains(edge) || (has_closure && !surface.transitive_supertraits.contains(edge)) {
            return Err(invalid("trait direct supertrait edge is duplicated or absent from its closure"));
        }
    }
    if has_closure && surface.direct_supertraits.is_empty() {
        return Err(invalid("trait supertrait closure has no direct edge"));
    }
    for (index, application) in surface.transitive_supertraits.iter().enumerate() {
        validate_trait_ref(application)?;
        if surface.transitive_supertraits[..index].contains(application) {
            return Err(invalid("trait supertrait closure repeats an exact application"));
        }
    }

    if surface.members.windows(2).any(|pair| {
        let previous = &pair[0].requirement;
        let next = &pair[1].requirement;
        (&previous.owner, &previous.selector, previous.side) >= (&next.owner, &next.selector, next.side)
    }) {
        return Err(invalid("trait member requirements must be unique and sorted"));
    }
    for member in &surface.members {
        let expected_side = match member.callable.side {
            StableDispatchSide::Instance => 0,
            StableDispatchSide::Class => 1,
        };
        let owner = &member.requirement.owner;
        if !trait_surface_reaches_owner(surface, owner)
            || member.requirement.selector.is_empty()
            || member.requirement.selector.len() > limits.max_string_bytes
            || member.requirement.side != expected_side
            || !matches!(&member.callable.owner, StableCallableOwnerRef::Declaration(declaration) if declaration == owner)
            || member.callable.selector != member.requirement.selector
            || member.signature.callable != member.callable
            || &member.signature.owner != owner
            || member.signature.selector != member.requirement.selector
            || member.signature.side != expected_side
            || usize::try_from(member.source_member_index).map_or(true, |index| index >= limits.max_semantic_entries_per_family)
            || member.default_present != member.default_source.is_some()
        {
            return Err(invalid("trait member identity, signature, source ordinal, or default state is inconsistent"));
        }
        validate_callable_signature(&member.signature, limits)?;
        validate_trait_source(&member.source, owner)?;
        if let Some(source) = &member.default_source {
            validate_trait_source(source, owner)?;
        }
        match &member.origin {
            TraitRequirementOriginV1::Declared => {
                if owner != &surface.declaration {
                    return Err(invalid("declared trait member belongs to another trait"));
                }
                if let Ok(index) = callable_signatures.binary_search_by(|signature| signature.callable.cmp(&member.callable))
                    && callable_signatures[index] != member.signature
                {
                    return Err(invalid("trait member signature disagrees with the canonical callable signature row"));
                }
            }
            TraitRequirementOriginV1::Inherited { application, additional } => {
                // An inherited contract is specialized to this trait's
                // parameters, so it is deliberately not compared with the
                // owner's canonical callable row.
                if owner == &surface.declaration
                    || &application.declaration != owner
                    || !surface.transitive_supertraits.contains(application)
                    || additional.len() > limits.max_semantic_entries_per_family
                {
                    return Err(invalid("inherited trait member provenance is inconsistent"));
                }
                for (index, contract) in additional.iter().enumerate() {
                    if &contract.application.declaration != owner
                        || contract.application == *application
                        || additional[..index].iter().any(|previous| previous.application == contract.application)
                        || !surface.transitive_supertraits.contains(&contract.application)
                        || contract.signature.callable != member.callable
                        || &contract.signature.owner != owner
                        || contract.signature.selector != member.requirement.selector
                        || contract.signature.side != expected_side
                    {
                        return Err(invalid("inherited trait member application contract is inconsistent"));
                    }
                    validate_callable_signature(&contract.signature, limits)?;
                }
            }
        }
    }

    if surface
        .associated_types
        .windows(2)
        .any(|pair| (&pair[0].requirement.owner, pair[0].requirement.index) >= (&pair[1].requirement.owner, pair[1].requirement.index))
    {
        return Err(invalid("trait associated-type requirements must be unique and sorted"));
    }
    let mut declared_associated_index = 0usize;
    for associated in &surface.associated_types {
        let owner = &associated.requirement.owner;
        let declared = owner == &surface.declaration;
        if !trait_surface_reaches_owner(surface, owner)
            || (declared && usize::try_from(associated.requirement.index).ok() != Some(declared_associated_index))
            || associated.name.is_empty()
            || associated.name.len() > limits.max_string_bytes
        {
            return Err(invalid("trait associated-type identity or name is invalid"));
        }
        declared_associated_index += usize::from(declared);
        validate_trait_source(&associated.source, owner)?;
        match associated.domain {
            TypeMemberDomainV1::Kind { kind } => {
                let index = usize::try_from(kind.0).map_err(|_| invalid("trait associated-type kind index exceeds address space"))?;
                if index >= type_graph.kinds.len() {
                    return Err(invalid("trait associated-type domain references an absent kind"));
                }
            }
            TypeMemberDomainV1::ValueType { ty } => {
                let index = usize::try_from(ty.0).map_err(|_| invalid("trait associated-type type index exceeds address space"))?;
                if index >= type_graph.types.len() {
                    return Err(invalid("trait associated-type domain references an absent type"));
                }
            }
        }
    }
    for diagnostic in &surface.diagnostics {
        validate_trait_surface_diagnostic(diagnostic, &surface.declaration, callable_signatures, type_graph, limits)?;
    }
    Ok(())
}

/// Returns whether `surface` publishes this associated-type requirement,
/// declared or inherited. Rows are sorted by `(owner, index)`.
fn trait_surface_has_associated_type(surface: &TraitSurfaceRecordV1, requirement: &CallableAssociatedTypeRequirementIdentityV1) -> bool {
    surface
        .associated_types
        .binary_search_by(|associated| (&associated.requirement.owner, associated.requirement.index).cmp(&(&requirement.owner, requirement.index)))
        .is_ok()
}

/// Returns whether `owner` may own a requirement of `surface`: the surface
/// trait itself or a trait in its persisted supertrait closure.
fn trait_surface_reaches_owner(surface: &TraitSurfaceRecordV1, owner: &StableDeclarationRef) -> bool {
    owner == &surface.declaration || surface.transitive_supertraits.iter().any(|parent| &parent.declaration == owner)
}

// `validate_trait_surface` establishes this key order before witness and
// derived-rule validation use the lookup.
fn find_trait_surface_member<'a>(surface: &'a TraitSurfaceRecordV1, requirement: &CallableRequirementIdentityV1) -> Option<&'a TraitSurfaceMemberV1> {
    surface
        .members
        .binary_search_by(|member| {
            (&member.requirement.owner, member.requirement.selector.as_ref(), member.requirement.side).cmp(&(
                &requirement.owner,
                requirement.selector.as_ref(),
                requirement.side,
            ))
        })
        .ok()
        .map(|index| &surface.members[index])
}

fn validate_witness_plan(
    witness: &WitnessPlanV1,
    trait_surfaces: &[TraitSurfaceRecordV1],
    callable_signatures: &[CallableSignatureRecordV1],
    type_graph: &TypeGraphV1,
    limits: &ValidationLimits,
    allocations: &mut AllocationBudget,
) -> Result<(), ArtifactError> {
    use CallableConformanceCompletenessV1 as Completeness;
    use CallableConformanceFailureV1 as Failure;
    use CallableRequirementSelectionV1 as Selection;

    let Some(trait_surface) = trait_surfaces
        .binary_search_by(|surface| surface.declaration.cmp(&witness.trait_ref_template.declaration))
        .ok()
        .map(|index| &trait_surfaces[index])
    else {
        // A package may implement a trait published by an upstream artifact;
        // that surface is checked when the package composes over its prefix.
        if witness.trait_ref_template.declaration.module.project != witness.head_id.source_impl.module.project {
            return Ok(());
        }
        return Err(invalid("witness plan references an absent trait surface"));
    };
    let type_index = |ty: crate::semantic::type_store::ArtifactTypeId| -> Result<usize, ArtifactError> {
        let index = usize::try_from(ty.0).map_err(|_| invalid("witness type index exceeds address space"))?;
        if index >= type_graph.types.len() {
            return Err(invalid("witness references an absent type"));
        }
        Ok(index)
    };
    type_index(witness.target_template)?;
    for ty in &witness.trait_ref_template.arguments {
        type_index(*ty)?;
    }
    if let Some(signature) = &witness.generic_signature {
        if signature.parameters.len() > limits.max_semantic_entries_per_family
            || signature.constraints.len() > limits.max_semantic_entries_per_family
            || signature.parameters.len() != signature.parameter_modes.len()
            || !matches!(
                &signature.owner,
                crate::semantic::type_store::ParameterOwnerV1::Impl { owner } if owner == &witness.head_id.source_impl
            )
            || signature.parameters.iter().any(|parameter| {
                usize::try_from(parameter.0)
                    .ok()
                    .and_then(|index| type_graph.parameters.get(index))
                    .is_none_or(|parameter| parameter.owner != signature.owner)
            })
        {
            return Err(invalid("witness generic signature is malformed or exceeds its limits"));
        }
    }
    if witness.requirement_views.len() > limits.max_semantic_entries_per_family
        || witness.requirements.len() > limits.max_semantic_entries_per_family
        || witness.associated_type_plan.bindings.len() > limits.max_semantic_entries_per_family
        || witness.associated_type_plan.failures.len() > limits.max_semantic_entries_per_family
        || witness.associated_type_plan.diagnostics.len() > limits.max_semantic_entries_per_family
        || witness.diagnostics.len() > limits.max_semantic_entries_per_family
        || witness.conformance_evidence.len() > limits.max_semantic_entries_per_family
    {
        return Err(invalid("witness plan exceeds a semantic entry limit"));
    }
    if witness.requirement_views.windows(2).any(|pair| {
        (&pair[0].requirement.owner, &pair[0].requirement.selector, pair[0].requirement.side)
            >= (&pair[1].requirement.owner, &pair[1].requirement.selector, pair[1].requirement.side)
    }) || witness.requirements.windows(2).any(|pair| {
        (&pair[0].requirement.owner, &pair[0].requirement.selector, pair[0].requirement.side)
            >= (&pair[1].requirement.owner, &pair[1].requirement.selector, pair[1].requirement.side)
    }) {
        return Err(invalid("witness requirement views and selections must be unique and canonically ordered"));
    }

    let find_member = |requirement: &CallableRequirementIdentityV1| find_trait_surface_member(trait_surface, requirement);
    for view in &witness.requirement_views {
        let identity = &view.requirement;
        if !trait_surface_reaches_owner(trait_surface, &identity.owner)
            || identity.selector.is_empty()
            || identity.selector.len() > limits.max_string_bytes
            || identity.side > 1
            || !is_canonical_requirement_selector(&identity.selector)
        {
            return Err(invalid("witness requirement view identity is invalid"));
        }
        let member = find_member(identity).ok_or_else(|| invalid("witness requirement view is absent from the imported trait surface"))?;
        if view.callable != member.callable
            || view.signature.callable != view.callable
            || view.signature.owner != identity.owner
            || view.signature.selector != identity.selector
            || view.signature.side != identity.side
            || view.default_callable.is_some() != member.default_present
            || (view.default_callable.is_some() && view.default_callable.as_ref() != Some(&member.callable))
        {
            return Err(invalid("witness requirement view disagrees with its canonical trait member"));
        }
        validate_callable_signature(&view.signature, limits)?;
        if let Some(default) = &view.default_callable
            && callable_signatures.binary_search_by(|signature| signature.callable.cmp(default)).is_err()
        {
            return Err(invalid("witness requirement view references an absent default callable"));
        }
    }

    let selection_context = WitnessSelectionValidationContext {
        witness_impl: &witness.head_id.source_impl,
        callable_signatures,
        type_graph,
        limits,
    };
    for entry in &witness.requirements {
        let identity = &entry.requirement;
        if !trait_surface_reaches_owner(trait_surface, &identity.owner)
            || identity.selector.is_empty()
            || identity.selector.len() > limits.max_string_bytes
            || identity.side > 1
            || !is_canonical_requirement_selector(&identity.selector)
        {
            return Err(invalid("witness requirement selection identity is invalid"));
        }
        let member = find_member(identity).ok_or_else(|| invalid("witness selection is absent from the imported trait surface"))?;
        validate_witness_selection(&entry.selection, identity, member, &selection_context, 0)?;
    }

    let associated_plan = &witness.associated_type_plan;
    if associated_plan.impl_id != witness.head_id.source_impl
        || associated_plan
            .bindings
            .windows(2)
            .any(|pair| (&pair[0].requirement.owner, pair[0].requirement.index) >= (&pair[1].requirement.owner, pair[1].requirement.index))
    {
        return Err(invalid("witness associated-type plan owner or binding order is invalid"));
    }
    for binding in &associated_plan.bindings {
        if !trait_surface_reaches_owner(trait_surface, &binding.requirement.owner)
            || binding.source_impl != witness.head_id.source_impl
            || binding.source.range.start > binding.source.range.end
            || !trait_surface_has_associated_type(trait_surface, &binding.requirement)
        {
            return Err(invalid("witness associated-type binding has an invalid owner, source, or requirement"));
        }
        if let CallableAssociatedTypeBindingValueV1::Type { ty } = binding.value {
            type_index(ty)?;
        }
    }
    for failure in &associated_plan.failures {
        if failure.name.len() > limits.max_string_bytes
            || failure.reason.len() > limits.max_string_bytes
            || failure.source.range.start > failure.source.range.end
            || failure.requirement.as_ref().is_some_and(|requirement| {
                !trait_surface_reaches_owner(trait_surface, &requirement.owner) || !trait_surface_has_associated_type(trait_surface, requirement)
            })
        {
            return Err(invalid("witness associated-type failure is malformed"));
        }
    }
    for diagnostic in associated_plan.diagnostics.iter().chain(&witness.diagnostics) {
        validate_witness_diagnostic(diagnostic, callable_signatures, type_graph, limits)?;
    }
    validate_witness_evidence_graph(witness, limits, allocations)?;

    match &witness.completeness {
        Completeness::Complete | Completeness::Cancelled => {}
        Completeness::Incomplete { failures } => {
            if failures.len() > limits.max_semantic_entries_per_family {
                return Err(invalid("witness completeness failure count exceeds its limit"));
            }
            for failure in failures {
                match failure {
                    Failure::Behavioral { requirement, reason } => {
                        if !trait_surface_reaches_owner(trait_surface, &requirement.owner)
                            || requirement.selector.is_empty()
                            || requirement.selector.len() > limits.max_string_bytes
                            || requirement.side > 1
                            || !is_canonical_requirement_selector(&requirement.selector)
                            || reason.len() > limits.max_string_bytes
                            || find_member(requirement).is_none()
                        {
                            return Err(invalid("behavioral witness failure has an invalid requirement"));
                        }
                    }
                    Failure::AssociatedType { failure } => {
                        if failure.name.len() > limits.max_string_bytes
                            || failure.reason.len() > limits.max_string_bytes
                            || failure.source.range.start > failure.source.range.end
                            || failure.requirement.as_ref().is_some_and(|requirement| {
                                !trait_surface_reaches_owner(trait_surface, &requirement.owner)
                                    || !trait_surface_has_associated_type(trait_surface, requirement)
                            })
                        {
                            return Err(invalid("associated-type witness failure is malformed"));
                        }
                    }
                }
            }
        }
        Completeness::Unknown { .. } => {}
        Completeness::Blocked { reason } => validate_callable_block_reason(reason, type_graph, limits)?,
        Completeness::Dynamic { reason } if reason.len() > limits.max_string_bytes => return Err(invalid("witness dynamic reason exceeds its string limit")),
        Completeness::Dynamic { .. } => {}
        Completeness::BudgetExceeded { .. } => {}
        Completeness::InternalFailure { message } if message.len() > limits.max_string_bytes => {
            return Err(invalid("witness internal-failure message exceeds its string limit"));
        }
        Completeness::InternalFailure { .. } => {}
    }

    let mut selected_index = 0usize;
    for entry in &witness.requirements {
        let callable = match &entry.selection {
            Selection::ConformanceCallable { callable } | Selection::InherentCallable { callable, .. } | Selection::TraitDefault { callable } => Some(callable),
            _ => None,
        };
        if let Some(callable) = callable {
            if witness.ordered_selected_callables.get(selected_index) != Some(callable) {
                return Err(invalid("witness selected-callable order does not match its requirement selections"));
            }
            selected_index += 1;
        }
    }
    if selected_index != witness.ordered_selected_callables.len()
        || compute_portable_witness_layout_fingerprint(&witness.ordered_selected_callables) != witness.slot_layout_fingerprint
    {
        return Err(invalid("witness selected-callable layout does not match its requirement selections"));
    }
    Ok(())
}

fn validate_derived_conformance_rule(
    record: &DerivedConformanceRuleRecordV1,
    trait_surfaces: &[TraitSurfaceRecordV1],
    callable_signatures: &[CallableSignatureRecordV1],
    type_graph: &TypeGraphV1,
    limits: &ValidationLimits,
    allocations: &mut AllocationBudget,
) -> Result<(), ArtifactError> {
    let rule = &record.rule;
    let Some(trait_surface) = trait_surfaces
        .binary_search_by(|surface| surface.declaration.cmp(&rule.trait_ref.declaration))
        .ok()
        .map(|index| &trait_surfaces[index])
    else {
        // Upstream trait surfaces are checked during prefix composition.
        if rule.trait_ref.declaration.module.project != rule.head_id.source_impl.module.project {
            return Ok(());
        }
        return Err(invalid("derived conformance rule references an absent trait surface"));
    };
    let type_index = |ty: ArtifactTypeId| -> Result<usize, ArtifactError> {
        let index = usize::try_from(ty.0).map_err(|_| invalid("derived rule type index exceeds address space"))?;
        if index >= type_graph.types.len() {
            return Err(invalid("derived rule references an absent type"));
        }
        Ok(index)
    };
    if rule.source_module != rule.head_id.source_impl.module
        || rule.source.range.start > rule.source.range.end
        || rule.requirement_views.len() > limits.max_semantic_entries_per_family
        || rule.requirements.len() > limits.max_semantic_entries_per_family
        || rule.associated_type_plan.bindings.len() > limits.max_semantic_entries_per_family
        || rule.associated_type_plan.failures.len() > limits.max_semantic_entries_per_family
        || rule.associated_type_plan.diagnostics.len() > limits.max_semantic_entries_per_family
        || record.conformance_evidence.len() > limits.max_semantic_entries_per_family
    {
        return Err(invalid("derived conformance rule is malformed or exceeds its limits"));
    }
    type_index(rule.target_template)?;
    let parameter_index = usize::try_from(rule.target_parameter.0).map_err(|_| invalid("derived rule target parameter exceeds address space"))?;
    if type_graph.parameters.get(parameter_index).is_none_or(
        |parameter| !matches!(&parameter.owner, crate::semantic::type_store::ParameterOwnerV1::Impl { owner } if owner == &rule.head_id.source_impl),
    ) {
        return Err(invalid("derived rule target parameter is not owned by its implementation"));
    }
    for argument in &rule.trait_ref.arguments {
        type_index(*argument)?;
    }
    let signature = &rule.generic_signature;
    if !matches!(&signature.owner, crate::semantic::type_store::ParameterOwnerV1::Impl { owner } if owner == &rule.head_id.source_impl)
        || signature.parameters.len() > limits.max_semantic_entries_per_family
        || signature.constraints.len() > limits.max_semantic_entries_per_family
        || signature.parameters.len() != signature.parameter_modes.len()
        || signature.parameters.iter().any(|parameter| {
            usize::try_from(parameter.0)
                .ok()
                .and_then(|index| type_graph.parameters.get(index))
                .is_none_or(|parameter| parameter.owner != signature.owner)
        })
    {
        return Err(invalid("derived rule generic signature is malformed or exceeds its limits"));
    }

    if rule.requirement_views.windows(2).any(|pair| {
        (&pair[0].requirement.owner, &pair[0].requirement.selector, pair[0].requirement.side)
            >= (&pair[1].requirement.owner, &pair[1].requirement.selector, pair[1].requirement.side)
    }) || rule.requirements.windows(2).any(|pair| {
        (&pair[0].requirement.owner, &pair[0].requirement.selector, pair[0].requirement.side)
            >= (&pair[1].requirement.owner, &pair[1].requirement.selector, pair[1].requirement.side)
    }) {
        return Err(invalid("derived rule requirement owners must be unique and canonically ordered"));
    }
    let find_member = |requirement: &CallableRequirementIdentityV1| find_trait_surface_member(trait_surface, requirement);
    for view in &rule.requirement_views {
        let identity = &view.requirement;
        if !trait_surface_reaches_owner(trait_surface, &identity.owner)
            || identity.selector.is_empty()
            || identity.selector.len() > limits.max_string_bytes
            || identity.side > 1
            || !is_canonical_requirement_selector(&identity.selector)
        {
            return Err(invalid("derived rule requirement view identity is invalid"));
        }
        let member = find_member(identity).ok_or_else(|| invalid("derived rule requirement view is absent from its trait surface"))?;
        if view.callable != member.callable
            || view.signature.callable != view.callable
            || view.signature.owner != identity.owner
            || view.signature.selector != identity.selector
            || view.signature.side != identity.side
            || view.default_callable.is_some() != member.default_present
            || (view.default_callable.is_some() && view.default_callable.as_ref() != Some(&member.callable))
        {
            return Err(invalid("derived rule requirement view disagrees with its canonical trait member"));
        }
        validate_callable_signature(&view.signature, limits)?;
    }
    let selection_context = WitnessSelectionValidationContext {
        witness_impl: &rule.head_id.source_impl,
        callable_signatures,
        type_graph,
        limits,
    };
    for entry in &rule.requirements {
        let identity = &entry.requirement;
        if !trait_surface_reaches_owner(trait_surface, &identity.owner)
            || identity.selector.is_empty()
            || identity.selector.len() > limits.max_string_bytes
            || identity.side > 1
            || !is_canonical_requirement_selector(&identity.selector)
        {
            return Err(invalid("derived rule requirement selection identity is invalid"));
        }
        let member = find_member(identity).ok_or_else(|| invalid("derived rule selection is absent from its trait surface"))?;
        validate_witness_selection(&entry.selection, identity, member, &selection_context, 0)?;
    }

    let associated = &rule.associated_type_plan;
    if associated.impl_id != rule.head_id.source_impl
        || associated
            .bindings
            .windows(2)
            .any(|pair| (&pair[0].requirement.owner, pair[0].requirement.index) >= (&pair[1].requirement.owner, pair[1].requirement.index))
    {
        return Err(invalid("derived rule associated-type plan owner or binding order is invalid"));
    }
    for binding in &associated.bindings {
        if !trait_surface_reaches_owner(trait_surface, &binding.requirement.owner)
            || binding.source_impl != rule.head_id.source_impl
            || binding.source.range.start > binding.source.range.end
            || !trait_surface_has_associated_type(trait_surface, &binding.requirement)
        {
            return Err(invalid("derived rule associated-type binding has an invalid owner, source, or requirement"));
        }
        if let CallableAssociatedTypeBindingValueV1::Type { ty } = binding.value {
            type_index(ty)?;
        }
    }
    for failure in &associated.failures {
        if failure.name.len() > limits.max_string_bytes
            || failure.reason.len() > limits.max_string_bytes
            || failure.source.range.start > failure.source.range.end
            || failure.requirement.as_ref().is_some_and(|requirement| {
                !trait_surface_reaches_owner(trait_surface, &requirement.owner) || !trait_surface_has_associated_type(trait_surface, requirement)
            })
        {
            return Err(invalid("derived rule associated-type failure is malformed"));
        }
    }
    for diagnostic in &associated.diagnostics {
        validate_witness_diagnostic(diagnostic, callable_signatures, type_graph, limits)?;
    }
    validate_callable_evidence_graph(&rule.requirements, &record.conformance_evidence, limits, allocations)
}

fn is_canonical_requirement_selector(selector: &str) -> bool {
    telos_common::selector::is_canonical_exact_selector(selector)
}

struct WitnessSelectionValidationContext<'a> {
    witness_impl: &'a StableImplRef,
    callable_signatures: &'a [CallableSignatureRecordV1],
    type_graph: &'a TypeGraphV1,
    limits: &'a ValidationLimits,
}

fn validate_witness_selection(
    selection: &CallableRequirementSelectionV1,
    requirement: &CallableRequirementIdentityV1,
    member: &TraitSurfaceMemberV1,
    context: &WitnessSelectionValidationContext<'_>,
    depth: usize,
) -> Result<(), ArtifactError> {
    if depth > context.limits.max_recursion_depth {
        return Err(invalid("witness selection fallback exceeds its depth limit"));
    }
    let callable_valid = |callable: &StableCallableRef| {
        callable.selector.split('\u{1f}').next().unwrap_or_default() == &*requirement.selector
            && callable.side == member.callable.side
            && context
                .callable_signatures
                .binary_search_by(|signature| signature.callable.cmp(callable))
                .is_ok()
    };
    match selection {
        CallableRequirementSelectionV1::ConformanceCallable { callable } => {
            if !matches!(&callable.owner, StableCallableOwnerRef::Conformance(owner) if owner == context.witness_impl) || !callable_valid(callable) {
                return Err(invalid("conformance witness selection references a callable owned by another implementation"));
            }
        }
        CallableRequirementSelectionV1::InherentCallable { callable, .. } => {
            if !callable_valid(callable) {
                return Err(invalid("witness selection references an absent or mismatched callable"));
            }
            if let CallableRequirementSelectionV1::InherentCallable {
                conditional_impl,
                applicability,
                ..
            } = selection
                && conditional_impl
                    .as_ref()
                    .is_some_and(|impl_id| applicability.as_ref().is_some_and(|row| row.impl_id != *impl_id))
            {
                return Err(invalid("witness inherent applicability belongs to another implementation"));
            }
            if let CallableRequirementSelectionV1::InherentCallable { applicability: Some(row), .. } = selection {
                validate_witness_specialization(row, context.type_graph, context.limits)?;
            }
        }
        CallableRequirementSelectionV1::TraitDefault { callable } => {
            if !member.default_present || callable != &member.callable || !callable_valid(callable) {
                return Err(invalid("witness trait-default selection disagrees with the trait surface"));
            }
        }
        CallableRequirementSelectionV1::DataComponent { index, specialized_type, .. } => {
            if usize::try_from(specialized_type.0).map_or(true, |index| index >= context.type_graph.types.len())
                || *index >= context.limits.max_semantic_entries_per_family as u32
            {
                return Err(invalid("witness data-component selection has an invalid type or index"));
            }
        }
        CallableRequirementSelectionV1::ConditionalInherent { candidate, pending, fallback } => {
            if candidate.callable.selector != requirement.selector
                || candidate.callable.side != member.callable.side
                || candidate.signature.callable != candidate.callable
                || candidate.owner != candidate.signature.owner
                || context
                    .callable_signatures
                    .binary_search_by(|signature| signature.callable.cmp(&candidate.callable))
                    .is_err()
            {
                return Err(invalid("conditional inherent witness candidate is malformed"));
            }
            validate_callable_signature(&candidate.signature, context.limits)?;
            if let Some(applicability) = &candidate.applicability {
                validate_witness_specialization(applicability, context.type_graph, context.limits)?;
            }
            if let Some(domain) = &candidate.conditional_domain {
                if candidate.conditional_impl.as_ref() != Some(&domain.impl_id)
                    || usize::try_from(domain.head_type.0).map_or(true, |index| index >= context.type_graph.types.len())
                    || domain.constraints.len() > context.limits.max_semantic_entries_per_family
                {
                    return Err(invalid("conditional inherent witness domain is inconsistent"));
                }
            }
            if let CallableConformanceCompletenessV1::Blocked { reason } = pending {
                validate_callable_block_reason(reason, context.type_graph, context.limits)?;
            }
            if let Some(fallback) = fallback {
                validate_witness_selection(fallback, requirement, member, context, depth + 1)?;
            }
        }
    }
    Ok(())
}

fn compute_portable_witness_layout_fingerprint(callables: &[StableCallableRef]) -> [u8; 32] {
    let mut digest = [0u8; 32];
    for (index, callable) in callables.iter().enumerate() {
        for (byte_index, byte) in callable.selector.as_bytes().iter().enumerate() {
            digest[byte_index % 32] ^= byte.wrapping_add(index as u8);
        }
    }
    digest
}

fn witness_push_evidence_edge(
    nodes: &[CallableConformanceEvidenceNodeV1],
    edges: &mut Vec<(usize, usize)>,
    from: usize,
    ordinal: u32,
    expected_kind: Option<u8>,
) -> Result<(), ArtifactError> {
    let index = usize::try_from(ordinal).map_err(|_| invalid("witness evidence ordinal exceeds address space"))?;
    let node = nodes.get(index).ok_or_else(|| invalid("witness evidence reference is out of range"))?;
    if expected_kind.is_some_and(|expected| callable_evidence_kind(node) != expected) {
        return Err(invalid("witness evidence reference has the wrong node kind"));
    }
    edges.push((from, index));
    Ok(())
}

fn validate_witness_evidence_reference(nodes: &[CallableConformanceEvidenceNodeV1], ordinal: u32, expected_kind: Option<u8>) -> Result<(), ArtifactError> {
    let index = usize::try_from(ordinal).map_err(|_| invalid("witness evidence ordinal exceeds address space"))?;
    let node = nodes.get(index).ok_or_else(|| invalid("witness evidence reference is out of range"))?;
    if expected_kind.is_some_and(|expected| callable_evidence_kind(node) != expected) {
        return Err(invalid("witness evidence reference has the wrong node kind"));
    }
    Ok(())
}

fn validate_witness_specialization_references(
    nodes: &[CallableConformanceEvidenceNodeV1],
    specialization: &CallableInherentImplSpecializationV1,
) -> Result<(), ArtifactError> {
    if let Some(bindings) = &specialization.conformance_provenance {
        for binding in bindings {
            let (ordinal, expected) = match &binding.source {
                CallableGenericCallConformanceSourceV1::Exact { evidence } => (Some(*evidence), Some(0)),
                CallableGenericCallConformanceSourceV1::Forwarded { .. } => (None, None),
                CallableGenericCallConformanceSourceV1::Derived { evidence } => (Some(*evidence), Some(2)),
                CallableGenericCallConformanceSourceV1::CompilerDerived { evidence } => (Some(*evidence), Some(3)),
            };
            if let Some(ordinal) = ordinal {
                validate_witness_evidence_reference(nodes, ordinal, expected)?;
            }
        }
    }
    Ok(())
}

fn validate_witness_selection_references(
    nodes: &[CallableConformanceEvidenceNodeV1],
    selection: &CallableRequirementSelectionV1,
    depth: usize,
    limit: usize,
) -> Result<(), ArtifactError> {
    if depth > limit {
        return Err(invalid("witness selection nesting exceeds its limit"));
    }
    match selection {
        CallableRequirementSelectionV1::InherentCallable { applicability, .. } => {
            if let Some(applicability) = applicability {
                validate_witness_specialization_references(nodes, applicability)?;
            }
        }
        CallableRequirementSelectionV1::ConditionalInherent { candidate, fallback, .. } => {
            if let Some(applicability) = &candidate.applicability {
                validate_witness_specialization_references(nodes, applicability)?;
            }
            if let Some(fallback) = fallback {
                validate_witness_selection_references(nodes, fallback, depth + 1, limit)?;
            }
        }
        CallableRequirementSelectionV1::ConformanceCallable { .. }
        | CallableRequirementSelectionV1::DataComponent { .. }
        | CallableRequirementSelectionV1::TraitDefault { .. } => {}
    }
    Ok(())
}

fn collect_witness_selection_evidence_edges(
    nodes: &[CallableConformanceEvidenceNodeV1],
    edges: &mut Vec<(usize, usize)>,
    from: usize,
    selection: &CallableRequirementSelectionV1,
    depth: usize,
    limit: usize,
) -> Result<(), ArtifactError> {
    if depth > limit {
        return Err(invalid("witness selection nesting exceeds its limit"));
    }
    let mut collect_specialization = |specialization: &CallableInherentImplSpecializationV1| -> Result<(), ArtifactError> {
        if let Some(bindings) = &specialization.conformance_provenance {
            for binding in bindings {
                let (ordinal, expected) = match &binding.source {
                    CallableGenericCallConformanceSourceV1::Exact { evidence } => (Some(*evidence), Some(0)),
                    CallableGenericCallConformanceSourceV1::Forwarded { .. } => (None, None),
                    CallableGenericCallConformanceSourceV1::Derived { evidence } => (Some(*evidence), Some(2)),
                    CallableGenericCallConformanceSourceV1::CompilerDerived { evidence } => (Some(*evidence), Some(3)),
                };
                if let Some(ordinal) = ordinal {
                    witness_push_evidence_edge(nodes, edges, from, ordinal, expected)?;
                }
            }
        }
        Ok(())
    };
    match selection {
        CallableRequirementSelectionV1::InherentCallable { applicability, .. } => {
            if let Some(applicability) = applicability {
                collect_specialization(applicability)?;
            }
        }
        CallableRequirementSelectionV1::ConditionalInherent { candidate, fallback, .. } => {
            if let Some(applicability) = &candidate.applicability {
                collect_specialization(applicability)?;
            }
            if let Some(fallback) = fallback {
                collect_witness_selection_evidence_edges(nodes, edges, from, fallback, depth + 1, limit)?;
            }
        }
        CallableRequirementSelectionV1::ConformanceCallable { .. }
        | CallableRequirementSelectionV1::DataComponent { .. }
        | CallableRequirementSelectionV1::TraitDefault { .. } => {}
    }
    Ok(())
}

fn validate_witness_evidence_graph(witness: &WitnessPlanV1, limits: &ValidationLimits, allocations: &mut AllocationBudget) -> Result<(), ArtifactError> {
    validate_callable_evidence_graph(&witness.requirements, &witness.conformance_evidence, limits, allocations)
}

fn validate_callable_evidence_graph(
    requirements: &[CallableRequirementSelectionEntryV1],
    nodes: &[CallableConformanceEvidenceNodeV1],
    limits: &ValidationLimits,
    allocations: &mut AllocationBudget,
) -> Result<(), ArtifactError> {
    let node_count = nodes.len();
    let mut edge_count = 0usize;
    for entry in requirements {
        validate_witness_selection_references(nodes, &entry.selection, 0, limits.max_recursion_depth)?;
    }
    for node in nodes {
        let additional = match node {
            CallableConformanceEvidenceNodeV1::Exact { evidence } => {
                let mut count = evidence.trait_header_conformance_proofs.as_ref().map_or(0, Vec::len);
                for entry in &evidence.requirements {
                    count = count
                        .checked_add(count_callable_requirement_selection_edges(&entry.selection, 0, limits.max_recursion_depth)?)
                        .ok_or_else(|| invalid("witness evidence edge count overflow"))?;
                }
                count
            }
            CallableConformanceEvidenceNodeV1::Derived { evidence } => {
                let origin = usize::from(matches!(&evidence.origin, CallableDerivedConformanceOriginV1::ConditionalSource { .. }));
                let nested = evidence
                    .nested
                    .iter()
                    .filter(|edge| matches!(edge, CallableNestedGenericEvidenceV1::Conformance { .. }))
                    .count();
                let rule = match &evidence.origin {
                    CallableDerivedConformanceOriginV1::GuardedRule { rule, .. } => {
                        let mut count = 0usize;
                        for entry in &rule.requirements {
                            count = count
                                .checked_add(count_callable_requirement_selection_edges(&entry.selection, 0, limits.max_recursion_depth)?)
                                .ok_or_else(|| invalid("witness evidence edge count overflow"))?;
                        }
                        count
                    }
                    CallableDerivedConformanceOriginV1::ConditionalSource { .. } => 0,
                };
                origin
                    .checked_add(nested)
                    .and_then(|count| count.checked_add(rule))
                    .ok_or_else(|| invalid("witness evidence edge count overflow"))?
            }
            CallableConformanceEvidenceNodeV1::Assumed { .. } | CallableConformanceEvidenceNodeV1::CompilerDerived { .. } => 0,
        };
        edge_count = edge_count
            .checked_add(additional)
            .ok_or_else(|| invalid("witness evidence edge count overflow"))?;
    }
    if edge_count > limits.max_semantic_entries_per_family {
        return Err(invalid("witness evidence edge count exceeds its limit"));
    }
    let mut edges = allocations.vector::<(usize, usize)>(edge_count).map_err(allocation_error)?;
    for (from, node) in nodes.iter().enumerate() {
        match node {
            CallableConformanceEvidenceNodeV1::Exact { evidence } => {
                if let Some(proofs) = &evidence.trait_header_conformance_proofs {
                    for proof in proofs {
                        witness_push_evidence_edge(nodes, &mut edges, from, proof.evidence, None)?;
                    }
                }
                for entry in &evidence.requirements {
                    collect_witness_selection_evidence_edges(nodes, &mut edges, from, &entry.selection, 0, limits.max_recursion_depth)?;
                }
            }
            CallableConformanceEvidenceNodeV1::Derived { evidence } => {
                if let CallableDerivedConformanceOriginV1::ConditionalSource { exact_source } = evidence.origin {
                    witness_push_evidence_edge(nodes, &mut edges, from, exact_source, Some(0))?;
                }
                if let CallableDerivedConformanceOriginV1::GuardedRule { rule, .. } = &evidence.origin {
                    for entry in &rule.requirements {
                        collect_witness_selection_evidence_edges(nodes, &mut edges, from, &entry.selection, 0, limits.max_recursion_depth)?;
                    }
                }
                for nested in &evidence.nested {
                    if let CallableNestedGenericEvidenceV1::Conformance { evidence } = nested {
                        witness_push_evidence_edge(nodes, &mut edges, from, *evidence, None)?;
                    }
                }
            }
            CallableConformanceEvidenceNodeV1::Assumed { .. } | CallableConformanceEvidenceNodeV1::CompilerDerived { .. } => {}
        }
    }
    if edges.len() != edge_count {
        return Err(invalid("witness evidence edge accounting mismatch"));
    }
    edges.sort_unstable();
    let mut offsets = allocations
        .vector::<usize>(node_count.checked_add(1).ok_or_else(|| invalid("witness evidence node count overflow"))?)
        .map_err(allocation_error)?;
    offsets.resize(node_count + 1, 0);
    let mut indegree = allocations.vector::<usize>(node_count).map_err(allocation_error)?;
    indegree.resize(node_count, 0);
    for &(from, to) in &edges {
        offsets[from + 1] = offsets[from + 1]
            .checked_add(1)
            .ok_or_else(|| invalid("witness evidence out-degree overflow"))?;
        indegree[to] = indegree[to].checked_add(1).ok_or_else(|| invalid("witness evidence in-degree overflow"))?;
    }
    for index in 1..offsets.len() {
        offsets[index] = offsets[index]
            .checked_add(offsets[index - 1])
            .ok_or_else(|| invalid("witness evidence adjacency overflow"))?;
    }
    let mut queue = allocations.vector::<usize>(node_count).map_err(allocation_error)?;
    let mut ready = allocations.vector::<usize>(node_count).map_err(allocation_error)?;
    for (node, degree) in indegree.iter().enumerate() {
        if *degree == 0 {
            ready.push(node);
        }
    }
    while let Some(node) = ready.pop() {
        queue.push(node);
        for &(_, target) in &edges[offsets[node]..offsets[node + 1]] {
            indegree[target] -= 1;
            if indegree[target] == 0 {
                ready.push(target);
            }
        }
    }
    if queue.len() != node_count {
        return Err(invalid("witness conformance evidence graph contains a cycle"));
    }
    Ok(())
}

fn validate_witness_specialization(
    specialization: &CallableInherentImplSpecializationV1,
    type_graph: &TypeGraphV1,
    limits: &ValidationLimits,
) -> Result<(), ArtifactError> {
    for ty in [specialization.receiver, specialization.owner_view] {
        if usize::try_from(ty.0).map_or(true, |index| index >= type_graph.types.len()) {
            return Err(invalid("inherent specialization references an absent type"));
        }
    }
    if specialization.bindings.windows(2).any(|pair| pair[0].parameter >= pair[1].parameter)
        || specialization
            .environment
            .bindings
            .windows(2)
            .any(|pair| pair[0].parameter >= pair[1].parameter)
    {
        return Err(invalid("inherent specialization bindings are not canonical"));
    }
    for binding in &specialization.bindings {
        if usize::try_from(binding.parameter.0).map_or(true, |index| index >= type_graph.parameters.len())
            || usize::try_from(binding.ty.0).map_or(true, |index| index >= type_graph.types.len())
        {
            return Err(invalid("inherent specialization binding references an absent identity"));
        }
    }
    for binding in &specialization.environment.bindings {
        if usize::try_from(binding.parameter.0).map_or(true, |index| index >= type_graph.parameters.len()) {
            return Err(invalid("inherent specialization environment references an absent parameter"));
        }
    }
    if let Some(provenance) = &specialization.conformance_provenance {
        if provenance.len() > limits.max_semantic_entries_per_family {
            return Err(invalid("inherent specialization conformance provenance exceeds its limit"));
        }
    }
    Ok(())
}

fn is_valid_diagnostic_explanation_callable(callable: &StableCallableRef, callable_signatures: &[CallableSignatureRecordV1]) -> bool {
    callable_signatures.binary_search_by(|signature| signature.callable.cmp(callable)).is_ok()
        || (callable.side == StableDispatchSide::Instance && {
            callable_signatures
                .binary_search_by(|signature| {
                    (&signature.callable.owner, signature.callable.side, &signature.callable.selector).cmp(&(
                        &callable.owner,
                        StableDispatchSide::Class,
                        &callable.selector,
                    ))
                })
                .is_ok_and(|idx| callable_signatures[idx].declared_return.basis == crate::semantic::aggregates::DeclaredTypeBasisV1::ConstructorSemantics)
        })
        || callable.owner.try_declaration().is_some_and(|owner| owner.is_synthetic_main())
}

fn validate_witness_diagnostic(
    diagnostic: &CallableEvidenceDiagnosticV1,
    callable_signatures: &[CallableSignatureRecordV1],
    type_graph: &TypeGraphV1,
    limits: &ValidationLimits,
) -> Result<(), ArtifactError> {
    if diagnostic.code.is_empty()
        || diagnostic.code.len() > limits.max_string_bytes
        || diagnostic.message.len() > limits.max_string_bytes
        || diagnostic.primary.range != diagnostic.primary_range
        || diagnostic.primary_range.start > diagnostic.primary_range.end
        || diagnostic.labels.len() > limits.max_semantic_entries_per_family
        || diagnostic.notes.len() > limits.max_semantic_entries_per_family
        || diagnostic.helps.len() > limits.max_semantic_entries_per_family
        || diagnostic.guidance.len() > limits.max_semantic_entries_per_family
        || diagnostic.explanations.len() > limits.max_semantic_entries_per_family
        || diagnostic.fixes.len() > limits.max_semantic_entries_per_family
    {
        return Err(invalid("witness diagnostic is malformed or exceeds its limits"));
    }
    if diagnostic
        .notes
        .iter()
        .chain(&diagnostic.helps)
        .any(|text| text.len() > limits.max_string_bytes)
    {
        return Err(invalid("witness diagnostic text exceeds its string limit"));
    }
    for label in &diagnostic.labels {
        if label.message.len() > limits.max_string_bytes || label.source.range.start > label.source.range.end || label.range.start > label.range.end {
            return Err(invalid("witness diagnostic label is malformed"));
        }
    }
    for explanation in &diagnostic.explanations {
        if !is_valid_diagnostic_explanation_callable(&explanation.callable, callable_signatures) {
            return Err(invalid(format!(
                "witness diagnostic (code={}, labels={:?}) explanation references an absent callable: {:?}",
                diagnostic.code, diagnostic.labels, explanation.callable
            )));
        }
    }
    for diagnostic in [diagnostic] {
        for guidance in &diagnostic.guidance {
            match guidance {
                CallableEvidenceDiagnosticGuidanceV1::ChangeAnnotation { range, ty }
                | CallableEvidenceDiagnosticGuidanceV1::EstablishTypeEvidence { range, expected: Some(ty) } => {
                    if range.start > range.end || usize::try_from(ty.0).map_or(true, |index| index >= type_graph.types.len()) {
                        return Err(invalid("witness diagnostic guidance references an absent type or inverted range"));
                    }
                }
                CallableEvidenceDiagnosticGuidanceV1::SupplyAssignableValue { expected } => {
                    if usize::try_from(expected.0).map_or(true, |index| index >= type_graph.types.len()) {
                        return Err(invalid("witness diagnostic guidance references an absent type"));
                    }
                }
                CallableEvidenceDiagnosticGuidanceV1::UseCallableShape { callable } => {
                    if callable_signatures.binary_search_by(|signature| signature.callable.cmp(callable)).is_err() {
                        return Err(invalid("witness diagnostic guidance references an absent callable"));
                    }
                }
                CallableEvidenceDiagnosticGuidanceV1::EstablishTypeEvidence { range, expected: None } if range.start > range.end => {
                    return Err(invalid("witness diagnostic guidance range is inverted"));
                }
                CallableEvidenceDiagnosticGuidanceV1::EstablishTypeEvidence { .. } => {}
                CallableEvidenceDiagnosticGuidanceV1::ResolveGenericParameter { parameter }
                    if usize::try_from(parameter.0).map_or(true, |index| index >= type_graph.parameters.len()) =>
                {
                    return Err(invalid("witness diagnostic guidance references an absent parameter"));
                }
                CallableEvidenceDiagnosticGuidanceV1::ResolveGenericParameter { .. } => {}
            }
        }
    }
    for fix in &diagnostic.fixes {
        if fix.message.len() > limits.max_string_bytes
            || fix
                .replacement
                .as_ref()
                .is_some_and(|replacement| replacement.text.len() > limits.max_string_bytes || replacement.range.start > replacement.range.end)
        {
            return Err(invalid("witness diagnostic fix is malformed"));
        }
    }
    Ok(())
}

fn validate_trait_surface_diagnostic(
    diagnostic: &CallableEvidenceDiagnosticV1,
    declaration: &StableDeclarationRef,
    callable_signatures: &[CallableSignatureRecordV1],
    type_graph: &TypeGraphV1,
    limits: &ValidationLimits,
) -> Result<(), ArtifactError> {
    if diagnostic.code.is_empty()
        || diagnostic.code.len() > limits.max_string_bytes
        || diagnostic.message.len() > limits.max_string_bytes
        || diagnostic.notes.len() > limits.max_semantic_entries_per_family
        || diagnostic.helps.len() > limits.max_semantic_entries_per_family
        || diagnostic.labels.len() > limits.max_semantic_entries_per_family
        || diagnostic.guidance.len() > limits.max_semantic_entries_per_family
        || diagnostic.explanations.len() > limits.max_semantic_entries_per_family
        || diagnostic.fixes.len() > limits.max_semantic_entries_per_family
    {
        return Err(invalid("trait surface diagnostic exceeds limits"));
    }
    if diagnostic
        .notes
        .iter()
        .chain(&diagnostic.helps)
        .any(|text| text.len() > limits.max_string_bytes)
    {
        return Err(invalid("trait surface diagnostic text exceeds limits"));
    }
    validate_trait_source(&diagnostic.primary, declaration)?;
    if diagnostic.primary_range.start > diagnostic.primary_range.end || diagnostic.primary.range != diagnostic.primary_range {
        return Err(invalid("trait surface diagnostic primary range is inconsistent"));
    }
    for label in &diagnostic.labels {
        if label.message.len() > limits.max_string_bytes || label.source.range.start > label.source.range.end || label.range.start > label.range.end {
            return Err(invalid("trait surface diagnostic label is invalid"));
        }
    }
    for fix in &diagnostic.fixes {
        if fix.message.len() > limits.max_string_bytes
            || fix
                .replacement
                .as_ref()
                .is_some_and(|replacement| replacement.text.len() > limits.max_string_bytes || replacement.range.start > replacement.range.end)
        {
            return Err(invalid("trait surface diagnostic fix is invalid"));
        }
    }
    for guidance in &diagnostic.guidance {
        match guidance {
            CallableEvidenceDiagnosticGuidanceV1::ChangeAnnotation { range, ty }
            | CallableEvidenceDiagnosticGuidanceV1::EstablishTypeEvidence { range, expected: Some(ty) } => {
                if range.start > range.end || usize::try_from(ty.0).map_or(true, |index| index >= type_graph.types.len()) {
                    return Err(invalid("trait surface diagnostic guidance references an invalid type or range"));
                }
            }
            CallableEvidenceDiagnosticGuidanceV1::SupplyAssignableValue { expected: ty } => {
                if usize::try_from(ty.0).map_or(true, |index| index >= type_graph.types.len()) {
                    return Err(invalid("trait surface diagnostic guidance references an absent type"));
                }
            }
            CallableEvidenceDiagnosticGuidanceV1::EstablishTypeEvidence { range, expected: None } => {
                if range.start > range.end {
                    return Err(invalid("trait surface diagnostic guidance range is inverted"));
                }
            }
            CallableEvidenceDiagnosticGuidanceV1::UseCallableShape { callable } => {
                if callable_signatures.binary_search_by(|signature| signature.callable.cmp(callable)).is_err() {
                    return Err(invalid("trait surface diagnostic guidance references an absent callable signature"));
                }
            }
            CallableEvidenceDiagnosticGuidanceV1::ResolveGenericParameter { parameter } => {
                if usize::try_from(parameter.0).map_or(true, |index| index >= type_graph.parameters.len()) {
                    return Err(invalid("trait surface diagnostic guidance references an absent parameter"));
                }
            }
        }
    }
    for explanation in &diagnostic.explanations {
        if !is_valid_diagnostic_explanation_callable(&explanation.callable, callable_signatures) {
            return Err(invalid("trait surface diagnostic explanation references an absent callable signature"));
        }
    }
    Ok(())
}

fn validate_declaration_surface(
    surface: &DeclarationSurfaceRecordV1,
    callable_signatures: &[CallableSignatureRecordV1],
    type_graph: &TypeGraphV1,
    limits: &ValidationLimits,
) -> Result<(), ArtifactError> {
    if surface.instance_callables.len() > limits.max_semantic_entries_per_family
        || surface.class_callables.len() > limits.max_semantic_entries_per_family
        || surface.fields.len() > limits.max_semantic_entries_per_family
        || surface.stored_properties.len() > limits.max_semantic_entries_per_family
    {
        return Err(invalid("declaration surface row budget exceeded"));
    }
    for (side, callables) in [(0, &surface.instance_callables), (1, &surface.class_callables)] {
        if callables.windows(2).any(|pair| pair[0].callable >= pair[1].callable) {
            return Err(invalid("declaration surface callable rows must be unique and sorted"));
        }
        for fact in callables {
            if !matches!(&fact.callable.owner, StableCallableOwnerRef::Declaration(declaration) if declaration == &surface.declaration)
                || fact.callable.side != if side == 0 { StableDispatchSide::Instance } else { StableDispatchSide::Class }
                || callable_signatures
                    .binary_search_by(|signature| signature.callable.cmp(&fact.callable))
                    .is_err()
            {
                return Err(invalid("declaration surface callable identity has no matching canonical signature"));
            }
            validate_dispatch_knowledge(&fact.knowledge, type_graph, limits)?;
        }
    }
    if surface
        .fields
        .windows(2)
        .any(|pair| (pair[0].side, &pair[0].name) >= (pair[1].side, &pair[1].name))
    {
        return Err(invalid("declaration surface fields must be unique and ordered by side and name"));
    }
    for field in &surface.fields {
        if field.owner != surface.declaration || field.name.is_empty() || field.name.len() > limits.max_string_bytes || field.side > 1 {
            return Err(invalid("declaration surface field identity is invalid"));
        }
        match (&field.declared_type, field.mutable) {
            (Some(declared_type), Some(_)) => validate_declared_type_fact(declared_type, type_graph)?,
            (None, None) if field.source.is_none() => {}
            _ => return Err(invalid("declaration field surface has incomplete optional signature authority")),
        }
        validate_dispatch_knowledge(&field.knowledge, type_graph, limits)?;
        if field.source.as_ref().is_some_and(|source| source.start > source.end) {
            return Err(invalid("declaration surface field source range is inverted"));
        }
    }
    if surface
        .stored_properties
        .windows(2)
        .any(|pair| (pair[0].side, &pair[0].property_name) >= (pair[1].side, &pair[1].property_name))
    {
        return Err(invalid("stored-property rows must be unique and ordered by side and name"));
    }
    for property in &surface.stored_properties {
        if property.property_name.is_empty()
            || property.property_name.len() > limits.max_string_bytes
            || property.side > 1
            || property.backing_field.name.is_empty()
            || property.backing_field.name.len() > limits.max_string_bytes
            || property.backing_field.owner != surface.declaration
            || property.backing_field.side
                != if property.side == 0 {
                    StableDispatchSide::Instance
                } else {
                    StableDispatchSide::Class
                }
        {
            return Err(invalid("stored-property identity is invalid"));
        }
        if surface
            .fields
            .binary_search_by(|field| (field.side, &field.name).cmp(&(property.side, &property.backing_field.name)))
            .is_err()
        {
            return Err(invalid("stored-property backing field is absent from its declaration surface"));
        }
        let (side, callables) = if property.side == 0 {
            (StableDispatchSide::Instance, &surface.instance_callables)
        } else {
            (StableDispatchSide::Class, &surface.class_callables)
        };
        let has_canonical_accessor = |callable: &StableCallableRef| {
            matches!(&callable.owner, StableCallableOwnerRef::Declaration(owner) if owner == &surface.declaration)
                && callable.side == side
                && callables.binary_search_by(|fact| fact.callable.cmp(callable)).is_ok()
        };
        let expected_getter = telos_common::selector::Selector::getter(property.property_name.as_ref())
            .ok()
            .map(|selector| selector.encode());
        if !has_canonical_accessor(&property.getter) || expected_getter.as_deref() != Some(property.getter.selector.as_ref()) {
            return Err(invalid("stored-property getter identity is not a canonical surface accessor"));
        }
        if let Some(setter) = &property.setter {
            let expected_setter = telos_common::selector::Selector::setter(property.property_name.as_ref())
                .ok()
                .map(|selector| selector.encode());
            if !has_canonical_accessor(setter) || expected_setter.as_deref() != Some(setter.selector.as_ref()) {
                return Err(invalid("stored-property setter identity is not a canonical surface accessor"));
            }
        }
    }
    Ok(())
}

fn validate_dispatch_knowledge(knowledge: &TypeKnowledgeV1, type_graph: &TypeGraphV1, limits: &ValidationLimits) -> Result<(), ArtifactError> {
    match knowledge {
        TypeKnowledgeV1::Known { ty, provenance, .. } => {
            validate_type_id(*ty, type_graph)?;
            if provenance.ranges.len() > limits.max_semantic_entries_per_family
                || provenance.descriptions.len() > limits.max_semantic_entries_per_family
                || provenance.ranges.iter().any(|range| range.start > range.end)
                || provenance.descriptions.iter().any(|description| description.len() > limits.max_string_bytes)
            {
                return Err(invalid("declaration surface evidence provenance is invalid"));
            }
        }
        TypeKnowledgeV1::Unknown {
            reason: UnknownReasonV1::UnresolvedName { name },
        } if name.len() > limits.max_string_bytes => {
            return Err(invalid("declaration surface unresolved-name reason exceeds its string limit"));
        }
        TypeKnowledgeV1::Unknown { .. } | TypeKnowledgeV1::Dynamic { .. } => {}
    }
    Ok(())
}

fn validate_declared_type_fact(fact: &DeclaredTypeFactV1, type_graph: &TypeGraphV1) -> Result<(), ArtifactError> {
    if let crate::semantic::aggregates::DeclaredTypeStateV1::Known { term } = &fact.state {
        validate_type_term(term, type_graph)?;
    }
    Ok(())
}

fn validate_type_term(term: &TypeTermV1, type_graph: &TypeGraphV1) -> Result<(), ArtifactError> {
    if let TypeTermV1::Canonical { ty } = term {
        validate_type_id(*ty, type_graph)?;
    }
    Ok(())
}

fn validate_type_id(ty: ArtifactTypeId, type_graph: &TypeGraphV1) -> Result<(), ArtifactError> {
    if usize::try_from(ty.0).map_or(true, |index| index >= type_graph.types.len()) {
        return Err(invalid("semantic fact references an absent canonical type"));
    }
    Ok(())
}

fn validate_inherent_target(target: &InherentImplTargetV1) -> Result<(), ArtifactError> {
    match target {
        InherentImplTargetV1::Declaration { .. } | InherentImplTargetV1::ExactEnumCase { .. } => Ok(()),
    }
}

fn compare_inherent_targets(left: &InherentImplTargetV1, right: &InherentImplTargetV1) -> std::cmp::Ordering {
    use InherentImplTargetV1 as Target;
    match (left, right) {
        (Target::Declaration { declaration: left }, Target::Declaration { declaration: right }) => left.cmp(right),
        (Target::ExactEnumCase { variant: left }, Target::ExactEnumCase { variant: right }) => left.cmp(right),
        (Target::Declaration { .. }, Target::ExactEnumCase { .. }) => std::cmp::Ordering::Less,
        (Target::ExactEnumCase { .. }, Target::Declaration { .. }) => std::cmp::Ordering::Greater,
    }
}

fn validate_conditional_inherent_set(
    set: &ConditionalInherentSetV1,
    callable_signatures: &[CallableSignatureRecordV1],
    type_graph: &TypeGraphV1,
    limits: &ValidationLimits,
) -> Result<(), ArtifactError> {
    if set.domains.len() > limits.max_semantic_entries_per_family || set.members.len() > limits.max_semantic_entries_per_family {
        return Err(invalid("conditional inherent set row budget exceeded"));
    }
    validate_inherent_target(&set.target)?;
    if set.domains.windows(2).any(|pair| pair[0].impl_id >= pair[1].impl_id) {
        return Err(invalid("conditional inherent domains must be unique and impl-sorted"));
    }
    for domain in &set.domains {
        if domain.target != set.target
            || usize::try_from(domain.head_type.0).map_or(true, |index| index >= type_graph.types.len())
            || domain.constraints.len() > limits.max_semantic_entries_per_family
        {
            return Err(invalid("conditional inherent domain identity, head, or constraints are invalid"));
        }
        if let Some(signature) = &domain.generic_signature {
            if !matches!(&signature.owner, crate::semantic::type_store::ParameterOwnerV1::Impl { owner } if owner == &domain.impl_id) {
                return Err(invalid("conditional inherent domain generic signature has the wrong impl owner"));
            }
            if signature.parameters.iter().any(|parameter| {
                usize::try_from(parameter.0)
                    .ok()
                    .and_then(|index| type_graph.parameters.get(index))
                    .is_none_or(|parameter| parameter.owner != signature.owner)
            }) {
                return Err(invalid("conditional inherent domain generic signature references an invalid impl parameter"));
            }
        }
    }
    for (member_order, member) in set.members.iter().enumerate() {
        let domain_index = set.domains.binary_search_by(|domain| domain.impl_id.cmp(&member.impl_id));
        let Ok(domain_index) = domain_index else {
            return Err(invalid("conditional inherent member references an absent impl domain"));
        };
        if u32::try_from(member_order).ok() != Some(member.member_order)
            || set.domains[domain_index].target != set.target
            || member.signature.callable != member.callable
            || match &set.target {
                InherentImplTargetV1::Declaration { declaration } => &member.signature.owner != declaration,
                InherentImplTargetV1::ExactEnumCase { variant } => member.signature.owner != variant.owner,
            }
            || member.signature.side
                != match member.callable.side {
                    StableDispatchSide::Instance => 0,
                    StableDispatchSide::Class => 1,
                }
            || member.source_member_index as usize >= limits.max_semantic_entries_per_family
        {
            return Err(invalid("conditional inherent member owner, signature, or source ordinal is invalid"));
        }
        let callable_owner_matches_target = match (&set.target, &member.callable.owner) {
            (InherentImplTargetV1::Declaration { declaration }, StableCallableOwnerRef::Declaration(owner)) => declaration == owner,
            (InherentImplTargetV1::ExactEnumCase { variant }, StableCallableOwnerRef::Variant(owner)) => variant == owner,
            _ => false,
        };
        if !callable_owner_matches_target
            || callable_signatures
                .binary_search_by(|signature| signature.callable.cmp(&member.callable))
                .is_err()
        {
            return Err(invalid("conditional inherent member callable owner has no canonical signature"));
        }
        validate_callable_signature(&member.signature, limits)?;
    }
    Ok(())
}

fn validate_trait_source(source: &EnumRequirementSourceV1, declaration: &StableDeclarationRef) -> Result<(), ArtifactError> {
    if source.module != declaration.module || source.range.start > source.range.end {
        return Err(invalid("trait surface source span is invalid"));
    }
    Ok(())
}

fn validate_effects(effects: &EffectSpecV1, limits: &ValidationLimits) -> Result<(), ArtifactError> {
    if let EffectSpecV1::Known { effects } = effects {
        if effects.len() > limits.max_semantic_entries_per_family {
            return Err(invalid("native effect count exceeds limits"));
        }
        for (index, effect) in effects.iter().enumerate() {
            if effects[..index].contains(effect) {
                return Err(invalid("native effect list contains a duplicate"));
            }
        }
    }
    Ok(())
}

fn validate_raises(raises: &RaisesSpecV1, limits: &ValidationLimits) -> Result<(), ArtifactError> {
    if let RaisesSpecV1::Known { types } = raises {
        if types.len() > limits.max_semantic_entries_per_family {
            return Err(invalid("native raises type count exceeds limits"));
        }
        for ty in types {
            validate_type_expr(ty, limits, 0)?;
        }
    }
    Ok(())
}

fn type_expr_uses_member(ty: &TypeExprSpecV1) -> bool {
    match ty {
        TypeExprSpecV1::Member { .. } => true,
        TypeExprSpecV1::Applied { origin, arguments } => type_expr_uses_member(origin) || arguments.iter().any(type_expr_uses_member),
        TypeExprSpecV1::Union { members } => members.iter().any(type_expr_uses_member),
        TypeExprSpecV1::Tuple { tuple } => {
            tuple.positional.iter().any(type_expr_uses_member)
                || tuple.labeled.iter().any(|parameter| type_expr_uses_member(&parameter.ty))
                || tuple.rest.as_ref().and_then(|rest| rest.ty.as_deref()).is_some_and(type_expr_uses_member)
        }
        TypeExprSpecV1::OpenCompletePack { elem } => type_expr_uses_member(elem),
        TypeExprSpecV1::OpenTuple { positional_rest, labeled_rest } => {
            positional_rest.as_deref().is_some_and(type_expr_uses_member) || labeled_rest.as_deref().is_some_and(type_expr_uses_member)
        }
        TypeExprSpecV1::Unknown | TypeExprSpecV1::Never | TypeExprSpecV1::SelfType | TypeExprSpecV1::Universe { .. } | TypeExprSpecV1::Parameter { .. } => {
            false
        }
    }
}

fn validate_type_expr(ty: &TypeExprSpecV1, limits: &ValidationLimits, depth: usize) -> Result<(), ArtifactError> {
    if depth >= limits.max_recursion_depth {
        return Err(invalid("native type expression nesting limit exceeded"));
    }
    match ty {
        TypeExprSpecV1::Unknown | TypeExprSpecV1::Never | TypeExprSpecV1::SelfType => Ok(()),
        TypeExprSpecV1::Universe { owner } if owner.is_empty() || owner.len() > limits.max_string_bytes => {
            Err(invalid("native universe type owner is invalid"))
        }
        TypeExprSpecV1::Universe { .. } => Ok(()),
        TypeExprSpecV1::Parameter { name } if name.is_empty() || name.len() > limits.max_string_bytes => Err(invalid("native type parameter name is invalid")),
        TypeExprSpecV1::Parameter { .. } => Ok(()),
        TypeExprSpecV1::Applied { origin, arguments } => {
            if arguments.len() > limits.max_semantic_entries_per_family {
                return Err(invalid("native applied type argument count exceeds limits"));
            }
            validate_type_expr(origin, limits, depth + 1)?;
            for argument in arguments {
                validate_type_expr(argument, limits, depth + 1)?;
            }
            Ok(())
        }
        TypeExprSpecV1::Union { members } => {
            if members.len() > limits.max_semantic_entries_per_family {
                return Err(invalid("native union member count exceeds limits"));
            }
            for member in members {
                validate_type_expr(member, limits, depth + 1)?;
            }
            Ok(())
        }
        TypeExprSpecV1::Tuple { tuple } => {
            if tuple.positional.len() > limits.max_semantic_entries_per_family
                || tuple.labeled.len() > limits.max_semantic_entries_per_family
                || tuple
                    .labeled
                    .iter()
                    .any(|parameter| parameter.label.is_empty() || parameter.label.len() > limits.max_string_bytes)
            {
                return Err(invalid("native tuple parameter count or label exceeds limits"));
            }
            for member in &tuple.positional {
                validate_type_expr(member, limits, depth + 1)?;
            }
            for parameter in &tuple.labeled {
                validate_type_expr(&parameter.ty, limits, depth + 1)?;
            }
            if let Some(rest) = &tuple.rest {
                if let Some(ty) = &rest.ty {
                    validate_type_expr(ty, limits, depth + 1)?;
                }
            }
            Ok(())
        }
        TypeExprSpecV1::OpenCompletePack { elem } => validate_type_expr(elem, limits, depth + 1),
        TypeExprSpecV1::OpenTuple { positional_rest, labeled_rest } => {
            if let Some(pos) = positional_rest {
                validate_type_expr(pos, limits, depth + 1)?;
            }
            if let Some(lab) = labeled_rest {
                validate_type_expr(lab, limits, depth + 1)?;
            }
            Ok(())
        }
        TypeExprSpecV1::Member { subject, name } => {
            if name.is_empty() || name.len() > limits.max_string_bytes {
                return Err(invalid("native type member name is invalid"));
            }
            validate_type_expr(subject, limits, depth + 1)
        }
    }
}

/// Validation context for one callable record's local ordinal coordinate
/// space. Equal ordinal values in different records remain unrelated.
struct CallableAnalysisOrdinalContext<'a> {
    record: CallableAnalysisValidationView<'a>,
}

impl<'a> CallableAnalysisOrdinalContext<'a> {
    fn new(record: CallableAnalysisValidationView<'a>) -> Self {
        Self { record }
    }

    fn has_flow_node(&self, ordinal: u32) -> bool {
        (ordinal as usize) < self.record.flow_graph.nodes.len()
    }

    fn validate(&self, limits: &ValidationLimits, allocations: &mut AllocationBudget) -> Result<(), ArtifactError> {
        let record = self.record;
        if record.expressions.len() > limits.max_semantic_entries_per_family || record.bindings.len() > limits.max_semantic_entries_per_family {
            return Err(invalid("callable expression or binding rows exceed their owner-local limit"));
        }
        for rows in [
            record.for_iteration_lanes.len(),
            record.checked_case_result_bindings.len(),
            record.positional_expansions.len(),
            record.known_invalid_positional_expansions.len(),
            record.type_tests.len(),
            record.existential_coercions.len(),
            record.sequence_literals.len(),
            record.associated_resolutions.len(),
            record.callable_reference_resolutions.len(),
            record.family_applications.len(),
            record.normal_returns.len(),
            record.throws.len(),
        ] {
            if rows > limits.max_semantic_entries_per_family {
                return Err(invalid("callable resolution family exceeds its owner-local limit"));
            }
        }
        if record.for_iteration_lanes.windows(2).any(|pair| pair[0].expression >= pair[1].expression)
            || record.positional_expansions.windows(2).any(|pair| pair[0].expression >= pair[1].expression)
            || record
                .known_invalid_positional_expansions
                .windows(2)
                .any(|pair| pair[0].expression >= pair[1].expression)
            || record.type_tests.windows(2).any(|pair| pair[0].expression >= pair[1].expression)
            || record
                .existential_coercions
                .windows(2)
                .any(|pair| (pair[0].source_range.start, pair[0].source_range.end) >= (pair[1].source_range.start, pair[1].source_range.end))
            || record.sequence_literals.windows(2).any(|pair| pair[0].expression >= pair[1].expression)
            || record.associated_resolutions.windows(2).any(|pair| pair[0].expression >= pair[1].expression)
            || record
                .callable_reference_resolutions
                .windows(2)
                .any(|pair| pair[0].expression >= pair[1].expression)
            || record.family_applications.windows(2).any(|pair| pair[0].expression >= pair[1].expression)
            || record.checked_case_result_bindings.windows(2).any(|pair| pair[0].binding >= pair[1].binding)
            || record.for_iteration_lanes.iter().any(|row| row.expression as usize >= record.expressions.len())
            || record
                .positional_expansions
                .iter()
                .any(|row| row.expression as usize >= record.expressions.len())
            || record
                .known_invalid_positional_expansions
                .iter()
                .any(|row| row.expression as usize >= record.expressions.len())
            || record.type_tests.iter().any(|row| {
                row.expression as usize >= record.expressions.len()
                    || matches!(
                        row.classification,
                        CallableTypeTestClassificationV1::RuntimeCarrier { binding, .. } if binding as usize >= record.bindings.len()
                    )
            })
            || record.sequence_literals.iter().any(|row| row.expression as usize >= record.expressions.len())
            || record
                .associated_resolutions
                .iter()
                .any(|row| row.expression as usize >= record.expressions.len())
            || record
                .callable_reference_resolutions
                .iter()
                .any(|row| row.expression as usize >= record.expressions.len())
            || record.family_applications.iter().any(|row| row.expression as usize >= record.expressions.len())
            || record.checked_case_result_bindings.iter().any(|row| {
                row.binding as usize >= record.bindings.len()
                    || row.producer_expression as usize >= record.expressions.len()
                    || row.match_expression as usize >= record.expressions.len()
            })
        {
            return Err(invalid("callable resolution rows are not sorted or reference an absent expression"));
        }
        validate_callable_conformance_evidence_graph(record, limits, allocations)?;
        if record.expressions.iter().enumerate().any(|(index, row)| row.ordinal as usize != index)
            || record.bindings.iter().enumerate().any(|(index, row)| row.ordinal as usize != index)
        {
            return Err(invalid("callable expression or binding rows are not dense and ordinal-sorted"));
        }
        if record.flow_graph.nodes.len() > limits.max_semantic_entries_per_family
            || record.flow_graph.edges.len() > limits.max_semantic_entries_per_family
            || record.flow_graph.entry.is_some_and(|entry| !self.has_flow_node(entry))
            || record.flow_graph.exits.len() > record.flow_graph.nodes.len()
        {
            return Err(invalid("callable flow graph exceeds its owner-local limits or has an invalid entry/exit"));
        }
        if record.flow_graph.exits.iter().any(|exit| !self.has_flow_node(*exit))
            || record
                .flow_graph
                .edges
                .iter()
                .any(|edge| !self.has_flow_node(edge.source) || !self.has_flow_node(edge.target))
        {
            return Err(invalid("callable flow graph contains a dangling node reference"));
        }
        if let Some(entry) = record.flow_graph.entry
            && !matches!(record.flow_graph.nodes[entry as usize].kind, CallableFlowNodeKindV1::Entry)
        {
            return Err(invalid("callable flow graph entry ordinal does not identify an entry node"));
        }
        if record.flow_graph.exits.iter().any(|exit| {
            !matches!(
                record.flow_graph.nodes[*exit as usize].kind,
                CallableFlowNodeKindV1::Exit | CallableFlowNodeKindV1::Throw
            )
        }) {
            return Err(invalid("callable flow graph exit ordinal does not identify an exit or throw node"));
        }
        if !record.flow_graph.exits.is_empty() {
            let mut seen = allocations.vector::<u8>(record.flow_graph.nodes.len()).map_err(allocation_error)?;
            seen.resize(record.flow_graph.nodes.len(), 0);
            for exit in record.flow_graph.exits.iter() {
                let slot = &mut seen[*exit as usize];
                if *slot != 0 {
                    return Err(invalid("callable flow graph contains a duplicate exit"));
                }
                *slot = 1;
            }
        }

        let nested_rows = [
            record.expressions.len(),
            record.bindings.len(),
            record.flow_graph.nodes.len(),
            record.flow_graph.edges.len(),
            record.flow_graph.exits.len(),
            record.for_iteration_lanes.len(),
            record.positional_expansions.len(),
            record.known_invalid_positional_expansions.len(),
            record.type_tests.len(),
            record.existential_coercions.len(),
            record.sequence_literals.len(),
            record.associated_resolutions.len(),
            record.callable_reference_resolutions.len(),
            record.family_applications.len(),
            record.checked_case_result_bindings.len(),
            record.entry_flow.bindings.len(),
            record.entry_flow.fields.len(),
            record.normal_returns.len(),
            record.throws.len(),
        ]
        .into_iter()
        .try_fold(0usize, usize::checked_add)
        .ok_or_else(|| invalid("callable nested row count overflow"))?;
        let specialization_bindings = record
            .expressions
            .iter()
            .filter_map(|expression| expression.call_specialization.as_ref())
            .try_fold(0usize, |total, call| total.checked_add(call.bindings.len()))
            .ok_or_else(|| invalid("callable specialization binding count overflow"))?;
        let specialization_conformances = record
            .expressions
            .iter()
            .filter_map(|expression| expression.call_specialization.as_ref())
            .try_fold(0usize, |total, call| total.checked_add(call.conformances.len()))
            .ok_or_else(|| invalid("callable specialization conformance count overflow"))?;
        let dispatch_rows = record
            .expressions
            .iter()
            .try_fold(0usize, |total, expression| {
                let capability = expression.conditional_capability.as_ref().map_or(0, |capability| {
                    capability
                        .applicability
                        .bindings
                        .len()
                        .saturating_add(capability.applicability.conformance_provenance.as_ref().map_or(0, Vec::len))
                });
                let trait_rows = match expression.trait_dispatch.as_deref() {
                    Some(CallableTraitDispatchSiteV1::Evidenced { selection }) => selection.requirement_targets.len(),
                    _ => 0,
                };
                total.checked_add(capability)?.checked_add(trait_rows)
            })
            .ok_or_else(|| invalid("callable dispatch row count overflow"))?;
        let resolution_rows = record
            .sequence_literals
            .iter()
            .try_fold(0usize, |total, literal| total.checked_add(literal.exact_expansions.len()))
            .and_then(|total| {
                record
                    .associated_resolutions
                    .iter()
                    .try_fold(total, |total, resolution| match &resolution.kind {
                        CallableAssociatedResolutionKindV1::StaticInvoke { argument_mapping, .. } => {
                            total.checked_add(argument_mapping.as_ref().map_or(0, Vec::len))
                        }
                        CallableAssociatedResolutionKindV1::ExactValue { .. }
                        | CallableAssociatedResolutionKindV1::VariantSlotRead { .. }
                        | CallableAssociatedResolutionKindV1::TupleProjection { .. }
                        | CallableAssociatedResolutionKindV1::DataExpansionField { .. } => Some(total),
                    })
            })
            .and_then(|total| {
                record.callable_reference_resolutions.iter().try_fold(total, |total, resolution| {
                    let nested = match &resolution.kind {
                        CallableReferenceResolutionKindV1::BoundFamily { members, .. } | CallableReferenceResolutionKindV1::UnboundFamily { members, .. } => {
                            members.len()
                        }
                        CallableReferenceResolutionKindV1::Associated { resolution } => match &resolution.kind {
                            CallableReferenceAssociatedKindV1::ExactCallable { .. } => 0,
                            CallableReferenceAssociatedKindV1::Family { members, .. } => members.len(),
                        },
                    };
                    total.checked_add(nested)
                })
            })
            .and_then(|total| {
                record
                    .family_applications
                    .iter()
                    .try_fold(total, |total, application| match &application.selection {
                        CallableFamilyApplicationSelectionV1::Static { operation, .. } => total.checked_add(operation.slots.len()),
                        CallableFamilyApplicationSelectionV1::StaticSelected { selector, operation, .. } => {
                            total.checked_add(selector.slots.len())?.checked_add(operation.slots.len())
                        }
                        CallableFamilyApplicationSelectionV1::Dynamic { candidates, .. } => {
                            candidates.iter().try_fold(total.checked_add(candidates.len())?, |total, candidate| {
                                total.checked_add(candidate.operation.slots.len())
                            })
                        }
                        CallableFamilyApplicationSelectionV1::DynamicSelected { selector, candidates, .. } => candidates
                            .iter()
                            .try_fold(total.checked_add(selector.slots.len())?.checked_add(candidates.len())?, |total, candidate| {
                                total.checked_add(candidate.operation.slots.len())
                            }),
                    })
            })
            .ok_or_else(|| invalid("callable resolution nested row count overflow"))?;
        let boundary_rows = std::iter::once(record.entry_flow)
            .chain(record.normal_returns.iter().map(|exit| &exit.flow))
            .chain(record.throws.iter())
            .try_fold(0usize, |total, flow| total.checked_add(flow.bindings.len())?.checked_add(flow.fields.len()))
            .ok_or_else(|| invalid("callable flow-boundary row count overflow"))?;
        let nested_rows = nested_rows
            .checked_add(proof::validate_callable_proofs(None, record, limits)?)
            .ok_or_else(|| invalid("callable proof row count overflow"))?;
        let nested_rows = nested_rows
            .checked_add(specialization_bindings)
            .and_then(|total| total.checked_add(specialization_conformances))
            .and_then(|total| total.checked_add(dispatch_rows))
            .and_then(|total| total.checked_add(resolution_rows))
            .and_then(|total| total.checked_add(boundary_rows))
            .and_then(|total| total.checked_add(record.conformance_evidence.len()))
            .ok_or_else(|| invalid("callable nested row count overflow"))?;
        if nested_rows > limits.max_semantic_entries_per_family {
            return Err(invalid("callable nested row budget exceeded"));
        }
        Ok(())
    }
}

fn callable_evidence_kind(node: &CallableConformanceEvidenceNodeV1) -> u8 {
    match node {
        CallableConformanceEvidenceNodeV1::Exact { .. } => 0,
        CallableConformanceEvidenceNodeV1::Assumed { .. } => 1,
        CallableConformanceEvidenceNodeV1::Derived { .. } => 2,
        CallableConformanceEvidenceNodeV1::CompilerDerived { .. } => 3,
    }
}

fn validate_static_body_evidence_reference(nodes: &[CallableConformanceEvidenceNodeV1], ordinal: u32, expected_kind: Option<u8>) -> Result<(), ArtifactError> {
    let index = usize::try_from(ordinal).map_err(|_| invalid("static callable evidence ordinal exceeds address space"))?;
    let node = nodes.get(index).ok_or_else(|| invalid("static callable evidence reference is out of range"))?;
    if expected_kind.is_some_and(|expected| callable_evidence_kind(node) != expected) {
        return Err(invalid("static callable evidence reference has the wrong node kind"));
    }
    Ok(())
}

fn validate_callable_evidence_reference(record: CallableAnalysisValidationView<'_>, ordinal: u32, expected_kind: Option<u8>) -> Result<usize, ArtifactError> {
    let index = usize::try_from(ordinal).map_err(|_| invalid("callable conformance evidence ordinal exceeds address space"))?;
    let node = record
        .conformance_evidence
        .get(index)
        .ok_or_else(|| invalid("callable conformance evidence reference is out of range"))?;
    if expected_kind.is_some_and(|expected| callable_evidence_kind(node) != expected) {
        return Err(invalid("callable conformance evidence reference has the wrong node kind"));
    }
    Ok(index)
}

fn validate_callable_binding_evidence_reference(
    record: CallableAnalysisValidationView<'_>,
    binding: &CallableGenericCallConformanceBindingV1,
) -> Result<(), ArtifactError> {
    use CallableGenericCallConformanceSourceV1 as Source;
    match &binding.source {
        Source::Exact { evidence } => {
            validate_callable_evidence_reference(record, *evidence, Some(0))?;
        }
        Source::Forwarded { .. } => {}
        Source::Derived { evidence } => {
            validate_callable_evidence_reference(record, *evidence, Some(2))?;
        }
        Source::CompilerDerived { evidence } => {
            validate_callable_evidence_reference(record, *evidence, Some(3))?;
        }
    }
    Ok(())
}

fn validate_callable_specialization_evidence_references(
    record: CallableAnalysisValidationView<'_>,
    specialization: &CallableInherentImplSpecializationV1,
) -> Result<(), ArtifactError> {
    if let Some(bindings) = &specialization.conformance_provenance {
        for binding in bindings {
            validate_callable_binding_evidence_reference(record, binding)?;
        }
    }
    Ok(())
}

fn validate_callable_selection_evidence_references(
    record: CallableAnalysisValidationView<'_>,
    selection: &CallableRequirementSelectionV1,
    depth: usize,
    limit: usize,
) -> Result<(), ArtifactError> {
    if depth > limit {
        return Err(invalid("callable requirement selection nesting limit exceeded"));
    }
    match selection {
        CallableRequirementSelectionV1::InherentCallable { applicability, .. } => {
            if let Some(applicability) = applicability {
                validate_callable_specialization_evidence_references(record, applicability)?;
            }
        }
        CallableRequirementSelectionV1::ConditionalInherent { candidate, fallback, .. } => {
            if let Some(applicability) = &candidate.applicability {
                validate_callable_specialization_evidence_references(record, applicability)?;
            }
            if let Some(fallback) = fallback {
                validate_callable_selection_evidence_references(record, fallback, depth + 1, limit)?;
            }
        }
        CallableRequirementSelectionV1::ConformanceCallable { .. }
        | CallableRequirementSelectionV1::DataComponent { .. }
        | CallableRequirementSelectionV1::TraitDefault { .. } => {}
    }
    Ok(())
}

fn count_callable_evidence_binding_edges(binding: &CallableGenericCallConformanceBindingV1) -> usize {
    usize::from(matches!(
        &binding.source,
        CallableGenericCallConformanceSourceV1::Exact { .. }
            | CallableGenericCallConformanceSourceV1::Derived { .. }
            | CallableGenericCallConformanceSourceV1::CompilerDerived { .. }
    ))
}

fn count_callable_specialization_edges(specialization: &CallableInherentImplSpecializationV1) -> Result<usize, ArtifactError> {
    let mut count = 0usize;
    if let Some(bindings) = &specialization.conformance_provenance {
        for binding in bindings {
            count = count
                .checked_add(count_callable_evidence_binding_edges(binding))
                .ok_or_else(|| invalid("callable evidence edge count overflow"))?;
        }
    }
    Ok(count)
}

fn count_callable_requirement_selection_edges(selection: &CallableRequirementSelectionV1, depth: usize, limit: usize) -> Result<usize, ArtifactError> {
    if depth > limit {
        return Err(invalid("callable requirement selection nesting limit exceeded"));
    }
    match selection {
        CallableRequirementSelectionV1::ConformanceCallable { .. }
        | CallableRequirementSelectionV1::DataComponent { .. }
        | CallableRequirementSelectionV1::TraitDefault { .. } => Ok(0),
        CallableRequirementSelectionV1::InherentCallable { applicability, .. } => applicability
            .as_ref()
            .map(count_callable_specialization_edges)
            .transpose()
            .map(|count| count.unwrap_or(0)),
        CallableRequirementSelectionV1::ConditionalInherent { candidate, fallback, .. } => {
            let own = candidate
                .applicability
                .as_ref()
                .map(count_callable_specialization_edges)
                .transpose()?
                .unwrap_or(0);
            let fallback = fallback
                .as_deref()
                .map(|nested| count_callable_requirement_selection_edges(nested, depth + 1, limit))
                .transpose()?
                .unwrap_or(0);
            own.checked_add(fallback).ok_or_else(|| invalid("callable evidence edge count overflow"))
        }
    }
}

fn count_callable_evidence_edges(record: CallableAnalysisValidationView<'_>, limit: usize) -> Result<usize, ArtifactError> {
    let mut count = 0usize;
    for node in record.conformance_evidence {
        let edges = match node {
            CallableConformanceEvidenceNodeV1::Exact { evidence } => {
                let proofs = evidence.trait_header_conformance_proofs.as_ref().map_or(0, Vec::len);
                let mut requirement_edges = 0usize;
                for entry in &evidence.requirements {
                    requirement_edges = requirement_edges
                        .checked_add(count_callable_requirement_selection_edges(&entry.selection, 0, limit)?)
                        .ok_or_else(|| invalid("callable evidence edge count overflow"))?;
                }
                proofs.checked_add(requirement_edges)
            }
            CallableConformanceEvidenceNodeV1::Derived { evidence } => {
                let origin = usize::from(matches!(&evidence.origin, CallableDerivedConformanceOriginV1::ConditionalSource { .. }));
                let nested = evidence
                    .nested
                    .iter()
                    .filter(|item| matches!(item, CallableNestedGenericEvidenceV1::Conformance { .. }))
                    .count();
                let rule_requirements = match &evidence.origin {
                    CallableDerivedConformanceOriginV1::GuardedRule { rule, .. } => {
                        let mut count = 0usize;
                        for entry in &rule.requirements {
                            count = count
                                .checked_add(count_callable_requirement_selection_edges(&entry.selection, 0, limit)?)
                                .ok_or_else(|| invalid("callable evidence edge count overflow"))?;
                        }
                        count
                    }
                    CallableDerivedConformanceOriginV1::ConditionalSource { .. } => 0,
                };
                origin.checked_add(nested).and_then(|value| value.checked_add(rule_requirements))
            }
            CallableConformanceEvidenceNodeV1::Assumed { .. } | CallableConformanceEvidenceNodeV1::CompilerDerived { .. } => Some(0),
        }
        .ok_or_else(|| invalid("callable evidence edge count overflow"))?;
        count = count.checked_add(edges).ok_or_else(|| invalid("callable evidence edge count overflow"))?;
    }
    Ok(count)
}

fn push_callable_evidence_edge(
    record: CallableAnalysisValidationView<'_>,
    edges: &mut Vec<(usize, usize)>,
    from: usize,
    ordinal: u32,
    expected_kind: Option<u8>,
) -> Result<(), ArtifactError> {
    let to = validate_callable_evidence_reference(record, ordinal, expected_kind)?;
    edges.push((from, to));
    Ok(())
}

fn collect_callable_binding_edges(
    record: CallableAnalysisValidationView<'_>,
    edges: &mut Vec<(usize, usize)>,
    from: usize,
    binding: &CallableGenericCallConformanceBindingV1,
) -> Result<(), ArtifactError> {
    use CallableGenericCallConformanceSourceV1 as Source;
    let (ordinal, expected) = match &binding.source {
        Source::Exact { evidence } => (Some(*evidence), Some(0)),
        Source::Forwarded { .. } => (None, None),
        Source::Derived { evidence } => (Some(*evidence), Some(2)),
        Source::CompilerDerived { evidence } => (Some(*evidence), Some(3)),
    };
    if let Some(ordinal) = ordinal {
        push_callable_evidence_edge(record, edges, from, ordinal, expected)?;
    }
    Ok(())
}

fn collect_callable_specialization_edges(
    record: CallableAnalysisValidationView<'_>,
    edges: &mut Vec<(usize, usize)>,
    from: usize,
    specialization: &CallableInherentImplSpecializationV1,
) -> Result<(), ArtifactError> {
    if let Some(bindings) = &specialization.conformance_provenance {
        for binding in bindings {
            collect_callable_binding_edges(record, edges, from, binding)?;
        }
    }
    Ok(())
}

fn collect_callable_requirement_selection_edges(
    record: CallableAnalysisValidationView<'_>,
    edges: &mut Vec<(usize, usize)>,
    from: usize,
    selection: &CallableRequirementSelectionV1,
    depth: usize,
    limit: usize,
) -> Result<(), ArtifactError> {
    if depth > limit {
        return Err(invalid("callable requirement selection nesting limit exceeded"));
    }
    match selection {
        CallableRequirementSelectionV1::InherentCallable { applicability, .. } => {
            if let Some(applicability) = applicability {
                collect_callable_specialization_edges(record, edges, from, applicability)?;
            }
        }
        CallableRequirementSelectionV1::ConditionalInherent { candidate, fallback, .. } => {
            if let Some(applicability) = &candidate.applicability {
                collect_callable_specialization_edges(record, edges, from, applicability)?;
            }
            if let Some(fallback) = fallback {
                collect_callable_requirement_selection_edges(record, edges, from, fallback, depth + 1, limit)?;
            }
        }
        CallableRequirementSelectionV1::ConformanceCallable { .. }
        | CallableRequirementSelectionV1::DataComponent { .. }
        | CallableRequirementSelectionV1::TraitDefault { .. } => {}
    }
    Ok(())
}

fn collect_callable_evidence_edges(record: CallableAnalysisValidationView<'_>, edges: &mut Vec<(usize, usize)>, limit: usize) -> Result<(), ArtifactError> {
    for (from, node) in record.conformance_evidence.iter().enumerate() {
        match node {
            CallableConformanceEvidenceNodeV1::Exact { evidence } => {
                if let Some(proofs) = &evidence.trait_header_conformance_proofs {
                    for proof in proofs {
                        push_callable_evidence_edge(record, edges, from, proof.evidence, None)?;
                    }
                }
                for requirement in &evidence.requirements {
                    collect_callable_requirement_selection_edges(record, edges, from, &requirement.selection, 0, limit)?;
                }
            }
            CallableConformanceEvidenceNodeV1::Assumed { .. } | CallableConformanceEvidenceNodeV1::CompilerDerived { .. } => {}
            CallableConformanceEvidenceNodeV1::Derived { evidence } => {
                match &evidence.origin {
                    CallableDerivedConformanceOriginV1::ConditionalSource { exact_source } => {
                        push_callable_evidence_edge(record, edges, from, *exact_source, Some(0))?;
                    }
                    CallableDerivedConformanceOriginV1::GuardedRule { rule, .. } => {
                        for requirement in &rule.requirements {
                            collect_callable_requirement_selection_edges(record, edges, from, &requirement.selection, 0, limit)?;
                        }
                    }
                }
                for nested in &evidence.nested {
                    if let CallableNestedGenericEvidenceV1::Conformance { evidence } = nested {
                        push_callable_evidence_edge(record, edges, from, *evidence, None)?;
                    }
                }
            }
        }
    }
    Ok(())
}

fn validate_callable_conformance_evidence_graph(
    record: CallableAnalysisValidationView<'_>,
    limits: &ValidationLimits,
    allocations: &mut AllocationBudget,
) -> Result<(), ArtifactError> {
    let node_count = record.conformance_evidence.len();
    if node_count > limits.max_semantic_entries_per_family {
        return Err(invalid("callable conformance evidence node count exceeds its owner-local limit"));
    }
    for expression in record.expressions {
        if let Some(specialization) = &expression.call_specialization {
            for binding in &specialization.conformances {
                validate_callable_binding_evidence_reference(record, binding)?;
            }
        }
        if let Some(capability) = &expression.conditional_capability {
            validate_callable_specialization_evidence_references(record, &capability.applicability)?;
        }
        if let Some(CallableTraitDispatchSiteV1::Evidenced { selection }) = expression.trait_dispatch.as_deref() {
            validate_callable_evidence_reference(record, selection.evidence, None)?;
            validate_callable_selection_evidence_references(record, &selection.selection, 0, limits.max_recursion_depth)?;
            for target in &selection.requirement_targets {
                validate_callable_selection_evidence_references(record, &target.selection, 0, limits.max_recursion_depth)?;
            }
        }
        if let Some(candidates) = &expression.trait_dispatch_candidates {
            if candidates.len() > limits.max_semantic_entries_per_family {
                return Err(invalid("callable trait-dispatch candidate count exceeds its owner-local limit"));
            }
            for candidate in candidates {
                validate_callable_evidence_reference(record, candidate.evidence, None)?;
                validate_callable_selection_evidence_references(record, &candidate.selection, 0, limits.max_recursion_depth)?;
                for target in &candidate.requirement_targets {
                    validate_callable_selection_evidence_references(record, &target.selection, 0, limits.max_recursion_depth)?;
                }
            }
        }
        if let Some(realization) = expression.contextual_realization.as_deref() {
            validate_callable_contextual_realization_evidence(record, realization, limits)?;
        }
    }
    for lane in record.for_iteration_lanes.iter().chain(record.positional_expansions) {
        for requirement in [&lane.iterator, &lane.next] {
            if let CallableForIterationRequirementV1::Evidence { evidence, .. } = requirement {
                validate_callable_evidence_reference(record, *evidence, None)?;
            }
        }
    }
    for resolution in record.callable_reference_resolutions {
        let members = match &resolution.kind {
            CallableReferenceResolutionKindV1::BoundFamily { members, .. } | CallableReferenceResolutionKindV1::UnboundFamily { members, .. } => members,
            CallableReferenceResolutionKindV1::Associated { .. } => continue,
        };
        for member in members {
            if let Some(capability) = &member.conditional_capability {
                validate_callable_specialization_evidence_references(record, &capability.applicability)?;
            }
            if let Some(CallableTraitDispatchSiteV1::Evidenced { selection }) = &member.trait_dispatch {
                validate_callable_evidence_reference(record, selection.evidence, None)?;
                validate_callable_selection_evidence_references(record, &selection.selection, 0, limits.max_recursion_depth)?;
                for target in &selection.requirement_targets {
                    validate_callable_selection_evidence_references(record, &target.selection, 0, limits.max_recursion_depth)?;
                }
            }
        }
    }
    let edge_count = count_callable_evidence_edges(record, limits.max_recursion_depth)?;
    if edge_count > limits.max_semantic_entries_per_family {
        return Err(invalid("callable conformance evidence edge count exceeds its owner-local limit"));
    }
    let mut edges = allocations.vector::<(usize, usize)>(edge_count).map_err(allocation_error)?;
    collect_callable_evidence_edges(record, &mut edges, limits.max_recursion_depth)?;
    if edges.len() != edge_count {
        return Err(invalid("callable conformance evidence edge accounting mismatch"));
    }
    edges.sort_unstable();

    let mut offsets = allocations
        .vector::<usize>(node_count.checked_add(1).ok_or_else(|| invalid("callable evidence node count overflow"))?)
        .map_err(allocation_error)?;
    offsets.resize(node_count + 1, 0);
    let mut indegree = allocations.vector::<usize>(node_count).map_err(allocation_error)?;
    indegree.resize(node_count, 0);
    for &(from, to) in &edges {
        offsets[from + 1] = offsets[from + 1]
            .checked_add(1)
            .ok_or_else(|| invalid("callable evidence out-degree overflow"))?;
        indegree[to] = indegree[to].checked_add(1).ok_or_else(|| invalid("callable evidence in-degree overflow"))?;
    }
    for index in 1..offsets.len() {
        offsets[index] = offsets[index]
            .checked_add(offsets[index - 1])
            .ok_or_else(|| invalid("callable evidence adjacency overflow"))?;
    }
    let mut queue = allocations.vector::<usize>(node_count).map_err(allocation_error)?;
    let mut ready = allocations.vector::<usize>(node_count).map_err(allocation_error)?;
    for (node, degree) in indegree.iter().enumerate() {
        if *degree == 0 {
            ready.push(node);
        }
    }
    while let Some(node) = ready.pop() {
        queue.push(node);
        for &(_, target) in &edges[offsets[node]..offsets[node + 1]] {
            indegree[target] -= 1;
            if indegree[target] == 0 {
                ready.push(target);
            }
        }
    }
    if queue.len() != node_count {
        return Err(invalid("callable conformance evidence graph contains a cycle"));
    }
    Ok(())
}

fn validate_callable_realization_capability_evidence(
    record: CallableAnalysisValidationView<'_>,
    capability: &CallableRealizationCapabilityV1,
    limits: &ValidationLimits,
) -> Result<(), ArtifactError> {
    match capability {
        CallableRealizationCapabilityV1::Evidenced { selection } => {
            validate_callable_evidence_reference(record, selection.evidence, None)?;
            validate_callable_selection_evidence_references(record, &selection.selection, 0, limits.max_recursion_depth)?;
            for target in &selection.requirement_targets {
                validate_callable_selection_evidence_references(record, &target.selection, 0, limits.max_recursion_depth)?;
            }
        }
        CallableRealizationCapabilityV1::Assumed { .. } => {}
    }
    Ok(())
}

fn validate_callable_contextual_expression(record: CallableAnalysisValidationView<'_>, expression: u32) -> Result<(), ArtifactError> {
    if expression as usize >= record.expressions.len() {
        return Err(invalid("contextual realization references an absent owner-local expression"));
    }
    Ok(())
}

fn validate_callable_contextual_realization_evidence(
    record: CallableAnalysisValidationView<'_>,
    realization: &CallableContextualRealizationV1,
    limits: &ValidationLimits,
) -> Result<(), ArtifactError> {
    if realization.source_range.start > realization.source_range.end {
        return Err(invalid("contextual realization source range is inverted"));
    }
    validate_callable_contextual_expression(record, realization.source_expression)?;
    match &realization.operation {
        CallableContextualRealizationOperationV1::Basis { coefficient, evaluation, .. } => {
            if let CallableRealizationCoefficientV1::One { capability, .. } = coefficient {
                validate_callable_realization_capability_evidence(record, capability, limits)?;
            }
            if let CallableRealizationCoefficientV1::Expression { expression, .. } = coefficient {
                validate_callable_contextual_expression(record, *expression)?;
            }
            if let CallableRealizationEvaluationV1::SourceOperands {
                first,
                second,
                coefficient,
                basis,
            } = evaluation
            {
                for expression in [*first, *second, *coefficient, *basis] {
                    validate_callable_contextual_expression(record, expression)?;
                }
            }
        }
        CallableContextualRealizationOperationV1::RealEmbedding { value, .. } => {
            validate_callable_contextual_expression(record, *value)?;
        }
    }
    validate_callable_realization_capability_evidence(record, &realization.realization, limits)
}

fn allocation_error(error: AllocationError) -> ArtifactError {
    invalid(match error {
        AllocationError::Exhausted => "semantic world allocation budget exceeded",
        AllocationError::Overflow => "semantic world allocation layout overflow",
        AllocationError::Failed => "semantic world allocation failed",
        AllocationError::UnaccountedBoundary => "semantic world has an unaccounted allocation boundary",
    })
}

fn is_record_row_kind(kind: &crate::semantic::type_store::KindV1) -> bool {
    matches!(
        kind,
        crate::semantic::type_store::KindV1::RecordRow | crate::semantic::type_store::KindV1::Row { .. }
    )
}

#[cfg(test)]
mod pack_field_wire_tests {
    use super::*;
    use crate::semantic::type_store::{TupleElementV1, TupleRemainderV1, TupleV1, TypeV1};

    #[test]
    fn pack_field_tag_requires_v47() {
        let row = CallableAssociatedResolutionKindV1::DataExpansionField {
            logical_index: 2,
            value_type: ArtifactTypeId(5),
        };
        let mut writer = BinaryWriter::new();
        row.write(&mut writer).unwrap();
        let bytes = writer.into_vec();
        for schema in [SEMANTIC_WORLD_SCHEMA_V46, SEMANTIC_WORLD_SCHEMA_V47] {
            let mut allocations = AllocationBudget::new(1024);
            let mut input = Decode {
                reader: BinaryReader::new(&bytes),
                limits: ValidationLimits::default(),
                allocations: &mut allocations,
                items_left: 100,
                depth: 0,
                semantic_world_schema: Some(schema),
            };
            let result = CallableAssociatedResolutionKindV1::read(&mut input);
            if schema == SEMANTIC_WORLD_SCHEMA_V46 {
                assert!(result.is_err());
            } else {
                assert_eq!(result.unwrap(), row);
            }
        }
    }

    #[test]
    fn pack_field_authority_rejects_malformed_rows() {
        let owner = StableDeclarationRef {
            module: StableModuleRef {
                project: StableProjectRef::Builtin {
                    namespace: telos_common::identity::BUILTIN_UNIVERSE.namespace.into(),
                    version: telos_common::identity::BUILTIN_UNIVERSE.version.into(),
                },
                path: Box::new(["pack".into()]),
            },
            path: Box::new(["Pack".into()]),
        };
        let mut pack = TupleV1 {
            elements: vec![TupleElementV1 {
                label: Some("label".into()),
                ty: ArtifactTypeId(2),
            }],
            positionals: TupleRemainderV1::None,
            labeled: TupleRemainderV1::None,
        };
        let valid = |owner: &StableDeclarationRef, family, pack: &TupleV1, index, ty| {
            closed_pack_field_is_valid(owner, family, &TypeV1::Pack { pack: pack.clone() }, index, ty)
        };
        assert!(valid(&owner, None, &pack, 0, ArtifactTypeId(2)));
        assert!(!valid(&owner, None, &pack, 1, ArtifactTypeId(2)));
        assert!(!valid(&owner, None, &pack, 0, ArtifactTypeId(3)));
        let mut wrong_owner = owner.clone();
        wrong_owner.module.path = Box::new(["other".into()]);
        assert!(!valid(&wrong_owner, None, &pack, 0, ArtifactTypeId(2)));
        let family = AssociatedFamilyIdentityV1 {
            owner: owner.clone(),
            selector: TypeMemberSelectorV1::Subscript,
        };
        assert!(!valid(&owner, Some(&family), &pack, 0, ArtifactTypeId(2)));
        pack.elements[0].label = None;
        assert!(!valid(&owner, None, &pack, 0, ArtifactTypeId(2)));
        pack.elements[0].label = Some("label".into());
        pack.positionals = TupleRemainderV1::Unconstrained;
        assert!(!valid(&owner, None, &pack, 0, ArtifactTypeId(2)));
        pack.positionals = TupleRemainderV1::None;
        pack.labeled = TupleRemainderV1::Unconstrained;
        assert!(!valid(&owner, None, &pack, 0, ArtifactTypeId(2)));
    }
}

#[cfg(test)]
mod budget_kind_wire_tests {
    use super::*;

    #[test]
    fn budget_kind_tags_are_stable_and_new_dimensions_are_v9_only() {
        let cases = [
            (CallableBudgetKindV1::Steps, 0),
            (CallableBudgetKindV1::RelationPairs, 1),
            (CallableBudgetKindV1::SccIterations, 2),
            (CallableBudgetKindV1::TypeDepth, 3),
            (CallableBudgetKindV1::DiagnosticNotes, 4),
            (CallableBudgetKindV1::ResidualNodes, 5),
            (CallableBudgetKindV1::StaticFuel, 6),
            (CallableBudgetKindV1::StaticSemanticBytes, 7),
            (CallableBudgetKindV1::StaticCallDepth, 8),
        ];

        for (kind, tag) in cases {
            let mut writer = BinaryWriter::new();
            kind.write(&mut writer).expect("budget kind encodes");
            assert_eq!(writer.into_vec(), [tag], "{kind:?} retains its explicit wire tag");

            let decode = |schema| {
                let bytes = [tag];
                let mut allocations = AllocationBudget::new(1024);
                let mut input = Decode {
                    reader: BinaryReader::new(&bytes),
                    limits: ValidationLimits::default(),
                    allocations: &mut allocations,
                    items_left: 100,
                    depth: 0,
                    semantic_world_schema: Some(schema),
                };
                CallableBudgetKindV1::read(&mut input)
            };

            assert_eq!(decode(SEMANTIC_WORLD_SCHEMA_V9).expect("V9 tag decodes"), kind);
            if tag <= 5 {
                assert_eq!(decode(SEMANTIC_WORLD_SCHEMA_V8).expect("legacy tag decodes in V8"), kind);
            } else {
                assert!(decode(SEMANTIC_WORLD_SCHEMA_V8).is_err(), "V8 rejects V9-only {kind:?}");
            }
        }
    }
}

#[cfg(test)]
mod constructor_initialization_fingerprint_wire_tests {
    use super::*;

    #[test]
    fn v15_round_trips_all_bits_and_v14_widens_legacy_u64() {
        let expected = Fingerprint128::from_u128(0x689a_1121_1193_98a9_89de_4665_f4f8_0a65);
        let mut current_bytes = BinaryWriter::new();
        expected.write(&mut current_bytes).expect("V15 fingerprint encodes");
        let current_bytes = current_bytes.into_vec();
        assert_eq!(current_bytes.len(), 16);

        let mut current_allocations = AllocationBudget::new(1024);
        let mut current_input = Decode {
            reader: BinaryReader::new(&current_bytes),
            limits: ValidationLimits::default(),
            allocations: &mut current_allocations,
            items_left: 100,
            depth: 0,
            semantic_world_schema: Some(SEMANTIC_WORLD_SCHEMA_V15),
        };
        assert_eq!(
            read_constructor_input_fingerprint(&mut current_input).expect("V15 fingerprint decodes"),
            expected
        );
        assert!(!current_input.reader.has_remaining());

        let legacy_value = u64::from_be_bytes(expected.0[8..].try_into().expect("fingerprint low half is eight bytes"));
        let mut legacy_bytes = BinaryWriter::new();
        legacy_bytes.write_u64(legacy_value);
        let legacy_bytes = legacy_bytes.into_vec();
        let mut legacy_allocations = AllocationBudget::new(1024);
        let mut legacy_input = Decode {
            reader: BinaryReader::new(&legacy_bytes),
            limits: ValidationLimits::default(),
            allocations: &mut legacy_allocations,
            items_left: 100,
            depth: 0,
            semantic_world_schema: Some(SEMANTIC_WORLD_SCHEMA_V14),
        };
        assert_eq!(
            read_constructor_input_fingerprint(&mut legacy_input).expect("V14 fingerprint decodes"),
            Fingerprint128::from_u128(legacy_value as u128)
        );
        assert!(!legacy_input.reader.has_remaining());
    }
}

#[cfg(test)]
mod native_surface_identity_wire_tests {
    use super::*;

    #[test]
    fn v16_preserves_typed_arm_and_v15_defaults_to_mono_arm() {
        let legacy = Some(NativeSurfaceIdV1 {
            owner: "Int".into(),
            side: 0,
            selector: "~/(_)".into(),
        });
        let mut legacy_writer = BinaryWriter::new();
        legacy.write(&mut legacy_writer).unwrap();
        let legacy_bytes = legacy_writer.into_vec();
        let mut legacy_allocations = AllocationBudget::new(4096);
        let mut legacy_input = Decode {
            reader: BinaryReader::new(&legacy_bytes),
            limits: ValidationLimits::default(),
            allocations: &mut legacy_allocations,
            items_left: 100,
            depth: 0,
            semantic_world_schema: Some(SEMANTIC_WORLD_SCHEMA_V15),
        };
        let mono = read_native_surface_id(&mut legacy_input).unwrap().unwrap();
        assert_eq!((&*mono.owner, mono.side, &*mono.selector, &*mono.arm), ("Int", 0, "~/(_)", ""));
        assert!(!legacy_input.reader.has_remaining());

        let typed = Some(NativeSurfaceIdV2 { arm: "Float".into(), ..mono });
        let mut writer = BinaryWriter::new();
        typed.write(&mut writer).unwrap();
        let bytes = writer.into_vec();
        let mut allocations = AllocationBudget::new(4096);
        let mut input = Decode {
            reader: BinaryReader::new(&bytes),
            limits: ValidationLimits::default(),
            allocations: &mut allocations,
            items_left: 100,
            depth: 0,
            semantic_world_schema: Some(SEMANTIC_WORLD_SCHEMA_V16),
        };
        assert_eq!(read_native_surface_id(&mut input).unwrap(), typed);
        assert!(!input.reader.has_remaining());
    }
}

#[cfg(test)]
mod tuple_construction_wire_tests {
    use super::*;

    #[test]
    fn v58_v59_legacy_tuple_rows_upgrade_mandatory_types() {
        let span = SpanV1 { start: 1, end: 20 };
        let legacy = vec![CallableTupleConstructionV58 {
            expression: 1,
            source: span.clone(),
            result_type: ArtifactTypeId(7),
            contributions: vec![
                CallableTupleConstructionContributionV58::Positional {
                    source: span.clone(),
                    value_expression: 2,
                    value_type: ArtifactTypeId(8),
                },
                CallableTupleConstructionContributionV58::Labeled {
                    source: span.clone(),
                    label: CallableTupleConstructionLabelV1::Exact {
                        symbol: "key".into(),
                        key_expression: Some(3),
                    },
                    value_expression: 4,
                    value_type: ArtifactTypeId(9),
                },
                CallableTupleConstructionContributionV58::Expand {
                    source: span.clone(),
                    mode: CallableTupleExpansionModeV1::Positional,
                    value_expression: 5,
                    source_type: ArtifactTypeId(10),
                    admission: CallableTupleExpansionAdmissionV1::Iteration { item_type: ArtifactTypeId(11) },
                },
            ],
        }];
        let expected = CallableTupleConstructionRowsV1(vec![CallableTupleConstructionV1 {
            expression: 1,
            source: span.clone(),
            result_type: Some(ArtifactTypeId(7)),
            contributions: vec![
                CallableTupleConstructionContributionV1::Positional {
                    source: span.clone(),
                    value_expression: 2,
                    value_type: Some(ArtifactTypeId(8)),
                },
                CallableTupleConstructionContributionV1::Labeled {
                    source: span.clone(),
                    label: CallableTupleConstructionLabelV1::Exact {
                        symbol: "key".into(),
                        key_expression: Some(3),
                    },
                    value_expression: 4,
                    value_type: Some(ArtifactTypeId(9)),
                },
                CallableTupleConstructionContributionV1::Expand {
                    source: span.clone(),
                    mode: CallableTupleExpansionModeV1::Positional,
                    value_expression: 5,
                    source_type: ArtifactTypeId(10),
                    admission: CallableTupleExpansionAdmissionV1::Iteration { item_type: ArtifactTypeId(11) },
                },
            ],
        }]);
        let mut writer = BinaryWriter::new();
        legacy.write(&mut writer).unwrap();
        let bytes = writer.into_vec();
        for schema in [SEMANTIC_WORLD_SCHEMA_V58, SEMANTIC_WORLD_SCHEMA_V59] {
            let mut allocations = AllocationBudget::new(4096);
            let mut input = Decode {
                reader: BinaryReader::new(&bytes),
                limits: ValidationLimits::default(),
                allocations: &mut allocations,
                items_left: 100,
                depth: 0,
                semantic_world_schema: Some(schema),
            };
            assert_eq!(CallableTupleConstructionRowsV1::read(&mut input).unwrap(), expected);
            assert!(!input.reader.has_remaining());
        }
    }
}

#[cfg(test)]
mod case_trait_dispatch_wire_tests {
    use super::*;
    use crate::semantic::type_store::ArtifactTypeParameterId;

    fn owner() -> StableDeclarationRef {
        StableDeclarationRef {
            module: StableModuleRef {
                project: StableProjectRef::Builtin {
                    namespace: telos_common::identity::BUILTIN_UNIVERSE.namespace.into(),
                    version: telos_common::identity::BUILTIN_UNIVERSE.version.into(),
                },
                path: vec!["case_trait_wire".into()].into_boxed_slice(),
            },
            path: vec!["Comparison".into()].into_boxed_slice(),
        }
    }

    fn row() -> CallableCaseTraitDispatchV1 {
        let owner = owner();
        CallableCaseTraitDispatchV1 {
            expression: 2,
            operator: CaseTraitOperatorV1::GreaterThan,
            match_expression: 0,
            arm_index: 0,
            variant: StableVariantRef {
                owner: owner.clone(),
                selector: "Greater(_,_)".into(),
            },
            constructor_parameter: ArtifactTypeParameterId(1),
            trait_declaration: owner.clone(),
            requirement: CallableRequirementIdentityV1 {
                owner,
                selector: ">(_)".into(),
                side: 0,
            },
            slot: 1,
            left_expression: 3,
            right_expression: 4,
        }
    }

    #[test]
    fn enclosing_match_result_allows_only_ready_or_dynamic_boundary_status() {
        assert!(case_match_result_status_supports_proof(&CallableExpressionStatusV1::Ready));
        assert!(case_match_result_status_supports_proof(&CallableExpressionStatusV1::DynamicBoundary {
            reason: crate::semantic::aggregates::DynamicReasonV1::ExplicitEscape,
        }));

        for status in [
            CallableExpressionStatusV1::Invalid { cause: 0 },
            CallableExpressionStatusV1::Suppressed {
                cause: CallableSuppressionCauseV1::Multiple,
            },
            CallableExpressionStatusV1::Blocked {
                reason: CallableBlockReasonV1::RecursiveFixpoint,
            },
            CallableExpressionStatusV1::Cancelled,
            CallableExpressionStatusV1::BudgetExceeded {
                report: CallableBudgetReportV1 {
                    kind: CallableBudgetKindV1::Steps,
                    limit: 1,
                    used: 2,
                },
            },
        ] {
            assert!(
                !case_match_result_status_supports_proof(&status),
                "unexpectedly accepted match result status: {status:?}"
            );
        }
    }

    #[test]
    #[ignore = "explicit real-artifact debug qualification"]
    fn invocation_signature_index_universe_debug() {
        use std::time::Instant;
        let limits = ValidationLimits::default();
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../artifacts/universe.telosc");
        let bytes = std::fs::read(path).expect("read pinned Universe");
        let container = crate::container::TeloscContainerView::parse(&bytes, &limits).unwrap();
        let world = SemanticWorldV4::decode(container.require_section(crate::section::SectionKind::SemanticWorld).unwrap(), &limits).unwrap();
        let indexed = SemanticWorldValidationView::from(&world);
        let scan = SemanticWorldValidationView {
            scan_callable_signatures: true,
            scan_declaration_shells: true,
            ..indexed
        };
        let signatures_only = SemanticWorldValidationView {
            scan_declaration_shells: true,
            ..indexed
        };
        let shells_only = SemanticWorldValidationView {
            scan_callable_signatures: true,
            ..indexed
        };
        for row in &world.callable_signatures {
            assert_eq!(indexed.invocation_signature(&row.callable), scan.invocation_signature(&row.callable));
        }
        let run = |view: &SemanticWorldValidationView<'_>, remaining| {
            let mut budget = AllocationBudget::new(remaining);
            let start = Instant::now();
            let result = view.validate_inner(&limits, &mut budget);
            (
                result.map_err(|error| error.to_string()),
                budget.requested(),
                start.elapsed().as_secs_f64() * 1000.0,
            )
        };
        let cap = limits.max_decoded_section_bytes as usize;
        let mut samples = Vec::new();
        for i in 0..5 {
            let (a, b) = if i % 2 == 0 {
                (run(&scan, cap), run(&indexed, cap))
            } else {
                let b = run(&indexed, cap);
                (run(&scan, cap), b)
            };
            assert_eq!(a.0, b.0);
            assert!(b.0.is_ok(), "{:?}", b.0);
            assert_eq!(a.1, b.1);
            samples.push((a.2, b.2));
        }
        let (_, expected_charge, _) = run(&indexed, cap);
        let mut attribution = Vec::new();
        let arms = [scan, signatures_only, shells_only, indexed];
        for trial in 0..8 {
            let mut times = [0.0; 4];
            for offset in 0..4 {
                let i = (trial + offset) % 4;
                let (result, charge, elapsed) = run(&arms[i], cap);
                assert!(result.is_ok());
                assert_eq!(charge, expected_charge);
                times[i] = elapsed;
            }
            attribution.push(times);
        }
        eprintln!("attribution [scan, signatures-only, shells-only, both] ms={attribution:?}");
        let (_, charge, _) = run(&indexed, cap);
        assert!(charge > 0);
        let a = run(&scan, charge - 1);
        let b = run(&indexed, charge - 1);
        assert!(a.0.is_err());
        assert_eq!((a.0, a.1), (b.0, b.1));
        eprintln!(
            "Universe signatures={} validation charge={} scan/indexed ms={samples:?}",
            world.callable_signatures.len(),
            charge
        );
        // A malformed shell table must reject before ordered lookups, with
        // the same first failure and allocation ledger.
        let mut malformed = world.clone();
        malformed.structural_contracts.declaration_shells.swap(0, 1);
        let malformed_indexed = SemanticWorldValidationView::from(&malformed);
        let malformed_scan = SemanticWorldValidationView {
            scan_callable_signatures: true,
            scan_declaration_shells: true,
            ..malformed_indexed
        };
        let a = run(&malformed_scan, cap);
        let b = run(&malformed_indexed, cap);
        assert!(a.0.is_err());
        assert_eq!((a.0, a.1), (b.0, b.1));
        let structural = &world.structural_contracts;
        let old = StructuralValidationAuthority::V2(structural);
        let new = StructuralValidationAuthority::V2Ordered(structural);
        for shell in &structural.declaration_shells {
            let owner = &shell.declaration;
            assert_eq!(old.has_declaration(owner), new.has_declaration(owner));
            assert_eq!(old.is_upstream(owner), new.is_upstream(owner));
            assert_eq!(old.declaration_generic_signature(owner), new.declaration_generic_signature(owner));
            let mut absent = owner.clone();
            absent.path = vec!["<absent-owner-probe>".into()].into_boxed_slice();
            assert_eq!(old.has_declaration(&absent), new.has_declaration(&absent));
            assert_eq!(old.declaration_generic_signature(&absent), new.declaration_generic_signature(&absent));
        }
        let absent_project = StableProjectRef::Builtin {
            namespace: "absent-probe".into(),
            version: "0".into(),
        };
        assert_eq!(old.is_upstream_project(&absent_project), new.is_upstream_project(&absent_project));
        let timed_shells = |authority: StructuralValidationAuthority<'_>| {
            let start = Instant::now();
            for shell in &structural.declaration_shells {
                assert!(std::hint::black_box(authority.has_declaration(std::hint::black_box(&shell.declaration))));
            }
            start.elapsed().as_secs_f64() * 1000.0
        };
        let mut shell_pairs = Vec::new();
        for i in 0..5 {
            shell_pairs.push(if i % 2 == 0 {
                (timed_shells(old), timed_shells(new))
            } else {
                let b = timed_shells(new);
                (timed_shells(old), b)
            });
        }
        eprintln!("shell count={} scan/indexed ms={shell_pairs:?}", structural.declaration_shells.len());
        // Isolate signature lookup cost using actual canonical keys.
        for count in [64, 256, 1024, world.callable_signatures.len()] {
            let indexed = SemanticWorldValidationView {
                callable_signatures: &world.callable_signatures[..count],
                ..indexed
            };
            let scan = SemanticWorldValidationView {
                scan_callable_signatures: true,
                ..indexed
            };
            let timed = |view: &SemanticWorldValidationView<'_>| {
                let start = Instant::now();
                for row in view.callable_signatures {
                    assert!(std::hint::black_box(view.invocation_signature(std::hint::black_box(&row.callable))).is_some());
                }
                start.elapsed().as_secs_f64() * 1000.0
            };
            let mut pairs = Vec::new();
            for i in 0..5 {
                pairs.push(if i % 2 == 0 {
                    (timed(&scan), timed(&indexed))
                } else {
                    let b = timed(&indexed);
                    (timed(&scan), b)
                });
            }
            eprintln!("signature count={count} scan/indexed ms={pairs:?}");
        }
    }

    #[test]
    fn header_iteration_ordinal_requires_v76() {
        let ordinal = IterationHeaderOrdinalV1(3);
        let mut out = BinaryWriter::new();
        out.legacy_pre_v76_world = true;
        assert!(ordinal.write(&mut out).is_err());
        let mut out = BinaryWriter::new();
        ordinal.write(&mut out).unwrap();
        let bytes = out.into_vec();
        let read = |schema| {
            let mut allocations = AllocationBudget::new(4096);
            IterationHeaderOrdinalV1::read(&mut Decode {
                reader: BinaryReader::new(&bytes),
                limits: ValidationLimits::default(),
                allocations: &mut allocations,
                items_left: 100,
                depth: 0,
                semantic_world_schema: Some(schema),
            })
        };
        assert!(read(SEMANTIC_WORLD_SCHEMA_V75).is_err());
        assert_eq!(read(SEMANTIC_WORLD_SCHEMA_V76).unwrap(), ordinal);
    }

    #[test]
    fn header_dispatch_ordinal_requires_v75() {
        let ordinal = HeaderConstraintOrdinalV1(3);
        let mut out = BinaryWriter::new();
        out.legacy_pre_v75_world = true;
        assert!(ordinal.write(&mut out).is_err());
        let mut out = BinaryWriter::new();
        ordinal.write(&mut out).unwrap();
        let bytes = out.into_vec();
        let read = |schema| {
            let mut allocations = AllocationBudget::new(4096);
            HeaderConstraintOrdinalV1::read(&mut Decode {
                reader: BinaryReader::new(&bytes),
                limits: ValidationLimits::default(),
                allocations: &mut allocations,
                items_left: 100,
                depth: 0,
                semantic_world_schema: Some(schema),
            })
        };
        assert!(read(SEMANTIC_WORLD_SCHEMA_V74).is_err());
        assert_eq!(read(SEMANTIC_WORLD_SCHEMA_V75).unwrap(), ordinal);
    }

    fn decode(bytes: &[u8], schema: u32, limits: ValidationLimits) -> (CallableCaseTraitDispatchRowsV1, usize) {
        let mut allocations = AllocationBudget::new(4096);
        let mut input = Decode {
            reader: BinaryReader::new(bytes),
            limits,
            allocations: &mut allocations,
            items_left: 100,
            depth: 0,
            semantic_world_schema: Some(schema),
        };
        let decoded = CallableCaseTraitDispatchRowsV1::read(&mut input).unwrap();
        (decoded, input.reader.remaining())
    }

    fn result_binding_row() -> CallableCheckedCaseResultBindingV1 {
        let subject = row();
        CallableCheckedCaseResultBindingV1 {
            binding: 7,
            producer_expression: 9,
            match_expression: subject.match_expression,
            arm_index: subject.arm_index,
            variant: subject.variant,
            constructor_parameter: subject.constructor_parameter,
        }
    }

    fn decode_result_bindings(bytes: &[u8], schema: u32) -> (CallableCheckedCaseResultBindingRowsV1, usize) {
        let mut allocations = AllocationBudget::new(4096);
        let mut input = Decode {
            reader: BinaryReader::new(bytes),
            limits: ValidationLimits::default(),
            allocations: &mut allocations,
            items_left: 100,
            depth: 0,
            semantic_world_schema: Some(schema),
        };
        let decoded = CallableCheckedCaseResultBindingRowsV1::read(&mut input).unwrap();
        (decoded, input.reader.remaining())
    }

    #[test]
    fn v48_case_trait_rows_round_trip_and_are_not_read_as_v47() {
        const { assert!(SEMANTIC_WORLD_SCHEMA_CURRENT >= SEMANTIC_WORLD_SCHEMA_V55) };
        let expected = CallableCaseTraitDispatchRowsV1(vec![row()]);
        let mut writer = BinaryWriter::new();
        expected.write(&mut writer).unwrap();
        let bytes = writer.into_vec();

        let (current, remaining) = decode(&bytes, SEMANTIC_WORLD_SCHEMA_V48, ValidationLimits::default());
        assert_eq!(current, expected);
        assert_eq!(remaining, 0);

        let (legacy, remaining) = decode(&bytes, SEMANTIC_WORLD_SCHEMA_V47, ValidationLimits::default());
        assert!(legacy.rows().is_empty(), "V47 must not infer V48 authority");
        assert!(remaining > 0, "V47 must leave the V48-only bytes unconsumed");
    }

    #[test]
    fn v52_result_binding_rows_round_trip_and_are_not_read_as_v51() {
        let expected = CallableCheckedCaseResultBindingRowsV1(vec![result_binding_row()]);
        let mut writer = BinaryWriter::new();
        expected.write(&mut writer).unwrap();
        let bytes = writer.into_vec();

        let (current, remaining) = decode_result_bindings(&bytes, SEMANTIC_WORLD_SCHEMA_V52);
        assert_eq!(current, expected);
        assert_eq!(remaining, 0);

        let (legacy, remaining) = decode_result_bindings(&bytes, SEMANTIC_WORLD_SCHEMA_V51);
        assert!(legacy.0.is_empty(), "V51 must not infer V52 binding provenance");
        assert!(remaining > 0, "V51 must leave V52-only proof bytes for the enclosing decoder to reject");
    }

    #[test]
    fn equal_case_trait_operator_tag_is_gated_at_v50() {
        let mut writer = BinaryWriter::new();
        CaseTraitOperatorV1::Equal.write(&mut writer).unwrap();
        let bytes = writer.into_vec();

        for (schema, accepted) in [(SEMANTIC_WORLD_SCHEMA_V49, false), (SEMANTIC_WORLD_SCHEMA_V50, true)] {
            let mut allocations = AllocationBudget::new(4096);
            let mut input = Decode {
                reader: BinaryReader::new(&bytes),
                limits: ValidationLimits::default(),
                allocations: &mut allocations,
                items_left: 100,
                depth: 0,
                semantic_world_schema: Some(schema),
            };
            let decoded = CaseTraitOperatorV1::read(&mut input);
            if accepted {
                assert_eq!(decoded.unwrap(), CaseTraitOperatorV1::Equal);
                assert!(!input.reader.has_remaining());
            } else {
                assert!(decoded.is_err(), "V49 must reject the Equal-only V50 operator tag");
            }
        }
    }

    #[test]
    fn complete_v47_callable_records_preserve_alignment_and_absent_case_authority() {
        let callable = StableCallableRef {
            owner: StableCallableOwnerRef::Declaration(owner()),
            side: StableDispatchSide::Instance,
            selector: "compare".into(),
        };
        let unknown = TypeKnowledgeV1::Unknown {
            reason: UnknownReasonV1::NoTypeEvidence,
        };
        let legacy = CallableAnalysisRecordV1 {
            callable: callable.clone(),
            body_source_owner: None,
            body_range: SpanV1 { start: 2, end: 15 },
            status: CallableAnalysisStatusV1::Complete,
            exits_unreachable: true,
            flow_graph: CallableFlowGraphV1 {
                nodes: vec![],
                edges: vec![],
                entry: None,
                exits: vec![],
            },
            constructor_super_initializer: None,
            expressions: vec![],
            conformance_evidence: vec![],
            bindings: vec![],
            for_iteration_lanes: vec![],
            positional_expansions: vec![],
            known_invalid_positional_expansions: vec![],
            type_tests: vec![],
            existential_coercions: vec![],
            sequence_literals: vec![],
            associated_resolutions: vec![],
            callable_reference_resolutions: vec![],
            family_applications: vec![],
            local_proof_graph: None,
            match_resolutions: vec![CallableMatchResolutionV1 {
                expression: 3,
                scrutinee: unknown.clone(),
                initial_space: CallablePatternSpaceV1::Empty,
                arms: vec![],
                result: unknown,
                exhaustiveness: CallableExhaustivenessV1::Proven,
                scrutinee_expression: CallableMatchScrutineeExpressionV1(None),
            }],
            pattern_site_resolutions: vec![],
            entry_flow: CallableFlowStateSummaryV1 {
                bindings: vec![],
                fields: vec![],
                fact_count: 17,
            },
            normal_returns: vec![],
            throws: vec![],
            return_validation: ReturnContractValidationV1::NotApplicable,
            explanations: vec![],
            return_explanation: None,
            diagnostic_cause_count: 4,
            diagnostics: vec![],
            dependencies: vec![callable],
            semantic_dependencies: vec![],
            match_test_resolutions: CallableMatchTestTableV1::default(),
        };
        let mut expected = CallableAnalysisRecordV2::from_v1_with_observed_import_phases(legacy, vec![]);
        expected.checked_case_operators.legacy = true;

        // Write the complete historical layout, omitting the V49 match field
        // and the V48 trailing case table. A second record checks alignment.
        let mut writer = BinaryWriter::new();
        for _ in 0..2 {
            macro_rules! fields {
                ($($field:ident),+ $(,)?) => { $(expected.$field.write(&mut writer).unwrap();)+ };
            }
            fields!(
                callable,
                body_source_owner,
                body_range,
                status,
                exits_unreachable,
                flow_graph,
                constructor_super_initializer,
                expressions,
                conformance_evidence,
                bindings,
                for_iteration_lanes,
                positional_expansions,
                known_invalid_positional_expansions,
                type_tests,
                existential_coercions,
                sequence_literals,
                associated_resolutions,
                callable_reference_resolutions,
                family_applications,
                local_proof_graph
            );
            1u32.write(&mut writer).unwrap();
            let row = &expected.match_resolutions[0];
            row.expression.write(&mut writer).unwrap();
            row.scrutinee.write(&mut writer).unwrap();
            row.initial_space.write(&mut writer).unwrap();
            row.arms.write(&mut writer).unwrap();
            row.result.write(&mut writer).unwrap();
            row.exhaustiveness.write(&mut writer).unwrap();
            fields!(
                pattern_site_resolutions,
                entry_flow,
                normal_returns,
                throws,
                return_validation,
                explanations,
                return_explanation,
                diagnostic_cause_count,
                diagnostics,
                dependencies,
                semantic_dependencies,
                observed_import_phases
            );
        }
        let bytes = writer.into_vec();
        let mut allocations = AllocationBudget::new(1 << 20);
        let mut input = Decode {
            reader: BinaryReader::new(&bytes),
            limits: ValidationLimits::default(),
            allocations: &mut allocations,
            items_left: 1000,
            depth: 0,
            semantic_world_schema: Some(SEMANTIC_WORLD_SCHEMA_V47),
        };
        for _ in 0..2 {
            let decoded = CallableAnalysisRecordV2::read(&mut input).expect("complete V47 callable record");
            assert_eq!(decoded, expected);
            assert!(decoded.case_trait_dispatches.is_empty());
            assert_eq!(decoded.match_resolutions[0].scrutinee_expression.0, None);
        }
        assert!(!input.reader.has_remaining());
    }

    #[test]
    fn case_trait_row_decode_obeys_semantic_family_budget() {
        let mut writer = BinaryWriter::new();
        CallableCaseTraitDispatchRowsV1(vec![row()]).write(&mut writer).unwrap();
        let bytes = writer.into_vec();
        let limits = ValidationLimits {
            max_semantic_entries_per_family: 0,
            ..ValidationLimits::default()
        };
        let mut allocations = AllocationBudget::new(4096);
        let mut input = Decode {
            reader: BinaryReader::new(&bytes),
            limits,
            allocations: &mut allocations,
            items_left: 100,
            depth: 0,
            semantic_world_schema: Some(SEMANTIC_WORLD_SCHEMA_V48),
        };
        assert!(CallableCaseTraitDispatchRowsV1::read(&mut input).is_err());
    }

    #[test]
    fn selector_base_pattern_rejects_reserved_tag_2_and_roundtrips_0_1_3() {
        // R2: tag 2 is permanently reserved for PortableSurfaceRestDomainV1::Declared.
        let hostile_bytes = vec![2u8];
        let mut allocations = AllocationBudget::new(4096);
        let mut input = Decode {
            reader: BinaryReader::new(&hostile_bytes),
            limits: ValidationLimits::default(),
            allocations: &mut allocations,
            items_left: 100,
            depth: 0,
            semantic_world_schema: Some(SEMANTIC_WORLD_SCHEMA_CURRENT),
        };
        assert!(
            SelectorBasePatternV1::read(&mut input).is_err(),
            "reserved tag 2 MUST be rejected by SelectorBasePatternV1::read"
        );

        for variant in [
            SelectorBasePatternV1::Named { name: "write".into() },
            SelectorBasePatternV1::Subscript,
            SelectorBasePatternV1::Any,
        ] {
            let mut writer = BinaryWriter::new();
            variant.write(&mut writer).expect("write SelectorBasePatternV1");
            let bytes = writer.into_vec();
            let mut alloc = AllocationBudget::new(4096);
            let mut dec = Decode {
                reader: BinaryReader::new(&bytes),
                limits: ValidationLimits::default(),
                allocations: &mut alloc,
                items_left: 100,
                depth: 0,
                semantic_world_schema: Some(SEMANTIC_WORLD_SCHEMA_CURRENT),
            };
            let decoded = SelectorBasePatternV1::read(&mut dec).expect("read SelectorBasePatternV1");
            assert_eq!(decoded, variant);
            assert!(!dec.reader.has_remaining());
        }
    }
}
