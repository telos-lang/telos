//! Opaque, repeatable typed interception capabilities and lazy caller messages.
//!
//! The VM is the only constructor of `Invocation` and `Proceed`
//! (INT-INVOCATION-INTERNAL-CONSTRUCTION). Construction selects the target arm
//! itself, so the retained arm contract is evidence rather than caller input.
//! Every `proceed`/`forward` is a fresh live target send with the already-fixed
//! `G` (INT-TARGET-RESELECTS). Proceed retains hidden-target creator authority;
//! explicit forward uses authority captured at its own call site.

use std::sync::Arc;
use crate::error::{PhResult, RuntimeError, VmDriveResult};
use crate::heap::{ClassId, InterceptionCall, InterceptionObject, InterceptionPayload, ObjRef, Object};
use crate::interner::Symbol;
use crate::method::{ArgumentView, RuntimeAccessOrigin, SignatureKind};
use crate::chunk::ExecutableInterceptionHandlerSpec;
use crate::modules::semantic_lowering::{DataConstructionLoweringSpec, InterceptionHandlerKind};
use crate::primitive::route_reflection::{InstantiatedArm, ReflectedMembership, fix_route_generics, instantiate_route_arm, reflected_value_membership, route_binder_arity};
use crate::typing::{RuntimeConformanceEnvironmentId, RuntimeTypeEnvironmentId, RuntimeTypeRecipe, RuntimeTypeRef};
use crate::value::Value;
use super::VM;

/// Selector of the handler entry on `Intercept<S>`.
const INTERCEPT_SELECTOR: &str = "intercept(around)";

/// One intercepted call as presented by a proxy or rest stub.
///
/// The stub supplies only facts it owns: the caller's exact selector, the
/// evaluated arguments, the caller's already-fixed `G` (if any) and the
/// caller's `Message<TSel, A, R>` contract. The VM selects `Arm` itself.
#[derive(Clone, Debug)]
pub struct InterceptionRequest {
    /// Wrapped target.
    pub target: Value,
    /// Exact initiating selector (never a rest pseudo-selector).
    pub selector: Symbol,
    /// Evaluated arguments in physical selector order.
    pub arguments: Vec<Value>,
    /// Caller `G` fixed before interception; `None` runs the shared Dynamic-G
    /// kernel once at this boundary (MSG-G-STATE).
    pub type_arguments: Option<Vec<RuntimeTypeRef>>,
    /// Exposed surface `S`: the target must satisfy it, it indexes both call
    /// keys, and every `forward(to:)` target is checked against it.
    pub surface: RuntimeTypeRef,
    /// Source handler Site contract: the initiating `Message<TSel, A, R>` on
    /// the source surface `S`, from which `Site |= Call<S>` is built.
    ///
    /// `None` when no source-surface caller contract exists: the initiating
    /// send site carries none (the compiler keeps one only where it is
    /// unambiguous), or the caller called a transformed surface, whose
    /// contract is not a source contract. The site key then takes the
    /// selected arm's pack and result, which is the most the VM knows about
    /// the source call and trivially satisfies INT-SITE-ARM.
    pub source_site_contract: Option<Arc<DataConstructionLoweringSpec>>,
    /// External mapped caller contract of a transforming proxy: the
    /// `Message<TSel, A, R>` the caller used against the generated surface.
    /// Only the returned value is checked against its `R`; it never shapes
    /// `Site`, `Arm` or `Rekey`.
    pub external_contract: Option<Arc<DataConstructionLoweringSpec>>,
    /// Environment the caller contract is instantiated under. The stub passes
    /// its own activation environment; a native caller passes its native one.
    pub caller_environment: RuntimeTypeEnvironmentId,
    /// How the handler entry is found on the interceptor.
    pub handler: InterceptionHandler,
    /// Result-mapping construction product of a transforming proxy. When
    /// present, the handler result is checked against the `Rekey` result of
    /// the actually selected source arm instead of `Arm::Result`.
    pub transform: Option<Arc<crate::vm::proxy::ProxyTransformSpec>>,
    /// Creator authority carried by the stub (PROXY-AUTHORITY).
    pub access_class: Option<ClassId>,
    /// Creator authority origin carried by the stub.
    pub access_origin: RuntimeAccessOrigin,
}

/// How an intercepted call finds the handler entry on its interceptor.
#[derive(Clone, Debug, Default)]
pub enum InterceptionHandler {
    /// Resolve `intercept(around:)` on the interceptor by ordinary lookup and
    /// bind `<Site, Arm>` (or `<S, Site, Arm>`) by binder arity.
    ///
    /// This is the path of native and test callers that hold no evidence. It
    /// is not proof of exact handler identity, and it cannot see a handler
    /// that exists only as a trait witness.
    #[default]
    Lookup,
    /// Compiler-projected exact trait invocation with stable Site/Arm binder
    /// identities.
    Projected(Arc<ExecutableInterceptionHandlerSpec>),
    /// The exact handler of a generated proxy: the compiler-projected handler
    /// invocation with stable `Site`/`Arm` roles, and the creating call's
    /// materialized witness of that same selection.
    Generated(Arc<crate::vm::proxy::GeneratedProxyHandler>),
}

