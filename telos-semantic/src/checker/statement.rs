//! Statement type checking engine.

use super::analysis::AnalysisStatus;
use super::binding::{BindingContract, BindingContractOrigin, BindingSeed, reconcile_binding_relation};
use super::call::CallPremise;
use super::causal::CausalInvalidity;
use super::context::CheckingContext;
use super::control::StatementControl;
use super::expected::{ExpectationOrigin, ExpectedType};
use super::expression::analyze_expression;
use super::flow::FlowState;
use super::iteration::resolve_for_iteration_lane;
use super::typed_expr::TypedExpression;
use crate::diagnostic::{DiagnosticCode, SemanticDiagnostic};
use crate::types::annotation::TypeLevelBinding;
use crate::types::denotation::{SemanticDenotation, ValueSemanticFact};
use crate::types::evidence::{ContractAssumptionEligibility, DynamicReason, EvidenceOrigin, TypeKnowledge, UnknownReason};
use crate::types::id::TypeId;
use crate::types::outcome::{DynamicBoundaryObligation, RelationOutcome};
use crate::types::rigid::LocalType;
use crate::types::store::TypeData;
use telos_ast::ast::{BindingKind, Expr, ForIndexBinding, LetBinding, Pattern, Statement, TypeAnnotation};
use telos_common::range::SourceRange;

type ForLaneFact<'a> = (
    &'a Pattern,
    ValueSemanticFact,
    CausalInvalidity,
    Option<crate::identity::ExplanationId>,
    Option<&'a ForIndexBinding>,
    Option<Box<[TypeId]>>,
    Option<crate::identity::ExpressionId>,
);

/// Step allowance granted per row when a finite static iteration is unrolled.
///
/// The extent is fixed by the iterated type, so nested loops grant a finite
/// product while the unrolled body no longer drains the shared step pool.
const STATIC_ITERATION_STEPS_PER_ITEM: u64 = 128;

