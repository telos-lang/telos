//! Semantic tests for supertraits (B0.3).

use crate::semantic::support::Fixture;
use telos_semantic::diagnostic::DiagnosticCode;

#[test]
fn direct_supertrait_member_inheritance() {
    let fixture = Fixture::new(
        r#"
trait Parent {
    ping() -> Int
}

trait Child |= Parent {
    pong() -> Int
}

class Impl {}

impl Child for Impl {
    ping() -> Int { 1 }
    pong() -> Int { 2 }
}
"#,
    );

    let all_diags: Vec<_> = fixture.analysis.snapshot.all_diagnostics().collect();
    assert!(all_diags.is_empty(), "valid supertrait conformance must produce 0 errors, got: {all_diags:#?}");

    let child_decl = fixture.decl("Child");
    let child_surface = fixture.analysis.snapshot.trait_surfaces.get(&child_decl).expect("Child trait surface");
    assert_eq!(child_surface.direct_supertraits.len(), 1);
    assert_eq!(child_surface.transitive_supertraits.len(), 1);
    assert_eq!(child_surface.members.len(), 2);
}

#[test]
fn transitive_supertrait_member_inheritance() {
    let fixture = Fixture::new(
        r#"
trait A {
    ping() -> Int
}

trait B |= A {}

trait C |= B {
    pong() -> Int
}

class Impl {}

impl C for Impl {
    ping() -> Int { 1 }
    pong() -> Int { 2 }
}
"#,
    );

    let all_diags: Vec<_> = fixture.analysis.snapshot.all_diagnostics().collect();
    assert!(
        all_diags.is_empty(),
        "transitive supertrait conformance must produce 0 errors, got: {all_diags:#?}"
    );

    let c_decl = fixture.decl("C");
    let c_surface = fixture.analysis.snapshot.trait_surfaces.get(&c_decl).expect("C trait surface");
    assert_eq!(c_surface.direct_supertraits.len(), 1);
    assert_eq!(c_surface.transitive_supertraits.len(), 2);
}

#[test]
fn conformance_to_child_satisfies_parent_conformance() {
    let fixture = Fixture::new(
        r#"
trait Parent {
    ping() -> Int
}

trait Child |= Parent {}

class Impl {}

impl Child for Impl {
    ping() -> Int { 42 }
}
"#,
    );

    let all_diags: Vec<_> = fixture.analysis.snapshot.all_diagnostics().collect();
    assert!(all_diags.is_empty(), "no errors expected, got: {all_diags:#?}");

    let parent_decl = fixture.decl("Parent");
    let parent_trait_ref = telos_semantic::traits::TraitRef::new(parent_decl, &[][..]);
    let target_type = fixture.ty("Impl");

    let resolution = fixture.analysis.snapshot.resolve_conformance_evidence(target_type, &parent_trait_ref);
    assert!(
        matches!(resolution, telos_semantic::impls::ConformanceResolution::Proven(_)),
        "target conforming to Child must satisfy Parent, got {resolution:?}"
    );
}

