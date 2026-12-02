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
