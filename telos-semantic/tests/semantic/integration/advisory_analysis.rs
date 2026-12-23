use std::collections::BTreeMap;
use std::sync::Arc;

use telos_common::selector::Selector;
use telos_modules::identity::{ModuleComponent, ModulePath, SyntheticProjectIdAllocator};
use telos_modules::interface::{InterfaceBuilder, LinkedModuleInterface, UnlinkedModuleInterface};
use telos_modules::linker::{LinkedModule, LinkedProgram, ModuleBindingLayout};
use telos_modules::metadata::ModuleMetadata;
use telos_modules::source::ModuleKind;
use telos_modules::stabilization::ResolverGeneration;
use telos_modules::topology::ModuleTopology;
use telos_semantic::advisory::{AdvisoryAgreement, AdvisoryModuleProduct, AdvisoryProductStatus, AdvisoryWorkspace, compare_expression};
use telos_semantic::checker::BindingConsistency;
use telos_semantic::checker::analysis::{AnalysisStatus, CallableAnalysisStatus, ExpressionAnalysis};
use telos_semantic::identity::{CallableId, DeclarationId, DispatchSide, SourceOwner, SourceSiteId, SourceSiteLocalId};
use telos_semantic::request::SemanticProductRequest;
use telos_semantic::session::SemanticWorkspaceSession;
use telos_semantic::source::ParsedModuleUnit;
use telos_semantic::workspace::SemanticWorkspaceInput;
use telos_semantic::{AdvisoryConfidence, AdvisoryFact, AdvisoryOrigin, FormalFactRef, FormalFactStatus, ModuleId, ValueShape};

fn module_id() -> ModuleId {
    let mut projects = SyntheticProjectIdAllocator;
    ModuleId::synthetic(
        projects.allocate(),
        ModulePath::from_components(vec![ModuleComponent::from_identifier("main").unwrap()]),
    )
}

fn input(module: ModuleId, source: &str, generation: u64) -> SemanticWorkspaceInput {
    let parsed = telos_ast::parse(source, 0);
    assert!(parsed.errors.is_empty(), "parser errors: {:?}", parsed.errors);
    let linked_module = LinkedModule {
        interface: LinkedModuleInterface {
            module: module.clone(),
            kind: ModuleKind::Module,
            routes: crate::route_fixture::getter_routes(telos_modules::authority::ModuleAuthorityMap::Source(BTreeMap::new())),
            metadata: ModuleMetadata::default(),
        },
        bindings: ModuleBindingLayout::default(),
        linked_reads: Vec::new(),
        runtime_dependencies: Vec::new(),
    };
    let linked = Arc::new(LinkedProgram {
        universe: Arc::new(telos_modules::project::ProjectUniverse::new()),
        modules: telos_modules::authority::ModuleAuthorityMap::Source(BTreeMap::from([(module.clone(), linked_module)])),
        graphs: telos_modules::graph::ModuleGraphs::default(),
        entry: module.clone(),
        initialization_order: vec![module.clone()],
    });
    let unit = Arc::new(ParsedModuleUnit::new(
        module.clone(),
        ModuleKind::Module,
        None,
        Arc::from(source),
        Arc::new(parsed.program),
    ));
    SemanticWorkspaceInput::new(linked, BTreeMap::from([(module, unit)]), generation)
}

fn module_function_input(module: ModuleId, source: &str, generation: u64) -> SemanticWorkspaceInput {
    let mut workspace_input = input(module.clone(), source, generation);
    let empty_interface = UnlinkedModuleInterface {
        id: module.clone(),
        kind: ModuleKind::Module,
        declarations: Default::default(),
        routes: Default::default(),
        route_patterns: Vec::new(),
        imports: Vec::new(),
        exposed_children: Default::default(),
        metadata: ModuleMetadata::default(),
    };
    let interfaces = BTreeMap::from([(module.clone(), empty_interface.clone())]);
    workspace_input = workspace_input.with_interfaces(
        interfaces
            .clone()
            .into_iter()
            .map(|(module, interface)| (module, Arc::new(interface)))
            .collect(),
    );
    workspace_input.topology = Some(Arc::new(ModuleTopology::from_parts(
        ResolverGeneration(workspace_input.generation),
        &workspace_input.linked.universe,
        &interfaces,
        &BTreeMap::new(),
    )));
    workspace_input
}

#[test]
fn snapshot_publishes_formal_source_and_advisory_products_together() {
    let module = module_id();
    let source = "class Box { value() -> Int { return 1 } }\nlet top = 1\n";
    let mut session = SemanticWorkspaceSession::new();
    let update = session.update(input(module.clone(), source, 1)).expect("semantic test update should succeed");
    assert!(!update.snapshot.has_errors(), "diagnostics: {:?}", update.snapshot.diagnostics);

    assert!(!update.snapshot.formal_projection().is_empty());
    assert_eq!(
        update
            .snapshot
            .formal_fact_at(&module, source.find('1').expect("formal literal offset"))
            .map(|site| site.status),
        Some(FormalFactStatus::Ready)
    );
    assert!(update.snapshot.source_index().module(&module).is_some());
    assert!(update.snapshot.source_index().modules().any(|(module, _)| module.project.is_universe()));
    assert!(update.snapshot.advisory().is_complete());

    let top_binding = update
        .snapshot
        .source_index()
        .module(&module)
        .unwrap()
        .structure
        .bindings
        .values()
        .find(|binding| binding.name.as_ref() == "top")
        .unwrap();
    assert_eq!(
        update.snapshot.advisory().binding(&top_binding.declaration_site).map(|fact| &fact.shape),
        Some(&ValueShape::Instance(telos_semantic::core_surface::universe_declaration(
            telos_native_meta::UniverseKey::Int
        )))
    );
    let site_view = update.snapshot.semantic_site_at(&module, top_binding.declaration_range.start);
    assert_eq!(site_view.source_site.as_ref(), Some(&top_binding.declaration_site));
    assert!(site_view.advisory.is_some());

    let callable = CallableId::new(
        DeclarationId::new(module.clone(), "Box".into()),
        Selector::method("value", []).unwrap(),
        DispatchSide::Instance,
    );
    let summary = update.snapshot.advisory().callable(&callable).expect("advisory callable summary");
    assert_eq!(summary.status, AdvisoryProductStatus::Complete);
    assert_eq!(
        summary.return_fact.shape,
        ValueShape::Instance(telos_semantic::core_surface::universe_declaration(telos_native_meta::UniverseKey::Int))
    );
    assert_eq!(update.snapshot.id().workspace(), session.workspace());
}

