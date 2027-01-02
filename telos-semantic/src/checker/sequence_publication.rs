//! Query-local lifetime of executable sequence construction capabilities.
//!
//! Solver progress is not acceptance. A locally ready owner must also wait for
//! its actual ancestors; rejection removes only products using that evidence.

use super::analysis::{
    ExpressionAnalysisIndex, SequenceLiteralResolution, SequenceLiteralResolutionIndex, TupleConstructionResolution, TupleConstructionResolutionIndex,
};
use super::inference::{InferenceContextId, InferenceFrameId};
use crate::identity::ExpressionId;
use std::collections::{BTreeMap, BTreeSet};

#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub(crate) struct PublicationOwner(pub InferenceContextId, pub InferenceFrameId);

pub(crate) type PublicationDependencies = BTreeSet<PublicationOwner>;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum State {
    Open,
    LocallyReady,
    Accepted,
    Rejected,
}

#[derive(Clone, Debug)]
struct Owner {
    state: State,
    parents: PublicationDependencies,
}

#[derive(Clone, Default)]
pub(crate) struct SequencePublication {
    owners: BTreeMap<PublicationOwner, Owner>,
    pending: BTreeMap<ExpressionId, (SequenceLiteralResolution, PublicationDependencies)>,
    pending_tuples: BTreeMap<ExpressionId, (TupleConstructionResolution, PublicationDependencies)>,
    pending_tuple_lookups: BTreeMap<
        ExpressionId,
        (
            std::sync::Arc<crate::core_surface::tuple_calls::TupleAtSourceObservation>,
            PublicationDependencies,
        ),
    >,
    pub expression_dependencies: BTreeMap<ExpressionId, PublicationDependencies>,
}

impl SequencePublication {
    pub fn depends_on(&self, child: PublicationOwner, ancestor: PublicationOwner) -> bool {
        child == ancestor
            || self
                .owners
                .get(&child)
                .is_some_and(|owner| owner.parents.iter().any(|parent| self.depends_on(*parent, ancestor)))
    }

    pub(super) fn is_root(&self, owner: PublicationOwner) -> bool {
        self.owners.get(&owner).is_some_and(|record| record.parents.is_empty())
    }

    pub fn requires_owner(&self, owner: PublicationOwner) -> bool {
        self.pending
            .values()
            .any(|(_, dependencies)| dependencies.iter().any(|dependency| self.depends_on(*dependency, owner)))
            || self
                .pending_tuples
                .values()
                .any(|(_, dependencies)| dependencies.iter().any(|dependency| self.depends_on(*dependency, owner)))
            || self
                .pending_tuple_lookups
                .values()
                .any(|(_, dependencies)| dependencies.iter().any(|dependency| self.depends_on(*dependency, owner)))
    }
    pub fn register(&mut self, owner: PublicationOwner, parent: Option<PublicationOwner>) {
        self.owners.entry(owner).or_insert_with(|| Owner {
            state: State::Open,
            parents: parent.into_iter().collect(),
        });
    }

    /// Flow probes interpret inherited owners without sharing product mutation.
    pub fn probe(&self) -> Self {
        Self {
            owners: self.owners.clone(),
            ..Self::default()
        }
    }

    pub fn stage(&mut self, resolution: SequenceLiteralResolution, dependencies: PublicationDependencies, committed: &mut SequenceLiteralResolutionIndex) {
        let expression = resolution.source_expression;
        self.pending.insert(expression, (resolution, dependencies));
        self.flush(committed);
    }

    pub fn stage_tuple(
        &mut self,
        resolution: TupleConstructionResolution,
        dependencies: PublicationDependencies,
        committed: &mut TupleConstructionResolutionIndex,
    ) {
        let expression = resolution.source_expression;
        self.pending_tuples.insert(expression, (resolution, dependencies));
        self.flush_tuples(committed);
    }

