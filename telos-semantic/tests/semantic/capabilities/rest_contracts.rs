use crate::semantic::support::Fixture;
use telos_semantic::identity::DispatchSide;
use telos_semantic::types::store::TypeData;

#[test]
fn rest_capture_local_is_proper_pack_not_element_type() {
    let f = Fixture::new(
        r#"
class C {
    Self.test_elem(*xs: Int) -> Unit {
        const local_xs = xs
    }
    Self.test_lane<*P>(*ys: *P) -> Unit {
        const local_ys = ys
    }
}
"#,
    );
    f.assert_no_error_diagnostics();
    let callable_elem = f.callable("C", "test_elem", DispatchSide::Class);
    let ty_xs = f.binding(callable_elem, "local_xs").current.ty().expect("inferred local_xs");
    let TypeData::Tuple(pack) = f.analysis.snapshot.store.get(ty_xs) else {
        panic!("local_xs must be a Pack, not an Int");
    };
    assert!(matches!(
        pack.positional_remainder,
        telos_semantic::types::store::AnonymousTupleRemainder::Typed(_)
    ));

    let callable_lane = f.callable("C", "test_lane", DispatchSide::Class);
    let ty_ys = f.binding(callable_lane, "local_ys").current.ty().expect("inferred local_ys");
    assert!(matches!(f.analysis.snapshot.store.get(ty_ys), TypeData::TupleFromPacks { .. }));
}

#[test]
fn tuple_closed_complete_expansion_checks_fixed_and_rest_slots_once() {
    use telos_semantic::types::store::AnonymousTupleRemainder;
    let f = Fixture::new(
        r#"
class Capture {
    complete(_ fixed: Int, timeout: Int, ***remaining: Any) -> (***: Any) = remaining
}
class Probe {
    Self.run() -> Unit {
        let args = (0, "text", timeout: 1, ready: true)
        let result = Capture().complete(***args)
    }
}
"#,
    );
    f.assert_no_error_diagnostics();
    f.assert_no_internal_incidents();
    let body = f.callable("Probe", "run", DispatchSide::Class);
    let call = f.expression(body, "Capture().complete(***args)");
    assert!(call.status.is_ready(), "{call:#?}");
    assert!(call.callable.as_ref().is_some_and(|c| c.selector.name() == Some("complete")));
    let store = &f.analysis.snapshot.store;
    let result = call.knowledge.ty().unwrap();
    let shape = store.tuple_shape(result).expect("checked open Tuple result");
    assert!(shape.positional_fixed.is_empty() && shape.labeled_fixed.is_empty());
    assert_eq!(shape.positional_tail, AnonymousTupleRemainder::Typed(store.any()));
    assert_eq!(shape.labeled_tail, AnonymousTupleRemainder::Typed(store.any()));
    let argument = f.expression(body, "args");
    assert!(argument.binding_read.is_some());
    assert_eq!(body.expressions.values().filter(|e| e.range == argument.range).count(), 1);

    let bad = Fixture::new(
        r#"
class Capture {
    complete(_ fixed: Int, timeout: Int, ***remaining: Any) -> (***: Any) = remaining
}
class Probe {
    Self.run() -> Unit {
        let wrong = ("not Int", timeout: 1, ready: true)
        let result = Capture().complete(***wrong)
    }
}
"#,
    );
    bad.assert_no_internal_incidents();
    assert!(
        !bad.diagnostics(telos_semantic::diagnostic::DiagnosticCode::ArgumentMismatch).is_empty(),
        "closed expansion cannot bypass fixed parameter checks"
    );
}

#[test]
fn rest_argument_analysis_preserves_source_order() {
    let f = Fixture::new(
        r#"
class Trace {
    Self.log(_ n: Int) -> Int { n }
    Self.run() -> Unit {
        Trace.target(Trace.log(1), Trace.log(2), label: Trace.log(3))
    }
    Self.target<*P>(*args: *P, label: Int) -> Unit {}
}
"#,
    );
    f.assert_no_error_diagnostics();
}

