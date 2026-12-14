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
//! `argumentTypes` and `decode<B>()` project the closed pack types `A` and `B`
//! onto the message's values in selector slot order (see
//! [`aligned_lane_types`]).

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
    /// The decoded selector, whose slots order the arguments.
    selector: telos_common::selector::Selector,
    /// The `arguments` pack value itself.
    arguments: Value,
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
        .product_seq_view(arguments)
        .ok_or_else(|| RuntimeError::Internal("Message.arguments is not a tuple or pack".into()))?;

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
        kind: selector.kind,
        selector,
        arguments,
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
    let viewer_module = vm.current_native_caller_authority().1.module;
    let result = vm.send_reified_message(target, message)?;
    let Some((_, _, expected)) = vm.message_runtime_type_arguments(message)? else {
        return Ok(result);
    };
    Ok(vm.check_result_boundary(parts.symbol, result, expected, viewer_module, "Message.send(to)")?)
}

/// Splits a closed pack type into its positional lanes (in order) and its
/// labeled lanes. Returns `None` for an open pack (a remainder), an optional
/// member, or a type that is not a pack.
fn pack_type_lanes(vm: &VM, ty: crate::typing::RuntimeTypeRef) -> Option<(Vec<crate::typing::RuntimeTypeRef>, Vec<(Box<str>, crate::typing::RuntimeTypeRef)>)> {
    use crate::typing::RuntimeTypeRef;
    use telos_type_meta::type_node::{AnonymousTupleRemainderRef, StructuralMemberPresenceRef, TypeNode};
    let mut positionals = Vec::new();
    let mut labeled = Vec::new();
    match ty {
        RuntimeTypeRef::Base { pool, node } => {
            let form = vm.typing_registry.get_pool(pool)?.bundle.types.get(node.0 as usize)?.form.clone();
            match form {
                TypeNode::Pack(pack) => {
                    if pack.positional_remainder != AnonymousTupleRemainderRef::None
                        || pack.labeled_remainder != AnonymousTupleRemainderRef::None
                        || pack.elements.iter().any(|element| element.presence != StructuralMemberPresenceRef::Required)
                    {
                        return None;
                    }
                    for element in pack.elements.iter() {
                        let lane = RuntimeTypeRef::Base { pool, node: element.ty };
                        match &element.label {
                            Some(label) => labeled.push((label.clone(), lane)),
                            None => positionals.push(lane),
                        }
                    }
                }
                TypeNode::TypePack(elements) => positionals.extend(elements.iter().map(|element| RuntimeTypeRef::Base { pool, node: *element })),
                TypeNode::LabeledTypePack(elements) => labeled.extend(
                    elements
                        .iter()
                        .map(|element| (element.label.clone(), RuntimeTypeRef::Base { pool, node: element.element })),
                ),
                _ => return None,
            }
        }
        RuntimeTypeRef::Overlay(id) => match vm.runtime_typing_context.overlay.type_node(id)? {
            crate::typing::overlay::RuntimeOverlayTypeNode::Pack(elements) => {
                for element in elements.iter() {
                    match &element.label {
                        Some(label) => labeled.push((label.clone(), element.ty)),
                        None => positionals.push(element.ty),
                    }
                }
            }
            _ => return None,
        },
    }
    Some((positionals, labeled))
}

/// Aligns the lanes of closed pack type `ty` with `selector`'s slots, in the
/// same order as [`MessageParts::ordered_arguments`]: one lane per slot, then
/// any remaining positional lane (a setter's assigned value). Returns `None`
/// when `ty` is not a closed pack or its lanes do not match the selector.
fn aligned_lane_types(vm: &VM, ty: crate::typing::RuntimeTypeRef, selector: &telos_common::selector::Selector) -> Option<Vec<crate::typing::RuntimeTypeRef>> {
    let (positionals, labeled) = pack_type_lanes(vm, ty)?;
    let mut positionals = positionals.into_iter();
    let mut ordered = Vec::with_capacity(selector.slots.len());
    for slot in selector.slots.iter() {
        match slot {
            SelectorSlot::Positional => ordered.push(positionals.next()?),
            SelectorSlot::Label(label) => ordered.push(labeled.iter().find(|(lane, _)| lane.as_ref() == label.as_str())?.1),
        }
    }
    ordered.extend(positionals);
    if labeled.len() != selector.slots.iter().filter(|slot| matches!(slot, SelectorSlot::Label(_))).count() {
        return None;
    }
    Some(ordered)
}

