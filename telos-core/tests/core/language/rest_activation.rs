//! Activation of rest methods: generic solving, checked entry, and capture all
//! observe one call, but only capture may change the shape of its window.

use super::vm_support;
use telos_core::heap::ObjRef;
use telos_core::vm::VM;

fn named(vm: &VM, module: ObjRef, name: &str) -> String {
    let symbol = vm.interner.find(name).unwrap_or_else(|| panic!("unknown `{name}`"));
    vm.heap.module(module).get(symbol).unwrap_or_else(|| panic!("missing `{name}`")).to_string(vm)
}

fn assert_values(source: &str, expected: &[(&str, &str)]) {
    let (vm, module) = vm_support::run_inline(source).expect("rest program executes");
    for (name, value) in expected {
        assert_eq!(named(&vm, module, name), *value, "{name}");
    }
}

fn failure(source: &str) -> String {
    match vm_support::run_inline(source) {
        Ok(_) => panic!("program must be rejected:\n{source}"),
        Err(error) => format!("{error:?}"),
    }
}

#[test]
fn generic_rest_calls_accept_every_capture_length_and_lane() {
    assert_values(
        r#"
class Probe {
  Self.positional<T>(_ item: T, *rest: Int) -> Int { rest.size }
  Self.labeled<T>(_ item: T, **rest: Int) -> Int { rest.size }
  Self.split<T>(_ item: T, *rest: Int, **options: Int) -> Int { rest.size * 10 + options.size }
  Self.complete<T>(_ item: T, ***rest: Int) -> Int { rest.size }
  Self.elements<T>(*rest: T) -> Int { rest.size }
}
let none = Probe.positional("a")
let one = Probe.positional("a", 1)
let many = Probe.positional("a", 1, 2, 3)
let labeled = Probe.labeled("a", x: 1, y: 2)
let split = Probe.split("a", 1, 2, x: 3)
let complete = Probe.complete("a", 1, 2, x: 3)
let elements = Probe.elements(1, 2, 3)
"#,
        &[
            ("none", "0"),
            ("one", "1"),
            ("many", "3"),
            ("labeled", "2"),
            ("split", "21"),
            ("complete", "3"),
            ("elements", "3"),
        ],
    );
}

/// No runtime value mentions `T`, so only the compiler's recipe can supply it.
#[test]
fn explicit_type_arguments_reach_a_rest_method() {
    assert_values(
        r#"
class Probe {
  Self.make<T>(*rest: Int) -> List<T> { List<T>() }
}
fn make<T>(*rest: Int) -> List<T> { List<T>() }
let strings: List<String> = Probe.make<String>(1, 2, 3)
strings.append("kept")
let moduleStrings: List<String> = make<String>(1, 2)
moduleStrings.append("module")
let first = strings.at(0)
let second = moduleStrings.at(0)
"#,
        &[("first", "kept"), ("second", "module")],
    );
}

#[test]
fn rest_captures_keep_their_values_across_collection() {
    assert_values(
        r#"
class Probe {
  init Self() {}
  sum<T>(_ item: T, *rest: Int) -> Int {
    System.gc
    let captured = rest
    captured[0] * 100 + captured[1] * 10 + captured[2]
  }
}
let spread = (2, 3)
let direct = Probe().sum("a", 1, 2, 3)
let expanded = Probe().sum("a", 1, *spread)
"#,
        &[("direct", "123"), ("expanded", "123")],
    );
}

#[test]
fn super_sends_activate_generic_rest_methods() {
    assert_values(
        r#"
base class Parent {
  init Self() {}
  count<T>(_ item: T, *rest: Int) -> Int { rest.size }
}
class Child is Parent {
  init Self() { super() }
  count<T>(_ item: T, *rest: Int) -> Int { 10 + super.count(item, 1, 2) }
}
let counted = Child().count("z", 1, 2, 3)
"#,
        &[("counted", "12")],
    );
}

#[test]
fn a_family_activates_a_rest_method_that_only_inspects_its_capture() {
    assert_values(
        r#"
class Probe {
  Self.count(_ item: Int, *rest: Int) -> Int { rest.size }
}
let family = &Probe.count(_,_,_)
let counted = family(1, 2, 3)
"#,
        &[("counted", "2")],
    );
}

