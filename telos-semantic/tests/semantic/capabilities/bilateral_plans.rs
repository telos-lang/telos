use crate::semantic::support::Fixture;
use telos_common::selector::{Selector, SelectorSlot};
use telos_semantic::bilateral::{
    BilateralResultTransform, CandidateBinding, CandidatePreference, DeclineEvidence, EntryEvidence, OrientationPlan, RefutationEvidence, ResidualReason,
    ResultEvidence,
};
use telos_semantic::checker::analysis::SemanticDependency;
use telos_semantic::identity::{CallableId, DispatchSide};

fn plus_direct() -> Selector {
    Selector::method("+", vec![SelectorSlot::Positional]).unwrap()
}

fn plus_reflected() -> Selector {
    Selector::method("+", vec![SelectorSlot::Label("from".to_string())]).unwrap()
}

fn admitted_callable(plan: &OrientationPlan) -> &CallableId {
    match plan {
        OrientationPlan::Admitted { binding, .. } => binding.callable(),
        other => panic!("expected admitted orientation, got {other:#?}"),
    }
}

#[test]
fn both_viable_orientations_keep_direct_first_and_check_the_reflected_result() {
    let f = Fixture::new(
        r#"
class DirectResult {}
class ReflectedResult {}

class Operand {
  init Self() {}
  +(_ other: Operand) -> DirectResult { DirectResult() }
  +(from other: Operand) -> ReflectedResult { ReflectedResult() }
}

class Probe {
  run(left: Operand, right: Operand) -> DirectResult {
    left + right
  }
}
"#,
    );
    let run = f.callable("Probe", "run", DispatchSide::Instance);
    let plan = f.expression(run, "left + right").bilateral_dispatch.as_ref().expect("bilateral plan");
    let operand = f.decl("Operand");
    assert_eq!(plan.operator, "+");
    assert_eq!(plan.preference, CandidatePreference::DirectFirst);
    assert_eq!(plan.reflected_transform, BilateralResultTransform::Identity);
    assert_eq!(plan.result_type, Some(f.ty("DirectResult")));
    assert_eq!(
        admitted_callable(&plan.direct),
        &CallableId::new(operand.clone(), plus_direct(), DispatchSide::Instance)
    );
    assert_eq!(
        admitted_callable(&plan.reflected),
        &CallableId::new(operand, plus_reflected(), DispatchSide::Instance)
    );
    match &plan.direct {
        OrientationPlan::Admitted { result, entry, .. } => {
            assert_eq!(*result, ResultEvidence::StaticallyProven(f.ty("DirectResult")));
            assert_eq!(*entry, EntryEvidence::Proven);
        }
        other => panic!("{other:#?}"),
    }
    match &plan.reflected {
        OrientationPlan::Admitted { result, .. } => {
            assert_eq!(
                *result,
                ResultEvidence::RuntimeChecked {
                    expected: Some(f.ty("DirectResult"))
                }
            );
        }
        other => panic!("{other:#?}"),
    }
    assert!(plan.may_decline(), "unknown candidate behavior is MayDecline");
}

#[test]
fn open_receiver_type_mismatch_is_not_a_refutation() {
    let f = Fixture::new(
        r#"
class ReflectedResult {}

class Operand {
  init Self() {}
  +(from other: Int) -> ReflectedResult { ReflectedResult() }
}

class Probe {
  run() -> ReflectedResult {
    let right = Operand()
    1 + right
  }
}
"#,
    );
    let run = f.callable("Probe", "run", DispatchSide::Instance);
    let plan = f.expression(run, "1 + right").bilateral_dispatch.as_ref().expect("bilateral plan");
    assert_eq!(
        admitted_callable(&plan.reflected),
        &CallableId::new(f.decl("Operand"), plus_reflected(), DispatchSide::Instance)
    );
    match &plan.reflected {
        OrientationPlan::Admitted { result, .. } => assert_eq!(*result, ResultEvidence::StaticallyProven(f.ty("ReflectedResult"))),
        other => panic!("{other:#?}"),
    }
    // Direct `Int.+(Operand)` is type-level unlikely, but a type-level
    // mismatch alone is not a proof usable for elimination yet.
    assert!(plan.direct.is_executable(), "direct orientation must remain executable: {plan:#?}");
    if let OrientationPlan::Admitted { entry, .. } = &plan.direct {
        assert_eq!(*entry, EntryEvidence::RuntimeGuard);
    }
}

