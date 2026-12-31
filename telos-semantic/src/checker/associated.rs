//! Associated resolution and family application models (Part 3).

use crate::associated::{AssociatedFamilyKind, AssociatedMemberId};
use crate::checker::analysis_map::AnalysisMap;
use crate::checker::context::CheckingContext;
use crate::checker::expected::ExpectedType;
use crate::checker::inference::{ConstraintOrigin, InferenceCoordinator, InferenceOutcome, InferenceRelation, InferenceTerm};
use crate::checker::typed_expr::TypedExpression;
use crate::diagnostic::{DiagnosticCode, SemanticDiagnostic};
use crate::identity::{AssociatedFamilyId, DeclarationId, DispatchSide, ExpressionId, InvocationTargetId};
use crate::types::denotation::SemanticDenotation;
use crate::types::environment::TypeView;
use crate::types::family::FamilyOperationShape;
use crate::types::id::{KindId, TypeId};
use crate::types::parameter::TypeParameterOwner;
use crate::types::row::{SurfaceRouteArm, SurfaceRowData, SurfaceRowEntry};
use crate::types::store::{CallableParameterType, CallableType, TypeData, TypeStore};
use std::collections::{BTreeMap, HashSet};
use telos_common::range::SourceRange;
use telos_common::selector::{Selector, SelectorBase, SelectorKind, SelectorPattern, SelectorSlot};

/// A specialized member belonging to an associated family or lookup outcome.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SpecializedAssociatedMember {
    pub member: AssociatedMemberId,
    pub operation: FamilyOperationShape,
    pub value_type: TypeId,
    pub target: Option<InvocationTargetId>,
}

/// Resolved semantic outcome for an associated lookup or direct invocation expression.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct AssociatedResolution {
    pub owner_form: TypeId,
    pub lookup_owner: DeclarationId,
    /// `Some` only when lookup won in the declaration-owned associated
    /// namespace. Ordinary `::` behavior has no associated-family identity.
    pub family: Option<AssociatedFamilyId>,
    pub kind: AssociatedResolutionKind,
}

/// Specific variant of an associated resolution.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum AssociatedResolutionKind {
    ExactValue {
        member: AssociatedMemberId,
        value_type: TypeId,
    },
    /// Owner-authorized immutable read of an exact case's logical slot.
    /// This is not an associated callable or a generated getter.
    VariantSlotRead {
        field: crate::identity::VariantFieldId,
        value_type: TypeId,
    },
    /// One guaranteed, lane-relative structural Tuple read. The receiver and
    /// source key are site evidence, separate from the canonical slot.
    TupleProjection {
        receiver: crate::identity::ExpressionId,
        key: telos_ast::ast::PropertyKey,
        slot: crate::types::tuple_calculus::Slot,
        value_type: TypeId,
    },
    /// A value field contributed by an exact nominal data expansion. Unlike a
    /// declared component, this has only specialization-local logical-slot
    /// identity and must not be assigned a `DataComponentId`.
    DataExpansionField {
        logical_index: u32,
        value_type: TypeId,
    },
    ExactCallable {
        member: AssociatedMemberId,
        target: InvocationTargetId,
        callable_type: TypeId,
    },
    Family {
        family_type: TypeId,
        members: Box<[SpecializedAssociatedMember]>,
    },
    StaticInvoke {
        member: AssociatedMemberId,
        target: InvocationTargetId,
        result_type: TypeId,
        argument_mapping: Option<Box<[u32]>>,
    },
    StaticDomain {
        member: AssociatedMemberId,
        domain: crate::types::id::StaticDomainId,
    },
    /// `P::Sel` for a type parameter `P |= Call<S>` (or `Intercepted<S>`): the
    /// exact selector of the ground call key bound to `P` at runtime
    /// (INT-REIFIED, CALL-SELECTOR-EXACT). The value has type `Selector`.
    CallKeySelector {
        parameter: crate::types::id::TypeParameterId,
        value_type: TypeId,
    },
    StaticTerm {
        domain: crate::types::id::StaticDomainId,
        case: crate::identity::StaticCaseId,
        term: TypeId,
    },
    DynamicInvoke {
        candidates: Box<[SpecializedAssociatedMember]>,
        result_type: Option<TypeId>,
    },
}

/// Semantic resolution product for a prefix-`&` callable reference.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CallableReferenceResolution {
    /// The bound behavioral or declaration-associated reference result.
    pub kind: CallableReferenceResolutionKind,
}

/// The semantic ownership split for callable references.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum CallableReferenceResolutionKind {
    /// A behavioral family bound to the reference receiver.
    BoundFamily {
        family_type: TypeId,
        spec: BehavioralFamilySpec,
        members: Box<[BoundBehavioralMember]>,
    },
    /// A live instance family acquired from a type/surface without capturing a
    /// receiver. `receiver_type` is the contravariant bind contract and
    /// `protocol_type` is the covariant selector fragment exposed by `P` in
    /// `UnboundFamily<S, P>`.
    UnboundFamily {
        receiver_type: TypeId,
        protocol_type: TypeId,
        /// Present only when acquisition occurred under a proven contextual
        /// callable conversion. This is authority for the runtime call gateway,
        /// not a change to the nominal `UnboundFamily` class.
        callable_type: Option<TypeId>,
        spec: BehavioralFamilySpec,
        members: Box<[BoundBehavioralMember]>,
    },
    /// An associated lookup result. The nested resolution is restricted to
    /// associated `ExactCallable` or `Family` outcomes by the checker.
    Associated(Box<AssociatedResolution>),
}

/// Source-independent selector specification for an ordinary bound family.
#[derive(Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub enum BehavioralFamilySpec {
    Exact(Selector),
    Pattern(SelectorPattern),
}

impl BehavioralFamilySpec {
    pub(crate) fn clone_with_allocation_budget(
        &self,
        allocations: &mut telos_type_meta::allocation::AllocationBudget,
    ) -> Result<Self, telos_type_meta::allocation::AllocationError> {
        Ok(match self {
            Self::Exact(selector) => Self::Exact(crate::traits::clone_selector_with_allocation_budget(selector, allocations)?),
            Self::Pattern(pattern) => Self::Pattern(crate::traits::clone_selector_pattern_with_allocation_budget(pattern, allocations)?),
        })
    }
}

/// One statically known ordinary behavior candidate retained by a bound
/// family. Runtime still dispatches on the captured receiver.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct BoundBehavioralMember {
    pub operation: FamilyOperationShape,
    pub member_kind: crate::types::family::FamilyMemberTypeKind,
    pub target: InvocationTargetId,
    pub callable_type: TypeId,
    /// Conditional selection evidence returned by canonical dispatch. Runtime
    /// lowering may carry this evidence, but never recomputes applicability.
    pub conditional: Option<crate::dispatch::ConditionalDispatchSelection>,
    /// Proof-bearing selected-call authority published by canonical dispatch.
    pub conditional_capability: Option<crate::dispatch::ConditionalSelectedCallCapability>,
    /// Per-member trait dispatch evidence when this bound member is supplied by
    /// a trait conformance, generic assumption, abstract `Self` requirement, or
    /// existential carrier.
    pub trait_dispatch: Option<crate::trait_dispatch::TraitDispatchSite>,
}

/// Canonical semantic product of one behavioral Family acquisition.
///
/// The product keeps the selector-keyed fragment beside the retained routes so
/// consumers do not independently reconstruct type authority from the legacy
/// structural Family representation. The legacy type remains only as a
/// compatibility fallback while generic/rest/multi-arm producers migrate.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct BehavioralFamilyAcquisition {
    pub lookup_owner: Option<DeclarationId>,
    pub receiver_type: TypeId,
    pub receiver_application: Option<TypeId>,
    pub side: DispatchSide,
    pub specification: BehavioralFamilySpec,
    pub fragment: TypeId,
    pub legacy_family_type: TypeId,
    pub members: Box<[BoundBehavioralMember]>,
}

/// Semantic resolution product for an ordinary invocation on a first-class family value.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct FamilyApplicationResolution {
    pub family_type: TypeId,
    pub kind: FamilyApplicationKind,
    /// Exact selector proved for this activation when its structural shape is
    /// statically known. Legacy/dynamic-shape applications may leave it absent.
    /// This must not be reconstructed from a captured receiver.
    pub selector: Option<Selector>,
    pub selection: FamilyApplicationSelection,
}

/// Identifies the runtime representation expected by a family application.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum FamilyApplicationKind {
    Associated,
    Behavioral,
}

/// Specific member selection for an ordinary family-value invocation.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum FamilyApplicationSelection {
    Static {
        operation: FamilyOperationShape,
        target: Option<InvocationTargetId>,
        callable_type: TypeId,
        result_type: TypeId,
    },
    Dynamic {
        candidates: Box<[FamilyApplicationCandidate]>,
        result_type: Option<TypeId>,
    },
}

/// Candidate operation/member for deferred/dynamic shape selection on a family value.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct FamilyApplicationCandidate {
    pub operation: FamilyOperationShape,
    pub target: Option<InvocationTargetId>,
    pub callable_type: TypeId,
}

/// Body-local index of associated syntax resolutions.
pub type AssociatedResolutionIndex = AnalysisMap<ExpressionId, AssociatedResolution>;

/// Body-local index of prefix-`&` callable-reference resolutions.
pub type CallableReferenceResolutionIndex = AnalysisMap<ExpressionId, CallableReferenceResolution>;

/// Body-local index of ordinary family value application resolutions.
pub type FamilyApplicationResolutionIndex = AnalysisMap<ExpressionId, FamilyApplicationResolution>;

/// Failure after a diagnostic has been emitted for an associated lookup.
/// Keeping this as a concrete error preserves the fail-closed API without
/// returning a unit error that loses the semantic failure category.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct AssociatedResolutionError;

/// Normalized resolution of an associated owner type form.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct AssociatedOwnerResolution {
    pub owner_form: TypeId,
    pub lookup_owner: DeclarationId,
    pub supplied_arguments: Vec<crate::types::store::StaticArgument>,
    pub residual_kind: KindId,
}

/// A statically resolved effective associated family.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct EffectiveAssociatedFamily {
    pub id: AssociatedFamilyId,
    pub lookup_owner: DeclarationId,
    pub kind: AssociatedFamilyKind,
    pub members: Vec<AssociatedMemberId>,
}

/// Resolves an associated owner expression, validating its type-form denotation
/// and recovering its root declaration, supplied arguments, and residual kind.
pub fn resolve_associated_owner(
    ctx: &mut CheckingContext<'_>,
    typed_owner: &TypedExpression,
    range: SourceRange,
) -> Result<AssociatedOwnerResolution, AssociatedResolutionError> {
    let Some(SemanticDenotation::TypeForm(owner_form)) = typed_owner.denotation.clone() else {
        ctx.emit_diagnostic(SemanticDiagnostic::error_in(
            ctx.current_module.clone(),
            DiagnosticCode::AssociatedOwnerNotTypeForm,
            "associated lookup receiver is not a type form",
            range,
        ));
        return Err(AssociatedResolutionError);
    };

    let Some((lookup_owner, supplied_arguments)) = ctx.store.applied_nominal_static_parts(owner_form) else {
        ctx.emit_diagnostic(SemanticDiagnostic::error_in(
            ctx.current_module.clone(),
            DiagnosticCode::AssociatedOwnerNotDeclarationBacked,
            "associated lookup owner is not a declaration-backed type form",
            range,
        ));
        return Err(AssociatedResolutionError);
    };

    let residual_kind = ctx.store.kind_of(owner_form);
    Ok(AssociatedOwnerResolution {
        owner_form,
        lookup_owner,
        supplied_arguments,
        residual_kind,
    })
}

/// Resolves the effective associated family for a given base from the lookup owner.
pub fn resolve_effective_associated_family(
    ctx: &mut CheckingContext<'_>,
    owner: &AssociatedOwnerResolution,
    base: &SelectorBase,
    range: SourceRange,
) -> Result<EffectiveAssociatedFamily, AssociatedResolutionError> {
    if let Some(surface) = ctx.associated_surface(&owner.lookup_owner) {
        if let Some(family) = surface.families.get(base) {
            return Ok(EffectiveAssociatedFamily {
                id: family.id.clone(),
                lookup_owner: owner.lookup_owner.clone(),
                kind: family.kind,
                members: family.members.to_vec(),
            });
        }
    }

    let base_str = match base {
        SelectorBase::Named(name) => name.as_str(),
        SelectorBase::Subscript => "[]",
    };
    ctx.emit_diagnostic(SemanticDiagnostic::error_in(
        ctx.current_module.clone(),
        DiagnosticCode::AssociatedFamilyMissing,
        format!("no associated family for base `{}` on `{}`", base_str, owner.lookup_owner.name),
        range,
    ));
    Err(AssociatedResolutionError)
}

