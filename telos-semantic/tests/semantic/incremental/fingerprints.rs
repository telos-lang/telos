use std::collections::BTreeMap;
use std::sync::Arc;
use telos_ast::parse;
use telos_common::modifier::ImplementationKind;
use telos_common::range::SourceRange;
use telos_common::selector::{Selector, SelectorBase};
use telos_modules::{
    InterfaceBuilder, ModuleComponent, ModuleId, ModuleKind, ModuleLinker, ModulePath, ProjectUniverse, ResolvedProjectId, UnlinkedModuleInterface,
};
use telos_native_meta::{EffectSpec, NativeLifecycleSpec, RaisesSpec, ReturnFlowSpec};
use telos_semantic::AssociatedMemberId;
use telos_semantic::checker::BindingConsistency;
use telos_semantic::checker::analysis::{
    AnalysisStatus, BindingState, BodyExitFacts, CallableAnalysis, CallableAnalysisStatus, ExpressionAnalysis, FlowBindingSummary, FlowStateSummary,
};
use telos_semantic::checker::associated::{
    AssociatedResolution, AssociatedResolutionKind, BehavioralFamilySpec, BoundBehavioralMember, CallableReferenceResolution, CallableReferenceResolutionKind,
    FamilyApplicationCandidate, FamilyApplicationKind, FamilyApplicationResolution, FamilyApplicationSelection,
};
use telos_semantic::checker::flow::graph::{FlowGraph, FlowNodeKind};
use telos_semantic::checker::incident::{InternalSemanticIncident, InternalSemanticIncidentDetails, InternalSemanticIncidentKind};
use telos_semantic::db::ProductFingerprint;
use telos_semantic::db::fingerprint::{
    callable_body_product_fingerprint, callable_signature_input_fingerprint, callable_signature_product_fingerprint, checked_static_body_product_fingerprint,
    declaration_shell_input_fingerprint, declaration_shell_product_fingerprint, declaration_surface_input_fingerprint, declaration_surface_product_fingerprint,
    declaration_surface_source_input_fingerprint, field_signature_input_fingerprint, field_signature_product_fingerprint, linked_interface_input_fingerprint,
    linked_interface_product_fingerprint, module_diagnostics_product_fingerprint, semantic_component_product_fingerprint, trait_surface_input_fingerprint,
    trait_surface_product_fingerprint, unlinked_interface_input_fingerprint, unlinked_interface_product_fingerprint,
};
use telos_semantic::declarations::{DeclarationTypeInfo, GenericSupertypeTemplate};
use telos_semantic::diagnostic::{DiagnosticCode, SemanticDiagnostic, SemanticSourceSpan};
use telos_semantic::dispatch::{CallableSemanticKind, CallableSignature, DispatchSide};
use telos_semantic::explain::{ExplanationArena, ExplanationStep};
use telos_semantic::identity::{
    AssociatedFamilyId, BindingId, BodyId, CallableId, DeclarationId, DiagnosticCauseId, ExpressionId, InternalSemanticIncidentId, InvocationTargetId,
    LocalExpressionId,
};
use telos_semantic::signature::CallableSemanticSignature;
use telos_semantic::source::ParsedModuleUnit;
use telos_semantic::surface::DeclarationSurface;
use telos_semantic::types::denotation::SemanticDenotation;
use telos_semantic::types::evidence::{EvidenceOrigin, EvidenceStatus, TypeKnowledge};
use telos_semantic::types::family::{FamilyMemberTypeKind, FamilyOperationShape};
use telos_semantic::types::id::{KindId, TypeId, TypeParameterId};
use telos_semantic::types::parameter::{GenericConstraint, GenericSignature, TypeParameterOwner, TypeTerm};
use telos_semantic::types::store::TypeStore;

fn module(name: &str) -> ModuleId {
    ModuleId {
        project: ResolvedProjectId::from_raw(1).into(),
        path: ModulePath::from_components(vec![ModuleComponent::from_identifier(name).expect("valid module component")]),
    }
}

fn declaration(name: &str) -> DeclarationId {
    DeclarationId::new(ModuleId::universe_root(), name.into())
}

fn declaration_shell() -> DeclarationTypeInfo {
    DeclarationTypeInfo {
        declaration: declaration("Shell"),
        form: TypeId(1),
        class_object_type: Some(TypeId(2)),
        kind: KindId::TYPE,
        binding: telos_semantic::declarations::DeclarationTypeBinding::ordinary(),
        generic_binder_header: None,
        generic_signature: None,
        supertype_template: None,
    }
}

fn build_interface(id: ModuleId, source: &str) -> UnlinkedModuleInterface {
    let parsed = parse(source, 0);
    assert!(parsed.errors.is_empty(), "parse errors: {:?}", parsed.errors);
    InterfaceBuilder::build(id, ModuleKind::Module, &parsed.program).expect("interface builds")
}

fn source_surface_fingerprint(source: &str) -> telos_semantic::db::InputFingerprint {
    let module = module("surface_input");
    let parsed = parse(source, 0);
    assert!(parsed.errors.is_empty(), "parse errors: {:?}", parsed.errors);
    let program = Arc::new(parsed.program);
    let declaration = DeclarationId::new(module.clone(), "Api".into());
    let unit = ParsedModuleUnit::new(module, ModuleKind::Module, None, Arc::from(source), program);
    let class_def = unit
        .program
        .statements
        .iter()
        .find_map(|statement| match statement {
            telos_ast::ast::Statement::Class(class_def) => Some(class_def),
            _ => None,
        })
        .expect("class declaration");
    declaration_surface_source_input_fingerprint(&unit, &declaration, class_def)
}

fn semantic_signature() -> CallableSemanticSignature {
    let owner = declaration("Owner");
    let selector = Selector::method("value", vec![]).expect("selector");
    let callable = CallableId::new(owner.clone(), selector.clone(), DispatchSide::Instance);
    CallableSemanticSignature {
        static_call_contract: telos_semantic::signature::StaticCallContract::RuntimeOrdinary,
        callable,
        owner,
        side: DispatchSide::Instance,
        selector,
        generics: None,
        parameters: Box::new([]),
        declared_return: telos_semantic::DeclaredTypeFact::known(TypeTerm::Canonical(TypeId(1)), telos_semantic::DeclaredTypeBasis::SourceAnnotation),
        return_validation: telos_semantic::ReturnContractValidation::Unchecked,
        inferred_return: None,
        source: Some(SemanticSourceSpan::new(ModuleId::universe_root(), SourceRange { start: 10, end: 20 })),
        implementation: ImplementationKind::Telos,
        native_id: None,
        effects: EffectSpec::Unknown,
        raises: RaisesSpec::Unknown,
        flow: ReturnFlowSpec::Value,
        lifecycle: NativeLifecycleSpec::UNKNOWN,
        is_final: false,
        is_intrinsic: false,
    }
}

fn callable_analysis() -> CallableAnalysis {
    let callable = CallableId::new(declaration("Owner"), Selector::getter("value").expect("selector"), DispatchSide::Instance);
    CallableAnalysis {
        type_tests: Default::default(),
        existential_coercions: Default::default(),
        unreachable_statements: Default::default(),
        callable,
        body_source_owner: None,
        body_range: SourceRange { start: 0, end: 20 },
        expressions: BTreeMap::new().into(),
        bindings: BTreeMap::new().into(),
        checked_case_result_bindings: Arc::new(Default::default()),
        binding_origins: BTreeMap::new().into(),
        for_iteration_lanes: Arc::new(BTreeMap::new().into()),
        positional_expansions: Arc::new(BTreeMap::new().into()),
        known_invalid_positional_expansions: Arc::new(BTreeMap::new().into()),
        sequence_literals: Arc::new(BTreeMap::new().into()),
        tuple_constructions: Arc::new(BTreeMap::new().into()),
        associated_resolutions: Arc::new(BTreeMap::new().into()),
        callable_reference_resolutions: Arc::new(BTreeMap::new().into()),
        family_applications: Arc::new(BTreeMap::new().into()),
        match_resolutions: Arc::new(BTreeMap::new().into()),
        pattern_site_resolutions: Arc::new(Default::default()),
        proof_predicates: Default::default(),
        static_applications: Default::default(),
        local_proof_graph: Arc::new(Default::default()),
        flow_graph: Arc::new(FlowGraph::default()),
        entry_flow: FlowStateSummary::default(),
        exits: BodyExitFacts::default(),
        return_validation: telos_semantic::ReturnContractValidation::NotApplicable,
        diagnostics: Arc::from([]),
        internal_incidents: Arc::from([]),
        explanations: Arc::new(ExplanationArena::default()),
        return_explanation: None,
        dependencies: Arc::from([]),
        semantic_dependencies: Arc::from([]),
        constructor_super_initializer: None,
        dependency_fingerprint: ProductFingerprint::new(0),
        status: CallableAnalysisStatus::Complete,
        observed_import_phases: Arc::new(Default::default()),
    }
}

fn fingerprint_test_expression() -> ExpressionId {
    ExpressionId::new(BodyId(1), LocalExpressionId(1))
}

fn fingerprint_test_target(name: &str) -> InvocationTargetId {
    let callable = CallableId::new(declaration(name), Selector::getter("call").expect("selector"), DispatchSide::Instance);
    InvocationTargetId::Behavioral(callable)
}

fn fingerprint_test_member() -> AssociatedMemberId {
    AssociatedMemberId::DataConstructor(telos_semantic::identity::DataConstructorId::new(declaration("Member")))
}

fn fingerprint_test_associated_resolution(kind: AssociatedResolutionKind) -> AssociatedResolution {
    AssociatedResolution {
        owner_form: TypeId(1),
        lookup_owner: declaration("Owner"),
        family: None,
        kind,
    }
}

fn fingerprint_test_exact_callable(target: InvocationTargetId) -> AssociatedResolution {
    fingerprint_test_associated_resolution(AssociatedResolutionKind::ExactCallable {
        member: fingerprint_test_member(),
        target,
        callable_type: TypeId(2),
    })
}

fn fingerprint_test_static_family_application(target: InvocationTargetId) -> FamilyApplicationResolution {
    FamilyApplicationResolution {
        family_type: TypeId(1),
        kind: FamilyApplicationKind::Associated,
        selector: None,
        selection: FamilyApplicationSelection::Static {
            operation: FamilyOperationShape::getter(),
            target: Some(target),
            callable_type: TypeId(2),
            result_type: TypeId(3),
        },
    }
}

fn fingerprint_test_dynamic_family_application(target: InvocationTargetId) -> FamilyApplicationResolution {
    FamilyApplicationResolution {
        family_type: TypeId(1),
        kind: FamilyApplicationKind::Associated,
        selector: None,
        selection: FamilyApplicationSelection::Dynamic {
            candidates: vec![FamilyApplicationCandidate {
                operation: FamilyOperationShape::getter(),
                target: Some(target),
                callable_type: TypeId(2),
            }]
            .into_boxed_slice(),
            result_type: Some(TypeId(3)),
        },
    }
}

fn fingerprint_test_bound_family(family_type: TypeId, spec: BehavioralFamilySpec, callable_type: TypeId) -> CallableAnalysis {
    let mut analysis = callable_analysis();
    let member = BoundBehavioralMember {
        operation: FamilyOperationShape::getter(),
        member_kind: FamilyMemberTypeKind::Callable,
        target: fingerprint_test_target("BoundMember"),
        callable_type,
        conditional: None,
        conditional_capability: None,
        trait_dispatch: None,
    };
    Arc::make_mut(&mut analysis.callable_reference_resolutions)
        .insert_source(
            fingerprint_test_expression(),
            CallableReferenceResolution {
                kind: CallableReferenceResolutionKind::BoundFamily {
                    family_type,
                    spec,
                    members: vec![member].into_boxed_slice(),
                },
            },
        )
        .expect("source analysis map");
    analysis
}

