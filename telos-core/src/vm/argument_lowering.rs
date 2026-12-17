//! Typed slotwise lowering for a captured transforming invocation.
//!
//! The caller provides an ordinary, compiler-proved LowerArguments witness.
//! The VM supplies the source lane's T from the retained arm; neither the
//! mapper nor the actual value chooses T. All callbacks run on the VM control
//! stack so guest yields, failures and nested mediation need no host recursion.

use super::VM;
use super::control::{ControlDestination, ControlId, ControlPhase};
use crate::error::{RuntimeError, VmDriveResult};
use crate::heap::{InterceptionCall, InterceptionPayload, ObjRef, Object};
use crate::method::{ArgumentView, CallOutcome, FrozenMethodBinding, RuntimeAccessOrigin};
use crate::typing::overlay::{RuntimeOverlayTypeNode, RuntimeStaticArgument};
use crate::typing::{RuntimeConformanceEnvironmentId, RuntimeTypeEnvironmentId, RuntimeTypeRecipe, RuntimeTypeRef};
use crate::value::Value;
use std::sync::Arc;
use telos_common::range::SourceRange;
use telos_common::selector::Selector;
use telos_semantic::identity::{CallableId, DispatchSide};
use telos_type_meta::generic::{StableTypeParameterOwnerRef, StableTypeParameterRef};

#[derive(Clone, Debug)]
struct LoweringLane {
    source: RuntimeTypeRef,
    environment: RuntimeTypeEnvironmentId,
}

/// The complete state of one lowering traversal. No target is activated by
/// this control. Partial results are never published as a source product.
#[derive(Clone, Debug)]
pub struct ArgumentLoweringState {
    call: Arc<InterceptionCall>,
    mapper: Value,
    method: ObjRef,
    conformance: RuntimeConformanceEnvironmentId,
    lanes: Box<[LoweringLane]>,
    lowered: Vec<Value>,
}

impl ArgumentLoweringState {
    pub(super) fn trace_roots(&self, push: &mut impl FnMut(ObjRef)) {
        for value in std::iter::once(&self.mapper)
            .chain(std::iter::once(&self.call.target))
            .chain(self.call.arguments.iter())
            .chain(self.lowered.iter())
        {
            if let Some(object) = value.as_obj() {
                push(object);
            }
        }
        push(self.method);
        for handle in [
            self.call.arm,
            self.call.access_class,
            self.call.site_viewer_module,
            self.call.access_origin.module,
            self.call.access_origin.package,
        ]
        .into_iter()
        .flatten()
        {
            push(handle);
        }
    }
}

impl VM {
    /// Authenticate the receiver as the VM-owned transformation and retrieve
    /// its shared exposed/source call. Never reconstruct an arm from values.
    fn lowering_call(&mut self, receiver: Value) -> VmDriveResult<Arc<InterceptionCall>> {
        let ids = telos_semantic::core_surface::identity::DispatchUniverseIds::new();
        let class = self.resolve_declaration_class(&ids.transformation)?;
        let invalid = || RuntimeError::NotAllowed("lowered(using:) requires a VM-owned transformation".into());
        let Some(Object::Instance(instance)) = receiver.as_obj().and_then(|id| self.heap.try_get(id)) else {
            return Err(invalid().into());
        };
        if instance.class != class {
            return Err(invalid().into());
        }
        let [site, source] = &*instance.slots else {
            return Err(invalid().into());
        };
        let call = self.interception_argument_view(*site)?;
        let source_call = self.interception_call(*source, false)?;
        if call.exposed_arm_key.is_none() || !Arc::ptr_eq(&call, &source_call) {
            return Err(invalid().into());
        }
        if call.requires_lowering
            && !matches!(
                source.as_obj().and_then(|id| self.heap.try_get(id)),
                Some(Object::Interception(object)) if matches!(&object.payload,
                    InterceptionPayload::Invocation { source_view: true, .. })
            )
        {
            return Err(invalid().into());
        }
        Ok(call)
    }