    pub fn stage_tuple_lookup(
        &mut self,
        observation: std::sync::Arc<crate::core_surface::tuple_calls::TupleAtSourceObservation>,
        dependencies: PublicationDependencies,
        expressions: &mut ExpressionAnalysisIndex,
    ) {
        self.pending_tuple_lookups.insert(observation.call(), (observation, dependencies));
        self.flush_tuple_lookups(expressions);
    }

    // The expression may have been invalidated or superseded after the
    // observation was formed. Acceptance is necessary, not sufficient:
    // recheck the current expression, receiver, and key identities.
    pub fn flush_tuple_lookups(&mut self, expressions: &mut ExpressionAnalysisIndex) {
        let completed = self
            .pending_tuple_lookups
            .iter()
            .filter_map(|(expression, (_, dependencies))| {
                if dependencies.iter().any(|owner| self.rejected(owner)) {
                    Some((*expression, false))
                } else if dependencies.iter().all(|owner| self.accepted(owner)) {
                    Some((*expression, true))
                } else {
                    None
                }
            })
            .collect::<Vec<_>>();
        for (id, accepted) in completed {
            let Some((observation, dependencies)) = self.pending_tuple_lookups.remove(&id) else {
                continue;
            };
            if !accepted {
                continue;
            }
            let ready = |row: &super::analysis::ExpressionAnalysis| row.status.is_ready() && row.causal_invalidity == super::causal::CausalInvalidity::Clean;
            let valid = expressions.get(&id).is_some_and(|row| {
                ready(row)
                    && observation.belongs_to(id, row.callable.as_ref())
                    && (!observation.requires_executable_result() || observation.recipe_types().is_some_and(|(_, result)| row.knowledge.ty() == Some(result)))
            }) && expressions
                .get(&observation.receiver_expression())
                .is_some_and(|row| ready(row) && row.knowledge.ty() == Some(observation.receiver()))
                && expressions.get(&observation.key_expression()).is_some_and(ready);
            if valid && let Some(row) = expressions.get_source_mut(&id).expect("checker expression products are source mutable") {
                row.tuple_at_source_observation = Some(observation);
            } else if observation.requires_executable_result() && expressions.get(&id).is_none_or(ready) {
                // An accepted exact result must never lose its executable
                // obligation silently. Keep it unsettled so body publication
                // fails closed if the evidence cannot be reauthenticated.
                self.pending_tuple_lookups.insert(id, (observation, dependencies));
            }
        }
    }

    pub fn local_resolution(&self, expression: ExpressionId) -> Option<&SequenceLiteralResolution> {
        self.pending.get(&expression).map(|(resolution, _)| resolution)
    }

    pub fn discard_sequence_literal(&mut self, expression: ExpressionId) {
        self.pending.remove(&expression);
    }

    pub fn discard_expression(&mut self, expression: ExpressionId) {
        self.pending.remove(&expression);
        self.pending_tuples.remove(&expression);
        self.pending_tuple_lookups.remove(&expression);
    }

    pub fn locally_ready(&mut self, owner: PublicationOwner, committed: &mut SequenceLiteralResolutionIndex) {
        if let Some(record) = self.owners.get_mut(&owner)
            && record.state == State::Open
        {
            record.state = State::LocallyReady;
        }
        self.flush(committed);
    }

    pub fn reject(&mut self, owner: PublicationOwner, committed: &mut SequenceLiteralResolutionIndex) {
        if let Some(record) = self.owners.get_mut(&owner)
            && record.state != State::Accepted
        {
            record.state = State::Rejected;
        }
        self.flush(committed);
    }

    pub fn dispose(&mut self, context: InferenceContextId, committed: &mut SequenceLiteralResolutionIndex) {
        for (gate, owner) in &mut self.owners {
            if gate.0 == context && !matches!(owner.state, State::Accepted | State::Rejected) {
                owner.state = State::Rejected;
            }
        }
        self.flush(committed);
    }

    pub fn has_pending(&self) -> bool {
        !self.pending.is_empty() || !self.pending_tuples.is_empty() || !self.pending_tuple_lookups.is_empty()
    }

    fn accepted(&self, owner: &PublicationOwner) -> bool {
        self.owners.get(owner).is_some_and(|record| record.state == State::Accepted)
    }

