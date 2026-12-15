//! Generated proxy types and proxy stub activation.
//!
//! A proxy is an instance of a VM-generated class with one stub per routable
//! entry of the exposed source surface (INT-STUB-PER-ROUTE). The target and the
//! interceptor live in hidden instance slots that no selector reaches
//! (REFL-NO-UNWRAP). A stub either captures the call and delivers it to the
//! interceptor (`Proxy(of:via:)`) or sends it straight to the target under
//! the creator's authority (`Capability.attenuate`).
//!
//! Universal operations declared on the root classes are never stubbed: they
//! act on the proxy value itself, so `==`, `hash` and `toString` answer for the
//! proxy and an unknown selector reaches the proxy's own `doesNotUnderstand`.

use std::sync::Arc;

use super::VM;
use super::interception::{GenericSupply, InterceptionRequest};
use crate::chunk::{ExecutableProxyCreationHandler, ExecutableProxyCreationSpec, ExecutableTraitSelectionTarget};
use crate::error::{PhResult, RuntimeError, VmDriveResult};
use crate::heap::{ClassId, InstanceObject, ObjRef, Object};
use crate::interner::Symbol;
use crate::method::{
    ArgumentView, CallOutcome, MemberVisibility, MethodKind, MethodObject, ProxyRestStubSpec, ProxyStubDelivery, ProxyStubRuntimeSpec, RuntimeAccessOrigin,
};
use crate::modules::semantic_lowering::InterceptionHandlerKind;
use crate::typing::{RuntimeConformanceSlot, RuntimeTypeEnvironment, RuntimeTypeEnvironmentId, RuntimeTypeRecipe, RuntimeTypeRef};
use crate::value::Value;
use telos_type_meta::StableTypeParameterRef;

/// Hidden instance slot holding the wrapped target.
const TARGET_SLOT: u16 = 0;
/// Hidden instance slot holding the interceptor of an intercepting proxy.
const INTERCEPTOR_SLOT: u16 = 1;

/// How a generated proxy type treats an incoming send.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub enum ProxySynthesisMode {
    /// Every stub delivers the call to an interceptor (`Proxy(of:via:)`).
    Intercepting,
    /// Every stub delivers the call to a transformer and checks its result
    /// against the selected exposed arm's result
    /// (`Proxy.transforming(of:via:)`).
    Transforming,
    /// Every stub forwards to the target with no handler; only the stubbed
    /// selectors are reachable (`Capability.attenuate`).
    Attenuating,
}

/// Cache key of one generated proxy type.
///
/// Only class-shaping inputs belong here: exposed/source surface, synthesis
/// mode, closed transform (when it changes exposed result contracts), and the
/// current route shape. Creator authority and exact handler evidence are
/// per-instance capabilities and must never participate in generated class
/// identity.
///
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub struct ProxyTypeKey {
    /// Exposed surface `S`.
    surface: RuntimeTypeRef,
    /// Delivery mode shared by every stub.
    mode: ProxySynthesisMode,
    /// Closed result map `FR` of a transforming proxy.
    transform: Option<RuntimeTypeRef>,
    /// Closed nonidentity argument map; None denotes identity.
    argument_map: Option<RuntimeTypeRef>,
    /// Source-owned selector identities (exact selector or encoded declared
    /// rest domain); nominal/attenuation entries retain their method handles.
    shape: Box<[(Symbol, Option<ObjRef>)]>,
}

/// Retained handler evidence of one generated proxy instance
/// (PROXY-HANDLER-REQUIREMENT).
///
/// The compiler projected the exact handler invocation at the creating send
/// (handler kind, selected requirement callable and its stable `Site`/`Arm`
/// roles); the creating call's conformance evidence materialized the same
/// selection as `witness`, with the impl bindings of that call. Synthesis
/// checks that both name one method and that the witness binds exactly the
/// projected roles. Delivery never activates the witness method as a frozen
/// body: it resolves the selected callable live on every send and keeps only
/// the witness's impl bindings and conformance slots.
#[derive(Debug, Clone)]
pub struct GeneratedProxyHandler {
    /// Handler kind (`Interceptor` or `Transformer`).
    pub kind: InterceptionHandlerKind,
    /// Canonical handler callable for live world resolution when available.
    pub callable: Option<telos_semantic::identity::CallableId>,
    /// Stable `Site` generic parameter of the selected handler callable.
    pub site_parameter: StableTypeParameterRef,
    /// Stable `Arm` generic parameter of the selected handler callable.
    pub arm_parameter: StableTypeParameterRef,
    /// Compiler-certified live handler candidates (PROXY-HANDLER-LIVE).
    /// Empty for a forwarded handler, whose delivery uses the proven witness.
    pub live: crate::modules::semantic_lowering::InterceptionHandlerLiveSpec,
    /// The selected witness as materialized by the creating call.
    pub witness: RuntimeConformanceSlot,
    /// Arity of the requirement's generic binder.
    pub binder_arity: usize,
    /// Binder position of the `Site` role.
    pub site_position: usize,
    /// Binder position of the `Arm` role.
    pub arm_position: usize,
}

/// Canonical mapped-result law of a uniform transforming proxy, read from
/// the compiled return type of `Proxy.mappedResult<FR, S, Arm>`:
/// `ExposedArm::Result == FR<ExposedArm::Source::Result>` (XFORM-UNIFORM).
///
/// It is the result rule of the mapping derivation, applied to the source
/// arm the exposed arm was formed from; it never looks up a corresponding
/// arm (XFORM-NO-REKEY).
#[derive(Debug, Clone)]
pub struct ProxyMappedResultLaw {
    /// Pre-lowered mapped-result template `FR<Arm::Result>`.
    pub mapped_result: RuntimeTypeRecipe,
    /// The law's result-map parameter `FR`.
    pub result_map_parameter: StableTypeParameterRef,
    /// The law's source surface parameter `S`.
    pub surface_parameter: StableTypeParameterRef,
    /// The law's source-arm parameter `Arm`.
    pub arm_parameter: StableTypeParameterRef,
}

/// Immutable proxy-construction product of one transforming proxy instance.
///
/// It belongs to the construction relation between the source surface `S`
/// and the exposed surface `TransformedSurface<S, FA, FR>`, never to a route
/// arm or to a handler's declared return type. The instance owns it; generated
/// stubs share no handler authority. Per-call state (selected arm) stays outside.
#[derive(Debug, Clone)]
pub struct ProxyTransformSpec {
    /// Source surface `S`: the target is selected, proceeded and forwarded
    /// against it (XFORM-SOURCE-TARGET).
    pub source_surface: RuntimeTypeRef,
    /// Exposed surface `TransformedSurface<S, FA, FR>`: the generated proxy
    /// type itself, which indexes `Site` and `ExposedArm` (XFORM-SITE-EXPOSED).
    pub exposed_surface: RuntimeTypeRef,
    /// Closed result map `FR`, certified at the creating send.
    pub result_map: RuntimeTypeRef,
    /// Closed nonidentity argument map; None denotes identity.
    pub argument_map: Option<RuntimeTypeRef>,
    /// Exact `TransformSend` handler with stable `Site`/`ExposedArm` roles.
    pub handler: Arc<GeneratedProxyHandler>,
    /// Pre-lowered mapped-result recipe, parameterized by `arm_parameter`.
    pub mapped_result: RuntimeTypeRecipe,
    /// Stable parameter of `mapped_result` that denotes the source arm.
    pub arm_parameter: StableTypeParameterRef,
    /// Bindings of the law's other parameters (`FR`, `S`) for this proxy.
    pub law_environment: RuntimeTypeEnvironment,
}

/// Capability-bearing runtime state owned by one generated proxy instance.
///
/// Generated methods are shared implementation artifacts. Creator authority,
/// exact handler evidence and transformation activation state belong to the
/// instance that captured them, so reusing a generated class can never reuse
/// another creator's privileges or witness.
#[derive(Debug, Clone)]
pub struct ProxyInstanceRuntimeState {
    pub(crate) source_surface: RuntimeTypeRef,
    pub(crate) access_class: Option<ClassId>,
    pub(crate) access_origin: RuntimeAccessOrigin,
    pub(crate) handler: Option<Arc<GeneratedProxyHandler>>,
    pub(crate) transform: Option<Arc<ProxyTransformSpec>>,
}

impl ProxyInstanceRuntimeState {
    pub(crate) fn trace_handles(&self, push: &mut impl FnMut(ObjRef)) {
        if let Some(class) = self.access_class {
            push(class);
        }
        if let Some(module) = self.access_origin.module {
            push(module);
        }
        if let Some(package) = self.access_origin.package {
            push(package);
        }
        if let Some(handler) = self.handler.as_ref() {
            for handle in handler.witness.handles() {
                push(handle);
            }
        }
    }
}

impl ProxyTypeKey {
    /// Heap handles the key retains, so a cached type's route inputs stay alive.
    pub(crate) fn roots(&self) -> impl Iterator<Item = ObjRef> + '_ {
        self.shape.iter().filter_map(|(_, method)| *method)
    }
}

/// The construction inputs a transforming creation adds to synthesis.
pub(crate) type ProxyTransformInputs<'a> = (
    &'a ExecutableProxyCreationSpec,
    RuntimeTypeEnvironmentId,
    ProxyMappedResultLaw,
    Option<RuntimeTypeRef>,
);

impl VM {
    /// Source identity is retained by the authenticated instance, not inferred
    /// from an arbitrary class method or a reverse search of the class cache.
    pub(crate) fn generated_proxy_source_surface(&self, value: Value) -> Option<RuntimeTypeRef> {
        match self.heap.try_get(value.as_obj()?)? {
            Object::Instance(instance) => Some(instance.proxy_state.as_ref()?.source_surface),
            _ => None,
        }
    }

    /// Lexical authority of the compiler-certified send that created the
    /// currently executing proxy/capability (PROXY-AUTHORITY).
    ///
    /// Keep authority coupled to the same creation-site record that supplies
    /// proxy synthesis evidence; callers must not independently reconstruct a
    /// viewer from the Universe native frame.
    pub(crate) fn proxy_creator_authority(&self) -> (Option<ClassId>, RuntimeAccessOrigin) {
        self.proxy_creation_site()
            .map(|(_, authority, _, _)| authority)
            .unwrap_or((None, RuntimeAccessOrigin::none()))
    }

    /// Exact conformance witness at the canonical generic evidence coordinate
    /// of the active Universe Proxy wrapper, for both direct and forwarded
    /// creation. Never search materialized slots for a matching selector.
    ///
    /// Forwarded creation evidence deliberately carries no materialized
    /// method selection of its own: the checked call projected the caller's
    /// witness into the callee's `GenericEvidenceLayout`. The compiler
    /// certifies the coordinate at the creating send, and artifact admission
    /// authenticates it against the canonical wrapper layout. Activation only
    /// authenticates the wrapper frame and reads the designated slot.
    fn proxy_handler_witness(
        &self,
        kind: InterceptionHandlerKind,
        coordinate: &crate::modules::semantic_lowering::ProxyHandlerEvidenceCoordinate,
        expected_target: Option<&ExecutableTraitSelectionTarget>,
    ) -> Option<RuntimeConformanceSlot> {
        let frame = self.frames.last()?;
        let environment = self.runtime_conformance_environments.get(frame.conformance_environment)?;
        let (wrapper_selector, requirement_selector) = match kind {
            InterceptionHandlerKind::Interceptor => ("call(of,via)", "intercept(around)"),
            InterceptionHandlerKind::Transformer => ("transforming(of,via)", "transformSend(around)"),
        };
        let canonical_wrapper = telos_semantic::identity::CallableId::new(
            telos_semantic::core_surface::identity::universe_declaration(telos_native_meta::UniverseKey::Proxy),
            telos_common::selector::Selector::try_decode_exact(wrapper_selector).ok()?,
            telos_semantic::identity::DispatchSide::Class,
        );
        if coordinate.wrapper != telos_semantic::metadata::stable_identity::to_stable_callable(&canonical_wrapper) {
            return None;
        }
        // Authenticate the active wrapper itself, not merely a slot in an
        // arbitrary native caller's environment.
        let crate::frame::CallContext::Class { class } = frame.context else {
            return None;
        };
        let telos_type_meta::identity::StableCallableOwnerRef::Declaration(owner) = &coordinate.wrapper.owner else {
            return None;
        };
        if self.typing_registry.declaration_for_nominal(class) != Some(owner) {
            return None;
        }
        let selector = self.interner.find(wrapper_selector)?;
        let wrapper_method = self.heap.class(self.heap.class(class).class).get_method(selector)?;
        if !matches!(self.heap.method(wrapper_method).kind, MethodKind::Closure(closure) if closure == frame.closure) {
            return None;
        }
        let witness = environment.slot(coordinate.slot)?;
        let selection = witness.selection.as_deref()?;
        if selection.selector.encode() != requirement_selector || expected_target.is_some_and(|target| target != &selection.target) {
            return None;
        }
        Some(witness)
    }

    /// The exact handler of a handler-bearing proxy creation.
    ///
    /// The creating send must carry the compiler-projected handler invocation
    /// of the expected `kind`; the Universe member's conformance evidence must
    /// hold a witness for that same requirement. Missing evidence fails closed:
    /// a generated proxy never falls back to looking up `intercept(around:)`
    /// or `transformSend(around:)` by name.
    pub(crate) fn proxy_creation_handler(
        &self,
        creation: Option<(&ExecutableProxyCreationSpec, ObjRef)>,
        kind: InterceptionHandlerKind,
    ) -> PhResult<Arc<GeneratedProxyHandler>> {
        let Some((creation, creator_closure)) = creation else {
            return Err(RuntimeError::Message("generated proxy creation carries no compiler-certified exact handler at this call site".into()).into());
        };
        let Some(handler_spec) = creation.handler.as_ref() else {
            return Err(RuntimeError::Message("generated proxy creation carries no compiler-certified exact handler at this call site".into()).into());
        };
        match handler_spec {
            ExecutableProxyCreationHandler::Exact {
                kind: certified_kind,
                coordinate,
                handler_invocation_slot,
                site_parameter,
                arm_parameter,
                live,
            } => {
                if *certified_kind != kind {
                    return Err(RuntimeError::Internal(format!(
                        "generated proxy creation expected a {kind:?} handler; the creating send certified a {certified_kind:?}",
                    ))
                    .into());
                }
                let invocation = self
                    .heap
                    .closure(creator_closure)
                    .callable
                    .chunk
                    .executable_semantics
                    .runtime_trait_invocations
                    .get(*handler_invocation_slot as usize)
                    .ok_or_else(|| RuntimeError::Internal(format!("proxy creation references absent handler invocation slot {handler_invocation_slot}")))?;
                let ExecutableTraitSelectionTarget::Callable(callable) = &invocation.selection else {
                    return Err(RuntimeError::Internal("generated proxy handler selection is not a callable".into()).into());
                };
                let selector = invocation.requirement.selector.encode();
                let witness = self
                    .proxy_handler_witness(kind, coordinate, Some(&invocation.selection))
                    .ok_or_else(|| RuntimeError::Internal(format!("generated proxy creation has no conformance witness for `{selector}`")))?;
                let binder = crate::primitive::route_reflection::method_binder_parameters(self, witness.method)
                    .ok_or_else(|| RuntimeError::Internal("generated proxy handler witness publishes no generic binder".into()))?;
                let position = |role: &StableTypeParameterRef| binder.iter().position(|parameter| parameter == role);
                let (Some(site_position), Some(arm_position), 2) = (position(site_parameter), position(arm_parameter), binder.len()) else {
                    return Err(RuntimeError::Internal("generated proxy handler witness does not bind the compiler-projected Site/Arm roles".into()).into());
                };
                Ok(Arc::new(GeneratedProxyHandler {
                    kind: *certified_kind,
                    callable: Some(callable.clone()),
                    site_parameter: site_parameter.clone(),
                    arm_parameter: arm_parameter.clone(),
                    live: live.clone(),
                    witness,
                    binder_arity: binder.len(),
                    site_position,
                    arm_position,
                }))
            }
            ExecutableProxyCreationHandler::Forwarded {
                kind: forwarded_kind,
                coordinate,
            } => {
                if *forwarded_kind != kind {
                    return Err(RuntimeError::Internal(format!(
                        "generated proxy creation expected a {kind:?} handler; the creating send forwarded a {forwarded_kind:?}",
                    ))
                    .into());
                }
                let selector = match kind {
                    InterceptionHandlerKind::Interceptor => "intercept(around)",
                    InterceptionHandlerKind::Transformer => "transformSend(around)",
                };
                let witness = self.proxy_handler_witness(kind, coordinate, None).ok_or_else(|| {
                    RuntimeError::Internal(format!(
                        "generated proxy creation has no canonical forwarded conformance witness for `{selector}`"
                    ))
                })?;
                let binder = crate::primitive::route_reflection::method_binder_parameters(self, witness.method)
                    .ok_or_else(|| RuntimeError::Internal("generated proxy handler witness publishes no generic binder".into()))?;
                if binder.len() != 2 {
                    return Err(RuntimeError::Internal("generated proxy handler witness must bind exactly <Site, Arm>".into()).into());
                }
                // Selection provenance is retained in the witness itself.
                // A reverse search of detached method objects is not a
                // canonical mapping from evidence to callable identity.
                let callable = match &witness
                    .selection
                    .as_deref()
                    .ok_or_else(|| RuntimeError::Internal("forwarded handler witness has no selection provenance".into()))?
                    .target
                {
                    ExecutableTraitSelectionTarget::Callable(callable) => Some(callable.clone()),
                    _ => None,
                };
                Ok(Arc::new(GeneratedProxyHandler {
                    kind,
                    callable,
                    site_parameter: binder[0].clone(),
                    arm_parameter: binder[1].clone(),
                    live: Default::default(),
                    witness,
                    binder_arity: 2,
                    site_position: 0,
                    arm_position: 1,
                }))
            }
        }
    }

