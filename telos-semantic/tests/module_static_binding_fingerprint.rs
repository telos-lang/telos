use std::sync::Arc;
use telos_ast::ast::{Pattern, Statement};
use telos_common::range::SourceRange;
use telos_common::selector::Selector;
use telos_modules::identity::{ModuleComponent, ModulePath, ResolvedProjectId};
use telos_modules::linker::SymbolId;
use telos_semantic::checker::analysis::{BindingAnalysisIndex, BindingState, BodyExitFacts, CallableAnalysis, CallableAnalysisStatus, FlowStateSummary};
use telos_semantic::checker::flow::graph::FlowGraph;
use telos_semantic::db::fingerprint::module_static_binding_input_fingerprint;
use telos_semantic::db::query::query_module_static_bindings;
use telos_semantic::db::{ProductFingerprint, QueryOutcome, SemanticDb};
use telos_semantic::dispatch::DispatchSide;
use telos_semantic::explain::ExplanationArena;
use telos_semantic::identity::{BindingId, CallableId, DeclarationId, ExplanationId, ModuleId};
use telos_semantic::module_bindings::ModuleStaticBindingIndex;
use telos_semantic::signature::ReturnContractValidation;
use telos_semantic::types::evidence::{TypeKnowledge, UnknownReason};

fn module() -> ModuleId {
    ModuleId::resolved(
        ResolvedProjectId::from_raw(1),
        ModulePath::from_components(vec![ModuleComponent::from_identifier("bindings").expect("valid module component")]),
    )
}

fn module_bindings_with_explanation(explanation: Option<ExplanationId>) -> Arc<ModuleStaticBindingIndex> {
    module_bindings_with_knowledge(explanation, TypeKnowledge::Unknown(UnknownReason::NoTypeEvidence))
}

fn module_bindings_with_knowledge(explanation: Option<ExplanationId>, knowledge: TypeKnowledge) -> Arc<ModuleStaticBindingIndex> {
    let source = "let value = 1";
    let parsed = telos_ast::parse(source, 0);
    assert!(parsed.errors.is_empty(), "module binding fixture must parse: {:?}", parsed.errors);
    let binding_range = parsed
        .program
        .statements
        .iter()
        .find_map(|statement| match statement {
            Statement::Let(binding) => match &binding.pattern {
                Pattern::Name { range, .. } => Some(*range),
                _ => None,
            },
            _ => None,
        })
        .expect("top-level name binding");
    let module = module();
    let callable = CallableId::new(
        DeclarationId::new(module.clone(), "<main>".into()),
        Selector::getter("<main>").expect("module initializer selector"),
        DispatchSide::Instance,
    );
    let binding = BindingId(0);
    let mut state = BindingState::new(binding, "value", binding_range, None, knowledge, false);
    state.explanation = explanation;
    let mut bindings = BindingAnalysisIndex::default();
    bindings.insert_source(binding, state).expect("unique source binding");
    let analysis = CallableAnalysis {
        type_tests: Default::default(),
        existential_coercions: Default::default(),
        unreachable_statements: Default::default(),
        callable,
        body_range: SourceRange { start: 0, end: source.len() },
        body_source_owner: None,
        expressions: Default::default(),
        bindings,
        checked_case_result_bindings: std::sync::Arc::new(Default::default()),
        binding_origins: Default::default(),
        for_iteration_lanes: Arc::new(Default::default()),
        positional_expansions: Arc::new(Default::default()),
        known_invalid_positional_expansions: Arc::new(Default::default()),
        sequence_literals: Arc::new(Default::default()),
        tuple_constructions: Arc::new(Default::default()),
        associated_resolutions: Arc::new(Default::default()),
        callable_reference_resolutions: Arc::new(Default::default()),
        family_applications: Arc::new(Default::default()),
        match_resolutions: Arc::new(Default::default()),
        pattern_site_resolutions: Arc::new(Default::default()),
        match_test_resolutions: Arc::new(Default::default()),
        proof_predicates: Default::default(),
        static_applications: Default::default(),
        local_proof_graph: Arc::new(Default::default()),
        flow_graph: Arc::new(FlowGraph::default()),
        entry_flow: FlowStateSummary::default(),
        exits: BodyExitFacts::default(),
        return_validation: ReturnContractValidation::NotApplicable,
        diagnostics: Arc::from([]),
        internal_incidents: Arc::from([]),
        explanations: Arc::new(ExplanationArena::default()),
        return_explanation: None,
        dependencies: Arc::from([]),
        semantic_dependencies: Arc::from([]),
        constructor_super_initializer: None,
        dependency_fingerprint: ProductFingerprint::new(0),
        status: CallableAnalysisStatus::Complete,
        observed_import_phases: Arc::new(telos_semantic::checker::analysis_map::AnalysisMap::new()),
    };

    Arc::new(ModuleStaticBindingIndex::from_module_analysis(&module, &parsed.program, &analysis))
}

#[test]
fn module_static_binding_fingerprint_and_query_refresh_include_explanation() {
    let store = telos_semantic::types::store::TypeStore::new();
    let first = module_bindings_with_explanation(None);
    let second = module_bindings_with_explanation(Some(ExplanationId(3)));

    assert_ne!(
        module_static_binding_input_fingerprint(&first, &store),
        module_static_binding_input_fingerprint(&second, &store),
        "owner-local explanation changes are module-binding query inputs"
    );

    let mut db = SemanticDb::new();
    let first = match query_module_static_bindings(&mut db, first, &store) {
        QueryOutcome::Ready(product) => product,
        outcome => panic!("first module binding query was not ready: {outcome:?}"),
    };
    let second = match query_module_static_bindings(&mut db, second, &store) {
        QueryOutcome::Ready(product) => product,
        outcome => panic!("second module binding query was not ready: {outcome:?}"),
    };
    let symbol = SymbolId {
        module: module(),
        name: "value".into(),
    };

    assert_eq!(first.get(&symbol).expect("first binding").state.explanation, None);
    assert_eq!(second.get(&symbol).expect("refreshed binding").state.explanation, Some(ExplanationId(3)));
    assert!(
        !Arc::ptr_eq(&first, &second),
        "changed explanation must replace the cached module binding product"
    );
}