/// Signature: `Message.argumentTypes`
///
/// Reifies the caller-static argument types from the message's `A`, in
/// value/slot order. An unparameterized message, or one whose `A` is not a
/// closed pack matching its selector, reports each argument's exact runtime type.
#[telos_native_macros::primitive(Message, "argumentTypes")]
pub fn message_argument_types(vm: &mut VM, receiver: &Value, _args: &[Value]) -> PhResult<Value> {
    let parts = message_parts(vm, receiver)?;
    let declared = vm
        .message_runtime_type_arguments(*receiver)?
        .and_then(|(_, arguments, _)| aligned_lane_types(vm, arguments, &parts.selector))
        .filter(|lanes| lanes.len() == parts.ordered_arguments.len());
    let lanes = match declared {
        Some(lanes) => lanes,
        None => parts
            .ordered_arguments
            .iter()
            .map(|value| crate::typing::reify::runtime_type_of_value(vm, *value))
            .collect(),
    };
    let rooted = vm.stack.len();
    vm.stack.push(*receiver);
    let result = (|| -> PhResult<Value> {
        let mut descriptors = Vec::with_capacity(lanes.len());
        for lane in lanes {
            let descriptor = crate::typing::descriptor_materialize::reify_runtime_type(vm, lane)
                .map_err(|error| RuntimeError::Message(format!("Message argument type cannot be reified exactly: {error:?}")))?;
            vm.stack.push(descriptor);
            descriptors.push(descriptor);
        }
        crate::primitive::route_reflection::positional_pack(vm, descriptors)
    })();
    vm.stack.truncate(rooted);
    result
}

