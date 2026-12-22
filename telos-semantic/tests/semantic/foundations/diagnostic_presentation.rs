use crate::semantic::support::Fixture;
use telos_semantic::types::evidence::EvidenceStatus;
use telos_semantic::{DerivationRule, DiagnosticCode, DiagnosticDetail, DiagnosticPresenter, PresentedLabelRole};

#[test]
fn binding_mismatch_presentation_is_specialized_and_trace_is_deterministic() {
    let fixture = Fixture::new(
        r#"
class CellNum { init Self() {} }
class Probe {
  Self.run() -> Unit {
    let value: Int = CellNum()
  }
}
"#,
    );
    let diagnostic = fixture
        .diagnostics(DiagnosticCode::BindingInitializerMismatch)
        .into_iter()
        .next()
        .expect("binding mismatch diagnostic");
    let presenter = DiagnosticPresenter::new(&fixture.analysis.snapshot);

    let explained = presenter.present(diagnostic, DiagnosticDetail::Explain);
    assert_eq!(explained.headline, "initializer conflicts with declared type");
    assert!(explained.labels.iter().any(|label| label.role == PresentedLabelRole::Required));
    assert!(explained.labels.iter().any(|label| label.role == PresentedLabelRole::Established));
    assert!(explained.explanation.iter().any(|line| line.text.contains("constructor")));
    assert!(
        explained
            .explanation
            .iter()
            .any(|line| line.text.contains("specialized") || line.text.contains("not assignable"))
    );
    assert!(explained.guidance.iter().any(|line| line.text.contains("CellNum")));

    let first = presenter.present(diagnostic, DiagnosticDetail::Trace);
    let second = presenter.present(diagnostic, DiagnosticDetail::Trace);
    assert_eq!(first.trace, second.trace);
    assert!(first.trace.iter().any(|node| node.rule == DerivationRule::TypeRelation));
    assert!(first.trace.iter().any(|node| node.rule == DerivationRule::CallableSelection));
}

#[test]
fn expected_context_selection_is_not_presented_as_underconstrained() {
    let fixture = Fixture::new(
        r#"
class Probe {
  Self.make<T>() -> T { 42 }

  Self.run() -> Unit {
    let value: Int = Probe.make()
  }
}
"#,
    );
    let run = fixture.callable("Probe", "run", telos_semantic::identity::DispatchSide::Class);
    let call = fixture.expression(run, "Probe.make()");
    assert_eq!(call.knowledge.ty(), Some(fixture.ty("Int")));
    assert_eq!(call.knowledge.status(), Some(EvidenceStatus::Assumed));
    fixture.assert_no_diagnostic(DiagnosticCode::GenericInferenceUnderconstrained);
}

#[test]
fn record_row_lacks_violation_presentation_is_stable_and_hides_solver_ids() {
    let fixture = Fixture::new(
        r#"
class Probe {
  Self.tagged<**R>(
      _ value: { name: String, **R }
  ) -> { name: String, tag: String, **R } where R: RecordFields {
      { **value, tag: "entity" }
  }

  Self.run() -> Unit {
      let result = Probe.tagged({ name: "Telos", tag: "existing" })
  }
}
"#,
    );
    let diagnostic = fixture
        .diagnostics(DiagnosticCode::RecordRowLacksViolation)
        .into_iter()
        .next()
        .expect("record row lacks diagnostic");
    let presenter = DiagnosticPresenter::new(&fixture.analysis.snapshot);
    let presented = presenter.present(diagnostic, DiagnosticDetail::Explain);

    assert_eq!(presented.headline, "record row contains a forbidden field");
    assert!(diagnostic.message.contains("tag"));
    assert!(!diagnostic.message.contains("RecordRowVarId"));
    assert!(!diagnostic.message.contains("InferVarId"));
}

