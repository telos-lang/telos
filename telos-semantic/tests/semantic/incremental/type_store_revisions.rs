use super::support::{multi_module_input, single_module_input};
use std::sync::Arc;
use telos_common::selector::Selector;
use telos_modules::identity::{ModuleComponent, ModuleId, ModulePath, ResolvedProjectId};
use telos_semantic::db::QueryKey;
use telos_semantic::identity::DeclarationId;
use telos_semantic::session::SemanticWorkspaceSession;

#[test]
fn resumed_contract_projection_does_not_revive_a_removed_initializer() {
    use telos_common::selector::SelectorSlot::Positional;
    use telos_semantic::identity::{CallableId, DispatchSide};

    let module = ModuleId::resolved(
        ResolvedProjectId::from_raw(1743),
        ModulePath::from_components(vec![ModuleComponent::from_identifier("resumed").unwrap()]),
    );
    let owner = DeclarationId::new(module.clone(), "Admission".into());
    let old = CallableId::new(owner.clone(), Selector::method("call", [Positional]).unwrap(), DispatchSide::Class);
    let new = CallableId::new(owner, Selector::method("call", [Positional, Positional]).unwrap(), DispatchSide::Class);
    let key = QueryKey::CallableDeclarationContract(old.clone());
    let mut prior = SemanticWorkspaceSession::new();
    let first = prior
        .update(single_module_input(module.clone(), "class Admission { init Self(_ ticket: Int) {} }", 1))
        .unwrap();
    assert!(!first.snapshot.has_errors(), "{:?}", first.snapshot.diagnostics);

    // Resume just the prior contract and its exact observations. Unlike an
    // in-memory edit, this has no old source shard to report the removal.
    let mut resumed = SemanticWorkspaceSession::new();
    *resumed.store_mut() = prior.store().fork_from_baseline();
    let db = prior.db();
    let state = db.query_state(&key).unwrap();
    let input = state.input_fingerprint().unwrap();
    let revision = resumed.db().revision();
    resumed
        .db_mut()
        .publish_trusted_product_ready(
            key.clone(),
            revision,
            input,
            state.product_fingerprint().unwrap(),
            db.product(&key).unwrap().as_ref().clone(),
            db.index().dependencies_of(&key).unwrap().iter().cloned(),
        )
        .unwrap();
    let current = resumed
        .update(single_module_input(module, "class Admission { init Self(_ job: Int, _ ticket: Int) {} }", 2))
        .unwrap();
    assert!(!current.snapshot.has_errors(), "{:?}", current.snapshot.diagnostics);
    assert!(resumed.db().is_reusable(&key, input), "the old contract's dependencies still match");
    assert!(!resumed.db().is_current(&key));
    assert!(current.snapshot.callable_signatures.get(&old).is_none());
    assert!(current.snapshot.callable_declaration_contracts.get(&old).is_none());
    assert!(current.snapshot.callable_signatures.get(&new).is_some());
    assert!(current.snapshot.callable_declaration_contracts.get(&new).is_some());
}

#[test]
fn unchanged_module_semantic_structure_shard_is_retained() {
    let first = ModuleId::resolved(
        ResolvedProjectId::from_raw(103),
        ModulePath::from_components(vec![ModuleComponent::from_identifier("first").unwrap()]),
    );
    let second = ModuleId::resolved(
        ResolvedProjectId::from_raw(103),
        ModulePath::from_components(vec![ModuleComponent::from_identifier("second").unwrap()]),
    );
    let mut session = SemanticWorkspaceSession::new();
    let update1 = session
        .update(multi_module_input(
            vec![
                (first.clone(), "class First { value() -> Int { 1 } }".into()),
                (second.clone(), "class Second { value() -> Int { 2 } }".into()),
            ],
            1,
        ))
        .expect("semantic test update should succeed");
    assert!(!update1.snapshot.has_errors());

    let update2 = session
        .update(multi_module_input(
            vec![
                (first.clone(), "class First { value() -> Int { 3 } }".into()),
                (second.clone(), "class Second { value() -> Int { 2 } }".into()),
            ],
            2,
        ))
        .expect("semantic test update should succeed");
    assert!(!update2.snapshot.has_errors());
    assert_eq!(update2.stats.semantic_structure_shards_recomputed, 1);
    assert_eq!(update2.stats.semantic_structure_shards_reused, 1);
    assert!(Arc::ptr_eq(
        update1.snapshot.semantic_structure_shards.get(&second).unwrap(),
        update2.snapshot.semantic_structure_shards.get(&second).unwrap(),
    ));
    assert!(!Arc::ptr_eq(
        update1.snapshot.semantic_structure_shards.get(&first).unwrap(),
        update2.snapshot.semantic_structure_shards.get(&first).unwrap(),
    ));
}

#[test]
fn stable_type_store_id_and_snapshots_across_revisions() {
    let module = ModuleId::resolved(
        ResolvedProjectId::from_raw(1),
        ModulePath::from_components(vec![ModuleComponent::from_identifier("main").unwrap()]),
    );
    let mut session = SemanticWorkspaceSession::new();

    // Revision 1
    let src1 = r#"
class Counter {
  _count: Int = 0

  init Self(_ count: Int) {
    _count = count
  }

  get -> Int {
    _count
  }
}

"#;
    let input1 = single_module_input(module.clone(), src1, 1);
    let update1 = session.update(input1).expect("semantic test update should succeed");
    let store_id1 = update1.snapshot.store.id();

    assert_eq!(update1.stats.modules_recomputed, 1);
    assert_eq!(update1.stats.callables_recomputed, 2);
    assert_eq!(update1.stats.callables_reused, 0);

    // Revision 2: edit body of `get`
    let src2 = r#"
class Counter {
  _count: Int = 0

  init Self(_ count: Int) {
    _count = count
  }

  get -> Int {
    _count + 1
  }
}
"#;
    let input2 = single_module_input(module.clone(), src2, 2);
    let update2 = session.update(input2).expect("semantic test update should succeed");
    let store_id2 = update2.snapshot.store.id();

    // Verify TypeStoreId stability
    assert_eq!(store_id1, store_id2, "TypeStoreId must remain stable across revisions in one session");

    // Old snapshot 1 must remain intact and independent
    assert_eq!(update1.snapshot.generation, 1);
    assert_eq!(update2.snapshot.generation, 2);
    assert_eq!(update1.snapshot.store.id(), store_id1);

    // Verify fine-grained callable reuse: `new` was reused, `get` was recomputed
    assert_eq!(update2.stats.callables_reused, 1, "unchanged `new` callable must be reused from DB cache");
    assert_eq!(update2.stats.callables_recomputed, 1, "changed `get` callable must be recomputed");
}

#[test]
fn publication_effects_distinguish_initial_graph_build_from_body_edit() {
    let module = ModuleId::resolved(
        ResolvedProjectId::from_raw(101),
        ModulePath::from_components(vec![ModuleComponent::from_identifier("effects").unwrap()]),
    );
    let mut session = SemanticWorkspaceSession::new();
    let first = session
        .update(single_module_input(module.clone(), "class Sample { value() -> Int { 1 } }", 1))
        .expect("semantic test update should succeed");

    assert!(first.effects.diagnostics_changed.contains(&module));
    assert!(first.effects.source_index_changed.contains(&module));
    assert!(first.effects.formal_changed.contains(&module));
    assert!(first.effects.advisory_changed.contains(&module));
    assert!(first.effects.declaration_index_changed);
    assert!(first.effects.module_graph_changed);
    assert!(first.stats.project_graph_rebuilt);
    assert_eq!(first.stats.modules_relinked, 1);
    assert_eq!(first.stats.modules_recomputed, 1);
    assert_eq!(first.stats.callables_recomputed, 1);
    assert_eq!(first.stats.callables_reused, 0);
    assert_eq!(first.stats.source_indexes_recomputed, 1);
    assert_eq!(first.stats.advisory_sources_recomputed, 1);
    assert_eq!(first.stats.advisory_callables_recomputed, 1);

    let second = session
        .update(single_module_input(module.clone(), "class Sample { value() -> Int { 2 } }", 2))
        .expect("semantic test update should succeed");

    assert_eq!(first.snapshot.store.id(), second.snapshot.store.id());
    assert!(second.effects.source_index_changed.contains(&module));
    assert!(second.effects.formal_changed.contains(&module));
    assert!(second.effects.advisory_changed.contains(&module));
    assert!(!second.effects.declaration_index_changed);
    assert!(!second.effects.module_graph_changed);
    assert!(!second.stats.project_graph_rebuilt);
    assert_eq!(second.stats.modules_relinked, 0);
    assert_eq!(second.stats.modules_recomputed, 1);
    assert_eq!(second.stats.callables_recomputed, 1);
    assert_eq!(second.stats.callables_reused, 0);
    assert_eq!(second.stats.source_indexes_recomputed, 1);
    assert_eq!(second.stats.advisory_sources_recomputed, 1);
    assert_eq!(second.stats.advisory_callables_recomputed, 1);
}