#[test]
fn callable_internal_failure_fingerprint_ignores_local_incident_id() {
    let mut left = callable_analysis();
    let mut right = callable_analysis();
    let left_incident = InternalSemanticIncident {
        id: InternalSemanticIncidentId(3),
        kind: InternalSemanticIncidentKind::FlowInvariantViolation,
        module: ModuleId::universe_root(),
        callable: Some(left.callable.clone()),
        expression: None,
        range: None,
        details: InternalSemanticIncidentDetails::DivergentMutability {
            binding: telos_semantic::identity::BindingId(7),
            left: true,
            right: false,
        },
    };
    let mut right_incident = left_incident.clone();
    right_incident.id = InternalSemanticIncidentId(9);
    left.status = CallableAnalysisStatus::InternalFailure(left_incident.id);
    right.status = CallableAnalysisStatus::InternalFailure(right_incident.id);
    left.internal_incidents = Arc::from(vec![left_incident].into_boxed_slice());
    right.internal_incidents = Arc::from(vec![right_incident].into_boxed_slice());

    assert_eq!(
        callable_body_product_fingerprint(&left, &telos_semantic::types::store::TypeStore::new()),
        callable_body_product_fingerprint(&right, &telos_semantic::types::store::TypeStore::new())
    );

    let mut changed = right.clone();
    let mut changed_incidents = changed.internal_incidents.to_vec();
    changed_incidents[0].details = InternalSemanticIncidentDetails::DivergentMutability {
        binding: telos_semantic::identity::BindingId(7),
        left: false,
        right: true,
    };
    changed.internal_incidents = Arc::from(changed_incidents.into_boxed_slice());
    assert_ne!(
        callable_body_product_fingerprint(&left, &telos_semantic::types::store::TypeStore::new()),
        callable_body_product_fingerprint(&changed, &telos_semantic::types::store::TypeStore::new())
    );
}

#[test]
fn unlinked_interface_product_changes_when_local_declarations_change() {
    let id = module("surface");
    let foo = build_interface(id.clone(), "class Foo {}\n");
    let bar = build_interface(id, "class Bar {}\n");

    assert_ne!(unlinked_interface_product_fingerprint(&foo), unlinked_interface_product_fingerprint(&bar));
}

#[test]
fn unlinked_interface_product_changes_when_metadata_value_changes() {
    let id = module("metadata");
    let one = build_interface(id.clone(), "@!doc(\"one\")\nclass Foo {}\n");
    let two = build_interface(id, "@!doc(\"two\")\nclass Foo {}\n");

    assert_ne!(unlinked_interface_product_fingerprint(&one), unlinked_interface_product_fingerprint(&two));
}

#[test]
fn unlinked_interface_product_ignores_range_only_source_movement() {
    let id = module("ranges");
    let compact = build_interface(id.clone(), "import dep\nclass Foo {}\nexport Foo\n");
    let shifted = build_interface(id, "\n\nimport dep\n\nclass Foo {}\nexport Foo\n");

    assert_eq!(
        unlinked_interface_product_fingerprint(&compact),
        unlinked_interface_product_fingerprint(&shifted)
    );
    assert_ne!(unlinked_interface_input_fingerprint(&compact), unlinked_interface_input_fingerprint(&shifted));
}

#[test]
fn linked_interface_product_ignores_range_only_source_movement_but_input_tracks_it() {
    let id = module("linked_ranges");
    let compact = build_interface(id.clone(), "class Foo {}\nexport Foo\n");
    let shifted = build_interface(id.clone(), "\n\nclass Foo {}\n\nexport Foo\n");
    let universe = Arc::new(ProjectUniverse::new());
    let linked_compact = ModuleLinker::new(universe.clone(), BTreeMap::from([(id.clone(), compact)]))
        .link(id.clone(), &BTreeMap::new())
        .expect("compact link");
    let linked_shifted = ModuleLinker::new(universe, BTreeMap::from([(id.clone(), shifted)]))
        .link(id.clone(), &BTreeMap::new())
        .expect("shifted link");
    let compact_interface = &linked_compact.modules[&id].interface;
    let shifted_interface = &linked_shifted.modules[&id].interface;

    assert_eq!(
        linked_interface_product_fingerprint(compact_interface),
        linked_interface_product_fingerprint(shifted_interface)
    );
    assert_ne!(
        linked_interface_input_fingerprint(compact_interface),
        linked_interface_input_fingerprint(shifted_interface)
    );
}

#[test]
fn linked_interface_product_includes_metadata_semantics() {
    let id = module("linked_metadata");
    let one = build_interface(id.clone(), "@!doc(\"one\")\nclass Foo {}\nexport Foo\n");
    let two = build_interface(id.clone(), "@!doc(\"two\")\nclass Foo {}\nexport Foo\n");
    let universe = Arc::new(ProjectUniverse::new());
    let linked_one = ModuleLinker::new(universe.clone(), BTreeMap::from([(id.clone(), one)]))
        .link(id.clone(), &BTreeMap::new())
        .expect("first link");
    let linked_two = ModuleLinker::new(universe, BTreeMap::from([(id.clone(), two)]))
        .link(id.clone(), &BTreeMap::new())
        .expect("second link");

    assert_ne!(
        linked_interface_product_fingerprint(&linked_one.modules[&id].interface),
        linked_interface_product_fingerprint(&linked_two.modules[&id].interface)
    );
}

#[test]
fn declaration_shell_product_changes_when_kind_changes() {
    let store = TypeStore::new();
    let left = declaration_shell();
    let mut right = left.clone();
    right.kind = KindId::RECORD_ROW;

    assert_ne!(
        declaration_shell_input_fingerprint(&left, &store),
        declaration_shell_input_fingerprint(&right, &store)
    );
    assert_ne!(
        declaration_shell_product_fingerprint(&left, &store),
        declaration_shell_product_fingerprint(&right, &store)
    );
}

#[test]
fn declaration_shell_fingerprint_tracks_class_object_presence() {
    let mut store = TypeStore::new();
    let owner = declaration("ClasslessShell");
    let mut classed = declaration_shell();
    classed.declaration = owner.clone();
    classed.form = store.nominal_form(owner.clone(), KindId::TYPE);
    classed.class_object_type = Some(store.class_object_type(owner));

    let mut classless = classed.clone();
    classless.class_object_type = None;

    assert_ne!(
        declaration_shell_input_fingerprint(&classed, &store),
        declaration_shell_input_fingerprint(&classless, &store),
        "class and classless declaration headers must not share an input fingerprint"
    );
    assert_ne!(
        declaration_shell_product_fingerprint(&classed, &store),
        declaration_shell_product_fingerprint(&classless, &store),
        "class and classless declaration products have different runtime projections"
    );
}

#[test]
fn declaration_shell_fingerprint_tracks_intrinsic_application_and_runtime_owner() {
    use telos_semantic::declarations::{DeclarationSemanticForm, IntrinsicRuntimeOwner, IntrinsicTypeApplication};

    let store = TypeStore::new();
    let ordinary = declaration_shell();
    let mut intrinsic = ordinary.clone();
    intrinsic.binding.semantic_form = DeclarationSemanticForm::Intrinsic(IntrinsicTypeApplication::Tuple);
    assert_ne!(
        declaration_shell_input_fingerprint(&ordinary, &store),
        declaration_shell_input_fingerprint(&intrinsic, &store)
    );
    assert_ne!(
        declaration_shell_product_fingerprint(&ordinary, &store),
        declaration_shell_product_fingerprint(&intrinsic, &store)
    );

    intrinsic.binding.runtime_owner = Some(IntrinsicRuntimeOwner::Tuple);
    assert_ne!(
        declaration_shell_input_fingerprint(&ordinary, &store),
        declaration_shell_input_fingerprint(&intrinsic, &store)
    );
    assert_ne!(
        declaration_shell_product_fingerprint(&ordinary, &store),
        declaration_shell_product_fingerprint(&intrinsic, &store)
    );
}

#[test]
fn declaration_shell_product_uses_stable_marker_when_generic_metadata_is_absent() {
    let store = TypeStore::new();
    let mut left = declaration_shell();
    left.generic_signature = Some(GenericSignature::new(
        TypeParameterOwner::Declaration(left.declaration.clone()),
        Box::new([TypeParameterId(1)]),
    ));
    let mut right = left.clone();
    right.generic_signature = Some(GenericSignature::new(
        TypeParameterOwner::Declaration(right.declaration.clone()),
        Box::new([TypeParameterId(2)]),
    ));

    assert_eq!(
        declaration_shell_product_fingerprint(&left, &store),
        declaration_shell_product_fingerprint(&right, &store)
    );
}

#[test]
fn declaration_shell_product_uses_stable_marker_when_supertype_metadata_is_absent() {
    let store = TypeStore::new();
    let mut left = declaration_shell();
    left.supertype_template = Some(GenericSupertypeTemplate {
        declaration: left.declaration.clone(),
        supertype: TypeId(3),
        structural_form: None,
    });
    let mut right = left.clone();
    right.supertype_template = Some(GenericSupertypeTemplate {
        declaration: right.declaration.clone(),
        supertype: TypeId(4),
        structural_form: None,
    });

    assert_eq!(
        declaration_shell_product_fingerprint(&left, &store),
        declaration_shell_product_fingerprint(&right, &store)
    );
}

#[test]
fn declaration_shell_fingerprint_uses_generic_and_supertype_structure() {
    let store = TypeStore::new();
    let mut left = declaration_shell();
    left.generic_signature = Some(
        GenericSignature::new(TypeParameterOwner::Declaration(left.declaration.clone()), Box::new([TypeParameterId(1)]))
            .with_parameter_kind_shapes(Box::new(["Type".into()]))
            .with_parameter_metadata(Box::new([KindId::TYPE]), Box::new([telos_semantic::types::variance::Variance::Invariant]))
            .with_constraint_shapes(Box::new([])),
    );
    left.supertype_template = Some(GenericSupertypeTemplate {
        declaration: left.declaration.clone(),
        supertype: TypeId(3),
        structural_form: Some("Base<Type>".into()),
    });
    let mut same = left.clone();
    same.generic_signature = Some(
        GenericSignature::new(TypeParameterOwner::Declaration(same.declaration.clone()), Box::new([TypeParameterId(99)]))
            .with_parameter_kind_shapes(Box::new(["Type".into()]))
            .with_parameter_metadata(Box::new([KindId::TYPE]), Box::new([telos_semantic::types::variance::Variance::Invariant]))
            .with_constraint_shapes(Box::new([])),
    );
    same.supertype_template.as_mut().unwrap().supertype = TypeId(44);
    assert_eq!(
        declaration_shell_product_fingerprint(&left, &store),
        declaration_shell_product_fingerprint(&same, &store)
    );

    let mut changed = same.clone();
    changed.supertype_template.as_mut().unwrap().structural_form = Some("Other<Type>".into());
    assert_ne!(
        declaration_shell_product_fingerprint(&left, &store),
        declaration_shell_product_fingerprint(&changed, &store)
    );
}

#[test]
fn declaration_surface_source_input_ignores_bodies_and_field_defaults() {
    let body_one = source_surface_fingerprint(
        r#"
class Api {
  _value: Int = 1
  Self.read() -> Int { 1 }
}
"#,
    );
    let body_two = source_surface_fingerprint(
        r#"
class Api {
  _value: Int = 2
  Self.read() -> Int { 2 }
}
"#,
    );

    assert_eq!(body_one, body_two);
}

