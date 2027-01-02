//! Exact cases are carried by the solved parameter, never by the last argument
//! or by the presence of an unrelated literal in the inference graph.

use crate::semantic::support::Fixture;
use telos_semantic::checker::analysis::GenericCallConformanceSource;
use telos_semantic::types::parameter::TypeTerm;
use telos_semantic::{DiagnosticCode, DispatchSide, TypeData};

fn application(body: &str) -> Fixture {
    Fixture::new(&format!(
        r#"
trait Tagged {{ tag -> Int }}
data Status {{ Ready Waiting }}
impl Tagged for Status::Ready {{ tag -> Int {{ 1 }} }}
class Consumer {{
  Self.direct<T>(_ marker: T) -> Int where T |= Tagged {{ marker.tag }}
  Self.pair<T>(_ first: T, _ second: T) -> Int where T |= Tagged {{ first.tag + second.tag }}
  Self.choose<T, U>(_ marker: T) -> U where T |= Tagged {{ throw Error("signature only") }}
  Self.use<U>(_ value: U, _ witness: U) -> U {{ value }}
  Self.run(_ root: Status) -> Unit {{
    let ready: Status::Ready = Status::Ready
    let waiting: Status::Waiting = Status::Waiting
    {body}
  }}
}}
"#
    ))
}

#[test]
fn missing_case_witness_is_a_child_error_even_without_a_literal() {
    for argument in ["waiting", "Status::Ready", "root"] {
        let child = format!("Consumer.choose({argument})");
        let f = application(&format!("let value = Consumer.use({child}, 42)"));
        let run = f.callable("Consumer", "run", DispatchSide::Class);
        let call = f.expression(run, &child);
        let errors = f.diagnostics(DiagnosticCode::GenericConstraintUnsatisfied);
        assert_eq!(errors.len(), 1, "{argument}: {:?}", f.analysis.snapshot.diagnostics);
        assert_eq!(errors[0].primary_range, call.range);
        assert!(call.status.is_invalid());
        assert!(call.call_specialization.is_none());
        assert!(f.diagnostics(DiagnosticCode::GenericInferenceUnderconstrained).is_empty());
    }
}

#[test]
fn deferred_proof_keeps_child_and_parent_specializations_distinct() {
    let f = application("let result = Consumer.use(Consumer.choose(ready), 42)");
    f.assert_no_error_diagnostics();
    let run = f.callable("Consumer", "run", DispatchSide::Class);
    let child = f.expression(run, "Consumer.choose(ready)");
    let inner = child.call_specialization.as_ref().unwrap();
    assert_eq!(child.knowledge.ty(), Some(f.ty("Int")), "{:?}", child.knowledge);
    let outer = f
        .expression(run, "Consumer.use(Consumer.choose(ready), 42)")
        .call_specialization
        .as_ref()
        .unwrap();
    assert_eq!(inner.callable, f.callable_id("Consumer", "choose", DispatchSide::Class));
    assert_eq!(outer.callable, f.callable_id("Consumer", "use", DispatchSide::Class));
    assert_eq!(outer.bindings.len(), 1);
    assert!(outer.conformances.is_empty());
    assert_eq!(inner.bindings.len(), 2);
    assert_eq!(inner.conformances.len(), 1);
    assert_eq!(
        inner.conformances[0].callee_conformance.subject,
        TypeTerm::Canonical(f.binding(run, "ready").current.ty().unwrap())
    );
}

#[test]
fn immediate_calls_do_not_infer_a_case_from_trait_satisfiability() {
    for expr in [
        "Consumer.direct(Status::Ready)",
        "Consumer.direct(Status::Waiting)",
        "Consumer.direct(waiting)",
        "Consumer.direct(root)",
        "Consumer.direct<Status>(ready)",
    ] {
        let f = application(&format!("let invalid = {expr}"));
        let run = f.callable("Consumer", "run", DispatchSide::Class);
        let call = f.expression(run, expr);
        assert!(call.call_specialization.is_none(), "{expr}");
        assert!(
            f.diagnostics(DiagnosticCode::GenericConstraintUnsatisfied)
                .iter()
                .any(|d| d.primary_range == call.range),
            "{expr}: {:?}",
            f.analysis.snapshot.diagnostics
        );
    }
}