#[test]
fn cancelled_update_preserves_last_known_good() {
    use telos_semantic::db::{CancellationToken, QueryBudget, QueryOutcome};

    let module = ModuleId::resolved(
        ResolvedProjectId::from_raw(1),
        ModulePath::from_components(vec![ModuleComponent::from_identifier("main").unwrap()]),
    );
    let mut session = SemanticWorkspaceSession::new();

    let src1 = r#"
class Worker {
  work -> Int {
    100
  }
}
"#;
    let input1 = single_module_input(module.clone(), src1, 1);
    let update1 = session.update(input1).expect("semantic test update should succeed");
    assert_eq!(update1.snapshot.generation, 1);

    // Cancelled update
    let cancel = CancellationToken::new();
    cancel.cancel();
    let src2 = r#"
class Worker {
  work -> Int {
    200
  }
}
"#;
    let input2 = single_module_input(module.clone(), src2, 2);
    let res = session.update_with_budget_and_cancel(input2, QueryBudget::default(), &cancel);
    assert!(res.is_err());

    // Last known good snapshot is still generation 1
    let last_good = session.last_known_good_snapshot().expect("last known good snapshot exists");
    assert_eq!(last_good.generation, 1);
    let published = session.last_snapshot().expect("published snapshot exists");
    assert_eq!(published.generation, 1, "cancelled candidate must not replace published snapshot");
    assert_eq!(published.sources[&module].text.as_ref(), src1);

    let src3 = r#"
class Worker {
  work -> Int {
    300
  }
}
"#;
    let budgeted = session.update_with_budget_and_cancel(single_module_input(module.clone(), src3, 3), QueryBudget::new(0), &CancellationToken::new());
    assert!(matches!(budgeted, Err(QueryOutcome::BudgetExceeded(_))));
    let published = session.last_snapshot().expect("published snapshot remains available");
    assert_eq!(published.generation, 1, "budget-exceeded candidate must not replace published snapshot");
    assert_eq!(published.sources[&module].text.as_ref(), src1);
}

#[test]
fn module_initializer_budget_failure_preserves_snapshot_and_constructor_specialization_on_retry() {
    use telos_semantic::db::{BudgetKind, CancellationToken, QueryBudget, QueryOutcome};
    use telos_semantic::types::parameter::TypeParameterOwner;

    let module = ModuleId::resolved(
        ResolvedProjectId::from_raw(1),
        ModulePath::from_components(vec![ModuleComponent::from_identifier("main").unwrap()]),
    );
    let mut session = SemanticWorkspaceSession::new();
    let header = "class Box<T>(let value: T) {}\n";
    let first = session.update(single_module_input(module.clone(), header, 1)).expect("initial class");
    let source = format!("{header}{}let boxed = Box(value: 42)\n", "1\n".repeat(128));
    let candidate = || single_module_input(module.clone(), &source, 2);
    let limited = session.update_with_budget_and_cancel(candidate(), QueryBudget::new(64), &CancellationToken::new());
    assert!(matches!(limited, Err(QueryOutcome::BudgetExceeded(report)) if report.kind() == BudgetKind::Steps && report.limit() == 64));
    assert!(Arc::ptr_eq(&first.snapshot, session.last_snapshot().expect("previous snapshot")));

    let retry = session.update(candidate()).expect("retry with the normal query budget");
    assert!(!retry.snapshot.has_errors(), "{:?}", retry.snapshot.diagnostics);
    let call = retry
        .snapshot
        .executable_analyses()
        .flat_map(|(_, analysis)| analysis.expressions.values())
        .find(|expr| source.get(expr.range.start..expr.range.end) == Some("Box(value: 42)"))
        .expect("constructor call");
    let store = &retry.snapshot.store;
    let result = call.knowledge.ty().expect("constructor result");
    assert_eq!(store.format_type(result), "Box<Int>");
    let (owner, arguments) = store.applied_nominal_static_parts(result).expect("applied Box");
    let parameter = store.find_type_parameter_id(&TypeParameterOwner::Declaration(owner), 0).expect("Box.T");
    let specialization = call.call_specialization.as_ref().expect("inferred owner binding");
    assert_eq!(specialization.bindings.as_ref(), &[(parameter, arguments[0])]);
}

#[test]
fn callable_body_budget_report_preserves_limit_and_used_ordering() {
    use telos_semantic::db::{BudgetKind, CancellationToken, QueryBudget, QueryOutcome};

    let module = ModuleId::resolved(
        ResolvedProjectId::from_raw(1),
        ModulePath::from_components(vec![ModuleComponent::from_identifier("main").unwrap()]),
    );
    let mut session = SemanticWorkspaceSession::new();
    let initial = session
        .update(single_module_input(module.clone(), "fn work -> Int { 1 }\n", 1))
        .expect("initial body");

    let body_stmts = "let _ = 1\n".repeat(80);
    let source = format!("fn work -> Int {{\n{body_stmts}  42\n}}\n");
    let candidate = || single_module_input(module.clone(), &source, 2);

    let limited = session.update_with_budget_and_cancel(candidate(), QueryBudget::new(32), &CancellationToken::new());
    match limited {
        Err(QueryOutcome::BudgetExceeded(report)) => {
            assert_eq!(report.kind(), BudgetKind::Steps);
            assert_eq!(report.limit(), 32, "BudgetReport::limit must report configured max_steps");
            assert!(
                report.used() > report.limit(),
                "BudgetReport::used ({}) must exceed limit ({})",
                report.used(),
                report.limit()
            );
        }
        other => panic!("expected BudgetExceeded, got {other:?}"),
    }
    assert!(Arc::ptr_eq(&initial.snapshot, session.last_snapshot().expect("prior snapshot preserved")));

    let retry = session.update(candidate()).expect("default canonical budget succeeds on retry");
    assert!(!retry.snapshot.has_errors(), "{:?}", retry.snapshot.diagnostics);
}

#[test]
fn one_session_has_one_type_store_identity_across_revisions() {
    let module = ModuleId::resolved(
        ResolvedProjectId::from_raw(1),
        ModulePath::from_components(vec![ModuleComponent::from_identifier("main").unwrap()]),
    );
    let mut session = SemanticWorkspaceSession::new();
    let expected_store_id = session.store().id();

    for rev in 1..=100 {
        let src = format!("class Sample {{ compute -> Int {{ {} }} }}", rev);
        let input = single_module_input(module.clone(), &src, rev);
        let update = session.update(input).expect("semantic test update should succeed");
        assert_eq!(
            update.snapshot.store.id(),
            expected_store_id,
            "revision {} store.id() must equal session.store().id()",
            rev
        );
        assert_eq!(
            session.store().id(),
            expected_store_id,
            "session.store().id() must be immutable across revisions"
        );
    }
}

#[test]
fn retained_old_snapshot_preserves_type_denotation_after_later_revisions() {
    let module = ModuleId::resolved(
        ResolvedProjectId::from_raw(1),
        ModulePath::from_components(vec![ModuleComponent::from_identifier("main").unwrap()]),
    );
    let mut session = SemanticWorkspaceSession::new();

    let src1 = r#"
class Point {
  _x: Int = 0
  _y: Int = 0
}
"#;
    let input1 = single_module_input(module.clone(), src1, 1);
    let update1 = session.update(input1).expect("semantic test update should succeed");
    let snapshot1 = update1.snapshot.clone();
    let store_id = snapshot1.store.id();

    // Capture a type that already exists in revision 1. This proves the retained
    // snapshot itself owns a denotation for the old TypeId before later interning.
    let point_decl = telos_semantic::identity::DeclarationId::new(module.clone(), "Point".into());
    let point_name_ty = snapshot1.declarations.form(&point_decl).expect("Point form exists in revision-1 snapshot");
    let original_data = snapshot1.store.get(point_name_ty).clone();

    // Perform revisions 2 and 3 that intern unrelated types
    let src2 = "class Other { _v: String = \"\" }";
    let input2 = single_module_input(module.clone(), src2, 2);
    let update2 = session.update(input2).expect("semantic test update should succeed");

    let src3 = "class Another { _v: Bool = true }";
    let input3 = single_module_input(module.clone(), src3, 3);
    let update3 = session.update(input3).expect("semantic test update should succeed");

    // Verify snapshot 1 retains the exact TypeData for point_name_ty
    assert_eq!(snapshot1.store.id(), store_id);
    assert_eq!(update2.snapshot.store.id(), store_id);
    assert_eq!(update3.snapshot.store.id(), store_id);

    // The retained snapshot and later live store both preserve the exact old denotation.
    assert_eq!(snapshot1.store.get(point_name_ty), &original_data);
    assert_eq!(session.store().get(point_name_ty), &original_data);
}

#[test]
fn distinct_workspace_sessions_have_distinct_snapshot_workspace_ids() {
    use telos_semantic::identity::WorkspaceId;

    let module = ModuleId::resolved(
        ResolvedProjectId::from_raw(1),
        ModulePath::from_components(vec![ModuleComponent::from_identifier("main").unwrap()]),
    );

    let mut session1 = SemanticWorkspaceSession::with_workspace(WorkspaceId::from_raw(10));
    let mut session2 = SemanticWorkspaceSession::with_workspace(WorkspaceId::from_raw(20));

    let src = "class Sample {}";
    let input1 = single_module_input(module.clone(), src, 1);
    let update1 = session1.update(input1).expect("semantic test update should succeed");

    let input2 = single_module_input(module.clone(), src, 1);
    let update2 = session2.update(input2).expect("semantic test update should succeed");

    assert_eq!(update1.snapshot.id.workspace(), WorkspaceId::from_raw(10));
    assert_eq!(update2.snapshot.id.workspace(), WorkspaceId::from_raw(20));
    assert_ne!(update1.snapshot.id.workspace(), update2.snapshot.id.workspace());
}

