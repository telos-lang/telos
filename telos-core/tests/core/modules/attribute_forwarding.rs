use std::fs;
use telos_core::modules::compile::{EntrySelection, ProgramCompiler};
use telos_core::vm::VM;

#[test]
fn explicit_super_initializes_a_specialized_generic_parent() {
    let source = r#"
trait Marker { mark() -> Int }
impl Marker for String { mark() -> Int = 91 }

base class Box<T> where T |= Marker {
  _value: T
  init Self(_ value: T) { _value = value }
  read() -> Int = _value.mark()
}

class Derived is Box<String> {
  init Self(_ value: String) { super(value) }
}

class Symbolic<V> is Box<V> where V |= Marker {
  init Self(_ value: V) { super(value) }
}

let result = Derived("second").read()
let symbolicResult = Symbolic<String>("second").read()
"#;
    assert_results(source, &[("result", 91), ("symbolicResult", 91)]);
}

const SYMBOLIC_SUPER_SOURCE: &str = r#"
trait Marker { mark() -> Int }
impl Marker for String { mark() -> Int = 91 }
impl Marker for Int { mark() -> Int = 13 }

base class Box<T> where T |= Marker {
  _value: T
  _initialized: Int
  _extraMark: Int
  init Self<U>(_ value: T, _ extra: U) where U |= Marker {
    let widenedValue: Any = value
    let widenedExtra: Any = extra
    if widenedValue is T { 0 } else { unreachable() }
    if widenedExtra is U { 0 } else { unreachable() }
    _value = value
    _initialized = value.mark()
    _extraMark = extra.mark()
  }
  read() -> Int = _value.mark()
  initialized() -> Int = _initialized
  extraMark() -> Int = _extraMark
}

class Derived<V> is Box<V> where V |= Marker {
  init Self(_ value: V) { super(value, 3) }
}

let derived = Derived<String>("second")
let result = derived.read()
let initialized = derived.initialized()
let extraMark = derived.extraMark()
"#;

#[test]
fn explicit_super_uses_symbolic_parent_and_initializer_local_evidence() {
    assert_results(SYMBOLIC_SUPER_SOURCE, &[("result", 91), ("initialized", 91), ("extraMark", 13)]);
}

#[test]
fn explicit_super_evidence_survives_source_free_package_loading() {
    use super::modules_package_chain_support::{full_universe, package, remove_package_source};
    use telos_compiler_artifact::container::TeloscContainerView;
    use telos_compiler_artifact::executable::image::{ExecutableImageLimitsV1, ExecutableImageV1};
    use telos_compiler_artifact::executable::{EXECUTABLE_SCHEMA_V15, PORTABLE_BYTECODE_ABI_V7};
    use telos_compiler_artifact::limits::ValidationLimits;
    use telos_compiler_artifact::section::SectionKind;
    use telos_core::modules::{build_full_package_telosc, load_package_telosc_from_bytes};
    use telos_core::vm::BufferedOutput;
    use telos_type_meta::allocation::AllocationBudget;

    let limits = ValidationLimits::default();
    let scratch = tempfile::tempdir().unwrap();
    let universe = full_universe(&limits, scratch.path());
    let source = format!("{SYMBOLIC_SUPER_SOURCE}\nSystem.print(result)\nSystem.print(initialized)\nSystem.print(extraMark)\n");
    let project = package(scratch.path(), "generic_super", &[], &[(".telos", "expose .main\n"), ("main.telos", &source)]);
    let artifact = build_full_package_telosc(&project, &universe, &[], &limits).expect("build package with specialized super send");
    let container = TeloscContainerView::parse(&artifact.bytes, &limits).expect("package container");
    let image = ExecutableImageV1::decode(
        container.require_section(SectionKind::Executable).expect("package executable section"),
        &limits,
        &ExecutableImageLimitsV1::default(),
        &mut AllocationBudget::new(128 * 1024 * 1024),
    )
    .expect("decode package executable");
    assert_eq!(image.compatibility.executable_schema, EXECUTABLE_SCHEMA_V15);
    assert_eq!(image.compatibility.portable_bytecode_abi, PORTABLE_BYTECODE_ABI_V7);
    remove_package_source(&project);
    let loaded = load_package_telosc_from_bytes(&artifact.bytes, &universe, &[], &limits).expect("load specialized super send without source");
    let mut vm = universe.new_vm().expect("source-free Universe VM");
    let output = BufferedOutput::new();
    let captured = output.handle();
    vm.set_output(Box::new(output));
    loaded.install_into(&mut vm).expect("execute specialized super send without source");
    assert_eq!(captured.bytes(), b"91\n91\n13\n");
}

