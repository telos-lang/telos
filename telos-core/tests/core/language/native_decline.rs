//! LANG014 P3 WP5: native operator refusal travels on the private control
//! channel, never as an observable sentinel value.

use super::vm_support;
use telos_core::interpret::Interpreter;
use telos_core::value::Value;

fn eval_source(src: &str, var_name: &str) -> Result<(telos_core::vm::VM, Value), String> {
    let (vm, module) = vm_support::run_inline(src).map_err(|e| e.to_string())?;
    let sym = vm.interner.find(var_name).ok_or_else(|| format!("variable `{var_name}` not interned"))?;
    let value = vm.heap.module(module).get(sym).ok_or_else(|| format!("variable `{var_name}` not found"))?;
    Ok((vm, value))
}

fn compile_project_source(src: &str) -> Result<(tempfile::TempDir, telos_core::modules::compile::CompiledProgram), String> {
    use telos_core::modules::compile::{EntrySelection, ProgramCompiler};

    let scratch = tempfile::tempdir().map_err(|e| e.to_string())?;
    let root = scratch.path();
    std::fs::create_dir_all(root.join("src")).map_err(|e| e.to_string())?;
    std::fs::write(root.join("Archon.toml"),
        "[package]\nname = \"decline_probe\"\nnamespace = \"decline_probe\"\nversion = \"0.1.0\"\n[lib]\n[[bin]]\nname = \"decline_probe\"\nentry = \"decline_probe.main\"\n"
    ).map_err(|e| e.to_string())?;
    std::fs::write(root.join("src/.telos"), "expose .main\n").map_err(|e| e.to_string())?;
    std::fs::write(root.join("src/main.telos"), src).map_err(|e| e.to_string())?;
    let program = ProgramCompiler::compile_entry_selection(EntrySelection::Project(root.to_path_buf())).map_err(|e| e.to_string())?;
    Ok((scratch, program))
}

fn eval_project_source(src: &str, var_name: &str) -> Result<(telos_core::vm::VM, Value), String> {
    let (_scratch, program) = compile_project_source(src)?;
    let mut vm = telos_core::vm::VM::new();
    vm.run_compiled(&program).map_err(|e| e.to_string())?;
    let entry = program.initialization_order.last().ok_or("entry module absent")?;
    let module = vm.module_registry.get(entry).ok_or("entry module not registered")?.object;
    let symbol = vm.interner.find(var_name).ok_or_else(|| format!("variable `{var_name}` not interned"))?;
    let value = vm.heap.module(module).get(symbol).ok_or_else(|| format!("variable `{var_name}` not found"))?;
    Ok((vm, value))
}

/// A native direct candidate (`Int.+(_)`) refuses a foreign operand and the
/// reflected source candidate answers.
#[test]
fn native_direct_candidate_declines_to_reflected_source_candidate() {
    let (_interp, value) = eval_source(
        r#"
class Meters {
  mut _amount: Int
  init Self(_ amount: Int) { _amount = amount }

  +(from other: Int) -> Int {
    return other * 100 + _amount
  }
}
let result = 2 + Meters(7)
"#,
        "result",
    )
    .expect("reflected source candidate must answer after native decline");
    assert_eq!(value.as_int(), Some(207));
}

/// A native refusal outside a bilateral probe is an ordinary
/// `Unsupported::Member` raise, not a returned value.
#[test]
fn explicit_send_selected_body_refusal_raises_unsupported_member() {
    let error = eval_source(
        r#"
class Left() {
  +(_ other: Right) -> Int { unsupported() }
}
class Right() {
  +(from other: Left) -> Int { 42 }
}
let result = Left().+(Right())
"#,
        "result",
    )
    .err()
    .expect("explicit selected-body refusal must raise");
    assert!(error.contains("does not support"), "unexpected error: {error}");
}

#[test]
fn typed_route_admission_miss_declines_to_reflected_candidate() {
    let (_, result) = eval_source(
        r#"
class First {}
class Second {}
class Left() {
  +(_ other: First) -> Int { 10 }
  +(_ other: Second) -> Int { 20 }
}
class Right() { +(from other: Left) -> Int { 42 } }
class Opaque { Self.pass(_ value: Dynamic) -> Dynamic { value } }
let result = Left() + Opaque.pass(Right())
"#,
        "result",
    )
    .expect("a typed route admission miss should try the reflected candidate");
    assert_eq!(result.as_int(), Some(42));
}