const DYNAMIC_PROBE: &str = r#"
class Probe {
  Self.exact(_ item: Int, *rest: Int) -> Int { rest.size }
  Self.generic<T>(_ item: T, *rest: Int) -> Int { rest.size }
  Self.labeled(_ item: Int, **rest: Int) -> Int { rest.size }
}
"#;

#[test]
fn dynamic_sends_admit_valid_rest_arguments() {
    assert_values(
        &format!(
            r#"{DYNAMIC_PROBE}
fn none(_ target: Dynamic) -> Dynamic {{ target.exact(1) }}
fn one(_ target: Dynamic) -> Dynamic {{ target.exact(1, 2) }}
fn many(_ target: Dynamic) -> Dynamic {{ target.exact(1, 2, 3) }}
fn generic(_ target: Dynamic) -> Dynamic {{ target.generic("a", 2, 3) }}
fn labeled(_ target: Dynamic) -> Dynamic {{ target.labeled(1, a: 2, b: 3) }}
let noneResult = none(Probe)
let oneResult = one(Probe)
let manyResult = many(Probe)
let genericResult = generic(Probe)
let labeledResult = labeled(Probe)
"#
        ),
        &[
            ("noneResult", "0"),
            ("oneResult", "1"),
            ("manyResult", "2"),
            ("genericResult", "2"),
            ("labeledResult", "2"),
        ],
    );
}

#[test]
fn dynamic_sends_reject_each_ill_typed_rest_argument() {
    for (call, slot) in [
        ("target.exact(\"x\", 1, 2)", 0),
        ("target.exact(1, \"x\")", 1),
        ("target.exact(1, 2, \"x\")", 2),
        ("target.generic(1, 2, \"x\")", 2),
        ("target.labeled(1, a: 2, b: \"x\")", 2),
    ] {
        let error = failure(&format!(
            "{DYNAMIC_PROBE}\nfn go(_ target: Dynamic) -> Dynamic {{ {call} }}\nlet result = go(Probe)\n"
        ));
        assert!(
            error.contains("expected Int, got String") && error.contains(&format!("slot {slot}")),
            "{call}: {error}"
        );
    }
}

const TRAIT_REST_PROGRAM: &str = r#"
trait Sink {
  put(*items: Int) -> Int
  tag(**kv: Int) -> Int
  split(_ head: Int, *pos: Int, **kw: Int) -> Int
  mix(_ head: Int, ***rest: Int) -> Int
  defaultPut(*items: Int) -> Int {
    items.size * 10 + self.put(1, 2)
  }
  defaultForward(_ a: Int, _ b: Int) -> Int {
    self.put(a, b)
  }
}

class Box {
  init Self() {}
}

impl Sink for Box {
  put(*items: Int) -> Int {
    let total = items.size * 100
    if items.size == 0 { return total }
    if items.size == 1 { return total + items[0] }
    total + items[0] * 10 + items[1]
  }
  tag(**kv: Int) -> Int {
    kv.size
  }
  split(_ head: Int, *pos: Int, **kw: Int) -> Int {
    head * 100 + pos.size * 10 + kw.size
  }
  mix(_ head: Int, ***rest: Int) -> Int {
    head * 10 + rest.size
  }
}

trait GenericSink {
  collect<T>(_ seed: T, *items: Int) -> Int
}

impl GenericSink for Box {
  collect<T>(_ seed: T, *items: Int) -> Int {
    items.size
  }
}

fn viaBound<T>(_ x: T) -> Int where T |= Sink {
  let p = x.put() + x.put(3) + x.put(4, 5) + x.put(6, 7, 8)
  let t = x.tag() + x.tag(a: 1) + x.tag(a: 1, b: 2)
  let s = x.split(1) + x.split(1, 2, a: 3) + x.split(1, 2, 3, a: 4, b: 5)
  let m = x.mix(2) + x.mix(2, 9, k: 8)
  let d = x.defaultPut() + x.defaultPut(9) + x.defaultPut(9, 8, 7)
  let f = x.defaultForward(3, 4)
  p + t + s + m + d + f
}

fn viaExistential(_ x: any Sink) -> Int {
  let p = x.put() + x.put(3) + x.put(4, 5) + x.put(6, 7, 8)
  let t = x.tag() + x.tag(a: 1) + x.tag(a: 1, b: 2)
  let s = x.split(1) + x.split(1, 2, a: 3) + x.split(1, 2, 3, a: 4, b: 5)
  let m = x.mix(2) + x.mix(2, 9, k: 8)
  let d = x.defaultPut() + x.defaultPut(9) + x.defaultPut(9, 8, 7)
  let f = x.defaultForward(3, 4)
  p + t + s + m + d + f
}

