//! Integration tests verifying fine-grained callable semantic dependency tracking and invalidation (Spec 04.5 / Wave 5 Section 8.8).

use super::support::single_module_input;
use std::collections::BTreeMap;
use std::sync::Arc;
use telos_common::selector::Selector;
use telos_modules::identity::{ModuleComponent, ModuleId, ModulePath, ResolvedProjectId};
use telos_modules::interface::LinkedModuleInterface;
use telos_modules::linker::{GlobalBindingId, ImportBindingId, LinkedModule, LinkedProgram, ModuleBindingLayout, SymbolId};
use telos_modules::metadata::ModuleMetadata;
use telos_modules::source::ModuleKind;
use telos_semantic::advisory::ValueShape;
use telos_semantic::db::QueryKey;
use telos_semantic::identity::{CallableId, DeclarationId, DispatchSide};
use telos_semantic::session::SemanticWorkspaceSession;
use telos_semantic::source::ParsedModuleUnit;
use telos_semantic::workspace::SemanticWorkspaceInput;

#[test]
fn explicit_mutual_recursion_uses_preformed_callable_signatures() {
    let module = ModuleId::resolved(
        ResolvedProjectId::from_raw(700),
        ModulePath::from_components(vec![ModuleComponent::from_identifier("explicit_mutual_recursion").unwrap()]),
    );
    let source = r#"
class Cycle {
  Self.left() -> Int { Cycle.right() }
  Self.right() -> Int { Cycle.left() }
}
"#;
    let mut session = SemanticWorkspaceSession::new();
    let update = session
        .update(single_module_input(module.clone(), source, 1))
        .expect("explicit mutual recursion should analyze");
    assert!(!update.snapshot.has_errors(), "diagnostics: {:?}", update.snapshot.diagnostics);
    assert!(update.snapshot.internal_incidents.is_empty());

    let owner = DeclarationId::new(module, "Cycle".into());
    let left = CallableId::new(owner.clone(), Selector::method("left", []).unwrap(), DispatchSide::Class);
    let right = CallableId::new(owner, Selector::method("right", []).unwrap(), DispatchSide::Class);
    let int_ty = update
        .snapshot
        .declarations
        .form(&telos_semantic::core_surface::universe_declaration(telos_native_meta::UniverseKey::Int))
        .expect("Int type");

    for (caller, callee, call_source) in [(&left, &right, "Cycle.right()"), (&right, &left, "Cycle.left()")] {
        let contract_key = QueryKey::CallableDeclarationContract(caller.clone());
        assert!(session.db().is_current(&contract_key), "declaration contract for {caller:?}");
        let signature = update.snapshot.callable_signatures.get(caller).expect("recursive signature");
        assert_eq!(signature.declared_return.canonical_type(), Some(int_ty));
        assert_eq!(signature.published_return_knowledge().ty(), Some(int_ty));
        assert!(signature.inferred_return.is_none(), "recursive results must come from declarations");

        let analysis = update.snapshot.callable_analyses.get(caller).expect("recursive body analysis");
        let call = analysis
            .expressions
            .values()
            .find(|expression| source.get(expression.range.start..expression.range.end) == Some(call_source))
            .expect("mutual recursive call");
        assert_eq!(call.knowledge.ty(), Some(int_ty));

        let edges = session
            .db()
            .index()
            .dependencies_of(&QueryKey::CallableBody(caller.clone()))
            .expect("recursive body dependencies");
        assert!(edges.iter().any(|edge| edge.dependency == contract_key));
        assert!(
            edges.iter().any(|edge| edge.dependency == QueryKey::CallableSignature(callee.clone())),
            "recursive call must retain its ordinary callee signature dependency"
        );
    }
}

#[test]
fn body_return_validation_changes_without_replacing_declared_contract() {
    use telos_semantic::diagnostic::DiagnosticCode;
    use telos_semantic::signature::ReturnContractValidation;
    use telos_semantic::types::evidence::EvidenceStatus;

    let module = ModuleId::resolved(
        ResolvedProjectId::from_raw(701),
        ModulePath::from_components(vec![ModuleComponent::from_identifier("return_validation").unwrap()]),
    );
    let callable = CallableId::new(
        DeclarationId::new(module.clone(), "Api".into()),
        Selector::method("value", []).unwrap(),
        DispatchSide::Class,
    );
    let contract_key = QueryKey::CallableDeclarationContract(callable.clone());
    let signature_key = QueryKey::CallableSignature(callable.clone());
    let mut session = SemanticWorkspaceSession::new();
    let mut contract_fingerprint = None;

    for (index, (body, expected)) in [
        ("1", ReturnContractValidation::Satisfied(EvidenceStatus::Established)),
        ("\"bad\"", ReturnContractValidation::Refuted),
        ("2", ReturnContractValidation::Satisfied(EvidenceStatus::Established)),
    ]
    .into_iter()
    .enumerate()
    {
        let source = format!("class Api {{ Self.value() -> Int {{ {body} }} }}");
        let update = session
            .update(single_module_input(module.clone(), &source, index as u64 + 1))
            .expect("body validation update");
        let analysis = update.snapshot.callable_analyses.get(&callable).expect("body analysis");
        let signature = update.snapshot.callable_signatures.get(&callable).expect("effective signature");
        let published = session
            .db()
            .product(&signature_key)
            .and_then(|product| product.as_callable_signature())
            .expect("canonical signature product");
        let int_ty = update
            .snapshot
            .declarations
            .form(&telos_semantic::core_surface::universe_declaration(telos_native_meta::UniverseKey::Int))
            .expect("Int type");
        assert_eq!(analysis.return_validation, expected);
        assert_eq!(signature.return_validation, expected);
        assert_eq!(published.return_validation, expected);
        assert_eq!(signature.declared_return.canonical_type(), Some(int_ty));
        assert_eq!(signature.published_return_knowledge().ty(), Some(int_ty));
        assert!(signature.inferred_return.is_none());
        assert!(session.db().is_current(&signature_key));
        let fingerprint = session.db().ready_product_fingerprint(&contract_key).expect("contract fingerprint");
        assert_eq!(*contract_fingerprint.get_or_insert(fingerprint), fingerprint);
        assert_eq!(
            update
                .snapshot
                .all_diagnostics()
                .any(|diagnostic| diagnostic.code == DiagnosticCode::ReturnMismatch),
            expected == ReturnContractValidation::Refuted
        );
    }
}