#[test]
fn module_function_body_products_complete_aggregate_products_without_losing_other_facts() {
    let module = module_id();
    let source = "fn pi() -> Int { 1 }\nfn current() -> Module { module }\nlet top = 1\n";
    let mut session = SemanticWorkspaceSession::new();
    let update = session
        .update(module_function_input(module.clone(), source, 1))
        .expect("semantic test update should succeed");

    let main = CallableId::new(
        DeclarationId::new(module.clone(), "<main>".into()),
        Selector::getter("<main>").unwrap(),
        DispatchSide::Instance,
    );
    let main_analysis = update.snapshot.callable_analyses.get(&main).expect("synthetic module body analysis");
    let module_function = update.snapshot.module_function_tables[&module]
        .by_selector(&Selector::method("pi", []).unwrap())
        .and_then(|route| route.callable())
        .expect("module function callable");
    let function_analysis = update.snapshot.callable_analyses.get(module_function).expect("module function body analysis");
    assert_eq!(
        function_analysis.status,
        CallableAnalysisStatus::Complete,
        "diagnostics: {:?}",
        function_analysis.diagnostics
    );

    let current_callable = update.snapshot.module_function_tables[&module]
        .by_selector(&Selector::method("current", []).unwrap())
        .and_then(|route| route.callable())
        .expect("current-module callable");
    let current_analysis = update.snapshot.callable_analyses.get(current_callable).expect("current-module body analysis");
    let module_expression_offset = source.find("module }").expect("module expression offset");
    let module_expression = current_analysis
        .expressions
        .values()
        .find(|expression| expression.range.start == module_expression_offset)
        .expect("module expression analysis");
    assert_eq!(
        module_expression.denotation,
        Some(telos_semantic::types::denotation::SemanticDenotation::ModuleDescriptor(module.clone()))
    );
    assert_eq!(main_analysis.status, CallableAnalysisStatus::Complete);

    let advisory_module = update.snapshot.advisory().module(&module).expect("advisory module product");
    assert_eq!(advisory_module.status, AdvisoryProductStatus::Complete);
    assert!(update.snapshot.advisory().is_complete());
    assert!(matches!(update.snapshot.status, telos_semantic::snapshot::SnapshotStatus::Complete));
    let module_functions = update.snapshot.module_function_tables.get(&module).expect("module function selector table");
    let pi = module_functions
        .by_selector(&Selector::method("pi", []).unwrap())
        .expect("zero-argument method selector");
    assert_eq!(
        pi.callable().unwrap().owner,
        telos_semantic::identity::CallableOwnerId::Declaration(telos_semantic::identity::module_behavior_declaration(module.clone()))
    );

    let top_literal = source.rfind('1').expect("top-level initializer literal");
    assert_eq!(
        update.snapshot.formal_fact_at(&module, top_literal).map(|site| site.status),
        Some(FormalFactStatus::Ready),
    );
    let top_binding = update
        .snapshot
        .source_index()
        .module(&module)
        .unwrap()
        .structure
        .bindings
        .values()
        .find(|binding| binding.name.as_ref() == "top")
        .expect("top-level binding source");
    assert!(update.snapshot.advisory().binding(&top_binding.declaration_site).is_some());
}

#[test]
fn module_function_snapshot_refreshes_body_metadata_and_invalidates_changed_selectors_or_bases() {
    let module = module_id();
    let mut session = SemanticWorkspaceSession::new();
    let first = session
        .update(module_function_input(module.clone(), "fn parse(_ value: Int) -> Int { value }\n", 1))
        .expect("initial function collection should succeed");
    let first_table = first.snapshot.module_function_tables.get(&module).unwrap().clone();
    let first_selector = Selector::method("parse", [telos_common::selector::SelectorSlot::Positional]).unwrap();
    let first_callable = first_table.by_selector(&first_selector).unwrap().callable().unwrap().clone();

    let body_edit_source = "fn parse(_ value: Int) -> Int { value + 1 }\n";
    let body_edit = session
        .update(module_function_input(module.clone(), body_edit_source, 2))
        .expect("body-only update should succeed");
    let body_edit_table = body_edit.snapshot.module_function_tables.get(&module).unwrap();
    assert_eq!(body_edit_table.by_selector(&first_selector).unwrap().callable(), Some(&first_callable));
    assert_ne!(
        body_edit_table.by_selector(&first_selector).unwrap().source_range,
        first_table.by_selector(&first_selector).unwrap().source_range
    );
    assert!(
        !Arc::ptr_eq(body_edit_table, &first_table),
        "changed source offsets must refresh declaration metadata"
    );

    let selector_edit = session
        .update(module_function_input(
            module.clone(),
            "fn parse(_ value: Int, mode: Bool) -> Int { value }\n",
            3,
        ))
        .expect("selector update should succeed");
    let selector_table = selector_edit.snapshot.module_function_tables.get(&module).unwrap();
    let changed_selector = Selector::method(
        "parse",
        [
            telos_common::selector::SelectorSlot::Positional,
            telos_common::selector::SelectorSlot::Label("mode".into()),
        ],
    )
    .unwrap();
    assert!(selector_table.by_selector(&first_selector).is_none());
    assert!(selector_table.by_selector(&changed_selector).is_some());

    let coexistence = session
        .update(module_function_input(
            module.clone(),
            "fn parse(_ value: Int) -> Int { value }\nlet parse = 1\n",
            4,
        ))
        .expect("same base with disjoint selectors should succeed");
    let parse_base = telos_common::selector::SelectorBase::Named("parse".into());
    assert_eq!(coexistence.snapshot.module_function_tables[&module].by_base(&parse_base).unwrap().len(), 2);
    assert!(!coexistence.snapshot.diagnostics.get(&module).is_some_and(|diags| {
        diags
            .iter()
            .any(|diagnostic| diagnostic.code == telos_semantic::DiagnosticCode::DeclarationDuplicateSelector)
    }));
}

