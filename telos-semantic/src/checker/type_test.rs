//! Semantic type tests `e is T` / `e is not T`
//! (`docs/spec/lang/typing/type-tests.md`).
//!
//! A type test is compiler-owned membership, never an ordinary `is` send.
//! This module forms the right operand as a proper type, classifies the
//! membership judgment, and publishes one [`TypeTestAnalysis`] per checked
//! test. Flow refinement and core lowering consume only that certified
//! product; neither rediscovers type semantics from syntax or selectors.
//!
//! Classification follows §5–§6 of the specification:
//!
//! - a proven subtype relation `S <: T` is [`TypeTestClassification::ProvenTrue`];
//! - a proven disjointness `S & T == Never` is [`TypeTestClassification::ProvenFalse`];
//! - otherwise the test needs a sound runtime plan
//!   ([`TypeTestClassification::Runtime`]) or it is rejected with an
//!   evidence-specific diagnostic. A failed subtype proof is never treated
//!   as disjointness.

use super::context::CheckingContext;
use super::expected::ExpectedType;
use super::expression::analyze_expression;
use super::flow::predicate::{FlowPredicate, PredicateAuthority, TrustedFlowPredicate};
use super::typed_expr::TypedExpression;
use crate::checker::analysis_map::AnalysisMap;
use crate::diagnostic::{DiagnosticCode, SemanticDiagnostic};
use crate::identity::{BindingId, DeclarationId, ExpressionId};
use crate::types::KindId;
use crate::types::annotation::{TypeFormResolution, TypeFormationSite};
use crate::types::evidence::{EvidenceOrigin, TypeKnowledge, UnknownReason};
use crate::types::id::{RecordRowId, SurfaceRowId, TypeId};
use crate::types::outcome::RelationOutcome;
use crate::types::relation::TypeHierarchy;
use crate::types::row::{AnonymousRecordRemainder, RecordRowTail, SurfaceRowTail};
use crate::types::store::{AnonymousTupleRemainder, StaticArgument, TypeData, TypeStore};
use std::collections::HashSet;
use telos_ast::ast::{Expr, TypeAnnotation, TypeTestExpr, UnaryOp};
use telos_common::range::SourceRange;
use telos_modules::ModuleId;

/// Checked membership target for `e is T` / `e is not T`.
///
/// Static type targets and runtime-selected `TestOf<B>` carriers are kept
/// structurally distinct so no consumer can mistake a carrier's upper bound
/// `B` for the exact runtime-denoted target.
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub enum CheckedMembershipTarget {
    /// A statically formed proper type target (`e is Int`, `e is T`).
    StaticType(TypeId),
    /// A runtime-selected `TestOf<B>` / `Meta<B>` lexical binding target (§4.4).
    /// `upper_bound` is `B`, never the actual runtime-denoted target.
    RuntimeBinding {
        binding: BindingId,
        carrier_type: TypeId,
        upper_bound: TypeId,
    },
}

/// Checked membership for an explicit type test or an implicit handler target.
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub struct TypeTestAnalysis {
    /// The type-test expression itself.
    pub expression: ExpressionId,
    /// Source span of the whole test; core lowering attaches by this range.
    pub source_range: SourceRange,
    /// Static type of the subject, or `None` for an authorized `Dynamic` subject.
    pub subject_type: Option<TypeId>,
    /// The checked membership target (either a static proper type or a runtime carrier).
    pub target: CheckedMembershipTarget,
    /// `true` for `is not`.
    pub negated: bool,
    /// Certified membership decision for the un-negated test.
    pub classification: TypeTestClassification,
}

/// Checked semantic product shared by refutable `name is T` patterns.
/// Unlike [`TypeTestAnalysis`], this has no expression identity and is always
/// the positive membership test represented by the pattern syntax.
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub struct PatternTypeTestAnalysis {
    pub subject_type: TypeId,
    pub target_type: TypeId,
    pub classification: TypeTestClassification,
}

impl TypeTestAnalysis {
    /// Returns the exact static proper target type when this test targets a
    /// static type form; returns `None` for runtime-selected carrier targets.
    pub fn static_target_type(&self) -> Option<TypeId> {
        match self.target {
            CheckedMembershipTarget::StaticType(ty) => Some(ty),
            CheckedMembershipTarget::RuntimeBinding { .. } => None,
        }
    }

    /// Returns the static target type or the runtime carrier's checked proper
    /// upper bound `B`. Callers must never treat an upper bound as an exact
    /// static target.
    pub fn upper_bound_type(&self) -> TypeId {
        match self.target {
            CheckedMembershipTarget::StaticType(ty) => ty,
            CheckedMembershipTarget::RuntimeBinding { upper_bound, .. } => upper_bound,
        }
    }

    /// The observed Boolean when this test is statically decided, after
    /// applying `is not` negation.
    pub fn constant_result(&self) -> Option<bool> {
        match self.classification {
            TypeTestClassification::ProvenTrue => Some(!self.negated),
            TypeTestClassification::ProvenFalse => Some(self.negated),
            TypeTestClassification::Runtime(_) => None,
        }
    }
}

/// Membership decision for `subject ∈ target` (spec §6). Unsupported,
/// invalid, and blocked tests are never represented here: they are rejected
/// through ordinary diagnostics and analysis status.
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub enum TypeTestClassification {
    /// Membership is statically established; the subject is still evaluated.
    ProvenTrue,
    /// Non-membership is statically established by a disjointness proof.
    ProvenFalse,
    /// Static reasoning is insufficient; runtime evidence decides membership.
    Runtime(TypeTestRuntimeEvidence),
}

/// Authoritative runtime evidence certified for a runtime-dependent test.
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub enum TypeTestRuntimeEvidence {
    /// The target is instantiated in the executing frame's canonical type environment.
    /// Runtime membership consumes the resulting ground type, including projections.
    Reified {
        /// Proper target type template, owned by the semantic store.
        target: TypeId,
        /// Lexical viewer for behavioral membership.
        viewer: ModuleId,
    },
    /// The value is a member iff its runtime class inherits from one of these
    /// class declarations (spec §9, §13.2). Every listed declaration is a
    /// non-generic runtime class whose instances are exactly its semantic
    /// inhabitants, so class ancestry is complete membership evidence.
    NominalAncestry {
        /// Residual union members tested in source order, deduplicated.
        classes: Box<[DeclarationId]>,
    },
    /// The value is a member iff its runtime class inherits from one of
    /// `classes` OR its viewer-relative behavioral surface satisfies one of
    /// `surfaces` (`REIFY-TYPETEST`: `of(v).surface(viewedFrom: viewer) <: P`).
    Surface {
        /// Residual nominal union members tested in source order, deduplicated.
        classes: Box<[DeclarationId]>,
        /// Residual ground surface/protocol types (`TypeData::Surface` / `RecursiveSurface`).
        surfaces: Box<[TypeId]>,
        /// Syntactic module containing the `is` / `is not` test (`VIEW-SITES`).
        viewer: ModuleId,
    },
    /// Runtime-selected `TestOf<B>` / `Meta<B>` lexical binding target (§4.4).
    /// Both subject and binding are evaluated once in left-to-right order;
    /// runtime membership tests against the carrier's actual denotation and
    /// validates it against `bound`.
    RuntimeCarrier {
        binding: BindingId,
        carrier_type: TypeId,
        bound: TypeId,
        viewer: ModuleId,
    },
}

/// Per-callable index of checked type tests.
pub type TypeTestAnalysisIndex = AnalysisMap<ExpressionId, TypeTestAnalysis>;

/// Static membership proof outcome; `Undecided` never means `false`.
enum StaticMembership {
    AlwaysTrue,
    AlwaysFalse,
    Undecided,
    Terminal(RelationOutcome<()>),
}

/// Why no runtime plan exists for an undecided test.
enum RuntimeUnavailable {
    ErasedSpecialization(TypeId),
    MissingWitness(TypeId),
    Structural(TypeId),
    Other(TypeId),
}

