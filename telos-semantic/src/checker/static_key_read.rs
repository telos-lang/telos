//! Checked key acquisition shared by construction and callable application.
//!
//! This is an adapter to the owner scheduler, not a static evaluator.
//! Only checked lexical storage identity can request a module constant.

use super::analysis::{CallableBindingOrigin, SemanticDependency};
use super::context::CheckingContext;
use super::typed_expr::TypedExpression;
use crate::static_constant::StaticConstantId;
use crate::static_value::{StaticValueData, StaticValueStore};
use crate::types::annotation::TypeResolver;

#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) enum ModuleStaticKeyRead<T> {
    /// No selected module-static storage origin.
    NotModuleStatic,
    /// A current, authoritative reduced value in the required domain.
    Exact { id: StaticConstantId, value: T },
    /// The owner driver must acquire or reject this dependency before replay.
    Awaiting(StaticConstantId),
    /// A reduced leaf existed, but its value was not a valid key of this domain.
    InvalidReducedValue(StaticConstantId),
}

pub(crate) fn acquire_module_static_key<T>(
    ctx: &CheckingContext<'_>,
    typed: &TypedExpression,
    project: impl FnOnce(&StaticValueStore, &StaticValueData) -> Option<T>,
) -> ModuleStaticKeyRead<T> {
    use ModuleStaticKeyRead::*;
    let Some(id) = typed.binding_read.and_then(|binding| {
        if !ctx.is_static_binding(binding) {
            return None;
        }
        if let Some(id) = ctx.module_initializer_constant_ids.get(&binding) {
            return Some(id.clone());
        }
        match ctx.seeded_module_value_origins.get(&binding) {
            Some(CallableBindingOrigin::ModuleValue { symbol, .. }) => Some(StaticConstantId(symbol.clone())),
            _ => None,
        }
    }) else {
        return NotModuleStatic;
    };
    let product = ctx.resolver.static_constants_table().and_then(|table| table.get(&id).cloned());
    let Some(product) = product.filter(|product| product.is_authoritative_reduced_leaf(&id)) else {
        // The session driver, not this checker, distinguishes acquisition,
        // invalidity, cancellation, exhaustion, and dependency cycles.
        ctx.demand_static_constant(id.clone());
        return Awaiting(id);
    };
    ctx.record_semantic_dependency(SemanticDependency::StaticConstant(id.clone()));
    let projected = product.value().and_then(|value| {
        let values = ctx.resolver.static_values_store()?;
        project(&values, values.get(value).ok()?)
    });
    match projected {
        Some(value) => Exact { id, value },
        None => InvalidReducedValue(id),
    }
}

use super::analysis::AnalysisStatus;
use super::call::{ApplicationArgument, CallPremise, CallableApplicationTarget};
use crate::core_surface::tuple_calls::{
    TupleAtKeyOrigin, TupleAtSourceKey, TupleAtSourceObservation, TupleCallableContract, TupleObservedResult, TupleRangeEndpoint,
};
use crate::types::denotation::SemanticDenotation;
use crate::types::store::TypeData;
use crate::types::tuple_calculus::{CalculusControl, InhabitanceAuthority};
use telos_ast::ast::{Expr, UnaryOp};

fn authenticate_signed_number_unary(
    ctx: &CheckingContext<'_>,
    callable: Option<&crate::identity::CallableId>,
    op: &UnaryOp,
) -> Option<crate::identity::CallableId> {
    let selector = if matches!(op, UnaryOp::Minus) { "-" } else { "+" };
    let callable = callable?;
    let owner = crate::core_surface::universe_declaration(telos_native_meta::UniverseKey::Number);
    let row = telos_native_surface::find_native_surface(telos_native_meta::UniverseKey::Number, telos_native_meta::NativeDispatch::Instance, selector);
    let authenticated = callable.try_declaration_owner() == Some(&owner)
        && callable.local.is_primary()
        && callable.side == crate::identity::DispatchSide::Instance
        && telos_common::selector::Selector::getter(selector).ok().as_ref() == Some(&callable.selector)
        && row.is_some_and(|row| {
            ctx.resolve_callable_signature(callable).is_some_and(|signature| {
                signature.callable == *callable
                    && signature.implementation == telos_common::modifier::ImplementationKind::Native
                    && signature.native_id == Some(row.id())
                    && signature.parameters.is_empty()
            })
        });
    authenticated.then(|| callable.clone())
}

