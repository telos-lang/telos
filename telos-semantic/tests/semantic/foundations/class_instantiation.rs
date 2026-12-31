//! Canonical class-instantiation product: declared abstractness never
//! propagates, unresolved abstract-member requirements always do.

use crate::semantic::support::Fixture;

fn effective(fixture: &Fixture, name: &str) -> bool {
    fixture
        .analysis
        .snapshot
        .class_instantiation
        .get(&fixture.decl(name))
        .unwrap_or_else(|| panic!("class instantiation product for {name} is missing"))
        .is_effectively_abstract()
}

fn declared(fixture: &Fixture, name: &str) -> bool {
    fixture
        .analysis
        .snapshot
        .class_instantiation
        .get(&fixture.decl(name))
        .expect("product")
        .declared_abstract
}

fn unresolved(fixture: &Fixture, name: &str) -> usize {
    fixture
        .analysis
        .snapshot
        .class_instantiation
        .get(&fixture.decl(name))
        .expect("product")
        .unresolved
        .len()
}

#[test]
fn explicit_abstractness_crosses_inheritance_modifiers() {
    let fixture = Fixture::new(
        r#"
class Plain {}
base class Open {}
abstract base class AbstractOpen {}
sealed base class Closed {}
abstract sealed base class AbstractClosed {}
"#,
    );
    for (name, expected) in [
        ("Plain", false),
        ("Open", false),
        ("AbstractOpen", true),
        ("Closed", false),
        ("AbstractClosed", true),
    ] {
        assert_eq!(declared(&fixture, name), expected, "{name} declared");
        assert_eq!(effective(&fixture, name), expected, "{name} effective");
        assert_eq!(unresolved(&fixture, name), 0, "{name} has no requirements");
    }

    let parsed = telos_ast::parse("abstract class AbstractPlain {}", 0);
    assert!(
        parsed
            .errors
            .iter()
            .any(|error| format!("{error:?}").contains("modifier.abstract_requires_base")),
        "expected modifier.abstract_requires_base for `abstract` without `base`, got: {:#?}",
        parsed.errors
    );
}

#[test]
fn declared_abstractness_does_not_propagate_to_an_unmarked_child() {
    let fixture = Fixture::new(
        r#"
abstract base class Shape {}
class Circle is Shape {}
"#,
    );
    assert!(effective(&fixture, "Shape"));
    assert!(!effective(&fixture, "Circle"));
}

#[test]
fn child_stays_abstract_until_every_requirement_is_discharged() {
    let fixture = Fixture::new(
        r#"
base class Shape {
  area -> Int
  perimeter -> Int
}

base class Half is Shape {
  area -> Int = 1
}

class Whole is Half {
  perimeter -> Int = 2
}
"#,
    );
    assert_eq!(unresolved(&fixture, "Shape"), 2);
    assert!(effective(&fixture, "Shape"));
    assert_eq!(unresolved(&fixture, "Half"), 1);
    assert!(effective(&fixture, "Half"));
    assert_eq!(unresolved(&fixture, "Whole"), 0);
    assert!(!effective(&fixture, "Whole"));
}

#[test]
fn class_side_member_does_not_discharge_an_instance_requirement() {
    let fixture = Fixture::new(
        r#"
base class Shape {
  area -> Int
}

class Wrong is Shape {
  Self.area -> Int = 1
}
"#,
    );
    assert!(effective(&fixture, "Wrong"));
    assert_eq!(unresolved(&fixture, "Wrong"), 1);
}

#[test]
fn runtime_metadata_flag_projects_the_canonical_effective_fact() {
    use telos_semantic::metadata::MetadataExporter;
    use telos_type_meta::header::MetadataProfile;

    let fixture = Fixture::new(
        r#"
base class Shape {
  area -> Int
}

abstract base class Marker {}

class Concrete is Marker {}
"#,
    );
    let snapshot = &fixture.analysis.snapshot;
    let bundle = MetadataExporter::new(&snapshot.store, Some(&snapshot.declarations), None, None, MetadataProfile::RuntimePublic)
        .with_class_instantiation(&snapshot.class_instantiation)
        .build_bundle(&[])
        .expect("metadata export");
    let flag = |name: &str| {
        bundle
            .declarations
            .iter()
            .find(|record| record.declaration.path.last().is_some_and(|last| last.as_ref() == name))
            .unwrap_or_else(|| panic!("declaration record for {name}"))
            .flags
            .is_abstract
    };
    assert!(flag("Shape"), "unresolved requirement is abstract");
    assert!(flag("Marker"), "declared abstract class");
    assert!(!flag("Concrete"), "declared abstractness does not propagate");
}

