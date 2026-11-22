//! Authoritative `.telosc` `ATTRIBUTES` section (`TAG_ATTRIBUTES = 9`).
//!
//! Persists normalized declaration-scoped attribute publications and compiler-
//! certified pending executable recipes (`MethodAttributeChain::Pending`, hidden
//! layout schemas without physical offsets, P5 representation lowering specs,
//! and P4.2 registration specs). Never persists `Ready` runtime chains,
//! `StorageCell` capabilities, activation tokens, heap handles, or physical
//! slot offsets.

use crate::executable::constant::StableClassRefV1;
use crate::executable::semantic::{
    PortableCallEnvironmentId, PortableConformanceSlotV1, PortableDataConstructionV1, PortableFieldKeyV1, PortableRuntimeTypeRecipeV1,
    PortableSemanticPoolV1, PortableTypeParameterRefV1,
};
use crate::module_world::{Decode, SpanV1, Wire, invalid, record, tagged};
use crate::semantic::static_value::{FieldKeyV1, SequenceFamilyV1};
use crate::semantic::type_store::{ArtifactTypeId, ArtifactTypeParameterId};
use crate::semantic::world::{CallableConformanceEvidenceNodeV1, GenericConformanceKeyV1};
use crate::{ArtifactError, BinaryReader, BinaryWriter, CodecError, ValidationLimits};
use telos_type_meta::allocation::{AllocationBudget, AllocationError};
use telos_type_meta::identity::{
    StableCallableRef, StableDataComponentRef, StableDeclarationRef, StableFieldRef, StableModuleRef, StableVariantRef,
};

pub const ATTRIBUTE_SECTION_SCHEMA_V1: u32 = 1;

/// Allocation and structural bounds for decoding `SectionKind::Attributes`.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct AttributeSectionLimitsV1 {
    pub max_modules: usize,
    pub max_declarations: usize,
    pub max_applications: usize,
    pub max_effects: usize,
    pub max_hidden_slots: usize,
    pub max_chains: usize,
    pub max_mediators: usize,
    pub max_representations: usize,
    pub max_registrations: usize,
    pub max_pending_providers: usize,
    pub max_forward_recipes: usize,
    pub max_static_descriptors: usize,
}

impl Default for AttributeSectionLimitsV1 {
    fn default() -> Self {
        Self {
            max_modules: 10_000,
            max_declarations: 200_000,
            max_applications: 500_000,
            max_effects: 500_000,
            max_hidden_slots: 500_000,
            max_chains: 500_000,
            max_mediators: 1_000_000,
            max_representations: 500_000,
            max_registrations: 500_000,
            max_pending_providers: 200_000,
            max_forward_recipes: 500_000,
            max_static_descriptors: 2_000_000,
        }
    }
}

tagged!(PortableAttributeOwnerV1 {
    0 => Module { module: StableModuleRef },
    1 => Declaration { declaration: StableDeclarationRef },
    2 => Callable { callable: StableCallableRef },
    3 => Field { field: StableFieldRef },
    4 => StoredProperty { callable: StableCallableRef },
    5 => DataComponent { component: StableDataComponentRef },
});

tagged!(PortableAttributeStorageIdV1 {
    0 => Field { field: StableFieldRef },
    1 => DataComponent { component: StableDataComponentRef },
});

record!(PortableAttributeApplicationIdV1 {
    owner: PortableAttributeOwnerV1,
    declaration: StableDeclarationRef,
    name: String,
    occurrence: u32,
});

tagged!(PortableAttributeAnalysisContextV1 {
    0 => ModuleInitialization,
    1 => RequiresContract,
    2 => EnsuresContract,
    3 => ClassInvariant,
});

record!(PortableAttributeArgumentIdV1 {
    owner: PortableAttributeOwnerV1,
    attribute_name: String,
    occurrence: u32,
    argument: u32,
    context: PortableAttributeAnalysisContextV1,
    consumer_callable: Option<StableCallableRef>,
});

