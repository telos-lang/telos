//! Checked source-only relocation of retained callable products.
//!
//! This deliberately supports a closed subset of source-local analyses. A
//! product containing unhandled nested provenance is not partially updated:
//! the provider falls back to the ordinary checker. No type or proof is
//! recomputed here.

use super::analysis::{CallableAnalysis, CallableBindingOrigin, ExpressionAnalysis, FlowStateSummary};
use super::analysis_map::AnalysisMap;
use crate::explain::{EvidenceRef, ExplanationArena, ExplanationStep};
use crate::identity::ModuleId;
use crate::types::evidence::TypeKnowledge;
use std::sync::Arc;
use telos_common::range::SourceRange;

#[derive(Clone, Copy)]
struct Relocation {
    old: SourceRange,
    new: SourceRange,
}

impl Relocation {
    fn new(old: SourceRange, new: SourceRange) -> Option<Self> {
        let len = old.end.checked_sub(old.start)?;
        if len == 0 || new.end.checked_sub(new.start)? != len {
            return None;
        }
        Some(Self { old, new })
    }

    fn range(self, range: SourceRange) -> Option<SourceRange> {
        if range.start < self.old.start || range.end > self.old.end || range.start > range.end {
            return None;
        }
        Some(SourceRange {
            start: self.new.start.checked_add(range.start - self.old.start)?,
            end: self.new.start.checked_add(range.end - self.old.start)?,
        })
    }

    fn optional_range(self, range: &mut Option<SourceRange>) -> Option<()> {
        if let Some(range) = range {
            *range = self.range(*range)?;
        }
        Some(())
    }

    fn knowledge(self, value: &mut TypeKnowledge) -> Option<()> {
        value.try_map_source_ranges(|range| self.range(range))
    }

    fn expression(self, expression: &mut ExpressionAnalysis) -> Option<()> {
        // Explicitly audit all fields. Rich dispatch evidence can embed
        // declaration-owned source spans and must not be translated as local.
        let ExpressionAnalysis {
            id: _, range, interpolation_site, bottom_intrinsic: _, bilateral_dispatch,
            knowledge, callable: _, call_specialization, conditional_dispatch: _,
            conditional_capability, alternate_conditional_capability, trait_dispatch,
            trait_dispatch_candidates, contextual_realization, denotation,
            status: _, causal_invalidity: _, explanation: _, call: _,
            binding_read_safety: _, binding_read: _, binding_write: _,
            call_boundary: _, caller_surface: _,
        } = expression;
        if interpolation_site.is_some()
            || bilateral_dispatch.is_some()
            || call_specialization.as_ref().is_some_and(|specialization| !specialization.conformances.is_empty())
            || conditional_capability.is_some() || alternate_conditional_capability.is_some()
            || trait_dispatch.as_ref().is_some_and(|site| !matches!(site, crate::trait_dispatch::TraitDispatchSite::AbstractRequirement { .. }))
            || trait_dispatch_candidates.is_some()
            || contextual_realization.is_some() || !source_independent_denotation(denotation.as_ref())
        {
            return None;
        }
        *range = self.range(*range)?;
        self.knowledge(knowledge)
    }

    fn flow(self, flow: &mut FlowStateSummary) -> Option<()> {
        // Field facts originate outside the callable, even when the field
        // happens to be declared in the same module.
        if !flow.fields.is_empty() || flow.bindings.is_frozen() {
            return None;
        }
        let mut bindings = AnalysisMap::new();
        for (id, binding) in &flow.bindings {
            let mut binding = binding.clone();
            self.knowledge(&mut binding.knowledge)?;
            if let Some(contract) = &mut binding.contract {
                self.optional_range(&mut contract.source)?;
            }
            bindings.insert_source(*id, binding).ok()?;
        }
        flow.bindings = bindings;
        Some(())
    }