    /// Reads the nonidentity FA binding from the active, authenticated
    /// Universe wrapper. The handler witness authenticates this same frame
    /// before rawTransform requests the map; no target or handler supplies FA.
    pub(crate) fn proxy_nonidentity_argument_map(&self) -> PhResult<RuntimeTypeRef> {
        let missing = || RuntimeError::Internal("transforming proxy has no reified argument map in its certified wrapper environment".into());
        let frame = self.frames.last().ok_or_else(missing)?;
        let crate::frame::CallContext::Class { class } = frame.context else {
            return Err(missing().into());
        };
        let selector = self.interner.find("transforming(of,via)").ok_or_else(missing)?;
        let method = self.heap.class(self.heap.class(class).class).get_method(selector).ok_or_else(missing)?;
        if !matches!(self.heap.method(method).kind, MethodKind::Closure(closure) if closure == frame.closure) {
            return Err(missing().into());
        }
        let binder = crate::primitive::route_reflection::method_binder_parameters(self, method).ok_or_else(missing)?;
        let [_, _, fa, _, _] = binder.as_slice() else {
            return Err(missing().into());
        };
        self.runtime_type_environments
            .get(frame.type_environment)
            .and_then(|env| env.get(fa))
            .ok_or_else(|| missing().into())
    }

    /// The canonical mapped-result law, read from the compiled signature of
    /// `Proxy.mappedResult<FR, S, Arm>` on `proxy_class`.
    pub(crate) fn proxy_mapped_result_law(&mut self, proxy_class: Value) -> PhResult<ProxyMappedResultLaw> {
        let selector = self.interner.intern("mappedResult()");
        let class = proxy_class
            .as_obj()
            .ok_or_else(|| RuntimeError::Internal("Proxy.rawTransform receiver is not the Proxy class".into()))?;
        let metaclass = Value::obj(class).class(self);
        let method = self
            .heap
            .class(metaclass)
            .methods
            .get(&selector)
            .copied()
            .ok_or_else(|| RuntimeError::Internal("Proxy.mappedResult law is not installed".into()))?;
        let template = crate::primitive::route_reflection::arm_result_template(self, method)
            .ok_or_else(|| RuntimeError::Internal("Proxy.mappedResult law publishes no result recipe".into()))?;
        let binder = crate::primitive::route_reflection::method_binder_parameters(self, method)
            .ok_or_else(|| RuntimeError::Internal("Proxy.mappedResult law publishes no generic binder".into()))?;
        let [result_map_parameter, surface_parameter, arm_parameter] = binder.as_slice() else {
            return Err(RuntimeError::Internal("Proxy.mappedResult law must bind exactly <FR, S, Arm>".into()).into());
        };
        Ok(ProxyMappedResultLaw {
            mapped_result: RuntimeTypeRecipe::Template(template),
            result_map_parameter: result_map_parameter.clone(),
            surface_parameter: surface_parameter.clone(),
            arm_parameter: arm_parameter.clone(),
        })
    }

    /// Entries that receive a stub, most-derived first.
    ///
    /// `shape_class` is the implementation lookup class. For a nominal source
    /// surface it is the nominal class named by S; for a structural source it
    /// may be the target class, but `only` is then the authoritative S-derived
    /// selector scope. Target lookup supplies implementations only; it must not
    /// widen generated proxy authority (PROXY-SHAPE-FROM-S). Reserved root
    /// selectors are excluded by selector identity, wherever they are declared
    /// (PROXY-ROOT-LOCAL).
    fn proxy_stub_shape(&self, shape_class: ClassId, access_class: Option<ClassId>, access_origin: RuntimeAccessOrigin) -> Box<[(Symbol, ObjRef)]> {
        let roots = [
            self.universe.classes.any_class,
            self.universe.classes.object_class,
            self.universe.classes.value_class,
        ];
        let mut shape: Vec<(Symbol, ObjRef)> = Vec::new();
        let mut seen = Vec::new();
        let mut class = Some(shape_class);
        while let Some(current) = class.filter(|current| !roots.contains(current)) {
            for (&selector, &method) in self.heap.class(current).methods.iter() {
                // Ordinary lookup stops at the most-derived declaration even
                // when that declaration is inaccessible. A proxy must not
                // skip a denied override and resurrect an accessible parent
                // implementation of the same selector.
                if seen.contains(&selector) {
                    continue;
                }
                seen.push(selector);
                let selector_text = self.resolve_symbol(selector);
                if crate::modules::semantic_lowering::RESERVED_ROOT_SELECTORS.contains(&selector_text)
                    || crate::modules::semantic_lowering::is_initializer_body_selector(selector_text)
                {
                    continue;
                }
                if self.authorize_method_access_as(method, access_class, access_origin).is_err() {
                    continue;
                }
                shape.push((selector, method));
            }
            class = self.heap.class(current).superclass;
        }
        // Class dictionaries are hash-backed; canonicalize the retained shape
        // so proxy cache identity and stub installation do not depend on map
        // iteration order or an unrelated dictionary rehash.
        shape.sort_by(|(left, _), (right, _)| self.resolve_symbol(*left).cmp(self.resolve_symbol(*right)));
        shape.into_boxed_slice()
    }

    /// Prove required symbolic source entries and complete target coverage
    /// under the creator's viewer. The certificate owns only source contracts;
    /// target handles and capture layouts never become generated authority.
    fn certify_structural_proxy_rest(
        &mut self,
        target: Value,
        surface: RuntimeTypeRef,
        origin: RuntimeAccessOrigin,
    ) -> PhResult<Box<[crate::typing::proxy_surface::CertifiedProxyRestEntry]>> {
        use crate::typing::membership::{ReflectedMembership, reflected_value_membership_with_viewer};
        let Some(row) = crate::typing::environment::runtime_surface_row(surface, &self.runtime_typing_context, &self.typing_registry) else {
            return Ok(Box::new([]));
        };
        let entries = crate::typing::proxy_surface::certify_proxy_rest_entries(&mut self.runtime_typing_context, &self.typing_registry, &row)
            .map_err(|error| RuntimeError::NotAllowed(format!("structural proxy rest source is not certified: {error:?}")))?;
        if !entries.is_empty() {
            let viewer = self.membership_viewer_for_origin(origin)?;
            match reflected_value_membership_with_viewer(self, target, surface, viewer.as_ref()) {
                ReflectedMembership::Member => {}
                ReflectedMembership::NotMember => {
                    return Err(RuntimeError::NotAllowed("target does not satisfy the required structural proxy source contract".into()).into());
                }
                ReflectedMembership::Unavailable => {
                    return Err(RuntimeError::NotAllowed("target coverage for the structural proxy rest source is unavailable".into()).into());
                }
            }
        }
        Ok(entries)
    }

    /// Resolve the exact source selector scope without scanning target
    /// dictionaries. An implementation may accept a rest domain, but an
    /// exact source acquisition must still install an exact selector stub.
    /// Certified symbolic source keys are handled separately; this exact
    /// lookup never accepts a declaration-domain pseudo-selector.
    fn structural_proxy_stub_shape(
        &mut self,
        shape_class: ClassId,
        access_class: Option<ClassId>,
        access_origin: RuntimeAccessOrigin,
        required: &[Symbol],
    ) -> PhResult<Box<[(Symbol, ObjRef)]>> {
        use telos_common::selector::{Selector, SelectorKind, SelectorSlot};

        let capture = self.capture_dispatch_world();
        let mut shape = Vec::with_capacity(required.len());
        for &selector in required {
            let text = self.resolve_symbol(selector).to_owned();
            if crate::modules::semantic_lowering::RESERVED_ROOT_SELECTORS.contains(&text.as_str())
                || crate::modules::semantic_lowering::is_initializer_body_selector(&text)
            {
                continue;
            }
            let exact = Selector::try_decode_exact(&text)
                .map_err(|_| RuntimeError::NotAllowed("structural proxy source contains an uncertified non-exact selector key".into()))?;
            let binding = match capture.world().lookup_method(&self.heap, shape_class, selector) {
                Some(binding) => Some(binding),
                None if exact.kind == SelectorKind::Method => {
                    let base = self.get_or_intern(exact.name().ok_or_else(|| RuntimeError::Internal("method selector has no name".into()))?);
                    let labels = exact
                        .slots
                        .iter()
                        .filter_map(|slot| match slot {
                            SelectorSlot::Label(label) => Some(self.get_or_intern(label)),
                            SelectorSlot::Positional => None,
                        })
                        .collect::<Vec<_>>();
                    let positionals = exact.slots.len() - labels.len();
                    capture.world().lookup_rest_method(&self.heap, shape_class, base).filter(|binding| {
                        self.heap
                            .method(binding.head())
                            .signature
                            .rest
                            .as_ref()
                            .is_some_and(|rest| rest.accepts(positionals, &labels))
                    })
                }
                None => None,
            }
            .ok_or_else(|| RuntimeError::NotAllowed(format!("generated proxy has no implementation for required source selector {text}")))?;
            let method = binding.head();
            self.authorize_method_access_as(method, access_class, access_origin)?;
            shape.push((selector, method));
        }
        shape.sort_by(|(left, _), (right, _)| self.resolve_symbol(*left).cmp(self.resolve_symbol(*right)));
        shape.dedup_by_key(|(selector, _)| *selector);
        Ok(shape.into_boxed_slice())
    }

    /// Derives the physical rest declaration `Signature` from certified source
    /// callable parameters, supporting positional, labeled, split, and complete
    /// capture layouts. No target declaration contributes to this signature.
    fn structural_proxy_rest_signature(&mut self, entry: &crate::typing::proxy_surface::CertifiedProxyRestEntry) -> PhResult<crate::method::Signature> {
        use crate::method::{RestLayout, RestMode, Signature, SignatureKind, encode_label_component};
        use telos_common::selector::{SelectorKind, SelectorSlot};
        use telos_type_meta::declaration::{RestModeRef as M, RestValueKindRef as R};
        let unsupported = || RuntimeError::NotAllowed("structural proxy rest publication requires a ground open capture with shared source layout".into());
        let domain = &entry.domain;
        if (!domain.positional_rest() && !domain.labeled_rest()) || entry.arms.is_empty() {
            return Err(unsupported().into());
        }
        let fixed = domain.fixed();
        if fixed.kind != SelectorKind::Method {
            return Err(unsupported().into());
        }
        let name = fixed.name().ok_or_else(unsupported)?;
        let fixed_pos_expected = fixed.slots.iter().take_while(|slot| **slot == SelectorSlot::Positional).count();
        let mut fixed_label_strs = Vec::with_capacity(fixed.slots.len() - fixed_pos_expected);
        for slot in &fixed.slots[fixed_pos_expected..] {
            let SelectorSlot::Label(label) = slot else {
                return Err(unsupported().into());
            };
            fixed_label_strs.push(label.as_str());
        }

        let mut shared: Option<(RestMode, Vec<String>)> = None;
        for arm in entry.arms.iter() {
            if (arm.effective_domain.positional_rest() && !domain.positional_rest()) || (arm.effective_domain.labeled_rest() && !domain.labeled_rest()) {
                return Err(unsupported().into());
            }
            let (parameters, _) =
                crate::typing::environment::runtime_surface_callable_parts(arm.arm.signature, &self.runtime_typing_context, &self.typing_registry)
                    .ok_or_else(unsupported)?;
            let mut arm_fixed_pos = 0usize;
            let mut arm_labels: Vec<&str> = Vec::with_capacity(fixed_label_strs.len());
            let mut pos_idx: Option<u16> = None;
            let mut lab_idx: Option<u16> = None;
            let mut complete_idx: Option<u16> = None;
            let mut spelling = Vec::with_capacity(parameters.len());

            for (idx, param) in parameters.iter().enumerate() {
                let idx_u16 = u16::try_from(idx).map_err(|_| unsupported())?;
                match param.exact_rest_mode() {
                    Some(M::None) => {
                        if param.rest || param.rest_value.is_some() {
                            return Err(unsupported().into());
                        }
                        if let Some(label) = param.label.as_deref() {
                            arm_labels.push(label);
                            spelling.push(encode_label_component(label));
                        } else {
                            if !arm_labels.is_empty() || pos_idx.is_some() || complete_idx.is_some() {
                                return Err(unsupported().into());
                            }
                            arm_fixed_pos += 1;
                            spelling.push("_".to_owned());
                        }
                    }
                    Some(M::Positional) => {
                        if !param.rest
                            || param.label.is_some()
                            || !matches!(param.rest_value, Some(R::Element | R::Lane | R::Unconstrained))
                            || pos_idx.is_some()
                            || complete_idx.is_some()
                            || !arm_labels.is_empty()
                        {
                            return Err(unsupported().into());
                        }
                        pos_idx = Some(idx_u16);
                        spelling.push("*".to_owned());
                    }
                    Some(M::Labeled) => {
                        if !param.rest
                            || param.label.is_some()
                            || !matches!(param.rest_value, Some(R::Element | R::Lane | R::Unconstrained))
                            || lab_idx.is_some()
                            || complete_idx.is_some()
                            || idx + 1 != parameters.len()
                        {
                            return Err(unsupported().into());
                        }
                        lab_idx = Some(idx_u16);
                        spelling.push("**".to_owned());
                    }
                    Some(M::Complete) => {
                        if !param.rest
                            || param.label.is_some()
                            || !matches!(param.rest_value, Some(R::Element | R::Lane | R::Unconstrained))
                            || pos_idx.is_some()
                            || lab_idx.is_some()
                            || complete_idx.is_some()
                            || idx + 1 != parameters.len()
                        {
                            return Err(unsupported().into());
                        }
                        complete_idx = Some(idx_u16);
                        spelling.push("***".to_owned());
                    }
                    _ => return Err(unsupported().into()),
                }
            }
            if arm_fixed_pos != fixed_pos_expected || arm_labels != fixed_label_strs {
                return Err(unsupported().into());
            }
            let mode = match (pos_idx, lab_idx, complete_idx) {
                (Some(param_index), None, None) if domain.positional_rest() && !domain.labeled_rest() => RestMode::Positional { param_index },
                (None, Some(param_index), None) if !domain.positional_rest() && domain.labeled_rest() => RestMode::Labeled { param_index },
                (Some(positional_param_index), Some(labeled_param_index), None) if domain.positional_rest() && domain.labeled_rest() => RestMode::Split {
                    positional_param_index,
                    labeled_param_index,
                },
                (None, None, Some(param_index)) if domain.positional_rest() && domain.labeled_rest() => RestMode::Complete { param_index },
                _ => return Err(unsupported().into()),
            };
            match &shared {
                Some((shared_mode, shared_spelling)) if *shared_mode == mode && *shared_spelling == spelling => {}
                Some(_) => return Err(unsupported().into()),
                None => shared = Some((mode, spelling)),
            }
        }
        let (mode, spelling) = shared.ok_or_else(unsupported)?;
        let fixed_count = u8::try_from(fixed.slots.len()).map_err(|_| unsupported())?;
        let positional_count = u8::try_from(fixed_pos_expected).map_err(|_| unsupported())?;
        let labels = fixed_label_strs.into_iter().map(|label| self.get_or_intern(label)).collect::<Vec<_>>();
        let selector = self.get_or_intern(&format!("{name}({})", spelling.join(",")));
        Ok(Signature::new_with_arity(
            selector,
            SignatureKind::Method(fixed_count),
            positional_count,
            Some(RestLayout::new(positional_count, labels.into_boxed_slice(), mode)),
        ))
    }

