//! A `Dynamic` throw proves the operand against the registered Error trait
//! before any guest code runs.

use telos_core::modules::compile::{EntrySelection, ProgramCompiler};
use telos_core::vm::{BufferedOutput, VM};

const PRELUDE: &str = r#"
from universe.diagnostic.protocol import AnyError, MessageError, UnwrapError, Error as ErrorProtocol
from universe.text.format import Display
from universe.diagnostic.type_error import TypeError, TypeCheckSite
from universe.proxy import Proxy
from universe.callable.dispatch import CallSite, Intercept, Intercepted, Invocation

class Left {}
class Right {}
class Receiver() {
  read(_ value: Left) -> Int { 1 }
  read(_ value: Right) -> Int { 2 }
}

class Returning() { raise() -> Int { print("invoked"); 1 } }
class Pretender() { raise() -> Never { print("invoked"); throw MessageError("pretender") } }

fn stop(_ value: Dynamic) -> Never { throw value }
fn report(_ value: Dynamic) -> Unit {
  try { stop(value) } on MessageError failure {
    print("message \(failure.summary)")
  } on TypeError failure {
    match failure.site {
      TypeCheckSite::Boundary => print("boundary")
      TypeCheckSite::Argument(selector, index) => print("original \(selector.toString) \(index)")
      _ => print("wrong site")
    }
  }
}
"#;

/// Runs `body` after the shared prelude as a project and returns its output.
fn run(body: &str) -> String {
    let scratch = tempfile::tempdir().unwrap();
    let root = scratch.path();
    std::fs::create_dir_all(root.join("src")).unwrap();
    std::fs::write(
        root.join("Archon.toml"),
        "[package]\nname = \"checked_throw\"\nnamespace = \"checked_throw\"\nversion = \"0.1.0\"\n[lib]\n[[bin]]\nname = \"checked_throw\"\nentry = \"checked_throw.main\"\n",
    )
    .unwrap();
    std::fs::write(root.join("src/.telos"), "expose .main\n").unwrap();
    std::fs::write(root.join("src/main.telos"), format!("{PRELUDE}{body}")).unwrap();
    let program = ProgramCompiler::compile_entry_selection(EntrySelection::Project(root.to_path_buf())).unwrap_or_else(|error| panic!("{error}"));
    let mut vm = VM::new();
    let stdout = BufferedOutput::new();
    let out = stdout.handle();
    vm.set_output(Box::new(stdout));
    let result = vm.run_compiled(&program);
    let text = String::from_utf8(out.bytes()).unwrap();
    result.unwrap_or_else(|error| panic!("{error}\noutput so far:\n{text}"));
    text
}

