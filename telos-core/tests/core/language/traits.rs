//! C3 trait compiler/runtime boundary tests.

use super::vm_support;
use std::sync::Arc;
use telos_core::modules::compile::{EntrySelection, ProgramAnalyzer, ProgramCompiler};
use telos_core::value::Value;

fn analyze_against_canonical_image(source: &str) -> telos_core::modules::compile::AnalyzedProgram {
    let limits = telos_compiler_artifact::limits::ValidationLimits::default();
    let scratch = tempfile::TempDir::new().expect("scratch directory for canonical Universe artifact");
    let universe = super::super::modules_package_chain_support::full_universe(&limits, scratch.path());
    ProgramAnalyzer::analyze_entry_selection_with_image(EntrySelection::Inline(Arc::from(source)), universe.formal_image.clone())
        .expect("source analyzes against the canonical Universe image")
}

#[test]
fn random_facade_client_has_complete_source_trait_evidence() {
    let source = "from universe.random import Xoshiro256PlusPlus\nlet rng = Xoshiro256PlusPlus.seed(42)\nlet result = rng.nextBool\n";
    let mut session = telos_core::modules::compile_session::ProgramCompilationSession::standalone().unwrap();
    let program = session.compile_fixture(std::path::Path::new("random-client.telos"), source).unwrap();
    let lowering = &program.modules[&program.entry].lowering;
    assert!(
        lowering
            .trait_invocations
            .values()
            .any(|spec| spec.selection.requirement.selector.encode() == "nextBool"),
        "client closure includes source conformance"
    );
}

#[test]
fn constrained_generic_conformance_survives_closure_capture() {
    let source = r#"
trait Readable {
  value -> Int
}

class Source {
  value -> Int { 42 }
}

impl Readable for Source {}

class Factory {
  make<S>(_ source: S) -> () -> Int where S |= Readable {
    || { source.value }
  }
}

let read = Factory().make(Source())
let result = read()
"#;
    let mut session = telos_core::modules::compile_session::ProgramCompilationSession::standalone().unwrap();
    let program = session
        .compile_fixture(std::path::Path::new("generic-conformance-closure.telos"), source)
        .expect("a constrained generic call in a closure must lower with its conformance evidence");
    let mut vm = vm_support::universe_vm();
    vm.run_compiled(&program).expect("captured trait call executes");
    let module = vm.module_registry.get(&program.entry).expect("entry module").object;
    assert_eq!(named(&vm, module, "result").unwrap().to_string(&vm), "42");
}

#[test]
fn initializer_local_conformances_survive_multiple_nested_closures() {
    let source = r#"
trait Readable {
  value -> Int
  subscribe(_ observer: () -> Unit) -> Unit
}

class Source {
  _value: Int
  init Self(_ value: Int) { _value = value }
  value -> Int { _value }
  subscribe(_ observer: () -> Unit) -> Unit { () }
}

impl Readable for Source {}

class Pair {
  _read: () -> Int

  init Self<L, R>(_ left: L, _ right: R) where L |= Readable, R |= Readable {
    let leftRegistration = left.subscribe(|| {
      let current = left.value + right.value
      ()
    })
    let rightRegistration = right.subscribe(|| {
      let current = left.value + right.value
      ()
    })
    _read = || { left.value + right.value }
  }

  value -> Int { _read.call() }
}

let result = Pair(Source(20), Source(22)).value
"#;
    let mut session = telos_core::modules::compile_session::ProgramCompilationSession::standalone().unwrap();
    let program = session
        .compile_fixture(std::path::Path::new("initializer-conformance-closures.telos"), source)
        .expect("initializer-local evidence must project into nested closures");
    let mut vm = vm_support::universe_vm();
    vm.run_compiled(&program).expect("nested trait calls execute with captured evidence");
    let module = vm.module_registry.get(&program.entry).expect("entry module").object;
    assert_eq!(named(&vm, module, "result").unwrap().to_string(&vm), "42");
}

