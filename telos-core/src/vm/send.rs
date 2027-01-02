use crate::error::VmDriveResult;
use crate::error::{PhResult, RuntimeError};
use crate::heap::{ClassId, ObjRef, Object, is_strict_subclass};
use crate::interner::Symbol;
use crate::method::{
    ArgumentView, CallOutcome, InvocationLayout, MemberVisibility, MethodKind, PrimitiveFn, RuntimeAccessOrigin, SignatureKind, decode_selector,
};
use crate::value::Value;
use indexmap::IndexMap;
use telos_common::range::SourceRange;
use telos_common::selector::{SelectorKind, SelectorKindPattern};
use telos_semantic::types::family::FamilyOperationShape;

use super::VM;

/// Immutable behavior-world identity captured at one runtime send boundary.
///
/// The retained world freezes exact/rest bindings and typed-route arm arrays.
/// Its generation remains the inline-cache discriminator, while the retained
/// Arc is the authority for all behavior-sensitive phases of this send.
#[derive(Clone, Debug)]
pub(crate) struct DispatchWorldCapture {
    world: std::sync::Arc<super::dispatch_world::DispatchWorld>,
}

/// The route that admitted the exact selected method for this activation.
pub(super) struct SelectedSend<'a> {
    pub(super) binding: &'a super::dispatch_world::WorldMethodBinding,
    pub(super) world: Option<&'a DispatchWorldCapture>,
    pub(super) specialized_call: Option<&'a crate::typing::RuntimeCallEnvironmentRecipe>,
}

impl DispatchWorldCapture {
    /// A subclass only has priority if it actually defines the reflected
    /// operation below the left class, in this particular behavior world.
    pub(super) fn prefers_reflected(&self, heap: &crate::heap::Heap, left: ClassId, right: ClassId, selector: Symbol) -> bool {
        is_strict_subclass(heap, right, left)
            && self
                .world
                .lookup_method_with_definer(heap, right, selector)
                .is_some_and(|(_, defining)| is_strict_subclass(heap, defining, left))
    }

    pub(crate) fn generation(&self) -> u64 {
        self.world.generation()
    }

