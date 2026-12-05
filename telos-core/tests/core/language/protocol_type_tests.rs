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

class Box<+T> {
    _value: T
    init Self(_ value: T) { _value = value }
}

class InvBox<T> {
    _value: T
    init Self(_ value: T) { _value = value }
}

class Bank {
    init Self() {}
    open(_ amount: Int) -> Account { Account(amount) }
    close(_ amount: Int) -> Empty { Empty() }
}

class Probe {
    Self.toAny(_ x: Any) -> Any { x }

    Self.checkBalance(_ x: Any) -> Int {
        if x is HasBalance {
            x.balance
        } else {
            -1
        }
    }
}

export let r_pos: Bool = Probe.toAny(Account(42)) is HasBalance
export let r_neg: Bool = Probe.toAny(Account(42)) is not HasBalance
export let r_miss: Bool = Probe.toAny(Empty()) is HasBalance
export let r_miss_neg: Bool = Probe.toAny(Empty()) is not HasBalance
export let r_flow_ok: Int = Probe.checkBalance(Account(42))
export let r_flow_miss: Int = Probe.checkBalance(Empty())
export let r_opt: Bool = Probe.toAny(Empty()) is MaybeFlush
export let r_contra: Bool = Probe.toAny(WideParam()) is AcceptsInt
export let r_bad_ret: Bool = Probe.toAny(WideReturn()) is HasBalance
export let r_exact_wide: Bool = Probe.toAny(Account(42)) is OnlyBalance
export let r_union: Bool = Probe.toAny(Account(42)) is (Int | HasBalance)
export let r_mixed_pair_yes: Bool = Probe.toAny((1, "ok")) is ((Int, String) | HasBalance)
export let r_mixed_proto_yes: Bool = Probe.toAny(Account(7)) is ((Int, String) | HasBalance)
export let r_mixed_no: Bool = Probe.toAny(Empty()) is ((Int, String) | HasBalance)
export let r_box_cov_yes: Bool = Probe.toAny(Box<Account>(Account(1))) is Box<HasBalance>
export let r_box_cov_no: Bool = Probe.toAny(Box<Empty>(Empty())) is Box<HasBalance>
export let r_box_inv_no: Bool = Probe.toAny(InvBox<Account>(Account(1))) is InvBox<HasBalance>
export let r_fn_yes: Bool = Probe.toAny((Bank >> #open(_)).bind(Bank())) is ((Int) -> HasBalance)
export let r_fn_no: Bool = Probe.toAny((Bank >> #close(_)).bind(Bank())) is ((Int) -> HasBalance)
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
    assert_eq!(named(&vm, module, "r_mixed_pair_yes").and_then(|v| v.as_bool()), Some(true));
    assert_eq!(named(&vm, module, "r_mixed_proto_yes").and_then(|v| v.as_bool()), Some(true));
    assert_eq!(named(&vm, module, "r_mixed_no").and_then(|v| v.as_bool()), Some(false));
    assert_eq!(named(&vm, module, "r_box_cov_yes").and_then(|v| v.as_bool()), Some(true));
    assert_eq!(named(&vm, module, "r_box_cov_no").and_then(|v| v.as_bool()), Some(false));
    assert_eq!(named(&vm, module, "r_box_inv_no").and_then(|v| v.as_bool()), Some(false));
    assert_eq!(named(&vm, module, "r_fn_yes").and_then(|v| v.as_bool()), Some(true));
    assert_eq!(named(&vm, module, "r_fn_no").and_then(|v| v.as_bool()), Some(false));
}

#[test]
fn type_pattern_membership_agrees_with_expression_for_reified_and_surface_targets() {
    let (vm, module) = run_protocol_project(
        r#"
class Box<T> {
    _value: T
    init Self(_ value: T) { _value = value }
}
class Account {
    init Self() {}
    balance -> Int { 42 }
}
class Empty {
    init Self() {}
}
protocol HasBalance { balance -> Int; ... }

class Probe {
    Self.expression<T>(_ value: Any) -> Bool { value is T }
    Self.pattern<T>(_ value: Any) -> Bool {
        match value { x is T => true _ => false }
    }
    Self.surfaceExpression(_ value: Any) -> Bool { value is HasBalance }
    Self.surfacePattern(_ value: Any) -> Bool {
        match value { x is HasBalance => true _ => false }
    }
    Self.appliedPattern(_ value: Any) -> Bool {
        match value { x is Box<Int> => true _ => false }
    }
    Self.unionPattern(_ value: Any) -> Bool {
        match value { x is (Int | String) => true _ => false }
    }
}
let intBox = Box<Int>(1)
let stringBox = Box<String>("one")
export let generic_yes = Probe.pattern<Box<Int>>(intBox) and Probe.expression<Box<Int>>(intBox)
export let generic_no = not Probe.pattern<Box<Int>>(stringBox) and not Probe.expression<Box<Int>>(stringBox)
export let native_yes = Probe.pattern<List<Int>>(List<Int>()) and Probe.expression<List<Int>>(List<Int>())
export let native_no = not Probe.pattern<List<Int>>(List<String>()) and not Probe.expression<List<Int>>(List<String>())
export let applied_yes = Probe.appliedPattern(intBox)
export let applied_no = not Probe.appliedPattern(stringBox)
export let tuple_yes = Probe.pattern<(Int, String)>((1, "ok")) and Probe.expression<(Int, String)>((1, "ok"))
export let tuple_no = not Probe.pattern<(Int, String)>((1, 2)) and not Probe.expression<(Int, String)>((1, 2))
export let union_yes = Probe.unionPattern("ok") and Probe.expression<(Int | String)>("ok")
export let union_no = not Probe.unionPattern(true) and not Probe.expression<(Int | String)>(true)
export let surface_yes = Probe.surfacePattern(Account()) and Probe.surfaceExpression(Account())
export let surface_no = not Probe.surfacePattern(Empty()) and not Probe.surfaceExpression(Empty())
"#,
    );
    for name in [
        "generic_yes",
        "generic_no",
        "native_yes",
        "native_no",
        "applied_yes",
        "applied_no",
        "tuple_yes",
        "tuple_no",
        "union_yes",
        "union_no",
        "surface_yes",
        "surface_no",
    ] {
        assert_eq!(named(&vm, module, name).and_then(|value| value.as_bool()), Some(true), "{name}");
    }
}

#[test]
fn reified_membership_distinguishes_native_and_class_specializations() {
    let (mut vm, module) = run_protocol_project(
        r#"
type NumRec = { x: Int }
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
export let tuple_yes = Probe.admits<(Int, String)>((1, "ok"))
export let tuple_no = Probe.admits<(Int, String)>((1, 2))
export let union_yes = Probe.admits<(Int | String)>("ok")
export let union_no = Probe.admits<(Int | String)>(true)
export let rec_yes = Probe.admits<NumRec>({ x: 1 })
export let rec_no = Probe.admits<NumRec>({ x: "no" })
"#,
    );
    for (name, expected) in [
        ("list_yes", true),
        ("list_no", false),
        ("class_yes", true),
        ("class_no", false),
        ("tuple_yes", true),
        ("tuple_no", false),
        ("union_yes", true),
        ("union_no", false),
        ("rec_yes", true),
        ("rec_no", false),
    ] {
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

#[test]
fn literal_values_retain_reified_types() {
    let (vm, module) = run_protocol_project(
        r#"
class Probe {
    Self.admits<T>(_ value: Any) -> Bool { value is T }
    Self.make<T>(_ value: T) -> Any { |x: T| { true } }
}
let ints: List<Int> = [1, 2]
let nested: List<List<Int>> = [[1]]
let array: Array<Int> = [1, 2]
let vector: Vector<Int, 2> = <Int, 2>[1, 2]
let block = |x: Int| { x > 0 }
export let list_yes = Probe.admits<List<Int>>(ints)
export let list_no = Probe.admits<List<String>>(ints)
export let nested_yes = Probe.admits<List<List<Int>>>(nested)
export let nested_no = Probe.admits<List<List<String>>>(nested)
export let array_yes = Probe.admits<Array<Int>>(array)
export let array_no = Probe.admits<Array<String>>(array)
export let vector_yes = Probe.admits<Vector<Int, 2>>(vector)
export let vector_no = Probe.admits<Vector<String, 2>>(vector)
export let block_yes = Probe.admits<((Int) -> Bool)>(block)
export let block_no = Probe.admits<((String) -> Bool)>(block)
export let generic_yes = Probe.admits<((Int) -> Bool)>(Probe.make<Int>(1))
export let generic_no = Probe.admits<((String) -> Bool)>(Probe.make<Int>(1))
"#,
    );
    for (name, expected) in [
        ("list_yes", true),
        ("list_no", false),
        ("nested_yes", true),
        ("nested_no", false),
        ("array_yes", true),
        ("array_no", false),
        ("vector_yes", true),
        ("vector_no", false),
        ("block_yes", true),
        ("block_no", false),
        ("generic_yes", true),
        ("generic_no", false),
    ] {
        assert_eq!(named(&vm, module, name).and_then(|value| value.as_bool()), Some(expected), "{name}");
    }
}

#[test]
fn runtime_protocol_nominal_projection_specializes_inherited_rest_and_blocks_unavailable_routes() {
    let (vm, module) = run_protocol_project(
        r#"
base class RestParent<T> {
    init Self() {}
    collect(_ first: T, *items: T) -> T { first }
    identity() -> Self { self }
}
base class RestMiddle<T> is RestParent<T> {
    init Self() { super() }
}
class RestLeaf is RestMiddle<Int> {
    init Self() { super() }
}
class GenericTarget {
    init Self() {}
    probe<T>(_ value: T) -> Int { 1 }
    collect<T>(*items: T) -> Int { 2 }
    known() -> Int { 3 }
}
protocol Expected {
    collect(_ first: Int, *items: Int) -> Int
    identity() -> RestLeaf
    ...
}
protocol Wrong {
    collect(_ first: String, *items: String) -> String
    ...
}
protocol MaybeProbe { optional probe(_ value: Int) -> String; ... }
protocol MaybeCollect { optional collect(*items: Int) -> String; ... }
protocol Known { known() -> Int; ... }
class Probe {
    Self.erase(_ x: Any) -> Any { x }
    Self.check(_ x: Any) -> Int {
        if x is Expected { x.collect(1, 2) } else { -1 }
    }
}
export let good: Bool = Probe.erase(RestLeaf()) is Expected
export let wrong: Bool = Probe.erase(RestLeaf()) is Wrong
export let optionalExact: Bool = Probe.erase(GenericTarget()) is MaybeProbe
export let optionalRest: Bool = Probe.erase(GenericTarget()) is MaybeCollect
export let known: Bool = Probe.erase(GenericTarget()) is Known
export let sent: Int = Probe.check(RestLeaf())
"#,
    );
    for (name, expected) in [
        ("good", true),
        ("wrong", false),
        ("optionalExact", false),
        ("optionalRest", false),
        ("known", true),
    ] {
        assert_eq!(named(&vm, module, name).and_then(|v| v.as_bool()), Some(expected), "{name}");
    }
    assert_eq!(named(&vm, module, "sent").and_then(|v| v.as_int()), Some(1));
}