tagged!(PortablePrivilegedProtocolV1 {
    0 => Layout,
    1 => Implementation,
    2 => Registration,
    3 => Dynamic,
    4 => DynamicClass,
});

tagged!(PortableTargetViewKindV1 {
    0 => Class,
    1 => Data,
    2 => Callable,
    3 => Getter,
    4 => NullaryMethod,
    5 => UnaryMethod,
    6 => Setter,
    7 => PendingCallable,
    8 => PendingGetter,
    9 => Storage,
    10 => MutableProperty,
    11 => DataComponent,
});

tagged!(PortableWrapperFrameV1 {
    0 => Callable,
    1 => Getter,
    2 => Setter,
});

tagged!(PortableMediationTierV1 {
    0 => Implementation,
    1 => Dynamic,
});

tagged!(PortableAttributeEffectKindV1 {
    0 => HiddenState,
    1 => StorageRepresentation,
    2 => ImplementationTransform,
    3 => ImplementationProvider,
    4 => Registration,
    5 => RuntimeMediation,
});

tagged!(PortableAttributeStageKindV1 {
    0 => Static,
    1 => RuntimeRetained,
});

record!(PortableSemanticTypeBindingV1 {
    parameter: ArtifactTypeParameterId,
    ty: ArtifactTypeId,
});

record!(PortableSemanticConformanceEntryV1 {
    key: GenericConformanceKeyV1,
    evidence_root: u32,
});

record!(PortableStagedCallEvidenceV1 {
    type_bindings: Vec<PortableSemanticTypeBindingV1>,
    evidence_nodes: Vec<CallableConformanceEvidenceNodeV1>,
    conformances: Vec<PortableSemanticConformanceEntryV1>,
});

record!(PortableAttributeStaticRecordEntryV1 {
    key: FieldKeyV1,
    value: PortableAttributeStaticValueV1,
});

record!(PortableAttributeStaticDataComponentV1 {
    index: u32,
    value: PortableAttributeStaticValueV1,
});

record!(PortableAttributeStaticVariantFieldV1 {
    index: u32,
    value: PortableAttributeStaticValueV1,
});

record!(PortableAttributeStaticLabeledEntryV1 {
    label: String,
    value: PortableAttributeStaticValueV1,
});

tagged!(PortableAttributeStaticValueV1 {
    0 => Unit,
    1 => Bool { value: bool },
    2 => Char { scalar: u32 },
    3 => Int { decimal: String },
    4 => Float { bits: u64 },
    5 => String { text: String },
    6 => Symbol { text: String },
    7 => Type { ty: ArtifactTypeId },
    8 => Tuple { elements: Vec<PortableAttributeStaticValueV1> },
    9 => Sequence { family: SequenceFamilyV1, result_type: ArtifactTypeId, elements: Vec<PortableAttributeStaticValueV1> },
    10 => Record { entries: Vec<PortableAttributeStaticRecordEntryV1> },
    11 => Data {
        owner: StableDeclarationRef,
        constructor_owner: StableDeclarationRef,
        result_type: ArtifactTypeId,
        components: Vec<PortableAttributeStaticDataComponentV1>
    },
    12 => Variant {
        variant: StableVariantRef,
        result_type: ArtifactTypeId,
        fields: Vec<PortableAttributeStaticVariantFieldV1>
    },
    13 => Pack {
        positionals: Vec<PortableAttributeStaticValueV1>,
        labeled: Vec<PortableAttributeStaticLabeledEntryV1>
    },
    14 => LayoutSlot {
        application: PortableAttributeApplicationIdV1,
        key: String,
        result_type: ArtifactTypeId
    },
});

