use crate::semantic::support::WorkspaceFixture;
use std::collections::BTreeMap;
use std::sync::Arc;
use telos_modules::identity::{ModuleComponent, ModulePath, ResolvedProjectId};
use telos_modules::interface::LinkedModuleInterface;
use telos_modules::linker::SymbolId;
use telos_modules::linker::{GlobalBindingId, ImportBindingId, LinkedModule, LinkedProgram, LinkedReadSpec, ModuleBindingLayout};
use telos_modules::metadata::ModuleMetadata;
use telos_modules::project::ProjectUniverse;
use telos_modules::source::{ModuleKind, ParsedModuleUnit};
use telos_semantic::workspace::SemanticWorkspaceInput;
use telos_semantic::{
    SemanticWorkspaceSession,
    db::{CancellationToken, QueryBudget},
    identity::DeclarationId,
    static_definition::{OperationalNode, StaticBinaryOp},
    static_eval::{StaticEvalError, StaticEvalOutcome, StaticEvaluator},
    static_value::{StaticValueData, StaticValueStore},
};

// Retain a registered synthetic project for the entire test thread,
// including all warm-revision inputs. Portable constant identity may not
// be manufactured from an unregistered numeric project ID.
thread_local! {
    static STATIC_DEFINITION_TEST_PROJECT: (tempfile::TempDir, Arc<ProjectUniverse>) = {
        let root = tempfile::tempdir().unwrap();
        std::fs::write(root.path().join("main.telos"), "").unwrap();
        let mut projects = ProjectUniverse::new();
        let project = projects.load_synthetic_root("test", root.path(), "main").unwrap();
        assert_eq!(project, ResolvedProjectId::from_raw(1));
        (root, Arc::new(projects))
    };
}

fn registered_projects() -> Arc<ProjectUniverse> {
    STATIC_DEFINITION_TEST_PROJECT.with(|(_, projects)| projects.clone())
}

fn registered_fixture() -> WorkspaceFixture {
    WorkspaceFixture::new().with_projects(registered_projects())
}

#[test]
fn type_member_projection_accepts_value_domain_static_parameter_and_lowers_parameter_read() {
    let fixture = registered_fixture()
        .module("main", "type PickSurface<T: Type, P: SelectorPattern>: Type = T::Surface::Pick<P>\n")
        .analyze();
    let definition = fixture
        .analysis
        .snapshot
        .static_definition(&fixture.decl("main", "PickSurface"))
        .expect("resolved static definition");
    let checked = definition.checked_body.as_ref().expect("checked PickSurface body");
    let diagnostics = fixture.analysis.snapshot.all_diagnostics().collect::<Vec<_>>();
    assert!(
        !diagnostics.iter().any(|diagnostic| {
            matches!(
                diagnostic.code,
                telos_semantic::DiagnosticCode::TypeMismatch | telos_semantic::DiagnosticCode::KindExpectedType
            )
        }),
        "value-domain type-member projection must remain a type form:\nproduct={:#?}\nchecked={:#?}\nall={diagnostics:#?}",
        definition.diagnostics,
        checked.diagnostics,
    );
    assert_eq!(
        checked.type_member_projections.len(),
        1,
        "checked body should retain one operational type-member projection"
    );
    let projection = checked.type_member_projections.values().next().expect("projection");
    assert!(
        matches!(
            projection,
            telos_semantic::static_definition::OperationalNode::TypeMemberProjection { arguments, .. }
                if matches!(arguments.as_slice(), [telos_semantic::static_definition::OperationalNode::ReadParameter(1)])
        ),
        "projection must read the value-domain parameter at evaluation time: {projection:#?}"
    );
}