fn viaGenericMethod<T>(_ x: T) -> Int where T |= GenericSink {
  x.collect("a") * 100 + x.collect("a", 1) * 10 + x.collect("a", 1, 2, 3)
}
"#;

#[test]
fn trait_conformance_rest_calls_cover_direct_generic_existential_and_defaults() {
    let expected_sum = (0 + 103 + 245 + 367)
        + (0 + 1 + 2)
        + (100 + 111 + 122)
        + (20 + 22)
        + (212 + 222 + 242)
        + 234;
    let expected_sum_str = expected_sum.to_string();
    assert_values(
        &format!(
            r#"{TRAIT_REST_PROGRAM}
let b = Box()
let directPut0 = b.put()
let directPut1 = b.put(3)
let directPut2 = b.put(4, 5)
let directPut3 = b.put(6, 7, 8)
let directTag0 = b.tag()
let directTag1 = b.tag(a: 1)
let directTag2 = b.tag(a: 1, b: 2)
let directSplit = b.split(1, 2, 3, a: 4, b: 5)
let directMix = b.mix(2, 9, k: 8)
let directDef0 = b.defaultPut()
let directDef1 = b.defaultPut(9)
let directDef3 = b.defaultPut(9, 8, 7)
let directFwd = b.defaultForward(3, 4)
let directGeneric = b.collect("a") * 100 + b.collect("a", 1) * 10 + b.collect("a", 1, 2, 3)
let boundedResult = viaBound(b)
let erased: any Sink = b
let existentialResult = viaExistential(erased)
let boundedOverExistential = viaBound(erased)
let boundedGenericMethod = viaGenericMethod(b)
"#
        ),
        &[
            ("directPut0", "0"),
            ("directPut1", "103"),
            ("directPut2", "245"),
            ("directPut3", "367"),
            ("directTag0", "0"),
            ("directTag1", "1"),
            ("directTag2", "2"),
            ("directSplit", "122"),
            ("directMix", "22"),
            ("directDef0", "212"),
            ("directDef1", "222"),
            ("directDef3", "242"),
            ("directFwd", "234"),
            ("directGeneric", "13"),
            ("boundedResult", &expected_sum_str),
            ("existentialResult", &expected_sum_str),
            ("boundedOverExistential", &expected_sum_str),
            ("boundedGenericMethod", "13"),
        ],
    );
}

