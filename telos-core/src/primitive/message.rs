//! Native members of the data-based `Message<A, R>`.
//!
//! A `Message` is ordinary source-owned data (`selector`, `typeArguments`,
//! `arguments`). These natives only read those components back and re-send the
//! operation; none of them mutates the message.
//!
//! Still unimplemented (blocked on the `TypeDescriptor` data migration, which
//! owns descriptor construction): `argumentTypes`, `expects`, `decode`, and
//! `Self.of`. The result check of `sendTo` against the reified `R`
//! (DSP-RESULT-EXPECTS) is likewise pending.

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

fn message_parts(vm: &VM, receiver: &Value) -> PhResult<MessageParts> {
    let not_message = || RuntimeError::Type {
        expected: "Message",
        found: receiver.type_name(),
    };
    let selector_value = vm.message_component(*receiver, MESSAGE_SELECTOR_COMPONENT).ok_or_else(not_message)?;
    let selector_object = selector_value
        .as_obj()
        .and_then(|id| vm.heap.as_selector(id))
        .ok_or_else(|| RuntimeError::Internal("Message.selector is not a Selector".into()))?;
    let arguments = vm.message_component(*receiver, MESSAGE_ARGUMENTS_COMPONENT).ok_or_else(not_message)?;
    let pack = vm
        .pack_view_value(arguments)
        .ok_or_else(|| RuntimeError::Internal("Message.arguments is not a pack".into()))?;

    let labels = pack.labeled_entries();
    let mut positionals = pack.positionals().into_iter();
    let mut ordered_arguments = Vec::with_capacity(pack.len());
    for slot in selector_object.selector.slots.iter() {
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
    Ok(MessageParts {
        symbol: selector_object.symbol,
        kind: selector_object.selector.kind.clone(),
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

/// Signature: `Message.sendTo(_)`
#[telos_native_macros::primitive(Message, "sendTo(_)")]
pub fn message_send_to(vm: &mut VM, receiver: &Value, args: &[Value]) -> crate::error::VmDriveResult<Value> {
    let target = *args.first().ok_or(RuntimeError::Arity {
        signature: "Message.sendTo(_)",
        found: args.len(),
        expected: 1,
    })?;
    let parts = message_parts(vm, receiver)?;
    // DSP-RESULT-EXPECTS: the result is not yet checked against the reified `R`.
    vm.send_dynamic(target, parts.symbol, &parts.ordered_arguments)
}
