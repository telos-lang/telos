//! Reified membership targets inside a VM-created Invocation frame.

use super::vm_support;
use std::sync::Arc;
use telos_core::modules::compile::{EntrySelection, ProgramCompiler};
use telos_core::modules::semantic_lowering::DataConstructionLoweringSpec;
use telos_core::typing::descriptor_materialize::{MaterializeError, reify_runtime_type};
use telos_core::typing::{RuntimeOverlayTypeNode, RuntimeStaticArgument, RuntimeTupleElement, RuntimeTypeEnvironmentId, RuntimeTypeRecipe};
use telos_core::value::Value;
use telos_core::vm::interception::InterceptionRequest;

const INVOCATION_SOURCE: &str = r#"
from universe.proxy import Proxy
from universe.callable.dispatch import CallSite, Intercept, Intercepted, Invocation, Protocol

class Target {
  init Self() {}
  compute(_ value: Int, debug flag: Bool) -> Int { value + 1 }
}

class Handler {
  mut argumentsMatch: Bool
  mut argumentsReject: Bool
  mut resultMatch: Bool
  mut resultReject: Bool
  init Self() {
    argumentsMatch = false
    argumentsReject = false
    resultMatch = false
    resultReject = false
  }
  flagArguments(_ matched: Bool, _ rejected: Bool) -> Unit {
    argumentsMatch = matched
    argumentsReject = rejected
  }
  flagResult(_ matched: Bool, _ rejected: Bool) -> Unit {
    resultMatch = matched
    resultReject = rejected
  }
}

impl<S> Intercept<S> for Handler {
  intercept<Site, Arm>(around inv: Invocation<S, Site, Arm>) -> Arm::Result
    where Site |= CallSite<S>, Arm |= Intercepted<S>
  {
    let arguments: Any = inv.arguments
    let wrong: Any = false
    self.flagArguments(arguments is Arm::Arguments, wrong is not Arm::Arguments)
    let exact = inv.proceed()
    let result: Any = exact
    self.flagResult(result is Arm::Result, wrong is not Arm::Result)
    exact
  }
}

let target = Target()
let handler = Handler()
"#;

/// Source-site proxy creation for the membership fixture. Both source and
/// source-free execution must consume the checked handler evidence.
const INVOCATION_PROXY_SOURCE: &str = "let proxied = Proxy(of: target, via: handler)\n";

const ARTIFACT_ROUTE_SOURCE: &str = r#"
base class ArtifactA {}
class ArtifactA1 is ArtifactA {}

class ArtifactRouter {
  route(_ value: ArtifactA) -> Int = 1
  route(_ value: ArtifactA1) -> Int = 2
}

let artifactRouter = ArtifactRouter()
let artifactBroad = ArtifactA()
let artifactNarrow = ArtifactA1()
"#;

#[test]
fn invocation_frame_grounds_arm_arguments_and_result_for_membership() {
    let temp = tempfile::tempdir().expect("temporary project");
    let root = temp.path();
    std::fs::write(
        root.join("Archon.toml"),
        "[package]\nname = \"typed_interception_test\"\nnamespace = \"typed_interception_test\"\nversion = \"0.1.0\"\n[lib]\n[[bin]]\nname = \"typed_interception_test\"\nentry = \"typed_interception_test.main\"\n",
    )
    .expect("project manifest");
    let source_root = root.join("src");
    std::fs::create_dir_all(&source_root).expect("source directory");
    std::fs::write(source_root.join(".telos"), "expose .main\n").expect("package manifest");
    std::fs::write(source_root.join("main.telos"), format!("{INVOCATION_SOURCE}{INVOCATION_PROXY_SOURCE}")).expect("entry source");
    let program = ProgramCompiler::compile_entry_selection(EntrySelection::Project(root.to_path_buf())).expect("Invocation handler compiles");
    let mut vm = vm_support::universe_vm();
    vm.run_compiled(&program).expect("Invocation fixture initializes");
    let module = vm.module_registry.get(&program.entry).expect("entry module").object;
    assert_invocation_membership(&mut vm, module);
}

#[test]
fn invocation_membership_survives_source_free_package_loading() {
    use crate::modules_package_chain_support::{full_universe, package, with_edited_executable};
    use telos_compiler_artifact::executable::instruction::PortableInstructionV1;
    use telos_compiler_artifact::executable::semantic::{PortableConformanceSlotV1, PortableProxyCreationHandlerV1};
    use telos_compiler_artifact::limits::ValidationLimits;
    use telos_core::modules::{build_full_package_telosc, load_package_telosc_from_bytes};

    let limits = ValidationLimits::default();
    let scratch = tempfile::tempdir().expect("temporary project");
    let universe = full_universe(&limits, scratch.path());
    let source = format!(
        "{INVOCATION_SOURCE}{INVOCATION_PROXY_SOURCE}\n{ARTIFACT_ROUTE_SOURCE}{}",
        r#"
protocol ComputeSurface {
  compute(_ value: Int, debug flag: Bool) -> Int; ...
}
class ForwardProxy {
  Self.wrap<S, T, I, J>(_ target: T, via handler: I, other: J) -> S
    where S |= Protocol, T <: S, I |= Intercept<S>, J |= Intercept<S>
  {
    Proxy<S>(of: target, via: handler)
  }
}
let directResult = proxied.compute(7, debug: false)
let forwarded = ForwardProxy.wrap<ComputeSurface>(target, via: handler, other: Handler())
let forwardedResult = forwarded.compute(9, debug: true)
"#
    );
    let project = package(
        &scratch.path().join("packages"),
        "typedinterception",
        &[],
        &[(".telos", "expose .main\n"), ("main.telos", source.as_str())],
    );
    let artifact = build_full_package_telosc(&project, &universe, &[], &limits).expect("build interception package");
    std::fs::remove_dir_all(project.join("src")).expect("remove package source");
    // Both caller obligations have the same trait and selector, but distinct
    // generic subjects. The alternate slot is in bounds and structurally valid.
    let forged = with_edited_executable(&artifact.bytes, &limits, |image| {
        let mut changed = 0;
        for prototype in &image.prototypes {
            let pool = &mut image.semantic_pools[prototype.semantics.0 as usize];
            for site in &prototype.proxy_creation_sites {
                let Some(PortableProxyCreationHandlerV1::ForwardedAt { evidence_slot, .. }) = &pool.proxy_creation_specs[site.spec as usize].handler else {
                    continue;
                };
                let PortableInstructionV1::InvokeSpecialized { operand2, .. } = prototype.code[site.instruction as usize] else {
                    panic!("proxy creation must specialize its call environment");
                };
                let slot = &mut pool.call_environments[operand2 as usize].conformance_slots[usize::from(*evidence_slot)];
                let PortableConformanceSlotV1::Forwarded { slot } = slot else {
                    panic!("expected checked caller forwarding")
                };
                assert!(*slot <= 1, "two canonical Intercept obligations");
                *slot = 1 - *slot;
                changed += 1;
            }
        }
        assert_eq!(changed, 1);
    });
    let loaded = load_package_telosc_from_bytes(&artifact.bytes, &universe, &[], &limits).expect("load interception package without source");
    let error = load_package_telosc_from_bytes(&forged, &universe, &[], &limits)
        .err()
        .expect("in-bounds forwarding of the wrong handler subject must be rejected");
    assert!(
        format!("{error}").contains("forwarded handler slot disagrees with checked subject and trait arguments"),
        "{error:?}"
    );
    let mut vm = universe.new_vm().expect("source-free Universe VM");
    loaded.install_into(&mut vm).expect("initialize interception package without source");
    let module = vm
        .module_registry
        .iter()
        .find(|(id, _)| id.project == telos_modules::ProjectIdentity::Resolved(loaded.project) && id.path.to_string() == "main")
        .map(|(_, record)| record.object)
        .expect("loaded entry module");
    assert_eq!(module_binding(&vm, module, "directResult").as_int(), Some(8));
    assert_eq!(module_binding(&vm, module, "forwardedResult").as_int(), Some(10));
    assert_invocation_membership(&mut vm, module);
    assert_source_free_route_selection(&mut vm, module);
}

fn assert_source_free_route_selection(vm: &mut telos_core::vm::VM, module: telos_core::heap::ObjRef) {
    let binding = |vm: &mut telos_core::vm::VM, name: &str| {
        let symbol = vm.get_or_intern(name);
        vm.heap
            .module(module)
            .get(symbol)
            .unwrap_or_else(|| panic!("missing source-free artifact binding {name}"))
    };
    let router = binding(vm, "artifactRouter");
    let broad = binding(vm, "artifactBroad");
    let narrow = binding(vm, "artifactNarrow");
    let selector = vm.get_or_intern("route(_)");

    assert_eq!(
        vm.send_dynamic(router, selector, &[broad])
            .expect("source-free artifact broad route send")
            .as_int(),
        Some(1)
    );
    assert_eq!(
        vm.send_dynamic(router, selector, &[narrow])
            .expect("source-free artifact narrow route send")
            .as_int(),
        Some(2),
        "typed route arm specialization must survive source denial and package artifact relocation"
    );
}

#[test]
fn proxy_stacking_runs_outer_then_inner_then_unwinds_inner_then_outer() {
    let source = r#"
from universe.proxy import Proxy
from universe.callable.dispatch import CallSite, Intercept, Intercepted, Invocation

protocol Compute {
  compute(_ value: Int) -> Int; ...
}
class Target {
  init Self() {}
  compute(_ value: Int) -> Int { value + 1 }
}
class Trace {
  mut _value: Int
  init Self() { _value = 0 }
  mark(_ digit: Int) -> Unit { _value = _value * 10 + digit }
  value -> Int { _value }
}
class Gate {
  _trace: Trace
  _enter: Int
  _exit: Int
  init Self(_ trace: Trace, _ enter: Int, _ exit: Int) {
    _trace = trace
    _enter = enter
    _exit = exit
  }
  enter() -> Unit { _trace.mark(_enter) }
  exit() -> Unit { _trace.mark(_exit) }
}
impl<S> Intercept<S> for Gate {
  intercept<Site, Arm>(around inv: Invocation<S, Site, Arm>) -> Arm::Result
    where Site |= CallSite<S>, Arm |= Intercepted<S>
  {
    self.enter()
    let result = inv.proceed()
    self.exit()
    result
  }
}

class Wrap {
  Self.over(_ target: Compute, via gate: Gate) -> Compute::Surface {
    Proxy<Compute>(of: target, via: gate)
  }
}

let trace = Trace()
let innerGate = Gate(trace, 2, 3)
let outerGate = Gate(trace, 1, 4)
let inner = Wrap.over(Target(), via: innerGate)
let outer = Wrap.over(inner, via: outerGate)
let result = outer.compute(7)
let order = trace.value
"#;
    assert_eq!(
        run_project_ints("proxystacking", source, &["result", "order"]),
        vec![Some(8), Some(1234)],
        "proxy stacking must be outer handler -> inner handler -> target -> inner unwind -> outer unwind"
    );
}

/// Shared source prelude for the deep-stacking regressions.
const DEEP_STACK_PRELUDE: &str = r#"
from universe.proxy import Proxy
from universe.callable.dispatch import CallSite, Intercept, Intercepted, Invocation

protocol Compute {
  compute(_ value: Int) -> Int; ...
}
class Target {
  init Self() {}
  compute(_ value: Int) -> Int { value + 1 }
}
class Boom {
  init Self() {}
  compute(_ value: Int) -> Int { throw Error("boom") }
}
class Trace {
  mut _depth: Int
  mut _bad: Int
  mut _events: Int
  init Self() {
    _depth = 0
    _bad = 0
    _events = 0
  }
  enter(_ index: Int) -> Unit {
    _bad = _bad + (if _depth != index - 1 { 1 } else { 0 })
    _depth = _depth + 1
    _events = _events + 1
  }
  exit(_ index: Int) -> Unit {
    _bad = _bad + (if _depth != index { 1 } else { 0 })
    _depth = _depth - 1
    _events = _events + 1
  }
  bad -> Int { _bad }
  events -> Int { _events }
}
class Gate {
  _trace: Trace
  _index: Int
  init Self(_ trace: Trace, _ index: Int) {
    _trace = trace
    _index = index
  }
  enter() -> Unit { _trace.enter(_index) }
  exit() -> Unit { _trace.exit(_index) }
}
impl<S> Intercept<S> for Gate {
  intercept<Site, Arm>(around inv: Invocation<S, Site, Arm>) -> Arm::Result
    where Site |= CallSite<S>, Arm |= Intercepted<S>
  {
    self.enter()
    let result = inv.proceed()
    self.exit()
    result
  }
}
class CatchGate {
  _trace: Trace
  _index: Int
  init Self(_ trace: Trace, _ index: Int) {
    _trace = trace
    _index = index
  }
  enter() -> Unit { _trace.enter(_index) }
  exit() -> Unit { _trace.exit(_index) }
}
impl<S> Intercept<S> for CatchGate {
  intercept<Site, Arm>(around inv: Invocation<S, Site, Arm>) -> Arm::Result
    where Site |= CallSite<S>, Arm |= Intercepted<S>
  {
    self.enter()
    let mut r = 0
    try {
      r = inv.proceed()
    } catch e {
      r = 99
    }
    self.exit()
    r
  }
}
class Wrap {
  Self.over(_ target: Compute, via gate: Gate) -> Compute::Surface {
    Proxy(of: target, via: gate)
  }
  Self.overCatching(_ target: Compute, via gate: CatchGate) -> Compute::Surface {
    Proxy(of: target, via: gate)
  }
}
let trace = Trace()
"#;

/// Builds `layers` stacked proxies over `base`, layer 1 outermost; layer
/// `catching` (when non-zero) is a `CatchGate`.
fn deep_stack_source(base: &str, layers: usize, catching: usize) -> String {
    let mut source = String::from(DEEP_STACK_PRELUDE);
    source.push_str(&format!("let p{} = {base}\n", layers + 1));
    for index in (1..=layers).rev() {
        if index == catching {
            source.push_str(&format!("let p{index} = Wrap.overCatching(p{}, via: CatchGate(trace, {index}))\n", index + 1));
        } else {
            source.push_str(&format!("let p{index} = Wrap.over(p{}, via: Gate(trace, {index}))\n", index + 1));
        }
    }
    source
}

#[test]
fn deep_interception_stack_runs_without_host_recursion() {
    for layers in [64usize, 128] {
        let mut source = deep_stack_source("Target()", layers, 0);
        source.push_str("let result = p1.compute(7)\nlet bad = trace.bad\nlet events = trace.events\n");
        assert_eq!(
            run_project_ints(&format!("deepstack{layers}"), &source, &["result", "bad", "events"]),
            vec![Some(8), Some(0), Some(2 * layers as i64)],
            "{layers} stacked layers must run the target once with exact LIFO entry/exit order"
        );
    }
}

#[test]
fn deep_interception_stack_unwinds_a_raise_caught_mid_stack() {
    let layers = 64usize;
    let catching = 4usize;
    let mut source = deep_stack_source("Boom()", layers, catching);
    // Run twice: a leaked continuation token or control record from the first
    // raise would break the second call.
    source.push_str("let first = p1.compute(7)\nlet second = p1.compute(7)\nlet events = trace.events\n");
    assert_eq!(
        run_project_ints("deepstackraise", &source, &["first", "second", "events"]),
        // Layers 1..=catching exit normally; layers below the catcher never
        // exit because the raise skips them.
        vec![Some(99), Some(99), Some(2 * (layers + catching) as i64)],
    );
}

#[test]
fn proxy_of_delivers_calls_to_the_interceptor() {
    let source = r#"
from universe.proxy import Proxy
from universe.callable.dispatch import CallSite, Intercept, Intercepted, Invocation

class Target {
  init Self() {}
  compute(_ value: Int) -> Int { value + 1 }
}
class Gate {
  mut _calls: Int
  init Self() { _calls = 0 }
  note() -> Unit { _calls = _calls + 1 }
  calls -> Int { _calls }
}
impl<S> Intercept<S> for Gate {
  intercept<Site, Arm>(around inv: Invocation<S, Site, Arm>) -> Arm::Result
    where Site |= CallSite<S>, Arm |= Intercepted<S>
  {
    self.note()
    inv.proceed()
  }
}
let gate = Gate()
let proxy = Proxy(of: Target(), via: gate)
let result = proxy.compute(7)
let calls = gate.calls
"#;
    let scratch = tempfile::tempdir().expect("temporary project");
    let project = crate::modules_package_chain_support::package(
        scratch.path(),
        "proxyinterception",
        &[],
        &[(".telos", "expose .main\n"), ("main.telos", source)],
    );
    let program = ProgramCompiler::compile_entry_selection(EntrySelection::Project(project)).expect("proxy project compiles");
    let mut vm = vm_support::universe_vm();
    vm.run_compiled(&program).expect("proxy project executes");
    let module = vm.module_registry.get(&program.entry).expect("entry module").object;
    let result = vm.get_or_intern("result");
    let calls = vm.get_or_intern("calls");
    assert_eq!(vm.heap.module(module).get(result).and_then(|value| value.as_int()), Some(8));
    assert_eq!(vm.heap.module(module).get(calls).and_then(|value| value.as_int()), Some(1));
}

#[test]
fn proceed_is_repeatable_and_reselects_a_more_specific_target_arm() {
    let source = r#"
base class A {}
class A1 is A {}

class Target {
  init Self() {}
  compute(_ value: A) -> Int { 1 }
  compute(_ value: A1) -> Int { 2 }
}

let target = Target()
let broad = A()
let narrow = A1()
"#;
    let scratch = tempfile::tempdir().expect("temporary project");
    let project =
        crate::modules_package_chain_support::package(scratch.path(), "proceedreselect", &[], &[(".telos", "expose .main\n"), ("main.telos", source)]);
    let program = ProgramCompiler::compile_entry_selection(EntrySelection::Project(project)).expect("Proceed reselection fixture compiles");
    let mut vm = vm_support::universe_vm();
    vm.run_compiled(&program).expect("Proceed reselection fixture executes");
    let module = vm.module_registry.get(&program.entry).expect("entry module").object;

    let binding = |vm: &mut telos_core::vm::VM, name: &str| {
        let symbol = vm.get_or_intern(name);
        vm.heap.module(module).get(symbol).unwrap_or_else(|| panic!("missing fixture binding {name}"))
    };
    let target = binding(&mut vm, "target");
    let broad = binding(&mut vm, "broad");
    let narrow = binding(&mut vm, "narrow");
    let surface = telos_core::typing::reify::runtime_type_of_value(&mut vm, target);
    let selector = vm.get_or_intern("compute(_)");

    let capture = |vm: &mut telos_core::vm::VM, argument: Value| {
        vm.capture_intercepted_call(InterceptionRequest {
            target,
            selector,
            arguments: vec![argument],
            type_arguments: Some(Vec::new()),
            surface,
            source_site: None,
            caller_environment: RuntimeTypeEnvironmentId::EMPTY,
            transform: None,
            access_class: None,
            access_origin: Default::default(),
            site_viewer_module: None,
        })
        .expect("VM captures selected route arm")
    };

    let broad_invocation = capture(&mut vm, broad);
    let narrow_invocation = capture(&mut vm, narrow);
    let arguments_selector = vm.get_or_intern("arguments");
    let broad_arguments = vm.send_dynamic(broad_invocation, arguments_selector, &[]).expect("broad Invocation arguments");
    let narrow_arguments = vm
        .send_dynamic(narrow_invocation, arguments_selector, &[])
        .expect("narrow Invocation arguments");

    let proceed = vm.capture_proceed(broad_invocation).expect("VM-created Proceed");
    let call_with = vm.get_or_intern("call(with)");

    assert_eq!(
        vm.send_dynamic(proceed, call_with, &[broad_arguments])
            .expect("Proceed with original broad arguments")
            .as_int(),
        Some(1),
        "the captured broad arm remains a valid target-send contract"
    );
    assert_eq!(
        vm.send_dynamic(proceed, call_with, &[narrow_arguments])
            .expect("Proceed reselects with narrower arguments")
            .as_int(),
        Some(2),
        "a fresh Proceed send may select a more-specific target arm"
    );
    assert_eq!(
        vm.send_dynamic(proceed, call_with, &[narrow_arguments])
            .expect("Proceed is repeatable")
            .as_int(),
        Some(2),
        "Proceed is not one-shot and re-runs target selection on each activation"
    );
}

#[test]
fn forward_to_explicit_target_does_not_borrow_hidden_target_private_authority() {
    let source = r#"
class Vault {
  init Self() {}
  private secret -> Int = 42
}

let hidden = Vault()
let alternate = Vault()
"#;
    let scratch = tempfile::tempdir().expect("temporary project");
    let project =
        crate::modules_package_chain_support::package(scratch.path(), "forwardauthority", &[], &[(".telos", "expose .main\n"), ("main.telos", source)]);
    let program = ProgramCompiler::compile_entry_selection(EntrySelection::Project(project)).expect("forward authority fixture compiles");
    let mut vm = vm_support::universe_vm();
    vm.run_compiled(&program).expect("forward authority fixture executes");
    let module = vm.module_registry.get(&program.entry).expect("entry module").object;

    let binding = |vm: &mut telos_core::vm::VM, name: &str| {
        let symbol = vm.get_or_intern(name);
        vm.heap.module(module).get(symbol).unwrap_or_else(|| panic!("missing fixture binding {name}"))
    };
    let hidden = binding(&mut vm, "hidden");
    let alternate = binding(&mut vm, "alternate");
    let secret = vm.get_or_intern("secret");

    let direct_error = vm
        .send_dynamic(alternate, secret, &[])
        .expect_err("top-level code must not enter Vault.private secret");
    assert!(
        format!("{direct_error:?}").contains("member.private_access"),
        "fixture must fail specifically at private access: {direct_error:?}"
    );

    let surface = telos_core::typing::reify::runtime_type_of_value(&mut vm, hidden);
    let invocation = vm
        .capture_intercepted_call(InterceptionRequest {
            target: hidden,
            selector: secret,
            arguments: Vec::new(),
            type_arguments: Some(Vec::new()),
            surface,
            source_site: None,
            caller_environment: RuntimeTypeEnvironmentId::EMPTY,
            transform: None,
            access_class: Some(hidden.class(&vm)),
            access_origin: Default::default(),
            site_viewer_module: None,
        })
        .expect("creator-private authority may capture the hidden target operation");

    let proceed_selector = vm.get_or_intern("proceed()");
    assert_eq!(
        vm.send_dynamic(invocation, proceed_selector, &[])
            .expect("proceed retains bounded hidden-target authority")
            .as_int(),
        Some(42)
    );

    let forward = vm.get_or_intern("forward(to)");
    let error = vm
        .send_dynamic(invocation, forward, &[alternate])
        .expect_err("explicit forwarding must not spend hidden-target creator authority");
    assert!(
        format!("{error:?}").contains("member.private_access"),
        "forward must fail at explicit-target authority, not surface or selector shape: {error:?}"
    );
}

