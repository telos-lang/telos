//! Portable forms of the typed executable side tables attached to chunks.
//! Runtime pool and overlay coordinates are deliberately absent.

use crate::executable::constant::{NativeAnchorId, SelectorPatternV1, StableClassRefV1};
use crate::executable::wrapper::PortableRuntimeIntrinsicWrapperCertificateV1;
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
id!(RuntimeIntrinsicWrapperCertificateId);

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
    16 => TypePack { elements: Vec<PortableTypeRecipeId> },
    17 => LabeledTypePack { labels: Vec<String>, elements: Vec<PortableTypeRecipeId> },
    18 => CompleteTypePack { positionals: PortableTypeRecipeId, labeled: PortableTypeRecipeId },
    19 => CallableExact { parameters: Vec<PortableExactCallableTypeParameterV1>, return_type: PortableTypeRecipeId },
    20 => CallableContract { parameters: Vec<PortableContractCallableTypeParameterV1>, return_type: PortableTypeRecipeId },
    21 => OpenTuple { elements: Vec<PortableTupleTypeElementV1>, positional_remainder: PortableTupleRemainderV1, labeled_remainder: PortableTupleRemainderV1 },
});

tagged!(PortableTupleRemainderV1 {
    0 => Closed,
    1 => Unconstrained,
    2 => Typed { ty: PortableTypeRecipeId },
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
record!(PortableExactCallableTypeParameterV1 {
    label: Option<String>,
    ty: PortableTypeRecipeId,
    rest_mode: PortableRestModeV1,
});
tagged!(PortableRestValueKindV1 { 0 => Unconstrained, 1 => Element, 2 => Lane });
record!(PortableContractCallableTypeParameterV1 {
    label: Option<String>,
    ty: PortableTypeRecipeId,
    rest_mode: PortableRestModeV1,
    rest_value: Option<PortableRestValueKindV1>,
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
    3 => ValueParameter { parameter: PortableTypeParameterRefV1 },
    4 => Value { digest: [u8; 32] },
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
    3 => Packed { invocation: PortableExistentialRequirementInvocationV1 },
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
    3 => DataComponent { component: PortableDataComponentRefV1 },
    4 => Intrinsic {
        callable: StableCallableRef,
        intrinsic: u8
    },
});
tagged!(PortableFamilyTargetV1 {
    0 => Singleton { variant: StableVariantRef },
    1 => Behavioral { target: PortableInvocationTargetV1 },
    2 => VariantConstructor { variant: StableVariantRef },
    3 => DataConstructor { constructor: StableDeclarationRef, construction: u32 },
    4 => DataComponent { component: PortableDataComponentRefV1 },
    5 => SpecializedSingleton { variant: StableVariantRef, construction: u32 },
    6 => SpecializedVariantConstructor { variant: StableVariantRef, construction: u32 },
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
record!(PortableTraitRequirementInvocationPreTraitCallEnvV1 {
    requirement: PortableTraitRequirementV1,
    requirement_slot: u16,
});
record!(PortableTraitRequirementInvocationV1 {
    requirement: PortableTraitRequirementV1,
    requirement_slot: u16,
    call_environment: Option<PortableCallEnvironmentId>,
});

impl From<PortableTraitRequirementInvocationPreTraitCallEnvV1> for PortableTraitRequirementInvocationV1 {
    fn from(invocation: PortableTraitRequirementInvocationPreTraitCallEnvV1) -> Self {
        Self {
            requirement: invocation.requirement,
            requirement_slot: invocation.requirement_slot,
            call_environment: None,
        }
    }
}

impl TryFrom<&PortableTraitRequirementInvocationV1> for PortableTraitRequirementInvocationPreTraitCallEnvV1 {
    type Error = ArtifactError;

    fn try_from(invocation: &PortableTraitRequirementInvocationV1) -> Result<Self, Self::Error> {
        if invocation.call_environment.is_some() {
            return Err(invalid("generic trait-requirement call environments require executable schema 13"));
        }
        Ok(Self {
            requirement: invocation.requirement.clone(),
            requirement_slot: invocation.requirement_slot,
        })
    }
}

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

// Opening of a `Dynamic` value at `any Tr`. It carries no evidence: the loading
// runtime proves the actual receiver against `target` and selects its witness.
record!(PortableCheckedExistentialPackV1 {
    target_trait_ref: StableDeclarationRef,
    target: PortableRuntimeTypeRecipeV1,
});

// Reified membership target with its lexical behavioral-surface authority.
record!(PortableReifiedTypeTestV1 {
    target: PortableRuntimeTypeRecipeV1,
    viewer: StableModuleRef,
});

// Runtime membership carrier operation target (`TypeTestRuntime`,
// `RuntimeTestAsTest`, `RuntimeTestAdmits`, `RuntimeTestNarrow`) with its
// checked upper bound, optional canonical `TestOf<B>` result classifier
// recipe (for `asTest`), and lexical behavioral-surface authority.
record!(PortableRuntimeTestCarrierV1 {
    bound: PortableRuntimeTypeRecipeV1,
    result_carrier: Option<PortableRuntimeTypeRecipeV1>,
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
    2 => ExactAt {
        kind: PortableInterceptionHandlerKindV1,
        wrapper: StableCallableRef,
        evidence_slot: u16,
        handler_invocation: u32,
        site_parameter: PortableTypeParameterRefV1,
        arm_parameter: PortableTypeParameterRefV1,
        live: PortableInterceptionHandlerLiveV1
    },
    3 => ForwardedAt {
        kind: PortableInterceptionHandlerKindV1,
        wrapper: StableCallableRef,
        evidence_slot: u16
    },
});

// Portable compiler-certified creation evidence for one proxy/capability send.
// Tags 0 and 1 preserve the pre-52 argument-map flag byte for byte.
tagged!(PortableProxyDeliveryV1 {
    0 => Ordinary,
    1 => IdentityArgumentMap,
    2 => FinalRoute { callable: StableCallableRef },
});

record!(PortableProxyCreationSpecV1 {
    selectors: Option<Vec<String>>,
    handler: Option<PortableProxyCreationHandlerV1>,
    transform: Option<PortableRuntimeTypeRecipeV1>,
    delivery: PortableProxyDeliveryV1,
});

record!(PortableSelectorDomainV1 {
    fixed: String,
    positional_rest: bool,
    labeled_rest: bool,
});

record!(PortableFamilyRestrictionSpecV1 {
    domains: Vec<PortableSelectorDomainV1>,
    scope_type: Option<PortableRuntimeTypeRecipeV1>,
    result_type: PortableRuntimeTypeRecipeV1,
});

// Portable structural-surface type-test specs (`SurfaceTestSpec`). The
// records mirror the runtime spec directly; nesting goes through `Box` and
// `Vec` and is bounded by the decoder's recursion limit.

// Rest binding mode of one surface parameter.
tagged!(PortableSurfaceRestModeV1 {
    0 => None,
    1 => Positional,
    2 => Labeled,
    3 => Complete,
    4 => PositionalContract { value: PortableRestValueKindV1 },
    5 => LabeledContract { value: PortableRestValueKindV1 },
    6 => CompleteContract { value: PortableRestValueKindV1 },
});

impl PortableSurfaceRestModeV1 {
    pub fn value_kind(&self) -> Option<&PortableRestValueKindV1> {
        match self {
            Self::PositionalContract { value } | Self::LabeledContract { value } | Self::CompleteContract { value } => Some(value),
            _ => None,
        }
    }
}

// One parameter of a surface arm or structural callable type.
record!(PortableSurfaceParamV1 {
    label: Option<String>,
    rest: PortableSurfaceRestModeV1,
    ty: PortableSurfaceTermV1,
});

// One callable arm of a surface entry.
record!(PortableSurfaceArmV1 {
    is_final: bool,
    routable: bool,
    parameters: Vec<PortableSurfaceParamV1>,
    return_type: PortableSurfaceTermV1,
});

// One exact-selector entry of a surface row.
record!(PortableSurfaceEntryV1 {
    selector: String,
    optional: bool,
    arms: Vec<PortableSurfaceArmV1>,
});

/// A rest-domain wire product with byte-compatible legacy pattern encoding.
/// The new tag is outside the legacy SelectorBaseV1 tag space.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum PortableSurfaceRestDomainV1 {
    LegacyPattern(SelectorPatternV1),
    Declared { encoded: String },
}

impl Wire for PortableSurfaceRestDomainV1 {
    fn write(&self, out: &mut BinaryWriter) -> Result<(), ArtifactError> {
        match self {
            Self::LegacyPattern(pattern) => pattern.write(out),
            Self::Declared { encoded } => {
                if !matches!(
                    telos_common::selector::SurfaceRestDomain::try_decode(encoded),
                    Ok(telos_common::selector::SurfaceRestDomain::Declared(_))
                ) {
                    return Err(invalid("invalid declared surface rest domain"));
                }
                out.write_u8(2);
                encoded.write(out)
            }
        }
    }
    fn read(input: &mut Decode<'_>) -> Result<Self, ArtifactError> {
        if input.reader.peek_u8()? == 2 {
            input.reader.read_u8()?;
            let encoded = String::read(input)?;
            if !matches!(
                telos_common::selector::SurfaceRestDomain::try_decode(&encoded),
                Ok(telos_common::selector::SurfaceRestDomain::Declared(_))
            ) {
                return Err(invalid("invalid declared surface rest domain"));
            }
            Ok(Self::Declared { encoded })
        } else {
            SelectorPatternV1::read(input).map(Self::LegacyPattern)
        }
    }
}

// One symbolic rest entry of a surface row.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct PortableSurfaceRestEntryV1 {
    pub domain: PortableSurfaceRestDomainV1,
    pub optional: bool,
    pub arms: Vec<PortableSurfaceArmV1>,
}

impl PortableSurfaceRestEntryV1 {
    pub fn validate_domain(&self) -> Result<(), ArtifactError> {
        use telos_common::selector::{RestParameterShape as S, SurfaceRestDomain};
        let PortableSurfaceRestDomainV1::Declared { encoded } = &self.domain else {
            return Ok(());
        };
        let Ok(SurfaceRestDomain::Declared(domain)) = SurfaceRestDomain::try_decode(encoded) else {
            return Err(invalid("invalid declared surface rest domain"));
        };
        if self.arms.is_empty()
            || self.arms.iter().any(|arm| {
                !domain.matches_parameter_layout(arm.parameters.iter().map(|p| {
                    let shape = match p.rest {
                        PortableSurfaceRestModeV1::None => Some(S::Fixed),
                        PortableSurfaceRestModeV1::PositionalContract { .. } => Some(S::Positional),
                        PortableSurfaceRestModeV1::LabeledContract { .. } => Some(S::Labeled),
                        PortableSurfaceRestModeV1::CompleteContract { .. } => Some(S::Complete),
                        _ => None,
                    };
                    (p.label.as_deref(), shape)
                }))
            })
        {
            return Err(invalid("declared surface rest domain disagrees with callable layout or rest role"));
        }
        Ok(())
    }
}

impl Wire for PortableSurfaceRestEntryV1 {
    fn write(&self, out: &mut BinaryWriter) -> Result<(), ArtifactError> {
        self.validate_domain()?;
        self.domain.write(out)?;
        self.optional.write(out)?;
        self.arms.write(out)
    }
    fn read(input: &mut Decode<'_>) -> Result<Self, ArtifactError> {
        input.nested(|input| {
            let entry = Self {
                domain: PortableSurfaceRestDomainV1::read(input)?,
                optional: bool::read(input)?,
                arms: Vec::<PortableSurfaceArmV1>::read(input)?,
            };
            entry.validate_domain()?;
            Ok(entry)
        })
    }
}

// One structural surface row.
record!(PortableSurfaceRowV1 {
    is_recursive: bool,
    entries: Vec<PortableSurfaceEntryV1>,
    rest_entries: Vec<PortableSurfaceRestEntryV1>,
    closed: bool,
});

// One tuple or pack element of a surface term.
record!(PortableSurfaceTupleElementV1 {
    label: Option<String>,
    ty: PortableSurfaceTermV1,
});

// Positional or labeled remainder of a tuple or pack surface term.
tagged!(PortableSurfaceTupleRemainderV1 {
    0 => None,
    1 => Unconstrained,
    2 => Typed { ty: Box<PortableSurfaceTermV1> },
});

// One field of a record surface term.
record!(PortableSurfaceRecordFieldV1 {
    key: PortableFieldKeyV1,
    ty: PortableSurfaceTermV1,
    optional: bool,
});

// Tail of a record surface term.
tagged!(PortableSurfaceRecordTailV1 {
    0 => Closed,
    1 => AnonymousUnconstrained { key_type: Box<PortableSurfaceTermV1> },
    2 => AnonymousTyped { key_type: Box<PortableSurfaceTermV1>, value_type: Box<PortableSurfaceTermV1> },
});

// Record surface term.
record!(PortableSurfaceRecordV1 {
    fields: Vec<PortableSurfaceRecordFieldV1>,
    tail: PortableSurfaceRecordTailV1,
});

// One labeled static value of a record or pack.
record!(PortableSurfaceKeyedValueV1 {
    key: PortableFieldKeyV1,
    value: PortableSurfaceStaticValueV1,
});

// One indexed static value of a data or variant construction.
record!(PortableSurfaceIndexedValueV1 {
    index: u32,
    value: PortableSurfaceStaticValueV1,
});

// One labeled static pack value.
record!(PortableSurfaceLabeledValueV1 {
    label: String,
    value: PortableSurfaceStaticValueV1,
});

// Static value argument of an applied surface term.
tagged!(PortableSurfaceStaticValueV1 {
    0 => Unit,
    1 => Bool { value: bool },
    2 => Char { scalar: u32 },
    3 => Int { decimal: String },
    4 => FloatBits { bits: u64 },
    5 => String { text: String },
    6 => Symbol { text: String },
    7 => Type { ty: Box<PortableSurfaceTermV1> },
    8 => Tuple { elements: Vec<PortableSurfaceStaticValueV1> },
    9 => Sequence { result_type: Box<PortableSurfaceTermV1>, elements: Vec<PortableSurfaceStaticValueV1> },
    10 => Record { fields: Vec<PortableSurfaceKeyedValueV1> },
    11 => Data {
        declaration: StableDeclarationRef,
        result_type: Box<PortableSurfaceTermV1>,
        components: Vec<PortableSurfaceIndexedValueV1>
    },
    12 => Variant {
        variant: StableVariantRef,
        result_type: Box<PortableSurfaceTermV1>,
        fields: Vec<PortableSurfaceIndexedValueV1>
    },
    13 => Pack { positionals: Vec<PortableSurfaceStaticValueV1>, labeled: Vec<PortableSurfaceLabeledValueV1> },
    14 => SelectorPattern { encoded: String },
});

// Static argument of an applied surface term.
tagged!(PortableSurfaceStaticArgumentV1 {
    0 => Term { ty: PortableSurfaceTermV1 },
    1 => RecordRow { record: PortableSurfaceRecordV1 },
    2 => Value { value: PortableSurfaceStaticValueV1 },
});

// One term of a structural-surface type test.
tagged!(PortableSurfaceTermV1 {
    0 => Reified { recipe: PortableRuntimeTypeRecipeV1 },
    1 => Surface { row: PortableSurfaceRowV1 },
    2 => RecursiveSelf { depth: u32 },
    3 => Applied { origin: Box<PortableSurfaceTermV1>, arguments: Vec<PortableSurfaceStaticArgumentV1> },
    4 => ExactCase { declaration: StableDeclarationRef, selector: String, enum_type: Box<PortableSurfaceTermV1> },
    5 => Union { members: Vec<PortableSurfaceTermV1> },
    6 => Tuple {
        elements: Vec<PortableSurfaceTupleElementV1>,
        positional_remainder: PortableSurfaceTupleRemainderV1,
        labeled_remainder: PortableSurfaceTupleRemainderV1
    },
    7 => Pack {
        elements: Vec<PortableSurfaceTupleElementV1>,
        positional_remainder: PortableSurfaceTupleRemainderV1,
        labeled_remainder: PortableSurfaceTupleRemainderV1
    },
    8 => Record { record: PortableSurfaceRecordV1 },
    9 => Callable { parameters: Vec<PortableSurfaceParamV1>, return_type: Box<PortableSurfaceTermV1> },
});

// Certified structural-surface type test, indexed by the
// `TypeTestSurface` instruction operand of the owning prototype.
record!(PortableSurfaceTestSpecV1 {
    classes: Vec<StableDeclarationRef>,
    reified: Vec<PortableRuntimeTypeRecipeV1>,
    surfaces: Vec<PortableSurfaceRowV1>,
    terms: Vec<PortableSurfaceTermV1>,
    viewer: StableModuleRef,
});

impl PortableSurfaceTestSpecV1 {
    pub fn uses_structural_rest_values(&self) -> bool {
        self.surfaces.iter().any(|row| surface_row_has_rest_feature(row, false)) || self.terms.iter().any(|term| surface_term_has_rest_feature(term, false))
    }

    pub fn uses_declared_rest_domains(&self) -> bool {
        self.surfaces.iter().any(|row| surface_row_has_rest_feature(row, true)) || self.terms.iter().any(|term| surface_term_has_rest_feature(term, true))
    }

    /// Visits every runtime type recipe the spec carries, in a stable order.
    pub fn for_each_runtime_type_recipe<E>(&self, f: &mut impl FnMut(&PortableRuntimeTypeRecipeV1) -> Result<(), E>) -> Result<(), E> {
        let mut spec = self.clone();
        spec.for_each_runtime_type_recipe_mut(&mut |recipe| f(recipe))
    }

    /// Visits every runtime type recipe the spec carries mutably, in a stable order.
    pub fn for_each_runtime_type_recipe_mut<E>(&mut self, f: &mut impl FnMut(&mut PortableRuntimeTypeRecipeV1) -> Result<(), E>) -> Result<(), E> {
        for recipe in &mut self.reified {
            f(recipe)?;
        }
        for row in &mut self.surfaces {
            visit_surface_row(row, f)?;
        }
        for term in &mut self.terms {
            visit_surface_term(term, f)?;
        }
        Ok(())
    }
}

fn surface_params_have_rest_feature(parameters: &[PortableSurfaceParamV1], declared: bool) -> bool {
    parameters
        .iter()
        .any(|p| (!declared && p.rest.value_kind().is_some()) || surface_term_has_rest_feature(&p.ty, declared))
}
fn surface_row_has_rest_feature(row: &PortableSurfaceRowV1, declared: bool) -> bool {
    (declared
        && row
            .rest_entries
            .iter()
            .any(|entry| matches!(entry.domain, PortableSurfaceRestDomainV1::Declared { .. })))
        || row
            .entries
            .iter()
            .flat_map(|e| &e.arms)
            .chain(row.rest_entries.iter().flat_map(|e| &e.arms))
            .any(|arm| surface_params_have_rest_feature(&arm.parameters, declared) || surface_term_has_rest_feature(&arm.return_type, declared))
}
fn surface_record_has_rest_feature(record: &PortableSurfaceRecordV1, declared: bool) -> bool {
    record.fields.iter().any(|f| surface_term_has_rest_feature(&f.ty, declared))
        || match &record.tail {
            PortableSurfaceRecordTailV1::Closed => false,
            PortableSurfaceRecordTailV1::AnonymousUnconstrained { key_type } => surface_term_has_rest_feature(key_type, declared),
            PortableSurfaceRecordTailV1::AnonymousTyped { key_type, value_type } => {
                surface_term_has_rest_feature(key_type, declared) || surface_term_has_rest_feature(value_type, declared)
            }
        }
}
fn surface_value_has_rest_feature(value: &PortableSurfaceStaticValueV1, declared: bool) -> bool {
    use PortableSurfaceStaticValueV1 as V;
    match value {
        V::Type { ty } => surface_term_has_rest_feature(ty, declared),
        V::Tuple { elements } => elements.iter().any(|value| surface_value_has_rest_feature(value, declared)),
        V::Sequence { result_type, elements } => {
            surface_term_has_rest_feature(result_type, declared) || elements.iter().any(|value| surface_value_has_rest_feature(value, declared))
        }
        V::Record { fields } => fields.iter().any(|f| surface_value_has_rest_feature(&f.value, declared)),
        V::Data { result_type, components, .. } => {
            surface_term_has_rest_feature(result_type, declared) || components.iter().any(|f| surface_value_has_rest_feature(&f.value, declared))
        }
        V::Variant { result_type, fields, .. } => {
            surface_term_has_rest_feature(result_type, declared) || fields.iter().any(|f| surface_value_has_rest_feature(&f.value, declared))
        }
        V::Pack { positionals, labeled } => {
            positionals.iter().any(|value| surface_value_has_rest_feature(value, declared))
                || labeled.iter().any(|f| surface_value_has_rest_feature(&f.value, declared))
        }
        _ => false,
    }
}
fn surface_term_has_rest_feature(term: &PortableSurfaceTermV1, declared: bool) -> bool {
    use PortableSurfaceTermV1 as T;
    match term {
        T::Surface { row } => surface_row_has_rest_feature(row, declared),
        T::Applied { origin, arguments } => {
            surface_term_has_rest_feature(origin, declared)
                || arguments.iter().any(|arg| match arg {
                    PortableSurfaceStaticArgumentV1::Term { ty } => surface_term_has_rest_feature(ty, declared),
                    PortableSurfaceStaticArgumentV1::RecordRow { record } => surface_record_has_rest_feature(record, declared),
                    PortableSurfaceStaticArgumentV1::Value { value } => surface_value_has_rest_feature(value, declared),
                })
        }
        T::ExactCase { enum_type, .. } => surface_term_has_rest_feature(enum_type, declared),
        T::Union { members } => members.iter().any(|term| surface_term_has_rest_feature(term, declared)),
        T::Tuple {
            elements,
            positional_remainder,
            labeled_remainder,
        }
        | T::Pack {
            elements,
            positional_remainder,
            labeled_remainder,
        } => {
            elements.iter().any(|e| surface_term_has_rest_feature(&e.ty, declared))
                || [positional_remainder, labeled_remainder]
                    .iter()
                    .any(|r| matches!(r, PortableSurfaceTupleRemainderV1::Typed { ty } if surface_term_has_rest_feature(ty, declared)))
        }
        T::Record { record } => surface_record_has_rest_feature(record, declared),
        T::Callable { parameters, return_type } => {
            surface_params_have_rest_feature(parameters, declared) || surface_term_has_rest_feature(return_type, declared)
        }
        T::Reified { .. } | T::RecursiveSelf { .. } => false,
    }
}

fn visit_surface_row<E>(row: &mut PortableSurfaceRowV1, f: &mut impl FnMut(&mut PortableRuntimeTypeRecipeV1) -> Result<(), E>) -> Result<(), E> {
    for entry in &mut row.entries {
        for arm in &mut entry.arms {
            visit_surface_arm(arm, f)?;
        }
    }
    for entry in &mut row.rest_entries {
        for arm in &mut entry.arms {
            visit_surface_arm(arm, f)?;
        }
    }
    Ok(())
}

fn visit_surface_arm<E>(arm: &mut PortableSurfaceArmV1, f: &mut impl FnMut(&mut PortableRuntimeTypeRecipeV1) -> Result<(), E>) -> Result<(), E> {
    for parameter in &mut arm.parameters {
        visit_surface_term(&mut parameter.ty, f)?;
    }
    visit_surface_term(&mut arm.return_type, f)
}

fn visit_surface_remainder<E>(
    remainder: &mut PortableSurfaceTupleRemainderV1,
    f: &mut impl FnMut(&mut PortableRuntimeTypeRecipeV1) -> Result<(), E>,
) -> Result<(), E> {
    match remainder {
        PortableSurfaceTupleRemainderV1::Typed { ty } => visit_surface_term(ty, f),
        PortableSurfaceTupleRemainderV1::None | PortableSurfaceTupleRemainderV1::Unconstrained => Ok(()),
    }
}

fn visit_surface_record<E>(record: &mut PortableSurfaceRecordV1, f: &mut impl FnMut(&mut PortableRuntimeTypeRecipeV1) -> Result<(), E>) -> Result<(), E> {
    for field in &mut record.fields {
        visit_surface_term(&mut field.ty, f)?;
    }
    match &mut record.tail {
        PortableSurfaceRecordTailV1::Closed => Ok(()),
        PortableSurfaceRecordTailV1::AnonymousUnconstrained { key_type } => visit_surface_term(key_type, f),
        PortableSurfaceRecordTailV1::AnonymousTyped { key_type, value_type } => {
            visit_surface_term(key_type, f)?;
            visit_surface_term(value_type, f)
        }
    }
}

fn visit_surface_value<E>(value: &mut PortableSurfaceStaticValueV1, f: &mut impl FnMut(&mut PortableRuntimeTypeRecipeV1) -> Result<(), E>) -> Result<(), E> {
    match value {
        PortableSurfaceStaticValueV1::Unit
        | PortableSurfaceStaticValueV1::Bool { .. }
        | PortableSurfaceStaticValueV1::Char { .. }
        | PortableSurfaceStaticValueV1::Int { .. }
        | PortableSurfaceStaticValueV1::FloatBits { .. }
        | PortableSurfaceStaticValueV1::String { .. }
        | PortableSurfaceStaticValueV1::Symbol { .. }
        | PortableSurfaceStaticValueV1::SelectorPattern { .. } => Ok(()),
        PortableSurfaceStaticValueV1::Type { ty } => visit_surface_term(ty, f),
        PortableSurfaceStaticValueV1::Tuple { elements } => elements.iter_mut().try_for_each(|element| visit_surface_value(element, f)),
        PortableSurfaceStaticValueV1::Sequence { result_type, elements } => {
            visit_surface_term(result_type, f)?;
            elements.iter_mut().try_for_each(|element| visit_surface_value(element, f))
        }
        PortableSurfaceStaticValueV1::Record { fields } => fields.iter_mut().try_for_each(|field| visit_surface_value(&mut field.value, f)),
        PortableSurfaceStaticValueV1::Data { result_type, components, .. } => {
            visit_surface_term(result_type, f)?;
            components.iter_mut().try_for_each(|component| visit_surface_value(&mut component.value, f))
        }
        PortableSurfaceStaticValueV1::Variant { result_type, fields, .. } => {
            visit_surface_term(result_type, f)?;
            fields.iter_mut().try_for_each(|field| visit_surface_value(&mut field.value, f))
        }
        PortableSurfaceStaticValueV1::Pack { positionals, labeled } => {
            positionals.iter_mut().try_for_each(|element| visit_surface_value(element, f))?;
            labeled.iter_mut().try_for_each(|entry| visit_surface_value(&mut entry.value, f))
        }
    }
}

fn visit_surface_term<E>(term: &mut PortableSurfaceTermV1, f: &mut impl FnMut(&mut PortableRuntimeTypeRecipeV1) -> Result<(), E>) -> Result<(), E> {
    match term {
        PortableSurfaceTermV1::Reified { recipe } => f(recipe),
        PortableSurfaceTermV1::Surface { row } => visit_surface_row(row, f),
        PortableSurfaceTermV1::RecursiveSelf { .. } => Ok(()),
        PortableSurfaceTermV1::Applied { origin, arguments } => {
            visit_surface_term(origin, f)?;
            for argument in arguments {
                match argument {
                    PortableSurfaceStaticArgumentV1::Term { ty } => visit_surface_term(ty, f)?,
                    PortableSurfaceStaticArgumentV1::RecordRow { record } => visit_surface_record(record, f)?,
                    PortableSurfaceStaticArgumentV1::Value { value } => visit_surface_value(value, f)?,
                }
            }
            Ok(())
        }
        PortableSurfaceTermV1::ExactCase { enum_type, .. } => visit_surface_term(enum_type, f),
        PortableSurfaceTermV1::Union { members } => members.iter_mut().try_for_each(|member| visit_surface_term(member, f)),
        PortableSurfaceTermV1::Tuple {
            elements,
            positional_remainder,
            labeled_remainder,
        }
        | PortableSurfaceTermV1::Pack {
            elements,
            positional_remainder,
            labeled_remainder,
        } => {
            for element in elements {
                visit_surface_term(&mut element.ty, f)?;
            }
            visit_surface_remainder(positional_remainder, f)?;
            visit_surface_remainder(labeled_remainder, f)
        }
        PortableSurfaceTermV1::Record { record } => visit_surface_record(record, f),
        PortableSurfaceTermV1::Callable { parameters, return_type } => {
            for parameter in parameters {
                visit_surface_term(&mut parameter.ty, f)?;
            }
            visit_surface_term(return_type, f)
        }
    }
}

record!(PortableVariantConstructionV1 {
    variant: StableVariantRef,
    arity: u8,
    type_recipe: PortableRuntimeTypeRecipeV1,
});

// Proof-directed live Family acquisition inventory. These are declaration
// domains, never frozen implementation handles or runtime pattern searches.
record!(PortableAcquiredFamilyMemberV1 {
    callable: StableCallableRef,
    selector: String,
    positional_rest: bool,
    labeled_rest: bool,
});
record!(PortableAcquiredFamilyV1 {
    members: Vec<PortableAcquiredFamilyMemberV1>,
    conditional: Option<u16>,
});

// Per-member trait evidence references into the same semantic pool.
record!(PortableTraitFamilyMemberV1 {
    inventory: u16,
    member: u16,
    invocation: u16,
});

tagged!(PortableRuntimeIntrinsicOperationV1 {
    0 => NumberAdd,
    1 => NumberSub,
    2 => NumberMul,
    3 => NumberLess,
    4 => NumberLessEqual,
    5 => NumberGreater,
    6 => NumberGreaterEqual,
    7 => NumberCompare,
    8 => FloatIsFinite,
    9 => FloatIsNaN,
    10 => FloatIsInfinite,
    11 => FloatAbs,
    12 => BoolNot,
    13 => CharCodePoint,
    14 => CharUtf8Length,
    15 => CharIsAscii,
    16 => CharIsAsciiDigit,
    17 => CharIsAsciiAlphabetic,
    18 => CharIsAsciiLowercase,
    19 => CharIsAsciiUppercase,
    20 => CharIsAsciiAlphanumeric,
    21 => CharIsAsciiHexDigit,
    22 => CharIsWhitespace,
    23 => CharIsControl,
    24 => CharHash,
    25 => NumberFloorDiv,
    26 => NumberMod,
    27 => OptionIsSome,
    28 => OptionIsNone,
    29 => StringByteCount,
    30 => StringHash,
    31 => StringByteAt,
    32 => StringIsCharBoundary,
    33 => StringRawEquals,
    34 => ListLength,
    35 => ArrayLength,
    36 => VectorLength,
    37 => SliceLength,
    38 => TupleSize,
    39 => BytesSize,
    40 => BytesRawAt,
    41 => ListRawAt,
    42 => ArrayRawAt,
    43 => VectorRawAt,
    44 => SliceRawAt,
    45 => TuplePositionalSize,
    46 => TupleLabeledSize,
    47 => TupleLabelAt,
    48 => TupleAt,
});

tagged!(PortableRuntimeIntrinsicFastShapeV1 {
    0 => ImmediateInt,
    1 => ImmediateIntImmediateInt,
    2 => Float,
    3 => FloatFloat,
    4 => Bool,
    5 => Char,
    6 => OptionCarrier,
    7 => StringObject,
    8 => StringObjectImmediateInt,
    9 => StringObjectStringObject,
    10 => ListObject,
    11 => ArrayObject,
    12 => VectorObject,
    13 => SliceObject,
    14 => TupleValue,
    15 => BytesObject,
    16 => BytesObjectImmediateInt,
    17 => ListObjectImmediateInt,
    18 => ArrayObjectImmediateInt,
    19 => VectorObjectImmediateInt,
    20 => SliceObjectImmediateInt,
    21 => TupleValueImmediateInt,
});

tagged!(PortableRuntimeRepresentationGuaranteeBasisV1 {
    0 => CanonicalDomain,
});

tagged!(PortableRuntimeRepresentationProofV1 {
    0 => Guarded { shape: PortableRuntimeIntrinsicFastShapeV1 },
    1 => Guaranteed {
        shape: PortableRuntimeIntrinsicFastShapeV1,
        basis: PortableRuntimeRepresentationGuaranteeBasisV1
    },
});

tagged!(PortableRuntimeIntrinsicAuthorityV1 {
    0 => ExactCallable,
    1 => CertifiedWrapper { certificate: RuntimeIntrinsicWrapperCertificateId },
});

tagged!(PortableRuntimeIntrinsicCoverageV1 {
    0 => FastShapeOnly,
    1 => CompleteSemanticDomain,
});

tagged!(PortableBilateralOrientationV1 {
    0 => Direct,
    1 => Reflected,
});

record!(PortableRuntimeIntrinsicSiteV1 {
    operation: PortableRuntimeIntrinsicOperationV1,
    callable: StableCallableRef,
    representation: PortableRuntimeRepresentationProofV1,
    authority: PortableRuntimeIntrinsicAuthorityV1,
    coverage: PortableRuntimeIntrinsicCoverageV1,
    orientation: Option<PortableBilateralOrientationV1>,
    native_anchor: Option<NativeAnchorId>,
});

tagged!(PortableTraitCallTargetV1 {
    0 => TraitInvocation { index: u32 },
    1 => TraitRequirementInvocation { index: u32 },
    2 => ExistentialRequirementInvocation { index: u32 },
});
record!(PortableTraitCallSelectorV1 {
    target: PortableTraitCallTargetV1,
    call_selector: String,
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
    runtime_test_carriers: Vec<PortableRuntimeTestCarrierV1>,
    exact_value_types: Vec<PortableRuntimeTypeRecipeV1>,
    proxy_creation_specs: Vec<PortableProxyCreationSpecV1>,
    family_restriction_specs: Vec<PortableFamilyRestrictionSpecV1>,
    type_test_surfaces: Vec<PortableSurfaceTestSpecV1>,
    variant_constructions: Vec<PortableVariantConstructionV1>,
    acquired_families: Vec<PortableAcquiredFamilyV1>,
    trait_family_members: Vec<PortableTraitFamilyMemberV1>,
    assumed_family_members: Vec<PortableTraitFamilyMemberV1>,
    existential_family_members: Vec<PortableTraitFamilyMemberV1>,
    runtime_intrinsics: Vec<PortableRuntimeIntrinsicSiteV1>,
    runtime_intrinsic_wrapper_certificates: Vec<PortableRuntimeIntrinsicWrapperCertificateV1>,
    console_intrinsics: Vec<u8>,
    checked_existential_packs: Vec<PortableCheckedExistentialPackV1>,
    trait_call_selectors: Vec<PortableTraitCallSelectorV1>,
    provenance: Option<SpanV1>,
});

record!(PortableSemanticPoolPreTraitCallSelectorsV1 {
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
    runtime_test_carriers: Vec<PortableRuntimeTestCarrierV1>,
    exact_value_types: Vec<PortableRuntimeTypeRecipeV1>,
    proxy_creation_specs: Vec<PortableProxyCreationSpecV1>,
    family_restriction_specs: Vec<PortableFamilyRestrictionSpecV1>,
    type_test_surfaces: Vec<PortableSurfaceTestSpecV1>,
    variant_constructions: Vec<PortableVariantConstructionV1>,
    acquired_families: Vec<PortableAcquiredFamilyV1>,
    trait_family_members: Vec<PortableTraitFamilyMemberV1>,
    assumed_family_members: Vec<PortableTraitFamilyMemberV1>,
    existential_family_members: Vec<PortableTraitFamilyMemberV1>,
    runtime_intrinsics: Vec<PortableRuntimeIntrinsicSiteV1>,
    runtime_intrinsic_wrapper_certificates: Vec<PortableRuntimeIntrinsicWrapperCertificateV1>,
    console_intrinsics: Vec<u8>,
    checked_existential_packs: Vec<PortableCheckedExistentialPackV1>,
    provenance: Option<SpanV1>,
});

impl From<PortableSemanticPoolPreTraitCallSelectorsV1> for PortableSemanticPoolV1 {
    fn from(pool: PortableSemanticPoolPreTraitCallSelectorsV1) -> Self {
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
            runtime_test_carriers: pool.runtime_test_carriers,
            exact_value_types: pool.exact_value_types,
            proxy_creation_specs: pool.proxy_creation_specs,
            family_restriction_specs: pool.family_restriction_specs,
            type_test_surfaces: pool.type_test_surfaces,
            variant_constructions: pool.variant_constructions,
            acquired_families: pool.acquired_families,
            trait_family_members: pool.trait_family_members,
            assumed_family_members: pool.assumed_family_members,
            existential_family_members: pool.existential_family_members,
            runtime_intrinsics: pool.runtime_intrinsics,
            runtime_intrinsic_wrapper_certificates: pool.runtime_intrinsic_wrapper_certificates,
            console_intrinsics: pool.console_intrinsics,
            checked_existential_packs: pool.checked_existential_packs,
            trait_call_selectors: Vec::new(),
            provenance: pool.provenance,
        }
    }
}

impl TryFrom<&PortableSemanticPoolV1> for PortableSemanticPoolPreTraitCallSelectorsV1 {
    type Error = ArtifactError;

    fn try_from(pool: &PortableSemanticPoolV1) -> Result<Self, Self::Error> {
        if !pool.trait_call_selectors.is_empty() {
            return Err(invalid("trait call selectors require executable schema 53"));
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
            runtime_test_carriers: pool.runtime_test_carriers.clone(),
            exact_value_types: pool.exact_value_types.clone(),
            proxy_creation_specs: pool.proxy_creation_specs.clone(),
            family_restriction_specs: pool.family_restriction_specs.clone(),
            type_test_surfaces: pool.type_test_surfaces.clone(),
            variant_constructions: pool.variant_constructions.clone(),
            acquired_families: pool.acquired_families.clone(),
            trait_family_members: pool.trait_family_members.clone(),
            assumed_family_members: pool.assumed_family_members.clone(),
            existential_family_members: pool.existential_family_members.clone(),
            runtime_intrinsics: pool.runtime_intrinsics.clone(),
            runtime_intrinsic_wrapper_certificates: pool.runtime_intrinsic_wrapper_certificates.clone(),
            console_intrinsics: pool.console_intrinsics.clone(),
            checked_existential_packs: pool.checked_existential_packs.clone(),
            provenance: pool.provenance.clone(),
        })
    }
}

