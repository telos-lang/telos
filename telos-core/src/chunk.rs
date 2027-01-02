pub(crate) mod tuple_key;
use crate::bytecode::Bytecode;
use crate::compiler::lib::CompilerError;
use crate::heap::ClassId;
use crate::interner::Symbol;
use crate::modules::semantic_lowering::{
    AnonymousProductConstructionLoweringSpec, DataConstructionLoweringSpec, DataDeclarationLoweringSpec, EnumLoweringSpec, ExecutableFamilyCandidateSet,
    ExecutableFamilyDescriptor, ExecutableInvocationTarget, ExistentialPackSpec, ExistentialRequirementInvocationSpec, InterceptionHandlerInvocationSpec,
    InterceptionHandlerKind, TraitInvocationSpec, TraitRequirementInvocationSpec, VariantConstructionLoweringSpec,
};
use crate::typing::{RuntimeCallEnvironmentRecipe, RuntimeTypeRecipe};
use crate::value::Value;
use std::cell::Cell;
use std::collections::{HashMap, HashSet};
use std::sync::Arc;
use telos_common::range::SourceRange;
use telos_compiler_artifact::executable::prototype::{PortableCaseProvenanceAnchorV1, PortableCaseTraitSiteV1};
use telos_semantic::identity::{BindingId, CallableId, DataConstructorId, ExpressionId, VariantFieldId, VariantId};
use telos_semantic::identity::{DeclarationId, DispatchSide};
use telos_semantic::types::family::FamilyOperationShape;
use telos_type_meta::StableTypeParameterRef;
use telos_type_meta::identity::StableCallableRef;

/// Native case-trait site metadata, retained with owner-bearing semantic IDs
/// until capture relocates the operation into its callable-local ordinal.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CaseTraitSite {
    pub callable: CallableId,
    pub operation: ExpressionId,
}

/// Runtime authority tying a checked case call back to its exact live opened
/// case local and expected variant target.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct CaseCheckedCallContext {
    pub case_local: u16,
    pub variant: u16,
}

/// The semantic producer attached to one actual instruction in a chunk.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum CaseProvenanceAnchorKind {
    VariantTest {
        match_expression: ExpressionId,
        arm_index: u32,
    },
    Payload {
        match_expression: ExpressionId,
        arm_index: u32,
        binding: BindingId,
        field: VariantFieldId,
    },
    BindingRead {
        expression: ExpressionId,
    },
    /// Exact one-time initialization that carries an authenticated checked
    /// call result into an immutable local binding.
    BindingInitialization {
        binding: BindingId,
        producer: ExpressionId,
    },
    CheckedCall {
        expression: ExpressionId,
        case_local: u16,
        variant: u16,
    },
}

/// Owner-qualified evidence for one producer instruction.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CaseProvenanceAnchor {
    pub callable: CallableId,
    pub kind: CaseProvenanceAnchorKind,
}

/// Static-versus-checked boundary classification for an executable send site.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum SendBoundaryKind {
    /// Statically proven call site; caller and target contract align without
    /// a Dynamic return-boundary check.
    Proven,
    /// Dynamic / unbound send site whose caller contract must be enforced at
    /// dispatch and return boundaries.
    Checked,
    /// Send in a chunk whose rows are authoritative but which has no row.
    Unrecorded,
}

/// Placeholder pool naming nodes of a source-only exact metadata bundle.
///
/// Source lowering does not know which pool an exact bundle will occupy; the
/// VM installs the bundle on first use and rebinds handles under this pool to
/// it. Portable projection never accepts a handle under this pool.
pub const EXACT_BUNDLE_PLACEHOLDER_POOL: crate::typing::MetadataPoolId = crate::typing::MetadataPoolId(u32::MAX);

/// Caller contract of one checked send site: the caller's
/// `Message<TSel, A, R>` (typed-dispatch.md, "The send site").
///
/// `A` and `R` are split out of the caller's `Message` type once, when the
/// site is lowered or materialized, so dispatch and return boundaries never
/// reverse-inspect `Message` type arguments at a send. The whole message
/// construction stays for consumers that reify the message value
/// (`doesNotUnderstand`, `Invocation.message`).
///
/// Both recipes share the coordinate space of the message's own type root.
/// When `message_construction.exact_type` is present they name nodes of that
/// source exact bundle under [`EXACT_BUNDLE_PLACEHOLDER_POOL`], and the VM
/// rebinds them to the installed bundle. Otherwise they name nodes of the
/// relocated pool the message recipe names.
#[derive(Clone, Debug, PartialEq)]
pub struct CheckedCallSiteSpec {
    /// The caller's `Message<TSel, A, R>` data construction.
    pub message_construction: Arc<DataConstructionLoweringSpec>,
    /// Caller argument pack `A`.
    pub arguments: RuntimeTypeRecipe,
    /// Caller expected result `R`.
    pub result: RuntimeTypeRecipe,
}

impl CheckedCallSiteSpec {
    /// Splits `A` and `R` out of a source-lowered `Message` construction,
    /// reading the root of its exact metadata bundle.
    pub fn from_exact_message(message_construction: Arc<DataConstructionLoweringSpec>) -> Result<Self, String> {
        let bundle = message_construction
            .exact_type
            .clone()
            .ok_or_else(|| "checked caller contract has no exact Message metadata".to_string())?;
        let root = bundle
            .runtime_roots
            .first()
            .ok_or_else(|| "checked caller contract has no exact Message root".to_string())?
            .form;
        Self::split(message_construction, &bundle.types, EXACT_BUNDLE_PLACEHOLDER_POOL, root)
    }

    /// Splits `A` and `R` out of a materialized `Message` construction.
    ///
    /// A closed contract names an installed metadata pool node. A generic
    /// (template) contract is relocated structurally, so its root is an
    /// overlay `Applied` node whose `TSel`/`A`/`R` arguments are themselves
    /// runtime type references; those are split directly, keeping the
    /// recipe kind of the message.
    pub fn from_relocated_message(
        message_construction: Arc<DataConstructionLoweringSpec>,
        registry: &crate::typing::registry::RuntimeTypingRegistry,
        overlay: &crate::typing::overlay::RuntimeTypingOverlay,
    ) -> Result<Self, String> {
        let (RuntimeTypeRecipe::Closed(root) | RuntimeTypeRecipe::Template(root)) = message_construction.type_recipe;
        match root {
            crate::typing::RuntimeTypeRef::Base { pool, node } => {
                let loaded = registry
                    .get_pool(pool)
                    .ok_or_else(|| format!("checked caller contract names absent metadata pool {}", pool.0))?;
                Self::split(message_construction, &loaded.bundle.types, pool, node)
            }
            crate::typing::RuntimeTypeRef::Overlay(id) => {
                let node = overlay
                    .type_node(id)
                    .ok_or_else(|| format!("checked caller contract names absent overlay type {}", id.0))?;
                Self::split_overlay(message_construction, node)
            }
        }
    }

    fn split_overlay(message_construction: Arc<DataConstructionLoweringSpec>, node: &crate::typing::overlay::RuntimeOverlayTypeNode) -> Result<Self, String> {
        use crate::typing::overlay::RuntimeStaticArgument;
        if message_construction.constructor.owner != telos_semantic::caller_contract::message_declaration() {
            return Err("checked caller contract is not a Message".into());
        }
        let crate::typing::overlay::RuntimeOverlayTypeNode::Applied { arguments, .. } = node else {
            return Err("checked caller contract is not an applied Message".into());
        };
        let [_selector, RuntimeStaticArgument::Term(arguments), RuntimeStaticArgument::Term(result)] = &**arguments else {
            return Err("checked caller contract has no TSel/A/R type indices".into());
        };
        let recipe = |ty| match message_construction.type_recipe {
            RuntimeTypeRecipe::Closed(_) => RuntimeTypeRecipe::Closed(ty),
            RuntimeTypeRecipe::Template(_) => RuntimeTypeRecipe::Template(ty),
        };
        Ok(Self {
            arguments: recipe(*arguments),
            result: recipe(*result),
            message_construction,
        })
    }

    fn split(
        message_construction: Arc<DataConstructionLoweringSpec>,
        types: &[telos_type_meta::type_node::TypeNodeEntry],
        pool: crate::typing::MetadataPoolId,
        root: telos_type_meta::type_node::TypeNodeId,
    ) -> Result<Self, String> {
        use telos_type_meta::type_node::{StaticArgumentRef, TypeNode};
        if message_construction.constructor.owner != telos_semantic::caller_contract::message_declaration() {
            return Err("checked caller contract is not a Message".into());
        }
        let Some(TypeNode::Applied { arguments, .. }) = types.get(root.0 as usize).map(|entry| &entry.form) else {
            return Err("checked caller contract is not an applied Message".into());
        };
        let [_selector, StaticArgumentRef::Term(arguments), StaticArgumentRef::Term(result)] = &**arguments else {
            return Err("checked caller contract has no TSel/A/R type indices".into());
        };
        let recipe = |node| {
            let ty = crate::typing::RuntimeTypeRef::Base { pool, node };
            match message_construction.type_recipe {
                RuntimeTypeRecipe::Closed(_) => RuntimeTypeRecipe::Closed(ty),
                RuntimeTypeRecipe::Template(_) => RuntimeTypeRecipe::Template(ty),
            }
        };
        Ok(Self {
            arguments: recipe(*arguments),
            result: recipe(*result),
            message_construction,
        })
    }
}

/// Checked result recipes for an immutable Tuple parameter. A dependent
/// key uses the caller environment and has no literal value.
#[derive(Clone, Debug, PartialEq)]
pub struct TupleAtLiteralSiteSpec {
    pub owner: Arc<StableCallableRef>,
    pub mandatory: bool,
    pub expression: u32,
    pub receiver_slot: u32,
    pub operation: crate::primitive::tuple::TupleCheckedOperation,
    /// V40/V41 transport compatibility only. The checked key recipe and
    /// the operand origin determine the semantic key, including large Ints.
    pub legacy_literal_bits: Option<u64>,
    pub recipes: Arc<crate::primitive::tuple::TupleAtCheckedResultRecipes>,
}

/// Compiler-proven site contract established against the static receiver surface `S`.
#[derive(Clone, Debug, PartialEq)]
pub struct ProvenCallSiteSpec {
    pub arguments: RuntimeTypeRecipe,
    pub result: RuntimeTypeRecipe,
    pub tuple_at: Option<TupleAtLiteralSiteSpec>,
}

/// Compiler-attached scalar contribution candidate. This is not admitted
/// runtime authority: executable operand flow and recipe identity must be
/// checked independently before a residual capture may consume it.
#[derive(Clone, Debug, PartialEq)]
pub struct ActualScalarSiteCandidate {
    pub expression: u32,
    pub contributions: Box<[ActualScalarSlotCandidate]>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct ActualScalarSlotCandidate {
    pub producer: u32,
    pub label: Option<Box<str>>,
    pub recipe: Option<RuntimeTypeRecipe>,
}

/// Explicit dispatch-boundary metadata for one executable call site.
#[derive(Clone, Debug, PartialEq)]
pub enum ExecutableSendSite {
    /// Statically proven site; no caller contract is enforced at runtime.
    Proven {
        caller_surface: Option<RuntimeTypeRecipe>,
        caller_contract: Option<ProvenCallSiteSpec>,
        actual_scalar_candidate: Option<Arc<ActualScalarSiteCandidate>>,
    },
    /// Checked site enforcing its caller contract at dispatch and return.
    Checked {
        /// The caller's split `Message<TSel, A, R>` contract.
        caller_contract: Arc<CheckedCallSiteSpec>,
        /// Surface the checker established for the receiver at this send.
        caller_surface: Option<RuntimeTypeRecipe>,
    },
    /// Dispatch-time marker for a send that has no row in a chunk whose rows
    /// are authoritative (see [`Chunk::send_sites_recorded`]). It is never
    /// registered or persisted. Interception fails closed on it instead of
    /// assuming a proven site.
    Unrecorded,
}

impl ExecutableSendSite {
    /// Static-versus-checked classification of this site.
    pub fn boundary(&self) -> SendBoundaryKind {
        match self {
            Self::Proven { .. } => SendBoundaryKind::Proven,
            Self::Checked { .. } => SendBoundaryKind::Checked,
            Self::Unrecorded => SendBoundaryKind::Unrecorded,
        }
    }

    pub fn caller_surface(&self) -> Option<RuntimeTypeRecipe> {
        match self {
            Self::Proven { caller_surface, .. } | Self::Checked { caller_surface, .. } => *caller_surface,
            Self::Unrecorded => None,
        }
    }

    /// The compiler-proven site contract, or `None` when not recorded or checked.
    pub fn proven_contract(&self) -> Option<ProvenCallSiteSpec> {
        match self {
            Self::Proven { caller_contract, .. } => caller_contract.clone(),
            Self::Checked { .. } | Self::Unrecorded => None,
        }
    }

    /// Source candidate only; never a runtime type assertion.
    pub fn actual_scalar_candidate(&self) -> Option<&ActualScalarSiteCandidate> {
        self.actual_scalar_candidate_arc().map(Arc::as_ref)
    }

    pub(crate) fn actual_scalar_candidate_arc(&self) -> Option<&Arc<ActualScalarSiteCandidate>> {
        match self {
            Self::Proven { actual_scalar_candidate, .. } => actual_scalar_candidate.as_ref(),
            _ => None,
        }
    }

    pub fn tuple_at_ref(&self) -> Option<&TupleAtLiteralSiteSpec> {
        match self {
            Self::Proven { caller_contract, .. } => caller_contract.as_ref().and_then(|contract| contract.tuple_at.as_ref()),
            Self::Checked { .. } | Self::Unrecorded => None,
        }
    }

    pub fn tuple_at(&self) -> Option<TupleAtLiteralSiteSpec> {
        self.tuple_at_ref().cloned()
    }

    /// The checked caller contract, or `None` for a proven or unrecorded site.
    pub fn checked_site(&self) -> Option<&Arc<CheckedCallSiteSpec>> {
        match self {
            Self::Proven { .. } | Self::Unrecorded => None,
            Self::Checked { caller_contract, .. } => Some(caller_contract),
        }
    }