#[test]
fn generic_disposable_erasure_runs_nested_closure() {
    let source = r#"
from universe.collection.list import List

trait Disposable {
  dispose() -> Unit
}

class DisposalEntry {
  _dispose: () -> Unit
  init Self(_ dispose: () -> Unit) { _dispose = dispose }
  dispose() -> Unit { _dispose.call() }
}

class Probe {
  _action: () -> Unit
  init Self(_ action: () -> Unit) { _action = action }
  dispose() -> Unit { _action.call() }
}

impl Disposable for Probe {}

class Composite {
  _resources: List<DisposalEntry>
  init Self() { _resources = List<DisposalEntry>() }
  add<D>(_ resource: D) -> Unit where D |= Disposable {
    _resources.append(DisposalEntry(|| { resource.dispose() }))
  }
  dispose() -> Unit {
    let mut index = 0
    let resourceCount = _resources.size
    while index < resourceCount {
      let resource = _resources.at(index)
      index = index + 1
      resource.dispose()
    }
  }
}

impl Disposable for Composite {}

let events = List<Int>()
let composite = Composite()
composite.add(Probe(|| { events.append(1) }))
composite.dispose()
let result = events.size
"#;
    let mut session = telos_core::modules::compile_session::ProgramCompilationSession::standalone().unwrap();
    let program = session
        .compile_fixture(std::path::Path::new("generic-disposable-closure.telos"), source)
        .expect("generic disposal closure source compiles");
    let mut vm = vm_support::universe_vm();
    vm.run_compiled(&program).expect("generic disposal closure executes");
    let module = vm.module_registry.get(&program.entry).expect("entry module").object;
    assert_eq!(named(&vm, module, "result").unwrap().to_string(&vm), "1");
}

#[test]
fn generic_witness_keeps_subclass_override_dispatch() {
    let source = r#"
trait Named {
  name -> String
}

base class Base {
  init Self() {}
  name -> String { "base" }
}

class Derived is Base {
  init Self() { super() }
  name -> String { "derived" }
}

impl Named for Base {}

class Holder {
  init Self() {}
  name -> String { "holder" }
  nameOf<N>(_ value: N) -> String where N |= Named {
    value.name
  }
  deferredNameOf<N>(_ value: N) -> String where N |= Named {
    let read = || { value.name }
    read.call()
  }
}

class Factory {
  Self.make() -> Base { Derived() }
}

let holder = Holder()
let base = Factory.make()
let direct = holder.nameOf(base)
let deferred = holder.deferredNameOf(base)
"#;
    let mut session = telos_core::modules::compile_session::ProgramCompilationSession::standalone().unwrap();
    let program = session
        .compile_fixture(std::path::Path::new("generic-witness-override.telos"), source)
        .expect("generic witness override source compiles");
    let mut vm = vm_support::universe_vm();
    vm.run_compiled(&program).expect("generic witness override executes");
    let module = vm.module_registry.get(&program.entry).expect("entry module").object;
    assert_eq!(named(&vm, module, "direct").unwrap().to_string(&vm), "derived");
    assert_eq!(named(&vm, module, "deferred").unwrap().to_string(&vm), "derived");
}

#[test]
fn random_secure_runtime_contract_is_not_a_generator() {
    let source = r#"
from universe.random import SecureRandom, EntropyError
let secure = SecureRandom.system
let zero = secure.bytes(0)
let one = secure.bytes(1)
let mut caught = false
try { secure.bytes(-1) } on ArgumentError error { caught = true }
let result = zero.size + one.size
"#;
    let mut session = telos_core::modules::compile_session::ProgramCompilationSession::standalone().unwrap();
    let program = session
        .compile_fixture(std::path::Path::new("secure-random.telos"), source)
        .expect("secure source compiles");
    let mut vm = vm_support::universe_vm();
    vm.run_compiled(&program).expect("secure source executes");
    let module = vm.module_registry.get(&program.entry).expect("entry module").object;
    assert_eq!(named(&vm, module, "result").unwrap().to_string(&vm), "1");
    assert_eq!(named(&vm, module, "caught").unwrap().to_string(&vm), "true");
}

