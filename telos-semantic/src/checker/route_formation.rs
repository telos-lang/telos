//! Checker integration of typed route formation and application.
//!
//! Formation groups completed source-callable signatures by dispatch entry and
//! certifies every multi-arm entry through [`crate::routes`]. Application turns
//! one checked send against a route row into either a statically selected arm
//! (checked exactly like an ordinary call to that arm) or a residual runtime
//! selection whose caller-visible result is the union of least-covering arm
//! results.

use std::collections::{BTreeMap, HashMap};
use std::sync::Arc;

use super::context::CheckingContext;
use crate::diagnostic::{DiagnosticCode, SemanticDiagnostic};
use crate::identity::{CallableId, DispatchEntryId};
use crate::routes::{DeclaredRouteSet, RouteCandidate, RouteRelationEnv, RouteSlotPredicate};
use crate::signature::CallableSemanticSignature;
use crate::surface::{DeclarationSurface, MemberVisibility};

/// Builds route candidates for one entry, ordered by source-callable local id.
pub(crate) fn candidates_for(signatures: &[&CallableSemanticSignature]) -> Vec<RouteCandidate> {
    let mut ordered = signatures.to_vec();
    ordered.sort_by_key(|signature| signature.callable.local);
    ordered
        .into_iter()
        .map(|signature| RouteCandidate {
            callable: signature.callable.clone(),
            signature: super::declaration_signature::project_semantic_signature(signature),
            is_final: signature.is_final,
            is_intrinsic: signature.is_intrinsic,
            declared_result: signature.declared_return.is_known()
                && matches!(
                    signature.declared_return.basis,
                    crate::declaration_type::DeclaredTypeBasis::SourceAnnotation
                        | crate::declaration_type::DeclaredTypeBasis::NativeSignature
                        | crate::declaration_type::DeclaredTypeBasis::DeclarationSemantics
                ),
            range: signature.source.as_ref().map(|source| source.range),
        })
        .collect()
}

fn is_dynamic_primary_fallback(signature: &CallableSemanticSignature) -> bool {
    signature.callable.local.is_primary()
        && signature.declared_return.is_dynamic()
        && !signature.parameters.is_empty()
        && signature.parameters.iter().all(|parameter| parameter.declared_type.is_dynamic())
}