tagged!(PortableStagedHookEffectV1 {
    0 => Reserve { key: String, logical: ArtifactTypeId },
    1 => Represent { representation: PortableAttributeStaticValueV1, evidence: PortableStagedCallEvidenceV1 },
    2 => LayoutLookup { key: String, logical: ArtifactTypeId },
    3 => Transform { frame: PortableWrapperFrameV1, transformer: PortableAttributeStaticValueV1, evidence: PortableStagedCallEvidenceV1 },
    4 => Provide { frame: PortableWrapperFrameV1, body: PortableAttributeStaticValueV1, evidence: PortableStagedCallEvidenceV1 },
    5 => Intercept { class_wide: bool, interceptor: PortableAttributeStaticValueV1, evidence: PortableStagedCallEvidenceV1 },
    6 => Publish { key: PortableAttributeStaticValueV1, metadata: PortableAttributeStaticValueV1, evidence: PortableStagedCallEvidenceV1 },
});

tagged!(PortableHookOutcomeV1 {
    0 => Completed { effects: Vec<PortableStagedHookEffectV1> },
    1 => Rejected { message: String },
    2 => Failed { message: String },
});

record!(PortableStagedHookV1 {
    protocol: PortablePrivilegedProtocolV1,
    outcome: PortableHookOutcomeV1,
});

record!(PortableProtocolApplicationV1 {
    protocol: PortablePrivilegedProtocolV1,
    view_kind: PortableTargetViewKindV1,
    view_ty: ArtifactTypeId,
    evidence_nodes: Vec<CallableConformanceEvidenceNodeV1>,
    evidence_root: u32,
});

record!(PortablePrivilegedApplicationV1 {
    attribute_type: ArtifactTypeId,
    host: ArtifactTypeId,
    storage: Option<PortableAttributeStorageIdV1>,
    protocol_heads: Vec<PortablePrivilegedProtocolV1>,
    protocols: Vec<PortableProtocolApplicationV1>,
    configuration: Option<PortableAttributeStaticValueV1>,
    hooks: Vec<PortableStagedHookV1>,
});

record!(PortableAttributePublicationAppV1 {
    application_id: PortableAttributeApplicationIdV1,
    argument_id: PortableAttributeArgumentIdV1,
    source_ordinal: u32,
    stage: PortableAttributeStageKindV1,
    attribute_type: Option<ArtifactTypeId>,
    host: Option<ArtifactTypeId>,
    effects: Vec<PortableAttributeEffectKindV1>,
    has_runtime_retained_value: bool,
    has_closed_runtime_dependencies: bool,
    privileged: Option<PortablePrivilegedApplicationV1>,
});

record!(PortableSemanticHiddenSlotV1 {
    application: PortableAttributeApplicationIdV1,
    key: String,
    logical_type: ArtifactTypeId,
    reservation_ordinal: u32,
});

record!(PortableCallableArgumentPackV1 {
    callable: StableCallableRef,
    pack_type: ArtifactTypeId,
});

record!(PortableDeclarationAttributePublicationV1 {
    owner: StableDeclarationRef,
    applications: Vec<PortableAttributePublicationAppV1>,
    hidden_slots: Vec<PortableSemanticHiddenSlotV1>,
    class_wide_targets: Vec<StableCallableRef>,
    pending_providers: Vec<StableCallableRef>,
    argument_packs: Vec<PortableCallableArgumentPackV1>,
    input_fingerprint: u64,
    product_fingerprint: u64,
    product_digest: u64,
});

record!(PortableAttributeArgumentSummaryV1 {
    id: PortableAttributeArgumentIdV1,
    result_type: Option<ArtifactTypeId>,
    has_error: bool,
    has_closed_runtime_dependencies: bool,
});

record!(PortableModuleAttributeSemanticV1 {
    module: StableModuleRef,
    publications: Vec<PortableDeclarationAttributePublicationV1>,
    extra_argument_analyses: Vec<PortableAttributeArgumentSummaryV1>,
});

// Executable attribute recipes (persisted only when PORTABLE_EXECUTABLE is active).

tagged!(PortableSequenceKindV1 {
    0 => Vector,
    1 => FrozenArray,
});

