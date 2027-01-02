//! Trait default methods activated on sum-type receivers.
//!
//! A case can conform to a trait itself or through its enclosing sum. The
//! default's own `Self |= Trait` obligation has to hold for whichever type
//! declared the conformance.

use super::vm_support;
use telos_core::heap::ObjRef;
use telos_core::vm::VM;

fn named(vm: &VM, module: ObjRef, name: &str) -> String {
    let symbol = vm.interner.find(name).unwrap_or_else(|| panic!("unknown `{name}`"));
    vm.heap.module(module).get(symbol).unwrap_or_else(|| panic!("missing `{name}`")).to_string(vm)
}

fn assert_values(source: &str, expected: &[(&str, &str)]) {
    let (vm, module) = vm_support::run_inline(source).expect("program executes");
    for (name, value) in expected {
        assert_eq!(named(&vm, module, name), *value, "{name}");
    }
}

const TAG: &str = r#"
trait Tag {
  tag() -> String
  lone() -> String { "lone" }
  twice() -> String { self.tag() + self.tag() }
}
data Shape { Dot Box(_ n: Int) }
fn show<T>(_ value: T) -> String where T |= Tag { value.twice() }
"#;

#[test]
fn a_sum_conformance_supplies_defaults_to_every_case() {
    assert_values(
        &format!(
            r#"{TAG}impl Tag for Shape {{ tag() -> String {{ "s" }} }}
let root: Shape = Shape::Box(1)
let dot: Shape::Dot = Shape::Dot
let direct = root.lone()
let nested = root.twice()
let case = dot.twice()
let generic = show(dot)
"#
        ),
        &[("direct", "lone"), ("nested", "ss"), ("case", "ss"), ("generic", "ss")],
    );
}

#[test]
fn a_case_conformance_supplies_defaults_to_that_case() {
    assert_values(
        &format!(
            r#"{TAG}impl Tag for Shape::Dot {{ tag() -> String {{ "d" }} }}
impl Tag for Shape::Box(_) {{ tag() -> String {{ "b" }} }}
let dot: Shape::Dot = Shape::Dot
let full: Shape::Box(_) = Shape::Box(1)
let direct = dot.lone()
let nested = dot.twice()
let generic = show(full)
"#
        ),
        &[("direct", "lone"), ("nested", "dd"), ("generic", "bb")],
    );
}

#[test]
fn a_generic_sum_supplies_defaults_at_its_specialization() {
    assert_values(
        &format!(
            r#"{TAG}impl<T> Tag for Option<T> {{ tag() -> String {{ "o" }} }}
let some = Some(3).twice()
"#
        ),
        &[("some", "oo")],
    );
}

#[test]
fn a_default_reaches_a_prerequisite_declared_on_the_sum() {
    assert_values(
        r#"
trait Root { root() -> String }
trait Leaf where Self |= Root {
  leaf() -> String { self.root() + "!" }
}
data Shape { Dot Box(_ n: Int) }
impl Root for Shape { root() -> String { "r" } }
impl Leaf for Shape::Dot {}
let dot: Shape::Dot = Shape::Dot
let value = dot.leaf()
"#,
        &[("value", "r!")],
    );
}
