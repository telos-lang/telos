//! Language-level generic conformance execution and runtime transport tests.

use super::vm_support;
use std::fs;
use std::path::PathBuf;
use telos_core::value::Value;

fn named(vm: &telos_core::vm::VM, module: telos_core::heap::ObjRef, name: &str) -> Option<Value> {
    let symbol = vm.interner.find(name)?;
    vm.heap.module(module).get(symbol)
}

#[test]
fn bounded_generic_function_dispatches_exact_witness_and_default() {
    let source = r#"
trait Printable {
  print -> String
  label -> String { "printable:" + self.print }
}

class User {

  init Self() {}
}

impl Printable for User {
  print -> String { "user" }
}

class Discharger {

  Self.display<T>(_ item: T) -> String
    where T |= Printable
  {
    item.print
  }


  Self.display_labeled<T>(_ item: T) -> String
    where T |= Printable
  {
    item.label
  }
}

let u = User()
let res1 = Discharger.display(u)
let res2 = Discharger.display_labeled(u)
"#;
    let (vm, module) = vm_support::run_inline(source).expect("bounded generic execution");
    assert_eq!(named(&vm, module, "res1").expect("res1").to_string(&vm), "user");
    assert_eq!(named(&vm, module, "res2").expect("res2").to_string(&vm), "printable:user");
}

#[test]
fn exact_trait_header_prerequisite_projects_and_executes_selected_witness() {
    let source = r#"
trait Gate<T> {
  marker -> String
}

class Box<T> {
  init Self() {}
}

impl Gate<Int> for Box<Int> {
  marker -> String { "int box / int gate" }
}
impl Gate<Int> for Box<Float> {
  marker -> String { "float box / int gate decoy" }
}
impl Gate<Float> for Box<Int> {
  marker -> String { "int box / float gate decoy" }
}

trait Owner where Self::Item |= Gate<Int> {
  type Item
  item -> Self::Item
  inspect -> String { self.item.marker }
}

class Carrier {
  init Self() {}
}

impl Owner for Carrier {
  type Item = Box<Int>
  item -> Box<Int> { Box<Int>() }
}

let carrier = Carrier()
let result = carrier.inspect
"#;
    let (vm, module) = vm_support::run_inline(source).expect("exact trait-header proof compiles and executes");
    assert_eq!(named(&vm, module, "result").expect("result").to_string(&vm), "int box / int gate");
}

#[test]
fn bounded_generic_caller_forwards_evidence_to_bounded_callee_at_runtime() {
    let source = r#"
trait Printable {
  print -> String
}

class User {

  init Self() {}
}

impl Printable for User {
  print -> String { "user_forwarded" }
}

class Forwarder {

  Self.inner<T>(_ value: T) -> String
    where T |= Printable
  {
    value.print
  }


  Self.outer<T>(_ value: T) -> String
    where T |= Printable
  {
    Forwarder.inner(value)
  }
}

let u = User()
let res = Forwarder.outer(u)
"#;
    let (vm, module) = vm_support::run_inline(source).expect("bounded generic forwarding execution");
    assert_eq!(named(&vm, module, "res").expect("res").to_string(&vm), "user_forwarded");
}

#[test]
fn multiple_type_parameters_with_distinct_traits_execute() {
    let source = r#"
trait First {
  first -> String
}

trait Second {
  second -> String
}

class ItemA {

  init Self() {}
}
impl First for ItemA {
  first -> String { "A" }
}

class ItemB {

  init Self() {}
}
impl Second for ItemB {
  second -> String { "B" }
}

class Combiner {

  Self.combine<T, U>(_ a: T, _ b: U) -> String
    where T |= First, U |= Second
  {
    a.first + ":" + b.second
  }
}

let a = ItemA()
let b = ItemB()
let res = Combiner.combine(a, b)
"#;
    let (vm, module) = vm_support::run_inline(source).expect("multiple bounds execution");
    assert_eq!(named(&vm, module, "res").expect("res").to_string(&vm), "A:B");
}