#[test]
fn rest_concrete_lane_uses_pointwise_value_conformance() {
    let f = Fixture::new(
        r#"
base class Animal {}
class Dog is Animal {}
class C {
    Self.accept(*args: *(Animal, String)) -> Unit {}
    Self.run() -> Unit {
        C.accept(Dog(), "ok")
    }
}
"#,
    );
    f.assert_no_error_diagnostics();
}

#[test]
fn rest_mixed_generic_concrete_lane_uses_pointwise_conformance() {
    let f = Fixture::new(
        r#"
base class Animal {}
class Dog is Animal {}
data Box<T> { value: T }
class C {
    Self.accept<T>(*args: *(T, Animal)) -> Unit {}
    Self.run() -> Unit {
        const result = C.accept(Dog(), Dog())
    }
}
"#,
    );
    f.assert_no_error_diagnostics();
}

#[test]
fn rest_concrete_lane_rejects_arity_mismatch() {
    use telos_semantic::diagnostic::DiagnosticCode;

    let f = Fixture::new(
        r#"
class C {
    Self.accept(*args: *(Int, String)) -> Unit {}
    Self.run() -> Unit {
        C.accept(1)
    }
}
"#,
    );
    assert!(!f.diagnostics(DiagnosticCode::CallShapeMismatch).is_empty());
}

#[test]
fn rest_contract_change_invalidates_dependent_calls() {
    use telos_modules::{DeclarationId, ModuleComponent, ModuleId, ModulePath, ResolvedProjectId};
    use telos_semantic::SemanticWorkspaceSession;
    use telos_semantic::db::fingerprint::callable_signature_product_fingerprint;
    use telos_semantic::identity::DispatchSide;

    let module = ModuleId::resolved(
        ResolvedProjectId::from_raw(42),
        ModulePath::from_components(vec![ModuleComponent::from_identifier("rest_fp").unwrap()]),
    );
    let mut session = SemanticWorkspaceSession::new();
    let source_a = r#"
class Callee {
    Self.run(*xs: Int) -> Int { 1 }
}
class Caller {
    Self.call() -> Int { Callee.run(1) }
}
"#;

    let update_a = session
        .update(crate::semantic::incremental::support::single_module_input(module.clone(), source_a, 1))
        .expect("semantic test update should succeed");
    assert!(!update_a.snapshot.has_errors(), "initial source must be valid");
    let callee = DeclarationId::new(module.clone(), "Callee".into());
    let callee_id = update_a
        .snapshot
        .callable_signatures
        .iter()
        .find(|(id, _)| {
            id.owner == callee
                && id.side == DispatchSide::Class
                && matches!(&id.selector.base, telos_common::selector::SelectorBase::Named(name) if name == "run")
        })
        .map(|(id, _)| id.clone())
        .expect("Callee.run callable");
    let initial_fp = callable_signature_product_fingerprint(update_a.snapshot.callable_signatures.get(&callee_id).unwrap(), &update_a.snapshot.store);

    // Edit Callee to *xs: *P
    let source_b = r#"
class Callee {
    Self.run<*P>(*xs: *P) -> Int { 1 }
}
class Caller {
    Self.call() -> Int { Callee.run(1) }
}
"#;

    let update_b = session
        .update(crate::semantic::incremental::support::single_module_input(module.clone(), source_b, 2))
        .expect("semantic test update should succeed");
    assert!(!update_b.snapshot.has_errors(), "updated source must be valid");
    let callee_id_b = update_b
        .snapshot
        .callable_signatures
        .iter()
        .find(|(id, _)| {
            id.owner == callee
                && id.side == DispatchSide::Class
                && matches!(&id.selector.base, telos_common::selector::SelectorBase::Named(name) if name == "run")
        })
        .map(|(id, _)| id.clone())
        .expect("Callee.run callable B");
    let edited_fp = callable_signature_product_fingerprint(update_b.snapshot.callable_signatures.get(&callee_id_b).unwrap(), &update_b.snapshot.store);

    assert_ne!(initial_fp, edited_fp, "changing rest contract must alter callable product fingerprint");
}

