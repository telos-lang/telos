use crate::semantic::incremental::support;
use std::sync::Arc;
use telos_common::selector::{Selector, SelectorSlot};
use telos_modules::identity::{ModuleComponent, ModuleId, ModulePath, ResolvedProjectId};
use telos_modules::linker::{ImportBindingId, LinkedReadSpec, SymbolId};
use telos_semantic::checker::analysis::SemanticDependency;
use telos_semantic::db::{CancellationToken, QueryBudget, QueryOutcome};
use telos_semantic::diagnostic::DiagnosticCode;
use telos_semantic::identity::{DeclarationId, DispatchSide, FieldId};
use telos_semantic::session::SemanticWorkspaceSession;
use telos_semantic::static_constant::StaticConstantId;
use telos_semantic::static_eval::residual::{StaticResidualParameter, StaticResidualStore};
use telos_semantic::static_eval::{StaticEvalError, StaticEvalOutcome, StaticEvaluator};
use telos_semantic::static_value::{StaticInt, StaticSequenceFamily, StaticValueData};
use telos_semantic::types::store::TypeData;

fn test_module() -> ModuleId {
    ModuleId::resolved(
        ResolvedProjectId::from_raw(1),
        ModulePath::from_components(vec![ModuleComponent::from_identifier("main").unwrap()]),
    )
}

fn registered_query_projects() -> (tempfile::TempDir, telos_modules::ProjectUniverse) {
    let root = tempfile::tempdir().unwrap();
    std::fs::write(root.path().join("main.telos"), "const A: Int = 1\n").unwrap();
    let mut projects = telos_modules::ProjectUniverse::new();
    let id = projects.load_synthetic_root("test", root.path(), "main").unwrap();
    assert_eq!(id, ResolvedProjectId::from_raw(1));
    (root, projects)
}

// These fixtures publish real StaticConstant owner fingerprints. The generic
// incremental helper deliberately has no registered projects; supply the
// stable test project here without weakening production identity validation.
thread_local! {
    static STATIC_CONSTANT_FIXTURE_PROJECT: (tempfile::TempDir, telos_modules::ProjectUniverse) = registered_query_projects();
}

fn multi_module_input(modules: Vec<(ModuleId, String)>, generation: u64) -> telos_semantic::workspace::SemanticWorkspaceInput {
    let input = support::multi_module_input(modules, generation);
    let mut linked = (*input.linked).clone();
    STATIC_CONSTANT_FIXTURE_PROJECT.with(|(_, projects)| {
        linked.universe = Arc::new(projects.clone());
    });
    telos_semantic::workspace::SemanticWorkspaceInput::new(Arc::new(linked), input.sources, generation)
}

fn single_module_input(module: ModuleId, source: &str, generation: u64) -> telos_semantic::workspace::SemanticWorkspaceInput {
    multi_module_input(vec![(module, source.to_owned())], generation)
}

#[test]
fn test_literal_const() {
    let module = test_module();
    let mut session = SemanticWorkspaceSession::new();
    let update = session
        .update(single_module_input(module.clone(), "const A: Int = 42\n", 1))
        .expect("semantic test update should succeed");
    assert!(!update.snapshot.has_errors(), "diagnostics: {:?}", update.snapshot.diagnostics);

    let id = StaticConstantId::new(module.clone(), "A");
    let product = update.snapshot.static_constant(&id).expect("static constant A");
    assert!(product.is_successful());
    let val_ref = product.value().expect("value");
    let val = update.snapshot.static_values().get(val_ref).expect("value data");
    assert_eq!(val, &StaticValueData::Int(StaticInt::Small(42)));
}

#[test]
fn product_constant_reduces_to_canonical_data_value() {
    let module = test_module();
    let (_root, projects) = registered_query_projects();
    let _identity = telos_semantic::metadata::stable_identity::artifact_scope::ArtifactIdentityScope::enter(&projects, None);
    let source = "const data Point(_ x: Int, _ y: Int)\nconst point = Point(3, 5)\n";
    let snapshot = SemanticWorkspaceSession::new()
        .update(single_module_input(module.clone(), source, 1))
        .expect("semantic test update succeeds")
        .snapshot;
    assert!(!snapshot.has_errors(), "diagnostics: {:?}", snapshot.diagnostics);
    let product = snapshot.static_constant(&StaticConstantId::new(module, "point")).expect("constant product");
    assert!(product.is_successful(), "constant did not reduce: {:?}", product.outcome);
    let StaticValueData::Data(id) = snapshot.static_values().get(product.value().expect("static value")).expect("value data") else {
        panic!("point must be a canonical static Data value");
    };
    let data = snapshot.static_values().get_data(*id).expect("Data value");
    let values = data
        .components
        .iter()
        .map(|(_, value)| snapshot.static_values().get(*value).unwrap().clone())
        .collect::<Vec<_>>();
    assert_eq!(
        values,
        vec![StaticValueData::Int(StaticInt::Small(3)), StaticValueData::Int(StaticInt::Small(5))]
    );
}

#[test]
fn symbolic_constant_fingerprint_does_not_depend_on_residual_allocation() {
    let module = test_module();
    let mut session = SemanticWorkspaceSession::new();
    let snapshot = session.update(single_module_input(module.clone(), "const A: Int = 1\n", 1)).unwrap().snapshot;
    let original = snapshot.static_constant(&StaticConstantId::new(module, "A")).expect("static constant product");
    let parameter = StaticResidualParameter {
        owner: DeclarationId::new(ModuleId::universe_root(), "Input".into()),
        index: 0,
        domain: telos_semantic::static_domain::StaticValueDomain::Kind(telos_semantic::types::id::KindId::TYPE),
    };
    let mut first_store = StaticResidualStore::new();
    let first_ref = first_store.parameter(parameter.clone(), &mut QueryBudget::default()).unwrap();
    let mut second_store = StaticResidualStore::new();
    let decoy = StaticResidualParameter { index: 1, ..parameter.clone() };
    second_store.parameter(decoy, &mut QueryBudget::default()).unwrap();
    let second_ref = second_store.parameter(parameter, &mut QueryBudget::default()).unwrap();

    let mut first = original.as_ref().clone();
    first.outcome = StaticEvalOutcome::Symbolic(first_ref);
    first.residuals = Some(Arc::new(first_store));
    first.value = None;
    let mut second = first.clone();
    second.outcome = StaticEvalOutcome::Symbolic(second_ref);
    second.residuals = Some(Arc::new(second_store));
    let (_root, projects) = registered_query_projects();
    let left = telos_semantic::db::fingerprint::static_constant_product_fingerprint(&first, snapshot.static_values(), snapshot.store(), &projects).unwrap();
    let right = telos_semantic::db::fingerprint::static_constant_product_fingerprint(&second, snapshot.static_values(), snapshot.store(), &projects).unwrap();
    assert_eq!(left, right, "equivalent residual DAGs must publish the same product fingerprint");
    first.residuals = None;
    assert!(
        telos_semantic::db::fingerprint::static_constant_product_fingerprint(&first, snapshot.static_values(), snapshot.store(), &projects).is_err(),
        "publication must fail closed when a symbolic product loses its residual store"
    );
}

#[test]
fn symbolic_constant_fingerprint_uses_logical_project_identity() {
    let root = tempfile::tempdir().unwrap();
    std::fs::write(root.path().join("main.telos"), "const A: Int = 1\n").unwrap();
    let other_root = tempfile::tempdir().unwrap();
    let mut first_projects = telos_modules::ProjectUniverse::new();
    let first_id = first_projects.load_synthetic_root("same", root.path(), "main").unwrap();
    let mut second_projects = telos_modules::ProjectUniverse::new();
    second_projects.load_synthetic_root("decoy", other_root.path(), "main").unwrap();
    let second_id = second_projects.load_synthetic_root("same", root.path(), "main").unwrap();
    assert_ne!(first_id, second_id);

    let mut session = SemanticWorkspaceSession::new();
    let snapshot = session.update(single_module_input(test_module(), "const A: Int = 1\n", 1)).unwrap().snapshot;
    let original = snapshot.static_constant(&StaticConstantId::new(test_module(), "A")).unwrap();
    let mut residuals = StaticResidualStore::new();
    let reference = residuals
        .parameter(
            StaticResidualParameter {
                owner: DeclarationId::new(ModuleId::universe_root(), "Input".into()),
                index: 0,
                domain: telos_semantic::static_domain::StaticValueDomain::Kind(telos_semantic::types::id::KindId::TYPE),
            },
            &mut QueryBudget::default(),
        )
        .unwrap();
    let mut first = original.as_ref().clone();
    first.id = StaticConstantId::new(
        ModuleId::resolved(first_id, ModulePath::from_components(vec![ModuleComponent::from_identifier("main").unwrap()])),
        "A",
    );
    first.outcome = StaticEvalOutcome::Symbolic(reference);
    first.residuals = Some(Arc::new(residuals));
    first.value = None;
    let mut second = first.clone();
    second.id = StaticConstantId::new(
        ModuleId::resolved(second_id, ModulePath::from_components(vec![ModuleComponent::from_identifier("main").unwrap()])),
        "A",
    );
    let fingerprint = telos_semantic::db::fingerprint::static_constant_product_fingerprint;
    assert_eq!(
        fingerprint(&first, snapshot.static_values(), snapshot.store(), &first_projects).unwrap(),
        fingerprint(&second, snapshot.static_values(), snapshot.store(), &second_projects).unwrap(),
        "allocation order of ProjectUniverse IDs cannot change a symbolic root product"
    );
}

#[test]
fn symbolic_constant_fingerprint_projects_value_meaning_across_value_stores() {
    use telos_semantic::static_eval::residual::{StaticEvalTerm, StaticResidualApplication};

    let mut session = SemanticWorkspaceSession::new();
    let snapshot = session.update(single_module_input(test_module(), "const A: Int = 1\n", 1)).unwrap().snapshot;
    let original = snapshot.static_constant(&StaticConstantId::new(test_module(), "A")).unwrap();
    let (_root, projects) = registered_query_projects();
    let owner = DeclarationId::new(ModuleId::universe_root(), "Application".into());

    let mut first_values = telos_semantic::static_value::StaticValueStore::new();
    let first_true = first_values.intern_bool(true);
    let mut second_values = telos_semantic::static_value::StaticValueStore::new();
    second_values.intern_int(500);
    let second_true = second_values.intern_bool(true);
    let second_false = second_values.intern_bool(false);

    let make = |value, owner: DeclarationId| {
        let mut store = StaticResidualStore::new();
        let residual = store
            .apply(
                StaticResidualApplication {
                    definition: owner,
                    arguments: Box::new([StaticEvalTerm::Value(value)]),
                    environment: Default::default(),
                },
                telos_semantic::static_domain::StaticValueDomain::Kind(telos_semantic::types::id::KindId::TYPE),
                &mut QueryBudget::default(),
            )
            .unwrap();
        let mut product = original.as_ref().clone();
        product.outcome = StaticEvalOutcome::Symbolic(residual);
        product.residuals = Some(Arc::new(store));
        product.value = None;
        product
    };
    let first = make(first_true, owner.clone());
    let second = make(second_true, owner.clone());
    let different = make(second_false, owner);
    let fingerprint = telos_semantic::db::fingerprint::static_constant_product_fingerprint;
    let left = fingerprint(&first, &first_values, snapshot.store(), &projects).unwrap();
    assert_eq!(left, fingerprint(&second, &second_values, snapshot.store(), &projects).unwrap());
    assert_ne!(left, fingerprint(&different, &second_values, snapshot.store(), &projects).unwrap());
}

#[test]
fn symbolic_constant_fingerprint_projects_type_meaning_across_type_stores() {
    let module = test_module();
    let mut session = SemanticWorkspaceSession::new();
    let snapshot = session.update(single_module_input(module.clone(), "const A: Int = 1\n", 1)).unwrap().snapshot;
    let original = snapshot.static_constant(&StaticConstantId::new(module, "A")).unwrap();
    let int_decl = telos_semantic::core_surface::identity::CoreDeclarationIds::default().int;
    let original_int = snapshot.declarations.form(&int_decl).expect("canonical Int type");
    let mut independent = telos_semantic::types::store::TypeStore::new();
    independent.nominal_type(DeclarationId::new(ModuleId::universe_root(), "AllocationDecoy".into()));
    let independent_int = independent.nominal_type(int_decl);
    assert_ne!(original_int, independent_int, "two stores must use different arena IDs for the discriminator");

    let owner = DeclarationId::new(ModuleId::universe_root(), "Open".into());
    let mut first_store = StaticResidualStore::new();
    let first_ref = first_store
        .parameter(
            StaticResidualParameter {
                owner: owner.clone(),
                index: 0,
                domain: telos_semantic::static_domain::StaticValueDomain::ValueType(original_int),
            },
            &mut QueryBudget::default(),
        )
        .unwrap();
    let mut second_store = StaticResidualStore::new();
    let second_ref = second_store
        .parameter(
            StaticResidualParameter {
                owner,
                index: 0,
                domain: telos_semantic::static_domain::StaticValueDomain::ValueType(independent_int),
            },
            &mut QueryBudget::default(),
        )
        .unwrap();
    let mut first = original.as_ref().clone();
    // Checked authority from the snapshot contains snapshot-local TypeIds.
    first.checked = None;
    first.authority = None;
    first.outcome = StaticEvalOutcome::Symbolic(first_ref);
    first.residuals = Some(Arc::new(first_store));
    first.value = None;
    let mut second = first.clone();
    second.outcome = StaticEvalOutcome::Symbolic(second_ref);
    second.residuals = Some(Arc::new(second_store));
    let (_root, projects) = registered_query_projects();
    let values = snapshot.static_values();
    let fingerprint = telos_semantic::db::fingerprint::static_constant_product_fingerprint;
    assert_eq!(
        fingerprint(&first, values, snapshot.store(), &projects).unwrap(),
        fingerprint(&second, values, &independent, &projects).unwrap(),
        "equal nominal meanings must not inherit different TypeId allocations"
    );
}