fn parse_budgeted_int_literal(ctx: &mut CheckingContext<'_>, literal: &Expr, negative: bool) -> Result<crate::scalar::StaticInt, AnalysisStatus> {
    let Expr::Int { digits, radix, .. } = literal else {
        unreachable!("selected integer literal")
    };
    // Charge before allocating/parsing arbitrary-precision input.
    for _ in 0..digits.len().div_ceil(16).max(1) {
        if ctx.control.is_cancelled() {
            return Err(AnalysisStatus::Cancelled);
        }
        ctx.control.charge_step().map_err(AnalysisStatus::BudgetExceeded)?;
    }
    let digits = digits.chars().filter(|character| *character != '_').collect::<String>();
    let Some(value) = num_bigint::BigInt::parse_bytes(digits.as_bytes(), *radix) else {
        let incident = ctx.publish_analysis_incident("admitted Int literal has invalid magnitude");
        return Err(AnalysisStatus::InternalFailure(incident));
    };
    Ok(crate::scalar::StaticInt::new(if negative { -value } else { value }))
}

/// Observe an already admitted Int operand. Do not ask the expression checker
/// to traverse it again, and do not fold arbitrary unary sends by spelling.
fn classify_integer_key(ctx: &mut CheckingContext<'_>, argument: ApplicationArgument<'_>, typed: &TypedExpression) -> Result<TupleAtSourceKey, AnalysisStatus> {
    use crate::types::outcome::BlockReason;
    use TupleAtSourceKey::*;
    let acquired = acquire_module_static_key(ctx, typed, |_, value| match value {
        StaticValueData::Int(value) => Some(value.clone()),
        _ => None,
    });
    match acquired {
        ModuleStaticKeyRead::Exact { id, value } => {
            return Ok(Exact {
                value,
                origin: TupleAtKeyOrigin::ModuleConstant(id),
            });
        }
        ModuleStaticKeyRead::Awaiting(id) => {
            return Err(AnalysisStatus::Blocked(BlockReason::UnavailableSemanticOwner(Box::new(
                crate::db::QueryKey::StaticConstant(id),
            ))));
        }
        ModuleStaticKeyRead::InvalidReducedValue(_) => return Err(AnalysisStatus::Blocked(BlockReason::SuppressedDependency)),
        ModuleStaticKeyRead::NotModuleStatic => {}
    }
    // Ordinary generic value reads use TypeForm(parameter), whereas static
    // loop index facts use StaticTerm. A proper type denotation is not an Int
    // key merely because it is a type form.
    if let Some(SemanticDenotation::TypeForm(term) | SemanticDenotation::StaticTerm(term)) = typed.denotation.as_ref() {
        if crate::types::type_member::is_int_value_classified_parameter(ctx.store, *term) {
            return Ok(Dependent(*term));
        }
        if matches!(typed.denotation, Some(SemanticDenotation::StaticTerm(_))) {
            if let Some(value) = ctx.store.exact_int_value(*term) {
                return Ok(Exact {
                    value,
                    origin: TupleAtKeyOrigin::StaticTerm(*term),
                });
            }
            return Ok(UnavailableStatic);
        }
    }
    if matches!(typed.denotation, Some(SemanticDenotation::StaticApplication(_)))
        || typed.binding_read.is_some_and(|binding| ctx.is_static_binding(binding))
        || typed.expression_id.is_some_and(|id| ctx.checked_callable_static_applications.contains_key(&id))
    {
        return Ok(UnavailableStatic);
    }
    let Some(syntax) = argument.checked_source_expression() else {
        return Ok(Runtime);
    };
    if typed.contextual_realization.is_some()
        || !typed
            .knowledge
            .ty()
            .is_some_and(|ty| matches!(ctx.store.get(ty), TypeData::Nominal { declaration } if declaration == &ctx.core_ids.int))
    {
        return Ok(Runtime);
    }
    let (literal, negative, origin): (&Expr, bool, TupleAtKeyOrigin) = match syntax {
        Expr::Int { .. } => (syntax, false, TupleAtKeyOrigin::Literal),
        Expr::Unary(unary) if matches!(unary.op, UnaryOp::Plus | UnaryOp::Minus) && matches!(&unary.expr, Expr::Int { .. }) => {
            let Some(callable) = authenticate_signed_number_unary(ctx, typed.callable.as_ref(), &unary.op) else {
                return Ok(UnavailableStatic);
            };
            (&unary.expr, matches!(unary.op, UnaryOp::Minus), TupleAtKeyOrigin::SignedLiteral(callable))
        }
        _ => return Ok(Runtime),
    };
    let value = parse_budgeted_int_literal(ctx, literal, negative)?;
    Ok(Exact { value, origin })
}