tagged!(PortableDeferredStructuralKindV1 {
    0 => Tuple,
    1 => Sequence,
    2 => Record,
    3 => Data,
    4 => Variant,
    5 => Pack,
});

record!(PortableMaterializationRecordEntryV1 {
    key: PortableFieldKeyV1,
    value: PortableMaterializationDescriptorV1,
});

record!(PortableMaterializationLabeledEntryV1 {
    label: String,
    value: PortableMaterializationDescriptorV1,
});

tagged!(PortableMaterializationDescriptorV1 {
    0 => Unit,
    1 => Bool { value: bool },
    2 => Char { scalar: u32 },
    3 => Int { decimal: String },
    4 => Float { bits: u64 },
    5 => String { text: String },
    6 => Symbol { text: String },
    7 => Sequence { kind: PortableSequenceKindV1, elements: Vec<PortableMaterializationDescriptorV1> },
    8 => Tuple { elements: Vec<PortableMaterializationDescriptorV1> },
    9 => Record { entries: Vec<PortableMaterializationRecordEntryV1> },
    10 => Pack { positionals: Vec<PortableMaterializationDescriptorV1>, labeled: Vec<PortableMaterializationLabeledEntryV1> },
    11 => NullaryVariant { variant: StableVariantRef },
    12 => Variant { variant: StableVariantRef, payload: Vec<PortableMaterializationDescriptorV1> },
    13 => DeferredStructural { kind: PortableDeferredStructuralKindV1 },
    14 => Unsupported { reason: String },
});

record!(PortableStaticDescriptorRecordEntryV1 {
    key: PortableFieldKeyV1,
    value: PortableStaticDescriptorV1,
});

record!(PortableStaticDescriptorLabeledEntryV1 {
    label: String,
    value: PortableStaticDescriptorV1,
});

tagged!(PortableStaticDescriptorV1 {
    0 => Materialized { descriptor: PortableMaterializationDescriptorV1 },
    1 => Sequence { kind: PortableSequenceKindV1, elements: Vec<PortableStaticDescriptorV1> },
    2 => Tuple { elements: Vec<PortableStaticDescriptorV1> },
    3 => Record { entries: Vec<PortableStaticDescriptorRecordEntryV1> },
    4 => Pack { positionals: Vec<PortableStaticDescriptorV1>, labeled: Vec<PortableStaticDescriptorLabeledEntryV1> },
    5 => Variant { variant: StableVariantRef, payload: Vec<PortableStaticDescriptorV1> },
    6 => Data { construction: PortableDataConstructionV1, components: Vec<PortableStaticDescriptorV1> },
    7 => LayoutSlot { application: PortableAttributeApplicationIdV1, key: String, dynamic_type: Option<PortableRuntimeTypeRecipeV1> },
});

record!(PortableExecutableTypeBindingV1 {
    parameter: PortableTypeParameterRefV1,
    recipe: PortableRuntimeTypeRecipeV1,
});

record!(PortableExecutableConformanceBindingV1 {
    trait_owner: StableDeclarationRef,
    trait_args: Vec<PortableRuntimeTypeRecipeV1>,
    slot_recipe: PortableConformanceSlotV1,
});

record!(PortableExecutableCallEvidenceV1 {
    type_bindings: Vec<PortableExecutableTypeBindingV1>,
    conformance_slots: Vec<PortableExecutableConformanceBindingV1>,
});

record!(PortableProtocolWitnessSpecV1 {
    requirement_owner: StableDeclarationRef,
    requirement_selector: String,
    requirement_side: u8,
    recipe: PortableConformanceSlotV1,
});

record!(PortableAttributeMediatorSpecV1 {
    application: PortableAttributeApplicationIdV1,
    range: SpanV1,
    tier: PortableMediationTierV1,
    frame: PortableWrapperFrameV1,
    value: PortableStaticDescriptorV1,
    evidence: PortableExecutableCallEvidenceV1,
    witness: PortableProtocolWitnessSpecV1,
});

