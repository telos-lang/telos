//! Incremental coverage for canonical open-record products.

use super::support::single_module_input;
use std::sync::Arc;
use telos_common::selector::{Selector, SelectorSlot};
use telos_modules::identity::{ModuleComponent, ModuleId, ModulePath, ResolvedProjectId};
use telos_semantic::checker::analysis::CallableAnalysisStatus;
use telos_semantic::db::{QueryKey, fingerprint::callable_signature_product_fingerprint};
use telos_semantic::diagnostic::DiagnosticCode;
use telos_semantic::identity::{CallableId, DeclarationId, DispatchSide};
use telos_semantic::session::SemanticWorkspaceSession;
use telos_semantic::types::row::RecordRowTail;
use telos_semantic::types::store::TypeData;

fn module() -> ModuleId {
    ModuleId::resolved(
        ResolvedProjectId::from_raw(1),
        ModulePath::from_components(vec![ModuleComponent::from_identifier("main").expect("valid module component")]),
    )
}

fn callable(module: &ModuleId, owner: &str, name: &str) -> CallableId {
    CallableId::new(
        DeclarationId::new(module.clone(), owner.into()),
        Selector::method(name, []).expect("valid method selector"),
        DispatchSide::Class,
    )
}

fn api_callable(module: &ModuleId) -> CallableId {
    CallableId::new(
        DeclarationId::new(module.clone(), "Api".into()),
        Selector::method("preserve", [SelectorSlot::Positional]).expect("valid preserve selector"),
        DispatchSide::Class,
    )
}

fn consumer_callable(module: &ModuleId) -> CallableId {
    callable(module, "Consumer", "read")
}

fn row_api_source(body: &str, prefix_type: &str, binder: &str) -> String {
    format!(
        r#"
class Api {{
  Self.preserve<{binder}>(_ value: {{ name: {prefix_type}, **R }}) -> {{ name: {prefix_type}, **R }} where R: RecordFields {{
    {body}
  }}
}}

class Consumer {{
  Self.read() -> {{ name: String, age: Int }} {{
    Api.preserve({{name: "n", age: 1}})
  }}
}}
"#,
    )
}

fn diagnostic_codes(session: &SemanticWorkspaceSession, module: &ModuleId) -> Vec<DiagnosticCode> {
    let mut codes = session
        .last_snapshot()
        .and_then(|snapshot| snapshot.diagnostics.get(module).cloned())
        .map(|diagnostics| diagnostics.iter().map(|diagnostic| diagnostic.code).collect::<Vec<_>>())
        .unwrap_or_default();
    codes.sort_by_key(|code| code.as_str());
    codes
}

fn record_tail(session: &SemanticWorkspaceSession, module: &ModuleId) -> Option<RecordRowTail> {
    let snapshot = session.last_snapshot()?;
    let signature = snapshot.callable_signatures.get(&api_callable(module))?;
    let ty = signature.parameters.first()?.declared_type.canonical_type()?;
    let TypeData::Record(row_id) = snapshot.store.get(ty) else {
        return None;
    };
    Some(snapshot.store.record_row(*row_id).tail)
}

#[test]
fn row_body_only_edit_preserves_signature_semantics() {
    // Add a non-tail expression without changing the returned row value.
    row_body_edit_preserves_signature("1\n    value", true);
}

#[test]
fn row_whitespace_only_edit_reuses_both_bodies() {
    row_body_edit_preserves_signature("value ", false);
}

