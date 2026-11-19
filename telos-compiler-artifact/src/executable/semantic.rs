//! Portable forms of the typed executable side tables attached to chunks.
//! Runtime pool and overlay coordinates are deliberately absent.

use crate::executable::constant::{SelectorPatternV1, StableClassRefV1};
use crate::module_world::{Decode, SpanV1, Wire, invalid, record, tagged};
use crate::{ArtifactError, BinaryWriter, ValidationLimits};
use telos_type_meta::identity::{StableCallableRef, StableDeclarationRef, StableDispatchSide, StableImplRef, StableModuleRef, StableVariantRef};

macro_rules! id {
    ($name:ident) => {
        #[derive(Clone, Copy, Debug, Eq, PartialEq)]
        pub struct $name(pub u32);
        impl Wire for $name {
            fn write(&self, out: &mut BinaryWriter) -> Result<(), ArtifactError> {
                self.0.write(out)
            }
            fn read(input: &mut crate::module_world::Decode<'_>) -> Result<Self, ArtifactError> {
                Ok(Self(u32::read(input)?))
            }
        }
    };
}
id!(PortableTypeRecipeId);
id!(PortableKindRecipeId);
id!(PortableCallEnvironmentId);

tagged!(PortableTypeParameterOwnerV1 {
    0 => Declaration { owner: StableDeclarationRef },
    1 => Callable { owner: StableCallableRef },
    2 => Implementation { owner: StableImplRef },
});
record!(PortableTypeParameterRefV1 {
    owner: PortableTypeParameterOwnerV1,
    index: u32,
});

tagged!(PortableTypeRecipeV1 {
    0 => Canonical { digest: [u8; 32] },
    1 => Parameter { parameter: PortableTypeParameterRefV1 },
    2 => Applied { origin: PortableTypeRecipeId, arguments: Vec<PortableTypeRecipeId> },
    3 => Tuple { elements: Vec<PortableTypeRecipeId> },
    4 => Record { labels: Vec<String>, values: Vec<PortableTypeRecipeId> },
    5 => Pack { positionals: Vec<PortableTypeRecipeId>, labels: Vec<String>, labeled: Vec<PortableTypeRecipeId> },
    6 => Union { members: Vec<PortableTypeRecipeId> },
    7 => Dynamic,
    8 => Nominal { class: StableClassRefV1 },
    9 => TupleLabeled { elements: Vec<PortableTupleTypeElementV1> },
    10 => RecordKeys { fields: Vec<PortableRecordTypeFieldV1> },
    11 => Callable { parameters: Vec<PortableCallableTypeParameterV1>, return_type: PortableTypeRecipeId },
    12 => TypeLambda { parameters: Vec<PortableTypeLambdaParameterV1>, body: PortableTypeRecipeId },
    13 => Special { name: String },
    14 => SelfType { class: Option<StableClassRefV1> },
    15 => AppliedStatic { origin: PortableTypeRecipeId, arguments: Vec<PortableStaticTypeArgumentV1> },
});

tagged!(PortableKindRecipeV1 {
    0 => Canonical { digest: [u8; 32] },
    1 => Type,
    2 => Arrow { parameters: Vec<PortableKindRecipeId>, result: PortableKindRecipeId },
});
record!(PortableTypeLambdaParameterV1 {
    name: String,
    kind: PortableKindRecipeId,
});
record!(PortableTupleTypeElementV1 {
    label: Option<String>,
    ty: PortableTypeRecipeId,
});
record!(PortableCallableTypeParameterV1 {
    label: Option<String>,
    ty: PortableTypeRecipeId,
    rest: bool,
});
tagged!(PortableFieldKeyV1 {
    0 => Symbol { text: String },
    1 => String { text: String },
    2 => Integer { decimal: String },
    3 => Boolean { value: bool },
});
record!(PortableRecordTypeFieldV1 {
    key: PortableFieldKeyV1,
    ty: PortableTypeRecipeId,
});
tagged!(PortableStaticTypeArgumentV1 {
    0 => Term { ty: PortableTypeRecipeId },
    1 => RecordRow { fields: Vec<PortableRecordTypeFieldV1>, tail: Option<PortableTypeParameterRefV1> },
    2 => DynamicType,
});

tagged!(PortableRuntimeTypeRecipeV1 {
    0 => Closed { ty: PortableTypeRecipeId },
    1 => Template { ty: PortableTypeRecipeId },
});
record!(PortableTypeBindingV1 {
    parameter: PortableTypeParameterRefV1,
    recipe: PortableRuntimeTypeRecipeV1,
});