/// Resolves a one-payload `Result` variant (`Ok(_)` or `Error(_)`).
fn result_variant(vm: &VM, name: &str) -> Result<crate::adt::RuntimeVariantId, RuntimeError> {
    crate::modules::reflection_cache::ReflectionCache::universe_variant_id_with_arity(vm, telos_native_meta::UniverseKey::Result, name, 1)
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
///
/// Checks each argument, in selector slot order, against the matching lane of
/// the closed pack type `B`. Returns `Ok(arguments)` when every lane admits its
/// value, otherwise `Error(TypeError(site: Argument(selector, slot)))` for the
/// first slot that does not.
#[telos_native_macros::primitive(Message, "decode()")]
pub fn message_decode(vm: &mut VM, receiver: &Value, _args: &[Value]) -> PhResult<Value> {
    let parts = message_parts(vm, receiver)?;
    let target = vm
        .current_native_generic_type(0)
        .ok_or_else(|| RuntimeError::Message("Message.decode<B>() has no runtime type for B at this call site".into()))?;
    let lanes = aligned_lane_types(vm, target, &parts.selector)
        .filter(|lanes| lanes.len() == parts.ordered_arguments.len())
        .ok_or_else(|| RuntimeError::Message("Message.decode<B>() requires B to be a closed pack type matching the message selector".into()))?;
    let viewer = vm.current_viewer_module().map(|module| vm.heap.module(module).id.clone());
    let rooted = vm.stack.len();
    vm.stack.push(*receiver);
    let result = (|| -> PhResult<Value> {
        for (slot, (value, expected)) in parts.ordered_arguments.iter().zip(lanes).enumerate() {
            match crate::typing::membership::reflected_value_membership_with_viewer(vm, *value, expected, viewer.as_ref()) {
                crate::typing::membership::ReflectedMembership::Member => {}
                crate::typing::membership::ReflectedMembership::NotMember => {
                    let slot = u16::try_from(slot).map_err(|_| RuntimeError::Internal("Message.decode slot exceeds u16".into()))?;
                    let error = match vm.route_type_error(parts.symbol, slot, false, *value, expected)? {
                        RuntimeError::Raise { error, .. } => error,
                        other => return Err(other.into()),
                    };
                    vm.stack.push(error);
                    let variant = result_variant(vm, "Error")?;
                    return Ok(vm.construct_variant_value(variant, vec![error])?);
                }
                crate::typing::membership::ReflectedMembership::Unavailable => {
                    return Err(RuntimeError::Message("Message.decode<B>() requires unavailable runtime membership evidence".into()).into());
                }
            }
        }
        let variant = result_variant(vm, "Ok")?;
        Ok(vm.construct_variant_value(variant, vec![parts.arguments])?)
    })();
    vm.stack.truncate(rooted);
    result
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
    let Some(pack) = vm.product_seq_view(*arguments) else {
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
    let mut supplied_labels = pack
        .labeled_entries()
        .into_iter()
        .map(|(symbol, _)| vm.interner.lookup(symbol).to_string())
        .collect::<Vec<_>>();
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
    fn fixed_message_generics_survive_construction_resend_and_exact_invocation() {
        use crate::modules::compile::CompiledProgram;
        use crate::primitive::route_reflection::{dynamic_method_invoke, positional_pack};
        use crate::typing::descriptor_materialize::reify_top_descriptor;

        fn fixture() -> (tempfile::TempDir, CompiledProgram) {
            let scratch = tempfile::tempdir().unwrap();
            let root = scratch.path();
            std::fs::write(root.join("Archon.toml"), "[package]\nname = \"message_fixed_g_probe\"\nnamespace = \"message_fixed_g_probe\"\nversion = \"0.1.0\"\n[lib]\n[[bin]]\nname = \"message_fixed_g_probe\"\nentry = \"message_fixed_g_probe.main\"\n").unwrap();
            std::fs::create_dir_all(root.join("src")).unwrap();
            std::fs::write(root.join("src/.telos"), "expose .main\n").unwrap();
            std::fs::write(
                root.join("src/main.telos"),
                r#"
                from universe.reflect.type_descriptor import TypeDescriptor
                from universe.selector import Selector
                from universe.message import Message
                from universe.pack import Pack
                class Probe {
                    echo<T>(_ value: T) -> TypeDescriptor = TypeDescriptor.reflect<T>()
                }
                let probe = Probe()
                let selector = Selector.parse("echo(_)").unwrap
                let descriptor = probe.methodFor(selector).unwrap
                let acquired = Probe.acquire(descriptor).unwrap
                let empty = Message<Selector, Pack<Int>, TypeDescriptor>(for: selector, with: Pack(5)).unwrap.typeArguments.size
            "#,
            )
            .unwrap();
            let program = ProgramCompiler::compile_entry_selection(EntrySelection::Project(root.to_path_buf())).expect("fixed-G fixture compiles");
            (scratch, program)
        }

        let (_scratch, program) = fixture();
        let mut vm = VM::new();
        vm.run_compiled(&program).expect("fixed-G fixture executes");
        let module = vm.module_registry.get(&program.entry).unwrap().object;
        let binding = |vm: &mut VM, name: &str| {
            let symbol = vm.get_or_intern(name);
            vm.heap.module(module).get(symbol).unwrap()
        };
        let probe = binding(&mut vm, "probe");
        let acquired = binding(&mut vm, "acquired");
        assert_eq!(binding(&mut vm, "empty").as_int(), Some(0));
        let selector = vm.get_or_intern("echo(_)");
        let top = reify_top_descriptor(&mut vm).unwrap();
        let fixed = positional_pack(&mut vm, vec![top]).unwrap();
        let roots = vm.stack.len();
        let message = vm.reify_message_parts(selector, &[Value::int(5)], fixed, None).unwrap();
        vm.stack.truncate(roots);
        vm.stack.push(message);
        let generic_types = vm.message_fixed_generics(message).unwrap().unwrap();
        assert_eq!(generic_types.len(), 1);
        let resent = message_send_to(&mut vm, &message, &[probe]).unwrap();
        let variant = vm.runtime_variant_of(resent).unwrap();
        assert_eq!(vm.adt_registry.variant_descriptor(variant).unwrap().semantic_id.selector.name(), Some("Top"));
        let exact = dynamic_method_invoke(&mut vm, &acquired, &[message, probe]).unwrap();
        let variant = vm.runtime_variant_of(exact).unwrap();
        assert_eq!(vm.adt_registry.variant_descriptor(variant).unwrap().semantic_id.selector.name(), Some("Top"));
        vm.stack.truncate(roots);
    }

    /// Checked resend validates every captured rest element in both lanes.
    #[test]
    fn checked_message_admits_complete_and_split_rest_values() {
        let source = r#"
class Router {
  collect(***items: Int) -> Int { items.size }
  split(_ first: Int, *rest: Int, **opts: Int) -> Int { rest.size * 10 + opts.size }
}
let router = Router()
"#;
        let program = ProgramCompiler::compile_entry_selection(EntrySelection::Inline(Arc::from(source))).expect("rest fixture compiles");
        let mut vm = VM::new();
        vm.run_compiled(&program).expect("rest fixture executes");
        let module = vm.module_registry.get(&program.entry).unwrap().object;
        let router_name = vm.get_or_intern("router");
        let router = vm.heap.module(module).get(router_name).unwrap();
        let invalid = Value::bool(true);
        let valid = Value::int(1);
        for (name, good, expected, invalid_slots) in [
            ("collect(_,tag)", vec![valid, valid], 2, vec![0, 1]),
            ("split(_,_,tag)", vec![valid, valid, valid], 11, vec![0, 1, 2]),
        ] {
            let selector = vm.get_or_intern(name);
            let message = vm.reify_message(selector, &good, None).expect("valid Message");
            let result = message_send_to(&mut vm, &message, &[router]).expect("valid rest invocation");
            assert_eq!(result.as_int(), Some(expected));
            for index in invalid_slots {
                let mut bad = good.clone();
                bad[index] = invalid;
                let message = vm.reify_message(selector, &bad, None).expect("unchecked Message");
                let error = message_send_to(&mut vm, &message, &[router]).expect_err("invalid rest element must fail");
                assert!(error.to_string().contains("does not admit"), "{name} slot {index}: {error}");
            }
        }
    }

    /// A fixed label following rest contributes to G, but captured rest values do not.
    #[test]
    fn checked_message_infers_from_fixed_label_after_rest() {
        let source = r#"
class Router {
  pick<T>(*rest: Any, value: T) -> T = value
  lane(*rest: *(Int, Bool)) -> Int = rest.size
  genericLane<T>(*rest: *(T, Bool), value: T) -> T = value
}
let router = Router()
"#;
        let program = ProgramCompiler::compile_entry_selection(EntrySelection::Inline(Arc::from(source))).expect("mixed-rest fixture compiles");
        let mut vm = VM::new();
        vm.run_compiled(&program).expect("mixed-rest fixture executes");
        let module = vm.module_registry.get(&program.entry).unwrap().object;
        let router_name = vm.get_or_intern("router");
        let router = vm.heap.module(module).get(router_name).unwrap();

        for (name, args, expected) in [
            ("pick(_,value)", vec![Value::bool(true), Value::int(7)], 7),
            ("lane(_,_)", vec![Value::int(1), Value::bool(true)], 2),
            ("genericLane(_,_,value)", vec![Value::int(1), Value::bool(true), Value::int(7)], 7),
        ] {
            let selector = vm.get_or_intern(name);
            let message = vm.reify_message(selector, &args, None).expect("Message");
            let result = message_send_to(&mut vm, &message, &[router]).unwrap_or_else(|error| panic!("{name}: {error}"));
            assert_eq!(result.as_int(), Some(expected));
        }

        for (name, args) in [
            ("lane(_,_)", vec![Value::bool(true), Value::bool(true)]),
            ("lane(_)", vec![Value::int(1)]),
            ("genericLane(_,_,value)", vec![Value::bool(true), Value::bool(true), Value::int(7)]),
        ] {
            let selector = vm.get_or_intern(name);
            let message = vm.reify_message(selector, &args, None).expect("Message");
            assert!(
                message_send_to(&mut vm, &message, &[router]).is_err(),
                "{name} admitted an invalid captured lane"
            );
        }
    }

    #[test]
    fn checked_message_preserves_assigned_value_and_exact_labeled_rest() {
        let source = r#"
class Router {
  mut _state: Int
  init Self() { _state = 0 }
  item -> Int = _state
  item=(_ next: Int) -> Unit { _state = next }
  [_ index: Int]=(_ next: Int) -> Unit { _state = index + next }
  labeled(**items: **(tag: Bool)) -> Int = items.size
  complete(***items: ***(Int, tag: Bool)) -> Int = items.size
}
let router = Router()
"#;
        let program = ProgramCompiler::compile_entry_selection(EntrySelection::Inline(Arc::from(source))).expect("assigned and labeled lane fixture compiles");
        let mut vm = VM::new();
        vm.run_compiled(&program).expect("fixture executes");
        let module = vm.module_registry.get(&program.entry).unwrap().object;
        let router_name = vm.get_or_intern("router");
        let router = vm.heap.module(module).get(router_name).unwrap();
        for (name, args, expected) in [("item=(_)", vec![Value::int(5)], 5), ("[_]=(_)", vec![Value::int(2), Value::int(7)], 9)] {
            let selector = vm.get_or_intern(name);
            let message = vm.reify_message(selector, &args, None).expect("setter Message");
            message_send_to(&mut vm, &message, &[router]).expect("setter executes");
            let getter = vm.get_or_intern("item");
            assert_eq!(vm.send_dynamic(router, getter, &[]).unwrap().as_int(), Some(expected));
            let mut wrong = args;
            *wrong.last_mut().unwrap() = Value::bool(true);
            let message = vm.reify_message(selector, &wrong, None).expect("wrong setter Message");
            assert!(message_send_to(&mut vm, &message, &[router]).is_err(), "assigned lane must be checked");
            assert_eq!(
                vm.send_dynamic(router, getter, &[]).unwrap().as_int(),
                Some(expected),
                "rejected setter must not execute"
            );
        }
        for (name, args, expected) in [
            ("labeled(tag)", vec![Value::bool(true)], 1),
            ("complete(_,tag)", vec![Value::int(1), Value::bool(true)], 2),
        ] {
            let selector = vm.get_or_intern(name);
            let message = vm.reify_message(selector, &args, None).expect("lane Message");
            let result = message_send_to(&mut vm, &message, &[router]).unwrap_or_else(|error| panic!("{name}: {error}"));
            assert_eq!(result.as_int(), Some(expected));
            let mut wrong = args;
            *wrong.last_mut().unwrap() = Value::int(1);
            let message = vm.reify_message(selector, &wrong, None).expect("wrong lane Message");
            assert!(message_send_to(&mut vm, &message, &[router]).is_err(), "{name} admitted invalid labeled lane");
        }
    }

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

        let program = ProgramCompiler::compile_entry_selection(EntrySelection::Inline(Arc::from(source))).expect("Message route-parity fixture must compile");
        let mut vm = VM::new();
        vm.run_compiled(&program).expect("Message route-parity fixture must execute");
        let module = vm.module_registry.get(&program.entry).expect("entry module").object;

        let binding = |vm: &mut VM, name: &str| {
            let symbol = vm.get_or_intern(name);
            vm.heap.module(module).get(symbol).unwrap_or_else(|| panic!("missing fixture binding {name}"))
        };
        let router = binding(&mut vm, "router");
        let broad = binding(&mut vm, "broad");
        let narrow = binding(&mut vm, "narrow");
        let selector = vm.get_or_intern("route(_)");

        for (argument, expected) in [(broad, 1), (narrow, 2)] {
            let direct = vm.send_dynamic(router, selector, &[argument]).expect("ordinary Dynamic route send");
            let message = vm.reify_message(selector, &[argument], None).expect("VM reifies an unparameterized Message");
            let through_message = message_send_to(&mut vm, &message, &[router]).expect("Message.send(to) route send");

            assert_eq!(direct.as_int(), Some(expected));
            assert_eq!(
                through_message.as_int(),
                direct.as_int(),
                "Message.send(to) must reuse ordinary dynamic typed-route selection"
            );
        }
    }
}