#[test]
fn inherited_generic_method_runs_across_source_denied_packages() {
    use super::modules_package_chain_support::{full_universe, package, remove_package_source};
    use telos_compiler_artifact::limits::ValidationLimits;
    use telos_core::modules::{build_full_package_telosc, load_package_telosc_from_bytes};
    use telos_core::vm::BufferedOutput;

    let limits = ValidationLimits::default();
    let scratch = tempfile::tempdir().unwrap();
    let universe = full_universe(&limits, scratch.path());
    let root = scratch.path().join("packages");
    let provider = package(
        &root,
        "inherited_provider",
        &[],
        &[
            (".telos", "expose .main\n"),
            (
                "main.telos",
                r#"
trait Marker { mark() -> Int }
impl Marker for String { mark() -> Int = 91 }
base class Box<T> where T |= Marker {
  _value: T
  init Self(_ value: T) { _value = value }
  read() -> Int = _value.mark()
}
class Derived<V> is Box<V> where V |= Marker {
  init Self(_ value: V) { super(value) }
}
export Marker, Box, Derived
"#,
            ),
        ],
    );
    let provider_artifact = build_full_package_telosc(&provider, &universe, &[], &limits).expect("compile generic parent and derived class");
    std::fs::remove_dir_all(provider.join("src")).expect("remove provider sources before consumer compilation");
    let consumer = package(
        &root,
        "inherited_consumer",
        &["inherited_provider"],
        &[
            (".telos", "expose .main\n"),
            (
                "main.telos",
                "from inherited_provider.main import Derived\nSystem.print(Derived<String>(\"value\").read())\n",
            ),
        ],
    );
    let consumer_artifact = build_full_package_telosc(&consumer, &universe, std::slice::from_ref(&provider_artifact.bytes), &limits)
        .expect("compile inherited call against source-denied provider");
    remove_package_source(&consumer);
    let loaded = load_package_telosc_from_bytes(&consumer_artifact.bytes, &universe, std::slice::from_ref(&provider_artifact.bytes), &limits)
        .expect("load source-denied package chain");
    let mut vm = universe.new_vm().expect("source-free Universe VM");
    let output = BufferedOutput::new();
    let captured = output.handle();
    vm.set_output(Box::new(output));
    loaded.install_into(&mut vm).expect("execute inherited generic method");
    assert_eq!(captured.bytes(), b"91\n");
}

