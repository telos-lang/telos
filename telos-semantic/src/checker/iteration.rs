//! Canonical semantic authority for `for` lane iteration.
//!
//! This module deliberately keeps iteration proof separate from ordinary
//! expression dispatch.  A lane is executable only after the generic evidence
//! engine has proved the canonical `Iterate`/`Iter` contracts and the
//! associated projections have been normalized by the shared projection
//! normalizer.

use super::call::{CallCheckResult, CallPremise, UnresolvedApplicationReason, analyze_unresolved_application};
use super::context::CheckingContext;
use crate::checker::analysis::{ForIterationLaneResolution, ForIterationRequirementResolution};
use crate::generic_evidence::{GenericConformanceEvidence, GenericConformanceKey, GenericConformanceProof};
use crate::identity::{DeclarationId, DispatchSide, ExpressionId};
use crate::traits::{TraitRef, TraitRequirementId};
use crate::types::evidence::{EvidenceOrigin, EvidenceStatus, TypeKnowledge};
use crate::types::id::TypeId;
use crate::types::parameter::TypeTerm;
use crate::types::projection::{ProjectionNormalizationMode, ProjectionNormalizationResult, normalize_type};
use crate::types::store::TypeData;
use telos_common::range::SourceRange;
use telos_common::selector::Selector;
use telos_modules::identity::{ModuleComponent, ModuleId, ModulePath};

fn canonical_iteration_declaration(module: &[&str], name: &str) -> DeclarationId {
    let components = module
        .iter()
        .map(|component| ModuleComponent::from_identifier(component).expect("canonical Universe module component"))
        .collect::<Vec<_>>();
    DeclarationId::new(ModuleId::universe(ModulePath::from_components(components)), name.into())
}

fn unavailable(
    ctx: &mut CheckingContext<'_>,
    premise: &CallPremise,
    reason: UnresolvedApplicationReason,
) -> (Option<ForIterationLaneResolution>, CallCheckResult) {
    (None, analyze_unresolved_application(ctx, premise, &[], reason))
}

fn proof_reason(proof: &GenericConformanceProof, range: SourceRange) -> UnresolvedApplicationReason {
    match proof {
        GenericConformanceProof::Missing => UnresolvedApplicationReason::DispatchMissing,
        GenericConformanceProof::Ambiguous(_) | GenericConformanceProof::CoherenceConflict(_) => UnresolvedApplicationReason::DispatchAmbiguous(range),
        GenericConformanceProof::Incomplete(impl_id) => {
            UnresolvedApplicationReason::TraitTerminal(crate::trait_dispatch::TraitDispatchTerminal::Incomplete(impl_id.clone()))
        }
        GenericConformanceProof::Unknown(reason) => {
            UnresolvedApplicationReason::TraitTerminal(crate::trait_dispatch::TraitDispatchTerminal::Unknown(reason.clone()))
        }
        GenericConformanceProof::Blocked(reason) => {
            UnresolvedApplicationReason::TraitTerminal(crate::trait_dispatch::TraitDispatchTerminal::Blocked(reason.clone()))
        }
        GenericConformanceProof::Dynamic(obligation) => {
            UnresolvedApplicationReason::TraitTerminal(crate::trait_dispatch::TraitDispatchTerminal::Dynamic(obligation.clone()))
        }
        GenericConformanceProof::Cancelled => UnresolvedApplicationReason::TraitTerminal(crate::trait_dispatch::TraitDispatchTerminal::Cancelled),
        GenericConformanceProof::BudgetExceeded(report) => {
            UnresolvedApplicationReason::TraitTerminal(crate::trait_dispatch::TraitDispatchTerminal::BudgetExceeded(report.clone()))
        }
        GenericConformanceProof::InternalFailure(message) => {
            UnresolvedApplicationReason::TraitTerminal(crate::trait_dispatch::TraitDispatchTerminal::InternalFailure(message.clone()))
        }
        GenericConformanceProof::Proven(_) => UnresolvedApplicationReason::DispatchMissing,
    }
}