#[test]
fn cross_module_bounded_generic_call_executes_selected_evidence() {
    let temp = tempfile::tempdir().expect("temporary project");
    let root = temp.path();
    fs::write(
        root.join("Archon.toml"),
        "[package]\nname = \"generic_conformance_modules\"\nnamespace = \"generic_conformance_modules\"\nversion = \"0.1.0\"\n[lib]\n[[bin]]\nname = \"generic_conformance_modules\"\nentry = \"generic_conformance_modules.main\"\n",
    )
    .expect("project manifest");
    let source = root.join("src");
    fs::create_dir_all(&source).expect("source directory");
    fs::write(source.join(".telos"), "expose .provider\nexpose .main\n").expect("package manifest");
    fs::write(
        source.join("provider.telos"),
        r#"
trait Printable {
  print -> String
}

class User {

  init Self() {}
}

impl Printable for User {
  print -> String { "provider_user" }
}

class Discharger {

  Self.display<T>(_ item: T) -> String
    where T |= Printable
  {
    item.print
  }
}

export Printable, User, Discharger
"#,
    )
    .expect("provider source");
    fs::write(
        source.join("main.telos"),
        r#"
from .provider import User, Discharger

let user = User()
let result = Discharger.display(user)
"#,
    )
    .expect("consumer source");

    let program =
        telos_core::modules::compile::ProgramCompiler::compile_entry_selection(telos_core::modules::compile::EntrySelection::Project(PathBuf::from(root)))
            .expect("cross-module generic project compiles");
    let mut vm = telos_core::vm::VM::new();
    vm.run_compiled(&program).expect("cross-module generic project executes");
    let entry_id = program.initialization_order.last().expect("entry module");
    let module = vm.module_registry.get(entry_id).expect("entry module registered").object;
    assert_eq!(named(&vm, module, "result").expect("result").to_string(&vm), "provider_user");
}

#[test]
fn same_trait_on_distinct_type_parameters_selects_distinct_witnesses() {
    let source = r#"
trait Formatter {
  format -> String
}

class LeftItem {

  init Self() {}
}
impl Formatter for LeftItem {
  format -> String { "LEFT" }
}

class RightItem {

  init Self() {}
}
impl Formatter for RightItem {
  format -> String { "RIGHT" }
}

class PairFormatter {

  Self.format_both<T, U>(_ left: T, _ right: U) -> String
    where T |= Formatter, U |= Formatter
  {
    left.format + "<>" + right.format
  }
}

let l = LeftItem()
let r = RightItem()
let res = PairFormatter.format_both(l, r)
"#;
    let (vm, module) = vm_support::run_inline(source).expect("same trait on distinct parameters execution");
    assert_eq!(named(&vm, module, "res").expect("res").to_string(&vm), "LEFT<>RIGHT");
}

#[test]
fn inferred_adapter_constructors_retain_their_applied_receiver_types() {
    use telos_core::modules::{EntrySelection, ProgramCompiler};

    let source = r#"
from universe.iteration import SkipIter, TakeIter, SkipWhileIter, TakeWhileIter, FilterIter, InspectIter

let items: List<Int> = [1, 2, 3, 1]
let skipped = SkipIter(upstream: items.iter, count: 1)
let taken = TakeIter(upstream: items.iter, count: 2)
let filtered = FilterIter(upstream: items.iter, predicate: |n: Int| { n < 3 })
let mut visits = 0
let inspected = InspectIter(upstream: items.iter, callback: |n: Int| { visits += n })
let suffix = SkipWhileIter(upstream: items.iter, predicate: |n: Int| { n < 3 })
let prefix = TakeWhileIter(upstream: items.iter, predicate: |n: Int| { n < 3 })
let literal = TakeWhileIter(upstream: [1, 2, 3, 1].iter, predicate: |n: Int| { n < 3 })
"#;
    let package = tempfile::tempdir().expect("temporary adapter package");
    fs::write(package.path().join(".telos"), "expose .main\n").expect("package root");
    fs::write(package.path().join("main.telos"), source).expect("adapter source");
    let program = ProgramCompiler::compile_entry_selection(EntrySelection::Package(package.path().to_path_buf())).expect("compile inferred constructors");
    let mut vm = vm_support::universe_vm();
    vm.run_compiled(&program)
        .expect("inferred constructors must enter Cursor.init with a specialized receiver");
    let module = vm.module_registry.get(&program.entry).expect("adapter module").object;
    for (binding, expected) in [
        ("skipped", "SkipIter<SequentialIter<List<Int>>>"),
        ("taken", "TakeIter<SequentialIter<List<Int>>>"),
        ("filtered", "FilterIter<SequentialIter<List<Int>>>"),
        ("inspected", "InspectIter<SequentialIter<List<Int>>>"),
        ("suffix", "SkipWhileIter<SequentialIter<List<Int>>>"),
        ("prefix", "TakeWhileIter<SequentialIter<List<Int>>>"),
        ("literal", "TakeWhileIter<SequentialIter<Array<Int>>>"),
    ] {
        let instance = named(&vm, module, binding).expect("adapter binding");
        let actual = telos_core::typing::reify::runtime_type_of_value(&mut vm, instance);
        assert_eq!(
            telos_core::typing::inspect::display(&vm.runtime_typing_context, &vm.typing_registry, &vm.heap, actual),
            expected,
            "{binding}"
        );
    }
}

