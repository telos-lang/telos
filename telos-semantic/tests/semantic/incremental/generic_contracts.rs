//! Incremental invalidation for callable-local and variant-local generic contracts.

use super::support::single_module_input;
use std::sync::Arc;
use telos_common::selector::{SelectorBase, SelectorKind};
use telos_modules::identity::{ModuleComponent, ModuleId, ModulePath, ResolvedProjectId};
use telos_semantic::checker::analysis::{AnalysisStatus, ExpressionAnalysis};
use telos_semantic::db::QueryKey;
use telos_semantic::diagnostic::DiagnosticCode;
use telos_semantic::identity::{CallableId, DeclarationId, DispatchSide};
use telos_semantic::match_semantics::{PatternResolution, PatternUsefulness};
use telos_semantic::session::SemanticWorkspaceSession;
use telos_semantic::snapshot::SemanticSnapshot;
use telos_semantic::types::proof::FrozenMatchResolution;

fn module(raw: u32) -> ModuleId {
    ModuleId::resolved(
        ResolvedProjectId::from_raw(raw),
        ModulePath::from_components(vec![ModuleComponent::from_identifier("main").expect("valid module component")]),
    )
}

fn callable_id(snapshot: &SemanticSnapshot, module: &ModuleId, owner: &str, name: &str, side: DispatchSide) -> CallableId {
    let owner = DeclarationId::new(module.clone(), owner.into());
    snapshot
        .callable_signatures
        .iter()
        .map(|(callable, _)| callable)
        .find(|callable| callable.owner == owner && callable.side == side && matches!(&callable.selector.base, SelectorBase::Named(base) if base == name))
        .cloned()
        .unwrap_or_else(|| panic!("missing callable {owner:?}.{name} on {side:?}"))
}

fn subscript_setter_id(snapshot: &SemanticSnapshot, module: &ModuleId, owner: &str, side: DispatchSide) -> CallableId {
    let owner = DeclarationId::new(module.clone(), owner.into());
    snapshot
        .callable_signatures
        .iter()
        .map(|(callable, _)| callable)
        .find(|callable| callable.owner == owner && callable.side == side && callable.selector.kind == SelectorKind::SubscriptSet)
        .cloned()
        .unwrap_or_else(|| panic!("missing subscript setter on {owner:?}"))
}

fn diagnostic_codes(snapshot: &SemanticSnapshot, module: &ModuleId) -> Vec<DiagnosticCode> {
    let mut codes = snapshot
        .diagnostics
        .get(module)
        .map(|diagnostics| diagnostics.iter().map(|diagnostic| diagnostic.code).collect::<Vec<_>>())
        .unwrap_or_default();
    codes.sort_by_key(|code| code.as_str());
    codes
}

fn expression<'a>(snapshot: &'a SemanticSnapshot, module: &ModuleId, callable: &CallableId, needle: &str) -> &'a ExpressionAnalysis {
    let source = &snapshot.sources[module].text;
    snapshot
        .callable_analyses
        .get(callable)
        .expect("callable analysis")
        .expressions
        .values()
        .find(|expression| {
            source
                .get(expression.range.start..expression.range.end)
                .is_some_and(|text| text.contains(needle))
        })
        .unwrap_or_else(|| panic!("missing expression containing {needle:?}"))
}

fn first_match<'a>(snapshot: &'a SemanticSnapshot, callable: &CallableId) -> &'a FrozenMatchResolution {
    snapshot
        .callable_analyses
        .get(callable)
        .expect("match callable")
        .match_resolutions
        .values()
        .next()
        .expect("match resolution")
}

