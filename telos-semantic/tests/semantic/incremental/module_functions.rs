//! Workspace-level incremental tests for module functions, internal behavior
//! routes (`ModuleBehaviorRoute` / `ModuleBehaviorCatalog`), and exact public
//! routes (`PublicExport`).

use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;
use telos_ast::ast::{Program, Statement, selector_for_function};
use telos_common::selector::{Selector, SelectorSlot};
use telos_modules::identity::{ModuleComponent, ModuleId, ModulePath, ResolvedProjectId};
use telos_modules::interface::InterfaceBuilder;
use telos_modules::linker::ModuleLinker;
use telos_modules::project::ProjectUniverse;
use telos_modules::source::ModuleKind;
use telos_semantic::db::QueryKey;
use telos_semantic::identity::{CallableId, DeclarationId, DispatchSide, module_behavior_declaration};
use telos_semantic::session::SemanticWorkspaceSession;
use telos_semantic::snapshot::SemanticSnapshot;
use telos_semantic::source::ParsedModuleUnit;
use telos_semantic::workspace::SemanticWorkspaceInput;

fn module_id(name: &str) -> ModuleId {
    let project = ResolvedProjectId::from_raw(914);
    let components: Vec<ModuleComponent> = name
        .split('.')
        .map(|part| ModuleComponent::from_identifier(part).expect("valid module component"))
        .collect();
    ModuleId::resolved(project, ModulePath::from_components(components))
}

fn fn_callable(module: &ModuleId, selector: Selector) -> CallableId {
    CallableId::new(module_behavior_declaration(module.clone()), selector, DispatchSide::Instance)
}

fn method_selector(name: &str) -> Selector {
    Selector::method(name, [SelectorSlot::Positional]).expect("valid one-argument Method selector")
}

fn function_callable(module: &ModuleId, name: &str) -> CallableId {
    fn_callable(module, method_selector(name))
}

fn body_key(callable: &CallableId) -> QueryKey {
    QueryKey::CallableBody(callable.clone())
}

fn module_main_callable(module: &ModuleId) -> CallableId {
    CallableId::new(
        DeclarationId::new(module.clone(), "<main>".into()),
        Selector::getter("<main>").expect("module initializer selector"),
        DispatchSide::Instance,
    )
}

fn assert_has_dependency(session: &SemanticWorkspaceSession, callable: &CallableId, dependency: &QueryKey) {
    let body = body_key(callable);
    let dependencies = session.db().index().dependencies_of(&body).expect("callable body dependencies");
    assert!(
        dependencies.iter().any(|edge| &edge.dependency == dependency),
        "{body:?} must depend on {dependency:?}, got {dependencies:?}"
    );
}

fn assert_lacks_dependency(session: &SemanticWorkspaceSession, callable: &CallableId, dependency: &QueryKey) {
    let body = body_key(callable);
    let dependencies = session.db().index().dependencies_of(&body).expect("callable body dependencies");
    assert!(
        dependencies.iter().all(|edge| &edge.dependency != dependency),
        "{body:?} must not depend on {dependency:?}, got {dependencies:?}"
    );
}

fn assert_query_current(session: &SemanticWorkspaceSession, key: &QueryKey) {
    assert_eq!(
        session.db().query_state(key).and_then(|state| state.validated_revision()),
        Some(session.db().revision()),
        "{key:?} must be validated in the current semantic revision"
    );
}

fn assert_query_recomputed(session: &SemanticWorkspaceSession, key: &QueryKey) {
    assert!(
        session.db().revision_recomputed_keys().any(|recomputed| recomputed == key),
        "{key:?} must be recomputed in the current semantic revision"
    );
}

fn assert_query_not_recomputed(session: &SemanticWorkspaceSession, key: &QueryKey) {
    assert!(
        !session.db().revision_recomputed_keys().any(|recomputed| recomputed == key),
        "{key:?} must be reused in the current semantic revision"
    );
}

fn assert_missing_module_route(snapshot: &SemanticSnapshot, module: &ModuleId, selector: &Selector) {
    let encoded_selector = selector.encode();
    assert!(
        snapshot.diagnostics.get(module).is_some_and(|diagnostics| {
            diagnostics.iter().any(|diagnostic| {
                diagnostic.code == telos_semantic::diagnostic::DiagnosticCode::ModuleExportMissing && diagnostic.message.contains(&encoded_selector)
            })
        }),
        "module {module} must report the missing exact route {encoded_selector:?}"
    );
}

fn callable_analysis(snapshot: &SemanticSnapshot, callable: &CallableId) -> Arc<telos_semantic::checker::CallableAnalysis> {
    snapshot.callable_analyses.get(callable).cloned().expect("callable analysis")
}

fn format_knowledge(snapshot: &SemanticSnapshot, knowledge: &telos_semantic::types::evidence::TypeKnowledge) -> String {
    let ty = knowledge.ty().map(|id| snapshot.store.format_type(id));
    format!("{:?}:{ty:?}", knowledge.status())
}

#[allow(clippy::type_complexity)]
fn project_signature(
    snapshot: &SemanticSnapshot,
    signature: &telos_semantic::signature::CallableSemanticSignature,
) -> (
    CallableId,
    telos_semantic::identity::DeclarationId,
    telos_semantic::identity::DispatchSide,
    telos_common::selector::Selector,
    Vec<(String, String)>,
    String,
    telos_semantic::signature::ReturnContractValidation,
    Option<String>,
    Option<telos_semantic::identity::SemanticSourceSpan>,
    bool,
    bool,
) {
    let params = signature
        .parameters
        .iter()
        .map(|param| (param.local_name.to_string(), format_knowledge(snapshot, &param.declared_type.to_knowledge())))
        .collect();
    (
        signature.callable.clone(),
        signature.owner.clone(),
        signature.side,
        signature.selector.clone(),
        params,
        format_knowledge(snapshot, &signature.published_return_knowledge()),
        signature.return_validation,
        signature.inferred_return.as_ref().map(|k| format_knowledge(snapshot, k)),
        signature.source.clone(),
        signature.is_final,
        signature.is_intrinsic,
    )
}

fn relative_span(range: telos_common::range::SourceRange, base: usize) -> (usize, usize) {
    (range.start.saturating_sub(base), range.end.saturating_sub(base))
}

#[allow(clippy::type_complexity)]
fn project_analysis(
    snapshot: &SemanticSnapshot,
    analysis: &telos_semantic::checker::CallableAnalysis,
) -> (
    CallableId,
    usize,
    Option<telos_semantic::identity::SourceOwner>,
    Vec<((usize, usize), String, Option<CallableId>, telos_semantic::checker::AnalysisStatus)>,
    Vec<((usize, usize), String, String)>,
    Vec<(usize, usize)>,
) {
    let base = analysis.body_range.start;
    let body_len = analysis.body_range.end.saturating_sub(base);
    let mut expressions: Vec<_> = analysis
        .expressions
        .iter()
        .map(|(_, expr)| {
            (
                relative_span(expr.range, base),
                format_knowledge(snapshot, &expr.knowledge),
                expr.callable.clone(),
                expr.status.clone(),
            )
        })
        .collect();
    expressions.sort_by_key(|(span, ..)| *span);
    let mut bindings: Vec<_> = analysis
        .bindings
        .iter()
        .map(|(_, binding)| {
            (
                relative_span(binding.range, base),
                binding.name.clone(),
                format_knowledge(snapshot, &binding.current),
            )
        })
        .collect();
    bindings.sort_by_key(|(span, name, _)| (*span, name.clone()));
    let unreachable: Vec<_> = analysis.unreachable_statements.iter().map(|&range| relative_span(range, base)).collect();
    (
        analysis.callable.clone(),
        body_len,
        analysis.body_source_owner.clone(),
        expressions,
        bindings,
        unreachable,
    )
}

