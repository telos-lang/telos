//! Runtime `is` / `is not` over structural protocols (`REIFY-TYPETEST`).

use super::vm_support;
use telos_core::value::Value;

fn named(vm: &telos_core::vm::VM, module: telos_core::heap::ObjRef, name: &str) -> Option<Value> {
    let symbol = vm.interner.find(name)?;
    vm.heap.module(module).get(symbol)
}

fn run_protocol_project(source: &str) -> (telos_core::vm::VM, telos_core::heap::ObjRef) {
    let temp = tempfile::tempdir().expect("temporary project");
    let root = temp.path();
    std::fs::write(
        root.join("Archon.toml"),
        "[package]\nname = \"protocol_type_test\"\nnamespace = \"protocol_type_test\"\nversion = \"0.1.0\"\n[lib]\n[[bin]]\nname = \"protocol_type_test\"\nentry = \"protocol_type_test.main\"\n",
    )
    .expect("project manifest");
    let source_root = root.join("src");
    std::fs::create_dir_all(&source_root).expect("source directory");
    std::fs::write(source_root.join(".telos"), "expose .main\n").expect("package manifest");
    std::fs::write(source_root.join("main.telos"), source).expect("entry source");

    let program =
        telos_core::modules::compile::ProgramCompiler::compile_entry_selection(telos_core::modules::compile::EntrySelection::Project(root.to_path_buf()))
            .expect("protocol type test project compiles");
    let mut vm = vm_support::universe_vm();
    vm.run_compiled(&program).expect("protocol type test execution");
    let entry_id = program.initialization_order.last().expect("entry module");
    let module = vm.module_registry.get(entry_id).expect("entry module registered").object;
    (vm, module)
}

#[test]
fn runtime_is_protocol_checks_methods_variance_optionality_exactness_and_narrows_flow() {
    let source = r#"
class Account {
    _n: Int
    init Self(_ n: Int) { _n = n }
    balance -> Int { _n }
    deposit(_ amount: Int) -> Int { _n + amount }
}

class Empty {
    init Self() {}
}

class WideParam {
    init Self() {}
    accept(_ x: Any) -> Int { 1 }
}

class WideReturn {
    init Self() {}
    balance -> Any { 1 }
}

protocol HasBalance { balance -> Int; ... }
protocol MaybeFlush { optional flush() -> Unit; ... }
protocol AcceptsInt { accept(_ x: Int) -> Int; ... }
protocol OnlyBalance { balance -> Int }

class Probe {
    Self.toDyn(_ x: Dynamic) -> Dynamic { x }

    Self.checkBalance(_ x: Dynamic) -> Int {
        if x is HasBalance {
            x.balance
        } else {
            -1
        }
    }
}

export let r_pos: Bool = Probe.toDyn(Account(42)) is HasBalance
export let r_neg: Bool = Probe.toDyn(Account(42)) is not HasBalance
export let r_miss: Bool = Probe.toDyn(Empty()) is HasBalance
export let r_miss_neg: Bool = Probe.toDyn(Empty()) is not HasBalance
export let r_flow_ok: Int = Probe.checkBalance(Account(42))
export let r_flow_miss: Int = Probe.checkBalance(Empty())
export let r_opt: Bool = Probe.toDyn(Empty()) is MaybeFlush
export let r_contra: Bool = Probe.toDyn(WideParam()) is AcceptsInt
export let r_bad_ret: Bool = Probe.toDyn(WideReturn()) is HasBalance
export let r_exact_wide: Bool = Probe.toDyn(Account(42)) is OnlyBalance
export let r_union: Bool = Probe.toDyn(Account(42)) is (Int | HasBalance)
"#;

    let (vm, module) = run_protocol_project(source);
    assert_eq!(named(&vm, module, "r_pos").and_then(|v| v.as_bool()), Some(true));
    assert_eq!(named(&vm, module, "r_neg").and_then(|v| v.as_bool()), Some(false));
    assert_eq!(named(&vm, module, "r_miss").and_then(|v| v.as_bool()), Some(false));
    assert_eq!(named(&vm, module, "r_miss_neg").and_then(|v| v.as_bool()), Some(true));
    assert_eq!(named(&vm, module, "r_flow_ok").and_then(|v| v.as_int()), Some(42));
    assert_eq!(named(&vm, module, "r_flow_miss").and_then(|v| v.as_int()), Some(-1));
    assert_eq!(named(&vm, module, "r_opt").and_then(|v| v.as_bool()), Some(true));
    assert_eq!(named(&vm, module, "r_contra").and_then(|v| v.as_bool()), Some(true));
    assert_eq!(named(&vm, module, "r_bad_ret").and_then(|v| v.as_bool()), Some(false));
    assert_eq!(named(&vm, module, "r_exact_wide").and_then(|v| v.as_bool()), Some(false));
    assert_eq!(named(&vm, module, "r_union").and_then(|v| v.as_bool()), Some(true));
}

#[test]
fn reified_membership_distinguishes_native_and_class_specializations() {
    let (mut vm, module) = run_protocol_project(r#"
class Box<T> {
    _value: T
    init Self(_ value: T) { _value = value }
}
class Probe {
    Self.admits<T>(_ value: Any) -> Bool { value is T }
}
export let ints = List<Int>()
export let strings = List<String>()
export let boxed_int = Box<Int>(1)
export let boxed_string = Box<String>("one")
export let list_yes = Probe.admits<List<Int>>(ints)
export let list_no = Probe.admits<List<Int>>(strings)
export let class_yes = Probe.admits<Box<Int>>(boxed_int)
export let class_no = Probe.admits<Box<Int>>(boxed_string)
"#);
    for (name, expected) in [("list_yes", true), ("list_no", false), ("class_yes", true), ("class_no", false)] {
        assert_eq!(named(&vm, module, name).and_then(|value| value.as_bool()), Some(expected), "{name}");
    }
    let ints = named(&vm, module, "ints").unwrap();
    let strings = named(&vm, module, "strings").unwrap();
    let before = telos_core::typing::reify::runtime_type_of_value(&mut vm, ints);
    let other = telos_core::typing::reify::runtime_type_of_value(&mut vm, strings);
    assert_ne!(before, other, "the same native origin retains distinct type arguments");
    vm.force_gc();
    assert_eq!(telos_core::typing::reify::runtime_type_of_value(&mut vm, ints), before);
}