fn module_function_signature(
    snapshot: &telos_semantic::snapshot::SemanticSnapshot,
    callable: &CallableId,
) -> Option<telos_semantic::signature::CallableSemanticSignature> {
    snapshot.callable_signatures.get(callable).cloned()
}

fn module_function_callable(snapshot: &telos_semantic::snapshot::SemanticSnapshot, module: &ModuleId, selector: &Selector) -> Option<CallableId> {
    snapshot
        .module_function_tables
        .get(module)?
        .by_selector(selector)
        .and_then(|declaration| declaration.callable().cloned())
}

#[test]
fn module_function_getter_and_zero_argument_method_publish_distinct_signatures() {
    let module = module_id();
    let mut session = SemanticWorkspaceSession::new();
    let update = session
        .update(module_function_input(module.clone(), "fn pi -> Int { 1 }\nfn pi() -> Int { 2 }\n", 1))
        .expect("module function signature update should succeed");

    let getter_selector = Selector::getter("pi").unwrap();
    let method_selector = Selector::method("pi", []).unwrap();
    let getter = module_function_callable(&update.snapshot, &module, &getter_selector).expect("getter callable");
    let method = module_function_callable(&update.snapshot, &module, &method_selector).expect("method callable");
    assert_ne!(getter, method, "getter and zero-argument method are distinct callables");

    let getter_signature = module_function_signature(&update.snapshot, &getter).expect("getter canonical signature");
    let method_signature = module_function_signature(&update.snapshot, &method).expect("method canonical signature");
    assert_eq!(getter_signature.selector, getter_selector);
    assert_eq!(method_signature.selector, method_selector);
    for signature in [&getter_signature, &method_signature] {
        assert_eq!(signature.side, DispatchSide::Instance);
        assert_eq!(signature.owner, telos_semantic::identity::module_behavior_declaration(module.clone()));
        assert_eq!(signature.parameter_count(), 0);
    }

    assert!(
        update
            .snapshot
            .callable_analyses
            .get(&getter)
            .is_some_and(|analysis| analysis.status.is_complete())
    );
    assert!(
        update
            .snapshot
            .callable_analyses
            .get(&method)
            .is_some_and(|analysis| analysis.status.is_complete())
    );
    let advisory_module = update.snapshot.advisory().module(&module).expect("advisory module product");
    assert_eq!(advisory_module.status, AdvisoryProductStatus::Complete);
    assert!(update.snapshot.advisory().is_complete());
}

#[test]
fn module_function_overload_family_publishes_each_exact_selector() {
    let module = module_id();
    let mut session = SemanticWorkspaceSession::new();
    let update = session
        .update(module_function_input(
            module.clone(),
            "fn parse(_ value: Int) -> Int { value }\nfn parse(_ value: Int, mode: Bool) -> Int { value }\n",
            1,
        ))
        .expect("overload signature update should succeed");

    let one_argument = Selector::method("parse", [telos_common::selector::SelectorSlot::Positional]).unwrap();
    let two_arguments = Selector::method(
        "parse",
        [
            telos_common::selector::SelectorSlot::Positional,
            telos_common::selector::SelectorSlot::Label("mode".into()),
        ],
    )
    .unwrap();
    for (selector, arity) in [(one_argument, 1), (two_arguments, 2)] {
        let callable = module_function_callable(&update.snapshot, &module, &selector).expect("overload callable");
        let signature = module_function_signature(&update.snapshot, &callable).expect("overload canonical signature");
        assert_eq!(signature.selector, selector);
        assert_eq!(signature.parameter_count(), arity);
        assert!(signature.parameters.iter().all(|parameter| parameter.local_name.as_ref() != "self"));
    }
}

#[test]
fn module_function_duplicate_exact_selector_publishes_no_signature_while_others_publish() {
    let module = module_id();
    let mut session = SemanticWorkspaceSession::new();
    let update = session
        .update(module_function_input(
            module.clone(),
            "fn parse(_ value: Int) -> Int { value }\nfn parse(_ value: Bool) -> Bool { value }\nfn pi -> Int { 1 }\n",
            1,
        ))
        .expect("duplicate selector update should produce diagnostics");

    let duplicate = Selector::method("parse", [telos_common::selector::SelectorSlot::Positional]).unwrap();
    assert!(update.snapshot.module_function_tables[&module].by_selector(&duplicate).is_none());
    let duplicate_callable = CallableId::new(
        telos_semantic::identity::module_behavior_declaration(module.clone()),
        duplicate,
        DispatchSide::Instance,
    );
    assert!(module_function_signature(&update.snapshot, &duplicate_callable).is_none());

    let getter = module_function_callable(&update.snapshot, &module, &Selector::getter("pi").unwrap()).expect("unrelated getter callable");
    assert!(module_function_signature(&update.snapshot, &getter).is_some());
}

