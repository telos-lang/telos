use std::sync::Arc;

use telos_modules::identity::ModuleId;
use telos_semantic::analyze_single_module;
use telos_semantic::diagnostic::DiagnosticCode;

#[test]
fn associated_owner_rejects_known_runtime_value_without_type_form_denotation() {
    let source: Arc<str> = Arc::from(
        r#"
class Probe {
  Self.run() -> Dynamic {
    let value = 42
    value::missing
  }
}
"#,
    );
    let parsed = telos_ast::parse(&source, 0);
    assert!(parsed.errors.is_empty(), "parse errors: {:#?}", parsed.errors);
    let analysis = analyze_single_module(ModuleId::universe_root(), source, Arc::new(parsed.program)).expect("semantic test analysis should succeed");
    let diagnostics = analysis.snapshot.all_diagnostics().collect::<Vec<_>>();

    assert!(
        diagnostics
            .iter()
            .any(|diagnostic| diagnostic.code == DiagnosticCode::AssociatedOwnerNotTypeForm)
    );
    assert!(!diagnostics.iter().any(|diagnostic| diagnostic.code == DiagnosticCode::AssociatedFamilyMissing));
}

#[test]
fn associated_owner_generic_parameter_is_declaration_independent() {
    let source: Arc<str> = Arc::from(
        r#"
class Box<T> {
  Self.run() -> Dynamic {
    T::missing
  }
}
"#,
    );
    let parsed = telos_ast::parse(&source, 0);
    assert!(parsed.errors.is_empty(), "parse errors: {:#?}", parsed.errors);
    let analysis = analyze_single_module(ModuleId::universe_root(), source, Arc::new(parsed.program)).expect("semantic test analysis should succeed");

    assert!(
        analysis
            .snapshot
            .all_diagnostics()
            .any(|diagnostic| diagnostic.code == DiagnosticCode::AssociatedOwnerNotDeclarationBacked)
    );
}