/// Resolves an ordinary receiver-bound callable family without consulting the
/// declaration-owned associated namespace. Candidate discovery is static, but
/// each target remains a behavioral selector dispatched against the captured
/// receiver at runtime.
pub fn resolve_bound_behavioral_family(
    ctx: &mut CheckingContext<'_>,
    receiver_type: TypeId,
    receiver_form: Option<TypeId>,
    lookup: crate::dispatch::DispatchLookup,
    spec: BehavioralFamilySpec,
    range: SourceRange,
) -> Result<BehavioralFamilyAcquisition, AssociatedResolutionError> {
    let mut owner = ctx.dispatch_owner_for_lookup(receiver_type, lookup.clone());
    let side = receiver_form.map_or(DispatchSide::Instance, |_| DispatchSide::Class);
    let conformance_receiver = receiver_form.unwrap_or(receiver_type);
    let is_normal = matches!(&lookup, crate::dispatch::DispatchLookup::Normal);
    let is_assumed_param = is_normal && matches!(ctx.store.get(conformance_receiver), TypeData::Parameter(_));
    let is_static_app_class = is_normal && receiver_form.is_some() && matches!(ctx.store.get(conformance_receiver), TypeData::StaticApplication { .. });
    let is_abstract_self = is_normal && receiver_form.is_none() && ctx.trait_surface.is_some() && matches!(ctx.store.get(receiver_type), TypeData::SelfType(_));
    let is_existential = is_normal && receiver_form.is_none() && matches!(ctx.store.get(receiver_type), TypeData::Existential { .. });
    let trait_surface_receiver = is_assumed_param || is_static_app_class || is_abstract_self || is_existential;

    if owner.is_none() && !trait_surface_receiver {
        ctx.emit_diagnostic(SemanticDiagnostic::error_in(
            ctx.current_module.clone(),
            DiagnosticCode::AssociatedOwnerUnresolved,
            "bound `&` receiver has no dispatch owner",
            range,
        ));
        return Err(AssociatedResolutionError);
    };

    let mut members = Vec::new();
    let mut seen = HashSet::new();

    match &spec {
        BehavioralFamilySpec::Exact(selector) => {
            let resolution = ctx.resolve_dispatch_target_with_specialization(receiver_type, receiver_form, side, selector, lookup);
            if matches!(resolution, crate::dispatch::ResolvedDispatchResult::Missing { .. }) {
                ctx.emit_diagnostic(SemanticDiagnostic::error_in(
                    ctx.current_module.clone(),
                    DiagnosticCode::AssociatedMemberMissing,
                    format!("cannot acquire exact Family for missing selector `{}`", selector.encode()),
                    range,
                ));
                return Err(AssociatedResolutionError);
            }
            if owner.is_none() && !matches!(&resolution, crate::dispatch::ResolvedDispatchResult::Found(_)) {
                ctx.emit_diagnostic(SemanticDiagnostic::error_in(
                    ctx.current_module.clone(),
                    DiagnosticCode::TraitDispatchAmbiguous,
                    "cannot acquire a generic Family without one proven requirement selection",
                    range,
                ));
                return Err(AssociatedResolutionError);
            }
            if let crate::dispatch::ResolvedDispatchResult::Found(resolved) = resolution {
                if owner.is_none() {
                    match &resolved.trait_dispatch {
                        Some(crate::trait_dispatch::TraitDispatchSite::Assumed(selection)) => {
                            owner = Some((selection.requirement.owner.clone(), selection.requirement.side));
                        }
                        Some(crate::trait_dispatch::TraitDispatchSite::HeaderAssumed { coordinate, .. }) => {
                            owner = Some((coordinate.requirement.owner.clone(), coordinate.requirement.side));
                        }
                        Some(crate::trait_dispatch::TraitDispatchSite::AbstractRequirement { requirement }) => {
                            owner = Some((requirement.owner.clone(), requirement.side));
                        }
                        Some(crate::trait_dispatch::TraitDispatchSite::Existential(selection)) => {
                            owner = Some((selection.requirement.owner.clone(), selection.requirement.side));
                        }
                        Some(crate::trait_dispatch::TraitDispatchSite::Evidenced(selection)) => {
                            owner = Some((selection.requirement.owner.clone(), selection.requirement.side));
                        }
                        None if is_assumed_param && side == DispatchSide::Instance => {
                            // Resolved through a unique nominal subtype bound `T <: Nominal`.
                        }
                        None => {
                            ctx.emit_diagnostic(SemanticDiagnostic::error_in(
                                ctx.current_module.clone(),
                                DiagnosticCode::AssociatedOwnerUnresolved,
                                "bound generic Family requires selected conformance evidence",
                                range,
                            ));
                            return Err(AssociatedResolutionError);
                        }
                    }
                }
                if resolved.access_denied {
                    ctx.emit_diagnostic(SemanticDiagnostic::error_in(
                        ctx.current_module.clone(),
                        DiagnosticCode::MemberInaccessible,
                        format!("cannot acquire inaccessible Family operation `{}`", selector.encode()),
                        range,
                    ));
                    return Err(AssociatedResolutionError);
                }
                if let Some(callable_type) = exact_callable_type_from_signature(ctx, &resolved.signature, selector) {
                    let member_kind = if selector.kind == SelectorKind::Getter {
                        crate::types::family::FamilyMemberTypeKind::Value
                    } else {
                        crate::types::family::FamilyMemberTypeKind::Callable
                    };
                    members.push(BoundBehavioralMember {
                        operation: FamilyOperationShape::new(selector.kind, selector.slots.clone()),
                        member_kind,
                        target: InvocationTargetId::Behavioral(resolved.callable),
                        callable_type,
                        conditional: resolved.conditional.clone(),
                        conditional_capability: resolved.conditional_capability.clone(),
                        trait_dispatch: resolved.trait_dispatch.clone(),
                    });
                } else if resolved.signature.parameters.iter().any(|parameter| parameter.is_rest()) {
                    // An empty checked inventory is not a certificate for an
                    // exact rest acquisition. Lowering could otherwise emit
                    // MakeFamily and rediscover the unprojected declaration.
                    ctx.emit_diagnostic(SemanticDiagnostic::error_in(
                        ctx.current_module.clone(),
                        DiagnosticCode::AssociatedFamilyTypeInvalid,
                        format!("cannot certify the rest contract for exact Family selector `{}`", selector.encode()),
                        range,
                    ));
                    return Err(AssociatedResolutionError);
                }
            }
        }
        BehavioralFamilySpec::Pattern(pattern) => {
            let base = &pattern.base;
            let selector_kind_matches = |selector: &Selector| match base {
                telos_common::selector::SelectorBasePattern::Named(_) => {
                    matches!(selector.kind, SelectorKind::Getter | SelectorKind::Setter | SelectorKind::Method)
                }
                telos_common::selector::SelectorBasePattern::Subscript => {
                    matches!(selector.kind, SelectorKind::SubscriptGet | SelectorKind::SubscriptSet)
                }
                telos_common::selector::SelectorBasePattern::Any => true,
            };
            let mut selectors = Vec::new();
            if let Some((lookup_owner, owner_side)) = owner.as_ref() {
                let owner_side = *owner_side;
                if let TypeData::ExactCase { variant, .. } = ctx.store.get(conformance_receiver) {
                    let variant = ctx.store.variant_identity(*variant).clone();
                    if let Some(conditional) = ctx
                        .dispatch_ref()
                        .get_conditional_members(&crate::impls::InherentImplTarget::ExactEnumCase(variant))
                    {
                        selectors.extend(
                            conditional
                                .members
                                .iter()
                                .filter(|member| member.callable.side == owner_side && base.matches(&member.callable.selector.base))
                                .map(|member| member.callable.selector.clone()),
                        );
                    }
                }
                for owner in ctx.dispatch_ref().dispatch_owners(ctx.hierarchy.inner(), lookup_owner, owner_side) {
                    if let Some(surface) = ctx.get_surface(&owner.declaration) {
                        selectors.extend(
                            surface
                                .surface(owner.side)
                                .callable_signatures
                                .keys()
                                .filter(|selector| base.matches(&selector.base) && selector_kind_matches(selector))
                                .cloned(),
                        );
                    }
                    if let Some(conditional) = ctx
                        .dispatch_ref()
                        .get_conditional_members(&crate::impls::InherentImplTarget::Declaration(owner.declaration.clone()))
                    {
                        selectors.extend(
                            conditional
                                .members
                                .iter()
                                .filter(|member| member.callable.side == owner.side && base.matches(&member.callable.selector.base))
                                .map(|member| member.callable.selector.clone()),
                        );
                    }
                }
                if let Some(view) = ctx.conformance_semantics
                    && let Some(target_family) = crate::trait_dispatch::target_family_for_receiver(ctx.store, conformance_receiver)
                {
                    selectors.extend(
                        view.trait_dispatch
                            .buckets()
                            .keys()
                            .filter(|key| key.target_family == target_family && key.side == owner_side && base.matches(&key.selector.base))
                            .map(|key| key.selector.clone()),
                    );
                }
            }
            if is_assumed_param || is_static_app_class {
                let matching_traits: Vec<DeclarationId> = ctx
                    .generic_evidence
                    .conformances()
                    .keys()
                    .filter(|key| match &key.subject {
                        crate::types::parameter::TypeTerm::Canonical(ty) => *ty == conformance_receiver,
                        crate::types::parameter::TypeTerm::SelfType(st) => {
                            matches!(ctx.store.get(conformance_receiver), TypeData::SelfType(term) if term == st)
                        }
                        crate::types::parameter::TypeTerm::Infer(_) => false,
                    })
                    .map(|key| key.trait_ref.declaration.clone())
                    .collect();
                for trait_decl in matching_traits {
                    let surface = ctx
                        .conformance_semantics
                        .and_then(|view| view.trait_surfaces.get(&trait_decl).map(|s| s.as_ref()))
                        .or_else(|| ctx.trait_surface.filter(|s| s.declaration == trait_decl));
                    if let Some(surface) = surface {
                        selectors.extend(
                            surface
                                .members
                                .values()
                                .filter(|member| {
                                    member.requirement.side == side
                                        && base.matches(&member.requirement.selector.base)
                                        && selector_kind_matches(&member.requirement.selector)
                                })
                                .map(|member| member.requirement.selector.clone()),
                        );
                    }
                }
                if is_assumed_param && side == DispatchSide::Instance {
                    use crate::types::parameter::{GenericConstraint, TypeTerm};
                    let mut bounds = ctx
                        .effective_generic_evidence()
                        .constraints()
                        .iter()
                        .filter_map(|constraint| match constraint {
                            GenericConstraint::Subtype {
                                lower: TypeTerm::Canonical(lower),
                                upper: TypeTerm::Canonical(upper),
                            } if *lower == receiver_type => ctx.store.nominal_origin_declaration(*upper).cloned(),
                            _ => None,
                        })
                        .collect::<Vec<_>>();
                    bounds.sort();
                    bounds.dedup();
                    if let [bound_decl] = bounds.as_slice() {
                        for owner in ctx.dispatch_ref().dispatch_owners(ctx.hierarchy.inner(), bound_decl, DispatchSide::Instance) {
                            if let Some(surface) = ctx.get_surface(&owner.declaration) {
                                selectors.extend(
                                    surface
                                        .surface(owner.side)
                                        .callable_signatures
                                        .keys()
                                        .filter(|selector| base.matches(&selector.base) && selector_kind_matches(selector))
                                        .cloned(),
                                );
                            }
                        }
                    }
                }
            }
            if is_abstract_self {
                if let Some(surface) = ctx.trait_surface {
                    selectors.extend(
                        surface
                            .members
                            .values()
                            .filter(|member| {
                                member.requirement.side == DispatchSide::Instance
                                    && base.matches(&member.requirement.selector.base)
                                    && selector_kind_matches(&member.requirement.selector)
                            })
                            .map(|member| member.requirement.selector.clone()),
                    );
                }
            }
            if is_existential {
                if let TypeData::Existential { trait_ref, .. } = ctx.store.get(receiver_type) {
                    let trait_decl = trait_ref.declaration.clone();
                    let surface = ctx
                        .conformance_semantics
                        .and_then(|view| view.trait_surfaces.get(&trait_decl).map(|s| s.as_ref()))
                        .or_else(|| ctx.trait_surface.filter(|s| s.declaration == trait_decl));
                    if let Some(surface) = surface {
                        selectors.extend(
                            surface
                                .members
                                .values()
                                .filter(|member| {
                                    member.requirement.side == DispatchSide::Instance
                                        && base.matches(&member.requirement.selector.base)
                                        && selector_kind_matches(&member.requirement.selector)
                                })
                                .map(|member| member.requirement.selector.clone()),
                        );
                    }
                }
            }
            selectors.sort();
            selectors.dedup();
            for selector in selectors {
                if !seen.insert(selector.clone()) {
                    continue;
                }
                let resolution = ctx.probe_without_expression_recording(|ctx| {
                    ctx.resolve_dispatch_target_with_specialization(receiver_type, receiver_form, side, &selector, lookup.clone())
                });
                match resolution {
                    crate::dispatch::ResolvedDispatchResult::Found(resolved) => {
                        // A pattern selects the acquiring viewer's visible surface,
                        // not every behavior sharing its base.
                        if resolved.access_denied || !resolved.signature.intersects_selector_pattern(pattern) {
                            continue;
                        }
                        let Some(callable_type) = callable_type_from_signature(ctx, &resolved.signature) else {
                            // An incomplete signature cannot contribute a proven
                            // operation to the typed acquisition inventory.
                            continue;
                        };
                        let member_kind = if selector.kind == SelectorKind::Getter {
                            crate::types::family::FamilyMemberTypeKind::Value
                        } else {
                            crate::types::family::FamilyMemberTypeKind::Callable
                        };
                        members.push(BoundBehavioralMember {
                            operation: FamilyOperationShape::new(selector.kind, selector.slots.clone()),
                            member_kind,
                            target: InvocationTargetId::Behavioral(resolved.callable),
                            callable_type,
                            conditional: resolved.conditional.clone(),
                            conditional_capability: resolved.conditional_capability.clone(),
                            trait_dispatch: resolved.trait_dispatch.clone(),
                        });
                    }
                    crate::dispatch::ResolvedDispatchResult::Ambiguous(candidates) => {
                        if trait_surface_receiver
                            && candidates
                                .iter()
                                .any(|candidate| !candidate.access_denied && candidate.signature.intersects_selector_pattern(pattern))
                        {
                            ctx.emit_diagnostic(SemanticDiagnostic::error_in(
                                ctx.current_module.clone(),
                                DiagnosticCode::TraitDispatchAmbiguous,
                                format!("ambiguous trait requirement `{}` in pattern Family acquisition", selector.encode()),
                                range,
                            ));
                            return Err(AssociatedResolutionError);
                        }
                    }
                    _ => continue,
                }
            }
        }
    }

    let family_members = members
        .iter()
        .map(|member| match member.member_kind {
            crate::types::family::FamilyMemberTypeKind::Value => {
                let crate::types::store::TypeData::Callable(callable) = ctx.store.get(member.callable_type) else {
                    unreachable!("behavioral Getter family members originate from canonical callable signatures")
                };
                crate::types::family::FamilyMemberType::value(member.operation.clone(), callable.return_type)
            }
            crate::types::family::FamilyMemberTypeKind::Callable => {
                crate::types::family::FamilyMemberType::callable(member.operation.clone(), member.callable_type)
            }
        })
        .collect::<Vec<_>>();
    let legacy_family_type = ctx.store.family_type(family_members).map_err(|_| AssociatedResolutionError)?;
    let fragment = behavioral_family_protocol_fragment(ctx, owner.as_ref().map(|(lookup_owner, _)| lookup_owner), &spec, &members)?;
    Ok(BehavioralFamilyAcquisition {
        lookup_owner: owner.map(|(lookup_owner, _)| lookup_owner),
        receiver_type,
        receiver_application: receiver_form,
        side,
        specification: spec,
        fragment,
        legacy_family_type,
        members: members.into_boxed_slice(),
    })
}