    pub(crate) fn world(&self) -> &super::dispatch_world::DispatchWorld {
        &self.world
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum WorldBindingResolution {
    Selected(ObjRef),
    Consumed,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum FamilyInvocationKind {
    Method,
    Getter,
    Setter,
    SubscriptGet,
    SubscriptSet,
}

impl VM {
    /// Captures the current immutable behavior world for one already-evaluated send.
    ///
    /// The caller captures only after receiver/arguments are available. Once
    /// retained, this world remains valid execution authority even if a newer
    /// world publishes before target entry; currentness is relevant only to
    /// publishing cache entries into the current call-site cache.
    pub(crate) fn capture_dispatch_world(&self) -> DispatchWorldCapture {
        DispatchWorldCapture {
            world: std::sync::Arc::clone(&self.dispatch_world),
        }
    }

    pub(crate) fn dispatch_world_capture_is_current(&self, capture: &DispatchWorldCapture) -> bool {
        capture.generation() == self.world_version && std::sync::Arc::ptr_eq(&capture.world, &self.dispatch_world)
    }

    fn bilateral_dispatch_capture_for_site(&self, source_range: SourceRange) -> Option<DispatchWorldCapture> {
        let owner = self.current_frame_token()?;
        let lease = self.bilateral_dispatch_world.as_ref()?;
        (lease.owner == owner && lease.source_range == source_range).then(|| DispatchWorldCapture {
            world: std::sync::Arc::clone(lease.world_arc()),
        })
    }

    /// Starts a fresh bilateral operator world after the operator operands are
    /// already staged. `BilateralPreferReflected` always uses this path so a
    /// loop re-evaluation cannot inherit a previous iteration's world.
    pub(crate) fn begin_bilateral_dispatch_world(&mut self, source_range: SourceRange) -> DispatchWorldCapture {
        // Only the operator activation owns the lease. Ordinary sends and
        // operators in user callbacks still start in their own current world.
        let capture = match self
            .frames
            .last()
            .and_then(|frame| self.heap.as_closure(frame.closure))
            .and_then(|closure| closure.bilateral_capture.as_ref())
        {
            Some(super::retained_bilateral::BilateralCapture::Bound(world)) => world.clone(),
            _ => self.capture_dispatch_world(),
        };
        if let Some(owner) = self.current_frame_token() {
            self.bilateral_dispatch_world = Some(super::BilateralDispatchWorldLease::new(
                owner,
                source_range,
                std::sync::Arc::clone(&capture.world),
            ));
        }
        capture
    }

    /// Reuses the owning frame's bilateral world when this site is part of an
    /// already-started operator dispatch, otherwise starts a fresh lease. Child
    /// frames never match the owner token and therefore capture independently.
    pub(crate) fn ensure_bilateral_dispatch_world(&mut self, source_range: SourceRange) -> DispatchWorldCapture {
        self.bilateral_dispatch_capture_for_site(source_range)
            .unwrap_or_else(|| self.begin_bilateral_dispatch_world(source_range))
    }

    /// Ordinary Invoke candidates emitted inside a bilateral operator reuse
    /// the outer operator world; all other sends capture the current world.
    pub(crate) fn capture_dispatch_world_for_send_site(&self, source_range: SourceRange) -> DispatchWorldCapture {
        self.bilateral_dispatch_capture_for_site(source_range)
            .unwrap_or_else(|| self.capture_dispatch_world())
    }

    pub(crate) fn prune_bilateral_dispatch_world_owner(&mut self) {
        let Some(lease) = self.bilateral_dispatch_world.as_ref() else {
            return;
        };
        let owner_live = self
            .frames
            .get(lease.owner.frame_index)
            .is_some_and(|frame| frame.generation == lease.owner.generation);
        if !owner_live {
            self.bilateral_dispatch_world = None;
        }
    }

    /// Compiler bilateral lowering exits through scratch cleanup. Only the
    /// owning frame at the owning source span can end the lease.
    pub(crate) fn finish_bilateral_dispatch_world(&mut self, source_range: SourceRange) {
        let Some(owner) = self.current_frame_token() else {
            return;
        };
        let should_clear = self
            .bilateral_dispatch_world
            .as_ref()
            .is_some_and(|lease| lease.owner == owner && lease.source_range == source_range);
        if should_clear {
            self.bilateral_dispatch_world = None;
        }
    }

    /// Captures the currently effective methods selected by `pattern`.
    ///
    /// This is deliberately a VM operation rather than primitive-local lookup:
    /// it captures one immutable DispatchWorld, applies the same visibility
    /// relation used by reflection, and snapshots exact bindings plus rest
    /// fallback candidates without invoking the receiver or `doesNotUnderstand`.
    pub(crate) fn capture_method_family(
        &mut self,
        behavior: ClassId,
        pattern_id: ObjRef,
        caller_authority: (Option<ClassId>, RuntimeAccessOrigin),
    ) -> PhResult<crate::heap::MethodFamilyObject> {
        let pattern = match self.heap.get(pattern_id) {
            Object::SelectorPattern(pattern) => pattern.pattern.clone(),
            _ => {
                return Err(RuntimeError::Type {
                    expected: "SelectorPattern",
                    found: "object",
                }
                .into());
            }
        };

        let mut hierarchy = Vec::new();
        let mut current = Some(behavior);
        while let Some(class) = current {
            hierarchy.push(class);
            current = self.heap.class(class).superclass;
        }

        // Reflection is itself a temporal operation. Capture once before
        // behavior discovery so one MethodFamily cannot combine rows from two
        // publications while it is being constructed.
        let capture = self.capture_dispatch_world();

        let mut exact_methods = IndexMap::new();
        let mut seen_selectors = std::collections::HashSet::new();
        for class in &hierarchy {
            let methods = capture.world().local_methods(*class).collect::<Vec<_>>();
            for (selector, binding) in methods {
                let method = binding.head();
                if !seen_selectors.insert(selector) {
                    continue;
                }
                if self.heap.method(method).signature.rest.is_some() {
                    continue;
                }
                let structural = telos_common::selector::Selector::decode(self.resolve_symbol(selector));
                if pattern.matches(&structural) && self.authorize_method_access_as(method, caller_authority.0, caller_authority.1).is_ok() {
                    exact_methods.insert(selector, binding);
                }
            }
        }

        let mut rest_candidates = Vec::new();
        if let telos_common::selector::SelectorBasePattern::Named(base) = &pattern.base
            && matches!(
                pattern.kind,
                telos_common::selector::SelectorKindPattern::AnyNamed
                    | telos_common::selector::SelectorKindPattern::Exact(telos_common::selector::SelectorKind::Method)
            )
        {
            let base = self.interner.intern(base);
            let mut seen = std::collections::HashSet::new();
            for class in &hierarchy {
                let Some(binding) = capture.world().local_rest_method(*class, base) else {
                    continue;
                };
                let method = binding.head();
                if seen.insert(method) && self.authorize_method_access_as(method, caller_authority.0, caller_authority.1).is_ok() {
                    rest_candidates.push(binding);
                }
            }
        }

        Ok(crate::heap::MethodFamilyObject {
            source_behavior: behavior,
            pattern: pattern_id,
            exact_methods,
            rest_candidates: rest_candidates.into_boxed_slice(),
        })
    }

    /// Checks whether `receiver` can execute a method held by its defining
    /// class. Class-side methods use the receiver's metaclass automatically
    /// because `Value::class` returns that class for class values.
    pub(crate) fn method_receiver_nominally_compatible(&self, method: ObjRef, receiver: Value) -> bool {
        let Some(holder) = self.heap.method(method).holder else {
            return true;
        };
        // Receiverless module functions are methods of the canonical synthetic
        // Module<m> behavior. The runtime module object itself has the shared
        // Module representation class, so ordinary Value::class ancestry would
        // miss the semantic holder relation.
        if let Some(object) = receiver.as_obj()
            && let Some(Object::Module(module)) = self.heap.try_get(object)
            && module.behavior_class == Some(holder)
        {
            return true;
        }
        let mut class = receiver.class(self);
        loop {
            if class == holder {
                return true;
            }
            let Some(superclass) = self.heap.class(class).superclass else {
                return false;
            };
            class = superclass;
        }
    }

    /// Returns the lexical authority of code currently executing in this VM.
    /// Blocks carry their defining method's source class on their closure, so
    /// this remains stable across nested closure calls.
    pub(crate) fn current_access_class(&self) -> Option<ClassId> {
        if let Some(context) = self.native_method_contexts.last() {
            if !self.bytecode_reentered_from(context.activation_id) {
                return context.access_owner;
            }
        }
        self.frames.last().and_then(|frame| self.heap.closure(frame.closure).lexical_class)
    }

    /// Derives the canonical runtime access origin for the current execution frame.
    pub(crate) fn current_access_origin(&self) -> RuntimeAccessOrigin {
        if let Some(context) = self.native_method_contexts.last() {
            if !self.bytecode_reentered_from(context.activation_id) {
                return context.origin;
            }
        }
        let Some(frame) = self.frames.last() else {
            return RuntimeAccessOrigin::none();
        };
        let closure_module = self.heap.closure(frame.closure).module;
        self.access_origin_for_module(closure_module)
    }

    /// Combines current access class and access origin into a caller authority tuple.
    pub(crate) fn current_caller_authority(&self) -> (Option<ClassId>, RuntimeAccessOrigin) {
        (self.current_access_class(), self.current_access_origin())
    }

    /// Authority of the code that entered the currently executing native
    /// gateway, distinct from the gateway method's own lexical authority.
    ///
    /// Explicit forwarding gateways use this to avoid turning their native
    /// implementation authority into ambient deputy authority.
    pub(crate) fn current_native_caller_authority(&self) -> (Option<ClassId>, RuntimeAccessOrigin) {
        self.native_method_contexts
            .last()
            .map(|context| (context.caller_access, context.caller_origin))
            .unwrap_or_else(|| self.current_caller_authority())
    }

    /// Returns the exact runtime type bound to generic parameter `index` of
    /// the currently executing native callable.
    ///
    /// Native source declarations participate in the same call-environment
    /// machinery as bytecode methods. This accessor follows the active
    /// MethodObject to its retained callable metadata, then resolves that
    /// callable's stable parameter identity through the call-edge environment.
    /// It never reconstructs generic identity from selector text.
    pub(crate) fn current_native_generic_type(&self, index: usize) -> Option<crate::typing::RuntimeTypeRef> {
        let context = self.native_method_contexts.last()?;
        let callable = self.typing_registry.method_semantics.get(context.method)?;
        let loaded = self.typing_registry.get_pool(callable.pool)?;
        let record = loaded.bundle.callables.get(callable.record.0 as usize)?;
        let generic_signature = record.generic_signature?;
        let signature = loaded.bundle.generic_signatures.get(generic_signature.0 as usize)?;
        let parameter = signature.parameters.get(index)?;
        self.runtime_type_environments.get(context.type_environment)?.get(parameter)
    }

    /// Exact type/conformance environment carried by the active native call.
    #[allow(unused)]
    pub(crate) fn current_native_environments(&self) -> Option<(crate::typing::RuntimeTypeEnvironmentId, crate::typing::RuntimeConformanceEnvironmentId)> {
        let context = self.native_method_contexts.last()?;
        Some((context.type_environment, context.conformance_environment))
    }

    /// A nested bytecode drive is identified by the native activation that
    /// entered it, never by the current VM frame-vector length. Non-local
    /// returns can truncate that vector while the Rust native body remains live.
    fn bytecode_reentered_from(&self, activation_id: u64) -> bool {
        !self.frames.is_empty() && self.native_reentry_owners.last() == Some(&Some(activation_id))
    }

    fn next_native_context_id(&mut self) -> u64 {
        let id = self.next_native_activation_id;
        self.next_native_activation_id = id.checked_add(1).expect("native activation identity exhausted");
        id
    }

    pub(crate) fn enter_native_reentry(&mut self) {
        crate::vm_counter!(self, frame.native_reentry);
        self.native_reentry_owners
            .push(self.native_method_contexts.last().map(|context| context.activation_id));
        self.native_reentry_depth += 1;
    }

    pub(crate) fn leave_native_reentry(&mut self) {
        self.native_reentry_depth -= 1;
        self.native_reentry_owners.pop().expect("native re-entry owner stack must match depth");
    }

    pub(crate) fn is_subclass_of(&self, mut class: ClassId, ancestor: ClassId) -> bool {
        loop {
            if class == ancestor {
                return true;
            }
            match self.heap.class(class).superclass {
                Some(parent) => class = parent,
                None => return false,
            }
        }
    }

    pub(crate) fn guard_foreign_layout_access(&self, receiver: Value, guard: crate::frame::ForeignReceiverGuard) -> PhResult<()> {
        let compatible = if let Some(id) = receiver.as_obj() {
            if self.heap.as_instance(id).is_some() {
                self.is_subclass_of(self.heap.instance(id).class, guard.layout_owner)
            } else if self.heap.as_class(id).is_some() {
                self.is_subclass_of(self.heap.class(id).class, guard.layout_owner)
            } else {
                false
            }
        } else {
            false
        };
        if compatible {
            return Ok(());
        }

        let required = self.heap.class(guard.layout_owner).name.clone();
        let found = if let Some(id) = receiver.as_obj() {
            if self.heap.as_instance(id).is_some() {
                self.heap.class(self.heap.instance(id).class).name.clone()
            } else if self.heap.as_class(id).is_some() {
                self.heap.class(id).name.clone()
            } else {
                receiver.type_name().to_owned()
            }
        } else {
            receiver.type_name().to_owned()
        };
        Err(RuntimeError::IncompatibleMethodLayout {
            selector: self.resolve_symbol(guard.selector).to_owned(),
            required,
            found,
        }
        .into())
    }

    /// Enforces member visibility for every invocation path. Lookup remains
    /// separate: an existing inaccessible selector is an access violation,
    /// never a `doesNotUnderstand` miss.
    pub fn authorize_method_access(&self, method: ObjRef) -> PhResult<()> {
        self.authorize_method_access_as(method, self.current_access_class(), self.current_access_origin())
    }

    /// Enforces visibility against an explicitly captured caller authority.
    ///
    /// Forwarding gateways use this instead of the gateway primitive's own
    /// lexical authority: `bound.call(...)` is authorized by the code that
    /// called `bound`, while sends made *inside* a primitive use its native
    /// method context.
    pub(crate) fn authorize_method_access_as(&self, method: ObjRef, caller: Option<ClassId>, caller_origin: RuntimeAccessOrigin) -> PhResult<()> {
        let (visibility, owner, origin, selector) = {
            let method = self.heap.method(method);
            (method.visibility, method.access_owner, method.origin, method.signature.selector)
        };
        let allowed = match visibility {
            MemberVisibility::Public => true,
            MemberVisibility::Private => owner.is_some() && caller == owner,
            MemberVisibility::Protected => {
                owner.is_some_and(|owner| caller.is_some_and(|caller| self.is_subclass_of(caller, owner) || self.is_subclass_of(owner, caller)))
            }
            MemberVisibility::Module => caller_origin.module.is_some() && caller_origin.module == origin.module,
            MemberVisibility::Package => caller_origin.package.is_some() && caller_origin.package == origin.package,
            MemberVisibility::Internal => {
                if self.compiler_internal_dispatch_depth != 0 {
                    true
                } else {
                    caller_origin.project.is_some() && caller_origin.project == origin.project
                }
            }
        };
        if allowed {
            return Ok(());
        }

        let category = match visibility {
            MemberVisibility::Private => "member.private_access",
            MemberVisibility::Protected => "member.protected_access",
            MemberVisibility::Module => "member.module_access",
            MemberVisibility::Package => "member.package_access",
            MemberVisibility::Internal => "internal.selector_access",
            MemberVisibility::Public => unreachable!("public methods are authorized"),
        };
        let selector = self.resolve_symbol(selector);
        let owner = owner.map(|id| self.heap.class(id).name.as_str()).unwrap_or("<unbound>");
        let caller = caller.map(|id| self.heap.class(id).name.as_str()).unwrap_or("<top-level>");
        Err(RuntimeError::NotAllowed(format!("{category}: `{selector}` is owned by `{owner}` and cannot be called from `{caller}`")).into())
    }

    /// Dispatches a call to `method` on `callee` with `arity` arguments.
    ///
    /// A primitive runs its native function in place; a closure pushes a new
    /// [`crate::frame::CallFrame`] to be executed by [`Self::run`].
    ///
    /// # Errors
    ///
    /// Propagates errors returned by a primitive implementation.
    fn call_method_legacy(
        &mut self,
        callee: &Value,
        method: ObjRef,
        arity: usize,
        source_range: SourceRange,
        caller_authority: (Option<ClassId>, RuntimeAccessOrigin),
        type_environment: crate::typing::RuntimeTypeEnvironmentId,
        conformance_environment: crate::typing::RuntimeConformanceEnvironmentId,
        checked_return: Option<crate::frame::CheckedReturnBoundary>,
        forwarding_caller: (Option<ClassId>, RuntimeAccessOrigin),
    ) -> VmDriveResult<()> {
        self.authorize_method_access_as(method, caller_authority.0, caller_authority.1)?;
        let kind = self.heap.method(method).kind;
        match kind {
            MethodKind::Primitive(PrimitiveFn::Legacy(native_fn)) => {
                self.check_native_activation()?;
                let receiver_idx = self.stack.len() - 1 - arity;
                let receiver = self.stack[receiver_idx];

                let method_obj = self.heap.method(method);
                let selector_sym = method_obj.signature.selector;
                let class_name_str = if let Some(holder_id) = method_obj.holder {
                    self.heap.class(holder_id).name.clone()
                } else {
                    let class_id = callee.class(self);
                    self.heap.class(class_id).name.clone()
                };
                let class_sym = self.interner.intern(&class_name_str);
                let frames_before = self.frames.len();
                let access_owner = method_obj.access_owner.or(method_obj.holder);
                let origin = method_obj.origin;
                let activation_id = self.next_native_context_id();
                #[cfg(test)]
                crate::vm::intrinsic_test_probe::record(|counts| counts.native_context += 1);
                let native_context = crate::vm::NativeMethodContext {
                    method,
                    access_owner,
                    origin,
                    caller_access: forwarding_caller.0,
                    caller_origin: forwarding_caller.1,
                    diagnostic: crate::error::NativeFrameIdentity {
                        class: class_sym,
                        selector: selector_sym,
                    },
                    type_environment,
                    tuple_at_result: None,
                    conformance_environment,
                    activation_id,
                };
                self.switch_pending = false;
                const INLINE_ARGS: usize = 8;
                crate::vm_counter!(self, frame.native_activations);
                self.native_activation_depth += 1;
                self.native_method_contexts.push(native_context.clone());
                let result = if arity <= INLINE_ARGS {
                    let mut args = [Value::nil(); INLINE_ARGS];
                    args[..arity].copy_from_slice(&self.stack[receiver_idx + 1..]);
                    native_fn(self, &receiver, &args[..arity])
                } else {
                    #[cfg(test)]
                    crate::vm::intrinsic_test_probe::record(|counts| counts.argument_vec += 1);
                    let args: Vec<Value> = self.stack[receiver_idx + 1..].to_vec();
                    native_fn(self, &receiver, &args)
                };
                self.native_method_contexts.pop();
                let activation_depth = self.native_activation_depth;
                self.native_activation_depth -= 1;
                let result = result.map_err(|error| match error {
                    crate::error::VmDriveError::Guest(error) => {
                        let error = self.normalize_native_decline(error, receiver, selector_sym, activation_depth);
                        crate::error::VmDriveError::Guest(self.with_native_error_origin(error, native_context.diagnostic))
                    }
                    fatal @ crate::error::VmDriveError::Fatal(_) => fatal,
                    res @ crate::error::VmDriveError::Resource(_) => res,
                });
                let result = result?;
                self.retain_native_result_runtime_type(result, method, type_environment)?;
                if self.switch_pending {
                    self.switch_pending = false;
                } else if self.frames.len() >= frames_before {
                    self.deliver_immediate_result(receiver_idx, result, checked_return)?;
                } else {
                    let result = self.maybe_check_checked_return(checked_return, result)?;
                    self.stack.push(result);
                }
                Ok(())
            }
            MethodKind::Primitive(PrimitiveFn::Shape(_)) => Err(RuntimeError::Internal("shape-aware primitive reached legacy activation".into()).into()),
            MethodKind::ModuleProjection(_) => Err(RuntimeError::Internal("module projection reached legacy activation".into()).into()),
            MethodKind::RouteHead => Err(RuntimeError::Internal("typed route head reached legacy activation".into()).into()),
            MethodKind::ProxyStub => Err(RuntimeError::Internal("proxy stub reached legacy activation".into()).into()),
            MethodKind::AttributeProvided => Err(RuntimeError::Internal("attribute-provided method reached legacy activation".into()).into()),
            MethodKind::InheritedAlias => Err(RuntimeError::Internal("inherited alias reached legacy activation".into()).into()),
            MethodKind::Closure(closure_id) => self.activate_method_closure(
                *callee,
                Some(method),
                closure_id,
                self.stack.len() - arity - 1,
                source_range,
                type_environment,
                conformance_environment,
                checked_return,
            ),
        }
    }

    /// Dispatches one selected method using the current call-site shape.
    ///
    /// The existing legacy primitives still use [`Self::call_method_legacy`].
    /// Shape-aware gateways enter through this path, which is the only path
    /// allowed to return `EnteredFrame` from a native primitive.
    #[allow(unused)]
    pub(super) fn call_method_with_selector(
        &mut self,
        callee: &Value,
        method: ObjRef,
        arity: usize,
        selector: Symbol,
        layout: Option<InvocationLayout>,
        source_range: SourceRange,
    ) -> VmDriveResult<()> {
        let caller_authority = self.current_caller_authority();
        self.call_method_with_selector_as(callee, method, arity, selector, layout, source_range, caller_authority)
    }

    // Keep activation inputs explicit: each field maps to a distinct VM
    // invariant (receiver window, selector shape, source span, authority).
    #[allow(clippy::too_many_arguments)]
    #[allow(unused)]
    pub(crate) fn call_method_with_selector_as(
        &mut self,
        callee: &Value,
        method: ObjRef,
        arity: usize,
        selector: Symbol,
        layout: Option<InvocationLayout>,
        source_range: SourceRange,
        caller_authority: (Option<ClassId>, RuntimeAccessOrigin),
    ) -> VmDriveResult<()> {
        self.call_method_with_selector_as_and_environment(
            callee,
            method,
            arity,
            selector,
            layout,
            source_range,
            caller_authority,
            crate::typing::environment::RuntimeTypeEnvironmentId::EMPTY,
        )
    }

    #[allow(clippy::too_many_arguments)]
    #[allow(unused)]
    pub(crate) fn call_method_with_selector_as_and_environment(
        &mut self,
        callee: &Value,
        method: ObjRef,
        arity: usize,
        selector: Symbol,
        layout: Option<InvocationLayout>,
        source_range: SourceRange,
        caller_authority: (Option<ClassId>, RuntimeAccessOrigin),
        type_environment: crate::typing::environment::RuntimeTypeEnvironmentId,
    ) -> VmDriveResult<()> {
        self.call_method_with_selector_as_and_environments(
            callee,
            method,
            arity,
            selector,
            layout,
            source_range,
            caller_authority,
            type_environment,
            crate::typing::RuntimeConformanceEnvironmentId::EMPTY,
        )
    }

    pub(crate) fn resolve_world_binding_method(
        &mut self,
        binding: &super::dispatch_world::WorldMethodBinding,
        arity: usize,
        caller_authority: (Option<ClassId>, RuntimeAccessOrigin),
    ) -> VmDriveResult<WorldBindingResolution> {
        self.resolve_world_binding_method_with_layout(binding, arity, caller_authority, None)
    }

    pub(crate) fn resolve_world_binding_method_with_layout(
        &mut self,
        binding: &super::dispatch_world::WorldMethodBinding,
        arity: usize,
        caller_authority: (Option<ClassId>, RuntimeAccessOrigin),
        layout: Option<&InvocationLayout>,
    ) -> VmDriveResult<WorldBindingResolution> {
        match binding {
            super::dispatch_world::WorldMethodBinding::Direct(method) => Ok(WorldBindingResolution::Selected(*method)),
            super::dispatch_world::WorldMethodBinding::Route { head, arms, plan } => {
                self.authorize_method_access_as(*head, caller_authority.0, caller_authority.1)?;
                let mut fast_hit = false;
                let selection = match plan {
                    crate::method::RoutePlanState::Ready(plan) => {
                        fast_hit = true;
                        self.select_route_plan(*head, plan, arity, layout)?
                    }
                    crate::method::RoutePlanState::Invalid(msg) => return Err(RuntimeError::Internal((*msg).into()).into()),
                    crate::method::RoutePlanState::Pending => self.select_route_arms_with_layout(*head, arms, arity, layout)?,
                };
                crate::vm_counter!(self, route.route_selections);
                if fast_hit {
                    crate::vm_counter!(self, route.route_plan_fast_hits);
                }
                match selection {
                    super::dispatch::RouteSelection::Selected(arm) => Ok(WorldBindingResolution::Selected(arm)),
                    super::dispatch::RouteSelection::NoAdmittingArm(_) if self.native_candidate_boundary == Some(self.native_activation_depth + 1) => {
                        Err(crate::error::PhError::NativeDecline.into())
                    }
                    super::dispatch::RouteSelection::NoAdmittingArm(_)
                        if self.pending_candidate_probe.is_some_and(|pending| pending.frames_before == self.frames.len()) =>
                    {
                        let pending = self.pending_candidate_probe.take().expect("pending candidate checked above");
                        self.stack.truncate(pending.stack_base);
                        self.frames
                            .last_mut()
                            .ok_or_else(|| RuntimeError::Internal("candidate continuation has no frame".into()))?
                            .ip = pending.decline_ip;
                        crate::vm_counter!(self, bilateral.outcome_fallback);
                        Ok(WorldBindingResolution::Consumed)
                    }
                    super::dispatch::RouteSelection::NoAdmittingArm(frontier) => {
                        let signature = &self.heap.method(*head).signature;
                        let assigned =
                            matches!(signature.kind, SignatureKind::Setter | SignatureKind::SubscriptSet(_)) && usize::from(frontier.raw_slot) + 1 == arity;
                        // TypeCheckSite carries the exact incoming selector,
                        // never the declaration's non-exact capture markers.
                        let selected_selector = if signature.rest.is_some() {
                            self.validate_captured_method_shape(
                                *head,
                                layout.ok_or_else(|| RuntimeError::Internal("rest route miss has no invocation layout".into()))?,
                            )?
                        } else {
                            signature.selector
                        };
                        let expected = self.route_miss_expected_type_from_arms(*head, arms, &frontier)?;
                        Err(self
                            .route_type_error(selected_selector, frontier.raw_slot, assigned, frontier.actual, expected)?
                            .into())
                    }
                }
            }
        }
    }

    #[allow(clippy::too_many_arguments)]
    pub(crate) fn call_world_binding_with_selector_as_and_environments(
        &mut self,
        callee: &Value,
        binding: &super::dispatch_world::WorldMethodBinding,
        arity: usize,
        selector: Symbol,
        layout: Option<InvocationLayout>,
        source_range: SourceRange,
        caller_authority: (Option<ClassId>, RuntimeAccessOrigin),
        type_environment: crate::typing::environment::RuntimeTypeEnvironmentId,
        conformance_environment: crate::typing::RuntimeConformanceEnvironmentId,
    ) -> VmDriveResult<()> {
        self.call_world_binding_with_selector_as_and_environments_at_site(
            callee,
            binding,
            arity,
            selector,
            layout,
            source_range,
            caller_authority,
            type_environment,
            conformance_environment,
            None,
            None,
        )
    }

    #[allow(clippy::too_many_arguments)]
    pub(crate) fn call_world_binding_with_selector_as_and_environments_at_site(
        &mut self,
        callee: &Value,
        binding: &super::dispatch_world::WorldMethodBinding,
        arity: usize,
        selector: Symbol,
        layout: Option<InvocationLayout>,
        source_range: SourceRange,
        caller_authority: (Option<ClassId>, RuntimeAccessOrigin),
        type_environment: crate::typing::environment::RuntimeTypeEnvironmentId,
        conformance_environment: crate::typing::RuntimeConformanceEnvironmentId,
        send_site: Option<crate::chunk::ExecutableSendSite>,
        selected_trait: Option<&crate::chunk::ExecutableTraitInvocationSpec>,
    ) -> VmDriveResult<()> {
        let method = match self.resolve_world_binding_method_with_layout(binding, arity, caller_authority, layout.as_ref())? {
            WorldBindingResolution::Selected(method) => method,
            WorldBindingResolution::Consumed => return Ok(()),
        };
        self.call_method_with_selector_as_and_environments_and_boundary(
            callee,
            method,
            arity,
            selector,
            layout,
            source_range,
            caller_authority,
            type_environment,
            conformance_environment,
            send_site,
            None,
            Some(SelectedSend {
                binding,
                world: None,
                specialized_call: None,
            }),
            None,
            selected_trait,
            Default::default(),
        )
    }

    /// Invoke a resolved generic target with an independent callee-result
    /// integrity check. Resolved generic return transfer currently requires a
    /// direct closure activation so the declared result template is checked
    /// against the exact final environment installed on that callee frame.
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn call_world_binding_with_selector_as_and_environments_with_result_integrity(
        &mut self,
        callee: &Value,
        binding: &super::dispatch_world::WorldMethodBinding,
        arity: usize,
        selector: Symbol,
        recipe: &crate::typing::RuntimeCallEnvironmentRecipe,
        layout: Option<InvocationLayout>,
        source_range: SourceRange,
        caller_authority: (Option<ClassId>, RuntimeAccessOrigin),
        type_environment: crate::typing::environment::RuntimeTypeEnvironmentId,
        conformance_environment: crate::typing::RuntimeConformanceEnvironmentId,
    ) -> VmDriveResult<()> {
        let method = match self.resolve_world_binding_method_with_layout(binding, arity, caller_authority, layout.as_ref())? {
            WorldBindingResolution::Selected(method) => method,
            WorldBindingResolution::Consumed => return Ok(()),
        };
        let method = self.resolve_inherited_alias_leaf(method, "resolved generic call has no exact method")?;
        let result_method = match self.heap.method(method).kind {
            crate::method::MethodKind::ModuleProjection(crate::method::ModuleProjection::ForwardMethod { target_method, .. }) => target_method,
            _ => method,
        };
        let result_method = self.resolve_inherited_alias_leaf(result_method, "resolved generic call target has no exact method")?;
        self.ensure_method_semantics(result_method)?;
        let expected_template = crate::primitive::route_reflection::arm_result_template(self, result_method);
        let returns_generic_parameter = match expected_template {
            Some(crate::typing::RuntimeTypeRef::Base { pool, node }) => {
                let entry = self
                    .typing_registry
                    .get_pool(pool)
                    .and_then(|metadata| metadata.bundle.types.get(node.0 as usize))
                    .ok_or_else(|| RuntimeError::Internal("resolved generic result metadata is unavailable".into()))?;
                matches!(&entry.form, telos_type_meta::type_node::TypeNode::Parameter(_))
            }
            Some(crate::typing::RuntimeTypeRef::Overlay(_)) => {
                return Err(RuntimeError::Message("resolved generic result template is not a portable type node".into()).into());
            }
            None => false,
        };
        let Some(expected_template) = expected_template.filter(|_| returns_generic_parameter) else {
            return self.call_selected_method_at_site(
                callee,
                method,
                arity,
                selector,
                layout,
                source_range,
                caller_authority,
                type_environment,
                conformance_environment,
                None,
                Some(SelectedSend {
                    binding,
                    world: None,
                    specialized_call: None,
                }),
            );
        };
        self.validate_specialized_call(recipe, result_method)?;
        if self.heap.method(method).attribute_chain.is_some()
            || !matches!(self.heap.method(result_method).kind, crate::method::MethodKind::Closure(_))
            || self.heap.method(result_method).attribute_chain.is_some()
        {
            return Err(
                RuntimeError::Message("resolved generic result integrity currently requires a closure target without an attribute wrapper".into()).into(),
            );
        }
        let boundary = crate::frame::CalleeReturnIntegrityBoundary {
            selector,
            expected_template,
            viewer_module: self.current_viewer_module(),
        };
        let frames_before = self.frames.len();
        self.call_selected_method_at_site(
            callee,
            method,
            arity,
            selector,
            layout,
            source_range,
            caller_authority,
            type_environment,
            conformance_environment,
            None,
            Some(SelectedSend {
                binding,
                world: None,
                specialized_call: None,
            }),
        )?;
        if self.frames.len() != frames_before + 1 {
            return Err(RuntimeError::Internal("resolved generic closure did not enter exactly one callee frame".into()).into());
        }
        self.frames
            .last_mut()
            .ok_or_else(|| RuntimeError::Internal("resolved generic callee frame disappeared during entry".into()))?
            .callee_return_integrity = Some(boundary);
        Ok(())
    }

    #[allow(clippy::too_many_arguments)]
    pub(crate) fn dispatch_world_binding_with_selector_as(
        &mut self,
        callee: &Value,
        binding: &super::dispatch_world::WorldMethodBinding,
        arity: usize,
        selector: Symbol,
        layout: Option<InvocationLayout>,
        source_range: SourceRange,
        caller_authority: (Option<ClassId>, RuntimeAccessOrigin),
    ) -> VmDriveResult<CallOutcome> {
        let before = self.frames.len();
        self.call_world_binding_with_selector_as(callee, binding, arity, selector, layout, source_range, caller_authority)?;
        if self.frames.len() > before {
            Ok(CallOutcome::EnteredFrame)
        } else {
            Ok(CallOutcome::Returned(self.stack.last().copied().unwrap_or_else(Value::nil)))
        }
    }

    #[allow(clippy::too_many_arguments)]
    pub(crate) fn call_world_binding_with_selector_as(
        &mut self,
        callee: &Value,
        binding: &super::dispatch_world::WorldMethodBinding,
        arity: usize,
        selector: Symbol,
        layout: Option<InvocationLayout>,
        source_range: SourceRange,
        caller_authority: (Option<ClassId>, RuntimeAccessOrigin),
    ) -> VmDriveResult<()> {
        self.call_world_binding_with_selector_as_and_environments(
            callee,
            binding,
            arity,
            selector,
            layout,
            source_range,
            caller_authority,
            crate::typing::environment::RuntimeTypeEnvironmentId::EMPTY,
            crate::typing::RuntimeConformanceEnvironmentId::EMPTY,
        )
    }
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn call_method_with_selector_as_and_environments(
        &mut self,
        callee: &Value,
        method: ObjRef,
        arity: usize,
        selector: Symbol,
        layout: Option<InvocationLayout>,
        source_range: SourceRange,
        caller_authority: (Option<ClassId>, RuntimeAccessOrigin),
        type_environment: crate::typing::environment::RuntimeTypeEnvironmentId,
        conformance_environment: crate::typing::RuntimeConformanceEnvironmentId,
    ) -> VmDriveResult<()> {
        self.call_method_with_selector_as_and_environments_at_site(
            callee,
            method,
            arity,
            selector,
            layout,
            source_range,
            caller_authority,
            type_environment,
            conformance_environment,
            None,
        )
    }

    #[allow(clippy::too_many_arguments)]
    pub(crate) fn call_method_with_selector_as_and_environments_at_site(
        &mut self,
        callee: &Value,
        method: ObjRef,
        arity: usize,
        selector: Symbol,
        layout: Option<InvocationLayout>,
        source_range: SourceRange,
        caller_authority: (Option<ClassId>, RuntimeAccessOrigin),
        type_environment: crate::typing::environment::RuntimeTypeEnvironmentId,
        conformance_environment: crate::typing::RuntimeConformanceEnvironmentId,
        send_site: Option<crate::chunk::ExecutableSendSite>,
    ) -> VmDriveResult<()> {
        self.call_selected_method_at_site(
            callee,
            method,
            arity,
            selector,
            layout,
            source_range,
            caller_authority,
            type_environment,
            conformance_environment,
            send_site,
            None,
        )
    }

    #[allow(clippy::too_many_arguments)]
    pub(super) fn call_selected_method_at_site(
        &mut self,
        callee: &Value,
        method: ObjRef,
        arity: usize,
        selector: Symbol,
        layout: Option<InvocationLayout>,
        source_range: SourceRange,
        caller_authority: (Option<ClassId>, RuntimeAccessOrigin),
        type_environment: crate::typing::RuntimeTypeEnvironmentId,
        conformance_environment: crate::typing::RuntimeConformanceEnvironmentId,
        send_site: Option<crate::chunk::ExecutableSendSite>,
        selected_send: Option<SelectedSend<'_>>,
    ) -> VmDriveResult<()> {
        self.call_method_with_selector_as_and_environments_and_boundary(
            callee,
            method,
            arity,
            selector,
            layout,
            source_range,
            caller_authority,
            type_environment,
            conformance_environment,
            send_site,
            None,
            selected_send,
            None,
            None,
            Default::default(),
        )
    }

    /// Enters a rest method whose window still has the incoming call shape,
    /// carrying the site's evidence for the captures made at frame entry.
    #[allow(clippy::too_many_arguments)]
    pub(super) fn call_rest_method_with_capture_evidence(
        &mut self,
        callee: &Value,
        method: ObjRef,
        arity: usize,
        selector: Symbol,
        layout: InvocationLayout,
        source_range: SourceRange,
        caller_authority: (Option<ClassId>, RuntimeAccessOrigin),
        type_environment: crate::typing::environment::RuntimeTypeEnvironmentId,
        conformance_environment: crate::typing::RuntimeConformanceEnvironmentId,
        send_site: Option<crate::chunk::ExecutableSendSite>,
        rest_evidence: super::dispatch::RestCaptureEvidence<'_>,
    ) -> VmDriveResult<()> {
        self.call_method_with_selector_as_and_environments_and_boundary(
            callee,
            method,
            arity,
            selector,
            Some(layout),
            source_range,
            caller_authority,
            type_environment,
            conformance_environment,
            send_site,
            None,
            None,
            None,
            None,
            rest_evidence,
        )
    }

    /// Exact selector of a window entering a rest method.
    ///
    /// Dispatch normally supplies it. Forwarding paths may only name the
    /// declaration, whose selector is the minimum shape; its base is then
    /// extended with the lanes that actually arrived.
    fn incoming_rest_selector(&mut self, selector: Symbol, layout: &InvocationLayout) -> Symbol {
        use telos_common::selector::{Selector, SelectorSlot};
        let named = Selector::decode(self.resolve_symbol(selector));
        if named.slots.len() == layout.physical_arity() {
            return selector;
        }
        let slots = std::iter::repeat_n(SelectorSlot::Positional, layout.structural_positionals())
            .chain(layout.labels().iter().map(|label| SelectorSlot::Label(self.resolve_symbol(*label).into())))
            .collect();
        let incoming = Selector { slots, ..named }.encode();
        self.interner.intern(&incoming)
    }

    pub(crate) fn current_viewer_module(&self) -> Option<ObjRef> {
        self.frames.last().map(|frame| self.heap.closure(frame.closure).module)
    }

    pub(crate) fn prepare_checked_return_boundary(
        &mut self,
        selector: Symbol,
        send_site: Option<&crate::chunk::ExecutableSendSite>,
    ) -> PhResult<Option<crate::frame::CheckedReturnBoundary>> {
        let Some(crate::chunk::ExecutableSendSite::Checked { caller_contract, .. }) = send_site else {
            return Ok(None);
        };
        let caller_environment = self
            .frames
            .last()
            .map(|frame| frame.type_environment)
            .unwrap_or(crate::typing::RuntimeTypeEnvironmentId::EMPTY);
        let viewer_module = self.current_viewer_module();
        let expected = self.checked_site_expected_result(caller_contract, caller_environment)?;
        Ok(Some(crate::frame::CheckedReturnBoundary {
            selector,
            expected,
            viewer_module,
        }))
    }

    /// Shared result-boundary check kernel (`TypeError(site: Result(selector))`).
    pub(crate) fn check_result_boundary(
        &mut self,
        selector: Symbol,
        value: Value,
        expected: crate::typing::RuntimeTypeRef,
        viewer_module: Option<ObjRef>,
        unavailable_context: &str,
    ) -> PhResult<Value> {
        let viewer = viewer_module.map(|module_obj| self.heap.module(module_obj).id.clone());
        let original_len = self.stack.len();
        self.stack.push(value);
        let result = match crate::typing::membership::reflected_value_membership_with_viewer(self, value, expected, viewer.as_ref()) {
            crate::typing::membership::ReflectedMembership::Member => Ok(value),
            crate::typing::membership::ReflectedMembership::NotMember => Err(self.result_type_error(selector, value, expected)?.into()),
            crate::typing::membership::ReflectedMembership::Unavailable => {
                let selector_text = self.resolve_symbol(selector).to_owned();
                let expected_text = crate::typing::inspect::display(&self.runtime_typing_context, &self.typing_registry, &self.heap, expected);
                Err(RuntimeError::Message(format!(
                    "{unavailable_context} for `{selector_text}` expecting `{expected_text}` requires unavailable runtime membership evidence"
                ))
                .into())
            }
        };
        self.stack.truncate(original_len);
        result
    }

    /// Entry half of a checked (Dynamic) send: each fixed argument must be a
    /// member of the selected arm's declared parameter type before the arm runs
    /// (`TypeError(site: Argument(selector))`), mirroring the result boundary.
    ///
    /// The window is `receiver_idx + 1 ..= receiver_idx + arity` on the VM stack.
    /// A parameter whose template cannot be grounded in `type_environment`
    /// (an unbound generic parameter) or whose membership has no runtime
    /// evidence is left to the arm, as before; only a decided miss raises.
    fn receiver_type_for_method_activation(&mut self, method: ObjRef, receiver: Value) -> crate::typing::RuntimeTypeRef {
        if matches!(self.heap.method(method).kind, MethodKind::ProxyStub)
            && let Some(spec) = self.heap.method(method).proxy_stub.as_ref()
        {
            self.surface_receiver_type(spec.source_surface)
        } else {
            crate::typing::runtime_conformance::value_receiver_runtime_type(self, receiver)
        }
    }

    fn check_checked_entry_arguments(
        &mut self,
        method: ObjRef,
        selector: Symbol,
        receiver_idx: usize,
        arity: usize,
        type_environment: crate::typing::RuntimeTypeEnvironmentId,
        origin: RuntimeAccessOrigin,
    ) -> PhResult<()> {
        let exact_selector = telos_common::selector::Selector::decode(self.resolve_symbol(selector));
        let leaf = self.resolve_inherited_alias_leaf(method, "checked entry inherited alias has no delegate")?;
        self.ensure_method_semantics(leaf)?;
        if matches!(self.heap.method(leaf).kind, MethodKind::ProxyStub) && self.typing_registry.method_semantics.get(leaf).is_none() {
            if let Some(arms) = self.structural_proxy_stub_arms(leaf, &exact_selector)? {
                if arms.len() > 1 {
                    let args_slice = self.stack[receiver_idx + 1..receiver_idx + 1 + arity].to_vec();
                    let admitted = self.select_structural_proxy_arms(&exact_selector, &arms, &args_slice, origin)?;
                    if admitted.is_none() {
                        return Err(RuntimeError::Message(format!(
                            "checked structural proxy call to `{}` does not match any exposed arm",
                            exact_selector.encode()
                        ))
                        .into());
                    }
                    return Ok(());
                }
            } else if let Some(spec) = self.heap.method(leaf).proxy_stub.clone()
                && let Some(source_class) =
                    crate::typing::inspect::surface_origin_class(&self.runtime_typing_context, &self.typing_registry, spec.source_surface)
            {
                let capture = self.capture_dispatch_world();
                if let Some(binding) = self.lookup_class_family_binding(source_class, selector, &capture) {
                    match binding {
                        super::dispatch_world::WorldMethodBinding::Route { head, arms, plan } => {
                            let layout = self.invocation_layout_for_selector(selector, arity)?;
                            let mut fast_hit = false;
                            let selection = match plan {
                                crate::method::RoutePlanState::Ready(plan) => {
                                    fast_hit = true;
                                    self.select_route_plan(head, &plan, arity, Some(&layout))?
                                }
                                crate::method::RoutePlanState::Invalid(msg) => return Err(RuntimeError::Internal((*msg).into()).into()),
                                crate::method::RoutePlanState::Pending => self.select_route_arms_with_layout(head, &arms, arity, Some(&layout))?,
                            };
                            crate::vm_counter!(self, route.route_selections);
                            if fast_hit {
                                crate::vm_counter!(self, route.route_plan_fast_hits);
                            }
                            match selection {
                                super::dispatch::RouteSelection::Selected(selected_arm) => {
                                    let effective_env = if type_environment == crate::typing::environment::RuntimeTypeEnvironmentId::EMPTY
                                        && crate::typing::runtime_conformance::method_requires_runtime_environment(self, self.stack[receiver_idx], selected_arm)
                                    {
                                        let receiver_ty = self.surface_receiver_type(spec.source_surface);
                                        if crate::typing::runtime_conformance::callable_signature_requires_runtime_environment(self, selected_arm) {
                                            let exact = telos_common::selector::Selector::decode(self.resolve_symbol(selector));
                                            let args = self.stack[receiver_idx + 1..receiver_idx + 1 + arity].to_vec();
                                            let generics = crate::primitive::route_reflection::fix_route_generics_with_receiver(
                                                self,
                                                &[selected_arm],
                                                None,
                                                Some(receiver_ty),
                                                &exact,
                                                &args,
                                                "checked proxy route",
                                            )?;
                                            crate::primitive::route_reflection::route_arm_environment_with_receiver(
                                                self,
                                                &[selected_arm],
                                                selected_arm,
                                                &generics,
                                                Some(receiver_ty),
                                                "checked proxy route",
                                            )?
                                        } else {
                                            self.ensure_method_semantics(selected_arm)?;
                                            crate::typing::runtime_conformance::specialize_callable_environment(
                                                self,
                                                selected_arm,
                                                Some(receiver_ty),
                                                &[],
                                                false,
                                                "checked proxy route",
                                            )?
                                            .type_environment
                                        }
                                    } else {
                                        type_environment
                                    };
                                    return self.check_checked_entry_arguments(selected_arm, selector, receiver_idx, arity, effective_env, origin);
                                }
                                super::dispatch::RouteSelection::NoAdmittingArm(frontier) => {
                                    let assigned = matches!(
                                        exact_selector.kind,
                                        telos_common::selector::SelectorKind::Setter | telos_common::selector::SelectorKind::SubscriptSet
                                    ) && usize::from(frontier.slot) + 1 == arity;
                                    let expected = self.route_miss_expected_type(head, &frontier)?;
                                    return Err(self.route_type_error(selector, frontier.slot, assigned, frontier.actual, expected)?.into());
                                }
                            }
                        }
                        super::dispatch_world::WorldMethodBinding::Direct(target_method) if target_method != leaf => {
                            return self.check_checked_entry_arguments(target_method, selector, receiver_idx, arity, type_environment, origin);
                        }
                        super::dispatch_world::WorldMethodBinding::Direct(_) => {}
                    }
                }
            }
        }
        let environment = self
            .runtime_type_environments
            .get(type_environment)
            .cloned()
            .unwrap_or_else(|| crate::typing::RuntimeTypeEnvironment::new(Vec::new()));
        let Some(contract) = crate::typing::arm_contract::argument_contract(self, leaf, &environment, &exact_selector, arity, false)? else {
            return Ok(());
        };
        let viewer = self.membership_viewer_for_origin(origin)?;
        let projected_slots = crate::typing::arm_contract::project_argument_slots(self, &contract, &exact_selector);
        let is_assigned_kind = matches!(
            exact_selector.kind,
            telos_common::selector::SelectorKind::Setter | telos_common::selector::SelectorKind::SubscriptSet
        );
        for (slot, expected_opt) in projected_slots.into_iter().enumerate() {
            if slot >= arity {
                break;
            }
            let Some(expected) = expected_opt else {
                continue;
            };
            let actual = self.stack[receiver_idx + 1 + slot];
            if let crate::typing::membership::ReflectedMembership::NotMember =
                crate::typing::membership::reflected_value_membership_with_viewer(self, actual, expected, viewer.as_ref())
            {
                let assigned = is_assigned_kind && slot + 1 == arity;
                let slot = u16::try_from(slot).map_err(|_| RuntimeError::Internal("checked entry slot exceeds u16".into()))?;
                return Err(self.route_type_error(selector, slot, assigned, actual, expected)?.into());
            }
        }
        if contract.has_lanes() {
            let args_slice = self.stack[receiver_idx + 1..receiver_idx + 1 + arity].to_vec();
            if !crate::typing::arm_contract::value_contract_admits(self, &contract, &exact_selector, &args_slice, viewer.as_ref())? {
                return Err(RuntimeError::Message(format!(
                    "checked entry arguments do not satisfy declared rest lane contract for `{}`",
                    exact_selector.encode()
                ))
                .into());
            }
        }
        Ok(())
    }

    pub(crate) fn check_checked_return_boundary(&mut self, boundary: crate::frame::CheckedReturnBoundary, value: Value) -> PhResult<Value> {
        self.check_result_boundary(boundary.selector, value, boundary.expected, boundary.viewer_module, "checked return boundary")
    }

    pub(crate) fn check_callee_return_integrity_boundary(
        &mut self,
        boundary: crate::frame::CalleeReturnIntegrityBoundary,
        type_environment: crate::typing::environment::RuntimeTypeEnvironmentId,
        value: Value,
    ) -> PhResult<Value> {
        let environment = self
            .runtime_type_environments
            .get(type_environment)
            .cloned()
            .ok_or_else(|| RuntimeError::Internal("callee return integrity has no runtime type environment".into()))?;
        let expected = crate::typing::instantiate_ground_type_recipe(
            crate::typing::RuntimeTypeRecipe::Template(boundary.expected_template),
            &environment,
            &mut self.runtime_typing_context,
            &self.typing_registry,
        )
        .ok_or_else(|| RuntimeError::Message("callee return contract is not ground in its runtime type environment".into()))?;
        self.check_result_boundary(boundary.selector, value, expected, boundary.viewer_module, "callee return integrity")
    }

    pub(crate) fn maybe_check_checked_return(&mut self, checked_return: Option<crate::frame::CheckedReturnBoundary>, value: Value) -> PhResult<Value> {
        match checked_return {
            Some(boundary) => self.check_checked_return_boundary(boundary, value),
            None => Ok(value),
        }
    }

    pub(crate) fn finalize_frame_return(&mut self, frame: &crate::frame::CallFrame, value: Value) -> PhResult<Value> {
        let value = if let Some(evidence_id) = frame.erases_self_result_with_evidence {
            if !value.is_existential() {
                let carrier_ref = self
                    .heap
                    .alloc(crate::heap::Object::Existential(Box::new(crate::heap::ExistentialCarrierObject {
                        underlying: value,
                        evidence: evidence_id,
                    })));
                Value::existential(carrier_ref)
            } else {
                value
            }
        } else {
            value
        };
        let value = match frame.callee_return_integrity {
            Some(boundary) => self.check_callee_return_integrity_boundary(boundary, frame.type_environment, value)?,
            None => value,
        };
        self.maybe_check_checked_return(frame.checked_return, value)
    }

    fn deliver_immediate_result(&mut self, receiver_idx: usize, value: Value, checked_return: Option<crate::frame::CheckedReturnBoundary>) -> PhResult<()> {
        self.stack.truncate(receiver_idx);
        let value = self.maybe_check_checked_return(checked_return, value)?;
        self.stack.push(value);
        Ok(())
    }

    #[allow(clippy::too_many_arguments)]
    fn call_method_with_selector_as_and_environments_and_boundary(
        &mut self,
        callee: &Value,
        method: ObjRef,
        arity: usize,
        selector: Symbol,
        layout: Option<InvocationLayout>,
        source_range: SourceRange,
        caller_authority: (Option<ClassId>, RuntimeAccessOrigin),
        mut type_environment: crate::typing::environment::RuntimeTypeEnvironmentId,
        mut conformance_environment: crate::typing::RuntimeConformanceEnvironmentId,
        send_site: Option<crate::chunk::ExecutableSendSite>,
        checked_return_override: Option<crate::frame::CheckedReturnBoundary>,
        selected_send: Option<SelectedSend<'_>>,
        forwarding_caller: Option<(Option<ClassId>, RuntimeAccessOrigin)>,
        selected_trait: Option<&crate::chunk::ExecutableTraitInvocationSpec>,
        rest_evidence: super::dispatch::RestCaptureEvidence<'_>,
    ) -> VmDriveResult<()> {
        // Capability entry permission and ambient forwarding permission are
        // distinct: a native gateway must never borrow a Family's viewer.
        let native_caller = forwarding_caller.unwrap_or(caller_authority);
        let method = if matches!(self.heap.method(method).kind, MethodKind::RouteHead) {
            self.authorize_method_access_as(method, caller_authority.0, caller_authority.1)?;
            match self.select_route_arm(method, arity)? {
                super::dispatch::RouteSelection::Selected(arm) => {
                    if let Some(recipe) = selected_send.as_ref().and_then(|send| send.specialized_call) {
                        self.validate_specialized_call(recipe, arm)?;
                        let (next_type_env, next_conf_env) =
                            self.prepare_specialized_call_environments_in_world(recipe, arm, type_environment, conformance_environment)?;
                        type_environment = next_type_env;
                        conformance_environment = next_conf_env;
                    }
                    arm
                }
                super::dispatch::RouteSelection::NoAdmittingArm(_) if self.native_candidate_boundary == Some(self.native_activation_depth + 1) => {
                    // TryInvokeExact consumes this private outcome at the
                    // candidate boundary, before any member has been entered.
                    return Err(crate::error::PhError::NativeDecline.into());
                }
                super::dispatch::RouteSelection::NoAdmittingArm(_)
                    if self.pending_candidate_probe.is_some_and(|pending| pending.frames_before == self.frames.len()) =>
                {
                    // Evidence-bearing invocations arm their continuation
                    // before entry. An admission miss has no frame to unwind.
                    let pending = self.pending_candidate_probe.take().expect("pending candidate checked above");
                    self.stack.truncate(pending.stack_base);
                    self.frames
                        .last_mut()
                        .ok_or_else(|| RuntimeError::Internal("candidate continuation has no frame".into()))?
                        .ip = pending.decline_ip;
                    crate::vm_counter!(self, bilateral.outcome_fallback);
                    return Ok(());
                }
                super::dispatch::RouteSelection::NoAdmittingArm(frontier) => {
                    let signature = &self.heap.method(method).signature;
                    let selector = signature.selector;
                    let assigned = matches!(signature.kind, SignatureKind::Setter | SignatureKind::SubscriptSet(_)) && usize::from(frontier.slot) + 1 == arity;
                    let expected = self.route_miss_expected_type(method, &frontier)?;
                    return Err(self.route_type_error(selector, frontier.slot, assigned, frontier.actual, expected)?.into());
                }
            }
        } else {
            method
        };
        let checked_tuple_at = send_site.as_ref().and_then(|site| site.tuple_at_ref());
        if let Some(checked) = checked_tuple_at
            && !crate::primitive::tuple::is_checked_tuple_lookup_native_method(self, method, checked.operation)
        {
            return Err(RuntimeError::Internal("checked Tuple lookup site selected a different native method".into()).into());
        }
        let caller_type_environment = self
            .frames
            .last()
            .map(|frame| frame.type_environment)
            .unwrap_or(crate::typing::RuntimeTypeEnvironmentId::EMPTY);
        let checked_return = match checked_return_override {
            Some(boundary) => Some(boundary),
            None => self.prepare_checked_return_boundary(selector, send_site.as_ref())?,
        };
        if matches!(self.heap.method(method).kind, MethodKind::Primitive(PrimitiveFn::Legacy(_))) {
            return self.call_method_legacy(
                callee,
                method,
                arity,
                source_range,
                caller_authority,
                type_environment,
                conformance_environment,
                checked_return,
                native_caller,
            );
        }

        self.authorize_method_access_as(method, caller_authority.0, caller_authority.1)?;
        let receiver_idx = self.stack.len() - arity - 1;
        let receiver = self.stack[receiver_idx];
        // Admission reads the window by selector slot, so a rest method needs the
        // incoming shape even when the caller only knew the declared selector.
        let selector = match layout.as_ref() {
            Some(layout) if self.heap.method(method).signature.rest.is_some() => self.incoming_rest_selector(selector, layout),
            _ => selector,
        };
        let (mut type_environment, mut conformance_environment) = (type_environment, conformance_environment);
        let native_leaf = self.resolve_inherited_alias_leaf(method, "native dispatch alias has no delegate")?;
        let requires_tuple_native_environment =
            crate::primitive::tuple::is_tuple_at_native_method(self, native_leaf) || crate::primitive::tuple::is_tuple_get_native_method(self, native_leaf);
        if requires_tuple_native_environment {
            self.ensure_method_semantics(native_leaf)?;
        }
        let selected_default = if let Some(spec) = selected_trait {
            crate::typing::runtime_conformance::prepare_selected_monomorphic_trait_default_environment(
                self,
                method,
                receiver,
                spec,
                type_environment,
                conformance_environment,
            )
            .map_err(crate::error::VmDriveError::classify)?
        } else {
            None
        };
        // An authenticated safe Tuple site carries the complete checked
        // receiver/key/payload/result recipes in the caller environment.
        // The native kernel validates membership and replays the calculus
        // before constructing Option. Do not merge a narrower concrete
        // receiver's owner binding into that independent checked contract.
        // Ordinary native sends and all other activations retain the strict
        // environment merge below.
        let checked_safe_tuple = checked_tuple_at.is_some_and(|site| {
            matches!(
                site.operation,
                crate::primitive::tuple::TupleCheckedOperation::SafeInteger | crate::primitive::tuple::TupleCheckedOperation::SafeSymbol
            )
        });
        if checked_safe_tuple {
            if selected_trait.is_some() || selected_default.is_some() {
                return Err(RuntimeError::Internal("checked Tuple site cannot activate a trait default".into()).into());
            }
        } else if let Some((types, conformances)) = selected_default {
            type_environment = types;
            conformance_environment = conformances;
        } else if type_environment == crate::typing::environment::RuntimeTypeEnvironmentId::EMPTY
            && conformance_environment == crate::typing::RuntimeConformanceEnvironmentId::EMPTY
        {
            let leaf = self.resolve_inherited_alias_leaf(method, "dynamic dispatch alias has no delegate")?;
            let is_checked_site = matches!(send_site, Some(crate::chunk::ExecutableSendSite::Checked { .. }));
            let is_source_closure = matches!(self.heap.method(leaf).kind, crate::method::MethodKind::Closure(_));
            crate::vm_counter!(
                self,
                send.environment_checks,
                is_checked_site || is_source_closure || requires_tuple_native_environment
            );
            if (is_checked_site || is_source_closure || requires_tuple_native_environment)
                && crate::typing::runtime_conformance::method_requires_runtime_environment(self, receiver, leaf)
            {
                crate::vm_counter!(self, send.environment_required);
                let receiver_ty = self.receiver_type_for_method_activation(leaf, receiver);
                type_environment = if crate::typing::runtime_conformance::callable_signature_requires_runtime_environment(self, leaf) {
                    let exact_selector = telos_common::selector::Selector::decode(self.resolve_symbol(selector));
                    let args = self.stack[receiver_idx + 1..receiver_idx + 1 + arity].to_vec();
                    let generics = crate::primitive::route_reflection::fix_route_generics_with_receiver(
                        self,
                        &[method],
                        None,
                        Some(receiver_ty),
                        &exact_selector,
                        &args,
                        "dynamic send",
                    )
                    .map_err(crate::error::VmDriveError::classify)?;
                    crate::primitive::route_reflection::route_arm_environment_with_receiver(
                        self,
                        &[method],
                        method,
                        &generics,
                        Some(receiver_ty),
                        "dynamic send",
                    )
                    .map_err(crate::error::VmDriveError::classify)?
                } else {
                    self.ensure_method_semantics(leaf)
                        .map_err(|err| crate::error::VmDriveError::classify(err.into()))?;
                    crate::typing::runtime_conformance::specialize_callable_environment(self, leaf, Some(receiver_ty), &[], false, "dynamic send")
                        .map_err(crate::error::VmDriveError::classify)?
                        .type_environment
                };
                let caller_conf = self
                    .frames
                    .last()
                    .map(|frame| frame.conformance_environment)
                    .unwrap_or(crate::typing::RuntimeConformanceEnvironmentId::EMPTY);
                let has_receiver_evidence = self
                    .unwrap_existential(receiver)
                    .as_obj()
                    .and_then(|obj| self.heap.constructor_evidence(obj))
                    .is_some_and(|env| env != crate::typing::RuntimeConformanceEnvironmentId::EMPTY);
                if type_environment != crate::typing::environment::RuntimeTypeEnvironmentId::EMPTY
                    || caller_conf != crate::typing::RuntimeConformanceEnvironmentId::EMPTY
                    || has_receiver_evidence
                {
                    conformance_environment = crate::typing::runtime_conformance::resolve_runtime_conformance_environment(
                        self,
                        method,
                        Some(receiver),
                        type_environment,
                        caller_conf,
                        "dynamic send",
                    )
                    .map_err(crate::error::VmDriveError::classify)?;
                }
            }
        } else {
            let leaf = self.resolve_inherited_alias_leaf(method, "dynamic dispatch alias has no delegate")?;
            let is_checked_site = matches!(send_site, Some(crate::chunk::ExecutableSendSite::Checked { .. }));
            let is_source_closure = matches!(self.heap.method(leaf).kind, crate::method::MethodKind::Closure(_));
            crate::vm_counter!(
                self,
                send.environment_checks,
                is_checked_site || is_source_closure || requires_tuple_native_environment
            );
            if (is_checked_site || is_source_closure || requires_tuple_native_environment)
                && crate::typing::runtime_conformance::method_requires_runtime_environment(self, receiver, leaf)
            {
                crate::vm_counter!(self, send.environment_required);
                let receiver_ty = self.receiver_type_for_method_activation(leaf, receiver);
                let supplement =
                    crate::typing::runtime_conformance::specialize_callable_environment(self, leaf, Some(receiver_ty), &[], false, "method activation")
                        .map_err(crate::error::VmDriveError::classify)?;
                let projected = self
                    .runtime_type_environments
                    .get(type_environment)
                    .cloned()
                    .ok_or_else(|| RuntimeError::Internal("method activation: projected type environment is unavailable".into()))?;
                let is_tuple_covariant_activation = requires_tuple_native_environment
                    || self.heap.method(leaf).holder == Some(self.universe.classes.resolve(telos_native_meta::UniverseKey::Tuple));
                if is_tuple_covariant_activation {
                    // `Tuple<***Es>` is structurally covariant in `***Es`, and
                    // Tuple methods (`first`, `last`, `at(_)`, `get(_)`, etc.)
                    // reify `Option<Element>` / projection carriers from the
                    // checked formal receiver contract (`Tuple<P>`). Verify
                    // that the concrete runtime receiver is a subtype of the
                    // compiler-projected `Tuple` contract, and retain the
                    // compiler-projected environment without narrowing it to the
                    // concrete runtime receiver.
                    if let (Some(projected_self), Some(receiver_self)) = (projected.self_type, supplement.type_env.self_type)
                        && !crate::typing::identity::equivalent(&self.runtime_typing_context, &self.typing_registry, projected_self, receiver_self)
                        && crate::typing::relation::subtype(&self.runtime_typing_context, &self.typing_registry, &self.heap, receiver_self, projected_self)
                            != Some(true)
                    {
                        return Err(RuntimeError::Internal(format!(
                            "compiler-projected and receiver-derived runtime Self bindings conflict: projected {projected_self:?}, receiver {receiver_self:?}"
                        ))
                        .into());
                    }
                    let mut retained = projected.clone();
                    let mut retained_bindings = retained.bindings.to_vec();
                    for (parameter, receiver_param_ty) in supplement.type_env.bindings.iter() {
                        match retained_bindings.binary_search_by(|(existing, _)| existing.cmp(parameter)) {
                            Ok(index) => {
                                let projected_param_ty = retained_bindings[index].1;
                                let compatible = crate::typing::identity::equivalent(
                                    &self.runtime_typing_context,
                                    &self.typing_registry,
                                    projected_param_ty,
                                    *receiver_param_ty,
                                ) || crate::typing::environment::materialize_complete_pack_as_tuple(
                                    projected_param_ty,
                                    &mut self.runtime_typing_context,
                                    &self.typing_registry,
                                )
                                .is_some_and(|projected_tuple| {
                                    // Prefer non-materializing subtype proof first so lazy MetadataTuple
                                    // receivers do not eagerly reify all elements (P10/P11).
                                    crate::typing::relation::subtype(
                                        &self.runtime_typing_context,
                                        &self.typing_registry,
                                        &self.heap,
                                        receiver_ty,
                                        projected_tuple,
                                    ) == Some(true)
                                        || crate::typing::membership::reflected_value_membership(self, receiver, projected_tuple)
                                            == crate::typing::membership::ReflectedMembership::Member
                                }) || crate::typing::relation::subtype(
                                    &self.runtime_typing_context,
                                    &self.typing_registry,
                                    &self.heap,
                                    *receiver_param_ty,
                                    projected_param_ty,
                                ) == Some(true);
                                if !compatible {
                                    return Err(RuntimeError::Internal("compiler-projected and receiver-derived runtime bindings conflict".into()).into());
                                }
                            }
                            Err(insert_at) => {
                                retained_bindings.insert(insert_at, (parameter.clone(), *receiver_param_ty));
                            }
                        }
                    }
                    retained.bindings = retained_bindings.into_boxed_slice();
                    if retained.self_type.is_none() {
                        retained.self_type = supplement.type_env.self_type;
                    }
                    for (parameter, receiver_val) in supplement.type_env.value_bindings.iter() {
                        if let Ok(index) = retained.value_bindings.binary_search_by(|(existing, _)| existing.cmp(parameter)) {
                            let projected_val = retained.value_bindings[index].1;
                            if !crate::typing::identity::equivalent_values(&self.runtime_typing_context, &self.typing_registry, projected_val, *receiver_val) {
                                return Err(RuntimeError::Internal("compiler-projected and receiver-derived runtime bindings conflict".into()).into());
                            }
                        }
                    }
                    type_environment = self.runtime_type_environments.intern(retained);
                } else {
                    let self_conflict = match (projected.self_type, supplement.type_env.self_type) {
                        (Some(left), Some(right)) if !crate::typing::identity::equivalent(&self.runtime_typing_context, &self.typing_registry, left, right) => {
                            Some((left, right))
                        }
                        _ => None,
                    };

                    // A compiler-projected call environment may intentionally keep
                    // an associated/type-member projection symbolic when the caller
                    // frame cannot ground it yet. The selected receiver can carry
                    // the exact owner argument (for example Option<String> after an
                    // Iterate::next result). Let that exact receiver binding finish
                    // an unresolved projected slot, but never let it override a
                    // different ground compiler binding.
                    //
                    // For declared-variant generic parameters, retain the sound
                    // compiler-projected binding when the receiver binding satisfies
                    // the parameter's declared variance (Covariant: receiver <: projected;
                    // Contravariant: projected <: receiver). Invariant parameters
                    // continue to require strict equivalence.
                    let mut retained = projected.clone();
                    let mut retained_bindings = retained.bindings.to_vec();
                    let mut variance_retained_any = false;
                    for (parameter, receiver_ty) in supplement.type_env.bindings.iter() {
                        let Ok(index) = retained_bindings.binary_search_by(|(existing, _)| existing.cmp(parameter)) else {
                            continue;
                        };
                        let projected_ty = retained_bindings[index].1;
                        if crate::typing::identity::equivalent(&self.runtime_typing_context, &self.typing_registry, projected_ty, *receiver_ty) {
                            continue;
                        }
                        let projected_ground = crate::typing::instantiate_ground_type_recipe(
                            crate::typing::RuntimeTypeRecipe::Closed(projected_ty),
                            &projected,
                            &mut self.runtime_typing_context,
                            &self.typing_registry,
                        );
                        let receiver_ground = crate::typing::instantiate_ground_type_recipe(
                            crate::typing::RuntimeTypeRecipe::Closed(*receiver_ty),
                            &supplement.type_env,
                            &mut self.runtime_typing_context,
                            &self.typing_registry,
                        );
                        let receiver_completes_projection = match (projected_ground, receiver_ground) {
                            (None, Some(_)) => true,
                            (Some(left), Some(right)) => crate::typing::identity::equivalent(&self.runtime_typing_context, &self.typing_registry, left, right),
                            _ => false,
                        };
                        if receiver_completes_projection {
                            retained_bindings[index].1 = *receiver_ty;
                            continue;
                        }
                        let variance = self.typing_registry.parameter_variance(parameter);
                        let variance_compatible = match variance {
                            telos_type_meta::generic::VarianceRef::Covariant => {
                                crate::typing::relation::subtype(&self.runtime_typing_context, &self.typing_registry, &self.heap, *receiver_ty, projected_ty)
                                    == Some(true)
                            }
                            telos_type_meta::generic::VarianceRef::Contravariant => {
                                crate::typing::relation::subtype(&self.runtime_typing_context, &self.typing_registry, &self.heap, projected_ty, *receiver_ty)
                                    == Some(true)
                            }
                            telos_type_meta::generic::VarianceRef::Invariant => {
                                crate::typing::relation::subtype(&self.runtime_typing_context, &self.typing_registry, &self.heap, *receiver_ty, projected_ty)
                                    == Some(true)
                                    && crate::typing::relation::subtype(
                                        &self.runtime_typing_context,
                                        &self.typing_registry,
                                        &self.heap,
                                        projected_ty,
                                        *receiver_ty,
                                    ) == Some(true)
                            }
                        };
                        if variance_compatible {
                            variance_retained_any = true;
                        }
                    }
                    retained.bindings = retained_bindings.into_boxed_slice();

                    let merged = if variance_retained_any {
                        // Validate Self and every binding under declared variance,
                        // keeping compiler-projected bindings authoritative.
                        if let (Some(left), Some(right)) = (projected.self_type, supplement.type_env.self_type)
                            && !crate::typing::identity::equivalent(&self.runtime_typing_context, &self.typing_registry, left, right)
                            && crate::typing::relation::subtype(&self.runtime_typing_context, &self.typing_registry, &self.heap, right, left) != Some(true)
                        {
                            return Err(RuntimeError::Internal(format!(
                                "compiler-projected and receiver-derived runtime Self bindings conflict: projected {left:?}, receiver {right:?}"
                            ))
                            .into());
                        }
                        let mut out_bindings = retained.bindings.to_vec();
                        for (parameter, receiver_ty) in supplement.type_env.bindings.iter() {
                            match out_bindings.binary_search_by(|(existing, _)| existing.cmp(parameter)) {
                                Ok(index) => {
                                    let projected_ty = out_bindings[index].1;
                                    let compatible =
                                        crate::typing::identity::equivalent(&self.runtime_typing_context, &self.typing_registry, projected_ty, *receiver_ty)
                                            || match self.typing_registry.parameter_variance(parameter) {
                                                telos_type_meta::generic::VarianceRef::Covariant => {
                                                    crate::typing::relation::subtype(
                                                        &self.runtime_typing_context,
                                                        &self.typing_registry,
                                                        &self.heap,
                                                        *receiver_ty,
                                                        projected_ty,
                                                    ) == Some(true)
                                                }
                                                telos_type_meta::generic::VarianceRef::Contravariant => {
                                                    crate::typing::relation::subtype(
                                                        &self.runtime_typing_context,
                                                        &self.typing_registry,
                                                        &self.heap,
                                                        projected_ty,
                                                        *receiver_ty,
                                                    ) == Some(true)
                                                }
                                                telos_type_meta::generic::VarianceRef::Invariant => {
                                                    crate::typing::relation::subtype(
                                                        &self.runtime_typing_context,
                                                        &self.typing_registry,
                                                        &self.heap,
                                                        *receiver_ty,
                                                        projected_ty,
                                                    ) == Some(true)
                                                        && crate::typing::relation::subtype(
                                                            &self.runtime_typing_context,
                                                            &self.typing_registry,
                                                            &self.heap,
                                                            projected_ty,
                                                            *receiver_ty,
                                                        ) == Some(true)
                                                }
                                            };
                                    if !compatible {
                                        return Err(RuntimeError::Internal("compiler-projected and receiver-derived runtime bindings conflict".into()).into());
                                    }
                                }
                                Err(insert_at) => {
                                    out_bindings.insert(insert_at, (parameter.clone(), *receiver_ty));
                                }
                            }
                        }
                        retained.bindings = out_bindings.into_boxed_slice();
                        for (parameter, receiver_val) in supplement.type_env.value_bindings.iter() {
                            if let Ok(index) = retained.value_bindings.binary_search_by(|(existing, _)| existing.cmp(parameter)) {
                                let projected_val = retained.value_bindings[index].1;
                                if !crate::typing::identity::equivalent_values(
                                    &self.runtime_typing_context,
                                    &self.typing_registry,
                                    projected_val,
                                    *receiver_val,
                                ) {
                                    return Err(RuntimeError::Internal("compiler-projected and receiver-derived runtime bindings conflict".into()).into());
                                }
                            }
                        }
                        retained
                    } else {
                        retained
                            .merge_checked_with_values(
                                &supplement.type_env,
                                |left, right| crate::typing::identity::equivalent(&self.runtime_typing_context, &self.typing_registry, left, right),
                                |left, right| crate::typing::identity::equivalent_values(&self.runtime_typing_context, &self.typing_registry, left, right),
                            )
                            .ok_or_else(|| {
                                RuntimeError::Internal(match self_conflict {
                                    Some((projected, receiver)) => format!(
                                        "compiler-projected and receiver-derived runtime Self bindings conflict: projected {projected:?}, receiver {receiver:?}"
                                    ),
                                    None => "compiler-projected and receiver-derived runtime bindings conflict".into(),
                                })
                            })?
                    };
                    type_environment = self.runtime_type_environments.intern(merged);
                }
                let caller_conformance_environment = self
                    .frames
                    .last()
                    .map(|frame| frame.conformance_environment)
                    .unwrap_or(crate::typing::RuntimeConformanceEnvironmentId::EMPTY);
                conformance_environment = crate::typing::runtime_conformance::complete_runtime_conformance_environment(
                    self,
                    leaf,
                    Some(receiver),
                    type_environment,
                    conformance_environment,
                    caller_conformance_environment,
                    "method activation",
                )
                .map_err(crate::error::VmDriveError::classify)?;
            }
        }
        if matches!(send_site, Some(crate::chunk::ExecutableSendSite::Checked { .. })) {
            self.check_checked_entry_arguments(method, selector, receiver_idx, arity, type_environment, caller_authority.1)?;
        }
        if self.heap.method(method).attribute_chain.is_some() {
            if checked_tuple_at.is_some() {
                return Err(RuntimeError::Internal("checked Tuple at site cannot activate an attributed method".into()).into());
            }
            return self.enter_method_attribute_chain(
                method,
                receiver_idx,
                selector,
                source_range,
                type_environment,
                conformance_environment,
                send_site,
                checked_return,
                selected_send,
            );
        }
        match self.heap.method(method).kind {
            MethodKind::Closure(closure_id) => {
                if let Some(rest) = self.heap.method(method).signature.rest.clone() {
                    let layout = match layout {
                        Some(layout) => layout,
                        None => self.invocation_layout_for_selector(selector, arity)?,
                    };
                    self.capture_rest_arguments(receiver_idx, &layout, &rest, closure_id, rest_evidence)?;
                }
                self.activate_method_closure(
                    *callee,
                    Some(method),
                    closure_id,
                    receiver_idx,
                    source_range,
                    type_environment,
                    conformance_environment,
                    checked_return,
                )
            }
            MethodKind::Primitive(PrimitiveFn::Shape(native_fn)) => {
                let layout = match layout {
                    Some(layout) => layout,
                    None => self.invocation_layout_for_selector(selector, arity)?,
                };
                layout.validate_for_signature(&self.heap.method(method).signature)?;
                layout.validate_window(receiver_idx, self.stack.len())?;
                if layout.physical_arity() != arity {
                    return Err(RuntimeError::Internal(format!(
                        "invocation layout arity {} does not match physical arity {}",
                        layout.physical_arity(),
                        arity
                    ))
                    .into());
                }
                self.check_native_activation()?;
                let view = ArgumentView::from_layout(receiver_idx, layout, native_caller.0, native_caller.1);
                let method_obj = self.heap.method(method);
                let selector_sym = method_obj.signature.selector;
                let class_name = method_obj
                    .holder
                    .map(|holder| self.heap.class(holder).name.clone())
                    .unwrap_or_else(|| self.heap.class(callee.class(self)).name.clone());
                let class_sym = self.interner.intern(&class_name);
                let frames_before = self.frames.len();
                let access_owner = method_obj.access_owner.or(method_obj.holder);
                let origin = method_obj.origin;
                let activation_id = self.next_native_context_id();
                #[cfg(test)]
                crate::vm::intrinsic_test_probe::record(|counts| counts.native_context += 1);
                let native_context = crate::vm::NativeMethodContext {
                    method,
                    access_owner,
                    origin,
                    caller_access: native_caller.0,
                    caller_origin: native_caller.1,
                    diagnostic: crate::error::NativeFrameIdentity {
                        class: class_sym,
                        selector: selector_sym,
                    },
                    type_environment,
                    tuple_at_result: checked_tuple_at.map(|site| (std::sync::Arc::clone(&site.recipes), caller_type_environment)),
                    conformance_environment,
                    activation_id,
                };
                self.native_method_contexts.push(native_context.clone());
                self.switch_pending = false;
                crate::vm_counter!(self, frame.native_activations);
                self.native_activation_depth += 1;
                let result = native_fn(self, receiver, view);
                self.native_method_contexts.pop();
                let activation_depth = self.native_activation_depth;
                self.native_activation_depth -= 1;
                let result = result.map_err(|error| match error {
                    crate::error::VmDriveError::Guest(error) => {
                        let error = self.normalize_native_decline(error, receiver, selector_sym, activation_depth);
                        crate::error::VmDriveError::Guest(self.with_native_error_origin(error, native_context.diagnostic))
                    }
                    fatal @ crate::error::VmDriveError::Fatal(_) => fatal,
                    res @ crate::error::VmDriveError::Resource(_) => res,
                });
                match result? {
                    CallOutcome::EnteredFrame => {
                        if let Some(boundary) = checked_return {
                            if let Some(frame) = self.frames.get_mut(frames_before) {
                                frame.checked_return = Some(boundary);
                            }
                        }
                        Ok(())
                    }
                    CallOutcome::EnteredControl => {
                        if let Some(boundary) = checked_return {
                            if let Some(control) = self
                                .control_stack
                                .records
                                .iter_mut()
                                .rev()
                                .find(|control| control.callback_floor == frames_before)
                            {
                                control.checked_return = Some(boundary);
                            }
                        }
                        Ok(())
                    }
                    CallOutcome::SwitchedFiber => {
                        self.switch_pending = false;
                        Ok(())
                    }
                    CallOutcome::Returned(value) => {
                        self.retain_native_result_runtime_type(value, method, type_environment)?;
                        if self.switch_pending {
                            self.switch_pending = false;
                        } else if self.frames.len() >= frames_before {
                            self.deliver_immediate_result(receiver_idx, value, checked_return)?;
                        } else {
                            let value = self.maybe_check_checked_return(checked_return, value)?;
                            self.stack.push(value);
                        }
                        Ok(())
                    }
                }
            }
            MethodKind::Primitive(PrimitiveFn::Legacy(_)) => unreachable!("legacy primitive returned above"),
            MethodKind::RouteHead => unreachable!("route head resolved to an exact arm above"),
            MethodKind::ProxyStub => self.activate_proxy_stub(method, receiver_idx, arity, selector, send_site, checked_return, type_environment),
            MethodKind::AttributeProvided => Err(RuntimeError::Internal("attribute-provided method has no executable chain".into()).into()),
            MethodKind::InheritedAlias => {
                let delegate = self
                    .heap
                    .method(method)
                    .inherited_alias
                    .as_ref()
                    .and_then(|alias| alias.delegate)
                    .ok_or_else(|| RuntimeError::Internal("inherited alias has no resolved exact delegate".into()))?;
                self.call_method_with_selector_as_and_environments_and_boundary(
                    callee,
                    delegate,
                    arity,
                    selector,
                    layout,
                    source_range,
                    caller_authority,
                    type_environment,
                    conformance_environment,
                    send_site,
                    checked_return,
                    selected_send,
                    forwarding_caller,
                    selected_trait,
                    rest_evidence,
                )
            }
            MethodKind::ModuleProjection(projection) => match projection {
                crate::method::ModuleProjection::BindingGet(binding) => {
                    if arity != 0 {
                        return Err(RuntimeError::Arity {
                            signature: "module.binding_get",
                            expected: 0,
                            found: arity,
                        }
                        .into());
                    }
                    let value = self
                        .heap
                        .module(binding.module)
                        .get_by_slot(binding.slot as usize)
                        .ok_or_else(|| RuntimeError::Internal(format!("binding slot {} out of range", binding.slot)))?;
                    if value.is_uninitialized_binding() {
                        let name = self.resolve_symbol(selector).to_string();
                        return Err(RuntimeError::UninitializedBinding { name }.into());
                    }
                    let value = self.surface_absence(value);
                    self.deliver_immediate_result(receiver_idx, value, checked_return)?;
                    Ok(())
                }
                crate::method::ModuleProjection::BindingSet(binding) => {
                    if arity != 1 {
                        return Err(RuntimeError::Arity {
                            signature: "module.binding_set",
                            expected: 1,
                            found: arity,
                        }
                        .into());
                    }
                    let value = self.stack[receiver_idx + 1];
                    self.heap.module_mut(binding.module).set_global(binding.slot as usize, value)?;
                    self.deliver_immediate_result(receiver_idx, value, checked_return)?;
                    Ok(())
                }
                crate::method::ModuleProjection::StaticConstantGet(reference) => {
                    if arity != 0 {
                        return Err(RuntimeError::Arity {
                            signature: "module.static_constant_get",
                            expected: 0,
                            found: arity,
                        }
                        .into());
                    }
                    let value = self.resolve_static_constant(reference)?;
                    self.deliver_immediate_result(receiver_idx, value, checked_return)?;
                    Ok(())
                }
                crate::method::ModuleProjection::ModuleGet(target_mod) => {
                    if arity != 0 {
                        return Err(RuntimeError::Arity {
                            signature: "module.module_get",
                            expected: 0,
                            found: arity,
                        }
                        .into());
                    }
                    self.deliver_immediate_result(receiver_idx, Value::obj(target_mod), checked_return)?;
                    Ok(())
                }
                crate::method::ModuleProjection::ForwardMethod {
                    target_method,
                    receiver: target_receiver,
                } => {
                    let target_selector = self.heap.method(target_method).signature.selector;
                    let target_authority = (None, self.heap.method(target_method).origin);
                    let target_val = Value::obj(target_receiver);
                    self.stack[receiver_idx] = target_val;
                    self.call_method_with_selector_as_and_environments_and_boundary(
                        &target_val,
                        target_method,
                        arity,
                        target_selector,
                        layout,
                        source_range,
                        target_authority,
                        type_environment,
                        conformance_environment,
                        send_site,
                        checked_return,
                        None,
                        forwarding_caller,
                        None,
                        rest_evidence,
                    )
                }
            },
        }
    }

    /// A selector alone never authorizes caller attribution. Check the
    /// selected method while its semantic binding is still available,
    /// including detached conditional implementations.
    fn checked_extraction_helper(&self, method: ObjRef) -> Option<crate::typing::RuntimeCallableRef> {
        use telos_native_meta::UniverseKey;
        use telos_semantic::{core_surface::universe_declaration, metadata::stable_identity::to_stable_declaration};
        use telos_type_meta::identity::{StableCallableOwnerRef, StableDispatchSide};

        let selector = self.resolve_symbol(self.heap.method(method).signature.selector);
        let keys: &[_] = match selector {
            "unwrap" | "expect(_)" => &[UniverseKey::Result, UniverseKey::Option],
            "unwrapErr" | "expectErr(_)" | "get()" => &[UniverseKey::Result],
            _ => return None,
        };
        let reference = self.typing_registry.method_semantics.get(method)?;
        let pool = self.typing_registry.get_pool(reference.pool)?;
        let callable = &pool.bundle.callables.get(reference.record.0 as usize)?.callable;
        let StableCallableOwnerRef::Declaration(owner) = &callable.owner else {
            return None;
        };
        (callable.side == StableDispatchSide::Instance
            && callable.selector.as_ref() == selector
            && keys.iter().any(|key| *owner == to_stable_declaration(&universe_declaration(*key))))
        .then_some(reference)
    }

    #[allow(clippy::too_many_arguments)]
    pub(super) fn activate_method_closure(
        &mut self,
        receiver: Value,
        method: Option<ObjRef>,
        closure: ObjRef,
        receiver_index: usize,
        source_range: SourceRange,
        type_environment: crate::typing::RuntimeTypeEnvironmentId,
        conformance_environment: crate::typing::RuntimeConformanceEnvironmentId,
        checked_return: Option<crate::frame::CheckedReturnBoundary>,
    ) -> VmDriveResult<()> {
        let context = receiver.to_context(&self.heap);
        let mut frame = self.new_call_frame(closure, context, 0, receiver_index, Some(source_range));
        frame.extraction_helper = method.and_then(|method| self.checked_extraction_helper(method));
        frame.type_environment = type_environment;
        frame.conformance_environment = conformance_environment;
        frame.checked_return = checked_return;
        Ok(self.push_frame(frame)?)
    }

    /// Native provenance belongs to failures produced by a primitive body.
    /// Structural family rejection happens before dispatch, and a depth error
    /// with guest frames belongs to guest execution rather than its native driver.
    /// Normalizes a value-free native decline at the invocation boundary.
    ///
    /// A decline escaping the native body running at the bilateral candidate
    /// boundary stays a private [`crate::error::PhError::NativeDecline`] for
    /// the candidate invocation site to consume. Any other decline is an
    /// ordinary refusal and becomes `Unsupported::Member` for the executing
    /// native member; no private control value ever escapes to guest code.
    fn normalize_native_decline(&mut self, error: crate::error::PhError, receiver: Value, selector: Symbol, activation_depth: usize) -> crate::error::PhError {
        if !error.is_native_decline() || self.native_candidate_boundary == Some(activation_depth) {
            return error;
        }
        match self.unsupported_member_error(receiver, selector) {
            Ok(raised) => raised.into(),
            Err(failure) => failure,
        }
    }

    fn with_native_error_origin(&self, error: crate::error::PhError, identity: crate::error::NativeFrameIdentity) -> crate::error::PhError {
        match error {
            error @ crate::error::PhError::NativeDecline => error,
            error @ crate::error::PhError::Runtime(RuntimeError::SelectorPatternMismatch(_)) => error,
            error @ crate::error::PhError::Runtime(RuntimeError::DepthExceeded { .. }) if !self.frames.is_empty() => error,
            error => error.with_native_origin(identity),
        }
    }

    /// Compatibility entry point for ordinary exact sends.
    #[allow(unused)]
    pub(super) fn call_method(&mut self, callee: &Value, method: ObjRef, arity: usize, source_range: SourceRange) -> VmDriveResult<()> {
        let selector = self.heap.method(method).signature.selector;
        self.call_method_with_selector(callee, method, arity, selector, None, source_range)
    }

    /// Calls a selected method and reports whether it pushed a bytecode frame.
    /// Native forwarding gateways use this to flatten their target activation.
    #[allow(clippy::too_many_arguments)]
    #[allow(unused)]
    pub(crate) fn dispatch_selected_method_as(
        &mut self,
        callee: &Value,
        method: ObjRef,
        arity: usize,
        selector: Symbol,
        layout: Option<InvocationLayout>,
        source_range: SourceRange,
        caller_authority: (Option<ClassId>, RuntimeAccessOrigin),
    ) -> VmDriveResult<CallOutcome> {
        self.dispatch_selected_method_as_with_environments(
            callee,
            method,
            arity,
            selector,
            layout,
            source_range,
            caller_authority,
            crate::typing::environment::RuntimeTypeEnvironmentId::EMPTY,
            crate::typing::RuntimeConformanceEnvironmentId::EMPTY,
        )
    }

    #[allow(clippy::too_many_arguments)]
    #[allow(unused)]
    pub(crate) fn dispatch_selected_method_as_with_environments(
        &mut self,
        callee: &Value,
        method: ObjRef,
        arity: usize,
        selector: Symbol,
        layout: Option<InvocationLayout>,
        source_range: SourceRange,
        caller_authority: (Option<ClassId>, RuntimeAccessOrigin),
        mut type_environment: crate::typing::environment::RuntimeTypeEnvironmentId,
        mut conformance_environment: crate::typing::RuntimeConformanceEnvironmentId,
    ) -> VmDriveResult<CallOutcome> {
        let binding = super::dispatch_world::WorldMethodBinding::capture(&self.heap, method);
        self.dispatch_world_binding_as_with_environments(
            callee,
            &binding,
            arity,
            selector,
            layout,
            source_range,
            caller_authority,
            type_environment,
            conformance_environment,
        )
    }

    #[allow(clippy::too_many_arguments)]
    pub(crate) fn dispatch_world_binding_as_with_environments(
        &mut self,
        callee: &Value,
        binding: &super::dispatch_world::WorldMethodBinding,
        arity: usize,
        selector: Symbol,
        layout: Option<InvocationLayout>,
        source_range: SourceRange,
        caller_authority: (Option<ClassId>, RuntimeAccessOrigin),
        type_environment: crate::typing::environment::RuntimeTypeEnvironmentId,
        conformance_environment: crate::typing::RuntimeConformanceEnvironmentId,
    ) -> VmDriveResult<CallOutcome> {
        let before = self.frames.len();
        self.call_world_binding_with_selector_as_and_environments(
            callee,
            binding,
            arity,
            selector,
            layout,
            source_range,
            caller_authority,
            type_environment,
            conformance_environment,
        )?;
        if self.frames.len() > before {
            Ok(CallOutcome::EnteredFrame)
        } else {
            Ok(CallOutcome::Returned(self.stack.last().copied().unwrap_or_else(Value::nil)))
        }
    }

    /// Dispatches the already-shaped stack window without entering a nested
    /// interpreter loop. This is the common target path for Function gateways,
    /// `perform`, and Family forwarding.
    #[allow(unused)]
    pub(crate) fn dispatch_shape_at_as(
        &mut self,
        receiver_idx: usize,
        selector: Symbol,
        layout: InvocationLayout,
        source_range: SourceRange,
        caller_authority: (Option<ClassId>, RuntimeAccessOrigin),
        send_site: Option<crate::chunk::ExecutableSendSite>,
    ) -> VmDriveResult<CallOutcome> {
        let capture = self.capture_dispatch_world();
        self.dispatch_shape_at_as_in_world(receiver_idx, selector, layout, source_range, caller_authority, send_site, capture)
    }

    #[allow(clippy::too_many_arguments)]
    pub(crate) fn dispatch_shape_at_as_in_world(
        &mut self,
        receiver_idx: usize,
        selector: Symbol,
        layout: InvocationLayout,
        source_range: SourceRange,
        caller_authority: (Option<ClassId>, RuntimeAccessOrigin),
        send_site: Option<crate::chunk::ExecutableSendSite>,
        capture: DispatchWorldCapture,
    ) -> VmDriveResult<CallOutcome> {
        self.dispatch_shape_at_as_in_world_with_tuple_source(receiver_idx, selector, layout, source_range, caller_authority, send_site, capture, None)
    }

    #[allow(clippy::too_many_arguments)]
    pub(crate) fn dispatch_shape_at_as_in_world_with_tuple_source(
        &mut self,
        receiver_idx: usize,
        selector: Symbol,
        layout: InvocationLayout,
        source_range: SourceRange,
        caller_authority: (Option<ClassId>, RuntimeAccessOrigin),
        send_site: Option<crate::chunk::ExecutableSendSite>,
        capture: DispatchWorldCapture,
        complete_tuple_source: Option<crate::heap::CompleteTupleSource>,
    ) -> VmDriveResult<CallOutcome> {
        layout.validate_window(receiver_idx, self.stack.len())?;
        let receiver = self.stack[receiver_idx];
        let receiver_class = receiver.class(self);
        let before = self.frames.len();
        if let Some(binding) = capture.world().lookup_method(&self.heap, receiver_class, selector) {
            self.call_world_binding_with_selector_as_and_environments_at_site(
                &receiver,
                &binding,
                layout.physical_arity(),
                selector,
                Some(layout.clone()),
                source_range,
                caller_authority,
                crate::typing::environment::RuntimeTypeEnvironmentId::EMPTY,
                crate::typing::RuntimeConformanceEnvironmentId::EMPTY,
                send_site,
                None,
            )?;
        } else {
            let (name, _, kind) = decode_selector(self.resolve_symbol(selector));
            let rest = if matches!(kind, SignatureKind::Method(_)) {
                let base = self.interner.intern(&name);
                capture.world().lookup_rest_method(&self.heap, receiver_class, base).filter(|binding| {
                    crate::method::InvocationLayout::validate_signature_shape(
                        &self.heap.method(binding.head()).signature,
                        layout.structural_positionals(),
                        layout.labels(),
                        false,
                    )
                    .is_ok()
                })
            } else {
                None
            };
            if let Some(binding) = rest {
                self.activate_rest_world_binding_as_with_environment_and_source(
                    &receiver,
                    &binding,
                    receiver_idx,
                    layout.structural_positionals(),
                    layout.labels(),
                    selector,
                    source_range,
                    caller_authority,
                    crate::typing::RuntimeTypeEnvironmentId::EMPTY,
                    crate::typing::RuntimeConformanceEnvironmentId::EMPTY,
                    send_site,
                    complete_tuple_source,
                )?;
            } else {
                self.forward_does_not_understand_with_site_in_world(receiver_idx, selector, source_range, caller_authority, send_site, &capture)?;
            }
        }
        if self.frames.len() > before {
            Ok(CallOutcome::EnteredFrame)
        } else {
            Ok(CallOutcome::Returned(self.stack.last().copied().unwrap_or_else(Value::nil)))
        }
    }
    /// Dispatches one selector-shaped window through the shared runtime ABI.
    ///
    /// Subscript calls on Family and AssociatedFamily receivers are intercepted
    /// here so static invokes and dynamic packs observe the same setter lane.
    /// Ordinary receivers continue through exact lookup, rest lookup, and DNU
    /// using the supplied layout unchanged.
    pub(crate) fn dispatch_selector_window_as(
        &mut self,
        receiver_idx: usize,
        selector: Symbol,
        layout: InvocationLayout,
        source_range: SourceRange,
        caller_authority: (Option<ClassId>, RuntimeAccessOrigin),
    ) -> VmDriveResult<CallOutcome> {
        self.dispatch_selector_window_as_at_site(receiver_idx, selector, layout, source_range, caller_authority, None)
    }

    pub(crate) fn dispatch_selector_window_as_at_site(
        &mut self,
        receiver_idx: usize,
        selector: Symbol,
        layout: InvocationLayout,
        source_range: SourceRange,
        caller_authority: (Option<ClassId>, RuntimeAccessOrigin),
        send_site: Option<crate::chunk::ExecutableSendSite>,
    ) -> VmDriveResult<CallOutcome> {
        layout.validate_window(receiver_idx, self.stack.len())?;
        let capture = self.capture_dispatch_world();
        self.dispatch_selector_window_as_at_site_in_world(receiver_idx, selector, layout, source_range, caller_authority, send_site, capture)
    }

    #[allow(clippy::too_many_arguments)]
    pub(crate) fn dispatch_selector_window_as_at_site_in_world(
        &mut self,
        receiver_idx: usize,
        selector: Symbol,
        layout: InvocationLayout,
        source_range: SourceRange,
        caller_authority: (Option<ClassId>, RuntimeAccessOrigin),
        send_site: Option<crate::chunk::ExecutableSendSite>,
        capture: DispatchWorldCapture,
    ) -> VmDriveResult<CallOutcome> {
        layout.validate_window(receiver_idx, self.stack.len())?;
        let receiver = self.stack[receiver_idx];
        let (_, _, kind) = decode_selector(self.resolve_symbol(selector));
        if matches!(kind, SignatureKind::SubscriptGet(_) | SignatureKind::SubscriptSet(_))
            && receiver
                .as_obj()
                .is_some_and(|id| matches!(self.heap.get(id), Object::Family(_) | Object::AssociatedFamily(_)))
        {
            let invocation = if matches!(kind, SignatureKind::SubscriptSet(_)) {
                FamilyInvocationKind::SubscriptSet
            } else {
                FamilyInvocationKind::SubscriptGet
            };
            let view = ArgumentView::from_layout(receiver_idx, layout, caller_authority.0, caller_authority.1);
            return self.activate_family_with_kind_and_recipe_in_world(view, invocation, source_range, None, send_site, &capture);
        }
        self.dispatch_shape_at_as_in_world(receiver_idx, selector, layout, source_range, caller_authority, send_site, capture)
    }

    /// Derives the exact physical invocation lanes from an encoded selector.
    pub(crate) fn invocation_layout_for_selector(&mut self, selector: Symbol, physical_arity: usize) -> Result<InvocationLayout, RuntimeError> {
        let (_, slots, kind) = decode_selector(self.resolve_symbol(selector));
        let structural_positionals = slots.iter().filter(|slot| slot.is_none()).count();
        let labels = slots
            .iter()
            .filter_map(|slot| slot.as_ref())
            .map(|label| self.interner.intern(label))
            .collect::<Vec<_>>()
            .into_boxed_slice();
        let layout = if matches!(kind, SignatureKind::Setter | SignatureKind::SubscriptSet(_)) {
            InvocationLayout::setter(structural_positionals, labels)
        } else {
            InvocationLayout::ordinary(structural_positionals, labels)
        };
        if layout.physical_arity() != physical_arity {
            return Err(RuntimeError::Arity {
                signature: "send_dynamic",
                expected: layout.physical_arity(),
                found: physical_arity,
            });
        }
        Ok(layout)
    }

    /// Binds an UnboundFamily without re-acquiring authority. Pattern
    /// publication leases are anchored to the concrete receiver class here;
    /// the viewer/access provenance remains the one captured at acquisition.
    pub(crate) fn bind_unbound_family_value(&mut self, id: ObjRef, bound_receiver: Value) -> Value {
        crate::vm_counter!(self, callable.unbound_family_bind);
        let unbound = self.heap.unbound_family(id).clone();
        let pattern_authority = unbound.pattern_authority.map(|authority| {
            let target_class = self.unwrap_existential(bound_receiver).class(self);
            let lease = std::sync::Arc::new(crate::heap::PatternFamilyPublicationLease {
                target_class,
                pattern: authority.pattern,
                members: authority.members,
                trait_dispatch: authority.trait_dispatch,
                restricted_scope: None,
            });
            self.family_publication_leases.retain(|lease| lease.strong_count() != 0);
            self.family_publication_leases.push(std::sync::Arc::downgrade(&lease));
            crate::heap::PatternFamilyAuthority {
                lease,
                access: authority.access,
                origin: authority.origin,
            }
        });
        let family = self.heap.alloc(Object::Family(Box::new(crate::heap::FamilyObject {
            restricted_scope: None,
            receiver: bound_receiver,
            spec: unbound.spec,
            exact_authority: unbound.exact_authority,
            pattern_authority,
            conditional: unbound.conditional,
            trait_dispatch: unbound.trait_dispatch,
        })));
        Value::obj(family)
    }

    /// Contextual callable conversion of an UnboundFamily uses the first
    /// ordinary positional as the receiver, then forwards the remaining lanes
    /// through the ordinary live Family activation kernel. The object itself
    /// remains an UnboundFamily; this transient bound Family is only an
    /// execution adapter for the statically proven conversion.
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn activate_unbound_family_callable_in_world(
        &mut self,
        id: ObjRef,
        view: ArgumentView,
        source_range: SourceRange,
        call_environment: Option<&crate::typing::RuntimeCallEnvironmentRecipe>,
        send_site: Option<crate::chunk::ExecutableSendSite>,
        capture: &DispatchWorldCapture,
    ) -> VmDriveResult<CallOutcome> {
        view.layout().validate_window(view.receiver_index(), self.stack.len())?;
        let unbound = self.heap.unbound_family(id).clone();
        if !unbound.callable {
            return Err(RuntimeError::NotAllowed("UnboundFamily was not acquired through contextual callable conversion".into()).into());
        }
        let crate::heap::FamilySpec::Exact(selector) = unbound.spec else {
            return Err(RuntimeError::NotAllowed("pattern UnboundFamily has no contextual single-selector callable conversion".into()).into());
        };
        let (_base, slots, kind) = decode_selector(self.resolve_symbol(selector));
        let invocation = match kind {
            SignatureKind::Getter => FamilyInvocationKind::Getter,
            SignatureKind::Setter => FamilyInvocationKind::Setter,
            SignatureKind::Method(_) => FamilyInvocationKind::Method,
            SignatureKind::SubscriptGet(_) => FamilyInvocationKind::SubscriptGet,
            SignatureKind::SubscriptSet(_) => FamilyInvocationKind::SubscriptSet,
        };
        let structural_positionals = slots.iter().filter(|slot| slot.is_none()).count();
        let expected_labels = slots
            .iter()
            .filter_map(|slot| slot.as_ref())
            .map(|label| self.interner.intern(label))
            .collect::<Vec<_>>();
        let has_setter = matches!(kind, SignatureKind::Setter | SignatureKind::SubscriptSet(_));
        let expected_positionals = 1 + structural_positionals + usize::from(has_setter);
        if view.positional_count() != expected_positionals || view.labels() != expected_labels.as_slice() {
            return Err(RuntimeError::Arity {
                signature: "contextual UnboundFamily call",
                expected: expected_positionals + expected_labels.len(),
                found: view.positional_count() + view.labeled_count(),
            }
            .into());
        }
        let bound_receiver = view
            .positional(self, 0)
            .ok_or_else(|| RuntimeError::Internal("contextual UnboundFamily call is missing its receiver argument".into()))?;
        let positional_values = (0..structural_positionals)
            .map(|index| {
                view.positional(self, index + 1)
                    .ok_or_else(|| RuntimeError::Internal("contextual UnboundFamily call is missing a positional lane".into()))
            })
            .collect::<Result<Vec<_>, _>>()?;
        let labeled_values = (0..expected_labels.len())
            .map(|index| {
                view.labeled_value(self, index)
                    .ok_or_else(|| RuntimeError::Internal("contextual UnboundFamily call is missing a labeled lane".into()))
            })
            .collect::<Result<Vec<_>, _>>()?;
        let setter_value = if has_setter {
            Some(
                view.positional(self, structural_positionals + 1)
                    .ok_or_else(|| RuntimeError::Internal("contextual UnboundFamily setter call is missing its assigned value".into()))?,
            )
        } else {
            None
        };
        let authority = view.caller_authority();
        let receiver_index = view.receiver_index();
        let bound_family = self.bind_unbound_family_value(id, bound_receiver);
        self.stack.truncate(receiver_index);
        self.stack.push(bound_family);
        self.stack.extend_from_slice(&positional_values);
        self.stack.extend_from_slice(&labeled_values);
        if let Some(value) = setter_value {
            self.stack.push(value);
        }
        let layout = if has_setter {
            InvocationLayout::setter(structural_positionals, expected_labels.into_boxed_slice())
        } else {
            InvocationLayout::ordinary(structural_positionals, expected_labels.into_boxed_slice())
        };
        let bound_view = ArgumentView::from_layout(receiver_index, layout, authority.0, authority.1);
        self.activate_family_with_kind_and_recipe_in_world(bound_view, invocation, source_range, call_environment, send_site, capture)
    }

    /// Activates the concrete representation behind the sealed Function
    /// hierarchy. The current stack window is reused in place; no message or
    /// argument vector is created for ordinary calls.
    pub(crate) fn activate_function(&mut self, receiver: Value, view: ArgumentView, source_range: SourceRange) -> VmDriveResult<CallOutcome> {
        let Some(id) = receiver.as_obj() else {
            return Err(RuntimeError::Type {
                expected: "Function",
                found: receiver.type_name(),
            }
            .into());
        };
        if matches!(self.heap.get(id), Object::UnboundFamily(_)) {
            let capture = self.capture_dispatch_world();
            return self.activate_unbound_family_callable_in_world(id, view, source_range, None, None, &capture);
        }
        match self.heap.get(id) {
            Object::Block(block) => self.activate_closure_call(
                receiver,
                block.closure,
                Some(block.home_frame_token),
                block.type_environment,
                block.conformance_environment,
                view,
                source_range,
            ),
            Object::Closure(_) => self.activate_closure_call(
                receiver,
                id,
                None,
                crate::typing::environment::RuntimeTypeEnvironmentId::EMPTY,
                crate::typing::RuntimeConformanceEnvironmentId::EMPTY,
                view,
                source_range,
            ),
            Object::BoundMethod(bound) => {
                let bound = (**bound).clone();
                self.activate_bound_method(bound, view, source_range)
            }
            Object::Family(_) | Object::AssociatedFamily(_) => self.activate_family_with_kind(view, FamilyInvocationKind::Method, source_range),
            Object::BoundMethodFamily(bound) => self.activate_bound_method_family(*bound, view, source_range),
            _ => Err(RuntimeError::Type {
                expected: "Function",
                found: receiver.type_name(),
            }
            .into()),
        }
    }

    fn activate_closure_call(
        &mut self,
        receiver: Value,
        closure_id: ObjRef,
        home_frame_token: Option<crate::frame::FrameToken>,
        type_environment: crate::typing::environment::RuntimeTypeEnvironmentId,
        conformance_environment: crate::typing::RuntimeConformanceEnvironmentId,
        view: ArgumentView,
        source_range: SourceRange,
    ) -> VmDriveResult<CallOutcome> {
        let shape = self.heap.closure(closure_id).callable.parameter_shape.clone();
        if shape.fixed_labels.is_empty() && view.labeled_count() != 0 {
            return Err(RuntimeError::Arity {
                signature: "call",
                expected: view.positional_count(),
                found: view.positional_count() + view.labeled_count(),
            }
            .into());
        }
        let positional_count = view.positional_count();
        if !shape.fixed_labels.is_empty() {
            let arguments = crate::parameters::ArgumentShape {
                positional_count,
                labels: view.labels().to_vec(),
            };
            if !shape.accepts(&arguments) {
                return Err(RuntimeError::Arity {
                    signature: "call",
                    expected: shape.fixed_positionals + shape.fixed_labels.len(),
                    found: positional_count + view.labeled_count(),
                }
                .into());
            }
        }
        if positional_count < shape.fixed_positionals || (shape.rest.is_none() && positional_count != shape.fixed_positionals) {
            return Err(RuntimeError::Arity {
                signature: "call",
                expected: shape.fixed_positionals,
                found: positional_count,
            }
            .into());
        }
        let receiver_idx = view.receiver_index();
        if !shape.fixed_labels.is_empty() {
            // Generated labeled thunks use local-slot declaration order, so
            // copy the validated label lane into the closure's argument slots
            // before discarding the caller's physical invocation window.
            let labeled_values = (0..shape.fixed_labels.len())
                .map(|index| view.labeled_value(self, index))
                .collect::<Option<Vec<_>>>()
                .ok_or_else(|| RuntimeError::Internal("validated labeled closure arguments are missing from the stack window".into()))?;
            self.stack.truncate(receiver_idx + 1);
            self.stack.extend(labeled_values);
        } else if shape.rest.is_some() {
            let residual = (shape.fixed_positionals..positional_count)
                .filter_map(|index| view.positional(self, index))
                .collect::<Vec<_>>();
            let capture = self.capture_positional_rest_pack_owned(residual)?;
            self.stack.truncate(receiver_idx + 1 + shape.fixed_positionals);
            self.stack.push(capture);
        } else {
            self.stack.truncate(receiver_idx + 1 + shape.fixed_positionals);
        }
        let context = crate::frame::CallContext::Instance {
            instance: receiver.as_obj().expect("Function representations are heap values"),
        };
        let mut frame = self.new_call_frame(closure_id, context, 0, receiver_idx, Some(source_range));
        frame.home_frame_token = home_frame_token;
        frame.foreign_receiver_guard = self.heap.closure(closure_id).foreign_receiver_guard;
        frame.type_environment = type_environment;
        frame.conformance_environment = conformance_environment;
        self.push_frame(frame)?;
        Ok(CallOutcome::EnteredFrame)
    }

    pub(crate) fn validate_captured_method_shape(&mut self, method: ObjRef, layout: &InvocationLayout) -> PhResult<Symbol> {
        let method_selector = self.heap.method(method).signature.selector;
        let method_signature = self.heap.method(method).signature.clone();
        let selector_text = self.resolve_symbol(method_selector).to_owned();
        let (base, expected_slots, _) = decode_selector(&selector_text);
        let signature_kind = self.heap.method(method).signature.kind;
        let (expected_positional, expected_labels, expected_setter) = match signature_kind {
            SignatureKind::Getter => (0, Vec::new(), false),
            SignatureKind::Setter => (0, Vec::new(), true),
            SignatureKind::SubscriptGet(_) => (
                expected_slots.iter().filter(|slot| slot.is_none()).count(),
                expected_slots
                    .iter()
                    .filter_map(|slot| slot.as_ref())
                    .map(|label| self.interner.intern(label))
                    .collect(),
                false,
            ),
            SignatureKind::SubscriptSet(_) => (
                expected_slots.iter().filter(|slot| slot.is_none()).count(),
                expected_slots
                    .iter()
                    .filter_map(|slot| slot.as_ref())
                    .map(|label| self.interner.intern(label))
                    .collect(),
                true,
            ),
            SignatureKind::Method(_) => (
                expected_slots.iter().filter(|slot| slot.is_none()).count(),
                expected_slots
                    .iter()
                    .filter_map(|slot| slot.as_ref())
                    .map(|label| self.interner.intern(label))
                    .collect(),
                false,
            ),
        };
        let rest_layout = self.heap.method(method).signature.rest.clone();
        if rest_layout.is_some() {
            // Rest-family matching has its own fixed-prefix validation.
            layout.validate_for_signature(&method_signature)?;
            let mut slots = Vec::with_capacity(layout.structural_positionals() + layout.labeled_count());
            slots.extend(std::iter::repeat_n(None, layout.structural_positionals()));
            slots.extend(layout.labels().iter().map(|label| Some(self.resolve_symbol(*label).to_owned())));
            let selector = self.get_or_intern(&crate::method::encode_selector(
                &base,
                &slots,
                SignatureKind::Method(u8::try_from(layout.structural_positionals() + layout.labeled_count()).map_err(|_| {
                    RuntimeError::SendArityExceedsLimit {
                        found: layout.structural_positionals() + layout.labeled_count(),
                        limit: u8::MAX as usize,
                    }
                })?),
            ));
            return Ok(selector);
        }

        if expected_positional != layout.structural_positionals()
            || expected_labels.as_slice() != layout.labels()
            || expected_setter != layout.has_setter_value()
        {
            return Err(RuntimeError::Arity {
                signature: "call",
                expected: expected_positional + usize::from(expected_setter),
                found: layout.physical_arity(),
            }
            .into());
        }
        // An ordinary argument lane mismatch is a user-visible arity error,
        // not an internal signature corruption. Validate the fixed signature
        // only after determining that the caller's lanes match its selector.
        layout.validate_for_signature(&method_signature)?;
        Ok(method_selector)
    }

    pub(crate) fn activate_captured_method_as(
        &mut self,
        receiver: Value,
        method: ObjRef,
        view: ArgumentView,
        source_range: SourceRange,
    ) -> VmDriveResult<CallOutcome> {
        self.activate_captured_method_as_with_environment(
            receiver,
            method,
            view,
            source_range,
            crate::typing::environment::RuntimeTypeEnvironmentId::EMPTY,
            crate::typing::RuntimeConformanceEnvironmentId::EMPTY,
        )
    }

    pub(crate) fn activate_captured_method_as_with_environment(
        &mut self,
        receiver: Value,
        method: ObjRef,
        view: ArgumentView,
        source_range: SourceRange,
        type_environment: crate::typing::environment::RuntimeTypeEnvironmentId,
        conformance_environment: crate::typing::RuntimeConformanceEnvironmentId,
    ) -> VmDriveResult<CallOutcome> {
        let binding = super::dispatch_world::WorldMethodBinding::capture(&self.heap, method);
        self.activate_captured_binding_as_with_environment(receiver, &binding, view, source_range, type_environment, conformance_environment)
    }

    pub(crate) fn activate_captured_binding_as_with_environment(
        &mut self,
        receiver: Value,
        binding: &super::dispatch_world::WorldMethodBinding,
        view: ArgumentView,
        source_range: SourceRange,
        type_environment: crate::typing::environment::RuntimeTypeEnvironmentId,
        conformance_environment: crate::typing::RuntimeConformanceEnvironmentId,
    ) -> VmDriveResult<CallOutcome> {
        let method = binding.head();
        view.layout().validate_window(view.receiver_index(), self.stack.len())?;
        self.authorize_method_access_as(method, view.caller_authority().0, view.caller_authority().1)?;
        let method_selector = self.heap.method(method).signature.selector;
        let actual_selector = self.validate_captured_method_shape(method, view.layout())?;
        let receiver_idx = view.receiver_index();
        self.stack[receiver_idx] = receiver;
        let total = view.physical_arity();
        let before = self.frames.len();
        let outcome = if self.heap.method(method).signature.rest.is_some() {
            self.activate_rest_world_binding_as_with_environment_at_site(
                &receiver,
                binding,
                receiver_idx,
                view.positional_count(),
                view.labels(),
                actual_selector,
                source_range,
                view.caller_authority(),
                type_environment,
                conformance_environment,
                None,
            )?;
            if self.frames.len() > before {
                CallOutcome::EnteredFrame
            } else {
                CallOutcome::Returned(self.stack.last().copied().unwrap_or_else(Value::nil))
            }
        } else {
            self.dispatch_world_binding_as_with_environments(
                &receiver,
                binding,
                total,
                actual_selector,
                Some(view.layout().clone()),
                source_range,
                view.caller_authority(),
                type_environment,
                conformance_environment,
            )?
        };

        if self.frames.len() > before
            && matches!(self.heap.method(method).kind, MethodKind::Closure(_))
            && !self.method_receiver_nominally_compatible(method, receiver)
            && let Some(layout_owner) = self.heap.method(method).holder
            && let Some(frame) = self.frames.last_mut()
        {
            frame.foreign_receiver_guard = Some(crate::frame::ForeignReceiverGuard {
                layout_owner,
                selector: method_selector,
            });
        }
        Ok(outcome)
    }

    fn activate_bound_method(&mut self, bound: crate::heap::BoundMethodObject, view: ArgumentView, source_range: SourceRange) -> VmDriveResult<CallOutcome> {
        crate::vm_counter!(self, callable.bound_method_activation);
        let binding = bound.world_binding();
        self.activate_captured_binding_as_with_environment(
            bound.receiver,
            &binding,
            view,
            source_range,
            crate::typing::environment::RuntimeTypeEnvironmentId::EMPTY,
            bound.conformance_environment,
        )
    }

    /// Dispatches a semantically selected conditional member captured by a
    /// bound family. The semantic layer has already proved applicability and
    /// supplied the fallback method; runtime only preserves ordinary subclass
    /// override behavior for the captured receiver.
    fn dispatch_conditional_family_entry(
        &mut self,
        receiver_idx: usize,
        receiver: Value,
        entry: &crate::heap::ConditionalFamilyDispatchEntry,
        view: ArgumentView,
        source_range: SourceRange,
        call_environment: Option<&crate::typing::RuntimeCallEnvironmentRecipe>,
        capture: &DispatchWorldCapture,
    ) -> VmDriveResult<CallOutcome> {
        self.stack[receiver_idx] = receiver;
        let actual_class = receiver.class(self);
        let override_binding = capture
            .world()
            .lookup_method_with_definer(&self.heap, actual_class, entry.selector)
            .filter(|(_, defining)| is_strict_subclass(&self.heap, *defining, entry.declaring_class))
            .map(|(binding, _)| binding);

        if let Some(binding) = override_binding {
            let before = self.frames.len();
            let method = match self.resolve_world_binding_method_with_layout(&binding, view.physical_arity(), view.caller_authority(), Some(view.layout()))? {
                WorldBindingResolution::Selected(method) => method,
                WorldBindingResolution::Consumed => {
                    return if self.frames.len() > before {
                        Ok(CallOutcome::EnteredFrame)
                    } else {
                        Ok(CallOutcome::Returned(self.stack.last().copied().unwrap_or_else(Value::nil)))
                    };
                }
            };
            return if let Some(recipe) = call_environment {
                self.activate_specialized_family_method(receiver, method, view, source_range, recipe, capture)
            } else {
                self.activate_captured_method_as(receiver, method, view, source_range)
            };
        }

        if let Some(recipe) = call_environment {
            return self.activate_specialized_family_method(receiver, entry.fallback_method, view, source_range, recipe, capture);
        }
        self.activate_captured_method_as_with_environment(
            receiver,
            entry.fallback_method,
            view,
            source_range,
            entry.type_environment,
            entry.conformance_environment,
        )
    }

    fn selectors_for_bound_method_family(&mut self, pattern_id: ObjRef, view: ArgumentView) -> PhResult<Vec<(Symbol, InvocationLayout)>> {
        let pattern = match self.heap.get(pattern_id) {
            Object::SelectorPattern(pattern) => pattern.pattern.clone(),
            _ => return Err(RuntimeError::Internal("MethodFamily pattern handle is not a selector pattern".into()).into()),
        };
        let labels = view.labels().to_vec();
        let mut candidates = Vec::new();
        match (&pattern.base, &pattern.kind) {
            (telos_common::selector::SelectorBasePattern::Named(base), SelectorKindPattern::AnyNamed) => {
                if view.has_setter_value() {
                    if view.positional_count() == 0 && labels.is_empty() {
                        let selector = self.get_or_intern(&crate::method::make_signature(base, SignatureKind::Setter));
                        let structural = telos_common::selector::Selector::decode(self.resolve_symbol(selector));
                        if pattern.matches(&structural) {
                            candidates.push((selector, InvocationLayout::setter(0, Box::default())));
                        }
                    }
                } else {
                    let mut slots = Vec::with_capacity(view.positional_count() + labels.len());
                    slots.extend(std::iter::repeat_n(None, view.positional_count()));
                    slots.extend(labels.iter().map(|label| Some(self.resolve_symbol(*label).to_owned())));
                    let arity = u8::try_from(slots.len()).map_err(|_| RuntimeError::SendArityExceedsLimit {
                        found: slots.len(),
                        limit: u8::MAX as usize,
                    })?;
                    let method_selector = self.get_or_intern(&crate::method::encode_selector(base, &slots, SignatureKind::Method(arity)));
                    let method_structural = telos_common::selector::Selector::decode(self.resolve_symbol(method_selector));
                    if pattern.matches(&method_structural) {
                        candidates.push((method_selector, view.layout().clone()));
                    }
                }
                if !view.has_setter_value() && view.positional_count() == 0 && labels.is_empty() {
                    let selector = self.get_or_intern(&crate::method::make_signature(base, SignatureKind::Getter));
                    let structural = telos_common::selector::Selector::decode(self.resolve_symbol(selector));
                    if pattern.matches(&structural) {
                        candidates.push((selector, InvocationLayout::ordinary(0, Box::default())));
                    }
                }
            }
            (telos_common::selector::SelectorBasePattern::Named(base), SelectorKindPattern::Exact(SelectorKind::Method)) => {
                if view.has_setter_value() {
                    return Err(RuntimeError::Arity {
                        signature: "call",
                        expected: view.positional_count() + labels.len(),
                        found: view.physical_arity(),
                    }
                    .into());
                }
                let mut slots = Vec::with_capacity(view.positional_count() + labels.len());
                slots.extend(std::iter::repeat_n(None, view.positional_count()));
                slots.extend(labels.iter().map(|label| Some(self.resolve_symbol(*label).to_owned())));
                let arity = u8::try_from(slots.len()).map_err(|_| RuntimeError::SendArityExceedsLimit {
                    found: slots.len(),
                    limit: u8::MAX as usize,
                })?;
                let selector = self.get_or_intern(&crate::method::encode_selector(base, &slots, SignatureKind::Method(arity)));
                let structural = telos_common::selector::Selector::decode(self.resolve_symbol(selector));
                if pattern.matches(&structural) {
                    candidates.push((selector, view.layout().clone()));
                }
            }
            (telos_common::selector::SelectorBasePattern::Named(base), SelectorKindPattern::Exact(SelectorKind::Getter)) => {
                if view.has_setter_value() || view.positional_count() != 0 || !labels.is_empty() {
                    return Err(RuntimeError::Arity {
                        signature: "call",
                        expected: 0,
                        found: view.physical_arity(),
                    }
                    .into());
                }
                let selector = self.get_or_intern(&crate::method::make_signature(base, SignatureKind::Getter));
                let structural = telos_common::selector::Selector::decode(self.resolve_symbol(selector));
                if pattern.matches(&structural) {
                    candidates.push((selector, InvocationLayout::ordinary(0, Box::default())));
                }
            }
            (telos_common::selector::SelectorBasePattern::Named(base), SelectorKindPattern::Exact(SelectorKind::Setter)) => {
                if !view.has_setter_value() || view.positional_count() != 0 || !labels.is_empty() {
                    return Err(RuntimeError::Arity {
                        signature: "call",
                        expected: 1,
                        found: view.physical_arity(),
                    }
                    .into());
                }
                let selector = self.get_or_intern(&crate::method::make_signature(base, SignatureKind::Setter));
                let structural = telos_common::selector::Selector::decode(self.resolve_symbol(selector));
                if pattern.matches(&structural) {
                    candidates.push((selector, InvocationLayout::setter(0, Box::default())));
                }
            }
            (telos_common::selector::SelectorBasePattern::Subscript, SelectorKindPattern::Exact(SelectorKind::SubscriptGet | SelectorKind::SubscriptSet)) => {
                let is_setter = matches!(&pattern.kind, SelectorKindPattern::Exact(SelectorKind::SubscriptSet));
                if view.has_setter_value() != is_setter {
                    return Err(RuntimeError::Arity {
                        signature: "call",
                        expected: view.positional_count() + labels.len() + usize::from(is_setter),
                        found: view.physical_arity(),
                    }
                    .into());
                }
                let slot_positionals = view.positional_count();
                let mut slots = Vec::with_capacity(slot_positionals + labels.len());
                slots.extend(std::iter::repeat_n(None, slot_positionals));
                slots.extend(labels.iter().map(|label| Some(self.resolve_symbol(*label).to_owned())));
                let arity = u8::try_from(slots.len()).map_err(|_| RuntimeError::SendArityExceedsLimit {
                    found: slots.len(),
                    limit: u8::MAX as usize,
                })?;
                let kind = if is_setter {
                    SignatureKind::SubscriptSet(arity)
                } else {
                    SignatureKind::SubscriptGet(arity)
                };
                let selector = self.get_or_intern(&crate::method::encode_selector("[]", &slots, kind));
                let structural = telos_common::selector::Selector::decode(self.resolve_symbol(selector));
                if pattern.matches(&structural) {
                    candidates.push((selector, view.layout().clone()));
                }
            }
            _ => {
                return Err(RuntimeError::Message("captured MethodFamily selector pattern has incompatible base and kind".into()).into());
            }
        }
        if candidates.is_empty() {
            return Err(RuntimeError::Message("captured MethodFamily does not accept this call shape".into()).into());
        }
        Ok(candidates)
    }

    fn activate_bound_method_family(
        &mut self,
        bound: crate::heap::BoundMethodFamilyObject,
        view: ArgumentView,
        source_range: SourceRange,
    ) -> VmDriveResult<CallOutcome> {
        crate::vm_counter!(self, callable.method_family_activation);
        let family = self.heap.method_family(bound.family).clone();
        for (selector, layout) in self.selectors_for_bound_method_family(family.pattern, view.clone())? {
            let binding = family.exact_methods.get(&selector).cloned().or_else(|| {
                family
                    .rest_candidates
                    .iter()
                    .find(|binding| {
                        crate::method::InvocationLayout::validate_signature_shape(
                            &self.heap.method(binding.head()).signature,
                            layout.structural_positionals(),
                            layout.labels(),
                            layout.has_setter_value(),
                        )
                        .is_ok()
                            && self.method_rest_admits_selector(binding.head(), selector)
                    })
                    .cloned()
            });
            let Some(binding) = binding else {
                continue;
            };
            let shaped = view.with_layout(layout);
            let frames_before = self.frames.len();
            let method =
                match self.resolve_world_binding_method_with_layout(&binding, shaped.physical_arity(), shaped.caller_authority(), Some(shaped.layout()))? {
                    WorldBindingResolution::Selected(method) => method,
                    WorldBindingResolution::Consumed => {
                        return if self.frames.len() > frames_before {
                            Ok(CallOutcome::EnteredFrame)
                        } else {
                            Ok(CallOutcome::Returned(self.stack.last().copied().unwrap_or_else(Value::nil)))
                        };
                    }
                };
            return self.activate_captured_method_as(bound.receiver, method, shaped, source_range);
        }
        Err(RuntimeError::Message("captured MethodFamily has no method for this call shape".into()).into())
    }

    fn method_rest_admits_selector(&self, method: ObjRef, selector: Symbol) -> bool {
        let Some(effective) = self.heap.method(method).proxy_stub.as_ref().and_then(|spec| spec.effective_domains()) else {
            return true;
        };
        let Ok(exact) = telos_common::selector::Selector::try_decode_exact(self.resolve_symbol(selector)) else {
            return false;
        };
        effective.iter().any(|domain| domain.contains(&exact))
    }

    pub(crate) fn lookup_class_family_binding(
        &mut self,
        receiver_class: ClassId,
        selector: Symbol,
        capture: &DispatchWorldCapture,
    ) -> Option<super::dispatch_world::WorldMethodBinding> {
        if let Some(binding) = capture.world().lookup_method(&self.heap, receiver_class, selector) {
            return Some(binding);
        }
        let (base, slots, kind) = decode_selector(self.resolve_symbol(selector));
        if !matches!(kind, SignatureKind::Method(_)) {
            return None;
        }
        let labels = slots
            .iter()
            .filter_map(|slot| slot.as_ref())
            .map(|label| self.interner.intern(label))
            .collect::<Vec<_>>();
        let positionals = slots.iter().filter(|slot| slot.is_none()).count();
        let base = self.interner.intern(&base);
        capture.world().lookup_rest_method(&self.heap, receiver_class, base).filter(|binding| {
            InvocationLayout::validate_signature_shape(&self.heap.method(binding.head()).signature, positionals, &labels, false).is_ok()
                && self.method_rest_admits_selector(binding.head(), selector)
        })
    }

    /// Resolve exactly one live selector (including compatible method rest).
    /// No fallback to doesNotUnderstand is permitted for a capability grant.
    pub(crate) fn lookup_exact_family_binding(
        &mut self,
        receiver: Value,
        selector: Symbol,
        capture: &DispatchWorldCapture,
    ) -> Option<super::dispatch_world::WorldMethodBinding> {
        crate::vm_counter!(self, callable.exact_family_method_lookup);
        let receiver_class = receiver.class(self);
        self.lookup_class_family_binding(receiver_class, selector, capture)
    }

    /// Finds an ordinary subclass override of a semantically selected
    /// conditional Family member. Applicability is never searched again: the
    /// retained conditional entry remains the fallback authority. For a
    /// concrete selector admitted through a symbolic rest declaration, exact
    /// overrides take precedence over compatible rest overrides just as they
    /// do for an ordinary send.
    fn lookup_conditional_family_override(
        &mut self,
        receiver: Value,
        selector: Symbol,
        entry: &crate::heap::ConditionalFamilyDispatchEntry,
        capture: &DispatchWorldCapture,
    ) -> Option<super::dispatch_world::WorldMethodBinding> {
        let receiver_class = receiver.class(self);
        if let Some((binding, defining)) = capture.world().lookup_method_with_definer(&self.heap, receiver_class, selector)
            && is_strict_subclass(&self.heap, defining, entry.declaring_class)
        {
            return Some(binding);
        }

        let (base, slots, kind) = decode_selector(self.resolve_symbol(selector));
        if !matches!(kind, SignatureKind::Method(_)) {
            return None;
        }
        let labels = slots
            .iter()
            .filter_map(|slot| slot.as_ref())
            .map(|label| self.interner.intern(label))
            .collect::<Vec<_>>();
        let positionals = slots.iter().filter(|slot| slot.is_none()).count();
        let base = self.interner.intern(&base);
        capture
            .world()
            .lookup_rest_method_with_definer(&self.heap, receiver_class, base)
            .filter(|(binding, defining)| {
                is_strict_subclass(&self.heap, *defining, entry.declaring_class)
                    && InvocationLayout::validate_signature_shape(&self.heap.method(binding.head()).signature, positionals, &labels, false).is_ok()
                    && self.method_rest_admits_selector(binding.head(), selector)
            })
            .map(|(binding, _)| binding)
    }

    /// A selector-only exact reference has a closed authority domain. Validate
    /// the effective target under the acquisition frame, without freezing it.
    pub(crate) fn acquire_exact_family_authority(
        &mut self,
        receiver: Value,
        spec: crate::heap::FamilySpec,
        conditional: &[crate::heap::ConditionalFamilyDispatchEntry],
        capture: &DispatchWorldCapture,
    ) -> PhResult<Option<crate::heap::ExactFamilyAuthority>> {
        let crate::heap::FamilySpec::Exact(selector) = spec else {
            return Ok(None);
        };
        let (access, origin) = self.current_caller_authority();
        let target = if let Some(entry) = conditional.iter().find(|entry| entry.selector == selector) {
            capture
                .world()
                .lookup_method_with_definer(&self.heap, receiver.class(self), selector)
                .filter(|(_, defining)| is_strict_subclass(&self.heap, *defining, entry.declaring_class))
                .map(|(binding, _)| binding.head())
                .unwrap_or(entry.fallback_method)
        } else {
            self.lookup_exact_family_binding(receiver, selector, capture)
                .map(|binding| binding.head())
                .ok_or_else(|| RuntimeError::NotAllowed(format!("cannot acquire exact Family for missing selector `{}`", self.resolve_symbol(selector))))?
        };
        self.authorize_method_access_as(target, access, origin)?;
        Ok(Some(crate::heap::ExactFamilyAuthority { selector, access, origin }))
    }

    /// Authorize the semantic inventory, not the receiver's runtime name index.
    /// A symbolic rest domain is checked against its declared fixed lanes.
    pub(crate) fn acquire_pattern_family_authority(
        &mut self,
        receiver: Value,
        spec: crate::heap::FamilySpec,
        members: std::sync::Arc<[crate::modules::semantic_lowering::ExecutableAcquiredFamilyMember]>,
        conditional: &[crate::heap::ConditionalFamilyDispatchEntry],
        trait_dispatch: Box<[(u16, crate::heap::TraitFamilyDispatch)]>,
        capture: &DispatchWorldCapture,
    ) -> PhResult<crate::heap::PatternFamilyAuthority> {
        let crate::heap::FamilySpec::Pattern(pattern_id) = spec else {
            return Err(RuntimeError::NotAllowed("acquisition inventory requires a selector pattern".into()).into());
        };
        let pattern = self.heap.selector_pattern(pattern_id).pattern.clone();
        let (access, origin) = self.current_caller_authority();
        for (index, member) in members.iter().enumerate() {
            let domain = &member.domain;
            if !domain.intersects(&pattern) || domain.fixed() != &member.callable.selector {
                return Err(RuntimeError::NotAllowed("invalid acquired Family declaration domain".into()).into());
            }
            let selector = self.get_or_intern(&domain.fixed().encode());
            let rest = domain.positional_rest() || domain.labeled_rest();
            let entry = conditional.iter().find(|entry| entry.selector == selector);
            let trait_entry = trait_dispatch.iter().find(|(member, _)| usize::from(*member) == index).map(|(_, entry)| entry);
            let method = if let Some(entry) = trait_entry {
                match entry {
                    crate::heap::TraitFamilyDispatch::Selected(entry) => {
                        if &entry.invocation.requirement.selector != domain.fixed() || entry.invocation.requirement.side != member.callable.side {
                            return Err(RuntimeError::NotAllowed("trait Family evidence disagrees with acquired declaration".into()).into());
                        }
                        let (_, binding, _) = self.materialize_trait_environment_with_ground_bindings_against_in_world(
                            receiver,
                            &entry.invocation,
                            entry.caller_type_environment,
                            entry.caller_conformance_environment,
                            &[],
                            capture,
                        )?;
                        Some(binding.head())
                    }
                    crate::heap::TraitFamilyDispatch::Assumed {
                        requirement,
                        slot,
                        caller_conformance_environment,
                        ..
                    } => {
                        if &requirement.selector != domain.fixed() || requirement.side != member.callable.side {
                            return Err(RuntimeError::NotAllowed("assumed Family evidence disagrees with acquired declaration".into()).into());
                        }
                        let witness = self
                            .runtime_conformance_environments
                            .slot(*caller_conformance_environment, *slot)
                            .ok_or_else(|| RuntimeError::NotAllowed("missing acquired Family witness slot".into()))?;
                        let binding = self.live_family_witness_binding_in_world(&witness, requirement, receiver, capture)?;
                        Some(binding.head())
                    }
                    crate::heap::TraitFamilyDispatch::Existential(spec) => {
                        if &spec.requirement.selector != domain.fixed() || spec.requirement.side != member.callable.side {
                            return Err(RuntimeError::NotAllowed("existential Family evidence disagrees with acquired declaration".into()).into());
                        }
                        let (_, underlying, witness) = self.resolve_existential_family_slot(receiver, spec)?;
                        let binding = self.live_family_witness_binding_in_world(&witness, &spec.requirement, underlying, capture)?;
                        Some(binding.head())
                    }
                }
            } else if rest {
                // A conditional rest declaration is authenticated by the
                // semantically selected fallback, not by an unrelated exact
                // overload at its minimum shape. A pre-existing subclass
                // override is authorized separately so acquisition observes
                // the same live virtual behavior as ordinary dispatch.
                let base = self.get_or_intern(domain.fixed().name().expect("method selector has a name"));
                if let Some(entry) = entry {
                    if let Some(binding) = self.lookup_conditional_family_override(receiver, selector, entry, capture) {
                        self.authorize_method_access_as(binding.head(), access, origin)?;
                    }
                    Some(entry.fallback_method)
                } else {
                    capture.world().lookup_rest_method(&self.heap, receiver.class(self), base).map(|b| b.head())
                }
            } else if let Some(entry) = entry {
                capture
                    .world()
                    .lookup_method_with_definer(&self.heap, receiver.class(self), selector)
                    .filter(|(_, defining)| is_strict_subclass(&self.heap, *defining, entry.declaring_class))
                    .map(|(binding, _)| binding.head())
                    .or(Some(entry.fallback_method))
            } else {
                self.lookup_exact_family_binding(receiver, selector, capture).map(|b| b.head())
            }
            .ok_or_else(|| RuntimeError::NotAllowed(format!("acquired Family declaration is absent: {}", domain.fixed().encode())))?;
            self.authorize_method_access_as(method, access, origin)?;
            if rest {
                let layout = self
                    .heap
                    .method(method)
                    .signature
                    .rest
                    .as_ref()
                    .ok_or_else(|| RuntimeError::NotAllowed("acquired rest declaration no longer admits its symbolic domain".into()))?;
                let fixed = domain.fixed();
                let positions = fixed
                    .slots
                    .iter()
                    .take_while(|s| **s == telos_common::selector::SelectorSlot::Positional)
                    .count();
                let labels = fixed.slots[positions..].iter().map(|s| match s {
                    telos_common::selector::SelectorSlot::Label(label) => label.as_str(),
                    _ => unreachable!("canonical selector slots"),
                });
                let (positional, labeled) = match layout.mode() {
                    crate::method::RestMode::Positional { .. } => (true, false),
                    crate::method::RestMode::Labeled { .. } => (false, true),
                    crate::method::RestMode::Split { .. } | crate::method::RestMode::Complete { .. } => (true, true),
                };
                if layout.fixed_positionals() as usize != positions
                    || !layout.fixed_labels().iter().map(|label| self.resolve_symbol(*label)).eq(labels)
                    || (domain.positional_rest() && !positional)
                    || (domain.labeled_rest() && !labeled)
                {
                    return Err(RuntimeError::NotAllowed("acquired rest declaration no longer admits its symbolic domain".into()).into());
                }
            }
        }
        let lease = std::sync::Arc::new(crate::heap::PatternFamilyPublicationLease {
            target_class: self.unwrap_existential(receiver).class(self),
            pattern,
            members,
            trait_dispatch,
            restricted_scope: None,
        });
        self.family_publication_leases.retain(|lease| lease.strong_count() != 0);
        self.family_publication_leases.push(std::sync::Arc::downgrade(&lease));
        Ok(crate::heap::PatternFamilyAuthority { lease, access, origin })
    }

    /// Compiler-certified restriction evidence attached to the exact send
    /// currently executing a primitive Family restriction gateway.
    pub(crate) fn family_restriction_site(&self) -> Option<std::sync::Arc<crate::chunk::ExecutableFamilyRestrictionSpec>> {
        let frame = self.frames.last()?;
        let closure = self.heap.closure(frame.closure);
        closure.callable.chunk.family_restriction_site_at(frame.ip.checked_sub(1)?).cloned()
    }

    /// Restriction type recipes are projected from the checked caller
    /// expression, so their free parameters belong to the lexical caller,
    /// not the native Family.restrict binder. Authenticate the exact site
    /// and use the environment of the frame that owns that recipe.
    fn family_restriction_caller_environment(&self, spec: &crate::chunk::ExecutableFamilyRestrictionSpec) -> PhResult<crate::typing::RuntimeTypeEnvironment> {
        let frame = self
            .frames
            .last()
            .ok_or_else(|| RuntimeError::NotAllowed("Family restriction has no lexical caller".into()))?;
        let published = self
            .family_restriction_site()
            .ok_or_else(|| RuntimeError::NotAllowed("Family restriction has no certified caller site".into()))?;
        if !std::ptr::eq(published.as_ref(), spec) {
            return Err(RuntimeError::NotAllowed("Family restriction recipe does not belong to the active caller site".into()).into());
        }
        self.runtime_type_environments
            .get(frame.type_environment)
            .cloned()
            .ok_or_else(|| RuntimeError::Internal("Family restriction caller environment is unavailable".into()).into())
    }

    /// Resolves the effective scope authorized by one compiler-certified
    /// restriction site. Ground sites carry an explicit domain; generic sites
    /// carry a protocol type recipe whose required selector domains are derived
    /// only after the caller's runtime type environment has been instantiated.
    pub(crate) fn family_restriction_scope(&mut self, spec: &crate::chunk::ExecutableFamilyRestrictionSpec) -> PhResult<telos_common::selector::SelectorScope> {
        let Some(scope_type) = spec.scope_type else {
            return Ok(spec.scope.clone());
        };
        let environment = self.family_restriction_caller_environment(spec)?;
        let protocol = crate::typing::instantiate_ground_type_recipe(scope_type, &environment, &mut self.runtime_typing_context, &self.typing_registry)
            .ok_or_else(|| RuntimeError::NotAllowed("Family restriction protocol specialization is unavailable".into()))?;
        crate::typing::environment::confined_runtime_protocol_scope(
            protocol,
            &self.runtime_typing_context,
            &self.typing_registry,
        )
        .ok_or_else(|| {
            RuntimeError::NotAllowed(
                "Family restriction protocol requires unresolved whole-lane, recursive, legacy-rest, or optional-overlap coverage not representable by certified runtime scope evidence"
                    .into(),
            )
            .into()
        })
    }

    /// Retains the certified restricted Family result identity without
    /// reconstructing capability authority from the runtime protocol argument.
    /// Ground sites carry a closed recipe; generic wrappers carry a template
    /// over their authenticated lexical caller environment.
    pub(crate) fn retain_family_restriction_result_type(&mut self, value: Value, spec: &crate::chunk::ExecutableFamilyRestrictionSpec) -> PhResult<()> {
        let environment = self.family_restriction_caller_environment(spec)?;
        let exact = crate::typing::instantiate_ground_type_recipe(spec.result_type, &environment, &mut self.runtime_typing_context, &self.typing_registry)
            .ok_or_else(|| RuntimeError::Internal("Family restriction result specialization is unavailable".into()))?;
        self.retain_value_runtime_type(value, exact);
        Ok(())
    }

    /// Constructs a restricted live Family from already-certified selector
    /// domains. The caller must prove route compatibility separately; this
    /// boundary authenticates only non-expansion of the acquired authority.
    /// It does not look up the receiver or acquire fresh operation grants.
    ///
    /// This is internal until the nominal Family<P> and complete scope
    /// reflection/materialization contracts are available.
    #[allow(dead_code)]
    pub(crate) fn restrict_acquired_family(&mut self, id: ObjRef, requested: telos_common::selector::SelectorScope) -> PhResult<Value> {
        use telos_common::selector::{Selector, SelectorDomain, SelectorScope};
        let Object::Family(family) = self.heap.get(id) else {
            return Err(RuntimeError::NotAllowed("restriction requires a bound live Family".into()).into());
        };
        let mut family = family.clone();
        let denied = || RuntimeError::NotAllowed("Family restriction exceeds its acquired operation scope".into());
        if family.restricted_scope.as_ref().is_some_and(|scope| !scope.covers(&requested)) {
            return Err(denied().into());
        }
        match family.spec {
            crate::heap::FamilySpec::Exact(symbol) => {
                if family.exact_authority.is_none_or(|authority| authority.selector != symbol) {
                    return Err(denied().into());
                }
                let selector = Selector::try_decode_exact(self.resolve_symbol(symbol)).map_err(|error| RuntimeError::Internal(error.to_string()))?;
                if !SelectorScope::new(vec![SelectorDomain::exact(selector)]).covers(&requested) {
                    return Err(denied().into());
                }
            }
            crate::heap::FamilySpec::Pattern(pattern_id) => {
                let Some(authority) = family.pattern_authority.as_ref() else {
                    return Err(denied().into());
                };
                let pattern = &self.heap.selector_pattern(pattern_id).pattern;
                if &authority.lease.pattern != pattern
                    || requested
                        .domains()
                        .iter()
                        .any(|domain| !domain.is_within_pattern(pattern) || !authority.lease.members.iter().any(|member| member.domain.covers(domain)))
                {
                    return Err(denied().into());
                }
            }
        }
        let requested = std::sync::Arc::new(requested);
        family.restricted_scope = Some(requested.clone());
        if let Some(authority) = &mut family.pattern_authority {
            let original = &authority.lease;
            // Retain the acquisition witness indices and original routing
            // inventory, but register a lease only for the effective scope.
            // The original Family continues to own its unchanged lease.
            let lease = std::sync::Arc::new(crate::heap::PatternFamilyPublicationLease {
                target_class: original.target_class,
                pattern: original.pattern.clone(),
                members: original.members.clone(),
                trait_dispatch: original.trait_dispatch.clone(),
                restricted_scope: Some(requested),
            });
            self.family_publication_leases.retain(|lease| lease.strong_count() != 0);
            self.family_publication_leases.push(std::sync::Arc::downgrade(&lease));
            authority.lease = lease;
        }
        // A restricted exact shape may still activate a rest witness with a
        // different minimum selector. Never change that witness's key.
        let depth = self.temp_root_depth();
        self.push_temp_root(Value::obj(id));
        let result = Value::obj(self.heap.alloc(Object::Family(family)));
        self.truncate_temp_roots(depth);
        Ok(result)
    }

    #[allow(unused)]
    pub(crate) fn activate_family_with_kind(
        &mut self,
        view: ArgumentView,
        invocation: FamilyInvocationKind,
        source_range: SourceRange,
    ) -> VmDriveResult<CallOutcome> {
        let capture = self.capture_dispatch_world();
        self.activate_family_with_kind_and_recipe_in_world(view, invocation, source_range, None, None, &capture)
    }

    /// Activates a Family after a specialized call site has selected its
    /// runtime member. The recipe remains call-site-specific and is applied
    /// only after live Family routing reaches the captured receiver method.
    #[allow(dead_code)]
    pub(crate) fn activate_family_with_kind_and_recipe(
        &mut self,
        view: ArgumentView,
        invocation: FamilyInvocationKind,
        source_range: SourceRange,
        call_environment: Option<&crate::typing::RuntimeCallEnvironmentRecipe>,
    ) -> VmDriveResult<CallOutcome> {
        let capture = self.capture_dispatch_world();
        self.activate_family_with_kind_and_recipe_in_world(view, invocation, source_range, call_environment, None, &capture)
    }

    #[allow(clippy::too_many_arguments)]
    pub(crate) fn activate_family_with_kind_and_recipe_in_world(
        &mut self,
        view: ArgumentView,
        invocation: FamilyInvocationKind,
        source_range: SourceRange,
        call_environment: Option<&crate::typing::RuntimeCallEnvironmentRecipe>,
        send_site: Option<crate::chunk::ExecutableSendSite>,
        capture: &DispatchWorldCapture,
    ) -> VmDriveResult<CallOutcome> {
        view.layout().validate_window(view.receiver_index(), self.stack.len())?;
        let expects_setter = matches!(invocation, FamilyInvocationKind::Setter | FamilyInvocationKind::SubscriptSet);
        if view.has_setter_value() != expects_setter {
            return Err(RuntimeError::Internal(format!("Family invocation kind {invocation:?} does not match setter lane presence")).into());
        }
        if matches!(invocation, FamilyInvocationKind::Getter | FamilyInvocationKind::Setter) && (view.positional_count() != 0 || !view.labels().is_empty()) {
            return Err(RuntimeError::Internal(format!("Family accessor invocation has structural lanes for {invocation:?}")).into());
        }
        let receiver_idx = view.receiver_index();
        let Some(family_id) = self.stack[receiver_idx].as_obj() else {
            return Err(RuntimeError::Type {
                expected: "Family",
                found: self.stack[receiver_idx].type_name(),
            }
            .into());
        };
        let family = match self.heap.get(family_id) {
            Object::AssociatedFamily(_) => return self.activate_associated_family_with_kind(view, invocation, source_range, capture),
            Object::Family(family) => (**family).clone(),
            _ => {
                return Err(RuntimeError::Type {
                    expected: "Family",
                    found: self.stack[receiver_idx].type_name(),
                }
                .into());
            }
        };
        if family.restricted_scope.as_ref().is_some_and(|scope| scope.domains().is_empty()) {
            return Err(RuntimeError::NotAllowed("Family activation exceeds its restricted operation scope".into()).into());
        }
        let labels = view.labels();
        let selector = match family.spec {
            crate::heap::FamilySpec::Exact(selector) => {
                crate::vm_counter!(self, callable.exact_live_family_activation);
                crate::vm_counter!(self, callable.exact_family_selector_decode);
                let (base, slots, kind) = decode_selector(self.resolve_symbol(selector));
                let kind_matches = match invocation {
                    FamilyInvocationKind::Method => matches!(kind, SignatureKind::Method(_)),
                    FamilyInvocationKind::Getter => matches!(kind, SignatureKind::Getter),
                    FamilyInvocationKind::Setter => matches!(kind, SignatureKind::Setter),
                    FamilyInvocationKind::SubscriptGet => matches!(kind, SignatureKind::SubscriptGet(_)),
                    FamilyInvocationKind::SubscriptSet => matches!(kind, SignatureKind::SubscriptSet(_)),
                };
                if !kind_matches {
                    return Err(RuntimeError::Message(format!("exact family `{base}` does not accept this invocation kind")).into());
                }
                let expected_positional = slots.iter().filter(|slot| slot.is_none()).count();
                let expected_labels = if matches!(invocation, FamilyInvocationKind::Setter) {
                    Vec::new()
                } else {
                    slots
                        .iter()
                        .filter_map(|slot| slot.as_ref())
                        .map(|label| self.interner.intern(label))
                        .collect::<Vec<_>>()
                };
                if expected_positional != view.positional_count() || expected_labels.as_slice() != labels {
                    return Err(RuntimeError::Message(format!("call does not match the callable shape of exact family `{base}`")).into());
                }
                selector
            }
            crate::heap::FamilySpec::Pattern(pattern_id) => {
                crate::vm_counter!(self, callable.pattern_family_activation);
                let selector_kind = match invocation {
                    FamilyInvocationKind::Getter => telos_common::selector::SelectorKind::Getter,
                    FamilyInvocationKind::Setter => telos_common::selector::SelectorKind::Setter,
                    FamilyInvocationKind::Method => telos_common::selector::SelectorKind::Method,
                    FamilyInvocationKind::SubscriptGet => telos_common::selector::SelectorKind::SubscriptGet,
                    FamilyInvocationKind::SubscriptSet => telos_common::selector::SelectorKind::SubscriptSet,
                };

                let structural_positionals = match invocation {
                    FamilyInvocationKind::Getter | FamilyInvocationKind::Setter => 0,
                    FamilyInvocationKind::Method => view.positional_count(),
                    FamilyInvocationKind::SubscriptGet => view.positional_count(),
                    FamilyInvocationKind::SubscriptSet => view.positional_count(),
                };

                let (base_sym, matches) = {
                    let pattern = match self.heap.get(pattern_id) {
                        Object::SelectorPattern(pattern) => pattern,
                        _ => return Err(RuntimeError::Internal("Family pattern handle is not a selector pattern".into()).into()),
                    };
                    let base_sym = match pattern.runtime.base {
                        crate::heap::selector_pattern::RuntimeSelectorBase::Named(sym) => Some(sym),
                        crate::heap::selector_pattern::RuntimeSelectorBase::Subscript | crate::heap::selector_pattern::RuntimeSelectorBase::Any => None,
                    };
                    let matches = pattern.runtime.matches_call(selector_kind, structural_positionals, labels);
                    (base_sym, matches)
                };

                let base_name = base_sym.map_or_else(|| "".to_string(), |sym| self.resolve_symbol(sym).to_owned());

                if !matches {
                    let pattern = match self.heap.get(pattern_id) {
                        Object::SelectorPattern(p) => p.pattern.clone(),
                        _ => unreachable!(),
                    };
                    let selector = match invocation {
                        FamilyInvocationKind::Getter => {
                            let s = crate::method::make_signature(&base_name, SignatureKind::Getter);
                            self.get_or_intern(&s)
                        }
                        FamilyInvocationKind::Setter => {
                            let s = crate::method::make_signature(&base_name, SignatureKind::Setter);
                            self.get_or_intern(&s)
                        }
                        FamilyInvocationKind::Method => {
                            let total = u8::try_from(view.positional_count() + labels.len()).map_err(|_| RuntimeError::SendArityExceedsLimit {
                                found: view.positional_count() + labels.len(),
                                limit: u8::MAX as usize,
                            })?;
                            let s = crate::method::encode_selector_symbols(
                                &base_name,
                                view.positional_count(),
                                labels,
                                SignatureKind::Method(total),
                                &self.interner,
                            );
                            self.get_or_intern(&s)
                        }
                        FamilyInvocationKind::SubscriptGet | FamilyInvocationKind::SubscriptSet => {
                            let index_count = view.positional_count();
                            let total = u8::try_from(index_count + labels.len()).map_err(|_| RuntimeError::SendArityExceedsLimit {
                                found: index_count + labels.len(),
                                limit: u8::MAX as usize,
                            })?;
                            let kind = if matches!(invocation, FamilyInvocationKind::SubscriptSet) {
                                SignatureKind::SubscriptSet(total)
                            } else {
                                SignatureKind::SubscriptGet(total)
                            };
                            let s = crate::method::encode_selector_symbols("", index_count, labels, kind, &self.interner);
                            self.get_or_intern(&s)
                        }
                    };
                    let structural = telos_common::selector::Selector::decode(self.resolve_symbol(selector));
                    if let Some(scope) = &family.restricted_scope {
                        if let Some(exact) = scope.single_exact() {
                            return Err(RuntimeError::selector_pattern_mismatch(
                                telos_common::selector::SelectorPattern::exact(exact),
                                structural,
                                Value::obj(family_id),
                                family.receiver,
                            )
                            .into());
                        }
                        return Err(RuntimeError::NotAllowed("Family activation exceeds its restricted operation scope".into()).into());
                    }
                    return Err(RuntimeError::selector_pattern_mismatch(pattern, structural, Value::obj(family_id), family.receiver).into());
                }

                match invocation {
                    FamilyInvocationKind::Getter => {
                        let s = crate::method::make_signature(&base_name, SignatureKind::Getter);
                        self.get_or_intern(&s)
                    }
                    FamilyInvocationKind::Setter => {
                        let s = crate::method::make_signature(&base_name, SignatureKind::Setter);
                        self.get_or_intern(&s)
                    }
                    FamilyInvocationKind::Method => {
                        let total = u8::try_from(view.positional_count() + labels.len()).map_err(|_| RuntimeError::SendArityExceedsLimit {
                            found: view.positional_count() + labels.len(),
                            limit: u8::MAX as usize,
                        })?;
                        let s =
                            crate::method::encode_selector_symbols(&base_name, view.positional_count(), labels, SignatureKind::Method(total), &self.interner);
                        self.get_or_intern(&s)
                    }
                    FamilyInvocationKind::SubscriptGet | FamilyInvocationKind::SubscriptSet => {
                        let index_count = view.positional_count();
                        let total = u8::try_from(index_count + labels.len()).map_err(|_| RuntimeError::SendArityExceedsLimit {
                            found: index_count + labels.len(),
                            limit: u8::MAX as usize,
                        })?;
                        let kind = if matches!(invocation, FamilyInvocationKind::SubscriptSet) {
                            SignatureKind::SubscriptSet(total)
                        } else {
                            SignatureKind::SubscriptGet(total)
                        };
                        let s = crate::method::encode_selector_symbols("", index_count, labels, kind, &self.interner);
                        self.get_or_intern(&s)
                    }
                }
            }
        };
        if let Some(scope) = &family.restricted_scope {
            let structural =
                telos_common::selector::Selector::try_decode_exact(self.resolve_symbol(selector)).map_err(|error| RuntimeError::Internal(error.to_string()))?;
            if !scope.contains(&structural) {
                if let Some(exact) = scope.single_exact() {
                    return Err(RuntimeError::selector_pattern_mismatch(
                        telos_common::selector::SelectorPattern::exact(exact),
                        structural,
                        Value::obj(family_id),
                        family.receiver,
                    )
                    .into());
                }
                return Err(RuntimeError::NotAllowed("Family activation exceeds its restricted operation scope".into()).into());
            }
        }
        // Shape validation precedes use of the retained grant. Root the
        // capability itself until the selected activation has taken ownership.
        let (authority, acquired_selector, acquired_member) = if let Some(pattern) = &family.pattern_authority {
            let structural =
                telos_common::selector::Selector::try_decode_exact(self.resolve_symbol(selector)).map_err(|e| RuntimeError::Internal(e.to_string()))?;
            let (member_index, member) = pattern
                .lease
                .members
                .iter()
                .enumerate()
                .find(|(_, member)| member.domain.contains(&structural))
                .ok_or_else(|| RuntimeError::NotAllowed("Family activation exceeds its acquired operation inventory".into()))?;
            let acquired_selector = self.get_or_intern(&member.domain.fixed().encode());
            (
                Some(crate::heap::ExactFamilyAuthority {
                    selector,
                    access: pattern.access,
                    origin: pattern.origin,
                }),
                Some(acquired_selector),
                Some(member_index),
            )
        } else {
            (family.exact_authority, None, None)
        };
        if let Some(authority) = authority {
            if authority.selector != selector {
                return Err(RuntimeError::NotAllowed("Family activation exceeds its acquired selector".into()).into());
            }
            let depth = self.temp_root_depth();
            self.push_temp_root(Value::obj(family_id));
            let result = self.activate_acquired_exact_family(
                &family,
                authority,
                acquired_selector,
                acquired_member,
                view,
                source_range,
                call_environment,
                send_site,
                capture,
            );
            self.truncate_temp_roots(depth);
            return result;
        }
        let conditional = family.conditional.iter().find(|entry| entry.selector == selector).cloned();
        if let Some(entry) = conditional {
            return self.dispatch_conditional_family_entry(receiver_idx, family.receiver, &entry, view, source_range, call_environment, capture);
        }
        if let Some(recipe) = call_environment {
            let binding = self.lookup_exact_family_binding(family.receiver, selector, capture);
            if let Some(binding) = binding {
                let before = self.frames.len();
                let method =
                    match self.resolve_world_binding_method_with_layout(&binding, view.physical_arity(), view.caller_authority(), Some(view.layout()))? {
                        WorldBindingResolution::Selected(method) => method,
                        WorldBindingResolution::Consumed => {
                            return if self.frames.len() > before {
                                Ok(CallOutcome::EnteredFrame)
                            } else {
                                Ok(CallOutcome::Returned(self.stack.last().copied().unwrap_or_else(Value::nil)))
                            };
                        }
                    };
                return self.activate_specialized_family_method(family.receiver, method, view, source_range, recipe, capture);
            }
        }
        self.stack[receiver_idx] = family.receiver;
        self.dispatch_shape_at_as_in_world(
            receiver_idx,
            selector,
            view.layout().clone(),
            source_range,
            view.caller_authority(),
            send_site,
            capture.clone(),
        )
    }

    /// Activate an acquired exact operation in the current send's world.
    /// The grant authorizes only entry into the selected operation; native
    /// forwarding continues to observe the actual activation caller.
    #[allow(clippy::too_many_arguments)]
    fn activate_acquired_exact_family(
        &mut self,
        family: &crate::heap::FamilyObject,
        authority: crate::heap::ExactFamilyAuthority,
        acquired_selector: Option<Symbol>,
        acquired_member: Option<usize>,
        view: ArgumentView,
        source_range: SourceRange,
        call_environment: Option<&crate::typing::RuntimeCallEnvironmentRecipe>,
        send_site: Option<crate::chunk::ExecutableSendSite>,
        capture: &DispatchWorldCapture,
    ) -> VmDriveResult<CallOutcome> {
        crate::vm_counter!(self, callable.acquired_family_activation);
        let selector = authority.selector;
        let mut receiver = family.receiver;
        let receiver_idx = view.receiver_index();
        let caller = view.caller_authority();
        let entry_authority = (authority.access, authority.origin);
        let conditional_selector = acquired_selector.unwrap_or(selector);
        let conditional = family.conditional.iter().find(|entry| entry.selector == conditional_selector);
        let mut type_environment = crate::typing::RuntimeTypeEnvironmentId::EMPTY;
        let mut conformance_environment = crate::typing::RuntimeConformanceEnvironmentId::EMPTY;
        let mut existential_erase_evidence: Option<crate::typing::RuntimeExistentialEvidenceId> = None;
        let trait_dispatch = family.trait_dispatch.as_deref().or_else(|| {
            let index = acquired_member?;
            family
                .pattern_authority
                .as_ref()?
                .lease
                .trait_dispatch
                .iter()
                .find(|(member, _)| usize::from(*member) == index)
                .map(|(_, entry)| entry)
        });
        let binding = match trait_dispatch {
            Some(crate::heap::TraitFamilyDispatch::Assumed {
                requirement,
                slot,
                caller_type_environment,
                caller_conformance_environment,
            }) => {
                if requirement.selector.encode() != self.resolve_symbol(conditional_selector) {
                    return Err(RuntimeError::NotAllowed("Family activation disagrees with assumed requirement".into()).into());
                }
                let witness = self
                    .runtime_conformance_environments
                    .slot(*caller_conformance_environment, *slot)
                    .ok_or_else(|| RuntimeError::NotAllowed("acquired Family witness slot is absent".into()))?;
                let witness_type_env = witness.type_environment;
                let witness_conf_env = if witness.conformance_environment != crate::typing::RuntimeConformanceEnvironmentId::EMPTY {
                    self.refresh_family_witness_environment_in_world(witness.conformance_environment, capture)?
                } else {
                    crate::typing::RuntimeConformanceEnvironmentId::EMPTY
                };
                if call_environment.is_some() {
                    type_environment = witness_type_env;
                    conformance_environment = witness_conf_env;
                } else {
                    type_environment = if witness_type_env != crate::typing::RuntimeTypeEnvironmentId::EMPTY {
                        witness_type_env
                    } else {
                        // Assumed Family capabilities deliberately retain the
                        // acquiring caller's generic bindings so they survive
                        // frame return. Self is different: it is relative to
                        // the activation receiver and cannot be forwarded.
                        let caller_environment = self
                            .runtime_type_environments
                            .get(*caller_type_environment)
                            .cloned()
                            .ok_or_else(|| RuntimeError::Internal("acquired Family caller type environment is unavailable".into()))?
                            .with_self_type(None);
                        self.runtime_type_environments.intern(caller_environment)
                    };
                    conformance_environment = if witness_conf_env != crate::typing::RuntimeConformanceEnvironmentId::EMPTY {
                        witness_conf_env
                    } else {
                        *caller_conformance_environment
                    };
                }
                let binding = self.live_family_witness_binding_in_world(&witness, requirement, receiver, capture)?;
                if requirement.side.is_class() && receiver.is_nil() {
                    if let Some(holder) = self.heap.method(binding.head()).holder {
                        receiver = Value::obj(holder);
                    } else if let Some(selection) = witness.selection.as_ref()
                        && let crate::chunk::ExecutableTraitSelectionTarget::Callable(callable) = &selection.target
                        && let Some(decl) = callable.owner.try_declaration()
                        && let Ok(class) = self.resolve_declaration_class(decl)
                    {
                        receiver = Value::obj(class);
                    }
                }
                binding
            }
            Some(crate::heap::TraitFamilyDispatch::Existential(spec)) => {
                if spec.requirement.selector.encode() != self.resolve_symbol(conditional_selector) {
                    return Err(RuntimeError::NotAllowed("Family activation disagrees with existential requirement".into()).into());
                }
                let (carrier_evidence, underlying, witness) = self.resolve_existential_family_slot(receiver, spec)?;
                receiver = underlying;
                type_environment = witness.type_environment;
                conformance_environment = if witness.conformance_environment != crate::typing::RuntimeConformanceEnvironmentId::EMPTY {
                    self.refresh_family_witness_environment_in_world(witness.conformance_environment, capture)?
                } else {
                    crate::typing::RuntimeConformanceEnvironmentId::EMPTY
                };
                if spec.erases_self_result {
                    existential_erase_evidence = Some(carrier_evidence);
                }
                self.live_family_witness_binding_in_world(&witness, &spec.requirement, underlying, capture)?
            }
            Some(crate::heap::TraitFamilyDispatch::Selected(entry)) => {
                let (trait_conformance, binding, trait_types) = self.materialize_trait_environment_with_ground_bindings_against_in_world(
                    receiver,
                    &entry.invocation,
                    entry.caller_type_environment,
                    entry.caller_conformance_environment,
                    &[],
                    capture,
                )?;
                type_environment = trait_types;
                conformance_environment = trait_conformance;
                binding
            }
            None => {
                if let Some(entry) = conditional {
                    let override_binding = if conditional_selector == selector {
                        capture
                            .world()
                            .lookup_method_with_definer(&self.heap, receiver.class(self), selector)
                            .filter(|(_, defining)| is_strict_subclass(&self.heap, *defining, entry.declaring_class))
                            .map(|(binding, _)| binding)
                    } else {
                        self.lookup_conditional_family_override(receiver, selector, entry, capture)
                    };
                    if let Some(binding) = override_binding {
                        binding
                    } else {
                        type_environment = entry.type_environment;
                        conformance_environment = entry.conformance_environment;
                        super::dispatch_world::WorldMethodBinding::capture(&self.heap, entry.fallback_method)
                    }
                } else {
                    self.lookup_exact_family_binding(receiver, selector, capture)
                        .ok_or_else(|| RuntimeError::NotAllowed("acquired Family operation is absent in the current dispatch world".into()))?
                }
            }
        };
        // Check both the route head and the actual selected implementation
        // against the acquisition authority. Never fall through to dNU.
        self.authorize_method_access_as(binding.head(), entry_authority.0, entry_authority.1)?;
        let before = self.frames.len();
        let method = match self.resolve_world_binding_method_with_layout(&binding, view.physical_arity(), entry_authority, Some(view.layout()))? {
            WorldBindingResolution::Selected(method) => method,
            WorldBindingResolution::Consumed => {
                return if self.frames.len() > before {
                    Ok(CallOutcome::EnteredFrame)
                } else {
                    Ok(CallOutcome::Returned(self.stack.last().copied().unwrap_or_else(Value::nil)))
                };
            }
        };
        self.authorize_method_access_as(method, entry_authority.0, entry_authority.1)?;
        if let Some(recipe) = call_environment {
            if trait_dispatch.is_some() {
                let call_site_conformance_env = self
                    .frames
                    .last()
                    .map(|frame| frame.conformance_environment)
                    .unwrap_or(crate::typing::RuntimeConformanceEnvironmentId::EMPTY);
                let (merged_types, merged_conformances) = self.compose_trait_family_call_environments_in_world(
                    type_environment,
                    conformance_environment,
                    method,
                    recipe,
                    call_site_conformance_env,
                    capture,
                )?;
                type_environment = merged_types;
                conformance_environment = merged_conformances;
            } else {
                self.validate_specialized_call(recipe, method)?;
                type_environment = self.materialize_call_environment(recipe)?;
                conformance_environment = self.materialize_conformance_environment_in_world(recipe, capture)?;
            }
        }
        let actual_selector = self.validate_captured_method_shape(method, view.layout())?;
        if actual_selector != selector {
            return Err(RuntimeError::NotAllowed("live method no longer admits acquired Family selector".into()).into());
        }
        self.stack[receiver_idx] = receiver;
        let layout = Some(view.layout().clone());
        let arity = self.stack.len() - receiver_idx - 1;
        self.call_method_with_selector_as_and_environments_and_boundary(
            &receiver,
            method,
            arity,
            selector,
            layout,
            source_range,
            entry_authority,
            type_environment,
            conformance_environment,
            if conditional.is_some() || trait_dispatch.is_some() || call_environment.is_some() {
                None
            } else {
                send_site
            },
            None,
            Some(SelectedSend {
                binding: &binding,
                world: Some(capture),
                specialized_call: None,
            }),
            Some(caller),
            match trait_dispatch {
                Some(crate::heap::TraitFamilyDispatch::Selected(entry)) => Some(entry.invocation.as_ref()),
                _ => None,
            },
            Default::default(),
        )?;
        if self.frames.len() > before {
            if let Some(carrier_evidence) = existential_erase_evidence
                && let Some(frame) = self.frames.last_mut()
            {
                frame.erases_self_result_with_evidence = Some(carrier_evidence);
            }
            if matches!(self.heap.method(method).kind, MethodKind::Closure(_))
                && !self.method_receiver_nominally_compatible(method, receiver)
                && let Some(layout_owner) = self.heap.method(method).holder
                && let Some(frame) = self.frames.last_mut()
            {
                frame.foreign_receiver_guard = Some(crate::frame::ForeignReceiverGuard {
                    layout_owner,
                    selector: self.heap.method(method).signature.selector,
                });
            }
            Ok(CallOutcome::EnteredFrame)
        } else {
            if let Some(carrier_evidence) = existential_erase_evidence
                && let Some(last) = self.stack.last_mut()
                && !last.is_existential()
            {
                let carrier_ref = self
                    .heap
                    .alloc(crate::heap::Object::Existential(Box::new(crate::heap::ExistentialCarrierObject {
                        underlying: *last,
                        evidence: carrier_evidence,
                    })));
                *last = Value::existential(carrier_ref);
            }
            Ok(CallOutcome::Returned(self.stack.last().copied().unwrap_or_else(Value::nil)))
        }
    }

    fn activate_specialized_family_method(
        &mut self,
        receiver: Value,
        method: ObjRef,
        view: ArgumentView,
        source_range: SourceRange,
        recipe: &crate::typing::RuntimeCallEnvironmentRecipe,
        capture: &DispatchWorldCapture,
    ) -> VmDriveResult<CallOutcome> {
        self.validate_specialized_call(recipe, method)?;
        let type_environment = self.materialize_call_environment(recipe)?;
        let conformance_environment = self.materialize_conformance_environment_in_world(recipe, capture)?;
        self.activate_captured_method_as_with_environment(receiver, method, view, source_range, type_environment, conformance_environment)
    }

    fn activate_associated_family_with_kind(
        &mut self,
        view: ArgumentView,
        invocation: FamilyInvocationKind,
        source_range: SourceRange,
        capture: &DispatchWorldCapture,
    ) -> VmDriveResult<CallOutcome> {
        crate::vm_counter!(self, callable.associated_family_activation);
        let receiver_idx = view.receiver_index();
        let family_id = self.stack[receiver_idx].as_obj().ok_or(RuntimeError::NotAnAssociatedFamily)?;
        let descriptor = match self.heap.get(family_id) {
            Object::AssociatedFamily(family) => family.descriptor.clone(),
            _ => return Err(RuntimeError::NotAnAssociatedFamily.into()),
        };

        let slots = |positional_count: usize, labels: &[Symbol]| {
            let mut slots = Vec::with_capacity(positional_count + labels.len());
            slots.extend(std::iter::repeat_n(telos_common::selector::SelectorSlot::Positional, positional_count));
            slots.extend(
                labels
                    .iter()
                    .map(|label| telos_common::selector::SelectorSlot::Label(self.resolve_symbol(*label).to_owned())),
            );
            slots.into_boxed_slice()
        };
        let operation = match invocation {
            FamilyInvocationKind::Getter => FamilyOperationShape::getter(),
            FamilyInvocationKind::Setter => FamilyOperationShape::setter(),
            FamilyInvocationKind::Method => FamilyOperationShape::method(slots(view.positional_count(), view.labels())),
            FamilyInvocationKind::SubscriptGet => FamilyOperationShape::new(SelectorKind::SubscriptGet, slots(view.positional_count(), view.labels())),
            FamilyInvocationKind::SubscriptSet => FamilyOperationShape::new(SelectorKind::SubscriptSet, slots(view.positional_count(), view.labels())),
        };
        let entry = descriptor
            .entries
            .iter()
            .find(|entry| entry.operation == operation)
            .cloned()
            .ok_or(RuntimeError::AssociatedFamilyNoMatchingCandidate)?;

        match entry.target {
            crate::modules::semantic_lowering::ExecutableFamilyTarget::Singleton { variant, construction } => {
                let runtime_var_id = self.adt_registry.variant_by_semantic(&variant).ok_or("unregistered variant")?;
                let specialization = if let Some(spec) = construction {
                    Some(self.get_or_bind_sum_specialization(&spec)?)
                } else {
                    None
                };
                let value = self.construct_variant_value_with_specialization(runtime_var_id, Vec::new(), specialization)?;
                self.stack.truncate(receiver_idx);
                self.stack.push(value);
                Ok(CallOutcome::Returned(value))
            }
            crate::modules::semantic_lowering::ExecutableFamilyTarget::VariantConstructor { variant, construction } => {
                let runtime_var_id = self.adt_registry.variant_by_semantic(&variant).ok_or("unregistered variant")?;
                let payload: Vec<Value> = self.stack.drain(receiver_idx + 1..).collect();
                let specialization = if let Some(spec) = construction {
                    Some(self.get_or_bind_sum_specialization(&spec)?)
                } else {
                    None
                };
                let value = self.construct_variant_value_with_specialization(runtime_var_id, payload, specialization)?;
                self.stack.truncate(receiver_idx);
                self.stack.push(value);
                Ok(CallOutcome::Returned(value))
            }
            crate::modules::semantic_lowering::ExecutableFamilyTarget::Behavioral { target } => {
                if let crate::modules::semantic_lowering::ExecutableInvocationTarget::Intrinsic { intrinsic, .. } = &target {
                    let arity = view.physical_arity();
                    let spec = crate::vm::console_intrinsic::spec_for_dynamic_intrinsic(*intrinsic, arity);
                    let args: Vec<Value> = self.stack.drain(receiver_idx + 1..).collect();
                    self.stack.pop();
                    for a in args {
                        self.stack.push(a);
                    }
                    crate::vm::console_intrinsic::execute_console_intrinsic(self, &spec, arity)?;
                    let val = self.stack.pop().unwrap_or_else(|| self.unit_value());
                    self.stack.push(val);
                    return Ok(CallOutcome::Returned(val));
                }
                let resolved = self.bind_behavioral_associated_target_in_world(&target, capture)?;
                let selector = match &target {
                    crate::modules::semantic_lowering::ExecutableInvocationTarget::Behavioral { callable, .. } => {
                        self.get_or_intern(&callable.selector.to_string())
                    }
                    crate::modules::semantic_lowering::ExecutableInvocationTarget::VariantConstructor { .. }
                    | crate::modules::semantic_lowering::ExecutableInvocationTarget::DataConstructor { .. }
                    | crate::modules::semantic_lowering::ExecutableInvocationTarget::DataComponent { .. }
                    | crate::modules::semantic_lowering::ExecutableInvocationTarget::Intrinsic { .. } => unreachable!(),
                };
                self.stack[receiver_idx] = resolved.receiver;
                self.dispatch_world_binding_with_selector_as(
                    &resolved.receiver,
                    &resolved.binding,
                    view.physical_arity(),
                    selector,
                    Some(view.layout().clone()),
                    source_range,
                    view.caller_authority(),
                )
            }
            crate::modules::semantic_lowering::ExecutableFamilyTarget::DataConstructor { constructor: _, construction } => {
                let args: Vec<Value> = self.stack.drain(receiver_idx + 1..).collect();
                let value = self.construct_data_from_spec(&construction, args)?;
                self.stack.truncate(receiver_idx);
                self.stack.push(value);
                Ok(CallOutcome::Returned(value))
            }
            crate::modules::semantic_lowering::ExecutableFamilyTarget::DataComponent { logical_index, .. } => {
                let args: Vec<Value> = self.stack.drain(receiver_idx + 1..).collect();
                if args.len() != 1 {
                    return Err(RuntimeError::Message(format!("data component associated family expects 1 argument, got {}", args.len())).into());
                }
                let value = self.get_data_component(args[0], logical_index)?;
                self.stack.truncate(receiver_idx);
                self.stack.push(value);
                Ok(CallOutcome::Returned(value))
            }
        }
    }

    /// Forwards a missed send to the receiver's `doesNotUnderstand(_)`
    #[allow(unused)]
    pub(super) fn forward_does_not_understand(&mut self, receiver_idx: usize, selector: Symbol, source_range: SourceRange) -> VmDriveResult<()> {
        let caller_authority = self.current_caller_authority();
        self.forward_does_not_understand_as(receiver_idx, selector, source_range, caller_authority)
    }

    /// Forwards a miss from a send site that carries boundary metadata, so a
    /// Checked site keeps the caller's own `A` and `R` (MSG-CALLER-TYPED).
    #[allow(unused)]
    pub(super) fn forward_does_not_understand_at_site(
        &mut self,
        receiver_idx: usize,
        selector: Symbol,
        source_range: SourceRange,
        send_site: Option<crate::chunk::ExecutableSendSite>,
    ) -> VmDriveResult<()> {
        let caller_authority = self.current_caller_authority();
        self.forward_does_not_understand_with_site(receiver_idx, selector, source_range, caller_authority, send_site)
    }

    /// Forwards a miss while preserving authority of code that initiated the send.
    #[allow(unused)]
    pub(super) fn forward_does_not_understand_as(
        &mut self,
        receiver_idx: usize,
        selector: Symbol,
        source_range: SourceRange,
        caller_authority: (Option<ClassId>, RuntimeAccessOrigin),
    ) -> VmDriveResult<()> {
        self.forward_does_not_understand_with_site(receiver_idx, selector, source_range, caller_authority, None)
    }

    #[allow(unused)]
    fn forward_does_not_understand_with_site(
        &mut self,
        receiver_idx: usize,
        selector: Symbol,
        source_range: SourceRange,
        caller_authority: (Option<ClassId>, RuntimeAccessOrigin),
        send_site: Option<crate::chunk::ExecutableSendSite>,
    ) -> VmDriveResult<()> {
        let capture = self.capture_dispatch_world();
        self.forward_does_not_understand_with_site_in_world(receiver_idx, selector, source_range, caller_authority, send_site, &capture)
    }

    #[allow(clippy::too_many_arguments)]
    pub(crate) fn forward_does_not_understand_with_site_in_world(
        &mut self,
        receiver_idx: usize,
        selector: Symbol,
        source_range: SourceRange,
        caller_authority: (Option<ClassId>, RuntimeAccessOrigin),
        send_site: Option<crate::chunk::ExecutableSendSite>,
        capture: &DispatchWorldCapture,
    ) -> VmDriveResult<()> {
        crate::vm_counter!(self, send.dnu);
        let receiver = self.stack[receiver_idx];
        if std::env::var_os("TELOS_DEBUG_DNU").is_some() {
            let class = receiver.class(self);
            eprintln!(
                "[DNU] selector={} class={:?} name={:?} range={:?} world={}",
                self.resolve_symbol(selector),
                class,
                self.heap.class(class).name,
                source_range,
                capture.generation()
            );
        }
        #[cfg(test)]
        crate::vm::intrinsic_test_probe::record(|counts| counts.argument_vec += 1);
        let args: Vec<Value> = self.stack[receiver_idx + 1..].to_vec();
        if !self.message_declaration_registered() {
            self.stack.truncate(receiver_idx + 1);
            return Err(crate::primitive::object::message_not_understood(self, &receiver, Some(selector), Value::nil()).into());
        }
        let checked_return = self.prepare_checked_return_boundary(selector, send_site.as_ref())?;
        let contract = send_site.as_ref().and_then(|site| site.checked_contract()).map(|spec| &**spec);
        let message = self.reify_message(selector, &args, contract)?;
        self.forward_reified_message_in_world(
            receiver_idx,
            selector,
            message,
            args.len(),
            source_range,
            caller_authority,
            send_site,
            checked_return,
            capture,
        )
    }

    /// Deliver a terminal miss using the original Message (including fixed G
    /// and caller A/R), never a newly inferred or widened replacement.
    #[allow(clippy::too_many_arguments)]
    fn forward_reified_message_in_world(
        &mut self,
        receiver_idx: usize,
        selector: Symbol,
        message: Value,
        argument_count: usize,
        source_range: SourceRange,
        caller_authority: (Option<ClassId>, RuntimeAccessOrigin),
        send_site: Option<crate::chunk::ExecutableSendSite>,
        checked_return: Option<crate::frame::CheckedReturnBoundary>,
        capture: &DispatchWorldCapture,
    ) -> VmDriveResult<()> {
        let receiver = self.stack[receiver_idx];
        self.stack.truncate(receiver_idx + 1);
        self.stack.push(message);

        let dnu_str = crate::method::encode_selector("doesNotUnderstand", &[None], crate::method::SignatureKind::Method(1));
        let dnu_sym = self.get_or_intern(&dnu_str);
        let receiver_class = receiver.class(self);
        match capture.world().lookup_method(&self.heap, receiver_class, dnu_sym) {
            Some(binding) => {
                let method = match self.resolve_world_binding_method(&binding, 1, caller_authority)? {
                    WorldBindingResolution::Selected(method) => method,
                    WorldBindingResolution::Consumed => return Ok(()),
                };
                let type_environment = self.does_not_understand_type_environment(method, message, selector, argument_count)?;
                self.call_method_with_selector_as_and_environments_and_boundary(
                    &receiver,
                    method,
                    1,
                    dnu_sym,
                    None,
                    source_range,
                    caller_authority,
                    type_environment,
                    crate::typing::RuntimeConformanceEnvironmentId::EMPTY,
                    send_site,
                    checked_return,
                    Some(SelectedSend {
                        binding: &binding,
                        world: Some(capture),
                        specialized_call: None,
                    }),
                    None,
                    None,
                    Default::default(),
                )
            }
            None => Err(RuntimeError::Internal("doesNotUnderstand(_) missing from captured dispatch world — kernel invariant violated".into()).into()),
        }
    }

    fn does_not_understand_type_environment(
        &mut self,
        method: ObjRef,
        message: Value,
        selector: Symbol,
        arg_count: usize,
    ) -> Result<crate::typing::RuntimeTypeEnvironmentId, RuntimeError> {
        self.ensure_method_semantics(method)?;
        let Some(callable) = self.typing_registry.method_semantics.get(method) else {
            return Ok(crate::typing::RuntimeTypeEnvironmentId::EMPTY);
        };
        let params = {
            let Some(loaded) = self.typing_registry.get_pool(callable.pool) else {
                return Ok(crate::typing::RuntimeTypeEnvironmentId::EMPTY);
            };
            let Some(record) = loaded.bundle.callables.get(callable.record.0 as usize) else {
                return Ok(crate::typing::RuntimeTypeEnvironmentId::EMPTY);
            };
            let Some(generic_signature) = record.generic_signature else {
                return Ok(crate::typing::RuntimeTypeEnvironmentId::EMPTY);
            };
            let Some(signature) = loaded.bundle.generic_signatures.get(generic_signature.0 as usize) else {
                return Ok(crate::typing::RuntimeTypeEnvironmentId::EMPTY);
            };
            signature.parameters.clone()
        };
        // The canonical override is `doesNotUnderstand<TSel, A, R>`; the
        // two-parameter `<A, R>` form predates `Message<TSel, A, R>`.
        let (param_sel, param_a, param_r) = match params.as_ref() {
            [param_sel, param_a, param_r] => (Some(param_sel), param_a, param_r),
            [param_a, param_r] => (None, param_a, param_r),
            _ => return Ok(crate::typing::RuntimeTypeEnvironmentId::EMPTY),
        };
        let any_type = crate::typing::inspect::nominal_overlay(&mut self.runtime_typing_context, self.universe.classes.any_class);
        let (selector_type, arg_pack_type, result_type) = match self.message_runtime_type_arguments(message)? {
            Some((selector_type, a, r)) => (selector_type, a, r),
            None => {
                // A site without a caller contract supplies no exact `TSel`;
                // the declared `Selector` bound is the only static fact, and
                // `Any` is its runtime upper witness. `R` defaults to `Any`
                // (MSG-CALLER-R-DEFAULT: the VM never derives a narrower `R`).
                let (_, slots, _) = crate::method::decode_selector(self.resolve_symbol(selector));
                let elements = (0..arg_count)
                    .map(|index| crate::typing::overlay::RuntimeTupleElement {
                        label: slots.get(index).and_then(|slot| slot.as_deref()).map(Box::<str>::from),
                        ty: any_type,
                    })
                    .collect::<Vec<_>>();
                let tuple_type = self
                    .runtime_typing_context
                    .overlay
                    .type_ref(crate::typing::overlay::RuntimeOverlayTypeNode::Tuple(elements.into_boxed_slice()));
                (any_type, tuple_type, any_type)
            }
        };
        let mut bindings = Vec::with_capacity(3);
        if let Some(param_sel) = param_sel {
            bindings.push((param_sel.clone(), selector_type));
        }
        bindings.push((param_a.clone(), arg_pack_type));
        bindings.push((param_r.clone(), result_type));
        Ok(self.runtime_type_environments.intern(crate::typing::RuntimeTypeEnvironment::new(bindings)))
    }
    fn drive_from_base(&mut self, base_frames: usize) -> VmDriveResult<Value> {
        if base_frames == 0 && self.native_reentry_depth == 0 && self.native_method_contexts.is_empty() {
            return self.run_until(0);
        }
        self.check_native_reentry()?;
        self.enter_native_reentry();
        let result = self.run_until(base_frames);
        self.leave_native_reentry();
        result
    }

    /// Sends `selector` to `receiver` with `args`, runs the resolved method to
    /// completion, and returns its result value (messages-and-selectors.md §5).
    pub fn send_dynamic(&mut self, receiver: Value, selector: Symbol, args: &[Value]) -> VmDriveResult<Value> {
        let layout = self.invocation_layout_for_selector(selector, args.len())?;

        let receiver_idx = self.stack.len();
        self.stack.push(receiver);
        self.stack.extend_from_slice(args);

        let base_frames = self.frames.len();
        self.dispatch_selector_window_as(receiver_idx, selector, layout, SourceRange::default(), self.current_caller_authority())?;
        self.drive_from_base(base_frames)
    }

    /// Checked Message delivery. A present selector must use one route G
    /// (retained or inferred); only a terminal selector miss may enter dNU.
    /// The original Message is carried to dNU unchanged.
    pub(crate) fn send_reified_message(&mut self, receiver: Value, message: Value) -> VmDriveResult<Value> {
        use super::interception::GenericSupply;

        let (selector, arguments) = self.message_physical_invocation(message)?;
        let fixed = self.message_fixed_generics(message)?;
        let layout = self.invocation_layout_for_selector(selector, arguments.len())?;
        let authority = self.current_native_caller_authority();
        let receiver_idx = self.stack.len();
        self.stack.push(receiver);
        self.stack.extend_from_slice(&arguments);
        let base_frames = self.frames.len();
        let capture = self.capture_dispatch_world();
        let class = receiver.class(self);
        let (name, _, kind) = decode_selector(self.resolve_symbol(selector));

        // Family subscript operations are VM gateways, not nominal methods.
        // Preserve their existing activation for erased messages. Fixed G
        // needs its own certified Family adapter instead of being discarded.
        if matches!(kind, SignatureKind::SubscriptGet(_) | SignatureKind::SubscriptSet(_))
            && receiver
                .as_obj()
                .is_some_and(|id| matches!(self.heap.get(id), Object::Family(_) | Object::AssociatedFamily(_)))
        {
            if fixed.is_some() {
                self.stack.truncate(receiver_idx);
                return Err(RuntimeError::Message("fixed-G Message cannot yet activate a Family subscript gateway".into()).into());
            }
            self.dispatch_selector_window_as_at_site_in_world(receiver_idx, selector, layout, SourceRange::default(), authority, None, capture)?;
        } else {
            let exact = capture.world().lookup_method(&self.heap, class, selector).is_some();
            let rest = if !exact && matches!(kind, SignatureKind::Method(_)) {
                let base = self.interner.intern(&name);
                capture.world().lookup_rest_method(&self.heap, class, base).is_some_and(|binding| {
                    InvocationLayout::validate_signature_shape(
                        &self.heap.method(binding.head()).signature,
                        layout.structural_positionals(),
                        layout.labels(),
                        false,
                    )
                    .is_ok()
                })
            } else {
                false
            };
            if exact || rest {
                let supply = fixed.map_or(GenericSupply::Infer, GenericSupply::Fixed);
                let resolved = match self.resolve_interception_target(receiver, selector, &arguments, supply, authority.0, authority.1, "Message.send(to:)") {
                    Ok(resolved) => resolved,
                    Err(error) => {
                        self.stack.truncate(receiver_idx);
                        return Err(error.into());
                    }
                };
                let view = ArgumentView::from_layout(receiver_idx, layout, authority.0, authority.1);
                self.activate_captured_method_as_with_environment(
                    receiver,
                    resolved.arm,
                    view,
                    SourceRange::default(),
                    resolved.instantiated.environment,
                    resolved.conformance_environment,
                )?;
            } else {
                self.forward_reified_message_in_world(
                    receiver_idx,
                    selector,
                    message,
                    arguments.len(),
                    SourceRange::default(),
                    authority,
                    None,
                    None,
                    &capture,
                )?;
            }
        }
        self.check_native_reentry()?;
        self.enter_native_reentry();
        let result = self.run_until(base_frames);
        self.leave_native_reentry();
        result
    }

    /// Runs one already-selected captured method against an exact call-site
    /// selector without performing method lookup again.
    ///
    /// `selector` may differ from the declaration selector when a compatible
    /// rest declaration was captured. The method's own signature validates that
    /// exact shape before activation; no sibling arm or receiver override is
    /// redispatched.
    #[allow(dead_code)]
    pub(crate) fn invoke_captured_method_with_selector(
        &mut self,
        method_id: ObjRef,
        receiver: Value,
        selector: Symbol,
        args: &[Value],
        type_environment: crate::typing::RuntimeTypeEnvironmentId,
        conformance_environment: crate::typing::RuntimeConformanceEnvironmentId,
    ) -> VmDriveResult<Value> {
        self.invoke_captured_method_with_selector_as(
            method_id,
            receiver,
            selector,
            args,
            type_environment,
            conformance_environment,
            self.current_caller_authority(),
        )
    }

    #[allow(clippy::too_many_arguments)]
    pub(crate) fn invoke_captured_method_with_selector_as(
        &mut self,
        method_id: ObjRef,
        receiver: Value,
        selector: Symbol,
        args: &[Value],
        type_environment: crate::typing::RuntimeTypeEnvironmentId,
        conformance_environment: crate::typing::RuntimeConformanceEnvironmentId,
        caller_authority: (Option<crate::heap::ClassId>, crate::method::RuntimeAccessOrigin),
    ) -> VmDriveResult<Value> {
        let layout = self.invocation_layout_for_selector(selector, args.len())?;
        self.authorize_method_access_as(method_id, caller_authority.0, caller_authority.1)?;

        let receiver_idx = self.stack.len();
        self.stack.push(receiver);
        self.stack.extend_from_slice(args);

        let base_frames = self.frames.len();
        let view = ArgumentView::from_layout(receiver_idx, layout, caller_authority.0, caller_authority.1);
        self.activate_captured_method_as_with_environment(receiver, method_id, view, SourceRange::default(), type_environment, conformance_environment)?;
        self.drive_from_base(base_frames)
    }

    /// Runs exact method `method_id` against `receiver` with `args` for
    /// synchronous host/native callers.
    pub fn invoke_method_object(&mut self, method_id: ObjRef, receiver: Value, args: &[Value]) -> VmDriveResult<Value> {
        self.invoke_method_object_with_conformance_environment(method_id, receiver, args, crate::typing::RuntimeConformanceEnvironmentId::EMPTY)
    }

    /// Instantiates a fresh receiver instance for a declaration-owned `@test`
    /// by invoking its zero-argument `call()` constructor.
    pub fn construct_declaration_receiver(&mut self, declaration: &telos_modules::DeclarationId) -> VmDriveResult<Value> {
        let class_id = self.resolve_declaration_class(declaration)?;
        let call_sym = self.interner.intern("call()");
        if self.frames.is_empty()
            && let Some(module_object) = self.module_registry.get(&declaration.module).map(|record| record.object)
        {
            let layout = self.invocation_layout_for_selector(call_sym, 0)?;
            let receiver_idx = self.stack.len();
            self.stack.push(Value::obj(class_id));
            let base_frames = self.frames.len();
            let authority = (None, self.access_origin_for_module(module_object));
            self.dispatch_selector_window_as(receiver_idx, call_sym, layout, SourceRange::default(), authority)?;
            return self.drive_from_base(base_frames);
        }
        self.send_dynamic(Value::obj(class_id), call_sym, &[])
    }

    /// Invokes an already-materialized source callable without selector lookup.
    ///
    /// The callable identity is the authority for the method object. Receiverless
    /// module functions use their owning module object as the implicit receiver;
    /// declaration-owned callables require an explicit receiver. This is the
    /// execution primitive used by artifact-backed direct test entries.
    pub fn invoke_callable(&mut self, callable: &telos_semantic::identity::CallableId, receiver: Option<Value>, args: &[Value]) -> VmDriveResult<Value> {
        self.invoke_callable_with_conformance(callable, receiver, args, crate::typing::RuntimeConformanceEnvironmentId::EMPTY)
    }

    fn resolve_callable_method_id(&mut self, callable: &telos_semantic::identity::CallableId) -> PhResult<crate::heap::ObjRef> {
        self.detached_method(callable)
            .or_else(|| {
                let declaration = callable.owner.try_declaration()?;
                let class = self.resolve_declaration_class(declaration).ok()?;
                let owner = if callable.side.is_class() { self.heap.class(class).class } else { class };
                let selector = self.interner.intern(&callable.selector.encode());
                self.capture_dispatch_world()
                    .world()
                    .local_method(owner, selector)
                    .map(|binding| binding.head())
            })
            .ok_or_else(|| crate::error::RuntimeError::Message(format!("callable `{callable:?}` has no executable method")).into())
    }

    pub(crate) fn intern_conformance_callable_slots(
        &mut self,
        callables: &[telos_semantic::identity::CallableId],
    ) -> PhResult<crate::typing::RuntimeConformanceEnvironmentId> {
        let mut slots = Vec::with_capacity(callables.len());
        for callable in callables {
            let method_id = self.resolve_callable_method_id(callable)?;
            slots.push(Some(
                crate::typing::RuntimeConformanceSlot::direct(
                    method_id,
                    crate::typing::RuntimeTypeEnvironmentId::EMPTY,
                    crate::typing::RuntimeConformanceEnvironmentId::EMPTY,
                )
                .with_selection(
                    crate::chunk::ExecutableTraitSelectionTarget::Callable(callable.clone()),
                    callable.selector.clone(),
                ),
            ));
        }
        Ok(self
            .runtime_conformance_environments
            .intern(crate::typing::RuntimeConformanceEnvironment::new(slots)))
    }

    pub(crate) fn bind_callable_with_conformance(
        &mut self,
        callable: &telos_semantic::identity::CallableId,
        receiver: Value,
        conformance_environment: crate::typing::RuntimeConformanceEnvironmentId,
    ) -> PhResult<Value> {
        let method_id = self.resolve_callable_method_id(callable)?;
        let binding = crate::method::FrozenMethodBinding::capture(&self.heap, method_id);
        let bound = crate::heap::BoundMethodObject::from_binding(&binding, receiver, conformance_environment);
        Ok(Value::obj(self.heap.alloc(crate::heap::Object::BoundMethod(Box::new(bound)))))
    }

    pub(crate) fn invoke_callable_with_conformance(
        &mut self,
        callable: &telos_semantic::identity::CallableId,
        receiver: Option<Value>,
        args: &[Value],
        conformance_environment: crate::typing::RuntimeConformanceEnvironmentId,
    ) -> VmDriveResult<Value> {
        let method = self.resolve_callable_method_id(callable)?;
        let (receiver, authority) = match (callable.is_module_function(), receiver) {
            (true, None) => {
                let module_id = callable.owner.module();
                let module = self
                    .module_registry
                    .get(module_id)
                    .ok_or_else(|| crate::error::RuntimeError::Message(format!("callable module `{module_id}` is not registered in VM")))?
                    .object;
                (Value::obj(module), (None, self.access_origin_for_module(module)))
            }
            (true, Some(receiver)) | (false, Some(receiver)) => (receiver, self.current_caller_authority()),
            (false, None) => {
                return Err(crate::error::RuntimeError::Message(format!("callable `{callable:?}` requires a receiver")).into());
            }
        };
        let selector = self.heap.method(method).signature.selector;
        self.invoke_captured_method_with_selector_as(
            method,
            receiver,
            selector,
            args,
            crate::typing::RuntimeTypeEnvironmentId::EMPTY,
            conformance_environment,
            authority,
        )
    }

    pub(crate) fn invoke_method_object_with_conformance_environment(
        &mut self,
        method_id: ObjRef,
        receiver: Value,
        args: &[Value],
        conformance_environment: crate::typing::RuntimeConformanceEnvironmentId,
    ) -> VmDriveResult<Value> {
        let binding = super::dispatch_world::WorldMethodBinding::capture(&self.heap, method_id);
        self.invoke_world_binding_object_with_conformance_environment(&binding, receiver, args, conformance_environment)
    }

    pub(crate) fn invoke_world_binding_object_with_conformance_environment(
        &mut self,
        binding: &super::dispatch_world::WorldMethodBinding,
        receiver: Value,
        args: &[Value],
        conformance_environment: crate::typing::RuntimeConformanceEnvironmentId,
    ) -> VmDriveResult<Value> {
        let method_id = binding.head();
        let positional = {
            let sig = &self.heap.method(method_id).signature;
            sig.positional_arity as usize
        };
        let ok = args.len() == positional;
        if !ok {
            return Err(RuntimeError::Arity {
                signature: "invokeOn",
                expected: positional,
                found: args.len(),
            }
            .into());
        }
        let caller_authority = self.current_caller_authority();
        self.authorize_method_access_as(method_id, caller_authority.0, caller_authority.1)?;

        let receiver_idx = self.stack.len();
        self.stack.push(receiver);
        self.stack.extend_from_slice(args);

        let base_frames = self.frames.len();
        let selector = self.heap.method(method_id).signature.selector;
        let layout = self.invocation_layout_for_selector(selector, args.len())?;
        let view = ArgumentView::from_layout(receiver_idx, layout, caller_authority.0, caller_authority.1);
        self.activate_captured_binding_as_with_environment(
            receiver,
            binding,
            view,
            SourceRange::default(),
            crate::typing::environment::RuntimeTypeEnvironmentId::EMPTY,
            conformance_environment,
        )?;
        self.drive_from_base(base_frames)
    }
}

#[cfg(test)]
mod tests {
    use crate::error::{PhError, RuntimeError, VmDriveError};
    use crate::frame::CallContext;
    use crate::heap::{
        BoundMethodFamilyObject, ClassObject, ConditionalFamilyDispatchEntry, FamilyObject, FamilySpec, InstanceObject, MethodFamilyObject, Object,
    };
    use crate::method::{
        ArgumentView, CallOutcome, FrozenMethodBinding, InvocationLayout, MemberVisibility, MethodKind, MethodObject, Signature, SignatureKind,
    };
    use crate::parameters::ParameterShape;
    use crate::value::Value;
    use crate::vm::VM;
    use std::sync::Arc;

    #[test]
    fn callee_return_integrity_checks_instantiated_generic_result_at_frame_finalization() {
        use crate::typing::RuntimeTypeEnvironment;
        use crate::typing::handle::{MetadataPoolId, RuntimeTypeRef};
        use crate::typing::loader::LoadedSemanticMetadata;
        use telos_native_meta::UniverseKey;
        use telos_semantic::core_surface::universe_declaration;
        use telos_semantic::metadata::stable_identity::to_stable_declaration;
        use telos_type_meta::bundle::SemanticMetadataBundle;
        use telos_type_meta::fingerprint::Fingerprint128;
        use telos_type_meta::generic::{StableTypeParameterOwnerRef, StableTypeParameterRef, TypeParameterRecord, VarianceRef};
        use telos_type_meta::header::{
            ArtifactIdentityScheme, MetadataFeatures, MetadataProfile, NATIVE_SURFACE_SCHEMA_VERSION, ProducerIdentity, SEMANTIC_MODEL_VERSION,
            TYPE_METADATA_SCHEMA_VERSION,
        };
        use telos_type_meta::identity::{StableDeclarationRef, StableModuleRef, StableProjectRef};
        use telos_type_meta::kind::{KindNode, KindNodeEntry, KindNodeId};
        use telos_type_meta::type_node::{TypeNode, TypeNodeEntry, TypeNodeId};

        let mut vm = VM::new();
        let int_declaration = to_stable_declaration(&universe_declaration(UniverseKey::Int));
        let parameter = StableTypeParameterRef {
            owner: StableTypeParameterOwnerRef::Declaration(StableDeclarationRef {
                module: StableModuleRef {
                    project: StableProjectRef::Builtin {
                        namespace: "core".into(),
                        version: "1.0.0".into(),
                    },
                    path: Box::new(["callee-return-integrity-test".into()]),
                },
                path: Box::new(["Identity".into()]),
            }),
            index: 0,
        };
        let type_entry = |form| TypeNodeEntry {
            kind: KindNodeId(0),
            form,
            structural_fingerprint: Fingerprint128::ZERO,
        };
        let bundle = SemanticMetadataBundle {
            header: telos_type_meta::header::SemanticMetadataHeader {
                schema_version: TYPE_METADATA_SCHEMA_VERSION,
                semantic_model_version: SEMANTIC_MODEL_VERSION,
                producer: ProducerIdentity("callee-return-integrity-test".into()),
                producer_version: "1".into(),
                native_surface_schema_version: NATIVE_SURFACE_SCHEMA_VERSION,
                profile: MetadataProfile::RuntimePublic,
                features: MetadataFeatures::default(),
                identity_scheme: ArtifactIdentityScheme::V1Standard,
                source_fingerprint: Fingerprint128::ZERO,
                interface_fingerprint: Fingerprint128::ZERO,
            },
            kinds: vec![KindNodeEntry {
                node: KindNode::Type,
                structural_fingerprint: Fingerprint128::ZERO,
            }]
            .into_boxed_slice(),
            types: vec![
                type_entry(TypeNode::Nominal {
                    declaration: int_declaration.clone(),
                }),
                type_entry(TypeNode::Parameter(parameter.clone())),
            ]
            .into_boxed_slice(),
            scoped_types: Box::new([]),
            parameters: vec![TypeParameterRecord {
                id: parameter.clone(),
                name: "T".into(),
                kind: KindNodeId(0),
                variance: VarianceRef::Invariant,
                mode: Default::default(),
                source: None,
            }]
            .into_boxed_slice(),
            generic_signatures: Box::new([]),
            declarations: Box::new([]),
            static_domains: Box::new([]),
            aliases: Box::new([]),
            callables: Box::new([]),
            fields: Box::new([]),
            module_roots: Box::new([]),
            runtime_roots: Box::new([]),
            occurrences: Box::new([]),
            static_values: Box::new([]),
            static_constants: Box::new([]),
            static_definitions: Box::new([]),
            extensions: Box::new([]),
        };
        let pool = MetadataPoolId(vm.typing_registry.pool_count() as u32);
        vm.typing_registry.register_pool(LoadedSemanticMetadata::new(pool, Arc::new(bundle)));
        vm.typing_registry.register_nominal_binding(int_declaration, vm.universe.classes.int_class);
        vm.runtime_typing_context.base_pools = vm.typing_registry.pools().iter().map(|pool| pool.id).collect::<Vec<_>>().into_boxed_slice();

        let int_type = RuntimeTypeRef::Base { pool, node: TypeNodeId(0) };
        let generic_result_template = RuntimeTypeRef::Base { pool, node: TypeNodeId(1) };
        let type_environment = vm.runtime_type_environments.intern(RuntimeTypeEnvironment::new(vec![(parameter, int_type)]));
        let module = vm.create_module("audit", "callee_return_integrity");
        let closure = vm.compile_closure(module, "42\n").expect("bytecode closure");
        let mut frame = vm.new_call_frame(closure, CallContext::Module { module }, 0, 0, None);
        frame.type_environment = type_environment;
        frame.callee_return_integrity = Some(crate::frame::CalleeReturnIntegrityBoundary {
            selector: vm.get_or_intern("identity(_)"),
            expected_template: generic_result_template,
            viewer_module: None,
        });

        assert_eq!(
            vm.finalize_frame_return(&frame, Value::int(7)).expect("matching generic result passes"),
            Value::int(7)
        );
        assert!(
            matches!(
                vm.finalize_frame_return(&frame, Value::bool(true)),
                Err(PhError::Runtime(RuntimeError::Raise { .. }))
            ),
            "a result outside the instantiated T must fail the callee-owned return boundary"
        );
    }

    #[test]
    fn dispatch_world_capture_retains_replaced_exact_binding() {
        let mut vm = VM::new_kernel();
        let class = vm.heap.alloc_class(ClassObject::bare("WorldExact"));
        let selector = vm.get_or_intern("value");
        let old = vm.heap.alloc(Object::Method(Box::new(MethodObject::new_single(
            Signature::new(selector, SignatureKind::Getter, 0),
            MethodKind::Primitive(crate::method::PrimitiveFn::Legacy(|_, _, _| Ok(Value::int(1)))),
        ))));
        vm.heap.class_mut(class).add_method(selector, old);
        vm.publish_dispatch_class(class);
        let old_capture = vm.capture_dispatch_world();

        let new = vm.heap.alloc(Object::Method(Box::new(MethodObject::new_single(
            Signature::new(selector, SignatureKind::Getter, 0),
            MethodKind::Primitive(crate::method::PrimitiveFn::Legacy(|_, _, _| Ok(Value::int(2)))),
        ))));
        vm.heap.class_mut(class).add_method(selector, new);
        vm.publish_dispatch_class(class);
        let new_capture = vm.capture_dispatch_world();

        assert_eq!(
            old_capture.world().lookup_method(&vm.heap, class, selector).map(|binding| binding.head()),
            Some(old),
        );
        assert_eq!(
            new_capture.world().lookup_method(&vm.heap, class, selector).map(|binding| binding.head()),
            Some(new),
        );
    }

    #[test]
    fn retired_dispatch_world_is_weakly_rooted_only_while_capture_lives() {
        let mut vm = VM::new_kernel();
        let class = vm.heap.alloc_class(ClassObject::bare("WorldRetirement"));
        let selector = vm.get_or_intern("value");

        let old = vm.heap.alloc(Object::Method(Box::new(MethodObject::new_single(
            Signature::new(selector, SignatureKind::Getter, 0),
            MethodKind::Primitive(crate::method::PrimitiveFn::Legacy(|_, _, _| Ok(Value::int(1)))),
        ))));
        vm.heap.class_mut(class).add_method(selector, old);
        vm.publish_dispatch_class(class);
        let capture = vm.capture_dispatch_world();

        let new = vm.heap.alloc(Object::Method(Box::new(MethodObject::new_single(
            Signature::new(selector, SignatureKind::Getter, 0),
            MethodKind::Primitive(crate::method::PrimitiveFn::Legacy(|_, _, _| Ok(Value::int(2)))),
        ))));
        vm.heap.class_mut(class).add_method(selector, new);
        vm.publish_dispatch_class(class);

        assert_eq!(vm.retired_dispatch_worlds.len(), 1);
        assert!(
            vm.retired_dispatch_worlds[0].upgrade().is_some(),
            "publication must expose an externally leased historical world to GC root enumeration"
        );

        drop(capture);
        assert!(
            vm.retired_dispatch_worlds[0].upgrade().is_none(),
            "a weak retirement row must not retain dead historical world contents"
        );

        let newest = vm.heap.alloc(Object::Method(Box::new(MethodObject::new_single(
            Signature::new(selector, SignatureKind::Getter, 0),
            MethodKind::Primitive(crate::method::PrimitiveFn::Legacy(|_, _, _| Ok(Value::int(3)))),
        ))));
        vm.heap.class_mut(class).add_method(selector, newest);
        vm.publish_dispatch_class(class);
        assert!(
            vm.retired_dispatch_worlds.is_empty(),
            "a later publication must prune expired weak retirement rows"
        );
    }

    #[test]
    fn dispatch_world_capture_freezes_route_arm_membership() {
        let mut vm = VM::new_kernel();
        let class = vm.heap.alloc_class(ClassObject::bare("WorldRoute"));
        let selector = vm.get_or_intern("pick(_)");
        let module = vm.create_module("audit", "world_route_capture");
        let body = vm.compile_closure(module, "42\n").expect("route body");
        let signature = Signature::new(selector, SignatureKind::Method(1), 1);

        let mut old_arm = MethodObject::new_single(signature.clone(), MethodKind::Closure(body));
        old_arm.route = Some(Box::new(crate::method::MethodRoute::Arm(crate::method::RouteArmRuntime {
            rank: 0,
            arm_count: 1,
            expected_slots: 0,
            slots: Vec::new(),
            expected: Some(Vec::new().into()),
        })));
        let old_arm = vm.heap.alloc(Object::Method(Box::new(old_arm)));

        let mut new_arm = MethodObject::new_single(signature.clone(), MethodKind::Closure(body));
        new_arm.route = Some(Box::new(crate::method::MethodRoute::Arm(crate::method::RouteArmRuntime {
            rank: 0,
            arm_count: 1,
            expected_slots: 0,
            slots: Vec::new(),
            expected: Some(Vec::new().into()),
        })));
        let new_arm = vm.heap.alloc(Object::Method(Box::new(new_arm)));

        let mut head = MethodObject::new(signature, MethodKind::RouteHead, Some(class));
        head.route = Some(Box::new(crate::method::MethodRoute::Head { arms: vec![Some(old_arm)] }));
        let head = vm.heap.alloc(Object::Method(Box::new(head)));
        vm.heap.class_mut(class).add_method(selector, head);
        vm.publish_dispatch_class(class);
        let old_capture = vm.capture_dispatch_world();

        if let Some(crate::method::MethodRoute::Head { arms }) = vm.heap.method_mut(head).route.as_deref_mut() {
            arms[0] = Some(new_arm);
        } else {
            panic!("route head missing");
        }
        vm.publish_dispatch_class(class);
        let new_capture = vm.capture_dispatch_world();

        let old_binding = old_capture.world().lookup_method(&vm.heap, class, selector).expect("old binding");
        let new_binding = new_capture.world().lookup_method(&vm.heap, class, selector).expect("new binding");
        assert_eq!(old_binding.route_arms().expect("old route"), &[Some(old_arm)]);
        assert_eq!(new_binding.route_arms().expect("new route"), &[Some(new_arm)]);
    }
    #[test]
    fn dispatch_world_currentness_only_controls_cache_publication() {
        let mut vm = VM::new_kernel();
        let class = vm.heap.alloc_class(ClassObject::bare("WorldCurrentness"));
        let selector = vm.get_or_intern("value");
        let old = vm.heap.alloc(Object::Method(Box::new(MethodObject::new_single(
            Signature::new(selector, SignatureKind::Getter, 0),
            MethodKind::Primitive(crate::method::PrimitiveFn::Legacy(|_, _, _| Ok(Value::int(1)))),
        ))));
        vm.heap.class_mut(class).add_method(selector, old);
        vm.publish_dispatch_class(class);
        let capture = vm.capture_dispatch_world();

        let new = vm.heap.alloc(Object::Method(Box::new(MethodObject::new_single(
            Signature::new(selector, SignatureKind::Getter, 0),
            MethodKind::Primitive(crate::method::PrimitiveFn::Legacy(|_, _, _| Ok(Value::int(2)))),
        ))));
        vm.heap.class_mut(class).add_method(selector, new);
        vm.publish_dispatch_class(class);

        assert!(
            !vm.dispatch_world_capture_is_current(&capture),
            "an older capture must not refill a cache owned by the newer current world"
        );
        assert_eq!(
            capture.world().lookup_method(&vm.heap, class, selector).map(|binding| binding.head()),
            Some(old),
            "an older immutable capture remains valid execution authority"
        );
    }

    fn setter_probe(_vm: &mut VM, _receiver: Value, _args: ArgumentView) -> crate::error::VmDriveResult<CallOutcome> {
        Ok(CallOutcome::Returned(Value::unit()))
    }

    fn labeled_setter_probe(vm: &mut VM, receiver: Value, args: ArgumentView) -> crate::error::VmDriveResult<CallOutcome> {
        let key = args.positional(vm, 0).ok_or_else(|| RuntimeError::Internal("missing positional lane".into()))?;
        let debug = args.labeled_value(vm, 0).ok_or_else(|| RuntimeError::Internal("missing labeled lane".into()))?;
        let value = args.setter_value(vm).ok_or_else(|| RuntimeError::Internal("missing setter lane".into()))?;
        let receiver_id = receiver
            .as_obj()
            .ok_or_else(|| RuntimeError::Internal("setter receiver is not an object".into()))?;
        let encoded = key.as_int().unwrap_or_default() + if debug == Value::bool(true) { 10 } else { 0 } + value.as_int().unwrap_or_default() * 100;
        vm.heap.instance_mut(receiver_id).slots[0] = Value::int(encoded);
        Ok(CallOutcome::Returned(Value::unit()))
    }

    #[test]
    fn generated_labeled_closure_shape_rejects_mismatches_before_activation() {
        let mut vm = VM::new_kernel();
        let module = vm.create_module("audit", "generated_labeled_closure_shape");
        let closure = vm.compile_closure(module, "42\n").expect("bytecode closure");
        let name = vm.get_or_intern("name");
        let payload = vm.get_or_intern("payload");
        let extra = vm.get_or_intern("extra");
        let closure_object = vm.heap.closure_mut(closure);
        let mut callable = (*closure_object.callable).clone();
        callable.parameter_shape = ParameterShape::closure_with_labels(vec![name, payload]);
        closure_object.callable = std::rc::Rc::new(callable);

        let receiver = Value::obj(closure);
        for (positional_count, labels) in [
            (0, vec![name]),                 // missing label
            (0, vec![name, payload, extra]), // extra label
            (0, vec![name, name]),           // duplicate label
            (0, vec![payload, name]),        // reordered labels
            (1, vec![name, payload]),        // positional/labeled shape mismatch
        ] {
            vm.stack.clear();
            vm.stack.push(receiver);
            vm.stack.extend((0..positional_count + labels.len()).map(|index| Value::int(index as i64)));
            let before_stack = vm.stack.clone();
            let before_frames = vm.frames.len();
            let view = ArgumentView::ordinary_window(0, positional_count, labels.into_boxed_slice(), None, crate::method::RuntimeAccessOrigin::none());
            let result = vm.activate_closure_call(
                receiver,
                closure,
                None,
                crate::typing::environment::RuntimeTypeEnvironmentId::EMPTY,
                crate::typing::RuntimeConformanceEnvironmentId::EMPTY,
                view,
                telos_common::range::SourceRange::default(),
            );
            assert!(matches!(result, Err(VmDriveError::Guest(PhError::Runtime(RuntimeError::Arity { .. })))));
            assert_eq!(vm.stack, before_stack, "invalid labels must not rewrite the caller stack");
            assert_eq!(vm.frames.len(), before_frames, "invalid labels must not enter the thunk");
        }
    }

    #[test]
    fn native_reentry_uses_new_frame_authority_after_slot_reuse() {
        let mut vm = VM::new_kernel();
        let module = vm.create_module("audit", "native_reentry_slot_reuse");
        let closure = vm.compile_closure(module, "42\n").expect("bytecode closure");
        let native_owner = vm.heap.alloc_class(ClassObject::bare("NativeOwner"));
        let bytecode_owner = vm.heap.alloc_class(ClassObject::bare("BytecodeOwner"));
        vm.heap.closure_mut(closure).lexical_class = Some(bytecode_owner);
        let original = vm.new_call_frame(closure, CallContext::Module { module }, 0, 0, None);
        vm.frames.push(original);
        let name = vm.get_or_intern("auditNative");
        let activation_id = vm.next_native_context_id();
        let native_method = vm.heap.alloc(Object::Method(Box::new(MethodObject::new_single(
            Signature::new(name, SignatureKind::Getter, 0),
            MethodKind::Closure(closure),
        ))));
        vm.native_method_contexts.push(crate::vm::NativeMethodContext {
            method: native_method,
            access_owner: Some(native_owner),
            origin: crate::method::RuntimeAccessOrigin::none(),
            caller_access: None,
            caller_origin: crate::method::RuntimeAccessOrigin::none(),
            diagnostic: crate::error::NativeFrameIdentity { class: name, selector: name },
            type_environment: crate::typing::RuntimeTypeEnvironmentId::EMPTY,
            tuple_at_result: None,
            conformance_environment: crate::typing::RuntimeConformanceEnvironmentId::EMPTY,
            activation_id,
        });
        assert_eq!(vm.current_access_class(), Some(native_owner), "native callback owns sends before re-entry");

        // Model a non-local return removing the captured frame, followed by a
        // new bytecode activation occupying the same vector position.
        vm.frames.clear();
        let replacement = vm.new_call_frame(closure, CallContext::Module { module }, 0, 0, None);
        assert_ne!(original.generation, replacement.generation);
        vm.frames.push(replacement);
        vm.enter_native_reentry();
        assert_eq!(
            vm.current_access_class(),
            Some(bytecode_owner),
            "the live bytecode activation supplies lexical authority"
        );
        vm.leave_native_reentry();
    }

    #[test]
    fn conditional_family_strict_subclass_override_uses_empty_evidence_environment() {
        let mut vm = VM::new_kernel();
        let module = vm.create_module("audit", "conditional_override_environment_isolation");
        let base = vm.heap.alloc_class(ClassObject::bare("ConditionalBase"));
        let subclass = vm.heap.alloc_class(ClassObject::bare("ConditionalSubclass"));
        vm.heap.class_mut(subclass).set_superclass(Some(base));
        let selector = vm.get_or_intern("render");
        let signature = Signature::new(selector, SignatureKind::Getter, 0);
        let closure = vm.compile_closure(module, "42\n").expect("override closure");
        let fallback = vm.heap.alloc(Object::Method(Box::new(MethodObject::new_single(
            signature.clone(),
            MethodKind::Closure(closure),
        ))));
        let override_method = vm
            .heap
            .alloc(Object::Method(Box::new(MethodObject::new_single(signature, MethodKind::Closure(closure)))));
        vm.heap.class_mut(subclass).add_method(selector, override_method);
        vm.publish_dispatch_class(subclass);
        let receiver = Value::obj(vm.heap.alloc(Object::Instance(InstanceObject::new(subclass, 0))));
        let fallback_environment = vm
            .runtime_conformance_environments
            .intern(crate::typing::RuntimeConformanceEnvironment::new(vec![Some(
                crate::typing::RuntimeConformanceSlot::direct(
                    fallback,
                    crate::typing::RuntimeTypeEnvironmentId::EMPTY,
                    crate::typing::RuntimeConformanceEnvironmentId::EMPTY,
                ),
            )]));
        assert_ne!(fallback_environment, crate::typing::RuntimeConformanceEnvironmentId::EMPTY);
        let entry = ConditionalFamilyDispatchEntry {
            operation: telos_semantic::types::family::FamilyOperationShape::getter(),
            selector,
            declaring_class: base,
            fallback_method: fallback,
            type_environment: crate::typing::RuntimeTypeEnvironmentId::EMPTY,
            conformance_environment: fallback_environment,
        };
        vm.stack.push(receiver);
        let view = ArgumentView::from_layout(
            0,
            InvocationLayout::ordinary(0, Box::default()),
            None,
            crate::method::RuntimeAccessOrigin::none(),
        );

        let capture = vm.capture_dispatch_world();
        let outcome = vm
            .dispatch_conditional_family_entry(0, receiver, &entry, view, telos_common::range::SourceRange::default(), None, &capture)
            .expect("strict subclass override should activate");

        assert_eq!(outcome, CallOutcome::EnteredFrame);
        assert_eq!(
            vm.frames.last().expect("override frame").conformance_environment,
            crate::typing::RuntimeConformanceEnvironmentId::EMPTY,
            "ordinary override must not inherit the selected fallback environment"
        );
    }

    #[test]
    fn nested_native_reentry_restores_private_access_authority() {
        let mut vm = VM::new_kernel();
        let module = vm.create_module("audit", "native_reentry_private_access");
        let class_a = vm.heap.alloc_class(ClassObject::bare("AccessA"));
        let class_b = vm.heap.alloc_class(ClassObject::bare("AccessB"));
        let class_c = vm.heap.alloc_class(ClassObject::bare("AccessC"));
        let selector = vm.get_or_intern("secret");
        let private_method = |vm: &mut VM, owner| {
            let mut method = MethodObject::new_shape_primitive(selector, Signature::new(selector, SignatureKind::Getter, 0), setter_probe, owner);
            method.visibility = MemberVisibility::Private;
            vm.heap.alloc(Object::Method(Box::new(method)))
        };
        let secret_a = private_method(&mut vm, class_a);
        let secret_b = private_method(&mut vm, class_b);
        let secret_c = private_method(&mut vm, class_c);
        let frame_for = |vm: &mut VM, owner| {
            let closure = vm.compile_closure(module, "42\n").expect("bytecode closure");
            vm.heap.closure_mut(closure).lexical_class = Some(owner);
            vm.new_call_frame(closure, CallContext::Module { module }, 0, 0, None)
        };
        let frame_a = frame_for(&mut vm, class_a);
        vm.frames.push(frame_a);
        assert!(vm.authorize_method_access(secret_a).is_ok());
        assert!(vm.authorize_method_access(secret_b).is_err());

        let native_selector = vm.get_or_intern("auditNative");
        let native_context = |vm: &mut VM, owner| {
            let closure = vm.compile_closure(module, "42\n").expect("native method closure");
            let method = vm.heap.alloc(Object::Method(Box::new(MethodObject::new_single(
                Signature::new(native_selector, SignatureKind::Getter, 0),
                MethodKind::Closure(closure),
            ))));
            crate::vm::NativeMethodContext {
                method,
                access_owner: Some(owner),
                origin: crate::method::RuntimeAccessOrigin::none(),
                caller_access: None,
                caller_origin: crate::method::RuntimeAccessOrigin::none(),
                diagnostic: crate::error::NativeFrameIdentity {
                    class: native_selector,
                    selector: native_selector,
                },
                type_environment: crate::typing::RuntimeTypeEnvironmentId::EMPTY,
                tuple_at_result: None,
                conformance_environment: crate::typing::RuntimeConformanceEnvironmentId::EMPTY,
                activation_id: vm.next_native_context_id(),
            }
        };
        let native_a = native_context(&mut vm, class_a);
        vm.native_method_contexts.push(native_a);
        vm.enter_native_reentry();
        let frame_b = frame_for(&mut vm, class_b);
        vm.frames.push(frame_b);
        assert!(vm.authorize_method_access(secret_b).is_ok());
        assert!(vm.authorize_method_access(secret_a).is_err());

        let native_c = native_context(&mut vm, class_c);
        vm.native_method_contexts.push(native_c);
        assert!(vm.authorize_method_access(secret_c).is_ok());
        assert!(vm.authorize_method_access(secret_b).is_err());
        vm.enter_native_reentry();
        let frame_c = frame_for(&mut vm, class_c);
        vm.frames.push(frame_c);
        assert!(vm.authorize_method_access(secret_c).is_ok());
        vm.frames.pop();
        vm.leave_native_reentry();
        vm.native_method_contexts.pop();
        assert!(
            vm.authorize_method_access(secret_b).is_ok(),
            "return from native C restores B's lexical authority"
        );
        assert!(vm.authorize_method_access(secret_c).is_err());

        // A closure defined in B retains B's lexical authority, even while
        // the outer native A callback remains active.
        let nested_b = frame_for(&mut vm, class_b);
        vm.frames.push(nested_b);
        assert!(vm.authorize_method_access(secret_b).is_ok());
        vm.frames.pop();

        // Model an error unwinding the re-entered B frame. Leaving that drive
        // restores native A until its callback itself returns.
        vm.frames.pop();
        vm.leave_native_reentry();
        assert!(vm.authorize_method_access(secret_a).is_ok());
        assert!(vm.authorize_method_access(secret_b).is_err());
        vm.native_method_contexts.pop();
        assert!(vm.authorize_method_access(secret_a).is_ok());
        assert!(vm.authorize_method_access(secret_b).is_err());
    }

    #[test]
    fn captured_setter_rejects_an_ordinary_positional_rhs_lane() {
        let mut vm = VM::new();
        let owner = vm.universe.classes.object_class;
        let selector = vm.get_or_intern("value=(_)");
        let signature = Signature::new(selector, SignatureKind::Setter, 1);
        let method = vm.heap.alloc(Object::Method(Box::new(MethodObject::new_shape_primitive(
            selector,
            signature,
            setter_probe,
            owner,
        ))));

        let old_positional_shape = InvocationLayout::ordinary(1, Box::default());
        assert!(matches!(
            vm.validate_captured_method_shape(method, &old_positional_shape),
            Err(PhError::Runtime(RuntimeError::Arity { .. }))
        ));

        let explicit_setter_shape = InvocationLayout::setter(0, Box::default());
        assert_eq!(
            vm.validate_captured_method_shape(method, &explicit_setter_shape)
                .expect("a dedicated setter lane matches the setter selector"),
            selector
        );
    }

    #[test]
    fn acquired_exact_family_does_not_lend_viewer_authority_to_native_gateways() {
        let mut vm = VM::new_kernel();
        let acquisition_owner = vm.heap.alloc_class(ClassObject::bare("AcquisitionOwner"));
        let activation_owner = vm.heap.alloc_class(ClassObject::bare("ActivationOwner"));
        let receiver = Value::obj(vm.heap.alloc(Object::Instance(InstanceObject::new(acquisition_owner, 0))));
        let origin = crate::method::RuntimeAccessOrigin::none();
        let probe_shape = |vm: &mut VM, _: Value, args: ArgumentView| {
            assert_eq!(args.caller_authority().0, vm.current_native_caller_authority().0);
            assert_ne!(args.caller_authority().0, vm.current_access_class());
            Ok(CallOutcome::Returned(Value::bool(args.caller_authority().0.is_some())))
        };
        let probe_legacy = |vm: &mut VM, _: &Value, _: &[Value]| {
            let caller = vm.current_native_caller_authority().0;
            assert_ne!(caller, vm.current_access_class());
            Ok(Value::bool(caller.is_some()))
        };
        for shape in [false, true] {
            let selector = vm.get_or_intern(if shape { "shape" } else { "legacy" });
            let signature = Signature::new(selector, SignatureKind::Getter, 0);
            let mut method = if shape {
                MethodObject::new_shape_primitive(selector, signature, probe_shape, acquisition_owner)
            } else {
                MethodObject::new_primitive(signature, probe_legacy, acquisition_owner)
            };
            method.visibility = MemberVisibility::Private;
            let method = vm.heap.alloc(Object::Method(Box::new(method)));
            vm.install_method_binding(acquisition_owner, selector, method).unwrap();
            let family = Value::obj(vm.heap.alloc(Object::Family(Box::new(FamilyObject {
                restricted_scope: None,
                receiver,
                spec: FamilySpec::Exact(selector),
                exact_authority: Some(crate::heap::ExactFamilyAuthority {
                    selector,
                    access: Some(acquisition_owner),
                    origin,
                }),
                pattern_authority: None,
                conditional: Arc::from([]),
                trait_dispatch: None,
            }))));
            for caller in [None, Some(activation_owner)] {
                vm.stack = vec![family];
                let view = ArgumentView::ordinary_window(0, 0, Box::default(), caller, origin);
                let outcome = vm
                    .activate_family_with_kind(view, super::FamilyInvocationKind::Getter, Default::default())
                    .unwrap();
                assert_eq!(outcome, CallOutcome::Returned(Value::bool(caller.is_some())));
            }
        }
    }

    #[test]
    fn restricted_family_scope_preserves_acquisition_and_rejects_widening() {
        use telos_common::selector::{Selector, SelectorDomain, SelectorPattern, SelectorScope};
        use telos_semantic::identity::{CallableId, DeclarationId, DispatchSide, ModuleId};
        let mut vm = VM::new_kernel();
        let class = vm.heap.alloc_class(ClassObject::bare("RestrictedScope"));
        let receiver = Value::obj(vm.heap.alloc(Object::Instance(InstanceObject::new(class, 0))));
        let decl = DeclarationId::new(ModuleId::universe_root(), "RestrictedScope".into());
        let getter = Selector::try_decode_exact("route").unwrap();
        let method = Selector::try_decode_exact("route()").unwrap();
        let getter_sym = vm.get_or_intern(&getter.encode());
        let method_sym = vm.get_or_intern(&method.encode());
        for (symbol, kind) in [(getter_sym, SignatureKind::Getter), (method_sym, SignatureKind::Method(0))] {
            let method = vm.heap.alloc(Object::Method(Box::new(MethodObject::new_primitive(
                Signature::new(symbol, kind, 0),
                |_, _, _| Ok(Value::int(42)),
                class,
            ))));
            vm.install_method_binding(class, symbol, method).unwrap();
        }
        let pattern = SelectorPattern::named("route", telos_common::selector::SelectorKindPattern::AnyNamed, vec![], vec![], true).unwrap();
        let pattern_id = vm.alloc_selector_pattern(pattern.clone());
        let members = [&getter, &method]
            .into_iter()
            .map(|selector| crate::modules::semantic_lowering::ExecutableAcquiredFamilyMember {
                callable: CallableId::new(decl.clone(), selector.clone(), DispatchSide::Instance),
                domain: SelectorDomain::exact(selector.clone()),
            })
            .collect::<Vec<_>>();
        let capture = vm.capture_dispatch_world();
        let spec = FamilySpec::Pattern(pattern_id);
        let grant = vm
            .acquire_pattern_family_authority(receiver, spec, members.into(), &[], Box::new([]), &capture)
            .unwrap();
        let lease = grant.lease.clone();
        let origin = crate::method::RuntimeAccessOrigin::none();
        let source = vm.heap.alloc(Object::Family(Box::new(FamilyObject {
            restricted_scope: None,
            receiver,
            spec,
            exact_authority: None,
            pattern_authority: Some(grant),
            conditional: Arc::from([]),
            trait_dispatch: None,
        })));
        let scope = |selector: &Selector| SelectorScope::new(vec![SelectorDomain::exact(selector.clone())]);
        let restricted = vm.restrict_acquired_family(source, scope(&getter)).unwrap();
        let restricted_id = restricted.as_obj().unwrap();
        assert_eq!(vm.heap.family(restricted_id).receiver, receiver);
        let restricted_lease = &vm.heap.family(restricted_id).pattern_authority.as_ref().unwrap().lease;
        assert!(!Arc::ptr_eq(restricted_lease, &lease));
        assert!(Arc::ptr_eq(&restricted_lease.members, &lease.members));
        assert!(restricted_lease.restricted_scope.as_ref().unwrap().contains(&getter));
        assert!(!restricted_lease.restricted_scope.as_ref().unwrap().contains(&method));
        assert!(lease.restricted_scope.is_none());
        assert_eq!(
            crate::primitive::family::family_selector(&mut vm, &restricted, &[]).unwrap(),
            Value::symbol(getter_sym)
        );
        assert_eq!(crate::primitive::family::family_is_exact(&mut vm, &restricted, &[]).unwrap(), Value::bool(true));
        assert!(vm.restrict_acquired_family(restricted_id, scope(&method)).is_err());
        assert!(
            vm.restrict_acquired_family(source, scope(&Selector::try_decode_exact("delete()").unwrap()))
                .is_err()
        );

        vm.stack = vec![restricted];
        let view = ArgumentView::ordinary_window(0, 0, Box::default(), None, origin);
        assert_eq!(
            vm.activate_family_with_kind(view, super::FamilyInvocationKind::Getter, Default::default())
                .unwrap(),
            CallOutcome::Returned(Value::int(42))
        );
        vm.stack = vec![restricted];
        let view = ArgumentView::ordinary_window(0, 0, Box::default(), None, origin);
        assert!(
            vm.activate_family_with_kind(view, super::FamilyInvocationKind::Method, Default::default())
                .is_err()
        );

        let empty = vm.restrict_acquired_family(restricted_id, SelectorScope::default()).unwrap();
        vm.stack = vec![empty];
        let view = ArgumentView::ordinary_window(0, 0, Box::default(), None, origin);
        assert!(
            vm.activate_family_with_kind(view, super::FamilyInvocationKind::Getter, Default::default())
                .is_err()
        );
        assert!(vm.restrict_acquired_family(empty.as_obj().unwrap(), scope(&getter)).is_err());
        assert!(crate::primitive::family::family_spec(&mut vm, &empty, &[]).is_err());
        assert_eq!(crate::primitive::family::family_is_exact(&mut vm, &empty, &[]).unwrap(), Value::bool(false));

        // Replacement of a retained route remains live, not a frozen Method.
        let replacement = vm.heap.alloc(Object::Method(Box::new(MethodObject::new_primitive(
            Signature::new(getter_sym, SignatureKind::Getter, 0),
            |_, _, _| Ok(Value::int(84)),
            class,
        ))));
        vm.install_method_binding(class, getter_sym, replacement).unwrap();
        vm.stack = vec![restricted];
        let view = ArgumentView::ordinary_window(0, 0, Box::default(), None, origin);
        assert_eq!(
            vm.activate_family_with_kind(view, super::FamilyInvocationKind::Getter, Default::default())
                .unwrap(),
            CallOutcome::Returned(Value::int(84))
        );

        // Original value and its acquisition are immutable.
        vm.stack = vec![Value::obj(source)];
        let view = ArgumentView::ordinary_window(0, 0, Box::default(), None, origin);
        assert_eq!(
            vm.activate_family_with_kind(view, super::FamilyInvocationKind::Method, Default::default())
                .unwrap(),
            CallOutcome::Returned(Value::int(42))
        );
    }

    #[test]
    fn family_set_tuple_forwards_labeled_indices_and_rhs_as_distinct_lanes() {
        let mut vm = VM::new();
        let owner = vm.universe.classes.object_class;
        let receiver_id = vm.heap.alloc(Object::Instance(InstanceObject::new(owner, 1)));
        let receiver = Value::obj(receiver_id);
        let selector = vm.get_or_intern("[_,debug]=(_)");
        let signature = Signature::new(selector, SignatureKind::SubscriptSet(2), 2);
        let method = vm.heap.alloc(Object::Method(Box::new(MethodObject::new_shape_primitive(
            selector,
            signature,
            labeled_setter_probe,
            owner,
        ))));
        vm.heap.class_mut(owner).add_method(selector, method);
        vm.publish_dispatch_class(owner);
        let family_id = vm.heap.alloc(Object::Family(Box::new(FamilyObject {
            restricted_scope: None,
            receiver,
            spec: FamilySpec::Exact(selector),
            exact_authority: None,
            pattern_authority: None,
            conditional: Arc::from([]),
            trait_dispatch: None,
        })));
        let family = Value::obj(family_id);
        let label = vm.interner.intern("debug");

        let tuple = crate::product::finish_tuple_value(&mut vm, vec![Value::int(42)], vec![(label, Value::bool(true))])
            .expect("labeled setter shape tuple should be valid");
        vm.stack = vec![family, tuple, Value::int(99)];
        let api_view = ArgumentView::ordinary_window(0, 2, Box::default(), None, crate::method::RuntimeAccessOrigin::none());
        crate::primitive::family::family_set_shape(&mut vm, family, api_view).expect("Family.set(Tuple,value) should forward");

        assert_eq!(vm.heap.instance(receiver_id).slots[0], Value::int(9952));

        let pattern = vm.alloc_selector_pattern(telos_common::selector::SelectorPattern::try_decode_pattern("[...]=(_)").expect("valid Family setter pattern"));
        let pattern_family = Value::obj(vm.heap.alloc(Object::Family(Box::new(FamilyObject {
            restricted_scope: None,
            receiver,
            spec: FamilySpec::Pattern(pattern),
            exact_authority: None,
            pattern_authority: None,
            conditional: Arc::from([]),
            trait_dispatch: None,
        }))));
        let tuple = crate::product::finish_tuple_value(&mut vm, vec![Value::int(5)], vec![(label, Value::bool(true))])
            .expect("labeled setter shape tuple should be valid");
        vm.stack = vec![pattern_family, tuple, Value::int(7)];
        let api_view = ArgumentView::ordinary_window(0, 2, Box::default(), None, crate::method::RuntimeAccessOrigin::none());
        crate::primitive::family::family_set_shape(&mut vm, pattern_family, api_view).expect("pattern Family.set(Tuple,value) should forward");

        assert_eq!(vm.heap.instance(receiver_id).slots[0], Value::int(715));
    }

    #[test]
    fn bound_method_family_matches_labeled_setter_without_counting_rhs_as_index() {
        let mut vm = VM::new();
        let owner = vm.universe.classes.object_class;
        let receiver_id = vm.heap.alloc(Object::Instance(InstanceObject::new(owner, 1)));
        let receiver = Value::obj(receiver_id);
        let selector = vm.get_or_intern("[_,debug]=(_)");
        let signature = Signature::new(selector, SignatureKind::SubscriptSet(2), 2);
        let method = vm.heap.alloc(Object::Method(Box::new(MethodObject::new_shape_primitive(
            selector,
            signature,
            labeled_setter_probe,
            owner,
        ))));
        let pattern =
            vm.alloc_selector_pattern(telos_common::selector::SelectorPattern::try_decode_pattern("[...]=(_)").expect("valid subscript setter pattern"));
        let mut exact_methods = indexmap::IndexMap::new();
        exact_methods.insert(selector, FrozenMethodBinding::Direct(method));
        let family = vm.heap.alloc(Object::MethodFamily(Box::new(MethodFamilyObject {
            source_behavior: owner,
            pattern,
            exact_methods,
            rest_candidates: Box::new([]),
        })));
        let bound = BoundMethodFamilyObject { family, receiver };
        let label = vm.interner.intern("debug");
        vm.stack = vec![Value::nil(), Value::int(42), Value::bool(true), Value::int(99)];
        let view = ArgumentView::from_layout(0, InvocationLayout::setter(1, [label]), None, crate::method::RuntimeAccessOrigin::none());

        vm.activate_bound_method_family(bound, view, telos_common::range::SourceRange::default())
            .expect("bound family should match structural index lanes and forward setter RHS");
        #[cfg(feature = "runtime-counters")]
        assert_eq!(vm.runtime_counters.callable.method_family_activation, 1);

        assert_eq!(vm.heap.instance(receiver_id).slots[0], Value::int(9952));
    }

    #[test]
    fn invoke_method_object_rejects_inaccessible_method_without_stack_mutation() {
        let (mut vm, module) = VM::run_inline_for_test("class Vault() {\n  private secret -> Int = 42\n}\nlet vault = Vault()\n");
        let module = module.expect("class and instance should compile and run");

        let vault_symbol = vm.interner.intern("vault");
        let vault = vm.heap.module(module).get(vault_symbol).expect("`vault` global should exist");
        let secret_selector = vm.get_or_intern("secret");
        let method = vault.lookup_method(&vm, secret_selector).expect("Vault should define secret");
        let before = vm.stack.clone();

        let result = vm.invoke_method_object(method, vault, &[]);

        assert!(
            matches!(result, Err(VmDriveError::Guest(PhError::Runtime(RuntimeError::NotAllowed(ref message)))) if message.contains("member.private_access")),
            "expected private access error, got {result:?}"
        );
        assert_eq!(vm.stack, before, "rejected invokeOn must not mutate the value stack");
    }

    #[test]
    fn compiler_internal_authority_does_not_escape_generated_dispatch() {
        let (mut vm, module) = VM::run_inline_for_test("class Vault() {}\nlet vault = Vault()\n");
        let module = module.expect("class compilation should use and release its internal authority");

        let vault_symbol = vm.interner.intern("vault");
        let vault = vm.heap.module(module).get(vault_symbol).expect("`vault` global should exist");
        let guard_selector = vm.get_or_intern("invariantEnter()");
        let guard = vault.lookup_method(&vm, guard_selector).expect("Object should define invariantEnter()");

        let result = vm.invoke_method_object(guard, vault, &[]);
        assert!(
            matches!(result, Err(VmDriveError::Guest(PhError::Runtime(RuntimeError::NotAllowed(ref message)))) if message.contains("internal.selector_access")),
            "generated authority must not outlive its dispatch, got {result:?}"
        );
    }

    #[test]
    fn module_export_distinguishes_getter_from_zero_argument_method() {
        let (mut vm, module) = VM::run_inline_for_test("class Callable() {\n  call() -> Int = 42\n}\nlet exported = Callable()\n");
        let module = module.expect("callable export fixture should compile and run");

        let exported_sym = vm.interner.intern("exported");
        let exported = vm.heap.module(module).get(exported_sym).expect("fixture should define exported");
        let slot = vm.heap.module(module).slot_of(exported_sym).expect("fixture should allocate an exported slot");
        let public_sym = vm.interner.intern("service");
        let binding = crate::modules::BindingRef {
            module,
            slot: u16::try_from(slot).expect("test slot fits u16"),
        };
        vm.heap
            .module_mut(module)
            .exports
            .insert(public_sym, crate::heap::RuntimeExportRef::Binding(binding));
        let getter = vm.get_or_intern(&crate::method::make_signature("service", crate::method::SignatureKind::Getter));
        vm.install_module_projection_method(
            module,
            crate::method::Signature::new(getter, crate::method::SignatureKind::Getter, 0),
            crate::method::ModuleProjection::BindingGet(binding),
        );

        let getter_value = vm
            .send_dynamic(crate::value::Value::obj(module), getter, &[])
            .expect("getter export dispatch should succeed");
        assert_eq!(getter_value, exported, "getter must read the exported binding without invoking it");

        let method = vm.get_or_intern(&crate::method::make_signature("service", crate::method::SignatureKind::Method(0)));
        let method_result = vm.send_dynamic(crate::value::Value::obj(module), method, &[]);
        assert!(
            method_result.is_err(),
            "zero-argument method send on a Getter-only export must not implicitly forward to call()"
        );
    }

    #[test]
    fn escaped_assumed_family_does_not_forward_acquiring_receiver_self() {
        let source = r#"
trait Tagged {
    tag(_ value: Int) -> Int
}
class First {
    init Self() {}
}
impl Tagged for First {
    tag(_ value: Int) -> Int { value + 10 }
}
class Second {
    init Self() {}
}
impl Tagged for Second {
    tag(_ value: Int) -> Int { value + 20 }
}
class Capture {
    init Self() {}
    make<T>(_ value: T) -> Dynamic where T |= Tagged { &value.tag(_) }
}
let capture = Capture()
let first = First()
let second = Second()
let firstFamily = capture.make(first)
let secondFamily = capture.make(second)
"#;
        let program = crate::modules::compile::ProgramCompiler::compile_entry_selection(crate::modules::compile::EntrySelection::Inline(Arc::from(source)))
            .expect("escaped assumed Family fixture compiles");
        let mut vm = VM::new();
        vm.run_compiled(&program).expect("escaped assumed Families survive acquisition frames");
        let module = vm.module_registry.get(&program.entry).expect("entry module").object;
        let get = |vm: &VM, name: &str| {
            let symbol = vm.interner.find(name).expect("fixture symbol");
            vm.heap.module(module).get(symbol).expect("fixture binding")
        };
        let capture = get(&vm, "capture");
        let capture_type = crate::typing::runtime_conformance::value_receiver_runtime_type(&mut vm, capture);
        let first = get(&vm, "firstFamily");
        let second = get(&vm, "secondFamily");
        for (family, receiver_name) in [(first, "first"), (second, "second")] {
            let receiver = get(&vm, receiver_name);
            let receiver_type = crate::typing::runtime_conformance::value_receiver_runtime_type(&mut vm, receiver);
            let Object::Family(object) = vm.heap.get(family.as_obj().unwrap()) else {
                panic!("assumed Family object")
            };
            assert_eq!(object.receiver, receiver);
            let Some(crate::heap::TraitFamilyDispatch::Assumed {
                slot,
                caller_type_environment,
                caller_conformance_environment,
                ..
            }) = object.trait_dispatch.as_deref()
            else {
                panic!("fixture must use assumed dispatch")
            };
            let caller = vm.runtime_type_environments.get(*caller_type_environment).expect("retained caller bindings");
            let caller_self = caller.self_type.expect("acquisition must retain a receiver-relative Self");
            assert!(!caller.bindings.is_empty(), "generic evidence survives the acquisition");
            assert!(crate::typing::identity::equivalent(
                &vm.runtime_typing_context,
                &vm.typing_registry,
                caller_self,
                capture_type
            ));
            assert!(!crate::typing::identity::equivalent(
                &vm.runtime_typing_context,
                &vm.typing_registry,
                caller_self,
                receiver_type
            ));
            let witness = vm
                .runtime_conformance_environments
                .slot(*caller_conformance_environment, *slot)
                .expect("retained witness");
            assert_eq!(
                witness.type_environment,
                crate::typing::RuntimeTypeEnvironmentId::EMPTY,
                "fixture must exercise the empty-witness caller-binding fallback"
            );
        }
        // Dynamic activation supplies no projected call environment; the
        // witness's intentionally empty type lane must not inherit Capture's
        // Self when the bound First/Second receiver is specialized.
        vm.force_gc();
        let call = vm.get_or_intern("call(_)");
        for (family, expected) in [(first, 11), (second, 21), (first, 11)] {
            assert_eq!(
                vm.send_dynamic(family, call, &[Value::int(1)]).expect("escaped assumed Family activates"),
                Value::int(expected)
            );
        }
    }

    #[test]
    fn trait_derived_exact_family_observes_live_detached_conformance_replacement() {
        let source = r#"
trait Tagged {
  tag(_ value: Int) -> Int
  wrapped(_ value: Int) -> Int { self.tag(value) }
  selfFamily -> Dynamic { &self.tag(_) }
}
class User {
  init Self() {}
}
impl Tagged for User {
  tag(_ value: Int) -> Int { value + 1 }
}
let user = User()
let family = &user.tag(_)
let pattern = &user.tag...
class Capture {
  Self.make<T>(_ value: T) -> Dynamic where T |= Tagged { &value.tag(_) }
  Self.forward<T>(_ value: T) -> Dynamic where T |= Tagged { Capture.make(value) }
  Self.defaultFamily<T>(_ value: T) -> Dynamic where T |= Tagged { &value.wrapped(_) }
  Self.assumedPattern<T>(_ value: T) -> Dynamic where T |= Tagged { &value.tag... }
  Self.existentialExact(_ value: any Tagged) -> Dynamic { &value.tag(_) }
  Self.existentialPattern(_ value: any Tagged) -> Dynamic { &value.tag... }
}
let assumed = Capture.forward(user)
let assumedDefault = Capture.defaultFamily(user)
let assumedPattern = Capture.assumedPattern(user)
let abstractSelf = user.selfFamily
let ex: any Tagged = user
let existentialExact = Capture.existentialExact(ex)
let existentialPattern = Capture.existentialPattern(ex)
"#;
        let program = crate::modules::compile::ProgramCompiler::compile_entry_selection(crate::modules::compile::EntrySelection::Inline(Arc::from(source)))
            .expect("trait-derived family fixture should compile");
        let mut vm = VM::new();
        vm.run_compiled(&program).expect("trait-derived family fixture should initialize");
        let module = vm.module_registry.get(&program.entry).expect("entry module").object;
        let family_sym = vm.get_or_intern("family");
        let family = vm.heap.module(module).get(family_sym).expect("family binding");
        let family_id = family.as_obj().expect("family object");
        let Object::Family(family_obj) = vm.heap.get(family_id) else {
            panic!("expected Object::Family, got {}", family.type_name());
        };
        let Some(crate::heap::TraitFamilyDispatch::Selected(entry)) = family_obj.trait_dispatch.as_deref() else {
            panic!("expected selected trait dispatch");
        };
        let selected_callable = match &entry.invocation.selection {
            crate::chunk::ExecutableTraitSelectionTarget::Callable(callable) => callable.clone(),
            other => panic!("expected callable trait selection, got {other:?}"),
        };

        let pattern_sym = vm.get_or_intern("pattern");
        let pattern = vm.heap.module(module).get(pattern_sym).expect("pattern Family binding");
        let assumed_sym = vm.get_or_intern("assumed");
        let assumed = vm.heap.module(module).get(assumed_sym).expect("assumed Family binding");
        let default_sym = vm.get_or_intern("assumedDefault");
        let assumed_default = vm.heap.module(module).get(default_sym).expect("assumed default Family binding");
        let assumed_pattern_sym = vm.get_or_intern("assumedPattern");
        let assumed_pattern = vm.heap.module(module).get(assumed_pattern_sym).expect("assumed pattern Family binding");
        let abstract_self_sym = vm.get_or_intern("abstractSelf");
        let abstract_self = vm.heap.module(module).get(abstract_self_sym).expect("abstract Self Family binding");
        let existential_exact_sym = vm.get_or_intern("existentialExact");
        let existential_exact = vm.heap.module(module).get(existential_exact_sym).expect("existential exact Family binding");
        let existential_pattern_sym = vm.get_or_intern("existentialPattern");
        let existential_pattern = vm.heap.module(module).get(existential_pattern_sym).expect("existential pattern Family binding");
        let call_one = vm.get_or_intern("call(_)");
        assert_eq!(vm.send_dynamic(family, call_one, &[Value::int(41)]).unwrap(), Value::int(42));
        assert_eq!(vm.send_dynamic(pattern, call_one, &[Value::int(41)]).unwrap(), Value::int(42));
        assert_eq!(vm.send_dynamic(assumed, call_one, &[Value::int(41)]).unwrap(), Value::int(42));
        assert_eq!(vm.send_dynamic(assumed_default, call_one, &[Value::int(41)]).unwrap(), Value::int(42));
        assert_eq!(vm.send_dynamic(assumed_pattern, call_one, &[Value::int(41)]).unwrap(), Value::int(42));
        assert_eq!(vm.send_dynamic(abstract_self, call_one, &[Value::int(41)]).unwrap(), Value::int(42));
        assert_eq!(vm.send_dynamic(existential_exact, call_one, &[Value::int(41)]).unwrap(), Value::int(42));
        assert_eq!(vm.send_dynamic(existential_pattern, call_one, &[Value::int(41)]).unwrap(), Value::int(42));

        let tag_sel = vm.get_or_intern("tag(_)");
        let user_sym = vm.get_or_intern("user");
        let user = vm.heap.module(module).get(user_sym).expect("user binding");
        let user_class = user.class(&vm);
        let replacement = vm.heap.alloc(Object::Method(Box::new(MethodObject::new_primitive(
            Signature::new(tag_sel, SignatureKind::Method(1), 1),
            |_, _, args| Ok(Value::int(args[0].as_int().unwrap() + 100)),
            user_class,
        ))));
        vm.detached_method_objects.insert(selected_callable, replacement);

        assert_eq!(
            vm.send_dynamic(family, call_one, &[Value::int(41)]).unwrap(),
            Value::int(141),
            "trait-derived Family must resolve its detached conformance method live on each activation"
        );
        vm.force_gc();
        assert_eq!(
            vm.send_dynamic(pattern, call_one, &[Value::int(41)]).unwrap(),
            Value::int(141),
            "trait pattern must observe the same live detached replacement"
        );
        assert_eq!(
            vm.send_dynamic(assumed, call_one, &[Value::int(41)]).unwrap(),
            Value::int(141),
            "forwarded assumed Family must resolve detached replacement through canonical provenance"
        );
        assert_eq!(
            vm.send_dynamic(assumed_default, call_one, &[Value::int(41)]).unwrap(),
            Value::int(141),
            "assumed default Family must refresh its own nested witness environment"
        );
        assert_eq!(
            vm.send_dynamic(assumed_pattern, call_one, &[Value::int(41)]).unwrap(),
            Value::int(141),
            "assumed pattern Family must observe live detached replacement"
        );
        assert_eq!(
            vm.send_dynamic(abstract_self, call_one, &[Value::int(41)]).unwrap(),
            Value::int(141),
            "abstract Self Family must observe live detached replacement"
        );
        assert_eq!(
            vm.send_dynamic(existential_exact, call_one, &[Value::int(41)]).unwrap(),
            Value::int(141),
            "existential exact Family must observe live detached replacement"
        );
        assert_eq!(
            vm.send_dynamic(existential_pattern, call_one, &[Value::int(41)]).unwrap(),
            Value::int(141),
            "existential pattern Family must observe live detached replacement"
        );
    }

    #[test]
    fn top_level_host_drive_preserves_zero_native_reentry_depth() {
        let mut vm = VM::new();
        let module = vm.create_module("audit", "top_level_host_drive");
        let closure = vm
            .compile_closure(module, "let f = Fiber(|| { Fiber.yield(42) })\nf.call()\n")
            .expect("fiber closure");
        let call_sym = vm.get_or_intern("call()");
        let method = vm.heap.alloc(Object::Method(Box::new(MethodObject::new_single(
            Signature::new(call_sym, SignatureKind::Method(0), 0),
            MethodKind::Closure(closure),
        ))));
        let value = vm
            .invoke_captured_method_with_selector_as(
                method,
                Value::obj(module),
                call_sym,
                &[],
                crate::typing::RuntimeTypeEnvironmentId::EMPTY,
                crate::typing::RuntimeConformanceEnvironmentId::EMPTY,
                (None, crate::method::RuntimeAccessOrigin::none()),
            )
            .expect("top-level host drive should allow fiber switching");
        assert_eq!(value, Value::int(42));
        assert_eq!(vm.native_reentry_depth, 0);
    }
}