const GENERIC_PRODUCT_OPERATOR_PROBE: &str = r#"
trait Payload {}
data Token(_ value: Int)
impl Payload for Token {}
data Quantity<T>(_ value: T)
impl<T> Quantity<T> {
  *<R>(_ other: Quantity<R>) -> Int where R |= Payload { 17 }
}
data Tariff(_ rate: Int)
impl Tariff {
  *(from quantity: Quantity<Token>) -> Int { quantity.value.value * self.rate }
}
class Opaque { Self.pass(_ value: Dynamic) -> Dynamic { value } }
"#;

#[test]
fn generic_product_operand_explicit_send_does_not_reflect() {
    let source = format!("{GENERIC_PRODUCT_OPERATOR_PROBE}\nlet result = Opaque.pass(Quantity(Token(6))).*(Tariff(7))");
    let error = eval_project_source(&source, "result").err().expect("explicit send must fail");
    assert!(error.contains("expected Quantity<Dynamic>, got Tariff"), "unexpected error: {error}");
}

#[test]
fn generic_product_operand_match_keeps_direct_candidate() {
    let source = format!("{GENERIC_PRODUCT_OPERATOR_PROBE}\nlet result = Quantity(Token(6)) * Quantity(Token(7))");
    let (_, result) = eval_project_source(&source, "result").expect("the applicable direct candidate must still run");
    assert_eq!(result.as_int(), Some(17));
}

#[test]
fn typed_route_admission_miss_on_explicit_send_does_not_reflect() {
    let error = eval_source(
        r#"
class First {}
class Second {}
class Left() {
  +(_ other: First) -> Int { 10 }
  +(_ other: Second) -> Int { 20 }
}
class Right() { +(from other: Left) -> Int { 42 } }
class Opaque { Self.pass(_ value: Dynamic) -> Dynamic { value } }
let result = Left().+(Opaque.pass(Right()))
"#,
        "result",
    )
    .err()
    .expect("an explicit send with no admitting arm must fail");
    assert!(error.contains("expected"), "unexpected error: {error}");
}

#[test]
fn selected_typed_arm_decline_does_not_retry_a_less_specific_arm() {
    let (_, result) = eval_source(
        r#"
base class General {}
base class Specific is General {}
class Left() {
  +(_ other: General) -> Int { 7 }
  +(_ other: Specific) -> Int { unsupported() }
}
class Right() is Specific { +(from other: Left) -> Int { 42 } }
class Opaque { Self.pass(_ value: Dynamic) -> Dynamic { value } }
let result = Left() + Opaque.pass(Right())
"#,
        "result",
    )
    .expect("a selected arm's decline should try the reflected orientation");
    assert_eq!(result.as_int(), Some(42));
}

#[test]
fn typed_route_matches_mixed_positional_and_labeled_slots() {
    let (_, result) = eval_project_source(
        r#"
class A() {}
class B() {}
class Receiver() {
  f(_ number: Int, to value: A) -> Int { 1 }
  f(_ number: Int, to value: B) -> Int { 2 }
}
class Opaque { Self.pass(_ value: Dynamic) -> Dynamic { value } }
let result = Receiver().f(3, to: Opaque.pass(B()))
"#,
        "result",
    )
    .expect("route selection must use the labeled value in its selector slot");
    assert_eq!(result.as_int(), Some(2));
}

#[test]
fn typed_route_miss_raises_catchable_structured_type_error() {
    check_typed_route_miss("work.on(TypeError) |e| { e }");
}

#[test]
fn typed_route_miss_survives_unrelated_handler_and_cleanup_at_root() {
    check_typed_route_miss(
        r#"|| {
  || { work.on(Unrelated) |e| { 99 } }.ensure || { cleanups = cleanups + 1 }
}.on(Error) |e| { if cleanups == 1 { e } else { 0 } }"#,
    );
}