/// Projects the statically admitted operations of a behavioral family into the
/// structural protocol fragment carried by nominal `Family<P>`/
/// `UnboundFamily<S, P>` types. Each admitted selector has exactly the checked
/// callable signature used during acquisition; the row is closed because the
/// family capability exposes only the acquired selector domain, not arbitrary
/// behavior of its receiver.
pub fn behavioral_family_protocol_fragment(
    ctx: &mut CheckingContext<'_>,
    lookup_owner: Option<&DeclarationId>,
    specification: &BehavioralFamilySpec,
    members: &[BoundBehavioralMember],
) -> Result<TypeId, AssociatedResolutionError> {
    let mut grouped = BTreeMap::<Selector, Vec<SurfaceRouteArm>>::new();
    for member in members {
        let InvocationTargetId::Behavioral(callable) = &member.target else {
            return Err(AssociatedResolutionError);
        };
        let selector = match specification {
            BehavioralFamilySpec::Exact(selector) => selector.clone(),
            BehavioralFamilySpec::Pattern(_) => callable.selector.clone(),
        };
        let effective_route = lookup_owner
            .and_then(|owner| ctx.dispatch_ref().effective_route(owner, callable.side, &callable.selector))
            .cloned();
        if let Some(route) = effective_route.filter(|route| route.arms.len() > 1) {
            let arms = grouped.entry(selector.clone()).or_default();
            for route_arm in route.arms.iter() {
                let signature = match specification {
                    BehavioralFamilySpec::Exact(exact) => exact_callable_type_from_signature(ctx, &route_arm.arm.signature, exact),
                    BehavioralFamilySpec::Pattern(_) => callable_type_from_signature(ctx, &route_arm.arm.signature),
                }
                .ok_or(AssociatedResolutionError)?;
                arms.push(SurfaceRouteArm {
                    signature,
                    is_final: route_arm.arm.is_final,
                    routable: !route_arm.arm.is_intrinsic,
                });
            }
            continue;
        }

        let contract = ctx.resolve_callable_signature(callable);
        grouped.entry(selector).or_default().push(SurfaceRouteArm {
            signature: member.callable_type,
            // Only the canonical declaration may establish finality or
            // intrinsic routing status. No capability is inferred from the
            // selected selector alone.
            is_final: contract.is_some_and(|signature| signature.is_final),
            routable: !contract.is_some_and(|signature| signature.is_intrinsic),
        });
    }
    let mut entries = Vec::new();
    let mut rest_entries = Vec::new();
    for (selector, arms) in grouped {
        let mut exact = Vec::new();
        let mut rest = Vec::new();
        let mut domain = None;
        for arm in arms {
            let TypeData::Callable(callable) = ctx.store.get(arm.signature) else {
                return Err(AssociatedResolutionError);
            };
            if callable.parameters.iter().any(|parameter| parameter.is_rest()) {
                let candidate = crate::types::row::declared_rest_domain(selector.clone(), &callable.parameters).ok_or(AssociatedResolutionError)?;
                if domain.as_ref().is_some_and(|previous| previous != &candidate) {
                    return Err(AssociatedResolutionError);
                }
                domain = Some(candidate);
                rest.push(arm);
            } else {
                exact.push(arm);
            }
        }
        if !exact.is_empty() {
            entries.push(SurfaceRowEntry {
                selector,
                optional: false,
                arms: exact.into_boxed_slice(),
            });
        }
        if let Some(domain) = domain {
            rest_entries.push(crate::types::row::SurfaceRestEntry {
                domain,
                optional: false,
                arms: rest.into_boxed_slice(),
            });
        }
    }
    let row = SurfaceRowData::new(entries, rest_entries, crate::types::row::SurfaceRowTail::Closed).map_err(|_| AssociatedResolutionError)?;
    if let BehavioralFamilySpec::Pattern(pattern) = specification {
        if let Some(confined) = crate::types::row::pick_surface_fragment(ctx.store, &row, pattern) {
            return Ok(ctx.store.surface(confined));
        }
        // Keep the legacy acquisition path for unrepresentable intersections.
        // A rest callable in an exact entry is intentionally not eligible for
        // nominal Family publication. Do not copy wider declared authority.
        let mut legacy = row.entries.to_vec();
        let mut rest_entries = Vec::new();
        for entry in row.rest_entries.iter() {
            let telos_common::selector::SurfaceRestDomain::Declared(domain) = &entry.domain else {
                return Err(AssociatedResolutionError);
            };
            if domain.is_within_pattern(pattern) {
                rest_entries.push(entry.clone());
            } else if let Some(exact) = legacy.iter_mut().find(|exact| &exact.selector == domain.fixed()) {
                let mut arms = exact.arms.to_vec();
                arms.extend_from_slice(&entry.arms);
                exact.arms = arms.into_boxed_slice();
            } else {
                legacy.push(SurfaceRowEntry {
                    selector: domain.fixed().clone(),
                    optional: false,
                    arms: entry.arms.clone(),
                });
            }
        }
        let row = SurfaceRowData::new(legacy, rest_entries, crate::types::row::SurfaceRowTail::Closed).map_err(|_| AssociatedResolutionError)?;
        return Ok(ctx.store.surface(row));
    }
    Ok(ctx.store.surface(row))
}

/// Publish nominal Family<P> only for monomorphic, fully authenticated
/// acquisition fragments. Representable prefix intersections use the same
/// specialization as Surface::Pick; unresolved intersections stay legacy.
pub(super) fn nominal_bound_family_type(ctx: &mut CheckingContext<'_>, acquisition: &BehavioralFamilyAcquisition) -> Option<TypeId> {
    for member in acquisition.members.iter() {
        let InvocationTargetId::Behavioral(callable) = &member.target else {
            return None;
        };
        if ctx.resolve_callable_signature(callable).is_some_and(|signature| signature.generics.is_some()) {
            return None;
        }
        // Exact rest-backed acquisitions may carry the declaration's minimum
        // selector rather than the requested selector. Do not widen the type.
        if match &acquisition.specification {
            BehavioralFamilySpec::Exact(selector) => {
                selector != &callable.selector
                    && !ctx
                        .get_surface(callable.declaration_owner())
                        .is_some_and(|surface| surface.get_callable(callable.side, selector).is_some())
            }
            BehavioralFamilySpec::Pattern(pattern) => {
                if pattern.matches(&callable.selector) {
                    false
                } else {
                    !matches!(ctx.store.get(member.callable_type), TypeData::Callable(ty)
                        if crate::types::row::declared_rest_domain(callable.selector.clone(), &ty.parameters)
                            .is_some_and(|domain| matches!(domain, telos_common::selector::SurfaceRestDomain::Declared(domain) if domain.intersects(pattern))))
                }
            }
        } {
            return None;
        }
    }
    let TypeData::Surface(row_id) = ctx.store.get(acquisition.fragment) else {
        return None;
    };
    let row = ctx.store.surface_row(*row_id);
    if let BehavioralFamilySpec::Pattern(pattern) = &acquisition.specification
        && row.entries.iter().any(|entry| !pattern.matches(&entry.selector))
    {
        return None;
    }

    for entry in row.rest_entries.iter() {
        let telos_common::selector::SurfaceRestDomain::Declared(domain) = &entry.domain else {
            return None;
        };
        let BehavioralFamilySpec::Pattern(pattern) = &acquisition.specification else {
            return None;
        };
        if !domain.is_within_pattern(pattern) || entry.arms.iter().any(|arm| !arm.routable) {
            return None;
        }
    }
    if row
        .entries
        .iter()
        .flat_map(|entry| entry.arms.iter())
        .any(|arm| !matches!(ctx.store.get(arm.signature), TypeData::Callable(callable) if callable.parameters.iter().all(|p| !p.is_rest())))
    {
        return None;
    }
    let arm_signatures = row
        .entries
        .iter()
        .flat_map(|entry| entry.arms.iter())
        .chain(row.rest_entries.iter().flat_map(|entry| entry.arms.iter()))
        .map(|arm| arm.signature);
    for signature in arm_signatures {
        if !matches!(ctx.store.get(signature), TypeData::Callable(_)) || contains_type_parameter_through_projections(ctx.store, signature) {
            return None;
        }
    }

    let owner = crate::core_surface::universe_declaration(telos_native_meta::UniverseKey::Family);
    let form = ctx.nominal_type_of(&owner)?;
    ctx.store.apply_type_form(form, &[acquisition.fragment]).ok()
}

fn exact_callable_type_from_signature(ctx: &mut CheckingContext<'_>, signature: &crate::dispatch::CallableSignature, selector: &Selector) -> Option<TypeId> {
    use telos_ast::ast::RestMode;

    if signature.selector == *selector && signature.parameters.iter().all(|parameter| parameter.rest == RestMode::None) {
        return callable_type_from_signature(ctx, signature);
    }
    let parameters = exact_rest_argument_types(ctx.store, signature, selector)?;
    let return_type = signature.return_type.ty()?;
    Some(ctx.store.callable(CallableType {
        parameters: parameters.into_boxed_slice(),
        return_type,
    }))
}