/// Synthesizes `subject is T` / `subject is not T`.
pub(crate) fn synthesize_type_test(ctx: &mut CheckingContext<'_>, test: &TypeTestExpr) -> TypedExpression {
    let expression = ctx.current_expression_id();
    let subject = analyze_expression(ctx, &test.subject, &ExpectedType::None);

    // Runtime-selected `TestOf<B>` / `Meta<B>` lexical binding right operand
    // (spec §4.4). A bare lexical value binding shadows any static declaration
    // of the same spelling and is checked before static type-form resolution.
    if let Some((binding_id, name)) = bare_non_static_binding_target(ctx, &test.target) {
        return synthesize_runtime_carrier_type_test(ctx, test, expression, subject, binding_id, &name);
    }

    let Some(target) = form_target(ctx, test) else {
        return invalid_result(subject, None);
    };

    let subject_type = match validate_subject_type(ctx, &subject, test.subject.range()) {
        Ok(subject_type) => subject_type,
        Err(result) => return result,
    };

    let proof = match subject_type {
        Some(subject_type) => prove_membership(ctx, subject_type, target),
        None => StaticMembership::Undecided,
    };
    let classification = match proof {
        StaticMembership::AlwaysTrue => {
            warn_constant(ctx, test, subject_type, target, true);
            TypeTestClassification::ProvenTrue
        }
        StaticMembership::AlwaysFalse => {
            warn_constant(ctx, test, subject_type, target, false);
            TypeTestClassification::ProvenFalse
        }
        StaticMembership::Terminal(outcome) => {
            let applied = ctx.apply_relation_outcome(
                outcome,
                DiagnosticCode::TypeTestProofBlocked,
                "the membership proof for this type test could not be completed",
                test.range,
                expression,
                None,
            );
            let mut result = invalid_result(subject, None);
            if let Some(status) = applied.status {
                result.status = status;
            }
            return result;
        }
        StaticMembership::Undecided => match expression_runtime_evidence(ctx, subject_type, target) {
            // Every residual member was disjoint from the subject.
            Ok(TypeTestRuntimeEvidence::NominalAncestry { classes }) if classes.is_empty() => TypeTestClassification::ProvenFalse,
            Ok(evidence) => TypeTestClassification::Runtime(evidence),
            Err(reason) => {
                let cause = report_unavailable(ctx, test, reason);
                return invalid_result(subject, cause);
            }
        },
    };

    if matches!(classification, TypeTestClassification::Runtime(_)) {
        record_runtime_target_imports(ctx, &test.target);
    }

    if let Some(expression) = expression {
        ctx.record_type_test(TypeTestAnalysis {
            expression,
            source_range: test.range,
            subject_type,
            target: CheckedMembershipTarget::StaticType(target),
            negated: test.negated,
            classification,
        });
    }

    finish_bool_type_test(ctx, subject, test.range)
}

fn validate_subject_type(ctx: &mut CheckingContext<'_>, subject: &TypedExpression, subject_range: SourceRange) -> Result<Option<TypeId>, TypedExpression> {
    match &subject.knowledge {
        TypeKnowledge::Known(evidence) => Ok(Some(evidence.ty())),
        TypeKnowledge::Dynamic(_) => Ok(None),
        TypeKnowledge::Unknown(reason) => {
            if subject.causal_invalidity.suppression_cause().is_some() || matches!(reason, UnknownReason::SuppressedByInvalidCause) {
                return Err(invalid_result(subject.clone(), None));
            }
            let cause = ctx.emit_diagnostic(SemanticDiagnostic::error_in(
                ctx.current_module.clone(),
                DiagnosticCode::TypeTestUnresolvedSubjectType,
                "tested expression has no completed static type; a type test is not an inference escape hatch",
                subject_range,
            ));
            Err(invalid_result(subject.clone(), cause))
        }
    }
}

fn finish_bool_type_test(ctx: &mut CheckingContext<'_>, subject: TypedExpression, range: SourceRange) -> TypedExpression {
    let mut result = match ctx.core_type(&ctx.core_ids.bool_.clone()) {
        Some(bool_ty) => TypedExpression::established(bool_ty, EvidenceOrigin::DeclarationSemantics, range),
        None => TypedExpression::unknown(UnknownReason::SuppressedByInvalidCause),
    };
    crate::checker::composition::propagate_required_dependencies(&mut result, &[subject]);
    result
}

fn bare_non_static_binding_target(ctx: &CheckingContext<'_>, target_syntax: &TypeAnnotation) -> Option<(BindingId, String)> {
    let telos_ast::ast::TypeAnnotationExpr::Reference(reference) = &target_syntax.expr else {
        return None;
    };
    if !reference.is_bare() {
        return None;
    }
    let binding = ctx.lookup_binding_info(&reference.root)?;
    if ctx.is_static_binding(binding.id) {
        return None;
    }
    Some((binding.id, reference.root.clone()))
}

fn check_runtime_carrier_binding(
    ctx: &mut CheckingContext<'_>,
    binding_id: BindingId,
    name: &str,
    target_range: SourceRange,
) -> Result<(TypeId, TypeId), Option<crate::identity::DiagnosticCauseId>> {
    if let Some(import_id) = ctx.imported_source_bindings.get(&binding_id).cloned() {
        ctx.record_import_phase(&import_id, telos_modules::graph::DependencyPhase::Runtime);
    }
    if let Some(local_type) = ctx.local_binding_type(binding_id).cloned() {
        ctx.record_local_capture(binding_id, local_type);
    }
    if let Some(state) = ctx.flow.get_binding(binding_id)
        && !ctx.is_enclosing_closure_binding(binding_id)
        && matches!(state.initialization, crate::checker::flow::InitializationState::Uninitialized)
    {
        let cause = ctx.emit_diagnostic(SemanticDiagnostic::error_in(
            ctx.current_module.clone(),
            DiagnosticCode::UninitializedBindingRead,
            format!("binding `{name}` is read before it is initialized"),
            target_range,
        ));
        return Err(cause);
    }

    let knowledge = ctx.lookup_local_knowledge(name);
    let carrier_type = knowledge.as_ref().and_then(TypeKnowledge::ty);
    let Some((carrier_type, upper_bound)) = carrier_type.and_then(|ty| runtime_test_carrier_bound(ctx.store, ty).map(|bound| (ty, bound))) else {
        let cause = ctx.emit_diagnostic(SemanticDiagnostic::error_in(
            ctx.current_module.clone(),
            DiagnosticCode::TypeTestInvalidTargetKind,
            "a runtime value used as a membership target must have type TestOf<B>",
            target_range,
        ));
        return Err(cause);
    };
    Ok((carrier_type, upper_bound))
}

fn synthesize_runtime_carrier_type_test(
    ctx: &mut CheckingContext<'_>,
    test: &TypeTestExpr,
    expression: Option<ExpressionId>,
    subject: TypedExpression,
    binding_id: BindingId,
    name: &str,
) -> TypedExpression {
    let (carrier_type, upper_bound) = match check_runtime_carrier_binding(ctx, binding_id, name, test.target.range) {
        Ok(pair) => pair,
        Err(cause) => return invalid_result(subject, cause),
    };

    let subject_type = match validate_subject_type(ctx, &subject, test.subject.range()) {
        Ok(subject_type) => subject_type,
        Err(result) => return result,
    };

    if let Some(expression) = expression {
        ctx.record_type_test(TypeTestAnalysis {
            expression,
            source_range: test.range,
            subject_type,
            target: CheckedMembershipTarget::RuntimeBinding {
                binding: binding_id,
                carrier_type,
                upper_bound,
            },
            negated: test.negated,
            classification: TypeTestClassification::Runtime(TypeTestRuntimeEvidence::RuntimeCarrier {
                binding: binding_id,
                carrier_type,
                bound: upper_bound,
                viewer: ctx.current_module.clone(),
            }),
        });
    }

    finish_bool_type_test(ctx, subject, test.range)
}

/// Forms the right operand through canonical type formation and requires a
/// proper `Type` (spec §4.2, §17.2).
fn form_target(ctx: &mut CheckingContext<'_>, test: &TypeTestExpr) -> Option<TypeId> {
    form_target_annotation(ctx, &test.target, test.range)
}

/// Recognizes a canonical testable runtime carrier (`TestOf<B>`, `Meta<B>`, or
/// a non-generic class object `ClassObject<C>`), never a user-defined type with
/// the same spelling. Extracts only its proper upper bound `B`, never the exact
/// runtime-denoted target.
pub(crate) fn runtime_test_carrier_bound(store: &TypeStore, ty: TypeId) -> Option<TypeId> {
    if let Some(bound) = crate::types::classifier::type_value_carrier(store, ty).and_then(|carrier| carrier.test_bound()) {
        return Some(bound);
    }
    if let Some(TypeData::ClassObject { declaration }) = store.try_get(ty) {
        return store.nominal_type_id(declaration);
    }
    None
}