#[test]
fn random_rejects_secure_conformance_hidden_children_and_wrong_output_types() {
    for (source, expected) in [
        (
            "from universe.random import SecureRandom, Generator\nclass Consumer { Self.use<G>(_ generator: G) -> Int where G |= Generator = generator.nextU64 }\nConsumer.use(SecureRandom.system)",
            "genericconstraintunsatisfied",
        ),
        ("import universe.random.xoshiro256pp\n", "moduleexposurerejected"),
        (
            "from universe.random import Xoshiro256PlusPlus, Bernoulli\nlet wrong: Int = Bernoulli(0.5).sample(using: Xoshiro256PlusPlus.seed(42))",
            "assignable",
        ),
        (
            "from universe.random import Xoshiro256PlusPlus\nXoshiro256PlusPlus.seed(42).nextInt(below: 1.0)",
            "argument",
        ),
    ] {
        let mut session = telos_core::modules::compile_session::ProgramCompilationSession::standalone().unwrap();
        let error = session
            .compile_fixture(std::path::Path::new("random-negative.telos"), source)
            .expect_err("invalid random client must fail");
        assert!(error.to_string().to_lowercase().contains(expected), "{error}");
    }
}

#[test]
fn random_sampling_preserves_numeric_policy_without_candidate_overshoot() {
    let source = r#"
from universe.random import Generator
class Script {
  mut _index: Int
  init Self() { _index = 0 }
  nextU64 -> Int {
    _index = _index + 1
    if _index % 2 == 1 { return 0xffffffffffffffff }
    17
  }
}

impl Generator for Script {}
let result = Script().nextInt(below: 1 << 69)
"#;
    let mut session = telos_core::modules::compile_session::ProgramCompilationSession::standalone().unwrap();
    let program = session.compile_fixture(std::path::Path::new("random-policy.telos"), source).unwrap();
    let mut vm = vm_support::universe_vm();
    vm.numeric_policy.max_integer_bits = Some(70);
    vm.run_compiled(&program)
        .expect("masked first chunk never builds an avoidable 128-bit candidate");
    let module = vm.module_registry.get(&program.entry).unwrap().object;
    assert_eq!(named(&vm, module, "result").unwrap().to_string(&vm), "571849066284996100113");

    let mut session = telos_core::modules::compile_session::ProgramCompilationSession::standalone().unwrap();
    let oversized = session
        .compile_fixture(
            std::path::Path::new("random-limit.telos"),
            "from universe.random import Xoshiro256PlusPlus\nlet result = Xoshiro256PlusPlus.seed(42).nextInt(below: 1 << 140)\n",
        )
        .unwrap();
    vm.numeric_policy.max_integer_bits = Some(128);
    let error = vm.run_compiled(&oversized).expect_err("oversized bound preserves ordinary numeric failure");
    assert!(error.to_string().contains("Numeric limit exceeded"), "{error}");
}

#[test]
fn random_secure_bytes_reject_unrepresentable_allocation_before_host_fill() {
    let source = "from universe.random import SecureRandom\nlet result = SecureRandom.system.bytes(10 ** 100)\n";
    let mut session = telos_core::modules::compile_session::ProgramCompilationSession::standalone().unwrap();
    let program = session
        .compile_fixture(std::path::Path::new("secure-random-large-count.telos"), source)
        .expect("large integer count is a valid source expression");
    let mut vm = vm_support::universe_vm();
    let error = vm
        .run_compiled(&program)
        .expect_err("host-sized Bytes allocation rejects an unrepresentable count");
    assert!(error.to_string().contains("non-negative integer index"), "{error}");
}

#[test]
fn random_secure_bytes_respect_general_byte_buffer_limit() {
    let mut session = telos_core::modules::compile_session::ProgramCompilationSession::standalone().unwrap();
    let program = session
        .compile_fixture(
            std::path::Path::new("secure-random-byte-limit.telos"),
            "from universe.random import SecureRandom\nSecureRandom.system.bytes(9)\n",
        )
        .unwrap();
    let mut vm = vm_support::universe_vm();
    vm.max_byte_buffer_len = 8;
    let error = vm.run_compiled(&program).expect_err("source allocation must reject before OS fill");
    assert!(error.to_string().contains("Byte buffer limit exceeded: requested 9 octets, limit 8"), "{error}");
}

fn named(vm: &telos_core::vm::VM, module: telos_core::heap::ObjRef, name: &str) -> Option<Value> {
    let symbol = vm.interner.find(name)?;
    vm.heap.module(module).get(symbol)
}

