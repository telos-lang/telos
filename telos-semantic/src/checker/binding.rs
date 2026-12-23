//! Pure binding-contract reconciliation.
//!
//! A persistent constraint and current value evidence remain independent;
//! even a proven relation does not promote an assumed value to established.
//!
//! Architecture: `docs/spec/arch/semantic/foundations/type-knowledge-and-evidence.md`.

use crate::identity::{BindingId, CallableParameterId};
use crate::types::denotation::SemanticDenotation;
use crate::types::evidence::{ContractAssumptionEligibility, EvidenceOrigin, EvidenceStatus, TypeKnowledge, UnknownReason};
use crate::types::id::TypeId;
use crate::types::outcome::{BlockReason, BudgetReport, CancellationToken, DynamicBoundaryObligation, QueryBudget, RelationFailure, RelationOutcome};
use crate::types::relation::{Assignability, RefutationReason, TypeHierarchy, check_knowledge_against_type_bounded, relation_to_assignability};
use crate::types::store::TypeStore;
use telos_common::range::SourceRange;

/// Explicit declaration input. Current value knowledge never replaces its
/// persistent contract; both are retained in the resulting binding state.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct BindingSeed {
    pub name: String,
    pub parameter: Option<CallableParameterId>,
    pub range: SourceRange,
    pub contract: Option<BindingContract>,
    pub current: TypeKnowledge,
    pub denotation: Option<SemanticDenotation>,
    pub causal_invalidity: crate::checker::causal::CausalInvalidity,
    pub mutable: bool,
    pub initialization: crate::checker::flow::InitializationState,
}

/// Result of inserting a declaration into its current lexical scope.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum BindingDeclarationResult {
    Inserted(BindingId),
    Redeclared(BindingId),
}

/// Result of attempting a write against an existing binding.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum BindingWriteResult {
    Applied,
    Immutable,
    Missing,
}

/// Source of a persistent binding contract.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum BindingContractOrigin {
    SourceAnnotation,
    InferredInitializer,
    CallableParameter,
    ContextualBlockParameter,
    PatternBinding,
    StaticParameter,
}

/// Persistent type constraint independent of current flow knowledge.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct BindingContract {
    pub ty: TypeId,
    pub origin: BindingContractOrigin,
    pub source: Option<SourceRange>,
}

/// Basis for an assumption that remains usable but unestablished.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum AssumptionBasis {
    MissingValueEvidence(UnknownReason),
    CallableParameterContract,
    ContextualParameterContract,
    DerivedEvidence(EvidenceOrigin),
}

/// Relation between current value knowledge and a persistent binding contract.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum BindingConsistency {
    Unconstrained,
    Validated,
    Assumed {
        basis: AssumptionBasis,
    },
    Refuted {
        actual: TypeId,
        expected: TypeId,
        reason: RefutationReason,
    },
    DynamicBoundary {
        obligation: DynamicBoundaryObligation,
    },
    Blocked(BlockReason),
    Cancelled,
    BudgetExceeded(BudgetReport),
    InternalFailure(Box<str>),
}

impl BindingConsistency {
    pub(crate) fn clone_with_allocation_budget(
        &self,
        allocations: &mut telos_type_meta::allocation::AllocationBudget,
    ) -> Result<Self, telos_type_meta::allocation::AllocationError> {
        Ok(match self {
            Self::Unconstrained => Self::Unconstrained,
            Self::Validated => Self::Validated,
            Self::Assumed { basis } => Self::Assumed {
                basis: match basis {
                    AssumptionBasis::MissingValueEvidence(reason) => AssumptionBasis::MissingValueEvidence(reason.clone_with_allocation_budget(allocations)?),
                    AssumptionBasis::CallableParameterContract => AssumptionBasis::CallableParameterContract,
                    AssumptionBasis::ContextualParameterContract => AssumptionBasis::ContextualParameterContract,
                    AssumptionBasis::DerivedEvidence(origin) => AssumptionBasis::DerivedEvidence(*origin),
                },
            },
            Self::Refuted { actual, expected, reason } => Self::Refuted {
                actual: *actual,
                expected: *expected,
                reason: reason.clone(),
            },
            Self::DynamicBoundary { obligation } => Self::DynamicBoundary {
                obligation: DynamicBoundaryObligation {
                    reason: allocations.string(&obligation.reason)?,
                },
            },
            Self::Blocked(reason) => Self::Blocked(reason.clone_with_allocation_budget(allocations)?),
            Self::Cancelled => Self::Cancelled,
            Self::BudgetExceeded(report) => Self::BudgetExceeded(report.clone()),
            Self::InternalFailure(message) => Self::InternalFailure(allocations.boxed_str(message)?),
        })
    }
}

