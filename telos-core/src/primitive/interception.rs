//! Native members of the typed interception context `Invocation`.
//!
//! Covers `packages/universe/src/type/dispatch.telos`: `Invocation<S, Site, Arm>`.

use crate::error::{PhResult, RuntimeError};
use crate::value::Value;
use crate::vm::VM;

/// Checked view of the already-evaluated arguments at the selected arm's pack.
///
/// The immutable Pack is built from GC-owned captured argument values.
#[telos_native_macros::primitive(Invocation, "arguments")]
pub fn invocation_arguments(vm: &mut VM, receiver: &Value, _args: &[Value]) -> PhResult<Value> {
    let call = vm.interception_call(*receiver, false)?;
    vm.message_argument_pack(call.selector, &call.arguments).map_err(Into::into)
}

/// Already-fixed generic arguments from the initiating call site.
///
/// These arguments are fixed before interception and retained across escape.
#[telos_native_macros::primitive(Invocation, "typeArguments")]
pub fn invocation_type_arguments(vm: &mut VM, receiver: &Value, _args: &[Value]) -> PhResult<Value> {
    let call = vm.interception_call(*receiver, false)?;
    let roots = vm.stack.len();
    vm.stack.push(*receiver);
    let result = (|| {
        let mut values = Vec::with_capacity(call.type_arguments.len());
        for &argument in &call.type_arguments {
            let descriptor = crate::typing::descriptor_materialize::reify_runtime_type(vm, argument)
                .map_err(|error| RuntimeError::Message(format!("interception type argument cannot be reified: {error:?}")))?;
            vm.stack.push(descriptor);
            values.push(descriptor);
        }
        crate::product::finish_pack_value(vm, values, Vec::new())
    })();
    vm.stack.truncate(roots);
    result
}

/// Caller-site message projection, materialized only when requested.
///
/// The cached Message keeps the initiating caller's exact A/R specialization.
#[telos_native_macros::primitive(Invocation, "message")]
pub fn invocation_message(vm: &mut VM, receiver: &Value, _args: &[Value]) -> PhResult<Value> {
    vm.interception_message(*receiver)
}

/// Starts a fresh live send to `target` under the selected arm contract.
///
/// Lookup uses the captured authority and fixed generic arguments.
#[telos_native_macros::primitive(Invocation, "forward(to)")]
pub fn invocation_forward(vm: &mut VM, receiver: &Value, args: &[Value]) -> crate::error::VmDriveResult<Value> {
    let target = *args.first().ok_or(RuntimeError::Arity { signature: "Invocation.forward(to)", found: args.len(), expected: 1 })?;
    vm.resume_interception(*receiver, Some(target), None, false)
}

/// Continues the intercepted call with its original selected-arm arguments.
///
/// Every call performs a fresh lookup against the captured target.
#[telos_native_macros::primitive(Invocation, "proceed()")]
pub fn invocation_proceed(vm: &mut VM, receiver: &Value, _args: &[Value]) -> crate::error::VmDriveResult<Value> {
    vm.resume_interception(*receiver, None, None, false)
}

/// Continues the intercepted call with replacement selected-arm arguments.
///
/// Replacement values are checked against the captured selected-arm contract.
#[telos_native_macros::primitive(Invocation, "proceed(with)")]
pub fn invocation_proceed_with(vm: &mut VM, receiver: &Value, args: &[Value]) -> crate::error::VmDriveResult<Value> {
    let arguments = *args.first().ok_or(RuntimeError::Arity { signature: "Invocation.proceed(with)", found: args.len(), expected: 1 })?;
    vm.resume_interception(*receiver, None, Some(arguments), false)
}

/// Starts a fresh target send through an escaped `Proceed` capability.
///
/// Heap-owned state keeps escaped capabilities repeatable and GC-traced.
#[telos_native_macros::primitive(Proceed, "callWith(_)")]
pub fn proceed_call_with(vm: &mut VM, receiver: &Value, args: &[Value]) -> crate::error::VmDriveResult<Value> {
    let arguments = *args.first().ok_or(RuntimeError::Arity { signature: "Proceed.callWith(_)", found: args.len(), expected: 1 })?;
    vm.resume_interception(*receiver, None, Some(arguments), true)
}
