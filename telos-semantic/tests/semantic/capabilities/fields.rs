//! Field capability scenarios.

use crate::semantic::support::Fixture;
use telos_common::selector::{Selector, SelectorSlot};
use telos_semantic::identity::DispatchSide;

/// COMPOSED: field initializer, constructor write, mutation, and read should share one formal field fact.
#[test]
fn field_facts_survive_constructor_and_general_writes() {
    let f = Fixture::new(
        r#"
class Counter {
  mut _value: Int = 0

  init Self(_ initial: Int) { _value = initial }

  increment() -> Int {
    _value = _value + 1
    _value
  }

  read() -> Int { _value }
}

class Probe {
  Self.run() -> Int {
    let counter = Counter(4)
    let after = counter.increment()
    counter.read()
  }
}
"#,
    );
    let int_ty = f.ty("Int");
    let increment = f.callable("Counter", "increment", DispatchSide::Instance);
    let read = f.callable("Counter", "read", DispatchSide::Instance);
    let run = f.callable("Probe", "run", DispatchSide::Class);

    assert_eq!(f.expression(increment, "_value").knowledge.ty(), Some(int_ty));
    assert_eq!(f.expression(read, "_value").knowledge.ty(), Some(int_ty));
    assert_eq!(
        f.expression(read, "_value").knowledge.status(),
        Some(telos_semantic::types::evidence::EvidenceStatus::Assumed)
    );
    f.assert_binding_established(run, "counter", f.ty("Counter"));
    f.assert_binding_type(run, "after", int_ty);
    assert_eq!(
        f.binding(run, "after").current.status(),
        Some(telos_semantic::types::evidence::EvidenceStatus::Assumed)
    );
    f.assert_no_error_diagnostics();
}

#[test]
fn subclass_constructor_resolves_parent_primary_initializer_product() {
    let f = Fixture::new(
        r#"
base class ParentThing {
  _base: Int
  init Self(_ value: Int) { _base = value }
}

class Child is ParentThing {
  _child: Int
  init Self(_ value: Int) {
    super(value)
    _child = value
  }
}
"#,
    );
    let child = f.callable("Child", "init call", DispatchSide::Instance);
    let base_factory = telos_semantic::identity::CallableId::new(
        f.decl("ParentThing"),
        Selector::method("call", [SelectorSlot::Positional]).expect("factory selector"),
        DispatchSide::Class,
    );
    let base_initializer = telos_semantic::identity::CallableId::new(
        f.decl("ParentThing"),
        Selector::method("init call", [SelectorSlot::Positional]).expect("initializer selector"),
        DispatchSide::Instance,
    );

    f.assert_no_error_diagnostics();
    let super_call = child.constructor_super_initializer.as_ref().expect("resolved parent initializer");
    assert_eq!(super_call.initializer, base_initializer);
    assert_eq!(f.expression(child, "super(value)").range, super_call.call_range);
    f.assert_expression_call_target(f.expression(child, "super(value)"), &base_factory);
    f.assert_no_diagnostic(telos_semantic::diagnostic::DiagnosticCode::ConstructorSuperRequired);
    f.assert_no_diagnostic(telos_semantic::diagnostic::DiagnosticCode::ConstructorSuperInvalid);
}

#[test]
fn subclass_constructor_can_chain_to_parent_default_only_path() {
    let f = Fixture::new(
        r#"
base class ParentDefaults() {
  _base: Int = 1
}

class Child is ParentDefaults {
  init Self() { super() }
}
"#,
    );
    let child = f.callable("Child", "init call", DispatchSide::Instance);
    let parent_initializer = telos_semantic::identity::CallableId::new(
        f.decl("ParentDefaults"),
        Selector::method("init call", []).expect("initializer selector"),
        DispatchSide::Instance,
    );

    assert_eq!(
        child.constructor_super_initializer.as_ref().map(|call| &call.initializer),
        Some(&parent_initializer)
    );
    f.assert_no_error_diagnostics();
}

