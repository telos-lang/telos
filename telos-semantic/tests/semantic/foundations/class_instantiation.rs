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
abstract class AbstractPlain {}
base class Open {}
abstract base class AbstractOpen {}
sealed base class Closed {}
abstract sealed base class AbstractClosed {}
"#,
    );
    for (name, expected) in [
        ("Plain", false),
        ("AbstractPlain", true),
        ("Open", false),
        ("AbstractOpen", true),
        ("Closed", false),
        ("AbstractClosed", true),
    ] {
        assert_eq!(declared(&fixture, name), expected, "{name} declared");
        assert_eq!(effective(&fixture, name), expected, "{name} effective");
        assert_eq!(unresolved(&fixture, name), 0, "{name} has no requirements");
    }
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
  area -> Int { 1 }
}
class Whole is Half {
  perimeter -> Int { 2 }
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
  Self.area -> Int { 1 }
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
fn a_single_arm_override_does_not_discharge_a_typed_route_requirement() {
    // A lone arm is a plain entry; a plain entry never discharges a route arm.
    let fixture = Fixture::new(
        r#"
base class Shape {
  scale(_ factor: Int) -> Int
  scale(_ factor: String) -> Int
}
class Single is Shape {
  scale(_ factor: Int) -> Int { 1 }
}
"#,
    );
    assert_eq!(unresolved(&fixture, "Single"), 2);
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
  const Self.fixed() -> Int { 1 }
  gather(***rest: Dynamic) -> Int { 1 }
  plain(_ value: Int) -> Int { value }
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
