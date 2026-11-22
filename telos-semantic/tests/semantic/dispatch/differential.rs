//! Differential route-law tests against the independent finite oracle.

use super::oracle::{Arm as ModelArm, FormationFailure, Model};
use telos_common::selector::{Selector, SelectorSlot};
use telos_semantic::core_surface::CoreDeclarationIds;
use telos_semantic::dispatch::{CallableParameter, CallableSignature};
use telos_semantic::identity::{CallableLocalId, DeclarationId, DispatchEntryId, DispatchSide, ModuleId};
use telos_semantic::route_kernel::{FixedRouteResolution, NoTraitAuthority, RouteInstantiation, select_route_arm};
use telos_semantic::routes::{
    RouteApplication, RouteApplicationError, RouteArgument, RouteCandidate, RouteFormationError, RouteRelationEnv, apply_route, form_declared_route_set,
};
use telos_semantic::types::evidence::{EvidenceOrigin, TypeKnowledge};
use telos_semantic::types::relation::MapTypeHierarchy;
use telos_semantic::types::{TypeId, TypeStore};

const ANY: usize = 0;
const A: usize = 1;
const A1: usize = 2;
const A2: usize = 3;
const B: usize = 4;
const B1: usize = 5;
const B2: usize = 6;
const R: usize = 7;
const R1: usize = 8;

struct World {
    store: TypeStore,
    hierarchy: MapTypeHierarchy,
    types: Vec<TypeId>,
    model: Model,
    owner: DeclarationId,
}

fn decl(name: &str) -> DeclarationId {
    DeclarationId::new(ModuleId::universe_root(), name.into())
}

fn world() -> World {
    let mut store = TypeStore::new();
    let mut hierarchy = MapTypeHierarchy::new();
    let any_decl = CoreDeclarationIds::default().any;
    let declarations = [
        any_decl.clone(),
        decl("OracleA"),
        decl("OracleA1"),
        decl("OracleA2"),
        decl("OracleB"),
        decl("OracleB1"),
        decl("OracleB2"),
        decl("OracleR"),
        decl("OracleR1"),
    ];
    for (child, parent) in [(A, ANY), (A1, A), (A2, A), (B, ANY), (B1, B), (B2, B), (R, ANY), (R1, R)] {
        hierarchy.insert(declarations[child].clone(), declarations[parent].clone());
    }
    let types = declarations.iter().cloned().map(|declaration| store.nominal(declaration)).collect();
    let model = Model::new(vec![None, Some(ANY), Some(A), Some(A), Some(ANY), Some(B), Some(B), Some(ANY), Some(R)]);
    World {
        store,
        hierarchy,
        types,
        model,
        owner: decl("OracleReceiver"),
    }
}

fn known(ty: TypeId) -> TypeKnowledge {
    TypeKnowledge::established(ty, EvidenceOrigin::Syntax)
}

fn selector(slots: usize) -> Selector {
    Selector::method("route", vec![SelectorSlot::Positional; slots]).expect("valid test selector")
}

fn production_candidates(world: &World, arms: &[ModelArm], order: &[usize]) -> (DispatchEntryId, Vec<RouteCandidate>) {
    let selector = selector(arms[0].parameters.len());
    let entry = DispatchEntryId::new(world.owner.clone(), selector.clone(), DispatchSide::Instance);
    let candidates = order
        .iter()
        .enumerate()
        .map(|(ordinal, source)| {
            let arm = &arms[*source];
            RouteCandidate {
                callable: entry.source_callable(CallableLocalId(ordinal as u32)),
                signature: CallableSignature::new(
                    selector.clone(),
                    arm.parameters
                        .iter()
                        .enumerate()
                        .map(|(slot, ty)| CallableParameter::new(format!("arg{slot}"), known(world.types[*ty])))
                        .collect(),
                    known(world.types[arm.result]),
                ),
                is_final: false,
                is_intrinsic: false,
                declared_result: true,
                range: None,
            }
        })
        .collect();
    (entry, candidates)
}

fn form(world: &mut World, arms: &[ModelArm], order: &[usize]) -> Result<telos_semantic::routes::DeclaredRouteSet, Vec<RouteFormationError>> {
    let (entry, candidates) = production_candidates(world, arms, order);
    let mut env = RouteRelationEnv {
        store: &mut world.store,
        hierarchy: &world.hierarchy,
    };
    form_declared_route_set(&mut env, entry, &candidates)
}

fn domain_model_ids(world: &World, route: &telos_semantic::routes::DeclaredRouteSet, rank: usize) -> Vec<usize> {
    route.arms[rank]
        .id
        .domain
        .parameters
        .iter()
        .map(|slot| world.types.iter().position(|ty| *ty == slot.ty).expect("fixture type belongs to finite model"))
        .collect()
}