#[test]
fn declaration_surface_source_input_tracks_contract_annotations() {
    let int_surface = source_surface_fingerprint(
        r#"
class Api {
  Self.read(_ value: Int) -> Int { value }
}
"#,
    );
    let string_surface = source_surface_fingerprint(
        r#"
class Api {
  Self.read(_ value: String) -> Int { value }
}
"#,
    );

    assert_ne!(int_surface, string_surface);
}

#[test]
fn declaration_surface_source_input_tracks_accessor_generic_contracts() {
    let setter_number = source_surface_fingerprint(
        r#"
class Api {
  value<T>=(_ next: T) where T <: Number { }
}
"#,
    );
    let setter_object = source_surface_fingerprint(
        r#"
class Api {
  value<T>=(_ next: T) where T <: Object { }
}
"#,
    );
    let index_number = source_surface_fingerprint(
        r#"
class Api {
  [_ key: T]<T>=(_ value: T) where T <: Number { }
}
"#,
    );
    let index_object = source_surface_fingerprint(
        r#"
class Api {
  [_ key: T]<T>=(_ value: T) where T <: Object { }
}
"#,
    );

    assert_ne!(
        setter_number, setter_object,
        "setter generic constraints must invalidate its declaration surface"
    );
    assert_ne!(index_number, index_object, "index generic constraints must invalidate its declaration surface");
}

#[test]
fn declaration_surface_product_ignores_type_evidence_provenance_but_input_tracks_it() {
    let store = TypeStore::new();
    let owner = declaration("Surface");
    let mut left = DeclarationSurface::new(Some(owner.clone()));
    left.add_field(
        DispatchSide::Instance,
        "value",
        TypeKnowledge::assumed(TypeId(1), EvidenceOrigin::DeveloperAnnotation).with_range(SourceRange { start: 1, end: 2 }),
    );
    let mut right = DeclarationSurface::new(Some(owner));
    right.add_field(
        DispatchSide::Instance,
        "value",
        TypeKnowledge::assumed(TypeId(1), EvidenceOrigin::DeveloperAnnotation).with_range(SourceRange { start: 101, end: 102 }),
    );

    assert_eq!(
        declaration_surface_product_fingerprint(&left, &store),
        declaration_surface_product_fingerprint(&right, &store)
    );
    assert_ne!(
        declaration_surface_input_fingerprint(&left, &store),
        declaration_surface_input_fingerprint(&right, &store)
    );
}

#[test]
fn declaration_surface_product_includes_callable_generic_contract() {
    let store = TypeStore::new();
    let owner = declaration("GenericSurface");
    let selector = Selector::getter("value").expect("selector");
    let mut left = DeclarationSurface::new(Some(owner.clone()));
    let mut left_signature = CallableSignature::new(
        selector.clone(),
        Vec::new(),
        TypeKnowledge::assumed(TypeId(1), EvidenceOrigin::DeveloperAnnotation),
    );
    left_signature.generics = Some(
        GenericSignature::new(TypeParameterOwner::Declaration(owner.clone()), Box::new([TypeParameterId(1)]))
            .with_parameter_kind_shapes(Box::new(["Type".into()]))
            .with_parameter_metadata(Box::new([KindId::TYPE]), Box::new([telos_semantic::types::variance::Variance::Invariant])),
    );
    left.add_callable(DispatchSide::Instance, left_signature);

    let mut right = DeclarationSurface::new(Some(owner.clone()));
    let mut right_signature = CallableSignature::new(selector, Vec::new(), TypeKnowledge::assumed(TypeId(1), EvidenceOrigin::DeveloperAnnotation));
    right_signature.generics = Some(
        GenericSignature::new(TypeParameterOwner::Declaration(owner), Box::new([TypeParameterId(2)]))
            .with_parameter_kind_shapes(Box::new(["RecordFields".into()]))
            .with_parameter_metadata(Box::new([KindId::RECORD_ROW]), Box::new([telos_semantic::types::variance::Variance::Invariant])),
    );
    right.add_callable(DispatchSide::Instance, right_signature);

    assert_ne!(
        declaration_surface_product_fingerprint(&left, &store),
        declaration_surface_product_fingerprint(&right, &store)
    );
}

#[test]
fn declaration_surface_product_includes_callable_semantic_kind() {
    let store = TypeStore::new();
    let owner = declaration("KindSurface");
    let selector = Selector::getter("value").expect("selector");
    let mut ordinary = DeclarationSurface::new(Some(owner.clone()));
    ordinary.add_callable(
        DispatchSide::Instance,
        CallableSignature::new(
            selector.clone(),
            Vec::new(),
            TypeKnowledge::assumed(TypeId(1), EvidenceOrigin::DeveloperAnnotation),
        ),
    );

    let mut constructor = DeclarationSurface::new(Some(owner));
    constructor.add_callable(
        DispatchSide::Instance,
        CallableSignature::new(selector, Vec::new(), TypeKnowledge::assumed(TypeId(1), EvidenceOrigin::DeveloperAnnotation))
            .with_kind(CallableSemanticKind::Constructor),
    );

    assert_ne!(
        declaration_surface_product_fingerprint(&ordinary, &store),
        declaration_surface_product_fingerprint(&constructor, &store)
    );
}

#[test]
fn callable_signature_product_includes_generics_effects_and_lifecycle() {
    let store = TypeStore::new();
    let base = semantic_signature();

    let mut generic = base.clone();
    generic.generics = Some(GenericSignature::with_constraints(
        TypeParameterOwner::Callable(generic.callable.clone()),
        Box::new([TypeParameterId(1)]),
        Box::new([GenericConstraint::Subtype {
            lower: TypeTerm::Canonical(TypeId(2)),
            upper: TypeTerm::Canonical(TypeId(3)),
        }]),
    ));
    assert_ne!(
        callable_signature_product_fingerprint(&base, &store),
        callable_signature_product_fingerprint(&generic, &store)
    );

    let mut effects = base.clone();
    effects.effects = EffectSpec::Pure;
    assert_ne!(
        callable_signature_product_fingerprint(&base, &store),
        callable_signature_product_fingerprint(&effects, &store)
    );

    let mut lifecycle = base.clone();
    lifecycle.lifecycle = NativeLifecycleSpec {
        since: Some("0.2"),
        deprecated_since: None,
        replacement: None,
    };
    assert_ne!(
        callable_signature_product_fingerprint(&base, &store),
        callable_signature_product_fingerprint(&lifecycle, &store)
    );
}

#[test]
fn callable_signature_product_ignores_source_movement_but_input_tracks_it() {
    let store = TypeStore::new();
    let left = semantic_signature();
    let mut right = left.clone();
    right.source = Some(SemanticSourceSpan::new(ModuleId::universe_root(), SourceRange { start: 110, end: 120 }));

    assert_eq!(
        callable_signature_product_fingerprint(&left, &store),
        callable_signature_product_fingerprint(&right, &store)
    );
    assert_ne!(
        callable_signature_input_fingerprint(&left, &store),
        callable_signature_input_fingerprint(&right, &store)
    );
}

#[test]
fn callable_signature_input_tracks_source_end_when_start_is_unchanged() {
    let store = TypeStore::new();
    let left = semantic_signature();
    let mut right = left.clone();
    right.source = Some(SemanticSourceSpan::new(ModuleId::universe_root(), SourceRange { start: 10, end: 21 }));

    assert_eq!(
        callable_signature_product_fingerprint(&left, &store),
        callable_signature_product_fingerprint(&right, &store)
    );
    assert_ne!(
        callable_signature_input_fingerprint(&left, &store),
        callable_signature_input_fingerprint(&right, &store)
    );
}

#[test]
fn callable_body_product_includes_binding_state() {
    let mut left = callable_analysis();
    let binding = telos_semantic::BindingId(1);
    left.bindings
        .insert_source(
            binding,
            BindingState::new(
                binding,
                "value",
                SourceRange { start: 1, end: 6 },
                None,
                TypeKnowledge::established(TypeId(1), EvidenceOrigin::Flow),
                false,
            ),
        )
        .expect("source analysis map");
    let mut right = left.clone();
    right.bindings.get_source_mut(&binding).expect("source analysis map").expect("binding").current =
        TypeKnowledge::established(TypeId(2), EvidenceOrigin::Flow);

    assert_ne!(
        callable_body_product_fingerprint(&left, &telos_semantic::types::store::TypeStore::new()),
        callable_body_product_fingerprint(&right, &telos_semantic::types::store::TypeStore::new())
    );
}

#[test]
fn callable_body_product_includes_expression_denotation_and_status() {
    let expression_id = ExpressionId::new(BodyId(1), LocalExpressionId(1));
    let mut left = callable_analysis();
    left.expressions
        .insert_source(
            expression_id,
            ExpressionAnalysis::ready(
                expression_id,
                SourceRange { start: 1, end: 4 },
                TypeKnowledge::established(TypeId(1), EvidenceOrigin::Flow),
            ),
        )
        .expect("source analysis map");
    let mut right = left.clone();
    let expression = right
        .expressions
        .get_source_mut(&expression_id)
        .expect("source analysis map")
        .expect("expression");
    expression.denotation = Some(SemanticDenotation::TypeForm(TypeId(3)));
    expression.status = AnalysisStatus::DynamicBoundary(telos_semantic::DynamicReason::RuntimeReflection);

    assert_ne!(
        callable_body_product_fingerprint(&left, &telos_semantic::types::store::TypeStore::new()),
        callable_body_product_fingerprint(&right, &telos_semantic::types::store::TypeStore::new())
    );
}

#[test]
fn callable_body_product_includes_resolved_callable_identity() {
    let expression_id = ExpressionId::new(BodyId(1), LocalExpressionId(1));
    let mut left = callable_analysis();
    left.expressions
        .insert_source(
            expression_id,
            ExpressionAnalysis::ready(
                expression_id,
                SourceRange { start: 1, end: 4 },
                TypeKnowledge::established(TypeId(1), EvidenceOrigin::CallableSignature),
            ),
        )
        .expect("source analysis map");
    let mut right = left.clone();
    right
        .expressions
        .get_source_mut(&expression_id)
        .expect("source analysis map")
        .expect("expression")
        .callable = Some(semantic_signature().callable);
    assert_ne!(
        callable_body_product_fingerprint(&left, &telos_semantic::types::store::TypeStore::new()),
        callable_body_product_fingerprint(&right, &telos_semantic::types::store::TypeStore::new())
    );
}

#[test]
fn callable_body_product_includes_binding_write_target() {
    let expression_id = fingerprint_test_expression();
    let mut left = callable_analysis();
    left.expressions
        .insert_source(
            expression_id,
            ExpressionAnalysis::ready(
                expression_id,
                SourceRange::default(),
                TypeKnowledge::established(TypeId(1), EvidenceOrigin::Flow),
            ),
        )
        .expect("source analysis map");
    left.expressions
        .get_source_mut(&expression_id)
        .expect("source analysis map")
        .expect("expression")
        .binding_write = Some(BindingId(1));

    let mut right = left.clone();
    right
        .expressions
        .get_source_mut(&expression_id)
        .expect("source analysis map")
        .expect("expression")
        .binding_write = Some(BindingId(2));

    assert_ne!(
        callable_body_product_fingerprint(&left, &telos_semantic::types::store::TypeStore::new()),
        callable_body_product_fingerprint(&right, &telos_semantic::types::store::TypeStore::new())
    );
}