/// How a resolved send obtains its generic arguments.
pub(super) enum GenericSupply {
    /// Run the shared Dynamic-G kernel once (MSG-G-STATE).
    Infer,
    /// Already-fixed `G`.
    Fixed(Vec<RuntimeTypeRef>),
    /// A handler `intercept<Site, Arm>`; an impl-level `S` precedes them when the
    /// published binder also carries it.
    Handler { surface: RuntimeTypeRef, site: RuntimeTypeRef, arm: RuntimeTypeRef },
}

impl GenericSupply {
    fn arguments(self, arity: usize, context: &str) -> PhResult<Option<Vec<RuntimeTypeRef>>> {
        Ok(match self {
            Self::Infer => None,
            Self::Fixed(arguments) => Some(arguments),
            Self::Handler { surface, site, arm } => Some(match arity {
                2 => vec![site, arm],
                3 => vec![surface, site, arm],
                _ => return Err(RuntimeError::Message(format!("{context}: handler binder must be <Site, Arm> or <S, Site, Arm>")).into()),
            }),
        })
    }
}

/// A fresh target send resolved under fixed `G`, before activation.
pub(super) struct ResolvedTarget {
    arm: ObjRef,
    generics: Box<[RuntimeTypeRef]>,
    instantiated: InstantiatedArm,
}

impl VM {
    fn interception_class(&mut self, key: telos_native_meta::UniverseKey) -> Result<ClassId, RuntimeError> {
        let module = Self::canonical_universe_module_id(key)
            .map_err(|error| RuntimeError::Internal(format!("interception owner identity is invalid: {error:?}")))?;
        let module = self.module_registry.get(&module)
            .map(|record| record.object)
            .ok_or_else(|| RuntimeError::Internal(format!("interception owner {module} is not loaded")))?;
        let name = self.interner.intern(key.name());
        self.classes.get(&super::ClassKey { module, name }).copied()
            .ok_or_else(|| RuntimeError::Internal(format!("interception class {} is not materialized", key.name())))
    }

    /// Marks the source-declared `Invocation` and `Proceed` classes as
    /// VM-constructed (INT-INVOCATION-INTERNAL-CONSTRUCTION).
    ///
    /// Both are `primitive class` declarations in Universe source with no
    /// primordial class row, so the ordinary class-definition path creates
    /// them. Their instances carry a native payload that only the VM can
    /// build, so generic allocation through the class object must be
    /// rejected. Any other class, and a same-named class outside the canonical
    /// Universe module, is left untouched.
    pub(crate) fn mark_interception_capability_class(&mut self, module: ObjRef, name: &str, class: ClassId) {
        let Some(key) = telos_native_meta::UniverseKey::from_name(name) else {
            return;
        };
        if !matches!(key, telos_native_meta::UniverseKey::Invocation | telos_native_meta::UniverseKey::Proceed) {
            return;
        }
        let Ok(canonical) = Self::canonical_universe_module_id(key) else {
            return;
        };
        if self.heap.module(module).id != canonical {
            return;
        }
        self.heap.class_mut(class).native_repr = true;
    }

    /// Resolves an ordinary send on `target`: lookup, authority, `G` fixed over
    /// the whole route, then least-arm selection under that `G`.
    ///
    /// Precondition: the receiver and `arguments` are the top stack window.
    #[allow(clippy::too_many_arguments)]
    pub(super) fn resolve_interception_target(
        &mut self,
        target: Value,
        selector: Symbol,
        arguments: &[Value],
        supply: GenericSupply,
        access_class: Option<ClassId>,
        access_origin: RuntimeAccessOrigin,
        context: &str,
    ) -> PhResult<ResolvedTarget> {
        let layout = self.invocation_layout_for_selector(selector, arguments.len())?;
        let target_class = target.class(self);
        let capture = self.capture_dispatch_world();
        let binding = match capture.world().lookup_method(&self.heap, target_class, selector) {
            Some(binding) => binding,
            None => {
                let (name, _, kind) = crate::method::decode_selector(self.resolve_symbol(selector));
                if !matches!(kind, SignatureKind::Method(_)) {
                    return Err(RuntimeError::Message(format!("{context}: target has no matching selector")).into());
                }
                let base = self.interner.intern(&name);
                capture
                    .world()
                    .lookup_rest_method(&self.heap, target_class, base)
                    .filter(|binding| {
                        crate::method::InvocationLayout::validate_signature_shape(
                            &self.heap.method(binding.head()).signature,
                            layout.structural_positionals(),
                            layout.labels(),
                            false,
                        )
                        .is_ok()
                    })
                    .ok_or_else(|| RuntimeError::Message(format!("{context}: target has no matching route")))?
            }
        };
        let method = binding.head();
        self.authorize_method_access_as(method, access_class, access_origin)?;
        let candidates = match &binding {
            super::dispatch_world::WorldMethodBinding::Route { arms, .. } => arms
                .iter()
                .map(|arm| arm.ok_or_else(|| RuntimeError::Internal("typed route arm is not installed".into())))
                .collect::<Result<Vec<_>, _>>()?,
            super::dispatch_world::WorldMethodBinding::Direct(method) => vec![*method],
        };
        // Generic-before-arm: G is fixed once over the route; no arm is tested
        // before it is (ROUTE-G-FIRST), and every arm sees the same G.
        let supplied = supply.arguments(route_binder_arity(self, &candidates)?, context)?;
        let generics = fix_route_generics(self, &candidates, supplied, arguments, context)?;
        let arm = match &binding {
            super::dispatch_world::WorldMethodBinding::Direct(method) => *method,
            super::dispatch_world::WorldMethodBinding::Route { head, arms } => {
                match self.select_route_arms(*head, arms, arguments.len())? {
                    super::dispatch::RouteSelection::Selected(arm) => arm,
                    super::dispatch::RouteSelection::NoAdmittingArm(_) => {
                        return Err(RuntimeError::Message(format!("{context}: target route admits no arm for the arguments")).into());
                    }
                }
            }
        };
        let instantiated = instantiate_route_arm(self, &candidates, arm, &generics, arguments, context)?;
        Ok(ResolvedTarget { arm, generics, instantiated })
    }