#[test]
fn shared_parameter_cannot_steal_a_single_arguments_case_witness() {
    for args in ["waiting, ready", "ready, waiting", "root, ready", "ready, root"] {
        let expr = format!("Consumer.pair({args})");
        let f = application(&format!("let invalid = {expr}"));
        let run = f.callable("Consumer", "run", DispatchSide::Class);
        assert!(f.expression(run, &expr).call_specialization.is_none(), "{expr}");
        assert!(
            [DiagnosticCode::GenericInferenceConflict, DiagnosticCode::GenericConstraintUnsatisfied]
                .into_iter()
                .any(|code| !f.diagnostics(code).is_empty()),
            "{expr}: {:?}",
            f.analysis.snapshot.diagnostics
        );
    }
}

#[test]
fn applied_case_keeps_its_identity_for_both_case_and_sum_heads() {
    let f = Fixture::new(
        r#"
trait Whole {}
trait Partial {}
data Packet<T> {
  Value(_ item: T)
  Empty
}
impl<T> Whole for Packet<T> {}
impl Partial for Packet<Int>::Value(_) {}
class Consumer {
  Self.combine<T>(_ packet: T) -> Int where T |= Whole, T |= Partial { 42 }
  Self.run() -> Unit {
    let packet: Packet<Int>::Value(_) = Packet<Int>::Value(5)
    let result = Consumer.combine(packet)
  }
}
"#,
    );
    f.assert_no_error_diagnostics();
    let run = f.callable("Consumer", "run", DispatchSide::Class);
    let exact = f.binding(run, "packet").current.ty().unwrap();
    assert!(matches!(f.analysis.snapshot.store.get(exact), TypeData::ExactCase { .. }));
    let selected = f.expression(run, "Consumer.combine(packet)").call_specialization.as_ref().unwrap();
    assert_eq!(selected.conformances.len(), 2);
    for proof in &selected.conformances {
        let GenericCallConformanceSource::Exact { evidence } = &proof.source else {
            panic!("expected an exact witness")
        };
        assert_eq!(proof.callee_conformance.subject, TypeTerm::Canonical(exact));
        assert_eq!(evidence.exact_target, exact);
    }
}

#[test]
fn a_failing_sibling_prevents_deferred_specialization_publication() {
    let f = application("let bad = Consumer.use(Consumer.choose(ready), Consumer.use(Consumer.choose(waiting), 42))");
    let run = f.callable("Consumer", "run", DispatchSide::Class);
    assert_eq!(f.diagnostics(DiagnosticCode::GenericConstraintUnsatisfied).len(), 1);
    for child in ["Consumer.choose(ready)", "Consumer.choose(waiting)"] {
        assert!(f.expression(run, child).call_specialization.is_none(), "{child}");
    }
}

#[test]
fn overlapping_root_and_case_heads_do_not_choose_by_specificity() {
    let f = Fixture::new(
        r#"
trait Tagged {}
data Status { Ready Waiting }
impl Tagged for Status {}
impl Tagged for Status::Ready {}
class Consumer {
  Self.check<T>(_ marker: T) -> Int where T |= Tagged { 42 }
  Self.run() -> Unit {
    let ready: Status::Ready = Status::Ready
    let wrong = Consumer.check(ready)
  }
}
"#,
    );
    let run = f.callable("Consumer", "run", DispatchSide::Class);
    let call = f.expression(run, "Consumer.check(ready)");
    assert!(f.analysis.snapshot.has_errors());
    assert!(call.call_specialization.is_none());
    assert!(
        f.diagnostics(DiagnosticCode::GenericConstraintUnsatisfied)
            .iter()
            .any(|d| d.primary_range == call.range)
    );
}

#[test]
fn exact_return_and_explicit_type_argument_have_the_same_witness() {
    let f = application(
        r#"
    let make = || { ready }
    let fromReturn = Consumer.direct(make())
    let contextual = Consumer.direct<Status::Ready>(Status::Ready)
"#,
    );
    f.assert_no_error_diagnostics();
    let run = f.callable("Consumer", "run", DispatchSide::Class);
    let returned = f.expression(run, "Consumer.direct(make())").call_specialization.as_ref().unwrap();
    let explicit = f
        .expression(run, "Consumer.direct<Status::Ready>(Status::Ready)")
        .call_specialization
        .as_ref()
        .unwrap();
    assert_eq!(returned, explicit);
    assert_eq!(returned.conformances.len(), 1);
}

