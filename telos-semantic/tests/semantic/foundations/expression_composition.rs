use crate::semantic::support::Fixture;
use telos_semantic::checker::analysis::AnalysisStatus;
use telos_semantic::checker::causal::CausalInvalidity;
use telos_semantic::diagnostic::DiagnosticCode;
use telos_semantic::field_key::FieldKey;
use telos_semantic::identity::DispatchSide;
use telos_semantic::types::evidence::{EvidenceStatus, TypeKnowledge, UnknownReason};
use telos_semantic::types::row::{AnonymousRecordRemainder, RecordRowTail};
use telos_semantic::types::store::TypeData;

#[test]
fn invalid_initializer_expression_contains_its_own_cause() {
    let fixture = Fixture::new(
        r#"
class CellNum {
  init Self() {}
}

class Probe {
  Self.run() -> Unit {
    let x: Int = CellNum()
  }
}
"#,
    );
    let run = fixture.callable("Probe", "run", DispatchSide::Class);
    let initializer = fixture.expression(run, "CellNum()");
    let AnalysisStatus::Invalid(cause) = initializer.status else {
        panic!("initializer mismatch must own Invalid status: {initializer:#?}");
    };
    assert!(initializer.causal_invalidity.contains(cause));
}

#[test]
fn list_unknown_element_does_not_disappear() {
    let fixture = Fixture::new(
        r#"
class Probe {
  Self.run() -> Unit {
    let xs: List<Int> = [1, missing]
  }
}
"#,
    );
    let run = fixture.callable("Probe", "run", DispatchSide::Class);
    let expected = TypeKnowledge::Unknown(UnknownReason::UnresolvedName("missing".into()));
    assert_eq!(fixture.expression(run, "[1, missing]").knowledge, expected);
    assert_eq!(fixture.binding(run, "xs").current, expected);
}

#[test]
fn assumed_list_element_weakens_aggregate() {
    let fixture = Fixture::new(
        r#"
class Probe {
  Self.run(_ value: Int) -> Unit {
    let xs: List<Int> = [1, value]
  }
}
"#,
    );
    let run = fixture.callable("Probe", "run", DispatchSide::Class);
    assert_eq!(fixture.binding(run, "xs").current.status(), Some(EvidenceStatus::Assumed));
}

#[test]
fn map_unknown_key_and_value_do_not_disappear() {
    let value_fixture = Fixture::new(
        r#"
class Probe {
  Self.run() -> Unit {
    let values = Map { key: missing }
  }
}
"#,
    );
    let run = value_fixture.callable("Probe", "run", DispatchSide::Class);
    assert_eq!(
        value_fixture.expression(run, "Map { key: missing }").knowledge,
        TypeKnowledge::Unknown(UnknownReason::UnresolvedName("missing".into()))
    );

    let key_fixture = Fixture::new(
        r#"
class Probe {
  Self.run() -> Unit {
    let values = Map { [missing]: 1 }
  }
}
"#,
    );
    let run = key_fixture.callable("Probe", "run", DispatchSide::Class);
    assert_eq!(
        key_fixture.expression(run, "Map { [missing]: 1 }").knowledge,
        TypeKnowledge::Unknown(UnknownReason::UnresolvedName("missing".into()))
    );
}

#[test]
fn assumed_map_value_weakens_map_evidence() {
    let fixture = Fixture::new(
        r#"
class Probe {
  Self.run(_ value: Int) -> Unit {
    let values = Map { key: value }
  }
}
"#,
    );
    let run = fixture.callable("Probe", "run", DispatchSide::Class);
    assert_eq!(fixture.expression(run, "Map { key: value }").knowledge.status(), Some(EvidenceStatus::Assumed));
}

#[test]
fn explicit_map_literal_requires_the_canonical_universe_head() {
    let canonical = Fixture::new(
        r#"
class Probe {
  Self.run() -> Unit {
    let values = Map<String, Int> { key: 1 }
    let empty: Map<String, Int> = Map {}
  }
}
"#,
    );
    let run = canonical.callable("Probe", "run", DispatchSide::Class);
    assert_eq!(
        canonical.expression(run, "Map<String, Int> { key: 1 }").knowledge.status(),
        Some(EvidenceStatus::Established)
    );
    assert_eq!(canonical.expression(run, "Map {}").knowledge.status(), Some(EvidenceStatus::Assumed));
    canonical.assert_no_error_diagnostics();

    let shadowed_value = Fixture::new(
        r#"
class Probe {
  Self.run() -> Unit {
    let Map = 1
    let values = Map { key: 1 }
  }
}
"#,
    );
    let run = shadowed_value.callable("Probe", "run", DispatchSide::Class);
    assert!(matches!(
        shadowed_value.expression(run, "Map { key: 1 }").knowledge,
        TypeKnowledge::Unknown(UnknownReason::SuppressedByInvalidCause)
    ));
    assert_eq!(shadowed_value.diagnostics(DiagnosticCode::AnnotationUnresolved).len(), 1);

    let shadowed_declaration = Fixture::new(
        r#"
class Map {}

class Probe {
  Self.run() -> Unit {
    let values = Map { key: 1 }
  }
}
"#,
    );
    let run = shadowed_declaration.callable("Probe", "run", DispatchSide::Class);
    assert!(matches!(
        shadowed_declaration.expression(run, "Map { key: 1 }").knowledge,
        TypeKnowledge::Unknown(UnknownReason::SuppressedByInvalidCause)
    ));
    assert_eq!(shadowed_declaration.diagnostics(DiagnosticCode::AnnotationUnresolved).len(), 1);
}

#[test]
fn map_literal_specialization_uses_entry_and_context_evidence_without_defaulting_empty_maps() {
    let fixture = Fixture::new(
        r#"
class Probe {
  Self.run() -> Unit {
    let explicit = Map<String, Int> { ["key"]: 1 }
    let inferred = Map { [1]: "value" }
    let symbol_key = Map { key: 1 }
    let source = Map { key: 1 }
    let expanded = Map { **source }
    let contextual: Map<Int, String> = Map { [1]: "context" }
    let empty = Map {}
  }
}
"#,
    );
    let run = fixture.callable("Probe", "run", DispatchSide::Class);

    for (name, expected) in [
        ("explicit", "Map<String, Int>"),
        ("inferred", "Map<Int, String>"),
        ("symbol_key", "Map<Symbol, Int>"),
        ("source", "Map<Symbol, Int>"),
        ("expanded", "Map<Symbol, Int>"),
        ("contextual", "Map<Int, String>"),
    ] {
        let ty = fixture
            .binding(run, name)
            .current
            .ty()
            .unwrap_or_else(|| panic!("{name} should have a Map type"));
        assert_eq!(fixture.analysis.snapshot.store.format_type(ty), expected, "unexpected {name} type");
    }

    assert_eq!(
        fixture.expression(run, "Map {}").knowledge,
        TypeKnowledge::Unknown(UnknownReason::NoTypeEvidence),
        "an uncontextualized empty Map must remain underconstrained rather than defaulting its arguments"
    );
    fixture.assert_no_error_diagnostics();
}

