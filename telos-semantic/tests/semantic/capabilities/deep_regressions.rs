use crate::semantic::support::{Fixture, binding, known, union, unknown};
use telos_semantic::diagnostic::DiagnosticCode;
use telos_semantic::identity::DispatchSide;
use telos_semantic::types::evidence::{EvidenceOrigin, UnknownReason};

/// LAW: the join itself owns Flow provenance even when all reachable writes
/// retain the same concrete type.
#[test]
fn same_type_branch_writes_publish_flow_provenance() {
    let f = Fixture::new(
        r#"
class Probe {
  Self.run(_ flag: Bool) -> Unit {
    let mut value = 1
    if flag {
      value = 2
    } else {
      value = 3
    }
    let observed = value
  }
}
"#,
    );
    let int_ty = f.ty("Int");
    let run = f.callable("Probe", "run", DispatchSide::Class);

    f.assert_binding_expectation(run, "value", binding().current(known(int_ty).established().origin(EvidenceOrigin::Flow)));
    f.assert_binding_expectation(run, "observed", binding().current(known(int_ty).established().origin(EvidenceOrigin::Flow)));
    f.assert_no_error_diagnostics();
}

/// LAW: an unresolved call in one reachable branch remains that exact Unknown
/// reason after the join; it is not downgraded to dynamic or laundered by a
/// known sibling branch.
#[test]
fn branch_join_preserves_exact_unknown_reason() {
    let f = Fixture::new(
        r#"
class Probe {
  Self.run(_ flag: Bool) -> Unit {
    let value = if flag { 42 } else { mystery() }
    let observed = value
  }
}
"#,
    );
    let run = f.callable("Probe", "run", DispatchSide::Class);
    let expected = UnknownReason::UnresolvedName("mystery".into());

    f.assert_knowledge(&f.binding(run, "value").current, &unknown(expected.clone()));
    f.assert_knowledge(&f.binding(run, "observed").current, &unknown(expected));
}

/// LAW: a refuted branch write remains concrete recovery evidence, while the
/// owning assignment diagnostic is emitted exactly once.
#[test]
fn refuted_branch_write_preserves_recovery_union_and_diagnostic_owner() {
    let f = Fixture::new(
        r#"
class Probe {
  Self.run(_ flag: Bool) -> Unit {
    let mut value: Number = 1
    if flag {
      value = "bad"
    } else {
      value = 2
    }
    let observed = value
  }
}
"#,
    );
    let number = f.ty("Number");
    let int_ty = f.ty("Int");
    let string_ty = f.ty("String");
    let run = f.callable("Probe", "run", DispatchSide::Class);

    f.assert_binding_expectation(
        run,
        "value",
        binding()
            .declared(number)
            .current(known(union([int_ty.into(), string_ty.into()])).established().origin(EvidenceOrigin::Flow)),
    );
    f.assert_binding_expectation(
        run,
        "observed",
        binding().current(known(union([int_ty.into(), string_ty.into()])).established().origin(EvidenceOrigin::Flow)),
    );
    f.assert_diagnostic(DiagnosticCode::AssignmentMismatch, 1);
    f.assert_only_error_codes(&[DiagnosticCode::AssignmentMismatch]);
}

/// LAW: a loop join carries zero-iteration and body-write evidence as a Flow
/// fact while preserving the broad source contract separately.
#[test]
fn loop_join_publishes_flow_provenance_without_widening_to_contract() {
    let f = Fixture::new(
        r#"
class Probe {
  Self.run(_ flag: Bool) -> Unit {
    let mut value: Number = 1
    while flag {
      value = 2.5
    }
    let observed = value
  }
}
"#,
    );
    let number = f.ty("Number");
    let int_ty = f.ty("Int");
    let float_ty = f.ty("Float");
    let run = f.callable("Probe", "run", DispatchSide::Class);
    let expected = known(union([int_ty.into(), float_ty.into()])).established().origin(EvidenceOrigin::Flow);

    f.assert_binding_expectation(run, "value", binding().declared(number).current(expected.clone()));
    f.assert_binding_expectation(run, "observed", binding().current(expected));
    f.assert_no_error_diagnostics();
}

