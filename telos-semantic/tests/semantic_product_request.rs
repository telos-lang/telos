use std::collections::BTreeMap;
use std::sync::Arc;
use telos_modules::authority::ModuleAuthorityMap;
use telos_modules::identity::{ModuleComponent, ModulePath, ResolvedProjectId};
use telos_modules::interface::{InterfaceBuilder, LinkedModuleInterface};
use telos_modules::linker::{LinkedModule, LinkedProgram, ModuleBindingLayout, ModuleLinker, SymbolId};
use telos_modules::metadata::ModuleMetadata;
use telos_modules::project::ProjectUniverse;
use telos_modules::source::ModuleKind;
use telos_semantic::request::SemanticProductRequest;
use telos_semantic::session::SemanticWorkspaceSession;
use telos_semantic::source::ParsedModuleUnit;
use telos_semantic::workspace::SemanticWorkspaceInput;
use telos_semantic::{ModuleId, identity::DeclarationId};

fn request_input(module: ModuleId, generation: u64) -> SemanticWorkspaceInput {
    request_input_with_source(module, "class Box { value() -> Int { return 1 } }\nlet top = 1\n", generation)
}

fn request_input_with_source(module: ModuleId, source_text: &str, generation: u64) -> SemanticWorkspaceInput {
    let parsed = telos_ast::parse(source_text, 0);
    assert!(parsed.errors.is_empty(), "parser errors: {:?}", parsed.errors);
    let linked_module = LinkedModule {
        interface: LinkedModuleInterface {
            module: module.clone(),
            kind: ModuleKind::Module,
            routes: ModuleAuthorityMap::new(),
            metadata: ModuleMetadata::default(),
        },
        bindings: ModuleBindingLayout::default(),
        linked_reads: Vec::new(),
        runtime_dependencies: Vec::new(),
    };
    let linked = Arc::new(LinkedProgram {
        universe: Arc::new(ProjectUniverse::new()),
        modules: ModuleAuthorityMap::from_source(BTreeMap::from([(module.clone(), linked_module)])),
        graphs: telos_modules::graph::ModuleGraphs::default(),
        entry: module.clone(),
        initialization_order: vec![module.clone()],
    });
    let source = Arc::new(ParsedModuleUnit::new(
        module.clone(),
        ModuleKind::Module,
        None,
        Arc::from(source_text),
        Arc::new(parsed.program),
    ));
    SemanticWorkspaceInput::new(linked, BTreeMap::from([(module, source)]), generation)
}

fn module_id() -> ModuleId {
    ModuleId::resolved(
        ResolvedProjectId::from_raw(1),
        ModulePath::from_components(vec![ModuleComponent::from_identifier("main").unwrap()]),
    )
}

fn named_module(name: &str) -> ModuleId {
    ModuleId::resolved(
        ResolvedProjectId::from_raw(808),
        ModulePath::from_components(vec![ModuleComponent::from_identifier(name).expect("valid module name")]),
    )
}

fn universe_declaration(path: &[&str], name: &str) -> DeclarationId {
    let components = path
        .iter()
        .map(|component| telos_modules::identity::ModuleComponent::from_identifier(component).unwrap())
        .collect::<Vec<_>>();
    DeclarationId::new(ModuleId::universe(ModulePath::from_components(components)), name.into())
}

#[test]
fn canonical_compiler_image_request_skips_optional_products_and_keeps_required_semantics() {
    let module = module_id();

    let mut full_session = SemanticWorkspaceSession::new();
    let full = full_session.update(request_input(module.clone(), 1)).expect("full session update");
    assert!(full.snapshot.source_index().module(&module).is_some());
    assert!(full.snapshot.source_index().modules().any(|(module, _)| module.project.is_universe()));
    assert!(!full.snapshot.presentation_sources.is_empty());
    assert!(!full.snapshot.advisory().modules.is_empty());
    assert!(full.stats.advisory_sources_recomputed > 0);
    for declaration in [
        universe_declaration(&["class"], "Class"),
        universe_declaration(&["collection", "interval"], "Bound"),
        universe_declaration(&["collection", "interval"], "Interval"),
        universe_declaration(&["collection", "range_map"], "RangeMap"),
        universe_declaration(&["diagnostic", "argument"], "InvalidIntervalError"),
        universe_declaration(&["diagnostic", "argument"], "RangeOverlapError"),
    ] {
        assert!(
            full.snapshot.declarations.get(&declaration).is_some(),
            "missing baseline declaration {declaration:?}"
        );
    }

    let mut compiler_session = SemanticWorkspaceSession::new().with_product_request(SemanticProductRequest::canonical_compiler_image());
    let compiler = compiler_session
        .update(request_input(module.clone(), 2))
        .expect("compiler-image session update");
    assert!(compiler.snapshot.source_index().module(&module).is_some());
    assert_eq!(compiler.snapshot.source_index().len(), 1);
    assert!(!compiler.snapshot.formal_projection().is_empty());
    assert!(compiler.snapshot.callable_analyses.values().any(|analysis| !analysis.expressions.is_empty()));
    assert!(compiler.snapshot.presentation_sources.is_empty());
    assert!(compiler.snapshot.advisory().modules.is_empty());
    assert!(compiler.snapshot.advisory().callables.is_empty());
    assert_eq!(compiler.stats.advisory_sources_recomputed, 0);
    assert_eq!(compiler.stats.advisory_callables_recomputed, 0);
    assert!(compiler.effects.advisory_changed.is_empty());
}

