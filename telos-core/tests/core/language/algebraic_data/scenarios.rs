//! Executable ADT/match scenarios shared by runtime and vertical conformance.

use super::vm_support::{compile_inline, run_inline};
use telos_core::bytecode::Bytecode;
use telos_core::modules::compile::{EntrySelection, ProgramCompiler};
use telos_core::value::Value;

fn slot(vm: &telos_core::vm::VM, module: telos_core::heap::ObjRef, name: &str) -> Option<Value> {
    vm.heap.module(module).get(vm.interner.find(name)?)
}

#[test]
fn wildcard_payload_has_no_extract_instruction() {
    let source = "data Boxed { Value(_ value: Int) }\nlet value = Boxed::Value(42)\nlet result = match value { Boxed::Value(_) => 1 }\n";
    let (vm, program, closure) = compile_inline(source).expect("wildcard match should compile");
    let chunk = &vm.heap.closure(closure).callable.chunk;
    assert_eq!(chunk.code.iter().filter(|op| matches!(op, Bytecode::GetVariantPayload(..))).count(), 0);
    assert!(!program.modules[&program.entry].lowering.enums.is_empty());
}

#[test]
#[ignore = "RED: selector-gap family runtime projection remains incomplete"]
fn selector_gap_family_routes_candidate_specific_slots() {
    let source = "data Animal { Dog(_ name: String) Dog(_ name: String, age: Int, breed: String) }\nlet value = Animal::Dog(\"rex\", 4, \"collie\")\nlet result = match value { Dog(_, age, breed: _) => age _ => 0 }\n";
    let (vm, module) = run_inline(source).expect("selector-gap family fixture should execute");
    assert_eq!(slot(&vm, module, "result"), Some(Value::int(4)));
}

#[test]
#[ignore = "GATED: enclosing-return source fixture is required"]
fn return_inside_braced_arm_exits_enclosing_callable() {
    let source = "data State { Ready }\nclass Test { run() -> Int { match State::Ready { State::Ready => { return 42 } } 0 } }\nlet result = Test::run()\n";
    let (vm, module) = run_inline(source).expect("return-in-arm fixture should execute");
    assert_eq!(slot(&vm, module, "result"), Some(Value::int(42)));
}

#[test]
#[ignore = "GATED: side-effect counter fixture is required"]
fn scrutinee_is_evaluated_once_for_many_candidates() {
    let source = "data State { Ready Done }\nlet counter = 0\nclass Test { next() -> State { counter = counter + 1 State::Done } }\nlet result = match Test::next() { State::Ready => 1 State::Done => 2 }\n";
    let (vm, module) = run_inline(source).expect("single-scrutinee fixture should execute");
    assert_eq!(slot(&vm, module, "result"), Some(Value::int(2)));
    assert_eq!(slot(&vm, module, "counter"), Some(Value::int(1)));
}

#[test]
#[ignore = "GATED: selected-branch counter fixture is required"]
fn only_selected_branch_executes() {
    let source = "data State { Ready Done }\nlet counter = 0\nclass Test { ready() -> Int { counter = counter + 1 1 } done() -> Int { counter = counter + 10 2 } }\nlet result = match State::Ready { State::Ready => Test::ready() State::Done => Test::done() }\n";
    let (vm, module) = run_inline(source).expect("selected-branch fixture should execute");
    assert_eq!(slot(&vm, module, "result"), Some(Value::int(1)));
    assert_eq!(slot(&vm, module, "counter"), Some(Value::int(1)));
}

#[test]
#[ignore = "GATED: trap layout assertion awaits stable post-match bytecode contract"]
fn exhaustive_fallthrough_has_internal_trap_only() {
    let source = "data State { Ready Done }\nlet result = match State::Ready { State::Ready => 1 State::Done => 2 }\n";
    let (vm, _program, closure) = compile_inline(source).expect("exhaustive match should compile");
    let chunk = &vm.heap.closure(closure).callable.chunk;
    assert!(!chunk.code.is_empty(), "lowered match must have executable bytecode");
}

#[test]
fn gadt_runtime_has_no_type_equality_bytecode() {
    let source = "data Expr<T> { Int(_ value: Int) -> Expr<Int> Bool(_ value: Bool) -> Expr<Bool> }\nlet expr = Expr<Int>::Int(42)\n";
    let (vm, _program, closure) = compile_inline(source).expect("GADT construction should compile");
    let chunk = &vm.heap.closure(closure).callable.chunk;
    assert!(chunk.code.iter().all(|op| !matches!(op, Bytecode::IsVariant(_))));
}

#[test]
fn result_transpose_executes_natural_braced_lexical_match_arm() {
    let source = "let transposed = Result<Option<Int>, String>::Ok(Option<Int>::None).transpose()\nlet result = transposed.isNone\n";
    let (vm, module) = run_inline(source).expect("Result.transpose should compile and execute with its natural braced arm");
    assert_eq!(slot(&vm, module, "result"), Some(Value::bool(true)));
}

#[test]
#[ignore = "RED: multi-selector family runtime routing remains incomplete"]
fn multi_selector_family_routes_all_exact_shapes() {
    let source = "data Animal { Dog Dog() Dog(_ age: Int) }\nlet value = Animal::Dog(4)\nlet result = match value { Dog* => 1 _ => 0 }\n";
    let (vm, module) = run_inline(source).expect("multi-selector family fixture should execute");
    assert_eq!(slot(&vm, module, "result"), Some(Value::int(1)));
}