/// Applies the same declaration-local route participation rule used during
/// source checking. A Dynamic primary declaration remains the runtime
/// fallback entry but is not itself a typed route arm once typed local arms
/// exist. Artifact recertification must reuse this projection verbatim.
pub(crate) fn routed_signatures_for<'a>(signatures: &'a [&'a CallableSemanticSignature]) -> Vec<&'a CallableSemanticSignature> {
    let has_non_primary = signatures.iter().any(|signature| !signature.callable.local.is_primary());
    signatures
        .iter()
        .copied()
        .filter(|signature| !(has_non_primary && is_dynamic_primary_fallback(signature)))
        .collect()
}

/// Certifies one multi-arm entry and reports formation diagnostics.
///
/// An explicitly Dynamic primary declaration is a dispatch fallback, not a
/// typed route arm, when the same entry has non-primary typed arms. This keeps
/// legacy/open behavior available without weakening typed-arm coherence.
/// Returns the certified route set, or `None` after emitting diagnostics.
pub(crate) fn certify_route_group(
    ctx: &mut CheckingContext<'_>,
    entry: DispatchEntryId,
    signatures: &[&CallableSemanticSignature],
) -> Option<Arc<DeclaredRouteSet>> {
    let routed = routed_signatures_for(signatures);
    if routed.is_empty() {
        return None;
    }
    let candidates = candidates_for(&routed);
    let formed = {
        let mut env = RouteRelationEnv {
            store: ctx.store,
            hierarchy: &ctx.hierarchy,
        };
        if candidates.len() == 1 {
            crate::routes::form_declared_route_contribution(&mut env, entry.clone(), &candidates)
        } else {
            crate::routes::form_declared_route_set(&mut env, entry.clone(), &candidates)
        }
    };
    let mut route = match formed {
        Ok(route) => route,
        Err(errors) => {
            for error in errors {
                let message = crate::routes::describe_formation_error(ctx.store, &entry, &candidates, &error);
                let range = candidates
                    .get(error.primary_candidate())
                    .and_then(|candidate| candidate.range)
                    .or_else(|| candidates.iter().find_map(|candidate| candidate.range))
                    .unwrap_or_default();
                ctx.diagnostics.push(SemanticDiagnostic::error_in(
                    ctx.current_module.clone(),
                    error.diagnostic_code(),
                    message,
                    range,
                ));
            }
            return None;
        }
    };
    // Type-only declarations have no runtime class; reject predicates naming them.
    let mut untestable = None;
    for (index, arm) in route.arms.iter().enumerate() {
        for predicate in arm.predicates.iter() {
            if let RouteSlotPredicate::NominalAncestry { first, rest } = predicate
                && std::iter::once(first).chain(rest.iter()).any(|class| ctx.declaration_is_type_only(class))
            {
                untestable = Some(index);
            }
        }
    }
    if let Some(index) = untestable {
        let arm = &route.arms[index];
        ctx.diagnostics.push(SemanticDiagnostic::error_in(
            ctx.current_module.clone(),
            DiagnosticCode::RouteUntestable,
            format!(
                "typed arm `{}` discriminates on a type-only declaration that has no runtime class",
                entry.selector.encode()
            ),
            arm.provenance.declaration_range.unwrap_or_default(),
        ));
        return None;
    }
    route.arms = route.arms.into_vec().into_boxed_slice();
    Some(Arc::new(route))
}

/// Publishes certified route rows for every multi-arm entry in `signatures`.
///
/// Every arm keeps its own source-callable signature in `signatures`; the
/// surface row for the selector becomes the route-aware entry projection. A
/// rejected entry keeps its primary arm row so checking can continue.
pub(crate) fn publish_declared_route_rows(
    ctx: &mut CheckingContext<'_>,
    surface: &mut DeclarationSurface,
    signatures: &HashMap<CallableId, CallableSemanticSignature>,
    visibility: &HashMap<CallableId, MemberVisibility>,
) -> Vec<Arc<DeclaredRouteSet>> {
    let mut published = Vec::new();
    let mut groups = BTreeMap::<DispatchEntryId, Vec<&CallableSemanticSignature>>::new();
    for signature in signatures.values() {
        groups.entry(signature.callable.entry()).or_default().push(signature);
    }
    for (entry, group) in groups {
        let primary = entry.primary_callable();
        let extends_inherited_route = primary
            .try_declaration_owner()
            .and_then(|owner| crate::types::relation::TypeHierarchy::superclass(&ctx.hierarchy, owner).cloned())
            .is_some_and(|parent| ctx.dispatch.get().effective_route(&parent, entry.side, &entry.selector).is_some());
        if group.len() < 2 && !extends_inherited_route {
            continue;
        }
        let primary_visibility = visibility.get(&primary).copied().unwrap_or_default();
        if group
            .iter()
            .any(|signature| visibility.get(&signature.callable).copied().unwrap_or_default() != primary_visibility)
        {
            let range = group
                .iter()
                .find(|signature| !signature.callable.local.is_primary())
                .and_then(|signature| signature.source.as_ref().map(|source| source.range))
                .unwrap_or_default();
            ctx.diagnostics.push(SemanticDiagnostic::error_in(
                ctx.current_module.clone(),
                DiagnosticCode::RouteMalformed,
                format!("every typed arm of `{}` must have the same visibility", entry.selector.encode()),
                range,
            ));
            if let Some(signature) = signatures.get(&primary) {
                surface.add_callable_with_visibility(
                    entry.side,
                    super::declaration_signature::project_semantic_signature(signature),
                    primary_visibility,
                );
            }
            continue;
        }
        match certify_route_group(ctx, entry.clone(), &group) {
            Some(route) => {
                let row = crate::routes::route_entry_signature(ctx.store, &route);
                surface.add_callable_with_visibility(entry.side, row, primary_visibility);
                published.push(route);
            }
            None => {
                if let Some(signature) = signatures.get(&primary) {
                    surface.add_callable_with_visibility(
                        entry.side,
                        super::declaration_signature::project_semantic_signature(signature),
                        primary_visibility,
                    );
                }
            }
        }
    }
    published
}

/// Certifies every multi-arm module-function entry among `signatures` and
/// reports formation diagnostics into the context.
pub(crate) fn report_module_function_routes(
    ctx: &mut CheckingContext<'_>,
    signatures: &[CallableSemanticSignature],
) -> BTreeMap<DispatchEntryId, Arc<DeclaredRouteSet>> {
    let mut groups = BTreeMap::<DispatchEntryId, Vec<&CallableSemanticSignature>>::new();
    for signature in signatures {
        groups.entry(signature.callable.entry()).or_default().push(signature);
    }
    let mut certified = BTreeMap::new();
    for (entry, group) in groups {
        if group.len() < 2 {
            continue;
        }
        let route = certify_route_group(ctx, entry.clone(), &group);
        if let Some(route) = &route {
            certified.insert(entry.clone(), Arc::clone(route));
        }
        ctx.module_routes.insert(entry, route);
    }
    certified
}