#[test]
fn generic_parameter_semantic_edits_version_ids_and_preserve_old_denotations() {
    use telos_semantic::diagnostic::SemanticSourceSpan;
    use telos_semantic::types::parameter::{TypeParameterData, TypeParameterOwner};
    use telos_semantic::{KindId, TypeStore};

    let module = ModuleId::resolved(
        ResolvedProjectId::from_raw(91),
        ModulePath::from_components(vec![ModuleComponent::from_identifier("types").unwrap()]),
    );
    let declaration = telos_semantic::identity::DeclarationId::new(module.clone(), "Functor".into());
    let owner = TypeParameterOwner::Declaration(declaration);
    let mut store = TypeStore::new();

    let first = store.intern_type_parameter(
        TypeParameterData::new(owner.clone(), 0, "F", KindId::TYPE)
            .with_source(SemanticSourceSpan::new(module.clone(), telos_common::range::SourceRange::new(10, 11))),
    );
    let first_form = store.parameter_form(first);
    let retained = store.clone();

    let constructor_kind = store.arrow_kind(Box::new([KindId::TYPE]), KindId::TYPE);
    let second = store.intern_type_parameter(
        TypeParameterData::new(owner.clone(), 0, "F", constructor_kind)
            .with_source(SemanticSourceSpan::new(module, telos_common::range::SourceRange::new(20, 21))),
    );
    let second_form = store.parameter_form(second);

    assert_ne!(first, second, "semantic binder changes require a new TypeParameterId version");
    assert_ne!(first_form, second_form, "different parameter kinds require distinct canonical TypeIds");
    assert_eq!(store.find_type_parameter_id(&owner, 0), Some(second));
    assert_eq!(retained.kind_of(first_form), KindId::TYPE);
    assert_eq!(store.kind_of(first_form), KindId::TYPE, "old live-store forms must keep their original kind");
    assert_eq!(store.kind_of(second_form), constructor_kind);
}

#[test]
fn generic_parameter_source_moves_refresh_provenance_without_changing_semantic_identity() {
    use telos_semantic::diagnostic::SemanticSourceSpan;
    use telos_semantic::types::parameter::{TypeParameterData, TypeParameterOwner};
    use telos_semantic::{KindId, TypeStore};

    let module = ModuleId::resolved(
        ResolvedProjectId::from_raw(92),
        ModulePath::from_components(vec![ModuleComponent::from_identifier("provenance").unwrap()]),
    );
    let declaration = telos_semantic::identity::DeclarationId::new(module.clone(), "Box".into());
    let owner = TypeParameterOwner::Declaration(declaration);
    let mut store = TypeStore::new();

    let first = store.intern_type_parameter(
        TypeParameterData::new(owner.clone(), 0, "T", KindId::TYPE)
            .with_source(SemanticSourceSpan::new(module.clone(), telos_common::range::SourceRange::new(1, 2))),
    );
    let retained = store.clone();
    let second = store.intern_type_parameter(
        TypeParameterData::new(owner, 0, "T", KindId::TYPE).with_source(SemanticSourceSpan::new(module, telos_common::range::SourceRange::new(50, 51))),
    );

    assert_eq!(first, second, "source-only movement must not perturb semantic type identity");
    assert_eq!(
        retained.type_parameter(first).source.as_ref().unwrap().range,
        telos_common::range::SourceRange::new(1, 2)
    );
    assert_eq!(
        store.type_parameter(second).source.as_ref().unwrap().range,
        telos_common::range::SourceRange::new(50, 51)
    );
}

#[test]
fn workspace_generic_kind_edit_versions_parameter_and_nominal_forms() {
    use telos_semantic::KindId;

    let module = ModuleId::resolved(
        ResolvedProjectId::from_raw(93),
        ModulePath::from_components(vec![ModuleComponent::from_identifier("generic_kind").unwrap()]),
    );
    let declaration = telos_semantic::identity::DeclarationId::new(module.clone(), "Holder".into());
    let mut session = SemanticWorkspaceSession::new();

    let update1 = session
        .update(single_module_input(module.clone(), "class Holder<F: Type -> Type> {}", 1))
        .expect("semantic test update should succeed");
    assert!(!update1.snapshot.has_errors());
    let signature1 = update1
        .snapshot
        .declarations
        .generic_signature(&declaration)
        .expect("revision-1 generic signature");
    let parameter1 = signature1.parameters[0];
    let mut snapshot_store1 = (*update1.snapshot.store).clone();
    let parameter_form1 = snapshot_store1.parameter_form(parameter1);
    let declaration_form1 = update1.snapshot.declarations.form(&declaration).expect("revision-1 declaration form");
    let parameter_kind1 = update1.snapshot.store.type_parameter(parameter1).kind;
    assert_ne!(parameter_kind1, KindId::TYPE);

    let update2 = session
        .update(single_module_input(module, "class Holder<F> {}", 2))
        .expect("semantic test update should succeed");
    assert!(!update2.snapshot.has_errors());
    let signature2 = update2
        .snapshot
        .declarations
        .generic_signature(&declaration)
        .expect("revision-2 generic signature");
    let parameter2 = signature2.parameters[0];
    let mut snapshot_store2 = (*update2.snapshot.store).clone();
    let parameter_form2 = snapshot_store2.parameter_form(parameter2);
    let declaration_form2 = update2.snapshot.declarations.form(&declaration).expect("revision-2 declaration form");

    assert_ne!(parameter1, parameter2, "kind edit must version the generic parameter identity");
    assert_ne!(parameter_form1, parameter_form2, "kind edit must version the parameter TypeId");
    assert_ne!(
        declaration_form1, declaration_form2,
        "declaration forms with different kinds must not alias in the TypeStore"
    );
    assert_eq!(update1.snapshot.store.type_parameter(parameter1).kind, parameter_kind1);
    assert_eq!(update1.snapshot.store.kind_of(parameter_form1), parameter_kind1);
    assert_eq!(update2.snapshot.store.type_parameter(parameter2).kind, KindId::TYPE);
    assert_eq!(update2.snapshot.store.kind_of(parameter_form2), KindId::TYPE);
}

#[test]
fn aggregate_where_kind_edit_reselects_historical_parameter_and_nominal_identity() {
    use telos_semantic::KindId;
    use telos_semantic::types::parameter::GenericParameterMode;

    let module = ModuleId::resolved(
        ResolvedProjectId::from_raw(95),
        ModulePath::from_components(vec![ModuleComponent::from_identifier("aggregate_kind_history").unwrap()]),
    );
    let declaration = DeclarationId::new(module.clone(), "Holder".into());
    let shell = QueryKey::DeclarationShell(declaration.clone());
    let mut session = SemanticWorkspaceSession::new();
    // Keep the declaration body, parameter name, capture mode and owner fixed.
    // The only semantic change is the explicitly declared aggregate domain.
    let source_a = "class Holder<**Ps> {}";
    let source_b = "class Holder<**Ps> where Ps: RecordFields {}";
    let source_explicit = "class Holder<**Ps> where Ps: LabeledTypePack {}";
    let mut observations = Vec::new();
    let mut retained = Vec::new();

    for (revision, source, expected_kind) in [
        (1, source_a, KindId::LABELED_TYPE_PACK),
        (2, source_b, KindId::RECORD_ROW),
        (3, source_a, KindId::LABELED_TYPE_PACK),
        (4, source_explicit, KindId::LABELED_TYPE_PACK),
    ] {
        let update = session
            .update(single_module_input(module.clone(), source, revision))
            .expect("aggregate kind edit must complete");
        assert!(!update.snapshot.has_errors(), "revision {revision}: {:?}", update.snapshot.diagnostics);
        let signature = update.snapshot.declarations.generic_signature(&declaration).expect("generic signature");
        let parameter = signature.parameters[0];
        assert_eq!(signature.parameter_modes.as_ref(), &[GenericParameterMode::LabeledPack]);
        assert_eq!(signature.parameter_kinds.as_ref(), &[expected_kind]);
        assert_eq!(update.snapshot.store.type_parameter(parameter).kind, expected_kind);
        let header = update.snapshot.declarations.generic_binder_header(&declaration).expect("generic binder header");
        assert!(header.matches_signature(signature));
        let form = update.snapshot.declarations.form(&declaration).expect("nominal form");
        let fingerprint = session.db().ready_product_fingerprint(&shell).expect("shell fingerprint");
        observations.push((parameter, form, fingerprint));
        retained.push(update.snapshot.clone());

        let cold = SemanticWorkspaceSession::new()
            .update(single_module_input(module.clone(), source, 1))
            .expect("cold aggregate kind analysis");
        assert!(!cold.snapshot.has_errors(), "cold revision {revision}: {:?}", cold.snapshot.diagnostics);
        let cold_signature = cold.snapshot.declarations.generic_signature(&declaration).expect("cold signature");
        assert_eq!(signature.parameter_modes, cold_signature.parameter_modes);
        assert_eq!(signature.parameter_kind_shapes, cold_signature.parameter_kind_shapes);
    }

    assert_ne!(observations[0].0, observations[1].0, "kind change must version the binder");
    assert_ne!(observations[0].1, observations[1].1, "kind change must version the constructor");
    assert_ne!(observations[0].2, observations[1].2, "kind change must invalidate the shell contract");
    assert_eq!(
        observations[0], observations[2],
        "restored kind must recover historical identity and shell semantics"
    );
    assert_eq!(
        observations[0], observations[3],
        "explicit default kind must preserve binder, constructor and shell semantics"
    );
    assert_eq!(retained[0].store.type_parameter(observations[0].0).kind, KindId::LABELED_TYPE_PACK);
    assert_eq!(retained[1].store.type_parameter(observations[1].0).kind, KindId::RECORD_ROW);
    assert_eq!(retained[2].store.type_parameter(observations[0].0).kind, KindId::LABELED_TYPE_PACK);
}

