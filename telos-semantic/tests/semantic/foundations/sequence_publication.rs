//! Construction products commit only after their contextual owners accept.

use crate::semantic::support::Fixture;
use telos_semantic::DispatchSide;
use telos_semantic::checker::analysis::AnalysisStatus;
use telos_semantic::types::evidence::EvidenceStatus;

#[test]
fn late_generic_failure_discards_dependent_sequence_and_preserves_independent_sibling() {
    let f = Fixture::new(include_str!(
        "../../fixtures/sequences/sequence_publication/late_generic_failure_discards_dependent_sequence_and_preserves_independent_sibling.telos"
    ));
    let run = f.callable("Consumer", "run", DispatchSide::Class);
    let call = f.expression(run, "Consumer.reject(<Int, 1>[1])");
    assert!(matches!(call.status, AnalysisStatus::Invalid(_)), "{call:#?}");
    assert_eq!(call.knowledge.ty(), Some(f.ty("Int")));
    assert_eq!(call.knowledge.status(), Some(EvidenceStatus::Established));
    let rejected = f.expression(run, "<Int, 1>[1]");
    let independent = f.expression(run, "<Int, 1>[9]");
    assert!(
        !run.sequence_literals.contains_key(&rejected.id),
        "rejected application retained executable argument facts"
    );
    assert!(run.sequence_literals.contains_key(&independent.id), "independent sibling was discarded");
}

#[test]
fn successful_generic_and_partial_annotations_commit_sequences() {
    let f = Fixture::new(include_str!(
        "../../fixtures/sequences/sequence_publication/successful_generic_and_partial_annotations_commit_sequences.telos"
    ));
    f.assert_no_error_diagnostics();
    let run = f.callable("Consumer", "run", DispatchSide::Class);
    assert_eq!(run.sequence_literals.len(), 4);
    for source in ["<Int, 1>[1]", "[2]", "[3]", "<_, 1>[4]"] {
        assert!(run.sequence_literals.contains_key(&f.expression(run, source).id), "{source}");
    }
}

#[test]
fn late_failure_applies_to_list_and_array_families() {
    for (family, literal) in [("List", "[1]"), ("Array", "<Int>[1]")] {
        let source = format!(
            r#"
class Consumer {{
  Self.reject<T>(_ values: {family}<T>) -> Int where T == String {{ 0 }}
  Self.run() -> Unit {{ let rejected = Consumer.reject({literal}) }}
}}
"#
        );
        let f = Fixture::new(&source);
        let run = f.callable("Consumer", "run", DispatchSide::Class);
        assert!(matches!(
            f.expression(run, &format!("Consumer.reject({literal})")).status,
            AnalysisStatus::Invalid(_)
        ));
        assert!(run.sequence_literals.is_empty(), "{family} retained rejected construction");
    }
}

#[test]
fn canonical_generic_parameter_expectation_preserves_application_gate() {
    let f = Fixture::new(include_str!(
        "../../fixtures/sequences/sequence_publication/canonical_generic_parameter_expectation_preserves_application_gate.telos"
    ));
    let run = f.callable("Consumer", "run", DispatchSide::Class);
    assert!(matches!(
        f.expression(run, "consumer.reject(<Int, 1>[1], 42)").status,
        AnalysisStatus::Invalid(_)
    ));
    assert!(run.sequence_literals.is_empty());
}

#[test]
fn locally_solved_child_waits_for_parent_acceptance() {
    for second in ["<Int, 1>[2]", "<String, 1>[\"bad\"]"] {
        let valid = second.starts_with("<Int");
        let source = format!(
            r#"
class Consumer {{
  Self.identity<T>(_ values: Vector<T, 1>) -> Vector<T, 1> {{ values }}
  Self.both<T>(_ first: Vector<T, 1>, _ second: Vector<T, 1>) -> Int {{ 0 }}
  Self.run() -> Unit {{
    let result = Consumer.both(Consumer.identity(<Int, 1>[1]), {second})
  }}
}}
"#
        );
        let f = Fixture::new(&source);
        let run = f.callable("Consumer", "run", DispatchSide::Class);
        let child = f.expression(run, "Consumer.identity(<Int, 1>[1])");
        assert!(child.status.is_ready() && child.knowledge.ty().is_some(), "{child:#?}");
        let literal = f.expression(run, "<Int, 1>[1]");
        assert_eq!(run.sequence_literals.contains_key(&literal.id), valid);
        if valid {
            f.assert_no_error_diagnostics();
        }
    }
}

