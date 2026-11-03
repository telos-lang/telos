use std::sync::Arc;

use telos_modules::identity::ModuleId;
use telos_semantic::analyze_single_module;
use telos_semantic::diagnostic::DiagnosticCode;

#[test]
fn getter_lookup_does_not_fall_back_to_zero_argument_constructor() {
    let source: Arc<str> = Arc::from(
        r#"
data State {
  Ready()
}
class Probe {
  Self.run() -> Unit { let state = State::Ready }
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
            .any(|diagnostic| diagnostic.code == DiagnosticCode::AssociatedMemberMissing)
    );
}