tagged!(PortableAttributeChainBodySpecV1 {
    0 => Declared,
    1 => Provided {
        application: PortableAttributeApplicationIdV1,
        range: SpanV1,
        frame: PortableWrapperFrameV1,
        body: PortableStaticDescriptorV1,
        evidence: PortableExecutableCallEvidenceV1,
        witness: PortableProtocolWitnessSpecV1
    },
});

tagged!(PortableAttributeForwardEvidenceV1 {
    0 => Initiating { slot: u16 },
    1 => Receiver { slot: u16 },
});

record!(PortableAttributeForwardReceiverV1 {
    declaration: StableDeclarationRef,
    parameters: Vec<PortableTypeParameterRefV1>,
    matches_initiating: bool,
    evidence: Vec<Option<PortableAttributeForwardEvidenceV1>>,
});

record!(PortableAttributeForwardRecipeV1 {
    environment: PortableCallEnvironmentId,
    receiver: Option<PortableAttributeForwardReceiverV1>,
});

record!(PortableAttributeForwardTargetRecipesV1 {
    target: StableCallableRef,
    recipes: Vec<PortableAttributeForwardRecipeV1>,
});

record!(PortableAttributeExecutableChainV1 {
    target: StableCallableRef,
    rest_arm_pack: Option<PortableRuntimeTypeRecipeV1>,
    mediators: Vec<PortableAttributeMediatorSpecV1>,
    body: PortableAttributeChainBodySpecV1,
    forward_recipes: Vec<PortableAttributeForwardTargetRecipesV1>,
});

tagged!(PortableAttributeMethodBodyKindV1 {
    0 => Existing,
    1 => AttributeProvided,
});

record!(PortableMethodAttributeChainEntryV1 {
    constant_id: u32,
    callable: StableCallableRef,
    body_kind: PortableAttributeMethodBodyKindV1,
    chain: PortableAttributeExecutableChainV1,
});

record!(PortableHiddenSlotRecipeV1 {
    application: PortableAttributeApplicationIdV1,
    key: String,
    reservation_ordinal: u32,
});

record!(PortableClassHiddenLayoutV1 {
    class: StableClassRefV1,
    slots: Vec<PortableHiddenSlotRecipeV1>,
});

record!(PortableAttributeRepresentationSpecV1 {
    application: PortableAttributeApplicationIdV1,
    range: SpanV1,
    storage: PortableAttributeStorageIdV1,
    representation: PortableStaticDescriptorV1,
    evidence: PortableExecutableCallEvidenceV1,
    physical_type: PortableRuntimeTypeRecipeV1,
    initialize_witness: PortableProtocolWitnessSpecV1,
    read_witness: PortableProtocolWitnessSpecV1,
    write_witness: PortableProtocolWitnessSpecV1,
});

record!(PortableModuleAttributeRepresentationsV1 {
    module: StableModuleRef,
    specs: Vec<PortableAttributeRepresentationSpecV1>,
});

record!(PortableAttributeRegistrationSpecV1 {
    application: PortableAttributeApplicationIdV1,
    target: StableCallableRef,
    key: PortableStaticDescriptorV1,
    metadata: PortableStaticDescriptorV1,
    evidence: PortableExecutableCallEvidenceV1,
});

record!(PortableModuleAttributeRegistrationsV1 {
    module: StableModuleRef,
    specs: Vec<PortableAttributeRegistrationSpecV1>,
});

record!(PortableAttributeApplicationReflectionSpecV1 {
    source_ordinal: u32,
    stage: PortableAttributeStageKindV1,
    effects: Vec<PortableAttributeEffectKindV1>,
});

record!(PortableStorageMemberReflectionSpecV1 {
    source_index: u32,
    name: String,
    is_property: bool,
    is_mutable: bool,
    visibility: u8,
    logical_type: Option<PortableRuntimeTypeRecipeV1>,
    applications: Vec<PortableAttributeApplicationReflectionSpecV1>,
});

