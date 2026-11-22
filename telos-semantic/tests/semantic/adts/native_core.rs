use super::support::*;
use telos_common::selector::Selector;
use telos_semantic::CoreDeclarationIds;
use telos_semantic::enum_semantics::VariantShape;
use telos_semantic::identity::{CallableId, DeclarationId, DispatchSide, ModuleId, VariantId};
use telos_semantic::types::evidence::EvidenceStatus;

static GENERATED_LIST_FORM: telos_native_meta::TypeExprSpec = telos_native_meta::TypeExprSpec::Universe(telos_native_meta::UniverseKey::List);
static GENERATED_PARAMETER_T: telos_native_meta::TypeExprSpec = telos_native_meta::TypeExprSpec::Parameter("T");
static GENERATED_LIST_ARGUMENTS: [telos_native_meta::TypeExprSpec; 1] = [GENERATED_PARAMETER_T];
static GENERATED_LIST_OF_T: telos_native_meta::TypeExprSpec = telos_native_meta::TypeExprSpec::Applied {
    origin: &GENERATED_LIST_FORM,
    arguments: &GENERATED_LIST_ARGUMENTS,
};
static GENERATED_EMPTY_TUPLE_PARAMS: telos_native_meta::ParameterTupleSpec = telos_native_meta::ParameterTupleSpec {
    positional: &[],
    labeled: &[],
    rest: None,
};
static GENERATED_EMPTY_TUPLE: telos_native_meta::TypeExprSpec = telos_native_meta::TypeExprSpec::Tuple(&GENERATED_EMPTY_TUPLE_PARAMS);

#[test]
fn bootstrapped_core_option_is_canonical_enum() {
    let option = CoreDeclarationIds::default().option;
    let case = analyze_adt(
        r#"
class Test {
    check_option(_ opt: Option<Int>) -> Int {
        match opt {
            Some(value) => value
            None => 0
        }
    }
}
"#,
    );

    let enum_info = case.analysis.snapshot.enum_semantics.enum_info(&option).expect("core Option must be an enum");

    assert_eq!(enum_info.variants.len(), 2);

    let some_sel = Selector::method("Some", vec![telos_common::selector::SelectorSlot::Positional]).unwrap();
    let some = VariantId::new(option.clone(), some_sel);
    let none_sel = Selector::getter("None").unwrap();
    let none = VariantId::new(option.clone(), none_sel);

    assert_eq!(
        case.analysis.snapshot.enum_semantics.variant_info(&some).unwrap().shape,
        VariantShape::Constructor,
    );

    assert_eq!(
        case.analysis.snapshot.enum_semantics.variant_info(&none).unwrap().shape,
        VariantShape::Singleton,
    );

    assert!(
        case.analysis
            .snapshot
            .enum_semantics
            .enum_info(&DeclarationId::new(ModuleId::universe_root(), "Some".into()))
            .is_none()
    );
}

#[test]
fn test_native_option_canonical_enum_semantics() {
    let source = r#"
native data Option<T> {
    Some(_ value: T)
    None
}

class Test {
    check_option(_ opt: Option<Int>) -> Int {
        match opt {
            Some(value) => value
            None => 0
        }
    }
}
"#;
    let case = analyze_adt(source);
    case.assert_no_diagnostics();

    let enum_info = case.enum_info("Option");
    assert_eq!(enum_info.variants.len(), 2);
    assert_eq!(enum_info.variant_families.len(), 2);

    let some_sel = Selector::method("Some", vec![telos_common::selector::SelectorSlot::Positional]).unwrap();
    let some_id = VariantId::new(DeclarationId::new(ModuleId::universe_root(), "Option".into()), some_sel.clone());
    let some_variant = case.analysis.snapshot.enum_semantics.variant_info(&some_id).expect("Some variant");
    assert_eq!(some_variant.shape, VariantShape::Constructor);
    assert_eq!(some_variant.fields.len(), 1);

    let none_sel = Selector::getter("None").unwrap();
    let none_id = VariantId::new(DeclarationId::new(ModuleId::universe_root(), "Option".into()), none_sel.clone());
    let none_variant = case.analysis.snapshot.enum_semantics.variant_info(&none_id).expect("None variant");
    assert_eq!(none_variant.shape, VariantShape::Singleton);
    assert_eq!(none_variant.fields.len(), 0);
}

