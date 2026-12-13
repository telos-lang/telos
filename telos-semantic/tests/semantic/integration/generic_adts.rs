use std::sync::Arc;

use telos_common::selector::Selector;
use telos_modules::identity::ModuleId;
use telos_semantic::analyze_single_module;
use telos_semantic::checker::{AssociatedResolutionKind, CallableReferenceResolutionKind};
use telos_semantic::identity::{CallableId, DeclarationId, DispatchSide};

#[test]
fn explicit_generic_enum_owner_specializes_direct_and_family_resolution() {
    let module = ModuleId::universe_root();
    let source: Arc<str> = Arc::from(
        r#"
data Option<T> {
  Some(_ value: T)
  None
}
class Probe {
  Self.direct() -> Option<Int> { Option<Int>::Some(42) }
  Self.family() -> Unit { let family = &Option<Int>::Some... }
}
"#,
    );
    let parsed = telos_ast::parse(&source, 0);
    assert!(parsed.errors.is_empty(), "parse errors: {:#?}", parsed.errors);
    let analysis = analyze_single_module(module.clone(), source.clone(), Arc::new(parsed.program)).expect("semantic test analysis should succeed");
    let probe = DeclarationId::new(module, "Probe".into());

    let direct = callable_resolution(&analysis, &source, &probe, "direct", "Option<Int>::Some(42)");
    assert!(matches!(direct.kind, AssociatedResolutionKind::StaticInvoke { .. }));
    assert!(direct.owner_form != telos_semantic::TypeId::DUMMY);

    let family = callable_resolution(&analysis, &source, &probe, "family", "&Option<Int>::Some...");
    assert!(matches!(&family.kind, AssociatedResolutionKind::Family { members, .. } if members.len() == 1));
}

#[test]
fn singleton_associated_family_value_preserves_generic_owner_evidence() {
    let module = ModuleId::universe_root();
    let source: Arc<str> = Arc::from(
        r#"
data Option<T> { Some(_ value: T) None }
class Probe {
  Self.run() -> Bool {
    let none = &Option<Int>::None
    none.value === Option<Int>::None
  }
}
"#,
    );
    let parsed = telos_ast::parse(&source, 0);
    assert!(parsed.errors.is_empty(), "parse errors: {:#?}", parsed.errors);
    let analysis = analyze_single_module(module, source, Arc::new(parsed.program)).expect("semantic analysis should succeed");
    assert!(
        analysis.snapshot.internal_incidents.is_empty(),
        "semantic incidents: {:#?}",
        analysis.snapshot.internal_incidents
    );
    assert!(
        analysis.snapshot.diagnostics.values().all(|diagnostics| diagnostics.is_empty()),
        "semantic diagnostics: {:#?}",
        analysis.snapshot.diagnostics
    );
}

fn callable_resolution<'a>(
    analysis: &'a telos_semantic::workspace::SemanticAnalysis,
    source: &str,
    probe: &DeclarationId,
    callable_name: &str,
    text: &str,
) -> &'a telos_semantic::checker::AssociatedResolution {
    let callable = CallableId::new(
        probe.clone(),
        Selector::method(callable_name, []).expect("callable selector"),
        DispatchSide::Class,
    );
    let callable_analysis = analysis.snapshot.callable_analyses.get(&callable).expect("callable analysis");
    let expression = callable_analysis
        .expressions
        .values()
        .find(|candidate| source.get(candidate.range.start..candidate.range.end) == Some(text))
        .expect("associated expression");
    if let Some(resolution) = callable_analysis.associated_resolutions.get(&expression.id) {
        return resolution;
    }
    match &callable_analysis
        .callable_reference_resolutions
        .get(&expression.id)
        .expect("callable reference resolution")
        .kind
    {
        CallableReferenceResolutionKind::Associated(resolution) => resolution.as_ref(),
        CallableReferenceResolutionKind::BoundFamily { .. } | CallableReferenceResolutionKind::UnboundFamily { .. } => {
            panic!("expected associated callable reference")
        }
    }
}
