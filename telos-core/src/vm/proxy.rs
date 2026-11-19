//! Generated proxy types and proxy stub activation.
//!
//! A proxy is an instance of a VM-generated class with one stub per routable
//! entry of the wrapped target (INT-STUB-PER-ROUTE). The target and the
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
use crate::method::{MemberVisibility, MethodKind, MethodObject, ProxyStubDelivery, ProxyStubRuntimeSpec, RuntimeAccessOrigin};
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
    /// Every stub delivers the call to a result-mapping transformer and
    /// checks its result against the selected arm's `Rekey` result
    /// (`Proxy.transforming(target:via:)`).
    Transforming,
    /// Every stub forwards to the target with no handler; only the stubbed
    /// selectors are reachable (`Capability.attenuate`).
    Attenuating,
}

/// Cache key of one generated proxy type.
///
/// It holds every input that shapes the generated stubs: the exposed surface,
/// the creator's viewing authority, the synthesis mode, the handler witness
/// and the exact stub shape, which already reflects the dispatch world the
/// proxy was created in.
/// Target allocation identity is deliberately absent, so two targets of one
/// class share a proxy type.
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub struct ProxyTypeKey {
    /// Exposed surface `S`.
    surface: RuntimeTypeRef,
    /// Lexical class of the creating code.
    access_class: Option<ClassId>,
    /// Access origin of the creating module.
    access_origin: RuntimeAccessOrigin,
    /// Delivery mode shared by every stub.
    mode: ProxySynthesisMode,
    /// Handler witness the creating site proved, shared by every stub.
    handler: Option<RuntimeConformanceSlot>,
    /// Stable `Site`/`Arm` roles of the compiler-selected handler callable.
    roles: Option<(StableTypeParameterRef, StableTypeParameterRef)>,
    /// Compiler-certified live handler candidates of the creating site.
    live: Option<crate::modules::semantic_lowering::InterceptionHandlerLiveSpec>,
    /// Closed result map `F` of a transforming proxy.
    transform: Option<RuntimeTypeRef>,
    /// Stubbed selectors with the target method each stub was shaped from.
    shape: Box<[(Symbol, ObjRef)]>,
}

/// Retained handler evidence of one generated proxy type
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

/// Canonical result-only `Rekey` law of `MapResults<F>`, read from the
/// compiled return type of `Proxy.rekeyedResult<F, S, Arm>`:
/// `Rekey<Arm, S::Surface::MapResults<F>>::Result = F<Arm::Result>`.
#[derive(Debug, Clone)]
pub struct ProxyRekeyLaw {
    /// Pre-lowered mapped-result template `F<Arm::Result>`.
    pub mapped_result: RuntimeTypeRecipe,
    /// The law's transform parameter `F`.
    pub transform_parameter: StableTypeParameterRef,
    /// The law's source surface parameter `S`.
    pub surface_parameter: StableTypeParameterRef,
    /// The law's selected-arm parameter `Arm`.
    pub arm_parameter: StableTypeParameterRef,
}

/// Immutable proxy-construction product of one result-mapping proxy type.
///
/// It belongs to the construction relation between the source surface `S`
/// and the generated surface `S::MapResults<F>`, never to a route arm or to a
/// handler's declared return type. Every stub of the generated type shares
/// it; per-call state (target, transformer, selected arm) stays outside.
#[derive(Debug, Clone)]
pub struct ProxyTransformSpec {
    /// Source surface `S` that Site and Arm keys are indexed by.
    pub source_surface: RuntimeTypeRef,
    /// Generated target surface: the generated proxy type itself.
    pub target_surface: RuntimeTypeRef,
    /// Closed result map `F`, certified at the creating send.
    pub transform: RuntimeTypeRef,
    /// Exact `TransformSend` handler with stable `Site`/`Arm` roles.
    pub handler: Arc<GeneratedProxyHandler>,
    /// Pre-lowered mapped-result recipe, parameterized by `arm_parameter`.
    pub mapped_result: RuntimeTypeRecipe,
    /// Stable parameter of `mapped_result` that denotes the selected arm.
    pub arm_parameter: StableTypeParameterRef,
    /// Bindings of the law's other parameters (`F`, `S`) for this proxy.
    pub law_environment: RuntimeTypeEnvironment,
}