    pub(super) fn rejected(&self, owner: &PublicationOwner) -> bool {
        self.owners.get(owner).is_none_or(|record| record.state == State::Rejected)
    }

    fn flush(&mut self, committed: &mut SequenceLiteralResolutionIndex) {
        loop {
            let transitions = self
                .owners
                .iter()
                .filter_map(|(gate, owner)| {
                    if matches!(owner.state, State::Accepted | State::Rejected) {
                        return None;
                    }
                    if owner.parents.iter().any(|parent| self.rejected(parent)) {
                        Some((*gate, State::Rejected))
                    } else if owner.state == State::LocallyReady && owner.parents.iter().all(|parent| self.accepted(parent)) {
                        Some((*gate, State::Accepted))
                    } else {
                        None
                    }
                })
                .collect::<Vec<_>>();
            if transitions.is_empty() {
                break;
            }
            for (gate, state) in transitions {
                if let Some(owner) = self.owners.get_mut(&gate) {
                    owner.state = state;
                }
            }
        }
        let completed = self
            .pending
            .iter()
            .filter_map(|(expression, (_, dependencies))| {
                if dependencies.iter().any(|owner| self.rejected(owner)) {
                    Some((*expression, false))
                } else if dependencies.iter().all(|owner| self.accepted(owner)) {
                    Some((*expression, true))
                } else {
                    None
                }
            })
            .collect::<Vec<_>>();
        for (expression, accepted) in completed {
            if let Some((resolution, _)) = self.pending.remove(&expression)
                && accepted
            {
                committed
                    .insert_source(expression, resolution)
                    .expect("checker sequence products are source mutable");
            }
        }
    }

    fn inference_independent_tuple_fallback(resolution: &TupleConstructionResolution) -> Option<TupleConstructionResolution> {
        use super::analysis::{TupleConstructionContribution as C, TupleConstructionLabelEvidence as L};

        if resolution.contributions.iter().any(|contribution| matches!(contribution, C::Expand { .. })) {
            return None;
        }

        let mut fallback = resolution.clone();
        fallback.result_type = None;
        for contribution in fallback.contributions.iter_mut() {
            match contribution {
                C::Positional { value_type, .. } => *value_type = None,
                C::Labeled { label, value_type, .. } => {
                    *value_type = None;
                    if let L::Exact {
                        key_expression: Some(key_expression),
                        ..
                    } = label
                    {
                        *label = L::Runtime {
                            key_expression: *key_expression,
                        };
                    }
                }
                C::Expand { .. } => unreachable!("expansions were rejected above"),
            }
        }
        Some(fallback)
    }

    pub fn flush_tuples(&mut self, committed: &mut TupleConstructionResolutionIndex) {
        let completed = self
            .pending_tuples
            .iter()
            .filter_map(|(expression, (_, dependencies))| {
                if dependencies.iter().any(|owner| self.rejected(owner)) {
                    Some((*expression, false))
                } else if dependencies.iter().all(|owner| self.accepted(owner)) {
                    Some((*expression, true))
                } else {
                    None
                }
            })
            .collect::<Vec<_>>();
        for (expression, accepted) in completed {
            if let Some((resolution, _)) = self.pending_tuples.remove(&expression) {
                let fallback = (!accepted).then(|| Self::inference_independent_tuple_fallback(&resolution)).flatten();
                if accepted {
                    committed
                        .insert_source(expression, resolution)
                        .expect("checker Tuple construction products are source mutable");
                } else if let Some(fallback) = fallback {
                    committed
                        .insert_source(expression, fallback)
                        .expect("checker Tuple runtime fallback products are source mutable");
                }
            }
        }
    }
}

