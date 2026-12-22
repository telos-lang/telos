//! Closed-enum behavior and exact-case dispatch scenarios.

use super::support::analyze_adt;
use telos_common::selector::Selector;
use telos_modules::identity::ModuleId;
use telos_semantic::identity::{CallableOwnerId, DeclarationId, VariantId};

#[test]
fn adt_beh_01_enum_wide_method_is_published_as_root_default_and_requirement() {
    let case = analyze_adt(
        r#"
data Shape {
    Circle
    Square
}
impl Shape {
    describe() -> String { "shape" }
    area() -> Float
}
impl Shape::Circle {
    area() -> Float { 3.14 }
}
impl Shape::Square {
    area() -> Float { 1.0 }
}
"#,
    );
    let owner = DeclarationId::new(ModuleId::universe_root(), "Shape".into());
    let requirements = case
        .analysis
        .snapshot
        .enum_requirements
        .requirements
        .get(&owner)
        .expect("enum requirement table entry");
    for requirement in requirements.iter() {
        assert_eq!(
            case.analysis.snapshot.callable_signatures.get(&requirement.signature.callable),
            Some(&requirement.signature),
            "root requirements publish their declaration contract"
        );
        assert!(
            case.analysis.snapshot.callable_definitions.get(&requirement.signature.callable).is_none(),
            "an abstract root requirement has no executable body"
        );
        assert_eq!(requirement.signature.owner, owner);
        assert_eq!(requirement.signature.selector, requirement.id.selector);
    }
    let req_selector = Selector::method("area", []).expect("area selector");
    assert!(requirements.iter().any(|requirement| requirement.id.selector == req_selector));

    let default_selector = Selector::method("describe", []).expect("describe selector");
    let default_sig = case
        .analysis
        .snapshot
        .callable_signatures
        .iter()
        .find(|(_, sig)| sig.owner == owner && sig.callable.selector == default_selector)
        .map(|(_, sig)| sig)
        .expect("root default callable signature");
    assert_eq!(default_sig.callable.declaration_owner(), &owner);
}

#[test]
fn adt_beh_02_variant_override_has_exact_case_dispatch_target() {
    let case = analyze_adt(
        r#"
data Shape {
    Circle
    Square
}
impl Shape { describe() -> String { "shape" } }
impl Shape::Circle { describe() -> String { "circle" } }
"#,
    );
    let owner = DeclarationId::new(ModuleId::universe_root(), "Shape".into());
    let circle_variant = VariantId::new(owner.clone(), Selector::getter("Circle").unwrap());
    let circle = case
        .analysis
        .snapshot
        .callable_analyses
        .keys()
        .find(|callable| callable.owner == CallableOwnerId::Variant(circle_variant.clone()) && callable.selector == Selector::method("describe", []).unwrap())
        .expect("exact-case override callable");
    assert_eq!(circle.owner, CallableOwnerId::Variant(circle_variant));
}

#[test]
fn adt_beh_03_case_only_method_is_not_promised_by_root_type() {
    let case = analyze_adt(
        r#"
data Shape {
    Circle
    Square
}
impl Shape::Circle { draw() -> String { "circle" } }
"#,
    );
    let owner = DeclarationId::new(ModuleId::universe_root(), "Shape".into());
    let requirements = case
        .analysis
        .snapshot
        .enum_requirements
        .requirements
        .get(&owner)
        .expect("enum requirement table entry");
    assert!(
        !requirements
            .iter()
            .any(|requirement| requirement.id.selector == Selector::method("draw", []).unwrap())
    );
}

#[test]
fn adt_beh_04_rejected_duplicate_case_never_replaces_admitted_definition() {
    use telos_semantic::diagnostic::DiagnosticCode;
    use telos_semantic::identity::{CallableId, DispatchSide};
    use telos_semantic::impls::{CallableDefinitionOrigin, InherentImplTarget};

    let case = analyze_adt(
        r#"
data Shape {
    Circle
    Square
}
impl Shape::Circle { describe() -> String { "first" } }
impl Shape::Circle { describe() -> String { "second" } }
"#,
    );
    case.diagnostic(DiagnosticCode::ImplMemberConflict);
    let snapshot = &case.analysis.snapshot;
    let variant = case.variant_id("Shape", Selector::getter("Circle").unwrap());
    let callable = CallableId::new(
        CallableOwnerId::Variant(variant.clone()),
        Selector::method("describe", []).unwrap(),
        DispatchSide::Instance,
    );
    let definition = snapshot.callable_definitions.get(&callable).expect("admitted case definition");
    let signature = snapshot.callable_signatures.get(&callable).expect("admitted case signature");
    assert_eq!(definition.contract, signature.declaration_contract());
    let second_impl = case.source.rfind("impl Shape::Circle").unwrap();
    assert!(definition.contract.source.as_ref().expect("source provenance").range.start < second_impl);

    let members = snapshot
        .dispatch
        .get_conditional_members(&InherentImplTarget::ExactEnumCase(variant))
        .expect("admitted case dispatch members");
    assert_eq!(members.members.len(), 1);
    let member = &members.members[0];
    assert_eq!(member.callable, callable);
    assert_eq!(definition.origin, CallableDefinitionOrigin::InherentImpl(member.impl_id.clone()));
    assert_eq!(definition.source_member_index, member.source_member);
    assert_eq!(definition.contract, member.signature_template);
}