fn static_iteration_type_form_overrides(
    ctx: &mut CheckingContext<'_>,
    lane_facts: &[ForLaneFact<'_>],
    item_index: usize,
) -> std::collections::BTreeMap<String, TypeLevelBinding> {
    let mut overrides = std::collections::BTreeMap::new();
    for (pattern, _, _, _, index_binding, type_forms, _) in lane_facts {
        if let Some(index_binding) = index_binding {
            let form = ctx.store.exact_int(crate::scalar::StaticInt::new(num_bigint::BigInt::from(item_index)));
            overrides.insert(index_binding.name.clone(), TypeLevelBinding::TypeForm(form));
        }
        if let (Pattern::Name { name, .. }, Some(type_forms)) = (pattern, type_forms)
            && let Some(form) = type_forms.get(item_index)
        {
            overrides.insert(name.clone(), TypeLevelBinding::TypeForm(*form));
        }
    }
    overrides
}

fn set_static_iteration_pattern_denotation(
    ctx: &mut CheckingContext<'_>,
    pattern: &Pattern,
    bindings: &[crate::match_semantics::PatternBindingResolution],
    type_forms: Option<&[TypeId]>,
    item_index: usize,
) {
    let (Pattern::Name { name, .. }, Some(type_forms)) = (pattern, type_forms) else {
        return;
    };
    let Some(form) = type_forms.get(item_index).copied() else {
        return;
    };
    if let Some(binding) = bindings.iter().find(|binding| binding.name.as_ref() == name) {
        ctx.set_binding_type_form_denotation(binding.binding, form);
    }
}

/// Statement and cleanup consumers intentionally ignore their input value.
/// Use the checked origin so aliases and exact cases share one rule.
pub(super) fn warn_discarded_result(ctx: &mut CheckingContext<'_>, ty: Option<TypeId>, range: SourceRange, cleanup: bool) {
    if ty.and_then(|ty| ctx.store.nominal_origin_declaration(ty)) != Some(&ctx.core_ids.result) {
        return;
    }
    let diagnostic = SemanticDiagnostic::warning_in(
        ctx.current_module.clone(),
        DiagnosticCode::DiscardedResult,
        "discarded Result may contain an unhandled failure",
        range,
    );
    let diagnostic = if cleanup {
        diagnostic
            .with_note("A returned cleanup failure leaves the pending outcome unchanged. A raised failure can replace it.")
            .with_help("Handle the cleanup result or use `let _ =` to discard it deliberately. A raise still escapes.")
    } else {
        diagnostic.with_help("Match the result, pass it on, or use `let _ =` to discard it deliberately.")
    };
    ctx.emit_diagnostic(diagnostic);
}

/// A normal method called `raise` is still an ordinary method. Only the
/// registered final requirement, or the old class primitive during the
/// migration, can justify a static throw.
fn selects_error_raise(ctx: &CheckingContext<'_>, outcome: &TypedExpression) -> bool {
    use crate::trait_dispatch::TraitDispatchSite;

    let Some(site) = outcome.expression_id.and_then(|id| ctx.expressions.get(&id)) else {
        return false;
    };
    let registered =
        crate::core_surface::trait_default_callable(telos_native_surface::ERROR_RAISE_DEFAULT).expect("registered Error requirement must be canonical");
    if let Some(dispatch) = &site.trait_dispatch {
        let requirement = match dispatch {
            TraitDispatchSite::AbstractRequirement { requirement } => requirement,
            TraitDispatchSite::Evidenced(selection) => &selection.requirement,
            TraitDispatchSite::Assumed(selection) => &selection.requirement,
            TraitDispatchSite::HeaderAssumed { coordinate, .. } => &coordinate.requirement,
            TraitDispatchSite::Existential(selection) => &selection.requirement,
        };
        requirement.source_callable() == registered && matches!(&site.knowledge, TypeKnowledge::Known(ty) if ty.ty() == ctx.store.never())
    } else if let Some(callable) = &site.callable {
        if *callable == registered && site.knowledge.ty() == Some(ctx.store.never()) {
            // The checked exposed capability uses an ordinary intercepted send.
            return true;
        }
        callable.try_declaration_owner() == Some(&crate::core_surface::universe_declaration(telos_native_meta::UniverseKey::Error))
            && callable.selector == registered.selector
            && callable.side == registered.side
    } else {
        // A throw opens its Dynamic operand at a checked boundary before the
        // send, so a site without a selected route has no Error authority.
        false
    }
}

/// Checks `throw expr` as the `raise()` send it lowers to. The caller owns the
/// abrupt exit, which differs between a statement and a closure's tail.
pub(crate) fn analyze_throw(ctx: &mut CheckingContext<'_>, expr: &Expr, range: SourceRange) {
    let send = crate::core_surface::throw_expression(expr.clone(), range);
    ctx.opens_throw_operand = true;
    let outcome = analyze_expression(ctx, &send, &ExpectedType::None);
    ctx.opens_throw_operand = false;
    check_throw_selection(ctx, &outcome, expr.range());
}

fn check_throw_selection(ctx: &mut CheckingContext<'_>, outcome: &TypedExpression, range: SourceRange) {
    if !selects_error_raise(ctx, outcome) {
        ctx.emit_diagnostic(SemanticDiagnostic::error_in(
            ctx.current_module.clone(),
            DiagnosticCode::TypeMismatch,
            "throw requires the final Error.raise() witness".to_owned(),
            range,
        ));
    }
}

/// Checks a single statement, updating context bindings, recording exits, and
/// reporting the resulting [`StatementControl`].
pub fn check_statement(ctx: &mut CheckingContext<'_>, statement: &Statement) -> StatementControl {
    match statement {
        Statement::Let(binding) => {
            check_let_binding(ctx, LetBindingParts::from(binding));
            StatementControl::FallsThrough
        }
        Statement::Return(ret) => {
            let expected_ret = ctx
                .expected_return
                .as_ref()
                .filter(|contract| !contract.is_dynamic)
                .map(|contract| ExpectedType::proper_from(contract.ty, ExpectationOrigin::ReturnContract))
                .or_else(|| ctx.expected_closure_return.clone())
                .unwrap_or_default();
            let mut val_typed = if let Some(expr) = &ret.value {
                analyze_expression(ctx, expr, &expected_ret)
            } else {
                TypedExpression::established(ctx.store.unit(), EvidenceOrigin::DeclarationSemantics, ret.range)
            };

            if !ctx.check_local_type_escape(
                val_typed.local_type.as_ref(),
                ctx.expected_return.as_ref().map(|contract| contract.ty),
                &[],
                ret.range,
            ) {
                val_typed.knowledge = TypeKnowledge::Unknown(UnknownReason::ExistentialEscape);
                val_typed.local_type = None;
            }

            let relation = if let Some(expected) = ctx.expected_return.clone().filter(|contract| !contract.is_dynamic) {
                Some(ctx.apply_knowledge_against_type(
                    &val_typed.knowledge,
                    expected.ty,
                    DiagnosticCode::ReturnMismatch,
                    "returned value is not assignable to method's declared return type",
                    ret.range,
                ))
            } else {
                None
            };
            if let Some(relation_application) = &relation {
                crate::checker::body::merge_return_relation_status(ctx, &mut val_typed.status, &mut val_typed.causal_invalidity, relation_application);
            }
            if let Some(expected_kind) = ctx.expected_kinded_return {
                let actual_kind = super::control::static_result_kind(ctx, &val_typed);
                if actual_kind != Some(expected_kind) {
                    let actual = actual_kind.map_or_else(|| "a non-kinded value".to_string(), |kind| ctx.store.format_kind(kind));
                    let expected = ctx.store.format_kind(expected_kind);
                    if let Some(cause) = ctx.emit_diagnostic(SemanticDiagnostic::error_in(
                        ctx.current_module.clone(),
                        DiagnosticCode::TypeMismatch,
                        format!("returned static term has kind {actual}, expected {expected}"),
                        ret.range,
                    )) {
                        val_typed.invalidate(cause);
                    }
                }
            }
            ctx.sync_expression_outcome(&val_typed);

            let mut parents = val_typed
                .expression_id
                .and_then(|id| ctx.explanation_for_expression(id))
                .into_iter()
                .collect::<Vec<_>>();
            if let Some(explanation) = relation.as_ref().and_then(|application| application.explanation) {
                parents.push(explanation);
            }
            let return_explanation = ctx.record_derivation(
                crate::explain::ExplanationStep::ReturnCheck {
                    actual: val_typed.knowledge.clone(),
                    expected: ctx.expected_return.as_ref().map(|contract| contract.ty),
                },
                crate::explain::DerivationRule::ReturnTypeCheck,
                val_typed.knowledge.status().unwrap_or(crate::types::evidence::EvidenceStatus::Assumed),
                val_typed.knowledge.origin().unwrap_or(EvidenceOrigin::Flow),
                Vec::new(),
                parents,
            );
            if let Some(cause) = relation.as_ref().and_then(|application| application.cause) {
                ctx.attach_explanation_to_cause(cause, return_explanation);
            }
            ctx.record_call_dependency(val_typed.causal_invalidity, Some(return_explanation));
            let return_knowledge =
                if ctx.expected_return.is_none() && val_typed.fresh_exact_case && !super::typed_expr::expected_preserves_exact_case(ctx.store, &expected_ret) {
                    val_typed
                        .knowledge
                        .clone()
                        .map_type(|ty| super::typed_expr::widen_exact_case_type(ctx.store, ty))
                } else {
                    val_typed.knowledge
                };
            let fact = crate::checker::analysis::NormalReturnFact {
                direct_result_dependency: ret
                    .value
                    .as_ref()
                    .and_then(|expr| crate::checker::analysis::direct_result_dependency(expr, val_typed.callable.as_ref())),
                knowledge: return_knowledge,
                flow: ctx.current_flow_summary(),
                status: val_typed.status,
                causal_invalidity: val_typed.causal_invalidity,
            };
            ctx.record_return_exit(fact);
            StatementControl::Return
        }
        Statement::Expr { expr, .. } => {
            let outcome = analyze_expression(ctx, expr, &ExpectedType::None);
            warn_discarded_result(ctx, outcome.knowledge.ty(), expr.range(), false);
            if matches!(expr, Expr::MethodCall(_)) && selects_error_raise(ctx, &outcome) {
                ctx.record_throw_exit_and_terminate();
                StatementControl::Throw
            } else {
                StatementControl::FallsThrough
            }
        }
        Statement::Throw { expr, range } => {
            analyze_throw(ctx, expr, *range);
            ctx.record_throw_exit_and_terminate();
            StatementControl::Throw
        }
        Statement::Break { .. } => {
            ctx.record_break_and_terminate();
            StatementControl::Break
        }
        Statement::Continue { .. } => {
            ctx.record_continue_and_terminate();
            StatementControl::Continue
        }
        Statement::Semicolon { .. } => StatementControl::FallsThrough,
        Statement::Class(class_def) => {
            super::declaration::check_class(ctx, class_def);
            StatementControl::FallsThrough
        }
        Statement::Data(_data_def) => StatementControl::FallsThrough,
        Statement::Function(_function) => StatementControl::FallsThrough,
        Statement::For(for_stmt) => {
            let mut lane_facts = Vec::new();
            let mut static_exact_items: Option<Box<[TypeKnowledge]>> = None;
            for lane in &for_stmt.lanes {
                let static_record_row_source = match &lane.iter {
                    Expr::Var { value, .. } => {
                        let site = crate::types::annotation::TypeFormationSite::module(ctx.current_module.clone());
                        matches!(
                            ctx.resolve_type_level_binding(ctx.resolver.inner(), &site, value),
                            Some(TypeLevelBinding::RecordRow(_))
                        )
                    }
                    _ => false,
                };
                let iter_typed = analyze_expression(ctx, &lane.iter, &ExpectedType::None);
                let (elem_knowledge, iteration_causal_invalidity, lane_type_forms) = match ctx.phase {
                    crate::checker::context::EvaluationPhase::Runtime if static_record_row_source => {
                        let cause = ctx.emit_diagnostic(
                            SemanticDiagnostic::error_in(
                                ctx.current_module.clone(),
                                DiagnosticCode::AnnotationUnsupported,
                                "static iteration over a RecordFields generic has no canonical runtime lowering yet",
                                lane.iter.range(),
                            )
                            .with_help("specialize the operation without a runtime for loop, or wait for canonical static-row iteration lowering"),
                        );
                        let invalidity = cause.map(CausalInvalidity::One).unwrap_or(CausalInvalidity::Clean);
                        (TypeKnowledge::Unknown(UnknownReason::SuppressedByInvalidCause), invalidity, None)
                    }
                    crate::checker::context::EvaluationPhase::Runtime => match &iter_typed.knowledge {
                        TypeKnowledge::Known(evidence) => {
                            let premise = CallPremise::from_typed(ctx, &iter_typed);
                            let (resolution, result) = resolve_for_iteration_lane(ctx, &premise, iter_typed.expression_id, evidence.ty(), lane.iter.range());
                            if let Some(resolution) = resolution {
                                ctx.for_iteration_lanes
                                    .insert_source(resolution.source_expression, resolution)
                                    .expect("checking context iteration lanes are source mutable");
                            }
                            if !result.status.is_ready() {
                                ctx.record_call_status(result.status.clone());
                            }
                            (result.knowledge, result.causal_invalidity, None)
                        }
                        TypeKnowledge::Unknown(reason) => (TypeKnowledge::Unknown(reason.clone()), crate::checker::causal::CausalInvalidity::Clean, None),
                        TypeKnowledge::Dynamic(reason) => (TypeKnowledge::Dynamic(reason.clone()), crate::checker::causal::CausalInvalidity::Clean, None),
                    },
                    crate::checker::context::EvaluationPhase::Static => {
                        let Some(source_expr_id) = iter_typed.expression_id else {
                            continue;
                        };
                        let resolution = crate::checker::static_iteration::resolve_static_iteration_lane(ctx, source_expr_id, lane.iter.range(), &iter_typed);
                        if let Some(resolution) = resolution {
                            let elem_knowledge = resolution.item_domain.consolidated_item_knowledge(ctx.store);
                            let type_forms = resolution.item_type_forms.clone();
                            if static_exact_items.is_none() {
                                if let crate::checker::static_iteration::StaticIterationItemDomain::FiniteExact(items) = &resolution.item_domain {
                                    static_exact_items = Some(items.clone());
                                }
                            }
                            ctx.record_static_iteration_lane(resolution);
                            (elem_knowledge, crate::checker::causal::CausalInvalidity::Clean, type_forms)
                        } else {
                            (
                                TypeKnowledge::Unknown(UnknownReason::SuppressedByInvalidCause),
                                iter_typed.causal_invalidity,
                                None,
                            )
                        }
                    }
                };

                let mut parents = iter_typed
                    .expression_id
                    .and_then(|id| ctx.explanation_for_expression(id))
                    .into_iter()
                    .collect::<Vec<_>>();
                let iteration = ctx.record_derivation(
                    crate::explain::ExplanationStep::IterationElement {
                        iterable: iter_typed.knowledge.clone(),
                        element: elem_knowledge.clone(),
                        callable: ctx.resolved_callable_for_current_expression(),
                    },
                    crate::explain::DerivationRule::IterationElementResolution,
                    elem_knowledge.status().unwrap_or(crate::types::evidence::EvidenceStatus::Assumed),
                    elem_knowledge.origin().unwrap_or(EvidenceOrigin::Flow),
                    Vec::new(),
                    std::mem::take(&mut parents),
                );
                let elem_fact = ValueSemanticFact::new(elem_knowledge);
                lane_facts.push((
                    &lane.pattern,
                    elem_fact,
                    iter_typed.causal_invalidity.join(iteration_causal_invalidity),
                    Some(iteration),
                    lane.index.as_ref(),
                    lane_type_forms,
                    iter_typed.expression_id,
                ));
            }

            let before = ctx.flow.clone();

            let evaluate_step = |step_ctx: &mut CheckingContext<'_>,
                                 current_header: &FlowState,
                                 is_real_pass: bool|
             -> (Option<FlowState>, FlowState, Vec<FlowState>, crate::checker::causal::CausalInvalidity) {
                step_ctx.flow = current_header.clone();
                let exit_flow = step_ctx.flow.clone();

                if let Some(exact_items) = &static_exact_items {
                    if exact_items.is_empty() {
                        return (None, exit_flow, Vec::new(), crate::checker::causal::CausalInvalidity::Clean);
                    }
                    let source_expression = lane_facts
                        .first()
                        .and_then(|lane| lane.6)
                        .expect("finite static iteration has a checked source expression");
                    let grant_key = crate::checker::context::FiniteGrantKey {
                        callable: step_ctx.current_callable.clone(),
                        source_expression,
                        static_iteration_path: step_ctx.static_iteration_path.clone(),
                    };
                    if let Err(err) = step_ctx
                        .control
                        .grant_finite_iteration_steps(grant_key, exact_items.len(), STATIC_ITERATION_STEPS_PER_ITEM)
                    {
                        let status = match err {
                            crate::checker::context::FiniteGrantError::Cancelled => crate::checker::analysis::AnalysisStatus::Cancelled,
                            crate::checker::context::FiniteGrantError::BudgetExceeded(report) => {
                                crate::checker::analysis::AnalysisStatus::BudgetExceeded(report)
                            }
                            crate::checker::context::FiniteGrantError::ExtentMismatch {
                                recorded_steps,
                                requested_steps,
                            } => {
                                let incident = step_ctx.record_internal_incident(
                                    crate::checker::InternalSemanticIncidentKind::RelationInvariantViolation,
                                    crate::checker::InternalSemanticIncidentDetails::Message {
                                        message: format!("finite iteration grant extent mismatch: recorded {recorded_steps}, requested {requested_steps}")
                                            .into_boxed_str(),
                                    },
                                    Some(for_stmt.range),
                                );
                                crate::checker::analysis::AnalysisStatus::InternalFailure(incident)
                            }
                        };
                        step_ctx.record_terminal_status(status);
                        return (None, exit_flow, Vec::new(), crate::checker::causal::CausalInvalidity::Clean);
                    }
                    let mut backedges = Vec::new();
                    let mut breaks = Vec::new();
                    let mut total_causal = crate::checker::causal::CausalInvalidity::Clean;
                    let iteration_expression_id_start = step_ctx.next_local_expr_id;
                    let iteration_binding_id_start = step_ctx.next_binding_id;
                    for (item_idx, item_k) in exact_items.iter().enumerate() {
                        let is_primary_pass = is_real_pass && item_idx == 0;
                        if is_primary_pass {
                            step_ctx.flow = current_header.clone();
                            step_ctx.push_loop_frame();
                            let type_level_overrides = static_iteration_type_form_overrides(step_ctx, &lane_facts, item_idx);
                            let iteration_frame = crate::checker::static_iteration::StaticIterationPathStep {
                                source_expression,
                                item_index: item_idx,
                            };
                            let body_res = step_ctx.with_static_iteration_path_frame(iteration_frame, |step_ctx| {
                                step_ctx.with_type_level_binding_overrides(&type_level_overrides, |step_ctx| {
                                    super::control::analyze_branch_with_prelude(step_ctx, &for_stmt.body, &ExpectedType::None, |ctx| {
                                        for (pat, fact, causal, explanation, index_binding, type_forms, _) in &lane_facts {
                                            if let Some(index) = index_binding {
                                                let int_ty = ctx.core_type(&ctx.core_ids.int.clone()).unwrap_or_else(|| ctx.store.unit());
                                                let index_form = ctx.store.exact_int(crate::scalar::StaticInt::new(num_bigint::BigInt::from(item_idx)));
                                                ctx.bind_pattern_binding_with_causal(
                                                    index.name.clone(),
                                                    ValueSemanticFact::new(TypeKnowledge::established(int_ty, EvidenceOrigin::Syntax))
                                                        .with_denotation(SemanticDenotation::StaticTerm(index_form)),
                                                    index.range,
                                                    crate::checker::causal::CausalInvalidity::Clean,
                                                );
                                            }
                                            let lane_knowledge = if item_k.ty().is_some() { item_k } else { &fact.knowledge };
                                            let elem_ty = lane_knowledge.ty().unwrap_or_else(|| ctx.store.unit());
                                            let subject =
                                                crate::checker::coverage::CoverageSubject::from_parts(elem_ty, crate::types::LocalType::Canonical(elem_ty));
                                            let mut engine = crate::checker::coverage::CoverageEngine::new(subject.clone(), ctx.control.clone());
                                            if let Some(reason) = crate::checker::pattern::subject_knowledge_block(lane_knowledge) {
                                                engine.retain_blocked(reason);
                                            }
                                            let mut arm_bindings = Vec::new();
                                            let pattern_res =
                                                crate::checker::pattern::resolve_pattern_for_knowledge(ctx, pat, &subject, lane_knowledge, &mut arm_bindings);
                                            set_static_iteration_pattern_denotation(ctx, pat, &arm_bindings, type_forms.as_deref(), item_idx);
                                            if let Some(reason) = crate::checker::pattern::blocked_reason_for_resolution(&pattern_res) {
                                                engine.retain_blocked(reason.clone());
                                            }
                                            let coverage_pat = crate::checker::pattern::coverage_pattern_for_resolution(engine.arena_mut(), &pattern_res);
                                            let usefulness = engine.classify_arm(
                                                ctx.declarations,
                                                ctx.store,
                                                &ctx.hierarchy,
                                                &mut ctx.rigids,
                                                ctx.enum_table,
                                                ctx.data_table,
                                                coverage_pat,
                                            );
                                            if usefulness == crate::match_semantics::PatternUsefulness::Impossible {
                                                ctx.emit_diagnostic(crate::diagnostic::SemanticDiagnostic::warning_in(
                                                    ctx.current_module.clone(),
                                                    crate::diagnostic::DiagnosticCode::MatchUnreachableArm,
                                                    "impossible match pattern: it cannot match any value of the target type",
                                                    pat.range(),
                                                ));
                                            }
                                            for b in arm_bindings.iter() {
                                                ctx.attach_causal_invalidity_to_binding(b.binding, *causal);
                                                if let Some(exp) = *explanation {
                                                    ctx.flow.set_binding_explanation(b.binding, exp);
                                                }
                                            }
                                            ctx.record_pattern_site_resolution(crate::match_semantics::PatternSiteResolution {
                                                kind: crate::match_semantics::PatternSiteKind::ForLane,
                                                range: pat.range(),
                                                subject: item_k.clone(),
                                                pattern: pattern_res,
                                                bindings: arm_bindings.into_boxed_slice(),
                                                proof: crate::match_semantics::BranchProofEnvironment::default(),
                                                usefulness,
                                                dynamic_checked_boundary: false,
                                                negative_refinement: None,
                                            });
                                        }
                                    })
                                })
                            });
                            let body_flow = step_ctx.flow.clone();
                            let loop_frame = step_ctx.pop_loop_frame();
                            if body_res.completes_normally() {
                                backedges.push(body_flow);
                            }
                            breaks.extend(loop_frame.breaks);
                            backedges.extend(loop_frame.continues);
                            total_causal = total_causal.join(body_res.causal_invalidity);
                        } else {
                            let iteration_frame = crate::checker::static_iteration::StaticIterationPathStep {
                                source_expression,
                                item_index: item_idx,
                            };
                            let probe_res = step_ctx.run_flow_probe(current_header.clone(), |probe_ctx| {
                                // Reuse body-local identities across exact rows. Each
                                // row is a different semantic instance of the same AST.
                                probe_ctx.next_local_expr_id = iteration_expression_id_start;
                                probe_ctx.next_binding_id = iteration_binding_id_start;
                                probe_ctx.push_loop_frame();
                                let type_level_overrides = static_iteration_type_form_overrides(probe_ctx, &lane_facts, item_idx);
                                let body_res = probe_ctx.with_static_iteration_path_frame(iteration_frame, |probe_ctx| {
                                    probe_ctx.with_type_level_binding_overrides(&type_level_overrides, |probe_ctx| {
                                        super::control::analyze_branch_with_prelude(probe_ctx, &for_stmt.body, &ExpectedType::None, |ctx| {
                                            for (pat, fact, causal, explanation, index_binding, type_forms, _) in &lane_facts {
                                                if let Some(index) = index_binding {
                                                    let int_ty = ctx.core_type(&ctx.core_ids.int.clone()).unwrap_or_else(|| ctx.store.unit());
                                                    let index_form = ctx.store.exact_int(crate::scalar::StaticInt::new(num_bigint::BigInt::from(item_idx)));
                                                    ctx.bind_pattern_binding_with_causal(
                                                        index.name.clone(),
                                                        ValueSemanticFact::new(TypeKnowledge::established(int_ty, EvidenceOrigin::Syntax))
                                                            .with_denotation(SemanticDenotation::StaticTerm(index_form)),
                                                        index.range,
                                                        crate::checker::causal::CausalInvalidity::Clean,
                                                    );
                                                }
                                                let lane_knowledge = if item_k.ty().is_some() { item_k } else { &fact.knowledge };
                                                let elem_ty = lane_knowledge.ty().unwrap_or_else(|| ctx.store.unit());
                                                let subject =
                                                    crate::checker::coverage::CoverageSubject::from_parts(elem_ty, crate::types::LocalType::Canonical(elem_ty));
                                                let mut engine = crate::checker::coverage::CoverageEngine::new(subject.clone(), ctx.control.clone());
                                                if let Some(reason) = crate::checker::pattern::subject_knowledge_block(lane_knowledge) {
                                                    engine.retain_blocked(reason);
                                                }
                                                let mut arm_bindings = Vec::new();
                                                let pattern_res = crate::checker::pattern::resolve_pattern_for_knowledge(
                                                    ctx,
                                                    pat,
                                                    &subject,
                                                    lane_knowledge,
                                                    &mut arm_bindings,
                                                );
                                                set_static_iteration_pattern_denotation(ctx, pat, &arm_bindings, type_forms.as_deref(), item_idx);
                                                if let Some(reason) = crate::checker::pattern::blocked_reason_for_resolution(&pattern_res) {
                                                    engine.retain_blocked(reason.clone());
                                                }
                                                let coverage_pat = crate::checker::pattern::coverage_pattern_for_resolution(engine.arena_mut(), &pattern_res);
                                                let usefulness = engine.classify_arm(
                                                    ctx.declarations,
                                                    ctx.store,
                                                    &ctx.hierarchy,
                                                    &mut ctx.rigids,
                                                    ctx.enum_table,
                                                    ctx.data_table,
                                                    coverage_pat,
                                                );
                                                if is_real_pass && usefulness == crate::match_semantics::PatternUsefulness::Impossible {
                                                    ctx.emit_diagnostic(crate::diagnostic::SemanticDiagnostic::warning_in(
                                                        ctx.current_module.clone(),
                                                        crate::diagnostic::DiagnosticCode::MatchUnreachableArm,
                                                        "impossible match pattern: it cannot match any value of the target type",
                                                        pat.range(),
                                                    ));
                                                }
                                                for b in arm_bindings.iter() {
                                                    ctx.attach_causal_invalidity_to_binding(b.binding, *causal);
                                                    if let Some(exp) = *explanation {
                                                        ctx.flow.set_binding_explanation(b.binding, exp);
                                                    }
                                                }
                                            }
                                        })
                                    })
                                });
                                let body_flow = probe_ctx.flow.clone();
                                let loop_frame = probe_ctx.pop_loop_frame();
                                (body_res, body_flow, loop_frame)
                            });
                            let (body_res, body_flow, loop_frame) = probe_res.value;
                            step_ctx.merge_static_iteration_products(probe_res.static_iteration_products);
                            if body_res.completes_normally() {
                                backedges.push(body_flow);
                            }
                            breaks.extend(loop_frame.breaks);
                            backedges.extend(loop_frame.continues);
                            total_causal = total_causal.join(body_res.causal_invalidity);
                        }
                    }
                    let backedge = if backedges.is_empty() {
                        None
                    } else if backedges.len() == 1 {
                        backedges.pop()
                    } else {
                        step_ctx.join_flow_states(&backedges).ok()
                    };
                    return (backedge, exit_flow, breaks, total_causal);
                }

                step_ctx.push_loop_frame();
                let body_res = super::control::analyze_branch_with_prelude(step_ctx, &for_stmt.body, &ExpectedType::None, |ctx| {
                    for (pat, fact, causal, explanation, index_binding, _, _) in &lane_facts {
                        if let Some(index) = index_binding {
                            let int_ty = ctx.core_type(&ctx.core_ids.int.clone()).unwrap_or_else(|| ctx.store.unit());
                            ctx.bind_pattern_binding_with_causal(
                                index.name.clone(),
                                ValueSemanticFact::new(TypeKnowledge::established(int_ty, EvidenceOrigin::Syntax)),
                                index.range,
                                crate::checker::causal::CausalInvalidity::Clean,
                            );
                        }
                        let lane_knowledge = &fact.knowledge;
                        let elem_ty = lane_knowledge.ty().unwrap_or_else(|| ctx.store.unit());
                        let subject = crate::checker::coverage::CoverageSubject::from_parts(elem_ty, crate::types::LocalType::Canonical(elem_ty));
                        let mut engine = crate::checker::coverage::CoverageEngine::new(subject.clone(), ctx.control.clone());
                        if let Some(reason) = crate::checker::pattern::subject_knowledge_block(lane_knowledge) {
                            engine.retain_blocked(reason);
                        }
                        let mut arm_bindings = Vec::new();
                        let pattern_res = crate::checker::pattern::resolve_pattern_for_knowledge(ctx, pat, &subject, lane_knowledge, &mut arm_bindings);
                        if let Some(reason) = crate::checker::pattern::blocked_reason_for_resolution(&pattern_res) {
                            engine.retain_blocked(reason.clone());
                        }
                        let coverage_pat = crate::checker::pattern::coverage_pattern_for_resolution(engine.arena_mut(), &pattern_res);
                        let usefulness = engine.classify_arm(
                            ctx.declarations,
                            ctx.store,
                            &ctx.hierarchy,
                            &mut ctx.rigids,
                            ctx.enum_table,
                            ctx.data_table,
                            coverage_pat,
                        );
                        if is_real_pass && usefulness == crate::match_semantics::PatternUsefulness::Impossible {
                            ctx.emit_diagnostic(crate::diagnostic::SemanticDiagnostic::warning_in(
                                ctx.current_module.clone(),
                                crate::diagnostic::DiagnosticCode::MatchUnreachableArm,
                                "impossible match pattern: it cannot match any value of the target type",
                                pat.range(),
                            ));
                        }
                        for b in arm_bindings.iter() {
                            ctx.attach_causal_invalidity_to_binding(b.binding, *causal);
                            if let Some(exp) = *explanation {
                                ctx.flow.set_binding_explanation(b.binding, exp);
                            }
                        }
                        if is_real_pass {
                            ctx.record_pattern_site_resolution(crate::match_semantics::PatternSiteResolution {
                                kind: crate::match_semantics::PatternSiteKind::ForLane,
                                range: pat.range(),
                                subject: fact.knowledge.clone(),
                                pattern: pattern_res,
                                bindings: arm_bindings.into_boxed_slice(),
                                proof: crate::match_semantics::BranchProofEnvironment::default(),
                                usefulness,
                                dynamic_checked_boundary: false,
                                negative_refinement: None,
                            });
                        }
                    }
                });
                let body_flow = step_ctx.flow.clone();
                let loop_frame = step_ctx.pop_loop_frame();
                let normal_backedge = if body_res.completes_normally() { Some(body_flow) } else { None };
                let mut continues = loop_frame.continues;
                let breaks = loop_frame.breaks;
                continues.extend(normal_backedge);
                let backedge = if continues.is_empty() {
                    None
                } else if continues.len() == 1 {
                    continues.pop()
                } else {
                    step_ctx.join_flow_states(&continues).ok()
                };

                (backedge, exit_flow, breaks, body_res.causal_invalidity)
            };

            let fixpoint = match super::loop_analysis::solve_loop_header(ctx, &before, |probe_ctx, current_header| {
                let (backedge, _exit_flow, breaks, _causal) = evaluate_step(probe_ctx, current_header, false);
                super::loop_analysis::LoopStepResult {
                    normal_backedge: backedge,
                    continues: Vec::new(),
                    breaks,
                }
            }) {
                Ok(fp) => fp,
                Err(failure) => {
                    ctx.publish_flow_join_failure(failure, for_stmt.range);
                    return StatementControl::FallsThrough;
                }
            };

            // Final real pass at stable header
            let (_backedge, exit_flow, breaks, _causal) = evaluate_step(ctx, &fixpoint.header, true);

            let mut exit_states = Vec::new();
            if exit_flow.is_reachable() {
                exit_states.push(exit_flow);
            }
            for brk in breaks {
                if brk.is_reachable() {
                    exit_states.push(brk);
                }
            }

            ctx.flow = if exit_states.is_empty() {
                FlowState::unreachable()
            } else if exit_states.len() == 1 {
                exit_states.pop().unwrap()
            } else {
                match ctx.join_flow_states(&exit_states) {
                    Ok(flow) => flow,
                    Err(failure) => {
                        ctx.publish_flow_join_failure(failure, for_stmt.range);
                        return StatementControl::FallsThrough;
                    }
                }
            };

            StatementControl::FallsThrough
        }
        _ => StatementControl::FallsThrough,
    }
}

#[allow(clippy::too_many_arguments, clippy::only_used_in_recursion)]
fn bind_declaration_pattern(
    ctx: &mut CheckingContext<'_>,
    pattern: &Pattern,
    fact: ValueSemanticFact,
    contract: Option<BindingContract>,
    causal_invalidity: crate::checker::causal::CausalInvalidity,
    mutable: bool,
    phase: telos_ast::ast::BindingPhase,
    initialization: crate::checker::flow::InitializationState,
    range: telos_common::range::SourceRange,
    explanation: Option<crate::identity::ExplanationId>,
    local_type: Option<LocalType>,
) -> Option<crate::identity::BindingId> {
    match pattern {
        Pattern::Name { name, range: name_range } => {
            let has_contract = contract.is_some();
            let result = ctx.declare_binding(BindingSeed {
                parameter: None,
                name: name.clone(),
                range: *name_range,
                contract,
                current: fact.knowledge,
                denotation: fact.denotation,
                causal_invalidity,
                mutable,
                initialization,
            });
            let (binding_id, inserted) = match result {
                crate::checker::binding::BindingDeclarationResult::Inserted(binding) => (binding, true),
                crate::checker::binding::BindingDeclarationResult::Redeclared(binding) => (binding, false),
            };
            if inserted {
                ctx.record_binding_phase(binding_id, phase);
            }
            if let Some(local_type) = local_type {
                ctx.set_local_binding_type(binding_id, local_type);
            }
            if !has_contract && inserted {
                if let Some(explanation) = explanation {
                    ctx.flow.set_binding_explanation(binding_id, explanation);
                }
            }
            return inserted.then_some(binding_id);
        }
        Pattern::Tuple {
            positionals,
            positional_rest,
            labeled,
            labeled_rest,
            complete_rest,
            ..
        } => {
            let total = positionals.len() + labeled.len();
            for (index, element) in positionals.iter().enumerate() {
                let component_index = match &fact.knowledge {
                    TypeKnowledge::Known(evidence) => crate::checker::pattern::tuple_positional_component_index(ctx.store, evidence.ty(), index),
                    TypeKnowledge::Unknown(_) | TypeKnowledge::Dynamic(_) => None,
                };
                let knowledge = component_index
                    .map(|index| crate::checker::composition::decompose_tuple_component(ctx.store, &fact.knowledge, index, total))
                    .unwrap_or_else(|| fact.knowledge.clone());
                let component_explanation = explanation.map(|source| {
                    ctx.record_derivation(
                        crate::explain::ExplanationStep::ProductComponent {
                            source,
                            index: component_index.unwrap_or(0),
                            result: knowledge.clone(),
                        },
                        crate::explain::DerivationRule::ProductDecomposition,
                        knowledge.status().unwrap_or(crate::types::evidence::EvidenceStatus::Assumed),
                        knowledge.origin().unwrap_or(EvidenceOrigin::Flow),
                        Vec::new(),
                        vec![source],
                    )
                });
                let component = ValueSemanticFact::new(knowledge);
                let _ = bind_declaration_pattern(
                    ctx,
                    element,
                    component,
                    None,
                    causal_invalidity,
                    mutable,
                    phase,
                    initialization,
                    range,
                    component_explanation,
                    local_type.as_ref().and_then(|local| match local {
                        LocalType::Tuple(elements) => component_index.and_then(|index| elements.get(index).map(|element| element.ty.clone())),
                        _ => None,
                    }),
                );
            }
            if let Some(telos_ast::ast::TuplePatternRest::Capture { pattern: rest_pat, .. }) = positional_rest {
                let _ = bind_declaration_pattern(
                    ctx,
                    rest_pat,
                    ValueSemanticFact::new(fact.knowledge.clone()),
                    None,
                    causal_invalidity,
                    mutable,
                    phase,
                    initialization,
                    range,
                    explanation,
                    None,
                );
            }
            for entry in labeled {
                let component_index = match &fact.knowledge {
                    TypeKnowledge::Known(evidence) => crate::checker::pattern::tuple_labeled_component_index(ctx.store, evidence.ty(), &entry.label),
                    TypeKnowledge::Unknown(_) | TypeKnowledge::Dynamic(_) => None,
                };
                let knowledge = component_index
                    .map(|index| crate::checker::composition::decompose_tuple_component(ctx.store, &fact.knowledge, index, total))
                    .unwrap_or_else(|| fact.knowledge.clone());
                let component_explanation = explanation.map(|source| {
                    ctx.record_derivation(
                        crate::explain::ExplanationStep::ProductComponent {
                            source,
                            index: component_index.unwrap_or(0),
                            result: knowledge.clone(),
                        },
                        crate::explain::DerivationRule::ProductDecomposition,
                        knowledge.status().unwrap_or(crate::types::evidence::EvidenceStatus::Assumed),
                        knowledge.origin().unwrap_or(EvidenceOrigin::Flow),
                        Vec::new(),
                        vec![source],
                    )
                });
                let component = ValueSemanticFact::new(knowledge);
                let _ = bind_declaration_pattern(
                    ctx,
                    &entry.pattern,
                    component,
                    None,
                    causal_invalidity,
                    mutable,
                    phase,
                    initialization,
                    range,
                    component_explanation,
                    local_type.as_ref().and_then(|local| match local {
                        LocalType::Tuple(elements) => component_index.and_then(|index| elements.get(index).map(|element| element.ty.clone())),
                        _ => None,
                    }),
                );
            }
            if let Some(telos_ast::ast::TuplePatternRest::Capture { pattern: rest_pat, .. }) = labeled_rest {
                let _ = bind_declaration_pattern(
                    ctx,
                    rest_pat,
                    ValueSemanticFact::new(fact.knowledge.clone()),
                    None,
                    causal_invalidity,
                    mutable,
                    phase,
                    initialization,
                    range,
                    explanation,
                    None,
                );
            }
            if let Some(telos_ast::ast::TuplePatternRest::Capture { pattern: rest_pat, .. }) = complete_rest {
                let _ = bind_declaration_pattern(
                    ctx,
                    rest_pat,
                    ValueSemanticFact::new(fact.knowledge.clone()),
                    None,
                    causal_invalidity,
                    mutable,
                    phase,
                    initialization,
                    range,
                    explanation,
                    None,
                );
            }
        }
        Pattern::List { elements, rest, .. } => {
            let list_origin = ctx.core_type(&ctx.core_ids.list.clone());
            let sequence_types = fact.knowledge.ty().and_then(|ty| super::pattern::sequence_pattern_types(ctx, ty));
            let element_knowledge = match sequence_types {
                Some((element, _)) => fact.knowledge.derive_known_type(element, EvidenceOrigin::PatternDecomposition),
                None => list_origin
                    .map(|origin| crate::checker::composition::decompose_list_element(ctx.store, &fact.knowledge, origin))
                    .unwrap_or_else(|| fact.knowledge.clone()),
            };
            for element in elements {
                let _ = bind_declaration_pattern(
                    ctx,
                    element,
                    ValueSemanticFact::new(element_knowledge.clone()),
                    None,
                    causal_invalidity,
                    mutable,
                    phase,
                    initialization,
                    range,
                    explanation,
                    local_type.as_ref().and_then(local_list_element),
                );
            }
            if let Some(telos_ast::ast::SequencePatternRest::Capture { pattern: rest, .. }) = rest {
                let rest_knowledge = match sequence_types {
                    Some((_, rest_ty)) => fact.knowledge.derive_known_type(rest_ty, EvidenceOrigin::PatternDecomposition),
                    None => list_origin
                        .map(|origin| crate::checker::composition::decompose_list_rest(ctx.store, &fact.knowledge, origin))
                        .unwrap_or_else(|| fact.knowledge.clone()),
                };
                // Only a List subject shares its local shape with the fresh rest.
                let rest_local_type = if rest_knowledge.ty() == fact.knowledge.ty() {
                    local_type.clone()
                } else {
                    None
                };
                let _ = bind_declaration_pattern(
                    ctx,
                    rest,
                    ValueSemanticFact::new(rest_knowledge),
                    None,
                    causal_invalidity,
                    mutable,
                    phase,
                    initialization,
                    range,
                    explanation,
                    rest_local_type,
                );
            }
        }
        Pattern::Record { entries, rest, .. } => {
            let source_row = fact.knowledge.ty().and_then(|source| match ctx.store.get(source) {
                crate::types::store::TypeData::Record(row_id) => Some(ctx.store.record_row(*row_id).clone()),
                _ => None,
            });
            for entry in entries {
                let field_knowledge = source_row
                    .as_ref()
                    .and_then(|row| entry.label().and_then(|label| row.find_field(&crate::field_key::FieldKey::symbol(label))))
                    .map(|field_ty| fact.knowledge.derive_known_type(field_ty, EvidenceOrigin::PatternDecomposition))
                    .unwrap_or_else(|| match &fact.knowledge {
                        TypeKnowledge::Unknown(reason) => TypeKnowledge::Unknown(reason.clone()),
                        TypeKnowledge::Dynamic(reason) => TypeKnowledge::Dynamic(reason.clone()),
                        TypeKnowledge::Known(_) => TypeKnowledge::Unknown(UnknownReason::UncheckedExpression),
                    });
                let _ = bind_declaration_pattern(
                    ctx,
                    &entry.pattern,
                    ValueSemanticFact::new(field_knowledge),
                    None,
                    causal_invalidity,
                    mutable,
                    phase,
                    initialization,
                    range,
                    explanation,
                    None,
                );
            }
            if let Some(telos_ast::ast::RecordPatternRest::Capture { pattern: rest_pattern, .. }) = rest {
                let rest_knowledge = if let Some(row) = source_row {
                    let remainder_fields = row
                        .fields
                        .into_iter()
                        .filter(|field| {
                            !entries
                                .iter()
                                .any(|entry| entry.label().is_some_and(|label| field.key == crate::field_key::FieldKey::symbol(label)))
                        })
                        .collect();
                    match ctx.store.record_row_checked(remainder_fields, row.tail) {
                        Ok(row_id) => {
                            let rest_ty = ctx
                                .store
                                .intern_with_kind(crate::types::store::TypeData::Record(row_id), crate::types::id::KindId::TYPE);
                            fact.knowledge.derive_known_type(rest_ty, EvidenceOrigin::PatternDecomposition)
                        }
                        Err(_) => TypeKnowledge::Unknown(UnknownReason::UncheckedExpression),
                    }
                } else {
                    TypeKnowledge::Unknown(UnknownReason::UncheckedExpression)
                };
                let _ = bind_declaration_pattern(
                    ctx,
                    rest_pattern,
                    ValueSemanticFact::new(rest_knowledge),
                    None,
                    causal_invalidity,
                    mutable,
                    phase,
                    initialization,
                    range,
                    explanation,
                    None,
                );
            }
        }
        _ => {}
    }
    None
}

fn local_list_element(local_type: &LocalType) -> Option<LocalType> {
    match local_type {
        LocalType::Applied { arguments, .. } => arguments.first().cloned(),
        _ => None,
    }
}

fn validate_declaration_pattern(ctx: &mut CheckingContext<'_>, pattern: &Pattern) {
    match pattern {
        Pattern::Char { range, .. } => {
            ctx.emit_diagnostic(crate::diagnostic::SemanticDiagnostic::error_in(
                ctx.current_module.clone(),
                crate::diagnostic::DiagnosticCode::DeclarationPatternRefutable,
                "character literal patterns are refutable and cannot be used in declaration destructuring",
                *range,
            ));
        }
        Pattern::TypeTest { range, .. } => {
            ctx.emit_diagnostic(crate::diagnostic::SemanticDiagnostic::error_in(
                ctx.current_module.clone(),
                crate::diagnostic::DiagnosticCode::DeclarationPatternRefutable,
                "type-test patterns are refutable and cannot be used in declaration destructuring",
                *range,
            ));
        }
        Pattern::Tuple {
            positionals,
            positional_rest,
            labeled,
            labeled_rest,
            complete_rest,
            ..
        } => {
            for child in positionals {
                validate_declaration_pattern(ctx, child);
            }
            if let Some(telos_ast::ast::TuplePatternRest::Capture { pattern, .. }) = positional_rest {
                validate_declaration_pattern(ctx, pattern);
            }
            for entry in labeled {
                validate_declaration_pattern(ctx, &entry.pattern);
            }
            if let Some(telos_ast::ast::TuplePatternRest::Capture { pattern, .. }) = labeled_rest {
                validate_declaration_pattern(ctx, pattern);
            }
            if let Some(telos_ast::ast::TuplePatternRest::Capture { pattern, .. }) = complete_rest {
                validate_declaration_pattern(ctx, pattern);
            }
        }
        Pattern::List { elements, rest, .. } => {
            for element in elements {
                validate_declaration_pattern(ctx, element);
            }
            if let Some(telos_ast::ast::SequencePatternRest::Capture { pattern, .. }) = rest {
                validate_declaration_pattern(ctx, pattern);
            }
        }
        Pattern::Record { entries, rest, .. } => {
            for entry in entries {
                validate_declaration_pattern(ctx, &entry.pattern);
            }
            if let Some(telos_ast::ast::RecordPatternRest::Capture { pattern, .. }) = rest {
                validate_declaration_pattern(ctx, pattern);
            }
        }
        Pattern::Or { range, .. } => {
            ctx.emit_diagnostic(crate::diagnostic::SemanticDiagnostic::error_in(
                ctx.current_module.clone(),
                crate::diagnostic::DiagnosticCode::DeclarationPatternRefutable,
                "or-patterns are refutable and cannot be used in declaration destructuring",
                *range,
            ));
        }
        Pattern::QualifiedProduct { range, .. } => {
            ctx.emit_diagnostic(crate::diagnostic::SemanticDiagnostic::error_in(
                ctx.current_module.clone(),
                crate::diagnostic::DiagnosticCode::DeclarationPatternRefutable,
                "nominal product declaration pattern requires checked irrefutability",
                *range,
            ));
        }
        Pattern::Variant(variant) => {
            ctx.emit_diagnostic(crate::diagnostic::SemanticDiagnostic::error_in(
                ctx.current_module.clone(),
                crate::diagnostic::DiagnosticCode::DeclarationPatternRefutable,
                "variant patterns are refutable and cannot be used in declaration destructuring",
                variant.range,
            ));
        }
        Pattern::Map { range, .. } => {
            ctx.emit_diagnostic(crate::diagnostic::SemanticDiagnostic::error_in(
                ctx.current_module.clone(),
                crate::diagnostic::DiagnosticCode::DeclarationPatternRefutable,
                "map patterns are refutable and cannot be used in declaration destructuring",
                *range,
            ));
        }
        Pattern::Bool { range, .. }
        | Pattern::Int { range, .. }
        | Pattern::String { range, .. }
        | Pattern::Symbol { range, .. }
        | Pattern::Selector { range, .. }
        | Pattern::Range { range, .. } => {
            ctx.emit_diagnostic(crate::diagnostic::SemanticDiagnostic::error_in(
                ctx.current_module.clone(),
                crate::diagnostic::DiagnosticCode::DeclarationPatternRefutable,
                "literal and range patterns are refutable and cannot be used in declaration destructuring",
                *range,
            ));
        }
        Pattern::Name { .. } | Pattern::Wildcard { .. } => {}
    }
}

/// Borrowed parts of a `let` binding. The statement form (`Statement::Let`)
/// and the head of a `let P [: T] = E then E` expression both check through
/// [`check_let_binding`], so pattern contracts and redeclaration rules stay
/// identical for both spellings.
#[derive(Clone, Copy)]
pub(crate) struct LetBindingParts<'a> {
    /// Immutable, mutable, or static-constant binding kind.
    pub kind: BindingKind,
    /// The bound name or destructuring pattern.
    pub pattern: &'a Pattern,
    /// Optional type annotation attached to the pattern.
    pub annotation: Option<&'a TypeAnnotation>,
    /// The initializer, absent for an uninitialized `let mut`.
    pub value: Option<&'a Expr>,
    /// The source range of the binding head.
    pub range: SourceRange,
}

