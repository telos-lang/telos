//! Checked source-only relocation of retained callable products.
//!
//! This deliberately supports a closed subset of source-local analyses. A
//! product containing unhandled nested provenance is not partially updated:
//! the provider falls back to the ordinary checker. No type or proof is
//! recomputed here.

use super::analysis::{CallableAnalysis, CallableBindingOrigin, ExpressionAnalysis, FlowStateSummary, SequenceConstructionPlan};
use super::analysis_map::AnalysisMap;
use crate::diagnostic::{DiagnosticGuidance, SemanticDiagnostic};
use crate::explain::{EvidenceRef, ExplanationArena, ExplanationStep};
use crate::identity::ModuleId;
use crate::match_semantics::{PatternBindingResolution, PatternResolution, PatternSiteKey};
use crate::types::evidence::TypeKnowledge;
use std::sync::Arc;
use telos_common::range::SourceRange;

/// Exact spelling of each significant token is preserved. Newlines are
/// allowed to differ only when the query also validates the retained AST
/// structural fingerprint. The lexer is used rather than stripping whitespace
/// blindly (which would, for example, equate different string literals).
fn matching_tokens(old: &str, new: &str) -> Option<Vec<(SourceRange, SourceRange)>> {
    use telos_ast::token::Token;
    fn significant(source: &str) -> Option<Vec<(SourceRange, Token)>> {
        let mut tokens = Vec::new();
        for item in telos_ast::Lexer::new(source) {
            let (start, token, end) = item.ok()?;
            if !matches!(&token, Token::Newline | Token::Eof) {
                tokens.push((SourceRange::new(start, end), token));
            }
        }
        Some(tokens)
    }
    fn compatible_gap(old: &str, new: &str) -> bool {
        old == new || (old.bytes().all(|b| b.is_ascii_whitespace()) && new.bytes().all(|b| b.is_ascii_whitespace()))
    }
    let old_tokens = significant(old)?;
    let new_tokens = significant(new)?;
    if old_tokens.len() != new_tokens.len() || old_tokens.is_empty() {
        return None;
    }
    let mut previous_old = 0;
    let mut previous_new = 0;
    let mut pairs = Vec::with_capacity(old_tokens.len());
    for ((old_range, old_token), (new_range, new_token)) in old_tokens.into_iter().zip(new_tokens) {
        if std::mem::discriminant(&old_token) != std::mem::discriminant(&new_token)
            || old.get(old_range.start..old_range.end)? != new.get(new_range.start..new_range.end)?
            || !compatible_gap(old.get(previous_old..old_range.start)?, new.get(previous_new..new_range.start)?)
        {
            return None;
        }
        previous_old = old_range.end;
        previous_new = new_range.end;
        pairs.push((old_range, new_range));
    }
    if !compatible_gap(old.get(previous_old..)?, new.get(previous_new..)?) {
        return None;
    }
    Some(pairs)
}

#[derive(Clone, Copy)]
struct Relocation<'a> {
    old: SourceRange,
    new: SourceRange,
    tokens: Option<&'a [(SourceRange, SourceRange)]>,
}

impl<'a> Relocation<'a> {
    fn new(old: SourceRange, new: SourceRange) -> Option<Self> {
        let len = old.end.checked_sub(old.start)?;
        if len == 0 || new.end.checked_sub(new.start)? != len {
            return None;
        }
        Some(Self { old, new, tokens: None })
    }

    fn range(self, range: SourceRange) -> Option<SourceRange> {
        if range.start < self.old.start || range.end > self.old.end || range.start > range.end {
            return None;
        }
        if let Some(tokens) = self.tokens {
            if range == self.old {
                return Some(self.new);
            }
            let start = self.token_boundary(tokens, range.start, true)?;
            let end = self.token_boundary(tokens, range.end, false)?;
            // A zero-width site at a split token boundary is ambiguous.
            if start > end || (range.start == range.end && start != end) {
                return None;
            }
            return Some(SourceRange::new(start, end));
        }
        Some(SourceRange {
            start: self.new.start.checked_add(range.start - self.old.start)?,
            end: self.new.start.checked_add(range.end - self.old.start)?,
        })
    }