tagged!(PortableConformanceSlotV1 {
    0 => Selection {
        callable: StableCallableRef,
        selector: SelectorPatternV1,
        nested: Vec<PortableConformanceSlotEntryV1>
    },
    1 => Forwarded { slot: u16 },
    2 => DerivedConditional {
        callable: StableCallableRef,
        selector: SelectorPatternV1,
        bindings: Vec<PortableTypeBindingV1>,
        nested: Vec<PortableConformanceSlotEntryV1>
    },
});
record!(PortableConformanceSlotEntryV1 {
    slot: u16,
    recipe: PortableConformanceSlotV1,
});
record!(PortableCallEnvironmentV1 {
    callable: StableCallableRef,
    bindings: Vec<PortableTypeBindingV1>,
    conformance_slots: Vec<PortableConformanceSlotV1>,
});

tagged!(PortableProductSlotReprV1 {
    0 => Int64,
    1 => Float64,
    2 => Bool,
    3 => Symbol,
    4 => Value,
});
record!(PortableProductComponentV1 {
    logical_index: u32,
    repr: PortableProductSlotReprV1,
});
record!(PortableProductLayoutV1 {
    components: Vec<PortableProductComponentV1>,
});

tagged!(PortableAdtRepresentationV1 {
    0 => OptionImmediate,
    1 => TaggedHeap,
    2 => BoolImmediate,
});
tagged!(PortableVariantShapeV1 {
    0 => Singleton,
    1 => Positional { arity: u32 },
    2 => Named { fields: Vec<String> },
});
record!(PortableVariantFieldV1 {
    index: u32,
    local_name: String,
    slot: u16,
});
record!(PortableVariantSpecV1 {
    variant: StableVariantRef,
    shape: PortableVariantShapeV1,
    fields: Vec<PortableVariantFieldV1>,
    layout: Option<PortableProductLayoutV1>,
});
record!(PortableEnumSpecV1 {
    owner: StableDeclarationRef,
    representation: PortableAdtRepresentationV1,
    variants: Vec<PortableVariantSpecV1>,
});

record!(PortableDataComponentV1 {
    index: u32,
    local_name: String,
    logical_index: u32,
});
record!(PortableDataSpecV1 {
    owner: StableDeclarationRef,
    layout: Option<PortableProductLayoutV1>,
    components: Vec<PortableDataComponentV1>,
});
record!(PortableDataConstructionV1 {
    constructor: StableDeclarationRef,
    exact_type_digest: [u8; 32],
    type_recipe: PortableRuntimeTypeRecipeV1,
    layout: PortableProductLayoutV1,
    argument_to_component: Vec<u32>,
    component_to_logical: Vec<u32>,
});

tagged!(PortableAnonymousProductKindV1 {
    0 => Tuple { positional_len: u32, labels: Vec<String> },
    1 => Record { logical_keys: Vec<PortableFieldKeyV1>, source_to_logical: Vec<u32> },
    2 => Pack { positional_len: u32, labels: Vec<String> },
});
record!(PortableAnonymousProductV1 {
    kind: PortableAnonymousProductKindV1,
    layout: PortableProductLayoutV1,
    type_recipe: PortableRuntimeTypeRecipeV1,
});