#[test]
fn constructor_generic_bound_edit_invalidates_dependent_call_and_matches_cold() {
    let module = module(601);
    let source_without_bound = r#"
class Number {}
class Box<T> {
  init Self<U>(_ value: T, _ metadata: U) {}
}
class Consumer {
  Self.use() -> Box<Int> {
    Box(1, "metadata")
  }
}
"#;
    let source_with_bound = r#"
class Number {}
class Box<T> {
  init Self<U>(_ value: T, _ metadata: U) where U <: Number {}
}
class Consumer {
  Self.use() -> Box<Int> {
    Box(1, "metadata")
  }
}
"#;

    let mut incremental = SemanticWorkspaceSession::new();
    let first = incremental
        .update(single_module_input(module.clone(), source_without_bound, 1))
        .expect("semantic test update should succeed");
    assert!(
        !first.snapshot.has_errors(),
        "unbounded constructor call must be valid: {:?}",
        first.snapshot.diagnostics
    );

    let constructor = callable_id(&first.snapshot, &module, "Box", "call", DispatchSide::Class);
    let consumer = callable_id(&first.snapshot, &module, "Consumer", "use", DispatchSide::Class);
    let signature_key = QueryKey::CallableSignature(constructor.clone());
    let constructor_fp1 = incremental
        .db()
        .ready_product_fingerprint(&signature_key)
        .expect("constructor signature fingerprint");
    let consumer_v1 = first.snapshot.callable_analyses.get(&consumer).cloned().expect("consumer analysis v1");

    let second = incremental
        .update(single_module_input(module.clone(), source_with_bound, 2))
        .expect("semantic test update should succeed");
    let constructor_fp2 = incremental
        .db()
        .ready_product_fingerprint(&signature_key)
        .expect("updated constructor signature fingerprint");
    assert_ne!(
        constructor_fp1, constructor_fp2,
        "constructor local bound edit must change its product fingerprint"
    );
    assert!(second.recomputed.contains(&QueryKey::CallableBody(consumer.clone())));
    assert!(diagnostic_codes(&second.snapshot, &module).contains(&DiagnosticCode::GenericConstraintUnsatisfied));
    let consumer_v2 = second.snapshot.callable_analyses.get(&consumer).expect("consumer analysis v2");
    assert!(
        !Arc::ptr_eq(&consumer_v1, consumer_v2),
        "dependent constructor call must not reuse its body analysis"
    );
    let call_v2 = expression(&second.snapshot, &module, &consumer, "Box(1, \"metadata\")");
    assert!(matches!(call_v2.status, AnalysisStatus::Invalid(_)));

    let mut cold = SemanticWorkspaceSession::new();
    let cold_update = cold
        .update(single_module_input(module.clone(), source_with_bound, 1))
        .expect("semantic test update should succeed");
    let cold_consumer = callable_id(&cold_update.snapshot, &module, "Consumer", "use", DispatchSide::Class);
    let cold_call = expression(&cold_update.snapshot, &module, &cold_consumer, "Box(1, \"metadata\")");
    assert_eq!(diagnostic_codes(&second.snapshot, &module), diagnostic_codes(&cold_update.snapshot, &module));
    assert_eq!(call_v2.callable, cold_call.callable, "cold and incremental calls must retain CallableId");
    assert_eq!(call_v2.knowledge.status(), cold_call.knowledge.status());
    assert_eq!(
        matches!(call_v2.status, AnalysisStatus::Invalid(_)),
        matches!(cold_call.status, AnalysisStatus::Invalid(_))
    );
}