enum RangeEndpointClassification {
    Exact(TupleRangeEndpoint),
    UnavailableStatic,
    Runtime,
}

fn classify_range_endpoint(ctx: &mut CheckingContext<'_>, syntax: &Expr) -> Result<RangeEndpointClassification, AnalysisStatus> {
    use crate::checker::causal::CausalInvalidity;
    use crate::types::outcome::BlockReason;

    let range = syntax.range();
    let Some(analysis) = ctx
        .expressions
        .values()
        .find(|expr| expr.range == range && expr.status.is_ready() && expr.causal_invalidity == CausalInvalidity::Clean)
        .cloned()
    else {
        return Ok(RangeEndpointClassification::Runtime);
    };
    let typed = TypedExpression::from(analysis);
    let acquired = acquire_module_static_key(ctx, &typed, |_, value| match value {
        StaticValueData::Int(value) => Some(value.clone()),
        _ => None,
    });
    match acquired {
        ModuleStaticKeyRead::Exact { id, value } => {
            let term = ctx.store.exact_int(value.clone());
            return Ok(RangeEndpointClassification::Exact(TupleRangeEndpoint {
                value,
                origin: TupleAtKeyOrigin::ModuleConstant(id),
                term,
            }));
        }
        ModuleStaticKeyRead::Awaiting(id) => {
            return Err(AnalysisStatus::Blocked(BlockReason::UnavailableSemanticOwner(Box::new(
                crate::db::QueryKey::StaticConstant(id),
            ))));
        }
        ModuleStaticKeyRead::InvalidReducedValue(_) => {
            return Err(AnalysisStatus::Blocked(BlockReason::SuppressedDependency));
        }
        ModuleStaticKeyRead::NotModuleStatic => {}
    }
    if matches!(
        typed.denotation,
        Some(SemanticDenotation::TypeForm(_) | SemanticDenotation::StaticTerm(_) | SemanticDenotation::StaticApplication(_))
    ) || typed.binding_read.is_some_and(|binding| ctx.is_static_binding(binding))
        || typed.expression_id.is_some_and(|id| ctx.checked_callable_static_applications.contains_key(&id))
    {
        return Ok(RangeEndpointClassification::UnavailableStatic);
    }
    if typed.contextual_realization.is_some()
        || !typed
            .knowledge
            .ty()
            .is_some_and(|ty| matches!(ctx.store.get(ty), TypeData::Nominal { declaration } if declaration == &ctx.core_ids.int))
    {
        return Ok(RangeEndpointClassification::Runtime);
    }
    let (literal, negative, origin) = match syntax {
        Expr::Int { .. } => (syntax, false, TupleAtKeyOrigin::Literal),
        Expr::Unary(unary) if matches!(unary.op, UnaryOp::Plus | UnaryOp::Minus) && matches!(&unary.expr, Expr::Int { .. }) => {
            let Some(callable) = authenticate_signed_number_unary(ctx, typed.callable.as_ref(), &unary.op) else {
                return Ok(RangeEndpointClassification::UnavailableStatic);
            };
            (&unary.expr, matches!(unary.op, UnaryOp::Minus), TupleAtKeyOrigin::SignedLiteral(callable))
        }
        _ => return Ok(RangeEndpointClassification::Runtime),
    };
    let value = parse_budgeted_int_literal(ctx, literal, negative)?;
    let term = ctx.store.exact_int(value.clone());
    Ok(RangeEndpointClassification::Exact(TupleRangeEndpoint { value, origin, term }))
}