    /// Activates a resolved target arm and drives it to completion. The caller
    /// owns the stack window and restores its saved length afterwards.
    #[allow(clippy::too_many_arguments)]
    pub(super) fn drive_interception_arm(
        &mut self,
        target: Value,
        resolved: &ResolvedTarget,
        receiver_index: usize,
        selector: Symbol,
        arity: usize,
        access_class: Option<ClassId>,
        access_origin: RuntimeAccessOrigin,
    ) -> VmDriveResult<Value> {
        let layout = self.invocation_layout_for_selector(selector, arity)?;
        self.check_native_reentry()?;
        let frames = self.frames.len();
        let view = ArgumentView::from_layout(receiver_index, layout, access_class, access_origin);
        // Trait-bound arms whose runtime inference needs conformance evidence
        // already fail closed in the shared kernel; interception adds none.
        self.activate_captured_method_as_with_environment(
            target,
            resolved.arm,
            view,
            telos_common::range::SourceRange::default(),
            resolved.instantiated.environment,
            RuntimeConformanceEnvironmentId::EMPTY,
        )?;
        self.enter_native_reentry();
        let result = self.run_until(frames);
        self.leave_native_reentry();
        result
    }

    /// Captures an intercepted call in heap-owned storage.
    ///
    /// The VM selects `Arm` for the evaluated arguments under the caller's `G`
    /// and proves `Arm::Result <: Site::Result` (INT-SITE-ARM). The source
    /// language has no constructor for this capability.
    pub fn capture_intercepted_call(&mut self, request: InterceptionRequest) -> PhResult<Value> {
        if request
            .source_site_contract
            .as_ref()
            .is_some_and(|contract| contract.constructor.owner != telos_semantic::caller_contract::message_declaration())
        {
            return Err(RuntimeError::Internal("interception requires a caller Message contract".into()).into());
        }
        let roots = self.stack.len();
        let result = (|| {
            self.stack.push(request.target);
            self.stack.extend_from_slice(&request.arguments);
            self.check_interception_value(request.target, request.surface)?;
            let resolved = self.resolve_interception_target(
                request.target,
                request.selector,
                &request.arguments,
                request.type_arguments.clone().map_or(GenericSupply::Infer, GenericSupply::Fixed),
                request.access_class,
                request.access_origin,
                "interception capture",
            )?;
            let result_type = resolved.instantiated.result_type
                .ok_or_else(|| RuntimeError::Message("selected interception arm has no published result type".into()))?;
            // Ground keys (INT-REIFIED). Unpublished arm lanes take the exact
            // runtime type of the evaluated argument, which the arm admitted.
            let lanes = resolved.instantiated.argument_types.iter().zip(request.arguments.iter())
                .map(|(declared, argument)| declared.unwrap_or_else(|| crate::typing::reify::runtime_type_of_value(self, *argument)))
                .collect::<Box<[_]>>();
            let selector = telos_common::selector::Selector::decode(self.resolve_symbol(request.selector));
            let elements = selector.slots.iter().zip(lanes.iter()).map(|(slot, ty)| {
                crate::typing::overlay::RuntimeTupleElement {
                    label: match slot {
                        telos_common::selector::SelectorSlot::Label(label) => Some(label.clone().into_boxed_str()),
                        _ => None,
                    },
                    ty: *ty,
                }
            }).collect::<Box<[_]>>();
            let arm_pack = self.runtime_typing_context.overlay.type_ref(crate::typing::overlay::RuntimeOverlayTypeNode::Pack(elements));
            let (site_pack, site_result, contract) = match request.source_site_contract.as_ref() {
                Some(site_contract) => {
                    // Close the caller's Message<TSel, A, R> under the initiating
                    // environment before the capability can outlive that activation.
                    let exact_type = self.data_spec_exact_type(site_contract, request.caller_environment)?;
                    let site_arguments = crate::typing::inspect::arguments(&self.runtime_typing_context, &self.typing_registry, exact_type)
                        .ok_or_else(|| RuntimeError::Internal("interception caller contract is not an applied Message".into()))?;
                    let [_site_selector, site_pack, site_result] = site_arguments.as_slice() else {
                        return Err(RuntimeError::Internal("interception caller contract has no TSel/A/R indices".into()).into());
                    };
                    // The transport contract currently carries the broad Selector type;
                    // exact selector identity remains in request.selector and the call keys.
                    let (site_pack, site_result) = (*site_pack, *site_result);
                    if !crate::typing::inspect::subtype(&self.runtime_typing_context, &self.typing_registry, &self.heap, result_type, site_result) {
                        return Err(RuntimeError::Message("selected interception result does not refine the caller result".into()).into());
                    }
                    let mut contract = (**site_contract).clone();
                    contract.exact_type = None;
                    contract.type_recipe = RuntimeTypeRecipe::Closed(exact_type);
                    (site_pack, site_result, Some(Arc::new(contract)))
                }
                // No caller contract: the site knows exactly what the selected
                // arm knows, so Arm::Result <: Site::Result holds by identity.
                None => (arm_pack, result_type, None),
            };
            let site_key = self.call_key_type(request.surface, request.selector, &resolved.generics, crate::typing::overlay::RuntimeCallKeyPack::Caller(site_pack), site_result, false);
            let arm_key = self.call_key_type(request.surface, request.selector, &resolved.generics, crate::typing::overlay::RuntimeCallKeyPack::Caller(arm_pack), result_type, true);
            let call = InterceptionCall {
                target: request.target,
                selector: request.selector,
                arguments: request.arguments.clone().into_boxed_slice(),
                type_arguments: resolved.generics,
                arm: resolved.arm,
                argument_types: resolved.instantiated.argument_types,
                result_type,
                surface: request.surface,
                site_key,
                arm_key,
                site_contract: contract,
                access_class: request.access_class,
                access_origin: request.access_origin,
            };
            let class = self.interception_class(telos_native_meta::UniverseKey::Invocation)?;
            Ok(Value::obj(self.heap.alloc(Object::Interception(Box::new(InterceptionObject {
                class,
                indices: Box::new([call.surface, call.site_key, call.arm_key]),
                payload: InterceptionPayload::Invocation { call: Arc::new(call), message: None },
            })))))
        })();
        self.stack.truncate(roots);
        result
    }

