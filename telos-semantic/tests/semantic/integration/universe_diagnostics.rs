use std::sync::Arc;
use telos_modules::{SourceId, SourceLocation, SourceRevision, WorkspaceSourceBatchMutation};
use telos_semantic::{DiagnosticCode, SemanticSnapshot, SemanticWorkspaceSession};

fn analyze(source: &str) -> Arc<telos_semantic::SemanticSnapshot> {
    let location = SourceLocation {
        source_id: SourceId("/tmp/telos-universe-diagnostics.telos".into()),
        display_path: "/tmp/telos-universe-diagnostics.telos".into(),
    };
    let mut session = SemanticWorkspaceSession::new();
    session
        .apply_module_mutations([WorkspaceSourceBatchMutation::SetOverlay {
            source: location,
            text: Arc::from(source),
            revision: SourceRevision(1),
            recovered_program: None,
        }])
        .expect("Universe diagnostic regression workspace publication")
        .snapshot
}

fn call_at_source<'a>(snapshot: &'a SemanticSnapshot, source: &str, call_text: &str) -> &'a telos_semantic::checker::analysis::ExpressionAnalysis {
    let start = source.find(call_text).unwrap_or_else(|| panic!("missing call expression `{call_text}`"));
    let end = start + call_text.len();
    snapshot
        .callable_analyses
        .values()
        .flat_map(|callable| callable.expressions.values())
        .find(|expression| expression.range.start == start && expression.range.end == end)
        .unwrap_or_else(|| panic!("missing semantic product for call `{call_text}` at {start}..{end}"))
}

fn projection_equality_source(where_item: &str, target_item: &str, extra_parameters: &str) -> String {
    let type_parameters = if extra_parameters.is_empty() {
        "I".to_owned()
    } else {
        format!("{extra_parameters}, I")
    };
    format!(
        r#"
trait ProbeIterate {{
  type Item
}}

data ProbeChain<T>()
impl<T> ProbeChain<T> {{
  Self.fromIterate<I>(_ values: I) -> ProbeChain<T>
    where I |= ProbeIterate, <I as ProbeIterate>::Item == T
  {{ ProbeChain<T>() }}
}}

class ProbeEffects {{
  Self.check<{type_parameters}>(source: I) -> Unit
    where I |= ProbeIterate, <I as ProbeIterate>::Item == {where_item}
  {{
    let result = ProbeChain<{target_item}>.fromIterate(source)
    ()
  }}
}}
"#
    )
}

#[test]
fn trait_generic_parameter_accepts_structural_static_pack_classifier() {
    let snapshot = analyze(
        r#"
trait ProbeAccepts<G: PositionalPack<Type>> {}

data ProbeCarrier<G: PositionalPack<Type>>()

impl<G: PositionalPack<Type>> ProbeAccepts<G> for ProbeCarrier<G> {}
"#,
    );

    assert!(
        !snapshot
            .all_diagnostics()
            .any(|diagnostic| diagnostic.code == DiagnosticCode::AnnotationUnsupported),
        "trait static-domain binders must use the same canonical value-parameter model as other generic owners; diagnostics: {:#?}",
        snapshot.diagnostics
    );
    assert!(!snapshot.has_errors(), "diagnostics: {:#?}", snapshot.diagnostics);
}

#[test]
fn universe_tail_while_true_without_normal_exit_does_not_return_unit() {
    let snapshot = analyze(
        r#"
class Probe {
  run() -> Int {
    while true {
      return 1
    }
  }
}
"#,
    );

    assert!(
        !snapshot.all_diagnostics().any(|diagnostic| diagnostic.code == DiagnosticCode::ReturnMismatch),
        "non-fallthrough while true must not be checked as an implicit Unit return; diagnostics: {:#?}",
        snapshot.diagnostics
    );
}