record!(PortableSemanticPoolPreCheckedExistentialPacksV1 {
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
    runtime_test_carriers: Vec<PortableRuntimeTestCarrierV1>,
    exact_value_types: Vec<PortableRuntimeTypeRecipeV1>,
    proxy_creation_specs: Vec<PortableProxyCreationSpecV1>,
    family_restriction_specs: Vec<PortableFamilyRestrictionSpecV1>,
    type_test_surfaces: Vec<PortableSurfaceTestSpecV1>,
    variant_constructions: Vec<PortableVariantConstructionV1>,
    acquired_families: Vec<PortableAcquiredFamilyV1>,
    trait_family_members: Vec<PortableTraitFamilyMemberV1>,
    assumed_family_members: Vec<PortableTraitFamilyMemberV1>,
    existential_family_members: Vec<PortableTraitFamilyMemberV1>,
    runtime_intrinsics: Vec<PortableRuntimeIntrinsicSiteV1>,
    runtime_intrinsic_wrapper_certificates: Vec<PortableRuntimeIntrinsicWrapperCertificateV1>,
    console_intrinsics: Vec<u8>,
    provenance: Option<SpanV1>,
});

impl From<PortableSemanticPoolPreCheckedExistentialPacksV1> for PortableSemanticPoolV1 {
    fn from(pool: PortableSemanticPoolPreCheckedExistentialPacksV1) -> Self {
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
            runtime_test_carriers: pool.runtime_test_carriers,
            exact_value_types: pool.exact_value_types,
            proxy_creation_specs: pool.proxy_creation_specs,
            family_restriction_specs: pool.family_restriction_specs,
            type_test_surfaces: pool.type_test_surfaces,
            variant_constructions: pool.variant_constructions,
            acquired_families: pool.acquired_families,
            trait_family_members: pool.trait_family_members,
            assumed_family_members: pool.assumed_family_members,
            existential_family_members: pool.existential_family_members,
            runtime_intrinsics: pool.runtime_intrinsics,
            runtime_intrinsic_wrapper_certificates: pool.runtime_intrinsic_wrapper_certificates,
            console_intrinsics: pool.console_intrinsics,
            checked_existential_packs: Vec::new(),
            trait_call_selectors: Vec::new(),
            provenance: pool.provenance,
        }
    }
}