fn check_typed_route_miss(handler: &str) {
    let definitions = r#"
from universe.diagnostic.type_error import TypeError
class A() {}
class B() {}
class Wrong() {}
class Receiver() {
  f(_ value: A) -> Int { 1 }
  f(_ value: B) -> Int { 2 }
}
class Opaque { Self.pass(_ value: Dynamic) -> Dynamic { value } }
class Unrelated is Error {}
let mut cleanups = 0
let work = || { Receiver().f(Opaque.pass(Wrong())) }
"#;
    let (vm, result) = eval_project_source(&format!("{definitions}let result = {handler}\n"), "result")
        .expect("a route miss should raise a directly catchable TypeError");
    let telos_core::heap::Object::Data(data) = vm.heap.get(result.as_obj().expect("structured TypeError")) else {
        panic!("expected a TypeError data value")
    };
    assert_eq!(vm.data_registry.descriptor(data.descriptor).unwrap().semantic_owner.name.as_ref(), "TypeError");
    let expected = vm.get_data_component(result, 0).expect("expected type descriptor");
    let telos_core::heap::Object::Typing(expected) = vm.heap.get(expected.as_obj().expect("expected union descriptor")) else {
        panic!("expected a union type descriptor")
    };
    assert_eq!(vm.heap.class(expected.class).name, "UnionType");
    let actual = vm.get_data_component(result, 1).expect("actual type descriptor");
    let telos_core::heap::Object::Class(actual) = vm.heap.get(actual.as_obj().expect("actual nominal descriptor")) else {
        panic!("expected a nominal actual type")
    };
    assert_eq!(actual.name, "Wrong");
    let site = vm.get_data_component(result, 2).expect("type check site");
    let variant = vm.runtime_variant_of(site).expect("site variant");
    let descriptor = vm.adt_registry.variant_descriptor(variant).expect("registered site variant");
    assert_eq!(descriptor.semantic_id.owner.name.as_ref(), "TypeCheckSite");
    assert_eq!(descriptor.semantic_id.family().unwrap().base_name.as_ref(), "Argument");
    let selector = vm.case_payload_at(site, 0).expect("site selector");
    let selector = vm.decode_selector_value(selector).expect("expected a selector");
    assert_eq!(selector.to_string(), "f(_)");
    assert_eq!(vm.case_payload_at(site, 1).expect("site slot").as_int(), Some(0));
}

#[test]
fn typed_route_checks_shared_narrow_slot_at_dynamic_boundary() {
    let error = eval_source(
        r#"
class Shared {}
class Wrong() {}
class A() {}
class B() {}
class Receiver() {
  f(_ first: Shared, _ second: A) -> Int { 1 }
  f(_ first: Shared, _ second: B) -> Int { 2 }
}
class Opaque { Self.pass(_ value: Dynamic) -> Dynamic { value } }
let result = Receiver().f(Opaque.pass(Wrong()), Opaque.pass(A()))
"#,
        "result",
    )
    .err()
    .expect("a Dynamic value outside the shared slot contract must fail");
    assert!(
        error.contains("expected Shared, got Wrong at f(_,_) slot 0"),
        "a shared fixed slot must reject with the structured route mismatch: {error}"
    );
}

/// Bitwise native refusal through bilateral lowering with no reflected
/// candidate exhausts the operator instead of leaking a private value.
#[test]
fn native_refusal_without_reflected_candidate_exhausts_operator() {
    let error = eval_source(
        r#"
class Opaque { Self.pass(_ value: Dynamic) -> Dynamic { value } }
let text = Opaque.pass("text")
let result = 5 & text
"#,
        "result",
    )
    .err()
    .expect("bilateral exhaustion must raise");
    assert!(error.contains("&"), "unexpected error: {error}");
}

/// No `Unsupported.instance` sentinel exists to observe or root.
#[test]
fn no_unsupported_sentinel_is_exported_or_rooted() {
    let interp = Interpreter::new();
    assert!(interp.vm.universe_global(&["diagnostic", "unsupported"], "unsupported").is_none());
}

fn assert_unsupported_member(vm: &telos_core::vm::VM, value: Value, expected_selector: &str) {
    let variant = vm.runtime_variant_of(value).expect("expected a structured sum error");
    let descriptor = vm.adt_registry.variant_descriptor(variant).expect("registered error variant");
    assert_eq!(descriptor.semantic_id.owner.name.as_ref(), "Unsupported");
    assert_eq!(descriptor.semantic_id.family().unwrap().base_name.as_ref(), "Member");
    let selector = vm.case_payload_at(value, 1).expect("member selector payload");
    let Some(selector) = vm.decode_selector_value(selector) else {
        panic!("expected a selector payload")
    };
    assert_eq!(selector.to_string(), expected_selector);
}

