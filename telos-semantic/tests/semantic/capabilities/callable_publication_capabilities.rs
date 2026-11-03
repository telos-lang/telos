use crate::semantic::support::{Fixture, known, union};
use telos_semantic::diagnostic::DiagnosticCode;
use telos_semantic::identity::DispatchSide;

/// P7 migration: a method without an explicit result contract is rejected
/// instead of publishing a body-inferred return union.
#[test]
fn method_without_result_annotation_is_rejected() {
    let f = Fixture::new(
        r#"
class Animal {}
class Cat is Animal { init Self() {} }
class Dog is Animal { init Self() {} }
class Factory {
  Self.make(_ flag: Bool) {
    if flag { Cat.new() } else { Dog.new() }
  }
}
class Probe {
  Self.run(_ flag: Bool) -> Unit {
    let x = Factory.make(flag)
  }
}
"#,
    );
    assert!(f.analysis.snapshot.has_errors(), "missing method result annotation must be rejected");
    f.assert_no_internal_incidents();
}

/// LAW: broad public return contract accepts narrower branch evidence.
#[test]
fn explicit_broad_return_contract_preserves_narrow_branch_evidence() {
    let f = Fixture::new(
        r#"
class Animal {}
class Cat is Animal { init Self() {} }
class Dog is Animal { init Self() {} }
class Factory {
  Self.make(_ flag: Bool) -> Animal {
    if flag { Cat.new() } else { Dog.new() }
  }
}
"#,
    );
    let animal = f.ty("Animal");
    let cat = f.ty("Cat");
    let dog = f.ty("Dog");
    let make_id = f.callable_id("Factory", "make", DispatchSide::Class);
    let surface = f.analysis.snapshot.surfaces.get(&f.decl("Factory")).expect("Factory surface");
    let signature = surface.get_callable(DispatchSide::Class, &make_id.selector).expect("Factory.make signature");
    assert_eq!(signature.return_type.ty(), Some(animal), "public return contract must remain Animal");
    let make = f.callable("Factory", "make", DispatchSide::Class);
    f.assert_expression_established(f.expression(make, "Cat.new()"), cat);
    f.assert_expression_established(f.expression(make, "Dog.new()"), dog);
    f.assert_no_diagnostic(DiagnosticCode::ReturnMismatch);
    f.assert_normal_return(
        make,
        known(union([cat.into(), dog.into()]))
            .established()
            .origin(telos_semantic::EvidenceOrigin::Flow),
    );
    f.assert_no_error_diagnostics();
}

#[test]
fn one_bad_return_branch_is_refuted_without_rewriting_branch_fact() {
    let f = Fixture::new(
        r#"
class Animal {}
class Cat is Animal { init Self() {} }
class Factory {
  Self.make(_ flag: Bool) -> Animal {
    if flag { Cat.new() } else { "bad" }
  }
}
"#,
    );
    let cat = f.ty("Cat");
    let string_ty = f.ty("String");
    let make = f.callable("Factory", "make", DispatchSide::Class);
    f.assert_expression_established(f.expression(make, "Cat.new()"), cat);
    f.assert_expression_established(f.expression(make, "\"bad\""), string_ty);
    assert_eq!(f.diagnostics(DiagnosticCode::ReturnMismatch).len(), 1);
}

#[test]
fn recursive_methods_without_declared_results_are_rejected() {
    let f = Fixture::new(
        r#"
class Probe {
  Self.f() { g() }
  Self.g() { f() }
}
"#,
    );
    assert!(f.analysis.snapshot.has_errors(), "mutually recursive methods must declare result types");
}
#[test]
fn self_recursive_method_without_declared_result_is_rejected() {
    let f = Fixture::new("class Probe { Self.loop() { Probe.loop() } }\n");
    assert!(f.analysis.snapshot.has_errors(), "a self-recursive method must declare its result type");
}
#[test]
fn non_result_recursive_calls_do_not_form_callable_result_cycles() {
    let f = Fixture::new(
        r#"
class Probe {
  Self.selfCall() -> Int { Probe.selfCall(); 1 }

  Self.left() -> Int { Probe.right(); 1 }

  Self.right() -> Int { Probe.left(); 2 }

  Self.localCall() -> Int {
    let value = Probe.localCall()
    value
  }
}
"#,
    );
    let int_ty = f.ty("Int");
    for name in ["selfCall", "left", "right"] {
        let signature = f
            .analysis
            .snapshot
            .callable_signatures
            .get(&f.callable_id("Probe", name, DispatchSide::Class))
            .expect("callable signature");
        assert_eq!(
            signature.published_return_knowledge().ty(),
            Some(int_ty),
            "{name} should publish its independent literal result"
        );
    }
    let local_signature = f
        .analysis
        .snapshot
        .callable_signatures
        .get(&f.callable_id("Probe", "localCall", DispatchSide::Class))
        .expect("local call signature");
    assert_eq!(local_signature.published_return_knowledge().ty(), Some(int_ty));
    let local_analysis = f.callable("Probe", "localCall", DispatchSide::Class);
    assert_eq!(local_analysis.exits.normal_returns[0].direct_result_dependency.as_ref(), None);
    assert!(f.diagnostics(DiagnosticCode::CallableResultCycle).is_empty());
}

#[test]
fn explicit_mutual_recursive_publication_uses_declared_results() {
    let f = Fixture::new(
        r#"
class Probe {
  Self.f() -> Int { g() }

  Self.g() -> Int { f() }
}
"#,
    );
    let int_ty = f.ty("Int");
    let f_id = f.callable_id("Probe", "f", DispatchSide::Class);
    let g_id = f.callable_id("Probe", "g", DispatchSide::Class);
    for callable_id in [&f_id, &g_id] {
        let signature = f
            .analysis
            .snapshot
            .callable_signatures
            .get(callable_id)
            .expect("explicit mutual-recursion signature");
        assert_eq!(signature.declared_return.canonical_type(), Some(int_ty));
        assert_eq!(signature.published_return_knowledge().ty(), Some(int_ty));
    }

    let f_body = f.callable("Probe", "f", DispatchSide::Class);
    let g_body = f.callable("Probe", "g", DispatchSide::Class);
    for (caller, source) in [(f_body, "g()"), (g_body, "f()")] {
        let call = f.expression(caller, source);
        assert_eq!(call.knowledge.ty(), Some(int_ty), "mutual recursive call `{source}`: {call:#?}");
    }
    assert!(
        f.diagnostics(DiagnosticCode::CallableResultCycle).is_empty(),
        "declared results are authoritative seeds"
    );
    f.assert_no_error_diagnostics();
}