#[test]
fn subclass_constructor_must_explicitly_chain_parent_lifecycle() {
    let f = Fixture::new(
        r#"
base class ParentThing {
  init Self() {}
}

class Child is ParentThing {
  init Self() {}
}
"#,
    );
    let child = f.callable("Child", "init call", DispatchSide::Instance);
    assert_eq!(child.constructor_super_initializer, None);
    f.assert_diagnostic(telos_semantic::diagnostic::DiagnosticCode::ConstructorSuperRequired, 1);
}

#[test]
fn subclass_constructor_rejects_super_call_for_constructorless_base() {
    let f = Fixture::new(
        r#"
base class StatelessBase {
  hello() -> Int { 1 }
}

class Child is StatelessBase {
  init Self() {
    super()
  }
}
"#,
    );
    let child = f.callable("Child", "init call", DispatchSide::Instance);
    assert_eq!(child.constructor_super_initializer, None);
    f.assert_diagnostic(telos_semantic::diagnostic::DiagnosticCode::ConstructorSuperInvalid, 1);
}

#[test]
fn default_initializer_establishes_instance_field_lifecycle_read() {
    let f = Fixture::new(
        r#"
class Counter {
  _value: Int = 0
  read() -> Int { _value }
}
"#,
    );
    let read = f.callable("Counter", "read", DispatchSide::Instance);
    f.assert_expression_established(f.expression(read, "_value"), f.ty("Int"));
}

#[test]
fn contextual_field_default_preserves_checked_tuple_construction() {
    let f = Fixture::new(
        r#"
trait Cursor {
  type Item
  next -> Option<Self::Item>
}

class Pair<I, J>(_left: I, _right: J) where I |= Cursor, J |= Cursor {
  mut _pending: Option<<I as Cursor>::Item> = Option::None

  next -> Option<(left: Option<<I as Cursor>::Item>, right: Option<<J as Cursor>::Item>)> {
    if _pending.isNone { _pending = _left.next }
    let right = _right.next
    let left = _pending
    _pending = Option::None
    Option::Some((left: left, right: right))
  }
}
"#,
    );
    f.assert_no_error_diagnostics();
    let next = f.callable("Pair", "next", DispatchSide::Instance);
    let pending = f.expression(next, "_pending");
    assert!(pending.knowledge.ty().is_some(), "{pending:?}");
    assert_eq!(pending.causal_invalidity, telos_semantic::checker::causal::CausalInvalidity::Clean);
    let pair = f.expression(next, "(left: left, right: right)");
    let construction = next
        .tuple_constructions
        .values()
        .find(|item| item.source_range == pair.range)
        .expect("checked pair");
    assert_eq!(construction.contributions.len(), 2);
}

#[test]
fn constructor_only_field_requires_all_normal_paths_to_initialize() {
    let positive = Fixture::new(
        r#"
class Cell {
  _value: Int
  init Self(_ value: Int) { _value = value }
  read() -> Int { _value }
}
"#,
    );
    let read = positive.callable("Cell", "read", DispatchSide::Instance);
    let val = positive.expression(read, "_value");
    assert_eq!(val.knowledge.ty(), Some(positive.ty("Int")));
    assert_eq!(val.knowledge.status(), Some(telos_semantic::types::evidence::EvidenceStatus::Assumed));

    let negative = Fixture::new(
        r#"
class Cell {
  _value: Int
  init Self(_ flag: Bool, _ value: Int) {
    if flag { _value = value }
  }
  read() -> Int { _value }
}
"#,
    );
    let read = negative.callable("Cell", "read", DispatchSide::Instance);
    assert!(negative.expression(read, "_value").knowledge.is_unknown());
}

#[test]
fn branch_field_writes_join_current_fact_without_rewriting_contract() {
    let f = Fixture::new(
        r#"
class Counter {
  mut _value: Number = 0

  choose(_ flag: Bool) -> Number {
    if flag { _value = 1 } else { _value = 2.5 }
    _value
  }
}
"#,
    );
    let choose = f.callable("Counter", "choose", DispatchSide::Instance);
    let read = f.expression(choose, "_value");
    f.assert_union_members(read.knowledge.ty().expect("joined field type"), &[f.ty("Int"), f.ty("Float")]);
    let field = choose.entry_flow.fields.values().next().expect("field flow summary");
    assert_eq!(field.contract.ty(), Some(f.ty("Number")));
}