#[test]
fn setter_and_index_generic_contract_edits_invalidate_dependent_calls() {
    let setter_module = module(602);
    let setter_a = r#"
class Number {}
class Box {
  value<T>=(_ next: T) { }
  run() -> Unit { self.value = "text" }
}
"#;
    let setter_b = r#"
class Number {}
class Box {
  value<T>=(_ next: T) where T <: Number { }
  run() -> Unit { self.value = "text" }
}
"#;
    let mut setter_session = SemanticWorkspaceSession::new();
    let setter_first = setter_session
        .update(single_module_input(setter_module.clone(), setter_a, 1))
        .expect("semantic test update should succeed");
    assert!(
        !setter_first.snapshot.has_errors(),
        "unbounded setter call must be valid: {:?}",
        setter_first.snapshot.diagnostics
    );
    let setter = callable_id(&setter_first.snapshot, &setter_module, "Box", "value", DispatchSide::Instance);
    let setter_run = callable_id(&setter_first.snapshot, &setter_module, "Box", "run", DispatchSide::Instance);
    let setter_fp1 = setter_session
        .db()
        .ready_product_fingerprint(&QueryKey::CallableSignature(setter.clone()))
        .expect("setter fingerprint");
    let setter_body_v1 = setter_first.snapshot.callable_analyses.get(&setter_run).cloned().expect("setter caller v1");
    let setter_second = setter_session
        .update(single_module_input(setter_module.clone(), setter_b, 2))
        .expect("semantic test update should succeed");
    let setter_fp2 = setter_session
        .db()
        .ready_product_fingerprint(&QueryKey::CallableSignature(setter.clone()))
        .expect("updated setter fingerprint");
    assert_ne!(setter_fp1, setter_fp2, "setter local bound edit must change its product fingerprint");
    assert!(!Arc::ptr_eq(
        &setter_body_v1,
        setter_second.snapshot.callable_analyses.get(&setter_run).expect("setter caller v2")
    ));
    assert!(diagnostic_codes(&setter_second.snapshot, &setter_module).contains(&DiagnosticCode::GenericConstraintUnsatisfied));

    let index_module = module(603);
    let index_a = r#"
class Number {}
class Store {
  [_ key: U]<U>=(_ value: U) { }
  run(_ store: Store) -> Unit { store["text"] = "text" }
}
"#;
    let index_b = r#"
class Number {}
class Store {
  [_ key: U]<U>=(_ value: U) where U <: Number { }
  run(_ store: Store) -> Unit { store["text"] = "text" }
}
"#;
    let mut index_session = SemanticWorkspaceSession::new();
    let index_first = index_session
        .update(single_module_input(index_module.clone(), index_a, 1))
        .expect("semantic test update should succeed");
    assert!(
        !index_first.snapshot.has_errors(),
        "unbounded index setter call must be valid: {:?}",
        index_first.snapshot.diagnostics
    );
    let index_setter = subscript_setter_id(&index_first.snapshot, &index_module, "Store", DispatchSide::Instance);
    let index_run = callable_id(&index_first.snapshot, &index_module, "Store", "run", DispatchSide::Instance);
    let index_fp1 = index_session
        .db()
        .ready_product_fingerprint(&QueryKey::CallableSignature(index_setter.clone()))
        .expect("index setter fingerprint");
    let index_body_v1 = index_first.snapshot.callable_analyses.get(&index_run).cloned().expect("index caller v1");
    let index_second = index_session
        .update(single_module_input(index_module.clone(), index_b, 2))
        .expect("semantic test update should succeed");
    let index_fp2 = index_session
        .db()
        .ready_product_fingerprint(&QueryKey::CallableSignature(index_setter))
        .expect("updated index setter fingerprint");
    assert_ne!(index_fp1, index_fp2, "index local bound edit must change its product fingerprint");
    assert!(!Arc::ptr_eq(
        &index_body_v1,
        index_second.snapshot.callable_analyses.get(&index_run).expect("index caller v2")
    ));
    assert!(diagnostic_codes(&index_second.snapshot, &index_module).contains(&DiagnosticCode::GenericConstraintUnsatisfied));
}