fn form_target_annotation(ctx: &mut CheckingContext<'_>, target_syntax: &TypeAnnotation, whole_range: SourceRange) -> Option<TypeId> {
    // A bare lexical value binding shadows a type declaration of the same
    // spelling. Until runtime-selected targets have executable evidence,
    // reject this lane explicitly rather than silently testing a type name
    // or the upper bound of the runtime value.
    if let telos_ast::ast::TypeAnnotationExpr::Reference(reference) = &target_syntax.expr
        && reference.is_bare()
        && let Some(binding) = ctx.lookup_binding_info(&reference.root)
        && !ctx.is_static_binding(binding.id)
    {
        let knowledge = ctx.lookup_local_knowledge(&reference.root);
        let carrier = knowledge
            .as_ref()
            .and_then(TypeKnowledge::ty)
            .and_then(|ty| runtime_test_carrier_bound(ctx.store, ty));
        let (code, message) = if carrier.is_some() {
            (
                DiagnosticCode::TypeTestRuntimeTestUnavailable,
                "runtime-selected TestOf<B> membership requires executable target evidence",
            )
        } else {
            (
                DiagnosticCode::TypeTestInvalidTargetKind,
                "a runtime value used as a membership target must have type TestOf<B>",
            )
        };
        ctx.emit_diagnostic(SemanticDiagnostic::error_in(ctx.current_module.clone(), code, message, target_syntax.range));
        return None;
    }
    let resolver = ctx.resolver.static_case_tracking();
    let mut site = if let Some(owner) = ctx.current_class.clone() {
        TypeFormationSite::member(ctx.current_module.clone(), owner, ctx.current_side)
    } else if let Some(surface) = ctx.trait_surface {
        TypeFormationSite::member(ctx.current_module.clone(), surface.declaration.clone(), ctx.current_side)
    } else {
        TypeFormationSite::module(ctx.current_module.clone())
    };
    if let Some(self_type) = ctx.instance_self_override {
        site = site.with_self_type_override(self_type);
    }
    let (resolution, causal) = ctx.resolve_type_form(&resolver, &site, target_syntax);
    match resolution {
        TypeFormResolution::Ready(target) if ctx.store.kind_of(target) == KindId::TYPE => {
            use crate::types::ProjectionNormalizationResult as N;
            match super::iteration::normalize_projection(ctx, target) {
                N::Normalized(target) | N::Symbolic(target) => Some(target),
                N::Cancelled => {
                    ctx.record_terminal_status(super::analysis::AnalysisStatus::Cancelled);
                    None
                }
                N::BudgetExceeded(report) => {
                    ctx.record_terminal_status(super::analysis::AnalysisStatus::BudgetExceeded(report));
                    None
                }
                N::InternalFailure(message) => {
                    ctx.apply_relation_outcome(
                        RelationOutcome::InternalFailure(message.to_string()),
                        DiagnosticCode::TypeTestProofBlocked,
                        "type-test target normalization failed",
                        whole_range,
                        ctx.current_expression_id(),
                        None,
                    );
                    None
                }
                _ => {
                    ctx.emit_diagnostic(SemanticDiagnostic::error_in(
                        ctx.current_module.clone(),
                        DiagnosticCode::TypeTestMissingTypeWitness,
                        "type-test target could not be normalized under the available generic evidence",
                        target_syntax.range,
                    ));
                    None
                }
            }
        }
        TypeFormResolution::Ready(target) => {
            let message = format!(
                "type test requires a proper Type, but `{}` has kind `{}`",
                ctx.store.format_type(target),
                ctx.store.format_kind(ctx.store.kind_of(target))
            );
            ctx.emit_diagnostic(SemanticDiagnostic::error_in(
                ctx.current_module.clone(),
                DiagnosticCode::TypeTestInvalidTargetKind,
                message,
                target_syntax.range,
            ));
            None
        }
        TypeFormResolution::Dynamic => {
            ctx.emit_diagnostic(SemanticDiagnostic::error_in(
                ctx.current_module.clone(),
                DiagnosticCode::TypeTestDynamicTarget,
                "`Dynamic` is not a membership target; it is not a set of values a runtime test can decide",
                target_syntax.range,
            ));
            None
        }
        _ => {
            if causal.suppression_cause().is_none() {
                ctx.emit_diagnostic(SemanticDiagnostic::error_in(
                    ctx.current_module.clone(),
                    DiagnosticCode::TypeTestInvalidTargetKind,
                    "type test requires a well-formed proper Type",
                    target_syntax.range,
                ));
            }
            None
        }
    }
}

/// Result of classifying a positive membership predicate inside a pattern (`P is T`,
/// `is T`, `(P is T) is U`, or applied nominal product membership).
///
/// Preserves [`BlockReason`] on blocked/terminal proofs so callers never
/// silently downgrade a blocked proof into `Invalid` or `ProvenFalse`.
#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) enum PatternTypeTestOutcome {
    Classified {
        target: CheckedMembershipTarget,
        classification: TypeTestClassification,
    },
    Blocked {
        target: Option<CheckedMembershipTarget>,
        reason: crate::types::outcome::BlockReason,
    },
    Invalid,
}

/// Computes the canonical narrowed subject type `subject & target` used when
/// entering the inner pattern of `P is T` (`MATCH-I12`).
///
/// Preserves union member filtering (dropping members provably disjoint from
/// `target`) and forms a proper intersection when neither side subsumes the other.
pub(crate) fn narrow_subject_intersection(ctx: &mut CheckingContext<'_>, subject: TypeId, target: TypeId) -> TypeId {
    if ctx.check_subtype_with_control(subject, target).is_proven() {
        return subject;
    }
    if ctx.check_subtype_with_control(target, subject).is_proven() {
        return target;
    }
    if let TypeData::Union(members) = ctx.store.get(subject).clone() {
        let mut overlaps = Vec::new();
        for member in members.iter().copied() {
            if prove_disjoint(ctx.store, &ctx.hierarchy, member, target) {
                continue;
            }
            let overlap = narrow_subject_intersection(ctx, member, target);
            if !overlaps.contains(&overlap) {
                overlaps.push(overlap);
            }
        }
        return if overlaps.is_empty() { ctx.store.never() } else { ctx.store.union(&overlaps) };
    }
    if prove_disjoint(ctx.store, &ctx.hierarchy, subject, target) {
        return ctx.store.never();
    }
    ctx.store.intersection(&[subject, target])
}

/// Classifies a pre-formed proper static type `target` through the single
/// membership kernel (`TT-ONE-MEMBERSHIP-KERNEL`).
pub(crate) fn classify_pattern_type_test_for_type(
    ctx: &mut CheckingContext<'_>,
    subject_type: Option<TypeId>,
    target: TypeId,
    range: SourceRange,
) -> PatternTypeTestOutcome {
    use crate::types::outcome::BlockReason;

    let static_target = CheckedMembershipTarget::StaticType(target);
    let proof = match subject_type {
        Some(subject_type) => prove_membership(ctx, subject_type, target),
        None => StaticMembership::Undecided,
    };
    let classification = match proof {
        StaticMembership::AlwaysTrue => TypeTestClassification::ProvenTrue,
        StaticMembership::AlwaysFalse => TypeTestClassification::ProvenFalse,
        StaticMembership::Terminal(outcome) => {
            let reason = match &outcome {
                RelationOutcome::Cancelled => BlockReason::UnknownType(UnknownReason::InferenceCancelled),
                RelationOutcome::BudgetExceeded(report) => BlockReason::BudgetExceeded(report.clone()),
                _ => BlockReason::ReflectionBoundary,
            };
            ctx.apply_relation_outcome(
                outcome,
                DiagnosticCode::TypeTestProofBlocked,
                "the membership proof for this type pattern could not be completed",
                range,
                ctx.current_expression_id(),
                None,
            );
            return PatternTypeTestOutcome::Blocked {
                target: Some(static_target),
                reason,
            };
        }
        StaticMembership::Undecided => match runtime_evidence(ctx, subject_type, target) {
            Ok(TypeTestRuntimeEvidence::NominalAncestry { classes }) if classes.is_empty() => TypeTestClassification::ProvenFalse,
            Ok(evidence) => TypeTestClassification::Runtime(evidence),
            Err(reason) => {
                report_unavailable_at(ctx, range, reason);
                return PatternTypeTestOutcome::Invalid;
            }
        },
    };
    PatternTypeTestOutcome::Classified {
        target: static_target,
        classification,
    }
}