#[test]
fn rejected_context_preserves_independent_declaration_inside_argument_body() {
    let f = Fixture::new(include_str!(
        "../../fixtures/sequences/sequence_publication/rejected_context_preserves_independent_declaration_inside_argument_body.telos"
    ));
    let run = f.callable("Consumer", "run", DispatchSide::Class);
    assert!(f.analysis.snapshot.has_errors());
    assert!(run.sequence_literals.contains_key(&f.expression(run, "<Int, 1>[9]").id));
    assert!(!run.sequence_literals.contains_key(&f.expression(run, "<Int, 1>[1]").id));
}
#[test]
fn deferred_child_commits_only_after_parent_supplies_result_evidence() {
    let f = Fixture::new(include_str!(
        "../../fixtures/sequences/sequence_publication/deferred_child_commits_only_after_parent_supplies_result_evidence.telos"
    ));
    f.assert_no_error_diagnostics();
    let run = f.callable("Consumer", "run", DispatchSide::Class);
    assert_eq!(f.binding(run, "result").current.ty(), Some(f.ty("Int")));
    assert!(run.sequence_literals.contains_key(&f.expression(run, "<Int, 1>[1]").id));
}

#[test]
fn failed_parent_discards_deferred_child_products() {
    let f = Fixture::new(include_str!(
        "../../fixtures/sequences/sequence_publication/failed_parent_discards_deferred_child_products.telos"
    ));
    let run = f.callable("Consumer", "run", DispatchSide::Class);
    assert!(matches!(
        f.expression(run, "Consumer.use(Consumer.choose(<Int, 1>[1]), missing)").status,
        AnalysisStatus::Blocked(_)
    ));
    assert!(!run.sequence_literals.contains_key(&f.expression(run, "<Int, 1>[1]").id));
    assert!(run.sequence_literals.contains_key(&f.expression(run, "<Int, 1>[9]").id));
}

#[test]
fn row_generic_application_commits_only_after_row_and_type_checks() {
    for witness in ["1", "\"bad\""] {
        let valid = witness == "1";
        let source = format!(
            r#"
class Consumer {{
  Self.use<T, **R>(_ values: Vector<T, 1>, _ record: {{ value: T, **R }}) -> {{ value: T, **R }} where R: RecordFields {{ record }}
  Self.run() -> Unit {{
    let result = Consumer.use(<Int, 1>[1], {{ value: {witness}, label: "kept" }})
  }}
}}
"#
        );
        let f = Fixture::new(&source);
        let run = f.callable("Consumer", "run", DispatchSide::Class);
        assert_eq!(
            run.sequence_literals.contains_key(&f.expression(run, "<Int, 1>[1]").id),
            valid,
            "valid={valid}, diagnostics={:?}",
            f.analysis.snapshot.diagnostics
        );
        if valid {
            f.assert_no_error_diagnostics();
        } else {
            assert!(f.analysis.snapshot.has_errors());
        }
    }
}

#[test]
fn static_partial_annotation_extracts_committed_sequence_after_solving() {
    let f = Fixture::new("const values: Array<_> = [1]\n");
    f.assert_no_error_diagnostics();
    let constant = f
        .analysis
        .snapshot
        .static_constants
        .iter()
        .find(|(id, _)| id.name() == "values")
        .expect("checked constant")
        .1;
    let checked = constant.checked.as_ref().unwrap();
    assert_eq!(checked.expression.sequence_literals.len(), 1);
    let resolution = checked.expression.sequence_literals.values().next().unwrap();
    assert_eq!(checked.expression.result_type, Some(resolution.result_type));
}

#[test]
fn static_partial_mutable_list_annotation_is_rejected_as_non_static() {
    let f = Fixture::new("const values: List<_> = [1]\n");
    f.assert_diagnostic(telos_semantic::DiagnosticCode::ConstBodyNotStatic, 1);
}