record!(PortableDataComponentReflectionSpecV1 {
    source_index: u32,
    name: Option<String>,
    logical_type: Option<PortableRuntimeTypeRecipeV1>,
    applications: Vec<PortableAttributeApplicationReflectionSpecV1>,
});

record!(PortableDataVariantReflectionSpecV1 {
    source_index: u32,
    name: String,
    applications: Vec<PortableAttributeApplicationReflectionSpecV1>,
    components: Vec<PortableDataComponentReflectionSpecV1>,
});

record!(PortableCallableReflectionSpecV1 {
    callable: StableCallableRef,
    applications: Vec<PortableAttributeApplicationReflectionSpecV1>,
});

record!(PortableDeclarationReflectionSpecV1 {
    owner: StableDeclarationRef,
    applications: Vec<PortableAttributeApplicationReflectionSpecV1>,
    storage_members: Vec<PortableStorageMemberReflectionSpecV1>,
    components: Vec<PortableDataComponentReflectionSpecV1>,
    variants: Vec<PortableDataVariantReflectionSpecV1>,
    callable_applications: Vec<PortableCallableReflectionSpecV1>,
});

record!(PortableModuleDeclarationReflectionsV1 {
    module: StableModuleRef,
    declarations: Vec<PortableDeclarationReflectionSpecV1>,
});

record!(PortableExecutableAttributeSectionV1 {
    semantic_pool: PortableSemanticPoolV1,
    hidden_layouts: Vec<PortableClassHiddenLayoutV1>,
    method_chains: Vec<PortableMethodAttributeChainEntryV1>,
    representations: Vec<PortableModuleAttributeRepresentationsV1>,
    registrations: Vec<PortableModuleAttributeRegistrationsV1>,
    reflections: Vec<PortableModuleDeclarationReflectionsV1>,
});

#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct AttributeArtifactSectionV1 {
    pub semantic_modules: Vec<PortableModuleAttributeSemanticV1>,
    pub executable: Option<PortableExecutableAttributeSectionV1>,
}

impl Wire for AttributeArtifactSectionV1 {
    fn write(&self, out: &mut BinaryWriter) -> Result<(), ArtifactError> {
        self.semantic_modules.write(out)?;
        self.executable.write(out)?;
        Ok(())
    }

    fn read(input: &mut Decode<'_>) -> Result<Self, ArtifactError> {
        input.nested(|input| {
            Ok(Self {
                semantic_modules: Vec::<PortableModuleAttributeSemanticV1>::read(input)?,
                executable: Option::<PortableExecutableAttributeSectionV1>::read(input)?,
            })
        })
    }
}

impl AttributeArtifactSectionV1 {
    pub fn is_empty(&self) -> bool {
        self.semantic_modules.is_empty() && self.executable.is_none()
    }

    pub fn encode(&self) -> Result<Vec<u8>, ArtifactError> {
        let mut writer = BinaryWriter::new();
        writer.write_u32(ATTRIBUTE_SECTION_SCHEMA_V1);
        self.write(&mut writer)?;
        Ok(writer.into_vec())
    }

    pub fn decode(bytes: &[u8], limits: &ValidationLimits, attr_limits: &AttributeSectionLimitsV1) -> Result<Self, ArtifactError> {
        let section_limit = usize::try_from(limits.max_decoded_section_bytes).map_err(|_| ArtifactError::Allocation(AllocationError::Overflow))?;
        let mut budget = AllocationBudget::new(section_limit);
        Self::decode_with_allocation_budget(bytes, limits, attr_limits, &mut budget)
    }

