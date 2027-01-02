use crate::semantic::support::{Fixture, binding, known};
use telos_semantic::checker::analysis::AnalysisStatus;
use telos_semantic::diagnostic::DiagnosticCode;
use telos_semantic::identity::DispatchSide;

/// LAW: one argument-derived substitution specializes the generic return.
#[test]
fn generic_identity_solves_parameter_from_argument_and_specializes_return() {
    let f = Fixture::new(
        r#"
class Probe {
  Self.identity<T>(_ value: T) -> T {
    value
  }

  Self.run() -> Unit {
    const x = Probe.identity(42)
    const y = Probe.identity("hello")
  }
}

"#,
    );
    let int_ty = f.ty("Int");
    let string_ty = f.ty("String");
    let run = f.callable("Probe", "run", DispatchSide::Class);
    f.assert_expression_knowledge(
        f.expression(run, "Probe.identity(42)"),
        known(int_ty).established().origin(telos_semantic::EvidenceOrigin::GenericInference),
    );
    f.assert_expression_knowledge(
        f.expression(run, "Probe.identity(\"hello\")"),
        known(string_ty).established().origin(telos_semantic::EvidenceOrigin::GenericInference),
    );
    f.assert_binding_established(run, "x", int_ty);
    f.assert_binding_established(run, "y", string_ty);
}

/// An explicitly dynamic formal contributes no constraint but does not block a
/// result already specialized from an independent typed argument.
#[test]
fn generic_result_stays_ready_when_a_dynamic_formal_adds_no_constraint() {
    let f = Fixture::new(
        r#"
class Probe {
  Self.make<T>(_ value: T, _ runtimeChecked: Dynamic) -> T { value }

  Self.run(_ dynamic: Dynamic) -> Unit {
    const result = Probe.make(42, dynamic)
  }
}
"#,
    );
    let run = f.callable("Probe", "run", DispatchSide::Class);
    let dynamic = f.expression(run, "dynamic");
    assert!(dynamic.knowledge.ty().is_none());
    assert!(matches!(dynamic.status, AnalysisStatus::Ready));

    let call = f.expression(run, "Probe.make(42, dynamic)");
    assert_eq!(call.knowledge.ty(), Some(f.ty("Int")), "typed argument specializes T: {call:#?}");
    assert!(
        matches!(call.status, AnalysisStatus::Ready),
        "dynamic formal alone must not block application: {call:#?}"
    );
    f.assert_no_error_diagnostics();
}

/// REGRESSION: an expected generic constructor result must contextualize an
/// unannotated block argument before that block binds its parameter. The
/// parser-rule constructor pattern relies on this to retain the source
/// receiver's statically resolved members.
#[test]
fn expected_generic_constructor_result_contextualizes_unannotated_block_argument() {
    let f = Fixture::new(
        r#"
class Source {
  atEnd() -> Bool { true }
}

class Rule<S, T> {
  init Self(_ run: (S) -> T) {}
}

class Probe {
  Self.make() -> Rule<Source, Bool> {
    Rule(|cursor| { cursor.atEnd })
  }
}
"#,
    );
    let make = f.callable("Probe", "make", DispatchSide::Class);
    let source = f.ty("Source");

    f.assert_binding_expectation(
        make,
        "cursor",
        binding().current(known(source).assumed().origin(telos_semantic::EvidenceOrigin::ContextualDerivation)),
    );
    f.assert_no_error_diagnostics();
}

/// LAW: an expected sequence family reaches a bracket literal through a generic
/// parameter, and the phase default still applies without one (TDR-0091).
#[test]
fn expected_result_family_selects_bracket_literal_through_generic_parameter() {
    let f = Fixture::new(
        r#"
class Probe {
  Self.id<T>(_ value: T) -> T { value }

  Self.run() -> Unit {
    let viaList: List<Int> = Probe.id([1])
    let viaArray: Array<Int> = Probe.id([1])
    let unexpected = Probe.id([1])
  }
}
"#,
    );
    let run = f.callable("Probe", "run", DispatchSide::Class);
    let of_int = |family: &str| crate::semantic::support::applied(family, [crate::semantic::support::nominal("Int")]);
    f.assert_type(f.binding(run, "viaList").current.ty().expect("list"), of_int("List"));
    f.assert_type(f.binding(run, "viaArray").current.ty().expect("array"), of_int("Array"));
    f.assert_type(f.binding(run, "unexpected").current.ty().expect("default"), of_int("Array"));
    f.assert_no_error_diagnostics();
}