fn assert_matches_cold(incremental: &SemanticSnapshot, final_input: SemanticWorkspaceInput) {
    let mut cold_session = SemanticWorkspaceSession::new();
    let cold = cold_session.update(final_input).expect("cold semantic update");
    assert_eq!(
        incremental.diagnostics, cold.snapshot.diagnostics,
        "incremental and cold diagnostics/provenance agree"
    );

    let incremental_routes = incremental
        .module_function_tables
        .iter()
        .map(|(module, surface)| (module.clone(), surface.as_ref().clone()))
        .collect::<BTreeMap<_, _>>();
    let cold_routes = cold
        .snapshot
        .module_function_tables
        .iter()
        .map(|(module, surface)| (module.clone(), surface.as_ref().clone()))
        .collect::<BTreeMap<_, _>>();
    assert_eq!(incremental_routes, cold_routes, "incremental and cold exact internal routes agree");

    let incremental_signatures = incremental
        .callable_signatures
        .iter()
        .map(|(callable, signature)| (callable.clone(), project_signature(incremental, signature)))
        .collect::<BTreeMap<_, _>>();
    let cold_signatures = cold
        .snapshot
        .callable_signatures
        .iter()
        .map(|(callable, signature)| (callable.clone(), project_signature(&cold.snapshot, signature)))
        .collect::<BTreeMap<_, _>>();
    assert_eq!(
        incremental_signatures.keys().collect::<Vec<_>>(),
        cold_signatures.keys().collect::<Vec<_>>(),
        "incremental and cold callable signature key sets agree"
    );
    for (callable, incremental_signature) in &incremental_signatures {
        let cold_signature = cold_signatures.get(callable).expect("cold signature for incremental callable");
        assert_eq!(
            incremental_signature, cold_signature,
            "incremental and cold callable signature differ for {callable:?}"
        );
    }

    let incremental_analyses = incremental
        .callable_analyses
        .iter()
        .map(|(callable, analysis)| (callable.clone(), project_analysis(incremental, analysis)))
        .collect::<BTreeMap<_, _>>();
    let cold_analyses = cold
        .snapshot
        .callable_analyses
        .iter()
        .map(|(callable, analysis)| (callable.clone(), project_analysis(&cold.snapshot, analysis)))
        .collect::<BTreeMap<_, _>>();
    assert_eq!(
        incremental_analyses.keys().collect::<Vec<_>>(),
        cold_analyses.keys().collect::<Vec<_>>(),
        "incremental and cold callable-analysis key sets agree"
    );
    for (callable, incremental_analysis) in &incremental_analyses {
        let cold_analysis = cold_analyses.get(callable).expect("cold analysis for incremental callable");
        assert_eq!(
            incremental_analysis, cold_analysis,
            "incremental and cold callable analysis differ for {callable:?}"
        );
    }
}

/// Builds a real linked multi-module `SemanticWorkspaceInput` using
/// `InterfaceBuilder::build` and `ModuleLinker`.
///
/// When a module intentionally contains an internal duplicate-selector
/// collision (`fn parse(_) ... fn parse(_) ...`), `InterfaceBuilder::build`
/// rejects the duplicate selector. For that case we build the unlinked
/// interface from a filtered AST copy with the colliding functions stripped so
/// the module remains linked in the workspace while `ParsedModuleUnit`
/// retains the full source program for semantic collision analysis.
fn linked_workspace_input(modules: Vec<(&str, &str)>, generation: u64) -> SemanticWorkspaceInput {
    assert!(!modules.is_empty(), "workspace requires at least one module");
    let module_ids: BTreeMap<String, ModuleId> = modules.iter().map(|(name, _)| ((*name).to_owned(), module_id(name))).collect();

    let mut sources = BTreeMap::new();
    let mut interfaces = BTreeMap::new();

    for (name, source) in &modules {
        let id = module_ids.get(*name).expect("module id").clone();
        let parsed = telos_ast::parse(source, 0);
        assert!(parsed.errors.is_empty(), "parse errors in `{name}`: {:#?}", parsed.errors);
        let program = Arc::new(parsed.program);
        let interface = match InterfaceBuilder::build(id.clone(), ModuleKind::Module, &program) {
            Ok(iface) => iface,
            Err(_) => {
                let contributions = telos_modules::module_source_contributions(&program);
                let mut colliding: BTreeSet<Selector> = contributions.collisions.iter().map(|collision| collision.selector.clone()).collect();
                let mut seen = BTreeSet::new();
                for stmt in &program.statements {
                    if let Statement::Function(func) = stmt {
                        if let Some(sel) = selector_for_function(func) {
                            if !seen.insert(sel.clone()) {
                                colliding.insert(sel);
                            }
                        }
                    }
                }
                let mut filtered: Program = (*program).clone();
                filtered.statements.retain(|stmt| match stmt {
                    Statement::Function(func) => selector_for_function(func).is_none_or(|sel| !colliding.contains(&sel)),
                    _ => true,
                });
                InterfaceBuilder::build(id.clone(), ModuleKind::Module, &filtered).expect("filtered interface builds")
            }
        };
        interfaces.insert(id.clone(), interface);
        sources.insert(
            id.clone(),
            Arc::new(ParsedModuleUnit::new(id, ModuleKind::Module, None, Arc::from(*source), program)),
        );
    }

    let mut resolved = BTreeMap::new();
    for importer_id in module_ids.values() {
        for (target_name, target_id) in &module_ids {
            resolved.insert((importer_id.clone(), target_name.clone()), target_id.clone());
            resolved.insert((importer_id.clone(), format!(".{target_name}")), target_id.clone());
        }
    }

    let arc_interfaces: BTreeMap<_, _> = interfaces.iter().map(|(k, v)| (k.clone(), Arc::new(v.clone()))).collect();
    let entry = module_ids.get(modules[0].0).expect("entry module exists").clone();
    let linked = Arc::new(
        ModuleLinker::new(Arc::new(ProjectUniverse::new()), interfaces)
            .link_component_interfaces_tolerant(entry, &resolved)
            .program,
    );

    SemanticWorkspaceInput::new(linked, sources, generation).with_interfaces(arc_interfaces)
}