/// LAW: checking an escaping closure body must not execute its captured write
/// in the enclosing flow. Both the source binding and its later read retain the
/// original syntax-established fact.
#[test]
fn closure_construction_preserves_outer_flow_provenance() {
    let f = Fixture::new(
        r#"
class Probe {
  Self.run() -> Unit {
    let mut value = 1
    let action = || {
      value = 2
    }
    let observed = value
  }
}
"#,
    );
    let int_ty = f.ty("Int");
    let run = f.callable("Probe", "run", DispatchSide::Class);
    let expected = known(int_ty).established().origin(EvidenceOrigin::Syntax);

    f.assert_binding_expectation(run, "value", binding().current(expected.clone()));
    f.assert_binding_expectation(run, "observed", binding().current(expected));
    assert!(f.binding(run, "action").current.ty().is_some(), "closure value must still be analyzed");
    f.assert_no_error_diagnostics();
}

/// AUD-SEM-002: opaque invocation invalidates mutable current knowledge while
/// retaining the source contract as conservative assumed evidence.
#[test]
fn opaque_call_drops_mutable_current_to_its_persistent_contract() {
    let f = Fixture::new(
        r#"
class Probe {
  Self.run() -> Unit {
    let mut value: Int | String = 1
    let action = || { value = "changed" }
    action()
    let observed = value
  }
}
"#,
    );
    let int_ty = f.ty("Int");
    let string_ty = f.ty("String");
    let run = f.callable("Probe", "run", DispatchSide::Class);
    let contract = union([int_ty.into(), string_ty.into()]);
    let expected = known(contract.clone()).assumed().origin(EvidenceOrigin::DeveloperAnnotation);

    f.assert_binding_expectation(run, "value", binding().declared(contract).current(expected.clone()).assumed().mutable(true));
    f.assert_binding_expectation(run, "observed", binding().current(expected));
    assert_eq!(f.binding(run, "value").version, 1, "opaque invalidation must replace the stale flow version");
    f.assert_no_error_diagnostics();
}

/// Closure aliases remain opaque invocation boundaries and must not retain a
/// captured mutable local's pre-call narrow fact.
#[test]
fn closure_alias_invocation_drops_captured_mutable_current_knowledge() {
    let f = Fixture::new(
        r#"
class Probe {
  Self.run() -> Unit {
    let mut value: Int | String = 1
    let action = || { value = "changed" }
    let alias = action
    alias()
    let observed = value
  }
}
"#,
    );
    let int_ty = f.ty("Int");
    let string_ty = f.ty("String");
    let run = f.callable("Probe", "run", DispatchSide::Class);
    let contract = union([int_ty.into(), string_ty.into()]);
    let expected = known(contract.clone()).assumed().origin(EvidenceOrigin::DeveloperAnnotation);

    f.assert_binding_expectation(run, "value", binding().declared(contract).current(expected.clone()).assumed().mutable(true));
    f.assert_binding_expectation(run, "observed", binding().current(expected));
    f.assert_no_error_diagnostics();
}

/// Nested closure invocation reaches the same opaque-call barrier. Exact
/// captured-write summaries may later recover precision without weakening this
/// sound baseline.
#[test]
fn nested_closure_invocation_drops_captured_mutable_current_knowledge() {
    let f = Fixture::new(
        r#"
class Probe {
  Self.run() -> Unit {
    let mut value: Int | String = 1
    let action = || { value = "changed" }
    let helper = || { action() }
    helper()
    let observed = value
  }
}
"#,
    );
    let int_ty = f.ty("Int");
    let string_ty = f.ty("String");
    let run = f.callable("Probe", "run", DispatchSide::Class);
    let contract = union([int_ty.into(), string_ty.into()]);
    let expected = known(contract.clone()).assumed().origin(EvidenceOrigin::DeveloperAnnotation);

    f.assert_binding_expectation(run, "value", binding().declared(contract).current(expected.clone()).assumed().mutable(true));
    f.assert_binding_expectation(run, "observed", binding().current(expected));
    f.assert_no_error_diagnostics();
}

