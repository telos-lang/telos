//! Constructor surface and exact variant identity scenarios.

use super::support::analyze_adt;
use crate::semantic::support::{Fixture, applied};
use telos_ast::ast::{
    ClassMember, Expr, GenericArgumentSyntax, Statement, TypeAnnotationExpr,
};
use telos_common::selector::{Selector, SelectorSlot};
use telos_semantic::checker::AssociatedResolutionKind;
use telos_semantic::checker::analysis::AnalysisStatus;
use telos_semantic::diagnostic::DiagnosticCode;
use telos_semantic::enum_semantics::VariantShape;
use telos_semantic::identity::DispatchSide;
use telos_semantic::types::evidence::{TypeKnowledge, UnknownReason};
use telos_semantic::types::store::{StaticArgument, TypeData};

#[test]
fn singleton_nullary_and_payload_constructors_remain_distinct() {
    let case = analyze_adt(
        r#"
data Animal {
    Dog
    Dog()
    Dog(_ name: String)
}
"#,
    );
    case.assert_no_diagnostics();

    let singleton = case.variant("Animal", Selector::getter("Dog").expect("singleton selector"));
    let nullary = case.variant("Animal", Selector::method("Dog", []).expect("nullary selector"));
    let payload = case.variant("Animal", Selector::method("Dog", [SelectorSlot::Positional]).expect("payload selector"));

    assert_eq!(singleton.shape, VariantShape::Singleton);
    assert_eq!(nullary.shape, VariantShape::Constructor);
    assert_eq!(payload.shape, VariantShape::Constructor);
    assert!(singleton.constructor.is_none());
    assert_eq!(nullary.constructor.as_ref().expect("nullary signature").parameters.len(), 0);
    assert_eq!(payload.fields.len(), 1);
    assert_eq!(payload.fields[0].id, case.field_id(&payload.id, 0));
    assert_eq!(payload.fields[0].local_name.as_ref(), "name");
}

#[test]
fn adt_constr_01_payload_constructor_publishes_exact_and_root_result() {
    let case = analyze_adt("data Option<T> { Some(_ value: T) -> Option<T> None -> Option<T> }\n\nclass Test { run() -> Dynamic { Option<Int>::Some(42) } }\n");
    let some = case.variant("Option", Selector::method("Some", [SelectorSlot::Positional]).expect("Some"));
    assert_eq!(some.fields.len(), 1);
    let resolution = case
        .analysis
        .snapshot
        .callable_analyses
        .values()
        .flat_map(|callable| callable.associated_resolutions.values())
        .find(|resolution| matches!(resolution.kind, AssociatedResolutionKind::StaticInvoke { .. }))
        .expect("Some constructor resolution");
    assert!(matches!(resolution.kind, AssociatedResolutionKind::StaticInvoke { .. }));
}

#[test]
fn adt_constr_02_nullary_invocation_does_not_resolve_singleton_getter() {
    let case = analyze_adt("data Animal { Dog() }\nclass Test { run() -> Dynamic { Animal::Dog() } }\n");
    let dog = case.variant("Animal", Selector::method("Dog", []).expect("Dog"));
    assert_eq!(dog.shape, VariantShape::Constructor);
    assert!(case.diagnostics_for(DiagnosticCode::AssociatedMemberMissing).is_empty());
}

#[test]
fn adt_constr_03_singleton_access_is_exact_value_not_zero_arg_call() {
    let case = analyze_adt("data Animal { Dog }\nclass Test { run() -> Dynamic { Animal::Dog } }\n");
    let dog = case.variant("Animal", Selector::getter("Dog").expect("Dog"));
    assert_eq!(dog.shape, VariantShape::Singleton);
    assert!(dog.constructor.is_none());
}

#[test]
fn adt_constr_04_wrong_label_reports_member_or_selector_diagnostic() {
    let case = analyze_adt("data Animal { Dog(named age: Int) }\nclass Test { run() -> Dynamic { Animal::Dog(other: 1) } }\n");
    assert!(
        case.diagnostics()
            .any(|diagnostic| { diagnostic.code == DiagnosticCode::AssociatedCallShapeMissing || diagnostic.code == DiagnosticCode::AssociatedMemberMissing })
    );
}

