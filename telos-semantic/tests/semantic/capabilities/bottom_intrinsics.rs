use crate::semantic::support::Fixture;
use telos_semantic::bottom_intrinsic::BottomIntrinsic;
use telos_semantic::diagnostic::DiagnosticCode;
use telos_semantic::identity::{CallableId, DeclarationId, DispatchSide, module_behavior_declaration};

#[test]
fn valid_zero_arg_bottom_intrinsics_publish_never_and_no_ordinary_identity() {
    let f = Fixture::new(
        r#"
class Probe {
  Self.stub() -> Int {
    unimplemented()
  }

  Self.refuse() -> String {
    unsupported()
  }

  Self.impossible() -> Bool {
    unreachable()
  }
}

fn modStub() -> Int {
  unimplemented()
}

fn modRefuse() -> Int {
  unsupported()
}

fn modImpossible() -> Int {
  unreachable()
}
"#,
    );
    f.assert_no_error_diagnostics();
    let never = f.analysis.snapshot.store.never();

    let stub = f.callable("Probe", "stub", DispatchSide::Class);
    let stub_expr = f.expression(stub, "unimplemented()");
    assert_eq!(stub_expr.bottom_intrinsic, Some(BottomIntrinsic::Unimplemented));
    assert_eq!(stub_expr.knowledge.ty(), Some(never));
    assert!(stub_expr.callable.is_none());
    assert!(stub_expr.binding_read.is_none());
    assert!(stub.exits.normal_returns.is_empty());

    let refuse = f.callable("Probe", "refuse", DispatchSide::Class);
    let refuse_expr = f.expression(refuse, "unsupported()");
    assert_eq!(refuse_expr.bottom_intrinsic, Some(BottomIntrinsic::Unsupported));
    assert_eq!(refuse_expr.knowledge.ty(), Some(never));
    assert!(refuse_expr.callable.is_none());
    assert!(refuse_expr.binding_read.is_none());
    assert!(refuse.exits.normal_returns.is_empty());

    let impossible = f.callable("Probe", "impossible", DispatchSide::Class);
    let impossible_expr = f.expression(impossible, "unreachable()");
    assert_eq!(impossible_expr.bottom_intrinsic, Some(BottomIntrinsic::Unreachable));
    assert_eq!(impossible_expr.knowledge.ty(), Some(never));
    assert!(impossible_expr.callable.is_none());
    assert!(impossible_expr.binding_read.is_none());
    assert!(impossible.exits.normal_returns.is_empty());
    assert!(impossible.exits.throws.is_empty());

    let mod_owner = module_behavior_declaration(f.module.clone());
    for (name, expected_intrinsic) in [
        ("modStub", BottomIntrinsic::Unimplemented),
        ("modRefuse", BottomIntrinsic::Unsupported),
        ("modImpossible", BottomIntrinsic::Unreachable),
    ] {
        let selector = telos_common::selector::Selector::method(name, []).unwrap();
        let id = CallableId::new(mod_owner.clone(), selector, DispatchSide::Instance);
        let analysis = f.analysis.snapshot.callable_analyses.get(&id).expect("module function analysis");
        let expr = f.expression(analysis, &format!("{}()", expected_intrinsic.name()));
        assert_eq!(expr.bottom_intrinsic, Some(expected_intrinsic));
        assert_eq!(expr.knowledge.ty(), Some(never));
        assert!(expr.callable.is_none());
        assert!(expr.binding_read.is_none());
    }
}

#[test]
fn bottom_intrinsics_participate_in_branch_joins_match_and_assignment_flow() {
    let f = Fixture::new(
        r#"
class Probe {
  Self.branchJoin(_ flag: Bool) -> Int {
    let value = if flag {
      42
    } else {
      unimplemented()
    }
    value
  }

  Self.definiteAssign(_ flag: Bool) -> Int {
    let mut assigned: Int = 0
    if flag {
      assigned = 7
    } else {
      unsupported()
    }
    assigned
  }

  Self.matchJoin(_ flag: Bool) -> String {
    match flag {
      Bool::True => "ok"
      Bool::False => unreachable()
    }
  }
}
"#,
    );
    f.assert_no_error_diagnostics();
    let int_ty = f.ty("Int");
    let string_ty = f.ty("String");

    let branch = f.callable("Probe", "branchJoin", DispatchSide::Class);
    f.assert_binding_type(branch, "value", int_ty);

    let assign = f.callable("Probe", "definiteAssign", DispatchSide::Class);
    f.assert_binding_type(assign, "assigned", int_ty);

    let match_join = f.callable("Probe", "matchJoin", DispatchSide::Class);
    let match_expr = f.expression(
        match_join,
        "match flag {\n      Bool::True => \"ok\"\n      Bool::False => unreachable()\n    }",
    );
    assert_eq!(match_expr.knowledge.ty(), Some(string_ty));
}

#[test]
fn nested_closure_retains_member_context_and_latent_bottom_type() {
    let f = Fixture::new(
        r#"
class Probe {
  Self.withClosures(_ flag: Bool) -> Int {
    let a = || { unsupported() }
    let b = || { unimplemented() }
    let c = || { unreachable() }
    if flag {
      a()
    }
    10
  }
}
"#,
    );
    f.assert_no_error_diagnostics();
    let with_closures = f.callable("Probe", "withClosures", DispatchSide::Class);
    assert_eq!(with_closures.exits.normal_returns.len(), 1);
    let expr_u = f.expression(with_closures, "unsupported()");
    assert_eq!(expr_u.bottom_intrinsic, Some(BottomIntrinsic::Unsupported));
}

