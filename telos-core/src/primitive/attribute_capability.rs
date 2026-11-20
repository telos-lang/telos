//! Source-owned native attribute capability bindings.

use crate::error::{PhResult, RuntimeError, VmDriveResult};
use crate::method::{ArgumentView, CallOutcome};
use crate::value::Value;
use crate::vm::VM;

fn unavailable() -> RuntimeError {
    RuntimeError::NotAllowed("attribute capability is unavailable".into())
}

#[telos_native_macros::primitive(ImplementationInvocation, "receiver")]
pub fn implementation_receiver(_vm: &mut VM, _receiver: &Value, _args: &[Value]) -> PhResult<Value> {
    Err(unavailable().into())
}

#[telos_native_macros::primitive(GetterImplementationInvocation, "receiver")]
pub fn getter_receiver(_vm: &mut VM, _receiver: &Value, _args: &[Value]) -> PhResult<Value> {
    Err(unavailable().into())
}

#[telos_native_macros::primitive(SetterImplementationInvocation, "receiver")]
pub fn setter_receiver(_vm: &mut VM, _receiver: &Value, _args: &[Value]) -> PhResult<Value> {
    Err(unavailable().into())
}

#[telos_native_macros::primitive(DerivedInvocation, "receiver")]
pub fn derived_receiver(_vm: &mut VM, _receiver: &Value, _args: &[Value]) -> PhResult<Value> {
    Err(unavailable().into())
}

#[telos_native_macros::primitive(DerivedGetterInvocation, "receiver")]
pub fn derived_getter_receiver(_vm: &mut VM, _receiver: &Value, _args: &[Value]) -> PhResult<Value> {
    Err(unavailable().into())
}

#[telos_native_macros::primitive(ImplementationInvocation, "arguments")]
pub fn implementation_arguments(_vm: &mut VM, _receiver: &Value, _args: &[Value]) -> PhResult<Value> {
    Err(unavailable().into())
}

#[telos_native_macros::primitive(DerivedInvocation, "arguments")]
pub fn derived_arguments(_vm: &mut VM, _receiver: &Value, _args: &[Value]) -> PhResult<Value> {
    Err(unavailable().into())
}

#[telos_native_macros::primitive(SetterImplementationInvocation, "value")]
pub fn attribute_invocation_value(_vm: &mut VM, _receiver: &Value, _args: &[Value]) -> PhResult<Value> {
    Err(unavailable().into())
}

#[telos_native_macros::primitive(ImplementationInvocation, "proceed()", abi = shape)]
pub fn implementation_proceed(_vm: &mut VM, _receiver: Value, _args: ArgumentView) -> VmDriveResult<CallOutcome> {
    Err(unavailable().into())
}

#[telos_native_macros::primitive(GetterImplementationInvocation, "proceed()", abi = shape)]
pub fn getter_proceed(_vm: &mut VM, _receiver: Value, _args: ArgumentView) -> VmDriveResult<CallOutcome> {
    Err(unavailable().into())
}

#[telos_native_macros::primitive(SetterImplementationInvocation, "proceed()", abi = shape)]
pub fn setter_proceed(_vm: &mut VM, _receiver: Value, _args: ArgumentView) -> VmDriveResult<CallOutcome> {
    Err(unavailable().into())
}

#[telos_native_macros::primitive(ImplementationInvocation, "proceed(with)", abi = shape)]
pub fn implementation_proceed_with(_vm: &mut VM, _receiver: Value, _args: ArgumentView) -> VmDriveResult<CallOutcome> {
    Err(unavailable().into())
}

#[telos_native_macros::primitive(SetterImplementationInvocation, "proceed(with)", abi = shape)]
pub fn setter_proceed_with(_vm: &mut VM, _receiver: Value, _args: ArgumentView) -> VmDriveResult<CallOutcome> {
    Err(unavailable().into())
}

#[telos_native_macros::primitive(LayoutSlot, "get(_)")]
pub fn layout_get(_vm: &mut VM, _receiver: &Value, _args: &[Value]) -> PhResult<Value> {
    Err(unavailable().into())
}

#[telos_native_macros::primitive(LayoutSlot, "set(_,_)")]
pub fn layout_set(_vm: &mut VM, _receiver: &Value, _args: &[Value]) -> PhResult<Value> {
    Err(unavailable().into())
}

#[telos_native_macros::primitive(LayoutSlot, "getOrInit(_,_)", abi = shape)]
pub fn layout_get_or_init(_vm: &mut VM, _receiver: Value, _args: ArgumentView) -> VmDriveResult<CallOutcome> {
    Err(unavailable().into())
}

#[telos_native_macros::primitive(StorageCell, "load")]
pub fn storage_load(_vm: &mut VM, _receiver: &Value, _args: &[Value]) -> PhResult<Value> {
    Err(unavailable().into())
}

#[telos_native_macros::primitive(StorageCell, "store(_)")]
pub fn storage_store(_vm: &mut VM, _receiver: &Value, _args: &[Value]) -> PhResult<Value> {
    Err(unavailable().into())
}