    fn nominal_route_head_arms(&mut self, head: ObjRef) -> PhResult<Vec<crate::typing::overlay::RuntimeSurfaceRouteArm>> {
        use crate::typing::overlay::{RuntimeCallableParameter, RuntimeOverlayTypeNode, RuntimeSurfaceRouteArm};
        use telos_type_meta::declaration::{CallableParameterRoleRef as Role, PublishedTypeSlot, RestContractRef, RestValueKindRef as R};
        let Some(crate::method::MethodRoute::Head { arms }) = self.heap.method(head).route.as_deref().cloned() else {
            return Ok(Vec::new());
        };
        let any_ref = self.runtime_typing_context.overlay.type_ref(RuntimeOverlayTypeNode::Special("Any".into()));
        let mut out = Vec::new();
        for arm_id in arms.into_iter().flatten() {
            let leaf = self.resolve_inherited_alias_leaf(arm_id, "proxy nominal route arm alias has no delegate")?;
            self.ensure_method_semantics(leaf)?;
            let Some(callable) = self.typing_registry.method_semantics.get(leaf) else {
                continue;
            };
            let Some((pool, rec)) = self
                .typing_registry
                .get_pool(callable.pool)
                .and_then(|loaded| loaded.bundle.callables.get(callable.record.0 as usize).map(|r| (callable.pool, r.clone())))
            else {
                continue;
            };
            if rec.generic_signature.is_some() {
                continue;
            }
            let PublishedTypeSlot::Known { form: return_form, .. } = rec.return_type else {
                continue;
            };
            let mut parameters = Vec::with_capacity(rec.parameters.len());
            let mut complete = true;
            for param in &rec.parameters {
                match param.role {
                    Some(Role::Positional | Role::Labeled) => {
                        let PublishedTypeSlot::Known { form, .. } = param.ty else {
                            complete = false;
                            break;
                        };
                        parameters.push(RuntimeCallableParameter {
                            label: param.external_label.clone(),
                            ty: RuntimeTypeRef::Base { pool, node: form },
                            rest: false,
                            rest_mode: None,
                            rest_value: None,
                        });
                    }
                    Some(Role::Rest { mode, ref contract }) => {
                        let (ty, rest_value) = match contract {
                            RestContractRef::Unconstrained => (any_ref, R::Unconstrained),
                            RestContractRef::Element(PublishedTypeSlot::Known { form, .. }) => (RuntimeTypeRef::Base { pool, node: *form }, R::Element),
                            RestContractRef::Lane(node) => (RuntimeTypeRef::Base { pool, node: *node }, R::Lane),
                            _ => {
                                complete = false;
                                break;
                            }
                        };
                        parameters.push(RuntimeCallableParameter {
                            label: param.external_label.clone(),
                            ty,
                            rest: true,
                            rest_mode: Some(mode),
                            rest_value: Some(rest_value),
                        });
                    }
                    _ => {
                        complete = false;
                        break;
                    }
                }
            }
            if !complete {
                continue;
            }
            let signature = self.runtime_typing_context.overlay.type_ref(RuntimeOverlayTypeNode::Callable {
                parameters: parameters.into_boxed_slice(),
                return_type: RuntimeTypeRef::Base { pool, node: return_form },
            });
            out.push(RuntimeSurfaceRouteArm {
                signature,
                is_final: false,
                routable: true,
            });
        }
        Ok(out)
    }

    /// Materialize the complete fixed, monomorphic nominal overload family
    /// as source-owned contracts. A generated stub has no single callable
    /// record for a route head. Nested interception must admit the whole arm
    /// on that stub, not select a body on its hidden target or union lanes.
    /// Generic and rest families retain their existing representation until
    /// their binders and symbolic domains can be preserved here as well.
    fn nominal_fixed_proxy_arms(
        &mut self,
        head: ObjRef,
        surface: RuntimeTypeRef,
        require_fixed_map: bool,
    ) -> PhResult<Option<Box<[crate::typing::overlay::RuntimeSurfaceRouteArm]>>> {
        use crate::typing::overlay::{RuntimeCallableParameter, RuntimeOverlayTypeNode, RuntimeSurfaceRouteArm};
        use telos_common::selector::{Selector, SelectorKind, SelectorSlot};
        if self.heap.method(head).signature.rest.is_some() {
            return Ok(None);
        }
        let candidates = match self.heap.method(head).route.as_deref().cloned() {
            Some(crate::method::MethodRoute::Head { arms }) => {
                let Some(candidates) = arms.into_iter().collect::<Option<Vec<_>>>() else {
                    return Ok(None);
                };
                candidates
            }
            // Preserve the existing ordinary-proxy path. A fixed map also
            // needs singleton declaration families to be represented.
            None if require_fixed_map => vec![head],
            _ => return Ok(None),
        };
        let Ok(selector) = Selector::try_decode_exact(self.resolve_symbol(self.heap.method(head).signature.selector)) else {
            return Ok(None);
        };
        if !matches!(selector.kind, SelectorKind::Method) {
            return Ok(None);
        }
        let receiver_type = self.surface_receiver_type(surface);
        let mut out = Vec::with_capacity(candidates.len());
        for &arm in &candidates {
            let leaf = self.resolve_inherited_alias_leaf(arm, "proxy nominal route arm alias has no delegate")?;
            self.ensure_method_semantics(leaf)?;
            // C::Surface owns public declarations, not private members
            // merely visible to the creator or a target-specific method.
            if require_fixed_map && self.heap.method(leaf).visibility != MemberVisibility::Public {
                return Ok(None);
            }
            let Some(record) = self
                .typing_registry
                .method_semantics
                .get(leaf)
                .and_then(|callable| self.typing_registry.get_pool(callable.pool)?.bundle.callables.get(callable.record.0 as usize))
            else {
                return Ok(None);
            };
            if record.generic_signature.is_some() || self.heap.method(leaf).signature.rest.is_some() {
                return Ok(None);
            }
            let is_final = record.is_final.unwrap_or(false);
            let environment_id = crate::primitive::route_reflection::route_arm_environment_with_receiver(
                self,
                &candidates,
                arm,
                &[],
                Some(receiver_type),
                "nominal proxy publication",
            )?;
            let environment = self
                .runtime_type_environments
                .get(environment_id)
                .cloned()
                .ok_or_else(|| RuntimeError::Internal("nominal proxy publication has no arm environment".into()))?;
            let Some(templates) = crate::typing::arm_contract::argument_templates(self, leaf, &selector, selector.slots.len(), false)? else {
                return Ok(None);
            };
            let Some(result_template) = crate::primitive::route_reflection::arm_result_template(self, leaf) else {
                return Ok(None);
            };
            let ground = |vm: &mut VM, ty| {
                crate::typing::environment::instantiate_ground_type_recipe(
                    RuntimeTypeRecipe::Template(ty),
                    &environment,
                    &mut vm.runtime_typing_context,
                    &vm.typing_registry,
                )
            };
            let Some(lanes) = templates.fixed.into_iter().map(|ty| ground(self, ty?)).collect::<Option<Vec<_>>>() else {
                return Ok(None);
            };
            let Some(result) = ground(self, result_template) else { return Ok(None) };
            let parameters = selector
                .slots
                .iter()
                .zip(lanes)
                .map(|(slot, ty)| RuntimeCallableParameter {
                    label: match slot {
                        SelectorSlot::Positional => None,
                        SelectorSlot::Label(label) => Some(label.as_str().into()),
                    },
                    ty,
                    rest: false,
                    rest_mode: None,
                    rest_value: None,
                })
                .collect();
            let signature = self.runtime_typing_context.overlay.type_ref(RuntimeOverlayTypeNode::Callable {
                parameters,
                return_type: result,
            });
            // Never publish a partial or unbound family as exact evidence.
            let Some(signature) = crate::typing::environment::instantiate_ground_type_recipe(
                RuntimeTypeRecipe::Closed(signature),
                &RuntimeTypeEnvironment::new(Vec::new()),
                &mut self.runtime_typing_context,
                &self.typing_registry,
            ) else {
                return Ok(None);
            };
            out.push(RuntimeSurfaceRouteArm {
                signature,
                is_final,
                routable: true,
            });
        }
        Ok((!out.is_empty()).then(|| out.into_boxed_slice()))
    }

    /// Maps each fixed lane independently, preserving labels and arm order.
    /// Commit only the complete mapped family. Nonidentity rest mapping is
    /// not admitted by this fixed-lane implementation.
    pub(super) fn map_structural_proxy_argument_arms(
        &mut self,
        arms: &mut [crate::typing::overlay::RuntimeSurfaceRouteArm],
        argument_map: RuntimeTypeRef,
    ) -> PhResult<()> {
        use crate::typing::overlay::{RuntimeOverlayTypeNode as Node, RuntimeStaticArgument};
        let mut mapped = Vec::with_capacity(arms.len());
        for arm in arms.iter() {
            let (mut parameters, return_type) =
                crate::typing::environment::runtime_surface_callable_parts(arm.signature, &self.runtime_typing_context, &self.typing_registry)
                    .ok_or_else(|| RuntimeError::NotAllowed("argument-mapped proxy has an unreifiable source arm".into()))?;
            for parameter in parameters.iter_mut() {
                if parameter.rest || parameter.rest_value.is_some() || parameter.exact_rest_mode() != Some(telos_type_meta::declaration::RestModeRef::None) {
                    return Err(RuntimeError::NotAllowed("nonidentity argument mapping requires fixed lanes".into()).into());
                }
                let applied = self.runtime_typing_context.overlay.type_ref(Node::Applied {
                    origin: argument_map,
                    arguments: Box::new([RuntimeStaticArgument::Term(parameter.ty)]),
                });
                parameter.ty = crate::typing::environment::instantiate_ground_type_recipe(
                    RuntimeTypeRecipe::Closed(applied),
                    &RuntimeTypeEnvironment::new(Vec::new()),
                    &mut self.runtime_typing_context,
                    &self.typing_registry,
                )
                .ok_or_else(|| RuntimeError::NotAllowed("argument-mapped proxy lane cannot be grounded".into()))?;
            }
            let signature = self.runtime_typing_context.overlay.type_ref(Node::Callable { parameters, return_type });
            mapped.push(crate::typing::overlay::RuntimeSurfaceRouteArm { signature, ..*arm });
        }
        arms.copy_from_slice(&mapped);
        Ok(())
    }

    /// Maps the result of each source-owned callable without changing its
    /// parameters, lane roles, or flags. Used by exact and symbolic stubs.
    pub(super) fn map_structural_proxy_result_arms(
        &mut self,
        arms: &mut [crate::typing::overlay::RuntimeSurfaceRouteArm],
        result_map: RuntimeTypeRef,
    ) -> PhResult<()> {
        use crate::typing::overlay::{RuntimeOverlayTypeNode as Node, RuntimeStaticArgument};
        for arm in arms {
            let (parameters, source_result) =
                crate::typing::environment::runtime_surface_callable_parts(arm.signature, &self.runtime_typing_context, &self.typing_registry)
                    .ok_or_else(|| RuntimeError::NotAllowed("structural transforming proxy has an unreifiable source arm".into()))?;
            let applied = self.runtime_typing_context.overlay.type_ref(Node::Applied {
                origin: result_map,
                arguments: Box::new([RuntimeStaticArgument::Term(source_result)]),
            });
            let return_type = crate::typing::environment::normalize_type_preserving_unbound(applied, &mut self.runtime_typing_context, &self.typing_registry)
                .ok_or_else(|| RuntimeError::NotAllowed("structural transforming proxy result contract cannot be normalized".into()))?;
            arm.signature = self.runtime_typing_context.overlay.type_ref(Node::Callable { parameters, return_type });
        }
        Ok(())
    }

    /// Two distinct source arms must not collapse to the same exposed domain.
    /// Even if their result types agree, choosing one source identity would
    /// manufacture mapping provenance. This fixed-slice check does not claim
    /// global overlap/meet coherence for arbitrary mapped families.
    fn verify_distinct_fixed_mapped_domains(&self, exposed: &[crate::typing::overlay::RuntimeSurfaceRouteArm]) -> PhResult<()> {
        let parts = exposed
            .iter()
            .map(|arm| {
                crate::typing::environment::runtime_surface_callable_parts(arm.signature, &self.runtime_typing_context, &self.typing_registry)
                    .ok_or_else(|| RuntimeError::NotAllowed("mapped fixed arm has no callable contract".into()))
            })
            .collect::<Result<Vec<_>, _>>()?;
        for (i, (left, _)) in parts.iter().enumerate() {
            for (right, _) in parts.iter().skip(i + 1) {
                if left.len() == right.len()
                    && left.iter().zip(right).all(|(a, b)| {
                        a.label == b.label
                            && a.exact_rest_mode() == b.exact_rest_mode()
                            && crate::typing::identity::equivalent(&self.runtime_typing_context, &self.typing_registry, a.ty, b.ty)
                    })
                {
                    return Err(RuntimeError::NotAllowed("nonidentity argument mapping collapses distinct exposed arm domains".into()).into());
                }
            }
        }
        Ok(())
    }

    fn verify_mapped_arms_monotone(&self, exposed: &[crate::typing::overlay::RuntimeSurfaceRouteArm]) -> PhResult<()> {
        if exposed.len() <= 1 {
            return Ok(());
        }
        let is_subtype = |left, right| {
            crate::typing::identity::equivalent(&self.runtime_typing_context, &self.typing_registry, left, right)
                || crate::typing::relation::subtype(&self.runtime_typing_context, &self.typing_registry, &self.heap, left, right)
                    .unwrap_or_else(|| crate::typing::inspect::subtype(&self.runtime_typing_context, &self.typing_registry, &self.heap, left, right))
        };
        let parts = exposed
            .iter()
            .map(|arm| {
                crate::typing::environment::runtime_surface_callable_parts(arm.signature, &self.runtime_typing_context, &self.typing_registry)
                    .ok_or_else(|| RuntimeError::NotAllowed("mapped structural arm is not a reifiable callable".into()))
            })
            .collect::<Result<Vec<_>, _>>()?;
        for (i, (params_i, res_i)) in parts.iter().enumerate() {
            for (j, (params_j, res_j)) in parts.iter().enumerate() {
                if i == j || params_i.len() != params_j.len() {
                    continue;
                }
                let domain_refines = params_i.iter().zip(params_j.iter()).all(|(pi, pj)| {
                    pi.label == pj.label && pi.exact_rest_mode() == pj.exact_rest_mode() && pi.rest_value == pj.rest_value && is_subtype(pi.ty, pj.ty)
                });
                if domain_refines && !is_subtype(*res_i, *res_j) {
                    return Err(RuntimeError::NotAllowed("mapped structural proxy arms violate result monotonicity".into()).into());
                }
            }
        }
        Ok(())
    }