#[test]
fn case_a_unchanged_caller_changed_callee_signature_recomputes() {
    let module = ModuleId::resolved(
        ResolvedProjectId::from_raw(1),
        ModulePath::from_components(vec![ModuleComponent::from_identifier("main").unwrap()]),
    );
    let mut session = SemanticWorkspaceSession::new();

    let src1 = r#"
class Api {
  Self.value() -> Int { 1 }
}

class Consumer {
  Self.read() -> Int {
    Api.value()
  }
}
"#;
    let input1 = single_module_input(module.clone(), src1, 1);
    let update1 = session.update(input1).expect("semantic test update should succeed");
    assert_eq!(update1.stats.callables_recomputed, 2);
    assert_eq!(update1.stats.callables_reused, 0);

    let consumer_decl = DeclarationId::new(module.clone(), "Consumer".into());
    let consumer_read_id = CallableId::new(consumer_decl, Selector::method("read", []).unwrap(), DispatchSide::Class);
    let consumer_analysis_v1 = update1
        .snapshot
        .callable_analyses
        .get(&consumer_read_id)
        .cloned()
        .expect("Consumer.read analysis v1");
    // Revision 2: Callee return type changes from Int to String
    let src2 = r#"
class Api {
  Self.value() -> String { "hello" }
}

class Consumer {
  Self.read() -> Int {
    Api.value()
  }
}
"#;
    let input2 = single_module_input(module.clone(), src2, 2);
    let update2 = session.update(input2).expect("semantic test update should succeed");

    // Both callee and caller must recompute
    assert_eq!(update2.stats.callables_recomputed, 2);
    assert_eq!(update2.stats.callables_reused, 0);

    let consumer_analysis_v2 = update2
        .snapshot
        .callable_analyses
        .get(&consumer_read_id)
        .cloned()
        .expect("Consumer.read analysis v2");
    assert!(
        !Arc::ptr_eq(&consumer_analysis_v1, &consumer_analysis_v2),
        "Caller analysis Arc must NOT be reused when callee signature changes"
    );
}

#[test]
fn case_b_callee_body_change_signature_unchanged_reuses_caller() {
    let module = ModuleId::resolved(
        ResolvedProjectId::from_raw(1),
        ModulePath::from_components(vec![ModuleComponent::from_identifier("main").unwrap()]),
    );
    let mut session = SemanticWorkspaceSession::new();

    let src1 = r#"
class Api {
  Self.value() -> Int { 1 }
}

class Consumer {
  Self.read() -> Int {
    Api.value()
  }
}
"#;
    let input1 = single_module_input(module.clone(), src1, 1);
    let update1 = session.update(input1).expect("semantic test update should succeed");
    assert_eq!(update1.stats.callables_recomputed, 2);

    let consumer_decl = DeclarationId::new(module.clone(), "Consumer".into());
    let consumer_read_id = CallableId::new(consumer_decl, Selector::method("read", []).unwrap(), DispatchSide::Class);
    let consumer_analysis_v1 = update1
        .snapshot
        .callable_analyses
        .get(&consumer_read_id)
        .cloned()
        .expect("Consumer.read analysis v1");

    // Revision 2: Change Api.value body 1 -> 2 while signature -> Int stays
    let src2 = r#"
class Api {
  Self.value() -> Int { 2 }
}

class Consumer {
  Self.read() -> Int {
    Api.value()
  }
}
"#;
    let input2 = single_module_input(module.clone(), src2, 2);
    let update2 = session.update(input2).expect("semantic test update should succeed");

    // Api.value recomputes, Consumer.read is REUSED
    assert_eq!(update2.stats.callables_recomputed, 1, "Only Api.value body recomputes");
    assert_eq!(update2.stats.callables_reused, 1, "Consumer.read must be reused");

    let consumer_analysis_v2 = update2
        .snapshot
        .callable_analyses
        .get(&consumer_read_id)
        .cloned()
        .expect("Consumer.read analysis v2");
    assert!(
        Arc::ptr_eq(&consumer_analysis_v1, &consumer_analysis_v2),
        "Consumer.read CallableAnalysis Arc MUST be reused"
    );
}

#[test]
fn moved_callable_body_refreshes_ranges_without_changing_semantic_product() {
    let module = ModuleId::resolved(
        ResolvedProjectId::from_raw(701),
        ModulePath::from_components(vec![ModuleComponent::from_identifier("body_provenance").unwrap()]),
    );
    let before = "class Provider { Self.value() -> Int { 1 } }\nclass Consumer { Self.read() -> Int { Provider.value() } }\n";
    let after = before.replace(" { 1 }", " { 1000 }");
    let consumer = CallableId::new(
        DeclarationId::new(module.clone(), "Consumer".into()),
        Selector::method("read", []).unwrap(),
        DispatchSide::Class,
    );
    let key = QueryKey::CallableBody(consumer.clone());
    let mut session = SemanticWorkspaceSession::new();
    let first = session.update(single_module_input(module.clone(), before, 1)).expect("initial publication");
    assert!(!first.snapshot.has_errors(), "{:?}", first.snapshot.diagnostics);
    let fingerprint = session.db().ready_product_fingerprint(&key).expect("initial body fingerprint");
    let revision = session
        .db()
        .query_state(&key)
        .and_then(|state| state.revision())
        .expect("initial computation revision");
    let first_body = first.snapshot.callable_analyses.get(&consumer).expect("initial consumer");
    let first_expression = first_body
        .expressions
        .values()
        .find(|expression| before.get(expression.range.start..expression.range.end) == Some("Provider.value()"))
        .expect("initial expression provenance");

    let second = session.update(single_module_input(module.clone(), &after, 2)).expect("incremental publication");
    assert!(!second.snapshot.has_errors(), "{:?}", second.snapshot.diagnostics);
    let body = second.snapshot.callable_analyses.get(&consumer).expect("current consumer");
    let expression = body
        .expressions
        .values()
        .find(|expression| after.get(expression.range.start..expression.range.end) == Some("Provider.value()"))
        .expect("moved expression provenance");
    assert_eq!(expression.range.start, first_expression.range.start + 3);
    assert_eq!(expression.knowledge.ty(), first_expression.knowledge.ty());
    assert_eq!(session.db().ready_product_fingerprint(&key), Some(fingerprint));
    assert!(session.db().is_current(&key));
    assert!(!second.recomputed.contains(&key), "uniform relocation must not re-execute body semantics");
    assert!(!second.recomputed_queries.contains(&key), "the DB must report actual provider execution");
    assert_eq!(session.db().query_state(&key).and_then(|state| state.revision()), Some(revision));
    assert_eq!(before.get(first_expression.range.start..first_expression.range.end), Some("Provider.value()"));

    let mut cold = SemanticWorkspaceSession::new();
    let cold_update = cold.update(single_module_input(module, &after, 1)).expect("cold publication");
    assert!(!cold_update.snapshot.has_errors());
    assert_eq!(cold.db().ready_product_fingerprint(&key), Some(fingerprint));
    let cold_body = cold_update.snapshot.callable_analyses.get(&consumer).expect("cold body");
    assert_eq!(cold_body.body_range, body.body_range);
    let cold_expression = cold_body
        .expressions
        .values()
        .find(|expression| after.get(expression.range.start..expression.range.end) == Some("Provider.value()"))
        .expect("cold source expression");
    assert_eq!(cold_expression.range, expression.range);
}