#[test]
fn generic_trait_witness_transports_method_binders_exact_and_forwarded_evidence() {
    let source = r#"
trait Supplies {
  value -> Int
  label -> Int = self.value
}
class Left {}
class Right {}
impl Supplies for Left { value -> Int = 3 }
impl Supplies for Right { value -> Int = 7 }
trait Combine {
  combine<A, B>(_ left: A, _ right: B) -> Int
    where A |= Supplies, B |= Supplies
}
class Mixer {}
impl Combine for Mixer {
  combine<X, Y>(_ left: X, _ right: Y) -> Int
    where Y |= Supplies, X |= Supplies
  {
    let leftValues = List<X>()
    leftValues.append(left)
    System.gc
    left.label * 10 + right.label + leftValues.size - 1
  }
}
class Caller {
  Self.exact(_ mixer: Mixer) -> Int = mixer.combine(Left(), Right())
  Self.forwarded<P, Q>(_ mixer: Mixer, _ left: P, _ right: Q) -> Int
    where P |= Supplies, Q |= Supplies
  = mixer.combine(left, right)
}
let top = Mixer().combine(Left(), Right())
let member = Caller.exact(Mixer())
let forwarded = Caller.forwarded(Mixer(), Right(), Left())
"#;
    let analyzed = analyze_against_canonical_image(source);
    assert!(!analyzed.semantic.has_errors(), "{:#?}", analyzed.semantic.diagnostics);
    let program = ProgramCompiler::compile_analyzed(&analyzed).expect("canonical witness specialization compiles");
    let lowering = &program.modules[&program.entry].lowering;
    let selections: Vec<_> = lowering
        .trait_invocations
        .values()
        .filter(|spec| spec.selection.signature.selector.encode() == "combine(_,_)")
        .collect();
    assert_eq!(selections.len(), 3);
    for spec in selections {
        let recipe = spec
            .call_environment_recipe
            .as_ref()
            .expect("selected witness retains method call-entry recipe");
        assert_eq!(recipe.bindings.len(), 2);
        assert_eq!(recipe.conformance_slots.len(), 4);
        let selected = spec.selection.callable.as_ref().expect("source witness");
        let signature = analyzed.semantic.callable_signatures.get(selected).expect("canonical witness signature");
        let generic = signature.generics.as_ref().expect("witness method binders");
        for (parameter, _) in recipe.bindings.iter() {
            assert_eq!(
                parameter.owner,
                telos_type_meta::generic::StableTypeParameterOwnerRef::Callable(recipe.callable.clone())
            );
        }
        assert_eq!(generic.parameters.len(), recipe.bindings.len());
    }
    let mut vm = vm_support::universe_vm();
    vm.run_compiled(&program).expect("exact and forwarded witnesses execute with method evidence");
    let module = vm.module_registry.get(&program.entry).expect("entry module").object;
    assert_eq!(named(&vm, module, "top").unwrap().to_string(&vm), "37");
    assert_eq!(named(&vm, module, "member").unwrap().to_string(&vm), "37");
    assert_eq!(named(&vm, module, "forwarded").unwrap().to_string(&vm), "73");
}

#[test]
fn trait_declaration_is_compile_time_only_and_surrounding_code_executes() {
    let source = r#"
trait Display {
  render() -> String = "trait"
}

let result = "surrounding"
"#;
    let mut vm = vm_support::universe_vm();
    let class_count = vm.classes.len();
    let program = ProgramCompiler::compile_entry_selection(EntrySelection::Inline(Arc::from(source))).expect("trait source compiles");
    vm.run_compiled(&program).expect("trait-containing module executes");
    let entry_id = program.initialization_order.last().expect("entry module");
    let module = vm.module_registry.get(entry_id).expect("entry module registered").object;

    assert_eq!(vm.classes.len(), class_count, "trait must not allocate a runtime class");
    assert_eq!(named(&vm, module, "result").expect("result binding").to_string(&vm), "surrounding");
    assert!(named(&vm, module, "Display").is_none(), "trait must not bind an ordinary runtime value");
}

