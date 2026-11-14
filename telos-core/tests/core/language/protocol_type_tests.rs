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

protocol HasBalance { balance -> Int }
protocol MaybeFlush { optional flush() -> Unit }
protocol AcceptsInt { accept(_ x: Int) -> Int }
exact protocol OnlyBalance { balance -> Int }

checkBalance(_ x: Dynamic) -> Int {
    if x is HasBalance {
        x.balance
    } else {
        -1
    }
}

export r_pos: Bool = ((Account(42) as Dynamic) is HasBalance)
export r_neg: Bool = ((Account(42) as Dynamic) is not HasBalance)
export r_miss: Bool = ((Empty() as Dynamic) is HasBalance)
export r_miss_neg: Bool = ((Empty() as Dynamic) is not HasBalance)
export r_flow_ok: Int = checkBalance(Account(42))
export r_flow_miss: Int = checkBalance(Empty())
export r_opt: Bool = ((Empty() as Dynamic) is MaybeFlush)
export r_contra: Bool = ((WideParam() as Dynamic) is AcceptsInt)
export r_bad_ret: Bool = ((WideReturn() as Dynamic) is HasBalance)
export r_exact_wide: Bool = ((Account(42) as Dynamic) is OnlyBalance)
export r_union: Bool = ((Account(42) as Dynamic) is (Int | HasBalance))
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