    /// The caller `Message` construction of a checked site.
    pub fn checked_contract(&self) -> Option<&Arc<DataConstructionLoweringSpec>> {
        self.checked_site().map(|site| &site.message_construction)
    }
}

/// Cached resolution for an `InvokeResolvedAssociated` target.
#[derive(Debug, Clone, Copy)]
pub struct AssociatedTargetCache {
    pub receiver: Value,
    pub method: crate::heap::ObjRef,
    pub world_version: u64,
}

/// Compiler-materialized conditional dispatch entry for a bound behavior
/// family. The fallback method is compiled once per canonical callable; the
/// declaring owner remains explicit for runtime hierarchy probing.
#[derive(Debug, Clone)]
pub struct ConditionalFamilyEntry {
    pub operation: FamilyOperationShape,
    pub selector: Symbol,
    pub declaring_owner: DeclarationId,
    pub side: DispatchSide,
    /// Constant-pool index for the compiled fallback method. Keeping the
    /// handle in the chunk constants preserves the ordinary closure GC root.
    pub fallback_method: u16,
    pub call_environment_recipe: Option<Arc<RuntimeCallEnvironmentRecipe>>,
}

#[derive(Debug, Clone, Default)]
pub struct ConditionalFamilyDescriptor {
    pub entries: Box<[ConditionalFamilyEntry]>,
}

/// A live acquisition inventory, separate from associated frozen Families.
#[derive(Debug, Clone)]
pub struct AcquiredFamilyDescriptor {
    pub members: Arc<[crate::modules::semantic_lowering::ExecutableAcquiredFamilyMember]>,
    pub conditional: Option<u16>,
    /// Member index and owner-local trait invocation pool index.
    pub trait_invocations: Box<[(u16, u16)]>,
    /// Member index and owner-local trait requirement invocation pool index
    /// (for assumed generic evidence and abstract `Self` requirements).
    pub assumed_invocations: Box<[(u16, u16)]>,
    /// Member index and owner-local existential requirement invocation pool index.
    pub existential_invocations: Box<[(u16, u16)]>,
}

/// Runtime descriptor for one `InvokeConditional` instruction. All constant
/// and call-environment references remain owner-local to this Chunk.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ExecutableConditionalInvocation {
    /// Constant index of the selector Symbol.
    pub selector: u16,
    /// Constant index of the declaring ModuleObject.
    pub declaring_module: u16,
    /// Constant index of the declaring class name Symbol.
    pub declaring_name: u16,
    /// Whether override lookup uses the declaring metaclass.
    pub class_side: bool,
    /// Constant index of the compiled fallback MethodObject.
    pub fallback_method: u16,
    /// Index of the call-environment recipe in this Chunk's semantic pool.
    pub call_environment_recipe: u16,
}

/// Runtime-only trait target carried by executable chunks.
///
/// Semantic proof products are consumed before bytecode emission. The VM needs
/// only the exact selected executable target; retaining the full semantic
/// `RequirementSelectionTemplate` here would make source-free artifact load
/// depend on checker-only evidence that is intentionally absent from .telosc.
#[derive(Debug, Clone, Eq, Hash, PartialEq)]
pub enum ExecutableTraitSelectionTarget {
    Callable(telos_semantic::identity::CallableId),
    DataComponent(telos_semantic::identity::DataComponentId),
}

/// Runtime-only projection of one proven semantic trait invocation.
///
/// The source `TraitInvocationSpec` remains in the pool for artifact capture
/// and diagnostics. This record is the VM contract and contains no semantic
/// search/proof state.
#[derive(Debug, Clone, Eq, PartialEq)]
pub struct ExecutableTraitInvocationSpec {
    pub selection: ExecutableTraitSelectionTarget,
    pub selection_is_trait_default: bool,
    pub requirement: telos_semantic::traits::TraitRequirementId,
    pub requirement_slot: u16,
    pub requirement_slots: Box<[(telos_semantic::traits::TraitRequirementId, u16)]>,
    pub requirement_targets: Box<[(telos_semantic::traits::TraitRequirementId, ExecutableTraitSelectionTarget)]>,
    pub antecedent_slots: Box<[(u16, ExecutableTraitSelectionTarget, telos_common::selector::Selector)]>,
    pub type_bindings: Box<[(StableTypeParameterRef, crate::typing::RuntimeTypeRecipe)]>,
    pub call_environment_recipe: Option<Arc<RuntimeCallEnvironmentRecipe>>,
    pub call_selector: Option<telos_common::selector::Selector>,
}

impl ExecutableTraitInvocationSpec {
    pub(crate) fn from_semantic(spec: &TraitInvocationSpec) -> Self {
        fn target(selection: &telos_semantic::impls::RequirementSelectionTemplate) -> ExecutableTraitSelectionTarget {
            use telos_semantic::impls::RequirementSelectionTemplate as S;
            match selection {
                S::ConformanceCallable { callable } | S::InherentCallable { callable, .. } | S::TraitDefault { callable } => {
                    ExecutableTraitSelectionTarget::Callable(callable.clone())
                }
                S::ConditionalInherent { candidate, .. } => ExecutableTraitSelectionTarget::Callable(candidate.callable.clone()),
                S::DataComponent { component, .. } => ExecutableTraitSelectionTarget::DataComponent(component.clone()),
            }
        }

        let mut requirement_targets = spec
            .selection
            .requirement_targets
            .iter()
            .map(|(requirement, selection)| (requirement.clone(), target(selection)))
            .collect::<Vec<_>>();
        requirement_targets.sort_by(|(left, _), (right, _)| left.cmp(right));

        Self {
            selection: target(&spec.selection.selection),
            selection_is_trait_default: matches!(
                spec.selection.selection,
                telos_semantic::impls::RequirementSelectionTemplate::TraitDefault { .. }
            ),
            requirement: spec.selection.requirement.clone(),
            requirement_slot: spec.requirement_slot,
            requirement_slots: spec.requirement_slots.clone(),
            requirement_targets: requirement_targets.into_boxed_slice(),
            antecedent_slots: spec
                .antecedent_slots
                .iter()
                .map(|(slot, selection, selector)| (*slot, target(selection), selector.clone()))
                .collect(),
            type_bindings: spec.type_bindings.clone(),
            call_environment_recipe: spec.call_environment_recipe.clone(),
            call_selector: spec.call_selector.clone(),
        }
    }

    pub fn requirement_target(&self, requirement: &telos_semantic::traits::TraitRequirementId) -> Option<&ExecutableTraitSelectionTarget> {
        self.requirement_targets
            .binary_search_by(|(candidate, _)| candidate.cmp(requirement))
            .ok()
            .map(|index| &self.requirement_targets[index].1)
    }
}

/// Runtime-owned handler evidence attached to a generated-proxy creation site.
#[derive(Debug, Clone, Eq, PartialEq)]
pub enum ExecutableProxyCreationHandler {
    /// Exact handler invocation proved at this creating send.
    /// `handler_invocation_slot` indexes `ExecutableSemanticPool.trait_invocations`
    /// and `ExecutableSemanticPool.runtime_trait_invocations`.
    Exact {
        kind: InterceptionHandlerKind,
        coordinate: crate::modules::semantic_lowering::ProxyHandlerEvidenceCoordinate,
        handler_invocation_slot: u32,
        site_parameter: StableTypeParameterRef,
        arm_parameter: StableTypeParameterRef,
        /// Compiler-certified live handler candidates (PROXY-HANDLER-LIVE).
        live: crate::modules::semantic_lowering::InterceptionHandlerLiveSpec,
    },
    /// Statically verified forwarded/derived `Intercept` or `TransformSend`
    /// bound; runtime resolves the witness from `Proxy`'s activation
    /// `conformance_environment`.
    Forwarded {
        kind: InterceptionHandlerKind,
        coordinate: crate::modules::semantic_lowering::ProxyHandlerEvidenceCoordinate,
    },
}

/// Runtime-owned Family restriction evidence attached to one certified
/// restriction send. The scope is closed and compiler-projected from the
/// requested protocol's confined requirements.
#[derive(Debug, Clone, Eq, PartialEq)]
pub struct ExecutableFamilyRestrictionSpec {
    pub scope: telos_common::selector::SelectorScope,
    pub scope_type: Option<RuntimeTypeRecipe>,
    pub result_type: RuntimeTypeRecipe,
}

/// Runtime-owned creation evidence attached to a generated-proxy send instruction.
#[derive(Debug, Clone, Eq, PartialEq)]
pub struct ExecutableProxyCreationSpec {
    /// Checked target method for a final route exposed by the forwarding capability.
    pub final_route: Option<telos_semantic::identity::CallableId>,
    /// Encoded selectors that receive stubs when the static surface is a ground
    /// structural row; `None` for a nominal/reified surface.
    pub selectors: Option<Box<[Box<str>]>>,
    /// Handler evidence proved at this creating send.
    pub handler: Option<ExecutableProxyCreationHandler>,
    /// Runtime recipe of the result map `FR` of a transforming creation.
    pub transform: Option<RuntimeTypeRecipe>,
    /// Whether the argument map `FA` of a transforming creation is an
    /// identity recipe (TMAP-IDENTITY). `false` for every other creation.
    pub argument_map_identity: bool,
}

/// Runtime-owned projection of one exact typed-interception handler witness.
///
/// This is transport only: no generated proxy or stub references it until
/// proxy synthesis explicitly installs the returned semantic-pool index.
#[derive(Debug, Clone, Eq, PartialEq)]
pub struct ExecutableInterceptionHandlerSpec {
    pub kind: InterceptionHandlerKind,
    pub handler_invocation: ExecutableTraitInvocationSpec,
    pub site_parameter: StableTypeParameterRef,
    pub arm_parameter: StableTypeParameterRef,
    /// Compiler-certified live handler candidates (PROXY-HANDLER-LIVE).
    pub live: crate::modules::semantic_lowering::InterceptionHandlerLiveSpec,
}

impl ExecutableInterceptionHandlerSpec {
    pub(crate) fn from_semantic(spec: &InterceptionHandlerInvocationSpec) -> Self {
        Self {
            kind: spec.kind,
            handler_invocation: ExecutableTraitInvocationSpec::from_semantic(&spec.handler_invocation),
            site_parameter: spec.ground_bindings.site_parameter.clone(),
            arm_parameter: spec.ground_bindings.arm_parameter.clone(),
            live: spec.live.clone(),
        }
    }
}

/// Cold executable proof metadata for one admitted runtime-intrinsic site (`opt.bytecode.bytecode-and-vm-execution`).
///
/// Retained in [`ExecutableSemanticPool::runtime_intrinsic_proofs`] for
/// disassembly, diagnostics, and portable artifact capture. Hot VM execution
/// reads only the parallel compact `ResolvedRuntimeIntrinsic` table on
/// [`Chunk`].
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ExecutableRuntimeIntrinsicProof {
    pub operation: telos_common::runtime_intrinsic::RuntimeIntrinsicOperation,
    pub callable: CallableId,
    pub representation: telos_common::runtime_intrinsic::RuntimeRepresentationProof,
    pub authority: telos_common::runtime_intrinsic::RuntimeIntrinsicAuthoritySpec,
    pub coverage: telos_common::runtime_intrinsic::RuntimeIntrinsicCoverage,
    pub native_key: Option<telos_native_meta::PrimitiveKey>,
    pub orientation: Option<crate::modules::semantic_lowering::BilateralOrientation>,
    pub wrapper_certificate: Option<telos_compiler_artifact::executable::wrapper::PortableRuntimeIntrinsicWrapperCertificateV1>,
}

/// Typed executable semantic side table stored directly on Chunk.
#[derive(Debug, Clone, Default)]
pub struct ExecutableSemanticPool {
    pub enum_specs: Vec<Arc<EnumLoweringSpec>>,
    pub variant_targets: Vec<VariantId>,
    pub variant_target_index: HashMap<VariantId, u16>,
    pub data_specs: Vec<Arc<DataDeclarationLoweringSpec>>,
    pub data_targets: Vec<DataConstructorId>,
    pub data_target_index: HashMap<DataConstructorId, u16>,
    pub data_constructions: Vec<Arc<DataConstructionLoweringSpec>>,
    pub data_construction_caches: Vec<Cell<Option<crate::data::RuntimeDataDescriptorId>>>,
    pub anonymous_product_specs: Vec<Arc<AnonymousProductConstructionLoweringSpec>>,
    pub call_environment_recipes: Vec<Arc<RuntimeCallEnvironmentRecipe>>,
    /// Runtime-only `InvokeConditional` descriptors. Not serialized: artifact
    /// capture expands them into each instruction, and materialization
    /// rebuilds this table from the portable instruction.
    pub conditional_invocations: Vec<ExecutableConditionalInvocation>,
    pub associated_targets: Vec<ExecutableInvocationTarget>,
    pub associated_target_caches: Vec<Cell<Option<AssociatedTargetCache>>>,
    pub family_descriptors: Vec<Arc<ExecutableFamilyDescriptor>>,
    pub conditional_family_descriptors: Vec<ConditionalFamilyDescriptor>,
    pub acquired_family_descriptors: Vec<AcquiredFamilyDescriptor>,
    pub family_operations: Vec<FamilyOperationShape>,
    pub family_candidate_sets: Vec<ExecutableFamilyCandidateSet>,
    /// Full source semantic invocation retained for portable artifact capture.
    pub trait_invocations: Vec<TraitInvocationSpec>,
    /// Runtime projection consumed by the VM and reconstructible from .telosc.
    pub runtime_trait_invocations: Vec<ExecutableTraitInvocationSpec>,
    /// Exact typed-interception handler products available to generated
    /// proxy/stub descriptors. These entries are not yet serialized.
    pub interception_handlers: Vec<ExecutableInterceptionHandlerSpec>,
    pub trait_requirement_invocations: Vec<TraitRequirementInvocationSpec>,
    pub existential_requirement_invocations: Vec<ExistentialRequirementInvocationSpec>,
    pub existential_packs: Vec<ExistentialPackSpec>,
    /// Runtime-checked openings addressed by PackExistentialChecked.
    pub checked_existential_packs: Vec<crate::modules::semantic_lowering::CheckedExistentialPackSpec>,
    pub type_parameter_class_receivers: Vec<StableTypeParameterRef>,
    /// Certified reified membership targets addressed by TypeTestReified.
    pub type_tests: Vec<Arc<crate::typing::membership::ReifiedTypeTestSpec>>,
    /// Certified runtime test carrier operations addressed by TypeTestRuntime,
    /// RuntimeTestAsTest, RuntimeTestAdmits, and RuntimeTestNarrow.
    pub runtime_test_carriers: Vec<Arc<crate::typing::membership::RuntimeTestCarrierSpec>>,
    /// Canonical type recipes addressed by RetainRuntimeType and ReifyTypeForm.
    pub exact_value_types: Vec<RuntimeTypeRecipe>,
    /// Cold executable proof rows addressed by `TryRuntimeIntrinsic` / `RuntimeIntrinsic`.
    pub runtime_intrinsic_proofs: Vec<ExecutableRuntimeIntrinsicProof>,
    /// Compiler-owned console intrinsic specifications addressed by `InvokeIntrinsic` / `InvokeIntrinsicPack`.
    pub console_intrinsics: Vec<crate::vm::console_intrinsic::ExecutableIntrinsicSpec>,
}

