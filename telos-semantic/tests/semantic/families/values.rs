use std::sync::Arc;

use telos_common::selector::{Selector, SelectorKind, SelectorSlot};
use telos_modules::identity::ModuleId;
use telos_semantic::AssociatedMemberId;
use telos_semantic::analyze_single_module;
use telos_semantic::checker::{AssociatedResolutionKind, CallableReferenceResolutionKind};
use telos_semantic::identity::{CallableId, DeclarationId, DispatchSide, VariantId};
use telos_semantic::types::denotation::{AssociatedValueDenotation, SemanticDenotation};

#[test]
fn captured_variant_family_preserves_exact_authorized_member_shapes() {
    let module = ModuleId::universe_root();
    let source: Arc<str> = Arc::from(
        r#"
data Weird {
  Marker
  Marker()
  Marker(_ value: Int)
}
class Probe {
  Self.run() -> Unit { let family = &Weird::Marker... }
}
"#,
    );
    let parsed = telos_ast::parse(&source, 0);
    assert!(parsed.errors.is_empty(), "parse errors: {:#?}", parsed.errors);
    let analysis = analyze_single_module(module.clone(), source.clone(), Arc::new(parsed.program)).expect("semantic test analysis should succeed");
    let probe = DeclarationId::new(module.clone(), "Probe".into());
    let run = CallableId::new(probe, Selector::method("run", []).expect("run selector"), DispatchSide::Class);
    let callable = analysis.snapshot.callable_analyses.get(&run).expect("Probe.run analysis");
    let expression = callable
        .expressions
        .values()
        .find(|candidate| source.get(candidate.range.start..candidate.range.end) == Some("&Weird::Marker..."))
        .expect("family capture expression");
    let reference = callable.callable_reference_resolutions.get(&expression.id).expect("family resolution");
    let CallableReferenceResolutionKind::Associated(resolution) = &reference.kind else {
        panic!("expected associated callable reference resolution, got {:?}", reference.kind);
    };

    let AssociatedResolutionKind::Family { members, .. } = &resolution.kind else {
        panic!("expected family resolution, got {:?}", resolution.kind);
    };
    assert_eq!(members.len(), 3);
    assert!(members.iter().any(|member| member.operation.kind == SelectorKind::Getter));
    assert!(
        members
            .iter()
            .any(|member| member.operation.kind == SelectorKind::Method && member.operation.slots.is_empty())
    );
    assert!(
        members
            .iter()
            .any(|member| member.operation.kind == SelectorKind::Method && member.operation.slots.as_ref() == [SelectorSlot::Positional])
    );

    let SemanticDenotation::AssociatedValue(denotation) = expression.denotation.as_ref().expect("captured denotation") else {
        panic!("expected captured family denotation, got {:?}", expression.denotation);
    };
    let AssociatedValueDenotation::Family { members: captured, .. } = &**denotation else {
        panic!("expected captured family denotation, got {:?}", expression.denotation);
    };
    assert_eq!(captured.len(), 3);
    assert!(
        captured
            .iter()
            .all(|member| matches!(member.member, AssociatedMemberId::Variant(VariantId { .. })))
    );
}

#[test]
fn bound_subscript_reference_publishes_subscript_family_member() {
    let module = ModuleId::universe_root();
    let source: Arc<str> = Arc::from(
        r#"
class Table {
  [_ index: Int] -> Int { index }
  [_ index: Int]=(_ value: Int) { value }
}
class Probe {
  Self.run() -> Int {
    let table = Table()
    let family = &table[_]
    family[1]
  }
}
"#,
    );
    let parsed = telos_ast::parse(&source, 0);
    assert!(parsed.errors.is_empty(), "parse errors: {:#?}", parsed.errors);
    let analysis = analyze_single_module(module, source, Arc::new(parsed.program)).expect("semantic test analysis should succeed");
    assert!(!analysis.snapshot.has_errors(), "diagnostics: {:?}", analysis.snapshot.diagnostics);
}

#[test]
fn bound_and_associated_data_component_references_share_target_and_getter_shape() {
    let module = ModuleId::universe_root();
    let source: Arc<str> = Arc::from(
        r#"
data Version(_ major: Int, minor: Int)
class Probe {
  Self.inspect(_ value: Version) -> Unit {
    let boundRef = &value.major
    let assocRef = &Version::major
  }
}
"#,
    );
    let parsed = telos_ast::parse(&source, 0);
    assert!(parsed.errors.is_empty(), "parse errors: {:#?}", parsed.errors);
    let analysis = analyze_single_module(module.clone(), source.clone(), Arc::new(parsed.program)).expect("semantic test analysis should succeed");
    assert!(
        !analysis.snapshot.has_errors(),
        "unexpected errors: {:#?}",
        analysis.snapshot.diagnostics
    );
    let probe = DeclarationId::new(module.clone(), "Probe".into());
    let inspect = CallableId::new(probe, Selector::method("inspect", [SelectorSlot::Positional]).expect("inspect selector"), DispatchSide::Class);
    let callable = analysis.snapshot.callable_analyses.get(&inspect).expect("Probe.inspect analysis");

    let bound_expr = callable
        .expressions
        .values()
        .find(|candidate| source.get(candidate.range.start..candidate.range.end) == Some("&value.major"))
        .expect("bound component reference expression");
    let assoc_expr = callable
        .expressions
        .values()
        .find(|candidate| source.get(candidate.range.start..candidate.range.end) == Some("&Version::major"))
        .expect("associated component reference expression");

    let bound_res = callable.callable_reference_resolutions.get(&bound_expr.id).expect("bound resolution");
    let assoc_res = callable.callable_reference_resolutions.get(&assoc_expr.id).expect("associated resolution");

    let CallableReferenceResolutionKind::BoundFamily { members, .. } = &bound_res.kind else {
        panic!("expected bound family resolution, got {:?}", bound_res.kind);
    };
    assert_eq!(members.len(), 1);
    assert_eq!(members[0].operation, telos_semantic::types::family::FamilyOperationShape::getter());
    let telos_semantic::identity::InvocationTargetId::DataComponent(bound_component) = &members[0].target else {
        panic!("expected DataComponent target, got {:?}", members[0].target);
    };

    let CallableReferenceResolutionKind::Associated(assoc_res) = &assoc_res.kind else {
        panic!("expected associated resolution, got {:?}", assoc_res.kind);
    };
    let AssociatedResolutionKind::ExactCallable {
        member: AssociatedMemberId::DataComponent(assoc_component),
        target: telos_semantic::identity::InvocationTargetId::DataComponent(assoc_target),
        callable_type,
    } = &assoc_res.kind
    else {
        panic!("expected ExactCallable(DataComponent), got {:?}", assoc_res.kind);
    };
    assert_eq!(bound_component, assoc_component);
    assert_eq!(bound_component, assoc_target);
    assert!(matches!(
        analysis.snapshot.store.get(*callable_type),
        telos_semantic::types::store::TypeData::Callable(call) if call.parameters.len() == 1
    ));
}
