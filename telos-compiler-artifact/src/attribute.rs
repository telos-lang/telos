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
    PortableCallEnvironmentId, PortableConformanceSlotV1, PortableDataConstructionV1, PortableFieldKeyV1, PortableRuntimeTypeRecipeV1, PortableSemanticPoolV1,
    PortableTypeParameterRefV1,
};
use crate::module_world::{Decode, SpanV1, Wire, invalid, record, tagged};
use crate::semantic::static_value::{FieldKeyV1, SequenceFamilyV1};
use crate::semantic::type_store::{ArtifactTypeId, ArtifactTypeParameterId};
use crate::semantic::world::{CallableConformanceEvidenceNodeV1, GenericConformanceKeyV1, SEMANTIC_WORLD_SCHEMA_V16, StableConformanceHeadRefV1};
use crate::{ArtifactError, BinaryReader, BinaryWriter, CodecError, ValidationLimits};
use telos_type_meta::allocation::{AllocationBudget, AllocationError};
use telos_type_meta::identity::{StableCallableRef, StableDataComponentRef, StableDeclarationRef, StableFieldRef, StableModuleRef, StableVariantRef};

pub const ATTRIBUTE_SECTION_SCHEMA_V1: u32 = 1;
/// Same independent pre-acquisition pool layout, admitting open Tuple recipes.
pub const ATTRIBUTE_SECTION_SCHEMA_V2: u32 = 2;
/// Appends checked error recipes only when present. Older sections remain byte compatible.
pub const ATTRIBUTE_SECTION_SCHEMA_V3: u32 = 3;
pub const MAX_ERROR_TEMPLATE_SEGMENTS: usize = 256;

/// Extract the schema of an encoded ATTRIBUTES payload for its directory entry.
pub fn attribute_section_schema(bytes: &[u8]) -> Result<u32, ArtifactError> {
    let mut reader = BinaryReader::new(bytes);
    let schema = reader.read_u32()?;
    if !matches!(schema, ATTRIBUTE_SECTION_SCHEMA_V1 | ATTRIBUTE_SECTION_SCHEMA_V2 | ATTRIBUTE_SECTION_SCHEMA_V3) {
        return Err(crate::ContainerError::UnsupportedSectionSchema {
            section: crate::SectionKind::Attributes,
            schema,
        }
        .into());
    }
    Ok(schema)
}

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
    6 => Parameter { callable: StableCallableRef, index: u32 },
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
    12 => Parameter,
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
    15 => SelectorPattern { encoded: String },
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

// Private semantic coordinates. No field names, source text, executable
// handles or runtime values belong in this projection.
tagged!(PortableErrorSegmentV1 {
    0 => Literal { text: String },
    1 => Field {
        component: u32,
        range: SpanV1,
        spec: Option<String>,
        spec_range: Option<SpanV1>,
        formatter: StableDeclarationRef
    },
});

record!(PortableErrorCauseV1 {
    component: u32,
    range: SpanV1,
    optional: bool,
    conversion: bool,
});

record!(PortableErrorSiteV1 {
    constructor: StableCallableRef,
    variant: Option<StableVariantRef>,
    range: SpanV1,
    message: Vec<PortableErrorSegmentV1>,
    help: Vec<PortableErrorSegmentV1>,
    code: Option<String>,
    code_range: Option<SpanV1>,
    cause: Option<PortableErrorCauseV1>,
    forward: bool,
});