#[test]
fn generic_kind_shell_change_recomputes_dependent_surface() {
    let module = ModuleId::resolved(
        ResolvedProjectId::from_raw(94),
        ModulePath::from_components(vec![ModuleComponent::from_identifier("generic_surface").unwrap()]),
    );
    let mut session = SemanticWorkspaceSession::new();
    let source1 = r#"
class Holder<F: Type -> Type> {}

class Consumer {
  Self.use(_ value: Holder) -> Int { 1 }
}
"#;
    let _update1 = session
        .update(single_module_input(module.clone(), source1, 1))
        .expect("semantic test update should succeed");
    let holder = DeclarationId::new(module.clone(), "Holder".into());
    let consumer = DeclarationId::new(module.clone(), "Consumer".into());
    let holder_shell = QueryKey::DeclarationShell(holder);
    let consumer_surface = QueryKey::DeclarationSurface(consumer);
    let shell_fp1 = session.db().ready_product_fingerprint(&holder_shell).expect("holder shell product");
    let consumer_revision1 = session.db().query_state(&consumer_surface).expect("consumer surface").revision();
    let source2 = r#"
class Holder<F> {}

class Consumer {
  Self.use(_ value: Holder) -> Int { 1 }
}
"#;
    let update2 = session
        .update(single_module_input(module, source2, 2))
        .expect("semantic test update should succeed");
    let shell_fp2 = session.db().ready_product_fingerprint(&holder_shell).expect("updated holder shell product");
    let consumer_state2 = session.db().query_state(&consumer_surface).expect("updated consumer surface");

    assert_ne!(shell_fp1, shell_fp2, "generic kind edit must change declaration-shell semantics");
    assert_ne!(
        consumer_revision1,
        consumer_state2.revision(),
        "dependent surface must recompute through shell product"
    );
    assert_eq!(consumer_state2.validated_revision(), Some(update2.snapshot.id.revision()));
}

#[test]
fn alias_incremental_result_matches_cold_final_analysis() {
    let module = ModuleId::resolved(
        ResolvedProjectId::from_raw(95),
        ModulePath::from_components(vec![ModuleComponent::from_identifier("alias_parity").unwrap()]),
    );
    let initial = "type Alias = Int\nclass Consumer {\n  Self.use(_ value: Alias) -> Int { 1 }\n}\n";
    let final_source = "type Alias = String\nclass Consumer {\n  Self.use(_ value: Alias) -> Int { 1 }\n}\n";

    let mut incremental = SemanticWorkspaceSession::new();
    let _ = incremental
        .update(single_module_input(module.clone(), initial, 1))
        .expect("semantic test update should succeed");
    let incremental_final = incremental
        .update(single_module_input(module.clone(), final_source, 2))
        .expect("semantic test update should succeed");

    let mut cold = SemanticWorkspaceSession::new();
    let cold_final = cold
        .update(single_module_input(module.clone(), final_source, 1))
        .expect("semantic test update should succeed");

    let alias = DeclarationId::new(module, "Alias".into());
    let incremental_form = incremental_final.snapshot.type_aliases.form(&alias).expect("incremental alias form");
    let cold_form = cold_final.snapshot.type_aliases.form(&alias).expect("cold alias form");
    assert_eq!(
        incremental_final.snapshot.store.format_type(incremental_form),
        cold_final.snapshot.store.format_type(cold_form),
        "incremental and cold alias forms must have equal structural meaning"
    );
    assert_eq!(
        incremental_final.snapshot.store.kind_of(incremental_form),
        cold_final.snapshot.store.kind_of(cold_form),
        "incremental and cold alias forms must have equal kinds"
    );
}

#[test]
fn data_case_edit_matches_cold_analysis() {
    let module = ModuleId::resolved(
        ResolvedProjectId::from_raw(107),
        ModulePath::from_components(vec![ModuleComponent::from_identifier("type_data_edit").unwrap()]),
    );
    let initial = "data Shape { Scalar }\n";
    let final_source = "data Shape { Scalar; Vector(_ size: Int) }\n";

    let mut incremental = SemanticWorkspaceSession::new();
    let first = incremental
        .update(single_module_input(module.clone(), initial, 1))
        .expect("semantic test update should succeed");
    assert!(!first.snapshot.has_errors(), "diagnostics: {:?}", first.snapshot.diagnostics);
    let owner = DeclarationId::new(module.clone(), "Shape".into());
    let enum_key = QueryKey::EnumDeclaration(owner.clone());
    let first_fp = incremental
        .db()
        .ready_product_fingerprint(&enum_key)
        .expect("initial type-data declaration fingerprint");
    let first_form = first.snapshot.declarations.form(&owner).expect("initial Shape form");
    let first_kind = first.snapshot.store.format_kind(first.snapshot.store.kind_of(first_form));
    let first_variant_count = first.snapshot.enum_semantics.enum_info(&owner).expect("initial Shape semantics").variants.len();

    let second = incremental
        .update(single_module_input(module.clone(), final_source, 2))
        .expect("semantic test update should succeed");
    assert!(!second.snapshot.has_errors(), "diagnostics: {:?}", second.snapshot.diagnostics);
    let second_fp = incremental
        .db()
        .ready_product_fingerprint(&enum_key)
        .expect("updated type-data declaration fingerprint");
    let second_info = second.snapshot.enum_semantics.enum_info(&owner).expect("updated Shape semantics");
    let second_form = second.snapshot.declarations.form(&owner).expect("updated Shape form");
    let second_kind = second.snapshot.store.format_kind(second.snapshot.store.kind_of(second_form));

    let mut cold = SemanticWorkspaceSession::new();
    let cold_final = cold
        .update(single_module_input(module.clone(), final_source, 1))
        .expect("semantic test update should succeed");
    assert!(!cold_final.snapshot.has_errors(), "diagnostics: {:?}", cold_final.snapshot.diagnostics);
    let cold_info = cold_final.snapshot.enum_semantics.enum_info(&owner).expect("cold Shape semantics");
    let cold_form = cold_final.snapshot.declarations.form(&owner).expect("cold Shape form");
    let cold_kind = cold_final.snapshot.store.format_kind(cold_final.snapshot.store.kind_of(cold_form));

    assert_ne!(first_fp, second_fp, "adding a data case must change the declaration product");
    assert_eq!(first_kind, second_kind, "case edits must preserve the nominal kind");
    assert_eq!(first_variant_count + 1, second_info.variants.len());
    assert_eq!(second_info, cold_info, "incremental and cold data semantics must agree");
    assert_eq!(second_kind, cold_kind, "incremental and cold kinds must agree");
}

#[test]
fn snapshot_metadata_does_not_publish_data_cases_as_static_domains() {
    use telos_semantic::artifact::projection::ArtifactProjectionScope;
    use telos_semantic::metadata::MetadataExporter;
    use telos_type_meta::declaration::{AlgebraicPhaseRef, AlgebraicShapeRef};
    use telos_type_meta::encode::{decode_metadata_json, encode_metadata_json};
    use telos_type_meta::fingerprint::FingerprintBuilder;
    use telos_type_meta::header::MetadataProfile;
    use telos_type_meta::identity::StableStaticDomainDeclarationRef;
    use telos_type_meta::validate::{ValidationLimits, validate_metadata_bundle};

    let module = ModuleId::universe(ModulePath::from_components(vec![
        ModuleComponent::from_identifier("metadata_case_history").unwrap(),
    ]));
    let owner = DeclarationId::new(module.clone(), "Shape".into());
    let mut session = SemanticWorkspaceSession::new();
    let revision_a = session
        .update(single_module_input(module.clone(), "data Shape { Old }\n", 1))
        .expect("semantic test update should succeed");
    assert!(
        !revision_a.snapshot.has_errors(),
        "revision A diagnostics: {:?}",
        revision_a.snapshot.diagnostics
    );
    let old_info = revision_a.snapshot.enum_semantics.enum_info(&owner).expect("revision A Shape");
    assert_eq!(old_info.variants[0].selector, Selector::getter("Old").unwrap());

    let revision_b = session
        .update(single_module_input(module.clone(), "data Shape { New }\n", 2))
        .expect("semantic test update should succeed");
    assert!(
        !revision_b.snapshot.has_errors(),
        "revision B diagnostics: {:?}",
        revision_b.snapshot.diagnostics
    );
    let current_info = revision_b.snapshot.enum_semantics.enum_info(&owner).expect("revision B Shape");
    assert_eq!(current_info.variants.len(), 1);
    assert_eq!(current_info.variants[0].selector, Selector::getter("New").unwrap());
    assert_eq!(old_info.variants[0].selector, Selector::getter("Old").unwrap(), "old snapshots remain valid");

    // The snapshot is a composed semantic world; only this fixture module
    // owns the artifact under test. Universe aliases may use record key
    // domains that are not representable in the legacy metadata projection.
    let mut source_fingerprint = FingerprintBuilder::new();
    source_fingerprint.write_str("data Shape { New }\n");
    let bundle = MetadataExporter::new(
        &revision_b.snapshot.store,
        Some(&revision_b.snapshot.declarations),
        None,
        None,
        MetadataProfile::RuntimePublic,
    )
    .with_algebraic_semantics(&revision_b.snapshot.data_semantics, &revision_b.snapshot.enum_semantics)
    .with_associated_static_domains(&revision_b.snapshot.associated_static_domains)
    .with_aliases(&revision_b.snapshot.type_aliases)
    .with_package_projection(ArtifactProjectionScope::new([module]), source_fingerprint.finish())
    .build_bundle(&[])
    .expect("revision B snapshot metadata");

    let shape = bundle
        .declarations
        .iter()
        .find(|record| record.declaration.path.last().is_some_and(|name| name.as_ref() == "Shape"))
        .expect("the owned ordinary data declaration must be exported");
    let algebraic = shape.algebraic.as_ref().expect("Shape algebraic classification");
    assert_eq!(algebraic.phase, AlgebraicPhaseRef::Runtime);
    assert_eq!(algebraic.shape, AlgebraicShapeRef::Sum);
    assert!(
        bundle.static_domains.iter().all(|record| {
            !matches!(&record.declaration,
            StableStaticDomainDeclarationRef::Nominal(declaration)
                if declaration.path.last().is_some_and(|name| name.as_ref() == "Shape"))
        }),
        "ordinary data must not be exported as a static-only domain"
    );
    validate_metadata_bundle(&bundle, &ValidationLimits::default()).expect("revision B metadata validates");

    let json = encode_metadata_json(&bundle).expect("encode snapshot metadata");
    let decoded = decode_metadata_json(&json, &ValidationLimits::default()).expect("decode snapshot metadata");
    assert_eq!(decoded, bundle, "current declaration/case identity survives metadata round trip");
}

