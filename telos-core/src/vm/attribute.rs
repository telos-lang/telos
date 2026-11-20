//! Runtime access to compiler-reserved attribute layout slots.
//!
//! Hidden slots are not fields: they have no source selector or field identity.
//! The compiler fixes their physical offset in ClassLayout, keyed by the exact
//! attribute application plus its application-local key. Runtime consumers
//! (implementation wrappers and declaration mediators) must carry the issuing
//! AttributeApplicationId separately from the opaque LayoutSlot value, whose
//! payload contains only the local key.
//!
//! These helpers intentionally expose no reflective offset API. They are the
//! VM-private capability boundary for attribute invocation frames.

use std::sync::Arc;

use crate::error::{PhResult, RuntimeError, VmDriveResult};
use crate::frame::CheckedReturnBoundary;
use crate::heap::{ClassId, ObjRef, Object, is_strict_subclass};
use crate::interner::Symbol;
use crate::method::{CallOutcome, MethodKind, RuntimeAttributeChainBody};
use crate::modules::semantic_lowering::AttributeProtocolWitnessLoweringSpec;
use crate::typing::{RuntimeConformanceEnvironmentId, RuntimeConformanceSlot, RuntimeTypeEnvironmentId, RuntimeTypeRecipe, RuntimeTypeRef};
use crate::value::Value;
use telos_common::range::SourceRange;
use telos_semantic::attribute_analysis::AttributeApplicationId;
use telos_semantic::attribute_context::WrapperFrame;

use super::{ClassKey, VM};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) struct ResolvedHiddenAttributeSlot {
    pub(crate) declaring_class: ClassId,
    pub(crate) slot: u16,
}

impl VM {
    /// Resolves one compiler-reserved hidden slot without observing ordinary
    /// field names or walking runtime attributes.
    ///
    /// Attribute slot ownership is the pair (application, key). The source
    /// ClassLayout is the only physical-offset authority.
    pub(crate) fn resolve_hidden_attribute_slot(&self, application: &AttributeApplicationId, key: &str) -> Result<ResolvedHiddenAttributeSlot, RuntimeError> {
        let owner = application
            .owner
            .declaration()
            .ok_or_else(|| RuntimeError::Internal("attribute hidden slot application has no nominal declaration owner".into()))?;
        let module = self
            .module_registry
            .get(&owner.module)
            .map(|record| record.object)
            .ok_or_else(|| RuntimeError::Internal(format!("attribute hidden slot owner module {} is not materialized", owner.module)))?;
        let name = self
            .interner
            .find(owner.name.as_ref())
            .ok_or_else(|| RuntimeError::Internal(format!("attribute hidden slot owner class {} has no interned name", owner.name)))?;
        let class_key = ClassKey { module, name };
        let declaring_class = self
            .classes
            .get(&class_key)
            .copied()
            .ok_or_else(|| RuntimeError::Internal(format!("attribute hidden slot owner class {} is not materialized", owner.name)))?;
        let layout = self
            .field_layouts
            .get(&class_key)
            .ok_or_else(|| RuntimeError::Internal(format!("attribute hidden slot owner class {} has no physical layout", owner.name)))?;
        let slot = layout
            .hidden_attribute_slots
            .iter()
            .find_map(|((candidate, candidate_key), slot)| (candidate == application && candidate_key.as_ref() == key).then_some(*slot))
            .ok_or_else(|| RuntimeError::Internal(format!("attribute application @{} has no reserved hidden slot {:?}", application.name, key)))?;
        Ok(ResolvedHiddenAttributeSlot { declaring_class, slot })
    }

    /// Validates that receiver is an instance of the slot's declaring class
    /// (or a strict subclass whose inherited prefix preserves the offset).
    fn validate_hidden_attribute_receiver(&self, receiver: Value, resolved: ResolvedHiddenAttributeSlot) -> Result<crate::heap::ObjRef, RuntimeError> {
        let object = receiver
            .as_obj()
            .ok_or_else(|| RuntimeError::Internal("attribute hidden slot receiver is not an object instance".into()))?;
        let instance = self
            .heap
            .as_instance(object)
            .ok_or_else(|| RuntimeError::Internal("attribute hidden slot receiver is not an InstanceObject".into()))?;
        if instance.class != resolved.declaring_class && !is_strict_subclass(&self.heap, instance.class, resolved.declaring_class) {
            return Err(RuntimeError::Internal(
                "attribute hidden slot receiver does not belong to the declaring class hierarchy".into(),
            ));
        }
        if usize::from(resolved.slot) >= instance.slots.len() {
            return Err(RuntimeError::Internal("attribute hidden slot offset is outside the receiver layout".into()));
        }
        Ok(object)
    }

