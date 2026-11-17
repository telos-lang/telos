//! Semantic tests for `final` members (B0.2).

use crate::semantic::support::Fixture;
use telos_common::selector::{Selector, SelectorSlot};
use telos_semantic::diagnostic::DiagnosticCode;
use telos_semantic::identity::{CallableId, DispatchSide};

#[test]
fn final_member_propagates_signature_flag() {
    let fixture = Fixture::new(
        r#"
base class Point {
    final ping() -> Int { 1 }
    pong() -> Int { 2 }
}
"#,
    );

    let ping_id = fixture.callable_id("Point", "ping", DispatchSide::Instance);
    let ping_sig = fixture
        .analysis
        .snapshot
        .callable_signatures
        .get(&ping_id)
        .expect("ping signature");
    assert!(ping_sig.is_final);

    let pong_id = fixture.callable_id("Point", "pong", DispatchSide::Instance);
    let pong_sig = fixture
        .analysis
        .snapshot
        .callable_signatures
        .get(&pong_id)
        .expect("pong signature");
    assert!(!pong_sig.is_final);
}

#[test]
fn subclass_override_of_final_member_is_rejected() {
    let fixture = Fixture::new(
        r#"
base class Base {
    final ping() -> Int { 1 }
}

class Sub is Base {
    ping() -> Int { 2 }
}
"#,
    );

    let diagnostics = fixture.diagnostics(DiagnosticCode::FinalMemberOverridden);
    assert!(!diagnostics.is_empty(), "overriding final ping must emit FinalMemberOverridden");
}

#[test]
fn final_getters_setters_indexers_and_class_side_members_are_published() {
    let fixture = Fixture::new(
        r#"
base class Point {
    final value -> Int { 1 }
    final value=(_ next: Int) {}
    final [_ index: Int] -> Int { index }
    final [_ index: Int]=(_ value: Int) {}
    final Self.make() -> Int { 1 }
    final Self.classValue -> Int { 1 }
    final Self.classValue=(_ next: Int) {}
    final Self [_ index: Int] -> Int { index }
    final Self [_ index: Int]=(_ value: Int) {}
}
"#,
    );
    let owner = fixture.decl("Point");
    let callable_ids = [
        CallableId::new(owner.clone(), Selector::getter("value").unwrap(), DispatchSide::Instance),
        CallableId::new(owner.clone(), Selector::setter("value").unwrap(), DispatchSide::Instance),
        CallableId::new(
            owner.clone(),
            Selector::subscript_get([SelectorSlot::Positional]).unwrap(),
            DispatchSide::Instance,
        ),
        CallableId::new(
            owner.clone(),
            Selector::subscript_set([SelectorSlot::Positional]).unwrap(),
            DispatchSide::Instance,
        ),
        CallableId::new(owner.clone(), Selector::method("make", []).unwrap(), DispatchSide::Class),
        CallableId::new(owner.clone(), Selector::getter("classValue").unwrap(), DispatchSide::Class),
        CallableId::new(owner.clone(), Selector::setter("classValue").unwrap(), DispatchSide::Class),
        CallableId::new(owner.clone(), Selector::subscript_get([SelectorSlot::Positional]).unwrap(), DispatchSide::Class),
        CallableId::new(owner, Selector::subscript_set([SelectorSlot::Positional]).unwrap(), DispatchSide::Class),
    ];

    for callable in callable_ids {
        let signature = fixture
            .analysis
            .snapshot
            .callable_signatures
            .get(&callable)
            .unwrap_or_else(|| panic!("missing final member signature for {callable:?}"));
        assert!(signature.is_final, "final modifier was lost for {callable:?}");
    }
}

#[test]
fn subclass_cannot_replace_final_accessors_indexers_or_class_side_members() {
    let fixture = Fixture::new(
        r#"
base class Base {
    final value -> Int { 1 }
    final value=(_ next: Int) {}
    final [_ index: Int] -> Int { index }
    final [_ index: Int]=(_ value: Int) {}
    final Self.make() -> Int { 1 }
    final Self.classValue -> Int { 1 }
    final Self.classValue=(_ next: Int) {}
    final Self [_ index: Int] -> Int { index }
    final Self [_ index: Int]=(_ value: Int) {}
}

class Derived is Base {
    value -> Int { 2 }
    value=(_ next: Int) {}
    [_ index: Int] -> Int { index }
    [_ index: Int]=(_ value: Int) {}
    Self.make() -> Int { 2 }
    Self.classValue -> Int { 2 }
    Self.classValue=(_ next: Int) {}
    Self [_ index: Int] -> Int { index }
    Self [_ index: Int]=(_ value: Int) {}
}
"#,
    );

    let diagnostics = fixture.diagnostics(DiagnosticCode::FinalMemberOverridden);
    assert_eq!(
        diagnostics.len(),
        9,
        "each accessor/index selector and class-side member must be rejected independently: {diagnostics:#?}"
    );
}

#[test]
fn inherent_impl_replacement_of_final_member_is_rejected() {
    let fixture = Fixture::new(
        r#"
base class Base {
    final ping() -> Int { 1 }
}

impl Base {
    ping() -> Int { 2 }
}
"#,
    );

    let diagnostics = fixture.diagnostics(DiagnosticCode::FinalMemberOverridden);
    assert!(!diagnostics.is_empty(), "inherent impl replacement of final ping must emit FinalMemberOverridden");
}

#[test]
fn trait_final_member_redefinition_is_rejected() {
    let fixture = Fixture::new(
        r#"
trait Base {
    final native ping() -> Int
}

class Impl {}

impl Base for Impl {
    ping() -> Int { 2 }
}
"#,
    );

    let all_diags: Vec<_> = fixture.analysis.snapshot.all_diagnostics().collect();
    assert!(
        all_diags.iter().any(|d| {
            d.message.contains("cannot redefine final trait member")
                || d.labels.iter().any(|l| l.message.contains("cannot redefine final trait member"))
        }),
        "redefining final trait member in conformance must be rejected, got: {all_diags:#?}"
    );
}

#[test]
fn trait_final_native_member_conformance_succeeds_without_redefinition() {
    let fixture = Fixture::new(
        r#"
trait Base {
    final native ping() -> Int
}

class Impl {}

impl Base for Impl {}
"#,
    );

    let all_diags: Vec<_> = fixture.analysis.snapshot.all_diagnostics().collect();
    assert!(
        all_diags.is_empty(),
        "conforming to trait with final native member without redefinition must succeed, got: {all_diags:#?}"
    );
}

#[test]
fn trait_final_member_inherent_override_is_rejected() {
    let fixture = Fixture::new(
        r#"
trait Base {
    final ping() -> Int { 1 }
}

class Impl {
    ping() -> Int { 2 }
}

impl Base for Impl {}
"#,
    );

    let all_diags: Vec<_> = fixture.analysis.snapshot.all_diagnostics().collect();
    assert!(
        all_diags.iter().any(|d| {
            d.message.contains("cannot redefine final trait member")
                || d.labels.iter().any(|l| l.message.contains("cannot redefine final trait member"))
        }),
        "inherent method redefining final trait member must be rejected, got: {all_diags:#?}"
    );
}