/// Evidence retained from a completed application view, before its local row
/// premises are dropped. This record never owns another inference solver.
#[derive(Clone)]
pub(crate) struct DeferredApplicationRequirements {
    pub owner: PublicationOwner,
    pub expression: ExpressionId,
    pub range: telos_common::range::SourceRange,
    pub terms: std::collections::HashMap<crate::types::id::TypeParameterId, super::inference::InferenceTerm>,
    pub return_term: Option<super::inference::InferenceTerm>,
    pub signature_return: crate::types::evidence::TypeKnowledge,
    pub rows: Option<super::row_inference::QueryRowRequirements>,
    pub mandatory_constraints: std::ops::Range<u32>,
    pub deferred: Option<Box<super::call::DeferredCall>>,
}

pub(super) struct CompletedApplication {
    pub specialization: Option<super::analysis::CallSpecialization>,
    pub result: Option<crate::types::evidence::TypeKnowledge>,
}

impl DeferredApplicationRequirements {
    /// Reuses the owner's existing final solve; only inspects frame completion
    /// and current row/materialization evidence. It does not solve scalar types.
    pub(super) fn validate(&self, ctx: &mut super::context::CheckingContext<'_>) -> Result<Option<CompletedApplication>, super::analysis::AnalysisStatus> {
        use super::analysis::AnalysisStatus;
        use super::inference::{InferenceOutcome, InferenceProofState};
        use crate::types::outcome::BlockReason;
        let blocked = || AnalysisStatus::Blocked(BlockReason::RecursiveFixpoint);
        let session = ctx.inference_session(self.owner.0).ok_or_else(blocked)?;
        let session = session.borrow();
        match session.finish_frame(self.owner.1) {
            InferenceOutcome::Solved(_) => {}
            InferenceOutcome::Cancelled => return Err(AnalysisStatus::Cancelled),
            InferenceOutcome::BudgetExceeded(report) => return Err(AnalysisStatus::BudgetExceeded(report)),
            _ => return Err(blocked()),
        }
        if session
            .residual_obligations()
            .iter()
            .any(|obligation| self.mandatory_constraints.contains(&obligation.constraint_index))
        {
            return Err(blocked());
        }
        let mut result = None;
        let mut instantiation = crate::types::instantiation::GenericInstantiation::default();
        if let Some(rows) = &self.rows {
            let solution = ctx.control.relation(|budget, cancellation| rows.solve(&session, budget, cancellation));
            let solution = match solution {
                crate::types::row_solver::RecordRowSolveResult::Solved(solution) => solution,
                crate::types::row_solver::RecordRowSolveResult::Cancelled => return Err(AnalysisStatus::Cancelled),
                crate::types::row_solver::RecordRowSolveResult::BudgetExceeded(report) => return Err(AnalysisStatus::BudgetExceeded(report)),
                _ => return Err(blocked()),
            };
            instantiation = rows.materialize(&session, &self.terms, &solution, ctx.store).map_err(|_| blocked())?;
            if let Some(term) = &self.return_term {
                let proof = rows.proof(&session, term, &solution);
                if !matches!(proof, InferenceProofState::Established | InferenceProofState::Assumed) {
                    return Err(blocked());
                }
                if let Some(ty) = self.signature_return.ty() {
                    let ty = crate::types::materialize_type(ctx.store, ty, &instantiation, crate::types::RowMaterializationMode::RequireSolvedTail)
                        .map_err(|_| blocked())?;
                    if self.deferred.is_some() {
                        let ty = super::iteration::normalize_projection(ctx, ty).type_id().unwrap_or(ty);
                        result = Some((ty, proof));
                    }
                }
            }
        } else {
            for &parameter in self.terms.keys() {
                let argument = session.projected_static_argument(parameter, &self.terms, ctx.store).ok_or_else(blocked)?;
                instantiation.bind_argument(parameter, argument);
            }
            if let Some(term) = &self.return_term {
                let ty = session.materialize(term, ctx.store).map_err(|_| blocked())?;
                let proof = session.proof_state_for_term(term);
                if !matches!(proof, InferenceProofState::Established | InferenceProofState::Assumed) {
                    return Err(blocked());
                }
                result = Some((ty, proof));
            }
        }
        drop(session);
        let Some(call) = &self.deferred else { return Ok(None) };
        let specialization = call.complete(ctx, self.expression, &instantiation, self.range)?;
        let result = result.map(|(ty, proof)| call.result_knowledge(ctx, ty, proof, self.range));
        Ok(Some(CompletedApplication { specialization, result }))
    }
}