#[test]
fn session_publishes_checked_static_body_with_stable_const_reads() {
    let fixture = registered_fixture()
        .module(
            "main",
            "const data Point { x: Int, y: Int }\nconst data LeftChoice { Same(_ first: Int, _ second: Int) }\nconst data RightChoice { Same(_ first: Int, _ second: Int) }\ndata Boxed<T> { value: T }\nconst base: Int = 2\ntype ReadBase: Int = base\ntype AddBase: Int = base + 0\ntype AddLiteral: Int = 1 + 2\ntype Choose: Int = if true { 7 } else { 9 }\ntype ChooseElse: Int = if false { 7 } else { 9 }\ntype NestedChoose: Int = if false { 0 } else { if true { 5 } else { 6 } }\ntype NestedArithmetic: Int = 1 + (2 + 3)\ntype LazyAnd: Bool = false and (true == true)\ntype EagerAnd: Bool = true and (true == true)\ntype LazyOr: Bool = true or (true == true)\ntype TupleValue: (Int, Int) { (1, 2) }\ntype RecordValue: {left: Int, right: Int} { {left: 1, right: 2} }\ntype MixedRecordValue: { [#same]: Int, [\"same\"]: Int, [42]: Int, [true]: Bool } { { [#same]: 1, [\"same\"]: 2, [42]: 3, [true]: false } }\ntype InvalidRecordKeyOrder: { [#valid]: Int } { { [1.5]: 1 + true } }\ntype SymbolValue: Symbol = #move\ntype MutableLocal: Int { let mut value = 1\n value = 2\n value }\ntype OrderedWrites: Int { let mut value = 0\n value = 1\n value = 2\n value }\ntype UninitializedRead: Int { let value: Int\n value }\ntype ImmutableReassignment: Int { let value = 1\n value = 2\n value }\ntype Literal: Int = 3\ntype Applied: Int = Literal<>\ntype Identity<N: Int>: Int { N }\ntype AppliedValue: Int = Identity<7>\ntype Mixed<T: Type, N: Int>: Int { N }\ntype AppliedMixed: Int = Mixed<Int, 9>\ntype FixedKind<N: Int>: Type = Int\ntype ForwardKind<T: Type, N: Int>: Type = T\ntype CompositeKind<T: Type, N: Int>: Type = Boxed<T>\ntype KindConsumer<T: Type>: Int { 11 }\ntype AppliedFixedKind: Int = KindConsumer<FixedKind<0>>\ntype AppliedForwardKind: Int = KindConsumer<ForwardKind<Int, 0>>\ntype AppliedCompositeKind: Int = KindConsumer<CompositeKind<Int, 0>>\ntype OuterValue: Int { Literal<> }\ntype RecursiveValue: Int { RecursiveValue<> }\ntype RecursiveA: Int { RecursiveB<> }\ntype RecursiveB: Int { RecursiveA<> }\ntype StaticPoint: Point { Point { y: 2, x: 1 } }\ntype StaticLeft: LeftChoice { LeftChoice::Same(3, 4) }\ntype StaticRight: RightChoice { RightChoice::Same(3, 4) }\n",
        )
        .analyze();
    let module = fixture.module("main").clone();
    let definition_id = fixture.decl("main", "ReadBase");
    let definition = fixture.analysis.snapshot.static_definition(&definition_id).expect("resolved static definition");
    let checked = definition.checked_body.as_ref().expect("session composes checked body");

    assert!(checked.diagnostics.is_empty(), "unexpected static body diagnostics: {:?}", checked.diagnostics);
    assert_eq!(
        checked.static_constant_reads.as_ref(),
        &[SymbolId {
            module: module.clone(),
            name: "base".into()
        }]
    );
    let add = fixture
        .analysis
        .snapshot
        .static_definition(&fixture.decl("main", "AddBase"))
        .and_then(|definition| definition.checked_body.as_ref())
        .expect("checked addition body");
    assert!(
        add.static_operations
            .values()
            .any(|resolution| resolution.operation == telos_semantic::static_intrinsic::StaticIntrinsicOperation::NumberAdd)
    );
    let add_literal = fixture
        .analysis
        .snapshot
        .static_definition(&fixture.decl("main", "AddLiteral"))
        .and_then(|definition| definition.checked_body.as_ref())
        .expect("checked literal addition body");
    let mut values = StaticValueStore::new();
    let reduced = StaticEvaluator::new(add_literal, &mut values, &mut QueryBudget::default(), &CancellationToken::new(), &[]).evaluate();
    let StaticEvalOutcome::Reduced(value) = reduced else {
        panic!("checked integer addition should reduce, got {reduced:?}");
    };
    assert_eq!(
        values.get(value).expect("result belongs to the evaluator value store"),
        &StaticValueData::Int(telos_semantic::static_value::StaticInt::Small(3))
    );
    let evaluate_named = |name: &str, values: &mut StaticValueStore| {
        let checked = fixture
            .analysis
            .snapshot
            .static_definition(&fixture.decl("main", name))
            .and_then(|definition| definition.checked_body.as_ref())
            .expect("checked static definition body");
        StaticEvaluator::new(checked, values, &mut QueryBudget::default(), &CancellationToken::new(), &[]).evaluate()
    };
    let mut branch_values = StaticValueStore::new();
    let chosen = evaluate_named("Choose", &mut branch_values);
    let StaticEvalOutcome::Reduced(chosen_value) = chosen else {
        panic!("selected if branch should reduce, got {chosen:?}");
    };
    assert_eq!(
        branch_values.get(chosen_value).unwrap(),
        &StaticValueData::Int(telos_semantic::static_value::StaticInt::Small(7))
    );
    for (name, expected) in [("ChooseElse", 9), ("NestedChoose", 5), ("NestedArithmetic", 6)] {
        let mut values = StaticValueStore::new();
        let result = evaluate_named(name, &mut values);
        let StaticEvalOutcome::Reduced(result) = result else {
            panic!("{name} should reduce, got {result:?}");
        };
        assert_eq!(
            values.get(result).unwrap(),
            &StaticValueData::Int(telos_semantic::static_value::StaticInt::Small(expected)),
            "{name} should preserve selected-branch and operand order"
        );
    }

    let mut lazy_values = StaticValueStore::new();
    assert!(matches!(evaluate_named("LazyAnd", &mut lazy_values), StaticEvalOutcome::Reduced(_)));
    assert!(matches!(evaluate_named("LazyOr", &mut lazy_values), StaticEvalOutcome::Reduced(_)));
    let eager_and = evaluate_named("EagerAnd", &mut lazy_values);
    assert!(
        matches!(eager_and, StaticEvalOutcome::Invalid(StaticEvalError::UnsupportedOperation(_))),
        "an eagerly evaluated unsupported comparison must remain unauthorized, got {eager_and:?}"
    );

    let mut tuple_values = StaticValueStore::new();
    let tuple = evaluate_named("TupleValue", &mut tuple_values);
    let StaticEvalOutcome::Reduced(tuple) = tuple else {
        panic!("checked tuple constructor should reduce, got {tuple:?}");
    };
    assert!(matches!(tuple_values.get(tuple).unwrap(), StaticValueData::Tuple(_)));

    let mut record_values = StaticValueStore::new();
    let record = evaluate_named("RecordValue", &mut record_values);
    let StaticEvalOutcome::Reduced(record) = record else {
        panic!("checked record constructor should reduce, got {record:?}");
    };
    assert!(matches!(record_values.get(record).unwrap(), StaticValueData::Record(_)));

    let mixed_record = evaluate_named("MixedRecordValue", &mut record_values);
    let StaticEvalOutcome::Reduced(mixed_record) = mixed_record else {
        panic!("checked computed-key Record should reduce, got {mixed_record:?}");
    };
    let one = record_values.intern_int(1);
    let two = record_values.intern_int(2);
    let three = record_values.intern_int(3);
    let false_value = record_values.intern_bool(false);
    let expected_mixed_record = record_values
        .intern_record(vec![
            (telos_semantic::field_key::FieldKey::symbol("same"), one),
            (telos_semantic::field_key::FieldKey::string("same"), two),
            (telos_semantic::field_key::FieldKey::int(telos_semantic::scalar::StaticInt::from(42)), three),
            (telos_semantic::field_key::FieldKey::bool(true), false_value),
        ])
        .expect("expected mixed-key static Record");
    assert!(record_values.semantic_eq(mixed_record, expected_mixed_record).unwrap());

    let invalid_record_key = fixture
        .analysis
        .snapshot
        .static_definition(&fixture.decl("main", "InvalidRecordKeyOrder"))
        .and_then(|definition| definition.checked_body.as_ref())
        .expect("checked invalid-key static body");
    let invalid_key_result = StaticEvaluator::new(
        invalid_record_key,
        &mut StaticValueStore::new(),
        &mut QueryBudget::default(),
        &CancellationToken::new(),
        &[],
    )
    .evaluate();
    assert!(matches!(
        invalid_key_result,
        StaticEvalOutcome::Invalid(StaticEvalError::ValueStore(message)) if message.contains("not a valid Record field key")
    ));

    let mut symbol_values = StaticValueStore::new();
    let symbol = evaluate_named("SymbolValue", &mut symbol_values);
    let StaticEvalOutcome::Reduced(symbol) = symbol else {
        panic!("checked symbol literal should reduce, got {symbol:?}");
    };
    assert!(matches!(symbol_values.get(symbol).unwrap(), StaticValueData::Symbol(_)));

    let mut mutable_values = StaticValueStore::new();
    let mutable = evaluate_named("MutableLocal", &mut mutable_values);
    let StaticEvalOutcome::Reduced(mutable) = mutable else {
        panic!("checked mutable local should reduce, got {mutable:?}");
    };
    assert_eq!(
        mutable_values.get(mutable).unwrap(),
        &StaticValueData::Int(telos_semantic::static_value::StaticInt::Small(2))
    );
    let mut ordered_values = StaticValueStore::new();
    let ordered = evaluate_named("OrderedWrites", &mut ordered_values);
    let StaticEvalOutcome::Reduced(ordered) = ordered else {
        panic!("ordered local writes should reduce, got {ordered:?}");
    };
    assert_eq!(
        ordered_values.get(ordered).unwrap(),
        &StaticValueData::Int(telos_semantic::static_value::StaticInt::Small(2)),
        "local statements must execute in source order"
    );

    let uninitialized = fixture
        .analysis
        .snapshot
        .static_definition(&fixture.decl("main", "UninitializedRead"))
        .and_then(|definition| definition.checked_body.as_ref())
        .expect("checked uninitialized-local body");
    let uninitialized_result = StaticEvaluator::new(
        uninitialized,
        &mut StaticValueStore::new(),
        &mut QueryBudget::default(),
        &CancellationToken::new(),
        &[],
    )
    .evaluate();
    assert!(matches!(
        uninitialized_result,
        StaticEvalOutcome::Invalid(StaticEvalError::UninitializedBinding(_))
    ));

    let immutable = fixture
        .analysis
        .snapshot
        .static_definition(&fixture.decl("main", "ImmutableReassignment"))
        .and_then(|definition| definition.checked_body.as_ref())
        .expect("checked immutable-reassignment body");
    assert!(!immutable.diagnostics.is_empty(), "ordinary checking rejects immutable reassignment");
    let immutable_result = StaticEvaluator::new(
        immutable,
        &mut StaticValueStore::new(),
        &mut QueryBudget::default(),
        &CancellationToken::new(),
        &[],
    )
    .evaluate();
    assert!(matches!(immutable_result, StaticEvalOutcome::Invalid(_)));
    assert!(
        checked.module_binding_fingerprint.is_some(),
        "body consumes the ordinary module binding product"
    );
    let applied = fixture
        .analysis
        .snapshot
        .static_definition(&fixture.decl("main", "Applied"))
        .and_then(|definition| definition.checked_body.as_ref())
        .expect("checked static application body");
    assert!(applied.diagnostics.is_empty(), "unexpected application diagnostics: {:?}", applied.diagnostics);
    assert_eq!(applied.static_applications.len(), 1);
    let application = &applied.static_applications[0];
    assert_eq!(application.target, fixture.decl("main", "Literal"));
    assert!(application.signature.parameters.is_empty());
    assert!(application.arguments.is_empty());
    assert!(applied.dependencies.iter().any(|dependency| matches!(
        dependency,
        telos_semantic::checker::analysis::SemanticDependency::StaticDefinition(target)
            if *target == fixture.decl("main", "Literal")
    )));
    let mut wrong_result_application = (**applied).clone();
    let mut wrong_result_products = wrong_result_application.static_applications.to_vec();
    wrong_result_products[0].signature.result_domain = telos_semantic::static_domain::StaticValueDomain::Kind(telos_semantic::types::id::KindId::TYPE);
    wrong_result_application.static_applications = wrong_result_products.into();
    let wrong_result = StaticEvaluator::new(
        &wrong_result_application,
        &mut StaticValueStore::new(),
        &mut QueryBudget::default(),
        &CancellationToken::new(),
        &[],
    )
    .with_static_definitions(fixture.analysis.snapshot.static_definitions())
    .evaluate();
    assert_eq!(wrong_result, StaticEvalOutcome::Invalid(StaticEvalError::UnsupportedExpression));
    let applied_value = fixture
        .analysis
        .snapshot
        .static_definition(&fixture.decl("main", "AppliedValue"))
        .and_then(|definition| definition.checked_body.as_ref())
        .expect("checked value-parameter application body");
    assert!(
        applied_value.diagnostics.is_empty(),
        "unexpected value-application diagnostics: {:?}",
        applied_value.diagnostics
    );
    assert_eq!(applied_value.static_applications.len(), 1);
    let value_application = &applied_value.static_applications[0];
    assert_eq!(value_application.target, fixture.decl("main", "Identity"));
    assert_eq!(value_application.signature.parameters.len(), 1);
    assert!(matches!(
        value_application.arguments.as_ref(),
        [telos_semantic::static_definition::CheckedStaticApplicationArgument::Value { parameter_index: 0, .. }]
    ));
    assert!(applied_value.dependencies.iter().any(|dependency| matches!(
        dependency,
        telos_semantic::checker::analysis::SemanticDependency::StaticDefinition(target)
            if *target == fixture.decl("main", "Identity")
    )));
    let mut application_values = StaticValueStore::new();
    let applied_value_result = StaticEvaluator::new(applied, &mut application_values, &mut QueryBudget::default(), &CancellationToken::new(), &[])
        .with_static_definitions(fixture.analysis.snapshot.static_definitions())
        .evaluate();
    let StaticEvalOutcome::Reduced(applied_value_result) = applied_value_result else {
        panic!("zero-argument static application should reduce: {applied_value_result:?}");
    };
    assert_eq!(
        application_values.get(applied_value_result).unwrap(),
        &StaticValueData::Int(telos_semantic::static_value::StaticInt::Small(3))
    );

    let mut parameter_values = StaticValueStore::new();
    let applied_parameter_result = StaticEvaluator::new(
        applied_value,
        &mut parameter_values,
        &mut QueryBudget::default(),
        &CancellationToken::new(),
        &[],
    )
    .with_static_definitions(fixture.analysis.snapshot.static_definitions())
    .evaluate();
    let StaticEvalOutcome::Reduced(applied_parameter_result) = applied_parameter_result else {
        panic!("value-parameter static application should reduce: {applied_parameter_result:?}");
    };
    assert_eq!(
        parameter_values.get(applied_parameter_result).unwrap(),
        &StaticValueData::Int(telos_semantic::static_value::StaticInt::Small(7))
    );

    let applied_mixed = fixture
        .analysis
        .snapshot
        .static_definition(&fixture.decl("main", "AppliedMixed"))
        .and_then(|definition| definition.checked_body.as_ref())
        .expect("checked mixed-parameter application body");
    let mut mixed_values = StaticValueStore::new();
    let mixed_result = StaticEvaluator::new(applied_mixed, &mut mixed_values, &mut QueryBudget::default(), &CancellationToken::new(), &[])
        .with_type_store(fixture.analysis.snapshot.store())
        .with_static_definitions(fixture.analysis.snapshot.static_definitions())
        .evaluate();
    let StaticEvalOutcome::Reduced(mixed_result) = mixed_result else {
        panic!("mixed kinded/value static application should reduce: {mixed_result:?}");
    };
    assert_eq!(
        mixed_values.get(mixed_result).unwrap(),
        &StaticValueData::Int(telos_semantic::static_value::StaticInt::Small(9))
    );

    let int_form = fixture
        .analysis
        .snapshot
        .declarations
        .form(&telos_semantic::core_surface::universe_declaration(telos_native_meta::UniverseKey::Int))
        .expect("canonical Int TypeId");
    let mut kind_values = StaticValueStore::new();
    let fixed_body = fixture
        .analysis
        .snapshot
        .static_definition(&fixture.decl("main", "FixedKind"))
        .and_then(|product| product.checked_body.as_ref())
        .expect("checked independent kinded result");
    let fixed_zero = kind_values.intern_int(0);
    let fixed_result = StaticEvaluator::new(
        fixed_body,
        &mut kind_values,
        &mut QueryBudget::default(),
        &CancellationToken::new(),
        &[telos_semantic::static_eval::StaticArgument::Value(fixed_zero)],
    )
    .with_type_store(fixture.analysis.snapshot.store())
    .evaluate();
    assert_eq!(fixed_result, StaticEvalOutcome::ReducedKinded(int_form));

    let forward_body = fixture
        .analysis
        .snapshot
        .static_definition(&fixture.decl("main", "ForwardKind"))
        .and_then(|product| product.checked_body.as_ref())
        .expect("checked kinded parameter forwarding");
    let zero = kind_values.intern_int(0);
    let forwarded = StaticEvaluator::new(
        forward_body,
        &mut kind_values,
        &mut QueryBudget::default(),
        &CancellationToken::new(),
        &[
            telos_semantic::static_eval::StaticArgument::Kinded(int_form),
            telos_semantic::static_eval::StaticArgument::Value(zero),
        ],
    )
    .with_type_store(fixture.analysis.snapshot.store())
    .evaluate();
    assert_eq!(
        forwarded,
        StaticEvalOutcome::ReducedKinded(int_form),
        "forwarding preserves canonical TypeId identity"
    );

    let evaluate_kinded_application = |name: &str, values: &mut StaticValueStore| {
        let checked = fixture
            .analysis
            .snapshot
            .static_definition(&fixture.decl("main", name))
            .and_then(|product| product.checked_body.as_ref())
            .expect("checked kinded application body");
        StaticEvaluator::new(checked, values, &mut QueryBudget::default(), &CancellationToken::new(), &[])
            .with_type_store(fixture.analysis.snapshot.store())
            .with_static_definitions(fixture.analysis.snapshot.static_definitions())
            .evaluate()
    };
    let applied_fixed = fixture
        .analysis
        .snapshot
        .static_definition(&fixture.decl("main", "AppliedFixedKind"))
        .and_then(|product| product.checked_body.as_ref())
        .expect("checked nested kinded application");
    let consumer_application = applied_fixed
        .static_applications
        .iter()
        .find(|application| application.target == fixture.decl("main", "KindConsumer"))
        .expect("checked outer kind consumer application");
    assert!(
        matches!(
            consumer_application.arguments.as_ref(),
            [telos_semantic::static_definition::CheckedStaticApplicationArgument::KindedExpression { parameter_index: 0, .. }]
        ),
        "expected checked nested static application argument, got {:?}",
        consumer_application.arguments
    );
    for name in ["AppliedFixedKind", "AppliedForwardKind"] {
        let mut values = StaticValueStore::new();
        let outcome = evaluate_kinded_application(name, &mut values);
        let StaticEvalOutcome::Reduced(result) = outcome else {
            panic!("nested kinded application {name} should reduce, got {outcome:?}");
        };
        assert_eq!(
            values.get(result).unwrap(),
            &StaticValueData::Int(telos_semantic::static_value::StaticInt::Small(11))
        );
    }
    let mut composite_values = StaticValueStore::new();
    assert_eq!(
        evaluate_kinded_application("AppliedCompositeKind", &mut composite_values),
        StaticEvalOutcome::Invalid(StaticEvalError::UnsupportedExpression),
        "composite TypeForm substitution must fail closed"
    );

    let outer = fixture
        .analysis
        .snapshot
        .static_definition(&fixture.decl("main", "OuterValue"))
        .and_then(|definition| definition.checked_body.as_ref())
        .expect("checked outer application body");
    let mut nested_values = StaticValueStore::new();
    let nested_result = StaticEvaluator::new(outer, &mut nested_values, &mut QueryBudget::default(), &CancellationToken::new(), &[])
        .with_static_definitions(fixture.analysis.snapshot.static_definitions())
        .evaluate();
    let StaticEvalOutcome::Reduced(nested_result) = nested_result else {
        panic!("nested non-recursive static application should reduce: {nested_result:?}");
    };
    assert_eq!(
        nested_values.get(nested_result).unwrap(),
        &StaticValueData::Int(telos_semantic::static_value::StaticInt::Small(3))
    );

    let static_point = fixture
        .analysis
        .snapshot
        .static_definition(&fixture.decl("main", "StaticPoint"))
        .and_then(|definition| definition.checked_body.as_ref())
        .expect("checked data construction body");
    assert_eq!(static_point.static_constructions.len(), 1);
    let point_construction = static_point.static_constructions.values().next().unwrap();
    assert!(matches!(
        point_construction.target,
        telos_semantic::identity::InvocationTargetId::DataConstructor(_)
    ));
    assert!(point_construction.arguments.iter().any(|argument| matches!(
        &argument.payload,
        telos_semantic::static_definition::CheckedStaticPayloadId::DataComponent(component) if component.index == 0
    )));
    let mut point_values = StaticValueStore::new();
    let mut point_budget = QueryBudget::default();
    let point_result = StaticEvaluator::new(static_point, &mut point_values, &mut point_budget, &CancellationToken::new(), &[])
        .with_semantic_tables(
            fixture.analysis.snapshot.store(),
            &fixture.analysis.snapshot.data_semantics,
            &fixture.analysis.snapshot.enum_semantics,
        )
        .evaluate();
    let StaticEvalOutcome::Reduced(point_result) = point_result else {
        panic!("checked static Data construction should reduce: {point_result:?}");
    };
    let point_info = fixture.analysis.snapshot.data_semantics.data_info(&fixture.decl("main", "Point")).unwrap();
    let point_one = point_values.intern_int(1);
    let point_two = point_values.intern_int(2);
    let expected_point = point_values
        .intern_data(
            point_info,
            point_construction.result_type,
            vec![
                (point_info.components[0].id.clone(), point_one),
                (point_info.components[1].id.clone(), point_two),
            ],
            fixture.analysis.snapshot.store(),
        )
        .unwrap();
    assert_eq!(point_result, expected_point, "labeled source order must not replace canonical component order");
    let mut bounded_point_values = StaticValueStore::new();
    let mut bounded_point_budget = QueryBudget::default();
    let bounded_point_result = StaticEvaluator::new(
        static_point,
        &mut bounded_point_values,
        &mut bounded_point_budget,
        &CancellationToken::new(),
        &[],
    )
    .with_static_limits(telos_semantic::static_eval::budget::StaticEvalLimits {
        max_semantic_bytes: 2,
        ..Default::default()
    })
    .with_semantic_tables(
        fixture.analysis.snapshot.store(),
        &fixture.analysis.snapshot.data_semantics,
        &fixture.analysis.snapshot.enum_semantics,
    )
    .evaluate();
    assert!(matches!(bounded_point_result, StaticEvalOutcome::BudgetExceeded(_)));
    assert_eq!(bounded_point_values.len(), 2, "budget exhaustion occurs before the Data value node is interned");

    let evaluate_variant = |name: &str, values: &mut StaticValueStore| {
        let checked = fixture
            .analysis
            .snapshot
            .static_definition(&fixture.decl("main", name))
            .and_then(|definition| definition.checked_body.as_ref())
            .expect("checked static variant construction body");
        StaticEvaluator::new(checked, values, &mut QueryBudget::default(), &CancellationToken::new(), &[])
            .with_semantic_tables(
                fixture.analysis.snapshot.store(),
                &fixture.analysis.snapshot.data_semantics,
                &fixture.analysis.snapshot.enum_semantics,
            )
            .evaluate()
    };
    let mut variant_values = StaticValueStore::new();
    let left_value = evaluate_variant("StaticLeft", &mut variant_values);
    let right_value = evaluate_variant("StaticRight", &mut variant_values);
    let (StaticEvalOutcome::Reduced(left_value), StaticEvalOutcome::Reduced(right_value)) = (left_value, right_value) else {
        panic!("exact static Variant constructions should reduce");
    };
    assert!(matches!(variant_values.get(left_value).unwrap(), StaticValueData::Variant(_)));
    assert!(matches!(variant_values.get(right_value).unwrap(), StaticValueData::Variant(_)));
    assert_ne!(
        left_value, right_value,
        "same-named cases in distinct enum owners keep distinct canonical identity"
    );

    let recursive = fixture
        .analysis
        .snapshot
        .static_definition(&fixture.decl("main", "RecursiveValue"))
        .and_then(|definition| definition.checked_body.as_ref())
        .expect("checked recursive application body");
    let mut recursive_values = StaticValueStore::new();
    let mut recursive_budget = QueryBudget::default();
    let recursive_cancellation = CancellationToken::new();
    let mut recursive_evaluator = StaticEvaluator::new(recursive, &mut recursive_values, &mut recursive_budget, &recursive_cancellation, &[])
        .with_static_definitions(fixture.analysis.snapshot.static_definitions());
    let recursive_result = recursive_evaluator.evaluate();
    assert!(matches!(recursive_result, StaticEvalOutcome::Recursive(_)));
    assert!(recursive_evaluator.trace().iter().any(|frame| matches!(
        frame,
        telos_semantic::static_eval::StaticEvalTraceFrame::Application { target, .. }
            if *target == fixture.decl("main", "RecursiveValue")
    )));
    assert!(
        recursive_evaluator
            .trace()
            .iter()
            .any(|frame| matches!(frame, telos_semantic::static_eval::StaticEvalTraceFrame::Expression(_)))
    );
    let mutual = fixture
        .analysis
        .snapshot
        .static_definition(&fixture.decl("main", "RecursiveA"))
        .and_then(|definition| definition.checked_body.as_ref())
        .expect("checked mutually recursive application body");
    let mutual_result = StaticEvaluator::new(
        mutual,
        &mut StaticValueStore::new(),
        &mut QueryBudget::default(),
        &CancellationToken::new(),
        &[],
    )
    .with_static_definitions(fixture.analysis.snapshot.static_definitions())
    .evaluate();
    assert!(matches!(mutual_result, StaticEvalOutcome::Recursive(_)));

    let mut exhausted_budget = QueryBudget::default();
    let budget_result = StaticEvaluator::new(applied, &mut StaticValueStore::new(), &mut exhausted_budget, &CancellationToken::new(), &[])
        .with_static_limits(telos_semantic::static_eval::budget::StaticEvalLimits {
            max_fuel: 0,
            ..Default::default()
        })
        .with_static_definitions(fixture.analysis.snapshot.static_definitions())
        .evaluate();
    assert!(matches!(budget_result, StaticEvalOutcome::BudgetExceeded(_)));
    let module_bindings = fixture
        .analysis
        .snapshot
        .module_static_bindings
        .get(&module)
        .expect("published module bindings");
    let base = SymbolId { module, name: "base".into() };
    assert_eq!(
        module_bindings.get(&base).expect("canonical const symbol").phase,
        telos_semantic::module_bindings::ModuleBindingPhase::StaticConstant
    );
}