fn classify_range_key(ctx: &mut CheckingContext<'_>, argument: ApplicationArgument<'_>, typed: &TypedExpression) -> Result<TupleAtSourceKey, AnalysisStatus> {
    use crate::types::outcome::BlockReason;
    match acquire_module_static_key(ctx, typed, |_, value| match value {
        StaticValueData::Range(value) => Some(value.clone()),
        _ => None,
    }) {
        ModuleStaticKeyRead::Exact { id, value } => {
            let coordinate = |bound: Option<&telos_type_meta::range_value::StaticRangeBound>| match bound {
                None => Some(None),
                Some(bound) => bound.integral_coordinate().map(Some),
            };
            let (Some(lower), Some(upper)) = (coordinate(value.lower()), coordinate(value.upper())) else {
                // Fractional endpoints are legitimate Range values but do not
                // establish an integral Tuple slice result.
                return Ok(TupleAtSourceKey::UnavailableStatic);
            };
            return Ok(TupleAtSourceKey::RangeConstant {
                id,
                value,
                lower_term: lower.map(|bound| ctx.store.exact_int(bound)),
                upper_term: upper.map(|bound| ctx.store.exact_int(bound)),
            });
        }
        ModuleStaticKeyRead::Awaiting(id) => {
            return Err(AnalysisStatus::Blocked(BlockReason::UnavailableSemanticOwner(Box::new(
                crate::db::QueryKey::StaticConstant(id),
            ))));
        }
        ModuleStaticKeyRead::InvalidReducedValue(_) => return Err(AnalysisStatus::Blocked(BlockReason::SuppressedDependency)),
        ModuleStaticKeyRead::NotModuleStatic => {}
    }
    if matches!(typed.denotation, Some(SemanticDenotation::StaticApplication(_)))
        || typed.binding_read.is_some_and(|binding| ctx.is_static_binding(binding))
        || typed.expression_id.is_some_and(|id| ctx.checked_callable_static_applications.contains_key(&id))
    {
        return Ok(TupleAtSourceKey::UnavailableStatic);
    }
    let Some(Expr::Range(range_expr)) = argument.checked_source_expression() else {
        return Ok(TupleAtSourceKey::Runtime);
    };
    if typed.contextual_realization.is_some() || (range_expr.upper_inclusive && range_expr.upper.is_none()) {
        return Ok(TupleAtSourceKey::Runtime);
    }
    let mut saw_unavailable_static = false;
    let lower = match &range_expr.lower {
        None => None,
        Some(expr) => match classify_range_endpoint(ctx, expr)? {
            RangeEndpointClassification::Exact(ep) => Some(ep),
            RangeEndpointClassification::UnavailableStatic => {
                saw_unavailable_static = true;
                None
            }
            RangeEndpointClassification::Runtime => return Ok(TupleAtSourceKey::Runtime),
        },
    };
    let upper = match &range_expr.upper {
        None => None,
        Some(expr) => match classify_range_endpoint(ctx, expr)? {
            RangeEndpointClassification::Exact(ep) => Some(ep),
            RangeEndpointClassification::UnavailableStatic => {
                saw_unavailable_static = true;
                None
            }
            RangeEndpointClassification::Runtime => return Ok(TupleAtSourceKey::Runtime),
        },
    };
    if saw_unavailable_static {
        return Ok(TupleAtSourceKey::UnavailableStatic);
    }
    Ok(TupleAtSourceKey::ExactRange {
        lower,
        upper,
        inclusive: range_expr.upper_inclusive,
    })
}

fn classify_symbol_key(ctx: &mut CheckingContext<'_>, argument: ApplicationArgument<'_>, typed: &TypedExpression) -> Result<TupleAtSourceKey, AnalysisStatus> {
    use crate::types::outcome::BlockReason;
    let acquired = acquire_module_static_key(ctx, typed, |values, value| match value {
        StaticValueData::Symbol(id) => values.get_symbol(*id).map(|value| value.into()),
        _ => None,
    });
    match acquired {
        ModuleStaticKeyRead::Exact { id, value } => {
            return Ok(TupleAtSourceKey::ExactSymbol {
                value,
                origin: TupleAtKeyOrigin::ModuleConstant(id),
            });
        }
        ModuleStaticKeyRead::Awaiting(id) => {
            return Err(AnalysisStatus::Blocked(BlockReason::UnavailableSemanticOwner(Box::new(
                crate::db::QueryKey::StaticConstant(id),
            ))));
        }
        ModuleStaticKeyRead::InvalidReducedValue(_) => {
            return Err(AnalysisStatus::Blocked(BlockReason::SuppressedDependency));
        }
        ModuleStaticKeyRead::NotModuleStatic => {}
    }
    if matches!(typed.denotation, Some(SemanticDenotation::StaticApplication(_)))
        || typed.binding_read.is_some_and(|binding| ctx.is_static_binding(binding))
        || typed.expression_id.is_some_and(|id| ctx.checked_callable_static_applications.contains_key(&id))
    {
        return Ok(TupleAtSourceKey::UnavailableStatic);
    }
    let Some(Expr::Symbol(symbol)) = argument.checked_source_expression() else {
        return Ok(TupleAtSourceKey::Runtime);
    };
    if typed.contextual_realization.is_some() {
        return Ok(TupleAtSourceKey::Runtime);
    }
    let spelling = telos_ast::selector::exact_symbol_spelling(&symbol.kind).map_err(|_| {
        let incident = ctx.publish_analysis_incident("admitted Symbol literal has no canonical spelling");
        AnalysisStatus::InternalFailure(incident)
    })?;
    Ok(TupleAtSourceKey::ExactSymbol {
        value: spelling.into(),
        origin: TupleAtKeyOrigin::Literal,
    })
}