/// A genuinely blocked argument still blocks the containing generic call,
/// even when another argument fully determines its result parameter.
#[test]
fn generic_call_preserves_a_genuine_blocker_in_an_untyped_formal_argument() {
    let f = Fixture::new(
        r#"
class Probe {
  Self.make<T>(_ value: T, _ runtimeChecked: Dynamic) -> T { value }

  Self.underconstrained<F: Type -> Type, A>() -> F<A> { 0 }

  Self.run() -> Unit {
    const result = Probe.make(42, Probe.underconstrained())
  }
}
"#,
    );
    let run = f.callable("Probe", "run", DispatchSide::Class);
    let blocked_argument = f.expression(run, "Probe.underconstrained()");
    assert!(
        matches!(blocked_argument.status, AnalysisStatus::Blocked(_)),
        "control must be genuinely blocked: {blocked_argument:#?}"
    );
    let outer_call = f.expression(run, "Probe.make(42, Probe.underconstrained())");
    assert_eq!(
        outer_call.knowledge.ty(),
        Some(f.ty("Int")),
        "the first argument still specializes T: {outer_call:#?}"
    );
    assert!(
        matches!(outer_call.status, AnalysisStatus::Blocked(_)),
        "argument blocker must propagate: {outer_call:#?}"
    );
}

/// LAW: independent generic variables retain independent argument evidence.
#[test]
fn generic_pair_solves_two_independent_variables() {
    let f = Fixture::new(
        r#"
class Probe {
  Self.pair<A, B>(_ a: A, _ b: B) -> (A, B) {
    (a, b)
  }

  Self.run() -> Unit {
    let x = Probe.pair(1, "hello")
  }
}
"#,
    );
    let int_ty = f.ty("Int");
    let string_ty = f.ty("String");
    let run = f.callable("Probe", "run", DispatchSide::Class);
    f.assert_tuple_types(f.binding(run, "x").current.ty().expect("pair result"), &[int_ty, string_ty]);
    f.assert_expression_knowledge(
        f.expression(run, "Probe.pair(1, \"hello\")"),
        known(f.binding(run, "x").current.ty().expect("pair result"))
            .established()
            .origin(telos_semantic::EvidenceOrigin::GenericInference),
    );
}

/// LAW: expected context constrains a call without overwriting its precise fact.
#[test]
fn expected_result_context_constrains_generic_without_merely_overwriting_call_fact() {
    let f = Fixture::new(
        r#"
class Factory {
  Self.choose<T>(_ value: T) -> T {
    value
  }
}

class Probe {
  Self.run() -> Unit {
    let x: Number = Factory.choose(42)
  }
}
"#,
    );
    let int_ty = f.ty("Int");
    let number = f.ty("Number");
    let run = f.callable("Probe", "run", DispatchSide::Class);
    let call = f.expression(run, "Factory.choose(42)");
    f.assert_expression_knowledge(call, known(int_ty).assumed().origin(telos_semantic::EvidenceOrigin::GenericInference));
    let x = f.binding(run, "x");
    assert_eq!(x.declared_type(), Some(number));
    assert_eq!(x.current.ty(), Some(int_ty));
    f.assert_no_error_diagnostics();
}

/// LAW: conflicting generic constraints retain actual evidence and diagnose.
#[test]
fn conflicting_generic_constraints_are_refuted_instead_of_using_expected_annotation_as_fact() {
    let f = Fixture::new(
        r#"
class Probe {
  Self.identity<T>(_ value: T) -> T {
    value
  }

  Self.run() -> Unit {
    let x: Int = Probe.identity("wrong")
  }
}
"#,
    );
    let run = f.callable("Probe", "run", DispatchSide::Class);
    let call = f.expression(run, "Probe.identity(\"wrong\")");
    assert_eq!(call.knowledge.ty(), None, "conflicting constraints must not publish a call result");
    assert!(
        matches!(call.status, AnalysisStatus::Invalid(_)),
        "expected-result contradiction must own call invalidity"
    );
    assert!(
        !f.diagnostics(DiagnosticCode::BindingInitializerMismatch).is_empty() || !f.diagnostics(DiagnosticCode::GenericInferenceConflict).is_empty(),
        "conflicting constraints should produce an owning diagnostic"
    );
    f.assert_only_error_codes(&[DiagnosticCode::GenericInferenceConflict]);
}