#[test]
fn exact_witness_cannot_cross_applied_sum_arguments_or_sibling_tags() {
    let f = Fixture::new(
        r#"
trait Tagged {}
data Packet<T> {
  Value(_ item: T)
  Empty
}
impl Tagged for Packet<Int>::Value(_) {}
class Consumer {
  Self.check<T>(_ packet: T) -> Int where T |= Tagged { 42 }
  Self.run() -> Unit {
    let different: Packet<String>::Value(_) = Packet<String>::Value("other")
    let empty: Packet<Int>::Empty = Packet<Int>::Empty
    let a = Consumer.check(different)
    let b = Consumer.check(empty)
  }
}
"#,
    );
    let run = f.callable("Consumer", "run", DispatchSide::Class);
    let errors = f.diagnostics(DiagnosticCode::GenericConstraintUnsatisfied);
    assert_eq!(errors.len(), 2, "{:?}", f.analysis.snapshot.diagnostics);
    for expr in ["Consumer.check(different)", "Consumer.check(empty)"] {
        let call = f.expression(run, expr);
        assert!(errors.iter().any(|d| d.primary_range == call.range));
        assert!(call.call_specialization.is_none());
    }
}

#[test]
fn generic_witness_only_exists_where_the_flow_proves_the_case() {
    let f = application(
        r#"
    if root is Status::Ready {
      let selected = Consumer.direct(root)
    }
    let rejected = Consumer.direct<Status>(root)
"#,
    );
    let run = f.callable("Consumer", "run", DispatchSide::Class);
    let selected = f.expression(run, "Consumer.direct(root)");
    let rejected = f.expression(run, "Consumer.direct<Status>(root)");
    assert!(selected.call_specialization.is_some());
    assert!(rejected.call_specialization.is_none());
    assert_eq!(f.diagnostics(DiagnosticCode::GenericConstraintUnsatisfied).len(), 1);
}

#[test]
fn deferred_case_and_static_length_keep_distinct_argument_categories() {
    use telos_semantic::types::store::StaticArgument;

    let f = Fixture::new(
        r#"
trait Tagged {}
data Status { Ready Waiting }
impl Tagged for Status::Ready {}
class Consumer {
  Self.choose<T, U, N: Int>(_ values: Vector<Int, N>, _ marker: T) -> U where T |= Tagged { throw Error("signature only") }
  Self.use<U>(_ value: U, _ witness: U) -> U { witness }
  Self.run() -> Unit {
    let ready: Status::Ready = Status::Ready
    let answer = Consumer.use(Consumer.choose(<Int, 2>[1, 2], ready), 42)
  }
}
"#,
    );
    f.assert_no_error_diagnostics();
    let run = f.callable("Consumer", "run", DispatchSide::Class);
    let child = f.expression(run, "Consumer.choose(<Int, 2>[1, 2], ready)");
    let exact = f.binding(run, "ready").current.ty().unwrap();
    let store = &f.analysis.snapshot.store;
    let selected = child.call_specialization.as_ref().unwrap();
    assert_eq!(selected.bindings.len(), 3);
    for &(parameter, argument) in &selected.bindings {
        match store.type_parameter(parameter).name.as_ref() {
            "T" => assert_eq!(argument, StaticArgument::Term(exact)),
            "U" => assert_eq!(argument, StaticArgument::Term(f.ty("Int"))),
            "N" => assert_eq!(store.int_argument_value(argument).unwrap().to_bigint(), 2.into()),
            name => panic!("unexpected binding {name}"),
        }
    }
    assert_eq!(selected.conformances.len(), 1);
    assert_eq!(selected.conformances[0].callee_conformance.subject, TypeTerm::Canonical(exact));
    assert_eq!(child.knowledge.ty(), Some(f.ty("Int")));
    assert!(run.sequence_literals.contains_key(&f.expression(run, "<Int, 2>[1, 2]").id));
}