#[test]
fn canonical_static_lowering_uses_checked_number_add_authorization() {
    let fixture = registered_fixture().module("main", "type AddLiteral: Int = 1 + 2").analyze();
    let definition = fixture
        .analysis
        .snapshot
        .static_definition(&fixture.decl("main", "AddLiteral"))
        .expect("resolved checked addition definition");
    let body = definition.checked_body.as_ref().expect("checked addition body");
    let mut values = (**fixture.analysis.snapshot.static_values()).clone();
    let program = telos_semantic::static_definition::CanonicalStaticProgram::from_checked_body(body, &mut values, fixture.analysis.snapshot.store())
        .expect("checked Number.add intrinsic may be canonically lowered");
    let mut types = Arc::clone(&fixture.analysis.snapshot.store);
    let mut budget = QueryBudget::default();
    let cancellation = CancellationToken::new();
    let mut evaluator = StaticEvaluator::for_canonical_definition(&definition.definition, &program, &mut values, &mut budget, &cancellation, &[])
        .with_semantic_tables_mut(
            Arc::make_mut(&mut types),
            &fixture.analysis.snapshot.data_semantics,
            &fixture.analysis.snapshot.enum_semantics,
        )
        .with_static_definitions(fixture.analysis.snapshot.static_definitions())
        .with_static_constants(fixture.analysis.snapshot.static_constants())
        .with_hierarchy(fixture.analysis.snapshot.hierarchy().as_ref());
    let result = evaluator.evaluate();
    let StaticEvalOutcome::Reduced(value) = result else {
        panic!("authorized canonical Number.add should reduce, got {result:?}");
    };
    assert_eq!(
        values.get(value).expect("canonical value belongs to its store"),
        &StaticValueData::Int(telos_semantic::static_value::StaticInt::Small(3))
    );
}

#[test]
fn canonical_static_lowering_rejects_unapproved_unary_operation() {
    let fixture = registered_fixture().module("main", "type Negative: Int = -1").analyze();
    let definition = fixture
        .analysis
        .snapshot
        .static_definition(&fixture.decl("main", "Negative"))
        .expect("resolved negative static definition");
    let body = definition.checked_body.as_ref().expect("checked negative body");
    let mut values = (**fixture.analysis.snapshot.static_values()).clone();
    let error = telos_semantic::static_definition::CanonicalStaticProgram::from_checked_body(body, &mut values, fixture.analysis.snapshot.store())
        .expect_err("canonical lowering must not execute unary syntax without a checked static intrinsic");
    assert!(
        error.to_string().contains("unary operation has no checked static intrinsic authorization"),
        "unexpected canonical lowering failure: {error}"
    );
}

#[test]
fn symbolic_vector_identity_spread_stays_unreduced_before_reading_its_source() {
    let fixture = crate::semantic::support::Fixture::new(
        "class Copier<N: Int> { Self.copy(_ source: Vector<Int, N>) -> Vector<Int, N> { <Int, N>[*source] } }\n\
         const source: Vector<Int, 2> = <Int, 2>[1, 2]\n\
         const copied: Vector<Int, 2> = <Int, 2>[*source]\n",
    );
    fixture.assert_no_error_diagnostics();
    let symbolic = fixture.callable("Copier", "copy", telos_semantic::identity::DispatchSide::Class);
    let symbolic_resolution = symbolic.sequence_literals.values().next().expect("generic checked identity spread");
    let symbolic_type = symbolic_resolution.result_type;
    let symbolic_extent = symbolic_resolution.extent.expect("symbolic Vector extent");
    assert!(matches!(
        fixture.analysis.snapshot.store.get(symbolic_extent),
        telos_semantic::types::store::TypeData::Parameter(_)
    ));

    let copied = fixture
        .analysis
        .snapshot
        .static_constant(&telos_semantic::static_constant::StaticConstantId::new(fixture.module.clone(), "copied"))
        .expect("checked constant identity spread");
    let mut checked = copied.checked.as_ref().unwrap().expression.clone();
    let mut resolutions = (*checked.sequence_literals).clone();
    let expression_id = resolutions.keys().next().copied().expect("checked constant literal");
    let resolution = resolutions
        .get_source_mut(&expression_id)
        .expect("source analysis map")
        .expect("checked constant literal");
    let source_range = *resolution.exact_expansions.keys().next().expect("checked Vector spread source range");
    resolution.result_type = symbolic_type;
    resolution.extent = Some(symbolic_extent);
    resolution.construction = telos_semantic::checker::SequenceConstructionPlan::VectorIdentitySpread {
        source_range,
        extent: symbolic_extent,
    };
    resolution
        .exact_expansions
        .insert_source(
            source_range,
            telos_semantic::checker::SequenceExpansionResolution::VectorStorage { extent: symbolic_extent },
        )
        .expect("source expansion map");
    checked.sequence_literals = Arc::new(resolutions);

    let mut values = StaticValueStore::new();
    let outcome = StaticEvaluator::for_checked_expression(&checked, &mut values, &mut QueryBudget::default(), &CancellationToken::new())
        .with_type_store(&fixture.analysis.snapshot.store)
        .evaluate();
    assert!(matches!(outcome, StaticEvalOutcome::Symbolic(_)));
    assert_eq!(
        values.len(),
        0,
        "the symbolic spread must stop before reading its source or publishing a sequence root"
    );
}

#[test]
fn static_return_control_propagates_to_root_and_stops_at_call_boundaries() {
    let fixture = registered_fixture()
        .module(
            "main",
            r#"
type ReturnEarly: Int { return 7
 999 }
type ReturnUnit: Unit { return
 7 }
type ReturnNestedIf: Int { if true { if false { return 1 } else { return 2 } }
 return 3 }
type ReturnElse: Int { if false { return 1 } else { return 4 }
 999 }
type ReturnUntaken: Bool { if true { return false } else { true and (true == true) }
 true }
type ReturnInner: Int { return 2
 999 }
type ReturnMiddle: Int { let value = ReturnInner<>
 return value + 3
 999 }
type ReturnOuter: Int { let value = ReturnMiddle<>
 value + 1 }
type ReturnKinded: Type { return Int
 String }
type ReturnKindedCaller: Type = ReturnKinded<>
type WrongKindedReturn: Type { return 1 }
type EscapedBreak: Int { break
 1 }
type EscapedContinue: Int { continue
 2 }
type BreakCallee: Int { break
 1 }
type BreakCaller: Int { BreakCallee<> }
"#,
        )
        .analyze();

    let evaluate = |name: &str, values: &mut StaticValueStore, budget: &mut QueryBudget, cancellation: &CancellationToken| {
        let checked = fixture
            .analysis
            .snapshot
            .static_definition(&fixture.decl("main", name))
            .and_then(|product| product.checked_body.as_ref())
            .unwrap_or_else(|| panic!("checked static definition {name}"));
        StaticEvaluator::new(checked, values, budget, cancellation, &[])
            .with_type_store(fixture.analysis.snapshot.store())
            .with_static_definitions(fixture.analysis.snapshot.static_definitions())
            .evaluate()
    };

    for (name, expected) in [("ReturnEarly", 7), ("ReturnNestedIf", 2), ("ReturnElse", 4), ("ReturnOuter", 6)] {
        let mut values = StaticValueStore::new();
        let outcome = evaluate(name, &mut values, &mut QueryBudget::default(), &CancellationToken::new());
        let StaticEvalOutcome::Reduced(value) = outcome else {
            panic!("{name} should reduce through its return path, got {outcome:?}");
        };
        assert_eq!(
            values.get(value).unwrap(),
            &StaticValueData::Int(telos_semantic::static_value::StaticInt::Small(expected)),
            "{name} should preserve the selected return value"
        );
    }

    let mut unit_values = StaticValueStore::new();
    let unit = evaluate("ReturnUnit", &mut unit_values, &mut QueryBudget::default(), &CancellationToken::new());
    let StaticEvalOutcome::Reduced(unit) = unit else {
        panic!("return without an expression should return Unit, got {unit:?}");
    };
    assert_eq!(unit_values.get(unit).unwrap(), &StaticValueData::Unit);

    let mut untaken_values = StaticValueStore::new();
    let untaken = evaluate("ReturnUntaken", &mut untaken_values, &mut QueryBudget::default(), &CancellationToken::new());
    let StaticEvalOutcome::Reduced(untaken) = untaken else {
        panic!("the untaken unsupported branch should stay unevaluated, got {untaken:?}");
    };
    assert_eq!(untaken_values.get(untaken).unwrap(), &StaticValueData::Bool(false));

    let mut kinded_values = StaticValueStore::new();
    let return_kinded_caller = fixture
        .analysis
        .snapshot
        .static_definition(&fixture.decl("main", "ReturnKindedCaller"))
        .and_then(|product| product.checked_body.as_ref())
        .expect("checked kinded caller body");
    let mut kinded_budget = QueryBudget::default();
    let kinded_cancellation = CancellationToken::new();
    let mut kinded_evaluator = StaticEvaluator::new(return_kinded_caller, &mut kinded_values, &mut kinded_budget, &kinded_cancellation, &[])
        .with_type_store(fixture.analysis.snapshot.store())
        .with_static_definitions(fixture.analysis.snapshot.static_definitions());
    let kinded = kinded_evaluator.evaluate();
    let return_kinded_body = fixture
        .analysis
        .snapshot
        .static_definition(&fixture.decl("main", "ReturnKinded"))
        .and_then(|product| product.checked_body.as_ref())
        .expect("checked kinded return body");
    let int_type = return_kinded_body
        .expressions
        .values()
        .find_map(|analysis| match analysis.denotation.as_ref() {
            Some(
                telos_semantic::types::denotation::SemanticDenotation::TypeForm(form) | telos_semantic::types::denotation::SemanticDenotation::StaticTerm(form),
            ) => Some(*form),
            _ => None,
        })
        .expect("return expression has canonical type-form denotation");
    assert_eq!(kinded, StaticEvalOutcome::ReducedKinded(int_type), "trace: {:?}", kinded_evaluator.trace());

    let wrong_kinded = fixture
        .analysis
        .snapshot
        .static_definition(&fixture.decl("main", "WrongKindedReturn"))
        .and_then(|product| product.checked_body.as_ref())
        .expect("checked wrong-kind return body");
    assert!(
        wrong_kinded
            .diagnostics
            .iter()
            .any(|diagnostic| diagnostic.code == telos_semantic::diagnostic::DiagnosticCode::TypeMismatch)
    );

    for name in ["EscapedBreak", "EscapedContinue", "BreakCaller"] {
        let outcome = evaluate(name, &mut StaticValueStore::new(), &mut QueryBudget::default(), &CancellationToken::new());
        assert_eq!(
            outcome,
            StaticEvalOutcome::Invalid(StaticEvalError::UnsupportedExpression),
            "{name} must not escape its loop boundary"
        );
    }

    let mut bounded_values = StaticValueStore::new();
    let checked = fixture
        .analysis
        .snapshot
        .static_definition(&fixture.decl("main", "ReturnEarly"))
        .and_then(|definition| definition.checked_body.as_ref())
        .expect("checked return body");
    // Guest execution fuel, unlike semantic query work, is consumed by
    // evaluation of the return expression itself.
    let bounded = StaticEvaluator::new(checked, &mut bounded_values, &mut QueryBudget::default(), &CancellationToken::new(), &[])
        .with_type_store(fixture.analysis.snapshot.store())
        .with_static_definitions(fixture.analysis.snapshot.static_definitions())
        .with_static_limits(telos_semantic::static_eval::budget::StaticEvalLimits {
            max_fuel: 0,
            ..Default::default()
        })
        .evaluate();
    assert!(matches!(bounded, StaticEvalOutcome::BudgetExceeded(_)), "{bounded:?}");
    let cancellation = CancellationToken::new();
    cancellation.cancel();
    let cancelled = evaluate("ReturnEarly", &mut StaticValueStore::new(), &mut QueryBudget::default(), &cancellation);
    assert_eq!(cancelled, StaticEvalOutcome::Cancelled);
}

