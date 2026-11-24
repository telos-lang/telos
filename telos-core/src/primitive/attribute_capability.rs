//! Source-owned native attribute capability bindings.

use crate::error::{PhResult, RuntimeError, VmDriveResult};
use crate::method::{ArgumentView, CallOutcome};
use crate::value::Value;
use crate::vm::VM;

#[allow(unused)]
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

fn declaration_lane(vm: &VM, args: &ArgumentView, index: usize) -> Option<Value> {
    args.labeled_value(vm, index).or_else(|| args.positional(vm, index))
}

#[telos_native_macros::primitive(DeclarationInvocation, "arguments")]
pub fn declaration_arguments(vm: &mut VM, receiver: &Value, _args: &[Value]) -> PhResult<Value> {
    vm.attribute_invocation_arguments(*receiver)
}

#[telos_native_macros::primitive(DeclarationInvocation, "selector")]
pub fn declaration_selector(vm: &mut VM, receiver: &Value, _args: &[Value]) -> PhResult<Value> {
    vm.attribute_invocation_selector(*receiver)
}

#[telos_native_macros::primitive(DeclarationInvocation, "typeArguments")]
pub fn declaration_type_arguments(vm: &mut VM, receiver: &Value, _args: &[Value]) -> PhResult<Value> {
    vm.attribute_invocation_type_arguments(*receiver)
}

#[telos_native_macros::primitive(DeclarationInvocation, "proceed()", abi = shape)]
pub fn declaration_proceed(vm: &mut VM, receiver: Value, args: ArgumentView) -> VmDriveResult<CallOutcome> {
    vm.resume_attribute_implementation(args.receiver_index(), receiver, None)
}

#[telos_native_macros::primitive(DeclarationInvocation, "proceed(with)", abi = shape)]
pub fn declaration_proceed_with(vm: &mut VM, receiver: Value, args: ArgumentView) -> VmDriveResult<CallOutcome> {
    let replacement = declaration_lane(vm, &args, 0).ok_or(RuntimeError::Arity {
        signature: "DeclarationInvocation.proceed(with)",
        expected: 1,
        found: args.physical_arity(),
    })?;
    vm.resume_attribute_implementation(args.receiver_index(), receiver, Some(replacement))
}

#[telos_native_macros::primitive(DeclarationInvocation, "forward(to)", abi = shape)]
pub fn declaration_forward(vm: &mut VM, receiver: Value, args: ArgumentView) -> VmDriveResult<CallOutcome> {
    let target = declaration_lane(vm, &args, 0).ok_or(RuntimeError::Arity {
        signature: "DeclarationInvocation.forward(to)",
        expected: 1,
        found: args.physical_arity(),
    })?;
    let authority = vm.current_native_caller_authority();
    vm.forward_attribute_declaration(args.receiver_index(), receiver, target, None, authority)
}

#[telos_native_macros::primitive(DeclarationInvocation, "forward(to,with)", abi = shape)]
pub fn declaration_forward_with(vm: &mut VM, receiver: Value, args: ArgumentView) -> VmDriveResult<CallOutcome> {
    let (Some(target), Some(replacement)) = (declaration_lane(vm, &args, 0), declaration_lane(vm, &args, 1)) else {
        return Err(RuntimeError::Arity {
            signature: "DeclarationInvocation.forward(to,with)",
            expected: 2,
            found: args.physical_arity(),
        }
        .into());
    };
    let authority = vm.current_native_caller_authority();
    vm.forward_attribute_declaration(args.receiver_index(), receiver, target, Some(replacement), authority)
}

#[telos_native_macros::primitive(DeclarationInvocation, "layoutGet(_)", types = "<T>(Unknown) -> T")]
pub fn declaration_layout_get(vm: &mut VM, receiver: &Value, args: &[Value]) -> PhResult<Value> {
    let [slot] = args else {
        return Err(RuntimeError::Arity {
            signature: "DeclarationInvocation.layoutGet(_)",
            expected: 1,
            found: args.len(),
        }
        .into());
    };
    vm.attribute_invocation_layout_get(*receiver, *slot)
}

#[telos_native_macros::primitive(DeclarationInvocation, "layoutSet(_,_)", types = "<T>(Unknown, T) -> Unknown")]
pub fn declaration_layout_set(vm: &mut VM, receiver: &Value, args: &[Value]) -> PhResult<Value> {
    let [slot, value] = args else {
        return Err(RuntimeError::Arity {
            signature: "DeclarationInvocation.layoutSet(_,_)",
            expected: 2,
            found: args.len(),
        }
        .into());
    };
    vm.attribute_invocation_layout_set(*receiver, *slot, *value)
}

#[telos_native_macros::primitive(DeclarationInvocation, "layoutGetOrInit(_,_)", abi = shape, types = "<T>(Unknown, Unknown) -> T")]
pub fn declaration_layout_get_or_init(vm: &mut VM, receiver: Value, args: ArgumentView) -> VmDriveResult<CallOutcome> {
    let (Some(slot), Some(initializer)) = (args.positional(vm, 0), args.positional(vm, 1)) else {
        return Err(RuntimeError::Arity {
            signature: "DeclarationInvocation.layoutGetOrInit(_,_)",
            expected: 2,
            found: args.physical_arity(),
        }
        .into());
    };
    vm.attribute_invocation_layout_get_or_init(args.receiver_index(), receiver, slot, initializer)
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
pub fn storage_load(vm: &mut VM, receiver: &Value, args: &[Value]) -> PhResult<Value> {
    if !args.is_empty() {
        return Err(RuntimeError::Arity {
            signature: "StorageCell.load",
            expected: 0,
            found: args.len(),
        }
        .into());
    }
    vm.storage_cell_load(*receiver).map_err(Into::into)
}

#[telos_native_macros::primitive(StorageCell, "store(_)")]
pub fn storage_store(vm: &mut VM, receiver: &Value, args: &[Value]) -> PhResult<Value> {
    if args.len() != 1 {
        return Err(RuntimeError::Arity {
            signature: "StorageCell.store(_)",
            expected: 1,
            found: args.len(),
        }
        .into());
    }
    vm.storage_cell_store(*receiver, args[0]).map_err(Into::into)
}
