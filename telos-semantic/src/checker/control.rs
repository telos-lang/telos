//! Control-flow outcomes and executable region analysis.

use crate::checker::causal::CausalInvalidity;
use crate::checker::context::CheckingContext;
use crate::checker::expected::ExpectedType;
use crate::checker::expression::analyze_expression;
use crate::checker::flow::FlowState;
use crate::checker::statement::check_statement;
use crate::checker::typed_expr::TypedExpression;
use crate::diagnostic::{DiagnosticCode, SemanticDiagnostic};
use crate::types::evidence::{EvidenceOrigin, EvidenceStatus, TypeKnowledge, join_type_knowledge};
use telos_ast::ast::{Expr, Statement};
use telos_common::range::SourceRange;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum StatementControl {
    FallsThrough,
    Return,
    Throw,
    Break,
    Continue,
}

impl StatementControl {
    pub const fn is_abrupt(self) -> bool {
        !matches!(self, Self::FallsThrough)
    }
}

#[derive(Clone, Debug)]
pub(crate) struct ExecutableRegionResult {
    /// Present only when the region has a reachable normal completion.
    pub value: Option<TypedExpression>,
    /// Current region flow after execution. Unreachable for abrupt-only completion.
    pub flow: FlowState,
    pub causal_invalidity: CausalInvalidity,
}

impl ExecutableRegionResult {
    pub fn completes_normally(&self) -> bool {
        self.value.is_some() && self.flow.is_reachable()
    }
}

pub(crate) fn analyze_executable_region(
    ctx: &mut CheckingContext<'_>,
    statements: &[Statement],
    range: SourceRange,
    expected: &ExpectedType,
) -> ExecutableRegionResult {
    let cache_key = if ctx.is_flow_probe && ctx.flow.is_reachable() && range.end > range.start && matches!(expected, ExpectedType::None) {
        let input_key = ctx.flow.fixpoint_key();
        let rigids_len = ctx.rigids.len();
        let constraints_len = ctx.active_local_constraints.len();
        let scopes_len = ctx.scopes.len();
        let has_loop_frame = !ctx.loop_frames.is_empty();
        if let Some(hit) = ctx.probe_block_cache.borrow().get(&range).and_then(|entries| {
            entries.iter().find(|entry| {
                entry.rigids_len == rigids_len
                    && entry.constraints_len == constraints_len
                    && entry.scopes_len == scopes_len
                    && entry.has_loop_frame == has_loop_frame
                    && entry.input_key == input_key
            }).cloned()
        }) {
            #[cfg(feature = "perf-observability")]
            telos_observability::PerfContext::current_thread().record_counter(telos_observability::PerfCounter::FlowProbeTransferHits, 1);
            ctx.flow = hit.exit_flow;
            if let Some(frame) = ctx.loop_frames.last_mut() {
                frame.continues.extend(hit.added_continues);
                frame.breaks.extend(hit.added_breaks);
            }
            return hit.result;
        }
        #[cfg(feature = "perf-observability")]
        telos_observability::PerfContext::current_thread().record_counter(telos_observability::PerfCounter::FlowProbeTransferMisses, 1);
        let (continues_start, breaks_start) = ctx
            .loop_frames
            .last()
            .map_or((0, 0), |frame| (frame.continues.len(), frame.breaks.len()));
        Some((input_key, rigids_len, constraints_len, scopes_len, has_loop_frame, continues_start, breaks_start))
    } else {
        None
    };

    let result = analyze_executable_region_with_prelude(ctx, statements, range, expected, |_| {});

    if let Some((input_key, rigids_len, constraints_len, scopes_len, has_loop_frame, continues_start, breaks_start)) = cache_key
        && ctx.terminal_status.is_none()
        && matches!(ctx.control_terminal, super::analysis::AnalysisControlTerminal::None)
        && ctx.static_iteration_products.is_empty()
    {
        let (added_continues, added_breaks) = ctx.loop_frames.last().map_or_else(
            || (Vec::new(), Vec::new()),
            |frame| {
                (
                    frame.continues.get(continues_start..).unwrap_or(&[]).to_vec(),
                    frame.breaks.get(breaks_start..).unwrap_or(&[]).to_vec(),
                )
            },
        );
        let mut cache = ctx.probe_block_cache.borrow_mut();
        let entries = cache.entry(range).or_default();
        if entries.len() < 16 {
            entries.push(super::context::ProbeBlockCacheEntry {
                input_key,
                rigids_len,
                constraints_len,
                scopes_len,
                has_loop_frame,
                exit_flow: ctx.flow.clone(),
                result: result.clone(),
                added_continues,
                added_breaks,
            });
        }
    }

    result
}