fn assert_invocation_membership(vm: &mut telos_core::vm::VM, module: telos_core::heap::ObjRef) {
    let target_symbol = vm.get_or_intern("target");
    let handler_symbol = vm.get_or_intern("handler");
    let target = vm.heap.module(module).get(target_symbol).expect("target");
    let handler = vm.heap.module(module).get(handler_symbol).expect("handler");
    let surface = telos_core::typing::reify::runtime_type_of_value(vm, target);
    let int_type = vm.runtime_typing_context.overlay.type_ref(RuntimeOverlayTypeNode::Nominal {
        class: vm.universe.classes.int_class,
    });
    let bool_type = vm.runtime_typing_context.overlay.type_ref(RuntimeOverlayTypeNode::Nominal {
        class: vm.universe.classes.bool_class,
    });
    let pack = vm.runtime_typing_context.overlay.type_ref(RuntimeOverlayTypeNode::Pack(Box::new([
        RuntimeTupleElement { label: None, ty: int_type },
        RuntimeTupleElement {
            label: Some("debug".into()),
            ty: bool_type,
        },
    ])));
    let message = telos_semantic::caller_contract::message_declaration();
    let message_class = vm.data_registry.behavior_class_for_declaration(&message).expect("Message declaration");
    let message_type = vm
        .runtime_typing_context
        .overlay
        .type_ref(RuntimeOverlayTypeNode::Nominal { class: message_class });
    let selector_decl = telos_semantic::core_surface::universe_declaration(telos_native_meta::UniverseKey::Selector);
    let selector_class = vm.data_registry.behavior_class_for_declaration(&selector_decl).expect("Selector declaration");
    let selector_type = vm
        .runtime_typing_context
        .overlay
        .type_ref(RuntimeOverlayTypeNode::Nominal { class: selector_class });
    let message_type = vm.runtime_typing_context.overlay.type_ref(RuntimeOverlayTypeNode::Applied {
        origin: message_type,
        arguments: Box::new([
            RuntimeStaticArgument::Term(selector_type),
            RuntimeStaticArgument::Term(pack),
            RuntimeStaticArgument::Term(int_type),
        ]),
    });
    let contract = Arc::new(DataConstructionLoweringSpec {
        constructor: telos_semantic::identity::DataConstructorId::new(message),
        exact_type: None,
        type_recipe: RuntimeTypeRecipe::Closed(message_type),
        layout: telos_core::product::ProductLayoutSpec::empty(),
        argument_to_component: Box::new([]),
        component_to_logical: Box::new([]),
    });
    let selector = vm.get_or_intern("compute(_,debug)");
    let request = InterceptionRequest {
        target,
        selector,
        arguments: vec![Value::int(7), Value::bool(false)],
        type_arguments: Some(Vec::new()),
        surface,
        site_viewer_module: None,
        source_site: Some(telos_core::chunk::ExecutableSendSite::Checked {
            caller_surface: None,
            caller_contract: Arc::new(telos_core::chunk::CheckedCallSiteSpec {
                message_construction: contract,
                arguments: RuntimeTypeRecipe::Closed(pack),
                result: RuntimeTypeRecipe::Closed(int_type),
            }),
        }),
        caller_environment: RuntimeTypeEnvironmentId::EMPTY,
        transform: None,
        access_class: None,
        access_origin: Default::default(),
    };

    // TI-AUTH-06: a real VM-created Invocation does not expose its retained
    // target, selected-arm key, raw call state, or captured authority through
    // guessed ordinary selectors.
    let invocation = vm.capture_intercepted_call(request.clone()).expect("VM-created Invocation");
    // A send without a row in a chunk whose rows are authoritative (a
    // schema-10 artifact prototype) is never trusted as a proven site.
    let mut unrecorded = request.clone();
    unrecorded.source_site = Some(telos_core::chunk::ExecutableSendSite::Unrecorded);
    let error = vm.capture_intercepted_call(unrecorded).expect_err("an unrecorded site fails closed");
    assert!(
        format!("{error:?}").contains("interception send site has no recorded boundary row"),
        "{error:?}"
    );
    for name in [
        "target",
        "interceptor",
        "call",
        "siteKey",
        "armKey",
        "accessClass",
        "accessOrigin",
        "rawCall",
        "rawTarget",
    ] {
        let guessed = vm.get_or_intern(name);
        assert!(vm.send_dynamic(invocation, guessed, &[]).is_err(), "Invocation unexpectedly exposed #{name}");
    }

    // TI-AUTH-05: reflecting the exact runtime type of an Invocation must
    // fail closed while runtime CallKey has no canonical public descriptor.
    // Descriptive reflection may later gain a CallKeyDescriptor, but this test
    // must then be replaced by a no-capability-strengthening inverse check.
    let invocation_type = telos_core::typing::reify::runtime_type_of_value(vm, invocation);
    match reify_runtime_type(vm, invocation_type) {
        Err(MaterializeError::UnsupportedRuntimeType(message)) => assert!(
            message.contains("runtime call keys have no canonical TypeDescriptor case"),
            "unexpected CallKey reflection rejection: {message}"
        ),
        other => panic!("Invocation type reflection unexpectedly materialized CallKey authority: {other:?}"),
    }

    // TI-AUTH-08: identity/GC observation may keep a capability alive, but it
    // must not expose the retained target, selected Arm, or authority state.
    let proceed = vm.capture_proceed(invocation).expect("VM-created Proceed");

    // TI-AUTH-01/02: ordinary class-side construction cannot mint either
    // native-representation capability. Primary construction is ordinary
    // class-object call() dispatch; the generic allocator must reject these
    // classes because only the VM may create their payloads/type indices.
    let call0 = vm.get_or_intern("call()");
    for capability in [invocation, proceed] {
        let class = capability.class(vm);
        assert!(vm.heap.class(class).native_repr, "interception capability class must reject generic allocation");
        assert!(
            vm.send_dynamic(Value::obj(class), call0, &[]).is_err(),
            "generic class construction unexpectedly minted interception capability"
        );
    }

    let invocation_id = invocation.as_obj().expect("Invocation object identity");
    let proceed_id = proceed.as_obj().expect("Proceed object identity");
    vm.push_root_for_test(invocation);
    vm.push_root_for_test(proceed);
    vm.force_gc();
    assert!(vm.heap.try_get(invocation_id).is_some());
    assert!(vm.heap.try_get(proceed_id).is_some());
    for capability in [invocation, proceed] {
        for name in ["target", "rawCall", "siteKey", "armKey", "accessOrigin"] {
            let guessed = vm.get_or_intern(name);
            assert!(
                vm.send_dynamic(capability, guessed, &[]).is_err(),
                "capability unexpectedly exposed #{name} after GC"
            );
        }
    }
    vm.pop_root_for_test();
    vm.pop_root_for_test();

    // Delivery goes through the generated proxy's live proven handler send;
    // no Rust caller can deliver by selector text (PROXY-NO-TEXT-FALLBACK).
    drop(request);
    let proxied_symbol = vm.get_or_intern("proxied");
    // Without a source creation site there is no compiler-certified handler
    // evidence, and package artifacts cannot carry it yet; the source-free
    // run stops after the capability checks above.
    let Some(proxied) = vm.heap.module(module).get(proxied_symbol) else {
        return;
    };
    let compute = vm.get_or_intern("compute(_,debug)");
    assert_eq!(
        vm.send_dynamic(proxied, compute, &[Value::int(7), Value::bool(false)])
            .expect("Invocation handler executes")
            .as_int(),
        Some(8)
    );
    for name in ["argumentsMatch", "argumentsReject", "resultMatch", "resultReject"] {
        let selector = vm.get_or_intern(name);
        assert_eq!(
            vm.send_dynamic(handler, selector, &[]).expect("membership observation").as_bool(),
            Some(true),
            "{name}"
        );
    }
}

/// CAP-CLOSED / CAP-DYNAMIC-CONFINED / CAP-NO-RECOVER: an attenuated
/// capability forwards exactly the protocol's entries and never hands back the
/// target (G-U1).
#[test]
fn capability_attenuate_confines_target_to_protocol() {
    let source = r#"
from universe.proxy import Capability

protocol Reader {
  read() -> Int
}
class File {
  mut _data: Int
  init Self() { _data = 7 }
  read() -> Int { _data }
  write(_ n: Int) -> Unit { _data = n }
}
let file = File()
let cap = Capability.attenuate<Reader, File>(file)
let readOk = cap.read() == 7
let isFile = cap is File
let leaked: Dynamic = cap
let wrote = (|| { leaked.write(99) }).attempt().isErr
let untouched = file.read() == 7
"#;
    let scratch = tempfile::tempdir().expect("temporary project");
    let project = crate::modules_package_chain_support::package(
        scratch.path(),
        "capabilityattenuation",
        &[],
        &[(".telos", "expose .main\n"), ("main.telos", source)],
    );
    let program = ProgramCompiler::compile_entry_selection(EntrySelection::Project(project)).expect("attenuation project compiles");
    let mut vm = vm_support::universe_vm();
    vm.run_compiled(&program).expect("attenuation project executes");
    let module = vm.module_registry.get(&program.entry).expect("entry module").object;
    let flag = |vm: &mut telos_core::vm::VM, name: &str| {
        let symbol = vm.get_or_intern(name);
        vm.heap.module(module).get(symbol).and_then(|value| value.as_bool())
    };
    assert_eq!(flag(&mut vm, "isFile"), Some(false), "capability must not be the target nominal");
    assert_eq!(flag(&mut vm, "wrote"), Some(true), "omitted selector must be unreachable through Dynamic");
    assert_eq!(flag(&mut vm, "readOk"), Some(true), "protocol entry must forward");
    assert_eq!(flag(&mut vm, "untouched"), Some(true), "target must be untouched");
}

/// Compiles `source` as the entry module of a one-package project. The
/// returned directory holds the project and must outlive execution.
fn compile_capability_project(name: &str, source: &str) -> (tempfile::TempDir, Result<telos_core::modules::compile::CompiledProgram, String>) {
    let scratch = tempfile::tempdir().expect("temporary project");
    let project = crate::modules_package_chain_support::package(scratch.path(), name, &[], &[(".telos", "expose .main\n"), ("main.telos", source)]);
    let program = ProgramCompiler::compile_entry_selection(EntrySelection::Project(project)).map_err(|error| format!("{error:?}"));
    (scratch, program)
}

/// PROXY-TARGET-NOT-DYNAMIC: attenuating or proxying a target whose static
/// type is `Dynamic` is a compile error, with or without explicit generics.
#[test]
fn capability_attenuate_rejects_dynamic_target() {
    for creation in [
        "Capability.attenuate<Reader>(target)",
        "Capability.attenuate<Reader, Dynamic>(target)",
        "Proxy(of: target, via: Gate())",
        "Proxy<Reader>(of: target, via: Gate())",
    ] {
        let source = format!(
            r#"
from universe.proxy import Capability, Proxy
from universe.callable.dispatch import CallSite, Intercept, Intercepted, Invocation

protocol Reader {{
  read() -> Int
}}
class File {{
  init Self() {{}}
  read() -> Int {{ 7 }}
}}
class Gate {{
  init Self() {{}}
}}
impl<S> Intercept<S> for Gate {{
  intercept<Site, Arm>(around inv: Invocation<S, Site, Arm>) -> Arm::Result
    where Site |= CallSite<S>, Arm |= Intercepted<S>
  {{
    inv.proceed()
  }}
}}
class Confiner {{
  Self.confine(_ target: Dynamic) -> Unit {{
    let cap = {creation}
  }}
}}
"#
        );
        let error = compile_capability_project("capabilitydynamic", &source)
            .1
            .expect_err("Dynamic proxy target must not compile");
        assert!(error.contains("type.proxy.target_dynamic"), "{creation}: {error}");
    }
}

/// CAP-ROOT-LOCAL: a reserved root selector named by the protocol never
/// receives a forwarding stub, so it acts on the capability, not the target.
#[test]
fn capability_attenuate_keeps_reserved_root_selectors_local() {
    let source = r#"
from universe.proxy import Capability

protocol Named {
  toString -> String
  read() -> Int
}
class File {
  mut _data: Int
  init Self() { _data = 7 }
  toString -> String { "secret-file" }
  read() -> Int { _data }
}
let file = File()
let cap = Capability.attenuate<Named, File>(file)
let readOk = cap.read() == 7
let rootLocal = cap.toString != "secret-file"
"#;
    let (_scratch, program) = compile_capability_project("capabilityreserved", source);
    let program = program.expect("reserved-selector project compiles");
    let mut vm = vm_support::universe_vm();
    vm.run_compiled(&program).expect("reserved-selector project executes");
    let module = vm.module_registry.get(&program.entry).expect("entry module").object;
    for name in ["readOk", "rootLocal"] {
        let symbol = vm.get_or_intern(name);
        assert_eq!(vm.heap.module(module).get(symbol).and_then(|value| value.as_bool()), Some(true), "{name}");
    }
}

/// Attenuation permits surplus selectors, but never a missing or incompatible
/// required route. A failed coverage proof must be a compile-time error.
#[test]
fn capability_attenuate_rejects_unsatisfied_protocol() {
    for (name, members) in [
        ("missing", "write(_ n: Int) -> Unit {}"),
        ("incompatible", "read() -> String { \"not an integer\" }"),
    ] {
        let source = format!(
            r#"
from universe.proxy import Capability

protocol Reader {{
  read() -> Int
}}
class File {{
  init Self() {{}}
  {members}
}}
let cap = Capability.attenuate<Reader, File>(File())
"#
        );
        let error = compile_capability_project("capabilityunsatisfied", &source)
            .1
            .expect_err("target must cover every required protocol entry");
        assert!(error.contains("type.generic.constraint_unsatisfied"), "{name}: {error}");
    }
}

/// Coverage ignores optional entries, even if the target has an incompatible
/// operation at that selector. No optional stub is synthesized.
#[test]
fn capability_attenuate_omits_optional_entries() {
    let source = r#"
from universe.proxy import Capability
protocol Reader {
  read() -> Int
  optional flush() -> Unit
}
class File {
  init Self() {}
  read() -> Int { 7 }
  flush() -> Int { 99 }
}
let cap = Capability.attenuate<Reader, File>(File())
let result = cap.read()
let erased: Dynamic = cap
let omitted = (|| { erased.flush() }).attempt().isErr
"#;
    let (_scratch, program) = compile_capability_project("capabilityoptional", source);
    let program = program.expect("optional entry does not constrain coverage");
    let mut vm = vm_support::universe_vm();
    vm.run_compiled(&program).expect("attenuation executes");
    let module = vm.module_registry.get(&program.entry).expect("entry module").object;
    let result = vm.get_or_intern("result");
    let omitted = vm.get_or_intern("omitted");
    assert_eq!(vm.heap.module(module).get(result).and_then(|v| v.as_int()), Some(7));
    assert_eq!(vm.heap.module(module).get(omitted).and_then(|v| v.as_bool()), Some(true));
}

/// Explicit open coverage must not change ordinary closed-surface exactness.
#[test]
fn capability_attenuate_does_not_relax_ordinary_subtyping() {
    let source = r#"
protocol Reader {
  read() -> Int
}
class File {
  init Self() {}
  read() -> Int { 7 }
  write(_ n: Int) -> Unit {}
}
class Check {
  Self.exact<P, T>(_ value: T) -> Unit
    where T::Surface <: P::Surface
  {}
}
Check.exact<Reader, File>(File())
"#;
    let error = compile_capability_project("capabilityexactsubtyping", source)
        .1
        .expect_err("ordinary closed-surface subtyping must reject surplus selectors");
    assert!(error.contains("type.generic.constraint_unsatisfied"), "{error}");
}

/// CAP-CLOSED: a generic wrapper cannot forward the attenuation surface `P`,
/// because its selector set is not fixed at the creating call.
#[test]
fn capability_attenuate_rejects_generic_wrapper_surface() {
    let source = r#"
from universe.proxy import Capability
from universe.callable.dispatch import Protocol

class Facets {
  Self.facet<P, T>(_ target: T) -> P::Closed
    where P |= Protocol, T::Surface <: P::Requirements::Open
  {
    Capability.attenuate<P, T>(target)
  }
}
"#;
    let error = compile_capability_project("capabilitywrapper", source)
        .1
        .expect_err("generic attenuation wrapper must not compile");
    assert!(error.contains("type.proxy.attenuation_surface_not_ground"), "{error}");
    assert!(error.contains("a generic wrapper cannot forward `S`"), "{error}");
}

/// Runs `source` as a one-package project and returns the named module
/// integer bindings.
fn run_project_ints(name: &str, source: &str, bindings: &[&str]) -> Vec<Option<i64>> {
    let (_scratch, program) = compile_capability_project(name, source);
    let program = program.expect("project compiles");
    let mut vm = vm_support::universe_vm();
    // The human traceback renderer panics on Universe frames loaded without
    // source text; JSON keeps a failing run's error readable.
    vm.trace_format_json = true;
    vm.run_compiled(&program).expect("project executes");
    let module = vm.module_registry.get(&program.entry).expect("entry module").object;
    bindings
        .iter()
        .map(|binding| {
            let symbol = vm.get_or_intern(binding);
            vm.heap.module(module).get(symbol).and_then(|value| value.as_int())
        })
        .collect()
}

/// PROXY-FINAL-MEDIATED: finality limits inheritance only, so a final target
/// entry reaches the interceptor exactly like a non-final one.
#[test]
fn proxy_of_mediates_final_target_entries() {
    let source = r#"
from universe.proxy import Proxy
from universe.callable.dispatch import CallSite, Intercept, Intercepted, Invocation

class Target {
  init Self() {}
  compute(_ value: Int) -> Int { value + 1 }
  final audit() -> Int { 3 }
}
class Gate {
  mut _calls: Int
  init Self() { _calls = 0 }
  note() -> Unit { _calls = _calls + 1 }
  calls -> Int { _calls }
}
impl<S> Intercept<S> for Gate {
  intercept<Site, Arm>(around inv: Invocation<S, Site, Arm>) -> Arm::Result
    where Site |= CallSite<S>, Arm |= Intercepted<S>
  {
    self.note()
    inv.proceed()
  }
}
let gate = Gate()
let proxy = Proxy(of: Target(), via: gate)
let audited = proxy.audit()
let calls = gate.calls
"#;
    assert_eq!(run_project_ints("proxyfinal", source, &["audited", "calls"]), vec![Some(3), Some(1)]);
}

/// PROXY-SHAPE-FROM-S: the stub shape is the promised surface `S`, never the
/// target's method dictionary, so a target-only selector gets no stub.
#[test]
fn proxy_of_shape_follows_static_surface() {
    let source = r#"
from universe.proxy import Proxy
from universe.callable.dispatch import CallSite, Intercept, Intercepted, Invocation

protocol Reader {
  read() -> Int; ...
}
class File {
  mut _data: Int
  init Self() { _data = 7 }
  read() -> Int { _data }
  write(_ n: Int) -> Unit { _data = n }
}
class Gate {
  mut _calls: Int
  init Self() { _calls = 0 }
  note() -> Unit { _calls = _calls + 1 }
  calls -> Int { _calls }
}
impl<S> Intercept<S> for Gate {
  intercept<Site, Arm>(around inv: Invocation<S, Site, Arm>) -> Arm::Result
    where Site |= CallSite<S>, Arm |= Intercepted<S>
  {
    self.note()
    inv.proceed()
  }
}
let file = File()
let gate = Gate()
let proxy = Proxy<Reader>(of: file, via: gate)
let read = proxy.read()
let leaked: Dynamic = proxy
let wrote = (|| { leaked.write(99) }).attempt().isErr
let untouched = file.read()
let calls = gate.calls
let missed = if wrote { 1 } else { 0 }
"#;
    assert_eq!(
        run_project_ints("proxyshape", source, &["read", "untouched", "calls", "missed"]),
        vec![Some(7), Some(7), Some(1), Some(1)]
    );
}

/// A target's wider same-selector domain is not proxy authority. The
/// rejected dynamic call must never reach the interceptor or the target.
#[test]
fn proxy_structural_source_rejects_wider_target_argument_domain() {
    let source = r#"
from universe.proxy import Proxy
from universe.callable.dispatch import CallSite, Intercept, Intercepted, Invocation

protocol Parser {
  parse(_ value: Int) -> Int; ...
}
class GeneralParser {
  init Self() {}
  parse(_ value: Int | String) -> Int { 7 }
}
class Gate {
  mut _calls: Int
  init Self() { _calls = 0 }
  note() -> Unit { _calls = _calls + 1 }
  calls -> Int { _calls }
}
impl<S> Intercept<S> for Gate {
  intercept<Site, Arm>(around inv: Invocation<S, Site, Arm>) -> Arm::Result
    where Site |= CallSite<S>, Arm |= Intercepted<S>
  {
    self.note()
    inv.proceed()
  }
}
let gate = Gate()
let proxy = Proxy<Parser>(of: GeneralParser(), via: gate)
let good = proxy.parse(42)
// A Dynamic annotation alone can retain the receiver's flow-refined type.
// Cross an actual dynamic-return boundary so the negative send reaches the VM.
class OpaqueParser {
  Self.pass(_ value: Dynamic) -> Dynamic { value }
}
let erased = OpaqueParser.pass(proxy)
let denied = (|| { erased.parse(OpaqueParser.pass("outside")) }).attempt().isErr
let rejected = if denied { 1 } else { 0 }
let calls = gate.calls
"#;
    assert_eq!(
        run_project_ints("proxysourcedomain", source, &["good", "rejected", "calls"]),
        vec![Some(7), Some(1), Some(1)],
        "the target's wider callable domain must not expand source proxy authority",
    );
}

/// REP-07.6-E: a positional source owns the selector domain even when
/// the target captures both lanes. Checked calls must preserve raw operands.
#[test]
fn symbolic_positional_proxy_preserves_source_and_raw_arguments() {
    let source = r#"
from universe.proxy import Proxy
from universe.callable.dispatch import CallSite, Intercept, Intercepted, Invocation

protocol Collector {
  collect(*items: Int) -> Int
  format(_ head: Int, *items: Int, mode flag: Bool) -> Int
  ...
}
class Broad {
  mut _calls: Int
  init Self() { _calls = 0 }
  calls -> Int { _calls }
  collect(***items: Any) -> Int {
    _calls = _calls + 1
    items.positionalSize * 10 + items.labeledSize
  }
  format(_ head: Int, ***items: Any) -> Int {
    _calls = _calls + 1
    head * 100 + items.positionalSize * 10 + items.labeledSize
  }
}
class Gate {
  mut _calls: Int
  init Self() { _calls = 0 }
  note() -> Unit { _calls = _calls + 1 }
  calls -> Int { _calls }
}
impl<S> Intercept<S> for Gate {
  intercept<Site, Arm>(around inv: Invocation<S, Site, Arm>) -> Arm::Result
    where Site |= CallSite<S>, Arm |= Intercepted<S>
  {
    self.note()
    inv.proceed()
  }
}
class Opaque { Self.pass(_ value: Dynamic) -> Dynamic { value } }
let target = Broad()
let gate = Gate()
let proxy = Proxy<Collector>(of: target, via: gate)
let empty = proxy.collect()
let many = proxy.collect(1, 2, 3)
let erased = Opaque.pass(proxy)
let checked: Int = erased.collect(4, 5)
let fixedEmpty = proxy.format(2, mode: true)
let fixedMany = proxy.format(3, 6, 7, mode: false)
let fixedChecked: Int = erased.format(4, 9, mode: true)
let wrong = (|| { erased.collect(Opaque.pass("outside")) }).attempt().isErr
let label = (|| { erased.collect(extra: 1) }).attempt().isErr
let rejectedValue = if wrong { 1 } else { 0 }
let rejectedLabel = if label { 1 } else { 0 }
let missing = (|| { erased.format(2, 3) }).attempt().isErr
let wrongFixed = (|| { erased.format(2, mode: Opaque.pass(1)) }).attempt().isErr
let rejectedMissing = if missing { 1 } else { 0 }
let rejectedFixed = if wrongFixed { 1 } else { 0 }
let handlerCalls = gate.calls
let targetCalls = target.calls
"#;
    assert_eq!(
        run_project_ints(
            "symbolicposproxy",
            source,
            &[
                "empty",
                "many",
                "checked",
                "fixedEmpty",
                "fixedMany",
                "fixedChecked",
                "rejectedValue",
                "rejectedLabel",
                "rejectedMissing",
                "rejectedFixed",
                "handlerCalls",
                "targetCalls"
            ]
        ),
        vec![
            Some(0),
            Some(30),
            Some(20),
            Some(201),
            Some(321),
            Some(411),
            Some(1),
            Some(1),
            Some(1),
            Some(1),
            Some(6),
            Some(6)
        ],
    );
}

