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
use crate::core_surface::tuple_calls::{TupleAtKeyOrigin, TupleAtSourceKey, TupleAtSourceObservation, TupleCallableContract};
use crate::types::denotation::SemanticDenotation;
use crate::types::store::TypeData;
use crate::types::tuple_calculus::{CalculusControl, InhabitanceAuthority};
use telos_ast::ast::{Expr, UnaryOp};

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
            let selector = if matches!(unary.op, UnaryOp::Minus) { "-" } else { "+" };
            let Some(callable) = typed.callable.as_ref() else {
                return Ok(UnavailableStatic);
            };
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
            if !authenticated {
                return Ok(UnavailableStatic);
            }
            (
                &unary.expr,
                matches!(unary.op, UnaryOp::Minus),
                TupleAtKeyOrigin::SignedLiteral(callable.clone()),
            )
        }
        _ => return Ok(Runtime),
    };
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
    Ok(Exact {
        value: crate::scalar::StaticInt::new(if negative { -value } else { value }),
        origin,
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
    let key = classify_integer_key(ctx, argument, typed)?;
    let (Some(call), Some(receiver_expression), Some(key_expression), Some(receiver)) =
        (ctx.current_expression_id(), premise.expression, typed.expression_id, premise.knowledge.ty())
    else {
        return Ok(None);
    };
    if ctx.current_body_owner.is_none() && ctx.current_callable.is_none()
        || !typed.knowledge.ty().is_some_and(|ty| matches!(ctx.store.get(ty), TypeData::Nominal { declaration } if declaration == &ctx.core_ids.int))
        || typed.contextual_realization.is_some()
        || call.owner != receiver_expression.owner
        || call.owner != key_expression.owner
        || target.specialization.as_ref().is_none_or(|specialization| specialization.receiver != receiver)
        || !typed.publication_dependencies.is_empty()
        || !ctx.sequence_dependencies().is_empty()
    {
        return Ok(None);
    }
    let result = if let TupleAtSourceKey::Exact { value, .. } = &key {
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
            contract.form_integer_result(
                ctx.store,
                receiver,
                &value.to_bigint(),
                &mut CalculusControl {
                    budget,
                    cancel,
                    authority: Some(authority),
                },
            )
        });
        use crate::types::projection::ProjectionNormalizationResult as P;
        match result {
            Ok(observation) => Some(observation),
            Err(P::Cancelled) => return Err(AnalysisStatus::Cancelled),
            Err(P::BudgetExceeded(report)) => return Err(AnalysisStatus::BudgetExceeded(report)),
            Err(P::Blocked(reason)) => return Err(AnalysisStatus::Blocked(reason)),
            Err(other) => {
                let incident = ctx.publish_analysis_incident(format!("Tuple at lookup observation failed: {other:?}"));
                return Err(AnalysisStatus::InternalFailure(incident));
            }
        }
    } else {
        None
    };
    use crate::types::tuple_calculus::Observation;
    let key_term = match &key {
        TupleAtSourceKey::Dependent(term) => Some(*term),
        TupleAtSourceKey::Exact { origin: TupleAtKeyOrigin::StaticTerm(term), .. } => Some(*term),
        TupleAtSourceKey::Exact { value, .. } => Some(ctx.store.exact_int(value.clone())),
        _ => None,
    };
    let symbolic_result = if let Some(key_term) = key_term
        && (matches!(&key, TupleAtSourceKey::Dependent(_)) || matches!(&result, Some(Observation::Symbolic))) {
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