impl ExecutableSemanticPool {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn add_console_intrinsic(&mut self, spec: crate::vm::console_intrinsic::ExecutableIntrinsicSpec, span: SourceRange) -> Result<u16, CompilerError> {
        let index = u16::try_from(self.console_intrinsics.len()).map_err(|_| CompilerError::ExecutableSemanticPoolOverflow {
            kind: "ConsoleIntrinsic",
            span,
        })?;
        self.console_intrinsics.push(spec);
        Ok(index)
    }

    pub fn console_intrinsic(&self, index: u16) -> &crate::vm::console_intrinsic::ExecutableIntrinsicSpec {
        &self.console_intrinsics[index as usize]
    }

    pub fn add_enum_spec(&mut self, spec: Arc<EnumLoweringSpec>, span: SourceRange) -> Result<u16, CompilerError> {
        let index = u16::try_from(self.enum_specs.len()).map_err(|_| CompilerError::ExecutableSemanticPoolOverflow { kind: "EnumSpec", span })?;
        self.enum_specs.push(spec);
        Ok(index)
    }

    pub fn enum_spec(&self, index: u16) -> &EnumLoweringSpec {
        &self.enum_specs[index as usize]
    }

    pub fn add_variant_target(&mut self, variant: &VariantId, span: SourceRange) -> Result<u16, CompilerError> {
        if let Some(&index) = self.variant_target_index.get(variant) {
            return Ok(index);
        }
        let index = u16::try_from(self.variant_targets.len()).map_err(|_| CompilerError::ExecutableSemanticPoolOverflow { kind: "VariantTarget", span })?;
        self.variant_targets.push(variant.clone());
        self.variant_target_index.insert(variant.clone(), index);
        Ok(index)
    }

    pub fn variant_target(&self, index: u16) -> &VariantId {
        &self.variant_targets[index as usize]
    }

    /// Inserts or deduplicates an [`ExecutableRuntimeIntrinsicProof`] by exact
    /// full-field equality (`opt.artifact.artifact-validation-and-parity §29`), returning its `u16` site index.
    pub fn add_runtime_intrinsic_proof(&mut self, proof: ExecutableRuntimeIntrinsicProof, span: SourceRange) -> Result<u16, CompilerError> {
        if let Some(existing) = self.runtime_intrinsic_proofs.iter().position(|row| row == &proof) {
            return u16::try_from(existing).map_err(|_| CompilerError::ExecutableSemanticPoolOverflow {
                kind: "RuntimeIntrinsicProof",
                span,
            });
        }
        let index = u16::try_from(self.runtime_intrinsic_proofs.len()).map_err(|_| CompilerError::ExecutableSemanticPoolOverflow {
            kind: "RuntimeIntrinsicProof",
            span,
        })?;
        self.runtime_intrinsic_proofs.push(proof);
        Ok(index)
    }

    /// Checked cold-proof lookup by runtime-intrinsic site index.
    #[inline]
    pub fn runtime_intrinsic_proof(&self, index: u16) -> Option<&ExecutableRuntimeIntrinsicProof> {
        self.runtime_intrinsic_proofs.get(index as usize)
    }

    pub fn add_data_spec(&mut self, spec: Arc<DataDeclarationLoweringSpec>, span: SourceRange) -> Result<u16, CompilerError> {
        let index = u16::try_from(self.data_specs.len()).map_err(|_| CompilerError::ExecutableSemanticPoolOverflow { kind: "DataSpec", span })?;
        self.data_specs.push(spec);
        Ok(index)
    }

    pub fn data_spec(&self, index: u16) -> &DataDeclarationLoweringSpec {
        &self.data_specs[index as usize]
    }

    pub fn add_data_target(&mut self, constructor: &DataConstructorId, span: SourceRange) -> Result<u16, CompilerError> {
        if let Some(&index) = self.data_target_index.get(constructor) {
            return Ok(index);
        }
        let index = u16::try_from(self.data_targets.len()).map_err(|_| CompilerError::ExecutableSemanticPoolOverflow { kind: "DataTarget", span })?;
        self.data_targets.push(constructor.clone());
        self.data_target_index.insert(constructor.clone(), index);
        Ok(index)
    }

    pub fn data_target(&self, index: u16) -> &DataConstructorId {
        &self.data_targets[index as usize]
    }

    pub fn add_data_construction(&mut self, construction: Arc<DataConstructionLoweringSpec>, span: SourceRange) -> Result<u16, CompilerError> {
        let index = u16::try_from(self.data_constructions.len()).map_err(|_| CompilerError::ExecutableSemanticPoolOverflow {
            kind: "DataConstruction",
            span,
        })?;
        self.data_constructions.push(construction);
        self.data_construction_caches.push(Cell::new(None));
        Ok(index)
    }

    pub fn data_construction(&self, index: u16) -> &DataConstructionLoweringSpec {
        &self.data_constructions[index as usize]
    }

    pub fn data_construction_cache(&self, index: u16) -> &Cell<Option<crate::data::RuntimeDataDescriptorId>> {
        &self.data_construction_caches[index as usize]
    }

    pub fn add_anonymous_product_spec(&mut self, spec: Arc<AnonymousProductConstructionLoweringSpec>, span: SourceRange) -> Result<u16, CompilerError> {
        let index = u16::try_from(self.anonymous_product_specs.len()).map_err(|_| CompilerError::ExecutableSemanticPoolOverflow {
            kind: "AnonymousProductSpec",
            span,
        })?;
        self.anonymous_product_specs.push(spec);
        Ok(index)
    }

    pub fn anonymous_product_spec(&self, index: u16) -> &AnonymousProductConstructionLoweringSpec {
        &self.anonymous_product_specs[index as usize]
    }

    pub fn add_call_environment_recipe(&mut self, recipe: Arc<RuntimeCallEnvironmentRecipe>, span: SourceRange) -> Result<u16, CompilerError> {
        let index = u16::try_from(self.call_environment_recipes.len()).map_err(|_| CompilerError::ExecutableSemanticPoolOverflow {
            kind: "CallEnvironmentRecipe",
            span,
        })?;
        self.call_environment_recipes.push(recipe);
        Ok(index)
    }

    pub fn call_environment_recipe(&self, index: u16) -> &RuntimeCallEnvironmentRecipe {
        &self.call_environment_recipes[index as usize]
    }

    /// Appends a runtime `InvokeConditional` descriptor and returns its
    /// side-table index, as carried by `Bytecode::InvokeConditional`.
    pub fn add_conditional_invocation(&mut self, invocation: ExecutableConditionalInvocation, span: SourceRange) -> Result<u32, CompilerError> {
        let index = u32::try_from(self.conditional_invocations.len()).map_err(|_| CompilerError::ExecutableSemanticPoolOverflow {
            kind: "ConditionalInvocation",
            span,
        })?;
        self.conditional_invocations.push(invocation);
        Ok(index)
    }

    /// Looks up a conditional descriptor; `None` means the index is outside
    /// this pool and the instruction stream is malformed.
    pub fn conditional_invocation(&self, index: u32) -> Option<&ExecutableConditionalInvocation> {
        usize::try_from(index).ok().and_then(|index| self.conditional_invocations.get(index))
    }

    pub fn add_associated_target(&mut self, target: ExecutableInvocationTarget, span: SourceRange) -> Result<u16, CompilerError> {
        let index = u16::try_from(self.associated_targets.len()).map_err(|_| CompilerError::ExecutableSemanticPoolOverflow {
            kind: "AssociatedTarget",
            span,
        })?;
        self.associated_targets.push(target);
        self.associated_target_caches.push(Cell::new(None));
        Ok(index)
    }

    pub fn associated_target(&self, index: u16) -> &ExecutableInvocationTarget {
        &self.associated_targets[index as usize]
    }

    pub fn add_family_descriptor(&mut self, descriptor: Arc<ExecutableFamilyDescriptor>, span: SourceRange) -> Result<u16, CompilerError> {
        let index = u16::try_from(self.family_descriptors.len()).map_err(|_| CompilerError::ExecutableSemanticPoolOverflow {
            kind: "FamilyDescriptor",
            span,
        })?;
        self.family_descriptors.push(descriptor);
        Ok(index)
    }

    pub fn family_descriptor(&self, index: u16) -> &Arc<ExecutableFamilyDescriptor> {
        &self.family_descriptors[index as usize]
    }

    pub fn add_conditional_family_descriptor(&mut self, descriptor: ConditionalFamilyDescriptor, span: SourceRange) -> Result<u16, CompilerError> {
        let index = u16::try_from(self.conditional_family_descriptors.len()).map_err(|_| CompilerError::ExecutableSemanticPoolOverflow {
            kind: "ConditionalFamilyDescriptor",
            span,
        })?;
        self.conditional_family_descriptors.push(descriptor);
        Ok(index)
    }

    pub fn conditional_family_descriptor(&self, index: u16) -> &ConditionalFamilyDescriptor {
        &self.conditional_family_descriptors[index as usize]
    }

    pub fn add_acquired_family_descriptor(&mut self, descriptor: AcquiredFamilyDescriptor, span: SourceRange) -> Result<u16, CompilerError> {
        let index = u16::try_from(self.acquired_family_descriptors.len()).map_err(|_| CompilerError::ExecutableSemanticPoolOverflow {
            kind: "AcquiredFamilyDescriptor",
            span,
        })?;
        self.acquired_family_descriptors.push(descriptor);
        Ok(index)
    }

    pub fn add_family_operation(&mut self, operation: FamilyOperationShape, span: SourceRange) -> Result<u16, CompilerError> {
        let index = u16::try_from(self.family_operations.len()).map_err(|_| CompilerError::ExecutableSemanticPoolOverflow { kind: "FamilyOperation", span })?;
        self.family_operations.push(operation);
        Ok(index)
    }

    pub fn family_operation(&self, index: u16) -> &FamilyOperationShape {
        &self.family_operations[index as usize]
    }

    pub fn add_family_candidate_set(&mut self, candidates: ExecutableFamilyCandidateSet, span: SourceRange) -> Result<u16, CompilerError> {
        let index = u16::try_from(self.family_candidate_sets.len()).map_err(|_| CompilerError::ExecutableSemanticPoolOverflow {
            kind: "FamilyCandidateSet",
            span,
        })?;
        self.family_candidate_sets.push(candidates);
        Ok(index)
    }

    pub fn family_candidate_set(&self, index: u16) -> &ExecutableFamilyCandidateSet {
        &self.family_candidate_sets[index as usize]
    }

    pub fn add_trait_invocation(&mut self, spec: TraitInvocationSpec, span: SourceRange) -> Result<u16, CompilerError> {
        let index = u16::try_from(self.trait_invocations.len()).map_err(|_| CompilerError::ExecutableSemanticPoolOverflow { kind: "TraitInvocation", span })?;
        let runtime = ExecutableTraitInvocationSpec::from_semantic(&spec);
        self.trait_invocations.push(spec);
        self.runtime_trait_invocations.push(runtime);
        debug_assert_eq!(self.trait_invocations.len(), self.runtime_trait_invocations.len());
        Ok(index)
    }

    pub fn trait_invocation(&self, index: u16) -> &ExecutableTraitInvocationSpec {
        &self.runtime_trait_invocations[index as usize]
    }

    pub fn add_interception_handler(&mut self, spec: InterceptionHandlerInvocationSpec, span: SourceRange) -> Result<u16, CompilerError> {
        let index = u16::try_from(self.interception_handlers.len()).map_err(|_| CompilerError::ExecutableSemanticPoolOverflow {
            kind: "InterceptionHandler",
            span,
        })?;
        self.interception_handlers.push(ExecutableInterceptionHandlerSpec::from_semantic(&spec));
        Ok(index)
    }

    pub fn interception_handler(&self, index: u16) -> &ExecutableInterceptionHandlerSpec {
        &self.interception_handlers[index as usize]
    }

    pub fn add_trait_requirement_invocation(&mut self, spec: TraitRequirementInvocationSpec, span: SourceRange) -> Result<u16, CompilerError> {
        let index = u16::try_from(self.trait_requirement_invocations.len()).map_err(|_| CompilerError::ExecutableSemanticPoolOverflow {
            kind: "TraitRequirementInvocation",
            span,
        })?;
        self.trait_requirement_invocations.push(spec);
        Ok(index)
    }

    pub fn trait_requirement_invocation(&self, index: u16) -> &TraitRequirementInvocationSpec {
        &self.trait_requirement_invocations[index as usize]
    }

    pub fn add_existential_requirement_invocation(&mut self, spec: ExistentialRequirementInvocationSpec, span: SourceRange) -> Result<u16, CompilerError> {
        let index = u16::try_from(self.existential_requirement_invocations.len()).map_err(|_| CompilerError::ExecutableSemanticPoolOverflow {
            kind: "ExistentialRequirementInvocation",
            span,
        })?;
        self.existential_requirement_invocations.push(spec);
        Ok(index)
    }

    pub fn existential_requirement_invocation(&self, index: u16) -> &ExistentialRequirementInvocationSpec {
        &self.existential_requirement_invocations[index as usize]
    }

    pub fn add_existential_pack(&mut self, spec: ExistentialPackSpec, span: SourceRange) -> Result<u16, CompilerError> {
        let index = u16::try_from(self.existential_packs.len()).map_err(|_| CompilerError::ExecutableSemanticPoolOverflow { kind: "ExistentialPack", span })?;
        self.existential_packs.push(spec);
        Ok(index)
    }

    pub fn existential_pack(&self, index: u16) -> &ExistentialPackSpec {
        &self.existential_packs[index as usize]
    }

    pub fn add_checked_existential_pack(
        &mut self,
        spec: crate::modules::semantic_lowering::CheckedExistentialPackSpec,
        span: SourceRange,
    ) -> Result<u16, CompilerError> {
        let index = u16::try_from(self.checked_existential_packs.len()).map_err(|_| CompilerError::ExecutableSemanticPoolOverflow {
            kind: "CheckedExistentialPack",
            span,
        })?;
        self.checked_existential_packs.push(spec);
        Ok(index)
    }

    pub fn checked_existential_pack(&self, index: u16) -> &crate::modules::semantic_lowering::CheckedExistentialPackSpec {
        &self.checked_existential_packs[index as usize]
    }