/// Project a rest declaration into one exact selector, retaining the declaration's
/// distinction between a repeated element and a captured whole lane. The result
/// contains only fixed parameters and cannot authorize any other selector.
fn exact_rest_argument_types(store: &mut TypeStore, signature: &crate::dispatch::CallableSignature, selector: &Selector) -> Option<Vec<CallableParameterType>> {
    if signature.generics.is_some() {
        return None;
    }
    let parameters = signature
        .parameters
        .iter()
        .map(|parameter| parameter.structural_type(store))
        .collect::<Option<Vec<_>>>()?;
    let domain = crate::types::row::declared_rest_domain(signature.selector.clone(), &parameters)?;
    crate::types::row::specialize_declared_rest_parameters(store, &domain, &parameters, selector).ok()
}

/// Projects a monomorphic declaration signature into a structural callable.
pub(super) fn callable_type_from_signature(ctx: &mut CheckingContext<'_>, signature: &crate::dispatch::CallableSignature) -> Option<TypeId> {
    let return_type = signature.return_type.ty()?;
    let parameters = signature
        .parameters
        .iter()
        .map(|parameter| parameter.structural_type(ctx.store))
        .collect::<Option<Vec<_>>>()?;
    Some(ctx.store.callable(CallableType {
        parameters: parameters.into_boxed_slice(),
        return_type,
    }))
}

/// Candidate discovery may exclude only cases refuted by canonical case proof.
/// Unknown/blocked evidence remains a candidate and never becomes a mismatch.
pub(crate) fn contextual_variant_is_refuted(ctx: &mut CheckingContext<'_>, variant: &crate::identity::VariantId, owner_type: TypeId) -> bool {
    let Some(info) = ctx.variant_info(variant).cloned() else {
        return false;
    };
    matches!(
        crate::checker::gadt_proof::solve_gadt_branch_proof(ctx.store, &ctx.hierarchy, &variant.owner, &info, owner_type),
        crate::checker::gadt_proof::GadtProofResult::Refuted
    )
}

/// Enforces declaration-owned construction access for both associated lookup
/// (including constructor references) and direct invocation. Pattern visibility
/// is independent of construction permission.
pub(crate) fn authorize_variant_construction(
    ctx: &mut CheckingContext<'_>,
    variant: &crate::enum_semantics::VariantInfo,
    range: SourceRange,
) -> Result<(), AssociatedResolutionError> {
    if ctx.declaration_member_is_accessible(&variant.id.owner, variant.visibility.construct) {
        return Ok(());
    }
    ctx.emit_diagnostic(SemanticDiagnostic::error_in(
        ctx.current_module.clone(),
        DiagnosticCode::AssociatedMemberInaccessible,
        format!(
            "construction of `{}::{}` is not accessible from this declaration",
            variant.id.owner.name, variant.id.selector
        ),
        range,
    ));
    Err(AssociatedResolutionError)
}

/// Specializes an associated member against the owner's supplied type arguments,
/// verifying GADT owner compatibility and producing specialized types/signatures.
pub fn specialize_associated_member(
    ctx: &mut CheckingContext<'_>,
    owner: &AssociatedOwnerResolution,
    member_id: &AssociatedMemberId,
    range: SourceRange,
) -> Result<SpecializedAssociatedMember, AssociatedResolutionError> {
    match member_id {
        AssociatedMemberId::StaticDomain(_) => Err(AssociatedResolutionError),
        AssociatedMemberId::Variant(variant_id) => {
            let Some(variant_info) = ctx.variant_info(variant_id).cloned() else {
                ctx.emit_diagnostic(SemanticDiagnostic::error_in(
                    ctx.current_module.clone(),
                    DiagnosticCode::AssociatedMemberMissing,
                    format!("variant member `{}` not found", variant_id.selector),
                    range,
                ));
                return Err(AssociatedResolutionError);
            };

            authorize_variant_construction(ctx, &variant_info, range)?;

            let env =
                crate::types::specialization::specialize_receiver_to_owner(ctx.store, &ctx.hierarchy, owner.owner_form, &owner.lookup_owner, &ctx.control)
                    .map_err(|failure| {
                        ctx.emit_diagnostic(SemanticDiagnostic::error_in(
                            ctx.current_module.clone(),
                            DiagnosticCode::AssociatedOwnerUnresolved,
                            format!("cannot specialize associated owner: {failure:?}"),
                            range,
                        ));
                        AssociatedResolutionError
                    })?
                    .environment;

            // GADT verification: check if owner supplied arguments conflict with variant GADT constraints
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
                            ctx.emit_diagnostic(SemanticDiagnostic::error_in(
                                ctx.current_module.clone(),
                                DiagnosticCode::AssociatedGadtOwnerConflict,
                                format!(
                                    "GADT variant `{}` requires type parameter to be `{}` but owner specified `{}`",
                                    variant_id.selector,
                                    ctx.store.format_type(constrained_ty),
                                    ctx.store.format_type(supplied)
                                ),
                                range,
                            ));
                            return Err(AssociatedResolutionError);
                        }
                        _ => return Err(AssociatedResolutionError),
                    }
                }
            }

            if variant_info.shape == crate::enum_semantics::VariantShape::Singleton {
                let value_type = TypeView::new(variant_info.exact_case_template, env).materialize(ctx.store);
                let operation = FamilyOperationShape::getter();
                Ok(SpecializedAssociatedMember {
                    member: member_id.clone(),
                    operation,
                    value_type,
                    target: None,
                })
            } else if let Some(constructor) = &variant_info.constructor {
                let constructor_result = TypeView::new(constructor.exact_case_template, env.clone()).materialize(ctx.store);
                let mut parameters = Vec::with_capacity(constructor.parameters.len());
                for parameter in &constructor.parameters {
                    let Some(parameter_type) = parameter.declared_type.canonical_type() else {
                        ctx.emit_diagnostic(SemanticDiagnostic::error_in(
                            ctx.current_module.clone(),
                            DiagnosticCode::AssociatedMemberMissing,
                            format!(
                                "variant `{}` has unresolved constructor parameter `{}`",
                                variant_id.selector, parameter.local_name
                            ),
                            range,
                        ));
                        return Err(AssociatedResolutionError);
                    };
                    let ty = TypeView::new(parameter_type, env.clone()).materialize(ctx.store);
                    parameters.push(CallableParameterType {
                        label: parameter.external_label.clone(),
                        ty,
                        rest: telos_ast::ast::RestMode::None,
                        rest_value: None,
                    });
                }

                let callable_ty = ctx.store.callable(CallableType {
                    parameters: parameters.into_boxed_slice(),
                    return_type: constructor_result,
                });

                let slots: Vec<SelectorSlot> = constructor
                    .parameters
                    .iter()
                    .map(|p| match &p.external_label {
                        Some(label) => SelectorSlot::Label(label.to_string()),
                        None => SelectorSlot::Positional,
                    })
                    .collect();

                let operation = FamilyOperationShape::new(SelectorKind::Method, slots.into_boxed_slice());

                Ok(SpecializedAssociatedMember {
                    member: member_id.clone(),
                    operation,
                    value_type: callable_ty,
                    target: Some(InvocationTargetId::VariantConstructor(constructor.constructor.clone())),
                })
            } else {
                ctx.emit_diagnostic(SemanticDiagnostic::error_in(
                    ctx.current_module.clone(),
                    DiagnosticCode::AssociatedMemberMissing,
                    format!("variant constructor for `{}` is missing", variant_id.selector),
                    range,
                ));
                Err(AssociatedResolutionError)
            }
        }
        AssociatedMemberId::DataConstructor(dc) => {
            let Some(dinfo) = ctx.data_info(&dc.owner).cloned() else {
                ctx.emit_diagnostic(SemanticDiagnostic::error_in(
                    ctx.current_module.clone(),
                    DiagnosticCode::AssociatedMemberMissing,
                    format!("data declaration `{}` not found", dc.owner.name),
                    range,
                ));
                return Err(AssociatedResolutionError);
            };
            if !ctx.data_constructor_is_accessible(&dinfo) {
                ctx.emit_diagnostic(SemanticDiagnostic::error_in(
                    ctx.current_module.clone(),
                    DiagnosticCode::AssociatedMemberInaccessible,
                    format!("primary constructor of `{}` is not accessible from this declaration", dc.owner.name),
                    range,
                ));
                return Err(AssociatedResolutionError);
            }
            let env =
                crate::types::specialization::specialize_receiver_to_owner(ctx.store, &ctx.hierarchy, owner.owner_form, &owner.lookup_owner, &ctx.control)
                    .map_err(|failure| {
                        ctx.emit_diagnostic(SemanticDiagnostic::error_in(
                            ctx.current_module.clone(),
                            DiagnosticCode::AssociatedOwnerUnresolved,
                            format!("cannot specialize associated owner: {failure:?}"),
                            range,
                        ));
                        AssociatedResolutionError
                    })?
                    .environment;

            let constructor = &dinfo.constructor;
            let constructor_result = TypeView::new(constructor.result_type_template, env.clone()).materialize(ctx.store);
            let mut parameters = Vec::with_capacity(constructor.parameters.len());
            for parameter in &constructor.parameters {
                let Some(parameter_type) = parameter.declared_type.canonical_type() else {
                    ctx.emit_diagnostic(SemanticDiagnostic::error_in(
                        ctx.current_module.clone(),
                        DiagnosticCode::AssociatedMemberMissing,
                        format!("data `{}` has unresolved constructor parameter `{}`", dc.owner.name, parameter.local_name),
                        range,
                    ));
                    return Err(AssociatedResolutionError);
                };
                let ty = TypeView::new(parameter_type, env.clone()).materialize(ctx.store);
                parameters.push(CallableParameterType {
                    label: parameter.external_label.clone(),
                    ty,
                    rest: telos_ast::ast::RestMode::None,
                    rest_value: None,
                });
            }

            let callable_ty = ctx.store.callable(CallableType {
                parameters: parameters.into_boxed_slice(),
                return_type: constructor_result,
            });

            let slots: Vec<SelectorSlot> = constructor
                .parameters
                .iter()
                .map(|p| match &p.external_label {
                    Some(label) => SelectorSlot::Label(label.to_string()),
                    None => SelectorSlot::Positional,
                })
                .collect();

            let operation = FamilyOperationShape::new(SelectorKind::Method, slots.into_boxed_slice());

            Ok(SpecializedAssociatedMember {
                member: member_id.clone(),
                operation,
                value_type: callable_ty,
                target: Some(InvocationTargetId::DataConstructor(dc.clone())),
            })
        }
        // Components identify storage and cannot supply associated behavior.
        AssociatedMemberId::DataComponent(_) => Err(AssociatedResolutionError),
        AssociatedMemberId::TypeMember(_) => Err(AssociatedResolutionError),
    }
}

/// Specializes a declared data component's type against a receiver type.
pub(crate) fn specialize_data_component_type(
    store: &mut TypeStore,
    data_info: &crate::data_semantics::DataInfo,
    data_receiver: TypeId,
    component: &crate::data_semantics::DataComponentSemantic,
) -> TypeId {
    let declared_type = component
        .declared_type
        .canonical_type()
        .unwrap_or_else(|| if component.declared_type.is_dynamic() { store.any() } else { data_receiver });
    if let Some(signature) = data_info.generic_signature.as_ref() {
        let arguments = match store.get(data_receiver) {
            TypeData::Applied { arguments, .. } => arguments.as_ref(),
            _ => &[],
        };
        let mut instantiation = crate::types::instantiation::GenericInstantiation::default();
        for (index, argument) in arguments.iter().enumerate() {
            if let Some(&parameter) = signature.parameters.get(index)
                && let Some(argument) = argument.as_type_id()
            {
                instantiation.bind_type(parameter, argument);
            }
        }
        crate::types::instantiation::materialize_type(
            store,
            declared_type,
            &instantiation,
            crate::types::instantiation::RowMaterializationMode::PreserveUnboundStableTail,
        )
        .unwrap_or(declared_type)
    } else {
        declared_type
    }
}

/// Checks if a type contains any unspecialized declaration or local type parameters.
///
/// An associated projection is opaque here; see
/// [`contains_type_parameter_through_projections`].
pub fn contains_any_type_parameter(store: &TypeStore, ty: TypeId) -> bool {
    contains_type_parameter_with(store, false, ty)
}