#[test]
fn dynamic_throw_transfers_the_original_error_value() {
    let output = run(r#"
report(MessageError("dynamic"))
let packed: AnyError = MessageError("packed")
report(packed)
fn miss(_ value: Dynamic) -> Int { Receiver().read(value) }
try { miss(17) } on TypeError failure { report(failure) }
fn next() -> Dynamic { print("evaluated"); MessageError("once") }
try { throw next() } on MessageError failure { print(failure.summary) }
"#);
    assert_eq!(output, "message dynamic\nmessage packed\noriginal read(_) 0\nevaluated\nonce\n");
}

#[test]
fn dynamic_throw_rejects_a_non_error_before_invoking_its_raise() {
    let output = run(r#"
report(17)
report(Returning())
report(Pretender())
report(MessageError)
"#);
    assert_eq!(output, "boundary\n".repeat(4));
}

#[test]
fn dynamic_throw_keeps_the_transitional_error_class_throwable() {
    // `Error` here is the prelude's native class, which has no trait witness.
    let output = run(r#"
class Legacy is Error { init Self(_ message: String) { super(message) } }
fn attempt(_ value: Dynamic) -> Unit {
  try { stop(value) } on Error failure { print(failure.message) }
}
attempt(Legacy("legacy"))
"#);
    assert_eq!(output, "legacy\n");
}

/// A catch-all binds the value `Closure.on` hands its `Dynamic` handler, so
/// rethrowing it is checked when it runs instead of being rejected.
#[test]
fn catch_all_binders_can_be_rethrown() {
    let output = run(r#"
class Failure is Error {}
try {
  try { throw Failure("class") } catch failure { throw failure }
} on Failure failure { print("transitional " + failure.message) }
try {
  try { throw MessageError("trait") } catch failure { throw failure }
} catch failure { print("witnessed " + MessageError.hasInstance(failure).toString) }
try {
  try { throw Failure("outer") } catch outer {
    try { throw Failure("inner") } catch inner { print("inner") }
    throw outer
  }
} on Failure failure { print("nested " + failure.message) }
"#);
    assert_eq!(output, "transitional class\nwitnessed true\ninner\nnested outer\n");
}

#[test]
fn opaque_failure_is_a_cause_only_with_its_own_witness() {
    let output = run(r#"
let inner = UnwrapError::ErrResult(error: MessageError("inner"), note: Option::None)
match inner.cause {
  Option::Some(cause) => {
    print(cause.message)
    try { throw cause } on MessageError failure { print("raised \(failure.summary)") }
  }
  Option::None => print("lost")
}
print(UnwrapError::ErrResult(error: "text", note: Option::None).cause.isNone)
print(UnwrapError::ErrResult(error: MessageError, note: Option::None).cause.isNone)
print(UnwrapError::OkResult(value: MessageError("success"), note: Option::None).cause.isNone)
"#);
    assert_eq!(output, "inner\nraised inner\ntrue\ntrue\ntrue\n");
}

#[test]
fn a_throw_ending_a_closure_transfers_like_a_throw_statement() {
    let output = run(r#"
fn opaque(_ value: Dynamic) -> Dynamic { value }
let value = opaque(MessageError("tail"))
try { throw value } on MessageError failure { print(failure.summary) }
try { print("before"); throw value } on MessageError failure { print(failure.summary) }
let packed: AnyError = MessageError("packed tail")
try { throw packed } on MessageError failure { print(failure.summary) }
let other = opaque(Returning())
try { throw other } on TypeError failure { print("boundary") }
"#);
    assert_eq!(output, "tail\nbefore\ntail\npacked tail\nboundary\n");
}

#[test]
fn a_trait_default_reaches_its_header_obligation_through_self() {
    // `Self |= Shown` is an obligation, not a supertrait. The default body must
    // use the conformer's witness, which no class method backs here.
    let output = run(r#"
trait Shown { shown(_ count: Int) -> String }
trait Fault where Self |= Shown { text -> String { self.shown(1) } }
data Leaf(_ label: String)
impl Shown for Leaf { shown(_ count: Int) -> String { "\(self.label) \(count)" } }
impl Fault for Leaf {}
data Either { Left(label: String) Right }
impl Shown for Either { shown(_ count: Int) -> String { "either \(count)" } }
impl Fault for Either {}
fn packed(_ value: any Fault) -> String { value.text }
fn bounded<T>(_ value: T) -> String where T |= Fault { value.text }
print(Leaf("static").text)
print(packed(Leaf("packed")))
print(bounded(Leaf("bounded")))
print(packed(Either::Right))
print(MessageError("message").message)
"#);
    assert_eq!(output, "static 1\npacked 1\nbounded 1\neither 1\nmessage\n");
}

const GATE: &str = r#"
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
class Service() {
  name -> String { "service" }
  halt() -> Never { throw MessageError("halted") }
}
let gate = Gate()
"#;

#[test]
fn a_proxy_mediates_raises_and_is_not_itself_an_error() {
    let output = run(&format!(
        "{GATE}{}",
        r#"
let service = Proxy(of: Service(), via: gate)
try { service.halt() } on MessageError failure { print("\(failure.summary) \(gate.calls)") }
// The target conforms to Error. The proxy promises only its surface, so a
// throw must not reach past the gate for the target's witness.
let failure = Proxy(of: MessageError("hidden"), via: gate)
fn opaque(_ value: Dynamic) -> Dynamic { value }
print(opaque(failure) is AnyError)
report(opaque(failure))
print(gate.calls)
"#
    ));
    assert_eq!(output, "halted 1\nfalse\nboundary\n1\n");
}

#[test]
fn a_proxy_of_a_transitional_error_mediates_its_raise_once() {
    // The transitional class declares `raise() -> Dynamic`. `throw` and an
    // explicit send select the same exposed route. Each trial crosses its own
    // gate once and transfers the target, never the proxy.
    let output = run(&format!(
        "{GATE}{}",
        r#"
class Refused is Error {
  init Self(_ text: String) { super(text) }
  label -> String { "refused" }
}
impl Display for Refused {}
impl ErrorProtocol for Refused {}
protocol Labelled { label -> String; ... }
let target = Refused("refused")
let witnessed: AnyError = target
if not (witnessed === target) { unreachable() }
let sendGate = Gate()
let sent = Proxy(of: target, via: sendGate)
try { sent.raise() } on Refused caught { print("\(caught === target) \(sendGate.calls)") }
let throwGate = Gate()
let thrown = Proxy(of: target, via: throwGate)
try { throw thrown } on Refused caught { print("\(caught === target) \(throwGate.calls)") }
// This surface omits `raise()`, so a throw cannot recover it from the target.
let narrow = Proxy<Labelled, _, _>(of: target, via: gate)
fn opaque(_ value: Dynamic) -> Dynamic { value }
print(narrow.label)
report(opaque(narrow))
print(gate.calls)
"#
    ));
    assert_eq!(output, "true 1\ntrue 1\nrefused\nboundary\n1\n");
}

#[test]
fn a_proxy_mediates_methods_declared_to_return_dynamic() {
    let output = run(&format!(
        "{GATE}{}",
        r#"
class Store() {
  load(_ key: Int) -> Dynamic { if key == 0 { "zero" } else { key } }
  failure -> Dynamic { MessageError("stored") }
}
let store = Proxy(of: Store(), via: gate)
print(store.load(0))
print(store.load(3))
print(store.failure is AnyError)
print(gate.calls)
let outer = Proxy<Store::Surface, _, _>(of: store, via: gate)
print(outer.load(4))
print(gate.calls)
"#
    ));
    assert_eq!(output, "zero\n3\ntrue\n3\n4\n5\n");
}

#[test]
fn an_override_returning_dynamic_cannot_widen_a_retained_result() {
    // The surface promises `Int`. A target whose own arm returns `Dynamic`
    // may produce anything, so its body never runs under that promise.
    let output = run(&format!(
        "{GATE}{}",
        r#"
base class Store() { load(_ key: Int) -> Int { key } }
class Loose is Store {
  init Self() { super() }
  load(_ key: Int) -> Dynamic { print("entered"); "loose" }
}
let target: Store = Loose()
let store = Proxy<Store::Surface, _, _>(of: target, via: gate)
print((|| { store.load(5) }).attempt().isErr)
print(gate.calls)
"#
    ));
    assert_eq!(output, "true\n1\n");
}

#[test]
fn native_tier_invariants_verify_transitional_error_and_result_separation() {
    let vm = VM::new_native();
    vm.universe
        .verify_invariants(&vm.heap)
        .expect("native-tier Universe invariants must hold without full source bootstrap");
}

#[test]
fn cold_and_artifact_bootstrap_agree_on_error_trait_existential_and_final_raise_identities() {
    use telos_semantic::core_surface::{registered_error_trait, trait_default_callable, universe_declaration};
    use telos_semantic::identity::DeclarationId;
    use telos_semantic::metadata::stable_identity::to_stable_declaration;
    use telos_type_meta::type_node::TypeNode;

    let cold = VM::new_from_source();
    let configured = VM::new();

    cold.verify_canonical_error_surface()
        .expect("cold source bootstrap must satisfy canonical error surface invariants");
    configured
        .verify_canonical_error_surface()
        .expect("configured/strict image bootstrap must satisfy canonical error surface invariants");

    let error_trait = registered_error_trait();
    let stable_error_trait = to_stable_declaration(&error_trait.declaration);
    let any_error_decl = DeclarationId::new(error_trait.declaration.module.clone(), "AnyError".into());
    let stable_any_error = to_stable_declaration(&any_error_decl);
    let raise_callable = trait_default_callable(telos_native_surface::ERROR_RAISE_DEFAULT).expect("canonical Error#raise() callable");

    assert_eq!(
        cold.typing_registry
            .declaration_identity(&error_trait.declaration.module, &error_trait.declaration.name),
        configured
            .typing_registry
            .declaration_identity(&error_trait.declaration.module, &error_trait.declaration.name),
    );
    assert_eq!(
        cold.typing_registry
            .declaration_identity(&error_trait.declaration.module, &error_trait.declaration.name),
        Some(&stable_error_trait),
    );
    assert!(cold.typing_registry.resolve_nominal(&stable_error_trait).is_none());
    assert!(configured.typing_registry.resolve_nominal(&stable_error_trait).is_none());

    let existential_trait_for = |vm: &VM| {
        vm.typing_registry
            .pools()
            .iter()
            .find_map(|pool| {
                let record = pool.bundle.aliases.iter().find(|alias| alias.declaration == stable_any_error)?;
                let node = pool.bundle.types.get(record.target.0 as usize)?;
                match &node.form {
                    TypeNode::Existential {
                        trait_application,
                        associated,
                    } => Some((
                        record.declaration.clone(),
                        trait_application.declaration.clone(),
                        trait_application.arguments.len(),
                        associated.len(),
                    )),
                    _ => None,
                }
            })
            .expect("AnyError existential alias metadata must be present")
    };
    assert_eq!(existential_trait_for(&cold), existential_trait_for(&configured));
    assert_eq!(
        existential_trait_for(&cold),
        (stable_any_error, stable_error_trait.clone(), 0, 0)
    );

    let cold_raise = cold
        .detached_method_object(&raise_callable)
        .expect("cold Error#raise() detached method");
    let configured_raise = configured
        .detached_method_object(&raise_callable)
        .expect("configured Error#raise() detached method");
    assert_eq!(
        cold.typing_registry.method_implementations.get(cold_raise).and_then(|entry| entry.trait_default),
        Some(telos_native_surface::ERROR_RAISE_DEFAULT),
    );
    assert_eq!(
        configured
            .typing_registry
            .method_implementations
            .get(configured_raise)
            .and_then(|entry| entry.trait_default),
        Some(telos_native_surface::ERROR_RAISE_DEFAULT),
    );
    assert!(cold.heap.method(cold_raise).holder.is_none());
    assert!(configured.heap.method(configured_raise).holder.is_none());

    // Canonical Result::Error variant survives identically across both bootstrap paths.
    let result_decl = universe_declaration(telos_native_meta::UniverseKey::Result);
    let err_selector = telos_common::selector::Selector::method("Error", [telos_common::selector::SelectorSlot::Positional]).unwrap();
    let err_variant = telos_semantic::identity::VariantId::new(result_decl, err_selector);
    assert!(cold.adt_registry.variant_by_semantic(&err_variant).is_some());
    assert!(configured.adt_registry.variant_by_semantic(&err_variant).is_some());
}

#[test]
fn user_declarations_named_error_or_any_error_cannot_satisfy_canonical_bootstrap_lookup() {
    // 1. A user-declared `trait Error` cannot satisfy static `throw`.
    let scratch = tempfile::tempdir().unwrap();
    let root = scratch.path();
    std::fs::create_dir_all(root.join("src")).unwrap();
    std::fs::write(
        root.join("Archon.toml"),
        "[package]\nname = \"shadow_error\"\nnamespace = \"shadow_error\"\nversion = \"0.1.0\"\n[lib]\n[[bin]]\nname = \"shadow_error\"\nentry = \"shadow_error.main\"\n",
    )
    .unwrap();
    std::fs::write(root.join("src/.telos"), "expose .main\n").unwrap();
    std::fs::write(
        root.join("src/main.telos"),
        r#"
trait Error {
  raise() -> Never
}
type AnyError = any Error
data LocalBoom()
impl Error for LocalBoom {
  raise() -> Never { LocalBoom().raise() }
}
fn fail() -> Never {
  throw LocalBoom()
}
"#,
    )
    .unwrap();
    let compile_err = ProgramCompiler::compile_entry_selection(EntrySelection::Project(root.to_path_buf()))
        .expect_err("a user-declared `trait Error` must not satisfy canonical `throw`");
    let rendered = compile_err.to_string();
    assert!(
        rendered.contains("Error.raise()") || rendered.contains("throw"),
        "expected canonical Error witness rejection, got: {rendered}"
    );

    // 2. A user-declared `trait Error` cannot satisfy runtime checked opening or `is AnyError`.
    let output = run(r#"
trait Error {
  label -> String { "user-trait" }
}
data LocalFault()
impl Error for LocalFault {}
fn opaque(_ value: Dynamic) -> Dynamic { value }
print(opaque(LocalFault()) is AnyError)
report(opaque(LocalFault()))
try { throw MessageError("real") } on Error local {
  print(local.label)
} catch failure, occurrence {
  print(occurrence.error === failure)
}
"#);
    assert_eq!(output, "false\nboundary\ntrue\n");
}

#[test]
fn discarded_cleanup_results_do_not_replace_raises_but_explicit_get_does() {
    let output = run(r#"
let body = MessageError("body")
let closeError = MessageError("close")
fn close(_ reason: MessageError) -> Result<Int, MessageError> { Result::Error(reason) }
fn throws(_ reason: MessageError) -> Result<Int, MessageError> { throw reason }
let passive = || { try { throw body } ensure { close(closeError) } }
let active = || { try { throw body } ensure { close(closeError).get() } }
let intentional = || { let _ = throws(closeError); () }
let ignored = || { throws(closeError); () }
let first = passive.attemptRaised().unwrapErr
let second = active.attemptRaised().unwrapErr
print(first.error === body and first.displaced.isNone)
print(second.error === closeError and second.displaced.unwrap.error === body)
print(intentional.attemptRaised().unwrapErr.error === closeError)
print(ignored.attemptRaised().unwrapErr.error === closeError)
"#);
    assert_eq!(output, "true\ntrue\ntrue\ntrue\n");
}

#[test]
fn result_error_case_survives_importing_canonical_error_trait() {
    let scratch = tempfile::tempdir().unwrap();
    let root = scratch.path();
    std::fs::create_dir_all(root.join("src")).unwrap();
    std::fs::write(
        root.join("Archon.toml"),
        "[package]\nname = \"result_error_import\"\nnamespace = \"result_error_import\"\nversion = \"0.1.0\"\n[lib]\n[[bin]]\nname = \"result_error_import\"\nentry = \"result_error_import.main\"\n",
    )
    .unwrap();
    std::fs::write(root.join("src/.telos"), "expose .main\n").unwrap();
    std::fs::write(
        root.join("src/main.telos"),
        r#"
from universe.diagnostic.protocol import Error, AnyError, MessageError

fn render(_ value: Result<Int, String>) -> String {
  match value {
    Result::Ok(n) => "ok:\(n)"
    Result::Error(msg) => "err:\(msg)"
  }
}

fn raiseWitnessed<E>(_ err: E) -> Never where E |= Error {
  throw err
}

let ok: Result<Int, String> = Result::Ok(7)
let qualified: Result<Int, String> = Result::Error("raw-string")
let explicit = Result<Int, String>::Error("explicit-string")
let packed: AnyError = MessageError("packed-trait")
print(render(ok))
print(render(qualified))
print(render(explicit))
print(packed.message)
try {
  raiseWitnessed(MessageError("imported-trait"))
} on MessageError caught {
  print(caught.summary)
}
"#,
    )
    .unwrap();
    let program = ProgramCompiler::compile_entry_selection(EntrySelection::Project(root.to_path_buf())).unwrap_or_else(|error| panic!("{error}"));
    let mut vm = VM::new();
    let stdout = BufferedOutput::new();
    let out = stdout.handle();
    vm.set_output(Box::new(stdout));
    let result = vm.run_compiled(&program);
    let output = String::from_utf8(out.bytes()).unwrap();
    result.unwrap_or_else(|error| panic!("{error}\noutput so far:\n{output}"));
    assert_eq!(output, "ok:7\nerr:raw-string\nerr:explicit-string\npacked-trait\nimported-trait\n");
}

#[test]
fn deliberately_mismatched_universe_image_fails_strict_load_without_guest_error() {
    let scratch = tempfile::tempdir().unwrap();
    let bad_image = scratch.path().join("mismatched.telosc");
    std::fs::write(&bad_image, b"TELOSC-CORRUPT-IMAGE").unwrap();

    let err = match telos_core::modules::universe_artifact_store::check_universe_artifact_freshness(&bad_image, None, true) {
        Ok(_) => panic!("strict load must reject a corrupt or mismatched Universe image"),
        Err(err) => err,
    };
    assert!(
        err.contains("mismatched.telosc") || err.contains("TELOS_UNIVERSE_ARTIFACT_STRICT"),
        "expected diagnostic naming the rejected image, got: {err}"
    );
}