    fn token_boundary(self, tokens: &[(SourceRange, SourceRange)], offset: usize, start: bool) -> Option<usize> {
        let local = offset.checked_sub(self.old.start)?;
        // Start coordinates prefer the next token at an adjacent boundary;
        // end coordinates prefer the preceding token. Never guess an
        // interior point of an edited trivia gap.
        let index = if start {
            tokens.partition_point(|(old, _)| old.end <= local)
        } else {
            tokens.partition_point(|(old, _)| old.end < local)
        };
        if let Some((old, new)) = tokens.get(index) {
            if old.start <= local && local <= old.end {
                return self.new.start.checked_add(new.start.checked_add(local - old.start)?);
            }
        }
        if start && local == 0 {
            return Some(self.new.start);
        }
        if !start && offset == self.old.end {
            return Some(self.new.end);
        }
        // Some synthetic sites use the opposite token boundary. Accept it
        // only where that coordinate is unambiguous.
        if start {
            let (old, new) = tokens.get(index.checked_sub(1)?)?;
            if local == old.end {
                return self.new.start.checked_add(new.end);
            }
        } else if let Some((old, new)) = tokens.get(index) {
            if local == old.start {
                return self.new.start.checked_add(new.start);
            }
        }
        None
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
            id: _,
            range,
            interpolation_site,
            bottom_intrinsic: _,
            bilateral_dispatch,
            knowledge,
            callable: _,
            call_specialization,
            checked_case_call_transfer,
            conditional_dispatch: _,
            conditional_capability,
            alternate_conditional_capability,
            trait_dispatch,
            case_trait_dispatch: _, // Stable expression/arm and declaration identities.
            trait_dispatch_candidates,
            contextual_realization,
            denotation,
            status: _,
            causal_invalidity: _,
            explanation: _,
            call: _,
            binding_read_safety: _,
            binding_read: _,
            binding_write: _,
            call_boundary: _,
            caller_surface: _,
            actual_scalar_arguments: _, // Body-local producer identities, no ranges.
            checked_pack_arguments: _,
            tuple_at_source_observation: _, // Body-local expression IDs; no embedded ranges.
            checked_case_operator: _,       // Operator identity has no embedded source ranges.
        } = expression;
        if interpolation_site.is_some()
            || bilateral_dispatch.is_some()
            || checked_case_call_transfer.is_some()
            || call_specialization
                .as_ref()
                .is_some_and(|specialization| !specialization.conformances.is_empty())
            || conditional_capability.is_some()
            || alternate_conditional_capability.is_some()
            || trait_dispatch
                .as_ref()
                .is_some_and(|site| !matches!(site, crate::trait_dispatch::TraitDispatchSite::AbstractRequirement { .. }))
            || trait_dispatch_candidates.is_some()
            || contextual_realization.is_some()
            || !source_independent_denotation(denotation.as_ref())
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

    fn pattern<R, S, K>(self, pattern: &mut PatternResolution<R, S, K>) -> Option<()> {
        use PatternResolution::*;
        match pattern {
            Wildcard | Literal(_) | Range(_) | Selector(_) | SelectorPattern(_) => {}
            Binding { knowledge, .. } => self.knowledge(knowledge)?,
            TypeTest(pattern) => {
                self.knowledge(&mut pattern.narrowed_subject)?;
                self.pattern(&mut pattern.inner)?;
            }
            Variant(variant) => {
                for candidate in variant.candidates.iter_mut() {
                    for field in candidate.fields.iter_mut() {
                        self.knowledge(&mut field.field_type)?;
                        self.pattern(&mut field.child)?;
                    }
                }
            }
            Or(or) => {
                for alternative in or.alternatives.iter_mut() {
                    self.pattern(&mut alternative.pattern)?;
                }
            }
            Product(product) => {
                for field in product.fields.iter_mut() {
                    self.pattern(&mut field.child)?;
                }
            }
            Tuple(tuple) => {
                for entry in tuple.positional.iter_mut() {
                    self.pattern(&mut entry.child)?;
                }
                if let Some(crate::match_semantics::TupleRestResolution::Capture { remainder_type, pattern }) = &mut tuple.positional_rest {
                    self.knowledge(remainder_type)?;
                    self.pattern(pattern)?;
                }
                for entry in tuple.labeled.iter_mut() {
                    self.pattern(&mut entry.child)?;
                }
                if let Some(crate::match_semantics::TupleRestResolution::Capture { remainder_type, pattern }) = &mut tuple.labeled_rest {
                    self.knowledge(remainder_type)?;
                    self.pattern(pattern)?;
                }
                if let Some(crate::match_semantics::TupleRestResolution::Capture { remainder_type, pattern }) = &mut tuple.complete_rest {
                    self.knowledge(remainder_type)?;
                    self.pattern(pattern)?;
                }
            }
            Sequence(seq) => {
                for entry in seq.prefix.iter_mut() {
                    self.pattern(entry)?;
                }
                if let Some(crate::match_semantics::SequenceRestResolution::Capture { remainder_type, pattern }) = &mut seq.rest {
                    self.knowledge(remainder_type)?;
                    self.pattern(pattern)?;
                }
            }
            Record(rec) => {
                for field in rec.fields.iter_mut() {
                    self.knowledge(&mut field.field_type)?;
                    self.pattern(&mut field.child)?;
                }
                if let Some(crate::match_semantics::RecordRestResolution::Capture { remainder_type, pattern }) = &mut rec.rest {
                    self.knowledge(remainder_type)?;
                    self.pattern(pattern)?;
                }
            }
            Map(map) => {
                for entry in map.entries.iter_mut() {
                    self.pattern(&mut entry.child)?;
                }
            }
        }
        Some(())
    }