#[test]
fn moved_type_test_reuses_proof_and_refreshes_lowering_site() {
    let module = ModuleId::resolved(
        ResolvedProjectId::from_raw(702),
        ModulePath::from_components(vec![ModuleComponent::from_identifier("type_test_provenance").unwrap()]),
    );
    let before = "class Before { Self.seed() -> Int { 1 } }\nclass Probe { Self.check(_ value: Any) -> Bool { value is Int } }\n";
    let after = before.replace(" { 1 }", " { 1000 }");
    let callable = CallableId::new(
        DeclarationId::new(module.clone(), "Probe".into()),
        Selector::method("check", [telos_common::selector::SelectorSlot::Positional]).unwrap(),
        DispatchSide::Class,
    );
    let key = QueryKey::CallableBody(callable.clone());
    let mut session = SemanticWorkspaceSession::new();
    let first = session.update(single_module_input(module.clone(), before, 1)).expect("initial publication");
    assert!(!first.snapshot.has_errors(), "{:?}", first.snapshot.diagnostics);
    let original = first.snapshot.callable_analyses.get(&callable).expect("initial body");
    let test = original.type_tests.values().next().expect("type test proof");
    let fingerprint = session.db().ready_product_fingerprint(&key).unwrap();

    let second = session.update(single_module_input(module.clone(), &after, 2)).expect("relocated publication");
    assert!(!second.snapshot.has_errors(), "{:?}", second.snapshot.diagnostics);
    let refreshed = second.snapshot.callable_analyses.get(&callable).expect("relocated body");
    let moved = refreshed.type_tests.get(&test.expression).expect("same type test");
    assert_eq!(moved.source_range.start, test.source_range.start + 3);
    assert_eq!(moved.source_range.end, test.source_range.end + 3);
    assert_eq!(moved.classification, test.classification);
    assert_eq!(after.get(moved.source_range.start..moved.source_range.end), Some("value is Int"));
    assert_eq!(session.db().ready_product_fingerprint(&key), Some(fingerprint));
    assert!(!second.recomputed_queries.contains(&key));
    assert!(session.db().is_current(&key));

    let mut cold = SemanticWorkspaceSession::new();
    let cold_update = cold.update(single_module_input(module, &after, 1)).expect("cold publication");
    assert_eq!(cold.db().ready_product_fingerprint(&key), Some(fingerprint));
    let cold_test = cold_update
        .snapshot
        .callable_analyses
        .get(&callable)
        .unwrap()
        .type_tests
        .values()
        .next()
        .unwrap();
    assert_eq!(cold_test.source_range, moved.source_range);
}

#[test]
fn moved_callable_with_changed_dependency_must_reexecute_semantics() {
    let module = ModuleId::resolved(
        ResolvedProjectId::from_raw(703),
        ModulePath::from_components(vec![ModuleComponent::from_identifier("relocation_changed_dependency").unwrap()]),
    );
    let before = "class Provider { Self.value() -> Int { 1 } }\nclass Consumer { Self.read() -> Any { Provider.value() } }\n";
    let after = before.replace("-> Int { 1 }", "-> String { \"changed\" }");
    let callable = CallableId::new(
        DeclarationId::new(module.clone(), "Consumer".into()),
        Selector::method("read", []).unwrap(),
        DispatchSide::Class,
    );
    let key = QueryKey::CallableBody(callable.clone());
    let mut session = SemanticWorkspaceSession::new();
    let first = session.update(single_module_input(module.clone(), before, 1)).expect("initial publication");
    assert!(!first.snapshot.has_errors(), "{:?}", first.snapshot.diagnostics);
    let old = first.snapshot.callable_analyses.get(&callable).unwrap();
    let old_call = old
        .expressions
        .values()
        .find(|expression| before.get(expression.range.start..expression.range.end) == Some("Provider.value()"))
        .unwrap();
    let old_fingerprint = session.db().ready_product_fingerprint(&key).unwrap();

    let second = session.update(single_module_input(module, &after, 2)).expect("dependency change");
    assert!(!second.snapshot.has_errors(), "{:?}", second.snapshot.diagnostics);
    let current = second.snapshot.callable_analyses.get(&callable).unwrap();
    let current_call = current
        .expressions
        .values()
        .find(|expression| after.get(expression.range.start..expression.range.end) == Some("Provider.value()"))
        .unwrap();
    assert_ne!(current_call.knowledge.ty(), old_call.knowledge.ty());
    assert_ne!(session.db().ready_product_fingerprint(&key), Some(old_fingerprint));
    assert!(
        second.recomputed_queries.contains(&key),
        "relocation cannot bypass a changed semantic dependency"
    );
    assert!(session.db().is_current(&key));
}

#[test]
fn case_c_field_annotation_change_recomputes_reader() {
    let module = ModuleId::resolved(
        ResolvedProjectId::from_raw(1),
        ModulePath::from_components(vec![ModuleComponent::from_identifier("main").unwrap()]),
    );
    let mut session = SemanticWorkspaceSession::new();

    let src1 = r#"
class Data {
  _value: Int = 1
  read() -> Int { _value }
}
"#;
    let input1 = single_module_input(module.clone(), src1, 1);
    let update1 = session.update(input1).expect("semantic test update should succeed");
    assert_eq!(update1.stats.callables_recomputed, 1);

    let data_decl = DeclarationId::new(module.clone(), "Data".into());
    let data_read_id = CallableId::new(data_decl, Selector::method("read", []).unwrap(), DispatchSide::Instance);
    let data_read_v1 = update1.snapshot.callable_analyses.get(&data_read_id).cloned().expect("Data.read v1");

    // Revision 2: Change _value: Int -> _value: String
    let src2 = r#"
class Data {
  _value: String = "1"
  read() -> Int { _value }
}
"#;
    let input2 = single_module_input(module.clone(), src2, 2);
    let update2 = session.update(input2).expect("semantic test update should succeed");

    assert_eq!(update2.stats.callables_recomputed, 1, "Data.read must recompute because field type changed");
    assert_eq!(update2.stats.callables_reused, 0);

    let data_read_v2 = update2.snapshot.callable_analyses.get(&data_read_id).cloned().expect("Data.read v2");
    assert!(
        !Arc::ptr_eq(&data_read_v1, &data_read_v2),
        "Data.read Arc must NOT be reused when field surface changes"
    );
}