#[test]
fn module_function_signature_identity_ignores_bodies_and_tracks_contract_edits() {
    let module = module_id();
    let selector = Selector::method("parse", [telos_common::selector::SelectorSlot::Positional]).unwrap();
    let mut session = SemanticWorkspaceSession::new();
    let first = session
        .update(module_function_input(module.clone(), "fn parse(_ value: Int) -> Int { value }\n", 1))
        .expect("initial signature update should succeed");
    let callable = module_function_callable(&first.snapshot, &module, &selector).expect("initial callable");
    let first_signature = module_function_signature(&first.snapshot, &callable).expect("initial signature");

    let body = session
        .update(module_function_input(module.clone(), "fn parse(_ value: Int) -> Int { value + 1 }\n", 2))
        .expect("body-only update should succeed");
    assert_eq!(module_function_callable(&body.snapshot, &module, &selector), Some(callable.clone()));
    let body_signature = module_function_signature(&body.snapshot, &callable).expect("signature after body edit");
    assert_eq!(body_signature.parameters[0].declared_type, first_signature.parameters[0].declared_type);
    assert_eq!(body_signature.declared_return, first_signature.declared_return);
    assert_eq!(body_signature.selector, first_signature.selector);

    let annotation = session
        .update(module_function_input(module.clone(), "fn parse(_ value: Bool) -> Int { 1 }\n", 3))
        .expect("parameter annotation update should succeed");
    assert_eq!(module_function_callable(&annotation.snapshot, &module, &selector), Some(callable.clone()));
    let annotation_signature = module_function_signature(&annotation.snapshot, &callable).expect("signature after annotation edit");
    assert_ne!(annotation_signature.parameters[0].declared_type, first_signature.parameters[0].declared_type);

    let selector_edit = session
        .update(module_function_input(
            module.clone(),
            "fn parse(_ value: Int, mode: Bool) -> Int { value }\n",
            4,
        ))
        .expect("selector update should succeed");
    assert!(
        module_function_signature(&selector_edit.snapshot, &callable).is_none(),
        "old selector identity must be retired"
    );
    let new_selector = Selector::method(
        "parse",
        [
            telos_common::selector::SelectorSlot::Positional,
            telos_common::selector::SelectorSlot::Label("mode".into()),
        ],
    )
    .unwrap();
    let new_callable = module_function_callable(&selector_edit.snapshot, &module, &new_selector).expect("new selector callable");
    assert!(module_function_signature(&selector_edit.snapshot, &new_callable).is_some());
}

#[test]
fn module_function_interface_extraction_accepts_declarations_without_exporting_them() {
    let module = module_id();
    let parsed = telos_ast::parse("fn pi() -> Int { 1 }\n", 0);
    assert!(parsed.errors.is_empty(), "parser errors: {:?}", parsed.errors);

    let interface = InterfaceBuilder::build(module, ModuleKind::Module, &parsed.program).expect("module function declaration is accepted");
    assert!(interface.routes.is_empty());
    assert!(interface.route_patterns.is_empty());
}

#[test]
fn module_function_unqualified_call_resolves_exact_selector() {
    let module = module_id();
    let source = "fn helper(_ x: Int) -> Int { x + 1 }\nfn compute(_ y: Int) -> Int { helper(y) }\n";
    let mut session = SemanticWorkspaceSession::new();
    let update = session
        .update(module_function_input(module.clone(), source, 1))
        .expect("unqualified call resolution update should succeed");
    assert!(!update.snapshot.has_errors(), "diagnostics: {:?}", update.snapshot.diagnostics);

    let compute_selector = Selector::method("compute", [telos_common::selector::SelectorSlot::Positional]).unwrap();
    let compute_callable = CallableId::new(
        telos_semantic::identity::module_behavior_declaration(module.clone()),
        compute_selector,
        DispatchSide::Instance,
    );
    let analysis = update.snapshot.callable_analyses.get(&compute_callable).expect("compute callable analysis");
    assert_eq!(analysis.status, CallableAnalysisStatus::Complete);
}

#[test]
fn module_function_unqualified_explicit_generics_preserve_selected_callable() {
    let module = module_id();
    let source = "fn identity<T>(_ x: T) -> T { x }\nfn index<I: Int>() -> Int { I }\nfn compute() -> Int { identity<Int>(index<-1>()) }\n";
    let mut session = SemanticWorkspaceSession::new();
    let update = session
        .update(module_function_input(module.clone(), source, 1))
        .expect("explicit generic module call");
    assert!(!update.snapshot.has_errors(), "diagnostics: {:?}", update.snapshot.diagnostics);
    let selector = Selector::method("compute", []).unwrap();
    let callable = CallableId::new(
        telos_semantic::identity::module_behavior_declaration(module.clone()),
        selector,
        DispatchSide::Instance,
    );
    let body = update.snapshot.callable_analyses.get(&callable).expect("compute analysis");
    let selected = body
        .expressions
        .values()
        .find_map(|expr| {
            expr.callable
                .as_ref()
                .filter(|id| id.selector.base == telos_common::selector::SelectorBase::Named("identity".into()))
        })
        .expect("selected module generic");
    assert_eq!(selected.owner.module(), &module);
    assert!(
        body.expressions.values().any(|expr| expr
            .callable
            .as_ref()
            .is_some_and(|id| id.selector.base == telos_common::selector::SelectorBase::Named("index".into()))),
        "static value generic call must retain its callable identity"
    );
    assert_eq!(body.status, CallableAnalysisStatus::Complete);
}