#[test]
fn callable_body_product_includes_family_application_target() {
    let expression_id = fingerprint_test_expression();
    let mut left = callable_analysis();
    Arc::make_mut(&mut left.family_applications)
        .insert_source(expression_id, fingerprint_test_static_family_application(fingerprint_test_target("TargetA")))
        .expect("source analysis map");

    let mut right = left.clone();
    let application = Arc::make_mut(&mut right.family_applications)
        .get_source_mut(&expression_id)
        .expect("source analysis map")
        .expect("family application");
    let FamilyApplicationSelection::Static { target, .. } = &mut application.selection else {
        panic!("fixture is static");
    };
    *target = Some(fingerprint_test_target("TargetB"));

    assert_ne!(
        callable_body_product_fingerprint(&left, &telos_semantic::types::store::TypeStore::new()),
        callable_body_product_fingerprint(&right, &telos_semantic::types::store::TypeStore::new())
    );
}

#[test]
fn callable_body_product_includes_family_application_exact_selector() {
    let expression_id = fingerprint_test_expression();
    let mut left = callable_analysis();
    Arc::make_mut(&mut left.family_applications)
        .insert_source(expression_id, fingerprint_test_static_family_application(fingerprint_test_target("Target")))
        .expect("source analysis map");
    Arc::make_mut(&mut left.family_applications)
        .get_source_mut(&expression_id)
        .expect("source analysis map")
        .expect("family application")
        .selector = Some(Selector::getter("first").unwrap());

    let mut right = left.clone();
    Arc::make_mut(&mut right.family_applications)
        .get_source_mut(&expression_id)
        .expect("source analysis map")
        .expect("family application")
        .selector = Some(Selector::getter("second").unwrap());

    assert_ne!(
        callable_body_product_fingerprint(&left, &telos_semantic::types::store::TypeStore::new()),
        callable_body_product_fingerprint(&right, &telos_semantic::types::store::TypeStore::new())
    );
}

#[test]
fn callable_body_product_includes_family_application_kind() {
    let expression_id = fingerprint_test_expression();
    let mut left = callable_analysis();
    Arc::make_mut(&mut left.family_applications)
        .insert_source(expression_id, fingerprint_test_static_family_application(fingerprint_test_target("Target")))
        .expect("source analysis map");

    let mut right = left.clone();
    Arc::make_mut(&mut right.family_applications)
        .get_source_mut(&expression_id)
        .expect("source analysis map")
        .expect("family application")
        .kind = FamilyApplicationKind::Behavioral;

    assert_ne!(
        callable_body_product_fingerprint(&left, &telos_semantic::types::store::TypeStore::new()),
        callable_body_product_fingerprint(&right, &telos_semantic::types::store::TypeStore::new())
    );
}

#[test]
fn callable_body_product_includes_dynamic_family_application_candidate() {
    let expression_id = fingerprint_test_expression();
    let mut left = callable_analysis();
    Arc::make_mut(&mut left.family_applications)
        .insert_source(expression_id, fingerprint_test_dynamic_family_application(fingerprint_test_target("TargetA")))
        .expect("source analysis map");

    let mut right = left.clone();
    let application = Arc::make_mut(&mut right.family_applications)
        .get_source_mut(&expression_id)
        .expect("source analysis map")
        .expect("family application");
    let FamilyApplicationSelection::Dynamic { candidates, .. } = &mut application.selection else {
        panic!("fixture is dynamic");
    };
    candidates[0].target = Some(fingerprint_test_target("TargetB"));

    assert_ne!(
        callable_body_product_fingerprint(&left, &telos_semantic::types::store::TypeStore::new()),
        callable_body_product_fingerprint(&right, &telos_semantic::types::store::TypeStore::new())
    );
}

#[test]
fn callable_body_product_includes_associated_resolution_variant() {
    let expression_id = fingerprint_test_expression();
    let mut left = callable_analysis();
    Arc::make_mut(&mut left.associated_resolutions)
        .insert_source(
            expression_id,
            fingerprint_test_associated_resolution(AssociatedResolutionKind::ExactValue {
                member: fingerprint_test_member(),
                value_type: TypeId(2),
            }),
        )
        .expect("source analysis map");

    let mut right = left.clone();
    Arc::make_mut(&mut right.associated_resolutions)
        .insert_source(expression_id, fingerprint_test_exact_callable(fingerprint_test_target("Target")))
        .expect("source analysis map");

    assert_ne!(
        callable_body_product_fingerprint(&left, &telos_semantic::types::store::TypeStore::new()),
        callable_body_product_fingerprint(&right, &telos_semantic::types::store::TypeStore::new())
    );
}

#[test]
fn callable_body_product_includes_associated_resolution_payload() {
    let expression_id = fingerprint_test_expression();
    let mut left = callable_analysis();
    Arc::make_mut(&mut left.associated_resolutions)
        .insert_source(expression_id, fingerprint_test_exact_callable(fingerprint_test_target("TargetA")))
        .expect("source analysis map");

    let mut right = left.clone();
    let resolution = Arc::make_mut(&mut right.associated_resolutions)
        .get_source_mut(&expression_id)
        .expect("source analysis map")
        .expect("associated resolution");
    let AssociatedResolutionKind::ExactCallable { target, .. } = &mut resolution.kind else {
        panic!("fixture is an exact callable");
    };
    *target = fingerprint_test_target("TargetB");

    assert_ne!(
        callable_body_product_fingerprint(&left, &telos_semantic::types::store::TypeStore::new()),
        callable_body_product_fingerprint(&right, &telos_semantic::types::store::TypeStore::new())
    );
}

#[test]
fn callable_body_product_includes_associated_resolution_family_owner() {
    let expression_id = fingerprint_test_expression();
    let mut left = callable_analysis();
    Arc::make_mut(&mut left.associated_resolutions)
        .insert_source(
            expression_id,
            fingerprint_test_associated_resolution(AssociatedResolutionKind::ExactValue {
                member: fingerprint_test_member(),
                value_type: TypeId(2),
            }),
        )
        .expect("source analysis map");

    let mut right = left.clone();
    Arc::make_mut(&mut right.associated_resolutions)
        .get_source_mut(&expression_id)
        .expect("source analysis map")
        .expect("associated resolution")
        .family = Some(AssociatedFamilyId::new(declaration("Owner"), SelectorBase::Named("members".into())));

    assert_ne!(
        callable_body_product_fingerprint(&left, &telos_semantic::types::store::TypeStore::new()),
        callable_body_product_fingerprint(&right, &telos_semantic::types::store::TypeStore::new())
    );
}

#[test]
fn callable_body_product_includes_bound_family_type() {
    let spec = BehavioralFamilySpec::Exact(Selector::getter("value").expect("selector"));
    let left = fingerprint_test_bound_family(TypeId(1), spec.clone(), TypeId(3));
    let right = fingerprint_test_bound_family(TypeId(2), spec, TypeId(3));

    assert_ne!(
        callable_body_product_fingerprint(&left, &telos_semantic::types::store::TypeStore::new()),
        callable_body_product_fingerprint(&right, &telos_semantic::types::store::TypeStore::new())
    );
}

#[test]
fn callable_body_product_includes_bound_family_selector() {
    let left = fingerprint_test_bound_family(TypeId(1), BehavioralFamilySpec::Exact(Selector::getter("value").expect("selector")), TypeId(3));
    let right = fingerprint_test_bound_family(TypeId(1), BehavioralFamilySpec::Exact(Selector::getter("other").expect("selector")), TypeId(3));

    assert_ne!(
        callable_body_product_fingerprint(&left, &telos_semantic::types::store::TypeStore::new()),
        callable_body_product_fingerprint(&right, &telos_semantic::types::store::TypeStore::new())
    );
}

#[test]
fn callable_body_product_includes_bound_family_member_type() {
    let spec = BehavioralFamilySpec::Exact(Selector::getter("value").expect("selector"));
    let left = fingerprint_test_bound_family(TypeId(1), spec.clone(), TypeId(3));
    let right = fingerprint_test_bound_family(TypeId(1), spec, TypeId(4));

    assert_ne!(
        callable_body_product_fingerprint(&left, &telos_semantic::types::store::TypeStore::new()),
        callable_body_product_fingerprint(&right, &telos_semantic::types::store::TypeStore::new())
    );
}

#[test]
fn callable_body_product_includes_nested_associated_resolution() {
    let expression_id = fingerprint_test_expression();
    let mut left = callable_analysis();
    Arc::make_mut(&mut left.callable_reference_resolutions)
        .insert_source(
            expression_id,
            CallableReferenceResolution {
                kind: CallableReferenceResolutionKind::Associated(Box::new(fingerprint_test_exact_callable(fingerprint_test_target("TargetA")))),
            },
        )
        .expect("source analysis map");

    let mut right = left.clone();
    let resolution = Arc::make_mut(&mut right.callable_reference_resolutions)
        .get_source_mut(&expression_id)
        .expect("source analysis map")
        .expect("callable reference");
    let CallableReferenceResolutionKind::Associated(associated) = &mut resolution.kind else {
        panic!("fixture is associated");
    };
    let AssociatedResolutionKind::ExactCallable { target, .. } = &mut associated.kind else {
        panic!("nested fixture is an exact callable");
    };
    *target = fingerprint_test_target("TargetB");

    assert_ne!(
        callable_body_product_fingerprint(&left, &telos_semantic::types::store::TypeStore::new()),
        callable_body_product_fingerprint(&right, &telos_semantic::types::store::TypeStore::new())
    );
}

#[test]
fn callable_body_product_uses_associated_resolution_hash_for_both_owners() {
    let expression_id = fingerprint_test_expression();
    let left_resolution = fingerprint_test_exact_callable(fingerprint_test_target("TargetA"));
    let right_resolution = fingerprint_test_exact_callable(fingerprint_test_target("TargetB"));

    let mut top_level_left = callable_analysis();
    Arc::make_mut(&mut top_level_left.associated_resolutions)
        .insert_source(expression_id, left_resolution.clone())
        .expect("source analysis map");
    let mut top_level_right = callable_analysis();
    Arc::make_mut(&mut top_level_right.associated_resolutions)
        .insert_source(expression_id, right_resolution.clone())
        .expect("source analysis map");
    assert_ne!(
        callable_body_product_fingerprint(&top_level_left, &telos_semantic::types::store::TypeStore::new()),
        callable_body_product_fingerprint(&top_level_right, &telos_semantic::types::store::TypeStore::new())
    );

    let mut nested_left = callable_analysis();
    Arc::make_mut(&mut nested_left.callable_reference_resolutions)
        .insert_source(
            expression_id,
            CallableReferenceResolution {
                kind: CallableReferenceResolutionKind::Associated(Box::new(left_resolution)),
            },
        )
        .expect("source analysis map");
    let mut nested_right = callable_analysis();
    Arc::make_mut(&mut nested_right.callable_reference_resolutions)
        .insert_source(
            expression_id,
            CallableReferenceResolution {
                kind: CallableReferenceResolutionKind::Associated(Box::new(right_resolution)),
            },
        )
        .expect("source analysis map");
    assert_ne!(
        callable_body_product_fingerprint(&nested_left, &telos_semantic::types::store::TypeStore::new()),
        callable_body_product_fingerprint(&nested_right, &telos_semantic::types::store::TypeStore::new())
    );
}