    /// Returns the generated proxy type for `key`, synthesizing it on a miss.
    fn proxy_type(&mut self, key: ProxyTypeKey, target_class: ClassId) -> PhResult<ClassId> {
        if let Some(class) = self.proxy_types.get(&key) {
            return Ok(*class);
        }
        let structural = key.mode != ProxySynthesisMode::Attenuating
            && crate::typing::environment::runtime_surface_row(key.surface, &self.runtime_typing_context, &self.typing_registry).is_some();
        if structural {
            let equivalent = |a, b| crate::typing::identity::equivalent(&self.runtime_typing_context, &self.typing_registry, a, b);
            if let Some((_, class)) = self.proxy_types.iter().find(|(existing, _)| {
                existing.mode == key.mode
                    && existing.shape == key.shape
                    && equivalent(existing.surface, key.surface)
                    && match (existing.argument_map, key.argument_map) {
                        (None, None) => true,
                        (Some(a), Some(b)) => equivalent(a, b),
                        _ => false,
                    }
                    && match (existing.transform, key.transform) {
                        (None, None) => true,
                        (Some(a), Some(b)) => equivalent(a, b),
                        _ => false,
                    }
            }) {
                return Ok(*class);
            }
        }
        let structural_row = if structural {
            crate::typing::environment::runtime_surface_row(key.surface, &self.runtime_typing_context, &self.typing_registry)
        } else {
            None
        };
        let mut rest_plans = std::collections::HashMap::new();
        if let Some(row) = structural_row.as_ref() {
            let entries = crate::typing::proxy_surface::certify_proxy_rest_entries(&mut self.runtime_typing_context, &self.typing_registry, row)
                .map_err(|error| RuntimeError::NotAllowed(format!("structural proxy rest publication is not certified: {error:?}")))?;
            for entry in entries.iter() {
                if !matches!(
                    (key.mode, key.transform),
                    (ProxySynthesisMode::Intercepting, None) | (ProxySynthesisMode::Transforming, Some(_))
                ) {
                    return Err(RuntimeError::NotAllowed("symbolic proxy mapping requires a valid transform mode and closed result map".into()).into());
                }
                let encoded = telos_common::selector::SurfaceRestDomain::Declared(entry.domain.clone()).encode();
                let symbol = self.get_or_intern(&encoded);
                if !key.shape.iter().any(|&(candidate, method)| candidate == symbol && method.is_none()) {
                    return Err(RuntimeError::NotAllowed("symbolic proxy cache key omits a required source domain".into()).into());
                }
                let signature = self.structural_proxy_rest_signature(entry)?;
                let mut exposed = entry.arms.iter().map(|arm| arm.arm).collect::<Vec<_>>();
                let effective_domains = entry.arms.iter().map(|arm| arm.effective_domain.clone()).collect::<Vec<_>>().into_boxed_slice();
                let source_rest_arms = if let Some(result_map) = key.transform {
                    let original = exposed.clone().into_boxed_slice();
                    self.map_structural_proxy_result_arms(&mut exposed, result_map)?;
                    // The symbolic declaration must still be fully ground
                    // after mapping; do not publish a deferred result recipe.
                    for arm in &exposed {
                        let ground = crate::typing::environment::instantiate_ground_type_recipe(
                            RuntimeTypeRecipe::Closed(arm.signature),
                            &RuntimeTypeEnvironment::new(Vec::new()),
                            &mut self.runtime_typing_context,
                            &self.typing_registry,
                        )
                        .ok_or_else(|| RuntimeError::NotAllowed("mapped symbolic rest arm is not ground".into()))?;
                        if !crate::typing::identity::equivalent(&self.runtime_typing_context, &self.typing_registry, arm.signature, ground) {
                            return Err(RuntimeError::NotAllowed("mapped symbolic rest arm changes under grounding".into()).into());
                        }
                    }
                    self.verify_mapped_arms_monotone(&exposed)?;
                    Some(original)
                } else {
                    None
                };
                rest_plans.insert(
                    symbol,
                    (signature, entry.clone(), effective_domains, exposed.into_boxed_slice(), source_rest_arms),
                );
            }
            // Exact source shadows must actually be published. A symbolic
            // fallback may not silently reopen a shadow omitted from the key.
            for exact in row.entries.iter().filter(|entry| !rest_plans.is_empty() && !entry.optional) {
                let selector = telos_common::selector::Selector::try_decode_exact(&exact.selector)
                    .map_err(|_| RuntimeError::NotAllowed("structural proxy source contains an invalid exact selector".into()))?;
                if rest_plans.values().any(|(_, entry, _, _, _)| entry.domain.contains(&selector)) {
                    let symbol = self.get_or_intern(&exact.selector);
                    if !key.shape.iter().any(|&(candidate, method)| candidate == symbol && method.is_none()) {
                        return Err(RuntimeError::NotAllowed("symbolic proxy cache key omits a required exact shadow".into()).into());
                    }
                }
            }
            // Reject unknown symbolic keys before publishing any methods.
            for &(symbol, method) in key.shape.iter() {
                if method.is_some() || (!rest_plans.contains_key(&symbol) && !telos_common::selector::is_canonical_exact_selector(self.resolve_symbol(symbol)))
                {
                    return Err(RuntimeError::NotAllowed("structural proxy key has an uncertified route".into()).into());
                }
            }
        }
        let target_name = if structural {
            "structural"
        } else {
            self.heap.class(target_class).name.as_str()
        };
        let name = match key.mode {
            ProxySynthesisMode::Intercepting => format!("Proxy<{}>", target_name),
            ProxySynthesisMode::Transforming => format!("TransformingProxy<{}>", target_name),
            ProxySynthesisMode::Attenuating => format!("Capability<{}>", target_name),
        };
        let object_class = self.universe.classes.object_class;
        let class = self.create_runtime_class_pair(&name, Some(object_class));
        let roots = self.stack.len();
        self.stack.push(Value::obj(class));
        let result: PhResult<ClassId> = (|| {
            let delivery = match key.mode {
                ProxySynthesisMode::Intercepting | ProxySynthesisMode::Transforming => ProxyStubDelivery::Intercept {
                    interceptor_slot: INTERCEPTOR_SLOT,
                },
                ProxySynthesisMode::Attenuating => ProxyStubDelivery::Forward,
            };
            let spec = Arc::new(ProxyStubRuntimeSpec {
                source_surface: key.surface,
                exposed_arms: None,
                fixed_source_arms: None,
                rest: None,
                source_binders: Box::new([]),
                delivery,
                target_slot: TARGET_SLOT,
            });
            {
                let generated = self.heap.class_mut(class);
                generated.field_count = match key.mode {
                    ProxySynthesisMode::Intercepting | ProxySynthesisMode::Transforming => 2,
                    ProxySynthesisMode::Attenuating => 1,
                };
                // A generated proxy type is closed: user code cannot subclass
                // it, and only the VM allocates its instances.
                generated.is_base = false;
                generated.native_repr = true;
            }
            for &(selector, target_method) in key.shape.iter() {
                if let Some((signature, entry, effective_domains, exposed, source_rest_arms)) = rest_plans.get(&selector) {
                    let mut stub = MethodObject::new(signature.clone(), MethodKind::ProxyStub, Some(class));
                    stub.visibility = MemberVisibility::Public;
                    stub.access_owner = None;
                    stub.origin = RuntimeAccessOrigin::none();
                    stub.proxy_stub = Some(Arc::new(ProxyStubRuntimeSpec {
                        exposed_arms: Some(exposed.clone()),
                        rest: Some(Box::new(ProxyRestStubSpec {
                            domain: entry.domain.clone(),
                            effective_domains: effective_domains.clone(),
                            source_arms: source_rest_arms.clone(),
                        })),
                        ..(*spec).clone()
                    }));
                    let method = self.heap.alloc(Object::Method(Box::new(stub)));
                    self.install_method_binding(class, signature.selector, method)?;
                    continue;
                }
                // Ensure canonical callable metadata is bound on the target entry
                // (including rest declarations and deferred-module classes) before
                // synthesizing the stub's caller-facing contract. Failure here
                // is a synthesis failure; silently dropping semantic metadata can
                // produce a proxy stub whose reflected/checked contract differs
                // from the source entry.
                let (source_callable, stub_result_override, source_binders) = if let Some(target_method) = target_method {
                    self.ensure_method_semantics(target_method)?;
                    let semantic_source_method =
                        self.resolve_inherited_alias_leaf(target_method, "generated proxy source inherited alias has no exact delegate")?;
                    if let (ProxySynthesisMode::Transforming, Some(result_map)) = (key.mode, key.transform)
                        && key.argument_map.is_none()
                        && matches!(self.heap.method(semantic_source_method).kind, MethodKind::RouteHead)
                    {
                        let mut nominal_arms = self.nominal_route_head_arms(semantic_source_method)?;
                        if nominal_arms.len() > 1 {
                            self.map_structural_proxy_result_arms(&mut nominal_arms, result_map)?;
                            self.verify_mapped_arms_monotone(&nominal_arms)?;
                        }
                    }
                    let mut source_binders = Vec::new();
                    if let Some(crate::method::MethodRoute::Head { arms }) = self.heap.method(semantic_source_method).route.as_deref().cloned() {
                        for arm_id in arms.into_iter().flatten() {
                            let arm_leaf = self.resolve_inherited_alias_leaf(arm_id, "proxy source route arm alias has no delegate")?;
                            self.ensure_method_semantics(arm_leaf)?;
                            if let Some(callable) = self.typing_registry.method_semantics.get(arm_leaf)
                                && let Some(record) = self
                                    .typing_registry
                                    .get_pool(callable.pool)
                                    .and_then(|loaded| loaded.bundle.callables.get(callable.record.0 as usize))
                            {
                                source_binders.push(record.callable.clone());
                            }
                        }
                    } else if matches!(self.heap.method(semantic_source_method).kind, MethodKind::ProxyStub)
                        && let Some(inner_spec) = self.heap.method(semantic_source_method).proxy_stub.as_ref()
                    {
                        source_binders.extend(inner_spec.source_binders.iter().cloned());
                    }
                    let source_callable = self.typing_registry.method_semantics.get(semantic_source_method);
                    let stub_result_override = match (key.mode, key.transform) {
                        (ProxySynthesisMode::Transforming, Some(result_map)) => {
                            crate::primitive::route_reflection::arm_result_template(self, semantic_source_method).map(|source_result| {
                                let applied = self
                                    .runtime_typing_context
                                    .overlay
                                    .type_ref(crate::typing::overlay::RuntimeOverlayTypeNode::Applied {
                                        origin: result_map,
                                        arguments: Box::new([crate::typing::overlay::RuntimeStaticArgument::Term(source_result)]),
                                    });
                                // Result templates may still contain method-local
                                // generic parameters. Normalize the closed result
                                // map application without erasing those free
                                // parameters to Dynamic.
                                crate::typing::environment::normalize_type_preserving_unbound(applied, &mut self.runtime_typing_context, &self.typing_registry)
                                    .unwrap_or(applied)
                            })
                        }
                        _ => self.typing_registry.method_semantics.result_override(semantic_source_method),
                    };
                    (source_callable, stub_result_override, source_binders.into_boxed_slice())
                } else {
                    (None, None, Vec::new().into_boxed_slice())
                };
                // Nominal overload stubs need the same complete, source-owned
                // exposed contracts as structural stubs when used as a nested
                // receiver. Keep generic/rest/attenuation paths separate.
                let nominal_exposed = if !structural && key.mode != ProxySynthesisMode::Attenuating {
                    if let Some(method) = target_method {
                        let leaf = self.resolve_inherited_alias_leaf(method, "generated proxy source inherited alias has no exact delegate")?;
                        let mut arms = if let Some(existing) = self
                            .heap
                            .method(leaf)
                            .proxy_stub
                            .as_ref()
                            .filter(|spec| spec.rest.is_none())
                            .and_then(|spec| spec.exposed_arms.clone())
                        {
                            Some(existing)
                        } else {
                            self.nominal_fixed_proxy_arms(leaf, key.surface, key.argument_map.is_some())?
                        };
                        let source = if key.argument_map.is_some() {
                            Some(
                                arms.clone()
                                    .ok_or_else(|| RuntimeError::NotAllowed("nonidentity nominal proxy requires a complete fixed source family".into()))?,
                            )
                        } else {
                            None
                        };
                        if let (Some(arms), ProxySynthesisMode::Transforming, Some(map)) = (&mut arms, key.mode, key.transform) {
                            if let Some(argument_map) = key.argument_map {
                                self.map_structural_proxy_argument_arms(arms, argument_map)?;
                                self.verify_distinct_fixed_mapped_domains(arms)?;
                            }
                            self.map_structural_proxy_result_arms(arms, map)?;
                            self.verify_mapped_arms_monotone(arms)?;
                        }
                        arms.map(|exposed| (exposed, source))
                    } else {
                        None
                    }
                } else {
                    None
                };
                if !structural && key.argument_map.is_some() && nominal_exposed.is_none() {
                    return Err(RuntimeError::NotAllowed("fixed nominal mapped route has no complete declared arm pair".into()).into());
                }
                let signature = if structural {
                    // Source exact selector authority includes physical arity
                    // and labels, even if the implementation is a rest method.
                    let text = self.resolve_symbol(selector);
                    let exact = telos_common::selector::Selector::try_decode_exact(text)
                        .map_err(|_| RuntimeError::Internal("structural proxy stub selector is not exact".into()))?;
                    let (_, _, kind) = crate::method::decode_selector(text);
                    let assigned = matches!(
                        exact.kind,
                        telos_common::selector::SelectorKind::Setter | telos_common::selector::SelectorKind::SubscriptSet
                    );
                    let positionals = exact
                        .slots
                        .iter()
                        .filter(|slot| matches!(slot, telos_common::selector::SelectorSlot::Positional))
                        .count();
                    let positional_arity = u8::try_from(positionals + usize::from(assigned))
                        .map_err(|_| RuntimeError::NotAllowed("structural proxy source exceeds the exact stub arity limit".into()))?;
                    crate::method::Signature::new(selector, kind, positional_arity)
                } else {
                    self.heap
                        .method(target_method.ok_or_else(|| RuntimeError::Internal("nominal proxy route lost its source method".into()))?)
                        .signature
                        .clone()
                };
                let mut stub = MethodObject::new(signature, MethodKind::ProxyStub, Some(class));
                stub.visibility = MemberVisibility::Public;
                stub.access_owner = None;
                stub.origin = RuntimeAccessOrigin::none();
                stub.proxy_stub = Some(if let Some(row) = structural_row.as_ref() {
                    let selector_text = self.resolve_symbol(selector).to_owned();
                    let entry = row
                        .entries
                        .iter()
                        .find(|entry| entry.selector.as_ref() == selector_text.as_str() && !entry.optional)
                        .ok_or_else(|| RuntimeError::Internal("structural proxy stub has no required source entry".into()))?;
                    let mut arms = entry.arms.iter().filter(|arm| arm.routable).copied().collect::<Vec<_>>();
                    if arms.is_empty() {
                        return Err(RuntimeError::Internal("structural proxy stub has no routable source arm".into()).into());
                    }
                    let fixed_source_arms = key.argument_map.map(|_| arms.clone().into_boxed_slice());
                    if let (ProxySynthesisMode::Transforming, Some(result_map)) = (key.mode, key.transform) {
                        if let Some(argument_map) = key.argument_map {
                            self.map_structural_proxy_argument_arms(&mut arms, argument_map)?;
                            self.verify_distinct_fixed_mapped_domains(&arms)?;
                        }
                        self.map_structural_proxy_result_arms(&mut arms, result_map)?;
                        self.verify_mapped_arms_monotone(&arms)?;
                    }
                    Arc::new(ProxyStubRuntimeSpec {
                        exposed_arms: Some(arms.into_boxed_slice()),
                        fixed_source_arms,
                        source_binders,
                        ..(*spec).clone()
                    })
                } else if let Some((arms, fixed_source_arms)) = nominal_exposed {
                    Arc::new(ProxyStubRuntimeSpec {
                        exposed_arms: Some(arms),
                        fixed_source_arms,
                        source_binders,
                        ..(*spec).clone()
                    })
                } else if !source_binders.is_empty() {
                    Arc::new(ProxyStubRuntimeSpec {
                        source_binders,
                        ..(*spec).clone()
                    })
                } else {
                    Arc::clone(&spec)
                });
                let stub = self.heap.alloc(Object::Method(Box::new(stub)));
                if let Some(callable) = source_callable {
                    self.typing_registry.method_semantics.insert_if_consistent(stub, callable).map_err(|existing| {
                        RuntimeError::Internal(format!(
                            "generated proxy stub {stub:?} has conflicting callable metadata {existing:?}; source entry requires {callable:?}"
                        ))
                    })?;
                }
                if let Some(result_override) = stub_result_override {
                    self.typing_registry.method_semantics.insert_result_override(stub, result_override);
                }
                self.install_method_binding(class, selector, stub)?;
            }
            self.finalize_class_base_names(class);
            Ok(class)
        })();
        self.truncate_native_roots(roots);
        let class = result?;
        self.proxy_types.insert(key, class);
        Ok(class)
    }