    /// Reads the raw VM value of one hidden slot.
    ///
    /// Raw absence is deliberately not projected through ordinary field
    /// semantics: hidden-state initialization policy belongs to the attribute
    /// runtime frame, not to Object field reflection.
    pub(crate) fn read_hidden_attribute_slot(&self, receiver: Value, application: &AttributeApplicationId, key: &str) -> Result<Value, RuntimeError> {
        let resolved = self.resolve_hidden_attribute_slot(application, key)?;
        let object = self.validate_hidden_attribute_receiver(receiver, resolved)?;
        Ok(self
            .heap
            .as_instance(object)
            .and_then(|instance| instance.slots.get(usize::from(resolved.slot)).copied())
            .ok_or_else(|| RuntimeError::Internal("validated attribute hidden slot became unavailable".into()))?)
    }

    /// Writes one raw VM value into an attribute-owned hidden slot.
    pub(crate) fn write_hidden_attribute_slot(
        &mut self,
        receiver: Value,
        application: &AttributeApplicationId,
        key: &str,
        value: Value,
    ) -> Result<(), RuntimeError> {
        let resolved = self.resolve_hidden_attribute_slot(application, key)?;
        let object = self.validate_hidden_attribute_receiver(receiver, resolved)?;
        let slot = self
            .heap
            .instance_mut(object)
            .slots
            .get_mut(usize::from(resolved.slot))
            .ok_or_else(|| RuntimeError::Internal("validated attribute hidden slot became unavailable".into()))?;
        *slot = value;
        Ok(())
    }
}

impl VM {
    /// Materializes and caches the frozen attribute chain attached to one exact
    /// method. Every heap value is temporarily rooted until the complete chain
    /// is committed to the MethodObject.
    pub(crate) fn ensure_method_attribute_chain_ready(
        &mut self,
        method: crate::heap::ObjRef,
    ) -> crate::error::PhResult<Option<std::sync::Arc<crate::method::RuntimeAttributeChain>>> {
        use crate::method::{MethodAttributeChain, RuntimeAttributeChain, RuntimeAttributeChainBody, RuntimeAttributeMediator};
        use crate::modules::semantic_lowering::AttributeChainBodyLoweringSpec;

        let pending = match self.heap.method(method).attribute_chain.as_ref() {
            None => return Ok(None),
            Some(MethodAttributeChain::Ready(chain)) => return Ok(Some(std::sync::Arc::clone(chain))),
            Some(MethodAttributeChain::Pending(plan)) => std::sync::Arc::clone(plan),
        };

        let root_depth = self.temp_root_depth();
        let staged = (|| -> crate::error::PhResult<RuntimeAttributeChain> {
            let mut mediators = Vec::new();
            mediators.try_reserve_exact(pending.mediators.len()).map_err(|_| RuntimeError::ResourceLimit)?;
            for mediator in pending.mediators.iter() {
                let owner = format!("attribute mediator @{} for {}", mediator.application.name, pending.target.selector.encode());
                let value = self.materialize_runtime_descriptor(&mediator.value, &owner)?;
                mediators.push(RuntimeAttributeMediator {
                    application: mediator.application.clone(),
                    range: mediator.range,
                    tier: mediator.tier,
                    frame: mediator.frame,
                    value,
                    witness: mediator.witness.clone(),
                });
            }

            let body = match &pending.body {
                AttributeChainBodyLoweringSpec::Declared => RuntimeAttributeChainBody::Declared,
                AttributeChainBodyLoweringSpec::Provided {
                    application,
                    range,
                    frame,
                    body,
                    witness,
                    ..
                } => {
                    let owner = format!("attribute provided body @{} for {}", application.name, pending.target.selector.encode());
                    RuntimeAttributeChainBody::Provided {
                        application: application.clone(),
                        range: *range,
                        frame: *frame,
                        value: self.materialize_runtime_descriptor(body, &owner)?,
                        witness: witness.clone(),
                    }
                }
            };
            Ok(RuntimeAttributeChain {
                target: pending.target.clone(),
                mediators: mediators.into_boxed_slice(),
                body,
            })
        })();

        match staged {
            Ok(chain) => {
                let chain = std::sync::Arc::new(chain);
                self.heap.method_mut(method).attribute_chain = Some(MethodAttributeChain::Ready(std::sync::Arc::clone(&chain)));
                self.truncate_temp_roots(root_depth);
                Ok(Some(chain))
            }
            Err(error) => {
                self.truncate_temp_roots(root_depth);
                Err(error)
            }
        }
    }
}