#[test]
fn symbolic_constant_fingerprint_projects_pack_result_type_and_ordered_lanes() {
    use telos_semantic::static_eval::residual::StaticEvalTerm;
    use telos_semantic::types::store::PackTypeElement;

    let mut session = SemanticWorkspaceSession::new();
    let snapshot = session.update(single_module_input(test_module(), "const A: Int = 1\n", 1)).unwrap().snapshot;
    let original = snapshot.static_constant(&StaticConstantId::new(test_module(), "A")).unwrap();
    let (_root, projects) = registered_query_projects();
    let int_decl = telos_semantic::core_surface::identity::CoreDeclarationIds::default().int;
    let mut left_types = snapshot.store().clone();
    let left_int = Arc::make_mut(&mut left_types).nominal_type(int_decl.clone());
    let left_pack_type = Arc::make_mut(&mut left_types)
        .pack(Box::new([
            PackTypeElement::unlabeled(left_int),
            PackTypeElement::labeled("first".into(), left_int),
            PackTypeElement::labeled("second".into(), left_int),
        ]))
        .unwrap();
    let mut right_types = telos_semantic::types::store::TypeStore::new();
    right_types.nominal_type(DeclarationId::new(ModuleId::universe_root(), "Decoy".into()));
    let right_int = right_types.nominal_type(int_decl);
    let right_pack_type = right_types
        .pack(Box::new([
            PackTypeElement::unlabeled(right_int),
            PackTypeElement::labeled("first".into(), right_int),
            PackTypeElement::labeled("second".into(), right_int),
        ]))
        .unwrap();
    assert_ne!(left_pack_type, right_pack_type);

    let make = |int_type, pack_type, decoy| {
        let mut values = telos_semantic::static_value::StaticValueStore::new();
        if decoy {
            values.intern_int(999);
        }
        let one = values.intern_int(1);
        let two = values.intern_int(2);
        let mut residuals = StaticResidualStore::new();
        if decoy {
            residuals
                .parameter(
                    StaticResidualParameter {
                        owner: DeclarationId::new(ModuleId::universe_root(), "Decoy".into()),
                        index: 0,
                        domain: telos_semantic::static_domain::StaticValueDomain::ValueType(int_type),
                    },
                    &mut QueryBudget::default(),
                )
                .unwrap();
        }
        let input = residuals
            .parameter(
                StaticResidualParameter {
                    owner: DeclarationId::new(ModuleId::universe_root(), "Input".into()),
                    index: 0,
                    domain: telos_semantic::static_domain::StaticValueDomain::ValueType(int_type),
                },
                &mut QueryBudget::default(),
            )
            .unwrap();
        let pack = residuals
            .pack(
                Box::new([StaticEvalTerm::Residual(input)]),
                Box::new([Box::<str>::from("first"), Box::<str>::from("second")]),
                Box::new([StaticEvalTerm::Value(one), StaticEvalTerm::Value(two)]),
                pack_type,
                &mut QueryBudget::default(),
            )
            .unwrap();
        let mut product = original.as_ref().clone();
        // This residual is constructed independently of the snapshot's checked body.
        product.checked = None;
        product.authority = None;
        product.outcome = StaticEvalOutcome::Symbolic(pack);
        product.residuals = Some(Arc::new(residuals));
        product.value = None;
        (product, values)
    };
    let (left, left_values) = make(left_int, left_pack_type, false);
    let (right, right_values) = make(right_int, right_pack_type, true);
    let fingerprint = telos_semantic::db::fingerprint::static_constant_product_fingerprint;
    let expected = fingerprint(&left, &left_values, &left_types, &projects).unwrap();
    assert_eq!(
        expected,
        fingerprint(&right, &right_values, &right_types, &projects).unwrap(),
        "Pack result type, symbolic input and ordered Symbol lanes must fingerprint by meaning"
    );
    let mut different_types = right_types.clone();
    let swapped_type = different_types
        .pack(Box::new([
            PackTypeElement::unlabeled(right_int),
            PackTypeElement::labeled("second".into(), right_int),
            PackTypeElement::labeled("first".into(), right_int),
        ]))
        .unwrap();
    let (different, different_values) = make(right_int, swapped_type, false);
    assert_ne!(
        expected,
        fingerprint(&different, &different_values, &different_types, &projects).unwrap(),
        "a distinct checked Pack result type must change the symbolic product fingerprint"
    );
}

#[test]
fn symbolic_constant_fingerprint_walks_deep_residual_dag_without_host_recursion() {
    use telos_semantic::static_eval::residual::{StaticEvalTerm, StaticResidualApplication};

    let module = test_module();
    let mut session = SemanticWorkspaceSession::new();
    let snapshot = session.update(single_module_input(module.clone(), "const A: Int = 1\n", 1)).unwrap().snapshot;
    let original = snapshot.static_constant(&StaticConstantId::new(module, "A")).unwrap();
    let owner = DeclarationId::new(ModuleId::universe_root(), "Deep".into());
    let mut store = StaticResidualStore::new();
    let mut budget = QueryBudget::default();
    let mut current = store
        .parameter(
            StaticResidualParameter {
                owner: owner.clone(),
                index: 0,
                domain: telos_semantic::static_domain::StaticValueDomain::Kind(telos_semantic::types::id::KindId::TYPE),
            },
            &mut budget,
        )
        .unwrap();
    for _ in 0..4096 {
        current = store
            .apply(
                StaticResidualApplication {
                    definition: owner.clone(),
                    arguments: Box::new([StaticEvalTerm::Residual(current)]),
                    environment: Default::default(),
                },
                telos_semantic::static_domain::StaticValueDomain::Kind(telos_semantic::types::id::KindId::TYPE),
                &mut budget,
            )
            .unwrap();
    }
    let mut product = original.as_ref().clone();
    product.outcome = StaticEvalOutcome::Symbolic(current);
    product.residuals = Some(Arc::new(store));
    product.value = None;
    let (_root, projects) = registered_query_projects();
    telos_semantic::db::fingerprint::static_constant_product_fingerprint(&product, snapshot.static_values(), snapshot.store(), &projects)
        .expect("deep but bounded residual must fingerprint without host recursion");
}

#[test]
fn test_computed_const() {
    let module = test_module();
    let mut session = SemanticWorkspaceSession::new();
    let update = session
        .update(single_module_input(module.clone(), "const A: Int = 10 + 20\n", 1))
        .expect("semantic test update should succeed");
    assert!(!update.snapshot.has_errors(), "diagnostics: {:?}", update.snapshot.diagnostics);

    let id = StaticConstantId::new(module.clone(), "A");
    let product = update.snapshot.static_constant(&id).expect("static constant A");
    assert!(product.is_successful());
    let val_ref = product.value().expect("value");
    let val = update.snapshot.static_values().get(val_ref).expect("value data");
    assert_eq!(val, &StaticValueData::Int(StaticInt::Small(30)));
}

#[test]
fn test_static_sequence_constants_reduce_through_checked_array_and_vector_products() {
    let module = test_module();
    let source = r#"
const array_value: Array<Int> = <Int>[1, 2]
const vector_value: Vector<Int, 2> = <Int, 2>[3, 4]
const nested_value: Array<Array<Int>> = [<Int>[5], <Int>[6]]
const empty_vector: Vector<Int, 0> = []
const tuple_source: (Int, Int) = (7, 8)
const tuple_expanded: Array<Int> = [*tuple_source]
const vector_source: Vector<Int, 2> = <Int, 2>[9, 10]
const vector_expanded: Vector<Int, 2> = <Int, 2>[*vector_source]
"#;
    let update = SemanticWorkspaceSession::new()
        .update(single_module_input(module.clone(), source, 1))
        .expect("semantic test update should succeed");
    assert!(!update.snapshot.has_errors(), "diagnostics: {:?}", update.snapshot.diagnostics);

    let family_and_elements = |name: &str| {
        let product = update
            .snapshot
            .static_constant(&StaticConstantId::new(module.clone(), name))
            .unwrap_or_else(|| panic!("missing static constant {name}"));
        assert!(product.is_successful(), "{name} did not reduce: {:?}", product.outcome);
        let StaticValueData::Sequence(id) = update.snapshot.static_values().get(product.value().unwrap()).unwrap() else {
            panic!("{name} must be a canonical StaticSequence")
        };
        let sequence = update.snapshot.static_values().get_sequence(*id).unwrap();
        let children = sequence
            .elements()
            .iter()
            .map(|child| update.snapshot.static_values().get(*child).unwrap().clone())
            .collect::<Vec<_>>();
        (sequence.family(), children)
    };

    assert_eq!(
        family_and_elements("array_value"),
        (
            StaticSequenceFamily::Array,
            vec![StaticValueData::Int(StaticInt::Small(1)), StaticValueData::Int(StaticInt::Small(2)),]
        )
    );
    assert_eq!(
        family_and_elements("vector_value"),
        (
            StaticSequenceFamily::Vector,
            vec![StaticValueData::Int(StaticInt::Small(3)), StaticValueData::Int(StaticInt::Small(4)),]
        )
    );
    let (nested_family, nested_elements) = family_and_elements("nested_value");
    assert_eq!(nested_family, StaticSequenceFamily::Array);
    assert_eq!(nested_elements.len(), 2);
    for child in nested_elements {
        let StaticValueData::Sequence(id) = child else {
            panic!("nested child must remain a canonical sequence")
        };
        assert_eq!(update.snapshot.static_values().get_sequence(id).unwrap().family(), StaticSequenceFamily::Array);
    }
    assert_eq!(family_and_elements("empty_vector"), (StaticSequenceFamily::Vector, Vec::new()));
    assert_eq!(
        family_and_elements("tuple_expanded"),
        (
            StaticSequenceFamily::Array,
            vec![StaticValueData::Int(StaticInt::Small(7)), StaticValueData::Int(StaticInt::Small(8)),]
        )
    );
    assert_eq!(
        family_and_elements("vector_expanded"),
        (
            StaticSequenceFamily::Vector,
            vec![StaticValueData::Int(StaticInt::Small(9)), StaticValueData::Int(StaticInt::Small(10)),]
        )
    );
}

#[test]
fn test_static_sequence_list_and_missing_proof_fail_closed() {
    let module = test_module();
    let update = SemanticWorkspaceSession::new()
        .update(single_module_input(module.clone(), "const legacy: List<Int> = [1, 2]\n", 1))
        .expect("semantic test update should succeed");
    let product = update
        .snapshot
        .static_constant(&StaticConstantId::new(module, "legacy"))
        .expect("List constant product");
    assert_eq!(
        product.outcome,
        StaticEvalOutcome::Invalid(StaticEvalError::UnsupportedExpression),
        "static List literals must not acquire frozen Sequence semantics"
    );
    assert!(product.value().is_none());

    let module = test_module();
    let update = SemanticWorkspaceSession::new()
        .update(single_module_input(module.clone(), "const value: Array<Int> = <Int>[1, 2]\n", 1))
        .expect("semantic test update should succeed");
    let product = update
        .snapshot
        .static_constant(&StaticConstantId::new(module, "value"))
        .expect("Array constant product");
    assert!(product.is_successful(), "setup constant should reduce: {:?}", product.outcome);

    let mut missing_proof = product.checked.as_ref().unwrap().as_ref().clone();
    let mut checked_expression = missing_proof.expression.clone();
    checked_expression.sequence_literals = Arc::new(Default::default());
    missing_proof.expression = checked_expression;
    let mut values = telos_semantic::static_value::StaticValueStore::new();
    let outcome = StaticEvaluator::for_constant(&missing_proof, &mut values, &mut QueryBudget::default(), &CancellationToken::new())
        .with_type_store(update.snapshot.store())
        .evaluate();
    assert_eq!(outcome, StaticEvalOutcome::Invalid(StaticEvalError::UnsupportedExpression));
    assert_eq!(values.len(), 0, "a missing checker product must stop before child/root publication");
}

#[test]
fn test_static_sequence_budget_and_cancellation_do_not_publish_roots() {
    let module = test_module();
    let update = SemanticWorkspaceSession::new()
        .update(single_module_input(module.clone(), "const value: Array<Int> = <Int>[1, 2, 3, 4]\n", 1))
        .expect("semantic test update should succeed");
    let product = update
        .snapshot
        .static_constant(&StaticConstantId::new(module, "value"))
        .expect("Array constant product");
    assert!(product.is_successful(), "setup constant should reduce: {:?}", product.outcome);

    let mut values = telos_semantic::static_value::StaticValueStore::new();
    let mut budget = QueryBudget::default();
    let bounded = StaticEvaluator::for_constant(product.checked.as_deref().unwrap(), &mut values, &mut budget, &CancellationToken::new())
        .with_static_limits(telos_semantic::static_eval::budget::StaticEvalLimits {
            max_fuel: 0,
            ..Default::default()
        })
        .with_type_store(update.snapshot.store())
        .evaluate();
    assert!(matches!(bounded, StaticEvalOutcome::BudgetExceeded(_)));
    assert_eq!(values.len(), 0, "budget exhaustion must precede sequence-root publication");

    let cancellation = CancellationToken::new();
    cancellation.cancel();
    let mut cancelled_values = telos_semantic::static_value::StaticValueStore::new();
    let cancelled = StaticEvaluator::for_constant(
        product.checked.as_deref().unwrap(),
        &mut cancelled_values,
        &mut QueryBudget::default(),
        &cancellation,
    )
    .with_type_store(update.snapshot.store())
    .evaluate();
    assert_eq!(cancelled, StaticEvalOutcome::Cancelled);
    assert_eq!(cancelled_values.len(), 0, "cancellation must not publish a sequence root");
}

#[test]
fn test_unconstrained_empty_static_sequence_remains_diagnostic_after_cutover() {
    let module = test_module();
    let update = SemanticWorkspaceSession::new()
        .update(single_module_input(module.clone(), "const empty = []\n", 1))
        .expect("semantic test update should succeed");
    let diagnostics = update
        .snapshot
        .diagnostics
        .get(&module)
        .expect("diagnostics for underconstrained empty literal");
    assert!(
        diagnostics
            .iter()
            .any(|diagnostic| diagnostic.code == DiagnosticCode::GenericInferenceUnderconstrained),
        "an empty static literal without result evidence must remain underconstrained: {diagnostics:?}"
    );
    if let Some(product) = update.snapshot.static_constant(&StaticConstantId::new(module, "empty")) {
        assert!(!product.is_successful(), "underconstrained empty literal must not publish a static value");
    }
}