/// Form a source inspection attachment at the checked application seam. This
/// neither narrows ordinary return knowledge nor creates a native ABI recipe.
/// Aggregate union-arm and solver-owned evidence are not published here.
pub(crate) fn observe_tuple_at_key(
    ctx: &mut CheckingContext<'_>,
    target: &CallableApplicationTarget,
    premise: &CallPremise,
    argument: ApplicationArgument<'_>,
    typed: &TypedExpression,
    contract: TupleCallableContract,
) -> Result<Option<TupleAtSourceObservation>, AnalysisStatus> {
    let operation = contract.operation();
    let key = match operation {
        crate::core_surface::tuple_calls::CanonicalTupleCallOperation::SafeIntegerLookup
        | crate::core_surface::tuple_calls::CanonicalTupleCallOperation::RaisingIntegerLookup => classify_integer_key(ctx, argument, typed)?,
        crate::core_surface::tuple_calls::CanonicalTupleCallOperation::SafeSymbolLookup
        | crate::core_surface::tuple_calls::CanonicalTupleCallOperation::RaisingSymbolLookup => classify_symbol_key(ctx, argument, typed)?,
        crate::core_surface::tuple_calls::CanonicalTupleCallOperation::RangeSlice => classify_range_key(ctx, argument, typed)?,
    };
    let (Some(call), Some(receiver_expression), Some(key_expression), Some(receiver)) =
        (ctx.current_expression_id(), premise.expression, typed.expression_id, premise.knowledge.ty())
    else {
        return Ok(None);
    };
    let expected_key = match operation {
        crate::core_surface::tuple_calls::CanonicalTupleCallOperation::SafeIntegerLookup
        | crate::core_surface::tuple_calls::CanonicalTupleCallOperation::RaisingIntegerLookup => &ctx.core_ids.int,
        crate::core_surface::tuple_calls::CanonicalTupleCallOperation::SafeSymbolLookup
        | crate::core_surface::tuple_calls::CanonicalTupleCallOperation::RaisingSymbolLookup => &ctx.core_ids.symbol,
        crate::core_surface::tuple_calls::CanonicalTupleCallOperation::RangeSlice => &ctx.core_ids.range,
    };
    if (ctx.current_body_owner.is_none() && ctx.current_callable.is_none() && ctx.current_static_body_owner.is_none())
        || !typed
            .knowledge
            .ty()
            .is_some_and(|ty| matches!(ctx.store.get(ty), TypeData::Nominal { declaration } if declaration == expected_key))
        || typed.contextual_realization.is_some()
        || call.owner != receiver_expression.owner
        || call.owner != key_expression.owner
        || target.specialization.as_ref().is_none_or(|specialization| specialization.receiver != receiver)
        || !typed.publication_dependencies.is_empty()
        // Literal integer indexing of a checked receiver can contribute
        // value evidence to an enclosing inference graph. Its observation
        // stays provisional until that graph accepts its publication owners.
        || (!ctx.sequence_dependencies().is_empty()
            && !(operation == crate::core_surface::tuple_calls::CanonicalTupleCallOperation::RaisingIntegerLookup
                && matches!(&key, TupleAtSourceKey::Exact { origin: TupleAtKeyOrigin::Literal, .. })
                && ctx.phase == crate::checker::context::EvaluationPhase::Runtime
                && ctx.static_iteration_path.is_empty()))
    {
        return Ok(None);
    }
    let evaluate_calculus = matches!(
        &key,
        TupleAtSourceKey::Exact { .. } | TupleAtSourceKey::ExactSymbol { .. } | TupleAtSourceKey::ExactRange { .. } | TupleAtSourceKey::RangeConstant { .. }
    ) || operation == crate::core_surface::tuple_calls::CanonicalTupleCallOperation::RangeSlice;
    let result = if evaluate_calculus {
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
        let result = control.relation(|budget, cancel| {
            let mut control = CalculusControl {
                budget,
                cancel,
                authority: Some(authority),
            };
            match &key {
                TupleAtSourceKey::Exact { value, .. } => {
                    contract
                        .form_integer_result(ctx.store, receiver, &value.to_bigint(), &mut control)
                        .map(|obs| match obs {
                            crate::types::tuple_calculus::Observation::Resolved(r) => {
                                Some(crate::types::tuple_calculus::Observation::Resolved(TupleObservedResult::Lookup(r)))
                            }
                            crate::types::tuple_calculus::Observation::Uninhabited => Some(crate::types::tuple_calculus::Observation::Uninhabited),
                            crate::types::tuple_calculus::Observation::Symbolic => Some(crate::types::tuple_calculus::Observation::Symbolic),
                        })
                }
                TupleAtSourceKey::ExactSymbol { value, .. } => contract.form_symbol_result(ctx.store, receiver, value, &mut control).map(|obs| match obs {
                    crate::types::tuple_calculus::Observation::Resolved(r) => {
                        Some(crate::types::tuple_calculus::Observation::Resolved(TupleObservedResult::Lookup(r)))
                    }
                    crate::types::tuple_calculus::Observation::Uninhabited => Some(crate::types::tuple_calculus::Observation::Uninhabited),
                    crate::types::tuple_calculus::Observation::Symbolic => Some(crate::types::tuple_calculus::Observation::Symbolic),
                }),
                TupleAtSourceKey::ExactRange { .. } | TupleAtSourceKey::RangeConstant { .. } => {
                    let Some(range) = key.integral_range() else {
                        return Ok(None);
                    };
                    contract.form_slice_result(ctx.store, receiver, Some(range), &mut control).map(|obs| match obs {
                        crate::types::tuple_calculus::Observation::Resolved(r) => {
                            Some(crate::types::tuple_calculus::Observation::Resolved(TupleObservedResult::Slice(r)))
                        }
                        crate::types::tuple_calculus::Observation::Uninhabited => Some(crate::types::tuple_calculus::Observation::Uninhabited),
                        crate::types::tuple_calculus::Observation::Symbolic => Some(crate::types::tuple_calculus::Observation::Symbolic),
                    })
                }
                TupleAtSourceKey::Runtime | TupleAtSourceKey::UnavailableStatic
                    if operation == crate::core_surface::tuple_calls::CanonicalTupleCallOperation::RangeSlice =>
                {
                    // Guard against bottom-tail collapse on uninhabited receivers:
                    // `(*: Never, **: Never)` must never yield `Unit` on `(Never,)[r]`.
                    contract.form_slice_result(ctx.store, receiver, None, &mut control).map(|obs| match obs {
                        crate::types::tuple_calculus::Observation::Uninhabited => Some(crate::types::tuple_calculus::Observation::Uninhabited),
                        _ => None,
                    })
                }
                _ => Ok(None),
            }
        });
        use crate::types::projection::ProjectionNormalizationResult as P;
        match result {
            Ok(observation) => observation,
            Err(P::Cancelled) => return Err(AnalysisStatus::Cancelled),
            Err(P::BudgetExceeded(report)) => return Err(AnalysisStatus::BudgetExceeded(report)),
            Err(P::Blocked(reason)) => return Err(AnalysisStatus::Blocked(reason)),
            Err(other) => {
                let incident = ctx.publish_analysis_incident(format!("Tuple lookup observation failed: {other:?}"));
                return Err(AnalysisStatus::InternalFailure(incident));
            }
        }
    } else {
        None
    };
    use crate::types::tuple_calculus::{Observation, Presence};
    if matches!(
        operation,
        crate::core_surface::tuple_calls::CanonicalTupleCallOperation::RaisingIntegerLookup
            | crate::core_surface::tuple_calls::CanonicalTupleCallOperation::RaisingSymbolLookup
    ) && matches!(
        &result,
        Some(Observation::Resolved(TupleObservedResult::Lookup(resolved))) if resolved.presence() == Presence::Impossible
    ) {
        let message = match operation {
            crate::core_surface::tuple_calls::CanonicalTupleCallOperation::RaisingIntegerLookup => {
                "statically known Tuple index is outside the visible Tuple shape"
            }
            crate::core_surface::tuple_calls::CanonicalTupleCallOperation::RaisingSymbolLookup => {
                "statically known Tuple label is absent from the visible labeled lane"
            }
            _ => unreachable!("guarded raising Tuple operation"),
        };
        if let Some(cause) = ctx.emit_diagnostic(crate::diagnostic::SemanticDiagnostic::error_in(
            ctx.current_module.clone(),
            crate::diagnostic::DiagnosticCode::TupleImpossibleLookup,
            message,
            argument.range(),
        )) {
            return Err(AnalysisStatus::Invalid(cause));
        }
        return Ok(None);
    }
    let key_term = match &key {
        TupleAtSourceKey::Dependent(term) => Some(*term),
        TupleAtSourceKey::Exact {
            origin: TupleAtKeyOrigin::StaticTerm(term),
            ..
        } => Some(*term),
        TupleAtSourceKey::Exact { value, .. } => Some(ctx.store.exact_int(value.clone())),
        _ => None,
    };
    let symbolic_result = if let Some(key_term) = key_term
        && (matches!(&key, TupleAtSourceKey::Dependent(_)) || matches!(&result, Some(Observation::Symbolic)))
    {
        let owner = crate::core_surface::universe_declaration(telos_native_meta::UniverseKey::Tuple);
        let selector = crate::types::type_member::TypeMemberSelector::subscript();
        let Some(member) = ctx.resolver.resolve_associated_type_member(&owner, &selector) else {
            let id = crate::types::type_member::TypeMemberDeclarationId::new(owner, selector);
            return Err(AnalysisStatus::Blocked(crate::types::outcome::BlockReason::UnavailableSemanticOwner(Box::new(
                crate::db::QueryKey::TypeMemberDeclaration(id),
            ))));
        };
        let Some(candidate) = contract.form_symbolic_integer_result(ctx.store, receiver, key_term, ctx.declarations, &member) else {
            let incident = ctx.publish_analysis_incident("checked Tuple at symbolic result cannot form canonical At projection");
            return Err(AnalysisStatus::InternalFailure(incident));
        };
        Some(candidate)
    } else {
        None
    };
    Ok(Some(TupleAtSourceObservation {
        evidence_origin: crate::core_surface::tuple_calls::TupleAtEvidenceOrigin::CheckedSource,
        requires_executable_result: false,
        call,
        receiver_expression,
        key_expression,
        contract,
        receiver,
        key,
        key_term,
        result,
        symbolic_result,
    }))
}