#[derive(Debug)]
struct AttributeImplementationStage {
    frame: WrapperFrame,
    value: Value,
    witness: RuntimeConformanceSlot,
    frame_type: RuntimeTypeRef,
}

/// One selected declaration activation. Each invocation capability retains
/// this immutable call and the index at which its continuation starts.
#[derive(Debug)]
struct AttributeImplementationCall {
    method: ObjRef,
    receiver: Value,
    selector: Symbol,
    source_range: SourceRange,
    type_environment: RuntimeTypeEnvironmentId,
    conformance_environment: RuntimeConformanceEnvironmentId,
    mediators: Box<[AttributeImplementationStage]>,
    provider: Option<AttributeImplementationStage>,
}

/// Compiler-issued runtime handle to one attribute-owned hidden layout slot.
#[derive(Debug)]
pub struct AttributeLayoutSlotObject {
    pub(crate) class: ClassId,
    pub(crate) application: AttributeApplicationId,
    pub(crate) key: Box<str>,
}

/// Heap-owned implementation or provider frame. The frame retains the exact
/// arguments for this stage, including replacements passed by an outer stage.
#[derive(Debug)]
pub struct AttributeInvocationObject {
    pub(crate) class: ClassId,
    call: Arc<AttributeImplementationCall>,
    arguments: Arc<[Value]>,
    exposed_arguments: Option<Value>,
    continuation: Option<(usize, WrapperFrame, Option<RuntimeTypeRef>)>,
}

impl AttributeInvocationObject {
    pub(crate) fn trace_handles(&self, push: &mut impl FnMut(ObjRef)) {
        push(self.class);
        push(self.call.method);
        if let Some(receiver) = self.call.receiver.gc_obj_ref() {
            push(receiver);
        }
        for value in self.arguments.iter().copied().chain(self.exposed_arguments) {
            if let Some(object) = value.gc_obj_ref() {
                push(object);
            }
        }
        for stage in self.call.mediators.iter().chain(self.call.provider.iter()) {
            if let Some(object) = stage.value.gc_obj_ref() {
                push(object);
            }
            for method in stage.witness.handles() {
                push(method);
            }
        }
    }
}

impl VM {
    pub(crate) fn mark_attribute_capability_class(&mut self, module: ObjRef, name: &str, class: ClassId) {
        use telos_native_meta::UniverseKey;
        let Some(
            key @ (UniverseKey::ImplementationInvocation
            | UniverseKey::GetterImplementationInvocation
            | UniverseKey::SetterImplementationInvocation
            | UniverseKey::DerivedInvocation
            | UniverseKey::DerivedGetterInvocation
            | UniverseKey::LayoutSlot
            | UniverseKey::StorageCell),
        ) = UniverseKey::from_name(name)
        else {
            return;
        };
        if Self::canonical_universe_module_id(key).is_ok_and(|canonical| self.heap.module(module).id == canonical) {
            self.heap.class_mut(class).native_repr = true;
        }
    }