impl TryFrom<&PortableSemanticPoolV1> for PortableSemanticPoolPreCheckedExistentialPacksV1 {
    type Error = ArtifactError;

    fn try_from(pool: &PortableSemanticPoolV1) -> Result<Self, Self::Error> {
        if !pool.checked_existential_packs.is_empty() {
            return Err(invalid("checked existential packs require executable schema 51"));
        }
        if !pool.trait_call_selectors.is_empty() {
            return Err(invalid("trait call selectors require executable schema 53"));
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
            runtime_test_carriers: pool.runtime_test_carriers.clone(),
            exact_value_types: pool.exact_value_types.clone(),
            proxy_creation_specs: pool.proxy_creation_specs.clone(),
            family_restriction_specs: pool.family_restriction_specs.clone(),
            type_test_surfaces: pool.type_test_surfaces.clone(),
            variant_constructions: pool.variant_constructions.clone(),
            acquired_families: pool.acquired_families.clone(),
            trait_family_members: pool.trait_family_members.clone(),
            assumed_family_members: pool.assumed_family_members.clone(),
            existential_family_members: pool.existential_family_members.clone(),
            runtime_intrinsics: pool.runtime_intrinsics.clone(),
            runtime_intrinsic_wrapper_certificates: pool.runtime_intrinsic_wrapper_certificates.clone(),
            console_intrinsics: pool.console_intrinsics.clone(),
            provenance: pool.provenance.clone(),
        })
    }
}