    /// Ground the exact FA application from the authenticated call edge.
    /// Identity FA was historically kept as a Boolean; accept only the
    /// canonical identity lambda in that case, not an arbitrary equal result.
    fn lowering_identity_map(&self, map: RuntimeTypeRef) -> bool {
        use telos_type_meta::{scoped_type::ScopedTypeNode, type_node::TypeNode};
        let RuntimeTypeRef::Base { pool, node } = map else { return false };
        let Some(loaded) = self.typing_registry.get_pool(pool) else { return false };
        let Some(entry) = loaded.bundle.types.get(node.0 as usize) else {
            return false;
        };
        let TypeNode::TypeLambda(lambda) = &entry.form else { return false };
        lambda.parameter_kinds.len() == 1
            && matches!(
                loaded.bundle.scoped_types.get(lambda.body.0 as usize).map(|entry| &entry.form),
                Some(ScopedTypeNode::Bound { depth: 0, index: 0 })
            )
    }

    /// Resolve the mapper using the native callable's canonical generic
    /// evidence layout. The requirement is addressed by its trait identity,
    /// not by searching receiver methods or arbitrary populated slots.
    fn lowering_witness(
        &mut self,
        mapper: Value,
        call: &InterceptionCall,
        origin: RuntimeAccessOrigin,
    ) -> VmDriveResult<(crate::typing::RuntimeConformanceSlot, RuntimeTypeRef)> {
        let ids = telos_semantic::core_surface::identity::DispatchUniverseIds::new();
        let selector = Selector::try_decode_exact("lowered(using)").expect("canonical lowering selector");
        let callable = CallableId::new(ids.transformation, selector, DispatchSide::Instance);
        let missing = || RuntimeError::NotAllowed("lowered(using:) has no certified mapper evidence".into());
        let native = self.native_method_contexts.last().ok_or_else(missing)?;
        let (type_env, conf_env) = (native.type_environment, native.conformance_environment);
        let reference = self.typing_registry.method_semantics.get(native.method).ok_or_else(missing)?;
        let record = self
            .typing_registry
            .get_pool(reference.pool)
            .and_then(|pool| pool.bundle.callables.get(reference.record.0 as usize))
            .ok_or_else(missing)?;
        let stable = telos_semantic::metadata::stable_identity::to_stable_callable(&callable);
        if record.callable != stable {
            return Err(missing().into());
        }
        let telos_type_meta::identity::StableCallableOwnerRef::Declaration(owner) = &stable.owner else {
            return Err(missing().into());
        };
        let fa_parameter = StableTypeParameterRef {
            owner: StableTypeParameterOwnerRef::Declaration(owner.clone()),
            index: 1,
        };
        let map = self
            .runtime_type_environments
            .get(type_env)
            .and_then(|env| env.get(&fa_parameter))
            .ok_or_else(missing)?;
        let matches_map = match call.argument_map {
            Some(retained) => crate::typing::identity::equivalent(&self.runtime_typing_context, &self.typing_registry, retained, map),
            None => self.lowering_identity_map(map),
        };
        if !matches_map {
            return Err(RuntimeError::NotAllowed("lowering FA does not match the retained transformation".into()).into());
        }
        let snapshot = self
            .typing_registry
            .snapshot_for_pool(reference.pool)
            .filter(|snapshot| snapshot.callable_signatures.get(&callable).is_some())
            .or_else(|| {
                self.typing_registry
                    .semantic_snapshots()
                    .find(|snapshot| snapshot.callable_signatures.get(&callable).is_some())
            })
            .ok_or_else(missing)?;
        let layout = crate::modules::compile::callable_generic_evidence(snapshot, &callable)
            .map_err(|error| RuntimeError::Internal(format!("lowering evidence layout: {error}")))?;
        let mut slots = layout.layout().slots.iter().filter(|(key, _)| {
            key.conformance.trait_ref.declaration == ids.lower_arguments
                && key.requirement.owner == ids.lower_arguments
                && key.requirement.side == DispatchSide::Instance
                && key.requirement.selector.encode() == "lower(_)"
        });
        let Some((_, slot)) = slots.next() else { return Err(missing().into()) };
        if slots.next().is_some() {
            return Err(missing().into());
        }
        let witness = self.runtime_conformance_environments.slot(conf_env, *slot).ok_or_else(missing)?;
        if !witness.selection.as_ref().is_some_and(|selection| {
            selection.selector.encode() == "lower(_)" && matches!(selection.target, crate::chunk::ExecutableTraitSelectionTarget::Callable(_))
        }) {
            return Err(missing().into());
        }
        let mapper_type = self.current_native_generic_type(0).ok_or_else(missing)?;
        self.check_interception_value_as(mapper, mapper_type, origin)?;
        Ok((witness, map))
    }