#[test]
fn variant_generic_payload_and_result_edits_invalidate_construction_and_match() {
    let module = module(604);
    let source_a = r#"
data Expr<T> {
  Wrap<U>(_ value: U) -> Expr<Int>
}
class Producer {
  Self.build() -> Expr<Int> { Expr::Wrap(1) }
}
class Evaluator {
  eval(_ value: Expr<Int>) -> Int {
    match value { Expr::Wrap(x) => 1 }
  }
}
"#;
    let source_b = r#"
data Expr<T> {
  Wrap<U>(_ value: List<U>) -> Expr<List<U>> where U <: Object
}
class Producer {
  Self.build() -> Expr<List<Int>> { Expr::Wrap(1) }
}
class Evaluator {
  eval(_ value: Expr<Int>) -> Int {
    match value { Expr::Wrap(x) => 1 }
  }
}
"#;

    let mut incremental = SemanticWorkspaceSession::new();
    let first = incremental
        .update(single_module_input(module.clone(), source_a, 1))
        .expect("semantic test update should succeed");
    assert!(
        !first.snapshot.has_errors(),
        "initial variant construction/match must be valid: {:?}",
        first.snapshot.diagnostics
    );
    let producer = callable_id(&first.snapshot, &module, "Producer", "build", DispatchSide::Class);
    let evaluator = callable_id(&first.snapshot, &module, "Evaluator", "eval", DispatchSide::Instance);
    let enum_owner = DeclarationId::new(module.clone(), "Expr".into());
    let enum_key = QueryKey::EnumDeclaration(enum_owner);
    let enum_fp1 = incremental.db().ready_product_fingerprint(&enum_key).expect("initial enum fingerprint");
    let producer_v1 = first.snapshot.callable_analyses.get(&producer).cloned().expect("producer v1");
    let evaluator_v1 = first.snapshot.callable_analyses.get(&evaluator).cloned().expect("evaluator v1");
    let match_v1 = first_match(&first.snapshot, &evaluator);
    assert_eq!(match_v1.arms[0].usefulness, PatternUsefulness::Useful);

    let second = incremental
        .update(single_module_input(module.clone(), source_b, 2))
        .expect("semantic test update should succeed");
    let enum_fp2 = incremental.db().ready_product_fingerprint(&enum_key).expect("updated enum fingerprint");
    assert_ne!(enum_fp1, enum_fp2, "variant payload/result/bound edit must change enum product fingerprint");
    assert!(!Arc::ptr_eq(
        &producer_v1,
        second.snapshot.callable_analyses.get(&producer).expect("producer v2")
    ));
    assert!(!Arc::ptr_eq(
        &evaluator_v1,
        second.snapshot.callable_analyses.get(&evaluator).expect("evaluator v2")
    ));
    assert!(
        !diagnostic_codes(&second.snapshot, &module).is_empty(),
        "invalid construction/match must publish diagnostics"
    );
    let match_v2 = first_match(&second.snapshot, &evaluator);
    assert_ne!(match_v1.arms[0].usefulness, match_v2.arms[0].usefulness);
    assert!(matches!(&match_v2.arms[0].pattern, PatternResolution::Variant(_)));

    let mut cold = SemanticWorkspaceSession::new();
    let cold_update = cold
        .update(single_module_input(module.clone(), source_b, 1))
        .expect("semantic test update should succeed");
    let cold_evaluator = callable_id(&cold_update.snapshot, &module, "Evaluator", "eval", DispatchSide::Instance);
    let cold_match = first_match(&cold_update.snapshot, &cold_evaluator);
    assert_eq!(
        match_v2.arms[0].usefulness, cold_match.arms[0].usefulness,
        "cold and incremental variant usefulness must agree"
    );
    assert_eq!(diagnostic_codes(&second.snapshot, &module), diagnostic_codes(&cold_update.snapshot, &module));
}