    #[allow(clippy::too_many_arguments)]
    pub(super) fn enter_method_attribute_chain(
        &mut self,
        method: ObjRef,
        receiver_index: usize,
        selector: Symbol,
        source_range: SourceRange,
        type_environment: RuntimeTypeEnvironmentId,
        conformance_environment: RuntimeConformanceEnvironmentId,
        checked_return: Option<CheckedReturnBoundary>,
    ) -> VmDriveResult<()> {
        let receiver = self.stack[receiver_index];
        let target = self.heap.method(method);
        if target.signature.rest.is_some() || !matches!(target.kind, MethodKind::Closure(_) | MethodKind::AttributeProvided) {
            return Err(RuntimeError::Internal("attribute chain requires a fixed-shape source method".into()).into());
        }
        if !self.method_receiver_nominally_compatible(method, receiver) {
            return Err(RuntimeError::NotAllowed("an attributed method requires its nominal receiver".into()).into());
        }

        let provider_backed = matches!(target.kind, MethodKind::AttributeProvided);
        let capture = self.capture_dispatch_world_for_send_site(source_range);
        let chain = self
            .ensure_method_attribute_chain_ready(method)?
            .ok_or_else(|| RuntimeError::Internal("selected method has no attribute chain".into()))?;
        if chain.target.side.is_class() {
            return Err(RuntimeError::NotAllowed("attribute implementation frames require a nominal instance receiver".into()).into());
        }
        if provider_backed != matches!(chain.body, RuntimeAttributeChainBody::Provided { .. }) {
            return Err(RuntimeError::Internal("attribute chain body disagrees with its selected source method".into()).into());
        }
        let type_environment = self.attribute_call_type_environment(receiver, type_environment);
        let mut mediators = Vec::with_capacity(chain.mediators.len());
        for mediator in &chain.mediators {
            if mediator.tier != crate::compiler::attribute_plan::MediationTier::Implementation {
                return Err(RuntimeError::Internal("dynamic declaration mediation is unavailable".into()).into());
            }
            mediators.push(self.materialize_attribute_stage(
                mediator.frame,
                mediator.value,
                &mediator.witness,
                type_environment,
                conformance_environment,
                &capture,
            )?);
        }
        let provider = match &chain.body {
            RuntimeAttributeChainBody::Declared => None,
            RuntimeAttributeChainBody::Provided { frame, value, witness, .. } => {
                Some(self.materialize_attribute_stage(*frame, *value, witness, type_environment, conformance_environment, &capture)?)
            }
        };
        let call = Arc::new(AttributeImplementationCall {
            method,
            receiver,
            selector,
            source_range,
            type_environment,
            conformance_environment,
            mediators: mediators.into_boxed_slice(),
            provider,
        });
        let arguments = Arc::from(&self.stack[receiver_index + 1..]);
        self.enter_attribute_implementation(receiver_index, call, arguments, 0, checked_return)?;
        Ok(())
    }

    fn attribute_call_type_environment(&mut self, receiver: Value, base: RuntimeTypeEnvironmentId) -> RuntimeTypeEnvironmentId {
        let receiver_type = crate::typing::reify::runtime_type_of_value(self, receiver);
        let Some(args) = crate::typing::inspect::arguments(&self.runtime_typing_context, &self.typing_registry, receiver_type) else {
            return base;
        };
        if args.is_empty() {
            return base;
        }
        let Some(origin_class) = crate::typing::inspect::nominal_origin_class(&self.runtime_typing_context, &self.typing_registry, receiver_type) else {
            return base;
        };
        let Some(decl_ref) = self.typing_registry.declaration_for_nominal(origin_class).cloned() else {
            return base;
        };
        let mut env = self
            .runtime_type_environments
            .get(base)
            .cloned()
            .unwrap_or_else(|| crate::typing::RuntimeTypeEnvironment::new(Vec::new()));
        let mut changed = false;
        for (index, arg) in args.iter().copied().enumerate() {
            let Ok(index) = u32::try_from(index) else { break };
            let param = telos_type_meta::generic::StableTypeParameterRef {
                owner: telos_type_meta::generic::StableTypeParameterOwnerRef::Declaration(decl_ref.clone()),
                index,
            };
            if env.get(&param).is_none()
                && let Some(next) = env.with_binding_checked(param, arg)
            {
                env = next;
                changed = true;
            }
        }
        if changed { self.runtime_type_environments.intern(env) } else { base }
    }