    /// Exact selector of the call key bound to `parameter` in the active
    /// runtime type environment (`P::Sel`). Non-key bindings fail closed.
    pub(crate) fn call_key_selector_binding(&self, parameter: &telos_type_meta::StableTypeParameterRef) -> Result<Symbol, RuntimeError> {
        let environment = self.frames.last().map(|frame| frame.type_environment).unwrap_or(RuntimeTypeEnvironmentId::EMPTY);
        let binding = self.runtime_type_environments
            .get(environment)
            .and_then(|environment| environment.get(parameter))
            .ok_or_else(|| RuntimeError::Internal(format!("no active runtime type binding for {parameter:?}")))?;
        match crate::typing::inspect::overlay_node(&self.runtime_typing_context, binding) {
            Some(crate::typing::overlay::RuntimeOverlayTypeNode::CallKey(key)) => Ok(key.selector),
            _ => Err(RuntimeError::Message(format!("runtime type binding for {parameter:?} is not a ground call key"))),
        }
    }

    /// Interns a ground runtime `CallKey<S, Sel, G, A>`.
    fn call_key_type(
        &mut self,
        surface: RuntimeTypeRef,
        selector: Symbol,
        generics: &[RuntimeTypeRef],
        pack: crate::typing::overlay::RuntimeCallKeyPack,
        result: RuntimeTypeRef,
        intercepted: bool,
    ) -> RuntimeTypeRef {
        self.runtime_typing_context.overlay.type_ref(crate::typing::overlay::RuntimeOverlayTypeNode::CallKey(Box::new(
            crate::typing::overlay::RuntimeCallKey { surface, selector, generics: generics.into(), pack, result, intercepted },
        )))
    }

    /// Executes the compiler-selected exact ordinary interception handler.
    ///
    /// The selected trait witness identity and all conformance slots come from
    /// `ExecutableInterceptionHandlerSpec`; Site/Arm are added only by stable
    /// selected-callable parameter identity. The proxy creator's captured
    /// authority remains the send authority (PROXY-AUTHORITY).
    fn drive_exact_interception_handler(
        &mut self,
        interceptor: Value,
        invocation: Value,
        call: &InterceptionCall,
        spec: &ExecutableInterceptionHandlerSpec,
        access_class: Option<ClassId>,
        access_origin: RuntimeAccessOrigin,
    ) -> VmDriveResult<Value> {
        if spec.kind == InterceptionHandlerKind::Transformer {
            return Err(RuntimeError::Internal(
                "exact Transformer delivery requires compiler-certified Rekey result metadata".into(),
            )
            .into());
        }

        let source_range = telos_common::range::SourceRange::default();
        let capture = self.capture_dispatch_world_for_send_site(source_range);
        let ground_bindings = [
            (spec.site_parameter.clone(), call.site_key),
            (spec.arm_parameter.clone(), call.arm_key),
        ];
        let (conformance_environment, binding, type_environment) =
            self.materialize_trait_environment_with_ground_bindings_in_world(
                interceptor,
                &spec.handler_invocation,
                &ground_bindings,
                &capture,
            )?;

        let selector = self
            .interner
            .intern(&spec.handler_invocation.requirement.selector.encode());
        let layout = self.invocation_layout_for_selector(selector, 1)?;
        self.stack.push(interceptor);
        self.stack.push(invocation);
        let base_frames = self.frames.len();

        self.call_world_binding_with_selector_as_and_environments(
            &interceptor,
            &binding,
            1,
            selector,
            Some(layout),
            source_range,
            (access_class, access_origin),
            type_environment,
            conformance_environment,
        )?;
        self.check_native_reentry()?;
        self.enter_native_reentry();
        let result = self.run_until(base_frames);
        self.leave_native_reentry();

        result
    }