pub(crate) fn normalize_projection(ctx: &mut CheckingContext<'_>, ty: TypeId) -> ProjectionNormalizationResult {
    let empty_surfaces = crate::traits::TraitSurfaceTable::new();
    let view = ctx.conformance_semantics;
    let evidence = ctx.effective_generic_evidence().into_owned();
    let mut used_goals = std::collections::BTreeSet::new();
    let mut proof_reads = crate::generic_evidence::ContextualProofReads::default();
    let mut consulted = std::collections::BTreeSet::new();
    let generation = ctx.projection_proof_generation();
    let res = ctx.control.relation(|budget, cancellation| {
        let mut memo = ctx.control.projection_proof_memo.borrow_mut();
        memo.bind_authority(ctx.store, generation);
        let mut normalization = crate::types::ProjectionNormalizationContext::new(
            ProjectionNormalizationMode::Generic {
                evidence: &evidence,
                conformance_index: view.map(|view| view.conformance_index),
                witness_plans: view.map(|view| view.witness_plans),
                trait_surfaces: view.map(|view| view.trait_surfaces).unwrap_or(&empty_surfaces),
                derived_rules: view.map(|view| view.derived_conformance_rules),
                declarations: ctx.declarations,
                hierarchy: ctx.hierarchy.inner(),
            },
            budget,
            cancellation,
        )
        .with_inhabitance_resolver(&ctx.resolver)
        .with_used_proof_goals(&mut used_goals)
        .with_consulted_conformances(&mut consulted)
        .with_checker_proof_memo(&mut memo, &mut proof_reads)
        .with_checker_header_lexical_evidence(&ctx.generic_evidence);
        normalize_type(ctx.store, ty, &mut normalization)
    });
    ctx.record_contextual_dispatch_catalog_reads(&proof_reads);
    ctx.record_consulted_conformances(consulted);
    for key in used_goals {
        ctx.record_proof_dependency(crate::proof_fact::ProofFact::Conforms { key });
    }
    match &res {
        ProjectionNormalizationResult::Cancelled => {
            ctx.record_terminal_status(super::analysis::AnalysisStatus::Cancelled);
        }
        ProjectionNormalizationResult::BudgetExceeded(report) => {
            ctx.record_terminal_status(super::analysis::AnalysisStatus::BudgetExceeded(report.clone()));
        }
        _ => {}
    }
    res
}

fn prove(ctx: &mut CheckingContext<'_>, subject: TypeTerm, trait_ref: &TraitRef) -> GenericConformanceProof {
    let Some(view) = ctx.conformance_semantics else {
        return GenericConformanceProof::InternalFailure("conformance semantics are unavailable for canonical iteration".into());
    };
    let evidence = ctx.effective_generic_evidence().into_owned();
    let key = GenericConformanceKey::new(subject, trait_ref.clone());
    let control = ctx.control.clone();
    let proof = control.relation(|budget, cancellation| {
        let mut proof_context = crate::generic_evidence::ConformanceProofContext::new(
            Some(&evidence),
            Some(view.conformance_index),
            Some(view.witness_plans),
            Some(view.trait_surfaces),
            Some(ctx.declarations),
            Some(ctx.hierarchy.inner()),
            Some(&mut *ctx.store),
        )
        .with_derived_rules(Some(view.derived_conformance_rules))
        .with_budget_and_cancellation(*budget, cancellation.clone());
        let proof = crate::generic_evidence::prove_conformance_with_context(&key, &mut proof_context);
        *budget = proof_context.budget;
        proof
    });
    match &proof {
        GenericConformanceProof::Cancelled => {
            ctx.record_terminal_status(super::analysis::AnalysisStatus::Cancelled);
        }
        GenericConformanceProof::BudgetExceeded(report) => {
            ctx.record_terminal_status(super::analysis::AnalysisStatus::BudgetExceeded(report.clone()));
        }
        _ => {}
    }
    ctx.record_exact_conformance_query_dependency(&key, &proof);
    proof
}

