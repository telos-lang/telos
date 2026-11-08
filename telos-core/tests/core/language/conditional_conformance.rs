//! Language-level conditional conformance execution and runtime transport tests.

use super::vm_support;
use telos_core::value::Value;

fn named(vm: &telos_core::vm::VM, module: telos_core::heap::ObjRef, name: &str) -> Option<Value> {
    let symbol = vm.interner.find(name)?;
    vm.heap.module(module).get(symbol)
}

#[test]
fn combined_generic_conformance_dispatches_each_head() {
    let source = r#"
trait First { first -> String }
trait Second { second -> String }

class Box<T> {
  _value: T
  init Self(_ value: T) { _value = value }
}

impl<T> First + Second for Box<T> {
  first -> String { "first" }
  second -> String { "second" }
}

class Runner {
  Self.run<T>(_ value: T) -> String where T |= First, T |= Second {
    value.first + value.second
  }
}

let res = Runner.run(Box.new(1))
"#;
    let (vm, module) = vm_support::run_inline(source).expect("combined conformance execution");
    assert_eq!(named(&vm, module, "res").expect("res").to_string(&vm), "firstsecond");
}

#[test]
fn combined_conformance_dispatches_both_heads_through_generic_call() {
    let source = r#"
trait First { first -> String }
trait Second { second -> String }
impl First + Second for Int {
  first -> String { "first" }
  second -> String { "second" }
}
class Runner {
  Self.run<T>(_ value: T) -> String where T |= First, T |= Second {
    value.first + value.second
  }
}
let res = Runner.run(1)
"#;
    let (vm, module) = vm_support::run_inline(source).expect("combined conformance execution");
    assert_eq!(named(&vm, module, "res").expect("res").to_string(&vm), "firstsecond");
}

#[test]
fn cv45_runtime_concrete_conditional_witness_executes() {
    let source = r#"
trait Printable {
  print -> String
}

class User {

  init Self() {}
}

impl Printable for User {
  print -> String { "boxed_user" }
}

class Box<T> {
  _value: T

  init Self(_ v: T) {
    _value = v
  }
}

impl<T> Printable for Box<T>
  where T |= Printable
{
  print -> String { "boxed_user" }
}

class Discharger {

  Self.display<T>(_ item: T) -> String
    where T |= Printable
  {
    item.print
  }
}

let b = Box.new(User.new())
let res = Discharger.display(b)
"#;
    let (vm, module) = vm_support::run_inline(source).expect("conditional generic execution");
    assert_eq!(named(&vm, module, "res").expect("res").to_string(&vm), "boxed_user");
}

#[test]
fn cv46_runtime_conditional_default_executes() {
    let source = r#"
trait Printable {
  print -> String
  label -> String { "default:" + self.print }
}

class User {

  init Self() {}
}

impl Printable for User {
  print -> String { "user" }
}

class Box<T> {
  _value: T

  init Self(_ v: T) {
    _value = v
  }
}

impl<T> Printable for Box<T>
  where T |= Printable
{
  print -> String { "box" }
}

class Discharger {

  Self.display_label<T>(_ item: T) -> String
    where T |= Printable
  {
    item.label
  }
}

let b = Box.new(User.new())
let res = Discharger.display_label(b)
"#;
    let (vm, module) = vm_support::run_inline(source).expect("conditional default execution");
    assert_eq!(named(&vm, module, "res").expect("res").to_string(&vm), "default:box");
}

#[test]
fn cv47_nested_runtime_evidence_invokes_nested_behavior() {
    let source = r#"
trait Printable {
  print -> String
}

class User {

  init Self() {}
}

impl Printable for User {
  print -> String { "inner_user" }
}

class Box<T> {
  _value: T

  init Self(_ v: T) {
    _value = v
  }
  value -> T {
    _value
  }
}

class Forwarder {

  Self.show<T>(_ item: T) -> String
    where T |= Printable
  {
    item.print
  }
}

impl<T> Printable for Box<T>
  where T |= Printable
{
  print -> String {
    "box[" + Forwarder.show(self.value) + "]"
  }
}

class Discharger {

  Self.display<T>(_ item: T) -> String
    where T |= Printable
  {
    item.print
  }
}

let u = User.new()
let b = Box.new(u)
let res = Discharger.display(b)
"#;
    let (vm, module) = vm_support::run_inline(source).expect("nested evidence execution");
    assert_eq!(named(&vm, module, "res").expect("res").to_string(&vm), "box[inner_user]");
}