#[test]
fn case_d_superclass_change_recomputes_inherited_call() {
    let module = ModuleId::resolved(
        ResolvedProjectId::from_raw(1),
        ModulePath::from_components(vec![ModuleComponent::from_identifier("main").unwrap()]),
    );
    let mut session = SemanticWorkspaceSession::new();

    let src1 = r#"
base class A {
  foo() -> Int { 10 }
}

base class B {
  foo() -> String { "b" }
}

class Child is A {
  test() -> Int { self.foo() }
}
"#;
    let input1 = single_module_input(module.clone(), src1, 1);
    let update1 = session.update(input1).expect("semantic test update should succeed");
    assert_eq!(update1.stats.callables_recomputed, 3);

    let child_decl = DeclarationId::new(module.clone(), "Child".into());
    let child_test_id = CallableId::new(child_decl, Selector::method("test", []).unwrap(), DispatchSide::Instance);
    let child_test_v1 = update1.snapshot.callable_analyses.get(&child_test_id).cloned().expect("Child.test v1");

    // Revision 2: Change superclass of Child from A to B
    let src2 = r#"
base class A {
  foo() -> Int { 10 }
}

base class B {
  foo() -> String { "b" }
}

class Child is B {
  test() -> Int { self.foo() }
}
"#;
    let input2 = single_module_input(module.clone(), src2, 2);
    let update2 = session.update(input2).expect("semantic test update should succeed");

    let child_test_v2 = update2.snapshot.callable_analyses.get(&child_test_id).cloned().expect("Child.test v2");
    assert!(
        session.db().is_current(&QueryKey::CallableDeclarationContract(child_test_id.clone())),
        "surface/body publication must leave Child.test declaration contract current after hierarchy change"
    );
    assert!(
        !Arc::ptr_eq(&child_test_v1, &child_test_v2),
        "Child.test must recompute when superclass changes"
    );
}

#[test]
fn case_j_generic_supertype_template_edit_invalidates_specialized_caller_and_matches_cold_rebuild() {
    let module = ModuleId::resolved(
        ResolvedProjectId::from_raw(1),
        ModulePath::from_components(vec![ModuleComponent::from_identifier("main").unwrap()]),
    );
    let consumer_decl = DeclarationId::new(module.clone(), "Consumer".into());
    let consumer_read_id = CallableId::new(
        consumer_decl,
        Selector::method("read", [telos_common::selector::SelectorSlot::Positional]).unwrap(),
        DispatchSide::Class,
    );
    let middle_decl = DeclarationId::new(module.clone(), "Middle".into());
    let source_v1 = r#"
class Box<T> {}
class Other<T> {}

base class Parent<T> {
  value() -> T { mystery() }
}

base class Middle<T> is Parent<Box<T>> {}
class Child<T> is Middle<T> {}

class Consumer {
  Self.read(_ child: Child<Int>) -> Int { child.value() }
}
"#;
    let source_v2 = r#"
class Box<T> {}
class Other<T> {}

base class Parent<T> {
  value() -> T { mystery() }
}

base class Middle<T> is Parent<Other<T>> {}
class Child<T> is Middle<T> {}

class Consumer {
  Self.read(_ child: Child<Int>) -> Int { child.value() }
}
"#;

    let mut session = SemanticWorkspaceSession::new();
    let update1 = session
        .update(single_module_input(module.clone(), source_v1, 1))
        .expect("semantic test update should succeed");
    let consumer_v1 = update1.snapshot.callable_analyses.get(&consumer_read_id).cloned().expect("Consumer.read v1");
    let call_v1 = consumer_v1
        .expressions
        .values()
        .find(|expression| source_v1.get(expression.range.start..expression.range.end) == Some("child.value()"))
        .expect("inherited call v1");
    let result_v1 = call_v1.knowledge.ty().expect("specialized Parent<Box<Int>> result");
    let dependencies = session
        .db()
        .index()
        .dependencies_of(&QueryKey::CallableBody(consumer_read_id.clone()))
        .expect("Consumer.read dependency edges");
    assert!(
        dependencies.iter().any(|edge| edge.dependency == QueryKey::HierarchyEdge(middle_decl.clone())),
        "specialized inherited call must retain Middle's generic supertype template dependency: {dependencies:#?}"
    );

    let update2 = session
        .update(single_module_input(module.clone(), source_v2, 2))
        .expect("semantic test update should succeed");
    assert!(
        update2.recomputed.contains(&QueryKey::CallableBody(consumer_read_id.clone())),
        "generic template change must recompute affected caller; recomputed: {:#?}; stats: {:#?}",
        update2.recomputed,
        update2.stats
    );
    let consumer_v2 = update2.snapshot.callable_analyses.get(&consumer_read_id).cloned().expect("Consumer.read v2");
    assert!(!Arc::ptr_eq(&consumer_v1, &consumer_v2), "generic supertype edit must not reuse Consumer.read");
    let call_v2 = consumer_v2
        .expressions
        .values()
        .find(|expression| source_v2.get(expression.range.start..expression.range.end) == Some("child.value()"))
        .expect("inherited call v2");
    let result_v2 = call_v2.knowledge.ty().expect("specialized Parent<Other<Int>> result");
    assert_ne!(
        update2.snapshot.store.format_type(result_v1),
        update2.snapshot.store.format_type(result_v2),
        "changing Middle's template must change inherited call result"
    );
    assert!(update2.snapshot.store.format_type(result_v1).contains("Box"));
    assert!(update2.snapshot.store.format_type(result_v2).contains("Other"));

    let mut cold = SemanticWorkspaceSession::new();
    let cold_update = cold
        .update(single_module_input(module, source_v2, 1))
        .expect("semantic test update should succeed");
    let cold_consumer = cold_update.snapshot.callable_analyses.get(&consumer_read_id).expect("cold Consumer.read");
    let cold_call = cold_consumer
        .expressions
        .values()
        .find(|expression| source_v2.get(expression.range.start..expression.range.end) == Some("child.value()"))
        .expect("cold inherited call");
    assert_eq!(
        update2.snapshot.store.format_type(result_v2),
        cold_update.snapshot.store.format_type(cold_call.knowledge.ty().expect("cold result"))
    );
    assert_eq!(call_v2.knowledge.status(), cold_call.knowledge.status());
    assert_eq!(call_v2.status, cold_call.status);
}

