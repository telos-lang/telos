//! Native primitives on `Error` — the raisable root of the surface error
//! hierarchy (object-model.md §4 "Errors",
//! [ADR-0008](../../../docs/adr/accepted/0008-layered-exceptions-and-result.md)).
//!
//! `raise` is the surface half of the unified unwind (the `Raise` sibling of
//! U10's `Return`/[`Bytecode::ReturnNonLocal`](crate::bytecode::Bytecode::ReturnNonLocal));
//! `message` reads the error's `_message` slot, stamped in [`VM::new`]'s
//! Phase E. Both
//! are ADR-0019 floor additions (+2 bindings), pre-cleared in principle by
//! [ADR-0023](../../../docs/adr/accepted/0023-amend-floor-admit-hash-and-kernel-reflection.md)
//! and landed by this unit's own amendment
//! ([ADR-0037](../../../docs/adr/accepted/0037-amend-floor-admit-error-root.md)).
//!
//! [`VM::new`]: crate::vm::VM::new

use crate::error::{PhResult, RuntimeError};
use crate::heap::{InstanceObject, Object};
use crate::primitive::expect_class;
use crate::value::Value;
use crate::vm::VM;

/// Signature: `Error::message` — the error's message string (slot 0),
/// surfaced as `None` if unset (though every reified
/// [`MessageNotUnderstood`](crate::universe::CoreClasses::message_not_understood_class)
/// sets it at construction time). Native slot accessor — avoids the
/// read-before-write hazard a `.telos` getter over this field would trip
/// ([U-CORE-6 §2](../../../docs/forge/units/U-CORE-6/as-built.md)).
///
/// # Errors
///
/// Returns [`RuntimeError::Type`] if the receiver is not an `Error` instance.
#[telos_native_macros::primitive(Error, "message")]
pub fn error_message(vm: &mut VM, receiver: &Value, _args: &[Value]) -> PhResult<Value> {
    let slot0 = receiver
        .as_obj()
        .and_then(|id| vm.heap.as_instance(id).map(|inst| inst.slots[0]))
        .ok_or_else(|| RuntimeError::Type {
            expected: "Error",
            found: receiver.type_name(),
        })?;
    Ok(vm.surface_absence(slot0))
}

/// Constructs a native error subclass while preserving the concrete receiver
/// class. Native error presentations are empty `native` reopens, so they do
/// not acquire the source `Error.call(_)` factory through class-body lowering.
pub(crate) fn native_error_new(vm: &mut VM, receiver: &Value, args: &[Value]) -> PhResult<Value> {
    let class = expect_class(vm, receiver)?;
    let field_count = vm.heap.class(class).field_count;
    let mut instance = InstanceObject::new(class, field_count);
    instance.slots[0] = args[0];
    Ok(Value::obj(vm.heap.alloc(Object::Instance(instance))))
}

/// Construct the current source-owned class payload by declaration and
/// field identity. A producer may run before the error module's first use.
pub(super) fn returned_failure(vm: &mut VM, declaration: &telos_modules::DeclarationId, message: &str, fields: &[(&str, Value)]) -> PhResult<Value> {
    let class = vm.resolve_declaration_class(declaration)?;
    let mut failure = InstanceObject::new(class, vm.heap.class(class).field_count);
    for &(name, value) in fields {
        let field = vm.get_or_intern(name);
        let slot = vm
            .heap
            .class(class)
            .field_slots
            .get(&field)
            .ok_or_else(|| RuntimeError::Internal(format!("missing field {declaration:?}.{name}")))?;
        failure.slots[usize::from(*slot)] = value;
    }
    failure.slots[0] = vm.alloc_string_value(message.to_owned());
    let payload = Value::obj(vm.heap.alloc(Object::Instance(failure)));
    returned_result(vm, Err(payload))
}

/// One payload, one Result case. A decoder failure never enters the unwinder.
pub(super) fn returned_result(vm: &mut VM, result: Result<Value, Value>) -> PhResult<Value> {
    let (case, value) = match result {
        Ok(value) => ("Ok", value),
        Err(value) => ("Error", value),
    };
    vm.stack.push(value);
    let result = crate::modules::reflection_cache::ReflectionCache::universe_variant_id_with_arity(vm, telos_native_meta::UniverseKey::Result, case, 1)
        .and_then(|variant| vm.construct_variant_value(variant, vec![value]));
    vm.stack.pop();
    Ok(result?)
}

/// Start a guest raise without invoking any guest methods. The transitional
/// class layout can supply an already stored string. Computed presentation
/// belongs to an explicit sink and cannot replace the failure during transfer.
#[telos_native_macros::primitive(Error, "raise()")]
pub fn error_raise(vm: &mut VM, receiver: &Value, _args: &[Value]) -> crate::error::VmDriveResult<Value> {
    let rendered = receiver
        .as_obj()
        .and_then(|id| vm.heap.as_instance(id))
        .and_then(|instance| instance.slots.first())
        .and_then(|value| value.as_obj())
        .and_then(|id| vm.heap.as_string(id))
        .map_or_else(|| vm.heap.class(receiver.class(vm)).name.to_string(), |text| text.value());
    Err(VM::raise_structured(*receiver, rendered).into())
}

/// Whether a checked throw of `value` still belongs to the native Error class.
///
/// An override of `raise()` disqualifies the value: it is ordinary guest code,
/// not the primitive that ends the current activation.
pub(crate) fn raises_through_transitional_class(vm: &mut VM, value: Value, target: &telos_semantic::traits::TraitRef) -> bool {
    if *target != telos_semantic::core_surface::registered_error_trait() {
        return false;
    }
    let error_class = vm.universe.classes.error_class;
    let class = value.class(vm);
    if !vm.is_subclass_of(class, error_class) {
        return false;
    }
    let selector = vm.interner.intern("raise()");
    vm.capture_dispatch_world()
        .world()
        .lookup_method(&vm.heap, class, selector)
        .is_some_and(|binding| vm.heap.method(binding.head()).holder == Some(error_class))
}

#[linkme::distributed_slice(crate::native::TRAIT_DEFAULT_PRIMITIVES)]
static ERROR_RAISE_DEFAULT: crate::native::TraitDefaultPrimitiveDescriptor = crate::native::TraitDefaultPrimitiveDescriptor {
    key: telos_native_surface::ERROR_RAISE_DEFAULT,
    entry: raise_default,
    source: telos_native_meta::NativeSourceSpec {
        module_path: module_path!(),
        rust_name: "raise_default",
        file: file!(),
        line: line!(),
    },
};

fn raise_default(vm: &mut VM, receiver: &Value, _args: &[Value]) -> crate::error::VmDriveResult<Value> {
    // A witnessed receiver has no prescribed field layout. Do not call
    // Display or read arbitrary payload slots while transferring control.
    let name = vm.heap.class(receiver.class(vm)).name.to_string();
    Err(VM::raise_structured(*receiver, name).into())
}