#[test]
fn cv48_generic_assumed_nested_evidence() {
    let source = r#"
trait Printable {
  print -> String
}

class User {

  init Self() {}
}

impl Printable for User {
  print -> String { "assumed_user" }
}

class Box<T> {
  _value: T

  init Self(_ v: T) {
    _value = v
  }
  value -> T {
    _value
  }
}

class Helper {

  Self.call_print<T>(_ item: T) -> String
    where T |= Printable
  {
    item.print
  }
}

impl<T> Printable for Box<T>
  where T |= Printable
{
  print -> String {
    "derived(" + Helper.call_print(self.value) + ")"
  }
}

class Wrapper {

  Self.wrap_and_display<T>(_ item: T) -> String
    where T |= Printable
  {
    let b = Box.new(item)
    Helper.call_print(b)
  }
}

let u = User.new()
let res = Wrapper.wrap_and_display(u)
"#;
    let (vm, module) = vm_support::run_inline(source).expect("generic assumed evidence execution");
    assert_eq!(named(&vm, module, "res").expect("res").to_string(&vm), "derived(assumed_user)");
}

#[test]
fn cv49_runtime_type_env_receives_impl_substitution() {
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

class Box<T> {
  _value: T

  init Self(_ v: T) {
    _value = v
  }
  value -> T {
    _value
  }
}

impl<T> Printable for Box<T>
  where T |= Printable
{
  print -> String { "box_type_ok" }
}

class Consumer {

  Self.run<T>(_ item: T) -> String
    where T |= Printable
  {
    item.print
  }
}

let b = Box.new(User.new())
let res = Consumer.run(b)
"#;
    let (vm, module) = vm_support::run_inline(source).expect("type env substitution execution");
    assert_eq!(named(&vm, module, "res").expect("res").to_string(&vm), "box_type_ok");
}

#[test]
fn cv50_slot_isolation_multiple_evidence_values() {
    let source = r#"
trait First {
  first -> String
}

trait Second {
  second -> String
}

class Alpha {

  init Self() {}
}
impl First for Alpha {
  first -> String { "alpha" }
}

class Beta {

  init Self() {}
}
impl Second for Beta {
  second -> String { "beta" }
}

class Pair<A, B> {
  _a: A
  _b: B

  init Self(_ a: A, _ b: B) {
    _a = a
    _b = b
  }
  a -> A { _a }
  b -> B { _b }
}

trait Combined {
  combine -> String
}

class Forwarder {

  Self.f<T>(_ item: T) -> String where T |= First { item.first }

  Self.s<T>(_ item: T) -> String where T |= Second { item.second }
}

impl<A, B> Combined for Pair<A, B>
  where A |= First, B |= Second
{
  combine -> String {
    Forwarder.f(self.a) + "+" + Forwarder.s(self.b)
  }
}

class Runner {

  Self.run<T>(_ item: T) -> String
    where T |= Combined
  {
    item.combine
  }
}

let p = Pair.new(Alpha.new(), Beta.new())
let res = Runner.run(p)
"#;
    let (vm, module) = vm_support::run_inline(source).expect("slot isolation execution");
    assert_eq!(named(&vm, module, "res").expect("res").to_string(&vm), "alpha+beta");
}

#[test]
fn cv51_environment_reuse_repeated_invocations() {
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

class Box<T> {
  _value: T

  init Self(_ v: T) {
    _value = v
  }
}

impl<T> Printable for Box<T>
  where T |= Printable
{
  print -> String { "box" }
}

class Caller {

  Self.run<T>(_ item: T) -> String
    where T |= Printable
  {
    item.print
  }
}

const b1 = Box.new(User.new())
const b2 = Box.new(User.new())
let r1 = Caller.run(b1)
let r2 = Caller.run(b2)
"#;
    let (vm, module) = vm_support::run_inline(source).expect("environment reuse execution");
    assert_eq!(named(&vm, module, "r1").expect("r1").to_string(&vm), "box");
    assert_eq!(named(&vm, module, "r2").expect("r2").to_string(&vm), "box");
}

