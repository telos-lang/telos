//! Expression type synthesis, bidirectional checking, and inference engine (Spec 04.5 / Wave 3).

use super::call::{
    ApplicationArgument, CallPremise, CallTargetAuthority, CallableApplicationTarget, DataConstructorShapeAdapter, StaticCallShape, UnionCallArm,
    UnresolvedApplicationReason, analyze_non_callable_invocation, analyze_unresolved_application, application_arguments, apply_resolved_callable,
    apply_union_resolved_call, callable_value_target, static_call_shape, structural_route_target,
};
use super::context::CheckingContext;
use super::expected::{ExpectationOrigin, ExpectedType};
use super::statement::check_statement;
use super::typed_expr::TypedExpression;
use crate::associated::AssociatedMemberId;
use crate::checker::analysis::{AnalysisStatus, SemanticDependency};
use crate::checker::associated::{
    AssociatedOwnerResolution, AssociatedResolution, AssociatedResolutionKind, BehavioralFamilySpec, CallableReferenceResolution,
    CallableReferenceResolutionKind, FamilyApplicationCandidate, FamilyApplicationResolution, FamilyApplicationSelection, check_reification_underconstrained,
    contains_any_type_parameter, contains_only_variant_constructor_parameters, resolve_associated_owner, resolve_bound_behavioral_family,
    resolve_effective_associated_family, specialize_associated_member,
};
use crate::checker::binding::{BindingConsistency, BindingWriteResult, reconcile_binding_relation};
use crate::checker::causal::CausalInvalidity;
use crate::checker::flow::FlowState;
use crate::data_semantics::{DataInfo, DataShape};
use crate::diagnostic::{DiagnosticCode, SemanticDiagnostic};
use crate::dispatch::{CallableParameter, CallableSemanticKind, CallableSignature, ResolvedDispatch, ResolvedDispatchResult};
use crate::identity::{DeclarationId, DispatchSide, ExpressionId, InvocationTargetId, ModuleId};
use crate::types::annotation::{ModuleRouteResolution, TypeResolver};
use crate::types::denotation::{AssociatedValueDenotation, BehavioralFamilyDenotation, CapturedBehavioralMember, SemanticDenotation};
use crate::types::environment::TypeView;
use crate::types::evidence::{DynamicReason, EvidenceOrigin, EvidenceStatus, TypeKnowledge, UnknownReason};
use crate::types::family::{FamilyMemberTypeKind, FamilyOperationShape};
use crate::types::id::{KindId, TypeId, TypeParameterId};
use crate::types::outcome::{BlockReason, DynamicBoundaryObligation, RelationOutcome};
use crate::types::relation::TypeHierarchy;
use crate::types::row::{RecordRowFormationError, RecordRowTail};
use crate::types::store::{CallableParameterType, CallableType, RecordTypeField, TupleTypeElement, TypeData, TypeStore};
use std::collections::HashMap;
use telos_ast::ast::{
    AssociatedInvokeExpr, AssociatedLookupExpr, AssociatedMemberSyntax, AssociatedNamedMode, BinaryExpr, BinaryOp, CallableReferenceExpr,
    CallableReferenceTarget, ComparisonChainExpr, Expr, GenericArgumentSyntax, GetPropertyExpr, IndexExpr, IsMembershipExpr, MapLiteralEntry, MapLiteralKey,
    MembershipExpr, MethodCallExpr, PackItem, PackLabel, ProductLabel, RecordLiteralEntry, RelationOp, SetIndexExpr, SetLiteralEntry, SetPropertyExpr,
    Statement, SymbolExpr, TupleLiteralEntry, TypeAnnotation, TypeAnnotationExpr, UnaryExpr, UnaryOp, UnqualifiedCallExpr,
};
use telos_common::range::SourceRange;
use telos_common::selector::{Selector, SelectorBase, SelectorKind, SelectorSlot};

/// Central entry point for bidirectional expression analysis (Spec 04.5 / E4).
pub fn analyze_expression(ctx: &mut CheckingContext<'_>, expr: &Expr, expected: &ExpectedType) -> TypedExpression {
    analyze_expression_with_publication(ctx, expr, expected, Default::default())
}

/// Carries contextual ownership even when a provisional expectation has
/// already materialized into a proper type. It is not an ambient lexical gate.
pub(crate) fn analyze_expression_with_publication(
    ctx: &mut CheckingContext<'_>,
    expr: &Expr,
    expected: &ExpectedType,
    dependencies: super::sequence_publication::PublicationDependencies,
) -> TypedExpression {
    analyze_expression_with_publication_for_argument(ctx, expr, expected, dependencies, false)
}

/// A directly row-constrained call argument uses the expectation to guide
/// its expression, but the owning application supplies the actual row
/// equation and field obligations. Avoid a competing whole-record subtype
/// constraint from this expression's completion.
pub(crate) fn analyze_expression_with_publication_for_argument(
    ctx: &mut CheckingContext<'_>,
    expr: &Expr,
    expected: &ExpectedType,
    mut dependencies: super::sequence_publication::PublicationDependencies,
    row_constraint_owned_by_application: bool,
) -> TypedExpression {
    let saved_consumed = ctx.take_consumed_proof_dependencies();
    let algebraic_expected = super::algebraic_realization::arithmetic_region_expected(ctx, expr, expected);
    let effective_expected = algebraic_expected.as_ref().unwrap_or(expected);
    let expr_id = ctx.alloc_expression_id();
    ctx.note_case_call_transfer_expression(expr_id);
    let missing_inference_owner = match expected {
        ExpectedType::Inference { context, .. } => match (ctx.inference_session(*context), ctx.current_inference_frame(*context)) {
            (Some(_), Some(frame)) => {
                dependencies.insert(super::sequence_publication::PublicationOwner(*context, frame));
                false
            }
            _ => true,
        },
        _ => false,
    };
    ctx.sequence_publication.expression_dependencies.insert(expr_id, dependencies);
    ctx.push_expression_owner(expr_id);
    let mut typed = if missing_inference_owner {
        missing_inference_owner_expr(ctx, expr.range())
    } else {
        analyze_expression_inner(ctx, expr, effective_expected)
    };
    let direct_consumed = ctx.take_consumed_proof_dependencies();
    typed.proof_dependencies.extend(&direct_consumed);
    ctx.restore_consumed_proof_dependencies(saved_consumed);
    finish_expression_analysis(
        ctx,
        expr_id,
        expr,
        expected,
        effective_expected,
        &mut typed,
        row_constraint_owned_by_application,
    );
    typed
}

#[cold]
#[inline(never)]
fn missing_inference_owner_expr(ctx: &mut CheckingContext<'_>, range: SourceRange) -> TypedExpression {
    let incident = ctx.publish_analysis_incident("inference expectation has no active query-local owner");
    let cause = ctx
        .emit_diagnostic(SemanticDiagnostic::error_in(
            ctx.current_module.clone(),
            DiagnosticCode::AnalysisInternalFailure,
            "inference expectation has no active owner",
            range,
        ))
        .expect("internal-failure diagnostic has a cause");
    let mut typed = TypedExpression::unknown(UnknownReason::InferenceBlocked).with_status(AnalysisStatus::InternalFailure(incident));
    typed.invalidate(cause);
    typed
}

// Publication and explanation temporaries are needed after child analysis.
// Keep them out of each live recursive descent frame.
#[inline(never)]
fn finish_expression_analysis(
    ctx: &mut CheckingContext<'_>,
    expr_id: crate::identity::ExpressionId,
    expr: &Expr,
    expected: &ExpectedType,
    effective_expected: &ExpectedType,
    typed: &mut TypedExpression,
    row_constraint_owned_by_application: bool,
) {
    typed.publication_dependencies.extend(ctx.sequence_dependencies());
    ctx.record_sequence_dependencies(&typed.publication_dependencies);
    if let Some(cause_id) = ctx.pop_expression_owner(expr_id) {
        typed.invalidate(cause_id);
    }
    if !typed.status.allows_sequence_publication() || !matches!(typed.causal_invalidity, CausalInvalidity::Clean) {
        ctx.reject_sequence_expression(expr_id);
    } else if typed.knowledge.ty().is_none() {
        // Collection literal plans require an exact result type, but Tuple
        // execution authority can remain valid at a Dynamic boundary: scalar
        // payload types are optional and lowering still needs source-order,
        // label-reservation and expansion admission authority.
        ctx.reject_sequence_literal_expression(expr_id);
    }

    super::algebraic_realization::apply_contextual_realization(ctx, expr_id, expr, effective_expected, typed);

    if let (Some(expected_ty), Some(origin)) = (expected.ty(), expected.origin()) {
        let requirement = crate::explain::ExplanationStep::TypeRequirement {
            expected: expected_ty,
            origin,
            source: Some(crate::diagnostic::SemanticSourceSpan::new(ctx.current_module.clone(), expr.range())),
        };
        let requirement_id = ctx.record_derivation(
            requirement,
            crate::explain::DerivationRule::TypeRequirement,
            EvidenceStatus::Established,
            EvidenceOrigin::DeveloperAnnotation,
            vec![
                crate::explain::EvidenceRef::SourceSpan(expr.range()),
                crate::explain::EvidenceRef::TypeId(expected_ty),
            ],
            Vec::new(),
        );
        typed.explanation_parents.push(requirement_id);
    }

    if let ExpectedType::Inference { context, term, .. } = expected {
        if let Some(actual_ty) = typed.knowledge.ty() {
            // The application handles this known record via its dedicated
            // row constraint path. A whole-record subtype would be retried
            // against the first argument's already-solved remainder before
            // the next row equation can report a correlation conflict.
            let row_owned = row_constraint_owned_by_application && matches!(ctx.store.get(actual_ty), TypeData::Record(_));
            if !row_owned && let Some(session) = ctx.inference_session(*context) {
                let in_scope = |param, decl: &DeclarationId| ctx.is_declaration_type_parameter_in_scope(param, decl);
                let empty_subst = std::collections::HashMap::new();
                let empty_rows = std::collections::HashMap::new();
                let actual_term =
                    if crate::checker::inference::InferenceSession::type_has_unbound_exact_case(actual_ty, &empty_subst, &empty_rows, &in_scope, ctx.store) {
                        let frame = ctx.current_inference_frame(*context).unwrap_or_else(|| session.borrow_mut().root_frame());
                        session
                            .borrow_mut()
                            .type_id_to_inference_for_argument(actual_ty, frame, &empty_subst, &in_scope, ctx.store)
                    } else {
                        crate::checker::inference::InferenceTerm::Canonical(actual_ty)
                    };
                let actual_term = if typed.fresh_exact_case && !super::typed_expr::expected_preserves_exact_case(ctx.store, expected) {
                    match actual_term {
                        crate::checker::inference::InferenceTerm::ExactCase { enum_type, .. } => *enum_type,
                        crate::checker::inference::InferenceTerm::Canonical(ty) => {
                            crate::checker::inference::InferenceTerm::Canonical(super::typed_expr::widen_exact_case_type(ctx.store, ty))
                        }
                        other => other,
                    }
                } else {
                    actual_term
                };
                session.borrow_mut().add_constraint(
                    crate::checker::inference::InferenceRelation::Subtype(actual_term, term.clone()),
                    crate::checker::inference::ConstraintOrigin::Explicit,
                    None,
                );
            }
        }
    }

    let step = match &typed.knowledge {
        TypeKnowledge::Known(_) => {
            let ty = typed.knowledge.ty().expect("known expression has type");
            match expr {
                Expr::Int { .. } | Expr::Float { .. } | Expr::Imaginary { .. } | Expr::String { .. } | Expr::Char { .. } | Expr::Boolean { .. } => {
                    crate::explain::ExplanationStep::Literal { expression: expr_id, ty }
                }
                Expr::Var { value, .. } => match ctx.lookup_binding_info(value) {
                    Some(info) => crate::explain::ExplanationStep::BindingRead {
                        expression: expr_id,
                        binding: info.id,
                        knowledge: typed.knowledge.clone(),
                    },
                    None => crate::explain::ExplanationStep::ExpressionResult {
                        expression: expr_id,
                        knowledge: typed.knowledge.clone(),
                    },
                },
                Expr::MethodCall(_) => match typed.callable.clone() {
                    Some(callable) => crate::explain::ExplanationStep::MethodCall {
                        call: expr_id,
                        callable,
                        return_ty: ty,
                    },
                    None => crate::explain::ExplanationStep::UnresolvedCall { call: expr_id, return_ty: ty },
                },
                // `Type(...)` and `function(...)` select a callable just as a
                // qualified send does, so they keep the same return evidence.
                Expr::UnqualifiedCall(_) => match typed.callable.clone() {
                    Some(callable) => crate::explain::ExplanationStep::MethodCall {
                        call: expr_id,
                        callable,
                        return_ty: ty,
                    },
                    None => crate::explain::ExplanationStep::ExpressionResult {
                        expression: expr_id,
                        knowledge: typed.knowledge.clone(),
                    },
                },
                Expr::BracketLiteral(_) => match ctx.sequence_local_resolution(expr_id) {
                    Some(resolution) => crate::explain::ExplanationStep::CollectionSynthesis {
                        expression: expr_id,
                        kind: match resolution.family {
                            super::analysis::SequenceLiteralFamily::List => crate::explain::CollectionKind::List,
                            super::analysis::SequenceLiteralFamily::Array => crate::explain::CollectionKind::Array,
                            super::analysis::SequenceLiteralFamily::Vector => crate::explain::CollectionKind::Vector,
                        },
                        element_types: Box::new([resolution.element_type]),
                        result: resolution.result_type,
                    },
                    None => crate::explain::ExplanationStep::ExpressionResult {
                        expression: expr_id,
                        knowledge: typed.knowledge.clone(),
                    },
                },
                Expr::SetLiteral(_) => crate::explain::ExplanationStep::CollectionSynthesis {
                    expression: expr_id,
                    kind: crate::explain::CollectionKind::Set,
                    element_types: Box::new([]),
                    result: ty,
                },
                Expr::MapLiteral(_) => crate::explain::ExplanationStep::CollectionSynthesis {
                    expression: expr_id,
                    kind: crate::explain::CollectionKind::Map,
                    element_types: Box::new([]),
                    result: ty,
                },
                Expr::TupleLiteral(_) => crate::explain::ExplanationStep::CollectionSynthesis {
                    expression: expr_id,
                    kind: crate::explain::CollectionKind::Tuple,
                    element_types: Box::new([]),
                    result: ty,
                },
                Expr::RecordLiteral(_) => crate::explain::ExplanationStep::CollectionSynthesis {
                    expression: expr_id,
                    kind: crate::explain::CollectionKind::Record,
                    element_types: Box::new([]),
                    result: ty,
                },
                _ => crate::explain::ExplanationStep::ExpressionResult {
                    expression: expr_id,
                    knowledge: typed.knowledge.clone(),
                },
            }
        }
        TypeKnowledge::Unknown(reason) => crate::explain::ExplanationStep::UnknownBoundary {
            reason: reason.clone(),
            source: Some(expr.range()),
        },
        TypeKnowledge::Dynamic(reason) => crate::explain::ExplanationStep::DynamicBoundary {
            reason: reason.clone(),
            source: Some(expr.range()),
        },
    };
    let rule = step.derivation_rule();
    let mut ev = vec![crate::explain::EvidenceRef::SourceSpan(expr.range())];
    if let Some(ty) = typed.knowledge.ty() {
        ev.push(crate::explain::EvidenceRef::TypeId(ty));
    }
    let status = typed.knowledge.status().unwrap_or(EvidenceStatus::Assumed);
    let origin = typed.knowledge.origin().unwrap_or(EvidenceOrigin::Syntax);
    let explanation_id = Some(ctx.record_derivation(step, rule, status, origin, ev, typed.explanation_parents.clone()));
    ctx.record_call_dependency(typed.causal_invalidity, explanation_id);
    typed.expression_id = Some(expr_id);
    let interpolation_site = match expr {
        Expr::GetProperty(get) => get.interpolation_site,
        _ => None,
    };
    ctx.resolve_call_boundary(expr_id, expected.ty().or_else(|| effective_expected.ty()), typed.callable.is_some());
    // Record the operation from the actual expression, independently of
    // case-trait selection. A certificate cannot create this identity.
    let checked_case_operator = match expr {
        Expr::Binary(binary) => checked_case_operator(&binary.op),
        _ => None,
    };
    ctx.publish_expression_analysis(expr_id, expr.range(), interpolation_site, checked_case_operator, typed, explanation_id);
}

/// Propagates only the provenance of an expectation derived from this result.
fn analyze_contextual_expression(ctx: &mut CheckingContext<'_>, expr: &Expr, expected: &ExpectedType) -> TypedExpression {
    let dependencies = if expected.is_none() {
        Default::default()
    } else {
        ctx.sequence_dependencies()
    };
    analyze_expression_with_publication(ctx, expr, expected, dependencies)
}

/// Bidirectionally checks an expression against an expected type.
pub fn check_expr(ctx: &mut CheckingContext<'_>, expr: &Expr, expected: &ExpectedType) -> TypeKnowledge {
    check_typed_expr(ctx, expr, expected).knowledge
}

/// Bidirectionally checks a typed expression against an expected type, recording a TypeMismatch diagnostic on refutation.
pub fn check_typed_expr(ctx: &mut CheckingContext<'_>, expr: &Expr, expected: &ExpectedType) -> TypedExpression {
    check_typed_expr_with_publication(ctx, expr, expected, Default::default())
}

pub(crate) fn check_typed_expr_with_publication(
    ctx: &mut CheckingContext<'_>,
    expr: &Expr,
    expected: &ExpectedType,
    dependencies: super::sequence_publication::PublicationDependencies,
) -> TypedExpression {
    let mut typed = analyze_expression_with_publication(ctx, expr, expected, dependencies);
    if let Some(expected_ty) = expected.ty() {
        let application = ctx.apply_knowledge_against_type_owned(
            &typed.knowledge,
            expected_ty,
            DiagnosticCode::TypeMismatch,
            "expression does not match expected type",
            expr.range(),
            typed.expression_id.expect("analyzed expression has expression identity"),
        );
        if application.outcome.is_refuted() {
            if let Some(analysis) = typed.expression_id.and_then(|id| ctx.expressions.get(&id)) {
                typed.status = analysis.status.clone();
                typed.causal_invalidity = analysis.causal_invalidity;
            }
            if let Some(expression) = typed.expression_id {
                ctx.reject_sequence_expression(expression);
            }
        }
    }
    typed
}

/// Synthesizes epistemic type knowledge for an expression.
pub fn synthesize_expr(ctx: &mut CheckingContext<'_>, expr: &Expr) -> TypeKnowledge {
    analyze_expression(ctx, expr, &ExpectedType::None).knowledge
}

/// Synthesizes a full [`TypedExpression`] with type knowledge, constraints, and provenance.
pub fn synthesize_typed_expr(ctx: &mut CheckingContext<'_>, expr: &Expr) -> TypedExpression {
    analyze_expression(ctx, expr, &ExpectedType::None)
}

fn analyze_expression_inner(ctx: &mut CheckingContext<'_>, expr: &Expr, expected: &ExpectedType) -> TypedExpression {
    // Keep the recursive arithmetic dispatch outside the large match below.
    // In debug builds its other branches' temporaries otherwise occupy every
    // binary frame, even though those branches are never evaluated.
    match expr {
        Expr::Binary(binary) => synthesize_binary_expr(ctx, binary, expected),
        _ => analyze_non_binary_expression(ctx, expr, expected),
    }
}

fn module_descriptor_type(ctx: &mut CheckingContext<'_>, module_id: &crate::identity::ModuleId) -> TypeId {
    let key = if module_id.path.is_root() {
        telos_native_meta::UniverseKey::Package
    } else {
        telos_native_meta::UniverseKey::Module
    };
    let decl = crate::core_surface::identity::universe_declaration(key);
    ctx.instance_type_of(&decl).unwrap_or_else(|| ctx.store.nominal(decl))
}

fn module_call_premise(ctx: &mut CheckingContext<'_>, module_id: &crate::identity::ModuleId) -> CallPremise {
    let module_ty = module_descriptor_type(ctx, module_id);
    CallPremise::established(TypeKnowledge::established(module_ty, EvidenceOrigin::DeclarationSemantics))
}

/// An earlier argument may have solved the receiver of an associated
/// projection since this callback's expected signature was constructed.
/// Normalize before binding a parameter so its body sees the solved type.
fn contextual_parameter_type(ctx: &mut CheckingContext<'_>, expected: &ExpectedType) -> Option<TypeId> {
    let ty = expected.ty().or_else(|| match expected {
        ExpectedType::Inference { context, term, .. } => ctx
            .inference_session(*context)
            .and_then(|session| session.borrow().materialize_for_expected(term, ctx.store)),
        _ => None,
    })?;
    if super::call::mentions_associated_projection(ctx.store, ty) {
        return super::iteration::normalize_projection(ctx, ty).type_id().or(Some(ty));
    }
    Some(ty)
}

fn analyze_non_binary_expression(ctx: &mut CheckingContext<'_>, expr: &Expr, expected: &ExpectedType) -> TypedExpression {
    match expr {
        // --- 1. Primitive Literals ---
        Expr::Int { range, .. } => {
            let int_decl = ctx.core_ids.int.clone();
            if let Some(ty) = ctx.core_type(&int_decl) {
                TypedExpression::established(ty, EvidenceOrigin::Syntax, *range)
            } else {
                TypedExpression::unknown(UnknownReason::SuppressedByInvalidCause)
            }
        }
        Expr::Float { range, .. } => {
            let float_decl = ctx.core_ids.float.clone();
            if let Some(ty) = ctx.core_type(&float_decl) {
                TypedExpression::established(ty, EvidenceOrigin::Syntax, *range)
            } else {
                TypedExpression::unknown(UnknownReason::SuppressedByInvalidCause)
            }
        }
        Expr::Imaginary { .. } => TypedExpression::unknown(UnknownReason::UncheckedExpression),
        Expr::String { range, .. } => {
            let string_decl = ctx.core_ids.string.clone();
            if let Some(ty) = ctx.core_type(&string_decl) {
                TypedExpression::established(ty, EvidenceOrigin::Syntax, *range)
            } else {
                TypedExpression::unknown(UnknownReason::SuppressedByInvalidCause)
            }
        }
        Expr::Char { range, .. } => {
            let char_decl = ctx.core_ids.char_.clone();
            if let Some(ty) = ctx.core_type(&char_decl) {
                TypedExpression::established(ty, EvidenceOrigin::Syntax, *range)
            } else {
                TypedExpression::unknown(UnknownReason::SuppressedByInvalidCause)
            }
        }
        Expr::Boolean { range, .. } => {
            let bool_decl = ctx.core_ids.bool_.clone();
            if let Some(ty) = ctx.core_type(&bool_decl) {
                TypedExpression::established(ty, EvidenceOrigin::Syntax, *range)
            } else {
                TypedExpression::unknown(UnknownReason::SuppressedByInvalidCause)
            }
        }
        Expr::Symbol(s) => synthesize_symbol_expr(ctx, s),

        // --- 2. Variables and Identifiers ---
        Expr::Var { value, range } => {
            if let Some(intrinsic) = crate::bottom_intrinsic::BottomIntrinsic::from_name(value) {
                ctx.emit_diagnostic(SemanticDiagnostic::error_in(
                    ctx.current_module.clone(),
                    DiagnosticCode::NameUnresolved,
                    format!("{} is a reserved call form and cannot be used as a value", intrinsic.name()),
                    *range,
                ));
                return TypedExpression::unknown(UnknownReason::UnresolvedName(value.as_str().into()));
            }
            if let Some(fact) = ctx.lookup_local(value) {
                let mut typed = TypedExpression::new(fact.knowledge.clone().with_range(*range));
                // Reading a `Dynamic` binding crosses no boundary. The send or
                // relation that later relies on the value records its own.
                typed.status = AnalysisStatus::Ready;
                typed.denotation = fact.denotation;
                if let Some(info) = ctx.lookup_binding_info(value) {
                    let binding_id = info.id;
                    if let Some(import_id) = ctx.imported_source_bindings.get(&binding_id).cloned() {
                        ctx.record_import_phase(&import_id, telos_modules::graph::DependencyPhase::Runtime);
                    }
                    typed.binding_read = Some(binding_id);
                    typed.local_type = ctx.local_binding_type(binding_id).cloned();
                    if let Some(local_type) = typed.local_type.clone() {
                        ctx.record_local_capture(binding_id, local_type);
                    }
                    ctx.open_narrowed_existential_read(binding_id, &typed.knowledge, *range);
                    if let Some(state) = ctx.flow.get_binding(binding_id) {
                        typed.causal_invalidity = state.causal_invalidity;
                        if let Some(explanation) = state.explanation {
                            typed.explanation_parents.push(explanation);
                        }
                        let is_cross_boundary = ctx.is_enclosing_closure_binding(binding_id);
                        let safety = if is_cross_boundary {
                            if state.mutable {
                                crate::checker::flow::BindingReadSafety::RuntimeCheckRequired
                            } else {
                                crate::checker::flow::BindingReadSafety::ProvenInitialized
                            }
                        } else {
                            match state.initialization {
                                crate::checker::flow::InitializationState::DefinitelyInitialized => crate::checker::flow::BindingReadSafety::ProvenInitialized,
                                crate::checker::flow::InitializationState::Uninitialized => {
                                    let diag = crate::diagnostic::SemanticDiagnostic::error_in(
                                        ctx.current_module.clone(),
                                        DiagnosticCode::UninitializedBindingRead,
                                        format!("binding `{value}` is read before it is initialized"),
                                        *range,
                                    );
                                    if let Some(cause) = ctx.emit_diagnostic(diag) {
                                        typed.invalidate(cause);
                                    }
                                    crate::checker::flow::BindingReadSafety::DefinitelyUninitialized
                                }
                                crate::checker::flow::InitializationState::MaybeInitialized => crate::checker::flow::BindingReadSafety::RuntimeCheckRequired,
                            }
                        };
                        typed.binding_read_safety = Some(safety);
                    }
                }
                typed
            } else if value.as_str() == "__module__" {
                // Lexical context intrinsic: the module whose code is being
                // checked, typed like a module descriptor (telos-core binds
                // the same name at runtime).
                let module_id = ctx.current_module.clone();
                let key = if module_id.path.is_root() {
                    telos_native_meta::UniverseKey::Package
                } else {
                    telos_native_meta::UniverseKey::Module
                };
                let decl = crate::core_surface::identity::universe_declaration(key);
                let module_type = ctx.instance_type_of(&decl).unwrap_or_else(|| ctx.store.nominal(decl));
                TypedExpression::established(module_type, EvidenceOrigin::DeclarationSemantics, *range)
                    .with_denotation(SemanticDenotation::ModuleDescriptor(module_id))
            } else if let Some(module_id) = ctx.resolver.resolve_module_alias(&ctx.current_module, value) {
                // A lexically imported module alias shadows prelude/type names
                // with the same spelling. This is particularly important for
                // aliases such as Data, which otherwise resolve to the
                // Universe Data classifier and turn a module member call into
                // a class send.
                if let Some(import_id) = ctx.resolver.resolve_import_binding_id(&ctx.current_module, value) {
                    ctx.record_import_phase(&import_id, telos_modules::graph::DependencyPhase::Runtime);
                }
                let module_type = module_descriptor_type(ctx, &module_id);
                TypedExpression::established(module_type, EvidenceOrigin::DeclarationSemantics, *range)
                    .with_denotation(SemanticDenotation::ModuleDescriptor(module_id))
            } else if let Some(decl) = ctx.resolve_type_name(value) {
                if let Some(import_id) = ctx.resolver.resolve_import_binding_id(&ctx.current_module, value) {
                    ctx.record_import_phase(&import_id, telos_modules::graph::DependencyPhase::Runtime);
                }
                let canonical_form = crate::typing_builtins::TypingBuiltins::shared().and_then(|builtins| match builtins.classify(&decl)? {
                    crate::typing_builtins::TypingBuiltin::Any => Some(ctx.store.any()),
                    crate::typing_builtins::TypingBuiltin::Never => Some(ctx.store.never()),
                    crate::typing_builtins::TypingBuiltin::TypeAlias => Some(ctx.store.type_classifier()),
                    _ => None,
                });
                if let Some(form) = canonical_form {
                    let classifier = ctx.store.type_form(ctx.store.kind_of(form));
                    TypedExpression::established(classifier, EvidenceOrigin::DeclarationSemantics, *range).with_denotation(SemanticDenotation::TypeForm(form))
                } else if let Some(info) = ctx.declaration_info(&decl) {
                    if let Some(class_object_type) = info.class_object_type {
                        TypedExpression::established(class_object_type, EvidenceOrigin::DeclarationSemantics, *range)
                            .with_denotation(SemanticDenotation::TypeForm(info.form))
                    } else {
                        TypedExpression::unknown(UnknownReason::SuppressedByInvalidCause)
                    }
                } else if let Some(form) = ctx.resolver.resolve_alias_form(&decl) {
                    let Some(value_type) = type_form_descriptor_type(ctx, form) else {
                        return TypedExpression::unknown(UnknownReason::SuppressedByInvalidCause);
                    };
                    TypedExpression::established(value_type, EvidenceOrigin::DeclarationSemantics, *range).with_denotation(SemanticDenotation::TypeForm(form))
                } else if ctx.resolver.static_case_tracking().resolve_trait_header(&decl).is_some() {
                    let mut typed = TypedExpression::unknown(UnknownReason::SuppressedByInvalidCause);
                    if let Some(cause) = ctx.emit_diagnostic(SemanticDiagnostic::error_in(
                        ctx.current_module.clone(),
                        DiagnosticCode::AnnotationUnsupported,
                        format!("trait `{}` is a capability, not a proper type value", decl.name),
                        *range,
                    )) {
                        typed.invalidate(cause);
                    }
                    typed
                } else {
                    TypedExpression::unknown(UnknownReason::SuppressedByInvalidCause)
                }
            } else if let Some(param_ty) = ctx.resolve_type_parameter(value) {
                // Value-classified parameters evaluate to inhabitants of their
                // classifier. Keep the parameter denotation for reification:
                // lowering uses it to load the owner-qualified runtime value.
                let value_classifier = match ctx.store.get(param_ty) {
                    TypeData::Parameter(parameter) => ctx.store.type_parameter(*parameter).value_classifier,
                    _ => None,
                };
                let classifier = if let Some(classifier) = value_classifier {
                    classifier
                } else if ctx.current_static_body_owner.is_some() {
                    ctx.store.type_form(ctx.store.kind_of(param_ty))
                } else {
                    param_ty
                };
                TypedExpression::established(classifier, EvidenceOrigin::DeclarationSemantics, *range).with_denotation(SemanticDenotation::TypeForm(param_ty))
            } else if let Ok(selector) = Selector::getter(value) {
                let callable = crate::identity::CallableId::new(
                    crate::identity::module_behavior_declaration(ctx.current_module.clone()),
                    selector.clone(),
                    DispatchSide::Instance,
                );
                ctx.record_semantic_dependency(SemanticDependency::ModuleBehaviorRoute(ctx.current_module.clone(), selector.clone()));
                if let Some(sig) = ctx.resolve_callable_signature(&callable) {
                    let projected = crate::checker::declaration_signature::project_semantic_signature(sig);
                    let target = CallableApplicationTarget::exact(callable, projected);
                    let current_mod = ctx.current_module.clone();
                    let premise = module_call_premise(ctx, &current_mod);
                    apply_resolved_callable(ctx, &target, &premise, &[], expected, *range).into()
                } else if let Some(binding) = ctx.resolve_imported_capability(value, &selector) {
                    ctx.record_import_phase(&binding.id, telos_modules::graph::DependencyPhase::Runtime);
                    match binding.target {
                        telos_modules::linker::SymbolicImportTarget::Function {
                            provider,
                            selector: canonical_selector,
                        } => {
                            let callable = crate::identity::CallableId::new(
                                crate::identity::module_behavior_declaration(provider.clone()),
                                canonical_selector.clone(),
                                DispatchSide::Instance,
                            );
                            if let Some(sig) = ctx.resolve_callable_signature(&callable) {
                                let projected = crate::checker::declaration_signature::project_semantic_signature(sig);
                                let target = CallableApplicationTarget::exact(callable, projected);
                                let premise = module_call_premise(ctx, &provider);
                                apply_resolved_callable(ctx, &target, &premise, &[], expected, *range).into()
                            } else {
                                ctx.record_unresolved_lexical_name(value.as_str(), *range);
                                TypedExpression::unknown(UnknownReason::UnresolvedName(value.as_str().into()))
                            }
                        }
                        telos_modules::linker::SymbolicImportTarget::Module(target_mod) => {
                            let module_type = module_descriptor_type(ctx, &target_mod);
                            TypedExpression::established(module_type, EvidenceOrigin::DeclarationSemantics, *range)
                                .with_denotation(SemanticDenotation::ModuleDescriptor(target_mod))
                        }
                        telos_modules::linker::SymbolicImportTarget::Binding { .. } => {
                            ctx.record_unresolved_lexical_name(value.as_str(), *range);
                            TypedExpression::unknown(UnknownReason::UnresolvedName(value.as_str().into()))
                        }
                    }
                } else if let Some(result) = synthesize_contextual_variant(ctx, value, &selector, None, expected, *range) {
                    result
                } else if let Some(result) = synthesize_implicit_self_getter(ctx, value, expected, *range) {
                    result
                } else if let Some(result) = synthesize_prelude_option_variant(ctx, value, None, expected, *range) {
                    result
                } else {
                    ctx.record_unresolved_lexical_name(value.as_str(), *range);
                    TypedExpression::unknown(UnknownReason::UnresolvedName(value.as_str().into()))
                }
            } else {
                ctx.record_unresolved_lexical_name(value.as_str(), *range);
                TypedExpression::unknown(UnknownReason::UnresolvedName(value.as_str().into()))
            }
        }
        Expr::SelfVar { range } => {
            if matches!(ctx.receiver_context, crate::checker::context::ReceiverContext::Module { .. }) {
                ctx.emit_diagnostic(SemanticDiagnostic::error_in(
                    ctx.current_module.clone(),
                    DiagnosticCode::SelfOutsideMethod,
                    "`self` cannot be used inside a module function",
                    *range,
                ));
                return TypedExpression::unknown(UnknownReason::SuppressedByInvalidCause);
            }
            if let Some(self_ty) = ctx.receiver_value_override {
                TypedExpression::established(self_ty, EvidenceOrigin::Flow, *range)
            } else if let Some(class_decl) = ctx.current_class.clone() {
                if ctx.current_side == crate::identity::DispatchSide::Class {
                    if let Some(info) = ctx.declaration_info(&class_decl) {
                        if let Some(class_object_type) = info.class_object_type {
                            TypedExpression::established(class_object_type, EvidenceOrigin::Flow, *range)
                                .with_denotation(SemanticDenotation::TypeForm(info.form))
                        } else {
                            TypedExpression::unknown(UnknownReason::SuppressedByInvalidCause)
                        }
                    } else {
                        TypedExpression::unknown(UnknownReason::SuppressedByInvalidCause)
                    }
                } else {
                    let Some(ty) = ctx.instance_type_of(&class_decl) else {
                        return TypedExpression::unknown(UnknownReason::SuppressedByInvalidCause);
                    };
                    TypedExpression::established(ty, EvidenceOrigin::Flow, *range)
                }
            } else {
                TypedExpression::unknown(UnknownReason::SuppressedByInvalidCause)
            }
        }
        Expr::SelfClass { range } => {
            if matches!(ctx.receiver_context, crate::checker::context::ReceiverContext::Module { .. }) {
                ctx.emit_diagnostic(SemanticDiagnostic::error_in(
                    ctx.current_module.clone(),
                    DiagnosticCode::SelfTypeOutsideClass,
                    "`Self` cannot be used inside a module function",
                    *range,
                ));
                return TypedExpression::unknown(UnknownReason::SuppressedByInvalidCause);
            }
            let Some(class_decl) = ctx.current_class.clone() else {
                return TypedExpression::unknown(UnknownReason::SuppressedByInvalidCause);
            };
            let Some(class_object_type) = ctx.declaration_info(&class_decl).and_then(|info| info.class_object_type) else {
                return TypedExpression::unknown(UnknownReason::SuppressedByInvalidCause);
            };
            let Some(class_form) = ctx.declaration_form_with_parameters(&class_decl) else {
                return TypedExpression::unknown(UnknownReason::SuppressedByInvalidCause);
            };
            TypedExpression::established(class_object_type, EvidenceOrigin::Flow, *range).with_denotation(SemanticDenotation::TypeForm(class_form))
        }
        Expr::SuperVar { range } => {
            if matches!(ctx.receiver_context, crate::checker::context::ReceiverContext::Module { .. }) {
                ctx.emit_diagnostic(SemanticDiagnostic::error_in(
                    ctx.current_module.clone(),
                    DiagnosticCode::SuperOutsideMethod,
                    "`super` cannot be used inside a module function",
                    *range,
                ));
                return TypedExpression::unknown(UnknownReason::SuppressedByInvalidCause);
            }
            if ctx.trait_surface.is_some() {
                return TypedExpression::unknown(UnknownReason::SuppressedByInvalidCause);
            }
            if let Some(class_decl) = ctx.current_class.clone() {
                let side = ctx.current_side;
                let lookup = crate::dispatch::DispatchLookup::Super {
                    defining_class: class_decl.clone(),
                    side,
                };
                if side == crate::identity::DispatchSide::Class {
                    if let Some(info) = ctx.declaration_info(&class_decl) {
                        if let Some(class_object_type) = info.class_object_type {
                            TypedExpression::established(class_object_type, EvidenceOrigin::Flow, *range)
                                .with_denotation(SemanticDenotation::TypeForm(info.form))
                                .with_dispatch_lookup(lookup)
                        } else {
                            TypedExpression::unknown(UnknownReason::SuppressedByInvalidCause).with_dispatch_lookup(lookup)
                        }
                    } else {
                        TypedExpression::unknown(UnknownReason::SuppressedByInvalidCause).with_dispatch_lookup(lookup)
                    }
                } else {
                    let Some(ty) = ctx.instance_type_of(&class_decl) else {
                        return TypedExpression::unknown(UnknownReason::SuppressedByInvalidCause).with_dispatch_lookup(lookup);
                    };
                    TypedExpression::established(ty, EvidenceOrigin::Flow, *range).with_dispatch_lookup(lookup)
                }
            } else {
                TypedExpression::unknown(UnknownReason::SuppressedByInvalidCause)
            }
        }
        Expr::Field { value, range, .. } => {
            if ctx.current_side == DispatchSide::Instance
                && let Some(crate::identity::CallableOwnerId::Variant(owner)) = ctx.current_callable.as_ref().map(|callable| &callable.owner).cloned()
                && let Some(info) = ctx.variant_info(&owner).cloned()
                && let Some(field) = info.fields.iter().find(|field| {
                    if field.local_name.starts_with('_') {
                        field.local_name.as_ref() == value
                    } else {
                        value.strip_prefix('_') == Some(field.local_name.as_ref())
                    }
                })
            {
                let receiver = ctx.receiver_value_override.unwrap_or(info.exact_case_template);
                let receiver = match ctx.store.get(receiver) {
                    TypeData::ExactCase { variant, .. } if ctx.store.variant_identity(*variant) == &owner => receiver,
                    _ => {
                        return TypedExpression::unknown(UnknownReason::NoTypeEvidence);
                    }
                };
                let TypeData::ExactCase { enum_type, .. } = *ctx.store.get(receiver) else {
                    unreachable!()
                };
                let specialized = crate::reflection::ExactCaseTypeReflection::from_exact_case(receiver, &info, enum_type, ctx.store);
                let Some(result_type) = specialized
                    .fields
                    .iter()
                    .find(|candidate| candidate.id == field.id)
                    .and_then(|candidate| candidate.specialized_type)
                    .or_else(|| field.declared_type.is_dynamic().then(|| ctx.store.any()))
                else {
                    return TypedExpression::new(field.declared_type.to_knowledge().with_range(*range));
                };
                if let Some(expression) = ctx.current_expression_id() {
                    ctx.record_associated_resolution(
                        expression,
                        AssociatedResolution {
                            owner_form: receiver,
                            lookup_owner: owner.owner,
                            family: None,
                            kind: AssociatedResolutionKind::VariantSlotRead {
                                field: field.id.clone(),
                                value_type: result_type,
                            },
                        },
                    );
                }
                let knowledge = if field.declared_type.is_dynamic() {
                    field.declared_type.to_knowledge()
                } else {
                    TypeKnowledge::established(result_type, EvidenceOrigin::DeclarationSemantics)
                };
                return TypedExpression::new(knowledge.with_range(*range));
            }
            if ctx.current_side == DispatchSide::Instance
                && let Some(owner) = ctx.current_class.clone()
                && let Some(info) = ctx.data_info(&owner).cloned()
                && let Some(component) = info.components.iter().find(|component| {
                    if component.local_name.starts_with('_') {
                        component.local_name.as_ref() == value
                    } else {
                        value.strip_prefix('_') == Some(component.local_name.as_ref())
                    }
                })
                && let Some(receiver_ty) = implicit_receiver_type(ctx, &owner)
            {
                let result_type = super::associated::specialize_data_component_type(ctx.store, &info, receiver_ty, component);
                if let Some(expression) = ctx.current_expression_id() {
                    ctx.record_associated_resolution(
                        expression,
                        AssociatedResolution {
                            owner_form: receiver_ty,
                            lookup_owner: owner,
                            family: None,
                            kind: AssociatedResolutionKind::ExactValue {
                                member: AssociatedMemberId::DataComponent(component.id.clone()),
                                value_type: result_type,
                            },
                        },
                    );
                }
                return TypedExpression::new(data_component_read_knowledge(component, result_type).with_range(*range));
            }
            if let Some(class_decl) = ctx.current_class.clone() {
                if let Some((_, field_k, field_causal)) = ctx.resolve_current_field(&class_decl, ctx.current_side, value) {
                    let mut typed = TypedExpression::new(field_k.with_range(*range));
                    typed.causal_invalidity = field_causal;
                    return typed;
                }
            }
            if ctx.current_class.as_ref().is_some_and(|owner| ctx.enum_info(owner).is_some()) {
                let mut typed = TypedExpression::unknown(UnknownReason::SuppressedByInvalidCause);
                if let Some(cause) = ctx.emit_diagnostic(SemanticDiagnostic::error_in(
                    ctx.current_module.clone(),
                    DiagnosticCode::FieldNotDeclared,
                    "logical slot is not available to this behavioral owner",
                    *range,
                )) {
                    typed.invalidate(cause);
                }
                return typed;
            }
            TypedExpression::unknown(UnknownReason::SuppressedByInvalidCause)
        }

        // --- 3. Assignments ---
        Expr::Assignment(assign) => {
            if let Expr::Var { value: var_name, .. } = &*assign.name {
                let can_try_module_setter = match ctx.lookup_binding_info(var_name) {
                    None => true,
                    Some(info) => {
                        let is_mutable = ctx.flow.get_binding(info.id).is_some_and(|state| state.mutable);
                        let is_module_level = ctx.seeded_module_value_origins.contains_key(&info.id)
                            || ctx.module_initializer_constant_ids.contains_key(&info.id)
                            || ctx.scopes.len() <= 1;
                        !is_mutable && is_module_level
                    }
                };
                if can_try_module_setter && let Ok(setter_selector) = Selector::setter(var_name) {
                    let callable = crate::identity::CallableId::new(
                        crate::identity::module_behavior_declaration(ctx.current_module.clone()),
                        setter_selector.clone(),
                        DispatchSide::Instance,
                    );
                    ctx.record_semantic_dependency(SemanticDependency::ModuleBehaviorRoute(ctx.current_module.clone(), setter_selector.clone()));
                    if let Some(sig) = ctx.resolve_callable_signature(&callable) {
                        let projected = crate::checker::declaration_signature::project_semantic_signature(sig);
                        let target = CallableApplicationTarget::exact(callable, projected);
                        let current_mod = ctx.current_module.clone();
                        let premise = module_call_premise(ctx, &current_mod);
                        let arguments = vec![super::call::ApplicationArgument::Positional {
                            expression: &assign.value,
                            range: assign.value.range(),
                        }];
                        let operation = apply_resolved_callable(ctx, &target, &premise, &arguments, &ExpectedType::None, assign.range);
                        return super::call::assignment_result_from_call(ctx, operation, assign.range);
                    }
                    if let Some(binding) = ctx.resolve_imported_capability(var_name, &setter_selector) {
                        ctx.record_import_phase(&binding.id, telos_modules::graph::DependencyPhase::Runtime);
                        match binding.target {
                            telos_modules::linker::SymbolicImportTarget::Function {
                                provider,
                                selector: canonical_selector,
                            } => {
                                let callable = crate::identity::CallableId::new(
                                    crate::identity::module_behavior_declaration(provider.clone()),
                                    canonical_selector,
                                    DispatchSide::Instance,
                                );
                                if let Some(sig) = ctx.resolve_callable_signature(&callable) {
                                    let projected = crate::checker::declaration_signature::project_semantic_signature(sig);
                                    let target = CallableApplicationTarget::exact(callable, projected);
                                    let premise = module_call_premise(ctx, &provider);
                                    let arguments = vec![super::call::ApplicationArgument::Positional {
                                        expression: &assign.value,
                                        range: assign.value.range(),
                                    }];
                                    let operation = apply_resolved_callable(ctx, &target, &premise, &arguments, &ExpectedType::None, assign.range);
                                    return super::call::assignment_result_from_call(ctx, operation, assign.range);
                                }
                            }
                            telos_modules::linker::SymbolicImportTarget::Binding {
                                symbol,
                                semantics,
                                access: telos_modules::interface::ModuleBindingAccess::Set,
                            } => {
                                let mut causal_invalidity = crate::checker::causal::CausalInvalidity::Clean;
                                if !matches!(semantics, telos_modules::interface::ModuleBindingSemantics::Runtime { mutable: true }) {
                                    if let Some(cause) = ctx.emit_diagnostic(SemanticDiagnostic::error_in(
                                        ctx.current_module.clone(),
                                        DiagnosticCode::AssignmentToImmutable,
                                        format!("cannot assign to immutable imported binding `{var_name}`"),
                                        assign.range,
                                    )) {
                                        causal_invalidity = causal_invalidity.join(crate::checker::causal::CausalInvalidity::One(cause));
                                    }
                                }
                                let binding_fact = ctx.module_binding_fact(&symbol.module, &symbol);
                                let expected_type = binding_fact.and_then(|f| f.state.current.ty());
                                if binding_fact.is_some() {
                                    ctx.record_semantic_dependency(SemanticDependency::ModuleStaticBindings(symbol.module.clone()));
                                }
                                let expected =
                                    expected_type.map_or(ExpectedType::None, |ty| ExpectedType::proper_from(ty, ExpectationOrigin::AssignmentContract));
                                let val_typed = analyze_expression(ctx, &assign.value, &expected);
                                causal_invalidity = causal_invalidity.join(val_typed.causal_invalidity);
                                if let Some(expected_ty) = expected_type {
                                    let outcome = ctx.check_knowledge_against_type(&val_typed.knowledge, expected_ty);
                                    if outcome.is_refuted()
                                        && let Some(cause) = ctx.emit_diagnostic(SemanticDiagnostic::error_in(
                                            ctx.current_module.clone(),
                                            DiagnosticCode::AssignmentMismatch,
                                            format!("assigned value is not assignable to `{var_name}`"),
                                            assign.range,
                                        ))
                                    {
                                        causal_invalidity = causal_invalidity.join(crate::checker::causal::CausalInvalidity::One(cause));
                                    }
                                }
                                let mut result = TypedExpression::established(ctx.store.unit(), EvidenceOrigin::Syntax, assign.range);
                                result.causal_invalidity = causal_invalidity;
                                return result;
                            }
                            _ => {}
                        }
                    }
                }
            }

            let target_expected = match &*assign.name {
                Expr::Var { value: var_name, .. } => ctx
                    .lookup_binding_info(var_name)
                    .and_then(|info| ctx.flow.get_binding(info.id))
                    .and_then(|state| {
                        state
                            .contract
                            .as_ref()
                            .map(|contract| ExpectedType::proper_from(contract.ty, ExpectationOrigin::AssignmentContract))
                    })
                    .unwrap_or_default(),
                Expr::Field { value: field_name, .. } => ctx
                    .current_class
                    .clone()
                    .and_then(|class_decl| {
                        ctx.resolve_current_field_contract(&class_decl, ctx.current_side, field_name)
                            .map(|(_, field)| field)
                    })
                    .and_then(|field| field.ty().map(|ty| ExpectedType::proper_from(ty, ExpectationOrigin::AssignmentContract)))
                    .unwrap_or_default(),
                _ => ExpectedType::None,
            };

            let mut val_typed = analyze_expression(ctx, &assign.value, &target_expected);
            if let Expr::Var { value: var_name, .. } = &*assign.name {
                let mut causal_invalidity = val_typed.causal_invalidity;
                let mut consistency = BindingConsistency::Unconstrained;
                if let Some(info) = ctx.lookup_binding_info(var_name).cloned() {
                    let state = ctx.flow.get_binding(info.id).cloned();
                    if let Some(state) = state {
                        if !state.mutable {
                            let cause = ctx
                                .emit_diagnostic(crate::diagnostic::SemanticDiagnostic::error_in(
                                    ctx.current_module.clone(),
                                    DiagnosticCode::AssignmentToImmutable,
                                    format!("cannot reassign immutable binding `{}`; declare it with `let mut` to allow mutation", var_name),
                                    assign.range,
                                ))
                                .expect("error diagnostic has cause");
                            causal_invalidity = causal_invalidity.join(crate::checker::causal::CausalInvalidity::One(cause));
                        } else {
                            let local_allowed = ctx.binding_is_in_current_scope(info.id)
                                || ctx.check_local_type_escape(
                                    val_typed.local_type.as_ref(),
                                    state.contract.as_ref().map(|contract| contract.ty),
                                    &[],
                                    assign.range,
                                );
                            if !local_allowed {
                                val_typed.knowledge = TypeKnowledge::Unknown(UnknownReason::ExistentialEscape);
                                val_typed.local_type = None;
                            }
                            let relation = match state.contract.as_ref() {
                                None => RelationOutcome::proven(()),
                                Some(contract) => match &val_typed.knowledge {
                                    TypeKnowledge::Unknown(reason) => RelationOutcome::Blocked(crate::types::outcome::BlockReason::UnknownType(reason.clone())),
                                    TypeKnowledge::Dynamic(_) => RelationOutcome::DynamicBoundary(DynamicBoundaryObligation {
                                        reason: "assignment crosses dynamic boundary".into(),
                                    }),
                                    TypeKnowledge::Known(_) => ctx.check_knowledge_against_type(&val_typed.knowledge, contract.ty),
                                },
                            };
                            if let Some(contract) = state.contract.as_ref() {
                                ctx.record_proven_existential_coercion(&relation, &val_typed.knowledge, contract.ty, assign.value.range());
                            }
                            let reconciliation = reconcile_binding_relation(state.contract.as_ref(), &val_typed.knowledge, relation);
                            consistency = reconciliation.consistency;
                            if matches!(consistency, BindingConsistency::Refuted { .. }) {
                                let cause = ctx
                                    .emit_diagnostic(crate::diagnostic::SemanticDiagnostic::error_in(
                                        ctx.current_module.clone(),
                                        DiagnosticCode::AssignmentMismatch,
                                        format!("assigned value is not assignable to `{}`", var_name),
                                        assign.range,
                                    ))
                                    .expect("error diagnostic has cause");
                                causal_invalidity = causal_invalidity.join(crate::checker::causal::CausalInvalidity::One(cause));
                            }
                        }
                    }
                }
                let target_binding = ctx.lookup_binding_info(var_name).map(|binding| binding.id);
                let write = ctx.write_existing(var_name, val_typed.fact(), consistency, causal_invalidity);
                if matches!(write, BindingWriteResult::Immutable) {
                    // Diagnostic and state preservation are handled above; keep
                    // this branch explicit so future write paths cannot silently
                    // turn immutable assignment into recovery mutation.
                }
                let mut result = TypedExpression::established(ctx.store.unit(), EvidenceOrigin::Syntax, assign.range);
                result.causal_invalidity = causal_invalidity;
                result.binding_write = target_binding;
                return result;
            }
            if let Expr::Field { value: field_name, .. } = &*assign.name {
                if let Some(class_decl) = ctx.current_class.clone() {
                    if let Some((field_id, field_k)) = ctx.resolve_current_field_contract(&class_decl, ctx.current_side, field_name) {
                        let mutable = ctx
                            .resolve_field_signature(&field_id.owner, field_id.side, &field_id.name)
                            .is_some_and(|signature| signature.mutable);
                        if !mutable {
                            let canonical_constructor =
                                ctx.current_constructor_owner.as_ref() == Some(&field_id.owner) && field_id.side == crate::identity::DispatchSide::Instance;
                            if !canonical_constructor {
                                let mut result = TypedExpression::established(ctx.store.unit(), EvidenceOrigin::Syntax, assign.range);
                                if let Some(cause) = ctx.emit_diagnostic(crate::diagnostic::SemanticDiagnostic::error_in(
                                    ctx.current_module.clone(),
                                    DiagnosticCode::ImmutableFieldWriteOutsideConstruction,
                                    format!("immutable field `{field_name}` may only be initialized in its canonical constructor"),
                                    assign.range,
                                )) {
                                    result.invalidate(cause);
                                }
                                result.causal_invalidity = val_typed.causal_invalidity;
                                return result;
                            }
                            let initialization = ctx
                                .flow
                                .get_field(&field_id)
                                .map(|state| state.initialization)
                                .unwrap_or(crate::checker::flow::FieldInitialization::Uninitialized);
                            if initialization != crate::checker::flow::FieldInitialization::Uninitialized {
                                let mut result = TypedExpression::established(ctx.store.unit(), EvidenceOrigin::Syntax, assign.range);
                                if let Some(cause) = ctx.emit_diagnostic(crate::diagnostic::SemanticDiagnostic::error_in(
                                    ctx.current_module.clone(),
                                    DiagnosticCode::ImmutableFieldAlreadyInitialized,
                                    format!("immutable field `{field_name}` is already initialized"),
                                    assign.range,
                                )) {
                                    result.invalidate(cause);
                                }
                                result.causal_invalidity = val_typed.causal_invalidity;
                                return result;
                            }
                        }
                        if !ctx.check_local_type_escape(val_typed.local_type.as_ref(), field_k.ty(), &[], assign.range) {
                            val_typed.knowledge = TypeKnowledge::Unknown(UnknownReason::ExistentialEscape);
                            val_typed.local_type = None;
                        }
                        let application = ctx.apply_assignability(
                            &val_typed.knowledge,
                            &field_k,
                            DiagnosticCode::FieldMismatch,
                            "assigned value does not match field type".to_string(),
                            assign.range,
                        );
                        let mut result = TypedExpression::established(ctx.store.unit(), EvidenceOrigin::Syntax, assign.range);
                        result.causal_invalidity = val_typed.causal_invalidity;
                        apply_relation_application_to_typed(&mut result, &application);
                        let reconciliation = super::field_lifecycle::reconcile_field_write(&field_k, &val_typed.knowledge, &application.outcome);
                        let write_causal = val_typed.causal_invalidity.join(result.causal_invalidity);
                        ctx.write_current_field(field_id, field_k, reconciliation.current, reconciliation.validity, write_causal);
                        return result;
                    }

                    let mut result = TypedExpression::established(ctx.store.unit(), EvidenceOrigin::Syntax, assign.range);
                    if let Some(cause) = ctx.emit_diagnostic(crate::diagnostic::SemanticDiagnostic::error_in(
                        ctx.current_module.clone(),
                        DiagnosticCode::FieldNotDeclared,
                        format!("field '{field_name}' is not declared on '{}'", class_decl.name),
                        assign.range,
                    )) {
                        result.invalidate(cause);
                    }
                    result.causal_invalidity = val_typed.causal_invalidity;
                    return result;
                }
            }
            TypedExpression::established(ctx.store.unit(), EvidenceOrigin::Syntax, assign.range)
        }

        // --- 4. Collections and Product Types (with Bidirectional Propagation) ---
        Expr::BracketLiteral(list) => synthesize_bracket_literal(ctx, list, expected),
        Expr::SetLiteral(set) => synthesize_set_literal(ctx, set, expected),
        Expr::MapLiteral(map) => synthesize_map_literal(ctx, map, expected),
        Expr::TupleLiteral(tup) => synthesize_tuple_literal(ctx, tup, expected),
        Expr::RecordLiteral(rec) => synthesize_record_literal(ctx, rec, expected),

        // --- 5. Blocks and Control Flow ---
        Expr::Block(block) => {
            // Per `EXEC-RETURN-LOCAL`, `return` inside a closure exits only
            // that closure. Clear the enclosing callable's `expected_return`
            // so outer ReturnMismatch checks do not fire inside the closure,
            // and install the closure's own contextual `expected_ret` below
            // as `expected_closure_return` (guiding e.g. `return None`).
            let outer_expected_return = ctx.expected_return.take();
            let outer_expected_closure_return = ctx.expected_closure_return.take();
            let outer_expected_kinded_return = ctx.expected_kinded_return.take();
            // A try clause uses the closure calling convention solely for
            // unwinding. Explicit returns target the nearest source callable.
            if block.is_try_clause {
                ctx.expected_return = outer_expected_return.clone();
                ctx.expected_closure_return = outer_expected_closure_return.clone();
                ctx.expected_kinded_return = outer_expected_kinded_return;
            }
            let outer_flow = ctx.flow.clone();
            let outer_normal_returns = ctx.take_normal_return_exits();
            let outer_throw_exits = std::mem::take(&mut ctx.throw_exit_flows);
            ctx.begin_closure_capture();
            ctx.push_scope();
            let (expected_params, expected_ret) = expected.callable_signature(ctx.store).unwrap_or_default();
            if !block.is_try_clause && !matches!(expected_ret, ExpectedType::None) {
                ctx.expected_closure_return = Some(expected_ret.clone());
            }

            let object_decl = ctx.core_ids.object.clone();
            let Some(top) = ctx.core_type(&object_decl) else {
                ctx.end_closure_capture();
                ctx.pop_scope();
                ctx.normal_return_exits = outer_normal_returns;
                ctx.throw_exit_flows = outer_throw_exits;
                ctx.expected_return = outer_expected_return;
                ctx.expected_closure_return = outer_expected_closure_return;
                ctx.expected_kinded_return = outer_expected_kinded_return;
                return TypedExpression::unknown(UnknownReason::SuppressedByInvalidCause);
            };

            let mut params = Vec::new();
            let mut incomplete_signature = false;
            for (i, p) in block.params.fixed.iter().enumerate() {
                let handler_input = ctx.handler_binders.iter().rev().find_map(|(range, ty)| (*range == p.range).then_some(*ty));
                let annotated_ty = handler_input.unwrap_or_else(|| {
                    p.annotation.as_ref().and_then(|annotation| {
                        let resolver = ctx.resolver.clone();
                        let (knowledge, _) = ctx.resolve_type_annotation(&resolver, annotation);
                        knowledge.ty()
                    })
                });
                let p_ty = annotated_ty.or_else(|| expected_params.get(i).and_then(|expected| contextual_parameter_type(ctx, expected)));
                if let Some(p_ty) = p_ty {
                    ctx.bind_contextual_block_parameter(p.name.clone(), p_ty, p.range);
                } else {
                    ctx.bind_untyped_block_parameter(p.name.clone(), p.range);
                    if handler_input.is_none() && !matches!(expected_params.get(i), Some(ExpectedType::Inference { .. })) {
                        incomplete_signature = true;
                    }
                }
                params.push(crate::types::store::CallableParameterType {
                    label: None,
                    ty: p_ty.unwrap_or(top),
                    rest: telos_ast::ast::RestMode::None,
                    rest_value: None,
                });
            }
            if let Some(ref rest_p) = block.params.positional_rest {
                let annotated_ty = rest_p.annotation.as_ref().and_then(|annotation| {
                    let resolver = ctx.resolver.clone();
                    let (knowledge, _) = ctx.resolve_type_annotation(&resolver, annotation);
                    knowledge.ty()
                });
                let rest_ty = annotated_ty.or_else(|| {
                    expected_params
                        .get(block.params.fixed.len())
                        .and_then(|expected| contextual_parameter_type(ctx, expected))
                });
                if let Some(rest_ty) = rest_ty {
                    ctx.bind_contextual_block_parameter(rest_p.name.clone(), rest_ty, rest_p.range);
                } else {
                    ctx.bind_untyped_block_parameter(rest_p.name.clone(), rest_p.range);
                    if !matches!(expected_params.get(block.params.fixed.len()), Some(ExpectedType::Inference { .. })) {
                        incomplete_signature = true;
                    }
                }
                params.push(crate::types::store::CallableParameterType {
                    label: None,
                    ty: rest_ty.unwrap_or(top),
                    rest: telos_ast::ast::RestMode::Positional,
                    rest_value: Some(telos_type_meta::declaration::RestValueKindRef::Element),
                });
            }

            let mut tail_typed = TypedExpression::established(ctx.store.unit(), EvidenceOrigin::Syntax, block.range);
            let len = block.body.len();
            for (i, stmt) in block.body.iter().enumerate() {
                if i == len - 1 {
                    match stmt {
                        Statement::Expr { expr, .. } => {
                            tail_typed = analyze_contextual_expression(ctx, expr, &expected_ret);
                        }
                        Statement::Throw { expr, range } => {
                            crate::checker::statement::analyze_throw(ctx, expr, *range);
                            tail_typed = TypedExpression::established(ctx.store.never(), EvidenceOrigin::Syntax, block.range);
                        }
                        _ => {
                            check_statement(ctx, stmt);
                            tail_typed = TypedExpression::established(ctx.store.unit(), EvidenceOrigin::Syntax, block.range);
                        }
                    }
                } else {
                    check_statement(ctx, stmt);
                }
            }
            let captured_local_types = ctx.end_closure_capture();
            ctx.pop_scope();
            let block_normal_returns = ctx.take_normal_return_exits();
            let _block_throw_exits = std::mem::take(&mut ctx.throw_exit_flows);
            ctx.normal_return_exits = outer_normal_returns;
            if block.is_try_clause {
                ctx.normal_return_exits.extend(block_normal_returns.iter().cloned());
            }
            ctx.throw_exit_flows = outer_throw_exits;

            // Constructing a closure does not execute its body. Keep facts
            // produced while checking the captured body inside that body,
            // but join initialization states of outer bindings written inside
            // the closure (cross-boundary initialization: P1-INV §23.7).
            let block_flow = std::mem::replace(&mut ctx.flow, outer_flow);
            for (id, block_binding) in &block_flow.bindings {
                if let Some(outer_binding) = ctx.flow.get_binding_mut(*id) {
                    outer_binding.initialization = outer_binding.initialization.join(block_binding.initialization);
                }
            }

            // An inference-local callable is still inside its consuming
            // generic application. Preserve captured branch rigids until a
            // concrete callable boundary; concrete closure products remain
            // fail-closed through the existing escape check.
            let captured_escape = !matches!(expected, ExpectedType::Inference { .. })
                && captured_local_types
                    .first()
                    .is_some_and(|local_type| !ctx.check_local_type_escape(Some(local_type), None, &[], block.range));

            let mut block_return_values = block_normal_returns.into_iter().map(|f| f.knowledge).collect::<Vec<_>>();
            let mut tail_index = None;
            if tail_typed.knowledge.ty() != Some(ctx.store.never()) && (block_return_values.is_empty() || tail_typed.knowledge.ty() != Some(ctx.store.unit())) {
                tail_index = Some(block_return_values.len());
                block_return_values.push(tail_typed.knowledge.clone());
            }
            super::associated::specialize_underconstrained_exact_cases(ctx, &mut block_return_values);
            if let Some(idx) = tail_index {
                block_return_values[idx] =
                    super::typed_expr::widen_fresh_exact_case_knowledge(ctx.store, &block_return_values[idx], tail_typed.fresh_exact_case, &expected_ret);
            }
            let closure_return_knowledge = if block_return_values.is_empty() {
                super::typed_expr::widen_fresh_exact_case_knowledge(ctx.store, &tail_typed.knowledge, tail_typed.fresh_exact_case, &expected_ret)
            } else if block_return_values.len() == 1 {
                block_return_values.remove(0)
            } else {
                crate::types::evidence::join_type_knowledge(ctx.store, block_return_values)
            };

            // A dynamic tail can cross a concrete callable contract. Keep
            // the boundary without inferring an unsolved result variable
            // or erasing the callback's checked input types.
            let dynamic_contract = match &closure_return_knowledge {
                TypeKnowledge::Dynamic(reason) if tail_index == Some(0) && tail_typed.causal_invalidity == CausalInvalidity::Clean => {
                    expected_ret.ty().map(|ty| (ty, reason.clone()))
                }
                _ => None,
            };
            let Some(return_type) = closure_return_knowledge.ty().or_else(|| dynamic_contract.as_ref().map(|(ty, _)| *ty)) else {
                ctx.expected_return = outer_expected_return;
                ctx.expected_closure_return = outer_expected_closure_return;
                ctx.expected_kinded_return = outer_expected_kinded_return;
                if captured_escape {
                    return TypedExpression::unknown(UnknownReason::ExistentialEscape);
                }
                if let ExpectedType::Inference { context, .. } = expected
                    && (!incomplete_signature || block.params.fixed.iter().any(|parameter| parameter.annotation.is_some()))
                {
                    if let Some(return_variable) = ctx.inference_session(*context).map(|session| session.borrow_mut().fresh_variable(KindId::TYPE)) {
                        let symbolic_parameters = params
                            .iter()
                            .enumerate()
                            .map(|(index, parameter)| {
                                let term = if block.params.fixed.get(index).and_then(|p| p.annotation.as_ref()).is_some() {
                                    crate::checker::inference::InferenceTerm::Canonical(parameter.ty)
                                } else {
                                    expected_params
                                        .get(index)
                                        .and_then(|expected| match expected {
                                            ExpectedType::Inference {
                                                context: expected_context,
                                                term,
                                                ..
                                            } if expected_context == context => Some(term.clone()),
                                            ExpectedType::Proper { ty, .. } => Some(crate::checker::inference::InferenceTerm::Canonical(*ty)),
                                            _ => None,
                                        })
                                        .unwrap_or(crate::checker::inference::InferenceTerm::Canonical(parameter.ty))
                                };
                                crate::checker::inference::InferenceCallableParameter {
                                    label: parameter.label.clone(),
                                    term,
                                    rest: parameter.rest,
                                    rest_value: parameter.rest_value,
                                }
                            })
                            .collect();
                        return TypedExpression::unknown(UnknownReason::UncheckedExpression).with_symbolic_result(
                            crate::checker::typed_expr::SymbolicInferenceResult {
                                context: *context,
                                term: crate::checker::inference::InferenceTerm::Callable(crate::checker::inference::InferenceCallable {
                                    parameters: symbolic_parameters,
                                    return_type: Box::new(crate::checker::inference::InferenceTerm::Var(return_variable)),
                                }),
                            },
                        );
                    }
                }
                if let Some(symbolic_body) = tail_typed.symbolic_result.as_ref() {
                    let symbolic_context = symbolic_body.context;
                    // Preserve value-producing evidence from the body. The
                    // consuming generic application relates this callable
                    // product to its contextual return term; replacing the
                    // body term here would erase constructor evidence such as
                    // `Expression<F, B>` before that relation is solved.
                    let symbolic_return = symbolic_body.term.clone();
                    let symbolic_parameters = params
                        .iter()
                        .enumerate()
                        .map(|(index, parameter)| {
                            let term = if block.params.fixed.get(index).and_then(|parameter| parameter.annotation.as_ref()).is_some() {
                                crate::checker::inference::InferenceTerm::Canonical(parameter.ty)
                            } else {
                                expected_params
                                    .get(index)
                                    .and_then(|expected| match expected {
                                        ExpectedType::Inference { context, term, .. } if *context == symbolic_context => Some(term.clone()),
                                        ExpectedType::Proper { ty, .. } => Some(crate::checker::inference::InferenceTerm::Canonical(*ty)),
                                        _ => None,
                                    })
                                    .unwrap_or(crate::checker::inference::InferenceTerm::Canonical(parameter.ty))
                            };
                            crate::checker::inference::InferenceCallableParameter {
                                label: parameter.label.clone(),
                                term,
                                rest: parameter.rest,
                                rest_value: parameter.rest_value,
                            }
                        })
                        .collect();
                    return TypedExpression::unknown(UnknownReason::UncheckedExpression).with_symbolic_result(
                        crate::checker::typed_expr::SymbolicInferenceResult {
                            context: symbolic_context,
                            term: crate::checker::inference::InferenceTerm::Callable(crate::checker::inference::InferenceCallable {
                                parameters: symbolic_parameters,
                                return_type: Box::new(symbolic_return),
                            }),
                        },
                    );
                }
                return TypedExpression::unknown(UnknownReason::UncheckedExpression);
            };
            if incomplete_signature {
                ctx.expected_return = outer_expected_return;
                ctx.expected_closure_return = outer_expected_closure_return;
                ctx.expected_kinded_return = outer_expected_kinded_return;
                if captured_escape {
                    return TypedExpression::unknown(UnknownReason::ExistentialEscape);
                }
                return TypedExpression::unknown(UnknownReason::NoTypeEvidence);
            }
            let callable_ty = ctx.store.callable(crate::types::store::CallableType {
                parameters: params.into_boxed_slice(),
                return_type,
            });
            ctx.expected_return = outer_expected_return;
            ctx.expected_closure_return = outer_expected_closure_return;
            ctx.expected_kinded_return = outer_expected_kinded_return;
            let mut result = if let Some((_, reason)) = dynamic_contract {
                TypedExpression::new(TypeKnowledge::assumed(callable_ty, EvidenceOrigin::ContextualDerivation).with_range(block.range))
                    .with_status(AnalysisStatus::DynamicBoundary(reason))
            } else {
                TypedExpression::established(callable_ty, EvidenceOrigin::Syntax, block.range)
            };
            if captured_escape {
                result.knowledge = TypeKnowledge::Unknown(UnknownReason::ExistentialEscape);
            } else {
                result.local_type = localize_composite_result(ctx, &closure_return_knowledge, std::slice::from_ref(&tail_typed));
            }
            result
        }
        Expr::IfLet(if_let) => synthesize_if_let_expr(ctx, if_let, expected),
        Expr::If(if_expr) => synthesize_if_expr(ctx, if_expr, expected),
        Expr::While(while_expr) => synthesize_while_expr(ctx, while_expr),
        Expr::LexicalBlock(block) => {
            let region = super::control::analyze_executable_region(ctx, &block.body, block.range, expected);
            super::control::join_single_region(ctx, &region, expected, block.range)
        }
        Expr::Let(let_expr) => synthesize_let_expr(ctx, let_expr, expected),
        Expr::WhileLet(while_let) => synthesize_while_let_expr(ctx, while_let),

        // --- 6. Message Sends and Invocations (Canonical Resolution E5) ---
        Expr::MethodCall(call) => synthesize_method_call(ctx, call, expected),
        Expr::UnqualifiedCall(call) => synthesize_unqualified_call(ctx, call, expected),
        Expr::Binary(_) => unreachable!("binary expressions are dispatched before the non-binary analyzer"),
        Expr::Unary(unary) => synthesize_unary_expr(ctx, unary, expected),

        // --- 7. Member and Subscript Access ---
        Expr::GetProperty(get) => synthesize_get_property(ctx, get, expected),
        Expr::SetProperty(set) => synthesize_set_property(ctx, set),
        Expr::Index(idx) => synthesize_index_expr(ctx, idx, expected),
        Expr::SetIndex(set_idx) => synthesize_set_index_expr(ctx, set_idx),

        // --- 7.5 Static Associated Lookup ---
        Expr::AssociatedLookup(lookup) => synthesize_associated_lookup(ctx, lookup, expected),
        Expr::AssociatedInvoke(invoke) => synthesize_associated_invoke(ctx, invoke, expected),
        Expr::CallableReference(reference) => synthesize_callable_reference(ctx, reference, expected),

        // --- 7.6 Match Expression ---
        Expr::Match(match_expr) => synthesize_match_expr(ctx, match_expr, expected),

        // --- 8. Miscellaneous Expressions ---
        Expr::ComparisonChain(chain) => synthesize_comparison_chain(ctx, chain),
        Expr::Membership(m) => synthesize_membership_expr(ctx, m),
        Expr::IsMembership(m) => synthesize_is_membership_expr(ctx, m),
        Expr::TypeTest(test) => super::type_test::synthesize_type_test(ctx, test),
        Expr::MatchTest(test) => synthesize_match_test_expr(ctx, test),
        Expr::Range(r) => {
            let mut operands = Vec::new();
            if let Some(ref lower) = r.lower {
                operands.push(analyze_expression(ctx, lower, &ExpectedType::None));
            }
            if let Some(ref upper) = r.upper {
                operands.push(analyze_expression(ctx, upper, &ExpectedType::None));
            }
            let range_decl = ctx.core_ids.range.clone();
            let ty = ctx.core_type(&range_decl).unwrap_or_else(|| ctx.store.nominal(range_decl));
            let mut result = TypedExpression::established(ty, EvidenceOrigin::Flow, r.range);
            for operand in &operands {
                result.proof_dependencies.extend(&operand.proof_dependencies);
            }
            crate::checker::composition::propagate_required_dependencies(&mut result, &operands);
            result
        }
        // Ellipsis is a compiler/runtime singleton, not a statically declared
        // value in the semantic universe surface.
        Expr::Ellipsis { .. } => TypedExpression::unknown(UnknownReason::UncheckedExpression),
        Expr::CatchAllTarget { range } => {
            let root = crate::core_surface::universe_declaration(telos_native_meta::UniverseKey::Error);
            TypedExpression::established(ctx.store.class_object_type(root), EvidenceOrigin::DeclarationSemantics, *range)
        }
        Expr::CurrentModule { range } => {
            let module_id = match &ctx.receiver_context {
                crate::checker::context::ReceiverContext::Module { module } => module.clone(),
                _ => ctx.current_module.clone(),
            };
            let key = if module_id.path.is_root() {
                telos_native_meta::UniverseKey::Package
            } else {
                telos_native_meta::UniverseKey::Module
            };
            let decl = crate::core_surface::identity::universe_declaration(key);
            let module_type = ctx.instance_type_of(&decl).unwrap_or_else(|| ctx.store.nominal(decl));
            TypedExpression::established(module_type, EvidenceOrigin::DeclarationSemantics, *range)
                .with_denotation(SemanticDenotation::ModuleDescriptor(module_id))
        }
        Expr::TypeForm(annotation) => {
            if let Some(static_application) = analyze_checked_static_application(ctx, annotation) {
                return static_application;
            }
            if let Some(proof_predicate) = analyze_checked_proof_predicate(ctx, annotation) {
                return proof_predicate;
            }
            // Static-case reads (`Domain::Case`) must be recorded, or an edited
            // case catalog lets a stale body be reused. Name and shell reads
            // stay untracked here: a type form may name a static definition,
            // which has no declaration shell to depend on.
            let resolver = ctx.resolver.static_case_tracking();
            let mut site = if let Some(owner) = ctx.current_class.clone() {
                crate::types::annotation::TypeFormationSite::member(ctx.current_module.clone(), owner, ctx.current_side)
            } else if let Some(surface) = ctx.trait_surface {
                crate::types::annotation::TypeFormationSite::member(ctx.current_module.clone(), surface.declaration.clone(), ctx.current_side)
            } else {
                crate::types::annotation::TypeFormationSite::module(ctx.current_module.clone())
            };
            if let Some(self_type) = ctx.instance_self_override {
                site = site.with_self_type_override(self_type);
            }
            let (resolution, causal_invalidity) = ctx.resolve_type_form(&resolver, &site, annotation);
            if matches!(&resolution, crate::types::annotation::TypeFormResolution::Ready(_)) {
                record_static_value_type_member_projection(ctx, &resolver, &site, annotation);
            }
            let mut typed = match resolution {
                crate::types::annotation::TypeFormResolution::Ready(form)
                    if matches!(ctx.store.get(form), TypeData::TypeMemberProjection(_) | TypeData::AssociatedProjection(_)) =>
                {
                    if let TypeData::AssociatedProjection(projection) = ctx.store.get(form) {
                        let key = crate::generic_evidence::GenericConformanceKey::new(
                            crate::types::parameter::TypeTerm::Canonical(projection.subject),
                            projection.trait_ref.clone(),
                        );
                        if ctx.flow.proofs.positive.contains(&crate::proof_fact::ProofFact::Conforms { key: key.clone() })
                            && ctx.generic_evidence.assumed_conformance(&key).is_none()
                        {
                            ctx.record_proof_dependency(crate::proof_fact::ProofFact::Conforms { key });
                        }
                    }
                    // An unnormalized projection is abstract like a type
                    // parameter: its value is its own form, so class-side
                    // sends find `where <A as T>::Out |= Trait` evidence.
                    TypedExpression::established(form, EvidenceOrigin::DeclarationSemantics, annotation.range)
                        .with_denotation(SemanticDenotation::TypeForm(form))
                }
                crate::types::annotation::TypeFormResolution::Ready(form) => {
                    let denotation = SemanticDenotation::TypeForm(form);
                    match type_form_descriptor_type(ctx, form) {
                        Some(value_type) => {
                            TypedExpression::established(value_type, EvidenceOrigin::DeclarationSemantics, annotation.range).with_denotation(denotation)
                        }
                        None => TypedExpression::new(TypeKnowledge::Unknown(UnknownReason::SuppressedByInvalidCause)).with_denotation(denotation),
                    }
                }
                crate::types::annotation::TypeFormResolution::Dynamic => TypedExpression::new(TypeKnowledge::Dynamic(DynamicReason::ExplicitEscape)),
                crate::types::annotation::TypeFormResolution::Unresolved(reason) => TypedExpression::new(TypeKnowledge::Unknown(match reason {
                    crate::types::annotation::TypeFormationUnresolved::Name(name) => UnknownReason::UnresolvedName(name),
                    crate::types::annotation::TypeFormationUnresolved::SelfOutsideOwner => UnknownReason::UnresolvedName("Self".into()),
                    crate::types::annotation::TypeFormationUnresolved::ComputedStaticKey(use_id) => {
                        UnknownReason::UnresolvedName(format!("computed Record key {}", use_id.ordinal).into())
                    }
                })),
                crate::types::annotation::TypeFormResolution::Missing(_) | crate::types::annotation::TypeFormResolution::Invalid(_) => {
                    TypedExpression::new(TypeKnowledge::Unknown(UnknownReason::SuppressedByInvalidCause))
                }
                crate::types::annotation::TypeFormResolution::Blocked(_) => TypedExpression::new(TypeKnowledge::Unknown(UnknownReason::InferenceBlocked)),
                crate::types::annotation::TypeFormResolution::Cancelled => TypedExpression::new(TypeKnowledge::Unknown(UnknownReason::InferenceCancelled)),
                crate::types::annotation::TypeFormResolution::BudgetExceeded(_) => {
                    TypedExpression::new(TypeKnowledge::Unknown(UnknownReason::InferenceBudgetExceeded))
                }
                crate::types::annotation::TypeFormResolution::InternalFailure(_) => {
                    TypedExpression::new(TypeKnowledge::Unknown(UnknownReason::SuppressedByInvalidCause))
                }
            };
            typed.knowledge = typed.knowledge.clone().with_range(annotation.range);
            typed.causal_invalidity = causal_invalidity;
            typed
        }
        // Reserved implementation selectors are compiler-internal sends. They
        // remain explicitly unavailable to ordinary source semantics.
        Expr::RecordConstruction(record) => synthesize_record_construction(ctx, record, expected),
    }
}

#[inline(never)]
fn synthesize_if_let_expr(ctx: &mut CheckingContext<'_>, if_let: &telos_ast::ast::IfLetExpr, expected: &ExpectedType) -> TypedExpression {
    let resolver = ctx.resolver.clone();
    let (elaboration, _annotation_invalidity) = if let Some(annotation) = if_let.annotation.as_ref() {
        ctx.elaborate_type_annotation(&resolver, annotation)
    } else {
        (None, crate::checker::causal::CausalInvalidity::Clean)
    };

    let expected_scrutinee = match &elaboration {
        Some(crate::checker::annotation_elaboration::AnnotationElaboration::Canonical(ty)) => {
            ExpectedType::proper_from(*ty, ExpectationOrigin::DeclarationContract)
        }
        Some(crate::checker::annotation_elaboration::AnnotationElaboration::Inference { context, term, .. }) => {
            ExpectedType::inference_from(*context, term.clone(), ExpectationOrigin::DeclarationContract)
        }
        None => ExpectedType::None,
    };

    let val_typed = analyze_expression(ctx, &if_let.value, &expected_scrutinee);
    let stable_scrutinee = match if_let.value.as_ref() {
        Expr::Var { value, .. } => ctx.lookup_binding_info(value).map(|binding| binding.id),
        _ => None,
    };
    let before = ctx.flow.clone();

    let no_branch_result_expectation = ExpectedType::None;
    let branch_expected = if if_let.else_branch.is_some() {
        expected
    } else {
        &no_branch_result_expectation
    };

    ctx.flow = before.clone();
    let (subject, refinement_block) = coverage_subject_for_expression(ctx, &val_typed);
    let mut negative_refinement: Option<TypeId> = None;
    let mut branch_proof_env = crate::match_semantics::BranchProofEnvironment::default();
    let mut pattern_is_irrefutable = false;
    let saved_local_constraints = ctx.active_local_constraints.clone();
    let saved_selector_refinements = ctx.active_selector_refinements.clone();
    let saved_expected_return = ctx.expected_return.clone();
    let then_result = super::control::analyze_branch_with_prelude(ctx, &if_let.then_branch, branch_expected, |ctx| {
        let mut engine = crate::checker::coverage::CoverageEngine::new(subject.clone(), ctx.control.clone());
        if let Some(reason) = refinement_block.clone() {
            engine.retain_blocked(reason);
        }
        let mut bindings = Vec::new();
        let pattern_res = crate::checker::pattern::resolve_pattern_for_knowledge(ctx, &if_let.pattern, &subject, &val_typed.knowledge, &mut bindings);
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
                "impossible match pattern: it cannot match any value of the scrutinee type",
                if_let.pattern.range(),
            ));
        } else {
            engine.commit_arm(coverage_pat);
            let exhaustiveness = engine.finalize_exhaustiveness(ctx.declarations, ctx.store, &ctx.hierarchy, &mut ctx.rigids, ctx.enum_table, ctx.data_table);
            if matches!(exhaustiveness, crate::match_semantics::ExhaustivenessResult::Proven) {
                pattern_is_irrefutable = true;
                ctx.emit_diagnostic(crate::diagnostic::SemanticDiagnostic::warning_in(
                    ctx.current_module.clone(),
                    crate::diagnostic::DiagnosticCode::PatternIrrefutableIfLet,
                    "irrefutable `if let` pattern always matches; consider using `let` instead",
                    if_let.pattern.range(),
                ));
            }
            if usefulness == crate::match_semantics::PatternUsefulness::Useful {
                if let (Some(binding), Some(exact_case)) = (stable_scrutinee, pattern_exact_case_type(ctx, &pattern_res)) {
                    ctx.apply_flow_predicate(&crate::checker::flow::FlowPredicate::IsInstance { binding, target: exact_case }.authoritative());
                }
                if stable_scrutinee.is_some() {
                    negative_refinement = crate::checker::pattern::pattern_negative_refinement_type(ctx, &subject, &pattern_res);
                }
                if let Ok(mut proof) = pattern_common_proof(ctx, &pattern_res) {
                    if let Some(ref r) = super::selector_interception::resolve_selector_arm_refinement(ctx, &subject, &pattern_res) {
                        super::selector_interception::merge_selector_refinement_into_proof(r, &mut proof);
                    }
                    if !proof.local_equalities.is_empty() {
                        ctx.active_local_constraints.extend(proof.local_equalities.iter().cloned());
                    }
                    if !proof.selector_refinements.is_empty() {
                        ctx.active_selector_refinements.extend(proof.selector_refinements.iter().cloned());
                    }
                    if (!proof.bindings.is_empty() || !proof.equalities.is_empty())
                        && let Some(ref mut ret_contract) = ctx.expected_return
                        && !ret_contract.is_dynamic
                    {
                        ret_contract.ty = crate::checker::gadt_proof::apply_branch_proof(ctx.store, &proof, ret_contract.ty);
                    }
                    branch_proof_env = proof;
                }
            }
        }
        for b in bindings.iter() {
            ctx.attach_causal_invalidity_to_binding(b.binding, val_typed.causal_invalidity);
        }
        ctx.record_pattern_site_resolution(crate::match_semantics::PatternSiteResolution {
            kind: crate::match_semantics::PatternSiteKind::IfLet,
            range: if_let.pattern.range(),
            subject: val_typed.knowledge.clone(),
            pattern: pattern_res,
            bindings: bindings.into_boxed_slice(),
            proof: branch_proof_env.clone(),
            usefulness,
            dynamic_checked_boundary: false,
            negative_refinement,
        });
    });
    ctx.active_local_constraints = saved_local_constraints;
    ctx.active_selector_refinements = saved_selector_refinements;
    ctx.expected_return = saved_expected_return;

    ctx.flow = before.clone();
    if let (Some(binding), Some(neg_ty)) = (stable_scrutinee, negative_refinement) {
        ctx.apply_flow_predicate(&crate::checker::flow::FlowPredicate::IsInstance { binding, target: neg_ty }.authoritative());
    }
    let else_result = if let Some(else_branch) = &if_let.else_branch {
        super::control::analyze_branch(ctx, else_branch, expected)
    } else if pattern_is_irrefutable {
        super::control::ExecutableRegionResult {
            value: None,
            flow: FlowState::unreachable(),
            causal_invalidity: crate::checker::causal::CausalInvalidity::Clean,
        }
    } else {
        super::control::ExecutableRegionResult {
            value: Some(TypedExpression::established(ctx.store.unit(), EvidenceOrigin::Syntax, if_let.range)),
            flow: ctx.flow.clone(),
            causal_invalidity: crate::checker::causal::CausalInvalidity::Clean,
        }
    };

    let mut result = super::control::join_branch_results(ctx, val_typed.causal_invalidity, &then_result, &else_result, expected, if_let.range);
    if if_let.else_branch.is_none() {
        result.knowledge = TypeKnowledge::established(ctx.store.unit(), EvidenceOrigin::Flow);
        result.local_type = None;
        result.joined_static_kind = None;
        result.fresh_exact_case = false;
    }
    result
}

#[inline(never)]
fn synthesize_while_let_expr(ctx: &mut CheckingContext<'_>, while_let: &telos_ast::ast::WhileLetExpr) -> TypedExpression {
    let before = ctx.flow.clone();

    let resolver = ctx.resolver.clone();
    let (elaboration, _annotation_invalidity) = if let Some(annotation) = while_let.annotation.as_ref() {
        ctx.elaborate_type_annotation(&resolver, annotation)
    } else {
        (None, crate::checker::causal::CausalInvalidity::Clean)
    };

    let expected_scrutinee = match &elaboration {
        Some(crate::checker::annotation_elaboration::AnnotationElaboration::Canonical(ty)) => {
            ExpectedType::proper_from(*ty, ExpectationOrigin::DeclarationContract)
        }
        Some(crate::checker::annotation_elaboration::AnnotationElaboration::Inference { context, term, .. }) => {
            ExpectedType::inference_from(*context, term.clone(), ExpectationOrigin::DeclarationContract)
        }
        None => ExpectedType::None,
    };
    let stable_scrutinee = match while_let.value.as_ref() {
        Expr::Var { value, .. } => ctx.lookup_binding_info(value).map(|binding| binding.id),
        _ => None,
    };

    let evaluate_step = |step_ctx: &mut CheckingContext<'_>,
                         current_header: &FlowState,
                         is_real_pass: bool|
     -> (Option<FlowState>, FlowState, Vec<FlowState>, CausalInvalidity) {
        step_ctx.flow = current_header.clone();
        let val_typed = analyze_expression(step_ctx, &while_let.value, &expected_scrutinee);
        let exit_flow = step_ctx.flow.clone();
        let (subject, refinement_block) = coverage_subject_for_expression(step_ctx, &val_typed);

        step_ctx.push_loop_frame();
        let saved_local_constraints = step_ctx.active_local_constraints.clone();
        let saved_selector_refinements = step_ctx.active_selector_refinements.clone();
        let saved_expected_return = step_ctx.expected_return.clone();
        let body_res = super::control::analyze_branch_with_prelude(step_ctx, &while_let.body, &ExpectedType::None, |ctx| {
            let mut engine = crate::checker::coverage::CoverageEngine::new(subject.clone(), ctx.control.clone());
            if let Some(reason) = refinement_block {
                engine.retain_blocked(reason);
            }
            let mut arm_bindings = Vec::new();
            let pattern_res =
                crate::checker::pattern::resolve_pattern_for_knowledge(ctx, &while_let.pattern, &subject, &val_typed.knowledge, &mut arm_bindings);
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
                    "impossible match pattern: it cannot match any value of the scrutinee type",
                    while_let.pattern.range(),
                ));
            } else if usefulness == crate::match_semantics::PatternUsefulness::Useful
                && let (Some(binding), Some(exact_case)) = (stable_scrutinee, pattern_exact_case_type(ctx, &pattern_res))
            {
                ctx.apply_flow_predicate(&crate::checker::flow::FlowPredicate::IsInstance { binding, target: exact_case }.authoritative());
            }
            let mut branch_proof_env = crate::match_semantics::BranchProofEnvironment::default();
            let mut negative_refinement: Option<TypeId> = None;
            if usefulness != crate::match_semantics::PatternUsefulness::Impossible {
                if is_real_pass {
                    engine.commit_arm(coverage_pat);
                    let exhaustiveness =
                        engine.finalize_exhaustiveness(ctx.declarations, ctx.store, &ctx.hierarchy, &mut ctx.rigids, ctx.enum_table, ctx.data_table);
                    if matches!(exhaustiveness, crate::match_semantics::ExhaustivenessResult::Proven) {
                        ctx.emit_diagnostic(crate::diagnostic::SemanticDiagnostic::warning_in(
                            ctx.current_module.clone(),
                            crate::diagnostic::DiagnosticCode::PatternIrrefutableIfLet,
                            "irrefutable `while let` pattern always matches; consider using `loop` or `while true`",
                            while_let.pattern.range(),
                        ));
                    }
                    if stable_scrutinee.is_some() {
                        negative_refinement = crate::checker::pattern::pattern_negative_refinement_type(ctx, &subject, &pattern_res);
                    }
                }
                if let Ok(mut proof) = pattern_common_proof(ctx, &pattern_res) {
                    if let Some(ref r) = super::selector_interception::resolve_selector_arm_refinement(ctx, &subject, &pattern_res) {
                        super::selector_interception::merge_selector_refinement_into_proof(r, &mut proof);
                    }
                    if !proof.local_equalities.is_empty() {
                        ctx.active_local_constraints.extend(proof.local_equalities.iter().cloned());
                    }
                    if !proof.selector_refinements.is_empty() {
                        ctx.active_selector_refinements.extend(proof.selector_refinements.iter().cloned());
                    }
                    if (!proof.bindings.is_empty() || !proof.equalities.is_empty())
                        && let Some(ref mut ret_contract) = ctx.expected_return
                        && !ret_contract.is_dynamic
                    {
                        ret_contract.ty = crate::checker::gadt_proof::apply_branch_proof(ctx.store, &proof, ret_contract.ty);
                    }
                    branch_proof_env = proof;
                }
            }
            for b in arm_bindings.iter() {
                ctx.attach_causal_invalidity_to_binding(b.binding, val_typed.causal_invalidity);
            }
            if is_real_pass {
                ctx.record_pattern_site_resolution(crate::match_semantics::PatternSiteResolution {
                    kind: crate::match_semantics::PatternSiteKind::WhileLet,
                    range: while_let.pattern.range(),
                    subject: val_typed.knowledge.clone(),
                    pattern: pattern_res,
                    bindings: arm_bindings.into_boxed_slice(),
                    proof: branch_proof_env,
                    usefulness,
                    dynamic_checked_boundary: false,
                    negative_refinement,
                });
            }
        });
        step_ctx.active_local_constraints = saved_local_constraints;
        step_ctx.active_selector_refinements = saved_selector_refinements;
        step_ctx.expected_return = saved_expected_return;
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

        (backedge, exit_flow, breaks, val_typed.causal_invalidity.join(body_res.causal_invalidity))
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
            let status = ctx.publish_flow_join_failure(failure, while_let.range);
            let mut typed = TypedExpression::established(ctx.store.unit(), EvidenceOrigin::Flow, while_let.range);
            typed.status = status;
            return typed;
        }
    };

    // Final real pass at stable header
    let (_backedge, exit_flow, breaks, causal) = evaluate_step(ctx, &fixpoint.header, true);

    let mut exit_states = Vec::new();
    if exit_flow.is_reachable() {
        exit_states.push(exit_flow);
    }
    for brk in breaks {
        if brk.is_reachable() {
            exit_states.push(brk);
        }
    }

    let join_status = if exit_states.is_empty() {
        ctx.flow = FlowState::unreachable();
        None
    } else if exit_states.len() == 1 {
        ctx.flow = exit_states.pop().unwrap();
        None
    } else {
        match ctx.join_flow_states(&exit_states) {
            Ok(flow) => {
                ctx.flow = flow;
                None
            }
            Err(failure) => Some(ctx.publish_flow_join_failure(failure, while_let.range)),
        }
    };

    let mut typed = TypedExpression::established(ctx.store.unit(), EvidenceOrigin::Flow, while_let.range);
    if let Some(status) = join_status {
        typed.status = status;
    }
    typed.causal_invalidity = causal;
    typed
}

fn synthesize_if_expr(ctx: &mut CheckingContext<'_>, if_expr: &telos_ast::ast::IfExpr, expected: &ExpectedType) -> TypedExpression {
    use super::control::{ExecutableRegionResult, analyze_condition_split, join_branch_results};

    let before = ctx.flow.clone();
    let split = analyze_condition_split(ctx, &if_expr.condition);

    let no_branch_result_expectation = ExpectedType::None;
    let branch_expected = if if_expr.else_branch.is_some() {
        expected
    } else {
        &no_branch_result_expectation
    };
    let then_result = if split.when_true.is_reachable() {
        ctx.flow = split.when_true;
        super::control::analyze_branch(ctx, &if_expr.then_branch, branch_expected)
    } else {
        if let Expr::LexicalBlock(block) = &if_expr.then_branch {
            ctx.record_statements_skipped_as_unreachable(&block.body);
        }
        ctx.record_expression_skipped_as_unreachable(&if_expr.then_branch);
        ExecutableRegionResult {
            value: None,
            flow: FlowState::unreachable(),
            causal_invalidity: CausalInvalidity::Clean,
        }
    };

    ctx.flow = before;
    let else_result = match &if_expr.else_branch {
        Some(else_branch) if split.when_false.is_reachable() => {
            ctx.flow = split.when_false;
            super::control::analyze_branch(ctx, else_branch, branch_expected)
        }
        Some(else_branch) => {
            if let Expr::LexicalBlock(block) = else_branch {
                ctx.record_statements_skipped_as_unreachable(&block.body);
            }
            ctx.record_expression_skipped_as_unreachable(else_branch);
            ExecutableRegionResult {
                value: None,
                flow: FlowState::unreachable(),
                causal_invalidity: CausalInvalidity::Clean,
            }
        }
        None if split.when_false.is_reachable() => ExecutableRegionResult {
            value: Some(TypedExpression::established(ctx.store.unit(), EvidenceOrigin::Flow, if_expr.range)),
            flow: split.when_false,
            causal_invalidity: CausalInvalidity::Clean,
        },
        None => ExecutableRegionResult {
            value: None,
            flow: FlowState::unreachable(),
            causal_invalidity: CausalInvalidity::Clean,
        },
    };

    let mut result = join_branch_results(ctx, split.causal_invalidity, &then_result, &else_result, expected, if_expr.range);
    if if_expr.else_branch.is_none() {
        result.knowledge = TypeKnowledge::established(ctx.store.unit(), EvidenceOrigin::Flow);
        result.local_type = None;
        result.joined_static_kind = None;
    }
    result
}

/// Checks `let P [: T] = E1 then E2`. The head is checked as an ordinary `let`
/// binding inside a fresh scope, so `E1` resolves against the enclosing scope.
/// The body is checked inside that scope, and the expression takes the body's
/// type and flow once the bindings have been closed.
fn synthesize_let_expr(ctx: &mut CheckingContext<'_>, let_expr: &telos_ast::ast::LetExpr, expected: &ExpectedType) -> TypedExpression {
    use super::control::{analyze_branch, join_single_region};
    use super::statement::{LetBindingParts, check_let_binding};

    let binding_range: telos_common::range::SourceRange = (let_expr.range.start..let_expr.initializer.range().end).into();
    ctx.push_scope();
    check_let_binding(
        ctx,
        LetBindingParts {
            kind: telos_ast::ast::BindingKind::Let,
            pattern: &let_expr.pattern,
            annotation: let_expr.annotation.as_ref(),
            value: Some(&let_expr.initializer),
            range: binding_range,
        },
    );
    let body = analyze_branch(ctx, &let_expr.body, expected);
    ctx.pop_scope();
    join_single_region(ctx, &body, expected, let_expr.range)
}

pub(crate) fn callable_target_for_data_info(data_info: &DataInfo) -> CallableApplicationTarget {
    let parameters = data_info
        .constructor
        .parameters
        .iter()
        .map(|p| {
            let mut param = CallableParameter::new(p.local_name.to_string(), p.declared_type.to_knowledge());
            if let Some(label) = &p.external_label {
                param = param.with_label(label.to_string());
            }
            param
        })
        .collect::<Vec<_>>();
    let selector = match data_info.shape {
        DataShape::Tuple => {
            let slots = data_info
                .constructor
                .parameters
                .iter()
                .map(|p| {
                    if let Some(label) = &p.external_label {
                        SelectorSlot::Label(label.to_string())
                    } else {
                        SelectorSlot::Positional
                    }
                })
                .collect::<Vec<_>>();
            Selector::method(&*data_info.owner.name, slots)
                .unwrap_or_else(|_| Selector::new(SelectorBase::Named(data_info.owner.name.to_string()), SelectorKind::Method, Box::new([])).unwrap())
        }
        DataShape::Record => {
            let slots = data_info
                .constructor
                .parameters
                .iter()
                .map(|p| {
                    if let Some(label) = &p.external_label {
                        SelectorSlot::Label(label.to_string())
                    } else {
                        SelectorSlot::Label(p.local_name.to_string())
                    }
                })
                .collect::<Vec<_>>();
            Selector::method(&*data_info.owner.name, slots)
                .unwrap_or_else(|_| Selector::new(SelectorBase::Named(data_info.owner.name.to_string()), SelectorKind::Method, Box::new([])).unwrap())
        }
    };
    let mut signature = CallableSignature::new(
        selector,
        parameters,
        TypeKnowledge::established(data_info.constructor.result_type_template, EvidenceOrigin::DeclarationSemantics),
    )
    .with_kind(CallableSemanticKind::Constructor);
    if let Some(generics) = &data_info.generic_signature {
        signature = signature.with_generics(generics.clone());
    }
    let mut target = CallableApplicationTarget::data_constructor(data_info.constructor.constructor.clone(), signature);
    if let Some(template) = data_info.constructor_template.as_ref()
        && template
            .parameters
            .iter()
            .any(|contribution| matches!(contribution, crate::data_semantics::DataConstructorParameterContribution::Expansion(_)))
    {
        target = target.with_data_constructor_shape(DataConstructorShapeAdapter::new(data_info.shape, template.clone()));
    }
    target
}

fn compute_data_argument_mapping_from_record(data_info: &DataInfo, entries: &[telos_ast::ast::RecordConstructionEntry]) -> Option<Box<[u32]>> {
    let mut mapping = Vec::with_capacity(entries.len());
    for entry in entries {
        let comp_idx = data_info
            .components
            .iter()
            .position(|component| component.external_label.as_deref().unwrap_or(component.local_name.as_ref()) == entry.label.as_str())?;
        mapping.push(comp_idx as u32);
    }
    if mapping.len() == entries.len() {
        Some(mapping.into_boxed_slice())
    } else {
        None
    }
}

fn compute_data_argument_mapping_from_pack(data_info: &DataInfo, args: &[PackItem]) -> Option<Box<[u32]>> {
    let mut mapping = Vec::with_capacity(args.len());
    for (i, item) in args.iter().enumerate() {
        match item {
            PackItem::Positional { .. } => {
                let comp_idx = data_info.constructor.parameters.get(i)?.component.index;
                mapping.push(comp_idx);
            }
            PackItem::Labeled { label, .. } => {
                let label_text = match label {
                    PackLabel::Static { text, .. } => text.as_str(),
                    PackLabel::Computed { .. } => return None,
                };
                let param = data_info
                    .constructor
                    .parameters
                    .iter()
                    .find(|p| p.external_label.as_deref() == Some(label_text) || (p.external_label.is_none() && p.local_name.as_ref() == label_text))?;
                mapping.push(param.component.index);
            }
            PackItem::Expand { .. } => return None,
        }
    }
    if mapping.len() == args.len() {
        Some(mapping.into_boxed_slice())
    } else {
        None
    }
}

fn compute_shape_aware_data_argument_mapping(
    data_info: &DataInfo,
    target: &CallableApplicationTarget,
    arguments: &[super::call::ApplicationArgument<'_>],
    specialized_type: TypeId,
    store: &mut crate::types::store::TypeStore,
) -> Option<Box<[u32]>> {
    let adapter = target.data_constructor_shape.as_ref()?;
    let shape = crate::data_semantics::materialize_data_product_shape(store, data_info, specialized_type).ok()?;
    adapter.argument_to_components(arguments, store, &shape)
}

fn checked_variant_construction_arguments(
    ctx: &CheckingContext<'_>,
    variant: &crate::enum_semantics::VariantInfo,
    arguments: &[super::call::ApplicationArgument<'_>],
) -> Option<Vec<crate::static_definition::CheckedStaticConstructionArgument>> {
    use super::call::ApplicationArgument;

    let constructor = variant.constructor.as_ref()?;
    let mut used = std::collections::BTreeSet::new();
    let mut next_positional = 0usize;
    let mut checked = Vec::with_capacity(arguments.len());
    for argument in arguments {
        let (parameter_index, expression_id) = match *argument {
            ApplicationArgument::Positional { expression, .. } => {
                while used.contains(&next_positional) {
                    next_positional = next_positional.checked_add(1)?;
                }
                let index = next_positional;
                next_positional = next_positional.checked_add(1)?;
                (index, ctx.expression_id_for_static_range(expression.range())?)
            }
            ApplicationArgument::Labeled { label, expression, .. } => {
                let index = constructor
                    .parameters
                    .iter()
                    .position(|parameter| parameter.external_label.as_deref() == Some(label) || parameter.local_name.as_ref() == label)?;
                (index, ctx.expression_id_for_static_range(expression.range())?)
            }
            ApplicationArgument::PreAnalyzed { label, typed, .. } => {
                let index = match label {
                    Some(label) => constructor
                        .parameters
                        .iter()
                        .position(|parameter| parameter.external_label.as_deref() == Some(label) || parameter.local_name.as_ref() == label)?,
                    None => {
                        while used.contains(&next_positional) {
                            next_positional = next_positional.checked_add(1)?;
                        }
                        let index = next_positional;
                        next_positional = next_positional.checked_add(1)?;
                        index
                    }
                };
                (index, typed.expression_id?)
            }
            ApplicationArgument::DynamicLabel { .. } | ApplicationArgument::Expansion { .. } => return None,
        };
        if !used.insert(parameter_index) {
            return None;
        }
        let parameter = constructor.parameters.get(parameter_index)?;
        checked.push(crate::static_definition::CheckedStaticConstructionArgument {
            expression: expression_id,
            payload: crate::static_definition::CheckedStaticPayloadId::VariantField(parameter.field.clone()),
        });
    }
    Some(checked)
}

fn specialize_data_constructor_target_with_bindings(
    ctx: &mut CheckingContext<'_>,
    data_info: &DataInfo,
    supplied_arguments: &[(usize, crate::types::store::StaticArgument)],
    fully_bound: bool,
) -> Option<CallableApplicationTarget> {
    let mut environment = crate::types::environment::TypeEnvironment::new();
    let mut fixed_generics = Vec::new();
    if let Some(generics) = &data_info.generic_signature {
        for (index, argument) in supplied_arguments {
            let Some(&parameter) = generics.parameters.get(*index) else {
                continue;
            };
            match argument {
                crate::types::store::StaticArgument::Term(ty) => {
                    environment
                        .bind_param(parameter, *ty)
                        .expect("expression specialization environment is source mutable");
                    fixed_generics.push((parameter, *ty));
                }
                crate::types::store::StaticArgument::RecordRow(row) => environment
                    .bind_row(parameter, *row)
                    .expect("expression specialization environment is source mutable"),
                crate::types::store::StaticArgument::DynamicType => environment
                    .bind_dynamic(parameter)
                    .expect("expression specialization environment is source mutable"),
                crate::types::store::StaticArgument::Value(value) => environment
                    .bind_value(parameter, *value)
                    .expect("expression specialization environment is source mutable"),
            }
        }
    }

    let mut target = callable_target_for_data_info(data_info);
    let result_type = TypeView::new(data_info.constructor.result_type_template, environment.clone()).materialize(ctx.store);
    let parameters = if fully_bound {
        let shape = crate::data_semantics::materialize_data_product_shape(ctx.store, data_info, result_type).ok()?;
        if shape.state != crate::data_semantics::DataProductShapeState::Concrete {
            return None;
        }
        shape
            .components
            .iter()
            .enumerate()
            .map(|(index, component)| {
                let knowledge = component
                    .ty
                    .map(|ty| TypeKnowledge::established(ty, EvidenceOrigin::ConstructorSemantics))
                    .unwrap_or_else(|| TypeKnowledge::Dynamic(DynamicReason::ExplicitEscape));
                let local_name = component
                    .local_name
                    .as_deref()
                    .or(component.label.as_deref())
                    .map(str::to_owned)
                    .unwrap_or_else(|| format!("_{index}"));
                let mut parameter = CallableParameter::new(local_name, knowledge);
                if let Some(label) = &component.label {
                    parameter = parameter.with_label(label.to_string());
                }
                Some(parameter)
            })
            .collect::<Option<Vec<_>>>()?
    } else {
        data_info
            .constructor
            .parameters
            .iter()
            .map(|parameter| {
                let ty = TypeView::new(parameter.declared_type.canonical_type()?, environment.clone()).materialize(ctx.store);
                let mut callable_parameter = CallableParameter::new(
                    parameter.local_name.to_string(),
                    TypeKnowledge::established(ty, EvidenceOrigin::ConstructorSemantics),
                );
                if let Some(label) = &parameter.external_label {
                    callable_parameter = callable_parameter.with_label(label.to_string());
                }
                Some(callable_parameter)
            })
            .collect::<Option<Vec<_>>>()?
    };
    let signature = CallableSignature::new(
        target.signature.selector.clone(),
        parameters,
        TypeKnowledge::established(result_type, EvidenceOrigin::ConstructorSemantics),
    )
    .with_kind(CallableSemanticKind::Constructor);
    target.signature = if let Some(generics) = &data_info.generic_signature {
        // A fully applied data owner has already fixed every declaration
        // argument, including heterogeneous pack/row/value domains. Partial
        // Type bindings keep the declaration telescope so the shared call
        // solver can infer only the remaining parameters.
        if fully_bound { signature } else { signature.with_generics(generics.clone()) }
    } else {
        signature
    };
    Some(target.with_fixed_generics(fixed_generics))
}

fn specialize_data_constructor_target(
    ctx: &mut CheckingContext<'_>,
    data_info: &DataInfo,
    supplied_arguments: &[crate::types::store::StaticArgument],
) -> Option<CallableApplicationTarget> {
    let indexed = supplied_arguments.iter().copied().enumerate().collect::<Vec<_>>();
    let fully_bound = data_info
        .generic_signature
        .as_ref()
        .is_none_or(|generics| supplied_arguments.len() >= generics.parameters.len());
    specialize_data_constructor_target_with_bindings(ctx, data_info, &indexed, fully_bound)
}

fn specialize_record_constructor_from_syntax(
    ctx: &mut CheckingContext<'_>,
    data_info: &DataInfo,
    record: &telos_ast::ast::RecordConstructionExpr,
) -> Result<Option<CallableApplicationTarget>, ()> {
    let Some(arguments) = record.generic_arguments.as_ref() else {
        return Ok(None);
    };
    let Some(generics) = data_info.generic_signature.as_ref() else {
        ctx.emit_diagnostic(SemanticDiagnostic::error_in(
            ctx.current_module.clone(),
            DiagnosticCode::ApplicationTooManyArguments,
            format!("type `{}` is not generic", record.target.leaf_name()),
            record.target.range,
        ));
        return Err(());
    };

    let contains_hole = arguments.iter().any(|argument| matches!(argument, GenericArgumentSyntax::InferenceHole { .. }));

    if !contains_hole {
        // Fully explicit constructor applications use the canonical type-form
        // resolver. That path already validates binder modes/kinds and produces
        // heterogeneous StaticArgument values for rows, packs, Types, and
        // compile-time values.
        let origin = TypeAnnotation {
            expr: TypeAnnotationExpr::Reference(record.target.clone()),
            range: record.target.range,
        };
        let application = TypeAnnotation {
            expr: TypeAnnotationExpr::Application {
                origin: Box::new(origin),
                arguments: arguments.clone(),
                range: record.range,
            },
            range: record.range,
        };
        let formation_site = crate::types::annotation::TypeFormationSite::module(ctx.current_module.clone());
        let resolver = ctx.resolver.clone();
        let (resolution, _) = ctx.resolve_type_form(resolver.inner(), &formation_site, &application);
        let crate::types::annotation::TypeFormResolution::Ready(owner_form) = resolution else {
            return Err(());
        };
        let supplied_arguments = if let Some((owner, supplied_arguments)) = ctx.store.applied_nominal_static_parts(owner_form) {
            if owner != data_info.owner {
                ctx.emit_diagnostic(SemanticDiagnostic::error_in(
                    ctx.current_module.clone(),
                    DiagnosticCode::AnnotationUnsupported,
                    "explicit data-constructor generic application resolved to a different nominal owner",
                    record.range,
                ));
                return Err(());
            }
            supplied_arguments
        } else if data_info.owner == crate::core_surface::identity::StructuralDomainUniverseIds::canonical().record {
            let TypeData::Record(row) = ctx.store.get(owner_form) else {
                ctx.emit_diagnostic(SemanticDiagnostic::error_in(
                    ctx.current_module.clone(),
                    DiagnosticCode::AnnotationUnsupported,
                    "explicit Record constructor application did not resolve to a structural record row",
                    record.range,
                ));
                return Err(());
            };
            vec![crate::types::store::StaticArgument::RecordRow(*row)]
        } else if data_info.owner == ctx.core_ids.tuple || data_info.owner == ctx.core_ids.pack {
            let complete = ctx.store.project_complete(owner_form).map_err(|_| ())?;
            vec![crate::types::store::StaticArgument::Term(complete)]
        } else {
            ctx.emit_diagnostic(SemanticDiagnostic::error_in(
                ctx.current_module.clone(),
                DiagnosticCode::AnnotationUnsupported,
                "explicit data-constructor generic application did not preserve recoverable generic arguments",
                record.range,
            ));
            return Err(());
        };
        let required_fixed = generics
            .parameter_modes
            .iter()
            .take_while(|mode| **mode == crate::types::parameter::GenericParameterMode::Single)
            .count();
        if supplied_arguments.len() < required_fixed {
            ctx.emit_diagnostic(SemanticDiagnostic::error_in(
                ctx.current_module.clone(),
                DiagnosticCode::ApplicationTooManyArguments,
                format!(
                    "generic constructor `{}` requires {} fixed generic argument(s), but {} were supplied",
                    record.target.leaf_name(),
                    required_fixed,
                    supplied_arguments.len()
                ),
                record.range,
            ));
            return Err(());
        }
        return specialize_data_constructor_target(ctx, data_info, &supplied_arguments).map(Some).ok_or(());
    }

    // Explicit holes occupy real generic slots. Required fixed parameters must
    // still be present, while a trailing variadic binder may consume zero
    // contributions. Thus `Pair<_>` is incomplete, but `Mixed<_>` for
    // `Mixed<T, **Fs>` means "infer T, Fs = empty".
    let fixed_count = generics
        .parameter_modes
        .iter()
        .take_while(|mode| **mode == crate::types::parameter::GenericParameterMode::Single)
        .count();
    let has_trailing_variadic = fixed_count < generics.parameters.len();
    let max_slots = fixed_count + usize::from(has_trailing_variadic);
    if arguments.len() < fixed_count || arguments.len() > max_slots {
        ctx.emit_diagnostic(SemanticDiagnostic::error_in(
            ctx.current_module.clone(),
            DiagnosticCode::ApplicationTooManyArguments,
            format!(
                "generic constructor `{}` requires {} fixed generic slot(s) before its optional trailing variadic contribution",
                record.target.leaf_name(),
                fixed_count
            ),
            record.range,
        ));
        return Err(());
    }

    let formation_site = crate::types::annotation::TypeFormationSite::module(ctx.current_module.clone());
    let resolver = ctx.resolver.clone();
    let mut bindings = Vec::new();
    for (index, argument) in arguments.iter().enumerate() {
        if matches!(argument, GenericArgumentSyntax::InferenceHole { .. }) {
            continue;
        }
        let kind = generics.parameter_kinds.get(index).copied().unwrap_or(KindId::TYPE);
        let mode = generics
            .parameter_modes
            .get(index)
            .copied()
            .unwrap_or(crate::types::parameter::GenericParameterMode::Single);
        match (mode, kind, argument) {
            (crate::types::parameter::GenericParameterMode::Single, _, GenericArgumentSyntax::Single(annotation)) => {
                let (resolution, _) = ctx.resolve_type_form(resolver.inner(), &formation_site, annotation);
                let crate::types::annotation::TypeFormResolution::Ready(ty) = resolution else {
                    return Err(());
                };
                if ctx.store.kind_of(ty) != kind {
                    ctx.emit_diagnostic(SemanticDiagnostic::error_in(
                        ctx.current_module.clone(),
                        DiagnosticCode::ApplicationArgumentKindMismatch,
                        format!(
                            "generic constructor argument has kind `{}`, but this slot expects `{}`",
                            ctx.store.format_kind(ctx.store.kind_of(ty)),
                            ctx.store.format_kind(kind)
                        ),
                        argument.range(),
                    ));
                    return Err(());
                }
                bindings.push((index, crate::types::store::StaticArgument::Term(ty)));
            }
            (crate::types::parameter::GenericParameterMode::LabeledPack, KindId::RECORD_ROW, GenericArgumentSyntax::Expansion(expansion))
                if expansion.mode == telos_ast::ast::ExpansionMode::Labeled =>
            {
                let (resolution, _) = ctx.resolve_type_form(resolver.inner(), &formation_site, &expansion.operand);
                let crate::types::annotation::TypeFormResolution::Ready(ty) = resolution else {
                    return Err(());
                };
                let TypeData::Record(row) = ctx.store.get(ty) else {
                    ctx.emit_diagnostic(SemanticDiagnostic::error_in(
                        ctx.current_module.clone(),
                        DiagnosticCode::ApplicationArgumentKindMismatch,
                        "RecordFields constructor arguments require a labeled record-row expansion",
                        expansion.range,
                    ));
                    return Err(());
                };
                bindings.push((index, crate::types::store::StaticArgument::RecordRow(*row)));
            }
            (crate::types::parameter::GenericParameterMode::PositionalPack, KindId::POSITIONAL_TYPE_PACK, GenericArgumentSyntax::Expansion(expansion))
                if expansion.mode == telos_ast::ast::ExpansionMode::Positional =>
            {
                let (resolution, _) = ctx.resolve_type_form(resolver.inner(), &formation_site, &expansion.operand);
                let crate::types::annotation::TypeFormResolution::Ready(ty) = resolution else {
                    return Err(());
                };
                let pack = ctx.store.project_positionals(ty).map_err(|_| ())?;
                bindings.push((index, crate::types::store::StaticArgument::Term(pack)));
            }
            (crate::types::parameter::GenericParameterMode::LabeledPack, KindId::LABELED_TYPE_PACK, GenericArgumentSyntax::Expansion(expansion))
                if expansion.mode == telos_ast::ast::ExpansionMode::Labeled =>
            {
                let (resolution, _) = ctx.resolve_type_form(resolver.inner(), &formation_site, &expansion.operand);
                let crate::types::annotation::TypeFormResolution::Ready(ty) = resolution else {
                    return Err(());
                };
                let pack = ctx.store.project_labeled(ty).map_err(|_| ())?;
                bindings.push((index, crate::types::store::StaticArgument::Term(pack)));
            }
            (crate::types::parameter::GenericParameterMode::CompletePack, KindId::COMPLETE_TYPE_PACK, GenericArgumentSyntax::Expansion(expansion))
                if expansion.mode == telos_ast::ast::ExpansionMode::Complete =>
            {
                let (resolution, _) = ctx.resolve_type_form(resolver.inner(), &formation_site, &expansion.operand);
                let crate::types::annotation::TypeFormResolution::Ready(ty) = resolution else {
                    return Err(());
                };
                let pack = ctx.store.project_complete(ty).map_err(|_| ())?;
                bindings.push((index, crate::types::store::StaticArgument::Term(pack)));
            }
            _ => {
                ctx.emit_diagnostic(SemanticDiagnostic::error_in(
                    ctx.current_module.clone(),
                    DiagnosticCode::AnnotationUnsupported,
                    "explicit constructor generic argument is incompatible with this binder; use the matching value, pack expansion, or `_`",
                    argument.range(),
                ));
                return Err(());
            }
        }
    }

    if has_trailing_variadic && arguments.len() == fixed_count {
        let variadic_index = fixed_count;
        let mode = generics.parameter_modes[variadic_index];
        let kind = generics.parameter_kinds[variadic_index];
        let empty = match (mode, kind) {
            (crate::types::parameter::GenericParameterMode::LabeledPack, KindId::RECORD_ROW) => {
                let row = ctx.store.record_row_checked(Vec::new(), RecordRowTail::Closed).map_err(|_| ())?;
                crate::types::store::StaticArgument::RecordRow(row)
            }
            (crate::types::parameter::GenericParameterMode::PositionalPack, KindId::POSITIONAL_TYPE_PACK) => {
                let pack = ctx.store.type_pack(Box::new([])).map_err(|_| ())?;
                crate::types::store::StaticArgument::Term(pack)
            }
            (crate::types::parameter::GenericParameterMode::LabeledPack, KindId::LABELED_TYPE_PACK) => {
                let pack = ctx.store.labeled_type_pack(Box::new([])).map_err(|_| ())?;
                crate::types::store::StaticArgument::Term(pack)
            }
            (crate::types::parameter::GenericParameterMode::CompletePack, KindId::COMPLETE_TYPE_PACK) => {
                let positionals = ctx.store.type_pack(Box::new([])).map_err(|_| ())?;
                let labeled = ctx.store.labeled_type_pack(Box::new([])).map_err(|_| ())?;
                let pack = ctx.store.complete_type_pack(positionals, labeled).map_err(|_| ())?;
                crate::types::store::StaticArgument::Term(pack)
            }
            _ => {
                ctx.emit_diagnostic(SemanticDiagnostic::error_in(
                    ctx.current_module.clone(),
                    DiagnosticCode::AnnotationUnsupported,
                    "the trailing variadic generic binder has an unsupported zero-contribution domain",
                    record.range,
                ));
                return Err(());
            }
        };
        bindings.push((variadic_index, empty));
    }

    specialize_data_constructor_target_with_bindings(ctx, data_info, &bindings, false)
        .map(Some)
        .ok_or(())
}

fn synthesize_record_construction(ctx: &mut CheckingContext<'_>, record: &telos_ast::ast::RecordConstructionExpr, expected: &ExpectedType) -> TypedExpression {
    let members: Vec<String> = record.target.members.iter().map(|m| m.name.clone()).collect();
    let decl_opt = ctx.resolve_type_name_with_path(&record.target.root, &members);
    let Some(decl_id) = decl_opt else {
        let cause = ctx.emit_diagnostic(SemanticDiagnostic::error_in(
            ctx.current_module.clone(),
            DiagnosticCode::AnnotationUnresolved,
            format!("unresolved type `{}`", record.target.root),
            record.target.range,
        ));
        let mut typed = TypedExpression::unknown(UnknownReason::SuppressedByInvalidCause);
        if let Some(cause) = cause {
            typed.invalidate(cause);
        }
        return typed;
    };

    let Some(data_info) = ctx.data_info(&decl_id).cloned() else {
        ctx.emit_diagnostic(SemanticDiagnostic::error_in(
            ctx.current_module.clone(),
            DiagnosticCode::AnnotationUnresolved,
            format!("type `{}` is not a data declaration", record.target.leaf_name()),
            record.range,
        ));
        return TypedExpression::unknown(UnknownReason::SuppressedByInvalidCause);
    };

    let premise = CallPremise::established(TypeKnowledge::established(data_info.root_form, EvidenceOrigin::DeclarationSemantics));
    let args: Vec<super::call::ApplicationArgument<'_>> = record
        .entries
        .iter()
        .map(|entry| super::call::ApplicationArgument::Labeled {
            label: &entry.label,
            expression: &entry.value,
            range: entry.range,
        })
        .collect();

    let mut target = callable_target_for_data_info(&data_info);
    target.access_denied = !ctx.data_constructor_is_accessible(&data_info);
    match specialize_record_constructor_from_syntax(ctx, &data_info, record) {
        Ok(Some(mut specialized)) => {
            specialized.access_denied = !ctx.data_constructor_is_accessible(&data_info);
            target = specialized;
        }
        Ok(None) => {}
        Err(()) => return TypedExpression::unknown(UnknownReason::SuppressedByInvalidCause),
    }
    let result = apply_resolved_callable(ctx, &target, &premise, &args, expected, record.range);
    let result_type = result.knowledge.ty().or_else(|| target.signature.return_type.ty());
    let argument_mapping = result_type
        .and_then(|result_type| compute_shape_aware_data_argument_mapping(&data_info, &target, &args, result_type, ctx.store))
        .or_else(|| compute_data_argument_mapping_from_record(&data_info, &record.entries));
    if let (Some(result_type), Some(expression)) = (result_type, ctx.current_expression_id()) {
        ctx.record_associated_resolution(
            expression,
            AssociatedResolution {
                owner_form: data_info.root_form,
                lookup_owner: data_info.owner.clone(),
                family: None,
                kind: AssociatedResolutionKind::StaticInvoke {
                    member: AssociatedMemberId::DataConstructor(data_info.constructor.constructor.clone()),
                    target: InvocationTargetId::DataConstructor(data_info.constructor.constructor.clone()),
                    result_type,
                    argument_mapping: argument_mapping.clone(),
                },
            },
        );
        if let Some(mapping) = argument_mapping.as_deref() {
            let arguments = record
                .entries
                .iter()
                .zip(mapping)
                .map(|(entry, component_index)| {
                    let component = data_info.components.get(*component_index as usize)?;
                    Some(crate::static_definition::CheckedStaticConstructionArgument {
                        expression: ctx.expression_id_for_static_range(entry.value.range())?,
                        payload: crate::static_definition::CheckedStaticPayloadId::DataComponent(component.id.clone()),
                    })
                })
                .collect::<Option<Vec<_>>>();
            if let Some(arguments) = arguments {
                ctx.record_checked_static_construction(crate::static_definition::CheckedStaticConstruction {
                    expression,
                    target: InvocationTargetId::DataConstructor(data_info.constructor.constructor.clone()),
                    result_type,
                    arguments: arguments.into_boxed_slice(),
                });
            }
        }
    }
    result.into()
}

/// Checks a value-parameter static-definition application at the ordinary
/// TypeForm boundary. The linked resolver supplies the exact target product;
/// the checked evaluator product retains parameter order and argument identity.
fn analyze_checked_static_application(ctx: &mut CheckingContext<'_>, annotation: &telos_ast::ast::TypeAnnotation) -> Option<TypedExpression> {
    use crate::static_definition::CheckedStaticApplicationArgument as CheckedArgument;
    use telos_ast::ast::{GenericArgumentSyntax, TypeAnnotationExpr};

    let TypeAnnotationExpr::Application { origin, arguments, range } = &annotation.expr else {
        return None;
    };
    let TypeAnnotationExpr::Reference(reference) = &origin.expr else {
        return None;
    };
    let members = reference.members.iter().map(|member| member.name.clone()).collect::<Vec<_>>();
    let (target, target_product) = ctx.resolver.resolve_static_definition_name(&ctx.current_module, &reference.root, &members)?;

    // Preserve the C3 alias projection for compatible Type-valued aliases.
    if target_product.alias_info.is_some() {
        return None;
    }

    let signature = target_product.definition.signature.clone();
    if arguments.len() != signature.parameters.len() {
        ctx.emit_diagnostic(SemanticDiagnostic::error_in(
            ctx.current_module.clone(),
            DiagnosticCode::ApplicationTooManyArguments,
            format!(
                "static definition `{}` expects {} arguments but received {}",
                target.name,
                signature.parameters.len(),
                arguments.len()
            ),
            *range,
        ));
        return Some(TypedExpression::unknown(UnknownReason::SuppressedByInvalidCause));
    }

    let mut checked_arguments = Vec::with_capacity(arguments.len());
    for (parameter, argument) in signature.parameters.iter().zip(arguments) {
        match parameter.domain {
            crate::static_domain::StaticValueDomain::Kind(expected_kind) => {
                let Some(type_form) = static_application_argument_type_form(argument) else {
                    ctx.emit_diagnostic(SemanticDiagnostic::error_in(
                        ctx.current_module.clone(),
                        DiagnosticCode::ApplicationArgumentKindMismatch,
                        format!(
                            "argument {} of `{}` requires kind {}",
                            parameter.index + 1,
                            target.name,
                            ctx.store.format_kind(expected_kind)
                        ),
                        argument.range(),
                    ));
                    return Some(TypedExpression::unknown(UnknownReason::SuppressedByInvalidCause));
                };
                let typed = analyze_expression(ctx, &Expr::TypeForm(Box::new(type_form)), &ExpectedType::None);
                if !matches!(typed.status, AnalysisStatus::Ready) {
                    return Some(TypedExpression::unknown(UnknownReason::SuppressedByInvalidCause));
                }
                let Some(expression) = typed.expression_id else {
                    return Some(TypedExpression::unknown(UnknownReason::SuppressedByInvalidCause));
                };
                let actual_kind = match typed.denotation.as_ref() {
                    Some(SemanticDenotation::TypeForm(form) | SemanticDenotation::StaticTerm(form)) => Some(ctx.store.kind_of(*form)),
                    Some(SemanticDenotation::StaticApplication(application)) => ctx
                        .checked_static_applications
                        .iter()
                        .find(|candidate| candidate.id == *application)
                        .and_then(|candidate| candidate.signature.result_domain.as_kind()),
                    _ => None,
                };
                if actual_kind != Some(expected_kind) {
                    ctx.emit_diagnostic(SemanticDiagnostic::error_in(
                        ctx.current_module.clone(),
                        DiagnosticCode::ApplicationArgumentKindMismatch,
                        format!("argument {} of `{}` has the wrong kind", parameter.index + 1, target.name),
                        argument.range(),
                    ));
                    return Some(TypedExpression::unknown(UnknownReason::SuppressedByInvalidCause));
                }
                if let Some(SemanticDenotation::TypeForm(form) | SemanticDenotation::StaticTerm(form)) = typed.denotation {
                    checked_arguments.push(CheckedArgument::Kinded {
                        parameter_index: parameter.index,
                        term: form,
                    });
                } else {
                    checked_arguments.push(CheckedArgument::KindedExpression {
                        parameter_index: parameter.index,
                        expression,
                    });
                }
            }
            crate::static_domain::StaticValueDomain::ValueType(expected_type) => {
                let value_expression = match argument {
                    GenericArgumentSyntax::Value(expression) => (**expression).clone(),
                    GenericArgumentSyntax::Single(type_form) => match &type_form.expr {
                        TypeAnnotationExpr::Reference(reference) if reference.members.is_empty() => Expr::Var {
                            value: reference.root.clone(),
                            range: type_form.range,
                        },
                        _ => Expr::TypeForm(Box::new(type_form.clone())),
                    },
                    GenericArgumentSyntax::Labeled { .. }
                    | GenericArgumentSyntax::Expansion(_)
                    | GenericArgumentSyntax::Remainder(_)
                    | GenericArgumentSyntax::InferenceHole { .. } => {
                        ctx.emit_diagnostic(SemanticDiagnostic::error_in(
                            ctx.current_module.clone(),
                            DiagnosticCode::ApplicationArgumentKindMismatch,
                            format!("argument {} of `{}` does not accept an expansion", parameter.index + 1, target.name),
                            argument.range(),
                        ));
                        return Some(TypedExpression::unknown(UnknownReason::SuppressedByInvalidCause));
                    }
                };
                let typed = analyze_expression(
                    ctx,
                    &value_expression,
                    &ExpectedType::proper_from(expected_type, ExpectationOrigin::DeclarationContract),
                );
                if !matches!(typed.status, AnalysisStatus::Ready) {
                    return Some(TypedExpression::unknown(UnknownReason::SuppressedByInvalidCause));
                }
                let Some(expression) = typed.expression_id else {
                    return Some(TypedExpression::unknown(UnknownReason::SuppressedByInvalidCause));
                };
                checked_arguments.push(CheckedArgument::Value {
                    parameter_index: parameter.index,
                    expression,
                });
            }
        }
    }

    let application = ctx.record_checked_static_application(*range, target, signature.clone(), checked_arguments.into_boxed_slice());

    let is_eligible_static_type_application = signature.result_domain.as_kind() == Some(crate::types::id::KindId::TYPE)
        && signature.parameters.iter().all(|parameter| {
            matches!(
                &parameter.domain,
                crate::static_domain::StaticValueDomain::Kind(kind)
                    if parameter.mode == crate::types::parameter::GenericParameterMode::Single
                        && *kind == crate::types::id::KindId::TYPE
            )
        });

    if is_eligible_static_type_application {
        let resolver = ctx.resolver.static_case_tracking();
        let mut site = if let Some(owner) = ctx.current_class.clone() {
            crate::types::annotation::TypeFormationSite::member(ctx.current_module.clone(), owner, ctx.current_side)
        } else if let Some(surface) = ctx.trait_surface {
            crate::types::annotation::TypeFormationSite::member(ctx.current_module.clone(), surface.declaration.clone(), ctx.current_side)
        } else {
            crate::types::annotation::TypeFormationSite::module(ctx.current_module.clone())
        };
        if let Some(self_type) = ctx.instance_self_override {
            site = site.with_self_type_override(self_type);
        }
        let (resolution, causal_invalidity) = ctx.resolve_type_form(&resolver, &site, annotation);
        match resolution {
            crate::types::annotation::TypeFormResolution::Ready(form) => {
                let denotation = SemanticDenotation::TypeForm(form);
                let mut typed = match type_form_descriptor_type(ctx, form) {
                    Some(value_type) => TypedExpression::established(value_type, EvidenceOrigin::DeclarationSemantics, *range).with_denotation(denotation),
                    None => TypedExpression::new(TypeKnowledge::Unknown(UnknownReason::SuppressedByInvalidCause)).with_denotation(denotation),
                };
                typed.causal_invalidity = causal_invalidity;
                return Some(typed);
            }
            crate::types::annotation::TypeFormResolution::Dynamic => {
                let mut typed = TypedExpression::new(TypeKnowledge::Dynamic(DynamicReason::ExplicitEscape));
                typed.causal_invalidity = causal_invalidity;
                return Some(typed);
            }
            crate::types::annotation::TypeFormResolution::Unresolved(reason) => {
                let mut typed = TypedExpression::new(TypeKnowledge::Unknown(match reason {
                    crate::types::annotation::TypeFormationUnresolved::Name(name) => UnknownReason::UnresolvedName(name),
                    crate::types::annotation::TypeFormationUnresolved::SelfOutsideOwner => UnknownReason::UnresolvedName("Self".into()),
                    crate::types::annotation::TypeFormationUnresolved::ComputedStaticKey(use_id) => {
                        UnknownReason::UnresolvedName(format!("computed Record key {}", use_id.ordinal).into())
                    }
                }));
                typed.causal_invalidity = causal_invalidity;
                return Some(typed);
            }
            _ => {
                let mut typed = TypedExpression::unknown(UnknownReason::SuppressedByInvalidCause);
                typed.causal_invalidity = causal_invalidity;
                return Some(typed);
            }
        }
    }

    if application.is_none()
        && (ctx.current_static_body_owner.is_some() || !matches!(&signature.result_domain, crate::static_domain::StaticValueDomain::ValueType(_)))
    {
        return None;
    }
    let mut typed = match signature.result_domain {
        crate::static_domain::StaticValueDomain::Kind(kind) => {
            let descriptor_ty = ctx.store.type_form(kind);
            TypedExpression::established(descriptor_ty, EvidenceOrigin::DeclarationSemantics, *range)
        }
        crate::static_domain::StaticValueDomain::ValueType(result_type) => TypedExpression::assumed(result_type, EvidenceOrigin::CallableSignature, *range),
    };
    typed.denotation = application.map(SemanticDenotation::StaticApplication);
    Some(typed)
}

fn analyze_checked_proof_predicate(ctx: &mut CheckingContext<'_>, annotation: &telos_ast::ast::TypeAnnotation) -> Option<TypedExpression> {
    use crate::checker::proof_predicate::{ProofPredicateGoal, ProofPredicateKind, ProofPredicateResolution, is_proof_predicate_declaration};
    use telos_ast::ast::TypeAnnotationExpr;

    let TypeAnnotationExpr::Application { origin, arguments, range } = &annotation.expr else {
        return None;
    };
    let TypeAnnotationExpr::Reference(reference) = &origin.expr else {
        return None;
    };
    let members: Vec<String> = reference.members.iter().map(|m| m.name.clone()).collect();
    // Probe the origin untracked: every type application reaches this check,
    // and only a proof predicate reads its declaration shell here. Recording
    // the shell for any other origin would attach a dependency that a
    // shell-less declaration, such as a static definition, can never satisfy.
    let declaration = ctx.resolver.inner().resolve_type_name(&ctx.current_module, &reference.root, &members)?;
    let kind = is_proof_predicate_declaration(&declaration)?;
    ctx.resolve_type_name_with_path(&reference.root, &members)?;

    if ctx
        .resolver
        .resolve_static_definition_name(&ctx.current_module, &reference.root, &members)
        .is_some()
    {
        return None;
    }

    if arguments.len() != 2 {
        ctx.emit_diagnostic(SemanticDiagnostic::error_in(
            ctx.current_module.clone(),
            DiagnosticCode::ApplicationTooManyArguments,
            format!("proof predicate `{}` expects 2 arguments but received {}", reference.root, arguments.len()),
            *range,
        ));
        return Some(TypedExpression::unknown(UnknownReason::SuppressedByInvalidCause));
    }

    let left_ann = static_application_argument_type_form(&arguments[0])?;
    let right_ann = static_application_argument_type_form(&arguments[1])?;

    let resolver = ctx.resolver.inner();
    let site = crate::types::annotation::TypeFormationSite::module(ctx.current_module.clone());
    let (left_res, _) = ctx.resolve_type_form(resolver, &site, &left_ann);
    let crate::types::annotation::TypeFormResolution::Ready(left_ty) = left_res else {
        return Some(TypedExpression::unknown(UnknownReason::SuppressedByInvalidCause));
    };

    let goal = match kind {
        ProofPredicateKind::Equivalent => {
            let (right_res, _) = ctx.resolve_type_form(resolver, &site, &right_ann);
            let crate::types::annotation::TypeFormResolution::Ready(right_ty) = right_res else {
                return Some(TypedExpression::unknown(UnknownReason::SuppressedByInvalidCause));
            };
            ProofPredicateGoal::Equivalent {
                left: left_ty,
                right: right_ty,
            }
        }
        ProofPredicateKind::Subtype => {
            let (right_res, _) = ctx.resolve_type_form(resolver, &site, &right_ann);
            let crate::types::annotation::TypeFormResolution::Ready(right_ty) = right_res else {
                return Some(TypedExpression::unknown(UnknownReason::SuppressedByInvalidCause));
            };
            ProofPredicateGoal::Subtype {
                lower: left_ty,
                upper: right_ty,
            }
        }
        ProofPredicateKind::Conforms => {
            let (trait_decl, type_args) = match &right_ann.expr {
                telos_ast::ast::TypeAnnotationExpr::Reference(sym_ref) => {
                    let members: Vec<String> = sym_ref.members.iter().map(|m| m.name.clone()).collect();
                    let decl = resolver.resolve_trait_name(&ctx.current_module, &sym_ref.root, &members).or_else(|| {
                        let structural_ids = crate::core_surface::identity::StructuralUniverseIds::new();
                        match sym_ref.root.as_str() {
                            "Product" if members.is_empty() => Some(structural_ids.product),
                            "OrderedProduct" if members.is_empty() => Some(structural_ids.ordered_product),
                            "UnorderedProduct" if members.is_empty() => Some(structural_ids.unordered_product),
                            "Sum" if members.is_empty() => Some(structural_ids.sum),
                            _ => None,
                        }
                    });
                    (decl, Vec::new())
                }
                telos_ast::ast::TypeAnnotationExpr::Application { origin, arguments, .. } => {
                    if let telos_ast::ast::TypeAnnotationExpr::Reference(sym_ref) = &origin.expr {
                        let members: Vec<String> = sym_ref.members.iter().map(|m| m.name.clone()).collect();
                        let decl = resolver.resolve_trait_name(&ctx.current_module, &sym_ref.root, &members).or_else(|| {
                            let structural_ids = crate::core_surface::identity::StructuralUniverseIds::new();
                            match sym_ref.root.as_str() {
                                "Product" if members.is_empty() => Some(structural_ids.product),
                                "OrderedProduct" if members.is_empty() => Some(structural_ids.ordered_product),
                                "UnorderedProduct" if members.is_empty() => Some(structural_ids.unordered_product),
                                "Sum" if members.is_empty() => Some(structural_ids.sum),
                                _ => None,
                            }
                        });
                        (decl, arguments.clone())
                    } else {
                        (None, Vec::new())
                    }
                }
                _ => (None, Vec::new()),
            };

            let Some(decl) = trait_decl else {
                return Some(TypedExpression::unknown(UnknownReason::SuppressedByInvalidCause));
            };

            let mut resolved_args = Vec::new();
            for arg in type_args {
                if let telos_ast::ast::GenericArgumentSyntax::Single(arg_ann) = arg {
                    let (arg_res, _) = ctx.resolve_type_form(resolver, &site, &arg_ann);
                    if let crate::types::annotation::TypeFormResolution::Ready(arg_ty) = arg_res {
                        resolved_args.push(arg_ty);
                    } else {
                        return Some(TypedExpression::unknown(UnknownReason::SuppressedByInvalidCause));
                    }
                } else {
                    return Some(TypedExpression::unknown(UnknownReason::SuppressedByInvalidCause));
                }
            }

            let trait_ref = crate::traits::TraitRef::new(decl, resolved_args);
            let key = crate::generic_evidence::GenericConformanceKey::new(crate::types::parameter::TypeTerm::from(left_ty), trait_ref);
            ProofPredicateGoal::Conforms { key }
        }
    };

    let expr_id = ctx.current_expression_id()?;
    let bool_decl = ctx.core_ids.bool_.clone();
    let bool_ty = ctx.core_type(&bool_decl).unwrap_or_else(|| ctx.store.unit());

    ctx.record_proof_predicate(ProofPredicateResolution {
        expression: expr_id,
        range: *range,
        goal,
        result_type: bool_ty,
    });

    Some(TypedExpression::established(bool_ty, EvidenceOrigin::DeclarationSemantics, *range))
}

fn static_application_argument_type_form(argument: &telos_ast::ast::GenericArgumentSyntax) -> Option<telos_ast::ast::TypeAnnotation> {
    match argument {
        telos_ast::ast::GenericArgumentSyntax::Single(annotation) => Some(annotation.clone()),
        telos_ast::ast::GenericArgumentSyntax::Value(expression) => match &**expression {
            Expr::TypeForm(annotation) => Some((**annotation).clone()),
            _ => None,
        },
        telos_ast::ast::GenericArgumentSyntax::Labeled { .. }
        | telos_ast::ast::GenericArgumentSyntax::Expansion(_)
        | telos_ast::ast::GenericArgumentSyntax::Remainder(_)
        | telos_ast::ast::GenericArgumentSyntax::InferenceHole { .. } => None,
    }
}

/// Returns ordinary runtime value type for a type-form value, without
/// confusing its denoted form with its descriptor.
pub(crate) fn type_form_descriptor_type(ctx: &mut CheckingContext<'_>, form: TypeId) -> Option<TypeId> {
    let mut current = form;
    let declaration = loop {
        match ctx.store.get(current) {
            TypeData::Nominal { declaration } => break Some(declaration.clone()),
            TypeData::Applied { origin, .. } => current = *origin,
            _ => break None,
        }
    };
    if let Some(declaration) = declaration {
        return ctx.declaration_info(&declaration).and_then(|info| info.class_object_type);
    }

    let class = crate::core_surface::universe_declaration(telos_native_meta::UniverseKey::Class);
    ctx.declaration_info(&class).map(|info| info.form)
}

/// Records the executable form of a type-member projection whose arguments
/// include value-domain static definition parameters. Formation uses the
/// parameter classifier as a symbolic placeholder; this operational node is
/// the authority that substitutes the exact parameter value during static
/// evaluation.
fn record_static_value_type_member_projection(
    ctx: &mut CheckingContext<'_>,
    resolver: &dyn TypeResolver,
    site: &crate::types::annotation::TypeFormationSite,
    annotation: &telos_ast::ast::TypeAnnotation,
) {
    if ctx.phase != crate::checker::context::EvaluationPhase::Static {
        return;
    }
    let telos_ast::ast::TypeAnnotationExpr::TypeMemberProjection {
        subject, selector, arguments, ..
    } = &annotation.expr
    else {
        return;
    };
    let mut operational_arguments = Vec::with_capacity(arguments.len());
    let mut has_static_value_parameter = false;
    for argument in arguments {
        let name = match argument {
            telos_ast::ast::TypeMemberArgumentSyntax::Name { name, .. } => name.as_str(),
            telos_ast::ast::TypeMemberArgumentSyntax::TypeForm(annotation) => match &annotation.expr {
                telos_ast::ast::TypeAnnotationExpr::Reference(reference) if reference.members.is_empty() => reference.root.as_str(),
                _ => return,
            },
            _ => return,
        };
        let Some(crate::types::annotation::TypeLevelBinding::StaticValue { index, .. }) = ctx.resolve_type_level_binding(resolver, site, name) else {
            return;
        };
        has_static_value_parameter = true;
        operational_arguments.push(crate::static_definition::OperationalNode::ReadParameter(index));
    }
    if !has_static_value_parameter {
        return;
    }
    let (subject_resolution, _) = ctx.resolve_type_form(resolver, site, subject);
    let crate::types::annotation::TypeFormResolution::Ready(subject_ty) = subject_resolution else {
        return;
    };
    let Some(expression) = ctx.current_expression_id() else {
        return;
    };
    ctx.checked_static_type_member_projections.insert(
        expression,
        crate::static_definition::OperationalNode::TypeMemberProjection {
            subject: Box::new(crate::static_definition::OperationalNode::TypeForm(subject_ty)),
            selector: crate::types::type_member::TypeMemberSelector::from_syntax(selector),
            arguments: operational_arguments,
        },
    );
}

fn synthesize_associated_lookup(ctx: &mut CheckingContext<'_>, lookup: &AssociatedLookupExpr, expected: &ExpectedType) -> TypedExpression {
    let receiver = analyze_expression(ctx, &lookup.receiver, &ExpectedType::None);
    synthesize_associated_lookup_with_receiver(ctx, lookup, expected, receiver)
}

/// `P::Sel` on a type parameter whose generic evidence proves `P |= CallSite<S>`
/// (including `Call<S>`, `ArmOf<S>`, or `Intercepted<S>`). The selector is a
/// runtime value carried by the ground key bound to `P`; it is never recovered
/// from source spelling.
fn synthesize_call_key_selector(ctx: &mut CheckingContext<'_>, lookup: &AssociatedLookupExpr, receiver: &TypedExpression) -> Option<TypedExpression> {
    let Some(SemanticDenotation::TypeForm(subject)) = receiver.denotation.as_ref() else {
        return None;
    };
    let subject = *subject;
    let TypeData::Parameter(parameter) = ctx.store.get(subject) else {
        return None;
    };
    let parameter = *parameter;
    let AssociatedMemberSyntax::Named(member) = &lookup.member else {
        return None;
    };
    if member.base != "Sel" || !matches!(member.mode, AssociatedNamedMode::Getter) {
        return None;
    }
    let dispatch = crate::core_surface::identity::DispatchUniverseIds::new();
    let subject_term = crate::types::parameter::TypeTerm::Canonical(subject);
    let evidence = ctx.effective_generic_evidence();
    let call_bound = evidence.conformances().keys().find(|key| {
        (key.trait_ref.declaration == dispatch.call_site
            || key.trait_ref.declaration == dispatch.call
            || key.trait_ref.declaration == dispatch.arm_of
            || key.trait_ref.declaration == dispatch.intercepted)
            && (key.subject == subject_term || evidence.are_equivalent(&key.subject, &subject_term) == crate::generic_evidence::GenericEquivalenceProof::Proven)
    })?;
    let lookup_owner = call_bound.trait_ref.declaration.clone();
    drop(evidence);
    let value_type = ctx
        .store
        .nominal(crate::core_surface::identity::universe_declaration(telos_native_meta::UniverseKey::Selector));
    if let Some(expression) = ctx.current_expression_id() {
        ctx.record_associated_resolution(
            expression,
            AssociatedResolution {
                owner_form: subject,
                lookup_owner,
                family: None,
                kind: AssociatedResolutionKind::CallKeySelector { parameter, value_type },
            },
        );
    }
    Some(TypedExpression::established(value_type, EvidenceOrigin::DeclarationSemantics, lookup.range))
}

fn synthesize_associated_lookup_with_receiver(
    ctx: &mut CheckingContext<'_>,
    lookup: &AssociatedLookupExpr,
    expected: &ExpectedType,
    receiver: TypedExpression,
) -> TypedExpression {
    if let Some(SemanticDenotation::StaticDomain(domain)) = receiver.denotation.as_ref() {
        let Some(result) = resolve_static_domain_case(ctx, *domain, &lookup.member, TypeId::DUMMY, None, lookup.range) else {
            return TypedExpression::unknown(UnknownReason::UncheckedExpression);
        };
        return result;
    }
    if let Some(result) = synthesize_call_key_selector(ctx, lookup, &receiver) {
        return result;
    }
    let Ok(owner) = resolve_associated_owner(ctx, &receiver, lookup.range) else {
        return TypedExpression::unknown(UnknownReason::UncheckedExpression);
    };
    if ctx.declaration_is_type_only(&owner.lookup_owner) {
        let crate::types::kind::KindData::StaticDomain(domain) = *ctx.store.get_kind(owner.residual_kind) else {
            ctx.emit_diagnostic(SemanticDiagnostic::error_in(
                ctx.current_module.clone(),
                DiagnosticCode::TypeOnlyRuntimeValue,
                "type-data declaration must be fully applied before selecting a static case",
                lookup.range,
            ));
            return TypedExpression::unknown(UnknownReason::UncheckedExpression);
        };
        let result = resolve_static_domain_case(ctx, domain, &lookup.member, owner.owner_form, None, lookup.range);
        if result.is_some() {
            // Resolution and value legality are separate: publish the canonical
            // case identity before rejecting its use as a runtime expression.
            ctx.emit_diagnostic(SemanticDiagnostic::error_in(
                ctx.current_module.clone(),
                DiagnosticCode::TypeOnlyRuntimeValue,
                "type-data cases are static terms and cannot be used as runtime values",
                lookup.range,
            ));
        }
        return result.unwrap_or_else(|| TypedExpression::unknown(UnknownReason::UncheckedExpression));
    }

    match &lookup.member {
        AssociatedMemberSyntax::Named(member) => {
            let base = SelectorBase::Named(member.base.clone());
            let has_associated_base = ctx
                .associated_surface(&owner.lookup_owner)
                .is_some_and(|surface| surface.families.contains_key(&base));
            if !has_associated_base {
                // Keep existing recovery for non-data owners, but report an
                // unknown case on a known runtime data declaration. The
                // normal family resolver owns this diagnostic.
                if ctx.enum_info(&owner.lookup_owner).is_some() || ctx.data_info(&owner.lookup_owner).is_some() {
                    let _ = resolve_effective_associated_family(ctx, &owner, &base, lookup.range);
                }
                return TypedExpression::unknown(UnknownReason::UncheckedExpression);
            }
            let Ok(family) = resolve_effective_associated_family(ctx, &owner, &base, lookup.range) else {
                return TypedExpression::unknown(UnknownReason::UncheckedExpression);
            };

            if family.kind == crate::associated::AssociatedFamilyKind::StaticDomain {
                let Some(AssociatedMemberId::StaticDomain(id)) = family.members.first() else {
                    return TypedExpression::unknown(UnknownReason::UncheckedExpression);
                };
                let arguments = owner.supplied_arguments.to_vec().into_boxed_slice();
                let domain = ctx.store.associated_static_domain(id.clone(), arguments);
                if let Some(expression) = ctx.current_expression_id() {
                    ctx.record_associated_resolution(
                        expression,
                        AssociatedResolution {
                            owner_form: owner.owner_form,
                            lookup_owner: owner.lookup_owner.clone(),
                            family: Some(family.id.clone()),
                            kind: AssociatedResolutionKind::StaticDomain {
                                member: AssociatedMemberId::StaticDomain(id.clone()),
                                domain,
                            },
                        },
                    );
                }
                return TypedExpression::unknown(UnknownReason::UncheckedExpression).with_denotation(SemanticDenotation::StaticDomain(domain));
            }

            match &member.mode {
                AssociatedNamedMode::Getter => {
                    let Ok(selector) = Selector::getter(&member.base) else {
                        return TypedExpression::unknown(UnknownReason::UncheckedExpression);
                    };
                    let Some(member_id) = family
                        .members
                        .iter()
                        .find(|m| match m {
                            AssociatedMemberId::Variant(v) => v.selector == selector,
                            _ => false,
                        })
                        .cloned()
                    else {
                        ctx.emit_diagnostic(crate::diagnostic::SemanticDiagnostic::error_in(
                            ctx.current_module.clone(),
                            DiagnosticCode::AssociatedMemberMissing,
                            format!("getter `{}` not found in associated family `{}`", selector, member.base),
                            lookup.range,
                        ));
                        return TypedExpression::unknown(UnknownReason::UncheckedExpression);
                    };

                    let Ok(specialized) = specialize_associated_member(ctx, &owner, &member_id, lookup.range) else {
                        return TypedExpression::unknown(UnknownReason::UncheckedExpression);
                    };

                    let Ok(value_type) = check_reification_underconstrained(ctx, specialized.value_type, expected, lookup.range) else {
                        return TypedExpression::unknown(UnknownReason::UncheckedExpression);
                    };

                    if let Some(expression) = ctx.current_expression_id() {
                        let kind = match specialized.target.clone() {
                            Some(target) => AssociatedResolutionKind::ExactCallable {
                                member: member_id.clone(),
                                target,
                                callable_type: value_type,
                            },
                            None => AssociatedResolutionKind::ExactValue {
                                member: member_id.clone(),
                                value_type,
                            },
                        };
                        ctx.record_associated_resolution(
                            expression,
                            AssociatedResolution {
                                owner_form: owner.owner_form,
                                lookup_owner: owner.lookup_owner.clone(),
                                family: Some(family.id.clone()),
                                kind,
                            },
                        );
                    }

                    let is_fresh_exact_case =
                        matches!(member_id, AssociatedMemberId::Variant(_)) && matches!(ctx.store.get(value_type), TypeData::ExactCase { .. });
                    TypedExpression::established(value_type, EvidenceOrigin::DeclarationSemantics, lookup.range)
                        .with_fresh_exact_case(is_fresh_exact_case)
                        .with_denotation(SemanticDenotation::AssociatedValue(Box::new(AssociatedValueDenotation::exact(
                            owner.owner_form,
                            owner.lookup_owner,
                            member_id,
                            specialized.target,
                        ))))
                }
            }
        }
        _ => TypedExpression::unknown(UnknownReason::UncheckedExpression),
    }
}

fn resolve_static_domain_case(
    ctx: &mut CheckingContext<'_>,
    domain: crate::types::id::StaticDomainId,
    member: &AssociatedMemberSyntax,
    owner_form: TypeId,
    family: Option<crate::identity::AssociatedFamilyId>,
    range: SourceRange,
) -> Option<TypedExpression> {
    let AssociatedMemberSyntax::Named(member) = member else {
        ctx.emit_diagnostic(SemanticDiagnostic::error_in(
            ctx.current_module.clone(),
            DiagnosticCode::AssociatedMemberMissing,
            "static domains support named case lookup only",
            range,
        ));
        return None;
    };
    let domain_data = ctx.store.static_domain(domain).cloned()?;
    let (identity, lookup_owner) = match &domain_data {
        crate::types::store::StaticDomainData::Nominal { declaration } => {
            (crate::identity::StaticDomainDeclarationId::Nominal(declaration.clone()), declaration.clone())
        }
        crate::types::store::StaticDomainData::Associated { declaration, .. } => (
            crate::identity::StaticDomainDeclarationId::Associated(declaration.clone()),
            declaration.owner.clone(),
        ),
        crate::types::store::StaticDomainData::ConstInt => return None,
    };
    let catalog = ctx.resolver.resolve_static_case_catalog(&identity)?;
    let selector = telos_common::selector::Selector::getter(&member.base).ok()?;
    let selection = crate::static_case::select_static_case(&catalog, &selector);
    let Some(case) = selection.ok() else {
        let message = match selection.err() {
            Some(crate::static_case::StaticCaseSelectionError::WrongShape) => {
                format!("static case `{}` requires constructor arguments or a different lookup form", member.base)
            }
            Some(crate::static_case::StaticCaseSelectionError::Ambiguous) => {
                format!("static case `{}` is declared more than once", member.base)
            }
            _ => format!("static case `{}` was not declared in this domain", member.base),
        };
        ctx.emit_diagnostic(SemanticDiagnostic::error_in(
            ctx.current_module.clone(),
            DiagnosticCode::AssociatedMemberMissing,
            message,
            range,
        ));
        return None;
    };
    if !matches!(member.mode, AssociatedNamedMode::Getter) || case.shape != crate::static_case::StaticCaseShape::Singleton {
        ctx.emit_diagnostic(SemanticDiagnostic::error_in(
            ctx.current_module.clone(),
            DiagnosticCode::AssociatedMemberMissing,
            format!("static case `{}` requires constructor arguments or a different lookup form", member.base),
            range,
        ));
        return None;
    }
    let term = crate::static_case::materialize_static_singleton(ctx.store, domain, case)?;
    let case = case.id.clone();
    if let Some(expression) = ctx.current_expression_id() {
        ctx.record_associated_resolution(
            expression,
            AssociatedResolution {
                owner_form,
                lookup_owner,
                family,
                kind: AssociatedResolutionKind::StaticTerm { domain, case, term },
            },
        );
    }
    Some(TypedExpression::established(term, EvidenceOrigin::DeclarationSemantics, range).with_denotation(SemanticDenotation::StaticTerm(term)))
}

fn behavioral_family_spec(_name: &str, selector: &telos_ast::ast::SelectorSpecSyntax) -> Option<BehavioralFamilySpec> {
    match selector {
        telos_ast::ast::SelectorSpecSyntax::Exact(exact) => exact.normalize().ok().map(BehavioralFamilySpec::Exact),
        telos_ast::ast::SelectorSpecSyntax::Pattern(pattern) => pattern.normalize().ok().map(BehavioralFamilySpec::Pattern),
    }
}

/// Applies the ratified contextual one-selector conversion without changing the
/// runtime representation category. This deliberately starts with the
/// strongest unambiguous case: one exact acquired operation with one callable
/// route. Broader single-selector route-set conversion is added only when the
/// expected callable can be proven to cover the complete route set.
/// Erase an exact, ordinary canonical Tuple lookup to its broad callable
/// contract. This is contextual acquisition, not a Family <: Callable rule:
/// no call-site literal/dependent result authority survives the conversion.
fn contextual_tuple_bound_callable_type(
    ctx: &mut CheckingContext<'_>,
    spec: &BehavioralFamilySpec,
    members: &[super::associated::BoundBehavioralMember],
    expected: &ExpectedType,
) -> Option<TypeId> {
    let expected_type = expected.ty()?;
    if !matches!(ctx.store.get(expected_type), TypeData::Callable(_)) {
        return None;
    }
    let BehavioralFamilySpec::Exact(selector) = spec else {
        return None;
    };
    let [member] = members else {
        return None;
    };
    let InvocationTargetId::Behavioral(selected) = &member.target else {
        return None;
    };
    if &selected.selector != selector
        || member.conditional.is_some()
        || member.conditional_capability.is_some()
        || member.trait_dispatch.is_some()
        || !matches!(ctx.store.get(member.callable_type), TypeData::Callable(_))
    {
        return None;
    }
    use crate::core_surface::tuple_calls::{self, CanonicalTupleCallOperation};
    let signature = ctx.resolve_callable_signature(selected)?.clone();
    let contract = tuple_calls::tuple_callable_contract(ctx.store, selected, &signature)?;
    if !matches!(
        contract.operation(),
        CanonicalTupleCallOperation::SafeIntegerLookup | CanonicalTupleCallOperation::SafeSymbolLookup
    ) {
        return None;
    }
    // Resolve the receiver-specialized Element projection before checking
    // ordinary callable variance. An unresolved projection is not evidence.
    let crate::types::ProjectionNormalizationResult::Normalized(callable) = super::iteration::normalize_projection(ctx, member.callable_type) else {
        return None;
    };
    ctx.check_subtype_with_control(callable, expected_type).is_proven().then_some(callable)
}

fn contextual_unbound_family_callable_type(
    ctx: &mut CheckingContext<'_>,
    receiver_type: TypeId,
    spec: &BehavioralFamilySpec,
    members: &[crate::checker::associated::BoundBehavioralMember],
    expected: &ExpectedType,
) -> Option<TypeId> {
    let BehavioralFamilySpec::Exact(_) = spec else {
        return None;
    };
    let [member] = members else {
        return None;
    };
    let expected_type = expected.ty()?;
    if !matches!(ctx.store.get(expected_type), TypeData::Callable(_)) {
        return None;
    }
    let TypeData::Callable(member_callable) = ctx.store.get(member.callable_type).clone() else {
        return None;
    };
    let mut parameters = Vec::with_capacity(member_callable.parameters.len() + 1);
    parameters.push(CallableParameterType {
        label: None,
        ty: receiver_type,
        rest: telos_ast::ast::RestMode::None,
        rest_value: None,
    });
    parameters.extend(member_callable.parameters.iter().cloned());
    let callable = ctx.store.callable(CallableType {
        parameters: parameters.into_boxed_slice(),
        return_type: member_callable.return_type,
    });
    ctx.check_subtype_with_control(callable, expected_type).is_proven().then_some(callable)
}

/// Synthesizes a prefix-`&` reference. The AST target fixes the semantic
/// namespace: bound targets use ordinary behavioral dispatch, while
/// associated targets require a declaration-backed type form.
fn synthesize_callable_reference(ctx: &mut CheckingContext<'_>, reference: &CallableReferenceExpr, expected: &ExpectedType) -> TypedExpression {
    match &reference.target {
        CallableReferenceTarget::Bound { receiver, member, .. } => {
            let receiver = analyze_expression(ctx, receiver, &ExpectedType::None);
            let Some(receiver_type) = receiver.knowledge.ty() else {
                return TypedExpression::unknown(UnknownReason::DynamicMessageSend);
            };
            let (name, selector) = match member {
                telos_ast::ast::CallableReferenceMemberSyntax::Named { name, selector, .. } => (name.as_str(), selector),
                telos_ast::ast::CallableReferenceMemberSyntax::Operator(selector) | telos_ast::ast::CallableReferenceMemberSyntax::Subscript(selector) => {
                    (selector.base(), selector)
                }
            };
            let Some(spec) = behavioral_family_spec(name, selector) else {
                return TypedExpression::unknown(UnknownReason::UncheckedExpression);
            };
            let receiver_form = receiver_type_form(&receiver);
            let Ok(acquisition) = resolve_bound_behavioral_family(
                ctx,
                receiver_type,
                receiver_form,
                receiver.dispatch_lookup.clone(),
                spec.clone(),
                reference.range,
            ) else {
                return TypedExpression::unknown(UnknownReason::UncheckedExpression);
            };
            let family_type = super::associated::nominal_bound_family_type(ctx, &acquisition).unwrap_or(acquisition.legacy_family_type);
            let contextual_callable = contextual_tuple_bound_callable_type(ctx, &spec, &acquisition.members, expected);
            let captured = acquisition
                .members
                .iter()
                .map(|member| CapturedBehavioralMember {
                    operation: member.operation.clone(),
                    target: member.target.clone(),
                    conditional: member.conditional.clone(),
                })
                .collect::<Vec<_>>();
            if let Some(expression) = ctx.current_expression_id() {
                ctx.record_callable_reference_resolution(
                    expression,
                    CallableReferenceResolution {
                        kind: CallableReferenceResolutionKind::BoundFamily {
                            family_type,
                            spec: spec.clone(),
                            members: acquisition.members,
                        },
                    },
                );
            }
            let value_type = if let Some(callable) = contextual_callable {
                callable
            } else if expected.ty().is_some() {
                let Ok(value_type) = check_reification_underconstrained(ctx, family_type, expected, reference.range) else {
                    return TypedExpression::unknown(UnknownReason::UncheckedExpression);
                };
                value_type
            } else {
                family_type
            };
            TypedExpression::established(value_type, EvidenceOrigin::DeclarationSemantics, reference.range).with_denotation(
                SemanticDenotation::BehavioralFamily(Box::new(BehavioralFamilyDenotation {
                    receiver_type,
                    receiver_application: receiver_form,
                    spec,
                    members: captured.into(),
                })),
            )
        }
        CallableReferenceTarget::Unbound { receiver, member, .. } => {
            let receiver = analyze_expression(ctx, receiver, &ExpectedType::None);
            let Some(receiver_type) = receiver_type_form(&receiver) else {
                ctx.emit_diagnostic(SemanticDiagnostic::error_in(
                    ctx.current_module.clone(),
                    DiagnosticCode::AssociatedOwnerUnresolved,
                    "unbound `#` family acquisition requires a type or surface receiver",
                    reference.range,
                ));
                return TypedExpression::unknown(UnknownReason::UncheckedExpression);
            };
            let (name, selector) = match member {
                telos_ast::ast::CallableReferenceMemberSyntax::Named { name, selector, .. } => (name.as_str(), selector),
                telos_ast::ast::CallableReferenceMemberSyntax::Operator(selector) | telos_ast::ast::CallableReferenceMemberSyntax::Subscript(selector) => {
                    (selector.base(), selector)
                }
            };
            let Some(spec) = behavioral_family_spec(name, selector) else {
                return TypedExpression::unknown(UnknownReason::UncheckedExpression);
            };
            let Ok(acquisition) =
                resolve_bound_behavioral_family(ctx, receiver_type, None, crate::dispatch::DispatchLookup::Normal, spec.clone(), reference.range)
            else {
                return TypedExpression::unknown(UnknownReason::UncheckedExpression);
            };
            let protocol_type = acquisition.fragment;
            let unbound_decl = crate::core_surface::identity::universe_declaration(telos_native_meta::UniverseKey::UnboundFamily);
            let Some(unbound_form) = ctx.nominal_type_of(&unbound_decl) else {
                return TypedExpression::unknown(UnknownReason::SuppressedByInvalidCause);
            };
            let Ok(value_type) = ctx.store.apply_type_form(unbound_form, &[receiver_type, protocol_type]) else {
                return TypedExpression::unknown(UnknownReason::UncheckedExpression);
            };
            let contextual_callable = contextual_unbound_family_callable_type(ctx, receiver_type, &spec, &acquisition.members, expected);
            if let Some(expression) = ctx.current_expression_id() {
                ctx.record_callable_reference_resolution(
                    expression,
                    CallableReferenceResolution {
                        kind: CallableReferenceResolutionKind::UnboundFamily {
                            receiver_type,
                            protocol_type,
                            callable_type: contextual_callable,
                            spec: spec.clone(),
                            members: acquisition.members,
                        },
                    },
                );
            }
            TypedExpression::established(contextual_callable.unwrap_or(value_type), EvidenceOrigin::DeclarationSemantics, reference.range)
        }
        CallableReferenceTarget::Associated { receiver, member, .. } => {
            synthesize_associated_callable_reference(ctx, receiver, member, reference.range, expected)
        }
        CallableReferenceTarget::PrimaryDataConstructor {
            receiver,
            slots,
            selector_range,
        } => synthesize_primary_data_constructor_reference(ctx, receiver, slots, *selector_range, reference.range, expected),
    }
}

fn synthesize_associated_callable_reference(
    ctx: &mut CheckingContext<'_>,
    receiver_expr: &Expr,
    member: &telos_ast::ast::CallableReferenceMemberSyntax,
    range: SourceRange,
    expected: &ExpectedType,
) -> TypedExpression {
    let receiver = analyze_expression(ctx, receiver_expr, &ExpectedType::None);
    let Ok(owner) = resolve_associated_owner(ctx, &receiver, range) else {
        return TypedExpression::unknown(UnknownReason::UncheckedExpression);
    };
    if ctx.declaration_is_type_only(&owner.lookup_owner) {
        ctx.emit_diagnostic(SemanticDiagnostic::error_in(
            ctx.current_module.clone(),
            DiagnosticCode::TypeOnlyRuntimeValue,
            "type-data cases are static terms and cannot be used as runtime values",
            range,
        ));
        return TypedExpression::unknown(UnknownReason::UncheckedExpression);
    }
    let (base, normalized, display_name) = match member {
        telos_ast::ast::CallableReferenceMemberSyntax::Named { name, selector, .. } => {
            (SelectorBase::Named(name.clone()), selector.normalize().ok(), name.as_str())
        }
        telos_ast::ast::CallableReferenceMemberSyntax::Operator(selector) => {
            (SelectorBase::Named(selector.base().to_string()), selector.normalize().ok(), selector.base())
        }
        telos_ast::ast::CallableReferenceMemberSyntax::Subscript(selector) => (SelectorBase::Subscript, selector.normalize().ok(), "[]"),
    };
    synthesize_resolved_associated_callable_reference(ctx, owner, base, normalized, display_name, range, expected)
}

fn synthesize_primary_data_constructor_reference(
    ctx: &mut CheckingContext<'_>,
    receiver_expr: &Expr,
    slots: &[telos_ast::ast::SelectorSlotSyntax],
    selector_range: SourceRange,
    range: SourceRange,
    expected: &ExpectedType,
) -> TypedExpression {
    let receiver = analyze_expression(ctx, receiver_expr, &ExpectedType::None);
    let Ok(owner) = resolve_associated_owner(ctx, &receiver, range) else {
        return TypedExpression::unknown(UnknownReason::UncheckedExpression);
    };
    if ctx.declaration_is_type_only(&owner.lookup_owner) {
        ctx.emit_diagnostic(SemanticDiagnostic::error_in(
            ctx.current_module.clone(),
            DiagnosticCode::TypeOnlyRuntimeValue,
            "type-data cases are static terms and cannot be used as runtime values",
            range,
        ));
        return TypedExpression::unknown(UnknownReason::UncheckedExpression);
    }
    let Some(data_info) = ctx.data_info(&owner.lookup_owner).cloned() else {
        return TypedExpression::unknown(UnknownReason::UncheckedExpression);
    };
    let Ok(selector) = data_info.constructor_selector() else {
        return TypedExpression::unknown(UnknownReason::UncheckedExpression);
    };
    if slots.iter().map(|slot| &slot.slot).ne(selector.slots.iter()) {
        ctx.emit_diagnostic(SemanticDiagnostic::error_in(
            ctx.current_module.clone(),
            DiagnosticCode::AssociatedCallShapeMissing,
            "primary data-constructor reference slots must match the declaration-order constructor selector",
            selector_range,
        ));
        return TypedExpression::unknown(UnknownReason::UncheckedExpression);
    }

    synthesize_resolved_associated_callable_reference(
        ctx,
        owner,
        SelectorBase::Named("Construct".to_string()),
        Some(telos_ast::ast::NormalizedSelectorSpec::Exact(selector)),
        "Construct",
        range,
        expected,
    )
}

fn synthesize_resolved_associated_callable_reference(
    ctx: &mut CheckingContext<'_>,
    owner: AssociatedOwnerResolution,
    base: SelectorBase,
    normalized: Option<telos_ast::ast::NormalizedSelectorSpec>,
    display_name: &str,
    range: SourceRange,
    expected: &ExpectedType,
) -> TypedExpression {
    let surface_family = ctx
        .associated_surface(&owner.lookup_owner)
        .and_then(|surface| surface.families.get(&base))
        .map(|family| (family.id.clone(), family.members.to_vec()));
    let (family_id, raw_members) = if let Some((id, members)) = surface_family {
        (Some(id), members)
    } else {
        let Ok(family) = resolve_effective_associated_family(ctx, &owner, &base, range) else {
            return TypedExpression::unknown(UnknownReason::UncheckedExpression);
        };
        (Some(family.id), family.members)
    };

    let member_ids = raw_members
        .iter()
        .filter(|member| match member {
            AssociatedMemberId::Variant(variant) => match &normalized {
                None => true,
                Some(telos_ast::ast::NormalizedSelectorSpec::Exact(selector)) => variant.selector == *selector,
                Some(telos_ast::ast::NormalizedSelectorSpec::Pattern(pattern)) => pattern.matches(&variant.selector),
            },
            AssociatedMemberId::DataConstructor(dc) => ctx.data_info(&dc.owner).is_some_and(|info| {
                let Ok(dc_selector) = info.constructor_selector() else {
                    return false;
                };
                match &normalized {
                    None => true,
                    Some(telos_ast::ast::NormalizedSelectorSpec::Exact(selector)) => dc_selector == *selector,
                    Some(telos_ast::ast::NormalizedSelectorSpec::Pattern(pattern)) => pattern.matches(&dc_selector),
                }
            }),
            AssociatedMemberId::DataComponent(_) => false,
            AssociatedMemberId::StaticDomain(_) | AssociatedMemberId::TypeMember(_) => false,
        })
        .cloned()
        .collect::<Vec<_>>();
    let denotation_family = family_id
        .clone()
        .unwrap_or_else(|| crate::identity::AssociatedFamilyId::new(owner.lookup_owner.clone(), base.clone()));
    if member_ids.is_empty() {
        ctx.emit_diagnostic(SemanticDiagnostic::error_in(
            ctx.current_module.clone(),
            DiagnosticCode::AssociatedMemberMissing,
            format!("no associated member matches reference `{display_name}`"),
            range,
        ));
        return TypedExpression::unknown(UnknownReason::UncheckedExpression);
    }

    if let Some(telos_ast::ast::NormalizedSelectorSpec::Exact(_selector)) = normalized {
        let member_id = member_ids[0].clone();
        let Ok(specialized) = specialize_associated_member(ctx, &owner, &member_id, range) else {
            return TypedExpression::unknown(UnknownReason::UncheckedExpression);
        };
        let Some(target) = specialized.target.clone() else {
            // A singleton variant is a value in ordinary associated lookup,
            // but its callable reference is the Getter-shaped capability that
            // produces that value. Keep this distinction in the semantic
            // product so lowering can reuse the existing singleton family
            // target without eagerly loading the variant here.
            let raw_value_type = if matches!(member_id, AssociatedMemberId::Variant(_))
                && !super::typed_expr::expected_callable_or_family_preserves_exact_case(ctx.store, expected)
            {
                super::typed_expr::widen_exact_case_callable_or_family(ctx.store, specialized.value_type)
            } else {
                specialized.value_type
            };
            let Ok(family_type) = ctx.store.family_type(vec![crate::types::family::FamilyMemberType::value(
                specialized.operation.clone(),
                raw_value_type,
            )]) else {
                return TypedExpression::unknown(UnknownReason::UncheckedExpression);
            };
            let Ok(value_type) = check_reification_underconstrained(ctx, family_type, expected, range) else {
                return TypedExpression::unknown(UnknownReason::UncheckedExpression);
            };
            if let Some(expression) = ctx.current_expression_id() {
                ctx.record_callable_reference_resolution(
                    expression,
                    CallableReferenceResolution {
                        kind: CallableReferenceResolutionKind::Associated(Box::new(AssociatedResolution {
                            owner_form: owner.owner_form,
                            lookup_owner: owner.lookup_owner.clone(),
                            family: family_id.clone(),
                            kind: AssociatedResolutionKind::Family {
                                family_type: value_type,
                                members: Box::new([specialized.clone()]),
                            },
                        })),
                    },
                );
            }
            let captured = [crate::types::denotation::CapturedAssociatedMember {
                operation: specialized.operation.clone(),
                member: member_id.clone(),
                target: None,
            }];
            return TypedExpression::established(value_type, EvidenceOrigin::DeclarationSemantics, range).with_denotation(SemanticDenotation::AssociatedValue(
                Box::new(AssociatedValueDenotation::family(
                    owner.owner_form,
                    owner.lookup_owner,
                    denotation_family,
                    captured.to_vec(),
                )),
            ));
        };
        let raw_callable_type = if matches!(member_id, AssociatedMemberId::Variant(_))
            && !super::typed_expr::expected_callable_or_family_preserves_exact_case(ctx.store, expected)
        {
            super::typed_expr::widen_exact_case_callable_or_family(ctx.store, specialized.value_type)
        } else {
            specialized.value_type
        };
        let Ok(value_type) = check_reification_underconstrained(ctx, raw_callable_type, expected, range) else {
            return TypedExpression::unknown(UnknownReason::UncheckedExpression);
        };
        if let Some(expression) = ctx.current_expression_id() {
            ctx.record_callable_reference_resolution(
                expression,
                CallableReferenceResolution {
                    kind: CallableReferenceResolutionKind::Associated(Box::new(AssociatedResolution {
                        owner_form: owner.owner_form,
                        lookup_owner: owner.lookup_owner.clone(),
                        family: family_id.clone(),
                        kind: AssociatedResolutionKind::ExactCallable {
                            member: member_id.clone(),
                            target: target.clone(),
                            callable_type: value_type,
                        },
                    })),
                },
            );
        }
        return TypedExpression::established(value_type, EvidenceOrigin::DeclarationSemantics, range).with_denotation(SemanticDenotation::AssociatedValue(
            Box::new(AssociatedValueDenotation::exact(owner.owner_form, owner.lookup_owner, member_id, Some(target))),
        ));
    }

    let mut specialized_members = Vec::new();
    let mut family_member_types = Vec::new();
    let mut captured_members = Vec::new();
    for member_id in &member_ids {
        let Ok(spec) = specialize_associated_member(ctx, &owner, member_id, range) else {
            ctx.record_call_status(AnalysisStatus::Blocked(crate::types::outcome::BlockReason::InvalidAnnotation(
                DiagnosticCode::AssociatedMemberMissing,
            )));
            return TypedExpression::unknown(UnknownReason::InferenceBlocked).with_status(AnalysisStatus::Blocked(
                crate::types::outcome::BlockReason::InvalidAnnotation(DiagnosticCode::AssociatedMemberMissing),
            ));
        };
        let member_val_ty = if matches!(member_id, AssociatedMemberId::Variant(_))
            && !super::typed_expr::expected_callable_or_family_preserves_exact_case(ctx.store, expected)
        {
            super::typed_expr::widen_exact_case_callable_or_family(ctx.store, spec.value_type)
        } else {
            spec.value_type
        };
        let member_type = match spec.target {
            Some(_) => crate::types::family::FamilyMemberType::callable(spec.operation.clone(), member_val_ty),
            None => crate::types::family::FamilyMemberType::value(spec.operation.clone(), member_val_ty),
        };
        family_member_types.push(member_type);
        captured_members.push(crate::types::denotation::CapturedAssociatedMember {
            operation: spec.operation.clone(),
            member: member_id.clone(),
            target: spec.target.clone(),
        });
        specialized_members.push(spec);
    }
    let Ok(family_type) = ctx.store.family_type(family_member_types) else {
        return TypedExpression::unknown(UnknownReason::UncheckedExpression);
    };
    let value_type = if contains_only_variant_constructor_parameters(ctx.store, family_type) {
        family_type
    } else {
        let Ok(value_type) = check_reification_underconstrained(ctx, family_type, expected, range) else {
            return TypedExpression::unknown(UnknownReason::UncheckedExpression);
        };
        value_type
    };
    if let Some(expression) = ctx.current_expression_id() {
        ctx.record_callable_reference_resolution(
            expression,
            CallableReferenceResolution {
                kind: CallableReferenceResolutionKind::Associated(Box::new(AssociatedResolution {
                    owner_form: owner.owner_form,
                    lookup_owner: owner.lookup_owner.clone(),
                    family: family_id,
                    kind: AssociatedResolutionKind::Family {
                        family_type: value_type,
                        members: specialized_members.into_boxed_slice(),
                    },
                })),
            },
        );
    }
    TypedExpression::established(value_type, EvidenceOrigin::DeclarationSemantics, range).with_denotation(SemanticDenotation::AssociatedValue(Box::new(
        AssociatedValueDenotation::family(owner.owner_form, owner.lookup_owner, denotation_family, captured_members),
    )))
}

fn receiver_type_form(receiver: &TypedExpression) -> Option<TypeId> {
    match receiver.denotation.as_ref() {
        Some(SemanticDenotation::TypeForm(form)) => Some(*form),
        _ => None,
    }
}

fn receiver_trait_dispatch_side(receiver: &TypedExpression) -> DispatchSide {
    match receiver.denotation.as_ref() {
        Some(SemanticDenotation::TypeForm(_)) => DispatchSide::Class,
        _ => DispatchSide::Instance,
    }
}

/// Adds declaration-owned class parameters to a dispatch target while keeping
/// them separate from callable-local binders. Applied type forms fix those
/// parameters; raw forms leave them inferable and therefore reject
/// underconstrained use sites through the normal call pipeline.
fn specialize_class_side_target(
    ctx: &mut CheckingContext<'_>,
    mut target: CallableApplicationTarget,
    receiver_form: Option<TypeId>,
) -> CallableApplicationTarget {
    let Some(receiver_form) = receiver_form else {
        return target;
    };
    let Some(callable) = target.callable.as_ref() else {
        return target;
    };
    if callable.side != crate::identity::DispatchSide::Class {
        return target;
    }
    if matches!(target.authority, super::call::CallTargetAuthority::AbstractContract) {
        return target;
    }
    // Conformance witnesses are already selected against their exact subject
    // type. They have no declaration owner whose class parameters should be
    // fixed from the receiver form.
    let Some(declaration_owner) = callable.owner.try_declaration() else {
        return target;
    };
    let declaration_generics = ctx.declaration_generic_signature(declaration_owner);
    if let Some(generics) = declaration_generics {
        let all_bound_by_receiver = matches!(ctx.store.get(receiver_form), TypeData::Applied { .. } | TypeData::ExactCase { .. })
            && target.specialization.as_ref().is_some_and(|specialization| {
                generics
                    .parameters
                    .iter()
                    .all(|parameter| specialization.environment.argument(*parameter).is_some())
            });
        if matches!(ctx.store.get(receiver_form), TypeData::Applied { .. } | TypeData::ExactCase { .. }) {
            if let Some(specialization) = target.specialization.as_ref() {
                target.fixed_generics = generics
                    .parameters
                    .iter()
                    .filter_map(|parameter| specialization.environment.get_param(*parameter).map(|ty| (*parameter, crate::types::store::StaticArgument::Term(ty))))
                    .collect();
            }
        }
        if !all_bound_by_receiver {
            target.declaration_generics = Some(generics);
        }
    }
    target
}

fn specialize_class_side_member_knowledge(
    ctx: &mut CheckingContext<'_>,
    receiver_form: Option<TypeId>,
    owner: &DeclarationId,
    knowledge: TypeKnowledge,
) -> TypeKnowledge {
    let Some(receiver_form) = receiver_form else {
        return knowledge;
    };
    let specialized = knowledge.map_type(|ty| ctx.specialize_type_to_receiver(receiver_form, owner, ty).unwrap_or(ty));
    if matches!(ctx.store.get(receiver_form), TypeData::Nominal { .. }) && specialized.ty().is_some_and(|ty| contains_any_type_parameter(ctx.store, ty)) {
        TypeKnowledge::Unknown(UnknownReason::UnderconstrainedTypeVariable)
    } else {
        specialized
    }
}

fn constructor_parameter_knowledge(
    store: &mut crate::types::store::TypeStore,
    declared_type: &crate::declaration_type::DeclaredTypeFact,
    env: &crate::types::environment::TypeEnvironment,
) -> Option<TypeKnowledge> {
    match &declared_type.state {
        crate::declaration_type::DeclaredTypeState::Known(crate::types::parameter::TypeTerm::Canonical(p_ty)) => {
            let ty = TypeView::new(*p_ty, env.clone()).materialize(store);
            Some(TypeKnowledge::established(ty, EvidenceOrigin::ConstructorSemantics))
        }
        crate::declaration_type::DeclaredTypeState::Dynamic(reason) => Some(TypeKnowledge::Dynamic(reason.clone())),
        crate::declaration_type::DeclaredTypeState::Unknown(reason) => Some(TypeKnowledge::Unknown(reason.clone())),
        _ => None,
    }
}

/// Resolves a concrete variant constructor or behavioral method selected by an exact static call shape.
fn synthesize_associated_invoke(ctx: &mut CheckingContext<'_>, invoke: &AssociatedInvokeExpr, expected: &ExpectedType) -> TypedExpression {
    let receiver = analyze_expression(ctx, &invoke.receiver, &ExpectedType::None);
    synthesize_associated_invoke_with_receiver(ctx, invoke, expected, receiver)
}

fn synthesize_associated_invoke_with_receiver(
    ctx: &mut CheckingContext<'_>,
    invoke: &AssociatedInvokeExpr,
    expected: &ExpectedType,
    receiver: TypedExpression,
) -> TypedExpression {
    let arguments = application_arguments(&invoke.args);
    let StaticCallShape::Exact(slots) = static_call_shape(&arguments) else {
        return TypedExpression::unknown(UnknownReason::UncheckedExpression);
    };
    let Ok(selector) = Selector::method(&invoke.base, slots) else {
        return TypedExpression::unknown(UnknownReason::UncheckedExpression);
    };
    let base = SelectorBase::Named(invoke.base.clone());
    let Ok(owner) = resolve_associated_owner(ctx, &receiver, invoke.range) else {
        return TypedExpression::unknown(UnknownReason::UncheckedExpression);
    };
    if ctx.declaration_is_type_only(&owner.lookup_owner) {
        ctx.emit_diagnostic(SemanticDiagnostic::error_in(
            ctx.current_module.clone(),
            DiagnosticCode::TypeOnlyRuntimeValue,
            "type-data cases are static terms and cannot be used as runtime values",
            invoke.range,
        ));
        return TypedExpression::unknown(UnknownReason::UncheckedExpression);
    }
    let Ok(family) = resolve_effective_associated_family(ctx, &owner, &base, invoke.range) else {
        return TypedExpression::unknown(UnknownReason::UncheckedExpression);
    };

    let Some(member_id) = family
        .members
        .iter()
        .find(|m| match m {
            AssociatedMemberId::Variant(v) => v.selector == selector,
            AssociatedMemberId::DataConstructor(dc) => ctx.data_info(&dc.owner).and_then(|dinfo| dinfo.constructor_selector().ok()).as_ref() == Some(&selector),
            _ => false,
        })
        .cloned()
    else {
        ctx.emit_diagnostic(crate::diagnostic::SemanticDiagnostic::error_in(
            ctx.current_module.clone(),
            DiagnosticCode::AssociatedCallShapeMissing,
            format!("no associated member matching call shape `{}` on `{}`", selector, owner.lookup_owner.name),
            invoke.range,
        ));
        return TypedExpression::unknown(UnknownReason::UncheckedExpression);
    };

    let target = match &member_id {
        AssociatedMemberId::Variant(variant) => {
            let Some(variant_info) = ctx.variant_info(variant).cloned() else {
                return TypedExpression::unknown(UnknownReason::UncheckedExpression);
            };
            if super::associated::authorize_variant_construction(ctx, &variant_info, invoke.range).is_err() {
                return TypedExpression::unknown(UnknownReason::UncheckedExpression);
            }
            let Some(constructor) = variant_info.constructor else {
                return TypedExpression::unknown(UnknownReason::UncheckedExpression);
            };

            let mut env = crate::types::environment::TypeEnvironment::new();
            let mut fixed_generics = Vec::with_capacity(owner.supplied_arguments.len());
            for (idx, &arg) in owner.supplied_arguments.iter().enumerate() {
                if let Some(param_id) = ctx.store.find_type_parameter_id(
                    &crate::types::parameter::TypeParameterOwner::Declaration(owner.lookup_owner.clone()),
                    idx as u32,
                ) {
                    match arg {
                        crate::types::store::StaticArgument::Term(ty) => {
                            env.bind_param(param_id, ty).expect("expression specialization environment is source mutable");
                            fixed_generics.push((param_id, ty));
                        }
                        crate::types::store::StaticArgument::RecordRow(row) => {
                            env.bind_row(param_id, row).expect("expression specialization environment is source mutable")
                        }
                        crate::types::store::StaticArgument::Value(value) => env
                            .bind_value(param_id, value)
                            .expect("expression specialization environment is source mutable"),
                        crate::types::store::StaticArgument::DynamicType => {
                            env.bind_dynamic(param_id).expect("expression specialization environment is source mutable")
                        }
                    }
                }
            }

            // GADT check if owner type arguments were explicitly supplied
            for (param_id, &constrained_ty) in &variant_info.case_environment.bindings {
                if let Some(supplied) = env.get_param(*param_id) {
                    let forward = ctx.check_subtype_with_control(supplied, constrained_ty);
                    let backward = if forward.is_proven() {
                        ctx.check_subtype_with_control(constrained_ty, supplied)
                    } else {
                        forward.clone()
                    };
                    match (&forward, &backward) {
                        (crate::types::outcome::RelationOutcome::Proven { .. }, crate::types::outcome::RelationOutcome::Proven { .. }) => {}
                        (crate::types::outcome::RelationOutcome::Refuted(_), _) | (_, crate::types::outcome::RelationOutcome::Refuted(_)) => {
                            ctx.emit_diagnostic(crate::diagnostic::SemanticDiagnostic::error_in(
                                ctx.current_module.clone(),
                                DiagnosticCode::AssociatedGadtOwnerConflict,
                                format!(
                                    "GADT variant `{}` requires type parameter to be `{}` but owner specified `{}`",
                                    variant.selector,
                                    ctx.store.format_type(constrained_ty),
                                    ctx.store.format_type(supplied)
                                ),
                                invoke.range,
                            ));
                            return TypedExpression::unknown(UnknownReason::UncheckedExpression);
                        }
                        _ => return TypedExpression::unknown(UnknownReason::UncheckedExpression),
                    }
                }
            }

            let parameters = constructor
                .parameters
                .iter()
                .map(|parameter| {
                    let knowledge = constructor_parameter_knowledge(ctx.store, &parameter.declared_type, &env).ok_or(())?;
                    let mut callable_parameter = crate::dispatch::CallableParameter::new(parameter.local_name.to_string(), knowledge);
                    if let Some(label) = &parameter.external_label {
                        callable_parameter = callable_parameter.with_label(label.to_string());
                    }
                    Ok(callable_parameter)
                })
                .collect::<Result<Vec<_>, ()>>();
            let Ok(parameters) = parameters else {
                ctx.record_call_status(AnalysisStatus::Blocked(BlockReason::InvalidAnnotation(DiagnosticCode::AssociatedMemberMissing)));
                return TypedExpression::unknown(UnknownReason::InferenceBlocked)
                    .with_status(AnalysisStatus::Blocked(BlockReason::InvalidAnnotation(DiagnosticCode::AssociatedMemberMissing)));
            };
            let constructor_result_type = TypeView::new(constructor.exact_case_template, env).materialize(ctx.store);
            let mut signature = CallableSignature::new(
                selector.clone(),
                parameters,
                TypeKnowledge::established(constructor_result_type, EvidenceOrigin::ConstructorSemantics),
            );
            if let Some(local_signature) = constructor.generic_signature.clone() {
                signature = signature.with_generics(local_signature);
            }
            let mut target = CallableApplicationTarget::variant_constructor(variant.clone(), signature);
            if let Some(enum_signature) = ctx.enum_info(&owner.lookup_owner).and_then(|info| info.generic_signature.clone()) {
                let mut enum_signature = enum_signature;
                let mut constraints = enum_signature.constraints.to_vec();
                constraints.extend(variant_info.case_environment.equalities.iter().cloned());
                enum_signature.constraints = constraints.into_boxed_slice();
                target = target.with_declaration_generics(enum_signature);
            }
            target.with_fixed_generics(fixed_generics)
        }
        AssociatedMemberId::DataConstructor(dc) => {
            let Some(data_info) = ctx.data_info(&dc.owner).cloned() else {
                return TypedExpression::unknown(UnknownReason::UncheckedExpression);
            };
            let constructor = &data_info.constructor;

            let mut env = crate::types::environment::TypeEnvironment::new();
            let mut fixed_generics = Vec::with_capacity(owner.supplied_arguments.len());
            for (idx, &arg) in owner.supplied_arguments.iter().enumerate() {
                if let Some(param_id) = ctx.store.find_type_parameter_id(
                    &crate::types::parameter::TypeParameterOwner::Declaration(owner.lookup_owner.clone()),
                    idx as u32,
                ) {
                    match arg {
                        crate::types::store::StaticArgument::Term(ty) => {
                            env.bind_param(param_id, ty).expect("expression specialization environment is source mutable");
                            fixed_generics.push((param_id, ty));
                        }
                        crate::types::store::StaticArgument::RecordRow(row) => {
                            env.bind_row(param_id, row).expect("expression specialization environment is source mutable")
                        }
                        crate::types::store::StaticArgument::Value(value) => env
                            .bind_value(param_id, value)
                            .expect("expression specialization environment is source mutable"),
                        crate::types::store::StaticArgument::DynamicType => {
                            env.bind_dynamic(param_id).expect("expression specialization environment is source mutable")
                        }
                    }
                }
            }

            let parameters = constructor
                .parameters
                .iter()
                .map(|parameter| {
                    let knowledge = constructor_parameter_knowledge(ctx.store, &parameter.declared_type, &env).ok_or(())?;
                    let mut callable_parameter = crate::dispatch::CallableParameter::new(parameter.local_name.to_string(), knowledge);
                    if let Some(label) = &parameter.external_label {
                        callable_parameter = callable_parameter.with_label(label.to_string());
                    }
                    Ok(callable_parameter)
                })
                .collect::<Result<Vec<_>, ()>>();
            let Ok(parameters) = parameters else {
                ctx.record_call_status(AnalysisStatus::Blocked(BlockReason::InvalidAnnotation(DiagnosticCode::AssociatedMemberMissing)));
                return TypedExpression::unknown(UnknownReason::InferenceBlocked)
                    .with_status(AnalysisStatus::Blocked(BlockReason::InvalidAnnotation(DiagnosticCode::AssociatedMemberMissing)));
            };
            let constructor_result_type = TypeView::new(constructor.result_type_template, env).materialize(ctx.store);
            let signature = CallableSignature::new(
                selector.clone(),
                parameters,
                TypeKnowledge::established(constructor_result_type, EvidenceOrigin::ConstructorSemantics),
            );
            let mut target = CallableApplicationTarget::data_constructor(dc.clone(), signature);
            target.access_denied = !ctx.data_constructor_is_accessible(&data_info);
            if let Some(decl_signature) = data_info.generic_signature.clone() {
                target = target.with_declaration_generics(decl_signature);
            }
            target.with_fixed_generics(fixed_generics)
        }
        _ => return TypedExpression::unknown(UnknownReason::UncheckedExpression),
    };

    let Some(invocation_target) = target.target.clone() else {
        return TypedExpression::unknown(UnknownReason::UncheckedExpression);
    };

    let premise = CallPremise::from_typed(ctx, &receiver);
    let result = apply_resolved_callable(ctx, &target, &premise, &arguments, expected, invoke.range);
    // Constructor lowering remains executable even when generic result
    // publication is underconstrained (for example `Result::Ok(value)` with
    // no evidence for the error parameter). The target already carries the
    // canonical variant and its constructor return template; dropping the
    // resolution here would make compiler fallback synthesize a module-local
    // `Result` identity that the runtime registry correctly rejects.
    let result_type = result.knowledge.ty().or_else(|| target.signature.return_type.ty());
    if let (Some(result_type), Some(expression)) = (result_type, ctx.current_expression_id()) {
        ctx.record_associated_resolution(
            expression,
            AssociatedResolution {
                owner_form: owner.owner_form,
                lookup_owner: owner.lookup_owner,
                family: Some(family.id),
                kind: AssociatedResolutionKind::StaticInvoke {
                    member: member_id.clone(),
                    target: invocation_target,
                    result_type,
                    argument_mapping: None,
                },
            },
        );
        if let AssociatedMemberId::Variant(variant) = &member_id
            && let Some(variant_info) = ctx.variant_info(variant).cloned()
            && let Some(arguments) = checked_variant_construction_arguments(ctx, &variant_info, &arguments)
        {
            ctx.record_checked_static_construction(crate::static_definition::CheckedStaticConstruction {
                expression,
                target: InvocationTargetId::VariantConstructor(crate::identity::VariantConstructorId::new(variant.clone())),
                result_type,
                arguments: arguments.into_boxed_slice(),
            });
        }
    }
    let is_fresh_exact_case =
        matches!(member_id, AssociatedMemberId::Variant(_)) && result_type.is_some_and(|ty| matches!(ctx.store.get(ty), TypeData::ExactCase { .. }));
    TypedExpression::from(result).with_fresh_exact_case(is_fresh_exact_case)
}

// ---------------------------------------------------------------------------
// Helpers for Complex Expressions
// ---------------------------------------------------------------------------

fn synthesize_symbol_expr(ctx: &mut CheckingContext<'_>, s: &SymbolExpr) -> TypedExpression {
    let symbol_decl = ctx.core_ids.symbol.clone();
    let string_decl = ctx.core_ids.string.clone();
    if let Some(ty) = ctx.core_type(&symbol_decl) {
        TypedExpression::established(ty, EvidenceOrigin::Syntax, s.range)
    } else if let Some(ty) = ctx.core_type(&string_decl) {
        TypedExpression::established(ty, EvidenceOrigin::Syntax, s.range)
    } else {
        TypedExpression::unknown(UnknownReason::SuppressedByInvalidCause)
    }
}

fn synthesize_bracket_literal(ctx: &mut CheckingContext<'_>, list: &telos_ast::ast::BracketLiteralExpr, expected: &ExpectedType) -> TypedExpression {
    super::sequence_literal::synthesize(ctx, list, expected)
}

fn synthesize_set_literal(ctx: &mut CheckingContext<'_>, set: &telos_ast::ast::SetLiteralExpr, expected: &ExpectedType) -> TypedExpression {
    let set_decl = ctx.core_ids.set.clone();
    let expected_elem = expected.collection_element_type(ctx.store, &set_decl);
    let set_form = {
        let kind = ctx.store.arrow_kind_from_kinds(&[KindId::TYPE], KindId::TYPE);
        Some(ctx.store.nominal_form(set_decl.clone(), kind))
    };
    let mut contributions = Vec::new();
    let mut operands = Vec::new();

    for el in &set.entries {
        match el {
            SetLiteralEntry::Element { expr, .. } => {
                let typed = analyze_contextual_expression(ctx, expr, &expected_elem);
                contributions.push(super::typed_expr::widen_fresh_exact_case_knowledge(
                    ctx.store,
                    &typed.knowledge,
                    typed.fresh_exact_case,
                    &expected_elem,
                ));
                operands.push(typed);
            }
            SetLiteralEntry::Expansion { expr, .. } => {
                let typed = analyze_expression(ctx, expr, &ExpectedType::None);
                let projected = set_form
                    .map(|form| crate::checker::composition::project_applied_argument(ctx.store, &typed.knowledge, form, 0))
                    .unwrap_or(TypeKnowledge::Unknown(UnknownReason::SuppressedByInvalidCause));
                contributions.push(projected);
                operands.push(typed);
            }
        }
    }

    let knowledge = if set.entries.is_empty() {
        if let Some(expected_ty) = expected.ty() {
            if is_applied_core_collection(ctx.store, expected_ty, &set_decl, 1) {
                TypeKnowledge::assumed(expected_ty, EvidenceOrigin::ContextualDerivation)
            } else {
                TypeKnowledge::Unknown(UnknownReason::NoTypeEvidence)
            }
        } else {
            TypeKnowledge::Unknown(UnknownReason::NoTypeEvidence)
        }
    } else if let Some(form) = set_form {
        crate::types::evidence::compose_required_knowledge(contributions, EvidenceOrigin::Syntax, |types| {
            if types.is_empty() {
                return Err(UnknownReason::NoTypeEvidence);
            }
            let element = ctx.store.union(types);
            ctx.store.set_of(form, element).map_err(|_| UnknownReason::UncheckedExpression)
        })
    } else {
        TypeKnowledge::Unknown(UnknownReason::SuppressedByInvalidCause)
    };
    let mut result = TypedExpression::new(match knowledge {
        TypeKnowledge::Known(_) => knowledge.with_range(set.range),
        other => other,
    });
    crate::checker::composition::propagate_required_dependencies(&mut result, &operands);
    result.local_type = localize_composite_result(ctx, &result.knowledge, &operands);
    result
}

fn synthesize_map_literal(ctx: &mut CheckingContext<'_>, map: &telos_ast::ast::MapLiteralExpr, expected: &ExpectedType) -> TypedExpression {
    let map_decl = ctx.core_ids.map.clone();
    let type_level_shadow = map.head.members.is_empty() && ctx.resolver.resolve_type_level_binding(&map.head.root).is_some();
    let value_shadow = map.head.members.is_empty() && ctx.lookup_binding_info(&map.head.root).is_some();
    let head_members = map.head.members.iter().map(|member| member.name.clone()).collect::<Vec<_>>();
    let resolved_head = ctx.resolve_type_name_with_path(&map.head.root, &head_members);
    let canonical_map_head = !type_level_shadow && !value_shadow && resolved_head.as_ref() == Some(&map_decl);
    if !canonical_map_head {
        ctx.emit_diagnostic(SemanticDiagnostic::error_in(
            ctx.current_module.clone(),
            DiagnosticCode::AnnotationUnresolved,
            "explicit Map literal head must resolve to the canonical Universe Map declaration",
            map.head.range,
        ));
    }
    let symbol_decl = ctx.core_ids.symbol.clone();
    let (expected_key, expected_val) = expected.map_key_val_types(ctx.store, &map_decl);

    let (explicit_key_ty, explicit_val_ty) = if let Some(type_args) = &map.type_arguments {
        if type_args.len() == 2 {
            let resolver = ctx.resolver.clone();
            let (k_know, _) = ctx.resolve_type_annotation(&resolver, &type_args[0]);
            let (v_know, _) = ctx.resolve_type_annotation(&resolver, &type_args[1]);
            (k_know.ty(), v_know.ty())
        } else {
            (None, None)
        }
    } else {
        (None, None)
    };

    let expected_key = if let Some(k_ty) = explicit_key_ty {
        ExpectedType::proper(k_ty)
    } else {
        expected_key
    };

    let expected_val = if let Some(v_ty) = explicit_val_ty {
        ExpectedType::proper(v_ty)
    } else {
        expected_val
    };

    let map_form = {
        let kind = ctx.store.arrow_kind_from_kinds(&[KindId::TYPE, KindId::TYPE], KindId::TYPE);
        Some(ctx.store.nominal_form(map_decl.clone(), kind))
    };
    let mut operands = Vec::new();
    let mut key_knowledge = Vec::new();
    let mut value_knowledge = Vec::new();

    for entry in &map.entries {
        match entry {
            MapLiteralEntry::Association { key, value, .. } => {
                match key {
                    MapLiteralKey::BareSymbol { .. } => {
                        let knowledge = ctx
                            .core_type(&symbol_decl)
                            .map(|ty| TypeKnowledge::established(ty, EvidenceOrigin::Syntax))
                            .unwrap_or(TypeKnowledge::Unknown(UnknownReason::SuppressedByInvalidCause));
                        key_knowledge.push(knowledge);
                    }
                    MapLiteralKey::Computed { expr, .. } => {
                        let typed = analyze_expression(ctx, expr, &expected_key);
                        key_knowledge.push(super::typed_expr::widen_fresh_exact_case_knowledge(
                            ctx.store,
                            &typed.knowledge,
                            typed.fresh_exact_case,
                            &expected_key,
                        ));
                        operands.push(typed);
                    }
                }
                let typed = analyze_contextual_expression(ctx, value, &expected_val);
                value_knowledge.push(super::typed_expr::widen_fresh_exact_case_knowledge(
                    ctx.store,
                    &typed.knowledge,
                    typed.fresh_exact_case,
                    &expected_val,
                ));
                operands.push(typed);
            }
            MapLiteralEntry::Expansion { expr, .. } => {
                let typed = analyze_expression(ctx, expr, &ExpectedType::None);
                let map_key = map_form
                    .map(|form| crate::checker::composition::project_applied_argument(ctx.store, &typed.knowledge, form, 0))
                    .unwrap_or(TypeKnowledge::Unknown(UnknownReason::SuppressedByInvalidCause));
                let map_value = map_form
                    .map(|form| crate::checker::composition::project_applied_argument(ctx.store, &typed.knowledge, form, 1))
                    .unwrap_or(TypeKnowledge::Unknown(UnknownReason::SuppressedByInvalidCause));
                if matches!(map_key, TypeKnowledge::Known(_)) || matches!(map_value, TypeKnowledge::Known(_)) {
                    key_knowledge.push(map_key);
                    value_knowledge.push(map_value);
                } else if let Ok(projection) = crate::checker::composition::project_record_shape(ctx.store, &typed.knowledge) {
                    let symbol_knowledge = ctx
                        .core_type(&symbol_decl)
                        .map(|ty| TypeKnowledge::established(ty, EvidenceOrigin::Syntax))
                        .unwrap_or(TypeKnowledge::Unknown(UnknownReason::SuppressedByInvalidCause));
                    let any_knowledge = TypeKnowledge::established(ctx.store.any(), EvidenceOrigin::Syntax);
                    if projection.fields.is_empty() && projection.tail == RecordRowTail::Closed {
                        if map.entries.len() == 1 {
                            key_knowledge.push(symbol_knowledge);
                            value_knowledge.push(any_knowledge);
                        }
                    } else {
                        let all_symbol_keys = projection.fields.iter().all(|(k, _)| matches!(k, crate::field_key::FieldKey::Symbol(_)));
                        if all_symbol_keys {
                            key_knowledge.push(symbol_knowledge);
                        } else {
                            key_knowledge.push(TypeKnowledge::established(ctx.store.field_key_type_from_core(), EvidenceOrigin::Syntax));
                        }
                        for (_, field_knowledge) in projection.fields {
                            value_knowledge.push(field_knowledge);
                        }
                        if projection.tail != RecordRowTail::Closed {
                            value_knowledge.push(any_knowledge);
                        }
                    }
                } else {
                    key_knowledge.push(map_key);
                    value_knowledge.push(map_value);
                }
                operands.push(typed);
            }
        }
    }

    let mut lane = |knowledge: Vec<TypeKnowledge>| {
        crate::types::evidence::compose_required_knowledge(knowledge, EvidenceOrigin::Syntax, |types| {
            if types.is_empty() {
                return Err(UnknownReason::NoTypeEvidence);
            }
            Ok(ctx.store.union(types))
        })
    };
    let key_lane = lane(key_knowledge);
    let value_lane = lane(value_knowledge);
    let knowledge = if !canonical_map_head {
        TypeKnowledge::Unknown(UnknownReason::SuppressedByInvalidCause)
    } else if let (Some(k), Some(v)) = (explicit_key_ty, explicit_val_ty) {
        if let Some(form) = map_form {
            match ctx.store.map_of(form, k, v) {
                Ok(map_ty) => TypeKnowledge::established(map_ty, EvidenceOrigin::Syntax),
                Err(_) => TypeKnowledge::Unknown(UnknownReason::SuppressedByInvalidCause),
            }
        } else {
            TypeKnowledge::Unknown(UnknownReason::SuppressedByInvalidCause)
        }
    } else if map.entries.is_empty() {
        if let Some(expected_ty) = expected.ty() {
            if is_applied_core_collection(ctx.store, expected_ty, &map_decl, 2) {
                TypeKnowledge::assumed(expected_ty, EvidenceOrigin::ContextualDerivation)
            } else {
                TypeKnowledge::Unknown(UnknownReason::NoTypeEvidence)
            }
        } else {
            TypeKnowledge::Unknown(UnknownReason::NoTypeEvidence)
        }
    } else if let Some(form) = map_form {
        crate::types::evidence::compose_required_knowledge([key_lane, value_lane], EvidenceOrigin::Syntax, |types| {
            let [key, value] = types else {
                return Err(UnknownReason::UncheckedExpression);
            };
            ctx.store.map_of(form, *key, *value).map_err(|_| UnknownReason::UncheckedExpression)
        })
    } else {
        TypeKnowledge::Unknown(UnknownReason::SuppressedByInvalidCause)
    };
    let mut result = TypedExpression::new(match knowledge {
        TypeKnowledge::Known(_) => knowledge.with_range(map.range),
        other => other,
    });
    crate::checker::composition::propagate_required_dependencies(&mut result, &operands);
    result.local_type = localize_composite_result(ctx, &result.knowledge, &operands);
    result
}

fn is_applied_core_collection(store: &crate::types::store::TypeStore, applied_ty: TypeId, core_decl: &DeclarationId, arity: usize) -> bool {
    let Some((declaration, _)) = store.applied_nominal_parts(applied_ty) else {
        return false;
    };
    declaration == *core_decl && matches!(store.get(applied_ty), TypeData::Applied { arguments, .. } if arguments.len() == arity)
}

pub(crate) fn localize_composite_result(
    ctx: &CheckingContext<'_>,
    result: &TypeKnowledge,
    operands: &[TypedExpression],
) -> Option<crate::types::rigid::LocalType> {
    let result_ty = result.ty()?;
    let replacements = operands
        .iter()
        .filter_map(|operand| Some((operand.knowledge.ty()?, operand.local_type.clone()?)))
        .collect::<HashMap<_, _>>();
    (!replacements.is_empty()).then(|| crate::types::rigid::LocalType::from_canonical_types(ctx.store, result_ty, &replacements))
}

/// Fixed Symbol identity is separate from a runtime-computed label and
/// from failed key analysis. Only a positional contribution has no label.
#[derive(Clone, Debug)]
enum TupleLabelClassification {
    Exact { symbol: Box<str>, key_expression: Option<ExpressionId> },
    Runtime { key_expression: ExpressionId },
    Bottom,
    Unavailable,
}

fn classify_tuple_label(
    ctx: &mut CheckingContext<'_>,
    label: &ProductLabel,
    operands: &mut Vec<TypedExpression>,
    owned_cause: &mut Option<crate::identity::DiagnosticCauseId>,
) -> TupleLabelClassification {
    use TupleLabelClassification as L;
    match label {
        ProductLabel::Static { symbol, range, .. } => match telos_ast::selector::exact_symbol_spelling(symbol) {
            Ok(label) => L::Exact {
                symbol: label.into_boxed_str(),
                key_expression: None,
            },
            Err(error) => {
                *owned_cause = owned_cause.or(ctx.emit_diagnostic(SemanticDiagnostic::error_in(
                    ctx.current_module.clone(),
                    DiagnosticCode::TupleInvalidLabel,
                    error.to_string(),
                    *range,
                )));
                L::Unavailable
            }
        },
        ProductLabel::Computed { expr, range } => {
            let mut typed = analyze_expression(ctx, expr, &ExpectedType::None);
            let key_expression = typed.expression_id.expect("checked computed Tuple key has expression identity");
            let symbol_decl = ctx.core_ids.symbol.clone();
            let Some(symbol_type) = ctx.core_type(&symbol_decl) else {
                operands.push(typed);
                return L::Unavailable;
            };
            let application = ctx.apply_knowledge_against_type(
                &typed.knowledge,
                symbol_type,
                DiagnosticCode::TupleInvalidLabel,
                "computed Tuple label must be a Symbol",
                *range,
            );
            *owned_cause = owned_cause.or(application.cause);
            apply_relation_application_to_typed(&mut typed, &application);
            let proven = application.outcome.is_proven() && matches!(typed.causal_invalidity, CausalInvalidity::Clean);
            let result = if !proven {
                L::Unavailable
            } else if typed.knowledge.ty() == Some(ctx.store.never()) {
                L::Bottom
            } else if let Expr::Symbol(symbol) = expr.as_ref() {
                match telos_ast::selector::exact_symbol_spelling(&symbol.kind) {
                    Ok(label) => L::Exact {
                        symbol: label.into_boxed_str(),
                        key_expression: Some(key_expression),
                    },
                    Err(error) => {
                        *owned_cause = owned_cause.or(ctx.emit_diagnostic(SemanticDiagnostic::error_in(
                            ctx.current_module.clone(),
                            DiagnosticCode::TupleInvalidLabel,
                            error.to_string(),
                            *range,
                        )));
                        L::Unavailable
                    }
                }
            } else {
                use super::static_key_read::{ModuleStaticKeyRead, acquire_module_static_key};
                match acquire_module_static_key(ctx, &typed, |values, value| match value {
                    crate::static_value::StaticValueData::Symbol(symbol) => values.get_symbol(*symbol).map(str::to_owned),
                    _ => None,
                }) {
                    ModuleStaticKeyRead::Exact { value: symbol, .. } => L::Exact {
                        symbol: symbol.into_boxed_str(),
                        key_expression: Some(key_expression),
                    },
                    ModuleStaticKeyRead::Awaiting(_) | ModuleStaticKeyRead::InvalidReducedValue(_) => L::Unavailable,
                    ModuleStaticKeyRead::NotModuleStatic => L::Runtime { key_expression },
                }
            };
            operands.push(typed);
            result
        }
    }
}

#[derive(Default)]
struct TupleConstructionLane {
    fixed: Vec<TupleTypeElement>,
    // Cardinality evidence does not depend on knowing the payload type.
    // A fixed scalar with unknown knowledge still occupies one coordinate.
    prefix_count: usize,
    tail: Vec<TypeId>,
    unconstrained: bool,
}

impl TupleConstructionLane {
    fn open(&self) -> bool {
        self.unconstrained || !self.tail.is_empty()
    }
    fn fixed(&mut self, entry: TupleTypeElement) {
        if self.open() {
            self.tail.push(entry.ty);
        } else {
            self.prefix_count += 1;
            self.fixed.push(entry);
        }
    }
    fn unknown_fixed_payload(&mut self) {
        if !self.open() {
            self.prefix_count += 1;
        }
    }
    fn remainder(&mut self, remainder: crate::types::store::AnonymousTupleRemainder, never: TypeId) {
        use crate::types::store::AnonymousTupleRemainder as R;
        match remainder {
            R::None => {}
            R::Unconstrained => self.unconstrained = true,
            R::Typed(ty) if ty != never => self.tail.push(ty),
            R::Typed(_) => {}
        }
    }
    fn finish(&self, store: &mut TypeStore) -> crate::types::store::AnonymousTupleRemainder {
        use crate::types::store::AnonymousTupleRemainder as R;
        if self.unconstrained {
            R::Unconstrained
        } else if self.tail.is_empty() {
            R::None
        } else {
            R::Typed(store.union(&self.tail))
        }
    }
}

fn synthesize_tuple_literal(ctx: &mut CheckingContext<'_>, tup: &telos_ast::ast::TupleLiteralExpr, expected: &ExpectedType) -> TypedExpression {
    use crate::types::store::AnonymousTupleRemainder as R;
    use telos_ast::ast::ExpansionMode as M;
    let construction_expression = ctx.current_expression_id().expect("Tuple literal checked inside expression owner");
    let mut pos = TupleConstructionLane::default();
    let mut named = TupleConstructionLane::default();
    let mut seen = std::collections::HashSet::<Box<str>>::new();
    let mut operands = Vec::new();
    let mut contributions = Vec::<crate::checker::analysis::TupleConstructionContribution>::with_capacity(tup.entries.len());
    let mut failed = false;
    let mut bottom = false;
    let mut pos_context_unknown = false;
    let mut named_context_unknown = false;
    let mut unresolved_shape = false;
    let mut owned_cause = None;
    // Duplicates among fixed entries remain certain even after an open
    // contribution widens the later entry into the inferred remainder.
    let mut reserve = |ctx: &mut CheckingContext<'_>, label: &str, range, owned_cause: &mut Option<crate::identity::DiagnosticCauseId>| {
        if seen.insert(label.into()) {
            true
        } else {
            let cause = ctx.emit_diagnostic(SemanticDiagnostic::error_in(
                ctx.current_module.clone(),
                DiagnosticCode::TupleDuplicateLabel,
                format!("duplicate Tuple label `{label}`"),
                range,
            ));
            *owned_cause = owned_cause.or(cause);
            false
        }
    };
    for entry in &tup.entries {
        match entry {
            TupleLiteralEntry::Positional { expr, .. } => {
                let expectation = if pos_context_unknown {
                    ExpectedType::None
                } else {
                    expected_tuple_component(expected, ctx.store, pos.prefix_count, None, pos.open())
                };
                let typed = analyze_contextual_expression(ctx, expr, &expectation);
                let checked_value_type = typed.knowledge.ty();
                let widened_knowledge = super::typed_expr::widen_fresh_exact_case_knowledge(ctx.store, &typed.knowledge, typed.fresh_exact_case, &expectation);
                let value_type = widened_knowledge.ty();
                if let Some(ty) = value_type {
                    bottom |= pos.open() && ty == ctx.store.never();
                    pos.fixed(TupleTypeElement { label: None, ty });
                } else {
                    pos.unknown_fixed_payload();
                }
                contributions.push(crate::checker::analysis::TupleConstructionContribution::Positional {
                    source_range: expr.range(),
                    value_expression: typed.expression_id.expect("checked Tuple payload has expression identity"),
                    value_type: checked_value_type,
                });
                operands.push(typed);
            }
            TupleLiteralEntry::Labeled { label, value, range } => {
                let classification = classify_tuple_label(ctx, label, &mut operands, &mut owned_cause);
                let expectation = match &classification {
                    TupleLabelClassification::Exact { symbol, .. } => {
                        failed |= !reserve(ctx, symbol, *range, &mut owned_cause);
                        if named_context_unknown {
                            ExpectedType::None
                        } else {
                            expected_tuple_component(expected, ctx.store, named.prefix_count, Some(symbol), named.open())
                        }
                    }
                    TupleLabelClassification::Runtime { .. } if !named_context_unknown => {
                        expected_tuple_tail_component(expected, ctx.store, named.prefix_count, true)
                    }
                    _ => ExpectedType::None,
                };
                let typed = analyze_contextual_expression(ctx, value, &expectation);
                let value_expression = typed.expression_id.expect("checked Tuple payload has expression identity");
                let checked_value_type = typed.knowledge.ty();
                let widened_knowledge = super::typed_expr::widen_fresh_exact_case_knowledge(ctx.store, &typed.knowledge, typed.fresh_exact_case, &expectation);
                let value_type = widened_knowledge.ty();
                match classification {
                    TupleLabelClassification::Exact { symbol, key_expression } => {
                        if let Some(ty) = value_type {
                            bottom |= named.open() && ty == ctx.store.never();
                            named.fixed(TupleTypeElement {
                                label: Some(symbol.clone()),
                                ty,
                            });
                        } else {
                            named.unknown_fixed_payload();
                        }
                        contributions.push(crate::checker::analysis::TupleConstructionContribution::Labeled {
                            source_range: *range,
                            label: crate::checker::analysis::TupleConstructionLabelEvidence::Exact { symbol, key_expression },
                            value_expression,
                            value_type: checked_value_type,
                        });
                    }
                    TupleLabelClassification::Runtime { key_expression } => {
                        if let Some(ty) = value_type {
                            if ty == ctx.store.never() {
                                bottom = true;
                            } else {
                                named.remainder(R::Typed(ty), ctx.store.never());
                            }
                        } else {
                            named_context_unknown = true;
                        }
                        contributions.push(crate::checker::analysis::TupleConstructionContribution::Labeled {
                            source_range: *range,
                            label: crate::checker::analysis::TupleConstructionLabelEvidence::Runtime { key_expression },
                            value_expression,
                            value_type: checked_value_type,
                        });
                    }
                    TupleLabelClassification::Bottom => bottom = true,
                    TupleLabelClassification::Unavailable => {
                        failed = true;
                        named_context_unknown = true;
                    }
                }
                operands.push(typed);
            }
            TupleLiteralEntry::Expand { mode, expr, range } => {
                let typed = analyze_expression(ctx, expr, &ExpectedType::None);
                let mut admission = None;
                if matches!(mode, M::Labeled)
                    && let Some(key) = crate::checker::composition::known_non_symbol_record_key(ctx.store, &typed.knowledge)
                {
                    let diagnostic = SemanticDiagnostic::error_in(
                        ctx.current_module.clone(),
                        DiagnosticCode::RecordSpreadNonSymbolCallKey,
                        format!("Record key `{key}` cannot enter a Symbol-only ordered labeled lane"),
                        *range,
                    );
                    owned_cause = owned_cause.or(ctx.emit_diagnostic(diagnostic));
                    failed = true;
                }
                if let Some(ty) = typed.knowledge.ty() {
                    if ty == ctx.store.never() {
                        bottom = true;
                    } else if let Some(shape) = ctx.store.tuple_shape(ty) {
                        admission = Some(crate::checker::analysis::TupleExpansionAdmission::Tuple);
                        let positionals = shape.positional_fixed.to_vec();
                        let labeled = shape.labeled_fixed.to_vec();
                        let pt = shape.positional_tail;
                        let lt = shape.labeled_tail;
                        if matches!(mode, M::Positional | M::Complete) {
                            for entry in positionals {
                                bottom |= pos.open() && entry.ty == ctx.store.never();
                                pos.fixed(entry);
                            }
                            pos.remainder(pt, ctx.store.never());
                        }
                        if matches!(mode, M::Labeled | M::Complete) {
                            for entry in labeled {
                                if let Some(label) = &entry.label {
                                    failed |= !reserve(ctx, label, *range, &mut owned_cause);
                                }
                                bottom |= named.open() && entry.ty == ctx.store.never();
                                named.fixed(entry);
                            }
                            named.remainder(lt, ctx.store.never());
                        }
                    } else if let TypeData::Pack(pack) = ctx.store.get(ty) {
                        admission = Some(crate::checker::analysis::TupleExpansionAdmission::LegacyPack);
                        let pack = pack.clone();
                        for entry in pack.elements {
                            if entry.label.is_none() && matches!(mode, M::Positional | M::Complete) {
                                pos.fixed(entry);
                            } else if let Some(label) = &entry.label
                                && matches!(mode, M::Labeled | M::Complete)
                            {
                                failed |= !reserve(ctx, label, *range, &mut owned_cause);
                                named.fixed(entry);
                            }
                        }
                        if matches!(mode, M::Positional | M::Complete) {
                            pos.remainder(pack.positional_remainder, ctx.store.never());
                        }
                        if matches!(mode, M::Labeled | M::Complete) {
                            named.remainder(pack.labeled_remainder, ctx.store.never());
                        }
                    } else if matches!(mode, M::Labeled) && matches!(ctx.store.get(ty), TypeData::Record(_)) {
                        admission = Some(crate::checker::analysis::TupleExpansionAdmission::Record);
                        let TypeData::Record(row) = ctx.store.get(ty) else { unreachable!() };
                        let row = ctx.store.record_row(*row).clone();
                        // A Record is unordered at the type level. Its sorted
                        // canonical row is NOT evidence of presentation order.
                        for field in row.fields.iter() {
                            if let Some(label) = field.key.as_symbol() {
                                if field.presence.is_required() {
                                    failed |= !reserve(ctx, label, *range, &mut owned_cause);
                                }
                                named.remainder(R::Typed(field.ty), ctx.store.never());
                            }
                        }
                        match row.tail {
                            RecordRowTail::Closed => {}
                            RecordRowTail::Anonymous(tail) => {
                                if tail.key_type() != ctx.store.never() {
                                    // Runtime checks every emitted key. Retain
                                    // a bound on successful Symbol-only expansion.
                                    named.remainder(R::Typed(tail.value_type().unwrap_or(ctx.store.any())), ctx.store.never());
                                }
                            }
                            RecordRowTail::Parameter(_) | RecordRowTail::Projection(_) => {
                                unresolved_shape = true;
                                named_context_unknown = true;
                            }
                        }
                    } else if matches!(mode, M::Labeled)
                        && let Some((declaration, arguments)) = ctx.store.applied_nominal_parts(ty)
                        && (declaration == ctx.core_ids.map || declaration == crate::core_surface::universe_declaration(telos_native_meta::UniverseKey::MutMap))
                        && let [key, value] = arguments.as_slice()
                    {
                        admission = Some(crate::checker::analysis::TupleExpansionAdmission::Map);
                        // Map iteration order is not a fixed Tuple prefix.
                        // Existing runtime admission rejects non-Symbol keys;
                        // the successful result can only contain value payloads.
                        if *key != ctx.store.never() {
                            named.remainder(R::Typed(*value), ctx.store.never());
                        }
                    } else if matches!(mode, M::Positional) {
                        let (resolution, _) = crate::checker::iteration::resolve_positional_expansion(ctx, typed.expression_id, ty, *range);
                        if let Some(resolution) = resolution {
                            admission = Some(crate::checker::analysis::TupleExpansionAdmission::Iteration {
                                item_type: resolution.item_type,
                            });
                            if resolution.item_type != ctx.store.never() {
                                pos.remainder(R::Typed(resolution.item_type), ctx.store.never());
                            }
                            ctx.positional_expansions
                                .insert_source(resolution.source_expression, resolution)
                                .expect("checking context positional expansions are source mutable");
                        } else {
                            crate::checker::iteration::record_known_invalid_positional_expansion(ctx, typed.expression_id, ty, *range);
                            // The iteration resolver also returns missing
                            // authority and deferred proof outcomes. Do not
                            // turn those into a definite type rejection.
                            unresolved_shape = true;
                            pos_context_unknown = true;
                        }
                    } else {
                        owned_cause = owned_cause.or(ctx.emit_diagnostic(SemanticDiagnostic::error_in(
                            ctx.current_module.clone(),
                            DiagnosticCode::TupleInvalidConstruction,
                            if matches!(mode, M::Complete) {
                                "complete Tuple expansion requires Tuple, Unit or Pack"
                            } else {
                                "labeled Tuple expansion requires Tuple, Unit, Pack, Record or Map"
                            },
                            *range,
                        )));
                        failed = true;
                    }
                } else {
                    pos_context_unknown |= matches!(mode, M::Positional | M::Complete);
                    named_context_unknown |= matches!(mode, M::Labeled | M::Complete);
                }
                if let (Some(source_type), Some(admission)) = (typed.knowledge.ty(), admission) {
                    contributions.push(crate::checker::analysis::TupleConstructionContribution::Expand {
                        source_range: *range,
                        mode: *mode,
                        value_expression: typed.expression_id.expect("checked Tuple expansion has expression identity"),
                        source_type,
                        admission,
                    });
                }
                operands.push(typed);
            }
        }
    }
    let knowledge =
        crate::types::evidence::compose_required_knowledge(operands.iter().map(|operand| operand.knowledge.clone()), EvidenceOrigin::Syntax, |_| {
            if failed {
                return Err(UnknownReason::SuppressedByInvalidCause);
            }
            if unresolved_shape {
                return Err(UnknownReason::InferenceBlocked);
            }
            if bottom {
                return Ok(ctx.store.never());
            }
            if pos.tail.iter().chain(&named.tail).any(|&ty| !ctx.store.is_proper_type(ty)) {
                owned_cause = owned_cause.or(ctx.emit_diagnostic(SemanticDiagnostic::error_in(
                    ctx.current_module.clone(),
                    DiagnosticCode::TupleInvalidConstruction,
                    "Tuple remainder payload must have kind Type",
                    tup.range,
                )));
                return Err(UnknownReason::SuppressedByInvalidCause);
            }
            let pt = pos.finish(ctx.store);
            let lt = named.finish(ctx.store);
            pos.fixed.extend(named.fixed);
            match ctx.store.try_open_tuple(pos.fixed.into_boxed_slice(), pt, lt) {
                Ok(ty) => Ok(ty),
                Err(error) => {
                    owned_cause = owned_cause.or(ctx.emit_diagnostic(SemanticDiagnostic::error_in(
                        ctx.current_module.clone(),
                        DiagnosticCode::TupleInvalidConstruction,
                        error.to_string(),
                        tup.range,
                    )));
                    Err(UnknownReason::SuppressedByInvalidCause)
                }
            }
        });
    let mut result = TypedExpression::new(match knowledge {
        TypeKnowledge::Known(_) => knowledge.with_range(tup.range),
        other => other,
    });
    crate::checker::composition::propagate_required_dependencies(&mut result, &operands);
    if let Some(cause) = owned_cause {
        result.invalidate(cause);
    }
    result.local_type = localize_composite_result(ctx, &result.knowledge, &operands);
    if !failed && !unresolved_shape && !bottom && matches!(result.causal_invalidity, CausalInvalidity::Clean) && contributions.len() == tup.entries.len() {
        ctx.stage_tuple_construction(
            crate::checker::analysis::TupleConstructionResolution {
                source_expression: construction_expression,
                source_range: tup.range,
                result_type: result.knowledge.ty(),
                contributions: contributions.into_boxed_slice(),
            },
            result.publication_dependencies.clone(),
        );
    }
    result
}

fn product_label_name(label: &ProductLabel) -> Option<Box<str>> {
    match label {
        ProductLabel::Static { symbol, .. } => telos_ast::selector::exact_symbol_spelling(symbol).ok().map(String::into_boxed_str),
        _ => None,
    }
}

fn expected_tuple_tail_component(expected: &ExpectedType, store: &TypeStore, prefix: usize, labeled: bool) -> ExpectedType {
    if let ExpectedType::Inference {
        context,
        term: crate::checker::inference::InferenceTerm::Tuple(shape),
        origin,
    } = expected
    {
        let fixed_count = shape.iter().filter(|element| element.label.is_some() == labeled).count();
        let tail = if labeled { &shape.labeled_remainder } else { &shape.positional_remainder };
        return if prefix >= fixed_count {
            tail.term()
                .map(|term| ExpectedType::inference_from(*context, term.clone(), *origin))
                .unwrap_or(ExpectedType::None)
        } else {
            ExpectedType::None
        };
    }
    let ExpectedType::Proper { ty, origin } = expected else {
        return ExpectedType::None;
    };
    let Some(shape) = store.tuple_shape(*ty) else { return ExpectedType::None };
    let (fixed, tail) = if labeled {
        (shape.labeled_fixed, shape.labeled_tail)
    } else {
        (shape.positional_fixed, shape.positional_tail)
    };
    if prefix >= fixed.len()
        && let crate::types::store::AnonymousTupleRemainder::Typed(ty) = tail
    {
        return ExpectedType::proper_from(ty, *origin);
    }
    ExpectedType::None
}

fn expected_tuple_component(expected: &ExpectedType, store: &TypeStore, index: usize, label: Option<&str>, open: bool) -> ExpectedType {
    // A fixed expectation is safe only at its lane-relative coordinate.
    // Once the source prefix is open, never guess a subsequent coordinate.
    if open {
        return expected_tuple_tail_component(expected, store, index, label.is_some());
    }
    match expected {
        ExpectedType::Proper { ty, origin } => {
            let Some(shape) = store.tuple_shape(*ty) else { return ExpectedType::None };
            let (lane, tail) = if label.is_some() {
                (shape.labeled_fixed, shape.labeled_tail)
            } else {
                (shape.positional_fixed, shape.positional_tail)
            };
            if let Some(element) = lane.get(index) {
                if element.label.as_deref() == label {
                    return ExpectedType::proper_from(element.ty, *origin);
                }
                return ExpectedType::None;
            }
            match tail {
                crate::types::store::AnonymousTupleRemainder::Typed(ty) => ExpectedType::proper_from(ty, *origin),
                _ => ExpectedType::None,
            }
        }
        ExpectedType::Inference {
            context,
            term: crate::checker::inference::InferenceTerm::Tuple(elements),
            origin,
        } => {
            if let Some(element) = elements.iter().filter(|element| element.label.is_some() == label.is_some()).nth(index) {
                return if element.label.as_deref() == label {
                    ExpectedType::inference_from(*context, element.term.clone(), *origin)
                } else {
                    ExpectedType::None
                };
            }
            expected_tuple_tail_component(expected, store, index, label.is_some())
        }
        _ => ExpectedType::None,
    }
}

fn expected_record_field(ctx: &mut CheckingContext<'_>, expected: &ExpectedType, key: &crate::field_key::FieldKey) -> ExpectedType {
    if let Some(expected_ty) = expected.ty() {
        let expected_knowledge = match expected.origin() {
            Some(ExpectationOrigin::ExplicitCheck) => TypeKnowledge::established(expected_ty, EvidenceOrigin::ContextualDerivation),
            _ => TypeKnowledge::assumed(expected_ty, EvidenceOrigin::ContextualDerivation),
        };
        let store = &mut *ctx.store;
        let hierarchy = &ctx.hierarchy;
        let field = ctx.control.relation(|budget, cancellation| {
            crate::checker::composition::lookup_record_field(store, hierarchy, &expected_knowledge, key, budget, cancellation)
        });
        if let Ok(field) = field {
            if let Some(field_ty) = field.ty() {
                return ExpectedType::proper_from(field_ty, expected.origin().unwrap_or(ExpectationOrigin::ProductComponent));
            }
        }
    }

    if let ExpectedType::Inference {
        context,
        term: crate::checker::inference::InferenceTerm::Record(record),
        origin,
    } = expected
    {
        if let Some(field) = record.fields.iter().find(|field| &field.key == key) {
            return ExpectedType::inference_from(*context, field.term.clone(), *origin);
        }
    }

    ExpectedType::None
}

#[derive(Clone, Debug)]
enum RecordLiteralShapeFailure {
    DuplicateField {
        field: crate::field_key::FieldKey,
        range: SourceRange,
    },
    MapSpreadSource {
        range: SourceRange,
    },
    OpenTailConflict {
        range: SourceRange,
    },
    TailKindMismatch {
        parameter: TypeParameterId,
        range: SourceRange,
    },
    LacksUnproven {
        parameter: TypeParameterId,
        field: crate::field_key::FieldKey,
        range: SourceRange,
    },
}

fn record_extension_lacks_is_proven(
    ctx: &CheckingContext<'_>,
    expected: &ExpectedType,
    parameter: TypeParameterId,
    field: &crate::field_key::FieldKey,
) -> bool {
    if ctx.stable_record_row_lacks(parameter, field) {
        return true;
    }
    let Some(expected_ty) = expected.ty() else {
        return false;
    };
    let TypeData::Record(row_id) = ctx.store.get(expected_ty) else {
        return false;
    };
    let row = ctx.store.record_row(*row_id);
    row.tail == RecordRowTail::Parameter(parameter) && row.fields.iter().any(|candidate| candidate.key == *field)
}

fn merge_anonymous_record_tails(
    store: &mut crate::types::store::TypeStore,
    left: crate::types::row::AnonymousRecordRemainder,
    right: crate::types::row::AnonymousRecordRemainder,
) -> crate::types::row::AnonymousRecordRemainder {
    use crate::types::row::AnonymousRecordRemainder::{Typed, Unconstrained};

    let key_type = store.union(&[left.key_type(), right.key_type()]);
    match (left, right) {
        (Typed { value_type: left_value, .. }, Typed { value_type: right_value, .. }) => Typed {
            key_type,
            value_type: store.union(&[left_value, right_value]),
        },
        (Unconstrained { .. }, _) | (_, Unconstrained { .. }) => Unconstrained { key_type },
    }
}

fn merge_record_literal_tails(store: &mut crate::types::store::TypeStore, left: RecordRowTail, right: RecordRowTail) -> Option<RecordRowTail> {
    match (left, right) {
        (left, RecordRowTail::Closed) | (RecordRowTail::Closed, left) => Some(left),
        (left, right) if left == right => Some(left),
        (RecordRowTail::Anonymous(left), RecordRowTail::Anonymous(right)) => Some(RecordRowTail::Anonymous(merge_anonymous_record_tails(store, left, right))),
        _ => None,
    }
}

fn emit_record_literal_shape_failure(ctx: &mut CheckingContext<'_>, failure: RecordLiteralShapeFailure, result: &mut TypedExpression) {
    let (code, message, range) = match failure {
        RecordLiteralShapeFailure::DuplicateField { field, range } => (
            DiagnosticCode::RecordDuplicateField,
            format!("duplicate field `{field}` in record literal"),
            range,
        ),
        RecordLiteralShapeFailure::MapSpreadSource { range } => (
            DiagnosticCode::RecordSpreadSourceUnsupported,
            "Record spread requires a statically known RecordFields shape; Map has a runtime-dependent key set".into(),
            range,
        ),
        RecordLiteralShapeFailure::OpenTailConflict { range } => (
            DiagnosticCode::RecordRowInferenceConflict,
            "record literal cannot merge different open row tails".into(),
            range,
        ),
        RecordLiteralShapeFailure::TailKindMismatch { parameter, range } => (
            DiagnosticCode::RecordRowTailKindMismatch,
            format!("record row tail parameter `{}` has the wrong kind", ctx.store.type_parameter(parameter).name),
            range,
        ),
        RecordLiteralShapeFailure::LacksUnproven { parameter, field, range } => (
            DiagnosticCode::RecordRowLacksUnproven,
            format!(
                "cannot extend this open Record with `{field}` because row `{}` is not known to exclude that field",
                ctx.store.type_parameter(parameter).name
            ),
            range,
        ),
    };
    if let Some(cause) = ctx.emit_diagnostic(SemanticDiagnostic::error_in(ctx.current_module.clone(), code, message, range)) {
        result.invalidate(cause);
    }
}

fn emit_record_literal_formation_failure(ctx: &mut CheckingContext<'_>, error: RecordRowFormationError, range: SourceRange, result: &mut TypedExpression) {
    match error {
        RecordRowFormationError::DuplicateField(field) => {
            emit_record_literal_shape_failure(ctx, RecordLiteralShapeFailure::DuplicateField { field, range }, result)
        }
        RecordRowFormationError::TailParameterWrongKind { parameter, .. } => {
            emit_record_literal_shape_failure(ctx, RecordLiteralShapeFailure::TailKindMismatch { parameter, range }, result)
        }
        RecordRowFormationError::TailParameterMissing(_) => record_record_literal_internal_failure(
            ctx,
            "record literal could not be materialized because its row contract is invalid",
            "record literal row tail referred to a missing canonical parameter".into(),
            range,
            result,
        ),
        RecordRowFormationError::FieldNotProperType { field, .. } => record_record_literal_internal_failure(
            ctx,
            "record literal contains an invalid field type after inference",
            format!("record literal field `{field}` was not a proper type"),
            range,
            result,
        ),
        RecordRowFormationError::TailKeyDomainInvalid(ty) | RecordRowFormationError::TailValueNotProperType(ty) => record_record_literal_internal_failure(
            ctx,
            "record literal contains an invalid Record tail after inference",
            format!("record literal tail type `{}` was not a proper type", ctx.store.format_type(ty)),
            range,
            result,
        ),
    }
}

fn record_record_literal_internal_failure(
    ctx: &mut CheckingContext<'_>,
    safe_message: &'static str,
    details: String,
    range: SourceRange,
    result: &mut TypedExpression,
) {
    let incident = ctx.record_internal_incident(
        crate::checker::incident::InternalSemanticIncidentKind::InferenceInvariantViolation,
        crate::checker::incident::InternalSemanticIncidentDetails::Message {
            message: details.into_boxed_str(),
        },
        Some(range),
    );
    ctx.diagnostics.push(SemanticDiagnostic::error_in(
        ctx.current_module.clone(),
        DiagnosticCode::AnalysisInternalFailure,
        safe_message,
        range,
    ));
    result.status = AnalysisStatus::InternalFailure(incident);
}

fn synthesize_record_literal(ctx: &mut CheckingContext<'_>, rec: &telos_ast::ast::RecordLiteralExpr, expected: &ExpectedType) -> TypedExpression {
    let mut names: Vec<crate::field_key::FieldKey> = Vec::new();
    let mut knowledge = Vec::new();
    let mut dynamic_key_knowledge = Vec::new();
    let mut dynamic_value_knowledge = Vec::new();
    let mut dynamic_key_ranges = Vec::new();
    let mut operands = Vec::new();
    let mut open_tail = None;
    let mut shape_failure = None;
    let mut dynamic_tail_unresolved = false;
    for entry in &rec.entries {
        match entry {
            RecordLiteralEntry::Field(f) => {
                let (key, dynamic_key) = match &f.label {
                    ProductLabel::Static { .. } => (product_label_name(&f.label).map(crate::field_key::FieldKey::symbol), false),
                    ProductLabel::Computed { expr, range } => {
                        let mut key_typed = analyze_expression(ctx, expr, &ExpectedType::None);
                        if let Some(key) = crate::types::annotation::literal_record_field_key(expr) {
                            operands.push(key_typed);
                            (Some(key), false)
                        } else {
                            let key_domain = ctx.store.field_key_type_from_core();
                            let application = ctx.apply_knowledge_against_type(
                                &key_typed.knowledge,
                                key_domain,
                                DiagnosticCode::RecordInvalidFieldKey,
                                "computed Record key must have a type within FieldKey",
                                *range,
                            );
                            let is_dynamic_key = application.outcome.is_proven() && key_typed.knowledge.ty().is_some();
                            if !is_dynamic_key {
                                dynamic_tail_unresolved = true;
                            }
                            apply_relation_application_to_typed(&mut key_typed, &application);
                            dynamic_key_knowledge.push(key_typed.knowledge.clone());
                            dynamic_key_ranges.push(*range);
                            operands.push(key_typed);
                            (None, is_dynamic_key)
                        }
                    }
                };

                if let Some(key) = key {
                    let field_expected = expected_record_field(ctx, expected, &key);
                    let typed = analyze_contextual_expression(ctx, &f.value, &field_expected);
                    if names.iter().any(|existing| existing == &key) {
                        shape_failure = Some(RecordLiteralShapeFailure::DuplicateField {
                            field: key.clone(),
                            range: f.range,
                        });
                    } else {
                        if let Some(RecordRowTail::Parameter(parameter)) = open_tail {
                            if !record_extension_lacks_is_proven(ctx, expected, parameter, &key) {
                                shape_failure.get_or_insert(RecordLiteralShapeFailure::LacksUnproven {
                                    parameter,
                                    field: key.clone(),
                                    range: f.range,
                                });
                            }
                        }
                        names.push(key);
                        knowledge.push(super::typed_expr::widen_fresh_exact_case_knowledge(
                            ctx.store,
                            &typed.knowledge,
                            typed.fresh_exact_case,
                            &field_expected,
                        ));
                    }
                    operands.push(typed);
                } else if dynamic_key {
                    let typed = analyze_expression(ctx, &f.value, &ExpectedType::None);
                    dynamic_value_knowledge.push(super::typed_expr::widen_fresh_exact_case_knowledge(
                        ctx.store,
                        &typed.knowledge,
                        typed.fresh_exact_case,
                        &ExpectedType::None,
                    ));
                    operands.push(typed);
                } else {
                    dynamic_tail_unresolved = true;
                    let typed = analyze_expression(ctx, &f.value, &ExpectedType::None);
                    operands.push(typed);
                }
            }
            RecordLiteralEntry::Expansion { expr, range } => {
                let typed = analyze_expression(ctx, expr, &ExpectedType::None);
                let strict_duplicate_check = typed.knowledge.ty().is_some_and(|ty| matches!(ctx.store.get(ty), TypeData::Record(_)));
                let map_source = typed
                    .knowledge
                    .ty()
                    .is_some_and(|ty| ctx.store.nominal_origin_declaration(ty) == Some(&ctx.core_ids.map));
                if map_source {
                    shape_failure.get_or_insert(RecordLiteralShapeFailure::MapSpreadSource { range: *range });
                }
                let projection = if map_source {
                    Err(TypeKnowledge::Unknown(UnknownReason::UncheckedExpression))
                } else {
                    crate::checker::composition::project_record_shape(ctx.store, &typed.knowledge)
                };
                match projection {
                    Ok(projection) => {
                        if let Some(existing_tail) = open_tail {
                            if existing_tail != projection.tail && projection.tail != RecordRowTail::Closed {
                                match merge_record_literal_tails(ctx.store, existing_tail, projection.tail) {
                                    Some(merged) => open_tail = Some(merged),
                                    None => {
                                        shape_failure.get_or_insert(RecordLiteralShapeFailure::OpenTailConflict { range: *range });
                                    }
                                }
                            }
                        } else if projection.tail != RecordRowTail::Closed {
                            open_tail = Some(projection.tail);
                        }
                        if let RecordRowTail::Parameter(parameter) = projection.tail {
                            for existing in &names {
                                if strict_duplicate_check && projection.fields.iter().any(|(name, _)| name == existing) {
                                    shape_failure.get_or_insert(RecordLiteralShapeFailure::DuplicateField {
                                        field: existing.clone(),
                                        range: *range,
                                    });
                                } else if !record_extension_lacks_is_proven(ctx, expected, parameter, existing) {
                                    shape_failure.get_or_insert(RecordLiteralShapeFailure::LacksUnproven {
                                        parameter,
                                        field: existing.clone(),
                                        range: *range,
                                    });
                                }
                            }
                        }
                        for (name, field_knowledge) in projection.fields {
                            if names.iter().any(|existing| existing == &name) {
                                if !strict_duplicate_check {
                                    continue;
                                }
                                shape_failure.get_or_insert(RecordLiteralShapeFailure::DuplicateField {
                                    field: name.clone(),
                                    range: *range,
                                });
                                continue;
                            }
                            names.push(name);
                            knowledge.push(field_knowledge);
                        }
                    }
                    Err(blocker) => {
                        knowledge.push(blocker);
                    }
                }
                operands.push(typed);
            }
        }
    }

    let mut formation_failure = None;
    let knowledge = if shape_failure.is_some() || dynamic_tail_unresolved {
        TypeKnowledge::Unknown(UnknownReason::UncheckedExpression)
    } else {
        let fixed_count = names.len();
        let dynamic_key_count = dynamic_key_knowledge.len();
        let dynamic_value_count = dynamic_value_knowledge.len();
        let all_knowledge = knowledge
            .into_iter()
            .chain(dynamic_key_knowledge)
            .chain(dynamic_value_knowledge)
            .collect::<Vec<_>>();
        crate::types::evidence::compose_required_knowledge(all_knowledge, EvidenceOrigin::Syntax, |types| {
            let key_end = fixed_count + dynamic_key_count;
            if types.len() != key_end + dynamic_value_count {
                return Err(UnknownReason::UncheckedExpression);
            }
            let fields = names
                .iter()
                .cloned()
                .zip(types[..fixed_count].iter().copied())
                .map(|(key, ty)| RecordTypeField {
                    key,
                    ty,
                    presence: crate::types::row::StructuralMemberPresence::Required,
                })
                .collect::<Vec<_>>();
            let mut tail = open_tail.unwrap_or(RecordRowTail::Closed);
            if dynamic_key_count > 0 {
                let dynamic_key_type = ctx.store.union(&types[fixed_count..key_end]);
                let dynamic_value_type = ctx.store.union(&types[key_end..]);
                let dynamic_tail = RecordRowTail::Anonymous(crate::types::row::AnonymousRecordRemainder::Typed {
                    key_type: dynamic_key_type,
                    value_type: dynamic_value_type,
                });
                let range = dynamic_key_ranges.first().copied().unwrap_or(rec.range);
                let Some(merged_tail) = merge_record_literal_tails(ctx.store, tail, dynamic_tail) else {
                    shape_failure.get_or_insert(RecordLiteralShapeFailure::OpenTailConflict { range });
                    return Err(UnknownReason::UncheckedExpression);
                };
                tail = merged_tail;
            }
            match ctx.store.record_row_type_checked(fields, tail) {
                Ok(ty) => Ok(ty),
                Err(error) => {
                    formation_failure = Some(error);
                    Err(UnknownReason::UncheckedExpression)
                }
            }
        })
    };
    let mut result = TypedExpression::new(match knowledge {
        TypeKnowledge::Known(_) => knowledge.with_range(rec.range),
        other => other,
    });
    if let Some(failure) = shape_failure {
        emit_record_literal_shape_failure(ctx, failure, &mut result);
    } else if let Some(error) = formation_failure {
        emit_record_literal_formation_failure(ctx, error, rec.range, &mut result);
    }
    crate::checker::composition::propagate_required_dependencies(&mut result, &operands);
    result.local_type = localize_composite_result(ctx, &result.knowledge, &operands);
    result
}

// ---------------------------------------------------------------------------
// Message Send and Invocation Synthesis (E5)
// ---------------------------------------------------------------------------

fn apply_relation_application_to_typed(typed: &mut TypedExpression, application: &super::context::RelationApplication) {
    if let Some(status) = &application.status {
        match status {
            AnalysisStatus::Invalid(cause) => typed.invalidate(*cause),
            other => typed.status = other.clone(),
        }
    }
    typed.debug_assert_coherent();
}

fn captured_family_target(denotation: Option<&SemanticDenotation>, operation: &FamilyOperationShape) -> Option<InvocationTargetId> {
    match denotation {
        Some(SemanticDenotation::AssociatedValue(assoc)) => match &**assoc {
            AssociatedValueDenotation::Family { members, .. } => members
                .iter()
                .find(|member| &member.operation == operation)
                .and_then(|member| member.target.clone()),
            AssociatedValueDenotation::Exact { .. } => None,
        },
        Some(SemanticDenotation::BehavioralFamily(family)) => family
            .members
            .iter()
            .find(|member| &member.operation == operation)
            .map(|member| member.target.clone()),
        _ => None,
    }
}

fn family_callable_application_target(
    ctx: &mut CheckingContext<'_>,
    callable_type: TypeId,
    denotation: Option<&SemanticDenotation>,
    authority: EvidenceStatus,
    operation: &FamilyOperationShape,
    range: SourceRange,
) -> Option<CallableApplicationTarget> {
    // Behavioral Families are capabilities acquired earlier. Their captured
    // invocation target is provenance, not permission to redo source-level
    // lookup against the hidden receiver in the consumer's context. Recovering
    // the declaration contract by the already-acquired CallableId is not a new
    // dispatch search: it preserves method-owned binders and constraints that
    // the legacy structural callable projection cannot encode.
    let target = captured_family_target(denotation, operation);
    if let Some(SemanticDenotation::BehavioralFamily(behavioral)) = denotation
        && let Some(member) = behavioral.members.iter().find(|member| &member.operation == operation)
        && member.conditional.is_none()
        && let InvocationTargetId::Behavioral(callable) = &member.target
        && let Some(semantic_signature) = ctx.resolve_callable_signature(callable).cloned()
    {
        let signature = crate::checker::declaration_signature::project_semantic_signature(&semantic_signature);
        let specialization_receiver = behavioral
            .receiver_application
            .filter(|receiver| matches!(ctx.store.get(*receiver), TypeData::Applied { .. } | TypeData::ExactCase { .. }))
            .unwrap_or(behavioral.receiver_type);
        let unspecialized_return = signature.return_type.clone();
        if let Some(declaring_owner) = callable.try_declaration_owner().cloned() {
            if let Ok((signature, specialization)) = ctx.specialize_dispatch_signature(specialization_receiver, &declaring_owner, signature.clone()) {
                let mut application_target = CallableApplicationTarget::exact(callable.clone(), signature);
                application_target.specialization = Some(crate::dispatch::DispatchSignatureSpecialization {
                    receiver: specialization_receiver,
                    declaring_owner,
                    environment: specialization.environment,
                    path: specialization.path,
                    unspecialized_return,
                    receiver_parameters_unsaturated: specialization.receiver_parameters_unsaturated,
                });
                return Some(specialize_class_side_target(ctx, application_target, behavioral.receiver_application));
            }
            if signature.generics.is_some() {
                let mut trait_signature = signature;
                let specialize = |ctx: &mut CheckingContext<'_>, ty| ctx.specialize_self_type(specialization_receiver, ty);
                for parameter in &mut trait_signature.parameters {
                    ctx.specialize_parameter_with(parameter, &specialize);
                }
                trait_signature.return_type = trait_signature.return_type.map_type(|ty| ctx.specialize_self_type(specialization_receiver, ty));
                let application_target = CallableApplicationTarget::exact(callable.clone(), trait_signature);
                return Some(specialize_class_side_target(ctx, application_target, behavioral.receiver_application));
            }
        } else if callable.conformance_owner().is_some() && signature.generics.is_some() {
            let mut conformance_signature = signature;
            let specialize = |ctx: &mut CheckingContext<'_>, ty| ctx.specialize_self_type(specialization_receiver, ty);
            for parameter in &mut conformance_signature.parameters {
                ctx.specialize_parameter_with(parameter, &specialize);
            }
            conformance_signature.return_type = conformance_signature
                .return_type
                .map_type(|ty| ctx.specialize_self_type(specialization_receiver, ty));
            let application_target = CallableApplicationTarget::exact(callable.clone(), conformance_signature);
            return Some(specialize_class_side_target(ctx, application_target, behavioral.receiver_application));
        }
    }
    if let Some(SemanticDenotation::AssociatedValue(assoc)) = denotation {
        match &**assoc {
            AssociatedValueDenotation::Family {
                owner_form,
                lookup_owner,
                members,
                ..
            } => {
                let target_id = target.as_ref()?;
                if !matches!(target_id, InvocationTargetId::VariantConstructor(_) | InvocationTargetId::DataConstructor(_)) {
                    return None;
                }
                let (actual_owner, supplied_arguments) = ctx.store.applied_nominal_static_parts(*owner_form)?;
                if actual_owner != *lookup_owner {
                    return None;
                }
                let member = members.iter().find(|member| &member.operation == operation)?;
                let owner = AssociatedOwnerResolution {
                    owner_form: *owner_form,
                    lookup_owner: lookup_owner.clone(),
                    supplied_arguments,
                    residual_kind: ctx.store.kind_of(*owner_form),
                };
                let recovered = associated_constructor_application_target(ctx, &owner, &member.member, range)?;
                if recovered.target.as_ref() != target.as_ref() {
                    return None;
                }
                return Some(recovered);
            }
            AssociatedValueDenotation::Exact { .. } => return None,
        }
    }

    let mut application_target = callable_value_target(ctx.store, callable_type, authority)?;
    // The conditional Family captured its receiver and evidence at acquisition.
    // Retain target provenance for Family selection, but apply the specialized
    // callable value without generating another direct call environment.
    if let Some(SemanticDenotation::BehavioralFamily(behavioral)) = denotation
        && let Some(member) = behavioral.members.iter().find(|member| &member.operation == operation)
        && let Some(selection) = &member.conditional
    {
        if !matches!(&member.target, InvocationTargetId::Behavioral(id) if id == &selection.callable) {
            return None;
        }
        application_target.target = target;
        return Some(application_target);
    }
    if let Some(target) = target {
        application_target.target = Some(target.clone());
        application_target.authority = CallTargetAuthority::ExactDispatch;
        application_target.callable = match target {
            InvocationTargetId::Behavioral(callable) => Some(callable.clone()),
            InvocationTargetId::VariantConstructor(_) | InvocationTargetId::DataConstructor(_) | InvocationTargetId::DataComponent(_) => None,
        };
    }
    Some(application_target)
}

fn associated_constructor_application_target(
    ctx: &mut CheckingContext<'_>,
    owner: &AssociatedOwnerResolution,
    member_id: &AssociatedMemberId,
    range: SourceRange,
) -> Option<CallableApplicationTarget> {
    match member_id {
        AssociatedMemberId::Variant(variant) => {
            let variant_info = ctx.variant_info(variant).cloned()?;
            let constructor = variant_info.constructor.clone()?;

            // Reuse associated specialization as the canonical validation path for
            // GADT equalities and incomplete constructor payload declarations.
            specialize_associated_member(ctx, owner, member_id, range).ok()?;

            let environment =
                crate::types::specialization::specialize_receiver_to_owner(ctx.store, &ctx.hierarchy, owner.owner_form, &owner.lookup_owner, &ctx.control)
                    .ok()?
                    .environment;

            let mut fixed_generics = Vec::with_capacity(owner.supplied_arguments.len());
            for (index, &argument) in owner.supplied_arguments.iter().enumerate() {
                if let Some(parameter) = ctx.store.find_type_parameter_id(
                    &crate::types::parameter::TypeParameterOwner::Declaration(owner.lookup_owner.clone()),
                    index as u32,
                ) {
                    if let crate::types::store::StaticArgument::Term(argument) = argument {
                        fixed_generics.push((parameter, argument));
                    }
                }
            }

            let parameters = constructor
                .parameters
                .iter()
                .map(|parameter| {
                    let knowledge = constructor_parameter_knowledge(ctx.store, &parameter.declared_type, &environment)?;
                    let mut callable_parameter = crate::dispatch::CallableParameter::new(parameter.local_name.to_string(), knowledge);
                    if let Some(label) = &parameter.external_label {
                        callable_parameter = callable_parameter.with_label(label.to_string());
                    }
                    Some(callable_parameter)
                })
                .collect::<Option<Vec<_>>>()?;
            let result_type = TypeView::new(constructor.exact_case_template, environment).materialize(ctx.store);
            let selector = variant.selector.clone();
            let mut signature = CallableSignature::new(
                selector,
                parameters,
                TypeKnowledge::established(result_type, EvidenceOrigin::ConstructorSemantics),
            );
            if let Some(local_signature) = constructor.generic_signature.clone() {
                signature = signature.with_generics(local_signature);
            }
            let mut target = CallableApplicationTarget::variant_constructor(variant.clone(), signature);
            if let Some(enum_signature) = ctx.enum_info(&owner.lookup_owner).and_then(|info| info.generic_signature.clone()) {
                let mut enum_signature = enum_signature;
                let mut constraints = enum_signature.constraints.to_vec();
                constraints.extend(variant_info.case_environment.equalities.iter().cloned());
                enum_signature.constraints = constraints.into_boxed_slice();
                target = target.with_declaration_generics(enum_signature);
            }

            Some(target.with_fixed_generics(fixed_generics))
        }
        AssociatedMemberId::DataConstructor(dc) => {
            let data_info = ctx.data_info(&dc.owner).cloned()?;
            let constructor = &data_info.constructor;

            let environment =
                crate::types::specialization::specialize_receiver_to_owner(ctx.store, &ctx.hierarchy, owner.owner_form, &owner.lookup_owner, &ctx.control)
                    .ok()?
                    .environment;

            let mut fixed_generics = Vec::with_capacity(owner.supplied_arguments.len());
            for (index, &argument) in owner.supplied_arguments.iter().enumerate() {
                if let Some(parameter) = ctx.store.find_type_parameter_id(
                    &crate::types::parameter::TypeParameterOwner::Declaration(owner.lookup_owner.clone()),
                    index as u32,
                ) {
                    if let crate::types::store::StaticArgument::Term(argument) = argument {
                        fixed_generics.push((parameter, argument));
                    }
                }
            }

            let parameters = constructor
                .parameters
                .iter()
                .map(|parameter| {
                    let knowledge = constructor_parameter_knowledge(ctx.store, &parameter.declared_type, &environment)?;
                    let mut callable_parameter = crate::dispatch::CallableParameter::new(parameter.local_name.to_string(), knowledge);
                    if let Some(label) = &parameter.external_label {
                        callable_parameter = callable_parameter.with_label(label.to_string());
                    }
                    Some(callable_parameter)
                })
                .collect::<Option<Vec<_>>>()?;

            let result_type = TypeView::new(constructor.result_type_template, environment).materialize(ctx.store);
            let selector = data_info.constructor_selector().ok()?;
            let signature = CallableSignature::new(
                selector,
                parameters,
                TypeKnowledge::established(result_type, EvidenceOrigin::ConstructorSemantics),
            );
            let mut target = CallableApplicationTarget::data_constructor(dc.clone(), signature);
            if let Some(generic_sig) = data_info.generic_signature.clone() {
                target = target.with_declaration_generics(generic_sig);
            }
            Some(target.with_fixed_generics(fixed_generics))
        }
        AssociatedMemberId::DataComponent(_) | AssociatedMemberId::StaticDomain(_) | AssociatedMemberId::TypeMember(_) => None,
    }
}

/// Returns the type whose data components a property read on `receiver` may
/// use: `receiver` itself, or, for a type parameter, the unique nominal data
/// type that bounds it in the current generic evidence.
pub(super) fn data_component_receiver(ctx: &CheckingContext<'_>, receiver: TypeId) -> TypeId {
    use crate::types::parameter::{GenericConstraint, TypeTerm};
    if !matches!(ctx.store.get(receiver), TypeData::Parameter(_)) {
        return receiver;
    }
    let evidence = ctx.effective_generic_evidence();
    let bounds = evidence.constraints().iter().filter_map(|constraint| match constraint {
        GenericConstraint::Subtype {
            lower: TypeTerm::Canonical(lower),
            upper: TypeTerm::Canonical(upper),
        } if *lower == receiver => Some(*upper),
        _ => None,
    });
    let data_bounds = bounds
        .filter(|&upper| {
            ctx.store
                .nominal_origin_declaration(upper)
                .is_some_and(|declaration| ctx.data_info(declaration).is_some())
        })
        .collect::<Vec<_>>();
    match data_bounds.as_slice() {
        [bound] => *bound,
        _ => receiver,
    }
}

fn independent_callable_return_type(ctx: &CheckingContext<'_>, callable_type: TypeId) -> Option<TypeId> {
    let TypeData::Callable(callable) = ctx.store.get(callable_type) else {
        return None;
    };
    (!contains_any_type_parameter(ctx.store, callable.return_type)).then_some(callable.return_type)
}

/// Both invocation and capture must select from the same visible fragment.
/// Capture asks for a shape without publishing a second invocation site.
fn select_family_operation(
    ctx: &mut CheckingContext<'_>,
    family_type: TypeId,
    operation: &FamilyOperationShape,
) -> Option<(Selector, Vec<crate::types::row::SurfaceRouteArm>, bool)> {
    use crate::types::family::bound_family_fragment;
    bound_family_fragment(ctx.store, family_type).and_then(|fragment| {
        // Family<P> may carry an intrinsic protocol projection such as
        // `Q::Closed` directly in its nominal argument. Activation consumes
        // the normalized visible contract; it must not require callers to
        // have eagerly rewritten that projection when the Family was formed.
        let fragment = crate::checker::iteration::normalize_projection(ctx, fragment).type_id().unwrap_or(fragment);
        let TypeData::Surface(row) = ctx.store.get(fragment) else { return None };
        use crate::types::row::{EffectiveSurfaceRoute, SurfaceRowTail, specialize_declared_rest_arm};
        use telos_common::selector::SurfaceRestDomain;
        let row = ctx.store.surface_row(*row).clone();
        let mut selectors = row
            .entries
            .iter()
            .filter(|entry| entry.selector.kind == operation.kind && entry.selector.slots == operation.slots)
            .map(|entry| entry.selector.clone())
            .collect::<std::collections::BTreeSet<_>>();
        // The established Family activation law prefers explicit exact
        // entries. Only consult symbolic families when no exact operation
        // has that shape; optional exact entries cannot authorize fallback.
        if selectors.is_empty() {
            for entry in row.rest_entries.iter() {
                let SurfaceRestDomain::Declared(domain) = &entry.domain else {
                    continue;
                };
                let Ok(selector) = Selector::new(domain.fixed().base.clone(), operation.kind, operation.slots.clone()) else {
                    continue;
                };
                if domain.contains(&selector) {
                    selectors.insert(selector);
                }
            }
        }
        if selectors.len() != 1 {
            return None;
        }
        let selector = selectors.into_iter().next()?;
        match row.effective_route(&selector) {
            EffectiveSurfaceRoute::Exact(entry) if !entry.optional && !entry.arms.is_empty() => Some((selector, entry.arms.to_vec(), false)),
            EffectiveSurfaceRoute::Declared(entry)
                if row.tail == SurfaceRowTail::Closed && !entry.optional && !entry.arms.is_empty() && entry.arms.iter().all(|arm| arm.routable) =>
            {
                let arms = entry
                    .arms
                    .iter()
                    .map(|arm| specialize_declared_rest_arm(ctx.store, &entry.domain, *arm, &selector).ok())
                    .collect::<Option<Vec<_>>>()?;
                Some((selector, arms, true))
            }
            _ => None,
        }
    })
}

/// Activates a nominal Family<P> using only the visible fragment.
/// Selector bases remain in P, while the activation syntax supplies its kind
/// and slots. An open tail, an optional entry, or an ambiguous base does not
/// establish an additional typed operation.
fn synthesize_nominal_family_activation(
    ctx: &mut CheckingContext<'_>,
    family_type: TypeId,
    denotation: Option<&SemanticDenotation>,
    premise: &CallPremise,
    operation: FamilyOperationShape,
    arguments: &[super::call::ApplicationArgument<'_>],
    expected: &ExpectedType,
    range: SourceRange,
) -> TypedExpression {
    let selected = select_family_operation(ctx, family_type, &operation);
    let Some((selector, arms, specialized_rest)) = selected else {
        let result = analyze_unresolved_application(ctx, premise, arguments, UnresolvedApplicationReason::DispatchMissing);
        let mut typed: TypedExpression = result.into();
        if let Some(cause) = ctx.emit_diagnostic(SemanticDiagnostic::error_in(
            ctx.current_module.clone(),
            DiagnosticCode::CallShapeMismatch,
            "Family fragment does not prove a required exact operation for this activation",
            range,
        )) {
            typed.invalidate(cause);
        }
        return typed;
    };

    let authority = premise.knowledge.status().unwrap_or(EvidenceStatus::Assumed);
    if arms.len() > 1 {
        let Some(application_target) = structural_route_target(ctx, &selector, &arms, authority) else {
            return analyze_unresolved_application(ctx, premise, arguments, UnresolvedApplicationReason::DispatchMissing).into();
        };
        let result = apply_resolved_callable(ctx, &application_target, premise, arguments, expected, range);
        if let Some(expression) = ctx.current_expression_id() {
            let candidates = arms
                .iter()
                .map(|arm| FamilyApplicationCandidate {
                    operation: operation.clone(),
                    target: None,
                    callable_type: arm.signature,
                })
                .collect::<Vec<_>>()
                .into_boxed_slice();
            ctx.record_family_application(
                expression,
                FamilyApplicationResolution {
                    family_type,
                    kind: crate::checker::associated::FamilyApplicationKind::Behavioral,
                    selector: Some(selector.clone()),
                    selection: FamilyApplicationSelection::Dynamic {
                        candidates,
                        result_type: result.knowledge.ty(),
                    },
                },
            );
        }
        return result.into();
    }

    let callable_type = arms[0].signature;
    let Some(mut application_target) = family_callable_application_target(
        ctx,
        callable_type,
        if specialized_rest { None } else { denotation },
        authority,
        &operation,
        range,
    ) else {
        return analyze_unresolved_application(ctx, premise, arguments, UnresolvedApplicationReason::DispatchMissing).into();
    };

    // Provenance may be retained only when it names the selector proved by P.
    // Never recover a different selector by re-resolving the hidden receiver.
    let target = match application_target.target.clone() {
        Some(InvocationTargetId::Behavioral(callable)) if callable.selector == selector => Some(InvocationTargetId::Behavioral(callable)),
        Some(InvocationTargetId::Behavioral(_)) => {
            let Some(structural) = callable_value_target(ctx.store, callable_type, authority) else {
                return analyze_unresolved_application(ctx, premise, arguments, UnresolvedApplicationReason::DispatchMissing).into();
            };
            application_target = structural;
            None
        }
        other => other,
    };
    let result = apply_resolved_callable(ctx, &application_target, premise, arguments, expected, range);
    if let Some(result_type) = result.knowledge.ty().or_else(|| independent_callable_return_type(ctx, callable_type))
        && let Some(expression) = ctx.current_expression_id()
    {
        ctx.record_family_application(
            expression,
            FamilyApplicationResolution {
                family_type,
                kind: crate::checker::associated::FamilyApplicationKind::Behavioral,
                selector: Some(selector),
                selection: FamilyApplicationSelection::Static {
                    operation,
                    target,
                    callable_type,
                    result_type,
                },
            },
        );
    }
    result.into()
}

fn is_nominal_bound_family(store: &TypeStore, ty: TypeId) -> bool {
    crate::types::family::bound_family_fragment(store, ty).is_some()
}

fn is_family_activation_type(store: &TypeStore, ty: TypeId) -> bool {
    matches!(store.get(ty), TypeData::Family(_)) || is_nominal_bound_family(store, ty)
}

fn synthesize_family_getter_activation(
    ctx: &mut CheckingContext<'_>,
    family_type: TypeId,
    denotation: Option<&SemanticDenotation>,
    premise: &CallPremise,
    expected: &ExpectedType,
    range: SourceRange,
) -> Option<TypedExpression> {
    if is_nominal_bound_family(ctx.store, family_type) {
        return Some(synthesize_nominal_family_activation(
            ctx,
            family_type,
            denotation,
            premise,
            FamilyOperationShape::getter(),
            &[],
            expected,
            range,
        ));
    }
    let TypeData::Family(family_id) = ctx.store.get(family_type) else {
        return None;
    };
    let operation = FamilyOperationShape::getter();
    let member = ctx
        .store
        .get_family(*family_id)
        .members
        .iter()
        .find(|member| member.member_kind == FamilyMemberTypeKind::Value && member.operation == operation)?
        .clone();
    let family_kind = match denotation {
        Some(SemanticDenotation::BehavioralFamily(_)) => crate::checker::associated::FamilyApplicationKind::Behavioral,
        Some(SemanticDenotation::AssociatedValue(assoc)) if matches!(&**assoc, AssociatedValueDenotation::Family { .. }) => {
            crate::checker::associated::FamilyApplicationKind::Associated
        }
        _ => return None,
    };
    let target = captured_family_target(denotation, &operation);

    // Structural Family activation uses the contract captured at acquisition,
    // without looking up an operation on the hidden receiver again.
    let singleton_associated_getter = match denotation {
        Some(SemanticDenotation::BehavioralFamily(behavioral)) => {
            let captured = behavioral.members.iter().find(|member| member.operation == operation)?;
            if !matches!(&captured.target, InvocationTargetId::Behavioral(_)) {
                return None;
            }
            false
        }
        Some(SemanticDenotation::AssociatedValue(associated)) => {
            let AssociatedValueDenotation::Family { members, .. } = &**associated else {
                return None;
            };
            let captured = members.iter().find(|member| member.operation == operation)?;
            if captured.target.is_some() || !matches!(&captured.member, AssociatedMemberId::Variant(_)) {
                return None;
            }
            true
        }
        _ => return None,
    };
    // A Getter has no argument contract beyond its result. Reify that exact
    // structural callable from the Family member type rather than recovering
    // a declaration signature from the hidden receiver.
    let callable_type = ctx.store.callable(CallableType {
        parameters: Box::new([]),
        return_type: member.ty,
    });
    let authority = premise.knowledge.status().unwrap_or(EvidenceStatus::Assumed);
    let application_target = if singleton_associated_getter {
        callable_value_target(ctx.store, callable_type, authority)?
    } else {
        family_callable_application_target(ctx, callable_type, denotation, authority, &operation, range)?
    };
    let fallback_result_type = member.ty;
    let result = apply_resolved_callable(ctx, &application_target, premise, &[], expected, range);
    let result_type = result.knowledge.ty().unwrap_or(fallback_result_type);
    if let Some(expression) = ctx.current_expression_id() {
        ctx.record_family_application(
            expression,
            FamilyApplicationResolution {
                family_type,
                kind: family_kind,
                selector: target
                    .as_ref()
                    .and_then(|target| target.callable_id())
                    .map(|callable| callable.selector.clone()),
                selection: FamilyApplicationSelection::Static {
                    operation,
                    target,
                    callable_type,
                    result_type,
                },
            },
        );
    }
    Some(result.into())
}

fn synthesize_family_value_call(
    ctx: &mut CheckingContext<'_>,
    family_type: TypeId,
    denotation: Option<&SemanticDenotation>,
    premise: &CallPremise,
    arguments: &[super::call::ApplicationArgument<'_>],
    expected: &ExpectedType,
    range: SourceRange,
) -> TypedExpression {
    if is_nominal_bound_family(ctx.store, family_type) {
        return match static_call_shape(arguments) {
            StaticCallShape::Exact(slots) => synthesize_nominal_family_activation(
                ctx,
                family_type,
                denotation,
                premise,
                FamilyOperationShape::method(slots),
                arguments,
                expected,
                range,
            ),
            StaticCallShape::Dynamic(reason) => {
                analyze_unresolved_application(ctx, premise, arguments, UnresolvedApplicationReason::DynamicShape(reason)).into()
            }
        };
    }
    let TypeData::Family(family_id) = ctx.store.get(family_type) else {
        return analyze_unresolved_application(ctx, premise, arguments, UnresolvedApplicationReason::DispatchMissing).into();
    };
    let members = ctx.store.get_family(*family_id).members.to_vec();
    let family_kind = match denotation {
        Some(SemanticDenotation::AssociatedValue(assoc)) => match &**assoc {
            AssociatedValueDenotation::Family { .. } => Some(crate::checker::associated::FamilyApplicationKind::Associated),
            AssociatedValueDenotation::Exact { .. } => None,
        },
        Some(SemanticDenotation::BehavioralFamily(_)) => Some(crate::checker::associated::FamilyApplicationKind::Behavioral),
        _ => None,
    };

    match static_call_shape(arguments) {
        StaticCallShape::Exact(slots) => {
            let operation = FamilyOperationShape::method(slots);
            let Some(member) = members
                .iter()
                .find(|member| member.member_kind == FamilyMemberTypeKind::Callable && member.operation == operation)
            else {
                return analyze_unresolved_application(ctx, premise, arguments, UnresolvedApplicationReason::DispatchMissing).into();
            };

            let callable_type = member.ty;
            let authority = premise.knowledge.status().unwrap_or(EvidenceStatus::Assumed);
            let target = captured_family_target(denotation, &operation);
            let Some(application_target) = family_callable_application_target(ctx, callable_type, denotation, authority, &operation, range) else {
                return analyze_unresolved_application(ctx, premise, arguments, UnresolvedApplicationReason::DispatchMissing).into();
            };
            let fallback_result_type = independent_callable_return_type(ctx, callable_type);
            let result = apply_resolved_callable(ctx, &application_target, premise, arguments, expected, range);
            let Some(result_type) = result.knowledge.ty().or(fallback_result_type) else {
                return result.into();
            };
            if family_kind.is_some()
                && let Some(expression) = ctx.current_expression_id()
            {
                ctx.record_family_application(
                    expression,
                    FamilyApplicationResolution {
                        family_type,
                        kind: family_kind.expect("family denotation has an application kind"),
                        selector: target
                            .as_ref()
                            .and_then(|target| target.callable_id())
                            .map(|callable| callable.selector.clone()),
                        selection: FamilyApplicationSelection::Static {
                            operation,
                            target,
                            callable_type,
                            result_type,
                        },
                    },
                );
            }
            result.into()
        }
        StaticCallShape::Dynamic(reason) => {
            let candidates = members
                .iter()
                .filter(|member| member.member_kind == FamilyMemberTypeKind::Callable)
                .map(|member| FamilyApplicationCandidate {
                    operation: member.operation.clone(),
                    target: captured_family_target(denotation, &member.operation),
                    callable_type: member.ty,
                })
                .collect::<Vec<_>>()
                .into_boxed_slice();
            let result = analyze_unresolved_application(ctx, premise, arguments, UnresolvedApplicationReason::DynamicShape(reason));
            if family_kind.is_some()
                && let Some(expression) = ctx.current_expression_id()
            {
                ctx.record_family_application(
                    expression,
                    FamilyApplicationResolution {
                        family_type,
                        kind: family_kind.expect("family denotation has an application kind"),
                        selector: None,
                        selection: FamilyApplicationSelection::Dynamic { candidates, result_type: None },
                    },
                );
            }
            result.into()
        }
    }
}

/// Resolves a constructor-chain call from the canonical parent construction
/// products. Source constructor bodies run instance-side, while their public
/// factories and signatures are class-side; ordinary `super` dispatch cannot
/// reconstruct this paired identity safely.
fn synthesize_constructor_super_call(
    ctx: &mut CheckingContext<'_>,
    call: &MethodCallExpr,
    premise: &CallPremise,
    expected: &ExpectedType,
) -> Option<TypedExpression> {
    let is_primary_initializer_selection = call.method == "call" && call.method_range.is_none();
    let is_named_parent_initializer = !is_primary_initializer_selection
        && matches!(&call.object, Expr::SuperVar { .. })
        && ctx.constructor_parent_owner.as_ref().is_some_and(|parent| {
            ctx.constructor_initializations.is_some_and(|products| {
                products.iter().any(|(factory, _)| {
                    factory.owner == *parent && matches!(&factory.selector.base, telos_common::selector::SelectorBase::Named(n) if n.as_ref() == call.method)
                })
            })
        });
    if !(is_primary_initializer_selection || is_named_parent_initializer)
        || !matches!(&call.object, Expr::SuperVar { .. })
        || ctx.current_constructor_owner.is_none()
    {
        return None;
    }

    if !ctx.constructor_super_required {
        ctx.emit_diagnostic(SemanticDiagnostic::error_in(
            ctx.current_module.clone(),
            DiagnosticCode::ConstructorSuperInvalid,
            "direct parent declares no initializer; omit `super(...)`",
            call.range,
        ));
        return Some(TypedExpression::unknown(UnknownReason::UncheckedExpression));
    }

    if ctx.constructor_super_call_seen {
        ctx.emit_diagnostic(SemanticDiagnostic::error_in(
            ctx.current_module.clone(),
            DiagnosticCode::ConstructorSuperInvalid,
            "a subclass constructor may call its parent initializer only once",
            call.range,
        ));
        return Some(TypedExpression::unknown(UnknownReason::UncheckedExpression));
    }
    ctx.constructor_super_call_seen = true;
    if !ctx.constructor_super_prologue_allowed {
        ctx.emit_diagnostic(SemanticDiagnostic::error_in(
            ctx.current_module.clone(),
            DiagnosticCode::ConstructorSuperInvalid,
            "the parent initializer call must be the first statement in a subclass constructor",
            call.range,
        ));
        return Some(TypedExpression::unknown(UnknownReason::UncheckedExpression));
    }

    let Some(parent) = ctx.constructor_parent_owner.clone() else {
        return Some(TypedExpression::unknown(UnknownReason::UncheckedExpression));
    };
    let arguments = application_arguments(&call.args);
    let slots = match static_call_shape(&arguments) {
        StaticCallShape::Exact(slots) => slots,
        StaticCallShape::Dynamic(_) => {
            ctx.emit_diagnostic(SemanticDiagnostic::error_in(
                ctx.current_module.clone(),
                DiagnosticCode::ConstructorSuperInvalid,
                "parent constructor selection requires a statically known argument shape",
                call.range,
            ));
            return Some(TypedExpression::unknown(UnknownReason::UncheckedExpression));
        }
    };
    let Ok(selector) = telos_common::selector::Selector::method(&call.method, slots) else {
        ctx.emit_diagnostic(SemanticDiagnostic::error_in(
            ctx.current_module.clone(),
            DiagnosticCode::ConstructorSuperInvalid,
            "invalid parent constructor argument shape",
            call.range,
        ));
        return Some(TypedExpression::unknown(UnknownReason::UncheckedExpression));
    };
    let factory = crate::identity::CallableId::new(parent.clone(), selector, crate::identity::DispatchSide::Class);
    let Some(product) = ctx.constructor_initializations.and_then(|products| products.get(&factory)).cloned() else {
        ctx.emit_diagnostic(SemanticDiagnostic::error_in(
            ctx.current_module.clone(),
            DiagnosticCode::ConstructorSuperInvalid,
            "no direct-parent primary initializer matches this `super(...)` call",
            call.range,
        ));
        return Some(TypedExpression::unknown(UnknownReason::UncheckedExpression));
    };
    let Some(semantic_signature) = ctx.callable_signatures.and_then(|signatures| signatures.get(&factory)).cloned() else {
        ctx.emit_diagnostic(SemanticDiagnostic::error_in(
            ctx.current_module.clone(),
            DiagnosticCode::ConstructorSuperInvalid,
            "the selected parent constructor has no canonical factory signature",
            call.range,
        ));
        return Some(TypedExpression::unknown(UnknownReason::UncheckedExpression));
    };
    if semantic_signature.callable != product.factory || semantic_signature.owner != parent || !semantic_signature.is_constructor() {
        ctx.emit_diagnostic(SemanticDiagnostic::error_in(
            ctx.current_module.clone(),
            DiagnosticCode::ConstructorSuperInvalid,
            "the selected parent factory and initializer product are inconsistent",
            call.range,
        ));
        return Some(TypedExpression::unknown(UnknownReason::UncheckedExpression));
    }

    let mut target = exact_initializer_factory_target(ctx, &product, &semantic_signature);
    if !target.access_denied {
        ctx.constructor_super_initializer = Some(crate::checker::analysis::ConstructorSuperCallResolution {
            call_range: call.range,
            initializer: product.initializer,
        });
    }
    // The parent factory's declaration parameters come from the inheritance
    // edge. Only initializer-local parameters may be inferred from arguments.
    if let Some(receiver) = premise.knowledge.ty() {
        if let Some(parent_form) = crate::types::specialization::project_direct_supertype(ctx.store, &ctx.hierarchy, receiver)
            && let Some(fixed_generics) = primary_constructor_fixed_generics(ctx, &parent, parent_form)
        {
            target = target.with_fixed_generics(fixed_generics);
        }
        // The paired initializer returns the original child receiver.
        target.signature.return_type = target.signature.return_type.map_type(|_| receiver);
    }
    Some(apply_resolved_callable(ctx, &target, premise, &arguments, expected, call.range).into())
}

fn emit_missing_module_route(ctx: &mut CheckingContext<'_>, module: &ModuleId, selector: &Selector, range: SourceRange) {
    ctx.emit_diagnostic(SemanticDiagnostic::error_in(
        ctx.current_module.clone(),
        DiagnosticCode::ModuleExportMissing,
        format!("module `{module}` does not export route `{}`", selector.encode()),
        range,
    ));
}

/// Preserves the exact explicit generic syntax of `value.method<...>(...)`.
///
/// The selected callable owns interpretation because only its generic signature
/// determines whether a slot is a proper Type, a pack/row domain, a static
/// value, or an inference hole. The map key itself distinguishes explicit
/// `<>` from an omitted generic application.
fn record_explicit_method_type_arguments(ctx: &mut CheckingContext<'_>, call: &MethodCallExpr) {
    let Some(arguments) = call.type_arguments.as_ref() else {
        return;
    };
    ctx.explicit_method_type_arguments.insert(call.range, arguments.clone());
}

/// A single immutable closed Tuple binding supplies a complete argument
/// shape, including the fixed slots of a rest declaration. Preflight the
/// ordinary selector using the binding's current shape; only the checked
/// source read may authorize the projected component facts. Do not invent
/// child expression identities or traverse the expansion more than once.
fn apply_closed_tuple_binding_expansion(
    ctx: &mut CheckingContext<'_>,
    call: &MethodCallExpr,
    receiver: &TypedExpression,
    premise: &CallPremise,
    expected: &ExpectedType,
) -> Option<TypedExpression> {
    use telos_ast::ast::ExpansionMode;
    let [
        PackItem::Expand {
            expr,
            mode: ExpansionMode::Complete,
            range,
        },
    ] = call.args.as_slice()
    else {
        return None;
    };
    let Expr::Var { value, .. } = expr else { return None };
    if call.type_arguments.is_some()
        || !premise.status.is_ready()
        || premise.causal_invalidity != CausalInvalidity::Clean
        || !ctx.sequence_dependencies().is_empty()
    {
        return None;
    }
    let receiver_ty = receiver.knowledge.ty()?;
    if matches!(ctx.store.get(receiver_ty), TypeData::Union(_)) {
        return None;
    }
    let binding = ctx.lookup_binding_info(value)?.id;
    let state = ctx.flow.get_binding(binding)?;
    if state.mutable || state.causal_invalidity != CausalInvalidity::Clean {
        return None;
    }
    let tuple_ty = state.current.ty()?;
    let shape = ctx.store.tuple_shape(tuple_ty)?;
    if !shape.is_closed() {
        return None;
    }
    let entries = shape.positional_fixed.iter().chain(shape.labeled_fixed).cloned().collect::<Vec<_>>();
    let slots: Vec<_> = entries
        .iter()
        .map(|e| match &e.label {
            Some(label) => SelectorSlot::Label(label.to_string()),
            None => SelectorSlot::Positional,
        })
        .collect();
    let selector = Selector::method(&call.method, slots).ok()?;
    let ResolvedDispatchResult::Found(resolved) = ctx.resolve_dispatch_target_with_specialization(
        receiver_ty,
        receiver_type_form(receiver),
        receiver_trait_dispatch_side(receiver),
        &selector,
        receiver.dispatch_lookup.clone(),
    ) else {
        return None;
    };
    let target = specialize_class_side_target(ctx, CallableApplicationTarget::from_dispatch(resolved), receiver_type_form(receiver));
    if target.authority != CallTargetAuthority::ExactDispatch
        || target.access_denied
        || target.signature.route.is_some()
        || !target.signature.parameters.iter().any(|p| p.is_rest())
        || super::call::target_has_generic_domains(ctx, &target)
    {
        return None;
    }
    let checked = analyze_expression(ctx, expr, &ExpectedType::None);
    let explanation = checked.expression_id.and_then(|id| ctx.explanation_for_expression(id));
    if !checked.status.is_ready()
        || checked.causal_invalidity != CausalInvalidity::Clean
        || checked.binding_read != Some(binding)
        || checked.knowledge.ty() != Some(tuple_ty)
        || checked.local_type.is_some()
        || checked.symbolic_result.is_some()
        || checked.contextual_realization.is_some()
        || !checked.publication_dependencies.is_empty()
    {
        // The preflight is not authority. Preserve the already checked
        // operand and the ordinary dynamic-shape boundary on refusal.
        let argument = ApplicationArgument::PreAnalyzed {
            label: None,
            typed: &checked,
            source_expression: Some(expr),
            range: *range,
        };
        let result = analyze_unresolved_application(
            ctx,
            premise,
            &[argument],
            UnresolvedApplicationReason::DynamicShape(DynamicReason::DynamicRestPack),
        );
        let mut slots = crate::caller_contract::CallerArgumentSlots::default();
        slots.mark_dynamic_shape();
        ctx.stage_caller_arguments(slots);
        return Some(result.into());
    }
    let components = entries
        .iter()
        .map(|entry| {
            let mut typed = TypedExpression::new(checked.knowledge.clone().map_type(|_| entry.ty));
            typed.explanation_parents.extend(explanation);
            typed.proof_dependencies.extend(&checked.proof_dependencies);
            typed
        })
        .collect::<Vec<_>>();
    let arguments = entries
        .iter()
        .zip(&components)
        .map(|(entry, typed)| ApplicationArgument::PreAnalyzed {
            label: entry.label.as_deref(),
            typed,
            source_expression: None,
            range: *range,
        })
        .collect::<Vec<_>>();
    // The source expansion is the only evaluated child, and the ordinary
    // application still validates each fixed/residual slot and its contract.
    let mut result = apply_resolved_callable(ctx, &target, premise, &arguments, expected, call.range);
    result.explanation_parents.extend(explanation);
    Some(result.into())
}

/// The receiver is a checked callable or an acquired method family. Refine
/// only the canonical Function bridge. An erased Function still executes the
/// ordinary gateway, which validates the actual call before entering its body.
fn synthesize_capture(
    ctx: &mut CheckingContext<'_>,
    call: &MethodCallExpr,
    receiver: &TypedExpression,
    premise: &CallPremise,
    expected: &ExpectedType,
) -> Option<TypedExpression> {
    use crate::types::store::StaticArgument;
    if !matches!(call.method.as_str(), "attempt" | "attemptRaised") || !call.args.is_empty() {
        return None;
    }
    // Flow can retain the initializer's more precise type, e.g. () -> Never.
    // Capture is invariant in its success argument. Honor a declared callable
    // interface, including an intentional erasure to Function.
    let declared = receiver.binding_read.and_then(|id| ctx.flow.get_declared_type(id));
    let ty = declared
        .filter(|ty| matches!(ctx.store.get(*ty), TypeData::Callable(_)) || ctx.store.nominal_origin_declaration(*ty) == Some(&ctx.core_ids.function))
        .or_else(|| receiver.knowledge.ty())?;
    let erased = ctx.store.nominal_origin_declaration(ty) == Some(&ctx.core_ids.function);
    let operation = FamilyOperationShape::method(Vec::new());
    let signature = match ctx.store.get(ty) {
        _ if erased => None,
        TypeData::Callable(_) => Some(ty),
        TypeData::Family(id) => ctx
            .store
            .get_family(*id)
            .members
            .iter()
            .find(|member| member.member_kind == FamilyMemberTypeKind::Callable && member.operation == operation)
            .map(|member| member.ty),
        _ if is_nominal_bound_family(ctx.store, ty) => select_family_operation(ctx, ty, &operation).and_then(|(_, arms, _)| match arms.as_slice() {
            [arm] => Some(arm.signature),
            _ => None,
        }),
        _ => {
            let (decl, arguments) = ctx.store.applied_nominal_static_parts(ty)?;
            if decl != crate::core_surface::universe_declaration(telos_native_meta::UniverseKey::BoundMethod) {
                return None;
            }
            let [_, _, StaticArgument::Term(callable)] = arguments.as_slice() else {
                return None;
            };
            Some(*callable)
        }
    };
    let selector = Selector::method(&call.method, []).ok()?;
    let function = ctx.core_type(&ctx.core_ids.function.clone())?;
    let ResolvedDispatchResult::Found(resolved) = ctx.resolve_dispatch_target(function, &selector, crate::dispatch::DispatchLookup::Normal) else {
        return None;
    };
    if resolved.callable.try_declaration_owner() != Some(&ctx.core_ids.function) {
        return None;
    }
    let mut bridge = CallableApplicationTarget::from_dispatch(resolved);
    let route = signature.and_then(|signature| callable_value_target(ctx.store, signature, EvidenceStatus::Assumed));
    let applicable = route.as_ref().is_some_and(|route| super::call::bind_static_arguments(&[], &route.signature.parameters).is_ok());
    if call.type_arguments.is_some() || (!erased && !applicable) {
        let mut invalid = TypedExpression::unknown(UnknownReason::SuppressedByInvalidCause);
        if let Some(cause) = ctx.emit_diagnostic(SemanticDiagnostic::error_in(
            ctx.current_module.clone(),
            DiagnosticCode::CallShapeMismatch,
            if call.type_arguments.is_some() {
                "the capture result type is determined by the callable"
            } else {
                "capture requires a callable with a zero-argument route"
            },
            call.range,
        )) {
            invalid.invalidate(cause);
        }
        return Some(invalid);
    };
    // Publish the same binding used to specialize the signature. A static
    // refinement alone would still construct Result<Dynamic, _> in the VM.
    let success = if erased {
        StaticArgument::DynamicType
    } else {
        StaticArgument::Term(route?.signature.return_type.ty()?)
    };
    let &[parameter] = bridge.signature.generics.as_ref()?.parameters.as_ref() else { return None };
    bridge.fixed_generics.push((parameter, success));
    let declared = bridge.signature.return_type.ty()?;
    let TypeData::Applied { origin, arguments } = ctx.store.get(declared) else {
        return None;
    };
    let [_, failure] = arguments.as_ref() else { return None };
    if ctx.store.nominal_origin_declaration(*origin) != Some(&ctx.core_ids.result) {
        return None;
    }
    let refined = ctx.store.apply_static_form(*origin, &[success, *failure]).ok()?;
    bridge.signature.return_type = TypeKnowledge::assumed(refined, EvidenceOrigin::CallableSignature);
    Some(apply_resolved_callable(ctx, &bridge, premise, &[], expected, call.range).into())
}

fn synthesize_method_call(ctx: &mut CheckingContext<'_>, call: &MethodCallExpr, expected: &ExpectedType) -> TypedExpression {
    let opens_throw_operand = std::mem::take(&mut ctx.opens_throw_operand);
    if ctx.in_ensures_contract
        && call.method == "call"
        && call.method_range.is_none()
        && call.type_arguments.is_none()
        && matches!(&call.object, Expr::Var { value, .. } if value == "old")
        && let [PackItem::Positional { expr: inner, .. }] = call.args.as_slice()
    {
        return analyze_expression(ctx, inner, expected);
    }
    if call.method == "call"
        && call.method_range.is_none()
        && call.type_arguments.is_none()
        && let Expr::TypeForm(ann) = &call.object
        && let telos_ast::ast::TypeAnnotationExpr::Application { origin, arguments, .. } = &ann.expr
        && !arguments.is_empty()
        && let telos_ast::ast::TypeAnnotationExpr::Reference(sym) = &origin.expr
    {
        let members: Vec<String> = sym.members.iter().map(|m| m.name.clone()).collect();
        if let Some(decl) = ctx.resolver.resolve_type_name(&ctx.current_module, &sym.root, &members)
            && ctx
                .declaration_info(&decl)
                .is_some_and(|info| info.class_object_type.is_some() && info.generic_binder_header.is_none())
        {
            let rewritten = MethodCallExpr {
                object: Expr::TypeForm(origin.clone()),
                method: call.method.clone(),
                method_range: call.method_range,
                args: call.args.clone(),
                type_arguments: Some(arguments.clone()),
                invocation_authority: call.invocation_authority,
                range: call.range,
            };
            return synthesize_method_call(ctx, &rewritten, expected);
        }
    }
    if let Some(typed) = synthesize_syntax_applied_data_constructor_call(ctx, call, expected) {
        return typed;
    }
    let mut recv_typed = analyze_expression(ctx, &call.object, &ExpectedType::None);
    if opens_throw_operand
        && matches!(recv_typed.knowledge, TypeKnowledge::Dynamic(_))
        && let Some(error) = ctx.record_checked_existential_opening(crate::core_surface::registered_error_trait(), call.object.range())
    {
        // The runtime check at the operand is what justifies this contract, so
        // the send below selects the witness carried by the opened value.
        recv_typed.knowledge = TypeKnowledge::assumed(error, EvidenceOrigin::ContextualDerivation);
    }
    ctx.stage_caller_surface(recv_typed.knowledge.ty());
    record_explicit_method_type_arguments(ctx, call);
    if let Some(SemanticDenotation::ModuleDescriptor(target_module)) = recv_typed.denotation.clone() {
        let arguments = application_arguments(&call.args);
        let slots = static_call_shape(&arguments);
        // An expansion-only call can select the exact zero-prefix rest
        // declaration through its module capability. Do not guess a family
        // from expanded cardinality or admit mixed fixed-prefix candidates.
        let module_expansion_fallback = matches!(slots, StaticCallShape::Dynamic(_));
        let exact_method_selector = match &slots {
            StaticCallShape::Exact(slots) => Selector::method(&call.method, slots.clone()).ok(),
            StaticCallShape::Dynamic(_) if super::call::rest_expansion_candidate_slots(&arguments).is_some_and(|slots| slots.is_empty()) => {
                Selector::method(&call.method, []).ok()
            }
            StaticCallShape::Dynamic(_) => None,
        };
        let mut exact_method_route_absent = false;
        if let Some(selector) = exact_method_selector.as_ref() {
            if target_module == ctx.current_module {
                match ctx.resolve_internal_module_route(&target_module, selector) {
                    ModuleRouteResolution::Unavailable => {}
                    ModuleRouteResolution::AvailableAbsent => exact_method_route_absent = true,
                    ModuleRouteResolution::AvailablePresent(route) => {
                        if let Some(callable) = route.callable().cloned()
                            && let Some(sig) = ctx.resolve_callable_signature(&callable)
                        {
                            let projected = crate::checker::declaration_signature::project_semantic_signature(sig);
                            let checked_pack = module_expansion_fallback
                                && crate::caller_contract::checked_complete_rest_parameter(ctx.store, sig).is_some()
                                && super::call::bind_static_arguments(&arguments, &projected.parameters).is_ok();
                            if !module_expansion_fallback || checked_pack {
                                let target = CallableApplicationTarget::exact(callable.clone(), projected);
                                let premise = CallPremise::from_typed(ctx, &recv_typed);
                                let result: TypedExpression = apply_resolved_callable(ctx, &target, &premise, &arguments, expected, call.range).into();
                                if checked_pack && result.status.is_ready() {
                                    stage_checked_module_pack_arguments(ctx, callable, &arguments);
                                }
                                return result;
                            }
                        }
                    }
                }
            } else {
                match ctx.resolve_module_route(&target_module, selector) {
                    ModuleRouteResolution::Unavailable => {}
                    ModuleRouteResolution::AvailableAbsent => exact_method_route_absent = true,
                    ModuleRouteResolution::AvailablePresent(route) => {
                        if let telos_modules::interface::LinkedModuleRouteTarget::Function {
                            module: provider,
                            selector: canonical_selector,
                        } = route.target
                        {
                            let callable = crate::identity::CallableId::new(
                                crate::identity::module_behavior_declaration(provider.clone()),
                                canonical_selector.clone(),
                                DispatchSide::Instance,
                            );
                            if let Some(sig) = ctx.resolve_callable_signature(&callable) {
                                let projected = crate::checker::declaration_signature::project_semantic_signature(sig);
                                let checked_pack = module_expansion_fallback
                                    && crate::caller_contract::checked_complete_rest_parameter(ctx.store, sig).is_some()
                                    && super::call::bind_static_arguments(&arguments, &projected.parameters).is_ok();
                                if !module_expansion_fallback || checked_pack {
                                    let target = CallableApplicationTarget::exact(callable.clone(), projected);
                                    let premise = CallPremise::from_typed(ctx, &recv_typed);
                                    let result: TypedExpression = apply_resolved_callable(ctx, &target, &premise, &arguments, expected, call.range).into();
                                    if checked_pack && result.status.is_ready() {
                                        stage_checked_module_pack_arguments(ctx, callable, &arguments);
                                    }
                                    return result;
                                }
                            }
                        }
                    }
                }
            }
        }

        // Nominal declarations are namespace exports, not value facts, so
        // `Module.Type(...)` applies the exported class object.
        let nominal_decl = DeclarationId::new(target_module.clone(), call.method.clone().into());
        if ctx.declaration_info(&nominal_decl).is_some() {
            let receiver = Expr::GetProperty(Box::new(GetPropertyExpr {
                object: call.object.clone(),
                property: call.method.clone().into(),
                property_range: call.method_range,
                interpolation_site: None,
                format_spec: None,
                range: SourceRange {
                    start: call.range.start,
                    end: call.method_range.map_or(call.range.end, |range| range.end),
                },
            }));
            let factory_call = MethodCallExpr {
                object: receiver,
                method: "call".to_string(),
                method_range: None,
                args: call.args.clone(),
                type_arguments: None,
                invocation_authority: call.invocation_authority,
                range: call.range,
            };
            return synthesize_method_call(ctx, &factory_call, expected);
        }

        // Section 10.11: Check if target_module has a Getter with the same name.
        // If only Getter `#name` exists, emit diagnostic:
        let getter_sel = Selector::getter(&call.method).ok();
        let has_getter = if target_module == ctx.current_module {
            getter_sel
                .as_ref()
                .is_some_and(|g_sel| match ctx.resolve_internal_module_route(&target_module, g_sel) {
                    ModuleRouteResolution::Unavailable => false,
                    ModuleRouteResolution::AvailableAbsent => false,
                    ModuleRouteResolution::AvailablePresent(_) => true,
                })
        } else if let Some(ref g_sel) = getter_sel {
            match ctx.resolve_module_route(&target_module, g_sel) {
                ModuleRouteResolution::Unavailable => false,
                ModuleRouteResolution::AvailableAbsent => false,
                ModuleRouteResolution::AvailablePresent(_) => true,
            }
        } else {
            false
        };

        if has_getter {
            ctx.emit_diagnostic(SemanticDiagnostic::error_in(
                ctx.current_module.clone(),
                DiagnosticCode::CallShapeMismatch,
                format!(
                    "module `{}` exports getter `{}`, but no matching method. To invoke the callable returned by `{}`, use explicit parenthesized syntax `({}.{})(...)`",
                    target_module, call.method, call.method, target_module, call.method
                ),
                call.range,
            ));
        } else if exact_method_route_absent {
            if let Some(selector) = exact_method_selector.as_ref() {
                emit_missing_module_route(ctx, &target_module, selector, call.range);
            }
        }

        let premise = CallPremise::from_typed(ctx, &recv_typed);
        return analyze_unresolved_application(ctx, &premise, &arguments, UnresolvedApplicationReason::DispatchMissing).into();
    }
    let premise = CallPremise::from_typed(ctx, &recv_typed);

    if let Some(typed) = synthesize_capture(ctx, call, &recv_typed, &premise, expected) {
        return typed;
    }

    if let Some(typed) = synthesize_constructor_super_call(ctx, call, &premise, expected) {
        return typed;
    }

    if let Some(mut typed) = synthesize_control_method_call(ctx, call, expected, &recv_typed) {
        typed.causal_invalidity = typed.causal_invalidity.join(recv_typed.causal_invalidity);
        return typed;
    }

    if call.method == "call" {
        // `Type<Args>(...)` is primary data-constructor syntax when the
        // receiver is a statically resolved declaration-backed data type
        // form. Keep the ordinary callable protocol below as the fallback for
        // all other type-form values and runtime expressions.
        if call.method_range.is_none() {
            if let Some(typed) = synthesize_applied_data_constructor_call(ctx, &recv_typed, call, expected) {
                return typed;
            }
        }
        if let Some(receiver_ty) = recv_typed.knowledge.ty() {
            if is_family_activation_type(ctx.store, receiver_ty) {
                let arguments = application_arguments(&call.args);
                return synthesize_family_value_call(ctx, receiver_ty, recv_typed.denotation.as_ref(), &premise, &arguments, expected, call.range);
            }
            if let (Some(SemanticDenotation::TypeForm(class_form)), Some(class_object_type)) = (recv_typed.denotation.as_ref(), recv_typed.knowledge.ty())
                && let Some((owner, _)) = ctx.store.applied_nominal_static_parts(*class_form)
                && ctx.declaration_info(&owner).is_some()
                && let Some(typed) = synthesize_primary_initializer_factory_call(
                    ctx,
                    &owner,
                    *class_form,
                    class_object_type,
                    &application_arguments(&call.args),
                    expected,
                    call.range,
                )
            {
                return typed;
            }
            if let Some(target) = super::call::callable_value_target(ctx.store, receiver_ty, recv_typed.knowledge.status().unwrap_or(EvidenceStatus::Assumed)) {
                let arguments = application_arguments(&call.args);
                return apply_resolved_callable(ctx, &target, &premise, &arguments, expected, call.range).into();
            }
        }
    }

    let arguments = application_arguments(&call.args);
    let Some(receiver_ty) = recv_typed.knowledge.ty() else {
        let reason = match &recv_typed.knowledge {
            TypeKnowledge::Unknown(_) => {
                if matches!(recv_typed.status, AnalysisStatus::Invalid(_) | AnalysisStatus::Suppressed(_)) {
                    UnresolvedApplicationReason::PremiseInvalidUnavailable
                } else {
                    UnresolvedApplicationReason::PremiseUnknown
                }
            }
            TypeKnowledge::Dynamic(reason) => UnresolvedApplicationReason::PremiseDynamic(reason.clone()),
            TypeKnowledge::Known(_) => unreachable!("known receiver has a type"),
        };
        return analyze_unresolved_application(ctx, &premise, &arguments, reason).into();
    };
    if call.method == "get"
        && call.type_arguments.is_none()
        && arguments.is_empty()
        && is_family_activation_type(ctx.store, receiver_ty)
        && let Some(result) = synthesize_family_getter_activation(ctx, receiver_ty, recv_typed.denotation.as_ref(), &premise, expected, call.range)
    {
        return result;
    }
    if call.method == "set" && call.type_arguments.is_none() && arguments.len() == 1 && is_nominal_bound_family(ctx.store, receiver_ty) {
        return synthesize_nominal_family_activation(
            ctx,
            receiver_ty,
            recv_typed.denotation.as_ref(),
            &premise,
            FamilyOperationShape::setter(),
            &arguments,
            expected,
            call.range,
        );
    }
    if let Some(result) = apply_closed_tuple_binding_expansion(ctx, call, &recv_typed, &premise, expected) {
        return result;
    }
    let receiver_form = receiver_type_form(&recv_typed);

    let (slots, expansion_fallback) = match super::call::static_call_shape(&arguments) {
        StaticCallShape::Exact(slots) => (slots, None),
        StaticCallShape::Dynamic(reason) => {
            let Some(slots) = super::call::rest_expansion_candidate_slots(&arguments) else {
                return analyze_unresolved_application(ctx, &premise, &arguments, UnresolvedApplicationReason::DynamicShape(reason)).into();
            };
            (slots, Some(reason))
        }
    };
    let Ok(selector) = Selector::method(&call.method, slots) else {
        let unresolved = expansion_fallback.map_or(UnresolvedApplicationReason::DispatchMissing, UnresolvedApplicationReason::DynamicShape);
        return analyze_unresolved_application(ctx, &premise, &arguments, unresolved).into();
    };
    if let Some(SemanticDenotation::TypeForm(class_form)) = recv_typed.denotation.as_ref()
        && let Some((owner, _)) = ctx.store.applied_nominal_static_parts(*class_form)
        && let Some(class_object_type) = ctx.declaration_info(&owner).and_then(|info| info.class_object_type)
        && expansion_fallback.is_none()
        && let ResolvedDispatchResult::Found(resolved) = ctx.resolve_dispatch_target_with_specialization(
            class_object_type,
            receiver_form,
            DispatchSide::Class,
            &selector,
            recv_typed.dispatch_lookup.clone(),
        )
        && resolved.callable.owner.try_declaration() == Some(&owner)
    {
        if call.method == "call"
            && ctx.is_class_effectively_abstract(&owner)
            && matches!(resolved.signature.kind, crate::dispatch::CallableSemanticKind::Constructor)
        {
            ctx.diagnostics.push(SemanticDiagnostic::error_in(
                ctx.current_module.clone(),
                DiagnosticCode::AbstractClassInstantiation,
                format!("cannot instantiate abstract class `{}`", owner.name),
                call.range,
            ));
            return TypedExpression::unknown(UnknownReason::SuppressedByInvalidCause);
        }
        let target = specialize_class_side_target(ctx, CallableApplicationTarget::from_dispatch(resolved), Some(*class_form));
        return apply_resolved_callable(ctx, &target, &premise, &arguments, expected, call.range).into();
    }
    if let TypeData::Union(members) = ctx.store.get(receiver_ty).clone() {
        if let Some(reason) = expansion_fallback {
            return analyze_unresolved_application(ctx, &premise, &arguments, UnresolvedApplicationReason::DynamicShape(reason)).into();
        }
        let arms = members
            .iter()
            .map(
                |&receiver| match ctx.resolve_dispatch_target(receiver, &selector, recv_typed.dispatch_lookup.clone()) {
                    ResolvedDispatchResult::Found(resolved) => UnionCallArm::Found {
                        receiver,
                        target: Box::new(CallableApplicationTarget::from_dispatch(resolved)),
                    },
                    ResolvedDispatchResult::Missing { visited_owners } => UnionCallArm::Missing { receiver, visited_owners },
                    ResolvedDispatchResult::Ambiguous(_) => UnionCallArm::Ambiguous { receiver },
                    ResolvedDispatchResult::TraitTerminal(terminal) => UnionCallArm::TraitTerminal { receiver, terminal },
                    ResolvedDispatchResult::Dynamic => UnionCallArm::Dynamic {
                        receiver,
                        reason: DynamicReason::RuntimeReflection,
                    },
                },
            )
            .collect::<Vec<_>>();
        return apply_union_resolved_call(ctx, &premise, &arms, &arguments, expected, call.range, &selector).into();
    }
    match ctx.resolve_dispatch_target_with_specialization(
        receiver_ty,
        receiver_form,
        receiver_trait_dispatch_side(&recv_typed),
        &selector,
        recv_typed.dispatch_lookup.clone(),
    ) {
        ResolvedDispatchResult::Found(resolved) => {
            if let Some(reason) = expansion_fallback
                && super::call::bind_static_arguments(&arguments, &resolved.signature.parameters).is_err()
            {
                return analyze_unresolved_application(ctx, &premise, &arguments, UnresolvedApplicationReason::DynamicShape(reason)).into();
            }
            if is_array_replacement_callable(ctx, &resolved)
                && let Some(binding) = recv_typed.binding_read
                && let Some(invalid) = static_array_mutation_error(ctx, binding, receiver_ty, call.range)
            {
                return invalid;
            }
            let target = specialize_class_side_target(ctx, CallableApplicationTarget::from_dispatch(resolved), receiver_form);
            let result = apply_resolved_callable(ctx, &target, &premise, &arguments, expected, call.range);
            result.into()
        }
        ResolvedDispatchResult::Missing { .. } => {
            let unresolved = expansion_fallback.map_or(UnresolvedApplicationReason::DispatchMissing, UnresolvedApplicationReason::DynamicShape);
            analyze_unresolved_application(ctx, &premise, &arguments, unresolved).into()
        }
        ResolvedDispatchResult::Ambiguous(_) => {
            analyze_unresolved_application(ctx, &premise, &arguments, UnresolvedApplicationReason::DispatchAmbiguous(call.range)).into()
        }
        ResolvedDispatchResult::TraitTerminal(terminal) => {
            analyze_unresolved_application(ctx, &premise, &arguments, UnresolvedApplicationReason::TraitTerminal(terminal)).into()
        }
        ResolvedDispatchResult::Dynamic => analyze_unresolved_application(
            ctx,
            &premise,
            &arguments,
            UnresolvedApplicationReason::PremiseDynamic(DynamicReason::RuntimeReflection),
        )
        .into(),
    }
}

fn synthesize_syntax_applied_data_constructor_call(ctx: &mut CheckingContext<'_>, call: &MethodCallExpr, expected: &ExpectedType) -> Option<TypedExpression> {
    if call.method != "call" || call.method_range.is_some() || call.type_arguments.is_some() {
        return None;
    }
    let Expr::TypeForm(annotation) = &call.object else {
        return None;
    };
    let TypeAnnotationExpr::Application {
        origin,
        arguments: generic_arguments,
        ..
    } = &annotation.expr
    else {
        return None;
    };
    let TypeAnnotationExpr::Reference(target) = &origin.expr else {
        return None;
    };
    let members = target.members.iter().map(|member| member.name.clone()).collect::<Vec<_>>();
    let declaration = ctx.resolver.resolve_type_name(&ctx.current_module, &target.root, &members)?;
    let data_info = ctx.data_info(&declaration)?.clone();
    let contains_hole = generic_arguments
        .iter()
        .any(|argument| matches!(argument, GenericArgumentSyntax::InferenceHole { .. }));
    let intrinsic_structural = declaration == ctx.core_ids.tuple
        || declaration == ctx.core_ids.pack
        || declaration == crate::core_surface::identity::StructuralDomainUniverseIds::canonical().record;
    if !contains_hole && !intrinsic_structural {
        return None;
    }

    let syntax = telos_ast::ast::RecordConstructionExpr {
        target: target.clone(),
        generic_arguments: Some(generic_arguments.clone()),
        entries: Vec::new(),
        range: call.range,
    };
    let mut target_callable = callable_target_for_data_info(&data_info);
    target_callable.access_denied = !ctx.data_constructor_is_accessible(&data_info);
    match specialize_record_constructor_from_syntax(ctx, &data_info, &syntax) {
        Ok(Some(mut specialized)) => {
            specialized.access_denied = !ctx.data_constructor_is_accessible(&data_info);
            target_callable = specialized;
        }
        Ok(None) => {}
        Err(()) => return Some(TypedExpression::unknown(UnknownReason::SuppressedByInvalidCause)),
    }

    let arguments = application_arguments(&call.args);
    let premise = CallPremise::established(TypeKnowledge::established(data_info.root_form, EvidenceOrigin::DeclarationSemantics));
    let result = apply_resolved_callable(ctx, &target_callable, &premise, &arguments, expected, call.range);
    let result_type = result.knowledge.ty().or_else(|| target_callable.signature.return_type.ty());
    let argument_mapping = result_type
        .and_then(|result_type| compute_shape_aware_data_argument_mapping(&data_info, &target_callable, &arguments, result_type, ctx.store))
        .or_else(|| compute_data_argument_mapping_from_pack(&data_info, &call.args));
    let typed: TypedExpression = result.into();

    if let (Some(result_type), Some(expression)) = (result_type, ctx.current_expression_id()) {
        ctx.record_associated_resolution(
            expression,
            AssociatedResolution {
                owner_form: data_info.root_form,
                lookup_owner: data_info.owner.clone(),
                family: None,
                kind: AssociatedResolutionKind::StaticInvoke {
                    member: AssociatedMemberId::DataConstructor(data_info.constructor.constructor.clone()),
                    target: InvocationTargetId::DataConstructor(data_info.constructor.constructor.clone()),
                    result_type,
                    argument_mapping,
                },
            },
        );
    }

    Some(typed)
}

fn synthesize_applied_data_constructor_call(
    ctx: &mut CheckingContext<'_>,
    receiver: &TypedExpression,
    call: &MethodCallExpr,
    expected: &ExpectedType,
) -> Option<TypedExpression> {
    let Some(SemanticDenotation::TypeForm(owner_form)) = receiver.denotation.as_ref() else {
        return None;
    };
    let (owner, supplied_arguments) = ctx.store.applied_nominal_static_parts(*owner_form)?;
    let data_info = ctx.data_info(&owner)?.clone();

    let arguments = application_arguments(&call.args);
    if let Some(class_object_type) = receiver.knowledge.ty()
        && let Some(factory) = synthesize_data_type_factory_call(ctx, *owner_form, class_object_type, &arguments, expected, call.range)
    {
        return Some(factory);
    }

    let mut target = specialize_data_constructor_target(ctx, &data_info, &supplied_arguments)?;
    target.access_denied = !ctx.data_constructor_is_accessible(&data_info);

    let premise = CallPremise::from_typed(ctx, receiver);
    let result = apply_resolved_callable(ctx, &target, &premise, &arguments, expected, call.range);
    let result_type = result.knowledge.ty().or_else(|| target.signature.return_type.ty());
    let argument_mapping = result_type
        .and_then(|result_type| compute_shape_aware_data_argument_mapping(&data_info, &target, &arguments, result_type, ctx.store))
        .or_else(|| compute_data_argument_mapping_from_pack(&data_info, &call.args));
    let typed: TypedExpression = result.into();
    if let (Some(result_type), Some(expression)) = (result_type, ctx.current_expression_id()) {
        ctx.record_associated_resolution(
            expression,
            AssociatedResolution {
                owner_form: *owner_form,
                lookup_owner: owner.clone(),
                family: None,
                kind: AssociatedResolutionKind::StaticInvoke {
                    member: AssociatedMemberId::DataConstructor(data_info.constructor.constructor.clone()),
                    target: InvocationTargetId::DataConstructor(data_info.constructor.constructor.clone()),
                    result_type,
                    argument_mapping: argument_mapping.clone(),
                },
            },
        );

        if ctx.phase == crate::checker::context::EvaluationPhase::Static
            && typed.status.is_ready()
            && let Some(mapping) = argument_mapping.as_deref()
            && mapping.len() == call.args.len()
            && mapping.len() == data_info.components.len()
        {
            let checked = call
                .args
                .iter()
                .zip(mapping)
                .map(|(item, component_index)| {
                    let value = match item {
                        PackItem::Positional { expr, .. } => expr,
                        PackItem::Labeled { value, .. } => value,
                        PackItem::Expand { .. } => return None,
                    };
                    let component = data_info.components.get(*component_index as usize)?;
                    Some(crate::static_definition::CheckedStaticConstructionArgument {
                        expression: ctx.expression_id_for_static_range(value.range())?,
                        payload: crate::static_definition::CheckedStaticPayloadId::DataComponent(component.id.clone()),
                    })
                })
                .collect::<Option<Vec<_>>>();
            if let Some(checked) = checked {
                let distinct = checked
                    .iter()
                    .filter_map(|argument| match &argument.payload {
                        crate::static_definition::CheckedStaticPayloadId::DataComponent(component) => Some(component),
                        _ => None,
                    })
                    .collect::<std::collections::BTreeSet<_>>();
                if distinct.len() == checked.len() {
                    ctx.record_checked_static_construction(crate::static_definition::CheckedStaticConstruction {
                        expression,
                        target: InvocationTargetId::DataConstructor(data_info.constructor.constructor.clone()),
                        result_type,
                        arguments: checked.into_boxed_slice(),
                    });
                }
            }
        }
    }
    Some(typed)
}

/// Gives an explicit class-side `call(...)` factory on a data type the same
/// ordinary dispatch opportunity as other class objects. A data declaration's
/// intrinsic primary constructor remains the fallback when no exact call
/// selector is declared.
fn synthesize_data_type_factory_call(
    ctx: &mut CheckingContext<'_>,
    class_form: TypeId,
    class_object_type: TypeId,
    arguments: &[ApplicationArgument<'_>],
    expected: &ExpectedType,
    range: SourceRange,
) -> Option<TypedExpression> {
    let StaticCallShape::Exact(slots) = super::call::static_call_shape(arguments) else {
        return None;
    };
    let selector = Selector::method("call", slots).ok()?;
    let premise = CallPremise::established(TypeKnowledge::established(class_object_type, EvidenceOrigin::DeclarationSemantics));
    let lookup = crate::dispatch::DispatchLookup::Normal;

    match ctx.resolve_dispatch_target_with_specialization(class_object_type, Some(class_form), DispatchSide::Class, &selector, lookup) {
        ResolvedDispatchResult::Found(resolved) => {
            if ctx.current_callable.as_ref().is_some_and(|current| current == &resolved.callable) {
                return None;
            }
            let target = specialize_class_side_target(ctx, CallableApplicationTarget::from_dispatch(resolved), Some(class_form));
            Some(apply_resolved_callable(ctx, &target, &premise, arguments, expected, range).into())
        }
        ResolvedDispatchResult::Missing { .. } => None,
        ResolvedDispatchResult::Ambiguous(_) => {
            Some(analyze_unresolved_application(ctx, &premise, arguments, UnresolvedApplicationReason::DispatchAmbiguous(range)).into())
        }
        ResolvedDispatchResult::TraitTerminal(terminal) => {
            Some(analyze_unresolved_application(ctx, &premise, arguments, UnresolvedApplicationReason::TraitTerminal(terminal)).into())
        }
        ResolvedDispatchResult::Dynamic => Some(
            analyze_unresolved_application(
                ctx,
                &premise,
                arguments,
                UnresolvedApplicationReason::PremiseDynamic(DynamicReason::RuntimeReflection),
            )
            .into(),
        ),
    }
}

fn is_explicit_default_argument(argument: &ApplicationArgument<'_>) -> bool {
    matches!(
        argument,
        ApplicationArgument::Positional {
            expression: Expr::Var { value, .. },
            ..
        } | ApplicationArgument::Labeled {
            expression: Expr::Var { value, .. },
            ..
        } if value == "_"
    )
}

/// Constructor products pair a class factory with an initializer body. An
/// explicit initializer still requires the class-side access check normally
/// performed by dispatch, including on a direct parent call.
fn exact_initializer_factory_target(
    ctx: &mut CheckingContext<'_>,
    product: &crate::signature::ConstructorInitializationProduct,
    signature: &crate::signature::CallableSemanticSignature,
) -> CallableApplicationTarget {
    let owner = &signature.owner;
    let factory = &product.factory;
    ctx.record_semantic_dependency(crate::checker::analysis::SemanticDependency::ConstructorInitialization(owner.clone()));
    let projected = crate::checker::declaration_signature::project_semantic_signature(signature);
    ctx.record_consumed_callable_signature(factory, &projected);
    let mut target = CallableApplicationTarget::exact(factory.clone(), projected);
    if product.origin == crate::signature::ConstructorOrigin::SourceInitializer {
        target.access_denied = !ctx
            .get_surface(owner)
            .and_then(|surface| surface.get_callable_visibility(factory.side, &factory.selector))
            .is_some_and(|visibility| ctx.declaration_member_is_accessible(owner, visibility));
    }
    if !target.access_denied {
        ctx.record_explicit_callable_selection(factory);
    }
    target
}

fn synthesize_primary_initializer_factory_call(
    ctx: &mut CheckingContext<'_>,
    owner: &DeclarationId,
    class_form: TypeId,
    class_object_type: TypeId,
    arguments: &[ApplicationArgument<'_>],
    expected: &ExpectedType,
    range: SourceRange,
) -> Option<TypedExpression> {
    let StaticCallShape::Exact(slots) = super::call::static_call_shape(arguments) else {
        return None;
    };
    let has_explicit_default = arguments.iter().any(is_explicit_default_argument);
    let exact_factory = Selector::method("call", slots)
        .ok()
        .map(|selector| crate::identity::CallableId::new(owner.clone(), selector, crate::identity::DispatchSide::Class));
    let exact_product = exact_factory
        .as_ref()
        .and_then(|factory| ctx.constructor_initializations.and_then(|products| products.get(factory)).cloned());

    // Fast path: exact selector match with no `_` explicit defaults.
    if !has_explicit_default
        && let Some(product) = exact_product
        && let Some(signature) = ctx.callable_signatures.and_then(|signatures| signatures.get(&product.factory)).cloned()
        && signature.callable == product.factory
        && signature.owner == *owner
        && signature.is_constructor()
    {
        if ctx.is_class_effectively_abstract(owner) {
            ctx.diagnostics.push(SemanticDiagnostic::error_in(
                ctx.current_module.clone(),
                DiagnosticCode::AbstractClassInstantiation,
                format!("cannot instantiate abstract class `{}`", owner.name),
                range,
            ));
            return Some(TypedExpression::unknown(UnknownReason::SuppressedByInvalidCause));
        }

        let target = exact_initializer_factory_target(ctx, &product, &signature);
        let receiver_form = primary_constructor_receiver_form(ctx, owner, class_form);
        let mut target = specialize_class_side_target(ctx, target, Some(receiver_form));
        if receiver_form == class_form
            && let Some(fixed_generics) = primary_constructor_fixed_generics(ctx, owner, receiver_form)
        {
            target = target.with_fixed_generics(fixed_generics);
        }
        target.signature.return_type = specialize_class_side_member_knowledge(ctx, Some(receiver_form), owner, target.signature.return_type.clone());
        let premise = CallPremise::established(TypeKnowledge::established(class_object_type, EvidenceOrigin::DeclarationSemantics));
        return Some(apply_resolved_callable(ctx, &target, &premise, arguments, expected, range).into());
    }

    // Single-schema primary-header path (D10, D15): supports omitted defaulted
    // parameters, explicit `_` default selection (`DATA-EXPLICIT-DEFAULT`), and
    // order-independent labeled arguments without exponential `call(...)` overloads.
    let product = ctx.constructor_initializations.and_then(|products| {
        products.iter().find_map(|(_, product)| {
            (product.origin == crate::signature::ConstructorOrigin::PrimaryHeader && product.factory.owner == *owner).then(|| product.clone())
        })
    })?;
    let signature = ctx.callable_signatures.and_then(|signatures| signatures.get(&product.factory)).cloned()?;
    if signature.callable != product.factory || signature.owner != *owner || !signature.is_constructor() {
        return None;
    }

    if ctx.is_class_effectively_abstract(owner) {
        ctx.diagnostics.push(SemanticDiagnostic::error_in(
            ctx.current_module.clone(),
            DiagnosticCode::AbstractClassInstantiation,
            format!("cannot instantiate abstract class `{}`", owner.name),
            range,
        ));
        return Some(TypedExpression::unknown(UnknownReason::SuppressedByInvalidCause));
    }

    let total = signature.parameters.len();
    let pos_count = signature.parameters.iter().take_while(|p| p.external_label.is_none()).count();
    let mut bound: Vec<Option<usize>> = vec![None; total];
    let mut supplied_pairs: Vec<(usize, usize)> = Vec::new();
    let mut errors: Vec<(String, SourceRange)> = Vec::new();
    let mut next_pos = 0usize;
    let mut seen_labeled = false;

    for (arg_idx, arg) in arguments.iter().enumerate() {
        let is_default = is_explicit_default_argument(arg);
        if let Some(label) = arg.label() {
            seen_labeled = true;
            if let Some(param_idx) = signature.parameters.iter().position(|p| p.external_label.as_deref() == Some(label)) {
                if bound[param_idx].is_some() {
                    errors.push((format!("duplicate labeled argument `{label}:` for `{}`", owner.name), arg.range()));
                } else if is_default {
                    if !product.defaulted_parameters.contains(&(param_idx as u32)) {
                        errors.push((format!("cannot use `_` for required parameter `{label}` of `{}`", owner.name), arg.range()));
                    }
                    bound[param_idx] = Some(arg_idx);
                } else {
                    bound[param_idx] = Some(arg_idx);
                    supplied_pairs.push((arg_idx, param_idx));
                }
            } else {
                errors.push((format!("unknown labeled argument `{label}:` for `{}`", owner.name), arg.range()));
            }
        } else {
            if seen_labeled {
                errors.push((format!("positional argument cannot follow labeled argument in `{}`", owner.name), arg.range()));
                continue;
            }
            if next_pos < pos_count {
                let param_idx = next_pos;
                next_pos += 1;
                if is_default {
                    if !product.defaulted_parameters.contains(&(param_idx as u32)) {
                        errors.push((
                            format!(
                                "cannot use `_` for required parameter `{}` of `{}`",
                                signature.parameters[param_idx].local_name, owner.name
                            ),
                            arg.range(),
                        ));
                    }
                    bound[param_idx] = Some(arg_idx);
                } else {
                    bound[param_idx] = Some(arg_idx);
                    supplied_pairs.push((arg_idx, param_idx));
                }
            } else {
                errors.push((
                    format!(
                        "too many positional arguments for `{}`: expected at most {}, got {}",
                        owner.name,
                        pos_count,
                        next_pos + 1
                    ),
                    arg.range(),
                ));
            }
        }
    }

    for (param_idx, bound_slot) in bound.iter().enumerate().take(total) {
        if bound_slot.is_none() && !product.defaulted_parameters.contains(&(param_idx as u32)) {
            let p = &signature.parameters[param_idx];
            let display = p.external_label.as_deref().unwrap_or(p.local_name.as_ref());
            errors.push((format!("missing required argument `{display}` for `{}`", owner.name), range));
        }
    }

    if !errors.is_empty() {
        for (msg, err_range) in errors {
            ctx.emit_diagnostic(SemanticDiagnostic::error_in(
                ctx.current_module.clone(),
                DiagnosticCode::ArgumentMismatch,
                msg,
                err_range,
            ));
        }
        for arg in arguments {
            if !is_explicit_default_argument(arg)
                && let Some(expr) = arg.expression()
            {
                let _ = analyze_expression(ctx, expr, &ExpectedType::None);
            }
        }
        return Some(TypedExpression::unknown(UnknownReason::SuppressedByInvalidCause));
    }

    let factory = product.factory;
    ctx.record_semantic_dependency(crate::checker::analysis::SemanticDependency::ConstructorInitialization(owner.clone()));
    ctx.record_explicit_callable_selection(&factory);
    let projected = crate::checker::declaration_signature::project_semantic_signature(&signature);
    ctx.record_consumed_callable_signature(&factory, &projected);

    let mut filtered_params = Vec::with_capacity(supplied_pairs.len());
    let mut filtered_slots = Vec::with_capacity(supplied_pairs.len());
    let mut filtered_args = Vec::with_capacity(supplied_pairs.len());
    for &(arg_idx, param_idx) in &supplied_pairs {
        let param = projected.parameters[param_idx].clone();
        if let Some(ref label) = param.external_label {
            filtered_slots.push(SelectorSlot::Label(label.clone()));
        } else {
            filtered_slots.push(SelectorSlot::Positional);
        }
        filtered_params.push(param);
        filtered_args.push(arguments[arg_idx]);
    }
    let filtered_selector = Selector::method("call", filtered_slots).unwrap_or_else(|_| projected.selector.clone());
    let mut filtered_signature = projected;
    filtered_signature.selector = filtered_selector;
    filtered_signature.parameters = filtered_params;

    let receiver_form = primary_constructor_receiver_form(ctx, owner, class_form);
    let mut target = specialize_class_side_target(ctx, CallableApplicationTarget::exact(factory, filtered_signature), Some(receiver_form));
    if receiver_form == class_form
        && let Some(fixed_generics) = primary_constructor_fixed_generics(ctx, owner, receiver_form)
    {
        target = target.with_fixed_generics(fixed_generics);
    }
    target.signature.return_type = specialize_class_side_member_knowledge(ctx, Some(receiver_form), owner, target.signature.return_type.clone());
    let premise = CallPremise::established(TypeKnowledge::established(class_object_type, EvidenceOrigin::DeclarationSemantics));
    Some(apply_resolved_callable(ctx, &target, &premise, &filtered_args, expected, range).into())
}

fn primary_constructor_fixed_generics(
    ctx: &CheckingContext<'_>,
    owner: &DeclarationId,
    receiver_form: TypeId,
) -> Option<Vec<(crate::types::id::TypeParameterId, TypeId)>> {
    let (_, arguments) = ctx.store.applied_nominal_static_parts(receiver_form)?;
    let mut fixed = Vec::new();
    for (index, argument) in arguments.iter().enumerate() {
        let parameter = ctx
            .store
            .find_type_parameter_id(&crate::types::parameter::TypeParameterOwner::Declaration(owner.clone()), index as u32)?;
        if let crate::types::store::StaticArgument::Term(ty) = argument {
            fixed.push((parameter, *ty));
        } else {
            return None;
        }
    }
    Some(fixed)
}

/// Keeps declaration parameters in the receiver form while specializing a
/// primary factory's `Self` result. For a raw generic class name, the identity
/// application leaves those parameters available to ordinary call inference;
/// specializing `Self` directly against the bare nominal would erase them
/// before argument inference runs.
fn primary_constructor_receiver_form(ctx: &mut CheckingContext<'_>, owner: &DeclarationId, class_form: TypeId) -> TypeId {
    if !matches!(ctx.store.get(class_form), TypeData::Nominal { declaration } if declaration == owner) {
        return class_form;
    }
    let Some(generics) = ctx.declaration_generic_signature(owner) else {
        return class_form;
    };
    if generics.parameters.is_empty() {
        return class_form;
    }

    let mut arguments = Vec::with_capacity(generics.parameters.len());
    for &parameter in generics.parameters.iter() {
        let parameter_data = ctx.store.type_parameter(parameter).clone();
        if parameter_data.kind == crate::types::id::KindId::RECORD_ROW
            || parameter_data.value_classifier.is_some()
            || parameter_data.mode != crate::types::parameter::GenericParameterMode::Single
        {
            return class_form;
        }
        arguments.push(crate::types::store::StaticArgument::Term(ctx.store.parameter_form(parameter)));
    }

    ctx.store.apply_static_form(class_form, &arguments).unwrap_or(class_form)
}

/// A bare grouping trait in a handler means the dispatchable existential.
/// The normal formation and expression indexes own the resulting descriptor.
fn handler_target_expression(ctx: &mut CheckingContext<'_>, target: &Expr) -> Option<Expr> {
    let Expr::TypeForm(annotation) = target else { return None };
    let TypeAnnotationExpr::Reference(name) = &annotation.expr else { return None };
    let members = name.members.iter().map(|m| m.name.clone()).collect::<Vec<_>>();
    // A handler can name either a nominal type or a grouping trait. Track
    // the actual name owner before probing its kind. A nominal type never
    // publishes a TraitHeader for the body query to wait on.
    let declaration = ctx.resolver.resolve_type_name(&ctx.current_module, &name.root, &members)?;
    ctx.resolver.static_case_tracking().resolve_trait_header(&declaration)?;
    let range = annotation.range;
    let trait_ref = telos_ast::ast::TraitRequirementSyntax {
        trait_type: (**annotation).clone(),
        associated_specializations: Vec::new(),
        range,
    };
    Some(Expr::TypeForm(Box::new(TypeAnnotation {
        expr: TypeAnnotationExpr::Existential {
            trait_ref: Box::new(trait_ref),
            range,
        },
        range,
    })))
}

fn control_result(ctx: &CheckingContext<'_>, typed: &TypedExpression) -> Option<TypeId> {
    let TypeData::Callable(signature) = ctx.store.get(typed.knowledge.ty()?) else {
        return None;
    };
    Some(signature.return_type)
}

/// Consecutive clauses share the try start. A written nested try has
/// its own start and can protect the result of a preceding catch-all.
fn follows_root_handler(ctx: &CheckingContext<'_>, call: &MethodCallExpr) -> bool {
    let Expr::Block(wrapper) = &call.object else { return false };
    let [
        Statement::Expr {
            expr: Expr::MethodCall(inner), ..
        },
    ] = wrapper.body.as_slice()
    else {
        return false;
    };
    if !wrapper.expr_body || inner.method != "on" || inner.range.start != call.range.start {
        return false;
    }
    let Some(PackItem::Positional {
        expr: Expr::TypeForm(form), ..
    }) = inner.args.first()
    else {
        return false;
    };
    let Some(id) = ctx.expression_id_for_static_range(form.range) else {
        return false;
    };
    let Some(SemanticDenotation::TypeForm(ty)) = ctx.expressions.get(&id).and_then(|e| e.denotation.as_ref()) else {
        return false;
    };
    ctx.store.nominal_origin_declaration(*ty) == Some(&crate::core_surface::universe_declaration(telos_native_meta::UniverseKey::Error))
        || matches!(ctx.store.get(*ty), TypeData::Existential { trait_ref, .. } if *trait_ref == crate::core_surface::registered_error_trait())
}

fn synthesize_handler(ctx: &mut CheckingContext<'_>, body: &TypedExpression, target: &Expr, handler: &Expr) -> TypedExpression {
    if let Expr::TypeForm(annotation) = target
        && let TypeAnnotationExpr::Reference(name) = &annotation.expr
        && name.is_bare()
        && let Some(binding) = ctx.lookup_binding_info(&name.root)
        && !ctx.is_static_binding(binding.id)
    {
        ctx.emit_diagnostic(SemanticDiagnostic::error_in(
            ctx.current_module.clone(),
            DiagnosticCode::TypeTestInvalidTargetKind,
            "a value binding cannot stand in for a static handler target",
            annotation.range,
        ));
    }
    let contextual = handler_target_expression(ctx, target);
    let checked = analyze_expression(ctx, contextual.as_ref().unwrap_or(target), &ExpectedType::None);
    let catch_all = matches!(target, Expr::CatchAllTarget { .. });
    let payload = match checked.denotation {
        _ if catch_all => None,
        Some(SemanticDenotation::TypeForm(ty)) => super::type_test::check_handler_target(ctx, ty, target.range(), checked.expression_id).then_some(ty),
        _ => {
            ctx.emit_diagnostic(SemanticDiagnostic::error_in(
                ctx.current_module.clone(),
                DiagnosticCode::TypeTestInvalidTargetKind,
                "handler target must be a statically testable type",
                target.range(),
            ));
            None
        }
    };
    let raised = ctx.store.nominal(crate::core_surface::raised_declaration());
    let depth = ctx.handler_binders.len();
    if let Expr::Block(block) = handler {
        if !(1..=2).contains(&block.params.fixed.len()) || block.params.positional_rest.is_some() {
            ctx.emit_diagnostic(SemanticDiagnostic::error_in(
                ctx.current_module.clone(),
                DiagnosticCode::CallShapeMismatch,
                "a handler takes the error and optionally its Raised occurrence",
                block.range,
            ));
        }
        for (index, param) in block.params.fixed.iter().enumerate().take(2) {
            let input = if index == 0 { payload } else { Some(raised) };
            if param.annotation.is_none() || (index == 0 && matches!(target, Expr::TypeForm(ann) if param.annotation.as_ref() == Some(ann))) {
                if input.is_some() || catch_all {
                    ctx.handler_binders.push((param.range, input));
                }
            }
        }
    }
    let callback = analyze_expression(ctx, handler, &ExpectedType::None);
    ctx.handler_binders.truncate(depth);
    if let Some(ty) = callback.knowledge.ty()
        && let TypeData::Callable(signature) = ctx.store.get(ty).clone()
    {
        let params = &signature.parameters;
        if !(1..=2).contains(&params.len()) || params.iter().any(|p| p.label.is_some() || p.rest != telos_ast::ast::RestMode::None) {
            if !matches!(handler, Expr::Block(_)) {
                ctx.emit_diagnostic(SemanticDiagnostic::error_in(
                    ctx.current_module.clone(),
                    DiagnosticCode::CallShapeMismatch,
                    "a handler takes one or two positional arguments",
                    handler.range(),
                ));
            }
        } else {
            for (param, actual) in params.iter().zip([payload, Some(raised)]) {
                if let Some(actual) = actual
                    && actual != param.ty
                    && !ctx.check_subtype_with_control(actual, param.ty).is_proven()
                {
                    ctx.emit_diagnostic(SemanticDiagnostic::error_in(
                        ctx.current_module.clone(),
                        DiagnosticCode::TypeMismatch,
                        "handler parameter cannot receive the matched value or occurrence",
                        handler.range(),
                    ));
                }
            }
        }
    }
    let mut result = match (control_result(ctx, body), control_result(ctx, &callback)) {
        (Some(a), Some(b)) => {
            let joined = crate::types::evidence::join_type_knowledge(
                ctx.store,
                [a, b]
                    .into_iter()
                    .map(|ty| TypeKnowledge::assumed(ty, EvidenceOrigin::ContextualDerivation))
                    .collect::<Vec<_>>(),
            );
            TypedExpression::new(joined)
        }
        _ => TypedExpression::new(TypeKnowledge::Dynamic(DynamicReason::ExplicitEscape)),
    };
    result.causal_invalidity = checked.causal_invalidity.join(callback.causal_invalidity);
    result
}

/// Analyzes explicit control-method sends using their block bodies as executable
/// flow while preserving ordinary message-send identity. Plain source `while`
/// is analyzed separately from this compatibility path. A paired
/// `ifTrue(_:ifFalse:)` is structured only for a receiver proven to be the
/// canonical Bool type; other same-named sends fall through to normal dispatch.
fn synthesize_control_method_call(
    ctx: &mut CheckingContext<'_>,
    call: &MethodCallExpr,
    expected: &ExpectedType,
    receiver_typed: &TypedExpression,
) -> Option<TypedExpression> {
    let positional_block = |index: usize| -> Option<&telos_ast::ast::BlockExpr> {
        call.args
            .iter()
            .filter_map(|arg| match arg {
                PackItem::Positional { expr: Expr::Block(block), .. } => Some(block.as_ref()),
                _ => None,
            })
            .nth(index)
    };
    let labeled_block = |label: &str| -> Option<&telos_ast::ast::BlockExpr> {
        call.args.iter().find_map(|arg| match arg {
            PackItem::Labeled {
                label: PackLabel::Static { text, .. },
                value: Expr::Block(block),
                ..
            } if text == label => Some(block.as_ref()),
            _ => None,
        })
    };

    // Classifying a send must not read Bool's shell: only a real Bool receiver
    // depends on Bool, and that receiver has already recorded the dependency.
    let receiver_is_bool = receiver_typed
        .knowledge
        .ty()
        .is_some_and(|receiver_ty| matches!(ctx.store.get(receiver_ty), TypeData::Nominal { declaration } if *declaration == ctx.core_ids.bool_));
    let receiver_is_literal_block = matches!(&call.object, Expr::Block(_));

    let closure = receiver_is_literal_block
        || receiver_typed
            .knowledge
            .ty()
            .is_some_and(|ty| matches!(ctx.store.get(ty), TypeData::Callable(_)) || ctx.store.nominal_origin_declaration(ty) == Some(&ctx.core_ids.closure));
    if closure && call.type_arguments.is_none() {
        match (call.method.as_str(), call.args.as_slice()) {
            ("on", [PackItem::Positional { expr: target, .. }, PackItem::Positional { expr: handler, .. }]) => {
                if follows_root_handler(ctx, call) {
                    ctx.emit_diagnostic(SemanticDiagnostic::error_in(
                        ctx.current_module.clone(),
                        DiagnosticCode::CallShapeMismatch,
                        "handler follows a catch-all; nest another try to handle the handler",
                        call.method_range.unwrap_or(call.range),
                    ));
                }
                return Some(synthesize_handler(ctx, receiver_typed, target, handler));
            }
            ("ensure", [PackItem::Positional { expr: cleanup, .. }]) => {
                let callback = analyze_expression(ctx, cleanup, &ExpectedType::None);
                let discard_range = match cleanup {
                    Expr::Block(block) => match block.body.last() {
                        Some(Statement::Expr { expr, .. }) => expr.range(),
                        Some(Statement::Return(ret)) => ret.value.as_ref().map_or(ret.range, |value| value.range()),
                        _ => block.range,
                    },
                    _ => cleanup.range(),
                };
                super::statement::warn_discarded_result(ctx, control_result(ctx, &callback), discard_range, true);
                let mut result = match control_result(ctx, receiver_typed) {
                    Some(ty) => TypedExpression::established(ty, EvidenceOrigin::ContextualDerivation, call.range),
                    None => TypedExpression::new(TypeKnowledge::Dynamic(DynamicReason::ExplicitEscape)),
                };
                result.causal_invalidity = callback.causal_invalidity;
                return Some(result);
            }
            _ => {}
        }
    }
    match call.method.as_str() {
        "ifTrue" if receiver_is_bool => {
            let then_block = positional_block(0)?;
            let else_block = labeled_block("ifFalse");
            let branch_result = super::control::analyze_branch_pair(
                ctx,
                &call.object,
                receiver_typed,
                &then_block.body,
                then_block.range,
                else_block.map(|b| (b.body.as_slice(), b.range)),
                call.range,
                expected,
            );
            Some(branch_result.typed)
        }
        "whileTrue" if receiver_is_literal_block => {
            let body = positional_block(0)?;
            let condition_block = match &call.object {
                Expr::Block(b) => b.as_ref(),
                _ => return None,
            };
            let expected_bool = ctx
                .core_type(&ctx.core_ids.bool_.clone())
                .map(|ty| ExpectedType::proper_from(ty, crate::checker::expected::ExpectationOrigin::ExplicitCheck))
                .unwrap_or_default();

            let before = ctx.flow.clone();

            let condition_expr = condition_block.body.last().and_then(|s| match s {
                Statement::Expr { expr, .. } => Some(expr),
                _ => None,
            });

            let evaluate_step =
                |step_ctx: &mut CheckingContext<'_>, current_header: &FlowState| -> (Option<FlowState>, FlowState, Vec<FlowState>, CausalInvalidity) {
                    step_ctx.flow = current_header.clone();
                    let cond_res = super::control::analyze_executable_region(step_ctx, &condition_block.body, condition_block.range, &expected_bool);
                    if !cond_res.completes_normally() {
                        return (None, FlowState::unreachable(), Vec::new(), cond_res.causal_invalidity);
                    }

                    let (when_true, when_false) = if let (Some(cond_expr), Some(cond_typed)) = (condition_expr, &cond_res.value) {
                        step_ctx.flow = cond_res.flow.clone();
                        let split = super::control::analyze_condition_split_with_typed(step_ctx, cond_expr, cond_typed.clone());
                        (split.when_true, split.when_false)
                    } else {
                        (cond_res.flow.clone(), cond_res.flow.clone())
                    };

                    if !when_true.is_reachable() {
                        return (None, when_false, Vec::new(), cond_res.causal_invalidity);
                    }

                    step_ctx.flow = when_true;
                    step_ctx.push_loop_frame();
                    let body_res = super::control::analyze_executable_region(step_ctx, &body.body, body.range, &ExpectedType::None);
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

                    (backedge, when_false, breaks, cond_res.causal_invalidity.join(body_res.causal_invalidity))
                };

            let fixpoint = match super::loop_analysis::solve_loop_header(ctx, &before, |probe_ctx, current_header| {
                let (backedge, _false_exit, breaks, _causal) = evaluate_step(probe_ctx, current_header);
                super::loop_analysis::LoopStepResult {
                    normal_backedge: backedge,
                    continues: Vec::new(),
                    breaks,
                }
            }) {
                Ok(fp) => fp,
                Err(failure) => {
                    let status = ctx.publish_flow_join_failure(failure, call.range);
                    let mut typed = TypedExpression::established(ctx.store.unit(), EvidenceOrigin::Flow, call.range);
                    typed.status = status;
                    return Some(typed);
                }
            };

            // Final real pass at stable header
            let (_backedge, when_false, mut breaks, causal) = evaluate_step(ctx, &fixpoint.header);

            let condition_true_facts = condition_expr
                .map(|condition| crate::checker::flow::extract_flow_proof_facts(ctx, condition, true))
                .unwrap_or_default();
            for break_flow in &mut breaks {
                super::control::discard_loop_condition_positive_facts(break_flow, &before, &condition_true_facts);
            }

            let mut exit_states = Vec::new();
            if when_false.is_reachable() {
                exit_states.push(when_false);
            }
            for brk in breaks {
                if brk.is_reachable() {
                    exit_states.push(brk);
                }
            }

            let join_status = if exit_states.is_empty() {
                ctx.flow = FlowState::unreachable();
                None
            } else if exit_states.len() == 1 {
                ctx.flow = exit_states.pop().unwrap();
                None
            } else {
                match ctx.join_flow_states(&exit_states) {
                    Ok(flow) => {
                        ctx.flow = flow;
                        None
                    }
                    Err(failure) => Some(ctx.publish_flow_join_failure(failure, call.range)),
                }
            };

            let mut typed = TypedExpression::established(ctx.store.unit(), EvidenceOrigin::Flow, call.range);
            if let Some(status) = join_status {
                typed.status = status;
            }
            typed.causal_invalidity = causal;
            Some(typed)
        }
        _ => None,
    }
}

/// Analyzes plain `while` from its explicit semantic identity. The loop header
/// is solved by the shared checker fixed-point engine; the source spelling of
/// an explicit `whileTrue` send remains a separate method-call path.
fn synthesize_while_expr(ctx: &mut CheckingContext<'_>, while_expr: &telos_ast::ast::WhileExpr) -> TypedExpression {
    let expected_bool = ctx
        .core_type(&ctx.core_ids.bool_.clone())
        .map(|ty| ExpectedType::proper_from(ty, crate::checker::expected::ExpectationOrigin::ExplicitCheck))
        .unwrap_or_default();
    let before = ctx.flow.clone();

    let evaluate_step = |step_ctx: &mut CheckingContext<'_>, current_header: &FlowState| -> (Option<FlowState>, FlowState, Vec<FlowState>, CausalInvalidity) {
        step_ctx.flow = current_header.clone();
        let cond_typed = analyze_expression(step_ctx, &while_expr.condition, &expected_bool);
        let cond_typed = match (expected_bool.ty(), cond_typed.knowledge.ty()) {
            (Some(expected_ty), Some(actual_ty)) if expected_ty != actual_ty => check_typed_expr(step_ctx, &while_expr.condition, &expected_bool),
            _ => cond_typed,
        };
        let condition_flow = step_ctx.flow.clone();
        if !condition_flow.is_reachable() {
            return (None, FlowState::unreachable(), Vec::new(), cond_typed.causal_invalidity);
        }

        step_ctx.flow = condition_flow;
        let split = super::control::analyze_condition_split_with_typed(step_ctx, &while_expr.condition, cond_typed.clone());
        let when_true = split.when_true;
        let when_false = split.when_false;

        if !when_true.is_reachable() {
            return (None, when_false, Vec::new(), cond_typed.causal_invalidity);
        }

        step_ctx.flow = when_true;
        step_ctx.push_loop_frame();
        let body_res = super::control::analyze_branch(step_ctx, &while_expr.body, &ExpectedType::None);
        let body_flow = step_ctx.flow.clone();
        let loop_frame = step_ctx.pop_loop_frame();
        let normal_backedge = if body_res.completes_normally() { Some(body_flow) } else { None };
        let mut continues = loop_frame.continues;
        continues.extend(normal_backedge);
        let backedge = if continues.is_empty() {
            None
        } else if continues.len() == 1 {
            continues.pop()
        } else {
            step_ctx.join_flow_states(&continues).ok()
        };

        (
            backedge,
            when_false,
            loop_frame.breaks,
            cond_typed.causal_invalidity.join(body_res.causal_invalidity),
        )
    };

    let fixpoint = match super::loop_analysis::solve_loop_header(ctx, &before, |probe_ctx, current_header| {
        let (backedge, _false_exit, breaks, _causal) = evaluate_step(probe_ctx, current_header);
        super::loop_analysis::LoopStepResult {
            normal_backedge: backedge,
            continues: Vec::new(),
            breaks,
        }
    }) {
        Ok(fixpoint) => fixpoint,
        Err(failure) => {
            let status = ctx.publish_flow_join_failure(failure, while_expr.range);
            let mut typed = TypedExpression::established(ctx.store.unit(), EvidenceOrigin::Flow, while_expr.range);
            typed.status = status;
            return typed;
        }
    };

    let (_backedge, when_false, mut breaks, causal) = evaluate_step(ctx, &fixpoint.header);
    let condition_true_facts = crate::checker::flow::extract_flow_proof_facts(ctx, &while_expr.condition, true);
    for break_flow in &mut breaks {
        super::control::discard_loop_condition_positive_facts(break_flow, &before, &condition_true_facts);
    }
    let mut exit_states = Vec::new();
    if when_false.is_reachable() {
        exit_states.push(when_false);
    }
    exit_states.extend(breaks.into_iter().filter(FlowState::is_reachable));

    let join_status = if exit_states.is_empty() {
        ctx.flow = FlowState::unreachable();
        None
    } else if exit_states.len() == 1 {
        ctx.flow = exit_states.pop().expect("single while exit state exists");
        None
    } else {
        match ctx.join_flow_states(&exit_states) {
            Ok(flow) => {
                ctx.flow = flow;
                None
            }
            Err(failure) => Some(ctx.publish_flow_join_failure(failure, while_expr.range)),
        }
    };

    let mut typed = TypedExpression::established(ctx.store.unit(), EvidenceOrigin::Flow, while_expr.range);
    if let Some(status) = join_status {
        typed.status = status;
    }
    typed.causal_invalidity = causal;
    typed
}

/// Prelude case constructors: an otherwise unbound `Some` or `None` with no
/// contextual owner elaborates exactly as `Option::Some` / `Option::None`.
/// Locals, imports, module declarations, contextual owners, and implicit
/// receiver getters are consulted first, so any of them shadows the prelude.
fn synthesize_prelude_option_variant(
    ctx: &mut CheckingContext<'_>,
    name: &str,
    args: Option<&Vec<PackItem>>,
    expected: &ExpectedType,
    range: SourceRange,
) -> Option<TypedExpression> {
    if !matches!(name, "Some" | "None") {
        return None;
    }
    let option = crate::core_surface::identity::universe_declaration(telos_native_meta::UniverseKey::Option);
    let owner_type = ctx.declaration_info(&option)?.form;
    Some(apply_contextual_variant(ctx, name, args, expected, owner_type, range))
}

/// Context supplies owners; spelling only selects members within those owners.
/// Reuse qualified elaboration so shorthand publishes identical semantic targets.
fn synthesize_contextual_variant(
    ctx: &mut CheckingContext<'_>,
    name: &str,
    selector: &Selector,
    args: Option<&Vec<PackItem>>,
    expected: &ExpectedType,
    range: SourceRange,
) -> Option<TypedExpression> {
    let mut owners = super::contextual_variant::expected_owners(ctx, expected);
    owners.retain(|owner| ctx.enum_table.is_some_and(|table| table.enums.contains_key(&owner.owner)));
    if owners.is_empty() {
        return None;
    }
    let (mut candidates, refuted) = super::contextual_variant::discover(ctx, &owners, |info| info.id.selector == *selector);
    let discovered = candidates.len();
    if candidates.len() > 1 {
        candidates.retain(|candidate| {
            let contradicted = ctx.run_candidate_probe(|probe| {
                let inherited = probe.expressions.keys().copied().collect::<std::collections::BTreeSet<_>>();
                let result = apply_contextual_variant(probe, name, args, &candidate.owner.expected, candidate.owner.owner_type, range);
                // Only an established contradiction eliminates an interpretation.
                // Failed/blocked analysis is not negative evidence.
                let unresolved = |status: &AnalysisStatus| {
                    matches!(
                        status,
                        AnalysisStatus::Blocked(_)
                            | AnalysisStatus::Suppressed(_)
                            | AnalysisStatus::DynamicBoundary(_)
                            | AnalysisStatus::Cancelled
                            | AnalysisStatus::BudgetExceeded(_)
                            | AnalysisStatus::InternalFailure(_)
                    )
                };
                let blocked = probe.terminal_status.is_some()
                    || unresolved(&result.status)
                    || probe
                        .expressions
                        .iter()
                        .any(|(id, expression)| !inherited.contains(id) && unresolved(&expression.status))
                    || probe.diagnostics.iter().any(|diagnostic| {
                        matches!(
                            diagnostic.code,
                            DiagnosticCode::AnalysisBlocked | DiagnosticCode::AnalysisBudgetExceeded | DiagnosticCode::AnalysisInternalFailure
                        )
                    });
                let contradiction = probe.diagnostics.iter().any(|diagnostic| {
                    matches!(
                        diagnostic.code,
                        DiagnosticCode::ArgumentMismatch
                            | DiagnosticCode::TypeMismatch
                            | DiagnosticCode::GenericInferenceConflict
                            | DiagnosticCode::GenericConstraintUnsatisfied
                            | DiagnosticCode::AssociatedGenericOwnerConflict
                            | DiagnosticCode::AssociatedGadtOwnerConflict
                            | DiagnosticCode::AssociatedFamilyInaccessible
                            | DiagnosticCode::AssociatedMemberInaccessible
                            | DiagnosticCode::MemberInaccessible
                    )
                });
                !blocked && contradiction
            });
            !contradicted
        });
    }
    if candidates.is_empty() {
        // Contextual inference only claims the bare name when an exact case
        // exists. Keep refuted or otherwise discovered cases terminal; a
        // genuine no-case miss may still denote an implicit receiver getter.
        if args.is_none()
            && discovered == 0
            && !refuted
            && let Some(result) = synthesize_implicit_self_getter(ctx, name, expected, range)
        {
            return Some(result);
        }
        ctx.emit_diagnostic(SemanticDiagnostic::error_in(
            ctx.current_module.clone(),
            if discovered > 0 {
                DiagnosticCode::ArgumentMismatch
            } else if refuted {
                DiagnosticCode::AssociatedGadtOwnerConflict
            } else if args.is_some() {
                DiagnosticCode::AssociatedCallShapeMissing
            } else {
                DiagnosticCode::AssociatedMemberMissing
            },
            if discovered > 0 {
                format!("no contextual specialization of `{selector}` accepts these arguments; qualify the intended owner to inspect its requirements")
            } else if refuted {
                format!("variant `{selector}` cannot inhabit the expected owner specialization; its case constraints conflict")
            } else {
                format!(
                    "no variant matching `{selector}` in expected owner(s) {}; check the case name, arguments and labels",
                    owners.iter().map(|owner| owner.owner.name.to_string()).collect::<Vec<_>>().join(", ")
                )
            },
            range,
        ));
        return Some(TypedExpression::unknown(UnknownReason::UncheckedExpression));
    }
    if candidates.len() > 1 {
        ctx.emit_diagnostic(SemanticDiagnostic::error_in(
            ctx.current_module.clone(),
            DiagnosticCode::AssociatedCallAmbiguous,
            format!(
                "contextual variant `{name}` is ambiguous between {}; qualify the variant with its owner",
                candidates
                    .iter()
                    .map(|candidate| format!("{}::{name}", ctx.store.format_type(candidate.owner.owner_type)))
                    .collect::<Vec<_>>()
                    .join(", ")
            ),
            range,
        ));
        return Some(TypedExpression::unknown(UnknownReason::UncheckedExpression));
    }
    let candidate = candidates.into_iter().next()?;
    debug_assert_eq!(candidate.variant.selector, *selector);
    // A single independently established owner does not require narrowing.
    // Retain the originating inference term and its query-local variables:
    // eagerly replacing them with a canonical owner type can manufacture
    // conflicting generic constraints (e.g. Some(value) in Option<T>).
    // With competing owner specializations, use the selected branch-specific
    // expectation to retain the candidate isolation contract.
    let application_expected = if owners.len() == 1 && discovered == 1 {
        expected
    } else {
        &candidate.owner.expected
    };
    Some(apply_contextual_variant(
        ctx,
        name,
        args,
        application_expected,
        candidate.owner.owner_type,
        range,
    ))
}

fn apply_contextual_variant(
    ctx: &mut CheckingContext<'_>,
    name: &str,
    args: Option<&Vec<PackItem>>,
    expected: &ExpectedType,
    owner_type: TypeId,
    range: SourceRange,
) -> TypedExpression {
    let Some(descriptor) = type_form_descriptor_type(ctx, owner_type) else {
        return TypedExpression::unknown(UnknownReason::UncheckedExpression);
    };
    let receiver =
        TypedExpression::established(descriptor, EvidenceOrigin::DeclarationSemantics, range).with_denotation(SemanticDenotation::TypeForm(owner_type));
    let syntax_receiver = Expr::Var {
        value: ctx
            .store
            .nominal_origin_declaration(owner_type)
            .map(|owner| owner.name.to_string())
            .unwrap_or_default(),
        range,
    };
    if let Some(args) = args {
        let invoke = AssociatedInvokeExpr {
            receiver: syntax_receiver,
            first_separator_range: range,
            base: name.to_string(),
            base_range: range,
            args: args.clone(),
            range,
        };
        synthesize_associated_invoke_with_receiver(ctx, &invoke, expected, receiver)
    } else {
        let lookup = AssociatedLookupExpr {
            receiver: syntax_receiver,
            first_separator_range: range,
            member: AssociatedMemberSyntax::Named(telos_ast::ast::AssociatedNamedMemberSyntax {
                base: name.to_string(),
                base_range: range,
                mode: AssociatedNamedMode::Getter,
                range,
            }),
            range,
        };
        synthesize_associated_lookup_with_receiver(ctx, &lookup, expected, receiver)
    }
}

/// Resolves a bare unresolved name as a getter send to the lexical receiver.
/// Ordinary lexical, module, type, and contextual-variant authority is checked
/// before this fallback is reached.
/// Returns the declaration whose members a bare name may reach through implicit
/// `self`. A conformance body has a receiver but no current class, so its
/// receiver's declaration comes from the impl target.
fn implicit_receiver_declaration(ctx: &CheckingContext<'_>) -> Option<DeclarationId> {
    ctx.current_class.clone().or_else(|| {
        let target = ctx
            .current_callable
            .as_ref()
            .filter(|callable| matches!(callable.owner, crate::identity::CallableOwnerId::Conformance(_)))
            .and(ctx.receiver_value_override)?;
        ctx.store.nominal_origin_declaration(target).cloned()
    })
}

/// Returns the type of the implicit receiver for a bare name, which is the type
/// `self` has in the same body. Inside `impl<T> Box<T>` that is `Box<T>` with the
/// impl's `T`, not the declaration's own parameter.
///
/// A declaration with pack-kinded parameters has no instance type here, so bare
/// names in its bodies stay unanalyzed even though `self` has a type.
fn implicit_receiver_type(ctx: &mut CheckingContext<'_>, declaration: &DeclarationId) -> Option<TypeId> {
    if ctx.current_side == DispatchSide::Class {
        if let Some(info) = ctx.declaration_info(declaration) {
            info.class_object_type
        } else {
            ctx.nominal_type_of(declaration)
        }
    } else {
        let declared = ctx.instance_type_of(declaration)?;
        Some(ctx.receiver_value_override.unwrap_or(declared))
    }
}

/// Returns what a data component read knows about its value.
fn data_component_read_knowledge(component: &crate::data_semantics::DataComponentSemantic, result_type: TypeId) -> TypeKnowledge {
    if component.declared_type.is_dynamic() {
        component.declared_type.to_knowledge()
    } else {
        TypeKnowledge::established(result_type, EvidenceOrigin::DeclarationSemantics)
    }
}

fn synthesize_implicit_self_getter(ctx: &mut CheckingContext<'_>, name: &str, expected: &ExpectedType, range: SourceRange) -> Option<TypedExpression> {
    let class_decl = implicit_receiver_declaration(ctx)?;
    let Some(receiver_ty) = implicit_receiver_type(ctx, &class_decl) else {
        return Some(TypedExpression::unknown(UnknownReason::SuppressedByInvalidCause));
    };
    let Ok(selector) = Selector::getter(name) else {
        return None;
    };

    // Expansion-only fields retain their specialization-local projection path.
    if ctx.current_side == DispatchSide::Instance
        && let Some(data_info) = ctx.data_info(&class_decl).cloned()
        && let Ok(shape) = crate::data_semantics::materialize_data_product_shape(ctx.store, &data_info, receiver_ty)
        && shape.state == crate::data_semantics::DataProductShapeState::Concrete
        && let Some((logical_index, component)) = shape.components.iter().enumerate().find(|(_, component)| {
            component.component.is_none()
                && (component.local_name.as_deref() == Some(name) || component.label.as_deref() == Some(name))
                && component.ty.is_some()
        })
        && let Some(result_type) = component.ty
    {
        let knowledge = TypeKnowledge::established(result_type, EvidenceOrigin::DeclarationSemantics);
        let typed = TypedExpression::new(knowledge);
        if let Some(expression) = ctx.current_expression_id() {
            ctx.record_associated_resolution(
                expression,
                AssociatedResolution {
                    owner_form: receiver_ty,
                    lookup_owner: class_decl.clone(),
                    family: None,
                    kind: AssociatedResolutionKind::DataExpansionField {
                        logical_index: logical_index as u32,
                        value_type: result_type,
                    },
                },
            );
        }
        return Some(typed);
    }

    let premise = CallPremise::established(TypeKnowledge::established(receiver_ty, EvidenceOrigin::DeclarationSemantics));
    let resolution = ctx.resolve_dispatch_target(receiver_ty, &selector, crate::dispatch::DispatchLookup::Normal);
    if !matches!(resolution, ResolvedDispatchResult::Missing { .. }) {
        ctx.stage_caller_surface(Some(receiver_ty));
    }
    match resolution {
        ResolvedDispatchResult::Found(resolved) => {
            let target = CallableApplicationTarget::from_dispatch(resolved);
            Some(apply_resolved_callable(ctx, &target, &premise, &[], expected, range).into())
        }
        ResolvedDispatchResult::Missing { .. } => None,
        ResolvedDispatchResult::Ambiguous(_) => {
            Some(analyze_unresolved_application(ctx, &premise, &[], UnresolvedApplicationReason::DispatchAmbiguous(range)).into())
        }
        ResolvedDispatchResult::TraitTerminal(terminal) => {
            Some(analyze_unresolved_application(ctx, &premise, &[], UnresolvedApplicationReason::TraitTerminal(terminal)).into())
        }
        ResolvedDispatchResult::Dynamic => Some(
            analyze_unresolved_application(
                ctx,
                &premise,
                &[],
                UnresolvedApplicationReason::PremiseDynamic(DynamicReason::RuntimeReflection),
            )
            .into(),
        ),
    }
}

/// Resolve a scalar rest extension of a missing exact module selector.
/// A declared minimum is the independent prefix of each lane, not a prefix
/// of the flattened physical selector. Probe only these possible minima so
/// both positive and negative discovery remain selector-scoped dependencies.
/// Imported capabilities still retain their existing exact precedence.
fn resolve_local_module_rest_extension(
    ctx: &mut CheckingContext<'_>,
    actual: &Selector,
) -> Result<Option<CallableApplicationTarget>, UnresolvedApplicationReason> {
    use crate::trait_dispatch::TraitDispatchTerminal;
    use crate::types::outcome::BlockReason;
    let module = ctx.current_module.clone();
    // No rest extension can be smaller than an empty exact selector.
    if actual.slots.is_empty() || !matches!(ctx.resolve_internal_module_route(&module, actual), ModuleRouteResolution::AvailableAbsent) {
        return Ok(None);
    }
    let positional = actual.slots.iter().take_while(|slot| **slot == SelectorSlot::Positional).count();
    let labels = &actual.slots[positional..];
    let mut selected = None;
    for fixed_pos in 0..=positional {
        for fixed_labels in 0..=labels.len() {
            if fixed_pos == positional && fixed_labels == labels.len() {
                continue;
            }
            ctx.control.relation(|budget, cancel| {
                if cancel.is_cancelled() {
                    return Err(UnresolvedApplicationReason::TraitTerminal(TraitDispatchTerminal::Cancelled));
                }
                budget
                    .charge_step()
                    .map_err(|report| UnresolvedApplicationReason::TraitTerminal(TraitDispatchTerminal::BudgetExceeded(report)))
            })?;
            let Ok(minimum) = Selector::new(
                actual.base.clone(),
                actual.kind,
                actual.slots[..fixed_pos]
                    .iter()
                    .chain(&labels[..fixed_labels])
                    .cloned()
                    .collect::<Vec<_>>()
                    .into_boxed_slice(),
            ) else {
                continue;
            };
            let route = match ctx.resolve_internal_module_route(&module, &minimum) {
                ModuleRouteResolution::AvailableAbsent => continue,
                ModuleRouteResolution::AvailablePresent(route) => route,
                ModuleRouteResolution::Unavailable => {
                    return Err(UnresolvedApplicationReason::TraitTerminal(TraitDispatchTerminal::Blocked(
                        BlockReason::UnavailableSemanticOwner(Box::new(crate::db::QueryKey::ModuleBehaviorRoute(module.clone(), minimum))),
                    )));
                }
            };
            let Some(callable) = route.callable().cloned() else {
                continue;
            };
            let Some(signature) = ctx.resolve_callable_signature(&callable) else {
                return Err(UnresolvedApplicationReason::TraitTerminal(TraitDispatchTerminal::Blocked(
                    BlockReason::UnavailableSemanticOwner(Box::new(crate::db::QueryKey::CallableSignature(callable))),
                )));
            };
            let signature = crate::checker::declaration_signature::project_semantic_signature(signature);
            if !signature.parameters.iter().any(|parameter| parameter.is_rest()) || !signature.accepts_selector(actual) {
                continue;
            }
            if selected.is_some() {
                // The runtime permits only one rest family per module/base.
                // Do not choose an arbitrary candidate if the source table is
                // temporarily inconsistent.
                return Err(UnresolvedApplicationReason::DispatchAmbiguous(SourceRange::default()));
            }
            selected = Some(CallableApplicationTarget::exact(callable, signature));
        }
    }
    Ok(selected)
}

fn try_resolve_prelude_family_call(ctx: &mut CheckingContext<'_>, call: &UnqualifiedCallExpr, expected: &ExpectedType) -> Option<TypedExpression> {
    let provider = match crate::prelude::PreludeFamilyMap::shared_canonical_universe().get(&call.name).cloned() {
        Some(provider) => provider,
        None if matches!(call.name.as_str(), "format" | "pformat") => {
            let console_mod = crate::console_intrinsic::ConsoleIntrinsicRegistry::canonical_module();
            let minimum_slots = if call.name == "format" { vec![] } else { vec![SelectorSlot::Positional] };
            let Ok(minimum) = Selector::method(&call.name, minimum_slots) else {
                return None;
            };
            let imported_matches = ctx
                .resolve_imported_capability(&call.name, &minimum)
                .is_some_and(|binding| match binding.target {
                    telos_modules::linker::SymbolicImportTarget::Function { provider, .. } => provider == console_mod,
                    _ => false,
                });
            if imported_matches {
                console_mod
            } else {
                return None;
            }
        }
        None => return None,
    };
    let arguments = application_arguments(&call.args);
    let provider_decl = crate::identity::module_behavior_declaration(provider.clone());
    let registry = crate::console_intrinsic::ConsoleIntrinsicRegistry::shared_canonical_universe();

    // Candidate 1: exact static call shape (e.g. `print(_)`, `dbg(_,label)`, `pprint(_,options)`).
    let mut candidate_callable: Option<crate::identity::CallableId> = None;
    if let StaticCallShape::Exact(slots) = static_call_shape(&arguments)
        && let Ok(selector) = Selector::method(&call.name, slots)
    {
        let exact = crate::identity::CallableId::new(provider_decl.clone(), selector, DispatchSide::Instance);
        if registry.get(&exact).is_some() && ctx.resolve_callable_signature(&exact).is_some() {
            candidate_callable = Some(exact);
        }
    }

    // Candidate 2: the family's unique rest/`**options` selector.
    if candidate_callable.is_none() {
        let fallback_slots: Option<Vec<SelectorSlot>> = match call.name.as_str() {
            "print" | "eprint" | "format" => Some(vec![]),
            "pprint" | "epprint" | "pformat" if !arguments.is_empty() => Some(vec![SelectorSlot::Positional]),
            "dbg" if arguments.len() >= 2 => Some(vec![SelectorSlot::Positional, SelectorSlot::Positional]),
            _ => None,
        };
        if let Some(slots) = fallback_slots
            && let Ok(selector) = Selector::method(&call.name, slots)
        {
            let rest = crate::identity::CallableId::new(provider_decl, selector, DispatchSide::Instance);
            if registry.get(&rest).is_some() && ctx.resolve_callable_signature(&rest).is_some() {
                candidate_callable = Some(rest);
            }
        }
    }

    let callable = candidate_callable?;
    let intrinsic_id = registry.get(&callable)?;
    let sig = ctx.resolve_callable_signature(&callable)?;
    let projected = crate::checker::declaration_signature::project_semantic_signature(sig);

    // Emit `lint.dbg_in_release` when `dbg(...)` is retained in Release/Unchecked builds.
    if matches!(
        intrinsic_id,
        crate::console_intrinsic::ConsoleIntrinsicId::DbgOne
            | crate::console_intrinsic::ConsoleIntrinsicId::DbgLabeled
            | crate::console_intrinsic::ConsoleIntrinsicId::DbgMany
    ) && matches!(
        ctx.execution_mode,
        crate::attribute_analysis::AttributeExecutionMode::Release | crate::attribute_analysis::AttributeExecutionMode::Unchecked
    ) {
        ctx.diagnostics
            .push(crate::console_intrinsic::dbg_in_release_warning(ctx.current_module.clone(), call.range));
    }

    // Validate static labeled `**options` keys, duplicates, and compile-time integer bounds.
    let allowed = intrinsic_id.allowed_options();
    if !allowed.is_empty() {
        let mut seen_labels = std::collections::BTreeSet::<&str>::new();
        for item in &call.args {
            if let telos_ast::ast::PackItem::Labeled {
                label: telos_ast::ast::PackLabel::Static { text, range },
                value,
                ..
            } = item
            {
                if !allowed.contains(&text.as_str()) {
                    let mut msg = format!("unknown option `{text}` for `{}`", call.name);
                    if let Some(suggestion) = intrinsic_id.suggest_option(text) {
                        msg.push_str(&format!("; did you mean `{suggestion}`?"));
                    }
                    ctx.diagnostics.push(crate::diagnostic::SemanticDiagnostic::error_in(
                        ctx.current_module.clone(),
                        crate::diagnostic::DiagnosticCode::InvalidIntrinsicOptionValue,
                        msg,
                        *range,
                    ));
                } else if !seen_labels.insert(text.as_str()) {
                    ctx.diagnostics.push(crate::diagnostic::SemanticDiagnostic::error_in(
                        ctx.current_module.clone(),
                        crate::diagnostic::DiagnosticCode::InvalidIntrinsicOptionValue,
                        format!("duplicate option `{text}` for `{}`", call.name),
                        *range,
                    ));
                } else if let Some(min_bound) = console_option_min_bound(text.as_str())
                    && let Some(val) = eval_static_option_int(value)
                    && val < min_bound
                {
                    ctx.diagnostics.push(crate::diagnostic::SemanticDiagnostic::error_in(
                        ctx.current_module.clone(),
                        crate::diagnostic::DiagnosticCode::InvalidIntrinsicOptionValue,
                        format!("option `{text}` for `{}` must be >= {min_bound} (got {val})", call.name),
                        value.range(),
                    ));
                }
            }
        }
    }

    let mut projected = projected;
    if intrinsic_id == crate::console_intrinsic::ConsoleIntrinsicId::DbgMany {
        // Synthesize concrete Tuple<T1, T2, ...> from positional arguments instead of
        // failing generic inference on the unlinked `<*Ts>` pack parameter.
        projected.generics = None;
    }

    let target = CallableApplicationTarget::exact(callable, projected);
    let premise = module_call_premise(ctx, &provider);
    let mut result = apply_resolved_callable(ctx, &target, &premise, &arguments, expected, call.range);

    if intrinsic_id == crate::console_intrinsic::ConsoleIntrinsicId::DbgMany {
        let mut elem_types = Vec::new();
        let mut all_known = true;
        for item in &call.args {
            if let telos_ast::ast::PackItem::Positional { expr, .. } = item {
                let maybe_ty = ctx
                    .expressions
                    .iter()
                    .rev()
                    .find(|(_, analysis)| analysis.range == expr.range())
                    .and_then(|(_, analysis)| analysis.knowledge.ty());
                if let Some(ty) = maybe_ty {
                    elem_types.push(crate::types::store::TupleTypeElement::unlabeled(ty));
                } else {
                    all_known = false;
                }
            }
        }
        if all_known && !elem_types.is_empty() {
            let tuple_ty = ctx.store.tuple(elem_types.into_boxed_slice());
            result.knowledge = result
                .knowledge
                .derive_known_type(tuple_ty, EvidenceOrigin::ContextualDerivation)
                .with_range(call.range);
        }
    }

    // Per-argument Display/Debug witness checking for positional arguments.
    let required_trait = if intrinsic_id.uses_display() { "Display" } else { "Debug" };
    for item in &call.args {
        let telos_ast::ast::PackItem::Positional { expr, .. } = item else {
            continue;
        };
        let Some(arg_knowledge) = ctx
            .expressions
            .iter()
            .rev()
            .find(|(_, analysis)| analysis.range == expr.range())
            .map(|(_, analysis)| analysis.knowledge.clone())
        else {
            continue;
        };
        if arg_knowledge.is_dynamic() {
            continue;
        }
        let Some(arg_ty) = arg_knowledge.ty() else {
            continue;
        };
        if let Some(false) = console_type_conforms_to_format_trait(ctx, arg_ty, required_trait) {
            let type_name = ctx.store.format_type(arg_ty);
            if let Some(diag) =
                crate::console_intrinsic::check_console_arg_witness(intrinsic_id, &type_name, false, false, ctx.current_module.clone(), expr.range())
            {
                ctx.diagnostics.push(diag);
            }
        }
    }

    Some(result.into())
}

fn console_option_min_bound(option: &str) -> Option<i128> {
    match option {
        "indent" | "depth" | "maxItems" | "maxStringLength" => Some(0),
        "width" => Some(1),
        _ => None,
    }
}

fn eval_static_option_int(expr: &Expr) -> Option<i128> {
    match expr {
        Expr::Int { digits, radix, .. } => {
            let cleaned: String = digits.chars().filter(|&c| c != '_').collect();
            i128::from_str_radix(&cleaned, *radix).ok()
        }
        Expr::Unary(unary) if matches!(unary.op, telos_ast::ast::UnaryOp::Minus) => eval_static_option_int(&unary.expr)?.checked_neg(),
        Expr::Unary(unary) if matches!(unary.op, telos_ast::ast::UnaryOp::Plus) => eval_static_option_int(&unary.expr),
        _ => None,
    }
}

fn console_nominal_leaf_name(store: &TypeStore, ty: TypeId) -> Option<&str> {
    match store.get(ty) {
        TypeData::Nominal { declaration } => Some(declaration.name.as_ref()),
        TypeData::Applied { origin, .. } => console_nominal_leaf_name(store, *origin),
        _ => None,
    }
}

fn console_type_conforms_to_format_trait(ctx: &mut CheckingContext<'_>, ty: TypeId, trait_name: &str) -> Option<bool> {
    let format_module = crate::core_surface::universe_module(&["text", "format"]);
    let trait_decl = DeclarationId::new(format_module, trait_name.into());

    match ctx.store.get(ty) {
        TypeData::Nominal { .. } | TypeData::Applied { .. } | TypeData::ExactCase { .. } | TypeData::Unit | TypeData::Tuple(_) | TypeData::Record(_) => {}
        TypeData::Existential { trait_ref, .. } => {
            if trait_ref.declaration == trait_decl {
                return Some(true);
            }
        }
        _ => return None,
    }

    if trait_name == "Debug" {
        return Some(true);
    }

    if trait_name == "Display" {
        match ctx.store.get(ty).clone() {
            TypeData::Applied { .. } => {
                if matches!(console_nominal_leaf_name(ctx.store, ty), Some("Option" | "Array")) {
                    return Some(true);
                }
            }
            TypeData::ExactCase { enum_type, .. } => {
                if console_nominal_leaf_name(ctx.store, enum_type) == Some("Option") {
                    return Some(true);
                }
            }
            TypeData::Tuple(elems) => {
                let all_display = elems
                    .elements
                    .iter()
                    .all(|e| console_type_conforms_to_format_trait(ctx, e.ty, "Display") != Some(false));
                return Some(all_display);
            }
            _ => {}
        }
    }

    let authority = ctx.hierarchy.trait_authority()?;
    if !authority.trait_surfaces.contains(&trait_decl) {
        return None;
    }
    let trait_ref = crate::traits::TraitRef {
        declaration: trait_decl,
        arguments: Box::new([]),
    };
    let mut budget = ctx.control.budget.borrow_mut();
    let mut peak = 0u16;
    let resolution = crate::impls::resolve_conformance_evidence_with_control(
        authority.conformance_index,
        authority.witness_plans,
        authority.trait_surfaces,
        authority.declarations,
        ctx.store,
        &ctx.hierarchy,
        ty,
        &trait_ref,
        &mut budget,
        &ctx.control.cancellation,
        0,
        &mut peak,
        false,
    );
    match resolution {
        crate::impls::ConformanceResolution::Proven(_) => Some(true),
        crate::impls::ConformanceResolution::NotDeclared | crate::impls::ConformanceResolution::Incomplete(_) => Some(false),
        _ => None,
    }
}

fn validate_interpolation_format_spec(ctx: &mut CheckingContext<'_>, spec_str: &str, recv_typed: &TypedExpression, range: SourceRange) {
    use crate::console_intrinsic::{FormatSpec, FormatType};
    let spec = match FormatSpec::parse(spec_str) {
        Ok(parsed) => parsed,
        Err(err) => {
            ctx.diagnostics.push(SemanticDiagnostic::error_in(
                ctx.current_module.clone(),
                DiagnosticCode::InvalidIntrinsicOptionValue,
                format!("invalid format specifier `{spec_str}` in string interpolation: {err}"),
                range,
            ));
            return;
        }
    };
    if recv_typed.knowledge.is_dynamic() {
        return;
    }
    let Some(recv_ty) = recv_typed.knowledge.ty() else {
        return;
    };
    let leaf = console_nominal_leaf_name(ctx.store, recv_ty);
    let is_int = matches!(leaf, Some("Int" | "LargeInt"));
    let is_float = matches!(leaf, Some("Float"));
    let is_numeric = is_int || is_float;
    let is_string = matches!(leaf, Some("String" | "Substring"));
    let is_concrete_nominal = leaf.is_some() || matches!(ctx.store.get(recv_ty), TypeData::Unit | TypeData::Tuple(_) | TypeData::Record(_));
    let type_name = ctx.store.format_type(recv_ty);

    let push_illegal_flag = |ctx: &mut CheckingContext<'_>, flag: &str| {
        ctx.diagnostics.push(SemanticDiagnostic::error_in(
            ctx.current_module.clone(),
            DiagnosticCode::InvalidIntrinsicOptionValue,
            format!("format flag `{flag}` is not supported for type `{type_name}` with specifier `:{spec_str}`"),
            range,
        ));
    };

    let required_trait = spec.fmt_type.trait_name();
    let builtin_satisfied = match spec.fmt_type {
        FormatType::Default => {
            if spec.alternate {
                push_illegal_flag(ctx, "#");
            }
            if spec.sign.is_some() && is_concrete_nominal && !is_numeric {
                push_illegal_flag(ctx, "sign (+/-)");
            }
            if spec.zero_pad && is_concrete_nominal && !is_numeric {
                push_illegal_flag(ctx, "0");
            }
            if spec.precision.is_some() && is_concrete_nominal && !is_float && !is_string {
                push_illegal_flag(ctx, ".precision");
            }
            false
        }
        FormatType::Debug => {
            if spec.sign.is_some() {
                push_illegal_flag(ctx, "sign (+/-)");
            }
            if spec.zero_pad {
                push_illegal_flag(ctx, "0");
            }
            if spec.precision.is_some() {
                push_illegal_flag(ctx, ".precision");
            }
            false
        }
        FormatType::LowerHex => {
            if spec.precision.is_some() {
                push_illegal_flag(ctx, ".precision");
            }
            is_int
        }
        FormatType::UpperHex => {
            if spec.precision.is_some() {
                push_illegal_flag(ctx, ".precision");
            }
            is_int
        }
        FormatType::Binary => {
            if spec.precision.is_some() {
                push_illegal_flag(ctx, ".precision");
            }
            is_int
        }
        FormatType::Octal => {
            if spec.precision.is_some() {
                push_illegal_flag(ctx, ".precision");
            }
            is_int
        }
        FormatType::LowerExp => {
            if spec.alternate {
                push_illegal_flag(ctx, "#");
            }
            is_float
        }
        FormatType::UpperExp => {
            if spec.alternate {
                push_illegal_flag(ctx, "#");
            }
            is_float
        }
    };

    if !builtin_satisfied && let Some(false) = console_type_conforms_to_format_trait(ctx, recv_ty, required_trait) {
        ctx.diagnostics.push(SemanticDiagnostic::error_in(
            ctx.current_module.clone(),
            DiagnosticCode::GenericConstraintUnsatisfied,
            format!("type `{type_name}` does not conform to `{required_trait}` required by format specifier `:{spec_str}`"),
            range,
        ));
    }
}

fn synthesize_unqualified_call(ctx: &mut CheckingContext<'_>, call: &UnqualifiedCallExpr, expected: &ExpectedType) -> TypedExpression {
    // Resolve the explicit generic list against the selected callable, not
    // against a type declaration with the same spelling.
    if let Some(arguments) = &call.type_arguments {
        ctx.explicit_method_type_arguments.insert(call.range, arguments.clone());
    }
    if ctx.in_ensures_contract
        && call.name == "old"
        && call.type_arguments.is_none()
        && let [PackItem::Positional { expr: inner, .. }] = call.args.as_slice()
    {
        return analyze_expression(ctx, inner, expected);
    }
    if let Some(intrinsic) = crate::bottom_intrinsic::BottomIntrinsic::from_name(&call.name) {
        if !intrinsic.accepts_arity(call.args.len()) {
            ctx.emit_diagnostic(SemanticDiagnostic::error_in(
                ctx.current_module.clone(),
                DiagnosticCode::CallShapeMismatch,
                format!("{}() takes no arguments", intrinsic.name()),
                call.range,
            ));
            for argument in &call.args {
                let expression = match argument {
                    PackItem::Positional { expr, .. } | PackItem::Labeled { value: expr, .. } | PackItem::Expand { expr, .. } => expr,
                };
                analyze_expression(ctx, expression, &ExpectedType::None);
            }
            return TypedExpression::unknown(UnknownReason::SuppressedByInvalidCause);
        }
        if intrinsic.requires_member_context() && !ctx.has_intrinsic_member_context() {
            ctx.emit_diagnostic(SemanticDiagnostic::error_in(
                ctx.current_module.clone(),
                DiagnosticCode::SelfOutsideMethod,
                format!("{}() requires an enclosing method or module function context", intrinsic.name()),
                call.range,
            ));
            return TypedExpression::unknown(UnknownReason::SuppressedByInvalidCause);
        }
        ctx.record_bottom_intrinsic_and_terminate(intrinsic);
        let mut typed = TypedExpression::established(ctx.store.never(), EvidenceOrigin::Syntax, call.range);
        typed.bottom_intrinsic = Some(intrinsic);
        return typed;
    }
    // 1. Local callable variable lookup
    if ctx.lookup_local(&call.name).is_some() {
        let callee_expression = Expr::Var {
            value: call.name.clone(),
            range: call.name_range.unwrap_or(call.range),
        };
        let callee = synthesize_typed_expr(ctx, &callee_expression);
        let premise = CallPremise::from_typed(ctx, &callee);
        let arguments = application_arguments(&call.args);
        if let Some(ty) = callee.knowledge.ty() {
            if is_family_activation_type(ctx.store, ty) {
                return synthesize_family_value_call(ctx, ty, callee.denotation.as_ref(), &premise, &arguments, expected, call.range);
            }

            if let Some(target) = super::call::callable_value_target(ctx.store, ty, callee.knowledge.status().unwrap_or(EvidenceStatus::Assumed)) {
                match super::call::static_call_shape(&arguments) {
                    StaticCallShape::Exact(_) => {
                        return apply_resolved_callable(ctx, &target, &premise, &arguments, expected, call.range).into();
                    }
                    StaticCallShape::Dynamic(reason) => {
                        return analyze_unresolved_application(ctx, &premise, &arguments, UnresolvedApplicationReason::DynamicShape(reason)).into();
                    }
                }
            }

            // Ordinary nominal objects are structurally callable when their
            // runtime class dispatches the matching `call(...)` selector.
            // Direct invocation (`value(...)`) and explicit `value.call(...)`
            // therefore share the same canonical dispatch surface; nominal
            // knowledge is evidence for dispatch, not evidence of non-callability.
            let slots = match super::call::static_call_shape(&arguments) {
                StaticCallShape::Exact(slots) => slots,
                StaticCallShape::Dynamic(reason) => {
                    return analyze_unresolved_application(ctx, &premise, &arguments, UnresolvedApplicationReason::DynamicShape(reason)).into();
                }
            };
            if let Ok(selector) = Selector::method("call", slots) {
                match ctx.resolve_dispatch_target(ty, &selector, crate::dispatch::DispatchLookup::Normal) {
                    ResolvedDispatchResult::Found(resolved) => {
                        let target = CallableApplicationTarget::from_dispatch(resolved);
                        return apply_resolved_callable(ctx, &target, &premise, &arguments, expected, call.range).into();
                    }
                    ResolvedDispatchResult::Ambiguous(_) => {
                        return analyze_unresolved_application(ctx, &premise, &arguments, UnresolvedApplicationReason::DispatchAmbiguous(call.range)).into();
                    }
                    ResolvedDispatchResult::TraitTerminal(terminal) => {
                        return analyze_unresolved_application(ctx, &premise, &arguments, UnresolvedApplicationReason::TraitTerminal(terminal)).into();
                    }
                    ResolvedDispatchResult::Dynamic => {
                        return analyze_unresolved_application(
                            ctx,
                            &premise,
                            &arguments,
                            UnresolvedApplicationReason::PremiseDynamic(DynamicReason::RuntimeReflection),
                        )
                        .into();
                    }
                    ResolvedDispatchResult::Missing { .. } => {}
                }

                let is_family_or_callable = match ctx.store.get(ty) {
                    TypeData::Nominal { declaration } => {
                        declaration.name.as_ref() == "Family" || declaration.name.as_ref() == "BoundMethod" || declaration.name.as_ref() == "Method"
                    }
                    _ => false,
                };
                if is_family_or_callable {
                    return analyze_unresolved_application(
                        ctx,
                        &premise,
                        &arguments,
                        UnresolvedApplicationReason::PremiseDynamic(DynamicReason::RuntimeReflection),
                    )
                    .into();
                }
            }
            return analyze_non_callable_invocation(ctx, &premise, &call.args, call.range).into();
        }
        let reason = match &callee.knowledge {
            TypeKnowledge::Unknown(_) => UnresolvedApplicationReason::PremiseUnknown,
            TypeKnowledge::Dynamic(reason) => UnresolvedApplicationReason::PremiseDynamic(reason.clone()),
            TypeKnowledge::Known(_) => unreachable!("known lexical value has a type"),
        };
        return analyze_unresolved_application(ctx, &premise, &arguments, reason).into();
    }

    // 2. Current-module exact Method selector (or imported exact callable route)
    let arguments = application_arguments(&call.args);
    let (module_slots, module_expansion_fallback) = match static_call_shape(&arguments) {
        StaticCallShape::Exact(slots) => (Some(slots), false),
        StaticCallShape::Dynamic(_) => (super::call::rest_expansion_candidate_slots(&arguments), true),
    };
    if let Some(slots) = module_slots
        && let Ok(selector) = Selector::method(&call.name, slots)
    {
        let callable = crate::identity::CallableId::new(
            crate::identity::module_behavior_declaration(ctx.current_module.clone()),
            selector.clone(),
            DispatchSide::Instance,
        );
        ctx.record_semantic_dependency(crate::checker::analysis::SemanticDependency::ModuleBehaviorRoute(
            ctx.current_module.clone(),
            selector.clone(),
        ));
        if let Some(sig) = ctx.resolve_callable_signature(&callable) {
            let projected = crate::checker::declaration_signature::project_semantic_signature(sig);
            if !module_expansion_fallback || super::call::bind_static_arguments(&arguments, &projected.parameters).is_ok() {
                let checked_pack = module_expansion_fallback && crate::caller_contract::checked_complete_rest_parameter(ctx.store, sig).is_some();
                let target = CallableApplicationTarget::exact(callable.clone(), projected);
                let current_mod = ctx.current_module.clone();
                let premise = module_call_premise(ctx, &current_mod);
                let result: TypedExpression = apply_resolved_callable(ctx, &target, &premise, &arguments, expected, call.range).into();
                if checked_pack && result.status.is_ready() {
                    stage_checked_module_pack_arguments(ctx, callable, &arguments);
                }
                return result;
            }
        }

        // 3. Imported exact callable capability
        if let Some(binding) = ctx.resolve_imported_capability(&call.name, &selector) {
            ctx.record_import_phase(&binding.id, telos_modules::graph::DependencyPhase::Runtime);
            if let telos_modules::linker::SymbolicImportTarget::Function {
                provider,
                selector: canonical_selector,
            } = binding.target
            {
                let callable = crate::identity::CallableId::new(
                    crate::identity::module_behavior_declaration(provider.clone()),
                    canonical_selector.clone(),
                    DispatchSide::Instance,
                );
                if let Some(sig) = ctx.resolve_callable_signature(&callable) {
                    let projected = crate::checker::declaration_signature::project_semantic_signature(sig);
                    let expansion_binds = module_expansion_fallback && super::call::bind_static_arguments(&arguments, &projected.parameters).is_ok();
                    let checked_pack = expansion_binds && crate::caller_contract::checked_complete_rest_parameter(ctx.store, sig).is_some();
                    // Preserve existing selective-import resolution for ordinary
                    // rest lanes; only complete-rest calls acquire pack authority.
                    if !module_expansion_fallback || expansion_binds {
                        let target = CallableApplicationTarget::exact(callable.clone(), projected);
                        let premise = module_call_premise(ctx, &provider);
                        let result: TypedExpression = apply_resolved_callable(ctx, &target, &premise, &arguments, expected, call.range).into();
                        if checked_pack && result.status.is_ready() {
                            stage_checked_module_pack_arguments(ctx, callable, &arguments);
                        }
                        return result;
                    }
                }
            }
        }

        // The scalar slots are only a lower bound on an expanded send.
        // A zero-prefix complete-rest declaration can own those scalars too.
        match resolve_local_module_rest_extension(ctx, &selector) {
            Ok(Some(target)) => {
                let checked_pack = module_expansion_fallback
                    && target
                        .callable
                        .as_ref()
                        .and_then(|callable| ctx.resolve_callable_signature(callable))
                        .is_some_and(|sig| crate::caller_contract::checked_complete_rest_parameter(ctx.store, sig).is_some())
                    && super::call::bind_static_arguments(&arguments, &target.signature.parameters).is_ok();
                if !module_expansion_fallback || checked_pack {
                    let current_mod = ctx.current_module.clone();
                    let premise = module_call_premise(ctx, &current_mod);
                    let result: TypedExpression = apply_resolved_callable(ctx, &target, &premise, &arguments, expected, call.range).into();
                    if checked_pack && result.status.is_ready() {
                        stage_checked_module_pack_arguments(ctx, target.callable.expect("resolved module rest callable"), &arguments);
                    }
                    return result;
                }
            }
            Ok(None) => {}
            Err(reason) => {
                let reason = match reason {
                    UnresolvedApplicationReason::DispatchAmbiguous(_) => UnresolvedApplicationReason::DispatchAmbiguous(call.range),
                    reason => reason,
                };
                let current_mod = ctx.current_module.clone();
                let premise = module_call_premise(ctx, &current_mod);
                return analyze_unresolved_application(ctx, &premise, &arguments, reason).into();
            }
        }
    }

    // 3. Dispatch send on `self` if inside a class
    if let Some(ref class_decl) = implicit_receiver_declaration(ctx) {
        let Some(class_ty) = implicit_receiver_type(ctx, class_decl) else {
            return TypedExpression::unknown(UnknownReason::SuppressedByInvalidCause);
        };
        let premise = CallPremise::established(TypeKnowledge::established(class_ty, EvidenceOrigin::DeclarationSemantics));
        let arguments = application_arguments(&call.args);
        let (slots, expansion_fallback) = match super::call::static_call_shape(&arguments) {
            StaticCallShape::Exact(slots) => (slots, None),
            StaticCallShape::Dynamic(reason) => {
                let Some(slots) = super::call::rest_expansion_candidate_slots(&arguments) else {
                    return analyze_unresolved_application(ctx, &premise, &arguments, UnresolvedApplicationReason::DynamicShape(reason)).into();
                };
                (slots, Some(reason))
            }
        };
        if let Ok(selector) = Selector::method(&call.name, slots) {
            match ctx.resolve_dispatch_target(class_ty, &selector, crate::dispatch::DispatchLookup::Normal) {
                ResolvedDispatchResult::Found(resolved) => {
                    ctx.stage_caller_surface(Some(class_ty));
                    if let Some(reason) = expansion_fallback
                        && super::call::bind_static_arguments(&arguments, &resolved.signature.parameters).is_err()
                    {
                        return analyze_unresolved_application(ctx, &premise, &arguments, UnresolvedApplicationReason::DynamicShape(reason)).into();
                    }
                    let target = CallableApplicationTarget::from_dispatch(resolved);
                    return apply_resolved_callable(ctx, &target, &premise, &arguments, expected, call.range).into();
                }
                ResolvedDispatchResult::Missing { .. } => {
                    if let Some(reason) = expansion_fallback {
                        return analyze_unresolved_application(ctx, &premise, &arguments, UnresolvedApplicationReason::DynamicShape(reason)).into();
                    }
                }
                ResolvedDispatchResult::Ambiguous(_) => {
                    return analyze_unresolved_application(ctx, &premise, &arguments, UnresolvedApplicationReason::DispatchAmbiguous(call.range)).into();
                }
                ResolvedDispatchResult::TraitTerminal(terminal) => {
                    return analyze_unresolved_application(ctx, &premise, &arguments, UnresolvedApplicationReason::TraitTerminal(terminal)).into();
                }
                ResolvedDispatchResult::Dynamic => {
                    ctx.stage_caller_surface(Some(class_ty));
                    return analyze_unresolved_application(
                        ctx,
                        &premise,
                        &arguments,
                        UnresolvedApplicationReason::PremiseDynamic(DynamicReason::RuntimeReflection),
                    )
                    .into();
                }
            }
        }
    }

    // 3b. PreludeFamilyMap (`print`, `eprint`, `dbg`, `pprint`, `epprint`).
    if let Some(result) = try_resolve_prelude_family_call(ctx, call, expected) {
        return result;
    }

    // 3. Constructor or nominal reference
    if let Some(decl) = ctx.resolve_type_name(&call.name) {
        if let Some(data_info) = ctx.data_info(&decl).cloned() {
            let arguments = application_arguments(&call.args);
            if let Some(class_object_type) = ctx.declaration_info(&decl).and_then(|info| info.class_object_type)
                && let Some(factory) = synthesize_data_type_factory_call(ctx, data_info.root_form, class_object_type, &arguments, expected, call.range)
            {
                return factory;
            }
            let premise = CallPremise::established(TypeKnowledge::established(data_info.root_form, EvidenceOrigin::DeclarationSemantics));
            let mut target = callable_target_for_data_info(&data_info);
            target.access_denied = !ctx.data_constructor_is_accessible(&data_info);
            // The variadic constructor's lanes are fully determined by its
            // arguments, so solve it from them first; the ordinary type
            // relation then checks the completed result against the
            // contextual Pack contract below. This covers a typed open
            // remainder (a supertype of the inferred exact lanes) and a closed
            // `Pack<Int>`: the solver-local relation cannot equate the
            // constructor's `Pack<***Es>` application with a canonical Pack
            // type, so seeding the expected type would report a spurious
            // conflict. A contextual block argument still needs the expected
            // seed for its parameter types.
            let open_pack_context = decl == ctx.core_ids.pack
                && !super::call::arguments_contain_contextual_block(&arguments)
                && expected.ty().is_some_and(|ty| matches!(ctx.store.get(ty), TypeData::Pack(_)));
            let constructor_expected = if open_pack_context { &ExpectedType::None } else { expected };
            let result = apply_resolved_callable(ctx, &target, &premise, &arguments, constructor_expected, call.range);
            let result_type = result
                .knowledge
                .ty()
                .or_else(|| target.signature.return_type.ty().filter(|ty| ctx.store.is_proper_type(*ty)));
            let mut typed: TypedExpression = result.into();
            if open_pack_context
                && typed.status.is_ready()
                && let Some(expected_type) = expected.ty()
            {
                let application = ctx.apply_knowledge_against_type(
                    &typed.knowledge,
                    expected_type,
                    DiagnosticCode::TypeMismatch,
                    "Pack constructor result does not match the expected Pack type",
                    call.range,
                );
                apply_relation_application_to_typed(&mut typed, &application);
            }
            let argument_mapping = result_type
                .and_then(|result_type| compute_shape_aware_data_argument_mapping(&data_info, &target, &arguments, result_type, ctx.store))
                .or_else(|| compute_data_argument_mapping_from_pack(&data_info, &call.args));
            if let (Some(result_type), Some(expression)) = (result_type, ctx.current_expression_id()) {
                ctx.record_associated_resolution(
                    expression,
                    AssociatedResolution {
                        owner_form: data_info.root_form,
                        lookup_owner: data_info.owner.clone(),
                        family: None,
                        kind: AssociatedResolutionKind::StaticInvoke {
                            member: AssociatedMemberId::DataConstructor(data_info.constructor.constructor.clone()),
                            target: InvocationTargetId::DataConstructor(data_info.constructor.constructor.clone()),
                            result_type,
                            argument_mapping: argument_mapping.clone(),
                        },
                    },
                );
                if ctx.phase == crate::checker::context::EvaluationPhase::Static
                    && typed.status.is_ready()
                    && decl == ctx.core_ids.pack
                    && ctx.store.kind_of(result_type) == KindId::TYPE
                {
                    let mut labeled = false;
                    let mut labels = std::collections::HashSet::new();
                    let checked = call
                        .args
                        .iter()
                        .enumerate()
                        .map(|(index, item)| {
                            let (value, payload) = match item {
                                PackItem::Positional { expr, .. } if !labeled => {
                                    (expr, crate::static_definition::CheckedStaticPayloadId::PackPositional(index as u32))
                                }
                                PackItem::Labeled {
                                    label: PackLabel::Static { text, .. },
                                    value,
                                    ..
                                } => {
                                    labeled = true;
                                    if !labels.insert(text.as_str()) {
                                        return None;
                                    }
                                    (value, crate::static_definition::CheckedStaticPayloadId::PackLabeled(text.as_str().into()))
                                }
                                PackItem::Expand { expr, mode, .. } => {
                                    if labeled && *mode == telos_ast::ast::ExpansionMode::Positional {
                                        return None;
                                    }
                                    if matches!(mode, telos_ast::ast::ExpansionMode::Labeled | telos_ast::ast::ExpansionMode::Complete) {
                                        labeled = true;
                                    }
                                    (expr, crate::static_definition::CheckedStaticPayloadId::PackExpansion(*mode))
                                }
                                _ => return None,
                            };
                            Some(crate::static_definition::CheckedStaticConstructionArgument {
                                expression: ctx.expression_id_for_static_range(value.range())?,
                                payload,
                            })
                        })
                        .collect::<Option<Vec<_>>>();
                    if let Some(arguments) = checked {
                        ctx.record_checked_static_construction(crate::static_definition::CheckedStaticConstruction {
                            expression,
                            target: InvocationTargetId::DataConstructor(data_info.constructor.constructor.clone()),
                            result_type,
                            arguments: arguments.into_boxed_slice(),
                        });
                    }
                } else if ctx.phase == crate::checker::context::EvaluationPhase::Static
                    && typed.status.is_ready()
                    && let Some(mapping) = argument_mapping.as_deref()
                    && mapping.len() == call.args.len()
                    && mapping.len() == data_info.components.len()
                {
                    let checked = call
                        .args
                        .iter()
                        .zip(mapping)
                        .map(|(item, component_index)| {
                            let value = match item {
                                PackItem::Positional { expr, .. } => expr,
                                PackItem::Labeled { value, .. } => value,
                                PackItem::Expand { .. } => return None,
                            };
                            let component = data_info.components.get(*component_index as usize)?;
                            Some(crate::static_definition::CheckedStaticConstructionArgument {
                                expression: ctx.expression_id_for_static_range(value.range())?,
                                payload: crate::static_definition::CheckedStaticPayloadId::DataComponent(component.id.clone()),
                            })
                        })
                        .collect::<Option<Vec<_>>>();
                    if let Some(checked) = checked {
                        let distinct = checked
                            .iter()
                            .filter_map(|argument| match &argument.payload {
                                crate::static_definition::CheckedStaticPayloadId::DataComponent(component) => Some(component),
                                _ => None,
                            })
                            .collect::<std::collections::BTreeSet<_>>();
                        if distinct.len() == checked.len() {
                            ctx.record_checked_static_construction(crate::static_definition::CheckedStaticConstruction {
                                expression,
                                target: InvocationTargetId::DataConstructor(data_info.constructor.constructor.clone()),
                                result_type,
                                arguments: checked.into_boxed_slice(),
                            });
                        }
                    }
                }
            }
            return typed;
        }
        if let Some((class_object_type, class_form)) = ctx.declaration_info(&decl).and_then(|info| info.class_object_type.map(|ty| (ty, info.form))) {
            // A primary initializer fast path still reads the imported class object.
            if let Some(import_id) = ctx.resolver.resolve_import_binding_id(&ctx.current_module, &call.name) {
                ctx.record_import_phase(&import_id, telos_modules::graph::DependencyPhase::Runtime);
            }
            let arguments = application_arguments(&call.args);
            if let Some(typed) = synthesize_primary_initializer_factory_call(ctx, &decl, class_form, class_object_type, &arguments, expected, call.range) {
                return typed;
            }
            // Class application is ordinary invocation of the class object's
            // `call(...)` factory. Reuse method-call resolution for ordinary
            // factories; canonical initializer products above supply the
            // paired identity and signature when one owns this selector.
            let receiver = Expr::Var {
                value: call.name.clone(),
                range: call.name_range.unwrap_or(call.range),
            };
            let factory_call = MethodCallExpr {
                object: receiver,
                method: "call".to_string(),
                method_range: None,
                args: call.args.clone(),
                type_arguments: None,
                invocation_authority: Default::default(),
                range: call.range,
            };
            return synthesize_method_call(ctx, &factory_call, expected);
        }
        let Some(ty) = ctx.nominal_type_of(&decl) else {
            return TypedExpression::unknown(UnknownReason::SuppressedByInvalidCause);
        };
        // Type aliases and other non-class nominal forms remain type-form
        // values here; only class objects participate in ordinary call
        // dispatch.
        return TypedExpression::established(ty, EvidenceOrigin::DeclarationSemantics, call.range);
    }

    let arguments = application_arguments(&call.args);
    if let StaticCallShape::Exact(slots) = static_call_shape(&arguments)
        && let Ok(selector) = Selector::method(&call.name, slots)
        && let Some(result) = synthesize_contextual_variant(ctx, &call.name, &selector, Some(&call.args), expected, call.range)
    {
        return result;
    }
    if let Some(result) = synthesize_prelude_option_variant(ctx, &call.name, Some(&call.args), expected, call.range) {
        return result;
    }
    ctx.record_unresolved_lexical_name(call.name.as_str(), call.name_range.unwrap_or(call.range));
    TypedExpression::unknown(UnknownReason::UnresolvedName(call.name.as_str().into()))
}

#[allow(clippy::too_many_arguments)]
#[derive(Clone, Debug)]
pub(crate) struct ActiveCaseWitness {
    match_expression: crate::identity::ExpressionId,
    arm_index: u32,
    case: crate::types::CaseInstantiation,
    arm_bindings: Box<[crate::match_semantics::PatternBindingResolution]>,
    closure_depth: usize,
    transfer_context: CaseCallTransferContext,
}

/// Scoped eligibility for certifying a generic call as carrying an opened
/// case rigid through its result.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum CaseCallTransferContext {
    /// No call in the current expression context may create case transfer.
    Disabled,
    /// Preserve the existing immediate trait-operand behavior.
    DirectTraitOperand,
    /// Only the exact root initializer expression may create a transfer.
    ImmutableBindingInitializer { root_expression: Option<crate::identity::ExpressionId> },
}

impl ActiveCaseWitness {
    pub(crate) fn transfer_subject(&self, closure_depth: usize) -> Option<(crate::identity::ExpressionId, u32, &crate::types::CaseInstantiation)> {
        (self.closure_depth == closure_depth).then_some((self.match_expression, self.arm_index, &self.case))
    }

    pub(crate) fn allows_call_transfer(&self, expression: crate::identity::ExpressionId, closure_depth: usize) -> bool {
        if self.transfer_subject(closure_depth).is_none() {
            return false;
        }
        match self.transfer_context {
            CaseCallTransferContext::Disabled => false,
            CaseCallTransferContext::DirectTraitOperand => true,
            CaseCallTransferContext::ImmutableBindingInitializer { root_expression } => root_expression == Some(expression),
        }
    }

    pub(crate) fn has_case_transfer_context(&self) -> bool {
        !matches!(self.transfer_context, CaseCallTransferContext::Disabled)
    }

    pub(crate) fn replace_transfer_context(&mut self, context: CaseCallTransferContext) -> CaseCallTransferContext {
        std::mem::replace(&mut self.transfer_context, context)
    }

    pub(crate) fn note_initializer_root(&mut self, expression: crate::identity::ExpressionId, closure_depth: usize) {
        if self.closure_depth == closure_depth
            && let CaseCallTransferContext::ImmutableBindingInitializer { root_expression: None } = self.transfer_context
        {
            self.transfer_context = CaseCallTransferContext::ImmutableBindingInitializer {
                root_expression: Some(expression),
            };
        }
    }
}

fn transfer_matches_case_subject(
    transfer: &super::analysis::CheckedCaseCallTransfer,
    active: &ActiveCaseWitness,
    constructor_parameter: TypeParameterId,
) -> bool {
    transfer.match_expression == active.match_expression
        && transfer.arm_index == active.arm_index
        && transfer.variant == active.case.variant
        && transfer.constructor_parameter == constructor_parameter
}

fn case_operand_has_provenance(
    ctx: &CheckingContext<'_>,
    operand: &TypedExpression,
    active: &ActiveCaseWitness,
    constructor_parameter: TypeParameterId,
    rigid: crate::types::id::RigidTypeVariableId,
) -> bool {
    use crate::types::rigid::LocalType;
    use crate::types::store::TypeData;

    let Some(expression) = operand.expression_id else {
        return false;
    };
    let Some(analysis) = ctx.expressions.get(&expression) else {
        return false;
    };
    if let Some(binding) = operand.binding_read {
        if analysis.binding_read != Some(binding) || !ctx.binding_is_live(binding) {
            return false;
        }

        let direct_case_payload = active.arm_bindings.iter().any(|pattern_binding| {
            pattern_binding.binding == binding
                && pattern_binding.local_type.as_ref() == Some(&LocalType::Rigid(rigid))
                && matches!(pattern_binding.knowledge.ty().map(|ty| ctx.store.get(ty)), Some(TypeData::Parameter(parameter)) if *parameter == constructor_parameter)
        });
        if direct_case_payload {
            return true;
        }

        let Some(relation) = ctx.checked_case_result_binding(binding) else {
            return false;
        };
        if relation.producer.owner != expression.owner
            || relation.match_expression != active.match_expression
            || relation.arm_index != active.arm_index
            || relation.variant != active.case.variant
            || relation.constructor_parameter != constructor_parameter
        {
            return false;
        }
        let Some(producer) = ctx.expressions.get(&relation.producer) else {
            return false;
        };
        return producer.checked_case_call_transfer.as_ref().is_some_and(|transfer| {
            transfer_matches_case_subject(transfer, active, constructor_parameter)
                && producer.status.is_ready()
                && producer.causal_invalidity == CausalInvalidity::Clean
        });
    }

    analysis.checked_case_call_transfer.as_ref().is_some_and(|transfer| {
        transfer_matches_case_subject(transfer, active, constructor_parameter) && operand.local_type.as_ref() == Some(&LocalType::Rigid(rigid))
    })
}

/// A case-local operator on the same opened subject can use one unambiguous
/// constructor-owned requirement with a closed return contract.
fn case_trait_requirement(
    ctx: &mut CheckingContext<'_>,
    left: &TypedExpression,
    right: &TypedExpression,
    op: &BinaryOp,
) -> Option<(super::analysis::CaseTraitDispatch, TypeId)> {
    use crate::identity::DispatchSide;
    use crate::types::parameter::TypeTerm;
    use crate::types::rigid::{LocalConstraint, LocalType};
    use crate::types::store::TypeData;
    if !is_case_trait_operator(op)
        || !left.status.is_ready()
        || !right.status.is_ready()
        || left.causal_invalidity != CausalInvalidity::Clean
        || right.causal_invalidity != CausalInvalidity::Clean
    {
        return None;
    }
    let Some(LocalType::Rigid(rigid)) = left.local_type.as_ref() else {
        return None;
    };
    if right.local_type.as_ref() != Some(&LocalType::Rigid(*rigid)) {
        return None;
    }
    debug_assert!(left.expression_id.is_some(), "checked binary left operand has an expression identity");
    debug_assert!(right.expression_id.is_some(), "checked binary right operand has an expression identity");
    let left_expression = left.expression_id?;
    let right_expression = right.expression_id?;
    if left_expression == right_expression {
        return None;
    }
    let result_type = match op {
        BinaryOp::Compare => ctx.core_type(&ctx.core_ids.ordering.clone())?,
        BinaryOp::Equal | BinaryOp::LessThan | BinaryOp::LessThanOrEqual | BinaryOp::GreaterThan | BinaryOp::GreaterThanOrEqual => {
            ctx.core_type(&ctx.core_ids.bool_.clone())?
        }
        _ => return None,
    };
    let canonical_eq = matches!(op, BinaryOp::Equal).then(|| DeclarationId::new(crate::core_surface::identity::universe_module(&["traits"]), "Eq".into()));
    let any_type = if canonical_eq.is_some() {
        Some(ctx.core_type(&ctx.core_ids.any.clone())?)
    } else {
        None
    };
    let active = ctx.active_case_witness.as_ref()?;
    if active.closure_depth != ctx.closure_capture_depth() {
        return None;
    }
    let (&parameter, _) = active.case.local_rigids.iter().find(|(_, opened)| *opened == rigid)?;
    if !case_operand_has_provenance(ctx, left, active, parameter, *rigid) || !case_operand_has_provenance(ctx, right, active, parameter, *rigid) {
        return None;
    }
    // Local result facts can flow through callable values for inference, but
    // that does not change the callable's own canonical value type. Require
    // both operands to be the exact case parameter before using κ as operator
    // authority.
    let left_type = left.knowledge.ty()?;
    let right_type = right.knowledge.ty()?;
    if !matches!(ctx.store.get(left_type), TypeData::Parameter(candidate) if *candidate == parameter)
        || !matches!(ctx.store.get(right_type), TypeData::Parameter(candidate) if *candidate == parameter)
    {
        return None;
    }
    let variant = &active.case.variant;
    let generics = ctx.variant_info(variant)?.constructor.as_ref()?.generic_signature.as_ref()?;
    let owner_constraints = ctx
        .declarations
        .generic_signature(&variant.owner)
        .map_or(&[][..], |signature| &signature.constraints);
    let constraints = owner_constraints.iter().chain(generics.constraints.iter()).cloned().collect::<Vec<_>>();
    let surfaces = ctx.conformance_semantics.map(|view| view.trait_surfaces).or(ctx.trait_surface_table)?;
    for constraint in &constraints {
        if let crate::types::parameter::GenericConstraint::Conforms { trait_ref, .. } = constraint {
            ctx.record_semantic_dependency(SemanticDependency::TraitSurface(trait_ref.declaration.clone()));
        }
    }
    let layout = crate::generic_evidence::GenericEvidenceLayout::build(&constraints, surfaces).ok()?;
    let selector = crate::bilateral::binary_operator_spec(op).direct_selector()?;
    let mut selected = None;
    for (key, slot) in &layout.slots {
        let trait_ref = &key.conformance.trait_ref;
        let requirement = &key.requirement;
        if requirement.selector != selector
            || requirement.side != DispatchSide::Instance
            || requirement.owner != trait_ref.declaration
            || !trait_ref.arguments.is_empty()
            || canonical_eq.as_ref().is_some_and(|eq| &trait_ref.declaration != eq)
            || !matches!(&key.conformance.subject,
                TypeTerm::Canonical(ty) if matches!(ctx.store.get(*ty), TypeData::Parameter(id) if *id == parameter))
            || !ctx.active_local_constraints.iter().any(|fact| {
                matches!(fact,
                LocalConstraint::Conforms { subject: LocalType::Rigid(id), trait_ref: local }
                    if id == rigid && local.declaration == trait_ref.declaration && local.arguments.is_empty())
            })
        {
            continue;
        }
        let member = surfaces.get(&trait_ref.declaration)?.get(requirement)?;
        if !ctx.declaration_member_is_accessible(&requirement.owner, member.visibility) {
            continue;
        }
        let signature = &member.signature;
        let [argument] = signature.parameters.as_ref() else { continue };
        let valid_argument = if let Some(any_type) = any_type {
            argument.declared_type.canonical_type() == Some(any_type)
        } else {
            match argument.declared_type.known_term() {
                Some(TypeTerm::Canonical(ty)) => matches!(ctx.store.get(*ty), TypeData::SelfType(term) if term.owner == requirement.owner),
                Some(TypeTerm::SelfType(term)) => term.owner == requirement.owner,
                _ => false,
            }
        };
        if signature.generics.is_some() || !valid_argument || signature.declared_return.canonical_type() != Some(result_type) {
            continue;
        }
        if selected.is_some() {
            return None;
        }
        selected = Some(super::analysis::CaseTraitDispatch {
            operator: match op {
                BinaryOp::LessThan => super::analysis::CaseTraitOperator::LessThan,
                BinaryOp::LessThanOrEqual => super::analysis::CaseTraitOperator::LessThanOrEqual,
                BinaryOp::GreaterThan => super::analysis::CaseTraitOperator::GreaterThan,
                BinaryOp::GreaterThanOrEqual => super::analysis::CaseTraitOperator::GreaterThanOrEqual,
                BinaryOp::Compare => super::analysis::CaseTraitOperator::Compare,
                BinaryOp::Equal => super::analysis::CaseTraitOperator::Equal,
                _ => return None,
            },
            match_expression: active.match_expression,
            arm_index: active.arm_index,
            variant: variant.clone(),
            constructor_parameter: parameter,
            trait_declaration: trait_ref.declaration.clone(),
            requirement: requirement.clone(),
            slot: *slot,
            left_expression,
            right_expression,
        });
    }
    selected.map(|selection| (selection, result_type))
}

#[inline(never)]
pub(crate) fn apply_binary_operation_from_typed(
    ctx: &mut CheckingContext<'_>,
    left_expr: &Expr,
    left_typed: &TypedExpression,
    op: BinaryOp,
    right_expr: &Expr,
    right_typed: &TypedExpression,
    expected: &ExpectedType,
    range: SourceRange,
) -> TypedExpression {
    if matches!(op, BinaryOp::Same) {
        let bool_decl = ctx.core_ids.bool_.clone();
        let bool_type = ctx.core_type(&bool_decl).unwrap_or_else(|| ctx.store.any());
        return TypedExpression::established(bool_type, EvidenceOrigin::DeclarationSemantics, range);
    }

    let spec = crate::bilateral::binary_operator_spec(&op);
    // The plan's validity is every semantic dependency read while selecting the
    // operation and deriving its orientation facts (P3 D4).
    let ((mut typed, plan), dependencies) =
        ctx.capture_semantic_dependencies(|ctx| plan_binary_site(ctx, left_expr, left_typed, &op, &spec, right_expr, right_typed, expected, range));
    if let Some(mut plan) = plan {
        plan.validity = crate::bilateral::PlanValidity::from_dependencies(dependencies);
        typed.bilateral_dispatch = Some(plan);
    }
    typed
}

#[allow(clippy::too_many_arguments)]
#[inline(never)]
fn plan_binary_site(
    ctx: &mut CheckingContext<'_>,
    left_expr: &Expr,
    left_typed: &TypedExpression,
    op: &BinaryOp,
    spec: &crate::bilateral::BinaryOperatorSpec,
    right_expr: &Expr,
    right_typed: &TypedExpression,
    expected: &ExpectedType,
    range: SourceRange,
) -> (TypedExpression, Option<Box<crate::bilateral::BilateralDispatchPlan>>) {
    // Non-bilateral operators are ordinary selected sends. Publish their
    // checked receiver surface exactly as explicit method and unary calls do.
    if !spec.is_bilateral() {
        ctx.stage_caller_surface(left_typed.knowledge.ty());
    }
    let (typed, selection) = select_binary_operation(ctx, left_expr, left_typed, op, spec, right_expr, right_typed, expected, range);
    let plan = spec
        .is_bilateral()
        .then(|| Box::new(build_bilateral_plan(ctx, spec, left_typed, right_typed, &typed, expected, selection)));
    (typed, plan)
}

/// Orientation facts observed while the checker selected a binary operation.
struct BinarySelection {
    /// Statically found direct candidate, or why none was found.
    direct: OrientationFact,
    /// Statically found reflected candidate, or why none was found.
    reflected: OrientationFact,
    /// Resolved direct dispatch when found, for orientation boundary contracts.
    direct_resolved: Option<Box<ResolvedDispatch>>,
    /// Resolved reflected dispatch when found, for orientation boundary contracts.
    reflected_resolved: Option<Box<ResolvedDispatch>>,
    /// Whether the reflected orientation is the statically selected one.
    chose_reflected: bool,
    /// Whether the reflected candidate has runtime priority over the direct one.
    reflected_first: bool,
}

/// A statically found orientation candidate, or the residual reason it is absent.
type OrientationFact = Result<FoundOrientation, OrientationMiss>;

/// A candidate found by static lookup on one operand.
struct FoundOrientation {
    callable: crate::identity::CallableId,
    entry: crate::bilateral::EntryEvidence,
    /// Whether a closed receiver prevents runtime overrides from intervening.
    exact: bool,
}

/// Why static lookup produced no candidate for an orientation.
struct OrientationMiss {
    reason: crate::bilateral::ResidualReason,
    /// Set only when the miss is a proof: a closed nominal receiver was searched.
    closed_receiver: Option<crate::identity::DeclarationId>,
}

impl From<crate::bilateral::ResidualReason> for OrientationMiss {
    fn from(reason: crate::bilateral::ResidualReason) -> Self {
        Self { reason, closed_receiver: None }
    }
}

/// Classifies one orientation lookup. `lookup_is_normal` gates every proof: a
/// class-side or otherwise special lookup never proves exactness or absence.
fn orientation_fact(
    ctx: &mut CheckingContext<'_>,
    receiver: &TypedExpression,
    operand: &TypeKnowledge,
    lookup_is_normal: bool,
    result: Option<&ResolvedDispatchResult>,
) -> OrientationFact {
    let closed = match (lookup_is_normal, receiver.knowledge.ty()) {
        (true, Some(ty)) => ctx.closed_nominal_declaration(ty),
        _ => None,
    };
    match result {
        Some(ResolvedDispatchResult::Found(found)) => Ok(FoundOrientation {
            callable: found.callable.clone(),
            entry: binary_entry_evidence(ctx, operand, &found.signature),
            exact: lookup_is_normal && closed.is_some(),
        }),
        Some(ResolvedDispatchResult::Missing { visited_owners }) if !visited_owners.is_empty() => Err(OrientationMiss {
            reason: crate::bilateral::ResidualReason::NoStaticRoute,
            closed_receiver: closed,
        }),
        Some(other) => Err(residual_reason_for_dispatch(other).into()),
        None => Err(residual_reason_for_knowledge(&receiver.knowledge).into()),
    }
}

fn residual_reason_for_knowledge(knowledge: &TypeKnowledge) -> crate::bilateral::ResidualReason {
    match knowledge {
        TypeKnowledge::Dynamic(_) => crate::bilateral::ResidualReason::DynamicReceiver,
        _ => crate::bilateral::ResidualReason::UnknownReceiver,
    }
}

fn residual_reason_for_dispatch(result: &ResolvedDispatchResult) -> crate::bilateral::ResidualReason {
    match result {
        ResolvedDispatchResult::Found(_) | ResolvedDispatchResult::Missing { .. } => crate::bilateral::ResidualReason::NoStaticRoute,
        ResolvedDispatchResult::Ambiguous(_) => crate::bilateral::ResidualReason::AmbiguousStaticRoute,
        ResolvedDispatchResult::TraitTerminal(_) => crate::bilateral::ResidualReason::TraitTerminal,
        ResolvedDispatchResult::Dynamic => crate::bilateral::ResidualReason::DynamicReceiver,
    }
}

#[inline(never)]
fn binary_entry_evidence(ctx: &mut CheckingContext<'_>, actual: &TypeKnowledge, signature: &CallableSignature) -> crate::bilateral::EntryEvidence {
    if signature.generics.as_ref().is_some_and(|generics| !generics.parameters.is_empty()) {
        return crate::bilateral::EntryEvidence::RuntimeGuard;
    }
    let Some(expected) = signature.parameters.first().and_then(|parameter| parameter.ty.ty()) else {
        return crate::bilateral::EntryEvidence::RuntimeGuard;
    };
    if ctx.check_knowledge_against_type(actual, expected).is_proven() {
        crate::bilateral::EntryEvidence::Proven
    } else {
        crate::bilateral::EntryEvidence::RuntimeGuard
    }
}

#[inline(never)]
fn bilateral_orientation_boundary(
    ctx: &mut CheckingContext<'_>,
    plan: &crate::bilateral::OrientationPlan,
    resolved: Option<Box<ResolvedDispatch>>,
    chosen: bool,
    argument_label: Option<&str>,
    argument_type: Option<TypeId>,
    result_typed: &TypedExpression,
    expected: &ExpectedType,
) -> Option<crate::caller_contract::CallBoundaryAnalysis> {
    if !plan.is_executable() {
        return None;
    }
    if let Some(resolved) = resolved {
        let target = CallableApplicationTarget::from_dispatch(resolved);
        let contract = super::call::proven_send_contract_for_target_with_specialization(ctx, &target, &result_typed.knowledge, chosen);
        if contract.arguments.is_some() && contract.result.is_some() {
            return Some(crate::caller_contract::CallBoundaryAnalysis::Proven(contract));
        }
    }
    let mut slots = crate::caller_contract::CallerArgumentSlots::default();
    slots.push(argument_label, argument_type);
    ctx.build_checked_call_boundary(&slots, expected.ty().or_else(|| result_typed.knowledge.ty()))
}

#[inline(never)]
fn build_bilateral_plan(
    ctx: &mut CheckingContext<'_>,
    spec: &crate::bilateral::BinaryOperatorSpec,
    left_typed: &TypedExpression,
    right_typed: &TypedExpression,
    result: &TypedExpression,
    expected: &ExpectedType,
    selection: BinarySelection,
) -> crate::bilateral::BilateralDispatchPlan {
    use crate::bilateral::{
        BilateralDispatchPlan, BilateralResultTransform, CandidateBinding, CandidatePreference, DeclineEvidence, OrientationPlan, PlanValidity,
        RefutationEvidence, ResultEvidence,
    };
    let site_type = result.knowledge.ty();
    let result_evidence = |chosen: bool| match (chosen, site_type) {
        (true, Some(ty)) => ResultEvidence::StaticallyProven(ty),
        _ => ResultEvidence::RuntimeChecked { expected: site_type },
    };
    let orientation = |selector: Option<Selector>, found: OrientationFact, chosen: bool| {
        let Some(selector) = selector else {
            return OrientationPlan::Refuted {
                proof: RefutationEvidence::NoOrientationInRegistry,
            };
        };
        match found {
            Ok(found) => {
                // Multi-arm typed routes resolve the entry's primary callable
                // before `apply_resolved_callable` selects the exact arm. When
                // this orientation was chosen and arm selection resolved one
                // source callable on the same entry, preserve that exact arm
                // identity in the published bilateral plan.
                let callable = if chosen
                    && let Some(selected_arm) = result.callable.as_ref()
                    && selected_arm.same_entry(&found.callable)
                {
                    selected_arm.clone()
                } else {
                    found.callable
                };
                OrientationPlan::Admitted {
                    selector,
                    binding: if found.exact {
                        CandidateBinding::Exact(callable)
                    } else {
                        CandidateBinding::Virtual { declared: callable }
                    },
                    entry: found.entry,
                    result: result_evidence(chosen),
                    decline: DeclineEvidence::MayDecline,
                }
            }
            Err(OrientationMiss {
                closed_receiver: Some(receiver),
                ..
            }) => OrientationPlan::Refuted {
                proof: RefutationEvidence::ClosedReceiverMiss { receiver },
            },
            Err(miss) => OrientationPlan::Residual {
                selector,
                reason: miss.reason,
                result: result_evidence(false),
                decline: DeclineEvidence::MayDecline,
            },
        }
    };
    let direct = orientation(spec.direct_selector(), selection.direct, !selection.chose_reflected);
    let reflected = orientation(spec.reflected_selector(), selection.reflected, selection.chose_reflected);
    let direct_boundary = bilateral_orientation_boundary(
        ctx,
        &direct,
        selection.direct_resolved,
        !selection.chose_reflected,
        None,
        right_typed.knowledge.ty(),
        result,
        expected,
    );
    let reflected_boundary = bilateral_orientation_boundary(
        ctx,
        &reflected,
        selection.reflected_resolved,
        selection.chose_reflected,
        spec.reflected_argument_label(),
        left_typed.knowledge.ty(),
        result,
        expected,
    );
    BilateralDispatchPlan {
        operator: spec.name,
        left_type: left_typed.knowledge.ty(),
        right_type: right_typed.knowledge.ty(),
        result_type: site_type,
        direct,
        reflected,
        preference: if selection.reflected_first {
            CandidatePreference::ReflectedFirst
        } else {
            CandidatePreference::DirectFirst
        },
        reflected_transform: spec.reflected.map_or(BilateralResultTransform::Identity, |reflected| reflected.transform),
        direct_boundary,
        reflected_boundary,
        // Filled by the caller with the dependencies captured around selection.
        validity: PlanValidity::default(),
    }
}

#[inline(never)]
fn select_binary_operation(
    ctx: &mut CheckingContext<'_>,
    left_expr: &Expr,
    left_typed: &TypedExpression,
    op: &BinaryOp,
    spec: &crate::bilateral::BinaryOperatorSpec,
    right_expr: &Expr,
    right_typed: &TypedExpression,
    expected: &ExpectedType,
    range: SourceRange,
) -> (TypedExpression, BinarySelection) {
    let Some(selector) = spec.direct_selector() else {
        let premise = CallPremise::from_typed(ctx, left_typed);
        let arguments = vec![super::call::ApplicationArgument::PreAnalyzed {
            label: None,
            typed: right_typed,
            source_expression: Some(right_expr),
            range: right_expr.range(),
        }];
        let typed = analyze_unresolved_application(ctx, &premise, &arguments, UnresolvedApplicationReason::DispatchMissing).into();
        let selection = BinarySelection {
            direct: Err(crate::bilateral::ResidualReason::NoStaticRoute.into()),
            reflected: Err(crate::bilateral::ResidualReason::NoStaticRoute.into()),
            direct_resolved: None,
            reflected_resolved: None,
            chose_reflected: false,
            reflected_first: false,
        };
        return (typed, selection);
    };
    let direct = left_typed.knowledge.ty().map(|left_ty| {
        ctx.resolve_dispatch_target_with_specialization(
            left_ty,
            receiver_type_form(left_typed),
            receiver_trait_dispatch_side(left_typed),
            &selector,
            left_typed.dispatch_lookup.clone(),
        )
    });
    let direct_normal = matches!(left_typed.dispatch_lookup, crate::dispatch::DispatchLookup::Normal);
    let direct_fact = orientation_fact(ctx, left_typed, &right_typed.knowledge, direct_normal, direct.as_ref());
    let direct_resolved = match direct.as_ref() {
        Some(ResolvedDispatchResult::Found(resolved)) => Some(resolved.clone()),
        _ => None,
    };

    let reflected_result = match (right_typed.knowledge.ty(), spec.reflected_selector()) {
        (Some(right_ty), Some(reflected_selector)) => Some(ctx.resolve_dispatch_target_with_specialization(
            right_ty,
            receiver_type_form(right_typed),
            receiver_trait_dispatch_side(right_typed),
            &reflected_selector,
            crate::dispatch::DispatchLookup::Normal,
        )),
        _ => None,
    };
    let reflected_fact = orientation_fact(ctx, right_typed, &left_typed.knowledge, true, reflected_result.as_ref());
    let reflected_resolved = match reflected_result.as_ref() {
        Some(ResolvedDispatchResult::Found(resolved)) => Some(resolved.clone()),
        _ => None,
    };

    if let (Some(right_ty), Some(ResolvedDispatchResult::Found(reflected))) = (right_typed.knowledge.ty(), reflected_result.as_ref())
        && should_use_reflected_binary_target(ctx, &left_typed.knowledge, right_ty, &right_typed.knowledge, direct.as_ref(), reflected)
    {
        let reflected_first = matches!(direct, Some(ResolvedDispatchResult::Found(_)))
            && reflected_target_has_runtime_priority(ctx, left_typed.knowledge.ty(), right_ty, reflected);
        let premise = CallPremise::from_typed(ctx, right_typed);
        // The direct orientation stays executable after a reflected decline;
        // a conditional direct member keeps its own call edge.
        let direct_alternate = match direct.as_ref() {
            Some(ResolvedDispatchResult::Found(direct)) if direct_fact.is_ok() => Some(&**direct),
            _ => None,
        };
        ctx.record_selected_dispatch_with_alternate(reflected, direct_alternate);
        let target = CallableApplicationTarget::from_dispatch(reflected.clone());
        let arguments = vec![super::call::ApplicationArgument::PreAnalyzed {
            label: spec.reflected_argument_label(),
            typed: left_typed,
            source_expression: Some(left_expr),
            range: left_expr.range(),
        }];
        let typed = apply_resolved_callable(ctx, &target, &premise, &arguments, expected, range).into();
        let selection = BinarySelection {
            direct: direct_fact,
            reflected: reflected_fact,
            direct_resolved,
            reflected_resolved,
            chose_reflected: true,
            reflected_first,
        };
        return (typed, selection);
    }
    let selection = BinarySelection {
        direct: direct_fact,
        reflected: reflected_fact,
        direct_resolved,
        reflected_resolved,
        chose_reflected: false,
        reflected_first: false,
    };
    let premise = CallPremise::from_typed(ctx, left_typed);
    let arguments = vec![super::call::ApplicationArgument::PreAnalyzed {
        label: None,
        typed: right_typed,
        source_expression: Some(right_expr),
        range: right_expr.range(),
    }];
    let Some(direct) = direct else {
        let reason = match &left_typed.knowledge {
            TypeKnowledge::Unknown(_) => UnresolvedApplicationReason::PremiseUnknown,
            TypeKnowledge::Dynamic(reason) => UnresolvedApplicationReason::PremiseDynamic(reason.clone()),
            TypeKnowledge::Known(_) => unreachable!("known binary receiver has a type"),
        };
        let mut typed: TypedExpression = analyze_unresolved_application(ctx, &premise, &arguments, reason).into();
        // Equality's reserved root contract returns Bool for every receiver.
        // Retain the dynamic dispatch boundary (including its dependencies)
        // without losing that result contract at a callback inference site.
        if matches!(op, BinaryOp::Equal | BinaryOp::NotEqual)
            && matches!(typed.knowledge, TypeKnowledge::Dynamic(_))
            && matches!(typed.status, AnalysisStatus::DynamicBoundary(_))
            && typed.causal_invalidity == CausalInvalidity::Clean
            && let Some(boolean) = ctx.core_type(&ctx.core_ids.bool_.clone())
        {
            typed.knowledge = TypeKnowledge::assumed(boolean, EvidenceOrigin::CallableSignature).with_range(range);
        }
        return (typed, selection);
    };
    // The reflected orientation stays executable after a direct miss or
    // decline; a conditional reflected member keeps its own call edge.
    let reflected_alternate = match reflected_result.as_ref() {
        Some(ResolvedDispatchResult::Found(reflected)) if binary_target_may_accept(ctx, &left_typed.knowledge, &reflected.signature) => Some(reflected.clone()),
        _ => None,
    };
    let typed = match direct {
        ResolvedDispatchResult::Found(resolved) => {
            ctx.record_selected_dispatch_with_alternate(&resolved, reflected_alternate.as_deref());
            let target = CallableApplicationTarget::from_dispatch(resolved);
            let mut typed: TypedExpression = apply_resolved_callable(ctx, &target, &premise, &arguments, expected, range).into();
            if matches!(typed.status, crate::checker::analysis::AnalysisStatus::Ready)
                && let Some(operation) = typed
                    .callable
                    .as_ref()
                    .and_then(|callable| crate::const_native::ConstNativeRegistry::canonical().operation(callable))
            {
                match operation {
                    crate::const_native::ConstNativeOperation::TypeUnion => {
                        refine_type_union_bound(ctx, left_typed, right_typed, &mut typed);
                    }
                    crate::const_native::ConstNativeOperation::TypeIntersection => {
                        refine_type_intersection_bound(ctx, left_typed, right_typed, &mut typed);
                    }
                    _ => {}
                }
            }
            typed
        }
        ResolvedDispatchResult::Missing { .. } => {
            if generic_parameter_not_equal_boundary(ctx, left_typed, right_typed, op)
                && let Some(typed) = apply_generic_parameter_not_equal_dynamic_send(ctx, right_typed, &premise, &arguments, &selector, expected, range)
            {
                // != remains an ordinary selector send. An opened generic
                // parameter has no static dispatch owner, but its runtime
                // value uses the universal Any.!=(_) -> Bool contract.
                // Consume the argument through that contract, then retain the
                // runtime boundary without deriving anything from Eq or
                // attaching a case-trait certificate.
                typed
            } else {
                analyze_unresolved_application(ctx, &premise, &arguments, UnresolvedApplicationReason::DispatchMissing).into()
            }
        }
        ResolvedDispatchResult::Ambiguous(_) => {
            analyze_unresolved_application(ctx, &premise, &arguments, UnresolvedApplicationReason::DispatchAmbiguous(range)).into()
        }
        ResolvedDispatchResult::TraitTerminal(terminal) => {
            analyze_unresolved_application(ctx, &premise, &arguments, UnresolvedApplicationReason::TraitTerminal(terminal)).into()
        }
        ResolvedDispatchResult::Dynamic => analyze_unresolved_application(
            ctx,
            &premise,
            &arguments,
            UnresolvedApplicationReason::PremiseDynamic(DynamicReason::RuntimeReflection),
        )
        .into(),
    };
    (typed, selection)
}

/// Classifies only a same-parameter generic != miss as the universal Any
/// runtime send. Other missing selectors, including bottom-typed receivers,
/// keep their ordinary missing-dispatch result.
fn generic_parameter_not_equal_boundary(ctx: &CheckingContext<'_>, left: &TypedExpression, right: &TypedExpression, op: &BinaryOp) -> bool {
    if !matches!(op, BinaryOp::NotEqual)
        || !matches!(left.dispatch_lookup, crate::dispatch::DispatchLookup::Normal)
        || !left.status.is_ready()
        || !right.status.is_ready()
        || left.causal_invalidity != CausalInvalidity::Clean
        || right.causal_invalidity != CausalInvalidity::Clean
    {
        return false;
    }
    let Some(parameter_type) = left.knowledge.ty() else {
        return false;
    };
    right.knowledge.ty() == Some(parameter_type) && matches!(ctx.store.get(parameter_type), TypeData::Parameter(_))
}

/// Applies the ordinary `Any.!=(_) -> Bool` contract to a same-parameter
/// generic miss. The right operand must pass through the canonical Any
/// parameter expectation so active case-local type constraints can justify
/// widening an opened rigid. Only the result's knowledge is dynamic; this
/// remains an ordinary selector send and carries no Eq case authority.
fn apply_generic_parameter_not_equal_dynamic_send(
    ctx: &mut CheckingContext<'_>,
    right: &TypedExpression,
    premise: &CallPremise,
    arguments: &[ApplicationArgument<'_>],
    selector: &Selector,
    expected: &ExpectedType,
    range: SourceRange,
) -> Option<TypedExpression> {
    let any_declaration = ctx.core_ids.any.clone();
    let bool_declaration = ctx.core_ids.bool_.clone();
    let any_ty = ctx.store.nominal_type(any_declaration.clone());
    let bool_ty = ctx.store.nominal_type(bool_declaration);
    let ResolvedDispatchResult::Found(resolved) = ctx.resolve_dispatch_target(any_ty, selector, crate::dispatch::DispatchLookup::Normal) else {
        return None;
    };
    let [parameter] = resolved.signature.parameters.as_slice() else {
        return None;
    };
    if resolved.access_denied
        || resolved.abstract_contract
        || resolved.callable.try_declaration_owner() != Some(&any_declaration)
        || resolved.callable.side != DispatchSide::Instance
        || resolved.callable.selector != *selector
        || resolved.signature.selector != *selector
        || resolved.signature.generics.is_some()
        || resolved.signature.phantom_generic_arity != 0
        || resolved.signature.route.is_some()
        || parameter.external_label.is_some()
        || parameter.rest != telos_ast::ast::RestMode::None
        || parameter.ty.ty() != Some(any_ty)
        || resolved.signature.return_type.ty() != Some(bool_ty)
    {
        return None;
    }

    ctx.record_selected_dispatch(&resolved);
    let target = CallableApplicationTarget::from_dispatch(resolved);
    let call_result = if case_local_not_equal_operand(ctx, right) {
        let [
            ApplicationArgument::PreAnalyzed {
                label, range: argument_range, ..
            },
        ] = arguments
        else {
            return None;
        };
        let mut rhs = right.clone();
        // The canonical Any parameter contract erases this exact case-local
        // witness for the call. Keep its canonical type knowledge so the
        // ordinary Any argument relation still runs; dropping only the
        // query-local rigid skips the unrelated result-escape check.
        rhs.local_type = None;
        let checked_arguments = [ApplicationArgument::PreAnalyzed {
            label: *label,
            typed: &rhs,
            source_expression: None,
            range: *argument_range,
        }];
        apply_resolved_callable(ctx, &target, premise, &checked_arguments, expected, range)
    } else {
        apply_resolved_callable(ctx, &target, premise, arguments, expected, range)
    };
    let mut typed: TypedExpression = call_result.into();
    if matches!(typed.status, AnalysisStatus::Ready | AnalysisStatus::DynamicBoundary(_)) && typed.causal_invalidity == CausalInvalidity::Clean {
        let reason = DynamicReason::RuntimeReflection;
        typed.knowledge = TypeKnowledge::Dynamic(reason.clone());
        typed.status = AnalysisStatus::DynamicBoundary(reason);
        typed.provenance = Default::default();
        typed.local_type = None;
        typed.debug_assert_coherent();
    }
    Some(typed)
}

/// The RHS may erase only a rigid opened for the current case arm and at the
/// same closure depth. Other local rigids retain the normal escape check.
fn case_local_not_equal_operand(ctx: &CheckingContext<'_>, operand: &TypedExpression) -> bool {
    let closure_depth = ctx.closure_capture_depth();
    let Some(active) = ctx.active_case_witness.as_ref() else {
        return false;
    };
    if active.closure_depth != closure_depth {
        return false;
    }
    let Some(ty) = operand.knowledge.ty() else {
        return false;
    };
    let TypeData::Parameter(parameter) = ctx.store.get(ty) else {
        return false;
    };
    let Some(rigid) = active.case.rigid_for(*parameter) else {
        return false;
    };
    matches!(operand.local_type.as_ref(), Some(crate::types::rigid::LocalType::Rigid(opened)) if *opened == rigid)
}

/// The exact canonical TypeForm union preserves upper bounds, but never
/// synthesizes TestOf evidence. Use checked operand classifiers/denotations;
/// the operator spelling and expected result do not establish this proof.
fn refine_type_union_bound(ctx: &mut CheckingContext<'_>, left: &TypedExpression, right: &TypedExpression, result: &mut TypedExpression) {
    fn bound(store: &crate::types::TypeStore, operand: &TypedExpression) -> Option<TypeId> {
        if !matches!(operand.status, crate::checker::analysis::AnalysisStatus::Ready) {
            return None;
        }
        if let Some(SemanticDenotation::TypeForm(form)) = operand.denotation.as_ref()
            && store.is_proper_type(*form)
        {
            return Some(*form);
        }
        let ty = operand.knowledge.ty()?;
        if let Some(carrier) = crate::types::classifier::type_value_carrier(store, ty) {
            return carrier.proper_bound(store.any()).map(|(bound, _)| bound);
        }
        if let TypeData::ClassObject { declaration } = store.get(ty) {
            return store.nominal_type_id(declaration).filter(|ty| store.is_proper_type(*ty));
        }
        None
    }
    let (Some(left), Some(right)) = (bound(ctx.store, left), bound(ctx.store, right)) else {
        return;
    };
    let Some(builtins) = crate::typing_builtins::TypingBuiltins::shared() else {
        return;
    };
    let Some(origin) = ctx.declaration_info(&builtins.subtype_of).map(|info| info.form) else {
        return;
    };
    let bound = ctx.store.union(&[left, right]);
    if let Ok(refined) = ctx.store.apply_type_form(origin, &[bound]) {
        result.knowledge = result.knowledge.map_type(|_| refined);
    }
}

/// The exact canonical TypeForm intersection represents a proper type below
/// both operand bounds. Preserve that bound as a refined first-class type-value
/// classifier without minting membership/testability evidence.
fn refine_type_intersection_bound(ctx: &mut CheckingContext<'_>, left: &TypedExpression, right: &TypedExpression, result: &mut TypedExpression) {
    fn bound(store: &crate::types::TypeStore, operand: &TypedExpression) -> Option<TypeId> {
        if !matches!(operand.status, crate::checker::analysis::AnalysisStatus::Ready) {
            return None;
        }
        if let Some(SemanticDenotation::TypeForm(form)) = operand.denotation.as_ref()
            && store.is_proper_type(*form)
        {
            return Some(*form);
        }
        let ty = operand.knowledge.ty()?;
        if let Some(carrier) = crate::types::classifier::type_value_carrier(store, ty) {
            return carrier.proper_bound(store.any()).map(|(bound, _)| bound);
        }
        if let TypeData::ClassObject { declaration } = store.get(ty) {
            return store.nominal_type_id(declaration).filter(|ty| store.is_proper_type(*ty));
        }
        None
    }

    let (Some(left), Some(right)) = (bound(ctx.store, left), bound(ctx.store, right)) else {
        return;
    };
    let Some(builtins) = crate::typing_builtins::TypingBuiltins::shared() else {
        return;
    };
    let Some(origin) = ctx.declaration_info(&builtins.subtype_of).map(|info| info.form) else {
        return;
    };
    let bound = ctx.store.intersection(&[left, right]);
    if let Ok(refined) = ctx.store.apply_type_form(origin, &[bound]) {
        result.knowledge = result.knowledge.map_type(|_| refined);
    }
}

fn synthesize_binary_expr(ctx: &mut CheckingContext<'_>, binary: &BinaryExpr, expected: &ExpectedType) -> TypedExpression {
    let left_has_basis = super::algebraic_realization::contains_arithmetic_basis(ctx, &binary.left);
    let right_has_basis = super::algebraic_realization::contains_arithmetic_basis(ctx, &binary.right);
    let expects_algebra = expected
        .ty()
        .is_some_and(|target| super::algebraic_realization::is_canonical_algebra_type(ctx, target));
    if !left_has_basis && !right_has_basis && !expects_algebra {
        let has_binding_operand =
            matches!(binary.left.as_ref(), Expr::Var { .. } | Expr::GetProperty(_)) || matches!(binary.right.as_ref(), Expr::Var { .. } | Expr::GetProperty(_));
        if matches!(binary.op, BinaryOp::Multiply) && has_binding_operand {
            return synthesize_binding_binary_expr(ctx, binary, expected);
        }
        return synthesize_ordinary_binary_expr(ctx, binary, expected);
    }

    synthesize_algebraic_binary_expr(ctx, binary, expected, left_has_basis, right_has_basis)
}

fn synthesize_binding_binary_expr(ctx: &mut CheckingContext<'_>, binary: &BinaryExpr, expected: &ExpectedType) -> TypedExpression {
    // A source-only region scan cannot always recover an imported value's
    // canonical type. Analyze operands once, in source order, before trying
    // their checked realization. Keep these temporaries out of the dispatcher:
    // otherwise they occupy every recursive binary frame, including addition.
    let left_typed = analyze_expression(ctx, &binary.left, &ExpectedType::None);
    let right_typed = analyze_expression(ctx, &binary.right, &ExpectedType::None);
    finish_binding_binary_expr(ctx, binary, left_typed, right_typed, expected)
}

#[inline(never)]
fn finish_binding_binary_expr(
    ctx: &mut CheckingContext<'_>,
    binary: &BinaryExpr,
    left_typed: TypedExpression,
    right_typed: TypedExpression,
    expected: &ExpectedType,
) -> TypedExpression {
    if let Some(realized) = super::algebraic_realization::realize_scalar_basis_product(ctx, binary, &left_typed, &right_typed, expected) {
        return realized;
    }
    // Imports are not necessarily available during the first source pass.
    // Avoid diagnosing ordinary multiplication against a temporary unresolved
    // imported basis; the expression is revisited once the binding has its
    // canonical type and can be realized.
    if let TypeKnowledge::Unknown(UnknownReason::UnresolvedName(name)) = &left_typed.knowledge {
        return TypedExpression::unknown(UnknownReason::UnresolvedName(name.clone()));
    }
    if let TypeKnowledge::Unknown(UnknownReason::UnresolvedName(name)) = &right_typed.knowledge {
        return TypedExpression::unknown(UnknownReason::UnresolvedName(name.clone()));
    }
    apply_binary_operation_from_typed(
        ctx,
        &binary.left,
        &left_typed,
        binary.op.clone(),
        &binary.right,
        &right_typed,
        expected,
        binary.range,
    )
}

fn checked_case_operator(op: &BinaryOp) -> Option<super::analysis::CaseTraitOperator> {
    use super::analysis::CaseTraitOperator;
    Some(match op {
        BinaryOp::LessThan => CaseTraitOperator::LessThan,
        BinaryOp::LessThanOrEqual => CaseTraitOperator::LessThanOrEqual,
        BinaryOp::GreaterThan => CaseTraitOperator::GreaterThan,
        BinaryOp::GreaterThanOrEqual => CaseTraitOperator::GreaterThanOrEqual,
        BinaryOp::Compare => CaseTraitOperator::Compare,
        BinaryOp::Equal => CaseTraitOperator::Equal,
        _ => return None,
    })
}

fn is_case_trait_operator(op: &BinaryOp) -> bool {
    matches!(
        op,
        BinaryOp::Equal | BinaryOp::Compare | BinaryOp::LessThan | BinaryOp::LessThanOrEqual | BinaryOp::GreaterThan | BinaryOp::GreaterThanOrEqual
    )
}

fn analyze_binary_operand(ctx: &mut CheckingContext<'_>, operand: &Expr, expected: &ExpectedType, op: &BinaryOp) -> TypedExpression {
    let transfer_context = if is_case_trait_operator(op) {
        CaseCallTransferContext::DirectTraitOperand
    } else {
        CaseCallTransferContext::Disabled
    };
    ctx.with_case_call_transfer_context(transfer_context, |ctx| analyze_expression(ctx, operand, expected))
}

fn synthesize_ordinary_binary_expr(ctx: &mut CheckingContext<'_>, binary: &BinaryExpr, expected: &ExpectedType) -> TypedExpression {
    let left_typed = analyze_binary_operand(ctx, &binary.left, &ExpectedType::None, &binary.op);
    if matches!(binary.op, BinaryOp::And | BinaryOp::Or) {
        return synthesize_short_circuit_binary_expr(ctx, binary, expected, left_typed);
    }
    // A contextual enum constructor on the right needs the already-known left
    // type to establish its exact owner. Probe the canonical candidates first
    // so ordinary equality (including cross-type numeric equality) keeps its
    // normal independent operand synthesis.
    let right_expected = contextual_equality_operand_expectation(ctx, &binary.op, &left_typed, &binary.right);
    let right_typed = analyze_binary_operand(ctx, &binary.right, &right_expected, &binary.op);
    finish_ordinary_binary_expr(ctx, binary, left_typed, right_typed, expected)
}

#[inline(never)]
fn finish_ordinary_binary_expr(
    ctx: &mut CheckingContext<'_>,
    binary: &BinaryExpr,
    left_typed: TypedExpression,
    right_typed: TypedExpression,
    expected: &ExpectedType,
) -> TypedExpression {
    if let Some((selection, result)) = case_trait_requirement(ctx, &left_typed, &right_typed, &binary.op) {
        let mut typed = TypedExpression::established(result, EvidenceOrigin::CallableSignature, binary.range);
        crate::checker::composition::propagate_required_dependencies(&mut typed, &[left_typed, right_typed]);
        typed.case_trait_dispatch = Some(Box::new(selection));
        return typed;
    }
    apply_binary_operation_from_typed(
        ctx,
        &binary.left,
        &left_typed,
        binary.op.clone(),
        &binary.right,
        &right_typed,
        expected,
        binary.range,
    )
}

fn synthesize_short_circuit_binary_expr(
    ctx: &mut CheckingContext<'_>,
    binary: &BinaryExpr,
    expected: &ExpectedType,
    left_typed: TypedExpression,
) -> TypedExpression {
    let split = super::control::analyze_condition_split_with_typed(ctx, &binary.left, left_typed.clone());
    let (evaluated_flow, skipped_flow) = if matches!(binary.op, BinaryOp::And) {
        (split.when_true, split.when_false)
    } else {
        // TDR-0106: `C2` sees the false facts of `C1` for pruning only.
        let mut evaluated = split.when_false;
        evaluated.proofs.demote_positive_not_in(&ctx.flow.proofs);
        (evaluated, split.when_true)
    };

    // The right operand is checked only under the path that evaluates it.
    // The skipped path remains a separate predecessor until the operation has
    // been analyzed, so branch-local proof facts cannot become unconditional.
    ctx.flow = evaluated_flow;
    let right_typed = analyze_expression(ctx, &binary.right, &ExpectedType::None);
    super::control::diagnose_open_runtime_proof_conditions(ctx, &binary.right);
    let mut result = apply_binary_operation_from_typed(
        ctx,
        &binary.left,
        &left_typed,
        binary.op.clone(),
        &binary.right,
        &right_typed,
        expected,
        binary.range,
    );
    let evaluated_flow = ctx.flow.clone();
    let join_status = match ctx.join_flow_states(&[skipped_flow, evaluated_flow]) {
        Ok(flow) => {
            ctx.flow = flow;
            None
        }
        Err(failure) => Some(ctx.publish_flow_join_failure(failure, binary.range)),
    };
    if let Some(status) = join_status {
        result.status = status;
    }
    result
}

fn contextual_equality_operand_expectation(ctx: &mut CheckingContext<'_>, op: &BinaryOp, left: &TypedExpression, right: &Expr) -> ExpectedType {
    if !matches!(op, BinaryOp::Equal | BinaryOp::Same | BinaryOp::NotEqual) {
        return ExpectedType::None;
    }
    let Some(left_type) = left.knowledge.ty() else {
        return ExpectedType::None;
    };
    let Expr::UnqualifiedCall(call) = right else {
        return ExpectedType::None;
    };
    let arguments = application_arguments(&call.args);
    let StaticCallShape::Exact(slots) = static_call_shape(&arguments) else {
        return ExpectedType::None;
    };
    let Ok(selector) = Selector::method(&call.name, slots) else {
        return ExpectedType::None;
    };
    let expected = ExpectedType::proper_from(left_type, ExpectationOrigin::ExplicitCheck);
    let owners = super::contextual_variant::expected_owners(ctx, &expected);
    let (candidates, _) = super::contextual_variant::discover(ctx, &owners, |info| info.id.selector == selector);
    if candidates.is_empty() { ExpectedType::None } else { expected }
}

fn synthesize_algebraic_binary_expr(
    ctx: &mut CheckingContext<'_>,
    binary: &BinaryExpr,
    expected: &ExpectedType,
    left_has_basis: bool,
    right_has_basis: bool,
) -> TypedExpression {
    let scalar_basis_product = matches!(binary.op, BinaryOp::Multiply)
        && (super::algebraic_realization::is_basis_source(ctx, &binary.left) ^ super::algebraic_realization::is_basis_source(ctx, &binary.right));
    let left_scalar = super::algebraic_realization::is_embeddable_scalar_source(ctx, &binary.left);
    let right_scalar = super::algebraic_realization::is_embeddable_scalar_source(ctx, &binary.right);
    let no_expected = ExpectedType::None;
    let left_expected = if !scalar_basis_product && (left_has_basis || (right_has_basis && left_scalar)) {
        expected
    } else {
        &no_expected
    };
    let right_expected = if !scalar_basis_product && (right_has_basis || (left_has_basis && right_scalar)) {
        expected
    } else {
        &no_expected
    };
    let mut left_typed = analyze_expression(ctx, &binary.left, left_expected);
    let mut right_typed = analyze_expression(ctx, &binary.right, right_expected);
    if let Some(realized) = super::algebraic_realization::realize_scalar_basis_product(ctx, binary, &left_typed, &right_typed, expected) {
        return realized;
    }

    // A concrete sibling may establish the algebra for a direct basis value.
    // Retarget the already-checked child product without re-analyzing it, so
    // semantic dependencies and runtime single-evaluation order stay intact.
    let contextual_target = expected
        .ty()
        .filter(|ty| super::algebraic_realization::is_canonical_algebra_type(ctx, *ty))
        .or_else(|| {
            let left = left_typed.knowledge.ty()?;
            let right = right_typed.knowledge.ty()?;
            let left_algebra = super::algebraic_realization::is_canonical_algebra_type(ctx, left).then_some(left);
            let right_algebra = super::algebraic_realization::is_canonical_algebra_type(ctx, right).then_some(right);
            match (left_algebra, right_algebra) {
                (Some(target), None) | (None, Some(target)) => Some(target),
                (Some(left), Some(right)) if left == right => Some(left),
                _ => None,
            }
        });
    if let Some(target) = contextual_target {
        let contextual = ExpectedType::proper_from(target, ExpectationOrigin::AlgebraicArithmetic);
        if left_typed.contextual_realization.is_none() && super::algebraic_realization::is_basis_source(ctx, &binary.left) {
            if let Some(expression_id) = left_typed.expression_id {
                super::algebraic_realization::apply_contextual_realization(ctx, expression_id, &binary.left, &contextual, &mut left_typed);
                ctx.sync_expression_outcome(&left_typed);
            }
        }
        if right_typed.contextual_realization.is_none() && super::algebraic_realization::is_basis_source(ctx, &binary.right) {
            if let Some(expression_id) = right_typed.expression_id {
                super::algebraic_realization::apply_contextual_realization(ctx, expression_id, &binary.right, &contextual, &mut right_typed);
                ctx.sync_expression_outcome(&right_typed);
            }
        }
    }
    apply_binary_operation_from_typed(
        ctx,
        &binary.left,
        &left_typed,
        binary.op.clone(),
        &binary.right,
        &right_typed,
        expected,
        binary.range,
    )
}

fn synthesize_comparison_chain(ctx: &mut CheckingContext<'_>, chain: &ComparisonChainExpr) -> TypedExpression {
    if chain.operands.is_empty() {
        return TypedExpression::unknown(UnknownReason::NoTypeEvidence);
    }
    let operands: Vec<TypedExpression> = chain.operands.iter().map(|expr| analyze_expression(ctx, expr, &ExpectedType::None)).collect();

    let bool_decl = ctx.core_ids.bool_.clone();
    let bool_ty = ctx.core_type(&bool_decl).unwrap_or(ctx.store.unit());

    let mut link_results = Vec::new();
    for (i, op) in chain.operators.iter().enumerate() {
        if i + 1 >= operands.len() {
            break;
        }
        let left_expr = &chain.operands[i];
        let left_typed = &operands[i];
        let right_expr = &chain.operands[i + 1];
        let right_typed = &operands[i + 1];
        let link_range = left_expr.range().merge(&right_expr.range());
        let link_result = match op {
            RelationOp::Binary(b_op) => apply_binary_operation_from_typed(
                ctx,
                left_expr,
                left_typed,
                b_op.clone(),
                right_expr,
                right_typed,
                &ExpectedType::None,
                link_range,
            ),
            RelationOp::Understands => {
                let mut res = TypedExpression::established(bool_ty, EvidenceOrigin::Flow, link_range);
                if let Some(rhs_ty) = right_typed.knowledge.ty() {
                    let is_valid_rhs = |ty: TypeId| -> bool {
                        if matches!(ctx.store.get(ty), TypeData::Any | TypeData::Never) {
                            return true;
                        }
                        if let Some(decl) = ctx.store.nominal_origin_declaration(ty) {
                            if decl == &ctx.core_ids.symbol || decl == &ctx.core_ids.selector || decl.name.as_ref() == "SelectorPattern" {
                                return true;
                            }
                        }
                        false
                    };
                    let allowed = match ctx.store.get(rhs_ty).clone() {
                        TypeData::Union(members) => members.iter().all(|&m| is_valid_rhs(m)),
                        _ => is_valid_rhs(rhs_ty),
                    };
                    if !allowed {
                        let cause = ctx.emit_diagnostic(SemanticDiagnostic::error_in(
                            ctx.current_module.clone(),
                            DiagnosticCode::TypeMismatch,
                            "right-hand side of `understands` must be a Selector, SelectorPattern, or Symbol",
                            right_expr.range(),
                        ));
                        if let Some(cause) = cause {
                            res.invalidate(cause);
                        }
                    }
                }
                res
            }
        };
        link_results.push(link_result);
    }

    let knowledge = if link_results.is_empty() {
        TypeKnowledge::Unknown(UnknownReason::NoTypeEvidence)
    } else {
        crate::types::evidence::compose_required_knowledge(link_results.iter().map(|l| l.knowledge.clone()), EvidenceOrigin::Flow, |_types| Ok(bool_ty))
    };

    let mut causal = operands.iter().fold(CausalInvalidity::Clean, |acc, op| acc.join(op.causal_invalidity));
    for link in &link_results {
        causal = causal.join(link.causal_invalidity);
    }

    let mut result = TypedExpression::new(match knowledge {
        TypeKnowledge::Known(_) => knowledge.with_range(chain.range),
        other => other,
    });
    result.causal_invalidity = causal;
    crate::checker::composition::propagate_required_dependencies(&mut result, &operands);
    crate::checker::composition::propagate_required_dependencies(&mut result, &link_results);
    result
}

fn synthesize_membership_expr(ctx: &mut CheckingContext<'_>, m: &MembershipExpr) -> TypedExpression {
    let left = analyze_expression(ctx, &m.left, &ExpectedType::None);
    let right = analyze_expression(ctx, &m.right, &ExpectedType::None);
    let premise = CallPremise::from_typed(ctx, &right);
    let arguments = [super::call::ApplicationArgument::PreAnalyzed {
        label: None,
        typed: &left,
        source_expression: Some(&m.left),
        range: m.left.range(),
    }];
    let bool_expected = boolean_result_expectation(ctx);
    let Some(right_ty) = right.knowledge.ty() else {
        let reason = match &right.knowledge {
            TypeKnowledge::Unknown(_) => {
                if matches!(right.status, AnalysisStatus::Invalid(_) | AnalysisStatus::Suppressed(_)) {
                    UnresolvedApplicationReason::PremiseInvalidUnavailable
                } else {
                    UnresolvedApplicationReason::PremiseUnknown
                }
            }
            TypeKnowledge::Dynamic(reason) => UnresolvedApplicationReason::PremiseDynamic(reason.clone()),
            TypeKnowledge::Known(_) => unreachable!("known membership receiver has a type"),
        };
        let mut result: TypedExpression = analyze_unresolved_application(ctx, &premise, &arguments, reason).into();
        crate::checker::composition::propagate_required_dependencies(&mut result, &[left, right]);
        return result;
    };

    let Ok(selector) = Selector::method("contains", vec![SelectorSlot::Positional]) else {
        return TypedExpression::unknown(UnknownReason::SuppressedByInvalidCause);
    };
    let mut result: TypedExpression = match ctx.resolve_dispatch_target(right_ty, &selector, right.dispatch_lookup.clone()) {
        ResolvedDispatchResult::Found(resolved) => {
            let target = CallableApplicationTarget::from_dispatch(resolved);
            apply_resolved_callable(ctx, &target, &premise, &arguments, &bool_expected, m.range).into()
        }
        ResolvedDispatchResult::Missing { .. } => {
            analyze_unresolved_application(ctx, &premise, &arguments, UnresolvedApplicationReason::DispatchMissing).into()
        }
        ResolvedDispatchResult::Ambiguous(_) => {
            analyze_unresolved_application(ctx, &premise, &arguments, UnresolvedApplicationReason::DispatchAmbiguous(m.range)).into()
        }
        ResolvedDispatchResult::TraitTerminal(terminal) => {
            analyze_unresolved_application(ctx, &premise, &arguments, UnresolvedApplicationReason::TraitTerminal(terminal)).into()
        }
        ResolvedDispatchResult::Dynamic => analyze_unresolved_application(
            ctx,
            &premise,
            &arguments,
            UnresolvedApplicationReason::PremiseDynamic(DynamicReason::RuntimeReflection),
        )
        .into(),
    };
    crate::checker::composition::propagate_required_dependencies(&mut result, &[left, right]);
    if m.negated {
        result = apply_boolean_not(ctx, result, &bool_expected, m.range);
    }
    result
}

fn synthesize_is_membership_expr(ctx: &mut CheckingContext<'_>, m: &IsMembershipExpr) -> TypedExpression {
    let left = analyze_expression(ctx, &m.left, &ExpectedType::None);
    let candidates = analyze_expression(ctx, &m.candidates, &ExpectedType::None);
    let bool_ty = ctx.core_type(&ctx.core_ids.bool_.clone());
    let knowledge = match bool_ty {
        Some(bool_ty) => {
            crate::types::evidence::compose_required_knowledge([left.knowledge.clone(), candidates.knowledge.clone()], EvidenceOrigin::Flow, |_| Ok(bool_ty))
        }
        None => TypeKnowledge::Unknown(UnknownReason::SuppressedByInvalidCause),
    };
    let mut result = TypedExpression::new(knowledge);
    crate::checker::composition::propagate_required_dependencies(&mut result, &[left, candidates]);
    result
}

fn boolean_result_expectation(ctx: &mut CheckingContext<'_>) -> ExpectedType {
    ctx.core_type(&ctx.core_ids.bool_.clone())
        .map(|ty| ExpectedType::proper_from(ty, ExpectationOrigin::GenericResult))
        .unwrap_or_default()
}

fn apply_boolean_not(ctx: &mut CheckingContext<'_>, value: TypedExpression, expected: &ExpectedType, range: SourceRange) -> TypedExpression {
    let premise = CallPremise::from_typed(ctx, &value);
    let Some(value_ty) = value.knowledge.ty() else {
        return value;
    };
    let Ok(selector) = Selector::getter("not") else {
        return value;
    };
    let result = match ctx.resolve_dispatch_target(value_ty, &selector, value.dispatch_lookup.clone()) {
        ResolvedDispatchResult::Found(resolved) => {
            let target = CallableApplicationTarget::from_dispatch(resolved);
            apply_resolved_callable(ctx, &target, &premise, &[], expected, range).into()
        }
        ResolvedDispatchResult::Missing { .. } => analyze_unresolved_application(ctx, &premise, &[], UnresolvedApplicationReason::DispatchMissing).into(),
        ResolvedDispatchResult::Ambiguous(_) => {
            analyze_unresolved_application(ctx, &premise, &[], UnresolvedApplicationReason::DispatchAmbiguous(range)).into()
        }
        ResolvedDispatchResult::TraitTerminal(terminal) => {
            analyze_unresolved_application(ctx, &premise, &[], UnresolvedApplicationReason::TraitTerminal(terminal)).into()
        }
        ResolvedDispatchResult::Dynamic => analyze_unresolved_application(
            ctx,
            &premise,
            &[],
            UnresolvedApplicationReason::PremiseDynamic(DynamicReason::RuntimeReflection),
        )
        .into(),
    };
    let mut result = result;
    crate::checker::composition::propagate_required_dependencies(&mut result, &[value]);
    result
}

fn should_use_reflected_binary_target(
    ctx: &mut CheckingContext<'_>,
    left: &TypeKnowledge,
    right_ty: TypeId,
    right: &TypeKnowledge,
    direct: Option<&ResolvedDispatchResult>,
    reflected: &ResolvedDispatch,
) -> bool {
    if !binary_target_may_accept(ctx, left, &reflected.signature) {
        return false;
    }

    match direct {
        None | Some(ResolvedDispatchResult::Missing { .. }) => true,
        Some(ResolvedDispatchResult::Found(direct)) => {
            reflected_target_has_runtime_priority(ctx, left.ty(), right_ty, reflected) || binary_target_refutes(ctx, right, &direct.signature)
        }
        Some(ResolvedDispatchResult::Ambiguous(_) | ResolvedDispatchResult::TraitTerminal(_) | ResolvedDispatchResult::Dynamic) => false,
    }
}

fn binary_generic_nominal_refutation(ctx: &CheckingContext<'_>, actual: &TypeKnowledge, signature: &CallableSignature) -> bool {
    if !signature.generics.as_ref().is_some_and(|generics| !generics.parameters.is_empty()) {
        return false;
    }
    let (Some(actual), Some(expected)) = (actual.ty(), signature.parameters.first().and_then(|parameter| parameter.ty.ty())) else {
        return false;
    };
    let (Some(actual_owner), Some(expected_owner)) = (ctx.store.nominal_origin_declaration(actual), ctx.store.nominal_origin_declaration(expected)) else {
        return false;
    };
    actual_owner != expected_owner && !ctx.hierarchy.is_subclass(actual_owner, expected_owner)
}

fn binary_target_may_accept(ctx: &mut CheckingContext<'_>, actual: &TypeKnowledge, signature: &CallableSignature) -> bool {
    if binary_generic_nominal_refutation(ctx, actual, signature) {
        return false;
    }
    if signature.generics.as_ref().is_some_and(|generics| !generics.parameters.is_empty()) {
        return true;
    }
    let Some(parameter) = signature.parameters.first() else {
        return false;
    };
    let Some(expected) = parameter.ty.ty() else {
        return true;
    };
    !matches!(ctx.check_knowledge_against_type(actual, expected), RelationOutcome::Refuted(_))
}

fn binary_target_refutes(ctx: &mut CheckingContext<'_>, actual: &TypeKnowledge, signature: &CallableSignature) -> bool {
    if binary_generic_nominal_refutation(ctx, actual, signature) {
        return true;
    }
    if signature.generics.as_ref().is_some_and(|generics| !generics.parameters.is_empty()) {
        return false;
    }
    let Some(expected) = signature.parameters.first().and_then(|parameter| parameter.ty.ty()) else {
        return false;
    };
    matches!(ctx.check_knowledge_against_type(actual, expected), RelationOutcome::Refuted(_))
}

fn reflected_target_has_runtime_priority(ctx: &CheckingContext<'_>, left_ty: Option<TypeId>, right_ty: TypeId, reflected: &ResolvedDispatch) -> bool {
    let Some(left) = left_ty.and_then(|ty| nominal_instance_declaration(ctx, ty)) else {
        return false;
    };
    let Some(right) = nominal_instance_declaration(ctx, right_ty) else {
        return false;
    };
    right != left
        && ctx.hierarchy.is_subclass(&right, &left)
        && reflected.callable.declaration_owner() != &left
        && ctx.hierarchy.is_subclass(reflected.callable.declaration_owner(), &left)
}

fn nominal_instance_declaration(ctx: &CheckingContext<'_>, mut ty: TypeId) -> Option<DeclarationId> {
    loop {
        match ctx.store.get(ty) {
            TypeData::Nominal { declaration } => return Some(declaration.clone()),
            TypeData::Applied { origin, .. } => ty = *origin,
            _ => return None,
        }
    }
}

fn synthesize_unary_expr(ctx: &mut CheckingContext<'_>, unary: &UnaryExpr, expected: &ExpectedType) -> TypedExpression {
    let operand_expected = if matches!(unary.op, UnaryOp::Plus | UnaryOp::Minus) && super::algebraic_realization::contains_arithmetic_basis(ctx, &unary.expr) {
        expected
    } else {
        &ExpectedType::None
    };
    let operand_typed = analyze_expression(ctx, &unary.expr, operand_expected);
    ctx.stage_caller_surface(operand_typed.knowledge.ty());
    let premise = CallPremise::from_typed(ctx, &operand_typed);

    let op_name = match unary.op {
        UnaryOp::Plus => "+",
        UnaryOp::Minus => "-",
        UnaryOp::Not => "not",
        UnaryOp::BitNot => "~",
    };

    let Some(operand_ty) = operand_typed.knowledge.ty() else {
        let reason = match &operand_typed.knowledge {
            TypeKnowledge::Unknown(_) => UnresolvedApplicationReason::PremiseUnknown,
            TypeKnowledge::Dynamic(reason) => UnresolvedApplicationReason::PremiseDynamic(reason.clone()),
            TypeKnowledge::Known(_) => unreachable!("known unary receiver has a type"),
        };
        return analyze_unresolved_application(ctx, &premise, &[], reason).into();
    };
    let Ok(selector) = Selector::getter(op_name) else {
        return analyze_unresolved_application(ctx, &premise, &[], UnresolvedApplicationReason::DispatchMissing).into();
    };
    match ctx.resolve_dispatch_target(operand_ty, &selector, operand_typed.dispatch_lookup.clone()) {
        ResolvedDispatchResult::Found(resolved) => {
            let target = CallableApplicationTarget::from_dispatch(resolved);
            apply_resolved_callable(ctx, &target, &premise, &[], expected, unary.range).into()
        }
        ResolvedDispatchResult::Missing { .. } => analyze_unresolved_application(ctx, &premise, &[], UnresolvedApplicationReason::DispatchMissing).into(),
        ResolvedDispatchResult::Ambiguous(_) => {
            analyze_unresolved_application(ctx, &premise, &[], UnresolvedApplicationReason::DispatchAmbiguous(unary.range)).into()
        }
        ResolvedDispatchResult::TraitTerminal(terminal) => {
            analyze_unresolved_application(ctx, &premise, &[], UnresolvedApplicationReason::TraitTerminal(terminal)).into()
        }
        ResolvedDispatchResult::Dynamic => analyze_unresolved_application(
            ctx,
            &premise,
            &[],
            UnresolvedApplicationReason::PremiseDynamic(DynamicReason::RuntimeReflection),
        )
        .into(),
    }
}

fn project_tuple_property(ctx: &mut CheckingContext<'_>, get: &GetPropertyExpr, recv: &TypedExpression) -> TypedExpression {
    use crate::types::projection::ProjectionNormalizationResult as P;
    use crate::types::tuple_calculus::{CalculusControl, InhabitanceAuthority, LookupFacts, LookupKey, Observation, Presence, lookup};
    use telos_ast::ast::PropertyKey;

    let reject = |ctx: &mut CheckingContext<'_>, message: &str| {
        let mut result = TypedExpression::unknown(UnknownReason::UncheckedExpression);
        if let Some(cause) = ctx.emit_diagnostic(SemanticDiagnostic::error_in(
            ctx.current_module.clone(),
            DiagnosticCode::TupleInvalidProjection,
            message,
            get.property_range.unwrap_or(get.range),
        )) {
            result.invalidate(cause);
        }
        result
    };
    let Some(owner_form) = recv.knowledge.ty() else {
        return reject(ctx, "ordinal access requires a statically known Tuple");
    };
    let integer;
    let key = match &get.property {
        PropertyKey::Named(name) => LookupKey::Symbol(name),
        PropertyKey::Ordinal(digits) => {
            let Ok(index) = digits.parse::<u32>() else {
                return reject(ctx, "Tuple ordinal exceeds the supported coordinate range");
            };
            integer = num_bigint::BigInt::from(index);
            LookupKey::Integer(&integer)
        }
    };
    let control = ctx.control.clone();
    let resolver = &ctx.resolver;
    let enums = resolver.enum_semantics_table();
    let data = resolver.data_semantics_table();
    let observe = |owner: &crate::identity::DeclarationId, is_enum| resolver.observe_inhabitance_owner(owner, is_enum);
    let observe_missing = |owner: &crate::identity::DeclarationId| resolver.observe_missing_inhabitance_owner(owner);
    let authority = InhabitanceAuthority {
        declarations: ctx.declarations,
        hierarchy: &ctx.hierarchy,
        enums: enums.as_deref(),
        data: data.as_deref(),
        observe: &observe,
        observe_missing: Some(&observe_missing),
    };
    let facts = control.relation(|budget, cancel| {
        lookup(
            ctx.store,
            owner_form,
            key,
            &mut CalculusControl {
                budget,
                cancel,
                authority: Some(authority),
            },
        )
    });
    let unavailable = |status| TypedExpression::unknown(UnknownReason::UncheckedExpression).with_status(status);
    let (value_type, slot) = match facts {
        Ok(Observation::Resolved(LookupFacts {
            payload,
            slot: Some(slot),
            presence: Presence::Guaranteed,
            ..
        })) => (payload, slot),
        Err(P::Cancelled) => return unavailable(AnalysisStatus::Cancelled),
        Err(P::BudgetExceeded(report)) => return unavailable(AnalysisStatus::BudgetExceeded(report)),
        Err(P::Blocked(reason)) => return unavailable(AnalysisStatus::Blocked(reason)),
        _ => return reject(ctx, "Tuple projection requires a guaranteed component at one fixed lane and index"),
    };
    let knowledge = recv
        .knowledge
        .derive_known_type(value_type, EvidenceOrigin::ContextualDerivation)
        .with_range(get.range);
    let mut result = TypedExpression::new(knowledge);
    super::composition::propagate_required_dependencies(&mut result, std::slice::from_ref(recv));
    if matches!(result.status, AnalysisStatus::Ready)
        && let (Some(expression), Some(receiver)) = (ctx.current_expression_id(), recv.expression_id)
    {
        ctx.record_associated_resolution(
            expression,
            AssociatedResolution {
                owner_form,
                lookup_owner: ctx.core_ids.tuple.clone(),
                family: None,
                kind: AssociatedResolutionKind::TupleProjection {
                    receiver,
                    key: get.property.clone(),
                    slot,
                    value_type,
                },
            },
        );
    }
    result
}

fn synthesize_get_property(ctx: &mut CheckingContext<'_>, get: &GetPropertyExpr, expected: &ExpectedType) -> TypedExpression {
    let recv_typed = analyze_expression(ctx, &get.object, &ExpectedType::None);
    if let Some(spec_str) = get.format_spec.as_deref() {
        validate_interpolation_format_spec(ctx, spec_str, &recv_typed, get.range);
        if get.interpolation_site.is_some()
            && get.property.name() == Some("toDebug")
            && recv_typed.knowledge.ty().is_some_and(|ty| ctx.store.tuple_shape(ty).is_some())
        {
            let string_ty = ctx.store.nominal(ctx.core_ids.string.clone());
            return TypedExpression::new(
                recv_typed
                    .knowledge
                    .derive_known_type(string_ty, EvidenceOrigin::ContextualDerivation)
                    .with_range(get.range),
            );
        }
    }
    ctx.stage_caller_surface(recv_typed.knowledge.ty());
    let Some(name) = get.property.name() else {
        return project_tuple_property(ctx, get, &recv_typed);
    };
    if name == "arguments"
        && let Some(recv_ty) = recv_typed.knowledge.ty()
        && let Some(arm) = super::selector_interception::active_single_arm_for_invocation(ctx, recv_ty)
    {
        return TypedExpression::new(
            recv_typed
                .knowledge
                .derive_known_type(arm.arguments_tuple, EvidenceOrigin::ContextualDerivation)
                .with_range(get.range),
        );
    }
    if let Some(SemanticDenotation::ModuleDescriptor(target_module)) = recv_typed.denotation.clone() {
        let selector = Selector::getter(name).ok();
        let Some(selector) = selector else {
            return TypedExpression::unknown(UnknownReason::UncheckedExpression);
        };
        let mut exact_route_absent = false;
        if target_module == ctx.current_module {
            // Current module internal getter
            let route = ctx.resolve_internal_module_route(&target_module, &selector);
            let callable = match route {
                ModuleRouteResolution::Unavailable => None,
                ModuleRouteResolution::AvailableAbsent => {
                    exact_route_absent = true;
                    None
                }
                ModuleRouteResolution::AvailablePresent(route) => route.callable().cloned(),
            };
            if let Some(callable) = callable
                && let Some(sig) = ctx.resolve_callable_signature(&callable)
            {
                let projected = crate::checker::declaration_signature::project_semantic_signature(sig);
                let target = CallableApplicationTarget::exact(callable, projected);
                let premise = CallPremise::from_typed(ctx, &recv_typed);
                return apply_resolved_callable(ctx, &target, &premise, &[], expected, get.range).into();
            }
            let declaration = DeclarationId::new(ctx.current_module.clone(), name.into());
            if let Some(info) = ctx.declaration_info(&declaration) {
                if let Some(class_object_type) = info.class_object_type {
                    return TypedExpression::established(class_object_type, EvidenceOrigin::DeclarationSemantics, get.range)
                        .with_denotation(SemanticDenotation::TypeForm(info.form));
                }
            } else if let Some(form) = ctx.resolver.resolve_alias_form(&declaration) {
                if let Some(value_type) = type_form_descriptor_type(ctx, form) {
                    return TypedExpression::established(value_type, EvidenceOrigin::DeclarationSemantics, get.range)
                        .with_denotation(SemanticDenotation::TypeForm(form));
                }
            }
            if let Some(fact) = ctx.lookup_local(name) {
                let mut typed = TypedExpression::new(fact.knowledge.clone().with_range(get.range));
                typed.denotation = fact.denotation.clone();
                return typed;
            }
        } else {
            // External module public getter
            let route = ctx.resolve_module_route(&target_module, &selector);
            match route {
                ModuleRouteResolution::Unavailable => {}
                ModuleRouteResolution::AvailableAbsent => exact_route_absent = true,
                ModuleRouteResolution::AvailablePresent(route) => match route.target {
                    telos_modules::interface::LinkedModuleRouteTarget::Function {
                        module: provider,
                        selector: canonical_selector,
                    } => {
                        let callable = crate::identity::CallableId::new(
                            crate::identity::module_behavior_declaration(provider.clone()),
                            canonical_selector.clone(),
                            DispatchSide::Instance,
                        );
                        if let Some(sig) = ctx.resolve_callable_signature(&callable) {
                            let projected = crate::checker::declaration_signature::project_semantic_signature(sig);
                            let target = CallableApplicationTarget::exact(callable, projected);
                            let premise = CallPremise::from_typed(ctx, &recv_typed);
                            return apply_resolved_callable(ctx, &target, &premise, &[], expected, get.range).into();
                        }
                    }
                    telos_modules::interface::LinkedModuleRouteTarget::Binding { symbol, semantics, .. } => {
                        if semantics == telos_modules::interface::ModuleBindingSemantics::Declaration {
                            let declaration = DeclarationId::new(symbol.module.clone(), symbol.name.clone());
                            if let Some(info) = ctx.declaration_info(&declaration) {
                                if let Some(class_object_type) = info.class_object_type {
                                    return TypedExpression::established(class_object_type, EvidenceOrigin::DeclarationSemantics, get.range)
                                        .with_denotation(SemanticDenotation::TypeForm(info.form));
                                }
                            } else if let Some(form) = ctx.resolver.resolve_alias_form(&declaration) {
                                if let Some(value_type) = type_form_descriptor_type(ctx, form) {
                                    return TypedExpression::established(value_type, EvidenceOrigin::DeclarationSemantics, get.range)
                                        .with_denotation(SemanticDenotation::TypeForm(form));
                                }
                            }
                        } else if let Some(fact) = ctx.module_binding_fact(&symbol.module, &symbol) {
                            ctx.record_semantic_dependency(SemanticDependency::ModuleStaticBindings(symbol.module.clone()));
                            let mut typed = TypedExpression::new(fact.state.current.clone().with_range(get.range));
                            typed.denotation = fact.state.denotation.clone();
                            return typed;
                        }
                    }
                    telos_modules::interface::LinkedModuleRouteTarget::Module(child_id) => {
                        let key = if child_id.path.is_root() {
                            telos_native_meta::UniverseKey::Package
                        } else {
                            telos_native_meta::UniverseKey::Module
                        };
                        let decl = crate::core_surface::identity::universe_declaration(key);
                        let module_type = ctx.instance_type_of(&decl).unwrap_or_else(|| ctx.store.nominal(decl));
                        return TypedExpression::established(module_type, EvidenceOrigin::DeclarationSemantics, get.range)
                            .with_denotation(SemanticDenotation::ModuleDescriptor(child_id));
                    }
                },
            }
        }
        if exact_route_absent {
            emit_missing_module_route(ctx, &target_module, &selector, get.range);
        }
        let premise = CallPremise::from_typed(ctx, &recv_typed);
        return analyze_unresolved_application(ctx, &premise, &[], UnresolvedApplicationReason::DispatchMissing).into();
    }
    let premise = CallPremise::from_typed(ctx, &recv_typed);
    let Some(recv_ty) = recv_typed.knowledge.ty() else {
        let reason = match &recv_typed.knowledge {
            TypeKnowledge::Unknown(_) => {
                if matches!(recv_typed.status, AnalysisStatus::Invalid(_) | AnalysisStatus::Suppressed(_)) {
                    UnresolvedApplicationReason::PremiseInvalidUnavailable
                } else {
                    UnresolvedApplicationReason::PremiseUnknown
                }
            }
            TypeKnowledge::Dynamic(reason) => UnresolvedApplicationReason::PremiseDynamic(reason.clone()),
            TypeKnowledge::Known(_) => unreachable!("known property receiver has a type"),
        };
        return analyze_unresolved_application(ctx, &premise, &[], reason).into();
    };
    if get.property == "value"
        && is_family_activation_type(ctx.store, recv_ty)
        && let Some(result) = synthesize_family_getter_activation(ctx, recv_ty, recv_typed.denotation.as_ref(), &premise, expected, get.range)
    {
        return result;
    }
    let receiver_form = receiver_type_form(&recv_typed);

    // A closed structural Record exposes symbol-keyed fields as exact
    // structural properties. As with Pack labels, this bypasses selector
    // dispatch and lowers through the exact logical product slot.
    if let TypeData::Record(row_id) = ctx.store.get(recv_ty).clone() {
        let row = ctx.store.record_row(row_id);
        if matches!(row.tail, RecordRowTail::Closed)
            && let Some((logical_index, field)) = row.fields.iter().enumerate().find(|(_, field)| field.key.as_symbol() == Some(name))
        {
            let value_type = field.ty;
            let knowledge = recv_typed
                .knowledge
                .derive_known_type(value_type, EvidenceOrigin::ContextualDerivation)
                .with_range(get.range);
            let mut typed = TypedExpression::new(knowledge);
            typed.causal_invalidity = recv_typed.causal_invalidity;
            if let Some(expression) = ctx.current_expression_id() {
                ctx.record_associated_resolution(
                    expression,
                    AssociatedResolution {
                        owner_form: recv_ty,
                        lookup_owner: crate::core_surface::identity::StructuralDomainUniverseIds::canonical().record.clone(),
                        family: None,
                        kind: AssociatedResolutionKind::DataExpansionField {
                            logical_index: logical_index as u32,
                            value_type,
                        },
                    },
                );
            }
            return typed;
        }
    }

    // A closed first-class Pack exposes its statically known labeled lane as
    // structural properties. This is not ordinary selector dispatch: the label
    // is part of the Pack type and lowering projects the exact logical product
    // slot directly. Open/symbolic Pack shapes continue through normal lookup.
    if let TypeData::Pack(pack) = ctx.store.get(recv_ty).clone()
        && pack.is_closed()
        && let Some((logical_index, element)) = pack.elements.iter().enumerate().find(|(_, element)| element.label.as_deref() == Some(name))
    {
        let value_type = element.ty;
        let knowledge = recv_typed
            .knowledge
            .derive_known_type(value_type, EvidenceOrigin::ContextualDerivation)
            .with_range(get.range);
        let mut typed = TypedExpression::new(knowledge);
        typed.causal_invalidity = recv_typed.causal_invalidity;
        if let Some(expression) = ctx.current_expression_id() {
            ctx.record_associated_resolution(
                expression,
                AssociatedResolution {
                    owner_form: recv_ty,
                    lookup_owner: ctx.core_ids.pack.clone(),
                    family: None,
                    kind: AssociatedResolutionKind::DataExpansionField {
                        logical_index: logical_index as u32,
                        value_type,
                    },
                },
            );
        }
        return typed;
    }

    // 0. Check Data Component on nominal data instance. A type parameter
    // whose generic evidence bounds it by a nominal data type reads that
    // type's components: every value of the parameter is such a value.
    let data_receiver = data_component_receiver(ctx, recv_ty);
    if let Some(decl_id) = ctx.store.nominal_origin_declaration(data_receiver).cloned() {
        if let Some(data_info) = ctx.data_info(&decl_id).cloned() {
            // Expansion-only fields have no declaration-owned component ID.
            // Resolve them from the receiver's exact canonical specialization
            // and publish a direct logical-slot fact for lowering.
            if let Ok(shape) = crate::data_semantics::materialize_data_product_shape(ctx.store, &data_info, data_receiver)
                && shape.state == crate::data_semantics::DataProductShapeState::Concrete
                && let Some((logical_index, component)) = shape.components.iter().enumerate().find(|(_, component)| {
                    component.component.is_none()
                        && (component.local_name.as_deref() == Some(name) || component.label.as_deref() == Some(name))
                        && component.ty.is_some()
                })
                && let Some(value_type) = component.ty
            {
                let knowledge = recv_typed
                    .knowledge
                    .derive_known_type(value_type, EvidenceOrigin::ContextualDerivation)
                    .with_range(get.range);
                let mut typed = TypedExpression::new(knowledge);
                typed.causal_invalidity = recv_typed.causal_invalidity;
                if let Some(expression) = ctx.current_expression_id() {
                    ctx.record_associated_resolution(
                        expression,
                        AssociatedResolution {
                            owner_form: recv_ty,
                            lookup_owner: decl_id.clone(),
                            family: None,
                            kind: AssociatedResolutionKind::DataExpansionField {
                                logical_index: logical_index as u32,
                                value_type,
                            },
                        },
                    );
                }
                return typed;
            }
        }
    }

    // 1. Check Field on class surface
    let field_read = if let Some(form) = receiver_form {
        ctx.store
            .nominal_origin_declaration(form)
            .cloned()
            .and_then(|declaration| ctx.resolve_field_read(&declaration, crate::identity::DispatchSide::Class, name))
    } else {
        match ctx.store.get(recv_ty).clone() {
            TypeData::ClassObject { declaration } => ctx.resolve_field_read(&declaration, crate::identity::DispatchSide::Class, name),
            TypeData::Nominal { declaration } => ctx.resolve_field_read(&declaration, crate::identity::DispatchSide::Instance, name),
            _ => None,
        }
    };
    if let Some((field, field_k, field_causal)) = field_read {
        let field_k = specialize_class_side_member_knowledge(ctx, receiver_form, &field.owner, field_k);
        let mut typed = TypedExpression::new(field_k.with_range(get.range));
        typed.causal_invalidity = recv_typed.causal_invalidity.join(field_causal);
        return typed;
    }

    // 2. Check Getter selector
    if let Ok(sel) = Selector::getter(name) {
        match ctx.resolve_dispatch_target_with_specialization(
            recv_ty,
            receiver_form,
            receiver_trait_dispatch_side(&recv_typed),
            &sel,
            recv_typed.dispatch_lookup.clone(),
        ) {
            ResolvedDispatchResult::Found(resolved) => {
                let target = specialize_class_side_target(ctx, CallableApplicationTarget::from_dispatch(resolved), receiver_form);
                let result = apply_resolved_callable(ctx, &target, &premise, &[], expected, get.range);
                return result.into();
            }
            ResolvedDispatchResult::Missing { visited_owners } => {
                let complete = |ctx: &CheckingContext<'_>, owners: &[DeclarationId]| {
                    owners.first() == Some(&ctx.core_ids.tuple)
                        && owners.iter().all(|owner| {
                            ctx.dispatch.get().get_surface(owner).is_some()
                                && !ctx
                                    .dispatch
                                    .get()
                                    .get_conditional_members(&crate::impls::InherentImplTarget::Declaration(owner.clone()))
                                    .is_some_and(|members| members.get_member(DispatchSide::Instance, &sel).is_some())
                        })
                };
                if ctx.store.tuple_shape(recv_ty).is_some() && complete(ctx, &visited_owners) {
                    return project_tuple_property(ctx, get, &recv_typed);
                }
                if let TypeData::Union(arms) = ctx.store.get(recv_ty).clone()
                    && arms.iter().all(|&arm| ctx.store.tuple_shape(arm).is_some())
                {
                    for &arm in arms.iter() {
                        let ResolvedDispatchResult::Missing { visited_owners } = ctx.resolve_dispatch_target(arm, &sel, recv_typed.dispatch_lookup.clone())
                        else {
                            return analyze_unresolved_application(ctx, &premise, &[], UnresolvedApplicationReason::DispatchMissing).into();
                        };
                        if !complete(ctx, &visited_owners) {
                            return analyze_unresolved_application(ctx, &premise, &[], UnresolvedApplicationReason::DispatchMissing).into();
                        }
                    }
                    return project_tuple_property(ctx, get, &recv_typed);
                }
            }
            ResolvedDispatchResult::Ambiguous(_) => {
                return analyze_unresolved_application(ctx, &premise, &[], UnresolvedApplicationReason::DispatchAmbiguous(get.range)).into();
            }
            ResolvedDispatchResult::TraitTerminal(terminal) => {
                return analyze_unresolved_application(ctx, &premise, &[], UnresolvedApplicationReason::TraitTerminal(terminal)).into();
            }
            ResolvedDispatchResult::Dynamic => {
                return analyze_unresolved_application(
                    ctx,
                    &premise,
                    &[],
                    UnresolvedApplicationReason::PremiseDynamic(DynamicReason::RuntimeReflection),
                )
                .into();
            }
        }
    }
    analyze_unresolved_application(ctx, &premise, &[], UnresolvedApplicationReason::DispatchMissing).into()
}

fn synthesize_set_property(ctx: &mut CheckingContext<'_>, set: &SetPropertyExpr) -> TypedExpression {
    let recv_typed = analyze_expression(ctx, &set.object, &ExpectedType::None);
    ctx.stage_caller_surface(recv_typed.knowledge.ty());
    if let Some(SemanticDenotation::ModuleDescriptor(target_module)) = recv_typed.denotation.clone() {
        let selector = Selector::setter(&set.property).ok();
        let Some(selector) = selector else {
            return TypedExpression::unknown(UnknownReason::UncheckedExpression);
        };
        if target_module == ctx.current_module {
            let route = ctx.resolve_internal_module_route(&target_module, &selector);
            let callable = match route {
                ModuleRouteResolution::AvailablePresent(route) => route.callable().cloned(),
                ModuleRouteResolution::Unavailable | ModuleRouteResolution::AvailableAbsent => None,
            };
            if let Some(callable) = callable
                && let Some(sig) = ctx.resolve_callable_signature(&callable)
            {
                let projected = crate::checker::declaration_signature::project_semantic_signature(sig);
                let target = CallableApplicationTarget::exact(callable, projected);
                let premise = CallPremise::from_typed(ctx, &recv_typed);
                let arguments = vec![super::call::ApplicationArgument::Positional {
                    expression: &set.value,
                    range: set.value.range(),
                }];
                let operation = apply_resolved_callable(ctx, &target, &premise, &arguments, &ExpectedType::None, set.range);
                return super::call::assignment_result_from_call(ctx, operation, set.range);
            }
            if let Some(binding_info) = ctx.lookup_binding_info(&set.property) {
                let binding_id = binding_info.id;
                let is_mutable = ctx.flow.get_binding(binding_id).is_some_and(|state| state.mutable);
                if is_mutable {
                    let expected_type = ctx.local_binding_type(binding_id).cloned().and_then(|local| local.materialize(ctx.store).ok());
                    let expected = expected_type.map_or(ExpectedType::None, |ty| ExpectedType::proper_from(ty, ExpectationOrigin::AssignmentContract));
                    let val_typed = analyze_expression(ctx, &set.value, &expected);
                    if let Some(expected_ty) = expected_type {
                        let outcome = ctx.check_knowledge_against_type(&val_typed.knowledge, expected_ty);
                        if outcome.is_refuted() {
                            ctx.emit_diagnostic(SemanticDiagnostic::error_in(
                                ctx.current_module.clone(),
                                DiagnosticCode::AssignmentMismatch,
                                format!("assigned value is not assignable to binding `{}`", set.property),
                                set.range,
                            ));
                        }
                    }
                    let mut result = TypedExpression::established(ctx.store.unit(), EvidenceOrigin::Syntax, set.range);
                    crate::checker::composition::propagate_required_dependencies(&mut result, &[recv_typed, val_typed]);
                    return result;
                }
            }
            ctx.emit_diagnostic(SemanticDiagnostic::error_in(
                ctx.current_module.clone(),
                DiagnosticCode::AssignmentToImmutable,
                format!("cannot assign to immutable or nonexistent module property `{}`", set.property),
                set.range,
            ));
            let val_typed = analyze_expression(ctx, &set.value, &ExpectedType::None);
            let mut typed = TypedExpression::unknown(UnknownReason::SuppressedByInvalidCause);
            typed.causal_invalidity = recv_typed.causal_invalidity.join(val_typed.causal_invalidity);
            return typed;
        } else {
            let route = ctx.resolve_module_route(&target_module, &selector);
            match route {
                ModuleRouteResolution::Unavailable => {}
                ModuleRouteResolution::AvailableAbsent => {
                    ctx.emit_diagnostic(SemanticDiagnostic::error_in(
                        ctx.current_module.clone(),
                        DiagnosticCode::AssignmentToImmutable,
                        format!("module `{}` has no public setter for `{}`", target_module, set.property),
                        set.range,
                    ));
                }
                ModuleRouteResolution::AvailablePresent(route) => match route.target {
                    telos_modules::interface::LinkedModuleRouteTarget::Function {
                        module: provider,
                        selector: canonical_selector,
                    } => {
                        let callable = crate::identity::CallableId::new(
                            crate::identity::module_behavior_declaration(provider),
                            canonical_selector,
                            DispatchSide::Instance,
                        );
                        if let Some(sig) = ctx.resolve_callable_signature(&callable) {
                            let projected = crate::checker::declaration_signature::project_semantic_signature(sig);
                            let target = CallableApplicationTarget::exact(callable, projected);
                            let premise = CallPremise::from_typed(ctx, &recv_typed);
                            let arguments = vec![super::call::ApplicationArgument::Positional {
                                expression: &set.value,
                                range: set.value.range(),
                            }];
                            let operation = apply_resolved_callable(ctx, &target, &premise, &arguments, &ExpectedType::None, set.range);
                            return super::call::assignment_result_from_call(ctx, operation, set.range);
                        }
                    }
                    telos_modules::interface::LinkedModuleRouteTarget::Binding { symbol, access, semantics } => {
                        if access != telos_modules::interface::ModuleBindingAccess::Set {
                            ctx.emit_diagnostic(SemanticDiagnostic::error_in(
                                ctx.current_module.clone(),
                                DiagnosticCode::MemberInaccessible,
                                format!("setter for `{}` in module `{}` is not public", set.property, target_module),
                                set.range,
                            ));
                        }
                        if !matches!(semantics, telos_modules::interface::ModuleBindingSemantics::Runtime { mutable: true }) {
                            ctx.emit_diagnostic(SemanticDiagnostic::error_in(
                                ctx.current_module.clone(),
                                DiagnosticCode::AssignmentToImmutable,
                                format!("cannot assign to immutable export `{}` of module `{}`", set.property, target_module),
                                set.range,
                            ));
                        }
                        let binding_fact = ctx.module_binding_fact(&symbol.module, &symbol);
                        let expected_type = binding_fact.and_then(|f| f.state.current.ty());
                        let expected = expected_type.map_or(ExpectedType::None, |ty| ExpectedType::proper_from(ty, ExpectationOrigin::AssignmentContract));
                        let val_typed = analyze_expression(ctx, &set.value, &expected);
                        if let Some(expected_ty) = expected_type {
                            let outcome = ctx.check_knowledge_against_type(&val_typed.knowledge, expected_ty);
                            if outcome.is_refuted() {
                                ctx.emit_diagnostic(SemanticDiagnostic::error_in(
                                    ctx.current_module.clone(),
                                    DiagnosticCode::AssignmentMismatch,
                                    format!("assigned value is not assignable to export `{}`", set.property),
                                    set.range,
                                ));
                            }
                        }
                        let mut result = TypedExpression::established(ctx.store.unit(), EvidenceOrigin::Syntax, set.range);
                        crate::checker::composition::propagate_required_dependencies(&mut result, &[recv_typed, val_typed]);
                        return result;
                    }
                    _ => {}
                },
            }
            let val_typed = analyze_expression(ctx, &set.value, &ExpectedType::None);
            let mut typed = TypedExpression::unknown(UnknownReason::SuppressedByInvalidCause);
            typed.causal_invalidity = recv_typed.causal_invalidity.join(val_typed.causal_invalidity);
            return typed;
        }
    }
    let premise = CallPremise::from_typed(ctx, &recv_typed);
    let Some(recv_ty) = recv_typed.knowledge.ty() else {
        let operation = analyze_unresolved_application(
            ctx,
            &premise,
            &[super::call::ApplicationArgument::Positional {
                expression: &set.value,
                range: set.value.range(),
            }],
            match &recv_typed.knowledge {
                TypeKnowledge::Unknown(_) => {
                    if matches!(recv_typed.status, AnalysisStatus::Invalid(_) | AnalysisStatus::Suppressed(_)) {
                        UnresolvedApplicationReason::PremiseInvalidUnavailable
                    } else {
                        UnresolvedApplicationReason::PremiseUnknown
                    }
                }
                TypeKnowledge::Dynamic(reason) => UnresolvedApplicationReason::PremiseDynamic(reason.clone()),
                TypeKnowledge::Known(_) => unreachable!("known property receiver has a type"),
            },
        );
        return super::call::assignment_result_from_call(ctx, operation, set.range);
    };
    if set.property == "value" && is_nominal_bound_family(ctx.store, recv_ty) {
        let arguments = [super::call::ApplicationArgument::Positional {
            expression: &set.value,
            range: set.value.range(),
        }];
        let operation = synthesize_nominal_family_activation(
            ctx,
            recv_ty,
            recv_typed.denotation.as_ref(),
            &premise,
            FamilyOperationShape::setter(),
            &arguments,
            &ExpectedType::None,
            set.range,
        );
        return assignment_result_from_typed_operation(ctx, operation, set.range);
    }
    let receiver_form = receiver_type_form(&recv_typed);

    // 0. Check data component on nominal data instance (immutable)
    if let Some(decl_id) = ctx.store.nominal_origin_declaration(recv_ty).cloned() {
        if let Some(data_info) = ctx.data_info(&decl_id).cloned() {
            if let Some(_component) = data_info.find_component(&set.property) {
                let cause = ctx.emit_diagnostic(SemanticDiagnostic::error_in(
                    ctx.current_module.clone(),
                    DiagnosticCode::DataComponentImmutable,
                    format!("cannot assign to immutable data component `{}` on `{}`", set.property, data_info.owner.name),
                    set.range,
                ));
                let value_typed = analyze_expression(ctx, &set.value, &ExpectedType::None);
                let mut typed = TypedExpression::new(TypeKnowledge::Dynamic(DynamicReason::RuntimeReflection));
                if let Some(cause) = cause {
                    typed.invalidate(cause);
                }
                typed.causal_invalidity = recv_typed.causal_invalidity.join(value_typed.causal_invalidity);
                return typed;
            }
        }
    }

    // 1. Check field
    let field_opt = if let Some(form) = receiver_form {
        ctx.store
            .nominal_origin_declaration(form)
            .cloned()
            .and_then(|declaration| ctx.get_field(&declaration, crate::identity::DispatchSide::Class, &set.property))
    } else {
        match ctx.store.get(recv_ty).clone() {
            TypeData::ClassObject { declaration } => ctx.get_field(&declaration, crate::identity::DispatchSide::Class, &set.property),
            TypeData::Nominal { declaration } => ctx.get_field(&declaration, crate::identity::DispatchSide::Instance, &set.property),
            _ => None,
        }
    };
    if let Some(field_k) = field_opt {
        let field_k = receiver_form
            .and_then(|form| ctx.store.nominal_origin_declaration(form).cloned().map(|owner| (form, owner)))
            .map(|(_, owner)| specialize_class_side_member_knowledge(ctx, receiver_form, &owner, field_k.clone()))
            .unwrap_or(field_k);
        let expected_value = field_k
            .ty()
            .map(|ty| ExpectedType::proper_from(ty, ExpectationOrigin::AssignmentContract))
            .unwrap_or_default();
        let value_typed = analyze_expression(ctx, &set.value, &expected_value);
        let application = ctx.apply_assignability(
            &value_typed.knowledge,
            &field_k,
            DiagnosticCode::FieldMismatch,
            format!("assigned value does not match field `{}` type", set.property),
            set.range,
        );
        let mut result = TypedExpression::established(ctx.store.unit(), EvidenceOrigin::Syntax, set.range);
        crate::checker::composition::propagate_required_dependencies(&mut result, &[recv_typed, value_typed]);
        apply_relation_application_to_typed(&mut result, &application);
        return result;
    }

    // 2. Check setter selector
    if let Ok(sel) = Selector::setter(&set.property) {
        match ctx.resolve_dispatch_target_with_specialization(
            recv_ty,
            receiver_form,
            receiver_trait_dispatch_side(&recv_typed),
            &sel,
            recv_typed.dispatch_lookup.clone(),
        ) {
            ResolvedDispatchResult::Found(resolved) => {
                let arguments = vec![super::call::ApplicationArgument::Positional {
                    expression: &set.value,
                    range: set.value.range(),
                }];
                let target = specialize_class_side_target(ctx, CallableApplicationTarget::from_dispatch(resolved), receiver_form);
                let operation = apply_resolved_callable(ctx, &target, &premise, &arguments, &ExpectedType::None, set.range);
                return super::call::assignment_result_from_call(ctx, operation, set.range);
            }
            ResolvedDispatchResult::Missing { .. } => {}
            ResolvedDispatchResult::Ambiguous(_) => {
                let operation = analyze_unresolved_application(
                    ctx,
                    &premise,
                    &[super::call::ApplicationArgument::Positional {
                        expression: &set.value,
                        range: set.value.range(),
                    }],
                    UnresolvedApplicationReason::DispatchAmbiguous(set.range),
                );
                return super::call::assignment_result_from_call(ctx, operation, set.range);
            }
            ResolvedDispatchResult::TraitTerminal(terminal) => {
                let operation = analyze_unresolved_application(
                    ctx,
                    &premise,
                    &[super::call::ApplicationArgument::Positional {
                        expression: &set.value,
                        range: set.value.range(),
                    }],
                    UnresolvedApplicationReason::TraitTerminal(terminal),
                );
                return super::call::assignment_result_from_call(ctx, operation, set.range);
            }
            ResolvedDispatchResult::Dynamic => {
                let operation = analyze_unresolved_application(
                    ctx,
                    &premise,
                    &[super::call::ApplicationArgument::Positional {
                        expression: &set.value,
                        range: set.value.range(),
                    }],
                    UnresolvedApplicationReason::PremiseDynamic(DynamicReason::RuntimeReflection),
                );
                return super::call::assignment_result_from_call(ctx, operation, set.range);
            }
        }
    }
    let operation = analyze_unresolved_application(
        ctx,
        &premise,
        &[super::call::ApplicationArgument::Positional {
            expression: &set.value,
            range: set.value.range(),
        }],
        UnresolvedApplicationReason::DispatchMissing,
    );
    super::call::assignment_result_from_call(ctx, operation, set.range)
}

fn synthesize_index_expr(ctx: &mut CheckingContext<'_>, idx: &IndexExpr, expected: &ExpectedType) -> TypedExpression {
    let recv_typed = analyze_expression(ctx, &idx.object, &ExpectedType::None);
    ctx.stage_caller_surface(recv_typed.knowledge.ty());
    if ctx.phase == super::context::EvaluationPhase::Static
        && let Some(SemanticDenotation::TypeForm(subject) | SemanticDenotation::StaticTerm(subject)) = recv_typed.denotation.as_ref()
        && let Some(indexed) = synthesize_static_tuple_type_index(ctx, *subject, &idx.args, idx.range)
    {
        return indexed;
    }
    let premise = CallPremise::from_typed(ctx, &recv_typed);
    let arguments = application_arguments(&idx.args);
    if let Some(SemanticDenotation::ModuleDescriptor(target_module)) = recv_typed.denotation.clone() {
        if let StaticCallShape::Exact(slots) = super::call::static_call_shape(&arguments)
            && let Ok(selector) = Selector::subscript_get(slots)
        {
            if target_module == ctx.current_module {
                let route = ctx.resolve_internal_module_route(&target_module, &selector);
                let callable = match route {
                    ModuleRouteResolution::AvailablePresent(route) => route.callable().cloned(),
                    ModuleRouteResolution::Unavailable | ModuleRouteResolution::AvailableAbsent => None,
                };
                if let Some(callable) = callable
                    && let Some(sig) = ctx.resolve_callable_signature(&callable)
                {
                    let projected = crate::checker::declaration_signature::project_semantic_signature(sig);
                    let target = CallableApplicationTarget::exact(callable, projected);
                    return apply_resolved_callable(ctx, &target, &premise, &arguments, expected, idx.range).into();
                }
            } else {
                match ctx.resolve_module_route(&target_module, &selector) {
                    ModuleRouteResolution::Unavailable | ModuleRouteResolution::AvailableAbsent => {}
                    ModuleRouteResolution::AvailablePresent(route) => {
                        if let telos_modules::interface::LinkedModuleRouteTarget::Function {
                            module: provider,
                            selector: canonical_selector,
                        } = route.target
                        {
                            let callable = crate::identity::CallableId::new(
                                crate::identity::module_behavior_declaration(provider),
                                canonical_selector,
                                DispatchSide::Instance,
                            );
                            if let Some(sig) = ctx.resolve_callable_signature(&callable) {
                                let projected = crate::checker::declaration_signature::project_semantic_signature(sig);
                                let target = CallableApplicationTarget::exact(callable, projected);
                                return apply_resolved_callable(ctx, &target, &premise, &arguments, expected, idx.range).into();
                            }
                        }
                    }
                }
            }
        }
        return analyze_unresolved_application(ctx, &premise, &arguments, UnresolvedApplicationReason::DispatchMissing).into();
    }
    let Some(recv_ty) = recv_typed.knowledge.ty() else {
        let reason = match &recv_typed.knowledge {
            TypeKnowledge::Unknown(_) => {
                if matches!(recv_typed.status, AnalysisStatus::Invalid(_) | AnalysisStatus::Suppressed(_)) {
                    UnresolvedApplicationReason::PremiseInvalidUnavailable
                } else {
                    UnresolvedApplicationReason::PremiseUnknown
                }
            }
            TypeKnowledge::Dynamic(reason) => UnresolvedApplicationReason::PremiseDynamic(reason.clone()),
            TypeKnowledge::Known(_) => unreachable!("known subscript receiver has a type"),
        };
        return analyze_unresolved_application(ctx, &premise, &arguments, reason).into();
    };
    if is_nominal_bound_family(ctx.store, recv_ty)
        || (matches!(ctx.store.get(recv_ty), TypeData::Family(_)) && is_family_denotation(recv_typed.denotation.as_ref()))
    {
        return synthesize_family_subscript(
            ctx,
            recv_ty,
            FamilySubscriptRequest {
                denotation: recv_typed.denotation.as_ref(),
                premise: &premise,
                index_arguments: &arguments,
                all_arguments: &arguments,
                expected,
                setter: false,
                range: idx.range,
            },
        );
    }
    let slots = match super::call::static_call_shape(&arguments) {
        StaticCallShape::Exact(slots) => slots,
        StaticCallShape::Dynamic(reason) => {
            return analyze_unresolved_application(ctx, &premise, &arguments, UnresolvedApplicationReason::DynamicShape(reason)).into();
        }
    };
    let Ok(selector) = Selector::subscript_get(slots) else {
        return analyze_unresolved_application(ctx, &premise, &arguments, UnresolvedApplicationReason::DispatchMissing).into();
    };
    if let TypeData::Union(members) = ctx.store.get(recv_ty).clone() {
        let arms = members
            .iter()
            .map(|&receiver| {
                if let Some(target) = super::call::structural_list_index_get_target(ctx, receiver) {
                    return UnionCallArm::Found {
                        receiver,
                        target: Box::new(target),
                    };
                }
                match ctx.resolve_dispatch_target(receiver, &selector, recv_typed.dispatch_lookup.clone()) {
                    ResolvedDispatchResult::Found(resolved) => UnionCallArm::Found {
                        receiver,
                        target: Box::new(CallableApplicationTarget::from_dispatch(resolved)),
                    },
                    ResolvedDispatchResult::Missing { visited_owners } => {
                        if let Some(target) = super::call::structural_map_index_get_target(ctx, receiver) {
                            return UnionCallArm::Found {
                                receiver,
                                target: Box::new(target),
                            };
                        }
                        UnionCallArm::Missing { receiver, visited_owners }
                    }
                    ResolvedDispatchResult::Ambiguous(_) => UnionCallArm::Ambiguous { receiver },
                    ResolvedDispatchResult::TraitTerminal(terminal) => UnionCallArm::TraitTerminal { receiver, terminal },
                    ResolvedDispatchResult::Dynamic => UnionCallArm::Dynamic {
                        receiver,
                        reason: DynamicReason::RuntimeReflection,
                    },
                }
            })
            .collect::<Vec<_>>();
        return apply_union_resolved_call(ctx, &premise, &arms, &arguments, expected, idx.range, &selector).into();
    }
    if let Some(target) = super::call::structural_list_index_get_target(ctx, recv_ty) {
        return apply_resolved_callable(ctx, &target, &premise, &arguments, expected, idx.range).into();
    }
    match ctx.resolve_dispatch_target(recv_ty, &selector, recv_typed.dispatch_lookup.clone()) {
        ResolvedDispatchResult::Found(resolved) => {
            let target = CallableApplicationTarget::from_dispatch(resolved);
            return apply_resolved_callable(ctx, &target, &premise, &arguments, expected, idx.range).into();
        }
        ResolvedDispatchResult::Missing { .. } => {
            if let Some(target) = super::call::structural_map_index_get_target(ctx, recv_ty) {
                return apply_resolved_callable(ctx, &target, &premise, &arguments, expected, idx.range).into();
            }
        }
        ResolvedDispatchResult::Ambiguous(_) => {
            return analyze_unresolved_application(ctx, &premise, &arguments, UnresolvedApplicationReason::DispatchAmbiguous(idx.range)).into();
        }
        ResolvedDispatchResult::TraitTerminal(terminal) => {
            return analyze_unresolved_application(ctx, &premise, &arguments, UnresolvedApplicationReason::TraitTerminal(terminal)).into();
        }
        ResolvedDispatchResult::Dynamic => {
            return analyze_unresolved_application(
                ctx,
                &premise,
                &arguments,
                UnresolvedApplicationReason::PremiseDynamic(DynamicReason::RuntimeReflection),
            )
            .into();
        }
    }
    analyze_unresolved_application(ctx, &premise, &arguments, UnresolvedApplicationReason::DispatchMissing).into()
}

/// Resolves static indexing of a canonical tuple type form through its checked
/// `Tuple::At` member. The same projection normalizer serves source annotations,
/// proof predicates, and static return expressions.
fn synthesize_static_tuple_type_index(
    ctx: &mut CheckingContext<'_>,
    subject: TypeId,
    arguments: &[telos_ast::ast::PackItem],
    range: telos_common::range::SourceRange,
) -> Option<TypedExpression> {
    if !matches!(ctx.store.get(subject), TypeData::Tuple(_) | TypeData::TupleFromPacks { .. } | TypeData::Unit) {
        return None;
    }
    let closed_tuple = match ctx.store.get(subject) {
        TypeData::Tuple(tuple) => tuple.is_closed(),
        TypeData::Unit => true,
        TypeData::TupleFromPacks { .. } => false,
        _ => false,
    };
    let [telos_ast::ast::PackItem::Positional { expr, .. }] = arguments else {
        return Some(static_type_index_error(
            ctx,
            range,
            "tuple type indexing requires exactly one positional static integer",
        ));
    };
    let Some(index) = exact_static_type_index_form(ctx, expr) else {
        return Some(static_type_index_error(ctx, range, "tuple type index must be a static integer"));
    };

    let selector = crate::types::type_member::TypeMemberSelector::subscript();
    let owner = ctx
        .declarations
        .intrinsic_type_owner_declaration(crate::types::type_member::IntrinsicTypeOwner::Tuple)?;
    let Some(product) = ctx.resolver.resolve_associated_type_member(&owner, &selector) else {
        return Some(static_type_index_error(ctx, range, "Tuple::At has no checked compiler member declaration"));
    };
    if product.signature.intrinsic != Some(crate::types::type_member::IntrinsicTypeOperation::TupleAt) {
        return Some(static_type_index_error(
            ctx,
            range,
            "Tuple subscript does not resolve to the canonical Tuple::At operation",
        ));
    }
    if let Err(error) =
        crate::types::type_member::validate_type_member_arguments(ctx.store, &product.signature, &[crate::types::type_member::TypeMemberArgument::Type(index)])
    {
        return Some(static_type_index_error(ctx, range, &format!("invalid Tuple::At argument: {error:?}")));
    }
    let result_kind = match product.signature.result_domain {
        crate::types::type_member::TypeMemberDomain::Kind(kind) => kind,
        crate::types::type_member::TypeMemberDomain::ValueType(_) => {
            return Some(static_type_index_error(ctx, range, "Tuple::At must return a type form"));
        }
    };
    let projection = crate::types::type_member::TypeLevelProjection {
        subject: crate::types::type_member::ProjectionSubject::Type(subject),
        selector,
        arguments: Box::new([crate::types::type_member::TypeMemberArgument::Type(index)]),
        source_declaration: Some(product.id.clone()),
        viewer: None,
    };
    let projection = ctx.store.type_member_projection(projection, result_kind);

    let control = ctx.control.clone();
    let store = &mut *ctx.store;
    let declarations = ctx.declarations;
    let normalization = control.relation(|budget, cancel| {
        let conformance_index = crate::impls::ConformanceIndex::new();
        let witness_plans = crate::impls::ConformanceWitnessPlans::default();
        let trait_surfaces = crate::traits::TraitSurfaceTable::new();
        let hierarchy = crate::types::relation::MapTypeHierarchy::new();
        let mode = crate::types::projection::ProjectionNormalizationMode::Exact {
            conformance_index: &conformance_index,
            witness_plans: &witness_plans,
            trait_surfaces: &trait_surfaces,
            derived_rules: None,
            declarations,
            hierarchy: &hierarchy,
        };
        let mut context = crate::types::projection::ProjectionNormalizationContext::new(mode, budget, cancel).with_inhabitance_resolver(&ctx.resolver);
        crate::types::projection::normalize_type(store, projection, &mut context)
    });
    match normalization {
        crate::types::projection::ProjectionNormalizationResult::Normalized(form) | crate::types::projection::ProjectionNormalizationResult::Symbolic(form) => {
            let Some(descriptor) = type_form_descriptor_type(ctx, form) else {
                return Some(static_type_index_error(ctx, range, "Tuple::At result has no Type descriptor"));
            };
            Some(TypedExpression::established(descriptor, EvidenceOrigin::DeclarationSemantics, range).with_denotation(SemanticDenotation::TypeForm(form)))
        }
        crate::types::projection::ProjectionNormalizationResult::InternalFailure(message) => Some(static_type_index_error(ctx, range, message.as_ref())),
        crate::types::projection::ProjectionNormalizationResult::Cancelled => {
            let mut typed = TypedExpression::unknown(UnknownReason::UncheckedExpression);
            typed.status = AnalysisStatus::Cancelled;
            Some(typed)
        }
        crate::types::projection::ProjectionNormalizationResult::BudgetExceeded(report) => {
            let mut typed = TypedExpression::unknown(UnknownReason::UncheckedExpression);
            typed.status = AnalysisStatus::BudgetExceeded(report);
            Some(typed)
        }
        _ if closed_tuple => Some(static_type_index_error(
            ctx,
            range,
            "static tuple type index is outside the tuple's valid indices",
        )),
        _ => Some(TypedExpression::unknown(UnknownReason::NoTypeEvidence)),
    }
}

fn exact_static_type_index_form(ctx: &mut CheckingContext<'_>, expression: &Expr) -> Option<TypeId> {
    let exact = match expression {
        Expr::Int { digits, radix, .. } => {
            let digits = digits.chars().filter(|character| *character != '_').collect::<String>();
            let value = num_bigint::BigInt::parse_bytes(digits.as_bytes(), *radix)?;
            Some(ctx.store.exact_int(crate::scalar::StaticInt::new(value)))
        }
        Expr::Unary(unary) if matches!(unary.op, telos_ast::ast::UnaryOp::Minus | telos_ast::ast::UnaryOp::Plus) => {
            let value = exact_static_type_index_form(ctx, &unary.expr)?;
            let integer = ctx.store.exact_int_value(value)?.to_bigint();
            let integer = if matches!(unary.op, telos_ast::ast::UnaryOp::Minus) {
                -integer
            } else {
                integer
            };
            Some(ctx.store.exact_int(crate::scalar::StaticInt::new(integer)))
        }
        _ => {
            let typed = analyze_expression(ctx, expression, &ExpectedType::None);
            match typed.denotation {
                Some(SemanticDenotation::TypeForm(form) | SemanticDenotation::StaticTerm(form)) => Some(form),
                _ => None,
            }
        }
    }?;
    let const_int = ctx.store.const_int_domain();
    let const_int_kind = ctx.store.static_domain_kind(const_int);
    (ctx.store.exact_int_value(exact).is_some() || ctx.store.kind_of(exact) == const_int_kind).then_some(exact)
}

fn static_type_index_error(ctx: &mut CheckingContext<'_>, range: telos_common::range::SourceRange, message: &str) -> TypedExpression {
    let cause = ctx
        .emit_diagnostic(SemanticDiagnostic::error_in(
            ctx.current_module.clone(),
            DiagnosticCode::AnnotationUnresolved,
            message,
            range,
        ))
        .expect("static type index errors have diagnostic causes");
    let mut typed = TypedExpression::unknown(UnknownReason::SuppressedByInvalidCause);
    typed.invalidate(cause);
    typed
}

fn static_array_mutation_error(
    ctx: &mut CheckingContext<'_>,
    binding: crate::identity::BindingId,
    receiver_type: TypeId,
    range: SourceRange,
) -> Option<TypedExpression> {
    if !ctx.is_static_binding(binding)
        || !ctx
            .store
            .applied_nominal_static_parts(receiver_type)
            .is_some_and(|(declaration, arguments)| declaration == ctx.core_ids.array && arguments.len() == 1)
    {
        return None;
    }
    let diagnostic = SemanticDiagnostic::error_in(
        ctx.current_module.clone(),
        DiagnosticCode::StaticObjectMutation,
        "cannot mutate Array contents through a static const binding",
        range,
    );
    let cause = ctx.emit_diagnostic(diagnostic).expect("error diagnostic has cause");
    let mut invalid = TypedExpression::unknown(UnknownReason::SuppressedByInvalidCause);
    invalid.invalidate(cause);
    Some(invalid)
}

fn is_array_replacement_callable(ctx: &CheckingContext<'_>, resolved: &crate::dispatch::ResolvedDispatch) -> bool {
    use telos_common::selector::{SelectorBase, SelectorKind, SelectorSlot};

    resolved.callable.try_declaration_owner() == Some(&ctx.core_ids.array)
        && resolved.signature.selector.kind == SelectorKind::Method
        && matches!(&resolved.signature.selector.base, SelectorBase::Named(name) if name == "at")
        && matches!(
            resolved.signature.selector.slots.as_ref(),
            [SelectorSlot::Positional, SelectorSlot::Label(label)] if label == "put"
        )
}

fn synthesize_set_index_expr(ctx: &mut CheckingContext<'_>, set_idx: &SetIndexExpr) -> TypedExpression {
    let recv_typed = analyze_expression(ctx, &set_idx.object, &ExpectedType::None);
    ctx.stage_caller_surface(recv_typed.knowledge.ty());
    let premise = CallPremise::from_typed(ctx, &recv_typed);
    let index_arguments = application_arguments(&set_idx.args);
    let mut all_arguments = index_arguments.clone();
    all_arguments.push(super::call::ApplicationArgument::Positional {
        expression: &set_idx.value,
        range: set_idx.value.range(),
    });
    if let Some(SemanticDenotation::ModuleDescriptor(target_module)) = recv_typed.denotation.clone() {
        if let StaticCallShape::Exact(slots) = super::call::static_call_shape(&index_arguments)
            && let Ok(selector) = Selector::subscript_set(slots)
        {
            if target_module == ctx.current_module {
                let route = ctx.resolve_internal_module_route(&target_module, &selector);
                let callable = match route {
                    ModuleRouteResolution::AvailablePresent(route) => route.callable().cloned(),
                    ModuleRouteResolution::Unavailable | ModuleRouteResolution::AvailableAbsent => None,
                };
                if let Some(callable) = callable
                    && let Some(sig) = ctx.resolve_callable_signature(&callable)
                {
                    let projected = crate::checker::declaration_signature::project_semantic_signature(sig);
                    let target = CallableApplicationTarget::exact(callable, projected);
                    let operation = apply_resolved_callable(ctx, &target, &premise, &all_arguments, &ExpectedType::None, set_idx.range);
                    return super::call::assignment_result_from_call(ctx, operation, set_idx.range);
                }
            } else {
                match ctx.resolve_module_route(&target_module, &selector) {
                    ModuleRouteResolution::Unavailable | ModuleRouteResolution::AvailableAbsent => {}
                    ModuleRouteResolution::AvailablePresent(route) => {
                        if let telos_modules::interface::LinkedModuleRouteTarget::Function {
                            module: provider,
                            selector: canonical_selector,
                        } = route.target
                        {
                            let callable = crate::identity::CallableId::new(
                                crate::identity::module_behavior_declaration(provider),
                                canonical_selector,
                                DispatchSide::Instance,
                            );
                            if let Some(sig) = ctx.resolve_callable_signature(&callable) {
                                let projected = crate::checker::declaration_signature::project_semantic_signature(sig);
                                let target = CallableApplicationTarget::exact(callable, projected);
                                let operation = apply_resolved_callable(ctx, &target, &premise, &all_arguments, &ExpectedType::None, set_idx.range);
                                return super::call::assignment_result_from_call(ctx, operation, set_idx.range);
                            }
                        }
                    }
                }
            }
        }
        let operation = analyze_unresolved_application(ctx, &premise, &all_arguments, UnresolvedApplicationReason::DispatchMissing);
        return super::call::assignment_result_from_call(ctx, operation, set_idx.range);
    }
    let Some(recv_ty) = recv_typed.knowledge.ty() else {
        let reason = match &recv_typed.knowledge {
            TypeKnowledge::Unknown(_) => {
                if matches!(recv_typed.status, AnalysisStatus::Invalid(_) | AnalysisStatus::Suppressed(_)) {
                    UnresolvedApplicationReason::PremiseInvalidUnavailable
                } else {
                    UnresolvedApplicationReason::PremiseUnknown
                }
            }
            TypeKnowledge::Dynamic(reason) => UnresolvedApplicationReason::PremiseDynamic(reason.clone()),
            TypeKnowledge::Known(_) => unreachable!("known subscript receiver has a type"),
        };
        let operation = analyze_unresolved_application(ctx, &premise, &all_arguments, reason);
        return super::call::assignment_result_from_call(ctx, operation, set_idx.range);
    };
    if let Some(binding) = recv_typed.binding_read
        && let Some(invalid) = static_array_mutation_error(ctx, binding, recv_ty, set_idx.range)
    {
        return invalid;
    }
    if is_nominal_bound_family(ctx.store, recv_ty)
        || (matches!(ctx.store.get(recv_ty), TypeData::Family(_)) && is_family_denotation(recv_typed.denotation.as_ref()))
    {
        let operation = synthesize_family_subscript(
            ctx,
            recv_ty,
            FamilySubscriptRequest {
                denotation: recv_typed.denotation.as_ref(),
                premise: &premise,
                index_arguments: &index_arguments,
                all_arguments: &all_arguments,
                expected: &ExpectedType::None,
                setter: true,
                range: set_idx.range,
            },
        );
        return assignment_result_from_typed_operation(ctx, operation, set_idx.range);
    }
    let slots = match super::call::static_call_shape(&index_arguments) {
        StaticCallShape::Exact(slots) => slots,
        StaticCallShape::Dynamic(reason) => {
            let operation = analyze_unresolved_application(ctx, &premise, &all_arguments, UnresolvedApplicationReason::DynamicShape(reason));
            return super::call::assignment_result_from_call(ctx, operation, set_idx.range);
        }
    };
    let Ok(selector) = Selector::subscript_set(slots) else {
        let operation = analyze_unresolved_application(ctx, &premise, &all_arguments, UnresolvedApplicationReason::DispatchMissing);
        return super::call::assignment_result_from_call(ctx, operation, set_idx.range);
    };
    if let Some(target) = super::call::structural_list_index_set_target(ctx, recv_ty) {
        let operation = apply_resolved_callable(ctx, &target, &premise, &all_arguments, &ExpectedType::None, set_idx.range);
        return super::call::assignment_result_from_call(ctx, operation, set_idx.range);
    }
    match ctx.resolve_dispatch_target(recv_ty, &selector, recv_typed.dispatch_lookup.clone()) {
        ResolvedDispatchResult::Found(resolved) => {
            let target = CallableApplicationTarget::from_dispatch(resolved);
            let operation = apply_resolved_callable(ctx, &target, &premise, &all_arguments, &ExpectedType::None, set_idx.range);
            return super::call::assignment_result_from_call(ctx, operation, set_idx.range);
        }
        ResolvedDispatchResult::Missing { .. } => {}
        ResolvedDispatchResult::Ambiguous(_) => {
            let operation = analyze_unresolved_application(ctx, &premise, &all_arguments, UnresolvedApplicationReason::DispatchAmbiguous(set_idx.range));
            return super::call::assignment_result_from_call(ctx, operation, set_idx.range);
        }
        ResolvedDispatchResult::TraitTerminal(terminal) => {
            let operation = analyze_unresolved_application(ctx, &premise, &all_arguments, UnresolvedApplicationReason::TraitTerminal(terminal));
            return super::call::assignment_result_from_call(ctx, operation, set_idx.range);
        }
        ResolvedDispatchResult::Dynamic => {
            let operation = analyze_unresolved_application(
                ctx,
                &premise,
                &all_arguments,
                UnresolvedApplicationReason::PremiseDynamic(DynamicReason::RuntimeReflection),
            );
            return super::call::assignment_result_from_call(ctx, operation, set_idx.range);
        }
    }
    let operation = analyze_unresolved_application(ctx, &premise, &all_arguments, UnresolvedApplicationReason::DispatchMissing);
    super::call::assignment_result_from_call(ctx, operation, set_idx.range)
}

fn is_family_denotation(denotation: Option<&SemanticDenotation>) -> bool {
    match denotation {
        Some(SemanticDenotation::BehavioralFamily(_)) => true,
        Some(SemanticDenotation::AssociatedValue(assoc)) => matches!(&**assoc, AssociatedValueDenotation::Family { .. }),
        _ => false,
    }
}

fn assignment_result_from_typed_operation(ctx: &mut CheckingContext<'_>, operation: TypedExpression, range: SourceRange) -> TypedExpression {
    let mut typed = TypedExpression::established(ctx.store.unit(), EvidenceOrigin::Syntax, range);
    typed.status = operation.status;
    typed.causal_invalidity = operation.causal_invalidity;
    typed.callable = operation.callable;
    typed.explanation_parents = operation.explanation_parents;
    typed.debug_assert_coherent();
    typed
}

struct FamilySubscriptRequest<'a> {
    denotation: Option<&'a SemanticDenotation>,
    premise: &'a CallPremise,
    index_arguments: &'a [super::call::ApplicationArgument<'a>],
    all_arguments: &'a [super::call::ApplicationArgument<'a>],
    expected: &'a ExpectedType,
    setter: bool,
    range: SourceRange,
}

fn synthesize_family_subscript(ctx: &mut CheckingContext<'_>, family_type: TypeId, request: FamilySubscriptRequest<'_>) -> TypedExpression {
    let FamilySubscriptRequest {
        denotation,
        premise,
        index_arguments,
        all_arguments,
        expected,
        setter,
        range,
    } = request;
    if is_nominal_bound_family(ctx.store, family_type) {
        return match static_call_shape(index_arguments) {
            StaticCallShape::Exact(slots) => synthesize_nominal_family_activation(
                ctx,
                family_type,
                denotation,
                premise,
                FamilyOperationShape::new(if setter { SelectorKind::SubscriptSet } else { SelectorKind::SubscriptGet }, slots),
                all_arguments,
                expected,
                range,
            ),
            StaticCallShape::Dynamic(reason) => {
                analyze_unresolved_application(ctx, premise, all_arguments, UnresolvedApplicationReason::DynamicShape(reason)).into()
            }
        };
    }
    let TypeData::Family(family_id) = ctx.store.get(family_type) else {
        return analyze_unresolved_application(ctx, premise, all_arguments, UnresolvedApplicationReason::DispatchMissing).into();
    };
    let members = ctx.store.get_family(*family_id).members.to_vec();
    let family_kind = match denotation {
        Some(SemanticDenotation::AssociatedValue(assoc)) if matches!(&**assoc, AssociatedValueDenotation::Family { .. }) => {
            Some(crate::checker::associated::FamilyApplicationKind::Associated)
        }
        Some(SemanticDenotation::BehavioralFamily(_)) => Some(crate::checker::associated::FamilyApplicationKind::Behavioral),
        _ => None,
    };
    let structural_kind = if setter { SelectorKind::SubscriptSet } else { SelectorKind::SubscriptGet };

    match static_call_shape(index_arguments) {
        StaticCallShape::Exact(slots) => {
            let operation = FamilyOperationShape::new(structural_kind, slots);
            let Some(member) = members
                .iter()
                .find(|member| member.member_kind == FamilyMemberTypeKind::Callable && member.operation == operation)
            else {
                return analyze_unresolved_application(ctx, premise, all_arguments, UnresolvedApplicationReason::DispatchMissing).into();
            };
            let callable_type = member.ty;
            let authority = premise.knowledge.status().unwrap_or(EvidenceStatus::Assumed);
            let target = captured_family_target(denotation, &operation);
            let Some(application_target) = family_callable_application_target(ctx, callable_type, denotation, authority, &operation, range) else {
                return analyze_unresolved_application(ctx, premise, all_arguments, UnresolvedApplicationReason::DispatchMissing).into();
            };
            let fallback_result_type = independent_callable_return_type(ctx, callable_type);
            let result = apply_resolved_callable(ctx, &application_target, premise, all_arguments, expected, range);
            let Some(result_type) = result.knowledge.ty().or(fallback_result_type) else {
                return result.into();
            };
            if let Some(kind) = family_kind
                && let Some(expression) = ctx.current_expression_id()
            {
                ctx.record_family_application(
                    expression,
                    FamilyApplicationResolution {
                        family_type,
                        kind,
                        selector: target
                            .as_ref()
                            .and_then(|target| target.callable_id())
                            .map(|callable| callable.selector.clone()),
                        selection: FamilyApplicationSelection::Static {
                            operation,
                            target,
                            callable_type,
                            result_type,
                        },
                    },
                );
            }
            result.into()
        }
        StaticCallShape::Dynamic(reason) => {
            let candidates = members
                .iter()
                .filter(|member| member.member_kind == FamilyMemberTypeKind::Callable && member.operation.kind == structural_kind)
                .map(|member| FamilyApplicationCandidate {
                    operation: member.operation.clone(),
                    target: captured_family_target(denotation, &member.operation),
                    callable_type: member.ty,
                })
                .collect::<Vec<_>>()
                .into_boxed_slice();
            let result = analyze_unresolved_application(ctx, premise, all_arguments, UnresolvedApplicationReason::DynamicShape(reason));
            if let Some(kind) = family_kind
                && let Some(expression) = ctx.current_expression_id()
            {
                ctx.record_family_application(
                    expression,
                    FamilyApplicationResolution {
                        family_type,
                        kind,
                        selector: None,
                        selection: FamilyApplicationSelection::Dynamic { candidates, result_type: None },
                    },
                );
            }
            result.into()
        }
    }
}

pub(crate) fn coverage_subject_for_expression(
    ctx: &mut CheckingContext<'_>,
    typed: &TypedExpression,
) -> (crate::checker::coverage::CoverageSubject, Option<crate::types::outcome::BlockReason>) {
    let knowledge_block = crate::checker::pattern::subject_knowledge_block(&typed.knowledge);
    let original_ty = typed.knowledge.ty().unwrap_or_else(|| ctx.store.unit());
    let refinement = {
        let empty_surfaces = crate::traits::TraitSurfaceTable::new();
        let evidence = ctx.effective_generic_evidence().into_owned();
        let mut used_goals = std::collections::BTreeSet::new();
        let mut consulted = std::collections::BTreeSet::new();
        let mut budget = ctx.control.budget.borrow_mut();
        let mut context = crate::types::ProjectionNormalizationContext::new(
            crate::types::ProjectionNormalizationMode::Generic {
                evidence: &evidence,
                conformance_index: ctx.conformance_semantics.map(|cs| cs.conformance_index),
                witness_plans: ctx.conformance_semantics.map(|cs| cs.witness_plans),
                trait_surfaces: ctx.conformance_semantics.map(|cs| cs.trait_surfaces).unwrap_or(&empty_surfaces),
                derived_rules: ctx.conformance_semantics.map(|cs| cs.derived_conformance_rules),
                declarations: ctx.declarations,
                hierarchy: ctx.hierarchy.inner(),
            },
            &mut budget,
            &ctx.control.cancellation,
        )
        .with_inhabitance_resolver(&ctx.resolver)
        .with_used_proof_goals(&mut used_goals)
        .with_consulted_conformances(&mut consulted);
        let res = evidence.refine_type(ctx.store, original_ty, &mut context);
        ctx.record_consulted_conformances(consulted);
        for key in used_goals {
            ctx.record_proof_dependency(crate::proof_fact::ProofFact::Conforms { key });
        }
        res
    };
    let (scrutinee_ty, refinement_block) = match refinement {
        crate::generic_evidence::GenericTypeRefinement::Known(ty) | crate::generic_evidence::GenericTypeRefinement::Refined(ty) => (ty, None),
        crate::generic_evidence::GenericTypeRefinement::Unavailable(crate::types::ProjectionNormalizationResult::Symbolic(ty))
            if !matches!(
                ctx.store.get(ty),
                crate::types::store::TypeData::AssociatedProjection(_) | crate::types::store::TypeData::TypeMemberProjection(_)
            ) =>
        {
            (ty, None)
        }
        crate::generic_evidence::GenericTypeRefinement::Unavailable(outcome) => {
            use crate::types::ProjectionNormalizationResult as Outcome;
            use crate::types::outcome::BlockReason;
            let reason = match outcome {
                Outcome::Blocked(reason) => reason,
                Outcome::Unknown(reason) => BlockReason::UnknownType(reason),
                Outcome::Recursive => BlockReason::RecursiveFixpoint,
                Outcome::BudgetExceeded(report) => BlockReason::BudgetExceeded(report),
                Outcome::Cancelled => BlockReason::SuppressedDependency,
                _ => BlockReason::UnknownType(crate::types::evidence::UnknownReason::UnderconstrainedTypeVariable),
            };
            (original_ty, Some(reason))
        }
    };
    let refinement_block = refinement_block.or(knowledge_block);
    let scrutinee_local_ty = typed.local_type.clone();
    let scrutinee_subject =
        crate::checker::coverage::CoverageSubject::from_parts(scrutinee_ty, scrutinee_local_ty.unwrap_or(crate::types::LocalType::Canonical(scrutinee_ty)));
    (scrutinee_subject, refinement_block)
}

fn synthesize_match_test_expr(ctx: &mut CheckingContext<'_>, test: &telos_ast::ast::MatchTestExpr) -> TypedExpression {
    let bool_decl = ctx.core_ids.bool_.clone();
    let bool_ty = ctx.core_type(&bool_decl).unwrap_or_else(|| ctx.store.nominal(bool_decl));
    let subject_typed = analyze_expression(ctx, &test.subject, &ExpectedType::None);
    let subject_expr_id = ctx.expression_id_for_static_range(test.subject.range());
    let (subject, refinement_block) = coverage_subject_for_expression(ctx, &subject_typed);
    let mut result = TypedExpression::established(bool_ty, EvidenceOrigin::Flow, test.range);
    result.proof_dependencies.extend(&subject_typed.proof_dependencies);
    result.causal_invalidity = subject_typed.causal_invalidity;
    crate::checker::composition::propagate_required_dependencies(&mut result, std::slice::from_ref(&subject_typed));
    let pattern_res = match crate::checker::pattern::resolve_match_test_pattern(ctx, &test.pattern, &subject) {
        Ok(pattern) => pattern,
        Err(diagnostic) => {
            if let Some(cause) = ctx.emit_diagnostic(diagnostic) {
                result.causal_invalidity = result.causal_invalidity.join(crate::checker::causal::CausalInvalidity::One(cause));
            }
            return result;
        }
    };
    let is_dynamic_subject = matches!(subject_typed.knowledge, TypeKnowledge::Dynamic(_));

    let mut engine = crate::checker::coverage::CoverageEngine::new(subject.clone(), ctx.control.clone());
    if !is_dynamic_subject && let Some(reason) = refinement_block {
        engine.retain_blocked(reason);
    }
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

    let (classification, blocked) = if let Some(reason) = engine.blocked_reason().cloned() {
        if is_dynamic_subject {
            (crate::match_semantics::MatchTestClassification::RuntimeDependent, None)
        } else {
            ctx.emit_diagnostic(crate::diagnostic::SemanticDiagnostic::error_in(
                ctx.current_module.clone(),
                crate::diagnostic::DiagnosticCode::MatchAnalysisBlocked,
                format!("pattern test coverage analysis is blocked: {reason:?}"),
                test.range,
            ));
            (crate::match_semantics::MatchTestClassification::Blocked, Some(reason))
        }
    } else if usefulness == crate::match_semantics::PatternUsefulness::Impossible {
        (crate::match_semantics::MatchTestClassification::AlwaysFalse, None)
    } else {
        engine.commit_arm(coverage_pat);
        match engine.finalize_exhaustiveness(ctx.declarations, ctx.store, &ctx.hierarchy, &mut ctx.rigids, ctx.enum_table, ctx.data_table) {
            crate::match_semantics::ExhaustivenessResult::Proven => (crate::match_semantics::MatchTestClassification::AlwaysTrue, None),
            crate::match_semantics::ExhaustivenessResult::Missing(_) => (crate::match_semantics::MatchTestClassification::RuntimeDependent, None),
            crate::match_semantics::ExhaustivenessResult::Blocked(reason) => {
                if is_dynamic_subject {
                    (crate::match_semantics::MatchTestClassification::RuntimeDependent, None)
                } else {
                    ctx.emit_diagnostic(crate::diagnostic::SemanticDiagnostic::error_in(
                        ctx.current_module.clone(),
                        crate::diagnostic::DiagnosticCode::MatchAnalysisBlocked,
                        format!("pattern test coverage analysis is blocked: {reason:?}"),
                        test.range,
                    ));
                    (crate::match_semantics::MatchTestClassification::Blocked, Some(reason))
                }
            }
        }
    };

    match (classification, test.negated) {
        (crate::match_semantics::MatchTestClassification::AlwaysTrue, false) => {
            ctx.emit_diagnostic(crate::diagnostic::SemanticDiagnostic::warning_in(
                ctx.current_module.clone(),
                crate::diagnostic::DiagnosticCode::MatchesAlwaysTrue,
                "`matches` pattern is always true for this subject",
                test.range,
            ));
        }
        (crate::match_semantics::MatchTestClassification::AlwaysTrue, true) => {
            ctx.emit_diagnostic(crate::diagnostic::SemanticDiagnostic::warning_in(
                ctx.current_module.clone(),
                crate::diagnostic::DiagnosticCode::MatchesAlwaysFalse,
                "`not matches` pattern is always false for this subject",
                test.range,
            ));
        }
        (crate::match_semantics::MatchTestClassification::AlwaysFalse, false) => {
            ctx.emit_diagnostic(crate::diagnostic::SemanticDiagnostic::warning_in(
                ctx.current_module.clone(),
                crate::diagnostic::DiagnosticCode::MatchesAlwaysFalse,
                "`matches` pattern is always false for this subject",
                test.range,
            ));
        }
        (crate::match_semantics::MatchTestClassification::AlwaysFalse, true) => {
            ctx.emit_diagnostic(crate::diagnostic::SemanticDiagnostic::warning_in(
                ctx.current_module.clone(),
                crate::diagnostic::DiagnosticCode::MatchesAlwaysTrue,
                "`not matches` pattern is always true for this subject",
                test.range,
            ));
        }
        _ => {}
    }

    let positive_refinement = pattern_exact_case_type(ctx, &pattern_res);
    let negative_refinement = if is_dynamic_subject {
        None
    } else {
        crate::checker::pattern::pattern_negative_refinement_type(ctx, &subject, &pattern_res)
    };

    let expr_id = ctx.current_expression_id().unwrap_or_else(|| ctx.alloc_expression_id());
    ctx.record_match_test_resolution(
        expr_id,
        crate::match_semantics::MatchTestResolution {
            expression: expr_id,
            source_range: test.range,
            subject_expression: subject_expr_id,
            subject: subject_typed.knowledge.clone(),
            negated: test.negated,
            pattern: pattern_res,
            classification,
            blocked,
            positive_refinement,
            negative_refinement,
        },
    );

    result
}

fn is_effect_free_guard_subject(ctx: &CheckingContext<'_>, expr: &Expr) -> bool {
    match expr {
        // A bare name may dispatch an implicit getter. Only a resolved
        // lexical read is sufficient evidence of a passive variable access.
        Expr::Var { value, .. } => ctx.lookup_binding_info(value).is_some(),
        Expr::Field { .. }
        | Expr::SelfVar { .. }
        | Expr::SelfClass { .. }
        | Expr::TypeForm(_)
        | Expr::Boolean { .. }
        | Expr::Char { .. }
        | Expr::Int { .. }
        | Expr::Float { .. }
        | Expr::String { .. }
        | Expr::Symbol { .. }
        | Expr::CurrentModule { .. }
        | Expr::CatchAllTarget { .. } => true,
        Expr::TupleLiteral(t) => t.entries.iter().all(|e| match e {
            telos_ast::ast::TupleLiteralEntry::Positional { expr, .. } => is_effect_free_guard_subject(ctx, expr),
            telos_ast::ast::TupleLiteralEntry::Labeled { value, .. } => is_effect_free_guard_subject(ctx, value),
            _ => false,
        }),
        _ => false,
    }
}

fn classify_guard(ctx: &CheckingContext<'_>, condition: &Expr) -> crate::match_semantics::GuardClassification {
    use crate::match_semantics::GuardClassification;
    match condition {
        Expr::Boolean { value: true, .. } => GuardClassification::ProvenTrue,
        Expr::Boolean { value: false, .. } => GuardClassification::ProvenFalse,
        Expr::Unary(u) if matches!(u.op, UnaryOp::Not) => match classify_guard(ctx, &u.expr) {
            GuardClassification::ProvenTrue => GuardClassification::ProvenFalse,
            GuardClassification::ProvenFalse => GuardClassification::ProvenTrue,
            GuardClassification::RuntimeDependent => GuardClassification::RuntimeDependent,
        },
        Expr::Binary(b) if matches!(b.op, BinaryOp::And) => {
            let l = classify_guard(ctx, &b.left);
            let r = classify_guard(ctx, &b.right);
            match (l, r) {
                (GuardClassification::ProvenFalse, _) => GuardClassification::ProvenFalse,
                (GuardClassification::ProvenTrue, other) => other,
                (_, GuardClassification::ProvenFalse) if is_effect_free_guard_subject(ctx, &b.left) => GuardClassification::ProvenFalse,
                _ => GuardClassification::RuntimeDependent,
            }
        }
        Expr::Binary(b) if matches!(b.op, BinaryOp::Or) => {
            let l = classify_guard(ctx, &b.left);
            let r = classify_guard(ctx, &b.right);
            match (l, r) {
                (GuardClassification::ProvenTrue, _) => GuardClassification::ProvenTrue,
                (GuardClassification::ProvenFalse, other) => other,
                (_, GuardClassification::ProvenTrue) if is_effect_free_guard_subject(ctx, &b.left) => GuardClassification::ProvenTrue,
                _ => GuardClassification::RuntimeDependent,
            }
        }
        Expr::TypeTest(t) if is_effect_free_guard_subject(ctx, &t.subject) => {
            let Some(analysis) = ctx.type_tests.values().find(|a| a.source_range == t.range) else {
                return GuardClassification::RuntimeDependent;
            };
            match analysis.classification {
                crate::checker::type_test::TypeTestClassification::ProvenTrue => {
                    if analysis.negated {
                        GuardClassification::ProvenFalse
                    } else {
                        GuardClassification::ProvenTrue
                    }
                }
                crate::checker::type_test::TypeTestClassification::ProvenFalse => {
                    if analysis.negated {
                        GuardClassification::ProvenTrue
                    } else {
                        GuardClassification::ProvenFalse
                    }
                }
                crate::checker::type_test::TypeTestClassification::Runtime(_) => GuardClassification::RuntimeDependent,
            }
        }
        Expr::MatchTest(mt) if is_effect_free_guard_subject(ctx, &mt.subject) => {
            let Some(res) = ctx.match_test_resolutions.values().find(|r| r.source_range == mt.range) else {
                return GuardClassification::RuntimeDependent;
            };
            match res.observed_constant_bool() {
                Some(true) => GuardClassification::ProvenTrue,
                Some(false) => GuardClassification::ProvenFalse,
                None => GuardClassification::RuntimeDependent,
            }
        }
        _ => GuardClassification::RuntimeDependent,
    }
}

/// Recover the invalidations on an edge that replays a checked condition.
/// The ordinary call checker has already applied them while evaluating it.
pub(super) fn invalidate_condition_writes(ctx: &mut CheckingContext<'_>, condition: &Expr) {
    let mut writes = std::collections::BTreeSet::new();
    let mut opaque = false;
    collect_guard_effects(condition, ctx, &mut writes, &mut opaque);
    if opaque {
        ctx.flow.invalidate_opaque_calls();
    }
    for binding in writes {
        ctx.flow.invalidate_binding_refinement(binding);
    }
}

fn collect_guard_effects(
    expr: &Expr,
    ctx: &CheckingContext<'_>,
    mutated_outer: &mut std::collections::BTreeSet<crate::identity::BindingId>,
    invalidates_opaque: &mut bool,
) {
    match expr {
        Expr::Assignment(assign) => {
            if let Expr::Var { value: name, .. } = assign.name.as_ref()
                && let Some(binding) = ctx.lookup_binding_info(name).map(|b| b.id)
            {
                mutated_outer.insert(binding);
            } else {
                *invalidates_opaque = true;
            }
            collect_guard_effects(&assign.value, ctx, mutated_outer, invalidates_opaque);
        }
        Expr::UnqualifiedCall(call) => {
            *invalidates_opaque = true;
            for item in &call.args {
                if let telos_ast::ast::PackItem::Positional { expr, .. } = item {
                    collect_guard_effects(expr, ctx, mutated_outer, invalidates_opaque);
                }
            }
        }
        Expr::MethodCall(call) => {
            *invalidates_opaque = true;
            collect_guard_effects(&call.object, ctx, mutated_outer, invalidates_opaque);
            for item in &call.args {
                if let telos_ast::ast::PackItem::Positional { expr, .. } = item {
                    collect_guard_effects(expr, ctx, mutated_outer, invalidates_opaque);
                }
            }
        }
        Expr::Unary(u) => {
            *invalidates_opaque |= !matches!(u.op, UnaryOp::Not);
            collect_guard_effects(&u.expr, ctx, mutated_outer, invalidates_opaque);
        }
        Expr::Binary(b) => {
            *invalidates_opaque |= !matches!(b.op, BinaryOp::And | BinaryOp::Or | BinaryOp::Same);
            collect_guard_effects(&b.left, ctx, mutated_outer, invalidates_opaque);
            collect_guard_effects(&b.right, ctx, mutated_outer, invalidates_opaque);
        }
        Expr::GetProperty(gp) => {
            // Computed getters can call arbitrary code, including an
            // operation that parks the current fiber.
            *invalidates_opaque = true;
            collect_guard_effects(&gp.object, ctx, mutated_outer, invalidates_opaque);
        }
        Expr::TypeTest(t) => collect_guard_effects(&t.subject, ctx, mutated_outer, invalidates_opaque),
        Expr::MatchTest(mt) => collect_guard_effects(&mt.subject, ctx, mutated_outer, invalidates_opaque),
        Expr::SetProperty(sp) => {
            *invalidates_opaque = true;
            collect_guard_effects(&sp.object, ctx, mutated_outer, invalidates_opaque);
            collect_guard_effects(&sp.value, ctx, mutated_outer, invalidates_opaque);
        }
        Expr::Index(idx) => {
            *invalidates_opaque = true;
            collect_guard_effects(&idx.object, ctx, mutated_outer, invalidates_opaque);
            for item in &idx.args {
                if let telos_ast::ast::PackItem::Positional { expr, .. } = item {
                    collect_guard_effects(expr, ctx, mutated_outer, invalidates_opaque);
                }
            }
        }
        Expr::If(if_e) => {
            collect_guard_effects(&if_e.condition, ctx, mutated_outer, invalidates_opaque);
            collect_guard_effects(&if_e.then_branch, ctx, mutated_outer, invalidates_opaque);
            if let Some(el) = &if_e.else_branch {
                collect_guard_effects(el, ctx, mutated_outer, invalidates_opaque);
            }
        }
        Expr::LexicalBlock(block) => {
            for stmt in &block.body {
                if let Statement::Expr { expr, .. } = stmt {
                    collect_guard_effects(expr, ctx, mutated_outer, invalidates_opaque);
                } else {
                    *invalidates_opaque = true;
                }
            }
        }
        _ => *invalidates_opaque |= !is_effect_free_guard_subject(ctx, expr),
    }
}

pub fn synthesize_match_expr(ctx: &mut CheckingContext<'_>, match_expr: &telos_ast::ast::MatchExpr, expected: &ExpectedType) -> TypedExpression {
    let expr_id = ctx.current_expression_id().unwrap_or_else(|| ctx.alloc_expression_id());
    let scrutinee_typed = analyze_expression(ctx, &match_expr.value, &ExpectedType::None);
    let (mut scrutinee_subject, refinement_block) = coverage_subject_for_expression(ctx, &scrutinee_typed);
    if let Some((args_subject, _)) = super::selector_interception::extract_arm_arguments_provenance(ctx, &match_expr.value) {
        scrutinee_subject = args_subject;
    } else if let Some(sel_prov) = super::selector_interception::extract_selector_provenance(ctx, &match_expr.value, &scrutinee_typed) {
        scrutinee_subject = scrutinee_subject.with_selector_provenance(sel_prov);
    }
    let mut before_flow = ctx.flow.clone();
    let mut stable_scrutinee = match match_expr.value.as_ref() {
        Expr::Var { value, .. } => ctx.lookup_binding_info(value).map(|binding| binding.id),
        _ => None,
    };

    let mut engine = crate::checker::coverage::CoverageEngine::new(scrutinee_subject.clone(), ctx.control.clone());
    if let Some(reason) = refinement_block {
        engine.retain_blocked(reason);
    }
    let mut arm_resolutions = Vec::with_capacity(match_expr.arms.len());
    let mut normal_branch_types = Vec::new();
    let mut normal_branch_fresh = Vec::new();
    let mut normal_branch_exprs = Vec::new();
    let mut normal_branch_explanations = Vec::new();
    let mut normal_branch_local_types = Vec::new();
    let mut normal_branch_flows = Vec::new();
    let mut match_causal = scrutinee_typed.causal_invalidity;
    let mut dependent_contextual_result = false;

    for (arm_index, arm) in match_expr.arms.iter().enumerate() {
        ctx.flow = before_flow.clone();
        ctx.push_scope();
        let mut arm_bindings = Vec::new();
        let mut pattern_res =
            crate::checker::pattern::resolve_pattern_for_knowledge(ctx, &arm.pattern, &scrutinee_subject, &scrutinee_typed.knowledge, &mut arm_bindings);
        if let Some(reason) = crate::checker::pattern::blocked_reason_for_resolution(&pattern_res) {
            engine.retain_blocked(reason.clone());
        }
        if let (crate::match_semantics::PatternResolution::Or(or_pat), telos_ast::ast::Pattern::Or { alternatives: ast_alts, range }) =
            (&mut pattern_res, &arm.pattern)
        {
            let cov_alts: Vec<_> = or_pat
                .alternatives
                .iter()
                .map(|alt| crate::checker::pattern::coverage_pattern_for_resolution(engine.arena_mut(), &alt.pattern))
                .collect();
            let alt_usefulness = engine.check_arm_or_alternatives(
                ctx.declarations,
                ctx.store,
                &ctx.hierarchy,
                &mut ctx.rigids,
                ctx.enum_table,
                ctx.data_table,
                &cov_alts,
            );
            for ((alt_res, ast_alt), u) in or_pat.alternatives.iter_mut().zip(ast_alts.iter()).zip(alt_usefulness) {
                alt_res.usefulness = u;
                if u == crate::match_semantics::PatternUsefulness::Redundant {
                    ctx.emit_diagnostic(crate::diagnostic::SemanticDiagnostic::warning_in(
                        ctx.current_module.clone(),
                        crate::diagnostic::DiagnosticCode::MatchUnreachableArm,
                        "redundant or-pattern alternative: earlier patterns already cover its reachable value space",
                        *range,
                    ));
                } else if u == crate::match_semantics::PatternUsefulness::Impossible
                    && !crate::checker::pattern::pattern_is_variant_of_scrutinee_family(ctx.store, &alt_res.pattern, scrutinee_subject.canonical)
                {
                    ctx.emit_diagnostic(crate::diagnostic::SemanticDiagnostic::warning_in(
                        ctx.current_module.clone(),
                        crate::diagnostic::DiagnosticCode::MatchUnreachableArm,
                        "impossible or-pattern alternative: it cannot match any value of the scrutinee type",
                        ast_alt.range(),
                    ));
                }
            }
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
        if usefulness == crate::match_semantics::PatternUsefulness::Redundant {
            ctx.emit_diagnostic(crate::diagnostic::SemanticDiagnostic::warning_in(
                ctx.current_module.clone(),
                crate::diagnostic::DiagnosticCode::MatchUnreachableArm,
                "redundant match arm: earlier patterns already cover every reachable value of this pattern",
                arm.range,
            ));
        } else if usefulness == crate::match_semantics::PatternUsefulness::Impossible
            && !crate::checker::pattern::pattern_is_variant_of_scrutinee_family(ctx.store, &pattern_res, scrutinee_subject.canonical)
        {
            ctx.emit_diagnostic(crate::diagnostic::SemanticDiagnostic::warning_in(
                ctx.current_module.clone(),
                crate::diagnostic::DiagnosticCode::MatchUnreachableArm,
                "impossible match pattern: it cannot match any value of the scrutinee type",
                arm.range,
            ));
        }

        let mut reachable_summary = if usefulness == crate::match_semantics::PatternUsefulness::Useful {
            if let Some(reason) = engine.blocked_reason() {
                crate::match_semantics::PatternSpaceSummary::Blocked(reason.clone())
            } else {
                let summary = crate::checker::coverage::summarize_pattern(
                    ctx.declarations,
                    ctx.store,
                    &ctx.hierarchy,
                    &mut ctx.rigids,
                    ctx.enum_table,
                    ctx.data_table,
                    engine.arena(),
                    coverage_pat,
                    engine.root(),
                    &ctx.control,
                );
                if let crate::match_semantics::PatternSpaceSummary::Blocked(reason) = &summary {
                    engine.retain_blocked(reason.clone());
                }
                summary
            }
        } else {
            crate::match_semantics::PatternSpaceSummary::Empty
        };

        if usefulness == crate::match_semantics::PatternUsefulness::Useful && arm.guard.is_none() {
            engine.commit_arm(coverage_pat);
        }

        let mut residual_summary = engine.summarize_residual(ctx.declarations, ctx.store, &ctx.hierarchy, &mut ctx.rigids, ctx.enum_table, ctx.data_table);
        if let Some(reason) = engine.blocked_reason() {
            reachable_summary = crate::match_semantics::PatternSpaceSummary::Blocked(reason.clone());
        }
        let mut proof = match pattern_common_proof(ctx, &pattern_res) {
            Ok(proof) => proof,
            Err(reason) => {
                engine.retain_blocked(reason.clone());
                reachable_summary = crate::match_semantics::PatternSpaceSummary::Blocked(reason.clone());
                residual_summary = crate::match_semantics::PatternSpaceSummary::Blocked(reason);
                crate::match_semantics::BranchProofEnvironment::default()
            }
        };
        let selector_refinement = if usefulness == crate::match_semantics::PatternUsefulness::Useful {
            let refinement = if let Some(arm_args_prov) = &scrutinee_subject.arm_arguments_provenance {
                super::selector_interception::refine_arm_arguments_pattern(ctx, arm_args_prov, &pattern_res)
            } else {
                super::selector_interception::resolve_selector_arm_refinement(ctx, &scrutinee_subject, &pattern_res)
            };
            if let Some(ref r) = refinement {
                super::selector_interception::merge_selector_refinement_into_proof(r, &mut proof);
            }
            refinement
        } else {
            None
        };

        let mut guard_resolution: Option<crate::match_semantics::MatchGuardResolution> = None;
        let analyzed_branch = if usefulness == crate::match_semantics::PatternUsefulness::Useful {
            if let (Some(binding), Some(exact_case)) = (stable_scrutinee, pattern_exact_case_type(ctx, &pattern_res)) {
                ctx.apply_flow_predicate(&crate::checker::flow::FlowPredicate::IsInstance { binding, target: exact_case }.authoritative());
            }
            let prior_local_constraints = std::mem::replace(&mut ctx.active_local_constraints, proof.local_equalities.to_vec());
            let prior_selector_refinements = if !proof.selector_refinements.is_empty() {
                let mut next = ctx.active_selector_refinements.clone();
                next.extend(proof.selector_refinements.iter().cloned());
                Some(std::mem::replace(&mut ctx.active_selector_refinements, next))
            } else {
                None
            };
            let case_witness = match &pattern_res {
                crate::match_semantics::PatternResolution::Variant(pattern) if pattern.blocked.is_none() => match pattern.candidates.as_ref() {
                    [candidate] => candidate.case_instantiation.clone().map(|case| ActiveCaseWitness {
                        match_expression: expr_id,
                        arm_index: arm_index as u32,
                        case,
                        arm_bindings: arm_bindings.clone().into_boxed_slice(),
                        closure_depth: ctx.closure_capture_depth(),
                        transfer_context: CaseCallTransferContext::Disabled,
                    }),
                    _ => None,
                },
                _ => None,
            };
            let prior_case_witness = std::mem::replace(&mut ctx.active_case_witness, case_witness);

            let mut guard_skips_body = false;
            if let Some(guard) = &arm.guard {
                // Pattern bindings are immutable while evaluating the guard (`guards-and-coverage.md` §1.1).
                for b in &arm_bindings {
                    if let Some(state) = ctx.flow.bindings.get_mut(&b.binding) {
                        state.mutable = false;
                    }
                }
                let bool_decl = ctx.core_ids.bool_.clone();
                let bool_ty = ctx.core_type(&bool_decl).unwrap_or_else(|| ctx.store.nominal(bool_decl));
                let expected_bool = ExpectedType::proper_from(bool_ty, crate::checker::expected::ExpectationOrigin::ExplicitCheck);
                let guard_typed = analyze_expression(ctx, &guard.condition, &expected_bool);
                match_causal = match_causal.join(guard_typed.causal_invalidity);

                if let Some(guard_ty) = guard_typed.knowledge.ty()
                    && !matches!(
                        crate::types::relation::check_subtype_bounded(
                            ctx.store,
                            &ctx.hierarchy,
                            guard_ty,
                            bool_ty,
                            &mut ctx.control.budget.borrow_mut(),
                            &ctx.control.cancellation,
                        ),
                        crate::types::outcome::RelationOutcome::Proven { .. }
                    )
                {
                    ctx.emit_diagnostic(crate::diagnostic::SemanticDiagnostic::error_in(
                        ctx.current_module.clone(),
                        crate::diagnostic::DiagnosticCode::MatchGuardNonBool,
                        "match guard condition must have type `Bool`",
                        guard.condition.range(),
                    ));
                }

                let mut mutated_outer_set = std::collections::BTreeSet::new();
                let mut invalidates_opaque = false;
                collect_guard_effects(&guard.condition, ctx, &mut mutated_outer_set, &mut invalidates_opaque);
                // Exclude arm-local pattern bindings from outer mutation list.
                for b in &arm_bindings {
                    mutated_outer_set.remove(&b.binding);
                }
                // A failed guard continues matching the original snapshot.
                // A later pattern cannot narrow a cell that may since have
                // been overwritten, even when that cell supplied the value.
                if stable_scrutinee.is_some_and(|id| {
                    mutated_outer_set.contains(&id) || (invalidates_opaque && before_flow.get_binding(id).is_some_and(|binding| binding.mutable))
                }) {
                    stable_scrutinee = None;
                }
                for &binding in &mutated_outer_set {
                    ctx.flow.invalidate_binding_refinement(binding);
                    before_flow.invalidate_binding_refinement(binding);
                }
                if invalidates_opaque {
                    before_flow.invalidate_opaque_calls();
                }

                let classification = classify_guard(ctx, &guard.condition);
                match classification {
                    crate::match_semantics::GuardClassification::ProvenTrue => {
                        ctx.emit_diagnostic(crate::diagnostic::SemanticDiagnostic::warning_in(
                            ctx.current_module.clone(),
                            crate::diagnostic::DiagnosticCode::MatchGuardAlwaysTrue,
                            "match guard is always true; consider removing `if ...`",
                            guard.range,
                        ));
                        // T1077: ProvenTrue guard consumes pattern space.
                        engine.commit_arm(coverage_pat);
                        residual_summary =
                            engine.summarize_residual(ctx.declarations, ctx.store, &ctx.hierarchy, &mut ctx.rigids, ctx.enum_table, ctx.data_table);
                    }
                    crate::match_semantics::GuardClassification::ProvenFalse => {
                        ctx.emit_diagnostic(crate::diagnostic::SemanticDiagnostic::warning_in(
                            ctx.current_module.clone(),
                            crate::diagnostic::DiagnosticCode::MatchGuardAlwaysFalse,
                            "match guard is always false; arm is unreachable",
                            guard.range,
                        ));
                        guard_skips_body = true;
                    }
                    crate::match_semantics::GuardClassification::RuntimeDependent => {
                        // T1077: Runtime guards consume zero coverage space; check TDR-0106 open runtime proof conditions.
                        super::control::diagnose_open_runtime_proof_conditions(ctx, &guard.condition);
                    }
                }

                if !guard_skips_body {
                    crate::checker::flow::refine_flow_for_condition(ctx, &guard.condition, &guard_typed, true);
                }

                guard_resolution = Some(crate::match_semantics::MatchGuardResolution {
                    expression: guard_typed.expression_id,
                    range: guard.range,
                    condition_knowledge: guard_typed.knowledge.clone(),
                    classification,
                    proof: proof.clone(),
                    invalidates_opaque_flow: invalidates_opaque,
                    mutated_outer_bindings: mutated_outer_set.into_iter().collect::<Vec<_>>().into_boxed_slice(),
                });
            }

            let branch_outcome = if guard_skips_body {
                None
            } else {
                // GADT branch bindings refine canonical callable-generic result
                // terms for inference inside this branch. Keep local equalities
                // query-local, but expose their canonical projection as the
                // branch expectation so nested generic calls see `F<Int>` rather
                // than the unreduced declaration term `F<T>`.
                let branch_expected = expected.ty().map(|expected_ty| {
                    let specialized = crate::checker::gadt_proof::apply_branch_proof(ctx.store, &proof, expected_ty);
                    dependent_contextual_result |= specialized != expected_ty;
                    crate::checker::expected::ExpectedType::proper_from(
                        specialized,
                        expected.origin().unwrap_or(crate::checker::expected::ExpectationOrigin::ExplicitCheck),
                    )
                });
                let branch_expected = branch_expected.as_ref().unwrap_or(expected);
                let branch_typed = match &arm.branch {
                    telos_ast::ast::MatchArmBody::Expression(expr) => analyze_contextual_expression(ctx, expr, branch_expected),
                    telos_ast::ast::MatchArmBody::Block(block) => {
                        let region = super::control::analyze_executable_region(ctx, &block.body, block.range, branch_expected);
                        region
                            .value
                            .unwrap_or_else(|| TypedExpression::established(ctx.store.never(), EvidenceOrigin::Flow, block.range))
                    }
                };
                Some((branch_typed, ctx.flow.clone(), proof.clone()))
            };
            ctx.active_case_witness = prior_case_witness;
            ctx.active_local_constraints = prior_local_constraints;
            if let Some(prior_refs) = prior_selector_refinements {
                ctx.active_selector_refinements = prior_refs;
            }
            branch_outcome
        } else {
            None
        };

        ctx.pop_scope();
        let branch_result = if let Some((branch_typed, mut branch_flow, branch_proof)) = analyzed_branch {
            match_causal = match_causal.join(branch_typed.causal_invalidity);
            for pattern_binding in &arm_bindings {
                branch_flow.bindings.remove(&pattern_binding.binding);
                branch_flow.facts.invalidate_binding(pattern_binding.binding);
            }
            if branch_flow.is_reachable() {
                normal_branch_types.push(branch_typed.knowledge.clone());
                normal_branch_fresh.push(branch_typed.fresh_exact_case);
                if branch_typed.knowledge.ty() != Some(ctx.store.never()) {
                    normal_branch_exprs.push(branch_typed.clone());
                }
                if let Some(explanation) = branch_typed
                    .expression_id
                    .and_then(|expression| ctx.expressions.get(&expression))
                    .and_then(|analysis| analysis.explanation)
                {
                    normal_branch_explanations.push(explanation);
                }
                normal_branch_local_types.push((branch_typed.local_type.clone(), branch_proof.local_equalities.clone(), arm.branch.range()));
                normal_branch_flows.push(branch_flow);
            }
            branch_typed.knowledge
        } else {
            TypeKnowledge::Unknown(UnknownReason::UncheckedExpression)
        };
        ctx.flow = before_flow.clone();

        arm_resolutions.push(crate::match_semantics::MatchArmResolution {
            arm_index: arm_index as u32,
            pattern: pattern_res,
            reachable_space: reachable_summary,
            residual_after: residual_summary,
            bindings: arm_bindings.into_boxed_slice(),
            proof,
            guard: guard_resolution,
            selector_refinement,
            usefulness,
            branch_result,
        });
    }

    let exhaustiveness = engine.finalize_exhaustiveness(ctx.declarations, ctx.store, &ctx.hierarchy, &mut ctx.rigids, ctx.enum_table, ctx.data_table);
    if let crate::match_semantics::ExhaustivenessResult::Missing(witnesses) = &exhaustiveness {
        let formatted =
            crate::tooling::witness_format::format_coverage_witnesses(witnesses, Some(&ctx.current_module), ctx.store, ctx.enum_table, ctx.data_table);
        let message = if formatted.is_empty() {
            "non-exhaustive match: reachable values remain uncovered".to_string()
        } else {
            format!("non-exhaustive match: missing cases: {}", formatted.join(", "))
        };
        ctx.emit_diagnostic(crate::diagnostic::SemanticDiagnostic::error_in(
            ctx.current_module.clone(),
            crate::diagnostic::DiagnosticCode::MatchNonExhaustive,
            message,
            match_expr.range,
        ));
    } else if let crate::match_semantics::ExhaustivenessResult::Blocked(reason) = &exhaustiveness {
        if std::env::var_os("TELOS_SEMANTIC_REPLAY_TRACE").is_some() {
            eprintln!("match coverage blocked: {:?} {:?}: {reason:?}", ctx.current_module, match_expr.range);
        }
        ctx.emit_diagnostic(crate::diagnostic::SemanticDiagnostic::error_in(
            ctx.current_module.clone(),
            crate::diagnostic::DiagnosticCode::MatchAnalysisBlocked,
            "match analysis could not establish executable coverage",
            match_expr.range,
        ));
    }

    ctx.flow = if normal_branch_flows.is_empty() {
        FlowState::unreachable()
    } else if normal_branch_flows.len() == 1 {
        match normal_branch_flows.pop() {
            Some(flow) => flow,
            None => FlowState::unreachable(),
        }
    } else {
        match ctx.join_flow_states(&normal_branch_flows) {
            Ok(flow) => flow,
            Err(failure) => {
                ctx.publish_flow_join_failure(failure, match_expr.range);
                before_flow
            }
        }
    };

    let exhaustive_proven = matches!(exhaustiveness, crate::match_semantics::ExhaustivenessResult::Proven);
    let preserve_exact = super::typed_expr::expected_preserves_exact_case(ctx.store, expected);
    super::associated::specialize_underconstrained_exact_cases(ctx, &mut normal_branch_types);
    if !preserve_exact {
        for (value, is_fresh) in normal_branch_types.iter_mut().zip(normal_branch_fresh.iter().copied()) {
            if is_fresh {
                *value = value.clone().map_type(|ty| super::typed_expr::widen_exact_case_type(ctx.store, ty));
            }
        }
    }
    let result_fresh = preserve_exact && !normal_branch_fresh.is_empty() && normal_branch_fresh.iter().all(|&f| f);
    let mut unified_result = crate::checker::exhaustiveness::join_match_result_knowledge(ctx.store, normal_branch_types);
    if dependent_contextual_result
        && exhaustive_proven
        && normal_branch_exprs.iter().all(|branch| branch.status.is_ready())
        && let Some(expected_ty) = expected.ty()
    {
        // Every reachable branch was checked against the result type after
        // applying that branch's GADT proof. Their concrete result types need
        // not be globally subtypes of the unspecialized dependent result
        // (for example Option<OrderCompleted> versus Option<T>), but exhaustive
        // elimination establishes the original contextual result.
        unified_result = TypeKnowledge::assumed(expected_ty, EvidenceOrigin::ContextualDerivation);
    }
    let mut local_result = None;
    let local_escape = normal_branch_local_types
        .iter()
        .filter_map(|(local, constraints, range)| local.as_ref().map(|local| (local, constraints.as_ref(), *range)))
        .find_map(|(local, constraints, range)| {
            if ctx.check_local_type_escape(Some(local), expected.ty(), constraints, range) {
                None
            } else {
                Some(())
            }
        });
    if local_escape.is_none() {
        if normal_branch_local_types.iter().any(|(local, _, _)| local.is_some()) {
            if let Some(expected_ty) = expected.ty() {
                unified_result = TypeKnowledge::assumed(expected_ty, EvidenceOrigin::ContextualDerivation);
            } else if let Some((Some(local), _, _)) = normal_branch_local_types.iter().find(|(local, _, _)| local.is_some()) {
                local_result = Some(local.clone());
            }
        }
    } else {
        unified_result = TypeKnowledge::Unknown(UnknownReason::ExistentialEscape);
    }

    let (proof_escaped, retained_proofs) = super::control::check_branch_proof_escape(ctx, normal_branch_exprs.iter(), match_expr.range);

    let initial_space = match &exhaustiveness {
        crate::match_semantics::ExhaustivenessResult::Blocked(reason) => crate::match_semantics::PatternSpaceSummary::Blocked(reason.clone()),
        _ => crate::match_semantics::PatternSpaceSummary::Opaque(scrutinee_subject.canonical),
    };
    let resolution = crate::match_semantics::MatchResolution {
        expression: expr_id,
        scrutinee_expression: scrutinee_typed.expression_id,
        scrutinee: scrutinee_typed.knowledge.clone(),
        initial_space,
        arms: arm_resolutions.into_boxed_slice(),
        result: unified_result.clone(),
        exhaustiveness,
    };
    ctx.record_match_resolution(expr_id, resolution);

    let mut result = TypedExpression::new(unified_result).with_fresh_exact_case(result_fresh);
    result.causal_invalidity = match_causal;
    result.proof_dependencies = retained_proofs;
    result.explanation_parents = normal_branch_explanations;
    result.local_type = local_result;
    if ctx.phase == super::context::EvaluationPhase::Static
        && ctx.expected_kinded_return.is_some()
        && expected.is_none()
        && exhaustive_proven
        && result.status.is_ready()
        && matches!(result.causal_invalidity, CausalInvalidity::Clean)
        && local_escape.is_none()
        && !proof_escaped
    {
        result.joined_static_kind = super::control::join_static_result_kinds(ctx, normal_branch_exprs.iter().map(Some));
    }
    result
}

/// Returns the exact-case union established by a successful root pattern.
fn pattern_exact_case_type(ctx: &mut CheckingContext<'_>, resolution: &crate::match_semantics::PatternResolution) -> Option<TypeId> {
    match resolution {
        crate::match_semantics::PatternResolution::TypeTest(pattern)
            if matches!(
                pattern.classification,
                Ok(crate::checker::type_test::TypeTestClassification::ProvenTrue | crate::checker::type_test::TypeTestClassification::Runtime(_))
            ) =>
        {
            Some(match pattern.target {
                crate::checker::type_test::CheckedMembershipTarget::StaticType(ty) => ty,
                crate::checker::type_test::CheckedMembershipTarget::RuntimeBinding { upper_bound, .. } => upper_bound,
            })
        }
        crate::match_semantics::PatternResolution::Variant(variant) => {
            let exact_cases = variant.candidates.iter().map(|candidate| candidate.exact_case).collect::<Vec<_>>();
            (!exact_cases.is_empty()).then(|| ctx.store.union(&exact_cases))
        }
        crate::match_semantics::PatternResolution::Or(or_pattern) => {
            let exact_cases = or_pattern
                .alternatives
                .iter()
                .map(|alternative| pattern_exact_case_type(ctx, &alternative.pattern))
                .collect::<Option<Vec<_>>>()?;
            (!exact_cases.is_empty()).then(|| ctx.store.union(&exact_cases))
        }
        _ => None,
    }
}

/// Keeps only GADT facts established by every reachable pattern alternative.
fn pattern_common_proof(
    ctx: &mut CheckingContext<'_>,
    resolution: &crate::match_semantics::PatternResolution,
) -> Result<crate::match_semantics::BranchProofEnvironment, crate::types::outcome::BlockReason> {
    let alternatives = match resolution {
        crate::match_semantics::PatternResolution::Variant(variant) => variant
            .candidates
            .iter()
            .map(|candidate| {
                let mut proof = candidate.proof.clone();
                for field in candidate.fields.iter() {
                    let nested = pattern_common_proof(ctx, &field.child)?;
                    match crate::checker::gadt_proof::merge_branch_proofs(ctx.store, &proof, &nested) {
                        crate::checker::gadt_proof::ProofMerge::Compatible(merged) => proof = merged,
                        crate::checker::gadt_proof::ProofMerge::Blocked(reason) => return Err(reason),
                        crate::checker::gadt_proof::ProofMerge::Contradictory => {}
                    }
                }
                Ok(proof)
            })
            .collect::<Result<Vec<_>, _>>()?,
        crate::match_semantics::PatternResolution::Or(or_pattern) => {
            let reachable: Vec<_> = or_pattern
                .alternatives
                .iter()
                .filter(|alt| alt.usefulness == crate::match_semantics::PatternUsefulness::Useful)
                .collect();
            let chosen = if reachable.is_empty() {
                or_pattern.alternatives.iter().collect()
            } else {
                reachable
            };
            chosen
                .into_iter()
                .map(|alternative| pattern_common_proof(ctx, &alternative.pattern))
                .collect::<Result<Vec<_>, _>>()?
        }
        crate::match_semantics::PatternResolution::TypeTest(tt) => return pattern_common_proof(ctx, &tt.inner),
        _ => return Ok(crate::match_semantics::BranchProofEnvironment::default()),
    };
    let Some(first) = alternatives.first() else {
        return Ok(crate::match_semantics::BranchProofEnvironment::default());
    };
    let mut proof = first.clone();
    proof
        .bindings
        .retain_source(|parameter, ty| alternatives.iter().all(|alternative| alternative.bindings.get(parameter) == Some(ty)))
        .expect("new GADT branch proofs use source-mutable maps");
    proof.equalities = proof
        .equalities
        .iter()
        .filter(|equality| alternatives.iter().all(|alternative| alternative.equalities.contains(equality)))
        .cloned()
        .collect::<Vec<_>>()
        .into_boxed_slice();
    // A case opens its own rigids. Exact identity is intentional: matching
    // just the trait or binder position would borrow a different case's proof.
    if alternatives.len() > 1 {
        use crate::types::rigid::LocalConstraint;
        proof.local_equalities = proof
            .local_equalities
            .into_vec()
            .into_iter()
            .filter(|fact| {
                !matches!(fact, LocalConstraint::Conforms { .. }) || alternatives[1..].iter().all(|alternative| alternative.local_equalities.contains(fact))
            })
            .collect();
        proof.selector_refinements = proof
            .selector_refinements
            .into_vec()
            .into_iter()
            .filter(|r| alternatives[1..].iter().all(|alt| alt.selector_refinements.contains(r)))
            .collect::<Vec<_>>()
            .into_boxed_slice();
    }
    Ok(proof)
}

fn stage_checked_module_pack_arguments(ctx: &mut CheckingContext<'_>, callable: crate::identity::CallableId, arguments: &[ApplicationArgument<'_>]) {
    use super::call::ApplicationArgument as A;
    use crate::caller_contract::{CheckedPackArguments, CheckedPackContribution, CheckedPackContributionKind as K};
    let contributions = arguments
        .iter()
        .map(|arg| {
            let kind = match arg {
                A::Positional { .. } => K::Positional,
                A::Labeled { label, .. } => K::Labeled((*label).into()),
                A::Expansion { mode, .. } => match mode {
                    telos_ast::ast::ExpansionMode::Positional => K::ExpandPositionals,
                    telos_ast::ast::ExpansionMode::Labeled => K::ExpandLabels,
                    telos_ast::ast::ExpansionMode::Complete => K::ExpandComplete,
                },
                _ => return None,
            };
            let producer = ctx.expression_id_for_static_range(arg.expression()?.range())?;
            let proof = checked_pack_producer_proof(ctx, arg.expression()?);
            Some(CheckedPackContribution { producer, kind, proof })
        })
        .collect::<Option<Vec<_>>>();
    if let Some(contributions) = contributions {
        ctx.stage_checked_pack_arguments(CheckedPackArguments {
            target: callable,
            contributions: contributions.into_boxed_slice(),
        });
    } else {
        ctx.record_call_status(AnalysisStatus::Blocked(crate::types::outcome::BlockReason::UnknownType(
            UnknownReason::InferenceBlocked,
        )));
    }
}

/// Source syntax is available only here. Preserve the literal payload or
/// explicit receiver chain before syntax is discarded by artifact export.
fn checked_pack_producer_proof(ctx: &CheckingContext<'_>, expr: &Expr) -> Option<crate::caller_contract::CheckedPackProducerProof> {
    use crate::caller_contract::{
        CheckedPackLiteral as L, CheckedPackProducerProof as P, CheckedPackProjection as Step, CheckedPackProjectionKind as K,
        MAX_CHECKED_PACK_PROJECTION_DEPTH,
    };
    let literal = match expr {
        Expr::Boolean { value, .. } => Some(L::Bool(*value)),
        Expr::Int { digits, radix, .. } => {
            num_bigint::BigInt::parse_bytes(digits.replace('_', "").as_bytes(), *radix).map(|n| L::Int(n.to_string().into_boxed_str()))
        }
        Expr::Float { value, .. } => Some(L::Float(value.to_bits())),
        Expr::Char { value, .. } => Some(L::Char(*value as u32)),
        Expr::String { value, .. } => Some(L::String(value.as_str().into())),
        Expr::Symbol(symbol) => telos_ast::selector::exact_symbol_spelling(&symbol.kind)
            .ok()
            .map(|text| L::Symbol(text.into_boxed_str())),
        _ => None,
    };
    if let Some(literal) = literal {
        return Some(P::Literal(literal));
    }
    if matches!(expr, Expr::Var { .. }) && ctx.closure_capture_depth() == 0 {
        let read = ctx.expressions.get(&ctx.expression_id_for_static_range(expr.range())?)?;
        let binding = read.binding_read?;
        if ctx.binding_is_live(binding)
            && let Some(initializer) = ctx.checked_pack_local_aliases.get(&binding)
        {
            return Some(P::LocalAlias { initializer: *initializer });
        }
    }
    let mut current = expr;
    let mut steps = Vec::new();
    loop {
        let (receiver, kind) = match current {
            Expr::GetProperty(get) if get.interpolation_site.is_none() => {
                let kind = match get.property.name()? {
                    "positionals" => K::Positionals,
                    "labeled" => K::Labeled,
                    _ => return None,
                };
                (&get.object, kind)
            }
            Expr::Index(index) => {
                let [PackItem::Positional { .. }] = index.args.as_slice() else {
                    return None;
                };
                let id = ctx.expression_id_for_static_range(current.range())?;
                let observation = ctx.expressions.get(&id)?.tuple_at_source_observation.as_ref()?;
                if observation.contract().operation() != crate::core_surface::tuple_calls::CanonicalTupleCallOperation::RangeSlice
                    || observation.receiver_expression() != ctx.expression_id_for_static_range(index.object.range())?
                {
                    return None;
                }
                (&index.object, K::RangeSlice)
            }
            Expr::Var { .. } if !steps.is_empty() => {
                let root = ctx.expression_id_for_static_range(current.range())?;
                ctx.expressions.get(&root)?.binding_read?;
                steps.reverse();
                return Some(P::Projection {
                    root,
                    steps: steps.into_boxed_slice(),
                });
            }
            _ => return None,
        };
        if steps.len() >= MAX_CHECKED_PACK_PROJECTION_DEPTH {
            return None;
        }
        steps.push(Step {
            expression: ctx.expression_id_for_static_range(current.range())?,
            kind,
        });
        current = receiver;
    }
}

#[cfg(test)]
mod unavailable_pattern_subject_tests {
    use super::*;
    use crate::declaration_type::{DeclaredTypeBasis, DeclaredTypeFact};
    use crate::enum_semantics::{AlgebraicCasePayloadKind, EnumInfo, EnumSemanticTable, VariantFieldSemantic, VariantInfo, VariantShape, VariantVisibility};
    use crate::types::annotation::SimpleTypeResolver;
    use crate::types::parameter::TypeTerm;
    use crate::types::relation::MapTypeHierarchy;
    use crate::types::store::TypeStore;
    use std::sync::Arc;

    #[test]
    fn unavailable_pattern_subject_does_not_publish_declaration_payload_type() {
        let mut store = TypeStore::new();
        let declarations = crate::declarations::bootstrap_universe_declarations(&mut store, &crate::core_surface::identity::universe_declaration);
        let owner = crate::core_surface::identity::universe_declaration(telos_native_meta::UniverseKey::Option);
        let declaration = declarations.get(&owner).expect("Option declaration");
        let signature = declaration.generic_signature.as_ref().expect("Option binder");
        let parameter = store.parameter_form(signature.parameters[0]);
        let template = store.apply_type_form(declaration.form, &[parameter]).unwrap();
        let int = declarations
            .form(&crate::core_surface::identity::universe_declaration(telos_native_meta::UniverseKey::Int))
            .unwrap();
        let concrete = store.apply_type_form(declaration.form, &[int]).unwrap();
        let variant = crate::identity::VariantId::new(
            owner.clone(),
            Selector::method("Some", [telos_common::selector::SelectorSlot::Positional]).unwrap(),
        );
        let exact_case = store.exact_case_type(&variant, template).unwrap();
        let handle = store.intern_variant_identity(variant.clone());
        let mut enums = EnumSemanticTable::new();
        enums.insert_enum(Arc::new(EnumInfo {
            owner: owner.clone(),
            root_form: declaration.form,
            generic_signature: Some(signature.clone()),
            static_data: None,
            static_capability: crate::algebraic_semantics::AlgebraicStaticCapability::RuntimeOnly,
            default_result_type: template,
            variants: Box::new([variant.clone()]),
            variant_families: Box::new([]),
            source: None,
        }));
        enums.insert_variant(Arc::new(VariantInfo {
            id: variant.clone(),
            type_handle: handle,
            family: None,
            shape: VariantShape::Constructor,
            payload_kind: AlgebraicCasePayloadKind::Tuple,
            fields: Box::new([VariantFieldSemantic {
                id: crate::identity::VariantFieldId::new(variant, 0),
                local_name: "value".into(),
                external_label: None,
                declared_type: DeclaredTypeFact::known(TypeTerm::Canonical(parameter), DeclaredTypeBasis::SourceAnnotation),
                source: None,
            }]),
            result_type_template: template,
            exact_case_template: exact_case,
            case_environment: Default::default(),
            constructor: None,
            visibility: VariantVisibility::default(),
            source: None,
        }));
        let mut resolver = SimpleTypeResolver::new();
        resolver.insert("Option", owner);
        let hierarchy = MapTypeHierarchy::new();
        for source in [
            "if let Option::Some(item) = subject { () }",
            "while let Option::Some(item) = subject { break }",
            "match subject { Option::Some(item) => () _ => () }",
        ] {
            let parsed = telos_ast::parse_source(source, 0).expect("parse witness");
            let [telos_ast::ast::Statement::Expr { expr, .. }] = parsed.statements.as_slice() else {
                panic!("expected expression witness: {source}")
            };
            for knowledge in [
                TypeKnowledge::Unknown(UnknownReason::DynamicMessageSend),
                TypeKnowledge::Dynamic(crate::types::evidence::DynamicReason::RuntimeReflection),
                TypeKnowledge::established(concrete, EvidenceOrigin::DeveloperAnnotation),
            ] {
                let mut ctx = CheckingContext::new(&mut store, &hierarchy, &resolver, &declarations, crate::identity::ModuleId::universe_root());
                ctx.attach_enum_semantics(&enums);
                ctx.bind_callable_parameter("subject", knowledge.clone(), telos_common::range::SourceRange { start: 0, end: 0 });
                let _ = analyze_expression(&mut ctx, expr, &ExpectedType::None);
                let bindings = ctx
                    .pattern_site_resolutions
                    .values()
                    .flat_map(|site| site.bindings.iter())
                    .chain(
                        ctx.match_resolutions
                            .values()
                            .flat_map(|site| site.arms.iter())
                            .flat_map(|arm| arm.bindings.iter()),
                    )
                    .filter(|binding| binding.name.as_ref() == "item")
                    .collect::<Vec<_>>();
                assert!(!bindings.is_empty(), "missing pattern binding: {source}");
                for binding in bindings {
                    if knowledge.ty().is_some() {
                        assert_eq!(binding.knowledge.ty(), Some(int), "known Option specialization: {source}");
                    } else {
                        assert_eq!(binding.knowledge, knowledge, "unavailable subject cannot establish payload type: {source}");
                        assert!(binding.local_type.is_none());
                    }
                }
            }
        }
    }
}