impl ProxyTypeKey {
    /// Heap handles the key retains, so a cached type's inputs stay alive.
    pub(crate) fn roots(&self) -> impl Iterator<Item = ObjRef> + '_ {
        self.access_class
            .into_iter()
            .chain(self.access_origin.module)
            .chain(self.access_origin.package)
            .chain(self.shape.iter().map(|(_, method)| *method))
            .chain(self.handler.iter().flat_map(RuntimeConformanceSlot::handles))
    }
}

/// The construction inputs a transforming creation adds to synthesis.
pub(crate) type ProxyTransformInputs<'a> = (&'a ExecutableProxyCreationSpec, RuntimeTypeEnvironmentId, ProxyRekeyLaw);

impl VM {
    /// Source surface of a generated proxy instance, if `value` is one.
    pub(crate) fn generated_proxy_source_surface(&self, value: Value) -> Option<RuntimeTypeRef> {
        let obj = value.as_obj()?;
        if !matches!(self.heap.try_get(obj), Some(Object::Instance(_))) {
            return None;
        }
        let class = value.class(self);
        if let Some(surface) = self
            .heap
            .class(class)
            .methods
            .values()
            .find_map(|&method| self.heap.method(method).proxy_stub.as_ref().map(|spec| spec.source_surface))
        {
            return Some(surface);
        }
        self.proxy_types.iter().find_map(|(key, &cls)| (cls == class).then_some(key.surface))
    }

    /// Lexical authority of the code that called the currently executing
    /// source member (PROXY-AUTHORITY).
    ///
    /// `Proxy(of:via:)` and `Capability.attenuate` are source members that
    /// call an internal native. The active frame is therefore the Universe
    /// member's own; the frame below it belongs to the creating call site.
    pub(crate) fn proxy_creator_authority(&self) -> (Option<ClassId>, RuntimeAccessOrigin) {
        let Some(frame) = self.frames.len().checked_sub(2).and_then(|index| self.frames.get(index)) else {
            return (None, RuntimeAccessOrigin::none());
        };
        let closure = self.heap.closure(frame.closure);
        (closure.lexical_class, self.access_origin_for_module(closure.module))
    }