#[test]
fn case_e_imported_linked_surface_change_recomputes_importer() {
    let proj_id = ResolvedProjectId::from_raw(1);
    let api_mod = ModuleId::resolved(proj_id, ModulePath::from_components(vec![ModuleComponent::from_identifier("api").unwrap()]));
    let client_mod = ModuleId::resolved(proj_id, ModulePath::from_components(vec![ModuleComponent::from_identifier("client").unwrap()]));

    let mut session = SemanticWorkspaceSession::new();

    let api_src1 = r#"
class Service {
  Self.serve() -> Int { 1 }
}
export Service
"#;
    let client_src = r#"
import app.api.Service
class Client {
  run() -> Int {
    Service.serve()
  }
}
"#;

    let build_multi_input = |api_code: &str, generation: u64| {
        let api_prog = Arc::new(telos_ast::parse_source(api_code, 0).expect("API fixture must parse cleanly"));
        let client_prog = Arc::new(telos_ast::parse_source(client_src, 0).expect("client fixture must parse cleanly"));

        let mut sources = BTreeMap::new();
        sources.insert(
            api_mod.clone(),
            Arc::new(ParsedModuleUnit::new(api_mod.clone(), ModuleKind::Module, None, Arc::from(api_code), api_prog)),
        );
        sources.insert(
            client_mod.clone(),
            Arc::new(ParsedModuleUnit::new(
                client_mod.clone(),
                ModuleKind::Module,
                None,
                Arc::from(client_src),
                client_prog,
            )),
        );

        let mut api_exports = BTreeMap::new();
        api_exports.insert(
            "Service".into(),
            crate::route_fixture::binding_getter(
                "Service",
                SymbolId {
                    module: api_mod.clone(),
                    name: "Service".into(),
                },
                telos_modules::interface::ModuleBindingSemantics::Declaration,
                telos_common::range::SourceRange::default(),
            ),
        );

        let mut modules = BTreeMap::new();
        modules.insert(
            api_mod.clone(),
            LinkedModule {
                interface: LinkedModuleInterface {
                    module: api_mod.clone(),
                    kind: ModuleKind::Module,
                    routes: crate::route_fixture::getter_routes(telos_modules::authority::ModuleAuthorityMap::Source(api_exports)),
                    metadata: ModuleMetadata::default(),
                },
                bindings: ModuleBindingLayout {
                    local_globals: telos_modules::authority::ModuleAuthorityMap::Source(BTreeMap::from([("Service".into(), GlobalBindingId(0))])),
                    imports: telos_modules::authority::ModuleAuthorityMap::Source(BTreeMap::new()),
                    import_writes: Default::default(),
                },
                linked_reads: Vec::new(),
                runtime_dependencies: Vec::new(),
            },
        );

        let mut client_imports = BTreeMap::new();
        client_imports.insert("Service".into(), ImportBindingId(0));
        modules.insert(
            client_mod.clone(),
            LinkedModule {
                interface: LinkedModuleInterface {
                    module: client_mod.clone(),
                    kind: ModuleKind::Module,
                    routes: crate::route_fixture::getter_routes(telos_modules::authority::ModuleAuthorityMap::Source(BTreeMap::new())),
                    metadata: ModuleMetadata::default(),
                },
                bindings: ModuleBindingLayout {
                    local_globals: telos_modules::authority::ModuleAuthorityMap::Source(BTreeMap::from([("Client".into(), GlobalBindingId(0))])),
                    imports: telos_modules::authority::ModuleAuthorityMap::Source(client_imports),
                    import_writes: Default::default(),
                },
                linked_reads: vec![telos_modules::linker::LinkedReadSpec::Binding(SymbolId {
                    module: api_mod.clone(),
                    name: "Service".into(),
                })],
                runtime_dependencies: vec![api_mod.clone()],
            },
        );

        let linked = Arc::new(LinkedProgram {
            universe: Arc::new(telos_modules::project::ProjectUniverse::new()),
            modules: modules.into(),
            graphs: telos_modules::graph::ModuleGraphs::default(),
            entry: client_mod.clone(),
            initialization_order: vec![api_mod.clone(), client_mod.clone()],
        });

        SemanticWorkspaceInput::new(linked, sources, generation)
    };

    let input1 = build_multi_input(api_src1, 1);
    let update1 = session.update(input1).expect("semantic test update should succeed");

    let client_decl = DeclarationId::new(client_mod.clone(), "Client".into());
    let client_run_id = CallableId::new(client_decl, Selector::method("run", []).unwrap(), DispatchSide::Instance);
    let client_run_v1 = update1.snapshot.callable_analyses.get(&client_run_id).cloned().expect("Client.run v1");
    let client_advisory_v1 = update1.snapshot.advisory().callable(&client_run_id).expect("Client.run advisory v1");
    assert_eq!(
        client_advisory_v1.return_fact.shape,
        ValueShape::Instance(telos_semantic::core_surface::universe_declaration(telos_native_meta::UniverseKey::Int))
    );

    // Revision 2: Api module changes Service.serve return type from Int to String
    let api_src2 = r#"
class Service {
  Self.serve() -> String { "hello" }
}
export Service
"#;
    let input2 = build_multi_input(api_src2, 2);
    let update2 = session.update(input2).expect("semantic test update should succeed");

    let client_run_v2 = update2.snapshot.callable_analyses.get(&client_run_id).cloned().expect("Client.run v2");
    assert!(
        !Arc::ptr_eq(&client_run_v1, &client_run_v2),
        "Client.run must recompute when imported Service signature changes"
    );
    let client_advisory_v2 = update2.snapshot.advisory().callable(&client_run_id).expect("Client.run advisory v2");
    assert_ne!(
        client_advisory_v1.return_fact.shape, client_advisory_v2.return_fact.shape,
        "cross-module advisory return must follow imported callable product"
    );

    // Revision 3: remove the provider. The dependent callable must be part of
    // the invalidation closure rather than retaining products for a vanished
    // linked interface.
    let mut input3 = build_multi_input(api_src2, 3);
    input3.sources.remove(&api_mod);
    let mut linked3 = (*input3.linked).clone();
    linked3.modules.remove(&api_mod);
    linked3.initialization_order.retain(|module| module != &api_mod);
    input3.linked = Arc::new(linked3);
    let update3 = session.update(input3).expect("semantic test update should succeed");

    assert!(!update3.snapshot.sources.contains_key(&api_mod));
    assert!(update3.invalidated.contains(&QueryKey::LinkedInterface(api_mod.clone())));
    assert!(
        update3.invalidated.contains(&QueryKey::CallableBody(client_run_id.clone())),
        "provider removal must invalidate dependent callable body"
    );
    assert!(
        update3.invalidated.contains(&QueryKey::AdvisoryCallable(client_run_id)),
        "provider removal must invalidate dependent advisory callable"
    );
}