#[test]
fn static_while_uses_loop_control_work_and_rejects_while_true_as_static_control() {
    let boolean_flag_loop = |name: &str, iterations: usize| {
        let flags = (0..iterations).map(|index| format!("flag_{index}")).collect::<Vec<_>>();
        let declarations = flags.iter().map(|flag| format!("  let mut {flag} = true\n")).collect::<String>();
        let condition = flags.join(" or ");
        let mut branch = format!("{last} = false", last = flags.last().expect("at least one loop flag"));
        for index in (0..iterations.saturating_sub(1)).rev() {
            branch = format!("if {} {{ {} = false }} else {{ {branch} }}", flags[index], flags[index]);
        }
        format!("type {name}: Unit {{\n{declarations}  while {condition} {{\n    {branch}\n  }}\n}}\n")
    };
    let mut source = String::from(
        r#"
type RecursiveBody: Int { RecursiveBody<> }
type WhileZero: Int { let mut n = 4
  while false { RecursiveBody<> }
  n }
type WhileBreak: Unit { while true {
  break
  RecursiveBody<>
} }
type WhileContinue: Bool {
  let mut first = true
  let mut second = true
  while first or second {
    if first { first = false
      continue }
    second = false
  }
  second }
type WhileReturn: Int { while true { return 13
  RecursiveBody<> }
  17 }
type WhileNested: Bool {
  let mut outer_first = true
  let mut outer_second = true
  while outer_first or outer_second {
    let mut inner_first = true
    let mut inner_second = true
    while inner_first or inner_second {
      if inner_first { inner_first = false } else { inner_second = false }
    }
    if outer_first { outer_first = false } else { outer_second = false }
  }
  outer_second }
type WhileForever: Unit { while true {} }
type ExplicitWhileTrue: Int { || { false }.whileTrue || { 1 } }
type WhileNonBool: Int { while 1 { break }
  2 }
"#,
    );
    source.push_str(&boolean_flag_loop("WhileShort", 2));
    source.push_str(&boolean_flag_loop("WhileLong", 64));
    let fixture = registered_fixture().module("main", source.as_str()).analyze();

    let evaluate = |name: &str, budget: &mut QueryBudget, cancellation: &CancellationToken, max_fuel: u64| {
        let checked = fixture
            .analysis
            .snapshot
            .static_definition(&fixture.decl("main", name))
            .and_then(|definition| definition.checked_body.as_ref())
            .unwrap_or_else(|| panic!("checked static definition {name}"));
        let mut values = StaticValueStore::new();
        let mut evaluator = StaticEvaluator::new(checked, &mut values, budget, cancellation, &[])
            .with_static_limits(telos_semantic::static_eval::budget::StaticEvalLimits {
                max_fuel,
                ..Default::default()
            })
            .with_type_store(fixture.analysis.snapshot.store())
            .with_static_definitions(fixture.analysis.snapshot.static_definitions());
        let outcome = evaluator.evaluate();
        let fuel = evaluator.static_usage().fuel;
        (outcome, values, fuel)
    };

    for (name, expected) in [("WhileZero", 4), ("WhileReturn", 13)] {
        let (outcome, values, _) = evaluate(name, &mut QueryBudget::default(), &CancellationToken::new(), 1_000_000);
        let StaticEvalOutcome::Reduced(value) = outcome else {
            panic!("{name} should reduce, got {outcome:?}");
        };
        assert_eq!(
            values.get(value).unwrap(),
            &StaticValueData::Int(telos_semantic::static_value::StaticInt::Small(expected)),
            "unexpected result for {name}"
        );
    }

    for name in ["WhileShort", "WhileBreak"] {
        let (outcome, values, _) = evaluate(name, &mut QueryBudget::default(), &CancellationToken::new(), 1_000_000);
        let StaticEvalOutcome::Reduced(value) = outcome else {
            panic!("{name} should reduce, got {outcome:?}");
        };
        assert_eq!(values.get(value).unwrap(), &StaticValueData::Unit, "unexpected result for {name}");
    }
    for (name, expected) in [("WhileContinue", false), ("WhileNested", false)] {
        let (outcome, values, _) = evaluate(name, &mut QueryBudget::default(), &CancellationToken::new(), 1_000_000);
        let StaticEvalOutcome::Reduced(value) = outcome else {
            panic!("{name} should reduce, got {outcome:?}");
        };
        assert_eq!(values.get(value).unwrap(), &StaticValueData::Bool(expected), "unexpected result for {name}");
    }

    let mut short_budget = QueryBudget::default();
    let (short, _, short_fuel) = evaluate("WhileShort", &mut short_budget, &CancellationToken::new(), 1_000_000);
    assert!(matches!(short, StaticEvalOutcome::Reduced(_)));
    let mut long_budget = QueryBudget::new(1_000_000);
    let (long, _, long_fuel) = evaluate("WhileLong", &mut long_budget, &CancellationToken::new(), 1_000_000);
    assert!(matches!(long, StaticEvalOutcome::Reduced(_)));
    assert!(long_fuel > short_fuel, "longer loops must charge more semantic fuel");

    let mut bounded_budget = QueryBudget::default();
    let (bounded, _, _) = evaluate("WhileForever", &mut bounded_budget, &CancellationToken::new(), 64);
    assert!(matches!(bounded, StaticEvalOutcome::BudgetExceeded(_)));

    let cancellation = CancellationToken::new();
    cancellation.cancel();
    let (pre_cancelled, _, _) = evaluate("WhileForever", &mut QueryBudget::default(), &cancellation, 1_000_000);
    assert_eq!(pre_cancelled, StaticEvalOutcome::Cancelled);

    let checked = fixture
        .analysis
        .snapshot
        .static_definition(&fixture.decl("main", "WhileForever"))
        .and_then(|definition| definition.checked_body.as_ref())
        .expect("checked infinite-loop workload");
    let cancellation = CancellationToken::new();
    let cancel_after_start = cancellation.clone();
    let canceller = std::thread::spawn(move || {
        std::thread::sleep(std::time::Duration::from_millis(10));
        cancel_after_start.cancel();
    });
    let mut active_budget = QueryBudget::new(10_000_000);
    let mut values = StaticValueStore::new();
    let mut evaluator = StaticEvaluator::new(checked, &mut values, &mut active_budget, &cancellation, &[])
        .with_static_limits(telos_semantic::static_eval::budget::StaticEvalLimits {
            max_fuel: u64::MAX,
            ..Default::default()
        })
        .with_type_store(fixture.analysis.snapshot.store())
        .with_static_definitions(fixture.analysis.snapshot.static_definitions());
    let active = evaluator.evaluate();
    let active_fuel = evaluator.static_usage().fuel;
    canceller.join().expect("active cancellation worker");
    assert_eq!(active, StaticEvalOutcome::Cancelled);
    assert!(active_fuel > 0, "active cancellation must follow charged guest work");

    let explicit_while_true = fixture
        .analysis
        .snapshot
        .static_definition(&fixture.decl("main", "ExplicitWhileTrue"))
        .and_then(|definition| definition.checked_body.as_ref())
        .expect("checked explicit whileTrue send");
    let explicit = StaticEvaluator::new(
        explicit_while_true,
        &mut StaticValueStore::new(),
        &mut QueryBudget::default(),
        &CancellationToken::new(),
        &[],
    )
    .with_static_definitions(fixture.analysis.snapshot.static_definitions())
    .evaluate();
    assert_eq!(explicit, StaticEvalOutcome::Invalid(StaticEvalError::UnsupportedExpression));

    let non_bool = fixture
        .analysis
        .snapshot
        .static_definition(&fixture.decl("main", "WhileNonBool"))
        .and_then(|definition| definition.checked_body.as_ref())
        .expect("checked non-Bool while condition");
    assert!(
        non_bool
            .diagnostics
            .iter()
            .any(|diagnostic| diagnostic.code == telos_semantic::diagnostic::DiagnosticCode::TypeMismatch)
    );
}

#[test]
fn static_evaluator_resource_work_scales_and_cancellation_is_cooperative() {
    let long_body = (0..4_000).map(|index| format!("  let value_{index} = {index}\n")).collect::<String>() + "  value_3999\n";
    let mut source = String::from(
        "type SequenceShort: Int { let a = 1\n a }\n\
         type SequenceLong: Int { let a = 1\n let b = 2\n let c = 3\n let d = 4\n let e = 5\n let f = 6\n let g = 7\n let h = 8\n h }\n\
         type DeepConditional: Int { if true { if true { if true { if true { 1 } else { 2 } } else { 3 } } else { 4 } } else { 5 } }\n\
         type CallLeaf: Int = 1\n\
         type CallInner: Int { let value = CallLeaf<>\n value + 1 }\n\
         type CallOuter: Int { let value = CallInner<>\n value + CallLeaf<> }\n\
         type ReturnBeforeCall: Int { return 9\n CallOuter<> }\n\
         type CancelLong: Int {\n",
    );
    source.push_str(&long_body);
    source.push_str("}\n");

    let fixture = registered_fixture().module("main", source.as_str()).analyze();
    let evaluate = |name: &str, budget: &mut QueryBudget, cancellation: &CancellationToken| {
        let checked = fixture
            .analysis
            .snapshot
            .static_definition(&fixture.decl("main", name))
            .and_then(|definition| definition.checked_body.as_ref())
            .unwrap_or_else(|| panic!("checked static definition {name}"));
        let mut values = StaticValueStore::new();
        let mut evaluator = StaticEvaluator::new(checked, &mut values, budget, cancellation, &[])
            .with_type_store(fixture.analysis.snapshot.store())
            .with_static_definitions(fixture.analysis.snapshot.static_definitions());
        let outcome = evaluator.evaluate();
        (outcome, evaluator.static_usage().fuel)
    };

    let (short, short_steps) = evaluate("SequenceShort", &mut QueryBudget::default(), &CancellationToken::new());
    assert!(matches!(short, StaticEvalOutcome::Reduced(_)));
    let (long, long_steps) = evaluate("SequenceLong", &mut QueryBudget::default(), &CancellationToken::new());
    assert!(matches!(long, StaticEvalOutcome::Reduced(_)));
    assert!(
        long_steps > short_steps,
        "longer statement sequences must charge more work: {long_steps} <= {short_steps}"
    );

    let (deep, deep_steps) = evaluate("DeepConditional", &mut QueryBudget::default(), &CancellationToken::new());
    assert!(matches!(deep, StaticEvalOutcome::Reduced(_)));
    let (nested, nested_steps) = evaluate("CallOuter", &mut QueryBudget::default(), &CancellationToken::new());
    assert!(matches!(nested, StaticEvalOutcome::Reduced(_)));
    assert!(nested_steps > short_steps, "nested static applications must charge their work");
    assert!(deep_steps > short_steps, "nested conditional work must charge its selected path");

    let (early, early_steps) = evaluate("ReturnBeforeCall", &mut QueryBudget::default(), &CancellationToken::new());
    assert!(matches!(early, StaticEvalOutcome::Reduced(_)));
    assert!(early_steps < nested_steps, "early return must skip later static application work");

    let checked = fixture
        .analysis
        .snapshot
        .static_definition(&fixture.decl("main", "CancelLong"))
        .and_then(|definition| definition.checked_body.as_ref())
        .expect("checked cancellation workload");
    let cancellation = CancellationToken::new();
    let cancel_after_start = cancellation.clone();
    let canceller = std::thread::spawn(move || {
        std::thread::sleep(std::time::Duration::from_millis(10));
        cancel_after_start.cancel();
    });
    let mut values = StaticValueStore::new();
    let mut budget = QueryBudget::new(100_000);
    let mut evaluator = StaticEvaluator::new(checked, &mut values, &mut budget, &cancellation, &[])
        .with_type_store(fixture.analysis.snapshot.store())
        .with_static_definitions(fixture.analysis.snapshot.static_definitions());
    let outcome = evaluator.evaluate();
    let fuel = evaluator.static_usage().fuel;
    canceller.join().expect("cancellation worker");
    assert_eq!(outcome, StaticEvalOutcome::Cancelled);
    assert!(fuel > 0, "cancellation must be observed during active evaluation");
}

fn imported_const_input(provider_source: &str, generation: u64) -> (SemanticWorkspaceInput, ModuleIdPair) {
    let project = ResolvedProjectId::from_raw(1);
    let module_id =
        |name: &str| telos_modules::identity::ModuleId::resolved(project, ModulePath::from_components(vec![ModuleComponent::from_identifier(name).unwrap()]));
    let provider = module_id("provider");
    let consumer = module_id("consumer");
    let provider_source: Arc<str> = Arc::from(provider_source);
    let consumer_source: Arc<str> = Arc::from("from provider import base as imported\ntype ReadImported: Int = imported\n");
    let provider_program = Arc::new(telos_ast::parse(&provider_source, 0).program);
    let consumer_program = Arc::new(telos_ast::parse(&consumer_source, 0).program);
    let sources = BTreeMap::from([
        (
            provider.clone(),
            Arc::new(ParsedModuleUnit::new(
                provider.clone(),
                ModuleKind::Module,
                None,
                provider_source,
                provider_program,
            )),
        ),
        (
            consumer.clone(),
            Arc::new(ParsedModuleUnit::new(
                consumer.clone(),
                ModuleKind::Module,
                None,
                consumer_source,
                consumer_program,
            )),
        ),
    ]);
    let symbol = SymbolId {
        module: provider.clone(),
        name: "base".into(),
    };
    let export = crate::route_fixture::binding_getter(
        "base",
        symbol.clone(),
        telos_modules::interface::ModuleBindingSemantics::Declaration,
        Default::default(),
    );
    let provider_linked = LinkedModule {
        interface: LinkedModuleInterface {
            module: provider.clone(),
            kind: ModuleKind::Module,
            routes: crate::route_fixture::getter_routes(telos_modules::authority::ModuleAuthorityMap::Source(BTreeMap::from([("base".into(), export)]))),
            metadata: ModuleMetadata::default(),
        },
        bindings: ModuleBindingLayout {
            local_globals: telos_modules::authority::ModuleAuthorityMap::Source(BTreeMap::from([("base".into(), GlobalBindingId(0))])),
            imports: telos_modules::authority::ModuleAuthorityMap::Source(BTreeMap::new()),
            import_writes: Default::default(),
        },
        linked_reads: Vec::new(),
        runtime_dependencies: Vec::new(),
    };
    let consumer_linked = LinkedModule {
        interface: LinkedModuleInterface {
            module: consumer.clone(),
            kind: ModuleKind::Module,
            routes: crate::route_fixture::getter_routes(telos_modules::authority::ModuleAuthorityMap::Source(BTreeMap::new())),
            metadata: ModuleMetadata::default(),
        },
        bindings: ModuleBindingLayout {
            local_globals: telos_modules::authority::ModuleAuthorityMap::Source(BTreeMap::new()),
            imports: telos_modules::authority::ModuleAuthorityMap::Source(BTreeMap::from([("imported".into(), ImportBindingId(0))])),
            import_writes: Default::default(),
        },
        linked_reads: vec![LinkedReadSpec::Binding(symbol)],
        runtime_dependencies: vec![provider.clone()],
    };
    let linked = Arc::new(LinkedProgram {
        universe: registered_projects(),
        modules: telos_modules::authority::ModuleAuthorityMap::Source(BTreeMap::from([
            (provider.clone(), provider_linked),
            (consumer.clone(), consumer_linked),
        ])),
        graphs: Default::default(),
        entry: consumer.clone(),
        initialization_order: vec![provider.clone(), consumer.clone()],
    });
    (SemanticWorkspaceInput::new(linked, sources, generation), ModuleIdPair { provider, consumer })
}