/// Normalize the broad declared result for a genuinely runtime Int/Symbol
/// subscript. This is not an exact-key observation or native recipe: the
/// selected direct-value arm already returns an element of the admitted lane.
/// Preserve unresolved static/dependent keys and symbolic receivers.
pub(crate) fn normalize_runtime_tuple_subscript_result(
    ctx: &mut CheckingContext<'_>,
    row: &TupleAtSourceObservation,
) -> Result<Option<crate::types::id::TypeId>, AnalysisStatus> {
    use crate::core_surface::tuple_calls::CanonicalTupleCallOperation as Op;
    use crate::types::tuple_calculus::{self, Observation};
    if !matches!(row.key(), TupleAtSourceKey::Runtime)
        || !matches!(row.contract().operation(), Op::RaisingIntegerLookup | Op::RaisingSymbolLookup)
        || ctx.current_expression_id() != Some(row.call())
    {
        return Ok(None);
    }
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
    let result = control.relation(|budget, cancel| {
        let mut control = CalculusControl {
            budget,
            cancel,
            authority: Some(authority),
        };
        match row.contract().operation() {
            Op::RaisingIntegerLookup => tuple_calculus::element(ctx.store, row.receiver(), &mut control),
            Op::RaisingSymbolLookup => tuple_calculus::labeled_element(ctx.store, row.receiver(), &mut control),
            _ => unreachable!("direct lookup operations checked above"),
        }
    });
    use crate::types::projection::ProjectionNormalizationResult as P;
    match result {
        Ok(Observation::Resolved(ty)) => Ok(Some(ty)),
        Ok(Observation::Uninhabited) => Ok(Some(ctx.store.never())),
        Ok(Observation::Symbolic) => Ok(None),
        Err(P::Cancelled) => Err(AnalysisStatus::Cancelled),
        Err(P::BudgetExceeded(report)) => Err(AnalysisStatus::BudgetExceeded(report)),
        Err(P::Blocked(reason)) => Err(AnalysisStatus::Blocked(reason)),
        Err(other) => {
            let incident = ctx.publish_analysis_incident(format!("runtime Tuple subscript result normalization failed: {other:?}"));
            Err(AnalysisStatus::InternalFailure(incident))
        }
    }
}