#[test]
fn canonical_static_programs_are_published_only_for_compiler_image_requests() {
    let module = module_id();
    let declaration = DeclarationId::new(module.clone(), "Alias".into());
    let source = "type Alias = Int\n";

    let mut full_session = SemanticWorkspaceSession::new();
    let full = full_session
        .update(request_input_with_source(module.clone(), source, 1))
        .expect("full static-definition session update");
    let full_product = full.snapshot.static_definition(&declaration).expect("full session static definition");
    assert!(full_product.checked_body.is_some(), "full session must retain its checked source body");
    assert!(full_product.canonical_program.is_none(), "full session product shape must remain unchanged");

    let mut compiler_session = SemanticWorkspaceSession::new().with_product_request(SemanticProductRequest::canonical_compiler_image());
    let compiler = compiler_session
        .update(request_input_with_source(module, source, 2))
        .expect("compiler-image static-definition session update");
    let compiler_product = compiler.snapshot.static_definition(&declaration).expect("compiler-image static definition");
    let checked_body = compiler_product.checked_body.as_ref().expect("compiler image keeps the checked source body");
    let canonical_program = compiler_product
        .canonical_program
        .as_ref()
        .expect("compiler image publishes canonical static program");

    assert_eq!(canonical_program.owner.0, declaration);
    assert_eq!(canonical_program.input_fingerprint, checked_body.input_fingerprint);
    assert_eq!(canonical_program.module_binding_fingerprint, checked_body.module_binding_fingerprint);
    assert_eq!(canonical_program.dependencies.as_ref(), checked_body.dependencies.as_ref());
    assert_eq!(canonical_program.applications.len(), checked_body.static_applications.len());
    assert_eq!(canonical_program.result, checked_body.result);
}

#[test]
fn constructor_body_bindings_attach_to_the_canonical_source_callable() {
    use telos_common::selector::{Selector, SelectorSlot};
    use telos_semantic::identity::{CallableId, DispatchSide};

    let module = module_id();
    let owner = DeclarationId::new(module.clone(), "LineMap".into());
    let selector = Selector::method("new", [SelectorSlot::Positional]).expect("constructor selector");
    let body_callable = CallableId::new(owner.clone(), selector.clone(), DispatchSide::Instance);
    let declared_callable = CallableId::new(owner, selector, DispatchSide::Class);
    let source = "class LineMap { init Self(_ source: String) { let sub = source } }\n";
    let mut session = SemanticWorkspaceSession::new();
    let update = session
        .update(request_input_with_source(module.clone(), source, 1))
        .expect("constructor source-index update");

    assert_eq!(
        update.snapshot.callable_signatures.id_for_body(&body_callable),
        Some(declared_callable),
        "constructor body analysis must retain its class-side declaration identity"
    );
    let analysis = update
        .snapshot
        .callable_analyses
        .get(&body_callable)
        .expect("instance-side constructor body analysis");
    let local = analysis
        .bindings
        .values()
        .find(|binding| binding.name == "sub")
        .expect("constructor body local binding");
    let site = update
        .snapshot
        .source_index
        .source_site_for_binding(&body_callable, local.binding)
        .expect("constructor body local must have its canonical source attachment");
    assert_eq!(site.range, local.range);
}

#[test]
fn module_body_closure_bindings_attach_to_the_module_source_namespace() {
    use telos_common::selector::Selector;
    use telos_semantic::identity::{CallableId, DispatchSide};

    let module = module_id();
    let main = CallableId::new(
        DeclarationId::new(module.clone(), "<main>".into()),
        Selector::getter("<main>").expect("module body selector"),
        DispatchSide::Instance,
    );
    let source = "let parse = |text| { text }\n";
    let mut session = SemanticWorkspaceSession::new();
    let update = session
        .update(request_input_with_source(module.clone(), source, 1))
        .expect("module-body source-index update");

    let analysis = update.snapshot.callable_analyses.get(&main).expect("module body analysis");
    let local = analysis
        .bindings
        .values()
        .find(|binding| binding.name == "text")
        .expect("module-body closure parameter");
    assert!(matches!(
        analysis.binding_origins.get(&local.binding),
        Some(telos_semantic::checker::analysis::CallableBindingOrigin::BodyLocal)
    ));
    let site = update
        .snapshot
        .source_index
        .source_site_for_binding(&main, local.binding)
        .expect("module-body binding must attach to its module-owned source site");
    assert_eq!(site.range, local.range);
}

#[test]
fn source_and_snapshot_prelude_candidates_share_exact_identities() {
    let source = telos_semantic::prelude::PreludeTypeMap::build_source_canonical_universe();
    let snapshot_candidates = telos_semantic::prelude::PreludeTypeMap::from_declarations(|_| true);
    assert_eq!(source.entries(), snapshot_candidates.entries());
}

