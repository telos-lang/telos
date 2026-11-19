//! Native members of the typed interception context `Invocation`.
//!
//! Covers `packages/universe/src/callable/dispatch.telos`: `Invocation<S, Site, Arm>`.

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
    let result = vm.interception_type_argument_pack(&call);
    vm.truncate_native_roots(roots);
    result.map_err(Into::into)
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
/// The explicit target uses the authority of the code that invoked
/// `forward(to:)`, never the hidden target's creator authority. The legacy
/// native ABI is retained for Universe-artifact compatibility; the VM records
/// the gateway caller authority in the active native context before entry.
#[telos_native_macros::primitive(Invocation, "forward(to)")]
pub fn invocation_forward(vm: &mut VM, receiver: &Value, args: &[Value]) -> crate::error::VmDriveResult<Value> {
    let target = *args.first().ok_or(RuntimeError::Arity {
        signature: "Invocation.forward(to)",
        found: args.len(),
        expected: 1,
    })?;
    let authority = vm.current_native_caller_authority();
    vm.resume_interception(*receiver, Some(target), None, false, Some(authority))
}

/// Starts a fresh live send to `target` with replacement selected-arm
/// arguments under the selected arm contract.
///
/// Authority is the caller's, as for `forward(to:)`; the replacement values
/// are checked against the captured selected-arm contract. A transforming
/// proxy's `Transformation.forward(to:with:)` reaches this with the source arm.
#[telos_native_macros::primitive(Invocation, "forward(to,with)")]
pub fn invocation_forward_with(vm: &mut VM, receiver: &Value, args: &[Value]) -> crate::error::VmDriveResult<Value> {
    let [target, arguments] = args else {
        return Err(RuntimeError::Arity {
            signature: "Invocation.forward(to,with)",
            found: args.len(),
            expected: 2,
        }
        .into());
    };
    let authority = vm.current_native_caller_authority();
    vm.resume_interception(*receiver, Some(*target), Some(*arguments), false, Some(authority))
}

/// Continues the intercepted call with its original selected-arm arguments.
///
/// Every call performs a fresh lookup against the captured target.
#[telos_native_macros::primitive(Invocation, "proceed()")]
pub fn invocation_proceed(vm: &mut VM, receiver: &Value, _args: &[Value]) -> crate::error::VmDriveResult<Value> {
    vm.resume_interception(*receiver, None, None, false, None)
}

/// Continues the intercepted call with replacement selected-arm arguments.
///
/// Replacement values are checked against the captured selected-arm contract.
#[telos_native_macros::primitive(Invocation, "proceed(with)")]
pub fn invocation_proceed_with(vm: &mut VM, receiver: &Value, args: &[Value]) -> crate::error::VmDriveResult<Value> {
    let arguments = *args.first().ok_or(RuntimeError::Arity { signature: "Invocation.proceed(with)", found: args.len(), expected: 1 })?;
    vm.resume_interception(*receiver, None, Some(arguments), false, None)
}

/// Starts a fresh target send through an escaped `Proceed` capability.
///
/// Heap-owned state keeps escaped capabilities repeatable and GC-traced.
#[telos_native_macros::primitive(Proceed, "call(with)")]
pub fn proceed_call_with(vm: &mut VM, receiver: &Value, args: &[Value]) -> crate::error::VmDriveResult<Value> {
    let arguments = *args.first().ok_or(RuntimeError::Arity { signature: "Proceed.call(with)", found: args.len(), expected: 1 })?;
    vm.resume_interception(*receiver, None, Some(arguments), true, None)
}

/// First-class repeatable continuation for the selected source arm.
///
/// The VM mints a fresh `Proceed` for each acquisition, registers its
/// declared-arm contract as a persistent world dependency and releases that
/// dependency when the capability is collected (INT-PROCEED-ESCAPABLE).
#[telos_native_macros::primitive(Invocation, "continuation")]
pub fn invocation_continuation(vm: &mut VM, receiver: &Value, _args: &[Value]) -> PhResult<Value> {
    vm.capture_proceed(*receiver).map_err(Into::into)
}
