//! Native primitives on `Class`.

use crate::error::PhResult;
use crate::error::RuntimeError;
use crate::heap::InstanceObject;
use crate::heap::Object;
use crate::method::{ArgumentView, CallOutcome};
use crate::primitive::expect_class;
use crate::value::Value;
use crate::vm::VM;

/// Signature: `Class::superclass` — returns the receiver's superclass, or
#[telos_native_macros::primitive(
    Behavior,
    "superclass",
    params = [],
    returns = "Option<Class>",
    types = "() -> Option<Class>",
    effects = pure
)]
pub fn class_superclass(vm: &mut VM, receiver: &Value, _args: &[Value]) -> PhResult<Value> {
    let class_id = expect_class(vm, receiver)?;
    match vm.heap.class(class_id).superclass {
        Some(superclass) => Value::obj(superclass).wrap_some().map_err(Into::into),
        None => Ok(vm.none_value()),
    }
}

/// Signature: `Behavior::name` — the receiver class's OWN display name.
#[telos_native_macros::primitive(
    Behavior,
    "name",
    params = [],
    returns = String,
    types = "() -> String",
    effects = pure
)]
pub fn behavior_name(vm: &mut VM, receiver: &Value, _args: &[Value]) -> PhResult<Value> {
    let class_id = expect_class(vm, receiver)?;
    let name = vm.heap.class(class_id).name.clone();
    Ok(vm.alloc_string_value(name))
}

/// `Behavior.methods` observes the behavior's declared logical arms.
#[telos_native_macros::primitive(Behavior, "methods", types = "() -> MethodTable", effects = [reflection])]
pub fn behavior_methods(vm: &mut VM, receiver: &Value, _args: &[Value]) -> PhResult<Value> {
    let class_id = expect_class(vm, receiver)?;
    let authority = vm.current_native_caller_authority();
    crate::primitive::route_reflection::alloc_method_table(vm, class_id, false, authority)
}

/// `Behavior.effectiveMethods` captures declared and inherited implementations.
#[telos_native_macros::primitive(Behavior, "effectiveMethods", types = "() -> MethodTable", effects = [reflection])]
pub fn behavior_effective_methods(vm: &mut VM, receiver: &Value, _args: &[Value]) -> PhResult<Value> {
    let class_id = expect_class(vm, receiver)?;
    let authority = vm.current_native_caller_authority();
    crate::primitive::route_reflection::alloc_method_table(vm, class_id, true, authority)
}

/// Explicit checked acquisition; observation alone never grants authority.
#[telos_native_macros::primitive(Behavior, "acquire(_)", effects = [reflection])]
pub fn behavior_acquire(vm: &mut VM, receiver: &Value, args: &[Value]) -> PhResult<Value> {
    let [descriptor] = args else {
        return Err(RuntimeError::Arity {
            signature: "Behavior#acquire(_)",
            expected: 1,
            found: args.len(),
        }
        .into());
    };
    let behavior = expect_class(vm, receiver)?;
    crate::primitive::route_reflection::acquire_observed_method(vm, behavior, *descriptor, None)
}

/// Explicit checked acquisition specialized to exactly one incoming selector.
#[telos_native_macros::primitive(Behavior, "acquire(_,for)", effects = [reflection])]
pub fn behavior_acquire_for(vm: &mut VM, receiver: &Value, args: &[Value]) -> PhResult<Value> {
    let [descriptor, selector] = args else {
        return Err(RuntimeError::Arity {
            signature: "Behavior#acquire(_:for:)",
            expected: 2,
            found: args.len(),
        }
        .into());
    };
    let behavior = expect_class(vm, receiver)?;
    crate::primitive::route_reflection::acquire_observed_method(vm, behavior, *descriptor, Some(*selector))
}

/// `Behavior.declarationMetadata` returns descriptive nominal declaration metadata
/// for source-backed behavior, or `Option::None` for source-less generated behavior.
#[telos_native_macros::primitive(Behavior, "declarationMetadata", effects = [reflection])]
pub fn behavior_declaration_metadata(vm: &mut VM, receiver: &Value, _args: &[Value]) -> PhResult<Value> {
    let class_id = expect_class(vm, receiver)?;
    let Some(stable_decl) = vm.typing_registry.declaration_for_nominal(class_id).cloned() else {
        return Ok(vm.none_value());
    };
    if stable_decl.is_synthetic_module_owner() {
        return Ok(vm.none_value());
    }
    let Ok(constructor) = crate::typing::descriptor_materialize::reify_type_constructor(vm, &stable_decl) else {
        return Ok(vm.none_value());
    };
    let caller_authority = vm.current_native_caller_authority();
    let rooted = vm.stack.len();
    let result = (|| -> PhResult<Value> {
        vm.stack.push(constructor);
        let meta = crate::primitive::route_reflection::build_declaration_metadata_for_constructor(vm, constructor, caller_authority.1, caller_authority)?;
        vm.stack.push(meta);
        Ok(meta.wrap_some()?)
    })();
    vm.stack.truncate(rooted);
    result
}