    pub fn add_type_parameter_class_receiver(&mut self, parameter: StableTypeParameterRef, span: SourceRange) -> Result<u16, CompilerError> {
        let index = u16::try_from(self.type_parameter_class_receivers.len()).map_err(|_| CompilerError::ExecutableSemanticPoolOverflow {
            kind: "TypeParameterClassReceiver",
            span,
        })?;
        self.type_parameter_class_receivers.push(parameter);
        Ok(index)
    }

    pub fn type_parameter_class_receiver(&self, index: u16) -> &StableTypeParameterRef {
        &self.type_parameter_class_receivers[index as usize]
    }

    pub fn add_exact_value_type(&mut self, recipe: RuntimeTypeRecipe, span: SourceRange) -> Result<u16, CompilerError> {
        let index = u16::try_from(self.exact_value_types.len()).map_err(|_| CompilerError::ExecutableSemanticPoolOverflow { kind: "ExactValueType", span })?;
        self.exact_value_types.push(recipe);
        Ok(index)
    }
}

/// One monomorphic inline-cache slot, owned by a single `Bytecode::Invoke` site.
#[derive(Debug, Clone, Copy)]
pub struct InlineCache {
    /// Receiver class the cached resolution was recorded for.
    pub class: ClassId,
    /// The resolved `MethodObject` handle.
    pub method: crate::heap::ObjRef,
    /// `VM.world_version` at record time; a mismatch means a method was
    /// (re)defined somewhere since, and the entry must be discarded.
    pub version: u64,
}

/// One global-resolution cache slot, owned by a single `Bytecode::GetGlobal` or
/// `Bytecode::SetGlobal` site.
///
/// Resolving a global name is otherwise a SipHash probe of
/// [`ModuleObject::name_to_slot`](crate::heap::ModuleObject) on *every* access,
/// plus a second probe of the core module when the name is not local (perf-log
/// F12: ~13% of `bare_send` ticks; `for`'s inner loop pays four probes per
/// iteration). This records where the name landed so repeat accesses index
/// straight into [`ModuleObject::globals`](crate::heap::ModuleObject).
#[derive(Debug, Clone, Copy)]
pub struct GlobalCache {
    /// Module the name actually resolved in — the accessing closure's own module,
    /// or the core module when it resolved through the fallback.
    pub module: crate::heap::ObjRef,
    /// Slot index within that module's `globals`.
    pub slot: usize,
    /// `globals_version` **of the accessing closure's module** (not of
    /// [`Self::module`]) at record time. A mismatch means that module declared a
    /// new name since, which may shadow this resolution, so the entry is dropped.
    pub version: u64,
}

/// Sentinel in [`Chunk::cache_site_for_ip`] indicating no invoke/global cache slot.
pub const NO_CACHE_SITE: u32 = u32::MAX;

/// Pre-classified Family gateway shape for a prepared invoke site (`RTO-002D`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PreparedFamilyGateway {
    CallMethod,
    Getter,
    SubscriptGet,
    SubscriptSet,
}

/// Immutable selector/layout shape precomputed once at compile/materialization (`RTO-002B`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PreparedInvocationShape {
    pub selector: Symbol,
    pub base: Symbol,
    pub kind: crate::method::SignatureKind,
    pub layout: crate::method::InvocationLayout,
    pub family_gateway: Option<PreparedFamilyGateway>,
}

/// Sparse metadata and inline-cache slot owned by one executable invoke site.
#[derive(Debug, Clone)]
pub struct ExecutableInvokeSite {
    /// Instruction index holding the site's source span and `send_sites` row
    /// (differs from the dispatch `ip` after superinstruction fusion, where
    /// the fused `InvokeLocal`/`InvokeConst` sits at `p` and the dead `Invoke`
    /// remains at `p + 1`).
    pub span_ip: u32,
    pub shape: Option<PreparedInvocationShape>,
    pub boundary: Option<ExecutableSendSite>,
    pub call_environment: Option<u16>,
    pub cache: Cell<Option<InlineCache>>,
}

/// Conservative post-emission control-flow index for a [`Chunk`] (`opt.bytecode.cfg-transform-safety`).
///
/// Post-emission transformations that physically skip or fuse logical
/// instructions must consult [`Self::is_independent_entry`] before treating an
/// instruction as an unreachable interior. Transformations preserve instruction
/// indices (no relayout): skipped instructions remain at their original IP and
/// IP-indexed metadata either stays attached or is explicitly migrated to the
/// fused head.
#[derive(Debug, Clone, Default)]
pub(crate) struct ChunkControlFlowIndex {
    branch_targets: HashSet<usize>,
}

impl ChunkControlFlowIndex {
    /// Returns `true` when any relative branch in the chunk can independently
    /// transfer control to `ip`.
    #[inline]
    pub(crate) fn is_independent_entry(&self, ip: usize) -> bool {
        self.branch_targets.contains(&ip)
    }
}

/// A chunk of compiled bytecode and its associated constant values.
#[derive(Debug, Clone)]
pub struct Chunk {
    pub code: Vec<Bytecode>,
    pub constants: Vec<Value>,
    pub spans: Vec<SourceRange>,
    /// Index into [`ModuleObject::sources`](crate::heap::ModuleObject) of the
    /// source text [`Self::spans`] point into.
    ///
    /// A module accumulates one source entry per compiled unit — one per REPL
    /// cell — so a span baked into *this* chunk must be rendered against the
    /// text that chunk was compiled from, not against whatever the module was
    /// most recently fed (U-REPL §D2, precondition 6). Debug data: read only on
    /// the error path, never in the interpreter loop.
    ///
    /// Stamped by the compiler when it finalizes a [`Callable`](crate::callable::Callable);
    /// a hand-built [`Chunk`] keeps the default `0`.
    pub source_id: u32,
    /// Parallel to `code` (4 bytes/instruction instead of 48):
    /// - For invoke opcodes -> index into [`Self::invoke_sites`]
    /// - For global opcodes -> index into [`Self::global_caches`]
    /// - Otherwise -> [`NO_CACHE_SITE`]
    pub cache_site_for_ip: Vec<u32>,
    /// Sparse invoke site pool.
    pub invoke_sites: Vec<ExecutableInvokeSite>,
    /// Sparse global-resolution cache pool.
    pub global_caches: Vec<Cell<Option<GlobalCache>>>,
    /// Variant construction specs keyed by instruction index (`ip`).
    pub variant_constructions: HashMap<usize, Arc<VariantConstructionLoweringSpec>>,
    /// Specialization caches keyed by instruction index (`ip`).
    pub variant_construction_caches: HashMap<usize, Cell<Option<crate::adt::RuntimeSumSpecializationId>>>,
    /// Call-environment recipe pool indices keyed by instruction index (`ip`) for
    /// resolved associated invocations and constructor super-sends.
    pub resolved_call_environments: HashMap<usize, u16>,
    /// Explicit boundary metadata keyed by the instruction index (`ip`) of a send.
    pub send_sites: HashMap<usize, ExecutableSendSite>,
    /// Owner-bearing case-trait site rows keyed by the exact invocation instruction.
    pub case_trait_sites: HashMap<usize, CaseTraitSite>,
    /// Owner-bearing case provenance rows keyed by the exact producer instruction.
    pub case_provenance_anchors: HashMap<usize, CaseProvenanceAnchor>,
    /// Live opened-case context keyed by the exact checked-call invocation instruction.
    pub case_checked_call_contexts: HashMap<usize, CaseCheckedCallContext>,
    /// Verified portable rows retained by artifact materialization for recapture.
    /// Fresh compiler chunks leave these empty and use the native identity maps above.
    pub portable_case_trait_sites: Vec<PortableCaseTraitSiteV1>,
    pub portable_case_provenance_anchors: Vec<PortableCaseProvenanceAnchorV1>,
    /// Portable prototype owner for retained rows; kept distinct from native `CallableId`.
    pub portable_case_metadata_owner: Option<StableCallableRef>,
    /// Checked lexical owner for capture. Installation is proven separately.
    pub(crate) tuple_projection_owner: Option<Arc<StableCallableRef>>,
    /// Source-only semantic owner for direct scalar candidate-bearing bodies.
    /// Capture stabilizes this identity in the active artifact owner catalog.
    pub(crate) scalar_argument_owner: Option<telos_semantic::identity::CallableId>,
    pub(crate) tuple_lexical_block: bool,
    /// Set when `send_sites` is authoritative for every send in this chunk:
    /// the chunk was materialized from an executable schema 10 artifact,
    /// which persists proven and checked rows. A send without a row is then
    /// [`ExecutableSendSite::Unrecorded`]. Source-lowered chunks and Universe
    /// prototypes (which carry no rows) leave it unset, so a missing row
    /// keeps meaning a proven site there.
    pub send_sites_recorded: bool,
    /// Generated-proxy creation evidence keyed by the instruction index (`ip`)
    /// of the creating send. Read by the creation native from its caller frame.
    pub proxy_creation_sites: HashMap<usize, Arc<ExecutableProxyCreationSpec>>,
    /// Family restriction evidence keyed by the exact restriction send.
    pub family_restriction_sites: HashMap<usize, Arc<ExecutableFamilyRestrictionSpec>>,
    /// Certified structural surface type-test specs indexed by `Bytecode::TypeTestSurface::index`.
    pub type_test_surfaces: Vec<Arc<crate::typing::membership::SurfaceTestSpec>>,
    /// Typed pool of executable semantic specifications.
    pub executable_semantics: ExecutableSemanticPool,
    /// Parallel compact resolved runtime-intrinsic table materialized once from
    /// `executable_semantics.runtime_intrinsic_proofs` (`RIF-D011`).
    pub resolved_runtime_intrinsics: Vec<crate::vm::runtime_intrinsic::ResolvedRuntimeIntrinsic>,
    /// Runtime-only opt.bytecode.runtime-input-quickening/opt.bytecode.predicate-branch-fusion execution plans. These are derived after
    /// artifact admission from validated logical bytecode and are never serialized.
    pub(crate) intrinsic_transform_plans: Vec<crate::vm::runtime_intrinsic::IntrinsicTransformCandidate>,
    /// Per-IP index into `intrinsic_transform_plans`; `u32::MAX` means no plan.
    /// Kept empty for chunks with no transformable RIF sequence.
    pub(crate) intrinsic_transform_for_ip: Vec<u32>,
    /// One-time activation checks authorizing zero-guard opt.proof.guaranteed-representation-proofs execution for
    /// immutable entry-local producers in this chunk.
    pub(crate) runtime_intrinsic_entry_guards: Vec<crate::vm::runtime_intrinsic::RuntimeIntrinsicEntryGuard>,
    /// Per instruction physical shape authorized by the corresponding entry
    /// guard. `None` means the site must keep its defensive representation check.
    pub(crate) runtime_intrinsic_unchecked_shape_for_ip: Vec<Option<telos_common::runtime_intrinsic::RuntimeIntrinsicFastShape>>,
}

impl Default for Chunk {
    fn default() -> Self {
        Self::new()
    }
}

impl Chunk {
    /// Returns the number of materialized opt.proof.guaranteed-representation-proofs checked-entry guards.
    #[doc(hidden)]
    pub fn runtime_intrinsic_entry_guard_count(&self) -> usize {
        self.runtime_intrinsic_entry_guards.len()
    }

    /// Returns the number of instruction sites authorized for unchecked opt.proof.guaranteed-representation-proofs extraction.
    #[doc(hidden)]
    pub fn runtime_intrinsic_unchecked_site_count(&self) -> usize {
        self.runtime_intrinsic_unchecked_shape_for_ip.iter().filter(|shape| shape.is_some()).count()
    }

    /// Constructs a new, empty chunk.
    pub fn new() -> Self {
        Self {
            code: Vec::new(),
            constants: Vec::new(),
            spans: Vec::new(),
            source_id: 0,
            cache_site_for_ip: Vec::new(),
            invoke_sites: Vec::new(),
            global_caches: Vec::new(),
            variant_constructions: HashMap::new(),
            variant_construction_caches: HashMap::new(),
            resolved_call_environments: HashMap::new(),
            send_sites: HashMap::new(),
            case_trait_sites: HashMap::new(),
            case_provenance_anchors: HashMap::new(),
            case_checked_call_contexts: HashMap::new(),
            portable_case_trait_sites: Vec::new(),
            portable_case_provenance_anchors: Vec::new(),
            portable_case_metadata_owner: None,
            tuple_projection_owner: None,
            scalar_argument_owner: None,
            tuple_lexical_block: false,
            send_sites_recorded: false,
            proxy_creation_sites: HashMap::new(),
            family_restriction_sites: HashMap::new(),
            type_test_surfaces: Vec::new(),
            executable_semantics: ExecutableSemanticPool::new(),
            resolved_runtime_intrinsics: Vec::new(),
            intrinsic_transform_plans: Vec::new(),
            intrinsic_transform_for_ip: Vec::new(),
            runtime_intrinsic_entry_guards: Vec::new(),
            runtime_intrinsic_unchecked_shape_for_ip: Vec::new(),
        }
    }

    /// Materializes every cold proof in `executable_semantics.runtime_intrinsic_proofs`
    /// into the parallel hot [`Self::resolved_runtime_intrinsics`] table.
    pub(crate) fn materialize_runtime_intrinsics(&mut self) -> Result<(), crate::error::RuntimeError> {
        let proofs = &self.executable_semantics.runtime_intrinsic_proofs;
        let mut resolved = Vec::with_capacity(proofs.len());
        for proof in proofs {
            resolved.push(crate::vm::runtime_intrinsic::resolve_runtime_intrinsic(proof)?);
        }
        self.resolved_runtime_intrinsics = resolved;
        self.materialize_intrinsic_transform_plans()?;
        Ok(())
    }

    /// Checked hot lookup of a materialized runtime-intrinsic site.
    #[inline]
    pub(crate) fn resolved_runtime_intrinsic(&self, site: u16) -> Option<crate::vm::runtime_intrinsic::ResolvedRuntimeIntrinsic> {
        self.resolved_runtime_intrinsics.get(site as usize).copied()
    }

    pub fn add_type_test_surface(&mut self, spec: Arc<crate::typing::membership::SurfaceTestSpec>) -> Option<u16> {
        let index = u16::try_from(self.type_test_surfaces.len()).ok()?;
        self.type_test_surfaces.push(spec);
        Some(index)
    }

    pub fn register_resolved_call_environment_at(&mut self, ip: usize, recipe_index: u16) {
        self.resolved_call_environments.insert(ip, recipe_index);
    }

    pub fn resolved_call_environment_at(&self, ip: usize) -> Option<&RuntimeCallEnvironmentRecipe> {
        self.resolved_call_environments
            .get(&ip)
            .map(|&index| self.executable_semantics.call_environment_recipe(index))
    }

