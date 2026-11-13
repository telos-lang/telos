//! Opaque, repeatable typed interception capabilities and lazy caller messages.

use std::sync::Arc;
use crate::error::{PhResult, RuntimeError, VmDriveResult};
use crate::heap::{ClassId, InterceptionCall, InterceptionObject, InterceptionPayload, Object};
use crate::method::{ArgumentView, MethodKind, SignatureKind};
use crate::primitive::route_reflection::{ReflectedMembership, reflected_value_membership};
use crate::typing::{RuntimeConformanceEnvironmentId, RuntimeTypeRecipe, RuntimeTypeRef};
use crate::value::Value;
use super::VM;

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

    /// Captures an already-selected intercepted call in heap-owned storage.
    /// The source language has no constructor for this capability.
    pub fn capture_intercepted_call(&mut self, mut call: InterceptionCall) -> Result<Value, RuntimeError> {
        if call.site_contract.constructor.owner != telos_semantic::caller_contract::message_declaration() {
            return Err(RuntimeError::Internal("interception requires a caller Message contract".into()));
        }
        if call.arguments.len() != call.argument_types.len() {
            return Err(RuntimeError::Internal("interception argument contract has the wrong arity".into()));
        }
        self.invocation_layout_for_selector(call.selector, call.arguments.len())?;
        let roots = self.stack.len();
        self.stack.push(call.target);
        self.stack.extend_from_slice(&call.arguments);
        let result = (|| {
            for (&argument, &expected) in call.arguments.iter().zip(call.argument_types.iter()) {
                self.check_interception_value(argument, expected)?;
            }
            let descriptor = self.get_or_bind_data_descriptor(&call.site_contract)?;
            let exact_type = self.data_registry.descriptor(descriptor)
                .and_then(|descriptor| descriptor.exact_type)
                .ok_or_else(|| RuntimeError::Internal("interception caller contract has no exact type".into()))?;
            let site_arguments = crate::typing::inspect::arguments(&self.runtime_typing_context, &self.typing_registry, exact_type)
                .ok_or_else(|| RuntimeError::Internal("interception caller contract is not an applied Message".into()))?;
            let [_, site_result] = site_arguments.as_slice() else {
                return Err(RuntimeError::Internal("interception caller contract has no A/R indices".into()));
            };
            if !crate::typing::inspect::subtype(&self.runtime_typing_context, &self.typing_registry, &self.heap, call.result_type, *site_result) {
                return Err(RuntimeError::Message("selected interception result does not refine the caller result".into()));
            }
            // Freeze the caller's substitution before it can escape its frame.
            let mut contract = (*call.site_contract).clone();
            contract.exact_type = None;
            contract.type_recipe = RuntimeTypeRecipe::Closed(exact_type);
            call.site_contract = Arc::new(contract);
            let class = self.interception_class(telos_native_meta::UniverseKey::Invocation)?;
            Ok(Value::obj(self.heap.alloc(Object::Interception(Box::new(InterceptionObject {
                class,
                payload: InterceptionPayload::Invocation { call: Arc::new(call), message: None },
            })))))
        })();
        self.stack.truncate(roots);
        result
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
                class, payload: InterceptionPayload::Proceed { call },
            })))))
        })();
        self.stack.truncate(roots);
        result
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
            let mut generics = Vec::with_capacity(call.type_arguments.len());
            for &argument in &call.type_arguments {
                let descriptor = crate::typing::descriptor_materialize::reify_runtime_type(self, argument)
                    .map_err(|error| RuntimeError::Message(format!("interception type argument cannot be reified: {error:?}")))?;
                self.stack.push(descriptor);
                generics.push(descriptor);
            }
            let generics = crate::product::finish_pack_value(self, generics, Vec::new())?;
            self.stack.push(generics);
            let message = self.reify_message_parts(call.selector, &call.arguments, generics, Some(&call.site_contract))?;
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

    /// Starts a fresh target lookup with fixed G and captured lexical authority.
    pub(crate) fn resume_interception(&mut self, capability: Value, target: Option<Value>, replacement: Option<Value>, proceed: bool) -> VmDriveResult<Value> {
        let call = self.interception_call(capability, proceed)?;
        let target = target.unwrap_or(call.target);
        let roots = self.stack.len();
        self.stack.push(capability);
        self.stack.push(target);
        if let Some(replacement) = replacement { self.stack.push(replacement); }
        let result = (|| {
            let arguments = match replacement {
                Some(pack) => self.interception_pack_arguments(call.selector, pack)?,
                None => call.arguments.to_vec(),
            };
            if arguments.len() != call.argument_types.len() {
                return Err(RuntimeError::Message("replacement arguments have the wrong interception shape".into()).into());
            }
            for (&argument, &expected) in arguments.iter().zip(call.argument_types.iter()) {
                self.check_interception_value(argument, expected)?;
            }
            let receiver_index = self.stack.len();
            self.stack.push(target);
            self.stack.extend_from_slice(&arguments);
            let layout = self.invocation_layout_for_selector(call.selector, arguments.len())?;
            let method = if let Some(method) = target.lookup_method(self, call.selector) {
                self.authorize_method_access_as(method, call.access_class, call.access_origin)?;
                if matches!(self.heap.method(method).kind, MethodKind::RouteHead) {
                    match self.select_route_arm(method, arguments.len())? {
                        super::dispatch::RouteSelection::Selected(arm) => arm,
                        super::dispatch::RouteSelection::NoAdmittingArm(_) => return Err(RuntimeError::Message("fresh target route admits no interception argument arm".into()).into()),
                    }
                } else { method }
            } else {
                let (name, _, kind) = crate::method::decode_selector(self.resolve_symbol(call.selector));
                let base = self.interner.intern(&name);
                if !matches!(kind, SignatureKind::Method(_)) {
                    return Err(RuntimeError::Message("fresh interception target has no matching selector".into()).into());
                }
                self.lookup_rest_method(target.class(self), base, layout.structural_positionals(), layout.labels())
                    .ok_or_else(|| RuntimeError::Message("fresh interception target has no matching route".into()))?
            };
            let environment = crate::primitive::route_reflection::method_generic_environment(
                self, method, Some(call.type_arguments.to_vec()), &arguments, "interception target send",
            )?;
            let frames = self.frames.len();
            let view = ArgumentView::from_layout(receiver_index, layout, call.access_class, call.access_origin);
            self.activate_captured_method_as_with_environment(target, method, view, telos_common::range::SourceRange::default(), environment, RuntimeConformanceEnvironmentId::EMPTY)?;
            self.check_native_reentry()?;
            self.enter_native_reentry();
            let result = self.run_until(frames);
            self.leave_native_reentry();
            let value = result?;
            self.check_interception_value(value, call.result_type)?;
            Ok(value)
        })();
        self.stack.truncate(roots);
        result
    }

    fn interception_pack_arguments(&mut self, selector: crate::interner::Symbol, pack: Value) -> Result<Vec<Value>, RuntimeError> {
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