#[test]
fn test_native_result_canonical_enum_semantics() {
    let source = r#"
native data Result<T, E> {
    Ok(_ value: T)
    Error(_ error: E)
}

class Test {
    check_result(_ res: Result<Int, String>) -> Int {
        match res {
            Ok(v) => v
            Error(_) => 0
        }
    }
}
"#;
    let case = analyze_adt(source);
    case.assert_no_diagnostics();

    let enum_info = case.enum_info("Result");
    assert_eq!(enum_info.variants.len(), 2);
    assert_eq!(enum_info.variant_families.len(), 2);

    let ok_sel = Selector::method("Ok", vec![telos_common::selector::SelectorSlot::Positional]).unwrap();
    let ok_id = VariantId::new(DeclarationId::new(ModuleId::universe_root(), "Result".into()), ok_sel.clone());
    let ok_variant = case.analysis.snapshot.enum_semantics.variant_info(&ok_id).expect("Ok variant");
    assert_eq!(ok_variant.shape, VariantShape::Constructor);
    assert_eq!(ok_variant.fields.len(), 1);

    let err_sel = Selector::method("Error", vec![telos_common::selector::SelectorSlot::Positional]).unwrap();
    let err_id = VariantId::new(DeclarationId::new(ModuleId::universe_root(), "Result".into()), err_sel.clone());
    let err_variant = case.analysis.snapshot.enum_semantics.variant_info(&err_id).expect("Error variant");
    assert_eq!(err_variant.shape, VariantShape::Constructor);
    assert_eq!(err_variant.fields.len(), 1);
}

#[test]
fn test_native_ordering_canonical_enum_semantics() {
    let source = r#"
native data Ordering {
    Less
    Equal
    Greater
    Unordered
}

class Test {
    check_ordering(_ ord: Ordering) -> Int {
        match ord {
            Less => 0
            Equal => 1
            Greater => 2
            Unordered => 3
        }
    }
}
"#;
    let case = analyze_adt(source);
    case.assert_no_diagnostics();

    let enum_info = case.enum_info("Ordering");
    assert_eq!(enum_info.variants.len(), 4);
    assert_eq!(enum_info.variant_families.len(), 4);

    for name in &["Less", "Equal", "Greater", "Unordered"] {
        let sel = Selector::getter(*name).unwrap();
        let var_id = VariantId::new(DeclarationId::new(ModuleId::universe_root(), "Ordering".into()), sel);
        let var_info = case.analysis.snapshot.enum_semantics.variant_info(&var_id).expect("ordering variant");
        assert_eq!(var_info.shape, VariantShape::Singleton);
    }
}

#[test]
fn b2_bool_is_canonical_sum() {
    let source = r#"
class Test {
    check_bool(_ b: Bool) -> Int {
        match b {
            Bool::True => 1
            Bool::False => 0
        }
    }
}
"#;
    let case = analyze_adt(source);
    case.assert_no_diagnostics();

    let bool_decl = CoreDeclarationIds::default().bool_;
    let enum_info = case
        .analysis
        .snapshot
        .enum_semantics
        .enum_info(&bool_decl)
        .expect("Bool must be registered in enum_semantics");
    assert_eq!(enum_info.variants.len(), 2);
}

#[test]
fn b2_bool_has_exact_two_variants() {
    let source = r#"
native data Bool {
    True
    False
}

class Test {
    check(_ b: Bool) -> Int {
        match b {
            True => 1
            False => 0
        }
    }
}
"#;
    let case = analyze_adt(source);
    case.assert_no_diagnostics();

    let enum_info = case.enum_info("Bool");
    assert_eq!(enum_info.variants.len(), 2);

    for name in &["True", "False"] {
        let sel = Selector::getter(*name).unwrap();
        let var_id = VariantId::new(DeclarationId::new(ModuleId::universe_root(), "Bool".into()), sel);
        let var_info = case.analysis.snapshot.enum_semantics.variant_info(&var_id).expect("bool variant");
        assert_eq!(var_info.shape, VariantShape::Singleton);
        assert_eq!(var_info.fields.len(), 0);
    }
}