record!(PortableErrorRecipeV1 {
    owner: StableDeclarationRef,
    display: StableConformanceHeadRefV1,
    error: StableConformanceHeadRefV1,
    sites: Vec<PortableErrorSiteV1>,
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
    6 => Type,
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
    8 => TypeValue { recipe: PortableRuntimeTypeRecipeV1, certify_test: bool },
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

// ATTRIBUTES schema 1 embeds the pre-acquisition executable-pool wire
// layout. It is not a prototype pool: acquired Family instructions cannot
// address it. Keep this boundary independent of executable schema upgrades.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct PortableExecutableAttributeSectionV1 {
    pub semantic_pool: PortableSemanticPoolV1,
    pub hidden_layouts: Vec<PortableClassHiddenLayoutV1>,
    pub method_chains: Vec<PortableMethodAttributeChainEntryV1>,
    pub representations: Vec<PortableModuleAttributeRepresentationsV1>,
    pub registrations: Vec<PortableModuleAttributeRegistrationsV1>,
    pub reflections: Vec<PortableModuleDeclarationReflectionsV1>,
}

impl PortableExecutableAttributeSectionV1 {
    fn validate_declared_rest_domains(&self) -> Result<(), ArtifactError> {
        // ATTRIBUTES is independent of the executable image schema. Neither
        // V1 nor V2 admits declared structural rest domains.
        if self.semantic_pool.type_test_surfaces.iter().any(|spec| spec.uses_declared_rest_domains()) {
            return Err(invalid("declared structural rest domains are not supported in ATTRIBUTES schema 1 or 2"));
        }
        Ok(())
    }
}

impl Wire for PortableExecutableAttributeSectionV1 {
    fn write(&self, out: &mut BinaryWriter) -> Result<(), ArtifactError> {
        self.validate_declared_rest_domains()?;
        crate::executable::semantic::PortableSemanticPoolPreAcquisitionV1::try_from(&self.semantic_pool)?.write(out)?;
        self.hidden_layouts.write(out)?;
        self.method_chains.write(out)?;
        self.representations.write(out)?;
        self.registrations.write(out)?;
        self.reflections.write(out)
    }

    fn read(input: &mut Decode<'_>) -> Result<Self, ArtifactError> {
        input.nested(|input| {
            let section = Self {
                semantic_pool: crate::executable::semantic::PortableSemanticPoolPreAcquisitionV1::read(input)?.into(),
                hidden_layouts: Vec::read(input)?,
                method_chains: Vec::read(input)?,
                representations: Vec::read(input)?,
                registrations: Vec::read(input)?,
                reflections: Vec::read(input)?,
            };
            section.validate_declared_rest_domains()?;
            Ok(section)
        })
    }
}

#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct AttributeArtifactSectionV1 {
    pub semantic_modules: Vec<PortableModuleAttributeSemanticV1>,
    pub error_recipes: Vec<PortableErrorRecipeV1>,
    pub executable: Option<PortableExecutableAttributeSectionV1>,
}

impl Wire for AttributeArtifactSectionV1 {
    fn write(&self, out: &mut BinaryWriter) -> Result<(), ArtifactError> {
        self.semantic_modules.write(out)?;
        self.executable.write(out)?;
        if !self.error_recipes.is_empty() {
            self.error_recipes.write(out)?;
        }
        Ok(())
    }

    fn read(input: &mut Decode<'_>) -> Result<Self, ArtifactError> {
        input.nested(|input| {
            Ok(Self {
                semantic_modules: Vec::<PortableModuleAttributeSemanticV1>::read(input)?,
                error_recipes: Vec::new(),
                executable: Option::<PortableExecutableAttributeSectionV1>::read(input)?,
            })
        })
    }
}

impl AttributeArtifactSectionV1 {
    pub fn is_empty(&self) -> bool {
        self.semantic_modules.is_empty() && self.error_recipes.is_empty() && self.executable.is_none()
    }

    pub fn schema_version(&self) -> u32 {
        if !self.error_recipes.is_empty() {
            return ATTRIBUTE_SECTION_SCHEMA_V3;
        }
        if self.executable.as_ref().is_some_and(|exec| {
            exec.semantic_pool
                .type_recipes
                .iter()
                .any(|recipe| matches!(recipe, crate::executable::semantic::PortableTypeRecipeV1::OpenTuple { .. }))
        }) {
            ATTRIBUTE_SECTION_SCHEMA_V2
        } else {
            ATTRIBUTE_SECTION_SCHEMA_V1
        }
    }

    fn validate_tuple_recipes(&self, schema: u32, budget: Option<&mut AllocationBudget>) -> Result<(), ArtifactError> {
        if schema < self.schema_version() {
            return Err(invalid("open Tuple recipes require ATTRIBUTES schema 2"));
        }
        if let Some(exec) = &self.executable {
            crate::executable::image::validate_tuple_type_recipes(&exec.semantic_pool.type_recipes, budget)?;
        }
        Ok(())
    }

    pub fn encode(&self) -> Result<Vec<u8>, ArtifactError> {
        let mut writer = BinaryWriter::new();
        self.validate_tuple_recipes(self.schema_version(), None)?;
        writer.write_u32(self.schema_version());
        self.write(&mut writer)?;
        Ok(writer.into_vec())
    }

