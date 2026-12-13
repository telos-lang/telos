//! R1 characterization and R4/R5 qualification tests for algebraic owner scheduling.

use super::support::single_module_input;
use std::sync::Arc;
use telos_modules::identity::{ModuleComponent, ModulePath, ResolvedProjectId};
use telos_modules::{ModuleId, SourceId, SourceLocation, SourceRevision, WorkspaceSourceBatchMutation};
use telos_semantic::db::QueryKey;
use telos_semantic::diagnostic::DiagnosticCode;
use telos_semantic::identity::DeclarationId;
use telos_semantic::session::SemanticWorkspaceSession;
use telos_semantic::types::GenericConstraint;

fn module() -> ModuleId {
    ModuleId::resolved(
        ResolvedProjectId::from_raw(812),
        ModulePath::from_components(vec![ModuleComponent::from_identifier("algebraic_owner_scheduling").unwrap()]),
    )
}

#[test]
fn r1_characterize_early_frontier_gaps() {
    let m = module();

    // Case 1: top-level type alias depending on data inhabitance
    {
        let src = "data Payload(_ value: Int)\ntype Selected = (Int, *: Payload)::At<1>\n";
        let mut session = SemanticWorkspaceSession::new();
        let res = session.update(single_module_input(m.clone(), src, 1)).unwrap();
        let decl = DeclarationId::new(m.clone(), "Selected".into());
        let alias = res.snapshot.type_aliases.get(&decl).expect("Selected alias");
        assert_eq!(res.snapshot.store.format_type(alias.form), "Payload");
        let edges = session.db().index().dependencies_of(&QueryKey::StaticDefinition(decl)).unwrap();
        assert!(
            edges
                .iter()
                .any(|e| e.dependency == QueryKey::DataDeclaration(DeclarationId::new(m.clone(), "Payload".into())))
        );
    }

    // Case 2: chained data declarations where Middle is NOT eligible for early frontier
    {
        let src = "data Outer(_ s: (Int, *: Middle)::At<1>)\ndata Middle(_ s: (Int, *: Payload)::At<1>)\ndata Payload(_ value: Int)\n";
        let mut session = SemanticWorkspaceSession::new();
        let res = session.update(single_module_input(m.clone(), src, 1)).unwrap();
        let outer = DeclarationId::new(m.clone(), "Outer".into());
        let info = res.snapshot.data_semantics.data_info(&outer).expect("Outer info");
        let ty = info.components[0].declared_type.canonical_type().expect("canonical");
        assert_eq!(res.snapshot.store.format_type(ty), "Middle");
    }

    // Case 3: generic header bound depending on projection of data inhabitance
    {
        let src = "data Payload(_ value: Int)\nclass C<T: Type> where T == (Int, *: Payload)::At<1> {}\n";
        let mut session = SemanticWorkspaceSession::new();
        let res = session.update(single_module_input(m.clone(), src, 1)).unwrap();
        let c = DeclarationId::new(m.clone(), "C".into());
        let sig = res.snapshot.declarations.generic_signature(&c).expect("C generic sig");
        let GenericConstraint::Equivalent { left, .. } = &sig.constraints[0] else {
            panic!("expected Equivalent constraint");
        };
        let telos_semantic::types::TypeTerm::Canonical(t) = left else {
            panic!("expected canonical left term");
        };
        assert_eq!(res.snapshot.store.format_type(*t), "Payload");
    }
}