#[test]
fn trait_default_is_not_injected_into_an_unrelated_runtime_class() {
    let source = r#"
trait Display {
  render() -> String = "trait"
}

class Other {
  render() -> String = "other"
}

let result = Other().render()
"#;
    let (vm, module) = vm_support::run_inline(source).expect("trait and unrelated class execute");
    assert_eq!(named(&vm, module, "result").expect("result binding").to_string(&vm), "other");
}

#[test]
fn trait_evidenced_default_and_witness_execute_without_target_installation() {
    let source = r#"
trait Identified {
  name -> String
  label -> String = self.name
}

class User {}
impl Identified for User { name -> String = "user" }
class Caller { run(_ user: User) -> String = user.label }
let result = Caller().run(User())
"#;
    let program = ProgramCompiler::compile_entry_selection(EntrySelection::Inline(Arc::from(source))).expect("trait evidence compiles");
    let lowering = &program.modules[&program.entry].lowering;
    assert!(!lowering.trait_invocations.is_empty(), "ordinary trait call has lowering evidence");
    let mut vm = vm_support::universe_vm();
    vm.run_compiled(&program).expect("trait evidence executes");
    let module = vm.module_registry.get(&program.entry).expect("entry module").object;
    assert_eq!(named(&vm, module, "result").expect("result binding").to_string(&vm), "user");
    let user = named(&vm, module, "User").expect("User binding");
    let user_class = user.as_obj().expect("User class");
    let label = vm.interner.find("label").expect("label symbol");
    assert!(vm.heap.class(user_class).get_method(label).is_none(), "trait default stays detached");
}

#[test]
fn ordinary_trait_lowering_preserves_exact_and_derived_dispatch_evidence() {
    let source = r#"
trait ExactTag { value -> Int = 1 }
class ExactReceiver {}
impl ExactTag for ExactReceiver {}

class Caller {
  inspect(_ exact: ExactReceiver) -> Int {
    let exactValue = exact.value
    let receiver = [1, 2].iter
    let list = receiver.toList
    exactValue + list.size
  }
}
"#;
    let analyzed = analyze_against_canonical_image(source);
    assert!(!analyzed.semantic.has_errors(), "semantic diagnostics: {:#?}", analyzed.semantic.diagnostics);

    let find_selection = |occurrence: &str| {
        analyzed
            .semantic
            .callable_analyses
            .iter()
            .filter(|(callable, _)| callable.owner.module() == &analyzed.entry)
            .flat_map(|(_, analysis)| analysis.expressions.values())
            .find_map(|expression| {
                if source.get(expression.range.start..expression.range.end)? != occurrence {
                    return None;
                }
                match expression.trait_dispatch.as_ref()? {
                    telos_semantic::trait_dispatch::TraitDispatchSite::Evidenced(selection) => Some((expression.range, selection)),
                    _ => None,
                }
            })
            .unwrap_or_else(|| panic!("missing evidenced trait dispatch at {occurrence}"))
    };

    let (exact_range, exact_selection) = find_selection("exact.value");
    assert!(matches!(
        &exact_selection.evidence,
        telos_semantic::generic_evidence::GenericConformanceEvidence::Exact(_)
    ));
    let (derived_range, derived_selection) = find_selection("receiver.toList");
    let telos_semantic::generic_evidence::GenericConformanceEvidence::Derived(derived_evidence) = &derived_selection.evidence else {
        panic!("expected guarded Derived semantic evidence, got {:#?}", derived_selection.evidence);
    };
    assert!(matches!(
        &derived_evidence.origin,
        telos_semantic::generic_evidence::DerivedConformanceOrigin::GuardedRule { .. }
    ));

    let compiled = ProgramCompiler::compile_analyzed(&analyzed).expect("selected trait dispatches lower");
    let lowering = &compiled.modules[&analyzed.entry].lowering;
    for (range, expected_selection) in [(exact_range, exact_selection), (derived_range, derived_selection)] {
        let spec = lowering
            .trait_invocations
            .iter()
            .find_map(|(site, spec)| {
                (site.range == range && site.kind == telos_core::modules::semantic_lowering::LoweringSiteKind::TraitInvoke).then_some(spec)
            })
            .unwrap_or_else(|| panic!("missing TraitInvocationSpec at {range:?}"));
        assert_eq!(
            &spec.selection, expected_selection,
            "lowering must preserve the complete canonical selection and evidence"
        );
    }
}