impl<'a> From<&'a LetBinding> for LetBindingParts<'a> {
    fn from(binding: &'a LetBinding) -> Self {
        Self {
            kind: binding.kind,
            pattern: &binding.pattern,
            annotation: binding.annotation.as_ref(),
            value: binding.value.as_ref(),
            range: binding.range,
        }
    }
}

fn checked_case_result_binding(
    ctx: &CheckingContext<'_>,
    binding: LetBindingParts<'_>,
    binding_id: crate::identity::BindingId,
    initialization: crate::checker::flow::InitializationState,
    bound_knowledge: &TypeKnowledge,
    initializer: &TypedExpression,
    causal_invalidity: CausalInvalidity,
) -> Option<crate::checker::analysis::CheckedCaseResultBinding> {
    use crate::types::rigid::LocalType;

    if binding.kind != BindingKind::Let
        || binding.kind.phase() != telos_ast::ast::BindingPhase::Runtime
        || !matches!(binding.pattern, Pattern::Name { .. })
        || initialization != crate::checker::flow::InitializationState::DefinitelyInitialized
        || !initializer.status.is_ready()
        || initializer.causal_invalidity != CausalInvalidity::Clean
        || causal_invalidity != CausalInvalidity::Clean
    {
        return None;
    }

    let producer = initializer.expression_id?;
    let (match_expression, arm_index, case) = ctx.active_case_witness.as_ref()?.transfer_subject(ctx.closure_capture_depth())?;
    if match_expression.owner != producer.owner {
        return None;
    }

    let TypeData::Parameter(constructor_parameter) = ctx.store.get(bound_knowledge.ty()?) else {
        return None;
    };
    let rigid = case.rigid_for(*constructor_parameter)?;
    if initializer.local_type.as_ref() != Some(&LocalType::Rigid(rigid)) {
        return None;
    }

    let producer_analysis = ctx.expressions.get(&producer)?;
    if !producer_analysis.status.is_ready() || producer_analysis.causal_invalidity != CausalInvalidity::Clean {
        return None;
    }
    let transfer = producer_analysis.checked_case_call_transfer.as_ref()?;
    if transfer.match_expression != match_expression
        || transfer.arm_index != arm_index
        || transfer.variant != case.variant
        || transfer.constructor_parameter != *constructor_parameter
    {
        return None;
    }

    Some(crate::checker::analysis::CheckedCaseResultBinding {
        binding: binding_id,
        producer,
        match_expression,
        arm_index,
        variant: case.variant.clone(),
        constructor_parameter: *constructor_parameter,
    })
}