#[test]
fn static_partial_vector_annotation_extracts_committed_sequence_after_solving() {
    let f = Fixture::new("const values: Vector<_, _> = [1]\n");
    f.assert_no_error_diagnostics();
    let constant = f
        .analysis
        .snapshot
        .static_constants
        .iter()
        .find(|(id, _)| id.name() == "values")
        .expect("checked constant")
        .1;
    let checked = constant.checked.as_ref().unwrap();
    assert_eq!(checked.expression.sequence_literals.len(), 1);
    let resolution = checked.expression.sequence_literals.values().next().unwrap();
    assert_eq!(resolution.family, telos_semantic::checker::SequenceLiteralFamily::Vector);
    assert_eq!(checked.expression.result_type, Some(resolution.result_type));
}

#[test]
fn static_incompatible_vector_annotation_publishes_no_sequence() {
    let f = Fixture::new_allowing_internal_incidents("const values: Vector<Int, 2> = [1]\n");
    assert!(f.analysis.snapshot.has_errors());
    let constant = f
        .analysis
        .snapshot
        .static_constants
        .iter()
        .find(|(id, _)| id.name() == "values")
        .expect("checked constant")
        .1;
    assert!(constant.checked.as_ref().unwrap().expression.sequence_literals.is_empty());
}

#[test]
fn static_empty_partial_vector_annotation_stays_unresolved() {
    let f = Fixture::new_allowing_internal_incidents("const values: Vector<_, _> = []\n");
    assert!(f.analysis.snapshot.has_errors());
    let constant = f
        .analysis
        .snapshot
        .static_constants
        .iter()
        .find(|(id, _)| id.name() == "values")
        .expect("checked constant")
        .1;
    assert!(constant.checked.as_ref().unwrap().expression.sequence_literals.is_empty());
}

#[test]
fn static_partial_annotation_diagnostics_survive_initializer_checking() {
    let f = Fixture::new_allowing_internal_incidents("const values: Vector<Missing, _> = [1]\n");
    let constant = f
        .analysis
        .snapshot
        .static_constants
        .iter()
        .find(|(id, _)| id.name() == "values")
        .expect("checked constant")
        .1;
    let checked = constant.checked.as_ref().unwrap();
    assert!(
        checked
            .expression
            .diagnostics
            .iter()
            .any(|diagnostic| diagnostic.code == telos_semantic::diagnostic::DiagnosticCode::AnnotationUnresolved)
    );
    assert!(checked.expression.sequence_literals.is_empty());
}

#[test]
fn deferred_case_conformance_preserves_exact_argument_authority() {
    use telos_semantic::DiagnosticCode;
    use telos_semantic::checker::analysis::GenericCallConformanceSource;
    use telos_semantic::types::parameter::TypeTerm;
    use telos_semantic::types::store::StaticArgument;

    // Fresh constructions widen at generic argument boundaries. Only an
    // independently established exact case may use its case-only witness.
    for (argument, valid) in [
        ("ready", true),
        ("waiting", false),
        ("Status::Ready", false),
        ("Status::Waiting", false),
        ("root", false),
    ] {
        let child = format!("Consumer.choose(<Int, 1>[1], {argument})");
        let source = format!(
            r#"
trait Tagged {{}}
data Status {{ Ready Waiting }}
impl Tagged for Status::Ready {{}}
class Consumer {{
  Self.choose<T, U>(_ values: Vector<Int, 1>, _ marker: T) -> U where T |= Tagged {{ throw Error("signature only") }}
  Self.use<U>(_ value: U, _ witness: U) -> U {{ value }}
  Self.run() -> Unit {{
    let independent = <Int, 1>[9]
    let ready: Status::Ready = Status::Ready
    let waiting: Status::Waiting = Status::Waiting
    let root = Status::Ready
    let result = Consumer.use({child}, 42)
  }}
}}
"#
        );
        let f = Fixture::new(&source);
        let run = f.callable("Consumer", "run", DispatchSide::Class);
        let call = f.expression(run, &child);
        assert_eq!(f.binding(run, "root").current.ty(), Some(f.ty("Status")));
        assert!(run.sequence_literals.contains_key(&f.expression(run, "<Int, 1>[9]").id));
        assert_eq!(
            run.sequence_literals.contains_key(&f.expression(run, "<Int, 1>[1]").id),
            valid,
            "{argument}: {:?}",
            f.analysis.snapshot.diagnostics
        );
        if valid {
            f.assert_no_error_diagnostics();
            let exact = f.binding(run, "ready").current.ty().unwrap();
            assert!(matches!(f.analysis.snapshot.store.get(exact), telos_semantic::TypeData::ExactCase { .. }));
            let selected = call.call_specialization.as_ref().expect("child specialization");
            assert_eq!(selected.bindings.len(), 2);
            let argument_for = |name: &str| {
                selected
                    .bindings
                    .iter()
                    .find(|(id, _)| f.analysis.snapshot.store.type_parameter(*id).name.as_ref() == name)
                    .unwrap()
                    .1
            };
            assert_eq!(argument_for("T"), StaticArgument::Term(exact));
            assert_eq!(argument_for("U"), StaticArgument::Term(f.ty("Int")));
            assert_eq!(selected.conformances.len(), 1);
            let proof = &selected.conformances[0];
            assert_eq!(proof.callee_conformance.subject, TypeTerm::Canonical(exact));
            let GenericCallConformanceSource::Exact { evidence } = &proof.source else {
                panic!("missing exact proof")
            };
            assert_eq!(evidence.exact_target, exact);
            assert_eq!(f.binding(run, "result").current.ty(), Some(f.ty("Int")));
        } else {
            assert!(call.call_specialization.is_none());
            assert!(call.status.is_invalid(), "{argument}: {:?}", call.status);
            let errors = f.diagnostics(DiagnosticCode::GenericConstraintUnsatisfied);
            assert_eq!(errors.len(), 1, "{argument}: {:?}", f.analysis.snapshot.diagnostics);
            assert_eq!(errors[0].primary_range, call.range);
            assert!(f.diagnostics(DiagnosticCode::GenericInferenceUnderconstrained).is_empty());
        }
    }
}