/// Like [`contains_any_type_parameter`], but also looks through associated
/// projections, so `Dual<Arm::Result>` counts as parameter-bearing.
///
/// Runtime lowering uses this to decide whether a type needs instantiation
/// under the frame environment instead of being treated as closed.
pub fn contains_type_parameter_through_projections(store: &TypeStore, ty: TypeId) -> bool {
    contains_type_parameter_with(store, true, ty)
}

fn contains_type_parameter_with(store: &TypeStore, projections: bool, ty: TypeId) -> bool {
    fn static_argument_contains_any_type_parameter(store: &TypeStore, projections: bool, argument: crate::types::store::StaticArgument) -> bool {
        match argument {
            crate::types::store::StaticArgument::Term(term) => contains_type_parameter_with(store, projections, term),
            crate::types::store::StaticArgument::RecordRow(row_id) => {
                let row = store.record_row(row_id);
                row.fields.iter().any(|field| contains_type_parameter_with(store, projections, field.ty))
                    || match row.tail {
                        crate::types::row::RecordRowTail::Closed => false,
                        crate::types::row::RecordRowTail::Anonymous(crate::types::row::AnonymousRecordRemainder::Unconstrained { key_type }) => {
                            contains_type_parameter_with(store, projections, key_type)
                        }
                        crate::types::row::RecordRowTail::Anonymous(crate::types::row::AnonymousRecordRemainder::Typed { key_type, value_type }) => {
                            contains_type_parameter_with(store, projections, key_type) || contains_type_parameter_with(store, projections, value_type)
                        }
                        crate::types::row::RecordRowTail::Parameter(_) => true,
                        crate::types::row::RecordRowTail::Projection(projection) => contains_type_parameter_with(store, projections, projection),
                    }
            }
            crate::types::store::StaticArgument::DynamicType | crate::types::store::StaticArgument::Value(_) => false,
        }
    }

    fn scoped_contains_any_type_parameter(store: &TypeStore, projections: bool, scoped: crate::types::id::ScopedTypeId) -> bool {
        use crate::types::type_lambda::{ScopedPackRemainder, ScopedRecordRowTail, ScopedRecordTail, ScopedTypeData};

        match store.arena().get_scoped(scoped) {
            ScopedTypeData::Bound { .. } => false,
            ScopedTypeData::Free(ty) => contains_type_parameter_with(store, projections, *ty),
            ScopedTypeData::Applied { origin, arguments } => {
                scoped_contains_any_type_parameter(store, projections, *origin)
                    || arguments
                        .iter()
                        .any(|&argument| scoped_contains_any_type_parameter(store, projections, argument))
            }
            ScopedTypeData::StaticApplication { arguments, .. } => arguments.iter().any(|&argument| match argument {
                crate::types::type_lambda::ScopedStaticArgument::Term(ty) => scoped_contains_any_type_parameter(store, projections, ty),
                crate::types::type_lambda::ScopedStaticArgument::RecordRow(row) => {
                    static_argument_contains_any_type_parameter(store, projections, crate::types::store::StaticArgument::RecordRow(row))
                }
                crate::types::type_lambda::ScopedStaticArgument::DynamicType | crate::types::type_lambda::ScopedStaticArgument::Value(_) => false,
            }),
            ScopedTypeData::Union(members) => members.iter().any(|&member| scoped_contains_any_type_parameter(store, projections, member)),
            ScopedTypeData::Tuple(elements) => elements
                .iter()
                .any(|element| scoped_contains_any_type_parameter(store, projections, element.ty)),
            ScopedTypeData::Record(fields) => fields.iter().any(|field| scoped_contains_any_type_parameter(store, projections, field.ty)),
            ScopedTypeData::OpenRecord(record) => {
                let tail_contains = match record.tail {
                    ScopedRecordTail::FreeParameter(_) => true,
                    ScopedRecordTail::Bound { .. } => false,
                    ScopedRecordTail::Anonymous(crate::types::type_lambda::ScopedAnonymousRecordRemainder::Unconstrained { key_type }) => {
                        scoped_contains_any_type_parameter(store, projections, key_type)
                    }
                    ScopedRecordTail::Anonymous(crate::types::type_lambda::ScopedAnonymousRecordRemainder::Typed { key_type, value_type }) => {
                        scoped_contains_any_type_parameter(store, projections, key_type) || scoped_contains_any_type_parameter(store, projections, value_type)
                    }
                };
                tail_contains
                    || record
                        .fields
                        .iter()
                        .any(|field| scoped_contains_any_type_parameter(store, projections, field.ty))
            }
            ScopedTypeData::RecordRow(row) => {
                row.fields.iter().any(|field| scoped_contains_any_type_parameter(store, projections, field.ty))
                    || match row.tail {
                        ScopedRecordRowTail::Closed | ScopedRecordRowTail::Bound { .. } => false,
                        ScopedRecordRowTail::Anonymous(crate::types::type_lambda::ScopedAnonymousRecordRemainder::Unconstrained { key_type }) => {
                            scoped_contains_any_type_parameter(store, projections, key_type)
                        }
                        ScopedRecordRowTail::Anonymous(crate::types::type_lambda::ScopedAnonymousRecordRemainder::Typed { key_type, value_type }) => {
                            scoped_contains_any_type_parameter(store, projections, key_type)
                                || scoped_contains_any_type_parameter(store, projections, value_type)
                        }
                        ScopedRecordRowTail::FreeParameter(_) => true,
                        ScopedRecordRowTail::Projection(projection) => contains_type_parameter_with(store, projections, projection),
                    }
            }
            ScopedTypeData::Callable(callable) => {
                callable
                    .parameters
                    .iter()
                    .any(|parameter| scoped_contains_any_type_parameter(store, projections, parameter.ty))
                    || scoped_contains_any_type_parameter(store, projections, callable.return_type)
            }
            ScopedTypeData::Pack(pack) | ScopedTypeData::OpenTuple(pack) => {
                pack.elements
                    .iter()
                    .any(|element| scoped_contains_any_type_parameter(store, projections, element.ty))
                    || match pack.positional_remainder {
                        ScopedPackRemainder::Typed(ty) => scoped_contains_any_type_parameter(store, projections, ty),
                        ScopedPackRemainder::None | ScopedPackRemainder::Unconstrained => false,
                    }
                    || match pack.labeled_remainder {
                        ScopedPackRemainder::Typed(ty) => scoped_contains_any_type_parameter(store, projections, ty),
                        ScopedPackRemainder::None | ScopedPackRemainder::Unconstrained => false,
                    }
            }
            ScopedTypeData::TypePack(elements) | ScopedTypeData::TypePackConcat(elements) => {
                elements.iter().any(|&element| scoped_contains_any_type_parameter(store, projections, element))
            }
            ScopedTypeData::OpenTypePack { fixed, remainder } => {
                fixed.iter().any(|&element| scoped_contains_any_type_parameter(store, projections, element))
                    || matches!(remainder, ScopedPackRemainder::Typed(ty) if scoped_contains_any_type_parameter(store, projections, *ty))
            }
            ScopedTypeData::LabeledTypePack(elements) => elements
                .iter()
                .any(|element| scoped_contains_any_type_parameter(store, projections, element.element)),
            ScopedTypeData::OpenLabeledTypePack { fixed, remainder } => {
                fixed
                    .iter()
                    .any(|element| scoped_contains_any_type_parameter(store, projections, element.element))
                    || matches!(remainder, ScopedPackRemainder::Typed(ty) if scoped_contains_any_type_parameter(store, projections, *ty))
            }
            ScopedTypeData::LabeledTypePackConcat(segments) => segments.iter().any(|&segment| scoped_contains_any_type_parameter(store, projections, segment)),
            ScopedTypeData::CompleteTypePack { positionals, labeled }
            | ScopedTypeData::TupleFromPacks { positionals, labeled }
            | ScopedTypeData::PackFromPacks { positionals, labeled } => {
                scoped_contains_any_type_parameter(store, projections, *positionals) || scoped_contains_any_type_parameter(store, projections, *labeled)
            }
            ScopedTypeData::CallableFromPacks {
                positionals,
                labeled,
                return_type,
            } => {
                scoped_contains_any_type_parameter(store, projections, *positionals)
                    || scoped_contains_any_type_parameter(store, projections, *labeled)
                    || scoped_contains_any_type_parameter(store, projections, *return_type)
            }
            ScopedTypeData::PackProjection { subject, .. } => scoped_contains_any_type_parameter(store, projections, *subject),
            ScopedTypeData::TypeMemberProjection(proj) => {
                let subj = match proj.subject {
                    crate::types::type_lambda::ScopedProjectionSubject::Type(ty) | crate::types::type_lambda::ScopedProjectionSubject::RecordRow(ty) => ty,
                };
                scoped_contains_any_type_parameter(store, projections, subj)
                    || proj.arguments.iter().any(|arg| match arg {
                        crate::types::type_lambda::ScopedTypeMemberArgument::Type(ty) | crate::types::type_lambda::ScopedTypeMemberArgument::RecordRow(ty) => {
                            scoped_contains_any_type_parameter(store, projections, *ty)
                        }
                        crate::types::type_lambda::ScopedTypeMemberArgument::Const(_) => false,
                    })
            }
            ScopedTypeData::Surface(row) | ScopedTypeData::SurfaceRow(row) | ScopedTypeData::RecursiveSurface(row) => {
                row.entries
                    .iter()
                    .any(|e| e.arms.iter().any(|a| scoped_contains_any_type_parameter(store, projections, a.signature)))
                    || row
                        .rest_entries
                        .iter()
                        .any(|e| e.arms.iter().any(|a| scoped_contains_any_type_parameter(store, projections, a.signature)))
                    || match row.tail {
                        crate::types::type_lambda::ScopedSurfaceRowTail::FreeParameter(_) => true,
                        crate::types::type_lambda::ScopedSurfaceRowTail::Projection(ty) => scoped_contains_any_type_parameter(store, projections, ty),
                        crate::types::type_lambda::ScopedSurfaceRowTail::Closed
                        | crate::types::type_lambda::ScopedSurfaceRowTail::Open
                        | crate::types::type_lambda::ScopedSurfaceRowTail::Bound { .. } => false,
                    }
            }
            ScopedTypeData::SurfaceSelf(_) => false,
            ScopedTypeData::ExactCase { enum_type, .. } => scoped_contains_any_type_parameter(store, projections, *enum_type),
            ScopedTypeData::Lambda(lambda_id) => {
                let lambda = store.arena().get_lambda(*lambda_id);
                scoped_contains_any_type_parameter(store, projections, lambda.body)
            }
        }
    }

    match store.get(ty) {
        TypeData::Parameter(_) => true,
        // `Self` is bound dynamically by the frame's `self_type` environment
        // slot, so runtime lowering must treat it as a template rather than a
        // closed ground type.
        TypeData::SelfType(_) if projections => true,
        TypeData::Applied { origin, arguments } => {
            contains_type_parameter_with(store, projections, *origin)
                || arguments
                    .iter()
                    .copied()
                    .any(|argument| static_argument_contains_any_type_parameter(store, projections, argument))
        }
        TypeData::Union(members) | TypeData::Intersection(members) => members.iter().any(|&m| contains_type_parameter_with(store, projections, m)),
        TypeData::Tuple(elems) => {
            elems.elements.iter().any(|e| contains_type_parameter_with(store, projections, e.ty))
                || matches!(elems.positional_remainder, crate::types::store::AnonymousTupleRemainder::Typed(ty) if contains_type_parameter_with(store, projections, ty))
                || matches!(elems.labeled_remainder, crate::types::store::AnonymousTupleRemainder::Typed(ty) if contains_type_parameter_with(store, projections, ty))
        }
        TypeData::TypePack(elements) | TypeData::TypePackConcat(elements) | TypeData::LabeledTypePackConcat(elements) => {
            elements.iter().any(|&element| contains_type_parameter_with(store, projections, element))
        }
        TypeData::LabeledTypePack(elements) => elements.iter().any(|element| contains_type_parameter_with(store, projections, element.element)),
        TypeData::OpenTypePack { fixed, remainder } => {
            fixed.iter().any(|&element| contains_type_parameter_with(store, projections, element))
                || matches!(remainder, crate::types::store::AnonymousTupleRemainder::Typed(ty) if contains_type_parameter_with(store, projections, *ty))
        }
        TypeData::OpenLabeledTypePack { fixed, remainder } => {
            fixed.iter().any(|element| contains_type_parameter_with(store, projections, element.element))
                || matches!(remainder, crate::types::store::AnonymousTupleRemainder::Typed(ty) if contains_type_parameter_with(store, projections, *ty))
        }
        TypeData::CompleteTypePack { positionals, labeled }
        | TypeData::TupleFromPacks { positionals, labeled }
        | TypeData::PackFromPacks { positionals, labeled } => {
            contains_type_parameter_with(store, projections, *positionals) || contains_type_parameter_with(store, projections, *labeled)
        }
        TypeData::CallableFromPacks {
            positionals,
            labeled,
            return_type,
        } => {
            contains_type_parameter_with(store, projections, *positionals)
                || contains_type_parameter_with(store, projections, *labeled)
                || contains_type_parameter_with(store, projections, *return_type)
        }
        TypeData::Pack(pack) => {
            pack.elements.iter().any(|e| contains_type_parameter_with(store, projections, e.ty))
                || matches!(pack.positional_remainder, crate::types::store::AnonymousTupleRemainder::Typed(ty) if contains_type_parameter_with(store, projections, ty))
                || matches!(pack.labeled_remainder, crate::types::store::AnonymousTupleRemainder::Typed(ty) if contains_type_parameter_with(store, projections, ty))
        }
        TypeData::Record(row_id) => {
            let row = store.record_row(*row_id);
            row.fields.iter().any(|f| contains_type_parameter_with(store, projections, f.ty))
                || matches!(row.tail, crate::types::row::RecordRowTail::Parameter(_))
        }
        TypeData::Callable(call) => {
            call.parameters.iter().any(|p| contains_type_parameter_with(store, projections, p.ty))
                || contains_type_parameter_with(store, projections, call.return_type)
        }
        TypeData::Family(fam_id) => {
            let fam = store.get_family(*fam_id);
            fam.members.iter().any(|m| contains_type_parameter_with(store, projections, m.ty))
        }
        TypeData::ExactCase { enum_type, .. } => contains_type_parameter_with(store, projections, *enum_type),
        TypeData::Exact(value) => static_argument_contains_any_type_parameter(store, projections, crate::types::store::StaticArgument::Value(*value)),
        TypeData::Lambda(lambda_id) => {
            let lambda = store.arena().get_lambda(*lambda_id);
            scoped_contains_any_type_parameter(store, projections, lambda.body)
        }
        TypeData::AssociatedProjection(projection) if projections => {
            contains_type_parameter_with(store, projections, projection.subject)
                || projection
                    .trait_ref
                    .arguments
                    .iter()
                    .any(|&argument| contains_type_parameter_with(store, projections, argument))
        }
        // `T::Surface` and other type-member projections carry their
        // subject's parameters, as the scoped form above already treats them.
        // Missing this marked `Weaver<T::Surface>` closed, so runtime lowering
        // never instantiated `T` in the frame environment.
        TypeData::TypeMemberProjection(projection) => {
            use crate::types::type_member::{ProjectionSubject, TypeMemberArgument};
            let subject = match projection.subject {
                ProjectionSubject::Type(ty) => contains_type_parameter_with(store, projections, ty),
                ProjectionSubject::RecordRow(row) => {
                    static_argument_contains_any_type_parameter(store, projections, crate::types::store::StaticArgument::RecordRow(row))
                }
            };
            subject
                || projection.arguments.iter().any(|argument| match argument {
                    TypeMemberArgument::Type(ty) => contains_type_parameter_with(store, projections, *ty),
                    TypeMemberArgument::RecordRow(row) => {
                        static_argument_contains_any_type_parameter(store, projections, crate::types::store::StaticArgument::RecordRow(*row))
                    }
                    TypeMemberArgument::Const(_) => false,
                })
        }
        _ => false,
    }
}