#[test]
fn callable_body_product_ignores_diagnostic_cause_renumbering() {
    let expression_id = ExpressionId::new(BodyId(1), LocalExpressionId(1));
    let mut left = callable_analysis();
    left.expressions
        .insert_source(
            expression_id,
            ExpressionAnalysis::ready(
                expression_id,
                SourceRange { start: 1, end: 4 },
                TypeKnowledge::established(TypeId(1), EvidenceOrigin::Flow),
            )
            .with_status(AnalysisStatus::Invalid(DiagnosticCauseId(1))),
        )
        .expect("source analysis map");
    left.expressions
        .get_source_mut(&expression_id)
        .expect("source analysis map")
        .expect("expression")
        .causal_invalidity = telos_semantic::checker::causal::CausalInvalidity::One(DiagnosticCauseId(1));

    let mut right = left.clone();
    right
        .expressions
        .get_source_mut(&expression_id)
        .expect("source analysis map")
        .expect("expression")
        .status = AnalysisStatus::Invalid(DiagnosticCauseId(99));
    right
        .expressions
        .get_source_mut(&expression_id)
        .expect("source analysis map")
        .expect("expression")
        .causal_invalidity = telos_semantic::checker::causal::CausalInvalidity::One(DiagnosticCauseId(99));

    assert_eq!(
        callable_body_product_fingerprint(&left, &telos_semantic::types::store::TypeStore::new()),
        callable_body_product_fingerprint(&right, &telos_semantic::types::store::TypeStore::new())
    );
}

#[test]
fn callable_body_product_includes_flow_exit_and_callable_status() {
    let left = callable_analysis();
    let mut right = left.clone();
    right.entry_flow.fact_count = 1;
    right.exits.unreachable = true;
    right.status = CallableAnalysisStatus::Partial;

    assert_ne!(
        callable_body_product_fingerprint(&left, &telos_semantic::types::store::TypeStore::new()),
        callable_body_product_fingerprint(&right, &telos_semantic::types::store::TypeStore::new())
    );
}

#[test]
fn callable_body_product_distinguishes_flow_evidence_status() {
    let binding = telos_semantic::identity::BindingId(9);
    let mut established = callable_analysis();
    established
        .entry_flow
        .bindings
        .insert_source(
            binding,
            FlowBindingSummary {
                knowledge: TypeKnowledge::established(TypeId(1), EvidenceOrigin::Flow),
                contract: None,
                consistency: BindingConsistency::Unconstrained,
                mutable: false,
                initialization: telos_semantic::checker::flow::InitializationState::DefinitelyInitialized,
            },
        )
        .expect("source analysis map");
    let mut assumed = established.clone();
    assumed
        .entry_flow
        .bindings
        .get_source_mut(&binding)
        .expect("source analysis map")
        .expect("flow binding")
        .knowledge = TypeKnowledge::assumed(TypeId(1), EvidenceOrigin::Flow);

    assert_ne!(
        callable_body_product_fingerprint(&established, &telos_semantic::types::store::TypeStore::new()),
        callable_body_product_fingerprint(&assumed, &telos_semantic::types::store::TypeStore::new())
    );
}

#[test]
fn callable_body_product_distinguishes_unknown_and_dynamic_flow() {
    let binding = telos_semantic::identity::BindingId(10);
    let mut unknown = callable_analysis();
    unknown
        .entry_flow
        .bindings
        .insert_source(
            binding,
            FlowBindingSummary {
                knowledge: TypeKnowledge::Unknown(telos_semantic::UnknownReason::NoTypeEvidence),
                contract: None,
                consistency: BindingConsistency::Unconstrained,
                mutable: false,
                initialization: telos_semantic::checker::flow::InitializationState::DefinitelyInitialized,
            },
        )
        .expect("source analysis map");
    let mut dynamic = unknown.clone();
    dynamic
        .entry_flow
        .bindings
        .get_source_mut(&binding)
        .expect("source analysis map")
        .expect("flow binding")
        .knowledge = TypeKnowledge::Dynamic(telos_semantic::DynamicReason::RuntimeReflection);

    assert_ne!(
        callable_body_product_fingerprint(&unknown, &telos_semantic::types::store::TypeStore::new()),
        callable_body_product_fingerprint(&dynamic, &telos_semantic::types::store::TypeStore::new())
    );
}

#[test]
fn changing_only_initialization_safety_changes_callable_product_fingerprint() {
    let binding = telos_semantic::identity::BindingId(11);
    let expr_id = ExpressionId::new(BodyId(1), LocalExpressionId(1));
    let mut definite = callable_analysis();
    definite
        .bindings
        .insert_source(
            binding,
            BindingState::new(
                binding,
                "x",
                SourceRange::default(),
                None,
                TypeKnowledge::established(TypeId(1), EvidenceOrigin::Flow),
                true,
            ),
        )
        .expect("source analysis map");
    let mut expr = ExpressionAnalysis::ready(expr_id, SourceRange::default(), TypeKnowledge::established(TypeId(1), EvidenceOrigin::Flow));
    expr.binding_read_safety = Some(telos_semantic::checker::flow::BindingReadSafety::ProvenInitialized);
    expr.binding_read = Some(binding);
    definite.expressions.insert_source(expr_id, expr).expect("source analysis map");

    let mut another_binding = definite.clone();
    another_binding
        .expressions
        .get_source_mut(&expr_id)
        .expect("source analysis map")
        .expect("expr")
        .binding_read = Some(telos_semantic::identity::BindingId(12));
    assert_ne!(
        callable_body_product_fingerprint(&definite, &telos_semantic::types::store::TypeStore::new()),
        callable_body_product_fingerprint(&another_binding, &telos_semantic::types::store::TypeStore::new()),
        "changing the resolved local binding must invalidate the callable product"
    );

    let mut runtime_check = definite.clone();
    runtime_check
        .bindings
        .get_source_mut(&binding)
        .expect("source analysis map")
        .expect("binding")
        .initialization = telos_semantic::checker::flow::InitializationState::MaybeInitialized;
    runtime_check
        .expressions
        .get_source_mut(&expr_id)
        .expect("source analysis map")
        .expect("expr")
        .binding_read_safety = Some(telos_semantic::checker::flow::BindingReadSafety::RuntimeCheckRequired);

    assert_ne!(
        callable_body_product_fingerprint(&definite, &telos_semantic::types::store::TypeStore::new()),
        callable_body_product_fingerprint(&runtime_check, &telos_semantic::types::store::TypeStore::new())
    );
}

#[test]
fn callable_body_product_ignores_explanation_presentation() {
    let expression_id = ExpressionId::new(BodyId(1), LocalExpressionId(1));
    let mut left = callable_analysis();
    let mut left_arena = ExplanationArena::new();
    let left_explanation = left_arena
        .alloc(
            ExplanationStep::Literal {
                expression: expression_id,
                ty: TypeId(1),
            },
            EvidenceStatus::Established,
            EvidenceOrigin::Syntax,
            Vec::new(),
        )
        .expect("source explanation arena");
    left.explanations = Arc::new(left_arena);
    left.expressions
        .insert_source(
            expression_id,
            ExpressionAnalysis::ready(
                expression_id,
                SourceRange { start: 1, end: 4 },
                TypeKnowledge::established(TypeId(1), EvidenceOrigin::Flow),
            )
            .with_explanation(left_explanation),
        )
        .expect("source analysis map");

    let mut right = callable_analysis();
    let mut right_arena = ExplanationArena::new();
    let right_explanation = right_arena
        .alloc(
            ExplanationStep::Literal {
                expression: expression_id,
                ty: TypeId(2),
            },
            EvidenceStatus::Established,
            EvidenceOrigin::Syntax,
            Vec::new(),
        )
        .expect("source explanation arena");
    right.explanations = Arc::new(right_arena);
    right
        .expressions
        .insert_source(
            expression_id,
            ExpressionAnalysis::ready(
                expression_id,
                SourceRange { start: 1, end: 4 },
                TypeKnowledge::established(TypeId(1), EvidenceOrigin::Flow),
            )
            .with_explanation(right_explanation),
        )
        .expect("source analysis map");

    assert_eq!(
        callable_body_product_fingerprint(&left, &telos_semantic::types::store::TypeStore::new()),
        callable_body_product_fingerprint(&right, &telos_semantic::types::store::TypeStore::new())
    );
}

#[test]
fn callable_body_product_ignores_diagnostic_details() {
    let mut left = callable_analysis();
    left.diagnostics = Arc::from(
        vec![
            SemanticDiagnostic::error_in(
                ModuleId::universe_root(),
                DiagnosticCode::TypeMismatch,
                "mismatch",
                SourceRange { start: 1, end: 2 },
            )
            .with_note("first note"),
        ]
        .into_boxed_slice(),
    );
    let mut right = left.clone();
    right.diagnostics = Arc::from(
        vec![
            SemanticDiagnostic::error_in(
                ModuleId::universe_root(),
                DiagnosticCode::TypeMismatch,
                "mismatch",
                SourceRange { start: 1, end: 2 },
            )
            .with_note("different note"),
        ]
        .into_boxed_slice(),
    );

    assert_eq!(
        callable_body_product_fingerprint(&left, &telos_semantic::types::store::TypeStore::new()),
        callable_body_product_fingerprint(&right, &telos_semantic::types::store::TypeStore::new())
    );
}

#[test]
fn callable_body_product_ignores_source_ranges_and_type_provenance() {
    let expression_id = ExpressionId::new(BodyId(1), LocalExpressionId(1));
    let mut left = callable_analysis();
    left.body_range = SourceRange { start: 1, end: 4 };
    left.expressions
        .insert_source(
            expression_id,
            ExpressionAnalysis::ready(
                expression_id,
                SourceRange { start: 1, end: 4 },
                TypeKnowledge::established(TypeId(1), EvidenceOrigin::Flow).with_range(SourceRange { start: 1, end: 4 }),
            ),
        )
        .expect("source analysis map");
    let mut right = left.clone();
    right.body_range = SourceRange { start: 101, end: 104 };
    right
        .expressions
        .get_source_mut(&expression_id)
        .expect("source analysis map")
        .expect("expression")
        .range = SourceRange { start: 101, end: 104 };
    right
        .expressions
        .get_source_mut(&expression_id)
        .expect("source analysis map")
        .expect("expression")
        .knowledge = TypeKnowledge::established(TypeId(1), EvidenceOrigin::Flow).with_range(SourceRange { start: 101, end: 104 });

    assert_eq!(
        callable_body_product_fingerprint(&left, &telos_semantic::types::store::TypeStore::new()),
        callable_body_product_fingerprint(&right, &telos_semantic::types::store::TypeStore::new())
    );
}

#[test]
fn callable_body_product_ignores_flow_source_ranges() {
    let mut left = callable_analysis();
    let node = Arc::make_mut(&mut left.flow_graph)
        .add_node(FlowNodeKind::Entry, SourceRange { start: 1, end: 4 })
        .unwrap();
    Arc::make_mut(&mut left.flow_graph).try_set_entry(Some(node)).unwrap();
    let mut right = left.clone();
    Arc::make_mut(&mut right.flow_graph).try_node_mut(&node).unwrap().expect("flow node").range = SourceRange { start: 101, end: 104 };

    assert_eq!(
        callable_body_product_fingerprint(&left, &telos_semantic::types::store::TypeStore::new()),
        callable_body_product_fingerprint(&right, &telos_semantic::types::store::TypeStore::new())
    );
}

#[test]
fn module_diagnostics_product_includes_secondary_details() {
    let module = ModuleId::universe_root();
    let left = SemanticDiagnostic::error_in(module.clone(), DiagnosticCode::TypeMismatch, "mismatch", SourceRange { start: 1, end: 2 }).with_note("first note");
    let right =
        SemanticDiagnostic::error_in(module.clone(), DiagnosticCode::TypeMismatch, "mismatch", SourceRange { start: 1, end: 2 }).with_note("different note");

    assert_ne!(
        module_diagnostics_product_fingerprint(&module, &[left]),
        module_diagnostics_product_fingerprint(&module, &[right])
    );
}