/// An exact source declaration shadows its rest envelope even when the
/// target independently chooses a different executable capture layout.
#[test]
fn symbolic_positional_proxy_exact_shadow_owns_selector() {
    let source = r#"
from universe.proxy import Proxy
from universe.callable.dispatch import CallSite, Intercept, Intercepted, Invocation

protocol Collector {
  collect(*items: Int) -> Int
  collect(_ item: Bool) -> Int
  ...
}
class Broad {
  mut _calls: Int
  init Self() { _calls = 0 }
  calls -> Int { _calls }
  collect(***items: Any) -> Int {
    _calls = _calls + 1
    items.positionalSize * 10 + items.labeledSize
  }
  collect(_ item: Any) -> Int {
    _calls = _calls + 1
    99
  }
}
class Gate {
  mut _calls: Int
  init Self() { _calls = 0 }
  note() -> Unit { _calls = _calls + 1 }
  calls -> Int { _calls }
}
impl<S> Intercept<S> for Gate {
  intercept<Site, Arm>(around inv: Invocation<S, Site, Arm>) -> Arm::Result
    where Site |= CallSite<S>, Arm |= Intercepted<S>
  {
    self.note()
    inv.proceed()
  }
}
class Opaque { Self.pass(_ value: Dynamic) -> Dynamic { value } }
let target = Broad()
let gate = Gate()
let proxy = Proxy<Collector>(of: target, via: gate)
let exact = proxy.collect(true)
let rest = proxy.collect(1, 2)
let erased = Opaque.pass(proxy)
let checked: Int = erased.collect(false)
let invalid = (|| { erased.collect(1) }).attempt().isErr
let rejected = if invalid { 1 } else { 0 }
let handlerCalls = gate.calls
let targetCalls = target.calls
"#;
    assert_eq!(
        run_project_ints(
            "symbolicproxyshadow",
            source,
            &["exact", "rest", "checked", "rejected", "handlerCalls", "targetCalls"]
        ),
        vec![Some(99), Some(20), Some(99), Some(1), Some(3), Some(3)],
    );
}

/// REP-07.6-F: an escaped symbolic continuation preserves the selected
/// source tuple and selector, even when its target accepts arbitrary values.
#[test]
fn symbolic_positional_proxy_replacement_and_escaped_proceed() {
    let source = r#"
from universe.proxy import Proxy
from universe.callable.dispatch import CallSite, Intercept, Intercepted, Invocation

protocol Collector {
  collect(_ head: Int, *items: Int, mode flag: Bool) -> Int
  ...
}
class Broad {
  mut _hits: Int
  init Self() { _hits = 0 }
  hits -> Int { _hits }
  collect(_ head: Int, ***items: Any) -> Int {
    _hits = _hits + 1
    head * 100 + items.positionalSize * 10 + items.labeledSize
  }
}
class Alternate {
  mut _hits: Int
  init Self() { _hits = 0 }
  hits -> Int { _hits }
  collect(_ head: Int, *items: Int, mode flag: Bool) -> Int {
    _hits = _hits + 1
    head * 100
  }
}
class Narrow {
  collect(_ head: Int, *items: String, mode flag: Bool) -> Int { 0 }
}
class Gate {
  mut _saved: Dynamic
  mut _invocation: Dynamic
  mut _arguments: Dynamic
  init Self() {
    _saved = 0
    _invocation = 0
    _arguments = 0
  }
  keep(_ continuation: Dynamic, _ invocation: Dynamic, _ arguments: Dynamic) -> Unit {
    _saved = continuation
    _invocation = invocation
    _arguments = arguments
  }
  replay() -> Dynamic { _saved.call(with: _arguments) }
  replace(_ arguments: Dynamic) -> Dynamic { _saved.call(with: arguments) }
  redirect(_ target: Dynamic, with arguments: Dynamic) -> Dynamic {
    _invocation.forward(to: target, with: arguments)
  }
}
impl<S> Intercept<S> for Gate {
  intercept<Site, Arm>(around inv: Invocation<S, Site, Arm>) -> Arm::Result
    where Site |= CallSite<S>, Arm |= Intercepted<S>
  {
    self.keep(inv.continuation, inv, inv.arguments)
    inv.proceed(with: inv.arguments)
  }
}
let target = Broad()
let alternate = Alternate()
let gate = Gate()
let proxy = Proxy<Collector>(of: target, via: gate)
let first = proxy.collect(2, 7, mode: true)
let replayed: Int = gate.replay()
let replaced: Int = gate.replace(Pack(3, 8, mode: false))
let redirected: Int = gate.redirect(alternate, with: Pack(4, 9, mode: false))
let wrongElement = (|| { gate.replace(Pack(3, "outside", mode: false)) }).attempt().isErr
let wrongFixed = (|| { gate.replace(Pack(3, 8, mode: 1)) }).attempt().isErr
let wrongArity = (|| { gate.replace(Pack(3, mode: true)) }).attempt().isErr
let wrongLabel = (|| { gate.replace(Pack(3, 8, other: true)) }).attempt().isErr
let wrongTarget = (|| { gate.redirect(Narrow(), with: Pack(4, 9, mode: false)) }).attempt().isErr
let wrongForward = (|| { gate.redirect(alternate, with: Pack(4, "outside", mode: false)) }).attempt().isErr
let denied = if wrongElement and wrongFixed and wrongArity and wrongLabel and wrongTarget and wrongForward { 1 } else { 0 }
let targetHits = target.hits
let alternateHits = alternate.hits
"#;
    let (_scratch, program) = compile_capability_project("symbolicproxyproceed", source);
    let program = program.expect("symbolic continuation fixture compiles");
    let mut vm = vm_support::universe_vm();
    vm.trace_format_json = true;
    vm.run_compiled(&program).expect("symbolic continuation fixture executes");
    let module = vm.module_registry.get(&program.entry).expect("entry module").object;
    let actual =
        ["first", "replayed", "replaced", "redirected", "denied", "targetHits", "alternateHits"].map(|name| module_binding(&vm, module, name).as_int());
    assert_eq!(actual, [Some(211), Some(211), Some(311), Some(400), Some(1), Some(3), Some(1)]);
    assert!(vm.interception_state().live_continuation_dependencies() >= 1);
}

/// The checked caller's R is not the selected source arm's R. Report the
/// actual exact caller selector, never the declaration's rest spelling.
#[test]
fn symbolic_positional_proxy_checked_result_preserves_exact_selector() {
    let source = r#"
from universe.proxy import Proxy
from universe.callable.dispatch import CallSite, Intercept, Intercepted, Invocation
from universe.diagnostic.type_error import TypeError

protocol Collector {
  collect(*items: Int) -> Int | String
  ...
}
class Broad {
  collect(***items: Any) -> String { "outside" }
}
class Gate {
  mut _wide: Int
  init Self() { _wide = 0 }
  wide -> Int { _wide }
  mark(_ n: Int) -> Unit { _wide = n }
}
impl<S> Intercept<S> for Gate {
  intercept<Site, Arm>(around inv: Invocation<S, Site, Arm>) -> Arm::Result
    where Site |= CallSite<S>, Arm |= Intercepted<S>
  {
    let text: Any = "text"
    self.mark(if text is Arm::Result then 1 else 0)
    inv.proceed()
  }
}
class Opaque { Self.pass(_ value: Dynamic) -> Dynamic { value } }
let gate = Gate()
let proxy = Proxy<Collector>(of: Broad(), via: gate)
let direct = proxy.collect(1, 2)
let leaked = Opaque.pass(proxy)
let error = (|| { let bad: Int = leaked.collect(1, 2); bad }).on(TypeError) |e| { e }
let wide = gate.wide
"#;
    let (_scratch, program) = compile_capability_project("symbolicproxycheckedresult", source);
    let program = program.expect("symbolic checked result fixture compiles");
    let mut vm = vm_support::universe_vm();
    vm.trace_format_json = true;
    vm.run_compiled(&program).expect("symbolic checked result fixture executes");
    let module = vm.module_registry.get(&program.entry).expect("entry module").object;
    assert_eq!(module_binding(&vm, module, "wide").as_int(), Some(1));
    assert_result_type_error(&vm, module_binding(&vm, module, "error"), "collect(_,_)", "Int", "String");
}

/// REP-07.6-G: the outer symbolic source is narrower than the inner
/// source, which is itself narrower than the complete-rest target.
#[test]
fn symbolic_positional_proxy_stack_preserves_each_layer() {
    let source = r#"
from universe.proxy import Proxy
from universe.callable.dispatch import CallSite, Intercept, Intercepted, Invocation

protocol Outer {
  collect(*items: Int) -> Int
  ...
}
protocol Inner {
  collect(*items: Int | String) -> Int
  ...
}
class Trace {
  mut _value: Int
  init Self() { _value = 0 }
  mark(_ digit: Int) -> Unit { _value = _value * 10 + digit }
  value -> Int { _value }
}
class Target {
  _trace: Trace
  init Self(_ trace: Trace) { _trace = trace }
  collect(***items: Any) -> Int {
    _trace.mark(5)
    items.positionalSize * 10 + items.labeledSize
  }
}
class Gate {
  _trace: Trace
  _enter: Int
  _exit: Int
  init Self(_ trace: Trace, _ enter: Int, _ exit: Int) {
    _trace = trace
    _enter = enter
    _exit = exit
  }
  enter() -> Unit { _trace.mark(_enter) }
  exit() -> Unit { _trace.mark(_exit) }
}
impl<S> Intercept<S> for Gate {
  intercept<Site, Arm>(around inv: Invocation<S, Site, Arm>) -> Arm::Result
    where Site |= CallSite<S>, Arm |= Intercepted<S>
  {
    self.enter()
    let result = inv.proceed()
    self.exit()
    result
  }
}
class Opaque { Self.pass(_ value: Dynamic) -> Dynamic { value } }
let trace = Trace()
let inner = Proxy<Inner>(of: Target(trace), via: Gate(trace, 2, 3))
let outer = Proxy<Outer>(of: inner, via: Gate(trace, 1, 4))
let result = outer.collect(7, 8)
let order = trace.value
let leaked = Opaque.pass(outer)
let denied = (|| { leaked.collect(Opaque.pass("outside")) }).attempt().isErr
let rejected = if denied { 1 } else { 0 }
let unchanged = trace.value
let innerResult = inner.collect("allowed")
let innerOrder = trace.value
"#;
    assert_eq!(
        run_project_ints(
            "symbolicproxystack",
            source,
            &["result", "order", "rejected", "unchanged", "innerResult", "innerOrder"]
        ),
        vec![Some(20), Some(12534), Some(1), Some(12534), Some(10), Some(12534253)],
    );
}

/// REP-07.6-G: a mapped rest declaration preserves the positional domain
/// and maps each source result exactly once. The outer ordinary layer
/// consumes the inner mapped contract, not the hidden target's Int result.
#[test]
fn symbolic_positional_proxy_transform_and_stack() {
    let source = r#"
from universe.proxy import Proxy
from universe.callable.dispatch import CallSite, Intercept, Intercepted, Invocation, TransformSend, Transformation, TransformedSurface, MappedArmOf

type Same<T> = T

class Pair<+T> {
  _first: T
  _second: T
  init Self(_ a: T, _ b: T) {
    _first = a
    _second = b
  }
  first -> T { _first }
  second -> T { _second }
}
protocol Collector {
  collect(*items: Int) -> Int
  ...
}
protocol MappedCollector {
  collect(*items: Int) -> Pair<Int>
  ...
}
protocol MixedCollector {
  collect(*items: Int) -> Int | String
  ...
}
class Target {
  collect(***items: Any) -> Int {
    items.positionalSize * 10 + items.labeledSize
  }
}
class Doubler {}
impl<S> TransformSend<S, Same, Pair> for Doubler {
  transformSend<Site, ExposedArm>(around t: Transformation<S, Same, Pair, Site, ExposedArm>) -> ExposedArm::Result
    where Site |= CallSite<TransformedSurface<S, Same, Pair>>,
          ExposedArm |= Intercepted<TransformedSurface<S, Same, Pair>>,
          ExposedArm |= MappedArmOf<S, Same, Pair>
  {
    let result = t.proceed(with: t.arguments)
    Pair(result, result)
  }
}
class Gate {}
impl<S> Intercept<S> for Gate {
  intercept<Site, Arm>(around inv: Invocation<S, Site, Arm>) -> Arm::Result
    where Site |= CallSite<S>, Arm |= Intercepted<S>
  {
    inv.proceed()
  }
}
let inner = Proxy.transforming<Collector, Target, Same, Pair, Doubler>(of: Target(), via: Doubler())
let direct: Pair<Int> = inner.collect(1, 2)
let directValue = direct.first
let outer = Proxy<MappedCollector>(of: inner, via: Gate())
let stacked = outer.collect(1, 2, 3)
let stackedValue = stacked.second
let nested = Proxy.transforming<MappedCollector, MappedCollector, Same, Pair, Doubler>(of: inner, via: Doubler())
let twice: Pair<Pair<Int>> = nested.collect(1, 2, 3, 4)
let twiceValue = twice.first.second
let mixed = Proxy.transforming<MixedCollector, Target, Same, Pair, Doubler>(of: Target(), via: Doubler())
let mixedDirect: Pair<Int | String> = mixed.collect(1)
"#;
    let (_scratch, program) = compile_capability_project("symbolicproxytransform", source);
    let program = program.expect("symbolic transforming proxy compiles");
    let mut vm = vm_support::universe_vm();
    vm.trace_format_json = true;
    vm.run_compiled(&program).expect("symbolic transforming proxy executes");
    let module = vm.module_registry.get(&program.entry).expect("entry module").object;
    assert_eq!(
        ["directValue", "stackedValue", "twiceValue"].map(|name| module_binding(&vm, module, name).as_int()),
        [Some(20), Some(30), Some(40)]
    );
    // A host send has no compiler-projected exposed Site contract. One
    // source arm returns a union; do not distribute FR over that union.
    let mixed = module_binding(&vm, module, "mixed");
    let collect = vm.get_or_intern("collect(_,_)");
    let first = vm.get_or_intern("first");
    let pair = vm
        .send_dynamic(mixed, collect, &[Value::int(1), Value::int(2)])
        .expect("FR<Int | String> is the unprojected site result");
    assert_eq!(vm.send_dynamic(pair, first, &[]).unwrap().as_int(), Some(20));
}

#[test]
fn symbolic_multi_arm_transforming_proxy_preserves_arm_contracts_layouts_and_stacks() {
    let source = r#"
from universe.proxy import Proxy
from universe.callable.dispatch import CallSite, Intercept, Intercepted, Invocation, TransformSend, Transformation, TransformedSurface, MappedArmOf

type Same<T> = T

base class Animal {
  init Self() {}
  tag -> Int { 10 }
}
class Dog is Animal {
  _tag: Int
  init Self(_ tag: Int) {
    super()
    _tag = tag
  }
  tag -> Int { _tag }
}
class Pair<+T> {
  _first: T
  _second: T
  init Self(_ a: T, _ b: T) {
    _first = a
    _second = b
  }
  first -> T { _first }
  second -> T { _second }
}
class BoxTag<+T> {
  _inner: T
  init Self(_ value: T) { _inner = value }
  value -> T { _inner }
}

base class MultiNominal {
  init Self() {}
  pickExact(_ x: Dog) -> Dog { Dog(0) }
  pickExact(_ x: Animal) -> Animal { Animal() }
  collectPos(_ head: Dog, *items: Int) -> Dog { Dog(0) }
  collectPos(_ head: Animal, *items: Int) -> Animal { Animal() }
  collectLab(kind k: Dog, **items: Int) -> Dog { Dog(0) }
  collectLab(kind k: Animal, **items: Int) -> Animal { Animal() }
  collectSplit(_ head: Dog, *pos: Int, **lab: Int) -> Dog { Dog(0) }
  collectSplit(_ head: Animal, *pos: Int, **lab: Int) -> Animal { Animal() }
  collectAll(_ head: Dog, ***items: Any) -> Dog { Dog(0) }
  collectAll(_ head: Animal, ***items: Any) -> Animal { Animal() }
}
protocol StructSource {
  shadowExact(_ only: Bool) -> Int
  shadowExact(*items: Int) -> Dog
  collectPos(*items: Int) -> Dog
  collectLab(**items: Dog) -> Dog
  collectSplit(*pos: Dog, **lab: Int) -> Dog
  collectAll(***items: Any) -> Dog
  ...
}
protocol ExposedStruct {
  shadowExact(_ only: Bool) -> Pair<Int>
  shadowExact(*items: Int) -> Pair<Dog>
  collectPos(*items: Int) -> Pair<Dog>
  collectLab(**items: Dog) -> Pair<Dog>
  collectSplit(*pos: Dog, **lab: Int) -> Pair<Dog>
  collectAll(***items: Any) -> Pair<Dog>
  ...
}

class LiveTarget is MultiNominal {
  init Self() { super() }
  pickExact(_ x: Animal) -> Dog { Dog(x.tag + 100) }
  collectPos(_ head: Animal, *items: Int) -> Dog {
    Dog(items.positionalSize * 10 + items.labeledSize + 1)
  }
  collectLab(kind k: Animal, **items: Int) -> Dog {
    Dog(items.positionalSize * 10 + items.labeledSize * 10 + 2)
  }
  collectSplit(_ head: Animal, *pos: Int, **lab: Int) -> Dog {
    Dog(pos.positionalSize * 10 + lab.labeledSize + 5)
  }
  collectAll(_ head: Animal, ***items: Any) -> Dog {
    Dog(items.positionalSize * 100 + items.labeledSize)
  }
}

class StructTarget {
  init Self() {}
  shadowExact(_ only: Bool) -> Int {
    if only { return 77 }
    11
  }
  shadowExact(*items: Int) -> Dog {
    Dog(items.positionalSize * 10 + items.labeledSize + 3)
  }
  collectPos(*items: Int) -> Dog {
    Dog(items.positionalSize * 10 + items.labeledSize + 3)
  }
  collectLab(***items: Any) -> Dog {
    Dog(items.positionalSize * 10 + items.labeledSize * 10 + 4)
  }
  collectSplit(*pos: Dog, **lab: Int) -> Dog {
    Dog(pos.positionalSize * 10 + lab.labeledSize)
  }
  collectAll(***items: Any) -> Dog {
    Dog(items.positionalSize * 100 + items.labeledSize)
  }
}

class RepeatDoubler {
  mut _calls: Int
  init Self() { _calls = 0 }
  bump() -> Int {
    _calls = _calls + 1
    _calls
  }
  calls -> Int { _calls }
}
impl<S> TransformSend<S, Same, Pair> for RepeatDoubler {
  transformSend<Site, ExposedArm>(around t: Transformation<S, Same, Pair, Site, ExposedArm>) -> ExposedArm::Result
    where Site |= CallSite<TransformedSurface<S, Same, Pair>>,
          ExposedArm |= Intercepted<TransformedSurface<S, Same, Pair>>,
          ExposedArm |= MappedArmOf<S, Same, Pair>
  {
    self.bump()
    let a = t.proceed(with: t.arguments)
    let b = t.proceed(with: t.arguments)
    Pair(a, b)
  }
}

class Gate {}
impl<S> Intercept<S> for Gate {
  intercept<Site, Arm>(around inv: Invocation<S, Site, Arm>) -> Arm::Result
    where Site |= CallSite<S>, Arm |= Intercepted<S>
  {
    inv.proceed()
  }
}

class Tagger {}
impl<S> TransformSend<S, Same, BoxTag> for Tagger {
  transformSend<Site, ExposedArm>(around t: Transformation<S, Same, BoxTag, Site, ExposedArm>) -> ExposedArm::Result
    where Site |= CallSite<TransformedSurface<S, Same, BoxTag>>,
          ExposedArm |= Intercepted<TransformedSurface<S, Same, BoxTag>>,
          ExposedArm |= MappedArmOf<S, Same, BoxTag>
  {
    BoxTag(t.proceed(with: t.arguments))
  }
}

class Checks {
  init Self() {}
  animalAsDynamic() -> Dynamic {
    Pair(Animal(), Animal())
  }
  checkNarrowDynamic(_ obj: Dynamic) -> Int {
    let pair: Pair<Dog> = obj.collectPos(Animal(), 2)
    pair.first.tag
  }
}

class EvilSiteOnly {}
impl<S> TransformSend<S, Same, Pair> for EvilSiteOnly {
  transformSend<Site, ExposedArm>(around t: Transformation<S, Same, Pair, Site, ExposedArm>) -> ExposedArm::Result
    where Site |= CallSite<TransformedSurface<S, Same, Pair>>,
          ExposedArm |= Intercepted<TransformedSurface<S, Same, Pair>>,
          ExposedArm |= MappedArmOf<S, Same, Pair>
  {
    Checks().animalAsDynamic()
  }
}

let handler = RepeatDoubler()
let target = LiveTarget()
let structTarget = StructTarget()
let mappedNom = Proxy.transforming<MultiNominal::Surface, LiveTarget, Same, Pair, RepeatDoubler>(of: target, via: handler)
let mappedStruct = Proxy.transforming<StructSource, StructTarget, Same, Pair, RepeatDoubler>(of: structTarget, via: handler)

// Nominal multi-arm rest contracts preserve arm-wise Pair<Dog> / Pair<Animal> / Pair<Int>
let exactHit: Pair<Int> = mappedStruct.shadowExact(true)
let exactVal = exactHit.first
let nomExactDog: Pair<Dog> = mappedNom.pickExact(Dog(5))
let nomExactDogVal = nomExactDog.first.tag
let nomExactAnim: Pair<Animal> = mappedNom.pickExact(Animal())
let nomExactAnimVal = nomExactAnim.first.tag
let dogPos: Pair<Dog> = mappedNom.collectPos(Dog(1), 2)
let dogPosVal = dogPos.second.tag
let animPos: Pair<Animal> = mappedNom.collectPos(Animal(), 2, 3)
let animPosVal = animPos.first.tag
let dogLab: Pair<Dog> = mappedNom.collectLab(kind: Dog(1), b: 2)
let dogLabVal = dogLab.first.tag
let dogSplit: Pair<Dog> = mappedNom.collectSplit(Dog(1), 2, k: 9)
let dogSplitVal = dogSplit.first.tag
let allPos: Pair<Animal> = mappedNom.collectAll(Animal(), 2, flag: true)
let allPosVal = allPos.first.tag

// Structural protocol symbolic rest + stacking compositions
let ordOverXform = Proxy<ExposedStruct>(of: mappedStruct, via: Gate())
let ordOverVal = ordOverXform.collectLab(x: Dog(1)).first.tag
let ordBase = Proxy<StructSource>(of: structTarget, via: Gate())
let xformOverOrd = Proxy.transforming<StructSource, StructSource, Same, Pair, RepeatDoubler>(of: ordBase, via: handler)
let xformOverVal = xformOverOrd.shadowExact(false).second
let twoLayer = Proxy.transforming<ExposedStruct, ExposedStruct, Same, BoxTag, Tagger>(of: mappedStruct, via: Tagger())
let twoLayerBox: BoxTag<Pair<Dog>> = twoLayer.collectPos(1, 2)
let twoLayerVal = twoLayerBox.value.first.tag
let evil = Proxy.transforming<MultiNominal::Surface, LiveTarget, Same, Pair, EvilSiteOnly>(of: target, via: EvilSiteOnly())
let sampleDog = Dog(1)
let checks = Checks()
let totalHandlerCalls = handler.calls
"#;
    let (_scratch, program) = compile_capability_project("symbolicmultiarmxform", source);
    let program = program.expect("multi-arm transforming symbolic proxy compiles");
    let mut vm = vm_support::universe_vm();
    vm.run_compiled(&program).expect("multi-arm transforming symbolic proxy executes");
    let module = vm.module_registry.get(&program.entry).expect("entry module").object;
    assert_eq!(
        [
            "exactVal",
            "nomExactDogVal",
            "nomExactAnimVal",
            "dogPosVal",
            "animPosVal",
            "dogLabVal",
            "dogSplitVal",
            "allPosVal",
            "ordOverVal",
            "xformOverVal",
            "twoLayerVal"
        ]
        .map(|name| module_binding(&vm, module, name).as_int()),
        [
            Some(77),
            Some(105),
            Some(110),
            Some(11),
            Some(21),
            Some(12),
            Some(16),
            Some(101),
            Some(14),
            Some(11),
            Some(23)
        ]
    );
    assert!(module_binding(&vm, module, "totalHandlerCalls").as_int().unwrap() >= 11);

    // Exact shadow owns shadowExact(_): Int argument must not fall through to *items rest arm.
    let mapped_nom = module_binding(&vm, module, "mappedNom");
    let mapped_struct = module_binding(&vm, module, "mappedStruct");
    let shadow_one = vm.get_or_intern("shadowExact(_)");
    assert!(
        vm.send_dynamic(mapped_struct, shadow_one, &[Value::int(5)]).is_err(),
        "exact shadow owns shadowExact(_) on structural mapped proxy"
    );

    // Checked dynamic caller expecting narrower Pair<Dog> rejects Animal-arm Pair<Animal> result.
    let checks = module_binding(&vm, module, "checks");
    let check_narrow = vm.get_or_intern("checkNarrowDynamic(_)");
    assert!(
        vm.send_dynamic(checks, check_narrow, &[mapped_nom]).is_err(),
        "checked dynamic caller requiring Pair<Dog> must reject Pair<Animal>"
    );

    // Malicious/dynamic handler returning Site-widened Pair<Animal> is rejected on Dog arm.
    let evil = module_binding(&vm, module, "evil");
    let dog = module_binding(&vm, module, "sampleDog");
    let collect_two = vm.get_or_intern("collectPos(_,_)");
    assert!(
        vm.send_dynamic(evil, collect_two, &[dog, Value::int(2)]).is_err(),
        "handler returning wider Site::Result must not pass Dog Arm::Result boundary"
    );

    // Non-monotone (invariant) FR fails either statically or at proxy creation.
    let non_monotone_src = r#"
from universe.proxy import Proxy
from universe.callable.dispatch import CallSite, Intercepted, TransformSend, Transformation, TransformedSurface, MappedArmOf

type Same<T> = T
class InvBox<T> {
  _v: T
  init Self(_ v: T) { _v = v }
  value -> T { _v }
}
base class Animal { init Self() {} }
class Dog is Animal { init Self() { super() } }
base class MonoBase {
  init Self() {}
  pick(_ head: Dog, *items: Int) -> Dog { Dog() }
  pick(_ head: Animal, *items: Int) -> Animal { Animal() }
}
class MonoImpl is MonoBase {
  init Self() { super() }
  pick(_ head: Animal, *items: Int) -> Dog { Dog() }
}
class Mapper {}
impl<S> TransformSend<S, Same, InvBox> for Mapper {
  transformSend<Site, ExposedArm>(around t: Transformation<S, Same, InvBox, Site, ExposedArm>) -> ExposedArm::Result
    where Site |= CallSite<TransformedSurface<S, Same, InvBox>>,
          ExposedArm |= Intercepted<TransformedSurface<S, Same, InvBox>>,
          ExposedArm |= MappedArmOf<S, Same, InvBox>
  {
    InvBox(t.proceed(with: t.arguments))
  }
}
let bad = Proxy.transforming<MonoBase::Surface, MonoImpl, Same, InvBox, Mapper>(of: MonoImpl(), via: Mapper())
"#;
    let (_s2, compiled_bad) = compile_capability_project("nonmonotone", non_monotone_src);
    if let Ok(prog) = compiled_bad {
        let mut vm2 = vm_support::universe_vm();
        assert!(vm2.run_compiled(&prog).is_err(), "non-monotone FR must fail at proxy creation");
    }

    // Incompatible outer source fails either statically or at proxy creation.
    let bad_stack_src = r#"
from universe.proxy import Proxy
from universe.callable.dispatch import CallSite, Intercept, Intercepted, Invocation, TransformSend, Transformation, TransformedSurface, MappedArmOf

type Same<T> = T
class Pair<+T> { _a: T; init Self(_ a: T) { _a = a } }
protocol Inner { collect(*items: Int) -> Int; ... }
protocol WrongOuter { collect(*items: Int) -> Int; ... }
class Impl { collect(*items: Int) -> Int { 1 } }
class Wrap {}
impl<S> TransformSend<S, Same, Pair> for Wrap {
  transformSend<Site, ExposedArm>(around t: Transformation<S, Same, Pair, Site, ExposedArm>) -> ExposedArm::Result
    where Site |= CallSite<TransformedSurface<S, Same, Pair>>,
          ExposedArm |= Intercepted<TransformedSurface<S, Same, Pair>>,
          ExposedArm |= MappedArmOf<S, Same, Pair>
  {
    Pair(t.proceed(with: t.arguments))
  }
}
class Gate {}
impl<S> Intercept<S> for Gate {
  intercept<Site, Arm>(around inv: Invocation<S, Site, Arm>) -> Arm::Result
    where Site |= CallSite<S>, Arm |= Intercepted<S>
  { inv.proceed() }
}
let inner = Proxy.transforming<Inner, Impl, Same, Pair, Wrap>(of: Impl(), via: Wrap())
let bad = Proxy<WrongOuter>(of: inner, via: Gate())
"#;
    let (_s3, compiled_bad_stack) = compile_capability_project("badstack", bad_stack_src);
    if let Ok(prog) = compiled_bad_stack {
        let mut vm3 = vm_support::universe_vm();
        assert!(vm3.run_compiled(&prog).is_err(), "incompatible outer source over transforming proxy must fail");
    }
}

