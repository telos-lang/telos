//! Native members of the typed interception context `Invocation`.
//!
//! Covers `packages/universe/src/type/dispatch.telos`: `Invocation<S, Site, Arm>`.

use crate::error::{PhResult, RuntimeError};
use crate::value::Value;
use crate::vm::VM;

fn not_implemented(signature: &str, needs: &str) -> crate::error::PhError {
    RuntimeError::Message(format!("{signature} is not implemented yet: it needs {needs}")).into()
}

/// Checked view of the already-evaluated arguments at the selected arm's pack.
///
/// Placeholder: constructing a non-allocating argument projection over the
/// call window requires interception frame infrastructure not yet available.
#[telos_native_macros::primitive(Invocation, "arguments")]
pub fn invocation_arguments(_vm: &mut VM, _receiver: &Value, _args: &[Value]) -> PhResult<Value> {
    Err(not_implemented(
        "Invocation#arguments",
        "interception frame argument window projection",
    ))
}

/// Already-fixed generic arguments from the initiating call site.
///
/// Placeholder: extracting site generic arguments requires interception frame
/// call-key metadata not yet available.
#[telos_native_macros::primitive(Invocation, "typeArguments")]
pub fn invocation_type_arguments(_vm: &mut VM, _receiver: &Value, _args: &[Value]) -> PhResult<Value> {
    Err(not_implemented(
        "Invocation#typeArguments",
        "interception frame call-key type arguments projection",
    ))
}

/// Caller-site message projection, materialized only when requested.
///
/// Placeholder: lazy message materialization requires typed caller-contract
/// projection not yet available.
#[telos_native_macros::primitive(Invocation, "message")]
pub fn invocation_message(_vm: &mut VM, _receiver: &Value, _args: &[Value]) -> PhResult<Value> {
    Err(not_implemented(
        "Invocation#message",
        "caller-site message projection from interception frame",
    ))
}

/// Starts a fresh live send to `target` under the selected arm contract.
///
/// Placeholder: fresh live target sends require interception reselection
/// runtime not yet available.
#[telos_native_macros::primitive(Invocation, "forward(to)")]
pub fn invocation_forward(_vm: &mut VM, _receiver: &Value, _args: &[Value]) -> PhResult<Value> {
    Err(not_implemented(
        "Invocation#forward(to:)",
        "fresh live target send through interception runtime",
    ))
}

/// Continues the intercepted call with its original selected-arm arguments.
///
/// The native anchor is registered, but execution requires the interception
/// frame and fresh target-send machinery that are not yet available.
#[telos_native_macros::primitive(Invocation, "proceed()")]
pub fn invocation_proceed(_vm: &mut VM, _receiver: &Value, _args: &[Value]) -> PhResult<Value> {
    Err(not_implemented(
        "Invocation#proceed()",
        "interception-frame continuation state and fresh target send",
    ))
}

/// Continues the intercepted call with replacement selected-arm arguments.
///
/// Argument-shape validation and target sending require interception frame
/// infrastructure that is not yet available.
#[telos_native_macros::primitive(Invocation, "proceed(with)")]
pub fn invocation_proceed_with(_vm: &mut VM, _receiver: &Value, _args: &[Value]) -> PhResult<Value> {
    Err(not_implemented(
        "Invocation#proceed(with:)",
        "interception-frame continuation state and fresh target send",
    ))
}

/// Starts a fresh target send through an escaped `Proceed` capability.
///
/// The capability representation and captured continuation state are not yet
/// part of the runtime object model.
#[telos_native_macros::primitive(Proceed, "callWith(_)")]
pub fn proceed_call_with(_vm: &mut VM, _receiver: &Value, _args: &[Value]) -> PhResult<Value> {
    Err(not_implemented(
        "Proceed#callWith(_)",
        "captured interception continuation state and fresh target send",
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn not_implemented_message_is_non_empty() {
        let err = not_implemented("Invocation#message", "interception frame");
        assert!(format!("{err:?}").contains("Invocation#message"));
    }
}