#[test]
fn data_case_rename_invalidates_source_selection_and_preserves_unrelated_member() {
    use telos_semantic::identity::{CallableId, DispatchSide, SemanticTargetId, VariantId};
    use telos_semantic::types::type_member::{TypeMemberDeclarationId, TypeMemberSelector};

    let module = ModuleId::resolved(
        ResolvedProjectId::from_raw(109),
        ModulePath::from_components(vec![ModuleComponent::from_identifier("nominal_case_target_edit").unwrap()]),
    );
    let initial = "class Geometry { type Keep<T: Type>: Type }\ndata Shape { Scalar }\nclass Probe { Self.status() -> Shape { Shape::Scalar } }\n";
    let final_source = "class Geometry { type Keep<T: Type>: Type }\ndata Shape { Atom }\nclass Probe { Self.status() -> Shape { Shape::Atom } }\n";
    let mut incremental = SemanticWorkspaceSession::new();
    let first = incremental
        .update(single_module_input(module.clone(), initial, 1))
        .expect("semantic test update should succeed");
    assert!(!first.snapshot.has_errors(), "initial diagnostics: {:?}", first.snapshot.diagnostics);
    let geometry = DeclarationId::new(module.clone(), "Geometry".into());
    let keep = TypeMemberDeclarationId::new(geometry, TypeMemberSelector::named("Keep"));
    let first_keep = first.snapshot.type_member_declarations.get(&keep).expect("Keep declaration product");
    let probe = DeclarationId::new(module.clone(), "Probe".into());
    let status = CallableId::new(probe, Selector::method("status", []).expect("status selector"), DispatchSide::Class);
    let body_key = QueryKey::CallableBody(status);
    let first_body_fingerprint = incremental.db().ready_product_fingerprint(&body_key).expect("initial body product");

    let updated = incremental
        .update(single_module_input(module.clone(), final_source, 2))
        .expect("semantic test update should succeed");
    assert!(!updated.snapshot.has_errors(), "updated diagnostics: {:?}", updated.snapshot.diagnostics);
    let second_body_fingerprint = incremental.db().ready_product_fingerprint(&body_key).expect("updated body product");
    assert_ne!(
        first_body_fingerprint, second_body_fingerprint,
        "renamed case must invalidate its selecting body"
    );
    assert!(
        Arc::ptr_eq(first_keep, updated.snapshot.type_member_declarations.get(&keep).expect("retained Keep product")),
        "unrelated type-member product should remain reusable"
    );

    let index = updated.snapshot.source_index.module(&module).expect("updated source index");
    let updated_case_target = index
        .occurrences
        .occurrence_at(final_source.find("Shape::Atom").expect("updated case") + "Shape::".len())
        .and_then(|occurrence| occurrence.target.cloned());
    let mut cold = SemanticWorkspaceSession::new();
    let cold_final = cold
        .update(single_module_input(module.clone(), final_source, 1))
        .expect("semantic test update should succeed");
    let cold_index = cold_final.snapshot.source_index.module(&module).expect("cold source index");
    let cold_target = cold_index
        .occurrences
        .occurrence_at(final_source.find("Shape::Atom").expect("cold case") + "Shape::".len())
        .and_then(|occurrence| occurrence.target.cloned());
    assert_eq!(updated_case_target, cold_target, "incremental target must match cold analysis");
    assert_eq!(
        updated_case_target,
        Some(SemanticTargetId::Variant(VariantId::new(
            DeclarationId::new(module.clone(), "Shape".into()),
            Selector::getter("Atom").unwrap(),
        )))
    );
    assert!(
        !index.occurrences.exact_targets().values().any(|target| {
            target
                == &SemanticTargetId::Variant(VariantId::new(
                    DeclarationId::new(module.clone(), "Shape".into()),
                    Selector::getter("Scalar").unwrap(),
                ))
        }),
        "removed case target must not survive the edit"
    );
}

#[test]
fn nominal_binder_contract_edit_recomputes_variadic_alias_to_cold_parity() {
    let module = ModuleId::resolved(
        ResolvedProjectId::from_raw(102),
        ModulePath::from_components(vec![ModuleComponent::from_identifier("variadic_alias_contract").unwrap()]),
    );
    let initial = r#"
class Target<T> {}
type Forward<*Ts> = Target<*Ts>
"#;
    let final_source = r#"
class Target<*Ts> {}
type Forward<*Ts> = Target<*Ts>
"#;

    let mut incremental = SemanticWorkspaceSession::new();
    let initial_update = incremental
        .update(single_module_input(module.clone(), initial, 1))
        .expect("semantic test update should succeed");
    assert!(initial_update.snapshot.has_errors(), "the fixed Target binder must reject *Ts forwarding");

    let incremental_final = incremental
        .update(single_module_input(module.clone(), final_source, 2))
        .expect("semantic test update should succeed");
    assert!(!incremental_final.snapshot.has_errors(), "{:?}", incremental_final.snapshot.diagnostics);

    let mut cold = SemanticWorkspaceSession::new();
    let cold_final = cold
        .update(single_module_input(module.clone(), final_source, 1))
        .expect("semantic test update should succeed");
    assert!(!cold_final.snapshot.has_errors(), "{:?}", cold_final.snapshot.diagnostics);

    let forward = DeclarationId::new(module, "Forward".into());
    let incremental_form = incremental_final.snapshot.type_aliases.form(&forward).expect("incremental Forward form");
    let cold_form = cold_final.snapshot.type_aliases.form(&forward).expect("cold Forward form");
    assert_eq!(
        incremental_final.snapshot.store.format_type(incremental_form),
        cold_final.snapshot.store.format_type(cold_form),
        "incremental and cold Forward forms must have equal structural meaning"
    );
    assert_eq!(
        incremental_final
            .snapshot
            .store
            .format_kind(incremental_final.snapshot.store.kind_of(incremental_form)),
        cold_final.snapshot.store.format_kind(cold_final.snapshot.store.kind_of(cold_form)),
        "incremental and cold Forward forms must have equal kinds"
    );
}

#[test]
fn generic_constraint_edit_rechecks_contract_without_recomputing_unchanged_signature() {
    let module = ModuleId::resolved(
        ResolvedProjectId::from_raw(96),
        ModulePath::from_components(vec![ModuleComponent::from_identifier("generic_constraint").unwrap()]),
    );
    // Both bounds admit Int. Equal-width spelling isolates a semantic
    // declaration-shell edit from relocation of Consumer's source attachment.
    let source1 = "class Holder<T> where T <: Object {}\nclass Consumer {\n  Self.use(_ value: Holder<Int>) -> Int { 1 }\n}\n";
    let source2 = "class Holder<T> where T <: Int    {}\nclass Consumer {\n  Self.use(_ value: Holder<Int>) -> Int { 1 }\n}\n";
    assert_eq!(source1.len(), source2.len());

    let mut session = SemanticWorkspaceSession::new();
    let first = session
        .update(single_module_input(module.clone(), source1, 1))
        .expect("semantic test update should succeed");
    assert!(!first.snapshot.has_errors(), "diagnostics: {:?}", first.snapshot.diagnostics);

    let holder = DeclarationId::new(module.clone(), "Holder".into());
    let consumer = DeclarationId::new(module.clone(), "Consumer".into());
    let callable = telos_semantic::identity::CallableId::new(
        consumer,
        telos_common::selector::Selector::method("use", [telos_common::selector::SelectorSlot::Positional]).unwrap(),
        telos_semantic::identity::DispatchSide::Class,
    );
    let holder_key = QueryKey::DeclarationShell(holder);
    let contract_key = QueryKey::CallableDeclarationContract(callable.clone());
    let signature_key = QueryKey::CallableSignature(callable.clone());
    let body_key = QueryKey::CallableBody(callable);
    let holder_fp1 = session.db().ready_product_fingerprint(&holder_key).expect("generic holder shell");
    let contract_fp1 = session.db().ready_product_fingerprint(&contract_key).expect("consumer declaration contract");
    let signature_fp1 = session.db().ready_product_fingerprint(&signature_key).expect("consumer signature");
    let contract_revision1 = session.db().query_state(&contract_key).expect("consumer contract").revision();
    let signature_revision1 = session.db().query_state(&signature_key).expect("consumer signature").revision();
    let body_revision1 = session.db().query_state(&body_key).expect("consumer body").revision();

    // Annotation reads belong to the declaration contract, not to the
    // effective signature which composes that already-resolved contract.
    assert!(session.db().index().dependencies_of(&contract_key).is_some_and(|edges| {
        edges
            .iter()
            .any(|edge| edge.dependency == holder_key && edge.observed_fingerprint == holder_fp1)
    }));
    assert!(
        session
            .db()
            .index()
            .dependencies_of(&signature_key)
            .is_some_and(|edges| { edges.len() == 1 && edges[0].dependency == contract_key })
    );

    let second = session
        .update(single_module_input(module.clone(), source2, 2))
        .expect("semantic test update should succeed");
    assert!(!second.snapshot.has_errors(), "diagnostics: {:?}", second.snapshot.diagnostics);
    let holder_fp2 = session.db().ready_product_fingerprint(&holder_key).expect("updated generic holder shell");
    let contract_revision2 = session.db().query_state(&contract_key).expect("updated consumer contract").revision();
    let signature_revision2 = session.db().query_state(&signature_key).expect("updated consumer signature").revision();

    assert_ne!(holder_fp1, holder_fp2, "generic constraint edit must change declaration-shell product");
    assert_ne!(
        contract_revision1, contract_revision2,
        "constraint-dependent declaration contract must recompute"
    );
    assert!(second.recomputed_queries.contains(&contract_key));
    assert!(
        session.db().index().dependencies_of(&contract_key).is_some_and(|edges| {
            edges
                .iter()
                .any(|edge| edge.dependency == holder_key && edge.observed_fingerprint == holder_fp2)
        }),
        "recomputed declaration contract must observe the new constraint authority"
    );
    assert_eq!(
        session.db().ready_product_fingerprint(&contract_key),
        Some(contract_fp1),
        "unchanged resolved parameter and return types preserve declaration contract semantics"
    );
    assert_eq!(session.db().ready_product_fingerprint(&signature_key), Some(signature_fp1));
    assert_eq!(signature_revision1, signature_revision2, "equal contract publication must stop propagation");
    assert!(!second.recomputed_queries.contains(&signature_key));
    assert_eq!(session.db().query_state(&body_key).expect("updated body").revision(), body_revision1);
    assert!(!second.recomputed_queries.contains(&body_key));
    for key in [&holder_key, &contract_key, &signature_key, &body_key] {
        assert!(session.db().is_current(key), "expected current authority for {key:?}");
    }

    let mut cold = SemanticWorkspaceSession::new();
    let cold_update = cold.update(single_module_input(module, source2, 1)).expect("cold constraint edit");
    assert!(!cold_update.snapshot.has_errors(), "cold diagnostics: {:?}", cold_update.snapshot.diagnostics);
    for key in [&holder_key, &contract_key, &signature_key, &body_key] {
        assert_eq!(
            session.db().ready_product_fingerprint(key),
            cold.db().ready_product_fingerprint(key),
            "incremental and cold semantic product must agree for {key:?}"
        );
    }
}