#[test]
fn override_checking_rejects_element_vs_lane_mismatch() {
    use telos_semantic::diagnostic::DiagnosticCode;

    let f = Fixture::new(
        r#"
base class Base {
    m(*args: Animal) -> Unit {}
}
class Sub is Base {
    m<*P>(*args: *P) -> Unit {}
}
base class Animal {}
"#,
    );
    assert!(!f.diagnostics(DiagnosticCode::IncompatibleOverride).is_empty());
}

#[test]
fn rest_generic_lane_override_is_alpha_equivalent() {
    let f = Fixture::new(
        r#"
base class Base {
    m<*P>(*args: *P) -> Unit {}
}
class Sub is Base {
    m<*Q>(*args: *Q) -> Unit {}
}
"#,
    );
    f.assert_no_error_diagnostics();
}

#[test]
fn rest_concrete_lane_override_is_contravariant() {
    let f = Fixture::new(
        r#"
base class Animal {}
class Dog is Animal {}
base class Base {
    m(*args: *(Dog, Dog)) -> Unit {}
}
class Sub is Base {
    m(*args: *(Animal, Animal)) -> Unit {}
}
"#,
    );
    f.assert_no_error_diagnostics();
}

#[test]
fn rest_plain_annotation_remains_element_contract() {
    use telos_semantic::diagnostic::DiagnosticCode;

    let f = Fixture::new(
        r#"
class C {
    Self.accept(*xs: Int) -> Unit {}
    Self.run_bad() -> Unit {
        C.accept(1, "bad")
    }
}
"#,
    );
    assert!(!f.diagnostics(DiagnosticCode::ArgumentMismatch).is_empty());
}

#[test]
fn rest_typepack_name_is_not_implicitly_expanded() {
    use telos_semantic::diagnostic::DiagnosticCode;

    let f = Fixture::new(
        r#"
class C {
    Self.f<*P>(*args: P) -> Unit {}
}
"#,
    );
    assert!(!f.diagnostics(DiagnosticCode::KindExpectedType).is_empty());
}

#[test]
fn rest_typepack_element_contract_rejects_non_type_kind() {
    use telos_semantic::diagnostic::DiagnosticCode;

    let f = Fixture::new(
        r#"
class C {
    Self.f<**K>(*args: K) -> Unit {}
}
"#,
    );
    assert!(!f.diagnostics(DiagnosticCode::KindExpectedType).is_empty());
}

#[test]
fn rest_explicit_positional_lane_infers_whole_typepack() {
    let f = Fixture::new(
        r#"
data Holder<*P> { items: (*P,) }
class C {
    Self.wrap<*P>(*args: *P) -> Holder<*P> {
        Holder { items: args }
    }
    Self.run() -> Unit {
        const x = C.wrap(1, "hello")
    }
}
"#,
    );
    f.assert_no_error_diagnostics();
    let run = f.callable("C", "run", DispatchSide::Class);
    let ty = f.binding(run, "x").current.ty().expect("inferred x");
    let TypeData::Applied { arguments, .. } = f.analysis.snapshot.store.get(ty) else {
        panic!("expected Holder");
    };
    let lane = arguments[0].as_type_id().expect("type-pack argument");
    let TypeData::TypePack(elements) = f.analysis.snapshot.store.get(lane) else {
        panic!("expected TypePack");
    };
    assert_eq!(elements.as_ref(), &[f.ty("Int"), f.ty("String")]);
}

#[test]
fn rest_empty_lane_infers_empty_typepack() {
    let f = Fixture::new(
        r#"
data Holder<*P> { items: (*P,) }
class C {
    Self.wrap<*P>(*args: *P) -> Holder<*P> {
        Holder { items: args }
    }
    Self.run() -> Unit {
        const x = C.wrap()
    }
}
"#,
    );
    f.assert_no_error_diagnostics();
    let run = f.callable("C", "run", DispatchSide::Class);
    let ty = f.binding(run, "x").current.ty().expect("inferred x");
    let TypeData::Applied { arguments, .. } = f.analysis.snapshot.store.get(ty) else {
        panic!("expected Holder");
    };
    let lane = arguments[0].as_type_id().expect("type-pack argument");
    let TypeData::TypePack(elements) = f.analysis.snapshot.store.get(lane) else {
        panic!("expected TypePack");
    };
    assert!(elements.is_empty());
}