tagged!(PortableSelectorKindV1 {
    0 => Getter,
    1 => Setter,
    2 => Method,
    3 => SubscriptGet,
    4 => SubscriptSet,
});
tagged!(PortableSelectorSlotV1 {
    0 => Positional,
    1 => Label { label: String },
});
record!(PortableFamilyOperationV1 {
    kind: PortableSelectorKindV1,
    slots: Vec<PortableSelectorSlotV1>,
});
tagged!(PortableRestModeV1 {
    0 => None,
    1 => Positional,
    2 => Labeled,
    3 => Complete,
});
tagged!(PortableInvocationTargetV1 {
    0 => Behavioral {
        lookup_owner: StableDeclarationRef,
        callable: StableCallableRef,
        operation: PortableFamilyOperationV1,
        rest_mode: PortableRestModeV1
    },
    1 => VariantConstructor { variant: StableVariantRef },
    2 => DataConstructor { constructor: StableDeclarationRef, construction: u32 },
});
tagged!(PortableFamilyTargetV1 {
    0 => Singleton { variant: StableVariantRef },
    1 => Behavioral { target: PortableInvocationTargetV1 },
    2 => VariantConstructor { variant: StableVariantRef },
    3 => DataConstructor { constructor: StableDeclarationRef, construction: u32 },
});
tagged!(PortableFamilyMemberKindV1 {
    0 => Value,
    1 => Callable,
});
record!(PortableFamilyEntryV1 {
    operation: PortableFamilyOperationV1,
    member_kind: PortableFamilyMemberKindV1,
    target: PortableFamilyTargetV1,
});
record!(PortableFamilyDescriptorV1 {
    entries: Vec<PortableFamilyEntryV1>,
});
record!(PortableFamilyCandidateV1 {
    operation: PortableFamilyOperationV1,
    target: Option<PortableInvocationTargetV1>,
});
record!(PortableFamilyCandidateSetV1 {
    candidates: Vec<PortableFamilyCandidateV1>,
});
record!(PortableConditionalFamilyEntryV1 {
    operation: PortableFamilyOperationV1,
    selector: String,
    declaring_owner: StableDeclarationRef,
    side: StableDispatchSide,
    fallback_method: crate::executable::prototype::ConstantId,
    call_environment: Option<PortableCallEnvironmentId>,
});
record!(PortableConditionalFamilyV1 {
    entries: Vec<PortableConditionalFamilyEntryV1>,
});

record!(PortableTraitRequirementV1 {
    owner: StableDeclarationRef,
    selector: String,
    side: StableDispatchSide,
});
tagged!(PortableTraitSelectionTargetV1 {
    0 => Callable { callable: StableCallableRef },
    1 => DataComponent { component: PortableDataComponentRefV1, specialized_type: PortableTypeRecipeId },
});
record!(PortableDataComponentRefV1 {
    owner: StableDeclarationRef,
    index: u32,
});
record!(PortableTraitAntecedentSlotV1 {
    slot: u16,
    target: PortableTraitSelectionTargetV1,
    selector: String,
});
record!(PortableTraitRequirementTargetV1 {
    requirement: PortableTraitRequirementV1,
    target: PortableTraitSelectionTargetV1,
});
record!(PortableTraitInvocationV1 {
    source_impl: StableImplRef,
    selection: PortableTraitSelectionTargetV1,
    selection_is_trait_default: bool,
    requirement: PortableTraitRequirementV1,
    requirement_slot: u16,
    requirement_slots: Vec<PortableTraitRequirementSlotV1>,
    requirement_targets: Vec<PortableTraitRequirementTargetV1>,
    antecedent_slots: Vec<PortableTraitAntecedentSlotV1>,
    type_bindings: Vec<PortableTypeBindingV1>,
    call_environment: Option<PortableCallEnvironmentId>,
});
record!(PortableTraitRequirementSlotV1 {
    requirement: PortableTraitRequirementV1,
    slot: u16,
});
record!(PortableTraitRequirementInvocationV1 {
    requirement: PortableTraitRequirementV1,
    requirement_slot: u16,
});

record!(PortableExistentialRequirementInvocationV1 {
    trait_ref: StableDeclarationRef,
    requirement: PortableTraitRequirementV1,
    view_hint: u16,
    slot: u16,
    erases_self_result: bool,
});

record!(PortableExistentialViewSlotV1 {
    slot: u16,
    recipe: PortableConformanceSlotV1,
});

record!(PortableExistentialViewRecipeV1 {
    trait_ref: StableDeclarationRef,
    slots: Vec<PortableExistentialViewSlotV1>,
});

record!(PortableExistentialEvidenceRecipeV1 {
    views: Vec<PortableExistentialViewRecipeV1>,
});

record!(PortableExistentialAlternativeV1 {
    discriminator: Option<StableDeclarationRef>,
    evidence: PortableExistentialEvidenceRecipeV1,
});

record!(PortableExistentialPackSpecV1 {
    target_trait_ref: StableDeclarationRef,
    alternatives: Vec<PortableExistentialAlternativeV1>,
});

/// Reified membership target with its lexical behavioral-surface authority.
record!(PortableReifiedTypeTestV1 {
    target: PortableRuntimeTypeRecipeV1,
    viewer: StableModuleRef,
});

// Kind of typed interception handler carried by a proxy-creation site.
tagged!(PortableInterceptionHandlerKindV1 {
    0 => Interceptor,
    1 => Transformer,
});