#[test]
fn f1_external_missing_route_records_exact_public_export_and_transition_missing_to_present() {
    let provider = module_id("provider");
    let ext_missing = module_id("ext_missing");
    let ext_other_missing = module_id("ext_other_missing");

    let missing_sel = Selector::method("missing", [SelectorSlot::Positional]).unwrap();
    let other_missing_sel = Selector::method("other_missing", [SelectorSlot::Positional]).unwrap();
    let run_sel = Selector::method("run", []).unwrap();
    let internal_missing = fn_callable(&provider, Selector::method("internal_missing", [SelectorSlot::Positional]).unwrap());

    let ext_missing_run = fn_callable(&ext_missing, run_sel.clone());
    let ext_other_missing_run = fn_callable(&ext_other_missing, run_sel);

    let mut session = SemanticWorkspaceSession::new();

    // Revision 1: neither `missing(_)` nor `other_missing(_)` is exported by `provider`.
    let rev1 = session
        .update(linked_workspace_input(
            vec![
                (
                    "provider",
                    r#"
export fn helper(_ x: Int) -> Int { x }
fn internal_missing(_ x: Int) -> Int { missing(x) }
"#,
                ),
                (
                    "ext_missing",
                    r#"
import .provider
fn run() -> Int { provider.missing(1) }
provider.missing(2)
"#,
                ),
                (
                    "ext_other_missing",
                    r#"
import .provider
fn run() -> Int { provider.other_missing(1) }
provider.other_missing(2)
"#,
                ),
            ],
            1,
        ))
        .expect("rev1 update should succeed");
    assert!(rev1.snapshot.has_errors(), "rev1 must fail on missing exports");
    assert_missing_module_route(&rev1.snapshot, &ext_missing, &missing_sel);
    assert_missing_module_route(&rev1.snapshot, &ext_other_missing, &other_missing_sel);

    let missing_deps = session
        .db()
        .index()
        .dependencies_of(&QueryKey::CallableBody(ext_missing_run.clone()))
        .expect("ext_missing dependencies");
    assert!(
        missing_deps
            .iter()
            .any(|edge| { edge.dependency == QueryKey::PublicExport(provider.clone(), missing_sel.encode()) }),
        "external missing route lookup must record exact PublicExport dependency, got: {missing_deps:?}"
    );
    assert!(
        !missing_deps.iter().any(|edge| edge.dependency == QueryKey::LinkedInterface(provider.clone())),
        "external missing route lookup must NOT record broad LinkedInterface dependency, got: {missing_deps:?}"
    );
    assert_has_dependency(
        &session,
        &internal_missing,
        &QueryKey::ModuleBehaviorRoute(provider.clone(), missing_sel.clone()),
    );
    assert_lacks_dependency(&session, &internal_missing, &QueryKey::LinkedInterface(provider.clone()));
    assert_lacks_dependency(&session, &internal_missing, &QueryKey::PublicExport(provider.clone(), missing_sel.encode()));
    let internal_missing_v1 = callable_analysis(&rev1.snapshot, &internal_missing);
    let missing_main = module_main_callable(&ext_missing);
    let other_missing_main = module_main_callable(&ext_other_missing);
    let missing_main_v1 = callable_analysis(&rev1.snapshot, &missing_main);
    let other_missing_main_v1 = callable_analysis(&rev1.snapshot, &other_missing_main);
    assert!(missing_main_v1.semantic_dependencies.iter().any(|dependency| {
        matches!(
            dependency,
            telos_semantic::checker::analysis::SemanticDependency::PublicExport(module, selector)
                if module == &provider && selector == &missing_sel.encode()
        )
    }));
    assert!(
        missing_main_v1
            .semantic_dependencies
            .iter()
            .all(|dependency| { !matches!(dependency, telos_semantic::checker::analysis::SemanticDependency::LinkedInterface(module) if module == &provider) })
    );
    assert!(other_missing_main_v1.semantic_dependencies.iter().any(|dependency| {
        matches!(
            dependency,
            telos_semantic::checker::analysis::SemanticDependency::PublicExport(module, selector)
                if module == &provider && selector == &other_missing_sel.encode()
        )
    }));

    let other_missing_v1 = rev1
        .snapshot
        .callable_analyses
        .get(&ext_other_missing_run)
        .cloned()
        .expect("ext_other_missing analysis v1");

    // Revision 2: `provider` adds `export fn missing(_ x: Int) -> Int`.
    // `ext_missing` must recompute and become clean; `ext_other_missing` must NOT recompute!
    let rev2 = session
        .update(linked_workspace_input(
            vec![
                (
                    "provider",
                    r#"
export fn helper(_ x: Int) -> Int { x }
export fn missing(_ x: Int) -> Int { x + 1 }
fn internal_missing(_ x: Int) -> Int { missing(x) }
"#,
                ),
                (
                    "ext_missing",
                    r#"
import .provider
fn run() -> Int { provider.missing(1) }
provider.missing(2)
"#,
                ),
                (
                    "ext_other_missing",
                    r#"
import .provider
fn run() -> Int { provider.other_missing(1) }
provider.other_missing(2)
"#,
                ),
            ],
            2,
        ))
        .expect("rev2 update should succeed");
    assert!(
        rev2.recomputed.contains(&body_key(&ext_missing_run)),
        "adding the exact public route must recheck its external caller"
    );

    let ext_missing_diags = rev2.snapshot.diagnostics.get(&ext_missing).map(|d| d.as_ref()).unwrap_or(&[]);
    assert!(
        ext_missing_diags.is_empty(),
        "ext_missing should be clean after missing(_) is exported, got: {ext_missing_diags:?}"
    );
    assert!(
        rev2.recomputed.contains(&body_key(&internal_missing)),
        "the exact internal absent route must invalidate its consumer"
    );
    assert!(!Arc::ptr_eq(
        &internal_missing_v1,
        rev2.snapshot.callable_analyses.get(&internal_missing).expect("internal missing caller v2"),
    ));
    let internal_route_key = QueryKey::ModuleBehaviorRoute(provider.clone(), missing_sel.clone());
    assert!(matches!(
        session
            .db()
            .product(&internal_route_key)
            .and_then(|product| product.as_module_behavior_route())
            .map(|product| &product.fact),
        Some(telos_semantic::db::product::ModuleBehaviorRouteFact::Present(_))
    ));

    let other_missing_v2 = rev2
        .snapshot
        .callable_analyses
        .get(&ext_other_missing_run)
        .cloned()
        .expect("ext_other_missing analysis v2");
    assert!(
        Arc::ptr_eq(&other_missing_v1, &other_missing_v2),
        "ext_other_missing must be reused (not recomputed) when an unrelated export `missing(_)` is added"
    );
    let missing_main_v2 = callable_analysis(&rev2.snapshot, &missing_main);
    let other_missing_main_v2 = callable_analysis(&rev2.snapshot, &other_missing_main);
    assert!(
        !Arc::ptr_eq(&missing_main_v1, &missing_main_v2),
        "the synthetic module initializer must be rechecked when its exact absent export becomes present"
    );
    assert!(
        Arc::ptr_eq(&other_missing_main_v1, &other_missing_main_v2),
        "the initializer with an unrelated absent route must remain reusable"
    );
    assert_matches_cold(
        &rev2.snapshot,
        linked_workspace_input(
            vec![
                (
                    "provider",
                    r#"
export fn helper(_ x: Int) -> Int { x }
export fn missing(_ x: Int) -> Int { x + 1 }
fn internal_missing(_ x: Int) -> Int { missing(x) }
"#,
                ),
                (
                    "ext_missing",
                    r#"
import .provider
fn run() -> Int { provider.missing(1) }
provider.missing(2)
"#,
                ),
                (
                    "ext_other_missing",
                    r#"
import .provider
fn run() -> Int { provider.other_missing(1) }
provider.other_missing(2)
"#,
                ),
            ],
            2,
        ),
    );
}

