//! Canonical source semantics for combined conformance blocks (LANG011 B0.5).

use crate::semantic::support::Fixture;
use telos_semantic::diagnostic::DiagnosticCode;
use telos_semantic::identity::ConformanceHeadId;
use telos_semantic::impls::{ConformanceCompleteness, ConformanceContribution, ConformanceResolution, RequirementSelectionTemplate};
use telos_semantic::traits::TraitRef;
use telos_semantic::types::store::TypeData;

fn heads(fixture: &Fixture) -> Vec<(ConformanceHeadId, ConformanceContribution)> {
    let mut heads = fixture
        .analysis
        .snapshot
        .conformance_index
        .iter()
        .map(|(head_id, contribution)| (head_id.clone(), contribution.clone()))
        .collect::<Vec<_>>();
    heads.sort_by_key(|(head_id, _)| head_id.index);
    heads
}

fn diagnostic_signature(fixture: &Fixture) -> Vec<(String, String, usize, usize)> {
    let mut diagnostics = fixture
        .analysis
        .snapshot
        .all_diagnostics()
        .map(|diagnostic| {
            (
                format!("{:?}", diagnostic.code),
                diagnostic.message.clone(),
                diagnostic.primary_range.start,
                diagnostic.primary_range.end,
            )
        })
        .collect::<Vec<_>>();
    diagnostics.sort();
    diagnostics
}

fn resolve(fixture: &Fixture, store: &mut telos_semantic::TypeStore, target: telos_semantic::TypeId, trait_ref: &TraitRef) -> ConformanceResolution {
    telos_semantic::impls::resolve_conformance_evidence_with_surfaces(
        &fixture.analysis.snapshot.conformance_index,
        &fixture.analysis.snapshot.conformance_witness_plans,
        &fixture.analysis.snapshot.trait_surfaces,
        &fixture.analysis.snapshot.declarations,
        store,
        fixture.analysis.snapshot.hierarchy.as_ref(),
        target,
        trait_ref,
    )
}

#[test]
fn two_trait_block_publishes_independent_heads_and_witnesses() {
    let fixture = Fixture::new(
        r#"
trait Named { name() -> String }
trait Sized { size() -> Int }
class Product {}
impl Named + Sized for Product {
    name() -> String { "product" }
    size() -> Int { 1 }
}
"#,
    );
    let diagnostics = fixture.analysis.snapshot.all_diagnostics().collect::<Vec<_>>();
    assert!(diagnostics.is_empty(), "valid combined conformance diagnostics: {diagnostics:#?}");

    let heads = heads(&fixture);
    assert_eq!(heads.len(), 2, "one source block must publish one head per listed trait");
    assert_eq!(heads[0].0.source_impl, heads[1].0.source_impl, "heads retain their shared source owner");
    assert_eq!((heads[0].0.index, heads[1].0.index), (0, 1), "head indices follow source order");
    assert_eq!(heads[0].1.trait_ref.declaration, fixture.decl("Named"));
    assert_eq!(heads[1].1.trait_ref.declaration, fixture.decl("Sized"));

    let target = fixture.ty("Product");
    let mut store = (*fixture.analysis.snapshot.store).clone();
    let named_ref = TraitRef::new(fixture.decl("Named"), Vec::new());
    let sized_ref = TraitRef::new(fixture.decl("Sized"), Vec::new());
    let named = match resolve(&fixture, &mut store, target, &named_ref) {
        ConformanceResolution::Proven(evidence) => evidence,
        other => panic!("Named evidence should resolve independently, got {other:?}"),
    };
    let sized = match resolve(&fixture, &mut store, target, &sized_ref) {
        ConformanceResolution::Proven(evidence) => evidence,
        other => panic!("Sized evidence should resolve independently, got {other:?}"),
    };
    assert_eq!(named.source_head, heads[0].0);
    assert_eq!(sized.source_head, heads[1].0);
    assert_ne!(named.source_head, sized.source_head);
    assert_eq!(
        named
            .requirements
            .values()
            .filter_map(|selection| match selection {
                RequirementSelectionTemplate::ConformanceCallable { callable } => Some(callable.selector.encode()),
                _ => None,
            })
            .collect::<Vec<_>>(),
        vec!["name()".to_owned()],
    );
    assert_eq!(
        sized
            .requirements
            .values()
            .filter_map(|selection| match selection {
                RequirementSelectionTemplate::ConformanceCallable { callable } => Some(callable.selector.encode()),
                _ => None,
            })
            .collect::<Vec<_>>(),
        vec!["size()".to_owned()],
    );
}