/// Returns whether every unspecialized parameter in a reified associated
/// callable belongs to a variant constructor's universal local domain.
/// Such binders are intentionally retained for rank-1 Family invocation; an
/// unresolved declaration-owned parameter still makes the associated value
/// itself unsaturated and must be rejected.
pub fn contains_only_variant_constructor_parameters(store: &TypeStore, ty: TypeId) -> bool {
    fn visit(store: &TypeStore, ty: TypeId, found: &mut bool) -> bool {
        match store.get(ty) {
            TypeData::Parameter(parameter) => {
                *found = true;
                matches!(
                    &store.type_parameter(*parameter).owner,
                    crate::types::parameter::TypeParameterOwner::Callable(callable)
                        if matches!(callable.owner, crate::identity::CallableOwnerId::Variant(_))
                )
            }
            TypeData::Applied { origin, arguments } => {
                visit(store, *origin, found)
                    && arguments
                        .iter()
                        .all(|argument| argument.as_type_id().is_some_and(|argument| visit(store, argument, found)))
            }
            TypeData::ExactCase { enum_type, .. } => visit(store, *enum_type, found),
            TypeData::Union(members) | TypeData::Intersection(members) => members.iter().all(|&member| visit(store, member, found)),
            TypeData::Tuple(elements) => elements.elements.iter().all(|element| visit(store, element.ty, found)),
            TypeData::Record(row_id) => store.record_row(*row_id).fields.iter().all(|field| visit(store, field.ty, found)),
            TypeData::Callable(callable) => {
                callable.parameters.iter().all(|parameter| visit(store, parameter.ty, found)) && visit(store, callable.return_type, found)
            }
            TypeData::Family(family_id) => store.get_family(*family_id).members.iter().all(|member| visit(store, member.ty, found)),
            _ => true,
        }
    }

    let mut found = false;
    visit(store, ty, &mut found) && found
}

/// Enforces Part 3.5 Option A underconstraint checking for reified associated values.
///
/// If contextual expected type is available, attempts parameter specialization.
/// If unsolved type parameters remain in the value type, emits `AssociatedGenericUnderconstrained`.
pub fn check_reification_underconstrained(
    ctx: &mut CheckingContext<'_>,
    value_type: TypeId,
    expected: &ExpectedType,
    range: SourceRange,
) -> Result<TypeId, AssociatedResolutionError> {
    let mut resolved_type = value_type;
    if let Some(expected_ty) = expected.ty() {
        if let (TypeData::Callable(val_call), TypeData::Callable(exp_call)) = (ctx.store.get(value_type).clone(), ctx.store.get(expected_ty).clone()) {
            let mut env = crate::types::environment::TypeEnvironment::new();
            if let (
                TypeData::Applied {
                    origin: val_orig,
                    arguments: val_args,
                },
                TypeData::Applied {
                    origin: exp_orig,
                    arguments: exp_args,
                },
            ) = (ctx.store.get(val_call.return_type).clone(), ctx.store.get(exp_call.return_type).clone())
            {
                if val_orig == exp_orig && val_args.len() == exp_args.len() {
                    for (v, e) in val_args.iter().zip(exp_args.iter()) {
                        if let (Some(v), Some(e)) = (v.as_type_id(), e.as_type_id()) {
                            if let TypeData::Parameter(param_id) = ctx.store.get(v) {
                                env.bind_param(*param_id, e).expect("associated owner environment is source mutable");
                            }
                        }
                    }
                }
            }
            for (vp, ep) in val_call.parameters.iter().zip(exp_call.parameters.iter()) {
                if let TypeData::Parameter(param_id) = ctx.store.get(vp.ty) {
                    env.bind_param(*param_id, ep.ty).expect("associated owner environment is source mutable");
                }
            }
            resolved_type = TypeView::new(value_type, env).materialize(ctx.store);
        } else if let (
            TypeData::ExactCase {
                enum_type: val_enum,
                variant: val_var,
            },
            TypeData::ExactCase {
                enum_type: exp_enum,
                variant: exp_var,
            },
        ) = (ctx.store.get(value_type).clone(), ctx.store.get(expected_ty).clone())
        {
            if val_var == exp_var {
                if let (
                    TypeData::Applied {
                        origin: val_orig,
                        arguments: val_args,
                    },
                    TypeData::Applied {
                        origin: exp_orig,
                        arguments: exp_args,
                    },
                ) = (ctx.store.get(val_enum).clone(), ctx.store.get(exp_enum).clone())
                {
                    if val_orig == exp_orig && val_args.len() == exp_args.len() {
                        let mut env = crate::types::environment::TypeEnvironment::new();
                        for (v, e) in val_args.iter().zip(exp_args.iter()) {
                            if let (Some(v), Some(e)) = (v.as_type_id(), e.as_type_id()) {
                                if let TypeData::Parameter(param_id) = ctx.store.get(v) {
                                    env.bind_param(*param_id, e).expect("associated owner environment is source mutable");
                                }
                            }
                        }
                        resolved_type = TypeView::new(value_type, env).materialize(ctx.store);
                    }
                }
            }
        }
        if let Some(specialized) = contextualize_exact_case_owner(ctx, value_type, expected_ty) {
            resolved_type = specialized;
        }
    }

    let exact_case_owner_matches_expected = match (ctx.store.get(resolved_type), expected) {
        (TypeData::ExactCase { enum_type, .. }, ExpectedType::Proper { ty: expected_ty, .. }) => {
            *enum_type == *expected_ty || matches!(ctx.store.get(*expected_ty), TypeData::ExactCase { enum_type: exp_enum, .. } if *enum_type == *exp_enum)
        }
        (TypeData::ExactCase { enum_type, .. }, ExpectedType::Inference { term, .. }) => {
            let exp_term = match term {
                crate::checker::inference::InferenceTerm::ExactCase { enum_type: exp_enum, .. } => exp_enum.as_ref(),
                other => other,
            };
            if let (TypeData::Applied { origin: val_origin, .. }, crate::checker::inference::InferenceTerm::Applied { origin: exp_origin, .. }) =
                (ctx.store.get(*enum_type), exp_term)
            {
                matches!(
                    exp_origin.as_ref(),
                    crate::checker::inference::InferenceTerm::Canonical(exp_origin_ty) if exp_origin_ty == val_origin
                )
            } else {
                false
            }
        }
        _ => false,
    };
    let has_out_of_scope_param = type_contains_parameter_matching(ctx.store, resolved_type, &|param| !is_type_parameter_in_scope(ctx, param));
    if !exact_case_owner_matches_expected && has_out_of_scope_param {
        ctx.emit_diagnostic(SemanticDiagnostic::error_in(
            ctx.current_module.clone(),
            DiagnosticCode::AssociatedGenericUnderconstrained,
            format!(
                "associated generic value `{}` is underconstrained; specify owner type arguments or provide contextual expected type",
                ctx.store.format_type(resolved_type)
            ),
            range,
        ));
        return Err(AssociatedResolutionError);
    }

    Ok(resolved_type)
}

fn is_type_parameter_in_scope(ctx: &CheckingContext<'_>, param: crate::types::id::TypeParameterId) -> bool {
    let info = ctx.store.type_parameter(param);
    match &info.owner {
        TypeParameterOwner::Declaration(owner_decl) => ctx.is_declaration_type_parameter_in_scope(param, owner_decl),
        _ => {
            let name = info.name.clone();
            ctx.resolve_type_parameter(&name)
                .is_some_and(|resolved_ty| matches!(ctx.store.get(resolved_ty), TypeData::Parameter(resolved) if *resolved == param))
        }
    }
}

