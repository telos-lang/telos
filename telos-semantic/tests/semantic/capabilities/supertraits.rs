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
fn raw_exact_resolution_requires_exclusion_of_unresolved_direct_and_inherited_competitors() {
    use telos_semantic::identity::{ConformanceHeadId, ImplId, ImplLocalId};
    use telos_semantic::impls::{ConformanceIndex, ConformanceResolution as R, resolve_conformance_evidence_with_surfaces};
    use telos_semantic::traits::TraitRef;
    use telos_semantic::types::evidence::UnknownReason;
    use telos_semantic::types::id::KindId;
    use telos_semantic::types::outcome::BlockReason;
    use telos_semantic::types::parameter::{GenericSignature, TypeParameterData, TypeParameterOwner};

    let fixture = Fixture::new(
        r#"
trait Parent<T: Type> {}
trait Child<T: Type> |= Parent<T> {}
trait Rival<T: Type> |= Parent<T> {}
trait Unrelated<T: Type> {}
trait Direct<T: Type> {}
class Carrier {}
impl Child<Int> for Carrier {}
impl Direct<Int> for Carrier {}
"#,
    );
    fixture.assert_no_error_diagnostics();
    let snapshot = &fixture.analysis.snapshot;
    let target = fixture.ty("Carrier");
    let int = fixture.ty("Int");
    let string = fixture.ty("String");
    let parent = TraitRef::new(fixture.decl("Parent"), vec![int]);
    let parent_wrong = TraitRef::new(fixture.decl("Parent"), vec![string]);
    let direct = TraitRef::new(fixture.decl("Direct"), vec![int]);
    let mut store = (*snapshot.store).clone();
    let owner = TypeParameterOwner::Declaration(fixture.decl("Carrier"));
    let open = store.intern_type_parameter(TypeParameterData::new(owner, 0, "Open", KindId::TYPE));
    let open = store.parameter_form(open);

    // Inject discovery-only heads, not fabricated successful witness plans.
    // The real positive witnesses remain the snapshot-published plans.
    let base = snapshot
        .conformance_index
        .iter()
        .find(|(_, head)| head.trait_ref.declaration == fixture.decl("Child"))
        .expect("source Child head")
        .1
        .clone();
    let mut competitor = |name: &str, local: u32, unbound: bool| {
        let mut head = base.clone();
        head.impl_id = ImplId::new(base.impl_id.module.clone(), ImplLocalId(local));
        head.head_id = ConformanceHeadId::new(head.impl_id.clone(), 0);
        let argument = if unbound {
            let owner = TypeParameterOwner::Impl(head.impl_id.clone());
            let parameter = store.intern_type_parameter(TypeParameterData::new(owner.clone(), 0, "T", KindId::TYPE));
            head.generic_signature = Some(GenericSignature::new(owner, Box::new([parameter])));
            store.parameter_form(parameter)
        } else {
            open
        };
        head.trait_ref = TraitRef::new(fixture.decl(name), vec![argument]);
        head
    };
    let direct_competitor = competitor("Direct", 10001, false);
    let rival_open = competitor("Rival", 10002, false);
    let rival_unbound = competitor("Rival", 10003, true);
    let unrelated = competitor("Unrelated", 10004, true);
    let mut rival_invalid = competitor("Rival", 10005, false);
    rival_invalid.trait_ref = TraitRef::new(fixture.decl("Rival"), vec![int]);
    let mut missing_surface = competitor("Unrelated", 10006, false);
    missing_surface.trait_ref = TraitRef::new(
        telos_semantic::identity::DeclarationId::new(base.impl_id.module.clone(), "UnavailableTrait".into()),
        vec![int],
    );

    let mut run = |index: &ConformanceIndex, trait_ref: &TraitRef| {
        resolve_conformance_evidence_with_surfaces(
            index,
            &snapshot.conformance_witness_plans,
            &snapshot.trait_surfaces,
            &snapshot.declarations,
            &mut store,
            snapshot.hierarchy.as_ref(),
            target,
            trait_ref,
        )
    };
    let baseline = &snapshot.conformance_index;
    assert!(matches!(run(baseline, &direct), R::Proven(_)));
    assert!(matches!(run(baseline, &parent), R::Proven(_)));
    assert_eq!(run(baseline, &parent_wrong), R::NotDeclared);
    let direct_open = TraitRef::new(fixture.decl("Direct"), vec![open]);
    let blocked = R::Blocked(BlockReason::UnknownType(UnknownReason::InferenceBlocked));
    assert_eq!(run(baseline, &direct_open), blocked);

    let mut index = (**baseline).clone();
    index.insert(direct_competitor);
    assert_eq!(run(&index, &direct), blocked);
    for head in [rival_open, rival_unbound] {
        let mut index = (**baseline).clone();
        index.insert(head);
        assert_eq!(run(&index, &parent), blocked);
    }
    let mut index = (**baseline).clone();
    index.insert(unrelated);
    assert!(matches!(run(&index, &parent), R::Proven(_)));
    let mut index = (**baseline).clone();
    let invalid_id = rival_invalid.impl_id.clone();
    index.insert(rival_invalid);
    assert_eq!(run(&index, &parent), R::InvalidSource(invalid_id));
    let mut index = (**baseline).clone();
    index.insert(missing_surface);
    assert_eq!(run(&index, &parent), R::Blocked(BlockReason::SuppressedDependency));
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