    /// Attaches explicit boundary metadata for the send at `ip`.
    pub fn register_send_site_at(&mut self, ip: usize, site: ExecutableSendSite) {
        self.send_sites.insert(ip, site);
    }

    /// Explicit boundary metadata for the send at `ip`, if published.
    pub fn send_site_at(&self, ip: usize) -> Option<&ExecutableSendSite> {
        self.send_sites.get(&ip)
    }

    /// Attaches exact semantic authority to a case-trait invocation instruction.
    pub fn register_case_trait_site_at(&mut self, ip: usize, site: CaseTraitSite) -> Result<(), CompilerError> {
        if self.case_trait_sites.contains_key(&ip) {
            return Err(CompilerError::Message(format!("duplicate case-trait site metadata at instruction {ip}")));
        }
        if !matches!(self.code.get(ip), Some(Bytecode::InvokeCaseTraitRequirement { .. })) {
            return Err(CompilerError::Message(format!(
                "case-trait site metadata does not target a case-trait instruction at {ip}"
            )));
        }
        self.case_trait_sites.insert(ip, site);
        Ok(())
    }

    /// Attaches exact semantic producer authority to the instruction that emits it.
    pub fn register_case_provenance_anchor_at(&mut self, ip: usize, anchor: CaseProvenanceAnchor) -> Result<(), CompilerError> {
        if self.case_provenance_anchors.contains_key(&ip) {
            return Err(CompilerError::Message(format!("duplicate case provenance anchor at instruction {ip}")));
        }
        let expected_opcode = match &anchor.kind {
            CaseProvenanceAnchorKind::VariantTest { .. } => matches!(self.code.get(ip), Some(Bytecode::IsVariant(_))),
            CaseProvenanceAnchorKind::Payload { .. } => matches!(self.code.get(ip), Some(Bytecode::GetVariantPayload(_))),
            CaseProvenanceAnchorKind::BindingRead { .. } => matches!(self.code.get(ip), Some(Bytecode::GetLocal(_))),
            CaseProvenanceAnchorKind::BindingInitialization { .. } => match (self.code.get(ip), ip.checked_sub(1).and_then(|prior| self.code.get(prior))) {
                (Some(Bytecode::SetLocal(destination)), Some(Bytecode::ReserveScratchLocal(reserved))) => destination == reserved,
                _ => false,
            },
            CaseProvenanceAnchorKind::CheckedCall { .. } => {
                matches!(
                    self.code.get(ip),
                    Some(Bytecode::Invoke(..) | Bytecode::InvokeSpecialized(..) | Bytecode::InvokeResolvedAssociated { .. })
                )
            }
        };
        if !expected_opcode {
            return Err(CompilerError::Message(format!(
                "case provenance anchor does not match its producer instruction at {ip}"
            )));
        }
        if let CaseProvenanceAnchorKind::CheckedCall { case_local, variant, .. } = anchor.kind {
            self.register_case_checked_call_context_at(ip, CaseCheckedCallContext { case_local, variant })?;
        }
        self.case_provenance_anchors.insert(ip, anchor);
        Ok(())
    }

    /// Attaches exact opened-case context to a checked case-call invocation.
    pub fn register_case_checked_call_context_at(&mut self, ip: usize, context: CaseCheckedCallContext) -> Result<(), CompilerError> {
        if self.case_checked_call_contexts.contains_key(&ip) {
            return Err(CompilerError::Message(format!("duplicate checked case-call context at instruction {ip}")));
        }
        if !matches!(
            self.code.get(ip),
            Some(Bytecode::Invoke(..) | Bytecode::InvokeSpecialized(..) | Bytecode::InvokeResolvedAssociated { .. })
        ) {
            return Err(CompilerError::Message(format!(
                "checked case-call context does not target an invocation instruction at {ip}"
            )));
        }
        self.case_checked_call_contexts.insert(ip, context);
        Ok(())
    }

    /// Live opened-case context for a checked case-call invocation, if any.
    #[inline]
    pub fn case_checked_call_context_at(&self, ip: usize) -> Option<CaseCheckedCallContext> {
        if self.case_checked_call_contexts.is_empty() {
            return None;
        }
        self.case_checked_call_contexts.get(&ip).copied()
    }

    /// Boundary metadata the VM dispatches the send at `ip` with. A missing
    /// row is [`ExecutableSendSite::Unrecorded`] when this chunk's rows are
    /// authoritative, and `None` (a proven site) otherwise.
    pub fn dispatch_send_site_at(&self, ip: usize) -> Option<ExecutableSendSite> {
        match self.send_sites.get(&ip) {
            Some(site) => Some(site.clone()),
            None if self.send_sites_recorded => Some(ExecutableSendSite::Unrecorded),
            None => None,
        }
    }

    /// Attaches generated-proxy creation evidence to the send at `ip`.
    pub fn register_proxy_creation_site_at(&mut self, ip: usize, spec: Arc<ExecutableProxyCreationSpec>) {
        self.proxy_creation_sites.insert(ip, spec);
    }

    /// The generated-proxy creation evidence of the send at `ip`, if any.
    pub fn proxy_creation_site_at(&self, ip: usize) -> Option<&Arc<ExecutableProxyCreationSpec>> {
        self.proxy_creation_sites.get(&ip)
    }

    pub fn register_family_restriction_site_at(&mut self, ip: usize, spec: Arc<ExecutableFamilyRestrictionSpec>) {
        self.family_restriction_sites.insert(ip, spec);
    }

    pub fn family_restriction_site_at(&self, ip: usize) -> Option<&Arc<ExecutableFamilyRestrictionSpec>> {
        self.family_restriction_sites.get(&ip)
    }

    pub fn register_variant_construction_at(&mut self, ip: usize, construction: Arc<VariantConstructionLoweringSpec>) {
        self.variant_constructions.insert(ip, construction);
        self.variant_construction_caches.insert(ip, Cell::new(None));
    }

    pub fn variant_construction_at(&self, ip: usize) -> Option<&VariantConstructionLoweringSpec> {
        self.variant_constructions.get(&ip).map(|c| c.as_ref())
    }

    pub fn variant_construction_cache_at(&self, ip: usize) -> Option<&Cell<Option<crate::adt::RuntimeSumSpecializationId>>> {
        self.variant_construction_caches.get(&ip)
    }

    /// Clears all instructions, spans, and sparse cache pools (used when rebuilding synthetic thunks).
    pub fn clear_code(&mut self) {
        self.code.clear();
        self.spans.clear();
        self.cache_site_for_ip.clear();
        self.invoke_sites.clear();
        self.global_caches.clear();
    }

    /// Returns the sparse invoke site for `ip`, if `ip` is an invoke site.
    #[inline]
    pub fn invoke_site(&self, ip: usize) -> Option<&ExecutableInvokeSite> {
        let idx = *self.cache_site_for_ip.get(ip)?;
        if idx == NO_CACHE_SITE { None } else { self.invoke_sites.get(idx as usize) }
    }

    /// Returns the sparse global-resolution cache slot for `ip`, if `ip` is a global site.
    #[inline]
    pub fn global_cache(&self, ip: usize) -> Option<&Cell<Option<GlobalCache>>> {
        let idx = *self.cache_site_for_ip.get(ip)?;
        if idx == NO_CACHE_SITE { None } else { self.global_caches.get(idx as usize) }
    }

    /// Appends an instruction, keeping `cache_site_for_ip.len() == code.len()`.
    pub fn add_instruction(&mut self, opcode: Bytecode, range: SourceRange) {
        let ip = self.code.len();
        let prev_is_fused_invoke = ip > 0 && matches!(self.code[ip - 1], Bytecode::InvokeLocal(..) | Bytecode::InvokeConst(..));
        let site_index = if prev_is_fused_invoke && matches!(opcode, Bytecode::Invoke(..)) {
            // Materializing an already-fused `(InvokeLocal|InvokeConst, dead Invoke)` pair:
            // keep one site at `ip - 1` and point its `span_ip` at `ip`.
            let prev_site = self.cache_site_for_ip[ip - 1];
            if prev_site != NO_CACHE_SITE
                && let Some(site) = self.invoke_sites.get_mut(prev_site as usize)
            {
                site.span_ip = ip as u32;
            }
            NO_CACHE_SITE
        } else {
            match opcode {
                Bytecode::Invoke(..)
                | Bytecode::InvokeSpecialized(..)
                | Bytecode::InvokeCompilerInternal(..)
                | Bytecode::InvokeLocal(..)
                | Bytecode::InvokeConst(..) => {
                    let idx = u32::try_from(self.invoke_sites.len()).expect("invoke site pool overflow");
                    self.invoke_sites.push(ExecutableInvokeSite {
                        span_ip: ip as u32,
                        shape: None,
                        boundary: None,
                        call_environment: None,
                        cache: Cell::new(None),
                    });
                    idx
                }
                Bytecode::GetGlobal(_) | Bytecode::GetGlobalChecked(_) | Bytecode::SetGlobal(_) => {
                    let idx = u32::try_from(self.global_caches.len()).expect("global cache pool overflow");
                    self.global_caches.push(Cell::new(None));
                    idx
                }
                _ => NO_CACHE_SITE,
            }
        };
        self.code.push(opcode);
        self.spans.push(range);
        self.cache_site_for_ip.push(site_index);
    }

    /// Appends a constant after proving its bytecode index is representable.
    pub fn add_constant(&mut self, value: Value, span: SourceRange) -> Result<u16, CompilerError> {
        let index = u16::try_from(self.constants.len()).map_err(|_| CompilerError::ExecutableOperandOverflow {
            kind: "constant index",
            found: self.constants.len(),
            limit: u16::MAX as usize,
            span,
        })?;
        self.constants.push(value);
        Ok(index)
    }

    /// Populates immutable [`PreparedInvocationShape`], boundary metadata, and
    /// call-environment index for every invoke site in this chunk (`RTO-002B/C`).
    ///
    /// Called once after superinstruction fusion during source compilation and
    /// once at the end of artifact materialization. Fails closed on malformed
    /// selector constants or physical-arity mismatches.
    pub fn prepare_invoke_sites(&mut self, interner: &mut crate::interner::Interner) -> Result<(), crate::error::RuntimeError> {
        for ip in 0..self.code.len() {
            let site_idx = self.cache_site_for_ip[ip];
            if site_idx == NO_CACHE_SITE {
                continue;
            }
            let (arity, selector_idx, call_environment) = match self.code[ip] {
                Bytecode::Invoke(arity, selector_idx)
                | Bytecode::InvokeCompilerInternal(arity, selector_idx)
                | Bytecode::InvokeLocal(_, arity, selector_idx)
                | Bytecode::InvokeConst(_, arity, selector_idx) => (arity, selector_idx, None),
                Bytecode::InvokeSpecialized(arity, selector_idx, recipe_idx) => (arity, selector_idx, Some(recipe_idx)),
                _ => continue,
            };
            let selector_sym = self
                .constants
                .get(selector_idx as usize)
                .and_then(|v| v.symbol_value())
                .ok_or_else(|| crate::error::RuntimeError::Internal(format!("invoke site {ip} has invalid selector constant {selector_idx}")))?;
            let selector_text = interner.lookup(selector_sym).to_owned();
            let (base_name, slots, kind) = crate::method::decode_selector(&selector_text);
            let structural_positionals = slots.iter().filter(|slot| slot.is_none()).count();
            let labels = slots
                .iter()
                .filter_map(|slot| slot.as_ref())
                .map(|label| interner.intern(label))
                .collect::<Vec<_>>()
                .into_boxed_slice();
            let layout = if matches!(kind, crate::method::SignatureKind::Setter | crate::method::SignatureKind::SubscriptSet(_)) {
                crate::method::InvocationLayout::setter(structural_positionals, labels)
            } else {
                crate::method::InvocationLayout::ordinary(structural_positionals, labels)
            };
            if layout.physical_arity() != arity as usize {
                return Err(crate::error::RuntimeError::Arity {
                    signature: "prepare_invoke_sites",
                    expected: layout.physical_arity(),
                    found: arity as usize,
                });
            }
            let base = interner.intern(&base_name);
            let family_gateway = match (base_name.as_str(), kind, arity) {
                ("call", crate::method::SignatureKind::Method(_), _) => Some(PreparedFamilyGateway::CallMethod),
                ("value", crate::method::SignatureKind::Getter, _) => Some(PreparedFamilyGateway::Getter),
                ("get", crate::method::SignatureKind::Method(_), 0) => Some(PreparedFamilyGateway::Getter),
                (_, crate::method::SignatureKind::SubscriptGet(_), _) => Some(PreparedFamilyGateway::SubscriptGet),
                (_, crate::method::SignatureKind::SubscriptSet(_), _) => Some(PreparedFamilyGateway::SubscriptSet),
                _ => None,
            };
            let span_ip = self.invoke_sites[site_idx as usize].span_ip as usize;
            let boundary = self.dispatch_send_site_at(span_ip);
            let site = &mut self.invoke_sites[site_idx as usize];
            site.shape = Some(PreparedInvocationShape {
                selector: selector_sym,
                base,
                kind,
                layout,
                family_gateway,
            });
            site.boundary = boundary;
            site.call_environment = call_environment;
        }
        Ok(())
    }

    /// Rewrites statically-adjacent `(GetLocal | Constant) -> Invoke` pairs into the
    /// fused [`Bytecode::InvokeLocal`] / [`Bytecode::InvokeConst`], each of which
    /// retires the pair's work in **one** dispatch instead of two (perf-log cut 008).
    ///
    /// Run once per chunk, after compilation, before the [`crate::callable::Callable`]
    /// is frozen.
    ///
    /// # The in-place rewrite, and why there is no re-layout
    ///
    /// The fused opcode replaces the *first* instruction of the pair and the original
    /// `Invoke` is left in place at `p + 1` as dead code, so `code.len()` never
    /// changes. That is what keeps this pass cheap and safe: every jump offset in the
    /// chunk stays correct, and the `ip`-indexed parallel arrays (`spans`, `caches`,
    /// `gcaches`) stay aligned with `code`. The alternative — compacting the array —
    /// would mean rewriting every branch offset and re-indexing three side tables, for
    /// the same number of saved dispatches.
    ///
    /// The dead `Invoke` costs 8 bytes of `code` and is never executed, because
    /// [`Bytecode::InvokeLocal`]/[`Bytecode::InvokeConst`] advance `ip` past it.
    ///
    /// # Why a jump target forbids the fusion
    ///
    /// The rewrite is sound only if `p + 1` is unreachable. If any branch targets the
    /// `Invoke` directly, that entry point must keep finding a real `Invoke` there —
    /// so such a pair is skipped. The fallback is simply the unfused pair, which is
    /// correct, just not fast.
    fn blocks_fusion_for_tuple_site(&self, p: usize) -> bool {
        if self
            .send_sites
            .get(&(p + 1))
            .is_some_and(|site| site.tuple_at_ref().is_some() || site.actual_scalar_candidate().is_some())
            || self
                .send_sites
                .get(&(p + 2))
                .is_some_and(|site| site.tuple_at_ref().is_some_and(|at| at.mandatory))
        {
            return true;
        }
        ((p + 2)..=(p + 4)).any(|q| {
            matches!(self.code.get(q), Some(Bytecode::BuildRange { .. }))
                && self.send_sites.get(&(q + 1)).is_some_and(|site| {
                    site.tuple_at_ref()
                        .is_some_and(|at| at.mandatory && at.operation == crate::primitive::tuple::TupleCheckedOperation::RangeSlice)
                })
        })
    }