/// LAW: assumed input evidence yields an assumed generic return.
#[test]
fn assumed_generic_argument_yields_assumed_generic_return() {
    let f = Fixture::new(
        r#"
class Probe {
  Self.identity<T>(_ value: T) -> T {
    value
  }

  Self.run(_ value: Int) -> Unit {
    let result = Probe.identity(value)
  }
}
"#,
    );
    let int_ty = f.ty("Int");
    let run = f.callable("Probe", "run", DispatchSide::Class);
    let value = f.binding(run, "value");
    assert_eq!(value.current.ty(), Some(int_ty));
    assert_eq!(value.current.status(), Some(telos_semantic::EvidenceStatus::Assumed));
    let result = f.binding(run, "result");
    assert_eq!(result.current.ty(), Some(int_ty));
    assert_eq!(result.current.status(), Some(telos_semantic::EvidenceStatus::Assumed));
    assert_eq!(result.current.origin(), Some(telos_semantic::EvidenceOrigin::GenericInference));
}

/// LAW: a composite generic result takes weakest supporting evidence.
#[test]
fn mixed_generic_return_uses_weakest_value_support() {
    let f = Fixture::new(
        r#"
class Probe {
  Self.pair<A, B>(_ first: A, _ second: B) -> (A, B) {
    (first, second)
  }

  Self.run(_ value: Int) -> Unit {
    let result = Probe.pair(value, 42)
  }
}
"#,
    );
    let int_ty = f.ty("Int");
    let run = f.callable("Probe", "run", DispatchSide::Class);
    let result = f.binding(run, "result");
    let result_ty = result.current.ty().expect("mixed generic result");
    f.assert_tuple_types(result_ty, &[int_ty, int_ty]);
    assert_eq!(result.current.status(), Some(telos_semantic::EvidenceStatus::Assumed));
}

/// LAW: fixed return evidence stays established despite assumed generic input.
#[test]
fn independent_fixed_generic_return_stays_established() {
    let f = Fixture::new(
        r#"
class Result {
  init Self() {}
}
class Probe {
  Self.fixed<T>(_ value: T) -> Result {
    Result()
  }

  Self.run(_ value: Int) -> Unit {
    let result: Int = Probe.fixed(value)
  }
}
"#,
    );
    let result_ty = f.ty("Result");
    let int_ty = f.ty("Int");
    let run = f.callable("Probe", "run", DispatchSide::Class);
    let call = f.expression(run, "Probe.fixed(value)");
    assert_eq!(call.knowledge.ty(), Some(result_ty));
    assert!(
        matches!(call.status, AnalysisStatus::Invalid(_)),
        "expected-result conflict must retain fixed return invalidity"
    );
    let result = f.binding(run, "result");
    assert_eq!(result.current.ty(), Some(result_ty));
    assert_eq!(result.current.status(), Some(telos_semantic::EvidenceStatus::Established));
    assert_eq!(result.declared_type(), Some(int_ty));
}

/// LAW: expected context selects a result-only generic but contributes only assumed evidence.
#[test]
fn expected_context_selects_but_does_not_establish_result_only_generic() {
    let f = Fixture::new(
        r#"
class Probe {
  Self.make<T>() -> T {
    42
  }

  Self.run() -> Unit {
    let result: Int = Probe.make()
  }
}
"#,
    );
    let run = f.callable("Probe", "run", DispatchSide::Class);
    let call = f.expression(run, "Probe.make()");
    f.assert_expression_knowledge(call, known(f.ty("Int")).assumed().origin(telos_semantic::EvidenceOrigin::GenericInference));
    assert!(matches!(call.status, AnalysisStatus::Ready), "{call:#?}");
    f.assert_no_diagnostic(DiagnosticCode::GenericInferenceUnderconstrained);
}

/// G03: repeated calls in one body solve independent substitutions independently.
#[test]
fn generic_calls_in_one_body_do_not_share_type_variables() {
    let f = Fixture::new(
        r#"
class Probe {
  Self.identity<T>(_ value: T) -> T { value }

  Self.run() -> Unit {
    const number = Probe.identity(1)
    const text = Probe.identity("text")
    const copied = Probe.identity(number)
  }
}
"#,
    );
    let int_ty = f.ty("Int");
    let string_ty = f.ty("String");
    let run = f.callable("Probe", "run", DispatchSide::Class);
    f.assert_binding_established(run, "number", int_ty);
    f.assert_binding_established(run, "text", string_ty);
    f.assert_binding_established(run, "copied", int_ty);
}