/// Result of pure contract reconciliation. No diagnostics or state mutation occur here.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct BindingReconciliation {
    pub current: TypeKnowledge,
    pub consistency: BindingConsistency,
}

fn assumption_basis(actual: &TypeKnowledge) -> AssumptionBasis {
    match actual.origin() {
        Some(EvidenceOrigin::CallableSignature) => AssumptionBasis::CallableParameterContract,
        Some(EvidenceOrigin::ContextualDerivation) => AssumptionBasis::ContextualParameterContract,
        Some(origin) => AssumptionBasis::DerivedEvidence(origin),
        None => AssumptionBasis::DerivedEvidence(EvidenceOrigin::ContextualDerivation),
    }
}

/// Reconciles current formal knowledge against a persistent binding contract.
/// Compatibility wrapper for reconciling a binding contract without caller
/// resource control. Authoritative checker/flow paths must use
/// [`reconcile_binding_contract_with_control`].
pub fn reconcile_binding_contract(
    store: &mut TypeStore,
    hierarchy: &dyn TypeHierarchy,
    contract: Option<&BindingContract>,
    actual: &TypeKnowledge,
) -> BindingReconciliation {
    let mut budget = QueryBudget::default();
    let cancel = CancellationToken::new();
    reconcile_binding_contract_with_control(store, hierarchy, contract, actual, &mut budget, &cancel)
}

/// Reconciles `actual` against an optional binding `contract` using caller
/// resource control so cancellation and budget exhaustion propagate faithfully.
pub fn reconcile_binding_contract_with_control(
    store: &mut TypeStore,
    hierarchy: &dyn TypeHierarchy,
    contract: Option<&BindingContract>,
    actual: &TypeKnowledge,
    budget: &mut QueryBudget,
    cancel: &CancellationToken,
) -> BindingReconciliation {
    let Some(contract) = contract else {
        return BindingReconciliation {
            current: actual.clone(),
            consistency: BindingConsistency::Unconstrained,
        };
    };

    if let TypeKnowledge::Unknown(reason) = actual {
        if matches!(contract.origin, BindingContractOrigin::SourceAnnotation)
            && reason.contract_assumption_eligibility() == ContractAssumptionEligibility::MaySupplyAssumption
        {
            return BindingReconciliation {
                current: TypeKnowledge::assumed(contract.ty, EvidenceOrigin::DeveloperAnnotation),
                consistency: BindingConsistency::Assumed {
                    basis: AssumptionBasis::MissingValueEvidence(reason.clone()),
                },
            };
        }
        return BindingReconciliation {
            current: actual.clone(),
            consistency: BindingConsistency::Blocked(BlockReason::UnknownType(reason.clone())),
        };
    }

    if matches!(actual, TypeKnowledge::Dynamic(_)) {
        return BindingReconciliation {
            current: actual.clone(),
            consistency: BindingConsistency::DynamicBoundary {
                obligation: DynamicBoundaryObligation {
                    reason: "binding contract crosses dynamic boundary".into(),
                },
            },
        };
    }

    let outcome = check_knowledge_against_type_bounded(store, hierarchy, actual, contract.ty, budget, cancel);
    let relation = relation_to_assignability(outcome, actual.ty(), Some(contract.ty));
    let consistency = match relation {
        Assignability::Assignable => {
            if actual.status() == Some(EvidenceStatus::Established) {
                BindingConsistency::Validated
            } else {
                BindingConsistency::Assumed {
                    basis: assumption_basis(actual),
                }
            }
        }
        Assignability::Refuted { actual, expected, reason } => BindingConsistency::Refuted { actual, expected, reason },
        Assignability::DynamicBoundary(obligation) => BindingConsistency::DynamicBoundary { obligation },
        Assignability::Blocked(reason) => BindingConsistency::Blocked(reason),
        Assignability::Cancelled => BindingConsistency::Cancelled,
        Assignability::BudgetExceeded(report) => BindingConsistency::BudgetExceeded(report),
        Assignability::InternalFailure(message) => BindingConsistency::InternalFailure(message.into_boxed_str()),
        Assignability::Uncertain => BindingConsistency::Blocked(BlockReason::RecursiveFixpoint),
    };

    BindingReconciliation {
        current: actual.clone(),
        consistency,
    }
}