#[test]
fn r4_alias_edit_transitions_match_cold_and_record_exact_owner() {
    let m = module();
    let src = |payload| format!("data Payload(_ value: {payload})\ntype Selected = (Int, *: Payload)::At<1>\n");
    let check = |session: &SemanticWorkspaceSession, snapshot: &telos_semantic::SemanticSnapshot, expected: &str| {
        assert!(!snapshot.has_errors(), "{:?}", snapshot.diagnostics);
        let decl = DeclarationId::new(m.clone(), "Selected".into());
        let alias = snapshot.type_aliases.get(&decl).expect("Selected alias");
        assert_eq!(snapshot.store.format_type(alias.form), expected);
        let dep = QueryKey::DataDeclaration(DeclarationId::new(m.clone(), "Payload".into()));
        let fp = session.db().dependency_fingerprint(&dep).expect("Payload fingerprint");
        let edges = session.db().index().dependencies_of(&QueryKey::StaticDefinition(decl)).expect("Selected edges");
        assert!(edges.iter().any(|e| e.dependency == dep && e.observed_fingerprint == fp));
    };

    let mut session = SemanticWorkspaceSession::new();
    let initial = session.update(single_module_input(m.clone(), &src("Int"), 1)).unwrap();
    check(&session, &initial.snapshot, "Payload");

    for (rev, payload, expected) in [(2, "Never", "Never"), (3, "Int", "Payload")] {
        let warm = session.update(single_module_input(m.clone(), &src(payload), rev)).unwrap();
        check(&session, &warm.snapshot, expected);
        let mut cold_session = SemanticWorkspaceSession::new();
        let cold = cold_session.update(single_module_input(m.clone(), &src(payload), 1)).unwrap();
        check(&cold_session, &cold.snapshot, expected);
    }

    // Initial snapshot remains immutable.
    let decl = DeclarationId::new(m.clone(), "Selected".into());
    assert_eq!(
        initial.snapshot.store.format_type(initial.snapshot.type_aliases.get(&decl).unwrap().form),
        "Payload"
    );
}

#[test]
fn r4_chained_cross_module_data_and_generic_alias_match_cold() {
    let root = tempfile::tempdir().expect("tempdir");
    std::fs::write(root.path().join(".telos"), "").unwrap();
    let provider_path = root.path().join("provider.telos");
    let consumer_path = root.path().join("consumer.telos");

    let provider = |payload| format!("data Middle(_ s: (Int, *: Leaf)::At<1>)\ndata Leaf(_ value: {payload})\nexport Middle\n");
    let consumer = "from .provider import Middle\ndata Outer(_ s: (Int, *: Middle)::At<1>)\ntype Sel<T> = (Int, *: T)\ntype Applied = Sel<Outer>::At<1>\nclass C<T: Type> where T == (Int, *: Outer)::At<1> {}\n";

    std::fs::write(&provider_path, provider("Int")).unwrap();
    std::fs::write(&consumer_path, consumer).unwrap();
    let overlay = |path: &std::path::Path, text: &str, rev| WorkspaceSourceBatchMutation::SetOverlay {
        source: SourceLocation {
            source_id: SourceId(path.to_string_lossy().into()),
            display_path: path.to_path_buf(),
        },
        text: Arc::from(text),
        revision: SourceRevision(rev),
        recovered_program: None,
    };

    let check = |session: &SemanticWorkspaceSession, snapshot: &telos_semantic::SemanticSnapshot, expected_outer_field: &str, expected_applied: &str| {
        assert!(!snapshot.has_errors(), "{:?}", snapshot.diagnostics);
        let consumer_mod = snapshot.module_for_display_path(&consumer_path).unwrap();
        let provider_mod = snapshot.module_for_display_path(&provider_path).unwrap();
        let outer = DeclarationId::new(consumer_mod.clone(), "Outer".into());
        let middle = DeclarationId::new(provider_mod.clone(), "Middle".into());
        let leaf = DeclarationId::new(provider_mod.clone(), "Leaf".into());

        let outer_info = snapshot.data_semantics.data_info(&outer).expect("Outer info");
        assert_eq!(
            snapshot.store.format_type(outer_info.components[0].declared_type.canonical_type().unwrap()),
            expected_outer_field
        );

        let applied = DeclarationId::new(consumer_mod.clone(), "Applied".into());
        assert_eq!(snapshot.store.format_type(snapshot.type_aliases.get(&applied).unwrap().form), expected_applied);

        let c = DeclarationId::new(consumer_mod.clone(), "C".into());
        let sig = snapshot.declarations.generic_signature(&c).unwrap();
        let GenericConstraint::Equivalent { left, .. } = &sig.constraints[0] else {
            panic!()
        };
        let telos_semantic::types::TypeTerm::Canonical(left_ty) = left else {
            panic!()
        };
        assert_eq!(snapshot.store.format_type(*left_ty), expected_applied);

        // Exact transitive dependency edges: Applied -> Outer -> Middle -> Leaf
        let middle_edges = session.db().index().dependencies_of(&QueryKey::DataDeclaration(middle.clone())).unwrap();
        let leaf_dep = QueryKey::DataDeclaration(leaf.clone());
        let leaf_fp = session.db().dependency_fingerprint(&leaf_dep).unwrap();
        assert!(
            middle_edges.iter().any(|e| e.dependency == leaf_dep && e.observed_fingerprint == leaf_fp),
            "Middle missing {leaf_dep:?}"
        );

        let outer_edges = session.db().index().dependencies_of(&QueryKey::DataDeclaration(outer.clone())).unwrap();
        let middle_dep = QueryKey::DataDeclaration(middle.clone());
        let middle_fp = session.db().dependency_fingerprint(&middle_dep).unwrap();
        assert!(
            outer_edges.iter().any(|e| e.dependency == middle_dep && e.observed_fingerprint == middle_fp),
            "Outer missing {middle_dep:?}"
        );

        let applied_edges = session.db().index().dependencies_of(&QueryKey::StaticDefinition(applied)).unwrap();
        let outer_dep = QueryKey::DataDeclaration(outer.clone());
        let outer_fp = session.db().dependency_fingerprint(&outer_dep).unwrap();
        assert!(
            applied_edges.iter().any(|e| e.dependency == outer_dep && e.observed_fingerprint == outer_fp),
            "Applied missing {outer_dep:?}"
        );
    };

    let mut session = SemanticWorkspaceSession::new();
    let initial = session
        .apply_module_mutations([overlay(&provider_path, &provider("Int"), 1), overlay(&consumer_path, consumer, 1)])
        .unwrap();
    check(&session, &initial.snapshot, "Middle", "Outer");

    for (rev, payload, expected_outer_field, expected_applied) in [(2, "Never", "Never", "Never"), (3, "Int", "Middle", "Outer")] {
        let warm = session.apply_module_mutations([overlay(&provider_path, &provider(payload), rev)]).unwrap();
        check(&session, &warm.snapshot, expected_outer_field, expected_applied);

        let mut cold_session = SemanticWorkspaceSession::new();
        let cold = cold_session
            .apply_module_mutations([overlay(&provider_path, &provider(payload), 1), overlay(&consumer_path, consumer, 1)])
            .unwrap();
        check(&cold_session, &cold.snapshot, expected_outer_field, expected_applied);
    }
}