#[cfg(test)]
mod tests {
    use super::super::analysis::{
        SequenceConstructionPlan, SequenceLiteralFamily, TupleConstructionContribution, TupleConstructionLabelEvidence, TupleConstructionResolution,
        TupleExpansionAdmission,
    };
    use super::*;
    use crate::identity::{BodyId, LocalExpressionId};
    use crate::types::id::TypeId;

    fn owner(index: u32) -> PublicationOwner {
        PublicationOwner(InferenceContextId(index), InferenceFrameId(0))
    }

    fn resolution(index: u32) -> SequenceLiteralResolution {
        SequenceLiteralResolution {
            source_expression: ExpressionId::new(BodyId(0), LocalExpressionId(index)),
            source_range: Default::default(),
            family: SequenceLiteralFamily::Array,
            result_type: TypeId(0),
            element_type: TypeId(0),
            extent: None,
            construction: SequenceConstructionPlan::Fixed { element_count: 0 },
            exact_expansions: Default::default(),
        }
    }

    fn tuple_resolution(index: u32) -> TupleConstructionResolution {
        TupleConstructionResolution {
            source_expression: ExpressionId::new(BodyId(0), LocalExpressionId(index)),
            source_range: Default::default(),
            result_type: Some(TypeId(0)),
            contributions: Box::new([]),
        }
    }

    fn expanding_tuple_resolution(index: u32) -> TupleConstructionResolution {
        let expression = ExpressionId::new(BodyId(0), LocalExpressionId(index));
        TupleConstructionResolution {
            source_expression: expression,
            source_range: Default::default(),
            result_type: Some(TypeId(0)),
            contributions: Box::new([TupleConstructionContribution::Expand {
                source_range: Default::default(),
                mode: telos_ast::ast::ExpansionMode::Positional,
                value_expression: ExpressionId::new(BodyId(0), LocalExpressionId(index + 100)),
                source_type: TypeId(1),
                admission: TupleExpansionAdmission::Tuple,
            }]),
        }
    }

    #[test]
    fn conjunction_waits_for_all_owners_and_rejection_preserves_independent_products() {
        let mut publication = SequencePublication::default();
        let mut committed = SequenceLiteralResolutionIndex::new();
        publication.register(owner(1), None);
        publication.register(owner(2), Some(owner(1)));
        publication.stage(resolution(1), [owner(1), owner(2)].into_iter().collect(), &mut committed);
        publication.stage(resolution(2), Default::default(), &mut committed);
        publication.locally_ready(owner(2), &mut committed);
        assert_eq!(committed.len(), 1);
        publication.reject(owner(1), &mut committed);
        assert_eq!(committed.keys().copied().collect::<Vec<_>>(), vec![resolution(2).source_expression]);
        assert!(!publication.has_pending());
    }