fn evidence_requires_missing_runtime_slot(evidence: &GenericConformanceEvidence, requirement: &crate::traits::TraitRequirementId) -> bool {
    // Only the invoked requirement can consume a header slot. Nested
    // antecedents still need their own direct runtime authority.
    if let GenericConformanceEvidence::Assumed(assumed) = evidence
        && assumed.header_witness_for(requirement).is_some()
    {
        return false;
    }
    let mut pending = vec![evidence];
    while let Some(evidence) = pending.pop() {
        match evidence {
            GenericConformanceEvidence::Assumed(assumed) if !assumed.has_direct_runtime_authority() => {
                return true;
            }
            GenericConformanceEvidence::Derived(derived) => {
                pending.extend(derived.nested.iter().filter_map(|nested| match nested {
                    crate::generic_evidence::NestedGenericEvidence::Conformance(evidence) => Some(evidence),
                    crate::generic_evidence::NestedGenericEvidence::Equivalent | crate::generic_evidence::NestedGenericEvidence::Subtype => None,
                }));
            }
            GenericConformanceEvidence::Exact(_) | GenericConformanceEvidence::Assumed(_) | GenericConformanceEvidence::CompilerDerived(_) => {}
        }
    }
    false
}

fn evidence_status(evidence: &GenericConformanceEvidence) -> EvidenceStatus {
    match evidence {
        GenericConformanceEvidence::Exact(_) | GenericConformanceEvidence::CompilerDerived(_) => EvidenceStatus::Established,
        GenericConformanceEvidence::Assumed(_) | GenericConformanceEvidence::Derived(_) => EvidenceStatus::Assumed,
    }
}

fn record_evidence_dependencies(ctx: &mut CheckingContext<'_>, evidence: &GenericConformanceEvidence) {
    match evidence {
        GenericConformanceEvidence::Exact(exact) => {
            ctx.record_semantic_dependency(crate::checker::analysis::SemanticDependency::ConformanceDispatch(exact.source_head.clone()));
            ctx.record_semantic_dependency(crate::checker::analysis::SemanticDependency::TraitSurface(
                exact.exact_trait_ref.declaration.clone(),
            ));
        }
        GenericConformanceEvidence::Assumed(assumed) => {
            ctx.record_semantic_dependency(crate::checker::analysis::SemanticDependency::TraitSurface(
                assumed.key.trait_ref.declaration.clone(),
            ));
        }
        GenericConformanceEvidence::CompilerDerived(compiler_derived) => {
            ctx.record_semantic_dependency(crate::checker::analysis::SemanticDependency::TraitSurface(
                compiler_derived.key.trait_ref.declaration.clone(),
            ));
        }
        GenericConformanceEvidence::Derived(derived) => {
            match &derived.origin {
                crate::generic_evidence::DerivedConformanceOrigin::ConditionalSource { exact_source } => {
                    ctx.record_semantic_dependency(crate::checker::analysis::SemanticDependency::ConformanceDispatch(
                        exact_source.source_head.clone(),
                    ));
                    ctx.record_semantic_dependency(crate::checker::analysis::SemanticDependency::TraitSurface(
                        exact_source.exact_trait_ref.declaration.clone(),
                    ));
                }
                crate::generic_evidence::DerivedConformanceOrigin::GuardedRule { rule, exact_trait_ref, .. } => {
                    ctx.record_semantic_dependency(crate::checker::analysis::SemanticDependency::ConformanceDispatch(rule.head_id.clone()));
                    ctx.record_semantic_dependency(crate::checker::analysis::SemanticDependency::TraitSurface(exact_trait_ref.declaration.clone()));
                }
            }
            for nested in &derived.nested {
                if let crate::generic_evidence::NestedGenericEvidence::Conformance(nested) = nested {
                    record_evidence_dependencies(ctx, nested);
                }
            }
        }
    }
}

