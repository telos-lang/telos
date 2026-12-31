//! Transfer functions for path-sensitive state update (Spec 04.5).

use super::predicate::{FlowPredicate, PredicateAuthority, TrustedFlowPredicate};
use super::state::FlowState;
use crate::identity::BindingId;
use crate::types::evidence::{EvidenceOrigin, EvidenceStatus, TypeKnowledge, UnknownReason};
use crate::types::id::TypeId;
use crate::types::outcome::{BudgetReport, CancellationToken, QueryBudget, RelationOutcome};
use crate::types::relation::{self, TypeHierarchy};
use crate::types::store::TypeStore;

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct AppliedFlowRefinement {
    pub binding: BindingId,
    pub prior: TypeKnowledge,
    pub refined: TypeKnowledge,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum PredicateTransfer {
    Unchanged,
    Refined(AppliedFlowRefinement),
    Contradiction { binding: BindingId, prior: TypeKnowledge },
    Cancelled,
    BudgetExceeded(BudgetReport),
    InternalFailure(String),
}

fn check_subtype_for_transfer(
    store: &mut TypeStore,
    hierarchy: &dyn TypeHierarchy,
    sub: TypeId,
    sup: TypeId,
    budget: &mut QueryBudget,
    cancel: &CancellationToken,
) -> Result<bool, PredicateTransfer> {
    match relation::check_subtype_bounded(store, hierarchy, sub, sup, budget, cancel) {
        RelationOutcome::Proven { .. } => Ok(true),
        RelationOutcome::Refuted(_) | RelationOutcome::Blocked(_) | RelationOutcome::DynamicBoundary(_) => Ok(false),
        RelationOutcome::Cancelled => Err(PredicateTransfer::Cancelled),
        RelationOutcome::BudgetExceeded(report) => Err(PredicateTransfer::BudgetExceeded(report)),
        RelationOutcome::InternalFailure(message) => Err(PredicateTransfer::InternalFailure(message)),
    }
}

/// Compatibility wrapper without caller resource control.
/// Authoritative checker/flow paths must use [`apply_predicate_with_control`].
pub fn apply_predicate(state: &mut FlowState, predicate: &TrustedFlowPredicate, store: &mut TypeStore, hierarchy: &dyn TypeHierarchy) -> PredicateTransfer {
    let mut budget = QueryBudget::default();
    let cancel = CancellationToken::new();
    apply_predicate_with_control(state, predicate, store, hierarchy, &mut budget, &cancel)
}

/// Applies a trusted predicate using caller resource control and returns the transfer outcome.
pub fn apply_predicate_with_control(
    state: &mut FlowState,
    predicate: &TrustedFlowPredicate,
    store: &mut TypeStore,
    hierarchy: &dyn TypeHierarchy,
    budget: &mut QueryBudget,
    cancel: &CancellationToken,
) -> PredicateTransfer {
    if cancel.is_cancelled() {
        return PredicateTransfer::Cancelled;
    }
    if let FlowPredicate::IsInstance { target, .. } | FlowPredicate::IsNotInstance { target, .. } = &predicate.predicate
        && store.proper_type(*target).is_err()
    {
        // Internal producers (including exact-case refinement) still carry a
        // TypeId. Fail closed before either changing flow knowledge or
        // publishing the predicate in the fact set.
        return PredicateTransfer::Unchanged;
    }

    let binding = predicate.predicate.binding();
    let prior = binding.and_then(|binding| state.get_current_type(binding)).cloned();
    let Some(binding) = binding else {
        return PredicateTransfer::Unchanged;
    };
    let Some(prior) = prior else {
        return PredicateTransfer::Unchanged;
    };

    let outcome = match &predicate.predicate {
        FlowPredicate::IsInstance { target, .. } => {
            positive_type_refinement(state, binding, &prior, *target, predicate.authority, store, hierarchy, budget, cancel)
        }
        FlowPredicate::IsNotInstance { target, .. } => negative_type_refinement(state, binding, &prior, *target, store, hierarchy, budget, cancel),
        FlowPredicate::IsNil { .. } => positive_nil_refinement(state, binding, &prior, store, hierarchy, budget, cancel),
        FlowPredicate::NotNil { .. } => negative_nil_refinement(state, binding, &prior, store, hierarchy, budget, cancel),
        FlowPredicate::Equal { target, .. } => positive_equal_refinement(state, binding, &prior, *target, store, hierarchy, budget, cancel),
        FlowPredicate::NotEqual { target, .. } => negative_equal_refinement(state, binding, &prior, *target, store, hierarchy, budget, cancel),
        FlowPredicate::EqualLiteral { .. }
        | FlowPredicate::NotEqualLiteral { .. }
        | FlowPredicate::OrderedPredicate { .. }
        | FlowPredicate::Truthy { .. }
        | FlowPredicate::Falsy { .. }
        | FlowPredicate::Understands { .. } => PredicateTransfer::Unchanged,
    };

    if matches!(
        outcome,
        PredicateTransfer::Cancelled | PredicateTransfer::BudgetExceeded(_) | PredicateTransfer::InternalFailure(_)
    ) {
        return outcome;
    }

    state.facts.insert_unexplained(predicate.predicate.clone());
    outcome
}

fn positive_type_refinement(
    state: &mut FlowState,
    binding: BindingId,
    prior: &TypeKnowledge,
    target: TypeId,
    authority: PredicateAuthority,
    store: &mut TypeStore,
    hierarchy: &dyn TypeHierarchy,
    budget: &mut QueryBudget,
    cancel: &CancellationToken,
) -> PredicateTransfer {
    match prior {
        TypeKnowledge::Unknown(_) => {
            if authority == PredicateAuthority::AuthoritativeObservation {
                let refined = TypeKnowledge::established(target, EvidenceOrigin::Flow);
                state.assign(binding, refined.clone());
                PredicateTransfer::Refined(AppliedFlowRefinement {
                    binding,
                    prior: prior.clone(),
                    refined,
                })
            } else {
                PredicateTransfer::Unchanged
            }
        }
        // A runtime observation checks the Dynamic value itself, so the
        // path gains a checked fact while the binding contract stays Dynamic.
        TypeKnowledge::Dynamic(_) if authority == PredicateAuthority::AuthoritativeObservation => {
            let refined = TypeKnowledge::established(target, EvidenceOrigin::Flow);
            state.assign(binding, refined.clone());
            PredicateTransfer::Refined(AppliedFlowRefinement {
                binding,
                prior: prior.clone(),
                refined,
            })
        }
        TypeKnowledge::Dynamic(_) => PredicateTransfer::Unchanged,
        TypeKnowledge::Known(evidence) => {
            let prior_ty = evidence.ty();
            let prior_status = evidence.status();

            if prior_status == EvidenceStatus::Established {
                let is_sub = match check_subtype_for_transfer(store, hierarchy, prior_ty, target, budget, cancel) {
                    Ok(v) => v,
                    Err(terminal) => return terminal,
                };
                if is_sub {
                    PredicateTransfer::Unchanged
                } else {
                    let is_sup = match check_subtype_for_transfer(store, hierarchy, target, prior_ty, budget, cancel) {
                        Ok(v) => v,
                        Err(terminal) => return terminal,
                    };
                    if is_sup {
                        let refined = TypeKnowledge::established(target, EvidenceOrigin::Flow);
                        state.assign(binding, refined.clone());
                        PredicateTransfer::Refined(AppliedFlowRefinement {
                            binding,
                            prior: prior.clone(),
                            refined,
                        })
                    } else if let crate::types::store::TypeData::Union(members) = store.get(prior_ty).clone() {
                        // `prior ∩ target`, member-wise. A member that is neither a
                        // subtype nor provably disjoint still overlaps the target;
                        // its overlap is soundly approximated by `target` itself.
                        let mut matched = Vec::<TypeId>::new();
                        for member in members.iter().copied() {
                            let member_sub = match check_subtype_for_transfer(store, hierarchy, member, target, budget, cancel) {
                                Ok(v) => v,
                                Err(terminal) => return terminal,
                            };
                            let overlap = if member_sub {
                                member
                            } else if crate::checker::type_test::prove_disjoint(store, hierarchy, member, target) {
                                continue;
                            } else if authority == PredicateAuthority::AuthoritativeObservation {
                                target
                            } else {
                                member
                            };
                            if !matched.contains(&overlap) {
                                matched.push(overlap);
                            }
                        }
                        if !matched.is_empty() {
                            let refined_ty = store.union(&matched);
                            let refined = TypeKnowledge::established(refined_ty, EvidenceOrigin::Flow);
                            if refined != *prior {
                                state.assign(binding, refined.clone());
                                PredicateTransfer::Refined(AppliedFlowRefinement {
                                    binding,
                                    prior: prior.clone(),
                                    refined,
                                })
                            } else {
                                PredicateTransfer::Unchanged
                            }
                        } else {
                            PredicateTransfer::Contradiction { binding, prior: prior.clone() }
                        }
                    } else if crate::checker::type_test::prove_disjoint(store, hierarchy, prior_ty, target) {
                        // Contradiction requires a disjointness proof; a failed
                        // subtype proof alone never makes a branch unreachable.
                        PredicateTransfer::Contradiction { binding, prior: prior.clone() }
                    } else if authority != PredicateAuthority::AuthoritativeObservation {
                        PredicateTransfer::Unchanged
                    } else {
                        let refined = TypeKnowledge::established(target, EvidenceOrigin::Flow);
                        state.assign(binding, refined.clone());
                        PredicateTransfer::Refined(AppliedFlowRefinement {
                            binding,
                            prior: prior.clone(),
                            refined,
                        })
                    }
                }
            } else {
                // Assumed prior
                if authority == PredicateAuthority::AuthoritativeObservation {
                    let is_sup = match check_subtype_for_transfer(store, hierarchy, target, prior_ty, budget, cancel) {
                        Ok(v) => v,
                        Err(terminal) => return terminal,
                    };
                    if is_sup {
                        let refined = TypeKnowledge::established(target, EvidenceOrigin::Flow);
                        state.assign(binding, refined.clone());
                        PredicateTransfer::Refined(AppliedFlowRefinement {
                            binding,
                            prior: prior.clone(),
                            refined,
                        })
                    } else {
                        let is_sub = match check_subtype_for_transfer(store, hierarchy, prior_ty, target, budget, cancel) {
                            Ok(v) => v,
                            Err(terminal) => return terminal,
                        };
                        if is_sub {
                            // Narrower union/type retained because of assumption -> remains Assumed
                            PredicateTransfer::Unchanged
                        } else if let crate::types::store::TypeData::Union(members) = store.get(prior_ty).clone() {
                            let mut matched = Vec::new();
                            for member in members.iter().copied() {
                                let member_sub = match check_subtype_for_transfer(store, hierarchy, member, target, budget, cancel) {
                                    Ok(v) => v,
                                    Err(terminal) => return terminal,
                                };
                                if member_sub {
                                    matched.push(member);
                                }
                            }
                            if matched.len() == 1 && matched[0] == target {
                                let refined = TypeKnowledge::established(target, EvidenceOrigin::Flow);
                                state.assign(binding, refined.clone());
                                PredicateTransfer::Refined(AppliedFlowRefinement {
                                    binding,
                                    prior: prior.clone(),
                                    refined,
                                })
                            } else if !matched.is_empty() {
                                let refined_ty = store.union(&matched);
                                let refined = prior.derive_known_type(refined_ty, EvidenceOrigin::Flow);
                                if refined != *prior {
                                    state.assign(binding, refined.clone());
                                    PredicateTransfer::Refined(AppliedFlowRefinement {
                                        binding,
                                        prior: prior.clone(),
                                        refined,
                                    })
                                } else {
                                    PredicateTransfer::Unchanged
                                }
                            } else {
                                let refined = TypeKnowledge::established(target, EvidenceOrigin::Flow);
                                state.assign(binding, refined.clone());
                                PredicateTransfer::Refined(AppliedFlowRefinement {
                                    binding,
                                    prior: prior.clone(),
                                    refined,
                                })
                            }
                        } else {
                            let refined = TypeKnowledge::established(target, EvidenceOrigin::Flow);
                            state.assign(binding, refined.clone());
                            PredicateTransfer::Refined(AppliedFlowRefinement {
                                binding,
                                prior: prior.clone(),
                                refined,
                            })
                        }
                    }
                } else {
                    let is_sup = match check_subtype_for_transfer(store, hierarchy, target, prior_ty, budget, cancel) {
                        Ok(v) => v,
                        Err(terminal) => return terminal,
                    };
                    if is_sup {
                        let refined = prior.derive_known_type(target, EvidenceOrigin::Flow);
                        if refined != *prior {
                            state.assign(binding, refined.clone());
                            PredicateTransfer::Refined(AppliedFlowRefinement {
                                binding,
                                prior: prior.clone(),
                                refined,
                            })
                        } else {
                            PredicateTransfer::Unchanged
                        }
                    } else {
                        PredicateTransfer::Unchanged
                    }
                }
            }
        }
    }
}

fn negative_type_refinement(
    state: &mut FlowState,
    binding: BindingId,
    prior: &TypeKnowledge,
    target: TypeId,
    store: &mut TypeStore,
    hierarchy: &dyn TypeHierarchy,
    budget: &mut QueryBudget,
    cancel: &CancellationToken,
) -> PredicateTransfer {
    let TypeKnowledge::Known(evidence) = prior else {
        return PredicateTransfer::Unchanged;
    };
    let prior_ty = evidence.ty();
    let prior_status = evidence.status();

    if let crate::types::store::TypeData::Union(members) = store.get(prior_ty).clone() {
        let mut remaining = Vec::new();
        for member in members.iter().copied() {
            let member_sub = match check_subtype_for_transfer(store, hierarchy, member, target, budget, cancel) {
                Ok(v) => v,
                Err(terminal) => return terminal,
            };
            if !member_sub {
                remaining.push(member);
            }
        }
        if remaining.is_empty() {
            if prior_status == EvidenceStatus::Established {
                PredicateTransfer::Contradiction { binding, prior: prior.clone() }
            } else {
                let refined = TypeKnowledge::Unknown(UnknownReason::InferenceConflict);
                state.assign(binding, refined.clone());
                PredicateTransfer::Refined(AppliedFlowRefinement {
                    binding,
                    prior: prior.clone(),
                    refined,
                })
            }
        } else if remaining.len() < members.len() {
            let refined_ty = store.union(&remaining);
            let refined = prior.derive_known_type(refined_ty, EvidenceOrigin::Flow);
            state.assign(binding, refined.clone());
            PredicateTransfer::Refined(AppliedFlowRefinement {
                binding,
                prior: prior.clone(),
                refined,
            })
        } else {
            PredicateTransfer::Unchanged
        }
    } else {
        let is_sub = match check_subtype_for_transfer(store, hierarchy, prior_ty, target, budget, cancel) {
            Ok(v) => v,
            Err(terminal) => return terminal,
        };
        if is_sub {
            if prior_status == EvidenceStatus::Established {
                PredicateTransfer::Contradiction { binding, prior: prior.clone() }
            } else {
                let refined = TypeKnowledge::Unknown(UnknownReason::InferenceConflict);
                state.assign(binding, refined.clone());
                PredicateTransfer::Refined(AppliedFlowRefinement {
                    binding,
                    prior: prior.clone(),
                    refined,
                })
            }
        } else {
            PredicateTransfer::Unchanged
        }
    }
}

fn positive_nil_refinement(
    state: &mut FlowState,
    binding: BindingId,
    prior: &TypeKnowledge,
    store: &mut TypeStore,
    hierarchy: &dyn TypeHierarchy,
    budget: &mut QueryBudget,
    cancel: &CancellationToken,
) -> PredicateTransfer {
    let unit_ty = store.unit();
    positive_type_refinement(
        state,
        binding,
        prior,
        unit_ty,
        PredicateAuthority::AuthoritativeObservation,
        store,
        hierarchy,
        budget,
        cancel,
    )
}

fn negative_nil_refinement(
    state: &mut FlowState,
    binding: BindingId,
    prior: &TypeKnowledge,
    store: &mut TypeStore,
    hierarchy: &dyn TypeHierarchy,
    budget: &mut QueryBudget,
    cancel: &CancellationToken,
) -> PredicateTransfer {
    let unit_ty = store.unit();
    negative_type_refinement(state, binding, prior, unit_ty, store, hierarchy, budget, cancel)
}

fn positive_equal_refinement(
    state: &mut FlowState,
    binding: BindingId,
    prior: &TypeKnowledge,
    target: TypeId,
    store: &mut TypeStore,
    hierarchy: &dyn TypeHierarchy,
    budget: &mut QueryBudget,
    cancel: &CancellationToken,
) -> PredicateTransfer {
    positive_type_refinement(
        state,
        binding,
        prior,
        target,
        PredicateAuthority::DerivedFilter,
        store,
        hierarchy,
        budget,
        cancel,
    )
}

fn negative_equal_refinement(
    state: &mut FlowState,
    binding: BindingId,
    prior: &TypeKnowledge,
    target: TypeId,
    store: &mut TypeStore,
    hierarchy: &dyn TypeHierarchy,
    budget: &mut QueryBudget,
    cancel: &CancellationToken,
) -> PredicateTransfer {
    negative_type_refinement(state, binding, prior, target, store, hierarchy, budget, cancel)
}

#[cfg(test)]
mod transfer_control_tests {
    use super::*;
    use crate::checker::flow::predicate::{FlowPredicate, PredicateAuthority, TrustedFlowPredicate};
    use crate::types::relation::MapTypeHierarchy;

    #[test]
    fn apply_predicate_with_control_preserves_cancelled_and_budget_exceeded() {
        let mut store = TypeStore::new();
        let hierarchy = MapTypeHierarchy::default();
        let binding = BindingId(0);
        let nom_a = store.tuple(Box::new([
            crate::types::store::TupleTypeElement { label: None, ty: store.unit() },
            crate::types::store::TupleTypeElement { label: None, ty: store.unit() },
        ]));
        let nom_b = store.unit();
        let mut state = FlowState::new();
        state.declare(
            binding,
            "x",
            telos_common::range::SourceRange::default(),
            None,
            TypeKnowledge::established(nom_a, EvidenceOrigin::Flow),
            true,
        );

        let predicate = TrustedFlowPredicate {
            predicate: FlowPredicate::IsInstance { binding, target: nom_b },
            authority: PredicateAuthority::AuthoritativeObservation,
        };

        let mut ok_budget = QueryBudget::default();
        let cancelled = CancellationToken::new();
        cancelled.cancel();
        assert_eq!(
            apply_predicate_with_control(&mut state, &predicate, &mut store, &hierarchy, &mut ok_budget, &cancelled),
            PredicateTransfer::Cancelled
        );

        let mut zero_budget = QueryBudget {
            max_relation_pairs: 0,
            ..QueryBudget::new(0)
        };
        let active = CancellationToken::new();
        let res = apply_predicate_with_control(&mut state, &predicate, &mut store, &hierarchy, &mut zero_budget, &active);
        assert!(matches!(res, PredicateTransfer::BudgetExceeded(_)), "got {res:?}");
    }
}