record!(PortableSemanticPoolPreConsoleIntrinsicsV1 {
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
    runtime_test_carriers: Vec<PortableRuntimeTestCarrierV1>,
    exact_value_types: Vec<PortableRuntimeTypeRecipeV1>,
    proxy_creation_specs: Vec<PortableProxyCreationSpecV1>,
    family_restriction_specs: Vec<PortableFamilyRestrictionSpecV1>,
    type_test_surfaces: Vec<PortableSurfaceTestSpecV1>,
    variant_constructions: Vec<PortableVariantConstructionV1>,
    acquired_families: Vec<PortableAcquiredFamilyV1>,
    trait_family_members: Vec<PortableTraitFamilyMemberV1>,
    assumed_family_members: Vec<PortableTraitFamilyMemberV1>,
    existential_family_members: Vec<PortableTraitFamilyMemberV1>,
    runtime_intrinsics: Vec<PortableRuntimeIntrinsicSiteV1>,
    runtime_intrinsic_wrapper_certificates: Vec<PortableRuntimeIntrinsicWrapperCertificateV1>,
    provenance: Option<SpanV1>,
});

impl From<PortableSemanticPoolPreConsoleIntrinsicsV1> for PortableSemanticPoolV1 {
    fn from(pool: PortableSemanticPoolPreConsoleIntrinsicsV1) -> Self {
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
            runtime_test_carriers: pool.runtime_test_carriers,
            exact_value_types: pool.exact_value_types,
            proxy_creation_specs: pool.proxy_creation_specs,
            family_restriction_specs: pool.family_restriction_specs,
            type_test_surfaces: pool.type_test_surfaces,
            variant_constructions: pool.variant_constructions,
            acquired_families: pool.acquired_families,
            trait_family_members: pool.trait_family_members,
            assumed_family_members: pool.assumed_family_members,
            existential_family_members: pool.existential_family_members,
            runtime_intrinsics: pool.runtime_intrinsics,
            runtime_intrinsic_wrapper_certificates: pool.runtime_intrinsic_wrapper_certificates,
            console_intrinsics: Vec::new(),
            checked_existential_packs: Vec::new(),
            trait_call_selectors: Vec::new(),
            provenance: pool.provenance,
        }
    }
}