#[test]
fn sum_receiver_view_does_not_widen_the_trait_arguments() {
    let f = Fixture::new(
        r#"
trait Gate<T> {}
data Status { Ready Waiting }
impl Gate<Status> for Status {}
class Consumer {
  Self.whole<T>(_ marker: T) -> Int where T |= Gate<Status> { 1 }
  Self.same<T>(_ marker: T) -> Int where T |= Gate<T> { 2 }
  Self.run() -> Unit {
    let ready: Status::Ready = Status::Ready
    let accepted = Consumer.whole(ready)
    let rejected = Consumer.same(ready)
  }
}
"#,
    );
    let run = f.callable("Consumer", "run", DispatchSide::Class);
    let exact = f.binding(run, "ready").current.ty().unwrap();
    let selected = f.expression(run, "Consumer.whole(ready)").call_specialization.as_ref().unwrap();
    assert_eq!(selected.conformances.len(), 1);
    assert_eq!(selected.conformances[0].callee_conformance.subject, TypeTerm::Canonical(exact));
    let rejected = f.expression(run, "Consumer.same(ready)");
    assert!(rejected.call_specialization.is_none());
    let errors = f.diagnostics(DiagnosticCode::GenericConstraintUnsatisfied);
    assert_eq!(errors.len(), 1, "{:?}", f.analysis.snapshot.diagnostics);
    assert_eq!(errors[0].primary_range, rejected.range);
}

#[test]
fn an_exact_trait_argument_does_not_match_a_request_for_the_applied_root() {
    let f = Fixture::new(
        r#"
trait Gate<T> {}
data Packet<T> {
  Value(_ item: T)
  Empty
}
impl Gate<Packet<Int>::Value(_)> for Packet<Int> {}
class Consumer {
  Self.same<T>(_ packet: T) -> Int where T |= Gate<T> { 1 }
  Self.whole<T>(_ packet: T) -> Int where T |= Gate<Packet<Int>> { 2 }
  Self.run() -> Unit {
    let exact: Packet<Int>::Value(_) = Packet<Int>::Value(1)
    let accepted = Consumer.same(exact)
    let rejected = Consumer.whole(exact)
  }
}
"#,
    );
    let run = f.callable("Consumer", "run", DispatchSide::Class);
    let accepted = f.expression(run, "Consumer.same(exact)");
    assert!(accepted.call_specialization.is_some());
    let rejected = f.expression(run, "Consumer.whole(exact)");
    assert!(rejected.call_specialization.is_none());
    let errors = f.diagnostics(DiagnosticCode::GenericConstraintUnsatisfied);
    assert_eq!(errors.len(), 1, "{:?}", f.analysis.snapshot.diagnostics);
    assert_eq!(errors[0].primary_range, rejected.range);
}

#[test]
fn sum_root_self_returning_trait_does_not_leak_exact_case_through_trait_or_generic_routes() {
    let f = Fixture::new(
        r#"
data Shape { Dot Box }
trait Dup {
  dup() -> Self
}
impl Dup for Shape {
  dup() -> Self { Shape::Box }
}

class Probe {
  Self.dupGeneric<T>(_ x: T) -> T where T |= Dup { x.dup() }
  Self.run() -> Unit {
    let d: Shape::Dot = Shape::Dot
    let okDirect: Shape = d.dup()
    let badDirect: Shape::Dot = d.dup()
    let badGeneric = Probe.dupGeneric(d)
    let okExplicit: Shape = Probe.dupGeneric<Shape>(d)
    let okFresh: Shape = Probe.dupGeneric(Shape::Dot)
    let erased: any Dup = d
    let okErased: any Dup = erased.dup()
  }
}
"#,
    );
    let run = f.callable("Probe", "run", DispatchSide::Class);
    assert_eq!(f.expression(run, "d.dup()").knowledge.ty(), Some(f.ty("Shape")));
    assert_eq!(f.binding(run, "okDirect").current.ty(), Some(f.ty("Shape")));
    assert_eq!(f.binding(run, "okExplicit").current.ty(), Some(f.ty("Shape")));
    assert_eq!(f.binding(run, "okFresh").current.ty(), Some(f.ty("Shape")));
    assert_eq!(
        f.diagnostics(DiagnosticCode::BindingInitializerMismatch).len(),
        1,
        "direct trait call on Shape::Dot must return Shape, not Shape::Dot: {:?}",
        f.analysis.snapshot.diagnostics
    );
    let unsatisfied = f.diagnostics(DiagnosticCode::GenericConstraintUnsatisfied);
    assert_eq!(
        unsatisfied.len(),
        1,
        "generic route must reject Shape::Dot |= Dup from sum-root impl: {:?}",
        f.analysis.snapshot.diagnostics
    );
    assert_eq!(unsatisfied[0].primary_range, f.expression(run, "Probe.dupGeneric(d)").range);
}