#[test]
fn ordinary_helper_cannot_decline_its_callers_candidate() {
    let (vm, result) = eval_project_source(
        r#"
from universe.feature.unsupported import Unsupported
class Left() {
  +(_ other: Right) -> Int { self.validate(); 1 }
  validate() -> Unit { unsupported() }
}
class Right() { +(from other: Left) -> Int { 42 } }
let result = || { Left() + Right() }.on(Unsupported) |e| { e }
"#,
        "result",
    )
    .expect("helper's Unsupported must be catchable");
    assert_unsupported_member(&vm, result, "validate()");
}

#[test]
fn nested_lexical_closure_declines_its_member_candidate() {
    let (_, result) = eval_source(
        r#"
class Left() {
  +(_ other: Right) -> Int {
    let refuse = || { unsupported() }
    refuse()
    1
  }
}
class Right() { +(from other: Left) -> Int { 42 } }
let result = Left() + Right()
"#,
        "result",
    )
    .expect("nested lexical closure should decline to the reflected candidate");
    assert_eq!(result.as_int(), Some(42));
}

#[test]
fn escaped_closure_does_not_decline_a_later_candidate() {
    let (vm, result) = eval_project_source(
        r#"
from universe.feature.unsupported import Unsupported
class Left() { +(_ other: Right) -> Dynamic { || { unsupported() } } }
class Right() { +(from other: Left) -> Dynamic { 42 } }
class Later {
  _saved: Dynamic
  init Self(_ saved: Dynamic) { _saved = saved }
  +(_ other: LaterRight) -> Int { _saved(); 1 }
}
class LaterRight() { +(from other: Later) -> Int { 42 } }
let saved = Left() + Right()
let result = || { Later(saved) + LaterRight() }.on(Unsupported) |e| { e }
"#,
        "result",
    )
    .expect("escaped closure should raise Unsupported in a later probe");
    assert_unsupported_member(&vm, result, "+(_)");
}

#[test]
fn cross_fiber_closure_cannot_decline_its_live_parent_candidate() {
    let (vm, result) = eval_project_source(
        r#"
from universe.feature.unsupported import Unsupported
class Left() {
  +(_ other: Right) -> Dynamic {
    let child = Fiber(|| { || { unsupported() }.on(Unsupported) |e| { e } })
    child.call()
  }
}
class Right() { +(from other: Left) -> Int { 42 } }
let result = Left() + Right()
"#,
        "result",
    )
    .expect("foreign fiber should catch an ordinary Unsupported");
    assert_unsupported_member(&vm, result, "+(_)");
}

#[test]
fn cleanup_error_supersedes_decline_without_fallback() {
    let (_, result) = eval_source(
        r#"
class CleanupError is Error { init Self(_ msg) { super(msg) } }
class Left() {
  +(_ other: Right) -> Int {
    || { unsupported() }.ensure || { throw CleanupError("cleanup") }
    1
  }
}
class Right() { +(from other: Left) -> Int { 42 } }
let result = || { Left() + Right() }.on(CleanupError) |_| { 71 }
"#,
        "result",
    )
    .expect("cleanup error should be catchable");
    assert_eq!(result.as_int(), Some(71));
}

#[test]
fn ordinary_candidate_error_propagates_without_fallback() {
    let (_, result) = eval_source(
        r#"
class CandidateError is Error { init Self(_ msg) { super(msg) } }
class Left() { +(_ other: Right) -> Int { throw CandidateError("candidate") } }
class Right() { +(from other: Left) -> Int { 42 } }
let result = || { Left() + Right() }.on(CandidateError) |_| { 71 }
"#,
        "result",
    )
    .expect("candidate error should be catchable");
    assert_eq!(result.as_int(), Some(71));
}

#[test]
fn unimplemented_candidate_raises_structured_error_without_fallback() {
    let (vm, result) = eval_project_source(
        r#"
from universe.diagnostic.unimplemented import Unimplemented
class Left() { +(_ other: Right) -> Int { unimplemented() } }
class Right() { +(from other: Left) -> Int { 42 } }
let result = || { Left() + Right() }.on(Unimplemented) |e| { e }
"#,
        "result",
    )
    .expect("Unimplemented should be catchable");
    let telos_core::heap::Object::Data(data) = vm.heap.get(result.as_obj().expect("structured Unimplemented")) else {
        panic!("expected a structured data error")
    };
    let descriptor = vm.data_registry.descriptor(data.descriptor).unwrap();
    assert_eq!(descriptor.semantic_owner.name.as_ref(), "Unimplemented");
    let selector = vm.get_data_component(result, 1).expect("selector payload");
    let Some(selector) = vm.decode_selector_value(selector) else {
        panic!("expected a selector payload")
    };
    assert_eq!(selector.to_string(), "+(_)");
}