/// G06: a broad expected contract validates a precise generic result without widening it.
#[test]
fn generic_expected_contract_keeps_narrow_current_after_multiple_uses() {
    let f = Fixture::new(
        r#"
base class Animal {}
class Cat is Animal { init Self() {} }
class Probe {
  Self.identity<T>(_ value: T) -> T { value }

  Self.run() -> Unit {
    let value: Animal = Probe.identity(Cat())
    let observed = value
  }
}
"#,
    );
    let animal = f.ty("Animal");
    let cat = f.ty("Cat");
    let run = f.callable("Probe", "run", DispatchSide::Class);
    let value = f.binding(run, "value");
    assert_eq!(value.declared_type(), Some(animal));
    assert_eq!(value.current.ty(), Some(cat));
    f.assert_binding_type(run, "observed", cat);
}

/// G07: a conflict in one generic call does not corrupt another call's solution.
#[test]
fn generic_conflict_is_local_to_call_and_sibling_remains_established() {
    let f = Fixture::new(
        r#"
class Probe {
  Self.identity<T>(_ value: T) -> T { value }

  Self.run() -> Unit {
    const bad: Int = Probe.identity("wrong")
    const good = Probe.identity(7)
  }
}
"#,
    );
    let int_ty = f.ty("Int");
    let run = f.callable("Probe", "run", DispatchSide::Class);
    f.assert_binding_established(run, "good", int_ty);
    assert!(f.binding(run, "bad").current.ty().is_none(), "conflicting call must not publish a result type");
}

/// E03: a parameter contract remains assumed when it drives generic inference.
#[test]
fn generic_result_retains_assumed_parameter_support() {
    let f = Fixture::new(
        r#"
class Probe {
  Self.identity<T>(_ value: T) -> T { value }

  Self.run(_ value: String) -> Unit {
    let result = Probe.identity(value)
  }
}
"#,
    );
    let string_ty = f.ty("String");
    let run = f.callable("Probe", "run", DispatchSide::Class);
    f.assert_binding_expectation(run, "result", binding().current(known(string_ty).assumed()));
}

#[test]
fn higher_kinded_parameter_infers_list_constructor_and_element() {
    let f = Fixture::new(
        r#"
class Probe {
  Self.keep<F: Type -> Type, A>(_ value: F<A>) -> F<A> { value }

  Self.run() -> Unit {
    let result: List<Int> = Probe.keep([1])
  }
}
"#,
    );
    let run = f.callable("Probe", "run", DispatchSide::Class);
    let result_ty = f.binding(run, "result").current.ty().expect("HKT result");
    f.assert_type(result_ty, crate::semantic::support::applied("List", [crate::semantic::support::nominal("Int")]));
    let call = f.expression(run, "Probe.keep([1])");
    assert!(matches!(call.status, AnalysisStatus::Ready), "{call:#?}");
    assert_eq!(f.binding(run, "result").current.ty(), Some(result_ty));
    f.assert_no_error_diagnostics();
}

#[test]
fn wrong_kind_higher_kinded_argument_is_rejected_structurally() {
    let f = Fixture::new(
        r#"
class Probe {
  Self.keep<F: Type -> Type, A>(_ value: F<A>) -> F<A> { value }

  Self.run(_ value: Int) -> Unit {
    let bad = Probe.keep(value)
  }
}
"#,
    );
    let run = f.callable("Probe", "run", DispatchSide::Class);
    let call = f.expression(run, "Probe.keep(value)");
    assert!(!matches!(call.status, AnalysisStatus::Ready), "wrong-kind HKT call must not pass: {call:#?}");
    assert!(
        f.analysis
            .snapshot
            .all_diagnostics()
            .any(|diagnostic| diagnostic.severity == telos_semantic::diagnostic::DiagnosticSeverity::Error)
    );
}

#[test]
fn closed_tuple_shape_exposes_nested_generic_argument() {
    let f = Fixture::new(
        r#"
class Probe {
  Self.keep<T>(_ value: (T, String)) -> (T, String) { value }

  Self.run(_ value: (Int, String)) -> Unit {
    let result = Probe.keep(value)
  }
}
"#,
    );
    let run = f.callable("Probe", "run", DispatchSide::Class);
    let result = f.binding(run, "result").current.ty().expect("tuple result");
    f.assert_tuple_types(result, &[f.ty("Int"), f.ty("String")]);
    f.assert_expression_ready(f.expression(run, "Probe.keep(value)"));
    f.assert_no_error_diagnostics();
}

