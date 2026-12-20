//! Language-level guarded derived conformance execution and runtime transport tests (LANG005.C6.P4 T6 / CV-40..46).

use super::vm_support;
use telos_core::value::Value;

fn named(vm: &telos_core::vm::VM, module: telos_core::heap::ObjRef, name: &str) -> Option<Value> {
    let symbol = vm.interner.find(name)?;
    vm.heap.module(module).get(symbol)
}

fn run_universe_iterator_project(source: &str) -> (telos_core::vm::VM, telos_core::heap::ObjRef) {
    let temp = tempfile::tempdir().expect("temporary project");
    let root = temp.path();
    std::fs::write(
        root.join("Archon.toml"),
        "[package]\nname = \"universe_iterator_law\"\nnamespace = \"universe_iterator_law\"\nversion = \"0.1.0\"\n[lib]\n[[bin]]\nname = \"universe_iterator_law\"\nentry = \"universe_iterator_law.main\"\n",
    )
    .expect("project manifest");
    let source_root = root.join("src");
    std::fs::create_dir_all(&source_root).expect("source directory");
    std::fs::write(source_root.join(".telos"), "expose .main\n").expect("package manifest");
    std::fs::write(source_root.join("main.telos"), source).expect("entry source");

    let program =
        telos_core::modules::compile::ProgramCompiler::compile_entry_selection(telos_core::modules::compile::EntrySelection::Project(root.to_path_buf()))
            .expect("canonical Universe Iter law project compiles");
    let mut vm = vm_support::universe_vm();
    vm.run_compiled(&program).expect("canonical Universe Iter law execution");
    let entry_id = program.initialization_order.last().expect("entry module");
    let module = vm.module_registry.get(entry_id).expect("entry module registered").object;
    (vm, module)
}

#[test]
fn cv40_iterator_like_derived_iterable_iterator_preserves_identity() {
    let source = r#"
trait Stepper {
  type Item
  step -> Int
}

trait Stream {
  type Item
  type Cursor
  iter -> Self::Cursor
}

class CounterIter {
  _val: Int

  init Self(_ v: Int) {
    _val = v
  }
}

impl Stepper for CounterIter {
  type Item = Int
  step -> Int { 42 }
}

impl<I> Stream for I
  where I |= Stepper
{
  type Item = <I as Stepper>::Item
  type Cursor = I
  iter -> I {
    self
  }
}

class Probe {

  Self.same<I>(_ iter: I) -> Bool
    where I |= Stream
  {
    iter.iter === iter
  }
}

let c = CounterIter(10)
let res = Probe.same(c)
"#;
    let (vm, module) = vm_support::run_inline(source).expect("derived conformance identity execution");
    assert_eq!(named(&vm, module, "res").expect("res").as_bool(), Some(true));
}

#[test]
fn cv41_generic_callee_requiring_iterable_accepts_iterator_derived_evidence() {
    let source = r#"
trait Stepper {
  type Item
  step -> Int
}

trait Stream {
  type Item
  type Cursor
  iter -> Self::Cursor
}

class CounterIter {

  init Self() {}
}

impl Stepper for CounterIter {
  type Item = Int
  step -> Int { 99 }
}

impl<I> Stream for I
  where I |= Stepper
{
  type Item = <I as Stepper>::Item
  type Cursor = I
  iter -> I {
    self
  }
}

class Consumer {

  Self.drain<S>(_ stream: S) -> String
    where S |= Stream
  {
    "drained"
  }


  Self.forward<T>(_ iter: T) -> String
    where T |= Stepper
  {
    Consumer.drain(iter)
  }
}

let c = CounterIter()
let res = Consumer.forward(c)
"#;
    let (vm, module) = vm_support::run_inline(source).expect("generic callee accepts derived evidence");
    assert_eq!(named(&vm, module, "res").expect("res").to_string(&vm), "drained");
}

