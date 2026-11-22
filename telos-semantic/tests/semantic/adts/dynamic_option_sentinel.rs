use crate::semantic::support::Fixture;
use telos_semantic::diagnostic::DiagnosticCode;
use telos_semantic::identity::DispatchSide;
use telos_semantic::types::evidence::TypeKnowledge;

#[test]
fn explicitly_owned_none_sentinel_does_not_wrap_a_later_dynamic_payload() {
    let fixture = Fixture::new(
        r#"
class Probe {
  Self.store(_ payload: Dynamic) -> Dynamic {
    let mut slot = Option<Dynamic>::None
    slot = payload
    slot
  }
}
"#,
    );

    fixture.assert_no_diagnostic(DiagnosticCode::NameUnresolved);
    fixture.assert_no_error_diagnostics();

    let store = fixture.callable("Probe", "store", DispatchSide::Class);
    let payload = fixture.expression(store, "payload");
    let stored = fixture.expression(store, "slot");

    assert!(
        matches!(&payload.knowledge, TypeKnowledge::Dynamic(_)),
        "parameter should stay raw Dynamic: {payload:#?}"
    );
    assert!(
        matches!(&stored.knowledge, TypeKnowledge::Dynamic(_)),
        "read after assignment should stay raw Dynamic: {stored:#?}"
    );
    assert!(
        matches!(&fixture.binding(store, "slot").current, TypeKnowledge::Dynamic(_)),
        "the mutable local should retain the raw dynamic payload after assignment: {:#?}",
        fixture.binding(store, "slot")
    );
}

#[test]
fn explicitly_owned_none_sentinel_can_initialize_an_untyped_mutable_field() {
    let fixture = Fixture::new(
        r#"
class Probe {
  mut _slot

  init Self() {
    _slot = Option<Dynamic>::None
  }

  store(_ payload: Dynamic) -> Dynamic {
    _slot = payload
    _slot
  }
}
"#,
    );

    fixture.assert_no_diagnostic(DiagnosticCode::NameUnresolved);
    fixture.assert_no_error_diagnostics();

    let store = fixture.callable("Probe", "store", DispatchSide::Instance);
    let payload = fixture.expression(store, "payload");
    assert!(
        matches!(&payload.knowledge, TypeKnowledge::Dynamic(_)),
        "method payload should remain raw Dynamic: {payload:#?}"
    );
}

#[test]
fn explicit_dynamic_local_accepts_a_typed_value_after_the_option_none_sentinel() {
    let fixture = Fixture::new(
        r#"
class Probe {
  Self.store() -> Int {
    let mut slot: Dynamic = Option<Dynamic>::None
    let replacement: Int = 1
    slot = replacement
    slot
  }
}
"#,
    );

    fixture.assert_no_diagnostic(DiagnosticCode::NameUnresolved);
    fixture.assert_no_error_diagnostics();

    let store = fixture.callable("Probe", "store", DispatchSide::Class);
    let slot = fixture.binding(store, "slot");
    assert!(
        slot.contract.is_none(),
        "a Dynamic annotation must not infer Option<Dynamic> from its initializer as a write contract: {slot:#?}"
    );
    assert!(
        matches!(&slot.current, TypeKnowledge::Known(_)),
        "after the typed assignment the binding should retain the current Int value knowledge: {slot:#?}"
    );
    assert_eq!(
        fixture.analysis.snapshot.store.format_type(slot.current.ty().expect("current slot type")),
        "Int"
    );

    let read = fixture.expression(store, "slot");
    assert_eq!(
        fixture
            .analysis
            .snapshot
            .store
            .format_type(read.knowledge.ty().expect("read after typed assignment")),
        "Int"
    );
}

#[test]
fn explicit_dynamic_local_capture_accepts_a_subscription_after_closure_creation() {
    let fixture = Fixture::new(
        r#"
class MockSubscription {
  init Self() {}

  detach() -> Unit { () }
}

class Probe {
  Self.store() -> Unit {
    let mut slot: Dynamic = Option<Dynamic>::None
    let cleanup = || { slot.detach() }
    let replacement: MockSubscription = MockSubscription()
    slot = replacement
    cleanup()
    ()
  }
}
"#,
    );

    fixture.assert_no_diagnostic(DiagnosticCode::NameUnresolved);
    fixture.assert_no_error_diagnostics();

    let store = fixture.callable("Probe", "store", DispatchSide::Class);
    let slot = fixture.binding(store, "slot");
    assert!(
        slot.contract.is_none(),
        "capturing a Dynamic local must not infer Option<Dynamic> from its initializer as a write contract: {slot:#?}"
    );

    let replacement = fixture.binding(store, "replacement");
    let replacement_type = replacement.current.ty().expect("typed subscription replacement");
    assert_eq!(fixture.analysis.snapshot.store.format_type(replacement_type), "MockSubscription");
    let _method_send = fixture.expression(store, "slot.detach()");
}

#[test]
fn explicit_typed_option_rejects_incompatible_assignment() {
    let fixture = Fixture::new(
        r#"
class Probe {
  Self.store() -> Option<Dynamic> {
    let mut slot: Option<Dynamic> = Option<Dynamic>::None
    let replacement: Int = 1
    slot = replacement
    slot
  }
}
"#,
    );

    fixture.assert_diagnostic(DiagnosticCode::AssignmentMismatch, 1);
}

#[test]
fn unannotated_inferred_binding_rejects_incompatible_assignment() {
    let fixture = Fixture::new(
        r#"
class Probe {
  Self.store() -> Int {
    let mut slot = 1
    slot = "hello"
    slot
  }
}
"#,
    );

    fixture.assert_diagnostic(DiagnosticCode::AssignmentMismatch, 1);
}