#[test]
fn a_concrete_typed_arm_discharges_only_the_arm_with_its_own_route_domain() {
    let fixture = Fixture::new(
        r#"
base class Shape {
  scale(_ factor: Int) -> Int
  scale(_ factor: String) -> Int
  scale(_ factor: Bool) -> Int
}
base class Mid is Shape {
  scale(_ factor: Int) -> Int { 1 }
  scale(_ factor: String) -> Int { 2 }
}
class Leaf is Mid {
  scale(_ factor: Bool) -> Int { 3 }
  scale(_ factor: Int) -> Int { 4 }
}
"#,
    );
    assert_eq!(unresolved(&fixture, "Shape"), 3);
    assert_eq!(unresolved(&fixture, "Mid"), 1, "only the Bool arm is still required");
    let remaining = fixture
        .analysis
        .snapshot
        .class_instantiation
        .get(&fixture.decl("Mid"))
        .expect("Mid product")
        .unresolved
        .iter()
        .map(|requirement| requirement.callable.local.0)
        .collect::<Vec<_>>();
    assert_eq!(remaining, vec![2], "the undischarged requirement is the third declared arm");
    assert!(effective(&fixture, "Mid"));
    assert_eq!(unresolved(&fixture, "Leaf"), 0, "the Bool arm discharges its requirement");
    assert!(!effective(&fixture, "Leaf"));
}

#[test]
fn a_single_arm_override_discharges_only_its_matching_typed_route_arm() {
    // A single-arm override of an inherited typed route is composed as a
    // route contribution (commit 22c8a5525), discharging only its own arm.
    let fixture = Fixture::new(
        r#"
base class Shape {
  scale(_ factor: Int) -> Int
  scale(_ factor: String) -> Int
}
class Single is Shape {
  scale(_ factor: Int) -> Int = 1
}
"#,
    );
    assert_eq!(unresolved(&fixture, "Single"), 1);
    let remaining = fixture
        .analysis
        .snapshot
        .class_instantiation
        .get(&fixture.decl("Single"))
        .expect("Single product")
        .unresolved
        .iter()
        .map(|requirement| requirement.callable.local.0)
        .collect::<Vec<_>>();
    assert_eq!(remaining, vec![1], "only the String arm remains unresolved");
    assert!(effective(&fixture, "Single"));
}

#[test]
fn callable_metadata_publishes_exact_rest_lane_declared_return_and_static_contract() {
    use telos_semantic::metadata::MetadataExporter;
    use telos_type_meta::declaration::{PublishedTypeSlot, RestModeRef, StaticCallContractRef};
    use telos_type_meta::header::MetadataProfile;

    let fixture = Fixture::new(
        r#"
class Api {
  const Self.fixed() -> Int = 1
  gather(***rest: Dynamic) -> Int = 1
  plain(_ value: Int) -> Int = value
}
"#,
    );
    let snapshot = &fixture.analysis.snapshot;
    let bundle = MetadataExporter::new(
        &snapshot.store,
        Some(&snapshot.declarations),
        Some(snapshot.callable_signatures().as_ref()),
        None,
        MetadataProfile::RuntimePublic,
    )
    .build_bundle(&[])
    .expect("metadata export");
    let record = |selector: &str| {
        bundle
            .callables
            .iter()
            .find(|record| record.callable.selector.as_ref() == selector)
            .unwrap_or_else(|| panic!("callable record for {selector}"))
    };
    let fixed = record("fixed()");
    assert_eq!(fixed.static_call_contract, Some(StaticCallContractRef::DeclaredConst));
    assert!(
        matches!(fixed.declared_return_type, Some(PublishedTypeSlot::Known { .. })),
        "declared return is published separately"
    );
    assert_eq!(record("plain(_)").static_call_contract, Some(StaticCallContractRef::RuntimeOrdinary));
    let gather = record("gather()");
    assert_eq!(
        gather.parameters[0].rest,
        RestModeRef::Complete,
        "the exact lane is no longer collapsed to Named"
    );
}

