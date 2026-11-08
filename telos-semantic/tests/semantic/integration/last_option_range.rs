use crate::semantic::support::WorkspaceFixture;
use telos_common::selector::Selector;
use telos_semantic::identity::{CallableId, DispatchSide};
use telos_semantic::impls::{ConformanceCompleteness, ConformanceTarget, RequirementSelectionTemplate};
use telos_semantic::types::store::TypeData;

#[test]
fn iterable_last_option_and_range_last_keep_distinct_callable_identities() {
    let fixture = WorkspaceFixture::new()
        .module(
            "main",
            r#"
trait Iterable {
  type Item
  lastOption -> Option<Self::Item> { None }
}

class Range {
  last -> Int { 7 }
}

impl Iterable for Range {
  type Item = Int
}
"#,
        )
        .analyze();

    let diagnostics = fixture.analysis.snapshot.all_diagnostics().collect::<Vec<_>>();
    assert!(diagnostics.is_empty(), "fixture should have no name-resolution, conformance, or type errors: {diagnostics:#?}");

    let snapshot = &fixture.analysis.snapshot;
    let iterable = fixture.decl("main", "Iterable");
    let iterable_surface = snapshot.trait_surfaces.get(&iterable).expect("Iterable trait surface");
    let last_option = iterable_surface
        .get_by_selector(&Selector::getter("lastOption").expect("getter selector"), DispatchSide::Instance)
        .expect("Iterable.lastOption getter");
    assert!(last_option.default_present, "lastOption should be supplied by the trait default");
    assert_eq!(last_option.signature.callable, last_option.callable);

    let option_return = last_option
        .signature
        .declared_return
        .canonical_type()
        .expect("lastOption return type");
    let TypeData::Applied { origin, arguments } = snapshot.store.get(option_return) else {
        panic!("Iterable.lastOption should return Option<Self::Item>");
    };
    assert_eq!(
        snapshot.store.nominal_origin_declaration(*origin).map(|decl| decl.name.as_ref()),
        Some("Option")
    );
    assert_eq!(arguments.len(), 1);
    let item_type = arguments[0].as_type_id().expect("Option item type");
    let TypeData::AssociatedProjection(item_projection) = snapshot.store.get(item_type) else {
        panic!("Iterable.lastOption should retain its Self::Item projection");
    };
    assert_eq!(item_projection.trait_ref.declaration, iterable);
    assert_eq!(
        iterable_surface
            .associated_type(&item_projection.requirement)
            .map(|requirement| requirement.name.as_ref()),
        Some("Item")
    );

    let range = fixture.decl("main", "Range");
    let range_last = CallableId::new(
        range.clone(),
        Selector::getter("last").expect("getter selector"),
        DispatchSide::Instance,
    );
    let range_last_signature = snapshot
        .callable_signatures
        .get(&range_last)
        .expect("Range.last getter signature");
    assert_eq!(
        snapshot
            .store
            .format_type(range_last_signature.published_return_knowledge().ty().expect("Range.last return type")),
        "Int"
    );
    assert_ne!(last_option.callable, range_last, "the two getters must retain distinct canonical callable identities");

    let contribution = snapshot
        .conformance_index
        .iter()
        .map(|(_, contribution)| contribution)
        .find(|contribution| {
            contribution.trait_ref.declaration == iterable && contribution.target == ConformanceTarget::Declaration(range.clone())
        })
        .expect("Range implements Iterable");
    assert!(contribution.authorized && contribution.eligible);

    let plan = snapshot
        .conformance_witness_plans
        .values()
        .find(|plan| plan.head_id == contribution.head_id)
        .expect("Range conformance witness plan");
    assert!(matches!(&plan.completeness, ConformanceCompleteness::Complete));
    assert!(matches!(
        plan.requirements.get(&last_option.requirement),
        Some(RequirementSelectionTemplate::TraitDefault { callable }) if callable == &last_option.callable
    ));
}