    /// Preflight the mapper's exact selected callable and prepare one generic
    /// environment for each retained source lane. The mapper's parameter and
    /// result must agree with FA<T> and T before any callback can run.
    pub(crate) fn begin_argument_lowering(&mut self, receiver: Value, mapper: Value, receiver_index: usize) -> VmDriveResult<CallOutcome> {
        let call = self.lowering_call(receiver)?;
        let authority = self.current_native_caller_authority();
        let (witness, map) = self.lowering_witness(mapper, &call, authority.1)?;
        let world = self.capture_dispatch_world();
        let binding = self.dynamic_witness_override_in_world(&witness, mapper, &world);
        let FrozenMethodBinding::Direct(method) = binding else {
            return Err(RuntimeError::NotAllowed("lowering requires a single generic mapper callable".into()).into());
        };
        self.ensure_method_semantics(method)?;
        let parameters = crate::primitive::route_reflection::method_binder_parameters(self, method)
            .ok_or_else(|| RuntimeError::NotAllowed("lowering mapper has no generic T binder".into()))?;
        let [parameter] = parameters.as_slice() else {
            return Err(RuntimeError::NotAllowed("lowering mapper must bind exactly one T".into()).into());
        };
        let selector = Selector::try_decode_exact("lower(_)").expect("canonical mapper selector");
        let templates = crate::typing::arm_contract::argument_templates(self, method, &selector, 1, true)?
            .ok_or_else(|| RuntimeError::NotAllowed("lowering mapper has no exact parameter contract".into()))?;
        let [Some(input_template)] = templates.fixed.as_slice() else {
            return Err(RuntimeError::NotAllowed("lowering mapper must accept exactly one mapped value".into()).into());
        };
        let input_template = *input_template;
        let result_template = crate::primitive::route_reflection::arm_result_template(self, method)
            .ok_or_else(|| RuntimeError::NotAllowed("lowering mapper has no declared result contract".into()))?;
        let base_environment = self
            .runtime_type_environments
            .get(witness.type_environment)
            .cloned()
            .ok_or_else(|| RuntimeError::Internal("lowering mapper environment unavailable".into()))?;
        if call.argument_types.len() != call.arguments.len() {
            return Err(RuntimeError::Internal("lowering call has inconsistent lane counts".into()).into());
        }
        let mut lanes = Vec::with_capacity(call.arguments.len());
        for (&value, source) in call.arguments.iter().zip(call.argument_types.iter()) {
            let source = source.ok_or_else(|| RuntimeError::NotAllowed("lowering requires a reified source lane".into()))?;
            let environment = base_environment
                .with_binding_checked(parameter.clone(), source)
                .ok_or_else(|| RuntimeError::NotAllowed("lowering mapper already binds T differently".into()))?;
            let applied = self.runtime_typing_context.overlay.type_ref(RuntimeOverlayTypeNode::Applied {
                origin: map,
                arguments: Box::new([RuntimeStaticArgument::Term(source)]),
            });
            let ground = |vm: &mut VM, ty| {
                crate::typing::environment::instantiate_ground_type_recipe(
                    RuntimeTypeRecipe::Template(ty),
                    &environment,
                    &mut vm.runtime_typing_context,
                    &vm.typing_registry,
                )
                .ok_or_else(|| RuntimeError::NotAllowed("lowering cannot ground a lane contract".into()))
            };
            let exposed = ground(self, applied)?;
            let input = ground(self, input_template)?;
            let result = ground(self, result_template)?;
            let equivalent = |a, b| crate::typing::identity::equivalent(&self.runtime_typing_context, &self.typing_registry, a, b);
            if !equivalent(input, exposed) || !equivalent(result, source) {
                return Err(RuntimeError::NotAllowed("lowering mapper does not implement the retained lane contract".into()).into());
            }
            self.check_interception_value_as(value, exposed, call.access_origin)?;
            lanes.push(LoweringLane {
                source,
                environment: self.runtime_type_environments.intern(environment),
            });
        }
        let state = ArgumentLoweringState {
            call,
            mapper,
            method,
            conformance: witness.conformance_environment,
            lanes: lanes.into_boxed_slice(),
            lowered: Vec::new(),
        };
        let id = self.control_stack.push(
            self.frames.last().and_then(|frame| frame.home_frame_token),
            receiver_index,
            self.frames.len(),
            authority,
            SourceRange::default(),
            ControlDestination::StackOperand { target_index: receiver_index },
            ControlPhase::ArgumentLowering(Box::new(state)),
        );
        self.advance_argument_lowering(id, None)
    }