#[test]
fn rhs_strict_subtype_reflected_override_is_reflected_first() {
    let f = Fixture::new(
        r#"
class DirectResult {}
class ReflectedResult {}

base class BaseOperand {
  init Self() {}
  +(_ other: BaseOperand) -> DirectResult { DirectResult() }
}

class SubOperand is BaseOperand {
  init Self() { super() }
  +(from other: BaseOperand) -> ReflectedResult { ReflectedResult() }
}

class Probe {
  run(left: BaseOperand, right: SubOperand) -> ReflectedResult {
    left + right
  }
}
"#,
    );
    let run = f.callable("Probe", "run", DispatchSide::Instance);
    let plan = f.expression(run, "left + right").bilateral_dispatch.as_ref().expect("bilateral plan");
    assert_eq!(plan.preference, CandidatePreference::ReflectedFirst);
    assert_eq!(
        admitted_callable(&plan.reflected),
        &CallableId::new(f.decl("SubOperand"), plus_reflected(), DispatchSide::Instance)
    );
    assert_eq!(
        admitted_callable(&plan.direct),
        &CallableId::new(f.decl("BaseOperand"), plus_direct(), DispatchSide::Instance)
    );
}

#[test]
fn dynamic_operands_leave_both_orientations_residual() {
    let f = Fixture::new(
        r#"
class Probe {
  run(a: Dynamic, b: Dynamic) -> Dynamic {
    a + b
  }
}
"#,
    );
    let run = f.callable("Probe", "run", DispatchSide::Instance);
    let plan = f.expression(run, "a + b").bilateral_dispatch.as_ref().expect("bilateral plan");
    for orientation in [&plan.direct, &plan.reflected] {
        match orientation {
            OrientationPlan::Residual { reason, decline, .. } => {
                assert_eq!(*reason, ResidualReason::DynamicReceiver);
                assert_eq!(*decline, DeclineEvidence::MayDecline);
            }
            other => panic!("expected residual, got {other:#?}"),
        }
    }
}

#[test]
fn open_hierarchy_miss_is_residual_not_refuted() {
    let f = Fixture::new(
        r#"
class Root {
  init Self() {}
}

class Probe {
  run(a: Root, b: Root) -> Dynamic {
    a + b
  }
}
"#,
    );
    let run = f.callable("Probe", "run", DispatchSide::Instance);
    let plan = f.expression(run, "a + b").bilateral_dispatch.as_ref().expect("bilateral plan");
    for orientation in [&plan.direct, &plan.reflected] {
        match orientation {
            OrientationPlan::Residual { reason, .. } => assert_eq!(*reason, ResidualReason::NoStaticRoute),
            other => panic!("a subclass may legally supply the route; got {other:#?}"),
        }
        assert!(orientation.is_executable());
    }
}

#[test]
fn unilateral_operator_publishes_no_bilateral_plan() {
    let f = Fixture::new(
        r#"
class Probe {
  run(a: Int, b: Int) -> Bool {
    a == b
  }
}
"#,
    );
    let run = f.callable("Probe", "run", DispatchSide::Instance);
    assert!(
        f.expression(run, "a == b").bilateral_dispatch.is_none(),
        "`==` is not a bilateral send in the registry and publishes no plan"
    );
}

#[test]
fn explicit_send_publishes_no_bilateral_plan() {
    let f = Fixture::new(
        r#"
class Operand {
  init Self() {}
  +(_ other: Operand) -> Operand { other }
}

class Probe {
  run(a: Operand, b: Operand) -> Operand {
    a.+(b)
  }
}
"#,
    );
    let run = f.callable("Probe", "run", DispatchSide::Instance);
    assert!(f.expression(run, "a.+(b)").bilateral_dispatch.is_none());
}

#[test]
fn comparison_registry_uses_labeled_from_reflected_selector() {
    let f = Fixture::new(
        r#"
class Probe {
  run(a: Dynamic, b: Dynamic) -> Dynamic {
    a <=> b
  }
}
"#,
    );
    let run = f.callable("Probe", "run", DispatchSide::Instance);
    let plan = f.expression(run, "a <=> b").bilateral_dispatch.as_ref().expect("bilateral plan");
    assert_eq!(plan.operator, "<=>");
    assert_eq!(plan.reflected_transform, BilateralResultTransform::Identity);
    match &plan.reflected {
        OrientationPlan::Residual { selector, .. } => assert_eq!(selector, &Selector::method("<=>", vec![SelectorSlot::Label("from".to_string())]).unwrap()),
        other => panic!("{other:#?}"),
    }
}