fn requirement_resolution(
    ctx: &mut CheckingContext<'_>,
    conformance: GenericConformanceKey,
    evidence: GenericConformanceEvidence,
    requirement: TraitRequirementId,
    fallback_signature: crate::signature::CallableSemanticSignature,
) -> ForIterationRequirementResolution {
    record_evidence_dependencies(ctx, &evidence);
    if let GenericConformanceEvidence::Assumed(assumed) = &evidence
        && let Some(coordinate) = assumed.header_witness_for(&requirement)
    {
        return ForIterationRequirementResolution::HeaderAssumed {
            coordinate,
            signature: fallback_signature,
        };
    }
    let signature = match &evidence {
        GenericConformanceEvidence::Exact(exact) => exact
            .requirement_views
            .get(&requirement)
            .map(|view| view.signature.clone())
            .unwrap_or(fallback_signature),
        GenericConformanceEvidence::Derived(derived) => derived
            .requirement_views()
            .get(&requirement)
            .map(|view| view.signature.clone())
            .unwrap_or(fallback_signature),
        GenericConformanceEvidence::Assumed(_) | GenericConformanceEvidence::CompilerDerived(_) => fallback_signature,
    };
    ForIterationRequirementResolution::Evidence {
        conformance,
        evidence,
        requirement,
        signature,
    }
}

pub(crate) struct ImplicitIterationResolution {
    pub source_expression: ExpressionId,
    pub source_range: SourceRange,
    pub source_type: TypeId,
    pub item_type: TypeId,
    pub iterator_type: TypeId,
    pub iterator: ForIterationRequirementResolution,
    pub next: ForIterationRequirementResolution,
    pub item_knowledge: TypeKnowledge,
}

/// Why canonical iteration could not resolve a source.
enum IterationFailure {
    /// The canonical traits were consulted and the source type has no
    /// `Iterate` conformance.
    NotIterable,
    /// `Iterate`/`Iter` and `Item` projection succeeded, so the element type
    /// is semantically known, but the implied `Iter` witness lacks a legacy
    /// direct runtime slot.
    MissingRuntimeSlot { item_knowledge: TypeKnowledge },
    /// Any other unresolved outcome, including absent canonical traits.
    Unresolved(UnresolvedApplicationReason),
}

impl From<UnresolvedApplicationReason> for IterationFailure {
    fn from(reason: UnresolvedApplicationReason) -> Self {
        Self::Unresolved(reason)
    }
}

impl IterationFailure {
    fn into_reason(self) -> UnresolvedApplicationReason {
        match self {
            Self::NotIterable | Self::MissingRuntimeSlot { .. } => UnresolvedApplicationReason::DispatchMissing,
            Self::Unresolved(reason) => reason,
        }
    }
}