/// Classifies the positive membership predicate carried by a `P is T` / `is T`
/// pattern through the same formation, proof, and runtime-evidence authority
/// used by expression type tests.
pub(crate) fn classify_pattern_type_test(
    ctx: &mut CheckingContext<'_>,
    subject_type: Option<TypeId>,
    target_syntax: &TypeAnnotation,
    range: SourceRange,
) -> PatternTypeTestOutcome {
    if let Some((binding_id, name)) = bare_non_static_binding_target(ctx, target_syntax) {
        let Ok((carrier_type, upper_bound)) = check_runtime_carrier_binding(ctx, binding_id, &name, target_syntax.range) else {
            return PatternTypeTestOutcome::Invalid;
        };
        return PatternTypeTestOutcome::Classified {
            target: CheckedMembershipTarget::RuntimeBinding {
                binding: binding_id,
                carrier_type,
                upper_bound,
            },
            classification: TypeTestClassification::Runtime(TypeTestRuntimeEvidence::RuntimeCarrier {
                binding: binding_id,
                carrier_type,
                bound: upper_bound,
                viewer: ctx.current_module.clone(),
            }),
        };
    }
    let Some(target) = form_target_annotation(ctx, target_syntax, range) else {
        return PatternTypeTestOutcome::Invalid;
    };
    let outcome = classify_pattern_type_test_for_type(ctx, subject_type, target, range);
    if matches!(
        outcome,
        PatternTypeTestOutcome::Classified {
            classification: TypeTestClassification::Runtime(_),
            ..
        }
    ) {
        record_runtime_target_imports(ctx, target_syntax);
    }
    outcome
}

fn invalid_result(subject: TypedExpression, cause: Option<crate::identity::DiagnosticCauseId>) -> TypedExpression {
    let mut result = TypedExpression::unknown(UnknownReason::SuppressedByInvalidCause);
    crate::checker::composition::propagate_required_dependencies(&mut result, &[subject]);
    if let Some(cause) = cause {
        result.invalidate(cause);
    } else if let Some(cause) = result.causal_invalidity.suppression_cause() {
        result.status = crate::checker::analysis::AnalysisStatus::Suppressed(cause);
    }
    result
}

fn prove_membership(ctx: &mut CheckingContext<'_>, subject: TypeId, target: TypeId) -> StaticMembership {
    if matches!(ctx.store.get(target), TypeData::Never) {
        return StaticMembership::AlwaysFalse;
    }
    let outcome = ctx.check_subtype_with_generic_evidence(subject, target);
    match outcome {
        RelationOutcome::Proven { .. } => return StaticMembership::AlwaysTrue,
        RelationOutcome::Refuted(_) | RelationOutcome::DynamicBoundary(_) | RelationOutcome::Blocked(_) => {}
        terminal @ (RelationOutcome::Cancelled | RelationOutcome::BudgetExceeded(_) | RelationOutcome::InternalFailure(_)) => {
            return StaticMembership::Terminal(terminal);
        }
    }
    if prove_disjoint(ctx.store, &ctx.hierarchy, subject, target) {
        StaticMembership::AlwaysFalse
    } else {
        StaticMembership::Undecided
    }
}

/// A handler tests an arbitrary raised value. Unlike a conditional on a
/// known subject there is no disjoint member that can be pruned up front.
pub(super) fn check_handler_target(ctx: &mut CheckingContext<'_>, target: TypeId, range: SourceRange, expression: Option<ExpressionId>) -> bool {
    if ctx.store.kind_of(target) != KindId::TYPE
        || !matches!(
            ctx.store.get(target),
            TypeData::Nominal { .. } | TypeData::Applied { .. } | TypeData::ExactCase { .. } | TypeData::Existential { .. }
        )
    {
        ctx.emit_diagnostic(SemanticDiagnostic::error_in(
            ctx.current_module.clone(),
            DiagnosticCode::TypeTestInvalidTargetKind,
            "a handler requires a concrete type, exact case or dispatchable group",
            range,
        ));
        return false;
    }
    let evidence = match expression_runtime_evidence(ctx, None, target) {
        Ok(evidence) => evidence,
        Err(reason) => {
            report_unavailable_at(ctx, range, reason);
            return false;
        }
    };
    if !admits_handler_payload(ctx, target, range) {
        return false;
    }
    // The implicit subject is the raised value. Both handler spellings
    // already own a checked type-form expression at the target range.
    if let Some(expression) = expression {
        ctx.record_type_test(TypeTestAnalysis {
            expression,
            source_range: range,
            subject_type: None,
            target: CheckedMembershipTarget::StaticType(target),
            negated: false,
            classification: TypeTestClassification::Runtime(evidence),
        });
    }
    true
}

fn admits_handler_payload(ctx: &mut CheckingContext<'_>, target: TypeId, range: SourceRange) -> bool {
    // An open group can match a witnessed payload through another
    // conformance. Concrete handlers need their own Error evidence or
    // the transitional class route. Keep exact-case membership above,
    // even when the witness is supplied by the enclosing sum.
    if !matches!(ctx.store.get(target), TypeData::Existential { .. }) {
        let legacy = ctx
            .store
            .nominal(crate::core_surface::universe_declaration(telos_native_meta::UniverseKey::Error));
        let class_route = ctx.check_subtype_with_control(target, legacy);
        if class_route.is_proven() {
            return true;
        }
        if class_route.is_cancelled() || class_route.is_budget_exceeded() || class_route.is_internal_failure() {
            return false;
        }
        let error = crate::core_surface::registered_error_trait();
        let owner = super::typed_expr::widen_exact_case_type(ctx.store, target);
        let admitted = match ctx.observe_handler_conformance(owner, error.clone()) {
            Some(false) if owner != target => ctx.observe_handler_conformance(target, error),
            outcome => outcome,
        };
        if admitted == Some(false) {
            ctx.emit_diagnostic(SemanticDiagnostic::error_in(
                ctx.current_module.clone(),
                DiagnosticCode::TypeTestInvalidTargetKind,
                "a concrete handler target must be an Error",
                range,
            ));
        }
        return admitted == Some(true);
    }
    true
}

/// Runtime plan for an `is` expression, which additionally admits `any Tr`.
///
/// A positive test narrows a value that carries no witness, so `any Tr` is
/// testable only where the checker can open that value: reads of the narrowed
/// binding record a checked opening. Patterns bind the tested value directly
/// and therefore keep rejecting the same target.
fn expression_runtime_evidence(ctx: &mut CheckingContext<'_>, subject: Option<TypeId>, target: TypeId) -> Result<TypeTestRuntimeEvidence, RuntimeUnavailable> {
    if ctx.checked_existential_trait(target).is_some() {
        // Narrowing to exactly `any Tr` is sound only below the subject type.
        // Otherwise the narrowed value would also owe the subject's surface.
        let narrows_to_target = match subject {
            Some(subject) => ctx.check_subtype_with_control(target, subject).is_proven(),
            None => true,
        };
        if narrows_to_target {
            return Ok(TypeTestRuntimeEvidence::Reified {
                target,
                viewer: ctx.current_module.clone(),
            });
        }
    }
    runtime_evidence(ctx, subject, target)
}

