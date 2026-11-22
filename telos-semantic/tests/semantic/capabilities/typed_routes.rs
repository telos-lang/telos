use crate::semantic::support::Fixture;
use telos_semantic::diagnostic::DiagnosticCode;

#[test]
fn bare_never_cannot_form_a_discriminating_route_slot() {
    let f = Fixture::new(
        r#"
class R {
  f(_ x: Never) -> Int { 1 }
  f(_ x: Any) -> Int { 2 }
}
"#,
    );
    f.assert_diagnostic(DiagnosticCode::RouteUntestable, 1);
}

#[test]
fn shared_bare_never_is_also_rejected() {
    let f = Fixture::new(
        r#"
class A {}
class B {}
class R {
  f(_ x: Never, _ y: A) -> Int { 1 }
  f(_ x: Never, _ y: B) -> Int { 2 }
}
"#,
    );
    assert!(!f.diagnostics(DiagnosticCode::RouteUntestable).is_empty());
}

#[test]
fn never_union_nominal_uses_the_inhabited_nominal_region() {
    let f = Fixture::new(
        r#"
class Foo {}
class R {
  f(_ x: Never | Foo) -> Int { 1 }
  f(_ x: Any) -> Int { 2 }
}
"#,
    );
    f.assert_no_diagnostic(DiagnosticCode::RouteUntestable);
    let errors = f
        .analysis
        .snapshot
        .all_diagnostics()
        .filter(|diagnostic| diagnostic.primary.module == f.module && diagnostic.severity == telos_semantic::diagnostic::DiagnosticSeverity::Error)
        .collect::<Vec<_>>();
    assert!(errors.is_empty(), "unexpected fixture errors: {errors:#?}");
}

#[test]
fn never_has_no_executable_route_predicate() {
    let mut store = telos_semantic::types::TypeStore::new();
    let never = store.never();
    let hierarchy = telos_semantic::types::relation::MapTypeHierarchy::new();
    let mut env = telos_semantic::routes::RouteRelationEnv {
        store: &mut store,
        hierarchy: &hierarchy,
    };
    assert!(env.slot_predicate(never).is_none());
}

#[test]
fn nominal_and_any_route_forms_without_universe_bootstrap() {
    use telos_common::selector::{Selector, SelectorSlot};
    use telos_semantic::core_surface::CoreDeclarationIds;
    use telos_semantic::dispatch::{CallableParameter, CallableSignature};
    use telos_semantic::identity::{CallableLocalId, DeclarationId, DispatchEntryId, DispatchSide, ModuleId};
    use telos_semantic::routes::{RouteCandidate, RouteRelationEnv, form_declared_route_set};
    use telos_semantic::types::TypeStore;
    use telos_semantic::types::evidence::{EvidenceOrigin, TypeKnowledge};
    use telos_semantic::types::relation::MapTypeHierarchy;

    let mut store = TypeStore::new();
    let any_id = CoreDeclarationIds::default().any;
    let foo_id = DeclarationId::new(ModuleId::universe_root(), "RouteFixtureFoo".into());
    let owner = DeclarationId::new(ModuleId::universe_root(), "RouteFixtureReceiver".into());
    let any = store.nominal(any_id.clone());
    let foo = store.nominal(foo_id.clone());
    let selector = Selector::method("f", vec![SelectorSlot::Positional]).unwrap();
    let entry = DispatchEntryId::new(owner, selector.clone(), DispatchSide::Instance);
    let known = |ty| TypeKnowledge::established(ty, EvidenceOrigin::Syntax);
    let candidate = |ordinal, ty| RouteCandidate {
        callable: entry.source_callable(CallableLocalId(ordinal)),
        signature: CallableSignature::new(selector.clone(), vec![CallableParameter::new("x", known(ty))], known(any)),
        is_final: false,
        is_intrinsic: false,
        declared_result: true,
        range: None,
    };
    let mut hierarchy = MapTypeHierarchy::new();
    hierarchy.insert(foo_id, any_id);
    let mut env = RouteRelationEnv {
        store: &mut store,
        hierarchy: &hierarchy,
    };
    let route = form_declared_route_set(&mut env, entry.clone(), &[candidate(0, foo), candidate(1, any)]).expect("Foo and Any form an ordered route");
    let expected = &route.expected_slots[0];
    assert_eq!(expected.atoms.len(), 1);
    assert_eq!(expected.atoms[0].ty, foo);
    assert_eq!(expected.arm_always.iter().filter(|&&always| always).count(), 1);

    let never = env.store.never();
    let errors = form_declared_route_set(&mut env, entry.clone(), &[candidate(0, never), candidate(1, any)]).unwrap_err();
    assert!(
        errors
            .iter()
            .any(|error| matches!(error, telos_semantic::routes::RouteFormationError::Untestable { arm: 0, slot: 0 }))
    );

    let selector2 = Selector::method("g", vec![SelectorSlot::Positional, SelectorSlot::Positional]).unwrap();
    let entry2 = DispatchEntryId::new(
        DeclarationId::new(ModuleId::universe_root(), "SecondRouteFixtureReceiver".into()),
        selector2.clone(),
        DispatchSide::Instance,
    );
    let candidate2 = |ordinal, ty| RouteCandidate {
        callable: entry2.source_callable(CallableLocalId(ordinal)),
        signature: CallableSignature::new(
            selector2.clone(),
            vec![CallableParameter::new("x", known(never)), CallableParameter::new("y", known(ty))],
            known(any),
        ),
        is_final: false,
        is_intrinsic: false,
        declared_result: true,
        range: None,
    };
    let errors = form_declared_route_set(&mut env, entry2.clone(), &[candidate2(0, foo), candidate2(1, any)]).unwrap_err();
    assert!(
        errors
            .iter()
            .any(|error| matches!(error, telos_semantic::routes::RouteFormationError::Untestable { slot: 0, .. }))
    );
}
