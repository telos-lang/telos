//! Typed interception provenance, closed-surface refinement, and nested
//! `invocation.arguments` route narrowing (`MATCH-I18`, `MC-SEL-01..03`).

use telos_ast::ast::Expr;
use telos_common::selector::Selector;

use crate::checker::associated::AssociatedResolutionKind;
use crate::checker::context::CheckingContext;
use crate::checker::coverage::subject::{ArmArgumentsProvenance, CoverageSubject, SelectorSubjectProvenance};
use crate::checker::typed_expr::TypedExpression;
use crate::core_surface::identity::DispatchUniverseIds;
use crate::match_semantics::{
    BranchProofEnvironment, PatternResolution, PatternUsefulness, ResolvedInterceptArm, SelectorBranchRefinement, SelectorRefinementKind,
};
use crate::types::id::{TypeId, TypeParameterId};
use crate::types::parameter::TypeTerm;
use crate::types::row::{EffectiveSurfaceRoute, SurfaceRowData, SurfaceRowTail, pick_surface_fragment};
use crate::types::store::{CallableType, TypeData, TypeStore};

/// Extracts `SelectorSubjectProvenance` for `Site::Sel`, `Arm::Sel`,
/// `invocation.selector`, or `transformation.selector`.
pub(crate) fn extract_selector_provenance(ctx: &mut CheckingContext<'_>, expr: &Expr, typed: &TypedExpression) -> Option<SelectorSubjectProvenance> {
    let dispatch = DispatchUniverseIds::new();

    // Site 1: `Site::Sel` / `Arm::Sel` (`AssociatedResolutionKind::CallKeySelector`)
    if let Some(expr_id) = typed.expression_id
        && let Some(AssociatedResolutionKind::CallKeySelector { parameter, .. }) = ctx.associated_resolutions.get(&expr_id).map(|r| r.kind.clone())
    {
        let subject_term = TypeTerm::Canonical(ctx.store.parameter_form(parameter));
        let evidence = ctx.effective_generic_evidence();
        let call_bound = evidence.conformances().keys().find(|key| {
            (key.trait_ref.declaration == dispatch.call_site
                || key.trait_ref.declaration == dispatch.call
                || key.trait_ref.declaration == dispatch.arm_of
                || key.trait_ref.declaration == dispatch.intercepted)
                && (key.subject == subject_term
                    || evidence.are_equivalent(&key.subject, &subject_term) == crate::generic_evidence::GenericEquivalenceProof::Proven)
        })?;
        let surface = *call_bound.trait_ref.arguments.first()?;
        let exclude_reserved_root = call_bound.trait_ref.declaration == dispatch.intercepted;
        let (site_param, arm_param) = if exclude_reserved_root {
            (None, Some(parameter))
        } else {
            (Some(parameter), None)
        };
        drop(evidence);
        let surface = apply_active_surface_refinements(ctx, surface, site_param, arm_param);
        return Some(SelectorSubjectProvenance {
            surface,
            site_param,
            arm_param,
            invocation_binding: None,
            exclude_reserved_root,
        });
    }

    // Site 2: `invocation.selector` / `transformation.selector`
    if let Expr::GetProperty(get) = expr
        && get.property.name() == Some("selector")
        && let Expr::Var { value, .. } = &get.object
        && let Some(binding) = ctx.lookup_binding_info(value)
        && let Some(recv_ty) = ctx.flow.bindings.get(&binding.id).and_then(|s| s.current.ty())
        && let Some((surface, site_param, arm_param)) = invocation_surface_parts(ctx.store, &dispatch, recv_ty)
    {
        let surface = apply_active_surface_refinements(ctx, surface, site_param, arm_param);
        return Some(SelectorSubjectProvenance {
            surface,
            site_param,
            arm_param,
            invocation_binding: Some(binding.id),
            exclude_reserved_root: true,
        });
    }

    None
}