    /// Creation evidence and creator authority of the send that called the
    /// Universe creation member whose internal native is active.
    ///
    /// The active frame is the Universe member's own, and the frame below
    /// it issued the creating send as its previous instruction. The evidence
    /// is read from that exact instruction and the authority is that frame's.
    /// `None` means the send carries no creation evidence, for example when
    /// the member was reached through reflection.
    pub(crate) fn proxy_creation_site(
        &self,
    ) -> Option<(
        Arc<ExecutableProxyCreationSpec>,
        (Option<ClassId>, RuntimeAccessOrigin),
        RuntimeTypeEnvironmentId,
        ObjRef,
    )> {
        let frame = self.frames.len().checked_sub(2).and_then(|index| self.frames.get(index))?;
        let closure = self.heap.closure(frame.closure);
        let spec = closure.callable.chunk.proxy_creation_site_at(frame.ip.checked_sub(1)?)?.clone();
        Some((
            spec,
            (closure.lexical_class, self.access_origin_for_module(closure.module)),
            frame.type_environment,
            frame.closure,
        ))
    }

    /// Synthesizes a proxy over `target`.
    ///
    /// The stub shape comes from the promised surface, never from the
    /// target's method dictionary (PROXY-SHAPE-FROM-S). `only` is the selector
    /// set of a structural surface certified at the creating site. When a
    /// generic wrapper leaves that surface symbolic until runtime, the same
    /// finite required/routable exact and declared-domain key set is recovered from the grounded
    /// runtime surface row. Otherwise a reified nominal surface or an
    /// already-generated proxy class supplies the finite shape. With none of
    /// those authorities, creation fails closed.
    ///
    /// `surface` is also the exact source `S` interception reports. Ordinary
    /// `Proxy<S, T, I>` therefore preserves a provided structural runtime type
    /// form even when `only` supplies its selector set. Substituting the
    /// target's exact runtime type here would widen handler authority and make
    /// generated proxy identity/reflection depend on `T` instead of `S`.
    /// Attenuation, which has no runtime `S` argument, retains its existing
    /// target-type stand-in. `handler` is the witness the creating site proved
    /// for the interceptor; an intercepting or transforming proxy without one
    /// fails closed.
    /// The creator's authority is captured in the instance (PROXY-AUTHORITY).
    pub(crate) fn synthesize_proxy(
        &mut self,
        target: Value,
        interceptor: Option<(Value, Arc<GeneratedProxyHandler>)>,
        transform: Option<ProxyTransformInputs<'_>>,
        surface: Option<RuntimeTypeRef>,
        only: Option<&[Symbol]>,
        authority: (Option<ClassId>, RuntimeAccessOrigin),
    ) -> PhResult<Value> {
        let mode = match (&interceptor, &transform) {
            (Some(_), Some(_)) => ProxySynthesisMode::Transforming,
            (Some(_), None) => ProxySynthesisMode::Intercepting,
            (None, None) => ProxySynthesisMode::Attenuating,
            (None, Some(_)) => {
                return Err(RuntimeError::Internal("a transforming proxy requires a transformer".into()).into());
            }
        };
        let (interceptor, handler) = interceptor.map_or((None, None), |(value, handler)| (Some(value), Some(handler)));
        // A generic wrapper can carry structural S only at runtime, so the
        // creating send has no compile-time selector evidence. Grounded
        // runtime surface metadata already contains the same required/routable
        // row used by lowering; recover that finite authority here rather than
        // widening to the target's method dictionary.
        let runtime_scope = if mode != ProxySynthesisMode::Attenuating {
            surface
                .and_then(|surface| crate::typing::inspect::structural_surface_proxy_scope(&self.runtime_typing_context, &self.typing_registry, surface))
                .map(|selectors| {
                    selectors
                        .iter()
                        .filter(|selector| !crate::modules::semantic_lowering::RESERVED_ROOT_SELECTORS.contains(&selector.as_ref()))
                        .map(|selector| self.get_or_intern(selector))
                        .collect::<Vec<_>>()
                })
        } else {
            None
        };
        if let (Some(projected), Some(grounded)) = (only, runtime_scope.as_deref()) {
            let canonical_scope = |selectors: &[Symbol]| {
                let mut names = selectors
                    .iter()
                    .map(|&symbol| self.resolve_symbol(symbol))
                    .filter(|text| {
                        !crate::modules::semantic_lowering::RESERVED_ROOT_SELECTORS.contains(text)
                            && !crate::modules::semantic_lowering::is_initializer_body_selector(text)
                    })
                    .collect::<Vec<_>>();
                names.sort_unstable();
                names.dedup();
                names
            };
            if canonical_scope(projected) != canonical_scope(grounded) {
                return Err(RuntimeError::NotAllowed("projected proxy selector scope disagrees with grounded source surface".into()).into());
            }
        }
        let only = runtime_scope.as_deref().or(only);
        if runtime_scope.is_some()
            && surface
                .is_some_and(|source| crate::typing::environment::runtime_surface_row(source, &self.runtime_typing_context, &self.typing_registry).is_none())
        {
            return Err(RuntimeError::NotAllowed("structural proxy source contract cannot be fully reified".into()).into());
        }

        let (transform, law, argument_map) = match transform {
            Some((creation, creator_env, law, argument_map)) => {
                let recipe = creation
                    .transform
                    .ok_or_else(|| RuntimeError::Message("Proxy.transforming has no compiler-certified closed transform at this call site".into()))?;
                let env = self
                    .runtime_type_environments
                    .get(creator_env)
                    .cloned()
                    .ok_or_else(|| RuntimeError::Internal("missing creator runtime type environment".into()))?;
                let resolved =
                    crate::typing::environment::instantiate_ground_type_recipe(recipe, &env, &mut self.runtime_typing_context, &self.typing_registry)
                        .ok_or_else(|| RuntimeError::Message("Proxy.transforming could not ground its result transform at this call site".into()))?;
                let argument_map = argument_map
                    .map(|map| {
                        crate::typing::environment::instantiate_ground_type_recipe(
                            RuntimeTypeRecipe::Closed(map),
                            &RuntimeTypeEnvironment::new(Vec::new()),
                            &mut self.runtime_typing_context,
                            &self.typing_registry,
                        )
                        .ok_or_else(|| RuntimeError::NotAllowed("transforming proxy argument map cannot be grounded".into()))
                    })
                    .transpose()?;
                if creation.argument_map_identity == argument_map.is_some() {
                    return Err(RuntimeError::Internal("proxy argument map disagrees with certified identity flag".into()).into());
                }
                (Some(resolved), Some(law), argument_map)
            }
            None => (None, None, None),
        };
        if let (Some(interceptor), Some(handler)) = (interceptor, handler.as_ref()) {
            self.check_generated_proxy_handler(interceptor, handler)?;
        }
        let roots = self.stack.len();
        self.stack.push(target);
        if let Some(interceptor) = interceptor {
            self.stack.push(interceptor);
        }
        let result: PhResult<Value> = (|| {
            let nominal_surface =
                surface.and_then(|surface| crate::typing::inspect::surface_origin_class(&self.runtime_typing_context, &self.typing_registry, surface));
            let generated_target_class = self.generated_proxy_source_surface(target).map(|_| target.class(self));
            let shape_class = match (only, nominal_surface, generated_target_class) {
                // A structural `S`: its certified selectors are looked up on
                // the target, which the creating site proved satisfies `S`.
                (Some(_), _, _) => target.class(self),
                (None, Some(class), _) => class,
                // PROXY-STACK-MAPPED: a layer over an existing generated proxy
                // (such as a transforming proxy whose static type is a symbolic
                // `TransformedSurface`) sees only that inner proxy's exposed
                // generated stub class.
                (None, None, Some(proxy_class)) => proxy_class,
                (None, None, None) => {
                    return Err(RuntimeError::Message(
                        "generated proxy creation has no static surface: neither certified creation evidence nor a reified nominal surface".into(),
                    )
                    .into());
                }
            };
            let surface = match (only, nominal_surface, generated_target_class, surface) {
                // Ordinary and transforming Proxy must retain structural S as
                // the source-surface identity even when selector evidence
                // shapes the generated stubs. The checked creating send has
                // already proved T <: S under the creator's viewer. Do not
                // re-run that proof here under the Universe native frame's
                // viewer; live interception performs its own boundary checks.
                (Some(_), _, _, Some(surface)) if mode != ProxySynthesisMode::Attenuating => surface,
                // Attenuation has no runtime S argument.
                (Some(_), _, _, _) | (None, _, _, None) => crate::typing::reify::runtime_type_of_value(self, target),
                (None, None, Some(proxy_class), Some(_)) => self
                    .runtime_typing_context
                    .overlay
                    .type_ref(crate::typing::overlay::RuntimeOverlayTypeNode::Nominal { class: proxy_class }),
                // A reified nominal S is the same statically proven
                // creation contract. Its class is used above to synthesize the
                // stub shape; do not re-run T <: S as a runtime membership
                // check after the creator-view proof has already succeeded.
                (None, Some(_), _, Some(surface)) => surface,
                (None, None, None, Some(_)) => unreachable!("rejected when resolving shape_class"),
            };
            if argument_map.is_some()
                && let Some(row) = crate::typing::environment::runtime_surface_row(surface, &self.runtime_typing_context, &self.typing_registry)
            {
                if row.is_recursive || row.rest_entries.iter().any(|entry| !entry.optional) {
                    return Err(RuntimeError::NotAllowed("nonidentity argument mapping does not yet support recursive or rest sources".into()).into());
                }
                for entry in row.entries.iter().filter(|entry| !entry.optional) {
                    for arm in entry.arms.iter().filter(|arm| arm.routable) {
                        if crate::typing::environment::instantiate_ground_type_recipe(
                            RuntimeTypeRecipe::Closed(arm.signature),
                            &RuntimeTypeEnvironment::new(Vec::new()),
                            &mut self.runtime_typing_context,
                            &self.typing_registry,
                        )
                        .is_none()
                        {
                            return Err(RuntimeError::NotAllowed("nonidentity argument mapping requires ground source arms".into()).into());
                        }
                    }
                }
            } else if argument_map.is_some() && (nominal_surface.is_none() || only.is_some()) {
                // Do not acquire a nominal family from the target's method
                // dictionary or from an ungrounded transformed alias.
                return Err(RuntimeError::NotAllowed("nonidentity argument mapping requires a reified fixed source declaration".into()).into());
            }
            let target_class = shape_class;
            let (access_class, access_origin) = authority;
            let rest = if mode != ProxySynthesisMode::Attenuating {
                self.certify_structural_proxy_rest(target, surface, access_origin)?
            } else {
                Box::new([])
            };
            let mut symbolic_keys = Vec::with_capacity(rest.len());
            if !rest.is_empty() {
                if mode == ProxySynthesisMode::Transforming && transform.is_none() {
                    return Err(RuntimeError::NotAllowed("symbolic proxy mapping requires a closed result map".into()).into());
                }
                // A generated target is eligible only through the same full
                // source coverage proof. Its exposed stubs, never its hidden
                // target, supply the independently selected target contract.
                let required = only.ok_or_else(|| RuntimeError::NotAllowed("symbolic proxy creation has no certified source scope".into()))?;
                for entry in rest.iter() {
                    // Preflight supported layout even on cache hits; target
                    // coverage above is checked for every individual instance.
                    self.structural_proxy_rest_signature(entry)?;
                    let encoded = telos_common::selector::SurfaceRestDomain::Declared(entry.domain.clone()).encode();
                    let symbol = self.get_or_intern(&encoded);
                    if !required.contains(&symbol) {
                        return Err(RuntimeError::NotAllowed("symbolic proxy creation omits a required source domain".into()).into());
                    }
                    symbolic_keys.push(symbol);
                }
            }
            let shape = if mode == ProxySynthesisMode::Attenuating {
                // Attenuation currently certifies exact selectors only. Resolve
                // each certified selector in the same captured world and reject
                // a rest implementation rather than copying its broader
                // signature into a generated stub. Do not scan other methods.
                let required = only.ok_or_else(|| RuntimeError::NotAllowed("Capability.attenuate requires certified exact selectors".into()))?;
                let capture = self.capture_dispatch_world();
                let mut shape = Vec::with_capacity(required.len());
                for &selector in required {
                    let text = self.resolve_symbol(selector);
                    if !telos_common::selector::is_canonical_exact_selector(text)
                        || crate::modules::semantic_lowering::RESERVED_ROOT_SELECTORS.contains(&text)
                        || crate::modules::semantic_lowering::is_initializer_body_selector(text)
                    {
                        return Err(RuntimeError::NotAllowed("Capability.attenuate received invalid exact-selector evidence".into()).into());
                    }
                    let (binding, _) = capture
                        .world()
                        .lookup_method_with_definer(&self.heap, shape_class, selector)
                        .ok_or_else(|| RuntimeError::NotAllowed("Capability.attenuate could not synthesize a certified required selector".into()))?;
                    let method = binding.head();
                    if self.heap.method(method).signature.rest.is_some() {
                        return Err(RuntimeError::NotAllowed("Capability.attenuate cannot widen an exact selector into a rest stub".into()).into());
                    }
                    self.authorize_method_access_as(method, access_class, access_origin)?;
                    shape.push((selector, method));
                }
                shape.into_boxed_slice()
            } else if let Some(required) = only {
                let exact = required
                    .iter()
                    .copied()
                    .filter(|selector| !symbolic_keys.contains(selector))
                    .collect::<Vec<_>>();
                self.structural_proxy_stub_shape(shape_class, access_class, access_origin, &exact)?
            } else {
                self.proxy_stub_shape(shape_class, access_class, access_origin)
            };
            let structural = mode != ProxySynthesisMode::Attenuating
                && crate::typing::environment::runtime_surface_row(surface, &self.runtime_typing_context, &self.typing_registry).is_some();
            let shape = if argument_map.is_some() && !structural {
                shape
                    .iter()
                    .copied()
                    .filter(|(_, method)| self.heap.method(*method).visibility == MemberVisibility::Public)
                    .collect::<Vec<_>>()
                    .into_boxed_slice()
            } else {
                shape
            };
            let mut key_shape = shape
                .iter()
                .map(|&(selector, method)| (selector, (!structural).then_some(method)))
                .chain(symbolic_keys.into_iter().map(|selector| (selector, None)))
                .collect::<Vec<_>>();
            if structural {
                key_shape.sort_by(|(left, _), (right, _)| self.resolve_symbol(*left).cmp(self.resolve_symbol(*right)));
                key_shape.dedup();
            }
            let key = ProxyTypeKey {
                surface,
                mode,
                transform,
                argument_map,
                shape: key_shape.into_boxed_slice(),
            };
            let class = self.proxy_type(key, target_class)?;
            let transform_state = if mode == ProxySynthesisMode::Transforming {
                let handler = handler
                    .as_ref()
                    .ok_or_else(|| RuntimeError::Internal("generated transforming proxy instance has no exact handler".into()))?;
                let law = law
                    .clone()
                    .ok_or_else(|| RuntimeError::Internal("generated transforming proxy instance has no mapped-result law".into()))?;
                let result_map = transform.ok_or_else(|| RuntimeError::Internal("generated transforming proxy instance has no certified result map".into()))?;
                let exposed_surface = self
                    .runtime_typing_context
                    .overlay
                    .type_ref(crate::typing::overlay::RuntimeOverlayTypeNode::Nominal { class });
                let law_environment =
                    RuntimeTypeEnvironment::new(vec![(law.result_map_parameter.clone(), result_map), (law.surface_parameter.clone(), surface)]);
                Some(Arc::new(ProxyTransformSpec {
                    source_surface: surface,
                    exposed_surface,
                    result_map,
                    argument_map,
                    handler: Arc::clone(handler),
                    mapped_result: law.mapped_result,
                    arm_parameter: law.arm_parameter,
                    law_environment,
                }))
            } else {
                None
            };
            let state = Arc::new(ProxyInstanceRuntimeState {
                source_surface: surface,
                access_class,
                access_origin,
                handler: handler.clone(),
                transform: transform_state,
            });
            let mut instance = InstanceObject::new(class, self.heap.class(class).field_count);
            instance.proxy_state = Some(state);
            instance.slots[usize::from(TARGET_SLOT)] = target;
            if let Some(interceptor) = interceptor {
                instance.slots[usize::from(INTERCEPTOR_SLOT)] = interceptor;
            }
            Ok(Value::obj(self.heap.alloc(Object::Instance(instance))))
        })();
        self.truncate_native_roots(roots);
        result
    }