#[test]
fn case_f_unrelated_edit_reuses_unaffected_callables() {
    let module = ModuleId::resolved(
        ResolvedProjectId::from_raw(1),
        ModulePath::from_components(vec![ModuleComponent::from_identifier("main").unwrap()]),
    );
    let mut session = SemanticWorkspaceSession::new();

    let src1 = r#"
class Worker {
  compute() -> Int { 100 }
}

class Unrelated {
  hello() -> String { "world" }
}
"#;
    let input1 = single_module_input(module.clone(), src1, 1);
    let update1 = session.update(input1).expect("semantic test update should succeed");
    assert_eq!(update1.stats.callables_recomputed, 2);
    assert_eq!(update1.stats.callables_reused, 0);

    let worker_decl = DeclarationId::new(module.clone(), "Worker".into());
    let worker_compute_id = CallableId::new(worker_decl, Selector::method("compute", []).unwrap(), DispatchSide::Instance);
    let worker_compute_v1 = update1.snapshot.callable_analyses.get(&worker_compute_id).cloned().expect("Worker.compute v1");

    // Revision 2: Edit Unrelated.hello body only
    let src2 = r#"
class Worker {
  compute() -> Int { 100 }
}

class Unrelated {
  hello() -> String { "changed" }
}
"#;
    let input2 = single_module_input(module.clone(), src2, 2);
    let update2 = session.update(input2).expect("semantic test update should succeed");

    assert_eq!(update2.stats.callables_recomputed, 1, "Only Unrelated.hello recomputes");
    assert_eq!(update2.stats.callables_reused, 1, "Worker.compute must be reused");

    let worker_compute_v2 = update2.snapshot.callable_analyses.get(&worker_compute_id).cloned().expect("Worker.compute v2");
    assert!(
        Arc::ptr_eq(&worker_compute_v1, &worker_compute_v2),
        "Worker.compute Arc MUST be reused across unrelated edits"
    );
}

#[test]
fn case_g_constructor_body_depends_on_class_side_constructor_contract() {
    let module = ModuleId::resolved(
        ResolvedProjectId::from_raw(1),
        ModulePath::from_components(vec![ModuleComponent::from_identifier("main").unwrap()]),
    );
    let mut session = SemanticWorkspaceSession::new();

    let source = r#"
class Base {
  init Self() {}
}
"#;

    let update = session
        .update(single_module_input(module.clone(), source, 1))
        .expect("semantic test update should succeed");
    assert!(!update.snapshot.has_errors());

    let owner = DeclarationId::new(module, "Base".into());
    let factory_selector = Selector::method("call", []).unwrap();
    let body_selector = Selector::method("init call", []).unwrap();
    let body_callable = CallableId::new(owner.clone(), body_selector, DispatchSide::Instance);
    let constructor_product_owner = body_callable.declaration_owner().clone();
    let signature_callable = CallableId::new(owner, factory_selector, DispatchSide::Class);
    let body_key = QueryKey::CallableBody(body_callable.clone());
    let expected_contract_key = QueryKey::CallableDeclarationContract(signature_callable);
    let wrong_instance_signature_key = QueryKey::CallableSignature(body_callable);
    let constructor_product_key = QueryKey::ConstructorInitialization(constructor_product_owner);

    let dependencies = session
        .db()
        .index()
        .dependencies_of(&body_key)
        .expect("constructor body query must retain semantic dependency edges");

    assert!(
        dependencies.iter().any(|edge| edge.dependency == expected_contract_key),
        "constructor body must depend on the class-side constructor declaration contract it consumes"
    );
    assert!(
        dependencies.iter().all(|edge| edge.dependency != wrong_instance_signature_key),
        "constructor body must not record the synthetic instance-side body identity as its signature dependency"
    );
    assert!(
        dependencies.iter().any(|edge| edge.dependency == constructor_product_key),
        "constructor body must depend on its paired construction product"
    );
}

#[test]
fn case_h_builtin_seed_dispatch_does_not_require_unpublished_db_products() {
    let module = ModuleId::resolved(
        ResolvedProjectId::from_raw(1),
        ModulePath::from_components(vec![ModuleComponent::from_identifier("main").unwrap()]),
    );
    let mut session = SemanticWorkspaceSession::new();
    let source = r#"
class Main {
  Self.value() -> Int { 1 + 2 }
}
"#;

    let update = session
        .update(single_module_input(module.clone(), source, 1))
        .expect("semantic test update should succeed");
    let owner = DeclarationId::new(module, "Main".into());
    let callable = CallableId::new(owner, Selector::method("value", []).unwrap(), DispatchSide::Class);
    assert!(
        update.snapshot.callable_analyses.contains_key(&callable),
        "builtin dispatch must not fail closed on legacy core surfaces that have no DB query products"
    );
}