#[test]
fn module_diagnostics_product_ignores_snapshot_local_cause_numbers() {
    let module = ModuleId::universe_root();
    let left = SemanticDiagnostic::error_in(module.clone(), DiagnosticCode::TypeMismatch, "mismatch", SourceRange { start: 1, end: 2 })
        .with_root_cause(DiagnosticCauseId(17));
    let right = SemanticDiagnostic::error_in(module.clone(), DiagnosticCode::TypeMismatch, "mismatch", SourceRange { start: 1, end: 2 })
        .with_root_cause(DiagnosticCauseId(91));

    assert_eq!(
        module_diagnostics_product_fingerprint(&module, &[left]),
        module_diagnostics_product_fingerprint(&module, &[right]),
    );
}

#[test]
fn semantic_component_product_changes_when_resolved_target_changes() {
    let exporter_a = module("exporter_a");
    let exporter_b = module("exporter_b");
    let importer = module("importer");
    let interfaces = BTreeMap::from([
        (exporter_a.clone(), build_interface(exporter_a.clone(), "class Foo {}\nexport Foo\n")),
        (exporter_b.clone(), build_interface(exporter_b.clone(), "class Foo {}\nexport Foo\n")),
        (importer.clone(), build_interface(importer.clone(), "from .target import Foo\n")),
    ]);
    let universe = Arc::new(ProjectUniverse::new());
    let linked_a = ModuleLinker::new(universe.clone(), interfaces.clone())
        .link(importer.clone(), &BTreeMap::from([((importer.clone(), ".target".to_string()), exporter_a)]))
        .expect("link to exporter A");
    let linked_b = ModuleLinker::new(universe, interfaces)
        .link(importer.clone(), &BTreeMap::from([((importer, ".target".to_string()), exporter_b)]))
        .expect("link to exporter B");

    assert_ne!(
        semantic_component_product_fingerprint(&linked_a),
        semantic_component_product_fingerprint(&linked_b)
    );
}

#[test]
fn constructor_products_refresh_when_deriving_and_field_defaults_change() {
    use telos_common::selector::{Selector, SelectorSlot};
    use telos_semantic::identity::DispatchSide;
    use telos_semantic::session::SemanticWorkspaceSession;

    let module = module("constructor_products");
    let initial = "base class Parent {\n  mut _required: Int\n  _defaulted: Int = 1\n} deriving Init\nclass Child is Parent {\n  _child: Int = 3\n}\n";
    let mut session = SemanticWorkspaceSession::new();
    let first = session
        .update(super::support::single_module_input(module.clone(), initial, 1))
        .expect("semantic test update should succeed");
    let owner = DeclarationId::new(module.clone(), "Parent".into());
    let generated = CallableId::new(
        owner.clone(),
        Selector::method("call", [SelectorSlot::Label("required".into())]).unwrap(),
        DispatchSide::Class,
    );
    assert_eq!(
        first.snapshot.constructor_initializations.get(&generated).map(|product| product.origin),
        Some(telos_semantic::ConstructorOrigin::DerivedFields)
    );

    let changed_default = "base class Parent {\n  mut _required: Int\n  _defaulted: Int = 9\n} deriving Init\nclass Child is Parent {\n  _child: Int = 3\n}\n";
    let second = session
        .update(super::support::single_module_input(module.clone(), changed_default, 2))
        .expect("semantic test update should succeed");
    assert_ne!(
        first
            .snapshot
            .constructor_initializations
            .get(&generated)
            .map(|product| product.field_input_fingerprint),
        second
            .snapshot
            .constructor_initializations
            .get(&generated)
            .map(|product| product.field_input_fingerprint),
        "editing a field declaration/default changes the canonical construction product"
    );

    let without_deriving = "base class Parent {\n  mut _required: Int\n  _defaulted: Int = 2\n}\nclass Child is Parent {\n  _child: Int = 3\n}\n";
    let third = session
        .update(super::support::single_module_input(module.clone(), without_deriving, 3))
        .expect("semantic test update should succeed");
    assert!(
        third.snapshot.constructor_initializations.get(&generated).is_none(),
        "removed deriving Init path must not survive as a stale product"
    );
    let default_only = CallableId::new(owner.clone(), Selector::method("call", Vec::new()).unwrap(), DispatchSide::Class);
    assert_eq!(
        third.snapshot.constructor_initializations.get(&default_only).map(|product| product.origin),
        Some(telos_semantic::ConstructorOrigin::DefaultOnly)
    );
    let child_owner = DeclarationId::new(module.clone(), "Child".into());
    let child_default = CallableId::new(child_owner, Selector::method("call", Vec::new()).unwrap(), DispatchSide::Class);
    assert!(
        third.snapshot.constructor_initializations.get(&child_default).is_none(),
        "a default-only child path cannot omit the parent's required initialization lifecycle"
    );

    let no_defaults = "base class Parent {}\nclass Child is Parent {\n  _child: Int = 3\n}\n";
    let fourth = session
        .update(super::support::single_module_input(module.clone(), no_defaults, 4))
        .expect("semantic test update should succeed");
    let empty_parent = fourth
        .snapshot
        .constructor_initializations
        .get(&default_only)
        .expect("empty class keeps a zero-argument path");
    assert_eq!(empty_parent.origin, telos_semantic::ConstructorOrigin::DefaultOnly);
    assert!(empty_parent.default_fields.is_empty());
    assert_eq!(
        fourth.snapshot.constructor_initializations.get(&child_default).map(|product| product.origin),
        Some(telos_semantic::ConstructorOrigin::DefaultOnly),
        "an empty parent has no state to initialize, so the child can publish its own default-only path"
    );

    let mut cold = SemanticWorkspaceSession::new();
    let cold = cold
        .update(super::support::single_module_input(module, no_defaults, 1))
        .expect("semantic test update should succeed");
    assert_eq!(
        &*fourth.snapshot.constructor_initializations, &*cold.snapshot.constructor_initializations,
        "incremental constructor products must match a cold final snapshot"
    );
}

#[test]
fn parent_constructor_product_change_revalidates_explicit_super_body() {
    use telos_common::selector::Selector;
    use telos_semantic::db::QueryKey;
    use telos_semantic::identity::DispatchSide;
    use telos_semantic::session::SemanticWorkspaceSession;

    let module = module("constructor_super_dependency");
    let initial = "base class ParentDefaults {\n  _base: Int = 1\n}\nclass Child is ParentDefaults {\n  init Self() { super() }\n}\n";
    let mut session = SemanticWorkspaceSession::new();
    let first = session
        .update(super::support::single_module_input(module.clone(), initial, 1))
        .expect("semantic test update should succeed");
    let parent = DeclarationId::new(module.clone(), "ParentDefaults".into());
    let parent_factory = CallableId::new(parent.clone(), Selector::method("call", Vec::new()).unwrap(), DispatchSide::Class);
    let parent_key = QueryKey::ConstructorInitialization(parent);
    let initial_field_fingerprint = first.snapshot.constructor_initializations.get(&parent_factory).unwrap().field_input_fingerprint;
    let initial_owner_fingerprint = session.db().ready_product_fingerprint(&parent_key);
    let child = CallableId::new(
        DeclarationId::new(module.clone(), "Child".into()),
        Selector::method("init call", Vec::new()).unwrap(),
        DispatchSide::Instance,
    );
    assert!(first.snapshot.callable_analyses[&child].constructor_super_initializer.is_some());
    assert!(
        session
            .db()
            .index()
            .dependents_of(&parent_key)
            .is_some_and(|dependents| dependents.contains(&QueryKey::CallableBody(child.clone()))),
        "the child body query must publish its constructor-owner dependency edge"
    );

    let changed = "base class ParentDefaults {\n  _base: Int = 2\n}\nclass Child is ParentDefaults {\n  init Self() { super() }\n}\n";
    let second = session
        .update(super::support::single_module_input(module, changed, 2))
        .expect("semantic test update should succeed");
    assert_ne!(
        initial_field_fingerprint,
        second
            .snapshot
            .constructor_initializations
            .get(&parent_factory)
            .unwrap()
            .field_input_fingerprint,
        "changing a parent default changes its constructor input fingerprint"
    );
    assert_ne!(
        initial_owner_fingerprint,
        session.db().ready_product_fingerprint(&parent_key),
        "the owner query fingerprint publishes the changed constructor product"
    );
    assert!(
        session.db().revision_recomputed_keys().any(|key| key == &QueryKey::CallableBody(child.clone())),
        "a changed direct-parent construction product must recompute the subclass constructor body"
    );
    assert!(second.snapshot.callable_analyses[&child].constructor_super_initializer.is_some());
}

/// Interned types for the L1 allocation-shift fixtures.
struct ShiftedTypes {
    store: TypeStore,
    int: TypeId,
    string: TypeId,
}

/// Interns `Int` and `String`, optionally after unrelated types so their
/// `TypeId` slots differ from an unshifted store.
fn shifted_types(shift: bool) -> ShiftedTypes {
    let mut store = TypeStore::new();
    if shift {
        let unrelated = store.nominal_type(declaration("Unrelated"));
        let other = store.nominal_type(declaration("Other"));
        store.tuple(Box::new([
            telos_semantic::types::store::TupleTypeElement::unlabeled(unrelated),
            telos_semantic::types::store::TupleTypeElement::unlabeled(other),
        ]));
        store.const_int(7);
    }
    let int = store.nominal_type(declaration("Int"));
    let string = store.nominal_type(declaration("String"));
    ShiftedTypes { store, int, string }
}

fn known_fact(ty: TypeId) -> telos_semantic::DeclaredTypeFact {
    telos_semantic::DeclaredTypeFact::known(TypeTerm::Canonical(ty), telos_semantic::DeclaredTypeBasis::SourceAnnotation)
}

/// `value(_ input: parameter) -> String` with a `parameter <: result`
/// constraint list given in `constraints` order.
fn portable_signature(parameter: TypeId, result: TypeId, constraints: &[(TypeId, TypeId)]) -> CallableSemanticSignature {
    let mut signature = semantic_signature();
    signature.parameters = Box::new([telos_semantic::signature::CallableParameterSemantic {
        id: telos_semantic::identity::CallableParameterId::new(signature.callable.clone(), 0),
        local_name: "input".into(),
        external_label: None,
        rest: telos_ast::ast::RestMode::None,
        declared_type: known_fact(parameter),
        contract: telos_semantic::signature::ParameterContract::Fixed(known_fact(parameter)),
        source: Some(SemanticSourceSpan::new(ModuleId::universe_root(), SourceRange { start: 12, end: 17 })),
    }]);
    signature.declared_return = known_fact(result);
    if !constraints.is_empty() {
        signature.generics = Some(GenericSignature::with_constraints(
            TypeParameterOwner::Callable(signature.callable.clone()),
            Box::new([]),
            constraints
                .iter()
                .map(|(lower, upper)| GenericConstraint::Subtype {
                    lower: TypeTerm::Canonical(*lower),
                    upper: TypeTerm::Canonical(*upper),
                })
                .collect(),
        ));
    }
    signature
}

fn portable_field(declared: TypeId) -> telos_semantic::signature::FieldSemanticSignature {
    let owner = declaration("Owner");
    telos_semantic::signature::FieldSemanticSignature {
        field: telos_semantic::identity::FieldId::new(owner.clone(), "value", DispatchSide::Instance),
        owner,
        side: DispatchSide::Instance,
        name: "value".into(),
        mutable: false,
        declared_type: known_fact(declared),
        source: Some(SemanticSourceSpan::new(ModuleId::universe_root(), SourceRange { start: 30, end: 40 })),
    }
}