struct ModuleIdPair {
    provider: telos_modules::identity::ModuleId,
    consumer: telos_modules::identity::ModuleId,
}

#[test]
fn imported_static_body_alias_retains_canonical_const_identity() {
    let (input, modules) = imported_const_input("const base: Int = 2\nexport base\n", 1);
    let mut session = SemanticWorkspaceSession::new();
    let snapshot = session.update(input).expect("semantic test update should succeed").snapshot;
    let read = snapshot
        .static_definition(&DeclarationId::new(modules.consumer.clone(), "ReadImported".into()))
        .and_then(|definition| definition.checked_body.as_ref())
        .expect("checked imported static body");
    let target = SymbolId {
        module: modules.provider,
        name: "base".into(),
    };

    assert_eq!(read.static_constant_reads.as_ref(), std::slice::from_ref(&target));
    let consumer_bindings = snapshot.module_static_bindings.get(&modules.consumer).expect("consumer binding handoff");
    assert_eq!(
        consumer_bindings
            .visible_bindings()
            .find(|(name, _)| *name == "imported")
            .map(|(_, fact)| &fact.symbol),
        Some(&target),
        "local alias keeps the linked provider identity"
    );
}

fn imported_const_expr_input(provider_source: &str, consumer_source: &str, generation: u64) -> (SemanticWorkspaceInput, ModuleIdPair) {
    let project = ResolvedProjectId::from_raw(1);
    let module_id =
        |name: &str| telos_modules::identity::ModuleId::resolved(project, ModulePath::from_components(vec![ModuleComponent::from_identifier(name).unwrap()]));
    let provider = module_id("provider");
    let consumer = module_id("consumer");
    let provider_source: Arc<str> = Arc::from(provider_source);
    let consumer_source: Arc<str> = Arc::from(consumer_source);
    let provider_program = Arc::new(telos_ast::parse(&provider_source, 0).program);
    let consumer_program = Arc::new(telos_ast::parse(&consumer_source, 0).program);
    let sources = BTreeMap::from([
        (
            provider.clone(),
            Arc::new(ParsedModuleUnit::new(
                provider.clone(),
                ModuleKind::Module,
                None,
                provider_source,
                provider_program,
            )),
        ),
        (
            consumer.clone(),
            Arc::new(ParsedModuleUnit::new(
                consumer.clone(),
                ModuleKind::Module,
                None,
                consumer_source,
                consumer_program,
            )),
        ),
    ]);
    let symbol = SymbolId {
        module: provider.clone(),
        name: "base".into(),
    };
    let export = crate::route_fixture::binding_getter(
        "base",
        symbol.clone(),
        telos_modules::interface::ModuleBindingSemantics::Declaration,
        Default::default(),
    );
    let provider_linked = LinkedModule {
        interface: LinkedModuleInterface {
            module: provider.clone(),
            kind: ModuleKind::Module,
            routes: crate::route_fixture::getter_routes(telos_modules::authority::ModuleAuthorityMap::Source(BTreeMap::from([("base".into(), export)]))),
            metadata: ModuleMetadata::default(),
        },
        bindings: ModuleBindingLayout {
            local_globals: telos_modules::authority::ModuleAuthorityMap::Source(BTreeMap::from([("base".into(), GlobalBindingId(0))])),
            imports: telos_modules::authority::ModuleAuthorityMap::Source(BTreeMap::new()),
            import_writes: Default::default(),
        },
        linked_reads: Vec::new(),
        runtime_dependencies: Vec::new(),
    };
    let consumer_linked = LinkedModule {
        interface: LinkedModuleInterface {
            module: consumer.clone(),
            kind: ModuleKind::Module,
            routes: crate::route_fixture::getter_routes(telos_modules::authority::ModuleAuthorityMap::Source(BTreeMap::new())),
            metadata: ModuleMetadata::default(),
        },
        bindings: ModuleBindingLayout {
            local_globals: telos_modules::authority::ModuleAuthorityMap::Source(BTreeMap::new()),
            imports: telos_modules::authority::ModuleAuthorityMap::Source(BTreeMap::from([("imported".into(), ImportBindingId(0))])),
            import_writes: Default::default(),
        },
        linked_reads: vec![LinkedReadSpec::Binding(symbol)],
        runtime_dependencies: vec![provider.clone()],
    };
    let linked = Arc::new(LinkedProgram {
        universe: registered_projects(),
        modules: telos_modules::authority::ModuleAuthorityMap::Source(BTreeMap::from([
            (provider.clone(), provider_linked),
            (consumer.clone(), consumer_linked),
        ])),
        graphs: Default::default(),
        entry: consumer.clone(),
        initialization_order: vec![provider.clone(), consumer.clone()],
    });
    (SemanticWorkspaceInput::new(linked, sources, generation), ModuleIdPair { provider, consumer })
}

#[test]
fn provider_const_value_change_invalidates_importing_constant() {
    use telos_semantic::static_constant::StaticConstantId;
    use telos_semantic::static_value::StaticInt;
    let mut session = SemanticWorkspaceSession::new();
    let consumer_src = "from provider import base as imported\nconst ConsumerValue: Int = imported + 1\n";
    let (first_input, modules) = imported_const_expr_input("const base: Int = 10\nexport base\n", consumer_src, 1);
    let first = session.update(first_input).expect("first update should succeed").snapshot;
    let const_id = StaticConstantId::new(modules.consumer.clone(), "ConsumerValue");
    let first_prod = first.static_constant(&const_id).cloned().expect("first ConsumerValue");
    assert!(first_prod.is_successful());
    let val1 = first.static_values().get(first_prod.value().unwrap()).unwrap();
    assert_eq!(val1, &StaticValueData::Int(StaticInt::Small(11)));

    // Gen 2: Edit provider base -> 20. Same type, value changed:
    let (second_input, _) = imported_const_expr_input("const base: Int = 20\nexport base\n", consumer_src, 2);
    let second = session.update(second_input).expect("second update should succeed").snapshot;
    let second_prod = second.static_constant(&const_id).cloned().expect("second ConsumerValue");
    assert!(second_prod.is_successful());
    assert!(
        !Arc::ptr_eq(&first_prod, &second_prod),
        "ConsumerValue must be invalidated when provider base value changes"
    );
    let val2 = second.static_values().get(second_prod.value().unwrap()).unwrap();
    assert_eq!(val2, &StaticValueData::Int(StaticInt::Small(21)));

    // Gen 3: Change initializer in provider from 20 to 10 + 10 (same reduced value 20):
    let (third_input, _) = imported_const_expr_input("const base: Int = 10 + 10\nexport base\n", consumer_src, 3);
    let third = session.update(third_input).expect("third update should succeed").snapshot;
    let third_prod = third.static_constant(&const_id).cloned().expect("third ConsumerValue");
    assert!(third_prod.is_successful());
    let val3 = third.static_values().get(third_prod.value().unwrap()).unwrap();
    assert_eq!(val3, &StaticValueData::Int(StaticInt::Small(21)));
    assert_eq!(
        second_prod.value().unwrap(),
        third_prod.value().unwrap(),
        "same canonical value retains value identity"
    );
}

#[test]
fn provider_const_type_change_invalidates_importing_checked_body() {
    let mut session = SemanticWorkspaceSession::new();
    let (first_input, modules) = imported_const_input("const base: Int = 2\nexport base\n", 1);
    let first = session.update(first_input).expect("semantic test update should succeed").snapshot;
    let declaration = DeclarationId::new(modules.consumer.clone(), "ReadImported".into());
    let first_body = first
        .static_definition(&declaration)
        .and_then(|definition| definition.checked_body.clone())
        .expect("first checked body");

    let (second_input, _) = imported_const_input("const base: String = \"x\"\nexport base\n", 2);
    let second = session.update(second_input).expect("semantic test update should succeed").snapshot;
    let second_body = second
        .static_definition(&declaration)
        .and_then(|definition| definition.checked_body.clone())
        .expect("rechecked body");
    let symbol = SymbolId {
        module: modules.provider.clone(),
        name: "base".into(),
    };
    let first_binding = first
        .module_static_bindings
        .get(&modules.provider)
        .and_then(|bindings| bindings.get(&symbol))
        .expect("first provider binding");
    let second_binding = second
        .module_static_bindings
        .get(&modules.provider)
        .and_then(|bindings| bindings.get(&symbol))
        .expect("second provider binding");

    assert_ne!(first_binding.state.current, second_binding.state.current, "provider's checked type must change");
    assert_ne!(
        first_body.input_fingerprint, second_body.input_fingerprint,
        "provider binding facts are a checked-body input"
    );
    assert!(
        !Arc::ptr_eq(&first_body, &second_body),
        "changed provider type must replace the checked body product"
    );
}

#[test]
fn static_for_requires_its_checked_iteration_mode() {
    let fixture = registered_fixture()
        .module("main", "type Sum: Int { let mut sum = 0\n for x in (1, 2) { sum = sum + x }\n sum }\n")
        .analyze();
    let mut body = fixture
        .analysis
        .snapshot
        .static_definition(&fixture.decl("main", "Sum"))
        .and_then(|definition| definition.checked_body.as_ref())
        .expect("checked static for body")
        .as_ref()
        .clone();
    let lane = Arc::make_mut(&mut body.static_iteration_lanes)
        .values_mut()
        .next()
        .expect("checked iteration lane");
    assert!(matches!(
        lane.mode,
        telos_semantic::checker::static_iteration::StaticIterationMode::OrderedProductValues { .. }
    ));
    lane.mode = telos_semantic::checker::static_iteration::StaticIterationMode::UnorderedProductFields;

    let mut values = StaticValueStore::new();
    let outcome = StaticEvaluator::new(&body, &mut values, &mut QueryBudget::default(), &CancellationToken::new(), &[])
        .with_semantic_tables(
            fixture.analysis.snapshot.store(),
            &fixture.analysis.snapshot.data_semantics,
            &fixture.analysis.snapshot.enum_semantics,
        )
        .evaluate();
    assert!(
        matches!(
            outcome,
            StaticEvalOutcome::Invalid(telos_semantic::static_eval::StaticEvalError::UnsupportedExpression)
        ),
        "evaluator must reject a value incompatible with the checked lane mode: {outcome:?}"
    );
}

#[test]
fn static_for_visits_fixed_record_fields_without_enumerating_an_open_tail() {
    let fixture = registered_fixture()
        .module(
            "main",
            "type Open = { first: Int, second: Bool, ... }\n\
             type FixedCount: Int { let mut count = 0\n for _ in Open { count = count + 1 }\n count }\n",
        )
        .analyze();
    let checked = fixture
        .analysis
        .snapshot
        .static_definition(&fixture.decl("main", "FixedCount"))
        .and_then(|definition| definition.checked_body.as_ref())
        .expect("checked static for body");
    assert!(
        checked.diagnostics.is_empty(),
        "static fixed-field iteration should check: {:?}",
        checked.diagnostics
    );
    assert!(
        checked.static_iteration_lanes.values().any(|lane| matches!(
            lane.mode,
            telos_semantic::checker::static_iteration::StaticIterationMode::UnorderedProductFields
        )),
        "checked static iteration must retain unordered fixed-field authority: {:?}",
        checked.static_iteration_lanes
    );
    let mut values = StaticValueStore::new();
    let outcome = StaticEvaluator::new(checked, &mut values, &mut QueryBudget::default(), &CancellationToken::new(), &[])
        .with_semantic_tables(
            fixture.analysis.snapshot.store(),
            &fixture.analysis.snapshot.data_semantics,
            &fixture.analysis.snapshot.enum_semantics,
        )
        .evaluate();
    let StaticEvalOutcome::Reduced(value) = outcome else {
        panic!("fixed fields must remain iterable despite the anonymous tail: {outcome:?}");
    };
    assert_eq!(
        values.get(value).unwrap(),
        &StaticValueData::Int(telos_semantic::static_value::StaticInt::Small(2))
    );
}

