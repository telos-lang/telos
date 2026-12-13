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
    assert!(
        initial.snapshot.has_errors(),
        "the missing inherent witness must leave the conformance incomplete"
    );

    let (head_id, _) = initial.snapshot.conformance_index.iter().next().expect("source conformance head");
    let head_id = head_id.clone();
    let initial_plan = initial.snapshot.conformance_witness_plans.get(&head_id).expect("initial witness plan");
    assert!(
        matches!(initial_plan.completeness, ConformanceCompleteness::Incomplete { .. }),
        "missing route must remain an incomplete semantic plan"
    );
    let requirement = initial_plan.requirement_views.keys().next().expect("Value.value requirement").clone();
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

    let incremental_plan = incremental.snapshot.conformance_witness_plans.get(&head_id).expect("replanned witness plan");
    let cold_plan = cold.snapshot.conformance_witness_plans.get(&head_id).expect("cold witness plan");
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

/// Ordinary fallback dispatch must observe empty and competing explicit
/// candidate sets, not only the selected witness. Append edits preserve all
/// preceding source coordinates so range changes cannot explain rechecks.
#[test]
fn ordinary_trait_dispatch_observes_negative_and_competing_candidate_buckets() {
    use telos_common::selector::Selector;
    use telos_semantic::diagnostic::DiagnosticCode;
    use telos_semantic::identity::DeclarationId;
    use telos_semantic::identity::DispatchSide;
    use telos_semantic::trait_dispatch::{TraitDispatchBucketKey, TraitDispatchTargetFamily};
    let module = module_id();
    let base = r#"
trait First { tag -> String { "first" } }
trait Second { tag -> String { "second" } }
class Subject {}
class Other {}
class Caller { read(_ user: Subject) -> String { user.tag } }
"#;
    let unrelated = format!("{base}\nimpl First for Other {{}}\n");
    let one = format!("{unrelated}\nimpl First for Subject {{}}\n");
    let two = format!("{one}\nimpl Second for Subject {{}}\n");
    let mut session = SemanticWorkspaceSession::new();
    let bucket = QueryKey::TraitDispatchBucket(TraitDispatchBucketKey {
        target_family: TraitDispatchTargetFamily::Declaration(DeclarationId::new(module.clone(), "Subject".into())),
        selector: Selector::getter("tag").unwrap(),
        side: DispatchSide::Instance,
    });
    let mut prior = None;
    for (index, source) in [base, &unrelated, &one, &two, &one, &unrelated].into_iter().enumerate() {
        let revision = index as u64 + 1;
        let update = session
            .update(single_module_input(module.clone(), source, revision))
            .expect("incremental dispatch update");
        let cold = SemanticWorkspaceSession::new()
            .update(single_module_input(module.clone(), source, revision))
            .expect("cold dispatch update");
        let owner = DeclarationId::new(module.clone(), "Caller".into());
        let callable = update
            .snapshot
            .callable_analyses
            .keys()
            .find(|id| id.try_declaration_owner() == Some(&owner) && id.selector.encode() == "read(_)")
            .expect("caller");
        let body = QueryKey::CallableBody(callable.clone());
        let fp = session
            .db()
            .ready_product_fingerprint(&bucket)
            .expect("observed bucket must be published, even empty");
        assert!(
            session
                .db()
                .index()
                .dependencies_of(&body)
                .expect("caller edges")
                .iter()
                .any(|edge| edge.dependency == bucket && edge.observed_fingerprint == fp),
            "caller must observe exact bucket at step {index}"
        );
        assert_eq!(update.snapshot.diagnostics, cold.snapshot.diagnostics, "cold parity step {index}");
        let selection_count = |snapshot: &SemanticSnapshot| {
            snapshot
                .callable_analyses
                .get(callable)
                .expect("caller analysis")
                .expressions
                .values()
                .filter(|expression| expression.trait_dispatch.is_some())
                .count()
        };
        assert_eq!(
            selection_count(&update.snapshot),
            selection_count(&cold.snapshot),
            "cold selection parity step {index}"
        );
        assert_eq!(
            selection_count(&update.snapshot),
            usize::from(matches!(index, 2 | 4)),
            "selected witness step {index}"
        );
        assert_eq!(
            update.snapshot.all_diagnostics().any(|d| d.code == DiagnosticCode::TraitDispatchAmbiguous),
            index == 3,
            "ambiguity step {index}"
        );
        let body_revision = session.db().query_state(&body).and_then(|state| state.revision()).expect("body revision");
        if let Some((old_fp, old_revision)) = prior {
            if index == 1 {
                assert_eq!(old_fp, fp, "unrelated candidate does not change empty bucket");
                assert_eq!(old_revision, body_revision, "unrelated candidate should not execute consumer");
            } else {
                assert_ne!(old_fp, fp, "matching candidate addition/removal changes bucket");
                assert_ne!(old_revision, body_revision, "matching candidate change rechecks consumer");
            }
        }
        prior = Some((fp, body_revision));
    }
}