/// Even a same-type captured write crosses the opaque barrier, so a later
/// effect summary is required before restoring exact established evidence.
#[test]
fn same_type_captured_write_still_drops_stale_current_knowledge() {
    let f = Fixture::new(
        r#"
class Probe {
  Self.run() -> Unit {
    let mut value: Int | String = 1
    let action = || { value = 2 }
    action()
    let observed = value
  }
}
"#,
    );
    let int_ty = f.ty("Int");
    let string_ty = f.ty("String");
    let run = f.callable("Probe", "run", DispatchSide::Class);
    let contract = union([int_ty.into(), string_ty.into()]);
    let expected = known(contract.clone()).assumed().origin(EvidenceOrigin::DeveloperAnnotation);

    f.assert_binding_expectation(run, "value", binding().declared(contract).current(expected.clone()).assumed().mutable(true));
    f.assert_binding_expectation(run, "observed", binding().current(expected));
    f.assert_no_error_diagnostics();
}

/// Opaque-call invalidation intentionally keeps immutable local facts precise.
#[test]
fn opaque_call_preserves_immutable_local_current_knowledge() {
    let f = Fixture::new(
        r#"
class Probe {
  Self.run() -> Unit {
    const stable = 1
    let action = || { 0 }
    action()
    let observed = stable
  }
}
"#,
    );
    let int_ty = f.ty("Int");
    let run = f.callable("Probe", "run", DispatchSide::Class);
    let expected = known(int_ty).established().origin(EvidenceOrigin::Syntax);

    f.assert_binding_expectation(run, "stable", binding().current(expected.clone()).mutable(false));
    f.assert_binding_expectation(run, "observed", binding().current(expected));
    f.assert_no_error_diagnostics();
}

/// The conservative opaque-call policy also invalidates uncaptured mutable
/// locals down to their persistent contract; a later capture/effect summary may
/// refine this precision boundary. An inferred initializer contract is enforced
/// on every write like an annotation, so it survives as assumed evidence.
#[test]
fn opaque_call_drops_uncaptured_mutable_current_knowledge() {
    let f = Fixture::new(
        r#"
class Probe {
  Self.run() -> Unit {
    let mut value = 1
    let action = || { 0 }
    action()
    let observed = value
  }
}
"#,
    );
    let int_ty = f.ty("Int");
    let run = f.callable("Probe", "run", DispatchSide::Class);
    let expected = known(int_ty).assumed().origin(EvidenceOrigin::Flow);

    f.assert_binding_expectation(run, "value", binding().current(expected.clone()).mutable(true));
    f.assert_binding_expectation(run, "observed", binding().current(expected));
    f.assert_no_error_diagnostics();
}

#[test]
fn suspension_preserves_snapshots_and_requires_a_fresh_mutable_test() {
    let f = Fixture::new(
        r#"
class Gate {
  await -> Bool { false }
}
class Probe {
  Self.run(_ gate: Gate, _ input: Int | String) -> Unit {
    let mut current: Int | String = input
    let writer = || { current = "changed" }
    if current is Int {
      let saved = current
      let ignored = gate.await
      let observed = current
      let retained = saved
      if current is Int {
        let checked = current
      }
    }
  }
}
"#,
    );
    f.assert_no_error_diagnostics();
    let run = f.callable("Probe", "run", DispatchSide::Class);
    f.assert_binding_established(run, "saved", f.ty("Int"));
    f.assert_binding_established(run, "retained", f.ty("Int"));
    f.assert_union_members(f.binding(run, "observed").current.ty().unwrap(), &[f.ty("Int"), f.ty("String")]);
    f.assert_binding_established(run, "checked", f.ty("Int"));
}

#[test]
fn suspension_in_right_operand_cannot_replay_a_stale_left_fact() {
    let f = Fixture::new(
        r#"
class Gate {
  resume -> Bool { false }
}
class Probe {
  Self.run(_ gate: Gate, _ input: Object) -> Unit {
    let mut current: Object = input
    if current is Int and gate.resume {
      let stale = current
    }
    if gate.resume and current is Int {
      let fresh = current
    }
    if input is Int and gate.resume {
      let saved = input
    }
  }
}
"#,
    );
    f.assert_no_error_diagnostics();
    let run = f.callable("Probe", "run", DispatchSide::Class);
    assert_eq!(f.binding(run, "stale").current.ty(), Some(f.ty("Object")));
    f.assert_binding_established(run, "fresh", f.ty("Int"));
    f.assert_binding_established(run, "saved", f.ty("Int"));
}