#[test]
fn case_specific_self_returning_trait_and_contravariant_root_traits_remain_valid() {
    let f = Fixture::new(
        r#"
data Shape { Dot Box }
trait Dup {
  dup() -> Self
}
trait Show {
  show -> String
}
trait Same {
  same(_ other: Self) -> Bool
}
trait SubDup |= Show {
  subDup() -> Self
}
impl Dup for Shape::Dot {
  dup() -> Self { Shape::Dot }
}
impl SubDup for Shape {
  show -> String { "shape" }
  subDup() -> Self { Shape::Box }
}
impl Same for Shape {
  same(_ other: Shape) -> Bool { true }
}

class Probe {
  Self.dupIt<T>(_ x: T) -> T where T |= Dup { x.dup() }
  Self.showIt<T>(_ x: T) -> String where T |= Show { x.show }
  Self.sameIt<T>(_ a: T, _ b: T) -> Bool where T |= Same { a.same(b) }
  Self.subIt<T>(_ x: T) -> T where T |= SubDup { x.subDup() }
  Self.run() -> Unit {
    let d: Shape::Dot = Shape::Dot
    let directCase: Shape::Dot = d.dup()
    let genericCase: Shape::Dot = Probe.dupIt(d)
    let shownDirect: String = d.show
    let shownGeneric: String = Probe.showIt(d)
    let sameDirect: Bool = d.same(Shape::Box)
    let sameGeneric: Bool = Probe.sameIt(d, d)
    let rejectedSub = Probe.subIt(d)
  }
}
"#,
    );
    let run = f.callable("Probe", "run", DispatchSide::Class);
    let exact_dot = f.binding(run, "d").current.ty().unwrap();
    assert_eq!(f.binding(run, "directCase").current.ty(), Some(exact_dot));
    assert_eq!(f.binding(run, "genericCase").current.ty(), Some(exact_dot));
    assert_eq!(f.binding(run, "shownGeneric").current.ty(), Some(f.ty("String")));
    assert_eq!(f.binding(run, "sameGeneric").current.ty(), Some(f.ty("Bool")));
    let unsatisfied = f.diagnostics(DiagnosticCode::GenericConstraintUnsatisfied);
    assert_eq!(unsatisfied.len(), 1, "{:?}", f.analysis.snapshot.diagnostics);
    assert_eq!(unsatisfied[0].primary_range, f.expression(run, "Probe.subIt(d)").range);
    assert!(
        f.diagnostics(DiagnosticCode::BindingInitializerMismatch).is_empty(),
        "{:?}",
        f.analysis.snapshot.diagnostics
    );
}

#[test]
fn generic_inherent_enum_root_self_specializes_to_applied_sum_not_case() {
    let f = Fixture::new(
        r#"
data Boxed<T> {
  Full(_ item: T)
  Empty
}
impl<T> Boxed<T> {
  dup() -> Self { Boxed<T>::Empty }
}
impl<T> Boxed<T>::Full(_) {
  keepCase() -> Self { self }
}

class Probe {
  Self.run() -> Unit {
    let full: Boxed<Int>::Full(_) = Boxed<Int>::Full(1)
    let okRoot: Boxed<Int> = full.dup()
    let badCase: Boxed<Int>::Full(_) = full.dup()
    let okCase: Boxed<Int>::Full(_) = full.keepCase()
  }
}
"#,
    );
    let run = f.callable("Probe", "run", DispatchSide::Class);
    assert_eq!(
        f.diagnostics(DiagnosticCode::BindingInitializerMismatch).len(),
        1,
        "generic root dup() must return Boxed<Int>, rejecting Boxed<Int>::Full(_): {:?}",
        f.analysis.snapshot.diagnostics
    );
    let ok_ty = f.binding(run, "okRoot").current.ty().unwrap();
    assert!(
        matches!(f.analysis.snapshot.store.get(ok_ty), TypeData::Applied { .. }),
        "expected specialized Boxed<Int>, got {:?}",
        f.analysis.snapshot.store.get(ok_ty)
    );
    let exact_ty = f.binding(run, "full").current.ty().unwrap();
    assert_eq!(f.binding(run, "okCase").current.ty(), Some(exact_ty));
}