    fn explanation(self, step: &mut ExplanationStep, module: &ModuleId) -> Option<()> {
        use ExplanationStep::*;
        match step {
            Literal { .. } | Subtyping { .. } | InternalBlocked { .. } => {}
            ExpressionResult { knowledge, .. } | BindingRead { knowledge, .. } => self.knowledge(knowledge)?,
            Declared { range, .. } => *range = self.range(*range)?,
            BindingContract { actual, .. } | TypeRelation { actual, .. } | ReturnCheck { actual, .. } => self.knowledge(actual)?,
            TypeRequirement { source, .. } => {
                if let Some(source) = source {
                    if &source.module != module {
                        return None;
                    }
                    source.range = self.range(source.range)?;
                }
            }
            FlowRefinement { prior, refined, .. } => {
                self.knowledge(prior)?;
                self.knowledge(refined)?;
            }
            BranchJoin { branches, joined, .. } => {
                for branch in branches.iter_mut() {
                    self.knowledge(branch)?;
                }
                self.knowledge(joined)?;
            }
            LoopJoin { inputs, joined } => {
                for input in inputs.iter_mut() {
                    self.knowledge(input)?;
                }
                self.knowledge(joined)?;
            }
            CallableReturnSummary { returns, result, .. } => {
                for value in returns.iter_mut() {
                    self.knowledge(value)?;
                }
                self.knowledge(result)?;
            }
            ProductComponent { result, .. } => self.knowledge(result)?,
            UnknownBoundary { source, .. } | DynamicBoundary { source, .. } => self.optional_range(source)?,
            CollectionSynthesis { .. } => {}
            // These steps contain canonical identities and body-local
            // expression/explanation ordinals, not declaration spans.
            CallableSelection { .. } | UnionArm { .. } | CallableKind { .. }
            | CallableReturn { .. } | SelfTypeSpecialization { .. }
            | CallShape { .. } | MethodCall { .. }
            | UnresolvedCall { .. } | GenericConstraint { .. } | GenericSolution { .. }
            | GenericConflict { .. } => {}
            ArgumentCheck { actual, .. } => self.knowledge(actual)?,
            IterationElement { iterable, element, .. } => {
                self.knowledge(iterable)?;
                self.knowledge(element)?;
            }
        }
        Some(())
    }
}

fn source_independent_denotation(denotation: Option<&crate::types::denotation::SemanticDenotation>) -> bool {
    use crate::types::denotation::SemanticDenotation::*;
    matches!(denotation, None | Some(TypeForm(_) | Kind(_) | StaticDomain(_) | StaticTerm(_) | ModuleDescriptor(_)))
}