#[test]
fn trait_evidenced_bound_reference_executes_detached_default() {
    let source = r#"
trait Identified {
  name -> String
  label -> String = self.name
}

class User {}
impl Identified for User { name -> String = "user" }
class Caller {
  capture(_ user: User) -> Dynamic { &user.label }
  run(_ user: User) -> String {
    let f = &user.label
    f.get()
  }
  runValue(_ user: User) -> String {
    let f = &user.label
    f.value
  }
}
let user = User()
let family = Caller().capture(user)
let result = Caller().run(user)
let valueResult = Caller().runValue(user)
"#;
    let program = ProgramCompiler::compile_entry_selection(EntrySelection::Inline(Arc::from(source))).expect("trait bound reference compiles");
    let mut vm = vm_support::universe_vm();
    vm.run_compiled(&program).expect("trait bound reference executes");
    let module = vm.module_registry.get(&program.entry).expect("entry module").object;
    assert_eq!(named(&vm, module, "result").expect("result binding").to_string(&vm), "user");
    assert_eq!(named(&vm, module, "valueResult").expect("valueResult binding").to_string(&vm), "user");
    let family = named(&vm, module, "family").expect("family binding");
    let family_id = family.as_obj().expect("family must be a heap object");
    assert!(
        matches!(vm.heap.get(family_id), telos_core::heap::Object::Family(_)),
        "trait-derived exact reference must be Object::Family, got {}",
        family.type_name()
    );
    let call_zero = vm.get_or_intern("call()");
    assert!(
        vm.send_dynamic(family, call_zero, &[]).is_err(),
        "Getter trait Family must reject nullary method-kind call()"
    );
}

#[test]
fn trait_evidenced_bound_reference_executes_conformance_witness() {
    let source = r#"
trait Marked { marker -> String }
class User {}
impl Marked for User { marker -> String = "witness-user" }
class Caller {
  capture(_ user: User) -> Dynamic { &user.marker }
  run(_ user: User) -> String {
    let f = &user.marker
    f.get()
  }
  runValue(_ user: User) -> String {
    let f = &user.marker
    f.value
  }
}
let user = User()
let family = Caller().capture(user)
let result = Caller().run(user)
let valueResult = Caller().runValue(user)
"#;
    let program = ProgramCompiler::compile_entry_selection(EntrySelection::Inline(Arc::from(source))).expect("trait witness bound reference compiles");
    let mut vm = vm_support::universe_vm();
    vm.run_compiled(&program).expect("trait witness bound reference executes");
    let module = vm.module_registry.get(&program.entry).expect("entry module").object;
    assert_eq!(named(&vm, module, "result").expect("result binding").to_string(&vm), "witness-user");
    assert_eq!(named(&vm, module, "valueResult").expect("valueResult binding").to_string(&vm), "witness-user");
    let family = named(&vm, module, "family").expect("family binding");
    let family_id = family.as_obj().expect("family must be a heap object");
    assert!(
        matches!(vm.heap.get(family_id), telos_core::heap::Object::Family(_)),
        "trait-derived witness reference must be Object::Family, got {}",
        family.type_name()
    );
    let call_zero = vm.get_or_intern("call()");
    assert!(
        vm.send_dynamic(family, call_zero, &[]).is_err(),
        "Getter trait Family must reject nullary method-kind call()"
    );
    let user = named(&vm, module, "User").expect("User binding").as_obj().expect("User class");
    let marker = vm.interner.find("marker").expect("marker symbol");
    assert!(
        vm.heap.class(user).get_method(marker).is_none(),
        "conformance witness must remain detached from the target class"
    );
}

#[test]
fn nested_trait_defaults_preserve_conformance_environment() {
    let source = r#"
trait Identified {
  name -> String
  label -> String = self.name
  decorated -> String = "[\(self.label)]"
}

class User {}
impl Identified for User { name -> String = "user" }
class Caller { run(_ user: User) -> String = user.decorated }
let result = Caller().run(User())
"#;
    let program = ProgramCompiler::compile_entry_selection(EntrySelection::Inline(Arc::from(source))).expect("nested trait defaults compile");
    let mut vm = vm_support::universe_vm();
    vm.run_compiled(&program).expect("nested trait defaults execute");
    let module = vm.module_registry.get(&program.entry).expect("entry module").object;
    assert_eq!(named(&vm, module, "result").expect("result binding").to_string(&vm), "[user]");
}