#[test]
fn unresolved_deferred_child_cannot_publish_through_a_fixed_parent_return() {
    let f = Fixture::new(include_str!(
        "../../fixtures/sequences/sequence_publication/unresolved_deferred_child_cannot_publish_through_a_fixed_parent_return.telos"
    ));
    let run = f.callable("Consumer", "run", DispatchSide::Class);
    let call = f.expression(run, "Consumer.ignore(Consumer.choose(<Int, 1>[1]))");
    assert!(!call.status.is_ready(), "{call:#?}");
    assert_eq!(call.knowledge.ty(), Some(f.ty("Int")));
    assert!(!run.sequence_literals.contains_key(&f.expression(run, "<Int, 1>[1]").id));
    assert!(run.sequence_literals.contains_key(&f.expression(run, "<Int, 1>[9]").id));
}

#[test]
fn union_arms_jointly_authorize_one_real_sequence_argument() {
    for (constraint, valid) in [("Int", true), ("String", false)] {
        let source = format!(
            r#"
class Left {{ use<T>(_ values: Vector<T, 1>) -> Int where T == Int {{ 0 }} }}
class Right {{ use<T>(_ values: Vector<T, 1>) -> Int where T == {constraint} {{ 0 }} }}
class Consumer {{
  Self.run(_ receiver: Left | Right) -> Unit {{
    let independent = <Int, 1>[9]
    let result = receiver.use(<Int, 1>[1])
  }}
}}
"#
        );
        let f = Fixture::new(&source);
        let run = f.callable("Consumer", "run", DispatchSide::Class);
        let call = f.expression(run, "receiver.use(<Int, 1>[1])");
        assert_eq!(
            run.sequence_literals.contains_key(&f.expression(run, "<Int, 1>[1]").id),
            valid,
            "{call:#?}; diagnostics: {:?}",
            f.analysis.snapshot.diagnostics
        );
        assert!(run.sequence_literals.contains_key(&f.expression(run, "<Int, 1>[9]").id));
        assert_eq!(call.status.is_ready(), valid, "{call:#?}");
        assert_eq!(
            run.expressions
                .values()
                .filter(|expression| f.source[expression.range.start..expression.range.end] == *"<Int, 1>[1]")
                .count(),
            1
        );
        if valid {
            f.assert_no_error_diagnostics();
        } else {
            assert!(f.analysis.snapshot.has_errors());
        }
    }
}

#[test]
fn generic_call_with_sequence_and_untyped_closure_commits_sequence() {
    let f = Fixture::new(include_str!(
        "../../fixtures/sequences/sequence_publication/generic_call_with_sequence_and_untyped_closure_commits_sequence.telos"
    ));
    f.assert_no_error_diagnostics();
    let run = f.callable("Consumer", "run", DispatchSide::Class);
    let call = f.expression(run, "traverse([1, 2, 3], using: |value| {\n      if value == 2 {\n        Analysis::Blocked(1)\n      } else {\n        Analysis::Ready(value)\n      }\n    })");
    let literal = f.expression(run, "[1, 2, 3]");
    assert!(
        run.sequence_literals.contains_key(&literal.id),
        "call={call:#?}\nliteral={literal:#?}\nsequence_literals={:#?}",
        run.sequence_literals
    );
}