#[test]
fn runtime_minimal_skips_advisory_publication() {
    let module = module_id();
    let source = "class Box { value() -> Int { return 1 } }\nlet top = 1\n";
    let mut session = SemanticWorkspaceSession::new().with_product_request(SemanticProductRequest::runtime_minimal());
    let update = session
        .update(input(module.clone(), source, 1))
        .expect("runtime-minimal semantic update should succeed");

    assert!(!update.snapshot.has_errors(), "diagnostics: {:?}", update.snapshot.diagnostics);
    assert!(!update.snapshot.formal_projection().is_empty());
    assert!(update.snapshot.source_index().module(&module).is_some());
    assert_eq!(update.snapshot.source_index().len(), 1);
    assert!(update.snapshot.source_index().modules().all(|(module, _)| !module.project.is_universe()));
    assert_eq!(update.snapshot.formal_projection().module_count(), 1);
    assert_eq!(update.stats.source_indexes_recomputed, 1);
    assert_eq!(update.effects.source_index_changed.len(), 1);
    assert!(update.effects.source_index_changed.contains(&module));
    assert_eq!(update.effects.formal_changed.len(), 1);
    assert!(update.effects.formal_changed.contains(&module));
    assert!(update.snapshot.advisory().modules.is_empty());
    assert!(update.snapshot.advisory().callables.is_empty());
    assert_eq!(update.stats.advisory_sources_recomputed, 0);
    assert_eq!(update.stats.advisory_callables_recomputed, 0);
    assert!(update.effects.advisory_changed.is_empty());
}

#[test]
fn product_request_selects_presentation_and_source_semantic_coverage() {
    let module = module_id();
    let source = "class Box { value() -> Int { return 1 } }\n";
    let mut full_session = SemanticWorkspaceSession::new();

    let full = full_session
        .update(input(module.clone(), source, 1))
        .expect("full semantic update should succeed");
    assert!(full.snapshot.source_index().modules().any(|(module, _)| module.project.is_universe()));
    assert!(!full.snapshot.presentation_sources.is_empty());
    assert!(!full.snapshot.advisory().modules.is_empty());

    let mut compiler_image_session = SemanticWorkspaceSession::new().with_product_request(SemanticProductRequest::canonical_compiler_image());
    let minimal = compiler_image_session
        .update(input(module.clone(), source, 2))
        .expect("compiler-image semantic update should succeed");
    assert_eq!(minimal.snapshot.source_index().len(), 1);
    assert_eq!(minimal.snapshot.formal_projection().module_count(), 1);
    assert!(minimal.snapshot.presentation_sources.is_empty());
    assert!(minimal.snapshot.advisory().modules.is_empty());
    assert!(minimal.snapshot.advisory().callables.is_empty());
    assert_eq!(minimal.stats.advisory_sources_recomputed, 0);
    assert_eq!(minimal.stats.advisory_callables_recomputed, 0);
    assert!(minimal.effects.advisory_changed.is_empty());
}

#[test]
fn top_level_expression_sites_are_indexed_for_advisory_queries() {
    let module = module_id();
    let source = "class Product { init Self() { } }\nconst result = Product()\n";
    let mut session = SemanticWorkspaceSession::new();
    let update = session.update(input(module.clone(), source, 1)).expect("semantic test update should succeed");

    let offset = source.rfind("Product()").expect("constructor expression") + "Product".len();
    let site = update
        .snapshot
        .source_index()
        .expression_site_at(&module, offset)
        .expect("top-level AST expression site");
    assert!(matches!(&site.id.owner, SourceOwner::Module(owner) if owner == &module));
    assert!(site.range.contains(offset));
    assert!(update.snapshot.advisory().expression(&site.id).is_some());
}

#[test]
fn formal_projection_preserves_causal_invalidity_and_binding_contracts() {
    let module = module_id();
    let source = "class Probe { Self.run() -> Unit { let x: Int = 42\nlet y: Missing = 42\n } }\n";
    let mut session = SemanticWorkspaceSession::new();
    let update = session.update(input(module.clone(), source, 1)).expect("semantic test update should succeed");
    assert!(update.snapshot.has_errors(), "fixture must retain its semantic error");
    assert!(
        update.snapshot.sources.contains_key(&module),
        "semantic errors must not drop source publication"
    );
    assert!(update.snapshot.diagnostics.get(&module).is_some_and(|diagnostics| !diagnostics.is_empty()));
    assert!(!update.snapshot.formal_projection().is_empty(), "semantic errors must not drop formal products");
    assert!(
        update.snapshot.source_index().module(&module).is_some(),
        "semantic errors must not drop source index"
    );
    assert!(
        update.snapshot.advisory().module(&module).is_some(),
        "semantic errors must not drop advisory products"
    );
    let callable = CallableId::new(
        DeclarationId::new(module.clone(), "Probe".into()),
        Selector::method("run", []).unwrap(),
        DispatchSide::Class,
    );
    let analysis = update.snapshot.callable_analyses.get(&callable).expect("run analysis");
    let x = analysis.bindings.values().find(|binding| binding.name == "x").expect("x binding");
    let x_site = update
        .snapshot
        .formal_projection()
        .get(&FormalFactRef::Binding {
            callable: callable.clone(),
            binding: x.binding,
        })
        .expect("x formal projection");
    let x_contract = x_site.contract.as_ref().expect("x contract projection");
    assert_eq!(x_contract.consistency, BindingConsistency::Validated);
    assert_eq!(x_site.causal_invalidity, telos_semantic::checker::CausalInvalidity::Clean);

    let y = analysis.bindings.values().find(|binding| binding.name == "y").expect("y binding");
    let y_site = update
        .snapshot
        .formal_projection()
        .get(&FormalFactRef::Binding { callable, binding: y.binding })
        .expect("y formal projection");
    assert!(matches!(y_site.causal_invalidity, telos_semantic::checker::CausalInvalidity::One(_)));
    assert!(y_site.contract.is_some(), "formal projection must retain annotation relation metadata");
}