#[test]
fn owner_generic_evidence_executes_after_receiver_specialization() {
    let source = r#"
trait Printable {
  print -> String
}

class User {

  init Self() {}
}
impl Printable for User {
  print -> String { "owner_user" }
}

class Container<T> where T |= Printable {
  _val: T


  init Self(_ val: T) {
    _val = val
  }

  show() -> String {
    _val.print
  }
}

let u = User()
let c = Container(u)
let res = c.show()
"#;
    let program = telos_core::modules::compile::ProgramCompiler::compile_entry_selection(telos_core::modules::compile::EntrySelection::Inline(
        std::sync::Arc::from(source),
    ))
    .expect("owner evidence lowering");
    assert!(
        !program.modules[&program.entry].lowering.trait_requirement_invocations.is_empty(),
        "owner body requires canonical trait lowering"
    );
    let mut vm = vm_support::universe_vm();
    vm.run_compiled(&program).expect("owner generic evidence execution");
    let module = vm.module_registry.get(&program.entry).unwrap().object;
    assert_eq!(named(&vm, module, "res").expect("res").to_string(&vm), "owner_user");
}

#[test]
fn owner_and_method_local_evidence_execute_together() {
    let source = r#"
trait First {
  first -> String
}

trait Second {
  second -> String
}

class ItemA {

  init Self() {}
}
impl First for ItemA {
  first -> String { "ItemA" }
}

class ItemB {

  init Self() {}
}
impl Second for ItemB {
  second -> String { "ItemB" }
}

class Wrapper<T> where T |= First {
  _val: T


  init Self(_ val: T) {
    _val = val
  }

  combine<U>(_ other: U) -> String
    where U |= Second
  {
    _val.first + "::" + other.second
  }
}

let a = ItemA()
let b = ItemB()
let w = Wrapper(a)
let res = w.combine(b)
"#;
    let (vm, module) = vm_support::run_inline(source).expect("owner + method generic evidence execution");
    assert_eq!(named(&vm, module, "res").expect("res").to_string(&vm), "ItemA::ItemB");
}

#[test]
fn exact_enum_case_conformance_executes() {
    let source = r#"
trait StatusReport {
  report -> String
}

data Status {
  Active
  Inactive
}

impl StatusReport for Status::Active {
  report -> String { "active_status" }
}

class Checker {

  Self.check<T>(_ status: T) -> String
    where T |= StatusReport
  {
    status.report
  }
}

let s: Status::Active = Status::Active
let res = Checker.check(s)
"#;
    let (vm, module) = vm_support::run_inline(source).expect("exact enum case generic execution");
    assert_eq!(named(&vm, module, "res").expect("res").to_string(&vm), "active_status");
}

#[test]
fn deferred_enum_case_witness_executes_with_and_without_a_literal() {
    let source = r#"
trait Tagged { tag -> Int }
data Status { Ready Waiting }
impl Tagged for Status::Ready { tag -> Int { 3 } }

let mut trace = 0
class Consumer {
  Self.record<T, U>(_ marker: T) -> List<U> where T |= Tagged {
    trace = trace * 10 + marker.tag
    List<U>()
  }
  Self.choose<T, U>(_ values: Vector<Int, 1>, _ marker: T) -> List<U> where T |= Tagged {
    trace = trace * 10 + marker.tag
    List<U>()
  }
  Self.use<U>(_ values: List<U>, _ fallback: U) -> U {
    values.append(fallback)
    values.at(0)
  }
}

let marker: Status::Ready = Status::Ready
let a = Consumer.use(Consumer.choose(<Int, 1>[1], marker), 42)
System.gc
let b = Consumer.use(Consumer.record(marker), "second")
"#;
    let (vm, module) = vm_support::run_inline(source).expect("deferred call receives both the case witness and the parent result type");
    assert_eq!(named(&vm, module, "trace").unwrap().to_string(&vm), "33");
    assert_eq!(named(&vm, module, "a").unwrap().to_string(&vm), "42");
    assert_eq!(named(&vm, module, "b").unwrap().to_string(&vm), "second");
}