fn resolve_implicit_iteration(
    ctx: &mut CheckingContext<'_>,
    source_expression: Option<ExpressionId>,
    receiver_ty: TypeId,
    source_range: SourceRange,
) -> Result<ImplicitIterationResolution, IterationFailure> {
    let Some(source_expression) = source_expression else {
        return Err(UnresolvedApplicationReason::DispatchMissing.into());
    };
    let Some(view) = ctx.conformance_semantics else {
        return Err(UnresolvedApplicationReason::DispatchMissing.into());
    };
    let iterable_decl = canonical_iteration_declaration(&["iteration", "iterate"], "Iterate");
    let iterable_surface = view
        .trait_surfaces
        .get(&iterable_decl)
        .ok_or(IterationFailure::from(UnresolvedApplicationReason::DispatchMissing))?;
    let iterator_decl = canonical_iteration_declaration(&["iteration", "iter"], "Iter");
    let iterator_surface = view
        .trait_surfaces
        .get(&iterator_decl)
        .ok_or(IterationFailure::from(UnresolvedApplicationReason::DispatchMissing))?;
    let Some(item_requirement) = iterable_surface.associated_type_by_name("Item").map(|item| item.requirement.clone()) else {
        return Err(UnresolvedApplicationReason::DispatchMissing.into());
    };
    let Some(cursor_requirement) = iterable_surface.associated_type_by_name("Cursor").map(|item| item.requirement.clone()) else {
        return Err(UnresolvedApplicationReason::DispatchMissing.into());
    };
    let iter_sel = Selector::getter("iter").ok();
    let (_iterator_selector, iterator_member) = iter_sel
        .and_then(|sel| iterable_surface.get_by_selector(&sel, DispatchSide::Instance).map(|m| (sel, m)))
        .ok_or(IterationFailure::from(UnresolvedApplicationReason::DispatchMissing))?;
    let Ok(next_selector) = Selector::getter("next") else {
        return Err(UnresolvedApplicationReason::DispatchMissing.into());
    };
    let Some(next_member) = iterator_surface.get_by_selector(&next_selector, DispatchSide::Instance) else {
        return Err(UnresolvedApplicationReason::DispatchMissing.into());
    };

    let iterable_ref = TraitRef::new(iterable_decl.clone(), Vec::<TypeId>::new());
    let iterable_key = GenericConformanceKey::new(TypeTerm::Canonical(receiver_ty), iterable_ref.clone());
    let iterable_proof = prove(ctx, TypeTerm::Canonical(receiver_ty), &iterable_ref);
    let GenericConformanceProof::Proven(iterable_evidence) = iterable_proof.clone() else {
        if matches!(iterable_proof, GenericConformanceProof::Missing) {
            return Err(IterationFailure::NotIterable);
        }
        return Err(proof_reason(&iterable_proof, source_range).into());
    };
    if evidence_requires_missing_runtime_slot(&iterable_evidence, &iterator_member.requirement) {
        return Err(UnresolvedApplicationReason::DispatchMissing.into());
    }

    let item_projection = ctx.store.associated_projection(receiver_ty, iterable_ref.clone(), item_requirement.clone());
    let iterator_projection = ctx.store.associated_projection(receiver_ty, iterable_ref.clone(), cursor_requirement.clone());
    let projection_type_or_failure = |res: ProjectionNormalizationResult| -> Result<TypeId, IterationFailure> {
        match res {
            ProjectionNormalizationResult::Normalized(ty) | ProjectionNormalizationResult::Symbolic(ty) => Ok(ty),
            ProjectionNormalizationResult::Cancelled => {
                Err(UnresolvedApplicationReason::TraitTerminal(crate::trait_dispatch::TraitDispatchTerminal::Cancelled).into())
            }
            ProjectionNormalizationResult::BudgetExceeded(report) => {
                Err(UnresolvedApplicationReason::TraitTerminal(crate::trait_dispatch::TraitDispatchTerminal::BudgetExceeded(report)).into())
            }
            ProjectionNormalizationResult::Blocked(reason) => {
                Err(UnresolvedApplicationReason::TraitTerminal(crate::trait_dispatch::TraitDispatchTerminal::Blocked(reason)).into())
            }
            ProjectionNormalizationResult::InternalFailure(message) => {
                Err(UnresolvedApplicationReason::TraitTerminal(crate::trait_dispatch::TraitDispatchTerminal::InternalFailure(message)).into())
            }
            ProjectionNormalizationResult::Dynamic(obligation) => {
                Err(UnresolvedApplicationReason::TraitTerminal(crate::trait_dispatch::TraitDispatchTerminal::Dynamic(obligation)).into())
            }
            ProjectionNormalizationResult::Unknown(reason) => {
                Err(UnresolvedApplicationReason::TraitTerminal(crate::trait_dispatch::TraitDispatchTerminal::Unknown(reason)).into())
            }
            ProjectionNormalizationResult::Recursive => Err(
                UnresolvedApplicationReason::TraitTerminal(crate::trait_dispatch::TraitDispatchTerminal::Blocked(
                    crate::types::outcome::BlockReason::RecursiveFixpoint,
                ))
                .into(),
            ),
            ProjectionNormalizationResult::Ambiguous(_) | ProjectionNormalizationResult::Incomplete => Err(UnresolvedApplicationReason::DispatchMissing.into()),
        }
    };
    let item_type = projection_type_or_failure(normalize_projection(ctx, item_projection))?;
    let iterator_type = projection_type_or_failure(normalize_projection(ctx, iterator_projection))?;

    let iterator_ref = TraitRef::new(iterator_decl.clone(), Vec::<TypeId>::new());
    let iterator_key = GenericConformanceKey::new(TypeTerm::Canonical(iterator_type), iterator_ref);
    let iterator_proof = prove(ctx, TypeTerm::Canonical(iterator_type), &iterator_key.trait_ref);
    let GenericConformanceProof::Proven(iterator_evidence) = iterator_proof.clone() else {
        return Err(proof_reason(&iterator_proof, source_range).into());
    };
    if evidence_requires_missing_runtime_slot(&iterator_evidence, &next_member.requirement) {
        // The `Iterate` and `Iter` proofs plus `Item` projection all succeeded,
        // so preserve the proven element type for loop-body checking even when
        // the implied `Iter` witness has no legacy direct runtime slot.
        let item_status = evidence_status(&iterable_evidence);
        let item_knowledge = match item_status {
            EvidenceStatus::Established => TypeKnowledge::established(item_type, EvidenceOrigin::ContextualDerivation),
            EvidenceStatus::Assumed => TypeKnowledge::assumed(item_type, EvidenceOrigin::ContextualDerivation),
        };
        return Err(IterationFailure::MissingRuntimeSlot { item_knowledge });
    }

    ctx.record_semantic_dependency(crate::checker::analysis::SemanticDependency::TraitSurface(iterable_decl));
    ctx.record_semantic_dependency(crate::checker::analysis::SemanticDependency::TraitSurface(iterator_decl));
    let item_status = evidence_status(&iterable_evidence);
    let item_knowledge = match item_status {
        EvidenceStatus::Established => TypeKnowledge::established(item_type, EvidenceOrigin::ContextualDerivation),
        EvidenceStatus::Assumed => TypeKnowledge::assumed(item_type, EvidenceOrigin::ContextualDerivation),
    };
    Ok(ImplicitIterationResolution {
        source_expression,
        source_range,
        source_type: receiver_ty,
        item_type,
        iterator_type,
        iterator: requirement_resolution(
            ctx,
            iterable_key,
            iterable_evidence,
            iterator_member.requirement.clone(),
            iterator_member.signature.clone(),
        ),
        next: requirement_resolution(
            ctx,
            iterator_key,
            iterator_evidence,
            next_member.requirement.clone(),
            next_member.signature.clone(),
        ),
        item_knowledge,
    })
}

