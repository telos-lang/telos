//! Comprehensive integration test suite validating the entire universe/std/project model.
//! Covers spec test IDs: MODEL-01..05, ROOT-01..05, CORE-01..03, BOOT-01..03,
//! PRE-01..04, NONE-01, PROJ-01..04, NAME-01..03, PKG-01, EXP-01, REF-01..05,
//! META-01..03, SEL-01..03, SHADOW-01..03, STD-01, SCC-01..03.

use std::fs;
use std::path::PathBuf;
use telos_core::modules::RuntimeLinkedRead;
use telos_core::modules::compile::{EntrySelection, ProgramAnalyzer, ProgramCompileError, ProgramCompiler};
use telos_core::native::NativeSourceIndex;
use telos_core::primitive::mut_map::mut_map_insert;
use telos_core::primitive::mut_set::mut_set_insert;
use telos_core::primitive::slice::slice_raw_at;
use telos_core::value::Value;
use telos_core::vm::VM;
use telos_modules::{DunderPolicy, DunderRole, ModuleComponent, ModuleId, ModulePath, ProjectError, ProjectUniverse};
use telos_native_meta::UniverseKey;
use telos_semantic::diagnostic::DiagnosticSeverity;
use tempfile::TempDir;

fn fixture_path(sub: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/universe_v1").join(sub)
}

#[test]
fn invoice_attributes_bound_discounts_cache_totals_and_repeat_calls() {
    let program =
        ProgramCompiler::compile_entry_selection(EntrySelection::Project(fixture_path("attribute_invoice"))).expect("attribute invoice example compiles");
    let mut vm = VM::new();
    vm.run_compiled(&program).expect("attribute invoice example executes");
    let module = program.modules.keys().find(|module| module.path.to_string() == "main").unwrap();
    let object = vm.module_registry.get(module).unwrap().object;
    let mut get = |name: &str| {
        let sym = vm.interner.intern(name);
        vm.heap.module(object).get(sym).unwrap().as_int()
    };
    assert_eq!(get("inRangeDiscount"), Some(10));
    assert_eq!(get("firstDiscount"), Some(25));
    assert_eq!(get("firstTotal"), Some(75));
    assert_eq!(get("firstCachedTotal"), Some(75));
    assert_eq!(get("firstCalculations"), Some(1));
    assert_eq!(get("firstReminderResult"), Some(2));
    assert_eq!(get("firstRemindersSent"), Some(2));
    assert_eq!(get("secondDiscount"), Some(0));
    assert_eq!(get("secondTotal"), Some(200));
    assert_eq!(get("secondCachedTotal"), Some(200));
    assert_eq!(get("secondCalculations"), Some(1));
    assert_eq!(get("secondReminderResult"), Some(2));
    assert_eq!(get("secondRemindersSent"), Some(2));
    assert_eq!(get("restrictedLimit"), Some(10));
}

fn minimal_compile_project() -> TempDir {
    let temp = TempDir::new().expect("temporary project");
    let source = temp.path().join("src");
    fs::create_dir_all(&source).expect("create source directory");
    fs::write(
        temp.path().join("Archon.toml"),
        "[package]\nname = \"minimal_compile\"\nnamespace = \"minimal_compile\"\nversion = \"0.1.0\"\n[lib]\n[[bin]]\nname = \"minimal_compile\"\nentry = \"minimal_compile.main\"\n",
    )
    .expect("project manifest");
    fs::write(source.join(".telos"), "expose .main\n").expect("package source");
    fs::write(source.join("main.telos"), "let value = 1\nexport value\n").expect("entry source");
    temp
}

#[test]
fn dependency_free_minimal_project_compiles_in_process() {
    let temp = minimal_compile_project();
    let result = ProgramCompiler::compile_entry_selection(EntrySelection::Project(temp.path().to_path_buf()));
    assert!(result.is_ok(), "minimal project should compile: {result:#?}");
}

#[test]
fn runtime_attributes_construct_imported_data_and_class_marker_types() {
    let project = minimal_compile_project();
    fs::write(project.path().join("src/.telos"), "expose .annotations\nexpose .main\n").unwrap();
    fs::write(
        project.path().join("src/annotations.telos"),
        r#"
from universe.attribute import Attribute
export data Marker()
impl Attribute for Marker {}
export data Label(label: String)
impl Attribute for Label {}
export class Author {
  mut _name: String
  mut _rank: Int
  init Self(_ name: String, rank: Int) { _name = name; _rank = rank }
  name -> String = _name
  rank -> Int = _rank
}
impl Attribute for Author {}
"#,
    )
    .unwrap();
    fs::write(
        project.path().join("src/main.telos"),
        r#"
from .annotations import Marker, Label, Author
@Marker
@Label(label: "group")
@Author("Ada", rank: 2)
class Engine {
  @Label(label: "hot")
  run() -> Int = 42
}
export Engine
"#,
    )
    .unwrap();
    let program = ProgramCompiler::compile_entry_selection(EntrySelection::Project(project.path().to_path_buf()))
        .expect("marker-conforming runtime attributes compile through ordinary construction");
    let mut vm = VM::new();
    vm.run_compiled(&program).expect("data and class attributes initialize");
    let module = program.modules.keys().find(|module| module.path.to_string() == "main").unwrap();
    let module_object = vm.module_registry.get(module).unwrap().object;
    let engine_name = vm.interner.intern("Engine");
    let engine = vm.heap.module(module_object).get(engine_name).unwrap().as_obj().unwrap();
    let attributes = vm.heap.class(engine).attributes.clone();
    assert_eq!(attributes.len(), 3, "all marker instances remain in source order");
    let label = metadata_send(&mut vm, attributes[1], "label", &[]);
    assert_eq!(vm.heap.string(label.as_obj().unwrap()).as_str(), "group");
    let author = metadata_send(&mut vm, attributes[2], "name", &[]);
    assert_eq!(vm.heap.string(author.as_obj().unwrap()).as_str(), "Ada");
    let rank = metadata_send(&mut vm, attributes[2], "rank", &[]);
    assert_eq!(rank.as_int(), Some(2));
    let method_name = vm.interner.intern("run()");
    let method = vm.heap.class(engine).methods.get(&method_name).copied().unwrap();
    let method_attributes = vm.heap.method(method).attributes.clone();
    assert_eq!(method_attributes.len(), 1);
    let label = metadata_send(&mut vm, method_attributes[0], "label", &[]);
    assert_eq!(vm.heap.string(label.as_obj().unwrap()).as_str(), "hot");
}

#[test]
fn attribute_registration_catalog_only_exposes_successfully_initialized_modules() {
    let project = minimal_compile_project();
    let source = project.path().join("src");
    fs::write(source.join(".telos"), "expose .registered\nexpose .main\n").unwrap();
    fs::write(
        source.join("registered.telos"),
        r#"
from universe.attribute import Attribute, NullaryMethodTarget, RegistrationContext, RegistrationDerive
from universe.module import Module

export data Register(_ key: String, _ rank: Int)
impl Attribute for Register {}

impl<R> RegistrationDerive<NullaryMethodTarget<R, Int>> for Register {
  register(_ target: NullaryMethodTarget<R, Int>, _ context: RegistrationContext<NullaryMethodTarget<R, Int>>) -> Unit {
    context.publish(self.key, target, metadata: self.rank)
  }
}

export class Registered<T> {
  @Register("duplicate", 1)
  first() -> Int = 10

  @Register("duplicate", 2)
  second() -> Int = 20
}

fn catalogSize(_ source: Module) -> Int = source.attributeRegistrations<String, Int>().size
export let beforePublish = catalogSize(__module__)
"#,
    )
    .unwrap();
    fs::write(
        source.join("main.telos"),
        r#"
from .registered import Register, Registered
import .registered as catalogModule
from universe.attribute import PublishedRegistration
from universe.module import Module
from universe.pack import PositionalPack

class FailedRegistration {
  @Register("unpublished", 3)
  method() -> Int = 30
}

let registered = Registered<Int>()
export let result = registered.first() + registered.second()
fn catalog(_ source: Module) -> PositionalPack<PublishedRegistration<String, Int>> =
  source.attributeRegistrations<String, Int>()
fn wrongKeyCount(_ source: Module) -> Int = source.attributeRegistrations<Int, Int>().size
fn wrongMetadataCount(_ source: Module) -> Int = source.attributeRegistrations<String, String>().size
export let registrations = catalog(catalogModule)
export let wrongKey = wrongKeyCount(catalogModule)
export let wrongMetadata = wrongMetadataCount(catalogModule)
throw Error("initializer failure")
"#,
    )
    .unwrap();
    let program = ProgramCompiler::compile_entry_selection(EntrySelection::Project(project.path().to_path_buf())).expect("registrations compile");
    let registered = program.modules.keys().find(|module| module.path.to_string() == "registered").unwrap();
    let mut vm = VM::new();
    vm.materialize_program(&program).expect("catalog modules materialize");
    assert!(vm.attribute_registrations(registered).is_none());
    assert!(vm.attribute_registrations(&program.entry).is_none());

    let err = vm.run_compiled(&program).expect_err("entry initializer throws");
    assert!(err.to_string().contains("initializer failure"), "{err:?}");
    assert!(vm.attribute_registrations(&program.entry).is_none());
    let entry_object = vm.module_registry.get(&program.entry).unwrap().object;
    let result = vm.interner.intern("result");
    assert_eq!(vm.heap.module(entry_object).get(result).and_then(Value::as_int), Some(30));
    for name in ["wrongKey", "wrongMetadata"] {
        let symbol = vm.interner.intern(name);
        assert_eq!(vm.heap.module(entry_object).get(symbol).and_then(Value::as_int), Some(0));
    }
    let dep_object = vm.module_registry.get(registered).unwrap().object;
    let before_publish = vm.interner.intern("beforePublish");
    assert_eq!(vm.heap.module(dep_object).get(before_publish).and_then(Value::as_int), Some(0));

    let registrations_symbol = vm.interner.intern("registrations");
    let guest_registrations = vm.heap.module(entry_object).get(registrations_symbol).unwrap();
    let rows = vm.pack_view_value(guest_registrations).unwrap().positionals();
    let metadata_label = vm.interner.intern("metadata");
    let target_label = vm.interner.intern("target");
    assert_eq!(rows.len(), 2);
    for (index, row) in rows.into_iter().enumerate() {
        let tuple = vm.tuple_view_value(row).unwrap();
        assert_eq!(tuple.get_label(metadata_label).and_then(Value::as_int), Some(index as i64 + 1));
        let target = tuple.get_label(target_label).unwrap();
        let owner = metadata_send(&mut vm, target, "owner", &[]);
        let name = metadata_send(&mut vm, owner, "name", &[]);
        assert_eq!(name, Value::symbol(vm.interner.intern("Registered")));
    }

    vm.initialize_single_module(&program, registered)
        .expect("initialized dependency can be revisited");
    vm.force_gc();
    let registrations = vm.attribute_registrations(registered).expect("initialized dependency publishes its catalog");
    assert_eq!(registrations.len(), 2, "frameworks receive both entries for a duplicate key");
    for (registration, (selector, rank)) in registrations.iter().zip([("first()", 1), ("second()", 2)]) {
        assert_eq!(registration.target.selector.encode(), selector);
        assert_eq!(registration.application.name.as_ref(), "Register");
        assert_eq!(vm.heap.string(registration.key.as_obj().unwrap()).as_str(), "duplicate");
        assert_eq!(registration.metadata.as_int(), Some(rank));
    }
}

#[test]
fn implementation_attributes_resume_the_same_next_wrapper_and_exact_body() {
    let project = minimal_compile_project();
    fs::write(
        project.path().join("src/main.telos"),
        r#"
from universe.attribute import Attribute, GetterTarget, ImplementationContext, ImplementationDerive, GetterImplementationInvocation, GetterImplementationTransform

data Repeat(_ times: Int)
data Increment(_ by: Int)
impl Attribute for Repeat {}
impl Attribute for Increment {}

impl GetterImplementationTransform<Counter, Int> for Repeat {
  invoke(_ invocation: GetterImplementationInvocation<Counter, Int>) -> Int {
    invocation.proceed() + invocation.proceed()
  }
}

impl GetterImplementationTransform<Counter, Int> for Increment {
  invoke(_ invocation: GetterImplementationInvocation<Counter, Int>) -> Int {
    invocation.proceed() + by
  }
}

impl ImplementationDerive<Counter, GetterTarget<Counter, Int>> for Repeat {
  deriveImplementation(_ target: GetterTarget<Counter, Int>, _ context: ImplementationContext<Counter, GetterTarget<Counter, Int>>) -> Unit {
    context.transformGetter(target, using: Repeat(2))
  }
}

impl ImplementationDerive<Counter, GetterTarget<Counter, Int>> for Increment {
  deriveImplementation(_ target: GetterTarget<Counter, Int>, _ context: ImplementationContext<Counter, GetterTarget<Counter, Int>>) -> Unit {
    context.transformGetter(target, using: Increment(1))
  }
}

class Counter {
  init Self() {}
  @Repeat(2)
  @Increment(1)
  count -> Int = 4
}
export let result = Counter().count
"#,
    )
    .unwrap();
    let program =
        ProgramCompiler::compile_entry_selection(EntrySelection::Project(project.path().to_path_buf())).expect("implementation-tier attributes compile");
    let mut vm = VM::new();
    vm.run_compiled(&program).expect("both retries enter the inner wrapper and declared getter");
    let module = program.modules.keys().find(|module| module.path.to_string() == "main").unwrap();
    let object = vm.module_registry.get(module).unwrap().object;
    let result = vm.interner.intern("result");
    assert_eq!(vm.heap.module(object).get(result).unwrap().as_int(), Some(10));
}