/// Guarded rules contribute through selector discovery even when no explicit
/// receiver-family bucket exists. Their live-only root must observe absence,
/// admission, condition changes, competing candidates and deletion.
#[test]
fn ordinary_guarded_dispatch_observes_selector_candidate_emergence() {
    use telos_common::selector::Selector;
    use telos_semantic::diagnostic::DiagnosticCode;
    use telos_semantic::identity::{DeclarationId, DispatchSide};
    use telos_semantic::trait_dispatch::{TraitDispatchBucketKey, TraitDispatchTargetFamily};
    let module = module_id();
    let base = r#"
trait Gate {}
trait Extra {}
trait Tagged { tag -> String { "tag" } }
trait Other { other -> String { "other" } }
trait Named { tag -> String { "named" } }
class Subject {}
impl Gate for Subject {}
class Caller { read(_ user: Subject) -> String { user.tag } }
"#;
    let unrelated = format!("{base}\nimpl<T> Other for T where T |= Gate {{}}\n");
    let one = format!("{unrelated}\nimpl<T> Tagged for T where T |= Gate {{}}\n");
    let tightened = one.replace("Tagged for T where T |= Gate", "Tagged for T where T |= Gate, T |= Extra");
    let competing = format!("{one}\nimpl Named for Subject {{}}\n");
    let selector = Selector::getter("tag").unwrap();
    let key = QueryKey::DerivedDispatchCandidates(selector.clone(), DispatchSide::Instance);
    let explicit = QueryKey::TraitDispatchBucket(TraitDispatchBucketKey {
        target_family: TraitDispatchTargetFamily::Declaration(DeclarationId::new(module.clone(), "Subject".into())),
        selector,
        side: DispatchSide::Instance,
    });
    let mut session = SemanticWorkspaceSession::new();
    let mut prior = None;
    for (index, source) in [base, &unrelated, &one, &tightened, &one, &competing, &one, &unrelated].into_iter().enumerate() {
        let revision = index as u64 + 1;
        eprintln!("guarded dispatch step {index}");
        let update = session
            .update(single_module_input(module.clone(), source, revision))
            .unwrap_or_else(|error| panic!("incremental guarded dispatch step {index}: {error:?}"));
        let cold = SemanticWorkspaceSession::new()
            .update(single_module_input(module.clone(), source, revision))
            .expect("cold guarded dispatch");
        let owner = DeclarationId::new(module.clone(), "Caller".into());
        let callable = update
            .snapshot
            .callable_analyses
            .keys()
            .find(|id| id.try_declaration_owner() == Some(&owner) && id.selector.encode() == "read(_)")
            .expect("caller");
        let body = QueryKey::CallableBody(callable.clone());
        let fp = session.db().ready_product_fingerprint(&key).expect("guarded candidate root, even empty");
        let explicit_fp = session.db().ready_product_fingerprint(&explicit).expect("explicit candidate root");
        assert!(
            session
                .db()
                .index()
                .dependencies_of(&body)
                .expect("body edges")
                .iter()
                .any(|edge| edge.dependency == key && edge.observed_fingerprint == fp),
            "observed guarded candidate root at step {index}"
        );
        assert_eq!(update.snapshot.diagnostics, cold.snapshot.diagnostics, "cold diagnostics step {index}");
        let selected = |snapshot: &SemanticSnapshot| {
            snapshot
                .callable_analyses
                .get(callable)
                .expect("caller analysis")
                .expressions
                .values()
                .filter(|expr| expr.trait_dispatch.is_some())
                .count()
        };
        assert_eq!(selected(&update.snapshot), selected(&cold.snapshot), "cold selection parity step {index}");
        assert_eq!(
            selected(&update.snapshot),
            usize::from(matches!(index, 2 | 4 | 6)),
            "selected guarded candidate step {index}"
        );
        assert_eq!(
            update.snapshot.all_diagnostics().any(|d| d.code == DiagnosticCode::TraitDispatchAmbiguous),
            index == 5,
            "ambiguity step {index}"
        );
        let body_revision = session.db().query_state(&body).and_then(|state| state.revision()).expect("body revision");
        if let Some((old_fp, old_explicit, old_revision)) = prior {
            if matches!(index, 1 | 5 | 6) {
                assert_eq!(fp, old_fp, "unrelated or explicit-only change must preserve derived discovery root");
            } else {
                assert_ne!(fp, old_fp, "guarded rule change must alter root at step {index}");
            }
            if !matches!(index, 5 | 6) {
                assert_eq!(explicit_fp, old_explicit, "guarded rule change must not alter explicit bucket");
            }
            if index != 1 {
                assert_ne!(body_revision, old_revision, "affected body rechecked at step {index}");
            }
        }
        prior = Some((fp, explicit_fp, body_revision));
    }
}

