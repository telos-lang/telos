//! Canonical Universe source-authored superclass edges must participate in
//! ordinary subtype checks and contextual generic variant construction.

use crate::semantic::support::{Fixture, applied};
use telos_modules::{ModuleComponent, ModuleId, ModulePath};
use telos_semantic::TypeId;
use telos_semantic::diagnostic::DiagnosticSeverity;
use telos_semantic::identity::{DeclarationId, DispatchSide};
use telos_semantic::is_subtype;
use telos_semantic::types::store::TypeData;

fn nominal_name(fixture: &Fixture, ty: telos_semantic::TypeId) -> &str {
    fixture
        .analysis
        .snapshot
        .store
        .nominal_origin_declaration(ty)
        .unwrap_or_else(|| panic!("expected nominal type, got {:?}", fixture.analysis.snapshot.store.get(ty)))
        .name
        .as_ref()
}

fn canonical_source_nominal(store: &mut telos_semantic::types::TypeStore, module: &str, name: &str) -> TypeId {
    let path = module
        .split('.')
        .map(|component| ModuleComponent::from_identifier(component).expect("canonical module component"))
        .collect::<Vec<_>>();
    let declaration = DeclarationId::new(ModuleId::universe(ModulePath::from_components(path)), name.into());
    store.nominal_type(declaration)
}

#[test]
fn ordinary_user_class_widening_is_a_control() {
    let fixture = Fixture::new(
        r#"
base class Base {}
class Derived is Base {
  init Self() { super() }
}
class Probe {
  Self.run() -> Unit {
    let value: Base = Derived()
  }
}
"#,
    );

    let run = fixture.callable("Probe", "run", DispatchSide::Class);
    fixture.assert_expression_established(fixture.expression(run, "Derived()"), fixture.ty("Derived"));
    assert_eq!(fixture.binding(run, "value").contract.as_ref().unwrap().ty, fixture.ty("Base"));
    fixture.assert_subtype(fixture.ty("Derived"), fixture.ty("Base"));
    fixture.assert_no_error_diagnostics();
}

#[test]
fn generic_result_variant_uses_expected_context_with_user_subclass() {
    let fixture = Fixture::new(
        r#"
base class Base {}
class Derived is Base {
  init Self() { super() }
}
class Probe {
  Self.run() -> Unit {
    let result: Result<Unit, Base> = Result::Error(Derived())
  }
}
"#,
    );

    let run = fixture.callable("Probe", "run", DispatchSide::Class);
    fixture.assert_no_error_diagnostics();
    let expected = applied("Result", [fixture.analysis.snapshot.store.unit().into(), fixture.ty("Base").into()]);
    fixture.assert_type(fixture.binding(run, "result").contract.as_ref().unwrap().ty, expected.clone());
    let result = fixture.expression(run, "Result::Error(Derived())");
    let result_type = match fixture.analysis.snapshot.store.get(result.knowledge.ty().unwrap()) {
        TypeData::ExactCase { enum_type, .. } => *enum_type,
        other => panic!("expected a Result variant case type, got {other:?}"),
    };
    fixture.assert_type(result_type, expected);
    assert!(result.knowledge.status().is_some(), "contextually inferred Result type must be established");
    fixture.assert_no_error_diagnostics();
}

#[test]
fn canonical_universe_error_subclasses_widen_without_erasing_expression_types() {
    let fixture = Fixture::new(
        r#"
class Probe {
  Self.run() -> Unit {
    let duplicate = DuplicateKeyError(1)
    let base: Error = Error("base")
  }
}
"#,
    );

    let run = fixture.callable("Probe", "run", DispatchSide::Class);
    let duplicate = fixture.expression(run, "DuplicateKeyError(1)");
    let duplicate_type = duplicate.knowledge.ty().unwrap();
    assert_eq!(nominal_name(&fixture, duplicate_type), "DuplicateKeyError");
    let mut store = (*fixture.analysis.snapshot.store).clone();
    let error_type = canonical_source_nominal(&mut store, "errors.error", "Error");
    let duplicate_source_type = canonical_source_nominal(&mut store, "errors.argument", "DuplicateKeyError");
    let index_source_type = canonical_source_nominal(&mut store, "errors.argument", "IndexError");
    assert_eq!(duplicate_type, duplicate_source_type);
    assert!(is_subtype(&mut store, fixture.analysis.snapshot.hierarchy.as_ref(), duplicate_type, error_type));
    assert!(is_subtype(
        &mut store,
        fixture.analysis.snapshot.hierarchy.as_ref(),
        index_source_type,
        error_type
    ));
    fixture.assert_no_error_diagnostics();
}