// Analyze the client against the actual Universe modules. Universe diagnostics
// belong to their own modules and are tracked separately from this client.
fn universe_client_fixture(source: &str) -> Fixture {
    let source: std::sync::Arc<str> = std::sync::Arc::from(source);
    let (analysis, module) = crate::semantic::support::analyze_universe_client(source.clone());
    Fixture { module, source, analysis }
}

#[test]
fn universe_future_preserves_payload_types_through_async_map_then_and_await() {
    let source = String::from(
        r#"from universe.concurrency import Future, CompletionSource

class GenericFutureProbe {
  Self.run() -> Unit {
    const created = Future.async(|| { 42 })
    const fromValue = Future.value(42)
    const pending: Future<Int> = Future()
    const awaited = created.await
    const mapped = created.map(|value| { "mapped" })
    const chained = created.then(|value| { Future.async(|| { "chained" }) })
    const nested = created.map(|value| { Future.async(|| { 7 }) })
    const unit = Future.async(|| { () })
    const cs: CompletionSource<Int> = CompletionSource()
    const csFuture = cs.future
    const resolved = cs.tryResolve(100)
    const allProbe = Future.all([created, fromValue])
    const allSettledProbe = Future.allSettled([created, fromValue])
    const raceProbe = Future.race([created, fromValue])
    const timedProbe = created.timeout(Duration.milliseconds(100))
  }
}
"#,
    );
    let f = universe_client_fixture(&source);
    let run = f.callable("GenericFutureProbe", "run", DispatchSide::Class);
    use crate::semantic::support::{applied, nominal};
    for (name, expected) in [
        ("created", applied("Future", [nominal("Int")])),
        ("fromValue", applied("Future", [nominal("Int")])),
        ("pending", applied("Future", [nominal("Int")])),
        ("mapped", applied("Future", [nominal("String")])),
        ("chained", applied("Future", [nominal("String")])),
        ("nested", applied("Future", [applied("Future", [nominal("Int")])])),
        ("cs", applied("CompletionSource", [nominal("Int")])),
        ("csFuture", applied("Future", [nominal("Int")])),
        ("resolved", nominal("Bool")),
        ("allProbe", applied("Future", [applied("List", [nominal("Int")])])),
        (
            "allSettledProbe",
            applied("Future", [applied("List", [applied("Result", [nominal("Int"), nominal("Error")])])]),
        ),
        ("raceProbe", applied("Future", [nominal("Int")])),
        ("timedProbe", applied("Future", [nominal("Int")])),
    ] {
        let ty = f.binding(run, name).current.ty().unwrap_or_else(|| panic!("{name} must retain a formal type"));
        f.assert_type(ty, expected);
    }
    assert_eq!(f.binding(run, "awaited").current.ty(), Some(f.ty("Int")));
    let unit = f.binding(run, "unit").current.ty().expect("Future<Unit>");
    let telos_semantic::types::TypeData::Applied { arguments, .. } = f.analysis.snapshot.store.get(unit) else {
        panic!("expected applied Future<Unit>");
    };
    assert_eq!(
        arguments.as_ref(),
        &[telos_semantic::types::store::StaticArgument::Term(f.analysis.snapshot.store.unit())]
    );
    assert!(
        !f.analysis
            .snapshot
            .diagnostics_for(&f.module)
            .unwrap_or(&[])
            .iter()
            .any(|diagnostic| diagnostic.severity == telos_semantic::diagnostic::DiagnosticSeverity::Error),
        "client diagnostics: {:?}",
        f.analysis.snapshot.diagnostics_for(&f.module)
    );
}

#[test]
fn universe_future_rejects_incompatible_settlement_chaining_and_recovery() {
    let source = String::from(
        r#"from universe.concurrency import Future, CompletionSource

class InvalidFutureProbe {
  Self.run(_ input: Future<Int>, _ cs: CompletionSource<Int>) -> Unit {
    input.settleValue("wrong")
    input.then(|value| { 42 })
    input.catch(|error| { "wrong" })
    cs.tryResolve("wrong")
  }
}
"#,
    );
    let f = universe_client_fixture(&source);
    for expression in [
        "input.settleValue(\"wrong\")",
        "input.then(|value| { 42 })",
        "input.catch(|error| { \"wrong\" })",
        "cs.tryResolve(\"wrong\")",
    ] {
        let start = source.find(expression).expect("probe expression");
        let end = start + expression.len();
        assert!(
            f.analysis.snapshot.all_diagnostics().any(|diagnostic| {
                diagnostic.severity == telos_semantic::diagnostic::DiagnosticSeverity::Error
                    && diagnostic.primary_range.start < end
                    && diagnostic.primary_range.end > start
            }),
            "{expression} must be rejected, diagnostics: {:?}",
            f.analysis.snapshot.diagnostics,
        );
    }
}