#[test]
fn trait_conformance_rest_calls_reject_ill_typed_extras_statically_and_dynamically() {
    // Static rejection of ill-typed extras across direct, bounded-generic, existential, default, and generic-method calls.
    for (label, snippet) in [
        ("direct positional", "let r = Box().put(1, \"x\")"),
        ("direct labeled", "let r = Box().tag(a: 1, b: \"x\")"),
        ("direct split positional", "let r = Box().split(1, 2, \"x\")"),
        ("direct split labeled", "let r = Box().split(1, a: \"x\")"),
        ("direct complete positional", "let r = Box().mix(1, \"x\")"),
        ("direct complete labeled", "let r = Box().mix(1, k: \"x\")"),
        ("direct default", "let r = Box().defaultPut(1, \"x\")"),
        ("direct generic method", "let r = Box().collect(\"a\", 1, \"x\")"),
        (
            "bounded generic positional",
            "fn bad<T>(_ x: T) -> Int where T |= Sink { x.put(1, \"x\") }\nlet r = bad(Box())",
        ),
        (
            "bounded generic labeled",
            "fn bad<T>(_ x: T) -> Int where T |= Sink { x.tag(a: 1, b: \"x\") }\nlet r = bad(Box())",
        ),
        (
            "bounded generic default",
            "fn bad<T>(_ x: T) -> Int where T |= Sink { x.defaultPut(1, \"x\") }\nlet r = bad(Box())",
        ),
        (
            "bounded generic method",
            "fn bad<T>(_ x: T) -> Int where T |= GenericSink { x.collect(\"a\", 1, \"x\") }\nlet r = bad(Box())",
        ),
        (
            "existential positional",
            "fn bad(_ x: any Sink) -> Int { x.put(1, \"x\") }\nlet r = bad(Box())",
        ),
        (
            "existential labeled",
            "fn bad(_ x: any Sink) -> Int { x.tag(a: 1, b: \"x\") }\nlet r = bad(Box())",
        ),
        (
            "existential default",
            "fn bad(_ x: any Sink) -> Int { x.defaultPut(1, \"x\") }\nlet r = bad(Box())",
        ),
    ] {
        let error = failure(&format!("{TRAIT_REST_PROGRAM}\n{snippet}\n"));
        assert!(
            error.contains("type.call.argument_mismatch") || error.contains("type.generic.inference_conflict"),
            "{label}: expected static argument/inference rejection, got: {error}"
        );
    }

    // Incompatible selector shapes (wrong lane / forbidden labels or positionals) must be rejected.
    for (label, snippet) in [
        ("direct labeled on positional rest", "let r = Box().put(a: 1)"),
        ("direct positional on labeled rest", "let r = Box().tag(1)"),
        (
            "bounded labeled on positional rest",
            "fn bad<T>(_ x: T) -> Int where T |= Sink { x.put(a: 1) }\nlet r = bad(Box())",
        ),
        (
            "existential labeled on positional rest",
            "fn bad(_ x: any Sink) -> Int { x.put(a: 1) }\nlet r = bad(Box())",
        ),
    ] {
        let error = failure(&format!("{TRAIT_REST_PROGRAM}\n{snippet}\n"));
        assert!(!error.is_empty(), "{label}: expected shape rejection");
    }

    // Dynamic-boundary sends to an inherent witness implementing a rest trait still raise TypeError on ill-typed extras.
    let dyn_error = failure(
        r#"
trait IntSink {
  put(*items: Int) -> Int
}
class InherentBox {
  init Self() {}
  put(*items: Int) -> Int { items.size }
}
impl IntSink for InherentBox {}
fn go(_ target: Dynamic) -> Dynamic { target.put(1, "x") }
let r = go(InherentBox())
"#,
    );
    assert!(
        dyn_error.contains("expected Int, got String") && dyn_error.contains("slot 1"),
        "dynamic send to conforming rest witness must raise TypeError, got: {dyn_error}"
    );
}

#[test]
fn trait_conformance_rest_calls_execute_from_source_free_telosc_artifact() {
    use telos_compiler_artifact::limits::ValidationLimits;
    use telos_core::modules::{build_full_package_telosc, load_package_telosc_from_bytes};
    use telos_core::vm::BufferedOutput;

    let main_source = format!(
        r#"{TRAIT_REST_PROGRAM}
let b = Box()
let erased: any Sink = b
print(b.put(4, 5))
print(b.tag(a: 1, b: 2))
print(b.defaultPut(9, 8))
print(viaBound(b))
print(viaExistential(erased))
print(viaBound(erased))
print(viaGenericMethod(b))
"#
    );

    let limits = ValidationLimits::default();
    let scratch = tempfile::tempdir().expect("scratch directory");
    let universe = crate::modules_package_chain_support::full_universe(&limits, scratch.path());
    let project = crate::modules_package_chain_support::package(
        &scratch.path().join("packages"),
        "trait_rest_artifact_test",
        &[],
        &[(".telos", "expose .main\n"), ("main.telos", &main_source)],
    );

    let artifact = build_full_package_telosc(&project, &universe, &[], &limits).expect("build V53 trait-rest package artifact");
    std::fs::remove_dir_all(project.join("src")).expect("remove source before source-free execution");
    let loaded = load_package_telosc_from_bytes(&artifact.bytes, &universe, &[], &limits).expect("load source-free V53 artifact");

    let mut vm = universe.new_vm().expect("create VM from Universe artifact");
    let output = BufferedOutput::new();
    let captured = output.handle();
    vm.set_output(Box::new(output));
    loaded.install_into(&mut vm).expect("execute source-free V53 trait-rest artifact");

    let expected_sum = (0 + 103 + 245 + 367)
        + (0 + 1 + 2)
        + (100 + 111 + 122)
        + (20 + 22)
        + (212 + 222 + 242)
        + 234;
    let expected = format!("245\n2\n232\n{expected_sum}\n{expected_sum}\n{expected_sum}\n13\n");
    assert_eq!(String::from_utf8_lossy(&captured.bytes()), expected);
}