    /// Checks that the creation-frame witness is the very callable the
    /// compiler selected for `interceptor` in the current dispatch world.
    fn check_generated_proxy_handler(&mut self, interceptor: Value, handler: &GeneratedProxyHandler) -> PhResult<()> {
        let Some(callable) = handler.callable.as_ref() else {
            return Ok(());
        };
        let capture = self.capture_dispatch_world();
        let binding = self.resolve_conformance_method_in_world(callable, &callable.selector, interceptor, &capture)?;
        if binding.head() != handler.witness.method {
            return Err(RuntimeError::Internal("generated proxy handler witness is not the compiler-selected handler callable".into()).into());
        }
        Ok(())
    }

    /// Runs one generated proxy stub.
    ///
    /// The receiver and its `arity` arguments are the top stack window. An
    /// intercepting stub captures the call and delivers it to the interceptor;
    /// a forwarding stub performs the ordinary target send. Either way the
    /// window is replaced by the result, as a returning native would.
    pub(crate) fn activate_proxy_stub(
        &mut self,
        method: ObjRef,
        receiver_idx: usize,
        arity: usize,
        selector: Symbol,
        send_site: Option<crate::chunk::ExecutableSendSite>,
        checked_return: Option<crate::frame::CheckedReturnBoundary>,
        caller_environment: RuntimeTypeEnvironmentId,
    ) -> VmDriveResult<()> {
        crate::vm_counter!(self, interception.proxy_stub_entries);
        let checked_return = match checked_return {
            Some(boundary) => Some(boundary),
            None => self.prepare_checked_return_boundary(selector, send_site.as_ref())?,
        };
        // Interception may complete after the initiating caller frame is no
        // longer current (the handler can be in another module). Preserve the
        // checked boundary's lexical viewer now instead of reconstructing it
        // from whatever frame happens to finish the handler.
        let site_viewer_module = checked_return.as_ref().and_then(|boundary| boundary.viewer_module);
        let spec = self
            .heap
            .method(method)
            .proxy_stub
            .clone()
            .ok_or_else(|| RuntimeError::Internal("ProxyStub method has no typed interception runtime metadata".into()))?;
        let receiver = self.stack[receiver_idx];
        let (slots, state) = match receiver.as_obj().and_then(|id| self.heap.try_get(id)) {
            Some(Object::Instance(instance)) => {
                if self.heap.method(method).holder != Some(instance.class) {
                    return Err(RuntimeError::NotAllowed("proxy stub receiver does not belong to its generated class".into()).into());
                }
                let state = instance
                    .proxy_state
                    .clone()
                    .ok_or_else(|| RuntimeError::Internal("generated proxy instance is missing runtime state".into()))?;
                (instance.slots.clone(), state)
            }
            _ => return Err(RuntimeError::Internal("proxy stub activated on a receiver that is not a generated proxy".into()).into()),
        };
        if !crate::typing::identity::equivalent(&self.runtime_typing_context, &self.typing_registry, state.source_surface, spec.source_surface) {
            return Err(RuntimeError::NotAllowed("proxy stub source contract disagrees with its instance".into()).into());
        }
        let slot = |index: u16| {
            slots
                .get(usize::from(index))
                .copied()
                .ok_or_else(|| RuntimeError::Internal("generated proxy is missing a hidden slot".into()))
        };
        let target = slot(spec.target_slot)?;
        let pre_specialized_arms = if let Some(rest) = spec.rest.as_ref() {
            let exact = telos_common::selector::Selector::try_decode_exact(self.resolve_symbol(selector))
                .map_err(|_| RuntimeError::NotAllowed("symbolic proxy activation requires an exact selector".into()))?;
            if exact.slots.len() != arity || receiver_idx.checked_add(1).and_then(|start| start.checked_add(arity)) != Some(self.stack.len()) {
                return Err(RuntimeError::NotAllowed("symbolic proxy activation has an invalid raw argument window".into()).into());
            }
            if !matches!(spec.delivery, ProxyStubDelivery::Intercept { .. }) || state.transform.is_some() != rest.source_arms.is_some() {
                return Err(RuntimeError::NotAllowed("symbolic proxy activation disagrees with its published mapping".into()).into());
            }
            if state.transform.is_some() {
                let (exposed, source) = self
                    .structural_proxy_stub_arm_pairs(method, &exact)?
                    .ok_or_else(|| RuntimeError::NotAllowed("symbolic transforming proxy activation has no source arms".into()))?;
                if exposed.is_empty() {
                    return Err(RuntimeError::NotAllowed("symbolic proxy activation is outside its source declaration".into()).into());
                }
                Some((None, Some((exposed, source))))
            } else {
                let arms = self
                    .structural_proxy_stub_arms(method, &exact)?
                    .ok_or_else(|| RuntimeError::NotAllowed("symbolic proxy activation has no source arms".into()))?;
                if arms.is_empty() {
                    return Err(RuntimeError::NotAllowed("symbolic proxy activation is outside its source declaration".into()).into());
                }
                Some((Some(arms), None))
            }
        } else if state.transform.as_ref().is_some_and(|transform| transform.argument_map.is_some()) {
            let exposed = spec
                .exposed_arms
                .clone()
                .ok_or_else(|| RuntimeError::NotAllowed("fixed mapped stub lacks exposed arms".into()))?;
            let source = spec
                .fixed_source_arms
                .clone()
                .ok_or_else(|| RuntimeError::NotAllowed("fixed mapped stub lacks retained source arms".into()))?;
            if exposed.is_empty() || exposed.len() != source.len() || self.heap.method(method).signature.selector != selector {
                return Err(RuntimeError::NotAllowed("fixed mapped stub has inconsistent published arm pairs".into()).into());
            }
            Some((None, Some((exposed, source))))
        } else {
            None
        };
        let arguments = self.stack[receiver_idx + 1..receiver_idx + 1 + arity].to_vec();
        // Both deliveries replace the stub window in place and run on the VM
        // control stack, never in a nested Rust drive (interception depth is
        // bounded by VM memory, not the host stack).
        match &spec.delivery {
            // PROXY-FINAL-MEDIATED: finality limits inheritance only; a final
            // target entry reaches the interceptor like any other.
            ProxyStubDelivery::Intercept { interceptor_slot } => {
                let interceptor = slot(*interceptor_slot)?;
                let handler = state
                    .handler
                    .as_ref()
                    .ok_or_else(|| RuntimeError::Internal("generated intercepting proxy instance has no exact handler".into()))?;
                // The initiating send site is retained directly. For a
                // transforming proxy it is a site on the exposed surface
                // (XFORM-SITE-EXPOSED): a proven site is the exposed route's
                // contract, a checked one keeps its caller contract.
                let source_site = send_site;
                let pre_specialized = pre_specialized_arms.as_ref().and_then(|(source, mapped)| {
                    if let Some((exposed, orig)) = mapped {
                        Some(super::interception::PreSpecializedProxyArms::Mapped {
                            exposed: exposed.as_ref(),
                            source: orig.as_ref(),
                        })
                    } else {
                        source.as_deref().map(super::interception::PreSpecializedProxyArms::Source)
                    }
                });
                self.begin_interception_delivery(
                    interceptor,
                    handler,
                    InterceptionRequest {
                        target,
                        selector,
                        arguments,
                        // This source-owned symbolic slice is monomorphic.
                        // Do not let a wider target infer a different G.
                        type_arguments: (spec.rest.is_some() || spec.fixed_source_arms.is_some()).then(Vec::new),
                        surface: spec.source_surface,
                        source_site,
                        caller_environment,
                        site_viewer_module,
                        transform: state.transform.clone(),
                        access_class: state.access_class,
                        access_origin: state.access_origin,
                    },
                    pre_specialized,
                    receiver_idx,
                )
            }
            ProxyStubDelivery::Forward => self.begin_proxy_forward(
                target,
                selector,
                arguments,
                receiver_idx,
                state.access_class,
                state.access_origin,
                checked_return,
            ),
        }
    }