#[test]
fn test_bare_static_sequence_defaults_to_exact_vector() {
    let module = test_module();
    let update = SemanticWorkspaceSession::new()
        .update(single_module_input(module.clone(), "const values = [11, 12, 13]\n", 1))
        .expect("semantic test update should succeed");
    assert!(!update.snapshot.has_errors(), "diagnostics: {:?}", update.snapshot.diagnostics);

    let product = update
        .snapshot
        .static_constant(&StaticConstantId::new(module, "values"))
        .expect("static constant values");
    assert!(product.is_successful(), "static Vector should reduce: {:?}", product.outcome);
    let value = update
        .snapshot
        .static_values()
        .get(product.value().expect("Vector value"))
        .expect("static sequence value");
    let StaticValueData::Sequence(id) = value else {
        panic!("bare static bracket must publish a canonical Vector sequence")
    };
    let sequence = update.snapshot.static_values().get_sequence(*id).expect("Vector sequence");
    assert_eq!(sequence.family(), StaticSequenceFamily::Vector);
    assert_eq!(sequence.elements().len(), 3);
    let (_, arguments) = update
        .snapshot
        .store
        .applied_nominal_static_parts(sequence.result_type())
        .expect("applied Vector type");
    assert!(matches!(arguments[1], telos_semantic::types::store::StaticArgument::Value(_)));
    let extent = update.snapshot.store.int_argument_value(arguments[1]).expect("exact Vector extent");
    assert_eq!(extent.to_bigint(), 3.into());
}

#[test]
fn test_static_bracket_support_does_not_authorize_collection_constructors() {
    for (name, source) in [
        ("Array", "const value: Array<Int> = Array<Int>()\n"),
        ("Vector", "const value: Vector<Int, 0> = Vector<Int, 0>()\n"),
    ] {
        let module = test_module();
        let update = SemanticWorkspaceSession::new()
            .update(single_module_input(module.clone(), source, 1))
            .expect("semantic test update should succeed");
        let product = update.snapshot.static_constant(&StaticConstantId::new(module, "value"));
        assert!(
            update.snapshot.has_errors() || product.is_none_or(|product| !product.is_successful()),
            "{name}.new must not become statically authorized through bracket support"
        );
        if let Some(product) = product {
            assert!(product.value().is_none(), "{name}.new must not publish a static sequence");
        }
    }
}

#[test]
fn test_constant_annotation_projects_a_reduced_constant_record_key() {
    let module = test_module();
    let mut session = SemanticWorkspaceSession::new();
    let source = "const Key: Symbol = #token\nconst Value: { [Key]: Int } = { [#token]: 1 }\n";

    let update = session
        .update(single_module_input(module.clone(), source, 1))
        .expect("semantic test update should succeed");
    assert!(
        !update.snapshot.has_errors(),
        "computed key annotation should form after Key reduces: {:?}",
        update.snapshot.diagnostics
    );

    let value = update
        .snapshot
        .static_constant(&StaticConstantId::new(module, "Value"))
        .expect("Value constant product");
    assert!(value.is_successful());
    assert!(
        value
            .checked
            .as_ref()
            .unwrap()
            .dependencies
            .contains(&SemanticDependency::StaticConstant(StaticConstantId::new(test_module(), "Key"))),
        "the published Value product must retain its exact computed-key dependency"
    );
}

#[test]
fn test_field_signature_projects_a_cold_computed_record_key() {
    let module = test_module();
    let mut session = SemanticWorkspaceSession::new();
    let source = "const Key: Symbol = #token\nclass Box {\n  _value: { [Key]: Int }\n}\n";
    let update = session
        .update(single_module_input(module.clone(), source, 1))
        .expect("semantic test update should succeed");
    assert!(!update.snapshot.has_errors(), "diagnostics: {:?}", update.snapshot.diagnostics);

    let field = FieldId::new(DeclarationId::new(module, "Box".into()), "_value", DispatchSide::Instance);
    let signature = update.snapshot.field_signatures.get(&field).expect("field signature");
    let ty = signature.declared_type.to_knowledge().ty().expect("field type should be known");
    let TypeData::Record(row) = update.snapshot.store.get(ty) else {
        panic!("computed-key field annotation should publish a Record type")
    };
    assert_eq!(
        update.snapshot.store.record_row(*row).fields[0].key,
        telos_semantic::field_key::FieldKey::symbol("token")
    );
    assert!(
        session
            .db()
            .index()
            .dependencies_of(&telos_semantic::db::QueryKey::FieldSignature(field))
            .is_some_and(|dependencies| dependencies
                .iter()
                .any(|edge| { edge.dependency == telos_semantic::db::QueryKey::StaticConstant(StaticConstantId::new(test_module(), "Key")) }))
    );
}

#[test]
fn test_field_signature_key_edit_matches_cold_surface_and_invalidates_exactly() {
    let module = test_module();
    let field = FieldId::new(DeclarationId::new(module.clone(), "Box".into()), "_value", DispatchSide::Instance);
    let source_a = "const Key: Symbol = #first\nclass Box {\n  _value: { [Key]: Int }\n}\n";
    let source_b = "const Key: Symbol = #second\nclass Box {\n  _value: { [Key]: Int }\n}\n";
    let mut incremental = SemanticWorkspaceSession::new();
    let first = incremental
        .update(single_module_input(module.clone(), source_a, 1))
        .expect("semantic test update should succeed");
    assert!(!first.snapshot.has_errors(), "diagnostics: {:?}", first.snapshot.diagnostics);
    let signature_a = first.snapshot.field_signatures.get(&field).cloned().expect("field signature revision 1");

    let updated = incremental
        .update(single_module_input(module.clone(), source_b, 2))
        .expect("semantic test update should succeed");
    assert!(!updated.snapshot.has_errors(), "diagnostics: {:?}", updated.snapshot.diagnostics);
    let signature_b = updated.snapshot.field_signatures.get(&field).expect("field signature revision 2");
    assert_ne!(signature_a, *signature_b, "the owner signature must change with its selected key");
    let ty = signature_b.declared_type.to_knowledge().ty().expect("field type");
    let TypeData::Record(row) = updated.snapshot.store.get(ty) else {
        panic!("field annotation must remain a Record type")
    };
    assert_eq!(
        updated.snapshot.store.record_row(*row).fields[0].key,
        telos_semantic::field_key::FieldKey::symbol("second")
    );

    let surface = updated.snapshot.dispatch.get_surface(&field.owner).expect("declaration surface");
    let surfaced = surface.get_field(DispatchSide::Instance, "_value").expect("surface field");
    let TypeData::Record(surface_row) = updated.snapshot.store.get(surfaced.ty().expect("surface field type")) else {
        panic!("surface field must consume the canonical computed-key signature")
    };
    assert_eq!(
        updated.snapshot.store.record_row(*surface_row).fields[0].key,
        telos_semantic::field_key::FieldKey::symbol("second")
    );

    let cold = SemanticWorkspaceSession::new()
        .update(single_module_input(module, source_b, 1))
        .expect("semantic test update should succeed");
    assert!(!cold.snapshot.has_errors(), "cold diagnostics: {:?}", cold.snapshot.diagnostics);
    let cold_signature = cold.snapshot.field_signatures.get(&field).expect("cold field signature");
    let cold_ty = cold_signature.declared_type.to_knowledge().ty().expect("cold field type");
    let TypeData::Record(cold_row) = cold.snapshot.store.get(cold_ty) else {
        panic!("cold field annotation must remain a Record type")
    };
    assert_eq!(
        updated.snapshot.store.record_row(*row).fields[0].key,
        cold.snapshot.store.record_row(*cold_row).fields[0].key,
        "incremental owner product must match cold analysis"
    );
}

#[test]
fn test_callable_signature_projects_all_parameter_and_return_record_keys() {
    let module = test_module();
    let mut session = SemanticWorkspaceSession::new();
    let source_a = r#"
const Key: Symbol = #token
class Box {
  Self.transform(_ value: { [Key]: Int }) -> { [Key]: Int } { value }
}


"#;
    let update = session
        .update(single_module_input(module.clone(), source_a, 1))
        .expect("semantic test update should succeed");
    assert!(!update.snapshot.has_errors(), "diagnostics: {:?}", update.snapshot.diagnostics);

    let callable = telos_semantic::identity::CallableId::new(
        DeclarationId::new(module.clone(), "Box".into()),
        Selector::method("transform", [SelectorSlot::Positional]).expect("valid selector"),
        DispatchSide::Class,
    );
    let signature = update.snapshot.callable_signatures.get(&callable).expect("callable signature");
    let signature_a = signature.clone();
    let parameter_ty = signature.parameters[0].declared_type.to_knowledge().ty().expect("parameter Record type");
    let return_ty = signature.declared_return.to_knowledge().ty().expect("return Record type");
    for ty in [parameter_ty, return_ty] {
        let TypeData::Record(row) = update.snapshot.store.get(ty) else {
            panic!("callable annotation must publish a Record type")
        };
        assert_eq!(
            update.snapshot.store.record_row(*row).fields[0].key,
            telos_semantic::field_key::FieldKey::symbol("token")
        );
    }
    let dependencies = session
        .db()
        .index()
        .dependencies_of(&telos_semantic::db::QueryKey::CallableDeclarationContract(callable.clone()));
    assert!(
        dependencies.is_some_and(|dependencies| {
            dependencies
                .iter()
                .any(|edge| edge.dependency == telos_semantic::db::QueryKey::StaticConstant(StaticConstantId::new(test_module(), "Key")))
        }),
        "callable owner must depend on the selected constant: {dependencies:?}"
    );
    let contract_key = telos_semantic::db::QueryKey::CallableDeclarationContract(callable.clone());
    let signature_key = telos_semantic::db::QueryKey::CallableSignature(callable.clone());
    assert!(session.db().is_current(&contract_key));
    assert!(
        session
            .db()
            .index()
            .dependencies_of(&signature_key)
            .is_some_and(|edges| edges.iter().any(|edge| edge.dependency == contract_key)),
        "effective signature must depend on its declaration contract"
    );

    let source_b = source_a.replace("#token", "#second");
    let updated = session
        .update(single_module_input(module.clone(), &source_b, 2))
        .expect("semantic test update should succeed");
    assert!(!updated.snapshot.has_errors(), "incremental diagnostics: {:?}", updated.snapshot.diagnostics);
    let signature_b = updated.snapshot.callable_signatures.get(&callable).expect("updated callable signature");
    assert_ne!(&signature_a, signature_b, "the callable product must republish when its key dependency changes");
    for ty in [
        signature_b.parameters[0].declared_type.to_knowledge().ty().expect("updated parameter type"),
        signature_b.declared_return.to_knowledge().ty().expect("updated return type"),
    ] {
        let TypeData::Record(row) = updated.snapshot.store.get(ty) else {
            panic!("updated callable annotation must remain a Record type")
        };
        assert_eq!(
            updated.snapshot.store.record_row(*row).fields[0].key,
            telos_semantic::field_key::FieldKey::symbol("second")
        );
    }

    let cold = SemanticWorkspaceSession::new()
        .update(single_module_input(module, &source_b, 1))
        .expect("semantic test update should succeed");
    assert!(!cold.snapshot.has_errors(), "cold diagnostics: {:?}", cold.snapshot.diagnostics);
    let cold_signature = cold.snapshot.callable_signatures.get(&callable).expect("cold callable signature");
    let cold_ty = cold_signature.declared_return.to_knowledge().ty().expect("cold return type");
    let TypeData::Record(cold_row) = cold.snapshot.store.get(cold_ty) else {
        panic!("cold callable return must remain a Record type")
    };
    let updated_ty = signature_b.declared_return.to_knowledge().ty().expect("updated return type");
    let TypeData::Record(updated_row) = updated.snapshot.store.get(updated_ty) else {
        panic!("updated callable return must remain a Record type")
    };
    assert_eq!(
        updated.snapshot.store.record_row(*updated_row).fields[0].key,
        cold.snapshot.store.record_row(*cold_row).fields[0].key,
        "incremental callable projection must match cold analysis"
    );
}