/// Builds the certified runtime plan for an undecided test, testing only the
/// target members that are not provably disjoint from the subject (§13.1).
fn runtime_evidence(ctx: &mut CheckingContext<'_>, subject: Option<TypeId>, target: TypeId) -> Result<TypeTestRuntimeEvidence, RuntimeUnavailable> {
    if crate::checker::associated::contains_any_type_parameter(ctx.store, target)
        || matches!(
            ctx.store.get(target),
            TypeData::SelfType(_) | TypeData::AssociatedProjection(_) | TypeData::TypeMemberProjection(_)
        )
    {
        return Ok(TypeTestRuntimeEvidence::Reified {
            target,
            viewer: ctx.current_module.clone(),
        });
    }
    let members = match ctx.store.get(target) {
        TypeData::Union(members) => members.to_vec(),
        _ => vec![target],
    };
    let mut classes = Vec::<DeclarationId>::new();
    let mut surfaces = Vec::<TypeId>::new();
    let mut needs_reified = false;
    for member in members {
        if subject.is_some_and(|subject| prove_disjoint(ctx.store, &ctx.hierarchy, subject, member)) {
            continue;
        }
        let declaration = match ctx.store.get(member).clone() {
            TypeData::Never => continue,
            TypeData::Any => crate::core_surface::universe_declaration(telos_native_meta::UniverseKey::Any),
            TypeData::Nominal { declaration } if declaration == crate::core_surface::universe_declaration(telos_native_meta::UniverseKey::None) => {
                // The public None binding denotes the singleton value, not
                // its runtime class object. Use canonical type metadata rather
                // than emitting a class operand from that value binding.
                needs_reified = true;
                continue;
            }
            TypeData::Nominal { declaration } => declaration,
            TypeData::Surface(row_id) | TypeData::RecursiveSurface(row_id) => {
                if !surface_row_is_ground(ctx.store, row_id, &mut HashSet::new()) {
                    return Err(RuntimeUnavailable::MissingWitness(member));
                }
                if !surfaces.contains(&member) {
                    surfaces.push(member);
                }
                continue;
            }
            TypeData::Applied { .. } => {
                let Some(declaration) = ctx.store.nominal_origin_declaration(member) else {
                    return Err(RuntimeUnavailable::Other(member));
                };
                if !is_runtime_class(&ctx.hierarchy, declaration) || ctx.declaration_is_type_only(declaration) {
                    return Err(RuntimeUnavailable::Other(member));
                }
                if !type_is_ground(ctx.store, member, &mut HashSet::new()) {
                    return Err(RuntimeUnavailable::ErasedSpecialization(member));
                }
                needs_reified = true;
                continue;
            }
            TypeData::Intersection(_)
            | TypeData::Tuple(_)
            | TypeData::Record(_)
            | TypeData::Callable(_)
            | TypeData::Pack(_)
            | TypeData::TupleFromPacks { .. }
            | TypeData::PackFromPacks { .. }
            | TypeData::CallableFromPacks { .. } => {
                if !type_is_ground(ctx.store, member, &mut HashSet::new()) {
                    return Err(RuntimeUnavailable::Structural(member));
                }
                needs_reified = true;
                continue;
            }
            TypeData::Exact(_) | TypeData::ConstInt(_) | TypeData::ExactCase { .. } | TypeData::Unit => {
                if !type_is_ground(ctx.store, member, &mut HashSet::new()) {
                    return Err(RuntimeUnavailable::Other(member));
                }
                needs_reified = true;
                continue;
            }
            TypeData::Parameter(_) | TypeData::SelfType(_) | TypeData::AssociatedProjection(_) | TypeData::TypeMemberProjection(_) => {
                return Err(RuntimeUnavailable::MissingWitness(member));
            }
            _ => return Err(RuntimeUnavailable::Other(member)),
        };
        if !is_runtime_class(&ctx.hierarchy, &declaration) || ctx.declaration_is_type_only(&declaration) {
            return Err(RuntimeUnavailable::Other(member));
        }
        if !classes.contains(&declaration) {
            classes.push(declaration);
        }
    }
    if needs_reified {
        Ok(TypeTestRuntimeEvidence::Reified {
            target,
            viewer: ctx.current_module.clone(),
        })
    } else if surfaces.is_empty() {
        Ok(TypeTestRuntimeEvidence::NominalAncestry {
            classes: classes.into_boxed_slice(),
        })
    } else {
        Ok(TypeTestRuntimeEvidence::Surface {
            classes: classes.into_boxed_slice(),
            surfaces: surfaces.into_boxed_slice(),
            viewer: ctx.current_module.clone(),
        })
    }
}

fn surface_row_is_ground(store: &TypeStore, row_id: SurfaceRowId, visited: &mut HashSet<TypeId>) -> bool {
    let row = store.surface_row(row_id);
    if !matches!(row.tail, SurfaceRowTail::Closed | SurfaceRowTail::Open) {
        return false;
    }
    // Runtime evidence must carry actual callable contracts, not merely
    // selector presence or a legacy acquisition pattern.
    row.entries
        .iter()
        .all(|entry| !entry.arms.is_empty() && entry.arms.iter().all(|arm| type_is_ground(store, arm.signature, visited)))
        && row.rest_entries.iter().all(|entry| {
            let telos_common::selector::SurfaceRestDomain::Declared(domain) = &entry.domain else {
                return false;
            };
            !entry.arms.is_empty()
                && entry.arms.iter().all(|arm| {
                    let TypeData::Callable(callable) = store.get(arm.signature) else {
                        return false;
                    };
                    crate::types::row::declared_rest_domain(domain.fixed().clone(), &callable.parameters).as_ref() == Some(&entry.domain)
                        && type_is_ground(store, arm.signature, visited)
                })
        })
}

fn record_row_is_ground(store: &TypeStore, row_id: RecordRowId, visited: &mut HashSet<TypeId>) -> bool {
    let row = store.record_row(row_id);
    let tail_ground = match row.tail {
        RecordRowTail::Closed => true,
        RecordRowTail::Anonymous(AnonymousRecordRemainder::Unconstrained { key_type }) => type_is_ground(store, key_type, visited),
        RecordRowTail::Anonymous(AnonymousRecordRemainder::Typed { key_type, value_type }) => {
            type_is_ground(store, key_type, visited) && type_is_ground(store, value_type, visited)
        }
        RecordRowTail::Parameter(_) | RecordRowTail::Projection(_) => false,
    };
    tail_ground && row.fields.iter().all(|f| type_is_ground(store, f.ty, visited))
}

fn remainder_is_ground(store: &TypeStore, remainder: AnonymousTupleRemainder, visited: &mut HashSet<TypeId>) -> bool {
    match remainder {
        AnonymousTupleRemainder::None | AnonymousTupleRemainder::Unconstrained => true,
        AnonymousTupleRemainder::Typed(ty) => type_is_ground(store, ty, visited),
    }
}

fn static_argument_is_ground(store: &TypeStore, argument: StaticArgument, visited: &mut HashSet<TypeId>) -> bool {
    match argument {
        StaticArgument::Term(t) => type_is_ground(store, t, visited),
        StaticArgument::RecordRow(row_id) => record_row_is_ground(store, row_id, visited),
        StaticArgument::DynamicType | StaticArgument::Value(_) => true,
    }
}

fn type_is_ground(store: &TypeStore, ty: TypeId, visited: &mut HashSet<TypeId>) -> bool {
    if !visited.insert(ty) {
        return true;
    }
    let result = match store.get(ty) {
        TypeData::Parameter(_)
        | TypeData::SelfType(_)
        | TypeData::AssociatedProjection(_)
        | TypeData::TypeMemberProjection(_)
        | TypeData::StaticApplication { .. }
        | TypeData::Existential { .. } => false,
        TypeData::Surface(row_id) | TypeData::RecursiveSurface(row_id) | TypeData::SurfaceRow(row_id) => surface_row_is_ground(store, *row_id, visited),
        TypeData::SurfaceSelf(_) => true,
        TypeData::Union(members) | TypeData::Intersection(members) => members.iter().all(|m| type_is_ground(store, *m, visited)),
        TypeData::Applied { origin, arguments } => {
            type_is_ground(store, *origin, visited) && arguments.iter().all(|arg| static_argument_is_ground(store, *arg, visited))
        }
        TypeData::ExactCase { enum_type, .. } => type_is_ground(store, *enum_type, visited),
        TypeData::Tuple(tuple) => {
            tuple.elements.iter().all(|e| type_is_ground(store, e.ty, visited))
                && remainder_is_ground(store, tuple.positional_remainder, visited)
                && remainder_is_ground(store, tuple.labeled_remainder, visited)
        }
        TypeData::Record(row_id) => record_row_is_ground(store, *row_id, visited),
        TypeData::Pack(pack) => {
            pack.elements.iter().all(|e| type_is_ground(store, e.ty, visited))
                && remainder_is_ground(store, pack.positional_remainder, visited)
                && remainder_is_ground(store, pack.labeled_remainder, visited)
        }
        TypeData::TypePack(elements) | TypeData::TypePackConcat(elements) => elements.iter().all(|e| type_is_ground(store, *e, visited)),
        TypeData::OpenTypePack { fixed, remainder } => {
            fixed.iter().all(|e| type_is_ground(store, *e, visited)) && remainder_is_ground(store, *remainder, visited)
        }
        TypeData::LabeledTypePack(elements) => elements.iter().all(|e| type_is_ground(store, e.element, visited)),
        TypeData::OpenLabeledTypePack { fixed, remainder } => {
            fixed.iter().all(|e| type_is_ground(store, e.element, visited)) && remainder_is_ground(store, *remainder, visited)
        }
        TypeData::LabeledTypePackConcat(segments) => segments.iter().all(|s| type_is_ground(store, *s, visited)),
        TypeData::CompleteTypePack { positionals, labeled }
        | TypeData::TupleFromPacks { positionals, labeled }
        | TypeData::PackFromPacks { positionals, labeled } => type_is_ground(store, *positionals, visited) && type_is_ground(store, *labeled, visited),
        TypeData::CallableFromPacks {
            positionals,
            labeled,
            return_type,
        } => type_is_ground(store, *positionals, visited) && type_is_ground(store, *labeled, visited) && type_is_ground(store, *return_type, visited),
        TypeData::Callable(callable) => {
            callable.parameters.iter().all(|p| type_is_ground(store, p.ty, visited)) && type_is_ground(store, callable.return_type, visited)
        }
        TypeData::StaticData(term) => term.arguments.iter().all(|arg| static_argument_is_ground(store, *arg, visited)),
        TypeData::Nominal { .. }
        | TypeData::Any
        | TypeData::Never
        | TypeData::Unit
        | TypeData::TypeForm(_)
        | TypeData::BoundType(_)
        | TypeData::ClassObject { .. }
        | TypeData::StaticDomainForm { .. }
        | TypeData::ConstInt(_)
        | TypeData::Exact(_) => true,
        TypeData::Family(_) | TypeData::Lambda(_) => false,
    };
    visited.remove(&ty);
    result
}