    /// Resume after one mapper return (or start at the first lane). The state
    /// remains rooted on the control stack across allocations and guest code.
    /// Synchronous mapper activations use the same loop without host recursion.
    pub(super) fn advance_argument_lowering(&mut self, id: ControlId, mut returned: Option<Value>) -> VmDriveResult<CallOutcome> {
        let result = (|| {
            loop {
                let control = self
                    .control_stack
                    .top()
                    .filter(|control| control.id == id)
                    .ok_or_else(|| RuntimeError::Internal("lowering control is not active".into()))?;
                let ControlPhase::ArgumentLowering(state) = &control.phase else {
                    return Err(RuntimeError::Internal("lowering control has wrong phase".into()).into());
                };
                let base = control.stack_base;
                let authority = control.caller_authority;
                if let Some(value) = returned.take() {
                    let expected = state
                        .lanes
                        .get(state.lowered.len())
                        .ok_or_else(|| RuntimeError::Internal("extra mapper return".into()))?
                        .source;
                    let origin = state.call.access_origin;
                    self.stack.truncate(base);
                    self.stack.push(value);
                    self.check_interception_value_as(value, expected, origin)?;
                    let Some(ControlPhase::ArgumentLowering(state)) = self.control_stack.top_mut().map(|control| &mut control.phase) else {
                        return Err(RuntimeError::Internal("lowering control disappeared".into()).into());
                    };
                    state.lowered.push(value);
                    continue;
                }
                let index = state.lowered.len();
                let Some(lane) = state.lanes.get(index) else {
                    let selector = state.call.selector;
                    let values = state.lowered.clone();
                    let product = self.message_argument_pack(selector, &values)?;
                    self.discard_control(id);
                    return Ok(CallOutcome::Returned(product));
                };
                let environment = lane.environment;
                let (mapper, method, conformance, value) = (state.mapper, state.method, state.conformance, state.call.arguments[index]);
                let selector = self.heap.method(method).signature.selector;
                let layout = self.invocation_layout_for_selector(selector, 1)?;
                self.stack.truncate(base);
                self.stack.push(mapper);
                self.stack.push(value);
                let view = ArgumentView::from_layout(base, layout, authority.0, authority.1);
                match self.activate_captured_method_as_with_environment(mapper, method, view, SourceRange::default(), environment, conformance)? {
                    CallOutcome::Returned(value) => returned = Some(value),
                    // This native operation owns the traversal control. A
                    // checked caller result belongs to the complete product,
                    // not to the current mapper callback's single-lane frame.
                    CallOutcome::EnteredFrame | CallOutcome::EnteredControl => {
                        return Ok(CallOutcome::EnteredControl);
                    }
                    CallOutcome::SwitchedFiber => return Ok(CallOutcome::SwitchedFiber),
                }
            }
        })();
        if result.is_err() {
            self.discard_control(id);
        }
        result
    }
}