#[test]
fn wrong_constructor_write_is_initialized_but_never_certifies_field_contract() {
    let f = Fixture::new(
        r#"
class Cell {
  _value: Int

  init Self() {
    _value = "wrong"
  }

  read() -> Int { _value }
}
"#,
    );

    let constructor = f.callable("Cell", "init call", DispatchSide::Instance);
    let read = f.callable("Cell", "read", DispatchSide::Instance);
    let string_ty = f.ty("String");
    let int_ty = f.ty("Int");

    let exit = constructor.exits.normal_returns.first().expect("constructor normal exit");
    let field = exit.flow.fields.values().next().expect("field exit state");

    assert_eq!(field.initialization, telos_semantic::checker::flow::FieldInitialization::DefinitelyInitialized);
    assert_eq!(field.current.ty(), Some(string_ty));
    assert_eq!(field.validity, telos_semantic::checker::flow::FieldContractValidity::Refuted);
    assert!(
        !f.expression(read, "_value").knowledge.is_established() || f.expression(read, "_value").knowledge.ty() != Some(int_ty),
        "a refuted constructor write must not establish the declared field contract"
    );
    assert!(!f.diagnostics(telos_semantic::diagnostic::DiagnosticCode::FieldMismatch).is_empty());
}

#[test]
fn assumed_constructor_write_remains_assumed_in_field_state() {
    let f = Fixture::new(
        r#"
class Cell {
  _value: Number

  init Self(_ value: Int) {
    _value = value
  }
}

"#,
    );

    let constructor = f.callable("Cell", "init call", DispatchSide::Instance);
    let int_ty = f.ty("Int");

    let exit = constructor.exits.normal_returns.first().expect("constructor normal exit");
    let field = exit.flow.fields.values().next().expect("field exit state");

    assert_eq!(field.initialization, telos_semantic::checker::flow::FieldInitialization::DefinitelyInitialized);
    assert_eq!(field.current.ty(), Some(int_ty));
    assert_eq!(field.current.status(), Some(telos_semantic::types::evidence::EvidenceStatus::Assumed));
    assert_eq!(field.validity, telos_semantic::checker::flow::FieldContractValidity::Assumed);
}

#[test]
fn wrong_default_initializer_never_establishes_declared_field_contract() {
    let f = Fixture::new(
        r#"
class Cell {
  _value: Int = "wrong"
  read() -> Int { _value }
}
"#,
    );

    let read = f.callable("Cell", "read", DispatchSide::Instance);
    let value = f.expression(read, "_value");
    let int_ty = f.ty("Int");
    assert!(!value.knowledge.is_established() || value.knowledge.ty() != Some(int_ty));
    assert!(!f.diagnostics(telos_semantic::diagnostic::DiagnosticCode::FieldMismatch).is_empty());
}

#[test]
fn constructor_lifecycle_is_independent_of_constructor_source_order() {
    let order_a = Fixture::new(
        r#"
class Cell {
  _value: Int

  init Self.initA(_ value: Int) {
    _value = value
  }

  init Self.initB() {
  }

  read() -> Int { _value }
}
"#,
    );

    let order_b = Fixture::new(
        r#"
class Cell {
  _value: Int

  init Self.initB() {
  }

  init Self.initA(_ value: Int) {
    _value = value
  }

  read() -> Int { _value }
}
"#,
    );

    let read_a = order_a.callable("Cell", "read", DispatchSide::Instance);
    let read_b = order_b.callable("Cell", "read", DispatchSide::Instance);

    let val_a = order_a.expression(read_a, "_value");
    let val_b = order_b.expression(read_b, "_value");

    assert_eq!(val_a.knowledge.is_unknown(), val_b.knowledge.is_unknown());
    assert_eq!(val_a.knowledge.status(), val_b.knowledge.status());
    assert!(!val_a.knowledge.is_established());
    assert!(!val_b.knowledge.is_established());
}