#[test]
fn static_evaluator_executes_match_for_and_proof_predicates() {
    let source = r#"
const data Option<T> { Some(_ value: T) -> Option<T> None -> Option<T> }

trait MarkerTrait {}
impl MarkerTrait for Int {}

type MatchBasic: Int {
    let opt: Option<Int> = Option::Some(42)
    match opt {
        Option::Some(x) => x
        Option::None => 0
    }
}

type MatchTuple: Int {
    let pair = (3, 7)
    match pair {
        (a, b) => a + b
    }
}

type MatchUntakenBranch: Int {
    let opt: Option<Int> = Option::Some(10)
    match opt {
        Option::Some(x) => x
        Option::None => 0
    }
}

type ForSum: Int {
    let mut sum = 0
    for x in (1, 2, 3, 4) {
        sum = sum + x
    }
    sum
}

type ForIndex: Int {
    let mut count = 0
    for x at i in (10, 20, 30) {
        count = count + i
    }
    count
}

type ForBreak: Int {
    let mut sum = 0
    for flag in (false, false, true, false) {
        if flag {
            break
        }
        sum = sum + 1
    }
    sum
}

type ForContinue: Int {
    let mut sum = 0
    for flag in (false, true, false, false) {
        if flag {
            continue
        }
        sum = sum + 1
    }
    sum
}

type ForReturn: Int {
    for flag in (false, true, false) {
        if flag {
            return 99
        }
    }
    0
}

type ForEmpty: Int {
    let mut sum = 0
    for x in () {
        sum = sum + 1
    }
    sum
}

type EquivTrue: Bool = Equivalent<Int, Int>
type EquivFalse: Bool = Equivalent<Int, String>
type SubtypeTrue: Bool = Subtype<Int, Int>
type SubtypeFalse: Bool = Subtype<String, Int>
type ConformsMarkerTrue: Bool = Conforms<Int, MarkerTrait>
type ConformsMarkerFalse: Bool = Conforms<String, MarkerTrait>
"#;

    let fixture = registered_fixture().module("main", source).analyze();

    let evaluate_int = |name: &str| -> i64 {
        let checked = fixture
            .analysis
            .snapshot
            .static_definition(&fixture.decl("main", name))
            .and_then(|definition| definition.checked_body.as_ref())
            .unwrap_or_else(|| panic!("missing checked static definition {name}"));
        assert!(checked.diagnostics.is_empty(), "diagnostics in {name}: {:?}", checked.diagnostics);
        let mut values = StaticValueStore::new();
        let mut budget = QueryBudget::default();
        let cancellation = CancellationToken::new();
        let outcome = StaticEvaluator::new(checked, &mut values, &mut budget, &cancellation, &[])
            .with_type_store(fixture.analysis.snapshot.store())
            .with_semantic_tables(
                fixture.analysis.snapshot.store(),
                &fixture.analysis.snapshot.data_semantics,
                &fixture.analysis.snapshot.enum_semantics,
            )
            .with_hierarchy(fixture.analysis.snapshot.hierarchy().as_ref())
            .with_static_definitions(fixture.analysis.snapshot.static_definitions())
            .evaluate();
        match outcome {
            StaticEvalOutcome::Reduced(v) => match values.get(v).unwrap() {
                StaticValueData::Int(telos_semantic::static_value::StaticInt::Small(n)) => *n,
                other => panic!("expected Small int for {name}, got {other:?}"),
            },
            other => panic!("expected Reduced for {name}, got {other:?}"),
        }
    };

    let evaluate_bool = |name: &str| -> bool {
        let checked = fixture
            .analysis
            .snapshot
            .static_definition(&fixture.decl("main", name))
            .and_then(|definition| definition.checked_body.as_ref())
            .unwrap_or_else(|| panic!("missing checked static definition {name}"));
        assert!(checked.diagnostics.is_empty(), "diagnostics in {name}: {:?}", checked.diagnostics);
        let mut values = StaticValueStore::new();
        let mut budget = QueryBudget::default();
        let cancellation = CancellationToken::new();
        let outcome = StaticEvaluator::new(checked, &mut values, &mut budget, &cancellation, &[])
            .with_type_store(fixture.analysis.snapshot.store())
            .with_semantic_tables(
                fixture.analysis.snapshot.store(),
                &fixture.analysis.snapshot.data_semantics,
                &fixture.analysis.snapshot.enum_semantics,
            )
            .with_hierarchy(fixture.analysis.snapshot.hierarchy().as_ref())
            .with_conformance(
                &fixture.analysis.snapshot.conformance_index,
                &fixture.analysis.snapshot.conformance_witness_plans,
                &fixture.analysis.snapshot.trait_surfaces,
                &fixture.analysis.snapshot.declarations,
            )
            .with_derived_rules(&fixture.analysis.snapshot.derived_conformance_rules)
            .with_static_definitions(fixture.analysis.snapshot.static_definitions())
            .evaluate();
        match outcome {
            StaticEvalOutcome::Reduced(v) => match values.get(v).unwrap() {
                StaticValueData::Bool(b) => *b,
                other => panic!("expected Bool for {name}, got {other:?}"),
            },
            other => panic!("expected Reduced for {name}, got {other:?}"),
        }
    };

    // Match tests
    assert_eq!(evaluate_int("MatchBasic"), 42);
    assert_eq!(evaluate_int("MatchTuple"), 10);
    assert_eq!(evaluate_int("MatchUntakenBranch"), 10);

    // For loop tests
    assert_eq!(evaluate_int("ForSum"), 10);
    assert_eq!(evaluate_int("ForIndex"), 3);
    assert_eq!(evaluate_int("ForBreak"), 2);
    assert_eq!(evaluate_int("ForContinue"), 3);
    assert_eq!(evaluate_int("ForReturn"), 99);
    assert_eq!(evaluate_int("ForEmpty"), 0);

    // Proof predicate tests
    assert!(evaluate_bool("EquivTrue"));
    // Closed distinct nominal forms are refuted, not merely unresolved.
    // Static Evaluation §7 distinguishes this from an open symbolic goal.
    assert!(!evaluate_bool("EquivFalse"));
    assert!(evaluate_bool("SubtypeTrue"));
    assert!(!evaluate_bool("SubtypeFalse"));
    assert!(evaluate_bool("ConformsMarkerTrue"));
    assert!(!evaluate_bool("ConformsMarkerFalse"));
}

#[test]
fn static_for_visits_only_projected_data_values_and_types() {
    let fixture = registered_fixture()
        .module(
            "main",
            r#"
const data Secret(_ first: Int, last: Int, _hidden: Int)
const data SecretRecord { _hidden: Int, visible: Int }
type VisibleSum: Int {
    let mut total = 0
    for x in Secret(2, last: 3, hidden: 1000) { total = total + x }
    total
}
type VisibleCount: Int {
    let mut count = 0
    for _ in Secret { count = count + 1 }
    count
}
type RecordSum: Int {
    let mut total = 0
    let record = SecretRecord { hidden: 1000, visible: 7 }
    for x in record { total = total + x }
    total
}
"#,
        )
        .analyze();
    for (name, expected) in [("VisibleSum", 5), ("VisibleCount", 2), ("RecordSum", 7)] {
        let checked = fixture
            .analysis
            .snapshot
            .static_definition(&fixture.decl("main", name))
            .and_then(|definition| definition.checked_body.as_ref())
            .expect("checked body");
        assert!(checked.diagnostics.is_empty(), "{name}: {:?}", checked.diagnostics);
        let mut values = StaticValueStore::new();
        let outcome = StaticEvaluator::new(checked, &mut values, &mut QueryBudget::default(), &CancellationToken::new(), &[])
            .with_semantic_tables(
                fixture.analysis.snapshot.store(),
                &fixture.analysis.snapshot.data_semantics,
                &fixture.analysis.snapshot.enum_semantics,
            )
            .evaluate();
        let StaticEvalOutcome::Reduced(value) = outcome else {
            panic!("{name}: {outcome:?}");
        };
        assert_eq!(
            values.get(value).unwrap(),
            &StaticValueData::Int(telos_semantic::static_value::StaticInt::Small(expected))
        );
    }
}

#[test]
fn static_kinded_join_requires_every_normal_branch_to_produce_a_term() {
    let fixture = registered_fixture()
        .module(
            "main",
            r#"
type Good<B: Bool>: Type { if B { Int } else { String } }
type Mixed<B: Bool>: Type { if B { Int } else { 7 } }
type Missing<B: Bool>: Type { if B { Int } }
type BadReturn<B: Bool>: Type { return if B { Int } else { 7 } }
type Abrupt<B: Bool>: Type { if B { return Int } else { String } }
"#,
        )
        .analyze();
    for name in ["Good", "Mixed", "Missing", "BadReturn", "Abrupt"] {
        let body = fixture
            .analysis
            .snapshot
            .static_definition(&fixture.decl("main", name))
            .and_then(|definition| definition.checked_body.as_ref())
            .expect("checked body");
        let mismatch = body.diagnostics.iter().any(|d| d.code == telos_semantic::DiagnosticCode::TypeMismatch);
        assert_eq!(mismatch, matches!(name, "Mixed" | "Missing" | "BadReturn"), "{name}: {:?}", body.diagnostics);
    }
}

#[test]
fn static_kinded_match_join_requires_every_normal_arm_to_produce_a_term() {
    let fixture = registered_fixture()
        .module(
            "main",
            r#"
const data Flag {
    On
    Off
}
type GoodMatch<F: Flag>: Type {
    match F {
        Flag::On => Int
        Flag::Off => String
    }
}
type MixedMatch<F: Flag>: Type {
    match F {
        Flag::On => Int
        Flag::Off => 7
    }
}
type NonExhaustiveMatch<F: Flag>: Type {
    match F {
        Flag::On => Int
    }
}
type AbruptMatch<F: Flag>: Type {
    match F {
        Flag::On => { return Int }
        Flag::Off => String
    }
}
"#,
        )
        .analyze();
    for name in ["GoodMatch", "MixedMatch", "NonExhaustiveMatch", "AbruptMatch"] {
        let body = fixture
            .analysis
            .snapshot
            .static_definition(&fixture.decl("main", name))
            .and_then(|definition| definition.checked_body.as_ref())
            .expect("checked body");
        let mismatch = body.diagnostics.iter().any(|d| d.code == telos_semantic::DiagnosticCode::TypeMismatch);
        let non_exhaustive = body.diagnostics.iter().any(|d| d.code == telos_semantic::DiagnosticCode::MatchNonExhaustive);
        assert_eq!(mismatch, matches!(name, "MixedMatch" | "NonExhaustiveMatch"), "{name}: {:?}", body.diagnostics);
        assert_eq!(non_exhaustive, name == "NonExhaustiveMatch", "{name}: {:?}", body.diagnostics);
    }
}

#[test]
fn static_value_domain_annotations_and_computed_applications_behave_canonically() {
    let fixture = registered_fixture()
        .module(
            "main",
            r#"
type Twice<N: Int>: Int { N + N }
type Forward<N: Int>: Int { Twice<N + 1> }

type Select<B: Bool>: Type {
    if B { Int } else { String }
}

type Descriptor<B: Bool>: Type {
    Select<B>
}

type ForValue<V: Int | String>: Type {
    if V is Int { Int } else { String }
}

type WithValueLaneInKinded<B: Bool>: Type {
    let d = Int
    if B {
        if d is Type { Int } else { String }
    } else {
        String
    }
}

const FLAG: Bool = true
const number: Select<true> = 42
const text: Select<false> = "hello"
const fromFlag: Select<FLAG> = 99
const memInt: ForValue<7> = 11
const memStr: ForValue<"x"> = "ok"
const fwd = Forward<5>
const descTrue = Descriptor<true>
const laneInt: WithValueLaneInKinded<true> = 7
const laneStr: WithValueLaneInKinded<false> = "s"
"#,
        )
        .analyze();

    let errors: Vec<_> = fixture
        .analysis
        .snapshot
        .diagnostics()
        .values()
        .flat_map(|ds| ds.iter())
        .filter(|d| d.severity == telos_semantic::DiagnosticSeverity::Error)
        .collect();
    assert!(errors.is_empty(), "expected clean analysis, got: {errors:?}");

    let main_module = fixture.module("main");
    for name in ["number", "text", "fromFlag", "memInt", "memStr", "fwd", "descTrue", "laneInt", "laneStr"] {
        let id = telos_semantic::static_constant::StaticConstantId::new(main_module.clone(), name);
        let product = fixture
            .analysis
            .snapshot
            .static_constant(&id)
            .unwrap_or_else(|| panic!("missing static constant {name}"));
        assert!(
            matches!(product.outcome, telos_semantic::static_eval::StaticEvalOutcome::Reduced(_)),
            "expected {name} to reduce, got {:?}",
            product.outcome
        );
    }
}

#[test]
fn static_value_domain_annotations_reject_mismatched_values_and_types() {
    let fixture = registered_fixture()
        .module(
            "main",
            r#"
type Select<B: Bool>: Type {
    if B { Int } else { String }
}

const wrongVal: Select<true> = "not an int"
const badArg: Select<42> = 1
const badUnbound: Select<missing_const> = 1
"#,
        )
        .analyze();

    let errors: Vec<_> = fixture
        .analysis
        .snapshot
        .diagnostics()
        .values()
        .flat_map(|ds| ds.iter())
        .filter(|d| d.severity == telos_semantic::DiagnosticSeverity::Error)
        .collect();
    assert!(
        errors.iter().any(|d| d.code == telos_semantic::DiagnosticCode::BindingInitializerMismatch),
        "expected BindingInitializerMismatch for wrongVal, got: {errors:?}"
    );
    assert!(
        errors.iter().any(|d| d.code == telos_semantic::DiagnosticCode::ApplicationArgumentKindMismatch),
        "expected ApplicationArgumentKindMismatch for badArg/badUnbound, got: {errors:?}"
    );
}

#[test]
fn static_higher_kinded_joins_and_unreachable_braceless_branches_lower_cleanly() {
    let fixture = registered_fixture()
        .module(
            "main",
            r#"
class Box<T> {
    _value: T
}
class Wrap<T> {
    _value: T
}

const data Flag {
    On
    Off
}

type PickCtor<B: Bool>: Type -> Type {
    if B { Box } else { Wrap }
}

type PickCtorMatch<F: Flag>: Type -> Type {
    match F {
        Flag::On => Box
        Flag::Off => Wrap
    }
}

type BracelessDead<B: Bool>: Int {
    if true {
        7
    } else if B {
        1
    } else {
        2
    }
}
"#,
        )
        .analyze();

    let mut values = fixture.analysis.snapshot.static_values().as_ref().clone();
    for name in ["PickCtor", "PickCtorMatch", "BracelessDead"] {
        let def = fixture
            .analysis
            .snapshot
            .static_definition(&fixture.decl("main", name))
            .unwrap_or_else(|| panic!("missing static definition {name}"));
        let body = def.checked_body.as_ref().expect("checked body");
        let errors: Vec<_> = body
            .diagnostics
            .iter()
            .filter(|d| d.severity == telos_semantic::DiagnosticSeverity::Error)
            .collect();
        assert!(errors.is_empty(), "{name} diagnostics: {errors:?}");
        telos_semantic::static_definition::CanonicalStaticProgram::from_checked_body(body, &mut values, fixture.analysis.snapshot.store())
            .unwrap_or_else(|err| panic!("{name} should lower to a canonical program: {err}"));
    }
}

#[test]
fn static_value_domain_annotation_invalidates_when_provider_const_changes() {
    let mut session = SemanticWorkspaceSession::new();
    let consumer_src =
        "from provider import base as imported\ntype Select<B: Bool>: Type {\n    if B { Int } else { String }\n}\nconst x: Select<imported> = 42\n";
    let (first_input, _) = imported_const_expr_input("const base: Bool = true\nexport base\n", consumer_src, 1);
    let initial = session.update(first_input).expect("initial update").snapshot;
    let initial_errors: Vec<_> = initial
        .diagnostics()
        .values()
        .flat_map(|ds| ds.iter())
        .filter(|d| d.severity == telos_semantic::DiagnosticSeverity::Error)
        .collect();
    assert!(initial_errors.is_empty(), "initial errors: {initial_errors:?}");

    let (second_input, _) = imported_const_expr_input("const base: Bool = false\nexport base\n", consumer_src, 2);
    let updated = session.update(second_input).expect("second update").snapshot;
    let updated_errors: Vec<_> = updated
        .diagnostics()
        .values()
        .flat_map(|ds| ds.iter())
        .filter(|d| d.severity == telos_semantic::DiagnosticSeverity::Error)
        .collect();
    assert!(
        updated_errors
            .iter()
            .any(|d| d.code == telos_semantic::DiagnosticCode::BindingInitializerMismatch),
        "changing base to false must invalidate consumer annotation and produce BindingInitializerMismatch, got: {updated_errors:?}"
    );
}