/// Extracts `ArmArgumentsProvenance` when matching `invocation.arguments`
/// inside a multi-arm `#sel` branch (`MC-SEL-03`).
pub(crate) fn extract_arm_arguments_provenance(ctx: &mut CheckingContext<'_>, expr: &Expr) -> Option<(CoverageSubject, ArmArgumentsProvenance)> {
    let dispatch = DispatchUniverseIds::new();
    let Expr::GetProperty(get) = expr else {
        return None;
    };
    if get.property.name() != Some("arguments") {
        return None;
    }
    let Expr::Var { value, .. } = &get.object else {
        return None;
    };
    let binding = ctx.lookup_binding_info(value)?;
    let recv_ty = ctx.flow.bindings.get(&binding.id).and_then(|s| s.current.ty())?;
    let (_surface, _site_param, arm_param) = invocation_surface_parts(ctx.store, &dispatch, recv_ty)?;
    let arm_param = arm_param?;

    // Find the most recent active exact-selector refinement for this `arm_param`.
    let (surface, selector, resolved_arms) = ctx.active_selector_refinements.iter().rev().find_map(|r| {
        if r.arm_param == Some(arm_param)
            && let SelectorRefinementKind::Exact { selector, resolved_arms, .. } = &r.kind
            && resolved_arms.len() > 1
        {
            Some((r.surface, selector.clone(), resolved_arms.clone()))
        } else {
            None
        }
    })?;

    let arg_types: Vec<TypeId> = resolved_arms.iter().map(|arm| arm.arguments_tuple).collect();
    let union_ty = ctx.store.union(&arg_types);
    let prov = ArmArgumentsProvenance {
        arm_param,
        surface,
        selector,
        candidate_arms: resolved_arms,
    };
    let subject = CoverageSubject::canonical(union_ty).with_arm_arguments_provenance(prov.clone());
    Some((subject, prov))
}

/// Returns `(surface, site_param, arm_param)` for `Invocation<S, Site, Arm>` or
/// `Transformation<S, FA, FR, Site, ExposedArm>`.
pub(crate) fn invocation_surface_parts(
    store: &TypeStore,
    dispatch: &DispatchUniverseIds,
    ty: TypeId,
) -> Option<(TypeId, Option<TypeParameterId>, Option<TypeParameterId>)> {
    let (decl, args) = store.applied_nominal_parts(ty)?;
    if decl == dispatch.invocation && args.len() == 3 {
        let surface = args[0];
        let site_param = match store.get(args[1]) {
            TypeData::Parameter(p) => Some(*p),
            _ => None,
        };
        let arm_param = match store.get(args[2]) {
            TypeData::Parameter(p) => Some(*p),
            _ => None,
        };
        return Some((surface, site_param, arm_param));
    }
    if decl == dispatch.transformation && args.len() == 5 {
        let surface = args[0];
        let site_param = match store.get(args[3]) {
            TypeData::Parameter(p) => Some(*p),
            _ => None,
        };
        let arm_param = match store.get(args[4]) {
            TypeData::Parameter(p) => Some(*p),
            _ => None,
        };
        return Some((surface, site_param, arm_param));
    }
    None
}

fn apply_active_surface_refinements(
    ctx: &CheckingContext<'_>,
    mut surface: TypeId,
    site_param: Option<TypeParameterId>,
    arm_param: Option<TypeParameterId>,
) -> TypeId {
    for r in ctx.active_selector_refinements.iter().rev() {
        let matches = (site_param.is_some() && r.site_param == site_param) || (arm_param.is_some() && r.arm_param == arm_param);
        if matches {
            surface = match &r.kind {
                SelectorRefinementKind::Exact { narrowed_surface, .. } => *narrowed_surface,
                SelectorRefinementKind::Pattern { narrowed_surface, .. } => *narrowed_surface,
            };
            break;
        }
    }
    surface
}

/// Computes the `SelectorBranchRefinement` established by a reachable match arm.
pub(crate) fn resolve_selector_arm_refinement(
    ctx: &mut CheckingContext<'_>,
    subject: &CoverageSubject,
    pattern: &PatternResolution,
) -> Option<SelectorBranchRefinement> {
    let prov = subject.selector_provenance.as_ref()?;
    match pattern {
        PatternResolution::Selector(selector) => Some(resolve_exact_selector_refinement(ctx.store, prov, selector)),
        PatternResolution::SelectorPattern(pat) => Some(resolve_pattern_selector_refinement(ctx.store, prov, pat)),
        PatternResolution::Or(or_pat) => {
            let mut exact_common: Option<Selector> = None;
            let mut first = true;
            for alt in or_pat.alternatives.iter().filter(|a| a.usefulness == PatternUsefulness::Useful) {
                match resolve_selector_arm_refinement(ctx, subject, &alt.pattern) {
                    Some(SelectorBranchRefinement {
                        kind: SelectorRefinementKind::Exact { selector, .. },
                        ..
                    }) => {
                        if first {
                            exact_common = Some(selector);
                            first = false;
                        } else if exact_common.as_ref() != Some(&selector) {
                            exact_common = None;
                        }
                    }
                    _ => {
                        exact_common = None;
                        first = false;
                    }
                }
            }
            exact_common.map(|sel| resolve_exact_selector_refinement(ctx.store, prov, &sel))
        }
        _ => None,
    }
}