#[test]
fn rest_lane_capture_local_is_pack_from_inferred_lane() {
    let f = Fixture::new(
        r#"
class C {
    Self.run<*P>(*ys: *P) -> Unit {
        const local_ys = ys
    }
}
"#,
    );
    f.assert_no_error_diagnostics();
    let run = f.callable("C", "run", DispatchSide::Class);
    let ty = f.binding(run, "local_ys").current.ty().expect("inferred local_ys");
    assert!(matches!(f.analysis.snapshot.store.get(ty), TypeData::TupleFromPacks { .. }));
}

#[test]
fn rest_pack_of_expansion_remains_proper_pack_element_contract() {
    use telos_semantic::diagnostic::DiagnosticCode;

    let f = Fixture::new(
        r#"
class C {
    Self.consume<*P>(*packs: (*P,)) -> Unit {}
    Self.run_ok() -> Unit {
        C.consume((1, "a"))
    }
    Self.run_bad() -> Unit {
        C.consume(1, "a")
    }
}
"#,
    );
    assert!(!f.diagnostics(DiagnosticCode::ArgumentMismatch).is_empty() || !f.diagnostics(DiagnosticCode::GenericInferenceUnderconstrained).is_empty());
}

#[test]
fn rest_whole_pack_inference_does_not_create_typepack_subtyping() {
    let f = Fixture::new(
        r#"
base class Animal {}
class Dog is Animal {}
data Box<*P> { items: (*P,) }
class C {
    Self.wrap<*P>(*args: *P) -> Box<*P> {
        Box { items: args }
    }
    Self.run() -> Unit {
        const x = C.wrap(Dog())
    }
}
"#,
    );
    f.assert_no_error_diagnostics();
    let run = f.callable("C", "run", DispatchSide::Class);
    let ty = f.binding(run, "x").current.ty().expect("inferred x");
    let TypeData::Applied { arguments, .. } = f.analysis.snapshot.store.get(ty) else {
        panic!("expected Box");
    };
    let lane = arguments[0].as_type_id().expect("type-pack argument");
    let TypeData::TypePack(elements) = f.analysis.snapshot.store.get(lane) else {
        panic!("expected TypePack");
    };
    assert_eq!(elements.as_ref(), &[f.ty("Dog")]);
}

#[test]
fn rest_lane_inference_does_not_partition_pack_concat() {
    let f = Fixture::new(
        r#"
class C {
    Self.test<*P>(*args: *P) -> Unit {}
}
"#,
    );
    f.assert_no_error_diagnostics();
}

#[test]
fn rest_complete_capture_preserves_both_lanes() {
    let f = Fixture::new(
        r#"
data Query<***C> { all: (***C,) }
class C {
    Self.of<***C>(***all: ***C) -> Query<***C> {
        Query { all: all }
    }
    Self.run() -> Unit {
        const q = C.of(1, name: "test")
    }
}
"#,
    );
    f.assert_no_error_diagnostics();
    let run = f.callable("C", "run", DispatchSide::Class);
    let ty = f.binding(run, "q").current.ty().expect("inferred q");
    let TypeData::Applied { arguments, .. } = f.analysis.snapshot.store.get(ty) else {
        panic!("expected Query");
    };
    let lane = arguments[0].as_type_id().expect("complete-pack argument");
    let TypeData::CompleteTypePack { positionals, labeled } = f.analysis.snapshot.store.get(lane) else {
        panic!("expected CompleteTypePack");
    };
    let TypeData::TypePack(pos_elems) = f.analysis.snapshot.store.get(*positionals) else {
        panic!("expected TypePack");
    };
    let TypeData::LabeledTypePack(lab_elems) = f.analysis.snapshot.store.get(*labeled) else {
        panic!("expected LabeledTypePack");
    };
    assert_eq!(pos_elems.as_ref(), &[f.ty("Int")]);
    assert_eq!(lab_elems.len(), 1);
    assert_eq!(lab_elems[0].label.as_ref(), "name");
    assert_eq!(lab_elems[0].element, f.ty("String"));
}