fn production_selection(world: &mut World, route: &telos_semantic::routes::DeclaredRouteSet, arguments: &[usize]) -> Option<Vec<usize>> {
    let exact_selector = selector(arguments.len());
    let instantiation = RouteInstantiation {
        route,
        exact_selector: &exact_selector,
        generics: None,
    };
    let argument_types = arguments.iter().map(|index| world.types[*index]).collect::<Vec<_>>();
    let mut env = RouteRelationEnv {
        store: &mut world.store,
        hierarchy: &world.hierarchy,
    };
    match select_route_arm(&mut env, &mut NoTraitAuthority, &instantiation, &[], &argument_types).expect("kernel verdict") {
        FixedRouteResolution::Selected(selected) => Some(domain_model_ids(world, route, usize::from(selected.rank))),
        FixedRouteResolution::NoAdmittingArm(_) => None,
        FixedRouteResolution::GenericInstantiationFailure(failure) => {
            panic!("non-generic finite fixture unexpectedly failed generic instantiation: {failure:?}")
        }
    }
}

fn selected_domain(world: &mut World, route: &telos_semantic::routes::DeclaredRouteSet, arguments: &[usize]) -> Vec<usize> {
    production_selection(world, route, arguments).unwrap_or_else(|| panic!("expected selected route arm for arguments {arguments:?}"))
}

fn diamond() -> Vec<ModelArm> {
    vec![
        ModelArm {
            parameters: vec![A, B],
            result: R,
        },
        ModelArm {
            parameters: vec![A1, B],
            result: R1,
        },
        ModelArm {
            parameters: vec![A, B1],
            result: R1,
        },
        ModelArm {
            parameters: vec![A1, B1],
            result: R1,
        },
    ]
}

#[test]
fn finite_diamond_selection_agrees_with_independent_oracle() {
    let mut world = world();
    let arms = diamond();
    assert_eq!(world.model.validate(&arms), Ok(()));
    let route = form(&mut world, &arms, &[0, 1, 2, 3]).expect("coherent diamond forms");

    for left in [A, A1, A2] {
        for right in [B, B1, B2] {
            let expected_source = world.model.select(&arms, &[left, right]).expect("base arm covers the finite domain");
            let expected_domain = arms[expected_source].parameters.clone();
            let actual_domain = selected_domain(&mut world, &route, &[left, right]);
            assert_eq!(actual_domain, expected_domain, "selection disagreed for finite arguments ({left}, {right})");
        }
    }
}

#[test]
fn candidate_permutations_preserve_canonical_domains_and_selection() {
    let mut world = world();
    let arms = diamond();
    let baseline = form(&mut world, &arms, &[0, 1, 2, 3]).expect("baseline route");
    let expected_domains = (0..baseline.arms.len())
        .map(|rank| domain_model_ids(&world, &baseline, rank))
        .collect::<Vec<_>>();

    let mut permutation_count = 0;
    for first in 0..4 {
        for second in 0..4 {
            for third in 0..4 {
                for fourth in 0..4 {
                    let order = [first, second, third, fourth];
                    if order.iter().enumerate().any(|(index, value)| order[..index].contains(value)) {
                        continue;
                    }
                    permutation_count += 1;
                    let route = form(&mut world, &arms, &order).expect("permutation remains coherent");
                    let domains = (0..route.arms.len()).map(|rank| domain_model_ids(&world, &route, rank)).collect::<Vec<_>>();
                    assert_eq!(domains, expected_domains, "canonical arm order depended on source declaration order: {order:?}");
                    assert_eq!(selected_domain(&mut world, &route, &[A1, B1]), vec![A1, B1]);
                }
            }
        }
    }
    assert_eq!(permutation_count, 24);
}

#[test]
fn missing_meet_rejection_agrees_with_independent_oracle() {
    let mut world = world();
    let arms = vec![
        ModelArm {
            parameters: vec![A1, B],
            result: R,
        },
        ModelArm {
            parameters: vec![A, B1],
            result: R,
        },
    ];
    assert_eq!(world.model.validate(&arms), Err(FormationFailure::MissingMeet));
    let errors = form(&mut world, &arms, &[0, 1]).expect_err("unordered overlap without meet must be rejected");
    assert!(errors.iter().any(|error| matches!(error, RouteFormationError::MissingMeet { .. })));
}

#[test]
fn duplicate_domain_rejection_agrees_with_independent_oracle() {
    let mut world = world();
    let arms = vec![
        ModelArm {
            parameters: vec![A, B],
            result: R,
        },
        ModelArm {
            parameters: vec![A, B],
            result: R,
        },
    ];
    assert_eq!(world.model.validate(&arms), Err(FormationFailure::Duplicate));
    let errors = form(&mut world, &arms, &[0, 1]).expect_err("duplicate route domains must be rejected");
    assert!(errors.iter().any(|error| matches!(error, RouteFormationError::Duplicate { .. })));
}

#[test]
fn non_monotone_result_rejection_agrees_with_independent_oracle() {
    let mut world = world();
    let arms = vec![
        ModelArm {
            parameters: vec![A, B],
            result: R1,
        },
        ModelArm {
            parameters: vec![A1, B],
            result: R,
        },
    ];
    assert_eq!(world.model.validate(&arms), Err(FormationFailure::NonMonotoneResult));
    let errors = form(&mut world, &arms, &[0, 1]).expect_err("specialization may not widen its result");
    assert!(errors.iter().any(|error| matches!(error, RouteFormationError::NonMonotoneResult { .. })));
}

