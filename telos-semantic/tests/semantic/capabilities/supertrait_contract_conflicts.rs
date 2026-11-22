//! Semantic regressions for inherited supertrait contracts and defaults.

use crate::semantic::support::Fixture;
use telos_common::selector::Selector;
use telos_semantic::TraitDispatchResolution;
use telos_semantic::diagnostic::DiagnosticCode;
use telos_semantic::identity::DispatchSide;
use telos_semantic::traits::TraitRef;

#[test]
fn diamond_reaching_same_exact_trait_has_one_contract_and_dispatch_candidate() {
    let fixture = Fixture::new(
        r#"
trait Root { tag -> Int { 1 } }
trait Left |= Root {}
trait Right |= Root {}
trait Bottom |= Left + Right {}
class User {}
impl Bottom for User {}
class Caller { read(_ user: User) -> Int { user.tag } }
"#,
    );

    let bottom = fixture.analysis.snapshot.trait_surfaces.get(&fixture.decl("Bottom")).expect("Bottom surface");
    assert_eq!(
        bottom
            .transitive_supertraits
            .iter()
            .filter(|parent| parent.declaration == fixture.decl("Root"))
            .count(),
        1,
        "the diamond must canonicalize its repeated exact Root reference: {:?}",
        bottom.transitive_supertraits
    );
    assert_eq!(bottom.members.len(), 1, "Root's inherited requirement is one contract");

    let selector = Selector::getter("tag").expect("tag selector");
    let resolution = fixture
        .analysis
        .snapshot
        .resolve_trait_evidenced_candidates(fixture.ty("User"), &selector, DispatchSide::Instance);
    assert!(
        matches!(resolution, TraitDispatchResolution::Found(_)),
        "the repeated exact parent default must resolve once, got {resolution:?}"
    );
    assert!(
        fixture.diagnostics(DiagnosticCode::TraitDispatchAmbiguous).is_empty(),
        "one exact inherited default must not become ambiguous"
    );
}

#[test]
fn incompatible_requirements_from_distinct_generic_parent_instantiations_conflict() {
    let fixture = Fixture::new(
        r#"
trait Parent<T: Type> { accept(_ value: T) -> Int }
trait Child |= Parent<Int> + Parent<String> {}
class User {}
impl Child for User { accept(_ value: Int) -> Int { 1 } }
"#,
    );

    let parent = fixture.decl("Parent");
    let child = fixture.analysis.snapshot.trait_surfaces.get(&fixture.decl("Child")).expect("Child surface");
    let parent_int = TraitRef::new(parent.clone(), vec![fixture.ty("Int")]);
    let parent_string = TraitRef::new(parent, vec![fixture.ty("String")]);
    assert!(
        child.transitive_supertraits.contains(&parent_int) && child.transitive_supertraits.contains(&parent_string),
        "different generic applications must remain distinct in the closure: {:?}",
        child.transitive_supertraits
    );

    let conflicts = fixture.diagnostics(DiagnosticCode::ImplConformanceIncomplete);
    assert!(
        !conflicts.is_empty(),
        "a witness incompatible with one inherited `accept(_)` contract must be rejected; diagnostics: {:#?}",
        fixture.analysis.snapshot.all_diagnostics().collect::<Vec<_>>()
    );
}

#[test]
fn defaults_from_distinct_supertrait_paths_make_unqualified_dispatch_ambiguous() {
    let fixture = Fixture::new(
        r#"
trait First { tag -> String { "first" } }
trait Second { tag -> String { "second" } }
trait Combined |= First + Second {}
class User {}
impl Combined for User {}
class Caller { read(_ user: User) -> String { user.tag } }
"#,
    );

    let selector = Selector::getter("tag").expect("tag selector");
    let resolution = fixture
        .analysis
        .snapshot
        .resolve_trait_evidenced_candidates(fixture.ty("User"), &selector, DispatchSide::Instance);
    assert!(
        matches!(resolution, TraitDispatchResolution::Ambiguous(ref candidates) if candidates.len() == 2),
        "each distinct parent default must remain a candidate, got {resolution:?}"
    );
    assert!(
        !fixture.diagnostics(DiagnosticCode::TraitDispatchAmbiguous).is_empty(),
        "using the selector without a concrete resolving witness must be rejected"
    );
}