#[test]
fn test_inherent_impl_callable_signature_projects_parameter_and_return_record_keys() {
    let module = test_module();
    let owner = DeclarationId::new(module.clone(), "Box".into());
    let callable = telos_semantic::identity::CallableId::new(
        owner.clone(),
        Selector::method("echo", [SelectorSlot::Positional]).expect("valid selector"),
        DispatchSide::Instance,
    );
    let source_a = r#"
const Key: Symbol = #first
class Box {}
impl Box {
  echo(_ value: { [Key]: Int }) -> { [Key]: Int } { value }
}
"#;
    let mut session = SemanticWorkspaceSession::new();
    let first = session
        .update(single_module_input(module.clone(), source_a, 1))
        .expect("semantic test update should succeed");
    assert!(!first.snapshot.has_errors(), "diagnostics: {:?}", first.snapshot.diagnostics);

    let assert_key = |store: &telos_semantic::types::store::TypeStore, ty: telos_semantic::types::id::TypeId, expected: &str| {
        let TypeData::Record(row) = store.get(ty) else {
            panic!("inherent impl annotation should publish a Record type")
        };
        assert_eq!(store.record_row(*row).fields[0].key, telos_semantic::field_key::FieldKey::symbol(expected));
    };
    let signature_a = first.snapshot.callable_signatures.get(&callable).expect("inherent callable signature").clone();
    assert_key(
        &first.snapshot.store,
        signature_a.parameters[0].declared_type.to_knowledge().ty().expect("parameter Record type"),
        "first",
    );
    assert_key(
        &first.snapshot.store,
        signature_a.declared_return.to_knowledge().ty().expect("return Record type"),
        "first",
    );
    let dependencies = session
        .db()
        .index()
        .dependencies_of(&telos_semantic::db::QueryKey::CallableDeclarationContract(callable.clone()));
    assert!(
        dependencies.is_some_and(|dependencies| {
            dependencies
                .iter()
                .any(|edge| edge.dependency == telos_semantic::db::QueryKey::StaticConstant(StaticConstantId::new(module.clone(), "Key")))
        }),
        "inherent callable owner must retain its exact static-constant dependency: {dependencies:?}"
    );
    let contract_key = telos_semantic::db::QueryKey::CallableDeclarationContract(callable.clone());
    let signature_key = telos_semantic::db::QueryKey::CallableSignature(callable.clone());
    assert!(session.db().is_current(&contract_key));
    assert!(
        session
            .db()
            .index()
            .dependencies_of(&signature_key)
            .is_some_and(|edges| edges.iter().any(|edge| edge.dependency == contract_key)),
        "effective signature must depend on its declaration contract"
    );
    let surface_signature = first
        .snapshot
        .dispatch
        .get_surface(&owner)
        .and_then(|surface| surface.get_callable(DispatchSide::Instance, &callable.selector))
        .expect("effective surface must include the accepted inherent callable");
    assert_key(
        &first.snapshot.store,
        surface_signature.parameters[0].ty.ty().expect("surface parameter type"),
        "first",
    );
    assert_key(&first.snapshot.store, surface_signature.return_type.ty().expect("surface return type"), "first");

    let source_b = source_a.replace("#first", "#second");
    let updated = session
        .update(single_module_input(module.clone(), &source_b, 2))
        .expect("semantic test update should succeed");
    assert!(!updated.snapshot.has_errors(), "incremental diagnostics: {:?}", updated.snapshot.diagnostics);
    let signature_b = updated
        .snapshot
        .callable_signatures
        .get(&callable)
        .expect("updated inherent callable signature");
    assert_ne!(signature_a, *signature_b, "the owner signature must change with its selected key");
    assert_key(
        &updated.snapshot.store,
        signature_b.parameters[0]
            .declared_type
            .to_knowledge()
            .ty()
            .expect("updated parameter Record type"),
        "second",
    );
    assert_key(
        &updated.snapshot.store,
        signature_b.declared_return.to_knowledge().ty().expect("updated return Record type"),
        "second",
    );

    let cold = SemanticWorkspaceSession::new()
        .update(single_module_input(module, &source_b, 1))
        .expect("semantic test update should succeed");
    assert!(!cold.snapshot.has_errors(), "cold diagnostics: {:?}", cold.snapshot.diagnostics);
    let cold_signature = cold.snapshot.callable_signatures.get(&callable).expect("cold inherent callable signature");
    for (store, signature) in [(&updated.snapshot.store, signature_b), (&cold.snapshot.store, cold_signature)] {
        assert_key(store, signature.declared_return.to_knowledge().ty().expect("return Record type"), "second");
    }
}

#[test]
fn test_constant_annotation_key_cycle_is_diagnosed_as_a_static_constant_cycle() {
    let module = test_module();
    let mut session = SemanticWorkspaceSession::new();
    let source = "const A: Symbol = B\nconst B: { [A]: Int } = { [#token]: 1 }\n";

    let update = session
        .update(single_module_input(module.clone(), source, 1))
        .expect("semantic test update should succeed");
    let diagnostics = update.snapshot.diagnostics.get(&module).expect("cycle diagnostics");
    assert!(
        diagnostics.iter().any(|diagnostic| diagnostic.code == DiagnosticCode::StaticConstantCycle),
        "computed-key formation cycle must use the static constant cycle path: {diagnostics:?}"
    );
    assert!(matches!(
        update
            .snapshot
            .static_constant(&StaticConstantId::new(module, "B"))
            .expect("B constant product")
            .outcome,
        StaticEvalOutcome::Recursive(_)
    ));
}

#[test]
fn test_transitive_constant_formation_cycle_retains_computed_key_cause() {
    let module = test_module();
    let mut session = SemanticWorkspaceSession::new();
    let source = "const A: Int = B\nconst B: { [C]: Int } = { [#token]: 1 }\nconst C: Symbol = A\n";

    let update = session
        .update(single_module_input(module.clone(), source, 1))
        .expect("semantic test update should succeed");
    let diagnostics = update.snapshot.diagnostics.get(&module).expect("cycle diagnostics");
    assert!(
        diagnostics
            .iter()
            .any(|diagnostic| { diagnostic.code == DiagnosticCode::StaticConstantCycle && diagnostic.message.contains("computed Record key") }),
        "the transitive mixed cycle must retain its computed-key formation cause: {diagnostics:?}"
    );
    for name in ["A", "B", "C"] {
        assert!(
            matches!(
                update
                    .snapshot
                    .static_constant(&StaticConstantId::new(module.clone(), name))
                    .expect("cycle constant product")
                    .outcome,
                StaticEvalOutcome::Recursive(_)
            ),
            "{name} must not retain a successful current product"
        );
    }
}

#[test]
fn test_imported_constant_projects_a_computed_record_key_with_remote_identity() {
    let provider = ModuleId::resolved(
        ResolvedProjectId::from_raw(1),
        ModulePath::from_components(vec![ModuleComponent::from_identifier("provider").unwrap()]),
    );
    let consumer = ModuleId::resolved(
        ResolvedProjectId::from_raw(1),
        ModulePath::from_components(vec![ModuleComponent::from_identifier("consumer").unwrap()]),
    );
    let mut input = multi_module_input(
        vec![
            (provider.clone(), "const Key: Symbol = #token\n".to_owned()),
            (consumer.clone(), "const Value: { [Key]: Int } = { [#token]: 1 }\n".to_owned()),
        ],
        1,
    );
    let mut linked = (*input.linked).clone();
    let consumer_module = linked.modules.get_mut(&consumer).expect("consumer module");
    consumer_module.bindings.imports.insert("Key".into(), ImportBindingId(0));
    consumer_module.linked_reads.push(LinkedReadSpec::Binding(SymbolId {
        module: provider.clone(),
        name: "Key".into(),
    }));
    consumer_module.runtime_dependencies.push(provider.clone());
    input.linked = Arc::new(linked);

    let mut session = SemanticWorkspaceSession::new();
    let update = session.update(input).expect("semantic test update should succeed");
    assert!(
        !update.snapshot.has_errors(),
        "an imported constant must project through its canonical remote symbol: {:?}",
        update.snapshot.diagnostics
    );

    let value = update
        .snapshot
        .static_constant(&StaticConstantId::new(consumer.clone(), "Value"))
        .expect("consumer Value constant");
    assert!(value.is_successful());
    assert!(
        value
            .checked
            .as_ref()
            .unwrap()
            .dependencies
            .contains(&SemanticDependency::StaticConstant(StaticConstantId::new(provider, "Key")))
    );
}

#[test]
fn test_constant_key_edit_republishes_only_its_annotation_consumer() {
    let module = test_module();
    let mut session = SemanticWorkspaceSession::new();
    let source1 = "const Key: Symbol = #first\nconst Value: { [Key]: Int } = { [#first]: 1 }\nconst Other: Int = 7\n";
    let update1 = session
        .update(single_module_input(module.clone(), source1, 1))
        .expect("semantic test update should succeed");
    assert!(!update1.snapshot.has_errors(), "diagnostics: {:?}", update1.snapshot.diagnostics);
    let value_id = StaticConstantId::new(module.clone(), "Value");
    let other_id = StaticConstantId::new(module.clone(), "Other");
    let value1 = update1.snapshot.static_constant(&value_id).cloned().expect("Value revision 1");
    let other1 = update1.snapshot.static_constant(&other_id).cloned().expect("Other revision 1");

    let source2 = "const Key: Symbol = #other\nconst Value: { [Key]: Int } = { [#first]: 1 }\nconst Other: Int = 7\n";
    let update2 = session
        .update(single_module_input(module, source2, 2))
        .expect("semantic test update should succeed");
    let value2 = update2.snapshot.static_constant(&value_id).expect("Value revision 2");
    let other2 = update2.snapshot.static_constant(&other_id).expect("Other revision 2");
    assert!(!Arc::ptr_eq(&value1, value2), "Value must be republished after its selected key changes");
    assert!(Arc::ptr_eq(&other1, other2), "unrelated constant must remain reusable");

    let expected = value2.checked.as_ref().unwrap().result_type.expect("Value declared type");
    let TypeData::Record(row_id) = update2.snapshot.store.get(expected) else {
        panic!("Value annotation must remain a Record type")
    };
    assert_eq!(
        update2.snapshot.store.record_row(*row_id).fields[0].key,
        telos_semantic::field_key::FieldKey::symbol("other")
    );
}

#[test]
fn callable_static_tuple_key_demand_through_source_callable() {
    let (_root, projects) = registered_query_projects();
    let _identity = telos_semantic::metadata::stable_identity::artifact_scope::ArtifactIdentityScope::enter(&projects, None);
    let module = test_module();
    let build = telos_semantic::identity::CallableId::new(
        DeclarationId::new(module.clone(), "Probe".into()),
        Selector::method("build", []).unwrap(),
        DispatchSide::Class,
    );
    let producer = telos_semantic::identity::CallableId::new(
        DeclarationId::new(module.clone(), "Keys".into()),
        Selector::method("label", []).unwrap(),
        DispatchSide::Class,
    );
    let key = StaticConstantId::new(module.clone(), "key");
    let input_at = |label: &str, generation: u64| {
        let source = format!(
            "class Keys {{ Self.label() -> Symbol {{ #{label} }} }}
const key: Symbol = Keys.label()
class Probe {{ Self.build() -> (**: Int) {{ ([key]: 1,) }} }}
"
        );
        let input = single_module_input(module.clone(), &source, generation);
        let mut linked = (*input.linked).clone();
        linked.universe = Arc::new(projects.clone());
        telos_semantic::workspace::SemanticWorkspaceInput::new(Arc::new(linked), input.sources, generation)
    };
    let mut session = SemanticWorkspaceSession::new();
    for (generation, label) in [(1, "first"), (2, "other")] {
        let update = session.update(input_at(label, generation)).expect("callable-backed key must converge");
        assert!(!update.snapshot.has_errors(), "{:?}", update.snapshot.diagnostics);
        let product = update.snapshot.static_constant(&key).expect("key constant");
        let StaticValueData::Symbol(symbol) = update.snapshot.static_values().get(product.value().expect("reduced symbol")).unwrap() else {
            panic!("expected symbol")
        };
        assert_eq!(update.snapshot.static_values().get_symbol(*symbol), Some(label));
        let analysis = update.snapshot.callable_analyses.get(&build).expect("checked consumer");
        assert!(
            analysis.expressions.values().any(|expression| expression.knowledge.ty().is_some_and(|ty| {
                matches!(update.snapshot.store.get(ty), TypeData::Tuple(tuple) if tuple.elements.iter().any(|entry| entry.label.as_deref() == Some(label)))
            })),
            "consumer must retain exact label {label}"
        );
        let constant_key = telos_semantic::db::QueryKey::StaticConstant(key.clone());
        assert!(
            session.db().index().dependencies_of(&constant_key).is_some_and(|edges| edges
                .iter()
                .any(|edge| edge.dependency == telos_semantic::db::QueryKey::CallableBody(producer.clone()))),
            "constant must observe its executable producer body"
        );
    }
}

#[test]
fn callable_static_tuple_key_demand_through_static_definition() {
    use telos_semantic::db::QueryKey;
    use telos_semantic::identity::CallableId;
    let module = test_module();
    let key = StaticConstantId::new(module.clone(), "key");
    let declaration = |name: &str| DeclarationId::new(module.clone(), name.into());
    let build = CallableId::new(declaration("Probe"), Selector::method("build", []).unwrap(), DispatchSide::Class);
    let unrelated = CallableId::new(declaration("Probe"), Selector::method("unrelated", []).unwrap(), DispatchSide::Class);
    // Exercise the same initializer both as a demanded key and as a
    // bulk-only constant, including replacement of nested application targets.
    for demand in [true, false] {
        let source_at = |label: &str, target: &str| {
            let mut source = format!(
                r#"
type Inner: Symbol = #{label}
type Fixed: Symbol = #fixed
type Outer: Symbol = {target}<>
const key: Symbol = Outer<>
"#
            );
            if demand {
                source.push_str(
                    "class Probe { Self.build() -> (**: Int) { ([key]: 1,) } Self.unrelated() -> Int { 7 } }
",
                );
            }
            source
        };
        let mut session = SemanticWorkspaceSession::new();
        let mut previous_unrelated = None;
        for (revision, label, target, expected) in [
            (1, "first", "Inner", "first"),
            (2, "other", "Inner", "other"),
            (3, "other", "Fixed", "fixed"),
            (4, "third", "Fixed", "fixed"),
        ] {
            let source = source_at(label, target);
            let update = session
                .update(single_module_input(module.clone(), &source, revision))
                .expect("static-definition key demand");
            assert!(!update.snapshot.has_errors(), "{:?}", update.snapshot.diagnostics);
            let value = update.snapshot.static_constant(&key).unwrap().value().expect("reduced Symbol");
            let StaticValueData::Symbol(symbol) = update.snapshot.static_values().get(value).unwrap() else {
                panic!("expected Symbol")
            };
            assert_eq!(update.snapshot.static_values().get_symbol(*symbol), Some(expected));
            let edges = session.db().index().dependencies_of(&QueryKey::StaticConstant(key.clone())).unwrap();
            let owners = edges
                .iter()
                .filter_map(|edge| match &edge.dependency {
                    QueryKey::StaticDefinition(id) => Some(id.clone()),
                    _ => None,
                })
                .collect::<std::collections::BTreeSet<_>>();
            assert_eq!(owners, std::collections::BTreeSet::from([declaration("Outer"), declaration(target)]));
            if demand {
                assert!(update.snapshot.callable_analyses.get(&build).unwrap().expressions.values().any(|expr| expr.knowledge.ty().is_some_and(|ty| {
                    matches!(update.snapshot.store.get(ty), TypeData::Tuple(tuple) if tuple.elements.iter().any(|entry| entry.label.as_deref() == Some(expected)))
                })));
                let body = update.snapshot.callable_analyses.get(&unrelated).unwrap();
                if let Some(previous) = previous_unrelated.as_ref() {
                    assert!(Arc::ptr_eq(previous, body), "unrelated body must remain reusable");
                }
                previous_unrelated = Some(body.clone());
            }
            let cold = SemanticWorkspaceSession::new()
                .update(single_module_input(module.clone(), &source, 1))
                .expect("cold");
            assert!(!cold.snapshot.has_errors(), "{:?}", cold.snapshot.diagnostics);
            let value = cold.snapshot.static_constant(&key).unwrap().value().unwrap();
            let StaticValueData::Symbol(symbol) = cold.snapshot.static_values().get(value).unwrap() else {
                panic!("expected Symbol")
            };
            assert_eq!(cold.snapshot.static_values().get_symbol(*symbol), Some(expected));
        }
    }
}