    /// Executes the handler witness that the proxy's creating site proved.
    ///
    /// The witness method is the one conformance evidence selected, so no
    /// lookup runs and a same-named ordinary member of the interceptor is
    /// never mistaken for the handler. Its callable binds exactly
    /// `<Site, Arm>`; both are bound to the ground call keys built at capture
    /// on top of the bindings the evidence already fixed for the impl.
    fn drive_generated_interception_handler(
        &mut self,
        interceptor: Value,
        invocation: Value,
        call: &InterceptionCall,
        handler: &crate::vm::proxy::GeneratedProxyHandler,
        access_class: Option<ClassId>,
        access_origin: RuntimeAccessOrigin,
    ) -> VmDriveResult<Value> {
        // Site and Arm bind by the compiler-projected stable roles of the
        // selected callable, never by binder position or spelling.
        let witness = &handler.witness;
        let site_parameter = &handler.spec.site_parameter;
        let arm_parameter = &handler.spec.arm_parameter;
        let type_environment = self
            .runtime_type_environments
            .get(witness.type_environment)
            .cloned()
            .ok_or_else(|| RuntimeError::Internal("interception handler witness type environment is unavailable".into()))?
            .with_binding_checked(site_parameter.clone(), call.site_key)
            .and_then(|environment| environment.with_binding_checked(arm_parameter.clone(), call.arm_key))
            .ok_or_else(|| RuntimeError::Internal("interception handler witness already binds Site or Arm differently".into()))?;
        let type_environment = self.runtime_type_environments.intern(type_environment);

        let selector = self.heap.method(witness.method).signature.selector;
        let layout = self.invocation_layout_for_selector(selector, 1)?;
        self.check_native_reentry()?;
        let receiver_index = self.stack.len();
        self.stack.push(interceptor);
        self.stack.push(invocation);
        let frames = self.frames.len();
        let view = ArgumentView::from_layout(receiver_index, layout, access_class, access_origin);
        self.activate_captured_binding_as_with_environment(
            interceptor,
            &witness.world_binding(),
            view,
            telos_common::range::SourceRange::default(),
            type_environment,
            witness.conformance_environment,
        )?;
        self.enter_native_reentry();
        let result = self.run_until(frames);
        self.leave_native_reentry();
        result
    }

    /// Captures the call and delivers the invocation to
    /// `interceptor.intercept(around:)`.
    ///
    /// The handler's `Site` and `Arm` are the ground call keys built at
    /// capture (INT-REIFIED), so `around` runs under a fully fixed `G` and its
    /// `Arm::Result` reduces through the key. No erased instantiation is ever
    /// inferred (INT-NO-ERASURE).
    pub fn deliver_interception(&mut self, interceptor: Value, request: InterceptionRequest) -> VmDriveResult<Value> {
        let access_class = request.access_class;
        let access_origin = request.access_origin;
        let exact_handler = request.handler.clone();
        let transform = request.transform.clone();
        let external_contract = request.external_contract.clone();
        let caller_environment = request.caller_environment;
        if transform.is_some() && !matches!(exact_handler, InterceptionHandler::Generated(_)) {
            return Err(RuntimeError::Internal("a transforming interception requires the generated exact handler".into()).into());
        }
        let roots = self.stack.len();
        self.stack.push(interceptor);
        let result = (|| {
            let invocation = self.capture_intercepted_call(request)?;
            self.stack.push(invocation);
            let call = self.interception_call(invocation, false)?;
            if let InterceptionHandler::Projected(spec) = &exact_handler {
                let value = self.drive_exact_interception_handler(
                    interceptor,
                    invocation,
                    &call,
                    spec,
                    access_class,
                    access_origin,
                )?;
                self.stack.push(value);
                // Exact ordinary Interceptor returns under the retained source
                // Arm contract. Transformer delivery is rejected above until
                // independently certified Rekey result metadata is present.
                self.check_interception_value(value, call.result_type)?;
                Ok(value)
            } else if let InterceptionHandler::Generated(handler) = &exact_handler {
                let expected_kind = if transform.is_some() { InterceptionHandlerKind::Transformer } else { InterceptionHandlerKind::Interceptor };
                if handler.spec.kind != expected_kind {
                    return Err(RuntimeError::Internal(format!(
                        "generated proxy delivers to a {:?} handler where a {expected_kind:?} is required",
                        handler.spec.kind
                    ))
                    .into());
                }
                // A transforming handler's result authority is the Rekey of
                // the actually selected source arm, built before the handler
                // runs and independently of its declared return type.
                let expected = match transform.as_deref() {
                    Some(transform) => self.rekey_selected_arm(transform, &call)?,
                    None => call.result_type,
                };
                let value = self.drive_generated_interception_handler(interceptor, invocation, &call, handler, access_class, access_origin)?;
                self.stack.push(value);
                // Ordinary: `Arm::Result`. Transforming: `Rekey<Arm, T>::Result`.
                self.check_interception_value(value, expected)?;
                // The transformed caller called the generated surface; its own
                // mapped result contract is the separate return boundary.
                if let Some(external) = external_contract.as_ref() {
                    let caller_result = self.external_caller_result(external, caller_environment)?;
                    self.check_interception_value(value, caller_result)?;
                }
                Ok(value)
            } else {
                // Compatibility path for existing native/manual callers.
                // Generated proxy synthesis must supply an exact descriptor and
                // must not rely on this arity-based handler rediscovery.
                let selector = self.interner.intern(INTERCEPT_SELECTOR);
                let receiver_index = self.stack.len();
                self.stack.push(interceptor);
                self.stack.push(invocation);
                let resolved = self.resolve_interception_target(
                    interceptor,
                    selector,
                    &[invocation],
                    GenericSupply::Handler {
                        surface: call.surface,
                        site: call.site_key,
                        arm: call.arm_key,
                    },
                    access_class,
                    access_origin,
                    "interception handler delivery",
                )?;
                let value = self.drive_interception_arm(
                    interceptor,
                    &resolved,
                    receiver_index,
                    selector,
                    1,
                    access_class,
                    access_origin,
                )?;
                self.stack.push(value);
                let expected = resolved
                    .instantiated
                    .result_type
                    .unwrap_or(call.result_type);
                self.check_interception_value(value, expected)?;
                Ok(value)
            }
        })();
        self.stack.truncate(roots);
        result
    }