fn record_runtime_target_imports(ctx: &mut CheckingContext<'_>, target: &TypeAnnotation) {
    let mut roots = Vec::new();
    crate::phase_evidence::collect_type_annotation_roots(target, &mut roots);
    for root in roots {
        if let Some(import_id) = crate::types::annotation::TypeResolver::resolve_import_binding_id(&ctx.resolver, &ctx.current_module, &root) {
            ctx.record_import_phase(&import_id, telos_modules::graph::DependencyPhase::Runtime);
        }
    }
}

fn report_unavailable(ctx: &mut CheckingContext<'_>, test: &TypeTestExpr, reason: RuntimeUnavailable) -> Option<crate::identity::DiagnosticCauseId> {
    report_unavailable_at(ctx, test.range, reason)
}

fn report_unavailable_at(ctx: &mut CheckingContext<'_>, range: SourceRange, reason: RuntimeUnavailable) -> Option<crate::identity::DiagnosticCauseId> {
    let (code, message) = match reason {
        RuntimeUnavailable::ErasedSpecialization(member) => (
            DiagnosticCode::TypeTestErasedSpecialization,
            format!(
                "cannot test this value against `{}` at runtime: the runtime value identifies its class, but its type-argument specialization is erased here",
                ctx.store.format_type(member)
            ),
        ),
        RuntimeUnavailable::MissingWitness(member) => (
            DiagnosticCode::TypeTestMissingTypeWitness,
            format!(
                "runtime membership against `{}` cannot be established: this context carries no runtime witness for it",
                ctx.store.format_type(member)
            ),
        ),
        RuntimeUnavailable::Structural(member) => (
            DiagnosticCode::TypeTestStructuralTestUnavailable,
            format!(
                "structural membership against `{}` cannot be validated from authoritative runtime evidence",
                ctx.store.format_type(member)
            ),
        ),
        RuntimeUnavailable::Other(member) => (
            DiagnosticCode::TypeTestRuntimeTestUnavailable,
            format!(
                "membership against `{}` is not statically decided and has no sound runtime test",
                ctx.store.format_type(member)
            ),
        ),
    };
    ctx.emit_diagnostic(SemanticDiagnostic::error_in(ctx.current_module.clone(), code, message, range))
}

fn warn_constant(ctx: &mut CheckingContext<'_>, test: &TypeTestExpr, subject: Option<TypeId>, target: TypeId, value: bool) {
    let subject = subject.map(|ty| ctx.store.format_type(ty)).unwrap_or_else(|| "Dynamic".to_string());
    let target = ctx.store.format_type(target);
    let (code, message) = if value {
        (
            DiagnosticCode::TypeTestAlwaysTrue,
            format!("type test is always true: `{subject}` is a subtype of `{target}`"),
        )
    } else {
        (
            DiagnosticCode::TypeTestAlwaysFalse,
            format!("type test can never succeed: `{subject}` and `{target}` are disjoint"),
        )
    };
    ctx.emit_diagnostic(SemanticDiagnostic::warning_in(ctx.current_module.clone(), code, message, test.range));
}

/// Returns whether `declaration` participates in the single-inheritance
/// runtime class hierarchy. Traits have no superclass edge, so only classes
/// rooted at `Any` qualify.
pub(crate) fn is_runtime_class(hierarchy: &dyn TypeHierarchy, declaration: &DeclarationId) -> bool {
    *declaration == crate::core_surface::universe_declaration(telos_native_meta::UniverseKey::Any) || hierarchy.superclass(declaration).is_some()
}

/// The runtime class declaration whose instances include every inhabitant
/// of `ty`, when one is known.
fn class_bound(store: &TypeStore, ty: TypeId) -> Option<DeclarationId> {
    store.nominal_origin_declaration(ty).cloned()
}

/// Proves `a & b == Never` (spec §5.3). Conservative: `false` means only
/// that no proof was found. Two runtime classes are disjoint when neither
/// inherits from the other, because class inheritance is single.
pub(crate) fn prove_disjoint(store: &TypeStore, hierarchy: &dyn TypeHierarchy, a: TypeId, b: TypeId) -> bool {
    match (store.get(a), store.get(b)) {
        (TypeData::Never, _) | (_, TypeData::Never) => true,
        (TypeData::Union(members), _) => members.iter().all(|member| prove_disjoint(store, hierarchy, *member, b)),
        (_, TypeData::Union(members)) => members.iter().all(|member| prove_disjoint(store, hierarchy, a, *member)),
        (TypeData::Intersection(members), _) => members.iter().any(|member| prove_disjoint(store, hierarchy, *member, b)),
        (_, TypeData::Intersection(members)) => members.iter().any(|member| prove_disjoint(store, hierarchy, a, *member)),
        (
            TypeData::ExactCase {
                variant: left_var,
                enum_type: left_enum,
            },
            TypeData::ExactCase {
                variant: right_var,
                enum_type: right_enum,
            },
        ) => left_var != right_var || prove_disjoint(store, hierarchy, *left_enum, *right_enum),
        _ => {
            let (Some(left), Some(right)) = (class_bound(store, a), class_bound(store, b)) else {
                return false;
            };
            is_runtime_class(hierarchy, &left)
                && is_runtime_class(hierarchy, &right)
                && !hierarchy.is_subclass(&left, &right)
                && !hierarchy.is_subclass(&right, &left)
        }
    }
}