    fn materialize_attribute_stage(
        &mut self,
        frame: WrapperFrame,
        value: Value,
        witness: &AttributeProtocolWitnessLoweringSpec,
        type_environment: RuntimeTypeEnvironmentId,
        conformance_environment: RuntimeConformanceEnvironmentId,
        capture: &super::send::DispatchWorldCapture,
    ) -> PhResult<AttributeImplementationStage> {
        let witness = self
            .materialize_single_conformance_slot_against(&witness.recipe, type_environment, conformance_environment, capture)?
            .ok_or_else(|| RuntimeError::Internal("attribute witness is missing from the target conformance environment".into()))?;
        let method = witness.method;
        if witness.route_arms.is_some() || !matches!(self.heap.method(method).kind, MethodKind::Closure(_)) {
            return Err(RuntimeError::Internal("attribute protocol witness must name an exact source method".into()).into());
        }
        self.ensure_method_semantics(method)?;
        let templates = crate::primitive::route_reflection::arm_templates(self, method);
        let [(0, template)] = templates.as_slice() else {
            return Err(RuntimeError::Internal("attribute witness has no published invocation parameter".into()).into());
        };
        let environment = self
            .runtime_type_environments
            .get(witness.type_environment)
            .ok_or_else(|| RuntimeError::Internal("attribute witness type environment is unavailable".into()))?;
        let frame_type = crate::typing::instantiate_ground_type_recipe(
            RuntimeTypeRecipe::Template(*template),
            environment,
            &mut self.runtime_typing_context,
            &self.typing_registry,
        )
        .ok_or_else(|| RuntimeError::Internal("attribute witness invocation parameter is not ground".into()))?;
        Ok(AttributeImplementationStage {
            frame,
            value,
            witness,
            frame_type,
        })
    }

    fn enter_attribute_implementation(
        &mut self,
        receiver_index: usize,
        call: Arc<AttributeImplementationCall>,
        arguments: Arc<[Value]>,
        cursor: usize,
        checked_return: Option<CheckedReturnBoundary>,
    ) -> VmDriveResult<CallOutcome> {
        let (stage, provider) = match call.mediators.get(cursor) {
            Some(stage) => (stage, false),
            None => match &call.provider {
                Some(stage) => (stage, true),
                None => {
                    let MethodKind::Closure(closure) = self.heap.method(call.method).kind else {
                        return Err(RuntimeError::Internal("attribute base body is not a source method".into()).into());
                    };
                    self.stack.truncate(receiver_index);
                    self.stack.push(call.receiver);
                    self.stack.extend_from_slice(&arguments);
                    self.activate_method_closure(
                        call.receiver,
                        closure,
                        receiver_index,
                        call.source_range,
                        call.type_environment,
                        call.conformance_environment,
                        checked_return,
                    )?;
                    return Ok(CallOutcome::EnteredFrame);
                }
            },
        };
        let key = attribute_frame_key(stage.frame, provider)?;
        let class = self.attribute_frame_class(key)?;
        if crate::typing::inspect::nominal_origin_class(&self.runtime_typing_context, &self.typing_registry, stage.frame_type) != Some(class) {
            return Err(RuntimeError::Internal("attribute witness frame has the wrong nominal type".into()).into());
        }
        let exposed_arguments = match stage.frame {
            WrapperFrame::Callable => Some(self.message_argument_pack(call.selector, &arguments)?),
            WrapperFrame::Getter if arguments.is_empty() => None,
            WrapperFrame::Setter if arguments.len() == 1 => Some(arguments[0]),
            _ => return Err(RuntimeError::Internal("attribute accessor invocation has unexpected argument lanes".into()).into()),
        };
        let replacement_type = match stage.frame {
            WrapperFrame::Getter => None,
            WrapperFrame::Callable | WrapperFrame::Setter => {
                let indices = crate::typing::inspect::arguments(&self.runtime_typing_context, &self.typing_registry, stage.frame_type)
                    .ok_or_else(|| RuntimeError::Internal("attribute witness frame has no applied type arguments".into()))?;
                Some(
                    *indices
                        .get(1)
                        .ok_or_else(|| RuntimeError::Internal("attribute witness frame has no argument type index".into()))?,
                )
            }
        };
        let frame = Value::obj(self.heap.alloc(Object::AttributeInvocation(Box::new(AttributeInvocationObject {
            class,
            call: Arc::clone(&call),
            arguments,
            exposed_arguments,
            continuation: (!provider).then_some((cursor + 1, stage.frame, replacement_type)),
        }))));
        self.retain_value_runtime_type(frame, stage.frame_type);
        let MethodKind::Closure(closure) = self.heap.method(stage.witness.method).kind else {
            return Err(RuntimeError::Internal("attribute protocol witness ceased to be a source method".into()).into());
        };
        // The checked recipe is the authority for this exact witness. Its
        // receiver and VM-created frame now replace the caller's send window.
        self.stack.truncate(receiver_index);
        self.stack.push(stage.value);
        self.stack.push(frame);
        self.activate_method_closure(
            stage.value,
            closure,
            receiver_index,
            call.source_range,
            stage.witness.type_environment,
            stage.witness.conformance_environment,
            checked_return,
        )?;
        Ok(CallOutcome::EnteredFrame)
    }