#[test]
fn field_read_propagates_causal_invalidity_from_mismatching_write() {
    let f = Fixture::new(
        r#"
class Cell {
  mut _value: Int

  test() -> Int {
    _value = "wrong"
    _value
  }
}
"#,
    );

    let test_fn = f.callable("Cell", "test", DispatchSide::Instance);
    let read_expr = f.expression(test_fn, "_value");
    assert_ne!(read_expr.causal_invalidity, telos_semantic::checker::causal::CausalInvalidity::Clean);
}

#[test]
fn immutable_constructor_write_is_exactly_once() {
    let first_write = Fixture::new(
        r#"
class Cell {
  _value: Int
  init Self() { _value = 1 }
}
"#,
    );
    first_write.assert_no_diagnostic(telos_semantic::diagnostic::DiagnosticCode::ImmutableFieldWriteOutsideConstruction);
    first_write.assert_no_diagnostic(telos_semantic::diagnostic::DiagnosticCode::ImmutableFieldAlreadyInitialized);
    first_write.assert_no_diagnostic(telos_semantic::diagnostic::DiagnosticCode::ImmutableFieldNotInitialized);

    let second_write = Fixture::new(
        r#"
class Cell {
  _value: Int
  init Self() { _value = 1; _value = 2 }
}
"#,
    );
    second_write.assert_diagnostic(telos_semantic::diagnostic::DiagnosticCode::ImmutableFieldAlreadyInitialized, 1);
}

#[test]
fn generic_immutable_field_accepts_a_call_valued_constructor_write() {
    let f = Fixture::new(
        r#"
class ListSource<T> {
  _items: Slice<T>

  init Self(_ items: List<T>) {
    let backing: Array<T> = <T>[*items]
    _items = backing.slice(..)
  }
}
"#,
    );

    f.assert_no_diagnostic(telos_semantic::diagnostic::DiagnosticCode::ImmutableFieldAlreadyInitialized);
    f.assert_no_error_diagnostics();
}

#[test]
fn immutable_field_write_outside_constructor_is_rejected_and_mutable_reassignment_remains_valid() {
    let immutable = Fixture::new(
        r#"
class Cell() {
  _value: Int = 0
  update() -> Unit { _value = 1 }
}
"#,
    );
    immutable.assert_diagnostic(telos_semantic::diagnostic::DiagnosticCode::ImmutableFieldWriteOutsideConstruction, 1);

    let mutable = Fixture::new(
        r#"
class Cell() {
  mut _value: Int = 0
  update() -> Unit { _value = _value + 1 }
}
"#,
    );
    mutable.assert_no_error_diagnostics();
}

#[test]
fn immutable_constructor_exit_requires_every_normal_path_to_initialize() {
    let partial = Fixture::new(
        r#"
class Cell {
  _value: Int
  init Self(_ flag: Bool) { if flag { _value = 1 } }
}
"#,
    );
    partial.assert_diagnostic(telos_semantic::diagnostic::DiagnosticCode::ImmutableFieldNotInitialized, 1);

    let complete = Fixture::new(
        r#"
class Cell {
  _value: Int
  init Self(_ flag: Bool) { if flag { _value = 1 } else { _value = 2 } }
}
"#,
    );
    complete.assert_no_diagnostic(telos_semantic::diagnostic::DiagnosticCode::ImmutableFieldNotInitialized);
}

#[test]
fn immutable_class_side_field_requires_initializer() {
    let f = Fixture::new(
        r#"
class Cell {
  Self._count: Int
}
"#,
    );
    f.assert_diagnostic(telos_semantic::diagnostic::DiagnosticCode::ImmutableClassFieldRequiresInitializer, 1);
}

#[test]
fn assignment_does_not_declare_a_field() {
    let f = Fixture::new(
        r#"
class Cell {
  init Self() { _missing = 1 }
}
"#,
    );
    f.assert_diagnostic(telos_semantic::diagnostic::DiagnosticCode::FieldNotDeclared, 1);
}

