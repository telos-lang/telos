use crate::semantic::support::{Fixture, binding, known};
use telos_semantic::identity::DispatchSide;

/// S05: tuple patterns recursively expose nested leaves.
#[test]
fn nested_tuple_pattern_recursively_establishes_each_leaf() {
    let f = Fixture::new(
        r#"
class Probe {
  Self.run() -> Unit {
    let ((number, text), flag) = ((1, "hello"), true)
  }
}
"#,
    );
    let int_ty = f.ty("Int");
    let string_ty = f.ty("String");
    let bool_ty = f.ty("Bool");
    let run = f.callable("Probe", "run", DispatchSide::Class);
    f.assert_binding_expectation(run, "number", binding().current(known(int_ty)));
    f.assert_binding_expectation(run, "text", binding().current(known(string_ty)));
    f.assert_binding_expectation(run, "flag", binding().current(known(bool_ty)));
}

/// S08: generic result structure survives immediate destructuring.
#[test]
fn generic_pair_result_can_be_destructured_without_losing_components() {
    let f = Fixture::new(
        r#"
class Probe {
  Self.pair<A, B>(_ first: A, _ second: B) -> (A, B) {
    (first, second)
  }

  Self.run() -> Unit {
    let (number, text) = Probe.pair(1, "hello")
  }
}
"#,
    );
    let int_ty = f.ty("Int");
    let string_ty = f.ty("String");
    let run = f.callable("Probe", "run", DispatchSide::Class);
    f.assert_binding_expectation(run, "number", binding().current(known(int_ty)));
    f.assert_binding_expectation(run, "text", binding().current(known(string_ty)));
}

/// S03: nested records retain independent source fields.
#[test]
fn nested_record_literal_retains_field_structure() {
    let f = Fixture::new(
        r#"
class Probe {
  Self.run() -> Unit {
    let value = {user: {name: "A"}, count: 2}
  }
}
"#,
    );
    let run = f.callable("Probe", "run", DispatchSide::Class);
    f.assert_record(f.binding(run, "value").current.ty().expect("record type"));
    f.assert_no_error_diagnostics();
}

/// S04: collection element joins remain a union at nested depth.
#[test]
fn nested_heterogeneous_collection_does_not_widen_to_object() {
    let f = Fixture::new(
        r#"
class Probe {
  Self.run() -> Unit {
    let values = [[1], ["hello"]]
  }
}
"#,
    );
    let run = f.callable("Probe", "run", DispatchSide::Class);
    let values = f.binding(run, "values").current.ty().expect("nested list type");
    assert!(
        !matches!(f.analysis.snapshot.store.get(values), telos_semantic::types::store::TypeData::Nominal { declaration } if declaration.name.as_ref() == "Object")
    );
}

/// COMPOSED: collection rest capture must preserve head precision and product structure.
#[test]
fn collection_and_destructure_facts_preserve_element_shapes() {
    let f = Fixture::new(
        r#"
class Probe {
  Self.run() -> { first: Int, remaining: List<Int> } {
    let source = [1, 2, 3]
    let [head, *tail] = source
    let pair = (head, tail)
    let record = {first: head, remaining: tail}
    record
  }
}
"#,
    );
    let int_ty = f.ty("Int");
    let run = f.callable("Probe", "run", DispatchSide::Class);
    let tail = f.binding(run, "tail").current.ty().expect("rest binding type");

    f.assert_binding_established(run, "head", int_ty);
    assert!(!f.binding(run, "tail").current.is_dynamic(), "rest capture must retain structural knowledge");
    f.assert_tuple_types(f.binding(run, "pair").current.ty().expect("pair type"), &[int_ty, tail]);
    f.assert_record(f.binding(run, "record").current.ty().expect("record type"));
}

/// LAW: a list pattern over an `Array` or `Vector` binds the element type and
/// the fresh `List<T>` the pattern builds for `*rest`.
#[test]
fn list_pattern_over_each_sequence_family_preserves_owner_on_rest() {
    let f = Fixture::new(
        r#"
class Probe {
  Self.run(_ array: Array<Int>, _ list: List<Int>) -> Unit {
    let [arrayHead, *arrayTail] = array
    let [listHead, *listTail] = list
    let [literalHead, *literalTail] = [1, 2, 3]
  }
}
"#,
    );
    let int_ty = f.ty("Int");
    let run = f.callable("Probe", "run", DispatchSide::Class);
    let array_of_int = crate::semantic::support::applied("Array", [crate::semantic::support::nominal("Int")]);
    let list_of_int = crate::semantic::support::applied("List", [crate::semantic::support::nominal("Int")]);
    for (head, tail, expected_tail) in [
        ("arrayHead", "arrayTail", array_of_int.clone()),
        ("listHead", "listTail", list_of_int),
        ("literalHead", "literalTail", array_of_int),
    ] {
        assert_eq!(f.binding(run, head).current.ty(), Some(int_ty), "{head}");
        f.assert_type(f.binding(run, tail).current.ty().expect("rest binding type"), expected_tail);
    }
    f.assert_no_error_diagnostics();
}

#[test]
fn declaration_pattern_rejects_refutable_char_literals() {
    let f = Fixture::new(
        r#"
class Probe {
  Self.run(c: Char, pair: (Char, Int), values: List<Char>, record: { key: Char }) -> Unit {
    let 'a' = c
    let ('a', x) = pair
    let ['a', *rest] = values
    let { key: 'a' } = record
  }
}
"#,
    );
    assert_eq!(f.diagnostics(telos_semantic::diagnostic::DiagnosticCode::DeclarationPatternRefutable).len(), 4);
}

#[test]
fn sequence_pattern_propagates_impossible_overlong_vector_arm() {
    let f = Fixture::new(
        r#"
class Probe {
  Self.run(_ v: Vector<Int, 2>) -> Int {
    match v {
      [a, b, c] => a + b + c
      _ => 0
    }
  }
}
"#,
    );
    assert!(
        !f.diagnostics(telos_semantic::diagnostic::DiagnosticCode::MatchUnreachableArm).is_empty(),
        "over-long Vector<Int, 2> sequence pattern should propagate impossible into coverage"
    );
}

#[test]
fn matches_type_test_or_type_name_prefers_type_union_parens_over_binding_not_allowed() {
    let f = Fixture::new(
        r#"
class Probe {
  Self.run(_ value: Any) -> Bool {
    value matches n is Int | String
  }
}
"#,
    );
    assert_eq!(
        f.diagnostics(telos_semantic::diagnostic::DiagnosticCode::PatternTypeUnionParens).len(),
        1,
        "expected pattern.type-union-parens diagnostic"
    );
    assert!(
        f.diagnostics(telos_semantic::diagnostic::DiagnosticCode::MatchesBindingNotAllowed).is_empty(),
        "should not emit matches.binding-not-allowed ahead of pattern.type-union-parens"
    );
}