#[test]
fn one_witness_compatible_with_every_parent_application_completes_the_conformance() {
    let fixture = Fixture::new(
        r#"
trait Parent<T: Type> { accept(_ value: T) -> Int }
trait Child |= Parent<Int> + Parent<String> {}
class User {}
impl Child for User { accept(_ value: Int | String) -> Int { 1 } }
"#,
    );

    assert!(
        fixture.diagnostics(DiagnosticCode::ImplConformanceIncomplete).is_empty(),
        "a witness that accepts both applications must satisfy both contracts: {:#?}",
        fixture.analysis.snapshot.all_diagnostics().collect::<Vec<_>>()
    );
}

#[test]
fn requirement_inherited_through_distinct_applications_is_ambiguous_through_the_child() {
    let fixture = Fixture::new(
        r#"
trait Parent<T: Type> { accept(_ value: T) -> Int }
trait Child |= Parent<Int> + Parent<String> {}
class User {}
impl Child for User { accept(_ value: Int | String) -> Int { 1 } }
class Caller {
  exact(_ user: User) -> Int { user.accept(1) }
  Self.generic<T>(_ value: T) -> Int where T |= Child { value.accept(1) }
}
"#,
    );

    let selector = Selector::method("accept", vec![telos_common::selector::SelectorSlot::Positional]).expect("accept selector");
    let resolution = fixture
        .analysis
        .snapshot
        .resolve_trait_evidenced_candidates(fixture.ty("User"), &selector, DispatchSide::Instance);
    assert!(
        matches!(resolution, TraitDispatchResolution::Ambiguous(ref candidates) if candidates.len() == 2),
        "each application contract must remain a candidate, got {resolution:?}"
    );
    assert!(
        fixture.diagnostics(DiagnosticCode::TraitDispatchAmbiguous).len() >= 2,
        "neither the exact nor the generic send may pick one contract by closure order: {:#?}",
        fixture.analysis.snapshot.all_diagnostics().collect::<Vec<_>>()
    );
}

#[test]
fn shared_concrete_witness_resolves_requirements_from_distinct_parents() {
    let fixture = Fixture::new(
        r#"
trait First { tag -> String { "first" } }
trait Second { tag -> String { "second" } }
trait Combined |= First + Second {}
class User {}
impl Combined for User { tag -> String { "user" } }
class Caller { read(_ user: User) -> String { user.tag } }
"#,
    );

    let combined = fixture
        .analysis
        .snapshot
        .trait_surfaces
        .get(&fixture.decl("Combined"))
        .expect("Combined surface");
    assert_eq!(combined.members.len(), 2, "both trait-owned `tag` requirements are inherited");
    let selector = Selector::getter("tag").expect("tag selector");
    let resolution = fixture
        .analysis
        .snapshot
        .resolve_trait_evidenced_candidates(fixture.ty("User"), &selector, DispatchSide::Instance);
    assert!(
        matches!(resolution, TraitDispatchResolution::Found(_)),
        "one concrete witness for both requirements must resolve, got {resolution:?}"
    );
    assert!(fixture.diagnostics(DiagnosticCode::TraitDispatchAmbiguous).is_empty());
}

#[test]
fn child_and_parent_bounds_expose_one_parent_obligation() {
    let fixture = Fixture::new(
        r#"
trait Parent<T: Type> { size -> T }
trait Child<T: Type> |= Parent<T> {}
class Caller {
  Self.read<C>(_ value: C) -> Int where C |= Child<Int>, C |= Parent<Int> { value.size }
}
"#,
    );

    assert!(
        fixture.diagnostics(DiagnosticCode::TraitDispatchAmbiguous).is_empty(),
        "the same exact parent requirement reached through two bounds is one obligation: {:#?}",
        fixture.analysis.snapshot.all_diagnostics().collect::<Vec<_>>()
    );
}

#[test]
fn associated_type_name_from_distinct_parents_is_ambiguous_in_a_binding() {
    let fixture = Fixture::new(
        r#"
trait First { type Item }
trait Second { type Item }
trait Combined |= First + Second {}
class User {}
impl Combined for User { type Item = Int }
"#,
    );

    let combined = fixture
        .analysis
        .snapshot
        .trait_surfaces
        .get(&fixture.decl("Combined"))
        .expect("Combined surface");
    assert_eq!(combined.associated_types.len(), 2, "associated types stay trait-owned");
    let unknown = fixture.diagnostics(DiagnosticCode::AssociatedTypeUnknown);
    assert!(
        unknown.iter().any(|diagnostic| diagnostic.message.contains("ambiguous"))
            && unknown.iter().all(|diagnostic| !diagnostic.message.contains("matches no")),
        "an unqualified binding of a name two traits declare is ambiguous: {unknown:#?}"
    );
}