/// Specializes an unqualified exact enum case only when the expected type is
/// the same canonical applied enum owner. The declaration's own parameters
/// are inference variables; all other parameters remain rigid canonical terms.
fn contextualize_exact_case_owner(ctx: &mut CheckingContext<'_>, value_type: TypeId, expected_type: TypeId) -> Option<TypeId> {
    let expected_type = match ctx.store.get(expected_type) {
        TypeData::ExactCase { enum_type, .. } => *enum_type,
        _ => expected_type,
    };
    let TypeData::ExactCase { enum_type, variant } = ctx.store.get(value_type).clone() else {
        return None;
    };
    let TypeData::Applied {
        origin: actual_origin,
        arguments: actual_arguments,
    } = ctx.store.get(enum_type).clone()
    else {
        return None;
    };
    let TypeData::Applied {
        origin: expected_origin,
        arguments: expected_arguments,
    } = ctx.store.get(expected_type).clone()
    else {
        return None;
    };
    if actual_origin != expected_origin || actual_arguments.len() != expected_arguments.len() {
        return None;
    }

    let owner = ctx.store.variant_identity(variant).owner.clone();
    let owner_parameters = ctx.store.type_parameters_for_owner(&TypeParameterOwner::Declaration(owner));
    if owner_parameters.len() != actual_arguments.len() {
        return None;
    }

    // Directly bind bare declaration-owned owner parameters to expected
    // arguments first so rigid `AssociatedProjection` arguments (e.g.
    // `Option<<S as Iterate>::Cursor>`) specialize without waiting on
    // `InferenceCoordinator::unify_terms`.
    let mut direct_env = crate::types::environment::TypeEnvironment::new();
    let mut all_directly_bound = true;
    for (&parameter, (actual_arg, expected_arg)) in owner_parameters.iter().zip(actual_arguments.iter().zip(expected_arguments.iter())) {
        match (actual_arg, expected_arg) {
            (crate::types::store::StaticArgument::Term(actual_ty), crate::types::store::StaticArgument::Term(expected_ty)) if matches!(ctx.store.get(*actual_ty), TypeData::Parameter(p) if *p == parameter) =>
            {
                direct_env
                    .bind_param(parameter, *expected_ty)
                    .expect("associated owner environment is source mutable");
            }
            (crate::types::store::StaticArgument::RecordRow(actual_row), crate::types::store::StaticArgument::RecordRow(expected_row))
                if ctx.store.type_parameter(parameter).kind == KindId::RECORD_ROW
                    && ctx.store.record_row(*actual_row).fields.is_empty()
                    && matches!(ctx.store.record_row(*actual_row).tail, crate::types::row::RecordRowTail::Parameter(p) if p == parameter) =>
            {
                direct_env
                    .bind_row(parameter, *expected_row)
                    .expect("associated owner environment is source mutable");
            }
            (crate::types::store::StaticArgument::Value(_), crate::types::store::StaticArgument::Value(expected_val)) if actual_arg != expected_arg => {
                direct_env
                    .bind_value(parameter, *expected_val)
                    .expect("associated owner environment is source mutable");
            }
            (a, b) if a == b => {}
            _ => {
                all_directly_bound = false;
                break;
            }
        }
    }
    if all_directly_bound {
        let specialized = TypeView::new(value_type, direct_env).materialize(ctx.store);
        if matches!(
            ctx.store.get(specialized),
            TypeData::ExactCase { enum_type, .. } if *enum_type == expected_type
        ) {
            return Some(specialized);
        }
    }

    let mut inference = InferenceCoordinator::new();
    let frame = inference.root_frame();
    let mut type_substitution = std::collections::HashMap::new();
    let mut row_substitution = std::collections::HashMap::new();
    for (parameter, argument) in owner_parameters.into_iter().zip(actual_arguments.iter()) {
        let kind = ctx.store.type_parameter(parameter).kind;
        match (kind, argument) {
            (KindId::RECORD_ROW, crate::types::store::StaticArgument::RecordRow(_)) => {
                let row_variable = inference.fresh_record_row_variable_in_frame(frame);
                inference.bind_record_row_parameter(frame, parameter, row_variable);
                row_substitution.insert(parameter, row_variable);
            }
            (KindId::RECORD_ROW, _) => return None,
            (_, crate::types::store::StaticArgument::Term(argument)) if matches!(ctx.store.get(*argument), TypeData::Parameter(actual_parameter) if *actual_parameter == parameter) =>
            {
                let variable = inference.fresh_variable_in_frame(frame, kind);
                type_substitution.insert(parameter, InferenceTerm::Var(variable));
            }
            (_, crate::types::store::StaticArgument::Term(_)) => {}
            (_, crate::types::store::StaticArgument::RecordRow(_)) => return None,
            (_, crate::types::store::StaticArgument::DynamicType | crate::types::store::StaticArgument::Value(_)) => {}
        }
    }

    let actual_term = inference.type_id_to_inference_with_rows(enum_type, &type_substitution, &row_substitution, ctx.store);
    let expected_term = inference.type_id_to_inference_with_rows(expected_type, &Default::default(), &Default::default(), ctx.store);
    inference.add_constraint(
        InferenceRelation::Equivalent(actual_term.clone(), expected_term),
        ConstraintOrigin::Explicit,
        None,
    );
    if !matches!(
        inference.solve_with_control(ctx.store, &ctx.hierarchy, &ctx.control),
        InferenceOutcome::Solved(_)
    ) {
        return None;
    }

    let specialized_case = InferenceTerm::ExactCase {
        variant,
        enum_type: Box::new(actual_term),
    };
    let specialized = inference.materialize(&specialized_case, ctx.store).ok()?;
    matches!(
        ctx.store.get(specialized),
        TypeData::ExactCase { enum_type, .. } if *enum_type == expected_type
    )
    .then_some(specialized)
}

/// Returns whether `ty` contains any type parameter satisfying `predicate`.
pub(crate) fn type_contains_parameter_matching(store: &TypeStore, ty: TypeId, predicate: &impl Fn(crate::types::id::TypeParameterId) -> bool) -> bool {
    fn static_arg_matches(store: &TypeStore, arg: crate::types::store::StaticArgument, predicate: &impl Fn(crate::types::id::TypeParameterId) -> bool) -> bool {
        match arg {
            crate::types::store::StaticArgument::Term(inner) => type_contains_parameter_matching(store, inner, predicate),
            crate::types::store::StaticArgument::RecordRow(row_id) => {
                let row = store.record_row(row_id);
                row.fields.iter().any(|field| type_contains_parameter_matching(store, field.ty, predicate))
                    || match row.tail {
                        crate::types::row::RecordRowTail::Closed => false,
                        crate::types::row::RecordRowTail::Parameter(param) => predicate(param),
                        crate::types::row::RecordRowTail::Projection(proj) => type_contains_parameter_matching(store, proj, predicate),
                        crate::types::row::RecordRowTail::Anonymous(crate::types::row::AnonymousRecordRemainder::Unconstrained { key_type }) => {
                            type_contains_parameter_matching(store, key_type, predicate)
                        }
                        crate::types::row::RecordRowTail::Anonymous(crate::types::row::AnonymousRecordRemainder::Typed { key_type, value_type }) => {
                            type_contains_parameter_matching(store, key_type, predicate) || type_contains_parameter_matching(store, value_type, predicate)
                        }
                    }
            }
            crate::types::store::StaticArgument::DynamicType | crate::types::store::StaticArgument::Value(_) => false,
        }
    }

    match store.get(ty) {
        TypeData::Parameter(param) => predicate(*param),
        TypeData::Applied { origin, arguments } => {
            type_contains_parameter_matching(store, *origin, predicate) || arguments.iter().any(|&arg| static_arg_matches(store, arg, predicate))
        }
        TypeData::StaticApplication { arguments, .. } => arguments.iter().any(|&arg| static_arg_matches(store, arg, predicate)),
        TypeData::StaticData(term) => term.arguments.iter().any(|&arg| static_arg_matches(store, arg, predicate)),
        TypeData::ExactCase { enum_type, .. } => type_contains_parameter_matching(store, *enum_type, predicate),
        TypeData::Union(members) | TypeData::Intersection(members) => members.iter().any(|&member| type_contains_parameter_matching(store, member, predicate)),
        TypeData::Tuple(shape) => {
            shape.elements.iter().any(|elem| type_contains_parameter_matching(store, elem.ty, predicate))
                || matches!(
                    shape.positional_remainder,
                    crate::types::store::AnonymousTupleRemainder::Typed(inner) if type_contains_parameter_matching(store, inner, predicate)
                )
                || matches!(
                    shape.labeled_remainder,
                    crate::types::store::AnonymousTupleRemainder::Typed(inner) if type_contains_parameter_matching(store, inner, predicate)
                )
        }
        TypeData::Callable(callable) => {
            callable
                .parameters
                .iter()
                .any(|param| type_contains_parameter_matching(store, param.ty, predicate))
                || type_contains_parameter_matching(store, callable.return_type, predicate)
        }
        TypeData::Record(row_id) => static_arg_matches(store, crate::types::store::StaticArgument::RecordRow(*row_id), predicate),
        TypeData::Family(family_id) => store
            .get_family(*family_id)
            .members
            .iter()
            .any(|member| type_contains_parameter_matching(store, member.ty, predicate)),
        TypeData::AssociatedProjection(proj) => {
            type_contains_parameter_matching(store, proj.subject, predicate)
                || proj
                    .trait_ref
                    .arguments
                    .iter()
                    .any(|&arg| type_contains_parameter_matching(store, arg, predicate))
        }
        TypeData::TypePack(elems) | TypeData::TypePackConcat(elems) | TypeData::LabeledTypePackConcat(elems) => {
            elems.iter().any(|&elem| type_contains_parameter_matching(store, elem, predicate))
        }
        TypeData::OpenTypePack { fixed, remainder } => {
            fixed.iter().any(|&elem| type_contains_parameter_matching(store, elem, predicate))
                || matches!(
                    remainder,
                    crate::types::store::AnonymousTupleRemainder::Typed(inner) if type_contains_parameter_matching(store, *inner, predicate)
                )
        }
        TypeData::LabeledTypePack(elems) => elems.iter().any(|elem| type_contains_parameter_matching(store, elem.element, predicate)),
        TypeData::OpenLabeledTypePack { fixed, remainder } => {
            fixed.iter().any(|elem| type_contains_parameter_matching(store, elem.element, predicate))
                || matches!(
                    remainder,
                    crate::types::store::AnonymousTupleRemainder::Typed(inner) if type_contains_parameter_matching(store, *inner, predicate)
                )
        }
        TypeData::CompleteTypePack { positionals, labeled }
        | TypeData::TupleFromPacks { positionals, labeled }
        | TypeData::PackFromPacks { positionals, labeled } => {
            type_contains_parameter_matching(store, *positionals, predicate) || type_contains_parameter_matching(store, *labeled, predicate)
        }
        TypeData::CallableFromPacks {
            positionals,
            labeled,
            return_type,
        } => {
            type_contains_parameter_matching(store, *positionals, predicate)
                || type_contains_parameter_matching(store, *labeled, predicate)
                || type_contains_parameter_matching(store, *return_type, predicate)
        }
        _ => false,
    }
}