/// LAW: unsaturated generic constructors in proper-type positions emit clean
/// diagnostics (`AnnotationUnsaturatedConstructor`) without compiler or type-store panic.
#[test]
fn unsaturated_generic_constructors_are_cleanly_rejected_in_proper_type_positions() {
    let source = format!(
        "{}\n{}",
        include_str!(concat!(env!("CARGO_MANIFEST_DIR"), "/../packages/universe/src/concurrency/fiber.telos")),
        r#"
class ProperTypeProbe {
  Self.run(_ bareFuture: Future, _ unionWithBare: Future | Int) -> Unit {
  }
}
"#,
    );
    let f = Fixture::new(&source);
    let diagnostics: Vec<_> = f
        .analysis
        .snapshot
        .all_diagnostics()
        .filter(|d| d.severity == telos_semantic::diagnostic::DiagnosticSeverity::Error)
        .collect();
    assert!(!diagnostics.is_empty(), "bare generic constructor must emit diagnostics");
    let codes: Vec<_> = diagnostics.iter().map(|d| d.code).collect();
    assert!(
        codes.contains(&DiagnosticCode::KindExpectedType),
        "bare parameter annotation must emit KindExpectedType; codes: {:?}",
        codes
    );
    assert!(
        codes.contains(&DiagnosticCode::AnnotationUnsaturatedConstructor),
        "union member position must emit AnnotationUnsaturatedConstructor; codes: {:?}",
        codes
    );
}

/// LAW: generic callable return inference successfully solves `R` from exact-domain
/// callables, establishing why arbitrary parameter packs require full pack polymorphism.
#[test]
fn generic_callable_return_inference_requires_exact_parameter_domain() {
    let f = Fixture::new(
        r#"
class CallableProbe {
  Self.spawnZero<R>(_ body: () -> R) -> R {
    body()
  }

  Self.spawnUnary<A, R>(_ body: (A) -> R, _ arg: A) -> R {
    body(arg)
  }

  Self.run() -> Unit {
    const a = CallableProbe.spawnZero(|| { 42 })
    const b = CallableProbe.spawnUnary(|x| { "res:" + x.toString }, 10)
  }
}
"#,
    );
    let run = f.callable("CallableProbe", "run", DispatchSide::Class);
    assert_eq!(f.binding(run, "a").current.ty(), Some(f.ty("Int")));
    assert_eq!(f.binding(run, "b").current.ty(), Some(f.ty("String")));
    f.assert_no_error_diagnostics();
}

#[test]
fn generic_pack_query_constructor_preserves_abstract_field_lane() {
    let f = Fixture::new(
        r#"
data PackQuery<*Goals> { goals: (*Goals,) }
impl<*Goals> PackQuery<*Goals> {
  Self.of(*goals: *Goals) -> Self { PackQuery { goals: goals } }
}
"#,
    );
    f.assert_no_error_diagnostics();
}

#[test]
fn abstract_pack_map_is_valid_in_parameters_and_record_fields() {
    let f = Fixture::new(
        r#"
type Wrap<T> = List<T>
data PackPredicate<*Ts>(_ tag: Int)
data PackRelationship<*Ts> {
  predicate: PackPredicate<*Ts>,
  args: (*(Ts::Map<Wrap>),),
}
impl<*Ts> PackPredicate<*Ts> {
  call(*args: *(Ts::Map<Wrap>)) -> PackRelationship<*Ts> {
    PackRelationship { predicate: self, args: args }
  }
}
"#,
    );
    f.assert_no_error_diagnostics();
}

/// Builds a predicate whose rest parameter uses `lane` as an element contract
/// while the constructed relationship stores `lane` as a whole Pack lane.
fn pack_element_contract_fixture(lane: &str) -> Fixture {
    Fixture::new(&format!(
        r#"
type Wrap<T> = List<T>
data PackPredicate<*Ts>(_ tag: Int)
data PackRelationship<*Ts> {{
  predicate: PackPredicate<*Ts>,
  args: ({lane},),
}}
impl<*Ts> PackPredicate<*Ts> {{
  call(*args: ({lane},)) -> PackRelationship<*Ts> {{
    PackRelationship {{ predicate: self, args: args }}
  }}
}}
"#
    ))
}