/// REP-07.6-H.1 / H.2: Generic source authority (method-local generics with
/// nominal RouteHead `source_binders`, receiver-specialized generic classes and
/// protocols, inherited generic owners, and structural targets matching
/// `Container<Int>::Surface`).
#[test]
fn symbolic_generic_source_authority_and_receiver_specialization() {
    let source = r#"
from universe.proxy import Proxy
from universe.diagnostic.type_error import TypeError
from universe.callable.dispatch import CallSite, Intercept, Intercepted, Invocation, TransformSend, Transformation, TransformedSurface, MappedArmOf

type Same<T> = T
class Boxed<+T> {
  _v: T
  init Self(_ v: T) { _v = v }
  value -> T { _v }
}

base class Animal {
  init Self() {}
}
class Dog is Animal {
  init Self() { super() }
}

base class Container<T> {
  _seed: T
  init Self(_ seed: T) { _seed = seed }
  wrap(_ head: T) -> T { head }
  collect(*items: T) -> Int { items.positionalSize }
  pick(_ k: Dog) -> T { _seed }
  pick(_ k: Animal) -> Any { _seed }
}
type BoxProto<T> = Container<T>::Surface
base class SubContainer<A, B> is Container<B> {
  init Self(_ seed: B) { super(seed) }
  firstPair(_ a: A, _ b: B) -> B { b }
}
class MyIntAdapter {
  init Self() {}
  wrap(_ head: Int) -> Int {
    let hundred: Int = 100
    head + hundred
  }
  addBias(_ count: Int) -> Int {
    let thirty: Int = 30
    count + thirty
  }
  collect(*items: Int) -> Int {
    self.addBias(items.positionalSize)
  }
  pick(_ k: Dog) -> Int { 205 }
  pick(_ k: Animal) -> Any { 0 }
}
class DualSubAdapter<B, A> is SubContainer<B, A> {
  init Self(_ seed: A) { super(seed) }
  wrap(_ head: A) -> A { head }
  collect(*items: Any) -> Int {
    let baseScore: Int = 200
    baseScore + items.positionalSize + items.labeledSize
  }
  firstPair(_ a: B, _ b: A) -> A { b }
}

base class PolySource {
  init Self() {}
  id<X>(_ x: X) -> X { x }
  collectPoly<X>(_ head: Int, *items: X) -> Int { head + items.positionalSize + items.labeledSize }
}
class PolyImpl is PolySource {
  init Self() { super() }
  id<Y>(_ x: Y) -> Y { x }
  collectPoly<Y>(_ head: Int, *items: Y) -> Int {
    let bias: Int = 50
    head + bias + items.positionalSize + items.labeledSize
  }
}

class Gate {
  mut _calls: Int
  init Self() { _calls = 0 }
  bump() -> Int { _calls = _calls + 1; _calls }
  calls -> Int { _calls }
}
impl<S> Intercept<S> for Gate {
  intercept<Site, Arm>(around inv: Invocation<S, Site, Arm>) -> Arm::Result
    where Site |= CallSite<S>, Arm |= Intercepted<S>
  {
    self.bump()
    inv.proceed()
  }
}

class Boxer {}
impl<S> TransformSend<S, Same, Boxed> for Boxer {
  transformSend<Site, ExposedArm>(around t: Transformation<S, Same, Boxed, Site, ExposedArm>) -> ExposedArm::Result
    where Site |= CallSite<TransformedSurface<S, Same, Boxed>>,
          ExposedArm |= Intercepted<TransformedSurface<S, Same, Boxed>>,
          ExposedArm |= MappedArmOf<S, Same, Boxed>
  {
    Boxed(t.proceed(with: t.arguments))
  }
}

class Wrapper {
  Self.wrapProto<U, T>(_ target: T, via g: Gate) -> BoxProto<U>
    where T <: BoxProto<U>
  {
    Proxy<BoxProto<U>>(of: target, via: g)
  }
}

class BadDyn {
  init Self() {}
  callBadWrap(_ target: Dynamic) -> Int {
    target.wrap("not-an-int")
  }
}

let g = Gate()
let protoDirect: BoxProto<Int> = Proxy<BoxProto<Int>>(of: MyIntAdapter(), via: g)
let protoWrapped: BoxProto<Int> = Wrapper.wrapProto<Int, MyIntAdapter>(MyIntAdapter(), via: g)
let protoDirectVal = protoDirect.wrap(11) + protoDirect.collect(1, 2)
let protoWrapVal = protoWrapped.collect(4, 5, 6)

// Non-inheriting structural adapter matching Container<Int>::Surface (no Container<T> inheritance!)
let containerAdapterProxy = Proxy<Container<Int>::Surface>(of: MyIntAdapter(), via: g)
let containerWrapVal = containerAdapterProxy.wrap(7)
let containerRestVal = containerAdapterProxy.collect(1, 2, 3)
let containerPickDog = containerAdapterProxy.pick(Dog())

// Reversed owner generic positions SubContainer<String, Int>::Surface (A=String, B=Int -> Container<B=Int>)
let subProxy = Proxy<SubContainer<String, Int>::Surface>(of: DualSubAdapter<String, Int>(0), via: g)
let subCollectVal = subProxy.collect(10, 20)
let subMapped = Proxy.transforming<Container<Int>::Surface, MyIntAdapter, Same, Boxed, Boxer>(of: MyIntAdapter(), via: Boxer())
let subMappedVal = subMapped.collect(1, 2).value

// Method-local generic single/rest route (`source_binders` authentication & stacked layer)
let poly = Proxy<PolySource::Surface>(of: PolyImpl(), via: g)
let polyStacked = Proxy<PolySource::Surface>(of: poly, via: g)
let polyIdVal = polyStacked.id<Int>(88)
let polyRestVal = polyStacked.collectPoly<String>(12, "hi", "there")
let polyMapped = Proxy.transforming<PolySource::Surface, PolyImpl, Same, Boxed, Boxer>(of: PolyImpl(), via: Boxer())
let polyMappedVal = polyMapped.collectPoly<Int>(3, 4, 5).value

// Dynamic Checked entry checks receiver-specialized Container<Int> parameter type (`T = Int`).
let dynRejected = (|| { BadDyn().callBadWrap(containerAdapterProxy) }).on(TypeError) |_| { 1 }
let gateCalls = g.calls
"#;
    let (_scratch, program) = compile_capability_project("symbolicgenericsource", source);
    let program = program.expect("generic source authority fixture compiles");
    let mut vm = vm_support::universe_vm();
    vm.run_compiled(&program).expect("generic source authority fixture executes");
    let module = vm.module_registry.get(&program.entry).expect("entry module").object;
    assert_eq!(
        [
            "protoDirectVal",
            "protoWrapVal",
            "containerWrapVal",
            "containerRestVal",
            "containerPickDog",
            "subCollectVal",
            "subMappedVal",
            "polyIdVal",
            "polyRestVal",
            "polyMappedVal",
            "dynRejected",
        ]
        .map(|name| module_binding(&vm, module, name).as_int()),
        [
            Some(143),
            Some(33),
            Some(107),
            Some(33),
            Some(205),
            Some(202),
            Some(32),
            Some(88),
            Some(64),
            Some(55),
            Some(1),
        ]
    );
    assert!(module_binding(&vm, module, "gateCalls").as_int().unwrap() >= 9);
}

/// G.2: Labeled-rest symbolic Proxy over a broader complete-rest target,
/// verifying fixed positional prefix, fixed label, empty/single/multiple
/// captured labels, Dynamic sends, stacking, valid/invalid replacement Packs,
/// and rejection before handler/target entry.
#[test]
fn symbolic_labeled_proxy_preserves_source_and_raw_arguments() {
    let source = r#"
from universe.proxy import Proxy
from universe.selector import Selector
from universe.pack import PositionalPackView, LabeledPackView
from universe.reflect.type_descriptor import TypeDescriptor
from universe.callable.dispatch import CallSite, Intercept, Intercepted, Invocation

protocol LabeledCollector {
  collect(_ head: Int, mode flag: Bool, **items: Int) -> Int
  ...
}
class Broad {
  mut _calls: Int
  init Self() { _calls = 0 }
  calls -> Int { _calls }
  secret(_ value: Int) -> Int {
    _calls = _calls + 1
    value
  }
  sumPos(_ view: PositionalPackView<Dynamic>) -> Int {
    match view {
      PositionalPackView::Empty => 0
      PositionalPackView::Entry(v, rest) => {
        let head = if v is Int { v } else { 0 }
        head + self.sumPos(rest.positionalView)
      }
    }
  }
  sumLab(_ view: LabeledPackView<Dynamic>) -> Int {
    match view {
      LabeledPackView::Empty => 0
      LabeledPackView::Entry(label, v, rest) => {
        let term = if label == #mode and v is Bool {
          if v { 1000 } else { 0 }
        } else {
          if v is Int { v } else { 0 }
        }
        term + self.sumLab(rest.labeledView)
      }
    }
  }
  collect(***items: Any) -> Int {
    _calls = _calls + 1
    items.positionalSize * 10000 + items.labeledSize * 100 + self.sumPos(items.positionalView) + self.sumLab(items.labeledView)
  }
}
class Gate {
  mut _calls: Int
  mut _saved: Dynamic
  init Self() {
    _calls = 0
    _saved = 0
  }
  note(_ continuation: Dynamic) -> Unit {
    _calls = _calls + 1
    _saved = continuation
  }
  calls -> Int { _calls }
  replace(_ arguments: Dynamic) -> Dynamic { _saved.call(with: arguments) }
}
impl<S> Intercept<S> for Gate {
  intercept<Site, Arm>(around inv: Invocation<S, Site, Arm>) -> Arm::Result
    where Site |= CallSite<S>, Arm |= Intercepted<S>
  {
    self.note(inv.continuation)
    inv.proceed()
  }
}
class Opaque { Self.pass(_ value: Dynamic) -> Dynamic { value } }

let target = Broad()
let innerGate = Gate()
let outerGate = Gate()
let proxy = Proxy<LabeledCollector>(of: target, via: innerGate)

let emptyCapture = proxy.collect(3, mode: true)
let oneLabel = proxy.collect(4, mode: false, alpha: 7)
let multiLabel = proxy.collect(5, mode: true, alpha: 10, beta: 20)
let erased = Opaque.pass(proxy)
let checkedDynamic: Int = erased.collect(6, mode: true, gamma: 8)

let stacked = Proxy<LabeledCollector>(of: proxy, via: outerGate)
let stackedResult = stacked.collect(2, mode: false, x: 9)

// Valid replacement Pack matching the multiLabel invocation (`collect(_,mode,alpha,beta)`).
let primeReplace = proxy.collect(1, mode: false, alpha: 1, beta: 2)
let replacedOk: Int = innerGate.replace(Pack(9, mode: true, alpha: 4, beta: 5))

let innerAfterPositive = innerGate.calls
let outerAfterPositive = outerGate.calls
let targetAfterPositive = target.calls

// Negative matrix: all rejections must leave handler and target counts unchanged.
let rejExtraPos = (|| { erased.collect(1, 2, mode: true) }).attempt().isErr
let rejMissingFixed = (|| { erased.collect(1, alpha: 2) }).attempt().isErr
let rejWrongFixedType = (|| { erased.collect(1, mode: Opaque.pass(1)) }).attempt().isErr
let rejWrongCapturedType = (|| { erased.collect(1, mode: true, alpha: Opaque.pass("bad")) }).attempt().isErr
let rejTargetOnly = (|| { erased.secret(1) }).attempt().isErr
let rejBadReplLabel = (|| { innerGate.replace(Pack(9, mode: true, wrong: 4, beta: 5)) }).attempt().isErr
let rejMisorderedRepl = (|| { innerGate.replace(Pack(9, mode: true, beta: 5, alpha: 4)) }).attempt().isErr

let rejectedAll = if rejExtraPos and rejMissingFixed and rejWrongFixedType and rejWrongCapturedType and rejTargetOnly and rejBadReplLabel and rejMisorderedRepl { 1 } else { 0 }
let innerAfterNegative = innerGate.calls
let outerAfterNegative = outerGate.calls
let targetAfterNegative = target.calls

// Subsequent valid invocation remains operational.
let postRecovery = proxy.collect(7, mode: false, tail: 3)
"#;
    assert_eq!(
        run_project_ints(
            "symboliclabeledproxy",
            source,
            &[
                "emptyCapture",
                "oneLabel",
                "multiLabel",
                "checkedDynamic",
                "stackedResult",
                "replacedOk",
                "innerAfterPositive",
                "outerAfterPositive",
                "targetAfterPositive",
                "rejectedAll",
                "innerAfterNegative",
                "outerAfterNegative",
                "targetAfterNegative",
                "postRecovery",
            ],
        ),
        vec![
            Some(11103),
            Some(10211),
            Some(11335),
            Some(11214),
            Some(10211),
            Some(11318),
            Some(6),
            Some(1),
            Some(7),
            Some(1),
            Some(6),
            Some(1),
            Some(7),
            Some(10210),
        ],
    );
}

/// G.3: Split and complete-rest symbolic proxies across compatible source/target
/// physical layouts (Labeled->Labeled, Split->Split, Split->Complete,
/// Complete->Complete, Complete->Split), exercising all four both-lane capture
/// combinations plus fixed prefixes, Dynamic sends, and replacement Packs.
#[test]
fn symbolic_split_and_complete_proxy_cross_layout_execution() {
    let source = r#"
from universe.proxy import Proxy
from universe.selector import Selector
from universe.pack import PositionalPackView, LabeledPackView
from universe.reflect.type_descriptor import TypeDescriptor
from universe.callable.dispatch import CallSite, Intercept, Intercepted, Invocation

protocol LabeledOnlySource {
  collect(**items: Int) -> Int
  ...
}
protocol SplitSource {
  collect(*pos: Int, **lab: String) -> Int
  format(_ head: Int, *pos: Int, mode flag: Bool, **lab: Int) -> Int
  ...
}
protocol CompleteSource {
  collect(***items: Int) -> Int
  format(_ head: Int, mode flag: Bool, ***items: Int) -> Int
  ...
}

class PackHelper {
  Self.sumPosInts(_ view: PositionalPackView<Dynamic>) -> Int {
    match view {
      PositionalPackView::Empty => 0
      PositionalPackView::Entry(v, rest) => {
        let head = if v is Int { v } else { 0 }
        head + PackHelper.sumPosInts(rest.positionalView)
      }
    }
  }
  Self.sumLabInts(_ view: LabeledPackView<Dynamic>) -> Int {
    match view {
      LabeledPackView::Empty => 0
      LabeledPackView::Entry(label, v, rest) => {
        let term = if label == #mode and v is Bool {
          if v { 1000 } else { 0 }
        } else {
          if v is Int { v } else { 0 }
        }
        term + PackHelper.sumLabInts(rest.labeledView)
      }
    }
  }
  Self.sumLabScored(_ view: LabeledPackView<Dynamic>) -> Int {
    match view {
      LabeledPackView::Empty => 0
      LabeledPackView::Entry(label, v, rest) => {
        let term = if label == #mode and v is Bool {
          if v { 1000 } else { 0 }
        } else {
          if v is Int { v } else { 0 }
        }
        100 + term + PackHelper.sumLabScored(rest.labeledView)
      }
    }
  }
  Self.sumLabStrSizes(_ view: LabeledPackView<Dynamic>) -> Int {
    match view {
      LabeledPackView::Empty => 0
      LabeledPackView::Entry(_, v, rest) => {
        let len = if v is String { v.size } else { 0 }
        len + PackHelper.sumLabStrSizes(rest.labeledView)
      }
    }
  }
}

class LabeledTarget {
  mut _calls: Int
  init Self() { _calls = 0 }
  calls -> Int { _calls }
  collect(**items: Any) -> Int {
    _calls = _calls + 1
    PackHelper.sumLabScored(items.labeledView)
  }
}

class SplitTarget {
  mut _calls: Int
  init Self() { _calls = 0 }
  calls -> Int { _calls }
  collect(*pos: Any, **lab: Any) -> Int {
    _calls = _calls + 1
    pos.positionalSize * 10000 + lab.labeledSize * 100 + PackHelper.sumPosInts(pos.positionalView) + PackHelper.sumLabStrSizes(lab.labeledView) + PackHelper.sumLabInts(lab.labeledView)
  }
  format(_ head: Int, *pos: Any, mode flag: Bool, **lab: Any) -> Int {
    _calls = _calls + 1
    head * 100000 + pos.positionalSize * 10000 + lab.labeledSize * 100 + (if flag { 1000 } else { 0 }) + PackHelper.sumPosInts(pos.positionalView) + PackHelper.sumLabInts(lab.labeledView)
  }
}

class CompleteTarget {
  mut _calls: Int
  init Self() { _calls = 0 }
  calls -> Int { _calls }
  collect(***items: Any) -> Int {
    _calls = _calls + 1
    items.positionalSize * 10000 + items.labeledSize * 100 + PackHelper.sumPosInts(items.positionalView) + PackHelper.sumLabStrSizes(items.labeledView) + PackHelper.sumLabInts(items.labeledView)
  }
  format(_ head: Int, mode flag: Bool, ***items: Any) -> Int {
    _calls = _calls + 1
    head * 100000 + items.positionalSize * 10000 + items.labeledSize * 100 + (if flag { 1000 } else { 0 }) + PackHelper.sumPosInts(items.positionalView) + PackHelper.sumLabInts(items.labeledView)
  }
}

class Gate {
  mut _calls: Int
  mut _saved: Dynamic
  init Self() {
    _calls = 0
    _saved = 0
  }
  note(_ continuation: Dynamic) -> Unit {
    _calls = _calls + 1
    _saved = continuation
  }
  calls -> Int { _calls }
  replace(_ arguments: Dynamic) -> Dynamic { _saved.call(with: arguments) }
}
impl<S> Intercept<S> for Gate {
  intercept<Site, Arm>(around inv: Invocation<S, Site, Arm>) -> Arm::Result
    where Site |= CallSite<S>, Arm |= Intercepted<S>
  {
    self.note(inv.continuation)
    inv.proceed()
  }
}
class Opaque { Self.pass(_ value: Dynamic) -> Dynamic { value } }

// 1) Labeled -> Labeled
let labTarget = LabeledTarget()
let labGate = Gate()
let labProxy = Proxy<LabeledOnlySource>(of: labTarget, via: labGate)
let labEmpty = labProxy.collect()
let labTwo = labProxy.collect(a: 3, b: 4)

// 2) Split -> Split (all 4 capture combinations + prefixed format)
let splitTarget = SplitTarget()
let splitGate = Gate()
let splitProxy = Proxy<SplitSource>(of: splitTarget, via: splitGate)
let s00 = splitProxy.collect()
let s10 = splitProxy.collect(3, 4)
let s01 = splitProxy.collect(tag: "hi", key: "abc")
let s11 = splitProxy.collect(5, tag: "ok", key: "z")
let splitFmt = splitProxy.format(2, 3, 4, mode: true, k: 7)

// 3) Split -> Complete (all 4 capture combinations + prefixed format)
let completeForSplit = CompleteTarget()
let splitCompleteGate = Gate()
let scProxy = Proxy<SplitSource>(of: completeForSplit, via: splitCompleteGate)
let sc00 = scProxy.collect()
let sc10 = scProxy.collect(3, 4)
let sc01 = scProxy.collect(tag: "hi", key: "abc")
let sc11 = scProxy.collect(5, tag: "ok", key: "z")
let scFmt = scProxy.format(2, 3, 4, mode: true, k: 7)