// One impl-binder rename of a live handler candidate: the candidate
// conformance's binder takes the proven conformance's binding.
record!(PortableTypeParameterRenameV1 {
    renamed: PortableTypeParameterRefV1,
    original: PortableTypeParameterRefV1,
});

// One live handler candidate conformance (PROXY-HANDLER-LIVE).
record!(PortableInterceptionHandlerOverrideV1 {
    target: StableDeclarationRef,
    callable: StableCallableRef,
    binder_renames: Vec<PortableTypeParameterRenameV1>,
});

// Compiler-certified live handler resolution data (PROXY-HANDLER-LIVE).
record!(PortableInterceptionHandlerLiveV1 {
    proven_target: Option<StableDeclarationRef>,
    overrides: Vec<PortableInterceptionHandlerOverrideV1>,
});

// Handler evidence attached to one proxy-creation site.
tagged!(PortableProxyCreationHandlerV1 {
    // Exact handler invocation proved at the creating send.
    // `handler_invocation` indexes `PortableSemanticPoolV1.trait_invocations`.
    0 => Exact {
        kind: PortableInterceptionHandlerKindV1,
        handler_invocation: u32,
        site_parameter: PortableTypeParameterRefV1,
        arm_parameter: PortableTypeParameterRefV1,
        live: PortableInterceptionHandlerLiveV1
    },
    // Statically verified forwarded/derived `Intercept` or `TransformSend`
    // bound; runtime resolves the witness from the `Proxy` call frame's
    // conformance environment.
    1 => Forwarded {
        kind: PortableInterceptionHandlerKindV1
    },
});

// Portable compiler-certified creation evidence for one proxy/capability send.
record!(PortableProxyCreationSpecV1 {
    selectors: Option<Vec<String>>,
    handler: Option<PortableProxyCreationHandlerV1>,
    transform: Option<PortableRuntimeTypeRecipeV1>,
    argument_map_identity: bool,
});

record!(PortableSemanticPoolV1 {
    type_recipes: Vec<PortableTypeRecipeV1>,
    kind_recipes: Vec<PortableKindRecipeV1>,
    enum_specs: Vec<PortableEnumSpecV1>,
    variant_targets: Vec<StableVariantRef>,
    data_specs: Vec<PortableDataSpecV1>,
    data_targets: Vec<StableDeclarationRef>,
    data_constructions: Vec<PortableDataConstructionV1>,
    anonymous_products: Vec<PortableAnonymousProductV1>,
    call_environments: Vec<PortableCallEnvironmentV1>,
    associated_targets: Vec<PortableInvocationTargetV1>,
    family_descriptors: Vec<PortableFamilyDescriptorV1>,
    conditional_families: Vec<PortableConditionalFamilyV1>,
    family_operations: Vec<PortableFamilyOperationV1>,
    family_candidate_sets: Vec<PortableFamilyCandidateSetV1>,
    trait_invocations: Vec<PortableTraitInvocationV1>,
    trait_requirement_invocations: Vec<PortableTraitRequirementInvocationV1>,
    existential_requirement_invocations: Vec<PortableExistentialRequirementInvocationV1>,
    existential_packs: Vec<PortableExistentialPackSpecV1>,
    type_parameter_class_receivers: Vec<PortableTypeParameterRefV1>,
    type_tests: Vec<PortableReifiedTypeTestV1>,
    exact_value_types: Vec<PortableRuntimeTypeRecipeV1>,
    proxy_creation_specs: Vec<PortableProxyCreationSpecV1>,
    provenance: Option<SpanV1>,
});