#[test]
fn uninitialized_field_read_through_receiver_is_not_established() {
    let f = Fixture::new(
        r#"
class Box {
  _value: Int

  init Self() {
    let dummy = 0
  }

  get() -> Int { _value }
}

class Reader {
  Self.read(_ b: Box) -> Int {
    b.get()
  }
}
"#,
    );

    let reader = f.callable("Reader", "read", DispatchSide::Class);
    let call_expr = f.expression(reader, "b.get()");
    assert!(!call_expr.knowledge.is_established());
}

#[test]
fn valid_constructor_literal_establishes_field_contract() {
    let f = Fixture::new(
        r#"
class Box {
  _value: Int

  init Self() {
    _value = 1
  }

  read() -> Int { _value }
}
"#,
    );

    let constructor = f.callable("Box", "init call", DispatchSide::Instance);
    let exit = constructor.exits.normal_returns.first().expect("constructor exit");
    let field = exit.flow.fields.values().next().expect("field flow");
    assert_eq!(field.initialization, telos_semantic::checker::flow::FieldInitialization::DefinitelyInitialized);
    assert_eq!(field.validity, telos_semantic::checker::flow::FieldContractValidity::Validated);

    let read = f.callable("Box", "read", DispatchSide::Instance);
    f.assert_expression_established(f.expression(read, "_value"), f.ty("Int"));
}

#[test]
fn both_branches_valid_initializes_and_validates_field() {
    let f = Fixture::new(
        r#"
class Cell {
  _value: Int

  init Self(_ flag: Bool) {
    if flag {
      _value = 1
    } else {
      _value = 2
    }
  }

  read() -> Int { _value }
}
"#,
    );

    let constructor = f.callable("Cell", "init call", DispatchSide::Instance);
    let exit = constructor.exits.normal_returns.first().expect("constructor exit");
    let field = exit.flow.fields.values().next().expect("field flow");
    assert_eq!(field.initialization, telos_semantic::checker::flow::FieldInitialization::DefinitelyInitialized);
    assert_eq!(field.validity, telos_semantic::checker::flow::FieldContractValidity::Validated);

    let read = f.callable("Cell", "read", DispatchSide::Instance);
    f.assert_expression_established(f.expression(read, "_value"), f.ty("Int"));
}

#[test]
fn mixed_valid_and_refuted_branches_leaves_field_refuted() {
    let f = Fixture::new(
        r#"
class Cell {
  _value: Int

  init Self(_ flag: Bool) {
    if flag {
      _value = 1
    } else {
      _value = "bad"
    }
  }

  read() -> Int { _value }
}
"#,
    );

    let constructor = f.callable("Cell", "init call", DispatchSide::Instance);
    let exit = constructor.exits.normal_returns.first().expect("constructor exit");
    let field = exit.flow.fields.values().next().expect("field flow");
    assert_eq!(field.initialization, telos_semantic::checker::flow::FieldInitialization::DefinitelyInitialized);
    assert_eq!(field.validity, telos_semantic::checker::flow::FieldContractValidity::Refuted);

    let read = f.callable("Cell", "read", DispatchSide::Instance);
    assert!(!f.expression(read, "_value").knowledge.is_established());
}

#[test]
fn multiple_constructors_all_valid_establishes_field_contract() {
    let f = Fixture::new(
        r#"
class Cell {
  _value: Int

  init Self.initA() {
    _value = 1
  }

  init Self.initB() {
    _value = 2
  }

  read() -> Int { _value }
}
"#,
    );

    let read = f.callable("Cell", "read", DispatchSide::Instance);
    f.assert_expression_established(f.expression(read, "_value"), f.ty("Int"));
}

#[test]
fn multiple_constructors_one_missing_does_not_establish_field_contract() {
    let f = Fixture::new(
        r#"
class Cell {
  _value: Int

  init Self.initA() {
    _value = 1
  }

  init Self.initB() {
    let dummy = 0
  }

  read() -> Int { _value }
}
"#,
    );

    let read = f.callable("Cell", "read", DispatchSide::Instance);
    assert!(!f.expression(read, "_value").knowledge.is_established());
}