#[test]
fn callable_signature_fingerprints_survive_type_allocation_shift() {
    let plain = shifted_types(false);
    let shifted = shifted_types(true);
    assert_ne!(plain.int, shifted.int, "fixture must allocate Int in a different slot");
    assert_ne!(plain.string, shifted.string, "fixture must allocate String in a different slot");

    let left = portable_signature(plain.int, plain.string, &[]);
    let right = portable_signature(shifted.int, shifted.string, &[]);
    assert_eq!(
        callable_signature_product_fingerprint(&left, &plain.store),
        callable_signature_product_fingerprint(&right, &shifted.store),
        "equal signatures must fingerprint equally regardless of TypeId allocation"
    );
    assert_eq!(
        callable_signature_input_fingerprint(&left, &plain.store),
        callable_signature_input_fingerprint(&right, &shifted.store)
    );
}

#[test]
fn callable_signature_fingerprints_track_parameter_type_across_stores() {
    let plain = shifted_types(false);
    let shifted = shifted_types(true);

    let int_parameter = portable_signature(plain.int, plain.string, &[]);
    let string_parameter = portable_signature(shifted.string, shifted.string, &[]);
    assert_ne!(
        callable_signature_product_fingerprint(&int_parameter, &plain.store),
        callable_signature_product_fingerprint(&string_parameter, &shifted.store),
        "a changed parameter type must change the product fingerprint"
    );
    assert_ne!(
        callable_signature_input_fingerprint(&int_parameter, &plain.store),
        callable_signature_input_fingerprint(&string_parameter, &shifted.store)
    );
}

#[test]
fn callable_signature_fingerprint_ignores_generic_constraint_order() {
    let types = shifted_types(false);
    let forward = portable_signature(types.int, types.string, &[(types.int, types.string), (types.string, types.int)]);
    let reversed = portable_signature(types.int, types.string, &[(types.string, types.int), (types.int, types.string)]);
    assert_eq!(
        callable_signature_product_fingerprint(&forward, &types.store),
        callable_signature_product_fingerprint(&reversed, &types.store)
    );

    let single = portable_signature(types.int, types.string, &[(types.int, types.string)]);
    assert_ne!(
        callable_signature_product_fingerprint(&forward, &types.store),
        callable_signature_product_fingerprint(&single, &types.store),
        "the constraint set itself must still be fingerprinted"
    );
}

#[test]
fn field_signature_fingerprints_survive_type_allocation_shift() {
    let plain = shifted_types(false);
    let shifted = shifted_types(true);

    assert_eq!(
        field_signature_product_fingerprint(&portable_field(plain.int), &plain.store),
        field_signature_product_fingerprint(&portable_field(shifted.int), &shifted.store)
    );
    assert_eq!(
        field_signature_input_fingerprint(&portable_field(plain.int), &plain.store),
        field_signature_input_fingerprint(&portable_field(shifted.int), &shifted.store)
    );
    assert_ne!(
        field_signature_product_fingerprint(&portable_field(plain.int), &plain.store),
        field_signature_product_fingerprint(&portable_field(shifted.string), &shifted.store),
        "a changed field type must change the product fingerprint"
    );
    assert_ne!(
        field_signature_input_fingerprint(&portable_field(plain.int), &plain.store),
        field_signature_input_fingerprint(&portable_field(shifted.string), &shifted.store)
    );
}

/// One-member trait surface whose requirement carries `signature` and whose
/// generic signature (if any) is `generics`.
fn portable_trait_surface(signature: CallableSemanticSignature, generics: Option<GenericSignature>) -> telos_semantic::traits::TraitSurface {
    let owner = declaration("Contract");
    let requirement = telos_semantic::traits::TraitRequirementId {
        owner: owner.clone(),
        selector: signature.selector.clone(),
        side: DispatchSide::Instance,
    };
    let mut surface = telos_semantic::traits::TraitSurface::new(owner, generics);
    surface.members.insert(
        requirement.clone(),
        telos_semantic::traits::TraitSurfaceMember {
            requirement,
            callable: signature.callable.clone(),
            signature,
            visibility: telos_semantic::surface::MemberVisibility::Public,
            source: SemanticSourceSpan::new(ModuleId::universe_root(), SourceRange { start: 1, end: 9 }),
            source_member_index: 0,
            default_present: false,
            default_source: None,
            origin: telos_semantic::traits::TraitRequirementOrigin::Declared,
        },
    );
    surface
}

#[test]
fn trait_surface_fingerprint_tracks_supertrait_edges() {
    let store = TypeStore::new();
    let child = declaration("Child");
    let without_parent = telos_semantic::traits::TraitSurface::new(child.clone(), None);
    let mut with_parent = telos_semantic::traits::TraitSurface::new(child, None);
    let parent = telos_semantic::traits::TraitRef::new(declaration("Parent"), Vec::new());
    with_parent.direct_supertraits = vec![parent.clone()].into_boxed_slice();
    with_parent.transitive_supertraits = vec![parent].into_boxed_slice();
    assert_ne!(
        trait_surface_product_fingerprint(&without_parent, &store),
        trait_surface_product_fingerprint(&with_parent, &store),
        "a marker supertrait changes the formal conformance contract"
    );
}

#[test]
fn trait_surface_fingerprints_survive_type_allocation_shift() {
    let plain = shifted_types(false);
    let shifted = shifted_types(true);
    assert_ne!(plain.int, shifted.int, "fixture must allocate Int in a different slot");

    let left = portable_trait_surface(
        portable_signature(plain.int, plain.string, &[]),
        Some(GenericSignature::with_constraints(
            TypeParameterOwner::Declaration(declaration("Contract")),
            Box::new([]),
            Box::new([GenericConstraint::Subtype {
                lower: TypeTerm::Canonical(plain.int),
                upper: TypeTerm::Canonical(plain.string),
            }]),
        )),
    );
    let right = portable_trait_surface(
        portable_signature(shifted.int, shifted.string, &[]),
        Some(GenericSignature::with_constraints(
            TypeParameterOwner::Declaration(declaration("Contract")),
            Box::new([]),
            Box::new([GenericConstraint::Subtype {
                lower: TypeTerm::Canonical(shifted.int),
                upper: TypeTerm::Canonical(shifted.string),
            }]),
        )),
    );
    assert_eq!(
        trait_surface_product_fingerprint(&left, &plain.store),
        trait_surface_product_fingerprint(&right, &shifted.store),
        "equal trait surfaces must fingerprint equally regardless of TypeId allocation"
    );
    assert_eq!(
        trait_surface_input_fingerprint(&left, &plain.store),
        trait_surface_input_fingerprint(&right, &shifted.store)
    );
}

#[test]
fn trait_surface_fingerprints_track_member_signature_across_stores() {
    let plain = shifted_types(false);
    let shifted = shifted_types(true);

    let int_member = portable_trait_surface(portable_signature(plain.int, plain.string, &[]), None);
    let string_member = portable_trait_surface(portable_signature(shifted.string, shifted.string, &[]), None);
    assert_ne!(
        trait_surface_product_fingerprint(&int_member, &plain.store),
        trait_surface_product_fingerprint(&string_member, &shifted.store),
        "a changed member parameter type must change the trait surface product"
    );
    assert_ne!(
        trait_surface_input_fingerprint(&int_member, &plain.store),
        trait_surface_input_fingerprint(&string_member, &shifted.store)
    );
}

/// Number of independent `TypeId` sites populated by [`typed_body`].
const TYPED_BODY_SITES: usize = 7;

/// Callable analysis with one `TypeId`-bearing entry per walked index.
///
/// Site `flip` (if any) uses the other type, so each site can be mutated
/// independently to prove the fingerprint covers it.
fn typed_body(types: &ShiftedTypes, flip: Option<usize>) -> CallableAnalysis {
    let pick = |site: usize, first: TypeId, second: TypeId| if flip == Some(site) { second } else { first };
    let (int, string) = (types.int, types.string);
    let expression_id = fingerprint_test_expression();
    let binding = telos_semantic::BindingId(1);
    let mut analysis = callable_analysis();

    let mut expression = ExpressionAnalysis::ready(
        expression_id,
        SourceRange { start: 1, end: 4 },
        TypeKnowledge::established(pick(0, int, string), EvidenceOrigin::Flow),
    );
    expression.denotation = Some(SemanticDenotation::TypeForm(pick(1, string, int)));
    analysis.expressions.insert_source(expression_id, expression).expect("source analysis map");

    let mut state = BindingState::new(
        binding,
        "value",
        SourceRange { start: 1, end: 6 },
        None,
        TypeKnowledge::established(pick(2, string, int), EvidenceOrigin::Flow),
        false,
    );
    state.contract = Some(telos_semantic::checker::binding::BindingContract {
        ty: pick(3, int, string),
        origin: telos_semantic::checker::binding::BindingContractOrigin::SourceAnnotation,
        source: None,
    });
    analysis.bindings.insert_source(binding, state).expect("source analysis map");

    Arc::make_mut(&mut analysis.associated_resolutions)
        .insert_source(
            expression_id,
            AssociatedResolution {
                owner_form: int,
                lookup_owner: declaration("Owner"),
                family: None,
                kind: AssociatedResolutionKind::ExactValue {
                    member: fingerprint_test_member(),
                    value_type: pick(4, string, int),
                },
            },
        )
        .expect("source analysis map");

    Arc::make_mut(&mut analysis.family_applications)
        .insert_source(
            expression_id,
            FamilyApplicationResolution {
                family_type: pick(5, int, string),
                kind: FamilyApplicationKind::Associated,
                selector: None,
                selection: FamilyApplicationSelection::Static {
                    operation: FamilyOperationShape::getter(),
                    target: None,
                    callable_type: string,
                    result_type: int,
                },
            },
        )
        .expect("source analysis map");

    Arc::make_mut(&mut analysis.sequence_literals)
        .insert_source(
            expression_id,
            telos_semantic::checker::analysis::SequenceLiteralResolution {
                source_expression: expression_id,
                source_range: SourceRange { start: 1, end: 4 },
                family: telos_semantic::checker::analysis::SequenceLiteralFamily::List,
                result_type: int,
                element_type: pick(6, string, int),
                extent: None,
                construction: telos_semantic::checker::analysis::SequenceConstructionPlan::Expanded,
                exact_expansions: Default::default(),
            },
        )
        .expect("source analysis map");
    analysis
}

#[test]
fn callable_body_product_survives_type_allocation_shift() {
    let plain = shifted_types(false);
    let shifted = shifted_types(true);
    assert_ne!(plain.int, shifted.int, "fixture must allocate Int in a different slot");
    assert_eq!(
        callable_body_product_fingerprint(&typed_body(&plain, None), &plain.store),
        callable_body_product_fingerprint(&typed_body(&shifted, None), &shifted.store),
        "equal analyses must fingerprint equally regardless of TypeId allocation"
    );
}

#[test]
fn callable_body_product_covers_every_typed_site() {
    let shifted = shifted_types(true);
    let base = callable_body_product_fingerprint(&typed_body(&shifted, None), &shifted.store);
    for site in 0..TYPED_BODY_SITES {
        assert_ne!(
            base,
            callable_body_product_fingerprint(&typed_body(&shifted, Some(site)), &shifted.store),
            "changing the type at site {site} must change the product fingerprint"
        );
    }
}

/// Number of independent `TypeId` sites populated by [`typed_static_body`].
const TYPED_STATIC_BODY_SITES: usize = 13;

