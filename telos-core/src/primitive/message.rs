//! Native members of the data-based `Message<TSel, A, R>`.
//!
//! A `Message` is ordinary source-owned data (`selector`, `typeArguments`,
//! `arguments`). These natives only read those components back and re-send the
//! operation; none of them mutates the message.
//!
//! `expects` reads the caller-retained `R` directly from the exact
//! `Message<TSel, A, R>` runtime specialization and materializes it through the
//! source-owned descriptor reifier. Remaining work is `argumentTypes`,
//! `decode`, and `Self.of`; these require exact complete-pack projection.
//! The result check of `sendTo` against reified `R` (DSP-RESULT-EXPECTS)
//! remains coupled to that checked-message path.

use crate::error::{PhResult, RuntimeError};
use crate::value::Value;
use crate::vm::VM;
use crate::vm::message::{MESSAGE_ARGUMENTS_COMPONENT, MESSAGE_SELECTOR_COMPONENT};
use telos_common::selector::{SelectorKind, SelectorSlot};

/// The decoded selector and arguments of a reified message.
struct MessageParts {
    /// Exact selector symbol that the message sends.
    symbol: crate::interner::Symbol,
    /// Selector kind, which decides whether the final argument is an assigned value.
    kind: SelectorKind,
    /// Arguments in selector slot order, followed by a setter's assigned value.
    ordered_arguments: Vec<Value>,
}

fn message_parts(vm: &mut VM, receiver: &Value) -> PhResult<MessageParts> {
    let not_message = || RuntimeError::Type {
        expected: "Message",
        found: receiver.type_name(),
    };
    let selector_value = vm.message_component(*receiver, MESSAGE_SELECTOR_COMPONENT).ok_or_else(not_message)?;
    let selector = vm
        .decode_selector_value(selector_value)
        .ok_or_else(|| RuntimeError::Internal("Message.selector is not a Selector".into()))?;
    let arguments = vm.message_component(*receiver, MESSAGE_ARGUMENTS_COMPONENT).ok_or_else(not_message)?;
    let pack = vm
        .pack_view_value(arguments)
        .ok_or_else(|| RuntimeError::Internal("Message.arguments is not a pack".into()))?;

    let labels = pack.labeled_entries();
    let mut positionals = pack.positionals().into_iter();
    let mut ordered_arguments = Vec::with_capacity(pack.len());
    for slot in selector.slots.iter() {
        match slot {
            SelectorSlot::Positional => ordered_arguments.push(
                positionals
                    .next()
                    .ok_or_else(|| RuntimeError::Internal("Message.arguments has fewer positionals than the selector".into()))?,
            ),
            SelectorSlot::Label(label) => {
                let value = labels
                    .iter()
                    .find(|(symbol, _)| vm.interner.lookup(*symbol) == label.as_str())
                    .map(|(_, value)| *value)
                    .ok_or_else(|| RuntimeError::Internal(format!("Message.arguments lacks label `{label}`")))?;
                ordered_arguments.push(value);
            }
        }
    }
    // MSG-ASSIGNED-IN-PACK: a setter's assigned value has no slot and stays last.
    ordered_arguments.extend(positionals);
    let symbol = vm.get_or_intern(&selector.encode());
    Ok(MessageParts {
        symbol,
        kind: selector.kind.clone(),
        ordered_arguments,
    })
}

/// Signature: `Message.assigned`
#[telos_native_macros::primitive(Message, "assigned")]
pub fn message_assigned(vm: &mut VM, receiver: &Value, _args: &[Value]) -> PhResult<Value> {
    let parts = message_parts(vm, receiver)?;
    if parts.kind == SelectorKind::Setter {
        if let Some(&assigned) = parts.ordered_arguments.last() {
            return Ok(assigned.wrap_some()?);
        }
    }
    Ok(Value::none())
}

/// Signature: `Message#send(to)`
#[telos_native_macros::primitive(Message, "send(to)")]
pub fn message_send_to(vm: &mut VM, receiver: &Value, args: &[Value]) -> crate::error::VmDriveResult<Value> {
    let target = *args.first().ok_or(RuntimeError::Arity {
        signature: "Message.send(to)",
        found: args.len(),
        expected: 1,
    })?;
    let parts = message_parts(vm, receiver)?;
    // DSP-RESULT-EXPECTS: the result is not yet checked against the reified `R`.
    vm.send_dynamic(target, parts.symbol, &parts.ordered_arguments)
}

fn unimplemented_member(signature: &'static str) -> RuntimeError {
    RuntimeError::Message(format!(
        "{signature} is not implemented yet: it needs the data-based TypeDescriptor reflection of the reified A and R"
    ))
}

/// Signature: `Message.argumentTypes`
#[telos_native_macros::primitive(Message, "argumentTypes")]
pub fn message_argument_types(_vm: &mut VM, _receiver: &Value, _args: &[Value]) -> PhResult<Value> {
    Err(unimplemented_member("Message.argumentTypes").into())
}

/// Signature: `Message.expects`
#[telos_native_macros::primitive(Message, "expects")]
pub fn message_expects(vm: &mut VM, receiver: &Value, _args: &[Value]) -> PhResult<Value> {
    match vm.message_runtime_type_arguments(*receiver)? {
        Some((_, _, result)) => crate::typing::descriptor_materialize::reify_runtime_type(vm, result)
            .map_err(|error| RuntimeError::Message(format!("Message expected result type cannot be reified exactly: {error:?}")).into()),
        None => crate::typing::descriptor_materialize::reify_top_descriptor(vm)
            .map_err(|error| RuntimeError::Message(format!("unparameterized Message expected result type cannot be reified: {error:?}")).into()),
    }
}

/// Signature: `Message.decode()`
#[telos_native_macros::primitive(Message, "decode()")]
pub fn message_decode(_vm: &mut VM, _receiver: &Value, _args: &[Value]) -> PhResult<Value> {
    Err(unimplemented_member("Message.decode").into())
}

/// Signature: `Message::call(for,with)`
#[telos_native_macros::primitive(Message, "call(for,with)", side = class)]
pub fn message_of(_vm: &mut VM, _receiver: &Value, _args: &[Value]) -> PhResult<Value> {
    Err(unimplemented_member("Message.call(for,with)").into())
}