    pub fn fuse_superinstructions(&mut self) -> Result<(), CompilerError> {
        let cfg = self.control_flow_index();
        // Validate metadata before changing code so an invalid side-table row
        // cannot leave a partially fused chunk behind.
        for p in 0..self.code.len().saturating_sub(1) {
            if cfg.is_independent_entry(p + 1) || self.blocks_fusion_for_tuple_site(p) {
                continue;
            }
            let Bytecode::Invoke(..) = self.code[p + 1] else { continue };
            if !matches!(self.code[p], Bytecode::GetLocal(_) | Bytecode::Constant(_)) {
                continue;
            }
            if let Some(anchor) = self.case_provenance_anchors.get(&(p + 1)) {
                if !matches!(&anchor.kind, CaseProvenanceAnchorKind::CheckedCall { .. }) {
                    return Err(CompilerError::Message(format!(
                        "unexpected case provenance anchor on a fused Invoke at instruction {}",
                        p + 1
                    )));
                }
                if self.case_provenance_anchors.contains_key(&p) {
                    return Err(CompilerError::Message(format!(
                        "fused CheckedCall anchor collides with case provenance metadata at instruction {p}"
                    )));
                }
            }
        }

        for p in 0..self.code.len().saturating_sub(1) {
            if cfg.is_independent_entry(p + 1) || self.blocks_fusion_for_tuple_site(p) {
                continue;
            }
            let Bytecode::Invoke(arity, selector) = self.code[p + 1] else { continue };
            let fused = match self.code[p] {
                Bytecode::GetLocal(slot) => Bytecode::InvokeLocal(slot, arity, selector),
                Bytecode::Constant(idx) => Bytecode::InvokeConst(idx, arity, selector),
                _ => continue,
            };
            self.code[p] = fused;
            let site_idx = self.cache_site_for_ip[p + 1];
            self.cache_site_for_ip[p] = site_idx;
            self.cache_site_for_ip[p + 1] = NO_CACHE_SITE;

            // A CheckedCall anchor belongs to the call's actual executable
            // instruction. The fused instruction now executes at `p`, while
            // the original Invoke at `p + 1` is unreachable dead code.
            if let Some(anchor) = self.case_provenance_anchors.remove(&(p + 1)) {
                self.case_provenance_anchors.insert(p, anchor);
            }
            if let Some(context) = self.case_checked_call_contexts.remove(&(p + 1)) {
                self.case_checked_call_contexts.insert(p, context);
            }
        }
        Ok(())
    }

    /// Span of the instruction at `ip`, clamped to this chunk's bounds.
    ///
    /// **The spans accessor** (traceback implementation spec §2.2): every consumer —
    /// the stack walk ([`crate::vm::walk`]), disasm, trace events — reads a chunk's
    /// span through this method. Direct `chunk.spans[...]` indexing outside this file
    /// is a review-blockable offense from U-TRACE T1 on: [`Self::spans`] is 2× the
    /// size of [`Self::code`] (`size_of::<SourceRange>() == 16` vs
    /// `size_of::<Bytecode>() == 8`) before counting the sibling `ip`-indexed
    /// `caches`/`gcaches` tables, so a future delta-encoded line
    /// table + binary search changes only this method's body.
    ///
    /// Clamps rather than panics: `ip == 0` (a frame that has not executed any of
    /// its own instructions yet — reachable the moment a depth-limit raise fires on
    /// entry) yields the first span; `ip` past the last instruction (an `ip` that
    /// has already advanced past the chunk's final opcode) yields the last span. An
    /// empty chunk (no instructions at all, reachable only from a hand-built
    /// [`Chunk`]) yields [`telos_common::range::EmptySourceRange`]. Never
    /// underflows, never indexes out of bounds.
    ///
    /// This is the same clamping [`crate::vm::VM::runtime_error`] used to perform
    /// inline via `saturating_sub`/`.get(...).unwrap_or_default()` before U-TRACE T1
    /// centralized it here.
    pub fn span_at(&self, ip: usize) -> SourceRange {
        if self.spans.is_empty() {
            return SourceRange::default();
        }
        self.spans[ip.min(self.spans.len() - 1)]
    }

    /// 1-based source line of `span_at(ip).start`, resolved against `source`.
    ///
    /// `source` must be the text this chunk was compiled from ([`Self::source_id`]
    /// indexes into [`crate::heap::ModuleObject::sources`] to find it) — resolving
    /// against the wrong text silently produces a wrong-but-plausible line number
    /// rather than an error, so callers must not guess.
    pub fn line_at(&self, ip: usize, source: &str) -> u32 {
        let span = self.span_at(ip);
        crate::diagnostics::line_col(source, span.start).0 as u32
    }

    /// Builds the conservative post-emission control-flow index for this chunk
    /// (`opt.bytecode.cfg-transform-safety`).
    pub(crate) fn control_flow_index(&self) -> ChunkControlFlowIndex {
        ChunkControlFlowIndex {
            branch_targets: self.branch_targets(),
        }
    }

    /// Conservative barrier for a RIF candidate. A candidate cannot migrate
    /// semantic/provenance rows; keep the logical instructions intact instead.
    /// Source spans are retained, and actual stepping/safepoint legality is a
    /// separate runtime policy (RTO-008).
    pub(crate) fn has_intrinsic_transform_metadata(&self, ip: usize) -> bool {
        self.cache_site_for_ip.get(ip).is_some_and(|&site| site != NO_CACHE_SITE)
            || self.variant_constructions.contains_key(&ip)
            || self.variant_construction_caches.contains_key(&ip)
            || self.resolved_call_environments.contains_key(&ip)
            || self.send_sites.contains_key(&ip)
            || self.case_trait_sites.contains_key(&ip)
            || self.case_provenance_anchors.contains_key(&ip)
            || self.case_checked_call_contexts.contains_key(&ip)
            || self.proxy_creation_sites.contains_key(&ip)
            || self.family_restriction_sites.contains_key(&ip)
            || self.portable_case_trait_sites.iter().any(|row| row.instruction as usize == ip)
            || self.portable_case_provenance_anchors.iter().any(|row| row.instruction as usize == ip)
    }