/// Aggregate the independently selected, exact canonical lookup observations.
/// The receiver must be the full checked union; a subset or a repeated arm
/// cannot authorize a joined result. No ordinary call is re-checked here.
pub(crate) fn aggregate_tuple_lookup(
    ctx: &mut CheckingContext<'_>,
    premise: &CallPremise,
    rows: &[(crate::types::id::TypeId, std::sync::Arc<TupleAtSourceObservation>)],
) -> Result<Option<TupleAtSourceObservation>, AnalysisStatus> {
    use crate::core_surface::tuple_calls::CanonicalTupleCallOperation as Op;
    use crate::types::tuple_calculus::Observation;
    let Some(receiver) = premise.knowledge.ty() else { return Ok(None) };
    let TypeData::Union(members) = ctx.store.get(receiver) else { return Ok(None) };
    let Some((_, first)) = rows.first() else { return Ok(None) };
    if rows.len() != members.len()
        || rows.iter().map(|(arm, _)| *arm).collect::<std::collections::BTreeSet<_>>() != members.iter().copied().collect()
        || !matches!(
            first.contract().operation(),
            Op::SafeIntegerLookup | Op::SafeSymbolLookup | Op::RaisingIntegerLookup | Op::RaisingSymbolLookup
        )
        || !matches!(first.key(), TupleAtSourceKey::Exact { .. } | TupleAtSourceKey::ExactSymbol { .. })
        || Some(first.receiver_expression()) != premise.expression
        || Some(first.call()) != ctx.current_expression_id()
        || rows.iter().any(|(arm, row)| {
            row.receiver() != *arm
                || row.contract() != first.contract()
                || row.key() != first.key()
                || row.key_term() != first.key_term()
                || row.call() != first.call()
                || row.receiver_expression() != first.receiver_expression()
                || row.key_expression() != first.key_expression()
                || !matches!(
                    row.observed_result(),
                    Some(Observation::Resolved(TupleObservedResult::Lookup(_)) | Observation::Uninhabited)
                )
        })
    {
        return Ok(None);
    }
    let mut aggregate = (**first).clone();
    aggregate.receiver = receiver;
    aggregate.requires_executable_result = false;
    aggregate.result = None;
    aggregate.symbolic_result = None;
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
    let replay = control.relation(|budget, cancel| {
        aggregate.replay_exact(
            ctx.store,
            &mut CalculusControl {
                budget,
                cancel,
                authority: Some(authority),
            },
        )
    });
    use crate::types::projection::ProjectionNormalizationResult as P;
    aggregate.result = match replay {
        Ok(Some(Observation::Resolved(result))) => Some(Observation::Resolved(result)),
        Ok(_) => return Ok(None),
        Err(P::Cancelled) => return Err(AnalysisStatus::Cancelled),
        Err(P::BudgetExceeded(report)) => return Err(AnalysisStatus::BudgetExceeded(report)),
        Err(P::Blocked(reason)) => return Err(AnalysisStatus::Blocked(reason)),
        Err(other) => {
            let incident = ctx.publish_analysis_incident(format!("aggregate Tuple lookup failed: {other:?}"));
            return Err(AnalysisStatus::InternalFailure(incident));
        }
    };
    aggregate.requires_executable_result = crate::core_surface::tuple_calls::mandatory_tuple_at_result(ctx, &aggregate).is_some();
    Ok(Some(aggregate))
}
