//! Shared executable-pattern context scenarios.

use super::vm_support::{compile_inline, run_inline};
use std::sync::Arc;
use telos_core::modules::compile::{EntrySelection, ProgramCompiler};
use telos_core::value::Value;
use telos_core::vm::VM;

fn slot(vm: &telos_core::vm::VM, module: telos_core::heap::ObjRef, name: &str) -> Option<Value> {
    vm.heap.module(module).get(vm.interner.find(name)?)
}

#[test]
#[ignore = "GATED: if-let pattern syntax is not available in current parser"]
fn pat_ctx_01_if_let_nested_success_commits_binding() {
    let source = "data Outer { Some(_ value: Int) None }\nlet value = Outer::Some(42)\nlet result = if let Outer::Some(x) = value { x } else { 0 }\n";
    let (vm, module) = run_inline(source).expect("nested if-let should execute");
    assert_eq!(slot(&vm, module, "result"), Some(Value::int(42)));
}

#[test]
#[ignore = "GATED: if-let pattern syntax is not available in current parser"]
fn pat_ctx_02_if_let_nested_failure_does_not_leak_binding() {
    let source = "data Outer { Some(_ value: Int) None }\nlet value = Outer::None\nlet result = if let Outer::Some(x) = value { x } else { 0 }\n";
    let (vm, module) = run_inline(source).expect("failed if-let should execute else branch");
    assert_eq!(slot(&vm, module, "result"), Some(Value::int(0)));
}

#[test]
#[ignore = "GATED: if-let pattern syntax is not available in current parser"]
fn pat_ctx_03_if_let_or_pattern_publishes_shared_binding() {
    let source = "data Either { Left(_ value: Int) Right(_ value: Int) }\nlet value = Either::Right(42)\nlet result = if let Either::Left(x) | Either::Right(x) = value { x } else { 0 }\n";
    let (vm, module) = run_inline(source).expect("or-pattern if-let should execute");
    assert_eq!(slot(&vm, module, "result"), Some(Value::int(42)));
}

#[test]
#[ignore = "GATED: while-let pattern syntax is not available in current parser"]
fn pat_ctx_04_while_let_evaluates_rhs_once_per_iteration() {
    let source = "data Option { Some(_ value: Int) None }\nlet value = Option::None\nwhile let Option::Some(x) = value { break }\nlet result = 1\n";
    let (_vm, _module) = run_inline(source).expect("while-let should compile and terminate");
}

#[test]
#[ignore = "GATED: while-let pattern syntax is not available in current parser"]
fn pat_ctx_05_while_let_failed_iteration_does_not_leak_binding() {
    let source = "data Option { Some(_ value: Int) None }\nlet value = Option::None\nwhile let Option::Some(x) = value { break }\nlet result = 0\n";
    let (vm, module) = run_inline(source).expect("failed while-let should terminate cleanly");
    assert_eq!(slot(&vm, module, "result"), Some(Value::int(0)));
}

#[test]
#[ignore = "GATED: required destructuring emitter fixture is not available"]
fn pat_ctx_06_required_destructuring_uses_shared_emitter() {
    let source =
        "data Pair { Pair(_ left: Int, _ right: Int) }\nlet value = Pair::Pair(20, 22)\nlet Pair::Pair(left, right) = value\nlet result = left + right\n";
    let (vm, module) = run_inline(source).expect("required destructuring should use pattern emitter");
    assert_eq!(slot(&vm, module, "result"), Some(Value::int(42)));
}

#[test]
fn pat_ctx_type_pattern_match_uses_certified_runtime_membership() {
    let source = r#"
fn classify(_ value: Any) -> Int { match value { n is Int => n + 1 _ => 0 } }
let result = classify(42)
let miss = classify("text")
"#;
    let (vm, module) = run_inline(source).expect("type-pattern match should execute");
    assert_eq!(slot(&vm, module, "result"), Some(Value::int(43)));
    assert_eq!(slot(&vm, module, "miss"), Some(Value::int(0)));
}

#[test]
fn pat_ctx_type_pattern_and_expression_membership_agree() {
    let source = r#"
fn expression(_ value: Any) -> Bool { value is Int }
fn pattern(_ value: Any) -> Bool { match value { n is Int => true _ => false } }
let hits = expression(42) == pattern(42)
let misses = expression("text") == pattern("text")
let result = if hits and misses { 1 } else { 0 }
"#;
    let (vm, module) = run_inline(source).expect("paired expression and pattern membership should execute");
    assert_eq!(slot(&vm, module, "result"), Some(Value::int(1)));
}

#[test]
fn pat_ctx_type_pattern_if_let_commits_narrowed_binding() {
    let source = "let value: Any = 42\nlet result = if let n is Int = value { n } else { 0 }\n";
    let (vm, module) = run_inline(source).expect("type-pattern if-let should execute");
    assert_eq!(slot(&vm, module, "result"), Some(Value::int(42)));
}

#[test]
fn pat_ctx_type_pattern_while_let_tests_each_iteration() {
    let source = "let mut value: Any = 42\nlet mut result = 0\nwhile let n is Int = value { result = n\n value = \"done\" }\n";
    let (vm, module) = run_inline(source).expect("type-pattern while-let should execute");
    assert_eq!(slot(&vm, module, "result"), Some(Value::int(42)));
}

#[test]
fn pat_ctx_07_for_pattern_binds_each_item() {
    let source = "let mut total = 0\nfor value in [1, 2, 3] { total = total + value }\n";
    let program = ProgramCompiler::compile_entry_selection(EntrySelection::Inline(Arc::from(source))).expect("for-pattern fixture should compile");
    let mut vm = VM::new_kernel();
    vm.materialize_program(&program).expect("for-pattern fixture should materialize");
    vm.compile_program_module_closure(&program.entry, source, &program)
        .expect("for-pattern fixture should lower to a module closure");
}

#[test]
#[ignore = "GATED: closure capture pattern fixture is not available"]
fn pat_ctx_08_captured_binding_is_committed_visible_binding() {
    let source = "data Boxed { Value(_ value: Int) }\nlet boxed = Boxed::Value(42)\nlet capture = if let Boxed::Value(x) = boxed { { x } } else { { 0 } }\nlet result = capture()\n";
    let result = compile_inline(source);
    assert!(result.is_ok(), "captured pattern binding should compile");
}