#[test]
fn local_binding_and_expression_attachments_are_published() {
    let module = module_id();
    let source = "class CellNum { init Self(_ raw: Int) { let copy = raw\ncopy } }\nlet value = CellNum(1)\n";
    let mut session = SemanticWorkspaceSession::new();
    let update = session.update(input(module.clone(), source, 1)).expect("semantic test update should succeed");

    assert!(
        update.snapshot.source_index().incidents().is_empty(),
        "valid local binding must attach without incidents"
    );
    let attachments = &update.snapshot.source_index().module(&module).expect("source module").attachments;
    assert!(!attachments.is_empty(), "formal callable attachment should still publish");
    assert!(attachments.values().any(|attachment| !attachment.expression_sites.is_empty()));
}

#[test]
fn advisory_query_distinguishes_missing_coverage_from_published_unknown() {
    let site = SourceSiteId {
        owner: SourceOwner::Module(ModuleId::universe_root()),
        local: SourceSiteLocalId(1),
    };
    let unknown = AdvisoryFact::unknown().derive(AdvisoryConfidence::Heuristic, AdvisoryOrigin::Syntax(site.clone()));
    let shard = AdvisoryModuleProduct::new(
        ModuleId::universe_root(),
        BTreeMap::from([(site.clone(), unknown.clone())]),
        BTreeMap::new(),
        BTreeMap::new(),
        BTreeMap::new(),
        BTreeMap::new(),
        AdvisoryProductStatus::Complete,
    );
    let workspace = AdvisoryWorkspace::from_parts(
        BTreeMap::from([(ModuleId::universe_root(), Arc::new(shard))]),
        BTreeMap::new(),
        AdvisoryProductStatus::Complete,
    );

    assert_eq!(workspace.expression(&site), Some(&unknown));
    let missing = SourceSiteId {
        owner: SourceOwner::Module(ModuleId::universe_root()),
        local: SourceSiteLocalId(2),
    };
    assert!(workspace.expression(&missing).is_none());
    assert_eq!(workspace.expression_or_unknown(&missing), AdvisoryFact::unknown());
}

#[test]
fn unchanged_advisory_shards_and_callable_summaries_are_reused() {
    let module = module_id();
    let source = "class Box { value() -> Int { return 1 } }\n";
    let mut session = SemanticWorkspaceSession::new();
    let first = session.update(input(module.clone(), source, 1)).expect("semantic test update should succeed");
    let second = session.update(input(module.clone(), source, 2)).expect("semantic test update should succeed");

    let shard1 = first.snapshot.advisory().module(&module).unwrap();
    let shard2 = second.snapshot.advisory().module(&module).unwrap();
    assert!(Arc::ptr_eq(shard1, shard2));
    let source1 = first.snapshot.source_index().module_arc(&module).unwrap();
    let source2 = second.snapshot.source_index().module_arc(&module).unwrap();
    assert!(Arc::ptr_eq(&source1, &source2));

    let callable = CallableId::new(
        DeclarationId::new(module, "Box".into()),
        Selector::method("value", []).unwrap(),
        DispatchSide::Instance,
    );
    let summary1 = first.snapshot.advisory().callables.get(&callable).unwrap();
    let summary2 = second.snapshot.advisory().callables.get(&callable).unwrap();
    assert!(Arc::ptr_eq(summary1, summary2));
}

#[test]
fn advisory_disagreement_is_unknown_for_all_non_ready_formal_states() {
    let mut session = SemanticWorkspaceSession::new();
    let update = session
        .update(input(module_id(), "let value = 1\n", 1))
        .expect("semantic test update should succeed");
    let int = update
        .snapshot
        .declarations
        .form(&telos_semantic::core_surface::universe_declaration(telos_native_meta::UniverseKey::Int))
        .expect("Int declaration");
    let expression_id = telos_semantic::identity::ExpressionId::new(telos_semantic::identity::BodyId(1), telos_semantic::identity::LocalExpressionId(1));
    let advisory = AdvisoryFact::new(
        ValueShape::Instance(telos_semantic::core_surface::universe_declaration(telos_native_meta::UniverseKey::String)),
        AdvisoryConfidence::Exact,
    );
    let statuses = [
        AnalysisStatus::Invalid(telos_semantic::identity::DiagnosticCauseId(1)),
        AnalysisStatus::Suppressed(telos_semantic::checker::SuppressionCause::One(telos_semantic::identity::DiagnosticCauseId(2))),
        AnalysisStatus::Blocked(telos_semantic::BlockReason::RecursiveFixpoint),
        AnalysisStatus::DynamicBoundary(telos_semantic::DynamicReason::RuntimeReflection),
        AnalysisStatus::Cancelled,
    ];

    for status in statuses {
        let formal = ExpressionAnalysis::ready(
            expression_id,
            telos_common::range::SourceRange { start: 0, end: 1 },
            telos_semantic::types::evidence::TypeKnowledge::established(int, telos_semantic::types::evidence::EvidenceOrigin::Syntax),
        )
        .with_status(status);
        assert_eq!(
            compare_expression(&update.snapshot.store, &formal, &advisory),
            AdvisoryAgreement::Unknown,
            "non-ready formal state must not become comparable advisory evidence"
        );
    }

    for knowledge in [
        telos_semantic::types::evidence::TypeKnowledge::Unknown(telos_semantic::types::evidence::UnknownReason::NoTypeEvidence),
        telos_semantic::types::evidence::TypeKnowledge::Dynamic(telos_semantic::types::evidence::DynamicReason::ExplicitEscape),
    ] {
        let formal = ExpressionAnalysis::ready(expression_id, telos_common::range::SourceRange { start: 0, end: 1 }, knowledge);
        assert_eq!(
            compare_expression(&update.snapshot.store, &formal, &advisory),
            AdvisoryAgreement::Unknown,
            "non-concrete formal knowledge must not become comparable advisory evidence"
        );
    }
}