    /// Starts the ordinary target send of a forwarding stub under the
    /// creator's authority, replacing the stub window with the target send.
    #[allow(clippy::too_many_arguments)]
    fn begin_proxy_forward(
        &mut self,
        target: Value,
        selector: Symbol,
        arguments: Vec<Value>,
        receiver_idx: usize,
        access_class: Option<ClassId>,
        access_origin: RuntimeAccessOrigin,
        checked_return: Option<crate::frame::CheckedReturnBoundary>,
    ) -> VmDriveResult<()> {
        self.stack[receiver_idx] = target;
        let resolved = self.resolve_interception_target(
            target,
            selector,
            &arguments,
            GenericSupply::Infer,
            access_class,
            access_origin,
            "proxy target send",
        )?;
        let layout = self.invocation_layout_for_selector(selector, arguments.len())?;
        let frames_before = self.frames.len();
        let view = ArgumentView::from_layout(receiver_idx, layout, access_class, access_origin);
        let outcome = self.activate_captured_method_as_with_environment(
            target,
            resolved.arm,
            view,
            telos_common::range::SourceRange::default(),
            resolved.instantiated.environment,
            resolved.conformance_environment,
        )?;
        match outcome {
            CallOutcome::EnteredFrame => {
                if let Some(boundary) = checked_return
                    && let Some(frame) = self.frames.get_mut(frames_before)
                {
                    frame.checked_return = Some(boundary);
                }
            }
            CallOutcome::EnteredControl => {
                if let Some(boundary) = checked_return
                    && let Some(control) = self
                        .control_stack
                        .records
                        .iter_mut()
                        .rev()
                        .find(|control| control.callback_floor == frames_before)
                {
                    control.checked_return = Some(boundary);
                }
            }
            CallOutcome::SwitchedFiber => {}
            CallOutcome::Returned(value) => {
                let value = self.maybe_check_checked_return(checked_return, value)?;
                self.stack.truncate(receiver_idx);
                self.stack.push(value);
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::modules::compile::{EntrySelection, ProgramCompiler};
    use crate::typing::membership::{ReflectedMembership, reflected_value_membership_with_viewer};
    use crate::typing::overlay::RuntimeOverlayTypeNode;

    #[test]
    fn generated_proxy_membership_observes_installed_routes_not_source_identity() {
        let program = ProgramCompiler::compile_entry_selection(EntrySelection::Inline(Arc::from(
            r#"
class Target {
  init Self() {}
  visible() -> Int = 7
  module secret() -> Int = 42
}
let target = Target()
"#,
        )))
        .expect("compile source surface fixture");
        let mut vm = VM::new();
        vm.run_compiled(&program).expect("run source surface fixture");
        let module = vm.module_registry.get(&program.entry).unwrap().object;
        let viewer = vm.heap.module(module).id.clone();
        let target_symbol = vm.get_or_intern("target");
        let target = vm.heap.module(module).get(target_symbol).unwrap();
        let target_class = target.class(&vm);
        let source = crate::typing::reify::runtime_type_of_value(&mut vm, target);
        let surface = vm.runtime_typing_context.overlay.type_ref(RuntimeOverlayTypeNode::SurfaceOf(source));
        // Synthesize exactly the route shape an external creator can acquire.
        // No handler is required for this membership-only VM fixture.
        let shape = vm.proxy_stub_shape(target_class, None, RuntimeAccessOrigin::none());
        let visible = vm.get_or_intern("visible()");
        let secret = vm.get_or_intern("secret()");
        assert!(shape.iter().any(|(selector, _)| *selector == visible));
        assert!(!shape.iter().any(|(selector, _)| *selector == secret));
        let key = ProxyTypeKey {
            surface: source,
            mode: ProxySynthesisMode::Intercepting,
            transform: None,
            argument_map: None,
            shape: shape.iter().map(|&(selector, method)| (selector, Some(method))).collect(),
        };
        let class = vm.proxy_type(key, target_class).expect("synthesize generated type");
        let mut instance = InstanceObject::new(class, vm.heap.class(class).field_count);
        instance.proxy_state = Some(Arc::new(ProxyInstanceRuntimeState {
            source_surface: source,
            access_class: None,
            access_origin: RuntimeAccessOrigin::none(),
            handler: None,
            transform: None,
        }));
        instance.slots[usize::from(TARGET_SLOT)] = target;
        let proxy = Value::obj(vm.heap.alloc(Object::Instance(instance)));
        assert_eq!(vm.generated_proxy_source_surface(proxy), Some(source));
        assert_eq!(
            reflected_value_membership_with_viewer(&mut vm, proxy, surface, None),
            ReflectedMembership::Member
        );
        assert_eq!(
            reflected_value_membership_with_viewer(&mut vm, target, surface, Some(&viewer)),
            ReflectedMembership::Member
        );
        assert_eq!(
            reflected_value_membership_with_viewer(&mut vm, proxy, surface, Some(&viewer)),
            ReflectedMembership::NotMember,
            "an external creator's proxy cannot acquire omitted module-only members through source-type identity"
        );
        let forged = Value::obj(vm.heap.alloc(Object::Instance(InstanceObject::new(class, vm.heap.class(class).field_count))));
        assert!(
            vm.generated_proxy_source_surface(forged).is_none(),
            "class identity alone is not instance creation evidence"
        );
    }

    #[test]
    fn symbolic_proxy_certifies_complete_target_contract_not_just_base_name() {
        use crate::typing::overlay::{RuntimeCallableParameter, RuntimeSurfaceRestEntry, RuntimeSurfaceRouteArm, RuntimeSurfaceRow};
        use telos_common::selector::{Selector, SelectorDomain, SurfaceRestDomain};
        use telos_type_meta::declaration::{RestModeRef as M, RestValueKindRef as R};
        let program = ProgramCompiler::compile_entry_selection(EntrySelection::Inline(Arc::from(
            r#"
class Broad {
    collect(***items: Any) -> Int { 42 }
}
class Narrow {
    collect(*items: String) -> Int { 1 }
}
class WiderResult {
    collect(***items: Any) -> Int | String { "outside" }
    unrelated(***items: Any) -> Int | String { "outside" }
}
class LabeledOnly {
    collect(**items: Any) -> String { "outside" }
}
class IncompatibleShadow {
    collect(***items: Any) -> Int { 42 }
    collect(_ item: String) -> Int { 2 }
}
let broad = Broad()
let narrow = Narrow()
let shadow = IncompatibleShadow()
let widerResult = WiderResult()
let labeledOnly = LabeledOnly()
"#,
        )))
        .expect("compile symbolic target coverage fixture");
        let mut vm = VM::new();
        vm.run_compiled(&program).expect("run symbolic target coverage fixture");
        let module = vm.module_registry.get(&program.entry).unwrap().object;
        let origin = vm.access_origin_for_module(module);
        let target = |vm: &mut VM, name| {
            let symbol = vm.get_or_intern(name);
            vm.heap.module(module).get(symbol).unwrap()
        };
        let broad = target(&mut vm, "broad");
        let narrow = target(&mut vm, "narrow");
        let shadow = target(&mut vm, "shadow");
        let int = crate::typing::reify::runtime_type_of_value(&mut vm, Value::int(1));
        let signature = vm.runtime_typing_context.overlay.type_ref(RuntimeOverlayTypeNode::Callable {
            parameters: Box::new([RuntimeCallableParameter {
                label: None,
                ty: int,
                rest: true,
                rest_mode: Some(M::Positional),
                rest_value: Some(R::Element),
            }]),
            return_type: int,
        });
        let string = crate::typing::inspect::nominal_overlay(&mut vm.runtime_typing_context, vm.universe.classes.string_class);
        let other_signature = vm.runtime_typing_context.overlay.type_ref(RuntimeOverlayTypeNode::Callable {
            parameters: Box::new([RuntimeCallableParameter {
                label: None,
                ty: string,
                rest: true,
                rest_mode: Some(M::Positional),
                rest_value: Some(R::Element),
            }]),
            return_type: int,
        });
        let source_arms = [
            RuntimeSurfaceRouteArm {
                signature,
                is_final: false,
                routable: true,
            },
            RuntimeSurfaceRouteArm {
                signature: other_signature,
                is_final: true,
                routable: true,
            },
        ];
        let domain = SurfaceRestDomain::declared(SelectorDomain::with_rest(Selector::try_decode_exact("collect()").unwrap(), true, false)).unwrap();
        let surface = vm.runtime_typing_context.overlay.type_ref(RuntimeOverlayTypeNode::Surface(RuntimeSurfaceRow {
            is_recursive: false,
            closed: false,
            entries: Box::new([]),
            rest_entries: Box::new([RuntimeSurfaceRestEntry {
                domain,
                optional: false,
                arms: Box::new(source_arms),
            }]),
        }));
        let plan = vm.certify_structural_proxy_rest(broad, surface, origin).expect("wider target covers source");
        assert_eq!(plan.len(), 1);
        assert_eq!(plan[0].arms.iter().map(|arm| arm.arm).collect::<Vec<_>>(), source_arms);
        for target in [narrow, shadow] {
            assert!(
                vm.certify_structural_proxy_rest(target, surface, origin).is_err(),
                "incompatible target must not be certified"
            );
        }
        // Exercise the publication product without bypassing the public
        // creation/activation gate. The wider target has a complete capture;
        // the generated declaration must still have the positional S layout.
        let encoded = SurfaceRestDomain::Declared(plan[0].domain.clone()).encode();
        let domain_symbol = vm.get_or_intern(&encoded);
        let key = ProxyTypeKey {
            surface,
            mode: ProxySynthesisMode::Intercepting,
            transform: None,
            argument_map: None,
            shape: Box::new([(domain_symbol, None)]),
        };
        let target_class = broad.class(&vm);
        let mut shadow_row = crate::typing::environment::runtime_surface_row(surface, &vm.runtime_typing_context, &vm.typing_registry).unwrap();
        let shadow_signature = vm.runtime_typing_context.overlay.type_ref(RuntimeOverlayTypeNode::Callable {
            parameters: Box::new([RuntimeCallableParameter {
                label: None,
                ty: int,
                rest: false,
                rest_mode: None,
                rest_value: None,
            }]),
            return_type: int,
        });
        shadow_row.entries = Box::new([crate::typing::overlay::RuntimeSurfaceEntry {
            selector: "collect(_)".into(),
            optional: false,
            arms: Box::new([RuntimeSurfaceRouteArm {
                signature: shadow_signature,
                is_final: false,
                routable: true,
            }]),
        }]);
        let shadow_surface = vm.runtime_typing_context.overlay.type_ref(RuntimeOverlayTypeNode::Surface(shadow_row));
        assert!(
            vm.proxy_type(
                ProxyTypeKey {
                    surface: shadow_surface,
                    ..key.clone()
                },
                target_class
            )
            .is_err(),
            "the rest stub cannot reopen an omitted exact shadow"
        );
        assert!(
            vm.proxy_type(
                ProxyTypeKey {
                    shape: Box::new([]),
                    ..key.clone()
                },
                target_class
            )
            .is_err(),
            "a missing required symbolic identity must fail before allocation"
        );
        assert!(
            vm.proxy_type(
                ProxyTypeKey {
                    mode: ProxySynthesisMode::Transforming,
                    ..key.clone()
                },
                target_class
            )
            .is_err(),
            "symbolic transforming publication requires a closed map and single arm"
        );
        let class = vm.proxy_type(key.clone(), target_class).expect("publish certified source rest stub");
        assert_eq!(
            class,
            vm.proxy_type(key.clone(), narrow.class(&vm)).unwrap(),
            "generated source identity must not retain a target class"
        );
        let base = vm.get_or_intern("collect");
        let declaration = vm.get_or_intern("collect(*)");
        let method = vm.dispatch_world.local_rest_method(class, base).unwrap().head();
        assert_eq!(vm.dispatch_world.local_method(class, declaration).unwrap().head(), method);
        assert!(vm.dispatch_world.local_method(class, domain_symbol).is_none());
        let stub = vm.heap.method(method);
        assert_eq!(stub.signature.selector, declaration);
        assert_eq!(stub.signature.kind, crate::method::SignatureKind::Method(0));
        assert_eq!(
            stub.signature.rest.as_ref().unwrap().mode(),
            crate::method::RestMode::Positional { param_index: 0 }
        );
        let spec = stub.proxy_stub.as_ref().unwrap();
        assert_eq!(spec.rest_domain(), Some(&plan[0].domain));
        assert_eq!(spec.exposed_arms.as_deref(), Some(&source_arms[..]));
        assert!(
            vm.typing_registry.method_semantics.get(method).is_none(),
            "must not copy target callable identity"
        );
        let mut instance = InstanceObject::new(class, vm.heap.class(class).field_count);
        instance.proxy_state = Some(Arc::new(ProxyInstanceRuntimeState {
            source_surface: surface,
            access_class: None,
            access_origin: origin,
            handler: None,
            transform: None,
        }));
        instance.slots[usize::from(TARGET_SLOT)] = broad;
        let proxy = Value::obj(vm.heap.alloc(Object::Instance(instance)));
        vm.stack.push(proxy);
        assert_eq!(
            reflected_value_membership_with_viewer(&mut vm, proxy, surface, None),
            ReflectedMembership::Member
        );
        let descriptor = crate::primitive::route_reflection::surface_descriptor_for_class(&mut vm, class, origin).expect("source rest descriptor");
        vm.stack.push(descriptor);
        let exact = Selector::try_decode_exact("collect(_,_)").unwrap();
        let selector_value = vm.selector_data_value(&exact).unwrap();
        vm.stack.push(selector_value);
        let resolution = crate::primitive::route_reflection::surface_descriptor_resolve(&mut vm, &descriptor, &[selector_value]).unwrap();
        assert!(resolution.is_some(), "generated class reflection resolves the symbolic source arm");
        let arguments = [Value::int(1), Value::int(2)];
        let selected = crate::primitive::route_reflection::checked_route_arm_as(
            &mut vm,
            method,
            RuntimeTypeEnvironmentId::EMPTY,
            &exact,
            &arguments,
            "symbolic proxy fixture",
            origin,
        )
        .unwrap()
        .expect("checked generated stub admits complete source Int arm");
        let equivalent = |vm: &VM, a, b| crate::typing::identity::equivalent(&vm.runtime_typing_context, &vm.typing_registry, a, b);
        assert!(selected.argument_types.iter().all(|ty| ty.is_some_and(|ty| equivalent(&vm, ty, int))));
        assert!(selected.result_type.is_some_and(|ty| equivalent(&vm, ty, int)));
        assert!(
            crate::primitive::route_reflection::checked_route_arm_as(
                &mut vm,
                method,
                RuntimeTypeEnvironmentId::EMPTY,
                &exact,
                &[Value::int(1), Value::bool(true)],
                "symbolic proxy fixture",
                origin,
            )
            .unwrap()
            .is_none(),
            "target's Any capture cannot widen source value admission"
        );
        let (site, result) = crate::primitive::route_reflection::instantiate_route_arm_contract(
            &mut vm,
            &[method],
            method,
            &[],
            &exact,
            arguments.len(),
            "symbolic proxy fixture",
        )
        .unwrap();
        assert_eq!(site.len(), 2);
        assert!(result.is_some_and(|ty| equivalent(&vm, ty, int)));
        let excluded = Selector::try_decode_exact("collect(_,extra)").unwrap();
        assert!(
            crate::primitive::route_reflection::checked_route_arm_as(
                &mut vm,
                method,
                RuntimeTypeEnvironmentId::EMPTY,
                &excluded,
                &arguments,
                "symbolic proxy fixture",
                origin,
            )
            .unwrap()
            .is_none(),
            "target's complete capture cannot widen the source selector domain"
        );

        // A reflected rest handle must not bypass an exact shadow.
        let shadow_symbol = vm.get_or_intern("collect(_)");
        let shadow_class = vm
            .proxy_type(
                ProxyTypeKey {
                    surface: shadow_surface,
                    shape: Box::new([(domain_symbol, None), (shadow_symbol, None)]),
                    ..key.clone()
                },
                target_class,
            )
            .unwrap();
        let shadow_stub = vm.dispatch_world.local_rest_method(shadow_class, base).unwrap().head();
        let shadow_exact = Selector::try_decode_exact("collect(_)").unwrap();
        assert!(
            crate::primitive::route_reflection::checked_route_arm_as(
                &mut vm,
                shadow_stub,
                RuntimeTypeEnvironmentId::EMPTY,
                &shadow_exact,
                &[Value::int(1)],
                "symbolic proxy fixture",
                origin,
            )
            .unwrap()
            .is_none(),
            "acquiring the rest handle cannot bypass exact precedence"
        );
        let shadow_method = vm.dispatch_world.local_method(shadow_class, shadow_symbol).unwrap().head();
        assert!(
            crate::primitive::route_reflection::checked_route_arm_as(
                &mut vm,
                shadow_method,
                RuntimeTypeEnvironmentId::EMPTY,
                &shadow_exact,
                &[Value::int(1)],
                "symbolic proxy fixture",
                origin,
            )
            .unwrap()
            .is_some()
        );

        // Directly capture a source-owned Invocation against the wider
        // complete-rest target. No synthetic handler or target metadata
        // identity supplies the resulting argument authority.
        let send = vm.get_or_intern("collect(_,_)");
        let request = InterceptionRequest {
            target: broad,
            selector: send,
            arguments: arguments.to_vec(),
            type_arguments: None,
            surface,
            source_site: None,
            caller_environment: RuntimeTypeEnvironmentId::EMPTY,
            site_viewer_module: None,
            transform: None,
            access_class: None,
            access_origin: origin,
        };
        let invocation = vm.capture_intercepted_call(request.clone()).expect("capture source-owned symbolic invocation");
        vm.stack.push(invocation);
        let captured = vm.interception_call(invocation, false).unwrap();
        let selected = captured.arm.expect("ordinary symbolic capture selects a live arm");
        assert_eq!(captured.selector, send);
        assert_eq!(captured.arguments.as_ref(), &arguments);
        assert!(captured.argument_types.iter().all(|ty| ty.is_some_and(|ty| equivalent(&vm, ty, int))));
        assert!(equivalent(&vm, captured.result_type, int));
        assert_eq!(
            vm.heap.method(selected).signature.rest.as_ref().unwrap().mode(),
            crate::method::RestMode::Complete { param_index: 0 }
        );
        assert!(
            vm.capture_intercepted_call(InterceptionRequest {
                arguments: vec![Value::int(1), Value::bool(true)],
                ..request.clone()
            })
            .is_err(),
            "capture cannot admit a tuple merely because T accepts it"
        );

        // A bare Invocation must also reselect the live target and check
        // its result before activation, even without an escaped lease.
        // Model a host publication with a widened result side-table entry.
        let original = vm.heap.method(selected);
        let original_selector = original.signature.selector;
        let replacement = MethodObject::new(original.signature.clone(), original.kind, Some(target_class));
        let callable = vm.typing_registry.method_semantics.get(selected).unwrap();
        let replacement = vm.heap.alloc(Object::Method(Box::new(replacement)));
        vm.typing_registry.method_semantics.insert(replacement, callable);
        vm.typing_registry.method_semantics.insert_result_override(replacement, string);
        vm.install_method_binding(target_class, original_selector, replacement).unwrap();
        let proceed_selector = vm.get_or_intern("proceed()");
        let roots = vm.stack.len();
        let error = vm
            .send_dynamic(invocation, proceed_selector, &[])
            .expect_err("live widened target must be rejected");
        assert!(
            format!("{error:?}").contains("live target result does not refine the retained source arm"),
            "{error:?}"
        );
        vm.stack.truncate(roots);
        vm.install_method_binding(target_class, original_selector, selected).unwrap();
        assert_eq!(vm.send_dynamic(invocation, proceed_selector, &[]).unwrap().as_int(), Some(42));

        // WORLD-PROOF-STABLE: a real escaped symbolic continuation protects
        // its exact call against replacement of the target's rest declaration.
        let continuation = vm.capture_proceed(invocation).expect("retain symbolic continuation");
        vm.stack.push(continuation);
        let wider = target(&mut vm, "widerResult");
        let labeled_only = target(&mut vm, "labeledOnly");
        let wider_method = vm.dispatch_world.local_rest_method(wider.class(&vm), base).unwrap().head();
        let labeled_method = vm.dispatch_world.local_rest_method(labeled_only.class(&vm), base).unwrap().head();
        let wider_selector = vm.heap.method(wider_method).signature.selector;
        let labeled_selector = vm.heap.method(labeled_method).signature.selector;
        let unrelated_base = vm.get_or_intern("unrelated");
        let unrelated_method = vm.dispatch_world.local_rest_method(wider.class(&vm), unrelated_base).unwrap().head();
        let unrelated_selector = vm.heap.method(unrelated_method).signature.selector;
        let generation = vm.world_version;
        assert!(
            vm.validate_continuation_dependencies(target_class, wider_selector, wider_method).is_err(),
            "rest declaration replacement must not bypass an exact continuation lease"
        );
        assert!(vm.install_method_binding(target_class, wider_selector, wider_method).is_err());
        assert_eq!(vm.world_version, generation, "rejected publication must not advance the dispatch world");
        assert_eq!(vm.dispatch_world.local_rest_method(target_class, base).unwrap().head(), selected);
        assert!(
            vm.validate_continuation_dependencies(target_class, wider_selector, selected).is_ok(),
            "refining rest publication is compatible with the lease"
        );
        assert!(
            vm.validate_continuation_dependencies(target_class, unrelated_selector, unrelated_method)
                .is_ok()
        );
        assert!(
            vm.validate_continuation_dependencies(target_class, labeled_selector, labeled_method).is_ok(),
            "non-admitting rest layouts are unrelated to the retained exact selector"
        );

        // A tuple of Strings is valid for the other source arm, but the
        // escaped continuation retains the original Int arm, not the row.
        let text = vm.alloc_string_value("sibling".into());
        vm.stack.push(text);
        let sibling_args = [text, text];
        let sibling = vm
            .capture_intercepted_call(InterceptionRequest {
                arguments: sibling_args.to_vec(),
                ..request
            })
            .unwrap();
        vm.stack.push(sibling);
        let sibling_call = vm.interception_call(sibling, false).unwrap();
        assert!(sibling_call.argument_types.iter().all(|ty| ty.is_some_and(|ty| equivalent(&vm, ty, string))));
        let pack = vm.message_argument_pack(send, &sibling_args).unwrap();
        vm.stack.push(pack);
        let call_with = vm.get_or_intern("call(with)");
        let roots = vm.stack.len();
        let error = vm
            .send_dynamic(continuation, call_with, &[pack])
            .expect_err("replacement cannot switch source arms");
        assert!(format!("{error:?}").contains("selected interception contract"), "{error:?}");
        vm.stack.truncate(roots);
        let pack = vm.message_argument_pack(send, &arguments).unwrap();
        vm.stack.push(pack);
        assert_eq!(vm.send_dynamic(continuation, call_with, &[pack]).unwrap().as_int(), Some(42));

        // Single-arm template consumers retain fixed observations separately
        // from rest element contracts.
        let template_signature = vm.runtime_typing_context.overlay.type_ref(RuntimeOverlayTypeNode::Callable {
            parameters: Box::new([
                RuntimeCallableParameter {
                    label: None,
                    ty: int,
                    rest: false,
                    rest_mode: None,
                    rest_value: None,
                },
                RuntimeCallableParameter {
                    label: None,
                    ty: int,
                    rest: true,
                    rest_mode: Some(M::Positional),
                    rest_value: Some(R::Element),
                },
                RuntimeCallableParameter {
                    label: Some("mode".into()),
                    ty: string,
                    rest: false,
                    rest_mode: None,
                    rest_value: None,
                },
            ]),
            return_type: int,
        });
        let template_domain =
            SurfaceRestDomain::declared(SelectorDomain::with_rest(Selector::try_decode_exact("collect(_,mode)").unwrap(), true, false)).unwrap();
        let template_symbol = vm.get_or_intern(&template_domain.encode());
        let template_surface = vm.runtime_typing_context.overlay.type_ref(RuntimeOverlayTypeNode::Surface(RuntimeSurfaceRow {
            is_recursive: false,
            closed: false,
            entries: Box::new([]),
            rest_entries: Box::new([RuntimeSurfaceRestEntry {
                domain: template_domain,
                optional: false,
                arms: Box::new([RuntimeSurfaceRouteArm {
                    signature: template_signature,
                    is_final: false,
                    routable: true,
                }]),
            }]),
        }));
        let template_class = vm
            .proxy_type(
                ProxyTypeKey {
                    surface: template_surface,
                    shape: Box::new([(template_symbol, None)]),
                    ..key.clone()
                },
                target_class,
            )
            .unwrap();
        let template_method = vm.dispatch_world.local_rest_method(template_class, base).unwrap().head();
        let template_exact = Selector::try_decode_exact("collect(_,_,mode)").unwrap();
        let templates = crate::typing::arm_contract::argument_templates(&mut vm, template_method, &template_exact, 3, true)
            .unwrap()
            .unwrap();
        assert!(templates.fixed[0].is_some_and(|ty| equivalent(&vm, ty, int)));
        assert!(templates.fixed[1].is_none(), "rest element must never be a fixed generic observation");
        assert!(templates.fixed[2].is_some_and(|ty| equivalent(&vm, ty, string)));
        let contract = templates.instantiate(&mut vm, &RuntimeTypeEnvironment::new(Vec::new())).unwrap();
        assert!(contract.slots[1].is_some_and(|ty| equivalent(&vm, ty, int)));

        let error = vm.send_dynamic(proxy, send, &arguments).expect_err("synthetic instance has no handler witness");
        assert!(format!("{error:?}").contains("generated intercepting proxy instance has no exact handler"));
    }

    #[test]
    fn symbolic_proxy_publication_layout_is_derived_from_source() {
        use crate::typing::overlay::{RuntimeCallableParameter, RuntimeSurfaceRouteArm};
        use crate::typing::proxy_surface::{CertifiedProxyRestArm, CertifiedProxyRestEntry};
        use telos_common::selector::{Selector, SelectorDomain};
        use telos_type_meta::declaration::{RestModeRef as M, RestValueKindRef as R};
        let mut vm = VM::new_kernel();
        let ty = crate::typing::inspect::nominal_overlay(&mut vm.runtime_typing_context, vm.universe.classes.object_class);
        let fixed = |label: Option<&str>| RuntimeCallableParameter {
            label: label.map(Into::into),
            ty,
            rest: false,
            rest_mode: None,
            rest_value: None,
        };
        let capture = |mode: M, role: R| RuntimeCallableParameter {
            label: None,
            ty,
            rest: true,
            rest_mode: Some(mode),
            rest_value: Some(role),
        };
        let make_arm = |vm: &mut VM, parameters: Vec<RuntimeCallableParameter>| RuntimeSurfaceRouteArm {
            signature: vm.runtime_typing_context.overlay.type_ref(RuntimeOverlayTypeNode::Callable {
                parameters: parameters.into_boxed_slice(),
                return_type: ty,
            }),
            is_final: false,
            routable: true,
        };

        // Table-driven check across positional, labeled, split, and complete layouts.
        let cases = [
            (
                "collect(_,mode)",
                true,
                false,
                vec![fixed(None), capture(M::Positional, R::Element), fixed(Some("mode"))],
                "collect(_,*,mode)",
                2u8,
                1u8,
                vec!["mode"],
                crate::method::RestMode::Positional { param_index: 1 },
            ),
            (
                "collect(_,mode)",
                false,
                true,
                vec![fixed(None), fixed(Some("mode")), capture(M::Labeled, R::Element)],
                "collect(_,mode,**)",
                2u8,
                1u8,
                vec!["mode"],
                crate::method::RestMode::Labeled { param_index: 2 },
            ),
            (
                "collect(_,mode)",
                true,
                true,
                vec![
                    fixed(None),
                    capture(M::Positional, R::Element),
                    fixed(Some("mode")),
                    capture(M::Labeled, R::Unconstrained),
                ],
                "collect(_,*,mode,**)",
                2u8,
                1u8,
                vec!["mode"],
                crate::method::RestMode::Split {
                    positional_param_index: 1,
                    labeled_param_index: 3,
                },
            ),
            (
                "collect(_,mode)",
                true,
                true,
                vec![fixed(None), fixed(Some("mode")), capture(M::Complete, R::Unconstrained)],
                "collect(_,mode,***)",
                2u8,
                1u8,
                vec!["mode"],
                crate::method::RestMode::Complete { param_index: 2 },
            ),
            (
                "collect()",
                false,
                true,
                vec![capture(M::Labeled, R::Unconstrained)],
                "collect(**)",
                0u8,
                0u8,
                vec![],
                crate::method::RestMode::Labeled { param_index: 0 },
            ),
            (
                "collect()",
                true,
                true,
                vec![capture(M::Complete, R::Element)],
                "collect(***)",
                0u8,
                0u8,
                vec![],
                crate::method::RestMode::Complete { param_index: 0 },
            ),
        ];

        for (fixed_sel, pos, lab, params, expected_sel, expected_fixed, expected_pos, expected_labels, expected_mode) in cases {
            let arm = make_arm(&mut vm, params);
            let domain = SelectorDomain::with_rest(Selector::try_decode_exact(fixed_sel).unwrap(), pos, lab);
            let entry = CertifiedProxyRestEntry {
                domain: domain.clone(),
                arms: Box::new([CertifiedProxyRestArm { arm, effective_domain: domain }]),
            };
            let signature = vm.structural_proxy_rest_signature(&entry).unwrap();
            assert_eq!(vm.resolve_symbol(signature.selector), expected_sel);
            assert_eq!(signature.kind, crate::method::SignatureKind::Method(expected_fixed));
            assert_eq!(signature.positional_arity, expected_pos);
            let rest = signature.rest.unwrap();
            assert_eq!(rest.mode(), expected_mode);
            assert_eq!(rest.fixed_positionals(), expected_pos);
            let interned_labels: Vec<_> = expected_labels.into_iter().map(|label| vm.get_or_intern(label)).collect();
            assert_eq!(rest.fixed_labels(), interned_labels.as_slice());
        }

        // Split and complete arms share a selector domain, but have incompatible
        // physical capture layouts and must fail closed together.
        let both_domain = SelectorDomain::with_rest(Selector::try_decode_exact("collect()").unwrap(), true, true);
        let split_arm = make_arm(&mut vm, vec![capture(M::Positional, R::Element), capture(M::Labeled, R::Element)]);
        let complete_arm = make_arm(&mut vm, vec![capture(M::Complete, R::Element)]);
        let mixed = CertifiedProxyRestEntry {
            domain: both_domain.clone(),
            arms: Box::new([
                CertifiedProxyRestArm {
                    arm: split_arm,
                    effective_domain: both_domain.clone(),
                },
                CertifiedProxyRestArm {
                    arm: complete_arm,
                    effective_domain: both_domain,
                },
            ]),
        };
        assert!(
            vm.structural_proxy_rest_signature(&mixed).is_err(),
            "mixed split/complete arms must not publish a single physical stub"
        );

        let pos_domain = SelectorDomain::with_rest(Selector::try_decode_exact("collect(_,mode)").unwrap(), true, false);
        let pos_arm = make_arm(&mut vm, vec![fixed(None), capture(M::Positional, R::Element), fixed(Some("mode"))]);
        let entry = CertifiedProxyRestEntry {
            domain: pos_domain.clone(),
            arms: Box::new([CertifiedProxyRestArm {
                arm: pos_arm,
                effective_domain: pos_domain,
            }]),
        };

        let confined_domain = SelectorDomain::with_rest(Selector::try_decode_exact("collect(_,mode)").unwrap(), false, false);
        let lane_signature = vm.runtime_typing_context.overlay.type_ref(RuntimeOverlayTypeNode::Callable {
            parameters: Box::new([fixed(None), capture(M::Positional, R::Lane), fixed(Some("mode"))]),
            return_type: ty,
        });
        let mut lane = entry.clone();
        lane.arms[0].arm.signature = lane_signature;
        lane.arms[0].effective_domain = confined_domain.clone();
        let lane_sig = vm.structural_proxy_rest_signature(&lane).expect("whole-Pack lane publication");
        assert_eq!(vm.resolve_symbol(lane_sig.selector), "collect(_,*,mode)");

        // An effective domain may never open a rest lane absent from the declaration envelope.
        let mut widened = entry;
        widened.arms[0].effective_domain = SelectorDomain::with_rest(Selector::try_decode_exact("collect(_,mode)").unwrap(), true, true);
        assert!(vm.structural_proxy_rest_signature(&widened).is_err());
    }

    #[test]
    fn structural_stub_rejects_unowned_builtin_specialization_recipe() {
        use telos_type_meta::identity::{
            StableCallableOwnerRef, StableCallableRef, StableDeclarationRef, StableDispatchSide, StableModuleRef, StableProjectRef,
        };
        let mut vm = VM::new_kernel();
        let selector = vm.get_or_intern("value()");
        let mut stub = MethodObject::new(
            crate::method::Signature::new(selector, crate::method::SignatureKind::Method(0), 0),
            MethodKind::ProxyStub,
            None,
        );
        let source = crate::typing::inspect::nominal_overlay(&mut vm.runtime_typing_context, vm.universe.classes.object_class);
        stub.proxy_stub = Some(Arc::new(ProxyStubRuntimeSpec {
            source_surface: source,
            exposed_arms: Some(Box::new([])),
            fixed_source_arms: None,
            rest: None,
            source_binders: Box::new([]),
            delivery: ProxyStubDelivery::Forward,
            target_slot: TARGET_SLOT,
        }));
        let method = vm.heap.alloc(Object::Method(Box::new(stub)));
        let recipe = crate::typing::RuntimeCallEnvironmentRecipe {
            callable: StableCallableRef {
                owner: StableCallableOwnerRef::Declaration(StableDeclarationRef {
                    module: StableModuleRef {
                        project: StableProjectRef::Builtin {
                            namespace: "universe".into(),
                            version: "1".into(),
                        },
                        path: Box::new(["unrelated".into()]),
                    },
                    path: Box::new(["Owner".into()]),
                }),
                side: StableDispatchSide::Instance,
                selector: "value()".into(),
            },
            bindings: Box::new([]),
            conformance_slots: Box::new([]),
        };
        let error = vm
            .validate_specialized_call(&recipe, method)
            .expect_err("selector identity is not binder authority");
        assert!(format!("{error:?}").contains("no certified source callable binder"));
    }

    /// Equal exposed domains cannot retain two distinct source identities,
    /// even when the mapped result contracts are identical.
    #[test]
    fn fixed_mapping_kernel_rejects_collapsed_domains() {
        use crate::typing::overlay::{RuntimeCallableParameter, RuntimeSurfaceRouteArm};
        let mut vm = VM::new_kernel();
        let int = crate::typing::inspect::nominal_overlay(&mut vm.runtime_typing_context, vm.universe.classes.int_class);
        let boolean = crate::typing::inspect::nominal_overlay(&mut vm.runtime_typing_context, vm.universe.classes.bool_class);
        let arm = |vm: &mut VM, input, result| RuntimeSurfaceRouteArm {
            signature: vm.runtime_typing_context.overlay.type_ref(RuntimeOverlayTypeNode::Callable {
                parameters: Box::new([RuntimeCallableParameter {
                    label: None,
                    ty: input,
                    rest: false,
                    rest_mode: None,
                    rest_value: None,
                }]),
                return_type: result,
            }),
            is_final: false,
            routable: true,
        };
        let first = arm(&mut vm, int, int);
        let other = arm(&mut vm, boolean, int);
        let same_domain = arm(&mut vm, int, boolean);
        assert!(vm.verify_distinct_fixed_mapped_domains(&[first, other]).is_ok());
        assert!(vm.verify_distinct_fixed_mapped_domains(&[first, first]).is_err());
        assert!(vm.verify_distinct_fixed_mapped_domains(&[first, same_domain]).is_err());
    }

    #[test]
    fn verify_mapped_arms_monotone_rejects_contravariant_and_accepts_covariant_maps() {
        use crate::typing::overlay::{RuntimeCallableParameter, RuntimeSurfaceRouteArm};
        use telos_type_meta::declaration::{RestModeRef as M, RestValueKindRef as R};

        let mut vm = VM::new();
        let number = crate::typing::inspect::nominal_overlay(&mut vm.runtime_typing_context, vm.universe.classes.number_class);
        let int = crate::typing::inspect::nominal_overlay(&mut vm.runtime_typing_context, vm.universe.classes.int_class);
        let never = vm.runtime_typing_context.overlay.type_ref(RuntimeOverlayTypeNode::Special("Never".into()));

        let mk_sink = |vm: &mut VM, input: RuntimeTypeRef| {
            vm.runtime_typing_context.overlay.type_ref(RuntimeOverlayTypeNode::Callable {
                parameters: Box::new([RuntimeCallableParameter {
                    label: None,
                    ty: input,
                    rest: false,
                    rest_mode: None,
                    rest_value: None,
                }]),
                return_type: int,
            })
        };
        let sink_never = mk_sink(&mut vm, never);
        let sink_int = mk_sink(&mut vm, int);
        let covariant = [
            RuntimeSurfaceRouteArm {
                signature: vm.runtime_typing_context.overlay.type_ref(RuntimeOverlayTypeNode::Callable {
                    parameters: Box::new([RuntimeCallableParameter {
                        label: None,
                        ty: int,
                        rest: true,
                        rest_mode: Some(M::Positional),
                        rest_value: Some(R::Element),
                    }]),
                    return_type: int,
                }),
                is_final: false,
                routable: true,
            },
            RuntimeSurfaceRouteArm {
                signature: vm.runtime_typing_context.overlay.type_ref(RuntimeOverlayTypeNode::Callable {
                    parameters: Box::new([RuntimeCallableParameter {
                        label: None,
                        ty: number,
                        rest: true,
                        rest_mode: Some(M::Positional),
                        rest_value: Some(R::Element),
                    }]),
                    return_type: number,
                }),
                is_final: false,
                routable: true,
            },
        ];
        vm.verify_mapped_arms_monotone(&covariant).expect("covariant Int <: Number remains monotone");

        let non_monotone = [
            RuntimeSurfaceRouteArm {
                signature: vm.runtime_typing_context.overlay.type_ref(RuntimeOverlayTypeNode::Callable {
                    parameters: Box::new([RuntimeCallableParameter {
                        label: None,
                        ty: int,
                        rest: true,
                        rest_mode: Some(M::Positional),
                        rest_value: Some(R::Element),
                    }]),
                    return_type: sink_never,
                }),
                is_final: false,
                routable: true,
            },
            RuntimeSurfaceRouteArm {
                signature: vm.runtime_typing_context.overlay.type_ref(RuntimeOverlayTypeNode::Callable {
                    parameters: Box::new([RuntimeCallableParameter {
                        label: None,
                        ty: number,
                        rest: true,
                        rest_mode: Some(M::Positional),
                        rest_value: Some(R::Element),
                    }]),
                    return_type: sink_int,
                }),
                is_final: false,
                routable: true,
            },
        ];
        assert!(
            vm.verify_mapped_arms_monotone(&non_monotone).is_err(),
            "contravariant mapping reverses subtype order and must be rejected"
        );
    }
}