/// LAW: `*args: Pack<...>` declares each entry to be a Pack, so the captured
/// binding is not the whole lane.
#[test]
fn rest_pack_element_contract_is_not_a_whole_lane() {
    use telos_semantic::diagnostic::DiagnosticCode;

    let f = pack_element_contract_fixture("*Ts");
    assert!(!f.diagnostics(DiagnosticCode::GenericInferenceConflict).is_empty());
}

/// LAW: the element-contract rule holds when the lane is a mapped projection.
#[test]
fn rest_pack_element_contract_is_not_a_whole_mapped_lane() {
    let f = pack_element_contract_fixture("*(Ts::Map<Wrap>)");
    assert!(
        f.analysis.snapshot.has_errors(),
        "mapped element contract must reject the whole lane: {:?}",
        f.analysis.snapshot.diagnostics
    );
}

/// LAW: a bare data component read has the type `self.name` has, so inside
/// `impl<T>` it carries the impl's `T` and not the declaration's own parameter.
#[test]
fn generic_impl_bare_component_read_carries_impl_parameter() {
    let f = Fixture::new(
        r#"
data Node<T> {
  Empty
  Entry(_ value: T, _ rest: Node<T>)
}
data Seq<T>(nodes: Node<T>, count: Int)
impl<T> Seq<T> {
  prepending(_ value: T) -> Self {
    Seq<T>(nodes: Node<T>::Entry(value, nodes), count: count)
  }
  throughSelf(_ value: T) -> Self {
    Seq<T>(nodes: Node<T>::Entry(value, self.nodes), count: self.count)
  }
  rest -> Self {
    match nodes {
      Node::Empty => self
      Node::Entry(_, tail) => Seq<T>(nodes: tail, count: count)
    }
  }
}
"#,
    );
    f.assert_no_error_diagnostics();
}

/// LAW: a conformance body has a receiver, so a bare name that resolves nowhere
/// else reaches the implementing type through implicit `self`.
#[test]
fn conformance_body_bare_name_reaches_implicit_receiver() {
    let f = Fixture::new(
        r#"
trait Measured {
  size -> Int
  sizeAgain() -> Int
}
data Box<T>(_ value: T, count: Int)
impl<T> Box<T> {
  helper() -> Int { count }
}
impl<T> Measured for Box<T> {
  size -> Int = count
  sizeAgain() -> Int { helper() }
}
"#,
    );
    f.assert_no_error_diagnostics();
}

/// LAW: implicit `self` in a conformance body does not hide a genuine miss.
#[test]
fn conformance_body_unknown_bare_name_stays_unresolved() {
    use telos_semantic::diagnostic::DiagnosticCode;

    let f = Fixture::new(
        r#"
trait Measured {
  size -> Int
}
data Box(count: Int)
impl Measured for Box {
  size -> Int = missing
}
"#,
    );
    assert!(!f.diagnostics(DiagnosticCode::NameUnresolved).is_empty());
}

#[test]
fn generic_pack_contributions_expand_concrete_types_in_applied_arguments() {
    let f = Fixture::new(
        r#"
data PackCarrier<*Ts>()
class PackConsumer {
  Self.accept(_ value: PackCarrier<*(Int, String)>) -> Unit { () }
}
"#,
    );
    f.assert_no_error_diagnostics();
}

#[test]
fn mapped_pack_record_constructor_inference_is_field_order_independent() {
    for fields in [
        "predicate: OrderedPredicate<*Ts>, args: (*(Ts::Map<Wrap>),)",
        "args: (*(Ts::Map<Wrap>),), predicate: OrderedPredicate<*Ts>",
    ] {
        for values in ["predicate: self, args: args", "args: args, predicate: self"] {
            let source = format!(
                r#"
data PackVariable<T>(_ marker: Int)
type Wrap<T> = T | PackVariable<T>
data OrderedPredicate<*Ts>(_ marker: Int)
data OrderedRelationship<*Ts> {{ {fields} }}
impl<*Ts> OrderedPredicate<*Ts> {{
  call(*args: *(Ts::Map<Wrap>)) -> OrderedRelationship<*Ts> {{
    OrderedRelationship {{ {values} }}
  }}
}}
"#
            );
            let f = Fixture::new(&source);
            f.assert_no_error_diagnostics();
        }
    }
}