#[test]
fn closed_nominal_miss_on_both_operands_is_refuted_with_proof() {
    let f = Fixture::new(
        r#"
data Point(x: Int, y: Int)

class Probe {
  run(a: Point, b: Point) -> Dynamic {
    a + b
  }
}
"#,
    );
    let run = f.callable("Probe", "run", DispatchSide::Instance);
    let plan = f.expression(run, "a + b").bilateral_dispatch.as_ref().expect("bilateral plan");
    let point = f.decl("Point");
    for orientation in [&plan.direct, &plan.reflected] {
        match orientation {
            OrientationPlan::Refuted {
                proof: RefutationEvidence::ClosedReceiverMiss { receiver },
            } => assert_eq!(receiver, &point),
            other => panic!("a data receiver cannot be subclassed, so its miss is a proof; got {other:#?}"),
        }
        assert!(!orientation.is_executable());
    }
    assert!(
        plan.validity.dependencies.contains(&SemanticDependency::DataDeclaration(point)),
        "the refutation must publish the declaration it relied on: {:#?}",
        plan.validity
    );
}

#[test]
fn reflected_only_proof_refutes_direct_and_admits_reflected() {
    let f = Fixture::new(
        r#"
data Point(x: Int)
class Scaled {}

class Operand {
  init Self() {}
  +(from other: Point) -> Scaled { Scaled() }
}

class Probe {
  run(left: Point, right: Operand) -> Scaled {
    left + right
  }
}
"#,
    );
    let run = f.callable("Probe", "run", DispatchSide::Instance);
    let plan = f.expression(run, "left + right").bilateral_dispatch.as_ref().expect("bilateral plan");
    assert!(matches!(
        &plan.direct,
        OrientationPlan::Refuted {
            proof: RefutationEvidence::ClosedReceiverMiss { .. }
        }
    ));
    assert_eq!(
        admitted_callable(&plan.reflected),
        &CallableId::new(f.decl("Operand"), plus_reflected(), DispatchSide::Instance)
    );
    assert!(plan.reflected.is_executable());
}

#[test]
fn open_class_candidate_binds_virtually_and_closed_receiver_binds_exactly() {
    let f = Fixture::new(
        r#"
class Open {
  init Self() {}
  +(_ other: Open) -> Open { other }
}

data Pair(a: Int)
impl Pair {
  +(_ other: Pair) -> Pair { other }
}

class Probe {
  open(a: Open, b: Open) -> Open { a + b }
  closed(a: Pair, b: Pair) -> Pair { a + b }
}
"#,
    );
    let open = f.callable("Probe", "open", DispatchSide::Instance);
    let plan = f.expression(open, "a + b").bilateral_dispatch.as_ref().expect("bilateral plan");
    match &plan.direct {
        OrientationPlan::Admitted { binding, .. } => assert!(matches!(binding, CandidateBinding::Virtual { .. }), "{binding:#?}"),
        other => panic!("{other:#?}"),
    }
    let closed = f.callable("Probe", "closed", DispatchSide::Instance);
    let plan = f.expression(closed, "a + b").bilateral_dispatch.as_ref().expect("bilateral plan");
    match &plan.direct {
        OrientationPlan::Admitted { binding, .. } => assert!(matches!(binding, CandidateBinding::Exact(_)), "{binding:#?}"),
        other => panic!("{other:#?}"),
    }
}

#[test]
fn candidate_with_lexical_unsupported_may_decline() {
    let f = Fixture::new(
        r#"
class Operand {
  init Self() {}
  +(_ other: Operand) -> Operand {
    if false { return other }
    unsupported()
  }
}

class Probe {
  run(a: Operand, b: Operand) -> Operand {
    a + b
  }
}
"#,
    );
    let run = f.callable("Probe", "run", DispatchSide::Instance);
    let plan = f.expression(run, "a + b").bilateral_dispatch.as_ref().expect("bilateral plan");
    assert!(plan.direct.may_decline(), "{plan:#?}");
    assert!(plan.may_decline());
}

#[test]
fn plan_validity_records_the_dispatch_dependencies_of_open_receivers() {
    let f = Fixture::new(
        r#"
class Operand {
  init Self() {}
  +(_ other: Operand) -> Operand { other }
}

class Probe {
  run(a: Operand, b: Operand) -> Operand {
    a + b
  }
}
"#,
    );
    let run = f.callable("Probe", "run", DispatchSide::Instance);
    let plan = f.expression(run, "a + b").bilateral_dispatch.as_ref().expect("bilateral plan");
    assert!(
        !plan.validity.dependencies.is_empty(),
        "a plan that consulted dispatch must publish what it read"
    );
}