#[test]
fn cv42_guarded_derived_witness_executes_with_type_environment() {
    let source = r#"
trait Stepper {
  type Item
  step -> String
}

trait Stream {
  type Item
  type Cursor
  iter -> Self::Cursor
}

class TokenIter {
  _val: String

  init Self(_ v: String) {
    _val = v
  }
  val -> String { _val }
}

impl Stepper for TokenIter {
  type Item = String
  step -> String { self.val }
}

impl<I> Stream for I
  where I |= Stepper
{
  type Item = <I as Stepper>::Item
  type Cursor = I
  iter -> I {
    self
  }
}

class Invoker {

  Self.run<S>(_ stream: S) -> String
    where S |= Stream
  {
    let it = stream.iter
    "ok"
  }
}

let t = TokenIter("abc")
let res = Invoker.run(t)
"#;
    let (vm, module) = vm_support::run_inline(source).expect("derived witness type env execution");
    assert_eq!(named(&vm, module, "res").expect("res").to_string(&vm), "ok");
}

#[test]
fn cv43_guarded_derived_witness_executes_with_nested_conformance_environment() {
    let source = r#"
trait Stepper {
  type Item
  step -> String
}

trait Stream {
  type Item
  type Cursor
  iter -> Self::Cursor
}

class MyIter {

  init Self() {}
}

impl Stepper for MyIter {
  type Item = String
  step -> String { "stepped" }
}

class Helper {

  Self.read<T>(_ s: T) -> String
    where T |= Stepper
  {
    s.step
  }
}

impl<I> Stream for I
  where I |= Stepper
{
  type Item = <I as Stepper>::Item
  type Cursor = I
  iter -> I {
    let msg = Helper.read(self)
    self
  }
}

class Discharger {

  Self.run<S>(_ stream: S) -> Bool
    where S |= Stream
  {
    let it = stream.iter
    it === stream
  }
}

let m = MyIter()
let res = Discharger.run(m)
"#;
    let (vm, module) = vm_support::run_inline(source).expect("nested conformance env execution");
    assert_eq!(named(&vm, module, "res").expect("res").as_bool(), Some(true));
}

#[test]
fn cv44_repeated_guarded_derived_calls_reuse_runtime_environments() {
    let source = r#"
trait Stepper {
  type Item
  step -> Int
}

trait Stream {
  type Item
  type Cursor
  iter -> Self::Cursor
}

class CounterIter {

  init Self() {}
}

impl Stepper for CounterIter {
  type Item = Int
  step -> Int { 1 }
}

impl<I> Stream for I
  where I |= Stepper
{
  type Item = <I as Stepper>::Item
  type Cursor = I
  iter -> I {
    self
  }
}

class Discharger {

  Self.run<S>(_ stream: S) -> Bool
    where S |= Stream
  {
    let it = stream.iter
    it === stream
  }
}

const c1 = CounterIter()
const c2 = CounterIter()
let r1 = Discharger.run(c1)
let r2 = Discharger.run(c2)
let r3 = Discharger.run(c1)
"#;
    let (vm, module) = vm_support::run_inline(source).expect("environment reuse execution");
    assert_eq!(named(&vm, module, "r1").expect("r1").as_bool(), Some(true));
    assert_eq!(named(&vm, module, "r2").expect("r2").as_bool(), Some(true));
    assert_eq!(named(&vm, module, "r3").expect("r3").as_bool(), Some(true));
}

#[test]
fn cv45_guarded_derived_evidence_survives_gc_before_deferred_invocation() {
    let source = r#"
trait Stepper {
  type Item
  step -> String
}

trait Stream {
  type Item
  type Cursor
  iter -> Self::Cursor
}

class CounterIter {
  _v: String

  init Self(_ v: String) {
    _v = v
  }
  v -> String { _v }
}

impl Stepper for CounterIter {
  type Item = String
  step -> String { self.v }
}

impl<I> Stream for I
  where I |= Stepper
{
  type Item = <I as Stepper>::Item
  type Cursor = I
  iter -> I {
    self
  }
}

class Discharger {

  Self.run<S>(_ stream: S) -> Bool
    where S |= Stream
  {
    let it = stream.iter
    it === stream
  }
}

let c = CounterIter("gc_preserved")
let res = Discharger.run(c)
"#;
    let (mut vm, module) = vm_support::run_inline(source).expect("gc execution");
    vm.force_gc();
    assert_eq!(named(&vm, module, "res").expect("res").as_bool(), Some(true));
}

