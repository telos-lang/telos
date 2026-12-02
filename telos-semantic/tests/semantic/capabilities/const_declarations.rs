//! Declaration-contract closure for `const` callables (S01-R).
//!
//! These tests pin the canonical `StaticCallContract` produced by formation,
//! owner-kind legality after impl resolution, one-way override compatibility,
//! and fingerprint sensitivity. Eligibility is not asserted here: it belongs to
//! static evaluation, which consumes this contract.
//!
//! Module-level `const fn` remains outside this end-to-end declaration-contract
//! fixture; module functions are accepted by interface extraction, but their
//! body checking and cross-module execution are separate work.

use crate::semantic::support::Fixture;
use telos_semantic::diagnostic::DiagnosticCode;
use telos_semantic::identity::DispatchSide;
use telos_semantic::signature::StaticCallContract;

fn contract_of(fixture: &Fixture, owner: &str, name: &str, side: DispatchSide) -> StaticCallContract {
    let id = fixture.callable_id(owner, name, side);
    fixture
        .analysis
        .snapshot
        .callable_signatures
        .get(&id)
        .unwrap_or_else(|| panic!("missing callable signature for {id:?}"))
        .static_call_contract
}

#[test]
fn declared_const_forms_from_source_and_ordinary_members_stay_runtime() {
    let fixture = Fixture::new(
        r#"
data Point(_ x: Int, _ y: Int)

impl Point {
    const norm() -> Int { 1 }
    plain() -> Int { 2 }
}

data Animal { Dog() }

impl Animal {
    const legs() -> Int { 4 }
}

class Counter {
    const Self.make() -> Int { 3 }
    Self.build() -> Int { 4 }
}
"#,
    );

    assert_eq!(
        contract_of(&fixture, "Point", "norm", DispatchSide::Instance),
        StaticCallContract::DeclaredConst
    );
    assert_eq!(
        contract_of(&fixture, "Point", "plain", DispatchSide::Instance),
        StaticCallContract::RuntimeOrdinary
    );
    assert_eq!(
        contract_of(&fixture, "Animal", "legs", DispatchSide::Instance),
        StaticCallContract::DeclaredConst
    );
    assert_eq!(contract_of(&fixture, "Counter", "make", DispatchSide::Class), StaticCallContract::DeclaredConst);
    assert_eq!(
        contract_of(&fixture, "Counter", "build", DispatchSide::Class),
        StaticCallContract::RuntimeOrdinary
    );
    fixture.assert_no_diagnostic(DiagnosticCode::ConstNoStaticReceiver);
}

#[test]
fn const_instance_member_of_class_is_rejected_after_impl_target_resolves() {
    let fixture = Fixture::new(
        r#"
class Counter {}

impl Counter {
    const bump() -> Int { 1 }
    const Self.make() -> Int { 2 }
}
"#,
    );

    // The rejected member may be reported from more than one contribution
    // pass, so the contract is checked on the diagnostics' content rather than
    // their multiplicity.
    let diagnostics = fixture.diagnostics(DiagnosticCode::ConstNoStaticReceiver);
    assert!(!diagnostics.is_empty(), "expected a class-instance const rejection");
    assert!(
        diagnostics.iter().all(|diagnostic| diagnostic.message.contains("`bump()`")),
        "only the instance member may be rejected: {diagnostics:#?}"
    );
    assert_eq!(contract_of(&fixture, "Counter", "make", DispatchSide::Class), StaticCallContract::DeclaredConst);
}

#[test]
fn const_base_contract_rejects_ordinary_override_and_accepts_strengthening() {
    let fixture = Fixture::new(
        r#"
base class Base {
    const Self.make() -> Int { 1 }
    Self.build() -> Int { 2 }
}
class Sub is Base {
    Self.make() -> Int { 3 }
}
class Strict is Base {
    const Self.make() -> Int { 4 }
}
class Lift is Base {
    const Self.build() -> Int { 5 }
}
"#,
    );

    let diagnostics = fixture.diagnostics(DiagnosticCode::ConstOverrideNotConst);
    assert!(!diagnostics.is_empty(), "the ordinary override of a const base must be rejected");
    assert!(
        diagnostics.iter().all(|diagnostic| diagnostic.message.contains("`make()`")),
        "only the ordinary `make` override may be rejected: {diagnostics:#?}"
    );
    assert_eq!(contract_of(&fixture, "Lift", "build", DispatchSide::Class), StaticCallContract::DeclaredConst);
}

#[test]
fn ordinary_base_may_be_strengthened_to_const_by_override() {
    let fixture = Fixture::new(
        r#"
base class Base {
    Self.build() -> Int { 2 }
}
class Lift is Base {
    const Self.build() -> Int { 5 }
}
"#,
    );

    fixture.assert_no_diagnostic(DiagnosticCode::ConstOverrideNotConst);
    assert_eq!(contract_of(&fixture, "Lift", "build", DispatchSide::Class), StaticCallContract::DeclaredConst);
}

#[test]
fn ordinary_object_equality_can_override_native_any_const_instance_contract() {
    let fixture = Fixture::new(
        r#"
class Key {
    ==(_ other: Any) -> Bool { self === other }
}
"#,
    );
    fixture.assert_no_diagnostic(DiagnosticCode::ConstOverrideNotConst);
    fixture.assert_no_diagnostic(DiagnosticCode::ConstNoStaticReceiver);
    assert_eq!(contract_of(&fixture, "Key", "==", DispatchSide::Instance), StaticCallContract::RuntimeOrdinary);
}

#[test]
fn contract_changes_product_fingerprint_while_source_position_does_not() {
    let fingerprint = |fixture: &Fixture| {
        let id = fixture.callable_id("Probe", "build", DispatchSide::Class);
        let signature = fixture.analysis.snapshot.callable_signatures.get(&id).expect("build signature");
        telos_semantic::db::fingerprint::callable_signature_product_fingerprint(signature, &fixture.analysis.snapshot.store)
    };
    let ordinary = Fixture::new("class Probe {\n    Self.build() -> Int { 1 }\n}\n");
    let declared = Fixture::new("class Probe {\n    const Self.build() -> Int { 1 }\n}\n");
    let moved = Fixture::new("\n\nclass Probe {\n    const Self.build() -> Int { 1 }\n}\n");

    assert_eq!(
        contract_of(&ordinary, "Probe", "build", DispatchSide::Class),
        StaticCallContract::RuntimeOrdinary
    );
    assert_eq!(contract_of(&declared, "Probe", "build", DispatchSide::Class), StaticCallContract::DeclaredConst);
    assert_eq!(contract_of(&moved, "Probe", "build", DispatchSide::Class), StaticCallContract::DeclaredConst);
    assert_ne!(
        fingerprint(&ordinary),
        fingerprint(&declared),
        "adding const must change the contract fingerprint"
    );
    assert_eq!(
        fingerprint(&declared),
        fingerprint(&moved),
        "moving the declaration must not change the contract fingerprint"
    );
}