#[test]
fn cold_and_incremental_variant_openings_are_alpha_equivalent() {
    let module = module(605);
    let source_a = r#"
data Expr<T> {
  Wrap<U>(_ value: U) -> Expr<List<U>> where U <: Object
}
class Evaluator {
  eval<T>(_ value: Expr<T>) -> Object {
    match value { Expr::Wrap(x) => x }
  }
}
"#;
    let source_b = r#"
data Expr<T> {
  Wrap<U>(_ value: U) -> Expr<List<U>> where U <: Object
}
class Evaluator {
  keep() -> Int { 1 }
  eval<T>(_ value: Expr<T>) -> Object {
    match value { Expr::Wrap(x) => x }
  }
}
"#;

    let mut incremental = SemanticWorkspaceSession::new();
    let first = incremental
        .update(single_module_input(module.clone(), source_a, 1))
        .expect("semantic test update should succeed");
    let evaluator = callable_id(&first.snapshot, &module, "Evaluator", "eval", DispatchSide::Instance);
    let _ = incremental
        .update(single_module_input(module.clone(), source_b, 2))
        .expect("semantic test update should succeed");
    let incremental_match = first_match(incremental.last_snapshot().expect("incremental snapshot"), &evaluator);
    let PatternResolution::Variant(incremental_pattern) = &incremental_match.arms[0].pattern else {
        panic!("expected variant pattern in incremental analysis");
    };
    let incremental_case = incremental_pattern.candidates[0].case_instantiation.as_ref().expect("incremental case opening");

    let mut cold = SemanticWorkspaceSession::new();
    let cold_update = cold
        .update(single_module_input(module.clone(), source_b, 1))
        .expect("semantic test update should succeed");
    let cold_evaluator = callable_id(&cold_update.snapshot, &module, "Evaluator", "eval", DispatchSide::Instance);
    let cold_match = first_match(&cold_update.snapshot, &cold_evaluator);
    let PatternResolution::Variant(cold_pattern) = &cold_match.arms[0].pattern else {
        panic!("expected variant pattern in cold analysis");
    };
    let cold_case = cold_pattern.candidates[0].case_instantiation.as_ref().expect("cold case opening");

    assert!(incremental_case.result_type.alpha_equivalent(&cold_case.result_type));
    assert_eq!(incremental_case.payload_types.len(), cold_case.payload_types.len());
    for (incremental_payload, cold_payload) in incremental_case.payload_types.iter().zip(cold_case.payload_types.iter()) {
        assert!(incremental_payload.alpha_equivalent(cold_payload));
    }
}