    pub fn encode_with_project_inventory(&self) -> Result<(Vec<u8>, std::collections::BTreeSet<telos_type_meta::identity::StableProjectRef>), ArtifactError> {
        let mut writer = BinaryWriter::collecting_project_refs();
        self.validate_tuple_recipes(self.schema_version(), None)?;
        writer.write_u32(self.schema_version());
        self.write(&mut writer)?;
        Ok(writer.into_vec_and_project_refs())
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
        if !matches!(schema, ATTRIBUTE_SECTION_SCHEMA_V1 | ATTRIBUTE_SECTION_SCHEMA_V2 | ATTRIBUTE_SECTION_SCHEMA_V3) {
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
            // ATTRIBUTES carries current semantic evidence wire records, including
            // the indexed conformance-head representation.  Unlike a legacy
            // module-world decoder, this section has no older schema variant, so
            // decode those shared records with the current semantic schema.
            semantic_world_schema: Some(SEMANTIC_WORLD_SCHEMA_V16),
        };
        let mut section = Self::read(&mut decode)?;
        if schema >= ATTRIBUTE_SECTION_SCHEMA_V3 {
            section.error_recipes = Vec::read(&mut decode)?;
            if section.error_recipes.is_empty() {
                return Err(invalid("empty error recipe extension"));
            }
        }
        if decode.reader.remaining() != 0 {
            return Err(CodecError::CorruptedData("trailing bytes in ATTRIBUTES section".into()).into());
        }
        section.validate_limits(attr_limits)?;
        section.validate_tuple_recipes(schema, Some(&mut child_budget))?;
        transaction.commit_child(child_budget)?;
        Ok(section)
    }

