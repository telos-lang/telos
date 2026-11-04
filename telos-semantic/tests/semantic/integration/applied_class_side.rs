use crate::semantic::support::{Fixture, applied};
use telos_semantic::checker::analysis::AnalysisStatus;
use telos_semantic::diagnostic::DiagnosticCode;
use telos_semantic::identity::DispatchSide;
use telos_semantic::types::evidence::{TypeKnowledge, UnknownReason};
use telos_semantic::types::store::{StaticArgument, TypeData};

#[test]
fn applied_class_side_members_and_constructors_retain_receiver_arguments() {
    let fixture = Fixture::new(
        r#"
class Box<T> {
  Self._instances: List<Box<T>> = []

  Self.instances -> List<Box<T>> { _instances }

  init Self(_ value: T) {}
}

class Probe {
  Self.run() -> Unit {
    let mut int_instances = Box<Int>.instances
    let mut string_instances = Box<String>.instances
    let mut inferred = Box(10)
    let explicit = Box<Int>(10)
  }
}
"#,
    );
    let run = fixture.callable("Probe", "run", DispatchSide::Class);
    let inferred_call = fixture.expression(run, "Box(10)");

    let int_instances = applied("List", [applied("Box", [fixture.ty("Int").into()])]);
    let string_instances = applied("List", [applied("Box", [fixture.ty("String").into()])]);
    let boxed_int = applied("Box", [fixture.ty("Int").into()]);

    fixture.assert_type(
        fixture.expression(run, "Box<Int>.instances").knowledge.ty().expect("Box<Int> getter result"),
        int_instances.clone(),
    );
    fixture.assert_type(
        fixture
            .expression(run, "Box<String>.instances")
            .knowledge
            .ty()
            .expect("Box<String> getter result"),
        string_instances.clone(),
    );
    fixture.assert_type(
        fixture.expression(run, "Box(10)").knowledge.ty().expect("inferred constructor result"),
        boxed_int.clone(),
    );
    fixture.assert_type(
        fixture.expression(run, "Box<Int>(10)").knowledge.ty().expect("explicit constructor result"),
        boxed_int.clone(),
    );

    for (expression_text, expected_ty) in [
        ("Box<Int>.instances", fixture.ty("Int")),
        ("Box<String>.instances", fixture.ty("String")),
        ("Box(10)", fixture.ty("Int")),
        ("Box<Int>(10)", fixture.ty("Int")),
    ] {
        let expression = fixture.expression(run, expression_text);
        fixture.assert_expression_ready(expression);
        let specialization = expression.call_specialization.as_ref().expect("class-side call specialization");
        assert_eq!(specialization.bindings.len(), 1, "{expression_text}: {specialization:#?}");
        assert_eq!(
            specialization.bindings[0].1,
            telos_semantic::types::store::StaticArgument::Term(expected_ty),
            "{expression_text}: {specialization:#?}"
        );
    }

    fixture.assert_type(
        fixture
            .binding(run, "int_instances")
            .current
            .ty()
            .expect("mutable local keeps its inferred contract as assumed knowledge"),
        int_instances.clone(),
    );
    fixture.assert_type(
        fixture
            .binding(run, "string_instances")
            .current
            .ty()
            .expect("mutable local keeps its inferred contract as assumed knowledge"),
        string_instances.clone(),
    );
    fixture.assert_type(
        fixture
            .binding(run, "inferred")
            .current
            .ty()
            .expect("mutable local keeps its inferred contract as assumed knowledge"),
        boxed_int.clone(),
    );
    fixture.assert_type(fixture.binding(run, "explicit").current.ty().expect("final constructor result"), boxed_int);

    let explicit_call = fixture.expression(run, "Box<Int>(10)");
    assert!(
        run.associated_resolutions.get(&inferred_call.id).is_none(),
        "ordinary class-side calls are not associated lookups"
    );
    assert!(
        run.associated_resolutions.get(&explicit_call.id).is_none(),
        "ordinary class-side calls are not associated lookups"
    );
    assert!(matches!(inferred_call.status, AnalysisStatus::Ready), "{inferred_call:#?}");
    fixture.assert_no_diagnostic(DiagnosticCode::GenericInferenceConflict);
}