#[test]
fn list_dynamic_size_specialization_preserves_dynamic_boundary_and_type_control() {
    use telos_common::selector::{SelectorBase, SelectorKind};
    use telos_semantic::types::store::StaticArgument;

    let module = module_id();
    let source = r#"class Probe {
  dynamicSize(_ values: List<Dynamic>) -> Int { return values.size }
  intSize(_ values: List<Int>) -> Int { return values.size }
}
"#;
    let mut session = SemanticWorkspaceSession::new();
    let update = session
        .update(request_input_with_source(module.clone(), source, 1))
        .expect("List dynamic/type specialization session update");
    let list = universe_declaration(&["collection", "list"], "List");
    let size_arguments = update
        .snapshot
        .callable_analyses
        .values()
        .flat_map(|analysis| analysis.expressions.values())
        .filter_map(|expression| expression.call_specialization.as_ref())
        .filter(|specialization| {
            specialization.callable.try_declaration_owner() == Some(&list)
                && specialization.callable.selector.base == SelectorBase::Named("size".into())
                && specialization.callable.selector.kind == SelectorKind::Getter
        })
        .flat_map(|specialization| specialization.bindings.iter().map(|(_, argument)| *argument))
        .collect::<Vec<_>>();
    assert!(
        size_arguments.contains(&StaticArgument::DynamicType),
        "List<Dynamic>.size must retain its explicit Dynamic owner binding: {size_arguments:?}"
    );
    assert!(
        size_arguments
            .iter()
            .any(|argument| matches!(argument, StaticArgument::Term(ty) if update.snapshot.store.kind_of(*ty) == telos_semantic::types::id::KindId::TYPE)),
        "List<Int>.size must retain a proper type owner binding: {size_arguments:?}"
    );
}

#[test]
fn symbolic_module_import_retains_its_canonical_symbol_and_linked_slot() {
    let provider = named_module("provider");
    let consumer = named_module("consumer");
    let mut interfaces = BTreeMap::new();
    let mut sources = BTreeMap::new();
    for (id, text) in [
        (provider.clone(), "let importedValue = 7\nexport importedValue\n"),
        (consumer.clone(), "from .provider import importedValue\nlet consumed = importedValue\n"),
    ] {
        let parsed = telos_ast::parse(text, 0);
        assert!(parsed.errors.is_empty(), "parse errors in {id}: {:#?}", parsed.errors);
        let program = Arc::new(parsed.program);
        interfaces.insert(
            id.clone(),
            InterfaceBuilder::build(id.clone(), ModuleKind::Module, &program).expect("module interface builds"),
        );
        sources.insert(
            id.clone(),
            Arc::new(ParsedModuleUnit::new(id, ModuleKind::Module, None, Arc::from(text), program)),
        );
    }

    let semantic = Arc::new(
        ModuleLinker::new(Arc::new(ProjectUniverse::new()), interfaces)
            .link_semantic(
                consumer.clone(),
                &BTreeMap::from([((consumer.clone(), ".provider".to_owned()), provider.clone())]),
            )
            .expect("symbolic module link succeeds"),
    );
    let linked = semantic.to_unfinalized_program();
    let expected_import = linked.modules[&consumer]
        .bindings
        .imports
        .get("importedValue")
        .copied()
        .expect("source import has an executable linked slot");
    let mut session = SemanticWorkspaceSession::new();
    let snapshot = session
        .update(SemanticWorkspaceInput::new(linked, sources, 1).with_semantic_linked(semantic))
        .expect("workspace update succeeds")
        .snapshot;
    let main = telos_semantic::identity::CallableId::new(
        DeclarationId::new(consumer, "<main>".into()),
        telos_common::selector::Selector::getter("<main>").expect("module body selector"),
        telos_semantic::identity::DispatchSide::Instance,
    );
    let analysis = snapshot.callable_analyses.get(&main).expect("consumer module body analysis");
    let binding = analysis
        .bindings
        .values()
        .find(|binding| binding.name == "importedValue")
        .expect("imported module value is represented in the body analysis");

    assert_eq!(
        analysis.binding_origins.get(&binding.binding),
        Some(&telos_semantic::checker::analysis::CallableBindingOrigin::ModuleValue {
            symbol: SymbolId {
                module: provider,
                name: "importedValue".into(),
            },
            import: Some(expected_import),
        }),
        "symbolic import authority must preserve the canonical remote symbol and executable import slot"
    );
}

