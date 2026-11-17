//! Native members of the data-based `Message<TSel, A, R>`.
//!
//! A `Message` is ordinary source-owned data (`selector`, `typeArguments`,
//! `arguments`). These natives only read those components back and re-send the
//! operation; none of them mutates the message.
//!
//! `expects` reads the caller-retained `R` directly from the exact
//! `Message<TSel, A, R>` runtime specialization and materializes it through the
//! source-owned descriptor reifier. `send(to)` checks its result against that
//! same reified `R` (DSP-RESULT-EXPECTS). Construction from Telos code is the
//! source member `Self(for:with:)`, which checks the shape here
//! (`rawShapeAgrees`, MSG-OF-CHECKED) and then uses the data constructor, so
//! the caller's `TSel`, `A` and `R` come from its generic environment.
//! Remaining work is `argumentTypes` and `decode`; these require exact
//! complete-pack projection.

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

/// Whether a selector of `kind` carries an assigned value as the final
/// positional argument, outside its slots (MSG-ASSIGNED-IN-PACK).
fn assigns_value(kind: &SelectorKind) -> bool {
    matches!(kind, SelectorKind::Setter | SelectorKind::SubscriptSet)
}

/// Signature: `Message.assigned`
#[telos_native_macros::primitive(Message, "assigned")]
pub fn message_assigned(vm: &mut VM, receiver: &Value, _args: &[Value]) -> PhResult<Value> {
    let parts = message_parts(vm, receiver)?;
    if assigns_value(&parts.kind) {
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
    let message = *receiver;
    let parts = message_parts(vm, receiver)?;
    let rooted = vm.stack.len();
    vm.stack.push(message);
    let result = send_checked(vm, message, target, &parts);
    vm.stack.truncate(rooted);
    result
}

/// Sends `parts` to `target`, then checks the result against the message's
/// reified `R` (DSP-RESULT-EXPECTS). An unparameterized message expects `Any`.
fn send_checked(vm: &mut VM, message: Value, target: Value, parts: &MessageParts) -> crate::error::VmDriveResult<Value> {
    use crate::typing::membership::{ReflectedMembership, reflected_value_membership};
    let result = vm.send_dynamic(target, parts.symbol, &parts.ordered_arguments)?;
    let Some((_, _, expected)) = vm.message_runtime_type_arguments(message)? else {
        return Ok(result);
    };
    vm.stack.push(result);
    match reflected_value_membership(vm, result, expected) {
        ReflectedMembership::Member => Ok(result),
        ReflectedMembership::NotMember => Err(vm.result_type_error(parts.symbol, result, expected)?.into()),
        ReflectedMembership::Unavailable => Err(RuntimeError::Message(
            "Message.send(to): the expected result type has no complete runtime membership test".into(),
        )
        .into()),
    }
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

/// Signature: `Message::rawShapeAgrees(_,_)`
///
/// MSG-OF-CHECKED shape test used by the source constructor
/// `Self(for:with:)`. The pack agrees with the selector when it has one
/// positional per positional slot (plus the assigned value of a setter or
/// subscript setter) and exactly the selector's labels.
#[telos_native_macros::primitive(Message, "rawShapeAgrees(_,_)", side = class, visibility = internal)]
pub fn message_raw_shape_agrees(vm: &mut VM, _receiver: &Value, args: &[Value]) -> PhResult<Value> {
    let [selector, arguments] = args else {
        return Err(RuntimeError::Arity {
            signature: "Message.rawShapeAgrees(_,_)",
            found: args.len(),
            expected: 2,
        }
        .into());
    };
    let Some(selector) = vm.decode_selector_value(*selector) else {
        return Ok(Value::bool(false));
    };
    let Some(pack) = vm.pack_view_value(*arguments) else {
        return Ok(Value::bool(false));
    };
    let mut expected_positionals = selector.slots.iter().filter(|slot| matches!(slot, SelectorSlot::Positional)).count();
    if assigns_value(&selector.kind) {
        expected_positionals += 1;
    }
    if pack.positionals().len() != expected_positionals {
        return Ok(Value::bool(false));
    }
    let mut expected_labels = selector
        .slots
        .iter()
        .filter_map(|slot| match slot {
            SelectorSlot::Label(label) => Some(label.as_str()),
            SelectorSlot::Positional => None,
        })
        .collect::<Vec<_>>();
    let mut supplied_labels = pack.labeled_entries().into_iter().map(|(symbol, _)| vm.interner.lookup(symbol).to_string()).collect::<Vec<_>>();
    expected_labels.sort_unstable();
    supplied_labels.sort_unstable();
    Ok(Value::bool(expected_labels.iter().copied().eq(supplied_labels.iter().map(String::as_str))))
}


#[cfg(test)]
mod tests {
    use super::*;
    use crate::modules::compile::{EntrySelection, ProgramCompiler};
    use std::sync::Arc;

    #[test]
    fn message_send_to_matches_direct_typed_route_selection() {
        let source = r#"
base class A {}
class A1 is A {}

class Router {
  route(_ x: A) -> Int = 1
  route(_ x: A1) -> Int = 2
}

let router = Router()
let broad = A()
let narrow = A1()
"#;

        let program = ProgramCompiler::compile_entry_selection(EntrySelection::Inline(Arc::from(source)))
            .expect("Message route-parity fixture must compile");
        let mut vm = VM::new();
        vm.run_compiled(&program)
            .expect("Message route-parity fixture must execute");
        let module = vm
            .module_registry
            .get(&program.entry)
            .expect("entry module")
            .object;

        let binding = |vm: &mut VM, name: &str| {
            let symbol = vm.get_or_intern(name);
            vm.heap
                .module(module)
                .get(symbol)
                .unwrap_or_else(|| panic!("missing fixture binding {name}"))
        };
        let router = binding(&mut vm, "router");
        let broad = binding(&mut vm, "broad");
        let narrow = binding(&mut vm, "narrow");
        let selector = vm.get_or_intern("route(_)");

        for (argument, expected) in [(broad, 1), (narrow, 2)] {
            let direct = vm
                .send_dynamic(router, selector, &[argument])
                .expect("ordinary Dynamic route send");
            let message = vm
                .reify_message(selector, &[argument], None)
                .expect("VM reifies an unparameterized Message");
            let through_message = message_send_to(&mut vm, &message, &[router])
                .expect("Message.send(to) route send");

            assert_eq!(direct.as_int(), Some(expected));
            assert_eq!(
                through_message.as_int(),
                direct.as_int(),
                "Message.send(to) must reuse ordinary dynamic typed-route selection"
            );
        }
    }
}