#[test]
fn record_row_lacks_unproven_presentation_is_stable_and_names_the_row_field() {
    let fixture = Fixture::new(
        r#"
class Probe {
  Self.extend<**R>(_ value: { known: Int, **R }) -> Unit where R: RecordFields {
    let result = { **value, tag: true }
  }
}
"#,
    );
    let diagnostic = fixture
        .diagnostics(DiagnosticCode::RecordRowLacksUnproven)
        .into_iter()
        .next()
        .expect("unproven record row lack diagnostic");
    let presenter = DiagnosticPresenter::new(&fixture.analysis.snapshot);
    let presented = presenter.present(diagnostic, DiagnosticDetail::Explain);

    assert_eq!(presented.headline, "record extension requires a disjoint row field");
    assert!(diagnostic.message.contains("R"));
    assert!(diagnostic.message.contains("tag"));
    assert!(!diagnostic.message.contains("RecordRowVarId"));
}

#[test]
fn compact_and_explain_are_projections_of_the_same_semantic_diagnostic() {
    let fixture = Fixture::new(
        r#"
class CellNum {
  Self.fromInt(_ value: Int) -> CellNum { CellNum() }
  init Self() {}
}
class Probe {
  Self.run() -> Unit {
    let value = CellNum.fromInt("bad")
  }
}
"#,
    );
    let diagnostic = fixture
        .diagnostics(DiagnosticCode::ArgumentMismatch)
        .into_iter()
        .next()
        .expect("argument mismatch diagnostic");
    let presenter = DiagnosticPresenter::new(&fixture.analysis.snapshot);
    let compact = presenter.present(diagnostic, DiagnosticDetail::Compact);
    let explain = presenter.present(diagnostic, DiagnosticDetail::Explain);

    assert_eq!(compact.code, explain.code);
    assert_eq!(compact.severity, explain.severity);
    assert_eq!(compact.headline, explain.headline);
    assert_eq!(compact.primary, explain.primary);
    assert!(compact.explanation.len() <= 2);
    assert!(explain.explanation.len() >= compact.explanation.len());
}

#[test]
fn advisory_isolation_strictly_excludes_advisory_context_on_formal_contradiction() {
    let fixture = Fixture::new(
        r#"
class Probe {
  Self.run() -> Unit {
    let x: Int = "not an int"
  }
}
"#,
    );
    let diagnostic = fixture
        .diagnostics(DiagnosticCode::BindingInitializerMismatch)
        .into_iter()
        .next()
        .expect("binding mismatch diagnostic");
    let presenter = DiagnosticPresenter::new(&fixture.analysis.snapshot);
    let presented = presenter.present(diagnostic, DiagnosticDetail::Explain);

    // Formally refuted cases must NEVER attach advisory context.
    assert!(
        presented.context.is_empty(),
        "formal contradiction must have empty advisory context, got: {:?}",
        presented.context
    );
}

#[test]
fn call_shape_presentation_has_clear_guidance() {
    let fixture = Fixture::new(
        r#"
class Probe {
  Self.run(f: (Int, String) -> Int) -> Unit {
    let x = f(1)
  }
}
"#,
    );
    let diagnostic = fixture
        .diagnostics(DiagnosticCode::CallShapeMismatch)
        .into_iter()
        .next()
        .expect("call shape diagnostic");
    let presenter = DiagnosticPresenter::new(&fixture.analysis.snapshot);
    let presented = presenter.present(diagnostic, DiagnosticDetail::Explain);

    assert_eq!(presented.code, DiagnosticCode::CallShapeMismatch);
    assert!(
        presented.explanation.iter().any(|line| line.text.contains("missing required argument")),
        "explanation should describe missing argument: {:?}",
        presented.explanation
    );
}

#[test]
fn machine_names_are_stable() {
    assert_eq!(DerivationRule::TypeRelation.as_str(), "type_relation");
    assert_eq!(telos_semantic::EvidenceStatus::Established.as_str(), "established");
    assert_eq!(telos_semantic::EvidenceOrigin::ConstructorSemantics.as_str(), "constructor_semantics");
    assert_eq!(PresentedLabelRole::Required.as_str(), "required");
}