    fn pattern_binding<R, K>(self, binding: &mut PatternBindingResolution<R, K>) -> Option<()> {
        binding.source = self.range(binding.source)?;
        self.knowledge(&mut binding.knowledge)
    }

    fn diagnostic(self, diagnostic: &mut SemanticDiagnostic, module: &ModuleId) -> Option<()> {
        // Cross-owner labels and fixes need independent source correspondence.
        // Reject the whole candidate if any attachment cannot be authenticated.
        if &diagnostic.primary.module != module || diagnostic.primary.range != diagnostic.primary_range {
            return None;
        }
        diagnostic.primary_range = self.range(diagnostic.primary_range)?;
        diagnostic.primary.range = diagnostic.primary_range;
        for label in &mut diagnostic.labels {
            if &label.span.module != module || label.span.range != label.range {
                return None;
            }
            label.range = self.range(label.range)?;
            label.span.range = label.range;
        }
        for fix in &mut diagnostic.fixes {
            if let Some((range, _)) = &mut fix.replacement {
                *range = self.range(*range)?;
            }
        }
        for guidance in &mut diagnostic.guidance {
            match guidance {
                DiagnosticGuidance::ChangeAnnotation { range, .. } | DiagnosticGuidance::EstablishTypeEvidence { range, .. } => {
                    *range = self.range(*range)?;
                }
                DiagnosticGuidance::SupplyAssignableValue { .. }
                | DiagnosticGuidance::UseCallableShape { .. }
                | DiagnosticGuidance::ResolveGenericParameter { .. } => {}
            }
        }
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
            CallableSelection { .. }
            | UnionArm { .. }
            | CallableKind { .. }
            | CallableReturn { .. }
            | SelfTypeSpecialization { .. }
            | CallShape { .. }
            | MethodCall { .. }
            | UnresolvedCall { .. }
            | GenericConstraint { .. }
            | GenericSolution { .. }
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
    matches!(
        denotation,
        None | Some(TypeForm(_) | Kind(_) | StaticDomain(_) | StaticTerm(_) | ModuleDescriptor(_) | AssociatedValue(_) | BehavioralFamily(_))
    )
}

fn map_index<K: Ord + Clone, V: Clone>(index: &AnalysisMap<K, V>, mut transform: impl FnMut(K, V) -> Option<(K, V)>) -> Option<AnalysisMap<K, V>> {
    if index.is_frozen() {
        return None;
    }
    let mut updated = AnalysisMap::new();
    for (key, value) in index {
        let (key, value) = transform(key.clone(), value.clone())?;
        if updated.insert_source(key, value).ok()?.is_some() {
            return None;
        }
    }
    Some(updated)
}

/// Rebuild a source-local analysis after the caller has established identical
/// member bytes, matching formal inputs and current dependency observations.
/// The old product is never mutated, including its nested Arc-backed indexes.
pub(crate) fn relocate_callable_analysis(analysis: &CallableAnalysis, current_range: SourceRange) -> Option<CallableAnalysis> {
    let relocation = Relocation::new(analysis.body_range, current_range)?;
    relocate_with_mapping(analysis, relocation)
}

/// The caller authenticates unchanged AST and formal inputs by reconstructing
/// the retained input fingerprint with the old source bytes. This mapping
/// independently authenticates the token sequence and every translated range.
pub(crate) fn relocate_callable_analysis_with_source(
    analysis: &CallableAnalysis,
    current_range: SourceRange,
    previous_source: &str,
    current_source: &str,
) -> Option<CallableAnalysis> {
    if analysis.body_range.end.checked_sub(analysis.body_range.start)? != previous_source.len()
        || current_range.end.checked_sub(current_range.start)? != current_source.len()
    {
        return None;
    }
    if previous_source == current_source {
        return relocate_callable_analysis(analysis, current_range);
    }
    let tokens = matching_tokens(previous_source, current_source)?;
    relocate_with_mapping(
        analysis,
        Relocation {
            old: analysis.body_range,
            new: current_range,
            tokens: Some(&tokens),
        },
    )
}

fn relocate_with_mapping(analysis: &CallableAnalysis, relocation: Relocation<'_>) -> Option<CallableAnalysis> {
    let current_range = relocation.new;
    let mut refreshed = analysis.clone();
    let CallableAnalysis {
        callable,
        body_range,
        body_source_owner,
        expressions,
        bindings,
        checked_case_result_bindings,
        binding_origins,
        for_iteration_lanes,
        positional_expansions,
        known_invalid_positional_expansions,
        sequence_literals,
        tuple_constructions,
        type_tests,
        existential_coercions,
        unreachable_statements,
        proof_predicates,
        static_applications,
        associated_resolutions: _,
        callable_reference_resolutions,
        family_applications: _,
        match_resolutions,
        pattern_site_resolutions,
        match_test_resolutions,
        local_proof_graph: _,
        flow_graph,
        entry_flow,
        exits,
        return_validation: _,
        diagnostics,
        internal_incidents,
        explanations,
        return_explanation: _,
        dependencies: _,
        semantic_dependencies: _,
        constructor_super_initializer,
        dependency_fingerprint: _,
        status,
        observed_import_phases: _,
    } = &mut refreshed;
    if body_source_owner.is_some()
        || !status.is_complete()
        || !static_applications.is_empty()
        || !internal_incidents.is_empty()
        || callable_reference_resolutions.values().any(|resolution| {
            use crate::checker::associated::CallableReferenceResolutionKind;
            match &resolution.kind {
                CallableReferenceResolutionKind::Associated(_) => false,
                CallableReferenceResolutionKind::BoundFamily { members, .. } | CallableReferenceResolutionKind::UnboundFamily { members, .. } => members
                    .iter()
                    .any(|member| member.conditional_capability.is_some() || member.trait_dispatch.is_some()),
            }
        })
        // A result-binding row depends on its producer's checked call
        // transfer. Relocation currently rejects such expression products,
        // so reject the row as well and let the caller recompute the body.
        || !checked_case_result_bindings.is_empty()
        || expressions.is_frozen()
        || bindings.is_frozen()
        || binding_origins.is_frozen()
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

    *for_iteration_lanes = Arc::new(map_index(for_iteration_lanes, |id, mut lane| {
        lane.source_range = relocation.range(lane.source_range)?;
        Some((id, lane))
    })?);
    *positional_expansions = Arc::new(map_index(positional_expansions, |id, mut expansion| {
        expansion.source_range = relocation.range(expansion.source_range)?;
        Some((id, expansion))
    })?);
    *known_invalid_positional_expansions = Arc::new(map_index(known_invalid_positional_expansions, |id, mut expansion| {
        expansion.source_range = relocation.range(expansion.source_range)?;
        Some((id, expansion))
    })?);
    *type_tests = Arc::new(map_index(type_tests, |id, mut test| {
        test.source_range = relocation.range(test.source_range)?;
        Some((id, test))
    })?);
    *existential_coercions = Arc::new(map_index(existential_coercions, |range, mut coercion| {
        if range != coercion.source_range {
            return None;
        }
        coercion.source_range = relocation.range(coercion.source_range)?;
        Some((coercion.source_range, coercion))
    })?);
    *sequence_literals = Arc::new(map_index(sequence_literals, |id, mut literal| {
        literal.source_range = relocation.range(literal.source_range)?;
        if let SequenceConstructionPlan::VectorIdentitySpread { source_range, .. } = &mut literal.construction {
            *source_range = relocation.range(*source_range)?;
        }
        literal.exact_expansions = map_index(&literal.exact_expansions, |range, expansion| Some((relocation.range(range)?, expansion)))?;
        Some((id, literal))
    })?);
    *tuple_constructions = Arc::new(map_index(tuple_constructions, |id, mut construction| {
        construction.source_range = relocation.range(construction.source_range)?;
        for contribution in construction.contributions.iter_mut() {
            match contribution {
                crate::checker::analysis::TupleConstructionContribution::Positional { source_range, .. }
                | crate::checker::analysis::TupleConstructionContribution::Labeled { source_range, .. }
                | crate::checker::analysis::TupleConstructionContribution::Expand { source_range, .. } => {
                    *source_range = relocation.range(*source_range)?;
                }
            }
        }
        Some((id, construction))
    })?);
    let mut predicates = proof_predicates.as_ref().clone();
    for predicate in predicates.values_mut() {
        predicate.range = relocation.range(predicate.range)?;
    }
    *proof_predicates = Arc::new(predicates);

    *match_resolutions = Arc::new(map_index(match_resolutions, |id, mut resolution| {
        relocation.knowledge(&mut resolution.scrutinee)?;
        relocation.knowledge(&mut resolution.result)?;
        for arm in resolution.arms.iter_mut() {
            relocation.pattern(&mut arm.pattern)?;
            relocation.knowledge(&mut arm.branch_result)?;
            for binding in arm.bindings.iter_mut() {
                relocation.pattern_binding(binding)?;
            }
        }
        Some((id, resolution))
    })?);
    *pattern_site_resolutions = Arc::new(map_index(pattern_site_resolutions, |key, mut resolution| {
        if key.range != resolution.range || key.kind != resolution.kind {
            return None;
        }
        resolution.range = relocation.range(resolution.range)?;
        relocation.knowledge(&mut resolution.subject)?;
        relocation.pattern(&mut resolution.pattern)?;
        for binding in resolution.bindings.iter_mut() {
            relocation.pattern_binding(binding)?;
        }
        Some((PatternSiteKey::new(key.kind, resolution.range), resolution))
    })?);
    *match_test_resolutions = Arc::new(map_index(match_test_resolutions, |id, mut resolution| {
        relocation.knowledge(&mut resolution.subject)?;
        relocation.pattern(&mut resolution.pattern)?;
        Some((id, resolution))
    })?);
    if let Some(initializer) = constructor_super_initializer {
        initializer.call_range = relocation.range(initializer.call_range)?;
    }

    let mut current_diagnostics = diagnostics.to_vec();
    for diagnostic in &mut current_diagnostics {
        relocation.diagnostic(diagnostic, callable.module())?;
    }
    *diagnostics = Arc::from(current_diagnostics.into_boxed_slice());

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

    *unreachable_statements = Arc::new(unreachable_statements.iter().map(|range| relocation.range(*range)).collect::<Option<_>>()?);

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
        let allocated = arena
            .alloc_full(step, node.rule.clone(), node.status, node.origin, evidence, node.parents.clone())
            .ok()?;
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
    fn nonuniform_relocation_authenticates_tokens_and_local_ranges() {
        let old = "{ 1 }";
        let new = "{\n    1\n  }";
        let tokens = matching_tokens(old, new).expect("same significant tokens");
        let relocation = Relocation {
            old: SourceRange::new(20, 20 + old.len()),
            new: SourceRange::new(30, 30 + new.len()),
            tokens: Some(&tokens),
        };
        assert_eq!(relocation.range(SourceRange::new(22, 23)), Some(SourceRange::new(36, 37)));
        assert_eq!(relocation.range(relocation.old), Some(relocation.new));
        assert!(relocation.range(SourceRange::new(19, 23)).is_none());
        assert!(matching_tokens("{ 1 }", "{ 2 }").is_none());
        assert!(matching_tokens(r#"{ "a b" }"#, r#"{ "ab" }"#).is_none());
        assert!(matching_tokens("{ a b }", "{ ab }").is_none());
        assert!(matching_tokens("{ 1 /* old */ }", "{ 1 /* new */ }").is_none());

        let tokens = matching_tokens("a+b", "a + b").unwrap();
        let relocation = Relocation {
            old: SourceRange::new(0, 3),
            new: SourceRange::new(0, 5),
            tokens: Some(&tokens),
        };
        assert!(relocation.range(SourceRange::new(1, 1)).is_none());
        assert_eq!(relocation.range(SourceRange::new(1, 2)), Some(SourceRange::new(2, 3)));
    }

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