    /// Builds the result-only `Rekey<Arm, T>` of the actually selected source
    /// arm and returns its result.
    ///
    /// The pre-lowered `F<Arm::Result>` recipe is grounded with the stable
    /// law `Arm` parameter bound to the captured intercepted source arm key;
    /// the target key keeps that arm's selector, `G` and pack and changes only
    /// the surface and the result. Nothing here reads the handler's declared
    /// return type or the caller Site.
    fn rekey_selected_arm(
        &mut self,
        transform: &crate::vm::proxy::ProxyTransformSpec,
        call: &InterceptionCall,
    ) -> Result<RuntimeTypeRef, RuntimeError> {
        if call.surface != transform.source_surface {
            return Err(RuntimeError::Internal("transforming proxy call is not indexed by its source surface".into()));
        }
        let witness = crate::typing::environment::ground_result_rekey_witness(
            transform.mapped_result,
            transform.arm_parameter.clone(),
            call.arm_key,
            transform.source_surface,
            transform.target_surface,
            &transform.law_environment,
            &mut self.runtime_typing_context,
            &self.typing_registry,
        )
        .ok_or_else(|| RuntimeError::Message("transforming proxy cannot ground the selected arm's Rekey result".into()))?;
        let target_key = self
            .runtime_typing_context
            .overlay
            .rekey_result_call_key(call.arm_key, &witness)
            .ok_or_else(|| RuntimeError::Internal("transforming proxy cannot construct the selected arm's Rekey key".into()))?;
        match crate::typing::inspect::overlay_node(&self.runtime_typing_context, target_key) {
            Some(crate::typing::overlay::RuntimeOverlayTypeNode::CallKey(key)) => Ok(key.result),
            _ => Err(RuntimeError::Internal("Rekey did not produce a ground call key".into())),
        }
    }

    /// The result index `R` of a transformed caller's `Message<TSel, A, R>`.
    fn external_caller_result(
        &mut self,
        contract: &DataConstructionLoweringSpec,
        caller_environment: RuntimeTypeEnvironmentId,
    ) -> PhResult<RuntimeTypeRef> {
        if contract.constructor.owner != telos_semantic::caller_contract::message_declaration() {
            return Err(RuntimeError::Internal("transformed caller contract is not a Message".into()).into());
        }
        let exact_type = self.data_spec_exact_type(contract, caller_environment)?;
        let arguments = crate::typing::inspect::arguments(&self.runtime_typing_context, &self.typing_registry, exact_type)
            .ok_or_else(|| RuntimeError::Internal("transformed caller contract is not an applied Message".into()))?;
        let [_selector, _pack, result] = arguments.as_slice() else {
            return Err(RuntimeError::Internal("transformed caller contract has no TSel/A/R indices".into()).into());
        };
        Ok(*result)
    }

    pub(crate) fn interception_call(&self, receiver: Value, proceed: bool) -> Result<Arc<InterceptionCall>, RuntimeError> {
        let expected = if proceed { "Proceed" } else { "Invocation" };
        let object = receiver.as_obj().and_then(|id| self.heap.try_get(id));
        match object {
            Some(Object::Interception(object)) => match (&object.payload, proceed) {
                (InterceptionPayload::Invocation { call, .. }, false)
                | (InterceptionPayload::Proceed { call }, true) => Ok(Arc::clone(call)),
                _ => Err(RuntimeError::Type { expected, found: receiver.type_name() }),
            },
            _ => Err(RuntimeError::Type { expected, found: receiver.type_name() }),
        }
    }

