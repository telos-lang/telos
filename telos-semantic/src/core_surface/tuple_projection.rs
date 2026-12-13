//! Reacquire structural Tuple proofs from the active semantic prefix.
use crate::checker::AssociatedResolutionKind;
use crate::dispatch::ResolvedDispatchResult;
use crate::identity::DispatchSide;
use crate::types::outcome::{CancellationToken, QueryBudget};
use crate::types::tuple_calculus::{CalculusControl, InhabitanceAuthority, LookupKey, Observation, Presence, lookup};
use telos_ast::ast::PropertyKey;
use telos_common::selector::Selector;

pub fn validate_projection_prefix(
    local: &crate::SemanticSnapshot,
    prefix: &crate::SemanticSnapshot,
    budget: &mut QueryBudget,
    cancel: &CancellationToken,
) -> Result<(), String> {
    if !local.executable_analyses().any(|(_, analysis)| {
        analysis
            .associated_resolutions
            .iter()
            .any(|(_, row)| matches!(row.kind, AssociatedResolutionKind::TupleProjection { .. }))
    }) {
        return Ok(());
    }
    if local.store.id() != prefix.store.id() {
        return Err("Tuple projection uses a different type-store lineage".into());
    }
    let mut store = (*prefix.store).clone();
    let observe = |_: &crate::identity::DeclarationId, _: bool| {};
    let authority = InhabitanceAuthority {
        declarations: &prefix.declarations,
        hierarchy: prefix.hierarchy.as_ref(),
        enums: Some(&prefix.enum_semantics),
        data: Some(&prefix.data_semantics),
        observe: &observe,
        observe_missing: None,
    };
    let mut control = CalculusControl {
        budget,
        cancel,
        authority: Some(authority),
    };
    let tuple = super::universe_declaration(telos_native_meta::UniverseKey::Tuple);
    for (_, analysis) in local.executable_analyses() {
        for (id, resolution) in analysis.associated_resolutions.iter() {
            let AssociatedResolutionKind::TupleProjection {
                receiver,
                key,
                slot,
                value_type,
            } = &resolution.kind
            else {
                continue;
            };
            let read = analysis.expressions.get(id).ok_or("missing Tuple projection site")?;
            let operand = analysis.expressions.get(receiver).ok_or("missing Tuple projection operand")?;
            if id.owner != receiver.owner || resolution.lookup_owner != tuple || resolution.family.is_some()
                || operand.knowledge.ty() != Some(resolution.owner_form) || read.knowledge.ty() != Some(*value_type)
                // Projection preserves the receiver's contract status. An
                // annotated parameter does not become established by a read.
                || !operand.status.is_ready() || !read.status.is_ready()
                || operand.causal_invalidity != crate::checker::causal::CausalInvalidity::Clean
                || read.causal_invalidity != crate::checker::causal::CausalInvalidity::Clean
                || operand.knowledge.status() != read.knowledge.status()
                || read.knowledge.origin() != Some(crate::types::evidence::EvidenceOrigin::ContextualDerivation)
                || read.callable.is_some() || read.range.start > operand.range.start || read.range.end <= operand.range.end
            {
                return Err("Tuple projection is inconsistent with its checked expressions".into());
            }
            let integer;
            let key = match key {
                PropertyKey::Ordinal(digits) => {
                    let index = digits.parse::<u32>().map_err(|_| "invalid Tuple ordinal")?;
                    if index.to_string() != *digits {
                        return Err("noncanonical Tuple ordinal".into());
                    }
                    integer = num_bigint::BigInt::from(index);
                    LookupKey::Integer(&integer)
                }
                PropertyKey::Named(name) => {
                    let selector = Selector::getter(name).map_err(|_| "invalid Tuple getter")?;
                    let side = DispatchSide::Instance;
                    let ResolvedDispatchResult::Missing { visited_owners } =
                        prefix.dispatch.resolve_dispatch_with_trace(prefix.hierarchy.as_ref(), &tuple, side, &selector)
                    else {
                        return Err("Tuple behavior shadows imported projection".into());
                    };
                    if visited_owners.first() != Some(&tuple)
                        || visited_owners.iter().any(|owner| {
                            prefix.dispatch.get_surface(owner).is_none()
                                || prefix
                                    .dispatch
                                    .get_conditional_members(&crate::impls::InherentImplTarget::Declaration(owner.clone()))
                                    .is_some_and(|members| members.get_member(side, &selector).is_some())
                        })
                    {
                        return Err("Tuple getter miss could not be authenticated".into());
                    }
                    LookupKey::Symbol(name)
                }
            };
            let result =
                lookup(&mut store, resolution.owner_form, key, &mut control).map_err(|reason| format!("Tuple projection replay failed: {reason:?}"))?;
            if !matches!(result, Observation::Resolved(facts)
                if facts.presence == Presence::Guaranteed && facts.slot == Some(*slot) && facts.payload == *value_type)
            {
                return Err("Tuple projection disagrees with current shape calculus".into());
            }
        }
    }
    Ok(())
}
