//! Incremental identity and cold-analysis parity for combined conformance heads.

use super::support::single_module_input;
use telos_modules::ModuleId;
use telos_modules::identity::{ModuleComponent, ModulePath, ResolvedProjectId};
use telos_semantic::db::{ProductFingerprint, QueryKey};
use telos_semantic::identity::ConformanceHeadId;
use telos_semantic::impls::{ConformanceCompleteness, RequirementSelectionTemplate};
use telos_semantic::session::SemanticWorkspaceSession;
use telos_semantic::snapshot::SemanticSnapshot;
use telos_semantic::traits::TraitRef;

fn module_id() -> ModuleId {
    ModuleId::resolved(
        ResolvedProjectId::from_raw(311),
        ModulePath::from_components(vec![ModuleComponent::from_identifier("main").unwrap()]),
    )
}

fn head_products(snapshot: &SemanticSnapshot) -> Vec<(ConformanceHeadId, TraitRef, ProductFingerprint)> {
    let mut products = snapshot
        .conformance_index
        .iter()
        .map(|(head_id, contribution)| {
            let plan = snapshot
                .conformance_witness_plans
                .get(head_id)
                .expect("every source conformance head has a witness plan");
            assert_eq!(plan.head_id, *head_id);
            assert_eq!(plan.impl_id, head_id.source_impl);
            (head_id.clone(), contribution.trait_ref.clone(), plan.fingerprint)
        })
        .collect::<Vec<_>>();
    products.sort_by_key(|(head_id, _, _)| head_id.index);
    products
}

#[test]
fn editing_one_combined_head_matches_cold_analysis_and_preserves_sibling_identity() {
    let module = module_id();
    let before = r#"
trait First {}
trait Second {}
trait Third {}
class Subject {}
impl First + Second for Subject {}
"#;
    let after = before.replace("First + Second", "First + Third");

    let mut incremental_session = SemanticWorkspaceSession::new();
    let initial = incremental_session
        .update(single_module_input(module.clone(), before, 1))
        .expect("initial combined conformance analysis");
    assert!(!initial.snapshot.has_errors(), "initial diagnostics: {:?}", initial.snapshot.diagnostics);
    let initial_heads = head_products(&initial.snapshot);
    assert_eq!(initial_heads.len(), 2);
    assert_eq!(initial_heads[0].0.index, 0);
    assert_eq!(initial_heads[1].0.index, 1);

    let incremental = incremental_session
        .update(single_module_input(module.clone(), &after, 2))
        .expect("incremental combined head edit");
    let cold = SemanticWorkspaceSession::new()
        .update(single_module_input(module, &after, 2))
        .expect("cold analysis after combined head edit");
    assert!(
        !incremental.snapshot.has_errors(),
        "incremental diagnostics: {:?}",
        incremental.snapshot.diagnostics
    );
    assert!(!cold.snapshot.has_errors(), "cold diagnostics: {:?}", cold.snapshot.diagnostics);

    let incremental_heads = head_products(&incremental.snapshot);
    let cold_heads = head_products(&cold.snapshot);
    assert_eq!(
        incremental_heads, cold_heads,
        "per-head identities, applications, and witness fingerprints match cold analysis"
    );
    assert_eq!(incremental.snapshot.diagnostics, cold.snapshot.diagnostics);
    assert_eq!(incremental_heads[0].0, initial_heads[0].0, "the unchanged first head keeps its source identity");
    assert_eq!(incremental_heads[1].0, initial_heads[1].0, "the edited second head keeps its ordinal identity");
    assert_eq!(incremental_heads[0].1, initial_heads[0].1, "the sibling trait application is unchanged");
    assert_eq!(incremental_heads[0].2, initial_heads[0].2, "the sibling witness product remains unchanged");
    assert_ne!(incremental_heads[1].1, initial_heads[1].1, "the edited head now names the new trait");
    assert_ne!(incremental_heads[1].2, initial_heads[1].2, "the edited head receives a new witness fingerprint");
}


#[test]
fn negative_witness_route_becoming_present_replans_exact_conformance_head() {
    let module = module_id();
    let before = r#"
trait Value { value -> Int }
class Subject {}
impl Value for Subject {}
"#;
    let after = r#"
trait Value { value -> Int }
class Subject { value -> Int { 1 } }
impl Value for Subject {}
"#;

    let mut session = SemanticWorkspaceSession::new();
    let initial = session
        .update(single_module_input(module.clone(), before, 1))
        .expect("initial missing-route conformance analysis");
    assert!(initial.snapshot.has_errors(), "the missing inherent witness must leave the conformance incomplete");

    let (head_id, _) = initial
        .snapshot
        .conformance_index
        .iter()
        .next()
        .expect("source conformance head");
    let head_id = head_id.clone();
    let initial_plan = initial
        .snapshot
        .conformance_witness_plans
        .get(&head_id)
        .expect("initial witness plan");
    assert!(
        matches!(initial_plan.completeness, ConformanceCompleteness::Incomplete { .. }),
        "missing route must remain an incomplete semantic plan"
    );
    let requirement = initial_plan
        .requirement_views
        .keys()
        .next()
        .expect("Value.value requirement")
        .clone();
    let route_key = QueryKey::EffectiveWitnessRoute(telos_semantic::db::key::EffectiveWitnessRouteKey {
        head: head_id.clone(),
        requirement,
    });
    let negative_fingerprint = session
        .db()
        .ready_product_fingerprint(&route_key)
        .expect("negative witness route is a published product");

    let incremental = session
        .update(single_module_input(module.clone(), after, 2))
        .expect("incremental route addition");
    let cold = SemanticWorkspaceSession::new()
        .update(single_module_input(module, after, 2))
        .expect("cold route addition");
    assert!(
        !incremental.snapshot.has_errors(),
        "adding the inherent witness should complete the conformance: {:?}",
        incremental.snapshot.diagnostics
    );
    assert!(!cold.snapshot.has_errors(), "cold diagnostics: {:?}", cold.snapshot.diagnostics);
    assert_eq!(incremental.snapshot.diagnostics, cold.snapshot.diagnostics);

    let positive_fingerprint = session
        .db()
        .ready_product_fingerprint(&route_key)
        .expect("positive witness route is a published product");
    assert_ne!(
        negative_fingerprint, positive_fingerprint,
        "NotFound -> Candidate must change the exact route product"
    );

    let incremental_plan = incremental
        .snapshot
        .conformance_witness_plans
        .get(&head_id)
        .expect("replanned witness plan");
    let cold_plan = cold
        .snapshot
        .conformance_witness_plans
        .get(&head_id)
        .expect("cold witness plan");
    assert_eq!(incremental_plan.fingerprint, cold_plan.fingerprint);
    assert!(
        incremental_plan.requirements.values().any(|selection| {
            matches!(
                selection,
                RequirementSelectionTemplate::InherentCallable { callable, .. }
                    if callable.selector.encode() == "value"
            )
        }),
        "the replanned conformance must select the newly added inherent getter"
    );
}