#[test]
fn inherited_generic_reflection_runs_across_source_denied_packages() {
    use super::modules_package_chain_support::{full_universe, package, remove_package_source};
    use telos_compiler_artifact::limits::ValidationLimits;
    use telos_core::modules::{build_full_package_telosc, load_package_telosc_from_bytes};
    use telos_core::vm::BufferedOutput;

    let limits = ValidationLimits::default();
    let scratch = tempfile::tempdir().unwrap();
    let universe = full_universe(&limits, scratch.path());
    let root = scratch.path().join("packages");
    let provider = package(
        &root,
        "reflected_parent",
        &[],
        &[
            (".telos", "expose .main\n"),
            (
                "main.telos",
                r#"
base class Parent<T> { wrap(_ value: T) -> T = value }
class Child is Parent<String> {}
export Parent, Child
"#,
            ),
        ],
    );
    let provider_artifact = build_full_package_telosc(&provider, &universe, &[], &limits).expect("compile inherited generic method");
    std::fs::remove_dir_all(provider.join("src")).expect("remove provider sources before consumer compilation");
    let consumer = package(
        &root,
        "reflected_child",
        &["reflected_parent"],
        &[
            (".telos", "expose .main\n"),
            (
                "main.telos",
                r#"
from reflected_parent.main import Child
from universe.selector import Selector
from universe.message import Message
from universe.pack import Pack
from universe.reflect.type_descriptor import TypeDescriptor
let child = Child()
let selector = Selector.parse("wrap(_)").unwrap
let stringType = TypeDescriptor.reflect<String>()
let selection = Child.effectiveMethods.resolveDynamic(selector, for: Pack(stringType)).unwrap.selection
let acquired = Child.acquire(selection.method).unwrap
let message = Message<Selector, Pack<String>, String>(for: selector, with: Pack("value")).unwrap
System.print(acquired.invoke(message, on: child))
"#,
            ),
        ],
    );
    let consumer_artifact = build_full_package_telosc(&consumer, &universe, std::slice::from_ref(&provider_artifact.bytes), &limits)
        .expect("compile reflective consumer against source-denied provider");
    remove_package_source(&consumer);
    let loaded = load_package_telosc_from_bytes(&consumer_artifact.bytes, &universe, std::slice::from_ref(&provider_artifact.bytes), &limits)
        .expect("load source-denied package chain");
    let mut vm = universe.new_vm().expect("source-free Universe VM");
    let output = BufferedOutput::new();
    let captured = output.handle();
    vm.set_output(Box::new(output));
    #[cfg(feature = "perf-observability")]
    let recorder = telos_observability::PerfRecorder::new(telos_observability::PerfRunMetadata::new(
        "source-denied-inherited-reflection",
        telos_observability::ObservabilityLevel::Summary,
    ));
    #[cfg(feature = "perf-observability")]
    let installed = recorder.context().install_current_thread();
    loaded.install_into(&mut vm).expect("reflect and invoke inherited generic method");
    #[cfg(feature = "perf-observability")]
    {
        drop(installed);
        let report = recorder.report();
        let count = |key| report.counters.get(&key).copied().unwrap_or(0);
        assert!(count(telos_observability::PerfCounter::RuntimeSpecializationRequests) > 0);
        assert!(count(telos_observability::PerfCounter::RuntimeHierarchyBuilds) > 0);
    }
    assert_eq!(captured.bytes(), b"value\n");
}

#[test]
fn constrained_forward_rekeys_requirements_and_preserves_both_result_boundaries() {
    let source = r#"
from universe.attribute import Attribute, DeclarationIntercept, DeclarationInvocation, DynamicBehavior, DynamicContext
from universe.callable.dispatch import CallSite, Intercepted
from universe.diagnostic.type_error import TypeError

trait First { first -> Int }
trait Second { second -> Int }
impl First + Second for Int {
  first -> Int = self + 2
  second -> Int = self + 7
}

data ToLeaf()
data ToMiddle()
data ContinueToLeaf()
impl Attribute for ToLeaf {}
impl Attribute for ToMiddle {}
impl Attribute for ContinueToLeaf {}

impl DeclarationIntercept<Origin> for ToLeaf {
  intercept<S, Site, Arm>(around invocation: DeclarationInvocation<Origin, S, Site, Arm>) -> Arm::Result
    where Site |= CallSite<S>, Arm |= Intercepted<S>
  {
    let call: Dynamic = invocation
    call.forward(to: Leaf())
  }
}
impl<Target> DynamicBehavior<Origin, Target> for ToLeaf {
  bind(_ target: Target, _ context: DynamicContext<Origin, Target>) -> Unit {
    context.intercept(self)
  }
}

impl DeclarationIntercept<Origin> for ToMiddle {
  intercept<S, Site, Arm>(around invocation: DeclarationInvocation<Origin, S, Site, Arm>) -> Arm::Result
    where Site |= CallSite<S>, Arm |= Intercepted<S>
  {
    let call: Dynamic = invocation
    call.forward(to: Middle())
  }
}
impl<Target> DynamicBehavior<Origin, Target> for ToMiddle {
  bind(_ target: Target, _ context: DynamicContext<Origin, Target>) -> Unit {
    context.intercept(self)
  }
}

impl DeclarationIntercept<Middle> for ContinueToLeaf {
  intercept<S, Site, Arm>(around invocation: DeclarationInvocation<Middle, S, Site, Arm>) -> Arm::Result
    where Site |= CallSite<S>, Arm |= Intercepted<S>
  {
    let middleValue: Any = invocation.proceed()
    if middleValue != 82 { throw Error("middle did not execute both requirements") }
    let call: Dynamic = invocation
    let forwarded: Dynamic = call.forward(to: Leaf())
    if forwarded is String { throw Error("forward returned past the initiating result boundary") }
    forwarded
  }
}
impl<Target> DynamicBehavior<Middle, Target> for ContinueToLeaf {
  bind(_ target: Target, _ context: DynamicContext<Middle, Target>) -> Unit {
    context.intercept(self)
  }
}

base class Origin {
  @ToLeaf
  direct<T>(_ value: T) -> Int where T |= First, T |= Second = 0

  @ToMiddle
  nested<T>(_ value: T) -> Int where T |= First, T |= Second = 0

  @ToMiddle
  rejected<T>(_ value: T) -> Any where T |= First, T |= Second = 0
}

class Middle is Origin {
  @ContinueToLeaf
  nested<U>(_ value: U) -> Int where U |= Second, U |= First {
    value.first * 10 + value.second
  }

  @ContinueToLeaf
  rejected<U>(_ value: U) -> Int where U |= Second, U |= First {
    value.first * 10 + value.second
  }
}

class Leaf is Origin {
  direct<V>(_ value: V) -> Int where V |= Second, V |= First {
    value.second * 10 + value.first
  }
  nested<V>(_ value: V) -> Int where V |= First, V |= Second {
    value.second * 10 + value.first
  }
  rejected<V>(_ value: V) -> String where V |= First, V |= Second {
    if value.first * 10 + value.second != 82 { throw Error("leaf did not execute both requirements") }
    "accepted by Leaf but rejected by Middle"
  }
}

let directResult = Origin().direct<Int>(5)
let nestedResult = Origin().nested<Int>(5)
let resultRejected = (|| { Origin().rejected<Int>(5); 0 }).on(TypeError) |error| { 1 }
"#;
    assert_results(source, &[("directResult", 127), ("nestedResult", 127), ("resultRejected", 1)]);
}

