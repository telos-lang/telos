//! Source-owned native attribute capability bindings.

use crate::error::{PhResult, RuntimeError, VmDriveResult};
use crate::method::{ArgumentView, CallOutcome};
use crate::value::Value;
use crate::vm::VM;

fn unavailable() -> RuntimeError {
    RuntimeError::NotAllowed("attribute capability is unavailable".into())
}

#[telos_native_macros::primitive(ImplementationInvocation, "receiver")]
pub fn implementation_receiver(vm: &mut VM, receiver: &Value, _args: &[Value]) -> PhResult<Value> {
    vm.attribute_invocation_receiver(*receiver)
}

#[telos_native_macros::primitive(GetterImplementationInvocation, "receiver")]
pub fn getter_receiver(vm: &mut VM, receiver: &Value, _args: &[Value]) -> PhResult<Value> {
    vm.attribute_invocation_receiver(*receiver)
}

#[telos_native_macros::primitive(SetterImplementationInvocation, "receiver")]
pub fn setter_receiver(vm: &mut VM, receiver: &Value, _args: &[Value]) -> PhResult<Value> {
    vm.attribute_invocation_receiver(*receiver)
}

#[telos_native_macros::primitive(DerivedInvocation, "receiver")]
pub fn derived_receiver(vm: &mut VM, receiver: &Value, _args: &[Value]) -> PhResult<Value> {
    vm.attribute_invocation_receiver(*receiver)
}

#[telos_native_macros::primitive(DerivedGetterInvocation, "receiver")]
pub fn derived_getter_receiver(vm: &mut VM, receiver: &Value, _args: &[Value]) -> PhResult<Value> {
    vm.attribute_invocation_receiver(*receiver)
}

#[telos_native_macros::primitive(ImplementationInvocation, "arguments")]
pub fn implementation_arguments(vm: &mut VM, receiver: &Value, _args: &[Value]) -> PhResult<Value> {
    vm.attribute_invocation_arguments(*receiver)
}

#[telos_native_macros::primitive(DerivedInvocation, "arguments")]
pub fn derived_arguments(vm: &mut VM, receiver: &Value, _args: &[Value]) -> PhResult<Value> {
    vm.attribute_invocation_arguments(*receiver)
}

#[telos_native_macros::primitive(SetterImplementationInvocation, "value")]
pub fn attribute_invocation_value(vm: &mut VM, receiver: &Value, _args: &[Value]) -> PhResult<Value> {
    vm.attribute_invocation_arguments(*receiver)
}

#[telos_native_macros::primitive(ImplementationInvocation, "proceed()", abi = shape)]
pub fn implementation_proceed(vm: &mut VM, receiver: Value, args: ArgumentView) -> VmDriveResult<CallOutcome> {
    vm.resume_attribute_implementation(args.receiver_index(), receiver, None)
}

#[telos_native_macros::primitive(GetterImplementationInvocation, "proceed()", abi = shape)]
pub fn getter_proceed(vm: &mut VM, receiver: Value, args: ArgumentView) -> VmDriveResult<CallOutcome> {
    vm.resume_attribute_implementation(args.receiver_index(), receiver, None)
}

#[telos_native_macros::primitive(SetterImplementationInvocation, "proceed()", abi = shape)]
pub fn setter_proceed(vm: &mut VM, receiver: Value, args: ArgumentView) -> VmDriveResult<CallOutcome> {
    vm.resume_attribute_implementation(args.receiver_index(), receiver, None)
}

#[telos_native_macros::primitive(ImplementationInvocation, "proceed(with)", abi = shape)]
pub fn implementation_proceed_with(vm: &mut VM, receiver: Value, args: ArgumentView) -> VmDriveResult<CallOutcome> {
    let replacement = args.labeled_value(vm, 0).ok_or(RuntimeError::Arity {
        signature: "attribute invocation.proceed(with)",
        expected: 1,
        found: args.physical_arity(),
    })?;
    vm.resume_attribute_implementation(args.receiver_index(), receiver, Some(replacement))
}

#[telos_native_macros::primitive(SetterImplementationInvocation, "proceed(with)", abi = shape)]
pub fn setter_proceed_with(vm: &mut VM, receiver: Value, args: ArgumentView) -> VmDriveResult<CallOutcome> {
    let replacement = args.labeled_value(vm, 0).ok_or(RuntimeError::Arity {
        signature: "attribute invocation.proceed(with)",
        expected: 1,
        found: args.physical_arity(),
    })?;
    vm.resume_attribute_implementation(args.receiver_index(), receiver, Some(replacement))
}

#[telos_native_macros::primitive(LayoutSlot, "get(_)")]
pub fn layout_get(vm: &mut VM, receiver: &Value, args: &[Value]) -> PhResult<Value> {
    let target = args.first().copied().ok_or(RuntimeError::Arity {
        signature: "LayoutSlot.get",
        expected: 1,
        found: args.len(),
    })?;
    vm.attribute_layout_slot_get(*receiver, target)
}

#[telos_native_macros::primitive(LayoutSlot, "set(_,_)")]
pub fn layout_set(vm: &mut VM, receiver: &Value, args: &[Value]) -> PhResult<Value> {
    if args.len() != 2 {
        return Err(RuntimeError::Arity {
            signature: "LayoutSlot.set",
            expected: 2,
            found: args.len(),
        }
        .into());
    }
    vm.attribute_layout_slot_set(*receiver, args[0], args[1])
}

#[telos_native_macros::primitive(LayoutSlot, "getOrInit(_,_)", abi = shape)]
pub fn layout_get_or_init(vm: &mut VM, receiver: Value, args: ArgumentView) -> VmDriveResult<CallOutcome> {
    vm.attribute_layout_slot_get_or_init(receiver, args)
}

#[telos_native_macros::primitive(StorageCell, "load")]
pub fn storage_load(_vm: &mut VM, _receiver: &Value, _args: &[Value]) -> PhResult<Value> {
    Err(unavailable().into())
}

#[telos_native_macros::primitive(StorageCell, "store(_)")]
pub fn storage_store(_vm: &mut VM, _receiver: &Value, _args: &[Value]) -> PhResult<Value> {
    Err(unavailable().into())
}