#[test]
fn unreachable_candidate_is_fatal_and_terminal_without_cleanup_or_siblings() {
    use std::sync::Arc;
    use telos_core::modules::compile::{EntrySelection, ProgramCompiler};

    let source = r#"
class Watch {
  mut _events: Int
  init Self() { _events = 0 }
  mark(_ digit: Int) -> Unit { _events = _events * 10 + digit }
}
class Left {
  _watch: Watch
  init Self(_ watch: Watch) { _watch = watch }
  mark(_ digit: Int) -> Unit { _watch.mark(digit) }
  +(_ other: Right) -> Int {
    || { unreachable() }.ensure || { self.mark(2) }
    1
  }
}
class Right() { +(from other: Left) -> Int { other.mark(4); 42 } }
let watch = Watch()
System.schedule(|| { watch.mark(1) })
|| { Left(watch) + Right() }.on(Error) |_| { watch.mark(3); 71 }
"#;
    let program = ProgramCompiler::compile_entry_selection(EntrySelection::Inline(Arc::from(source))).expect("compile fatal probe");
    let entry_id = program.initialization_order.last().unwrap().clone();
    let mut interp = Interpreter::new();
    let error = interp.vm.run_compiled(&program).expect_err("unreachable must escape guest error handlers");
    assert!(error.is_fatal(), "expected a fatal VM fault: {error}");
    assert!(interp.vm.fatal_fault().is_some(), "the VM must remain terminal");
    assert!(interp.vm.drive().is_err(), "a terminal VM must reject another drive");
    assert!(
        interp
            .vm
            .initialize_program(&program)
            .expect_err("terminal VM must reject initialization")
            .is_fatal()
    );
    let module = interp.vm.module_registry.get(&entry_id).expect("entry module").object;
    let watch = interp.vm.heap.module(module).get(interp.vm.interner.find("watch").unwrap()).unwrap();
    let events = interp.vm.heap.instance(watch.as_obj().unwrap()).slots[0];
    assert_eq!(events.as_int(), Some(0), "cleanup, fallback, handler and sibling must not run");
}

#[test]
fn fatal_in_reentrant_native_key_callback_reaches_host_unchanged() {
    use telos_core::error::VmDriveError;

    let source = r#"
from universe.traits import Eq, Hash
class Watch() {
  mut _events: Int = 0
  mark(_ digit: Int) -> Unit { _events = _events * 10 + digit }
}
class Key() { hash -> Int { unreachable() } }
impl Eq for Key {}
impl Hash for Key {}
let watch = Watch()
let map = Map<Key, Int>()
System.schedule(|| { watch.mark(1) })
|| { || { map.setting(1, for: Key()) }.ensure || { watch.mark(2) } }.on(Error) |_| { watch.mark(3) }
"#;
    let (_scratch, program) = compile_project_source(source).expect("compile nested fatal probe");
    let entry_id = program.initialization_order.last().unwrap().clone();
    let mut vm = telos_core::vm::VM::new();
    let VmDriveError::Fatal(fault) = vm.run_compiled(&program).expect_err("nested native callback must propagate fatal") else {
        panic!("nested callback returned a guest error")
    };
    assert_eq!(fault.kind, telos_core::error::FatalFaultKind::Unreachable);
    assert_eq!(fault.member.as_deref(), Some("hash"));
    assert!(
        fault.trace.iter().any(|entry| entry.callable == "hash"),
        "fatal trace retains the guest callback"
    );
    assert!(
        matches!(vm.drive(), Err(VmDriveError::Fatal(again)) if again == fault),
        "the terminal VM returns the same fault"
    );
    assert!(matches!(vm.initialize_program(&program), Err(VmDriveError::Fatal(again)) if again == fault));
    let module = vm.module_registry.get(&entry_id).expect("entry module").object;
    let watch = vm.heap.module(module).get(vm.interner.find("watch").unwrap()).unwrap();
    let events = vm.heap.instance(watch.as_obj().unwrap()).slots[0];
    assert_eq!(events.as_int(), Some(0), "cleanup, handler and sibling must not run after the fatal");
}