    pub fn validate_limits(&self, limits: &AttributeSectionLimitsV1) -> Result<(), ArtifactError> {
        if self.error_recipes.len() > limits.max_declarations {
            return Err(invalid("too many error recipes"));
        }
        let mut remaining_sites = limits.max_applications;
        for recipe in &self.error_recipes {
            if recipe.sites.is_empty() || recipe.sites.len() > remaining_sites {
                return Err(invalid("invalid error recipe site count"));
            }
            remaining_sites -= recipe.sites.len();
            for site in &recipe.sites {
                if site.message.len() > MAX_ERROR_TEMPLATE_SEGMENTS || site.help.len() > MAX_ERROR_TEMPLATE_SEGMENTS {
                    return Err(invalid("error template segment limit exceeded"));
                }
            }
        }
        if self.semantic_modules.len() > limits.max_modules {
            return Err(invalid("attribute semantic modules exceed limit"));
        }
        let mut decl_count = 0usize;
        let mut app_count = 0usize;
        let mut effect_count = 0usize;
        let mut hidden_count = 0usize;
        let mut pending_count = 0usize;
        let mut static_descriptor_count = 0usize;
        let add_static = |acc: &mut usize, count: usize| -> Result<(), ArtifactError> {
            *acc = acc.saturating_add(count);
            if *acc > limits.max_static_descriptors {
                return Err(invalid("attribute static descriptors exceed limit"));
            }
            Ok(())
        };
        let add_reflection_apps =
            |apps: &[PortableAttributeApplicationReflectionSpecV1], app_count: &mut usize, effect_count: &mut usize| -> Result<(), ArtifactError> {
                *app_count = app_count.saturating_add(apps.len());
                if *app_count > limits.max_applications {
                    return Err(invalid("attribute applications exceed limit"));
                }
                for app in apps {
                    *effect_count = effect_count.saturating_add(app.effects.len());
                    if *effect_count > limits.max_effects {
                        return Err(invalid("attribute effects exceed limit"));
                    }
                }
                Ok(())
            };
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
                    if let Some(priv_app) = &app.privileged {
                        if let Some(cfg) = &priv_app.configuration {
                            add_static(&mut static_descriptor_count, count_static_value(cfg))?;
                        }
                        for hook in &priv_app.hooks {
                            if let PortableHookOutcomeV1::Completed { effects } = &hook.outcome {
                                for eff in effects {
                                    match eff {
                                        PortableStagedHookEffectV1::Represent { representation, .. } => {
                                            add_static(&mut static_descriptor_count, count_static_value(representation))?;
                                        }
                                        PortableStagedHookEffectV1::Transform { transformer, .. } => {
                                            add_static(&mut static_descriptor_count, count_static_value(transformer))?;
                                        }
                                        PortableStagedHookEffectV1::Provide { body, .. } => {
                                            add_static(&mut static_descriptor_count, count_static_value(body))?;
                                        }
                                        PortableStagedHookEffectV1::Intercept { interceptor, .. } => {
                                            add_static(&mut static_descriptor_count, count_static_value(interceptor))?;
                                        }
                                        PortableStagedHookEffectV1::Publish { key, metadata, .. } => {
                                            add_static(&mut static_descriptor_count, count_static_value(key))?;
                                            add_static(&mut static_descriptor_count, count_static_value(metadata))?;
                                        }
                                        PortableStagedHookEffectV1::Reserve { .. } | PortableStagedHookEffectV1::LayoutLookup { .. } => {}
                                    }
                                }
                            }
                        }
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
            for row in &exec.method_chains {
                for med in &row.chain.mediators {
                    add_static(&mut static_descriptor_count, count_static_descriptor(&med.value))?;
                }
                if let PortableAttributeChainBodySpecV1::Provided { body, .. } = &row.chain.body {
                    add_static(&mut static_descriptor_count, count_static_descriptor(body))?;
                }
            }
            let total_reps: usize = exec.representations.iter().map(|row| row.specs.len()).sum();
            if total_reps > limits.max_representations {
                return Err(invalid("executable attribute representations exceed limit"));
            }
            for row in &exec.representations {
                for spec in &row.specs {
                    add_static(&mut static_descriptor_count, count_static_descriptor(&spec.representation))?;
                }
            }
            let total_regs: usize = exec.registrations.iter().map(|row| row.specs.len()).sum();
            if total_regs > limits.max_registrations {
                return Err(invalid("executable attribute registrations exceed limit"));
            }
            for row in &exec.registrations {
                for spec in &row.specs {
                    add_static(&mut static_descriptor_count, count_static_descriptor(&spec.key))?;
                    add_static(&mut static_descriptor_count, count_static_descriptor(&spec.metadata))?;
                }
            }
            if exec.reflections.len() > limits.max_modules {
                return Err(invalid("executable attribute reflection modules exceed limit"));
            }
            for module_refl in &exec.reflections {
                decl_count = decl_count.saturating_add(module_refl.declarations.len());
                if decl_count > limits.max_declarations {
                    return Err(invalid("executable attribute reflection declarations exceed limit"));
                }
                for decl in &module_refl.declarations {
                    add_reflection_apps(&decl.applications, &mut app_count, &mut effect_count)?;
                    for member in &decl.storage_members {
                        add_reflection_apps(&member.applications, &mut app_count, &mut effect_count)?;
                    }
                    for comp in &decl.components {
                        add_reflection_apps(&comp.applications, &mut app_count, &mut effect_count)?;
                    }
                    for variant in &decl.variants {
                        add_reflection_apps(&variant.applications, &mut app_count, &mut effect_count)?;
                        for comp in &variant.components {
                            add_reflection_apps(&comp.applications, &mut app_count, &mut effect_count)?;
                        }
                    }
                    for callable in &decl.callable_applications {
                        add_reflection_apps(&callable.applications, &mut app_count, &mut effect_count)?;
                    }
                }
            }
        }
        Ok(())
    }
}