#[test]
fn complete_rest_forward_preserves_original_and_accepts_changed_shape() {
    let source = r#"
from universe.attribute import Attribute, DeclarationIntercept, DeclarationInvocation, DynamicBehavior, DynamicContext
from universe.callable.dispatch import CallSite, Intercepted
from universe.pack import CompletePack, Pack

data RedirectComplete()
impl Attribute for RedirectComplete {}

impl DeclarationIntercept<Origin> for RedirectComplete {
  intercept<S, Site, Arm>(around invocation: DeclarationInvocation<Origin, S, Site, Arm>) -> Arm::Result
    where Site |= CallSite<S>, Arm |= Intercepted<S>
  {
    let call: Dynamic = invocation
    let original: Int = call.forward(to: RestTarget())
    let replacement: CompletePack<Int> = Pack(9, only: 4)
    let changed: Int = call.forward(to: RestTarget(), with: replacement)
    original * 100 + changed
  }
}

impl<Target> DynamicBehavior<Origin, Target> for RedirectComplete {
  bind(_ target: Target, _ context: DynamicContext<Origin, Target>) -> Unit {
    context.intercept(self)
  }
}

base class Origin {
  init Self() {}

  @RedirectComplete
  collect(***values: Int) -> Int = -1
}

class RestTarget is Origin {
  init Self() { super() }

  collect(***values: Int) -> Int {
    values.positionalSize * 10 + values.labeledSize
  }
}

let result = Origin().collect(1, 2, left: 3, right: 4)
"#;
    assert_results(source, &[("result", 2211)]);
}