/// The discovery fingerprint is constant while a rejected guarded candidate
/// becomes applicable via a previously absent antecedent. Observe its source
/// catalog even when the candidate produces no selected witness.
#[test]
fn ordinary_dispatch_observes_rejected_guard_antecedent_catalog() {
    use telos_common::selector::Selector;
    use telos_semantic::diagnostic::DiagnosticCode;
    use telos_semantic::identity::{DeclarationId, DispatchSide};
    let module = module_id();
    let base = r#"
trait Gate {}
trait Extra {}
trait Tagged { tag -> String { "tag" } }
trait Named { tag -> String { "named" } }
class Subject {}
class Caller { read(_ user: Subject) -> String { user.tag } }
impl<T> Tagged for T where T |= Gate {}
impl<T> Named for T where T |= Extra {}
"#;
    let one = format!("{base}\nimpl Gate for Subject {{}}\n");
    let two = format!("{one}\nimpl Extra for Subject {{}}\n");
    let key = QueryKey::DerivedDispatchCandidates(Selector::getter("tag").unwrap(), DispatchSide::Instance);
    let catalog = QueryKey::ConformanceCandidateCatalog(module.clone());
    let mut session = SemanticWorkspaceSession::new();
    let mut previous = None;
    for (index, source) in [base, &one, &two, &one, base].into_iter().enumerate() {
        let revision = index as u64 + 1;
        let update = session
            .update(single_module_input(module.clone(), source, revision))
            .unwrap_or_else(|e| panic!("step {index}: {e:?}"));
        let cold = SemanticWorkspaceSession::new()
            .update(single_module_input(module.clone(), source, revision))
            .unwrap();
        let owner = DeclarationId::new(module.clone(), "Caller".into());
        let callable = update
            .snapshot
            .callable_analyses
            .keys()
            .find(|id| id.try_declaration_owner() == Some(&owner) && id.selector.encode() == "read(_)")
            .unwrap();
        let body = QueryKey::CallableBody(callable.clone());
        let fp = session.db().ready_product_fingerprint(&key).expect("guarded discovery root");
        let catalog_fp = session.db().ready_product_fingerprint(&catalog).expect("source catalog root");
        assert!(
            session
                .db()
                .index()
                .dependencies_of(&body)
                .unwrap()
                .iter()
                .any(|edge| edge.dependency == catalog && edge.observed_fingerprint == catalog_fp),
            "actual catalog edge at step {index}"
        );
        assert!(
            !session
                .db()
                .index()
                .dependencies_of(&body)
                .unwrap()
                .iter()
                .any(|edge| matches!(edge.dependency, QueryKey::GenericConformance(_))),
            "contextual dispatch must not publish a global proof edge"
        );
        let selected = |snapshot: &SemanticSnapshot| {
            snapshot
                .callable_analyses
                .get(callable)
                .unwrap()
                .expressions
                .values()
                .filter(|expr| expr.trait_dispatch.is_some())
                .count()
        };
        assert_eq!(update.snapshot.diagnostics, cold.snapshot.diagnostics, "diagnostic parity at step {index}");
        assert_eq!(selected(&update.snapshot), selected(&cold.snapshot), "selection parity at step {index}");
        assert_eq!(selected(&update.snapshot), usize::from(matches!(index, 1 | 3)));
        assert_eq!(
            update.snapshot.all_diagnostics().any(|d| d.code == DiagnosticCode::TraitDispatchAmbiguous),
            index == 2
        );
        let body_revision = session.db().query_state(&body).and_then(|state| state.revision()).unwrap();
        if let Some((old_fp, old_catalog, old_revision)) = previous {
            assert_eq!(fp, old_fp, "guarded discovery unchanged");
            assert_ne!(catalog_fp, old_catalog, "formal source catalog changed");
            assert_ne!(body_revision, old_revision, "affected body rechecked");
        }
        previous = Some((fp, catalog_fp, body_revision));
    }
}