fn resolve_exact_selector_refinement(store: &mut TypeStore, prov: &SelectorSubjectProvenance, selector: &Selector) -> SelectorBranchRefinement {
    let mut resolved_arms = Vec::new();
    let mut narrowed_surface = prov.surface;

    if let TypeData::Surface(row_id) = store.get(prov.surface).clone() {
        let row = store.surface_row(row_id).clone();
        match row.effective_route(selector) {
            EffectiveSurfaceRoute::Exact(entry) => {
                for arm in entry.arms.iter() {
                    if let Some(resolved) = callable_to_intercept_arm(store, arm.signature) {
                        resolved_arms.push(resolved);
                    }
                }
                if let Ok(frag) = SurfaceRowData::closed(vec![entry.clone()]) {
                    let frag_id = store.intern_surface_row(frag);
                    narrowed_surface = store.surface_from_row(frag_id);
                }
            }
            EffectiveSurfaceRoute::Declared(rest) => {
                let exact_pat = telos_common::selector::SelectorPattern::exact(selector);
                let exact_domain = telos_common::selector::SelectorDomain::exact(selector.clone());
                for arm in rest.arms.iter() {
                    let specialized_sig = crate::types::row::specialize_declared_rest_domain_arm(store, &rest.domain, &exact_domain, *arm)
                        .map(|a| a.signature)
                        .unwrap_or(arm.signature);
                    if let Some(resolved) = callable_to_intercept_arm(store, specialized_sig) {
                        resolved_arms.push(resolved);
                    }
                }
                if let Some(frag) = pick_surface_fragment(store, &row, &exact_pat) {
                    let frag_id = store.intern_surface_row(frag);
                    narrowed_surface = store.surface_from_row(frag_id);
                }
            }
            EffectiveSurfaceRoute::Absent | EffectiveSurfaceRoute::Unresolved => {}
        }
    }

    SelectorBranchRefinement {
        surface: prov.surface,
        site_param: prov.site_param,
        arm_param: prov.arm_param,
        kind: SelectorRefinementKind::Exact {
            selector: selector.clone(),
            narrowed_surface,
            resolved_arms: resolved_arms.into_boxed_slice(),
        },
    }
}

fn resolve_pattern_selector_refinement(
    store: &mut TypeStore,
    prov: &SelectorSubjectProvenance,
    pattern: &telos_common::selector::SelectorPattern,
) -> SelectorBranchRefinement {
    if let TypeData::Surface(row_id) = store.get(prov.surface).clone() {
        let row = store.surface_row(row_id).clone();
        if let Some(fragment) = pick_surface_fragment(store, &row, pattern) {
            // Single-exact-selector collapse (§4.3): if the narrowed fragment
            // contains a single exact selector and no rest entries, promote to Exact.
            if fragment.tail == SurfaceRowTail::Closed && fragment.rest_entries.is_empty() && fragment.entries.len() == 1 {
                let single_sel = fragment.entries[0].selector.clone();
                return resolve_exact_selector_refinement(store, prov, &single_sel);
            }
            let frag_id = store.intern_surface_row(fragment);
            let narrowed_surface = store.surface_from_row(frag_id);
            return SelectorBranchRefinement {
                surface: prov.surface,
                site_param: prov.site_param,
                arm_param: prov.arm_param,
                kind: SelectorRefinementKind::Pattern {
                    pattern: pattern.clone(),
                    narrowed_surface,
                },
            };
        }
    }
    SelectorBranchRefinement {
        surface: prov.surface,
        site_param: prov.site_param,
        arm_param: prov.arm_param,
        kind: SelectorRefinementKind::Pattern {
            pattern: pattern.clone(),
            narrowed_surface: prov.surface,
        },
    }
}

fn callable_to_intercept_arm(store: &mut TypeStore, signature: TypeId) -> Option<ResolvedInterceptArm> {
    let TypeData::Callable(callable) = store.get(signature).clone() else {
        return None;
    };
    let CallableType { parameters, return_type, .. } = callable;
    let elements = parameters
        .iter()
        .map(|p| crate::types::store::TupleTypeElement {
            label: p.label.clone(),
            ty: p.ty,
        })
        .collect::<Vec<_>>()
        .into_boxed_slice();
    let arguments_tuple = if elements.is_empty() { store.unit() } else { store.tuple(elements) };
    Some(ResolvedInterceptArm {
        arguments_tuple,
        result_type: return_type,
    })
}