#[test]
fn universe_tail_while_true_with_break_still_checks_normal_completion() {
    let snapshot = analyze(
        r#"
class Probe {
  run() -> Int {
    while true {
      break
    }
  }
}
"#,
    );

    assert!(
        snapshot.all_diagnostics().any(|diagnostic| diagnostic.code == DiagnosticCode::ReturnMismatch),
        "a reachable break makes the loop complete normally, so the Unit tail must still be rejected; diagnostics: {:#?}",
        snapshot.diagnostics
    );
}

#[test]
fn universe_equality_constrained_constructors_accept_specialized_owners() {
    let snapshot = analyze(
        r#"
data ProbeArrow<A, B> private(_ run: (A) -> B)
impl<A, B> ProbeArrow<A, B> {
  Self(run: (A) -> B) -> ProbeArrow<A, B> { ProbeArrow<A, B>(run) }

  Self.identity() -> ProbeArrow<A, B> where A == B {
    ProbeArrow<A, A>(run: |value| { value })
  }
}

data ProbeReader<R, T> private(_ read: (R) -> T)
impl<R, T> ProbeReader<R, T> {
  Self(read: (R) -> T) -> ProbeReader<R, T> { ProbeReader<R, T>(read) }

  Self.ask() -> ProbeReader<R, T> where T == R {
    ProbeReader<R, R>(read: |environment| { environment })
  }
}

data ProbeStateStep<S, T>(state: S, value: T)
data ProbeState<S, T> private(_ run: (S) -> ProbeStateStep<S, T>)
impl<S, T> ProbeState<S, T> {
  Self(run: (S) -> ProbeStateStep<S, T>) -> ProbeState<S, T> {
    ProbeState<S, T>(run)
  }

  Self.get() -> ProbeState<S, T> where T == S {
    ProbeState<S, S>(run: |state| {
      ProbeStateStep<S, S>(state: state, value: state)
    })
  }

  Self.put(_ replacement: S) -> ProbeState<S, T> where T == Unit {
    ProbeState<S, Unit>(run: |_| {
      ProbeStateStep<S, Unit>(state: replacement, value: ())
    })
  }
}

data ProbeWriter<W, T>(value: T, log: W)
impl<W, T> ProbeWriter<W, T> {
  Self.tell(_ log: W) -> ProbeWriter<W, T> where T == Unit {
    ProbeWriter<W, Unit>(value: (), log: log)
  }
}
"#,
    );

    assert!(
        !snapshot
            .all_diagnostics()
            .any(|diagnostic| diagnostic.code == DiagnosticCode::GenericInferenceConflict),
        "equality-specialized constructors must not create generic inference conflicts; diagnostics: {:#?}",
        snapshot.diagnostics
    );
    assert!(!snapshot.has_errors(), "diagnostics: {:#?}", snapshot.diagnostics);
}
#[test]
fn universe_iterable_associated_contract_accepts_matching_iterator_evidence() {
    let snapshot = analyze(
        r#"
trait ProbeIter {
  type Item
  next -> Option<Self::Item>
}

trait ProbeIterate
  where
    Self::Cursor |= ProbeIter,
    <Self::Cursor as ProbeIter>::Item == Self::Item
{
  type Item
  type Cursor
  iter -> Self::Cursor
}

data ProbeChainIter<T>()
impl<T> ProbeChainIter<T> {
  next -> Option<T> { Option<T>::None }
}

impl<T> ProbeIter for ProbeChainIter<T> {
  type Item = T
}

data ProbeChain<T>()
impl<T> ProbeIterate for ProbeChain<T> {
  type Item = T
  type Cursor = ProbeChainIter<T>

  iter -> ProbeChainIter<T> { ProbeChainIter<T>() }
}
"#,
    );

    assert!(
        !snapshot
            .all_diagnostics()
            .any(|diagnostic| diagnostic.code == DiagnosticCode::ImplConformanceIncomplete),
        "matching associated iterator evidence must satisfy the Iterate-style trait contract; diagnostics: {:#?}",
        snapshot.diagnostics
    );
    assert!(!snapshot.has_errors(), "diagnostics: {:#?}", snapshot.diagnostics);
}