// Preserve the semantic-pool wire layout used by executable schemas 9 and 10.
record!(PortableSemanticPoolPreProxyCreationV1 {
    type_recipes: Vec<PortableTypeRecipeV1>,
    kind_recipes: Vec<PortableKindRecipeV1>,
    enum_specs: Vec<PortableEnumSpecV1>,
    variant_targets: Vec<StableVariantRef>,
    data_specs: Vec<PortableDataSpecV1>,
    data_targets: Vec<StableDeclarationRef>,
    data_constructions: Vec<PortableDataConstructionV1>,
    anonymous_products: Vec<PortableAnonymousProductV1>,
    call_environments: Vec<PortableCallEnvironmentV1>,
    associated_targets: Vec<PortableInvocationTargetV1>,
    family_descriptors: Vec<PortableFamilyDescriptorV1>,
    conditional_families: Vec<PortableConditionalFamilyV1>,
    family_operations: Vec<PortableFamilyOperationV1>,
    family_candidate_sets: Vec<PortableFamilyCandidateSetV1>,
    trait_invocations: Vec<PortableTraitInvocationV1>,
    trait_requirement_invocations: Vec<PortableTraitRequirementInvocationV1>,
    existential_requirement_invocations: Vec<PortableExistentialRequirementInvocationV1>,
    existential_packs: Vec<PortableExistentialPackSpecV1>,
    type_parameter_class_receivers: Vec<PortableTypeParameterRefV1>,
    type_tests: Vec<PortableReifiedTypeTestV1>,
    exact_value_types: Vec<PortableRuntimeTypeRecipeV1>,
    provenance: Option<SpanV1>,
});

impl From<PortableSemanticPoolPreProxyCreationV1> for PortableSemanticPoolV1 {
    fn from(pool: PortableSemanticPoolPreProxyCreationV1) -> Self {
        Self {
            type_recipes: pool.type_recipes,
            kind_recipes: pool.kind_recipes,
            enum_specs: pool.enum_specs,
            variant_targets: pool.variant_targets,
            data_specs: pool.data_specs,
            data_targets: pool.data_targets,
            data_constructions: pool.data_constructions,
            anonymous_products: pool.anonymous_products,
            call_environments: pool.call_environments,
            associated_targets: pool.associated_targets,
            family_descriptors: pool.family_descriptors,
            conditional_families: pool.conditional_families,
            family_operations: pool.family_operations,
            family_candidate_sets: pool.family_candidate_sets,
            trait_invocations: pool.trait_invocations,
            trait_requirement_invocations: pool.trait_requirement_invocations,
            existential_requirement_invocations: pool.existential_requirement_invocations,
            existential_packs: pool.existential_packs,
            type_parameter_class_receivers: pool.type_parameter_class_receivers,
            type_tests: pool.type_tests,
            exact_value_types: pool.exact_value_types,
            proxy_creation_specs: Vec::new(),
            provenance: pool.provenance,
        }
    }
}

impl TryFrom<&PortableSemanticPoolV1> for PortableSemanticPoolPreProxyCreationV1 {
    type Error = ArtifactError;

    fn try_from(pool: &PortableSemanticPoolV1) -> Result<Self, Self::Error> {
        if !pool.proxy_creation_specs.is_empty() {
            return Err(invalid("proxy-creation semantic-pool entries require executable schema 11"));
        }
        Ok(Self {
            type_recipes: pool.type_recipes.clone(),
            kind_recipes: pool.kind_recipes.clone(),
            enum_specs: pool.enum_specs.clone(),
            variant_targets: pool.variant_targets.clone(),
            data_specs: pool.data_specs.clone(),
            data_targets: pool.data_targets.clone(),
            data_constructions: pool.data_constructions.clone(),
            anonymous_products: pool.anonymous_products.clone(),
            call_environments: pool.call_environments.clone(),
            associated_targets: pool.associated_targets.clone(),
            family_descriptors: pool.family_descriptors.clone(),
            conditional_families: pool.conditional_families.clone(),
            family_operations: pool.family_operations.clone(),
            family_candidate_sets: pool.family_candidate_sets.clone(),
            trait_invocations: pool.trait_invocations.clone(),
            trait_requirement_invocations: pool.trait_requirement_invocations.clone(),
            existential_requirement_invocations: pool.existential_requirement_invocations.clone(),
            existential_packs: pool.existential_packs.clone(),
            type_parameter_class_receivers: pool.type_parameter_class_receivers.clone(),
            type_tests: pool.type_tests.clone(),
            exact_value_types: pool.exact_value_types.clone(),
            provenance: pool.provenance.clone(),
        })
    }
}