/// Computes the branch proof delta for a selector arm (or nested
/// `invocation.arguments` arm in a multi-arm branch).
///
/// Strictly preserves `CALL-NO-ARM-CONFLATION`: only `Arm::Arguments` and
/// `Arm::Result` are reduced from single-arm declared evidence, never `Site::Arguments`.
pub(crate) fn merge_selector_refinement_into_proof(refinement: &SelectorBranchRefinement, proof: &mut BranchProofEnvironment) {
    let mut refs = proof.selector_refinements.to_vec();
    refs.push(refinement.clone());
    proof.selector_refinements = refs.into_boxed_slice();
}

/// Filters candidate arms for a nested `match invocation.arguments` arm
/// (`MC-SEL-03`), returning a narrowed `SelectorBranchRefinement` when one or
/// more arms remain compatible with `pattern`.
pub(crate) fn refine_arm_arguments_pattern(
    ctx: &mut CheckingContext<'_>,
    prov: &ArmArgumentsProvenance,
    pattern: &PatternResolution,
) -> Option<SelectorBranchRefinement> {
    let compatible: Vec<ResolvedInterceptArm> = prov
        .candidate_arms
        .iter()
        .filter(|arm| arm_tuple_compatible_with_pattern(ctx, arm.arguments_tuple, pattern))
        .cloned()
        .collect();
    if compatible.is_empty() {
        return None;
    }
    Some(SelectorBranchRefinement {
        surface: prov.surface,
        site_param: None,
        arm_param: Some(prov.arm_param),
        kind: SelectorRefinementKind::Exact {
            selector: prov.selector.clone(),
            narrowed_surface: prov.surface,
            resolved_arms: compatible.into_boxed_slice(),
        },
    })
}

fn arm_tuple_compatible_with_pattern(ctx: &mut CheckingContext<'_>, tuple_ty: TypeId, pattern: &PatternResolution) -> bool {
    match pattern {
        PatternResolution::Wildcard | PatternResolution::Binding { .. } => true,
        PatternResolution::Or(or_pat) => or_pat
            .alternatives
            .iter()
            .any(|alt| arm_tuple_compatible_with_pattern(ctx, tuple_ty, &alt.pattern)),
        PatternResolution::TypeTest(tt) => {
            let target = match tt.target {
                crate::checker::type_test::CheckedMembershipTarget::StaticType(t) => t,
                crate::checker::type_test::CheckedMembershipTarget::RuntimeBinding { upper_bound, .. } => upper_bound,
            };
            !crate::checker::type_test::prove_disjoint(ctx.store, &ctx.hierarchy, tuple_ty, target)
        }
        PatternResolution::Tuple(pat) => {
            let TypeData::Tuple(tuple) = ctx.store.get(tuple_ty).clone() else {
                return true;
            };
            let pos_types: Vec<TypeId> = tuple.elements.iter().filter(|e| e.label.is_none()).map(|e| e.ty).collect();
            if pat.positional.len() > pos_types.len() && tuple.positional_remainder == crate::types::store::AnonymousTupleRemainder::None {
                return false;
            }
            for (i, entry) in pat.positional.iter().enumerate() {
                if let Some(&elem_ty) = pos_types.get(i)
                    && !arm_tuple_compatible_with_pattern(ctx, elem_ty, &entry.child)
                {
                    return false;
                }
            }
            true
        }
        _ => true,
    }
}

/// Returns the active single-arm `(arguments_tuple, result_type)` for an
/// `Invocation<S, Site, Arm>` receiver inside a narrowed selector arm.
pub(crate) fn active_single_arm_for_invocation(ctx: &CheckingContext<'_>, recv_ty: TypeId) -> Option<ResolvedInterceptArm> {
    let dispatch = DispatchUniverseIds::new();
    let (_surface, _site_param, arm_param) = invocation_surface_parts(ctx.store, &dispatch, recv_ty)?;
    let arm_param = arm_param?;
    ctx.active_selector_refinements.iter().rev().find_map(|r| {
        if r.arm_param == Some(arm_param)
            && let SelectorRefinementKind::Exact { resolved_arms, .. } = &r.kind
            && resolved_arms.len() == 1
        {
            Some(resolved_arms[0].clone())
        } else {
            None
        }
    })
}