/// Specializes underconstrained `ExactCase` branch/exit values whose
/// enum-owner declaration parameters are unbound (not lexically in scope)
/// whenever sibling values of the same enum origin supply a unique non-unbound
/// argument at that parameter position.
///
/// Soundness invariant: lexically in-scope generic parameters (from enclosing
/// callables, classes, impls, traits, or the enum itself) are NEVER treated as
/// unbound and are NEVER replaced.
pub(crate) fn specialize_underconstrained_exact_cases(ctx: &mut CheckingContext<'_>, values: &mut [crate::types::evidence::TypeKnowledge]) {
    use crate::types::store::StaticArgument;
    if values.len() <= 1 {
        return;
    }

    fn collect_enum_apps(store: &TypeStore, ty: TypeId, out: &mut Vec<(TypeId, DeclarationId, Box<[StaticArgument]>, bool)>) {
        match store.get(ty).clone() {
            TypeData::Union(members) => {
                for &member in members.iter() {
                    collect_enum_apps(store, member, out);
                }
            }
            TypeData::ExactCase { variant, enum_type } => {
                let enum_decl = store.variant_identity(variant).owner.clone();
                if let TypeData::Applied { origin, arguments } = store.get(enum_type).clone() {
                    out.push((origin, enum_decl, arguments, true));
                }
            }
            TypeData::Applied { origin, arguments } => {
                if let Some(enum_decl) = store.nominal_origin_declaration(origin).cloned() {
                    out.push((origin, enum_decl, arguments, false));
                }
            }
            _ => {}
        }
    }

    let mut apps = Vec::new();
    for k in values.iter() {
        if let Some(ty) = k.ty() {
            collect_enum_apps(ctx.store, ty, &mut apps);
        }
    }
    if apps.is_empty() {
        return;
    }

    // Group candidate sibling arguments per (origin, enum_decl).
    let mut origins: Vec<(TypeId, DeclarationId)> = Vec::new();
    for (origin, enum_decl, app_args, is_exact) in &apps {
        let owner_params = ctx.store.type_parameters_for_owner(&TypeParameterOwner::Declaration(enum_decl.clone()));
        let has_unbound_param = owner_params.iter().any(|&param| {
            !ctx.is_declaration_type_parameter_in_scope(param, enum_decl)
                && app_args.iter().any(|arg| match arg {
                    StaticArgument::Term(t) => type_contains_parameter_matching(ctx.store, *t, &|p| p == param),
                    _ => false,
                })
        });
        if (*is_exact || has_unbound_param) && !origins.iter().any(|(o, _)| o == origin) {
            origins.push((*origin, enum_decl.clone()));
        }
    }

    for (origin, enum_decl) in origins {
        let owner_params = ctx.store.type_parameters_for_owner(&TypeParameterOwner::Declaration(enum_decl.clone()));
        if owner_params.is_empty() {
            continue;
        }
        let unbound_owner_params: Vec<crate::types::id::TypeParameterId> = owner_params
            .iter()
            .copied()
            .filter(|&param| !ctx.is_declaration_type_parameter_in_scope(param, &enum_decl))
            .collect();
        if unbound_owner_params.is_empty() {
            continue;
        }
        let is_unbound = |param: crate::types::id::TypeParameterId| unbound_owner_params.contains(&param);
        let arg_has_unbound = |store: &TypeStore, arg: StaticArgument| -> bool {
            match arg {
                StaticArgument::Term(t) => type_contains_parameter_matching(store, t, &is_unbound),
                StaticArgument::RecordRow(row_id) => {
                    let row = store.record_row(row_id);
                    row.fields.iter().any(|f| type_contains_parameter_matching(store, f.ty, &is_unbound))
                        || matches!(row.tail, crate::types::row::RecordRowTail::Parameter(p) if is_unbound(p))
                }
                StaticArgument::DynamicType | StaticArgument::Value(_) => false,
            }
        };

        let mut unique_sibling_args: Vec<Option<StaticArgument>> = vec![None; owner_params.len()];
        for (pos, &param) in owner_params.iter().enumerate() {
            if !is_unbound(param) {
                continue;
            }
            let mut candidate: Option<StaticArgument> = None;
            let mut ambiguous = false;
            for (app_origin, _, app_args, _) in &apps {
                if *app_origin != origin || app_args.len() != owner_params.len() {
                    continue;
                }
                let arg = app_args[pos];
                if arg_has_unbound(ctx.store, arg) {
                    continue;
                }
                match candidate {
                    None => candidate = Some(arg),
                    Some(prev) if prev == arg => {}
                    Some(_) => {
                        ambiguous = true;
                        break;
                    }
                }
            }
            if !ambiguous {
                unique_sibling_args[pos] = candidate;
            }
        }
        if unique_sibling_args.iter().all(Option::is_none) {
            continue;
        }

        for k in values.iter_mut() {
            let Some(ty) = k.ty() else { continue };
            let (variant_opt, enum_type) = match ctx.store.get(ty).clone() {
                TypeData::ExactCase { variant, enum_type } => (Some(variant), enum_type),
                TypeData::Applied { .. } => (None, ty),
                _ => continue,
            };
            let TypeData::Applied {
                origin: case_origin,
                arguments,
            } = ctx.store.get(enum_type).clone()
            else {
                continue;
            };
            if case_origin != origin || arguments.len() != owner_params.len() {
                continue;
            }
            let mut new_args = arguments.to_vec();
            let mut changed = false;
            for (pos, arg) in new_args.iter_mut().enumerate() {
                let param = owner_params[pos];
                if !is_unbound(param) {
                    continue;
                }
                let Some(sibling_arg) = unique_sibling_args[pos] else {
                    continue;
                };
                let is_bare_unbound = match *arg {
                    StaticArgument::Term(t) => matches!(ctx.store.get(t), TypeData::Parameter(p) if *p == param),
                    StaticArgument::RecordRow(row_id) => {
                        let row = ctx.store.record_row(row_id);
                        row.fields.is_empty() && matches!(row.tail, crate::types::row::RecordRowTail::Parameter(p) if p == param)
                    }
                    StaticArgument::DynamicType | StaticArgument::Value(_) => false,
                };
                if is_bare_unbound {
                    *arg = sibling_arg;
                    changed = true;
                }
            }
            if changed {
                if let Ok(new_enum_type) = ctx.store.apply_static_form(origin, &new_args) {
                    let specialized = match variant_opt {
                        Some(variant) => {
                            let variant_id = ctx.store.variant_identity(variant).clone();
                            ctx.store.exact_case_type(&variant_id, new_enum_type).ok()
                        }
                        None => Some(new_enum_type),
                    };
                    if let Some(specialized) = specialized {
                        let ev_origin = k.origin().unwrap_or(crate::types::evidence::EvidenceOrigin::Syntax);
                        *k = match k.status() {
                            Some(crate::types::evidence::EvidenceStatus::Assumed) => crate::types::evidence::TypeKnowledge::assumed(specialized, ev_origin),
                            _ => crate::types::evidence::TypeKnowledge::established(specialized, ev_origin),
                        };
                    }
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::contains_any_type_parameter;
    use crate::identity::{DeclarationId, ModuleId};
    use crate::types::parameter::{TypeParameterData, TypeParameterOwner};
    use crate::types::row::RecordRowTail;
    use crate::types::type_lambda::ScopedTypeData;
    use crate::types::{KindId, TypeStore};

    fn owner(name: &str) -> DeclarationId {
        DeclarationId::new(ModuleId::universe_root(), name.into())
    }

    #[test]
    fn exact_rest_projection_distinguishes_element_and_lane_contracts() {
        use super::exact_rest_argument_types;
        use crate::dispatch::{CallableParameter, CallableParameterContract, CallableSignature, RestValueContractKnowledge};
        use crate::types::evidence::{EvidenceOrigin, TypeKnowledge, UnknownReason};
        use crate::types::store::{AnonymousTupleRemainder, LabeledTypePackElement, PackTypeElement};
        use telos_ast::ast::RestMode;
        use telos_common::selector::{Selector, SelectorSlot};

        let mut store = TypeStore::new();
        let int = store.nominal_type(owner("Int"));
        let string = store.nominal_type(owner("String"));
        let pack = store
            .pack(Box::new([PackTypeElement::unlabeled(int), PackTypeElement::labeled("name".into(), string)]))
            .unwrap();
        let knowledge = |ty| TypeKnowledge::assumed(ty, EvidenceOrigin::CallableSignature);
        let rest = |mode, contract| CallableParameter::new("rest", knowledge(int)).with_contract(CallableParameterContract::Rest { mode, contract });
        let fixed = CallableParameter::new("head", knowledge(string));
        let selector = |slots: Vec<SelectorSlot>| Selector::method("take", slots).unwrap();
        let signature = |parameters| CallableSignature::new(selector(vec![SelectorSlot::Positional]), parameters, knowledge(int));
        let exact = |store: &mut TypeStore, sig: &CallableSignature, slots| {
            exact_rest_argument_types(store, sig, &selector(slots)).map(|params| {
                assert!(params.iter().all(|p| p.rest == RestMode::None));
                params.into_iter().map(|p| p.ty).collect::<Vec<_>>()
            })
        };
        let p = SelectorSlot::Positional;
        let l = |name: &str| SelectorSlot::Label(name.into());

        let element = signature(vec![
            fixed.clone(),
            rest(RestMode::Complete, RestValueContractKnowledge::Element(knowledge(pack))),
        ]);
        let lane = signature(vec![fixed.clone(), rest(RestMode::Complete, RestValueContractKnowledge::Lane(pack))]);
        let slots = vec![p.clone(), p.clone(), l("name")];
        assert_eq!(exact(&mut store, &element, slots.clone()), Some(vec![string, pack, pack]));
        assert_eq!(exact(&mut store, &lane, slots.clone()), Some(vec![string, int, string]));
        assert_eq!(exact(&mut store, &lane, vec![p.clone()]), None, "required lane cannot be empty");
        assert_eq!(exact(&mut store, &lane, vec![p.clone(), p.clone(), l("wrong")]), None);
        assert_eq!(exact(&mut store, &lane, vec![p.clone(), p.clone(), p.clone(), l("name")]), None);

        let positional = store.type_pack(Box::new([int])).unwrap();
        let labeled = store
            .labeled_type_pack(Box::new([LabeledTypePackElement {
                label: "name".into(),
                element: string,
            }]))
            .unwrap();
        let split = signature(vec![
            fixed.clone(),
            rest(RestMode::Positional, RestValueContractKnowledge::Lane(positional)),
            rest(RestMode::Labeled, RestValueContractKnowledge::Lane(labeled)),
        ]);
        assert_eq!(exact(&mut store, &split, slots.clone()), Some(vec![string, int, string]));
        assert_eq!(exact(&mut store, &split, vec![p.clone(), p.clone()]), None);
        assert_eq!(exact(&mut store, &split, vec![p.clone(), l("name")]), None);

        let open = store
            .open_pack(
                Box::new([PackTypeElement::unlabeled(int)]),
                AnonymousTupleRemainder::Typed(string),
                AnonymousTupleRemainder::Unconstrained,
            )
            .unwrap();
        let open_sig = signature(vec![fixed.clone(), rest(RestMode::Complete, RestValueContractKnowledge::Lane(open))]);
        let any = store.any();
        assert_eq!(
            exact(&mut store, &open_sig, vec![p.clone(), p.clone(), p.clone(), l("extra")]),
            Some(vec![string, int, string, any])
        );
        assert_eq!(exact(&mut store, &open_sig, vec![p.clone()]), None);

        let unconstrained = signature(vec![fixed.clone(), rest(RestMode::Complete, RestValueContractKnowledge::Unconstrained)]);
        assert_eq!(exact(&mut store, &unconstrained, slots), Some(vec![string, any, any]));
        assert_eq!(exact(&mut store, &unconstrained, vec![p.clone()]), Some(vec![string]));
        let invalid = signature(vec![
            fixed,
            rest(RestMode::Complete, RestValueContractKnowledge::Invalid(UnknownReason::NoTypeEvidence)),
        ]);
        assert_eq!(exact(&mut store, &invalid, vec![p]), None);
    }

    #[test]
    fn runtime_template_classification_traverses_tuple_and_pack_lanes() {
        use super::contains_type_parameter_through_projections;
        use crate::types::store::{AnonymousTupleRemainder as Tail, LabeledTypePackElement};
        let mut store = TypeStore::new();
        let parameter = store.intern_type_parameter(TypeParameterData::new(TypeParameterOwner::Declaration(owner("Holder")), 0, "T", KindId::TYPE));
        let t = store.parameter_form(parameter);
        let concrete = store.nominal_type(owner("Int"));
        let pos = store.type_pack(Box::new([concrete, t])).unwrap();
        let lab = store
            .labeled_type_pack(Box::new([LabeledTypePackElement {
                label: "item".into(),
                element: t,
            }]))
            .unwrap();
        let complete = store.complete_type_pack(pos, lab).unwrap();
        let open_pos = store.open_type_pack(Box::new([concrete]), Tail::Typed(t)).unwrap();
        let open_lab = store.open_labeled_type_pack(Box::new([]), Tail::Typed(t)).unwrap();
        let open_complete = store.complete_type_pack(open_pos, open_lab).unwrap();
        let tuple = store.tuple_from_packs(open_pos, open_lab).unwrap();
        for ty in [pos, lab, complete, open_pos, open_lab, open_complete, tuple] {
            assert!(contains_type_parameter_through_projections(&store, ty), "{:?}", store.get(ty));
        }
        let closed_pos = store.type_pack(Box::new([concrete])).unwrap();
        let closed_lab = store.labeled_type_pack(Box::new([])).unwrap();
        let closed_complete = store.complete_type_pack(closed_pos, closed_lab).unwrap();
        assert!(!contains_type_parameter_through_projections(&store, closed_complete));
    }

    #[test]
    fn runtime_open_type_parameter_captured_by_type_lambda_is_detected() {
        let mut store = TypeStore::new();
        let parameter = store.intern_type_parameter(TypeParameterData::new(TypeParameterOwner::Declaration(owner("Holder")), 0, "T", KindId::TYPE));
        let parameter_form = store.parameter_form(parameter);
        let body = store.arena_mut().intern_scoped(ScopedTypeData::Free(parameter_form));
        let lambda = store.arena_mut().intern_lambda(Box::new([KindId::TYPE]), body, KindId::TYPE, None);
        let lambda = store.type_lambda(lambda);

        assert!(contains_any_type_parameter(&store, lambda));
    }

    #[test]
    fn lambda_bound_variable_is_not_runtime_open_by_itself() {
        let mut store = TypeStore::new();
        let body = store.arena_mut().intern_scoped(ScopedTypeData::Bound { depth: 0, index: 0 });
        let lambda = store.arena_mut().intern_lambda(Box::new([KindId::TYPE]), body, KindId::TYPE, None);
        let lambda = store.type_lambda(lambda);

        assert!(!contains_any_type_parameter(&store, lambda));
    }

    #[test]
    fn open_record_row_tail_is_runtime_open() {
        let mut store = TypeStore::new();
        let parameter = store.intern_type_parameter(TypeParameterData::new(
            TypeParameterOwner::Declaration(owner("Record")),
            0,
            "R",
            KindId::RECORD_ROW,
        ));
        let open = store
            .record_row_type_checked(Vec::new(), RecordRowTail::Parameter(parameter))
            .expect("valid open record row");
        let closed = store.record(Box::new([]));

        assert!(contains_any_type_parameter(&store, open));
        assert!(!contains_any_type_parameter(&store, closed));
    }
}