    /// Every in-bounds instruction index some relative branch in this chunk can
    /// jump to.
    ///
    /// A branch's offset is applied to the `ip` *already advanced past the branch
    /// itself* (`VM::apply_jump_offset`), so a branch at `b` with offset `o`
    /// targets `b + 1 + o`. Conditional and unconditional relative branches
    /// contribute their target conservatively via
    /// [`Bytecode::relative_branch_offset`]; negative or out-of-range targets are
    /// ignored.
    fn branch_targets(&self) -> HashSet<usize> {
        let code_len = self.code.len();
        self.code
            .iter()
            .enumerate()
            .filter_map(|(b, op)| {
                let offset = op.relative_branch_offset()?;
                let target = i64::try_from(b).ok()?.checked_add(1)?.checked_add(i64::from(offset))?;
                usize::try_from(target).ok().filter(|&ip| ip < code_len)
            })
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use telos_common::range::EmptySourceRange;

    fn chunk_of(code: &[Bytecode]) -> Chunk {
        let mut chunk = Chunk::new();
        for op in code {
            chunk.add_instruction(*op, EmptySourceRange);
        }
        chunk
    }

    fn test_callable() -> CallableId {
        CallableId::new(
            DeclarationId::new(telos_modules::ModuleId::universe_root(), "Host".into()),
            telos_common::selector::Selector::getter("run").unwrap(),
            DispatchSide::Instance,
        )
    }

    /// Negative control: before clamping existed, `chunk.spans[ip]` on an
    /// out-of-range `ip` would panic — this fixture is worthless unless it can
    /// tell a clamped `span_at` from a panicking raw index. Confirmed by
    /// temporarily reverting `span_at` to `self.spans[ip]` and observing the
    /// three tests below turn into panics rather than assertion failures.
    #[test]
    fn span_at_clamps_ip_zero_to_first_span() {
        let mut chunk = Chunk::new();
        chunk.add_instruction(Bytecode::Nil, SourceRange::new(0, 1));
        chunk.add_instruction(Bytecode::Pop, SourceRange::new(1, 2));
        assert_eq!(chunk.span_at(0), SourceRange::new(0, 1));
    }

    #[test]
    fn span_at_clamps_past_end_to_last_span() {
        let mut chunk = Chunk::new();
        chunk.add_instruction(Bytecode::Nil, SourceRange::new(0, 1));
        chunk.add_instruction(Bytecode::Pop, SourceRange::new(1, 2));
        // Two instructions, so valid indices are 0 and 1 — 5 is well past the end.
        assert_eq!(chunk.span_at(5), SourceRange::new(1, 2));
    }

    #[test]
    fn span_at_resolves_a_mid_chunk_ip_exactly() {
        let mut chunk = Chunk::new();
        chunk.add_instruction(Bytecode::Nil, SourceRange::new(0, 1));
        chunk.add_instruction(Bytecode::Pop, SourceRange::new(1, 4));
        chunk.add_instruction(Bytecode::Nil, SourceRange::new(4, 9));
        assert_eq!(chunk.span_at(1), SourceRange::new(1, 4));
    }

    #[test]
    fn span_at_on_an_empty_chunk_never_panics() {
        let chunk = Chunk::new();
        assert_eq!(chunk.span_at(0), SourceRange::default());
        assert_eq!(chunk.span_at(3), SourceRange::default());
    }

    #[test]
    fn line_at_resolves_against_the_supplied_source() {
        let mut chunk = Chunk::new();
        let source = "let x = 1\nlet y = 2\nlet z = 3\n";
        // "let y" starts at byte 10, on line 2.
        chunk.add_instruction(Bytecode::Nil, SourceRange::new(10, 15));
        assert_eq!(chunk.line_at(0, source), 2);
    }

    #[test]
    fn fuses_both_pair_shapes_in_place() {
        let mut chunk = chunk_of(&[Bytecode::GetLocal(3), Bytecode::Invoke(1, 7), Bytecode::Constant(4), Bytecode::Invoke(0, 9)]);
        chunk.fuse_superinstructions().expect("fusion should succeed");

        // The pair's head is rewritten and the `Invoke` stays put as dead code:
        // `code.len()` is unchanged, which is what keeps every jump offset and every
        // `ip`-indexed side table valid without a re-layout.
        assert_eq!(chunk.code.len(), 4);
        assert_eq!(chunk.code[0], Bytecode::InvokeLocal(3, 1, 7));
        assert_eq!(chunk.code[1], Bytecode::Invoke(1, 7));
        assert_eq!(chunk.code[2], Bytecode::InvokeConst(4, 0, 9));
        assert_eq!(chunk.code[3], Bytecode::Invoke(0, 9));
    }

    #[test]
    fn moves_checked_call_anchor_to_the_fused_instruction() {
        let mut chunk = chunk_of(&[Bytecode::GetLocal(2), Bytecode::Invoke(0, 8)]);
        let anchor = CaseProvenanceAnchor {
            callable: test_callable(),
            kind: CaseProvenanceAnchorKind::CheckedCall {
                expression: ExpressionId::new(telos_semantic::identity::BodyId(4), telos_semantic::identity::LocalExpressionId(9)),
                case_local: 1,
                variant: 0,
            },
        };
        chunk.register_case_provenance_anchor_at(1, anchor.clone()).unwrap();

        chunk.fuse_superinstructions().expect("fusion should preserve anchor");

        assert_eq!(chunk.code[0], Bytecode::InvokeLocal(2, 0, 8));
        assert!(!chunk.case_provenance_anchors.contains_key(&1));
        assert_eq!(chunk.case_provenance_anchors.get(&0), Some(&anchor));
    }

    #[test]
    fn binding_initialization_anchor_stays_on_its_reserved_set_local() {
        let producer = ExpressionId::new(telos_semantic::identity::BodyId(4), telos_semantic::identity::LocalExpressionId(9));
        let anchor = CaseProvenanceAnchor {
            callable: test_callable(),
            kind: CaseProvenanceAnchorKind::BindingInitialization {
                binding: BindingId(12),
                producer,
            },
        };
        let mut chunk = chunk_of(&[
            Bytecode::ReserveScratchLocal(2),
            Bytecode::SetLocal(2),
            Bytecode::GetLocal(2),
            Bytecode::Invoke(0, 8),
        ]);
        chunk.register_case_provenance_anchor_at(1, anchor.clone()).unwrap();

        chunk.fuse_superinstructions().expect("fusion should leave initialization placement intact");

        assert_eq!(chunk.code[1], Bytecode::SetLocal(2));
        assert_eq!(chunk.case_provenance_anchors.get(&1), Some(&anchor));
        assert!(!chunk.case_provenance_anchors.contains_key(&2));
    }

    #[test]
    fn binding_initialization_anchor_requires_the_reserved_set_local() {
        let anchor = CaseProvenanceAnchor {
            callable: test_callable(),
            kind: CaseProvenanceAnchorKind::BindingInitialization {
                binding: BindingId(12),
                producer: ExpressionId::new(telos_semantic::identity::BodyId(4), telos_semantic::identity::LocalExpressionId(9)),
            },
        };
        let mut wrong_opcode = chunk_of(&[Bytecode::GetLocal(2)]);
        assert!(wrong_opcode.register_case_provenance_anchor_at(0, anchor.clone()).is_err());

        let mut unreserved_store = chunk_of(&[Bytecode::SetLocal(2)]);
        assert!(unreserved_store.register_case_provenance_anchor_at(0, anchor).is_err());
    }

    #[test]
    fn rejects_fusion_when_a_checked_call_anchor_collides() {
        let mut chunk = chunk_of(&[Bytecode::GetLocal(2), Bytecode::Invoke(0, 8)]);
        let callable = test_callable();
        let expression = ExpressionId::new(telos_semantic::identity::BodyId(4), telos_semantic::identity::LocalExpressionId(9));
        chunk
            .register_case_provenance_anchor_at(
                0,
                CaseProvenanceAnchor {
                    callable: callable.clone(),
                    kind: CaseProvenanceAnchorKind::BindingRead { expression },
                },
            )
            .unwrap();
        chunk
            .register_case_provenance_anchor_at(
                1,
                CaseProvenanceAnchor {
                    callable,
                    kind: CaseProvenanceAnchorKind::CheckedCall {
                        expression,
                        case_local: 1,
                        variant: 0,
                    },
                },
            )
            .unwrap();

        assert!(chunk.fuse_superinstructions().is_err());
        assert_eq!(chunk.code[0], Bytecode::GetLocal(2));
        assert!(chunk.case_provenance_anchors.contains_key(&0));
        assert!(chunk.case_provenance_anchors.contains_key(&1));
    }

    #[test]
    fn rejects_fusion_when_the_invoke_has_an_unexpected_anchor_kind() {
        let mut chunk = chunk_of(&[Bytecode::GetLocal(2), Bytecode::Invoke(0, 8)]);
        let anchor = CaseProvenanceAnchor {
            callable: test_callable(),
            kind: CaseProvenanceAnchorKind::VariantTest {
                match_expression: ExpressionId::new(telos_semantic::identity::BodyId(4), telos_semantic::identity::LocalExpressionId(7)),
                arm_index: 1,
            },
        };
        // Simulate stale/corrupt side metadata bypassing the checked registration API.
        chunk.case_provenance_anchors.insert(1, anchor.clone());

        assert!(chunk.fuse_superinstructions().is_err());
        assert_eq!(chunk.code[0], Bytecode::GetLocal(2));
        assert_eq!(chunk.case_provenance_anchors.get(&1), Some(&anchor));
    }

    #[test]
    fn refuses_to_fuse_a_pair_whose_invoke_is_a_jump_target() {
        // `Jump(1)` at 0 lands on index 2 — the `Invoke`. Fusing would rewrite the
        // `GetLocal` at 1 and leave that entry point executing a *dead* instruction
        // with no receiver pushed. The pass must leave this pair alone.
        let mut chunk = chunk_of(&[Bytecode::Jump(1), Bytecode::GetLocal(0), Bytecode::Invoke(0, 5)]);
        chunk.fuse_superinstructions().expect("fusion should succeed");

        assert_eq!(chunk.code[1], Bytecode::GetLocal(0), "fused a pair reachable by a jump into its Invoke");
        assert_eq!(chunk.code[2], Bytecode::Invoke(0, 5));
    }

    #[test]
    fn a_backward_loop_edge_also_pins_its_target() {
        // `Loop(-3)` at 3 targets index 1, not the `Invoke` at 2 — so this pair is
        // fusible, and the guard must not be so conservative it refuses it.
        let mut chunk = chunk_of(&[Bytecode::Pop, Bytecode::GetLocal(0), Bytecode::Invoke(0, 5), Bytecode::Loop(-3)]);
        chunk.fuse_superinstructions().expect("fusion should succeed");

        assert_eq!(chunk.code[1], Bytecode::InvokeLocal(0, 0, 5));
    }

    fn make_branch_opcode(kind: &str, offset: i32) -> Bytecode {
        match kind {
            "Jump" => Bytecode::Jump(offset),
            "JumpIfFalse" => Bytecode::JumpIfFalse(offset),
            "JumpIfNone" => Bytecode::JumpIfNone(offset),
            "Loop" => Bytecode::Loop(offset),
            "GuardBool" => Bytecode::GuardBool(offset),
            "GuardBlock" => Bytecode::GuardBlock(offset),
            "TryInvokeExact" => Bytecode::TryInvokeExact {
                arity: 1,
                selector: 5,
                missing_offset: offset,
            },
            "JumpIfUnsupported" => Bytecode::JumpIfUnsupported(offset),
            "ArmBilateralCandidate" => Bytecode::ArmBilateralCandidate {
                arity: 1,
                decline_offset: offset,
            },
            "TryRuntimeIntrinsic" => Bytecode::TryRuntimeIntrinsic {
                site: 0,
                operands: 2,
                miss_offset: offset,
            },
            other => panic!("unknown branch kind {other}"),
        }
    }

    const ALL_BRANCH_KINDS: [&str; 10] = [
        "Jump",
        "JumpIfFalse",
        "JumpIfNone",
        "Loop",
        "GuardBool",
        "GuardBlock",
        "TryInvokeExact",
        "JumpIfUnsupported",
        "ArmBilateralCandidate",
        "TryRuntimeIntrinsic",
    ];

    #[test]
    fn branch_targets_cover_every_in_memory_branch_opcode_and_offset_cases() {
        for kind in ALL_BRANCH_KINDS {
            // Zero offset: branch at 0 targets 0 + 1 + 0 = 1.
            let zero_chunk = chunk_of(&[make_branch_opcode(kind, 0), Bytecode::Return]);
            let cfg = zero_chunk.control_flow_index();
            assert!(!cfg.is_independent_entry(0), "{kind}: ip 0 should not be targeted");
            assert!(cfg.is_independent_entry(1), "{kind}: zero offset must target ip 1");

            // Positive forward offset to last instruction boundary: branch at 0 with offset 2 targets 3.
            let forward_chunk = chunk_of(&[make_branch_opcode(kind, 2), Bytecode::Nil, Bytecode::Pop, Bytecode::Return]);
            let cfg = forward_chunk.control_flow_index();
            assert!(cfg.is_independent_entry(3), "{kind}: forward offset 2 must target boundary ip 3");
            assert!(!cfg.is_independent_entry(1), "{kind}: intermediate ip 1 must not be targeted");
            assert!(!cfg.is_independent_entry(2), "{kind}: intermediate ip 2 must not be targeted");

            // Negative backward offset to ip 0 boundary: branch at 2 with offset -3 targets 0.
            let backward_chunk = chunk_of(&[Bytecode::Nil, Bytecode::Pop, make_branch_opcode(kind, -3), Bytecode::Return]);
            let cfg = backward_chunk.control_flow_index();
            assert!(cfg.is_independent_entry(0), "{kind}: backward offset -3 from ip 2 must target ip 0");
            assert!(!cfg.is_independent_entry(1), "{kind}: ip 1 must not be targeted");

            // Negative underflow and past-the-end out-of-range targets are safely ignored.
            let out_of_range = chunk_of(&[
                make_branch_opcode(kind, -2),
                make_branch_opcode(kind, i32::MIN),
                make_branch_opcode(kind, 2),
                make_branch_opcode(kind, i32::MAX),
            ]);
            assert!(
                out_of_range.branch_targets().is_empty(),
                "{kind}: negative/past-end offsets must yield no in-bounds targets"
            );
        }

        // Function exits and exceptional terminators do not create branch targets.
        let exits = chunk_of(&[
            Bytecode::Return,
            Bytecode::ReturnNonLocal,
            Bytecode::RaiseUnsupported {
                operator: 0,
                direct: 1,
                reflected: 2,
            },
            Bytecode::RaiseNonIterableStarOperand,
            Bytecode::MatchInvariantFailure,
            Bytecode::BottomIntrinsic(telos_semantic::bottom_intrinsic::BottomIntrinsic::Unreachable),
        ]);
        assert!(exits.branch_targets().is_empty());
    }

    #[test]
    fn refuses_to_fuse_when_invoke_is_targeted_by_any_branch_opcode() {
        for kind in ALL_BRANCH_KINDS {
            // Forward branch at ip 0 with offset 1 targets ip 2 (the `Invoke`).
            for head in [Bytecode::GetLocal(0), Bytecode::Constant(0)] {
                let mut chunk = chunk_of(&[make_branch_opcode(kind, 1), head, Bytecode::Invoke(0, 5), Bytecode::Return]);
                assert!(
                    chunk.control_flow_index().is_independent_entry(2),
                    "{kind}: Invoke at ip 2 must be recorded as an independent entry"
                );
                chunk.fuse_superinstructions().expect("fusion should succeed");
                assert_eq!(chunk.code[1], head, "{kind}: must not fuse {head:?} when Invoke is targeted");
                assert_eq!(chunk.code[2], Bytecode::Invoke(0, 5), "{kind}: Invoke must remain untouched");
            }

            // Backward branch at ip 2 with offset -2 targets ip 1 (the `Invoke`).
            let mut backward = chunk_of(&[Bytecode::GetLocal(0), Bytecode::Invoke(0, 5), make_branch_opcode(kind, -2), Bytecode::Return]);
            assert!(
                backward.control_flow_index().is_independent_entry(1),
                "{kind}: backward target Invoke at ip 1 must be recorded as an independent entry"
            );
            backward.fuse_superinstructions().expect("fusion should succeed");
            assert_eq!(
                backward.code[0],
                Bytecode::GetLocal(0),
                "{kind}: must not fuse across backward branch into Invoke"
            );
            assert_eq!(backward.code[1], Bytecode::Invoke(0, 5));
        }
    }

    #[test]
    fn in_memory_branch_inventory_matches_portable_opcode_manifest() {
        use telos_compiler_artifact::executable::instruction::{
            ControlFlowKindV1, OPCODE_MANIFEST_V1, OperandDomainV1, OperandEncodingV1, PortableInstructionV1,
        };
        use telos_compiler_artifact::{BinaryReader, BinaryWriter};

        const SAMPLE_OFFSET: i32 = -17;
        let mut pool = ExecutableSemanticPool::new();
        let mut seen_indices = HashSet::new();

        for row in OPCODE_MANIFEST_V1 {
            let mut writer = BinaryWriter::new();
            writer.write_u16(row.tag);
            for operand in row.operands {
                match operand.encoding {
                    OperandEncodingV1::U8 | OperandEncodingV1::TagU8 => writer.write_u8(0),
                    OperandEncodingV1::U16Le => writer.write_u16(0),
                    OperandEncodingV1::U32Le => writer.write_u32(0),
                    OperandEncodingV1::I32Le => writer.write_bytes(&SAMPLE_OFFSET.to_le_bytes()),
                    OperandEncodingV1::BoolU8 => writer.write_bool(false),
                }
            }
            let bytes = writer.into_vec();
            let mut reader = BinaryReader::new(&bytes);
            let portable = PortableInstructionV1::read_from(&mut reader)
                .unwrap_or_else(|err| panic!("failed to decode synthesized portable opcode {} (tag {}): {err:?}", row.name, row.tag));
            let bytecode = Bytecode::from_portable_instruction(portable, &mut pool, EmptySourceRange)
                .unwrap_or_else(|err| panic!("failed to lower portable opcode {} to Bytecode: {err:?}", row.name));

            assert!(
                seen_indices.insert(bytecode.index()),
                "duplicate Bytecode index {} for opcode {}",
                bytecode.index(),
                row.name
            );

            let is_portable_branch = matches!(
                portable.control_flow_kind(),
                ControlFlowKindV1::UnconditionalBranch | ControlFlowKindV1::ConditionalBranch
            );
            let has_relative_jump_operand = row.operands.iter().any(|op| op.domain == OperandDomainV1::RelativeJump);
            assert_eq!(
                is_portable_branch, has_relative_jump_operand,
                "portable manifest control_flow disagrees with RelativeJump operand for {}",
                row.name
            );

            let in_memory_offset = bytecode.relative_branch_offset();
            if is_portable_branch {
                assert_eq!(
                    in_memory_offset,
                    Some(SAMPLE_OFFSET),
                    "in-memory Bytecode::relative_branch_offset missing branch opcode {}",
                    row.name
                );
            } else {
                assert_eq!(
                    in_memory_offset, None,
                    "in-memory Bytecode::relative_branch_offset classified non-branch opcode {} as branch",
                    row.name
                );
            }
        }

        // `Bytecode::ObserveSite` is intentionally in-memory-only and forbidden in `.telosc` artifacts.
        const IN_MEMORY_ONLY_OPCODES: usize = 1;
        assert_eq!(
            crate::artifact::instruction::portable_from_chunk_instruction(Bytecode::ObserveSite(7), &pool),
            Err(7),
            "ObserveSite must stay forbidden in portable bytecode"
        );
        assert_eq!(
            seen_indices.len() + IN_MEMORY_ONLY_OPCODES,
            Bytecode::VARIANTS,
            "portable manifest must cover every portable in-memory Bytecode variant"
        );
    }

    // U-CLASSCLOSE §11.2: the two `ic_add_method_invalidates`/
    // `ic_override_after_caching` golden fixtures used to prove inline-cache
    // invalidation by *reopening* a class — no longer expressible from `.telos`
    // source now that classes are closed (PDR-0001). Rewritten here as
    // in-crate tests driving the install path directly (`add_method` +
    // `world_version`), which needs `VM::world_version` (`pub(crate)`) —
    // unreachable from an integration test, reachable from inside the crate
    // (U-CLASSCLOSE §1.5).
    //
    // `ClassObject::add_method` does **not** publish a dispatch world itself —
    // every real call site follows it with `VM::publish_dispatch_class`
    // (`primitive/mod.rs`, `dispatch.rs`'s constructor-install arm,
    // `universe/primitives.rs`). A rewrite that called `add_method` alone
    // would leave the cached entry *valid* against the stale method and pass
    // while proving the opposite of invalidation — both tests below bump
    // explicitly and assert the version actually moved before asserting
    // anything about the cache.
    fn install_and_bump(vm: &mut crate::vm::VM, class: crate::heap::ClassId, selector: crate::interner::Symbol, method: crate::heap::ObjRef) {
        let before = vm.world_version;
        vm.heap.class_mut(class).add_method(selector, method);
        vm.publish_dispatch_class(class);
        assert_ne!(
            vm.world_version, before,
            "world_version must actually move, or the cache would stay valid against the stale method"
        );
    }

    /// Finds the `Bytecode::Invoke` index in `chunk` whose selector constant
    /// is `selector`, and asserts its cache slot is already populated
    /// (warmed by the caller running the closure first).
    fn warmed_invoke_index(chunk: &Chunk, selector: crate::interner::Symbol) -> usize {
        let ip = chunk
            .code
            .iter()
            .position(|op| matches!(op, Bytecode::Invoke(_, sel_idx) if chunk.constants[*sel_idx as usize] == Value::symbol(selector)))
            .expect("selector's Invoke site must exist in the warmed chunk");
        assert!(
            chunk.invoke_site(ip).and_then(|s| s.cache.get()).is_some(),
            "cache must be populated after three warming sends"
        );
        ip
    }

    #[test]
    fn ic_add_method_invalidates() {
        std::thread::Builder::new()
            .stack_size(32 * 1024 * 1024)
            .spawn(ic_add_method_invalidates_impl)
            .expect("spawn inline-cache test thread")
            .join()
            .expect("join inline-cache test thread");
    }

    fn ic_add_method_invalidates_impl() {
        let mut vm = crate::vm::VM::new_native();
        let module = vm.create_module("main", "ic_add_method_invalidates");
        let class_closure = vm.compile_closure(module, "class A {\n  val -> Int = 1\n}\n").expect("class compiles");
        vm.run_in_module(module, class_closure).expect("class runs");

        let val_sym = vm.get_or_intern("val");
        let a_key = crate::vm::ClassKey {
            module,
            name: vm.get_or_intern("A"),
        };
        let class_a = *vm.classes.get(&a_key).expect("A must be registered after running its Bytecode::Class");
        let instance = vm.heap.alloc(crate::heap::Object::Instance(crate::heap::InstanceObject::new(class_a, 0)));
        let a_sym = vm.get_or_intern("a");
        vm.define_global(module, a_sym, Value::obj(instance)).expect("test instance global");
        let closure = vm
            .compile_closure(module, "let first = a.val\nlet second = a.val\nlet third = a.val\n")
            .expect("accesses compile");
        vm.run_in_module(module, closure).expect("accesses run");

        let chunk = &vm.heap.closure(closure).callable.chunk;
        let ip = warmed_invoke_index(chunk, val_sym);
        let old_entry = chunk.invoke_site(ip).unwrap().cache.get().unwrap();

        fn returns_two(_vm: &mut crate::vm::VM, _recv: &Value, _args: &[Value]) -> crate::error::VmDriveResult<Value> {
            Ok(Value::int(2))
        }
        let new_method = vm
            .heap
            .alloc(crate::heap::Object::Method(Box::new(crate::method::MethodObject::new_single_positional(
                val_sym,
                crate::method::SignatureKind::Getter,
                crate::method::MethodKind::Primitive(crate::method::PrimitiveFn::Legacy(returns_two)),
            ))));
        install_and_bump(&mut vm, class_a, val_sym, new_method);

        let installed = *vm.heap.class(class_a).methods.get(&val_sym).expect("val must resolve on A after install");
        assert_ne!(installed, old_entry.method, "the class's installed method must have changed");
        assert_ne!(
            old_entry.version, vm.world_version,
            "the cached entry's version must no longer match — it must be treated as stale"
        );
    }

    #[test]
    fn ic_override_after_caching() {
        std::thread::Builder::new()
            .stack_size(32 * 1024 * 1024)
            .spawn(ic_override_after_caching_impl)
            .expect("spawn inline-cache test thread")
            .join()
            .expect("join inline-cache test thread");
    }

    fn ic_override_after_caching_impl() {
        let mut vm = crate::vm::VM::new_native();
        let module = vm.create_module("main", "ic_override_after_caching");
        let class_closure = vm.compile_closure(module, "class A {\n  get -> Int = 1\n}\n").expect("class compiles");
        vm.run_in_module(module, class_closure).expect("class runs");

        let get_sym = vm.get_or_intern("get");
        let a_key = crate::vm::ClassKey {
            module,
            name: vm.get_or_intern("A"),
        };
        let class_a = *vm.classes.get(&a_key).expect("A must be registered after running its Bytecode::Class");
        let instance = vm.heap.alloc(crate::heap::Object::Instance(crate::heap::InstanceObject::new(class_a, 0)));
        let a_sym = vm.get_or_intern("a");
        vm.define_global(module, a_sym, Value::obj(instance)).expect("test instance global");

        let mut source = String::new();
        for index in 0..10 {
            source.push_str(&format!("let cached{index} = a.get\n"));
        }
        let closure = vm.compile_closure(module, &source).expect("compiles");
        vm.run_in_module(module, closure).expect("runs");

        let chunk = &vm.heap.closure(closure).callable.chunk;
        let ip = warmed_invoke_index(chunk, get_sym);
        let old_entry = chunk.invoke_site(ip).unwrap().cache.get().unwrap();

        fn returns_two(_vm: &mut crate::vm::VM, _recv: &Value, _args: &[Value]) -> crate::error::VmDriveResult<Value> {
            Ok(Value::int(2))
        }
        let new_method = vm
            .heap
            .alloc(crate::heap::Object::Method(Box::new(crate::method::MethodObject::new_single_positional(
                get_sym,
                crate::method::SignatureKind::Getter,
                crate::method::MethodKind::Primitive(crate::method::PrimitiveFn::Legacy(returns_two)),
            ))));
        install_and_bump(&mut vm, class_a, get_sym, new_method);

        let installed = *vm.heap.class(class_a).methods.get(&get_sym).expect("get must resolve on A after install");
        assert_ne!(
            installed, old_entry.method,
            "a heavily-warmed (10 sends) cache must still see the new method installed"
        );
        assert_ne!(
            old_entry.version, vm.world_version,
            "a heavily-warmed cache must still be busted, not just a lightly-touched one"
        );
    }

    fn message_like_types(arguments: Vec<telos_type_meta::type_node::StaticArgumentRef>) -> Vec<telos_type_meta::type_node::TypeNodeEntry> {
        use telos_type_meta::type_node::{TypeNode, TypeNodeEntry, TypeNodeId};
        let entry = |form| TypeNodeEntry {
            kind: telos_type_meta::kind::KindNodeId(0),
            form,
            structural_fingerprint: telos_type_meta::fingerprint::Fingerprint128([0; 16]),
        };
        vec![
            entry(TypeNode::Unit),
            entry(TypeNode::Any),
            entry(TypeNode::Never),
            entry(TypeNode::Unit),
            entry(TypeNode::Applied {
                origin: TypeNodeId(0),
                arguments: arguments.into_boxed_slice(),
            }),
        ]
    }

    fn message_construction(owner: DeclarationId, recipe: RuntimeTypeRecipe) -> Arc<DataConstructionLoweringSpec> {
        Arc::new(DataConstructionLoweringSpec {
            constructor: DataConstructorId::new(owner),
            exact_type: None,
            type_recipe: recipe,
            layout: crate::product::ProductLayoutSpec::new(Vec::new()),
            argument_to_component: Box::new([]),
            component_to_logical: Box::new([]),
        })
    }

    #[test]
    fn checked_call_site_spec_splits_message_indices_once() {
        use crate::typing::{MetadataPoolId, RuntimeTypeRef};
        use telos_type_meta::type_node::{StaticArgumentRef, TypeNodeId};
        let pool = MetadataPoolId(7);
        let types = message_like_types(vec![
            StaticArgumentRef::Term(TypeNodeId(1)),
            StaticArgumentRef::Term(TypeNodeId(2)),
            StaticArgumentRef::Term(TypeNodeId(3)),
        ]);
        let owner = telos_semantic::caller_contract::message_declaration();
        let root = RuntimeTypeRef::Base { pool, node: TypeNodeId(4) };
        for (message, expect) in [
            (
                RuntimeTypeRecipe::Closed(root),
                RuntimeTypeRecipe::Closed as fn(RuntimeTypeRef) -> RuntimeTypeRecipe,
            ),
            (RuntimeTypeRecipe::Template(root), RuntimeTypeRecipe::Template),
        ] {
            let spec = CheckedCallSiteSpec::split(message_construction(owner.clone(), message), &types, pool, TypeNodeId(4)).expect("split Message");
            // `A` and `R` are the second and third Message indices, in the
            // message's own coordinate space and recipe kind.
            assert_eq!(spec.arguments, expect(RuntimeTypeRef::Base { pool, node: TypeNodeId(2) }));
            assert_eq!(spec.result, expect(RuntimeTypeRef::Base { pool, node: TypeNodeId(3) }));
            assert_eq!(spec.message_construction.type_recipe, message);
        }
    }

    #[test]
    fn checked_call_site_spec_rejects_non_message_contracts() {
        use crate::typing::{MetadataPoolId, RuntimeTypeRef};
        use telos_type_meta::type_node::{StaticArgumentRef, TypeNodeId};
        let pool = MetadataPoolId(0);
        let root = RuntimeTypeRecipe::Closed(RuntimeTypeRef::Base { pool, node: TypeNodeId(4) });
        let message = telos_semantic::caller_contract::message_declaration();
        let well_formed = message_like_types(vec![
            StaticArgumentRef::Term(TypeNodeId(1)),
            StaticArgumentRef::Term(TypeNodeId(2)),
            StaticArgumentRef::Term(TypeNodeId(3)),
        ]);
        let other = DeclarationId::new(message.module.clone(), "Other".into());
        assert!(CheckedCallSiteSpec::split(message_construction(other, root), &well_formed, pool, TypeNodeId(4)).is_err());
        assert!(CheckedCallSiteSpec::split(message_construction(message.clone(), root), &well_formed, pool, TypeNodeId(1)).is_err());
        let dynamic_result = message_like_types(vec![
            StaticArgumentRef::Term(TypeNodeId(1)),
            StaticArgumentRef::Term(TypeNodeId(2)),
            StaticArgumentRef::DynamicType,
        ]);
        assert!(CheckedCallSiteSpec::split(message_construction(message.clone(), root), &dynamic_result, pool, TypeNodeId(4)).is_err());
        let two_indices = message_like_types(vec![StaticArgumentRef::Term(TypeNodeId(1)), StaticArgumentRef::Term(TypeNodeId(2))]);
        assert!(CheckedCallSiteSpec::split(message_construction(message.clone(), root), &two_indices, pool, TypeNodeId(4)).is_err());
        // An artifact-relocated contract must name an installed pool.
        let registry = crate::typing::registry::RuntimeTypingRegistry::default();
        assert!(
            CheckedCallSiteSpec::from_relocated_message(
                message_construction(message.clone(), root),
                &registry,
                &crate::typing::overlay::RuntimeTypingOverlay::default()
            )
            .is_err()
        );
        // A source contract without its exact bundle cannot be split.
        assert!(CheckedCallSiteSpec::from_exact_message(message_construction(message, root)).is_err());
    }

    #[test]
    fn checked_call_site_spec_splits_structurally_relocated_template_message() {
        use crate::typing::overlay::{RuntimeOverlayTypeNode, RuntimeStaticArgument, RuntimeTypingOverlay};
        let mut overlay = RuntimeTypingOverlay::default();
        let selector = overlay.type_ref(RuntimeOverlayTypeNode::Special("Selector".into()));
        let arguments = overlay.type_ref(RuntimeOverlayTypeNode::Special("Arguments".into()));
        let result = overlay.type_ref(RuntimeOverlayTypeNode::Special("Result".into()));
        let origin = overlay.type_ref(RuntimeOverlayTypeNode::Special("Message".into()));
        let root = overlay.type_ref(RuntimeOverlayTypeNode::Applied {
            origin,
            arguments: vec![
                RuntimeStaticArgument::Term(selector),
                RuntimeStaticArgument::Term(arguments),
                RuntimeStaticArgument::Term(result),
            ]
            .into_boxed_slice(),
        });
        let registry = crate::typing::registry::RuntimeTypingRegistry::default();
        let message = telos_semantic::caller_contract::message_declaration();
        let spec = CheckedCallSiteSpec::from_relocated_message(message_construction(message.clone(), RuntimeTypeRecipe::Template(root)), &registry, &overlay)
            .expect("split overlay Message");
        assert_eq!(spec.arguments, RuntimeTypeRecipe::Template(arguments));
        assert_eq!(spec.result, RuntimeTypeRecipe::Template(result));
        // A non-applied overlay root and a non-Message owner stay rejected.
        assert!(
            CheckedCallSiteSpec::from_relocated_message(message_construction(message.clone(), RuntimeTypeRecipe::Template(result)), &registry, &overlay)
                .is_err()
        );
        let other = DeclarationId::new(message.module.clone(), "Other".into());
        assert!(CheckedCallSiteSpec::from_relocated_message(message_construction(other, RuntimeTypeRecipe::Template(root)), &registry, &overlay).is_err());
    }

    #[test]
    fn executable_send_site_explicitly_distinguishes_proven_and_checked() {
        let owner = telos_semantic::caller_contract::message_declaration();
        let contract = Arc::new(DataConstructionLoweringSpec {
            constructor: DataConstructorId::new(owner),
            exact_type: None,
            type_recipe: crate::typing::RuntimeTypeRecipe::Closed(crate::typing::RuntimeTypeRef::Overlay(crate::typing::RuntimeOverlayTypeId(0))),
            layout: crate::product::ProductLayoutSpec::new(Vec::new()),
            argument_to_component: Box::new([]),
            component_to_logical: Box::new([]),
        });

        let checked = ExecutableSendSite::Checked {
            caller_surface: None,
            caller_contract: Arc::new(CheckedCallSiteSpec {
                message_construction: Arc::clone(&contract),
                arguments: contract.type_recipe,
                result: contract.type_recipe,
            }),
        };
        assert_eq!(checked.boundary(), SendBoundaryKind::Checked);
        assert!(checked.checked_contract().is_some());

        let proven = ExecutableSendSite::Proven {
            caller_surface: None,
            caller_contract: None,
            actual_scalar_candidate: None,
        };
        assert_eq!(proven.boundary(), SendBoundaryKind::Proven);
        assert!(proven.checked_contract().is_none());

        let mut chunk = Chunk::new();
        chunk.register_send_site_at(3, checked);
        chunk.register_send_site_at(7, proven);
        assert_eq!(chunk.send_site_at(3).map(ExecutableSendSite::boundary), Some(SendBoundaryKind::Checked));
        assert!(chunk.send_site_at(3).and_then(ExecutableSendSite::checked_contract).is_some());
        assert_eq!(chunk.send_site_at(7).map(ExecutableSendSite::boundary), Some(SendBoundaryKind::Proven));
        assert!(chunk.send_site_at(7).and_then(ExecutableSendSite::checked_contract).is_none());
        assert!(chunk.send_site_at(11).is_none());
        assert_eq!(chunk.dispatch_send_site_at(11), None, "a missing row is proven outside recorded chunks");
        chunk.send_sites_recorded = true;
        assert_eq!(chunk.dispatch_send_site_at(11), Some(ExecutableSendSite::Unrecorded));
        assert_eq!(
            chunk.dispatch_send_site_at(7),
            Some(ExecutableSendSite::Proven {
                caller_surface: None,
                caller_contract: None,
                actual_scalar_candidate: None,
            })
        );
    }
}