/// Resolves one `for` source through the canonical Iter/Iterate evidence
/// products and returns both its published lane (when usable) and the normal
/// call result used by the existing flow/diagnostic machinery.
pub(crate) fn resolve_for_iteration_lane(
    ctx: &mut CheckingContext<'_>,
    premise: &CallPremise,
    source_expression: Option<ExpressionId>,
    receiver_ty: TypeId,
    source_range: SourceRange,
) -> (Option<ForIterationLaneResolution>, CallCheckResult) {
    match resolve_implicit_iteration(ctx, source_expression, receiver_ty, source_range) {
        Ok(resolved) => {
            let resolution = ForIterationLaneResolution {
                source_expression: resolved.source_expression,
                source_range: resolved.source_range,
                source_type: resolved.source_type,
                item_type: resolved.item_type,
                iterator_type: resolved.iterator_type,
                iterator: resolved.iterator,
                next: resolved.next,
            };
            let result = CallCheckResult {
                knowledge: resolved.item_knowledge,
                status: super::analysis::AnalysisStatus::Ready,
                causal_invalidity: super::causal::CausalInvalidity::Clean,
                explanation_parents: Vec::new(),
                callable: None,
                local_type: None,
                symbolic_result: None,
                tuple_at_source_observation: None,
            };
            (Some(resolution), result)
        }
        Err(IterationFailure::NotIterable) => {
            let (resolution, mut result) = unavailable(ctx, premise, UnresolvedApplicationReason::DispatchMissing);
            // Without a lane the loop cannot be lowered, so a Known source that
            // has no `Iterate` conformance is rejected here, not at lowering.
            if let Some(cause) = emit_not_iterable(ctx, receiver_ty, source_range) {
                result.status = super::analysis::AnalysisStatus::Invalid(cause);
                result.causal_invalidity = result.causal_invalidity.join(super::causal::CausalInvalidity::One(cause));
            }
            (resolution, result)
        }
        Err(IterationFailure::MissingRuntimeSlot { item_knowledge }) => {
            let (resolution, mut result) = unavailable(ctx, premise, UnresolvedApplicationReason::DispatchMissing);
            result.knowledge = item_knowledge;
            (resolution, result)
        }
        Err(IterationFailure::Unresolved(reason)) => unavailable(ctx, premise, reason),
    }
}