#[test]
fn generic_supertrait_evidence_preserves_parent_arguments() {
    let fixture = Fixture::new(
        r#"
trait Parent<T: Type> {
    echo(_ value: T) -> T
}
trait Middle<U: Type> |= Parent<U> {}
trait Child<T: Type> |= Middle<T> {}
class Carrier {}
impl Child<Int> for Carrier {
    echo(_ value: Int) -> Int { value }
}
"#,
    );
    assert!(
        fixture.analysis.snapshot.all_diagnostics().next().is_none(),
        "generic parent requirements must be specialized through the supertrait chain"
    );
    let snapshot = &fixture.analysis.snapshot;
    let carrier = fixture.ty("Carrier");
    let int = fixture.ty("Int");
    let string = fixture.ty("String");
    let child_int = telos_semantic::traits::TraitRef::new(fixture.decl("Child"), vec![int]);
    let parent_int = telos_semantic::traits::TraitRef::new(fixture.decl("Parent"), vec![int]);
    let parent_string = telos_semantic::traits::TraitRef::new(fixture.decl("Parent"), vec![string]);
    let assumptions = [telos_semantic::types::parameter::GenericConstraint::Conforms {
        subject: telos_semantic::types::parameter::TypeTerm::Canonical(carrier),
        trait_ref: child_int,
    }];
    let evidence = telos_semantic::generic_evidence::GenericEvidenceEnvironment::try_from_constraints(
        &assumptions,
        telos_semantic::types::parameter::TypeParameterOwner::Declaration(fixture.decl("EvidenceOwner")),
        &snapshot.trait_surfaces,
    )
    .expect("child evidence environment");
    let mut store = (*snapshot.store).clone();
    let mut context = telos_semantic::generic_evidence::ConformanceProofContext::new(
        Some(&evidence),
        Some(&snapshot.conformance_index),
        Some(&snapshot.conformance_witness_plans),
        Some(&snapshot.trait_surfaces),
        Some(&snapshot.declarations),
        Some(snapshot.hierarchy.as_ref()),
        Some(&mut store),
    )
    .with_derived_rules(Some(&snapshot.derived_conformance_rules));

    let correct = telos_semantic::generic_evidence::prove_conformance_with_context(
        &telos_semantic::generic_evidence::GenericConformanceKey::new(telos_semantic::types::parameter::TypeTerm::Canonical(carrier), parent_int),
        &mut context,
    );
    let wrong = telos_semantic::generic_evidence::prove_conformance_with_context(
        &telos_semantic::generic_evidence::GenericConformanceKey::new(telos_semantic::types::parameter::TypeTerm::Canonical(carrier), parent_string),
        &mut context,
    );

    assert!(correct.is_proven(), "Parent<Int> should follow Child<Int>, got {correct:?}");
    assert!(
        matches!(wrong, telos_semantic::generic_evidence::GenericConformanceProof::Missing),
        "Child<Int> must not imply Parent<String>, got {wrong:?}"
    );
}

#[test]
fn exact_generic_child_conformance_derives_only_the_instantiated_parent() {
    let fixture = Fixture::new(
        r#"
trait Parent<T: Type> {}
trait Middle<U: Type> |= Parent<U> {}
trait Child<T: Type> |= Middle<T> {}
class Carrier {}
impl Child<Int> for Carrier {}
"#,
    );
    let snapshot = &fixture.analysis.snapshot;
    let carrier = fixture.ty("Carrier");
    let int = fixture.ty("Int");
    let string = fixture.ty("String");
    let parent_int = telos_semantic::traits::TraitRef::new(fixture.decl("Parent"), vec![int]);
    let parent_string = telos_semantic::traits::TraitRef::new(fixture.decl("Parent"), vec![string]);

    let correct = snapshot.resolve_conformance_evidence(carrier, &parent_int);
    let wrong = snapshot.resolve_conformance_evidence(carrier, &parent_string);

    assert!(
        matches!(correct, telos_semantic::impls::ConformanceResolution::Proven(_)),
        "Child<Int> must derive Parent<Int> through Middle<Int>, got {correct:?}"
    );
    assert!(
        matches!(wrong, telos_semantic::impls::ConformanceResolution::NotDeclared),
        "Child<Int> must not derive Parent<String>, got {wrong:?}"
    );
}

#[test]
fn self_supertrait_cycle_is_rejected() {
    let fixture = Fixture::new(
        r#"
trait A |= A {}
"#,
    );

    let diagnostics = fixture.diagnostics(DiagnosticCode::SupertraitCycle);
    assert!(!diagnostics.is_empty(), "self supertrait cycle must emit SupertraitCycle");
}

#[test]
fn mutual_supertrait_cycle_is_rejected() {
    let fixture = Fixture::new(
        r#"
trait A |= B {}
trait B |= A {}
"#,
    );

    let diagnostics = fixture.diagnostics(DiagnosticCode::SupertraitCycle);
    assert!(!diagnostics.is_empty(), "mutual supertrait cycle must emit SupertraitCycle");
}

#[test]
fn diamond_supertraits_without_conflict() {
    let fixture = Fixture::new(
        r#"
trait Root {
    id() -> Int = 0
}

trait Left |= Root {}
trait Right |= Root {}
trait Bottom |= Left + Right {}

class Impl {}
impl Bottom for Impl {}
"#,
    );

    let all_diags: Vec<_> = fixture.analysis.snapshot.all_diagnostics().collect();
    assert!(all_diags.is_empty(), "diamond supertraits must succeed without conflict, got: {all_diags:#?}");

    let bottom_decl = fixture.decl("Bottom");
    let bottom_surface = fixture.analysis.snapshot.trait_surfaces.get(&bottom_decl).expect("Bottom trait surface");
    assert_eq!(bottom_surface.direct_supertraits.len(), 2);
    assert!(bottom_surface.transitive_supertraits.iter().any(|t| t.declaration == fixture.decl("Root")));
}