#[test]
fn advisory_disagreement_keeps_ready_formal_product_unchanged() {
    let module = module_id();
    let source = "class Probe { Self.run() -> Unit { let value: Int = 1 } }\n";
    let mut session = SemanticWorkspaceSession::new();
    let update = session.update(input(module.clone(), source, 1)).expect("semantic test update should succeed");
    let callable = update
        .snapshot
        .callable_analyses
        .keys()
        .find(|callable| callable.try_declaration_owner().is_some_and(|owner| owner.name.as_ref() == "Probe"))
        .cloned()
        .expect("Probe callable");
    let analysis = update.snapshot.callable_analyses.get(&callable).expect("formal analysis");
    let expression = analysis.expressions.values().next().expect("expression product");
    let before = expression.clone();
    let advisory = AdvisoryFact::new(
        ValueShape::Instance(telos_semantic::core_surface::universe_declaration(telos_native_meta::UniverseKey::String)),
        AdvisoryConfidence::Exact,
    );
    let relation = compare_expression(&update.snapshot.store, expression, &advisory);
    assert!(matches!(relation, AdvisoryAgreement::Incomparable | AdvisoryAgreement::Unknown));
    assert_eq!(expression, &before, "advisory disagreement must not mutate formal expression product");
}

#[test]
fn advisory_block_literal_publishes_local_target_shape() {
    let module = module_id();
    let source = "class Probe {\n  run() -> Dynamic {\n    let block: (Int) -> Int = |x| { x + 1 }\n    block\n  }\n}\n";
    let mut session = SemanticWorkspaceSession::new();
    let update = session.update(input(module.clone(), source, 1)).expect("semantic test update should succeed");
    assert!(!update.snapshot.has_errors(), "diagnostics: {:?}", update.snapshot.diagnostics);

    let block_offset = source.find("|x|").expect("block literal source");
    let site = update
        .snapshot
        .source_index
        .expression_site_at(&module, block_offset)
        .expect("canonical block expression site");
    let fact = update.snapshot.advisory().expression(&site.id).expect("block advisory fact");
    assert_eq!(fact.shape, ValueShape::BlockSite(site.id.clone()), "fact={fact:#?}");
    assert_eq!(fact.confidence, AdvisoryConfidence::Exact);
}

#[test]
fn advisory_higher_order_call_publishes_propagated_block_target() {
    let module = module_id();
    let source = "class Service {\n  init Self() { }\n  apply(_ f: (Int) -> Int) -> Int { f.call(1) }\n}\nclass Probe {\n  run() -> Int { Service().apply(|x| { x + 1 }) }\n}\n";
    let mut session = SemanticWorkspaceSession::new();
    let update = session.update(input(module.clone(), source, 1)).expect("semantic test update should succeed");
    assert!(!update.snapshot.has_errors(), "diagnostics: {:?}", update.snapshot.diagnostics);

    let block_offset = source.find("|x|").expect("block literal source");
    let block_site = update
        .snapshot
        .source_index
        .expression_site_at(&module, block_offset)
        .expect("canonical block expression site");
    let call_offset = source.find(".call").expect("higher-order call source") + 1;
    let call_site = update
        .snapshot
        .source_index
        .expression_site_at(&module, call_offset)
        .expect("canonical higher-order call expression site");
    let target = update
        .snapshot
        .advisory()
        .higher_order_call(&call_site.id)
        .expect("published higher-order call target");
    assert_eq!(target.shape, ValueShape::BlockSite(block_site.id.clone()), "target={target:#?}");
}

#[test]
fn advisory_higher_order_call_joins_two_block_targets_deterministically() {
    let module = module_id();
    let source = "class Service {\n  init Self() { }\n  apply(_ f: (Int) -> Int) -> Int { f.call(1) }\n}\nclass Probe {\n  run() -> Int {\n    let first: (Int) -> Int = |x| { x + 1 }\n    let second: (Int) -> Int = |x| { x + 2 }\n    Service().apply(first)\n    Service().apply(second)\n  }\n}\n";
    let mut session = SemanticWorkspaceSession::new();
    let update = session.update(input(module.clone(), source, 1)).expect("semantic test update should succeed");
    assert!(!update.snapshot.has_errors(), "diagnostics: {:?}", update.snapshot.diagnostics);

    let first_site = update
        .snapshot
        .source_index
        .expression_site_at(&module, source.find("|x| { x + 1 }").expect("first block"))
        .expect("first block site");
    let second_site = update
        .snapshot
        .source_index
        .expression_site_at(&module, source.find("|x| { x + 2 }").expect("second block"))
        .expect("second block site");
    let call_site = update
        .snapshot
        .source_index
        .expression_site_at(&module, source.find(".call").expect("higher-order call") + 1)
        .expect("higher-order call site");
    let target = update.snapshot.advisory().higher_order_call(&call_site.id).expect("finite block-target set");
    assert_eq!(
        target.shape,
        ValueShape::bounded_union([ValueShape::BlockSite(first_site.id.clone()), ValueShape::BlockSite(second_site.id.clone()),])
    );
}