#[test]
fn adt_constr_05_generic_constructor_keeps_specialized_payload_contract() {
    let case = analyze_adt("data Result<T, E> { Ok(_ value: T) -> Result<T, E> Err(_ error: E) -> Result<T, E> }\n");
    let ok = case.variant("Result", Selector::method("Ok", [SelectorSlot::Positional]).expect("Ok"));
    let err = case.variant("Result", Selector::method("Err", [SelectorSlot::Positional]).expect("Err"));
    assert_eq!(ok.constructor.as_ref().expect("Ok constructor").parameters[0].field, ok.fields[0].id);
    assert_eq!(err.constructor.as_ref().expect("Err constructor").parameters[0].field, err.fields[0].id);
    assert_ne!(ok.exact_case_template, err.exact_case_template);
}

#[test]
fn adt_constr_06_exact_constructor_and_family_keep_distinct_member_identity() {
    let case = analyze_adt("data Animal { Dog Dog() Dog(_ name: String) }\n");
    let info = case.enum_info("Animal");
    let family = case.family_id("Animal", "Dog");
    assert_eq!(info.variant_families.as_ref(), std::slice::from_ref(&family));
    assert!(info.variants.iter().all(|variant| variant.family() == Some(family.clone())));
    assert_eq!(info.variants.len(), 3);
}

#[test]
fn adt_constr_07_payload_constructor_keeps_unmentioned_owner_parameter_underconstrained() {
    let fixture = Fixture::new(
        r#"
data Result<T, E> {
  Ok(_ value: T) -> Result<T, E>
  Err(_ error: E) -> Result<T, E>
}

class Probe {
  Self.run() -> Unit {
    let value = Result::Ok(1)
  }
}
"#,
    );
    let run = fixture.callable("Probe", "run", DispatchSide::Class);
    let call = fixture.expression(run, "Result::Ok(1)");
    assert_eq!(call.knowledge, TypeKnowledge::Unknown(UnknownReason::UnderconstrainedTypeVariable));
    assert!(matches!(call.status, AnalysisStatus::Blocked(_)));
}

#[test]
fn adt_constr_08_context_selects_all_result_constructor_parameters() {
    let fixture = Fixture::new(
        r#"
data Result<T, E> {
  Ok(_ value: T) -> Result<T, E>
  Err(_ error: E) -> Result<T, E>
}

class Probe {
  Self.run() -> Unit {
    let value: Result<Int, String> = Result::Ok(1)
  }
}
"#,
    );
    let run = fixture.callable("Probe", "run", DispatchSide::Class);
    let call = fixture.expression(run, "Result::Ok(1)");
    let enum_type = match fixture.analysis.snapshot.store.get(call.knowledge.ty().expect("contextual constructor result")) {
        TypeData::ExactCase { enum_type, .. } => *enum_type,
        other => panic!("expected exact constructor case, got {other:?}"),
    };
    fixture.assert_type(enum_type, applied("Result", [fixture.ty("Int").into(), fixture.ty("String").into()]));
    assert!(matches!(call.status, AnalysisStatus::Ready));
}

#[test]
fn adt_constr_09_nullary_constructor_uses_result_context_for_owner_parameter() {
    let fixture = Fixture::new(
        r#"
data Option<T> {
  Some(_ value: T) -> Option<T>
  None() -> Option<T>
}

class Probe {
  Self.run() -> Unit {
    let value: Option<Int> = Option::None()
  }
}
"#,
    );
    let run = fixture.callable("Probe", "run", DispatchSide::Class);
    let call = fixture.expression(run, "Option::None()");
    let enum_type = match fixture.analysis.snapshot.store.get(call.knowledge.ty().expect("contextual nullary result")) {
        TypeData::ExactCase { enum_type, .. } => *enum_type,
        other => panic!("expected exact constructor case, got {other:?}"),
    };
    fixture.assert_type(enum_type, applied("Option", [fixture.ty("Int").into()]));
}

#[test]
fn adt_constr_10_nullary_constructor_without_context_remains_underconstrained() {
    let fixture = Fixture::new(
        r#"
data Option<T> {
  Some(_ value: T) -> Option<T>
  None() -> Option<T>
}

class Probe {
  Self.run() -> Unit {
    let value = Option::None()
  }
}
"#,
    );
    let run = fixture.callable("Probe", "run", DispatchSide::Class);
    let call = fixture.expression(run, "Option::None()");
    assert_eq!(call.knowledge, TypeKnowledge::Unknown(UnknownReason::UnderconstrainedTypeVariable));
    assert!(matches!(call.status, AnalysisStatus::Blocked(_)));
    fixture.assert_diagnostic(DiagnosticCode::GenericInferenceUnderconstrained, 1);
}