#[test]
fn record_literal_computed_keys_project_literals_and_type_dynamic_tails() {
    let fixture = Fixture::new(
        r#"
class Probe {
  Self.run(_ key: String, _ second: Symbol, _ value: Int, _ flag: Bool) -> Unit {
    let literal = { ["name"]: "A", [42]: 1, [true]: false, [#token]: 2 }
    let dynamic = { [key]: value }
    let joined = { [key]: value, [second]: flag }
  }
}
"#,
    );
    let run = fixture.callable("Probe", "run", DispatchSide::Class);

    let literal_ty = fixture.binding(run, "literal").current.ty().expect("literal Record type");
    let TypeData::Record(literal_row_id) = fixture.analysis.snapshot.store.get(literal_ty) else {
        panic!("computed literals should form a Record type")
    };
    let literal_row = fixture.analysis.snapshot.store.record_row(*literal_row_id);
    assert_eq!(literal_row.tail, RecordRowTail::Closed);
    assert_eq!(
        literal_row.fields.iter().map(|field| field.key.clone()).collect::<Vec<_>>(),
        vec![
            FieldKey::symbol("token"),
            FieldKey::string("name"),
            FieldKey::int(42.into()),
            FieldKey::bool(true)
        ]
    );

    let dynamic_ty = fixture.binding(run, "dynamic").current.ty().expect("dynamic Record type");
    let TypeData::Record(dynamic_row_id) = fixture.analysis.snapshot.store.get(dynamic_ty) else {
        panic!("dynamic key should form a Record type with an anonymous tail")
    };
    let dynamic_row = fixture.analysis.snapshot.store.record_row(*dynamic_row_id);
    assert!(dynamic_row.fields.is_empty());
    assert_eq!(
        dynamic_row.tail,
        RecordRowTail::Anonymous(AnonymousRecordRemainder::Typed {
            key_type: fixture.ty("String"),
            value_type: fixture.ty("Int"),
        })
    );

    let joined_ty = fixture.binding(run, "joined").current.ty().expect("joined Record type");
    let TypeData::Record(joined_row_id) = fixture.analysis.snapshot.store.get(joined_ty) else {
        panic!("multiple dynamic keys should form a Record type")
    };
    let joined_row = fixture.analysis.snapshot.store.record_row(*joined_row_id);
    let RecordRowTail::Anonymous(AnonymousRecordRemainder::Typed { key_type, value_type }) = joined_row.tail else {
        panic!("joined dynamic keys should retain typed key and value domains")
    };
    let TypeData::Union(key_members) = fixture.analysis.snapshot.store.get(key_type) else {
        panic!("String and Symbol key domains should join to a union")
    };
    assert!(key_members.contains(&fixture.ty("String")));
    assert!(key_members.contains(&fixture.ty("Symbol")));
    let TypeData::Union(value_members) = fixture.analysis.snapshot.store.get(value_type) else {
        panic!("Int and Bool value domains should join to a union")
    };
    assert!(value_members.contains(&fixture.ty("Int")));
    assert!(value_members.contains(&fixture.ty("Bool")));
    assert!(fixture.diagnostics(DiagnosticCode::RecordInvalidFieldKey).is_empty());
}

#[test]
fn record_literal_rejects_computed_keys_outside_field_key() {
    let fixture = Fixture::new(
        r#"
class Probe {
  Self.run() -> Unit {
    let invalid = { [1.0]: 2 }
  }
}
"#,
    );
    assert_eq!(fixture.diagnostics(DiagnosticCode::RecordInvalidFieldKey).len(), 1);
}

#[test]
fn record_initializer_for_canonical_map_annotation_suggests_explicit_map_head() {
    let fixture = Fixture::new(
        r#"
class Probe {
  Self.run() -> Unit {
    let associations: Map<String, Int> = { key: 1 }
  }
}
"#,
    );
    let diagnostics = fixture.diagnostics(DiagnosticCode::BindingInitializerMismatch);
    assert_eq!(diagnostics.len(), 1);
    assert!(diagnostics[0].helps.iter().any(|help| help.contains("Map { ... }")), "{:#?}", diagnostics[0]);
    fixture.assert_no_diagnostic(DiagnosticCode::AnnotationUnresolved);
}

#[test]
fn tuple_and_record_members_preserve_unknown_and_assumed_state() {
    let unknown = Fixture::new(
        r#"
class Probe {
  Self.run() -> Unit {
    let pair = (1, missing)
    let record = {field: missing}
  }
}
"#,
    );
    let run = unknown.callable("Probe", "run", DispatchSide::Class);
    let expected = TypeKnowledge::Unknown(UnknownReason::UnresolvedName("missing".into()));
    assert_eq!(unknown.expression(run, "(1, missing)").knowledge, expected);
    assert_eq!(unknown.expression(run, "{field: missing}").knowledge, expected);

    let assumed = Fixture::new(
        r#"
class Probe {
  Self.run(_ value: Int) -> Unit {
    let pair = (1, value)
    let record = {field: value}
  }
}
"#,
    );
    let run = assumed.callable("Probe", "run", DispatchSide::Class);
    assert_eq!(assumed.expression(run, "(1, value)").knowledge.status(), Some(EvidenceStatus::Assumed));
    assert_eq!(assumed.expression(run, "{field: value}").knowledge.status(), Some(EvidenceStatus::Assumed));
}

#[test]
fn tuple_pattern_preserves_unknown_source_reason() {
    let fixture = Fixture::new(
        r#"
class Probe {
  Self.run() -> Unit {
    let (left, right) = missing
  }
}
"#,
    );
    let run = fixture.callable("Probe", "run", DispatchSide::Class);
    let expected = TypeKnowledge::Unknown(UnknownReason::UnresolvedName("missing".into()));
    assert_eq!(fixture.binding(run, "left").current, expected);
    assert_eq!(fixture.binding(run, "right").current, expected);
}

#[test]
fn tuple_pattern_preserves_causal_invalidity_without_suppressing_known_components() {
    let fixture = Fixture::new(
        r#"
class Probe {
  Self.run() -> Unit {
    let pair: Int = (1, 2)
    let (left, right) = pair
  }
}
"#,
    );
    let run = fixture.callable("Probe", "run", DispatchSide::Class);
    let left = fixture.binding(run, "left");
    let right = fixture.binding(run, "right");
    assert_eq!(left.current.ty(), Some(fixture.ty("Int")));
    assert_eq!(right.current.ty(), Some(fixture.ty("Int")));
    assert!(!matches!(left.causal_invalidity, CausalInvalidity::Clean));
    assert!(!matches!(right.causal_invalidity, CausalInvalidity::Clean));
    assert!(!matches!(left.current, TypeKnowledge::Unknown(_)));
    assert!(!matches!(right.current, TypeKnowledge::Unknown(_)));
}

#[test]
fn exact_expansions_contribute_to_aggregate_shapes() {
    let fixture = Fixture::new(
        r#"
class Probe {
  Self.run() -> Unit {
    let values: List<Int> = [1, 2]
    let list: List<Int> = [*values, 3]
    let tuple_values = (1, 2)
    let tuple = (*tuple_values, 3)
    let mapping = Map { base: 1 }
    let map = Map { **mapping, key: 2 }
    let source = {base: 1}
    let record = {**source, name: 2}
  }
}

"#,
    );
    let run = fixture.callable("Probe", "run", DispatchSide::Class);
    assert!(fixture.binding(run, "list").current.ty().is_some());
    assert!(fixture.binding(run, "tuple").current.ty().is_some());
    assert!(fixture.binding(run, "map").current.ty().is_some());
    assert!(fixture.binding(run, "record").current.ty().is_some());
}

#[test]
fn expected_record_field_guides_nested_empty_collection() {
    let fixture = Fixture::new(
        r#"
class Probe {
  Self.run() -> Unit {
    let result: { values: List<Int> } = {values: []}
  }
}
"#,
    );
    let run = fixture.callable("Probe", "run", DispatchSide::Class);
    let result = fixture.binding(run, "result").current.ty().expect("record result");
    let TypeData::Record(row_id) = fixture.analysis.snapshot.store.get(result) else {
        panic!("expected Record result");
    };
    let values = fixture
        .analysis
        .snapshot
        .store
        .record_row(*row_id)
        .find_field(&telos_semantic::field_key::FieldKey::symbol("values"))
        .expect("values field");
    assert_eq!(fixture.analysis.snapshot.store.format_type(values), "List<Int>");
}

#[test]
fn open_record_expansion_preserves_tail_and_allows_disjoint_extension() {
    let fixture = Fixture::new(
        r#"
class Probe {
  Self.spread<**R>(_ value: { known: Int, **R }) -> { known: Int, extra: Bool, **R } where R: RecordFields {
    let result = { **value, extra: true }
    result
  }
}
"#,
    );
    let spread = fixture.callable("Probe", "spread", DispatchSide::Class);
    let result = fixture.binding(spread, "result").current.ty().expect("expanded record result");
    let TypeData::Record(row_id) = fixture.analysis.snapshot.store.get(result) else {
        panic!("expected Record result");
    };
    let row = fixture.analysis.snapshot.store.record_row(*row_id);
    assert!(matches!(row.tail, RecordRowTail::Parameter(_)));
    assert_eq!(
        row.fields
            .iter()
            .map(|field| field.key.as_symbol().expect("symbol row field"))
            .collect::<Vec<_>>(),
        vec!["extra", "known"]
    );
}

#[test]
fn concrete_record_annotation_proves_open_extension_disjointness() {
    let fixture = Fixture::new(
        r#"
class Probe {
  Self.extend<**R>(_ value: { known: Int, **R }) -> Unit where R: RecordFields {
    let result: { known: Int, extra: Bool, **R } = { **value, extra: true }
  }
}
"#,
    );
    let extend = fixture.callable("Probe", "extend", DispatchSide::Class);
    let result = fixture.binding(extend, "result").current.clone();

    assert!(result.ty().is_some(), "concrete Record annotation should prove extension: {result:#?}");
    assert!(fixture.diagnostics(DiagnosticCode::RecordRowLacksUnproven).is_empty());
}

#[test]
fn open_record_extension_requires_proven_tail_absence() {
    let fixture = Fixture::new(
        r#"
class Probe {
  Self.extend<**R>(_ value: { known: Int, **R }) -> Unit where R: RecordFields {
    let result = { **value, extra: true }
  }
}
"#,
    );
    let extend = fixture.callable("Probe", "extend", DispatchSide::Class);
    let literal = fixture.expression(extend, "{ **value, extra: true }");

    assert!(literal.knowledge.ty().is_none(), "unproved extension must not publish a type: {literal:#?}");
    assert!(
        matches!(literal.status, AnalysisStatus::Invalid(_)),
        "unproved extension must be invalid: {literal:#?}"
    );
    fixture.assert_diagnostic(DiagnosticCode::RecordRowLacksUnproven, 1);
    let diagnostic = fixture
        .diagnostics(DiagnosticCode::RecordRowLacksUnproven)
        .into_iter()
        .next()
        .expect("unproven row lack diagnostic");
    assert!(diagnostic.message.contains("extra"));
    assert!(!diagnostic.message.contains("RecordRowVarId"));
}

#[test]
fn duplicate_record_literal_field_has_explicit_diagnostic() {
    let fixture = Fixture::new(
        r#"
class Probe {
  Self.run() -> Unit {
    let result = { known: 1, known: 2 }
  }
}
"#,
    );
    let run = fixture.callable("Probe", "run", DispatchSide::Class);
    let literal = fixture.expression(run, "{ known: 1, known: 2 }");

    assert!(literal.knowledge.ty().is_none());
    assert!(
        matches!(literal.status, AnalysisStatus::Invalid(_)),
        "duplicate literal must be invalid: {literal:#?}"
    );
    fixture.assert_diagnostic(DiagnosticCode::RecordDuplicateField, 1);
}

#[test]
fn duplicate_record_literal_field_from_expansion_has_explicit_diagnostic() {
    let fixture = Fixture::new(
        r#"
class Probe {
  Self.run() -> Unit {
    let source = { known: 1 }
    let result = { **source, known: 2 }
  }
}
"#,
    );
    let run = fixture.callable("Probe", "run", DispatchSide::Class);
    let literal = fixture.expression(run, "{ **source, known: 2 }");

    assert!(literal.knowledge.ty().is_none());
    assert!(
        matches!(literal.status, AnalysisStatus::Invalid(_)),
        "expanded duplicate must be invalid: {literal:#?}"
    );
    fixture.assert_diagnostic(DiagnosticCode::RecordDuplicateField, 1);
}

#[test]
fn incompatible_open_record_expansions_have_explicit_diagnostic() {
    let fixture = Fixture::new(
        r#"
class Probe {
  Self.merge<R: RecordFields, S: RecordFields>(
      _ left: { left: Int, **R },
      _ right: { right: Int, **S }
  ) -> Dynamic {
    let result = { **left, **right }
  }
}
"#,
    );
    let merge = fixture.callable("Probe", "merge", DispatchSide::Class);
    let literal = fixture.expression(merge, "{ **left, **right }");

    assert!(literal.knowledge.ty().is_none());
    assert!(
        matches!(literal.status, AnalysisStatus::Invalid(_)),
        "incompatible open tails must be invalid: {literal:#?}"
    );
    fixture.assert_diagnostic(DiagnosticCode::RecordRowInferenceConflict, 1);
}

#[test]
fn map_expansion_does_not_fabricate_record_row() {
    let fixture = Fixture::new(
        r#"
class Probe {
  Self.run() -> Unit {
    let source = Map { base: 1 }
    let result = { **source, name: 2 }
  }
}
"#,
    );
    let run = fixture.callable("Probe", "run", DispatchSide::Class);
    let source = fixture.binding(run, "source").current.ty().expect("spread source must have a Map type");
    assert_eq!(fixture.analysis.snapshot.store.format_type(source), "Map<Symbol, Int>");

    let literal = fixture.expression(run, "{ **source, name: 2 }");
    assert!(literal.knowledge.ty().is_none(), "Map spread must not publish a record type: {literal:#?}");
    assert!(
        matches!(literal.status, AnalysisStatus::Invalid(_)),
        "Map spread into a Record must be invalid: {literal:#?}"
    );
    assert!(matches!(fixture.binding(run, "result").current, TypeKnowledge::Unknown(_)));
    fixture.assert_diagnostic(DiagnosticCode::RecordSpreadSourceUnsupported, 1);
}

#[test]
fn assumed_expansion_weakens_aggregate() {
    let fixture = Fixture::new(
        r#"
class Probe {
  Self.run(_ value: Int) -> Unit {
    let values: List<Int> = [value]
    let list: List<Int> = [*values, 1]
  }
}
"#,
    );
    let run = fixture.callable("Probe", "run", DispatchSide::Class);
    assert_eq!(fixture.binding(run, "list").current.status(), Some(EvidenceStatus::Assumed));
}

#[test]
fn unknown_expansions_do_not_disappear() {
    let fixture = Fixture::new(
        r#"
class Probe {
  Self.run() -> Unit {
    let list: List<Int> = [*missing, 1]
    let tuple = (*missing, 1)
    let map = Map { **missing, key: 1 }
    let record = {**missing, key: 1}
  }
}
"#,
    );
    let run = fixture.callable("Probe", "run", DispatchSide::Class);
    let expected = TypeKnowledge::Unknown(UnknownReason::UnresolvedName("missing".into()));
    for expression in ["[*missing, 1]", "(*missing, 1)", "Map { **missing, key: 1 }", "{**missing, key: 1}"] {
        assert_eq!(fixture.expression(run, expression).knowledge, expected, "{expression}");
    }
}

#[test]
fn for_loop_preserves_iterable_unknown_reason() {
    let fixture = Fixture::new(
        r#"
class Probe {
  Self.run() -> Unit {
    for value in missing {
      let copy = value
    }
  }
}
"#,
    );
    let run = fixture.callable("Probe", "run", DispatchSide::Class);
    let values = fixture.bindings_named(run, "value");
    assert!(!values.is_empty());
    assert_eq!(values[0].current, TypeKnowledge::Unknown(UnknownReason::UnresolvedName("missing".into())));
}

#[test]
fn invalid_known_dependency_remains_analyzable_with_causal_state() {
    let fixture = Fixture::new(
        r#"
class CellNum {
  init Self() {}
  value() -> Int { 1 }
}

class Probe {
  Self.run(_ assumed: Int) -> Unit {
    let bad: Int = CellNum()
    let known = bad.value()
    let list: List<Int> = [1, assumed]
    let unresolved: List<Int> = [1, missing]
  }
}
"#,
    );
    fixture.assert_expression_product_invariants();
    let run = fixture.callable("Probe", "run", DispatchSide::Class);
    let known = fixture.expression(run, "bad.value()");
    assert!(matches!(known.status, AnalysisStatus::Ready));
    assert!(!matches!(known.causal_invalidity, CausalInvalidity::Clean));
}

#[test]
fn dynamic_element_sequence_literal_publishes_any_without_erasure() {
    let fixture = Fixture::new(
        r#"
class Adder {
  add(_ a: Int, _ b: Int, _ c: Int) -> Int = a + b + c
}

class Probe {
  Self.run() -> Unit {
    let args = [1, 2, 3]
    let values = ["kept", Adder().add(*args)]
  }
}
"#,
    );
    fixture.assert_expression_product_invariants();
    let run = fixture.callable("Probe", "run", DispatchSide::Class);
    assert_eq!(run.sequence_literals.len(), 2, "both array literals must stage lowering specs");
    let values = fixture.bindings_named(run, "values");
    assert_eq!(values.len(), 1);
    let ty = values[0].current.ty().expect("values should type as Array<Any>");
    assert_eq!(fixture.analysis.snapshot.store.format_type(ty), "Array<Any>");
}

#[test]
fn stable_tuple_exact_symbol_labels_distinguish_selector_slots() {
    let fixture = Fixture::new(
        r#"
class Probe {
  Self.run() -> Unit {
    let value = (#move(_): 1, #move(_,to): "two", [#[_]]: true, [#[_]=(_)]: 3)
  }
}
"#,
    );
    let run = fixture.callable("Probe", "run", DispatchSide::Class);
    let store = &fixture.analysis.snapshot.store;
    let ty = fixture.binding(run, "value").current.ty().expect("checked Tuple");
    let shape = store.tuple_shape(ty).expect("Tuple shape");
    assert!(shape.is_closed());
    assert!(shape.positional_fixed.is_empty());
    assert_eq!(
        shape.labeled_fixed.iter().map(|entry| entry.label.as_deref()).collect::<Vec<_>>(),
        vec![Some("move(_)"), Some("move(_,to)"), Some("[_]"), Some("[_]=(_)")]
    );
    fixture.assert_no_internal_incidents();
}

#[test]
fn stable_tuple_static_symbol_constant_keys_are_exact_and_shadowing_stays_runtime() {
    use telos_semantic::checker::analysis::SemanticDependency;
    use telos_semantic::static_constant::StaticConstantId;
    use telos_semantic::types::store::AnonymousTupleRemainder as R;

    let fixture = Fixture::new(
        r#"
const key: Symbol = #token
const alias: Symbol = key

class Probe {
  Self.exact() -> Unit {
    let direct = ([key]: 1,)
    let throughAlias = ([alias]: 2,)
  }

  Self.shadow(_ key: Symbol) -> Unit {
    let runtime = ([key]: 3,)
  }
}
"#,
    );
    let exact = fixture.callable("Probe", "exact", DispatchSide::Class);
    let direct = fixture
        .analysis
        .snapshot
        .store
        .tuple_shape(fixture.binding(exact, "direct").current.ty().expect("direct Tuple"))
        .expect("direct Tuple shape");
    let aliased = fixture
        .analysis
        .snapshot
        .store
        .tuple_shape(fixture.binding(exact, "throughAlias").current.ty().expect("aliased Tuple"))
        .expect("aliased Tuple shape");
    assert!(direct.is_closed());
    assert!(aliased.is_closed());
    assert_eq!(direct.labeled_fixed[0].label.as_deref(), Some("token"));
    assert_eq!(aliased.labeled_fixed[0].label.as_deref(), Some("token"));
    let module = exact.callable.module().clone();
    for name in ["key", "alias"] {
        assert!(
            exact
                .semantic_dependencies
                .iter()
                .any(|dependency| { matches!(dependency, SemanticDependency::StaticConstant(id) if id == &StaticConstantId::new(module.clone(), name)) }),
            "body must retain the exact StaticConstant dependency for `{name}`"
        );
    }

    let shadow = fixture.callable("Probe", "shadow", DispatchSide::Class);
    let runtime = fixture
        .analysis
        .snapshot
        .store
        .tuple_shape(fixture.binding(shadow, "runtime").current.ty().expect("runtime Tuple"))
        .expect("runtime Tuple shape");
    assert!(runtime.labeled_fixed.is_empty());
    assert_eq!(runtime.labeled_tail, R::Typed(fixture.ty("Int")));
    fixture.assert_no_internal_incidents();
}

#[test]
fn stable_tuple_runtime_symbol_key_and_expansion_preserve_prefix_bounds() {
    use telos_semantic::types::store::AnonymousTupleRemainder as R;
    let fixture = Fixture::new(
        r#"
class Probe {
  Self.run(_ key: Symbol, _ xs: (*: String), _ fields: (**: Bool)) -> Unit {
    let before = (1, *xs, name: "s", [key]: true)
    let after = (*xs, 1, [key]: true, name: "s")
    let expanded = (**fields, name: "s")
    let empty = (***(), name: "s")
    let both = (1, name: "s")
    let positional = (*both,)
    let labeled = (**both,)
  }
}
"#,
    );
    let run = fixture.callable("Probe", "run", DispatchSide::Class);
    let store = &fixture.analysis.snapshot.store;
    let shape = |name| {
        store
            .tuple_shape(fixture.binding(run, name).current.ty().expect("checked Tuple"))
            .expect("Tuple shape")
    };
    let before = shape("before");
    assert_eq!(before.positional_fixed.len(), 1);
    assert_eq!(before.labeled_fixed[0].label.as_deref(), Some("name"));
    let R::Typed(string) = before.positional_tail else {
        panic!("expected String tail")
    };
    let R::Typed(boolean) = before.labeled_tail else {
        panic!("expected Bool tail")
    };
    let after = shape("after");
    assert!(after.positional_fixed.is_empty() && after.labeled_fixed.is_empty());
    let R::Typed(pos) = after.positional_tail else {
        panic!("expected positional tail")
    };
    let R::Typed(named) = after.labeled_tail else {
        panic!("expected labeled tail")
    };
    fixture.assert_union_members(pos, &[before.positional_fixed[0].ty, string]);
    fixture.assert_union_members(named, &[before.labeled_fixed[0].ty, boolean]);
    assert_eq!(shape("expanded").labeled_tail, after.labeled_tail);
    assert!(shape("empty").is_closed());
    assert_eq!(shape("empty").labeled_fixed.len(), 1);
    assert_eq!(shape("positional").positional_fixed.len(), 1);
    assert!(shape("positional").labeled_fixed.is_empty());
    assert!(shape("labeled").positional_fixed.is_empty());
    assert_eq!(shape("labeled").labeled_fixed.len(), 1);
    fixture.assert_no_internal_incidents();
}

#[test]
fn stable_tuple_invalid_and_duplicate_keys_never_publish_positional_shape() {
    let fixture = Fixture::new(
        r#"
class Probe {
  Self.run(_ key: Symbol) -> Unit {
    let invalid = ([42]: 1,)
    let duplicate = (#move(_): 1, [#move(_)]: 2)
    let widenedDuplicate = (name: 1, [key]: true, name: 2)
  }
}
"#,
    );
    let run = fixture.callable("Probe", "run", DispatchSide::Class);
    for name in ["invalid", "duplicate", "widenedDuplicate"] {
        assert!(fixture.binding(run, name).current.ty().is_none(), "{name} must have no published Tuple type");
    }
    fixture.assert_diagnostic(DiagnosticCode::TupleInvalidLabel, 1);
    fixture.assert_diagnostic(DiagnosticCode::TupleDuplicateLabel, 2);
    fixture.assert_no_internal_incidents();
}

#[test]
fn stable_tuple_unordered_expansions_cannot_forge_ordered_prefixes() {
    use telos_semantic::types::store::AnonymousTupleRemainder as R;
    let fixture = Fixture::new(
        r#"
class Probe {
  Self.run(_ row: {z: Int, a: Bool}, _ map: Map<Symbol, String>) -> Unit {
    let fromRecord = (**row, later: "s")
    let fromMap = (tag: 1, **map)
    let afterMap = (**map, tag: 1)
    let empty = (**{}, tag: 1)
    let duplicate = (z: 1, **row)
    let wrongMode = (***map,)
    let invalid = (**42,)
    let wrongKey = ([42]: 1,)
  }
}
"#,
    );
    let run = fixture.callable("Probe", "run", DispatchSide::Class);
    let store = &fixture.analysis.snapshot.store;
    let shape = |name| store.tuple_shape(fixture.binding(run, name).current.ty().expect("checked Tuple")).unwrap();
    let row = shape("fromRecord");
    assert!(row.labeled_fixed.is_empty() && row.positional_fixed.is_empty());
    let R::Typed(ty) = row.labeled_tail else { panic!("expected a bound") };
    fixture.assert_union_members(ty, &[fixture.ty("Int"), fixture.ty("Bool"), fixture.ty("String")]);
    let map = shape("fromMap");
    assert_eq!(map.labeled_fixed[0].label.as_deref(), Some("tag"));
    assert_eq!(map.labeled_tail, R::Typed(fixture.ty("String")));
    let after = shape("afterMap");
    assert!(after.labeled_fixed.is_empty());
    let R::Typed(ty) = after.labeled_tail else { panic!("expected tail") };
    fixture.assert_union_members(ty, &[fixture.ty("Int"), fixture.ty("String")]);
    assert!(shape("empty").is_closed());
    assert_eq!(shape("empty").labeled_fixed[0].label.as_deref(), Some("tag"));
    for text in ["(z: 1, **row)", "(***map,)", "(**42,)", "([42]: 1,)"] {
        let expr = fixture.expression(run, text);
        assert!(expr.knowledge.ty().is_none(), "{text}: {expr:#?}");
        assert!(matches!(expr.status, AnalysisStatus::Invalid(_)), "{text}: {expr:#?}");
    }
    fixture.assert_diagnostic(DiagnosticCode::TupleDuplicateLabel, 1);
    fixture.assert_diagnostic(DiagnosticCode::TupleInvalidConstruction, 2);
    fixture.assert_diagnostic(DiagnosticCode::TupleInvalidLabel, 1);
    fixture.assert_no_internal_incidents();
}

#[test]
fn stable_tuple_contextual_tail_expectation_requires_proven_coordinate() {
    let fixture = Fixture::new(
        r#"
class Probe {
  Self.run(_ key: Symbol, _ fields: (**: List<Int>)) -> Unit {
    let first: (**: List<Int>) = ([key]: [],)
    let next: (**: List<Int>) = (**fields, tail: [])
    let fixed: (name: List<Int>, **: List<Int>) = (name: [], [key]: [])
  }
}
"#,
    );
    let run = fixture.callable("Probe", "run", DispatchSide::Class);
    for name in ["first", "next", "fixed"] {
        assert!(fixture.binding(run, name).current.ty().is_some(), "{name}");
    }
    fixture.assert_no_error_diagnostics();
}

#[test]
fn stable_tuple_unknown_fixed_payload_preserves_later_contextual_coordinate() {
    let fixture = Fixture::new(
        r#"
class Probe {
  Self.run() -> Unit {
    let positional: (Int, Option<Int>) = (missing, Option::None)
    let labeled: (first: Int, next: Option<Int>) = (first: missing, next: Option::None)
  }
}
"#,
    );
    let run = fixture.callable("Probe", "run", DispatchSide::Class);
    assert_eq!(
        run.associated_resolutions.len(),
        2,
        "known scalar extent must preserve contextual singleton resolution"
    );
    for name in ["positional", "labeled"] {
        assert!(fixture.binding(run, name).current.ty().is_none(), "unknown payload must not be erased");
    }
    fixture.assert_no_internal_incidents();
}

#[test]
fn stable_tuple_g4_source_lookup_observation() {
    use telos_semantic::core_surface::tuple_calls::{TupleAtKeyOrigin, TupleAtSourceKey};
    use telos_semantic::types::tuple_calculus::{Observation, Presence};

    let fixture = Fixture::new(
        r#"
class Other {
  at(_ i: Int) -> Int { i }
}

class Probe {
  Self.run(_ t: (Any, String, last: Bool), _ index: Int) -> Unit {
    let first = t.at(0)
    let last = t.at(-1)
    let plus = t.at(+1)
    let miss = t.at(3)
    let huge = t.at(922337203685477580800)
    let runtime = t.at(index)
    let local = 0
    let runtimeLocal = t.at(local)
    let sameSelector = Other().at(0)
  }
}
"#,
    );
    let run = fixture.callable("Probe", "run", DispatchSide::Class);
    let store = &fixture.analysis.snapshot.store;
    for (syntax, expected, magnitude, presence, signed) in [
        ("t.at(0)", store.any(), "0", Presence::Guaranteed, false),
        ("t.at(-1)", fixture.ty("Bool"), "-1", Presence::Guaranteed, true),
        ("t.at(+1)", fixture.ty("String"), "1", Presence::Guaranteed, true),
        ("t.at(3)", store.never(), "3", Presence::Impossible, false),
        (
            "t.at(922337203685477580800)",
            store.never(),
            "922337203685477580800",
            Presence::Impossible,
            false,
        ),
    ] {
        let expression = fixture.expression(run, syntax);
        let observation = expression
            .tuple_at_source_observation
            .as_ref()
            .unwrap_or_else(|| panic!("missing checked source observation for {syntax}: {expression:#?}"));
        assert_eq!(observation.call(), expression.id);
        assert_eq!(observation.receiver_expression().owner, expression.id.owner);
        assert_eq!(observation.key_expression().owner, expression.id.owner);
        assert_eq!(
            run.expressions.get(&observation.receiver_expression()).unwrap().knowledge.ty(),
            Some(observation.receiver())
        );
        let TupleAtSourceKey::Exact { value, origin } = observation.key() else {
            panic!("{syntax} key was {:?}", observation.key())
        };
        assert_eq!(value.to_string(), magnitude);
        assert_eq!(matches!(origin, TupleAtKeyOrigin::SignedLiteral(_)), signed);
        let Some(Observation::Resolved(result)) = observation.result() else {
            panic!("{syntax} result was {:?}", observation.result())
        };
        assert_eq!(result.payload(), expected, "{syntax}");
        assert_eq!(result.presence(), presence);
        assert_eq!(result.receiver(), observation.receiver());
        assert_eq!(result.key(), &value.to_bigint());
        let (option, arguments) = store.applied_nominal_static_parts(result.result()).unwrap();
        assert_eq!(
            option,
            telos_semantic::core_surface::universe_declaration(telos_native_meta::UniverseKey::Option)
        );
        assert_eq!(arguments.as_slice(), [telos_semantic::types::store::StaticArgument::Term(expected)]);
    }
    for syntax in ["t.at(index)", "t.at(local)"] {
        let observation = fixture.expression(run, syntax).tuple_at_source_observation.as_ref().unwrap();
        assert_eq!(observation.key(), &TupleAtSourceKey::Runtime);
        assert!(observation.result().is_none());
    }
    assert!(fixture.expression(run, "Other().at(0)").tuple_at_source_observation.is_none());
    // The broad contract still applies to a runtime key. A static key in
    // the same nonterminal body must publish the exact checked result.
    let precise = fixture.expression(run, "t.at(-1)");
    let row = precise.tuple_at_source_observation.as_ref().unwrap();
    assert!(row.requires_executable_result());
    assert_eq!(precise.knowledge.ty(), row.recipe_types().map(|(_, result)| result));
    let broad = fixture.expression(run, "t.at(index)").knowledge.ty().unwrap();
    let (_, args) = store.applied_nominal_static_parts(broad).unwrap();
    assert_eq!(args.as_slice(), [telos_semantic::types::store::StaticArgument::Term(store.any())]);
    fixture.assert_no_internal_incidents();
}

#[test]
fn stable_tuple_g4_source_lookup_observation_revoked_on_invalid_context() {
    let fixture = Fixture::new(
        r#"
class Probe {
  Self.run() -> Unit {
    let t = (10, "text")
    let invalid: Int = t.at(0)
    let good = t.at(1)
  }
}
"#,
    );
    let run = fixture.callable("Probe", "run", DispatchSide::Class);
    let invalid = fixture.expression(run, "t.at(0)");
    assert!(!invalid.status.is_ready());
    assert!(invalid.tuple_at_source_observation.is_none());
    assert!(fixture.expression(run, "t.at(1)").tuple_at_source_observation.is_some());
}

#[test]
fn stable_tuple_g4_dependent_key_source_observation() {
    use telos_semantic::core_surface::tuple_calls::TupleAtSourceKey;
    use telos_semantic::types::type_member::{ProjectionSubject, TypeMemberArgument, TypeMemberDeclarationId, TypeMemberSelector};
    let fixture = Fixture::new(
        r#"
class Probe {
  Self.dependent<N: Int>(_ t: (Int, String)) -> Unit {
    let value = t.at(N)
  }
  Self.open<***Es>(_ t: Tuple<***Es>) -> Unit {
    let value = t.at(0)
  }
}
"#,
    );
    let snapshot = &fixture.analysis.snapshot;
    let store = &snapshot.store;
    for (name, syntax) in [("dependent", "t.at(N)"), ("open", "t.at(0)")] {
        let body = fixture.callable("Probe", name, DispatchSide::Class);
        let expression = fixture.expression(body, syntax);
        let observation = expression
            .tuple_at_source_observation
            .as_ref()
            .unwrap_or_else(|| panic!("missing {name}: {expression:#?}"));
        let symbolic = observation.symbolic_result().expect("dependent At projection candidate");
        match (name, observation.key()) {
            ("dependent", TupleAtSourceKey::Dependent(term)) => assert_eq!(*term, symbolic.key_term()),
            ("open", TupleAtSourceKey::Exact { value, .. }) => {
                assert_eq!(store.exact_int_value(symbolic.key_term()).as_ref(), Some(value));
                assert!(matches!(
                    observation.result(),
                    Some(telos_semantic::types::tuple_calculus::Observation::Symbolic)
                ));
            }
            _ => panic!("unexpected key {:?}", observation.key()),
        }
        let TypeData::TypeMemberProjection(projection) = store.get(symbolic.payload()) else {
            panic!("expected At projection")
        };
        let member = TypeMemberDeclarationId::new(
            telos_semantic::core_surface::universe_declaration(telos_native_meta::UniverseKey::Tuple),
            TypeMemberSelector::subscript(),
        );
        assert_eq!(projection.source_declaration.as_ref(), Some(&member));
        assert_eq!(projection.subject, ProjectionSubject::Type(observation.receiver()));
        assert_eq!(projection.arguments.as_ref(), [TypeMemberArgument::Type(symbolic.key_term())]);
        let (origin, args) = store.applied_nominal_static_parts(symbolic.result()).unwrap();
        assert_eq!(
            origin,
            telos_semantic::core_surface::universe_declaration(telos_native_meta::UniverseKey::Option)
        );
        assert_eq!(args.as_slice(), [telos_semantic::types::store::StaticArgument::Term(symbolic.payload())]);
        assert!(observation.requires_executable_result());
        assert_eq!(expression.knowledge.ty(), Some(symbolic.result()));
    }
    fixture.assert_no_internal_incidents();
}

#[test]
fn stable_tuple_g4_generic_literal_publication() {
    let fixture = Fixture::new(
        r#"
class Probe {
  Self.pick<T>(_ t: (T, String)) -> Option<(T, String)::At<0>> { t.at(0) }
}
"#,
    );
    let body = fixture.callable("Probe", "pick", DispatchSide::Class);
    let expression = fixture.expression(body, "t.at(0)");
    let observation = expression.tuple_at_source_observation.as_ref().unwrap_or_else(|| {
        panic!(
            "missing generic lookup observation: {expression:#?}; diagnostics: {:#?}",
            fixture.analysis.snapshot.diagnostics
        )
    });
    assert!(
        observation.requires_executable_result(),
        "generic result was not made mandatory: {expression:#?}"
    );
    let (_, result) = observation.recipe_types().unwrap();
    assert_eq!(expression.knowledge.ty(), Some(result));
    fixture.assert_no_internal_incidents();
}

#[test]
fn stable_tuple_g4_variadic_literal_publication() {
    let fixture = Fixture::new(
        r#"
class Probe {
  Self.firstOf<***Es>(_ t: Tuple<***Es>) -> Option<Tuple<***Es>::At<0>> { t.at(0) }
  Self.lastOf<***Es>(_ t: Tuple<***Es>) -> Option<Tuple<***Es>::At<-1>> { t.at(-1) }
}
"#,
    );
    for (name, syntax) in [("firstOf", "t.at(0)"), ("lastOf", "t.at(-1)")] {
        let body = fixture.callable("Probe", name, DispatchSide::Class);
        let expression = fixture.expression(body, syntax);
        let observation = expression
            .tuple_at_source_observation
            .as_ref()
            .unwrap_or_else(|| panic!("missing {name}: {expression:#?}; diagnostics: {:#?}", fixture.analysis.snapshot.diagnostics));
        assert!(observation.symbolic_result().is_some());
        assert!(observation.requires_executable_result());
        assert_eq!(expression.knowledge.ty(), observation.recipe_types().map(|(_, result)| result));
    }
    fixture.assert_no_internal_incidents();
}

#[test]
fn stable_tuple_g4_open_receiver_owner_specialization() {
    use telos_semantic::types::store::{AnonymousTupleRemainder, StaticArgument};
    use telos_semantic::types::tuple_calculus::{Observation, Presence};
    let fixture = Fixture::new(
        r#"
class Probe {
  Self.run(_ t: (Int, *: String, ready: Bool, **: Symbol), _ index: Int) -> Unit {
    let exact = t.at(0)
    let broad = t.at(index)
  }
}
"#,
    );
    let run = fixture.callable("Probe", "run", DispatchSide::Class);
    let store = &fixture.analysis.snapshot.store;
    for syntax in ["t.at(0)", "t.at(index)"] {
        let expr = fixture.expression(run, syntax);
        assert!(expr.status.is_ready(), "{syntax}: {expr:#?}");
        let spec = expr.call_specialization.as_ref().expect("checked Tuple owner binding");
        let tuple = telos_semantic::core_surface::universe_declaration(telos_native_meta::UniverseKey::Tuple);
        let parameter = store
            .find_type_parameter_id(&telos_semantic::types::parameter::TypeParameterOwner::Declaration(tuple), 0)
            .unwrap();
        let Some((_, StaticArgument::Term(pack))) = spec.bindings.iter().find(|(p, _)| *p == parameter) else {
            panic!("missing complete-pack binding: {spec:?}");
        };
        let TypeData::CompleteTypePack { positionals, labeled } = store.get(*pack) else {
            panic!("expected complete pack");
        };
        assert!(
            matches!(store.get(*positionals), TypeData::OpenTypePack { fixed, remainder: AnonymousTupleRemainder::Typed(t) }
            if fixed.as_ref() == [fixture.ty("Int")] && *t == fixture.ty("String"))
        );
        assert!(
            matches!(store.get(*labeled), TypeData::OpenLabeledTypePack { fixed, remainder: AnonymousTupleRemainder::Typed(t) }
            if fixed.len() == 1 && fixed[0].label.as_ref() == "ready" && fixed[0].element == fixture.ty("Bool") && *t == fixture.ty("Symbol"))
        );
        let observation = expr.tuple_at_source_observation.as_ref().expect("checked at observation");
        if syntax == "t.at(0)" {
            let Some(Observation::Resolved(result)) = observation.result() else {
                panic!("expected exact lookup candidate");
            };
            assert_eq!(result.payload(), fixture.ty("Int"));
            assert_eq!(result.presence(), Presence::Guaranteed);
            assert!(observation.requires_executable_result());
            assert_eq!(expr.knowledge.ty(), Some(result.result()));
            continue;
        }
        assert!(!observation.requires_executable_result());
        let (origin, args) = store.applied_nominal_static_parts(expr.knowledge.ty().expect("typed broad result")).unwrap();
        assert_eq!(
            origin,
            telos_semantic::core_surface::universe_declaration(telos_native_meta::UniverseKey::Option)
        );
        assert!(
            matches!(args.as_slice(), [StaticArgument::Term(t)] if matches!(store.get(*t), TypeData::Union(members)
            if members.len() == 4 && [fixture.ty("Int"), fixture.ty("String"), fixture.ty("Bool"), fixture.ty("Symbol")].iter().all(|ty| members.contains(ty))))
        );
    }
    fixture.assert_no_internal_incidents();
}

#[test]
fn stable_tuple_g4_concat_publication() {
    let fixture = Fixture::new(
        r#"
class Probe {
  Self.prefix<*Ps>(_ t: (Int, *Ps)) -> Option<(Int, *Ps)::At<1>> { t.at(1) }
  Self.suffix<*Ps>(_ t: (*Ps, String)) -> Option<(*Ps, String)::At<-1>> { t.at(-1) }
  Self.mixed<*Ps, **Ls>(_ t: (Int, *Ps, **Ls)) -> Option<(Int, *Ps, **Ls)::At<-1>> { t.at(-1) }
}
"#,
    );
    for (name, syntax) in [("prefix", "t.at(1)"), ("suffix", "t.at(-1)"), ("mixed", "t.at(-1)")] {
        let body = fixture.callable("Probe", name, DispatchSide::Class);
        let expression = fixture.expression(body, syntax);
        let observation = expression
            .tuple_at_source_observation
            .as_ref()
            .unwrap_or_else(|| panic!("missing {name}: {expression:#?}; diagnostics: {:#?}", fixture.analysis.snapshot.diagnostics));
        assert!(observation.requires_executable_result(), "{name}: {observation:#?}");
        assert_eq!(expression.knowledge.ty(), observation.recipe_types().map(|(_, result)| result));
    }
    fixture.assert_no_internal_incidents();
}

#[test]
fn stable_tuple_g4_static_int_parameter_publication() {
    use telos_semantic::core_surface::tuple_calls::TupleAtSourceKey;
    let fixture = Fixture::new(
        r#"
class Probe {
  Self.staticAt<I: Int>(_ t: (Int, String, ready: Bool)) -> Option<(Int, String, ready: Bool)::At<I>> {
    let result = t.at(I)
    return result
  }
}
"#,
    );
    let body = fixture.callable("Probe", "staticAt", DispatchSide::Class);
    let expr = fixture.expression(body, "t.at(I)");
    let observation = expr
        .tuple_at_source_observation
        .as_ref()
        .unwrap_or_else(|| panic!("missing checked call: {expr:#?}, {:#?}", fixture.analysis.snapshot.diagnostics));
    assert!(matches!(observation.key(), TupleAtSourceKey::Dependent(_)));
    assert!(observation.requires_executable_result(), "{:#?}", fixture.expression(body, "I"));
    assert_eq!(expr.knowledge.ty(), observation.recipe_types().map(|(_, result)| result));
    fixture.assert_no_internal_incidents();
}

#[test]
fn stable_tuple_fixed_generic_structural_projections() {
    let fixture = Fixture::new(
        r#"
class Probe {
  Self.first<K, V>(_ pair: (K, V)) -> K { pair[0] }
  Self.second<K, V>(_ pair: (K, V)) -> (K, V)::At<1> { pair[1] }
  Self.entryKey<K, V>(_ entry: (key: K, value: V)) -> K { entry.key }
  Self.entryValue<K, V>(_ entry: (key: K, value: V)) -> V { entry.value }
  Self.elementType<K, V>(_ pair: (K, V)) -> (K, V)::Element { pair[0] }
}
"#,
    );
    let diags: Vec<_> = fixture.analysis.snapshot.diagnostics.values().flat_map(|d| d.iter()).collect();
    assert!(diags.is_empty(), "unexpected diagnostics: {diags:#?}");
    for (name, syntax) in [
        ("first", "pair[0]"),
        ("second", "pair[1]"),
        ("entryKey", "entry.key"),
        ("entryValue", "entry.value"),
    ] {
        let body = fixture.callable("Probe", name, DispatchSide::Class);
        let expr = fixture.expression(body, syntax);
        assert!(expr.status.is_ready(), "{name} not ready: {expr:#?}");
    }
    fixture.assert_no_internal_incidents();
}

#[test]
fn stable_tuple_raising_int_refines_concrete_tuple() {
    use telos_semantic::core_surface::tuple_calls::CanonicalTupleCallOperation;
    let fixture = Fixture::new(
        r#"
class Probe {
  Self.tupleIndex(_ t: (Int, Int, Int)) -> Int { t[0] }
  Self.tupleArithmetic(_ t: (Int, Int)) -> Int { t[0] + t[1] }
}
"#,
    );
    let diags: Vec<_> = fixture.analysis.snapshot.diagnostics.values().flat_map(|d| d.iter()).collect();
    assert!(diags.is_empty(), "unexpected diagnostics: {diags:#?}");
    let int_ty = fixture.ty("Int");
    for (name, syntax) in [("tupleIndex", "t[0]"), ("tupleArithmetic", "t[0]"), ("tupleArithmetic", "t[1]")] {
        let body = fixture.callable("Probe", name, DispatchSide::Class);
        let expr = fixture.expression(body, syntax);
        let observation = expr
            .tuple_at_source_observation
            .as_ref()
            .unwrap_or_else(|| panic!("missing observation for {name}/{syntax}: {expr:#?}"));
        assert_eq!(observation.contract().operation(), CanonicalTupleCallOperation::RaisingIntegerLookup);
        assert_eq!(observation.recipe_types().map(|(_, result)| result), Some(int_ty));
        assert_eq!(expr.knowledge.ty(), Some(int_ty));
    }
    fixture.assert_no_internal_incidents();
}

#[test]
fn stable_tuple_module_rest_extensions_preserve_independent_lanes() {
    let fixture = Fixture::new(r#"
fn positional<*Ts>(*values: *Ts) -> Tuple<*Ts> { values }
fn labeled<**Ls>(**values: **Ls) -> Tuple<**Ls> { values }
fn complete<***Es>(***values: ***Es) -> Tuple<***Es> { values }
fn prefer(*values: Int) -> Int { 0 }
fn prefer(_ value: String) -> String { value }
class Probe {
    Self.run() -> Unit {
        let p = positional(1, "a", true)
        let l = labeled(name: #n, ready: true)
        let c = complete(1, "a", name: #n, ready: true)
        let ep = positional()
        let el = labeled()
        let ec = complete()
        let exact = prefer("exact")
        let rest = prefer(1, 2)
    }
}
"#);
    let body = fixture.callable("Probe", "run", DispatchSide::Class);
    let snapshot = &fixture.analysis.snapshot;
    assert!(!snapshot.has_errors(), "{:#?}", snapshot.diagnostics);
    for (syntax, base, slots, p, l) in [
        (r#"positional(1, "a", true)"#, "positional", 0, 3, 0),
        ("labeled(name: #n, ready: true)", "labeled", 0, 0, 2),
        (r#"complete(1, "a", name: #n, ready: true)"#, "complete", 0, 2, 2),
        ("positional()", "positional", 0, 0, 0),
        ("labeled()", "labeled", 0, 0, 0),
        ("complete()", "complete", 0, 0, 0),
    ] {
        let expression = fixture.expression(body, syntax);
        let selected = expression.callable.as_ref().unwrap_or_else(|| panic!("no selected module route: {syntax}: {expression:?}"));
        assert_eq!(selected.selector, telos_common::selector::Selector::method(base, vec![telos_common::selector::SelectorSlot::Positional; slots]).unwrap());
        let result = expression.knowledge.ty().unwrap_or_else(|| panic!("missing result: {syntax}: {expression:?}"));
        if p + l == 0 {
            assert_eq!(result, snapshot.store.unit(), "{syntax}");
        } else {
            let shape = snapshot.store.tuple_shape(result).unwrap_or_else(|| panic!("not a Tuple: {syntax}: {}", snapshot.store.format_type(result)));
            assert_eq!(shape.positional_fixed.len(), p, "{syntax}");
            assert_eq!(shape.labeled_fixed.len(), l, "{syntax}");
        }
    }
    for (syntax, expected_slots, expected_type) in [(r#"prefer("exact")"#, 1, "String"), ("prefer(1, 2)", 0, "Int")] {
        let expression = fixture.expression(body, syntax);
        assert_eq!(expression.callable.as_ref().unwrap().selector.slots.len(), expected_slots);
        assert_eq!(snapshot.store.format_type(expression.knowledge.ty().unwrap()), expected_type);
    }
    fixture.assert_no_internal_incidents();
}

#[test]
fn stable_tuple_module_rest_pack_forwarding_specialization() {
    let fixture = Fixture::new(r#"
fn complete<***Es>(***values: ***Es) -> Tuple<***Es> { values }
class Probe {
    Self.replay<***Es>(_ value: Tuple<***Es>) -> Tuple<***Es> {
        return complete(***value)
    }
    Self.mixed(_ p: (Int, String, Bool), _ l: (name: Symbol, ready: Bool)) -> (Int, String, name: Symbol, ready: Bool) {
        return complete(*p.positionals[0..2], **l)
    }
}
"#);
    let snapshot = &fixture.analysis.snapshot;
    assert!(!snapshot.has_errors(), "{:#?}", snapshot.diagnostics);
    for (name, syntax) in [("replay", "complete(***value)"), ("mixed", "complete(*p.positionals[0..2], **l)")] {
        let body = fixture.callable("Probe", name, DispatchSide::Class);
        let expression = fixture.expression(body, syntax);
        let selected = expression.callable.as_ref().expect("exact module callable");
        assert_eq!(selected.selector, telos_common::selector::Selector::method("complete", []).unwrap());
        let specialization = expression.call_specialization.as_ref().expect("checked generic specialization");
        assert_eq!(&specialization.callable, selected);
        let obligation = expression.checked_pack_arguments.as_ref().expect("mandatory pack obligation");
        assert_eq!(&obligation.target, selected);
        assert!(obligation.matches_producers(expression.id, expression.range, &body.expressions));
        use telos_semantic::caller_contract::CheckedPackContributionKind as K;
        if name == "replay" {
            assert_eq!(obligation.contributions.len(), 1);
            assert_eq!(obligation.contributions[0].kind, K::ExpandComplete);
        } else {
            assert_eq!(obligation.contributions.len(), 2);
            assert_eq!(obligation.contributions[0].kind, K::ExpandPositionals);
            assert_eq!(obligation.contributions[1].kind, K::ExpandLabels);
        }
        assert!(expression.knowledge.ty().is_some(), "{expression:?}");
        assert!(expression.status.is_ready(), "{expression:?}");
    }
    fixture.assert_no_internal_incidents();
}