#[test]
fn universe_iterable_fold_witness_preserves_callable_generic_contract() {
    let snapshot = analyze(
        r#"
trait ProbeIter {
  type Item
  next -> Option<Self::Item>
}

trait ProbeIterate
  where
    Self::Cursor |= ProbeIter,
    <Self::Cursor as ProbeIter>::Item == Self::Item
{
  type Item
  type Cursor
  iter -> Self::Cursor
  fold<R>(initial seed: R, using f: (R, Self::Item) -> R) -> R
}

data ProbeChainIter<T>()
impl<T> ProbeChainIter<T> {
  next -> Option<T> { Option<T>::None }
}

impl<T> ProbeIter for ProbeChainIter<T> {
  type Item = T
}

data ProbeChain<T>()
impl<T> ProbeChain<T> {
  fold<R>(initial seed: R, using f: (R, T) -> R) -> R { seed }
}

impl<T> ProbeIterate for ProbeChain<T> {
  type Item = T
  type Cursor = ProbeChainIter<T>

  iter -> ProbeChainIter<T> { ProbeChainIter<T>() }
}
"#,
    );

    assert!(
        !snapshot
            .all_diagnostics()
            .any(|diagnostic| diagnostic.code == DiagnosticCode::ImplConformanceIncomplete),
        "generic fold witnesses must satisfy the Iterate-style requirement; diagnostics: {:#?}",
        snapshot.diagnostics
    );
    assert!(!snapshot.has_errors(), "diagnostics: {:#?}", snapshot.diagnostics);
}

#[test]
fn universe_higher_kinded_associated_equality_accepts_same_constructor_and_publishes_specialization() {
    let source = projection_equality_source("F<A>", "F<A>", "F: Type -> Type, A");
    let snapshot = analyze(&source);
    let call_text = "ProbeChain<F<A>>.fromIterate(source)";
    let call = call_at_source(&snapshot, &source, call_text);

    assert!(
        !snapshot
            .all_diagnostics()
            .any(|diagnostic| diagnostic.code == DiagnosticCode::GenericConstraintUnsatisfied),
        "matching HKT projection equality must pass; diagnostics: {:#?}",
        snapshot.diagnostics
    );
    assert!(!snapshot.has_errors(), "diagnostics: {:#?}", snapshot.diagnostics);
    assert!(call.call_specialization.is_some(), "accepted HKT call must publish specialization: {call:#?}");
}

#[test]
fn universe_higher_kinded_associated_equality_rejects_distinct_constructor_at_target_call() {
    let source = projection_equality_source("G<A>", "F<A>", "F: Type -> Type, G: Type -> Type, A");
    let snapshot = analyze(&source);
    let call_text = "ProbeChain<F<A>>.fromIterate(source)";
    let call = call_at_source(&snapshot, &source, call_text);
    let diagnostics = snapshot
        .all_diagnostics()
        .filter(|diagnostic| diagnostic.code == DiagnosticCode::GenericConstraintUnsatisfied)
        .collect::<Vec<_>>();

    assert_eq!(diagnostics.len(), 1, "expected one HKT equality rejection: {:#?}", snapshot.diagnostics);
    assert_eq!(
        diagnostics[0].primary_range, call.range,
        "the diagnostic must identify the target call: {:#?}",
        diagnostics[0]
    );
    assert!(
        call.call_specialization.is_none(),
        "rejected HKT call must not publish specialization: {call:#?}"
    );
}