#[test]
fn adt_constr_11_unresolved_payload_type_blocks_without_object_fallback() {
    let fixture = Fixture::new(
        r#"
data Broken<T> {
  Value(_ payload: MissingType) -> Broken<T>
}

class Probe {
  Self.run() -> Unit {
    let family = &Broken::Value...
  }
}
"#,
    );
    let run = fixture.callable("Probe", "run", DispatchSide::Class);
    let family = fixture.expression(run, "&Broken::Value...");
    assert_eq!(family.knowledge.ty(), None);
    assert!(matches!(family.knowledge, TypeKnowledge::Unknown(UnknownReason::InferenceBlocked)));
    assert!(
        matches!(family.status, AnalysisStatus::Blocked(_) | AnalysisStatus::Invalid(_)),
        "unexpected family status: {:?}",
        family.status
    );
    fixture.assert_diagnostic(DiagnosticCode::AssociatedMemberMissing, 1);
}

#[test]
fn adt_constr_12_value_specialized_data_constructor_preserves_static_argument() {
    let source = r#"
data Packet<N: Int>(bytes: Int)

class Probe {
  Self.run() -> Packet<3> {
    Packet<3>(3)
  }
}
"#;
    let parsed = telos_ast::parse(source, 0);
    assert!(parsed.errors.is_empty(), "parse errors: {:#?}", parsed.errors);
    let run_expression = parsed
        .program
        .statements
        .iter()
        .find_map(|statement| {
            let Statement::Class(class) = statement else {
                return None;
            };
            if class.name != "Probe" {
                return None;
            }
            class.members.iter().find_map(|member| {
                let ClassMember::Method(method) = member else {
                    return None;
                };
                if method.name != "run" {
                    return None;
                }
                method.body.statements()?.iter().find_map(|statement| match statement {
                    Statement::Expr { expr, .. } => Some(expr),
                    _ => None,
                })
            })
        })
        .expect("Probe.run expression");
    let Expr::MethodCall(primary_call) = run_expression else {
        panic!("expected primary applied-form call, got {run_expression:#?}");
    };
    assert_eq!(primary_call.method, "call");
    assert!(primary_call.method_range.is_none());
    let Expr::TypeForm(receiver) = &primary_call.object else {
        panic!("expected TypeForm receiver, got {:#?}", primary_call.object);
    };
    let TypeAnnotationExpr::Application { origin, arguments, .. } = &receiver.expr else {
        panic!("expected applied Packet type form, got {:#?}", receiver.expr);
    };
    assert!(matches!(&origin.expr, TypeAnnotationExpr::Reference(reference) if reference.root == "Packet"));
    assert!(matches!(
        arguments.as_slice(),
        [GenericArgumentSyntax::Value(value)]
            if matches!(&**value, Expr::Int { digits, .. } if digits == "3")
    ));

    let fixture = Fixture::new(source);
    let run = fixture.callable("Probe", "run", DispatchSide::Class);
    let call = fixture.expression(run, "Packet<3>(3)");
    let result_type = call.knowledge.ty().unwrap_or_else(|| {
        let diagnostics = fixture.analysis.snapshot.all_diagnostics().collect::<Vec<_>>();
        panic!("specialized data constructor result is absent; call={call:#?}; diagnostics={diagnostics:#?}");
    });
    let TypeData::Applied { arguments, .. } = fixture.analysis.snapshot.store.get(result_type) else {
        panic!("expected an applied Packet result, got {:?}", fixture.analysis.snapshot.store.get(result_type));
    };
    assert_eq!(arguments.len(), 1);
    let StaticArgument::Value(value) = arguments[0] else {
        panic!("expected Packet's static value argument to remain canonical, got {:?}", arguments[0]);
    };
    assert_eq!(fixture.analysis.snapshot.store.format_value(value), "3");
}

#[test]
fn ordinary_constructor_infers_from_formal_parameter_types_not_argument_position() {
    let fixture = Fixture::new(
        r#"
class Pair<A, B> {
  init Self(_ second: B, _ first: A) {}
}

class Probe {
  Self.run() -> Unit {
    let value = Pair("text", 1)
  }
}
"#,
    );
    let run = fixture.callable("Probe", "run", DispatchSide::Class);
    let value = fixture.binding(run, "value");
    fixture.assert_type(
        value.current.ty().expect("constructor result"),
        applied("Pair", [fixture.ty("Int").into(), fixture.ty("String").into()]),
    );
}