#[test]
fn static_definition_frontier_tracks_transitive_constant_reads() {
    use telos_semantic::db::QueryKey;
    let module = test_module();
    let key = StaticConstantId::new(module.clone(), "key");
    let token = StaticConstantId::new(module.clone(), "token");
    for demand in [false, true] {
        let mut session = SemanticWorkspaceSession::new();
        for (revision, literal, target, expected) in [
            (1, "first", "Inner", "first"),
            (2, "other", "Inner", "other"),
            (3, "other", "Fixed", "fixed"),
            (4, "third", "Fixed", "fixed"),
        ] {
            let mut source = format!(
                r#"
const token: Symbol = #{literal}
type Inner: Symbol = token
type Fixed: Symbol = #fixed
type Outer: Symbol = {target}<>
const key: Symbol = Outer<>
"#
            );
            if demand {
                source.push_str(
                    "class Probe { Self.build() -> (**: Int) { ([key]: 1,) } }
",
                );
            }
            let warm = session
                .update(single_module_input(module.clone(), &source, revision))
                .unwrap_or_else(|error| panic!("demand={demand} revision={revision}: {error:?}"));
            assert!(!warm.snapshot.has_errors(), "revision {revision}: {:?}", warm.snapshot.diagnostics);
            let product = warm.snapshot.static_constant(&key).unwrap();
            let StaticValueData::Symbol(symbol) = warm.snapshot.static_values().get(product.value().unwrap()).unwrap() else {
                panic!("expected Symbol")
            };
            assert_eq!(warm.snapshot.static_values().get_symbol(*symbol), Some(expected));
            let edges = session.db().index().dependencies_of(&QueryKey::StaticConstant(key.clone())).unwrap();
            assert_eq!(
                edges.iter().any(|edge| edge.dependency == QueryKey::StaticConstant(token.clone())),
                target == "Inner"
            );
            assert_eq!(
                product.checked.as_ref().unwrap().static_constant_reads.contains(token.symbol()),
                target == "Inner"
            );
            if demand {
                let build = telos_semantic::identity::CallableId::new(
                    DeclarationId::new(module.clone(), "Probe".into()),
                    Selector::method("build", []).unwrap(),
                    DispatchSide::Class,
                );
                assert!(warm.snapshot.callable_analyses.get(&build).unwrap().expressions.values().any(|expr| {
                    expr.knowledge.ty().is_some_and(|ty| {
                matches!(warm.snapshot.store.get(ty), TypeData::Tuple(tuple) if tuple.elements.iter().any(|entry| entry.label.as_deref() == Some(expected)))
            })
                }));
            }
            let cold = SemanticWorkspaceSession::new()
                .update(single_module_input(module.clone(), &source, 1))
                .expect("cold");
            assert!(!cold.snapshot.has_errors(), "{:?}", cold.snapshot.diagnostics);
            let StaticValueData::Symbol(symbol) = cold
                .snapshot
                .static_values()
                .get(cold.snapshot.static_constant(&key).unwrap().value().unwrap())
                .unwrap()
            else {
                panic!("expected Symbol")
            };
            assert_eq!(cold.snapshot.static_values().get_symbol(*symbol), Some(expected));
        }
    }
}