#[test]
fn dynamic_attribute_mediators_repeat_proceed_forward_and_mutate_hidden_slots() {
    let project = minimal_compile_project();
    fs::write(
        project.path().join("src/main.telos"),
        r#"
from universe.attribute import Attribute, DeclarationIntercept, DeclarationInvocation, DynamicBehavior, DynamicContext, DynamicLayoutSlot, GetterImplementationInvocation, GetterImplementationTransform, GetterTarget, ImplementationContext, ImplementationDerive, LayoutContext, LayoutDerive
from universe.callable.dispatch import CallSite, Intercepted
from universe.diagnostic.type_error import TypeError

data DoubleCall()
data CountCalls()
data CountInterceptor(_ slot: DynamicLayoutSlot<Counter, Int>)
data RedirectTo(_ fallback: Int)
data RedirectAgain()
data CheckSuperSite()
data AddBonus(_ bonus: Int)

impl Attribute for DoubleCall {}
impl Attribute for CountCalls {}
impl Attribute for RedirectTo {}
impl Attribute for RedirectAgain {}
impl Attribute for CheckSuperSite {}
impl Attribute for AddBonus {}

impl DeclarationIntercept<Counter> for DoubleCall {
  intercept<S, Site, Arm>(around invocation: DeclarationInvocation<Counter, S, Site, Arm>) -> Arm::Result
    where Site |= CallSite<S>,
          Arm |= Intercepted<S>
  {
    invocation.proceed()
    invocation.proceed()
  }
}

impl DeclarationIntercept<Counter> for CountInterceptor {
  intercept<S, Site, Arm>(around invocation: DeclarationInvocation<Counter, S, Site, Arm>) -> Arm::Result
    where Site |= CallSite<S>,
          Arm |= Intercepted<S>
  {
    let current = invocation.layoutGetOrInit(slot, || { 0 })
    invocation.layoutSet(slot, current + 1)
    let verified = invocation.layoutGet(slot)
    if verified != current + 1 {
      throw Error("hidden slot read disagreed with write")
    }
    invocation.proceed()
  }
}

impl DeclarationIntercept<Counter> for RedirectTo {
  intercept<S, Site, Arm>(around invocation: DeclarationInvocation<Counter, S, Site, Arm>) -> Arm::Result
    where Site |= CallSite<S>,
          Arm |= Intercepted<S>
  {
    let dynamicInvocation: Dynamic = invocation
    dynamicInvocation.forward(to: ForwardTarget(fallback))
  }
}

impl DeclarationIntercept<ForwardTarget> for RedirectAgain {
  intercept<S, Site, Arm>(around invocation: DeclarationInvocation<ForwardTarget, S, Site, Arm>) -> Arm::Result
    where Site |= CallSite<S>,
          Arm |= Intercepted<S>
  {
    let dynamicInvocation: Dynamic = invocation
    dynamicInvocation.forward(to: FinalCounter(40))
  }
}

impl DeclarationIntercept<Counter> for CheckSuperSite {
  intercept<S, Site, Arm>(around invocation: DeclarationInvocation<Counter, S, Site, Arm>) -> Arm::Result
    where Site |= CallSite<S>,
          Arm |= Intercepted<S>
  {
    let text: Any = "text"
    if text is not Site::Result {
      throw Error("super Site must include the parent route's wider result")
    }
    if text is Arm::Result {
      throw Error("super Arm must retain the selected arm's narrow result")
    }
    invocation.proceed()
  }
}

impl GetterImplementationTransform<Counter, Int> for AddBonus {
  invoke(_ invocation: GetterImplementationInvocation<Counter, Int>) -> Int {
    invocation.proceed() + bonus
  }
}

impl<Target> DynamicBehavior<Counter, Target> for DoubleCall {
  bind(_ target: Target, _ context: DynamicContext<Counter, Target>) -> Unit {
    context.intercept(DoubleCall())
  }
}

impl<Target> LayoutDerive<Counter, Target> for CountCalls {
  deriveLayout(_ target: Target, _ context: LayoutContext<Counter, Target>) -> Unit {
    let reservation = context.reserve<Int>(#calls)
  }
}

impl<Target> DynamicBehavior<Counter, Target> for CountCalls {
  bind(_ target: Target, _ context: DynamicContext<Counter, Target>) -> Unit {
    let slot = context.layout<Int>(#calls)
    context.intercept(CountInterceptor(slot))
  }
}

impl<Target> DynamicBehavior<Counter, Target> for RedirectTo {
  bind(_ target: Target, _ context: DynamicContext<Counter, Target>) -> Unit {
    context.intercept(self)
  }
}

impl<Target> DynamicBehavior<ForwardTarget, Target> for RedirectAgain {
  bind(_ target: Target, _ context: DynamicContext<ForwardTarget, Target>) -> Unit {
    context.intercept(self)
  }
}

impl<Target> DynamicBehavior<Counter, Target> for CheckSuperSite {
  bind(_ target: Target, _ context: DynamicContext<Counter, Target>) -> Unit {
    context.intercept(self)
  }
}

impl ImplementationDerive<Counter, GetterTarget<Counter, Int>> for AddBonus {
  deriveImplementation(_ target: GetterTarget<Counter, Int>, _ context: ImplementationContext<Counter, GetterTarget<Counter, Int>>) -> Unit {
    context.transformGetter(target, using: AddBonus(10))
  }
}

base class Counter {
  mut _seed: Int
  mut _bodyRuns: Int
  init Self(_ seed: Int) {
    _seed = seed
    _bodyRuns = 0
  }
  seed -> Int = _seed
  bodyRuns -> Int = _bodyRuns

  @AddBonus(10)
  @DoubleCall
  @CountCalls
  step -> Int {
    _bodyRuns = _bodyRuns + 1
    _seed + _bodyRuns
  }

  @RedirectTo(40)
  redirected(_ delta: Int) -> Int = _seed + delta
  incompatibleResult() -> Any = 0

  viaImplicitSend() -> Int = redirected(4)

  @CheckSuperSite
  route(_ value: Int) -> Int = _seed + value
  route(_ value: String) -> Int | String = value
}

class ForwardTarget is Counter {
  init Self(_ seed: Int) { super(seed) }
  @RedirectAgain
  redirected(_ delta: Int) -> Int = self.seed + delta
  @RedirectAgain
  incompatibleResult() -> Int = 1
  route(_ value: Any) -> Int = 100
  viaSuper() -> Int = super.route(2)
}

class OtherCounter is Counter {
  init Self(_ seed: Int) { super(seed) }
}

class FinalCounter is Counter {
  init Self(_ seed: Int) { super(seed) }
  redirected(_ delta: Int) -> Int = self.seed + delta
  incompatibleResult() -> String = "different arm result"
}

fn throughBase(_ value: Counter) -> Int = value.redirected(3)
fn incompatibleThroughBase(_ value: Counter) -> Any = value.incompatibleResult()

let counter = Counter(5)
export let stepped = counter.step
export let runs = counter.bodyRuns
export let forwarded = counter.redirected(2)
export let forwardedThroughBase = throughBase(OtherCounter(12))
export let superResult = ForwardTarget(8).viaSuper()
export let forwardedThroughImplicitSelf = OtherCounter(12).viaImplicitSend()
export let inherited = ForwardTarget(8).step
let incompatible = (|| { incompatibleThroughBase(ForwardTarget(8)); 0 }).on(TypeError) |error| { 1 }
export let rejectedForward = incompatible
"#,
    )
    .unwrap();
    let program = ProgramCompiler::compile_entry_selection(EntrySelection::Project(project.path().to_path_buf()))
        .expect("dynamic and implementation attributes compile together");
    let mut vm = VM::new();
    vm.run_compiled(&program)
        .expect("dynamic mediators repeat proceed, access hidden state, and forward");
    let module = program.modules.keys().find(|module| module.path.to_string() == "main").unwrap();
    let object = vm.module_registry.get(module).unwrap().object;
    let stepped = vm.interner.intern("stepped");
    let runs = vm.interner.intern("runs");
    let forwarded = vm.interner.intern("forwarded");
    let forwarded_through_base = vm.interner.intern("forwardedThroughBase");
    let forwarded_through_implicit_self = vm.interner.intern("forwardedThroughImplicitSelf");
    let inherited = vm.interner.intern("inherited");
    let super_result = vm.interner.intern("superResult");
    let rejected_forward = vm.interner.intern("rejectedForward");
    assert_eq!(vm.heap.module(object).get(stepped).unwrap().as_int(), Some(17));
    assert_eq!(vm.heap.module(object).get(runs).unwrap().as_int(), Some(2));
    assert_eq!(vm.heap.module(object).get(forwarded).unwrap().as_int(), Some(42));
    assert_eq!(vm.heap.module(object).get(forwarded_through_base).unwrap().as_int(), Some(43));
    assert_eq!(vm.heap.module(object).get(forwarded_through_implicit_self).unwrap().as_int(), Some(44));
    assert_eq!(vm.heap.module(object).get(inherited).unwrap().as_int(), Some(20));
    assert_eq!(vm.heap.module(object).get(super_result).unwrap().as_int(), Some(10));
    assert_eq!(vm.heap.module(object).get(rejected_forward).unwrap().as_int(), Some(1));
}

#[test]
fn bilateral_dynamic_attribute_preserves_declared_caller_surface() {
    let project = minimal_compile_project();
    fs::write(
        project.path().join("src/main.telos"),
        r#"
from universe.attribute import Attribute, DeclarationIntercept, DeclarationInvocation, DynamicBehavior, DynamicContext
from universe.callable.dispatch import CallSite, Intercepted

data CheckSurface()
impl Attribute for CheckSurface {}
data DeclineDirect()
impl Attribute for DeclineDirect {}
impl DeclarationIntercept<BaseLeft> for CheckSurface {
  intercept<S, Site, Arm>(around invocation: DeclarationInvocation<BaseLeft, S, Site, Arm>) -> Arm::Result
    where Site |= CallSite<S>, Arm |= Intercepted<S>
  {
    let marker: Any = BaseLeft()
    if marker is not S { throw Error("bilateral caller surface lost") }
    invocation.proceed()
  }
}
impl<Target> DynamicBehavior<BaseLeft, Target> for CheckSurface {
  bind(_ target: Target, _ context: DynamicContext<BaseLeft, Target>) -> Unit {
    context.intercept(self)
  }
}
impl DeclarationIntercept<DecliningLeft> for DeclineDirect {
  intercept<S, Site, Arm>(around invocation: DeclarationInvocation<DecliningLeft, S, Site, Arm>) -> Arm::Result
    where Site |= CallSite<S>, Arm |= Intercepted<S>
  {
    unsupported()
  }
}
impl<Target> DynamicBehavior<DecliningLeft, Target> for DeclineDirect {
  bind(_ target: Target, _ context: DynamicContext<DecliningLeft, Target>) -> Unit {
    context.intercept(self)
  }
}
base class BaseLeft {
  init Self() {}
  @CheckSurface
  +(_ other: Right) -> Int { 40 }
}
class RuntimeLeft is BaseLeft {
  init Self() { super() }
}
data CheckRightSurface()
impl Attribute for CheckRightSurface {}
impl DeclarationIntercept<Right> for CheckRightSurface {
  intercept<S, Site, Arm>(around invocation: DeclarationInvocation<Right, S, Site, Arm>) -> Arm::Result
    where Site |= CallSite<S>, Arm |= Intercepted<S>
  {
    let marker: Any = Right()
    if marker is not S { throw Error("reflected caller surface lost") }
    invocation.proceed()
  }
}
impl<Target> DynamicBehavior<Right, Target> for CheckRightSurface {
  bind(_ target: Target, _ context: DynamicContext<Right, Target>) -> Unit {
    context.intercept(self)
  }
}
base class Right {
  init Self() {}
  @CheckRightSurface
  +(from other: ReflectedLeft) -> Int { 42 }
  @CheckRightSurface
  +(from other: DecliningLeft) -> Int { 43 }
}
class RuntimeRight is Right { init Self() { super() } }
class ReflectedLeft { init Self() {} }
class DecliningLeft {
  init Self() {}
  @DeclineDirect
  +(_ other: Right) -> Int { 99 }
}
fn apply(_ value: BaseLeft, _ other: Right) -> Int = value + other
fn reflected(_ value: ReflectedLeft, _ other: Right) -> Int = value + other
fn declining(_ value: DecliningLeft, _ other: Right) -> Int = value + other
export let result = apply(RuntimeLeft(), Right())
export let reflectedResult = reflected(ReflectedLeft(), RuntimeRight())
export let declinedResult = declining(DecliningLeft(), RuntimeRight())
"#,
    )
    .unwrap();
    let program =
        ProgramCompiler::compile_entry_selection(EntrySelection::Project(project.path().to_path_buf())).expect("bilateral dynamic surface fixture compiles");
    let mut vm = VM::new();
    vm.run_compiled(&program)
        .expect("bilateral dynamic mediation preserves the source caller surface");
    let module = program.modules.keys().find(|module| module.path.to_string() == "main").unwrap();
    let object = vm.module_registry.get(module).unwrap().object;
    let result = vm.interner.intern("result");
    assert_eq!(vm.heap.module(object).get(result).unwrap().as_int(), Some(40));
    let reflected = vm.interner.intern("reflectedResult");
    assert_eq!(vm.heap.module(object).get(reflected).unwrap().as_int(), Some(42));
    let declined = vm.interner.intern("declinedResult");
    assert_eq!(vm.heap.module(object).get(declined).unwrap().as_int(), Some(43));
}

#[test]
fn bilateral_dynamic_attribute_consumes_constrained_generic_witness() {
    let project = minimal_compile_project();
    fs::write(
        project.path().join("src/main.telos"),
        r#"
from universe.attribute import Attribute, DeclarationIntercept, DeclarationInvocation, DynamicBehavior, DynamicContext
from universe.callable.dispatch import CallSite, Intercepted

trait Marker {
  mark() -> Int
}
impl Marker for Int {
  mark() -> Int { self }
}
data CheckGeneric()
impl Attribute for CheckGeneric {}
impl<T> DeclarationIntercept<GenericLeft<T>> for CheckGeneric {
  intercept<S, Site, Arm>(around invocation: DeclarationInvocation<GenericLeft<T>, S, Site, Arm>) -> Arm::Result
    where Site |= CallSite<S>, Arm |= Intercepted<S>
  {
    invocation.proceed()
  }
}
impl<T, Target> DynamicBehavior<GenericLeft<T>, Target> for CheckGeneric {
  bind(_ target: Target, _ context: DynamicContext<GenericLeft<T>, Target>) -> Unit {
    context.intercept(self)
  }
}
base class GenericLeft<T> where T |= Marker {
  mut _value: T
  init Self(_ value: T) { _value = value }
  @CheckGeneric
  +(_ other: Right) -> Int { _value.mark() + 1 }
}
base class Right {
  init Self() {}
  +(from other: GenericLeft<Int>) -> Int { 99 }
}
fn apply<T>(_ left: GenericLeft<T>, _ right: Right) -> Int where T |= Marker = left + right
export let result = apply(GenericLeft<Int>(7), Right())
"#,
    )
    .unwrap();
    let program = ProgramCompiler::compile_entry_selection(EntrySelection::Project(project.path().to_path_buf()))
        .expect("constrained generic bilateral fixture compiles");
    let mut vm = VM::new();
    vm.run_compiled(&program).expect("constrained generic bilateral mediation executes");
    let module = program.modules.keys().find(|module| module.path.to_string() == "main").unwrap();
    let object = vm.module_registry.get(module).unwrap().object;
    let result = vm.interner.intern("result");
    assert_eq!(vm.heap.module(object).get(result).unwrap().as_int(), Some(8));
}

#[test]
fn runtime_attributes_require_canonical_marker_conformance() {
    let project = minimal_compile_project();
    fs::write(
        project.path().join("src/main.telos"),
        r#"
data Unmarked()
@Unmarked
class Engine {}
"#,
    )
    .unwrap();
    let error = ProgramCompiler::compile_entry_selection(EntrySelection::Project(project.path().to_path_buf()))
        .expect_err("a constructible data type needs Attribute conformance");
    assert!(error.to_string().contains("attr.conformance_required"), "{error:#?}");
}

#[test]
fn implementation_attributes_execute_chains_replacements_and_providers() {
    let project = minimal_compile_project();
    fs::write(
        project.path().join("src/main.telos"),
        r#"
from universe.attribute import Attribute, CallableTarget, DerivedGetterInvocation, DerivedInvocation, GetterImplementationBody, GetterImplementationInvocation, GetterImplementationTransform, GetterTarget, ImplementationBody, ImplementationContext, ImplementationDerive, ImplementationInvocation, ImplementationTransform, PendingCallableTarget, PendingGetterTarget, SetterImplementationInvocation, SetterImplementationTransform, SetterTarget
from universe.pack import Pack, PositionalPackView

data Repeat(_ times: Int)
data Increment(_ by: Int)
data ScaleArg(_ factor: Int)
data ClampSetter(_ max: Int)
data ConstProvider(_ value: Int)
data AddProvider(_ offset: Int)

impl Attribute for Repeat {}
impl Attribute for Increment {}
impl Attribute for ScaleArg {}
impl Attribute for ClampSetter {}
impl Attribute for ConstProvider {}
impl Attribute for AddProvider {}

impl GetterImplementationTransform<Counter, Int> for Repeat {
  invoke(_ invocation: GetterImplementationInvocation<Counter, Int>) -> Int {
    invocation.proceed() + invocation.proceed()
  }
}

impl GetterImplementationTransform<Counter, Int> for Increment {
  invoke(_ invocation: GetterImplementationInvocation<Counter, Int>) -> Int {
    invocation.proceed() + by
  }
}

impl ImplementationDerive<Counter, GetterTarget<Counter, Int>> for Repeat {
  deriveImplementation(_ target: GetterTarget<Counter, Int>, _ context: ImplementationContext<Counter, GetterTarget<Counter, Int>>) -> Unit {
    context.transformGetter(target, using: Repeat(2))
  }
}

impl ImplementationDerive<Counter, GetterTarget<Counter, Int>> for Increment {
  deriveImplementation(_ target: GetterTarget<Counter, Int>, _ context: ImplementationContext<Counter, GetterTarget<Counter, Int>>) -> Unit {
    context.transformGetter(target, using: Increment(1))
  }
}

impl ImplementationTransform<Counter, Pack<Int>, Int> for ScaleArg {
  invoke(_ invocation: ImplementationInvocation<Counter, Pack<Int>, Int>) -> Int {
    let x = match invocation.arguments.positionalView {
      PositionalPackView::Entry(head, _) => if head is Int { head } else { 0 }
      PositionalPackView::Empty => 0
    }
    let replacement: Pack<Int> = Pack(x * factor)
    invocation.proceed(with: replacement)
  }
}

impl ImplementationDerive<Counter, CallableTarget<Counter, Pack<Int>, Int>> for ScaleArg {
  deriveImplementation(_ target: CallableTarget<Counter, Pack<Int>, Int>, _ context: ImplementationContext<Counter, CallableTarget<Counter, Pack<Int>, Int>>) -> Unit {
    context.transform(target, using: ScaleArg(3))
  }
}

impl SetterImplementationTransform<Counter, Int> for ClampSetter {
  invoke(_ invocation: SetterImplementationInvocation<Counter, Int>) -> Unit {
    let v = invocation.value
    if v > max {
      invocation.proceed(with: max)
    } else {
      invocation.proceed()
    }
  }
}

impl ImplementationDerive<Counter, SetterTarget<Counter, Int>> for ClampSetter {
  deriveImplementation(_ target: SetterTarget<Counter, Int>, _ context: ImplementationContext<Counter, SetterTarget<Counter, Int>>) -> Unit {
    context.transformSetter(target, using: ClampSetter(10))
  }
}

impl GetterImplementationBody<Counter, Int> for ConstProvider {
  invoke(_ invocation: DerivedGetterInvocation<Counter, Int>) -> Int {
    invocation.receiver.base + value
  }
}

impl ImplementationDerive<Counter, PendingGetterTarget<Counter, Int>> for ConstProvider {
  deriveImplementation(_ target: PendingGetterTarget<Counter, Int>, _ context: ImplementationContext<Counter, PendingGetterTarget<Counter, Int>>) -> Unit {
    context.provideGetter(target, using: ConstProvider(7))
  }
}

impl ImplementationBody<Counter, Pack<Int>, Int> for AddProvider {
  invoke(_ invocation: DerivedInvocation<Counter, Pack<Int>, Int>) -> Int {
    let x = match invocation.arguments.positionalView {
      PositionalPackView::Entry(head, _) => if head is Int { head } else { 0 }
      PositionalPackView::Empty => 0
    }
    invocation.receiver.base + x + offset
  }
}

impl ImplementationDerive<Counter, PendingCallableTarget<Counter, Pack<Int>, Int>> for AddProvider {
  deriveImplementation(_ target: PendingCallableTarget<Counter, Pack<Int>, Int>, _ context: ImplementationContext<Counter, PendingCallableTarget<Counter, Pack<Int>, Int>>) -> Unit {
    context.provide(target, using: AddProvider(5))
  }
}

class Counter {
  mut base: Int = 4
  init Self() {}

  @Repeat(2)
  @Increment(1)
  count -> Int = base

  @ScaleArg(3)
  compute(_ x: Int) -> Int = base + x

  @ClampSetter(10)
  total = (_ v: Int) -> Unit { base = v }

  @ConstProvider(7)
  derivedGetter -> Int

  @AddProvider(5)
  derivedMethod(_ x: Int) -> Int
}

let c = Counter()
export let getterResult = c.count
export let methodResult = c.compute(2)
c.total = 99
export let setterResult = c.base
export let providedGetterResult = c.derivedGetter
export let providedMethodResult = c.derivedMethod(3)
"#,
    )
    .unwrap();
    let program =
        ProgramCompiler::compile_entry_selection(EntrySelection::Project(project.path().to_path_buf())).expect("implementation and provider chains compile");
    let mut vm = VM::new();
    vm.run_compiled(&program).expect("implementation and provider chains execute");
    let module = program.modules.keys().find(|module| module.path.to_string() == "main").unwrap();
    let object = vm.module_registry.get(module).unwrap().object;
    let mut get = |name: &str| {
        let sym = vm.interner.intern(name);
        vm.heap.module(object).get(sym).unwrap().as_int()
    };
    assert_eq!(get("getterResult"), Some(10));
    assert_eq!(get("methodResult"), Some(10));
    assert_eq!(get("setterResult"), Some(10));
    assert_eq!(get("providedGetterResult"), Some(17));
    assert_eq!(get("providedMethodResult"), Some(18));
}

#[test]
fn implementation_attributes_preserve_generic_host_and_method_environments() {
    let project = minimal_compile_project();
    fs::write(
        project.path().join("src/main.telos"),
        r#"
from universe.attribute import Attribute, CallableTarget, GetterImplementationInvocation, GetterImplementationTransform, GetterTarget, ImplementationContext, ImplementationDerive, ImplementationInvocation, ImplementationTransform
from universe.pack import Pack

data WrapGetter()
data WrapMethod()
impl Attribute for WrapGetter {}
impl Attribute for WrapMethod {}

impl<T> GetterImplementationTransform<Box<T>, T> for WrapGetter {
  invoke(_ invocation: GetterImplementationInvocation<Box<T>, T>) -> T {
    invocation.proceed()
  }
}

impl<T> ImplementationDerive<Box<T>, GetterTarget<Box<T>, T>> for WrapGetter {
  deriveImplementation(_ target: GetterTarget<Box<T>, T>, _ context: ImplementationContext<Box<T>, GetterTarget<Box<T>, T>>) -> Unit {
    context.transformGetter(target, using: WrapGetter())
  }
}

impl<R, A, Out> ImplementationTransform<R, A, Out> for WrapMethod {
  invoke(_ invocation: ImplementationInvocation<R, A, Out>) -> Out {
    invocation.proceed()
  }
}

impl<R, A, Out> ImplementationDerive<R, CallableTarget<R, A, Out>> for WrapMethod {
  deriveImplementation(_ target: CallableTarget<R, A, Out>, _ context: ImplementationContext<R, CallableTarget<R, A, Out>>) -> Unit {
    context.transform(target, using: WrapMethod())
  }
}

class Box<T> {
  _item: T
  init Self(_ value: T) { _item = value }

  @WrapGetter
  value -> T = _item

  @WrapMethod
  pair<U>(_ other: U) -> (T, U) = (_item, other)
}

let b = Box<Int>(21)
export let got = b.value
let (pairedFirst, _) = b.pair<String>("ok")
export pairedFirst
"#,
    )
    .unwrap();
    let program =
        ProgramCompiler::compile_entry_selection(EntrySelection::Project(project.path().to_path_buf())).expect("generic implementation attributes compile");
    let mut vm = VM::new();
    vm.run_compiled(&program).expect("generic implementation attributes execute");
    let module = program.modules.keys().find(|module| module.path.to_string() == "main").unwrap();
    let object = vm.module_registry.get(module).unwrap().object;
    let mut get = |name: &str| {
        let sym = vm.interner.intern(name);
        vm.heap.module(object).get(sym).unwrap().as_int()
    };
    assert_eq!(get("got"), Some(21));
    assert_eq!(get("pairedFirst"), Some(21));
}

#[test]
fn class_wide_attribute_mediates_inherited_members_without_affecting_base_or_sibling() {
    let project = minimal_compile_project();
    fs::write(
        project.path().join("src/main.telos"),
        r#"
from universe.attribute import Attribute, ClassTarget, DeclarationIntercept, DeclarationInvocation, DynamicClassBehavior, DynamicClassContext
from universe.callable.dispatch import CallSite, Intercepted

data RepeatInherited()
impl Attribute for RepeatInherited {}
impl DeclarationIntercept<Child> for RepeatInherited {
  intercept<S, Site, Arm>(around invocation: DeclarationInvocation<Child, S, Site, Arm>) -> Arm::Result
    where Site |= CallSite<S>, Arm |= Intercepted<S>
  {
    invocation.proceed()
    invocation.proceed()
  }
}
impl DynamicClassBehavior<Child> for RepeatInherited {
  bindClass(_ target: ClassTarget<Child>, _ context: DynamicClassContext<Child>) -> Unit {
    context.interceptAll(self)
  }
}

base class Base {
  mut _value: Int = 0
  init Self() {}
  bump() -> Int {
    _value = _value + 1
    _value
  }

  add(_ amount: Int) -> Int {
    _value = _value + amount
    _value
  }

  add(_ value: Any) -> Int {
    _value = _value + 10
    _value
  }

  addMany(_ head: Int, *tail: Int) -> Int {
    if tail.size != 2 { throw Error("inherited rest payload changed") }
    _value = _value + head
    _value
  }
}

@RepeatInherited
class Child is Base {
  init Self() { super() }
}

class Sibling is Base {
  init Self() { super() }
}

export let base = Base().bump()
export let child = Child().bump()
export let sibling = Sibling().bump()
export let baseInt = Base().add(3)
export let childInt = Child().add(3)
export let childFallback = Child().add("fallback")
export let siblingFallback = Sibling().add("fallback")
export let childRest = Child().addMany(1, 2, 3)
export let siblingRest = Sibling().addMany(1, 2, 3)
"#,
    )
    .unwrap();
    let program =
        ProgramCompiler::compile_entry_selection(EntrySelection::Project(project.path().to_path_buf())).expect("class-wide inherited publication compiles");
    let mut vm = VM::new();
    vm.run_compiled(&program).expect("class-wide inherited publication executes");
    let module = program.modules.keys().find(|module| module.path.to_string() == "main").unwrap();
    let object = vm.module_registry.get(module).unwrap().object;
    for (name, expected) in [
        ("base", 1),
        ("child", 2),
        ("sibling", 1),
        ("baseInt", 3),
        ("childInt", 6),
        ("childFallback", 20),
        ("siblingFallback", 10),
        ("childRest", 2),
        ("siblingRest", 1),
    ] {
        let symbol = vm.interner.intern(name);
        assert_eq!(vm.heap.module(object).get(symbol).unwrap().as_int(), Some(expected), "{name}");
    }
}

#[test]
fn class_wide_attribute_mediates_effective_override_exactly_once() {
    let project = minimal_compile_project();
    fs::write(
        project.path().join("src/main.telos"),
        r#"
from universe.attribute import Attribute, ClassTarget, DeclarationIntercept, DeclarationInvocation, DynamicClassBehavior, DynamicClassContext
from universe.callable.dispatch import CallSite, Intercepted

data RepeatEffective()
impl Attribute for RepeatEffective {}

impl DeclarationIntercept<Child> for RepeatEffective {
  intercept<S, Site, Arm>(around invocation: DeclarationInvocation<Child, S, Site, Arm>) -> Arm::Result
    where Site |= CallSite<S>, Arm |= Intercepted<S>
  {
    invocation.proceed()
    invocation.proceed()
  }
}

impl DynamicClassBehavior<Child> for RepeatEffective {
  bindClass(_ target: ClassTarget<Child>, _ context: DynamicClassContext<Child>) -> Unit {
    context.interceptAll(self)
  }
}

base class Base {
  mut _value: Int = 0
  init Self() {}

  tick() -> Int {
    _value = _value + 100
    _value
  }
}

@RepeatEffective
class Child is Base {
  init Self() { super() }

  tick() -> Int {
    _value = _value + 1
    _value
  }
}

export let base = Base().tick()
export let child = Child().tick()
"#,
    )
    .unwrap();

    let program =
        ProgramCompiler::compile_entry_selection(EntrySelection::Project(project.path().to_path_buf())).expect("class-wide effective override compiles");
    let mut vm = VM::new();
    vm.run_compiled(&program).expect("class-wide effective override executes");
    let module = program.modules.keys().find(|module| module.path.to_string() == "main").unwrap();
    let object = vm.module_registry.get(module).unwrap().object;
    let base = vm.interner.intern("base");
    let child = vm.interner.intern("child");
    assert_eq!(vm.heap.module(object).get(base).unwrap().as_int(), Some(100));
    assert_eq!(
        vm.heap.module(object).get(child).unwrap().as_int(),
        Some(2),
        "the effective Child override must be mediated once; the inherited Base body must not enter the frozen closure"
    );
}

#[test]
fn class_wide_inherited_forward_preserves_reordered_generic_evidence() {
    let project = minimal_compile_project();
    fs::write(
        project.path().join("src/main.telos"),
        r#"
from universe.attribute import Attribute, ClassTarget, DeclarationIntercept, DeclarationInvocation, DynamicClassBehavior, DynamicClassContext
from universe.callable.dispatch import CallSite, Intercepted

trait First { first -> Int }
trait Second { second -> Int }

impl First + Second for Int {
  first -> Int = self + 2
  second -> Int = self + 7
}

data RedirectInherited()
impl Attribute for RedirectInherited {}

impl DeclarationIntercept<Child> for RedirectInherited {
  intercept<S, Site, Arm>(around invocation: DeclarationInvocation<Child, S, Site, Arm>) -> Arm::Result
    where Site |= CallSite<S>, Arm |= Intercepted<S>
  {
    let call: Dynamic = invocation
    call.forward(to: Destination())
  }
}

impl DynamicClassBehavior<Child> for RedirectInherited {
  bindClass(_ target: ClassTarget<Child>, _ context: DynamicClassContext<Child>) -> Unit {
    context.interceptAll(self)
  }
}

base class Base {
  compute<T>(_ value: T) -> Int where T |= First, T |= Second {
    value.first + value.second
  }
}

@RedirectInherited
class Child is Base {
  init Self() {}
}

class Destination is Base {
  init Self() {}

  compute<U>(_ value: U) -> Int where U |= Second, U |= First {
    value.first * 10 + value.second
  }
}

fn throughBase<T>(_ receiver: Base, _ value: T) -> Int
  where T |= First, T |= Second
  = receiver.compute<T>(value)

export let result = throughBase<Int>(Child(), 5)
"#,
    )
    .unwrap();

    let program = ProgramCompiler::compile_entry_selection(EntrySelection::Project(project.path().to_path_buf()))
        .expect("class-wide inherited constrained forward compiles");
    let mut vm = VM::new();
    vm.run_compiled(&program).expect("class-wide inherited constrained forward executes");
    let module = program.modules.keys().find(|module| module.path.to_string() == "main").unwrap();
    let object = vm.module_registry.get(module).unwrap().object;
    let result = vm.interner.intern("result");
    assert_eq!(vm.heap.module(object).get(result).unwrap().as_int(), Some(82));
}

#[test]
fn dynamic_attribute_mediates_stateless_class_method() {
    let project = minimal_compile_project();
    fs::write(
        project.path().join("src/main.telos"),
        r#"
from universe.attribute import Attribute, DeclarationIntercept, DeclarationInvocation, DynamicBehavior, DynamicContext
from universe.callable.dispatch import CallSite, Intercepted

data ObserveClass()
impl Attribute for ObserveClass {}
impl DeclarationIntercept<Counter> for ObserveClass {
  intercept<S, Site, Arm>(around invocation: DeclarationInvocation<Counter, S, Site, Arm>) -> Arm::Result
    where Site |= CallSite<S>, Arm |= Intercepted<S>
  {
    invocation.proceed()
    invocation.proceed()
  }
}
impl<Target> DynamicBehavior<Counter, Target> for ObserveClass {
  bind(_ target: Target, _ context: DynamicContext<Counter, Target>) -> Unit {
    context.intercept(self)
  }
}
class Counter {
  mut Self._calls: Int = 0
  @ObserveClass
  Self.answer() -> Int {
    _calls = _calls + 1
    _calls
  }
  Self.calls() -> Int = _calls
}
export let result = Counter.answer()
export let calls = Counter.calls()
"#,
    )
    .unwrap();
    let program =
        ProgramCompiler::compile_entry_selection(EntrySelection::Project(project.path().to_path_buf())).expect("class-side dynamic attribute compiles");
    let mut vm = VM::new();
    vm.run_compiled(&program).expect("class-side dynamic attribute executes");
    let module = program.modules.keys().find(|module| module.path.to_string() == "main").unwrap();
    let object = vm.module_registry.get(module).unwrap().object;
    let result = vm.interner.intern("result");
    assert_eq!(vm.heap.module(object).get(result).unwrap().as_int(), Some(2));
    let calls = vm.interner.intern("calls");
    assert_eq!(vm.heap.module(object).get(calls).unwrap().as_int(), Some(2));
}

#[test]
fn implementation_attribute_transforms_stateless_class_getter() {
    let project = minimal_compile_project();
    fs::write(
        project.path().join("src/main.telos"),
        r#"
from universe.attribute import Attribute, GetterImplementationInvocation, GetterImplementationTransform, GetterTarget, ImplementationContext, ImplementationDerive

data AddBonus(_ amount: Int)
impl Attribute for AddBonus {}
impl GetterImplementationTransform<Counter, Int> for AddBonus {
  invoke(_ invocation: GetterImplementationInvocation<Counter, Int>) -> Int {
    invocation.proceed() + amount
  }
}
impl ImplementationDerive<Counter, GetterTarget<Counter, Int>> for AddBonus {
  deriveImplementation(_ target: GetterTarget<Counter, Int>, _ context: ImplementationContext<Counter, GetterTarget<Counter, Int>>) -> Unit {
    context.transformGetter(target, using: self)
  }
}
class Counter {
  @AddBonus(5)
  Self.answer -> Int = 37
}
export let result = Counter.answer
"#,
    )
    .unwrap();
    let program =
        ProgramCompiler::compile_entry_selection(EntrySelection::Project(project.path().to_path_buf())).expect("class-side getter transform compiles");
    let mut vm = VM::new();
    vm.run_compiled(&program).expect("class-side getter transform executes");
    let module = program.modules.keys().find(|module| module.path.to_string() == "main").unwrap();
    let object = vm.module_registry.get(module).unwrap().object;
    let result = vm.interner.intern("result");
    assert_eq!(vm.heap.module(object).get(result).unwrap().as_int(), Some(42));
}

#[test]
fn class_side_attribute_rejects_hidden_instance_state_before_execution() {
    let project = minimal_compile_project();
    fs::write(
        project.path().join("src/main.telos"),
        r#"
from universe.attribute import Attribute, DeclarationIntercept, DeclarationInvocation, DynamicBehavior, DynamicContext, DynamicLayoutSlot, LayoutContext, LayoutDerive
from universe.callable.dispatch import CallSite, Intercepted

data ClassState()
data CountCalls(_ slot: DynamicLayoutSlot<Counter, Int>)
impl Attribute for ClassState {}
impl DeclarationIntercept<Counter> for CountCalls {
  intercept<S, Site, Arm>(around invocation: DeclarationInvocation<Counter, S, Site, Arm>) -> Arm::Result
    where Site |= CallSite<S>, Arm |= Intercepted<S>
  {
    invocation.layoutGetOrInit(slot, || { 0 })
    invocation.proceed()
  }
}
impl<Target> LayoutDerive<Counter, Target> for ClassState {
  deriveLayout(_ target: Target, _ context: LayoutContext<Counter, Target>) -> Unit {
    let slot = context.reserve<Int>(#calls)
  }
}
impl<Target> DynamicBehavior<Counter, Target> for ClassState {
  bind(_ target: Target, _ context: DynamicContext<Counter, Target>) -> Unit {
    let slot = context.layout<Int>(#calls)
    context.intercept(CountCalls(slot))
  }
}
class Counter {
  @ClassState
  Self.answer() -> Int = 42
}
export let result = Counter.answer()
"#,
    )
    .unwrap();
    let program =
        ProgramCompiler::compile_entry_selection(EntrySelection::Project(project.path().to_path_buf())).expect("program analysis reaches module compilation");
    let error = VM::new()
        .run_compiled(&program)
        .expect_err("module compilation must reject class-side hidden instance state");
    let diagnostic = format!("{error:?}");
    assert!(diagnostic.contains("cannot reserve hidden instance state"), "unexpected error: {diagnostic}");
}

#[test]
fn dynamic_rest_repeated_proceed_accepts_observed_arguments() {
    let project = minimal_compile_project();
    fs::write(
        project.path().join("src/main.telos"),
        r#"
from universe.attribute import Attribute, DeclarationIntercept, DeclarationInvocation, DynamicBehavior, DynamicContext
from universe.callable.dispatch import CallSite, Intercepted

const data RepeatObserved()
impl Attribute for RepeatObserved {}
impl DeclarationIntercept<Counter> for RepeatObserved {
  intercept<S, Site, Arm>(around invocation: DeclarationInvocation<Counter, S, Site, Arm>) -> Arm::Result
    where Site |= CallSite<S>, Arm |= Intercepted<S>
  {
    let observed = invocation.arguments
    invocation.proceed(with: observed)
    invocation.proceed(with: observed)
  }
}
impl<Target> DynamicBehavior<Counter, Target> for RepeatObserved {
  bind(_ target: Target, _ context: DynamicContext<Counter, Target>) -> Unit {
    context.intercept(self)
  }
}
class Counter {
  mut _calls: Int
  init Self() { _calls = 0 }
  @RepeatObserved
  count(*values: Int) -> Number {
    _calls = _calls + 1
    _calls * 10 + values.size
  }
  calls -> Int = _calls
}
let counter = Counter()
export let result = counter.count(1, 2)
export let empty = counter.count()
export let calls = counter.calls
"#,
    )
    .unwrap();
    let program = ProgramCompiler::compile_entry_selection(EntrySelection::Project(project.path().to_path_buf())).expect("dynamic rest attribute compiles");
    let mut vm = VM::new();
    vm.run_compiled(&program).expect("dynamic rest attribute executes");
    let module = program.modules.keys().find(|module| module.path.to_string() == "main").unwrap();
    let object = vm.module_registry.get(module).unwrap().object;
    let result = vm.interner.intern("result");
    assert_eq!(vm.heap.module(object).get(result).unwrap().as_int(), Some(22));
    let empty = vm.interner.intern("empty");
    assert_eq!(vm.heap.module(object).get(empty).unwrap().as_int(), Some(40));
    let calls = vm.interner.intern("calls");
    assert_eq!(vm.heap.module(object).get(calls).unwrap().as_int(), Some(4));
}

#[test]
fn dynamic_attribute_mediates_positional_rest_with_empty_remainder() {
    let project = minimal_compile_project();
    fs::write(
        project.path().join("src/main.telos"),
        r#"
from universe.attribute import Attribute, DeclarationIntercept, DeclarationInvocation, DynamicBehavior, DynamicContext
from universe.callable.dispatch import CallSite, Intercepted

const data RepeatRest()
impl Attribute for RepeatRest {}
impl DeclarationIntercept<Summer> for RepeatRest {
  intercept<S, Site, Arm>(around invocation: DeclarationInvocation<Summer, S, Site, Arm>) -> Arm::Result
    where Site |= CallSite<S>, Arm |= Intercepted<S>
  {
    invocation.proceed()
    invocation.proceed()
  }
}
impl<Target> DynamicBehavior<Summer, Target> for RepeatRest {
  bind(_ target: Target, _ context: DynamicContext<Summer, Target>) -> Unit {
    context.intercept(self)
  }
}
class Summer {
  init Self() {}
  @RepeatRest
  size(*values: Int) -> Int = values.size
}
export let empty = Summer().size()
export let filled = Summer().size(1, 2)
"#,
    )
    .unwrap();
    let program = ProgramCompiler::compile_entry_selection(EntrySelection::Project(project.path().to_path_buf())).expect("dynamic rest attribute compiles");
    let mut vm = VM::new();
    vm.run_compiled(&program).expect("dynamic rest attribute executes");
    let module = program.modules.keys().find(|module| module.path.to_string() == "main").unwrap();
    let object = vm.module_registry.get(module).unwrap().object;
    let empty = vm.interner.intern("empty");
    let filled = vm.interner.intern("filled");
    assert_eq!(vm.heap.module(object).get(empty).unwrap().as_int(), Some(0));
    assert_eq!(vm.heap.module(object).get(filled).unwrap().as_int(), Some(2));
}

#[test]
fn dynamic_rest_repeated_proceed_preserves_labeled_open_pack() {
    let project = minimal_compile_project();
    fs::write(
        project.path().join("src/main.telos"),
        r#"
from universe.attribute import Attribute, DeclarationIntercept, DeclarationInvocation, DynamicBehavior, DynamicContext
from universe.callable.dispatch import CallSite, Intercepted
from universe.pack import LabeledPack

const data RepeatLabeled()
impl Attribute for RepeatLabeled {}
impl DeclarationIntercept<Labeler> for RepeatLabeled {
  intercept<S, Site, Arm>(around invocation: DeclarationInvocation<Labeler, S, Site, Arm>) -> Arm::Result
    where Site |= CallSite<S>, Arm |= Intercepted<S>
  {
    let observed = invocation.arguments
    let replacement: LabeledPack<Int> = Pack(left: 9)
    let replaced: Any = invocation.proceed(with: replacement)
    if replaced != 11 { throw Error("replacement did not reach the body as a one-entry Pack") }
    invocation.proceed(with: observed)
    invocation.proceed()
  }
}
impl<Target> DynamicBehavior<Labeler, Target> for RepeatLabeled {
  bind(_ target: Target, _ context: DynamicContext<Labeler, Target>) -> Unit {
    context.intercept(self)
  }
}
class Labeler {
  mut _calls: Int
  init Self() { _calls = 0 }
  @RepeatLabeled
  collect(**values: Int) -> Number {
    _calls = _calls + 1
    _calls * 10 + values.size
  }
}
export let result = Labeler().collect(right: 2, left: 1)
"#,
    )
    .unwrap();
    let program =
        ProgramCompiler::compile_entry_selection(EntrySelection::Project(project.path().to_path_buf())).expect("dynamic labeled rest attribute compiles");
    let mut vm = VM::new();
    vm.run_compiled(&program).expect("dynamic labeled rest attribute executes");
    let module = program.modules.keys().find(|module| module.path.to_string() == "main").unwrap();
    let object = vm.module_registry.get(module).unwrap().object;
    let result = vm.interner.intern("result");
    assert_eq!(vm.heap.module(object).get(result).unwrap().as_int(), Some(32));
}

#[test]
fn dynamic_generic_rest_grounds_receiver_specialized_argument_pack() {
    let project = minimal_compile_project();
    fs::write(
        project.path().join("src/main.telos"),
        r#"
from universe.attribute import Attribute, DeclarationIntercept, DeclarationInvocation, DynamicBehavior, DynamicContext
from universe.callable.dispatch import CallSite, Intercepted
from universe.pack import Pack, PositionalPack

const data RepeatGenericRest()
impl Attribute for RepeatGenericRest {}

impl<T> DeclarationIntercept<Bucket<T>> for RepeatGenericRest {
  intercept<S, Site, Arm>(around invocation: DeclarationInvocation<Bucket<T>, S, Site, Arm>) -> Arm::Result
    where Site |= CallSite<S>, Arm |= Intercepted<S>
  {
    let replacement: PositionalPack<T> = Pack()
    let first: Any = invocation.proceed(with: replacement)
    if first != 0 { throw Error("generic rest replacement did not preserve the specialized Pack contract") }
    invocation.proceed()
  }
}

impl<T, Target> DynamicBehavior<Bucket<T>, Target> for RepeatGenericRest {
  bind(_ target: Target, _ context: DynamicContext<Bucket<T>, Target>) -> Unit {
    context.intercept(self)
  }
}

class Bucket<T> {
  init Self() {}

  @RepeatGenericRest
  count(*values: T) -> Int = values.size
}

export let intResult = Bucket<Int>().count(1, 2, 3)
export let stringResult = Bucket<String>().count("a", "b")
"#,
    )
    .unwrap();

    let program =
        ProgramCompiler::compile_entry_selection(EntrySelection::Project(project.path().to_path_buf())).expect("generic dynamic rest attribute compiles");
    let mut vm = VM::new();
    vm.run_compiled(&program).expect("generic dynamic rest attribute executes");
    let module = program.modules.keys().find(|module| module.path.to_string() == "main").unwrap();
    let object = vm.module_registry.get(module).unwrap().object;
    let int_result = vm.interner.intern("intResult");
    let string_result = vm.interner.intern("stringResult");
    assert_eq!(vm.heap.module(object).get(int_result).unwrap().as_int(), Some(3));
    assert_eq!(vm.heap.module(object).get(string_result).unwrap().as_int(), Some(2));
}

#[test]
fn implementation_attributes_support_rest_lane_methods_and_replacements() {
    let project = minimal_compile_project();
    fs::write(
        project.path().join("src/main.telos"),
        r#"
from universe.attribute import Attribute, CallableTarget, ImplementationContext, ImplementationDerive, ImplementationInvocation, ImplementationTransform
from universe.pack import Pack, PositionalPack

data DoubleFirst()
impl Attribute for DoubleFirst {}

impl<R, A, Out> ImplementationTransform<R, A, Out> for DoubleFirst {
  invoke(_ invocation: ImplementationInvocation<R, A, Out>) -> Out {
    invocation.proceed()
  }
}

impl<R, A, Out> ImplementationDerive<R, CallableTarget<R, A, Out>> for DoubleFirst {
  deriveImplementation(_ target: CallableTarget<R, A, Out>, _ context: ImplementationContext<R, CallableTarget<R, A, Out>>) -> Unit {
    context.transform(target, using: DoubleFirst())
  }
}

data ReplaceRest()
impl Attribute for ReplaceRest {}

impl ImplementationTransform<Summer, PositionalPack<Int>, Int> for ReplaceRest {
  invoke(_ invocation: ImplementationInvocation<Summer, PositionalPack<Int>, Int>) -> Int {
    let replacement: PositionalPack<Int> = Pack(20, 7, 8)
    invocation.proceed(with: replacement)
  }
}

impl ImplementationDerive<Summer, CallableTarget<Summer, PositionalPack<Int>, Int>> for ReplaceRest {
  deriveImplementation(_ target: CallableTarget<Summer, PositionalPack<Int>, Int>, _ context: ImplementationContext<Summer, CallableTarget<Summer, PositionalPack<Int>, Int>>) -> Unit {
    context.transform(target, using: ReplaceRest())
  }
}

class Summer {
  init Self() {}

  @DoubleFirst
  sum(_ head: Int, *tail: Int, bias: Int) -> Number = head + bias + tail.size

  @ReplaceRest
  replaced(*values: Int) -> Int = values.size
}

let s = Summer()
export let direct = s.sum(10, 5, bias: 2)
export let replaced = s.replaced(1)
"#,
    )
    .unwrap();
    let program =
        ProgramCompiler::compile_entry_selection(EntrySelection::Project(project.path().to_path_buf())).expect("rest-lane implementation attributes compile");
    let mut vm = VM::new();
    vm.run_compiled(&program).expect("rest-lane implementation attributes execute");
    let module = program.modules.keys().find(|module| module.path.to_string() == "main").unwrap();
    let object = vm.module_registry.get(module).unwrap().object;
    let sym = vm.interner.intern("direct");
    assert_eq!(vm.heap.module(object).get(sym).unwrap().as_int(), Some(13));
    let replaced_sym = vm.interner.intern("replaced");
    assert_eq!(vm.heap.module(object).get(replaced_sym).unwrap().as_int(), Some(3));
}

#[test]
fn layout_slot_capabilities_support_lazy_memoization_inheritance_and_generics() {
    let project = minimal_compile_project();
    fs::write(
        project.path().join("src/main.telos"),
        r#"
from universe.attribute import Attribute, DerivedGetterInvocation, GetterImplementationBody, GetterImplementationTransform, GetterImplementationInvocation, GetterTarget, ImplementationContext, ImplementationDerive, LayoutContext, LayoutDerive, LayoutSlot, PendingGetterTarget

data Lazy()
impl Attribute for Lazy {}

data LazyWrapper<R, T>(_ slot: LayoutSlot<R, T>)

impl<R, T> LayoutDerive<R, GetterTarget<R, T>> for Lazy {
  deriveLayout(_ target: GetterTarget<R, T>, _ context: LayoutContext<R, GetterTarget<R, T>>) -> Unit {
    let slot: LayoutSlot<R, T> = context.reserve(#cached)
  }
}

impl<R, T> GetterImplementationTransform<R, T> for LazyWrapper<R, T> {
  invoke(_ invocation: GetterImplementationInvocation<R, T>) -> T {
    slot.getOrInit(invocation.receiver, || { invocation.proceed() })
  }
}

impl<R, T> ImplementationDerive<R, GetterTarget<R, T>> for Lazy {
  deriveImplementation(_ target: GetterTarget<R, T>, _ context: ImplementationContext<R, GetterTarget<R, T>>) -> Unit {
    let slot: LayoutSlot<R, T> = context.layout(#cached)
    context.transformGetter(target, using: LazyWrapper(slot))
  }
}

base class Node {
  mut ticks: Int = 0
  init Self() {}

  @Lazy
  expensive -> Int {
    ticks = ticks + 1
    ticks * 10
  }
}

class ChildNode is Node {
  mut bonus: Int = 5
  init Self() {
    super()
  }

  @Lazy
  childValue -> Int {
    ticks = ticks + 1
    bonus + ticks
  }
}

class Holder<T> {
  _item: T
  mut calls: Int = 0
  init Self(_ value: T) {
    _item = value
  }

  @Lazy
  cachedItem -> T {
    calls = calls + 1
    _item
  }
}

let n = Node()
export let first = n.expensive
export let second = n.expensive
export let nodeTicks = n.ticks

let c = ChildNode()
export let childFirst = c.expensive
export let childSecond = c.expensive
export let childOwn1 = c.childValue
export let childOwn2 = c.childValue
export let childTicks = c.ticks

let hi = Holder<Int>(42)
export let heldInt1 = hi.cachedItem
export let heldInt2 = hi.cachedItem
export let heldIntCalls = hi.calls

let hs = Holder<String>("ok")
export let heldStr1 = hs.cachedItem
export let heldStr2 = hs.cachedItem
export let heldStrCalls = hs.calls
"#,
    )
    .unwrap();
    let program = ProgramCompiler::compile_entry_selection(EntrySelection::Project(project.path().to_path_buf())).expect("layout slot lazy attribute compiles");
    let mut vm = VM::new();
    vm.run_compiled(&program).expect("layout slot lazy attribute executes");
    let module = program.modules.keys().find(|module| module.path.to_string() == "main").unwrap();
    let object = vm.module_registry.get(module).unwrap().object;
    let mut get_int = |name: &str| {
        let sym = vm.interner.intern(name);
        vm.heap.module(object).get(sym).unwrap().as_int()
    };
    assert_eq!(get_int("first"), Some(10));
    assert_eq!(get_int("second"), Some(10));
    assert_eq!(get_int("nodeTicks"), Some(1));
    assert_eq!(get_int("childFirst"), Some(10));
    assert_eq!(get_int("childSecond"), Some(10));
    assert_eq!(get_int("childOwn1"), Some(7));
    assert_eq!(get_int("childOwn2"), Some(7));
    assert_eq!(get_int("childTicks"), Some(2));
    assert_eq!(get_int("heldInt1"), Some(42));
    assert_eq!(get_int("heldInt2"), Some(42));
    assert_eq!(get_int("heldIntCalls"), Some(1));
    assert_eq!(get_int("heldStrCalls"), Some(1));
}

#[test]
fn project_hierarchy_preserves_class_relationships_and_root_bindings() {
    let mut vm = VM::new();
    let fixture_dir = fixture_path("project_hierarchy");
    let selection = EntrySelection::Project(fixture_dir);
    let program = ProgramCompiler::compile_entry_selection(selection).expect("project_hierarchy compiles");

    vm.run_compiled(&program).expect("project_hierarchy runs");

    // MODEL-01: Verify Project < Object, Package < Module class relationship in kernel tower
    let project_class = vm.universe.classes.project_class;
    let package_class = vm.universe.classes.package_class;
    let module_class = vm.universe.classes.module_class;
    let object_class = vm.universe.classes.object_class;

    assert_eq!(vm.heap.class(project_class).superclass, Some(object_class));
    assert_eq!(vm.heap.class(package_class).superclass, Some(module_class));

    // MODEL-02: Project root .telos has __module__, __package__, __project__ all referring to the Project object
    let root_id = program.modules.keys().find(|id| id.path.is_root()).expect("root project module present");
    let root_obj = vm.module_registry.get(root_id).unwrap().object;

    // Check structural fields on ModuleObject
    assert_eq!(vm.heap.module(root_obj).package, Some(root_obj));
    assert_eq!(vm.heap.module(root_obj).root_package, Some(root_obj));

    // Check globals __module__, __package__, __project__
    let mod_sym = vm.interner.intern("__module__");
    let pkg_sym = vm.interner.intern("__package__");
    let proj_sym = vm.interner.intern("__project__");
    let mod_val = vm.heap.module(root_obj).get(mod_sym).unwrap();
    let pkg_val = vm.heap.module(root_obj).get(pkg_sym).unwrap();
    let proj_val = vm.heap.module(root_obj).get(proj_sym).unwrap();

    assert_eq!(mod_val, Value::obj(root_obj));
    assert_eq!(pkg_val, Value::obj(root_obj).wrap_some().unwrap());
    assert!(proj_val.is_some());
    let proj_obj = proj_val.gc_obj_ref().unwrap();
    assert_eq!(vm.heap.project(proj_obj).root_package, root_obj);

    // NAME-02: Check that module-b.telos in package-a maps to logical geometry_toolkit.package_a.module_b
    let b_mod_entry = program
        .modules
        .keys()
        .find(|id| id.path.to_string().contains("module_b"))
        .expect("module_b present");
    assert_eq!(b_mod_entry.path.to_string(), "package_a.module_b");
}

#[test]
fn standalone_package_has_no_project_binding() {
    let mut vm = VM::new();
    let fixture_dir = fixture_path("standalone_package");
    let selection = EntrySelection::Package(fixture_dir);
    eprintln!("STEP 1: compiling");
    let program = ProgramCompiler::compile_entry_selection(selection).expect("standalone package compiles");
    eprintln!("STEP 2: running");
    vm.run_compiled(&program).expect("standalone package runs");
    eprintln!("STEP 3: done");

    // Root package of standalone package has __project__ == None
    let root_mod = program.modules.keys().find(|id| id.path.is_root()).unwrap();
    let root_obj = vm.module_registry.get(root_mod).unwrap().object;

    let proj_sym = vm.interner.intern("__project__");
    let proj_val = vm.heap.module(root_obj).get(proj_sym).unwrap();
    assert_eq!(proj_val, Value::none());
    assert_eq!(vm.heap.module(root_obj).root_package, None);
}

#[test]
fn standalone_module_has_no_package_or_project_binding() {
    let mut vm = VM::new();
    let solo_file = fixture_path("standalone_module/solo.telos");
    let selection = EntrySelection::Module(solo_file);
    let program = ProgramCompiler::compile_entry_selection(selection).expect("standalone module compiles");

    vm.run_compiled(&program).expect("standalone module runs");

    let solo_obj = vm.module_registry.get(&program.entry).unwrap().object;

    let pkg_sym = vm.interner.intern("__package__");
    let proj_sym = vm.interner.intern("__project__");

    assert_eq!(vm.heap.module(solo_obj).get(pkg_sym).unwrap(), Value::none());
    assert_eq!(vm.heap.module(solo_obj).get(proj_sym).unwrap(), Value::none());
    assert_eq!(vm.heap.module(solo_obj).package, None);
    assert_eq!(vm.heap.module(solo_obj).root_package, None);
}

#[test]
fn builtin_client_resolves_prelude_and_standard_library() {
    let mut vm = VM::new();
    let fixture_dir = fixture_path("builtin_client");
    let selection = EntrySelection::Project(fixture_dir);
    let program = ProgramCompiler::compile_entry_selection(selection).expect("builtin client compiles");

    let res = vm.run_compiled(&program);
    assert!(res.is_ok(), "builtin client runs: {:?}", res.err());
}

#[test]
fn universe_package_intrinsics_match_provider_neutral_package_rules() {
    let vm = VM::new();
    let root = vm.module_registry.get(&ModuleId::universe_root()).expect("Universe root materialized").object;
    let collections = ModuleId::universe(ModulePath::from_components(vec![
        telos_modules::ModuleComponent::from_identifier("collection").unwrap(),
    ]));
    let collections = vm.module_registry.get(&collections).expect("collections package materialized").object;
    let list = ModuleId::universe(ModulePath::from_components(vec![
        telos_modules::ModuleComponent::from_identifier("collection").unwrap(),
        telos_modules::ModuleComponent::from_identifier("list").unwrap(),
    ]));
    let list = vm.module_registry.get(&list).expect("collections.list module materialized").object;

    assert_eq!(vm.heap.module(root).package, Some(root));
    assert_eq!(vm.heap.module(collections).package, Some(collections));
    assert_eq!(vm.heap.module(list).package, Some(collections));
}

#[test]
fn slice_and_buffer_are_canonical_collection_classes() {
    let mut vm = VM::new();
    let classes = vm.universe.classes;
    let object_class = classes.object_class;

    let collections_id = ModuleId::universe(ModulePath::from_components(vec![
        telos_modules::ModuleComponent::from_identifier("collection").unwrap(),
    ]));
    let collections = vm.module_registry.get(&collections_id).expect("collections package materialized").object;

    for (key, class, name, module_name) in [
        (UniverseKey::Slice, classes.slice_class, "Slice", "slice"),
        (UniverseKey::Buffer, classes.buffer_class, "Buffer", "buffer"),
    ] {
        assert_eq!(classes.resolve(key), class, "{name} uses the canonical runtime class row");
        assert_eq!(vm.heap.class(class).superclass, Some(object_class), "{name} inherits canonical Object");
        assert!(vm.heap.class(class).native_repr, "{name} uses its native heap representation");

        let module_id = ModuleId::universe(ModulePath::from_components(vec![
            telos_modules::ModuleComponent::from_identifier("collection").unwrap(),
            telos_modules::ModuleComponent::from_identifier(module_name).unwrap(),
        ]));
        let module = vm.module_registry.get(&module_id).expect("collection declaration module materialized").object;
        let class_symbol = vm.interner.intern(name);
        assert_eq!(
            vm.heap.module(module).get(class_symbol),
            Some(Value::obj(class)),
            "{name} source binding is canonical"
        );
        assert_eq!(vm.heap.module(module).package, Some(collections), "{name} belongs to the collections package");
    }

    let owner = vm.heap.alloc_array(vec![Value::int(31), Value::int(47)]);
    let slice_id = vm.heap.alloc_slice_from_range(owner, 0, 2).expect("runtime Slice view");
    let slice = Value::obj(slice_id);
    assert_eq!(slice.class(&vm), classes.slice_class, "Slice values map to the canonical class");
    assert_eq!(slice_raw_at(&mut vm, &slice, &[Value::int(-1)]).expect("negative Slice index"), Value::int(47));
    let map = Value::obj(vm.heap.alloc_mut_map());
    assert!(
        mut_map_insert(&mut vm, &map, &[Value::int(1), slice]).is_err(),
        "Slice is rejected as a Map key"
    );
    let set = Value::obj(vm.heap.alloc_mut_set());
    assert!(mut_set_insert(&mut vm, &set, &[slice]).is_err(), "Slice is rejected as a Set key");

    let child = vm.alloc_string_value("retained by Slice owner".to_owned());
    let child_id = child.as_obj().expect("child object handle");
    let backing = vm.heap.alloc_array(vec![child]);
    let rooted_slice = Value::obj(vm.heap.alloc_slice_from_range(backing, 0, 1).expect("rooted Slice view"));
    vm.push_root_for_test(rooted_slice);
    vm.force_gc();
    assert!(vm.heap.try_get(backing).is_some(), "Slice traces its strong backing owner");
    assert!(vm.heap.try_get(child_id).is_some(), "the retained owner traces its initialized values");
    vm.pop_root_for_test();
}

#[test]
fn slice_and_buffer_generic_arguments_have_distinct_canonical_types() {
    let temporary = TempDir::new().expect("temporary Slice/Buffer type project");
    let root = temporary.path();
    fs::create_dir_all(root.join("src")).expect("create temporary project source directory");
    fs::write(
        root.join("Archon.toml"),
        "[package]\nname = \"slice_buffer_type_test\"\nnamespace = \"slice_buffer_type_test\"\nversion = \"0.1.0\"\n[lib]\n[[bin]]\nname = \"slice_buffer_type_test\"\nentry = \"slice_buffer_type_test.main\"\n",
    )
    .expect("write temporary project manifest");
    fs::write(root.join("src/.telos"), "expose .main\n").expect("write temporary package manifest");
    fs::write(
        root.join("src/main.telos"),
        r#"
from universe.collection.slice import Slice as SliceFromPackage
from universe.collection.buffer import Buffer as BufferFromPackage

class CollectionTypeUse {
    Self.inspect(
        _ slice_int: SliceFromPackage<Int>,
        _ slice_string: SliceFromPackage<String>,
        _ buffer_int: BufferFromPackage<Int>,
        _ buffer_string: BufferFromPackage<String>
    ) -> Unit {}
}
"#,
    )
    .expect("write temporary entry module");

    let analyzed = ProgramAnalyzer::analyze_entry_selection(EntrySelection::Project(root.to_path_buf()))
        .expect("canonical Slice and Buffer generic applications analyze through exposed collection modules");

    let callable = analyzed
        .semantic
        .callable_analyses
        .values()
        .find(|callable| callable.bindings.values().any(|binding| binding.name == "slice_int"))
        .expect("generic collection signature analysis");

    for (first_name, second_name) in [("slice_int", "slice_string"), ("buffer_int", "buffer_string")] {
        let first = callable
            .bindings
            .values()
            .find(|binding| binding.name == first_name)
            .expect("first parameter")
            .current
            .ty()
            .expect("first type");
        let second = callable
            .bindings
            .values()
            .find(|binding| binding.name == second_name)
            .expect("second parameter")
            .current
            .ty()
            .expect("second type");
        assert_ne!(first, second, "{first_name} and {second_name} retain distinct type arguments");

        let (first_base, first_arguments) = analyzed.semantic.store.applied_nominal_parts(first).expect("first nominal application");
        let (second_base, second_arguments) = analyzed.semantic.store.applied_nominal_parts(second).expect("second nominal application");
        assert_eq!(first_base, second_base, "same collection constructor");
        assert_eq!(first_arguments.len(), 1);
        assert_eq!(second_arguments.len(), 1);
        assert_ne!(first_arguments[0], second_arguments[0]);
    }
}

#[test]
fn boot_01_bootstrap_measurement_separates_catalog_closure_and_execution() {
    let index = NativeSourceIndex::build().expect("canonical Universe source index builds");
    for facade in ["TypePack", "LabeledTypePack", "CompleteTypePack", "RecordFields"] {
        assert!(
            index.census.classes.iter().all(|class| class.name != facade),
            "TypeOnly intrinsic facade {facade} must not appear in runtime class census"
        );
    }
    let root = ModuleId::universe_root();
    let reachable = index
        .reachable_units_from_roots(std::slice::from_ref(&root))
        .expect("Universe root dependency closure resolves");
    let ordered = index
        .initialization_order_from_roots(std::slice::from_ref(&root))
        .expect("Universe root dependency order resolves");

    assert_eq!(ordered.len(), reachable.len());
    assert!(reachable.contains(&root));
    assert!(
        reachable.len() < index.units.len(),
        "root closure must remain distinct from full source catalog"
    );

    let vm = VM::new();
    let measurement = vm.universe_bootstrap_measurement();
    assert_eq!(measurement.discovered_units, index.units.len());
    assert_eq!(measurement.root_reachable_units, reachable.len());
    assert!(measurement.executed_units <= measurement.discovered_units);
    assert!(measurement.executed_units > 0);
}

#[test]
fn universe_source_analyzes_without_error_diagnostics() {
    let image = telos_semantic::canonical_image::canonical_universe_formal_image().expect("canonical Universe source graph parses, resolves, and analyzes");
    let sources = image.sources();
    let analyzed_sources = &image.snapshot().sources;

    assert_eq!(
        sources.keys().collect::<Vec<_>>(),
        analyzed_sources.keys().collect::<Vec<_>>(),
        "the semantic snapshot must cover every parsed canonical Universe source module"
    );

    let universe_module = |components: &[&str]| {
        ModuleId::universe(ModulePath::from_components(
            components
                .iter()
                .map(|component| ModuleComponent::from_identifier(component).expect("canonical Universe component"))
                .collect::<Vec<_>>(),
        ))
    };
    let expected_modules = [
        ModuleId::universe_root(),
        universe_module(&["collection"]),
        universe_module(&["time", "calendar"]),
        universe_module(&["callable"]),
        universe_module(&["object"]),
    ];
    for module in &expected_modules {
        assert!(sources.contains_key(module), "canonical source graph omitted {module}");
    }

    let mut errors = Vec::new();
    let mut census = std::collections::BTreeMap::<(String, String), usize>::new();
    for (module, diagnostics) in image.snapshot().diagnostics.iter() {
        for diagnostic in diagnostics.iter().filter(|diagnostic| diagnostic.severity == DiagnosticSeverity::Error) {
            *census.entry((module.to_string(), diagnostic.code.as_str().to_owned())).or_default() += 1;
            let labels = diagnostic.labels.iter().map(|label| format!(" [{}]", label.message)).collect::<String>();
            errors.push(format!(
                "{module} {:?} {}: {}{labels}",
                diagnostic.primary_range,
                diagnostic.code.as_str(),
                diagnostic.message
            ));
        }
    }
    let grouped_errors = census
        .iter()
        .map(|((module, code), count)| format!("{module} {code}: {count}"))
        .collect::<Vec<_>>();

    assert!(
        errors.is_empty(),
        "canonical Universe source analysis produced {} error diagnostics.\nGrouped census:\n{}\nDiagnostics:\n{}",
        errors.len(),
        grouped_errors.join("\n"),
        errors.join("\n")
    );
    eprintln!("analyzed {} canonical Universe source modules with zero errors", sources.len());
}

#[test]
fn canonical_root_imports_are_materialized_as_runtime_linked_reads() {
    let vm = VM::new();
    let root_id = ModuleId::universe_root();
    let root = vm.module_registry.get(&root_id).expect("Universe root materialized").object;
    let reads = &vm.heap.module(root).linked_reads;

    assert!(!reads.is_empty(), "canonical root imports must be materialized as linked reads");
    for read in reads {
        if let RuntimeLinkedRead::Module(target) = read {
            assert!(
                vm.module_registry.iter().any(|(_, record)| record.object == *target),
                "canonical linked module target must be registered"
            );
        }
    }
}

#[test]
fn standalone_context_rejects_user_project_dependencies() {
    let tmp = TempDir::new().unwrap();
    let solo = tmp.path().join("solo.telos");
    // Attempting to import an external user project from standalone module must fail
    fs::write(&solo, "import custom_dep.parser as p\nlet x = 1\n").unwrap();

    let selection = EntrySelection::Module(solo);
    let res = ProgramCompiler::compile_entry_selection(selection);
    assert!(res.is_err(), "standalone module must not resolve user project dependencies");
    match res.unwrap_err() {
        ProgramCompileError::StandaloneImportRequiresPackageContext { import_name } => {
            assert!(import_name.contains("custom_dep"));
        }
        other => panic!("expected StandaloneImportRequiresPackageContext, got {other:?}"),
    }
}

#[test]
fn standalone_universe_transitive_import_closure() {
    let tmp = TempDir::new().unwrap();
    let source = tmp.path().join("timestamp.telos");
    fs::write(&source, "from universe.time.timestamp import Timestamp\nconst epoch = Timestamp.epoch\n").unwrap();

    let program = ProgramAnalyzer::analyze_entry_selection(EntrySelection::Module(source)).expect("standalone Timestamp analysis");
    let duration = ModuleId::universe(ModulePath::from_components(vec![
        telos_modules::ModuleComponent::from_identifier("time").unwrap(),
        telos_modules::ModuleComponent::from_identifier("duration").unwrap(),
    ]));
    assert!(
        program.sources.contains_key(&duration),
        "Timestamp's transitive Duration module must be discovered"
    );
    assert_eq!(
        program.runtime_modules.len(),
        1,
        "Universe support modules must not become standalone runtime-owned modules"
    );
    assert!(program.runtime_modules.contains(&program.entry));
}

#[test]
fn standalone_universe_seeded_bytes_import_closure() {
    let tmp = TempDir::new().expect("temporary directory");
    let source = tmp.path().join("bytes.telos");
    fs::write(&source, "from universe.collection.bytes import Bytes\nlet imported = 1\n").expect("standalone Bytes source");

    let program = ProgramAnalyzer::analyze_entry_selection(EntrySelection::Module(source)).expect("standalone Bytes analysis");
    for components in [["concurrency", "fiber"], ["diagnostic", "argument"], ["diagnostic", "error"]] {
        let module = ModuleId::universe(ModulePath::from_components(
            components
                .iter()
                .map(|component| ModuleComponent::from_identifier(component).expect("canonical Universe component"))
                .collect::<Vec<_>>(),
        ));
        assert!(
            program.sources.contains_key(&module),
            "Bytes import closure must discover its dependency {module}"
        );
    }
}

#[test]
fn standalone_universe_time_package_import_closure() {
    let tmp = TempDir::new().unwrap();
    let source = tmp.path().join("time.telos");
    fs::write(&source, "from universe.time import Clock\nconst imported = Clock\n").unwrap();

    let program = ProgramAnalyzer::analyze_entry_selection(EntrySelection::Module(source)).expect("standalone time package analysis");
    let clock = ModuleId::universe(ModulePath::from_components(vec![
        telos_modules::ModuleComponent::from_identifier("time").unwrap(),
        telos_modules::ModuleComponent::from_identifier("clock").unwrap(),
    ]));
    assert!(program.sources.contains_key(&clock), "time package must discover its Clock child module");
    assert_eq!(
        program.runtime_modules.len(),
        1,
        "Universe support modules must not become standalone runtime-owned modules"
    );
    assert!(program.runtime_modules.contains(&program.entry));
}

#[test]
fn standalone_universe_time_package_exports_utc_offset() {
    let tmp = TempDir::new().unwrap();
    let source = tmp.path().join("offset.telos");
    fs::write(&source, "from universe.time import UtcOffset\nconst imported = UtcOffset.utc\n").unwrap();

    let program = ProgramAnalyzer::analyze_entry_selection(EntrySelection::Module(source)).expect("standalone UtcOffset analysis");
    assert!(
        !program.semantic.has_errors(),
        "time package UtcOffset export must remain semantic-clean: {:?}",
        program.semantic.diagnostics
    );
    let offset = ModuleId::universe(ModulePath::from_components(vec![
        telos_modules::ModuleComponent::from_identifier("time").unwrap(),
        telos_modules::ModuleComponent::from_identifier("offset").unwrap(),
    ]));
    assert!(program.sources.contains_key(&offset), "time package must discover its UtcOffset child module");
    assert_eq!(
        program.runtime_modules.len(),
        1,
        "Universe support modules must not become standalone runtime-owned modules"
    );
    assert!(program.runtime_modules.contains(&program.entry));
}

#[test]
fn standalone_universe_calendar_package_exports_civil_types() {
    let tmp = TempDir::new().unwrap();
    let source = tmp.path().join("calendar.telos");
    fs::write(&source, "from universe.time.calendar import Date, Time, YearMonth\nconst imported = Date\n").unwrap();

    let program = ProgramAnalyzer::analyze_entry_selection(EntrySelection::Module(source)).expect("standalone calendar package analysis");
    assert!(
        !program.semantic.has_errors(),
        "calendar package exports must remain semantic-clean: {:?}",
        program.semantic.diagnostics
    );
    for path in [
        vec!["time", "calendar"],
        vec!["time", "calendar", "date"],
        vec!["time", "calendar", "time"],
        vec!["time", "calendar", "partial"],
    ] {
        let module = ModuleId::universe(ModulePath::from_components(
            path.into_iter()
                .map(|component| telos_modules::ModuleComponent::from_identifier(component).unwrap())
                .collect::<Vec<_>>(),
        ));
        assert!(program.sources.contains_key(&module), "calendar package must discover {module}");
    }
}

#[test]
fn standalone_period_identity_is_canonical() {
    let tmp = TempDir::new().unwrap();
    let source = tmp.path().join("period.telos");
    fs::write(
        &source,
        "from universe.time.calendar.period import Period\nconst p = Period.months(1)\nSystem.print(p.months)\n",
    )
    .unwrap();

    let program = ProgramAnalyzer::analyze_entry_selection(EntrySelection::Module(source)).expect("standalone Period analysis");
    assert!(
        !program.semantic.has_errors(),
        "direct Period import must have no semantic errors: {:?}",
        program.semantic.diagnostics
    );

    let period_module = ModuleId::universe(ModulePath::from_components(vec![
        telos_modules::ModuleComponent::from_identifier("time").unwrap(),
        telos_modules::ModuleComponent::from_identifier("calendar").unwrap(),
        telos_modules::ModuleComponent::from_identifier("period").unwrap(),
    ]));
    let period = telos_semantic::DeclarationId::new(period_module, "Period".into());
    let info = program.semantic.data_semantics.get(&period).expect("canonical Period data semantics");
    let declaration_form = program.semantic.declarations().form(&period).expect("canonical Period declaration form");

    assert_eq!(info.owner, period);
    assert_eq!(info.root_form, declaration_form);
    assert_eq!(info.constructor.result_type_template, declaration_form);
}

#[test]
fn legacy_core_import_is_rejected() {
    let mut universe = ProjectUniverse::new();
    let tmp = TempDir::new().unwrap();
    let manifest = tmp.path().join("Archon.toml");
    fs::write(
        &manifest,
        "[package]\nname = \"core_test\"\nnamespace = \"core_test\"\nversion = \"0.1.0\"\n[lib]\n[[bin]]\nname = \"core_test\"\nentry = \"core_test.main\"\n",
    )
    .unwrap();
    fs::create_dir_all(tmp.path().join("src")).unwrap();
    fs::write(tmp.path().join("src/.telos"), "").unwrap();
    let root_id = universe.load_root(&manifest).unwrap();
    let importer_id = ModuleId::resolved(root_id, ModulePath::root());

    let provider = telos_modules::FilesystemSourceProvider::new();
    let mut resolver = telos_modules::ModuleResolver::new(&universe, &provider);
    let syntax = telos_ast::parse("import core.Object\n", 0);
    let dep = &syntax.program.preamble.dependencies[0];
    if let telos_ast::ast::DependencyDecl::Import(telos_ast::ast::ImportDecl::Module(m)) = dep {
        let err = resolver.resolve_import(&importer_id, &m.path).unwrap_err();
        assert!(matches!(err, telos_modules::ModuleResolutionError::LegacyCoreImportRemoved));
    }
}

#[test]
fn curated_prelude_exposes_public_names_and_hides_internal_classes() {
    let mut vm = VM::new();
    // PRE-01: Object, Class, Number, String, List, Map, Set, Option, Some, Function, Selector, SelectorPattern are in prelude
    for name in [
        "Object",
        "Class",
        "Number",
        "String",
        "List",
        "Map",
        "Set",
        "Option",
        "Some",
        "Function",
        "Selector",
        "SelectorPattern",
    ] {
        let sym = vm.interner.intern(name);
        assert!(vm.prelude_bindings.contains_key(&sym), "prelude must contain {name}");
    }
    // PRE-02: Behavior, Metaclass, Message are NOT in prelude
    for name in ["Behavior", "Metaclass", "Message"] {
        let sym = vm.interner.intern(name);
        assert!(!vm.prelude_bindings.contains_key(&sym), "prelude must NOT contain {name}");
    }

    for name in ["Duration", "Timestamp"] {
        let sym = vm.interner.intern(name);
        assert!(vm.prelude_bindings.contains_key(&sym), "temporal prelude must contain {name}");
    }
    for name in [
        "Clock",
        "SystemClock",
        "Instant",
        "clock",
        "WallClock",
        "SystemWallClock",
        "wallClock",
        "Date",
        "Time",
        "DateTime",
        "Period",
        "UtcOffset",
    ] {
        let sym = vm.interner.intern(name);
        assert!(!vm.prelude_bindings.contains_key(&sym), "temporal prelude must NOT contain {name}");
    }

    // NONE-01: `None` remains a prelude convenience for Option::None's value.
    let none_sym = vm.interner.intern("None");
    let none_binding = vm
        .prelude_bindings
        .get(&none_sym)
        .copied()
        .expect("None should remain a prelude convenience binding");
    assert_eq!(vm.heap.module(none_binding.module).get(none_sym), Some(Value::none()));
}

#[test]
fn project_manifest_validation_rejects_invalid_and_accepts_valid_namespace() {
    let tmp = TempDir::new().unwrap();
    let manifest_path = tmp.path().join("Archon.toml");

    // PROJ-02: Missing namespace rejected
    fs::write(&manifest_path, "[package]\nname = \"My Project\"\nversion = \"0.1.0\"\n[lib]\n").unwrap();
    let res = telos_modules::Manifest::load_file(&manifest_path).map(|m| m.world_view(telos_modules::World::Production).expect("production world"));
    assert!(res.is_err(), "missing namespace must fail validation");

    // NAME-01: kebab-case or invalid namespace rejected
    fs::write(
        &manifest_path,
        "[package]\nname = \"My Project\"\nnamespace = \"my-project\"\nversion = \"0.1.0\"\n[lib]\n",
    )
    .unwrap();
    let res2 = telos_modules::Manifest::load_file(&manifest_path).map(|m| m.world_view(telos_modules::World::Production).expect("production world"));
    assert!(res2.is_err(), "kebab namespace must fail validation");

    // Valid snake_case namespace accepted
    fs::write(
        &manifest_path,
        "[package]\nname = \"My Project\"\nnamespace = \"my_project\"\nversion = \"0.1.0\"\n[lib]\n",
    )
    .unwrap();
    let manifest = telos_modules::Manifest::load_file(&manifest_path)
        .map(|m| m.world_view(telos_modules::World::Production).expect("production world"))
        .unwrap();
    assert_eq!(manifest.raw_name, "My Project");
    assert_eq!(manifest.name, "my_project", "a spaced package name normalizes to an identifier");
    assert_eq!(manifest.namespace.as_str(), "my_project");
}

#[test]
fn dunder_policy_restricts_internal_names_and_allows_authorized_hooks() {
    let policy = DunderPolicy::default();

    // REF-01: Unknown dunder rejected
    assert!(policy.validate_user_declaration("__unknown__", DunderRole::Binding).is_err());
    // Non-overridable dunder rejected
    assert!(policy.validate_user_declaration("__module__", DunderRole::Binding).is_err());
    assert!(policy.validate_user_declaration("__name__", DunderRole::Method).is_err());

    // REF-01B: Test hook with authorized role succeeds
    let hook_policy = policy.with_hook("__intercept__", &[DunderRole::Method]);
    assert!(hook_policy.validate_user_declaration("__intercept__", DunderRole::Method).is_ok());
    assert!(hook_policy.validate_user_declaration("__intercept__", DunderRole::Binding).is_err());

    // REF-02: _$ internal method declaration from user source is rejected by compiler/parser
    let source = "class MyClass { _$primitive() { 1 } }";
    let res = telos_ast::parse(source, 0);
    assert!(!res.errors.is_empty(), "ast rejects _$ in user method declarations");
}

#[test]
fn unit_metadata_attaches_to_packages_and_modules() {
    let fixture_dir = fixture_path("unit_metadata");
    let selection = EntrySelection::Project(fixture_dir);
    let program = ProgramCompiler::compile_entry_selection(selection).expect("unit_metadata compiles");

    let mut vm = VM::new();
    vm.run_compiled(&program).expect("unit_metadata runs");

    // META-01 & META-02: Verify metadata attached to module objects
    let root_id = program.modules.keys().find(|id| id.path.is_root()).unwrap();
    let root_obj = vm.module_registry.get(root_id).unwrap().object;
    let root_meta = vm.heap.module(root_obj).metadata.as_ref().unwrap();
    assert_eq!(root_meta.attributes[0].name, "documentation");
    assert_eq!(root_meta.attributes[0].target, telos_modules::MetadataTarget::Package);

    let child_pkg_id = program.modules.keys().find(|id| id.path.to_string() == "child").unwrap();
    let child_pkg_obj = vm.module_registry.get(child_pkg_id).unwrap().object;
    let child_meta = vm.heap.module(child_pkg_obj).metadata.as_ref().unwrap();
    assert_eq!(child_meta.attributes[0].name, "documentation");
    assert_eq!(child_meta.attributes[0].target, telos_modules::MetadataTarget::Package);

    let mod_a_id = program.modules.keys().find(|id| id.path.to_string() == "child.module_a").unwrap();
    let mod_a_obj = vm.module_registry.get(mod_a_id).unwrap().object;
    let mod_a_meta = vm.heap.module(mod_a_obj).metadata.as_ref().unwrap();
    assert_eq!(mod_a_meta.attributes[0].name, "documentation");
    assert_eq!(mod_a_meta.attributes[0].target, telos_modules::MetadataTarget::Module);
}

fn metadata_send(vm: &mut VM, receiver: Value, selector: &str, arguments: &[Value]) -> Value {
    let selector_symbol = vm.interner.intern(selector);
    vm.send_dynamic(receiver, selector_symbol, arguments)
        .unwrap_or_else(|error| panic!("Module metadata send `{selector}` succeeds: {error}"))
}

fn metadata_pack_at(vm: &mut VM, pack: Value, index: i64) -> Value {
    assert!(index >= 0, "metadata pack index must be non-negative: {index}");
    let mut current = pack;
    for _ in 0..index {
        let view = metadata_send(vm, current, "positionalView", &[]);
        let (variant, fields) = metadata_variant(vm, view);
        assert_eq!(variant, "Entry", "metadata pack index {index} out of bounds");
        current = fields[1];
    }
    let view = metadata_send(vm, current, "positionalView", &[]);
    let (variant, fields) = metadata_variant(vm, view);
    assert_eq!(variant, "Entry", "metadata pack index {index} out of bounds");
    fields[0]
}

fn metadata_pack_size(vm: &mut VM, pack: Value) -> i64 {
    metadata_send(vm, pack, "size", &[]).as_int().expect("metadata pack size is an Int")
}

fn metadata_variant(vm: &VM, value: Value) -> (String, Vec<Value>) {
    let object = value.as_obj();
    let variant = if let Some(variant) = value.as_adt_singleton() {
        variant
    } else {
        let object = object.expect("metadata enum value has a heap object");
        match vm.heap.get(object) {
            telos_core::heap::Object::AdtCase(case) => case.variant,
            _ => panic!("metadata enum value is not an ADT case"),
        }
    };
    let descriptor = vm.adt_registry.variant_descriptor(variant).expect("metadata enum variant is registered");
    let name = match &descriptor.semantic_id.selector.base {
        telos_common::selector::SelectorBase::Named(name) => name.to_string(),
        telos_common::selector::SelectorBase::Subscript => panic!("metadata enum variant has a named selector"),
    };
    let payload = if descriptor.payload_arity == 0 {
        Vec::new()
    } else {
        let object = object.expect("payload metadata enum value has a heap object");
        let telos_core::heap::Object::AdtCase(case) = vm.heap.get(object) else {
            panic!("payload metadata enum value is not an ADT case")
        };
        let layout_id = descriptor.layout.expect("metadata enum payload has a layout");
        let layout = vm.heap.product_layouts.get(layout_id).expect("metadata enum payload layout exists");
        (0..descriptor.payload_arity)
            .map(|index| {
                case.storage
                    .load_component(layout, u32::from(index))
                    .expect("metadata enum payload is readable")
            })
            .collect()
    };
    (name, payload)
}

fn metadata_variant_at(vm: &mut VM, pack: Value, index: i64) -> (String, Vec<Value>) {
    let value = metadata_pack_at(vm, pack, index);
    metadata_variant(vm, value)
}

#[test]
fn module_metadata_materializes_typed_attributes_and_literals() {
    let fixture_dir = fixture_path("unit_metadata");
    let program = ProgramCompiler::compile_entry_selection(EntrySelection::Project(fixture_dir)).expect("unit_metadata compiles");

    let mut vm = VM::new();
    vm.run_compiled(&program).expect("unit_metadata runs");

    let module_id = program
        .modules
        .keys()
        .find(|id| id.path.to_string() == "child.module_a")
        .expect("metadata module is compiled");
    let module = Value::obj(vm.module_registry.get(module_id).expect("metadata module is materialized").object);
    let metadata = metadata_send(&mut vm, module, "metadata", &[]);
    let attributes = metadata_send(&mut vm, metadata, "attributes", &[]);
    assert_eq!(
        metadata_pack_size(&mut vm, attributes),
        2,
        "documentation and typed metadata are retained in source order"
    );

    let typed_attribute = metadata_pack_at(&mut vm, attributes, 1);
    let literal_class = typed_attribute.class(&vm);
    assert_eq!(vm.heap.class(literal_class).name, "MetadataAttribute");
    let name = metadata_send(&mut vm, typed_attribute, "name", &[]);
    assert_eq!(name.as_symbol().expect("metadata name is a Symbol"), vm.interner.intern("typed_metadata"));
    let target = metadata_send(&mut vm, typed_attribute, "target", &[]);
    let (target_variant, _) = metadata_variant(&vm, target);
    assert_eq!(target_variant, "Module");
    let arguments = metadata_send(&mut vm, typed_attribute, "arguments", &[]);
    assert_eq!(metadata_pack_size(&mut vm, arguments), 6);

    let (variant, payload) = metadata_variant_at(&mut vm, arguments, 0);
    assert_eq!(variant, "Bool");
    assert_eq!(payload[0].as_bool(), Some(true));

    let (variant, payload) = metadata_variant_at(&mut vm, arguments, 1);
    assert_eq!(variant, "Int");
    assert_eq!(
        vm.heap.string(payload[0].as_obj().expect("integer literal is retained as a String")).as_str(),
        "23"
    );

    let (variant, payload) = metadata_variant_at(&mut vm, arguments, 2);
    assert_eq!(variant, "Float");
    assert_eq!(payload[0], Value::float(1.25));

    let (variant, payload) = metadata_variant_at(&mut vm, arguments, 3);
    assert_eq!(variant, "Symbol");
    assert_eq!(payload[0].as_symbol().expect("symbol literal is a Symbol"), vm.interner.intern("fast"));

    let (variant, payload) = metadata_variant_at(&mut vm, arguments, 4);
    assert_eq!(variant, "Tuple");
    let nested = payload[0];
    let (variant, nested_payload) = metadata_variant_at(&mut vm, nested, 0);
    assert_eq!(variant, "Bool");
    assert_eq!(nested_payload[0].as_bool(), Some(false));
    let (variant, nested_payload) = metadata_variant_at(&mut vm, nested, 1);
    assert_eq!(variant, "String");
    assert_eq!(
        vm.heap.string(nested_payload[0].as_obj().expect("nested string literal is retained")).as_str(),
        "nested"
    );

    let (variant, payload) = metadata_variant_at(&mut vm, arguments, 5);
    assert_eq!(variant, "Record");
    let fields = payload[0];
    assert_eq!(metadata_pack_size(&mut vm, fields), 2);
    let first_field = metadata_pack_at(&mut vm, fields, 0);
    let field_name = metadata_send(&mut vm, first_field, "name", &[]);
    assert_eq!(vm.heap.string(field_name.as_obj().expect("field name is a String")).as_str(), "enabled");
    let field_value = metadata_send(&mut vm, first_field, "value", &[]);
    let (variant, field_payload) = metadata_variant(&vm, field_value);
    assert_eq!(variant, "Bool");
    assert_eq!(field_payload[0].as_bool(), Some(true));
}

#[test]
fn semantic_scc_project_realizes_successfully() {
    let fixture_dir = fixture_path("semantic_scc");
    let selection = EntrySelection::Project(fixture_dir);
    let program = ProgramCompiler::compile_entry_selection(selection).expect("semantic_scc compiles");

    let mut vm = VM::new();
    vm.run_compiled(&program).expect("semantic_scc runs cleanly");
}

#[test]
fn package_entry_requires_package_ph() {
    let temp = TempDir::new().unwrap();
    let main_file = temp.path().join("main.telos");
    fs::write(&main_file, "class Main {}\n").unwrap();
    // No .telos in temp.path()!
    let selection = EntrySelection::Package(temp.path().to_path_buf());
    let err = ProgramCompiler::compile_entry_selection(selection).unwrap_err();
    assert!(
        matches!(err, ProgramCompileError::Project(ProjectError::MissingRootPackage(_))),
        "EntrySelection::Package must require .telos: got {err:?}"
    );
}

#[test]
fn main_ph_does_not_create_package_identity() {
    let temp = TempDir::new().unwrap();
    let main_file = temp.path().join("main.telos");
    let helper_file = temp.path().join("helper.telos");
    fs::write(&main_file, "import .helper as helper\n").unwrap();
    fs::write(&helper_file, "class Helper {}\nexport Helper\n").unwrap();
    // No .telos! Selecting main.telos must be treated as standalone module, which rejects relative import
    let selection = EntrySelection::Module(main_file.clone());
    let err = ProgramCompiler::compile_entry_selection(selection).unwrap_err();
    assert!(
        matches!(err, ProgramCompileError::StandaloneImportRequiresPackageContext { .. }),
        "main.telos alone without .telos must not form a package: got {err:?}"
    );

    // Now add .telos: selecting main.telos must succeed as standalone package
    fs::write(temp.path().join(".telos"), "").unwrap();
    let selection = EntrySelection::Module(main_file);
    let program = ProgramCompiler::compile_entry_selection(selection);
    assert!(program.is_ok(), "with .telos, relative import in standalone package must succeed: {program:?}");
}