#[test]
fn trait_default_executes_abstract_getter_satisfied_by_inherent_member() {
    let source = r#"
trait Named {
  name -> String
  label -> String = "<\(self.name)>"
}

class User {
  name -> String = "inherent-user"
}
impl Named for User {}
class Caller { run(_ user: User) -> String = user.label }
let result = Caller().run(User())
"#;
    let program = ProgramCompiler::compile_entry_selection(EntrySelection::Inline(Arc::from(source))).expect("inherent trait witness compiles");
    let mut vm = vm_support::universe_vm();
    vm.run_compiled(&program).expect("inherent trait witness executes");
    let module = vm.module_registry.get(&program.entry).expect("entry module").object;
    assert_eq!(named(&vm, module, "result").expect("result binding").to_string(&vm), "<inherent-user>");
}

#[test]
fn trait_default_executes_abstract_getter_satisfied_by_inherited_member() {
    let source = r#"
trait Named {
  name -> String
  label -> String = "<\(self.name)>"
}

base class Entity {
  name -> String = "inherited-user"
}
class User is Entity {}
impl Named for User {}
class Caller { run(_ user: User) -> String = user.label }
let result = Caller().run(User())
"#;
    let program = ProgramCompiler::compile_entry_selection(EntrySelection::Inline(Arc::from(source))).expect("inherited trait witness compiles");
    let mut vm = vm_support::universe_vm();
    vm.run_compiled(&program).expect("inherited trait witness executes");
    let module = vm.module_registry.get(&program.entry).expect("entry module").object;
    assert_eq!(named(&vm, module, "result").expect("result binding").to_string(&vm), "<inherited-user>");
}

#[test]
fn generic_trait_default_dispatches_nested_abstract_method_calls() {
    let source = r#"
trait Scalable<T> {
  scale(_ value: T) -> T
  twice(_ value: T) -> T = self.scale(self.scale(value))
}

class Doubler {}
impl Scalable<Int> for Doubler {
  scale(_ value: Int) -> Int = value * 2
}
class Caller { run(_ value: Doubler) -> Int { value.twice(3) } }
let result = Caller().run(Doubler())
"#;
    let program = ProgramCompiler::compile_entry_selection(EntrySelection::Inline(Arc::from(source))).expect("generic trait default compiles");
    let mut vm = vm_support::universe_vm();
    vm.run_compiled(&program).expect("generic trait default executes");
    let module = vm.module_registry.get(&program.entry).expect("entry module").object;
    assert_eq!(named(&vm, module, "result").expect("result binding").to_string(&vm), "12");
}

#[test]
fn specialized_generic_targets_keep_distinct_trait_execution() {
    let source = r#"
trait Tagged { tag -> String }
class Stash<T> { init Self() {} }
impl Tagged for Stash<String> { tag -> String = "string" }
impl Tagged for Stash<Int> { tag -> String = "int" }
class Caller {
  stringTag(_ value: Stash<String>) -> String = value.tag
  intTag(_ value: Stash<Int>) -> String = value.tag
}
let caller = Caller()
let stringValue: Stash<String> = Stash()
let intValue: Stash<Int> = Stash()
let stringResult = caller.stringTag(stringValue)
let intResult = caller.intTag(intValue)
"#;
    let program = ProgramCompiler::compile_entry_selection(EntrySelection::Inline(Arc::from(source))).expect("specialized trait targets compile");
    let mut vm = vm_support::universe_vm();
    vm.run_compiled(&program).expect("specialized trait targets execute");
    let module = vm.module_registry.get(&program.entry).expect("entry module").object;
    assert_eq!(named(&vm, module, "stringResult").expect("string result").to_string(&vm), "string");
    assert_eq!(named(&vm, module, "intResult").expect("int result").to_string(&vm), "int");
}