/// Derives the trusted flow predicate of a checked type-test condition
/// (spec §25, §29). Only a certified [`TypeTestAnalysis`] grants refinement
/// authority; an ordinary method named `is` never does.
pub(crate) fn trusted_type_test_predicate(ctx: &mut CheckingContext<'_>, condition: &Expr, truth: bool) -> Option<TrustedFlowPredicate> {
    match condition {
        Expr::Unary(unary) if matches!(unary.op, UnaryOp::Not) => trusted_type_test_predicate(ctx, &unary.expr, !truth),
        Expr::TypeTest(test) => {
            let Expr::Var { value: name, .. } = &test.subject else { return None };
            let binding = ctx.lookup_binding_info(name)?.id;
            let analysis = ctx.type_tests.values().find(|analysis| analysis.source_range == test.range)?;
            let positive = truth != analysis.negated;
            match &analysis.target {
                CheckedMembershipTarget::StaticType(target) => {
                    let predicate = if positive {
                        FlowPredicate::IsInstance { binding, target: *target }
                    } else {
                        FlowPredicate::IsNotInstance { binding, target: *target }
                    };
                    Some(TrustedFlowPredicate {
                        predicate,
                        authority: PredicateAuthority::AuthoritativeObservation,
                    })
                }
                CheckedMembershipTarget::RuntimeBinding { upper_bound, .. } => {
                    // For a runtime-selected `TestOf<B>` target denoting R <: B,
                    // membership proves v ∈ R ⇒ v ∈ B (positive branch refines to
                    // A & B), whereas non-membership proves only v ∉ R, NOT v ∉ B.
                    if positive {
                        Some(TrustedFlowPredicate {
                            predicate: FlowPredicate::IsInstance { binding, target: *upper_bound },
                            authority: PredicateAuthority::AuthoritativeObservation,
                        })
                    } else {
                        None
                    }
                }
            }
        }
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::{record_row_is_ground, type_is_ground};
    use crate::field_key::FieldKey;
    use crate::identity::{DeclarationId, ModuleId, VariantId};
    use crate::scalar::StaticInt;
    use crate::traits::TraitRef;
    use crate::types::id::KindId;
    use crate::types::parameter::{GenericParameterMode, TypeParameterData, TypeParameterOwner};
    use crate::types::row::{AnonymousRecordRemainder, RecordRowField, RecordRowTail};
    use crate::types::store::{
        AnonymousTupleRemainder, CallableParameterType, CallableType, LabeledTypePackElement, PackTypeElement, StaticArgument, TupleTypeElement, TypeData,
        TypeStore,
    };
    use std::collections::HashSet;
    use telos_common::selector::Selector;

    #[test]
    fn runtime_test_carrier_bound_uses_canonical_identity_and_proper_argument() {
        let builtins = crate::typing_builtins::TypingBuiltins::shared().expect("canonical typing identities");
        let mut store = TypeStore::new();
        let kind = store.arrow_kind(Box::new([KindId::TYPE]), KindId::TYPE);
        let bound = store.unit();
        for (declaration, expected) in [
            (builtins.test_of.clone(), Some(bound)),
            (builtins.meta.clone(), Some(bound)),
            (builtins.subtype_of.clone(), None),
            (DeclarationId::new(ModuleId::universe_root(), "TestOf".into()), None),
        ] {
            let origin = store.nominal_form(declaration, kind);
            let applied = store.apply_type_form(origin, &[bound]).expect("proper carrier application");
            assert_eq!(super::runtime_test_carrier_bound(&store, applied), expected);
        }
        assert_eq!(super::runtime_test_carrier_bound(&store, store.type_classifier()), None);
    }

    #[test]
    fn type_is_ground_covers_structural_pack_exact_and_non_ground_forms() {
        let mut store = TypeStore::new();
        let module = ModuleId::universe_root();
        let owner = TypeParameterOwner::Declaration(DeclarationId::new(module.clone(), "Probe".into()));
        let t_param = store.intern_type_parameter(TypeParameterData::new(owner.clone(), 0, "T", KindId::TYPE));
        let t_ty = store.parameter_form(t_param);
        let p_param =
            store.intern_type_parameter(TypeParameterData::new(owner.clone(), 1, "P", KindId::TYPE_PACK).with_mode(GenericParameterMode::PositionalPack));
        let p_ty = store.parameter_form(p_param);
        let r_param = store.intern_type_parameter(TypeParameterData::new(owner, 2, "R", KindId::RECORD_ROW));

        let int_decl = DeclarationId::new(module.clone(), "Int".into());
        let box_decl = DeclarationId::new(module.clone(), "Box".into());
        let opt_decl = DeclarationId::new(module.clone(), "Opt".into());
        let tr_decl = DeclarationId::new(module, "Show".into());

        let int_ty = store.nominal_type(int_decl);
        let box_kind = store.arrow_kind(Box::new([KindId::TYPE]), KindId::TYPE);
        let box_form = store.nominal_form(box_decl, box_kind);
        let box_int = store.apply_type_form(box_form, &[int_ty]).expect("Box<Int>");
        let box_t = store.apply_type_form(box_form, &[t_ty]).expect("Box<T>");

        let exact_42 = store.exact_int(42);
        let const_7 = store.const_int(StaticInt::Small(7));
        let opt_kind = store.arrow_kind(Box::new([KindId::TYPE]), KindId::TYPE);
        let opt_form = store.nominal_form(opt_decl.clone(), opt_kind);
        let opt_int = store.apply_type_form(opt_form, &[int_ty]).expect("Opt<Int>");
        let opt_t = store.apply_type_form(opt_form, &[t_ty]).expect("Opt<T>");
        let some_var = VariantId::new(opt_decl, Selector::getter("Some").expect("Some"));
        let exact_case_ground = store.exact_case_type(&some_var, opt_int).expect("Opt<Int>::Some");
        let exact_case_param = store.exact_case_type(&some_var, opt_t).expect("Opt<T>::Some");

        let pos_pack = store.intern_with_kind(TypeData::TypePack(Box::new([int_ty])), KindId::TYPE_PACK);
        let pos_pack_open = store.intern_with_kind(TypeData::TypePack(Box::new([t_ty])), KindId::TYPE_PACK);
        let lab_pack = store.intern_with_kind(
            TypeData::LabeledTypePack(Box::new([LabeledTypePackElement {
                label: "x".into(),
                element: int_ty,
            }])),
            KindId::LABELED_TYPE_PACK,
        );
        let complete_ground = store.intern_with_kind(
            TypeData::CompleteTypePack {
                positionals: pos_pack,
                labeled: lab_pack,
            },
            KindId::COMPLETE_TYPE_PACK,
        );
        let complete_param = store.intern_with_kind(
            TypeData::CompleteTypePack {
                positionals: p_ty,
                labeled: lab_pack,
            },
            KindId::COMPLETE_TYPE_PACK,
        );
        let pack_concat = store.intern_with_kind(TypeData::TypePackConcat(Box::new([pos_pack])), KindId::TYPE_PACK);
        let lab_concat = store.intern_with_kind(TypeData::LabeledTypePackConcat(Box::new([lab_pack])), KindId::LABELED_TYPE_PACK);
        let tuple_from_packs = store.tuple_from_packs(pack_concat, lab_concat).expect("TupleFromPacks");
        let pack_from_packs = store.pack_from_packs(pos_pack, lab_pack).expect("PackFromPacks");
        let callable_from_packs = store.callable_from_packs(pos_pack, lab_pack, int_ty).expect("CallableFromPacks");
        let open_tuple_from_packs = store.tuple_from_packs(pos_pack_open, lab_pack).expect("open TupleFromPacks");
        let open_pack_from_packs = store.pack_from_packs(p_ty, lab_pack).expect("open PackFromPacks");
        let open_callable_from_packs = store.callable_from_packs(pos_pack, lab_pack, t_ty).expect("open CallableFromPacks");

        let closed_row = store
            .record_row_checked(vec![RecordRowField::symbol_required("a", int_ty)], RecordRowTail::Closed)
            .expect("closed row");
        let anon_typed_row = store
            .record_row_checked(
                Vec::new(),
                RecordRowTail::Anonymous(AnonymousRecordRemainder::Typed {
                    key_type: int_ty,
                    value_type: int_ty,
                }),
            )
            .expect("anon typed row");
        let anon_param_row = store
            .record_row_checked(
                Vec::new(),
                RecordRowTail::Anonymous(AnonymousRecordRemainder::Typed {
                    key_type: int_ty,
                    value_type: t_ty,
                }),
            )
            .expect("anon param row");
        let param_tail_row = store.record_row_checked(Vec::new(), RecordRowTail::Parameter(r_param)).expect("param row");
        let record_ground = store.record_type(anon_typed_row);
        let record_non_ground = store.record_type(anon_param_row);
        let row_kind = store.arrow_kind(Box::new([KindId::RECORD_ROW]), KindId::TYPE);
        let row_box = store.nominal_form(DeclarationId::new(ModuleId::universe_root(), "RowBox".into()), row_kind);
        let applied_closed_row = store.intern_with_kind(
            TypeData::Applied {
                origin: row_box,
                arguments: Box::new([StaticArgument::RecordRow(closed_row)]),
            },
            KindId::TYPE,
        );
        let applied_param_row = store.intern_with_kind(
            TypeData::Applied {
                origin: row_box,
                arguments: Box::new([StaticArgument::RecordRow(param_tail_row)]),
            },
            KindId::TYPE,
        );

        let existential = store.existential(TraitRef::new(tr_decl, Vec::new()), std::iter::empty());
        let callable_ground = store.callable(CallableType {
            parameters: Box::new([CallableParameterType::new(int_ty)]),
            return_type: int_ty,
        });
        let tuple_open_tail = store.open_tuple(
            Box::new([TupleTypeElement::unlabeled(int_ty)]),
            AnonymousTupleRemainder::None,
            AnonymousTupleRemainder::Typed(t_ty),
        );
        let pack_ground = store
            .open_pack(
                Box::new([PackTypeElement::unlabeled(int_ty)]),
                AnonymousTupleRemainder::None,
                AnonymousTupleRemainder::None,
            )
            .expect("pack");

        assert!(type_is_ground(&store, box_int, &mut HashSet::new()));
        assert!(!type_is_ground(&store, box_t, &mut HashSet::new()));
        assert!(type_is_ground(&store, exact_42, &mut HashSet::new()));
        assert!(type_is_ground(&store, const_7, &mut HashSet::new()));
        assert!(type_is_ground(&store, exact_case_ground, &mut HashSet::new()));
        assert!(!type_is_ground(&store, exact_case_param, &mut HashSet::new()));
        assert!(type_is_ground(&store, complete_ground, &mut HashSet::new()));
        assert!(!type_is_ground(&store, complete_param, &mut HashSet::new()));
        assert!(type_is_ground(&store, tuple_from_packs, &mut HashSet::new()));
        assert!(type_is_ground(&store, pack_from_packs, &mut HashSet::new()));
        assert!(type_is_ground(&store, callable_from_packs, &mut HashSet::new()));
        assert!(!type_is_ground(&store, open_tuple_from_packs, &mut HashSet::new()));
        assert!(!type_is_ground(&store, open_pack_from_packs, &mut HashSet::new()));
        assert!(!type_is_ground(&store, open_callable_from_packs, &mut HashSet::new()));
        assert!(record_row_is_ground(&store, closed_row, &mut HashSet::new()));
        assert!(type_is_ground(&store, record_ground, &mut HashSet::new()));
        assert!(!type_is_ground(&store, record_non_ground, &mut HashSet::new()));
        assert!(!record_row_is_ground(&store, param_tail_row, &mut HashSet::new()));
        assert!(type_is_ground(&store, applied_closed_row, &mut HashSet::new()));
        assert!(!type_is_ground(&store, applied_param_row, &mut HashSet::new()));
        assert!(!type_is_ground(&store, existential, &mut HashSet::new()));
        assert!(type_is_ground(&store, callable_ground, &mut HashSet::new()));
        assert!(!type_is_ground(&store, tuple_open_tail, &mut HashSet::new()));
        assert!(type_is_ground(&store, pack_ground, &mut HashSet::new()));
        let _ = FieldKey::symbol("a");
    }

    #[test]
    fn runtime_evidence_routes_ground_forms_to_reified_and_rejects_ungrounded() {
        use super::{RuntimeUnavailable, TypeTestRuntimeEvidence, runtime_evidence};
        use crate::checker::context::CheckingContext;
        use crate::declarations::{DeclarationTypeBinding, DeclarationTypeInfo, DeclarationTypeTable};
        use crate::types::annotation::SimpleTypeResolver;
        use crate::types::evidence::EvidenceStatus;
        use crate::types::parameter::{SelfRole, SelfTypeTerm};
        use crate::types::relation::MapTypeHierarchy;

        let mut store = TypeStore::new();
        let mut hierarchy = MapTypeHierarchy::new();
        let resolver = SimpleTypeResolver::new();
        let mut declarations = DeclarationTypeTable::new();
        let module = ModuleId::universe_root();
        let any_decl = crate::core_surface::universe_declaration(telos_native_meta::UniverseKey::Any);
        let int_decl = DeclarationId::new(module.clone(), "Int".into());
        let box_decl = DeclarationId::new(module.clone(), "Box".into());
        let opt_decl = DeclarationId::new(module.clone(), "Opt".into());
        let trait_decl = DeclarationId::new(module.clone(), "Show".into());

        hierarchy.insert(int_decl.clone(), any_decl.clone());
        hierarchy.insert(box_decl.clone(), any_decl.clone());
        hierarchy.insert(opt_decl.clone(), any_decl.clone());

        let box_kind = store.arrow_kind(Box::new([KindId::TYPE]), KindId::TYPE);
        let opt_kind = store.arrow_kind(Box::new([KindId::TYPE]), KindId::TYPE);
        let box_form = store.nominal_form(box_decl.clone(), box_kind);
        let opt_form = store.nominal_form(opt_decl.clone(), opt_kind);
        let int_ty = store.nominal_type(int_decl.clone());
        let trait_kind = store.arrow_kind(Box::new([KindId::TYPE]), KindId::TYPE);
        let trait_form = store.nominal_form(trait_decl.clone(), trait_kind);

        for (decl, form, kind) in [
            (int_decl, int_ty, KindId::TYPE),
            (box_decl.clone(), box_form, box_kind),
            (opt_decl.clone(), opt_form, opt_kind),
            (trait_decl, trait_form, trait_kind),
        ] {
            declarations.insert(DeclarationTypeInfo {
                declaration: decl,
                form,
                class_object_type: None,
                kind,
                binding: DeclarationTypeBinding::ordinary(),
                generic_binder_header: None,
                generic_signature: None,
                supertype_template: None,
            });
        }

        let pos_pack = store.intern_with_kind(TypeData::TypePack(Box::new([int_ty])), KindId::TYPE_PACK);
        let lab_pack = store.intern_with_kind(
            TypeData::LabeledTypePack(Box::new([LabeledTypePackElement {
                label: "x".into(),
                element: int_ty,
            }])),
            KindId::LABELED_TYPE_PACK,
        );
        let tuple_from_packs = store.tuple_from_packs(pos_pack, lab_pack).unwrap();
        let pack_from_packs = store.pack_from_packs(pos_pack, lab_pack).unwrap();
        let callable_from_packs = store.callable_from_packs(pos_pack, lab_pack, int_ty).unwrap();
        let exact_42 = store.exact_int(42);
        let const_7 = store.const_int(StaticInt::Small(7));
        let opt_int = store.apply_type_form(opt_form, &[int_ty]).unwrap();
        let some_var = VariantId::new(opt_decl, Selector::getter("Some").unwrap());
        let exact_case = store.exact_case_type(&some_var, opt_int).unwrap();

        let self_ty = store.intern_with_kind(
            TypeData::SelfType(SelfTypeTerm {
                owner: box_decl,
                side: crate::identity::DispatchSide::Instance,
                role: SelfRole::InstanceType,
            }),
            KindId::TYPE,
        );
        let box_self = store.apply_type_form(box_form, &[self_ty]).unwrap();
        let self_tuple_pack = store.intern_with_kind(TypeData::TypePack(Box::new([self_ty])), KindId::TYPE_PACK);
        let open_tuple_from_packs = store.tuple_from_packs(self_tuple_pack, lab_pack).unwrap();
        let open_pack_from_packs = store.pack_from_packs(self_tuple_pack, lab_pack).unwrap();
        let open_callable_from_packs = store.callable_from_packs(self_tuple_pack, lab_pack, int_ty).unwrap();
        let opt_self = store.apply_type_form(opt_form, &[self_ty]).unwrap();
        let open_exact_case = store.exact_case_type(&some_var, opt_self).unwrap();
        let trait_applied = store.apply_type_form(trait_form, &[int_ty]).unwrap();

        let mut ctx = CheckingContext::new(&mut store, &hierarchy, &resolver, &declarations, module);
        for ty in [tuple_from_packs, pack_from_packs, callable_from_packs, exact_42, const_7, exact_case] {
            assert!(
                matches!(runtime_evidence(&mut ctx, None, ty), Ok(TypeTestRuntimeEvidence::Reified { target, .. }) if target == ty),
                "expected Reified for {ty:?} ({})",
                ctx.store.format_type(ty)
            );
        }
        assert!(matches!(
            runtime_evidence(&mut ctx, None, box_self),
            Err(RuntimeUnavailable::ErasedSpecialization(_))
        ));
        for ty in [open_tuple_from_packs, open_pack_from_packs, open_callable_from_packs] {
            assert!(matches!(runtime_evidence(&mut ctx, None, ty), Err(RuntimeUnavailable::Structural(_))));
        }
        assert!(matches!(runtime_evidence(&mut ctx, None, open_exact_case), Err(RuntimeUnavailable::Other(_))));
        assert!(matches!(runtime_evidence(&mut ctx, None, trait_applied), Err(RuntimeUnavailable::Other(_))));
        let _ = EvidenceStatus::Established;
    }
}