#[test]
fn universe_scalar_associated_equality_accepts_matching_type_and_publishes_specialization() {
    let source = projection_equality_source("Float", "Float", "");
    let snapshot = analyze(&source);
    let call_text = "ProbeChain<Float>.fromIterate(source)";
    let call = call_at_source(&snapshot, &source, call_text);

    assert!(
        !snapshot
            .all_diagnostics()
            .any(|diagnostic| diagnostic.code == DiagnosticCode::GenericConstraintUnsatisfied),
        "matching scalar projection equality must pass; diagnostics: {:#?}",
        snapshot.diagnostics
    );
    assert!(!snapshot.has_errors(), "diagnostics: {:#?}", snapshot.diagnostics);
    assert!(
        call.call_specialization.is_some(),
        "accepted scalar call must publish specialization: {call:#?}"
    );
}

#[test]
fn universe_scalar_associated_equality_rejects_contradiction_at_target_call() {
    let source = projection_equality_source("Int", "Float", "");
    let snapshot = analyze(&source);
    let call_text = "ProbeChain<Float>.fromIterate(source)";
    let call = call_at_source(&snapshot, &source, call_text);
    let diagnostics = snapshot
        .all_diagnostics()
        .filter(|diagnostic| diagnostic.code == DiagnosticCode::GenericConstraintUnsatisfied)
        .collect::<Vec<_>>();

    assert_eq!(diagnostics.len(), 1, "expected one scalar equality rejection: {:#?}", snapshot.diagnostics);
    assert_eq!(
        diagnostics[0].primary_range, call.range,
        "the diagnostic must identify the target call: {:#?}",
        diagnostics[0]
    );
    assert!(
        call.call_specialization.is_none(),
        "rejected scalar call must not publish specialization: {call:#?}"
    );
}

#[test]
fn constructor_kinded_trait_arguments_are_accepted_in_conformance_heads() {
    let snapshot = analyze(
        r#"
trait ProbeConstructorWitness<F: Type -> Type> {}

data ProbeBox<T>(_ value: T)
class ProbeBoxContext {}

impl ProbeConstructorWitness<ProbeBox> for ProbeBoxContext {}
"#,
    );

    assert!(
        !snapshot.all_diagnostics().any(|diagnostic| {
            matches!(
                diagnostic.code,
                DiagnosticCode::AnnotationUnsaturatedConstructor | DiagnosticCode::AnnotationUnresolved
            )
        }),
        "constructor-kinded trait arguments must be formed at their declared kind; diagnostics: {:#?}",
        snapshot.diagnostics
    );
    assert!(!snapshot.has_errors(), "diagnostics: {:#?}", snapshot.diagnostics);
}
#[test]
fn same_owner_class_generic_dispatch_resolves_current_class() {
    let snapshot = analyze(
        r#"
class ProbeStatics {
  Self.identity<T>(_ value: T) -> T { value }

  Self.forward<T>(_ value: T) -> T {
    ProbeStatics.identity(value)
  }
}
"#,
    );

    assert!(
        !snapshot
            .all_diagnostics()
            .any(|diagnostic| diagnostic.code == DiagnosticCode::AnnotationUnresolved),
        "same-owner class generic dispatch must resolve the current class; diagnostics: {:#?}",
        snapshot.diagnostics
    );
    assert!(!snapshot.has_errors(), "diagnostics: {:#?}", snapshot.diagnostics);
}

#[test]
fn dense_storage_checked_probe_has_no_unsaturated_generic_constructor() {
    let source = format!(
        "{}\n{}",
        include_str!(concat!(env!("CARGO_MANIFEST_DIR"), "/../packages/universe/src/collection/dense_storage.telos")),
        include_str!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../telos-cli/tests/fixtures/collection_storage_probe.telos"
        )),
    );
    let snapshot = analyze(&source);
    let diagnostics = snapshot
        .all_diagnostics()
        .filter(|diagnostic| diagnostic.code == DiagnosticCode::AnnotationUnsaturatedConstructor)
        .collect::<Vec<_>>();
    assert!(
        diagnostics.is_empty(),
        "dense storage must keep every generic constructor saturated: {diagnostics:#?}"
    );
}