fn row_body_edit_preserves_signature(edited_body: &str, structural_edit: bool) {
    let module = module();
    let mut session = SemanticWorkspaceSession::new();
    let source_a = row_api_source("value", "String", "**R");
    let update_a = session
        .update(single_module_input(module.clone(), &source_a, 1))
        .expect("semantic test update should succeed");
    assert!(!update_a.snapshot.has_errors(), "initial row source must be valid");
    let consumer_a = update_a
        .snapshot
        .callable_analyses
        .get(&consumer_callable(&module))
        .cloned()
        .expect("initial dependent analysis");
    let signature_a = update_a
        .snapshot
        .callable_signatures
        .get(&api_callable(&module))
        .expect("initial row signature");

    let api = api_callable(&module);
    let consumer = consumer_callable(&module);
    let provider_a = update_a.snapshot.callable_analyses.get(&api).expect("initial provider body");
    let rev_a = update_a.snapshot.id.revision();
    let source_b = row_api_source(edited_body, "String", "**R");
    let update_b = session
        .update(single_module_input(module.clone(), &source_b, 2))
        .expect("semantic test update should succeed");
    assert!(!update_b.snapshot.has_errors(), "body-only row edit must remain valid");
    let rev_b = update_b.snapshot.id.revision();
    assert_ne!(rev_a, rev_b);
    let expected_recomputed = if structural_edit { 1 } else { 0 };
    assert_eq!(update_b.stats.callables_recomputed, expected_recomputed);
    assert_eq!(update_b.stats.callables_reused, 2 - expected_recomputed);
    let provider_b = update_b.snapshot.callable_analyses.get(&api).expect("updated provider body");
    assert!(!Arc::ptr_eq(provider_a, provider_b), "both edits require a fresh source attachment");
    if !structural_edit {
        assert_eq!(provider_a.dependency_fingerprint, provider_b.dependency_fingerprint);
        assert!(!update_b.recomputed_queries.contains(&QueryKey::CallableBody(api.clone())));
        for (id, expression) in provider_a.expressions.iter() {
            let current = provider_b.expressions.get(id).expect("stable provider expression identity");
            assert_eq!(
                source_a.get(expression.range.start..expression.range.end).expect("original source expression"),
                source_b.get(current.range.start..current.range.end).expect("current source expression"),
            );
        }
    }
    for (callable, expected_revision) in [(&api, if structural_edit { rev_b } else { rev_a }), (&consumer, rev_a)] {
        let state = session.db().query_state(&QueryKey::CallableBody(callable.clone())).expect("body query state");
        assert_eq!(state.revision(), Some(expected_revision));
        assert_eq!(state.validated_revision(), Some(rev_b));
    }
    let attachment = update_b
        .snapshot
        .source_index()
        .formal_attachment(&consumer)
        .expect("reused consumer source attachment");
    assert!(
        attachment
            .expression_sites
            .iter()
            .any(|site| source_b.get(site.range.start..site.range.end) == Some("Api.preserve({name: \"n\", age: 1})")),
        "reused consumer must project current call range"
    );
    super::support::assert_relocated_body(
        &consumer_a,
        update_b
            .snapshot
            .callable_analyses
            .get(&consumer_callable(&module))
            .expect("reused dependent analysis"),
        &update_a.snapshot,
        &update_b.snapshot,
    );
    assert_eq!(
        record_tail(&session, &module),
        Some(RecordRowTail::Parameter(record_tail_parameter(&session, &module)))
    );
    let signature_b = update_b
        .snapshot
        .callable_signatures
        .get(&api_callable(&module))
        .expect("updated row signature");
    assert_eq!(
        callable_signature_product_fingerprint(signature_a, &update_a.snapshot.store),
        callable_signature_product_fingerprint(signature_b, &update_b.snapshot.store),
        "body-only edit must preserve canonical row signature product"
    );
    let signature_state = session
        .db()
        .query_state(&QueryKey::CallableSignature(api_callable(&module)))
        .expect("signature state");
    assert_eq!(signature_state.validated_revision(), Some(update_b.snapshot.id.revision()));
}

fn record_tail_parameter(session: &SemanticWorkspaceSession, module: &ModuleId) -> telos_semantic::types::id::TypeParameterId {
    let snapshot = session.last_snapshot().expect("latest snapshot");
    let signature = snapshot.callable_signatures.get(&api_callable(module)).expect("row API signature");
    let ty = signature
        .parameters
        .first()
        .and_then(|parameter| parameter.declared_type.canonical_type())
        .expect("record parameter");
    let TypeData::Record(row_id) = snapshot.store.get(ty) else {
        panic!("row API parameter must be a Record")
    };
    let row = snapshot.store.record_row(*row_id);
    let RecordRowTail::Parameter(parameter) = row.tail else {
        panic!("row API parameter must retain its stable row tail")
    };
    parameter
}

