//! Native ABI for VM-created implementation/provider invocation frames.

use crate::error::{PhResult, RuntimeError, VmDriveResult};
use crate::method::{ArgumentView, CallOutcome};
use crate::value::Value;
use crate::vm::VM;

fn frame(
    vm: &VM,
    receiver: Value,
) -> Result<(std::sync::Arc<crate::heap::AttributeImplementationCall>, usize, crate::heap::AttributeInvocationKind), RuntimeError> {
    vm.attribute_invocation(receiver)
}

#[telos_native_macros::primitive(ImplementationInvocation, "receiver")]
pub fn implementation_receiver(vm: &mut VM, receiver: &Value, _args: &[Value]) -> PhResult<Value> {
    Ok(frame(vm, *receiver)?.0.receiver)
}

#[telos_native_macros::primitive(ImplementationInvocation, "arguments")]
pub fn implementation_arguments(vm: &mut VM, receiver: &Value, _args: &[Value]) -> PhResult<Value> {
    let call = frame(vm, *receiver)?.0;
    vm.message_argument_pack(call.selector, &call.arguments).map_err(Into::into)
}

#[telos_native_macros::primitive(ImplementationInvocation, "proceed()", abi = shape)]
pub fn implementation_proceed(vm: &mut VM, receiver: Value, args: ArgumentView) -> VmDriveResult<CallOutcome> {
    vm.resume_attribute_implementation(args.receiver_index(), receiver, None)
}

#[telos_native_macros::primitive(ImplementationInvocation, "proceed(with)", abi = shape)]
pub fn implementation_proceed_with(vm: &mut VM, receiver: Value, args: ArgumentView) -> VmDriveResult<CallOutcome> {
    let replacement = args.positional(vm, 0).or_else(|| args.labeled_value(vm, 0)).ok_or(RuntimeError::Arity {
        signature: "ImplementationInvocation.proceed(with)",
        found: args.physical_arity(),
        expected: 1,
    })?;
    vm.resume_attribute_implementation(args.receiver_index(), receiver, Some(replacement))
}

#[telos_native_macros::primitive(GetterImplementationInvocation, "receiver")]
pub fn getter_receiver(vm: &mut VM, receiver: &Value, _args: &[Value]) -> PhResult<Value> {
    Ok(frame(vm, *receiver)?.0.receiver)
}

#[telos_native_macros::primitive(GetterImplementationInvocation, "proceed()", abi = shape)]
pub fn getter_proceed(vm: &mut VM, receiver: Value, args: ArgumentView) -> VmDriveResult<CallOutcome> {
    vm.resume_attribute_implementation(args.receiver_index(), receiver, None)
}

#[telos_native_macros::primitive(SetterImplementationInvocation, "receiver")]
pub fn setter_receiver(vm: &mut VM, receiver: &Value, _args: &[Value]) -> PhResult<Value> {
    Ok(frame(vm, *receiver)?.0.receiver)
}

#[telos_native_macros::primitive(SetterImplementationInvocation, "value")]
pub fn setter_value(vm: &mut VM, receiver: &Value, _args: &[Value]) -> PhResult<Value> {
    frame(vm, *receiver)?
        .0
        .arguments
        .last()
        .copied()
        .ok_or_else(|| RuntimeError::Internal("setter attribute invocation has no assigned value".into()).into())
}

#[telos_native_macros::primitive(SetterImplementationInvocation, "proceed()", abi = shape)]
pub fn setter_proceed(vm: &mut VM, receiver: Value, args: ArgumentView) -> VmDriveResult<CallOutcome> {
    vm.resume_attribute_implementation(args.receiver_index(), receiver, None)
}

#[telos_native_macros::primitive(SetterImplementationInvocation, "proceed(with)", abi = shape)]
pub fn setter_proceed_with(vm: &mut VM, receiver: Value, args: ArgumentView) -> VmDriveResult<CallOutcome> {
    let replacement = args.positional(vm, 0).or_else(|| args.labeled_value(vm, 0)).ok_or(RuntimeError::Arity {
        signature: "SetterImplementationInvocation.proceed(with)",
        found: args.physical_arity(),
        expected: 1,
    })?;
    vm.resume_attribute_implementation(args.receiver_index(), receiver, Some(replacement))
}

#[telos_native_macros::primitive(DerivedInvocation, "receiver")]
pub fn derived_receiver(vm: &mut VM, receiver: &Value, _args: &[Value]) -> PhResult<Value> {
    Ok(frame(vm, *receiver)?.0.receiver)
}

#[telos_native_macros::primitive(DerivedInvocation, "arguments")]
pub fn derived_arguments(vm: &mut VM, receiver: &Value, _args: &[Value]) -> PhResult<Value> {
    let call = frame(vm, *receiver)?.0;
    vm.message_argument_pack(call.selector, &call.arguments).map_err(Into::into)
}

#[telos_native_macros::primitive(DerivedGetterInvocation, "receiver")]
pub fn derived_getter_receiver(vm: &mut VM, receiver: &Value, _args: &[Value]) -> PhResult<Value> {
    Ok(frame(vm, *receiver)?.0.receiver)
}