#[test]
fn real_universe_error_subclasses_construct_broad_result_without_widening_payloads() {
    let fixture = Fixture::new(
        r#"
class Probe {
  Self.duplicate() -> Result<Unit, Error> {
    Result::Error(DuplicateKeyError(1))
  }
}
"#,
    );

    fixture.assert_no_error_diagnostics();
    let duplicate = fixture.callable("Probe", "duplicate", DispatchSide::Class);
    let duplicate_signature = fixture.analysis.snapshot.callable_signatures.get_for_body(&duplicate.callable).unwrap();
    let duplicate_result_type = duplicate_signature.declared_return.canonical_type().unwrap();
    let duplicate_case = fixture.expression(duplicate, "Result::Error(DuplicateKeyError(1))");
    let duplicate_case_enum = match fixture.analysis.snapshot.store.get(duplicate_case.knowledge.ty().unwrap()) {
        TypeData::ExactCase { enum_type, .. } => *enum_type,
        other => panic!("expected a Result variant case type, got {other:?}"),
    };
    assert_eq!(duplicate_case_enum, duplicate_result_type);
    assert_eq!(
        nominal_name(&fixture, fixture.expression(duplicate, "DuplicateKeyError(1)").knowledge.ty().unwrap()),
        "DuplicateKeyError",
    );
}

#[test]
fn unrelated_nominal_is_not_an_error_or_a_valid_result_error_payload() {
    let fixture = Fixture::new_allowing_internal_incidents(
        r#"
class NotAnError {
  init Self() {}
}
class Probe {
  Self.run() -> Unit {
    let invalid: Error = NotAnError()
    let invalidResult: Result<Unit, Error> = Result::Error(NotAnError())
  }
}
"#,
    );

    let mut store = (*fixture.analysis.snapshot.store).clone();
    let error_type = fixture
        .binding(fixture.callable("Probe", "run", DispatchSide::Class), "invalid")
        .contract
        .as_ref()
        .unwrap()
        .ty;
    let not_error_type = fixture.ty("NotAnError");
    assert!(
        !is_subtype(&mut store, fixture.analysis.snapshot.hierarchy.as_ref(), not_error_type, error_type),
        "an unrelated class must not be treated as an Error subclass",
    );
    let errors = fixture
        .analysis
        .snapshot
        .all_diagnostics()
        .filter(|diagnostic| diagnostic.severity == DiagnosticSeverity::Error)
        .collect::<Vec<_>>();
    assert!(!errors.is_empty(), "unrelated Error assignment and Result payload should be rejected");
}

/// LAW: a superclass declared later in the same module still publishes its
/// hierarchy edge before the subclass edge that depends on it, so the update
/// succeeds instead of failing with an internal `is not Ready` error.
#[test]
fn superclass_declared_later_in_the_module_publishes_before_its_subclass() {
    let f = Fixture::new("class Child is Parent {}\nclass Parent {}\n");
    f.assert_no_internal_incidents();
    let child = f.ty("Child");
    let parent = f.ty("Parent");
    let mut store = (*f.analysis.snapshot.store).clone();
    assert!(
        is_subtype(&mut store, f.analysis.snapshot.hierarchy.as_ref(), child, parent),
        "Child must be a subtype of Parent"
    );
}

#[test]
fn b2_root_topology_subtyping() {
    let f = Fixture::new("");
    let mut store = (*f.analysis.snapshot.store).clone();
    let hier = f.analysis.snapshot.hierarchy.as_ref();
    let any = store.any();
    let object = canonical_source_nominal(&mut store, "object.object", "Object");
    let value = canonical_source_nominal(&mut store, "object.value", "Value");
    let int_ty = canonical_source_nominal(&mut store, "scalar.int", "Int");

    // Int <: Any, Object <: Any, Value <: Any
    assert!(is_subtype(&mut store, hier, int_ty, any), "Int <: Any");
    assert!(is_subtype(&mut store, hier, object, any), "Object <: Any");
    assert!(is_subtype(&mut store, hier, value, any), "Value <: Any");

    // Disjoint strata: Object !<: Value, Value !<: Object
    assert!(!is_subtype(&mut store, hier, object, value), "Object !<: Value");
    assert!(!is_subtype(&mut store, hier, value, object), "Value !<: Object");

    // Object is not top type
    assert!(!is_subtype(&mut store, hier, any, object), "Any !<: Object");
}