#[test]
fn row_prefix_edit_invalidates_dependent_call() {
    let module = module();
    let mut session = SemanticWorkspaceSession::new();
    let source_a = row_api_source("value", "String", "**R");
    let update_a = session
        .update(single_module_input(module.clone(), &source_a, 1))
        .expect("semantic test update should succeed");
    assert!(!update_a.snapshot.has_errors());
    let consumer_a = update_a
        .snapshot
        .callable_analyses
        .get(&consumer_callable(&module))
        .cloned()
        .expect("initial dependent analysis");

    let source_c = row_api_source("value", "Int", "**R");
    let update_c = session
        .update(single_module_input(module.clone(), &source_c, 2))
        .expect("semantic test update should succeed");
    assert!(update_c.stats.callables_recomputed >= 2, "signature edit must recheck API and dependent caller");
    let consumer_c = update_c
        .snapshot
        .callable_analyses
        .get(&consumer_callable(&module))
        .cloned()
        .expect("updated dependent analysis");
    assert!(
        !Arc::ptr_eq(&consumer_a, &consumer_c),
        "known row prefix edit must invalidate dependent analysis"
    );
    let codes = diagnostic_codes(&session, &module);
    assert!(
        codes.contains(&DiagnosticCode::ArgumentMismatch)
            || codes.contains(&DiagnosticCode::GenericInferenceConflict)
            || codes.contains(&DiagnosticCode::RecordRowInferenceConflict),
        "prefix edit must leave an argument or row conflict diagnostic: {codes:?}"
    );
}

#[test]
fn explicit_default_row_classifier_preserves_semantics() {
    let module = module();
    let mut session = SemanticWorkspaceSession::new();
    let source_a = row_api_source("value", "String", "**R");
    let update_a = session
        .update(single_module_input(module.clone(), &source_a, 1))
        .expect("semantic test update should succeed");
    assert!(!update_a.snapshot.has_errors(), "initial diagnostics: {:?}", update_a.snapshot.diagnostics);
    let tail_a = record_tail(&session, &module).expect("initial record tail");
    let sig_a = update_a.snapshot.callable_signatures.get(&api_callable(&module)).expect("initial signature");
    let fp_a = callable_signature_product_fingerprint(sig_a, &update_a.snapshot.store);

    let source_b = row_api_source("value", "String", "**R: Type");
    let update_b = session
        .update(single_module_input(module.clone(), &source_b, 2))
        .expect("semantic test update should succeed");
    assert!(
        !update_b.snapshot.has_errors(),
        "explicit default diagnostics: {:?}",
        update_b.snapshot.diagnostics
    );
    let tail_b = record_tail(&session, &module).expect("explicit default record tail");
    let sig_b = update_b
        .snapshot
        .callable_signatures
        .get(&api_callable(&module))
        .expect("explicit default signature");
    let fp_b = callable_signature_product_fingerprint(sig_b, &update_b.snapshot.store);

    assert_eq!(tail_a, tail_b, "explicit `Type` member classifier must preserve canonical row tail");
    assert_eq!(fp_a, fp_b, "explicit `Type` member classifier must preserve canonical callable signature");
}

#[test]
fn incompatible_row_binder_edit_retires_previous_signature() {
    let module = module();
    let mut session = SemanticWorkspaceSession::new();
    let source_a = row_api_source("value", "String", "**R");
    let update_a = session
        .update(single_module_input(module.clone(), &source_a, 1))
        .expect("semantic test update should succeed");
    assert!(!update_a.snapshot.has_errors());
    let old_tail = record_tail(&session, &module).expect("initial record tail");
    let api_a = update_a
        .snapshot
        .callable_analyses
        .get(&api_callable(&module))
        .cloned()
        .expect("initial analysis");

    let source_bad = row_api_source("value", "String", "*R");
    let update_bad = session
        .update(single_module_input(module.clone(), &source_bad, 2))
        .expect("semantic test update should succeed");
    assert!(
        !diagnostic_codes(&session, &module).is_empty(),
        "positional pack `*R` in an unordered record tail must emit a diagnostic"
    );
    let api_bad = update_bad
        .snapshot
        .callable_analyses
        .get(&api_callable(&module))
        .cloned()
        .expect("invalid API analysis remains published for tooling");
    assert!(!Arc::ptr_eq(&api_a, &api_bad), "incompatible row edit must not reuse stale callable analysis");
    assert_ne!(record_tail(&session, &module), Some(old_tail));

    let update_recovered = session
        .update(single_module_input(module.clone(), &source_a, 3))
        .expect("semantic test update should succeed");
    assert!(
        !update_recovered.snapshot.has_errors(),
        "recovery diagnostics: {:?}",
        update_recovered.snapshot.diagnostics
    );
    assert_eq!(record_tail(&session, &module), Some(old_tail));
}