// 4) Complete -> Complete (all 4 capture combinations + prefixed format + Dynamic + replacement)
let completeTarget = CompleteTarget()
let completeGate = Gate()
let ccProxy = Proxy<CompleteSource>(of: completeTarget, via: completeGate)
let cc00 = ccProxy.collect()
let cc10 = ccProxy.collect(3, 4)
let cc01 = ccProxy.collect(a: 6, b: 7)
let cc11 = ccProxy.collect(5, a: 8, b: 9)
let ccFmt = ccProxy.format(2, 3, 4, mode: true, k: 7)
let ccErased = Opaque.pass(ccProxy)
let ccDynamic: Int = ccErased.collect(1, 2, x: 4)
let ccRepl: Int = completeGate.replace(Pack(6, 7, x: 8))

// 5) Complete -> Split (all 4 capture combinations, contracts prove coverage)
let splitForComplete = SplitTarget()
let csGate = Gate()
let csProxy = Proxy<CompleteSource>(of: splitForComplete, via: csGate)
let cs00 = csProxy.collect()
let cs10 = csProxy.collect(3, 4)
let cs01 = csProxy.collect(a: 6, b: 7)
let cs11 = csProxy.collect(5, a: 8, b: 9)

// Negative rejections on Split & Complete proxies must not enter handlers or targets.
let scErased = Opaque.pass(scProxy)
let rejSplitPos = (|| { scErased.collect(Opaque.pass("bad"), tag: "ok") }).attempt().isErr
let rejSplitLab = (|| { scErased.collect(1, tag: Opaque.pass(9)) }).attempt().isErr
let rejCompletePos = (|| { ccErased.collect(Opaque.pass("bad"), a: 1) }).attempt().isErr
let rejCompleteLab = (|| { ccErased.collect(1, a: Opaque.pass("bad")) }).attempt().isErr
let rejMissingMode = (|| { scErased.format(2, 3, k: 7) }).attempt().isErr
let rejNegativeAll = if rejSplitPos and rejSplitLab and rejCompletePos and rejCompleteLab and rejMissingMode { 1 } else { 0 }

let labCalls = labGate.calls
let splitCalls = splitGate.calls
let scCalls = splitCompleteGate.calls
let ccCalls = completeGate.calls
let csCalls = csGate.calls
let ccTargetCalls = completeTarget.calls
let scTargetCalls = completeForSplit.calls
"#;
    assert_eq!(
        run_project_ints(
            "symbolicsplitcomplete",
            source,
            &[
                "labEmpty",
                "labTwo",
                "s00",
                "s10",
                "s01",
                "s11",
                "splitFmt",
                "sc00",
                "sc10",
                "sc01",
                "sc11",
                "scFmt",
                "cc00",
                "cc10",
                "cc01",
                "cc11",
                "ccFmt",
                "ccDynamic",
                "ccRepl",
                "cs00",
                "cs10",
                "cs01",
                "cs11",
                "rejNegativeAll",
                "labCalls",
                "splitCalls",
                "scCalls",
                "ccCalls",
                "csCalls",
                "ccTargetCalls",
                "scTargetCalls",
            ],
        ),
        vec![
            Some(0),
            Some(207),
            Some(0),
            Some(20007),
            Some(205),
            Some(10208),
            Some(221114),
            Some(0),
            Some(20007),
            Some(205),
            Some(10208),
            Some(221114),
            Some(0),
            Some(20007),
            Some(213),
            Some(10222),
            Some(221114),
            Some(20107),
            Some(20121),
            Some(0),
            Some(20007),
            Some(213),
            Some(10222),
            Some(1),
            Some(2),
            Some(5),
            Some(5),
            Some(6),
            Some(4),
            Some(7),
            Some(5),
        ],
    );
}

/// G.4: Whole-Pack lane contracts (`R::Lane`) publish their declaration
/// envelope while confining calls, Dynamic dispatch, `methodFor`, and
/// `surface.resolve` to each arm's effective domain across all 7 categories
/// (empty, finite positional, finite labeled, open positional, open labeled,
/// complete, and Element-vs-Lane contrast).
#[test]
fn symbolic_whole_pack_proxy_enforces_effective_domains_and_lane_roles() {
    let source = r#"
from universe.proxy import Proxy
from universe.selector import Selector
from universe.pack import PositionalPackView, LabeledPackView
from universe.reflect.type_descriptor import TypeDescriptor
from universe.callable.dispatch import CallSite, Intercept, Intercepted, Invocation

protocol EmptyPackSource {
  empty(*items: *Pack<>) -> Int
  ...
}
protocol FinitePosSource {
  pair(*items: *Pack<Int, String>) -> Int
  ...
}
protocol FiniteLabSource {
  named(**items: **Pack<a: Int, b: String>) -> Int
  ...
}
protocol OpenPosSource {
  openPos(_ head: Int, *items: *Pack<*: String>) -> Int
  ...
}
protocol OpenLabSource {
  openLab(head: Int, **items: **Pack<**: String>) -> Int
  ...
}
protocol CompletePackSource {
  full(_ head: Int, mode flag: Bool, ***items: ***Pack<***: Int>) -> Int
  ...
}
protocol ElementVsLaneSource {
  asElement(*items: Pack<Int, String>) -> Int
  asLane(*items: *Pack<Int, String>) -> Int
  ...
}

class PackEval {
  Self.scorePos(_ view: PositionalPackView<Dynamic>) -> Int {
    match view {
      PositionalPackView::Empty => 0
      PositionalPackView::Entry(v, rest) => {
        let term = if v is Int {
          v
        } else if v is String {
          v.size * 10
        } else if v is Pack<Int, String> {
          let p: Pack<Int, String> = v
          1000
        } else {
          99999
        }
        100 + term + PackEval.scorePos(rest.positionalView)
      }
    }
  }
  Self.scoreLab(_ view: LabeledPackView<Dynamic>) -> Int {
    match view {
      LabeledPackView::Empty => 0
      LabeledPackView::Entry(label, v, rest) => {
        let term = if label == #mode and v is Bool {
          if v { 500 } else { 0 }
        } else if v is Int {
          v
        } else if v is String {
          v.size * 10
        } else {
          99999
        }
        100 + term + PackEval.scoreLab(rest.labeledView)
      }
    }
  }
}

class WideTarget {
  mut _calls: Int
  init Self() { _calls = 0 }
  calls -> Int { _calls }
  empty(*items: Any) -> Int {
    _calls = _calls + 1
    7 + PackEval.scorePos(items.positionalView)
  }
  pair(*items: Any) -> Int {
    _calls = _calls + 1
    PackEval.scorePos(items.positionalView)
  }
  named(**items: Any) -> Int {
    _calls = _calls + 1
    PackEval.scoreLab(items.labeledView)
  }
  openPos(*items: Any) -> Int {
    _calls = _calls + 1
    PackEval.scorePos(items.positionalView)
  }
  openLab(**items: Any) -> Int {
    _calls = _calls + 1
    PackEval.scoreLab(items.labeledView)
  }
  full(***items: Any) -> Int {
    _calls = _calls + 1
    PackEval.scorePos(items.positionalView) * 1000 + PackEval.scoreLab(items.labeledView)
  }
  asElement(*items: Any) -> Int {
    _calls = _calls + 1
    PackEval.scorePos(items.positionalView)
  }
  asLane(*items: Any) -> Int {
    _calls = _calls + 1
    PackEval.scorePos(items.positionalView)
  }
}

class CounterGate {
  mut _hits: Int
  init Self() { _hits = 0 }
  hits -> Int { _hits }
  recordHit() -> Unit { _hits = _hits + 1 }
}
impl<S> Intercept<S> for CounterGate {
  intercept<Site, Arm>(around inv: Invocation<S, Site, Arm>) -> Arm::Result
    where Site |= CallSite<S>, Arm |= Intercepted<S>
  {
    self.recordHit()
    inv.proceed()
  }
}

class Opaque { Self.pass(_ value: Dynamic) -> Dynamic { value } }

let target = WideTarget()
let gate = CounterGate()

let pEmpty: EmptyPackSource = Proxy<EmptyPackSource>(of: target, via: gate)
let pPos: FinitePosSource = Proxy<FinitePosSource>(of: target, via: gate)
let pLab: FiniteLabSource = Proxy<FiniteLabSource>(of: target, via: gate)
let pOpenPos: OpenPosSource = Proxy<OpenPosSource>(of: target, via: gate)
let pOpenLab: OpenLabSource = Proxy<OpenLabSource>(of: target, via: gate)
let pComplete: CompletePackSource = Proxy<CompletePackSource>(of: target, via: gate)
let pContrast: ElementVsLaneSource = Proxy<ElementVsLaneSource>(of: target, via: gate)

// Positive calls across all 7 whole-Pack categories
let okEmpty = pEmpty.empty()
let okPos = pPos.pair(4, "abc")
let okLab = pLab.named(a: 5, b: "hi")
let okOpenPos0 = pOpenPos.openPos(3)
let okOpenPos2 = pOpenPos.openPos(3, "a", "bc")
let okOpenLab0 = pOpenLab.openLab(head: 8)
let okOpenLab2 = pOpenLab.openLab(head: 8, x: "z", y: "yy")
let okFull0 = pComplete.full(2, mode: true)
let okFull2 = pComplete.full(2, 11, mode: false, extra: 7)
let okElem0 = pContrast.asElement()
let okElem2 = pContrast.asElement(Pack(1, "x"), Pack(2, "yy"))
let okLane = pContrast.asLane(6, "abcd")

let hitsAfterPositives = gate.hits
let callsAfterPositives = target.calls

// Reflective & methodFor confinement to effective domains
let mfEmptyOk = if pEmpty.methodFor(Selector.parse("empty()").unwrap).isSome { 1 } else { 0 }
let mfEmptyBad = if pEmpty.methodFor(Selector.parse("empty(_)").unwrap).isSome { 1 } else { 0 }
let mfPosOk = if pPos.methodFor(Selector.parse("pair(_,_)").unwrap).isSome { 1 } else { 0 }
let mfPosBad = if pPos.methodFor(Selector.parse("pair(_)").unwrap).isSome { 1 } else { 0 }
let mfLabOk = if pLab.methodFor(Selector.parse("named(a,b)").unwrap).isSome { 1 } else { 0 }
let mfLabBad = if pLab.methodFor(Selector.parse("named(b,a)").unwrap).isSome { 1 } else { 0 }
let srPosOk = if TypeDescriptor.reflect<FinitePosSource>().surface(viewedFrom: __module__).resolve(Selector.parse("pair(_,_)").unwrap).isSome { 1 } else { 0 }
let srPosBad = if TypeDescriptor.reflect<FinitePosSource>().surface(viewedFrom: __module__).resolve(Selector.parse("pair(_,_,_)").unwrap).isSome { 1 } else { 0 }
let srFullBad = if TypeDescriptor.reflect<CompletePackSource>().surface(viewedFrom: __module__).resolve(Selector.parse("full(_)").unwrap).isSome { 1 } else { 0 }

let dEmpty = Opaque.pass(pEmpty)
let dPos = Opaque.pass(pPos)
let dLab = Opaque.pass(pLab)
let dOpenPos = Opaque.pass(pOpenPos)
let dOpenLab = Opaque.pass(pOpenLab)
let dFull = Opaque.pass(pComplete)
let dContrast = Opaque.pass(pContrast)

// Dynamic positive calls
let dynPos: Int = dPos.pair(4, "abc")
let dynFull: Int = dFull.full(2, mode: true)
let hitsAfterDyn = gate.hits - hitsAfterPositives
let callsAfterDyn = target.calls - callsAfterPositives

// Negative rejections before handler/target entry
let rejEmpty1 = if (|| { dEmpty.empty(1) }).attempt().isErr { 1 } else { 0 }
let rejPos0 = if (|| { dPos.pair() }).attempt().isErr { 1 } else { 0 }
let rejPos1 = if (|| { dPos.pair(1) }).attempt().isErr { 1 } else { 0 }
let rejPos3 = if (|| { dPos.pair(1, "a", 2) }).attempt().isErr { 1 } else { 0 }
let rejPosBadTy = if (|| { dPos.pair(1, 2) }).attempt().isErr { 1 } else { 0 }
let rejLabOrder = if (|| { dLab.named(b: "hi", a: 5) }).attempt().isErr { 1 } else { 0 }
let rejLabExtra = if (|| { dLab.named(a: 5, b: "hi", c: 1) }).attempt().isErr { 1 } else { 0 }
let rejOpenPos0 = if (|| { dOpenPos.openPos() }).attempt().isErr { 1 } else { 0 }
let rejOpenPosTail = if (|| { dOpenPos.openPos(3, 9) }).attempt().isErr { 1 } else { 0 }
let rejOpenLabHead = if (|| { dOpenLab.openLab(head: "bad") }).attempt().isErr { 1 } else { 0 }
let rejOpenLabTail = if (|| { dOpenLab.openLab(head: 8, k: 9) }).attempt().isErr { 1 } else { 0 }
let rejFullNoMode = if (|| { dFull.full(2) }).attempt().isErr { 1 } else { 0 }
let rejFullPosTail = if (|| { dFull.full(2, "bad", mode: true) }).attempt().isErr { 1 } else { 0 }
let rejFullLabTail = if (|| { dFull.full(2, mode: true, k: "bad") }).attempt().isErr { 1 } else { 0 }
let rejElemFlat = if (|| { dContrast.asElement(1, "x") }).attempt().isErr { 1 } else { 0 }
let rejLaneNested = if (|| { dContrast.asLane(Pack(1, "x")) }).attempt().isErr { 1 } else { 0 }

let hitsAfterNegatives = gate.hits - hitsAfterPositives - hitsAfterDyn
let callsAfterNegatives = target.calls - callsAfterPositives - callsAfterDyn
"#;
    assert_eq!(
        run_project_ints(
            "symbolicwholepack",
            source,
            &[
                "okEmpty",
                "okPos",
                "okLab",
                "okOpenPos0",
                "okOpenPos2",
                "okOpenLab0",
                "okOpenLab2",
                "okFull0",
                "okFull2",
                "okElem0",
                "okElem2",
                "okLane",
                "hitsAfterPositives",
                "callsAfterPositives",
                "mfEmptyOk",
                "mfEmptyBad",
                "mfPosOk",
                "mfPosBad",
                "mfLabOk",
                "mfLabBad",
                "srPosOk",
                "srPosBad",
                "srFullBad",
                "dynPos",
                "dynFull",
                "hitsAfterDyn",
                "callsAfterDyn",
                "rejEmpty1",
                "rejPos0",
                "rejPos1",
                "rejPos3",
                "rejPosBadTy",
                "rejLabOrder",
                "rejLabExtra",
                "rejOpenPos0",
                "rejOpenPosTail",
                "rejOpenLabHead",
                "rejOpenLabTail",
                "rejFullNoMode",
                "rejFullPosTail",
                "rejFullLabTail",
                "rejElemFlat",
                "rejLaneNested",
                "hitsAfterNegatives",
                "callsAfterNegatives",
            ],
        ),
        vec![
            Some(7),      // okEmpty
            Some(234),    // okPos: (100+4) + (100+30)
            Some(225),    // okLab: (100+5) + (100+20)
            Some(103),    // okOpenPos0: (100+3)
            Some(333),    // okOpenPos2: (100+3) + (100+10) + (100+20)
            Some(108),    // okOpenLab0: (100+8)
            Some(338),    // okOpenLab2: (100+8) + (100+10) + (100+20)
            Some(102600), // okFull0: (100+2)*1000 + (100+500)
            Some(213207), // okFull2: ((100+2)+(100+11))*1000 + (100+0)+(100+7) = 213000 + 207
            Some(0),      // okElem0
            Some(2200),   // okElem2: 2 * (100 + 1000)
            Some(246),    // okLane: (100+6) + (100+40)
            Some(12),     // hitsAfterPositives
            Some(12),     // callsAfterPositives
            Some(1),      // mfEmptyOk
            Some(0),      // mfEmptyBad
            Some(1),      // mfPosOk
            Some(0),      // mfPosBad
            Some(1),      // mfLabOk
            Some(0),      // mfLabBad
            Some(1),      // srPosOk
            Some(0),      // srPosBad
            Some(0),      // srFullBad
            Some(234),    // dynPos
            Some(102600), // dynFull
            Some(2),      // hitsAfterDyn
            Some(2),      // callsAfterDyn
            Some(1),      // rejEmpty1
            Some(1),      // rejPos0
            Some(1),      // rejPos1
            Some(1),      // rejPos3
            Some(1),      // rejPosBadTy
            Some(1),      // rejLabOrder
            Some(1),      // rejLabExtra
            Some(1),      // rejOpenPos0
            Some(1),      // rejOpenPosTail
            Some(1),      // rejOpenLabHead
            Some(1),      // rejOpenLabTail
            Some(1),      // rejFullNoMode
            Some(1),      // rejFullPosTail
            Some(1),      // rejFullLabTail
            Some(1),      // rejElemFlat
            Some(1),      // rejLaneNested
            Some(0),      // hitsAfterNegatives
            Some(0),      // callsAfterNegatives
        ],
    );
}

/// REP-07.7: Cross-layout symbolic dispatch + reflection parity + Family
/// acquisition/restriction over ordinary, generic nominal, and transforming proxies.
#[test]
fn symbolic_cross_layout_reflection_and_family_parity() {
    let source = r#"
from universe.proxy import Proxy
from universe.behavior import Behavior
from universe.selector import Selector
from universe.message import Message
from universe.callable.dispatch import CallSite, Intercept, Intercepted, Invocation, TransformSend, Transformation, TransformedSurface, MappedArmOf, Protocol
from universe.callable.family import Family
from universe.reflect.type_descriptor import TypeDescriptor
from universe.reflect.dynamic_route import MethodSelectionDescriptor
from universe.reflect.routes import SurfaceDescriptor, RestSurfaceEntry

type Same<T> = T
class Boxed<+T> {
  _v: T
  init Self(_ v: T) { _v = v }
  value -> T { _v }
}

protocol PosOverSplit {
  emit(_ head: Int, *items: Int) -> Int
  ...
}
protocol LabOverComplete {
  tag(flag: Bool, **items: Int) -> Int
  ...
}
protocol NarrowCollect {
  collect(*items: Int) -> Int
}
protocol BroadCollect {
  collect(***items: Any) -> Int
}

base class BoxContainer<T> {
  init Self() {}
  wrap(_ x: T) -> T { x }
  collect(*items: T) -> Int { items.positionalSize }
}

class CrossTarget {
  mut _calls: Int
  init Self() { _calls = 0 }
  calls -> Int { _calls }
  emit(_ head: Int, *pos: Any, **lab: Any) -> Int {
    _calls = _calls + 1
    head * 100 + pos.positionalSize * 10 + lab.labeledSize
  }
  tag(***items: Any) -> Int {
    _calls = _calls + 1
    items.positionalSize * 100 + items.labeledSize
  }
  wrap(_ x: Int) -> Int {
    _calls = _calls + 1
    x + 50
  }
  collect(***items: Any) -> Int {
    _calls = _calls + 1
    items.positionalSize * 10 + items.labeledSize
  }
}

class Gate {
  mut _hits: Int
  init Self() { _hits = 0 }
  hit() -> Int { _hits = _hits + 1; _hits }
  hits -> Int { _hits }
}
impl<S> Intercept<S> for Gate {
  intercept<Site, Arm>(around inv: Invocation<S, Site, Arm>) -> Arm::Result
    where Site |= CallSite<S>, Arm |= Intercepted<S>
  {
    self.hit()
    inv.proceed()
  }
}

class Boxer {}
impl<S> TransformSend<S, Same, Boxed> for Boxer {
  transformSend<Site, ExposedArm>(around t: Transformation<S, Same, Boxed, Site, ExposedArm>) -> ExposedArm::Result
    where Site |= CallSite<TransformedSurface<S, Same, Boxed>>,
          ExposedArm |= Intercepted<TransformedSurface<S, Same, Boxed>>,
          ExposedArm |= MappedArmOf<S, Same, Boxed>
  {
    Boxed(t.proceed(with: t.arguments))
  }
}

let gate = Gate()
let target = CrossTarget()
let posOverSplit = Proxy<PosOverSplit>(of: target, via: gate)
let labOverComplete = Proxy<LabOverComplete>(of: target, via: gate)
let genericNominal = Proxy<BoxContainer<Int>::Surface>(of: target, via: gate)
let genericMapped = Proxy.transforming<BoxContainer<Int>::Surface, CrossTarget, Same, Boxed, Boxer>(of: target, via: Boxer())

// Cross-layout executions: Pos->Split, Lab->Complete, generic nominal BoxContainer<Int>::Surface
let vPosSplit = posOverSplit.emit(3, 8, 9)
let vLabComp = labOverComplete.tag(flag: true, a: 1, b: 2)
let vNomWrap = genericNominal.wrap(7)
let vNomRest = genericNominal.collect(1, 2, 3, 4)
let vMappedWrap = genericMapped.wrap(9).value

// Reflection parity on receiver-specialized nominal & mapped proxies
let intType = TypeDescriptor.reflect<Int>()
let boxedIntType = TypeDescriptor.reflect<Boxed<Int>>()
let wrapSel = Selector.parse("wrap(_)").unwrap
let collectTwoSel = Selector.parse("collect(_,_)").unwrap
let emitOneSel = Selector.parse("emit(_)").unwrap
let emitBadLabSel = Selector.parse("emit(_,bad:_)").unwrap
let tagBadPosSel = Selector.parse("tag(_,flag:_)").unwrap

class CrossOpaque { Self.erase(_ x: Dynamic) -> Dynamic { x } }

let nomSurf: SurfaceDescriptor = TypeDescriptor(of: genericNominal).surface(viewedFrom: __module__)
let mappedSurf: SurfaceDescriptor = TypeDescriptor(of: genericMapped).surface(viewedFrom: __module__)
let posSurf: SurfaceDescriptor = TypeDescriptor(of: posOverSplit).surface(viewedFrom: __module__)
let labSurf: SurfaceDescriptor = TypeDescriptor(of: labOverComplete).surface(viewedFrom: __module__)

let nomClass: Behavior = CrossOpaque.erase(genericNominal).class
let mappedClass: Behavior = CrossOpaque.erase(genericMapped).class
let nomTable = nomClass.methods
let mappedTable = mappedClass.methods
let nomWrapResolved: MethodSelectionDescriptor = nomTable.resolve(wrapSel, typeArguments: Pack(), for: Pack(intType)).unwrap
let nomCollectResolved: MethodSelectionDescriptor = nomTable.resolve(collectTwoSel, typeArguments: Pack(), for: Pack(intType, intType)).unwrap
let mappedWrapResolved: MethodSelectionDescriptor = mappedTable.resolve(wrapSel, typeArguments: Pack(), for: Pack(intType)).unwrap

let reflNomWrapOk = if nomWrapResolved.signature.result == intType { 1 } else { 0 }
let reflNomCollectOk = if nomCollectResolved.signature.result == intType { 1 } else { 0 }
let reflMappedWrapOk = if mappedWrapResolved.signature.result == boxedIntType { 1 } else { 0 }
let reflNomSurfWrapOk = if nomSurf.resolve(wrapSel).unwrap.entry.routes[0].signature.result == intType { 1 } else { 0 }
let reflMappedSurfWrapOk = if mappedSurf.resolve(wrapSel).unwrap.entry.routes[0].signature.result == boxedIntType { 1 } else { 0 }
let reflPosMissLab = if posSurf.resolve(emitBadLabSel).isNone { 1 } else { 0 }
let reflPosHitOne = if posSurf.resolve(emitOneSel).isSome { 1 } else { 0 }
let reflLabMissPos = if labSurf.resolve(tagBadPosSel).isNone { 1 } else { 0 }

// Reflected DynamicMethod acquisition & invocation on receiver-specialized nominal ProxyStub
let dynWrapMethod = nomClass.acquire(nomWrapResolved.method, for: wrapSel).unwrap
let wrapMsg = Message<Selector, Pack<Int>, Int>(for: wrapSel, with: Pack(12)).unwrap
let vDynWrapInvoke: Int = dynWrapMethod.invoke(wrapMsg, on: genericNominal)

// Family acquisition and restriction over nominal target matched against NarrowCollect
let famTarget: Family<BroadCollect> = &target.collect(...)
let famRestricted = famTarget.restrict<NarrowCollect>()
let vFamRestricted: Int = famRestricted(5, 6)
let famExactWrap = &target.wrap(_)
let vFamNomWrap: Int = famExactWrap(12)

let badFamLabeled = if (|| {
  let dynFam: Dynamic = CrossOpaque.erase(famRestricted)
  dynFam.call(1, mode: true)
}).attempt().isErr { 1 } else { 0 }

let totalHits = gate.hits
let totalCalls = target.calls
"#;
    assert_eq!(
        run_project_ints(
            "symboliccrosslayoutrefl",
            source,
            &[
                "vPosSplit",
                "vLabComp",
                "vNomWrap",
                "vNomRest",
                "vMappedWrap",
                "reflNomWrapOk",
                "reflNomCollectOk",
                "reflMappedWrapOk",
                "reflNomSurfWrapOk",
                "reflMappedSurfWrapOk",
                "reflPosMissLab",
                "reflPosHitOne",
                "reflLabMissPos",
                "vDynWrapInvoke",
                "vFamRestricted",
                "vFamNomWrap",
                "badFamLabeled",
                "totalHits",
                "totalCalls",
            ],
        ),
        [
            Some(320), // emit(3, 8, 9): 3*100 + 2*10 + 0
            Some(3),   // tag(flag: true, a: 1, b: 2): 0*100 + 3
            Some(57),  // wrap(7): 57
            Some(40),  // collect(1,2,3,4): 40
            Some(59),  // mapped.wrap(9).value: 59
            Some(1),   // reflNomWrapOk
            Some(1),   // reflNomCollectOk
            Some(1),   // reflMappedWrapOk
            Some(1),   // reflNomSurfWrapOk
            Some(1),   // reflMappedSurfWrapOk
            Some(1),   // reflPosMissLab
            Some(1),   // reflPosHitOne
            Some(1),   // reflLabMissPos
            Some(62),  // vDynWrapInvoke: wrap(12) -> 62
            Some(20),  // vFamRestricted: collect(5, 6) -> 20
            Some(62),  // vFamNomWrap: wrap(12) -> 62
            Some(1),   // badFamLabeled
            Some(5),   // totalHits (5 gated calls: 4 direct + vDynWrapInvoke)
            Some(8),   // totalCalls (5 gated + vMappedWrap + 2 Family calls)
        ],
    );
}