    #[test]
    fn tuple_products_preserve_inference_independent_runtime_authority() {
        let mut publication = SequencePublication::default();
        let mut sequences = SequenceLiteralResolutionIndex::new();
        let mut tuples = TupleConstructionResolutionIndex::new();
        publication.register(owner(1), None);

        let key = ExpressionId::new(BodyId(0), LocalExpressionId(10));
        let value = ExpressionId::new(BodyId(0), LocalExpressionId(11));
        let mut staged = tuple_resolution(1);
        staged.contributions = Box::new([
            TupleConstructionContribution::Positional {
                source_range: Default::default(),
                value_expression: value,
                value_type: Some(TypeId(1)),
            },
            TupleConstructionContribution::Labeled {
                source_range: Default::default(),
                label: TupleConstructionLabelEvidence::Exact {
                    symbol: "literal".into(),
                    key_expression: None,
                },
                value_expression: value,
                value_type: Some(TypeId(2)),
            },
            TupleConstructionContribution::Labeled {
                source_range: Default::default(),
                label: TupleConstructionLabelEvidence::Exact {
                    symbol: "computed".into(),
                    key_expression: Some(key),
                },
                value_expression: value,
                value_type: Some(TypeId(3)),
            },
        ]);
        publication.stage_tuple(staged, [owner(1)].into_iter().collect(), &mut tuples);
        publication.stage_tuple(tuple_resolution(2), Default::default(), &mut tuples);
        assert_eq!(tuples.keys().copied().collect::<Vec<_>>(), vec![tuple_resolution(2).source_expression]);
        assert!(publication.has_pending());

        publication.reject(owner(1), &mut sequences);
        publication.flush_tuples(&mut tuples);
        let fallback = tuples
            .get(&tuple_resolution(1).source_expression)
            .expect("rejected inference retains fixed Tuple runtime authority");
        assert_eq!(fallback.result_type, None);
        assert!(matches!(fallback.contributions.as_ref(), [
            TupleConstructionContribution::Positional { value_type: None, .. },
            TupleConstructionContribution::Labeled {
                label: TupleConstructionLabelEvidence::Exact { symbol, key_expression: None }, value_type: None, ..
            },
            TupleConstructionContribution::Labeled {
                label: TupleConstructionLabelEvidence::Runtime { key_expression }, value_type: None, ..
            },
        ] if symbol.as_ref() == "literal" && *key_expression == key));
        assert!(tuples.contains_key(&tuple_resolution(2).source_expression));
        assert!(!publication.has_pending());

        publication.register(owner(3), None);
        publication.stage_tuple(tuple_resolution(3), [owner(3)].into_iter().collect(), &mut tuples);
        publication.locally_ready(owner(3), &mut sequences);
        publication.flush_tuples(&mut tuples);
        assert_eq!(tuples.get(&tuple_resolution(3).source_expression).unwrap().result_type, Some(TypeId(0)));
        assert!(!publication.has_pending());
    }

    #[test]
    fn rejected_inference_never_fabricates_expansion_authority() {
        let mut publication = SequencePublication::default();
        let mut sequences = SequenceLiteralResolutionIndex::new();
        let mut tuples = TupleConstructionResolutionIndex::new();
        publication.register(owner(4), None);
        let expanding = expanding_tuple_resolution(4);
        publication.stage_tuple(expanding.clone(), [owner(4)].into_iter().collect(), &mut tuples);
        publication.reject(owner(4), &mut sequences);
        publication.flush_tuples(&mut tuples);
        assert!(!tuples.contains_key(&expanding.source_expression));
        assert!(!publication.has_pending());
    }

    #[test]
    fn terminal_receipts_cover_late_candidates_and_missing_owners_fail_closed() {
        let mut publication = SequencePublication::default();
        let mut committed = SequenceLiteralResolutionIndex::new();
        publication.register(owner(1), None);
        publication.locally_ready(owner(1), &mut committed);
        publication.dispose(owner(1).0, &mut committed);
        publication.stage(resolution(1), [owner(1)].into_iter().collect(), &mut committed);
        publication.stage(resolution(2), [owner(2)].into_iter().collect(), &mut committed);
        assert_eq!(committed.len(), 1);
        assert!(!publication.has_pending());
    }

    #[test]
    fn probe_rejection_and_context_disposal_cannot_publish_parent_candidates() {
        let mut publication = SequencePublication::default();
        let mut committed = SequenceLiteralResolutionIndex::new();
        publication.register(owner(1), None);
        publication.stage(resolution(1), [owner(1)].into_iter().collect(), &mut committed);
        let mut probe = publication.probe();
        let mut probe_committed = SequenceLiteralResolutionIndex::new();
        probe.reject(owner(1), &mut probe_committed);
        assert!(publication.has_pending());
        publication.locally_ready(owner(1), &mut committed);
        assert_eq!(committed.len(), 1);
        publication.register(owner(2), None);
        publication.stage(resolution(2), [owner(2)].into_iter().collect(), &mut committed);
        publication.dispose(owner(2).0, &mut committed);
        assert_eq!(committed.len(), 1);
        assert!(!publication.has_pending());
    }
}