/// Checked static body with one `TypeId`-bearing entry per walked index.
///
/// Site `flip` (if any) uses the other type, so each site can be mutated
/// independently to prove the fingerprint covers it.
fn typed_static_body(types: &ShiftedTypes, flip: Option<usize>) -> telos_semantic::CheckedStaticBody {
    use telos_semantic::checker::proof_predicate::{ProofPredicateGoal, ProofPredicateResolution};
    use telos_semantic::generic_evidence::GenericConformanceKey;
    use telos_semantic::member_projection::{MemberDeclarationIdentity, MemberProjection, MemberProjectionSubject};
    use telos_semantic::static_definition::{
        CheckedStaticApplication, CheckedStaticApplicationArgument, CheckedStaticConstruction, StaticApplicationId, StaticBodyId, StaticParameter,
    };
    use telos_semantic::types::parameter::GenericParameterMode;
    use telos_semantic::types::type_member::IntrinsicTypeOperation;
    use telos_semantic::{StaticDefinitionBodyRepr, StaticDefinitionSignature, StaticValueDomain};

    let pick = |site: usize, first: TypeId, second: TypeId| if flip == Some(site) { second } else { first };
    let (int, string) = (types.int, types.string);
    let expression_id = fingerprint_test_expression();
    let owner = StaticBodyId(declaration("Definition"));
    let range = SourceRange { start: 1, end: 4 };

    let mut expressions = BTreeMap::new();
    expressions.insert(
        expression_id,
        ExpressionAnalysis::ready(expression_id, range, TypeKnowledge::established(pick(0, int, string), EvidenceOrigin::Flow)),
    );
    let binding = telos_semantic::BindingId(1);
    let bindings = BTreeMap::from([(
        binding,
        BindingState::new(
            binding,
            "value",
            SourceRange { start: 1, end: 6 },
            None,
            TypeKnowledge::established(pick(1, string, int), EvidenceOrigin::Flow),
            false,
        ),
    )]);
    let constructions = BTreeMap::from([(
        expression_id,
        CheckedStaticConstruction {
            expression: expression_id,
            target: fingerprint_test_target("Pair"),
            result_type: pick(2, int, string),
            arguments: Box::new([]),
        },
    )]);
    let projections = BTreeMap::from([(
        expression_id,
        MemberProjection {
            subject: MemberProjectionSubject::Type(pick(3, string, int)),
            member: MemberDeclarationIdentity::Intrinsic(IntrinsicTypeOperation::TuplePositionals),
            arguments: Box::new([]),
            evidence: None,
            result_domain: StaticValueDomain::ValueType(int),
        },
    )]);
    let lanes = BTreeMap::from([(
        expression_id,
        telos_semantic::StaticIterationLaneResolution {
            source_expression: expression_id,
            source_range: range,
            source_type: pick(4, int, string),
            mode: telos_semantic::StaticIterationMode::PackValues,
            item_domain: telos_semantic::StaticIterationItemDomain::Unknown(TypeKnowledge::established(pick(5, string, int), EvidenceOrigin::Flow)),
            item_type_forms: None,
        },
    )]);
    let predicates = BTreeMap::from([(
        expression_id,
        ProofPredicateResolution {
            expression: expression_id,
            range,
            goal: ProofPredicateGoal::Equivalent {
                left: pick(6, int, string),
                right: string,
            },
            result_type: int,
        },
    )]);
    let application = CheckedStaticApplication {
        id: StaticApplicationId {
            body: owner.clone(),
            ordinal: 0,
        },
        expression: expression_id,
        source_range: range,
        target: declaration("Target"),
        signature: StaticDefinitionSignature {
            parameters: Box::new([StaticParameter {
                name: "x".into(),
                domain: StaticValueDomain::ValueType(pick(7, int, string)),
                mode: GenericParameterMode::Single,
                index: 0,
                type_parameter_id: None,
                range,
            }]),
            result_domain: StaticValueDomain::ValueType(int),
            generic_signature: None,
            where_clause: None,
        },
        arguments: Box::new([CheckedStaticApplicationArgument::Kinded {
            parameter_index: 0,
            term: pick(8, string, int),
        }]),
    };
    let dependency = telos_semantic::checker::analysis::SemanticDependency::GenericConformance(GenericConformanceKey::new(
        TypeTerm::Canonical(pick(9, int, string)),
        telos_semantic::traits::TraitRef::new(declaration("Show"), []),
    ));

    telos_semantic::CheckedStaticBody {
        unreachable_statements: Default::default(),
        local_proof_graph: Arc::new(Default::default()),
        owner,
        root: StaticDefinitionBodyRepr::Block(telos_ast::ast::LexicalBlock { body: Vec::new(), range }),
        expressions: Arc::new(expressions.into()),
        bindings: Arc::new(bindings.into()),
        static_operations: Arc::new(BTreeMap::new()),
        static_applications: Arc::from([application]),
        static_constructions: Arc::new(constructions),
        member_projections: Arc::new(projections),
        type_member_projections: Default::default(),
        associated_resolutions: Arc::new(BTreeMap::new().into()),
        callable_reference_resolutions: Arc::new(BTreeMap::new().into()),
        family_applications: Arc::new(BTreeMap::new().into()),
        sequence_literals: Arc::new(BTreeMap::new().into()),
        tuple_constructions: Arc::new(BTreeMap::new().into()),
        type_tests: Arc::new(
            [(
                expression_id,
                telos_semantic::checker::type_test::TypeTestAnalysis {
                    expression: expression_id,
                    source_range: range,
                    subject_type: Some(pick(10, int, string)),
                    target: telos_semantic::checker::type_test::CheckedMembershipTarget::StaticType(pick(11, int, string)),
                    negated: flip == Some(12),
                    classification: telos_semantic::checker::type_test::TypeTestClassification::ProvenTrue,
                },
            )]
            .into_iter()
            .collect(),
        ),
        match_resolutions: Arc::new(BTreeMap::new().into()),
        pattern_site_resolutions: Arc::new(Default::default()),
        static_iteration_lanes: Arc::new(lanes),
        static_iteration_products: Arc::new(Default::default()),
        proof_predicates: Arc::new(predicates),
        parameter_bindings: Arc::new(BTreeMap::new()),
        kinded_parameters: Arc::new(BTreeMap::new()),
        local_slots: Arc::new(BTreeMap::new()),
        static_constant_bindings: Arc::new(BTreeMap::new()),
        static_constant_reads: Arc::from([]),
        module_binding_fingerprint: None,
        input_fingerprint: telos_semantic::db::InputFingerprint::new(0),
        dependencies: Arc::from([dependency]),
        result: StaticValueDomain::ValueType(int),
        diagnostics: Arc::from([]),
    }
}

#[test]
fn checked_static_body_product_survives_type_allocation_shift() {
    let plain = shifted_types(false);
    let shifted = shifted_types(true);
    assert_ne!(plain.int, shifted.int, "fixture must allocate Int in a different slot");
    assert_eq!(
        checked_static_body_product_fingerprint(&typed_static_body(&plain, None), &plain.store, &Default::default(), &Default::default()).unwrap(),
        checked_static_body_product_fingerprint(&typed_static_body(&shifted, None), &shifted.store, &Default::default(), &Default::default()).unwrap(),
        "equal checked bodies must fingerprint equally regardless of TypeId allocation"
    );
}

#[test]
fn checked_static_body_product_covers_unreachable_statement_authority() {
    let types = shifted_types(false);
    let mut body = typed_static_body(&types, None);
    let before = checked_static_body_product_fingerprint(&body, &types.store, &Default::default(), &Default::default()).unwrap();
    let range = body.expressions.values().next().expect("fixture expression").range;
    Arc::make_mut(&mut body.unreachable_statements).insert(range);
    let after = checked_static_body_product_fingerprint(&body, &types.store, &Default::default(), &Default::default()).unwrap();
    assert_ne!(before, after);
}

#[test]
fn checked_static_body_product_covers_every_typed_site() {
    let shifted = shifted_types(true);
    let base = checked_static_body_product_fingerprint(&typed_static_body(&shifted, None), &shifted.store, &Default::default(), &Default::default()).unwrap();
    for site in 0..TYPED_STATIC_BODY_SITES {
        assert_ne!(
            base,
            checked_static_body_product_fingerprint(
                &typed_static_body(&shifted, Some(site)),
                &shifted.store,
                &Default::default(),
                &Default::default()
            )
            .unwrap(),
            "changing the type at site {site} must change the product fingerprint"
        );
    }
}

#[test]
fn static_constant_expected_type_fingerprint_survives_allocation_shift() {
    use telos_semantic::db::fingerprint::static_constant_input_fingerprint;
    let plain = shifted_types(false);
    let shifted = shifted_types(true);
    assert_ne!(plain.int, shifted.int);
    let parsed = parse("1", 0);
    let telos_ast::ast::Statement::Expr { expr, .. } = &parsed.program.statements[0] else {
        panic!("expression")
    };
    let id = telos_semantic::static_constant::StaticConstantId::new(ModuleId::universe_root(), "answer");
    let fingerprint = |types: &ShiftedTypes, expected| static_constant_input_fingerprint(&id, expr, None, Some(expected), &types.store);
    assert_eq!(fingerprint(&plain, plain.int), fingerprint(&shifted, shifted.int));
    assert_ne!(fingerprint(&shifted, shifted.int), fingerprint(&shifted, shifted.string));
}

#[test]
fn declaration_shell_and_inherent_body_context_survive_allocation_shifts() {
    use telos_semantic::db::fingerprint::{RawSlots, declaration_shell_fingerprint_with_digest, inherent_body_context_fingerprint};
    use telos_semantic::impls::InherentBodyContext;

    let mut store_plain = TypeStore::new();
    let int_plain = store_plain.nominal_type(declaration("Int"));
    let arrow_plain = store_plain.arrow_kind([KindId::TYPE], KindId::TYPE);

    let mut store_shifted = TypeStore::new();
    // Shift kinds: allocate an unrelated arrow first
    let _unrelated_kind = store_shifted.arrow_kind([KindId::TYPE_PACK], KindId::TYPE_PACK);
    let arrow_shifted = store_shifted.arrow_kind([KindId::TYPE], KindId::TYPE);

    // Shift types: allocate an unrelated nominal first
    let _unrelated_type = store_shifted.nominal_type(declaration("Unrelated"));
    let int_shifted = store_shifted.nominal_type(declaration("Int"));

    assert_ne!(arrow_plain, arrow_shifted, "kinds must have different KindId slots");
    assert_ne!(int_plain, int_shifted, "types must have different TypeId slots");

    // 1. DeclarationTypeInfo with shifted kind
    let mut shell_plain = declaration_shell();
    shell_plain.kind = arrow_plain;

    let mut shell_shifted = declaration_shell();
    shell_shifted.kind = arrow_shifted;

    // Portable fingerprints must match
    assert_eq!(
        declaration_shell_product_fingerprint(&shell_plain, &store_plain),
        declaration_shell_product_fingerprint(&shell_shifted, &store_shifted),
        "declaration shell product fingerprint must be invariant to kind allocation order"
    );
    assert_eq!(
        declaration_shell_input_fingerprint(&shell_plain, &store_plain),
        declaration_shell_input_fingerprint(&shell_shifted, &store_shifted),
        "declaration shell input fingerprint must be invariant to kind allocation order"
    );

    // RawSlots must differ, proving that raw slot hashing discriminates the shift
    let raw_plain = declaration_shell_fingerprint_with_digest(&shell_plain, &RawSlots);
    let raw_shifted = declaration_shell_fingerprint_with_digest(&shell_shifted, &RawSlots);
    assert_ne!(raw_plain, raw_shifted, "RawSlots must produce different hashes when KindId allocation shifts");

    // 2. InherentBodyContext with shifted TypeId
    let context_plain = InherentBodyContext {
        generic_signature: None,
        covering: None,
        source_target_head: int_plain,
    };
    let context_shifted = InherentBodyContext {
        generic_signature: None,
        covering: None,
        source_target_head: int_shifted,
    };

    assert_eq!(
        inherent_body_context_fingerprint(&context_plain, &store_plain),
        inherent_body_context_fingerprint(&context_shifted, &store_shifted),
        "inherent body context fingerprint must be invariant to TypeId allocation order"
    );
}