/// Rebuild a source-local analysis after the caller has established identical
/// member bytes, matching formal inputs and current dependency observations.
/// The old product is never mutated, including its nested Arc-backed indexes.
pub(crate) fn relocate_callable_analysis(
    analysis: &CallableAnalysis,
    current_range: SourceRange,
) -> Option<CallableAnalysis> {
    let relocation = Relocation::new(analysis.body_range, current_range)?;
    let mut refreshed = analysis.clone();
    let CallableAnalysis {
        callable, body_range, body_source_owner, expressions, bindings, binding_origins,
        for_iteration_lanes, positional_expansions, known_invalid_positional_expansions,
        sequence_literals, type_tests, existential_coercions, unreachable_statements,
        proof_predicates, associated_resolutions, callable_reference_resolutions,
        family_applications, match_resolutions, pattern_site_resolutions, local_proof_graph,
        flow_graph, entry_flow, exits, return_validation: _, diagnostics, internal_incidents,
        explanations, return_explanation: _, dependencies: _, semantic_dependencies: _,
        constructor_super_initializer, dependency_fingerprint: _, status, observed_import_phases,
    } = &mut refreshed;
    if body_source_owner.is_some() || !status.is_complete()
        || !diagnostics.is_empty() || !internal_incidents.is_empty()
        || !for_iteration_lanes.is_empty() || !positional_expansions.is_empty()
        || !known_invalid_positional_expansions.is_empty() || !sequence_literals.is_empty()
        || !type_tests.is_empty() || !existential_coercions.is_empty()
        || !proof_predicates.is_empty() || !associated_resolutions.is_empty()
        || !callable_reference_resolutions.is_empty() || !family_applications.is_empty()
        || !match_resolutions.is_empty() || !pattern_site_resolutions.is_empty()
        || !local_proof_graph.rigids().is_empty()
        || constructor_super_initializer.is_some()
        || !observed_import_phases.is_empty()
        || expressions.is_frozen() || bindings.is_frozen() || binding_origins.is_frozen()
        || explanations.is_frozen()
        || binding_origins.values().any(|origin| !matches!(origin, CallableBindingOrigin::BodyLocal))
    {
        return None;
    }

    let mut current_expressions = AnalysisMap::new();
    for (id, expression) in expressions.iter() {
        let mut expression = expression.clone();
        relocation.expression(&mut expression)?;
        current_expressions.insert_source(*id, expression).ok()?;
    }
    *expressions = current_expressions;

    let mut current_bindings = AnalysisMap::new();
    for (id, binding) in bindings.iter() {
        let mut binding = binding.clone();
        if !source_independent_denotation(binding.denotation.as_ref()) {
            return None;
        }
        binding.range = relocation.range(binding.range)?;
        relocation.knowledge(&mut binding.current)?;
        if let Some(contract) = &mut binding.contract {
            relocation.optional_range(&mut contract.source)?;
        }
        current_bindings.insert_source(*id, binding).ok()?;
    }
    *bindings = current_bindings;

    let mut graph = flow_graph.as_ref().clone();
    let node_ids: Vec<_> = graph.node_ids().copied().collect();
    for id in node_ids {
        let node = graph.try_node_mut(&id).ok()??;
        // CFG entry/exit use a documented synthetic zero range.
        use super::flow::graph::FlowNodeKind;
        if node.range == SourceRange::default() && matches!(node.kind, FlowNodeKind::Entry | FlowNodeKind::Exit) {
            continue;
        }
        node.range = relocation.range(node.range)?;
    }
    *flow_graph = Arc::new(graph);

    relocation.flow(entry_flow)?;
    for fact in &mut exits.normal_returns {
        relocation.knowledge(&mut fact.knowledge)?;
        relocation.flow(&mut fact.flow)?;
    }
    for flow in &mut exits.throws {
        relocation.flow(flow)?;
    }

    *unreachable_statements = Arc::new(
        unreachable_statements.iter().map(|range| relocation.range(*range)).collect::<Option<_>>()?,
    );

    let mut arena = ExplanationArena::new();
    for (id, node) in explanations.iter() {
        let mut step = node.step.clone();
        relocation.explanation(&mut step, callable.module())?;
        let mut evidence = node.evidence.clone();
        for reference in &mut evidence {
            match reference {
                EvidenceRef::SourceSpan(range) => *range = relocation.range(*range)?,
                EvidenceRef::TypeId(_) | EvidenceRef::BindingVersion { .. } | EvidenceRef::Suppressed { .. } | EvidenceRef::CallResolution(_) => {}
            }
        }
        let allocated = arena.alloc_full(step, node.rule.clone(), node.status, node.origin, evidence, node.parents.clone()).ok()?;
        if allocated != *id {
            return None;
        }
    }
    *explanations = Arc::new(arena);
    *body_range = current_range;
    Some(refreshed)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn uniform_relocation_checks_both_directions_and_containment() {
        let old = SourceRange { start: 20, end: 40 };
        let local = SourceRange { start: 24, end: 29 };
        let earlier = Relocation::new(old, SourceRange { start: 4, end: 24 }).unwrap();
        assert_eq!(earlier.range(local), Some(SourceRange { start: 8, end: 13 }));
        let later = Relocation::new(old, SourceRange { start: 30, end: 50 }).unwrap();
        assert_eq!(later.range(local), Some(SourceRange { start: 34, end: 39 }));
        assert!(earlier.range(SourceRange { start: 19, end: 24 }).is_none());
        assert!(earlier.range(SourceRange { start: 39, end: 41 }).is_none());
        assert!(Relocation::new(old, SourceRange { start: 1, end: 3 }).is_none());
    }
}