impl TryFrom<&PortableSemanticPoolV1> for PortableSemanticPoolPreConsoleIntrinsicsV1 {
    type Error = ArtifactError;

    fn try_from(pool: &PortableSemanticPoolV1) -> Result<Self, Self::Error> {
        if !pool.console_intrinsics.is_empty() {
            return Err(invalid("console-intrinsic semantic-pool entries require executable schema 49"));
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
            runtime_test_carriers: pool.runtime_test_carriers.clone(),
            exact_value_types: pool.exact_value_types.clone(),
            proxy_creation_specs: pool.proxy_creation_specs.clone(),
            family_restriction_specs: pool.family_restriction_specs.clone(),
            type_test_surfaces: pool.type_test_surfaces.clone(),
            variant_constructions: pool.variant_constructions.clone(),
            acquired_families: pool.acquired_families.clone(),
            trait_family_members: pool.trait_family_members.clone(),
            assumed_family_members: pool.assumed_family_members.clone(),
            existential_family_members: pool.existential_family_members.clone(),
            runtime_intrinsics: pool.runtime_intrinsics.clone(),
            runtime_intrinsic_wrapper_certificates: pool.runtime_intrinsic_wrapper_certificates.clone(),
            provenance: pool.provenance.clone(),
        })
    }
}

record!(PortableSemanticPoolPreWrapperCertificatesV1 {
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
    runtime_test_carriers: Vec<PortableRuntimeTestCarrierV1>,
    exact_value_types: Vec<PortableRuntimeTypeRecipeV1>,
    proxy_creation_specs: Vec<PortableProxyCreationSpecV1>,
    family_restriction_specs: Vec<PortableFamilyRestrictionSpecV1>,
    type_test_surfaces: Vec<PortableSurfaceTestSpecV1>,
    variant_constructions: Vec<PortableVariantConstructionV1>,
    acquired_families: Vec<PortableAcquiredFamilyV1>,
    trait_family_members: Vec<PortableTraitFamilyMemberV1>,
    assumed_family_members: Vec<PortableTraitFamilyMemberV1>,
    existential_family_members: Vec<PortableTraitFamilyMemberV1>,
    runtime_intrinsics: Vec<PortableRuntimeIntrinsicSiteV1>,
    provenance: Option<SpanV1>,
});

impl From<PortableSemanticPoolPreWrapperCertificatesV1> for PortableSemanticPoolV1 {
    fn from(pool: PortableSemanticPoolPreWrapperCertificatesV1) -> Self {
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
            runtime_test_carriers: pool.runtime_test_carriers,
            exact_value_types: pool.exact_value_types,
            proxy_creation_specs: pool.proxy_creation_specs,
            family_restriction_specs: pool.family_restriction_specs,
            type_test_surfaces: pool.type_test_surfaces,
            variant_constructions: pool.variant_constructions,
            acquired_families: pool.acquired_families,
            trait_family_members: pool.trait_family_members,
            assumed_family_members: pool.assumed_family_members,
            existential_family_members: pool.existential_family_members,
            runtime_intrinsics: pool.runtime_intrinsics,
            runtime_intrinsic_wrapper_certificates: Vec::new(),
            console_intrinsics: Vec::new(),
            checked_existential_packs: Vec::new(),
            trait_call_selectors: Vec::new(),
            provenance: pool.provenance,
        }
    }
}

impl TryFrom<&PortableSemanticPoolV1> for PortableSemanticPoolPreWrapperCertificatesV1 {
    type Error = ArtifactError;

    fn try_from(pool: &PortableSemanticPoolV1) -> Result<Self, Self::Error> {
        if !pool.runtime_intrinsic_wrapper_certificates.is_empty()
            || pool
                .runtime_intrinsics
                .iter()
                .any(|site| matches!(site.authority, PortableRuntimeIntrinsicAuthorityV1::CertifiedWrapper { .. }))
        {
            return Err(invalid("runtime-intrinsic wrapper certificates require executable schema 38"));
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
            runtime_test_carriers: pool.runtime_test_carriers.clone(),
            exact_value_types: pool.exact_value_types.clone(),
            proxy_creation_specs: pool.proxy_creation_specs.clone(),
            family_restriction_specs: pool.family_restriction_specs.clone(),
            type_test_surfaces: pool.type_test_surfaces.clone(),
            variant_constructions: pool.variant_constructions.clone(),
            acquired_families: pool.acquired_families.clone(),
            trait_family_members: pool.trait_family_members.clone(),
            assumed_family_members: pool.assumed_family_members.clone(),
            existential_family_members: pool.existential_family_members.clone(),
            runtime_intrinsics: pool.runtime_intrinsics.clone(),
            provenance: pool.provenance.clone(),
        })
    }
}

record!(PortableSemanticPoolPreRuntimeIntrinsicsV1 {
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
    runtime_test_carriers: Vec<PortableRuntimeTestCarrierV1>,
    exact_value_types: Vec<PortableRuntimeTypeRecipeV1>,
    proxy_creation_specs: Vec<PortableProxyCreationSpecV1>,
    family_restriction_specs: Vec<PortableFamilyRestrictionSpecV1>,
    type_test_surfaces: Vec<PortableSurfaceTestSpecV1>,
    variant_constructions: Vec<PortableVariantConstructionV1>,
    acquired_families: Vec<PortableAcquiredFamilyV1>,
    trait_family_members: Vec<PortableTraitFamilyMemberV1>,
    assumed_family_members: Vec<PortableTraitFamilyMemberV1>,
    existential_family_members: Vec<PortableTraitFamilyMemberV1>,
    provenance: Option<SpanV1>,
});

impl From<PortableSemanticPoolPreRuntimeIntrinsicsV1> for PortableSemanticPoolV1 {
    fn from(pool: PortableSemanticPoolPreRuntimeIntrinsicsV1) -> Self {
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
            runtime_test_carriers: pool.runtime_test_carriers,
            exact_value_types: pool.exact_value_types,
            proxy_creation_specs: pool.proxy_creation_specs,
            family_restriction_specs: pool.family_restriction_specs,
            type_test_surfaces: pool.type_test_surfaces,
            variant_constructions: pool.variant_constructions,
            acquired_families: pool.acquired_families,
            trait_family_members: pool.trait_family_members,
            assumed_family_members: pool.assumed_family_members,
            existential_family_members: pool.existential_family_members,
            runtime_intrinsics: Vec::new(),
            runtime_intrinsic_wrapper_certificates: Vec::new(),
            console_intrinsics: Vec::new(),
            checked_existential_packs: Vec::new(),
            trait_call_selectors: Vec::new(),
            provenance: pool.provenance,
        }
    }
}

impl TryFrom<&PortableSemanticPoolV1> for PortableSemanticPoolPreRuntimeIntrinsicsV1 {
    type Error = ArtifactError;

    fn try_from(pool: &PortableSemanticPoolV1) -> Result<Self, Self::Error> {
        if !pool.runtime_intrinsics.is_empty() || !pool.runtime_intrinsic_wrapper_certificates.is_empty() {
            return Err(invalid("runtime intrinsic sites require executable schema 37"));
        }
        if !pool.trait_call_selectors.is_empty() {
            return Err(invalid("trait call selectors require executable schema 53"));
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
            runtime_test_carriers: pool.runtime_test_carriers.clone(),
            exact_value_types: pool.exact_value_types.clone(),
            proxy_creation_specs: pool.proxy_creation_specs.clone(),
            family_restriction_specs: pool.family_restriction_specs.clone(),
            type_test_surfaces: pool.type_test_surfaces.clone(),
            variant_constructions: pool.variant_constructions.clone(),
            acquired_families: pool.acquired_families.clone(),
            trait_family_members: pool.trait_family_members.clone(),
            assumed_family_members: pool.assumed_family_members.clone(),
            existential_family_members: pool.existential_family_members.clone(),
            provenance: pool.provenance.clone(),
        })
    }
}

record!(PortableSemanticPoolPreRuntimeTestCarrierV1 {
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
    family_restriction_specs: Vec<PortableFamilyRestrictionSpecV1>,
    type_test_surfaces: Vec<PortableSurfaceTestSpecV1>,
    variant_constructions: Vec<PortableVariantConstructionV1>,
    acquired_families: Vec<PortableAcquiredFamilyV1>,
    trait_family_members: Vec<PortableTraitFamilyMemberV1>,
    assumed_family_members: Vec<PortableTraitFamilyMemberV1>,
    existential_family_members: Vec<PortableTraitFamilyMemberV1>,
    provenance: Option<SpanV1>,
});