    pub fn decode_with_allocation_budget(
        bytes: &[u8],
        limits: &ValidationLimits,
        attr_limits: &AttributeSectionLimitsV1,
        transaction: &mut AllocationBudget,
    ) -> Result<Self, ArtifactError> {
        let section_limit = usize::try_from(limits.max_decoded_section_bytes).map_err(|_| ArtifactError::Allocation(AllocationError::Overflow))?;
        let mut child_budget = transaction.child(section_limit);
        let mut reader = BinaryReader::new(bytes);
        let schema = reader.read_u32()?;
        if schema != ATTRIBUTE_SECTION_SCHEMA_V1 {
            return Err(crate::ContainerError::UnsupportedSectionSchema {
                section: crate::SectionKind::Attributes,
                schema,
            }
            .into());
        }
        let mut decode = Decode {
            reader,
            limits: *limits,
            allocations: &mut child_budget,
            items_left: limits.max_semantic_entries_per_family,
            depth: 0,
            semantic_world_schema: None,
        };
        let section = Self::read(&mut decode)?;
        if decode.reader.remaining() != 0 {
            return Err(CodecError::CorruptedData("trailing bytes in ATTRIBUTES section".into()).into());
        }
        section.validate_limits(attr_limits)?;
        transaction.commit_child(child_budget)?;
        Ok(section)
    }

    pub fn validate_limits(&self, limits: &AttributeSectionLimitsV1) -> Result<(), ArtifactError> {
        if self.semantic_modules.len() > limits.max_modules {
            return Err(invalid("attribute semantic modules exceed limit"));
        }
        let mut decl_count = 0usize;
        let mut app_count = 0usize;
        let mut effect_count = 0usize;
        let mut hidden_count = 0usize;
        let mut pending_count = 0usize;
        for module in &self.semantic_modules {
            decl_count = decl_count.saturating_add(module.publications.len());
            if decl_count > limits.max_declarations {
                return Err(invalid("attribute publications exceed declaration limit"));
            }
            for pub_row in &module.publications {
                app_count = app_count.saturating_add(pub_row.applications.len());
                hidden_count = hidden_count.saturating_add(pub_row.hidden_slots.len());
                pending_count = pending_count.saturating_add(pub_row.pending_providers.len());
                if app_count > limits.max_applications {
                    return Err(invalid("attribute applications exceed limit"));
                }
                if hidden_count > limits.max_hidden_slots {
                    return Err(invalid("attribute hidden slots exceed limit"));
                }
                if pending_count > limits.max_pending_providers {
                    return Err(invalid("attribute pending providers exceed limit"));
                }
                for app in &pub_row.applications {
                    effect_count = effect_count.saturating_add(app.effects.len());
                    if effect_count > limits.max_effects {
                        return Err(invalid("attribute effects exceed limit"));
                    }
                }
            }
        }
        if let Some(exec) = &self.executable {
            if exec.hidden_layouts.len() > limits.max_declarations {
                return Err(invalid("executable hidden layouts exceed declaration limit"));
            }
            let total_hidden: usize = exec.hidden_layouts.iter().map(|row| row.slots.len()).sum();
            if total_hidden > limits.max_hidden_slots {
                return Err(invalid("executable hidden slots exceed limit"));
            }
            if exec.method_chains.len() > limits.max_chains {
                return Err(invalid("executable attribute chains exceed limit"));
            }
            let total_mediators: usize = exec.method_chains.iter().map(|row| row.chain.mediators.len()).sum();
            if total_mediators > limits.max_mediators {
                return Err(invalid("executable attribute mediators exceed limit"));
            }
            let total_forwards: usize = exec
                .method_chains
                .iter()
                .flat_map(|row| row.chain.forward_recipes.iter())
                .map(|entry| entry.recipes.len())
                .sum();
            if total_forwards > limits.max_forward_recipes {
                return Err(invalid("executable attribute forward recipes exceed limit"));
            }
            let total_reps: usize = exec.representations.iter().map(|row| row.specs.len()).sum();
            if total_reps > limits.max_representations {
                return Err(invalid("executable attribute representations exceed limit"));
            }
            let total_regs: usize = exec.registrations.iter().map(|row| row.specs.len()).sum();
            if total_regs > limits.max_registrations {
                return Err(invalid("executable attribute registrations exceed limit"));
            }
        }
        Ok(())
    }
}