#[test]
fn advisory_higher_order_call_union_overflow_falls_back_to_unknown() {
    let module = module_id();
    let source = "class Service {\n  init Self() { }\n  apply(_ f: (Int) -> Int) -> Int { f.call(1) }\n}\nclass Probe {\n  run() -> Int {\n    Service().apply(|x| { x + 1 })\n    Service().apply(|x| { x + 2 })\n    Service().apply(|x| { x + 3 })\n    Service().apply(|x| { x + 4 })\n    Service().apply(|x| { x + 5 })\n    Service().apply(|x| { x + 6 })\n    Service().apply(|x| { x + 7 })\n    Service().apply(|x| { x + 8 })\n    Service().apply(|x| { x + 9 })\n  }\n}\n";
    let mut session = SemanticWorkspaceSession::new();
    let update = session.update(input(module.clone(), source, 1)).expect("semantic test update should succeed");
    assert!(!update.snapshot.has_errors(), "diagnostics: {:?}", update.snapshot.diagnostics);

    let service = DeclarationId::new(module.clone(), "Service".into());
    let apply = CallableId::new(
        service,
        Selector::method("apply", [telos_common::selector::SelectorSlot::Positional]).unwrap(),
        DispatchSide::Instance,
    );
    let summary = update.snapshot.advisory().callable(&apply).expect("Service.apply advisory summary");
    assert_eq!(summary.parameters[0].1.shape, ValueShape::Unknown, "summary={summary:#?}");

    let call_site = update
        .snapshot
        .source_index
        .expression_site_at(&module, source.find(".call").expect("higher-order call") + 1)
        .expect("higher-order call site");
    assert!(
        update.snapshot.advisory().higher_order_call(&call_site.id).is_none(),
        "unknown target sets must retain ordinary Function.call without HOF admission"
    );
}

#[test]
fn advisory_parameter_transfer_reaches_tail_return_product() {
    let module = module_id();
    let source = "class Product { init Self() { } }\nclass Service { init Self() { } consume(_ value: Dynamic) -> Dynamic { value } }\nclass Probe { run() -> Dynamic { Service().consume(Product()) } }\n";
    let mut session = SemanticWorkspaceSession::new();
    let update = session.update(input(module.clone(), source, 1)).expect("semantic test update should succeed");
    assert!(!update.snapshot.has_errors(), "diagnostics: {:?}", update.snapshot.diagnostics);

    let callable = CallableId::new(
        DeclarationId::new(module.clone(), "Service".into()),
        Selector::method("consume", [telos_common::selector::SelectorSlot::Positional]).unwrap(),
        DispatchSide::Instance,
    );
    let product = DeclarationId::new(module, "Product".into());
    let summary = update.snapshot.advisory().callable(&callable).expect("consume advisory summary");
    assert!(!summary.parameters.is_empty(), "summary={summary:#?}");
    assert_eq!(summary.parameters[0].1.shape, ValueShape::Instance(product.clone()));
    assert_eq!(summary.return_fact.shape, ValueShape::Instance(product));
}

#[test]
fn advisory_parameter_transfer_converges_through_forwarding_callable() {
    let module = module_id();
    let source = "class Product { init Self() { } }\nclass Relay { init Self() { } sink(_ value: Dynamic) -> Dynamic { value } forward(_ value: Dynamic) -> Dynamic { sink(value) } }\nclass Probe { run() -> Dynamic { Relay().forward(Product()) } }\n";
    let mut session = SemanticWorkspaceSession::new();
    let update = session.update(input(module.clone(), source, 1)).expect("semantic test update should succeed");
    assert!(!update.snapshot.has_errors(), "diagnostics: {:?}", update.snapshot.diagnostics);

    let product = DeclarationId::new(module.clone(), "Product".into());
    let relay = DeclarationId::new(module, "Relay".into());
    for name in ["sink", "forward"] {
        let callable = CallableId::new(
            relay.clone(),
            Selector::method(name, [telos_common::selector::SelectorSlot::Positional]).unwrap(),
            DispatchSide::Instance,
        );
        let summary = update.snapshot.advisory().callable(&callable).expect("relay advisory summary");
        assert_eq!(summary.parameters[0].1.shape, ValueShape::Instance(product.clone()));
        assert_eq!(summary.return_fact.shape, ValueShape::Instance(product.clone()));
    }
}

#[test]
fn compiler_surfaces_publish_source_member_visibility() {
    let module = module_id();
    let source =
        "class Base {\n  init Self() { }\n  private hide() -> Unit { }\n  protected guarded() -> Unit { }\n  open() -> Unit { }\n  _field: Int = 1\n}\n";
    let mut session = SemanticWorkspaceSession::new();
    let update = session.update(input(module.clone(), source, 1)).expect("semantic test update should succeed");
    assert!(!update.snapshot.has_errors(), "diagnostics: {:?}", update.snapshot.diagnostics);

    let declaration = DeclarationId::new(module, "Base".into());
    let surface = update.snapshot.surfaces.get(&declaration).expect("Base surface");
    for (name, expected) in [
        ("hide", telos_semantic::MemberVisibility::Private),
        ("guarded", telos_semantic::MemberVisibility::Protected),
        ("open", telos_semantic::MemberVisibility::Public),
    ] {
        let selector = Selector::method(name, []).unwrap();
        assert_eq!(surface.instance.callable_visibility.get(&selector).copied(), Some(expected), "{name}");
    }
    assert_eq!(
        surface.instance.field_visibility.get("_field").copied(),
        Some(telos_semantic::MemberVisibility::Public)
    );
}