#[test]
fn b2_product_sum_placement_and_collection_elimination_subtyping() {
    let f = Fixture::new("");
    let mut store = (*f.analysis.snapshot.store).clone();
    let hier = f.analysis.snapshot.hierarchy.as_ref();
    let any = store.any();
    let object = canonical_source_nominal(&mut store, "object.object", "Object");
    let value = canonical_source_nominal(&mut store, "object.value", "Value");
    let data = canonical_source_nominal(&mut store, "object.data", "Data");
    let sum_data = canonical_source_nominal(&mut store, "data", "SumData");

    // Product data under Data <: Value
    let tuple = canonical_source_nominal(&mut store, "collections.tuple", "Tuple");
    let record = canonical_source_nominal(&mut store, "collections.record", "Record");
    let pack = canonical_source_nominal(&mut store, "collections.pack", "Pack");

    assert!(is_subtype(&mut store, hier, tuple, data), "Tuple <: Data");
    assert!(is_subtype(&mut store, hier, tuple, value), "Tuple <: Value");
    assert!(is_subtype(&mut store, hier, tuple, any), "Tuple <: Any");
    assert!(!is_subtype(&mut store, hier, tuple, object), "Tuple !<: Object");

    assert!(is_subtype(&mut store, hier, record, data), "Record <: Data");
    assert!(is_subtype(&mut store, hier, record, value), "Record <: Value");
    assert!(!is_subtype(&mut store, hier, record, object), "Record !<: Object");

    assert!(is_subtype(&mut store, hier, pack, data), "Pack <: Data");
    assert!(is_subtype(&mut store, hier, pack, value), "Pack <: Value");
    assert!(!is_subtype(&mut store, hier, pack, object), "Pack !<: Object");

    // Sum data under SumData <: Data <: Value
    let option = canonical_source_nominal(&mut store, "option", "Option");
    let result = canonical_source_nominal(&mut store, "result", "Result");
    let ordering = canonical_source_nominal(&mut store, "object.ordering", "Ordering");

    assert!(is_subtype(&mut store, hier, option, sum_data), "Option <: SumData");
    assert!(is_subtype(&mut store, hier, option, data), "Option <: Data");
    assert!(is_subtype(&mut store, hier, option, value), "Option <: Value");
    assert!(!is_subtype(&mut store, hier, option, object), "Option !<: Object");

    assert!(is_subtype(&mut store, hier, result, sum_data), "Result <: SumData");
    assert!(is_subtype(&mut store, hier, result, value), "Result <: Value");
    assert!(!is_subtype(&mut store, hier, result, object), "Result !<: Object");

    assert!(is_subtype(&mut store, hier, ordering, sum_data), "Ordering <: SumData");
    assert!(is_subtype(&mut store, hier, ordering, value), "Ordering <: Value");
    assert!(!is_subtype(&mut store, hier, ordering, object), "Ordering !<: Object");

    // Value collections
    let range = canonical_source_nominal(&mut store, "collections.range", "Range");
    let vector = canonical_source_nominal(&mut store, "collections.vector", "Vector");
    let bag = canonical_source_nominal(&mut store, "collections.bag", "Bag");
    let bijection = canonical_source_nominal(&mut store, "collections.bijection", "Bijection");

    assert!(is_subtype(&mut store, hier, range, value), "Range <: Value");
    assert!(!is_subtype(&mut store, hier, range, object), "Range !<: Object");

    assert!(is_subtype(&mut store, hier, vector, value), "Vector <: Value");
    assert!(!is_subtype(&mut store, hier, vector, object), "Vector !<: Object");

    assert!(is_subtype(&mut store, hier, bag, value), "Bag <: Value");
    assert!(!is_subtype(&mut store, hier, bag, object), "Bag !<: Object");

    assert!(is_subtype(&mut store, hier, bijection, value), "Bijection <: Value");
    assert!(!is_subtype(&mut store, hier, bijection, object), "Bijection !<: Object");

    // Object collections
    let list = canonical_source_nominal(&mut store, "collections.list", "List");
    let map = canonical_source_nominal(&mut store, "collections.map", "Map");
    let set = canonical_source_nominal(&mut store, "collections.set", "Set");
    let bytes = canonical_source_nominal(&mut store, "collections.bytes", "Bytes");

    assert!(is_subtype(&mut store, hier, list, object), "List <: Object");
    assert!(!is_subtype(&mut store, hier, list, value), "List !<: Value");

    assert!(is_subtype(&mut store, hier, map, object), "Map <: Object");
    assert!(!is_subtype(&mut store, hier, map, value), "Map !<: Value");

    assert!(is_subtype(&mut store, hier, set, object), "Set <: Object");
    assert!(!is_subtype(&mut store, hier, set, value), "Set !<: Value");

    assert!(is_subtype(&mut store, hier, bytes, object), "Bytes <: Object");
    assert!(!is_subtype(&mut store, hier, bytes, value), "Bytes !<: Value");
}