/// Run actual body requests (including non-ready terminal paths) under all
/// recorder modes; instrumentation must not change product authority.
#[cfg(feature = "perf-observability")]
#[test]
fn callable_body_observability_preserves_lifecycle_and_mode() {
    use telos_common::{range::SourceRange, selector::Selector};
    use telos_observability::{ObservabilityLevel, PerfCounter, PerfOutcome, PerfPhase, PerfRecorder, PerfRunMetadata};
    use telos_semantic::db::{CallableBodyQuery, CancellationToken, QueryBudget, QueryOutcome, SemanticDb, query_signatureless_callable_body};
    use telos_semantic::declarations::DeclarationTypeTable;
    use telos_semantic::dispatch::SurfaceDispatchResolver;
    use telos_semantic::identity::{CallableId, DispatchSide};
    use telos_semantic::types::{annotation::SimpleTypeResolver, relation::MapTypeHierarchy, store::TypeStore};

    for level in [ObservabilityLevel::Off, ObservabilityLevel::Summary, ObservabilityLevel::Detailed] {
        let recorder = PerfRecorder::new(PerfRunMetadata::new("body-lifecycle-regression", level));
        let _installed = recorder.context().install_current_thread();
        let mut db = SemanticDb::new();
        let mut store = TypeStore::new();
        let hierarchy = MapTypeHierarchy::new();
        let resolver = SimpleTypeResolver::new();
        let declarations = DeclarationTypeTable::new();
        let dispatch = SurfaceDispatchResolver::new();
        let module = ModuleId::universe_root();
        let make_id = |name: &str| {
            CallableId::new(
                DeclarationId::new(module.clone(), name.into()),
                Selector::getter("value").unwrap(),
                DispatchSide::Instance,
            )
        };
        let body = telos_ast::parse_source("1", 0).expect("body parses");
        let cancel = CancellationToken::new();
        let cancelled = CancellationToken::new();
        cancelled.cancel();
        let mut run = |db: &mut SemanticDb, callable, budget, cancel: &CancellationToken| {
            query_signatureless_callable_body(
                db,
                CallableBodyQuery {
                    callable,
                    body: &body.statements,
                    body_range: SourceRange { start: 0, end: 1 },
                    declared_contract: None,
                    owner_generic_signature: None,
                    receiver_value_override: None,
                    instance_self_override: None,
                    trait_surface: None,
                    store: &mut store,
                    hierarchy: &hierarchy,
                    resolver: &resolver,
                    declarations: &declarations,
                    dispatch: &dispatch,
                    module: module.clone(),
                    budget,
                    cancel,
                    formal_inputs: None,
                },
            )
        };
        let id = make_id("Ready");
        let first = run(&mut db, id.clone(), QueryBudget::default(), &cancel);
        let second = run(&mut db, id.clone(), QueryBudget::default(), &cancel);
        match (&first, &second) {
            (QueryOutcome::Ready(a), QueryOutcome::Ready(b)) => assert!(Arc::ptr_eq(a, b)),
            _ => panic!("successful recompute and direct reuse required"),
        }
        db.begin_revision();
        let third = run(&mut db, id, QueryBudget::default(), &cancel);
        match (&first, &third) {
            (QueryOutcome::Ready(a), QueryOutcome::Ready(b)) => assert!(Arc::ptr_eq(a, b)),
            _ => panic!("revision revalidation must retain the product"),
        }
        assert!(matches!(
            run(&mut db, make_id("Cancelled"), QueryBudget::default(), &cancelled),
            QueryOutcome::Cancelled
        ));
        assert!(matches!(
            run(&mut db, make_id("Budgeted"), QueryBudget::new(0), &cancel),
            QueryOutcome::BudgetExceeded(_)
        ));

        let report = recorder.report();
        let requests: Vec<_> = report.spans.iter().filter(|s| s.phase == PerfPhase::CallableBodyRequest).collect();
        if level != ObservabilityLevel::Detailed {
            assert!(requests.is_empty(), "hot-path spans must be detailed-only");
            assert!(!report.counters.contains_key(&PerfCounter::CallableBodyRequests));
            if level == ObservabilityLevel::Off {
                assert!(report.spans.is_empty());
                assert!(report.counters.is_empty());
            }
            continue;
        }
        assert_eq!(requests.len(), 5);
        assert_eq!(report.counters.get(&PerfCounter::CallableBodyRequests), Some(&5));
        for (request, expected, lifecycle) in requests
            .iter()
            .zip([
                (PerfOutcome::Success, "recompute"),
                (PerfOutcome::Success, "direct_reuse"),
                (PerfOutcome::Success, "revalidated_reuse"),
                (PerfOutcome::Cancelled, "recompute"),
                (PerfOutcome::BudgetExceeded, "recompute"),
            ])
            .map(|(s, (o, l))| (s, o, l))
        {
            assert_eq!(request.outcome, expected);
            assert_eq!(request.tags.get("lifecycle").map(String::as_str), Some(lifecycle));
            for child in report.spans.iter().filter(|s| s.parent_id == Some(request.id)) {
                assert!(child.start_offset_ns >= request.start_offset_ns);
                assert!(child.start_offset_ns + child.duration_ns <= request.start_offset_ns + request.duration_ns);
            }
        }
        assert_eq!(report.spans.iter().filter(|s| s.phase == PerfPhase::CallableBodyChecker).count(), 3);
        assert_eq!(report.counters.get(&PerfCounter::CallableBodyRecomputed), Some(&1));
        assert_eq!(report.counters.get(&PerfCounter::CallableBodyDirectReuse), Some(&1));
        assert_eq!(report.counters.get(&PerfCounter::CallableBodyRevalidatedReuse), Some(&1));
        assert_eq!(report.counters.get(&PerfCounter::CallableBodyCancelled), Some(&1));
        assert_eq!(report.counters.get(&PerfCounter::CallableBodyBudgetExceeded), Some(&1));
    }
}