#[test]
fn source_and_generated_generic_return_forms_publish_same_canonical_type() {
    let fixture = crate::semantic::support::Fixture::new(
        r#"
class Probe {
  native Self.keep<T>(_ value: T) -> List<T>

  Self.run(_ value: Int) -> Unit {
    let result = Probe.keep(value)
  }
}
"#,
    );
    let run = fixture.callable("Probe", "run", DispatchSide::Class);
    let source_result = fixture.binding(run, "result").current.ty().expect("source generic result");
    let source_store = (*fixture.analysis.snapshot.store).clone();
    let declarations = (*fixture.analysis.snapshot.declarations).clone();
    let parameters = std::collections::HashMap::from([("T", fixture.ty("Int"))]);
    let mut generated_store = source_store;
    let generated_result = telos_semantic::types::native::resolve_native_type_form(
        &mut generated_store,
        &declarations,
        &parameters,
        &telos_semantic::core_surface::universe_declaration,
        &GENERATED_LIST_OF_T,
    )
    .expect("generated generic return form");

    assert_eq!(
        generated_result, source_result,
        "source and generated forms must intern the same canonical List<Int> TypeId"
    );
    let call = fixture.expression(run, "Probe.keep(value)");
    assert!(matches!(call.status, telos_semantic::checker::analysis::AnalysisStatus::Ready), "{call:#?}");
    assert_eq!(call.knowledge.status(), Some(EvidenceStatus::Assumed));
    fixture.assert_no_error_diagnostics();
}

#[test]
fn generated_empty_tuple_return_resolves_to_canonical_unit_type() {
    let fixture = crate::semantic::support::Fixture::new("class Probe {\n}\n");
    let declarations = (*fixture.analysis.snapshot.declarations).clone();
    let mut store = (*fixture.analysis.snapshot.store).clone();
    let expected = store.unit();

    let resolved = telos_semantic::types::native::resolve_native_type_form(
        &mut store,
        &declarations,
        &std::collections::HashMap::new(),
        &telos_semantic::core_surface::universe_declaration,
        &GENERATED_EMPTY_TUPLE,
    )
    .expect("native structural empty-Tuple metadata");

    assert_eq!(
        resolved, expected,
        "native structural empty-Tuple metadata must resolve to the canonical zero-product Unit type"
    );
    assert_eq!(resolved, store.unit(), "the zero-product tuple is the canonical semantic unit type");
}

#[test]
fn bootstrapped_and_native_option_constructor_application_have_same_shape() {
    let bootstrapped = analyze_adt(
        r#"
class Test {
  Self.make() -> Option<Int> { Option::Some(1) }
}
"#,
    );
    let native = analyze_adt(
        r#"
native data Option<T> {
  Some(_ value: T)
  None
}

class Test {
  Self.make() -> Option<Int> { Option::Some(1) }
}
"#,
    );

    let result = |case: &super::support::AdtCase| {
        let make = CallableId::new(
            DeclarationId::new(ModuleId::universe_root(), "Test".into()),
            Selector::method("make", []).unwrap(),
            DispatchSide::Class,
        );
        let callable = case.analysis.snapshot.callable_analyses.get(&make).expect("Test.make");
        let expression = callable
            .expressions
            .values()
            .find(|expression| case.source.get(expression.range.start..expression.range.end) == Some("Option::Some(1)"))
            .expect("Option constructor expression");
        (
            case.analysis.snapshot.store.format_type(expression.knowledge.ty().expect("constructor result")),
            expression.status.clone(),
        )
    };

    let (bootstrapped_type, bootstrapped_status) = result(&bootstrapped);
    let (native_type, native_status) = result(&native);
    assert_eq!(bootstrapped_type, native_type);
    assert!(
        matches!(bootstrapped_status, telos_semantic::checker::analysis::AnalysisStatus::Ready),
        "bootstrapped constructor status: {bootstrapped_status:#?}; native status: {native_status:#?}"
    );
    assert!(matches!(native_status, telos_semantic::checker::analysis::AnalysisStatus::Ready));
    native.assert_no_diagnostics();
}