#[test]
fn multiple_constructors_one_refuted_does_not_establish_field_contract() {
    let f = Fixture::new(
        r#"
class Cell {
  _value: Int

  init Self.initA() {
    _value = 1
  }

  init Self.initB() {
    _value = "bad"
  }

  read() -> Int { _value }
}
"#,
    );

    let read = f.callable("Cell", "read", DispatchSide::Instance);
    assert!(!f.expression(read, "_value").knowledge.is_established());
}

#[test]
fn return_field_call_composition_propagates_established_field_tail() {
    let f = Fixture::new(
        r#"
class Cell {
  _value: Int

  init Self() {
    _value = 1
  }

  get() -> Int { _value }
}

class Probe {
  Self.run() -> Int {
    Cell().get()
  }
}
"#,
    );

    let run = f.callable("Probe", "run", DispatchSide::Class);
    let get_call = f.expression(run, "Cell().get()");
    f.assert_expression_established(get_call, f.ty("Int"));
}

#[test]
fn refuted_field_tail_cannot_establish_downstream_caller() {
    let f = Fixture::new(
        r#"
class Cell {
  _value: Int

  init Self() {
    _value = "wrong"
  }

  get() -> Int { _value }
}

class Probe {
  Self.run() -> Int {
    Cell().get()
  }
}
"#,
    );

    let run = f.callable("Probe", "run", DispatchSide::Class);
    let get_call = f.expression(run, "Cell().get()");
    assert!(!get_call.knowledge.is_established());
}

#[test]
fn constructor_initialization_products_cover_source_and_generated_paths() {
    let f = Fixture::new(
        r#"
class Constructed {
  _required: Int
  _defaulted: String = "default"
} deriving Init

@data
class Datum {
  _first: Int
  _defaulted: Int = 1
}

class Defaults {
  _first: Int = 1
  _second: String = "two"
}

class Empty {}

class MutableOnly {
  mut _value: Int
}

class Required {
  _value: Int
}

class Source {
  _defaulted: Int = 0
  mut Self._shared: Int = 0
  init Self.custom(_ value: Int) { _defaulted = value }
}
"#,
    );
    let table = &f.analysis.snapshot.constructor_initializations;
    let signatures = &f.analysis.snapshot.callable_signatures;

    let constructed_owner = f.decl("Constructed");
    let construct_factory = telos_semantic::CallableId::new(
        constructed_owner.clone(),
        Selector::method("call", [SelectorSlot::Label("required".into())]).unwrap(),
        DispatchSide::Class,
    );
    let construct = table.get(&construct_factory).expect("derived initialization product");
    assert_eq!(construct.origin, telos_semantic::ConstructorOrigin::DerivedFields);
    assert_eq!(
        construct.default_fields.as_ref(),
        &[telos_semantic::FieldId::new(constructed_owner.clone(), "_defaulted", DispatchSide::Instance)]
    );
    assert_eq!(
        construct.parameter_fields.as_ref(),
        &[telos_semantic::ConstructorParameterField {
            parameter: telos_semantic::identity::CallableParameterId::new(construct_factory.clone(), 0),
            field: telos_semantic::FieldId::new(constructed_owner, "_required", DispatchSide::Instance),
        }]
    );
    assert!(signatures.get(&construct_factory).is_some(), "factory signature is canonical");
    assert!(signatures.get(&construct.initializer).is_some(), "paired initializer signature is canonical");

    let datum_owner = f.decl("Datum");
    let data_factory = telos_semantic::CallableId::new(
        datum_owner,
        Selector::method("call", [SelectorSlot::Label("first".into())]).unwrap(),
        DispatchSide::Class,
    );
    let data = table.get(&data_factory).expect("@data product");
    assert_eq!(data.origin, telos_semantic::ConstructorOrigin::DataPrimary);
    assert_eq!(data.parameter_fields[0].field.name.as_ref(), "_first");
    assert_eq!(data.default_fields[0].name.as_ref(), "_defaulted");

    let defaults_owner = f.decl("Defaults");
    let default_factory = telos_semantic::CallableId::new(defaults_owner, Selector::method("call", Vec::new()).unwrap(), DispatchSide::Class);
    assert!(
        table.get(&default_factory).is_none(),
        "default-only constructors are retired for ordinary classes"
    );

    let empty_factory = telos_semantic::CallableId::new(f.decl("Empty"), Selector::method("call", Vec::new()).unwrap(), DispatchSide::Class);
    assert!(
        table.get(&empty_factory).is_none(),
        "empty classes without an explicit constructor do not synthesize a default-only path"
    );

    let mutable_factory = telos_semantic::CallableId::new(f.decl("MutableOnly"), Selector::method("call", Vec::new()).unwrap(), DispatchSide::Class);
    assert!(
        table.get(&mutable_factory).is_none(),
        "mutable-only classes without an explicit constructor do not synthesize a default-only path"
    );

    let required_factory = telos_semantic::CallableId::new(f.decl("Required"), Selector::method("call", Vec::new()).unwrap(), DispatchSide::Class);
    assert!(
        table.get(&required_factory).is_none(),
        "an immutable field without a default still requires an explicit initialization path"
    );

    let source_owner = f.decl("Source");
    let source_factory = telos_semantic::CallableId::new(
        source_owner.clone(),
        Selector::method("custom", [SelectorSlot::Positional]).unwrap(),
        DispatchSide::Class,
    );
    let source = table.get(&source_factory).expect("source constructor product");
    assert_eq!(source.origin, telos_semantic::ConstructorOrigin::SourceInitializer);
    assert_eq!(
        source.default_fields.as_ref(),
        &[telos_semantic::FieldId::new(source_owner, "_defaulted", DispatchSide::Instance)]
    );
    assert!(source.parameter_fields.is_empty());
    assert!(signatures.get(&source.initializer).is_some(), "source initializer signature is canonical");
}