#[cfg(feature = "perf-observability")]
#[test]
fn callable_body_observability_relocation_retains_semantic_authority() {
    use telos_observability::{ObservabilityLevel, PerfOutcome, PerfPhase, PerfRecorder, PerfRunMetadata};
    let module = module_id();
    let mut session = SemanticWorkspaceSession::new();
    let before = session
        .update(request_input_with_source(module.clone(), "class Box { value() -> Int { return 1 } }\n", 1))
        .expect("initial source");
    let old = before
        .snapshot
        .callable_analyses
        .values()
        .find(|a| a.callable.module() == &module)
        .expect("local body");
    let recorder = PerfRecorder::new(PerfRunMetadata::new("body-relocation-regression", ObservabilityLevel::Detailed));
    let _guard = recorder.context().install_current_thread();
    let after = session
        .update(request_input_with_source(module.clone(), "\n\nclass Box { value() -> Int { return 1 } }\n", 2))
        .expect("relocated source");
    let new = after.snapshot.callable_analyses.get(&old.callable).expect("retained body");
    assert_eq!(old.dependency_fingerprint, new.dependency_fingerprint);
    assert_ne!(old.body_range, new.body_range);
    assert_eq!(after.stats.callables_recomputed, 0);
    let report = recorder.report();
    assert!(report.spans.iter().any(|span| span.phase == PerfPhase::CallableBodyRequest
        && span.outcome == PerfOutcome::Success
        && span.tags.get("lifecycle").is_some_and(|kind| kind == "relocated_reuse")));
}

/// Compare actual session scheduling in separate processes using the fresh
/// constructor control. Detailed spans count work; elapsed time here is
/// attribution-only, not observer-off end-to-end qualification.
#[cfg(feature = "perf-observability")]
#[test]
#[ignore = "explicit debug qualification; run with and without TELOS_PERF_FRESH_NATIVE_DISPATCH"]
fn scoped_native_dispatch_session_work_counts() {
    use telos_observability::{ObservabilityLevel, PerfPhase, PerfRecorder, PerfRunMetadata};
    use telos_semantic::db::fingerprint::callable_signature_product_fingerprint;
    let count = 32;
    let source = (0..count)
        .map(|i| {
            format!(
                "trait Contract{i} {{ foo() -> Int }}\ndata Subject{i}(_ value: Int)\nimpl Contract{i} for Subject{i} {{ foo() -> Int {{ self.value }} }}\n"
            )
        })
        .collect::<String>();
    let module = module_id();
    let input = request_input_with_source(module.clone(), &source, 1);
    let mut session = SemanticWorkspaceSession::new().with_product_request(SemanticProductRequest::canonical_compiler_image());
    let recorder = PerfRecorder::new(PerfRunMetadata::new("native-dispatch-session", ObservabilityLevel::Detailed));
    let installed = recorder.context().install_current_thread();
    let update = session.update(input).expect("session update");
    drop(installed);
    assert!(!update.snapshot.has_errors(), "diagnostics: {:?}", update.snapshot.diagnostics);
    let report = recorder.report();
    let full = report
        .spans
        .iter()
        .filter(|span| span.phase == PerfPhase::CheckerNativeDispatch)
        .collect::<Vec<_>>();
    let reused = report
        .spans
        .iter()
        .filter(|span| span.phase == PerfPhase::CheckerNativeDispatchReuse && span.tags.get("hit").is_some_and(|hit| hit == "true"))
        .collect::<Vec<_>>();
    let mut registrations = BTreeMap::new();
    for span in &full {
        *registrations
            .entry(span.tags.get("origin").map(String::as_str).unwrap_or("fresh"))
            .or_insert(0usize) += 1;
    }
    let mut hits = BTreeMap::new();
    for span in &reused {
        *hits.entry(span.tags.get("origin").map(String::as_str).unwrap_or("unknown")).or_insert(0usize) += 1;
    }
    let fresh = std::env::var_os("TELOS_PERF_FRESH_NATIVE_DISPATCH").is_some();
    if !fresh {
        assert!(hits.get("trait_surface").copied().unwrap_or(0) >= count - 1, "{hits:?}");
        assert!(hits.get("conformance").copied().unwrap_or(0) >= count - 1, "{hits:?}");
    }
    eprintln!(
        "fresh={fresh} registrations={registrations:?} hits={hits:?} native_ms={:.3} update_ms={:.3}",
        full.iter().map(|span| span.duration_ns).sum::<u64>() as f64 / 1e6,
        report.elapsed_ns as f64 / 1e6
    );
    // Fingerprints, not native TypeIds, are the cross-process oracle.
    let products = update
        .snapshot
        .callable_signatures
        .iter()
        .filter(|(id, _)| id.module() == &module)
        .map(|(id, signature)| {
            (
                format!("{id:?}"),
                format!("{:?}", callable_signature_product_fingerprint(signature, &update.snapshot.store)),
            )
        })
        .collect::<BTreeMap<_, _>>();
    assert!(!products.is_empty());
    eprintln!("SIGNATURE_PRODUCTS={products:?}");
}