    /// Creates a repeatable continuation retaining the complete selected-arm contract.
    pub fn capture_proceed(&mut self, invocation: Value) -> Result<Value, RuntimeError> {
        let call = self.interception_call(invocation, false)?;
        let roots = self.stack.len();
        self.stack.push(invocation);
        let result = (|| {
            let class = self.interception_class(telos_native_meta::UniverseKey::Proceed)?;
            Ok(Value::obj(self.heap.alloc(Object::Interception(Box::new(InterceptionObject {
                class,
                indices: Box::new([call.surface, call.arm_key]),
                payload: InterceptionPayload::Proceed { call },
            })))))
        })();
        self.stack.truncate(roots);
        result
    }

    /// `Site::Generics` as a `PositionalPack<TypeDescriptor>`. Leaves its
    /// temporaries on the stack; callers restore their saved length.
    pub(crate) fn interception_type_argument_pack(&mut self, call: &InterceptionCall) -> PhResult<Value> {
        let mut generics = Vec::with_capacity(call.type_arguments.len());
        for &argument in &call.type_arguments {
            let descriptor = crate::typing::descriptor_materialize::reify_runtime_type(self, argument)
                .map_err(|error| RuntimeError::Message(format!("interception type argument cannot be reified: {error:?}")))?;
            self.stack.push(descriptor);
            generics.push(descriptor);
        }
        crate::product::finish_pack_value(self, generics, Vec::new())
    }

    pub(crate) fn interception_message(&mut self, receiver: Value) -> PhResult<Value> {
        let call = self.interception_call(receiver, false)?;
        if let Some(Object::Interception(object)) = receiver.as_obj().and_then(|id| self.heap.try_get(id))
            && let InterceptionPayload::Invocation { message: Some(message), .. } = &object.payload
        {
            return Ok(*message);
        }
        let roots = self.stack.len();
        self.stack.push(receiver);
        let result = (|| {
            let generics = self.interception_type_argument_pack(&call)?;
            self.stack.push(generics);
            let message = self.reify_message_parts(call.selector, &call.arguments, generics, call.site_contract.as_deref())?;
            if let Some(Object::Interception(object)) = receiver.as_obj().map(|id| self.heap.get_mut(id))
                && let InterceptionPayload::Invocation { message: cached, .. } = &mut object.payload
            {
                *cached = Some(message);
            }
            Ok(message)
        })();
        self.stack.truncate(roots);
        result
    }

    pub(crate) fn check_interception_value(&mut self, value: Value, expected: RuntimeTypeRef) -> Result<(), RuntimeError> {
        match reflected_value_membership(self, value, expected) {
            ReflectedMembership::Member => Ok(()),
            ReflectedMembership::NotMember => Err(RuntimeError::Message("value does not satisfy the selected interception contract".into())),
            ReflectedMembership::Unavailable => Err(RuntimeError::Message("interception contract requires unavailable runtime membership evidence".into())),
        }
    }

    /// Starts a fresh target send with fixed `G` and captured lexical authority.
    ///
    /// `target` replaces the captured target for `forward(to:)` and must
    /// satisfy the captured surface `S`. `replacement` is an `Arm::Arguments`
    /// Pack checked against the captured arm contract.
    pub(crate) fn resume_interception(
        &mut self,
        capability: Value,
        target: Option<Value>,
        replacement: Option<Value>,
        proceed: bool,
        explicit_target_authority: Option<(Option<ClassId>, RuntimeAccessOrigin)>,
    ) -> VmDriveResult<Value> {
        if target.is_some() != explicit_target_authority.is_some() {
            return Err(RuntimeError::Internal(
                "explicit interception target and forwarding authority must be supplied together".into(),
            )
            .into());
        }
        let call = self.interception_call(capability, proceed)?;
        let roots = self.stack.len();
        self.stack.push(capability);
        if let Some(target) = target { self.stack.push(target); }
        if let Some(replacement) = replacement { self.stack.push(replacement); }
        let result = (|| {
            let target = match target {
                Some(target) => {
                    self.check_interception_value(target, call.surface)?;
                    target
                }
                None => call.target,
            };
            let arguments = match replacement {
                Some(pack) => self.interception_pack_arguments(call.selector, pack)?,
                None => call.arguments.to_vec(),
            };
            if arguments.len() != call.argument_types.len() {
                return Err(RuntimeError::Message("replacement arguments have the wrong interception shape".into()).into());
            }
            for (&argument, expected) in arguments.iter().zip(call.argument_types.iter()) {
                if let Some(expected) = *expected {
                    self.check_interception_value(argument, expected)?;
                }
            }
            let (target_access_class, target_access_origin) =
                explicit_target_authority.unwrap_or((call.access_class, call.access_origin));
            let receiver_index = self.stack.len();
            self.stack.push(target);
            self.stack.extend_from_slice(&arguments);
            let resolved = self.resolve_interception_target(
                target,
                call.selector,
                &arguments,
                GenericSupply::Fixed(call.type_arguments.to_vec()),
                target_access_class,
                target_access_origin,
                "interception target send",
            )?;
            let value = self.drive_interception_arm(
                target,
                &resolved,
                receiver_index,
                call.selector,
                arguments.len(),
                target_access_class,
                target_access_origin,
            )?;
            self.stack.push(value);
            // ROUTE-MONOTONE: a fresh, more-specific arm still returns Arm::Result.
            self.check_interception_value(value, call.result_type)?;
            Ok(value)
        })();
        self.stack.truncate(roots);
        result
    }