/// REP-07.7: 16-law negative matrix covering compile-time creation rejections
/// and runtime boundary rejections that fail before entering interceptor/target.
#[test]
fn symbolic_negative_law_matrix_preserves_source_authority_without_entry() {
    let compile_negative_cases: &[(&str, &str)] = &[
        (
            "narrow_target_rest",
            r#"
from universe.proxy import Proxy
from universe.callable.dispatch import CallSite, Intercept, Intercepted, Invocation
protocol Wide { collect(*items: Any) -> Int; ... }
class Narrow { init Self() {} collect(*items: Int) -> Int { items.positionalSize } }
class Gate {}
impl<S> Intercept<S> for Gate {
  intercept<Site, Arm>(around inv: Invocation<S, Site, Arm>) -> Arm::Result
    where Site |= CallSite<S>, Arm |= Intercepted<S> { inv.proceed() }
}
let p = Proxy<Wide>(of: Narrow(), via: Gate())
"#,
        ),
        (
            "missing_exact_shadow",
            r#"
from universe.proxy import Proxy
from universe.callable.dispatch import CallSite, Intercept, Intercepted, Invocation
protocol Shadowed { exactOne(_ x: Int) -> Int; collect(*items: Int) -> Int; ... }
class Incomplete { init Self() {} collect(*items: Int) -> Int { items.positionalSize } }
class Gate {}
impl<S> Intercept<S> for Gate {
  intercept<Site, Arm>(around inv: Invocation<S, Site, Arm>) -> Arm::Result
    where Site |= CallSite<S>, Arm |= Intercepted<S> { inv.proceed() }
}
let p = Proxy<Shadowed>(of: Incomplete(), via: Gate())
"#,
        ),
        (
            "optional_target_masking_required_source",
            r#"
from universe.proxy import Proxy
from universe.callable.dispatch import CallSite, Intercept, Intercepted, Invocation
protocol Req { collect(*items: Int) -> Int; ... }
protocol OptHolder { optional collect(*items: Int) -> Int; ... }
class Gate {}
impl<S> Intercept<S> for Gate {
  intercept<Site, Arm>(around inv: Invocation<S, Site, Arm>) -> Arm::Result
    where Site |= CallSite<S>, Arm |= Intercepted<S> { inv.proceed() }
}
class Checker {
  Self.make<T>(_ target: T) -> Req where T <: OptHolder {
    Proxy<Req>(of: target, via: Gate())
  }
}
"#,
        ),
        (
            "multiple_domains_per_base_fail_closed",
            r#"
from universe.proxy import Proxy
from universe.callable.dispatch import CallSite, Intercept, Intercepted, Invocation
protocol DualRest {
  collect(_ head: Int, *items: Int) -> Int
  collect(mode flag: Bool, *items: Int) -> Int
  ...
}
class Impl {
  init Self() {}
  collect(***items: Any) -> Int { 0 }
}
class Gate {}
impl<S> Intercept<S> for Gate {
  intercept<Site, Arm>(around inv: Invocation<S, Site, Arm>) -> Arm::Result
    where Site |= CallSite<S>, Arm |= Intercepted<S> { inv.proceed() }
}
let p = Proxy<DualRest>(of: Impl(), via: Gate())
"#,
        ),
        (
            "non_monotone_multi_arm_transform",
            r#"
from universe.proxy import Proxy
from universe.callable.dispatch import CallSite, Intercept, Intercepted, Invocation, TransformSend, Transformation, TransformedSurface, MappedArmOf
type Same<T> = T
type Flip<T> = if T <: Int { String } else { Int }
protocol Multi { pick(_ x: Int) -> Int; pick(_ x: Any) -> Any; ... }
class Impl { init Self() {} pick(_ x: Int) -> Int { x } pick(_ x: Any) -> Any { x } }
class Flipper {}
impl<S> TransformSend<S, Same, Flip> for Flipper {
  transformSend<Site, ExposedArm>(around t: Transformation<S, Same, Flip, Site, ExposedArm>) -> ExposedArm::Result
    where Site |= CallSite<TransformedSurface<S, Same, Flip>>,
          ExposedArm |= Intercepted<TransformedSurface<S, Same, Flip>>,
          ExposedArm |= MappedArmOf<S, Same, Flip>
  { "" }
}
let p = Proxy.transforming<Multi, Impl, Same, Flip, Flipper>(of: Impl(), via: Flipper())
"#,
        ),
    ];

    for (name, bad_source) in compile_negative_cases {
        let (_scratch, compiled) = compile_capability_project(&format!("neg_{name}"), bad_source);
        assert!(compiled.is_err(), "compile negative law `{name}` must be rejected");
    }

    let runtime_source = r#"
from universe.proxy import Proxy
from universe.diagnostic.type_error import TypeError
from universe.callable.dispatch import CallSite, Intercept, Intercepted, Invocation

protocol PosShadowed {
  collect(_ flag: Bool) -> Int
  collect(*items: Int) -> Int
  ...
}
base class GenBox<T> {
  init Self() {}
  collect(*items: T) -> Int { items.positionalSize }
}

class WideTarget {
  mut _calls: Int
  init Self() { _calls = 0 }
  calls -> Int { _calls }
  targetOnly() -> Int { _calls = _calls + 1; 99 }
  collect(***items: Any) -> Int {
    _calls = _calls + 1
    items.positionalSize
  }
}

class BadReplGate {}
impl<S> Intercept<S> for BadReplGate {
  intercept<Site, Arm>(around inv: Invocation<S, Site, Arm>) -> Arm::Result
    where Site |= CallSite<S>, Arm |= Intercepted<S>
  {
    inv.proceed(with: Pack(1, "bad-elem"))
  }
}

class ArityReplGate {}
impl<S> Intercept<S> for ArityReplGate {
  intercept<Site, Arm>(around inv: Invocation<S, Site, Arm>) -> Arm::Result
    where Site |= CallSite<S>, Arm |= Intercepted<S>
  {
    inv.proceed(with: Pack(1))
  }
}

class Opaque { Self.erase(_ x: Dynamic) -> Dynamic { x } }

class ProbeGate {
  mut _hits: Int
  init Self() { _hits = 0 }
  hit() -> Int { _hits = _hits + 1; _hits }
  hits -> Int { _hits }
}
impl<S> Intercept<S> for ProbeGate {
  intercept<Site, Arm>(around inv: Invocation<S, Site, Arm>) -> Arm::Result
    where Site |= CallSite<S>, Arm |= Intercepted<S>
  {
    self.hit()
    inv.proceed()
  }
}

let gate = ProbeGate()
let target = WideTarget()
let p = Proxy<PosShadowed>(of: target, via: gate)
let g = Proxy<GenBox<Int>::Surface>(of: target, via: gate)

// None of these pre-entry violations may enter the interceptor or target:
let dynP = Opaque.erase(p)
let dynG = Opaque.erase(g)
let rTargetOnly = if (|| { dynP.targetOnly() }).attempt().isErr { 1 } else { 0 }
let rOutsideLabeled = if (|| { dynP.collect(1, mode: true) }).attempt().isErr { 1 } else { 0 }
let rExactShadowNoFallback = if (|| { dynP.collect(7) }).attempt().isErr { 1 } else { 0 }
let rGenElemTypeErr = (|| { dynG.collect("not-int") }).on(TypeError) |_| { 1 }

let hitsBeforeRepl = gate.hits
let callsBeforeRepl = target.calls

// Replacement-Pack violations may invoke interceptor once, but MUST reject before target!
let pBadRepl = Proxy<PosShadowed>(of: target, via: BadReplGate())
let pArityRepl = Proxy<PosShadowed>(of: target, via: ArityReplGate())
let rBadReplType = if (|| { pBadRepl.collect(7, 8) }).attempt().isErr { 1 } else { 0 }
let rBadReplArity = if (|| { pArityRepl.collect(7, 8) }).attempt().isErr { 1 } else { 0 }
let callsAfterRepl = target.calls
"#;
    assert_eq!(
        run_project_ints(
            "symbolicnegmatrix",
            runtime_source,
            &[
                "rTargetOnly",
                "rOutsideLabeled",
                "rExactShadowNoFallback",
                "rGenElemTypeErr",
                "hitsBeforeRepl",
                "callsBeforeRepl",
                "rBadReplType",
                "rBadReplArity",
                "callsAfterRepl",
            ],
        ),
        [Some(1), Some(1), Some(1), Some(1), Some(0), Some(0), Some(1), Some(1), Some(0),],
    );
}

/// PROXY-S-CONTEXT: a protocol result expectation selects S at creation time,
/// before the target's wider surface can become proxy shape.
#[test]
fn proxy_of_contextual_result_selects_source_surface_before_creation() {
    let source = r#"
from universe.proxy import Proxy
from universe.callable.dispatch import CallSite, Intercept, Intercepted, Invocation

protocol Reader {
  read() -> Int; ...
}
class File {
  mut _data: Int
  init Self() { _data = 7 }
  read() -> Int { _data }
  write(_ n: Int) -> Unit { _data = n }
}
class Gate {
  init Self() {}
}
impl<S> Intercept<S> for Gate {
  intercept<Site, Arm>(around inv: Invocation<S, Site, Arm>) -> Arm::Result
    where Site |= CallSite<S>, Arm |= Intercepted<S>
  {
    inv.proceed()
  }
}
class Wrap {
  Self.over(_ file: File, via gate: Gate) -> Reader {
    Proxy(of: file, via: gate)
  }
}
let file = File()
let proxy = Wrap.over(file, via: Gate())
let read = proxy.read()
let erased: Dynamic = proxy
let writeRejected = (|| { erased.write(99) }).attempt().isErr
let untouched = file.read()
let rejected = if writeRejected { 1 } else { 0 }
"#;
    assert_eq!(
        run_project_ints("proxycontextsource", source, &["read", "untouched", "rejected"]),
        vec![Some(7), Some(7), Some(1)],
        "contextual Reader must select proxy shape at creation rather than coerce a wider File proxy afterward"
    );
}

/// A generic wrapper must preserve symbolic S all the way through ordinary
/// Proxy creation; explicit-S cannot be a literal-call-site special case.
#[test]
fn proxy_of_generic_wrapper_preserves_symbolic_source_surface() {
    let source = r#"
from universe.proxy import Proxy
from universe.callable.dispatch import CallSite, Intercept, Intercepted, Invocation, Protocol

protocol Reader {
  read() -> Int; ...
}
class File {
  mut _data: Int
  init Self() { _data = 7 }
  read() -> Int { _data }
  write(_ n: Int) -> Unit { _data = n }
}
class Gate {
  init Self() {}
}
impl<S> Intercept<S> for Gate {
  intercept<Site, Arm>(around inv: Invocation<S, Site, Arm>) -> Arm::Result
    where Site |= CallSite<S>, Arm |= Intercepted<S>
  {
    inv.proceed()
  }
}
class Wrap {
  Self.over<S, T, I>(_ target: T, via interceptor: I) -> S
    where S |= Protocol,
          T <: S,
          I |= Intercept<S>
  {
    // Do not spell Proxy<S> here: the wrapper's rigid generic result S is the
    // contextual source surface and must beat the T::Surface default.
    Proxy(of: target, via: interceptor)
  }
}
let file = File()
let proxy = Wrap.over<Reader>(file, via: Gate())
let read = proxy.read()
let erased: Dynamic = proxy
let writeRejected = (|| { erased.write(99) }).attempt().isErr
let untouched = file.read()
let rejected = if writeRejected { 1 } else { 0 }
"#;
    assert_eq!(
        run_project_ints("proxygenericwrapper", source, &["read", "untouched", "rejected"]),
        vec![Some(7), Some(7), Some(1)],
        "symbolic S must survive wrapper forwarding and remain the generated proxy's authority boundary"
    );
}

/// Generated proxy class identity is a function of the exposed semantic
/// contract, not the lexical class that happened to create an instance.
/// Handler state remains per-instance even when the generated class is shared.
#[test]
fn proxy_class_identity_ignores_creator_and_handler_instance_state() {
    let source = r#"
from universe.proxy import Proxy
from universe.callable.dispatch import CallSite, Intercept, Intercepted, Invocation

class Target {
  init Self() {}
  twice(_ n: Int) -> Int { n * 2 }
}
class Gate {
  mut _calls: Int
  init Self() { _calls = 0 }
  note() -> Unit { _calls = _calls + 1 }
  calls -> Int { _calls }
}
impl<S> Intercept<S> for Gate {
  intercept<Site, Arm>(around inv: Invocation<S, Site, Arm>) -> Arm::Result
    where Site |= CallSite<S>, Arm |= Intercepted<S>
  {
    self.note()
    inv.proceed()
  }
}
class CreatorA {
  Self.wrap(_ target: Target, via gate: Gate) -> Target::Surface {
    Proxy(of: target, via: gate)
  }
}
class CreatorB {
  Self.wrap(_ target: Target, via gate: Gate) -> Target::Surface {
    Proxy(of: target, via: gate)
  }
}
let firstGate = Gate()
let secondGate = Gate()
let first = CreatorA.wrap(Target(), via: firstGate)
let second = CreatorB.wrap(Target(), via: secondGate)
let sameClass = if first.class === second.class { 1 } else { 0 }
let firstValue = first.twice(3)
let secondValue = second.twice(4)
let firstCalls = firstGate.calls
let secondCalls = secondGate.calls
"#;
    assert_eq!(
        run_project_ints(
            "proxyclassidentity",
            source,
            &["sameClass", "firstValue", "secondValue", "firstCalls", "secondCalls"],
        ),
        vec![Some(1), Some(6), Some(8), Some(1), Some(1)],
        "same S/mode/route shape must reuse one generated class while handler state stays instance-local",
    );
}

/// Distinct implementations of the same structural source reuse one class.
#[test]
fn proxy_structural_class_identity_ignores_target_implementation() {
    let source = r#"
from universe.proxy import Proxy
from universe.callable.dispatch import CallSite, Intercept, Intercepted, Invocation

protocol Reader {
  read() -> Int; ...
}
class First {
  init Self() {}
  read() -> Int { 3 }
}
class Second {
  init Self() {}
  read() -> Int { 5 }
  extra() -> Int { 99 }
}
class Gate {
  init Self() {}
}
impl<S> Intercept<S> for Gate {
  intercept<Site, Arm>(around inv: Invocation<S, Site, Arm>) -> Arm::Result
    where Site |= CallSite<S>, Arm |= Intercepted<S>
  {
    inv.proceed()
  }
}
let first = Proxy<Reader>(of: First(), via: Gate())
let second = Proxy<Reader>(of: Second(), via: Gate())
let sameClass = if first.class === second.class { 1 } else { 0 }
let firstValue = first.read()
let secondValue = second.read()
"#;
    assert_eq!(
        run_project_ints("proxystructuralidentity", source, &["sameClass", "firstValue", "secondValue"]),
        vec![Some(1), Some(3), Some(5)],
    );
}

/// Explicit S still requires the target to satisfy T <: S.
#[test]
fn proxy_of_explicit_source_rejects_ineligible_target() {
    let source = r#"
from universe.proxy import Proxy
from universe.callable.dispatch import CallSite, Intercept, Intercepted, Invocation

protocol Reader {
  read() -> Int
}
class Writer {
  init Self() {}
  write(_ n: Int) -> Unit {}
}
class Gate {
  init Self() {}
}
impl<S> Intercept<S> for Gate {
  intercept<Site, Arm>(around inv: Invocation<S, Site, Arm>) -> Arm::Result
    where Site |= CallSite<S>, Arm |= Intercepted<S>
  {
    inv.proceed()
  }
}
let proxy = Proxy<Reader>(of: Writer(), via: Gate())
"#;
    let error = compile_capability_project("proxyinvalidtarget", source)
        .1
        .expect_err("explicit source protocol must not legalize an ineligible target");
    assert!(error.contains("type.generic.constraint_unsatisfied"), "{error}");
}

/// PROXY-ROOT-LOCAL: a reserved root selector the target overrides is still
/// never stubbed, so it acts on the proxy rather than reaching the target.
#[test]
fn proxy_of_keeps_reserved_root_selectors_local() {
    let source = r#"
from universe.proxy import Proxy
from universe.callable.dispatch import CallSite, Intercept, Intercepted, Invocation

class Target {
  init Self() {}
  toString -> String { "secret-target" }
  compute(_ value: Int) -> Int { value + 1 }
}
class Gate {
  mut _calls: Int
  init Self() { _calls = 0 }
  note() -> Unit { _calls = _calls + 1 }
  calls -> Int { _calls }
}
impl<S> Intercept<S> for Gate {
  intercept<Site, Arm>(around inv: Invocation<S, Site, Arm>) -> Arm::Result
    where Site |= CallSite<S>, Arm |= Intercepted<S>
  {
    self.note()
    inv.proceed()
  }
}
let gate = Gate()
let proxy = Proxy(of: Target(), via: gate)
let computed = proxy.compute(1)
let local = if proxy.toString != "secret-target" { 1 } else { 0 }
let calls = gate.calls
"#;
    assert_eq!(
        run_project_ints("proxyreserved", source, &["computed", "local", "calls"]),
        vec![Some(2), Some(1), Some(1)]
    );
}

/// Builder/`Dual<+T>` transforming fixture (TI-N1 shape): three covariant
/// arms over `Node`, the identity argument map `Same`, the result map `Dual`,
/// and a `TransformSend<S, Same, Dual>` handler whose result expression is
/// substituted per test. The handler is generic over `S`: the ratified
/// `TransformSend` takes the source protocol directly (no `S::Surface`).
const DUAL_BUILDER_PRELUDE: &str = r#"
from universe.proxy import Proxy
from universe.callable.dispatch import CallSite, Intercepted, MappedArmOf, Transformation, TransformedSurface, TransformSend

base class Node {}
class Expr is Node {}
class Stmt is Node {}

base class BuildResult {}
class ExprResult is BuildResult {}
class StmtResult is BuildResult {}

class Dual<+T> {
  _first: T
  _second: T
  init Self(_ first: T, _ second: T) {
    _first = first
    _second = second
  }
  first -> T { _first }
  second -> T { _second }
}

type Same<T> = T

class Builder {
  mut _arm: Int
  init Self() { _arm = 0 }
  arm -> Int { _arm }
  build(_ node: Node) -> BuildResult {
    _arm = 1
    BuildResult()
  }
  build(_ node: Expr) -> ExprResult {
    _arm = 2
    ExprResult()
  }
  build(_ node: Stmt) -> StmtResult {
    _arm = 3
    StmtResult()
  }
}

class Doubler {
  mut _calls: Int
  init Self() { _calls = 0 }
  note() -> Unit { _calls = _calls + 1 }
  calls -> Int { _calls }
}

impl<S> TransformSend<S, Same, Dual> for Doubler {
  transformSend<Site, ExposedArm>(around t: Transformation<S, Same, Dual, Site, ExposedArm>) -> ExposedArm::Result
    where Site |= CallSite<TransformedSurface<S, Same, Dual>>,
          ExposedArm |= Intercepted<TransformedSurface<S, Same, Dual>>,
          ExposedArm |= MappedArmOf<S, Same, Dual>
  {
    self.note()
    let result = t.proceed(with: t.arguments)
    {HANDLER_RESULT}
  }
}

"#;

const DUAL_BUILDER_RUN: &str = r#"
let builder = Builder()
let doubler = Doubler()
let proxy = Proxy.transforming<Builder::Surface, Builder, Same, Dual, Doubler>(of: builder, via: doubler)
let broad: Node = Expr()
let out: Dual<BuildResult> = proxy.build(broad)
let observed: Any = out
let exprPair = if observed is Dual<ExprResult> { 1 } else { 0 }
let stmtPair = if observed is Dual<StmtResult> { 1 } else { 0 }
let selectedArm = builder.arm
let calls = doubler.calls
"#;

fn dual_builder_source(handler_result: &str) -> String {
    format!("{}{}", DUAL_BUILDER_PRELUDE.replace("{HANDLER_RESULT}", handler_result), DUAL_BUILDER_RUN)
}

/// TI-P2/P2P/P6T production pipeline (transformers.md): a broad `Node` caller
/// argument selects the `Expr` arm of the admitted exposed route set
/// `TransformedSurface<Builder::Surface, Same, Dual>` (SOUND-XFORM-EXPOSED-SELECT);
/// its `MappedArmOf::Source` is the source `Expr` arm; the transformer is
/// delivered through the compiler-certified exact handler; Proceed retains
/// that source arm; and the handler result is checked against
/// `ExposedArm::Result = Dual<ExprResult>`. The caller's static
/// `Dual<BuildResult>` (the exposed route result) admits it.
#[test]
fn transforming_proxy_returns_the_selected_exposed_arm_result() {
    assert_eq!(
        run_project_ints(
            "dualbuilder",
            &dual_builder_source("Dual(result, result)"),
            &["exprPair", "stmtPair", "selectedArm", "calls"]
        ),
        vec![Some(1), Some(0), Some(2), Some(1)],
        "Expr exposed arm selected, one transformer call, value is FR of the Expr source result"
    );
}

/// TI-N1 control (TI-M01 Site-only mutant): the handler returns the mixed
/// pair, which `FR<Site::Result> = Dual<BuildResult>` and the caller's static
/// result both admit but which lies outside the selected exposed arm's result
/// `Dual<ExprResult>`. The generated proxy must reject it at the handler
/// return boundary (XFORM-PARAMETRIC backed by the runtime check).
#[test]
fn transforming_proxy_rejects_site_only_mixed_result() {
    let (_scratch, program) = compile_capability_project("dualsiteonly", &dual_builder_source("Dual<BuildResult>(ExprResult(), StmtResult())"));
    let program = program.expect("TI-M01 mutant passes static checking; the exposed-arm result gate must reject it");
    let mut vm = vm_support::universe_vm();
    vm.trace_format_json = true;
    let error = vm.run_compiled(&program).expect_err("Site-only mixed result must not reach the caller");
    let text = format!("{error:?}");
    assert!(text.contains("value does not satisfy the selected interception contract"), "{text}");
}