#[test]
fn dependency_edit_remove_readd_recomputes_affected_summary_deterministically() {
    let module = ModuleId::resolved(
        ResolvedProjectId::from_raw(1),
        ModulePath::from_components(vec![ModuleComponent::from_identifier("main").unwrap()]),
    );
    let mut session = SemanticWorkspaceSession::new();
    let client_owner = DeclarationId::new(module.clone(), "Client".into());
    let client_read = CallableId::new(client_owner, Selector::method("read", []).unwrap(), DispatchSide::Class);
    let api_owner = DeclarationId::new(module.clone(), "Api".into());
    let api_value = CallableId::new(api_owner, Selector::method("value", []).unwrap(), DispatchSide::Class);
    let stable_owner = DeclarationId::new(module.clone(), "Stable".into());
    let stable_keep = CallableId::new(stable_owner, Selector::method("keep", []).unwrap(), DispatchSide::Class);

    let source_v1 = r#"
class Api {
  Self.value() -> Int { 1 }
}

class Stable {
  Self.keep() -> Bool { true }
}
class Client {
  Self.read() -> Object { Api.value() }
}
"#;
    let update_v1 = session
        .update(single_module_input(module.clone(), source_v1, 1))
        .expect("semantic test update should succeed");
    let client_v1 = update_v1.snapshot.callable_analyses.get(&client_read).cloned().expect("Client.read v1");
    let stable_v1 = update_v1.snapshot.callable_analyses.get(&stable_keep).cloned().expect("Stable.keep v1");
    assert!(update_v1.snapshot.callable_analyses.contains_key(&api_value));
    let client_key = QueryKey::CallableBody(client_read.clone());
    let client_revision = session
        .db()
        .query_state(&client_key)
        .and_then(|state| state.revision())
        .expect("initial caller computation");
    let client_call_v1 = client_v1
        .expressions
        .values()
        .find(|expression| source_v1.get(expression.range.start..expression.range.end) == Some("Api.value()"))
        .expect("initial caller expression");
    let client_range_v1 = client_call_v1.range;

    let source_v2 = r#"
class Api {
  Self.value() -> Int { 2 }
}
class Stable {
  Self.keep() -> Bool { true }
}
class Client {
  Self.read() -> Object { Api.value() }
}
"#;
    let update_v2 = session
        .update(single_module_input(module.clone(), source_v2, 2))
        .expect("semantic test update should succeed");
    assert_eq!(update_v2.stats.callables_recomputed, 1, "body-only edit should recompute Api.value");
    assert_eq!(update_v2.stats.callables_reused, 2, "body-only edit should reuse Client.read and Stable.keep");
    let client_v2 = update_v2.snapshot.callable_analyses.get(&client_read).cloned().expect("Client.read v2");
    assert_eq!(
        client_v1.dependency_fingerprint, client_v2.dependency_fingerprint,
        "reused caller must retain stable semantic result fingerprint"
    );
    // Revision 2 removes the blank line after Api. Both later members
    // move by one byte; semantic reuse must materialize current ranges
    // rather than retain the old Arc and its obsolete source attachment.
    assert!(!Arc::ptr_eq(&client_v1, &client_v2), "moved caller needs a fresh source attachment");
    assert!(!update_v2.recomputed_queries.contains(&client_key), "source relocation is not semantic replay");
    assert!(session.db().is_current(&client_key));
    assert_eq!(session.db().query_state(&client_key).and_then(|state| state.revision()), Some(client_revision));
    let client_call_v2 = client_v2.expressions.get(&client_call_v1.id).expect("stable caller expression");
    assert_eq!(client_call_v2.range.start + 1, client_range_v1.start);
    assert_eq!(client_call_v2.range.end + 1, client_range_v1.end);
    assert_eq!(source_v2.get(client_call_v2.range.start..client_call_v2.range.end), Some("Api.value()"));
    assert_eq!(client_v1.expressions.get(&client_call_v1.id).unwrap().range, client_range_v1);

    let stable_v2 = update_v2.snapshot.callable_analyses.get(&stable_keep).expect("Stable.keep v2");
    let stable_key = QueryKey::CallableBody(stable_keep.clone());
    assert!(!Arc::ptr_eq(&stable_v1, stable_v2), "moved independent body needs current provenance");
    assert_eq!(stable_v1.dependency_fingerprint, stable_v2.dependency_fingerprint);
    assert_eq!(stable_v2.body_range.start + 1, stable_v1.body_range.start);
    assert_eq!(stable_v2.body_range.end + 1, stable_v1.body_range.end);
    assert!(!update_v2.recomputed_queries.contains(&stable_key));
    assert!(session.db().is_current(&stable_key));

    let source_v3 = r#"
class Api {
  Self.value() -> String { "changed" }
}
class Stable {
  Self.keep() -> Bool { true }
}
class Client {
  Self.read() -> Object { Api.value() }
}
"#;
    let update_v3 = session
        .update(single_module_input(module.clone(), source_v3, 3))
        .expect("semantic test update should succeed");
    assert_eq!(update_v3.stats.callables_recomputed, 2, "signature edit must invalidate caller");
    let client_v3 = update_v3.snapshot.callable_analyses.get(&client_read).expect("Client.read v3");
    let string_ty = update_v3
        .snapshot
        .declarations
        .form(&telos_semantic::core_surface::universe_declaration(telos_native_meta::UniverseKey::String))
        .expect("String type");
    let call_v3 = client_v3
        .expressions
        .values()
        .find(|expression| source_v3.get(expression.range.start..expression.range.end) == Some("Api.value()"))
        .expect("Client.read call v3");
    assert_eq!(call_v3.knowledge.ty(), Some(string_ty));
    assert!(!Arc::ptr_eq(&client_v1, client_v3));

    let source_v4 = r#"
class Stable {
  Self.keep() -> Bool { true }
}
class Client {
  Self.read() -> Object { Api.value() }
}
"#;
    let update_v4 = session
        .update(single_module_input(module.clone(), source_v4, 4))
        .expect("semantic test update should succeed");
    assert!(
        update_v4
            .snapshot
            .callable_analyses
            .keys()
            .all(|callable| callable.try_declaration_owner().is_none_or(|owner| owner.name.as_ref() != "Api")),
        "removed declarations must not leave stale callable products"
    );

    let source_v5 = r#"
class Api {
  Self.value() -> String { "restored" }
}
class Stable {
  Self.keep() -> Bool { true }
}
class Client {
  Self.read() -> Object { Api.value() }
}
"#;
    let update_v5 = session
        .update(single_module_input(module, source_v5, 5))
        .expect("semantic test update should succeed");
    let client_v5 = update_v5.snapshot.callable_analyses.get(&client_read).expect("Client.read v5");
    let call_v5 = client_v5
        .expressions
        .values()
        .find(|expression| source_v5.get(expression.range.start..expression.range.end) == Some("Api.value()"))
        .expect("Client.read call v5");
    assert_eq!(call_v5.knowledge.ty(), Some(string_ty));
    assert!(update_v5.snapshot.callable_analyses.contains_key(&api_value));
    assert!(update_v5.snapshot.internal_incidents.is_empty());
}