#[test]
fn cv52_runtime_anti_authority_no_solver_in_vm() {
    // Proves VM executes already-prepared evidence without runtime constraint solver
    let source = r#"
trait Printable {
  print -> String
}

class Item {

  init Self() {}
}

impl Printable for Item {
  print -> String { "item" }
}

class Discharger {

  Self.run<T>(_ item: T) -> String
    where T |= Printable
  {
    item.print
  }
}

let res = Discharger.run(Item.new())
"#;
    let (vm, module) = vm_support::run_inline(source).expect("anti-authority execution");
    assert_eq!(named(&vm, module, "res").expect("res").to_string(&vm), "item");
}

#[test]
fn cv73_runtime_rooting_nested_evidence_survives_gc() {
    let source = r#"
trait Printable {
  print -> String
}

class User {

  init Self() {}
}

impl Printable for User {
  print -> String { "user_gc" }
}

class Box<T> {
  _value: T

  init Self(_ v: T) {
    _value = v
  }
  value -> T {
    _value
  }
}

class Forwarder {

  Self.show<T>(_ item: T) -> String
    where T |= Printable
  {
    item.print
  }
}

impl<T> Printable for Box<T>
  where T |= Printable
{
  print -> String {
    Forwarder.show(self.value)
  }
}

class Consumer {

  Self.run<T>(_ item: T) -> String
    where T |= Printable
  {
    item.print
  }
}

let b = Box.new(User.new())
let res = Consumer.run(b)
"#;
    let (mut vm, module) = vm_support::run_inline(source).expect("gc execution");
    // Run full collection cycle
    vm.force_gc();
    assert_eq!(named(&vm, module, "res").expect("res").to_string(&vm), "user_gc");
}

#[test]
fn cv59_cross_module_conditional_witness_executes() {
    let temp = tempfile::tempdir().expect("temporary project");
    let root = temp.path();
    std::fs::write(
        root.join("Archon.toml"),
        "[package]\nname = \"conditional_conformance_modules\"\nnamespace = \"conditional_conformance_modules\"\nversion = \"0.1.0\"\n[lib]\n[[bin]]\nname = \"conditional_conformance_modules\"\nentry = \"conditional_conformance_modules.main\"\n",
    )
    .expect("project manifest");
    let source = root.join("src");
    std::fs::create_dir_all(&source).expect("source directory");
    std::fs::write(source.join(".telos"), "expose .provider\nexpose .main\n").expect("package manifest");
    std::fs::write(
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

class Box<T> {
  _value: T

  init Self(_ v: T) {
    _value = v
  }
}

impl<T> Printable for Box<T>
  where T |= Printable
{
  print -> String { "provider_box" }
}

class Discharger {

  Self.display<T>(_ item: T) -> String
    where T |= Printable
  {
    item.print
  }
}

export Printable, User, Box, Discharger
"#,
    )
    .expect("provider source");
    std::fs::write(
        source.join("main.telos"),
        r#"
from .provider import User, Box, Discharger

let b = Box.new(User.new())
let result = Discharger.display(b)
"#,
    )
    .expect("consumer source");

    let program = telos_core::modules::compile::ProgramCompiler::compile_entry_selection(telos_core::modules::compile::EntrySelection::Project(
        std::path::PathBuf::from(root),
    ))
    .expect("cross-module conditional project compiles");
    let mut vm = telos_core::vm::VM::new();
    vm.run_compiled(&program).expect("cross-module conditional project executes");
    let entry_id = program.initialization_order.last().expect("entry module");
    let module = vm.module_registry.get(entry_id).expect("entry module registered").object;
    assert_eq!(named(&vm, module, "result").expect("result").to_string(&vm), "provider_box");
}