#[test]
fn generic_getter_return_and_constraint_edit_matches_cold_analysis() {
    let module = ModuleId::resolved(
        ResolvedProjectId::from_raw(97),
        ModulePath::from_components(vec![ModuleComponent::from_identifier("generic_getter").unwrap()]),
    );
    let source1 = r#"
base class Number {}
class Allowed is Number {}
class Probe {
  Self.value<T> -> T where T <: Number { throw Error("signature only") }

  Self.run() -> Unit {
    let result: Allowed = Probe.value
  }
}
"#;
    let source2 = r#"
base class Number {}
class Allowed is Number {}
class Probe {
  Self.value<T> -> T where T <: Object { throw Error("signature only") }

  Self.run() -> Unit {
    let result: Object = Probe.value
  }
}
"#;

    let mut incremental = SemanticWorkspaceSession::new();
    let first = incremental
        .update(single_module_input(module.clone(), source1, 1))
        .expect("semantic test update should succeed");
    assert!(!first.snapshot.has_errors(), "diagnostics: {:?}", first.snapshot.diagnostics);
    let getter = DeclarationId::new(module.clone(), "Probe".into());
    let getter = telos_semantic::identity::CallableId::new(
        getter,
        Selector::getter("value").expect("getter selector"),
        telos_semantic::identity::DispatchSide::Class,
    );
    let signature_key = QueryKey::CallableSignature(getter.clone());
    let signature_revision1 = incremental.db().query_state(&signature_key).expect("generic getter signature").revision();

    let second = incremental
        .update(single_module_input(module.clone(), source2, 2))
        .expect("semantic test update should succeed");
    assert!(!second.snapshot.has_errors(), "diagnostics: {:?}", second.snapshot.diagnostics);
    let signature_revision2 = incremental
        .db()
        .query_state(&signature_key)
        .expect("updated generic getter signature")
        .revision();
    assert_ne!(
        signature_revision1, signature_revision2,
        "generic getter return/where edit must recompute signature"
    );

    let run = telos_semantic::identity::CallableId::new(
        DeclarationId::new(module.clone(), "Probe".into()),
        Selector::method("run", []).expect("run selector"),
        telos_semantic::identity::DispatchSide::Class,
    );
    let incremental_expression = second
        .snapshot
        .callable_analyses
        .get(&run)
        .expect("incremental run analysis")
        .expressions
        .values()
        .find(|expression| second.snapshot.sources[&module].text.get(expression.range.start..expression.range.end) == Some("Probe.value"))
        .expect("incremental generic getter access");
    assert!(matches!(
        incremental_expression.status,
        telos_semantic::checker::analysis::AnalysisStatus::Ready
    ));

    let mut cold = SemanticWorkspaceSession::new();
    let final_cold = cold
        .update(single_module_input(module.clone(), source2, 1))
        .expect("semantic test update should succeed");
    let cold_expression = final_cold
        .snapshot
        .callable_analyses
        .get(&run)
        .expect("cold run analysis")
        .expressions
        .values()
        .find(|expression| final_cold.snapshot.sources[&module].text.get(expression.range.start..expression.range.end) == Some("Probe.value"))
        .expect("cold generic getter access");
    assert_eq!(
        second
            .snapshot
            .store
            .format_type(incremental_expression.knowledge.ty().expect("incremental getter result")),
        final_cold
            .snapshot
            .store
            .format_type(cold_expression.knowledge.ty().expect("cold getter result")),
        "generic getter final type must match cold analysis"
    );
    assert_eq!(
        incremental_expression.status, cold_expression.status,
        "generic getter status must match cold analysis"
    );
}

#[test]
fn p3_mode_only_pack_binder_edit_invalidates_dependents_to_cold_parity() {
    let module = ModuleId::resolved(
        ResolvedProjectId::from_raw(103),
        ModulePath::from_components(vec![ModuleComponent::from_identifier("mode_only_pack_binder").unwrap()]),
    );

    let initial = r#"
class C<P: TypePack> {}
class Consumer {
  Self.use(_ v: C<Int>) -> Unit {}
}
"#;
    let final_source = r#"
class C<*P> {}
class Consumer {
  Self.use(_ v: C<*(Int,)>) -> Unit {}
}
"#;

    let mut incremental = SemanticWorkspaceSession::new();
    let initial_update = incremental
        .update(single_module_input(module.clone(), initial, 1))
        .expect("semantic test update should succeed");
    // C<Int> with Single(TypePack) is an arity/kind mismatch because Int is Type, not TypePack
    assert!(initial_update.snapshot.has_errors(), "C<Int> must fail when P: TypePack is Single");
    let c = DeclarationId::new(module.clone(), "C".into());
    let consumer = DeclarationId::new(module.clone(), "Consumer".into());
    let callable = telos_semantic::identity::CallableId::new(
        consumer,
        telos_common::selector::Selector::method("use", [telos_common::selector::SelectorSlot::Positional]).unwrap(),
        telos_semantic::identity::DispatchSide::Class,
    );
    let shell_key = QueryKey::DeclarationShell(c);
    let signature_key = QueryKey::CallableSignature(callable.clone());
    let shell_product_initial = incremental.db().ready_product_fingerprint(&shell_key).expect("initial C shell");
    let signature_revision_initial = incremental.db().query_state(&signature_key).expect("initial use signature").revision();

    let incremental_final = incremental
        .update(single_module_input(module.clone(), final_source, 2))
        .expect("semantic test update should succeed");
    assert!(
        !incremental_final.snapshot.has_errors(),
        "diagnostics: {:?}",
        incremental_final.snapshot.diagnostics
    );

    let mut cold = SemanticWorkspaceSession::new();
    let cold_final = cold
        .update(single_module_input(module.clone(), final_source, 1))
        .expect("semantic test update should succeed");
    assert!(!cold_final.snapshot.has_errors(), "diagnostics: {:?}", cold_final.snapshot.diagnostics);

    let shell_product_final = incremental.db().ready_product_fingerprint(&shell_key).expect("updated C shell");
    let signature_revision_final = incremental.db().query_state(&signature_key).expect("updated use signature").revision();
    assert_ne!(
        shell_product_initial, shell_product_final,
        "switching P from Single(TypePack) to P3 pack mode must change C's canonical shell"
    );
    assert_ne!(
        signature_revision_initial, signature_revision_final,
        "the application owner must invalidate with C's P3 binder mode"
    );
    assert_eq!(
        incremental_final.snapshot.diagnostics, cold_final.snapshot.diagnostics,
        "incremental diagnostics must match cold analysis"
    );

    let incremental_signature = incremental_final
        .snapshot
        .callable_signatures
        .get(&callable)
        .expect("incremental use signature");
    let cold_signature = cold_final.snapshot.callable_signatures.get(&callable).expect("cold use signature");
    let incremental_parameter = incremental_signature.parameters[0]
        .declared_type
        .to_knowledge()
        .ty()
        .expect("incremental parameter type");
    let cold_parameter = cold_signature.parameters[0].declared_type.to_knowledge().ty().expect("cold parameter type");
    assert_eq!(
        incremental_final.snapshot.store.format_type(incremental_parameter),
        cold_final.snapshot.store.format_type(cold_parameter),
        "incremental Pack application must match cold analysis"
    );
}