// Preserve the semantic-pool wire layout used by executable schema 8.
record!(PortableSemanticPoolPreExactValueTypesV1 {
    type_recipes: Vec<PortableTypeRecipeV1>,
    kind_recipes: Vec<PortableKindRecipeV1>,
    enum_specs: Vec<PortableEnumSpecV1>,
    variant_targets: Vec<StableVariantRef>,
    data_specs: Vec<PortableDataSpecV1>,
    data_targets: Vec<StableDeclarationRef>,
    data_constructions: Vec<PortableDataConstructionV1>,
    anonymous_products: Vec<PortableAnonymousProductV1>,
    call_environments: Vec<PortableCallEnvironmentV1>,
    associated_targets: Vec<PortableInvocationTargetV1>,
    family_descriptors: Vec<PortableFamilyDescriptorV1>,
    conditional_families: Vec<PortableConditionalFamilyV1>,
    family_operations: Vec<PortableFamilyOperationV1>,
    family_candidate_sets: Vec<PortableFamilyCandidateSetV1>,
    trait_invocations: Vec<PortableTraitInvocationV1>,
    trait_requirement_invocations: Vec<PortableTraitRequirementInvocationV1>,
    existential_requirement_invocations: Vec<PortableExistentialRequirementInvocationV1>,
    existential_packs: Vec<PortableExistentialPackSpecV1>,
    type_parameter_class_receivers: Vec<PortableTypeParameterRefV1>,
    type_tests: Vec<PortableReifiedTypeTestV1>,
    provenance: Option<SpanV1>,
});

impl From<PortableSemanticPoolPreExactValueTypesV1> for PortableSemanticPoolV1 {
    fn from(pool: PortableSemanticPoolPreExactValueTypesV1) -> Self {
        Self {
            type_recipes: pool.type_recipes,
            kind_recipes: pool.kind_recipes,
            enum_specs: pool.enum_specs,
            variant_targets: pool.variant_targets,
            data_specs: pool.data_specs,
            data_targets: pool.data_targets,
            data_constructions: pool.data_constructions,
            anonymous_products: pool.anonymous_products,
            call_environments: pool.call_environments,
            associated_targets: pool.associated_targets,
            family_descriptors: pool.family_descriptors,
            conditional_families: pool.conditional_families,
            family_operations: pool.family_operations,
            family_candidate_sets: pool.family_candidate_sets,
            trait_invocations: pool.trait_invocations,
            trait_requirement_invocations: pool.trait_requirement_invocations,
            existential_requirement_invocations: pool.existential_requirement_invocations,
            existential_packs: pool.existential_packs,
            type_parameter_class_receivers: pool.type_parameter_class_receivers,
            type_tests: pool.type_tests,
            exact_value_types: Vec::new(),
            proxy_creation_specs: Vec::new(),
            provenance: pool.provenance,
        }
    }
}

impl TryFrom<&PortableSemanticPoolV1> for PortableSemanticPoolPreExactValueTypesV1 {
    type Error = ArtifactError;

    fn try_from(pool: &PortableSemanticPoolV1) -> Result<Self, Self::Error> {
        if !pool.proxy_creation_specs.is_empty() {
            return Err(invalid("proxy-creation semantic-pool entries require executable schema 11"));
        }
        if !pool.exact_value_types.is_empty() {
            return Err(invalid("exact value-type semantic-pool entries require executable schema 9"));
        }
        Ok(Self {
            type_recipes: pool.type_recipes.clone(),
            kind_recipes: pool.kind_recipes.clone(),
            enum_specs: pool.enum_specs.clone(),
            variant_targets: pool.variant_targets.clone(),
            data_specs: pool.data_specs.clone(),
            data_targets: pool.data_targets.clone(),
            data_constructions: pool.data_constructions.clone(),
            anonymous_products: pool.anonymous_products.clone(),
            call_environments: pool.call_environments.clone(),
            associated_targets: pool.associated_targets.clone(),
            family_descriptors: pool.family_descriptors.clone(),
            conditional_families: pool.conditional_families.clone(),
            family_operations: pool.family_operations.clone(),
            family_candidate_sets: pool.family_candidate_sets.clone(),
            trait_invocations: pool.trait_invocations.clone(),
            trait_requirement_invocations: pool.trait_requirement_invocations.clone(),
            existential_requirement_invocations: pool.existential_requirement_invocations.clone(),
            existential_packs: pool.existential_packs.clone(),
            type_parameter_class_receivers: pool.type_parameter_class_receivers.clone(),
            type_tests: pool.type_tests.clone(),
            provenance: pool.provenance.clone(),
        })
    }
}