#[test]
fn module_function_body_validation_preserves_declared_contract() {
    use telos_semantic::diagnostic::DiagnosticCode;
    use telos_semantic::signature::ReturnContractValidation;
    use telos_semantic::types::evidence::EvidenceStatus;

    let provider = module_id("validation_provider");
    let callable = function_callable(&provider, "parse");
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
        let source = format!("export fn parse(_ value: Int) -> Int {{ {body} }}\n");
        let update = session
            .update(linked_workspace_input(vec![("validation_provider", &source)], index as u64 + 1))
            .expect("module function validation update");
        let analysis = callable_analysis(&update.snapshot, &callable);
        let signature = update.snapshot.callable_signatures.get(&callable).expect("module signature");
        let published = session
            .db()
            .product(&signature_key)
            .and_then(|product| product.as_callable_signature())
            .expect("DB signature");
        assert_eq!(analysis.return_validation, expected);
        assert_eq!(signature.return_validation, expected);
        assert_eq!(published.return_validation, expected);
        assert_eq!(signature.published_return_knowledge().ty(), signature.declared_return.canonical_type());
        assert!(signature.declared_return.canonical_type().is_some());
        assert!(signature.inferred_return.is_none());
        assert!(session.db().is_current(&signature_key));
        let fingerprint = session.db().ready_product_fingerprint(&contract_key).expect("module declaration contract");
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
fn f2_body_and_signature_edits_use_callable_products_and_preserve_exact_routes() {
    let provider = module_id("lane_provider");
    let client = module_id("lane_client");
    let other = module_id("lane_other");
    let parse = function_callable(&provider, "parse");
    let internal = function_callable(&provider, "internal");
    let read = function_callable(&client, "read");
    let stable = function_callable(&other, "read_stable");
    let parse_route = QueryKey::PublicExport(provider.clone(), method_selector("parse").encode());
    let parse_signature = QueryKey::CallableSignature(parse.clone());
    let mut session = SemanticWorkspaceSession::new();

    let v1 = linked_workspace_input(
        vec![
            (
                "lane_provider",
                "export fn parse(_ value: Int) -> Int { value }\nexport fn stable(_ value: Int) -> Int { value }\nfn internal(_ value: Int) -> Int { parse(value) }\n",
            ),
            (
                "lane_client",
                "import .lane_provider as api\nfn read(_ value: Int) -> Int { api.parse(value) }\n",
            ),
            (
                "lane_other",
                "import .lane_provider as api\nfn read_stable(_ value: Int) -> Int { api.stable(value) }\n",
            ),
        ],
        1,
    );
    let rev1 = session.update(v1).expect("revision 1 semantic update");
    assert!(!rev1.snapshot.has_errors(), "revision 1 diagnostics: {:?}", rev1.snapshot.diagnostics);
    assert_has_dependency(&session, &internal, &QueryKey::ModuleBehaviorRoute(provider.clone(), method_selector("parse")));
    assert_lacks_dependency(
        &session,
        &internal,
        &QueryKey::PublicExport(provider.clone(), method_selector("parse").encode()),
    );
    assert_has_dependency(&session, &read, &parse_route);
    assert_has_dependency(&session, &read, &parse_signature);
    assert_lacks_dependency(&session, &read, &QueryKey::LinkedInterface(provider.clone()));
    let read_v1 = callable_analysis(&rev1.snapshot, &read);
    let stable_v1 = callable_analysis(&rev1.snapshot, &stable);
    let internal_v1 = callable_analysis(&rev1.snapshot, &internal);
    let public_route_fingerprint_v1 = session.db().ready_product_fingerprint(&parse_route).expect("parse public route product");
    let public_route_revision_v1 = session
        .db()
        .query_state(&parse_route)
        .and_then(|state| state.revision())
        .expect("parse public route computation revision");
    let public_route_validated_revision_v1 = session
        .db()
        .query_state(&parse_route)
        .and_then(|state| state.validated_revision())
        .expect("parse public route validation revision");

    let v2 = linked_workspace_input(
        vec![
            (
                "lane_provider",
                "export fn parse(_ value: Int) -> Int { value + 1 }\nexport fn stable(_ value: Int) -> Int { value }\nfn internal(_ value: Int) -> Int { parse(value) }\n",
            ),
            (
                "lane_client",
                "import .lane_provider as api\nfn read(_ value: Int) -> Int { api.parse(value) }\n",
            ),
            (
                "lane_other",
                "import .lane_provider as api\nfn read_stable(_ value: Int) -> Int { api.stable(value) }\n",
            ),
        ],
        2,
    );
    let rev2 = session.update(v2).expect("revision 2 semantic update");
    let parse_body = body_key(&parse);
    assert!(
        rev2.recomputed.contains(&parse_body),
        "body-only edit must recompute the changed module function body"
    );
    assert!(
        !session.db().revision_recomputed_keys().any(|key| key == &parse_signature),
        "body-only edit must not recompute the module function signature"
    );
    assert!(
        !rev2.recomputed.contains(&body_key(&read)),
        "unchanged exact external consumer must remain reusable"
    );
    assert!(
        !rev2.recomputed.contains(&body_key(&internal)),
        "unchanged exact internal consumer must remain reusable"
    );
    assert!(
        !rev2.recomputed.contains(&body_key(&stable)),
        "unrelated selector consumer must remain reusable"
    );
    assert!(
        !session.db().revision_recomputed_keys().any(|key| key == &parse_route),
        "body-only edit must not recompute the unchanged public route product"
    );
    assert!(Arc::ptr_eq(
        &read_v1,
        rev2.snapshot.callable_analyses.get(&read).expect("read body after body edit")
    ));
    super::support::assert_relocated_body(
        &internal_v1,
        rev2.snapshot.callable_analyses.get(&internal).expect("internal body after body edit"),
        &rev1.snapshot,
        &rev2.snapshot,
    );
    assert!(Arc::ptr_eq(
        &stable_v1,
        rev2.snapshot.callable_analyses.get(&stable).expect("stable body after body edit")
    ));
    assert_eq!(
        public_route_fingerprint_v1,
        session
            .db()
            .ready_product_fingerprint(&parse_route)
            .expect("parse public route after body edit"),
        "body edits preserve the public route's exact target fingerprint"
    );
    let public_route_state_after_body_edit = session.db().query_state(&parse_route).expect("parse public route state after body edit");
    assert_eq!(public_route_state_after_body_edit.revision(), Some(public_route_revision_v1));
    assert_ne!(
        public_route_state_after_body_edit.validated_revision(),
        Some(public_route_validated_revision_v1)
    );
    let parse_v2 = callable_analysis(&rev2.snapshot, &parse);
    assert!(!Arc::ptr_eq(&callable_analysis(&rev1.snapshot, &parse), &parse_v2));

    let v3 = linked_workspace_input(
        vec![
            (
                "lane_provider",
                "export fn parse(_ value: String) -> String { value }\nexport fn stable(_ value: Int) -> Int { value }\nfn internal(_ value: Int) -> Int { parse(value) }\n",
            ),
            (
                "lane_client",
                "import .lane_provider as api\nfn read(_ value: Int) -> Int { api.parse(value) }\n",
            ),
            (
                "lane_other",
                "import .lane_provider as api\nfn read_stable(_ value: Int) -> Int { api.stable(value) }\n",
            ),
        ],
        3,
    );
    let final_input = v3.clone();
    let rev3 = session.update(v3).expect("revision 3 semantic update");
    assert!(
        session.db().revision_recomputed_keys().any(|key| key == &parse_signature),
        "signature edit must recompute the exact callable signature"
    );
    assert!(
        rev3.recomputed.contains(&body_key(&read)),
        "signature edit must recompute the exact external caller"
    );
    assert!(
        rev3.recomputed.contains(&body_key(&internal)),
        "signature edit must recompute the exact internal caller"
    );
    assert!(
        !rev3.recomputed.contains(&body_key(&stable)),
        "signature edit must preserve unrelated callable body"
    );
    assert!(!Arc::ptr_eq(
        &read_v1,
        rev3.snapshot.callable_analyses.get(&read).expect("read body after signature edit")
    ));
    assert!(Arc::ptr_eq(
        &stable_v1,
        rev3.snapshot.callable_analyses.get(&stable).expect("stable body after signature edit")
    ));
    assert_has_dependency(&session, &read, &parse_signature);
    assert!(rev3.snapshot.has_errors(), "passing Int to the updated String route must be diagnosed");
    assert_matches_cold(&rev3.snapshot, final_input);
}

#[test]
fn f3_public_export_deltas_are_selector_exact_and_keep_internal_routes() {
    let provider = module_id("export_provider");
    let client = module_id("export_client");
    let other = module_id("export_other");
    let internal = function_callable(&provider, "internal");
    let read = function_callable(&client, "read");
    let stable = function_callable(&other, "read_stable");
    let decode_selector = method_selector("decode");
    let decode_export = QueryKey::PublicExport(provider.clone(), decode_selector.encode());
    let mut session = SemanticWorkspaceSession::new();

    let v1 = linked_workspace_input(
        vec![
            (
                "export_provider",
                "export fn decode(_ value: Int) -> Int { value }\nexport fn stable(_ value: Int) -> Int { value }\nfn internal(_ value: Int) -> Int { decode(value) }\n",
            ),
            (
                "export_client",
                "import .export_provider as api\nfn read(_ value: Int) -> Int { api.decode(value) }\n",
            ),
            (
                "export_other",
                "import .export_provider as api\nfn read_stable(_ value: Int) -> Int { api.stable(value) }\n",
            ),
        ],
        1,
    );
    let rev1 = session.update(v1).expect("revision 1 semantic update");
    assert!(!rev1.snapshot.has_errors(), "revision 1 diagnostics: {:?}", rev1.snapshot.diagnostics);
    let internal_v1 = callable_analysis(&rev1.snapshot, &internal);
    let stable_v1 = callable_analysis(&rev1.snapshot, &stable);
    assert_has_dependency(&session, &internal, &QueryKey::ModuleBehaviorRoute(provider.clone(), decode_selector.clone()));
    assert_lacks_dependency(&session, &internal, &decode_export);
    assert_has_dependency(&session, &read, &decode_export);

    let v2 = linked_workspace_input(
        vec![
            (
                "export_provider",
                "fn decode(_ value: Int) -> Int { value }\nexport fn stable(_ value: Int) -> Int { value }\nfn internal(_ value: Int) -> Int { decode(value) }\n",
            ),
            (
                "export_client",
                "import .export_provider as api\nfn read(_ value: Int) -> Int { api.decode(value) }\n",
            ),
            (
                "export_other",
                "import .export_provider as api\nfn read_stable(_ value: Int) -> Int { api.stable(value) }\n",
            ),
        ],
        2,
    );
    let rev2 = session.update(v2).expect("revision 2 semantic update");
    assert!(
        rev2.recomputed.contains(&body_key(&read)),
        "removing export authority must recheck the exact external consumer"
    );
    assert!(
        !rev2.recomputed.contains(&body_key(&internal)),
        "removing export authority must not affect the internal route"
    );
    assert!(
        !rev2.recomputed.contains(&body_key(&stable)),
        "removing one route must preserve unrelated export consumers"
    );
    super::support::assert_relocated_body(
        &internal_v1,
        rev2.snapshot.callable_analyses.get(&internal).expect("internal body after export removal"),
        &rev1.snapshot,
        &rev2.snapshot,
    );
    assert!(Arc::ptr_eq(
        &stable_v1,
        rev2.snapshot.callable_analyses.get(&stable).expect("stable body after export removal")
    ));
    assert!(rev2.snapshot.has_errors(), "the external caller must observe the removed export");
    assert_missing_module_route(&rev2.snapshot, &client, &decode_selector);
    assert!(matches!(
        session
            .db()
            .product(&decode_export)
            .and_then(|product| product.as_public_export())
            .map(|product| &product.fact),
        Some(telos_semantic::db::product::PublicExportFact::Absent)
    ));
    assert!(matches!(
        session
            .db()
            .product(&QueryKey::ModuleBehaviorRoute(provider.clone(), decode_selector.clone()))
            .and_then(|product| product.as_module_behavior_route())
            .map(|product| &product.fact),
        Some(telos_semantic::db::product::ModuleBehaviorRouteFact::Present(_))
    ));

    let v3 = linked_workspace_input(
        vec![
            (
                "export_provider",
                "export fn decode(_ value: Int) -> Int { value }\nexport fn stable(_ value: Int) -> Int { value }\nexport fn extra(_ value: Int) -> Int { value }\nfn internal(_ value: Int) -> Int { decode(value) }\n",
            ),
            (
                "export_client",
                "import .export_provider as api\nfn read(_ value: Int) -> Int { api.decode(value) }\n",
            ),
            (
                "export_other",
                "import .export_provider as api\nfn read_stable(_ value: Int) -> Int { api.stable(value) }\n",
            ),
        ],
        3,
    );
    let final_input = v3.clone();
    let rev3 = session.update(v3).expect("revision 3 semantic update");
    assert!(!rev3.snapshot.has_errors(), "restored route diagnostics: {:?}", rev3.snapshot.diagnostics);
    assert!(
        rev3.recomputed.contains(&body_key(&read)),
        "restoring export authority must recheck the exact external consumer"
    );
    assert!(
        !rev3.recomputed.contains(&body_key(&stable)),
        "adding an unrelated selector must preserve the stable consumer"
    );
    assert!(
        !rev3.recomputed.contains(&body_key(&internal)),
        "adding an unrelated export must preserve the internal consumer"
    );
    assert!(Arc::ptr_eq(
        &stable_v1,
        rev3.snapshot.callable_analyses.get(&stable).expect("stable body after unrelated addition")
    ));
    assert_matches_cold(&rev3.snapshot, final_input);
}

#[test]
fn f4_selector_rename_removal_collision_and_readdition_retire_exact_callables() {
    let provider = module_id("rename_provider");
    let client = module_id("rename_client");
    let old_selector = method_selector("parse");
    let new_selector = method_selector("decode");
    let parse = fn_callable(&provider, old_selector.clone());
    let decode = fn_callable(&provider, new_selector.clone());
    let internal_parse = function_callable(&provider, "internal_parse");
    let read = function_callable(&client, "read");
    let parse_signature = QueryKey::CallableSignature(parse.clone());
    let decode_signature = QueryKey::CallableSignature(decode.clone());
    let mut session = SemanticWorkspaceSession::new();

    let v1 = linked_workspace_input(
        vec![
            (
                "rename_provider",
                "export fn parse(_ value: Int) -> Int { value }\nfn internal_parse(_ value: Int) -> Int { module.parse(value) }\n",
            ),
            (
                "rename_client",
                "import .rename_provider as api\nfn read(_ value: Int) -> Int { api.parse(value) }\n",
            ),
        ],
        1,
    );
    let rev1 = session.update(v1).expect("revision 1 semantic update");
    assert!(!rev1.snapshot.has_errors());
    assert_has_dependency(
        &session,
        &function_callable(&provider, "internal_parse"),
        &QueryKey::ModuleBehaviorRoute(provider.clone(), old_selector.clone()),
    );

    let v2 = linked_workspace_input(
        vec![
            (
                "rename_provider",
                "export fn decode(_ value: Int) -> Int { value }\nfn internal_parse(_ value: Int) -> Int { module.parse(value) }\n",
            ),
            (
                "rename_client",
                "import .rename_provider as api\nfn read(_ value: Int) -> Int { api.decode(value) }\n",
            ),
        ],
        2,
    );
    let rev2 = session.update(v2).expect("revision 2 semantic update");
    assert!(rev2.snapshot.has_errors(), "the unchanged internal call must observe the renamed-away selector");
    assert_missing_module_route(&rev2.snapshot, &provider, &old_selector);
    assert!(
        rev2.recomputed.contains(&body_key(&internal_parse)),
        "the unchanged internal route consumer must be rechecked"
    );
    assert!(
        rev2.snapshot.diagnostics.get(&client).is_none_or(|items| items.is_empty()),
        "the updated external caller is valid"
    );
    assert!(
        rev2.invalidated.contains(&parse_signature),
        "selector rename invalidates the old callable signature"
    );
    assert!(
        session.db().revision_recomputed_keys().any(|key| key == &decode_signature),
        "selector rename publishes the new callable signature"
    );
    assert!(
        rev2.recomputed.contains(&body_key(&read)),
        "selector rename rechecks the caller against the new exact route"
    );
    assert!(rev2.snapshot.callable_signatures.get(&parse).is_none());
    assert!(rev2.snapshot.callable_signatures.get(&decode).is_some());
    assert!(
        session.db().product(&parse_signature).is_none(),
        "old selector signature must no longer be current"
    );
    assert!(
        session.db().last_known_good_product(&parse_signature).is_none(),
        "old selector signature must be retired, not retained as last-known-good"
    );
    assert!(matches!(
        session
            .db()
            .product(&QueryKey::ModuleBehaviorRoute(provider.clone(), old_selector.clone()))
            .and_then(|product| product.as_module_behavior_route())
            .map(|product| &product.fact),
        Some(telos_semantic::db::product::ModuleBehaviorRouteFact::Absent)
    ));

    let v3 = linked_workspace_input(
        vec![
            ("rename_provider", "fn internal_decode(_ value: Int) -> Int { module.decode(value) }\n"),
            (
                "rename_client",
                "import .rename_provider as api\nfn read(_ value: Int) -> Int { api.decode(value) }\n",
            ),
        ],
        3,
    );
    let rev3 = session.update(v3).expect("revision 3 semantic update");
    assert!(rev3.snapshot.has_errors(), "removing the selected function must be diagnosed at its consumer");
    assert!(rev3.invalidated.contains(&decode_signature), "function removal invalidates its exact signature");
    assert!(rev3.recomputed.contains(&body_key(&read)), "function removal rechecks its exact caller");
    assert!(rev3.snapshot.callable_signatures.get(&decode).is_none());
    assert!(session.db().product(&decode_signature).is_none());
    assert!(session.db().last_known_good_product(&decode_signature).is_none());
    assert!(matches!(
        session
            .db()
            .product(&QueryKey::ModuleBehaviorRoute(provider.clone(), new_selector.clone()))
            .and_then(|product| product.as_module_behavior_route())
            .map(|product| &product.fact),
        Some(telos_semantic::db::product::ModuleBehaviorRouteFact::Absent)
    ));

    let v4 = linked_workspace_input(
        vec![
            (
                "rename_provider",
                "export fn decode(_ value: Int) -> Int { value }\nfn internal_decode(_ value: Int) -> Int { module.decode(value) }\n",
            ),
            (
                "rename_client",
                "import .rename_provider as api\nfn read(_ value: Int) -> Int { api.decode(value) }\n",
            ),
        ],
        4,
    );
    let rev4 = session.update(v4).expect("revision 4 semantic update");
    assert!(
        !rev4.snapshot.has_errors(),
        "re-added exact selector diagnostics: {:?}",
        rev4.snapshot.diagnostics
    );
    assert!(
        session.db().revision_recomputed_keys().any(|key| key == &decode_signature),
        "function re-addition publishes its callable signature again"
    );
    assert!(rev4.recomputed.contains(&body_key(&read)), "function re-addition rechecks its exact caller");
    // V5: adding a valid heterogeneous typed route arm preserves the route and
    // dispatches both Int and String consumers cleanly.
    let v5 = linked_workspace_input(
        vec![
            (
                "rename_provider",
                "export fn decode(_ value: Int) -> Int { value }\nexport fn decode(_ value: String) -> String { value }\nfn internal_decode(_ value: Int) -> Int { module.decode(value) }\n",
            ),
            (
                "rename_client",
                "import .rename_provider as api\nfn read(_ value: Int) -> Int { api.decode(value) }\nfn read_str(_ value: String) -> String { api.decode(value) }\n",
            ),
        ],
        5,
    );
    let v5_cold = v5.clone();
    let rev5 = session.update(v5).expect("revision 5 semantic update");
    assert!(
        !rev5.snapshot.has_errors(),
        "valid heterogeneous typed route arms must be accepted: {:?}",
        rev5.snapshot.diagnostics
    );
    assert!(
        rev5.snapshot.callable_signatures.get(&decode).is_some(),
        "primary typed route arm must remain published"
    );
    assert!(matches!(
        session
            .db()
            .product(&QueryKey::ModuleBehaviorRoute(provider.clone(), new_selector.clone()))
            .and_then(|product| product.as_module_behavior_route())
            .map(|product| &product.fact),
        Some(telos_semantic::db::product::ModuleBehaviorRouteFact::Present(_))
    ));
    assert_matches_cold(&rev5.snapshot, v5_cold);
    let read_v5 = callable_analysis(&rev5.snapshot, &read);

    // V6: genuinely conflicting duplicate-domain route arms must be diagnosed
    // and must not publish ambiguous authority.
    let v6 = linked_workspace_input(
        vec![
            (
                "rename_provider",
                "export fn decode(_ value: Int) -> Int { value }\nexport fn decode(_ value: Int) -> Int { value }\nfn internal_decode(_ value: Int) -> Int { module.decode(value) }\n",
            ),
            (
                "rename_client",
                "import .rename_provider as api\nfn read(_ value: Int) -> Int { api.decode(value) }\n",
            ),
        ],
        6,
    );
    let rev6 = session.update(v6).expect("revision 6 semantic update");
    assert!(rev6.snapshot.has_errors(), "conflicting duplicate-domain route arms must be diagnosed");
    assert!(rev6.recomputed.contains(&body_key(&read)), "route conflict rechecks its caller");
    assert!(!Arc::ptr_eq(
        &read_v5,
        rev6.snapshot.callable_analyses.get(&read).expect("read body after route conflict")
    ));

    // V7: recovery back to a single unambiguous arm.
    let v7 = linked_workspace_input(
        vec![
            (
                "rename_provider",
                "export fn decode(_ value: Int) -> Int { value }\nfn internal_decode(_ value: Int) -> Int { module.decode(value) }\n",
            ),
            (
                "rename_client",
                "import .rename_provider as api\nfn read(_ value: Int) -> Int { api.decode(value) }\n",
            ),
        ],
        7,
    );
    let final_input = v7.clone();
    let rev7 = session.update(v7).expect("revision 7 semantic update");
    assert!(
        !rev7.snapshot.has_errors(),
        "restored exact selector diagnostics: {:?}",
        rev7.snapshot.diagnostics
    );
    assert!(
        rev7.recomputed.contains(&body_key(&read)),
        "re-adding a previously conflicting route rechecks the caller"
    );
    assert!(rev7.snapshot.callable_signatures.get(&decode).is_some());
    assert_matches_cold(&rev7.snapshot, final_input);
}

#[test]
fn f5_alias_retarget_changes_only_the_public_route_consumers() {
    let facade = module_id("alias_facade");
    let client = module_id("alias_client");
    let _provider_a = module_id("alias_provider_a");
    let _provider_b = module_id("alias_provider_b");
    let read = function_callable(&client, "read");
    let api_selector = method_selector("decode");
    let api_route = QueryKey::PublicExport(facade.clone(), api_selector.encode());
    let mut session = SemanticWorkspaceSession::new();

    let v1 = linked_workspace_input(
        vec![
            ("alias_facade", "export parse(_) as decode from .alias_provider_a\n"),
            ("alias_provider_a", "export fn parse(_ value: Int) -> Int { value }\n"),
            ("alias_provider_b", "export fn parse(_ value: String) -> String { value }\n"),
            (
                "alias_client",
                "import .alias_facade as api\nfn read(_ value: Int) -> Int { api.decode(value) }\n",
            ),
        ],
        1,
    );
    let rev1 = session.update(v1).expect("revision 1 semantic update");
    assert!(!rev1.snapshot.has_errors(), "initial alias route diagnostics: {:?}", rev1.snapshot.diagnostics);
    let read_v1 = callable_analysis(&rev1.snapshot, &read);
    assert_has_dependency(&session, &read, &api_route);
    assert_lacks_dependency(&session, &read, &QueryKey::LinkedInterface(facade.clone()));

    let v2 = linked_workspace_input(
        vec![
            ("alias_facade", "export parse(_) as decode from .alias_provider_b\n"),
            ("alias_provider_a", "export fn parse(_ value: Int) -> Int { value }\n"),
            ("alias_provider_b", "export fn parse(_ value: String) -> String { value }\n"),
            (
                "alias_client",
                "import .alias_facade as api\nfn read(_ value: Int) -> Int { api.decode(value) }\n",
            ),
        ],
        2,
    );
    let final_input = v2.clone();
    let rev2 = session.update(v2).expect("revision 2 semantic update");
    assert_query_recomputed(&session, &api_route);
    assert!(rev2.recomputed.contains(&body_key(&read)), "alias retarget must recheck its exact consumer");
    assert!(!Arc::ptr_eq(
        &read_v1,
        rev2.snapshot.callable_analyses.get(&read).expect("read body after alias retarget")
    ));
    assert!(rev2.snapshot.has_errors(), "the retargeted String route must reject the Int caller");
    assert_has_dependency(&session, &read, &api_route);
    assert_matches_cold(&rev2.snapshot, final_input);
}

#[test]
fn f6_whole_module_removal_purges_owned_route_products_before_readdition() {
    let provider = module_id("removed_provider");
    let client = module_id("removed_client");
    let selector = method_selector("parse");
    let internal = function_callable(&provider, "internal");
    let read = function_callable(&client, "read");
    let internal_route = QueryKey::ModuleBehaviorRoute(provider.clone(), selector.clone());
    let public_route = QueryKey::PublicExport(provider.clone(), selector.encode());
    let mut session = SemanticWorkspaceSession::new();

    let provider_source = "export fn parse(_ value: Int) -> Int { value }\nfn internal(_ value: Int) -> Int { parse(value) }\n";
    let client_source = "import .removed_provider as api\nfn read(_ value: Int) -> Int { api.parse(value) }\n";
    let v1 = linked_workspace_input(vec![("removed_provider", provider_source), ("removed_client", client_source)], 1);
    let rev1 = session.update(v1).expect("revision 1 semantic update");
    assert!(!rev1.snapshot.has_errors(), "the initial public route is valid");
    assert!(session.db().product(&internal_route).is_some());
    assert!(session.db().product(&public_route).is_some());

    let removed = session
        .update(linked_workspace_input(vec![("removed_client", client_source)], 2))
        .expect("provider removal update");
    assert!(removed.snapshot.has_errors(), "the remaining client must observe the missing provider");
    assert!(
        removed.recomputed.contains(&body_key(&read)),
        "provider removal must recheck the remaining caller"
    );
    assert!(session.db().product(&internal_route).is_none(), "removed module route is not current");
    assert!(
        session.db().last_known_good_product(&internal_route).is_none(),
        "removed module route drops last-known-good evidence"
    );
    assert!(session.db().product(&public_route).is_none(), "removed module export is not current");
    assert!(
        session.db().last_known_good_product(&public_route).is_none(),
        "removed module export drops last-known-good evidence"
    );
    assert!(
        !session
            .db()
            .query_keys_for_module(&provider)
            .any(|key| key == &internal_route || key == &public_route)
    );

    let v3 = linked_workspace_input(vec![("removed_provider", provider_source), ("removed_client", client_source)], 3);
    let final_input = v3.clone();
    let readded = session.update(v3).expect("provider re-addition update");
    assert!(
        !readded.snapshot.has_errors(),
        "re-added provider diagnostics: {:?}",
        readded.snapshot.diagnostics
    );
    assert!(
        readded.recomputed.contains(&body_key(&internal)),
        "re-added callable body must be recomputed under its current incarnation"
    );
    assert!(session.db().product(&internal_route).is_some());
    assert!(session.db().product(&public_route).is_some());
    assert_matches_cold(&readded.snapshot, final_input);
}

#[test]
fn f7_range_only_route_changes_refresh_provenance_without_recomputing_consumers() {
    let provider = module_id("range_provider");
    let client = module_id("range_client");
    let selector = method_selector("parse");
    let internal = function_callable(&provider, "internal");
    let read = function_callable(&client, "read");
    let internal_route = QueryKey::ModuleBehaviorRoute(provider.clone(), selector.clone());
    let public_route = QueryKey::PublicExport(provider.clone(), selector.encode());
    let mut session = SemanticWorkspaceSession::new();

    let provider_v1 = "fn internal(_ value: Int) -> Int { parse(value) }\nexport fn parse(_ value: Int) -> Int { value }\n";
    let client_source = "import .range_provider as api\nfn read(_ value: Int) -> Int { api.parse(value) }\n";
    let rev1 = session
        .update(linked_workspace_input(
            vec![("range_provider", provider_v1), ("range_client", client_source)],
            1,
        ))
        .expect("revision 1 semantic update");
    assert!(!rev1.snapshot.has_errors(), "revision 1 diagnostics: {:?}", rev1.snapshot.diagnostics);

    let internal_v1 = callable_analysis(&rev1.snapshot, &internal);
    let read_v1 = callable_analysis(&rev1.snapshot, &read);
    let internal_product_fingerprint_v1 = session.db().ready_product_fingerprint(&internal_route).expect("internal route product");
    let public_product_fingerprint_v1 = session.db().ready_product_fingerprint(&public_route).expect("public route product");
    let internal_route_ranges_v1 = session
        .db()
        .product(&internal_route)
        .and_then(|product| product.as_module_behavior_route())
        .map(|product| match &product.fact {
            telos_semantic::db::product::ModuleBehaviorRouteFact::Present(route) => (route.source_range, route.name_range),
            telos_semantic::db::product::ModuleBehaviorRouteFact::Absent => panic!("parse route must be present"),
        })
        .expect("internal route product");
    let public_range_v1 = rev1
        .snapshot
        .module_products
        .linked_interface(&provider)
        .and_then(|interface| interface.route(&selector))
        .map(|route| route.range)
        .expect("linked public route range");

    // Inserting a comment between the internal caller and route changes the
    // current source ranges without changing either route target or body.
    let provider_v2 = "fn internal(_ value: Int) -> Int { parse(value) }\n// only source locations move\nexport fn parse(_ value: Int) -> Int { value }\n";
    let final_input = linked_workspace_input(vec![("range_provider", provider_v2), ("range_client", client_source)], 2);
    let rev2 = session.update(final_input.clone()).expect("revision 2 semantic update");
    assert!(!rev2.snapshot.has_errors(), "revision 2 diagnostics: {:?}", rev2.snapshot.diagnostics);

    assert_query_recomputed(&session, &internal_route);
    assert_query_not_recomputed(&session, &public_route);
    assert!(
        !rev2.recomputed.contains(&body_key(&internal)),
        "the unchanged internal consumer must remain reusable"
    );
    assert!(
        !rev2.recomputed.contains(&body_key(&read)),
        "the unchanged external consumer must remain reusable"
    );
    assert!(Arc::ptr_eq(
        &internal_v1,
        rev2.snapshot.callable_analyses.get(&internal).expect("internal body v2")
    ));
    assert!(Arc::ptr_eq(&read_v1, rev2.snapshot.callable_analyses.get(&read).expect("external body v2")));

    let internal_route_ranges_v2 = session
        .db()
        .product(&internal_route)
        .and_then(|product| product.as_module_behavior_route())
        .map(|product| match &product.fact {
            telos_semantic::db::product::ModuleBehaviorRouteFact::Present(route) => (route.source_range, route.name_range),
            telos_semantic::db::product::ModuleBehaviorRouteFact::Absent => panic!("parse route must remain present"),
        })
        .expect("refreshed internal route product");
    assert_ne!(
        internal_route_ranges_v1, internal_route_ranges_v2,
        "the exact route product must carry fresh source provenance"
    );
    assert_eq!(
        internal_product_fingerprint_v1,
        session.db().ready_product_fingerprint(&internal_route).expect("internal route product v2"),
        "source ranges are excluded from internal route semantic identity"
    );
    let public_range_v2 = rev2
        .snapshot
        .module_products
        .linked_interface(&provider)
        .and_then(|interface| interface.route(&selector))
        .map(|route| route.range)
        .expect("updated linked public route range");
    assert_ne!(public_range_v1, public_range_v2, "linked interfaces retain the fresh public source range");
    assert_eq!(
        public_product_fingerprint_v1,
        session.db().ready_product_fingerprint(&public_route).expect("public route product v2"),
        "public authorization identity excludes source ranges"
    );
    assert_query_current(&session, &public_route);
    assert_matches_cold(&rev2.snapshot, final_input);
}

#[test]
fn f8_consumer_churn_retires_unobserved_routes_but_keeps_live_main_negatives() {
    let provider = module_id("churn_provider");
    let client = module_id("churn_client");
    let ephemeral = method_selector("ephemeral");
    let missing = method_selector("missing");
    let internal_ephemeral = QueryKey::ModuleBehaviorRoute(provider.clone(), ephemeral.clone());
    let internal_missing = QueryKey::ModuleBehaviorRoute(provider.clone(), missing.clone());
    let public_ephemeral = QueryKey::PublicExport(provider.clone(), ephemeral.encode());
    let public_missing = QueryKey::PublicExport(provider.clone(), missing.encode());
    let provider_main = module_main_callable(&provider);
    let client_main = module_main_callable(&client);
    let mut session = SemanticWorkspaceSession::new();

    let provider_v1 = r#"
export fn ephemeral(_ value: Int) -> Int { value }
fn use_ephemeral(_ value: Int) -> Int { ephemeral(value) }
fn use_missing(_ value: Int) -> Int { missing(value) }
missing(0)
"#;
    let client_v1 = r#"
import .churn_provider as api
fn read_ephemeral(_ value: Int) -> Int { api.ephemeral(value) }
fn read_missing(_ value: Int) -> Int { api.missing(value) }
api.missing(0)
"#;
    let rev1 = session
        .update(linked_workspace_input(vec![("churn_provider", provider_v1), ("churn_client", client_v1)], 1))
        .expect("revision 1 semantic update");
    assert!(session.db().product(&internal_ephemeral).is_some());
    assert!(session.db().product(&public_ephemeral).is_some());
    assert!(session.db().product(&internal_missing).is_some());
    assert!(session.db().product(&public_missing).is_some());
    assert!(rev1.snapshot.callable_analyses.contains_key(&provider_main));
    assert!(rev1.snapshot.callable_analyses.contains_key(&client_main));

    // Remove both consumers and their provider route while leaving an exact
    // negative lookup in each synthetic module initializer.
    let provider_v2 = "missing(0)\n";
    let client_v2 = "import .churn_provider as api\napi.missing(0)\n";
    let rev2 = session
        .update(linked_workspace_input(vec![("churn_provider", provider_v2), ("churn_client", client_v2)], 2))
        .expect("revision 2 semantic update");
    assert!(matches!(
        session
            .db()
            .product(&internal_missing)
            .and_then(|product| product.as_module_behavior_route())
            .map(|product| &product.fact),
        Some(telos_semantic::db::product::ModuleBehaviorRouteFact::Absent)
    ));
    assert!(matches!(
        session
            .db()
            .product(&public_missing)
            .and_then(|product| product.as_public_export())
            .map(|product| &product.fact),
        Some(telos_semantic::db::product::PublicExportFact::Absent)
    ));
    let provider_main_v2 = callable_analysis(&rev2.snapshot, &provider_main);
    let client_main_v2 = callable_analysis(&rev2.snapshot, &client_main);
    assert!(
        provider_main_v2
            .semantic_dependencies
            .contains(&telos_semantic::checker::analysis::SemanticDependency::ModuleBehaviorRoute(
                provider.clone(),
                missing.clone()
            ))
    );
    assert!(
        client_main_v2
            .semantic_dependencies
            .contains(&telos_semantic::checker::analysis::SemanticDependency::PublicExport(
                provider.clone(),
                missing.encode()
            ))
    );
    assert_query_current(&session, &internal_missing);
    assert_query_current(&session, &public_missing);
    assert!(
        session
            .db()
            .index()
            .dependents_of(&internal_missing)
            .is_none_or(|dependents| dependents.is_empty())
    );
    assert!(
        session
            .db()
            .index()
            .dependents_of(&public_missing)
            .is_none_or(|dependents| dependents.is_empty())
    );
    assert!(session.db().product(&internal_ephemeral).is_none(), "unused internal route must be retired");
    assert!(session.db().last_known_good_product(&internal_ephemeral).is_none());
    assert!(session.db().product(&public_ephemeral).is_none(), "unused public route must be retired");
    assert!(session.db().last_known_good_product(&public_ephemeral).is_none());
    assert_matches_cold(
        &rev2.snapshot,
        linked_workspace_input(vec![("churn_provider", provider_v2), ("churn_client", client_v2)], 2),
    );

    // Once the initializers stop observing their missing selectors, the
    // formerly live negative route products have no consumer and can leave
    // the retained query catalogue.
    let provider_v3 = "";
    let client_v3 = "import .churn_provider as api\n";
    let final_input = linked_workspace_input(vec![("churn_provider", provider_v3), ("churn_client", client_v3)], 3);
    let rev3 = session.update(final_input.clone()).expect("revision 3 semantic update");
    assert!(session.db().product(&internal_missing).is_none());
    assert!(session.db().last_known_good_product(&internal_missing).is_none());
    assert!(session.db().product(&public_missing).is_none());
    assert!(session.db().last_known_good_product(&public_missing).is_none());
    assert!(
        !session
            .db()
            .query_keys_for_module(&provider)
            .any(|key| key == &internal_missing || key == &public_missing)
    );
    assert_matches_cold(&rev3.snapshot, final_input);
}

#[test]
fn checked_complete_pack_forwarding_selects_canonical_import_provider() {
    use telos_semantic::types::{id::KindId, store::TypeData};
    let provider = module_id("pack_provider");
    let consumer = module_id("pack_consumer");
    let mut session = SemanticWorkspaceSession::new();
    let mut input = linked_workspace_input(
        vec![
            (
                "pack_consumer",
                r#"
import .pack_provider as api
from .pack_provider import complete() as collect
fn qualified<***Es>(_ value: Tuple<***Es>) -> Tuple<***Es> { return api.complete(***value) }
fn imported<***Es>(_ value: Tuple<***Es>) -> Tuple<***Es> { return collect(***value) }
"#,
            ),
            ("pack_provider", "export fn complete<***Es>(***values: ***Es) -> Tuple<***Es> { values }"),
        ],
        1,
    );
    let interfaces = input.interfaces.iter().map(|(id, interface)| (id.clone(), (**interface).clone())).collect();
    let linker = ModuleLinker::new(Arc::new(ProjectUniverse::new()), interfaces);
    let resolved = BTreeMap::from([((consumer.clone(), ".pack_provider".to_owned()), provider.clone())]);
    let semantic = Arc::new(linker.link_semantic(consumer.clone(), &resolved).expect("symbolic pack import capabilities"));
    assert!(
        semantic.modules[&consumer]
            .imports
            .capability("collect", &Selector::method("collect", []).unwrap())
            .is_some()
    );
    input.linked = semantic.to_unfinalized_program();
    let update = session.update(input.with_semantic_linked(semantic)).expect("linked pack workspace");
    let snapshot = &update.snapshot;
    assert!(!snapshot.has_errors(), "{:#?}", snapshot.diagnostics);
    let target = fn_callable(&provider, Selector::method("complete", []).unwrap());
    for name in ["qualified", "imported"] {
        let caller = function_callable(&consumer, name);
        let analysis = callable_analysis(snapshot, &caller);
        let call = analysis
            .expressions
            .values()
            .find(|e| e.checked_pack_arguments.is_some())
            .expect("mandatory checked pack obligation");
        let shape = call.checked_pack_arguments.as_ref().unwrap();
        assert_eq!(shape.target, target);
        assert!(shape.matches_producers(call.id, call.range, &analysis.expressions));
        let spec = call.call_specialization.as_ref().unwrap();
        assert_eq!(spec.callable, target);
        let [(parameter, argument)] = spec.bindings.as_ref() else {
            panic!("one checked binder");
        };
        assert_eq!(snapshot.store.type_parameter(*parameter).kind, KindId::COMPLETE_TYPE_PACK);
        let ty = argument.as_type_id().unwrap();
        let TypeData::Parameter(caller_parameter) = snapshot.store.get(ty) else {
            panic!("forwarded caller binder");
        };
        assert_eq!(
            *caller_parameter,
            snapshot.callable_signatures.get(&caller).unwrap().generics.as_ref().unwrap().parameters[0]
        );
        assert!(
            snapshot
                .generated_runtime_requirements
                .iter()
                .any(|requirement| requirement.importer == consumer
                    && requirement.range == call.range
                    && requirement.read_target == Some(telos_modules::LinkedReadSpec::Module(provider.clone()))
                    && requirement.provenance.producer == telos_modules::RuntimeRequirementProducer::CompilerGeneratedRead)
        );
    }
}