#[test]
fn p3_pack_concat_and_tuple_edit_matches_cold_canonical_form() {
    let module = ModuleId::resolved(
        ResolvedProjectId::from_raw(104),
        ModulePath::from_components(vec![ModuleComponent::from_identifier("pack_concat_tuple").unwrap()]),
    );

    let initial = r#"
type AddOne<*Ts> = (Int, *Ts)
"#;
    let final_source = r#"
type AddOne<*Ts> = (String, *Ts)
"#;

    let mut incremental = SemanticWorkspaceSession::new();
    let _ = incremental
        .update(single_module_input(module.clone(), initial, 1))
        .expect("semantic test update should succeed");
    let incremental_final = incremental
        .update(single_module_input(module.clone(), final_source, 2))
        .expect("semantic test update should succeed");
    assert!(!incremental_final.snapshot.has_errors(), "{:?}", incremental_final.snapshot.diagnostics);

    let mut cold = SemanticWorkspaceSession::new();
    let cold_final = cold
        .update(single_module_input(module.clone(), final_source, 1))
        .expect("semantic test update should succeed");
    assert!(!cold_final.snapshot.has_errors(), "{:?}", cold_final.snapshot.diagnostics);

    let add_one = DeclarationId::new(module, "AddOne".into());
    let inc_form = incremental_final.snapshot.type_aliases.form(&add_one).expect("inc AddOne");
    let cold_form = cold_final.snapshot.type_aliases.form(&add_one).expect("cold AddOne");

    assert_eq!(
        incremental_final.snapshot.store.format_type(inc_form),
        cold_final.snapshot.store.format_type(cold_form)
    );
}

#[test]
fn p3_callable_from_packs_edit_matches_cold_metadata() {
    let module = ModuleId::resolved(
        ResolvedProjectId::from_raw(105),
        ModulePath::from_components(vec![ModuleComponent::from_identifier("callable_from_packs_edit").unwrap()]),
    );

    let initial = r#"
type Fn<*Ts> = (*Ts,) -> Int
"#;
    let final_source = r#"
type Fn<*Ts> = (*Ts,) -> String
"#;

    let mut incremental = SemanticWorkspaceSession::new();
    let _ = incremental
        .update(single_module_input(module.clone(), initial, 1))
        .expect("semantic test update should succeed");
    let incremental_final = incremental
        .update(single_module_input(module.clone(), final_source, 2))
        .expect("semantic test update should succeed");
    assert!(!incremental_final.snapshot.has_errors(), "{:?}", incremental_final.snapshot.diagnostics);

    let mut cold = SemanticWorkspaceSession::new();
    let cold_final = cold
        .update(single_module_input(module.clone(), final_source, 1))
        .expect("semantic test update should succeed");
    assert!(!cold_final.snapshot.has_errors(), "{:?}", cold_final.snapshot.diagnostics);

    let fn_decl = DeclarationId::new(module, "Fn".into());
    let inc_form = incremental_final.snapshot.type_aliases.form(&fn_decl).expect("inc Fn");
    let cold_form = cold_final.snapshot.type_aliases.form(&fn_decl).expect("cold Fn");

    assert_eq!(
        incremental_final.snapshot.store.format_type(inc_form),
        cold_final.snapshot.store.format_type(cold_form)
    );
}

#[test]
fn p3_pack_expansion_source_targets_survive_incremental_edit() {
    let module = ModuleId::resolved(
        ResolvedProjectId::from_raw(106),
        ModulePath::from_components(vec![ModuleComponent::from_identifier("expansion_source_target").unwrap()]),
    );

    let initial = r#"
type Wrap<*Ts> = (*Ts,)
"#;
    let final_source = r#"
type Wrap<*Ts> = (Int, *Ts)
"#;

    let mut incremental = SemanticWorkspaceSession::new();
    let _ = incremental
        .update(single_module_input(module.clone(), initial, 1))
        .expect("semantic test update should succeed");
    let incremental_final = incremental
        .update(single_module_input(module.clone(), final_source, 2))
        .expect("semantic test update should succeed");
    assert!(!incremental_final.snapshot.has_errors(), "{:?}", incremental_final.snapshot.diagnostics);

    let mut cold = SemanticWorkspaceSession::new();
    let cold_final = cold
        .update(single_module_input(module.clone(), final_source, 1))
        .expect("semantic test update should succeed");
    assert!(!cold_final.snapshot.has_errors(), "{:?}", cold_final.snapshot.diagnostics);

    let module_idx_inc = incremental_final.snapshot.source_index.module(&module).expect("inc module idx");
    let module_idx_cold = cold_final.snapshot.source_index.module(&module).expect("cold module idx");
    assert_eq!(module_idx_inc.occurrences.len(), module_idx_cold.occurrences.len());
}

#[test]
fn generated_data_getters_follow_incremental_component_edits() {
    use telos_semantic::identity::{CallableId, DataComponentId, DispatchSide};
    use telos_semantic::impls::CallableDefinitionBodyProvenance;

    let module = ModuleId::resolved(
        ResolvedProjectId::from_raw(1741),
        ModulePath::from_components(vec![ModuleComponent::from_identifier("data_getter_edits").unwrap()]),
    );
    let owner = DeclarationId::new(module.clone(), "Version".into());
    let mut incremental = SemanticWorkspaceSession::new();
    let revisions = [
        ("data Version(major: Int)\nclass Marker {}", &["major"][..]),
        ("data Version(major: Int)\nclass Marker { ping -> Int { 1 } }", &["major"][..]),
        ("data Version(major: Int, minor: Int)\nclass Marker {}", &["major", "minor"][..]),
        ("data Version(revision: Int)\nclass Marker {}", &["revision"][..]),
    ];
    for (revision, (source, expected)) in revisions.iter().enumerate() {
        let warm = incremental
            .update(single_module_input(module.clone(), source, revision as u64 + 1))
            .expect("incremental analysis");
        let cold = SemanticWorkspaceSession::new()
            .update(single_module_input(module.clone(), source, 1))
            .expect("cold analysis");
        assert!(!warm.snapshot.has_errors(), "warm diagnostics: {:?}", warm.snapshot.diagnostics);
        assert!(!cold.snapshot.has_errors(), "cold diagnostics: {:?}", cold.snapshot.diagnostics);

        for name in ["major", "minor", "revision"] {
            let callable = CallableId::new(owner.clone(), Selector::getter(name).unwrap(), DispatchSide::Instance);
            let index = expected.iter().position(|candidate| *candidate == name);
            for (label, snapshot) in [("incremental", &warm.snapshot), ("cold", &cold.snapshot)] {
                let surface = snapshot.dispatch.get_surface(&owner).expect("data surface");
                assert_eq!(
                    surface.get_callable_id(DispatchSide::Instance, &callable.selector),
                    index.map(|_| &callable),
                    "{label}: {name}"
                );
                assert_eq!(snapshot.callable_signatures.get(&callable).is_some(), index.is_some(), "{label}: {name}");
                match (index, snapshot.callable_definitions.get(&callable)) {
                    (Some(index), Some(definition)) => assert_eq!(
                        definition.body_provenance,
                        CallableDefinitionBodyProvenance::GeneratedDataComponentProjection {
                            component: DataComponentId::new(owner.clone(), index as u32),
                        },
                        "{label}: {name}"
                    ),
                    (None, None) => {}
                    _ => panic!("{label}: unexpected definition for {name}"),
                }
            }
        }
    }
}

#[test]
fn generated_variant_getters_follow_incremental_payload_edits() {
    use telos_common::selector::SelectorSlot;
    use telos_semantic::db::fingerprint::callable_declaration_contract_product_fingerprint;
    use telos_semantic::identity::{CallableId, DispatchSide, VariantId};

    let module = ModuleId::resolved(
        ResolvedProjectId::from_raw(1742),
        ModulePath::from_components(vec![ModuleComponent::from_identifier("variant_getter_edits").unwrap()]),
    );
    let owner = DeclarationId::new(module.clone(), "Envelope".into());
    let variant = VariantId::new(owner.clone(), Selector::method("Entry", [SelectorSlot::Positional]).unwrap());
    let getter = |name: &str| CallableId::new(variant.clone(), Selector::getter(name).unwrap(), DispatchSide::Instance);
    let mut session = SemanticWorkspaceSession::new();
    let revisions = [
        ("data Envelope { Entry(_ value: Int) }", Some("value")),
        ("data Envelope { Entry(_ value: String) }", Some("value")),
        ("data Envelope { Entry(_ replacement: String) }", Some("replacement")),
        ("data Envelope { Entry(_ _hidden: String) }", None),
        ("data Envelope { Entry(_ value: Int) }", Some("value")),
        ("class Marker {}", None),
    ];
    let mut previous_fingerprint = None;
    for (revision, (source, expected)) in revisions.into_iter().enumerate() {
        let warm = session
            .update(single_module_input(module.clone(), source, revision as u64 + 1))
            .expect("warm analysis");
        let cold = SemanticWorkspaceSession::new()
            .update(single_module_input(module.clone(), source, 1))
            .expect("cold analysis");
        assert!(!warm.snapshot.has_errors(), "{:?}", warm.snapshot.diagnostics);
        assert!(!cold.snapshot.has_errors(), "{:?}", cold.snapshot.diagnostics);
        for name in ["value", "replacement", "_hidden"] {
            let id = getter(name);
            let key = QueryKey::CallableDeclarationContract(id.clone());
            let expected_present = expected == Some(name);
            for snapshot in [&warm.snapshot, &cold.snapshot] {
                let signature = snapshot.callable_signatures.get(&id);
                let contract = snapshot.callable_declaration_contracts.get(&id);
                assert_eq!(signature.is_some(), expected_present, "{revision}: {name} signature");
                assert_eq!(contract.is_some(), expected_present, "{revision}: {name} contract");
                if let (Some(signature), Some(contract)) = (signature, contract) {
                    assert_eq!(signature.declaration_contract(), *contract);
                }
            }
            if expected_present {
                let signature = warm.snapshot.callable_signatures.get(&id).unwrap();
                let fingerprint = callable_declaration_contract_product_fingerprint(&signature.declaration_contract(), &warm.snapshot.store);
                assert_eq!(session.db().ready_product_fingerprint(&key), Some(fingerprint));
                assert!(
                    session
                        .db()
                        .index()
                        .dependencies_of(&key)
                        .is_some_and(|edges| { edges.iter().any(|edge| edge.dependency == QueryKey::EnumDeclaration(owner.clone())) })
                );
                if revision == 0 {
                    previous_fingerprint = Some(fingerprint);
                } else if revision == 1 {
                    assert_ne!(Some(fingerprint), previous_fingerprint, "payload type edit must change the contract");
                }
            } else {
                assert!(session.db().product(&key).is_none(), "{revision}: stale getter query {name}");
            }
        }
    }
}