/// Signature: `Behavior#>>(_)` — extracts either one effective exact `Method`
/// or an immutable `MethodFamily` snapshot from a selector-spec value.
///
/// This remains an ordinary polymorphic operator. `Int#>>(_)` keeps its
/// arithmetic meaning; only behavior receivers reach this reflection method.
///
/// # Errors
///
/// Returns [`RuntimeError::Arity`] for a missing selector-spec, a visibility
/// error for an inaccessible effective method, or [`RuntimeError::Type`] for a
/// non-`Symbol`/non-`SelectorPattern` spec.
pub fn behavior_extract(vm: &mut VM, receiver: &Value, args: &[Value]) -> PhResult<Value> {
    let behavior = expect_class(vm, receiver)?;
    let rhs = args.first().ok_or(RuntimeError::Arity {
        signature: ">>",
        expected: 1,
        found: 0,
    })?;
    let caller_authority = vm.current_caller_authority();
    behavior_extract_as(vm, behavior, rhs, caller_authority)
}

/// Shape-aware gateway for `Behavior#>>(_)`. It preserves the authority of the
/// caller that initiated reflection instead of treating the Behavior primitive
/// itself as the caller.
#[telos_native_macros::primitive(Behavior, ">>(_)", abi = shape)]
pub fn behavior_extract_shape(vm: &mut VM, receiver: Value, args: ArgumentView) -> PhResult<CallOutcome> {
    let behavior = expect_class(vm, &receiver)?;
    let rhs = args.positional(vm, 0).ok_or_else(|| RuntimeError::Arity {
        signature: ">>",
        expected: 1,
        found: args.positional_count(),
    })?;
    let value = behavior_extract_as(vm, behavior, &rhs, args.caller_authority())?;
    Ok(CallOutcome::Returned(value))
}

fn behavior_extract_as(
    vm: &mut VM,
    behavior: crate::heap::ClassId,
    rhs: &Value,
    caller_authority: (Option<crate::heap::ClassId>, crate::method::RuntimeAccessOrigin),
) -> PhResult<Value> {
    if let Some(selector) = rhs.symbol_value() {
        let capture = vm.capture_dispatch_world();
        if let Some(binding) = capture.world().lookup_method(&vm.heap, behavior, selector) {
            let method = binding.head();
            vm.authorize_method_access_as(method, caller_authority.0, caller_authority.1)?;
            return Ok(Value::obj(method));
        }
        let text = vm.resolve_symbol(selector);
        if telos_common::selector::is_selector_pattern_syntax(text) {
            if let Ok(pattern) = telos_common::selector::SelectorPattern::try_decode_pattern(text) {
                let pattern_object = crate::heap::SelectorPatternObject::compile(pattern, &mut vm.interner);
                let pattern_ref = vm.heap.alloc(Object::SelectorPattern(Box::new(pattern_object)));
                let family = vm.capture_method_family(behavior, pattern_ref, caller_authority)?;
                return Ok(Value::obj(vm.heap.alloc(Object::MethodFamily(Box::new(family)))));
            }
        }
        Ok(vm.none_value())
    } else if let Some(selector) = vm.selector_value_symbol(*rhs) {
        let capture = vm.capture_dispatch_world();
        match capture.world().lookup_method(&vm.heap, behavior, selector).map(|binding| binding.head()) {
            Some(method) => {
                vm.authorize_method_access_as(method, caller_authority.0, caller_authority.1)?;
                Ok(Value::obj(method))
            }
            None => Ok(vm.none_value()),
        }
    } else if let Some(id) = rhs.as_obj() {
        match vm.heap.get(id) {
            Object::SelectorPattern(_) => {
                let family = vm.capture_method_family(behavior, id, caller_authority)?;
                Ok(Value::obj(vm.heap.alloc(Object::MethodFamily(Box::new(family)))))
            }
            _ => Err(RuntimeError::Type {
                expected: "Symbol, Selector, or SelectorPattern",
                found: rhs.type_name(),
            }
            .into()),
        }
    } else {
        Err(RuntimeError::Type {
            expected: "Symbol, Selector, or SelectorPattern",
            found: rhs.type_name(),
        }
        .into())
    }
}

