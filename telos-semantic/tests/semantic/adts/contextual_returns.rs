use super::support::analyze_adt;
use telos_common::selector::Selector;
use telos_semantic::checker::AssociatedResolutionKind;
use telos_semantic::diagnostic::DiagnosticCode;
use telos_semantic::identity::{CallableId, DeclarationId, DispatchSide};

#[test]
fn callable_return_contract_resolves_bare_variants() {
    let case = analyze_adt(
        r#"
class Probe {
  empty() -> Option<Int> { return None }
  populated() -> Option<Int> { return Some(42) }
}
"#,
    );

    case.assert_no_diagnostics();

    let probe = DeclarationId::new(case.module.clone(), "Probe".into());
    for (name, expected) in [("empty", "none"), ("populated", "some")] {
        let callable = CallableId::new(
            probe.clone(),
            Selector::method(name, []).expect("zero-argument method selector"),
            DispatchSide::Instance,
        );
        let body = case.analysis.snapshot.callable_analyses.get(&callable).expect("callable analysis");
        let resolved = body.associated_resolutions.values().any(|resolution| match expected {
            "none" => matches!(resolution.kind, AssociatedResolutionKind::ExactValue { .. }),
            "some" => matches!(resolution.kind, AssociatedResolutionKind::StaticInvoke { .. }),
            _ => false,
        });
        assert!(
            resolved,
            "{name} did not publish contextual variant resolution: {:#?}",
            body.associated_resolutions
        );
    }
}

#[test]
fn bare_variant_without_an_independent_owner_remains_unresolved() {
    let case = analyze_adt(
        r#"
data Status { Absent }
class Probe {
  value -> Unit { let missing = Absent }
}
"#,
    );

    let diagnostics = case.diagnostics().collect::<Vec<_>>();
    assert_eq!(diagnostics.len(), 1, "unexpected diagnostics: {diagnostics:#?}");
    assert_eq!(diagnostics[0].code, DiagnosticCode::NameUnresolved);
    assert_eq!(diagnostics[0].message, "unresolved name `Absent`");
}

#[test]
fn unannotated_prelude_none_has_owner_but_unsolved_generic_argument() {
    let case = analyze_adt(
        r#"
class Probe {
  value -> Unit { let missing = None }
}
"#,
    );
    let diagnostics = case.diagnostics().collect::<Vec<_>>();
    assert_eq!(diagnostics.len(), 1, "unexpected diagnostics: {diagnostics:#?}");
    assert_eq!(diagnostics[0].code, DiagnosticCode::AssociatedGenericUnderconstrained);
}

#[test]
fn generic_closure_with_if_else_none_and_some_infers_unfold_type_arguments() {
    let case = analyze_adt(
        r#"
class UnfoldBox<S, T>(_ state: S, _ step: (S) -> Option<(value: T, state: S)>)

fn unfold<S, T>(_ initial: S, _ step: (S) -> Option<(value: T, state: S)>) -> UnfoldBox<S, T> {
  UnfoldBox<S, T>(initial, step)
}

fn demo() -> UnfoldBox<Int, Int> {
  let a = unfold(0, |n| if n >= 3 { None } else { Option::Some((value: n, state: n + 1)) })
  a
}
"#,
    );
    case.assert_no_diagnostics();
}

#[test]
fn generic_closure_with_early_return_none_infers_unfold_type_arguments() {
    let case = analyze_adt(
        r#"
class UnfoldBox<S, T>(_ state: S, _ step: (S) -> Option<(value: T, state: S)>)

fn unfold<S, T>(_ initial: S, _ step: (S) -> Option<(value: T, state: S)>) -> UnfoldBox<S, T> {
  UnfoldBox<S, T>(initial, step)
}

fn demo() -> UnfoldBox<Int, Int> {
  let b = unfold(0, |n| {
    if n >= 3 { return None }
    Option::Some((value: n, state: n + 1))
  })
  b
}

fn genericDemo<U>(_ seed: U) -> UnfoldBox<U, U> {
  unfold(seed, |s| {
    if false { return None }
    Option::Some((value: s, state: s))
  })
}
"#,
    );
    case.assert_no_diagnostics();
}

#[test]
fn generic_closure_returning_only_none_infers_from_expected_result_type() {
    let case = analyze_adt(
        r#"
class UnfoldBox<S, T>(_ state: S, _ step: (S) -> Option<(value: T, state: S)>)

fn unfold<S, T>(_ initial: S, _ step: (S) -> Option<(value: T, state: S)>) -> UnfoldBox<S, T> {
  UnfoldBox<S, T>(initial, step)
}

fn demo() -> UnfoldBox<Int, String> {
  unfold(0, |n| None)
}
"#,
    );
    case.assert_no_diagnostics();
}

#[test]
fn in_scope_rigid_generic_parameters_are_never_replaced_in_exact_cases() {
    let case = analyze_adt(
        r#"
fn bad<T, U>(_ x: T) -> Option<U> {
  Option::Some(x)
}
"#,
    );
    let diagnostics = case.diagnostics().collect::<Vec<_>>();
    assert!(!diagnostics.is_empty(), "in-scope rigid T must not unify with distinct rigid U in Option<U>");
}