#[test]
fn tuple_getter_changes_named_resolution_only() {
    use telos_semantic::checker::AssociatedResolutionKind;
    let module = ModuleId::universe(ModulePath::from_components(vec![ModuleComponent::from_identifier("tuple").unwrap()]));
    let source = r#"
intrinsic type data TypePack
intrinsic type data LabeledTypePack
intrinsic type data CompleteTypePack
intrinsic data Tuple<***Es>(***Es)
class Probe {
    Self.named(_ t: (Int, ready: Bool)) -> Bool { t.ready }
    Self.ordinal(_ t: (Int, ready: Bool)) -> Bool { t.1 }
}
"#;
    let changed = format!("{source}\nimpl<***Es> Tuple<***Es> {{ ready -> Bool {{ false }} }}\n");
    let mut session = SemanticWorkspaceSession::new();
    for (generation, text) in [source, changed.as_str(), source].into_iter().enumerate() {
        let input = || single_module_input(module.clone(), text, generation as u64 + 1);
        let warm = session.update(input()).unwrap();
        let cold = SemanticWorkspaceSession::new().update(input()).unwrap();
        for snapshot in [&warm.snapshot, &cold.snapshot] {
            assert!(!snapshot.has_errors(), "{:?}", snapshot.diagnostics);
            for (selector, structural) in [("named(_)", generation != 1), ("ordinal(_)", true)] {
                let (_, body) = snapshot.executable_analyses().find(|(id, _)| id.selector.encode() == selector).unwrap();
                let projections = body
                    .associated_resolutions
                    .iter()
                    .filter(|(_, resolution)| matches!(resolution.kind, AssociatedResolutionKind::TupleProjection { .. }))
                    .count();
                assert_eq!(projections, usize::from(structural), "{selector} generation {generation}");
                if !structural {
                    assert!(
                        body.expressions
                            .values()
                            .any(|e| e.callable.as_ref().is_some_and(|id| id.selector.encode() == "ready"))
                    );
                }
            }
        }
    }
}

#[test]
fn tuple_cross_module_getter_invalidates_named_projection_only() {
    use crate::semantic::incremental::support::multi_module_input;
    use telos_semantic::checker::AssociatedResolutionKind;

    let tuple_mod = ModuleId::universe(ModulePath::from_components(vec![ModuleComponent::from_identifier("tuple").unwrap()]));
    let consumer_mod = ModuleId::universe(ModulePath::from_components(vec![ModuleComponent::from_identifier("tuple_consumer").unwrap()]));

    let tuple_base = r#"
intrinsic type data TypePack
intrinsic type data LabeledTypePack
intrinsic type data CompleteTypePack
intrinsic data Tuple<***Es>(***Es)
"#;
    let tuple_with_getter = format!("{tuple_base}\nimpl<***Es> Tuple<***Es> {{ ready -> Bool {{ false }} }}\n");
    let consumer_src = r#"
class Probe {
    Self.named(_ t: (Int, ready: Bool)) -> Bool { t.ready }
    Self.ordinal(_ t: (Int, ready: Bool)) -> Bool { t.1 }
}
"#;

    let mut session = SemanticWorkspaceSession::new();
    for (generation, provider) in [tuple_base, tuple_with_getter.as_str(), tuple_base].into_iter().enumerate() {
        let make = || {
            multi_module_input(
                vec![(tuple_mod.clone(), provider.to_string()), (consumer_mod.clone(), consumer_src.to_string())],
                generation as u64 + 1,
            )
        };
        let warm = session.update(make()).unwrap();
        let cold = SemanticWorkspaceSession::new().update(make()).unwrap();
        for snapshot in [&warm.snapshot, &cold.snapshot] {
            assert!(!snapshot.has_errors(), "gen {generation}: {:?}", snapshot.diagnostics);
            for (selector, structural) in [("named(_)", generation != 1), ("ordinal(_)", true)] {
                let (_, body) = snapshot.executable_analyses().find(|(id, _)| id.selector.encode() == selector).unwrap();
                let projections = body
                    .associated_resolutions
                    .iter()
                    .filter(|(_, resolution)| matches!(resolution.kind, AssociatedResolutionKind::TupleProjection { .. }))
                    .count();
                assert_eq!(projections, usize::from(structural), "{selector} gen {generation}");
                if !structural {
                    assert!(
                        body.expressions
                            .values()
                            .any(|e| e.callable.as_ref().is_some_and(|id| id.selector.encode() == "ready"))
                    );
                }
            }
        }
    }
}

#[test]
fn tuple_relabel_and_reorder_invalidation() {
    use telos_semantic::checker::AssociatedResolutionKind;
    use telos_semantic::types::store::TupleLane;

    let module = ModuleId::universe(ModulePath::from_components(vec![ModuleComponent::from_identifier("tuple_relabel").unwrap()]));
    let rev1 = r#"
class Probe {
    Self.read(_ t: (Int, ready: Bool, flag: String)) -> Bool { t.ready }
    Self.ord(_ t: (Int, ready: Bool, flag: String)) -> Bool { t.1 }
}
"#;
    // Relabel `ready` -> `ok`: `t.ready` must now fail, `t.1` remains Labeled(0).
    let rev2 = r#"
class Probe {
    Self.read(_ t: (Int, ok: Bool, flag: String)) -> Bool { t.ready }
    Self.ord(_ t: (Int, ok: Bool, flag: String)) -> Bool { t.1 }
}
"#;
    // Reorder labeled elements (`flag` before `ready`): `t.ready` moves from Labeled(0) to Labeled(1), `t.1` becomes String -> error on `ord`.
    let rev3 = r#"
class Probe {
    Self.read(_ t: (Int, flag: String, ready: Bool)) -> Bool { t.ready }
    Self.ord(_ t: (Int, flag: String, ready: Bool)) -> String { t.1 }
}
"#;
    let mut session = SemanticWorkspaceSession::new();
    for (idx, (src, expect_err, expected_read_slot)) in [
        (rev1, false, Some((TupleLane::Labeled, 0u32))),
        (rev2, true, None),
        (rev3, false, Some((TupleLane::Labeled, 1u32))),
        (rev1, false, Some((TupleLane::Labeled, 0u32))),
    ]
    .into_iter()
    .enumerate()
    {
        let make = || single_module_input(module.clone(), src, idx as u64 + 1);
        let warm = session.update(make()).unwrap();
        let cold = SemanticWorkspaceSession::new().update(make()).unwrap();
        for (tag, snapshot) in [("warm", &warm.snapshot), ("cold", &cold.snapshot)] {
            assert_eq!(snapshot.has_errors(), expect_err, "{tag} rev {idx}: {:?}", snapshot.diagnostics);
            let (_, body) = snapshot.executable_analyses().find(|(id, _)| id.selector.encode() == "read(_)").unwrap();
            let slot = body.associated_resolutions.iter().find_map(|(_, row)| match &row.kind {
                AssociatedResolutionKind::TupleProjection { slot, .. } => Some((slot.lane, slot.index)),
                _ => None,
            });
            assert_eq!(slot, expected_read_slot, "{tag} rev {idx}");
        }
    }
}

#[test]
fn tuple_union_common_coordinate_invalidation() {
    use telos_semantic::checker::AssociatedResolutionKind;
    use telos_semantic::types::store::TupleLane;

    let module = ModuleId::universe(ModulePath::from_components(vec![ModuleComponent::from_identifier("tuple_union_inc").unwrap()]));
    let common = r#"
class Probe {
    Self.ready(_ t: (Int, ready: Bool) | (String, ready: Bool)) -> Bool { t.ready }
}
"#;
    let reordered = r#"
class Probe {
    Self.ready(_ t: (ready: Bool, value: Int) | (value: Int, ready: Bool)) -> Bool { t.ready }
}
"#;
    let mut session = SemanticWorkspaceSession::new();
    for (idx, (src, expect_err, expected_slot)) in [
        (common, false, Some((TupleLane::Labeled, 0u32))),
        (reordered, true, None),
        (common, false, Some((TupleLane::Labeled, 0u32))),
    ]
    .into_iter()
    .enumerate()
    {
        let make = || single_module_input(module.clone(), src, idx as u64 + 1);
        let warm = session.update(make()).unwrap();
        let cold = SemanticWorkspaceSession::new().update(make()).unwrap();
        for (tag, snapshot) in [("warm", &warm.snapshot), ("cold", &cold.snapshot)] {
            assert_eq!(snapshot.has_errors(), expect_err, "{tag} rev {idx}: {:?}", snapshot.diagnostics);
            let (_, body) = snapshot.executable_analyses().find(|(id, _)| id.selector.encode() == "ready(_)").unwrap();
            let slot = body.associated_resolutions.iter().find_map(|(_, row)| match &row.kind {
                AssociatedResolutionKind::TupleProjection { slot, .. } => Some((slot.lane, slot.index)),
                _ => None,
            });
            assert_eq!(slot, expected_slot, "{tag} rev {idx}");
        }
    }
}