#[test]
fn cold_and_incremental_row_semantics_match() {
    let module = module();
    let source_a = row_api_source("value", "String", "**R");
    let source_c = row_api_source("value", "Int", "**R");

    let mut incremental = SemanticWorkspaceSession::new();
    let _ = incremental
        .update(single_module_input(module.clone(), &source_a, 1))
        .expect("semantic test update should succeed");
    let incremental_result = incremental
        .update(single_module_input(module.clone(), &source_c, 2))
        .expect("semantic test update should succeed");
    let incremental_codes = diagnostic_codes(&incremental, &module);
    let incremental_status = incremental_result
        .snapshot
        .callable_analyses
        .get(&consumer_callable(&module))
        .map(|analysis| analysis.status);

    let mut cold = SemanticWorkspaceSession::new();
    let cold_result = cold
        .update(single_module_input(module.clone(), &source_c, 1))
        .expect("semantic test update should succeed");
    let cold_codes = diagnostic_codes(&cold, &module);
    let cold_status = cold_result
        .snapshot
        .callable_analyses
        .get(&consumer_callable(&module))
        .map(|analysis| analysis.status);

    assert_eq!(incremental_codes, cold_codes, "incremental and cold diagnostics must agree");
    assert_eq!(incremental_status, cold_status, "incremental and cold callable status must agree");
}

#[test]
fn retained_snapshot_preserves_previous_open_row_denotation() {
    let module = module();
    let mut session = SemanticWorkspaceSession::new();
    let source_a = row_api_source("value", "String", "**R");
    let update_a = session
        .update(single_module_input(module.clone(), &source_a, 1))
        .expect("semantic test update should succeed");
    assert_eq!(
        record_tail(&session, &module),
        Some(RecordRowTail::Parameter(record_tail_parameter(&session, &module)))
    );
    let old_snapshot = update_a.snapshot.clone();

    let source_c = row_api_source("value", "Int", "**R");
    let _ = session
        .update(single_module_input(module.clone(), &source_c, 2))
        .expect("semantic test update should succeed");

    let old_signature = old_snapshot.callable_signatures.get(&api_callable(&module)).expect("old row signature");
    let old_ty = old_signature
        .parameters
        .first()
        .and_then(|parameter| parameter.declared_type.canonical_type())
        .expect("old row parameter");
    let TypeData::Record(old_row_id) = old_snapshot.store.get(old_ty) else {
        panic!("old parameter must remain a Record")
    };
    assert!(matches!(old_snapshot.store.record_row(*old_row_id).tail, RecordRowTail::Parameter(_)));
    assert_eq!(
        old_snapshot.store.record_row(*old_row_id).fields[0].key.as_symbol().expect("symbol row field"),
        "name"
    );
}

#[test]
fn solver_row_variables_never_appear_in_published_products() {
    let module = module();
    let mut session = SemanticWorkspaceSession::new();
    let update = session
        .update(single_module_input(module.clone(), &row_api_source("value", "String", "**R"), 1))
        .expect("semantic test update should succeed");
    let debug = format!("{:?}", update.snapshot);
    assert!(!debug.contains("RecordRowVarId"), "solver-local row variables must not enter snapshots");
    assert!(!debug.contains("RecordRowSolver"), "solver sessions must not enter snapshots");
    assert!(
        update
            .snapshot
            .callable_analyses
            .values()
            .all(|analysis| !matches!(analysis.status, CallableAnalysisStatus::InternalFailure(_)))
    );
}