impl From<PortableSemanticPoolPreRuntimeTestCarrierV1> for PortableSemanticPoolV1 {
    fn from(pool: PortableSemanticPoolPreRuntimeTestCarrierV1) -> Self {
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
            runtime_test_carriers: Vec::new(),
            exact_value_types: pool.exact_value_types,
            proxy_creation_specs: pool.proxy_creation_specs,
            family_restriction_specs: pool.family_restriction_specs,
            type_test_surfaces: pool.type_test_surfaces,
            variant_constructions: pool.variant_constructions,
            acquired_families: pool.acquired_families,
            trait_family_members: pool.trait_family_members,
            assumed_family_members: pool.assumed_family_members,
            existential_family_members: pool.existential_family_members,
            runtime_intrinsics: Vec::new(),
            runtime_intrinsic_wrapper_certificates: Vec::new(),
            console_intrinsics: Vec::new(),
            checked_existential_packs: Vec::new(),
            trait_call_selectors: Vec::new(),
            provenance: pool.provenance,
        }
    }
}

impl TryFrom<&PortableSemanticPoolV1> for PortableSemanticPoolPreRuntimeTestCarrierV1 {
    type Error = ArtifactError;

    fn try_from(pool: &PortableSemanticPoolV1) -> Result<Self, Self::Error> {
        if !pool.runtime_intrinsics.is_empty() || !pool.runtime_intrinsic_wrapper_certificates.is_empty() {
            return Err(invalid("runtime intrinsic sites require executable schema 37"));
        }
        if !pool.trait_call_selectors.is_empty() {
            return Err(invalid("trait call selectors require executable schema 53"));
        }
        if !pool.runtime_test_carriers.is_empty() {
            return Err(invalid("runtime test carrier specs require executable schema 22"));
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
            proxy_creation_specs: pool.proxy_creation_specs.clone(),
            family_restriction_specs: pool.family_restriction_specs.clone(),
            type_test_surfaces: pool.type_test_surfaces.clone(),
            variant_constructions: pool.variant_constructions.clone(),
            acquired_families: pool.acquired_families.clone(),
            trait_family_members: pool.trait_family_members.clone(),
            assumed_family_members: pool.assumed_family_members.clone(),
            existential_family_members: pool.existential_family_members.clone(),
            provenance: pool.provenance.clone(),
        })
    }
}

record!(PortableSemanticPoolPreFamilyRestrictionV1 {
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
    type_test_surfaces: Vec<PortableSurfaceTestSpecV1>,
    variant_constructions: Vec<PortableVariantConstructionV1>,
    acquired_families: Vec<PortableAcquiredFamilyV1>,
    trait_family_members: Vec<PortableTraitFamilyMemberV1>,
    assumed_family_members: Vec<PortableTraitFamilyMemberV1>,
    existential_family_members: Vec<PortableTraitFamilyMemberV1>,
    provenance: Option<SpanV1>,
});

impl From<PortableSemanticPoolPreFamilyRestrictionV1> for PortableSemanticPoolV1 {
    fn from(pool: PortableSemanticPoolPreFamilyRestrictionV1) -> Self {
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
            proxy_creation_specs: pool.proxy_creation_specs,
            family_restriction_specs: Vec::new(),
            runtime_test_carriers: Vec::new(),
            type_test_surfaces: pool.type_test_surfaces,
            variant_constructions: pool.variant_constructions,
            acquired_families: pool.acquired_families,
            trait_family_members: pool.trait_family_members,
            assumed_family_members: pool.assumed_family_members,
            existential_family_members: pool.existential_family_members,
            runtime_intrinsics: Vec::new(),
            runtime_intrinsic_wrapper_certificates: Vec::new(),
            console_intrinsics: Vec::new(),
            checked_existential_packs: Vec::new(),
            trait_call_selectors: Vec::new(),
            provenance: pool.provenance,
        }
    }
}

impl TryFrom<&PortableSemanticPoolV1> for PortableSemanticPoolPreFamilyRestrictionV1 {
    type Error = ArtifactError;

    fn try_from(pool: &PortableSemanticPoolV1) -> Result<Self, Self::Error> {
        if !pool.runtime_intrinsics.is_empty() || !pool.runtime_intrinsic_wrapper_certificates.is_empty() {
            return Err(invalid("runtime intrinsic sites require executable schema 37"));
        }
        if !pool.trait_call_selectors.is_empty() {
            return Err(invalid("trait call selectors require executable schema 53"));
        }
        if !pool.family_restriction_specs.is_empty() {
            return Err(invalid("Family restriction evidence requires executable schema 21"));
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
            proxy_creation_specs: pool.proxy_creation_specs.clone(),
            type_test_surfaces: pool.type_test_surfaces.clone(),
            variant_constructions: pool.variant_constructions.clone(),
            acquired_families: pool.acquired_families.clone(),
            trait_family_members: pool.trait_family_members.clone(),
            assumed_family_members: pool.assumed_family_members.clone(),
            existential_family_members: pool.existential_family_members.clone(),
            provenance: pool.provenance.clone(),
        })
    }
}

record!(PortableSemanticPoolPreGeneralizedFamiliesV1 {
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
    type_test_surfaces: Vec<PortableSurfaceTestSpecV1>,
    variant_constructions: Vec<PortableVariantConstructionV1>,
    acquired_families: Vec<PortableAcquiredFamilyV1>,
    trait_family_members: Vec<PortableTraitFamilyMemberV1>,
    provenance: Option<SpanV1>,
});
impl From<PortableSemanticPoolPreGeneralizedFamiliesV1> for PortableSemanticPoolV1 {
    fn from(pool: PortableSemanticPoolPreGeneralizedFamiliesV1) -> Self {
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
            proxy_creation_specs: pool.proxy_creation_specs,
            family_restriction_specs: Vec::new(),
            runtime_test_carriers: Vec::new(),
            type_test_surfaces: pool.type_test_surfaces,
            variant_constructions: pool.variant_constructions,
            acquired_families: pool.acquired_families,
            trait_family_members: pool.trait_family_members,
            assumed_family_members: Vec::new(),
            existential_family_members: Vec::new(),
            runtime_intrinsics: Vec::new(),
            runtime_intrinsic_wrapper_certificates: Vec::new(),
            console_intrinsics: Vec::new(),
            checked_existential_packs: Vec::new(),
            trait_call_selectors: Vec::new(),
            provenance: pool.provenance,
        }
    }
}
impl TryFrom<&PortableSemanticPoolV1> for PortableSemanticPoolPreGeneralizedFamiliesV1 {
    type Error = ArtifactError;
    fn try_from(pool: &PortableSemanticPoolV1) -> Result<Self, Self::Error> {
        if !pool.runtime_intrinsics.is_empty() || !pool.runtime_intrinsic_wrapper_certificates.is_empty() {
            return Err(invalid("runtime intrinsic sites require executable schema 37"));
        }
        if !pool.trait_call_selectors.is_empty() {
            return Err(invalid("trait call selectors require executable schema 53"));
        }
        if !pool.assumed_family_members.is_empty() || !pool.existential_family_members.is_empty() {
            return Err(invalid("assumed or existential pattern Family inventories require executable schema 19"));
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
            proxy_creation_specs: pool.proxy_creation_specs.clone(),
            type_test_surfaces: pool.type_test_surfaces.clone(),
            variant_constructions: pool.variant_constructions.clone(),
            acquired_families: pool.acquired_families.clone(),
            trait_family_members: pool.trait_family_members.clone(),
            provenance: pool.provenance.clone(),
        })
    }
}

record!(PortableSemanticPoolPreTraitFamiliesV1 {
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
    type_test_surfaces: Vec<PortableSurfaceTestSpecV1>,
    variant_constructions: Vec<PortableVariantConstructionV1>,
    acquired_families: Vec<PortableAcquiredFamilyV1>,
    provenance: Option<SpanV1>,
});
impl From<PortableSemanticPoolPreTraitFamiliesV1> for PortableSemanticPoolV1 {
    fn from(pool: PortableSemanticPoolPreTraitFamiliesV1) -> Self {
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
            proxy_creation_specs: pool.proxy_creation_specs,
            family_restriction_specs: Vec::new(),
            runtime_test_carriers: Vec::new(),
            type_test_surfaces: pool.type_test_surfaces,
            variant_constructions: pool.variant_constructions,
            acquired_families: pool.acquired_families,
            runtime_intrinsics: Vec::new(),
            runtime_intrinsic_wrapper_certificates: Vec::new(),
            console_intrinsics: Vec::new(),
            checked_existential_packs: Vec::new(),
            trait_call_selectors: Vec::new(),
            provenance: pool.provenance,
            trait_family_members: Vec::new(),
            assumed_family_members: Vec::new(),
            existential_family_members: Vec::new(),
        }
    }
}
impl TryFrom<&PortableSemanticPoolV1> for PortableSemanticPoolPreTraitFamiliesV1 {
    type Error = ArtifactError;
    fn try_from(pool: &PortableSemanticPoolV1) -> Result<Self, Self::Error> {
        if !pool.runtime_intrinsics.is_empty() || !pool.runtime_intrinsic_wrapper_certificates.is_empty() {
            return Err(invalid("runtime intrinsic sites require executable schema 37"));
        }
        if !pool.trait_call_selectors.is_empty() {
            return Err(invalid("trait call selectors require executable schema 53"));
        }
        if !pool.trait_family_members.is_empty() || !pool.assumed_family_members.is_empty() || !pool.existential_family_members.is_empty() {
            return Err(invalid("trait-backed pattern Family inventories require executable schema 17"));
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
            proxy_creation_specs: pool.proxy_creation_specs.clone(),
            type_test_surfaces: pool.type_test_surfaces.clone(),
            variant_constructions: pool.variant_constructions.clone(),
            acquired_families: pool.acquired_families.clone(),
            provenance: pool.provenance.clone(),
        })
    }
}

