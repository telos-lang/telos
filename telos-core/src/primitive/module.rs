//! Native primitives for the kernel `Module` class.

use crate::error::{PhResult, RuntimeError, VmDriveResult};
use crate::method::{ArgumentView, CallOutcome};
use crate::primitive::object::{object_does_not_understand, object_does_not_understand_shape};
use crate::value::Value;
use crate::vm::VM;

/// `Module.class::call()`
///
/// # Errors
///
/// Always returns [`RuntimeError::NotAllowed`] — linked program materialization
/// creates `Module` values; surface code cannot construct them directly.
#[telos_native_macros::primitive(Module, "call()", side = class)]
pub fn module_class_new(_vm: &mut VM, _receiver: &Value, _args: &[Value]) -> PhResult<Value> {
    Err(RuntimeError::NotAllowed("Module instances cannot be created directly".to_string()).into())
}

/// `Module#doesNotUnderstand(_:)`
///
/// Export dispatch happens before class hierarchy lookup.
/// If an unknown send reaches here, it falls through directly to the `Object`
/// default `MessageNotUnderstood` raise.
#[telos_native_macros::primitive(
    Module,
    "doesNotUnderstand(_)",
    params = [Object],
    returns = Object,
    types = "(Object) -> Object",
    signature = abi_erased,
    raises = [MessageNotUnderstood],
    flow = never,
    abi = shape
)]
pub fn module_does_not_understand_shape(vm: &mut VM, receiver: Value, args: ArgumentView) -> VmDriveResult<CallOutcome> {
    object_does_not_understand_shape(vm, receiver, args)
}

/// Legacy direct helper forwarding to [`object_does_not_understand`].
pub fn module_does_not_understand(vm: &mut VM, receiver: &Value, args: &[Value]) -> PhResult<Value> {
    object_does_not_understand(vm, receiver, args)
}