#[test]
fn generic_combined_heads_keep_their_exact_applications() {
    let fixture = Fixture::new(
        r#"
trait First<T> { first(_ value: T) -> T }
trait Second<T> { second(_ value: T) -> T }
class Box<T> {}
impl<T> First<T> + Second<Int> for Box<T> {
    first(_ value: T) -> T { value }
    second(_ value: Int) -> Int { value }
}

"#,
    );
    let diagnostics = fixture.analysis.snapshot.all_diagnostics().collect::<Vec<_>>();
    assert!(diagnostics.is_empty(), "valid generic combined conformance diagnostics: {diagnostics:#?}");

    let heads = heads(&fixture);
    assert_eq!(heads.len(), 2);
    assert_eq!(heads[0].0.source_impl, heads[1].0.source_impl);
    let first_signature = heads[0].1.generic_signature.as_ref().expect("source impl generic binder");
    let second_signature = heads[1].1.generic_signature.as_ref().expect("same source impl generic binder");
    assert_eq!(first_signature.parameters, second_signature.parameters);
    assert_eq!(heads[0].1.trait_ref.declaration, fixture.decl("First"));
    assert_eq!(heads[1].1.trait_ref.declaration, fixture.decl("Second"));
    assert_eq!(heads[0].1.trait_ref.arguments.len(), 1);
    assert_eq!(heads[1].1.trait_ref.arguments.as_ref(), &[fixture.ty("Int")]);
    assert!(matches!(
        fixture.analysis.snapshot.store.get(heads[0].1.trait_ref.arguments[0]),
        TypeData::Parameter(parameter) if *parameter == first_signature.parameters[0]
    ));

    let mut store = (*fixture.analysis.snapshot.store).clone();
    let box_string = store
        .apply_type_form(fixture.ty("Box"), &[fixture.ty("String")])
        .expect("Box<String> application");
    let first_string = TraitRef::new(fixture.decl("First"), vec![fixture.ty("String")]);
    let second_int = TraitRef::new(fixture.decl("Second"), vec![fixture.ty("Int")]);
    let first = resolve(&fixture, &mut store, box_string, &first_string);
    let second = resolve(&fixture, &mut store, box_string, &second_int);
    assert!(
        matches!(first, ConformanceResolution::Proven(_)),
        "First<String> should resolve for Box<String>: {first:?}"
    );
    assert!(
        matches!(second, ConformanceResolution::Proven(_)),
        "Second<Int> should resolve for Box<String>: {second:?}"
    );
}

#[test]
fn each_combined_head_must_determine_every_impl_parameter() {
    let fixture = Fixture::new(
        r#"
trait Marker {}
trait Applied<T> {}
class Value {}
impl<T> Marker + Applied<T> for Value {}
"#,
    );
    let diagnostics = fixture.diagnostics(DiagnosticCode::ImplUnusedTypeParameter);
    assert!(
        !diagnostics.is_empty(),
        "Marker cannot determine T from its own target or trait reference"
    );
}

#[test]
fn complete_type_pack_arguments_determine_conformance_parameters() {
    let fixture = Fixture::new(
        r#"
from universe.collections.tuple import Tuple, CompleteTypePack
trait Marker {}
impl<***Es: CompleteTypePack> Marker for Tuple<***Es> {}
"#,
    );
    let diagnostics = fixture.diagnostics(DiagnosticCode::ImplUnusedTypeParameter);
    assert!(
        diagnostics.is_empty(),
        "a conformance target that carries its CompleteTypePack parameter determines it: {diagnostics:#?}"
    );
}

#[test]
fn one_shared_method_satisfies_equivalent_contracts_from_both_heads() {
    let fixture = Fixture::new(
        r#"
trait Left { render(_ value: Int) -> Int }
trait Right { render(_ value: Int) -> Int }
class Canvas {}
impl Left + Right for Canvas {
    render(_ value: Int) -> Int { value }
}
"#,
    );
    let diagnostics = fixture.analysis.snapshot.all_diagnostics().collect::<Vec<_>>();
    assert!(diagnostics.is_empty(), "shared witness diagnostics: {diagnostics:#?}");
    let heads = heads(&fixture);
    assert_eq!(heads.len(), 2);

    let selected_for = |head_id: &ConformanceHeadId| {
        let plan = fixture.analysis.snapshot.conformance_witness_plans.get(head_id).expect("per-head witness plan");
        assert!(matches!(plan.completeness, ConformanceCompleteness::Complete));
        let selected = plan
            .requirements
            .values()
            .filter_map(|selection| match selection {
                RequirementSelectionTemplate::ConformanceCallable { callable } => Some(callable.clone()),
                _ => None,
            })
            .collect::<Vec<_>>();
        assert_eq!(selected.len(), 1, "one render requirement per head");
        selected.into_iter().next().unwrap()
    };

    let left = selected_for(&heads[0].0);
    let right = selected_for(&heads[1].0);
    assert_eq!(left, right, "one source method must retain one identity while satisfying both contracts");
    assert_eq!(
        left.owner,
        telos_semantic::identity::CallableOwnerId::Conformance(heads[0].0.source_impl.clone())
    );
}