// Preserve the semantic-pool wire layout used by executable schemas 3–7.
record!(PortableSemanticPoolPreReifiedV1 {
    type_recipes: Vec<PortableTypeRecipeV1>,
    kind_recipes: Vec<PortableKindRecipeV1>,
    enum_specs: Vec<PortableEnumSpecV1>,
    variant_targets: Vec<StableVariantRef>,
    data_specs: Vec<PortableDataSpecV1>,
    data_targets: Vec<StableDeclarationRef>,
    data_constructions: Vec<PortableDataConstructionV1>,
    anonymous_products: Vec<PortableAnonymousProductV1>,
    call_environments: Vec<PortableCallEnvironmentV1>,
    associated_targets: Vec<PortableInvocationTargetV1>,
    family_descriptors: Vec<PortableFamilyDescriptorV1>,
    conditional_families: Vec<PortableConditionalFamilyV1>,
    family_operations: Vec<PortableFamilyOperationV1>,
    family_candidate_sets: Vec<PortableFamilyCandidateSetV1>,
    trait_invocations: Vec<PortableTraitInvocationV1>,
    trait_requirement_invocations: Vec<PortableTraitRequirementInvocationV1>,
    existential_requirement_invocations: Vec<PortableExistentialRequirementInvocationV1>,
    existential_packs: Vec<PortableExistentialPackSpecV1>,
    type_parameter_class_receivers: Vec<PortableTypeParameterRefV1>,
    provenance: Option<SpanV1>,
});

impl From<PortableSemanticPoolPreReifiedV1> for PortableSemanticPoolV1 {
    fn from(pool: PortableSemanticPoolPreReifiedV1) -> Self {
        Self {
            type_recipes: pool.type_recipes,
            kind_recipes: pool.kind_recipes,
            enum_specs: pool.enum_specs,
            variant_targets: pool.variant_targets,
            data_specs: pool.data_specs,
            data_targets: pool.data_targets,
            data_constructions: pool.data_constructions,
            anonymous_products: pool.anonymous_products,
            call_environments: pool.call_environments,
            associated_targets: pool.associated_targets,
            family_descriptors: pool.family_descriptors,
            conditional_families: pool.conditional_families,
            family_operations: pool.family_operations,
            family_candidate_sets: pool.family_candidate_sets,
            trait_invocations: pool.trait_invocations,
            trait_requirement_invocations: pool.trait_requirement_invocations,
            existential_requirement_invocations: pool.existential_requirement_invocations,
            existential_packs: pool.existential_packs,
            type_parameter_class_receivers: pool.type_parameter_class_receivers,
            type_tests: Vec::new(),
            exact_value_types: Vec::new(),
            proxy_creation_specs: Vec::new(),
            provenance: pool.provenance,
        }
    }
}

impl TryFrom<&PortableSemanticPoolV1> for PortableSemanticPoolPreReifiedV1 {
    type Error = ArtifactError;

    fn try_from(pool: &PortableSemanticPoolV1) -> Result<Self, Self::Error> {
        if !pool.proxy_creation_specs.is_empty() {
            return Err(invalid("proxy-creation semantic-pool entries require executable schema 11"));
        }
        if !pool.exact_value_types.is_empty() {
            return Err(invalid("exact value-type semantic-pool entries require executable schema 9"));
        }
        if !pool.type_tests.is_empty() {
            return Err(invalid("reified type-test semantic-pool entries require executable schema 8"));
        }
        Ok(Self {
            type_recipes: pool.type_recipes.clone(),
            kind_recipes: pool.kind_recipes.clone(),
            enum_specs: pool.enum_specs.clone(),
            variant_targets: pool.variant_targets.clone(),
            data_specs: pool.data_specs.clone(),
            data_targets: pool.data_targets.clone(),
            data_constructions: pool.data_constructions.clone(),
            anonymous_products: pool.anonymous_products.clone(),
            call_environments: pool.call_environments.clone(),
            associated_targets: pool.associated_targets.clone(),
            family_descriptors: pool.family_descriptors.clone(),
            conditional_families: pool.conditional_families.clone(),
            family_operations: pool.family_operations.clone(),
            family_candidate_sets: pool.family_candidate_sets.clone(),
            trait_invocations: pool.trait_invocations.clone(),
            trait_requirement_invocations: pool.trait_requirement_invocations.clone(),
            existential_requirement_invocations: pool.existential_requirement_invocations.clone(),
            existential_packs: pool.existential_packs.clone(),
            type_parameter_class_receivers: pool.type_parameter_class_receivers.clone(),
            provenance: pool.provenance.clone(),
        })
    }
}