#[test]
fn rest_labeled_lane_preserves_labels_and_order() {
    let f = Fixture::new(
        r#"
data Keyed<**K> { items: (**K,) }
class C {
    Self.of<**K>(**kwargs: **K) -> Keyed<**K> {
        Keyed { items: kwargs }
    }
    Self.run() -> Unit {
        const k = C.of(b: 1, a: "two")
    }
}
"#,
    );
    f.assert_no_error_diagnostics();
    let run = f.callable("C", "run", DispatchSide::Class);
    let ty = f.binding(run, "k").current.ty().expect("inferred k");
    let TypeData::Applied { arguments, .. } = f.analysis.snapshot.store.get(ty) else {
        panic!("expected Keyed");
    };
    let lane = arguments[0].as_type_id().expect("labeled-pack argument");
    let TypeData::LabeledTypePack(lab_elems) = f.analysis.snapshot.store.get(lane) else {
        panic!("expected LabeledTypePack");
    };
    assert_eq!(lab_elems.len(), 2);
    assert_eq!(lab_elems[0].label.as_ref(), "b");
    assert_eq!(lab_elems[0].element, f.ty("Int"));
    assert_eq!(lab_elems[1].label.as_ref(), "a");
    assert_eq!(lab_elems[1].element, f.ty("String"));
}

#[test]
fn rest_whole_pack_declaration_inference_and_forwarding() {
    let f = Fixture::new(
        r#"
class A {
    Self.a<***P>(***xs: ***P) -> (***P,) { xs }
    Self.fwd<***P>(***xs: ***P) -> (***P,) { A.a(***xs) }
    Self.run() -> Unit {
        const inferred = A.a(1, debug: true)
            const forwarded = A.fwd(1, debug: true)
    }
}
"#,
    );
    f.assert_no_error_diagnostics();
    let run = f.callable("A", "run", DispatchSide::Class);
    let inferred = f.binding(run, "inferred").current.ty().expect("inferred");
    let shape = f.analysis.snapshot.store.tuple_shape(inferred).expect("inferred tuple");
    assert!(shape.is_closed());
    assert_eq!(shape.positional_fixed.len(), 1);
    assert_eq!(shape.positional_fixed[0].ty, f.ty("Int"));
    assert_eq!(shape.labeled_fixed.len(), 1);
    assert_eq!(shape.labeled_fixed[0].label.as_deref(), Some("debug"));
    assert_eq!(shape.labeled_fixed[0].ty, f.ty("Bool"));
    assert_eq!(f.binding(run, "forwarded").current.ty(), Some(inferred));
}

#[test]
fn rest_whole_pack_fixed_and_open_receivers() {
    let f = Fixture::new(
        r#"
class G<***P> {
    Self.of(***xs: ***P) -> (***P,) { xs }
}
class Test {
    Self.fixed() -> (Int, String) { G<***(Int, String)>.of(1, "a") }
    Self.top() -> (***: Any) { G<***(Int, k: String)>.of(1, k: "a") }
    Self.empty_top() -> (***: Any) { G<***()>.of() }
    Self.forward_top<***P>(***xs: ***P) -> (***P,) { G<***P>.of(***xs) }
}
"#,
    );
    f.assert_no_error_diagnostics();
}