#[test]
fn trait_default_uses_proven_conditional_inherent_witness() {
    let source = r#"
trait Tagged {
  tag -> String = "default"
  label -> String = self.tag
}
base class NumericBase {}
class Numeric is NumericBase {}
class Stash<T> { init Self() {} }
impl<T> Stash<T> where T <: NumericBase { tag -> String = "number" }
impl<T> Tagged for Stash<T> {}
class Caller { run(_ value: Stash<Numeric>) -> String = value.label }
let value: Stash<Numeric> = Stash()
let result = Caller().run(value)
"#;
    let program = ProgramCompiler::compile_entry_selection(EntrySelection::Inline(Arc::from(source))).expect("conditional inherent trait witness compiles");
    let mut vm = vm_support::universe_vm();
    vm.run_compiled(&program).expect("conditional inherent trait witness executes");
    let module = vm.module_registry.get(&program.entry).expect("entry module").object;
    assert_eq!(named(&vm, module, "result").expect("result binding").to_string(&vm), "number");
}

#[test]
fn recursive_trait_default_reuses_conformance_environment() {
    let source = r#"
trait Recursive {
  countdown(_ n: Int) -> Int {
    return (n == 0).ifTrue(
      || { 0 },
      ifFalse: || { self.countdown(n - 1) }
    )
  }
}
class User {}
impl Recursive for User {}
class Caller { run(_ user: User) -> Int = user.countdown(3) }
let result = Caller().run(User())
"#;
    let program = ProgramCompiler::compile_entry_selection(EntrySelection::Inline(Arc::from(source))).expect("recursive trait default compiles");
    let mut vm = vm_support::universe_vm();
    vm.run_compiled(&program).expect("recursive trait default executes");
    let module = vm.module_registry.get(&program.entry).expect("entry module").object;
    assert_eq!(named(&vm, module, "result").expect("result binding").to_string(&vm), "0");
}

#[test]
fn trait_default_conformance_environment_survives_forced_gc() {
    let source = r#"
trait Identified {
  name -> String
  label -> String {
    System.gc
    self.name
  }
}
class User {}
impl Identified for User { name -> String = "gc-user" }
class Caller { run(_ user: User) -> String = user.label }
let result = Caller().run(User())
"#;
    let program = ProgramCompiler::compile_entry_selection(EntrySelection::Inline(Arc::from(source))).expect("GC trait default compiles");
    let mut vm = vm_support::universe_vm();
    vm.run_compiled(&program).expect("GC trait default executes");
    let module = vm.module_registry.get(&program.entry).expect("entry module").object;
    assert_eq!(named(&vm, module, "result").expect("result binding").to_string(&vm), "gc-user");
}

#[test]
fn trait_default_executes_abstract_getter_satisfied_by_data_component() {
    let source = r#"
trait Named {
  name -> String
  label -> String = self.name
}

data Person(name: String)
impl Named for Person {}
class Caller { run(_ person: Person) -> String = person.label }
let result = Caller().run(Person(name: "data-user"))
"#;
    let analyzed = analyze_against_canonical_image(source);
    assert!(!analyzed.semantic.has_errors(), "semantic diagnostics: {:#?}", analyzed.semantic.diagnostics);
    let person = telos_modules::DeclarationId::new(analyzed.entry.clone(), "Person".into());
    assert!(
        analyzed.semantic.declarations.form(&person).is_some(),
        "semantic snapshot must retain the Person declaration"
    );
    assert!(
        analyzed.semantic.data_semantics.data_info(&person).is_some(),
        "semantic snapshot must retain Person data semantics; declarations: {:#?}",
        analyzed.semantic.declarations
    );
    let program = ProgramCompiler::compile_analyzed(&analyzed).expect("data-component trait witness compiles");
    assert_eq!(
        program.modules[&program.entry].lowering.data_decls.len(),
        1,
        "formal module lowering must retain Person data semantics"
    );
    let mut vm = vm_support::universe_vm();
    vm.run_compiled(&program).expect("data-component trait witness executes");
    let module = vm.module_registry.get(&program.entry).expect("entry module").object;
    assert_eq!(named(&vm, module, "result").expect("result binding").to_string(&vm), "data-user");
}