/// Checks a `let` binding: its initializer, annotation contract, and the
/// declaration of its pattern in the current lexical scope.
pub(crate) fn check_let_binding(ctx: &mut CheckingContext<'_>, binding: LetBindingParts<'_>) {
    // `const` initializers are checked in the static phase. Keep that
    // phase visible to nested expression synthesis so phase-owned
    // defaults (including bare sequence literals) agree with the
    // canonical static-constant product. Runtime `let` bindings keep
    // the caller's phase, which also preserves static-definition
    // locals checked within an already-static body.
    let previous_phase = ctx.phase;
    if matches!(binding.kind, BindingKind::Const) {
        ctx.phase = super::context::EvaluationPhase::Static;
    }

    // A module static-constant owner forms annotations containing
    // computed Record keys only after its selected constants have
    // reduced. Resolving such an annotation in this generic pass
    // would create a competing literal-only interpretation before the
    // owner can supply its checked projection facts.
    let defer_computed_record_key_annotation = matches!(binding.kind, BindingKind::Const)
        && binding
            .annotation
            .as_ref()
            .is_some_and(|annotation| !crate::static_key::type_record_key_expressions(annotation, 0).is_empty());

    let resolver = ctx.resolver.clone();
    let (elaboration, mut annotation_invalidity) = if !defer_computed_record_key_annotation {
        if let Some(annotation) = binding.annotation.as_ref() {
            ctx.elaborate_type_annotation(&resolver, annotation)
        } else {
            (None, crate::checker::causal::CausalInvalidity::Clean)
        }
    } else {
        (None, crate::checker::causal::CausalInvalidity::Clean)
    };

    let expected_init = match &elaboration {
        Some(crate::checker::annotation_elaboration::AnnotationElaboration::Canonical(ty)) => {
            ExpectedType::proper_from(*ty, ExpectationOrigin::DeclarationContract)
        }
        Some(crate::checker::annotation_elaboration::AnnotationElaboration::Inference { context, term, .. }) => {
            ExpectedType::inference_from(*context, term.clone(), ExpectationOrigin::DeclarationContract)
        }
        None => ExpectedType::None,
    };

    let (mut val_typed, init_state) = if let Some(expr) = &binding.value {
        let case_result_initializer = matches!(binding.kind, BindingKind::Let)
            && matches!(binding.pattern, Pattern::Name { .. })
            && ctx
                .active_case_witness
                .as_ref()
                .is_some_and(|case| case.transfer_subject(ctx.closure_capture_depth()).is_some());
        let val_typed = if case_result_initializer {
            ctx.with_case_call_transfer_context(
                super::expression::CaseCallTransferContext::ImmutableBindingInitializer { root_expression: None },
                |ctx| analyze_expression(ctx, expr, &expected_init),
            )
        } else {
            analyze_expression(ctx, expr, &expected_init)
        };
        (val_typed, crate::checker::flow::InitializationState::DefinitelyInitialized)
    } else {
        if binding.kind.requires_initializer() || !matches!(binding.pattern, Pattern::Name { .. }) {
            let message = if matches!(binding.pattern, Pattern::Name { .. }) {
                match binding.kind {
                    BindingKind::Const => "const binding requires an initializer",
                    BindingKind::Let => "let binding requires an initializer",
                    BindingKind::LetMut => "uninitialized binding requires an initializer",
                }
            } else {
                "a destructuring let/const pattern requires an initializer to unpack"
            };
            ctx.emit_diagnostic(SemanticDiagnostic::error_in(
                ctx.current_module.clone(),
                DiagnosticCode::ConstWithoutInitializer,
                message,
                binding.range,
            ));
        }
        (
            TypedExpression::unknown(UnknownReason::MissingInitializer),
            crate::checker::flow::InitializationState::Uninitialized,
        )
    };
    ctx.phase = previous_phase;

    let annotation_owner = match &elaboration {
        Some(crate::checker::annotation_elaboration::AnnotationElaboration::Inference { context, frame, .. }) => {
            Some(super::sequence_publication::PublicationOwner(*context, *frame))
        }
        _ => None,
    };
    let declared_k = match elaboration {
        Some(crate::checker::annotation_elaboration::AnnotationElaboration::Canonical(ty)) => {
            Some(TypeKnowledge::established(ty, EvidenceOrigin::ContextualDerivation))
        }
        Some(crate::checker::annotation_elaboration::AnnotationElaboration::Inference { context, frame, term, holes }) => {
            let outcome = if let Some(session) = ctx.inference_session(context) {
                ctx.solve_inference_in_frame(&mut session.borrow_mut(), frame)
            } else {
                crate::checker::inference::InferenceOutcome::Cancelled
            };

            let solved_ty = if outcome.is_solved() {
                if let Some(session) = ctx.inference_session(context) {
                    session.borrow().materialize(&term, ctx.store).ok()
                } else {
                    None
                }
            } else {
                None
            };

            if let Some(ty) = solved_ty {
                Some(TypeKnowledge::established(ty, EvidenceOrigin::ContextualDerivation))
            } else {
                for hole in holes.iter() {
                    let diag_code = match &outcome {
                        crate::checker::inference::InferenceOutcome::Conflicting(_) => DiagnosticCode::GenericInferenceConflict,
                        _ => DiagnosticCode::GenericInferenceUnderconstrained,
                    };
                    let msg = match &outcome {
                        crate::checker::inference::InferenceOutcome::Conflicting(_) => "conflicting type constraints for inference hole `_`".to_string(),
                        _ => "inference hole `_` could not be solved; insufficient type evidence from initializer".to_string(),
                    };
                    ctx.emit_diagnostic(SemanticDiagnostic::error_in(ctx.current_module.clone(), diag_code, msg, hole.range));
                }
                let cause = ctx.alloc_diagnostic_cause();
                annotation_invalidity = annotation_invalidity.join(crate::checker::causal::CausalInvalidity::One(cause));
                None
            }
        }
        None => None,
    };

    // The expression's raw class-object classifier retains class-side dispatch
    // identity, not the bound of a saturated type value. Only its checked,
    // proper applied denotation can establish a refined carrier contract.
    let applied_denotation = match (val_typed.knowledge.ty(), val_typed.denotation.as_ref()) {
        (Some(classifier), Some(crate::types::denotation::SemanticDenotation::TypeForm(form)))
            if matches!(val_typed.status, AnalysisStatus::Ready)
                && ctx.store.is_proper_type(*form)
                && matches!(ctx.store.get(*form), crate::types::TypeData::Applied { .. })
                && matches!(ctx.store.get(classifier), crate::types::TypeData::ClassObject { declaration }
                    if ctx.store.nominal_origin_declaration(*form) == Some(declaration)) =>
        {
            Some(*form)
        }
        _ => None,
    };
    let applied_carrier = applied_denotation.and_then(|form| {
        let builtins = crate::typing_builtins::TypingBuiltins::shared()?;
        let origin = ctx.declaration_info(&builtins.subtype_of)?.form;
        ctx.store.apply_type_form(origin, &[form]).ok()
    });
    let initializer_knowledge = match applied_carrier {
        Some(carrier) => val_typed.knowledge.clone().map_type(|_| carrier),
        None if binding.annotation.is_none() && val_typed.fresh_exact_case => val_typed
            .knowledge
            .clone()
            .map_type(|ty| super::typed_expr::widen_exact_case_type(ctx.store, ty)),
        None => val_typed.knowledge.clone(),
    };
    let contract = if let Some(declared_k) = declared_k.as_ref().and_then(TypeKnowledge::ty) {
        Some(BindingContract {
            ty: declared_k,
            origin: BindingContractOrigin::SourceAnnotation,
            source: binding.annotation.as_ref().map(|annotation| annotation.range),
        })
    } else if binding.annotation.is_none() {
        initializer_knowledge.ty().map(|ty| BindingContract {
            ty,
            origin: BindingContractOrigin::InferredInitializer,
            source: binding.value.as_ref().map(|value| value.range()),
        })
    } else {
        None
    };
    let relation = match contract.as_ref() {
        Some(contract)
            if applied_denotation.is_some()
                && matches!(
                    crate::types::classifier::type_value_carrier(ctx.store, contract.ty),
                    Some(crate::types::classifier::TypeValueCarrier::SubtypeOf(_))
                ) =>
        {
            let Some(crate::types::classifier::TypeValueCarrier::SubtypeOf(bound)) = crate::types::classifier::type_value_carrier(ctx.store, contract.ty)
            else {
                unreachable!()
            };
            ctx.check_subtype_with_generic_evidence(applied_denotation.unwrap(), bound)
        }
        None => RelationOutcome::proven(()),
        Some(contract) => match &initializer_knowledge {
            TypeKnowledge::Unknown(reason)
                if matches!(contract.origin, BindingContractOrigin::SourceAnnotation)
                    && reason.contract_assumption_eligibility() == ContractAssumptionEligibility::MaySupplyAssumption =>
            {
                RelationOutcome::proven(())
            }
            TypeKnowledge::Unknown(reason) => RelationOutcome::Blocked(crate::types::outcome::BlockReason::UnknownType(reason.clone())),
            TypeKnowledge::Dynamic(_) => RelationOutcome::DynamicBoundary(DynamicBoundaryObligation {
                reason: "binding contract crosses dynamic boundary".into(),
            }),
            TypeKnowledge::Known(_) => ctx.check_knowledge_against_type(&initializer_knowledge, contract.ty),
        },
    };
    if let (Some(contract), Some(value)) = (contract.as_ref(), binding.value.as_ref()) {
        ctx.record_proven_existential_coercion(&relation, &initializer_knowledge, contract.ty, value.range());
    }
    let relation_explanation = contract.as_ref().map(|contract| {
        let parents = val_typed.expression_id.and_then(|id| ctx.explanation_for_expression(id)).into_iter().collect();
        ctx.record_type_relation_with_parents(&initializer_knowledge, contract.ty, &relation, binding.range, parents)
    });
    let reconciliation = reconcile_binding_relation(contract.as_ref(), &initializer_knowledge, relation.clone());
    let contract_proven = relation.is_proven();
    let mut causal_invalidity = val_typed.causal_invalidity.join(annotation_invalidity);
    if matches!(reconciliation.consistency, crate::checker::binding::BindingConsistency::Refuted { .. }) {
        let mut diag = SemanticDiagnostic::error_in(
            ctx.current_module.clone(),
            DiagnosticCode::BindingInitializerMismatch,
            "initializer expression is not assignable to declared type",
            binding.range,
        );
        if let Some(ann) = &binding.annotation {
            diag = diag.with_label(ann.range, "declared type");
        }
        if let Some(val) = &binding.value {
            diag = diag.with_label(val.range(), "inferred type");
        }
        if binding.annotation.is_some()
            && let Some(contract) = contract.as_ref()
        {
            diag = diag.with_guidance(crate::diagnostic::DiagnosticGuidance::SupplyAssignableValue { expected: contract.ty });
        }
        if let (Some(expected), TypeKnowledge::Known(actual)) = (contract.as_ref().map(|contract| contract.ty), &initializer_knowledge) {
            let expected_is_canonical_map = ctx
                .store
                .applied_nominal_static_parts(expected)
                .is_some_and(|(declaration, arguments)| declaration == ctx.core_ids.map && arguments.len() == 2);
            if expected_is_canonical_map && matches!(ctx.store.get(actual.ty()), TypeData::Record(_)) {
                diag = diag.with_help("use `Map { ... }` for runtime-keyed associations; `{ ... }` constructs a structural Record");
            }
        }
        if let (Some(callable), Some(explanation)) = (ctx.current_callable.clone(), relation_explanation) {
            diag = diag.with_explanation(crate::diagnostic::ExplanationRef::new(callable, explanation));
        }
        if let (Some(annotation), TypeKnowledge::Known(evidence)) = (&binding.annotation, &initializer_knowledge) {
            if evidence.status() == crate::types::evidence::EvidenceStatus::Established {
                diag = diag.with_guidance(crate::diagnostic::DiagnosticGuidance::ChangeAnnotation {
                    range: annotation.range,
                    ty: evidence.ty(),
                });
            }
        }
        let cause = ctx.emit_diagnostic(diag).expect("error diagnostic has cause");
        val_typed.invalidate(cause);
        causal_invalidity = val_typed.causal_invalidity.join(annotation_invalidity);
    } else {
        if !matches!(val_typed.status, AnalysisStatus::Invalid(_)) {
            val_typed.status = match relation {
                RelationOutcome::Blocked(reason) => AnalysisStatus::Blocked(reason),
                RelationOutcome::Cancelled => AnalysisStatus::Cancelled,
                RelationOutcome::BudgetExceeded(report) => AnalysisStatus::BudgetExceeded(report),
                RelationOutcome::InternalFailure(message) => AnalysisStatus::InternalFailure(ctx.publish_analysis_incident(message)),
                RelationOutcome::DynamicBoundary(_) => AnalysisStatus::DynamicBoundary(DynamicReason::RuntimeReflection),
                _ => val_typed.status.clone(),
            };
        }
    }
    ctx.sync_expression_outcome(&val_typed);
    if let Some(owner) = annotation_owner {
        if declared_k.is_some() && val_typed.status.allows_sequence_publication() && matches!(causal_invalidity, CausalInvalidity::Clean) {
            if let Err(status) = ctx.accept_sequence_owner(owner) {
                val_typed.fail_publication(status);
                ctx.sync_expression_outcome(&val_typed);
            }
        } else {
            ctx.reject_sequence_owner(owner);
        }
        ctx.pop_inference_frame(owner.0, owner.1);
        ctx.finish_inference_context(owner.0);
    }

    let bound_knowledge = if let Some(contract) = contract.as_ref() {
        if matches!(ctx.store.get(contract.ty), crate::types::store::TypeData::Existential { .. }) {
            TypeKnowledge::assumed(contract.ty, EvidenceOrigin::DeveloperAnnotation)
        } else {
            reconciliation.current
        }
    } else {
        reconciliation.current
    };
    let final_bound_knowledge = bound_knowledge.clone();
    // Ordinary bindings hold the reified value, not its class dispatch
    // origin. Keep explicit carrier bounds rather than leaking a narrower
    // initializer bound through a declared (possibly mutable) contract.
    let carrier_contract = contract.as_ref().filter(|contract| {
        contract_proven
            && applied_carrier.is_some()
            && matches!(
                crate::types::classifier::type_value_carrier(ctx.store, contract.ty),
                Some(crate::types::classifier::TypeValueCarrier::SubtypeOf(_) | crate::types::classifier::TypeValueCarrier::Form(crate::types::KindId::TYPE))
            )
    });
    let (bound_knowledge, binding_denotation) = match carrier_contract {
        Some(contract) => (bound_knowledge.map_type(|_| contract.ty), None),
        None if contract_proven && applied_carrier.is_some() => (bound_knowledge, None),
        None => (bound_knowledge, val_typed.denotation.clone()),
    };
    if let Some((mut pattern, mut bindings)) = super::pattern::resolve_declaration_product(ctx, binding.pattern, &bound_knowledge, val_typed.local_type.clone())
    {
        // A rejected pattern never falls through to anonymous destructuring.
        if matches!(pattern, crate::match_semantics::PatternResolution::Wildcard) && bindings.is_empty() {
            return;
        }
        let mut replacements = std::collections::BTreeMap::new();
        for field in &mut bindings {
            let result = ctx.declare_binding(BindingSeed {
                parameter: None,
                name: field.name.to_string(),
                range: field.source,
                contract: None,
                current: field.knowledge.clone(),
                denotation: None,
                causal_invalidity,
                mutable: binding.kind.is_mutable(),
                initialization: init_state,
            });
            let id = match result {
                super::binding::BindingDeclarationResult::Inserted(id) => {
                    ctx.record_binding_phase(id, binding.kind.phase());
                    id
                }
                super::binding::BindingDeclarationResult::Redeclared(id) => id,
            };
            if let Some(local_type) = field.local_type.clone() {
                ctx.set_local_binding_type(id, local_type);
            }
            field.binding = id;
            replacements.insert(field.name.to_string(), (id, field.knowledge.clone()));
        }
        super::pattern::remap_pattern_bindings(&mut pattern, &replacements);
        ctx.record_pattern_site_resolution(crate::match_semantics::PatternSiteResolution {
            kind: crate::match_semantics::PatternSiteKind::Declaration,
            range: binding.pattern.range(),
            subject: bound_knowledge,
            pattern,
            bindings: bindings.into_boxed_slice(),
            proof: crate::match_semantics::BranchProofEnvironment::default(),
            usefulness: crate::match_semantics::PatternUsefulness::Useful,
            dynamic_checked_boundary: false,
            negative_refinement: None,
        });
        return;
    }
    validate_declaration_pattern(ctx, binding.pattern);
    let inserted_binding = bind_declaration_pattern(
        ctx,
        binding.pattern,
        ValueSemanticFact {
            knowledge: bound_knowledge,
            denotation: binding_denotation,
        },
        contract,
        causal_invalidity,
        binding.kind.is_mutable(),
        binding.kind.phase(),
        init_state,
        binding.range,
        val_typed.expression_id.and_then(|id| ctx.explanation_for_expression(id)),
        val_typed.local_type.clone(),
    );
    // Stage only a simple immutable alias of an actual immutable formal.
    // Arbitrary expressions, patterns, mutable storage and nested closure
    // activation do not establish this producer profile.
    if let Some(id) = inserted_binding
        && matches!(binding.kind, BindingKind::Let)
        && matches!(binding.pattern, Pattern::Name { .. })
        && matches!(binding.value, Some(Expr::Var { .. }))
        && ctx.closure_capture_depth() == 0
        && val_typed.status.is_ready()
        && causal_invalidity == CausalInvalidity::Clean
        && let Some(initializer) = val_typed.expression_id
        && let Some(source) = ctx.expressions.get(&initializer)
        && let Some(parameter) = source.binding_read.and_then(|id| ctx.flow.bindings.get(&id))
        && !parameter.mutable
        && parameter.parameter.as_ref().is_some_and(|p| ctx.current_callable.as_ref() == Some(&p.callable))
        && source.knowledge.ty().is_some()
        && source.knowledge.ty() == parameter.declared_type()
        && source.knowledge.ty() == final_bound_knowledge.ty()
    {
        ctx.checked_pack_local_aliases.insert(id, initializer);
    }
    if let Some(binding_id) = inserted_binding
        && let Some(relation) = checked_case_result_binding(ctx, binding, binding_id, init_state, &final_bound_knowledge, &val_typed, causal_invalidity)
    {
        ctx.publish_checked_case_result_binding(relation);
    }
}