#[test]
fn cv46_vm_executes_guarded_derived_evidence_without_rule_solver() {
    let source = r#"
trait Stepper {
  type Item
  step -> Int
}

trait Stream {
  type Item
  type Cursor
  iter -> Self::Cursor
}

class Iter {

  init Self() {}
}

impl Stepper for Iter {
  type Item = Int
  step -> Int { 100 }
}

impl<I> Stream for I
  where I |= Stepper
{
  type Item = <I as Stepper>::Item
  type Cursor = I
  iter -> I {
    self
  }
}

class Probe {

  Self.check<S>(_ stream: S) -> Bool
    where S |= Stream
  {
    let it = stream.iter
    it === stream
  }
}

let res = Probe.check(Iter())
"#;
    let (vm, module) = vm_support::run_inline(source).expect("vm execution without solver");
    assert_eq!(named(&vm, module, "res").expect("res").as_bool(), Some(true));
}

#[test]
fn generic_iteration_matches_concrete_associated_enum_items() {
    let source = r#"
from universe.iteration import Iterate
data Step {
  Skip
  Add(_ amount: Int)
}
class Probe {
  Self.total<I>(_ source: I) -> Int where I |= Iterate<Item = Step> {
    let mut sum = 0
    for step in source {
      match step {
        Step::Skip => {}
        Step::Add(amount) => { sum = sum + amount }
      }
    }
    return sum
  }
}
let steps: List<Step> = [Step::Add(2), Step::Skip, Step::Add(5)]
let result = Probe.total(steps) == 7
"#;
    let (vm, module) = run_universe_iterator_project(source);
    assert_eq!(named(&vm, module, "result").expect("result").as_bool(), Some(true));
}

#[test]
fn universe_iterator_derives_iterable() {
    let (vm, module) = run_universe_iterator_project(
        r#"
from universe.iteration import Iter, Iterate

class OneIter {

  init Self() {}
  next -> Option<Int> { None }
}

impl Iter for OneIter {
  type Item = Int
}

class Probe {

  Self.sameTraversal<I>(_ iterator: I) -> Bool
    where I |= Iterate
  {
    iterator.iter === iterator
  }
}

let res = Probe.sameTraversal(OneIter())
"#,
    );
    assert_eq!(named(&vm, module, "res").expect("res").as_bool(), Some(true));
}

#[test]
fn universe_iterator_trait_loads() {
    let (vm, module) = run_universe_iterator_project(
        r#"
from universe.iteration import Iter

class OneIter {

  init Self() {}
  next -> Option<Int> { Some(1) }
}

impl Iter for OneIter { type Item = Int }
let res = OneIter().next
"#,
    );
    assert_eq!(named(&vm, module, "res").expect("res").to_string(&vm), "Some(1)");
}

#[test]
fn universe_iterable_trait_contract_loads() {
    let (vm, module) = run_universe_iterator_project(
        r#"
from universe.iteration import Iter, Iterate

class OneIter {

  init Self() {}
  next -> Option<Int> { None }
}
impl Iter for OneIter { type Item = Int }

class Source {

  init Self() {}
  iter -> OneIter { OneIter() }
}
impl Iterate for Source {
  type Item = Int
  type Cursor = OneIter
}

let res = Source().iter.next
"#,
    );
    assert_eq!(named(&vm, module, "res").expect("res").to_string(&vm), "None");
}

#[test]
fn universe_iterator_derived_item_projection_is_int() {
    let (vm, module) = run_universe_iterator_project(
        r#"
from universe.iteration import Iter, Iterate

class OneIter {

  init Self() {}
  next -> Option<Int> { Some(7) }
}
impl Iter for OneIter { type Item = Int }

let res = OneIter().iter.next
"#,
    );
    assert_eq!(named(&vm, module, "res").expect("res").to_string(&vm), "Some(7)");
}