/// Count baseline traversal separately from all shared signature-provider work.
#[cfg(feature = "perf-observability")]
#[test]
fn baseline_signature_work_census_on_body_edits() {
    use telos_observability::{ObservabilityLevel, PerfCounter, PerfOutcome, PerfPhase, PerfRecorder, PerfRunMetadata};

    for sibling_count in [0, 64] {
        let siblings = (0..sibling_count)
            .map(|i| format!("  method{i}(_ x: Int) -> Int {{\n    let y = x + {i}\n    y\n  }}\n"))
            .collect::<String>();
        let mut session = SemanticWorkspaceSession::new();
        for (revision, expression) in ["a + 1", "a + 2", "a < 1", "a + 1"].into_iter().enumerate() {
            let source = format!("class Leaf {{\n  sample(_ a: Int) -> Int {{\n    let hintValue = {expression}\n    a\n  }}\n{siblings}}}\n");
            let recorder = PerfRecorder::new(PerfRunMetadata::new("baseline-signature-census", ObservabilityLevel::Detailed));
            let installed = recorder.context().install_current_thread();
            let update = session
                .update(request_input_with_source(module_id(), &source, revision as u64 + 1))
                .expect("body edit");
            drop(installed);
            assert!(!update.snapshot.has_errors(), "diagnostics: {:?}", update.snapshot.diagnostics);
            let report = recorder.report();
            let count = |counter: PerfCounter| report.counters.get(&counter).copied().unwrap_or(0);
            let traversal = report
                .spans
                .iter()
                .filter(|span| span.phase == PerfPhase::SignatureBaselineTraversal)
                .collect::<Vec<_>>();
            assert_eq!(traversal.len(), 1);
            let traversal = traversal[0];
            assert_eq!(traversal.outcome, PerfOutcome::Success);
            let calls = report
                .spans
                .iter()
                .filter(|span| span.phase == PerfPhase::SignatureBootstrapRequest && span.parent_id == Some(traversal.id))
                .collect::<Vec<_>>();
            let body_requests = report
                .spans
                .iter()
                .filter(|span| span.phase == PerfPhase::CallableBodyRequest)
                .collect::<Vec<_>>();
            let spans_by_id = report.spans.iter().map(|span| (span.id, span)).collect::<BTreeMap<_, _>>();
            let mut checker_entries = BTreeMap::<String, usize>::new();
            for checker in report.spans.iter().filter(|span| span.phase == PerfPhase::CallableBodyChecker) {
                let mut parent_id = checker.parent_id;
                while let Some(id) = parent_id {
                    let Some(parent) = spans_by_id.get(&id) else { break };
                    if parent.phase == PerfPhase::CallableBodyRequest {
                        if let Some(callable) = parent.tags.get("callable_key") {
                            *checker_entries.entry(callable.clone()).or_default() += 1;
                        }
                        break;
                    }
                    parent_id = parent.parent_id;
                }
            }
            let provider_calls = count(PerfCounter::BaselineSignatureProviderCalls);
            let visits = count(PerfCounter::BaselineSignatureVisits);
            assert!(visits > 0);
            assert_eq!(
                visits,
                provider_calls
                    + count(PerfCounter::BaselineSignatureCanonicalHits)
                    + count(PerfCounter::BaselineSignatureCanonicalFailures)
                    + count(PerfCounter::BaselineSignatureCurrentHits)
                    + count(PerfCounter::BaselineSignatureEnumDeferrals)
                    + count(PerfCounter::BaselineSignatureTrackedDeferrals)
            );
            assert_eq!(calls.len() as u64, provider_calls);
            assert!(calls.iter().all(|span| span.outcome == PerfOutcome::Success));
            assert_eq!(body_requests.len() as u64, count(PerfCounter::CallableBodyRequests));
            assert_eq!(
                checker_entries.values().sum::<usize>() as u64,
                count(PerfCounter::CallableBodyProviderInvocations)
            );
            if revision > 0 {
                assert_eq!(
                    count(PerfCounter::CallableBodyRequests),
                    1,
                    "a local body edit admits only its changed callable"
                );
                assert_eq!(count(PerfCounter::CallableBodyProviderInvocations), 1, "a local body edit enters one checker");
            }
            let owned_contract_projections = count(PerfCounter::BootstrapSignatureContractProjections);
            let borrowed_signature_hashes = count(PerfCounter::BootstrapSignatureBorrowedContractInputHashes);
            let baseline_proof_reuses = count(PerfCounter::BaselineSignatureFingerprintProofReuses);
            assert_eq!(baseline_proof_reuses + borrowed_signature_hashes, provider_calls);
            assert!(count(PerfCounter::BootstrapContractInputHashes) >= borrowed_signature_hashes);
            assert!(owned_contract_projections <= provider_calls);
            if revision > 0 {
                assert_eq!(owned_contract_projections, 0, "unchanged warm revisions should hash borrowed declaration views");
            }
            let effective_signature_requests = count(PerfCounter::EffectiveSignatureConstructions) + count(PerfCounter::EffectiveSignatureRetainedCandidates);
            assert_eq!(
                count(PerfCounter::EffectiveSignatureInputHashes) + count(PerfCounter::EffectiveSignatureInputFingerprintProofReuses),
                effective_signature_requests,
            );
            assert_eq!(
                count(PerfCounter::EffectiveSignatureProductHashes) + count(PerfCounter::EffectiveSignatureProductFingerprintProofReuses),
                effective_signature_requests,
            );
            if revision == 0 {
                assert!(count(PerfCounter::EffectiveSignatureConstructions) >= provider_calls);
            } else {
                assert_eq!(count(PerfCounter::EffectiveSignatureRetainedCandidates), provider_calls);
                assert_eq!(count(PerfCounter::EffectiveSignatureConstructions), 0);
            }
            eprintln!(
                "siblings={sibling_count} revision={} expression={expression:?} visits={visits} provider_calls={provider_calls} traversal_ms={:.3} bootstrap_ms={:.3} counters={:?}",
                revision + 1,
                traversal.duration_ns as f64 / 1e6,
                calls.iter().map(|span| span.duration_ns).sum::<u64>() as f64 / 1e6,
                report
                    .counters
                    .iter()
                    .filter(|(counter, _)| {
                        let name = format!("{counter:?}");
                        name.starts_with("BaselineSignature")
                            || name.starts_with("Bootstrap")
                            || name.starts_with("EffectiveSignature")
                            || name.starts_with("CallableBody")
                    })
                    .collect::<BTreeMap<_, _>>()
            );
            if revision > 0 {
                let session_replay = report
                    .spans
                    .iter()
                    .filter(|span| span.phase == PerfPhase::CallableBodySessionDependencyReplay)
                    .collect::<Vec<_>>();
                eprintln!(
                    "warm callable body census: requests={} checker_entries={checker_entries:?} lifecycle={:?} session_replay_spans={} session_replay_ms={:.3}",
                    body_requests.len(),
                    body_requests
                        .iter()
                        .map(|span| {
                            (
                                span.tags.get("callable_key").cloned().unwrap_or_default(),
                                span.tags.get("lifecycle").cloned().unwrap_or_default(),
                            )
                        })
                        .collect::<Vec<_>>(),
                    session_replay.len(),
                    session_replay.iter().map(|span| span.duration_ns).sum::<u64>() as f64 / 1e6
                );
            }
        }
    }
}