    fn interception_pack_arguments(&mut self, selector: Symbol, pack: Value) -> Result<Vec<Value>, RuntimeError> {
        let view = self.pack_view_value(pack)
            .ok_or(RuntimeError::Type { expected: "Pack", found: pack.type_name() })?;
        let positionals = view.positionals();
        let labeled = view.labeled_entries();
        let (name, slots, kind) = crate::method::decode_selector(self.resolve_symbol(selector));
        let assigned = matches!(kind, SignatureKind::Setter | SignatureKind::SubscriptSet(_));
        let positional_count = slots.iter().filter(|slot| slot.is_none()).count() + usize::from(assigned);
        let labeled_count = slots.iter().filter(|slot| slot.is_some()).count();
        if positionals.len() != positional_count || labeled.len() != labeled_count {
            return Err(RuntimeError::Message(format!("replacement Pack does not match {name}")));
        }
        let mut positional = positionals.into_iter();
        let mut arguments = Vec::with_capacity(slots.len() + usize::from(assigned));
        for slot in slots {
            let value = match slot {
                None => positional.next(),
                Some(label) => labeled.iter().find(|(key, _)| self.resolve_symbol(*key) == label).map(|(_, value)| *value),
            }.ok_or_else(|| RuntimeError::Message("replacement Pack has a missing selector slot".into()))?;
            arguments.push(value);
        }
        if assigned {
            arguments.push(positional.next().ok_or_else(|| RuntimeError::Message("replacement Pack has no assigned value".into()))?);
        }
        Ok(arguments)
    }
}

#[cfg(test)]
mod tests {
    use crate::method::{SignatureKind, encode_selector};
    use crate::value::Value;
    use crate::vm::VM;

    fn pack(vm: &mut VM, positionals: Vec<Value>, labeled: &[(&str, Value)]) -> Value {
        let labeled = labeled.iter().map(|(label, value)| (vm.get_or_intern(label), *value)).collect();
        crate::product::finish_pack_value(vm, positionals, labeled).expect("replacement Pack")
    }

    fn selector(vm: &mut VM, name: &str, labels: &[Option<&str>], kind: SignatureKind) -> crate::interner::Symbol {
        let labels = labels.iter().map(|label| label.map(str::to_string)).collect::<Vec<_>>();
        let text = encode_selector(name, &labels, kind);
        vm.get_or_intern(&text)
    }

    /// A zero-slot setter must count its assigned value without underflow.
    #[test]
    fn setter_replacement_pack_counts_assigned_value_without_underflow() {
        let mut vm = VM::new_kernel();
        let setter = selector(&mut vm, "count", &[], SignatureKind::Setter);
        let replacement = pack(&mut vm, vec![Value::int(7)], &[]);
        assert_eq!(vm.interception_pack_arguments(setter, replacement).expect("setter Pack"), vec![Value::int(7)]);
        let empty = Value::empty_pack();
        assert!(vm.interception_pack_arguments(setter, empty).is_err());
        let labeled = pack(&mut vm, vec![Value::int(7)], &[("extra", Value::int(1))]);
        assert!(vm.interception_pack_arguments(setter, labeled).is_err());
    }

    /// Labels bind by selector slot, independent of Pack entry order.
    #[test]
    fn labeled_replacement_pack_maps_to_physical_selector_order() {
        let mut vm = VM::new_kernel();
        let render = selector(&mut vm, "render", &[None, Some("debug")], SignatureKind::Method(2));
        let replacement = pack(&mut vm, vec![Value::int(1)], &[("debug", Value::bool(false))]);
        assert_eq!(
            vm.interception_pack_arguments(render, replacement).expect("labeled Pack"),
            vec![Value::int(1), Value::bool(false)],
        );
        let missing = pack(&mut vm, vec![Value::int(1)], &[("verbose", Value::bool(false))]);
        assert!(vm.interception_pack_arguments(render, missing).is_err());
        let positional = pack(&mut vm, vec![Value::int(1), Value::bool(false)], &[]);
        assert!(vm.interception_pack_arguments(render, positional).is_err());
    }

    /// A subscript setter keeps its assigned value as the final physical lane.
    #[test]
    fn subscript_set_replacement_pack_appends_assigned_value() {
        let mut vm = VM::new_kernel();
        let put = selector(&mut vm, "", &[None], SignatureKind::SubscriptSet(1));
        let replacement = pack(&mut vm, vec![Value::int(3), Value::int(9)], &[]);
        assert_eq!(
            vm.interception_pack_arguments(put, replacement).expect("subscript Pack"),
            vec![Value::int(3), Value::int(9)],
        );
        let short = pack(&mut vm, vec![Value::int(3)], &[]);
        assert!(vm.interception_pack_arguments(put, short).is_err());
    }

    /// Non-capability receivers never expose interception state.
    #[test]
    fn interception_call_rejects_foreign_receivers() {
        let vm = VM::new_kernel();
        assert!(vm.interception_call(Value::int(1), false).is_err());
        assert!(vm.interception_call(Value::int(1), true).is_err());
    }
}