#[test]
fn associated_bindings_are_owned_by_the_unique_listed_trait_that_declares_them() {
    let fixture = Fixture::new(
        r#"
trait Left { type Item }
trait Right { type Element }
class Holder {}
impl Left + Right for Holder {
    type Item = Int
    type Element = String
}
"#,
    );
    let diagnostics = fixture.analysis.snapshot.all_diagnostics().collect::<Vec<_>>();
    assert!(
        diagnostics.is_empty(),
        "uniquely owned associated bindings should be accepted: {diagnostics:#?}"
    );
    let heads = heads(&fixture);
    assert_eq!(heads.len(), 2);

    for (head_id, contribution) in &heads {
        let surface = fixture
            .analysis
            .snapshot
            .trait_surfaces
            .get(&contribution.trait_ref.declaration)
            .expect("listed trait surface");
        let plan = fixture.analysis.snapshot.conformance_witness_plans.get(head_id).expect("per-head witness plan");
        assert!(matches!(plan.completeness, ConformanceCompleteness::Complete));
        let expected_name = if contribution.trait_ref.declaration == fixture.decl("Left") {
            "Item"
        } else {
            "Element"
        };
        let expected = surface.associated_type_by_name(expected_name).expect("owned associated requirement");
        assert_eq!(plan.associated_type_plan.bindings.len(), 1);
        assert!(plan.associated_type_plan.bindings.contains_key(&expected.requirement));
    }
}

#[test]
fn one_invalid_head_rejects_the_combined_source_block_deterministically() {
    let source = r#"
trait Ready {}
trait NeedsRun { run() -> Int }
class Task {}
impl Ready + NeedsRun for Task {}
"#;
    let first = Fixture::new(source);
    let second = Fixture::new(source);

    assert!(
        first.analysis.snapshot.has_errors(),
        "a missing NeedsRun witness invalidates the combined block"
    );
    assert!(
        first.diagnostics(DiagnosticCode::ImplConformanceIncomplete).len() > 0,
        "the invalid side must report an incomplete conformance: {:#?}",
        first.analysis.snapshot.all_diagnostics().collect::<Vec<_>>()
    );
    assert_eq!(
        diagnostic_signature(&first),
        diagnostic_signature(&second),
        "partial-invalid rejection and its source diagnostics must be deterministic"
    );
}

#[test]
fn coherence_collision_on_one_head_points_to_the_original_combined_block() {
    let source = r#"
trait Base {}
trait Extra {}
class Node {}
impl Base for Node {}
impl Base + Extra for Node {}
"#;
    let fixture = Fixture::new(source);
    let overlaps = fixture.diagnostics(DiagnosticCode::ImplConformanceOverlap);
    assert!(!overlaps.is_empty(), "the combined Base head collides with the existing Base conformance");
    let combined_start = source.find("impl Base + Extra for Node").expect("combined source block");
    assert!(
        overlaps.iter().any(|diagnostic| diagnostic.primary_range.start == combined_start),
        "the collision must point at the original combined block, not a synthetic clone: {overlaps:#?}"
    );
}

#[test]
fn combined_guarded_rules_keep_independent_heads() {
    let fixture = Fixture::new(
        r#"
trait Guard {}
trait First {}
trait Second {}
class Value {}
impl Guard for Value {}
impl<T> First + Second for T where T |= Guard {}
"#,
    );
    fixture.assert_no_error_diagnostics();
    let rules = fixture.analysis.snapshot.derived_conformance_rules.iter().collect::<Vec<_>>();
    assert_eq!(rules.len(), 2);
    assert_eq!(rules[0].head_id.source_impl, rules[1].head_id.source_impl);
    assert_ne!(rules[0].head_id, rules[1].head_id);
    for name in ["First", "Second"] {
        let mut store = (*fixture.analysis.snapshot.store).clone();
        let mut context = telos_semantic::generic_evidence::ConformanceProofContext::new(
            None,
            Some(&fixture.analysis.snapshot.conformance_index),
            Some(&fixture.analysis.snapshot.conformance_witness_plans),
            Some(&fixture.analysis.snapshot.trait_surfaces),
            Some(&fixture.analysis.snapshot.declarations),
            Some(fixture.analysis.snapshot.hierarchy.as_ref()),
            Some(&mut store),
        )
        .with_derived_rules(Some(&fixture.analysis.snapshot.derived_conformance_rules));
        let key = telos_semantic::generic_evidence::GenericConformanceKey::new(
            telos_semantic::types::parameter::TypeTerm::Canonical(fixture.ty("Value")),
            TraitRef::new(fixture.decl(name), Vec::new()),
        );
        let proof = telos_semantic::generic_evidence::prove_conformance_with_context(&key, &mut context);
        assert!(matches!(proof, telos_semantic::generic_evidence::GenericConformanceProof::Proven(_)), "{name}: {proof:?}");
    }
}