#[test]
fn constructor_calling_same_class_instance_getter_converges_and_establishes_field_lifecycle() {
    // Regression for SccIterations oscillation when a constructor calls an
    // instance getter on another instance of the same class (e.g. `child.name`
    // in `Cli<+T>.init`), creating a dependency cycle between constructor
    // revalidation and settled instance-field lifecycle publication.
    let f = Fixture::new(
        r#"
class Meta {
  _title: String
  init Self(_ title: String) { _title = title }
  title -> String = _title
}

class TreeNode<+T> {
  _meta: Meta
  _children: List<TreeNode<T>>
  _childNames: List<String>

  init Self(_ meta: Meta, _ children: List<TreeNode<T>>) {
    _meta = meta
    _children = children
    let names = List<String>()
    for child in children {
      names.append(child.name)
    }
    _childNames = names
  }

  name -> String = _meta.title
  childNames -> List<String> = _childNames
}
"#,
    );

    f.assert_no_error_diagnostics();
    let name_getter = f.callable("TreeNode", "name", DispatchSide::Instance);
    let meta_read = f.expression(name_getter, "_meta");
    assert_eq!(meta_read.knowledge.ty(), Some(f.ty("Meta")));
    assert!(!meta_read.knowledge.is_unknown());

    let child_names = f.callable("TreeNode", "childNames", DispatchSide::Instance);
    let list_read = f.expression(child_names, "_childNames");
    assert!(!list_read.knowledge.is_unknown());
}

#[test]
fn constructor_calling_refuted_instance_helper_does_not_establish_field_contract() {
    let f = Fixture::new(
        r#"
class Node {
  _value: Int
  _other: String

  init Self(_ peer: Node) {
    _other = "ok"
    _value = peer.badValue()
  }

  badValue() -> Int {
    _other
  }

  read() -> Int { _value }
}
"#,
    );

    let read = f.callable("Node", "read", DispatchSide::Instance);
    assert!(
        !f.expression(read, "_value").knowledge.is_established(),
        "a constructor field write depending on a refuted same-class method must not establish the field"
    );
}