// Semantic-pool layout used by executable schemas 1 and 2. Keep this wire
// shape available so current readers can load older executable artifacts.
record!(PortableSemanticPoolPreExistentialV1 {
    type_recipes: Vec<PortableTypeRecipeV1>,
    kind_recipes: Vec<PortableKindRecipeV1>,
    enum_specs: Vec<PortableEnumSpecV1>,
    variant_targets: Vec<StableVariantRef>,
    data_specs: Vec<PortableDataSpecV1>,
    data_targets: Vec<StableDeclarationRef>,
    data_constructions: Vec<PortableDataConstructionV1>,
    anonymous_products: Vec<PortableAnonymousProductV1>,
    call_environments: Vec<PortableCallEnvironmentV1>,
    associated_targets: Vec<PortableInvocationTargetV1>,
    family_descriptors: Vec<PortableFamilyDescriptorV1>,
    conditional_families: Vec<PortableConditionalFamilyV1>,
    family_operations: Vec<PortableFamilyOperationV1>,
    family_candidate_sets: Vec<PortableFamilyCandidateSetV1>,
    trait_invocations: Vec<PortableTraitInvocationV1>,
    trait_requirement_invocations: Vec<PortableTraitRequirementInvocationV1>,
    type_parameter_class_receivers: Vec<PortableTypeParameterRefV1>,
    provenance: Option<SpanV1>,
});

impl From<PortableSemanticPoolPreExistentialV1> for PortableSemanticPoolV1 {
    fn from(pool: PortableSemanticPoolPreExistentialV1) -> Self {
        Self {
            type_recipes: pool.type_recipes,
            kind_recipes: pool.kind_recipes,
            enum_specs: pool.enum_specs,
            variant_targets: pool.variant_targets,
            data_specs: pool.data_specs,
            data_targets: pool.data_targets,
            data_constructions: pool.data_constructions,
            anonymous_products: pool.anonymous_products,
            call_environments: pool.call_environments,
            associated_targets: pool.associated_targets,
            family_descriptors: pool.family_descriptors,
            conditional_families: pool.conditional_families,
            family_operations: pool.family_operations,
            family_candidate_sets: pool.family_candidate_sets,
            trait_invocations: pool.trait_invocations,
            trait_requirement_invocations: pool.trait_requirement_invocations,
            existential_requirement_invocations: Vec::new(),
            existential_packs: Vec::new(),
            type_parameter_class_receivers: pool.type_parameter_class_receivers,
            type_tests: Vec::new(),
            exact_value_types: Vec::new(),
            proxy_creation_specs: Vec::new(),
            provenance: pool.provenance,
        }
    }
}

impl TryFrom<&PortableSemanticPoolV1> for PortableSemanticPoolPreExistentialV1 {
    type Error = ArtifactError;

    fn try_from(pool: &PortableSemanticPoolV1) -> Result<Self, Self::Error> {
        if !pool.proxy_creation_specs.is_empty() {
            return Err(invalid("proxy-creation semantic-pool entries require executable schema 11"));
        }
        if !pool.exact_value_types.is_empty() {
            return Err(invalid("exact value-type semantic-pool entries require executable schema 9"));
        }
        if !pool.type_tests.is_empty() {
            return Err(invalid("reified type-test semantic-pool entries require executable schema 8"));
        }
        if !pool.existential_requirement_invocations.is_empty() || !pool.existential_packs.is_empty() {
            return Err(invalid("existential semantic-pool entries require executable schema 3"));
        }
        Ok(Self {
            type_recipes: pool.type_recipes.clone(),
            kind_recipes: pool.kind_recipes.clone(),
            enum_specs: pool.enum_specs.clone(),
            variant_targets: pool.variant_targets.clone(),
            data_specs: pool.data_specs.clone(),
            data_targets: pool.data_targets.clone(),
            data_constructions: pool.data_constructions.clone(),
            anonymous_products: pool.anonymous_products.clone(),
            call_environments: pool.call_environments.clone(),
            associated_targets: pool.associated_targets.clone(),
            family_descriptors: pool.family_descriptors.clone(),
            conditional_families: pool.conditional_families.clone(),
            family_operations: pool.family_operations.clone(),
            family_candidate_sets: pool.family_candidate_sets.clone(),
            trait_invocations: pool.trait_invocations.clone(),
            trait_requirement_invocations: pool.trait_requirement_invocations.clone(),
            type_parameter_class_receivers: pool.type_parameter_class_receivers.clone(),
            provenance: pool.provenance.clone(),
        })
    }
}