#[test]
fn contextual_callback_reduces_associated_input_after_solving_the_prefix() {
    let f = Fixture::new(
        r#"
trait Source { type Item }
impl<T> Source for Array<T> { type Item = T }
fn pipe<S, T, A>(_ input: S, transform: (<S as Source>::Item) -> T, consume: (T) -> A) -> A
  where S |= Source { throw Error("signature only") }
class Consumer {
  Self.run() -> Int {
    let value = pipe([1, 2], transform: |n| { n * 2 }, consume: |product| { product + 3 })
    value
  }
}
"#,
    );
    f.assert_no_error_diagnostics();
    let run = f.callable("Consumer", "run", DispatchSide::Class);
    for expr in ["n", "n * 2", "product", "product + 3", "value"] {
        assert_eq!(f.expression(run, expr).knowledge.ty(), Some(f.ty("Int")), "{expr}");
    }
    assert!(run.sequence_literals.contains_key(&f.expression(run, "[1, 2]").id));
}

#[test]
fn dynamic_argument_preserves_solved_literal_and_dynamic_boundary() {
    let f = Fixture::new(
        r#"
fn keep<T>(_ input: T, enabled: Bool) -> T { input }
class Consumer {
  Self.run(_ flag: Dynamic) -> Dynamic {
    let values = keep([1, 2], enabled: flag)
    values
  }
}
"#,
    );
    f.assert_no_error_diagnostics();
    let run = f.callable("Consumer", "run", DispatchSide::Class);
    let call = f.expression(run, "keep([1, 2], enabled: flag)");
    assert!(matches!(call.status, AnalysisStatus::DynamicBoundary(_)), "{call:?}");
    let literal = f.expression(run, "[1, 2]");
    let plan = run.sequence_literals.get(&literal.id).expect("the literal has independent evidence");
    assert_eq!(plan.element_type, f.ty("Int"));
    assert_eq!(Some(plan.result_type), call.knowledge.ty());
}

#[test]
fn dynamic_argument_cannot_rescue_a_failed_generic_obligation() {
    let f = Fixture::new(
        r#"
class Consumer {
  Self.reject<T>(_ input: Array<T>, enabled: Bool) -> Int where T == String { 0 }
  Self.run(_ flag: Dynamic) -> Unit {
    let independent = [9]
    let bad = Consumer.reject([1], enabled: flag)
  }
}
"#,
    );
    let run = f.callable("Consumer", "run", DispatchSide::Class);
    assert!(f.analysis.snapshot.has_errors());
    assert!(!run.sequence_literals.contains_key(&f.expression(run, "[1]").id));
    assert!(run.sequence_literals.contains_key(&f.expression(run, "[9]").id));
}

#[test]
fn dynamic_callback_results_preserve_the_boundary_and_concrete_input() {
    let f = Fixture::new(
        r#"
fn apply<T, A>(_ input: Array<T>, transform: (T) -> A) -> A { throw Error("signature only") }
class Consumer {
  Self.run(_ flag: Dynamic) -> Bool {
    let contextual: Bool = apply([1], transform: |n| { let a = n + 1; flag })
    let inferred = apply([2], transform: |m| { flag != m })
    contextual and inferred
  }
}
"#,
    );
    f.assert_no_error_diagnostics();
    let run = f.callable("Consumer", "run", DispatchSide::Class);
    for expr in ["n", "n + 1", "m"] {
        assert_eq!(f.expression(run, expr).knowledge.ty(), Some(f.ty("Int")), "{expr}");
    }
    for expr in ["|n| { let a = n + 1; flag }", "flag != m"] {
        let typed = f.expression(run, expr);
        assert!(matches!(typed.status, AnalysisStatus::DynamicBoundary(_)), "{expr} lost its boundary");
        assert_eq!(typed.knowledge.status(), Some(EvidenceStatus::Assumed), "{expr}");
    }
    assert_eq!(f.expression(run, "flag != m").knowledge.ty(), Some(f.ty("Bool")));
    assert_eq!(run.sequence_literals.len(), 2);
}