#[test]
fn forward_uses_conformance_from_the_replacement_receiver_specialization() {
    let source = r#"
from universe.attribute import Attribute, DeclarationIntercept, DeclarationInvocation, DynamicBehavior, DynamicContext
from universe.callable.dispatch import CallSite, Intercepted

trait Marker { mark() -> Int }
impl Marker for Int { mark() -> Int = self + 10 }
impl Marker for String { mark() -> Int = 91 }

data Redirect(_ destinationKind: Int)
data SwapSpecialization()
impl Attribute for Redirect {}
impl Attribute for SwapSpecialization {}

impl DeclarationIntercept<Origin> for Redirect {
  intercept<S, Site, Arm>(around invocation: DeclarationInvocation<Origin, S, Site, Arm>) -> Arm::Result
    where Site |= CallSite<S>, Arm |= Intercepted<S>
  {
    let call: Dynamic = invocation
    if destinationKind == 3 {
      call.forward(to: ExplicitDerived("second"))
    } else if destinationKind == 2 {
      call.forward(to: Derived())
    } else if destinationKind == 1 {
      let destination: Origin = Maker.wrap("second")
      call.forward(to: destination)
    } else {
      let destination: Origin = Maker.wrap(7)
      call.forward(to: destination)
    }
  }
}
impl<Target> DynamicBehavior<Origin, Target> for Redirect {
  bind(_ target: Target, _ context: DynamicContext<Origin, Target>) -> Unit {
    context.intercept(self)
  }
}

impl<T> DeclarationIntercept<Box<T>> for SwapSpecialization {
  intercept<S, Site, Arm>(around invocation: DeclarationInvocation<Box<T>, S, Site, Arm>) -> Arm::Result
    where Site |= CallSite<S>, Arm |= Intercepted<S>
  {
    let result = invocation.proceed()
    let observed: Any = result
    if observed == 17 {
      let destination: Origin = Maker.wrap("second")
      let call: Dynamic = invocation
      call.forward(to: destination)
    } else {
      result
    }
  }
}
impl<T, Target> DynamicBehavior<Box<T>, Target> for SwapSpecialization {
  bind(_ target: Target, _ context: DynamicContext<Box<T>, Target>) -> Unit {
    context.intercept(self)
  }
}

base class Origin {
  @Redirect(0)
  read() -> Int = 0
  @Redirect(1)
  other() -> Int = 0
  @Redirect(1)
  combined<U>(_ extra: U) -> Int where U |= Marker = 0
  @Redirect(0)
  switched() -> Int = 0
  @Redirect(2)
  inherited(_ value: Any) -> Int = 0
  @Redirect(3)
  explicitlyInitialized() -> Int = 0
}

base class Box<T> is Origin where T |= Marker {
  _value: T
  init Self(_ value: T) { super(); _value = value }
  read() -> Int = _value.mark()
  other() -> Int = _value.mark()
  combined<U>(_ extra: U) -> Int where U |= Marker = _value.mark() * 100 + extra.mark()
  @SwapSpecialization
  switched() -> Int = _value.mark()
  explicitlyInitialized() -> Int = _value.mark()
}

base class View<T> is Origin where T |= Marker {
  inherited(_ value: Any) -> Int {
    if value is T { value.mark() } else { 0 }
  }
}

class Derived is View<String> {}

class ExplicitDerived is Box<String> {
  init Self(_ value: String) { super(value) }
}

class Maker {
  Self.wrap<T>(_ value: T) -> Origin where T |= Marker = Box<T>(value)
}

let ordinary = Box<Int>(7).read()
let forwardedInt = Origin().read()
let forwardedString = Origin().other()
let combinedWithFixedG = Origin().combined<Int>(3)
let switchedFromIntToString = Origin().switched()
let inheritedFromSpecializedParent = Origin().inherited("second")
let inheritedAfterExplicitSuper = Origin().explicitlyInitialized()
"#;
    assert_results(
        source,
        &[
            ("ordinary", 17),
            ("forwardedInt", 17),
            ("forwardedString", 91),
            ("combinedWithFixedG", 9113),
            ("switchedFromIntToString", 91),
            ("inheritedFromSpecializedParent", 91),
            ("inheritedAfterExplicitSuper", 91),
        ],
    );
}

fn assert_results(source: &str, expected: &[(&str, i64)]) {
    let project = tempfile::tempdir().unwrap();
    fs::create_dir(project.path().join("src")).unwrap();
    fs::write(
        project.path().join("Archon.toml"),
        "[package]\nname = \"attribute_forwarding\"\nnamespace = \"attribute_forwarding\"\nversion = \"0.1.0\"\n[lib]\n[[bin]]\nname = \"attribute_forwarding\"\nentry = \"attribute_forwarding.main\"\n",
    )
    .unwrap();
    fs::write(project.path().join("src/.telos"), "expose .main\n").unwrap();
    fs::write(project.path().join("src/main.telos"), source).unwrap();
    let program = ProgramCompiler::compile_entry_selection(EntrySelection::Project(project.path().to_path_buf())).expect("fixture compiles");
    let mut vm = VM::new();
    vm.run_compiled(&program).expect("fixture executes");
    let module = vm.module_registry.get(&program.entry).unwrap().object;
    for &(name, expected) in expected {
        let observed = vm.heap.module(module).get(vm.interner.find(name).unwrap()).unwrap().as_int();
        assert_eq!(observed, Some(expected), "{name}");
    }
}