pub(crate) fn analyze_executable_region_with_prelude(
    ctx: &mut CheckingContext<'_>,
    statements: &[Statement],
    range: SourceRange,
    expected: &ExpectedType,
    prelude: impl FnOnce(&mut CheckingContext<'_>),
) -> ExecutableRegionResult {
    ctx.push_scope();
    prelude(ctx);

    let mut last = None;
    let mut causal = CausalInvalidity::Clean;

    for (index, statement) in statements.iter().enumerate() {
        if !ctx.flow.is_reachable() {
            ctx.record_statements_skipped_as_unreachable(&statements[index..]);
            break;
        }
        ctx.record_statement_reached(statement);

        let is_tail = index + 1 == statements.len();
        match statement {
            Statement::Expr { expr, .. } if is_tail => {
                let typed = analyze_expression(ctx, expr, expected);
                causal = causal.join(typed.causal_invalidity);
                if ctx.flow.is_reachable() && typed.knowledge.ty() != Some(ctx.store.never()) {
                    last = Some(typed);
                }
            }
            _ => {
                let control = check_statement(ctx, statement);
                if control.is_abrupt() || !ctx.flow.is_reachable() {
                    last = None;
                    ctx.record_statements_skipped_as_unreachable(&statements[index + 1..]);
                    break;
                }
                if is_tail {
                    last = Some(TypedExpression::established(ctx.store.unit(), EvidenceOrigin::Flow, range));
                }
            }
        }
    }

    if statements.is_empty() && ctx.flow.is_reachable() {
        last = Some(TypedExpression::established(ctx.store.unit(), EvidenceOrigin::Flow, range));
    }

    let flow = ctx.flow.clone();
    ctx.pop_scope();
    ExecutableRegionResult {
        value: last.filter(|_| flow.is_reachable()),
        flow,
        causal_invalidity: causal,
    }
}

/// Analyzes a conditional or loop branch: a lexical block is an executable
/// region, and any other expression is its single tail value.
///
/// Both forms apply the same tail rules: the value is kept only when the
/// branch is reachable and does not produce `Never`. This is the one path
/// that gives brace-less `then E` / `else E` bodies the same semantics as a
/// braced block whose tail is `E`.
pub(crate) fn analyze_branch_with_prelude(
    ctx: &mut CheckingContext<'_>,
    branch: &Expr,
    expected: &ExpectedType,
    prelude: impl FnOnce(&mut CheckingContext<'_>),
) -> ExecutableRegionResult {
    if let Expr::LexicalBlock(block) = branch {
        return analyze_executable_region_with_prelude(ctx, &block.body, block.range, expected, prelude);
    }

    ctx.push_scope();
    prelude(ctx);
    let mut value = None;
    let mut causal = CausalInvalidity::Clean;
    if ctx.flow.is_reachable() {
        ctx.record_expression_reached(branch);
        let typed = analyze_expression(ctx, branch, expected);
        causal = causal.join(typed.causal_invalidity);
        if ctx.flow.is_reachable() && typed.knowledge.ty() != Some(ctx.store.never()) {
            value = Some(typed);
        }
    } else {
        ctx.record_expression_skipped_as_unreachable(branch);
    }
    let flow = ctx.flow.clone();
    ctx.pop_scope();
    ExecutableRegionResult {
        value: value.filter(|_| flow.is_reachable()),
        flow,
        causal_invalidity: causal,
    }
}

/// [`analyze_branch_with_prelude`] without a prelude.
pub(crate) fn analyze_branch(ctx: &mut CheckingContext<'_>, branch: &Expr, expected: &ExpectedType) -> ExecutableRegionResult {
    analyze_branch_with_prelude(ctx, branch, expected, |_| {})
}

/// Turns a single region into an expression value by joining it with an
/// absent alternative. The result is the region's type and flow when it
/// completes normally, and `Never` with an unreachable flow otherwise.
pub(crate) fn join_single_region(
    ctx: &mut CheckingContext<'_>,
    region: &ExecutableRegionResult,
    expected: &ExpectedType,
    range: SourceRange,
) -> TypedExpression {
    let absent = ExecutableRegionResult {
        value: None,
        flow: FlowState::unreachable(),
        causal_invalidity: CausalInvalidity::Clean,
    };
    join_branch_results(ctx, CausalInvalidity::Clean, region, &absent, expected, range)
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum ConditionTruth {
    AlwaysTrue,
    AlwaysFalse,
    Unknown,
}

pub(crate) fn condition_truth(expr: &Expr) -> ConditionTruth {
    match expr {
        Expr::Boolean { value: true, .. } => ConditionTruth::AlwaysTrue,
        Expr::Boolean { value: false, .. } => ConditionTruth::AlwaysFalse,
        Expr::Unary(unary) if matches!(unary.op, telos_ast::ast::UnaryOp::Not) => match condition_truth(&unary.expr) {
            ConditionTruth::AlwaysTrue => ConditionTruth::AlwaysFalse,
            ConditionTruth::AlwaysFalse => ConditionTruth::AlwaysTrue,
            ConditionTruth::Unknown => ConditionTruth::Unknown,
        },
        _ => ConditionTruth::Unknown,
    }
}

#[allow(dead_code)]
#[derive(Clone, Debug)]
pub(crate) struct ConditionFlowSplit {
    pub condition: TypedExpression,
    pub when_true: FlowState,
    pub when_false: FlowState,
    pub causal_invalidity: CausalInvalidity,
}

#[allow(dead_code)]
pub(crate) fn analyze_condition_split(ctx: &mut CheckingContext<'_>, condition: &Expr) -> ConditionFlowSplit {
    let expected_bool = ctx
        .core_type(&ctx.core_ids.bool_.clone())
        .map(|ty| ExpectedType::proper_from(ty, crate::checker::expected::ExpectationOrigin::ExplicitCheck))
        .unwrap_or_default();

    let condition_typed = analyze_expression(ctx, condition, &expected_bool);
    analyze_condition_split_with_typed(ctx, condition, condition_typed)
}

pub(crate) fn analyze_condition_split_with_typed(ctx: &mut CheckingContext<'_>, condition: &Expr, condition_typed: TypedExpression) -> ConditionFlowSplit {
    let truth = condition_truth(condition);
    let before = ctx.flow.clone();

    diagnose_open_runtime_proof_conditions(ctx, condition);

    let when_true = match truth {
        ConditionTruth::AlwaysFalse => FlowState::unreachable(),
        _ => {
            ctx.flow = before.clone();
            if let Some(predicate) = crate::checker::flow::extract_trusted_predicate(ctx, condition, &condition_typed, true) {
                ctx.apply_flow_predicate(&predicate);
            }
            let proof_facts = crate::checker::flow::extract_flow_proof_facts(ctx, condition, true);
            ctx.flow.proofs.extend(&proof_facts);
            ctx.flow.clone()
        }
    };

    let when_false = match truth {
        ConditionTruth::AlwaysTrue => FlowState::unreachable(),
        _ => {
            ctx.flow = before.clone();
            if let Some(predicate) = crate::checker::flow::extract_trusted_predicate(ctx, condition, &condition_typed, false) {
                ctx.apply_flow_predicate(&predicate);
            }
            let proof_facts = crate::checker::flow::extract_flow_proof_facts(ctx, condition, false);
            ctx.flow.proofs.extend(&proof_facts);
            ctx.flow.clone()
        }
    };

    ctx.flow = before;

    ConditionFlowSplit {
        causal_invalidity: condition_typed.causal_invalidity,
        condition: condition_typed,
        when_true,
        when_false,
    }
}

pub(crate) fn diagnose_open_runtime_proof_conditions(ctx: &mut CheckingContext<'_>, condition: &Expr) {
    if ctx.phase != super::context::EvaluationPhase::Runtime {
        return;
    }
    for range in crate::checker::flow::open_proof_predicate_ranges(ctx, condition) {
        let already_reported = ctx
            .diagnostics
            .iter()
            .any(|diagnostic| diagnostic.code == crate::diagnostic::DiagnosticCode::ProofRefinementOpenRuntimeCondition && diagnostic.primary_range == range);
        if !already_reported {
            ctx.emit_diagnostic(crate::diagnostic::SemanticDiagnostic::error_in(
                ctx.current_module.clone(),
                crate::diagnostic::DiagnosticCode::ProofRefinementOpenRuntimeCondition,
                "an open proof-refining condition cannot be used in a runtime-lowered body",
                range,
            ));
        }
    }
}

/// Removes only the positive facts introduced by a loop's true condition
/// from an exit path. The false-condition path keeps its negative facts, and
/// facts that were already present on loop entry remain intact.
pub(crate) fn discard_loop_condition_positive_facts(exit: &mut FlowState, entry: &FlowState, condition_true_facts: &crate::proof_fact::ProofFactSet) {
    for fact in &condition_true_facts.positive {
        if !entry.proofs.positive.contains(fact) {
            exit.proofs.positive.remove(fact);
            exit.proofs.positive_origins.remove(fact);
        }
    }
}

pub(crate) struct BranchPairResult {
    pub typed: TypedExpression,
    #[allow(dead_code)]
    pub then_flow: FlowState,
    #[allow(dead_code)]
    pub else_flow: FlowState,
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn analyze_branch_pair(
    ctx: &mut CheckingContext<'_>,
    condition: &Expr,
    condition_typed: &TypedExpression,
    then_body: &[Statement],
    then_range: SourceRange,
    else_body: Option<(&[Statement], SourceRange)>,
    whole_range: SourceRange,
    expected: &ExpectedType,
) -> BranchPairResult {
    let split = analyze_condition_split_with_typed(ctx, condition, condition_typed.clone());

    // 1. Then branch
    let then_result = if split.when_true.is_reachable() {
        ctx.flow = split.when_true.clone();
        analyze_executable_region(ctx, then_body, then_range, expected)
    } else {
        ExecutableRegionResult {
            value: None,
            flow: FlowState::unreachable(),
            causal_invalidity: CausalInvalidity::Clean,
        }
    };
    let then_flow = ctx.flow.clone();

    // 2. Else branch
    let else_result = if split.when_false.is_reachable() {
        ctx.flow = split.when_false.clone();
        if let Some((else_stmts, else_range)) = else_body {
            analyze_executable_region(ctx, else_stmts, else_range, expected)
        } else {
            ExecutableRegionResult {
                value: Some(TypedExpression::established(ctx.store.unit(), EvidenceOrigin::Flow, whole_range)),
                flow: ctx.flow.clone(),
                causal_invalidity: CausalInvalidity::Clean,
            }
        }
    } else {
        ExecutableRegionResult {
            value: None,
            flow: FlowState::unreachable(),
            causal_invalidity: CausalInvalidity::Clean,
        }
    };
    let else_flow = ctx.flow.clone();

    let mut typed = join_branch_results(ctx, condition_typed.causal_invalidity, &then_result, &else_result, expected, whole_range);

    // The one-armed Bool conditional is an Option-producing primitive: the
    // taken branch is Some(value), while the absent branch is None. The
    // ordinary branch join above intentionally models an omitted branch as
    // Unit for control-flow purposes, so replace that intermediate union with
    // the canonical applied Option type before it reaches method dispatch.
    if else_body.is_none()
        && let Some(value_type) = then_result.value.as_ref().and_then(|value| value.knowledge.ty())
        && let Some(option_form) = ctx.core_type(&ctx.core_ids.option.clone())
        && let Ok(option_type) = ctx.store.apply_type_form(option_form, &[value_type])
    {
        typed.knowledge = TypeKnowledge::established(option_type, EvidenceOrigin::Flow);
    }

    BranchPairResult { typed, then_flow, else_flow }
}

/// The result kind of a checked static expression. A computed branch result
/// establishes a kind without inventing an exact denotation or a type union.
pub(crate) fn static_result_kind(ctx: &CheckingContext<'_>, value: &TypedExpression) -> Option<crate::types::id::KindId> {
    use crate::types::denotation::SemanticDenotation;
    use crate::types::store::TypeData;
    if !value.status.is_ready() || !matches!(value.causal_invalidity, CausalInvalidity::Clean) {
        return None;
    }
    if let Some(kind) = value.joined_static_kind {
        return Some(kind);
    }
    // Symbolic proper-type algebra does not necessarily have an exact
    // denotation yet (for example `A | B` or `A & B` in a generic static
    // definition), but exact semantic dispatch still certifies that the result
    // is a proper type form. Use CallableId-backed const-native authority;
    // never infer this from operator spelling.
    if value
        .callable
        .as_ref()
        .and_then(|callable| crate::const_native::ConstNativeRegistry::canonical().operation(callable))
        .is_some_and(|operation| {
            matches!(
                operation,
                crate::const_native::ConstNativeOperation::TypeUnion | crate::const_native::ConstNativeOperation::TypeIntersection
            )
        })
    {
        return Some(crate::types::id::KindId::TYPE);
    }
    match value.denotation.as_ref() {
        Some(SemanticDenotation::TypeForm(form) | SemanticDenotation::StaticTerm(form)) => match ctx.store.get(*form) {
            TypeData::Lambda(lambda) => Some(ctx.store.arena().get_lambda(*lambda).result_kind),
            _ => Some(ctx.store.kind_of(*form)),
        },
        Some(SemanticDenotation::StaticApplication(application)) => ctx
            .checked_static_applications
            .iter()
            .find(|candidate| candidate.id == *application)
            .and_then(|candidate| candidate.signature.result_domain.as_kind()),
        _ => None,
    }
}

/// Joins the static result kinds of normally completing branches.
/// Returns `Some(kind)` only when at least one branch completes normally and
/// every such branch produces the same checked kind.
pub(crate) fn join_static_result_kinds<'a>(
    ctx: &CheckingContext<'_>,
    branches: impl IntoIterator<Item = Option<&'a TypedExpression>>,
) -> Option<crate::types::id::KindId> {
    let mut kinds = branches.into_iter().map(|value| value.and_then(|value| static_result_kind(ctx, value)));
    let kind = kinds.next()??;
    if kinds.all(|other| other == Some(kind)) { Some(kind) } else { None }
}

/// Emits `ProofRefinementEscape` if any branch-local proof dependency is
/// unfulfilled by `ctx.flow.proofs.positive`, and returns whether any escaped.
pub(crate) fn check_branch_proof_escape<'a>(
    ctx: &mut CheckingContext<'_>,
    branches: impl IntoIterator<Item = &'a TypedExpression>,
    whole_range: SourceRange,
) -> (bool, crate::proof_fact::ProofDependencySet) {
    let mut escaped = None;
    let mut retained = crate::proof_fact::ProofDependencySet::default();
    for branch in branches {
        if escaped.is_none() {
            let unfulfilled = branch.proof_dependencies.unfulfilled_by(&ctx.flow.proofs.positive);
            if !unfulfilled.is_empty() {
                escaped = Some(unfulfilled);
            }
        }
        for fact in &branch.proof_dependencies.facts {
            if ctx.flow.proofs.positive.contains(fact) {
                retained.insert(fact.clone());
            }
        }
    }
    if let Some(escaping_facts) = escaped {
        let fact_descriptions = escaping_facts
            .iter()
            .map(|fact| match fact {
                crate::proof_fact::ProofFact::Conforms { key } => {
                    let subject_str = match &key.subject {
                        crate::types::parameter::TypeTerm::Canonical(ty) => ctx.store.format_type(*ty),
                        other => format!("{other:?}"),
                    };
                    format!("`{} |= {}`", subject_str, key.trait_ref.declaration.name)
                }
                crate::proof_fact::ProofFact::Equal { left, right } => {
                    format!("`{} == {}`", ctx.store.format_type(*left), ctx.store.format_type(*right))
                }
                crate::proof_fact::ProofFact::Subtype { lower, upper } => {
                    format!("`{} <: {}`", ctx.store.format_type(*lower), ctx.store.format_type(*upper))
                }
            })
            .collect::<Vec<_>>()
            .join(", ");
        ctx.emit_diagnostic(SemanticDiagnostic::error_in(
            ctx.current_module.clone(),
            DiagnosticCode::ProofRefinementEscape,
            format!("branch-local proof refinement evidence ({fact_descriptions}) escapes into joined context"),
            whole_range,
        ));
        return (true, retained);
    }
    (false, retained)
}

pub(crate) fn join_branch_results(
    ctx: &mut CheckingContext<'_>,
    premise_causal: CausalInvalidity,
    then_result: &ExecutableRegionResult,
    else_result: &ExecutableRegionResult,
    expected: &ExpectedType,
    whole_range: SourceRange,
) -> TypedExpression {
    let then_normal = then_result.completes_normally();
    let else_normal = else_result.completes_normally();

    let mut normal_flows = Vec::new();
    if then_normal {
        normal_flows.push(then_result.flow.clone());
    }
    if else_normal {
        normal_flows.push(else_result.flow.clone());
    }

    let join_status = if normal_flows.is_empty() {
        ctx.flow = FlowState::unreachable();
        None
    } else if normal_flows.len() == 1 {
        ctx.flow = normal_flows.remove(0);
        None
    } else {
        match ctx.join_flow_states(&normal_flows) {
            Ok(f) => {
                ctx.flow = f;
                None
            }
            Err(failure) => Some(ctx.publish_flow_join_failure(failure, whole_range)),
        }
    };

    let mut normal_values = Vec::new();
    if let Some(val) = &then_result.value {
        if then_normal {
            normal_values.push(val.knowledge.clone());
        }
    }
    if let Some(val) = &else_result.value {
        if else_normal {
            normal_values.push(val.knowledge.clone());
        }
    }

    let knowledge = if normal_values.is_empty() {
        TypeKnowledge::established(ctx.store.never(), EvidenceOrigin::Flow)
    } else {
        join_type_knowledge(ctx.store, normal_values)
    };

    let mut typed = TypedExpression::new(knowledge.clone());
    if let Some(status) = join_status {
        typed.status = status;
    }
    typed.causal_invalidity = premise_causal.join(then_result.causal_invalidity).join(else_result.causal_invalidity);

    let local_values = [(then_result.value.as_ref(), then_normal), (else_result.value.as_ref(), else_normal)];
    let local_escape = local_values
        .iter()
        .filter_map(|(value, reachable)| {
            if *reachable {
                Some(value.and_then(|value| value.local_type.as_ref()))
            } else {
                None
            }
        })
        .flatten()
        .find_map(|local| {
            if ctx.check_local_type_escape(Some(local), expected.ty(), &[], whole_range) {
                None
            } else {
                Some(())
            }
        });
    if local_escape.is_none() {
        if let Some(local) = local_values
            .iter()
            .filter_map(|(value, reachable)| {
                if *reachable {
                    Some(value.and_then(|value| value.local_type.clone()))
                } else {
                    None
                }
            })
            .flatten()
            .next()
        {
            if let Some(expected_ty) = expected.ty() {
                typed.knowledge = TypeKnowledge::assumed(expected_ty, EvidenceOrigin::ContextualDerivation);
            } else {
                typed.local_type = Some(local);
            }
        }
    } else {
        typed.knowledge = TypeKnowledge::Unknown(crate::types::evidence::UnknownReason::ExistentialEscape);
    }

    // Validate that branch-local proof dependencies do not escape into the joined context (D7).
    let (proof_escaped, retained_proofs) = check_branch_proof_escape(
        ctx,
        local_values.iter().filter_map(|(value, reachable)| if *reachable { *value } else { None }),
        whole_range,
    );
    typed.proof_dependencies = retained_proofs;

    let mut explanation_parents = Vec::new();
    if let Some(val) = &then_result.value {
        explanation_parents.extend(val.explanation_parents.iter().copied());
    }
    if let Some(val) = &else_result.value {
        explanation_parents.extend(val.explanation_parents.iter().copied());
    }
    typed.explanation_parents = explanation_parents.clone();

    let branch_values = [
        then_result
            .value
            .as_ref()
            .map(|v| v.knowledge.clone())
            .unwrap_or_else(|| TypeKnowledge::established(ctx.store.never(), EvidenceOrigin::Flow)),
        else_result
            .value
            .as_ref()
            .map(|v| v.knowledge.clone())
            .unwrap_or_else(|| TypeKnowledge::established(ctx.store.never(), EvidenceOrigin::Flow)),
    ];

    let join_derivation = ctx.record_derivation(
        crate::explain::ExplanationStep::BranchJoin {
            binding: None,
            branches: branch_values.into(),
            reachable: Box::new([then_normal, else_normal]),
            joined: knowledge.clone(),
        },
        crate::explain::DerivationRule::BranchJoin { branch_count: 2 },
        knowledge.status().unwrap_or(EvidenceStatus::Assumed),
        EvidenceOrigin::Flow,
        Vec::new(),
        explanation_parents,
    );
    typed.explanation_parents.push(join_derivation);

    // This is a checker-local result-category fact, not a value denotation.
    // Only static kinded-definition checking needs it, and every reachable
    // normal completion must agree. Abrupt branches contribute no result.
    if ctx.phase == super::context::EvaluationPhase::Static
        && ctx.expected_kinded_return.is_some()
        && expected.is_none()
        && typed.status.is_ready()
        && matches!(typed.causal_invalidity, CausalInvalidity::Clean)
        && local_escape.is_none()
        && !proof_escaped
    {
        typed.joined_static_kind = join_static_result_kinds(ctx, local_values.iter().filter(|(_, reachable)| *reachable).map(|(value, _)| *value));
    }

    if let (Some(d1), Some(d2)) = (
        then_result.value.as_ref().and_then(|v| v.denotation.as_ref()),
        else_result.value.as_ref().and_then(|v| v.denotation.as_ref()),
    ) {
        if d1 == d2 {
            typed.denotation = Some(d1.clone());
        }
    }

    typed
}

#[cfg(test)]
mod proof_condition_flow_tests {
    use super::*;
    use crate::checker::proof_predicate::{ProofPredicateGoal, ProofPredicateResolution};
    use crate::declarations::DeclarationTypeTable;
    use crate::identity::{BodyId, DeclarationId, ExpressionId, LocalExpressionId, ModuleId};
    use crate::types::annotation::SimpleTypeResolver;
    use crate::types::evidence::EvidenceOrigin;
    use crate::types::id::{KindId, TypeId};
    use crate::types::parameter::{TypeParameterData, TypeParameterOwner};
    use crate::types::relation::MapTypeHierarchy;
    use crate::types::store::TypeStore;
    use telos_ast::ast::{Expr, TypeAnnotation, TypeAnnotationExpr};

    fn proof_expr(range: SourceRange) -> Expr {
        Expr::TypeForm(Box::new(TypeAnnotation {
            expr: TypeAnnotationExpr::Unit { range },
            range,
        }))
    }

    fn record_goal(ctx: &mut CheckingContext<'_>, range: SourceRange, goal: ProofPredicateGoal) {
        let expression = ExpressionId::new(BodyId(4), LocalExpressionId(2));
        ctx.proof_predicates.insert(
            expression,
            ProofPredicateResolution {
                expression,
                range,
                goal,
                result_type: TypeId(90),
            },
        );
    }

    #[test]
    fn condition_split_records_positive_and_negative_proof_facts() {
        let mut store = TypeStore::new();
        let hierarchy = MapTypeHierarchy::new();
        let resolver = SimpleTypeResolver::new();
        let declarations = DeclarationTypeTable::new();
        let mut ctx = CheckingContext::new(&mut store, &hierarchy, &resolver, &declarations, ModuleId::universe_root());
        let range = SourceRange::new(5, 16);
        let left = ctx.store.nominal_type(DeclarationId::new(ModuleId::universe_root(), "Left".into()));
        let right = ctx.store.nominal_type(DeclarationId::new(ModuleId::universe_root(), "Right".into()));
        record_goal(&mut ctx, range, ProofPredicateGoal::Equivalent { left, right });

        let condition = proof_expr(range);
        let typed = TypedExpression::established(TypeId(90), EvidenceOrigin::Flow, range);
        let split = analyze_condition_split_with_typed(&mut ctx, &condition, typed);
        let fact = crate::proof_fact::ProofFact::equal(left, right);

        assert!(split.when_true.proofs.positive.contains(&fact));
        assert!(split.when_false.proofs.negative.contains(&fact));
        assert!(
            !ctx.diagnostics
                .iter()
                .any(|diagnostic| diagnostic.code == crate::diagnostic::DiagnosticCode::ProofRefinementOpenRuntimeCondition)
        );
    }

    #[test]
    fn open_runtime_predicate_is_diagnosed_and_excluded_from_flow_facts() {
        let mut store = TypeStore::new();
        let hierarchy = MapTypeHierarchy::new();
        let resolver = SimpleTypeResolver::new();
        let declarations = DeclarationTypeTable::new();
        let mut ctx = CheckingContext::new(&mut store, &hierarchy, &resolver, &declarations, ModuleId::universe_root());
        let owner = DeclarationId::new(ModuleId::universe_root(), "GenericOwner".into());
        let parameter = ctx
            .store
            .intern_type_parameter(TypeParameterData::new(TypeParameterOwner::Declaration(owner), 0, "T", KindId::TYPE));
        let subject = ctx.store.parameter_form(parameter);
        let upper = ctx.store.nominal_type(DeclarationId::new(ModuleId::universe_root(), "Base".into()));
        let range = SourceRange::new(10, 24);
        record_goal(&mut ctx, range, ProofPredicateGoal::Subtype { lower: subject, upper });

        let condition = proof_expr(range);
        let typed = TypedExpression::established(TypeId(90), EvidenceOrigin::Flow, range);
        let split = analyze_condition_split_with_typed(&mut ctx, &condition, typed);
        let fact = crate::proof_fact::ProofFact::Subtype { lower: subject, upper };

        assert!(
            ctx.diagnostics
                .iter()
                .any(|diagnostic| diagnostic.code == crate::diagnostic::DiagnosticCode::ProofRefinementOpenRuntimeCondition)
        );
        assert!(!split.when_true.proofs.positive.contains(&fact));
        assert!(!split.when_false.proofs.negative.contains(&fact));

        ctx.phase = crate::checker::context::EvaluationPhase::Static;
        let static_split = analyze_condition_split_with_typed(&mut ctx, &condition, TypedExpression::established(TypeId(90), EvidenceOrigin::Flow, range));
        assert!(static_split.when_true.proofs.positive.contains(&fact));
    }

    #[test]
    fn loop_exit_drops_its_condition_positive_facts_but_keeps_negative_facts() {
        let condition_fact = crate::proof_fact::ProofFact::equal(TypeId(1), TypeId(2));
        let body_fact = crate::proof_fact::ProofFact::Subtype {
            lower: TypeId(3),
            upper: TypeId(4),
        };
        let mut entry = FlowState::new();
        let mut exit = FlowState::new();
        let expression = ExpressionId::new(BodyId(4), LocalExpressionId(2));
        exit.proofs.insert_positive(condition_fact.clone(), expression);
        exit.proofs.insert_negative(body_fact.clone(), expression);
        let mut condition_true_facts = crate::proof_fact::ProofFactSet::new();
        condition_true_facts.insert_positive(condition_fact.clone(), expression);

        discard_loop_condition_positive_facts(&mut exit, &entry, &condition_true_facts);

        assert!(!exit.proofs.positive.contains(&condition_fact));
        assert!(exit.proofs.negative.contains(&body_fact));

        // An assumption established before the loop remains available after it.
        entry.proofs.insert_positive(condition_fact.clone(), expression);
        exit.proofs.insert_positive(condition_fact.clone(), expression);
        discard_loop_condition_positive_facts(&mut exit, &entry, &condition_true_facts);
        assert!(exit.proofs.positive.contains(&condition_fact));
    }
}