#[test]
fn callable_body_separates_declaration_contract_from_recursive_effective_signature() {
    let module = ModuleId::resolved(
        ResolvedProjectId::from_raw(1),
        ModulePath::from_components(vec![ModuleComponent::from_identifier("main").unwrap()]),
    );
    let source = r#"
class Worker {
  init Self(_ value: Int) { }
  Self.ordinary() -> Int { 1 }
  Self.recur(_ n: Int) -> Int {
    if n <= 0 { 0 } else { Self.recur(n - 1) }
  }
}
"#;
    let mut session = SemanticWorkspaceSession::new();
    let update = session
        .update(single_module_input(module.clone(), source, 1))
        .expect("semantic test update should succeed");
    assert!(!update.snapshot.has_errors(), "diagnostics: {:?}", update.snapshot.diagnostics);

    let worker_decl = DeclarationId::new(module, "Worker".into());
    let ordinary_id = CallableId::new(worker_decl.clone(), Selector::method("ordinary", []).unwrap(), DispatchSide::Class);
    let recur_id = CallableId::new(
        worker_decl.clone(),
        Selector::method("recur", [telos_common::selector::SelectorSlot::Positional]).unwrap(),
        DispatchSide::Class,
    );
    let factory_id = CallableId::new(
        worker_decl.clone(),
        Selector::method("call", [telos_common::selector::SelectorSlot::Positional]).unwrap(),
        DispatchSide::Class,
    );
    let init_body_id = update
        .snapshot
        .constructor_initializations()
        .get(&factory_id)
        .map(|entry| entry.initializer.clone())
        .expect("canonical constructor initialization entry");

    let ordinary_edges = session
        .db()
        .index()
        .dependencies_of(&QueryKey::CallableBody(ordinary_id.clone()))
        .expect("ordinary body edges");
    assert!(
        ordinary_edges
            .iter()
            .any(|edge| edge.dependency == QueryKey::CallableDeclarationContract(ordinary_id.clone())),
        "ordinary body must depend on its CallableDeclarationContract"
    );
    assert!(
        !ordinary_edges
            .iter()
            .any(|edge| edge.dependency == QueryKey::CallableSignature(ordinary_id.clone())),
        "nonrecursive ordinary body must not depend on its own CallableSignature"
    );

    let recur_edges = session
        .db()
        .index()
        .dependencies_of(&QueryKey::CallableBody(recur_id.clone()))
        .expect("recursive body edges");
    assert!(
        recur_edges
            .iter()
            .any(|edge| edge.dependency == QueryKey::CallableDeclarationContract(recur_id.clone())),
        "recursive body must depend on its CallableDeclarationContract"
    );
    assert!(
        recur_edges.iter().any(|edge| edge.dependency == QueryKey::CallableSignature(recur_id.clone())),
        "recursive body must depend on its own CallableSignature for the recursive call"
    );

    let init_edges = session
        .db()
        .index()
        .dependencies_of(&QueryKey::CallableBody(init_body_id))
        .expect("initializer body edges");
    assert!(
        init_edges
            .iter()
            .any(|edge| edge.dependency == QueryKey::CallableDeclarationContract(factory_id.clone())),
        "constructor instance body must depend on its class-side factory CallableDeclarationContract"
    );
}

#[test]
fn inherent_admission_reconciles_primary_precedence_and_last_contribution_removal() {
    use telos_semantic::diagnostic::DiagnosticCode;
    use telos_semantic::impls::CallableDefinitionOrigin;

    let module = ModuleId::resolved(
        ResolvedProjectId::from_raw(702),
        ModulePath::from_components(vec![ModuleComponent::from_identifier("inherent_admission").unwrap()]),
    );
    let owner = DeclarationId::new(module.clone(), "Admission".into());
    let selector = Selector::method("value", []).unwrap();
    let callable = CallableId::new(owner.clone(), selector.clone(), DispatchSide::Class);
    let definition_key = QueryKey::CallableDefinition(callable.clone());
    let contract_key = QueryKey::CallableDeclarationContract(callable.clone());
    let body_key = QueryKey::CallableBody(callable.clone());
    let mut session = SemanticWorkspaceSession::new();
    let initial = "class Admission {}\nimpl Admission { Self.value() -> Int { 1 } }";
    let conflicting = "class Admission { Self.value() -> String { \"primary\" } }\nimpl Admission { Self.value() -> Int { 1 } }";

    let first = session.update(single_module_input(module.clone(), initial, 1)).expect("initial admission");
    let definition = first.snapshot.callable_definitions.get(&callable).expect("admitted inherent definition");
    assert!(matches!(definition.origin, CallableDefinitionOrigin::InherentImpl(_)));
    assert!(session.db().is_current(&definition_key));

    let second = session
        .update(single_module_input(module.clone(), conflicting, 2))
        .expect("primary replacement");
    assert!(
        second
            .snapshot
            .all_diagnostics()
            .any(|diagnostic| diagnostic.code == DiagnosticCode::ImplMemberConflict)
    );
    assert!(
        second
            .snapshot
            .callable_definitions
            .get(&callable)
            .is_none_or(|definition| { matches!(definition.origin, CallableDefinitionOrigin::PrimaryDeclaration) })
    );
    assert!(session.db().product(&definition_key).is_none());
    let string_ty = second
        .snapshot
        .declarations
        .form(&telos_semantic::core_surface::universe_declaration(telos_native_meta::UniverseKey::String))
        .expect("String type");
    let signature = second.snapshot.callable_signatures.get(&callable).expect("primary signature");
    assert_eq!(signature.declared_return.canonical_type(), Some(string_ty));
    assert!(session.db().is_current(&contract_key));
    assert!(session.db().is_current(&body_key));

    let third = session.update(single_module_input(module.clone(), initial, 3)).expect("re-admission");
    let definition = third.snapshot.callable_definitions.get(&callable).expect("re-admitted inherent definition");
    assert!(matches!(definition.origin, CallableDefinitionOrigin::InherentImpl(_)));
    assert!(session.db().is_current(&definition_key));
    assert!(session.db().is_current(&body_key));
    for key in [&contract_key, &body_key] {
        let dependencies = session.db().index().dependencies_of(key).expect("admitted callable observations");
        assert!(
            dependencies
                .iter()
                .any(|edge| edge.dependency == definition_key && Some(edge.observed_fingerprint) == session.db().ready_product_fingerprint(&definition_key)),
            "re-admitted callable must observe its exact definition: {key:?}"
        );
    }

    let fourth = session
        .update(single_module_input(module, "class Admission {}", 4))
        .expect("last contribution removed");
    assert!(fourth.snapshot.callable_definitions.get(&callable).is_none());
    assert!(fourth.snapshot.callable_signatures.get(&callable).is_none());
    assert!(fourth.snapshot.callable_analyses.get(&callable).is_none());
    assert!(
        fourth
            .snapshot
            .dispatch
            .get_surface(&owner)
            .expect("primary surface")
            .get_callable_id(DispatchSide::Class, &selector)
            .is_none()
    );
    for key in [definition_key, contract_key, body_key] {
        assert!(session.db().product(&key).is_none(), "obsolete product survived: {key:?}");
    }
}