#[test]
fn static_native_proper_type_relations_reduce_to_boolean_values() {
    let fixture = registered_fixture()
        .module(
            "main",
            r#"
from universe.type import Type, Any, Never

base class Animal {}
class Dog is Animal {}
class Cat is Animal {}

const dogSub: Bool = Dog.isSubtype(of: Animal)
const animalSub: Bool = Animal.isSubtype(of: Dog)
const unrelated: Bool = Dog.isSubtype(of: Cat)
const bottom: Bool = Never.isSubtype(of: Dog)
const top: Bool = Dog.isSubtype(of: Any)
const same: Bool = List<Int>.isEquivalent(to: List<Int>)
const different: Bool = List<Int>.isEquivalent(to: List<String>)

type IsSub<A: Type, B: Type>: Bool { A.isSubtype(of: B) }
type IsEq<A: Type, B: Type>: Bool { A.isEquivalent(to: B) }
const forwarded: Bool = IsSub<Dog, Animal>
const unionEqual: Bool = IsEq<Dog | Cat, Cat | Dog>
const unionAbsorbed: Bool = IsEq<Dog | Animal, Animal>
"#,
        )
        .analyze();
    let snapshot = &fixture.analysis.snapshot;
    let errors = snapshot
        .all_diagnostics()
        .filter(|d| d.severity == telos_semantic::DiagnosticSeverity::Error)
        .collect::<Vec<_>>();
    assert!(errors.is_empty(), "unexpected diagnostics: {errors:#?}");
    use telos_semantic::const_native::{ConstNativeOperation, ConstNativeRegistry};
    for (name, operation) in [("IsSub", ConstNativeOperation::TypeSubtype), ("IsEq", ConstNativeOperation::TypeEquivalent)] {
        let product = snapshot.static_definition(&fixture.decl("main", name)).expect("checked static definition");
        let body = product.checked_body.as_ref().expect("checked body");
        let mut values = (**snapshot.static_values()).clone();
        let program = telos_semantic::static_definition::CanonicalStaticProgram::from_checked_body(body, &mut values, snapshot.store())
            .unwrap_or_else(|error| panic!("{name} must lower to a portable relation: {error}"));
        let dog = snapshot.declarations.form(&fixture.decl("main", "Dog")).unwrap();
        let animal = snapshot.declarations.form(&fixture.decl("main", "Animal")).unwrap();
        let cat = snapshot.declarations.form(&fixture.decl("main", "Cat")).unwrap();
        let cases = match operation {
            ConstNativeOperation::TypeSubtype => [(dog, animal, true), (animal, dog, false), (dog, cat, false)],
            ConstNativeOperation::TypeEquivalent => [(dog, dog, true), (animal, dog, false), (dog, cat, false)],
            _ => unreachable!(),
        };
        for (left, right, expected) in cases {
            use telos_semantic::static_eval::StaticArgument;
            let mut types = Arc::clone(&snapshot.store);
            let mut budget = QueryBudget::default();
            let cancellation = CancellationToken::new();
            let mut evaluator = StaticEvaluator::for_canonical_definition(
                &product.definition,
                &program,
                &mut values,
                &mut budget,
                &cancellation,
                &[StaticArgument::Kinded(left), StaticArgument::Kinded(right)],
            )
            .with_semantic_tables_mut(Arc::make_mut(&mut types), &snapshot.data_semantics, &snapshot.enum_semantics)
            .with_hierarchy(snapshot.hierarchy().as_ref());
            let result = evaluator.evaluate();
            assert!(evaluator.static_metrics().const_native_fuel > 0, "{name} must charge native cost");
            let StaticEvalOutcome::Reduced(value) = result else {
                panic!("{name} canonical execution failed: {result:?}");
            };
            assert_eq!(values.get(value).unwrap(), &StaticValueData::Bool(expected));
        }
        assert!(
            body.expressions.values().any(|expression| expression
                .callable
                .as_ref()
                .is_some_and(|callable| ConstNativeRegistry::canonical().operation(callable) == Some(operation))),
            "{name} must select the exact canonical native operation",
        );
    }
    for (name, expected) in [
        ("dogSub", true),
        ("animalSub", false),
        ("unrelated", false),
        ("bottom", true),
        ("top", true),
        ("same", true),
        ("different", false),
        ("forwarded", true),
        ("unionEqual", true),
        ("unionAbsorbed", true),
    ] {
        let id = telos_semantic::static_constant::StaticConstantId::new(fixture.module("main").clone(), name);
        let product = snapshot.static_constant(&id).expect("static constant product");
        let value = product.value().unwrap_or_else(|| panic!("{name} failed to reduce: {:?}", product.outcome));
        assert_eq!(snapshot.static_values().get(value).unwrap(), &StaticValueData::Bool(expected), "{name}");
    }
}

#[test]
fn static_native_general_type_form_equality_and_hash_are_semantic() {
    let fixture = registered_fixture()
        .module(
            "main",
            r#"
from universe.type import Type

base class Animal {}
class Dog is Animal {}

type Absorbed = Dog | Animal
type NestedLeft = List<Dog | Animal>
type NestedRight = List<Animal>

const reflexive: Bool = Dog == Dog
const distinct: Bool = Dog == Animal
const absorbed: Bool = Absorbed == Animal
const absorbedHash: Bool = Absorbed.hash == Animal.hash
const nested: Bool = NestedLeft == NestedRight
const nestedHash: Bool = NestedLeft.hash == NestedRight.hash
const constructorReflexive: Bool = List == List
const constructorDistinct: Bool = List == Option
const constructorHash: Bool = List.hash == List.hash
"#,
        )
        .analyze();
    let snapshot = &fixture.analysis.snapshot;
    let errors = snapshot
        .all_diagnostics()
        .filter(|d| d.severity == telos_semantic::DiagnosticSeverity::Error)
        .collect::<Vec<_>>();
    assert!(errors.is_empty(), "unexpected diagnostics: {errors:#?}");

    for (name, expected) in [
        ("reflexive", true),
        ("distinct", false),
        ("absorbed", true),
        ("absorbedHash", true),
        ("nested", true),
        ("nestedHash", true),
        ("constructorReflexive", true),
        ("constructorDistinct", false),
        ("constructorHash", true),
    ] {
        let id = telos_semantic::static_constant::StaticConstantId::new(fixture.module("main").clone(), name);
        let product = snapshot.static_constant(&id).expect("static constant product");
        let value = product.value().unwrap_or_else(|| panic!("{name} failed to reduce: {:?}", product.outcome));
        assert_eq!(snapshot.static_values().get(value).unwrap(), &StaticValueData::Bool(expected), "{name}");
    }

    use telos_semantic::const_native::{ConstNativeOperation, ConstNativeRegistry};
    use telos_semantic::identity::{CallableId, DispatchSide};
    let builtins = telos_semantic::typing_builtins::TypingBuiltins::shared().expect("typing builtins");
    for (selector, operation) in [("==(_)", ConstNativeOperation::TypeFormEqual), ("hash", ConstNativeOperation::TypeFormHash)] {
        let callable = CallableId::method(
            builtins.type_form.clone(),
            telos_common::selector::Selector::try_decode_exact(selector).unwrap(),
            DispatchSide::Instance,
        );
        assert_eq!(ConstNativeRegistry::canonical().operation(&callable), Some(operation));
    }
}

#[test]
fn type_form_identity_static_definitions_lower_and_execute_portably() {
    use telos_semantic::static_definition::{OperationalNode, StaticBinaryOp, StaticUnaryOp};

    let fixture = registered_fixture()
        .module(
            "main",
            r#"
from universe.type import Type

base class Animal {}
class Dog is Animal {}

type FormEqual<A: Type, B: Type>: Bool { A == B }
type FormHash<A: Type>: Int { A.hash }
"#,
        )
        .analyze();
    let snapshot = &fixture.analysis.snapshot;
    let errors = snapshot
        .all_diagnostics()
        .filter(|diagnostic| diagnostic.severity == telos_semantic::DiagnosticSeverity::Error)
        .collect::<Vec<_>>();
    assert!(errors.is_empty(), "unexpected diagnostics: {errors:#?}");

    let dog = snapshot.declarations.form(&fixture.decl("main", "Dog")).unwrap();
    let animal = snapshot.declarations.form(&fixture.decl("main", "Animal")).unwrap();

    let equal_product = snapshot.static_definition(&fixture.decl("main", "FormEqual")).expect("FormEqual definition");
    let equal_body = equal_product.checked_body.as_ref().expect("FormEqual checked body");
    let mut equal_values = (**snapshot.static_values()).clone();
    let equal_program = telos_semantic::static_definition::CanonicalStaticProgram::from_checked_body(equal_body, &mut equal_values, snapshot.store())
        .expect("FormEqual portable program");
    assert!(
        matches!(
            &equal_program.root,
            OperationalNode::Block {
                result: Some(result),
                ..
            } if matches!(
                result.as_ref(),
                OperationalNode::Binary {
                    op: StaticBinaryOp::TypeFormEqual,
                    ..
                }
            )
        ),
        "FormEqual must lower to the dedicated portable TypeForm equality operation: {:#?}",
        equal_program.root
    );

    for (left, right, expected) in [(dog, dog, true), (dog, animal, false)] {
        use telos_semantic::static_eval::StaticArgument;
        let mut types = Arc::clone(&snapshot.store);
        let mut budget = QueryBudget::default();
        let cancellation = CancellationToken::new();
        let mut evaluator = StaticEvaluator::for_canonical_definition(
            &equal_product.definition,
            &equal_program,
            &mut equal_values,
            &mut budget,
            &cancellation,
            &[StaticArgument::Kinded(left), StaticArgument::Kinded(right)],
        )
        .with_semantic_tables_mut(Arc::make_mut(&mut types), &snapshot.data_semantics, &snapshot.enum_semantics)
        .with_hierarchy(snapshot.hierarchy().as_ref());
        let result = evaluator.evaluate();
        let native_fuel = evaluator.static_metrics().const_native_fuel;
        let StaticEvalOutcome::Reduced(value) = result else {
            panic!("FormEqual portable execution failed: {result:?}");
        };
        drop(evaluator);
        assert_eq!(equal_values.get(value).unwrap(), &StaticValueData::Bool(expected));
        assert!(native_fuel > 0);
    }

    let hash_product = snapshot.static_definition(&fixture.decl("main", "FormHash")).expect("FormHash definition");
    let hash_body = hash_product.checked_body.as_ref().expect("FormHash checked body");
    let mut hash_values = (**snapshot.static_values()).clone();
    let hash_program = telos_semantic::static_definition::CanonicalStaticProgram::from_checked_body(hash_body, &mut hash_values, snapshot.store())
        .expect("FormHash portable program");
    assert!(
        matches!(
            &hash_program.root,
            OperationalNode::Block {
                result: Some(result),
                ..
            } if matches!(
                result.as_ref(),
                OperationalNode::Unary {
                    op: StaticUnaryOp::TypeFormHash,
                    ..
                }
            )
        ),
        "FormHash must lower to the dedicated portable TypeForm hash operation: {:#?}",
        hash_program.root
    );

    let mut hashes = Vec::new();
    for argument in [dog, dog, animal] {
        use telos_semantic::static_eval::StaticArgument;
        let mut types = Arc::clone(&snapshot.store);
        let mut budget = QueryBudget::default();
        let cancellation = CancellationToken::new();
        let mut evaluator = StaticEvaluator::for_canonical_definition(
            &hash_product.definition,
            &hash_program,
            &mut hash_values,
            &mut budget,
            &cancellation,
            &[StaticArgument::Kinded(argument)],
        )
        .with_semantic_tables_mut(Arc::make_mut(&mut types), &snapshot.data_semantics, &snapshot.enum_semantics)
        .with_hierarchy(snapshot.hierarchy().as_ref());
        let result = evaluator.evaluate();
        let native_fuel = evaluator.static_metrics().const_native_fuel;
        let StaticEvalOutcome::Reduced(value) = result else {
            panic!("FormHash portable execution failed: {result:?}");
        };
        drop(evaluator);
        hashes.push(hash_values.get(value).unwrap().clone());
        assert!(native_fuel > 0);
    }
    assert_eq!(hashes[0], hashes[1], "equal type forms must hash identically");
}