#[test]
fn wrong_arity_and_closure_arguments_are_rejected_without_publishing_intrinsic_authority() {
    let f = Fixture::new(
        r#"
class Probe {
  Self.badArity() -> Unit {
    unsupported(1)
    unimplemented(reason: "later")
    unreachable(|| { 1 })
  }
}
"#,
    );
    let diags = f.diagnostics(DiagnosticCode::CallShapeMismatch);
    assert_eq!(diags.len(), 3, "expected 3 CallShapeMismatch diagnostics, got: {diags:#?}");
    let bad = f.callable("Probe", "badArity", DispatchSide::Class);
    for text in ["unsupported(1)", "unimplemented(reason: \"later\")", "unreachable(|| { 1 })"] {
        let expr = f.expression(bad, text);
        assert!(expr.bottom_intrinsic.is_none());
        assert!(expr.callable.is_none());
    }
}

#[test]
fn first_class_value_use_is_rejected_for_all_three_intrinsics() {
    let f = Fixture::new(
        r#"
class Probe {
  Self.badValues() -> Unit {
    let a = unimplemented
    let b = unsupported
    let c = unreachable
  }
}
"#,
    );
    let diags = f.diagnostics(DiagnosticCode::NameUnresolved);
    assert_eq!(diags.len(), 3, "expected 3 NameUnresolved diagnostics, got: {diags:#?}");
}

#[test]
fn local_parameter_and_module_function_shadowing_are_rejected_and_cannot_shadow_call() {
    let f = Fixture::new(
        r#"
fn unsupported() -> Int { 42 }
fn unimplemented(_ x: Int) -> Int { x }

class Probe {
  Self.shadow(_ unreachable: Int) -> Int {
    let unsupported = 1
    let unimplemented = 2
    unsupported()
  }
}
"#,
    );
    let redeclared = f.diagnostics(DiagnosticCode::BindingRedeclared);
    assert!(
        redeclared.len() >= 5,
        "expected BindingRedeclared for module functions, parameter, and local lets, got: {redeclared:#?}"
    );
    let shadow = f.callable("Probe", "shadow", DispatchSide::Class);
    let call_expr = f.expression(shadow, "unsupported()");
    assert_eq!(call_expr.bottom_intrinsic, Some(BottomIntrinsic::Unsupported));
    assert_eq!(call_expr.knowledge.ty(), Some(f.analysis.snapshot.store.never()));
    assert!(call_expr.callable.is_none());
}

#[test]
fn explicit_receiver_and_associated_lookup_remain_ordinary_dispatch() {
    let f = Fixture::new(
        r#"
class Custom {
  unsupported() -> Int { 11 }
  unimplemented() -> Int { 22 }
  unreachable() -> Int { 33 }
  Self.unsupported() -> Int { 44 }

  check() -> Int {
    let a = self.unsupported()
    let b = self.unimplemented()
    let c = self.unreachable()
    let d = Custom.unsupported()
    a
  }
}
"#,
    );
    f.assert_no_error_diagnostics();
    let check = f.callable("Custom", "check", DispatchSide::Instance);
    for text in ["self.unsupported()", "self.unimplemented()", "self.unreachable()", "Custom.unsupported()"] {
        let expr = f.expression(check, text);
        assert!(expr.bottom_intrinsic.is_none(), "`{text}` must not be a bottom intrinsic");
        assert!(expr.callable.is_some(), "`{text}` must resolve to an ordinary callable");
    }
}

#[test]
fn member_context_is_required_for_unsupported_and_unimplemented_but_not_unreachable() {
    let f = Fixture::new(
        r#"
let seed = 1
let topOk = if seed == 1 { 1 } else { unreachable() }
let topBad1 = if seed == 1 { 1 } else { unsupported() }
let topBad2 = if seed == 1 { 1 } else { unimplemented() }
"#,
    );
    let outside = f.diagnostics(DiagnosticCode::SelfOutsideMethod);
    assert_eq!(outside.len(), 2, "expected 2 SelfOutsideMethod diagnostics, got: {outside:#?}");
    let main_id = CallableId::new(
        DeclarationId::new(f.module.clone(), "<main>".into()),
        telos_common::selector::Selector::getter("<main>").unwrap(),
        DispatchSide::Instance,
    );
    let main_analysis = f.analysis.snapshot.callable_analyses.get(&main_id).expect("<main> analysis");
    let ok_expr = f.expression(main_analysis, "unreachable()");
    assert_eq!(ok_expr.bottom_intrinsic, Some(BottomIntrinsic::Unreachable));
    let bad1 = f.expression(main_analysis, "unsupported()");
    assert!(bad1.bottom_intrinsic.is_none());
    let bad2 = f.expression(main_analysis, "unimplemented()");
    assert!(bad2.bottom_intrinsic.is_none());
}

#[test]
fn static_evaluation_fails_when_reaching_intrinsic_but_permits_untaken_branch() {
    let f = Fixture::new(
        r#"
const deadBranchOk: Int = if true { 42 } else { unreachable() }
const reachedUnreachable: Int = if false { 42 } else { unreachable() }
"#,
    );
    let raises = f.diagnostics(DiagnosticCode::StaticRaise);
    assert_eq!(raises.len(), 1, "expected exactly 1 StaticRaise for reached intrinsic, got: {raises:#?}");
    assert!(raises[0].message.contains("reachedUnreachable"));
}