    fn attribute_frame_class(&self, key: telos_native_meta::UniverseKey) -> Result<ClassId, RuntimeError> {
        let owner = Self::canonical_universe_module_id(key).map_err(|error| RuntimeError::Internal(error.to_string()))?;
        let module = self.module_registry.get(&owner).map(|record| record.object);
        let name = self.interner.find(key.name());
        module
            .zip(name)
            .and_then(|(module, name)| self.classes.get(&ClassKey { module, name }).copied())
            .ok_or_else(|| RuntimeError::Internal(format!("attribute invocation class {} is unavailable", key.name())))
    }

    pub(crate) fn attribute_layout_slot_class_ready(&self) -> bool {
        self.attribute_frame_class(telos_native_meta::UniverseKey::LayoutSlot).is_ok()
    }

    pub(crate) fn materialize_attribute_layout_slot(&mut self, application: &AttributeApplicationId, key: &str) -> PhResult<Value> {
        let class = self.attribute_frame_class(telos_native_meta::UniverseKey::LayoutSlot)?;
        Ok(Value::obj(self.heap.alloc(Object::AttributeLayoutSlot(Box::new(AttributeLayoutSlotObject {
            class,
            application: application.clone(),
            key: key.into(),
        })))))
    }

    fn attribute_layout_slot(&self, value: Value) -> Result<&AttributeLayoutSlotObject, RuntimeError> {
        match value.as_obj().and_then(|object| self.heap.try_get(object)) {
            Some(Object::AttributeLayoutSlot(slot)) => Ok(slot),
            _ => Err(RuntimeError::Type {
                expected: "layout slot",
                found: value.type_name(),
            }),
        }
    }

    pub(crate) fn attribute_layout_slot_get(&self, slot: Value, receiver: Value) -> PhResult<Value> {
        let slot = self.attribute_layout_slot(slot)?;
        let value = self.read_hidden_attribute_slot(receiver, &slot.application, &slot.key)?;
        if value.is_uninitialized_binding() {
            return Err(RuntimeError::NotAllowed(format!("layout slot {:?} read before initialization", slot.key)).into());
        }
        Ok(value)
    }

    pub(crate) fn attribute_layout_slot_set(&mut self, slot: Value, receiver: Value, value: Value) -> PhResult<Value> {
        self.write_attribute_layout_slot(slot, receiver, value)?;
        Ok(Value::unit())
    }

    pub(crate) fn write_attribute_layout_slot(&mut self, slot: Value, receiver: Value, value: Value) -> Result<(), RuntimeError> {
        let (application, key) = {
            let slot = self.attribute_layout_slot(slot)?;
            (slot.application.clone(), slot.key.clone())
        };
        self.write_hidden_attribute_slot(receiver, &application, &key, value)
    }

    pub(crate) fn attribute_layout_slot_get_or_init(
        &mut self,
        slot: Value,
        args: crate::method::ArgumentView,
    ) -> VmDriveResult<CallOutcome> {
        let receiver = args.positional(self, 0).ok_or_else(|| RuntimeError::Arity {
            signature: "LayoutSlot.getOrInit",
            expected: 2,
            found: args.physical_arity(),
        })?;
        let initializer = args.positional(self, 1).ok_or_else(|| RuntimeError::Arity {
            signature: "LayoutSlot.getOrInit",
            expected: 2,
            found: args.physical_arity(),
        })?;
        let (application, key) = {
            let slot_obj = self.attribute_layout_slot(slot)?;
            (slot_obj.application.clone(), slot_obj.key.clone())
        };
        let current = self.read_hidden_attribute_slot(receiver, &application, &key)?;
        if !current.is_uninitialized_binding() {
            return Ok(CallOutcome::Returned(current));
        }
        let receiver_idx = args.receiver_index();
        let callback_floor = self.frames.len();
        let owner = self.frames.last().and_then(|frame| frame.home_frame_token);
        let caller_auth = args.caller_authority();
        let source_range = SourceRange::default();
        self.control_stack.push(
            owner,
            receiver_idx,
            callback_floor,
            caller_auth,
            source_range,
            crate::vm::control::ControlDestination::StackOperand { target_index: receiver_idx },
            crate::vm::control::ControlPhase::AttributeLayoutSlotInit { slot, receiver },
        );
        self.stack[receiver_idx] = initializer;
        self.stack.truncate(receiver_idx + 1);
        let layout = crate::method::InvocationLayout::ordinary(0, Box::new([]));
        let view = crate::method::ArgumentView::from_layout(receiver_idx, layout, caller_auth.0, caller_auth.1);
        self.activate_function(initializer, view, source_range)
    }