/// Invalidates transient current knowledge at an opaque call while preserving a
/// binding's persistent contract.
///
/// A source annotation or enforced inferred-initializer contract may supply
/// conservative assumed knowledge after the call. Other contract origins
/// and unconstrained bindings retain no post-call value proof.
pub fn invalidate_binding_current_for_opaque_call(contract: Option<&BindingContract>) -> BindingReconciliation {
    let unknown = TypeKnowledge::Unknown(UnknownReason::NoTypeEvidence);
    reconcile_binding_contract_for_opaque_current(contract, &unknown)
}

fn reconcile_binding_contract_for_opaque_current(contract: Option<&BindingContract>, unknown: &TypeKnowledge) -> BindingReconciliation {
    let Some(contract) = contract else {
        return BindingReconciliation {
            current: unknown.clone(),
            consistency: BindingConsistency::Unconstrained,
        };
    };

    if matches!(contract.origin, BindingContractOrigin::SourceAnnotation) {
        return BindingReconciliation {
            current: TypeKnowledge::assumed(contract.ty, EvidenceOrigin::DeveloperAnnotation),
            consistency: BindingConsistency::Assumed {
                basis: AssumptionBasis::MissingValueEvidence(UnknownReason::NoTypeEvidence),
            },
        };
    }

    // An inferred initializer contract is enforced on every write exactly like
    // an annotation, so it bounds the value after an opaque call. Dropping to
    // `Unknown` would leave a closure that returns the local with no result
    // evidence, and the enclosing generic call would lose its specialization.
    if matches!(contract.origin, BindingContractOrigin::InferredInitializer) {
        return BindingReconciliation {
            current: TypeKnowledge::assumed(contract.ty, EvidenceOrigin::Flow),
            consistency: BindingConsistency::Assumed {
                basis: AssumptionBasis::MissingValueEvidence(UnknownReason::NoTypeEvidence),
            },
        };
    }

    BindingReconciliation {
        current: unknown.clone(),
        consistency: BindingConsistency::Blocked(BlockReason::UnknownType(UnknownReason::NoTypeEvidence)),
    }
}