#[test]
fn suspension_in_a_failed_guard_invalidates_outer_flow_for_later_arms() {
    let f = Fixture::new(
        r#"
class Gate {
  await -> Bool { false }
}
class Probe {
  Self.run(_ gate: Gate, _ input: Bool) -> Int | String {
    let mut current: Int | String = 1
    match input {
      snapshot if gate.await => current
      _ => current
    }
  }
}
"#,
    );
    f.assert_no_error_diagnostics();
    let run = f.callable("Probe", "run", DispatchSide::Class);
    let resolution = run.match_resolutions.values().next().expect("checked match");
    assert!(resolution.arms[0].guard.as_ref().unwrap().invalidates_opaque_flow);
    for arm in &resolution.arms {
        f.assert_union_members(arm.branch_result.ty().unwrap(), &[f.ty("Int"), f.ty("String")]);
    }
}

#[test]
fn suspension_separates_the_match_snapshot_from_mutable_scrutinee_storage() {
    let f = Fixture::new(
        r#"
data Choice { Left(_ value: Int) Right }
class Gate {
  test() -> Bool { false }
}
class Probe {
  Self.run(_ gate: Gate, _ input: Choice) -> Choice {
    let mut current: Choice = input
    match current {
      Choice::Left(x) if gate.test() => current
      Choice::Left(y) => current
      Choice::Right => current
    }
  }
}
"#,
    );
    f.assert_no_error_diagnostics();
    let run = f.callable("Probe", "run", DispatchSide::Class);
    let resolution = run.match_resolutions.values().next().expect("checked match");
    for arm in &resolution.arms {
        assert_eq!(arm.branch_result.ty(), Some(f.ty("Choice")));
    }
    let snapshot = &resolution.arms[1].bindings[0];
    assert_eq!(snapshot.name.as_ref(), "y");
    assert_eq!(snapshot.knowledge.ty(), Some(f.ty("Int")));
}

#[test]
fn suspension_rules_preserve_pure_conditions_and_the_or_skip_path() {
    let f = Fixture::new(
        r#"
class Gate {
  resume -> Bool { false }
}
class Probe {
  Self.run(_ gate: Gate, _ input: Object, _ flag: Bool) -> Unit {
    let mut current: Object = input
    if current is Int and flag {
      let passive = current
    }
    if current is not Int or gate.resume {
      let ignored = flag
    } else {
      let stale = current
    }
    if gate.resume or current is not Int {
      let ignoredAgain = flag
    } else {
      let checked = current
    }
  }
}
"#,
    );
    f.assert_no_error_diagnostics();
    let run = f.callable("Probe", "run", DispatchSide::Class);
    f.assert_binding_established(run, "passive", f.ty("Int"));
    assert_eq!(f.binding(run, "stale").current.ty(), Some(f.ty("Object")));
    f.assert_binding_established(run, "checked", f.ty("Int"));
}

#[test]
fn suspension_hidden_behind_a_helper_callback_or_dynamic_send_uses_the_same_rule() {
    let f = Fixture::new(
        r#"
class Probe {
  Self.invoke<T>(_ action: () -> T) -> T { action() }
  Self.run(_ other: Dynamic) -> Unit {
    let mut current: Int | String = 1
    let writer = || { current = "changed" }
    Probe.invoke(writer)
    let afterCall = current
    current = 2
    other.next()
    let afterSend = current
  }
}
"#,
    );
    f.assert_no_error_diagnostics();
    let run = f.callable("Probe", "run", DispatchSide::Class);
    for name in ["afterCall", "afterSend"] {
        f.assert_union_members(f.binding(run, name).current.ty().unwrap(), &[f.ty("Int"), f.ty("String")]);
    }
}