#[test]
fn r4_mixed_data_enum_traversal_and_trait_header_depend_on_inhabitance() {
    let m = module();
    let src = |payload| {
        format!(
            "data Inner {{\n  Dead(_ x: Never)\n  Live(_ x: {payload})\n}}\ndata Outer(_ inner: Inner)\ntype Selected = (Int, *: Outer)::At<1>\ntrait BoundProbe<X: Type> where X == (Int, *: Outer)::At<1> {{}}\n"
        )
    };
    let check = |session: &SemanticWorkspaceSession, snapshot: &telos_semantic::SemanticSnapshot, expected: &str| {
        assert!(!snapshot.has_errors(), "{:?}", snapshot.diagnostics);
        let selected = DeclarationId::new(m.clone(), "Selected".into());
        assert_eq!(snapshot.store.format_type(snapshot.type_aliases.get(&selected).unwrap().form), expected);
        let edges = session.db().index().dependencies_of(&QueryKey::StaticDefinition(selected)).unwrap();
        let outer_dep = QueryKey::DataDeclaration(DeclarationId::new(m.clone(), "Outer".into()));
        let inner_dep = QueryKey::EnumDeclaration(DeclarationId::new(m.clone(), "Inner".into()));
        assert!(edges.iter().any(|e| e.dependency == outer_dep));
        assert!(edges.iter().any(|e| e.dependency == inner_dep));

        let probe = DeclarationId::new(m.clone(), "BoundProbe".into());
        let header = snapshot.trait_headers.get(&probe).expect("BoundProbe trait header");
        let sig = header.generic_signature.as_ref().expect("BoundProbe generic signature");
        let GenericConstraint::Equivalent { left, .. } = &sig.constraints[0] else {
            panic!()
        };
        let telos_semantic::types::TypeTerm::Canonical(left_ty) = left else {
            panic!()
        };
        assert_eq!(snapshot.store.format_type(*left_ty), expected);
        let trait_edges = session.db().index().dependencies_of(&QueryKey::TraitHeader(probe)).unwrap();
        assert!(trait_edges.iter().any(|e| e.dependency == outer_dep));
        assert!(trait_edges.iter().any(|e| e.dependency == inner_dep));
    };

    let mut session = SemanticWorkspaceSession::new();
    let r1 = session.update(single_module_input(m.clone(), &src("Int"), 1)).unwrap();
    check(&session, &r1.snapshot, "Outer");
    let r2 = session.update(single_module_input(m.clone(), &src("Never"), 2)).unwrap();
    check(&session, &r2.snapshot, "Never");
    let r3 = session.update(single_module_input(m.clone(), &src("Int"), 3)).unwrap();
    check(&session, &r3.snapshot, "Outer");
}