#[test]
#[ignore = "packages/cli warm-edit perf profile"]
fn cli_warm_edit_phase_profile() {
    use std::path::PathBuf;
    use std::time::Instant;
    use telos_modules::{SourceId, SourceLocation, SourceRevision, WorkspaceSourceBatchMutation};
    use telos_semantic::db::{CancellationToken, QueryBudget};
    use telos_semantic::identity::WorkspaceId;

    let manifest_dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let cli_root = manifest_dir.parent().unwrap().join("packages/cli").canonicalize().expect("packages/cli");
    let src_dir = cli_root.join("src");

    let mut budget = QueryBudget::new(1_000_000);
    budget.max_scc_iterations = budget.max_scc_iterations.max(1_000);
    let mut session = match telos_semantic::canonical_image::canonical_universe_formal_image() {
        Ok(image) => {
            eprintln!("session_init=from_image");
            SemanticWorkspaceSession::from_image(WorkspaceId::from_raw(99), Arc::clone(image))
        }
        Err(err) => {
            eprintln!("session_init=with_workspace ({err:?})");
            SemanticWorkspaceSession::with_workspace(WorkspaceId::from_raw(99))
        }
    }
    .with_query_budget(budget);

    session
        .prepare_workspace_roots(std::slice::from_ref(&cli_root))
        .expect("prepare_workspace_roots");

    let mut files = Vec::new();
    for entry in std::fs::read_dir(&src_dir).expect("read packages/cli/src") {
        let path = entry.unwrap().path();
        if path.extension().and_then(|e| e.to_str()) == Some("telos") {
            files.push(path);
        }
    }
    files.sort();
    let mut mutations = Vec::new();
    for path in &files {
        let canonical = telos_modules::source::canonicalize_path(path);
        let text = std::fs::read_to_string(&canonical).expect("read telos file");
        let parsed = telos_ast::parse(&text, 0);
        mutations.push(WorkspaceSourceBatchMutation::SetDiskSnapshot {
            source: SourceLocation {
                source_id: SourceId(canonical.to_string_lossy().into()),
                display_path: canonical,
            },
            text: Arc::from(text),
            revision: SourceRevision(1),
            recovered_program: Some(Arc::new(parsed.program)),
        });
    }
    let cold_start = Instant::now();
    let cold_pub = session
        .apply_module_mutations_with_cancel(mutations, &CancellationToken::new())
        .expect("cold workspace load");
    eprintln!(
        "cold_load_ms={:.2} modules={} stats={:#?}",
        cold_start.elapsed().as_secs_f64() * 1000.0,
        cold_pub.snapshot.sources.len(),
        cold_pub.stats
    );

    let cli_path = src_dir.join("cli.telos");
    let cli_orig = std::fs::read_to_string(&cli_path).expect("read cli.telos");
    let cmd_path = src_dir.join("command.telos");
    let cmd_orig = std::fs::read_to_string(&cmd_path).expect("read command.telos");

    let run_profiled = |session: &mut SemanticWorkspaceSession, label: &str, path: &PathBuf, rev: u64, text: String| {
        let canonical = telos_modules::source::canonicalize_path(path);
        let parsed = telos_ast::parse(&text, 0);
        let mutation = WorkspaceSourceBatchMutation::SetOverlay {
            source: SourceLocation {
                source_id: SourceId(canonical.to_string_lossy().into()),
                display_path: canonical,
            },
            text: Arc::from(text),
            revision: SourceRevision(rev),
            recovered_program: Some(Arc::new(parsed.program)),
        };
        #[cfg(feature = "perf-observability")]
        let recorder = telos_observability::PerfRecorder::new(telos_observability::PerfRunMetadata::new(
            label,
            telos_observability::ObservabilityLevel::Detailed,
        ));
        #[cfg(feature = "perf-observability")]
        let _perf_guard = recorder.context().install_current_thread();
        let t0 = Instant::now();
        let pub_res = session
            .apply_module_mutations_with_cancel([mutation], &CancellationToken::new())
            .expect("warm edit");
        let total_ms = t0.elapsed().as_secs_f64() * 1000.0;
        #[cfg(feature = "perf-observability")]
        drop(_perf_guard);
        eprintln!("\n=== {label} total_ms={total_ms:.2} ===");
        #[cfg(feature = "perf-observability")]
        {
            let report = recorder.report();
            let mut by_phase: BTreeMap<String, (usize, u64)> = BTreeMap::new();
            for span in &report.spans {
                let entry = by_phase.entry(format!("{:?}", span.phase)).or_default();
                entry.0 += 1;
                entry.1 += span.duration_ns;
            }
            let mut rows: Vec<_> = by_phase.into_iter().collect();
            rows.sort_by(|a, b| b.1.1.cmp(&a.1.1));
            for (phase, (count, ns)) in rows.into_iter().take(25) {
                let ms = ns as f64 / 1_000_000.0;
                if ms >= 0.5 {
                    eprintln!("  phase {:<48} count={:<4} ms={:.2}", phase, count, ms);
                }
            }
        }
        let mut by_kind: BTreeMap<&'static str, usize> = BTreeMap::new();
        for key in pub_res.recomputed_queries.iter() {
            let name = match key {
                telos_semantic::db::QueryKey::ParsedModule(_) => "ParsedModule",
                telos_semantic::db::QueryKey::UnlinkedInterface(_) => "UnlinkedInterface",
                telos_semantic::db::QueryKey::LinkedInterface(_) => "LinkedInterface",
                telos_semantic::db::QueryKey::SourceStructure(_) => "SourceStructure",
                telos_semantic::db::QueryKey::DeclarationShell(_) => "DeclarationShell",
                telos_semantic::db::QueryKey::DeclarationSurface(_) => "DeclarationSurface",
                telos_semantic::db::QueryKey::HierarchyEdge(_) => "HierarchyEdge",
                telos_semantic::db::QueryKey::CallableDefinition(_) => "CallableDefinition",
                telos_semantic::db::QueryKey::CallableDeclarationContract(_) => "CallableDeclarationContract",
                telos_semantic::db::QueryKey::CallableSignature(_) => "CallableSignature",
                telos_semantic::db::QueryKey::FieldSignature(_) => "FieldSignature",
                telos_semantic::db::QueryKey::CallableBody(_) => "CallableBody",
                telos_semantic::db::QueryKey::ConformanceDispatch(_) => "ConformanceDispatch",
                telos_semantic::db::QueryKey::GenericConformance(_) => "GenericConformance",
                telos_semantic::db::QueryKey::TraitHeader(_) => "TraitHeader",
                telos_semantic::db::QueryKey::TraitSurface(_) => "TraitSurface",
                telos_semantic::db::QueryKey::AdvisoryModule(_) => "AdvisoryModule",
                telos_semantic::db::QueryKey::AdvisoryCallable(_) => "AdvisoryCallable",
                telos_semantic::db::QueryKey::SourceFormalAttachment(_) => "SourceFormalAttachment",
                telos_semantic::db::QueryKey::ModuleDiagnostics(_) => "ModuleDiagnostics",
                telos_semantic::db::QueryKey::StaticConstant(_) => "StaticConstant",
                telos_semantic::db::QueryKey::StaticDefinition(_) => "StaticDefinition",
                _ => "Other",
            };
            *by_kind.entry(name).or_default() += 1;
        }
        eprintln!("  recomputed_queries={} by_kind={by_kind:?}", pub_res.recomputed_queries.len());
        eprintln!("  stats={:?}", pub_res.stats);
    };

    // Warm-up edit
    run_profiled(&mut session, "warmup_comment", &cli_path, 2, format!("{cli_orig}\n// warmup\n"));
    // Measured comment-only edit
    run_profiled(&mut session, "comment_only_cli", &cli_path, 3, format!("{cli_orig}\n// probe comment 3\n"));
    // Measured method-body edit in command.telos
    let needle = "validateCommandName(self.name, context)";
    let cmd_edit = cmd_orig.replacen(needle, &format!("let probe1 = 1\n    {needle}"), 1);
    assert_ne!(cmd_edit, cmd_orig, "needle must match in command.telos");
    run_profiled(&mut session, "method_body_command", &cmd_path, 4, cmd_edit);
    let cmd_edit_2 = cmd_orig.replacen(needle, &format!("let probe2 = 2\n    {needle}"), 1);
    run_profiled(&mut session, "method_body_command_2", &cmd_path, 5, cmd_edit_2);
    // Measured span-shifting comment edit before `class Cli<+T>` in cli.telos
    let cli_needle = "class Cli<+T> {";
    let cli_shift_edit = cli_orig.replacen(cli_needle, &format!("// span shift probe\n{cli_needle}"), 1);
    assert_ne!(cli_shift_edit, cli_orig, "cli_needle must match in cli.telos");
    run_profiled(&mut session, "span_shift_comment_cli", &cli_path, 6, cli_shift_edit);
}
