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
use super::interception::{GenericSupply, InterceptionHandler, InterceptionRequest};
use crate::error::{PhResult, RuntimeError, VmDriveResult};
use crate::heap::{ClassId, InstanceObject, ObjRef, Object};
use crate::interner::Symbol;
use crate::method::{MemberVisibility, MethodKind, MethodObject, ProxyStubDelivery, ProxyStubRuntimeSpec, RuntimeAccessOrigin};
use crate::modules::semantic_lowering::DataConstructionLoweringSpec;
use crate::typing::{RuntimeConformanceSlot, RuntimeTypeEnvironmentId, RuntimeTypeRef};
use crate::value::Value;

/// Hidden instance slot holding the wrapped target.
const TARGET_SLOT: u16 = 0;
/// Hidden instance slot holding the interceptor of an intercepting proxy.
const INTERCEPTOR_SLOT: u16 = 1;

/// How a generated proxy type treats an incoming send.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub enum ProxySynthesisMode {
    /// Every stub delivers the call to an interceptor (`Proxy(of:via:)`).
    Intercepting,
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
    /// Stubbed selectors with the target method each stub was shaped from.
    shape: Box<[(Symbol, ObjRef)]>,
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

impl VM {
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
        let roots = [self.universe.classes.any_class, self.universe.classes.object_class, self.universe.classes.value_class];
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
    fn proxy_type(&mut self, key: ProxyTypeKey, target_class: ClassId) -> PhResult<ClassId> {
        if let Some(class) = self.proxy_types.get(&key) {
            return Ok(*class);
        }
        let name = match key.mode {
            ProxySynthesisMode::Intercepting => format!("Proxy<{}>", self.heap.class(target_class).name),
            ProxySynthesisMode::Attenuating => format!("Capability<{}>", self.heap.class(target_class).name),
        };
        let object_class = self.universe.classes.object_class;
        let class = self.create_runtime_class_pair(&name, Some(object_class));
        let roots = self.stack.len();
        self.stack.push(Value::obj(class));
        let result: PhResult<ClassId> = (|| {
            let delivery = match key.mode {
                ProxySynthesisMode::Intercepting => ProxyStubDelivery::Intercept {
                    interceptor_slot: INTERCEPTOR_SLOT,
                    handler: key.handler.clone().map_or(InterceptionHandler::Lookup, InterceptionHandler::Witness),
                },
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
                    ProxySynthesisMode::Intercepting => 2,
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
                    self.typing_registry
                        .method_semantics
                        .insert_if_consistent(stub, callable)
                        .map_err(|existing| {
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
        self.stack.truncate(roots);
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
    ) -> Option<(Arc<crate::modules::semantic_lowering::ProxyCreationSpec>, (Option<ClassId>, RuntimeAccessOrigin))> {
        let frame = self.frames.len().checked_sub(2).and_then(|index| self.frames.get(index))?;
        let closure = self.heap.closure(frame.closure);
        let spec = closure.callable.chunk.proxy_creation_site_at(frame.ip.checked_sub(1)?)?.clone();
        Some((spec, (closure.lexical_class, self.access_origin_for_module(closure.module))))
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
    /// interceptor; without one the stubs resolve the handler by lookup. The
    /// creator's authority is captured in every stub (PROXY-AUTHORITY).
    pub(crate) fn synthesize_proxy(
        &mut self,
        target: Value,
        interceptor: Option<Value>,
        handler: Option<RuntimeConformanceSlot>,
        surface: Option<RuntimeTypeRef>,
        only: Option<&[Symbol]>,
        authority: (Option<ClassId>, RuntimeAccessOrigin),
    ) -> PhResult<Value> {
        let mode = if interceptor.is_some() { ProxySynthesisMode::Intercepting } else { ProxySynthesisMode::Attenuating };
        let roots = self.stack.len();
        self.stack.push(target);
        if let Some(interceptor) = interceptor {
            self.stack.push(interceptor);
        }
        let result: PhResult<Value> = (|| {
            let nominal_surface = surface
                .and_then(|surface| crate::typing::inspect::nominal_origin_class(&self.runtime_typing_context, &self.typing_registry, surface));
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
            let key = ProxyTypeKey { surface, access_class, access_origin, mode, handler, shape };
            let class = self.proxy_type(key, target_class)?;
            let mut instance = InstanceObject::new(class, self.heap.class(class).field_count);
            instance.slots[usize::from(TARGET_SLOT)] = target;
            if let Some(interceptor) = interceptor {
                instance.slots[usize::from(INTERCEPTOR_SLOT)] = interceptor;
            }
            Ok(Value::obj(self.heap.alloc(Object::Instance(instance))))
        })();
        self.stack.truncate(roots);
        result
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
        site_contract: Option<Arc<DataConstructionLoweringSpec>>,
        caller_environment: RuntimeTypeEnvironmentId,
    ) -> VmDriveResult<()> {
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
            ProxyStubDelivery::Intercept { interceptor_slot, handler } => {
                let interceptor = slot(*interceptor_slot)?;
                self.deliver_interception(
                    interceptor,
                    InterceptionRequest {
                        target,
                        selector,
                        arguments,
                        type_arguments: None,
                        surface: spec.source_surface,
                        site_contract,
                        caller_environment,
                        handler: handler.clone(),
                        access_class: spec.access_class,
                        access_origin: spec.access_origin,
                    },
                )?
            }
            ProxyStubDelivery::Forward => self.forward_proxy_send(target, selector, &arguments, spec.access_class, spec.access_origin)?,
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
            let resolved = self.resolve_interception_target(target, selector, arguments, GenericSupply::Infer, access_class, access_origin, "proxy target send")?;
            self.drive_interception_arm(target, &resolved, roots, selector, arguments.len(), access_class, access_origin)
        })();
        self.stack.truncate(roots);
        result
    }
}