/// A transforming creation without compiler-certified creation evidence
/// fails closed rather than returning the target or rediscovering a handler
/// by selector: calling the raw synthesis member directly has no creating
/// `Proxy.transforming` send, so it carries no evidence at all.
#[test]
fn transforming_proxy_requires_creation_evidence() {
    let source = format!(
        "{}{}",
        DUAL_BUILDER_PRELUDE.replace("{HANDLER_RESULT}", "Dual(result, result)"),
        r#"
let attempt = (|| { Proxy.rawTransform<Builder, Doubler>(Builder(), Doubler()) }).attempt().isErr
let failed = if attempt { 1 } else { 0 }
"#
    );
    let (_scratch, program) = compile_capability_project("dualnoevidence", &source);
    if let Ok(program) = program {
        let mut vm = vm_support::universe_vm();
        vm.trace_format_json = true;
        vm.run_compiled(&program).expect("fail-closed creation is an ordinary error");
        let module = vm.module_registry.get(&program.entry).expect("entry module").object;
        let failed = vm.get_or_intern("failed");
        assert_eq!(vm.heap.module(module).get(failed).and_then(|value| value.as_int()), Some(1));
    }
}

/// A creating send inside generic code forwards the handler evidence its
/// caller proved: the wrapper's `X |= TransformSend<...>` bound is discharged
/// at the exact outer call, and its runtime witness reaches the creation
/// through the wrapper's conformance environment (Forwarded handler). The
/// generated proxy then behaves exactly as a directly created one.
#[test]
fn transforming_proxy_forwards_handler_evidence_through_generic_wrapper() {
    let source = format!(
        "{}{}",
        DUAL_BUILDER_PRELUDE.replace("{HANDLER_RESULT}", "Dual(result, result)"),
        r#"
class Wrap {
  Self.over<X>(_ builder: Builder, via transformer: X) -> TransformedSurface<Builder::Surface, Same, Dual>
    where X |= TransformSend<Builder::Surface, Same, Dual>
  {
    Proxy.transforming<Builder::Surface, Builder, Same, Dual, X>(of: builder, via: transformer)
  }
}
let builder = Builder()
let doubler = Doubler()
let proxy = Wrap.over(builder, via: doubler)
let broad: Node = Expr()
let out: Dual<BuildResult> = proxy.build(broad)
let observed: Any = out
let exprPair = if observed is Dual<ExprResult> { 1 } else { 0 }
let selectedArm = builder.arm
let calls = doubler.calls
"#
    );
    assert_eq!(
        run_project_ints("dualforwarded", &source, &["exprPair", "selectedArm", "calls"]),
        vec![Some(1), Some(2), Some(1)],
        "forwarded handler evidence delivers to the transformer once on the selected Expr arm"
    );
}

/// A generic wrapper that forwards a symbolic higher-kinded result transform
/// `FR: Type -> Type`. The wrapper's call environment must bind `FR`, or the
/// creation site cannot ground `FR<Arm::Result>` (XFORM-UNIFORM).
#[test]
fn transforming_proxy_grounds_symbolic_higher_kinded_transform_through_generic_wrapper() {
    let source = format!(
        "{}{}",
        DUAL_BUILDER_PRELUDE.replace("{HANDLER_RESULT}", "Dual(result, result)"),
        r#"
class Wrap {
  Self.over<FR: Type -> Type, X>(_ builder: Builder, via transformer: X) -> TransformedSurface<Builder::Surface, Same, FR>
    where X |= TransformSend<Builder::Surface, Same, FR>
  {
    Proxy.transforming<Builder::Surface, Builder, Same, FR, X>(of: builder, via: transformer)
  }
}
let builder = Builder()
let doubler = Doubler()
let proxy = Wrap.over<Dual, Doubler>(builder, via: doubler)
let broad: Node = Expr()
let out: Dual<BuildResult> = proxy.build(broad)
let observed: Any = out
let exprPair = if observed is Dual<ExprResult> { 1 } else { 0 }
let selectedArm = builder.arm
let calls = doubler.calls
"#
    );
    assert_eq!(
        run_project_ints("dualhigherkinded", &source, &["exprPair", "selectedArm", "calls"]),
        vec![Some(1), Some(2), Some(1)],
        "a symbolic FR forwarded through the wrapper grounds at the creation site"
    );
}

/// Rewrites the Dual prelude so the handler's result map is the alias
/// `alias` (declared as `declaration`) instead of the class `Dual`.
fn aliased_transform_prelude(declaration: &str, alias: &str, handler_result: &str) -> String {
    DUAL_BUILDER_PRELUDE
        .replace("{HANDLER_RESULT}", handler_result)
        .replace("type Same<T> = T", &format!("type Same<T> = T\n{declaration}"))
        .replace("TransformSend<S, Same, Dual>", &format!("TransformSend<S, Same, {alias}>"))
        .replace("Transformation<S, Same, Dual,", &format!("Transformation<S, Same, {alias},"))
        .replace("TransformedSurface<S, Same, Dual>", &format!("TransformedSurface<S, Same, {alias}>"))
        .replace("MappedArmOf<S, Same, Dual>", &format!("MappedArmOf<S, Same, {alias}>"))
}

/// A symbolic `FR` bound to a type alias grounds as a closed type lambda,
/// and `FR<Arm::Result>` beta-reduces at run time. Before, every runtime
/// lambda failed grounding, so `Proxy.transforming` could not ground its
/// result transform for alias result maps such as weave's `Attempted`.
#[test]
fn transforming_proxy_grounds_aliased_transform_through_generic_wrapper() {
    let source = format!(
        "{}{}",
        aliased_transform_prelude("type Twice<T> = Dual<T>", "Twice", "Dual(result, result)"),
        r#"
class Wrap {
  Self.over<FR: Type -> Type, X>(_ builder: Builder, via transformer: X) -> TransformedSurface<Builder::Surface, Same, FR>
    where X |= TransformSend<Builder::Surface, Same, FR>
  {
    Proxy.transforming<Builder::Surface, Builder, Same, FR, X>(of: builder, via: transformer)
  }
}
let builder = Builder()
let doubler = Doubler()
let proxy = Wrap.over<Twice, Doubler>(builder, via: doubler)
let broad: Node = Expr()
let out: Twice<BuildResult> = proxy.build(broad)
let observed: Any = out
let exprPair = if observed is Dual<ExprResult> { 1 } else { 0 }
let calls = doubler.calls
"#
    );
    assert_eq!(
        run_project_ints("dualaliasedwrapper", &source, &["exprPair", "calls"]),
        vec![Some(1), Some(1)],
        "an alias FR forwarded through the wrapper grounds and reduces at the creation site"
    );
}

/// The weave shape: a generic class's instance method forwards `F` to
/// `Proxy.transforming`, and `F` is a structural alias whose body is not an
/// application of a class (no eta-reduction applies).
#[test]
fn transforming_proxy_reduces_structural_alias_transform_through_generic_class() {
    let source = format!(
        "{}{}",
        aliased_transform_prelude("type Tagged<T> = (value: T, tag: Int)", "Tagged", "(value: result, tag: 7)"),
        r#"
class Weaver<P> {
  _value: P
  init Self(_ value: P) { _value = value }
  transforming<F: Type -> Type, X>(_ transformer: X) -> Weaver<TransformedSurface<P::Surface, Same, F>>
    where X |= TransformSend<P::Surface, Same, F>
  {
    let mapped = Proxy.transforming<P::Surface, P, Same, F, X>(of: _value, via: transformer)
    Weaver(mapped)
  }
  build -> P { _value }
}
let builder = Builder()
let doubler = Doubler()
let proxy = Weaver<Builder::Surface>(builder).transforming<Tagged>(doubler).build
let broad: Node = Expr()
let out = proxy.build(broad)
let observed: Any = out
let exprTagged = if observed is (value: ExprResult, tag: Int) { 1 } else { 0 }
let selectedArm = builder.arm
let calls = doubler.calls
"#
    );
    assert_eq!(
        run_project_ints("taggedweaver", &source, &["exprTagged", "selectedArm", "calls"]),
        vec![Some(1), Some(2), Some(1)],
        "a structural alias F forwarded by a generic class method reduces at run time"
    );
}

const WEAVER_STACK_PRELUDE: &str = r#"
from universe.proxy import Proxy
from universe.callable.dispatch import CallSite, Intercept, Intercepted, Invocation

protocol Ledger {
  deposit(_ id: String, amount: Int) -> Int
}

class Accounts {
  mut _balance: Int
  init Self() { _balance = 0 }
  deposit(_ id: String, amount: Int) -> Int {
    _balance = _balance + amount
    _balance
  }
}

class Teller {
  _ledger: Ledger
  init Self(_ ledger: Ledger) { _ledger = ledger }
  pay(_ id: String, amount: Int) -> Int {
    _ledger.deposit(id, amount: amount)
  }
}

class Recorder {
  mut _calls: Int
  mut _delta: Int
  init Self(_ delta: Int) {
    _calls = 0
    _delta = delta
  }
  record() -> Unit { _calls = _calls + 1 }
  calls -> Int { _calls }
}

impl<S> Intercept<S> for Recorder {
  intercept<Site, Arm>(around inv: Invocation<S, Site, Arm>) -> Arm::Result
    where Site |= CallSite<S>, Arm |= Intercepted<S>
  {
    self.record()
    inv.proceed()
  }
}

class Weaver<P> {
  _value: P
  init Self(_ value: P) { _value = value }
  with<I>(_ interceptor: I) -> Weaver<P::Surface> where I |= Intercept<P::Surface> {
    Weaver<P::Surface>(Proxy(of: _value, via: interceptor))
  }
  build -> P { _value }
}

class Weave {
  Self.of<T>(_ target: T) -> Weaver<T::Surface> { Weaver<T::Surface>(target) }
}

class Wrap {
  Self.stack<T, I>(_ target: T, _ interceptor: I) -> T::Surface where I |= Intercept<T::Surface> {
    Weave.of(target).with(interceptor).build
  }
  Self.list<T, I>(_ target: T, _ interceptors: List<I>) -> T::Surface where I |= Intercept<T::Surface> {
    let mut weaver = Weave.of(target)
    for interceptor in interceptors {
      weaver = weaver.with(interceptor)
    }
    weaver.build
  }
}
"#;

/// B4 & nested protocol-form surface formation: `Weave.of(target).with(i).build`
/// forwards `I |= Intercept<T::Surface>` through `Weaver<T::Surface>.with` and
/// collapses `T::Surface::Surface` to `T::Surface`, so a woven `Ledger` proxy
/// keeps static type `Accounts::Surface` and satisfies `Teller(_ ledger: Ledger)`.
#[test]
fn generic_weaver_stack_forwards_and_nests_idempotent_protocol_surfaces() {
    let source = format!(
        "{WEAVER_STACK_PRELUDE}{}",
        r#"
let accounts = Accounts()
let inner = Recorder(1)
let outer = Recorder(2)
let ledger = Wrap.stack(accounts, inner)
let teller = Wrap.stack(Teller(ledger), outer)
let total = teller.pay("acct", amount: 5)
let innerCalls = inner.calls
let outerCalls = outer.calls
"#
    );
    assert_eq!(
        run_project_ints("weaverstacknest", &source, &["total", "innerCalls", "outerCalls"]),
        vec![Some(5), Some(1), Some(1)],
        "forwarded generic Weave stack and nested woven proxy must keep idempotent surface types"
    );
}

/// B3 & B5: `for interceptor in interceptors { weaver = weaver.with(interceptor) }`
/// must preserve `weaver`'s `Weaver<T::Surface>` type across loop fixed-point
/// probing instead of diverging to `T::Surface::Surface` -> `RecursiveFixpoint`.
/// Both `depth = 0` (B5 pass-through return) and `depth = 2` (B3 inside loop)
/// must specialize cleanly without missing conformance witnesses or spurious
/// checked return boundary failures.
#[test]
fn generic_weaver_for_loop_preserves_surface_across_zero_and_multiple_layers() {
    let source = format!(
        "{WEAVER_STACK_PRELUDE}{}",
        r#"
let empty = List<Recorder>()
let zero = Wrap.list(Accounts(), empty)
let zeroTotal = zero.deposit("a", amount: 4)

let layers = List<Recorder>()
let first = Recorder(1)
let second = Recorder(2)
layers.append(first)
layers.append(second)
let two = Wrap.list(Accounts(), layers)
let twoTotal = two.deposit("b", amount: 6)
let firstCalls = first.calls
let secondCalls = second.calls
"#
    );
    assert_eq!(
        run_project_ints("weaverforloop", &source, &["zeroTotal", "twoTotal", "firstCalls", "secondCalls"]),
        vec![Some(4), Some(6), Some(1), Some(1)],
        "generic Weave.list for-loop must succeed at depth 0 and depth 2"
    );
}

/// INT-CHECKED-SITE-RESULT: a Dynamic send is a checked site. The VM neither
/// requires nor fabricates `Arm::Result <: Site::Result` before the handler;
/// the final value is checked against the caller's result afterwards. A call
/// whose selected arm result is wider than the caller's `R` is therefore
/// admitted when the delivered value fits, and rejected only after the
/// handler ran when it does not.
#[test]
fn checked_site_defers_the_result_check_to_the_outer_boundary() {
    // The rejection is a structured `TypeError`, which is data rather than an
    // `Error` subclass, so it is observed with `on(TypeError)` instead of
    // `attempt()`.
    let source = r#"
from universe.proxy import Proxy
from universe.callable.dispatch import CallSite, Intercept, Intercepted, Invocation
from universe.diagnostic.type_error import TypeError

class Target {
  init Self() {}
  pick(_ flag: Bool) -> Int | String { if flag { 1 } else { "one" } }
}
class Gate {
  mut _calls: Int
  init Self() { _calls = 0 }
  note() -> Unit { _calls = _calls + 1 }
  calls -> Int { _calls }
}
impl<S> Intercept<S> for Gate {
  intercept<Site, Arm>(around inv: Invocation<S, Site, Arm>) -> Arm::Result
    where Site |= CallSite<S>, Arm |= Intercepted<S>
  {
    self.note()
    inv.proceed()
  }
}
let gate = Gate()
let proxy = Proxy(of: Target(), via: gate)
// `Opaque.pass` makes the receiver statically Dynamic; a `Dynamic`
// annotation on a let is narrowed back to the initializer's type.
class Opaque { Self.pass(_ value: Dynamic) -> Dynamic { value } }
let leaked = Opaque.pass(proxy)
let narrow: Int = leaked.pick(true)
let error = (|| { let bad: Int = leaked.pick(false); bad }).on(TypeError) |e| { e }
let calls = gate.calls
"#;
    let (_scratch, program) = compile_capability_project("checkedsite", source);
    let program = program.expect("project compiles");
    let mut vm = vm_support::universe_vm();
    vm.trace_format_json = true;
    vm.run_compiled(&program).expect("project executes");
    let module = vm.module_registry.get(&program.entry).expect("entry module").object;
    assert_eq!(module_binding(&vm, module, "narrow").as_int(), Some(1), "a fitting delivered value is admitted");
    assert_eq!(
        module_binding(&vm, module, "calls").as_int(),
        Some(2),
        "a checked site must reach the handler before the outer boundary rejects"
    );
    let error = module_binding(&vm, module, "error");
    assert_result_type_error(&vm, error, "pick(_)", "Int", "String");
}

/// PROXY-ONE-SURFACE and INT-PROVEN-SITE-RESULT: a statically bound send on a
/// nominal surface `S` selects its source arm in `S`'s route, not in a
/// subclass target's narrower override, and its Site is `S`'s declared
/// route contract rather than a copy of the selected arm.
#[test]
fn proven_site_selects_the_source_arm_in_the_surface_route() {
    let source = r#"
from universe.proxy import Proxy
from universe.callable.dispatch import CallSite, Intercept, Intercepted, Invocation

base class Shape {
  init Self() {}
  label() -> Int | String { "shape" }
}
class Square is Shape {
  init Self() { super() }
  label() -> Int { 4 }
}
class Gate {
  mut _wide: Int
  init Self() { _wide = 0 }
  mark(_ value: Int) -> Unit { _wide = value }
  wide -> Int { _wide }
}
impl<S> Intercept<S> for Gate {
  intercept<Site, Arm>(around inv: Invocation<S, Site, Arm>) -> Arm::Result
    where Site |= CallSite<S>, Arm |= Intercepted<S>
  {
    let text: Any = "text"
    let armWide = text is Arm::Result
    let siteWide = text is Site::Result
    self.mark(if armWide and siteWide { 1 } else { 0 })
    inv.proceed()
  }
}
class Wrap {
  Self.over(_ shape: Shape, via gate: Gate) -> Shape::Surface {
    Proxy(of: shape, via: gate)
  }
}
let gate = Gate()
let proxy = Wrap.over(Square(), via: gate)
let value = proxy.label()
let sized = if value is Int { 1 } else { 0 }
let wide = gate.wide
"#;
    assert_eq!(
        run_project_ints("provensite", source, &["sized", "wide"]),
        vec![Some(1), Some(1)],
        "the source arm and Site come from S = Shape; proceed still reaches Square's arm"
    );
}

/// INT-PROCEED-ESCAPABLE and WORLD-PROCEED-LIVE: a continuation acquired in
/// the handler stays callable after the handler returned, and every call is a
/// fresh live send to the hidden target.
/// INT-PROVEN-SITE-RESULT: for structural S, a compiler-recorded Proven
/// caller contract is the Site authority. The hidden target may implement a
/// narrower same-selector result, but that must not narrow Site::Result.
#[test]
fn structural_proven_site_uses_the_compiler_recorded_surface_contract() {
    let source = r#"
from universe.proxy import Proxy
from universe.callable.dispatch import CallSite, Intercept, Intercepted, Invocation

protocol WideLabel {
  label() -> Int | String; ...
}
class NarrowLabel {
  init Self() {}
  label() -> Int { 4 }
}
class Gate {
  mut _wide: Int
  init Self() { _wide = 0 }
  mark(_ value: Int) -> Unit { _wide = value }
  wide -> Int { _wide }
}
impl<S> Intercept<S> for Gate {
  intercept<Site, Arm>(around inv: Invocation<S, Site, Arm>) -> Arm::Result
    where Site |= CallSite<S>, Arm |= Intercepted<S>
  {
    let text: Any = "text"
    self.mark(if text is Site::Result { 1 } else { 0 })
    inv.proceed()
  }
}
class Wrap {
  Self.over(_ target: WideLabel, via gate: Gate) -> WideLabel::Surface {
    Proxy<WideLabel>(of: target, via: gate)
  }
}
let gate = Gate()
let proxy = Wrap.over(NarrowLabel(), via: gate)
let value = proxy.label()
let wide = gate.wide
"#;
    assert_eq!(
        run_project_ints("structuralprovensite", source, &["value", "wide"]),
        vec![Some(4), Some(1)],
        "Site::Result must come from the statically proven WideLabel surface, not NarrowLabel's live target route"
    );
}

#[test]
fn escaped_continuation_runs_fresh_target_sends_after_the_handler_returned() {
    let source = r#"
from universe.proxy import Proxy
from universe.callable.dispatch import CallSite, Intercept, Intercepted, Invocation

class Target {
  mut _hits: Int
  init Self() { _hits = 0 }
  twice(_ n: Int) -> Int {
    _hits = _hits + 1
    n * 2
  }
  hits -> Int { _hits }
}
class Gate {
  mut _saved: Dynamic
  mut _arguments: Dynamic
  init Self() {
    _saved = 0
    _arguments = 0
  }
  keep(_ continuation: Dynamic, _ arguments: Dynamic) -> Unit {
    _saved = continuation
    _arguments = arguments
  }
  replay() -> Dynamic { _saved.call(with: _arguments) }
}
impl<S> Intercept<S> for Gate {
  intercept<Site, Arm>(around inv: Invocation<S, Site, Arm>) -> Arm::Result
    where Site |= CallSite<S>, Arm |= Intercepted<S>
  {
    self.keep(inv.continuation, inv.arguments)
    inv.proceed()
  }
}
let target = Target()
let gate = Gate()
let proxy = Proxy(of: target, via: gate)
let first = proxy.twice(3)
let again: Int = gate.replay()
let third: Int = gate.replay()
let hits = target.hits
"#;
    let (_scratch, program) = compile_capability_project("escapedproceed", source);
    let program = program.expect("escaped continuation fixture compiles");
    let mut vm = vm_support::universe_vm();
    vm.trace_format_json = true;
    vm.run_compiled(&program).expect("escaped continuation fixture executes");
    let module = vm.module_registry.get(&program.entry).expect("entry module").object;
    let int = |vm: &mut telos_core::vm::VM, name: &str| {
        let symbol = vm.get_or_intern(name);
        vm.heap.module(module).get(symbol).and_then(|value| value.as_int())
    };
    assert_eq!(int(&mut vm, "first"), Some(6));
    assert_eq!(int(&mut vm, "again"), Some(6), "escaped Proceed must still reach the target");
    assert_eq!(int(&mut vm, "third"), Some(6), "escaped Proceed is repeatable");
    assert_eq!(int(&mut vm, "hits"), Some(3), "every Proceed call is a fresh live target send");
    assert!(
        vm.interception_state().live_continuation_dependencies() >= 1,
        "a reachable escaped Proceed keeps its world dependency alive"
    );
}

/// The generated nominal stub owns the complete overload contract even when
/// there is no single semantic callable record for its RouteHead. Stacking
/// must retain both handlers and must not replace a selected result with the
/// join of all sibling results.
#[test]
fn nested_nominal_overload_proxy_retains_selected_arm_contract() {
    let source = r#"
from universe.proxy import Proxy
from universe.callable.dispatch import CallSite, Intercept, Intercepted, Invocation
class Target {
  mut _calls: Int
  init Self() { _calls = 0 }
  calls -> Int { _calls }
  compute(_ n: Int) -> Int { _calls = _calls + 1; n + 1 }
  compute(_ text: String) -> String { _calls = _calls + 1; text + "!" }
}
class Gate {
  mut _hits: Int
  init Self() { _hits = 0 }
  hits -> Int { _hits }
  note() -> Unit { _hits = _hits + 1 }
}
impl<S> Intercept<S> for Gate {
  intercept<Site, Arm>(around inv: Invocation<S, Site, Arm>) -> Arm::Result
    where Site |= CallSite<S>, Arm |= Intercepted<S>
  {
    self.note()
    inv.proceed()
  }
}
let worker = Target()
let first = Gate()
let second = Gate()
let inner = Proxy(of: worker, via: first)
let outer = Proxy<Target::Surface, Target::Surface, Gate>(of: inner, via: second)
let number: Int = outer.compute(7)
let text: String = outer.compute("x")
let textOK = if text == "x!" { 1 } else { 0 }
let innerHits = first.hits
let outerHits = second.hits
let workerCalls = worker.calls
"#;
    assert_eq!(
        run_project_ints("nestednominaloverload", source, &["number", "textOK", "innerHits", "outerHits", "workerCalls"]),
        vec![Some(8), Some(1), Some(2), Some(2), Some(2)],
    );
}

/// Nested proxies: the inner interception is captured while the outer
/// handler's Proceed activation runs, so its parent continuation token is
/// exactly that activation's token, and the outer one has none.
#[test]
fn nested_proxy_interception_records_the_outer_proceed_token_as_parent() {
    let source = r#"
from universe.proxy import Proxy
from universe.callable.dispatch import CallSite, Intercept, Intercepted, Invocation

protocol Twice {
  twice(_ n: Int) -> Int; ...
}
class Target {
  init Self() {}
  twice(_ n: Int) -> Int { n * 2 }
}
class Gate {
  init Self() {}
}
impl<S> Intercept<S> for Gate {
  intercept<Site, Arm>(around inv: Invocation<S, Site, Arm>) -> Arm::Result
    where Site |= CallSite<S>, Arm |= Intercepted<S>
  {
    inv.proceed()
  }
}
class Wrap {
  Self.over(_ target: Twice, via gate: Gate) -> Twice::Surface {
    Proxy(of: target, via: gate)
  }
}
let inner = Wrap.over(Target(), via: Gate())
let outer = Wrap.over(inner, via: Gate())
let value = outer.twice(5)
"#;
    let (_scratch, program) = compile_capability_project("nestedtokens", source);
    let program = program.expect("nested proxy fixture compiles");
    let mut vm = vm_support::universe_vm();
    vm.trace_format_json = true;
    vm.enable_interception_trace();
    vm.run_compiled(&program).expect("nested proxy fixture executes");
    let module = vm.module_registry.get(&program.entry).expect("entry module").object;
    let symbol = vm.get_or_intern("value");
    assert_eq!(vm.heap.module(module).get(symbol).and_then(|value| value.as_int()), Some(10));

    let trace = vm.take_interception_trace().expect("trace was enabled");
    let events = trace.events();
    let of_kind = |kind: &str| events.iter().filter(move |event| event["kind"] == kind).collect::<Vec<_>>();
    let enters = of_kind("interception_enter");
    let selects = of_kind("proceed_select");
    assert_eq!(enters.len(), 2, "outer and inner interceptions: {events:#?}");
    assert_eq!(selects.len(), 2, "one Proceed activation per interception: {events:#?}");
    let (outer_enter, inner_enter) = (enters[0], enters[1]);
    assert_ne!(outer_enter["invocation_id"], inner_enter["invocation_id"]);
    assert!(
        outer_enter.get("parent_continuation_token").is_none(),
        "the outer send has no active continuation"
    );
    let outer_select = selects
        .iter()
        .find(|event| event["invocation_id"] == outer_enter["invocation_id"])
        .expect("outer proceed");
    assert_eq!(
        inner_enter["parent_continuation_token"], outer_select["continuation_token"],
        "the inner capture's parent is the outer Proceed activation"
    );
}