#[test]
fn root_and_case_witnesses_execute_for_distinct_traits_on_an_applied_sum() {
    let source = r#"
trait Whole { whole -> Int }
trait Partial { part -> Int }
data Packet<T> {
  Value(_ item: T)
  Empty
}
impl<T> Whole for Packet<T> { whole -> Int { 20 } }
impl Partial for Packet<Int>::Value(_) { part -> Int { 22 } }
fn combine<T>(_ packet: T) -> Int where T |= Whole, T |= Partial {
  packet.whole + packet.part
}
let value: Packet<Int>::Value(_) = Packet<Int>::Value(5)
let total = combine(value)
"#;
    let (vm, module) = vm_support::run_inline(source).expect("root and exact case witnesses execute on the same receiver");
    assert_eq!(named(&vm, module, "total").unwrap().to_string(&vm), "42");
}

#[test]
fn runtime_conformance_environment_reuses_identical_environments() {
    let source = r#"
trait Printable {
  print -> String
}

class User {

  init Self() {}
}
impl Printable for User {
  print -> String { "user" }
}

class Discharger {

  Self.display<T>(_ item: T) -> String
    where T |= Printable
  {
    item.print
  }
}

let u = User()
let res1 = Discharger.display(u)
let res2 = Discharger.display(u)
let res3 = Discharger.display(u)
"#;
    let (mut vm, module) = vm_support::run_inline(source).expect("environment reuse test");
    assert_eq!(named(&vm, module, "res1").expect("res1").to_string(&vm), "user");
    assert_eq!(named(&vm, module, "res2").expect("res2").to_string(&vm), "user");
    assert_eq!(named(&vm, module, "res3").expect("res3").to_string(&vm), "user");
    use telos_core::typing::RuntimeConformanceEnvironmentId;
    let cardinality = vm.runtime_conformance_environments.len();
    assert!(cardinality > 1, "execution must materialize a nonempty environment");
    for index in 1..cardinality {
        let id = RuntimeConformanceEnvironmentId(index as u32);
        let environment = vm.runtime_conformance_environments.get(id).unwrap().clone();
        assert_eq!(vm.runtime_conformance_environments.intern(environment.clone()), id);
        assert_eq!(vm.runtime_conformance_environments.intern(environment), id);
        assert_eq!(vm.runtime_conformance_environments.len(), cardinality);
    }
}

#[test]
fn owner_generic_evidence_is_forwarded_from_an_enclosing_generic_call() {
    let source = r#"
trait Printable { print -> String }
class User { init Self() {} }
impl Printable for User { print -> String { "forwarded_owner" } }
class Container<T> where T |= Printable {
  _val: T
  init Self(_ val: T) { _val = val }
  show() -> String { _val.print }
}
class Runner {
  Self.run<U>(_ container: Container<U>) -> String where U |= Printable {
    container.show()
  }
}
let c = Container(User())
let res = Runner.run(c)
"#;
    let (vm, module) = vm_support::run_inline(source).expect("forwarded owner evidence execution");
    assert_eq!(named(&vm, module, "res").expect("res").to_string(&vm), "forwarded_owner");
}

#[test]
fn specialized_rest_dispatch_preserves_conformance_environment() {
    let source = r#"
trait Printable {
  print -> String
}

class User {

  init Self() {}
}

impl Printable for User {
  print -> String { "rest-user" }
}

class Forwarder {

  Self.show<T>(_ item: T, *rest: Int) -> String
    where T |= Printable
  {
    item.print
  }
}

let result = Forwarder.show(User(), 1, 2)
"#;

    let (vm, module) = vm_support::run_inline(source).expect("specialized rest call must forward evidence");
    assert_eq!(named(&vm, module, "result").expect("result").to_string(&vm), "rest-user");
}

#[test]
fn a_conditional_inherent_body_uses_its_own_bound_on_a_field() {
    let (vm, module) = vm_support::run_inline(
        r#"
trait Named { name() -> String }
class User { init Self() {} }
impl Named for User { name() -> String { "user" } }
impl Named for Int { name() -> String { "int" } }
fn label<X>(_ value: X) -> String where X |= Named { value.name() }
class Pair<A, B> {
  _a: A
  _b: B
  init Self(_ a: A, _ b: B) {
    _a = a
    _b = b
  }
}
impl<X, Y> Pair<Y, X> where X |= Named, Y |= Named {
  both() -> String { _a.name() + label(_b) }
}
let value = Pair(User(), 1).both()
"#,
    )
    .expect("conditional inherent body executes");
    let symbol = vm.interner.find("value").expect("value symbol");
    assert_eq!(vm.heap.module(module).get(symbol).expect("value").to_string(&vm), "userint");
}