#[test]
fn static_union_coverage_agrees_with_finite_oracle() {
    let mut world = world();
    let arms = vec![
        ModelArm {
            parameters: vec![A1],
            result: R1,
        },
        ModelArm {
            parameters: vec![A2],
            result: R1,
        },
    ];
    assert_eq!(world.model.validate(&arms), Ok(()));
    let expected_sources = world.model.covering_arms(&arms, &[vec![A1, A2]]).expect("finite union is covered");
    assert_eq!(expected_sources, vec![0, 1]);

    let route = form(&mut world, &arms, &[0, 1]).expect("disjoint one-slot arms form");
    let union = world.store.union(&[world.types[A1], world.types[A2]]);
    let mut env = RouteRelationEnv {
        store: &mut world.store,
        hierarchy: &world.hierarchy,
    };
    let application = apply_route(&mut env, &route, &[RouteArgument::Static(union)]).expect("union is statically covered");
    let RouteApplication::Residual { results, dynamic, .. } = application else {
        panic!("union should require residual arm selection");
    };
    assert!(!dynamic);
    let mut domains = results.iter().map(|rank| domain_model_ids(&world, &route, *rank)[0]).collect::<Vec<_>>();
    domains.sort_unstable();
    assert_eq!(domains, vec![A1, A2]);
}

#[test]
fn static_union_coverage_hole_agrees_with_finite_oracle() {
    let mut world = world();
    let arms = vec![
        ModelArm {
            parameters: vec![A1],
            result: R1,
        },
        ModelArm {
            parameters: vec![A2],
            result: R1,
        },
    ];
    assert_eq!(world.model.validate(&arms), Ok(()));
    assert_eq!(world.model.covering_arms(&arms, &[vec![A1, A2, B1]]), None);

    let route = form(&mut world, &arms, &[0, 1]).expect("disjoint one-slot arms form");
    let a1 = world.types[A1];
    let a2 = world.types[A2];
    let b1 = world.types[B1];
    let union = world.store.union(&[a1, a2, b1]);
    let mut env = RouteRelationEnv {
        store: &mut world.store,
        hierarchy: &world.hierarchy,
    };
    let error = apply_route(&mut env, &route, &[RouteArgument::Static(union)]).expect_err("B1 leaves a static coverage hole");
    assert_eq!(
        error,
        RouteApplicationError::Uncovered {
            atom: vec![b1].into_boxed_slice()
        }
    );
}

#[test]
fn exhaustive_small_product_route_space_agrees_with_oracle() {
    // Exhaust every subset of the 3x3 nominal product lattice except the
    // empty and singleton cases, which are not route sets. Results are all R,
    // isolating coherence/selection from the separate monotonicity fixture.
    // This is deterministic: every failing mask is a stable finite
    // counterexample that can be promoted directly into a named regression.
    let domains = [
        vec![A, B],
        vec![A1, B],
        vec![A2, B],
        vec![A, B1],
        vec![A, B2],
        vec![A1, B1],
        vec![A1, B2],
        vec![A2, B1],
        vec![A2, B2],
    ];
    let mut checked_sets = 0usize;
    let mut admitted_sets = 0usize;
    let mut checked_calls = 0usize;

    for mask in 1usize..(1usize << domains.len()) {
        if mask.count_ones() < 2 {
            continue;
        }
        checked_sets += 1;
        let arms = domains
            .iter()
            .enumerate()
            .filter(|(index, _)| mask & (1usize << index) != 0)
            .map(|(_, parameters)| ModelArm {
                parameters: parameters.clone(),
                result: R,
            })
            .collect::<Vec<_>>();

        let mut world = world();
        let expected_admitted = world.model.validate(&arms).is_ok();
        let order = (0..arms.len()).collect::<Vec<_>>();
        let formed = form(&mut world, &arms, &order);

        assert_eq!(
            formed.is_ok(),
            expected_admitted,
            "production/oracle formation disagreement for finite route mask {mask:#011b}: {arms:?}; production={formed:?}"
        );

        let Ok(route) = formed else {
            continue;
        };
        admitted_sets += 1;

        for left in [A, A1, A2] {
            for right in [B, B1, B2] {
                checked_calls += 1;
                let expected = world.model.select(&arms, &[left, right]).map(|source| arms[source].parameters.clone());
                let actual = production_selection(&mut world, &route, &[left, right]);
                assert_eq!(
                    actual, expected,
                    "production/oracle selection disagreement for mask {mask:#011b}, arguments ({left}, {right}), arms={arms:?}"
                );
            }
        }
    }

    assert_eq!(checked_sets, (1usize << domains.len()) - 1 - domains.len());
    assert!(admitted_sets > 0, "finite enumeration must admit coherent route sets");
    assert_eq!(checked_calls, admitted_sets * 9);
}