fn count_static_value(value: &PortableAttributeStaticValueV1) -> usize {
    match value {
        PortableAttributeStaticValueV1::Unit
        | PortableAttributeStaticValueV1::Bool { .. }
        | PortableAttributeStaticValueV1::Char { .. }
        | PortableAttributeStaticValueV1::Int { .. }
        | PortableAttributeStaticValueV1::Float { .. }
        | PortableAttributeStaticValueV1::String { .. }
        | PortableAttributeStaticValueV1::Symbol { .. }
        | PortableAttributeStaticValueV1::SelectorPattern { .. }
        | PortableAttributeStaticValueV1::Type { .. }
        | PortableAttributeStaticValueV1::LayoutSlot { .. } => 1,
        PortableAttributeStaticValueV1::Tuple { elements } | PortableAttributeStaticValueV1::Sequence { elements, .. } => {
            elements.iter().fold(1usize, |acc, elem| acc.saturating_add(count_static_value(elem)))
        }
        PortableAttributeStaticValueV1::Record { entries } => entries.iter().fold(1usize, |acc, entry| acc.saturating_add(count_static_value(&entry.value))),
        PortableAttributeStaticValueV1::Data { components, .. } => {
            components.iter().fold(1usize, |acc, comp| acc.saturating_add(count_static_value(&comp.value)))
        }
        PortableAttributeStaticValueV1::Variant { fields, .. } => fields.iter().fold(1usize, |acc, field| acc.saturating_add(count_static_value(&field.value))),
        PortableAttributeStaticValueV1::Pack { positionals, labeled } => {
            let pos = positionals.iter().fold(1usize, |acc, elem| acc.saturating_add(count_static_value(elem)));
            labeled.iter().fold(pos, |acc, entry| acc.saturating_add(count_static_value(&entry.value)))
        }
    }
}

fn count_materialization_descriptor(desc: &PortableMaterializationDescriptorV1) -> usize {
    match desc {
        PortableMaterializationDescriptorV1::Unit
        | PortableMaterializationDescriptorV1::Bool { .. }
        | PortableMaterializationDescriptorV1::Char { .. }
        | PortableMaterializationDescriptorV1::Int { .. }
        | PortableMaterializationDescriptorV1::Float { .. }
        | PortableMaterializationDescriptorV1::String { .. }
        | PortableMaterializationDescriptorV1::Symbol { .. }
        | PortableMaterializationDescriptorV1::NullaryVariant { .. }
        | PortableMaterializationDescriptorV1::DeferredStructural { .. }
        | PortableMaterializationDescriptorV1::Unsupported { .. } => 1,
        PortableMaterializationDescriptorV1::Sequence { elements, .. } | PortableMaterializationDescriptorV1::Tuple { elements } => elements
            .iter()
            .fold(1usize, |acc, elem| acc.saturating_add(count_materialization_descriptor(elem))),
        PortableMaterializationDescriptorV1::Record { entries } => entries
            .iter()
            .fold(1usize, |acc, entry| acc.saturating_add(count_materialization_descriptor(&entry.value))),
        PortableMaterializationDescriptorV1::Pack { positionals, labeled } => {
            let pos = positionals
                .iter()
                .fold(1usize, |acc, elem| acc.saturating_add(count_materialization_descriptor(elem)));
            labeled
                .iter()
                .fold(pos, |acc, entry| acc.saturating_add(count_materialization_descriptor(&entry.value)))
        }
        PortableMaterializationDescriptorV1::Variant { payload, .. } => payload
            .iter()
            .fold(1usize, |acc, elem| acc.saturating_add(count_materialization_descriptor(elem))),
    }
}

fn count_static_descriptor(desc: &PortableStaticDescriptorV1) -> usize {
    match desc {
        PortableStaticDescriptorV1::Materialized { descriptor } => 1usize.saturating_add(count_materialization_descriptor(descriptor)),
        PortableStaticDescriptorV1::LayoutSlot { .. } | PortableStaticDescriptorV1::TypeValue { .. } => 1,
        PortableStaticDescriptorV1::Sequence { elements, .. } | PortableStaticDescriptorV1::Tuple { elements } => {
            elements.iter().fold(1usize, |acc, elem| acc.saturating_add(count_static_descriptor(elem)))
        }
        PortableStaticDescriptorV1::Record { entries } => entries
            .iter()
            .fold(1usize, |acc, entry| acc.saturating_add(count_static_descriptor(&entry.value))),
        PortableStaticDescriptorV1::Pack { positionals, labeled } => {
            let pos = positionals.iter().fold(1usize, |acc, elem| acc.saturating_add(count_static_descriptor(elem)));
            labeled.iter().fold(pos, |acc, entry| acc.saturating_add(count_static_descriptor(&entry.value)))
        }
        PortableStaticDescriptorV1::Variant { payload, .. } => payload.iter().fold(1usize, |acc, elem| acc.saturating_add(count_static_descriptor(elem))),
        PortableStaticDescriptorV1::Data { components, .. } => components.iter().fold(1usize, |acc, elem| acc.saturating_add(count_static_descriptor(elem))),
    }
}