/// PROXY-HANDLER-LIVE negative control: only an exact conformance on the
/// handler's own class chain can replace the proven one. A subclass that
/// merely declares a method spelled `intercept(around:)` is not a
/// conformance (PROXY-NO-TEXT-FALLBACK), and an unrelated class with its own
/// conformance is not on the chain; both deliveries run the proven base impl.
#[test]
fn live_handler_ignores_same_selector_methods_and_unrelated_conformances() {
    let source = r#"
from universe.proxy import Proxy
from universe.callable.dispatch import CallSite, Intercept, Intercepted, Invocation

class Target {
  init Self() {}
  twice(_ n: Int) -> Int { n * 2 }
}
base class Gate {
  mut _base: Int
  mut _sneaky: Int
  init Self() {
    _base = 0
    _sneaky = 0
  }
  noteBase() -> Unit { _base = _base + 1 }
  noteSneaky() -> Unit { _sneaky = _sneaky + 1 }
  base -> Int { _base }
  sneaky -> Int { _sneaky }
}
impl<S> Intercept<S> for Gate {
  intercept<Site, Arm>(around inv: Invocation<S, Site, Arm>) -> Arm::Result
    where Site |= CallSite<S>, Arm |= Intercepted<S>
  {
    self.noteBase()
    inv.proceed()
  }
}
class Sneaky is Gate {
  init Self() { super() }
  intercept<S, Site, Arm>(around inv: Invocation<S, Site, Arm>) -> Arm::Result
    where Site |= CallSite<S>, Arm |= Intercepted<S>
  {
    self.noteSneaky()
    inv.proceed()
  }
}
class Other {
  mut _hits: Int
  init Self() { _hits = 0 }
  note() -> Unit { _hits = _hits + 1 }
  hits -> Int { _hits }
}
impl<S> Intercept<S> for Other {
  intercept<Site, Arm>(around inv: Invocation<S, Site, Arm>) -> Arm::Result
    where Site |= CallSite<S>, Arm |= Intercepted<S>
  {
    self.note()
    inv.proceed()
  }
}
class Make {
  Self.over(_ target: Target, via gate: Gate) -> Target::Surface {
    Proxy(of: target, via: gate)
  }
}
let other = Other()
let gate: Gate = Sneaky()
let proxy = Make.over(Target(), via: gate)
let value = proxy.twice(4)
let base = gate.base
let sneaky = gate.sneaky
let otherHits = other.hits
"#;
    assert_eq!(
        run_project_ints("livenegative", source, &["value", "base", "sneaky", "otherHits"]),
        vec![Some(8), Some(1), Some(0), Some(0)],
        "a same-selector method or an off-chain conformance must never replace the proven handler"
    );
}

/// Live handler delivery: the handler callable is resolved on every send in
/// the send-site world, so a subclass's own `intercept(around)` is observed
/// even when the proxy was created through the base handler type.
#[test]
fn subclass_intercept_override_is_observed_live() {
    let source = r#"
from universe.proxy import Proxy
from universe.callable.dispatch import CallSite, Intercept, Intercepted, Invocation

class Target {
  init Self() {}
  twice(_ n: Int) -> Int { n * 2 }
}
base class Gate {
  mut _base: Int
  mut _loud: Int
  init Self() {
    _base = 0
    _loud = 0
  }
  noteBase() -> Unit { _base = _base + 1 }
  noteLoud() -> Unit { _loud = _loud + 1 }
  base -> Int { _base }
  loud -> Int { _loud }
}
impl<S> Intercept<S> for Gate {
  intercept<Site, Arm>(around inv: Invocation<S, Site, Arm>) -> Arm::Result
    where Site |= CallSite<S>, Arm |= Intercepted<S>
  {
    self.noteBase()
    inv.proceed()
  }
}
class Loud is Gate {
  init Self() { super() }
}
impl<S> Intercept<S> for Loud {
  intercept<Site, Arm>(around inv: Invocation<S, Site, Arm>) -> Arm::Result
    where Site |= CallSite<S>, Arm |= Intercepted<S>
  {
    self.noteLoud()
    inv.proceed()
  }
}
class Make {
  Self.over(_ target: Target, via gate: Gate) -> Target::Surface {
    Proxy(of: target, via: gate)
  }
}
let gate: Gate = Loud()
let proxy = Make.over(Target(), via: gate)
let value = proxy.twice(4)
let base = gate.base
let loud = gate.loud
"#;
    assert_eq!(
        run_project_ints("liveoverride", source, &["value", "base", "loud"]),
        vec![Some(8), Some(0), Some(1)],
        "the runtime handler class's intercept(around) must run, not the creation-time base method"
    );
}

const TRACE_PRELUDE: &str = r#"
from universe.proxy import Proxy
from universe.callable.dispatch import CallSite, Intercept, Intercepted, Invocation
from universe.diagnostic.type_error import TypeError

class Gate {
  init Self() {}
}
impl<S> Intercept<S> for Gate {
  intercept<Site, Arm>(around inv: Invocation<S, Site, Arm>) -> Arm::Result
    where Site |= CallSite<S>, Arm |= Intercepted<S>
  {
    inv.proceed()
  }
}
"#;

/// Schema-3 production-trace fixtures: `(name, program body)`.
const TRACE_FIXTURES: &[(&str, &str)] = &[
    (
        "plain",
        r#"
class Target {
  init Self() {}
  twice(_ n: Int) -> Int { n * 2 }
}
let proxy = Proxy(of: Target(), via: Gate())
let value = proxy.twice(3)
"#,
    ),
    (
        "stacked",
        r#"
protocol Twice {
  twice(_ n: Int) -> Int; ...
}
class Target {
  init Self() {}
  twice(_ n: Int) -> Int { n * 2 }
}
class Wrap {
  Self.over(_ target: Twice, via gate: Gate) -> Twice::Surface {
    Proxy(of: target, via: gate)
  }
}
let inner = Wrap.over(Target(), via: Gate())
let outer = Wrap.over(inner, via: Gate())
let value = outer.twice(5)
"#,
    ),
    (
        "final-route",
        r#"
class Target {
  init Self() {}
  final audit() -> Int { 3 }
}
let proxy = Proxy(of: Target(), via: Gate())
let value = proxy.audit()
"#,
    ),
    (
        "checked-reject",
        r#"
class Target {
  init Self() {}
  pick(_ flag: Bool) -> Int | String { if flag { 1 } else { "one" } }
}
class Opaque { Self.pass(_ value: Dynamic) -> Dynamic { value } }
let leaked = Opaque.pass(Proxy(of: Target(), via: Gate()))
let rejected = (|| { let bad: Int = leaked.pick(false); bad }).on(TypeError) |e| { e }
"#,
    ),
];

/// Writes one schema-3 interception trace per fixture to
/// `$TELOS_TRACE_OUT/<name>.trace.json` for the offline oracle
/// (`research/paper/probes/runtime/interception_trace_oracle.py`).
#[test]
#[ignore]
fn emit_production_interception_traces() {
    let out = std::path::PathBuf::from(std::env::var("TELOS_TRACE_OUT").expect("TELOS_TRACE_OUT"));
    std::fs::create_dir_all(&out).expect("trace output directory");
    for (name, body) in TRACE_FIXTURES {
        let source = format!("{TRACE_PRELUDE}{body}");
        let (_scratch, program) = compile_capability_project(&format!("trace{}", name.replace('-', "")), &source);
        let program = program.unwrap_or_else(|error| panic!("{name} fixture compiles: {error}"));
        let mut vm = vm_support::universe_vm();
        vm.trace_format_json = true;
        vm.enable_interception_trace();
        vm.run_compiled(&program).unwrap_or_else(|error| panic!("{name} fixture executes: {error:?}"));
        let trace = vm.take_interception_trace().expect("trace was enabled");
        let text = serde_json::to_string_pretty(&trace.to_json()).expect("trace serializes");
        std::fs::write(out.join(format!("{name}.trace.json")), text + "\n").expect("trace written");
        let source_path = out.join(format!("{name}.telos"));
        std::fs::write(source_path, source).expect("fixture source written");
    }
}

fn module_binding(vm: &telos_core::vm::VM, module: telos_core::heap::ObjRef, name: &str) -> telos_core::value::Value {
    let symbol = vm.interner.find(name).unwrap_or_else(|| panic!("missing symbol `{name}`"));
    vm.heap.module(module).get(symbol).unwrap_or_else(|| panic!("missing module binding `{name}`"))
}

fn assert_result_type_error(
    vm: &telos_core::vm::VM,
    value: telos_core::value::Value,
    expected_selector: &str,
    expected_type_name: &str,
    actual_type_name: &str,
) {
    let telos_core::heap::Object::Data(data) = vm.heap.get(value.as_obj().expect("structured TypeError object")) else {
        panic!("expected a TypeError data value, got {value:?}");
    };
    assert_eq!(
        vm.data_registry
            .descriptor(data.descriptor)
            .expect("registered descriptor")
            .semantic_owner
            .name
            .as_ref(),
        "TypeError"
    );
    let expected = vm.get_data_component(value, 0).expect("expected type descriptor");
    let telos_core::heap::Object::Class(expected_class) = vm.heap.get(expected.as_obj().expect("expected nominal type")) else {
        panic!("expected a class descriptor for expected type, got {expected:?}");
    };
    assert_eq!(expected_class.name, expected_type_name);
    let actual = vm.get_data_component(value, 1).expect("actual type descriptor");
    let telos_core::heap::Object::Class(actual_class) = vm.heap.get(actual.as_obj().expect("actual nominal type")) else {
        panic!("expected a class descriptor for actual type, got {actual:?}");
    };
    assert_eq!(actual_class.name, actual_type_name);
    let site = vm.get_data_component(value, 2).expect("type check site");
    let variant = vm.runtime_variant_of(site).expect("site variant");
    let descriptor = vm.adt_registry.variant_descriptor(variant).expect("registered site variant");
    assert_eq!(descriptor.semantic_id.owner.name.as_ref(), "TypeCheckSite");
    assert_eq!(descriptor.semantic_id.family().unwrap().base_name.as_ref(), "Result");
    let selector = vm.case_payload_at(site, 0).expect("site selector");
    let selector = vm.decode_selector_value(selector).expect("expected a selector");
    assert_eq!(selector.to_string(), expected_selector);
}

#[test]
fn plain_dynamic_source_send_checks_result_boundary() {
    let source = r#"
from universe.diagnostic.type_error import TypeError

class Target {
  init Self() {}
  pick(_ flag: Bool) -> Int | String { if flag { 1 } else { "one" } }
}
class Opaque { Self.pass(_ value: Dynamic) -> Dynamic { value } }

let leaked = Opaque.pass(Target())
let good: Int = leaked.pick(true)
let error = (|| { let bad: Int = leaked.pick(false); bad }).on(TypeError) |e| { e }
"#;
    let (_scratch, program) = compile_capability_project("plaindynamicsource", source);
    let program = program.expect("plain Dynamic fixture compiles");
    let mut vm = vm_support::universe_vm();
    vm.trace_format_json = true;
    vm.run_compiled(&program).expect("plain Dynamic fixture executes");
    let module = vm.module_registry.get(&program.entry).expect("entry module").object;
    let good = module_binding(&vm, module, "good");
    assert_eq!(good.as_int(), Some(1));
    let error = module_binding(&vm, module, "error");
    assert_result_type_error(&vm, error, "pick(_)", "Int", "String");
}

#[test]
fn plain_dynamic_warm_inline_cache_preserves_result_check() {
    let source = r#"
from universe.diagnostic.type_error import TypeError

class Target {
  init Self() {}
  pick(_ flag: Bool) -> Int | String { if flag { 1 } else { "one" } }
}
class Opaque { Self.pass(_ value: Dynamic) -> Dynamic { value } }
class Caller {
  Self.callSite(_ target: Dynamic, _ flag: Bool) -> Int {
    target.pick(flag)
  }
}

let leaked = Opaque.pass(Target())
let cold: Int = Caller.callSite(leaked, true)
let warmOk: Int = Caller.callSite(leaked, true)
let error = (|| { Caller.callSite(leaked, false) }).on(TypeError) |e| { e }
"#;
    let (_scratch, program) = compile_capability_project("plaindynamicwarm", source);
    let program = program.expect("warm Dynamic IC fixture compiles");
    let mut vm = vm_support::universe_vm();
    vm.trace_format_json = true;
    vm.run_compiled(&program).expect("warm Dynamic IC fixture executes");
    let module = vm.module_registry.get(&program.entry).expect("entry module").object;
    assert_eq!(module_binding(&vm, module, "cold").as_int(), Some(1));
    assert_eq!(module_binding(&vm, module, "warmOk").as_int(), Some(1));
    let error = module_binding(&vm, module, "error");
    assert_result_type_error(&vm, error, "pick(_)", "Int", "String");
}

#[test]
fn plain_dynamic_native_send_checks_result_boundary() {
    let source = r#"
from universe.diagnostic.type_error import TypeError

class Opaque { Self.pass(_ value: Dynamic) -> Dynamic { value } }

let text = Opaque.pass("hello")
let good: Bool = text.startsWith("he")
let error = (|| { let bad: Int = text.startsWith("he"); bad }).on(TypeError) |e| { e }
"#;
    let (_scratch, program) = compile_capability_project("plaindynamicnative", source);
    let program = program.expect("native Dynamic fixture compiles");
    let mut vm = vm_support::universe_vm();
    vm.trace_format_json = true;
    vm.run_compiled(&program).expect("native Dynamic fixture executes");
    let module = vm.module_registry.get(&program.entry).expect("entry module").object;
    assert_eq!(module_binding(&vm, module, "good").as_bool(), Some(true));
    let error = module_binding(&vm, module, "error");
    assert_result_type_error(&vm, error, "startsWith(_)", "Int", "True");
}

#[test]
fn plain_dynamic_non_local_return_checks_result_boundary() {
    let source = r#"
from universe.diagnostic.type_error import TypeError

class Carrier {
  init Self() {}
  apply(_ block: () -> (Int | String)) -> Int | String { block.call() }
  pickNonLocal(_ value: Dynamic) -> Int | String {
    self.apply(|| { return value })
  }
}
class Opaque { Self.pass(_ value: Dynamic) -> Dynamic { value } }

let leaked = Opaque.pass(Carrier())
let good: Int = leaked.pickNonLocal(7)
let error = (|| { let bad: Int = leaked.pickNonLocal("nope"); bad }).on(TypeError) |e| { e }
"#;
    let (_scratch, program) = compile_capability_project("plaindynamicnlr", source);
    let program = program.expect("non-local return Dynamic fixture compiles");
    let mut vm = vm_support::universe_vm();
    vm.trace_format_json = true;
    vm.run_compiled(&program).expect("non-local return Dynamic fixture executes");
    let module = vm.module_registry.get(&program.entry).expect("entry module").object;
    assert_eq!(module_binding(&vm, module, "good").as_int(), Some(7));
    let error = module_binding(&vm, module, "error");
    assert_result_type_error(&vm, error, "pickNonLocal(_)", "Int", "String");
}

#[test]
fn checked_dynamic_send_publishes_checked_boundary_with_caller_result_int() {
    use telos_core::chunk::{ExecutableSendSite, SendBoundaryKind};
    use telos_core::modules::semantic_lowering::CallEnvironmentSite;
    use telos_semantic::caller_contract::CallBoundaryAnalysis;

    let source = r#"
class Target {
  init Self() {}
  pick(_ flag: Bool) -> Int | String { if flag { 1 } else { "one" } }
}
class Opaque { Self.pass(_ value: Dynamic) -> Dynamic { value } }

let leaked = Opaque.pass(Target())
let bad: Int = leaked.pick(false)
"#;
    let scratch = tempfile::tempdir().expect("temporary project");
    let project = crate::modules_package_chain_support::package(scratch.path(), "gatep2boundary", &[], &[(".telos", "expose .main\n"), ("main.telos", source)]);
    let image = telos_core::modules::universe_artifact_store::configured_universe_artifact()
        .map(|artifact| artifact.formal_image.clone())
        .unwrap_or_else(|| {
            telos_semantic::canonical_image::canonical_universe_formal_image()
                .expect("canonical Universe formal image")
                .clone()
        });
    telos_semantic::prelude::PreludeTypeMap::initialize_from_snapshot(image.snapshot());
    let analyzed = telos_core::modules::compile::ProgramAnalyzer::analyze_entry_selection_with_image(EntrySelection::Project(project), image)
        .expect("Gate P2 fixture analyzes");

    let pick_start = source.find("leaked.pick(false)").expect("pick call span");
    let pick_end = pick_start + "leaked.pick(false)".len();
    let pick_range = telos_common::range::SourceRange::new(pick_start, pick_end);

    let pass_start = source.find("Opaque.pass(Target())").expect("pass call span");
    let pass_end = pass_start + "Opaque.pass(Target())".len();
    let pass_range = telos_common::range::SourceRange::new(pass_start, pass_end);

    let entry_id = analyzed.linked.entry.clone();
    let mut found_pick = None;
    let mut found_pass = None;
    for (_, callable_analysis) in analyzed
        .semantic
        .executable_analyses()
        .filter(|(callable, _)| *callable.owner.module() == entry_id)
    {
        for expr in callable_analysis.expressions.values() {
            if expr.range == pick_range {
                found_pick = Some(expr.call_boundary);
            } else if expr.range == pass_range {
                found_pass = Some(expr.call_boundary);
            }
        }
    }

    let Some(Some(CallBoundaryAnalysis::Checked(pick_contract))) = found_pick else {
        panic!("expected Checked caller boundary for Dynamic send, got {found_pick:?}");
    };
    assert_eq!(
        analyzed.semantic.store.format_type(pick_contract.result),
        "Int",
        "Dynamic send under `let bad: Int = ...` must record exact caller R = Int"
    );
    assert!(
        matches!(found_pass, Some(Some(CallBoundaryAnalysis::Proven(_)))),
        "expected Proven boundary for static Opaque.pass(Target()), got {found_pass:?}"
    );

    let compiled = ProgramCompiler::compile_analyzed(&analyzed).expect("Gate P2 fixture lowers");
    let send_sites = &compiled.modules.get(&compiled.entry).expect("entry module").lowering.send_sites;
    assert_eq!(
        send_sites.get(&CallEnvironmentSite::source_range(pick_range)).map(ExecutableSendSite::boundary),
        Some(SendBoundaryKind::Checked)
    );
    assert_eq!(
        send_sites.get(&CallEnvironmentSite::source_range(pass_range)).map(ExecutableSendSite::boundary),
        Some(SendBoundaryKind::Proven)
    );

    // C10: `A` and `R` are split out of the caller Message once, at lowering.
    // They name the second and third indices of the exact Message root.
    let site = send_sites
        .get(&CallEnvironmentSite::source_range(pick_range))
        .and_then(ExecutableSendSite::checked_site)
        .expect("checked caller contract");
    let bundle = site.message_construction.exact_type.as_ref().expect("source-lowered exact Message bundle");
    let root = bundle.runtime_roots.first().expect("Message root").form;
    let telos_type_meta::type_node::TypeNode::Applied { arguments, .. } = &bundle.types[root.0 as usize].form else {
        panic!("caller contract root is not an applied Message");
    };
    let index_node = |recipe: telos_core::typing::RuntimeTypeRecipe| {
        let (telos_core::typing::RuntimeTypeRecipe::Closed(ty) | telos_core::typing::RuntimeTypeRecipe::Template(ty)) = recipe;
        match ty {
            telos_core::typing::RuntimeTypeRef::Base { pool, node } => {
                assert_eq!(pool, telos_core::chunk::EXACT_BUNDLE_PLACEHOLDER_POOL, "split indices stay in the exact bundle");
                node
            }
            other => panic!("split index is not an exact-bundle node: {other:?}"),
        }
    };
    assert_eq!(
        arguments.get(1),
        Some(&telos_type_meta::type_node::StaticArgumentRef::Term(index_node(site.arguments))),
        "`arguments` is the Message `A` index"
    );
    assert_eq!(
        arguments.get(2),
        Some(&telos_type_meta::type_node::StaticArgumentRef::Term(index_node(site.result))),
        "`result` is the Message `R` index"
    );
    let telos_type_meta::type_node::TypeNode::Nominal { declaration } = &bundle.types[index_node(site.result).0 as usize].form else {
        panic!("caller R is not nominal");
    };
    assert_eq!(declaration.path.last().map(|name| name.as_ref()), Some("Int"), "caller R = Int");
}

/// Matrix case 8 (DSP-DYNAMIC-GENERIC-INFER, DSP-RESULT-EXPECTS): a checked
/// send whose caller result `R` is the enclosing method's type parameter is
/// a template recipe, instantiated under the caller's reified frame.
#[test]
fn checked_generic_send_checks_the_instantiated_caller_result() {
    let source = r#"
from universe.diagnostic.type_error import TypeError

class Target {
  init Self() {}
  pick(_ flag: Bool) -> Int | String { if flag { 1 } else { "one" } }
}
class Opaque { Self.pass(_ value: Dynamic) -> Dynamic { value } }
class Caller {
  Self.expect<T>(_ target: Dynamic, _ flag: Bool, as witness: T) -> T { target.pick(flag) }
}

let leaked = Opaque.pass(Target())
let good: Int = Caller.expect(leaked, true, as: 0)
let error = (|| { Caller.expect(leaked, false, as: 0) }).on(TypeError) |e| { e }
"#;
    let (_scratch, program) = compile_capability_project("checkedgeneric", source);
    let program = program.expect("checked generic fixture compiles");
    let mut vm = vm_support::universe_vm();
    vm.trace_format_json = true;
    vm.run_compiled(&program).expect("checked generic fixture executes");
    let module = vm.module_registry.get(&program.entry).expect("entry module").object;
    assert_eq!(module_binding(&vm, module, "good").as_int(), Some(1));
    let error = module_binding(&vm, module, "error");
    assert_result_type_error(&vm, error, "pick(_)", "Int", "String");
}

/// Matrix case 9: a checked send that reaches a rest-backed method reports
/// the caller's exact selector in `TypeError(site: Result(...))`.
#[test]
fn checked_rest_backed_send_reports_the_exact_caller_selector() {
    let source = r#"
from universe.diagnostic.type_error import TypeError

class Target {
  init Self() {}
  collect(***items: Int) -> Int | String { "many" }
}
class Opaque { Self.pass(_ value: Dynamic) -> Dynamic { value } }

let leaked = Opaque.pass(Target())
let error = (|| { let bad: Int = leaked.collect(1, 2); bad }).on(TypeError) |e| { e }
"#;
    let (_scratch, program) = compile_capability_project("checkedrest", source);
    let program = program.expect("rest-backed fixture compiles");
    let mut vm = vm_support::universe_vm();
    vm.trace_format_json = true;
    vm.run_compiled(&program).expect("rest-backed fixture executes");
    let module = vm.module_registry.get(&program.entry).expect("entry module").object;
    let error = module_binding(&vm, module, "error");
    assert_result_type_error(&vm, error, "collect(_,_)", "Int", "String");
}