#[test]
fn conformance_witness_associated_equality_roundtrips_through_query_image_without_contract_drift() {
    let module = ModuleId::universe_root();
    let source = r#"
trait Iterate {
  type Item
}

trait Collect {
  type Item
  Self.collect<I>(_ source: I) -> Self where I |= Iterate<Item = Self::Item>
}

class Map<K, V> {
  init Self() {}
}

impl<K, V> Collect for Map<K, V> {
  type Item = (key: K, value: V)
  Self.collect<I>(_ source: I) -> Map<K, V> where I |= Iterate<Item = Self::Item> {
    Map<K, V>()
  }
}
"#;
    let mut session = SemanticWorkspaceSession::new();
    let first = session
        .update(single_module_input(module.clone(), source, 1))
        .expect("initial semantic update should succeed");
    assert!(!first.snapshot.has_errors(), "diagnostics: {:?}", first.snapshot.diagnostics);

    let collect_selector =
        telos_common::selector::Selector::method("collect", [telos_common::selector::SelectorSlot::Positional]).expect("collect(_) selector");
    let (_collect_callable, collect_sig) = first
        .snapshot
        .callable_signatures
        .iter()
        .find(|(cid, _)| cid.conformance_owner().is_some() && cid.selector == collect_selector && cid.side == DispatchSide::Class)
        .expect("Collect::collect(_) witness signature");

    // Verify exported GenericSignature round-trip preserves exact equality (including
    // Equivalent orientation and constraint_shapes), which publish_rebuilt_conformance_signature
    // relies on when reusing an artifact-loaded CallableDefinition on incremental resume.
    let generics = collect_sig.generics.as_ref().expect("Collect::collect(_) generic signature");
    let projects = telos_modules::ProjectUniverse::new();
    let limits = telos_compiler_artifact::ValidationLimits::default();
    let mut export_ctx = telos_semantic::types::store::artifact::TypeExportContext::new(
        &first.snapshot.store,
        telos_semantic::metadata::stable_identity::StableIdentityContext::new(&projects),
    );
    let lineage = export_ctx.expected_lineage();
    let owner = telos_compiler_artifact::semantic::type_store::StableOwnerRef::Declaration(
        telos_semantic::metadata::stable_identity::to_stable_declaration_with_context(
            &DeclarationId::new(module.clone(), "Map".into()),
            export_ctx.identity_context(),
        ),
    );
    let mut subkey = 0u32;
    for &param in generics.parameters.iter() {
        subkey += 1;
        export_ctx
            .register_parameter_root(
                lineage,
                telos_compiler_artifact::semantic::type_store::CanonicalTypeRootKey {
                    family_tag: telos_compiler_artifact::semantic::type_store::CanonicalRootFamilyTag::DeclarationShell,
                    owner: owner.clone(),
                    product_subkey: subkey,
                },
                param,
            )
            .expect("register parameter root");
    }
    let mut register_ty = |ctx: &mut telos_semantic::types::store::artifact::TypeExportContext<'_>, ty| {
        subkey += 1;
        ctx.register_type_root(
            lineage,
            telos_compiler_artifact::semantic::type_store::CanonicalTypeRootKey {
                family_tag: telos_compiler_artifact::semantic::type_store::CanonicalRootFamilyTag::DeclarationShell,
                owner: owner.clone(),
                product_subkey: subkey,
            },
            ty,
        )
        .expect("register type root");
    };
    for constraint in &generics.constraints {
        match constraint {
            telos_semantic::types::parameter::GenericConstraint::Conforms { subject, trait_ref } => {
                if let telos_semantic::types::TypeTerm::Canonical(ty) = subject {
                    register_ty(&mut export_ctx, *ty);
                }
                for &arg in trait_ref.arguments.iter() {
                    register_ty(&mut export_ctx, arg);
                }
            }
            telos_semantic::types::parameter::GenericConstraint::Equivalent { left, right } => {
                if let telos_semantic::types::TypeTerm::Canonical(ty) = left {
                    register_ty(&mut export_ctx, *ty);
                }
                if let telos_semantic::types::TypeTerm::Canonical(ty) = right {
                    register_ty(&mut export_ctx, *ty);
                }
            }
            telos_semantic::types::parameter::GenericConstraint::Subtype { lower, upper } => {
                if let telos_semantic::types::TypeTerm::Canonical(ty) = lower {
                    register_ty(&mut export_ctx, *ty);
                }
                if let telos_semantic::types::TypeTerm::Canonical(ty) = upper {
                    register_ty(&mut export_ctx, *ty);
                }
            }
        }
    }
    export_ctx
        .close_graph(&first.snapshot.store, &limits)
        .expect("type graph closure should succeed");
    let exported = telos_semantic::artifact::export::export_generic_signature(generics, &export_ctx).expect("generic signature export should succeed");
    assert_eq!(
        exported.constraint_shapes.as_slice(),
        &*generics.constraint_shapes,
        "live normalized constraint_shapes must match exported canonical constraint_shapes"
    );
    let graph = export_ctx
        .project_graph(&first.snapshot.store, &limits)
        .expect("type graph projection should succeed");
    let (import_store, relocation) = telos_semantic::types::store::TypeStore::import_type_graph(&graph, &limits).expect("type graph import should succeed");
    let imported =
        telos_semantic::artifact::import::import_generic_signature(&exported, &relocation, &import_store).expect("generic signature import should succeed");
    assert_eq!(
        imported.constraint_shapes, generics.constraint_shapes,
        "imported constraint_shapes must match live normalized conformance witness constraint_shapes"
    );
    assert_eq!(
        imported.constraints.len(),
        generics.constraints.len(),
        "imported constraint count must match live normalized conformance witness"
    );
    for (imp, live) in imported.constraints.iter().zip(generics.constraints.iter()) {
        assert_eq!(
            std::mem::discriminant(imp),
            std::mem::discriminant(live),
            "imported constraint variant order must match live normalized conformance witness"
        );
    }

    // Also verify incremental revision update on the same module succeeds cleanly.
    let edited = format!("{source}\n// incremental edit\n");
    let second = session
        .update(single_module_input(module, &edited, 2))
        .expect("incremental semantic update should succeed");
    assert!(!second.snapshot.has_errors(), "diagnostics: {:?}", second.snapshot.diagnostics);
}