/// Captures an immutable exact-selector method-family snapshot.
///
/// The snapshot is deliberately represented by the existing `MethodFamilyObject`:
/// it retains frozen method bindings and therefore never reacquires behavior
/// after publication changes.
#[telos_native_macros::primitive(Behavior, "frozenFamily(_)", abi = shape, effects = [reflection])]
pub fn behavior_frozen_family_shape(vm: &mut VM, receiver: Value, args: ArgumentView) -> PhResult<CallOutcome> {
    let behavior = expect_class(vm, &receiver)?;
    let spec = args.positional(vm, 0).ok_or_else(|| RuntimeError::Arity {
        signature: "frozenFamily",
        expected: 1,
        found: args.positional_count(),
    })?;
    let selector = if let Some(selector) = vm.decode_selector_value(spec) {
        selector
    } else if let Some(symbol) = spec.symbol_value() {
        telos_common::selector::Selector::try_decode_exact(vm.resolve_symbol(symbol)).map_err(|_| RuntimeError::Type {
            expected: "Selector",
            found: spec.type_name(),
        })?
    } else {
        return Err(RuntimeError::Type {
            expected: "Selector",
            found: spec.type_name(),
        }
        .into());
    };
    let pattern = telos_common::selector::SelectorPattern::exact(&selector);
    let pattern_object = crate::heap::SelectorPatternObject::compile(pattern, &mut vm.interner);
    let pattern_ref = vm.heap.alloc(Object::SelectorPattern(Box::new(pattern_object)));
    let rooted = vm.stack.len();
    vm.stack.push(Value::obj(pattern_ref));
    let result = (|| -> PhResult<Value> {
        let family = vm.capture_method_family(behavior, pattern_ref, args.caller_authority())?;
        Ok(Value::obj(vm.heap.alloc(Object::MethodFamily(Box::new(family)))))
    })();
    vm.stack.truncate(rooted);
    Ok(CallOutcome::Returned(result?))
}

/// Signature: `Class::allocate()` — allocates a bare instance of the receiver class.
#[telos_native_macros::primitive(
    Class,
    "allocate()",
    params = [],
    returns = Object,
    types = "() -> Object",
    visibility = internal
)]
pub fn class_new_(vm: &mut VM, receiver: &Value, _args: &[Value]) -> PhResult<Value> {
    let class_id = expect_class(vm, receiver)?;
    if vm.adt_registry.is_enum_root(class_id) {
        return Err(RuntimeError::DirectEnumRootInstantiation.into());
    }
    let target_class = vm.heap.class(class_id);
    if target_class.is_abstract {
        let error_cls = vm.universe.classes.error_class;
        let field_count = vm.heap.class(error_cls).field_count;
        let mut inst = InstanceObject::new(error_cls, field_count);
        let msg = format!("cannot instantiate abstract class {}", target_class.name);
        inst.slots[0] = vm.alloc_string_value(msg.clone());
        let kind_sym = vm.get_or_intern("abstractClass");
        inst.slots[1] = Value::symbol(kind_sym);
        let err_obj = vm.heap.alloc(Object::Instance(inst));
        return Err(RuntimeError::Raise {
            error: Value::obj(err_obj),
            rendered: msg,
            traceback: None,
            help: None,
        }
        .into());
    }
    if target_class.native_repr {
        return Err(RuntimeError::Type {
            expected: "InstanceObject-backed class",
            found: "native representation class",
        }
        .into());
    }
    let object = vm.allocate_class_instance(class_id);
    let value = Value::obj(object);
    let environment = vm
        .frames
        .last()
        .map(|frame| frame.type_environment)
        .unwrap_or(crate::typing::RuntimeTypeEnvironmentId::EMPTY);
    if environment != crate::typing::RuntimeTypeEnvironmentId::EMPTY {
        vm.retain_class_runtime_type(value, class_id, environment)?;
        // The generated factory is the compiler-internal caller. Its
        // checked frame starts with the declaration's evidence layout.
        if vm.compiler_internal_dispatch_depth != 0
            && let Some(frame) = vm.frames.last()
            && matches!(frame.context, crate::frame::CallContext::Class { class } if class == class_id)
        {
            vm.heap.retain_constructor_evidence(object, frame.conformance_environment);
        }
    }
    Ok(value)
}