    fn attribute_invocation(&self, value: Value) -> Result<&AttributeInvocationObject, RuntimeError> {
        match value.as_obj().and_then(|object| self.heap.try_get(object)) {
            Some(Object::AttributeInvocation(invocation)) => Ok(invocation),
            _ => Err(RuntimeError::Type {
                expected: "attribute invocation",
                found: value.type_name(),
            }),
        }
    }

    pub(crate) fn attribute_invocation_receiver(&self, value: Value) -> PhResult<Value> {
        Ok(self.attribute_invocation(value)?.call.receiver)
    }

    pub(crate) fn attribute_invocation_arguments(&self, value: Value) -> PhResult<Value> {
        self.attribute_invocation(value)?
            .exposed_arguments
            .ok_or_else(|| RuntimeError::Internal("attribute invocation has no exposed argument value".into()).into())
    }

    pub(crate) fn resume_attribute_implementation(&mut self, receiver_index: usize, value: Value, replacement: Option<Value>) -> VmDriveResult<CallOutcome> {
        let invocation = self.attribute_invocation(value)?;
        let call = Arc::clone(&invocation.call);
        let (cursor, frame, replacement_type) = invocation
            .continuation
            .ok_or_else(|| RuntimeError::NotAllowed("a provided body has no attribute continuation".into()))?;
        let arguments = match replacement {
            None => Arc::clone(&invocation.arguments),
            Some(replacement) => {
                let expected = replacement_type.ok_or_else(|| RuntimeError::NotAllowed("a getter continuation takes no arguments".into()))?;
                let module = self.heap.method(call.method).origin.module.map(|module| self.heap.module(module).id.clone());
                let membership = crate::typing::membership::reflected_value_membership_with_viewer(self, replacement, expected, module.as_ref());
                if membership != crate::typing::membership::ReflectedMembership::Member {
                    return Err(RuntimeError::Message("replacement does not satisfy the selected attribute invocation's argument type".into()).into());
                }
                match frame {
                    WrapperFrame::Callable => Arc::from(self.selector_pack_arguments(call.selector, replacement)?),
                    WrapperFrame::Setter => Arc::from([replacement]),
                    WrapperFrame::Getter => unreachable!("getter was rejected above"),
                }
            }
        };
        self.enter_attribute_implementation(receiver_index, call, arguments, cursor, None)
    }
}