// The semantic-pool wire layout used by executable schemas 13 through 15.
record!(PortableSemanticPoolPreAcquisitionV1 {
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
    type_test_surfaces: Vec<PortableSurfaceTestSpecV1>,
    variant_constructions: Vec<PortableVariantConstructionV1>,
    provenance: Option<SpanV1>,
});
impl From<PortableSemanticPoolPreAcquisitionV1> for PortableSemanticPoolV1 {
    fn from(pool: PortableSemanticPoolPreAcquisitionV1) -> Self {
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
            proxy_creation_specs: pool.proxy_creation_specs,
            family_restriction_specs: Vec::new(),
            runtime_test_carriers: Vec::new(),
            type_test_surfaces: pool.type_test_surfaces,
            variant_constructions: pool.variant_constructions,
            runtime_intrinsics: Vec::new(),
            runtime_intrinsic_wrapper_certificates: Vec::new(),
            console_intrinsics: Vec::new(),
            checked_existential_packs: Vec::new(),
            trait_call_selectors: Vec::new(),
            provenance: pool.provenance,
            acquired_families: Vec::new(),
            trait_family_members: Vec::new(),
            assumed_family_members: Vec::new(),
            existential_family_members: Vec::new(),
        }
    }
}
impl TryFrom<&PortableSemanticPoolV1> for PortableSemanticPoolPreAcquisitionV1 {
    type Error = ArtifactError;
    fn try_from(pool: &PortableSemanticPoolV1) -> Result<Self, Self::Error> {
        if !pool.runtime_intrinsics.is_empty() || !pool.runtime_intrinsic_wrapper_certificates.is_empty() {
            return Err(invalid("runtime intrinsic sites require executable schema 37"));
        }
        if !pool.trait_call_selectors.is_empty() {
            return Err(invalid("trait call selectors require executable schema 53"));
        }
        if !pool.acquired_families.is_empty()
            || !pool.trait_family_members.is_empty()
            || !pool.assumed_family_members.is_empty()
            || !pool.existential_family_members.is_empty()
        {
            return Err(invalid("acquired Family inventories require executable schema 16"));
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
            proxy_creation_specs: pool.proxy_creation_specs.clone(),
            type_test_surfaces: pool.type_test_surfaces.clone(),
            variant_constructions: pool.variant_constructions.clone(),
            provenance: pool.provenance.clone(),
        })
    }
}

// Preserve the semantic-pool wire layout used by executable schema 12.
record!(PortableSemanticPoolPreVariantConstructionsV1 {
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
    trait_requirement_invocations: Vec<PortableTraitRequirementInvocationPreTraitCallEnvV1>,
    existential_requirement_invocations: Vec<PortableExistentialRequirementInvocationV1>,
    existential_packs: Vec<PortableExistentialPackSpecV1>,
    type_parameter_class_receivers: Vec<PortableTypeParameterRefV1>,
    type_tests: Vec<PortableReifiedTypeTestV1>,
    exact_value_types: Vec<PortableRuntimeTypeRecipeV1>,
    proxy_creation_specs: Vec<PortableProxyCreationSpecV1>,
    type_test_surfaces: Vec<PortableSurfaceTestSpecV1>,
    provenance: Option<SpanV1>,
});

impl From<PortableSemanticPoolPreVariantConstructionsV1> for PortableSemanticPoolV1 {
    fn from(pool: PortableSemanticPoolPreVariantConstructionsV1) -> Self {
        Self {
            acquired_families: Vec::new(),
            trait_family_members: Vec::new(),
            assumed_family_members: Vec::new(),
            existential_family_members: Vec::new(),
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
            trait_requirement_invocations: pool.trait_requirement_invocations.into_iter().map(Into::into).collect(),
            existential_requirement_invocations: pool.existential_requirement_invocations,
            existential_packs: pool.existential_packs,
            type_parameter_class_receivers: pool.type_parameter_class_receivers,
            type_tests: pool.type_tests,
            exact_value_types: pool.exact_value_types,
            proxy_creation_specs: pool.proxy_creation_specs,
            family_restriction_specs: Vec::new(),
            runtime_test_carriers: Vec::new(),
            type_test_surfaces: pool.type_test_surfaces,
            variant_constructions: Vec::new(),
            runtime_intrinsics: Vec::new(),
            runtime_intrinsic_wrapper_certificates: Vec::new(),
            console_intrinsics: Vec::new(),
            checked_existential_packs: Vec::new(),
            trait_call_selectors: Vec::new(),
            provenance: pool.provenance,
        }
    }
}

impl TryFrom<&PortableSemanticPoolV1> for PortableSemanticPoolPreVariantConstructionsV1 {
    type Error = ArtifactError;

    fn try_from(pool: &PortableSemanticPoolV1) -> Result<Self, Self::Error> {
        if !pool.runtime_intrinsics.is_empty() || !pool.runtime_intrinsic_wrapper_certificates.is_empty() {
            return Err(invalid("runtime intrinsic sites require executable schema 37"));
        }
        if !pool.trait_call_selectors.is_empty() {
            return Err(invalid("trait call selectors require executable schema 53"));
        }
        if !pool.acquired_families.is_empty()
            || !pool.trait_family_members.is_empty()
            || !pool.assumed_family_members.is_empty()
            || !pool.existential_family_members.is_empty()
        {
            return Err(invalid("acquired Family inventories require executable schema 16"));
        }
        if !pool.variant_constructions.is_empty() {
            return Err(invalid("variant-construction semantic-pool entries require executable schema 13"));
        }
        let trait_requirement_invocations = pool
            .trait_requirement_invocations
            .iter()
            .map(PortableTraitRequirementInvocationPreTraitCallEnvV1::try_from)
            .collect::<Result<Vec<_>, _>>()?;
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
            trait_requirement_invocations,
            existential_requirement_invocations: pool.existential_requirement_invocations.clone(),
            existential_packs: pool.existential_packs.clone(),
            type_parameter_class_receivers: pool.type_parameter_class_receivers.clone(),
            type_tests: pool.type_tests.clone(),
            exact_value_types: pool.exact_value_types.clone(),
            proxy_creation_specs: pool.proxy_creation_specs.clone(),
            type_test_surfaces: pool.type_test_surfaces.clone(),
            provenance: pool.provenance.clone(),
        })
    }
}

// Preserve the semantic-pool wire layout used by executable schema 11.
record!(PortableSemanticPoolPreSurfaceTestsV1 {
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
    trait_requirement_invocations: Vec<PortableTraitRequirementInvocationPreTraitCallEnvV1>,
    existential_requirement_invocations: Vec<PortableExistentialRequirementInvocationV1>,
    existential_packs: Vec<PortableExistentialPackSpecV1>,
    type_parameter_class_receivers: Vec<PortableTypeParameterRefV1>,
    type_tests: Vec<PortableReifiedTypeTestV1>,
    exact_value_types: Vec<PortableRuntimeTypeRecipeV1>,
    proxy_creation_specs: Vec<PortableProxyCreationSpecV1>,
    provenance: Option<SpanV1>,
});

impl From<PortableSemanticPoolPreSurfaceTestsV1> for PortableSemanticPoolV1 {
    fn from(pool: PortableSemanticPoolPreSurfaceTestsV1) -> Self {
        Self {
            acquired_families: Vec::new(),
            trait_family_members: Vec::new(),
            assumed_family_members: Vec::new(),
            existential_family_members: Vec::new(),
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
            trait_requirement_invocations: pool.trait_requirement_invocations.into_iter().map(Into::into).collect(),
            existential_requirement_invocations: pool.existential_requirement_invocations,
            existential_packs: pool.existential_packs,
            type_parameter_class_receivers: pool.type_parameter_class_receivers,
            type_tests: pool.type_tests,
            exact_value_types: pool.exact_value_types,
            proxy_creation_specs: pool.proxy_creation_specs,
            family_restriction_specs: Vec::new(),
            runtime_test_carriers: Vec::new(),
            type_test_surfaces: Vec::new(),
            variant_constructions: Vec::new(),
            runtime_intrinsics: Vec::new(),
            runtime_intrinsic_wrapper_certificates: Vec::new(),
            console_intrinsics: Vec::new(),
            checked_existential_packs: Vec::new(),
            trait_call_selectors: Vec::new(),
            provenance: pool.provenance,
        }
    }
}

impl TryFrom<&PortableSemanticPoolV1> for PortableSemanticPoolPreSurfaceTestsV1 {
    type Error = ArtifactError;

    fn try_from(pool: &PortableSemanticPoolV1) -> Result<Self, Self::Error> {
        if !pool.runtime_intrinsics.is_empty() || !pool.runtime_intrinsic_wrapper_certificates.is_empty() {
            return Err(invalid("runtime intrinsic sites require executable schema 37"));
        }
        if !pool.trait_call_selectors.is_empty() {
            return Err(invalid("trait call selectors require executable schema 53"));
        }
        if !pool.acquired_families.is_empty()
            || !pool.trait_family_members.is_empty()
            || !pool.assumed_family_members.is_empty()
            || !pool.existential_family_members.is_empty()
        {
            return Err(invalid("acquired Family inventories require executable schema 16"));
        }
        if !pool.type_test_surfaces.is_empty() {
            return Err(invalid("structural-surface type-test entries require executable schema 12"));
        }
        let trait_requirement_invocations = pool
            .trait_requirement_invocations
            .iter()
            .map(PortableTraitRequirementInvocationPreTraitCallEnvV1::try_from)
            .collect::<Result<Vec<_>, _>>()?;
        if !pool.variant_constructions.is_empty() {
            return Err(invalid("variant-construction semantic-pool entries require executable schema 13"));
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
            trait_requirement_invocations,
            existential_requirement_invocations: pool.existential_requirement_invocations.clone(),
            existential_packs: pool.existential_packs.clone(),
            type_parameter_class_receivers: pool.type_parameter_class_receivers.clone(),
            type_tests: pool.type_tests.clone(),
            exact_value_types: pool.exact_value_types.clone(),
            proxy_creation_specs: pool.proxy_creation_specs.clone(),
            provenance: pool.provenance.clone(),
        })
    }
}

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
    trait_requirement_invocations: Vec<PortableTraitRequirementInvocationPreTraitCallEnvV1>,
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
            acquired_families: Vec::new(),
            trait_family_members: Vec::new(),
            assumed_family_members: Vec::new(),
            existential_family_members: Vec::new(),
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
            trait_requirement_invocations: pool.trait_requirement_invocations.into_iter().map(Into::into).collect(),
            existential_requirement_invocations: pool.existential_requirement_invocations,
            existential_packs: pool.existential_packs,
            type_parameter_class_receivers: pool.type_parameter_class_receivers,
            type_tests: pool.type_tests,
            exact_value_types: pool.exact_value_types,
            proxy_creation_specs: Vec::new(),
            family_restriction_specs: Vec::new(),
            runtime_test_carriers: Vec::new(),
            type_test_surfaces: Vec::new(),
            variant_constructions: Vec::new(),
            runtime_intrinsics: Vec::new(),
            runtime_intrinsic_wrapper_certificates: Vec::new(),
            console_intrinsics: Vec::new(),
            checked_existential_packs: Vec::new(),
            trait_call_selectors: Vec::new(),
            provenance: pool.provenance,
        }
    }
}

impl TryFrom<&PortableSemanticPoolV1> for PortableSemanticPoolPreProxyCreationV1 {
    type Error = ArtifactError;