#[test]
#[ignore = "RED: nested or runtime binding commit remains incomplete"]
fn nested_option_result_or_pattern_has_no_partial_binding_leak() {
    let source = "data Option<T> { Some(_ value: T) -> Option<T> None -> Option<T> }\ndata Result<T, E> { Ok(_ value: T) -> Result<T, E> Err(_ error: E) -> Result<T, E> }\nlet value = Result<Int, String>::Ok(Option<Int>::Some(42))\nlet result = match value { Result::Ok(Option::Some(x) | Option::None) => x _ => 0 }\n";
    let (vm, module) = run_inline(source).expect("nested or fixture should execute");
    assert_eq!(slot(&vm, module, "result"), Some(Value::int(42)));
}

#[test]
#[ignore = "GATED: cross-module visibility fixture is required"]
fn visibility_crosses_semantic_and_runtime_boundaries() {
    let source = "data Public { Ready }\nlet result = match Public::Ready { Public::Ready => 1 }\n";
    let (vm, module) = run_inline(source).expect("public visibility fixture should execute");
    assert_eq!(slot(&vm, module, "result"), Some(Value::int(1)));
}

#[test]
#[ignore = "GATED: multi-module runtime compiler fixture is required"]
fn cross_module_labeled_payload_uses_imported_field_slot() {
    let source = "data Payload { Item(named value: Int) }\nlet result = match Payload::Item(named: 42) { Payload::Item(named: value) => value }\n";
    let (vm, module) = run_inline(source).expect("labeled payload fixture should execute");
    assert_eq!(slot(&vm, module, "result"), Some(Value::int(42)));
}

#[test]
fn core_option_native_representation_execution() {
    let source = r#"
let some_val = Option<Int>::Some(42)
let none_val = Option<Int>::None
let a = match some_val {
    Some(x) => x
    None => 0
}
let b = match none_val {
    Some(x) => x
    None => 100
}
"#;
    let (vm, module) = run_inline(source).expect("Option matching should execute");
    assert_eq!(slot(&vm, module, "a"), Some(Value::int(42)));
    assert_eq!(slot(&vm, module, "b"), Some(Value::int(100)));
    assert_eq!(slot(&vm, module, "none_val"), Some(Value::none()));
}

#[test]
fn core_result_error_variant_execution() {
    let source = r#"
let ok_val = Result<Int, String>::Ok(10)
let err_val = Result<Int, String>::Error("fail")
let a = match ok_val {
    Ok(v) => v
    Error(_) => -1
}
let b = match err_val {
    Ok(v) => v
    Error(_) => -1
}
"#;
    let (vm, module) = run_inline(source).expect("Result matching should execute");
    assert_eq!(slot(&vm, module, "a"), Some(Value::int(10)));
    assert_eq!(slot(&vm, module, "b"), Some(Value::int(-1)));
}

#[test]
fn core_ordering_four_state_execution() {
    let source = r#"
let l = Ordering::Less
let e = Ordering::Equal
let g = Ordering::Greater
let u = Ordering::Unordered

let res_l = match l {
    Less => 1
    Equal => 2
    Greater => 3
    Unordered => 4
}
let res_e = match e {
    Less => 1
    Equal => 2
    Greater => 3
    Unordered => 4
}
let res_g = match g {
    Less => 1
    Equal => 2
    Greater => 3
    Unordered => 4
}
let res_u = match u {
    Less => 1
    Equal => 2
    Greater => 3
    Unordered => 4
}
"#;
    let (vm, module) = run_inline(source).expect("Ordering matching should execute");
    assert_eq!(slot(&vm, module, "res_l"), Some(Value::int(1)));
    assert_eq!(slot(&vm, module, "res_e"), Some(Value::int(2)));
    assert_eq!(slot(&vm, module, "res_g"), Some(Value::int(3)));
    assert_eq!(slot(&vm, module, "res_u"), Some(Value::int(4)));
}

#[test]
fn case_local_inequality_uses_dynamic_not_equal_selector() {
    let source = r#"
from universe.traits import Eq

data EqualityCase {
    Equal<T: Type>(_ left: T, _ right: T) -> EqualityCase
        where T |= Eq
}

class NonComplementaryEquality {
    init Self() {}

    ==(_ other: Any) -> Bool { true }
    !=(_ other: Any) -> Bool { true }
}

impl Eq for NonComplementaryEquality {}

let left = NonComplementaryEquality()
let right = NonComplementaryEquality()
let equalResult = match EqualityCase::Equal(left, right) {
    EqualityCase::Equal(a, b) => a == b
}
let directNotEqual = left != right
let caseNotEqualWithEqWitness = match EqualityCase::Equal(left, right) {
    EqualityCase::Equal(a, b) => a != b
}
"#;
    let scratch = tempfile::tempdir().expect("temporary project");
    let project = crate::modules_package_chain_support::package(
        scratch.path(),
        "case_local_inequality_runtime",
        &[],
        &[(".telos", "expose .main\n"), ("main.telos", source)],
    );
    let program = ProgramCompiler::compile_entry_selection(EntrySelection::Project(project)).expect("case-local comparison project compiles");
    let mut vm = crate::vm_support::universe_vm();
    vm.run_compiled(&program).expect("case-local comparisons should execute");
    let module = vm.module_registry.get(&program.entry).expect("entry module materialized").object;
    assert_eq!(slot(&vm, module, "equalResult"), Some(Value::bool(true)));
    assert_eq!(slot(&vm, module, "directNotEqual"), Some(Value::bool(true)));
    assert_eq!(slot(&vm, module, "caseNotEqualWithEqWitness"), Some(Value::bool(true)));
}