#[test]
fn ordinary_callable_retains_checked_value_static_application_authority() {
    use telos_semantic::identity::CallableId;
    use telos_semantic::static_definition::CheckedStaticApplicationArgument;
    let module = test_module();
    let decl = |name: &str| DeclarationId::new(module.clone(), name.into());
    let owner = |name: &str| CallableId::new(decl("Keys"), Selector::method(name, []).unwrap(), DispatchSide::Class);
    let mut session = SemanticWorkspaceSession::new();
    for (revision, target) in [(1, "Key"), (2, "Other")] {
        let source = format!(
            r#"
type Key<N: Int>: Symbol {{ if N == 0 {{ #first }} else {{ #other }} }}
type Other<N: Int>: Symbol {{ #other }}
class Keys {{
    Self.first() -> Symbol {{ {target}<0> }}
    Self.second() -> Symbol {{ Key<1> }}
}}
"#
        );
        let update = session
            .update(single_module_input(module.clone(), &source, revision))
            .expect("checked application");
        assert!(!update.snapshot.has_errors(), "{:?}", update.snapshot.diagnostics);
        for (method, expected) in [("first", target), ("second", "Key")] {
            let body = update.snapshot.callable_analyses.get(&owner(method)).unwrap();
            assert_eq!(body.static_applications.len(), 1);
            let (expression, site) = body.static_applications.iter().next().unwrap();
            assert_eq!(site.target, decl(expected));
            assert_eq!(body.expressions.get(expression).unwrap().range, site.source_range);
            assert!(
                matches!(site.arguments.as_ref(), [CheckedStaticApplicationArgument::Value { parameter_index: 0, expression }] if body.expressions.contains_key(expression))
            );
            assert!(
                body.semantic_dependencies
                    .iter()
                    .any(|dep| matches!(dep, telos_semantic::checker::analysis::SemanticDependency::StaticDefinition(id) if id == &site.target))
            );
        }
    }
}

#[test]
fn bidirectional_static_execution_frontier_tracks_replacement() {
    use telos_semantic::db::QueryKey;
    use telos_semantic::identity::CallableId;
    let module = test_module();
    let key = StaticConstantId::new(module.clone(), "key");
    let token = StaticConstantId::new(module.clone(), "token");
    let decl = |name: &str| DeclarationId::new(module.clone(), name.into());
    let owner = |name: &str| CallableId::new(decl("Keys"), Selector::method(name, []).unwrap(), DispatchSide::Class);
    for demand in [false, true] {
        let mut session = SemanticWorkspaceSession::new();
        for (revision, literal, target, fixed, expected) in [
            (1, "first", "Inner", "fixed", "first"),
            (2, "other", "Inner", "fixed", "other"),
            (3, "other", "Fixed", "fixed", "fixed"),
            (4, "third", "Fixed", "fixed", "fixed"),
            (5, "third", "Fixed", "changed", "changed"),
        ] {
            let mut source = format!(
                r#"
const token: Symbol = #{literal}
type Inner<N: Int>: Symbol {{ if N == 0 {{ Keys.read() }} else {{ #unused }} }}
type Fixed<N: Int>: Symbol = #{fixed}
type Outer: Symbol = Keys.label()
class Keys {{
    Self.read() -> Symbol {{ token }}
    Self.label() -> Symbol {{
        let n = 0
        {target}<n>
    }}
}}
const key: Symbol = Outer<>
"#
            );
            if demand {
                source.push_str(
                    "class Probe { Self.build() -> (**: Int) { ([key]: 1,) } }
",
                );
            }
            let warm = session
                .update(single_module_input(module.clone(), &source, revision))
                .unwrap_or_else(|error| panic!("demand={demand} revision={revision}: {error:?}"));
            assert!(
                !warm.snapshot.has_errors(),
                "demand={demand} revision={revision}: {:?}",
                warm.snapshot.diagnostics
            );
            let product = warm.snapshot.static_constant(&key).unwrap();
            let StaticValueData::Symbol(symbol) = warm.snapshot.static_values().get(product.value().unwrap()).unwrap() else {
                panic!("expected Symbol")
            };
            assert_eq!(warm.snapshot.static_values().get_symbol(*symbol), Some(expected));
            let edges = session.db().index().dependencies_of(&QueryKey::StaticConstant(key.clone())).unwrap();
            let bodies = edges
                .iter()
                .filter_map(|edge| match &edge.dependency {
                    QueryKey::CallableBody(id) => Some(id.clone()),
                    _ => None,
                })
                .collect::<std::collections::BTreeSet<_>>();
            let mut expected_bodies = std::collections::BTreeSet::from([owner("label")]);
            if target == "Inner" {
                expected_bodies.insert(owner("read"));
            }
            assert_eq!(bodies, expected_bodies);
            let definitions = edges
                .iter()
                .filter_map(|edge| match &edge.dependency {
                    QueryKey::StaticDefinition(id) => Some(id.clone()),
                    _ => None,
                })
                .collect::<std::collections::BTreeSet<_>>();
            assert_eq!(definitions, std::collections::BTreeSet::from([decl("Outer"), decl(target)]));
            assert_eq!(
                edges.iter().any(|edge| edge.dependency == QueryKey::StaticConstant(token.clone())),
                target == "Inner"
            );
            if demand {
                let build = CallableId::new(decl("Probe"), Selector::method("build", []).unwrap(), DispatchSide::Class);
                assert!(warm.snapshot.callable_analyses.get(&build).unwrap().expressions.values().any(|expr| {
                    expr.knowledge.ty().is_some_and(|ty| {
                    matches!(warm.snapshot.store.get(ty), TypeData::Tuple(tuple) if tuple.elements.iter().any(|entry| entry.label.as_deref() == Some(expected)))
                })
                }));
            }
            let cold = SemanticWorkspaceSession::new()
                .update(single_module_input(module.clone(), &source, 1))
                .expect("cold");
            assert!(!cold.snapshot.has_errors(), "{:?}", cold.snapshot.diagnostics);
            let StaticValueData::Symbol(symbol) = cold
                .snapshot
                .static_values()
                .get(cold.snapshot.static_constant(&key).unwrap().value().unwrap())
                .unwrap()
            else {
                panic!("expected Symbol")
            };
            assert_eq!(cold.snapshot.static_values().get_symbol(*symbol), Some(expected));
        }
    }
}

#[test]
fn mixed_static_definition_callable_frontier_tracks_producer_edits() {
    use telos_semantic::db::QueryKey;
    use telos_semantic::identity::CallableId;
    let module = test_module();
    let key = StaticConstantId::new(module.clone(), "key");
    let token = StaticConstantId::new(module.clone(), "token");
    let decl = |name: &str| DeclarationId::new(module.clone(), name.into());
    let owner = |name: &str| CallableId::new(decl("Keys"), Selector::method(name, []).unwrap(), DispatchSide::Class);
    for demand in [false, true] {
        let mut session = SemanticWorkspaceSession::new();
        for (revision, literal, target, expected) in [
            (1, "first", "read", "first"),
            (2, "other", "read", "other"),
            (3, "other", "fixed", "fixed"),
            (4, "third", "fixed", "fixed"),
        ] {
            let mut source = format!(
                r#"
const token: Symbol = #{literal}
class Keys {{
  Self.read() -> Symbol {{ token }}
  Self.fixed() -> Symbol {{ #fixed }}
  Self.label() -> Symbol {{ Keys.{target}() }}
}}
type Inner: Symbol = Keys.label()
type Outer: Symbol = Inner<>
const key: Symbol = Outer<>
"#
            );
            if demand {
                source.push_str(
                    "class Probe { Self.build() -> (**: Int) { ([key]: 1,) } }
",
                );
            }
            let warm = session
                .update(single_module_input(module.clone(), &source, revision))
                .unwrap_or_else(|error| panic!("demand={demand} revision={revision}: {error:?}"));
            assert!(
                !warm.snapshot.has_errors(),
                "demand={demand} revision={revision}: {:?}",
                warm.snapshot.diagnostics
            );
            let product = warm.snapshot.static_constant(&key).unwrap();
            let StaticValueData::Symbol(symbol) = warm.snapshot.static_values().get(product.value().unwrap()).unwrap() else {
                panic!("expected Symbol")
            };
            assert_eq!(warm.snapshot.static_values().get_symbol(*symbol), Some(expected));
            let edges = session.db().index().dependencies_of(&QueryKey::StaticConstant(key.clone())).unwrap();
            let bodies = edges
                .iter()
                .filter_map(|edge| match &edge.dependency {
                    QueryKey::CallableBody(id) => Some(id.clone()),
                    _ => None,
                })
                .collect::<std::collections::BTreeSet<_>>();
            assert_eq!(bodies, std::collections::BTreeSet::from([owner("label"), owner(target)]));
            let definitions = edges
                .iter()
                .filter_map(|edge| match &edge.dependency {
                    QueryKey::StaticDefinition(id) => Some(id.clone()),
                    _ => None,
                })
                .collect::<std::collections::BTreeSet<_>>();
            assert_eq!(definitions, std::collections::BTreeSet::from([decl("Inner"), decl("Outer")]));
            assert_eq!(
                edges.iter().any(|edge| edge.dependency == QueryKey::StaticConstant(token.clone())),
                target == "read"
            );
            if demand {
                let build = CallableId::new(decl("Probe"), Selector::method("build", []).unwrap(), DispatchSide::Class);
                assert!(warm.snapshot.callable_analyses.get(&build).unwrap().expressions.values().any(|expr| {
                    expr.knowledge.ty().is_some_and(|ty| {
                    matches!(warm.snapshot.store.get(ty), TypeData::Tuple(tuple) if tuple.elements.iter().any(|entry| entry.label.as_deref() == Some(expected)))
                })
                }));
            }
            let cold = SemanticWorkspaceSession::new()
                .update(single_module_input(module.clone(), &source, 1))
                .expect("cold");
            assert!(!cold.snapshot.has_errors(), "{:?}", cold.snapshot.diagnostics);
            let StaticValueData::Symbol(symbol) = cold
                .snapshot
                .static_values()
                .get(cold.snapshot.static_constant(&key).unwrap().value().unwrap())
                .unwrap()
            else {
                panic!("expected Symbol")
            };
            assert_eq!(cold.snapshot.static_values().get_symbol(*symbol), Some(expected));
        }
    }
}

#[test]
fn inferred_receiver_exposes_a_late_static_producer_before_publication() {
    use telos_semantic::db::QueryKey;
    let module = test_module();
    let (_root, projects) = registered_query_projects();
    let _identity = telos_semantic::metadata::stable_identity::artifact_scope::ArtifactIdentityScope::enter(&projects, None);
    let answer = StaticConstantId::new(module.clone(), "answer");
    let later = StaticConstantId::new(module.clone(), "zValue");
    let mut session = SemanticWorkspaceSession::new();
    for (revision, expected) in [(1, 17), (2, 23), (3, 17)] {
        let source = format!(
            r#"
const zValue = {expected}
const data Receiver()
impl Receiver {{
  const result -> Int = zValue
}}
const receiver = Receiver()
const answer = receiver.result
"#
        );
        let update = session
            .update(single_module_input(module.clone(), &source, revision))
            .expect("settle late producer");
        assert!(!update.snapshot.has_errors(), "{:?}", update.snapshot.diagnostics);
        let value = update.snapshot.static_constant(&answer).unwrap().value().unwrap();
        assert_eq!(
            update.snapshot.static_values().get(value).unwrap(),
            &StaticValueData::Int(StaticInt::Small(expected))
        );
        let edges = session.db().index().dependencies_of(&QueryKey::StaticConstant(answer.clone())).unwrap();
        assert!(edges.iter().any(|edge| edge.dependency == QueryKey::StaticConstant(later.clone())));
    }
}

#[test]
fn bulk_static_callable_execution_frontier_tracks_replacement_and_edits() {
    use telos_semantic::db::QueryKey;
    use telos_semantic::identity::CallableId;
    let module = test_module();
    let source_at = |target: &str, label: &str| {
        format!(
            r#"
class Keys {{
  Self.first() -> Symbol {{ #first }}
  Self.other() -> Symbol {{ #{label} }}
  Self.label() -> Symbol {{ Keys.{target}() }}
}}
const key: Symbol = Keys.label()
const unrelated: Int = 7
"#
        )
    };
    let owner = |name: &str| {
        CallableId::new(
            DeclarationId::new(module.clone(), "Keys".into()),
            Selector::method(name, []).unwrap(),
            DispatchSide::Class,
        )
    };
    let key = StaticConstantId::new(module.clone(), "key");
    let unrelated = StaticConstantId::new(module.clone(), "unrelated");
    let mut session = SemanticWorkspaceSession::new();
    let mut previous_unrelated = None;
    for (revision, target, literal, expected) in [
        (1, "first", "other", "first"),
        (2, "other", "other", "other"),
        (3, "other", "third", "third"),
        (4, "other", "third", "third"),
    ] {
        let source = source_at(target, literal);
        let warm = session.update(single_module_input(module.clone(), &source, revision)).expect("bulk update");
        assert!(!warm.snapshot.has_errors(), "{:?}", warm.snapshot.diagnostics);
        let value = warm.snapshot.static_constant(&key).unwrap().value().unwrap();
        let StaticValueData::Symbol(symbol) = warm.snapshot.static_values().get(value).unwrap() else {
            panic!("expected Symbol")
        };
        assert_eq!(warm.snapshot.static_values().get_symbol(*symbol), Some(expected));
        let edges = session
            .db()
            .index()
            .dependencies_of(&QueryKey::StaticConstant(key.clone()))
            .expect("bulk constant edges");
        let bodies = edges
            .iter()
            .filter_map(|edge| match &edge.dependency {
                QueryKey::CallableBody(body) => Some(body.clone()),
                _ => None,
            })
            .collect::<std::collections::BTreeSet<_>>();
        assert_eq!(bodies, std::collections::BTreeSet::from([owner("label"), owner(target)]));
        let current_unrelated = warm.snapshot.static_constant(&unrelated).unwrap();
        if let Some(previous) = previous_unrelated.as_ref() {
            assert!(Arc::ptr_eq(previous, current_unrelated), "unrelated constant must remain reusable");
        }
        previous_unrelated = Some(current_unrelated.clone());
        let cold = SemanticWorkspaceSession::new()
            .update(single_module_input(module.clone(), &source, 1))
            .expect("cold update");
        let cold_value = cold.snapshot.static_constant(&key).unwrap().value().unwrap();
        let StaticValueData::Symbol(symbol) = cold.snapshot.static_values().get(cold_value).unwrap() else {
            panic!("expected Symbol")
        };
        assert_eq!(cold.snapshot.static_values().get_symbol(*symbol), Some(expected));
    }
}

#[test]
fn callable_static_tuple_key_demand_cycle_fails_closed() {
    let module = test_module();
    let source = r#"
class Keys {
  Self.label() -> Symbol {
    let tuple = ([key]: 1,);
    return #first
  }
}
const key: Symbol = Keys.label()
class Probe {
  Self.build() -> (**: Int) { ([key]: 1,) }
}
"#;
    let mut session = SemanticWorkspaceSession::new();
    let result = session.update(single_module_input(module.clone(), source, 1));
    assert!(
        matches!(&result, Err(telos_semantic::session::SemanticUpdateFailure::Blocked(reason)) if matches!(**reason, telos_semantic::types::outcome::BlockReason::RecursiveFixpoint)),
        "mixed static callable / constant cycle must terminate as a cycle: {:?}",
        result.as_ref().err()
    );
    let key = telos_semantic::db::QueryKey::StaticConstant(StaticConstantId::new(module, "key"));
    assert!(!session.db().is_current(&key), "a cyclic demand must not publish a ready constant");
}

#[test]
fn callable_static_tuple_key_demand_observes_transitive_callable_bodies() {
    let module = test_module();
    let source_at = |label: &str| {
        format!(
            r#"
class Keys {{
  Self.label() -> Symbol {{ Keys.inner() }}
  Self.inner() -> Symbol {{ #{label} }}
}}
const key: Symbol = Keys.label()
class Probe {{
  Self.build() -> (**: Int) {{ ([key]: 1,) }}
  Self.unrelated() -> Int {{ 7 }}
}}
"#
        )
    };
    let mut session = SemanticWorkspaceSession::new();
    let first = session.update(single_module_input(module.clone(), &source_at("first"), 1)).expect("cold");
    let warm = session.update(single_module_input(module.clone(), &source_at("other"), 2)).expect("warm");
    let cold = SemanticWorkspaceSession::new()
        .update(single_module_input(module.clone(), &source_at("other"), 1))
        .expect("independent cold");
    let key = StaticConstantId::new(module.clone(), "key");
    let label = |snapshot: &telos_semantic::snapshot::SemanticSnapshot| {
        let value = snapshot.static_constant(&key).unwrap().value().unwrap();
        let StaticValueData::Symbol(symbol) = snapshot.static_values().get(value).unwrap() else {
            panic!("expected Symbol")
        };
        snapshot.static_values().get_symbol(*symbol).unwrap().to_owned()
    };
    assert_eq!(label(&first.snapshot), "first");
    assert_eq!(label(&warm.snapshot), "other");
    assert_eq!(label(&cold.snapshot), "other");
    assert!(!first.snapshot.has_errors() && !warm.snapshot.has_errors() && !cold.snapshot.has_errors());
    let producer = |name: &str| {
        telos_semantic::identity::CallableId::new(
            DeclarationId::new(module.clone(), "Keys".into()),
            Selector::method(name, []).unwrap(),
            DispatchSide::Class,
        )
    };
    let constant_key = telos_semantic::db::QueryKey::StaticConstant(key);
    let edges = session.db().index().dependencies_of(&constant_key).expect("constant edges");
    for name in ["label", "inner"] {
        assert!(
            edges
                .iter()
                .any(|edge| edge.dependency == telos_semantic::db::QueryKey::CallableBody(producer(name)))
        );
    }
    let unrelated = telos_semantic::identity::CallableId::new(
        DeclarationId::new(module.clone(), "Probe".into()),
        Selector::method("unrelated", []).unwrap(),
        DispatchSide::Class,
    );
    assert!(Arc::ptr_eq(
        first.snapshot.callable_analyses.get(&unrelated).unwrap(),
        warm.snapshot.callable_analyses.get(&unrelated).unwrap()
    ));
    let build = telos_semantic::identity::CallableId::new(
        DeclarationId::new(module, "Probe".into()),
        Selector::method("build", []).unwrap(),
        DispatchSide::Class,
    );
    let exact_label = |snapshot: &telos_semantic::snapshot::SemanticSnapshot, label: &str| {
        snapshot.callable_analyses.get(&build).unwrap().expressions.values().any(|expr| {
            expr.knowledge.ty().is_some_and(
                |ty| matches!(snapshot.store.get(ty), TypeData::Tuple(tuple) if tuple.elements.iter().any(|entry| entry.label.as_deref() == Some(label))),
            )
        })
    };
    assert!(exact_label(&first.snapshot, "first"));
    assert!(exact_label(&warm.snapshot, "other"));
    assert!(exact_label(&cold.snapshot, "other"));
}

#[test]
fn callable_static_tuple_key_demand_replays_on_constant_edit_only_for_its_body() {
    let (_root, projects) = registered_query_projects();
    let _identity = telos_semantic::metadata::stable_identity::artifact_scope::ArtifactIdentityScope::enter(&projects, None);
    let module = test_module();
    let build = telos_semantic::identity::CallableId::new(
        DeclarationId::new(module.clone(), "Probe".into()),
        Selector::method("build", []).expect("valid selector"),
        DispatchSide::Class,
    );
    let unrelated = telos_semantic::identity::CallableId::new(
        DeclarationId::new(module.clone(), "Probe".into()),
        Selector::method("unrelated", []).expect("valid selector"),
        DispatchSide::Class,
    );
    let key_id = StaticConstantId::new(module.clone(), "key");
    let source_at = |label: &str| {
        format!(
            "const key: Symbol = #{label}\n\
             class Probe {{\n\
               Self.build() -> (**: Int) {{\n\
                 let result = ([key]: 1,)\n\
                 return result\n\
               }}\n\
               Self.unrelated() -> Int {{ 7 }}\n\
             }}\n"
        )
    };
    let input_at = |label: &str, generation: u64| {
        let input = single_module_input(module.clone(), &source_at(label), generation);
        let mut linked = (*input.linked).clone();
        linked.universe = Arc::new(projects.clone());
        telos_semantic::workspace::SemanticWorkspaceInput::new(Arc::new(linked), input.sources, generation)
    };
    let body_tuple_type = |analysis: &telos_semantic::checker::CallableAnalysis, store: &telos_semantic::types::store::TypeStore| {
        analysis.expressions.iter().find_map(|(_, expression)| {
            let ty = expression.knowledge.ty()?;
            let TypeData::Tuple(tuple) = store.get(ty) else { return None };
            tuple
                .elements
                .iter()
                .any(|element| element.label.as_deref().is_some_and(|label| !label.is_empty()))
                .then_some(ty)
        })
    };
    let assert_body_key_dependency = |session: &SemanticWorkspaceSession| {
        let body_key = telos_semantic::db::QueryKey::CallableBody(build.clone());
        assert!(session.db().is_current(&body_key), "build body must publish after its demand is serviced");
        let dependencies = session.db().index().dependencies_of(&body_key);
        assert!(
            dependencies.is_some_and(|edges| {
                edges
                    .iter()
                    .any(|edge| edge.dependency == telos_semantic::db::QueryKey::StaticConstant(key_id.clone()))
            }),
            "the body must retain its exact selected constant edge: {dependencies:?}"
        );
    };

    let mut session = SemanticWorkspaceSession::new();
    let first = session.update(input_at("first", 1)).expect("semantic test update should succeed");
    assert!(!first.snapshot.has_errors(), "first diagnostics: {:?}", first.snapshot.diagnostics);
    let build1 = first.snapshot.callable_analyses.get(&build).expect("build body revision 1").clone();
    let unrelated1 = first.snapshot.callable_analyses.get(&unrelated).expect("unrelated body revision 1").clone();
    let first_type = body_tuple_type(&build1, &first.snapshot.store).expect("build tuple expression type");
    let TypeData::Tuple(first_tuple) = first.snapshot.store.get(first_type) else {
        unreachable!()
    };
    assert_eq!(first_tuple.elements[0].label.as_deref(), Some("first"));
    assert_body_key_dependency(&session);

    let updated = session.update(input_at("other", 2)).expect("incremental semantic test update should succeed");
    assert!(!updated.snapshot.has_errors(), "incremental diagnostics: {:?}", updated.snapshot.diagnostics);
    let build2 = updated.snapshot.callable_analyses.get(&build).expect("build body revision 2");
    let unrelated2 = updated.snapshot.callable_analyses.get(&unrelated).expect("unrelated body revision 2");
    assert!(!Arc::ptr_eq(&build1, build2), "the selected static key change must replay its body");
    assert!(Arc::ptr_eq(&unrelated1, unrelated2), "unrelated body must remain reusable");
    let updated_type = body_tuple_type(build2, &updated.snapshot.store).expect("updated build tuple expression type");
    let TypeData::Tuple(updated_tuple) = updated.snapshot.store.get(updated_type) else {
        unreachable!()
    };
    assert_eq!(updated_tuple.elements[0].label.as_deref(), Some("other"));
    assert_body_key_dependency(&session);

    let mut cold_session = SemanticWorkspaceSession::new();
    let cold = cold_session.update(input_at("other", 1)).expect("cold semantic test update should succeed");
    assert!(!cold.snapshot.has_errors(), "cold diagnostics: {:?}", cold.snapshot.diagnostics);
    let cold_build = cold.snapshot.callable_analyses.get(&build).expect("cold build body");
    let cold_type = body_tuple_type(cold_build, &cold.snapshot.store).expect("cold build tuple expression type");
    assert_eq!(
        updated.snapshot.store.format_type(updated_type),
        cold.snapshot.store.format_type(cold_type),
        "warm body result must match cold analysis"
    );
}

#[test]
fn test_same_result_key_source_edit_revalidates_its_annotation_consumer() {
    let module = test_module();
    let mut session = SemanticWorkspaceSession::new();
    let value_id = StaticConstantId::new(module.clone(), "Value");
    let source1 = "const Key: Symbol = #stable\nconst Value: { [Key]: Int } = { [#stable]: 1 }\n";
    let update1 = session
        .update(single_module_input(module.clone(), source1, 1))
        .expect("semantic test update should succeed");
    assert!(!update1.snapshot.has_errors(), "diagnostics: {:?}", update1.snapshot.diagnostics);
    let value1 = update1.snapshot.static_constant(&value_id).cloned().expect("Value revision 1");

    // Parenthesizing the initializer changes its checked source product while
    // preserving the reduced FieldKey. The exact dependency must be
    // revalidated without disturbing unrelated products.
    let source2 = "const Key: Symbol = (#stable)\nconst Value: { [Key]: Int } = { [#stable]: 1 }\n";
    let update2 = session
        .update(single_module_input(module.clone(), source2, 2))
        .expect("semantic test update should succeed");
    assert!(!update2.snapshot.has_errors(), "diagnostics: {:?}", update2.snapshot.diagnostics);
    let value2 = update2.snapshot.static_constant(&value_id).expect("Value revision 2");
    assert!(
        !Arc::ptr_eq(&value1, value2),
        "the annotation owner must revalidate a selected key even when its reduced FieldKey is unchanged"
    );
    assert!(
        value2
            .checked
            .as_ref()
            .unwrap()
            .dependencies
            .contains(&SemanticDependency::StaticConstant(StaticConstantId::new(module.clone(), "Key")))
    );

    let mut cold_session = SemanticWorkspaceSession::new();
    let cold = cold_session
        .update(single_module_input(
            module.clone(),
            "const Key: Symbol = (#stable)\nconst Value: { [Key]: Int } = { [#stable]: 1 }\n",
            1,
        ))
        .expect("semantic test update should succeed");
    assert_eq!(update2.snapshot.diagnostics.get(&module), cold.snapshot.diagnostics.get(&module));
    let cold_value = cold.snapshot.static_constant(&value_id).expect("cold Value");
    assert!(value2.is_successful() && cold_value.is_successful());
    assert_eq!(
        update2.snapshot.static_values().get(value2.value().expect("incremental value")),
        cold.snapshot.static_values().get(cold_value.value().expect("cold value"))
    );
    let incremental_type = value2.checked.as_ref().unwrap().result_type.expect("incremental Value type");
    let cold_type = cold_value.checked.as_ref().unwrap().result_type.expect("cold Value type");
    let (TypeData::Record(incremental_row), TypeData::Record(cold_row)) = (update2.snapshot.store.get(incremental_type), cold.snapshot.store.get(cold_type))
    else {
        panic!("both Value annotations must form Record types")
    };
    assert_eq!(update2.snapshot.store.record_row(*incremental_row), cold.snapshot.store.record_row(*cold_row));
}

#[test]
fn test_const_to_const_dependency() {
    let module = test_module();
    let mut session = SemanticWorkspaceSession::new();
    let source = "const A: Int = 10\nconst B: Int = A + 5\n";
    let update = session
        .update(single_module_input(module.clone(), source, 1))
        .expect("semantic test update should succeed");
    assert!(!update.snapshot.has_errors(), "diagnostics: {:?}", update.snapshot.diagnostics);

    let id_a = StaticConstantId::new(module.clone(), "A");
    let id_b = StaticConstantId::new(module.clone(), "B");

    let prod_a = update.snapshot.static_constant(&id_a).expect("static constant A");
    assert!(prod_a.is_successful());

    let prod_b = update.snapshot.static_constant(&id_b).expect("static constant B");
    assert!(prod_b.is_successful());
    assert!(
        prod_b.checked.as_ref().unwrap().static_constant_reads.contains(id_a.symbol()),
        "B should record dependency on A"
    );

    let val_b = update.snapshot.static_values().get(prod_b.value().unwrap()).unwrap();
    assert_eq!(val_b, &StaticValueData::Int(StaticInt::Small(15)));
}

#[test]
fn test_key_discriminator_same_module_isolation() {
    let module = test_module();
    let mut session = SemanticWorkspaceSession::new();

    let src1 = "const A: Int = 10\nconst B: Int = 20\n";
    let update1 = session
        .update(single_module_input(module.clone(), src1, 1))
        .expect("semantic test update should succeed");
    assert!(!update1.snapshot.has_errors());

    let id_a = StaticConstantId::new(module.clone(), "A");
    let id_b = StaticConstantId::new(module.clone(), "B");

    let prod_a1 = update1.snapshot.static_constant(&id_a).cloned().expect("A rev 1");
    let prod_b1 = update1.snapshot.static_constant(&id_b).cloned().expect("B rev 1");

    // Rev 2: Edit A to 15, leave B = 20 unchanged.
    let src2 = "const A: Int = 15\nconst B: Int = 20\n";
    let update2 = session
        .update(single_module_input(module.clone(), src2, 2))
        .expect("semantic test update should succeed");
    assert!(!update2.snapshot.has_errors());

    let prod_a2 = update2.snapshot.static_constant(&id_a).cloned().expect("A rev 2");
    let prod_b2 = update2.snapshot.static_constant(&id_b).cloned().expect("B rev 2");

    // A must recompute to 15
    assert!(!Arc::ptr_eq(&prod_a1, &prod_a2));
    let val_a2 = update2.snapshot.static_values().get(prod_a2.value().unwrap()).unwrap();
    assert_eq!(val_a2, &StaticValueData::Int(StaticInt::Small(15)));

    // B must be a cache hit (Arc::ptr_eq preserved)
    assert!(Arc::ptr_eq(&prod_b1, &prod_b2), "B should be reused from cache without recomputation");
    let val_b2 = update2.snapshot.static_values().get(prod_b2.value().unwrap()).unwrap();
    assert_eq!(val_b2, &StaticValueData::Int(StaticInt::Small(20)));
}

#[test]
fn test_transitive_invalidation_same_type() {
    let module = test_module();
    let mut session = SemanticWorkspaceSession::new();

    let src1 = "const A: Int = 10\nconst B: Int = A + 1\n";
    let update1 = session
        .update(single_module_input(module.clone(), src1, 1))
        .expect("semantic test update should succeed");
    assert!(!update1.snapshot.has_errors());

    let _id_a = StaticConstantId::new(module.clone(), "A");
    let id_b = StaticConstantId::new(module.clone(), "B");

    let prod_b1 = update1.snapshot.static_constant(&id_b).cloned().expect("B rev 1");
    let val_b1 = update1.snapshot.static_values().get(prod_b1.value().unwrap()).unwrap();
    assert_eq!(val_b1, &StaticValueData::Int(StaticInt::Small(11)));

    // Rev 2: Edit A to 20. A's type is still Int, but its value changed.
    let src2 = "const A: Int = 20\nconst B: Int = A + 1\n";
    let update2 = session
        .update(single_module_input(module.clone(), src2, 2))
        .expect("semantic test update should succeed");
    assert!(!update2.snapshot.has_errors());

    let prod_b2 = update2.snapshot.static_constant(&id_b).cloned().expect("B rev 2");
    assert!(!Arc::ptr_eq(&prod_b1, &prod_b2), "B must be invalidated when A changes value");
    let val_b2 = update2.snapshot.static_values().get(prod_b2.value().unwrap()).unwrap();
    assert_eq!(val_b2, &StaticValueData::Int(StaticInt::Small(21)));
}

#[test]
fn test_runtime_dependency_rejection() {
    let module = test_module();
    let mut session = SemanticWorkspaceSession::new();

    let source = "let runtime_x = 10\nconst C = runtime_x\n";
    let update = session
        .update(single_module_input(module.clone(), source, 1))
        .expect("semantic test update should succeed");

    let diags = update.snapshot.diagnostics.get(&module).expect("diagnostics for module");
    assert!(
        diags.iter().any(|d| d.code == DiagnosticCode::TypeOnlyRuntimeValue),
        "expected TypeOnlyRuntimeValue diagnostic, got: {:?}",
        diags
    );

    let id_c = StaticConstantId::new(module.clone(), "C");
    if let Some(prod_c) = update.snapshot.static_constant(&id_c) {
        assert!(!prod_c.is_successful(), "C must not reduce successfully with runtime dependency");
    }
}

#[test]
fn test_self_cycle() {
    let module = test_module();
    let mut session = SemanticWorkspaceSession::new();

    let source = "const A: Int = A\n";
    let update = session
        .update(single_module_input(module.clone(), source, 1))
        .expect("semantic test update should succeed");

    let diags = update.snapshot.diagnostics.get(&module).expect("diagnostics for module");
    assert!(
        diags.iter().any(|d| d.code == DiagnosticCode::StaticConstantCycle),
        "expected StaticConstantCycle diagnostic, got: {:?}",
        diags
    );

    let id_a = StaticConstantId::new(module.clone(), "A");
    let prod_a = update.snapshot.static_constant(&id_a).expect("constant product");
    assert!(matches!(prod_a.outcome, StaticEvalOutcome::Recursive(_)));
    assert!(!prod_a.is_successful());
}

#[test]
fn test_mutual_cycle() {
    let module = test_module();
    let mut session = SemanticWorkspaceSession::new();

    let source = "const A: Int = B\nconst B: Int = A\n";
    let update = session
        .update(single_module_input(module.clone(), source, 1))
        .expect("semantic test update should succeed");

    let diags = update.snapshot.diagnostics.get(&module).expect("diagnostics for module");
    assert!(
        diags.iter().any(|d| d.code == DiagnosticCode::StaticConstantCycle),
        "expected StaticConstantCycle diagnostic, got: {:?}",
        diags
    );

    let id_a = StaticConstantId::new(module.clone(), "A");
    let id_b = StaticConstantId::new(module.clone(), "B");

    let prod_a = update.snapshot.static_constant(&id_a).expect("constant product A");
    let prod_b = update.snapshot.static_constant(&id_b).expect("constant product B");

    assert!(matches!(prod_a.outcome, StaticEvalOutcome::Recursive(_)));
    assert!(matches!(prod_b.outcome, StaticEvalOutcome::Recursive(_)));
}

#[test]
fn test_static_constant_update_cancellation() {
    let module = test_module();
    let mut session = SemanticWorkspaceSession::new();
    let cancel = CancellationToken::new();
    cancel.cancel();
    let res = session.update_with_budget_and_cancel(single_module_input(module, "const A: Int = 42\n", 1), QueryBudget::default(), &cancel);
    assert!(matches!(res, Err(QueryOutcome::Cancelled)));
}

#[test]
fn test_static_constant_guest_fuel_exhaustion() {
    let module = test_module();
    let update = SemanticWorkspaceSession::new()
        .update(single_module_input(module.clone(), "const A: Int = 42\n", 1))
        .expect("semantic test update should succeed");
    let product = update.snapshot.static_constant(&StaticConstantId::new(module, "A")).expect("constant A");
    assert!(product.is_successful());

    // Guest execution has its own resource meter. QueryBudget::max_steps
    // bounds semantic query work, not literal evaluation fuel.
    let mut values = telos_semantic::static_value::StaticValueStore::new();
    let mut query_budget = QueryBudget::default();
    let cancel = CancellationToken::new();
    let outcome = StaticEvaluator::for_constant(product.checked.as_deref().unwrap(), &mut values, &mut query_budget, &cancel)
        .with_static_limits(telos_semantic::static_eval::budget::StaticEvalLimits {
            max_fuel: 0,
            ..Default::default()
        })
        .with_type_store(update.snapshot.store())
        .evaluate();
    assert!(
        matches!(&outcome, StaticEvalOutcome::BudgetExceeded(report) if report.kind == telos_semantic::db::BudgetKind::StaticFuel),
        "expected guest fuel exhaustion, got {outcome:?}"
    );
    assert_eq!(values.len(), 0, "exhaustion must precede value publication");
}

#[test]
fn test_static_constant_lkg_survives_semantic_failure() {
    let module = test_module();
    let mut session = SemanticWorkspaceSession::new();

    let update1 = session
        .update(single_module_input(module.clone(), "const A: Int = 42\n", 1))
        .expect("semantic test update should succeed");
    assert!(!update1.snapshot.has_errors());
    let id_a = StaticConstantId::new(module.clone(), "A");
    let prod_a1 = update1.snapshot.static_constant(&id_a).expect("A rev 1");
    assert!(prod_a1.is_successful());
    let val1 = prod_a1.value().unwrap();
    assert_eq!(prod_a1.lkg_value, Some(val1));

    let update2 = session
        .update(single_module_input(module, "const A: Int = A\n", 2))
        .expect("semantic test update should succeed");
    let prod_a2 = update2.snapshot.static_constant(&id_a).expect("A rev 2");
    assert!(!prod_a2.is_successful());
    assert_eq!(prod_a2.value, None);
    assert_eq!(prod_a2.lkg_value, Some(val1), "LKG value must persist across failed revision");
}

#[test]
fn tuple_at_static_key_demand_replays_only_selected_body() {
    use telos_semantic::db::QueryKey;
    use telos_semantic::identity::CallableId;

    let (_root, projects) = registered_query_projects();
    let _identity = telos_semantic::metadata::stable_identity::artifact_scope::ArtifactIdentityScope::enter(&projects, None);
    let module = test_module();
    let owner = DeclarationId::new(module.clone(), "Probe".into());
    let select = |name, slots| CallableId::new(owner.clone(), Selector::method(name, slots).unwrap(), DispatchSide::Class);
    let lookup = select("lookup", vec![]);
    let shadow = select("shadow", vec![SelectorSlot::Positional]);
    let unrelated = select("unrelated", vec![]);
    let same_selector = select("sameSelector", vec![]);
    let runtime_local = select("runtimeLocal", vec![]);
    let producer = CallableId::new(
        DeclarationId::new(module.clone(), "Keys".into()),
        Selector::method("index", []).unwrap(),
        DispatchSide::Class,
    );
    let key = StaticConstantId::new(module.clone(), "key");
    let constant_query = QueryKey::StaticConstant(key.clone());
    let input = |index: i32, generation| {
        let source = format!(
            r#"
class Keys {{ Self.index() -> Int {{ {index} }} }}
const key: Int = Keys.index()
class Other {{ at(_ index: Int) -> Int {{ index }} }}
class Probe {{
  Self.lookup() -> Unit {{
    let t = (10, "text")
    let result = t.at(key)
  }}
  Self.shadow(_ key: Int) -> Unit {{
    let t = (10, "text")
    let result = t.at(key)
  }}
  Self.unrelated() -> Int {{ 7 }}
  Self.sameSelector() -> Int {{ Other().at(key) }}
  Self.runtimeLocal() -> Unit {{
    let key = 0
    let t = (10, "text")
    let result = t.at(key)
  }}
}}
"#
        );
        let input = single_module_input(module.clone(), &source, generation);
        let mut linked = (*input.linked).clone();
        linked.universe = Arc::new(projects.clone());
        telos_semantic::workspace::SemanticWorkspaceInput::new(Arc::new(linked), input.sources, generation)
    };
    let mut session = SemanticWorkspaceSession::new();
    let mut previous = None;
    for (generation, index) in [(1, 0), (2, 1)] {
        let update = session.update(input(index, generation)).expect("Tuple at demand must converge");
        let snapshot = &update.snapshot;
        assert!(!snapshot.has_errors(), "{:?}", snapshot.diagnostics);
        let product = snapshot.static_constant(&key).expect("key product");
        assert_eq!(
            snapshot.static_values().get(product.value().unwrap()).unwrap(),
            &StaticValueData::Int(StaticInt::Small(i64::from(index)))
        );
        let lookup_body = snapshot.callable_analyses.get(&lookup).unwrap().clone();
        let shadow_body = snapshot.callable_analyses.get(&shadow).unwrap().clone();
        let unrelated_body = snapshot.callable_analyses.get(&unrelated).unwrap().clone();
        let canonical_tuple = telos_semantic::core_surface::universe_declaration(telos_native_meta::UniverseKey::Tuple);
        let at = lookup_body
            .expressions
            .values()
            .find(|expression| {
                expression
                    .callable
                    .as_ref()
                    .is_some_and(|callable| callable.try_declaration_owner() == Some(&canonical_tuple) && callable.selector.encode() == "at(_)")
            })
            .expect("checked canonical Tuple at expression");
        let observation = at.tuple_at_source_observation.as_ref().expect("source observation");
        let telos_semantic::core_surface::tuple_calls::TupleAtSourceKey::Exact { value, origin } = observation.key() else {
            panic!("expected exact constant key")
        };
        assert_eq!(value, &StaticInt::Small(i64::from(index)));
        assert_eq!(
            origin,
            &telos_semantic::core_surface::tuple_calls::TupleAtKeyOrigin::ModuleConstant(key.clone())
        );
        let Some(telos_semantic::types::tuple_calculus::Observation::Resolved(candidate)) = observation.result() else {
            panic!("expected resolved candidate")
        };
        let expected_payload = telos_semantic::core_surface::universe_declaration(if index == 0 {
            telos_native_meta::UniverseKey::Int
        } else {
            telos_native_meta::UniverseKey::String
        });
        assert_eq!(snapshot.store.nominal_origin_declaration(candidate.payload()), Some(&expected_payload));
        let result = at.knowledge.ty().expect("checked result");
        let (origin, arguments) = snapshot.store.applied_nominal_static_parts(result).expect("Option result");
        assert_eq!(
            origin,
            telos_semantic::core_surface::universe_declaration(telos_native_meta::UniverseKey::Option)
        );
        let [telos_semantic::types::store::StaticArgument::Term(payload)] = arguments.as_slice() else {
            panic!("expected one Option payload argument")
        };
        assert!(observation.requires_executable_result());
        assert_eq!(result, candidate.result());
        assert_eq!(*payload, candidate.payload());
        assert!(
            lookup_body.semantic_dependencies.contains(&SemanticDependency::StaticConstant(key.clone())),
            "checked canonical Tuple at must consume the selected constant: {:?}",
            lookup_body.semantic_dependencies
        );
        assert!(!shadow_body.semantic_dependencies.contains(&SemanticDependency::StaticConstant(key.clone())));
        let same_selector_body = snapshot.callable_analyses.get(&same_selector).unwrap();
        let runtime_local_body = snapshot.callable_analyses.get(&runtime_local).unwrap();
        assert!(
            !same_selector_body
                .semantic_dependencies
                .contains(&SemanticDependency::StaticConstant(key.clone()))
        );
        assert!(
            !runtime_local_body
                .semantic_dependencies
                .contains(&SemanticDependency::StaticConstant(key.clone()))
        );
        for (body, expected) in [
            (&lookup, true),
            (&shadow, false),
            (&unrelated, false),
            (&same_selector, false),
            (&runtime_local, false),
        ] {
            let query = QueryKey::CallableBody(body.clone());
            assert!(session.db().is_current(&query));
            assert_eq!(
                session
                    .db()
                    .index()
                    .dependencies_of(&query)
                    .is_some_and(|edges| edges.iter().any(|edge| edge.dependency == constant_query)),
                expected
            );
        }
        assert!(
            session
                .db()
                .index()
                .dependencies_of(&constant_query)
                .is_some_and(|edges| edges.iter().any(|edge| edge.dependency == QueryKey::CallableBody(producer.clone())))
        );
        if let Some((old_lookup, old_shadow, old_unrelated)) = previous {
            assert!(!Arc::ptr_eq(&old_lookup, &lookup_body));
            assert_ne!(old_lookup.dependency_fingerprint, lookup_body.dependency_fingerprint);
            assert!(Arc::ptr_eq(&old_shadow, &shadow_body));
            assert!(Arc::ptr_eq(&old_unrelated, &unrelated_body));
        }
        previous = Some((lookup_body, shadow_body, unrelated_body));
    }
}

#[test]
fn static_range_constants_preserve_payload_and_alias_invalidation() {
    use telos_type_meta::range_value::{StaticRange, StaticRangeBound};
    let module = test_module();
    let mut session = SemanticWorkspaceSession::new();
    let source = "const bounds = 1..2\nconst alias = bounds\nconst fractional = 0.5..=2.5\nconst open = ..2\nconst unrelated = 7\n";
    let first = session.update(single_module_input(module.clone(), source, 1)).unwrap().snapshot;
    let read = |snapshot: &telos_semantic::snapshot::SemanticSnapshot, name: &str| {
        let product = snapshot.static_constant(&StaticConstantId::new(module.clone(), name)).unwrap();
        let value = product.value().unwrap_or_else(|| panic!("{name}: {:?}", product.outcome));
        let StaticValueData::Range(range) = snapshot.static_values().get(value).unwrap() else {
            panic!("{name} must retain native Range identity");
        };
        (**range).clone()
    };
    let int = |i| Some(StaticRangeBound::Int(StaticInt::Small(i)));
    assert_eq!(read(&first, "bounds"), StaticRange::try_new(int(1), int(2), false).unwrap());
    assert_eq!(read(&first, "alias"), read(&first, "bounds"));
    assert_eq!(
        read(&first, "fractional"),
        StaticRange::try_new(
            Some(StaticRangeBound::FloatBits(0.5f64.to_bits())),
            Some(StaticRangeBound::FloatBits(2.5f64.to_bits())),
            true,
        )
        .unwrap()
    );
    assert_eq!(read(&first, "open"), StaticRange::try_new(None, int(2), false).unwrap());
    // Keep source coordinates stable so the unrelated-product assertion tests
    // dependency invalidation rather than relocation of subsequent spans.
    let changed = source.replace("1..2", "1..3");
    let second = session.update(single_module_input(module.clone(), &changed, 2)).unwrap().snapshot;
    assert_eq!(read(&second, "alias"), StaticRange::try_new(int(1), int(3), false).unwrap());
    assert_eq!(read(&first, "alias"), StaticRange::try_new(int(1), int(2), false).unwrap());
    let unrelated = StaticConstantId::new(module, "unrelated");
    assert!(Arc::ptr_eq(
        first.static_constant(&unrelated).unwrap(),
        second.static_constant(&unrelated).unwrap()
    ));
}

#[test]
fn whole_range_constant_slice_tracks_selected_binding_and_dependency() {
    use telos_semantic::core_surface::tuple_calls::TupleAtSourceKey;
    use telos_semantic::types::tuple_calculus::Observation;
    use telos_type_meta::range_value::StaticRangeBound;
    let module = test_module();
    let mut session = SemanticWorkspaceSession::new();
    let source = r#"
const bounds = 1.0..2
const alias = bounds
const open = ..2
const descending = 2..1
const fractional = 0.5..2
class Probe {
  Self.pick(_ row: (Int, String, Bool)) -> Unit { let selected = row[alias] }
  Self.open(_ row: (Int, String, Bool)) -> Unit { let selected = row[open] }
  Self.empty(_ row: (Int, String, Bool)) -> Unit { let selected = row[descending] }
  Self.bad(_ row: (Int, String, Bool)) -> Unit { let selected = row[fractional] }
  Self.shadow(_ row: (Int, String, Bool), _ alias: Range) -> Unit { let selected = row[alias] }
}
"#;
    let alias_id = StaticConstantId::new(module.clone(), "alias");
    let owner = DeclarationId::new(module.clone(), "Probe".into());
    let mut old_pick = None;
    for (generation, source) in [(1, source.to_owned()), (2, source.replace("1.0..2", "0.0..2"))] {
        let snapshot = session.update(single_module_input(module.clone(), &source, generation)).unwrap().snapshot;
        assert!(!snapshot.has_errors(), "{:#?}", snapshot.diagnostics);
        let body = |name: &str, count: usize| {
            snapshot
                .callable_analyses
                .get(&telos_semantic::identity::CallableId::new(
                    owner.clone(),
                    Selector::method(name, vec![SelectorSlot::Positional; count]).unwrap(),
                    DispatchSide::Class,
                ))
                .unwrap()
        };
        let row = |name: &str, count| {
            body(name, count)
                .expressions
                .values()
                .find_map(|expr| expr.tuple_at_source_observation.as_ref())
                .unwrap()
        };
        let pick = row("pick", 1);
        let TupleAtSourceKey::RangeConstant {
            id,
            value,
            lower_term,
            upper_term,
        } = pick.key()
        else {
            panic!("expected whole constant authority: {:?}", pick.key());
        };
        assert_eq!(id, &alias_id);
        assert_eq!(
            value.lower(),
            Some(&StaticRangeBound::FloatBits(if generation == 1 { 1.0f64 } else { 0.0f64 }.to_bits()))
        );
        assert_eq!(
            snapshot.store.exact_int_value(lower_term.unwrap()),
            Some(StaticInt::Small(if generation == 1 { 1 } else { 0 }))
        );
        assert_eq!(snapshot.store.exact_int_value(upper_term.unwrap()), Some(StaticInt::Small(2)));
        let Some(Observation::Resolved(slice)) = pick.slice_result() else {
            panic!("missing slice result");
        };
        let shape = snapshot.store.tuple_shape(slice.result()).unwrap();
        assert_eq!(shape.positional_fixed.len(), if generation == 1 { 1 } else { 2 });
        assert!(pick.requires_executable_result());
        assert!(
            body("pick", 1)
                .semantic_dependencies
                .contains(&SemanticDependency::StaticConstant(alias_id.clone()))
        );
        assert!(matches!(row("open", 1).key(), TupleAtSourceKey::RangeConstant { lower_term: None, .. }));
        assert!(matches!(row("empty", 1).slice_result(), Some(Observation::Resolved(slice)) if slice.result() == snapshot.store.unit()));
        assert!(matches!(row("bad", 1).key(), TupleAtSourceKey::UnavailableStatic));
        assert!(matches!(row("shadow", 2).key(), TupleAtSourceKey::Runtime));
        if let Some(old) = old_pick.replace(body("pick", 1).clone()) {
            assert!(!Arc::ptr_eq(&old, body("pick", 1)));
        }
    }
}

#[test]
fn whole_range_constant_import_tracks_provider_identity_and_dependency() {
    use telos_semantic::core_surface::tuple_calls::TupleAtSourceKey;
    use telos_semantic::types::tuple_calculus::Observation;
    use telos_type_meta::range_value::StaticRangeBound;
    let module = |name| {
        ModuleId::resolved(
            ResolvedProjectId::from_raw(1),
            ModulePath::from_components(vec![ModuleComponent::from_identifier(name).unwrap()]),
        )
    };
    let provider = module("provider");
    let consumer = module("consumer");
    let constant = StaticConstantId::new(provider.clone(), "bounds");
    let owner = DeclarationId::new(consumer.clone(), "Probe".into());
    let callable = telos_semantic::identity::CallableId::new(owner, Selector::method("pick", vec![SelectorSlot::Positional]).unwrap(), DispatchSide::Class);
    let mut session = SemanticWorkspaceSession::new();
    let mut previous = None;
    for (generation, lower, expected_len) in [(1, 1, 1), (2, 0, 2)] {
        let mut input = multi_module_input(
            vec![
                (provider.clone(), format!("const bounds = {lower}.0..2\n")),
                (
                    consumer.clone(),
                    "class Probe { Self.pick(_ row: (Int, String, Bool)) -> Unit { let selected = row[imported] } }\n".into(),
                ),
            ],
            generation,
        );
        let mut linked = (*input.linked).clone();
        let consumer_module = linked.modules.get_mut(&consumer).unwrap();
        consumer_module.bindings.imports.insert("imported".into(), ImportBindingId(0));
        consumer_module.linked_reads.push(LinkedReadSpec::Binding(SymbolId {
            module: provider.clone(),
            name: "bounds".into(),
        }));
        consumer_module.runtime_dependencies.push(provider.clone());
        input.linked = Arc::new(linked);
        let snapshot = session.update(input).unwrap().snapshot;
        assert!(!snapshot.has_errors(), "{:#?}", snapshot.diagnostics);
        let body = snapshot.callable_analyses.get(&callable).unwrap();
        let row = body.expressions.values().find_map(|expr| expr.tuple_at_source_observation.as_ref()).unwrap();
        let TupleAtSourceKey::RangeConstant { id, value, .. } = row.key() else {
            panic!("expected provider Range authority, got {:?}", row.key());
        };
        assert_eq!(id, &constant);
        assert_eq!(value.lower(), Some(&StaticRangeBound::FloatBits((lower as f64).to_bits())));
        assert!(body.semantic_dependencies.contains(&SemanticDependency::StaticConstant(constant.clone())));
        assert!(row.requires_executable_result());
        let Some(Observation::Resolved(slice)) = row.slice_result() else {
            panic!("missing slice result");
        };
        assert_eq!(snapshot.store.tuple_shape(slice.result()).unwrap().positional_fixed.len(), expected_len);
        if let Some(old) = previous.replace(body.clone()) {
            assert!(!Arc::ptr_eq(&old, body));
        }
    }
}