/// Reports a `for` source whose static type has no canonical `Iterate` conformance.
fn emit_not_iterable(ctx: &mut CheckingContext<'_>, receiver_ty: TypeId, source_range: SourceRange) -> Option<crate::identity::DiagnosticCauseId> {
    let rendered = ctx.store.format_type(receiver_ty);
    let has_dynamic_argument = matches!(
        ctx.store.get(receiver_ty),
        TypeData::Applied { arguments, .. }
            if arguments.iter().any(|argument| matches!(argument, crate::types::store::StaticArgument::DynamicType))
    );
    let mut diagnostic = crate::diagnostic::SemanticDiagnostic::error_in(
        ctx.current_module.clone(),
        crate::diagnostic::DiagnosticCode::NotIterable,
        format!("`{rendered}` is not iterable: it has no `Iterate` conformance"),
        source_range,
    );
    if has_dynamic_argument {
        diagnostic = diagnostic
            .with_note("a `Dynamic` type argument cannot bind a generic conformance parameter, so `Iterate` is not proven")
            .with_help("give the collection a concrete element type, or walk it by index");
    }
    ctx.emit_diagnostic(diagnostic)
}

/// Resolves one positional expansion (`*expr`) source through the canonical
/// Iter/Iterate evidence products and returns its published expansion
/// product when usable.
pub(crate) fn resolve_positional_expansion(
    ctx: &mut CheckingContext<'_>,
    source_expression: Option<ExpressionId>,
    receiver_ty: TypeId,
    source_range: SourceRange,
) -> (
    Option<crate::checker::analysis::PositionalExpansionIterationResolution>,
    Option<UnresolvedApplicationReason>,
) {
    match resolve_implicit_iteration(ctx, source_expression, receiver_ty, source_range) {
        Ok(resolved) => {
            let resolution = crate::checker::analysis::PositionalExpansionIterationResolution {
                source_expression: resolved.source_expression,
                source_range: resolved.source_range,
                source_type: resolved.source_type,
                item_type: resolved.item_type,
                iterator_type: resolved.iterator_type,
                iterator: resolved.iterator,
                next: resolved.next,
            };
            (Some(resolution), None)
        }
        Err(failure) => (None, Some(failure.into_reason())),
    }
}

/// Publishes a known non-product positional source when canonical iteration
/// evidence was unavailable. Unknown and Dynamic operands never enter this
/// helper, and Tuple/Unit remain owned by the product fast lane.
pub(crate) fn record_known_invalid_positional_expansion(
    ctx: &mut CheckingContext<'_>,
    source_expression: Option<ExpressionId>,
    source_type: TypeId,
    source_range: SourceRange,
) {
    let Some(source_expression) = source_expression else { return };
    if matches!(ctx.store.get(source_type), TypeData::Unit | TypeData::Tuple(_) | TypeData::Pack(_)) {
        return;
    }
    ctx.known_invalid_positional_expansions
        .insert_source(
            source_expression,
            crate::checker::analysis::KnownInvalidPositionalExpansion {
                source_expression,
                source_range,
                source_type,
            },
        )
        .expect("checking context invalid positional expansions are source mutable");
}