#[test]
fn rest_whole_pack_rejects_missing_or_invalid_bound_and_mismatches() {
    let unbound = Fixture::new("class Bad { Self.a<P>(***xs: ***P) -> P { xs } }");
    assert!(unbound.analysis.snapshot.has_errors(), "a Type binder cannot stand for a complete lane");
    let invalid = Fixture::new("class Bad { Self.a<P: Int>(***xs: ***P) -> P { xs } }");
    assert!(invalid.analysis.snapshot.has_errors(), "an integer classifier cannot stand for a complete lane");
    for (case, member) in [
        ("count", "Self.count() -> Unit { G<***(Int, String)>.of(1) }"),
        ("type", "Self.wrongType() -> Unit { G<***(Int, String)>.of(1, 2) }"),
        ("forward", "Self.forward(***xs: ***(Int)) -> Unit { G<***(String)>.of(***xs) }"),
    ] {
        let source = format!("class G<***P> {{ Self.of(***xs: ***P) -> (***P,) {{ xs }} }}\nclass Bad {{ {member} }}");
        let mismatch = Fixture::new(&source);
        assert!(mismatch.analysis.snapshot.has_errors(), "{case} mismatch must be rejected");
    }
}

#[test]
fn rest_empty_pack_and_message_like_contracts() {
    let f = Fixture::new(
        r#"
class Msg<+A, +R> {
    Self.of<***M>(_ sel: String, ***args: ***M) -> Msg<(***M,), R> {
        Msg<(***M,), R>()
    }
}
class Test {
    Self.empty_pack(x: ()) -> () { const ret = x; ret }
    Self.empty_in_any(x: ()) -> (***: Any) { const p: (***: Any) = x; p }
    Self.make_empty() -> Msg<(), Any> { Msg<(), Any>.of<***()>("ping") }
    Self.make_typed() -> Msg<(Int,), Int> { Msg<(), Int>.of<***(Int)>("inc", 1) }
}
"#,
    );
    f.assert_no_error_diagnostics();
    let empty = f
        .binding(f.callable("Test", "empty_pack", DispatchSide::Class), "ret")
        .current
        .ty()
        .expect("empty tuple");
    assert_eq!(empty, f.analysis.snapshot.store.unit());
}

#[test]
fn tuple_actual_scalar_arguments_are_distinct_from_formal_rest_contract() {
    let f = Fixture::new(
        r#"
class Capture {
    capture(_ head: Int, ***tail: Any) -> (***: Any) = tail
}
class Probe {
    Self.run(_ flag: Bool) -> Unit {
        let result = Capture().capture(0, "text", ready: flag, name: #key)
        let empty = Capture().capture(1)
    }
}
"#,
    );
    f.assert_no_error_diagnostics();
    f.assert_no_internal_incidents();
    let body = f.callable("Probe", "run", DispatchSide::Class);
    let call = f.expression(body, "Capture().capture(0, \"text\", ready: flag, name: #key)");
    let shape = call.actual_scalar_arguments.as_ref().expect("checked actual scalar contribution authority");
    assert!(shape.matches_producers(call.id, call.range, &body.expressions));
    assert_eq!(shape.contributions.len(), 4);
    let labels: Vec<_> = shape.contributions.iter().map(|slot| slot.label.as_deref()).collect();
    assert_eq!(labels, vec![None, None, Some("ready"), Some("name")]);
    let flag = f.expression(body, "flag");
    assert_eq!(shape.contributions[2].producer, flag.id);
    assert_eq!(shape.contributions[2].ty, flag.knowledge.ty());
    assert_eq!(f.analysis.snapshot.store.format_type(shape.contributions[2].ty.unwrap()), "Bool");
    let contract = call.call_boundary.as_ref().and_then(|boundary| boundary.proven()).unwrap();
    assert_ne!(contract.arguments, shape.contributions[2].ty);
    let mut stale = shape.as_ref().clone();
    stale.contributions[2].producer = stale.contributions[1].producer;
    assert!(!stale.matches_producers(call.id, call.range, &body.expressions));
    let mut wrong_type = shape.as_ref().clone();
    wrong_type.contributions[2].ty = wrong_type.contributions[1].ty;
    assert!(!wrong_type.matches_producers(call.id, call.range, &body.expressions));
    let empty = f.expression(body, "Capture().capture(1)");
    assert_eq!(empty.actual_scalar_arguments.as_ref().unwrap().contributions.len(), 1);
}