#[test]
fn raw_generic_class_side_member_is_underconstrained() {
    let fixture = Fixture::new(
        r#"
class Box<T> {
  Self.instances -> List<Box<T>> { 0 }
}

class Probe {
  Self.run() -> Unit {
    let raw = Box.instances
  }
}
"#,
    );
    let run = fixture.callable("Probe", "run", DispatchSide::Class);
    let raw = fixture.expression(run, "Box.instances");
    assert_eq!(raw.knowledge, TypeKnowledge::Unknown(UnknownReason::UnderconstrainedTypeVariable));
    assert!(!fixture.diagnostics(DiagnosticCode::GenericInferenceUnderconstrained).is_empty());
}

#[test]
fn generic_primary_constructor_uses_contextual_result_type() {
    let fixture = Fixture::new(
        r#"
class Probe {
  Self.run() -> Unit {
    let ints: Set<Int> = Set()
    let strings: Set<String> = Set()
  }
}
"#,
    );
    let run = fixture.callable("Probe", "run", DispatchSide::Class);

    fixture.assert_type(
        fixture.binding(run, "ints").current.ty().expect("contextual Set<Int> result"),
        applied("Set", [fixture.ty("Int").into()]),
    );
    fixture.assert_type(
        fixture.binding(run, "strings").current.ty().expect("contextual Set<String> result"),
        applied("Set", [fixture.ty("String").into()]),
    );
    fixture.assert_no_diagnostic(DiagnosticCode::GenericInferenceConflict);
}

#[test]
fn explicit_generic_primary_constructor_without_arguments_retains_result_type() {
    let fixture = Fixture::new(
        r#"
class Probe {
  Self.run() -> Unit {
    let map = Map<Int, String>()
  }
}
"#,
    );
    let run = fixture.callable("Probe", "run", DispatchSide::Class);
    let map_call = fixture.expression(run, "Map<Int, String>()");

    fixture.assert_expression_ready(map_call);
    fixture.assert_type(
        map_call.knowledge.ty().expect("explicit generic Map result"),
        applied("Map", [fixture.ty("Int").into(), fixture.ty("String").into()]),
    );
    fixture.assert_no_diagnostic(DiagnosticCode::GenericInferenceUnderconstrained);
    fixture.assert_no_diagnostic(DiagnosticCode::GenericInferenceConflict);
}

#[test]
fn explicit_dynamic_generic_primary_constructor_preserves_supplied_arguments() {
    let fixture = Fixture::new(
        r#"
class Probe {
  Self.run() -> Unit {
    let map = Map<Dynamic, Dynamic>()
  }
}
"#,
    );
    let run = fixture.callable("Probe", "run", DispatchSide::Class);
    let map_call = fixture.expression(run, "Map<Dynamic, Dynamic>()");

    fixture.assert_expression_ready(map_call);
    assert!(
        map_call.callable.is_some(),
        "the canonical primary factory must be selected: {map_call:#?}"
    );
    let result_type = map_call.knowledge.ty().expect("known explicit Dynamic Map result");
    let TypeData::Applied { origin, arguments } = fixture.analysis.snapshot.store.get(result_type) else {
        panic!(
            "expected an applied Map result, got {}",
            fixture.analysis.snapshot.store.format_type(result_type)
        );
    };
    assert_eq!(*origin, fixture.ty("Map"));
    assert_eq!(
        arguments.as_ref(),
        &[StaticArgument::DynamicType, StaticArgument::DynamicType]
    );
    fixture.assert_no_diagnostic(DiagnosticCode::GenericInferenceUnderconstrained);
    fixture.assert_no_diagnostic(DiagnosticCode::GenericInferenceConflict);
}