#[test]
fn primary_header_defaults_omission_explicit_underscore_and_labeled_order_check_cleanly() {
    let fixture = Fixture::new(
        r#"
class Request(
  _ id: Int = 10,
  mut attempts: Int = 0,
  tag: String = "init",
)

fn demo() -> Int {
  let a = Request()
  let b = Request(42)
  let c = Request(_, attempts: 3)
  let d = Request(tag: "ok", attempts: 2)
  let e = Request(9, attempts: _, tag: "z")
  e.attempts = 7
  a.id + b.id + c.attempts + d.attempts + e.attempts
}
"#,
    );
    fixture.assert_no_error_diagnostics();
}

#[test]
fn primary_header_rejects_required_positional_after_defaulted_positional() {
    let fixture = Fixture::new(
        r#"
class Bad(_ a: Int = 1, _ b: Int)
"#,
    );
    let diags = fixture.diagnostics(telos_semantic::diagnostic::DiagnosticCode::ArgumentMismatch);
    assert!(
        !diags.is_empty(),
        "required positional after defaulted positional must violate DATA-ORDERED-POSITIONAL-DEFAULT-SUFFIX"
    );
}

#[test]
fn primary_header_rejects_underscore_for_required_parameter() {
    let fixture = Fixture::new(
        r#"
class Req(_ a: Int, b: Int = 2)
fn demo() -> Req = Req(_, b: 3)
"#,
    );
    let diags = fixture.diagnostics(telos_semantic::diagnostic::DiagnosticCode::ArgumentMismatch);
    assert!(!diags.is_empty(), "explicit `_` on required parameter must be rejected");
}

#[test]
fn primary_header_rule_b_rejects_self_before_super_and_allows_body_default_with_self_and_let() {
    let bad = Fixture::new(
        r#"
class BadSelf(_ a: Int = 1, _ b: Int = self.a)
"#,
    );
    let self_diags = bad.diagnostics(telos_semantic::diagnostic::DiagnosticCode::HeaderSelfBeforeSuper);
    assert!(
        !self_diags.is_empty(),
        "header default referencing `self` must emit class.header_self_before_super"
    );

    let bad_super = Fixture::new(
        r#"
base class Parent(_ x: Int)
class MissingSuper(_ y: Int) is Parent
"#,
    );
    let super_diags = bad_super.diagnostics(telos_semantic::diagnostic::DiagnosticCode::HeaderSuperRequired);
    assert!(
        !super_diags.is_empty(),
        "primary-header subclass omitting `(...)` on initialized parent must emit class.header_super_required"
    );

    let good = Fixture::new(
        r#"
base class Base(_ start: Int)
class Child(
  let _ seed: Int = 10,
  _ bonus: Int = seed + 5,
) is Base(bonus) {
  total: Int = self.start + self.bonus + seed
}

fn demo() -> Int {
  let c = Child()
  c.total
}
"#,
    );
    good.assert_no_error_diagnostics();
}

#[test]
fn primary_header_super_forwarding_preserves_parent_defaultability_and_via_backing_and_setter() {
    let fixture = Fixture::new(
        r#"
base class Entity(
  _ id: Int,
  tag: String = "default",
)

class User(
  ***super,
  mut name: String,
  private mut state via _connectionState: Int = 1,
  internal endpoint via _: String = "local",
) is Entity(***super) {
  bump() -> Int {
    _connectionState = _connectionState + 1
    self.state = self.state + 1
    _connectionState
  }
}

fn demo() -> Int {
  let u = User(7, name: "ada")
  u.name = "grace"
  u.bump()
}
"#,
    );
    fixture.assert_no_error_diagnostics();
}