/// LAW: generic rest calls with whole-lane parameter annotations (*goals: *Goals)
/// infer exact empty and heterogeneous pack lanes.
#[test]
fn generic_pack_query_infers_empty_and_heterogeneous_goal_lanes() {
    use telos_semantic::types::store::TypeData;
    let f = Fixture::new(
        r#"
data GoalQuery<*Goals> { goals: (*Goals,) }
impl<*Goals> GoalQuery<*Goals> {
  Self.of(*goals: *Goals) -> Self { GoalQuery { goals: goals } }
}
class QueryProbe {
  Self.run() -> Unit {
    const empty = GoalQuery.of()
    const mixed = GoalQuery.of(1, "two")
  }
}
"#,
    );
    f.assert_no_error_diagnostics();
    let run = f.callable("QueryProbe", "run", DispatchSide::Class);
    for (binding, expected) in [("empty", vec![]), ("mixed", vec![f.ty("Int"), f.ty("String")])] {
        let ty = f.binding(run, binding).current.ty().expect("inferred Query result");
        let TypeData::Applied { arguments, .. } = f.analysis.snapshot.store.get(ty) else {
            panic!("expected specialized Query");
        };
        let lane = arguments[0].as_type_id().expect("type-pack argument retains its domain");
        let TypeData::TypePack(elements) = f.analysis.snapshot.store.get(lane) else {
            panic!("expected positional type pack");
        };
        assert_eq!(elements.as_ref(), expected.as_slice());
    }
}

#[test]
fn rigid_generic_parameter_return_and_binding_mismatches_are_refuted() {
    let f = Fixture::new(
        r#"
fn wrongReturn<T>(_ x: T) -> String { x }
fn wrongLiteral<T>() -> T { 1 }
fn wrongCrossParam<T, U>(_ x: T) -> U { x }
fn wrongEquivalentCycle<T, U>(_ x: T) -> String where T == U { x }

class Crate<V> {
  _v: V
  init Self(_ v: V) { _v = v }
}
impl<E> Crate<List<E>> {
  bad() -> E { _v }
}

fn wrongBindingAndAssign<T>(_ x: T) -> Unit {
  let s: String = x
  let mut m: String = "ok"
  m = x
}
"#,
    );
    let return_mismatches = f.diagnostics(DiagnosticCode::ReturnMismatch);
    assert_eq!(return_mismatches.len(), 5, "expected 5 ReturnMismatch diagnostics: {:?}", f.analysis.snapshot.diagnostics);
    assert_eq!(
        f.diagnostics(DiagnosticCode::BindingInitializerMismatch).len(),
        1,
        "expected BindingInitializerMismatch: {:?}",
        f.analysis.snapshot.diagnostics
    );
    assert_eq!(
        f.diagnostics(DiagnosticCode::AssignmentMismatch).len(),
        1,
        "expected AssignmentMismatch: {:?}",
        f.analysis.snapshot.diagnostics
    );
}

#[test]
fn valid_bounded_equivalent_and_inferred_generics_still_pass() {
    let f = Fixture::new(
        r#"
base class Animal {
  init Self() {}
}
class Dog is Animal {
  init Self() { super() }
}
trait Tag {
  tag() -> Int
}

fn identity<T>(_ x: T) -> T { x }
fn neverToParam<T>() -> T { throw Error("never") }
fn paramToAny<T>(_ x: T) -> Any { x }
fn paramToUnion<T>(_ x: T) -> T | Int { x }
fn boundedUpper<T>(_ x: T) -> Animal where T <: Animal {
  let mut holder: Animal = x
  if true {
    holder = x
  }
  holder
}
fn transitiveUpper<T, U>(_ x: T) -> Animal where T == U, U <: Animal { x }
fn equivalentLower<T>(_ d: Dog) -> T where T == Animal { d }
fn traitBoundExistential<T>(_ x: T) -> any Tag where T |= Tag { x }

class InferenceProbe {
  Self.useInference() -> Unit {
    let i = identity(1)
    let s = identity("ok")
    let d = boundedUpper(Dog())
  }
}
"#,
    );
    f.assert_no_error_diagnostics();
    let use_inf = f.callable("InferenceProbe", "useInference", DispatchSide::Class);
    assert_eq!(f.binding(use_inf, "i").current.ty(), Some(f.ty("Int")));
    assert_eq!(f.binding(use_inf, "s").current.ty(), Some(f.ty("String")));
    assert_eq!(f.binding(use_inf, "d").current.ty(), Some(f.ty("Animal")));
}