#[test]
fn persisted_contract_fingerprints_ignore_native_type_allocation() {
    use telos_semantic::db::fingerprint::{
        declaration_surface_input_fingerprint, declaration_surface_product_fingerprint, trait_header_input_fingerprint, trait_header_product_fingerprint,
        trait_surface_input_fingerprint, trait_surface_product_fingerprint,
    };
    use telos_semantic::diagnostic::SemanticSourceSpan;
    use telos_semantic::dispatch::CallableSignature;
    use telos_semantic::surface::DeclarationSurface;
    use telos_semantic::traits::{AssociatedTypeRequirementId, TraitAssociatedTypeRequirement, TraitHeader, TraitSurface};
    use telos_semantic::types::evidence::EvidenceOrigin;
    use telos_semantic::types::id::KindId;
    use telos_semantic::types::parameter::{GenericConstraint, GenericSignature, TypeParameterData, TypeParameterOwner, TypeTerm};
    use telos_semantic::types::store::TypeStore;

    let build = |shifted: bool| {
        let mut store = TypeStore::new();
        let owner = DeclarationId::new(module(), "Owner".into());
        let parameter_owner = TypeParameterOwner::Declaration(owner.clone());
        if shifted {
            store.nominal(DeclarationId::new(module(), "Noise".into()));
            store.intern_type_parameter(TypeParameterData::new(
                TypeParameterOwner::Declaration(DeclarationId::new(module(), "Unused".into())),
                0,
                "U",
                KindId::TYPE,
            ));
        }
        let parameter = store.intern_type_parameter(TypeParameterData::new(parameter_owner.clone(), 0, "T", KindId::TYPE));
        let parameter_type = store.parameter_form(parameter);
        let value_type = store.nominal(DeclarationId::new(module(), "Value".into()));
        let (left, right) = if shifted {
            (value_type, parameter_type)
        } else {
            (parameter_type, value_type)
        };
        let generics = GenericSignature::with_constraints(
            parameter_owner,
            Box::new([parameter]),
            Box::new([GenericConstraint::Equivalent {
                left: TypeTerm::Canonical(left),
                right: TypeTerm::Canonical(right),
            }]),
        );
        let mut surface = DeclarationSurface::new(Some(owner.clone()));
        let knowledge = TypeKnowledge::assumed(value_type, EvidenceOrigin::DeveloperAnnotation);
        surface.add_field(DispatchSide::Instance, "value", knowledge.clone());
        let mut callable = CallableSignature::new(Selector::getter("value").unwrap(), Vec::new(), knowledge.clone());
        callable.generics = Some(generics.clone());
        surface.add_callable(DispatchSide::Instance, callable);
        let header = TraitHeader {
            declaration: owner,
            generic_signature: Some(generics),
            source: SemanticSourceSpan {
                module: module(),
                range: SourceRange { start: 0, end: 1 },
            },
        };
        let mut trait_surface = TraitSurface::new(header.declaration.clone(), header.generic_signature.clone());
        let requirement = AssociatedTypeRequirementId::new(header.declaration.clone(), 0);
        trait_surface.associated_types.insert(
            requirement.clone(),
            TraitAssociatedTypeRequirement {
                requirement,
                name: "Shape".into(),
                domain: telos_semantic::types::type_member::TypeMemberDomain::ValueType(value_type),
                source: header.source.clone(),
            },
        );
        (store, surface, header, trait_surface, module_bindings_with_knowledge(None, knowledge))
    };
    let (left_store, left, left_header, left_trait, left_bindings) = build(false);
    let (right_store, right, right_header, right_trait, right_bindings) = build(true);
    assert_eq!(
        declaration_surface_input_fingerprint(&left, &left_store),
        declaration_surface_input_fingerprint(&right, &right_store)
    );
    assert_eq!(
        declaration_surface_product_fingerprint(&left, &left_store),
        declaration_surface_product_fingerprint(&right, &right_store)
    );
    assert_eq!(
        trait_header_input_fingerprint(&left_header, &left_store),
        trait_header_input_fingerprint(&right_header, &right_store)
    );
    assert_eq!(
        trait_header_product_fingerprint(&left_header, &left_store),
        trait_header_product_fingerprint(&right_header, &right_store)
    );
    assert_eq!(
        trait_surface_input_fingerprint(&left_trait, &left_store),
        trait_surface_input_fingerprint(&right_trait, &right_store)
    );
    assert_eq!(
        trait_surface_product_fingerprint(&left_trait, &left_store),
        trait_surface_product_fingerprint(&right_trait, &right_store)
    );
    assert_eq!(left_bindings.input_fingerprint(&left_store), right_bindings.input_fingerprint(&right_store));
    assert_eq!(left_bindings.product_fingerprint(&left_store), right_bindings.product_fingerprint(&right_store));
    let different = module_bindings_with_knowledge(None, TypeKnowledge::assumed(left_store.never(), EvidenceOrigin::DeveloperAnnotation));
    assert_ne!(left_bindings.product_fingerprint(&left_store), different.product_fingerprint(&left_store));
}