    fn try_from(pool: &PortableSemanticPoolV1) -> Result<Self, Self::Error> {
        if !pool.runtime_intrinsics.is_empty() || !pool.runtime_intrinsic_wrapper_certificates.is_empty() {
            return Err(invalid("runtime intrinsic sites require executable schema 37"));
        }
        if !pool.trait_call_selectors.is_empty() {
            return Err(invalid("trait call selectors require executable schema 53"));
        }
        if !pool.acquired_families.is_empty()
            || !pool.trait_family_members.is_empty()
            || !pool.assumed_family_members.is_empty()
            || !pool.existential_family_members.is_empty()
        {
            return Err(invalid("acquired Family inventories require executable schema 16"));
        }
        if !pool.proxy_creation_specs.is_empty() {
            return Err(invalid("proxy-creation semantic-pool entries require executable schema 11"));
        }
        if !pool.type_test_surfaces.is_empty() {
            return Err(invalid("structural-surface type-test entries require executable schema 12"));
        }
        let trait_requirement_invocations = pool
            .trait_requirement_invocations
            .iter()
            .map(PortableTraitRequirementInvocationPreTraitCallEnvV1::try_from)
            .collect::<Result<Vec<_>, _>>()?;
        if !pool.variant_constructions.is_empty() {
            return Err(invalid("variant-construction semantic-pool entries require executable schema 13"));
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
            trait_requirement_invocations,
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
    trait_requirement_invocations: Vec<PortableTraitRequirementInvocationPreTraitCallEnvV1>,
    existential_requirement_invocations: Vec<PortableExistentialRequirementInvocationV1>,
    existential_packs: Vec<PortableExistentialPackSpecV1>,
    type_parameter_class_receivers: Vec<PortableTypeParameterRefV1>,
    type_tests: Vec<PortableReifiedTypeTestV1>,
    provenance: Option<SpanV1>,
});

impl From<PortableSemanticPoolPreExactValueTypesV1> for PortableSemanticPoolV1 {
    fn from(pool: PortableSemanticPoolPreExactValueTypesV1) -> Self {
        Self {
            acquired_families: Vec::new(),
            trait_family_members: Vec::new(),
            assumed_family_members: Vec::new(),
            existential_family_members: Vec::new(),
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
            trait_requirement_invocations: pool.trait_requirement_invocations.into_iter().map(Into::into).collect(),
            existential_requirement_invocations: pool.existential_requirement_invocations,
            existential_packs: pool.existential_packs,
            type_parameter_class_receivers: pool.type_parameter_class_receivers,
            type_tests: pool.type_tests,
            exact_value_types: Vec::new(),
            proxy_creation_specs: Vec::new(),
            family_restriction_specs: Vec::new(),
            runtime_test_carriers: Vec::new(),
            type_test_surfaces: Vec::new(),
            variant_constructions: Vec::new(),
            runtime_intrinsics: Vec::new(),
            runtime_intrinsic_wrapper_certificates: Vec::new(),
            console_intrinsics: Vec::new(),
            checked_existential_packs: Vec::new(),
            trait_call_selectors: Vec::new(),
            provenance: pool.provenance,
        }
    }
}

impl TryFrom<&PortableSemanticPoolV1> for PortableSemanticPoolPreExactValueTypesV1 {
    type Error = ArtifactError;

    fn try_from(pool: &PortableSemanticPoolV1) -> Result<Self, Self::Error> {
        if !pool.runtime_intrinsics.is_empty() || !pool.runtime_intrinsic_wrapper_certificates.is_empty() {
            return Err(invalid("runtime intrinsic sites require executable schema 37"));
        }
        if !pool.trait_call_selectors.is_empty() {
            return Err(invalid("trait call selectors require executable schema 53"));
        }
        if !pool.acquired_families.is_empty()
            || !pool.trait_family_members.is_empty()
            || !pool.assumed_family_members.is_empty()
            || !pool.existential_family_members.is_empty()
        {
            return Err(invalid("acquired Family inventories require executable schema 16"));
        }
        if !pool.proxy_creation_specs.is_empty() {
            return Err(invalid("proxy-creation semantic-pool entries require executable schema 11"));
        }
        if !pool.exact_value_types.is_empty() {
            return Err(invalid("exact value-type semantic-pool entries require executable schema 9"));
        }
        if !pool.type_test_surfaces.is_empty() {
            return Err(invalid("structural-surface type-test entries require executable schema 12"));
        }
        let trait_requirement_invocations = pool
            .trait_requirement_invocations
            .iter()
            .map(PortableTraitRequirementInvocationPreTraitCallEnvV1::try_from)
            .collect::<Result<Vec<_>, _>>()?;
        if !pool.variant_constructions.is_empty() {
            return Err(invalid("variant-construction semantic-pool entries require executable schema 13"));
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
            trait_requirement_invocations,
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
    trait_requirement_invocations: Vec<PortableTraitRequirementInvocationPreTraitCallEnvV1>,
    existential_requirement_invocations: Vec<PortableExistentialRequirementInvocationV1>,
    existential_packs: Vec<PortableExistentialPackSpecV1>,
    type_parameter_class_receivers: Vec<PortableTypeParameterRefV1>,
    provenance: Option<SpanV1>,
});

impl From<PortableSemanticPoolPreReifiedV1> for PortableSemanticPoolV1 {
    fn from(pool: PortableSemanticPoolPreReifiedV1) -> Self {
        Self {
            acquired_families: Vec::new(),
            trait_family_members: Vec::new(),
            assumed_family_members: Vec::new(),
            existential_family_members: Vec::new(),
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
            trait_requirement_invocations: pool.trait_requirement_invocations.into_iter().map(Into::into).collect(),
            existential_requirement_invocations: pool.existential_requirement_invocations,
            existential_packs: pool.existential_packs,
            type_parameter_class_receivers: pool.type_parameter_class_receivers,
            type_tests: Vec::new(),
            exact_value_types: Vec::new(),
            proxy_creation_specs: Vec::new(),
            family_restriction_specs: Vec::new(),
            runtime_test_carriers: Vec::new(),
            type_test_surfaces: Vec::new(),
            variant_constructions: Vec::new(),
            runtime_intrinsics: Vec::new(),
            runtime_intrinsic_wrapper_certificates: Vec::new(),
            console_intrinsics: Vec::new(),
            checked_existential_packs: Vec::new(),
            trait_call_selectors: Vec::new(),
            provenance: pool.provenance,
        }
    }
}

impl TryFrom<&PortableSemanticPoolV1> for PortableSemanticPoolPreReifiedV1 {
    type Error = ArtifactError;

    fn try_from(pool: &PortableSemanticPoolV1) -> Result<Self, Self::Error> {
        if !pool.runtime_intrinsics.is_empty() || !pool.runtime_intrinsic_wrapper_certificates.is_empty() {
            return Err(invalid("runtime intrinsic sites require executable schema 37"));
        }
        if !pool.trait_call_selectors.is_empty() {
            return Err(invalid("trait call selectors require executable schema 53"));
        }
        if !pool.acquired_families.is_empty()
            || !pool.trait_family_members.is_empty()
            || !pool.assumed_family_members.is_empty()
            || !pool.existential_family_members.is_empty()
        {
            return Err(invalid("acquired Family inventories require executable schema 16"));
        }
        if !pool.proxy_creation_specs.is_empty() {
            return Err(invalid("proxy-creation semantic-pool entries require executable schema 11"));
        }
        if !pool.exact_value_types.is_empty() {
            return Err(invalid("exact value-type semantic-pool entries require executable schema 9"));
        }
        if !pool.type_tests.is_empty() {
            return Err(invalid("reified type-test semantic-pool entries require executable schema 8"));
        }
        if !pool.type_test_surfaces.is_empty() {
            return Err(invalid("structural-surface type-test entries require executable schema 12"));
        }
        let trait_requirement_invocations = pool
            .trait_requirement_invocations
            .iter()
            .map(PortableTraitRequirementInvocationPreTraitCallEnvV1::try_from)
            .collect::<Result<Vec<_>, _>>()?;
        if !pool.variant_constructions.is_empty() {
            return Err(invalid("variant-construction semantic-pool entries require executable schema 13"));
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
            trait_requirement_invocations,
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
    trait_requirement_invocations: Vec<PortableTraitRequirementInvocationPreTraitCallEnvV1>,
    type_parameter_class_receivers: Vec<PortableTypeParameterRefV1>,
    provenance: Option<SpanV1>,
});

impl From<PortableSemanticPoolPreExistentialV1> for PortableSemanticPoolV1 {
    fn from(pool: PortableSemanticPoolPreExistentialV1) -> Self {
        Self {
            acquired_families: Vec::new(),
            trait_family_members: Vec::new(),
            assumed_family_members: Vec::new(),
            existential_family_members: Vec::new(),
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
            trait_requirement_invocations: pool.trait_requirement_invocations.into_iter().map(Into::into).collect(),
            existential_requirement_invocations: Vec::new(),
            existential_packs: Vec::new(),
            type_parameter_class_receivers: pool.type_parameter_class_receivers,
            type_tests: Vec::new(),
            exact_value_types: Vec::new(),
            proxy_creation_specs: Vec::new(),
            family_restriction_specs: Vec::new(),
            runtime_test_carriers: Vec::new(),
            type_test_surfaces: Vec::new(),
            variant_constructions: Vec::new(),
            runtime_intrinsics: Vec::new(),
            runtime_intrinsic_wrapper_certificates: Vec::new(),
            console_intrinsics: Vec::new(),
            checked_existential_packs: Vec::new(),
            trait_call_selectors: Vec::new(),
            provenance: pool.provenance,
        }
    }
}

impl TryFrom<&PortableSemanticPoolV1> for PortableSemanticPoolPreExistentialV1 {
    type Error = ArtifactError;

    fn try_from(pool: &PortableSemanticPoolV1) -> Result<Self, Self::Error> {
        if !pool.runtime_intrinsics.is_empty() || !pool.runtime_intrinsic_wrapper_certificates.is_empty() {
            return Err(invalid("runtime intrinsic sites require executable schema 37"));
        }
        if !pool.trait_call_selectors.is_empty() {
            return Err(invalid("trait call selectors require executable schema 53"));
        }
        if !pool.acquired_families.is_empty()
            || !pool.trait_family_members.is_empty()
            || !pool.assumed_family_members.is_empty()
            || !pool.existential_family_members.is_empty()
        {
            return Err(invalid("acquired Family inventories require executable schema 16"));
        }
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
        if !pool.type_test_surfaces.is_empty() {
            return Err(invalid("structural-surface type-test entries require executable schema 12"));
        }
        let trait_requirement_invocations = pool
            .trait_requirement_invocations
            .iter()
            .map(PortableTraitRequirementInvocationPreTraitCallEnvV1::try_from)
            .collect::<Result<Vec<_>, _>>()?;
        if !pool.variant_constructions.is_empty() {
            return Err(invalid("variant-construction semantic-pool entries require executable schema 13"));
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
            trait_requirement_invocations,
            type_parameter_class_receivers: pool.type_parameter_class_receivers.clone(),
            provenance: pool.provenance.clone(),
        })
    }
}