#[test]
fn static_type_union_lowers_and_preserves_lub_semantics() {
    let fixture = registered_fixture()
        .module(
            "main",
            r#"
base class Animal {}
class Dog is Animal {}
base class Vehicle {}

type Join<A: Type, B: Type>: Type { A | B }
"#,
        )
        .analyze();
    let snapshot = &fixture.analysis.snapshot;
    let errors = snapshot
        .all_diagnostics()
        .filter(|diagnostic| diagnostic.severity == telos_semantic::DiagnosticSeverity::Error)
        .collect::<Vec<_>>();
    assert!(errors.is_empty(), "unexpected diagnostics: {errors:#?}");

    let product = snapshot.static_definition(&fixture.decl("main", "Join")).expect("Join definition");
    let body = product.checked_body.as_ref().expect("Join checked body");
    let mut values = (**snapshot.static_values()).clone();
    let program = telos_semantic::static_definition::CanonicalStaticProgram::from_checked_body(body, &mut values, snapshot.store())
        .expect("Join must lower to a portable union operation");
    assert!(
        matches!(
            &program.root,
            OperationalNode::Block {
                result: Some(result),
                ..
            } if matches!(
                result.as_ref(),
                OperationalNode::DenoteTypeValue {
                    expected_kind: telos_semantic::types::id::KindId::TYPE,
                    inner,
                } if matches!(
                    inner.as_ref(),
                    OperationalNode::Binary {
                        op: StaticBinaryOp::TypeUnion,
                        ..
                    }
                )
            )
        ),
        "Join must lower to the dedicated portable TypeUnion op: {:#?}",
        program.root
    );

    let dog = snapshot.declarations.form(&fixture.decl("main", "Dog")).unwrap();
    let animal = snapshot.declarations.form(&fixture.decl("main", "Animal")).unwrap();
    let vehicle = snapshot.declarations.form(&fixture.decl("main", "Vehicle")).unwrap();
    let any = snapshot.store.any();
    let never = snapshot.store.never();
    let mut types = Arc::clone(&snapshot.store);
    let nested = Arc::make_mut(&mut types).union(&[dog, vehicle]);

    let mut evaluate = |left: telos_semantic::types::id::TypeId, right: telos_semantic::types::id::TypeId| {
        use telos_semantic::static_eval::StaticArgument;
        let mut budget = QueryBudget::default();
        let cancellation = CancellationToken::new();
        let mut evaluator = StaticEvaluator::for_canonical_definition(
            &product.definition,
            &program,
            &mut values,
            &mut budget,
            &cancellation,
            &[StaticArgument::Kinded(left), StaticArgument::Kinded(right)],
        )
        .with_semantic_tables_mut(Arc::make_mut(&mut types), &snapshot.data_semantics, &snapshot.enum_semantics)
        .with_hierarchy(snapshot.hierarchy().as_ref());
        let result = evaluator.evaluate();
        let native_fuel = evaluator.static_metrics().const_native_fuel;
        drop(evaluator);
        assert!(native_fuel > 0, "union execution must be metered");
        match result {
            StaticEvalOutcome::ReducedKinded(ty) => ty,
            StaticEvalOutcome::Reduced(value) => match values.get(value).unwrap() {
                StaticValueData::Type(ty) => *ty,
                other => panic!("Join must return a type value, got {other:?}"),
            },
            other => panic!("Join portable execution failed: {other:?}"),
        }
    };

    assert_eq!(evaluate(dog, animal), animal, "subtype absorption");
    assert_eq!(evaluate(animal, dog), animal, "commutative subtype absorption");
    assert_eq!(evaluate(dog, never), dog, "Never is the union identity");
    assert_eq!(evaluate(dog, any), any, "Any is union-absorbing");

    let mixed = evaluate(nested, animal);
    assert!(
        matches!(types.get(mixed), telos_semantic::types::TypeData::Union(members)
            if members.len() == 2 && members.contains(&animal) && members.contains(&vehicle) && !members.contains(&dog)),
        "flattened semantic union must remove redundant Dog: {}",
        types.format_type(mixed)
    );
}

#[test]
fn static_type_intersection_lowers_and_preserves_glb_semantics() {
    let fixture = registered_fixture()
        .module(
            "main",
            r#"
base class Animal {}
class Dog is Animal {}
class Cat is Animal {}

type Meet<A: Type, B: Type>: Type { A & B }
"#,
        )
        .analyze();
    let snapshot = &fixture.analysis.snapshot;
    let errors = snapshot
        .all_diagnostics()
        .filter(|diagnostic| diagnostic.severity == telos_semantic::DiagnosticSeverity::Error)
        .collect::<Vec<_>>();
    assert!(errors.is_empty(), "unexpected diagnostics: {errors:#?}");

    let product = snapshot.static_definition(&fixture.decl("main", "Meet")).expect("Meet definition");
    let body = product.checked_body.as_ref().expect("Meet checked body");
    let mut values = (**snapshot.static_values()).clone();
    let program = telos_semantic::static_definition::CanonicalStaticProgram::from_checked_body(body, &mut values, snapshot.store())
        .expect("Meet must lower to a portable intersection operation");
    assert!(
        matches!(
            &program.root,
            OperationalNode::Block {
                result: Some(result),
                ..
            } if matches!(
                result.as_ref(),
                OperationalNode::DenoteTypeValue {
                    expected_kind: telos_semantic::types::id::KindId::TYPE,
                    inner,
                } if matches!(
                    inner.as_ref(),
                    OperationalNode::Binary {
                        op: StaticBinaryOp::TypeIntersection,
                        ..
                    }
                )
            )
        ),
        "Meet must lower to the dedicated portable TypeIntersection op: {:#?}",
        program.root
    );

    let dog = snapshot.declarations.form(&fixture.decl("main", "Dog")).unwrap();
    let animal = snapshot.declarations.form(&fixture.decl("main", "Animal")).unwrap();
    let cat = snapshot.declarations.form(&fixture.decl("main", "Cat")).unwrap();
    let any = snapshot.store.any();
    let never = snapshot.store.never();
    let mut types = Arc::clone(&snapshot.store);

    let mut evaluate = |left: telos_semantic::types::id::TypeId, right: telos_semantic::types::id::TypeId| {
        use telos_semantic::static_eval::StaticArgument;
        let mut budget = QueryBudget::default();
        let cancellation = CancellationToken::new();
        let mut evaluator = StaticEvaluator::for_canonical_definition(
            &product.definition,
            &program,
            &mut values,
            &mut budget,
            &cancellation,
            &[StaticArgument::Kinded(left), StaticArgument::Kinded(right)],
        )
        .with_semantic_tables_mut(Arc::make_mut(&mut types), &snapshot.data_semantics, &snapshot.enum_semantics)
        .with_hierarchy(snapshot.hierarchy().as_ref());
        let result = evaluator.evaluate();
        let native_fuel = evaluator.static_metrics().const_native_fuel;
        drop(evaluator);
        assert!(native_fuel > 0, "intersection execution must be metered");
        match result {
            StaticEvalOutcome::ReducedKinded(ty) => ty,
            StaticEvalOutcome::Reduced(value) => match values.get(value).unwrap() {
                StaticValueData::Type(ty) => *ty,
                other => panic!("Meet must return a type value, got {other:?}"),
            },
            other => panic!("Meet portable execution failed: {other:?}"),
        }
    };

    assert_eq!(evaluate(dog, animal), dog, "subtype absorption");
    assert_eq!(evaluate(animal, dog), dog, "commutative subtype absorption");
    assert_eq!(evaluate(dog, any), dog, "Any is the intersection identity");
    assert_eq!(evaluate(dog, never), never, "Never is intersection-absorbing");

    let siblings = evaluate(dog, cat);
    assert!(
        matches!(types.get(siblings), telos_semantic::types::TypeData::Intersection(members)
            if members.len() == 2 && members.contains(&dog) && members.contains(&cat)),
        "unproved sibling overlap must remain an explicit intersection: {}",
        types.format_type(siblings)
    );
}

#[test]
fn static_type_value_local_flows_back_to_kinded_result() {
    let fixture = registered_fixture()
        .module(
            "main",
            r#"
base class Animal {}
class Dog is Animal {}

type Select<A: Type, B: Type>: Type {
    let mut selected = A
    selected = B
    selected
}
"#,
        )
        .analyze();
    let snapshot = &fixture.analysis.snapshot;
    let errors = snapshot
        .all_diagnostics()
        .filter(|diagnostic| diagnostic.severity == telos_semantic::DiagnosticSeverity::Error)
        .collect::<Vec<_>>();
    assert!(errors.is_empty(), "unexpected diagnostics: {errors:#?}");

    let product = snapshot.static_definition(&fixture.decl("main", "Select")).expect("Select definition");
    let body = product.checked_body.as_ref().expect("Select checked body");
    let mut values = (**snapshot.static_values()).clone();
    let program = telos_semantic::static_definition::CanonicalStaticProgram::from_checked_body(body, &mut values, snapshot.store())
        .expect("Select must lower to a portable kinded result");
    assert!(
        matches!(
            &program.root,
            OperationalNode::Block {
                result: Some(result),
                ..
            } if matches!(
                result.as_ref(),
                OperationalNode::DenoteTypeValue {
                    expected_kind: telos_semantic::types::id::KindId::TYPE,
                    inner,
                } if matches!(inner.as_ref(), OperationalNode::ReadLocal(_))
            )
        ),
        "a Type-valued local must cross the explicit value-to-kinded adapter: {:#?}",
        program.root
    );

    let dog = snapshot.declarations.form(&fixture.decl("main", "Dog")).unwrap();
    let animal = snapshot.declarations.form(&fixture.decl("main", "Animal")).unwrap();
    let mut types = Arc::clone(&snapshot.store);
    let mut budget = QueryBudget::default();
    let cancellation = CancellationToken::new();
    let mut evaluator = StaticEvaluator::for_canonical_definition(
        &product.definition,
        &program,
        &mut values,
        &mut budget,
        &cancellation,
        &[
            telos_semantic::static_eval::StaticArgument::Kinded(dog),
            telos_semantic::static_eval::StaticArgument::Kinded(animal),
        ],
    )
    .with_semantic_tables_mut(Arc::make_mut(&mut types), &snapshot.data_semantics, &snapshot.enum_semantics)
    .with_hierarchy(snapshot.hierarchy().as_ref());

    assert_eq!(evaluator.evaluate(), StaticEvalOutcome::ReducedKinded(animal));
}

#[test]
fn user_defined_equality_is_not_intercepted_as_type_form_identity() {
    let fixture = registered_fixture()
        .module(
            "main",
            r#"
class Flag {
    ==(_ other: Any) -> Bool { self === other }
}
data Mask(_ bits: Int)

impl Mask {
    &(_ other: Mask) -> Mask { self }
    |(_ other: Mask) -> Mask { self }
}

class Probe {
    Self.equal(_ left: Flag, _ right: Any) -> Bool { left == right }
    Self.and(_ left: Mask, _ right: Mask) -> Mask { left & right }
    Self.or(_ left: Mask, _ right: Mask) -> Mask { left | right }
}

class Kernel {
    Self.formEqual(_ left: Type, _ right: Type) -> Bool { left == right }
    Self.formHash(_ value: Type) -> Int { value.hash }
}
"#,
        )
        .analyze();
    let snapshot = &fixture.analysis.snapshot;
    let errors = snapshot
        .all_diagnostics()
        .filter(|diagnostic| diagnostic.severity == telos_semantic::DiagnosticSeverity::Error)
        .collect::<Vec<_>>();
    assert!(errors.is_empty(), "unexpected diagnostics: {errors:#?}");

    let equal_calls = snapshot
        .executable_analyses()
        .filter(|(callable, _)| callable.owner.try_declaration().is_some_and(|owner| owner.name.as_ref() == "Probe"))
        .flat_map(|(_, analysis)| analysis.expressions.values())
        .filter_map(|expression| expression.callable.as_ref())
        .filter(|callable| callable.selector.to_string() == "==(_)")
        .collect::<Vec<_>>();
    assert!(!equal_calls.is_empty(), "expected checked user equality call");
    for callable in equal_calls {
        assert_ne!(
            telos_semantic::const_native::ConstNativeRegistry::canonical().operation(callable),
            Some(telos_semantic::const_native::ConstNativeOperation::TypeFormEqual),
            "user/trait equality must not be intercepted as TypeForm equality: {callable:#?}"
        );
    }

    let bitwise_calls = snapshot
        .executable_analyses()
        .filter(|(callable, _)| callable.owner.try_declaration().is_some_and(|owner| owner.name.as_ref() == "Probe"))
        .flat_map(|(_, analysis)| analysis.expressions.values())
        .filter_map(|expression| expression.callable.as_ref())
        .filter(|callable| matches!(callable.selector.to_string().as_str(), "&(_)" | "|(_)"))
        .collect::<Vec<_>>();
    assert_eq!(bitwise_calls.len(), 2, "expected checked user bitwise calls");
    for callable in bitwise_calls {
        let operation = telos_semantic::const_native::ConstNativeRegistry::canonical().operation(callable);
        assert!(
            !matches!(
                operation,
                Some(telos_semantic::const_native::ConstNativeOperation::TypeIntersection | telos_semantic::const_native::ConstNativeOperation::TypeUnion)
            ),
            "user bitwise dispatch must not be intercepted as TypeForm algebra: {callable:#?}"
        );
    }

    let kernel_operations = snapshot
        .executable_analyses()
        .filter(|(callable, _)| callable.owner.try_declaration().is_some_and(|owner| owner.name.as_ref() == "Kernel"))
        .flat_map(|(_, analysis)| analysis.expressions.values())
        .filter_map(|expression| expression.callable.as_ref())
        .filter_map(|callable| telos_semantic::const_native::ConstNativeRegistry::canonical().operation(callable))
        .collect::<Vec<_>>();
    assert!(
        kernel_operations.contains(&telos_semantic::const_native::ConstNativeOperation::TypeFormEqual),
        "first-class Type parameters must select canonical TypeForm equality"
    );
    assert!(
        kernel_operations.contains(&telos_semantic::const_native::ConstNativeOperation::TypeFormHash),
        "first-class Type parameters must select canonical TypeForm hashing"
    );
}

#[test]
fn canonical_baseline_publishes_proper_type_native_members() {
    let fixture = registered_fixture()
        .module(
            "main",
            r#"
base class Animal {}
class Dog is Animal {}
class Cat is Animal {}

const dogSub: Bool = Dog.isSubtype(of: Animal)
const animalSub: Bool = Animal.isSubtype(of: Dog)
const unrelated: Bool = Dog.isSubtype(of: Cat)
const same: Bool = List<Int>.isEquivalent(to: List<Int>)
const different: Bool = List<Int>.isEquivalent(to: List<String>)
"#,
        )
        .analyze();
    let snapshot = &fixture.analysis.snapshot;
    let builtins = telos_semantic::typing_builtins::TypingBuiltins::shared().expect("typing builtins");
    let target = telos_semantic::impls::InherentImplTarget::Declaration(builtins.type_form.clone());
    let members = snapshot.dispatch().get_conditional_members(&target).expect("TypeForm conditional members");
    for selector in ["isSubtype(of)", "isEquivalent(to)", "|(_)", "&(_)"] {
        assert!(
            members.members.iter().any(|member| member.callable.selector.to_string() == selector),
            "missing specialized TypeForm member: {selector}"
        );
    }
    let errors = snapshot
        .all_diagnostics()
        .filter(|d| d.severity == telos_semantic::DiagnosticSeverity::Error)
        .collect::<Vec<_>>();
    assert!(errors.is_empty(), "unexpected diagnostics: {errors:#?}");
    for (name, expected) in [
        ("dogSub", true),
        ("animalSub", false),
        ("unrelated", false),
        ("same", true),
        ("different", false),
    ] {
        let id = telos_semantic::static_constant::StaticConstantId::new(fixture.module("main").clone(), name);
        let product = snapshot.static_constant(&id).expect("static constant product");
        let value = product.value().unwrap_or_else(|| panic!("{name} failed to reduce: {:?}", product.outcome));
        assert_eq!(snapshot.static_values().get(value).unwrap(), &StaticValueData::Bool(expected), "{name}");
    }
}