fn attribute_frame_key(frame: WrapperFrame, provider: bool) -> Result<telos_native_meta::UniverseKey, RuntimeError> {
    use telos_native_meta::UniverseKey;
    match (frame, provider) {
        (WrapperFrame::Callable, false) => Ok(UniverseKey::ImplementationInvocation),
        (WrapperFrame::Getter, false) => Ok(UniverseKey::GetterImplementationInvocation),
        (WrapperFrame::Setter, false) => Ok(UniverseKey::SetterImplementationInvocation),
        (WrapperFrame::Callable, true) => Ok(UniverseKey::DerivedInvocation),
        (WrapperFrame::Getter, true) => Ok(UniverseKey::DerivedGetterInvocation),
        (WrapperFrame::Setter, true) => Err(RuntimeError::Internal("setter declarations do not have attribute providers".into())),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::bytecode::Bytecode;
    use crate::callable::Callable;
    use crate::chunk::Chunk;
    use crate::heap::{ClosureObject, ModuleKind};
    use crate::method::{MethodObject, PrimitiveFn, SignatureKind};
    use crate::parameters::ParameterShape;
    use crate::typing::inspect::nominal_overlay;
    use std::rc::Rc;
    use telos_native_meta::UniverseKey;

    fn witness(vm: &mut VM, module: ObjRef, frame_class: ClassId, constants: Vec<Value>, code: &[Bytecode]) -> AttributeImplementationStage {
        let selector = vm.interner.intern("invoke(_)");
        let mut chunk = Chunk::new();
        chunk.constants = constants;
        for instruction in code {
            chunk.add_instruction(*instruction, SourceRange::new(0, 0));
        }
        let closure = vm.heap.alloc(Object::Closure(Box::new(ClosureObject {
            callable: Rc::new(Callable {
                chunk,
                max_slots: 3,
                num_upvalues: 0,
                upvalues: Vec::new(),
                arity: 1,
                parameter_shape: ParameterShape::closure(1, false),
                name_sym: selector,
                local_names: Vec::new(),
            }),
            module,
            upvalues: Vec::new(),
            lexical_class: None,
            super_anchor: None,
            foreign_receiver_guard: None,
            needs_intrinsic_context: false,
            intrinsic_context: None,
        })));
        let method = vm.heap.alloc(Object::Method(Box::new(MethodObject::new_single_positional(
            selector,
            SignatureKind::Method(1),
            MethodKind::Closure(closure),
        ))));
        AttributeImplementationStage {
            frame: WrapperFrame::Getter,
            value: Value::int(0),
            witness: RuntimeConformanceSlot::direct(method, RuntimeTypeEnvironmentId::EMPTY, RuntimeConformanceEnvironmentId::EMPTY),
            frame_type: nominal_overlay(&mut vm.runtime_typing_context, frame_class),
        }
    }

    #[test]
    fn escaped_attribute_invocation_repeats_its_next_witness_and_reaches_provider() {
        let mut vm = VM::new_kernel();
        let key = UniverseKey::GetterImplementationInvocation;
        let owner = VM::canonical_universe_module_id(key).unwrap();
        let module = vm.create_module_with_id(owner, ModuleKind::Module, "attribute", "attribute");
        let object_class = vm.universe.classes.object_class;
        let invocation_class = vm.create_class(module, key.name(), Some(object_class));
        let provider_class = vm.create_class(module, UniverseKey::DerivedGetterInvocation.name(), Some(object_class));

        let proceed = vm.interner.intern("proceed()");
        let proceed_method = vm.heap.alloc(Object::Method(Box::new(MethodObject::new_single_positional(
            proceed,
            SignatureKind::Method(0),
            MethodKind::Primitive(PrimitiveFn::Shape(crate::primitive::attribute_capability::getter_proceed)),
        ))));
        vm.install_method_binding(invocation_class, proceed, proceed_method).unwrap();

        let outer = witness(&mut vm, module, invocation_class, vec![], &[Bytecode::GetLocal(1), Bytecode::Return]);
        let inner = witness(
            &mut vm,
            module,
            invocation_class,
            vec![Value::symbol(proceed)],
            &[Bytecode::GetLocal(1), Bytecode::Invoke(0, 0), Bytecode::Return],
        );
        let expected_inner = match vm.heap.method(inner.witness.method).kind {
            MethodKind::Closure(closure) => closure,
            _ => unreachable!(),
        };
        let provider = witness(
            &mut vm,
            module,
            provider_class,
            vec![Value::int(42)],
            &[Bytecode::Constant(0), Bytecode::Return],
        );
        let selector = vm.interner.intern("count");
        let method = vm.heap.alloc(Object::Method(Box::new(MethodObject::new_single_positional(
            selector,
            SignatureKind::Getter,
            MethodKind::AttributeProvided,
        ))));
        let call = Arc::new(AttributeImplementationCall {
            method,
            receiver: Value::int(17),
            selector,
            source_range: SourceRange::new(0, 0),
            type_environment: RuntimeTypeEnvironmentId::EMPTY,
            conformance_environment: RuntimeConformanceEnvironmentId::EMPTY,
            mediators: Box::new([outer, inner]),
            provider: Some(provider),
        });
        vm.enter_attribute_implementation(0, call, Arc::from([]), 0, None).unwrap();
        let capability = vm.run_until(0).unwrap();
        vm.push_temp_root(capability);
        vm.force_gc();

        assert_eq!(vm.attribute_invocation_receiver(capability).unwrap().as_int(), Some(17));
        for _ in 0..2 {
            vm.stack.push(capability);
            vm.call_method(&capability, proceed_method, 0, SourceRange::new(0, 0)).unwrap();
            assert_eq!(vm.frames.last().unwrap().closure, expected_inner);
            assert_eq!(vm.run_until(0).unwrap().as_int(), Some(42));
        }
    }
}