/// Projects a fully structured relation result into binding consistency without
/// relabeling operational terminal outcomes as ordinary blockage.
/// The caller establishes that the supplied relation belongs to these operands.
pub fn reconcile_binding_relation(contract: Option<&BindingContract>, actual: &TypeKnowledge, relation: RelationOutcome) -> BindingReconciliation {
    let Some(contract) = contract else {
        return BindingReconciliation {
            current: actual.clone(),
            consistency: BindingConsistency::Unconstrained,
        };
    };

    if let TypeKnowledge::Unknown(reason) = actual {
        if matches!(contract.origin, BindingContractOrigin::SourceAnnotation)
            && reason.contract_assumption_eligibility() == ContractAssumptionEligibility::MaySupplyAssumption
        {
            return BindingReconciliation {
                current: TypeKnowledge::assumed(contract.ty, EvidenceOrigin::DeveloperAnnotation),
                consistency: BindingConsistency::Assumed {
                    basis: AssumptionBasis::MissingValueEvidence(reason.clone()),
                },
            };
        }
    }

    let consistency = match relation.normalize_refutation() {
        RelationOutcome::Proven { .. } => {
            if actual.status() == Some(EvidenceStatus::Established) {
                BindingConsistency::Validated
            } else {
                BindingConsistency::Assumed {
                    basis: assumption_basis(actual),
                }
            }
        }
        RelationOutcome::Refuted(failure) => {
            let reason = match failure {
                RelationFailure::IncompatibleNominal { .. } => RefutationReason::IncompatibleNominal,
                RelationFailure::UnionMemberMismatch { .. } => RefutationReason::UnionMemberMismatch,
                RelationFailure::TypeMismatch { .. } => RefutationReason::TypeMismatch,
                RelationFailure::CycleDetected { .. } | RelationFailure::DepthExceeded | RelationFailure::Custom(_) => {
                    unreachable!("legacy unresolved refutations normalized above")
                }
            };
            BindingConsistency::Refuted {
                actual: actual.ty().unwrap_or(contract.ty),
                expected: contract.ty,
                reason,
            }
        }
        RelationOutcome::DynamicBoundary(obligation) => BindingConsistency::DynamicBoundary { obligation },
        RelationOutcome::Blocked(reason) => BindingConsistency::Blocked(reason),
        RelationOutcome::Cancelled => BindingConsistency::Cancelled,
        RelationOutcome::BudgetExceeded(report) => BindingConsistency::BudgetExceeded(report),
        RelationOutcome::InternalFailure(message) => BindingConsistency::InternalFailure(message.into_boxed_str()),
    };

    BindingReconciliation {
        current: actual.clone(),
        consistency,
    }
}

#[cfg(test)]
mod binding_control_tests {
    use super::*;
    use crate::identity::{DeclarationId, ModuleId};
    use crate::types::relation::MapTypeHierarchy;

    #[test]
    fn binding_relation_cannot_publish_unresolved_refutation_as_mismatch() {
        let mut store = TypeStore::new();
        let ty = store.unit();
        let contract = BindingContract {
            ty,
            origin: BindingContractOrigin::SourceAnnotation,
            source: None,
        };
        let actual = TypeKnowledge::established(ty, EvidenceOrigin::Flow);
        let result = reconcile_binding_relation(Some(&contract), &actual, RelationOutcome::Refuted(RelationFailure::Custom("unresolved".into())));
        assert_eq!(result.current, actual);
        assert_eq!(result.consistency, BindingConsistency::Blocked(BlockReason::OpaqueNative("unresolved".into())));
    }

    #[test]
    fn reconcile_binding_contract_with_control_preserves_cancelled_and_budget() {
        let mut store = TypeStore::new();
        let hierarchy = MapTypeHierarchy::default();
        let nom_a = store.nominal_type(DeclarationId::new(ModuleId::universe_root(), "A".into()));
        let nom_b = store.nominal_type(DeclarationId::new(ModuleId::universe_root(), "B".into()));
        let contract = BindingContract {
            ty: nom_b,
            origin: BindingContractOrigin::SourceAnnotation,
            source: None,
        };
        let actual = TypeKnowledge::established(nom_a, EvidenceOrigin::Flow);

        let mut ok_budget = QueryBudget::default();
        let cancelled = CancellationToken::new();
        cancelled.cancel();
        let res = reconcile_binding_contract_with_control(&mut store, &hierarchy, Some(&contract), &actual, &mut ok_budget, &cancelled);
        assert_eq!(res.consistency, BindingConsistency::Cancelled);

        let mut zero_budget = QueryBudget {
            max_relation_pairs: 0,
            ..QueryBudget::new(0)
        };
        let active = CancellationToken::new();
        let res = reconcile_binding_contract_with_control(&mut store, &hierarchy, Some(&contract), &actual, &mut zero_budget, &active);
        assert!(matches!(res.consistency, BindingConsistency::BudgetExceeded(_)));
    }
}
