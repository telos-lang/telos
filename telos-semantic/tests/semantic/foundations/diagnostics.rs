use crate::semantic::support::Fixture;
use telos_common::range::SourceRange;
use telos_semantic::diagnostic::{DiagnosticCode, DiagnosticFix, DiagnosticSeverity, ExplanationRef, SemanticDiagnostic};
use telos_semantic::identity::{DiagnosticCauseId, DispatchSide, ExplanationId, ModuleId};

#[test]
fn test_structured_diagnostic_extensions() {
    let range = SourceRange { start: 5, end: 15 };
    let callable = telos_semantic::identity::CallableId::new(
        telos_semantic::identity::DeclarationId::new(ModuleId::universe_root(), "Probe".into()),
        telos_common::selector::Selector::getter("run").unwrap(),
        DispatchSide::Class,
    );
    let explanation = ExplanationRef::new(callable, ExplanationId(42));
    let diag = SemanticDiagnostic::error_in(ModuleId::universe_root(), DiagnosticCode::TypeMismatch, "type mismatch occurred", range)
        .with_note("expected Int, found String")
        .with_help("try converting with asInt")
        .with_explanation(explanation.clone())
        .with_fix(DiagnosticFix::replacement("replace with asInt", range, "x.asInt"))
        .with_root_cause(DiagnosticCauseId(1));

    assert_eq!(diag.severity, DiagnosticSeverity::Error);
    assert_eq!(diag.notes.len(), 1);
    assert_eq!(diag.helps.len(), 1);
    assert_eq!(diag.explanations, vec![explanation]);
    assert_eq!(diag.fixes.len(), 1);
    assert_eq!(diag.fixes[0].message, "replace with asInt");
    assert_eq!(diag.root_cause, Some(DiagnosticCauseId(1)));

    let rendered = diag.render(Some("let x = \"hello\""), Some("test.telos"));
    assert!(rendered.contains("type mismatch occurred"));
}

#[test]
fn explanation_refs_disambiguate_callable_local_ids() {
    let fixture = Fixture::new(
        r#"
class Probe {
  Self.first() -> Int {
    1
  }

  Self.second() -> String {
    "two"
  }
}
"#,
    );

    let first = fixture.callable("Probe", "first", DispatchSide::Class);
    let second = fixture.callable("Probe", "second", DispatchSide::Class);
    let first_expression = fixture.expression(first, "1");
    let second_expression = fixture.expression(second, "\"two\"");

    let first_id = first_expression.explanation.expect("first expression explanation");
    let second_id = second_expression.explanation.expect("second expression explanation");
    // The expression's explanation need not be the first node allocated.
    // Exercise actual expression references, then a shared local coordinate
    // independently of allocation order.

    let first_ref = ExplanationRef::new(first.callable.clone(), first_id);
    let second_ref = ExplanationRef::new(second.callable.clone(), second_id);

    let first_node = fixture.analysis.snapshot.explanation_node(&first_ref).expect("first explanation node");
    let second_node = fixture.analysis.snapshot.explanation_node(&second_ref).expect("second explanation node");

    assert_ne!(first_ref.callable, second_ref.callable);
    assert_ne!(first_node.step, second_node.step);
    assert!(std::ptr::eq(first_node, first.explanations.get(first_id).unwrap()));
    assert!(std::ptr::eq(second_node, second.explanations.get(second_id).unwrap()));

    let shared = first
        .explanations
        .iter()
        .map(|(id, _)| *id)
        .find(|id| second.explanations.get(*id).is_some())
        .expect("independent callable arenas must share a local coordinate");
    let first_shared = ExplanationRef::new(first.callable.clone(), shared);
    let second_shared = ExplanationRef::new(second.callable.clone(), shared);
    let first_shared_node = fixture.analysis.snapshot.explanation_node(&first_shared).unwrap();
    let second_shared_node = fixture.analysis.snapshot.explanation_node(&second_shared).unwrap();
    assert!(std::ptr::eq(first_shared_node, first.explanations.get(shared).unwrap()));
    assert!(std::ptr::eq(second_shared_node, second.explanations.get(shared).unwrap()));
    assert!(!std::ptr::eq(first_shared_node, second_shared_node));

    assert!(std::ptr::eq(
        fixture.analysis.snapshot.explanation_arena(&first_ref.callable).unwrap(),
        first.explanations.as_ref()
    ));
    assert!(std::ptr::eq(
        fixture.analysis.snapshot.explanation_arena(&second_ref.callable).unwrap(),
        second.explanations.as_ref()
    ));
}