#[test]
fn r5_nominal_recursion_vs_observation_cycle() {
    let m = module();

    // Nominal recursion: no cycle diagnostic, mutually uninhabited -> Never
    {
        let src = "data A(_ b: B)\ndata B(_ a: A)\ntype Selected = (Int, *: A)::At<1>\n";
        let mut session = SemanticWorkspaceSession::new();
        let res = session.update(single_module_input(m.clone(), src, 1)).unwrap();
        assert!(!res.snapshot.has_errors(), "{:?}", res.snapshot.diagnostics);
        let selected = DeclarationId::new(m.clone(), "Selected".into());
        assert_eq!(res.snapshot.store.format_type(res.snapshot.type_aliases.get(&selected).unwrap().form), "Never");
    }

    // Observation cycle: emits TypeSignatureCycle and does not publish Never
    {
        let src = "data A(_ x: (Int, *: B)::At<1>)\ndata B(_ x: (Int, *: A)::At<1>)\n";
        let mut session = SemanticWorkspaceSession::new();
        let res = session.update(single_module_input(m.clone(), src, 1)).unwrap();
        assert!(
            res.snapshot
                .diagnostics
                .values()
                .flat_map(|v| v.iter())
                .any(|d| d.code == DiagnosticCode::TypeSignatureCycle),
            "expected TypeSignatureCycle diagnostic, got {:?}",
            res.snapshot.diagnostics
        );
        let a = DeclarationId::new(m.clone(), "A".into());
        let a_ty = res.snapshot.data_semantics.data_info(&a).unwrap().components[0]
            .declared_type
            .canonical_type()
            .unwrap();
        assert_ne!(res.snapshot.store.format_type(a_ty), "Never");
    }
}

#[test]
fn r5_eligibility_transition_and_removed_owner_do_not_leak_stale_product() {
    let m = module();
    let valid = "data Payload(_ value: Int)\ntype Selected = (Int, *: Payload)::At<1>\n";
    let invalid_payload = "data Payload(_ value: MissingType::Member)\ntype Selected = (Int, *: Payload)::At<1>\n";
    let removed_payload = "type Selected = (Int, *: MissingPayload)::At<1>\n";

    let mut session = SemanticWorkspaceSession::new();
    let r1 = session.update(single_module_input(m.clone(), valid, 1)).unwrap();
    let selected = DeclarationId::new(m.clone(), "Selected".into());
    assert_eq!(r1.snapshot.store.format_type(r1.snapshot.type_aliases.get(&selected).unwrap().form), "Payload");

    // Transition to invalid payload: must NOT reuse previous Payload product or claim Never
    let r2 = session.update(single_module_input(m.clone(), invalid_payload, 2)).unwrap();
    let ty2 = r2.snapshot.store.format_type(r2.snapshot.type_aliases.get(&selected).unwrap().form);
    assert_ne!(ty2, "Never", "invalid payload must not become Never");
    assert_ne!(ty2, "Payload", "invalid payload must not authorize Payload");

    // Recover back to valid
    let r3 = session.update(single_module_input(m.clone(), valid, 3)).unwrap();
    assert_eq!(r3.snapshot.store.format_type(r3.snapshot.type_aliases.get(&selected).unwrap().form), "Payload");

    // Remove owner completely: must not resurrect from DB
    let r4 = session.update(single_module_input(m.clone(), removed_payload, 4)).unwrap();
    assert!(r4.snapshot.data_semantics.data_info(&DeclarationId::new(m.clone(), "Payload".into())).is_none());
    assert!(
        session
            .db()
            .dependency_fingerprint(&QueryKey::DataDeclaration(DeclarationId::new(m.clone(), "Payload".into())))
            .is_none()
    );
}