    /// Handler witness proved by the creating call of `Proxy(of:via:)`.
    ///
    /// `Proxy(of:via:)` requires `I |= Intercept<T::Surface>`, so its
    /// activation carries the selected witness for the trait's one
    /// requirement as conformance evidence. The frame contract is the one
    /// [`VM::proxy_creator_authority`] relies on: the active frame is the
    /// Universe member's own. `None` means that frame carries no handler
    /// evidence.
    pub(crate) fn proxy_creator_handler_witness(&self, handler_selector: &str) -> Option<RuntimeConformanceSlot> {
        let frame = self.frames.last()?;
        let environment = self.runtime_conformance_environments.get(frame.conformance_environment)?;
        environment
            .slots
            .iter()
            .flatten()
            .find(|slot| self.resolve_symbol(self.heap.method(slot.method).signature.selector) == handler_selector)
            .cloned()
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
                    .proxy_creator_handler_witness(&selector)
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
            ExecutableProxyCreationHandler::Forwarded(forwarded_kind) => {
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
                let witness = self
                    .proxy_creator_handler_witness(selector)
                    .ok_or_else(|| RuntimeError::Internal(format!("generated proxy creation has no conformance witness for `{selector}`")))?;
                let binder = crate::primitive::route_reflection::method_binder_parameters(self, witness.method)
                    .ok_or_else(|| RuntimeError::Internal("generated proxy handler witness publishes no generic binder".into()))?;
                if binder.len() != 2 {
                    return Err(RuntimeError::Internal("generated proxy handler witness must bind exactly <Site, Arm>".into()).into());
                }
                let callable = self
                    .detached_method_objects
                    .iter()
                    .find_map(|(id, &method)| (method == witness.method).then(|| id.clone()));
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

    /// The canonical result-only `Rekey` law, read from the compiled
    /// signature of `Proxy.rekeyedResult<F, S, Arm>` on `proxy_class`.
    pub(crate) fn proxy_rekey_law(&mut self, proxy_class: Value) -> PhResult<ProxyRekeyLaw> {
        let selector = self.interner.intern("rekeyedResult()");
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
            .ok_or_else(|| RuntimeError::Internal("Proxy.rekeyedResult law is not installed".into()))?;
        let template = crate::primitive::route_reflection::arm_result_template(self, method)
            .ok_or_else(|| RuntimeError::Internal("Proxy.rekeyedResult law publishes no result recipe".into()))?;
        let binder = crate::primitive::route_reflection::method_binder_parameters(self, method)
            .ok_or_else(|| RuntimeError::Internal("Proxy.rekeyedResult law publishes no generic binder".into()))?;
        let [transform_parameter, surface_parameter, arm_parameter] = binder.as_slice() else {
            return Err(RuntimeError::Internal("Proxy.rekeyedResult law must bind exactly <F, S, Arm>".into()).into());
        };
        Ok(ProxyRekeyLaw {
            mapped_result: RuntimeTypeRecipe::Template(template),
            transform_parameter: transform_parameter.clone(),
            surface_parameter: surface_parameter.clone(),
            arm_parameter: arm_parameter.clone(),
        })
    }

    /// Entries that receive a stub, most-derived first.
    ///
    /// `shape_class` is the class of the promised surface `S`, never the
    /// target's own class (PROXY-SHAPE-FROM-S): every instance entry declared
    /// below the root classes that the creator may access. `only` restricts
    /// the shape to the selectors of a structural `S`. Reserved root selectors
    /// are excluded by selector identity, wherever they are declared
    /// (PROXY-ROOT-LOCAL).
    fn proxy_stub_shape(
        &self,
        shape_class: ClassId,
        access_class: Option<ClassId>,
        access_origin: RuntimeAccessOrigin,
        only: Option<&[Symbol]>,
    ) -> Box<[(Symbol, ObjRef)]> {
        let roots = [
            self.universe.classes.any_class,
            self.universe.classes.object_class,
            self.universe.classes.value_class,
        ];
        let mut shape: Vec<(Symbol, ObjRef)> = Vec::new();
        let mut class = Some(shape_class);
        while let Some(current) = class.filter(|current| !roots.contains(current)) {
            for (&selector, &method) in self.heap.class(current).methods.iter() {
                if shape.iter().any(|(seen, _)| *seen == selector) {
                    continue;
                }
                if only.is_some_and(|only| !only.contains(&selector)) {
                    continue;
                }
                if crate::modules::semantic_lowering::RESERVED_ROOT_SELECTORS.contains(&self.resolve_symbol(selector)) {
                    continue;
                }
                if self.authorize_method_access_as(method, access_class, access_origin).is_err() {
                    continue;
                }
                shape.push((selector, method));
            }
            class = self.heap.class(current).superclass;
        }
        shape.into_boxed_slice()
    }

    /// Returns the generated proxy type for `key`, synthesizing it on a miss.
    fn proxy_type(
        &mut self,
        key: ProxyTypeKey,
        target_class: ClassId,
        handler: Option<Arc<GeneratedProxyHandler>>,
        law: Option<ProxyRekeyLaw>,
    ) -> PhResult<ClassId> {
        if let Some(class) = self.proxy_types.get(&key) {
            return Ok(*class);
        }
        let name = match key.mode {
            ProxySynthesisMode::Intercepting => format!("Proxy<{}>", self.heap.class(target_class).name),
            ProxySynthesisMode::Transforming => format!("TransformingProxy<{}>", self.heap.class(target_class).name),
            ProxySynthesisMode::Attenuating => format!("Capability<{}>", self.heap.class(target_class).name),
        };
        let object_class = self.universe.classes.object_class;
        let class = self.create_runtime_class_pair(&name, Some(object_class));
        let roots = self.stack.len();
        self.stack.push(Value::obj(class));
        let result: PhResult<ClassId> = (|| {
            let missing_handler = || RuntimeError::Internal("generated intercepting proxy type has no exact handler".into());
            let delivery = match key.mode {
                ProxySynthesisMode::Intercepting => ProxyStubDelivery::Intercept {
                    interceptor_slot: INTERCEPTOR_SLOT,
                    handler: handler.clone().ok_or_else(missing_handler)?,
                    transform: None,
                },
                ProxySynthesisMode::Transforming => {
                    let handler = handler.clone().ok_or_else(missing_handler)?;
                    let law = law
                        .clone()
                        .ok_or_else(|| RuntimeError::Internal("generated transforming proxy type has no Rekey law".into()))?;
                    let transform = key
                        .transform
                        .ok_or_else(|| RuntimeError::Internal("generated transforming proxy type has no certified transform".into()))?;
                    let target_surface = self
                        .runtime_typing_context
                        .overlay
                        .type_ref(crate::typing::overlay::RuntimeOverlayTypeNode::Nominal { class });
                    let law_environment =
                        RuntimeTypeEnvironment::new(vec![(law.transform_parameter.clone(), transform), (law.surface_parameter.clone(), key.surface)]);
                    ProxyStubDelivery::Intercept {
                        interceptor_slot: INTERCEPTOR_SLOT,
                        handler: Arc::clone(&handler),
                        transform: Some(Arc::new(ProxyTransformSpec {
                            source_surface: key.surface,
                            target_surface,
                            transform,
                            handler,
                            mapped_result: law.mapped_result,
                            arm_parameter: law.arm_parameter,
                            law_environment,
                        })),
                    }
                }
                ProxySynthesisMode::Attenuating => ProxyStubDelivery::Forward,
            };
            let spec = Arc::new(ProxyStubRuntimeSpec {
                source_surface: key.surface,
                delivery,
                target_slot: TARGET_SLOT,
                access_class: key.access_class,
                access_origin: key.access_origin,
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
                // A generated stub is a new implementation of the promised
                // surface entry, but it retains that entry's published
                // callable contract. Interception must construct the selected
                // Arm key before activating the stub, and therefore cannot
                // recover argument/result types from the eventual runtime
                // value. Keeping the source callable metadata in the VM side
                // table also makes proxy stacking closed under interception:
                // a later proxy may treat this stub as its target entry.
                let source_callable = self.typing_registry.method_semantics.get(target_method);
                let signature = self.heap.method(target_method).signature.clone();
                let mut stub = MethodObject::new(signature, MethodKind::ProxyStub, Some(class));
                stub.visibility = MemberVisibility::Public;
                stub.access_owner = None;
                stub.origin = key.access_origin;
                stub.proxy_stub = Some(Arc::clone(&spec));
                let stub = self.heap.alloc(Object::Method(Box::new(stub)));
                if let Some(callable) = source_callable {
                    self.typing_registry.method_semantics.insert_if_consistent(stub, callable).map_err(|existing| {
                        RuntimeError::Internal(format!(
                            "generated proxy stub {stub:?} has conflicting callable metadata {existing:?}; source entry requires {callable:?}"
                        ))
                    })?;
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
    /// The frame contract is the one [`VM::proxy_creator_authority`] relies
    /// on: the active frame is the Universe member's own, and the frame below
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
    /// target's class (PROXY-SHAPE-FROM-S). `only` is the selector set of a
    /// structural surface certified at the creating site; without it,
    /// `surface` must be a reified nominal `S`, whose class fixes the shape so
    /// a target of a subclass exposes only what `S` declares. With neither,
    /// creation fails closed. `surface` is also the `S` interception reports;
    /// for a structural surface, which has no runtime type form, the target's
    /// exact runtime type stands in, since the creating site proved the target
    /// satisfies `S`. `handler` is the witness the creating site proved for the
    /// interceptor; an intercepting or transforming proxy without one fails closed.
    /// The creator's authority is captured in every stub (PROXY-AUTHORITY).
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
        let (transform, law) = match transform {
            Some((creation, creator_env, law)) => {
                let recipe = creation
                    .transform
                    .ok_or_else(|| RuntimeError::Message("Proxy.transforming has no compiler-certified closed transform at this call site".into()))?;
                let env = self
                    .runtime_type_environments
                    .get(creator_env)
                    .cloned()
                    .ok_or_else(|| RuntimeError::Internal("missing creator runtime type environment".into()))?;
                let resolved = crate::typing::environment::instantiate_ground_type_recipe(
                    recipe,
                    &env,
                    &mut self.runtime_typing_context,
                    &self.typing_registry,
                )
                .ok_or_else(|| RuntimeError::Message("Proxy.transforming could not ground its result transform at this call site".into()))?;
                (Some(resolved), Some(law))
            }
            None => (None, None),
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
            let shape_class = match (only, nominal_surface) {
                // A structural `S`: its certified selectors are looked up on
                // the target, which the creating site proved satisfies `S`.
                (Some(_), _) => target.class(self),
                (None, Some(class)) => class,
                (None, None) => {
                    return Err(RuntimeError::Message(
                        "generated proxy creation has no static surface: neither certified creation evidence nor a reified nominal surface".into(),
                    )
                    .into());
                }
            };
            let surface = match (only, surface) {
                // A structural `S` has no runtime type form; the creating
                // site proved `T <: S`, so the target's exact type stands in.
                (Some(_), _) | (None, None) => crate::typing::reify::runtime_type_of_value(self, target),
                (None, Some(surface)) => {
                    self.check_interception_value(target, surface)?;
                    surface
                }
            };
            let target_class = shape_class;
            let (access_class, access_origin) = authority;
            let shape = self.proxy_stub_shape(shape_class, access_class, access_origin, only);
            let key = ProxyTypeKey {
                surface,
                access_class,
                access_origin,
                mode,
                handler: handler.as_ref().map(|handler| handler.witness.clone()),
                roles: handler
                    .as_ref()
                    .map(|handler| (handler.site_parameter.clone(), handler.arm_parameter.clone())),
                live: handler.as_ref().map(|handler| handler.live.clone()),
                transform,
                shape,
            };
            let class = self.proxy_type(key, target_class, handler, law)?;
            let mut instance = InstanceObject::new(class, self.heap.class(class).field_count);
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
        let checked_return = match checked_return {
            Some(boundary) => Some(boundary),
            None => self.prepare_checked_return_boundary(selector, send_site.as_ref())?,
        };
        let external_site_contract = send_site.as_ref().and_then(|site| site.checked_site()).cloned();
        let spec = self
            .heap
            .method(method)
            .proxy_stub
            .clone()
            .ok_or_else(|| RuntimeError::Internal("ProxyStub method has no typed interception runtime metadata".into()))?;
        let receiver = self.stack[receiver_idx];
        let slots = match receiver.as_obj().and_then(|id| self.heap.try_get(id)) {
            Some(Object::Instance(instance)) => instance.slots.clone(),
            _ => return Err(RuntimeError::Internal("proxy stub activated on a receiver that is not a generated proxy".into()).into()),
        };
        let slot = |index: u16| {
            slots
                .get(usize::from(index))
                .copied()
                .ok_or_else(|| RuntimeError::Internal("generated proxy is missing a hidden slot".into()))
        };
        let target = slot(spec.target_slot)?;
        let arguments = self.stack[receiver_idx + 1..receiver_idx + 1 + arity].to_vec();
        let value = match &spec.delivery {
            // PROXY-FINAL-MEDIATED: finality limits inheritance only; a final
            // target entry reaches the interceptor like any other.
            ProxyStubDelivery::Intercept {
                interceptor_slot,
                handler,
                transform,
            } => {
                let interceptor = slot(*interceptor_slot)?;
                // An ordinary proxy retains the initiating send site directly.
                // A transforming proxy's caller called the mapped surface: its
                // checked contract is the external return boundary only, and the
                // source Site is proven against the source surface.
                let (source_site, external_contract) = match transform {
                    // An unrecorded caller site keeps failing closed at capture.
                    Some(_) if matches!(send_site, Some(crate::chunk::ExecutableSendSite::Unrecorded)) => (send_site, None),
                    Some(_) => (Some(crate::chunk::ExecutableSendSite::Proven), external_site_contract),
                    None => (send_site, None),
                };
                self.deliver_interception(
                    interceptor,
                    handler,
                    InterceptionRequest {
                        target,
                        selector,
                        arguments,
                        type_arguments: None,
                        surface: spec.source_surface,
                        source_site,
                        external_contract,
                        caller_environment,
                        transform: transform.clone(),
                        access_class: spec.access_class,
                        access_origin: spec.access_origin,
                    },
                )?
            }
            ProxyStubDelivery::Forward => {
                let value = self.forward_proxy_send(target, selector, &arguments, spec.access_class, spec.access_origin)?;
                self.maybe_check_checked_return(checked_return, value)?
            }
        };
        self.stack.truncate(receiver_idx);
        self.stack.push(value);
        Ok(())
    }

    /// Performs the ordinary target send of a forwarding stub under the
    /// creator's authority.
    fn forward_proxy_send(
        &mut self,
        target: Value,
        selector: Symbol,
        arguments: &[Value],
        access_class: Option<ClassId>,
        access_origin: RuntimeAccessOrigin,
    ) -> VmDriveResult<Value> {
        let roots = self.stack.len();
        self.stack.push(target);
        self.stack.extend_from_slice(arguments);
        let result: VmDriveResult<Value> = (|| {
            let resolved = self.resolve_interception_target(
                target,
                selector,
                arguments,
                GenericSupply::Infer,
                access_class,
                access_origin,
                "proxy target send",
            )?;
            self.drive_interception_arm(target, &resolved, roots, selector, arguments.len(), access_class, access_origin)
        })();
        self.truncate_native_roots(roots);
        result
    }
}
