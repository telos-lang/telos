//! Canonical inherent implementation fragment analysis, target resolution, and contribution publication.

use crate::checker::analysis_map::AnalysisMap;
use crate::checker::context::{CheckerControl, CheckingContext};
use crate::checker::declaration_signature::{
    CallableSyntaxRef, DelegationError, callable_id_for_syntax, delegated_accessor_contracts, delegated_member_visibility,
};
use crate::core_surface::universe_declaration;
use crate::db::ProductFingerprint;
use crate::declaration_type::DeclaredTypeState;
use crate::declarations::DeclarationTypeTable;
use crate::diagnostic::{DiagnosticCode, SemanticDiagnostic, SemanticSourceSpan};
use crate::identity::{CallableId, CallableOwnerId, ConformanceHeadId, DeclarationId, DispatchSide, ImplId, ModuleId};
use crate::signature::{CallableSemanticSignature, StaticCallContract};
use crate::surface::MemberVisibility;
use crate::traits::{InstantiatedTraitRequirement, TraitHeaderTable, TraitRef, TraitRefFormationError, TraitSurface, TraitSurfaceTable};
use crate::types::annotation::{
    GenericBinderSite, ScopedTypeResolver, TypeFormationOutcome, TypeFormationSite, TypeLevelBinding, TypeResolver, resolve_generic_signature,
    resolve_type_annotation, resolve_type_form, type_level_binding_for_parameter,
};
use crate::types::environment::TypeEnvironment;
use crate::types::evidence::{TypeKnowledge, UnknownReason};
use crate::types::id::{KindId, RecordRowId, TypeId, TypeParameterId};
use crate::types::instantiation::{GenericInstantiation, RowMaterializationMode, TypeMaterializationError, materialize_type};
use crate::types::outcome::{
    BlockReason, BudgetReport, CancellationToken, DiscoveryControl, DiscoveryStop, DynamicBoundaryObligation, QueryBudget, RelationOutcome,
};
use crate::types::parameter::{GenericConstraint, GenericParameterMode, GenericSignature, TypeParameterOwner, TypeTerm};
use crate::types::row::RecordRowTail;
use crate::types::store::{StaticArgument, TypeData, TypeStore};
use crate::types::substitution::TypeSubstitution;
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::hash::Hash;
use telos_ast::ast::{BehaviorMember, ImplDef, ImplMember, TypeAnnotationExpr};
use telos_native_meta::UniverseKey;
use telos_type_meta::allocation::{AllocationBudget, AllocationError};
use telos_type_meta::stable_hash::StableHasher;

/// Lists the conditional inherent members that are proven applicable for one
/// canonical receiver form. Terminal candidates are dropped, so this projection
/// is presentation-only (editor and hover surfaces). Semantic decisions must use
/// the proof-aware witness or dispatch resolvers, which keep terminal states.
pub fn receiver_effective_conditional_members(
    store: &mut TypeStore,
    hierarchy: &dyn crate::types::relation::TypeHierarchy,
    dispatch: &crate::dispatch::SurfaceDispatchResolver,
    receiver_type: TypeId,
    lookup_owner: &DeclarationId,
    side: DispatchSide,
    ambient_constraints: &[crate::types::parameter::GenericConstraint],
) -> Vec<(DeclarationId, ConditionalInherentMember)> {
    receiver_effective_conditional_members_with_outcomes(store, hierarchy, dispatch, receiver_type, lookup_owner, side, ambient_constraints)
        .into_iter()
        .filter_map(|(owner, member, applicability)| matches!(applicability, ImplApplicabilityResult::Applicable(_)).then_some((owner, member)))
        .collect()
}

/// Conditional members together with the proof state that made them visible
/// to the receiver query. `NotApplicable` candidates are omitted; terminal
/// outcomes remain available to proof-producing callers instead of becoming
/// indistinguishable from a missing member.
fn receiver_effective_conditional_members_with_outcomes(
    store: &mut TypeStore,
    hierarchy: &dyn crate::types::relation::TypeHierarchy,
    dispatch: &crate::dispatch::SurfaceDispatchResolver,
    receiver_type: TypeId,
    lookup_owner: &DeclarationId,
    side: DispatchSide,
    ambient_constraints: &[crate::types::parameter::GenericConstraint],
) -> Vec<(DeclarationId, ConditionalInherentMember, ImplApplicabilityResult)> {
    let mut selected = BTreeSet::new();
    let mut result = Vec::new();
    let ordinary_selectors = dispatch
        .dispatch_owners(hierarchy, lookup_owner, side)
        .into_iter()
        .filter_map(|owner| dispatch.surface(&owner.declaration).map(|surface| surface.surface(owner.side)))
        .flat_map(|surface| surface.callable_signatures.keys().cloned())
        .collect::<BTreeSet<_>>();

    let exact_variant = match store.get(receiver_type) {
        TypeData::ExactCase { variant, .. } => Some(store.variant_identity(*variant).clone()),
        _ => None,
    };
    if let Some(variant) = exact_variant
        && let Some(set) = dispatch.get_conditional_members(&InherentImplTarget::ExactEnumCase(variant.clone()))
    {
        for member in set.members.iter().filter(|member| member.callable.side == side) {
            let selector = member.callable.selector.clone();
            if selected.contains(&selector) {
                continue;
            }
            let applicability = check_impl_domain_applicability(store, hierarchy, &member.domain, receiver_type, receiver_type, ambient_constraints);
            if !matches!(applicability, ImplApplicabilityResult::NotApplicable) {
                selected.insert(selector);
                result.push((variant.owner.clone(), member.clone(), applicability));
            }
        }
    }

    let control = crate::checker::context::CheckerControl::default();
    for owner in dispatch.dispatch_owners(hierarchy, lookup_owner, side) {
        let Ok(receiver_spec) = crate::types::specialization::specialize_receiver_to_owner(store, hierarchy, receiver_type, &owner.declaration, &control)
        else {
            continue;
        };
        let owner_view = receiver_spec.path.last().map(|step| step.specialized_form).unwrap_or(receiver_type);
        let Some(set) = dispatch.get_conditional_members(&InherentImplTarget::Declaration(owner.declaration.clone())) else {
            continue;
        };
        for member in set.members.iter().filter(|member| member.callable.side == owner.side) {
            let selector = member.callable.selector.clone();
            if ordinary_selectors.contains(&selector) || selected.contains(&selector) {
                continue;
            }
            let applicability = check_impl_domain_applicability(store, hierarchy, &member.domain, receiver_type, owner_view, ambient_constraints);
            if !matches!(applicability, ImplApplicabilityResult::NotApplicable) {
                selected.insert(selector);
                result.push((owner.declaration.clone(), member.clone(), applicability));
            }
        }
    }

    result
}

/// One canonical inherent witness candidate for a source conformance plan.
/// The candidate may come from a direct/inherited dispatch surface or from a
/// proven C2 conditional member; explicit conformance members and trait
/// defaults are intentionally outside this query.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct EffectiveInherentWitness {
    pub callable: CallableId,
    pub signature: CallableSemanticSignature,
    pub visibility: MemberVisibility,
    pub owner: DeclarationId,
    pub conditional_impl: Option<ImplId>,
    pub applicability: Option<InherentImplSpecialization>,
    pub conditional_domain: Option<Arc<InherentImplDomain>>,
}

/// Candidate identity and applicability selected by exact inherent witness
/// routing. Effective callable result semantics are deliberately excluded:
/// compatibility observes the selected callable's `CallableSignature`
/// separately.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct EffectiveWitnessRouteCandidate {
    pub callable: CallableId,
    pub visibility: MemberVisibility,
    pub owner: DeclarationId,
    pub conditional_impl: Option<ImplId>,
    pub applicability: Option<InherentImplSpecialization>,
    pub conditional_domain: Option<Arc<InherentImplDomain>>,
}

impl EffectiveWitnessRouteCandidate {
    pub fn with_signature(&self, signature: CallableSemanticSignature) -> EffectiveInherentWitness {
        EffectiveInherentWitness {
            callable: self.callable.clone(),
            signature,
            visibility: self.visibility,
            owner: self.owner.clone(),
            conditional_impl: self.conditional_impl.clone(),
            applicability: self.applicability.clone(),
            conditional_domain: self.conditional_domain.clone(),
        }
    }
}

/// Fingerprintable result of one exact inherent-witness route lookup.
///
/// `NotFound` is a first-class semantic fact: a later candidate appearing
/// must transition this product and invalidate only the conformance heads that
/// observed this exact route.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum EffectiveWitnessRouteFact {
    Candidate(EffectiveWitnessRouteCandidate),
    Deferred {
        candidate: EffectiveWitnessRouteCandidate,
        state: ConformanceCompleteness,
    },
    NotFound,
    Terminal(ConformanceCompleteness),
}

/// Operational terminal from route evaluation that must not be cached as a
/// semantic lookup result.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum EffectiveWitnessRouteTerminal {
    Cancelled,
    BudgetExceeded(BudgetReport),
    InternalFailure(Box<str>),
}

/// Resolves one exact inherent witness route without consulting effective
/// callable signatures. Route existence is owned by dispatch/conditional
/// applicability; body-derived result semantics are observed separately by
/// the conformance-plan consumer.
pub fn resolve_effective_inherent_witness_route(
    store: &mut TypeStore,
    hierarchy: &dyn TypeHierarchy,
    dispatch: &crate::dispatch::SurfaceDispatchResolver,
    receiver_type: TypeId,
    lookup_owner: &DeclarationId,
    selector: &telos_common::selector::Selector,
    side: DispatchSide,
    ambient_constraints: &[GenericConstraint],
) -> Result<EffectiveWitnessRouteFact, EffectiveWitnessRouteTerminal> {
    // The first candidate that is not proven `NotApplicable` decides the
    // selector, so a terminal state blocks every lower-precedence candidate.
    let conditional = receiver_effective_conditional_members_with_outcomes(store, hierarchy, dispatch, receiver_type, lookup_owner, side, ambient_constraints);
    if let Some((owner, member, applicability)) = conditional
        .into_iter()
        .find(|(_, member, _)| member.callable.selector == *selector && member.callable.side == side)
    {
        let candidate = EffectiveWitnessRouteCandidate {
            callable: member.callable,
            visibility: member.visibility,
            owner,
            conditional_impl: Some(member.impl_id),
            applicability: None,
            conditional_domain: Some(member.domain),
        };
        return match applicability {
            ImplApplicabilityResult::Applicable(applicability) => {
                let mut candidate = candidate;
                candidate.applicability = Some(applicability);
                Ok(EffectiveWitnessRouteFact::Candidate(candidate))
            }
            ImplApplicabilityResult::Cancelled => Err(EffectiveWitnessRouteTerminal::Cancelled),
            ImplApplicabilityResult::BudgetExceeded(report) => Err(EffectiveWitnessRouteTerminal::BudgetExceeded(report)),
            ImplApplicabilityResult::InternalFailure(message) => Err(EffectiveWitnessRouteTerminal::InternalFailure(message.into_boxed_str())),
            terminal => Ok(EffectiveWitnessRouteFact::Deferred {
                candidate,
                state: applicability_to_completeness(terminal),
            }),
        };
    }

    if let Some(callable) = dispatch.resolve_callable_id(hierarchy, lookup_owner, side, selector)
        && let Some(owner) = callable.try_declaration_owner().cloned()
    {
        let visibility = dispatch
            .surface(&owner)
            .and_then(|surface| surface.surface(side).callable_visibility.get(selector))
            .copied()
            .unwrap_or_default();
        return Ok(EffectiveWitnessRouteFact::Candidate(EffectiveWitnessRouteCandidate {
            callable,
            visibility,
            owner,
            conditional_impl: None,
            applicability: None,
            conditional_domain: None,
        }));
    }

    Ok(EffectiveWitnessRouteFact::NotFound)
}

fn applicability_to_completeness(outcome: ImplApplicabilityResult) -> ConformanceCompleteness {
    match outcome {
        // `Ambiguous` evidence is not yet constructed by the generic proof; if it
        // ever is, it stays unresolved as an unknown instead of becoming absence.
        ImplApplicabilityResult::Ambiguous(_) => ConformanceCompleteness::Unknown(UnknownReason::InferenceAmbiguous),
        ImplApplicabilityResult::Incomplete(_) => ConformanceCompleteness::Incomplete { failures: Box::new([]) },
        ImplApplicabilityResult::CoherenceConflict(impls) => ConformanceCompleteness::CoherenceConflict(impls),
        ImplApplicabilityResult::Unknown(reason) => ConformanceCompleteness::Unknown(reason),
        ImplApplicabilityResult::Blocked(reason) => ConformanceCompleteness::Blocked(reason),
        ImplApplicabilityResult::Dynamic(obligation) => ConformanceCompleteness::Dynamic(obligation),
        ImplApplicabilityResult::Cancelled => ConformanceCompleteness::Cancelled,
        ImplApplicabilityResult::BudgetExceeded(report) => ConformanceCompleteness::BudgetExceeded(report),
        ImplApplicabilityResult::InternalFailure(message) => ConformanceCompleteness::InternalFailure(message.into_boxed_str()),
        ImplApplicabilityResult::Applicable(_) | ImplApplicabilityResult::NotApplicable => {
            ConformanceCompleteness::InternalFailure("non-terminal applicability was converted to terminal state".into())
        }
    }
}

/// Specializes a declaration-owned inherent witness through the exact
/// conformance target before comparing it with an instantiated requirement.
/// The callable identity remains declaration-owned; only its type view is
/// materialized in the conformance environment.
pub(crate) fn specialize_witness_signature(
    store: &mut TypeStore,
    hierarchy: &dyn TypeHierarchy,
    receiver: TypeId,
    owner: &DeclarationId,
    signature: CallableSemanticSignature,
) -> Result<CallableSemanticSignature, crate::types::specialization::ReceiverSpecializationFailure> {
    let specialization = crate::types::specialization::specialize_receiver_to_owner(store, hierarchy, receiver, owner, &CheckerControl::default())?;
    Ok(materialize_signature_in(store, &specialization.environment, signature))
}

/// Materializes every type fact of `signature` through `environment`.
///
/// A conditional inherent witness uses this a second time with its impl's
/// applicability environment, so impl-owned parameters reach the
/// conformance target's arguments.
pub(crate) fn materialize_signature_in(
    store: &mut TypeStore,
    environment: &crate::types::environment::TypeEnvironment,
    mut signature: CallableSemanticSignature,
) -> CallableSemanticSignature {
    let environment = environment.clone();
    let materialize_fact = |store: &mut TypeStore, fact: &mut crate::declaration_type::DeclaredTypeFact| {
        if let DeclaredTypeState::Known(TypeTerm::Canonical(ty)) = fact.state {
            fact.state = DeclaredTypeState::Known(TypeTerm::Canonical(
                crate::types::environment::TypeView::new(ty, environment.clone()).materialize(store),
            ));
        }
    };
    for parameter in &mut signature.parameters {
        materialize_fact(store, &mut parameter.declared_type);
        match &mut parameter.contract {
            crate::signature::ParameterContract::Fixed(fact) => materialize_fact(store, fact),
            crate::signature::ParameterContract::Rest { contract, .. } => match contract {
                crate::signature::RestValueContract::Element(fact) => materialize_fact(store, fact),
                crate::signature::RestValueContract::Lane(lane_id) => {
                    *lane_id = crate::types::environment::TypeView::new(*lane_id, environment.clone()).materialize(store);
                }
                crate::signature::RestValueContract::Unconstrained => {}
                crate::signature::RestValueContract::Invalid(_) => {}
            },
        }
    }
    materialize_fact(store, &mut signature.declared_return);
    if let Some(inferred) = &mut signature.inferred_return {
        *inferred = inferred.map_type(|ty| crate::types::environment::TypeView::new(ty, environment.clone()).materialize(store));
    }
    if let Some(generics) = &mut signature.generics {
        for constraint in &mut generics.constraints {
            let materialize_term = |store: &mut TypeStore, term: &mut TypeTerm| {
                if let TypeTerm::Canonical(ty) = term {
                    *ty = crate::types::environment::TypeView::new(*ty, environment.clone()).materialize(store);
                }
            };
            match constraint {
                crate::types::parameter::GenericConstraint::Subtype { lower, upper }
                | crate::types::parameter::GenericConstraint::Equivalent { left: lower, right: upper } => {
                    materialize_term(store, lower);
                    materialize_term(store, upper);
                }
                crate::types::parameter::GenericConstraint::Conforms { subject, trait_ref } => {
                    materialize_term(store, subject);
                    let mut new_args = trait_ref.arguments.clone();
                    for arg in new_args.iter_mut() {
                        *arg = crate::types::environment::TypeView::new(*arg, environment.clone()).materialize(store);
                    }
                    *trait_ref = crate::traits::TraitRef::new(trait_ref.declaration.clone(), new_args);
                }
            }
        }
    }
    signature
}

/// Explicit bijection mapping between impl type parameters and canonical target declaration parameters.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CoveringImplSubstitution {
    /// Mapping: impl-owned TypeParameterId -> declaration-owned TypeParameterId
    pub impl_to_decl: crate::ordered_map::OrderedMap<TypeParameterId, TypeParameterId>,
    /// Inverse: declaration-owned TypeParameterId -> impl-owned TypeParameterId
    pub decl_to_impl: crate::ordered_map::OrderedMap<TypeParameterId, TypeParameterId>,
}

impl CoveringImplSubstitution {
    pub(crate) fn clone_with_allocation_budget(&self, allocations: &mut AllocationBudget) -> Result<Self, AllocationError> {
        fn clone_map(
            map: &crate::ordered_map::OrderedMap<TypeParameterId, TypeParameterId>,
            allocations: &mut AllocationBudget,
        ) -> Result<crate::ordered_map::OrderedMap<TypeParameterId, TypeParameterId>, AllocationError> {
            let mut entries = allocations.vector(map.len())?;
            entries.extend(map.iter().map(|(key, value)| (*key, *value)));
            crate::ordered_map::OrderedMap::from_frozen_entries_with_allocation_budget(entries, allocations).map_err(|error| match error {
                crate::ordered_map::FrozenOrderedMapError::Allocation(error) => error,
                crate::ordered_map::FrozenOrderedMapError::DuplicateKey => AllocationError::Failed,
            })
        }

        Ok(Self {
            impl_to_decl: clone_map(&self.impl_to_decl, allocations)?,
            decl_to_impl: clone_map(&self.decl_to_impl, allocations)?,
        })
    }

    pub fn new(impl_to_decl: HashMap<TypeParameterId, TypeParameterId>, decl_to_impl: HashMap<TypeParameterId, TypeParameterId>) -> Self {
        Self {
            impl_to_decl: impl_to_decl.into_iter().collect::<BTreeMap<_, _>>().into(),
            decl_to_impl: decl_to_impl.into_iter().collect::<BTreeMap<_, _>>().into(),
        }
    }

    /// Converts the `impl_to_decl` map into a `TypeSubstitution` replacing impl parameter types with declaration parameter types.
    pub fn to_type_substitution(&self, store: &mut TypeStore) -> TypeSubstitution {
        let mut subst = TypeSubstitution::new();
        for (&impl_param, &decl_param) in &self.impl_to_decl {
            let decl_ty = store.parameter_form(decl_param);
            subst.bind(impl_param, decl_ty);
        }
        subst
    }

    /// Builds the canonical domain-aware instantiation for a covering head.
    /// Row parameters stay row identities and never pass through `TypeId`.
    pub fn to_instantiation(&self, store: &mut TypeStore) -> Result<GenericInstantiation, TypeMaterializationError> {
        let mut instantiation = GenericInstantiation::default();
        for (&impl_parameter, &declaration_parameter) in &self.impl_to_decl {
            if store.type_parameter(declaration_parameter).kind == KindId::RECORD_ROW {
                let row = store.record_row_checked(Vec::new(), RecordRowTail::Parameter(declaration_parameter))?;
                instantiation.bind_row(impl_parameter, row);
            } else {
                let declaration_form = store.parameter_form(declaration_parameter);
                instantiation.bind_type(impl_parameter, declaration_form);
            }
        }
        Ok(instantiation)
    }

    /// Builds the inverse instantiation used only while checking the source
    /// body of a covering impl member.
    pub fn to_body_instantiation(&self, store: &mut TypeStore) -> Result<GenericInstantiation, TypeMaterializationError> {
        let mut instantiation = GenericInstantiation::default();
        for (&declaration_parameter, &impl_parameter) in &self.decl_to_impl {
            if store.type_parameter(impl_parameter).kind == KindId::RECORD_ROW {
                let row = store.record_row_checked(Vec::new(), RecordRowTail::Parameter(impl_parameter))?;
                instantiation.bind_row(declaration_parameter, row);
            } else {
                instantiation.bind_type(declaration_parameter, store.parameter_form(impl_parameter));
            }
        }
        Ok(instantiation)
    }
}

use crate::types::relation::{TypeHierarchy, check_subtype_bounded};

/// First-class domain representing the specialized or constrained applicability scope of an inherent `impl` block.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct InherentImplDomain {
    pub impl_id: ImplId,
    pub target: InherentImplTarget,
    pub head_type: TypeId,
    pub generic_signature: Option<GenericSignature>,
    pub constraints: Box<[GenericConstraint]>,
}

/// Applicability regime of an inherent impl block.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum InherentImplApplicability {
    /// Unconditional non-generic target (e.g. `impl User`).
    Unconditional,
    /// Covering generic target (e.g. `impl<A, B> Pair<A, B>` or `impl<A, B> Pair<B, A>`).
    Covering(CoveringImplSubstitution),
    /// Receiver-specialized or constraint-conditioned target (e.g. `impl Point<Int>`, `impl<T> Pair<T, T>`, `impl<T> Point<T> where T <: Number`).
    Conditional(Arc<InherentImplDomain>),
}

/// Target of an inherent implementation block (nominal declaration or exact enum case).
#[derive(Clone, Debug, Eq, PartialEq, Hash, Ord, PartialOrd)]
pub enum InherentImplTarget {
    Declaration(DeclarationId),
    ExactEnumCase(VariantId),
}

impl InherentImplTarget {
    pub fn declaration(&self) -> &DeclarationId {
        match self {
            InherentImplTarget::Declaration(id) => id,
            InherentImplTarget::ExactEnumCase(variant_id) => &variant_id.owner,
        }
    }

    pub fn to_callable_owner(&self) -> CallableOwnerId {
        match self {
            InherentImplTarget::Declaration(id) => CallableOwnerId::Declaration(id.clone()),
            InherentImplTarget::ExactEnumCase(variant_id) => CallableOwnerId::Variant(variant_id.clone()),
        }
    }
}

impl From<InherentImplTarget> for CallableOwnerId {
    fn from(target: InherentImplTarget) -> Self {
        match target {
            InherentImplTarget::Declaration(id) => CallableOwnerId::Declaration(id),
            InherentImplTarget::ExactEnumCase(variant_id) => CallableOwnerId::Variant(variant_id),
        }
    }
}

/// Result of resolving the target of an inherent impl block.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ResolvedInherentImplTarget {
    pub id: ImplId,
    pub target: InherentImplTarget,
    pub target_type: TypeId,
    pub generic_signature: Option<GenericSignature>,
    pub applicability: InherentImplApplicability,
    pub source: SemanticSourceSpan,
    pub diagnostics: Box<[SemanticDiagnostic]>,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum StructuralBehaviorFamily {
    Tuple,
    Record,
}

impl StructuralBehaviorFamily {
    fn declaration(self) -> DeclarationId {
        universe_declaration(match self {
            Self::Tuple => UniverseKey::Tuple,
            Self::Record => UniverseKey::Record,
        })
    }
}

fn structural_behavior_family(store: &TypeStore, target: TypeId) -> Option<StructuralBehaviorFamily> {
    match store.get(target) {
        TypeData::Unit | TypeData::Tuple(_) | TypeData::TupleFromPacks { .. } => Some(StructuralBehaviorFamily::Tuple),
        TypeData::Record(_) => Some(StructuralBehaviorFamily::Record),
        _ => None,
    }
}

pub(crate) fn structural_behavior_owner(store: &TypeStore, target: TypeId) -> Option<DeclarationId> {
    structural_behavior_family(store, target).map(StructuralBehaviorFamily::declaration)
}

/// Canonical target identity shared by explicit conformance products.
///
/// This is deliberately separate from the inherent-implementation target
/// product. A conformance target identifies the declaration or exact enum case
/// whose head participates in ownership, lookup, and coherence; it does not
/// contribute ordinary behavior to that target.
#[derive(Clone, Debug, Eq, PartialEq, Hash, Ord, PartialOrd)]
pub enum ConformanceTarget {
    Declaration(DeclarationId),
    ExactEnumCase(crate::identity::VariantId),
}

impl ConformanceTarget {
    pub fn declaration(&self) -> &DeclarationId {
        match self {
            Self::Declaration(declaration) => declaration,
            Self::ExactEnumCase(variant) => &variant.owner,
        }
    }
}

/// Returns whether the source module is one of the two canonical owners that
/// may declare an explicit conformance.
pub fn conformance_is_authorized(source_module: &crate::identity::ModuleId, trait_ref: &TraitRef, target: &ConformanceTarget) -> bool {
    source_module == &trait_ref.declaration.module || source_module == &target.declaration().module
}

/// Resolved source conformance header produced before workspace publication.
///
/// The product contains only declaration provenance and exact head identity.
/// It intentionally contains no witness, default-selection, or completeness
/// claim; those belong to C4.P2.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ResolvedConformanceHead {
    pub head_id: ConformanceHeadId,
    pub impl_id: ImplId,
    pub source_module: crate::identity::ModuleId,
    pub trait_ref: TraitRef,
    pub target: ConformanceTarget,
    pub target_head: TypeId,
    pub generic_signature: Option<GenericSignature>,
    pub source: SemanticSourceSpan,
    pub eligible: bool,
    pub diagnostics: Box<[SemanticDiagnostic]>,
}

/// Static source contribution for one explicit conformance declaration.
///
/// This product is deliberately body-independent. `authorized` controls
/// eligibility for lookup; retaining an unauthorized contribution allows the
/// diagnostic and source layers to explain why it was excluded.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ConformanceContribution {
    pub head_id: ConformanceHeadId,
    pub impl_id: ImplId,
    pub source_module: crate::identity::ModuleId,
    pub trait_ref: TraitRef,
    pub target: ConformanceTarget,
    pub target_head: TypeId,
    pub generic_signature: Option<GenericSignature>,
    pub authorized: bool,
    pub eligible: bool,
    pub source: SemanticSourceSpan,
    pub diagnostics: Box<[SemanticDiagnostic]>,
}

/// A source conformance's associated-type binding before exact head
/// specialization. The RHS is formed in the source impl's generic scope.
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub enum AssociatedTypeBindingValue {
    Type(TypeId),
    /// An explicit `Dynamic` associated-type binding. This is a runtime
    /// boundary, not a canonical type or proof-producing semantic fact.
    Dynamic,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct AssociatedTypeBindingTemplate {
    pub requirement: crate::traits::AssociatedTypeRequirementId,
    pub value_template: AssociatedTypeBindingValue,
    pub source_impl: ImplId,
    pub source: SemanticSourceSpan,
}

/// A deterministic source binding failure retained for conformance
/// completeness and diagnostics.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub enum AssociatedTypeBindingFailureKind {
    Missing,
    Duplicate,
    Unknown,
    Invalid,
}

/// A deterministic source binding failure retained for conformance
/// completeness and diagnostics.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct AssociatedTypeBindingFailure {
    pub kind: AssociatedTypeBindingFailureKind,
    pub name: Box<str>,
    pub reason: Box<str>,
    pub source: SemanticSourceSpan,
    pub requirement: Option<crate::traits::AssociatedTypeRequirementId>,
}

/// Source-owned admission authority for one implementation declaration.
///
/// Witness selection is deliberately absent. This product answers only which
/// exact heads were admitted and which declaration-owned defects/associated
/// bindings belong to those heads. It can therefore survive witness-plan
/// reconsideration unchanged.
#[derive(Clone, Debug)]
pub struct ConformanceAdmissionProduct {
    pub source_impl: ImplId,
    pub heads: Box<[ConformanceHeadId]>,
    pub invalid_requirements: BTreeMap<ConformanceHeadId, BTreeSet<crate::traits::TraitRequirementId>>,
    pub invalid_members: BTreeSet<ConformanceHeadId>,
    pub associated_type_plans: BTreeMap<ConformanceHeadId, ConformanceAssociatedTypePlan>,
    pub fingerprint: ProductFingerprint,
}

impl ConformanceAdmissionProduct {
    fn fingerprint_parts(
        source_impl: &ImplId,
        heads: &[ConformanceHeadId],
        invalid_requirements: &BTreeMap<ConformanceHeadId, BTreeSet<crate::traits::TraitRequirementId>>,
        invalid_members: &BTreeSet<ConformanceHeadId>,
        associated_type_plans: &BTreeMap<ConformanceHeadId, ConformanceAssociatedTypePlan>,
    ) -> ProductFingerprint {
        let mut hasher = StableHasher::new();
        "ConformanceAdmissionProduct/v1".hash(&mut hasher);
        source_impl.hash(&mut hasher);
        heads.hash(&mut hasher);
        invalid_requirements.len().hash(&mut hasher);
        for (head, requirements) in invalid_requirements {
            head.hash(&mut hasher);
            requirements.hash(&mut hasher);
        }
        invalid_members.hash(&mut hasher);
        associated_type_plans.len().hash(&mut hasher);
        for (head, plan) in associated_type_plans {
            head.hash(&mut hasher);
            plan.fingerprint.hash(&mut hasher);
        }
        ProductFingerprint::from_fingerprint(crate::db::QueryFingerprint::new(hasher.finish128()))
    }

    pub fn new(
        source_impl: ImplId,
        mut heads: Vec<ConformanceHeadId>,
        invalid_requirements: BTreeMap<ConformanceHeadId, BTreeSet<crate::traits::TraitRequirementId>>,
        invalid_members: BTreeSet<ConformanceHeadId>,
        associated_type_plans: BTreeMap<ConformanceHeadId, ConformanceAssociatedTypePlan>,
    ) -> Self {
        heads.sort();
        heads.dedup();
        let fingerprint = Self::fingerprint_parts(&source_impl, &heads, &invalid_requirements, &invalid_members, &associated_type_plans);
        Self {
            source_impl,
            heads: heads.into_boxed_slice(),
            invalid_requirements,
            invalid_members,
            associated_type_plans,
            fingerprint,
        }
    }
}

/// Retained source-admission authority indexed by source implementation.
///
/// Head-indexed maps are projections of these products during a workspace
/// update; they are not independently retained semantic owners.
#[derive(Clone, Debug, Default)]
pub struct ConformanceAdmissionFacts {
    by_impl: BTreeMap<ImplId, ConformanceAdmissionProduct>,
}

impl ConformanceAdmissionFacts {
    pub fn from_head_facts(
        heads: impl IntoIterator<Item = ConformanceHeadId>,
        invalid_requirements: BTreeMap<ConformanceHeadId, BTreeSet<crate::traits::TraitRequirementId>>,
        invalid_members: BTreeSet<ConformanceHeadId>,
        associated_type_plans: BTreeMap<ConformanceHeadId, ConformanceAssociatedTypePlan>,
    ) -> Self {
        let mut head_sets = BTreeMap::<ImplId, Vec<ConformanceHeadId>>::new();
        for head in heads {
            head_sets.entry(head.source_impl.clone()).or_default().push(head);
        }
        for head in invalid_requirements.keys().chain(invalid_members.iter()).chain(associated_type_plans.keys()) {
            let entries = head_sets.entry(head.source_impl.clone()).or_default();
            if !entries.contains(head) {
                entries.push(head.clone());
            }
        }

        let mut by_impl = BTreeMap::new();
        for (source_impl, heads) in head_sets {
            let head_set = heads.iter().cloned().collect::<BTreeSet<_>>();
            let product_invalid_requirements = invalid_requirements
                .iter()
                .filter(|(head, _)| head_set.contains(*head))
                .map(|(head, requirements)| (head.clone(), requirements.clone()))
                .collect();
            let product_invalid_members = invalid_members.iter().filter(|head| head_set.contains(*head)).cloned().collect();
            let product_associated_type_plans = associated_type_plans
                .iter()
                .filter(|(head, _)| head_set.contains(*head))
                .map(|(head, plan)| (head.clone(), plan.clone()))
                .collect();
            let product = ConformanceAdmissionProduct::new(
                source_impl.clone(),
                heads,
                product_invalid_requirements,
                product_invalid_members,
                product_associated_type_plans,
            );
            by_impl.insert(source_impl, product);
        }
        Self { by_impl }
    }

    pub fn iter(&self) -> impl Iterator<Item = (&ImplId, &ConformanceAdmissionProduct)> {
        self.by_impl.iter()
    }

    pub fn get(&self, source_impl: &ImplId) -> Option<&ConformanceAdmissionProduct> {
        self.by_impl.get(source_impl)
    }

    pub fn invalid_requirements(&self) -> BTreeMap<ConformanceHeadId, BTreeSet<crate::traits::TraitRequirementId>> {
        self.by_impl
            .values()
            .flat_map(|product| {
                product
                    .invalid_requirements
                    .iter()
                    .map(|(head, requirements)| (head.clone(), requirements.clone()))
            })
            .collect()
    }

    pub fn invalid_members(&self) -> BTreeSet<ConformanceHeadId> {
        self.by_impl.values().flat_map(|product| product.invalid_members.iter().cloned()).collect()
    }

    pub fn associated_type_plans(&self) -> BTreeMap<ConformanceHeadId, ConformanceAssociatedTypePlan> {
        self.by_impl
            .values()
            .flat_map(|product| product.associated_type_plans.iter().map(|(head, plan)| (head.clone(), plan.clone())))
            .collect()
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ConformanceAssociatedTypePlan {
    pub impl_id: ImplId,
    pub bindings: AnalysisMap<crate::traits::AssociatedTypeRequirementId, AssociatedTypeBindingTemplate>,
    pub failures: Box<[AssociatedTypeBindingFailure]>,
    pub diagnostics: Box<[SemanticDiagnostic]>,
    pub fingerprint: ProductFingerprint,
}

impl ConformanceAssociatedTypePlan {
    pub fn empty(impl_id: ImplId, store: &TypeStore) -> Self {
        let mut plan = Self {
            impl_id,
            bindings: AnalysisMap::new(),
            failures: Box::new([]),
            diagnostics: Box::new([]),
            fingerprint: ProductFingerprint::default(),
        };
        plan.fingerprint = associated_type_plan_fingerprint(&plan, store);
        plan
    }

    pub(crate) fn from_frozen_parts(
        impl_id: ImplId,
        bindings: AnalysisMap<crate::traits::AssociatedTypeRequirementId, AssociatedTypeBindingTemplate>,
        failures: Box<[AssociatedTypeBindingFailure]>,
        diagnostics: Box<[SemanticDiagnostic]>,
        store: &TypeStore,
    ) -> Self {
        let mut plan = Self {
            impl_id,
            bindings,
            failures,
            diagnostics,
            fingerprint: ProductFingerprint::default(),
        };
        plan.fingerprint = crate::conformance_identity::associated_plan_fingerprint_uncached(&plan, store);
        plan
    }

    pub(crate) fn from_parts(
        impl_id: ImplId,
        bindings: AnalysisMap<crate::traits::AssociatedTypeRequirementId, AssociatedTypeBindingTemplate>,
        failures: Box<[AssociatedTypeBindingFailure]>,
        diagnostics: Box<[SemanticDiagnostic]>,
        store: &TypeStore,
    ) -> Self {
        Self::from_frozen_parts(impl_id, bindings, failures, diagnostics, store)
    }
}

/// Forms the source-owned associated binding product for one conformance.
/// Binding names are resolved against the exact trait surface; RHS types use
/// the impl-owned generic parameters and are not specialized here.
pub fn build_conformance_associated_type_plan(
    ctx: &mut CheckingContext<'_>,
    impl_id: &ImplId,
    impl_def: &ImplDef,
    trait_surface: &TraitSurface,
    generic_signature: Option<&GenericSignature>,
    trait_ref: &TraitRef,
    target_head: TypeId,
) -> ConformanceAssociatedTypePlan {
    let type_parameters = generic_signature
        .map(|signature| {
            signature
                .parameters
                .iter()
                .map(|&parameter| {
                    let name = ctx.store.type_parameter(parameter).name.to_string();
                    (name, type_level_binding_for_parameter(ctx.store, parameter))
                })
                .collect::<HashMap<_, _>>()
        })
        .unwrap_or_default();
    let parent = ctx.resolver.clone();
    let resolver = ScopedTypeResolver {
        parent: &parent,
        type_parameters,
    };
    let associated_type_context = trait_surface
        .associated_types
        .values()
        .map(|requirement| (requirement.name.to_string(), requirement.requirement.clone()))
        .collect::<BTreeMap<_, _>>();
    let generic_evidence = generic_signature.and_then(|sig| {
        let empty_surfaces = crate::traits::TraitSurfaceTable::new();
        let surfaces = ctx.conformance_semantics.map(|cs| cs.trait_surfaces).unwrap_or(&empty_surfaces);
        let owner = crate::types::parameter::TypeParameterOwner::Impl(impl_id.clone());
        crate::generic_evidence::GenericEvidenceEnvironment::try_from_constraints(&sig.constraints, owner, surfaces).ok()
    });
    let mut formation_site = TypeFormationSite::trait_member(
        ctx.current_module.clone(),
        trait_ref.declaration.clone(),
        DispatchSide::Instance,
        trait_ref.clone(),
        associated_type_context,
    )
    .with_self_type_override(target_head);
    if let Some(evidence) = generic_evidence {
        formation_site = formation_site.with_generic_evidence(evidence);
    }
    let conformance_source = SemanticSourceSpan::new(ctx.current_module.clone(), impl_def.range);
    let mut pending = BTreeMap::new();
    let mut bindings = BTreeMap::new();
    let mut seen_requirements = BTreeSet::new();
    let mut failures = Vec::new();
    let mut diagnostics = Vec::new();

    for member in &impl_def.members {
        let ImplMember::AssociatedTypeBinding(binding) = member else { continue };
        let member_source = SemanticSourceSpan::new(ctx.current_module.clone(), binding.range);
        let Some(requirement) = trait_surface.associated_type_by_name(&binding.name) else {
            let reason = if trait_surface.associated_types_by_name(&binding.name).nth(1).is_some() {
                format!(
                    "associated type `{}` is declared by more than one trait in the supertrait closure; the binding is ambiguous",
                    binding.name
                )
            } else {
                format!("associated type `{}` is not declared by the conformance trait", binding.name)
            };
            failures.push(AssociatedTypeBindingFailure {
                kind: AssociatedTypeBindingFailureKind::Unknown,
                name: binding.name.clone().into_boxed_str(),
                reason: reason.clone().into_boxed_str(),
                source: member_source.clone(),
                requirement: None,
            });
            diagnostics.push(SemanticDiagnostic::error_in(
                ctx.current_module.clone(),
                DiagnosticCode::AssociatedTypeUnknown,
                reason,
                binding.name_range,
            ));
            continue;
        };
        if !seen_requirements.insert(requirement.requirement.clone()) {
            let reason = format!("associated type `{}` is bound more than once", binding.name);
            failures.push(AssociatedTypeBindingFailure {
                kind: AssociatedTypeBindingFailureKind::Duplicate,
                name: binding.name.clone().into_boxed_str(),
                reason: reason.clone().into_boxed_str(),
                source: member_source.clone(),
                requirement: Some(requirement.requirement.clone()),
            });
            diagnostics.push(SemanticDiagnostic::error_in(
                ctx.current_module.clone(),
                DiagnosticCode::AssociatedTypeDuplicate,
                reason,
                binding.name_range,
            ));
            continue;
        }
        pending.insert(
            requirement.requirement.clone(),
            (binding.value.clone(), member_source, binding.name.clone().into_boxed_str()),
        );
    }

    for (requirement, (syntax, source, name)) in pending {
        let knowledge = resolve_type_annotation(ctx.store, ctx.declarations, &resolver, &formation_site, &syntax, &mut diagnostics);
        let value_template = match knowledge {
            TypeKnowledge::Known(evidence) => AssociatedTypeBindingValue::Type(evidence.ty()),
            TypeKnowledge::Dynamic(_) => AssociatedTypeBindingValue::Dynamic,
            TypeKnowledge::Unknown(_) => {
                let reason = format!("associated type `{name}` binding has no usable type");
                failures.push(AssociatedTypeBindingFailure {
                    kind: AssociatedTypeBindingFailureKind::Invalid,
                    name: name.clone(),
                    reason: reason.clone().into_boxed_str(),
                    source: source.clone(),
                    requirement: Some(requirement.clone()),
                });
                diagnostics.push(SemanticDiagnostic::error_in(
                    ctx.current_module.clone(),
                    DiagnosticCode::AssociatedTypeBindingInvalid,
                    reason,
                    syntax.range,
                ));
                continue;
            }
        };
        let AssociatedTypeBindingValue::Type(value_template) = value_template else {
            bindings.insert(
                requirement.clone(),
                AssociatedTypeBindingTemplate {
                    requirement: requirement.clone(),
                    value_template,
                    source_impl: impl_id.clone(),
                    source,
                },
            );
            continue;
        };
        if ctx.store.kind_of(value_template) != KindId::TYPE {
            let reason = format!("associated type `{name}` binding must have type kind");
            failures.push(AssociatedTypeBindingFailure {
                kind: AssociatedTypeBindingFailureKind::Invalid,
                name: name.clone(),
                reason: reason.clone().into_boxed_str(),
                source: source.clone(),
                requirement: Some(requirement.clone()),
            });
            diagnostics.push(SemanticDiagnostic::error_in(
                ctx.current_module.clone(),
                DiagnosticCode::AssociatedTypeBindingInvalid,
                reason,
                syntax.range,
            ));
            continue;
        }
        bindings.insert(
            requirement.clone(),
            AssociatedTypeBindingTemplate {
                requirement: requirement.clone(),
                value_template: AssociatedTypeBindingValue::Type(value_template),
                source_impl: impl_id.clone(),
                source,
            },
        );
    }

    normalize_source_associated_bindings(
        ctx,
        impl_id,
        trait_ref,
        target_head,
        trait_surface,
        &mut bindings,
        &mut failures,
        &mut diagnostics,
    );

    for requirement in trait_surface.associated_types.values() {
        if bindings.contains_key(&requirement.requirement) {
            continue;
        }
        let reason = format!("associated type `{}` has no conformance binding", requirement.name);
        failures.push(AssociatedTypeBindingFailure {
            kind: AssociatedTypeBindingFailureKind::Missing,
            name: requirement.name.clone(),
            reason: reason.clone().into_boxed_str(),
            source: conformance_source.clone(),
            requirement: Some(requirement.requirement.clone()),
        });
        diagnostics.push(SemanticDiagnostic::error_in(
            ctx.current_module.clone(),
            DiagnosticCode::AssociatedTypeMissing,
            reason,
            impl_def.range,
        ));
    }

    let mut plan = ConformanceAssociatedTypePlan {
        impl_id: impl_id.clone(),
        bindings: bindings.into(),
        failures: failures.into_boxed_slice(),
        diagnostics: diagnostics.into_boxed_slice(),
        fingerprint: ProductFingerprint::default(),
    };
    plan.fingerprint = associated_type_plan_fingerprint(&plan, ctx.store);
    plan
}

fn normalize_source_associated_bindings(
    ctx: &mut CheckingContext<'_>,
    impl_id: &ImplId,
    trait_ref: &TraitRef,
    target_head: TypeId,
    trait_surface: &TraitSurface,
    bindings: &mut BTreeMap<crate::traits::AssociatedTypeRequirementId, AssociatedTypeBindingTemplate>,
    failures: &mut Vec<AssociatedTypeBindingFailure>,
    diagnostics: &mut Vec<SemanticDiagnostic>,
) {
    // T5 owns staged binding publication and failure provenance, while T6
    // owns the only recursive canonical type/projection walk and cycle set.
    // Keep one immutable view of the pre-normalized graph so dependency
    // results are independent of source order.
    let source_plan = ConformanceAssociatedTypePlan {
        impl_id: impl_id.clone(),
        bindings: bindings.clone().into(),
        failures: Box::new([]),
        diagnostics: Box::new([]),
        fingerprint: ProductFingerprint::default(),
    };
    let requirements = bindings.keys().cloned().collect::<Vec<_>>();
    for requirement in requirements {
        let Some(binding) = bindings.get(&requirement).cloned() else { continue };
        let mut budget = QueryBudget::default();
        let cancel = CancellationToken::new();
        let mut normalization_context = crate::types::ProjectionNormalizationContext::new(
            crate::types::ProjectionNormalizationMode::SourceConformance {
                trait_ref,
                target: target_head,
                plan: &source_plan,
            },
            &mut budget,
            &cancel,
        );
        let AssociatedTypeBindingValue::Type(value_template) = binding.value_template else {
            continue;
        };
        let result = crate::types::normalize_type(ctx.store, value_template, &mut normalization_context);
        let normalized = match &result {
            crate::types::ProjectionNormalizationResult::Normalized(ty) | crate::types::ProjectionNormalizationResult::Symbolic(ty) => Some(*ty),
            crate::types::ProjectionNormalizationResult::Recursive => Some(value_template),
            crate::types::ProjectionNormalizationResult::Incomplete => None,
            _other => None,
        };
        if let Some(normalized) = normalized {
            if let Some(current) = bindings.get_mut(&requirement) {
                current.value_template = AssociatedTypeBindingValue::Type(normalized);
            }
        }
        let failure_reason = match &result {
            crate::types::ProjectionNormalizationResult::Recursive => {
                Some(format!("cyclic associated type binding involving requirement {}", requirement.index))
            }
            crate::types::ProjectionNormalizationResult::Incomplete => {
                Some(format!("associated type binding for requirement {} is incomplete", requirement.index))
            }
            crate::types::ProjectionNormalizationResult::Unknown(reason) => Some(format!("associated type binding normalization is unknown: {reason:?}")),
            crate::types::ProjectionNormalizationResult::Blocked(reason) => Some(format!("associated type binding normalization is blocked: {reason:?}")),
            crate::types::ProjectionNormalizationResult::Dynamic(obligation) => {
                Some(format!("associated type binding normalization crossed a dynamic boundary: {obligation:?}"))
            }
            crate::types::ProjectionNormalizationResult::Ambiguous(candidates) => Some(format!(
                "associated type binding normalization is ambiguous across {} candidates",
                candidates.len()
            )),
            crate::types::ProjectionNormalizationResult::Cancelled => Some("associated type binding normalization was cancelled".into()),
            crate::types::ProjectionNormalizationResult::BudgetExceeded(report) => {
                Some(format!("associated type binding normalization exceeded its budget: {report:?}"))
            }
            crate::types::ProjectionNormalizationResult::InternalFailure(message) => {
                Some(format!("associated type binding normalization failed internally: {message}"))
            }
            crate::types::ProjectionNormalizationResult::Normalized(_) | crate::types::ProjectionNormalizationResult::Symbolic(_) => None,
        };
        if let Some(reason) = failure_reason {
            let name = trait_surface
                .associated_type(&requirement)
                .map(|requirement| requirement.name.clone())
                .unwrap_or_else(|| "<unknown>".into());
            let source = bindings
                .get(&requirement)
                .map(|binding| binding.source.clone())
                .unwrap_or_else(|| SemanticSourceSpan::new(ctx.current_module.clone(), telos_common::range::SourceRange::default()));
            let source_range = source.range;
            failures.push(AssociatedTypeBindingFailure {
                kind: AssociatedTypeBindingFailureKind::Invalid,
                name,
                reason: reason.clone().into_boxed_str(),
                source,
                requirement: Some(requirement.clone()),
            });
            diagnostics.push(SemanticDiagnostic::error_in(
                ctx.current_module.clone(),
                DiagnosticCode::AssociatedTypeBindingInvalid,
                reason,
                source_range,
            ));
        }
    }
}

/// Normalizes a source conformance signature through its staged associated
/// binding plan. This consumes only the source plan; final exact evidence is
/// intentionally not consulted here.
pub fn normalize_source_signature(
    ctx: &mut CheckingContext<'_>,
    trait_ref: &TraitRef,
    target_head: TypeId,
    plan: &ConformanceAssociatedTypePlan,
    signature: CallableSemanticSignature,
) -> CallableSemanticSignature {
    normalize_source_signature_in_store(ctx.store, trait_ref, target_head, plan, signature)
}

fn normalize_source_signature_in_store(
    store: &mut TypeStore,
    trait_ref: &TraitRef,
    target_head: TypeId,
    plan: &ConformanceAssociatedTypePlan,
    mut signature: CallableSemanticSignature,
) -> CallableSemanticSignature {
    let normalize_fact = |store: &mut TypeStore, fact: &mut crate::declaration_type::DeclaredTypeFact| {
        if let DeclaredTypeState::Known(TypeTerm::Canonical(ty)) = &mut fact.state {
            let mut budget = QueryBudget::default();
            let cancel = CancellationToken::new();
            let mut normalization_context = crate::types::ProjectionNormalizationContext::new(
                crate::types::ProjectionNormalizationMode::SourceConformance {
                    trait_ref,
                    target: target_head,
                    plan: &*plan,
                },
                &mut budget,
                &cancel,
            );
            match crate::types::normalize_type(store, *ty, &mut normalization_context) {
                crate::types::ProjectionNormalizationResult::Normalized(normalized) | crate::types::ProjectionNormalizationResult::Symbolic(normalized) => {
                    *ty = normalized
                }
                _ => {}
            }
        }
    };
    for parameter in &mut signature.parameters {
        normalize_fact(store, &mut parameter.declared_type);
        if matches!(parameter.contract, crate::signature::ParameterContract::Fixed(_)) {
            parameter.contract = crate::signature::ParameterContract::Fixed(parameter.declared_type.clone());
        }
    }
    normalize_fact(store, &mut signature.declared_return);
    // A source witness's method bounds belong to the same staged associated
    // binding authority as its parameter and return facts. In particular,
    // an equality against Self::Item must retain the actual implementation
    // item binding inside the generic body. Preserve clause order, binders
    // and source shapes; do not consult global conformance candidates.
    if let Some(generics) = &mut signature.generics {
        let mut changed = false;
        for constraint in &mut generics.constraints {
            let mut budget = QueryBudget::default();
            let cancel = CancellationToken::new();
            let mut normalization = crate::types::ProjectionNormalizationContext::new(
                crate::types::ProjectionNormalizationMode::SourceConformance {
                    trait_ref,
                    target: target_head,
                    plan,
                },
                &mut budget,
                &cancel,
            );
            // Commit a whole clause or keep its original symbolic contract.
            if let Ok(normalized) = normalize_exact_trait_contract_constraint(store, constraint.clone(), &mut normalization) {
                if *constraint != normalized {
                    *constraint = normalized;
                    changed = true;
                }
            }
        }
        if changed && !generics.constraint_shapes.is_empty() {
            generics.constraint_shapes = generics
                .constraints
                .iter()
                .map(|constraint| crate::types::annotation::generic_constraint_shape(store, constraint))
                .collect::<Vec<_>>()
                .into_boxed_slice();
        }
    }
    if let Some(inferred_return) = &mut signature.inferred_return {
        *inferred_return = inferred_return.map_type(|ty| {
            let mut budget = QueryBudget::default();
            let cancel = CancellationToken::new();
            let mut normalization_context = crate::types::ProjectionNormalizationContext::new(
                crate::types::ProjectionNormalizationMode::SourceConformance {
                    trait_ref,
                    target: target_head,
                    plan: &*plan,
                },
                &mut budget,
                &cancel,
            );
            match crate::types::normalize_type(store, ty, &mut normalization_context) {
                crate::types::ProjectionNormalizationResult::Normalized(normalized) | crate::types::ProjectionNormalizationResult::Symbolic(normalized) => {
                    normalized
                }
                _ => ty,
            }
        });
    }
    signature
}

/// Normalizes source-owned trait requirement views through the staged
/// associated binding plan before witness selection. This is source-plan
/// authority only; exact conformance evidence is never requested here.
pub fn normalize_source_requirement_views(
    store: &mut TypeStore,
    trait_ref: &TraitRef,
    target_head: TypeId,
    plan: &ConformanceAssociatedTypePlan,
    views: &mut BTreeMap<crate::traits::TraitRequirementId, InstantiatedTraitRequirement>,
) {
    for view in views.values_mut() {
        view.signature = normalize_source_signature_in_store(store, trait_ref, target_head, plan, view.signature.clone());
    }
}

fn normalize_exact_requirement_signature(
    store: &mut TypeStore,
    trait_ref: &TraitRef,
    target: TypeId,
    associated_types: &AnalysisMap<crate::traits::AssociatedTypeRequirementId, ExactAssociatedTypeBinding>,
    index: &ConformanceIndex,
    plans: &ConformanceWitnessPlans,
    trait_surfaces: &TraitSurfaceTable,
    declarations: &DeclarationTypeTable,
    hierarchy: &dyn TypeHierarchy,
    signature: CallableSemanticSignature,
) -> Result<CallableSemanticSignature, crate::types::ProjectionNormalizationResult> {
    let mut budget = QueryBudget::default();
    let cancellation = CancellationToken::new();
    normalize_exact_requirement_signature_with_control(
        store,
        trait_ref,
        target,
        associated_types,
        index,
        plans,
        trait_surfaces,
        declarations,
        hierarchy,
        signature,
        &mut budget,
        &cancellation,
        0,
        &mut 0,
        false,
    )
}

fn normalize_exact_requirement_signature_with_control(
    store: &mut TypeStore,
    trait_ref: &TraitRef,
    target: TypeId,
    associated_types: &AnalysisMap<crate::traits::AssociatedTypeRequirementId, ExactAssociatedTypeBinding>,
    index: &ConformanceIndex,
    plans: &ConformanceWitnessPlans,
    trait_surfaces: &TraitSurfaceTable,
    declarations: &DeclarationTypeTable,
    hierarchy: &dyn TypeHierarchy,
    mut signature: CallableSemanticSignature,
    budget: &mut QueryBudget,
    cancellation: &CancellationToken,
    depth: u64,
    peak: &mut u16,
    preserve_relation_pairs: bool,
) -> Result<CallableSemanticSignature, crate::types::ProjectionNormalizationResult> {
    // An exact receiver does not instantiate the method's own quantifiers.
    // Keep their projection bounds available while specializing the signature.
    let method_evidence = signature
        .generics
        .as_ref()
        .map(|generics| {
            crate::generic_evidence::GenericEvidenceEnvironment::try_from_constraints(&generics.constraints, generics.owner.clone(), trait_surfaces)
        })
        .transpose()
        .map_err(|error| {
            crate::types::ProjectionNormalizationResult::InternalFailure(
                format!("generic requirement evidence construction failed: {error:?}").into_boxed_str(),
            )
        })?;
    let mut normalize = |store: &mut TypeStore, ty| {
        let mode = match &method_evidence {
            Some(evidence) => crate::types::ProjectionNormalizationMode::Generic {
                evidence,
                conformance_index: Some(index),
                witness_plans: Some(plans),
                trait_surfaces,
                derived_rules: None,
                declarations,
                hierarchy,
            },
            None => crate::types::ProjectionNormalizationMode::Exact {
                conformance_index: index,
                witness_plans: plans,
                trait_surfaces,
                derived_rules: None,
                declarations,
                hierarchy,
            },
        };
        let mut context = crate::types::ProjectionNormalizationContext::new(mode, budget, cancellation)
            .with_current_exact_evidence(target, trait_ref, associated_types)
            .with_proof_depth(depth, preserve_relation_pairs);
        let result = crate::types::normalize_type(store, ty, &mut context);
        *peak = (*peak).max(context.peak_depth);
        match result {
            crate::types::ProjectionNormalizationResult::Normalized(normalized) | crate::types::ProjectionNormalizationResult::Symbolic(normalized) => {
                Ok(normalized)
            }
            other => Err(other),
        }
    };
    let mut normalize_fact = |fact: &mut crate::declaration_type::DeclaredTypeFact| -> Result<(), crate::types::ProjectionNormalizationResult> {
        if let DeclaredTypeState::Known(TypeTerm::Canonical(ty)) = &mut fact.state {
            *ty = normalize(store, *ty)?;
        }
        Ok(())
    };
    for parameter in &mut signature.parameters {
        normalize_fact(&mut parameter.declared_type)?;
        if matches!(parameter.contract, crate::signature::ParameterContract::Fixed(_)) {
            parameter.contract = crate::signature::ParameterContract::Fixed(parameter.declared_type.clone());
        }
    }
    normalize_fact(&mut signature.declared_return)?;
    if let Some(inferred_return) = &mut signature.inferred_return {
        let mut failure = None;
        *inferred_return = inferred_return.map_type(|ty| match normalize(store, ty) {
            Ok(normalized) => normalized,
            Err(result) => {
                failure = Some(result);
                ty
            }
        });
        if let Some(failure) = failure {
            return Err(failure);
        }
    }
    Ok(signature)
}

/// Projects the current canonical callable result for one selected trait
/// default through the already-produced conformance proof. This is a
/// transient consumer view: it does not alter the trait surface, proof, or
/// callable-signature owner, and it never asks the conformance resolver to run
/// again.
pub(crate) fn project_inferred_trait_default_signature(
    store: &mut TypeStore,
    selection: &crate::trait_dispatch::TraitDispatchSelection,
    canonical_signature: &CallableSemanticSignature,
    trait_surfaces: &TraitSurfaceTable,
    conformance_index: &ConformanceIndex,
    witness_plans: &ConformanceWitnessPlans,
    declarations: &DeclarationTypeTable,
    hierarchy: &dyn TypeHierarchy,
) -> Option<CallableSemanticSignature> {
    canonical_signature.inferred_return.as_ref()?;
    let crate::trait_dispatch::TraitDispatchSelection { requirement, evidence, .. } = selection;
    let surface = trait_surfaces.get(&requirement.owner)?;
    let source_member = surface.get(requirement)?;
    if !source_member.default_present || source_member.callable != canonical_signature.callable {
        return None;
    }
    let mut member = source_member.clone();
    member.signature = canonical_signature.clone();

    match evidence {
        crate::generic_evidence::GenericConformanceEvidence::Exact(exact) => {
            let signature = member.instantiate(store, &exact.impl_environment).signature;
            normalize_exact_requirement_signature(
                store,
                &exact.exact_trait_ref,
                exact.exact_target,
                &exact.associated_types,
                conformance_index,
                witness_plans,
                trait_surfaces,
                declarations,
                hierarchy,
                signature,
            )
            .ok()
        }
        crate::generic_evidence::GenericConformanceEvidence::Derived(derived) => match &derived.origin {
            crate::generic_evidence::DerivedConformanceOrigin::ConditionalSource { exact_source } => {
                let signature = member.instantiate(store, &exact_source.impl_environment).signature;
                normalize_exact_requirement_signature(
                    store,
                    &exact_source.exact_trait_ref,
                    exact_source.exact_target,
                    &exact_source.associated_types,
                    conformance_index,
                    witness_plans,
                    trait_surfaces,
                    declarations,
                    hierarchy,
                    signature,
                )
                .ok()
            }
            crate::generic_evidence::DerivedConformanceOrigin::GuardedRule {
                rule,
                exact_subject,
                exact_trait_ref,
            } => {
                let impl_bindings = derived
                    .impl_bindings
                    .bindings()
                    .iter()
                    .map(|(parameter, ty)| (*parameter, *ty))
                    .collect::<HashMap<_, _>>();
                let environment = conformance_environment(store, Some(declarations), surface, exact_trait_ref, *exact_subject, &impl_bindings);
                let signature = member.instantiate(store, &environment).signature;
                Some(normalize_source_signature_in_store(
                    store,
                    exact_trait_ref,
                    *exact_subject,
                    &rule.associated_type_plan,
                    signature,
                ))
            }
        },
        crate::generic_evidence::GenericConformanceEvidence::Assumed(_) | crate::generic_evidence::GenericConformanceEvidence::CompilerDerived(_) => None,
    }
}

fn projection_result_to_conformance_resolution(result: crate::types::ProjectionNormalizationResult, impl_id: ImplId) -> ConformanceResolution {
    match result {
        crate::types::ProjectionNormalizationResult::Normalized(_)
        | crate::types::ProjectionNormalizationResult::Symbolic(_)
        | crate::types::ProjectionNormalizationResult::Incomplete
        | crate::types::ProjectionNormalizationResult::Recursive => ConformanceResolution::Incomplete(impl_id),
        crate::types::ProjectionNormalizationResult::Unknown(reason) => ConformanceResolution::Unknown(reason),
        crate::types::ProjectionNormalizationResult::Blocked(reason) => ConformanceResolution::Blocked(reason),
        crate::types::ProjectionNormalizationResult::Dynamic(obligation) => ConformanceResolution::Dynamic(obligation),
        crate::types::ProjectionNormalizationResult::Ambiguous(candidates) => ConformanceResolution::CoherenceConflict(candidates),
        crate::types::ProjectionNormalizationResult::Cancelled => ConformanceResolution::Cancelled,
        crate::types::ProjectionNormalizationResult::BudgetExceeded(report) => ConformanceResolution::BudgetExceeded(report),
        crate::types::ProjectionNormalizationResult::InternalFailure(message) => ConformanceResolution::InternalFailure(message),
    }
}

/// Portable semantic fingerprint of an associated-type plan. Every bound type
/// contributes its canonical structure, so the value is independent of the
/// arena numbering of the store that holds it.
pub fn associated_type_plan_fingerprint(plan: &ConformanceAssociatedTypePlan, store: &TypeStore) -> ProductFingerprint {
    crate::conformance_identity::associated_plan_fingerprint(plan, store)
}

impl ConformanceContribution {
    pub fn from_resolved(head: ResolvedConformanceHead, authorized: bool) -> Self {
        Self {
            head_id: head.head_id,
            impl_id: head.impl_id,
            source_module: head.source_module,
            trait_ref: head.trait_ref,
            target: head.target,
            target_head: head.target_head,
            generic_signature: head.generic_signature,
            authorized,
            eligible: head.eligible,
            source: head.source,
            diagnostics: head.diagnostics,
        }
    }

    pub fn is_lookup_eligible(&self) -> bool {
        self.authorized && self.eligible
    }
}

/// Exact application of one source conformance head to a target/TraitRef pair.
///
/// A head match says only that the declaration domain applies. It is not
/// conformance evidence and does not claim that any trait requirement is
/// satisfied.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ConformanceHeadMatch {
    pub head_id: ConformanceHeadId,
    pub impl_id: ImplId,
    pub exact_target: TypeId,
    pub exact_trait_ref: TraitRef,
    pub impl_bindings: HashMap<TypeParameterId, TypeId>,
}

/// Discovery is not a proof. A matching source whose exact application
/// cannot be formed remains a possible competitor, rather than disappearing
/// from the candidate set. Retain its trait application for relevance checks
/// during inherited-conformance discovery.
#[derive(Debug, Default)]
pub(crate) struct ConformanceDiscovery {
    pub(crate) matches: Vec<ConformanceHeadMatch>,
    pub(crate) unresolved: Vec<TraitRef>,
}

/// Source-level selection of one trait requirement. These templates retain
/// source identities and are specialized only when an exact head is queried.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum RequirementSelectionTemplate {
    ConformanceCallable {
        callable: CallableId,
    },
    InherentCallable {
        callable: CallableId,
        conditional_impl: Option<ImplId>,
        applicability: Option<InherentImplSpecialization>,
    },
    /// A conditional inherent candidate whose applicability is unresolved in
    /// the generic source plan. The exact evidence query decides the branch
    /// from the retained C2 domain and may use the independently valid
    /// fallback only when that domain is proven inapplicable.
    ConditionalInherent {
        candidate: EffectiveInherentWitness,
        pending: ConformanceCompleteness,
        fallback: Option<Box<RequirementSelectionTemplate>>,
    },
    DataComponent {
        component: crate::identity::DataComponentId,
        specialized_type: TypeId,
    },
    TraitDefault {
        callable: CallableId,
    },
}

/// Proof returned when a candidate satisfies one instantiated requirement.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct WitnessCompatibilityProof {
    pub requirement: crate::traits::TraitRequirementId,
    pub candidate: CallableId,
}

/// Refutation returned when a candidate cannot satisfy one requirement.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct WitnessMismatch {
    pub reason: Box<str>,
}

/// Bounded semantic result for witness compatibility. Terminal analysis
/// states remain visible to conformance completeness instead of being
/// silently treated as a source mismatch.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum WitnessCompatibility {
    Compatible(WitnessCompatibilityProof),
    Incompatible(WitnessMismatch),
    Unknown(UnknownReason),
    Blocked(BlockReason),
    Dynamic(DynamicBoundaryObligation),
    Cancelled,
    BudgetExceeded(BudgetReport),
    InternalFailure(Box<str>),
}

pub(crate) fn witness_compatibility_terminal_state(result: &WitnessCompatibility) -> Option<ConformanceCompleteness> {
    match result {
        WitnessCompatibility::Unknown(reason) => Some(ConformanceCompleteness::Unknown(reason.clone())),
        WitnessCompatibility::Blocked(reason) => Some(ConformanceCompleteness::Blocked(reason.clone())),
        WitnessCompatibility::Dynamic(obligation) => Some(ConformanceCompleteness::Dynamic(obligation.clone())),
        WitnessCompatibility::Cancelled => Some(ConformanceCompleteness::Cancelled),
        WitnessCompatibility::BudgetExceeded(report) => Some(ConformanceCompleteness::BudgetExceeded(report.clone())),
        WitnessCompatibility::InternalFailure(message) => Some(ConformanceCompleteness::InternalFailure(message.clone())),
        WitnessCompatibility::Compatible(_) | WitnessCompatibility::Incompatible(_) => None,
    }
}

fn witness_fact_type(fact: &crate::declaration_type::DeclaredTypeFact) -> Result<TypeId, WitnessCompatibility> {
    match &fact.state {
        DeclaredTypeState::Known(TypeTerm::Canonical(ty)) => Ok(*ty),
        DeclaredTypeState::Known(TypeTerm::SelfType(_) | TypeTerm::Infer(_)) => Err(WitnessCompatibility::Blocked(BlockReason::RecursiveFixpoint)),
        DeclaredTypeState::Unknown(reason) => Err(WitnessCompatibility::Unknown(reason.clone())),
        DeclaredTypeState::Dynamic(reason) => Err(WitnessCompatibility::Dynamic(DynamicBoundaryObligation {
            reason: format!("dynamic declaration fact: {reason:?}"),
        })),
    }
}

fn witness_signature_return_type(signature: &CallableSemanticSignature) -> Result<TypeId, WitnessCompatibility> {
    // A body may certify or refute its declared result, but never supplies
    // a missing declaration contract for structural witness compatibility.
    witness_fact_type(&signature.declared_return)
}

fn witness_parameter_contract(
    store: &mut TypeStore,
    hierarchy: &dyn TypeHierarchy,
    required: &crate::signature::ParameterContract,
    candidate: &crate::signature::ParameterContract,
    alpha: &TypeSubstitution,
    budget: &mut QueryBudget,
    cancel: &CancellationToken,
) -> Result<(), WitnessCompatibility> {
    use crate::signature::{ParameterContract, RestValueContract};
    let (
        ParameterContract::Rest {
            mode: required_mode,
            contract: required,
        },
        ParameterContract::Rest {
            mode: candidate_mode,
            contract: candidate,
        },
    ) = (required, candidate)
    else {
        return match (required, candidate) {
            (ParameterContract::Fixed(required), ParameterContract::Fixed(candidate)) => {
                let required = witness_fact_type(required)?;
                let candidate = alpha.apply(store, witness_fact_type(candidate)?);
                witness_relation_result(check_subtype_bounded(store, hierarchy, required, candidate, budget, cancel))
            }
            _ => Err(WitnessCompatibility::Incompatible(WitnessMismatch {
                reason: "witness parameter contract category differs".into(),
            })),
        };
    };
    if required_mode != candidate_mode {
        return Err(WitnessCompatibility::Incompatible(WitnessMismatch {
            reason: "witness parameter rest mode differs".into(),
        }));
    }
    match (required, candidate) {
        (RestValueContract::Unconstrained, RestValueContract::Unconstrained) => Ok(()),
        (RestValueContract::Element(required), RestValueContract::Element(candidate)) => {
            let required = witness_fact_type(required)?;
            let candidate = alpha.apply(store, witness_fact_type(candidate)?);
            witness_relation_result(check_subtype_bounded(store, hierarchy, required, candidate, budget, cancel))
        }
        (RestValueContract::Lane(required), RestValueContract::Lane(candidate)) => {
            let candidate = alpha.apply(store, *candidate);
            let (required_pos, candidate_pos) = match required_mode {
                telos_ast::ast::RestMode::Positional => (*required, candidate),
                telos_ast::ast::RestMode::Labeled | telos_ast::ast::RestMode::Complete => (
                    store
                        .project_positionals(*required)
                        .map_err(|_| WitnessCompatibility::Blocked(BlockReason::RecursiveFixpoint))?,
                    store
                        .project_positionals(candidate)
                        .map_err(|_| WitnessCompatibility::Blocked(BlockReason::RecursiveFixpoint))?,
                ),
                telos_ast::ast::RestMode::None => {
                    return Err(WitnessCompatibility::Incompatible(WitnessMismatch {
                        reason: "invalid rest mode".into(),
                    }));
                }
            };
            let (crate::types::store::TypeData::TypePack(required), crate::types::store::TypeData::TypePack(candidate)) =
                (store.get(required_pos).clone(), store.get(candidate_pos).clone())
            else {
                return Err(WitnessCompatibility::Blocked(BlockReason::RecursiveFixpoint));
            };
            if required.len() != candidate.len() {
                return Err(WitnessCompatibility::Incompatible(WitnessMismatch {
                    reason: "witness lane arity differs".into(),
                }));
            }
            for (&required, &candidate) in required.iter().zip(candidate.iter()) {
                witness_relation_result(check_subtype_bounded(store, hierarchy, required, candidate, budget, cancel))?;
            }
            Ok(())
        }
        _ => Err(WitnessCompatibility::Incompatible(WitnessMismatch {
            reason: "witness rest contract category differs".into(),
        })),
    }
}

fn witness_relation_result(outcome: RelationOutcome) -> Result<(), WitnessCompatibility> {
    match outcome.normalize_refutation() {
        RelationOutcome::Proven { .. } => Ok(()),
        RelationOutcome::Refuted(failure) => Err(WitnessCompatibility::Incompatible(WitnessMismatch {
            reason: format!("type relation refuted: {failure:?}").into_boxed_str(),
        })),
        RelationOutcome::DynamicBoundary(obligation) => Err(WitnessCompatibility::Dynamic(obligation)),
        RelationOutcome::Blocked(reason) => Err(WitnessCompatibility::Blocked(reason)),
        RelationOutcome::Cancelled => Err(WitnessCompatibility::Cancelled),
        RelationOutcome::BudgetExceeded(report) => Err(WitnessCompatibility::BudgetExceeded(report)),
        RelationOutcome::InternalFailure(message) => Err(WitnessCompatibility::InternalFailure(message.into_boxed_str())),
    }
}

fn witness_visibility_covers(required: MemberVisibility, candidate: MemberVisibility) -> bool {
    matches!(
        (required, candidate),
        (MemberVisibility::Public, MemberVisibility::Public)
            | (MemberVisibility::Protected, MemberVisibility::Public | MemberVisibility::Protected)
            | (
                MemberVisibility::Private,
                MemberVisibility::Public | MemberVisibility::Protected | MemberVisibility::Private
            )
            | (MemberVisibility::Internal, MemberVisibility::Internal)
            | (MemberVisibility::Module, MemberVisibility::Public | MemberVisibility::Module)
            | (MemberVisibility::Package, MemberVisibility::Public | MemberVisibility::Package)
    )
}

fn witness_generic_term(store: &mut TypeStore, substitution: &TypeSubstitution, term: &TypeTerm) -> Option<TypeTerm> {
    match term {
        TypeTerm::Canonical(ty) => Some(TypeTerm::Canonical(substitution.apply(store, *ty))),
        TypeTerm::SelfType(term) => Some(TypeTerm::SelfType(term.clone())),
        TypeTerm::Infer(_) => None,
    }
}

fn generic_constraint_exact(left: &crate::types::parameter::GenericConstraint, right: &crate::types::parameter::GenericConstraint) -> bool {
    match (left, right) {
        (
            crate::types::parameter::GenericConstraint::Subtype {
                lower: left_lower,
                upper: left_upper,
            },
            crate::types::parameter::GenericConstraint::Subtype {
                lower: right_lower,
                upper: right_upper,
            },
        ) => left_lower == right_lower && left_upper == right_upper,
        (
            crate::types::parameter::GenericConstraint::Equivalent {
                left: left_left,
                right: left_right,
            },
            crate::types::parameter::GenericConstraint::Equivalent {
                left: right_left,
                right: right_right,
            },
        ) => (left_left == right_left && left_right == right_right) || (left_left == right_right && left_right == right_left),
        (
            crate::types::parameter::GenericConstraint::Conforms {
                subject: left_subject,
                trait_ref: left_trait,
            },
            crate::types::parameter::GenericConstraint::Conforms {
                subject: right_subject,
                trait_ref: right_trait,
            },
        ) => left_subject == right_subject && left_trait == right_trait,
        _ => false,
    }
}

fn constraint_subtype_relation(store: &mut TypeStore, hierarchy: &dyn TypeHierarchy, lower: TypeId, upper: TypeId) -> Result<bool, WitnessCompatibility> {
    match check_subtype_bounded(store, hierarchy, lower, upper, &mut QueryBudget::default(), &CancellationToken::default()).normalize_refutation() {
        RelationOutcome::Proven { .. } => Ok(true),
        RelationOutcome::Refuted(_) => Ok(false),
        outcome => Err(witness_relation_result(outcome).expect_err("non-terminal relation outcome must be proven or refuted")),
    }
}

fn generic_constraint_implied(
    store: &mut TypeStore,
    hierarchy: &dyn TypeHierarchy,
    required_constraints: &[crate::types::parameter::GenericConstraint],
    candidate_constraint: &crate::types::parameter::GenericConstraint,
) -> Result<bool, WitnessCompatibility> {
    if required_constraints
        .iter()
        .any(|required| generic_constraint_exact(required, candidate_constraint))
    {
        return Ok(true);
    }
    let crate::types::parameter::GenericConstraint::Subtype {
        lower: candidate_lower,
        upper: candidate_upper,
    } = candidate_constraint
    else {
        return Ok(false);
    };
    let (TypeTerm::Canonical(candidate_lower), TypeTerm::Canonical(candidate_upper)) = (candidate_lower, candidate_upper) else {
        return Ok(false);
    };
    for required in required_constraints {
        match required {
            crate::types::parameter::GenericConstraint::Subtype {
                lower: required_lower,
                upper: required_upper,
            } => {
                let (TypeTerm::Canonical(required_lower), TypeTerm::Canonical(required_upper)) = (required_lower, required_upper) else {
                    continue;
                };
                if required_lower == candidate_lower && constraint_subtype_relation(store, hierarchy, *required_upper, *candidate_upper)? {
                    return Ok(true);
                }
            }
            crate::types::parameter::GenericConstraint::Equivalent {
                left: required_left,
                right: required_right,
            } => {
                let (TypeTerm::Canonical(required_left), TypeTerm::Canonical(required_right)) = (required_left, required_right) else {
                    continue;
                };
                let implied_upper = if required_left == candidate_lower {
                    Some(*required_right)
                } else if required_right == candidate_lower {
                    Some(*required_left)
                } else {
                    None
                };
                if let Some(implied_upper) = implied_upper
                    && constraint_subtype_relation(store, hierarchy, implied_upper, *candidate_upper)?
                {
                    return Ok(true);
                }
            }
            crate::types::parameter::GenericConstraint::Conforms { .. } => {}
        }
    }
    Ok(false)
}

fn witness_generic_contract(
    store: &mut TypeStore,
    hierarchy: &dyn TypeHierarchy,
    required: &Option<GenericSignature>,
    candidate: &Option<GenericSignature>,
) -> Result<(), WitnessCompatibility> {
    match (required, candidate) {
        (None, None) => Ok(()),
        (Some(_), None) | (None, Some(_)) => Err(WitnessCompatibility::Incompatible(WitnessMismatch {
            reason: "witness generic arity does not match the requirement".into(),
        })),
        (Some(required), Some(candidate)) => {
            if required.parameter_count() != candidate.parameter_count() {
                return Err(WitnessCompatibility::Incompatible(WitnessMismatch {
                    reason: "witness generic kind contract does not match the requirement".into(),
                }));
            }
            for (&required_parameter, &candidate_parameter) in required.parameters.iter().zip(candidate.parameters.iter()) {
                let required_kind = required
                    .parameter_kinds
                    .get(required_parameter.index())
                    .copied()
                    .unwrap_or_else(|| store.type_parameter(required_parameter).kind);
                let candidate_kind = candidate
                    .parameter_kinds
                    .get(candidate_parameter.index())
                    .copied()
                    .unwrap_or_else(|| store.type_parameter(candidate_parameter).kind);
                if required_kind != candidate_kind {
                    return Err(WitnessCompatibility::Incompatible(WitnessMismatch {
                        reason: "witness generic kind contract does not match the requirement".into(),
                    }));
                }
            }
            if candidate.constraints.is_empty() {
                return Ok(());
            }
            if required.constraints.is_empty() || candidate.constraints.len() > required.constraints.len() {
                return Err(WitnessCompatibility::Incompatible(WitnessMismatch {
                    reason: "witness generic contract strengthens caller constraints".into(),
                }));
            }
            let mut alpha = TypeSubstitution::new();
            for (&required_parameter, &candidate_parameter) in required.parameters.iter().zip(candidate.parameters.iter()) {
                alpha.bind(candidate_parameter, store.parameter_form(required_parameter));
            }
            let candidate_constraints = candidate
                .constraints
                .iter()
                .map(|constraint| match constraint {
                    crate::types::parameter::GenericConstraint::Subtype { lower, upper } => Ok(crate::types::parameter::GenericConstraint::Subtype {
                        lower: witness_generic_term(store, &alpha, lower).ok_or(WitnessCompatibility::Blocked(BlockReason::RecursiveFixpoint))?,
                        upper: witness_generic_term(store, &alpha, upper).ok_or(WitnessCompatibility::Blocked(BlockReason::RecursiveFixpoint))?,
                    }),
                    crate::types::parameter::GenericConstraint::Equivalent { left, right } => Ok(crate::types::parameter::GenericConstraint::Equivalent {
                        left: witness_generic_term(store, &alpha, left).ok_or(WitnessCompatibility::Blocked(BlockReason::RecursiveFixpoint))?,
                        right: witness_generic_term(store, &alpha, right).ok_or(WitnessCompatibility::Blocked(BlockReason::RecursiveFixpoint))?,
                    }),
                    crate::types::parameter::GenericConstraint::Conforms { subject, trait_ref } => {
                        let subject = witness_generic_term(store, &alpha, subject).ok_or(WitnessCompatibility::Blocked(BlockReason::RecursiveFixpoint))?;
                        let mut new_args = Vec::with_capacity(trait_ref.arguments.len());
                        for &arg in trait_ref.arguments.iter() {
                            let term = witness_generic_term(store, &alpha, &crate::types::parameter::TypeTerm::Canonical(arg))
                                .ok_or(WitnessCompatibility::Blocked(BlockReason::RecursiveFixpoint))?;
                            let crate::types::parameter::TypeTerm::Canonical(ty) = term else {
                                return Err(WitnessCompatibility::Blocked(BlockReason::RecursiveFixpoint));
                            };
                            new_args.push(ty);
                        }
                        Ok(crate::types::parameter::GenericConstraint::Conforms {
                            subject,
                            trait_ref: crate::traits::TraitRef::new(trait_ref.declaration.clone(), new_args.into_boxed_slice()),
                        })
                    }
                })
                .collect::<Result<Vec<_>, WitnessCompatibility>>()?;
            for candidate_constraint in &candidate_constraints {
                if !generic_constraint_implied(store, hierarchy, &required.constraints, candidate_constraint)? {
                    return Err(WitnessCompatibility::Incompatible(WitnessMismatch {
                        reason: "witness generic contract strengthens caller constraints".into(),
                    }));
                }
            }
            Ok(())
        }
    }
}

fn callable_generic_alpha_substitution(store: &mut TypeStore, required: &Option<GenericSignature>, candidate: &Option<GenericSignature>) -> TypeSubstitution {
    let mut substitution = TypeSubstitution::new();
    if let (Some(required), Some(candidate)) = (required, candidate) {
        for (&required_parameter, &candidate_parameter) in required.parameters.iter().zip(candidate.parameters.iter()) {
            substitution.bind(candidate_parameter, store.parameter_form(required_parameter));
        }
    }
    substitution
}

/// Checks the callable contract using the canonical bounded type relation.
/// The caller remains responsible for selecting the source kind; this helper
/// only answers whether one already-selected candidate is safe.
pub fn check_witness_compatibility(
    store: &mut TypeStore,
    hierarchy: &dyn TypeHierarchy,
    required: &crate::traits::InstantiatedTraitRequirement,
    candidate: &CallableSemanticSignature,
) -> WitnessCompatibility {
    check_witness_compatibility_with_visibility(store, hierarchy, required, candidate, MemberVisibility::Public)
}

/// Visibility-aware witness compatibility entry point used by source-plan
/// candidate selection.
pub fn check_witness_compatibility_with_visibility(
    store: &mut TypeStore,
    hierarchy: &dyn TypeHierarchy,
    required: &crate::traits::InstantiatedTraitRequirement,
    candidate: &CallableSemanticSignature,
    candidate_visibility: MemberVisibility,
) -> WitnessCompatibility {
    if required.signature.selector != candidate.selector
        || required.signature.side != candidate.side
        || required.signature.parameters.len() != candidate.parameters.len()
    {
        return WitnessCompatibility::Incompatible(WitnessMismatch {
            reason: "selector, dispatch side, or parameter count differs".into(),
        });
    }
    if !witness_visibility_covers(required.visibility, candidate_visibility) {
        return WitnessCompatibility::Incompatible(WitnessMismatch {
            reason: "witness visibility does not cover the trait requirement".into(),
        });
    }
    if let Err(result) = witness_generic_contract(store, hierarchy, &required.signature.generics, &candidate.generics) {
        return result;
    }
    let alpha = callable_generic_alpha_substitution(store, &required.signature.generics, &candidate.generics);
    let mut budget = QueryBudget::default();
    let cancel = CancellationToken::default();
    let abstract_trait = crate::traits::TraitRef::new(required.requirement.owner.clone(), Box::<[TypeId]>::default());
    for (required_parameter, candidate_parameter) in required.signature.parameters.iter().zip(candidate.parameters.iter()) {
        if let Err(result) = witness_parameter_contract(
            store,
            hierarchy,
            &required_parameter.contract,
            &candidate_parameter.contract,
            &alpha,
            &mut budget,
            &cancel,
        ) {
            return result;
        }
    }
    let candidate_return = match witness_signature_return_type(candidate) {
        Ok(ty) => ty,
        Err(result) => return result,
    };
    let candidate_return = alpha.apply(store, candidate_return);
    let required_return = match witness_signature_return_type(&required.signature) {
        Ok(ty) => ty,
        Err(result) => return result,
    };
    let candidate_return = match normalize_witness_type(store, candidate_return, &abstract_trait, &mut budget, &cancel) {
        Ok(result) => result,
        Err(result) => return result,
    };
    let required_return = match normalize_witness_type(store, required_return, &abstract_trait, &mut budget, &cancel) {
        Ok(result) => result,
        Err(result) => return result,
    };
    if let Err(result) = witness_relation_result(check_subtype_bounded(store, hierarchy, candidate_return, required_return, &mut budget, &cancel)) {
        return result;
    }
    WitnessCompatibility::Compatible(WitnessCompatibilityProof {
        requirement: required.requirement.clone(),
        candidate: candidate.callable.clone(),
    })
}

fn normalize_witness_type(
    store: &mut TypeStore,
    ty: TypeId,
    trait_ref: &crate::traits::TraitRef,
    budget: &mut QueryBudget,
    cancel: &CancellationToken,
) -> Result<TypeId, WitnessCompatibility> {
    let mut context = crate::types::ProjectionNormalizationContext::new(crate::types::ProjectionNormalizationMode::AbstractTrait { trait_ref }, budget, cancel);
    match crate::types::normalize_type(store, ty, &mut context) {
        crate::types::ProjectionNormalizationResult::Normalized(ty) => Ok(ty),
        crate::types::ProjectionNormalizationResult::Symbolic(ty) => Ok(ty),
        crate::types::ProjectionNormalizationResult::Incomplete | crate::types::ProjectionNormalizationResult::Recursive => {
            Err(WitnessCompatibility::Blocked(BlockReason::RecursiveFixpoint))
        }
        crate::types::ProjectionNormalizationResult::Unknown(reason) => Err(WitnessCompatibility::Unknown(reason)),
        crate::types::ProjectionNormalizationResult::Blocked(reason) => Err(WitnessCompatibility::Blocked(reason)),
        crate::types::ProjectionNormalizationResult::Dynamic(obligation) => Err(WitnessCompatibility::Dynamic(obligation)),
        crate::types::ProjectionNormalizationResult::Ambiguous(_) => Err(WitnessCompatibility::Unknown(UnknownReason::InferenceAmbiguous)),
        crate::types::ProjectionNormalizationResult::Cancelled => Err(WitnessCompatibility::Cancelled),
        crate::types::ProjectionNormalizationResult::BudgetExceeded(report) => Err(WitnessCompatibility::BudgetExceeded(report)),
        crate::types::ProjectionNormalizationResult::InternalFailure(message) => Err(WitnessCompatibility::InternalFailure(message)),
    }
}

/// Checks a data component as a getter witness without manufacturing a
/// callable identity or publishing a synthetic getter signature.
pub fn check_data_component_compatibility(
    store: &mut TypeStore,
    hierarchy: &dyn TypeHierarchy,
    required: &crate::traits::InstantiatedTraitRequirement,
    component_type: TypeId,
) -> WitnessCompatibility {
    if !matches!(required.signature.selector.kind, telos_common::selector::SelectorKind::Getter) || !required.signature.parameters.is_empty() {
        return WitnessCompatibility::Incompatible(WitnessMismatch {
            reason: "data components can satisfy getter requirements only".into(),
        });
    }
    let required_return = match witness_signature_return_type(&required.signature) {
        Ok(ty) => ty,
        Err(result) => return result,
    };
    match witness_relation_result(check_subtype_bounded(
        store,
        hierarchy,
        component_type,
        required_return,
        &mut QueryBudget::default(),
        &CancellationToken::default(),
    )) {
        Ok(()) => WitnessCompatibility::Compatible(WitnessCompatibilityProof {
            requirement: required.requirement.clone(),
            candidate: required.callable.clone(),
        }),
        Err(result) => result,
    }
}

/// Compatibility predicate retained for narrow callers that only need the
/// positive branch. New proof-producing consumers should use
/// [`check_witness_compatibility`].
pub fn witness_callable_is_compatible(
    store: &mut TypeStore,
    hierarchy: &dyn TypeHierarchy,
    required: &CallableSemanticSignature,
    candidate: &CallableSemanticSignature,
) -> bool {
    let requirement = crate::traits::InstantiatedTraitRequirement {
        requirement: crate::traits::TraitRequirementId::new(required.owner.clone(), required.selector.clone(), required.side),
        callable: required.callable.clone(),
        signature: required.clone(),
        visibility: MemberVisibility::Public,
        default_callable: None,
    };
    matches!(
        check_witness_compatibility(store, hierarchy, &requirement, candidate),
        WitnessCompatibility::Compatible(_)
    )
}

/// A requirement which prevented a source conformance from becoming complete.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct RequirementFailure {
    pub requirement: crate::traits::TraitRequirementId,
    pub reason: Box<str>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum ConformanceFailure {
    Behavioral(RequirementFailure),
    AssociatedType(AssociatedTypeBindingFailure),
}

/// Proof state of a source conformance witness plan.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum ConformanceCompleteness {
    Complete,
    Incomplete {
        failures: Box<[ConformanceFailure]>,
    },
    /// Two or more impls supply the same conformance obligation.
    CoherenceConflict(Box<[ImplId]>),
    Unknown(UnknownReason),
    Blocked(BlockReason),
    Dynamic(DynamicBoundaryObligation),
    Cancelled,
    BudgetExceeded(BudgetReport),
    InternalFailure(Box<str>),
}

impl ConformanceCompleteness {
    /// Maps source-plan proof state to exact-resolution state without
    /// collapsing analysis uncertainty into an ordinary incomplete proof.
    fn into_resolution(self, impl_id: ImplId) -> Option<ConformanceResolution> {
        match self {
            Self::Complete => None,
            Self::Incomplete { .. } => Some(ConformanceResolution::Incomplete(impl_id)),
            Self::CoherenceConflict(impls) => Some(ConformanceResolution::CoherenceConflict(impls)),
            Self::Unknown(reason) => Some(ConformanceResolution::Unknown(reason)),
            Self::Blocked(reason) => Some(ConformanceResolution::Blocked(reason)),
            Self::Dynamic(obligation) => Some(ConformanceResolution::Dynamic(obligation)),
            Self::Cancelled => Some(ConformanceResolution::Cancelled),
            Self::BudgetExceeded(report) => Some(ConformanceResolution::BudgetExceeded(report)),
            Self::InternalFailure(message) => Some(ConformanceResolution::InternalFailure(message)),
        }
    }
}

fn completeness_terminal_rank(state: &ConformanceCompleteness) -> u8 {
    match state {
        // Match the repository's query propagation order: an internal
        // failure is strongest, followed by budget/cancellation/blocking;
        // semantic dynamic and unknown boundaries are least decisive.
        ConformanceCompleteness::InternalFailure(_) => 6,
        ConformanceCompleteness::BudgetExceeded(_) => 5,
        ConformanceCompleteness::Cancelled => 4,
        ConformanceCompleteness::Blocked(_) => 3,
        ConformanceCompleteness::CoherenceConflict(_) | ConformanceCompleteness::Dynamic(_) => 2,
        ConformanceCompleteness::Unknown(_) => 1,
        ConformanceCompleteness::Complete | ConformanceCompleteness::Incomplete { .. } => 0,
    }
}

pub(crate) fn retain_stronger_terminal_state(slot: &mut Option<ConformanceCompleteness>, candidate: ConformanceCompleteness) {
    if slot
        .as_ref()
        .is_none_or(|current| completeness_terminal_rank(&candidate) > completeness_terminal_rank(current))
    {
        *slot = Some(candidate);
    }
}

pub(crate) fn replace_with_stronger_terminal_state(slot: &mut ConformanceCompleteness, candidate: ConformanceCompleteness) {
    if completeness_terminal_rank(&candidate) > completeness_terminal_rank(slot) {
        *slot = candidate;
    }
}

/// One source conformance's generic witness/default selection proof.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ConformanceWitnessPlan {
    pub head_id: ConformanceHeadId,
    pub impl_id: ImplId,
    pub source_module: crate::identity::ModuleId,
    pub target_template: TypeId,
    pub trait_ref_template: TraitRef,
    pub generic_signature: Option<GenericSignature>,
    /// Source-level trait requirements after binding the trait arguments and
    /// symbolic `Self` to the conformance head template.
    pub requirement_views: crate::ordered_map::OrderedMap<crate::traits::TraitRequirementId, InstantiatedTraitRequirement>,
    pub requirements: crate::ordered_map::OrderedMap<crate::traits::TraitRequirementId, RequirementSelectionTemplate>,
    pub associated_type_plan: ConformanceAssociatedTypePlan,
    pub fingerprint: ProductFingerprint,
    pub invalid_explicit_members: bool,
    pub completeness: ConformanceCompleteness,
    pub diagnostics: Box<[SemanticDiagnostic]>,
}

/// Frozen canonical witness plans with source-local workspace overlays.
pub type ConformanceWitnessPlans = crate::parent_map::ParentMap<ConformanceHeadId, Arc<ConformanceWitnessPlan>>;

impl ConformanceWitnessPlan {
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn from_parts<RV, R>(
        head_id: ConformanceHeadId,
        impl_id: ImplId,
        source_module: crate::identity::ModuleId,
        target_template: TypeId,
        trait_ref_template: TraitRef,
        generic_signature: Option<GenericSignature>,
        requirement_views: RV,
        requirements: R,
        associated_type_plan: ConformanceAssociatedTypePlan,
        invalid_explicit_members: bool,
        completeness: ConformanceCompleteness,
        diagnostics: Box<[SemanticDiagnostic]>,
        store: &TypeStore,
    ) -> Self
    where
        RV: Into<crate::ordered_map::OrderedMap<crate::traits::TraitRequirementId, InstantiatedTraitRequirement>>,
        R: Into<crate::ordered_map::OrderedMap<crate::traits::TraitRequirementId, RequirementSelectionTemplate>>,
    {
        let mut plan = Self {
            head_id,
            impl_id,
            source_module,
            target_template,
            trait_ref_template,
            generic_signature,
            requirement_views: requirement_views.into(),
            requirements: requirements.into(),
            associated_type_plan,
            fingerprint: ProductFingerprint::default(),
            invalid_explicit_members,
            completeness,
            diagnostics,
        };
        plan.fingerprint = crate::conformance_identity::witness_plan_identity_uncached(&plan, store);
        plan
    }
}

/// Inputs for [`check_additional_application_contracts`].
struct AdditionalContractContext<'a> {
    contribution: &'a ConformanceContribution,
    trait_surface: &'a crate::traits::TraitSurface,
    declarations: &'a DeclarationTypeTable,
    hierarchy: &'a dyn TypeHierarchy,
    callable_signatures: &'a crate::signature::CallableSignatureTable,
    witness_visibilities: &'a BTreeMap<CallableId, MemberVisibility>,
    inherent_candidates: &'a BTreeMap<crate::traits::TraitRequirementId, EffectiveInherentWitness>,
    deferred_inherent_candidates: &'a BTreeMap<crate::traits::TraitRequirementId, (EffectiveInherentWitness, ConformanceCompleteness)>,
    associated_type_plan: &'a ConformanceAssociatedTypePlan,
    all_associated_type_plans: &'a BTreeMap<ConformanceHeadId, ConformanceAssociatedTypePlan>,
    conformance_index: &'a ConformanceIndex,
}

/// Checks each selected witness against the contracts of the additional
/// supertrait applications of its requirement.
///
/// A conformance selects one witness per selector, so a requirement reached
/// through `Parent<Int>` and `Parent<String>` has one selection. The primary
/// contract was checked during selection; every other application is an
/// independent obligation that the same witness must also satisfy. A trait
/// default needs no check: it is typed against the requirement's own generic
/// contract and is instantiated per application by the derived evidence.
///
/// A refuted contract removes the selection and records a behavioral failure,
/// so the conformance is incomplete rather than silently accepted.
fn check_additional_application_contracts(
    context: AdditionalContractContext<'_>,
    store: &mut TypeStore,
    requirements: &mut BTreeMap<crate::traits::TraitRequirementId, RequirementSelectionTemplate>,
    failures: &mut Vec<ConformanceFailure>,
    terminal_state: &mut Option<ConformanceCompleteness>,
) {
    let contribution = context.contribution;
    let mut environment = None;
    for (requirement, member) in context.trait_surface.iter() {
        let Some(origin) = member.origin.inherited().filter(|origin| !origin.additional.is_empty()) else {
            continue;
        };
        let Some(selection) = requirements.get(requirement) else {
            continue;
        };
        enum Candidate {
            Callable {
                signature: CallableSemanticSignature,
                visibility: MemberVisibility,
            },
            Data(TypeId),
        }
        let candidate = match selection {
            RequirementSelectionTemplate::TraitDefault { .. } => continue,
            RequirementSelectionTemplate::DataComponent { specialized_type, .. } => Candidate::Data(*specialized_type),
            RequirementSelectionTemplate::ConformanceCallable { callable } => {
                let Some(signature) = context.callable_signatures.get(callable) else {
                    continue;
                };
                // Normalize the shared source callable through every head of
                // its impl, exactly as the primary check does.
                let mut signature = signature.declaration_contract().to_initial_effective_signature();
                for (head_id, plan) in context.all_associated_type_plans {
                    if head_id.source_impl != contribution.impl_id {
                        continue;
                    }
                    if let Some(source) = context.conformance_index.get(head_id) {
                        signature = normalize_source_signature_in_store(store, &source.trait_ref, source.target_head, plan, signature);
                    }
                }
                Candidate::Callable {
                    signature,
                    visibility: context.witness_visibilities.get(callable).copied().unwrap_or_default(),
                }
            }
            RequirementSelectionTemplate::InherentCallable { .. } | RequirementSelectionTemplate::ConditionalInherent { .. } => {
                let witness = context
                    .inherent_candidates
                    .get(requirement)
                    .or_else(|| context.deferred_inherent_candidates.get(requirement).map(|(witness, _)| witness));
                let Some(witness) = witness else {
                    continue;
                };
                match specialize_witness_signature(store, context.hierarchy, contribution.target_head, &witness.owner, witness.signature.clone()) {
                    Ok(signature) => Candidate::Callable {
                        signature,
                        visibility: witness.visibility,
                    },
                    Err(_) => {
                        retain_stronger_terminal_state(
                            terminal_state,
                            ConformanceCompleteness::InternalFailure("inherent witness specialization failed for a supertrait application".into()),
                        );
                        continue;
                    }
                }
            }
        };

        let environment = environment.get_or_insert_with(|| {
            conformance_environment(
                store,
                Some(context.declarations),
                context.trait_surface,
                &contribution.trait_ref,
                contribution.target_head,
                &HashMap::new(),
            )
        });
        for contract in origin.additional.iter() {
            let mut required = member.with_contract(contract.signature.clone()).instantiate(store, environment);
            required.signature = normalize_source_signature_in_store(
                store,
                &contribution.trait_ref,
                contribution.target_head,
                context.associated_type_plan,
                required.signature,
            );
            let compatibility = match &candidate {
                Candidate::Callable { signature, visibility } => {
                    check_witness_compatibility_with_visibility(store, context.hierarchy, &required, signature, *visibility)
                }
                Candidate::Data(component_type) => check_data_component_compatibility(store, context.hierarchy, &required, *component_type),
            };
            match compatibility {
                WitnessCompatibility::Compatible(_) => {}
                WitnessCompatibility::Incompatible(mismatch) => {
                    let application = if contract.application.arguments.is_empty() {
                        contract.application.declaration.name.to_string()
                    } else {
                        let arguments = contract
                            .application
                            .arguments
                            .iter()
                            .map(|&argument| store.format_type(argument))
                            .collect::<Vec<_>>();
                        format!("{}<{}>", contract.application.declaration.name, arguments.join(", "))
                    };
                    failures.push(ConformanceFailure::Behavioral(RequirementFailure {
                        requirement: requirement.clone(),
                        reason: format!(
                            "witness is incompatible with the contract inherited through `{application}`: {}",
                            mismatch.reason
                        )
                        .into_boxed_str(),
                    }));
                    requirements.remove(requirement);
                    break;
                }
                other => {
                    if let Some(state) = witness_compatibility_terminal_state(&other) {
                        retain_stronger_terminal_state(terminal_state, state);
                    }
                }
            }
        }
    }
}

/// Exact target/TraitRef proof instantiated from a source witness plan.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ConformanceEvidence {
    pub source_head: ConformanceHeadId,
    pub source_impl: ImplId,
    pub exact_target: TypeId,
    pub exact_trait_ref: TraitRef,
    pub impl_environment: TypeEnvironment,
    pub requirement_views: AnalysisMap<crate::traits::TraitRequirementId, InstantiatedTraitRequirement>,
    pub requirements: AnalysisMap<crate::traits::TraitRequirementId, RequirementSelectionTemplate>,
    pub associated_types: AnalysisMap<crate::traits::AssociatedTypeRequirementId, ExactAssociatedTypeBinding>,
    /// Trait-header constraints instantiated for this exact target and trait
    /// application, with exact associated projections normalized. The raw
    /// witness resolver records these obligations; the generic proof session
    /// must prove them before publishing `GenericConformanceEvidence::Exact`.
    pub trait_header_contract: Box<[GenericConstraint]>,
    /// Canonical proofs for conformance obligations in `trait_header_contract`.
    /// `None` marks a raw witness that has not passed the generic proof session;
    /// `Some(empty)` is a proof-complete exact witness with no conformance
    /// prerequisites.
    pub trait_header_conformance_proofs:
        Option<AnalysisMap<crate::generic_evidence::GenericConformanceKey, crate::generic_evidence::GenericConformanceEvidence>>,
    pub fingerprint: ProductFingerprint,
}

impl ConformanceEvidence {
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn from_frozen_parts(
        source_head: ConformanceHeadId,
        source_impl: ImplId,
        exact_target: TypeId,
        exact_trait_ref: TraitRef,
        impl_environment: TypeEnvironment,
        requirement_views: AnalysisMap<crate::traits::TraitRequirementId, InstantiatedTraitRequirement>,
        requirements: AnalysisMap<crate::traits::TraitRequirementId, RequirementSelectionTemplate>,
        associated_types: AnalysisMap<crate::traits::AssociatedTypeRequirementId, ExactAssociatedTypeBinding>,
        trait_header_contract: Box<[GenericConstraint]>,
        trait_header_conformance_proofs: Option<
            AnalysisMap<crate::generic_evidence::GenericConformanceKey, crate::generic_evidence::GenericConformanceEvidence>,
        >,
        fingerprint: ProductFingerprint,
    ) -> Self {
        Self {
            source_head,
            source_impl,
            exact_target,
            exact_trait_ref,
            impl_environment,
            requirement_views,
            requirements,
            associated_types,
            trait_header_contract,
            trait_header_conformance_proofs,
            fingerprint,
        }
    }

    pub fn conformance_key(&self) -> crate::generic_evidence::GenericConformanceKey {
        crate::generic_evidence::GenericConformanceKey::new(TypeTerm::Canonical(self.exact_target), self.exact_trait_ref.clone())
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ExactAssociatedTypeBinding {
    pub requirement: crate::traits::AssociatedTypeRequirementId,
    pub value: AssociatedTypeBindingValue,
    pub source_impl: ImplId,
    pub source: SemanticSourceSpan,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum ConformanceResolution {
    Proven(Arc<ConformanceEvidence>),
    NotDeclared,
    InvalidSource(ImplId),
    Incomplete(ImplId),
    CoherenceConflict(Box<[ImplId]>),
    Unknown(UnknownReason),
    Blocked(BlockReason),
    Dynamic(DynamicBoundaryObligation),
    Cancelled,
    BudgetExceeded(BudgetReport),
    InternalFailure(Box<str>),
}

/// Builds the source witness/default plan. The caller supplies canonical
/// signatures already published under the conformance owner; target surfaces
/// are intentionally not mutated.
pub fn build_conformance_witness_plan(
    contribution: &ConformanceContribution,
    store: &mut TypeStore,
    declarations: &DeclarationTypeTable,
    hierarchy: &dyn TypeHierarchy,
    trait_surface: &crate::traits::TraitSurface,
    callable_signatures: &crate::signature::CallableSignatureTable,
    bodyful_callables: &BTreeSet<CallableId>,
    witness_visibilities: &BTreeMap<CallableId, MemberVisibility>,
    invalid_explicit_requirements: &BTreeSet<crate::traits::TraitRequirementId>,
    invalid_explicit_members: bool,
    inherent_candidates: &BTreeMap<crate::traits::TraitRequirementId, EffectiveInherentWitness>,
    inherent_mismatches: &BTreeMap<crate::traits::TraitRequirementId, Box<str>>,
    deferred_inherent_candidates: &BTreeMap<crate::traits::TraitRequirementId, (EffectiveInherentWitness, ConformanceCompleteness)>,
    data_candidates: &BTreeMap<crate::traits::TraitRequirementId, (crate::identity::DataComponentId, TypeId)>,
    terminal_candidates: &BTreeMap<crate::traits::TraitRequirementId, ConformanceCompleteness>,
    associated_type_plan: ConformanceAssociatedTypePlan,
    conformance_index: &ConformanceIndex,
    trait_surfaces: &TraitSurfaceTable,
    all_associated_type_plans: &BTreeMap<ConformanceHeadId, ConformanceAssociatedTypePlan>,
    existing_witness_plans: &ConformanceWitnessPlans,
) -> ConformanceWitnessPlan {
    let mut requirement_views = instantiate_conformance_requirements(
        store,
        Some(declarations),
        trait_surface,
        &contribution.trait_ref,
        contribution.target_head,
        &HashMap::new(),
    );
    normalize_source_requirement_views(
        store,
        &contribution.trait_ref,
        contribution.target_head,
        &associated_type_plan,
        &mut requirement_views,
    );
    let mut requirements = BTreeMap::new();
    let mut failures = Vec::new();
    let mut terminal_state = None;
    for (requirement, member) in trait_surface.iter() {
        if let Some(reason) = inherent_mismatches.get(requirement) {
            failures.push(ConformanceFailure::Behavioral(RequirementFailure {
                requirement: requirement.clone(),
                reason: format!("inherent selector conflicts with requirement: {reason}").into_boxed_str(),
            }));
            continue;
        }
        if invalid_explicit_requirements.contains(requirement) {
            failures.push(ConformanceFailure::Behavioral(RequirementFailure {
                requirement: requirement.clone(),
                reason: "explicit witness declaration is invalid".into(),
            }));
            continue;
        }
        let explicit = callable_signatures.iter().find_map(|(callable, _)| {
            (callable.conformance_owner() == Some(&contribution.impl_id) && callable.selector == requirement.selector && callable.side == requirement.side)
                .then(|| callable.clone())
        });
        let is_requirement_final = requirement_views.get(requirement).is_some_and(|v| v.signature.is_final);
        if is_requirement_final {
            if explicit.is_some() || inherent_candidates.contains_key(requirement) || data_candidates.contains_key(requirement) {
                failures.push(ConformanceFailure::Behavioral(RequirementFailure {
                    requirement: requirement.clone(),
                    reason: format!("cannot redefine final trait member `{}`", requirement.selector.encode()).into_boxed_str(),
                }));
                continue;
            }
            if member.default_present {
                requirements.insert(
                    requirement.clone(),
                    RequirementSelectionTemplate::TraitDefault {
                        callable: requirement.source_callable(),
                    },
                );
                continue;
            }
            failures.push(ConformanceFailure::Behavioral(RequirementFailure {
                requirement: requirement.clone(),
                reason: format!("final trait member `{}` has no implementation", requirement.selector.encode()).into_boxed_str(),
            }));
            continue;
        }
        if let Some(callable) = explicit {
            if bodyful_callables.contains(&callable) {
                let Some(candidate) = callable_signatures.get(&callable) else {
                    failures.push(ConformanceFailure::Behavioral(RequirementFailure {
                        requirement: requirement.clone(),
                        reason: "explicit witness signature is unavailable".into(),
                    }));
                    continue;
                };
                let Some(required_view) = requirement_views.get(requirement) else {
                    failures.push(ConformanceFailure::Behavioral(RequirementFailure {
                        requirement: requirement.clone(),
                        reason: "instantiated trait requirement view is unavailable".into(),
                    }));
                    continue;
                };
                // A source callable is shared by all heads. Normalize a view
                // for this check without replacing its canonical signature.
                let mut candidate = candidate.declaration_contract().to_initial_effective_signature();
                for (head_id, associated_plan) in all_associated_type_plans {
                    if head_id.source_impl != contribution.impl_id {
                        continue;
                    }
                    if let Some(source) = conformance_index.get(head_id) {
                        candidate = normalize_source_signature_in_store(store, &source.trait_ref, source.target_head, associated_plan, candidate);
                    }
                }
                match check_witness_compatibility_with_visibility(
                    store,
                    hierarchy,
                    required_view,
                    &candidate,
                    witness_visibilities.get(&callable).copied().unwrap_or_default(),
                ) {
                    WitnessCompatibility::Compatible(_) => {
                        requirements.insert(requirement.clone(), RequirementSelectionTemplate::ConformanceCallable { callable });
                    }
                    WitnessCompatibility::Incompatible(mismatch) => failures.push(ConformanceFailure::Behavioral(RequirementFailure {
                        requirement: requirement.clone(),
                        reason: mismatch.reason,
                    })),
                    WitnessCompatibility::Unknown(reason) => retain_stronger_terminal_state(&mut terminal_state, ConformanceCompleteness::Unknown(reason)),
                    WitnessCompatibility::Blocked(reason) => retain_stronger_terminal_state(&mut terminal_state, ConformanceCompleteness::Blocked(reason)),
                    WitnessCompatibility::Dynamic(obligation) => {
                        retain_stronger_terminal_state(&mut terminal_state, ConformanceCompleteness::Dynamic(obligation))
                    }
                    WitnessCompatibility::Cancelled => retain_stronger_terminal_state(&mut terminal_state, ConformanceCompleteness::Cancelled),
                    WitnessCompatibility::BudgetExceeded(report) => {
                        retain_stronger_terminal_state(&mut terminal_state, ConformanceCompleteness::BudgetExceeded(report))
                    }
                    WitnessCompatibility::InternalFailure(message) => {
                        retain_stronger_terminal_state(&mut terminal_state, ConformanceCompleteness::InternalFailure(message))
                    }
                }
            } else {
                failures.push(ConformanceFailure::Behavioral(RequirementFailure {
                    requirement: requirement.clone(),
                    reason: "explicit witness has no body".into(),
                }));
            }
        } else if let Some((candidate, pending)) = deferred_inherent_candidates.get(requirement) {
            let fallback = data_candidates
                .get(requirement)
                .map(|(component, specialized_type)| {
                    Box::new(RequirementSelectionTemplate::DataComponent {
                        component: component.clone(),
                        specialized_type: *specialized_type,
                    })
                })
                .or_else(|| {
                    member.default_present.then(|| {
                        Box::new(RequirementSelectionTemplate::TraitDefault {
                            callable: requirement.source_callable(),
                        })
                    })
                });
            requirements.insert(
                requirement.clone(),
                RequirementSelectionTemplate::ConditionalInherent {
                    candidate: EffectiveInherentWitness {
                        signature: candidate.signature.declaration_contract().to_initial_effective_signature(),
                        ..candidate.clone()
                    },
                    pending: pending.clone(),
                    fallback,
                },
            );
            retain_stronger_terminal_state(&mut terminal_state, pending.clone());
        } else if let Some((component, specialized_type)) = data_candidates.get(requirement)
            && inherent_candidates
                .get(requirement)
                .is_none_or(|c| &c.owner != contribution.target.declaration())
        {
            requirements.insert(
                requirement.clone(),
                RequirementSelectionTemplate::DataComponent {
                    component: component.clone(),
                    specialized_type: *specialized_type,
                },
            );
        } else if let Some(callable) = inherent_candidates.get(requirement) {
            requirements.insert(
                requirement.clone(),
                RequirementSelectionTemplate::InherentCallable {
                    callable: callable.callable.clone(),
                    conditional_impl: callable.conditional_impl.clone(),
                    applicability: callable.applicability.clone(),
                },
            );
        } else if let Some((component, specialized_type)) = data_candidates.get(requirement) {
            requirements.insert(
                requirement.clone(),
                RequirementSelectionTemplate::DataComponent {
                    component: component.clone(),
                    specialized_type: *specialized_type,
                },
            );
        } else if member.default_present {
            requirements.insert(
                requirement.clone(),
                RequirementSelectionTemplate::TraitDefault {
                    callable: requirement.source_callable(),
                },
            );
        } else if let Some(terminal) = terminal_candidates.get(requirement) {
            terminal_state = Some(terminal.clone());
        } else {
            failures.push(ConformanceFailure::Behavioral(RequirementFailure {
                requirement: requirement.clone(),
                reason: "no explicit witness or trait default".into(),
            }));
        }
    }
    check_additional_application_contracts(
        AdditionalContractContext {
            contribution,
            trait_surface,
            declarations,
            hierarchy,
            callable_signatures,
            witness_visibilities,
            inherent_candidates,
            deferred_inherent_candidates,
            associated_type_plan: &associated_type_plan,
            all_associated_type_plans,
            conformance_index,
        },
        store,
        &mut requirements,
        &mut failures,
        &mut terminal_state,
    );
    failures.extend(associated_type_plan.failures.iter().cloned().map(ConformanceFailure::AssociatedType));

    // Validate trait generic contract where-clauses under the staged associated bindings
    if let Some(signature) = &trait_surface.generic_signature {
        if !signature.constraints.is_empty() {
            let contract_constraints = crate::traits::instantiate_trait_generic_contract_for_term(
                store,
                signature,
                &TypeTerm::Canonical(contribution.target_head),
                &contribution.trait_ref,
            );
            let staged_associated_types: AnalysisMap<_, _> = associated_type_plan
                .bindings
                .iter()
                .map(|(req, binding)| {
                    (
                        req.clone(),
                        ExactAssociatedTypeBinding {
                            requirement: req.clone(),
                            value: binding.value_template.clone(),
                            source_impl: binding.source_impl.clone(),
                            source: binding.source.clone(),
                        },
                    )
                })
                .collect();

            // Seed with already-published witness plans (including imported Universe and
            // dependency artifacts) before overlaying staged source associated-type plans
            // so trait-contract equality checks can normalize projections through
            // imported generic conformances (e.g. `SequentialIter<S> |= Iter`).
            let mut witness_plans_map: ConformanceWitnessPlans = existing_witness_plans.clone();
            for (head_id, p) in all_associated_type_plans {
                let impl_id = &head_id.source_impl;
                let (target_template, trait_ref_template, generic_signature) = if let Some(contrib) = conformance_index.get(head_id) {
                    (contrib.target_head, contrib.trait_ref.clone(), contrib.generic_signature.clone())
                } else {
                    (
                        store.unit(),
                        TraitRef::new(
                            crate::identity::DeclarationId::new(impl_id.module.clone(), "dummy".into()),
                            Box::<[TypeId]>::default(),
                        ),
                        None,
                    )
                };
                witness_plans_map.insert(
                    head_id.clone(),
                    std::sync::Arc::new(ConformanceWitnessPlan {
                        head_id: head_id.clone(),
                        impl_id: impl_id.clone(),
                        source_module: impl_id.module.clone(),
                        target_template,
                        trait_ref_template,
                        generic_signature,
                        requirement_views: BTreeMap::new().into(),
                        requirements: BTreeMap::new().into(),
                        associated_type_plan: p.clone(),
                        fingerprint: ProductFingerprint::default(),
                        invalid_explicit_members: false,
                        completeness: ConformanceCompleteness::Complete,
                        diagnostics: Box::new([]),
                    }),
                );
            }
            let impl_evidence = contribution.generic_signature.as_ref().and_then(|generics| {
                crate::generic_evidence::GenericEvidenceEnvironment::try_from_constraints(&generics.constraints, generics.owner.clone(), trait_surfaces).ok()
            });
            for constraint in contract_constraints {
                let mut budget = QueryBudget::default();
                let cancel = CancellationToken::new();
                let norm_mode = match &impl_evidence {
                    Some(evidence) => crate::types::ProjectionNormalizationMode::Generic {
                        evidence,
                        conformance_index: Some(conformance_index),
                        witness_plans: Some(&witness_plans_map),
                        trait_surfaces,
                        derived_rules: None,
                        declarations,
                        hierarchy,
                    },
                    None => crate::types::ProjectionNormalizationMode::Exact {
                        conformance_index,
                        witness_plans: &witness_plans_map,
                        trait_surfaces,
                        derived_rules: None,
                        declarations,
                        hierarchy,
                    },
                };
                let mut norm_ctx = crate::types::ProjectionNormalizationContext::new(norm_mode, &mut budget, &cancel).with_current_exact_evidence(
                    contribution.target_head,
                    &contribution.trait_ref,
                    &staged_associated_types,
                );

                match constraint {
                    GenericConstraint::Conforms { subject, trait_ref } => {
                        let norm_subject = match subject {
                            TypeTerm::Canonical(ty) => match crate::types::normalize_type(store, ty, &mut norm_ctx) {
                                crate::types::ProjectionNormalizationResult::Normalized(t) | crate::types::ProjectionNormalizationResult::Symbolic(t) => {
                                    TypeTerm::Canonical(t)
                                }
                                other => other.type_id().map(TypeTerm::Canonical).unwrap_or(subject),
                            },
                            other => other,
                        };
                        if let TypeTerm::Canonical(target_ty) = norm_subject {
                            let matches = conformance_index.query_exact(store, target_ty, &trait_ref);
                            let assumed = impl_evidence.as_ref().is_some_and(|evidence| {
                                let key = crate::generic_evidence::GenericConformanceKey::new(TypeTerm::Canonical(target_ty), trait_ref.clone());
                                evidence.assumed_conformance(&key).is_some()
                            });
                            if matches.is_empty() && !assumed {
                                failures.push(ConformanceFailure::AssociatedType(AssociatedTypeBindingFailure {
                                    kind: AssociatedTypeBindingFailureKind::Invalid,
                                    name: trait_ref.declaration.name.clone(),
                                    source: crate::diagnostic::SemanticSourceSpan::new(contribution.source.module.clone(), contribution.source.range),
                                    reason: format!(
                                        "associated type `{}` does not conform to trait `{}`",
                                        store.format_type(target_ty),
                                        trait_ref.declaration.name
                                    )
                                    .into_boxed_str(),
                                    requirement: None,
                                }));
                            }
                        }
                    }
                    GenericConstraint::Equivalent { left, right } => {
                        #[derive(PartialEq, Eq)]
                        enum NormalizedTerm {
                            Canonical(TypeId),
                            Dynamic,
                            Other(TypeTerm),
                        }
                        let norm_left = match left {
                            TypeTerm::Canonical(ty) => match crate::types::normalize_type(store, ty, &mut norm_ctx) {
                                crate::types::ProjectionNormalizationResult::Normalized(t) | crate::types::ProjectionNormalizationResult::Symbolic(t) => {
                                    NormalizedTerm::Canonical(t)
                                }
                                crate::types::ProjectionNormalizationResult::Dynamic(_) => NormalizedTerm::Dynamic,
                                other => {
                                    if std::env::var_os("TELOS_CONTRACT_TRACE").is_some() {
                                        eprintln!("contract left {} => {other:?}", store.format_type(ty));
                                    }
                                    other.type_id().map(NormalizedTerm::Canonical).unwrap_or_else(|| NormalizedTerm::Other(left))
                                }
                            },
                            other => NormalizedTerm::Other(other),
                        };
                        let norm_right = match right {
                            TypeTerm::Canonical(ty) => match crate::types::normalize_type(store, ty, &mut norm_ctx) {
                                crate::types::ProjectionNormalizationResult::Normalized(t) | crate::types::ProjectionNormalizationResult::Symbolic(t) => {
                                    NormalizedTerm::Canonical(t)
                                }
                                crate::types::ProjectionNormalizationResult::Dynamic(_) => NormalizedTerm::Dynamic,
                                other => other.type_id().map(NormalizedTerm::Canonical).unwrap_or_else(|| NormalizedTerm::Other(right)),
                            },
                            other => NormalizedTerm::Other(other),
                        };
                        if norm_left != norm_right {
                            let (l_str, r_str) = match (&norm_left, &norm_right) {
                                (NormalizedTerm::Canonical(l), NormalizedTerm::Canonical(r)) => (store.format_type(*l), store.format_type(*r)),
                                (NormalizedTerm::Dynamic, NormalizedTerm::Canonical(r)) => ("Dynamic".to_string(), store.format_type(*r)),
                                (NormalizedTerm::Canonical(l), NormalizedTerm::Dynamic) => (store.format_type(*l), "Dynamic".to_string()),
                                (NormalizedTerm::Other(l), NormalizedTerm::Other(r)) => (format!("{l:?}"), format!("{r:?}")),
                                (NormalizedTerm::Other(l), NormalizedTerm::Canonical(r)) => (format!("{l:?}"), store.format_type(*r)),
                                (NormalizedTerm::Canonical(l), NormalizedTerm::Other(r)) => (store.format_type(*l), format!("{r:?}")),
                                (NormalizedTerm::Other(l), NormalizedTerm::Dynamic) => (format!("{l:?}"), "Dynamic".to_string()),
                                (NormalizedTerm::Dynamic, NormalizedTerm::Other(r)) => ("Dynamic".to_string(), format!("{r:?}")),
                                (NormalizedTerm::Dynamic, NormalizedTerm::Dynamic) => ("Dynamic".to_string(), "Dynamic".to_string()),
                            };
                            failures.push(ConformanceFailure::AssociatedType(AssociatedTypeBindingFailure {
                                kind: AssociatedTypeBindingFailureKind::Invalid,
                                name: "contract equality".into(),
                                source: crate::diagnostic::SemanticSourceSpan::new(contribution.source.module.clone(), contribution.source.range),
                                reason: format!("trait contract equality constraint unsatisfied: `{l_str}` != `{r_str}`").into_boxed_str(),
                                requirement: None,
                            }));
                        }
                    }
                    GenericConstraint::Subtype { .. } => {}
                }
            }
        }
    }
    if std::env::var_os("TELOS_CONTRACT_TRACE").is_some() && !failures.is_empty() {
        eprintln!(
            "impl {:?} target {} failures: {failures:?}",
            contribution.impl_id,
            store.format_type(contribution.target_head)
        );
    }
    let completeness = if !failures.is_empty() || invalid_explicit_members {
        ConformanceCompleteness::Incomplete {
            failures: failures.into_boxed_slice(),
        }
    } else if let Some(terminal_state) = terminal_state {
        terminal_state
    } else {
        ConformanceCompleteness::Complete
    };
    let mut plan = ConformanceWitnessPlan {
        head_id: contribution.head_id.clone(),
        impl_id: contribution.impl_id.clone(),
        source_module: contribution.source_module.clone(),
        target_template: contribution.target_head,
        trait_ref_template: contribution.trait_ref.clone(),
        generic_signature: contribution.generic_signature.clone(),
        requirement_views: requirement_views.into(),
        requirements: requirements.into(),
        associated_type_plan,
        fingerprint: ProductFingerprint::default(),
        invalid_explicit_members,
        completeness,
        diagnostics: contribution.diagnostics.clone(),
    };
    plan.fingerprint = conformance_witness_plan_fingerprint(&plan, store);
    plan
}

/// Computes the semantic identity of a source witness plan. Diagnostics and
/// source ranges are deliberately excluded; requirement views and selections
/// already carry the canonical contract and source identities they depend on.
pub fn conformance_witness_plan_fingerprint(plan: &ConformanceWitnessPlan, store: &TypeStore) -> ProductFingerprint {
    crate::conformance_identity::witness_plan_identity(plan, store)
}

pub(crate) fn conformance_evidence_fingerprint(
    source_plan: ProductFingerprint,
    target: TypeId,
    trait_ref: &TraitRef,
    environment: &TypeEnvironment,
    requirement_views: &AnalysisMap<crate::traits::TraitRequirementId, InstantiatedTraitRequirement>,
    requirements: &AnalysisMap<crate::traits::TraitRequirementId, RequirementSelectionTemplate>,
    associated_types: &AnalysisMap<crate::traits::AssociatedTypeRequirementId, ExactAssociatedTypeBinding>,
    trait_header_contract: &[GenericConstraint],
    store: &TypeStore,
) -> ProductFingerprint {
    crate::conformance_identity::conformance_evidence_identity(
        source_plan,
        target,
        trait_ref,
        environment,
        requirement_views,
        requirements,
        associated_types,
        trait_header_contract,
        store,
    )
}

#[allow(dead_code)]
pub(crate) fn conformance_evidence_fingerprint_uncached(
    source_plan: ProductFingerprint,
    target: TypeId,
    trait_ref: &TraitRef,
    environment: &TypeEnvironment,
    requirement_views: &AnalysisMap<crate::traits::TraitRequirementId, InstantiatedTraitRequirement>,
    requirements: &AnalysisMap<crate::traits::TraitRequirementId, RequirementSelectionTemplate>,
    associated_types: &AnalysisMap<crate::traits::AssociatedTypeRequirementId, ExactAssociatedTypeBinding>,
    trait_header_contract: &[GenericConstraint],
    store: &TypeStore,
) -> ProductFingerprint {
    crate::conformance_identity::conformance_evidence_identity_uncached(
        source_plan,
        target,
        trait_ref,
        environment,
        requirement_views,
        requirements,
        associated_types,
        trait_header_contract,
        store,
    )
}

fn normalize_exact_contract_term(
    store: &mut TypeStore,
    term: TypeTerm,
    normalization: &mut crate::types::ProjectionNormalizationContext<'_>,
) -> Result<TypeTerm, crate::types::ProjectionNormalizationResult> {
    let TypeTerm::Canonical(ty) = term else {
        return Ok(term);
    };
    match crate::types::normalize_type(store, ty, normalization) {
        crate::types::ProjectionNormalizationResult::Normalized(ty) | crate::types::ProjectionNormalizationResult::Symbolic(ty) => Ok(TypeTerm::Canonical(ty)),
        other => Err(other),
    }
}

fn normalize_exact_contract_trait_ref(
    store: &mut TypeStore,
    trait_ref: TraitRef,
    normalization: &mut crate::types::ProjectionNormalizationContext<'_>,
) -> Result<TraitRef, crate::types::ProjectionNormalizationResult> {
    let mut arguments = Vec::with_capacity(trait_ref.arguments.len());
    for argument in trait_ref.arguments.iter().copied() {
        match crate::types::normalize_type(store, argument, normalization) {
            crate::types::ProjectionNormalizationResult::Normalized(ty) | crate::types::ProjectionNormalizationResult::Symbolic(ty) => arguments.push(ty),
            other => return Err(other),
        }
    }
    Ok(TraitRef::new(trait_ref.declaration, arguments))
}

pub(crate) fn normalize_exact_trait_contract_constraint(
    store: &mut TypeStore,
    constraint: GenericConstraint,
    normalization: &mut crate::types::ProjectionNormalizationContext<'_>,
) -> Result<GenericConstraint, crate::types::ProjectionNormalizationResult> {
    match constraint {
        GenericConstraint::Conforms { subject, trait_ref } => Ok(GenericConstraint::Conforms {
            subject: normalize_exact_contract_term(store, subject, normalization)?,
            trait_ref: normalize_exact_contract_trait_ref(store, trait_ref, normalization)?,
        }),
        GenericConstraint::Equivalent { left, right } => {
            let left = normalize_exact_contract_term(store, left, normalization)?;
            let right = normalize_exact_contract_term(store, right, normalization)?;
            let (left, right) = if crate::types::annotation::portable_term_cmp(store, &left, &right).is_le() {
                (left, right)
            } else {
                (right, left)
            };
            Ok(GenericConstraint::Equivalent { left, right })
        }
        GenericConstraint::Subtype { lower, upper } => Ok(GenericConstraint::Subtype {
            lower: normalize_exact_contract_term(store, lower, normalization)?,
            upper: normalize_exact_contract_term(store, upper, normalization)?,
        }),
    }
}

/// Reduces raw exact witness candidates without treating an unresolved
/// competitor as excluded. This mirrors the generic proof selection order,
/// but does not discharge conditional guards or trait-header contracts.
fn classify_raw_conformance_candidates(mut successes: Vec<Arc<ConformanceEvidence>>, failures: Vec<ConformanceResolution>) -> ConformanceResolution {
    use ConformanceResolution as R;
    for failure in &failures {
        if matches!(failure, R::InternalFailure(_)) {
            return failure.clone();
        }
    }
    for failure in &failures {
        if matches!(failure, R::Cancelled) {
            return failure.clone();
        }
    }
    for failure in &failures {
        match failure {
            R::BudgetExceeded(report) | R::Blocked(BlockReason::BudgetExceeded(report)) => return R::BudgetExceeded(report.clone()),
            _ => {}
        }
    }
    if successes.len() > 1 {
        let implementations = successes
            .iter()
            .map(|evidence| evidence.source_impl.clone())
            .collect::<BTreeSet<_>>()
            .into_iter()
            .collect::<Vec<_>>()
            .into_boxed_slice();
        return R::CoherenceConflict(implementations);
    }
    for failure in &failures {
        if matches!(failure, R::CoherenceConflict(_)) {
            return failure.clone();
        }
    }
    if let Some(reason) = failures
        .iter()
        .filter_map(|failure| match failure {
            R::Blocked(reason) => Some(reason.clone()),
            _ => None,
        })
        .reduce(BlockReason::join)
    {
        return R::Blocked(reason);
    }
    for failure in &failures {
        if matches!(failure, R::Dynamic(_)) {
            return failure.clone();
        }
    }
    for failure in &failures {
        if matches!(failure, R::Incomplete(_) | R::InvalidSource(_)) {
            return failure.clone();
        }
    }
    for failure in &failures {
        if matches!(failure, R::Unknown(_)) {
            return failure.clone();
        }
    }
    debug_assert!(failures.iter().all(|failure| matches!(failure, R::NotDeclared)));
    successes.pop().map_or(R::NotDeclared, R::Proven)
}

/// Instantiates a complete source plan for one exact P1 head match without
/// repeating witness/default selection.
pub fn resolve_conformance_evidence(
    index: &ConformanceIndex,
    plans: &ConformanceWitnessPlans,
    trait_surface: &TraitSurface,
    declarations: &DeclarationTypeTable,
    store: &mut TypeStore,
    hierarchy: &dyn TypeHierarchy,
    target: TypeId,
    trait_ref: &TraitRef,
) -> ConformanceResolution {
    let mut trait_surfaces = TraitSurfaceTable::new();
    trait_surfaces.insert(Arc::new(trait_surface.clone()));
    resolve_conformance_evidence_with_surfaces(index, plans, &trait_surfaces, declarations, store, hierarchy, target, trait_ref)
}

/// Resolves exact evidence with the complete published trait-surface table so
/// projection-bearing associated bindings can normalize foreign trait
/// applications without rebuilding a second conformance query.
pub fn resolve_conformance_evidence_with_surfaces(
    index: &ConformanceIndex,
    plans: &ConformanceWitnessPlans,
    trait_surfaces: &TraitSurfaceTable,
    declarations: &DeclarationTypeTable,
    store: &mut TypeStore,
    hierarchy: &dyn TypeHierarchy,
    target: TypeId,
    trait_ref: &TraitRef,
) -> ConformanceResolution {
    let mut budget = QueryBudget::default();
    let cancellation = CancellationToken::new();
    resolve_conformance_evidence_with_control(
        index,
        plans,
        trait_surfaces,
        declarations,
        store,
        hierarchy,
        target,
        trait_ref,
        &mut budget,
        &cancellation,
        0,
        &mut 0,
        false,
    )
}

/// Resolves one exact witness within the invoking proof/normalization scope.
/// Depth is the absolute entry coordinate; the caller retains all counters.
pub(crate) fn resolve_conformance_evidence_with_control(
    index: &ConformanceIndex,
    plans: &ConformanceWitnessPlans,
    trait_surfaces: &TraitSurfaceTable,
    declarations: &DeclarationTypeTable,
    store: &mut TypeStore,
    hierarchy: &dyn TypeHierarchy,
    target: TypeId,
    trait_ref: &TraitRef,
    budget: &mut QueryBudget,
    cancellation: &CancellationToken,
    depth: u64,
    peak: &mut u16,
    preserve_relation_pairs: bool,
) -> ConformanceResolution {
    if cancellation.is_cancelled() {
        return ConformanceResolution::Cancelled;
    }
    if depth > u64::from(budget.max_type_depth) {
        return ConformanceResolution::BudgetExceeded(BudgetReport::new(
            crate::types::outcome::BudgetKind::TypeDepth,
            budget.max_type_depth.into(),
            depth,
        ));
    }
    *peak = (*peak).max(depth as u16);
    if let Err(report) = budget.charge_step() {
        return ConformanceResolution::BudgetExceeded(report);
    }
    let result = resolve_conformance_evidence_inner(
        index,
        plans,
        trait_surfaces,
        declarations,
        store,
        hierarchy,
        target,
        trait_ref,
        budget,
        cancellation,
        depth,
        peak,
        preserve_relation_pairs,
    );
    if cancellation.is_cancelled() && !matches!(result, ConformanceResolution::InternalFailure(_)) {
        ConformanceResolution::Cancelled
    } else {
        result
    }
}

impl From<DiscoveryStop> for ConformanceResolution {
    fn from(stop: DiscoveryStop) -> Self {
        match stop {
            DiscoveryStop::Cancelled => Self::Cancelled,
            DiscoveryStop::BudgetExceeded(report) => Self::BudgetExceeded(report),
            DiscoveryStop::InternalFailure(message) => Self::InternalFailure(message.into_boxed_str()),
        }
    }
}

fn resolve_conformance_evidence_inner(
    index: &ConformanceIndex,
    plans: &ConformanceWitnessPlans,
    trait_surfaces: &TraitSurfaceTable,
    declarations: &DeclarationTypeTable,
    store: &mut TypeStore,
    hierarchy: &dyn TypeHierarchy,
    target: TypeId,
    trait_ref: &TraitRef,
    budget: &mut QueryBudget,
    cancellation: &CancellationToken,
    depth: u64,
    peak: &mut u16,
    preserve_relation_pairs: bool,
) -> ConformanceResolution {
    let Some(trait_surface) = trait_surfaces.get(&trait_ref.declaration) else {
        return ConformanceResolution::InternalFailure("trait surface is unavailable for conformance evidence".into());
    };
    if let Some(signature) = &trait_surface.generic_signature {
        if signature.parameters.len() != trait_ref.arguments.len() {
            return ConformanceResolution::NotDeclared;
        }
        let mut substitution = TypeSubstitution::new();
        for (&parameter, &argument) in signature.parameters.iter().zip(trait_ref.arguments.iter()) {
            substitution.bind_classified_term(store, parameter, argument);
        }
        use crate::types::fits::{Fit, FitStop, value_bindings_fit_with_control};
        match value_bindings_fit_with_control(
            store,
            hierarchy,
            &signature.parameters,
            &substitution,
            budget,
            cancellation,
            depth + 1,
            peak,
            preserve_relation_pairs,
        ) {
            Ok(Fit::Yes) => {}
            Ok(Fit::No(_)) => return ConformanceResolution::NotDeclared,
            Ok(Fit::Unknown) => return ConformanceResolution::Unknown(UnknownReason::UnderconstrainedTypeVariable),
            Err(FitStop::Cancelled) => return ConformanceResolution::Cancelled,
            Err(FitStop::BudgetExceeded(report)) => return ConformanceResolution::BudgetExceeded(report),
            Err(FitStop::InternalFailure(message)) => return ConformanceResolution::InternalFailure(message.into_boxed_str()),
        }
    }
    let discovery = match index.query_exact_controlled(store, target, trait_ref, None, &mut DiscoveryControl::new(budget, cancellation), depth, peak) {
        Ok(discovery) => discovery,
        Err(stop) => return stop.into(),
    };
    let exact_unresolved = !discovery.unresolved.is_empty();
    let matches = discovery.matches;
    let unresolved_match = || ConformanceResolution::Blocked(BlockReason::UnknownType(UnknownReason::InferenceBlocked));
    if matches.is_empty() {
        // Inheritance is a fallback only after the direct bucket is excluded.
        // A possibly applicable direct head has not authorized that fallback.
        if exact_unresolved {
            return unresolved_match();
        }
        let discovery = match index.query_inherited_target_controlled(
            store,
            target,
            &trait_ref.declaration,
            trait_surfaces,
            None,
            None,
            &mut DiscoveryControl::new(budget, cancellation),
            depth,
            peak,
        ) {
            Ok(discovery) => discovery,
            Err(stop) => return stop.into(),
        };
        let mut derived = Vec::new();
        let mut failures = Vec::new();
        for unresolved in discovery.unresolved {
            if cancellation.is_cancelled() {
                return ConformanceResolution::Cancelled;
            }
            if unresolved.declaration == trait_ref.declaration {
                continue;
            }
            let closure = match crate::traits::instantiated_supertrait_closure_controlled(
                trait_surfaces,
                &unresolved,
                store,
                None,
                &mut DiscoveryControl::new(budget, cancellation),
                depth + 1,
                peak,
            ) {
                Ok(closure) => closure,
                Err(stop) => return stop.into(),
            };
            match closure {
                Some(closure) if closure.iter().all(|parent| trait_applications_definitively_distinct(store, parent, trait_ref)) => {}
                Some(_) => failures.push(unresolved_match()),
                None => failures.push(ConformanceResolution::Blocked(BlockReason::SuppressedDependency)),
            }
        }
        for head in discovery.matches {
            if cancellation.is_cancelled() {
                return ConformanceResolution::Cancelled;
            }
            if head.exact_trait_ref.declaration == trait_ref.declaration {
                continue;
            }
            let implied = match crate::traits::instantiated_supertrait_closure_controlled(
                trait_surfaces,
                &head.exact_trait_ref,
                store,
                None,
                &mut DiscoveryControl::new(budget, cancellation),
                depth + 1,
                peak,
            ) {
                Ok(Some(implied)) => implied,
                Ok(None) => {
                    failures.push(ConformanceResolution::Blocked(BlockReason::SuppressedDependency));
                    continue;
                }
                Err(stop) => return stop.into(),
            };
            if !implied.contains(trait_ref) {
                if implied.iter().any(|parent| !trait_applications_definitively_distinct(store, parent, trait_ref)) {
                    failures.push(unresolved_match());
                }
                continue;
            }

            let self_target = index
                .get(&head.head_id)
                .map(|contribution| impl_head_receiver_view(store, contribution.target_head, target))
                .unwrap_or(target);
            if self_target != target && !crate::traits::trait_allows_exact_case_inheritance(trait_surface, Some(trait_surfaces), store) {
                continue;
            }

            match resolve_conformance_evidence_with_control(
                index,
                plans,
                trait_surfaces,
                declarations,
                store,
                hierarchy,
                self_target,
                &head.exact_trait_ref,
                budget,
                cancellation,
                depth + 1,
                peak,
                preserve_relation_pairs,
            ) {
                ConformanceResolution::Proven(child_evidence) => {
                    let parent_environment = conformance_environment(store, Some(declarations), trait_surface, trait_ref, self_target, &head.impl_bindings);
                    let parent_views = trait_surface.instantiate(store, &parent_environment);
                    let mut parent_requirements = BTreeMap::new();
                    for requirement in trait_surface.members.keys() {
                        let Some(selection) = child_evidence.requirements.get(requirement) else {
                            failures.push(ConformanceResolution::Incomplete(child_evidence.source_impl.clone()));
                            parent_requirements.clear();
                            break;
                        };
                        parent_requirements.insert(requirement.clone(), selection.clone());
                    }
                    if parent_requirements.len() != trait_surface.members.len() {
                        continue;
                    }

                    let mut parent_associated_types = BTreeMap::new();
                    for requirement in trait_surface.associated_types.keys() {
                        let Some(binding) = child_evidence.associated_types.get(requirement) else {
                            failures.push(ConformanceResolution::Incomplete(child_evidence.source_impl.clone()));
                            parent_associated_types.clear();
                            break;
                        };
                        let mut binding = binding.clone();
                        if let AssociatedTypeBindingValue::Type(value) = binding.value {
                            binding.value = AssociatedTypeBindingValue::Type(
                                crate::types::environment::TypeView::new(value, parent_environment.clone()).materialize(store),
                            );
                        }
                        parent_associated_types.insert(requirement.clone(), binding);
                    }
                    if parent_associated_types.len() != trait_surface.associated_types.len() {
                        continue;
                    }

                    let trait_header_contract = trait_surface.generic_signature.as_ref().map_or_else(Vec::new, |signature| {
                        crate::traits::instantiate_trait_generic_contract(store, signature, self_target, trait_ref)
                    });
                    let Some(source_plan) = plans.get(&child_evidence.source_head) else {
                        return ConformanceResolution::InvalidSource(child_evidence.source_impl.clone());
                    };
                    let requirement_views = crate::checker::analysis_map::AnalysisMap::from_source(parent_views);
                    let requirements = crate::checker::analysis_map::AnalysisMap::from_source(parent_requirements);
                    let associated_types = crate::checker::analysis_map::AnalysisMap::from_source(parent_associated_types);
                    let fingerprint = conformance_evidence_fingerprint(
                        source_plan.fingerprint,
                        target,
                        trait_ref,
                        &parent_environment,
                        &requirement_views,
                        &requirements,
                        &associated_types,
                        &trait_header_contract,
                        store,
                    );
                    let parent_evidence = Arc::new(ConformanceEvidence {
                        source_head: child_evidence.source_head.clone(),
                        source_impl: child_evidence.source_impl.clone(),
                        exact_target: target,
                        exact_trait_ref: trait_ref.clone(),
                        impl_environment: parent_environment,
                        requirement_views,
                        requirements,
                        associated_types,
                        trait_header_contract: trait_header_contract.into_boxed_slice(),
                        trait_header_conformance_proofs: None,
                        fingerprint,
                    });
                    derived.push(parent_evidence);
                }
                ConformanceResolution::NotDeclared => {}
                terminal @ (ConformanceResolution::Cancelled | ConformanceResolution::BudgetExceeded(_) | ConformanceResolution::InternalFailure(_)) => {
                    return terminal;
                }
                other => failures.push(other),
            }
        }
        return classify_raw_conformance_candidates(derived, failures);
    }
    if matches.len() > 1 {
        return ConformanceResolution::CoherenceConflict(matches.into_iter().map(|item| item.impl_id).collect::<Vec<_>>().into_boxed_slice());
    }
    let result = instantiate_exact_conformance_head(
        index,
        plans,
        trait_surfaces,
        trait_surface,
        declarations,
        store,
        hierarchy,
        target,
        trait_ref,
        &matches[0],
        budget,
        cancellation,
        depth,
        peak,
        preserve_relation_pairs,
    );
    if !exact_unresolved {
        return result;
    }
    // Do not discard operational or coherence failures from the matched
    // candidate merely because another head could not be instantiated.
    match result {
        ConformanceResolution::Proven(evidence) => classify_raw_conformance_candidates(vec![evidence], vec![unresolved_match()]),
        other => classify_raw_conformance_candidates(Vec::new(), vec![unresolved_match(), other]),
    }
}

/// Instantiates a selected source head without redoing candidate selection.
/// This is raw witness formation, not a completed generic conformance proof.
#[allow(clippy::too_many_arguments)]
fn instantiate_exact_conformance_head(
    index: &ConformanceIndex,
    plans: &ConformanceWitnessPlans,
    trait_surfaces: &TraitSurfaceTable,
    trait_surface: &TraitSurface,
    declarations: &DeclarationTypeTable,
    store: &mut TypeStore,
    hierarchy: &dyn TypeHierarchy,
    target: TypeId,
    trait_ref: &TraitRef,
    head: &ConformanceHeadMatch,
    budget: &mut QueryBudget,
    cancellation: &CancellationToken,
    depth: u64,
    peak: &mut u16,
    preserve_relation_pairs: bool,
) -> ConformanceResolution {
    let Some(plan) = plans.get(&head.head_id) else {
        return ConformanceResolution::InvalidSource(head.impl_id.clone());
    };
    if let ConformanceCompleteness::Incomplete { .. } = &plan.completeness {
        return ConformanceResolution::Incomplete(head.impl_id.clone());
    }
    if let Some(resolution) = plan.completeness.clone().into_resolution(head.impl_id.clone()) {
        let has_deferred_selection = plan
            .requirements
            .values()
            .any(|selection| matches!(selection, RequirementSelectionTemplate::ConditionalInherent { .. }));
        if !has_deferred_selection {
            return resolution;
        }
    }
    if let Some(signature) = &plan.generic_signature {
        let mut substitution = TypeSubstitution::new();
        for (&parameter, &argument) in &head.impl_bindings {
            substitution.bind_classified_term(store, parameter, argument);
        }
        use crate::types::fits::{Fit, FitStop, value_bindings_fit_with_control};
        match value_bindings_fit_with_control(
            store,
            hierarchy,
            &signature.parameters,
            &substitution,
            budget,
            cancellation,
            depth + 1,
            peak,
            preserve_relation_pairs,
        ) {
            Ok(Fit::Yes) => {}
            Ok(Fit::No(_)) => return ConformanceResolution::NotDeclared,
            Ok(Fit::Unknown) => return ConformanceResolution::Unknown(UnknownReason::UnderconstrainedTypeVariable),
            Err(FitStop::Cancelled) => return ConformanceResolution::Cancelled,
            Err(FitStop::BudgetExceeded(report)) => return ConformanceResolution::BudgetExceeded(report),
            Err(FitStop::InternalFailure(message)) => return ConformanceResolution::InternalFailure(message.into_boxed_str()),
        }
    }
    let self_target = index
        .get(&head.head_id)
        .map(|contribution| impl_head_receiver_view(store, contribution.target_head, target))
        .unwrap_or(target);
    if self_target != target && !crate::traits::trait_allows_exact_case_inheritance(trait_surface, Some(trait_surfaces), store) {
        return ConformanceResolution::NotDeclared;
    }
    let environment = conformance_environment(store, Some(declarations), trait_surface, &head.exact_trait_ref, self_target, &head.impl_bindings);
    let mut requirements = BTreeMap::new();
    for (requirement, selection) in &plan.requirements {
        let selection = match selection {
            RequirementSelectionTemplate::ConditionalInherent {
                candidate,
                pending: _pending,
                fallback,
            } => {
                let control = CheckerControl::new(*budget, cancellation);
                let specialization = crate::types::specialization::specialize_receiver_to_owner(store, hierarchy, target, &candidate.owner, &control);
                *budget = *control.budget.borrow();
                let owner_specialization = match specialization {
                    Ok(specialization) => specialization,
                    Err(error) => {
                        let state = match error {
                            crate::types::specialization::ReceiverSpecializationFailure::Blocked(reason) => ConformanceCompleteness::Blocked(reason),
                            crate::types::specialization::ReceiverSpecializationFailure::Cancelled => ConformanceCompleteness::Cancelled,
                            crate::types::specialization::ReceiverSpecializationFailure::BudgetExceeded(report) => {
                                ConformanceCompleteness::BudgetExceeded(report)
                            }
                            other => {
                                ConformanceCompleteness::InternalFailure(format!("deferred inherent witness specialization failed: {other:?}").into_boxed_str())
                            }
                        };
                        return state
                            .into_resolution(head.impl_id.clone())
                            .expect("terminal specialization state must produce a resolution");
                    }
                };
                let owner_view = owner_specialization.path.last().map(|step| step.specialized_form).unwrap_or(target);
                let Some(domain) = candidate.conditional_domain.as_ref() else {
                    return ConformanceResolution::InternalFailure("deferred inherent witness has no retained applicability domain".into());
                };
                match check_impl_domain_applicability_at_depth(
                    store,
                    hierarchy,
                    domain,
                    target,
                    owner_view,
                    &[],
                    budget,
                    cancellation,
                    depth + 1,
                    peak,
                    preserve_relation_pairs,
                ) {
                    ImplApplicabilityResult::Applicable(applicability) => RequirementSelectionTemplate::InherentCallable {
                        callable: candidate.callable.clone(),
                        conditional_impl: Some(candidate.conditional_impl.clone().expect("conditional candidate has impl provenance")),
                        applicability: Some(applicability),
                    },
                    ImplApplicabilityResult::NotApplicable => {
                        let Some(fallback) = fallback else {
                            return ConformanceResolution::Incomplete(head.impl_id.clone());
                        };
                        specialize_requirement_selection(store, fallback, &environment)
                    }
                    other => {
                        return applicability_to_completeness(other)
                            .into_resolution(head.impl_id.clone())
                            .expect("terminal applicability state must produce a resolution");
                    }
                }
            }
            _ => specialize_requirement_selection(store, selection, &environment),
        };
        requirements.insert(requirement.clone(), selection);
    }
    let mut associated_types = plan
        .associated_type_plan
        .bindings
        .iter()
        .map(|(requirement, binding)| {
            (
                requirement.clone(),
                ExactAssociatedTypeBinding {
                    requirement: requirement.clone(),
                    value: match &binding.value_template {
                        AssociatedTypeBindingValue::Type(value) => {
                            AssociatedTypeBindingValue::Type(crate::types::environment::TypeView::new(*value, environment.clone()).materialize(store))
                        }
                        AssociatedTypeBindingValue::Dynamic => AssociatedTypeBindingValue::Dynamic,
                    },
                    source_impl: binding.source_impl.clone(),
                    source: binding.source.clone(),
                },
            )
        })
        .collect::<AnalysisMap<_, _>>();
    for requirement in plan.associated_type_plan.bindings.keys() {
        let value = associated_types
            .get(requirement)
            .expect("associated binding was staged before exact normalization")
            .value
            .clone();
        let AssociatedTypeBindingValue::Type(value) = value else {
            continue;
        };
        let mut normalization_context = crate::types::ProjectionNormalizationContext::new(
            crate::types::ProjectionNormalizationMode::Exact {
                conformance_index: index,
                witness_plans: plans,
                trait_surfaces,
                derived_rules: None,
                declarations,
                hierarchy,
            },
            budget,
            cancellation,
        )
        .with_current_exact_evidence(target, trait_ref, &associated_types)
        .with_proof_depth(depth + 1, preserve_relation_pairs);
        let result = crate::types::normalize_type(store, value, &mut normalization_context);
        *peak = (*peak).max(normalization_context.peak_depth);
        let value = match result {
            crate::types::ProjectionNormalizationResult::Normalized(value) | crate::types::ProjectionNormalizationResult::Symbolic(value) => value,
            other => return projection_result_to_conformance_resolution(other, head.impl_id.clone()),
        };
        associated_types
            .get_source_mut(requirement)
            .expect("exact associated bindings are source mutable")
            .expect("associated binding remains staged")
            .value = AssociatedTypeBindingValue::Type(value);
    }
    let mut trait_header_contract = Vec::new();
    if let Some(signature) = &trait_surface.generic_signature {
        let contract_constraints = crate::traits::instantiate_trait_generic_contract_for_term(store, signature, &TypeTerm::Canonical(self_target), trait_ref);
        trait_header_contract.reserve(contract_constraints.len());
        for constraint in contract_constraints {
            let mut normalization_context = crate::types::ProjectionNormalizationContext::new(
                crate::types::ProjectionNormalizationMode::Exact {
                    conformance_index: index,
                    witness_plans: plans,
                    trait_surfaces,
                    derived_rules: None,
                    declarations,
                    hierarchy,
                },
                budget,
                cancellation,
            )
            .with_current_exact_evidence(target, trait_ref, &associated_types)
            .with_proof_depth(depth + 1, preserve_relation_pairs);
            let result = normalize_exact_trait_contract_constraint(store, constraint, &mut normalization_context);
            *peak = (*peak).max(normalization_context.peak_depth);
            let constraint = match result {
                Ok(constraint) => constraint,
                Err(result) => return projection_result_to_conformance_resolution(result, head.impl_id.clone()),
            };

            match &constraint {
                GenericConstraint::Conforms {
                    subject: TypeTerm::Canonical(target_ty),
                    trait_ref: prerequisite_trait,
                } => {
                    let discovery = match index.query_exact_controlled(
                        store,
                        *target_ty,
                        prerequisite_trait,
                        None,
                        &mut DiscoveryControl::new(budget, cancellation),
                        depth,
                        peak,
                    ) {
                        Ok(discovery) => discovery,
                        Err(stop) => return stop.into(),
                    };
                    if discovery.matches.is_empty() {
                        if !discovery.unresolved.is_empty() {
                            return ConformanceResolution::Blocked(BlockReason::UnknownType(UnknownReason::InferenceBlocked));
                        }
                        return ConformanceResolution::InvalidSource(head.impl_id.clone());
                    }
                }
                GenericConstraint::Conforms { .. } => return ConformanceResolution::InvalidSource(head.impl_id.clone()),
                GenericConstraint::Equivalent { left, right } if left != right => {
                    return ConformanceResolution::InvalidSource(head.impl_id.clone());
                }
                GenericConstraint::Equivalent { .. } | GenericConstraint::Subtype { .. } => {}
            }
            trait_header_contract.push(constraint);
        }
    }
    let trait_header_contract = trait_header_contract.into_boxed_slice();
    let mut requirement_views = trait_surface.instantiate(store, &environment);
    for view in requirement_views.values_mut() {
        view.signature = view.signature.declaration_contract().to_initial_effective_signature();
        view.signature = match normalize_exact_requirement_signature_with_control(
            store,
            trait_ref,
            target,
            &associated_types,
            index,
            plans,
            trait_surfaces,
            declarations,
            hierarchy,
            view.signature.clone(),
            budget,
            cancellation,
            depth + 1,
            peak,
            preserve_relation_pairs,
        ) {
            Ok(signature) => signature,
            Err(result) => return projection_result_to_conformance_resolution(result, head.impl_id.clone()),
        };
    }
    let requirement_views: AnalysisMap<_, _> = requirement_views.into();
    let requirements: AnalysisMap<_, _> = requirements.into();
    let fingerprint = conformance_evidence_fingerprint(
        plan.fingerprint,
        target,
        &head.exact_trait_ref,
        &environment,
        &requirement_views,
        &requirements,
        &associated_types,
        &trait_header_contract,
        store,
    );
    ConformanceResolution::Proven(Arc::new(ConformanceEvidence {
        source_head: head.head_id.clone(),
        source_impl: head.impl_id.clone(),
        exact_target: target,
        exact_trait_ref: head.exact_trait_ref.clone(),
        impl_environment: environment,
        requirement_views,
        requirements,
        associated_types,
        trait_header_contract,
        trait_header_conformance_proofs: None,
        fingerprint,
    }))
}

pub(crate) fn instantiate_conformance_requirements(
    store: &mut TypeStore,
    declarations: Option<&DeclarationTypeTable>,
    trait_surface: &TraitSurface,
    trait_ref: &TraitRef,
    target: TypeId,
    impl_bindings: &HashMap<TypeParameterId, TypeId>,
) -> BTreeMap<crate::traits::TraitRequirementId, InstantiatedTraitRequirement> {
    let environment = conformance_environment(store, declarations, trait_surface, trait_ref, target, impl_bindings);
    let mut views = trait_surface.instantiate(store, &environment);
    // Structural evidence retains only declaration-derived signature state.
    for view in views.values_mut() {
        view.signature = view.signature.declaration_contract().to_initial_effective_signature();
    }
    views
}

/// Specializes a target-owned type (such as a data component declaration
/// type) through the source or exact conformance target environment.
pub(crate) fn specialize_conformance_target_type(
    store: &mut TypeStore,
    declarations: &DeclarationTypeTable,
    target: TypeId,
    impl_bindings: &HashMap<TypeParameterId, TypeId>,
    ty: TypeId,
) -> TypeId {
    let mut environment = TypeEnvironment::new();
    for (&parameter, &binding) in impl_bindings {
        bind_classified_environment_term(store, &mut environment, parameter, binding);
    }
    bind_target_declaration_parameters(store, declarations, target, &mut environment);
    crate::types::environment::TypeView::new(ty, environment).materialize(store)
}

fn conformance_environment(
    store: &mut TypeStore,
    declarations: Option<&DeclarationTypeTable>,
    trait_surface: &TraitSurface,
    trait_ref: &TraitRef,
    target: TypeId,
    impl_bindings: &HashMap<TypeParameterId, TypeId>,
) -> TypeEnvironment {
    let mut environment = TypeEnvironment::new();
    for (&parameter, &binding) in impl_bindings {
        bind_classified_environment_term(store, &mut environment, parameter, binding);
    }
    if let Some(declarations) = declarations {
        bind_target_declaration_parameters(store, declarations, target, &mut environment);
    }
    if let Some(signature) = &trait_surface.generic_signature {
        for (&parameter, &argument) in signature.parameters.iter().zip(trait_ref.arguments.iter()) {
            let argument = if impl_bindings.is_empty() {
                argument
            } else {
                let substitution = environment.to_substitution();
                substitution.apply(store, argument)
            };
            bind_classified_environment_term(store, &mut environment, parameter, argument);
        }
    }
    environment.bind_self(target).expect("new type environment is mutable");
    environment
}

fn bind_classified_environment_term(store: &TypeStore, environment: &mut TypeEnvironment, parameter: TypeParameterId, argument: TypeId) {
    if store.type_parameter(parameter).value_classifier.is_some()
        && let TypeData::Exact(value) = store.get(argument)
    {
        environment.bind_value(parameter, *value).expect("new type environment is mutable");
    } else {
        environment.bind_param(parameter, argument).expect("new type environment is mutable");
    }
}

fn bind_target_declaration_parameters(store: &mut TypeStore, declarations: &DeclarationTypeTable, mut target: TypeId, environment: &mut TypeEnvironment) {
    while let TypeData::ExactCase { enum_type, .. } = store.get(target) {
        target = *enum_type;
    }
    let TypeData::Applied { origin, arguments } = store.get(target).clone() else {
        return;
    };
    let TypeData::Nominal { declaration } = store.get(origin).clone() else {
        return;
    };
    let Some(signature) = declarations.generic_signature(&declaration) else {
        return;
    };
    let substitution = environment.to_substitution();
    for (&parameter, argument) in signature.parameters.iter().zip(arguments.iter()) {
        match *argument {
            StaticArgument::Term(term) => {
                let specialized = substitution.apply(store, term);
                bind_classified_environment_term(store, environment, parameter, specialized);
            }
            StaticArgument::Value(value) => environment.bind_value(parameter, value).expect("new type environment is mutable"),
            StaticArgument::RecordRow(row) => environment.bind_row(parameter, row).expect("new type environment is mutable"),
            StaticArgument::DynamicType => environment.bind_dynamic(parameter).expect("new type environment is mutable"),
        }
    }
}

fn specialize_requirement_selection(
    store: &mut TypeStore,
    selection: &RequirementSelectionTemplate,
    environment: &TypeEnvironment,
) -> RequirementSelectionTemplate {
    match selection {
        RequirementSelectionTemplate::DataComponent { component, specialized_type } => RequirementSelectionTemplate::DataComponent {
            component: component.clone(),
            specialized_type: crate::types::environment::TypeView::new(*specialized_type, environment.clone()).materialize(store),
        },
        RequirementSelectionTemplate::ConformanceCallable { callable } => RequirementSelectionTemplate::ConformanceCallable { callable: callable.clone() },
        RequirementSelectionTemplate::InherentCallable {
            callable,
            conditional_impl,
            applicability,
        } => RequirementSelectionTemplate::InherentCallable {
            callable: callable.clone(),
            conditional_impl: conditional_impl.clone(),
            applicability: applicability
                .as_ref()
                .map(|applicability| specialize_inherent_applicability(store, applicability, environment)),
        },
        RequirementSelectionTemplate::TraitDefault { callable } => RequirementSelectionTemplate::TraitDefault { callable: callable.clone() },
        RequirementSelectionTemplate::ConditionalInherent { candidate, pending, fallback } => RequirementSelectionTemplate::ConditionalInherent {
            candidate: candidate.clone(),
            pending: pending.clone(),
            fallback: fallback
                .as_ref()
                .map(|fallback| Box::new(specialize_requirement_selection(store, fallback, environment))),
        },
    }
}

fn specialize_inherent_applicability(
    store: &mut TypeStore,
    applicability: &InherentImplSpecialization,
    environment: &TypeEnvironment,
) -> InherentImplSpecialization {
    let materialize = |store: &mut TypeStore, ty| crate::types::environment::TypeView::new(ty, environment.clone()).materialize(store);
    let bindings = applicability
        .bindings
        .iter()
        .map(|(&parameter, &ty)| (parameter, materialize(store, ty)))
        .collect();
    let mut specialized_environment = TypeEnvironment::new();
    for (&parameter, &ty) in &applicability.environment.bindings {
        let specialized = materialize(store, ty);
        bind_classified_environment_term(store, &mut specialized_environment, parameter, specialized);
    }
    for (&parameter, &value) in &applicability.environment.value_bindings {
        specialized_environment.bind_value(parameter, value).expect("new type environment is mutable");
    }
    for &parameter in &applicability.environment.dynamic_bindings {
        specialized_environment.bind_dynamic(parameter).expect("new type environment is mutable");
    }
    for (&parameter, &row) in &applicability.environment.row_bindings {
        specialized_environment.bind_row(parameter, row).expect("new type environment is mutable");
    }
    if let Some(self_binding) = applicability.environment.self_binding {
        specialized_environment
            .bind_self(materialize(store, self_binding))
            .expect("new type environment is mutable");
    }
    InherentImplSpecialization {
        impl_id: applicability.impl_id.clone(),
        receiver: materialize(store, applicability.receiver),
        owner_view: materialize(store, applicability.owner_view),
        bindings,
        environment: specialized_environment,
        conformance_provenance: applicability.conformance_provenance.clone(),
    }
}

#[derive(Clone, Debug, Default)]
struct ConformanceSecondary {
    by_trait: BTreeMap<(DeclarationId, usize), BTreeSet<ConformanceHeadId>>,
    by_trait_target: BTreeMap<((DeclarationId, usize), ConformanceTarget), BTreeSet<ConformanceHeadId>>,
    by_target: BTreeMap<ConformanceTarget, BTreeSet<ConformanceHeadId>>,
    by_impl: BTreeMap<ImplId, BTreeSet<ConformanceHeadId>>,
    by_module: BTreeMap<crate::identity::ModuleId, BTreeSet<ImplId>>,
}

impl ConformanceSecondary {
    fn insert(&mut self, contribution: &ConformanceContribution) {
        let head_id = &contribution.head_id;
        let trait_key = (contribution.trait_ref.declaration.clone(), contribution.trait_ref.arguments.len());
        self.by_trait.entry(trait_key.clone()).or_default().insert(head_id.clone());
        self.by_trait_target
            .entry((trait_key, contribution.target.clone()))
            .or_default()
            .insert(head_id.clone());
        self.by_target.entry(contribution.target.clone()).or_default().insert(head_id.clone());
        self.by_impl.entry(contribution.impl_id.clone()).or_default().insert(head_id.clone());
        self.by_module
            .entry(head_id.source_impl.module.clone())
            .or_default()
            .insert(contribution.impl_id.clone());
    }

    fn remove_contribution(&mut self, contribution: &ConformanceContribution) {
        let head_id = &contribution.head_id;
        let trait_key = (contribution.trait_ref.declaration.clone(), contribution.trait_ref.arguments.len());
        if let Some(bucket) = self.by_trait.get_mut(&trait_key) {
            bucket.remove(head_id);
            if bucket.is_empty() {
                self.by_trait.remove(&trait_key);
            }
        }
        let tt_key = (trait_key, contribution.target.clone());
        if let Some(bucket) = self.by_trait_target.get_mut(&tt_key) {
            bucket.remove(head_id);
            if bucket.is_empty() {
                self.by_trait_target.remove(&tt_key);
            }
        }
        if let Some(bucket) = self.by_target.get_mut(&contribution.target) {
            bucket.remove(head_id);
            if bucket.is_empty() {
                self.by_target.remove(&contribution.target);
            }
        }
        if let Some(bucket) = self.by_impl.get_mut(&contribution.impl_id) {
            bucket.remove(head_id);
            if bucket.is_empty() {
                self.by_impl.remove(&contribution.impl_id);
                if let Some(mod_impls) = self.by_module.get_mut(&head_id.source_impl.module) {
                    mod_impls.remove(&contribution.impl_id);
                    if mod_impls.is_empty() {
                        self.by_module.remove(&head_id.source_impl.module);
                    }
                }
            }
        }
    }

    fn collect_exact_layer<'a>(&'a self, trait_key: &(DeclarationId, usize), targets: Option<&[ConformanceTarget]>, out: &mut Vec<&'a ConformanceHeadId>) {
        #[cfg(feature = "perf-observability")]
        telos_observability::PerfContext::current_thread().record_counter(telos_observability::PerfCounter::ConformanceBucketReads, 1);
        match targets {
            None => {
                if let Some(bucket) = self.by_trait.get(trait_key) {
                    out.extend(bucket.iter());
                }
            }
            Some([single]) => {
                if let Some(bucket) = self.by_trait_target.get(&(trait_key.clone(), single.clone())) {
                    out.extend(bucket.iter());
                }
            }
            Some(many) => {
                let mut merged = BTreeSet::new();
                for target in many {
                    if let Some(bucket) = self.by_trait_target.get(&(trait_key.clone(), target.clone())) {
                        merged.extend(bucket.iter());
                    }
                }
                out.extend(merged);
            }
        }
    }

    fn collect_target_layer<'a>(&'a self, targets: &[ConformanceTarget], out: &mut Vec<&'a ConformanceHeadId>) {
        #[cfg(feature = "perf-observability")]
        telos_observability::PerfContext::current_thread().record_counter(telos_observability::PerfCounter::ConformanceBucketReads, 1);
        if let [single] = targets {
            if let Some(bucket) = self.by_target.get(single) {
                out.extend(bucket.iter());
            }
        } else {
            let mut merged = BTreeSet::new();
            for target in targets {
                if let Some(bucket) = self.by_target.get(target) {
                    merged.extend(bucket.iter());
                }
            }
            out.extend(merged);
        }
    }
}

fn classify_conformance_query_targets(store: &TypeStore, target: TypeId) -> Option<Vec<ConformanceTarget>> {
    match store.get(target) {
        TypeData::ExactCase { variant, enum_type } => {
            let mut targets = vec![ConformanceTarget::ExactEnumCase(store.variant_identity(*variant).clone())];
            if let Some(decl) = store.nominal_origin_declaration(*enum_type) {
                targets.push(ConformanceTarget::Declaration(decl.clone()));
            }
            Some(targets)
        }
        _ => {
            if let Some(decl) = store.nominal_origin_declaration(target) {
                Some(vec![ConformanceTarget::Declaration(decl.clone())])
            } else {
                structural_behavior_family(store, target).map(|family| vec![ConformanceTarget::Declaration(family.declaration())])
            }
        }
    }
}

/// Actual source-head discovery partition read by nominal proof evaluation.
/// `None` represents the conservative unclassified target fallback, not an
/// empty target set. This is session-local membership/header authority only.
#[derive(Clone, Debug, Eq, PartialEq, Hash, Ord, PartialOrd)]
pub enum ConformanceDiscoveryKey {
    Exact {
        trait_key: (DeclarationId, usize),
        targets: Option<Vec<ConformanceTarget>>,
    },
    Target {
        targets: Option<Vec<ConformanceTarget>>,
    },
}

/// Workspace-level source index for explicit conformance heads.
#[derive(Clone, Debug, Default)]
pub struct ConformanceIndex {
    parent: Option<Arc<Self>>,
    contributions: crate::parent_map::ParentMap<ConformanceHeadId, ConformanceContribution>,
    frozen_index: ConformanceSecondary,
    local_index: ConformanceSecondary,
}

impl ConformanceIndex {
    pub fn new() -> Self {
        Self::default()
    }

    /// Shares an immutable canonical conformance index with a local overlay.
    pub(crate) fn with_parent(parent: Arc<Self>) -> Self {
        assert!(parent.parent.is_none(), "conformance index parent must be a canonical root");
        Self {
            parent: Some(parent),
            contributions: crate::parent_map::ParentMap::default(),
            frozen_index: ConformanceSecondary::default(),
            local_index: ConformanceSecondary::default(),
        }
    }

    pub(crate) fn from_frozen_entries_with_allocation_budget(
        entries: Vec<(ConformanceHeadId, ConformanceContribution)>,
        allocations: &mut AllocationBudget,
    ) -> Result<Self, crate::parent_map::FrozenParentMapError> {
        let mut frozen_index = ConformanceSecondary::default();
        for (_, contribution) in &entries {
            frozen_index.insert(contribution);
        }
        Ok(Self {
            parent: None,
            contributions: crate::parent_map::ParentMap::from_frozen_entries_with_allocation_budget(entries, allocations)?,
            frozen_index,
            local_index: ConformanceSecondary::default(),
        })
    }

    pub fn insert(&mut self, contribution: ConformanceContribution) {
        assert!(
            !self.parent.as_ref().is_some_and(|parent| parent.get(&contribution.head_id).is_some()),
            "cannot overwrite a canonical conformance head"
        );
        if let Some(previous) = self.contributions.get(&contribution.head_id).cloned() {
            self.local_index.remove_contribution(&previous);
        }
        self.local_index.insert(&contribution);
        self.contributions.insert(contribution.head_id.clone(), contribution);
    }

    pub fn remove(&mut self, impl_id: &ImplId) {
        let Some(heads) = self.local_index.by_impl.get(impl_id).cloned() else {
            return;
        };
        for head_id in heads {
            if let Some(removed) = self.contributions.remove(&head_id) {
                self.local_index.remove_contribution(&removed);
            }
        }
    }

    pub fn remove_source(&mut self, module: &crate::identity::ModuleId) {
        let Some(implementations) = self.local_index.by_module.get(module).cloned() else {
            return;
        };
        for impl_id in implementations {
            self.remove(&impl_id);
        }
    }

    pub fn get(&self, head_id: &ConformanceHeadId) -> Option<&ConformanceContribution> {
        self.contributions
            .get(head_id)
            .or_else(|| self.parent.as_ref().and_then(|parent| parent.get(head_id)))
    }

    pub fn iter(&self) -> impl Iterator<Item = (&ConformanceHeadId, &ConformanceContribution)> {
        self.parent
            .iter()
            .flat_map(|parent| parent.contributions.iter())
            .chain(self.contributions.iter())
    }

    /// Returns the impl parameters of a matched head that the match left
    /// unbound. A non-empty result is a matcher bug: evidence built from such a
    /// match would leave the parameter free in its impl environment.
    pub fn unbound_impl_parameters(&self, head_match: &ConformanceHeadMatch) -> Vec<TypeParameterId> {
        let Some(contribution) = self.get(&head_match.head_id) else {
            return Vec::new();
        };
        contribution
            .generic_signature
            .as_ref()
            .map(|signature| {
                signature
                    .parameters
                    .iter()
                    .copied()
                    .filter(|parameter| !head_match.impl_bindings.contains_key(parameter))
                    .collect()
            })
            .unwrap_or_default()
    }

    fn instantiate_discovered_arguments(
        contribution: &ConformanceContribution,
        store: &mut TypeStore,
        bindings: &HashMap<TypeParameterId, TypeId>,
        collapse_surface: bool,
        control: &mut DiscoveryControl<'_>,
        depth: u64,
        peak: &mut u16,
    ) -> Result<Option<Vec<TypeId>>, DiscoveryStop> {
        let mut substitution = TypeSubstitution::new();
        for (&parameter, &ty) in bindings {
            control.step()?;
            substitution.bind_classified_term(store, parameter, ty);
        }
        let mut arguments = Vec::with_capacity(contribution.trait_ref.arguments.len());
        for &argument in contribution.trait_ref.arguments.iter() {
            control.step()?;
            let applied = match substitution.try_apply_controlled(store, argument, control, depth, peak) {
                Ok(applied) => applied,
                Err(crate::types::substitution::ControlledSubstitutionError::Formation(_)) => return Ok(None),
                Err(crate::types::substitution::ControlledSubstitutionError::Stopped(stop)) => return Err(stop),
            };
            let result = if collapse_surface {
                collapse_idempotent_behavioral_surface_controlled(store, applied, control, depth, peak)?
            } else {
                applied
            };
            arguments.push(result);
        }
        control.poll()?;
        Ok(Some(arguments))
    }

    fn discovered_bindings_complete(
        contribution: &ConformanceContribution,
        bindings: &HashMap<TypeParameterId, TypeId>,
        control: &mut DiscoveryControl<'_>,
    ) -> Result<bool, DiscoveryStop> {
        if let Some(signature) = &contribution.generic_signature {
            for parameter in signature.parameters.iter() {
                control.step()?;
                if !bindings.contains_key(parameter) {
                    return Ok(false);
                }
            }
        }
        Ok(true)
    }

    fn collect_exact_candidates(&self, trait_key: &(DeclarationId, usize), targets: Option<&[ConformanceTarget]>) -> Vec<&ConformanceContribution> {
        let mut head_ids = Vec::new();
        if let Some(parent) = &self.parent {
            parent.frozen_index.collect_exact_layer(trait_key, targets, &mut head_ids);
            let parent_frozen_end = head_ids.len();
            parent.local_index.collect_exact_layer(trait_key, targets, &mut head_ids);
            let mut result = Vec::with_capacity(head_ids.len());
            for id in &head_ids[..parent_frozen_end] {
                if let Some(c) = parent.contributions.get(id) {
                    result.push(c);
                }
            }
            for id in &head_ids[parent_frozen_end..] {
                if let Some(c) = parent.contributions.get(id) {
                    result.push(c);
                }
            }
            let mut local_ids = Vec::new();
            self.frozen_index.collect_exact_layer(trait_key, targets, &mut local_ids);
            self.local_index.collect_exact_layer(trait_key, targets, &mut local_ids);
            for id in local_ids {
                if let Some(c) = self.contributions.get(id) {
                    result.push(c);
                }
            }
            return result;
        }
        self.frozen_index.collect_exact_layer(trait_key, targets, &mut head_ids);
        self.local_index.collect_exact_layer(trait_key, targets, &mut head_ids);
        head_ids.into_iter().filter_map(|id| self.contributions.get(id)).collect()
    }

    fn collect_target_candidates(&self, targets: &[ConformanceTarget]) -> Vec<&ConformanceContribution> {
        let mut result = Vec::new();
        if let Some(parent) = &self.parent {
            let mut parent_ids = Vec::new();
            parent.frozen_index.collect_target_layer(targets, &mut parent_ids);
            parent.local_index.collect_target_layer(targets, &mut parent_ids);
            for id in parent_ids {
                if let Some(c) = parent.contributions.get(id) {
                    result.push(c);
                }
            }
        }
        let mut local_ids = Vec::new();
        self.frozen_index.collect_target_layer(targets, &mut local_ids);
        self.local_index.collect_target_layer(targets, &mut local_ids);
        for id in local_ids {
            if let Some(c) = self.contributions.get(id) {
                result.push(c);
            }
        }
        result
    }

    /// Returns every eligible source head matching the exact target and trait
    /// reference. Coherence is a separate query and must reject multiple
    /// matches rather than choosing by insertion or source order.
    pub fn query_exact(&self, store: &mut TypeStore, target: TypeId, trait_ref: &TraitRef) -> Vec<ConformanceHeadMatch> {
        self.query_exact_observed(store, target, trait_ref, None).matches
    }

    pub(crate) fn query_exact_observed(
        &self,
        store: &mut TypeStore,
        target: TypeId,
        trait_ref: &TraitRef,
        reads: Option<&mut BTreeSet<ConformanceDiscoveryKey>>,
    ) -> ConformanceDiscovery {
        self.query_exact_controlled(store, target, trait_ref, reads, &mut DiscoveryControl::unbounded(), 0, &mut 0)
            .expect("unbounded discovery cannot stop")
    }

    pub(crate) fn query_exact_controlled(
        &self,
        store: &mut TypeStore,
        target: TypeId,
        trait_ref: &TraitRef,
        reads: Option<&mut BTreeSet<ConformanceDiscoveryKey>>,
        control: &mut DiscoveryControl<'_>,
        depth: u64,
        peak: &mut u16,
    ) -> Result<ConformanceDiscovery, DiscoveryStop> {
        control.poll()?;
        let trait_key = (trait_ref.declaration.clone(), trait_ref.arguments.len());
        let target_classes = classify_conformance_query_targets(store, target);
        if let Some(reads) = reads {
            reads.insert(ConformanceDiscoveryKey::Exact {
                trait_key: trait_key.clone(),
                targets: target_classes.clone(),
            });
        }
        let candidates = self.collect_exact_candidates(&trait_key, target_classes.as_deref());
        let mut discovery = ConformanceDiscovery::default();
        for contribution in candidates {
            control.step()?;
            if !contribution.is_lookup_eligible() {
                continue;
            }
            #[cfg(feature = "perf-observability")]
            telos_observability::PerfContext::current_thread().record_counter(telos_observability::PerfCounter::ConformanceContributionsExamined, 1);
            if contribution.trait_ref.declaration != trait_ref.declaration || contribution.trait_ref.arguments.len() != trait_ref.arguments.len() {
                continue;
            }
            let owner = impl_head_receiver_view(store, contribution.target_head, target);
            let equations = std::iter::once((contribution.target_head, owner))
                .chain(contribution.trait_ref.arguments.iter().copied().zip(trait_ref.arguments.iter().copied()));
            let bindings = match match_directional_discovery_controlled(store, &contribution.impl_id, equations, control, depth, peak)? {
                DirectionalDiscoveryMatch::Matched(bindings) => bindings,
                DirectionalDiscoveryMatch::Excluded => continue,
                DirectionalDiscoveryMatch::Unresolved => {
                    discovery.unresolved.push(contribution.trait_ref.clone());
                    continue;
                }
            };
            {
                let Some(arguments) = Self::instantiate_discovered_arguments(contribution, store, &bindings, true, control, depth, peak)? else {
                    discovery.unresolved.push(contribution.trait_ref.clone());
                    continue;
                };
                let exact_trait_ref = TraitRef::new(trait_ref.declaration.clone(), arguments.into_boxed_slice());
                let head_match = ConformanceHeadMatch {
                    head_id: contribution.head_id.clone(),
                    impl_id: contribution.impl_id.clone(),
                    exact_target: target,
                    exact_trait_ref,
                    impl_bindings: bindings,
                };
                if Self::discovered_bindings_complete(contribution, &head_match.impl_bindings, control)? {
                    discovery.matches.push(head_match);
                } else {
                    discovery.unresolved.push(contribution.trait_ref.clone());
                }
            }
        }
        control.poll()?;
        Ok(discovery)
    }

    #[cfg(test)]
    pub(crate) fn query_exact_reference(&self, store: &mut TypeStore, target: TypeId, trait_ref: &TraitRef) -> Vec<ConformanceHeadMatch> {
        let mut matches = Vec::new();
        for (_, contribution) in self.iter().filter(|(_, contribution)| contribution.is_lookup_eligible()) {
            if contribution.trait_ref.declaration != trait_ref.declaration || contribution.trait_ref.arguments.len() != trait_ref.arguments.len() {
                continue;
            }
            let mut bindings = HashMap::new();
            if !match_impl_domain_head(store, contribution.target_head, target, &contribution.impl_id, &mut bindings) {
                continue;
            }
            if contribution
                .trait_ref
                .arguments
                .iter()
                .zip(trait_ref.arguments.iter())
                .all(|(&head, &actual)| match_impl_domain_head(store, head, actual, &contribution.impl_id, &mut bindings))
            {
                let substitution = bindings.iter().fold(TypeSubstitution::new(), |mut substitution, (&parameter, &ty)| {
                    substitution.bind_classified_term(store, parameter, ty);
                    substitution
                });
                let Ok(arguments) = contribution
                    .trait_ref
                    .arguments
                    .iter()
                    .map(|&argument| {
                        let applied = substitution.try_apply(store, argument)?;
                        Ok(collapse_idempotent_behavioral_surface(store, applied))
                    })
                    .collect::<Result<Vec<_>, crate::types::substitution::TypeSubstitutionError>>()
                else {
                    continue;
                };
                let exact_trait_ref = TraitRef::new(trait_ref.declaration.clone(), arguments.into_boxed_slice());
                let head_match = ConformanceHeadMatch {
                    head_id: contribution.head_id.clone(),
                    impl_id: contribution.impl_id.clone(),
                    exact_target: target,
                    exact_trait_ref,
                    impl_bindings: bindings,
                };
                matches.push(head_match);
            }
        }
        matches
    }

    /// Returns eligible conformance heads whose target pattern matches an
    /// exact target, with every trait argument fully determined by that
    /// target. This is used when a derived conformance must inspect the
    /// concrete trait applications carried by source heads.
    #[allow(dead_code)]
    pub(crate) fn query_target(&self, store: &mut TypeStore, target: TypeId) -> Vec<ConformanceHeadMatch> {
        self.query_target_observed(store, target, None).matches
    }

    #[allow(dead_code)]
    pub(crate) fn query_target_observed(
        &self,
        store: &mut TypeStore,
        target: TypeId,
        reads: Option<&mut BTreeSet<ConformanceDiscoveryKey>>,
    ) -> ConformanceDiscovery {
        self.query_target_controlled(store, target, reads, &mut DiscoveryControl::unbounded(), 0, &mut 0)
            .expect("unbounded discovery cannot stop")
    }

    #[allow(dead_code)]
    pub(crate) fn query_target_controlled(
        &self,
        store: &mut TypeStore,
        target: TypeId,
        reads: Option<&mut BTreeSet<ConformanceDiscoveryKey>>,
        control: &mut DiscoveryControl<'_>,
        depth: u64,
        peak: &mut u16,
    ) -> Result<ConformanceDiscovery, DiscoveryStop> {
        self.query_target_filtered_controlled(store, target, reads, None, control, depth, peak)
    }

    /// Discovers only potential inherited witnesses. An exact trait bucket
    /// has already been searched by the caller. A well-formed leaf contract
    /// has a complete empty supertrait closure regardless of target matching.
    /// Missing/malformed surfaces still require the original discovery path.
    /// The full target partition and consulted surface identities are retained
    /// so later changes to a leaf contract invalidate the exclusion.
    pub(crate) fn query_inherited_target_controlled(
        &self,
        store: &mut TypeStore,
        target: TypeId,
        requested: &DeclarationId,
        surfaces: &TraitSurfaceTable,
        reads: Option<&mut BTreeSet<ConformanceDiscoveryKey>>,
        surface_reads: Option<&mut BTreeSet<DeclarationId>>,
        control: &mut DiscoveryControl<'_>,
        depth: u64,
        peak: &mut u16,
    ) -> Result<ConformanceDiscovery, DiscoveryStop> {
        self.query_target_filtered_controlled(store, target, reads, Some((requested, surfaces, surface_reads)), control, depth, peak)
    }

    fn query_target_filtered_controlled(
        &self,
        store: &mut TypeStore,
        target: TypeId,
        reads: Option<&mut BTreeSet<ConformanceDiscoveryKey>>,
        mut inherited: Option<(&DeclarationId, &TraitSurfaceTable, Option<&mut BTreeSet<DeclarationId>>)>,
        control: &mut DiscoveryControl<'_>,
        depth: u64,
        peak: &mut u16,
    ) -> Result<ConformanceDiscovery, DiscoveryStop> {
        control.poll()?;
        let target_classes = classify_conformance_query_targets(store, target);
        if let Some(reads) = reads {
            reads.insert(ConformanceDiscoveryKey::Target {
                targets: target_classes.clone(),
            });
        }
        let candidates: Vec<&ConformanceContribution> = match target_classes.as_deref() {
            Some(classes) => self.collect_target_candidates(classes),
            None => self.iter().map(|(_, c)| c).collect(),
        };
        let mut discovery = ConformanceDiscovery::default();
        for contribution in candidates {
            control.step()?;
            if !contribution.is_lookup_eligible() {
                continue;
            }
            if let Some((requested, surfaces, surface_reads)) = inherited.as_mut() {
                let declaration = &contribution.trait_ref.declaration;
                if declaration == *requested {
                    continue;
                }
                if let Some(reads) = surface_reads.as_deref_mut() {
                    reads.insert(declaration.clone());
                }
                if surfaces.get(declaration).is_some_and(|surface| {
                    surface.direct_supertraits.is_empty()
                        && surface.generic_signature.as_ref().map_or(0, |signature| signature.parameters.len()) == contribution.trait_ref.arguments.len()
                }) {
                    continue;
                }
            }
            #[cfg(feature = "perf-observability")]
            telos_observability::PerfContext::current_thread().record_counter(telos_observability::PerfCounter::ConformanceContributionsExamined, 1);
            let owner = impl_head_receiver_view(store, contribution.target_head, target);
            let bindings = match match_directional_discovery_controlled(
                store,
                &contribution.impl_id,
                std::iter::once((contribution.target_head, owner)),
                control,
                depth,
                peak,
            )? {
                DirectionalDiscoveryMatch::Matched(bindings) => bindings,
                DirectionalDiscoveryMatch::Excluded => continue,
                DirectionalDiscoveryMatch::Unresolved => {
                    discovery.unresolved.push(contribution.trait_ref.clone());
                    continue;
                }
            };

            let mut referenced_parameters = HashSet::new();
            for &argument in contribution.trait_ref.arguments.iter() {
                collect_impl_params_in_type_controlled(store, argument, &contribution.impl_id, &mut referenced_parameters, control, depth, peak)?;
            }
            if referenced_parameters.iter().any(|parameter| !bindings.contains_key(parameter)) {
                discovery.unresolved.push(contribution.trait_ref.clone());
                continue;
            }

            let Some(arguments) = Self::instantiate_discovered_arguments(contribution, store, &bindings, false, control, depth, peak)? else {
                discovery.unresolved.push(contribution.trait_ref.clone());
                continue;
            };
            let exact_trait_ref = TraitRef::new(contribution.trait_ref.declaration.clone(), arguments.into_boxed_slice());
            let head_match = ConformanceHeadMatch {
                head_id: contribution.head_id.clone(),
                impl_id: contribution.impl_id.clone(),
                exact_target: target,
                exact_trait_ref,
                impl_bindings: bindings,
            };
            if Self::discovered_bindings_complete(contribution, &head_match.impl_bindings, control)? {
                discovery.matches.push(head_match);
            } else {
                discovery.unresolved.push(contribution.trait_ref.clone());
            }
        }
        control.poll()?;
        Ok(discovery)
    }

    /// Fingerprint the exact discovery slice, including ineligible heads so
    /// eligibility transitions are visible. Do not rerun matching or proofs.
    /// Native type identities are valid only within the same session lineage.
    /// Witness plans, trait contracts and lexical inputs are separate authority.
    pub(crate) fn discovery_fingerprint(&self, key: &ConformanceDiscoveryKey) -> ProductFingerprint {
        self.discovery_fingerprint_controlled(key, &mut DiscoveryControl::unbounded())
            .expect("unbounded discovery fingerprint cannot stop")
    }

    pub(crate) fn discovery_fingerprint_controlled(
        &self,
        key: &ConformanceDiscoveryKey,
        control: &mut DiscoveryControl<'_>,
    ) -> Result<ProductFingerprint, DiscoveryStop> {
        control.poll()?;
        let mut hasher = StableHasher::new();
        "conformance-discovery-v2".hash(&mut hasher);
        key.hash(&mut hasher);
        let candidates = match key {
            ConformanceDiscoveryKey::Exact { trait_key, targets } => self.collect_exact_candidates(trait_key, targets.as_deref()),
            ConformanceDiscoveryKey::Target { targets: Some(targets) } => self.collect_target_candidates(targets),
            ConformanceDiscoveryKey::Target { targets: None } => self.iter().map(|(_, contribution)| contribution).collect(),
        };
        candidates.len().hash(&mut hasher);
        for contribution in candidates {
            control.step()?;
            contribution.head_id.hash(&mut hasher);
            contribution.target.hash(&mut hasher);
            contribution.target_head.hash(&mut hasher);
            contribution.trait_ref.hash(&mut hasher);
            contribution.authorized.hash(&mut hasher);
            contribution.eligible.hash(&mut hasher);
            // Binding completeness depends on the declared impl parameter
            // inventory, including parameters absent from the head terms.
            contribution.generic_signature.as_ref().map(|signature| &signature.parameters).hash(&mut hasher);
        }
        control.poll()?;
        Ok(ProductFingerprint::from_fingerprint(crate::db::QueryFingerprint::new(hasher.finish128())))
    }

    /// Returns pairs of eligible source heads whose joint target and trait
    /// patterns overlap. No precedence or specialization rule is applied.
    pub fn overlap_conflicts(&self, store: &mut TypeStore) -> Vec<(ConformanceHeadId, ConformanceHeadId)> {
        let contributions = self
            .iter()
            .map(|(_, contribution)| contribution)
            .filter(|contribution| contribution.is_lookup_eligible())
            .collect::<Vec<_>>();
        let mut conflicts = Vec::new();
        for (index, first) in contributions.iter().enumerate() {
            for second in contributions.iter().skip(index + 1) {
                if first.trait_ref.declaration != second.trait_ref.declaration || first.trait_ref.arguments.len() != second.trait_ref.arguments.len() {
                    continue;
                }
                let mut bindings = HashMap::new();
                if !unify_conformance_head(store, first.target_head, second.target_head, &mut bindings) {
                    continue;
                }
                if first
                    .trait_ref
                    .arguments
                    .iter()
                    .zip(second.trait_ref.arguments.iter())
                    .all(|(&left, &right)| unify_conformance_head(store, left, right, &mut bindings))
                {
                    conflicts.push((first.head_id.clone(), second.head_id.clone()));
                }
            }
        }
        conflicts
    }
}

impl PartialEq for ConformanceIndex {
    fn eq(&self, other: &Self) -> bool {
        self.iter().count() == other.iter().count() && self.iter().all(|(id, contribution)| other.get(id) == Some(contribution))
    }
}

impl Eq for ConformanceIndex {}

fn impl_parameter(store: &TypeStore, ty: TypeId) -> Option<TypeParameterId> {
    let TypeData::Parameter(parameter) = store.get(ty) else { return None };
    matches!(store.type_parameter(*parameter).owner, TypeParameterOwner::Impl(_)).then_some(*parameter)
}

/// Short-circuit a structural conjunction/disjunction without collapsing a
/// stopped child comparison into an ordinary mismatch.
trait DiscoveryIteratorExt: Iterator + Sized {
    fn discovery_all(mut self, mut test: impl FnMut(Self::Item) -> Result<bool, DiscoveryStop>) -> Result<bool, DiscoveryStop> {
        for item in &mut self {
            if !test(item)? {
                return Ok(false);
            }
        }
        Ok(true)
    }

    fn discovery_any(mut self, mut test: impl FnMut(Self::Item) -> Result<bool, DiscoveryStop>) -> Result<bool, DiscoveryStop> {
        for item in &mut self {
            if test(item)? {
                return Ok(true);
            }
        }
        Ok(false)
    }
}
impl<I: Iterator> DiscoveryIteratorExt for I {}

fn occurs_in_conformance_binding(
    store: &TypeStore,
    parameter: TypeParameterId,
    ty: TypeId,
    bindings: &HashMap<TypeParameterId, TypeId>,
    control: &mut DiscoveryControl<'_>,
    depth: u64,
    peak: &mut u16,
) -> Result<bool, DiscoveryStop> {
    control.enter(depth, peak)?;
    let mut occurs = |ty| occurs_in_conformance_binding(store, parameter, ty, bindings, control, depth + 1, peak);
    Ok(match store.get(ty) {
        TypeData::Parameter(candidate) => {
            if *candidate == parameter {
                true
            } else if let Some(&replacement) = bindings.get(candidate) {
                replacement != ty && occurs(replacement)?
            } else {
                false
            }
        }
        TypeData::Applied { origin, arguments } => {
            occurs(*origin)? || arguments.iter().filter_map(|argument| argument.as_type_id()).discovery_any(&mut occurs)?
        }
        TypeData::ExactCase { enum_type, .. } => occurs(*enum_type)?,
        TypeData::Union(members) | TypeData::Intersection(members) => members.iter().copied().discovery_any(&mut occurs)?,
        TypeData::Tuple(elements) => elements.elements.iter().map(|element| element.ty).discovery_any(&mut occurs)?,
        TypeData::Record(row) => store.record_row(*row).fields.iter().map(|field| field.ty).discovery_any(&mut occurs)?,
        TypeData::TypePack(elements) => elements.iter().copied().discovery_any(&mut occurs)?,
        TypeData::LabeledTypePack(elements) => elements.iter().map(|element| element.element).discovery_any(&mut occurs)?,
        TypeData::TupleFromPacks { positionals, labeled }
        | TypeData::PackFromPacks { positionals, labeled }
        | TypeData::CompleteTypePack { positionals, labeled } => occurs(*positionals)? || occurs(*labeled)?,
        TypeData::Pack(pack) => pack.elements.iter().map(|element| element.ty).discovery_any(&mut occurs)?,
        TypeData::CallableFromPacks {
            positionals,
            labeled,
            return_type,
        } => occurs(*positionals)? || occurs(*labeled)? || occurs(*return_type)?,
        TypeData::TypePackConcat(segments) | TypeData::LabeledTypePackConcat(segments) => segments.iter().copied().discovery_any(&mut occurs)?,
        TypeData::Callable(callable) => callable.parameters.iter().map(|parameter| parameter.ty).discovery_any(&mut occurs)? || occurs(callable.return_type)?,
        _ => false,
    })
}

fn bind_conformance_parameter(
    store: &mut TypeStore,
    parameter: TypeParameterId,
    ty: TypeId,
    bindings: &mut HashMap<TypeParameterId, TypeId>,
    control: &mut DiscoveryControl<'_>,
    depth: u64,
    peak: &mut u16,
) -> Result<bool, DiscoveryStop> {
    // Value and type binders cannot unify merely because they share a TypeId
    // carrier. Two value classifiers may still overlap; defer that question
    // conservatively when the hierarchy is unavailable here.
    let value_classified = store.type_parameter(parameter).value_classifier.is_some();
    match store.get(ty) {
        TypeData::Parameter(other) if store.type_parameter(*other).value_classifier.is_some() != value_classified => return Ok(false),
        _ => {}
    }
    if occurs_in_conformance_binding(store, parameter, ty, bindings, control, depth, peak)? {
        return Ok(false);
    }
    bindings.insert(parameter, ty);
    Ok(true)
}

// Resolve both sides before comparing them or checking for a recursive binding.
// The occurs check keeps these chains acyclic, even across target and trait heads.
fn resolve_overlap_binding(
    store: &TypeStore,
    mut ty: TypeId,
    bindings: &HashMap<TypeParameterId, TypeId>,
    control: &mut DiscoveryControl<'_>,
) -> Result<TypeId, DiscoveryStop> {
    while let Some(replacement) = impl_parameter(store, ty).and_then(|parameter| bindings.get(&parameter)) {
        control.step()?;
        ty = *replacement;
    }
    Ok(ty)
}

#[derive(Clone, Copy, Debug)]
enum ConformanceMatchMode<'a> {
    Directional {
        impl_id: &'a ImplId,
        rigid_captures: bool,
    },
    /// Both operands belong to the request after a directional capture.
    Rigid,
    Overlap,
}

/// Compatibility matcher for coherence and inherent-domain callers.
fn match_conformance_head_with_mode(
    store: &mut TypeStore,
    left: TypeId,
    right: TypeId,
    mode: ConformanceMatchMode<'_>,
    bindings: &mut HashMap<TypeParameterId, TypeId>,
) -> bool {
    match_conformance_head_controlled(store, left, right, mode, bindings, &mut DiscoveryControl::unbounded(), 0, &mut 0)
        .expect("unbounded conformance matching cannot stop")
}

/// Bridge heterogeneous application arguments at the existing identity boundary.
/// Only value-classified binders may capture a concrete non-type value.
fn match_conformance_argument(
    store: &mut TypeStore,
    left: StaticArgument,
    right: StaticArgument,
    mode: ConformanceMatchMode<'_>,
    bindings: &mut HashMap<TypeParameterId, TypeId>,
    control: &mut DiscoveryControl<'_>,
    depth: u64,
    peak: &mut u16,
) -> Result<bool, DiscoveryStop> {
    control.enter(depth, peak)?;
    Ok(match (left, right) {
        (StaticArgument::Term(left), StaticArgument::Term(right)) => {
            match_conformance_head_controlled(store, left, right, mode, bindings, control, depth, peak)?
        }
        (StaticArgument::Term(term), StaticArgument::Value(value)) => {
            let TypeData::Parameter(parameter) = *store.get(term) else {
                return Ok(matches!(store.get(term), TypeData::Exact(actual) if *actual == value));
            };
            if store.type_parameter(parameter).value_classifier.is_none() {
                return Ok(false);
            }
            // Directional matching validates membership at the binder boundary;
            // overlap must not use an incomplete hierarchy to prove disjointness.
            let exact = store.intern_with_kind(TypeData::Exact(value), KindId::TYPE);
            match_conformance_head_controlled(store, term, exact, mode, bindings, control, depth, peak)?
        }
        (StaticArgument::Value(value), StaticArgument::Term(term)) => {
            if matches!(mode, ConformanceMatchMode::Overlap) {
                match_conformance_argument(
                    store,
                    StaticArgument::Term(term),
                    StaticArgument::Value(value),
                    mode,
                    bindings,
                    control,
                    depth,
                    peak,
                )?
            } else {
                matches!(store.get(term), TypeData::Exact(actual) if *actual == value)
            }
        }
        _ => left == right,
    })
}

fn match_conformance_head_controlled(
    store: &mut TypeStore,
    left: TypeId,
    right: TypeId,
    mode: ConformanceMatchMode<'_>,
    bindings: &mut HashMap<TypeParameterId, TypeId>,
    control: &mut DiscoveryControl<'_>,
    depth: u64,
    peak: &mut u16,
) -> Result<bool, DiscoveryStop> {
    control.enter(depth, peak)?;
    let (left, right) = match mode {
        ConformanceMatchMode::Overlap => (
            resolve_overlap_binding(store, left, bindings, control)?,
            resolve_overlap_binding(store, right, bindings, control)?,
        ),
        ConformanceMatchMode::Directional { .. } | ConformanceMatchMode::Rigid => (left, right),
    };
    if left == right {
        if let ConformanceMatchMode::Directional { impl_id, .. } = mode {
            if let TypeData::Parameter(p) = store.get(left) {
                if store.type_parameter(*p).owner == TypeParameterOwner::Impl((*impl_id).clone()) {
                    if let Some(&existing) = bindings.get(p) {
                        return Ok(existing == right);
                    } else {
                        bindings.insert(*p, right);
                    }
                }
                return Ok(true);
            }
            // Identical composite: every impl-owned parameter inside it matches
            // itself, so it must be bound to itself. Skipping this leaves the
            // parameter free in published evidence.
            let mut owned = HashSet::new();
            collect_impl_params_in_type_controlled(store, left, impl_id, &mut owned, control, depth, peak)?;
            for parameter in owned {
                let form = store.parameter_form(parameter);
                match bindings.get(&parameter) {
                    Some(&existing) if existing != form => return Ok(false),
                    Some(_) => {}
                    None => {
                        bindings.insert(parameter, form);
                    }
                }
            }
        }
        return Ok(true);
    }

    match mode {
        ConformanceMatchMode::Directional { impl_id, rigid_captures } => {
            if let TypeData::Parameter(p) = store.get(left) {
                if store.type_parameter(*p).owner == TypeParameterOwner::Impl((*impl_id).clone()) {
                    let parameter = *p;
                    let classifier = store.type_parameter(parameter).value_classifier;
                    if let Some(classifier) = classifier {
                        let argument = match store.get(right) {
                            TypeData::Exact(value) => StaticArgument::Value(*value),
                            _ => StaticArgument::Term(right),
                        };
                        if matches!(
                            crate::types::fits::argument_fits_for_discovery(
                                store,
                                &crate::types::fits::NoHierarchy,
                                argument,
                                classifier,
                                control,
                                depth + 1,
                                peak,
                            )?,
                            crate::types::fits::Fit::No(_)
                        ) {
                            return Ok(false);
                        }
                        // Previously captured request-side value terms are rigid, even
                        // when they refer to another parameter owned by this impl.
                        if let Some(&existing) = bindings.get(&parameter) {
                            return Ok(existing == right);
                        }
                    }
                    if let Some(&existing) = bindings.get(&parameter) {
                        if existing == left {
                            return Ok(false);
                        }
                        let capture_mode = if rigid_captures { ConformanceMatchMode::Rigid } else { mode };
                        return match_conformance_head_controlled(store, existing, right, capture_mode, bindings, control, depth + 1, peak);
                    }
                    if occurs_in_conformance_binding(store, parameter, right, bindings, control, depth, peak)? {
                        return Ok(false);
                    }
                    bindings.insert(parameter, right);
                    return Ok(true);
                } else {
                    return Ok(left == right);
                }
            }
        }
        ConformanceMatchMode::Rigid => {}
        ConformanceMatchMode::Overlap => {
            if let Some(parameter) = impl_parameter(store, left) {
                return bind_conformance_parameter(store, parameter, right, bindings, control, depth, peak);
            }
            if let Some(parameter) = impl_parameter(store, right) {
                return bind_conformance_parameter(store, parameter, left, bindings, control, depth, peak);
            }
        }
    }

    Ok(match (store.get(left).clone(), store.get(right).clone()) {
        (TypeData::Nominal { declaration: left }, TypeData::Nominal { declaration: right }) => left == right,
        (
            TypeData::Applied {
                origin: left_origin,
                arguments: left_args,
            },
            TypeData::Applied {
                origin: right_origin,
                arguments: right_args,
            },
        ) => {
            left_args.len() == right_args.len()
                && match_conformance_head_controlled(store, left_origin, right_origin, mode, bindings, control, depth + 1, peak)?
                && left_args
                    .iter()
                    .zip(right_args.iter())
                    .discovery_all(|(&left, &right)| match_conformance_argument(store, left, right, mode, bindings, control, depth + 1, peak))?
        }
        (
            TypeData::ExactCase {
                variant: left_variant,
                enum_type: left_enum,
            },
            TypeData::ExactCase {
                variant: right_variant,
                enum_type: right_enum,
            },
        ) => left_variant == right_variant && match_conformance_head_controlled(store, left_enum, right_enum, mode, bindings, control, depth + 1, peak)?,
        (TypeData::Tuple(left), TypeData::Tuple(right)) => {
            left.elements.len() == right.elements.len()
                && left.elements.iter().zip(right.elements.iter()).discovery_all(|(left, right)| {
                    Ok(left.label == right.label && match_conformance_head_controlled(store, left.ty, right.ty, mode, bindings, control, depth + 1, peak)?)
                })?
        }
        (TypeData::TypePack(left), TypeData::TypePack(right)) => {
            left.len() == right.len()
                && left
                    .iter()
                    .zip(right.iter())
                    .discovery_all(|(&left, &right)| match_conformance_head_controlled(store, left, right, mode, bindings, control, depth + 1, peak))?
        }
        (TypeData::LabeledTypePack(left), TypeData::LabeledTypePack(right)) => {
            left.len() == right.len()
                && left.iter().zip(right.iter()).discovery_all(|(left, right)| {
                    Ok(left.label == right.label
                        && match_conformance_head_controlled(store, left.element, right.element, mode, bindings, control, depth + 1, peak)?)
                })?
        }
        (
            TypeData::TupleFromPacks {
                positionals: left_pos,
                labeled: left_lab,
            },
            TypeData::TupleFromPacks {
                positionals: right_pos,
                labeled: right_lab,
            },
        ) => {
            if let (Some(s1), Some(s2)) = (
                store.canonical_complete_pack_subject(left_pos, left_lab),
                store.canonical_complete_pack_subject(right_pos, right_lab),
            ) {
                return match_conformance_head_controlled(store, s1, s2, mode, bindings, control, depth + 1, peak);
            }
            match_conformance_head_controlled(store, left_pos, right_pos, mode, bindings, control, depth + 1, peak)?
                && match_conformance_head_controlled(store, left_lab, right_lab, mode, bindings, control, depth + 1, peak)?
        }
        (
            TypeData::TupleFromPacks {
                positionals: left_pos,
                labeled: left_lab,
            },
            TypeData::Tuple(_) | TypeData::Unit,
        ) => {
            if let Some(subject) = store.canonical_complete_pack_subject(left_pos, left_lab) {
                if let Ok(right_complete) = crate::types::store::ControlledPackError::separate(store.project_complete_controlled(right, control, depth, peak))?
                {
                    return match_conformance_head_controlled(store, subject, right_complete, mode, bindings, control, depth + 1, peak);
                }
            }
            if let (Ok(right_pos), Ok(right_lab)) = (
                crate::types::store::ControlledPackError::separate(store.project_positionals_controlled(right, control, depth, peak))?,
                crate::types::store::ControlledPackError::separate(store.project_labeled_controlled(right, control, depth, peak))?,
            ) {
                return Ok(
                    match_conformance_head_controlled(store, left_pos, right_pos, mode, bindings, control, depth + 1, peak)?
                        && match_conformance_head_controlled(store, left_lab, right_lab, mode, bindings, control, depth + 1, peak)?,
                );
            }
            false
        }
        (
            TypeData::Tuple(_) | TypeData::Unit,
            TypeData::TupleFromPacks {
                positionals: right_pos,
                labeled: right_lab,
            },
        ) => {
            if let Some(subject) = store.canonical_complete_pack_subject(right_pos, right_lab) {
                if let Ok(left_complete) = crate::types::store::ControlledPackError::separate(store.project_complete_controlled(left, control, depth, peak))? {
                    return match_conformance_head_controlled(store, left_complete, subject, mode, bindings, control, depth + 1, peak);
                }
            }
            if let (Ok(left_pos), Ok(left_lab)) = (
                crate::types::store::ControlledPackError::separate(store.project_positionals_controlled(left, control, depth, peak))?,
                crate::types::store::ControlledPackError::separate(store.project_labeled_controlled(left, control, depth, peak))?,
            ) {
                return Ok(
                    match_conformance_head_controlled(store, left_pos, right_pos, mode, bindings, control, depth + 1, peak)?
                        && match_conformance_head_controlled(store, left_lab, right_lab, mode, bindings, control, depth + 1, peak)?,
                );
            }
            false
        }
        (
            TypeData::CallableFromPacks {
                positionals: left_pos,
                labeled: left_lab,
                return_type: left_ret,
            },
            TypeData::CallableFromPacks {
                positionals: right_pos,
                labeled: right_lab,
                return_type: right_ret,
            },
        ) => {
            match_conformance_head_controlled(store, left_pos, right_pos, mode, bindings, control, depth + 1, peak)?
                && match_conformance_head_controlled(store, left_lab, right_lab, mode, bindings, control, depth + 1, peak)?
                && match_conformance_head_controlled(store, left_ret, right_ret, mode, bindings, control, depth + 1, peak)?
        }
        (
            TypeData::CompleteTypePack {
                positionals: left_pos,
                labeled: left_lab,
            },
            TypeData::CompleteTypePack {
                positionals: right_pos,
                labeled: right_lab,
            },
        ) => {
            if let (Some(s1), Some(s2)) = (
                store.canonical_complete_pack_subject(left_pos, left_lab),
                store.canonical_complete_pack_subject(right_pos, right_lab),
            ) {
                return match_conformance_head_controlled(store, s1, s2, mode, bindings, control, depth + 1, peak);
            }
            if let Some(subject) = store.canonical_complete_pack_subject(left_pos, left_lab) {
                return match_conformance_head_controlled(store, subject, right, mode, bindings, control, depth + 1, peak);
            }
            if let Some(subject) = store.canonical_complete_pack_subject(right_pos, right_lab) {
                return match_conformance_head_controlled(store, left, subject, mode, bindings, control, depth + 1, peak);
            }
            match_conformance_head_controlled(store, left_pos, right_pos, mode, bindings, control, depth + 1, peak)?
                && match_conformance_head_controlled(store, left_lab, right_lab, mode, bindings, control, depth + 1, peak)?
        }
        (
            TypeData::CompleteTypePack {
                positionals: left_pos,
                labeled: left_lab,
            },
            _,
        ) => {
            if let Some(subject) = store.canonical_complete_pack_subject(left_pos, left_lab) {
                return match_conformance_head_controlled(store, subject, right, mode, bindings, control, depth + 1, peak);
            }
            if let (Ok(right_pos), Ok(right_lab)) = (
                crate::types::store::ControlledPackError::separate(store.project_positionals_controlled(right, control, depth, peak))?,
                crate::types::store::ControlledPackError::separate(store.project_labeled_controlled(right, control, depth, peak))?,
            ) {
                return Ok(
                    match_conformance_head_controlled(store, left_pos, right_pos, mode, bindings, control, depth + 1, peak)?
                        && match_conformance_head_controlled(store, left_lab, right_lab, mode, bindings, control, depth + 1, peak)?,
                );
            }
            false
        }
        (
            _,
            TypeData::CompleteTypePack {
                positionals: right_pos,
                labeled: right_lab,
            },
        ) => {
            if let Some(subject) = store.canonical_complete_pack_subject(right_pos, right_lab) {
                return match_conformance_head_controlled(store, left, subject, mode, bindings, control, depth + 1, peak);
            }
            if let (Ok(left_pos), Ok(left_lab)) = (
                crate::types::store::ControlledPackError::separate(store.project_positionals_controlled(left, control, depth, peak))?,
                crate::types::store::ControlledPackError::separate(store.project_labeled_controlled(left, control, depth, peak))?,
            ) {
                return Ok(
                    match_conformance_head_controlled(store, left_pos, right_pos, mode, bindings, control, depth + 1, peak)?
                        && match_conformance_head_controlled(store, left_lab, right_lab, mode, bindings, control, depth + 1, peak)?,
                );
            }
            false
        }
        (TypeData::TypePackConcat(left), TypeData::TypePackConcat(right)) | (TypeData::LabeledTypePackConcat(left), TypeData::LabeledTypePackConcat(right)) => {
            left.len() == right.len()
                && left
                    .iter()
                    .zip(right.iter())
                    .discovery_all(|(&left, &right)| match_conformance_head_controlled(store, left, right, mode, bindings, control, depth + 1, peak))?
        }
        (TypeData::Record(left), TypeData::Record(right)) => {
            let left = store.record_row(left).clone();
            let right = store.record_row(right).clone();
            left.fields.len() == right.fields.len()
                && left.fields.iter().zip(right.fields.iter()).discovery_all(|(left, right)| {
                    Ok(left.key == right.key && match_conformance_head_controlled(store, left.ty, right.ty, mode, bindings, control, depth + 1, peak)?)
                })?
                && match (left.tail, right.tail) {
                    (RecordRowTail::Closed, RecordRowTail::Closed) => true,
                    (RecordRowTail::Parameter(p1), RecordRowTail::Parameter(p2)) => p1 == p2,
                    (RecordRowTail::Projection(t1), RecordRowTail::Projection(t2)) => {
                        match_conformance_head_controlled(store, t1, t2, mode, bindings, control, depth + 1, peak)?
                    }
                    _ => false,
                }
        }
        (TypeData::TypeMemberProjection(left_proj), TypeData::TypeMemberProjection(right_proj)) => {
            if left_proj.selector == right_proj.selector && left_proj.arguments.len() == right_proj.arguments.len() {
                let mut saved = bindings.clone();
                let subject_ok = match (&left_proj.subject, &right_proj.subject) {
                    (crate::types::type_member::ProjectionSubject::Type(ls), crate::types::type_member::ProjectionSubject::Type(rs)) => {
                        match_conformance_head_controlled(store, *ls, *rs, mode, &mut saved, control, depth + 1, peak)?
                    }
                    (ls, rs) => ls == rs,
                };
                if subject_ok
                    && left_proj.arguments.iter().zip(right_proj.arguments.iter()).discovery_all(|(la, ra)| {
                        Ok(match (la, ra) {
                            (crate::types::type_member::TypeMemberArgument::Type(lt), crate::types::type_member::TypeMemberArgument::Type(rt)) => {
                                match_conformance_head_controlled(store, *lt, *rt, mode, &mut saved, control, depth + 1, peak)?
                            }
                            (la, ra) => la == ra,
                        })
                    })?
                {
                    *bindings = saved;
                    return Ok(true);
                }
            }
            if let Some(left_sub) = behavioral_surface_subject(&left_proj)
                && crate::types::projection::is_protocol_form(store, right)
            {
                return match_conformance_head_controlled(store, left_sub, right, mode, bindings, control, depth + 1, peak);
            }
            if let Some(right_sub) = behavioral_surface_subject(&right_proj)
                && crate::types::projection::is_protocol_form(store, left)
            {
                return match_conformance_head_controlled(store, left, right_sub, mode, bindings, control, depth + 1, peak);
            }
            false
        }
        (TypeData::TypeMemberProjection(left_proj), _)
            if behavioral_surface_subject(&left_proj).is_some() && crate::types::projection::is_protocol_form(store, right) =>
        {
            let left_sub = behavioral_surface_subject(&left_proj).unwrap();
            match_conformance_head_controlled(store, left_sub, right, mode, bindings, control, depth + 1, peak)?
        }
        (_, TypeData::TypeMemberProjection(right_proj))
            if behavioral_surface_subject(&right_proj).is_some() && crate::types::projection::is_protocol_form(store, left) =>
        {
            let right_sub = behavioral_surface_subject(&right_proj).unwrap();
            match_conformance_head_controlled(store, left, right_sub, mode, bindings, control, depth + 1, peak)?
        }
        (TypeData::AssociatedProjection(left), TypeData::AssociatedProjection(right)) => left == right,
        _ => false,
    })
}

pub(crate) fn behavioral_surface_subject(proj: &crate::types::type_member::TypeLevelProjection) -> Option<TypeId> {
    if !proj.arguments.is_empty() {
        return None;
    }
    if !matches!(proj.selector, crate::types::type_member::TypeMemberSelector::Named(ref name) if &**name == "Surface") {
        return None;
    }
    match proj.subject {
        crate::types::type_member::ProjectionSubject::Type(subject) => Some(subject),
        crate::types::type_member::ProjectionSubject::RecordRow(_) => None,
    }
}

pub(crate) fn collapse_idempotent_behavioral_surface(store: &mut TypeStore, ty: TypeId) -> TypeId {
    collapse_idempotent_behavioral_surface_controlled(store, ty, &mut DiscoveryControl::unbounded(), 0, &mut 0)
        .expect("unbounded behavioral surface collapse cannot stop")
}

fn collapse_idempotent_behavioral_surface_controlled(
    store: &mut TypeStore,
    ty: TypeId,
    control: &mut DiscoveryControl<'_>,
    depth: u64,
    peak: &mut u16,
) -> Result<TypeId, DiscoveryStop> {
    control.enter(depth, peak)?;
    let kind = store.kind_of(ty);
    Ok(match store.get(ty).clone() {
        TypeData::TypeMemberProjection(proj) => {
            let subject = match proj.subject {
                crate::types::type_member::ProjectionSubject::Type(sub) => {
                    crate::types::type_member::ProjectionSubject::Type(collapse_idempotent_behavioral_surface_controlled(store, sub, control, depth + 1, peak)?)
                }
                crate::types::type_member::ProjectionSubject::RecordRow(r) => crate::types::type_member::ProjectionSubject::RecordRow(r),
            };
            let arguments = proj
                .arguments
                .iter()
                .map(|arg| {
                    control.step()?;
                    Ok(match arg {
                        crate::types::type_member::TypeMemberArgument::Type(arg_ty) => crate::types::type_member::TypeMemberArgument::Type(
                            collapse_idempotent_behavioral_surface_controlled(store, *arg_ty, control, depth + 1, peak)?,
                        ),
                        other => other.clone(),
                    })
                })
                .collect::<Result<Vec<_>, DiscoveryStop>>()?
                .into_boxed_slice();
            let rewritten_proj = crate::types::type_member::TypeLevelProjection {
                subject,
                selector: proj.selector,
                arguments,
                source_declaration: proj.source_declaration,
                viewer: proj.viewer,
            };
            if let Some(sub) = behavioral_surface_subject(&rewritten_proj)
                && crate::types::projection::is_protocol_form(store, sub)
            {
                return Ok(sub);
            }
            store.type_member_projection(rewritten_proj, kind)
        }
        _ => ty,
    })
}

fn unify_conformance_head(store: &mut TypeStore, left: TypeId, right: TypeId, bindings: &mut HashMap<TypeParameterId, TypeId>) -> bool {
    match_conformance_head_with_mode(store, left, right, ConformanceMatchMode::Overlap, bindings)
}

impl ResolvedInherentImplTarget {
    pub fn declaration(&self) -> &DeclarationId {
        self.target.declaration()
    }
}

/// Typed outcome of resolving a conformance implementation head.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum ResolvedConformanceDeclaration {
    Nominal(ResolvedConformanceHead),
    GuardedRule(crate::derived_conformance::ResolvedDerivedConformanceRuleHead),
}

impl ResolvedConformanceDeclaration {
    pub fn as_nominal(&self) -> Option<&ResolvedConformanceHead> {
        match self {
            Self::Nominal(h) => Some(h),
            Self::GuardedRule(_) => None,
        }
    }

    pub fn expect_nominal(self) -> ResolvedConformanceHead {
        match self {
            Self::Nominal(h) => h,
            Self::GuardedRule(r) => panic!("expected nominal conformance head, found guarded derived rule {r:?}"),
        }
    }
}

/// Resolves an explicit `impl TraitRef for Target` header under one
/// impl-owned generic environment.
pub fn resolve_conformance_head(
    ctx: &mut CheckingContext<'_>,
    trait_headers: &TraitHeaderTable,
    impl_id: &ImplId,
    head_index: u32,
    impl_def: &ImplDef,
) -> Result<ResolvedConformanceDeclaration, Vec<SemanticDiagnostic>> {
    let telos_ast::ast::ImplKind::Conformance { trait_refs, .. } = &impl_def.kind else {
        return Err(vec![SemanticDiagnostic::error_in(
            ctx.current_module.clone(),
            DiagnosticCode::AnnotationUnresolved,
            "expected an explicit conformance implementation",
            impl_def.range,
        )]);
    };
    let Some(trait_syntax) = trait_refs.get(head_index as usize) else {
        return Err(vec![SemanticDiagnostic::error_in(
            ctx.current_module.clone(),
            DiagnosticCode::AnnotationUnresolved,
            "conformance head index is outside the source declaration",
            impl_def.range,
        )]);
    };

    let formation_site = TypeFormationSite::module(ctx.current_module.clone());
    let mut diagnostics = Vec::new();

    let generic_signature = if impl_def.generic_parameters.is_empty() && impl_def.where_clause.is_none() {
        None
    } else if let TypeFormationOutcome::Ready(sig) = resolve_generic_signature(
        ctx.store,
        ctx.declarations,
        &ctx.resolver,
        &formation_site,
        TypeParameterOwner::Impl(impl_id.clone()),
        GenericBinderSite::Impl,
        &impl_def.generic_parameters,
        impl_def.where_clause.as_ref(),
        &mut diagnostics,
    ) {
        Some(sig)
    } else {
        None
    };

    let mut impl_type_parameter_ids = Vec::new();
    let mut impl_type_parameter_map = HashMap::new();
    if let Some(signature) = &generic_signature {
        impl_type_parameter_ids.extend(signature.parameters.iter().copied());
        for (parameter, &id) in impl_def.generic_parameters.iter().zip(signature.parameters.iter()) {
            impl_type_parameter_map.insert(parameter.name.clone(), type_level_binding_for_parameter(ctx.store, id));
        }
    }

    let parent_resolver = ctx.resolver.clone();
    let impl_resolver = ScopedTypeResolver {
        parent: &parent_resolver,
        type_parameters: impl_type_parameter_map,
    };

    let trait_declaration = trait_syntax.origin_symbol_ref().and_then(|reference| {
        let members = reference.members.iter().map(|member| member.name.clone()).collect::<Vec<_>>();
        ctx.resolver.resolve_trait_name(&ctx.current_module, &reference.root, &members).or_else(|| {
            ctx.resolver.resolve_type_name(&ctx.current_module, &reference.root, &members).or_else(|| {
                // Trait declarations intentionally do not enter the nominal
                // declaration type table. Preserve canonical local trait
                // identity through the C3 header table when the ordinary
                // value-type resolver therefore has no result.
                if members.is_empty() {
                    let local = DeclarationId::new(ctx.current_module.clone(), reference.root.clone().into());
                    trait_headers.contains(&local).then_some(local)
                } else {
                    None
                }
            })
        })
    });
    let Some(trait_declaration) = trait_declaration else {
        diagnostics.push(SemanticDiagnostic::error_in(
            ctx.current_module.clone(),
            DiagnosticCode::AnnotationUnresolved,
            "conformance trait reference could not be resolved",
            trait_syntax.range,
        ));
        return Err(diagnostics);
    };
    if crate::core_surface::identity::StructuralUniverseIds::is_canonical_structural_capability(&trait_declaration)
        || crate::core_surface::identity::DispatchUniverseIds::is_canonical_dispatch_capability(&trait_declaration)
    {
        diagnostics.push(SemanticDiagnostic::error_in(
            ctx.current_module.clone(),
            DiagnosticCode::ConformanceCompilerDerivedTrait,
            format!(
                "`{}` is a compiler-derived capability and cannot be implemented explicitly",
                trait_declaration.name
            ),
            trait_syntax.range,
        ));
        return Err(diagnostics);
    }
    let Some(trait_header) = trait_headers.get(&trait_declaration) else {
        diagnostics.push(SemanticDiagnostic::error_in(
            ctx.current_module.clone(),
            DiagnosticCode::AnnotationUnresolved,
            format!("declaration `{}` is not a trait", trait_declaration.name),
            trait_syntax.range,
        ));
        return Err(diagnostics);
    };

    let arguments = match &trait_syntax.expr {
        TypeAnnotationExpr::Reference(_) => &[][..],
        TypeAnnotationExpr::Application { arguments, .. } => arguments.as_slice(),
        _ => {
            diagnostics.push(SemanticDiagnostic::error_in(
                ctx.current_module.clone(),
                DiagnosticCode::AnnotationUnresolved,
                "conformance trait reference must be a trait name or application",
                trait_syntax.range,
            ));
            return Err(diagnostics);
        }
    };
    let parameters = trait_header
        .generic_signature
        .as_ref()
        .map_or(&[][..], |signature| signature.parameters.as_ref());
    if arguments.len() != parameters.len() {
        diagnostics.push(SemanticDiagnostic::error_in(
            ctx.current_module.clone(),
            DiagnosticCode::AnnotationUnresolved,
            format!(
                "trait `{}` expects {} type arguments, got {}",
                trait_declaration.name,
                parameters.len(),
                arguments.len()
            ),
            trait_syntax.range,
        ));
        return Err(diagnostics);
    }
    use telos_ast::ast::GenericArgumentSyntax;
    let mut trait_arguments = Vec::with_capacity(arguments.len());
    for (&parameter, argument) in parameters.iter().zip(arguments) {
        let argument_type = match argument {
            GenericArgumentSyntax::Single(argument) => {
                let outcome = if ctx.store.type_parameter(parameter).value_classifier.is_some() {
                    crate::types::annotation::resolve_value_classified_term_argument(
                        ctx.store,
                        ctx.declarations,
                        &impl_resolver,
                        &formation_site,
                        argument,
                        &mut diagnostics,
                    )
                } else {
                    resolve_type_form(ctx.store, ctx.declarations, &impl_resolver, &formation_site, argument, &mut diagnostics)
                };
                let TypeFormationOutcome::Ready(ty) = outcome else {
                    if diagnostics.is_empty() {
                        diagnostics.push(SemanticDiagnostic::error_in(
                            ctx.current_module.clone(),
                            DiagnosticCode::AnnotationUnresolved,
                            "conformance trait argument could not be resolved",
                            argument.range,
                        ));
                    }
                    return Err(diagnostics);
                };
                ty
            }
            GenericArgumentSyntax::Value(expression) => {
                let TypeFormationOutcome::Ready(ty) =
                    crate::types::annotation::resolve_trait_literal_argument(ctx.store, parameter, expression, &mut diagnostics, &ctx.current_module)
                else {
                    return Err(diagnostics);
                };
                ty
            }
            other => {
                let message = match other {
                    GenericArgumentSyntax::InferenceHole { .. } => {
                        "`_` is not valid in conformance trait arguments; trait conformance requires a complete generic argument"
                    }
                    _ => "type-pack expansion is not available in conformance trait arguments",
                };
                diagnostics.push(SemanticDiagnostic::error_in(
                    ctx.current_module.clone(),
                    DiagnosticCode::AnnotationUnsupported,
                    message,
                    argument.range(),
                ));
                return Err(diagnostics);
            }
        };
        trait_arguments.push(argument_type);
    }
    let trait_ref = match TraitRef::form(ctx.store, trait_headers, &ctx.hierarchy, trait_declaration.clone(), &trait_arguments) {
        Ok(trait_ref) => trait_ref,
        Err(error) => {
            let message = format!("invalid conformance trait reference: {error}");
            let range = trait_syntax.range;
            let code = match error {
                TraitRefFormationError::Kind { .. } => DiagnosticCode::KindExpectedType,
                TraitRefFormationError::Classifier { .. } => DiagnosticCode::TypeMismatch,
                TraitRefFormationError::ConstraintEvaluationBlocked { .. } => return Err(diagnostics),
                TraitRefFormationError::NotTrait(_)
                | TraitRefFormationError::Arity { .. }
                | TraitRefFormationError::InvalidArgument { .. }
                | TraitRefFormationError::ConstraintUnsatisfied { .. }
                | TraitRefFormationError::ConstraintNotCanonical { .. } => DiagnosticCode::AnnotationUnresolved,
            };
            diagnostics.push(SemanticDiagnostic::error_in(ctx.current_module.clone(), code, message, range));
            return Err(diagnostics);
        }
    };

    let (target_head, target) = if let TypeAnnotationExpr::ExactEnumCase {
        enum_target,
        variant_name,
        payload_shape,
        ..
    } = &impl_def.target.expr
    {
        let TypeKnowledge::Known(enum_evidence) =
            resolve_type_annotation(ctx.store, ctx.declarations, &impl_resolver, &formation_site, enum_target, &mut diagnostics)
        else {
            diagnostics.push(SemanticDiagnostic::error_in(
                ctx.current_module.clone(),
                DiagnosticCode::ImplTargetNotNominal,
                "conformance exact-case enum target could not be resolved",
                enum_target.range,
            ));
            return Err(diagnostics);
        };
        let enum_declaration = match ctx.store.get(enum_evidence.ty()).clone() {
            TypeData::Nominal { declaration } => declaration,
            TypeData::Applied { origin, .. } => match ctx.store.get(origin).clone() {
                TypeData::Nominal { declaration } => declaration,
                _ => {
                    diagnostics.push(SemanticDiagnostic::error_in(
                        ctx.current_module.clone(),
                        DiagnosticCode::ImplTargetNotNominal,
                        "conformance exact-case enum target must be nominal",
                        enum_target.range,
                    ));
                    return Err(diagnostics);
                }
            },
            _ => {
                diagnostics.push(SemanticDiagnostic::error_in(
                    ctx.current_module.clone(),
                    DiagnosticCode::ImplTargetNotNominal,
                    "conformance exact-case enum target must be nominal",
                    enum_target.range,
                ));
                return Err(diagnostics);
            }
        };
        let variant = crate::identity::VariantId::new(
            enum_declaration,
            telos_ast::selector::selector_from_exact_case_target(variant_name, payload_shape.as_ref()),
        );
        if ctx.variant_info(&variant).is_none() {
            diagnostics.push(SemanticDiagnostic::error_in(
                ctx.current_module.clone(),
                DiagnosticCode::ImplTargetNotNominal,
                "conformance exact enum case is not a declared variant",
                impl_def.target.range,
            ));
            return Err(diagnostics);
        }
        let target_head = match ctx.store.exact_case_type(&variant, enum_evidence.ty()) {
            Ok(target_head) => target_head,
            Err(error) => {
                diagnostics.push(SemanticDiagnostic::error_in(
                    ctx.current_module.clone(),
                    DiagnosticCode::ImplTargetNotNominal,
                    format!("conformance exact enum case could not be specialized: {error:?}"),
                    impl_def.target.range,
                ));
                return Err(diagnostics);
            }
        };
        (target_head, ConformanceTarget::ExactEnumCase(variant))
    } else {
        let TypeKnowledge::Known(target_evidence) =
            resolve_type_annotation(ctx.store, ctx.declarations, &impl_resolver, &formation_site, &impl_def.target, &mut diagnostics)
        else {
            diagnostics.push(SemanticDiagnostic::error_in(
                ctx.current_module.clone(),
                DiagnosticCode::ImplTargetNotNominal,
                "conformance target must be a nominal declaration or exact enum case",
                impl_def.target.range,
            ));
            return Err(diagnostics);
        };
        let target_head = target_evidence.ty();
        if let TypeData::Parameter(target_param) = ctx.store.get(target_head).clone() {
            let param_data = ctx.store.type_parameter(target_param);
            if param_data.owner != TypeParameterOwner::Impl(impl_id.clone()) {
                diagnostics.push(SemanticDiagnostic::error_in(
                    ctx.current_module.clone(),
                    DiagnosticCode::ImplTargetNotNominal,
                    "conformance target parameter must belong to the impl declaration",
                    impl_def.target.range,
                ));
                return Err(diagnostics);
            }
            let Some(sig) = &generic_signature else {
                diagnostics.push(SemanticDiagnostic::error_in(
                    ctx.current_module.clone(),
                    DiagnosticCode::DerivedConformanceUnguarded,
                    "unguarded generic-target conformance is not permitted: derived conformance rule requires at least one constraint on the target parameter",
                    impl_def.range,
                ));
                return Err(diagnostics);
            };
            let is_guarded = sig.constraints.iter().any(|c| constraint_mentions_param(ctx.store, c, target_param));
            if !is_guarded {
                diagnostics.push(SemanticDiagnostic::error_in(
                    ctx.current_module.clone(),
                    DiagnosticCode::DerivedConformanceUnguarded,
                    "unguarded generic-target conformance is not permitted: derived conformance rule requires at least one constraint on the target parameter",
                    impl_def.range,
                ));
                return Err(diagnostics);
            }
            if ctx.current_module != trait_declaration.module {
                diagnostics.push(SemanticDiagnostic::error_in(
                    ctx.current_module.clone(),
                    DiagnosticCode::DerivedConformanceUnauthorized,
                    "derived conformance rule must be declared in the trait's owning module",
                    impl_def.range,
                ));
                return Err(diagnostics);
            }
            for parameter in &impl_type_parameter_ids {
                if *parameter != target_param && !trait_ref.arguments.iter().any(|&arg| ctx.store.contains_type_parameter(arg, *parameter)) {
                    let name = ctx.store.type_parameter(*parameter).name.clone();
                    diagnostics.push(SemanticDiagnostic::error_in(
                        ctx.current_module.clone(),
                        DiagnosticCode::ImplUnusedTypeParameter,
                        format!("type parameter `{name}` is unused in conformance head"),
                        impl_def.range,
                    ));
                }
            }
            if !diagnostics.is_empty() {
                return Err(diagnostics);
            }
            return Ok(ResolvedConformanceDeclaration::GuardedRule(
                crate::derived_conformance::ResolvedDerivedConformanceRuleHead {
                    head_id: ConformanceHeadId::new(impl_id.clone(), head_index),
                    impl_id: impl_id.clone(),
                    source_module: ctx.current_module.clone(),
                    target_parameter: target_param,
                    target_template: target_head,
                    trait_ref,
                    generic_signature: sig.clone(),
                    source: SemanticSourceSpan::new(ctx.current_module.clone(), impl_def.range),
                },
            ));
        }
        let target = match ctx.store.get(target_head).clone() {
            TypeData::Nominal { declaration } => {
                if trait_headers.contains(&declaration) || ctx.resolver.resolve_alias_form(&declaration).is_some() {
                    diagnostics.push(SemanticDiagnostic::error_in(
                        ctx.current_module.clone(),
                        DiagnosticCode::ImplTargetNotNominal,
                        "conformance target must not be a trait or type alias",
                        impl_def.target.range,
                    ));
                    return Err(diagnostics);
                }
                if ctx.declaration_generic_signature(&declaration).is_some() {
                    diagnostics.push(SemanticDiagnostic::error_in(
                        ctx.current_module.clone(),
                        DiagnosticCode::ImplSpecializedTargetUnsupported,
                        format!(
                            "generic declaration `{}` requires explicit type arguments in a conformance target",
                            declaration.name
                        ),
                        impl_def.target.range,
                    ));
                    return Err(diagnostics);
                }
                ConformanceTarget::Declaration(declaration)
            }
            TypeData::Applied { origin, .. } => {
                let TypeData::Nominal { declaration } = ctx.store.get(origin).clone() else {
                    diagnostics.push(SemanticDiagnostic::error_in(
                        ctx.current_module.clone(),
                        DiagnosticCode::ImplTargetNotNominal,
                        "conformance target application must have a nominal declaration origin",
                        impl_def.target.range,
                    ));
                    return Err(diagnostics);
                };
                if trait_headers.contains(&declaration) || ctx.resolver.resolve_alias_form(&declaration).is_some() {
                    diagnostics.push(SemanticDiagnostic::error_in(
                        ctx.current_module.clone(),
                        DiagnosticCode::ImplTargetNotNominal,
                        "conformance target must not be a trait or type alias",
                        impl_def.target.range,
                    ));
                    return Err(diagnostics);
                }
                ConformanceTarget::Declaration(declaration)
            }
            _ => {
                if let Some(family) = structural_behavior_family(ctx.store, target_head) {
                    ConformanceTarget::Declaration(family.declaration())
                } else {
                    diagnostics.push(SemanticDiagnostic::error_in(
                        ctx.current_module.clone(),
                        DiagnosticCode::ImplTargetNotNominal,
                        "conformance target must be a nominal declaration or exact enum case",
                        impl_def.target.range,
                    ));
                    return Err(diagnostics);
                }
            }
        };
        (target_head, target)
    };

    for parameter in impl_type_parameter_ids {
        if !ctx.store.contains_type_parameter(target_head, parameter)
            && !trait_ref
                .arguments
                .iter()
                .any(|&argument| ctx.store.contains_type_parameter(argument, parameter))
        {
            let name = ctx.store.type_parameter(parameter).name.clone();
            diagnostics.push(SemanticDiagnostic::error_in(
                ctx.current_module.clone(),
                DiagnosticCode::ImplUnusedTypeParameter,
                format!("type parameter `{name}` is unused in conformance head"),
                impl_def.range,
            ));
        }
    }

    Ok(ResolvedConformanceDeclaration::Nominal(ResolvedConformanceHead {
        head_id: ConformanceHeadId::new(impl_id.clone(), head_index),
        impl_id: impl_id.clone(),
        source_module: ctx.current_module.clone(),
        trait_ref,
        target,
        target_head,
        generic_signature,
        source: SemanticSourceSpan::new(ctx.current_module.clone(), impl_def.range),
        eligible: diagnostics.is_empty(),
        diagnostics: diagnostics.into_boxed_slice(),
    }))
}

fn term_mentions_param(store: &TypeStore, term: &TypeTerm, param: TypeParameterId) -> bool {
    match term {
        TypeTerm::Canonical(ty) => type_id_mentions_param(store, *ty, param),
        TypeTerm::SelfType(_) | TypeTerm::Infer(_) => false,
    }
}

fn type_id_mentions_param(store: &TypeStore, ty: TypeId, param: TypeParameterId) -> bool {
    store.contains_type_parameter(ty, param)
}

fn constraint_mentions_param(store: &TypeStore, constraint: &GenericConstraint, param: TypeParameterId) -> bool {
    match constraint {
        GenericConstraint::Conforms { subject, trait_ref } => {
            term_mentions_param(store, subject, param) || trait_ref.arguments.iter().any(|&arg| type_id_mentions_param(store, arg, param))
        }
        GenericConstraint::Equivalent { left, right } => term_mentions_param(store, left, param) || term_mentions_param(store, right, param),
        GenericConstraint::Subtype { lower, upper } => term_mentions_param(store, lower, param) || term_mentions_param(store, upper, param),
    }
}

/// A single behavior-only member contributed by an inherent impl block.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct InherentMemberContribution {
    pub callable: CallableId,
    pub signature: CallableSemanticSignature,
    pub visibility: MemberVisibility,
    pub source_member: usize,
    pub is_requirement: bool,
    /// Whether this source contribution owns executable body authority. A
    /// canonical classless intrinsic type may publish a `const native`
    /// facade without a Telos body or ordinary native-surface row; such a
    /// declaration contributes its checked callable surface but deliberately
    /// does not synthesize a source definition.
    pub has_executable_body_authority: bool,
    /// Portable authority for how this contributed callable body is obtained.
    pub body_provenance: CallableDefinitionBodyProvenance,
}

/// Canonical contribution product for an inherent impl block.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct InherentImplContribution {
    pub id: ImplId,
    pub target: InherentImplTarget,
    /// The source impl target in its own generic coordinate system.
    pub source_target_head: TypeId,
    pub generic_signature: Option<GenericSignature>,
    pub covering: Option<CoveringImplSubstitution>,
    /// Whether applicability depends on the receiver beyond the target's
    /// canonical declaration/exact-case identity. Exact-case members retain a
    /// domain for semantic lookup even when their implementation is
    /// unconditional for that hidden case class.
    pub is_conditionally_applicable: bool,
    pub domain: Option<Arc<InherentImplDomain>>,
    pub members: Box<[InherentMemberContribution]>,
    /// Canonical property-to-backing products introduced by existing-field `via` declarations.
    pub stored_properties: Box<[crate::signature::StoredPropertyProduct]>,
    pub source: SemanticSourceSpan,
    pub diagnostics: Box<[SemanticDiagnostic]>,
}

impl InherentImplContribution {
    pub fn target_declaration(&self) -> &DeclarationId {
        self.target.declaration()
    }
}

use crate::associated::AssociatedSurface;
use crate::data_semantics::DataInfo;
use crate::identity::{DataComponentId, FieldId, VariantId};
use crate::surface::DeclarationSurface;
use std::collections::HashSet;
use std::sync::Arc;
use telos_common::selector::Selector;

/// A conditional member contributed by a specialized or constrained inherent impl block.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ConditionalInherentMember {
    pub impl_id: ImplId,
    pub domain: Arc<InherentImplDomain>,
    /// Exact-case identity is represented through this index for semantic
    /// lookup, but only receiver-dependent domains need conditional runtime
    /// lowering. Unconditional/covering exact-case members may be installed
    /// on their hidden variant class.
    pub is_conditionally_applicable: bool,
    pub callable: CallableId,
    pub signature_template: crate::signature::CallableDeclarationContract,
    pub visibility: MemberVisibility,
    pub source_member: usize,
    pub is_requirement: bool,
}

/// Target-indexed set of conditional inherent members.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct ConditionalInherentMemberSet {
    pub target: Option<InherentImplTarget>,
    pub members: Vec<ConditionalInherentMember>,
    pub by_selector: ConditionalInherentSelectorIndex,
}

#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct ConditionalInherentSelectorIndex {
    source: HashMap<(DispatchSide, Selector), Vec<usize>>,
    frozen: Option<crate::ordered_map::OrderedMap<(DispatchSide, Selector), Vec<usize>>>,
}

impl ConditionalInherentSelectorIndex {
    fn insert(&mut self, key: (DispatchSide, Selector), index: usize) {
        assert!(self.frozen.is_none(), "cannot mutate a frozen conditional selector index");
        self.source.entry(key).or_default().push(index);
    }

    fn get(&self, key: &(DispatchSide, Selector)) -> Option<&[usize]> {
        self.source
            .get(key)
            .map(Vec::as_slice)
            .or_else(|| self.frozen.as_ref().and_then(|entries| entries.get(key).map(Vec::as_slice)))
    }

    fn from_frozen_entries_with_allocation_budget(
        entries: Vec<((DispatchSide, Selector), Vec<usize>)>,
        allocations: &mut AllocationBudget,
    ) -> Result<Self, crate::ordered_map::FrozenOrderedMapError> {
        Ok(Self {
            source: HashMap::new(),
            frozen: Some(crate::ordered_map::OrderedMap::from_frozen_entries_with_allocation_budget(
                entries,
                allocations,
            )?),
        })
    }
}

impl ConditionalInherentMemberSet {
    pub fn new(target: Option<InherentImplTarget>) -> Self {
        Self {
            target,
            members: Vec::new(),
            by_selector: ConditionalInherentSelectorIndex::default(),
        }
    }

    pub(crate) fn from_frozen_import_parts_with_allocation_budget(
        target: Option<InherentImplTarget>,
        members: Vec<ConditionalInherentMember>,
        allocations: &mut AllocationBudget,
    ) -> Result<Self, crate::ordered_map::FrozenOrderedMapError> {
        let mut ordered = allocations
            .vector::<((DispatchSide, Selector), usize)>(members.len())
            .map_err(crate::ordered_map::FrozenOrderedMapError::Allocation)?;
        for (index, member) in members.iter().enumerate() {
            ordered.push((
                (
                    member.signature_template.side,
                    crate::traits::clone_selector_with_allocation_budget(&member.signature_template.callable.selector, allocations)
                        .map_err(crate::ordered_map::FrozenOrderedMapError::Allocation)?,
                ),
                index,
            ));
        }
        ordered.sort_unstable_by(|left, right| left.0.cmp(&right.0));
        let mut index_entries = allocations
            .vector::<((DispatchSide, Selector), Vec<usize>)>(ordered.len())
            .map_err(crate::ordered_map::FrozenOrderedMapError::Allocation)?;
        let mut start = 0;
        while start < ordered.len() {
            let mut end = start + 1;
            while end < ordered.len() && ordered[start].0 == ordered[end].0 {
                end += 1;
            }
            let mut indices = allocations
                .vector::<usize>(end - start)
                .map_err(crate::ordered_map::FrozenOrderedMapError::Allocation)?;
            indices.extend(ordered[start..end].iter().map(|(_, index)| *index));
            index_entries.push((
                (
                    ordered[start].0.0,
                    crate::traits::clone_selector_with_allocation_budget(&ordered[start].0.1, allocations)
                        .map_err(crate::ordered_map::FrozenOrderedMapError::Allocation)?,
                ),
                indices,
            ));
            start = end;
        }
        let by_selector = ConditionalInherentSelectorIndex::from_frozen_entries_with_allocation_budget(index_entries, allocations)?;
        Ok(Self { target, members, by_selector })
    }

    pub fn add_member(&mut self, member: ConditionalInherentMember) {
        let side = member.signature_template.side;
        let selector = member.signature_template.callable.selector.clone();
        let index = self.members.len();
        self.members.push(member);
        self.by_selector.insert((side, selector), index);
    }

    pub fn get_members(&self, side: DispatchSide, selector: &Selector) -> Option<&[usize]> {
        self.by_selector.get(&(side, selector.clone()))
    }

    pub fn get_member(&self, side: DispatchSide, selector: &Selector) -> Option<&ConditionalInherentMember> {
        if let Some(indices) = self.get_members(side, selector) {
            return indices.first().map(|&idx| &self.members[idx]);
        }
        // A rest-carrying member (`of(_, ***arguments)`) is indexed under its
        // fixed-slot selector; an incoming send with more slots only matches
        // through `accepts_selector`.
        self.members.iter().find(|member| {
            member.signature_template.side == side
                && crate::checker::declaration_signature::project_declaration_contract(&member.signature_template).accepts_selector(selector)
        })
    }
}

/// Proof evidence capturing the specialized instantiation of an inherent impl domain for a receiver.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct InherentImplSpecialization {
    pub impl_id: ImplId,
    pub receiver: TypeId,
    pub owner_view: TypeId,
    pub bindings: AnalysisMap<TypeParameterId, TypeId>,
    pub environment: TypeEnvironment,
    /// Provenance for every conformance constraint in the selected impl
    /// signature. `None` means applicability was checked without an evidence
    /// publication context; an executable selected-call capability requires
    /// this to be `Some`, including for an empty constraint set.
    pub conformance_provenance: Option<Box<[crate::checker::analysis::GenericCallConformanceBinding]>>,
}

/// Outcome of checking applicability of an inherent impl domain to a receiver.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum ImplApplicabilityResult {
    Applicable(InherentImplSpecialization),
    /// Proven negative: the candidate cannot apply in this proof context. Only
    /// this variant may remove a conditional candidate from selection.
    NotApplicable,
    /// The proof found more than one evidence source for one obligation.
    Ambiguous(Box<[crate::generic_evidence::GenericConformanceEvidence]>),
    /// A conformance obligation's candidate impl could not be fully proven.
    Incomplete(ImplId),
    /// Two or more impls supply the same conformance obligation.
    CoherenceConflict(Box<[ImplId]>),
    /// The domain may apply, but the available type information is not enough
    /// to prove or refute it.
    Unknown(UnknownReason),
    /// The applicability query could not complete a sound judgment.
    Blocked(BlockReason),
    /// Applicability crosses an explicit dynamic boundary.
    Dynamic(DynamicBoundaryObligation),
    /// The query was cancelled before a judgment was available.
    Cancelled,
    /// The query exhausted one of its bounded resources.
    BudgetExceeded(BudgetReport),
    /// The semantic relation engine reported an internal failure.
    InternalFailure(String),
}

impl ImplApplicabilityResult {
    /// True for every state that leaves a candidate unresolved. A terminal
    /// candidate that could decide a selection must block lower-precedence
    /// candidates and ordinary fallback; it is never absence.
    pub fn is_terminal(&self) -> bool {
        !matches!(self, Self::Applicable(_) | Self::NotApplicable)
    }
}

/// Target-indexed set of inherent impl fragments within a module.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct InherentImplSet {
    pub target: DeclarationId,
    pub impls: Box<[ImplId]>,
}

/// Origin of a callable definition accepted into the effective surface.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum CallableDefinitionOrigin {
    /// Defined in the primary class/enum declaration.
    PrimaryDeclaration,
    /// Defined in an inherent `impl` block fragment.
    InherentImpl(ImplId),
    /// Defined inside an explicit conformance. This callable is semantic
    /// witness provenance only and must not be projected into an inherent
    /// target surface or runtime dispatch table by P2.
    ConformanceWitness(ImplId),
}

/// Portable provenance for how an accepted callable body is obtained.
///
/// Transplanted from certified PERF003 P7. The distinction is required for a
/// source-free compiler image: generated delegation bodies cannot be recovered
/// by pretending they were source members.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum CallableDefinitionBodyProvenance {
    SourceBody,
    GeneratedDelegation {
        target_field: Box<str>,
    },
    /// A generated getter whose body projects a logical data component.
    GeneratedDataComponentProjection {
        component: DataComponentId,
    },
}

/// Canonical definition provenance for an accepted callable.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct EffectiveCallableDefinition {
    pub callable: CallableId,
    pub origin: CallableDefinitionOrigin,
    pub source_member_index: usize,
    pub contract: crate::signature::CallableDeclarationContract,
    /// Portable authority for how the callable body is obtained.
    pub body_provenance: CallableDefinitionBodyProvenance,
    /// Source-only provenance for an accepted inherent implementation body.
    /// The published signature remains declaration-canonical.
    pub inherent_body_context: Option<InherentBodyContext>,
}

impl EffectiveCallableDefinition {
    pub(crate) fn clone_with_allocation_budget(&self, allocations: &mut AllocationBudget) -> Result<Self, AllocationError> {
        let origin = match &self.origin {
            CallableDefinitionOrigin::PrimaryDeclaration => CallableDefinitionOrigin::PrimaryDeclaration,
            CallableDefinitionOrigin::InherentImpl(implementation) => {
                CallableDefinitionOrigin::InherentImpl(implementation.clone_with_allocation_budget(allocations)?)
            }
            CallableDefinitionOrigin::ConformanceWitness(implementation) => {
                CallableDefinitionOrigin::ConformanceWitness(implementation.clone_with_allocation_budget(allocations)?)
            }
        };
        let body_provenance = match &self.body_provenance {
            CallableDefinitionBodyProvenance::SourceBody => CallableDefinitionBodyProvenance::SourceBody,
            CallableDefinitionBodyProvenance::GeneratedDelegation { target_field } => CallableDefinitionBodyProvenance::GeneratedDelegation {
                target_field: allocations.boxed_str(target_field)?,
            },
            CallableDefinitionBodyProvenance::GeneratedDataComponentProjection { component } => {
                CallableDefinitionBodyProvenance::GeneratedDataComponentProjection {
                    component: component.clone_with_allocation_budget(allocations)?,
                }
            }
        };
        let inherent_body_context = self
            .inherent_body_context
            .as_ref()
            .map(|context| {
                Ok::<_, AllocationError>(InherentBodyContext {
                    generic_signature: context
                        .generic_signature
                        .as_ref()
                        .map(|signature| signature.clone_with_allocation_budget(allocations))
                        .transpose()?,
                    covering: context
                        .covering
                        .as_ref()
                        .map(|covering| covering.clone_with_allocation_budget(allocations))
                        .transpose()?,
                    source_target_head: context.source_target_head,
                })
            })
            .transpose()?;
        Ok(Self {
            callable: self.callable.clone_with_allocation_budget(allocations)?,
            origin,
            source_member_index: self.source_member_index,
            contract: self.contract.clone_with_allocation_budget(allocations)?,
            body_provenance,
            inherent_body_context,
        })
    }
}

/// The impl-relative coordinate system used when checking an inherent member's
/// source body.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct InherentBodyContext {
    pub generic_signature: Option<GenericSignature>,
    pub covering: Option<CoveringImplSubstitution>,
    /// Source-relative instance type for `Self` in this impl body. This is
    /// deliberately distinct from the runtime receiver value type.
    pub source_target_head: TypeId,
}

impl InherentBodyContext {
    /// Returns the source-relative runtime receiver override for a body.
    ///
    /// Instance bodies use the impl target instance directly. Class-side
    /// bodies retain the ordinary class-object receiver established by the
    /// checker; their source-relative instance target is reserved for
    /// type-level `Self`.
    pub fn runtime_receiver_override(&self, side: DispatchSide) -> Option<TypeId> {
        (side == DispatchSide::Instance).then_some(self.source_target_head)
    }

    /// Returns the source-relative instance type used for type-level `Self`.
    pub fn instance_self_override(&self) -> TypeId {
        self.source_target_head
    }

    pub fn signature_for_body(
        &self,
        store: &mut TypeStore,
        declarations: &DeclarationTypeTable,
        canonical_signature: CallableSemanticSignature,
    ) -> Result<CallableSemanticSignature, TypeMaterializationError> {
        let signature = if let Some(covering) = &self.covering {
            let instantiation = covering.to_body_instantiation(store)?;
            apply_covering_instantiation_to_signature(store, &instantiation, canonical_signature)?
        } else {
            canonical_signature
        };
        Ok(specialize_signature_instance_self(store, declarations, self.source_target_head, signature))
    }
}

fn specialize_signature_instance_self(
    store: &mut TypeStore,
    declarations: &DeclarationTypeTable,
    source_target_head: TypeId,
    mut signature: CallableSemanticSignature,
) -> CallableSemanticSignature {
    let specialize = |store: &mut TypeStore, fact: &mut crate::declaration_type::DeclaredTypeFact| {
        if let DeclaredTypeState::Known(term) = &fact.state {
            fact.state = DeclaredTypeState::Known(crate::types::substitution::specialize_self_type_term(
                store,
                declarations,
                source_target_head,
                term,
            ));
        }
    };
    for parameter in &mut signature.parameters {
        specialize(store, &mut parameter.declared_type);
        match &mut parameter.contract {
            crate::signature::ParameterContract::Fixed(fact) => specialize(store, fact),
            crate::signature::ParameterContract::Rest { contract, .. } => match contract {
                crate::signature::RestValueContract::Element(fact) => specialize(store, fact),
                crate::signature::RestValueContract::Lane(lane_id) => {
                    let term = crate::types::parameter::TypeTerm::Canonical(*lane_id);
                    let specialized = crate::types::substitution::specialize_self_type_term(store, declarations, source_target_head, &term);
                    if let crate::types::parameter::TypeTerm::Canonical(ty) = specialized {
                        *lane_id = ty;
                    }
                }
                crate::signature::RestValueContract::Unconstrained => {}
                crate::signature::RestValueContract::Invalid(_) => {}
            },
        }
    }
    specialize(store, &mut signature.declared_return);
    if let Some(inferred) = &mut signature.inferred_return {
        *inferred = inferred.map_type(|ty| crate::types::substitution::specialize_self_type(store, declarations, source_target_head, ty));
    }
    if let Some(generics) = &mut signature.generics {
        generics.constraints = generics
            .constraints
            .iter()
            .map(|constraint| crate::types::substitution::specialize_self_generic_constraint(store, declarations, source_target_head, constraint))
            .collect();
    }
    signature
}

/// Product of merging a primary declared surface with inherent impl contributions.
#[derive(Clone, Debug)]
pub struct EffectiveSurfaceProduct {
    pub owner: DeclarationId,
    pub surface: Arc<DeclarationSurface>,
    pub conditional_members: Arc<ConditionalInherentMemberSet>,
    pub definitions: BTreeMap<CallableId, EffectiveCallableDefinition>,
    /// Unique, conflict-admitted source signatures bound to ABI-erased native
    /// entries. These have no source body definition but remain canonical
    /// callable signatures for semantic consumers.
    pub native_anchors: BTreeMap<CallableId, CallableSemanticSignature>,
    /// Conflict-admitted semantic signatures for source-owned members that
    /// intentionally publish a dispatch surface without executable source-body
    /// authority or a native-catalog identity. Canonical classless intrinsic
    /// type facades use this path.
    pub surface_only_signatures: BTreeMap<CallableId, CallableSemanticSignature>,
    pub generated_data_getters: BTreeMap<CallableId, CallableSemanticSignature>,
    pub diagnostics: Arc<[SemanticDiagnostic]>,
}

impl EffectiveSurfaceProduct {
    pub fn new(
        owner: DeclarationId,
        surface: Arc<DeclarationSurface>,
        conditional_members: Arc<ConditionalInherentMemberSet>,
        definitions: BTreeMap<CallableId, EffectiveCallableDefinition>,
        diagnostics: Arc<[SemanticDiagnostic]>,
    ) -> Self {
        Self {
            owner,
            surface,
            conditional_members,
            definitions,
            native_anchors: BTreeMap::new(),
            surface_only_signatures: BTreeMap::new(),
            generated_data_getters: BTreeMap::new(),
            diagnostics,
        }
    }
}

/// Internal origin of a reserved member entry during conflict checking.
#[derive(Clone, Debug, Eq, PartialEq)]
enum EffectiveMemberOrigin {
    PrimaryCallable(CallableId),
    InherentCallable { callable: CallableId, impl_id: ImplId },
    DataComponent(DataComponentId),
    VariantConstructor(VariantId),
}

/// Checks and merges a primary declaration surface with inherent impl contributions.
pub fn build_effective_surface(
    owner: &DeclarationId,
    primary_surface: &DeclarationSurface,
    primary_signatures: &HashMap<CallableId, CallableSemanticSignature>,
    inherent_contributions: &[InherentImplContribution],
    data_info: Option<&DataInfo>,
    associated_surface: Option<&AssociatedSurface>,
) -> EffectiveSurfaceProduct {
    let mut diagnostics = Vec::new();
    let mut effective_surface = DeclarationSurface::new(Some(owner.clone()));
    let mut conditional_members = ConditionalInherentMemberSet::new(Some(InherentImplTarget::Declaration(owner.clone())));
    let mut definitions = BTreeMap::new();
    let mut native_anchors = BTreeMap::new();
    let mut surface_only_signatures = BTreeMap::new();
    let mut generated_data_getters = BTreeMap::new();

    let mut native_anchor_counts = HashMap::<telos_native_surface::NativeSurfaceId, usize>::new();
    for contribution in inherent_contributions.iter().filter(|contribution| contribution.target.declaration() == owner) {
        for member in contribution.members.iter() {
            if let Some(native_id) = member.signature.native_id {
                *native_anchor_counts.entry(native_id).or_default() += 1;
            }
        }
        if contribution.domain.is_none() {
            for product in contribution.stored_properties.iter() {
                let getter_is_present = effective_surface
                    .get_callable_id(product.side, &product.getter.selector)
                    .is_some_and(|callable| callable == &product.getter);
                let setter_is_present = product.setter.as_ref().is_none_or(|setter| {
                    effective_surface
                        .get_callable_id(product.side, &setter.selector)
                        .is_some_and(|callable| callable == setter)
                });
                if getter_is_present && setter_is_present {
                    effective_surface.add_stored_property(product.clone());
                }
            }
        }
    }

    // Reserved namespace tracking per dispatch side
    // (Side, Selector) -> EffectiveMemberOrigin
    let mut reserved_selectors: HashMap<(DispatchSide, Selector), EffectiveMemberOrigin> = HashMap::new();

    // (Side, Field Name) -> (FieldId, MemberVisibility)
    let mut reserved_fields: HashMap<(DispatchSide, String), (FieldId, MemberVisibility)> = HashMap::new();

    // Components own storage. Non-underscored components also publish a
    // normal instance getter with a canonical definition and projection body.
    if let Some(info) = data_info.filter(|info| info.static_data.is_none()) {
        for component in &info.components {
            if !component.is_projectable() {
                continue;
            }
            if let Ok(selector) = Selector::getter(component.local_name.as_ref()) {
                let callable = CallableId::new(owner.clone(), selector.clone(), DispatchSide::Instance);
                let signature = CallableSemanticSignature {
                    callable: callable.clone(),
                    owner: owner.clone(),
                    side: DispatchSide::Instance,
                    selector: selector.clone(),
                    generics: None,
                    parameters: Box::new([]),
                    declared_return: component.declared_type.clone(),
                    return_validation: crate::signature::ReturnContractValidation::NotApplicable,
                    inferred_return: None,
                    source: component.source.clone(),
                    implementation: telos_common::modifier::ImplementationKind::Telos,
                    native_id: None,
                    effects: telos_native_meta::EffectSpec::Pure,
                    raises: telos_native_meta::RaisesSpec::Known(&[]),
                    flow: telos_native_meta::ReturnFlowSpec::Value,
                    lifecycle: telos_native_meta::NativeLifecycleSpec::UNKNOWN,
                    static_call_contract: if info.is_static_capable() {
                        crate::signature::StaticCallContract::DeclaredConst
                    } else {
                        crate::signature::StaticCallContract::RuntimeOrdinary
                    },
                    is_final: true,
                    is_intrinsic: false,
                };
                effective_surface.surface_mut(DispatchSide::Instance).add_callable_with_visibility(
                    Some(owner),
                    DispatchSide::Instance,
                    crate::checker::declaration_signature::project_semantic_signature(&signature),
                    MemberVisibility::Public,
                );
                definitions.insert(
                    callable.clone(),
                    EffectiveCallableDefinition {
                        callable: callable.clone(),
                        origin: CallableDefinitionOrigin::PrimaryDeclaration,
                        source_member_index: component.id.index as usize,
                        contract: signature.declaration_contract(),
                        body_provenance: CallableDefinitionBodyProvenance::GeneratedDataComponentProjection {
                            component: component.id.clone(),
                        },
                        inherent_body_context: None,
                    },
                );
                generated_data_getters.insert(callable, signature);
                reserved_selectors.insert((DispatchSide::Instance, selector), EffectiveMemberOrigin::DataComponent(component.id.clone()));
            }
        }
    }

    // 2. Reserve enum variant constructors on class side if applicable
    if let Some(assoc) = associated_surface {
        for family in assoc.families.values() {
            for member in family.members.iter() {
                if let crate::associated::AssociatedMemberId::Variant(v_id) = member {
                    let origin = EffectiveMemberOrigin::VariantConstructor(v_id.clone());
                    reserved_selectors.insert((DispatchSide::Class, v_id.selector.clone()), origin);
                }
            }
        }
    }

    // 3. Register primary fields
    for (name, field_id) in &primary_surface.instance.fields_by_name {
        let ty = primary_surface
            .instance
            .fields
            .get(name)
            .cloned()
            .unwrap_or(TypeKnowledge::Dynamic(crate::types::evidence::DynamicReason::ExplicitEscape));
        let visibility = primary_surface.instance.field_visibility.get(name).copied().unwrap_or(MemberVisibility::Public);
        reserved_fields.insert((DispatchSide::Instance, name.clone()), (field_id.clone(), visibility));
        effective_surface
            .instance
            .add_field_with_visibility(Some(owner), DispatchSide::Instance, name, ty, visibility);
    }
    for (name, field_id) in &primary_surface.class.fields_by_name {
        let ty = primary_surface
            .class
            .fields
            .get(name)
            .cloned()
            .unwrap_or(TypeKnowledge::Dynamic(crate::types::evidence::DynamicReason::ExplicitEscape));
        let visibility = primary_surface.class.field_visibility.get(name).copied().unwrap_or(MemberVisibility::Public);
        reserved_fields.insert((DispatchSide::Class, name.clone()), (field_id.clone(), visibility));
        effective_surface
            .class
            .add_field_with_visibility(Some(owner), DispatchSide::Class, name, ty, visibility);
    }

    // 4. Register primary callables
    for (side, surface) in [
        (DispatchSide::Instance, &primary_surface.instance),
        (DispatchSide::Class, &primary_surface.class),
    ] {
        for (selector, sig) in &surface.callable_signatures {
            let callable_id = CallableId::new(owner.clone(), selector.clone(), side);
            let visibility = surface.callable_visibility.get(selector).copied().unwrap_or(MemberVisibility::Public);

            // Check if selector already reserved (e.g. data component collision with primary getter)
            if let Some(existing) = reserved_selectors.get(&(side, selector.clone())) {
                match existing {
                    EffectiveMemberOrigin::DataComponent(comp_id) => {
                        diagnostics.push(SemanticDiagnostic::error_in(
                            owner.module.clone(),
                            DiagnosticCode::ImplMemberConflict,
                            format!("declaration member `{}` conflicts with data component index {}", selector, comp_id.index),
                            telos_common::range::SourceRange::default(),
                        ));
                        continue;
                    }
                    EffectiveMemberOrigin::VariantConstructor(v_id) => {
                        diagnostics.push(SemanticDiagnostic::error_in(
                            owner.module.clone(),
                            DiagnosticCode::EnumFamilyCategoryConflict,
                            format!("class callable `{}` conflicts with variant constructor `{}`", selector, v_id.selector),
                            telos_common::range::SourceRange::default(),
                        ));
                        continue;
                    }
                    _ => {}
                }
            }

            reserved_selectors.insert((side, selector.clone()), EffectiveMemberOrigin::PrimaryCallable(callable_id.clone()));
            effective_surface
                .surface_mut(side)
                .add_callable_with_visibility(Some(owner), side, sig.clone(), visibility);

            if let Some(sem_sig) = primary_signatures.get(&callable_id) {
                definitions.insert(
                    callable_id.clone(),
                    EffectiveCallableDefinition {
                        callable: callable_id,
                        origin: CallableDefinitionOrigin::PrimaryDeclaration,
                        source_member_index: 0,
                        contract: sem_sig.declaration_contract(),
                        body_provenance: CallableDefinitionBodyProvenance::SourceBody,
                        inherent_body_context: None,
                    },
                );
            }
        }
    }

    // 5. Merge inherent impl contributions in deterministic order
    for contribution in inherent_contributions {
        if matches!(contribution.target, InherentImplTarget::ExactEnumCase(_)) {
            continue;
        }
        if contribution.target.declaration() != owner {
            continue;
        }
        diagnostics.extend(contribution.diagnostics.iter().cloned());

        for member in contribution.members.iter() {
            let side = member.signature.side;
            let selector = &member.signature.callable.selector;
            let callable_id = &member.signature.callable;

            if let Some(native_id) = member.signature.native_id
                && native_anchor_counts.get(&native_id).copied() != Some(1)
            {
                diagnostics.push(SemanticDiagnostic::error_in(
                    owner.module.clone(),
                    DiagnosticCode::NativeSignatureMismatch,
                    format!("native.signature_mismatch: {}::{} (source anchor is not unique)", owner.name, selector.encode()),
                    member.signature.source.as_ref().map(|source| source.range).unwrap_or_default(),
                ));
                continue;
            }

            // A typed source declaration bound to an untyped catalog row replaces
            // the catalog-imported placeholder; it is not a user-visible conflict.
            let replaces_catalog_native = member.signature.native_id.is_some()
                && matches!(
                    reserved_selectors.get(&(side, selector.clone())),
                    Some(EffectiveMemberOrigin::PrimaryCallable(primary_id))
                        if primary_signatures.get(primary_id).is_none_or(|sig| sig.implementation == telos_common::modifier::ImplementationKind::Native && sig.source.is_none())
                );

            let same_impl_route_arm = !callable_id.local.is_primary()
                && matches!(
                    reserved_selectors.get(&(side, selector.clone())),
                    Some(EffectiveMemberOrigin::InherentCallable { impl_id, .. })
                        if *impl_id == contribution.id
                );

            // Conflict check
            if !same_impl_route_arm && let Some(existing) = reserved_selectors.get(&(side, selector.clone())).filter(|_| !replaces_catalog_native) {
                let is_primary_final = matches!(existing, EffectiveMemberOrigin::PrimaryCallable(primary_id)
                    if primary_signatures.get(primary_id).is_some_and(|sig| sig.is_final));

                let (err_code, err_msg) = if is_primary_final {
                    (
                        DiagnosticCode::FinalMemberOverridden,
                        format!("cannot replace final member `{}` on `{}` with an inherent impl member", selector, owner.name),
                    )
                } else {
                    let msg = match existing {
                        EffectiveMemberOrigin::PrimaryCallable(_) => {
                            format!(
                                "impl member `{}` on `{}` conflicts with a primary declaration member of the same selector",
                                selector, owner.name
                            )
                        }
                        EffectiveMemberOrigin::InherentCallable { impl_id, .. } => {
                            format!(
                                "impl member `{}` on `{}` conflicts with another inherent impl member from impl {:?}",
                                selector, owner.name, impl_id
                            )
                        }
                        EffectiveMemberOrigin::DataComponent(comp_id) => {
                            format!(
                                "impl getter `{}` on `{}` conflicts with data component index {}",
                                selector, owner.name, comp_id.index
                            )
                        }
                        EffectiveMemberOrigin::VariantConstructor(v_id) => {
                            format!(
                                "class-side impl member `{}` on `{}` conflicts with enum variant constructor `{}`",
                                selector, owner.name, v_id.selector
                            )
                        }
                    };
                    (DiagnosticCode::ImplMemberConflict, msg)
                };

                let span_range = member.signature.source.as_ref().map(|s| s.range).unwrap_or_default();
                diagnostics.push(SemanticDiagnostic::error_in(owner.module.clone(), err_code, err_msg, span_range));
                continue;
            }

            if !same_impl_route_arm {
                reserved_selectors.insert(
                    (side, selector.clone()),
                    EffectiveMemberOrigin::InherentCallable {
                        callable: callable_id.clone(),
                        impl_id: contribution.id.clone(),
                    },
                );
            }

            if let Some(domain) = &contribution.domain {
                conditional_members.add_member(ConditionalInherentMember {
                    impl_id: contribution.id.clone(),
                    domain: domain.clone(),
                    is_conditionally_applicable: contribution.is_conditionally_applicable,
                    callable: callable_id.clone(),
                    signature_template: member.signature.declaration_contract(),
                    visibility: member.visibility,
                    source_member: member.source_member,
                    is_requirement: member.is_requirement,
                });
            } else if !same_impl_route_arm {
                let projection = crate::checker::declaration_signature::project_semantic_signature(&member.signature);
                effective_surface
                    .surface_mut(side)
                    .add_callable_with_visibility(Some(owner), side, projection, member.visibility);
            }

            if let Some(native_id) = member.signature.native_id {
                debug_assert_eq!(native_anchor_counts.get(&native_id).copied(), Some(1));
                native_anchors.insert(callable_id.clone(), member.signature.clone());
            } else if !member.is_requirement && !member.has_executable_body_authority {
                surface_only_signatures.insert(callable_id.clone(), member.signature.clone());
            }

            if !member.is_requirement && member.signature.native_id.is_none() && member.has_executable_body_authority {
                definitions.insert(
                    callable_id.clone(),
                    EffectiveCallableDefinition {
                        callable: callable_id.clone(),
                        origin: CallableDefinitionOrigin::InherentImpl(contribution.id.clone()),
                        source_member_index: member.source_member,
                        contract: member.signature.declaration_contract(),
                        body_provenance: member.body_provenance.clone(),
                        inherent_body_context: Some(InherentBodyContext {
                            generic_signature: contribution.generic_signature.clone(),
                            covering: contribution.covering.clone(),
                            source_target_head: contribution.source_target_head,
                        }),
                    },
                );
            }
        }
    }

    EffectiveSurfaceProduct {
        owner: owner.clone(),
        surface: Arc::new(effective_surface),
        conditional_members: Arc::new(conditional_members),
        definitions,
        native_anchors,
        surface_only_signatures,
        generated_data_getters,
        diagnostics: Arc::from(diagnostics.into_boxed_slice()),
    }
}

/// Calculates visibility for a behavior member.
pub fn behavior_member_visibility(member: &BehaviorMember) -> MemberVisibility {
    member.visibility()
}

/// Recursively collects all type parameters owned by `impl_id` in a `TypeId`.
pub fn collect_impl_params_in_type(store: &TypeStore, ty: TypeId, impl_id: &ImplId, out: &mut HashSet<TypeParameterId>) {
    collect_impl_params_in_type_controlled(store, ty, impl_id, out, &mut DiscoveryControl::unbounded(), 0, &mut 0)
        .expect("unbounded parameter collection cannot stop");
}

fn collect_impl_params_in_type_controlled(
    store: &TypeStore,
    ty: TypeId,
    impl_id: &ImplId,
    out: &mut HashSet<TypeParameterId>,
    control: &mut DiscoveryControl<'_>,
    depth: u64,
    peak: &mut u16,
) -> Result<(), DiscoveryStop> {
    control.enter(depth, peak)?;
    match store.get(ty) {
        TypeData::Parameter(p) => {
            let data = store.type_parameter(*p);
            if matches!(&data.owner, TypeParameterOwner::Impl(id) if id == impl_id) {
                out.insert(*p);
            }
        }
        TypeData::Applied { origin, arguments } => {
            collect_impl_params_in_type_controlled(store, *origin, impl_id, out, control, depth + 1, peak)?;
            for argument in arguments.iter() {
                collect_impl_params_in_static_argument_controlled(store, *argument, impl_id, out, control, depth + 1, peak)?;
            }
        }
        TypeData::ExactCase { enum_type, .. } => {
            collect_impl_params_in_type_controlled(store, *enum_type, impl_id, out, control, depth + 1, peak)?;
        }
        TypeData::Union(members) | TypeData::Intersection(members) => {
            for &m in members.iter() {
                collect_impl_params_in_type_controlled(store, m, impl_id, out, control, depth + 1, peak)?;
            }
        }
        TypeData::Tuple(elements) => {
            for e in elements.elements.iter() {
                collect_impl_params_in_type_controlled(store, e.ty, impl_id, out, control, depth + 1, peak)?;
            }
        }
        TypeData::Record(row) => {
            collect_impl_params_in_row_controlled(store, *row, impl_id, out, control, depth + 1, peak)?;
        }
        TypeData::TypePack(elements) => {
            for &element in elements.iter() {
                collect_impl_params_in_type_controlled(store, element, impl_id, out, control, depth + 1, peak)?;
            }
        }
        TypeData::LabeledTypePack(elements) => {
            for element in elements.iter() {
                collect_impl_params_in_type_controlled(store, element.element, impl_id, out, control, depth + 1, peak)?;
            }
        }
        TypeData::CompleteTypePack { positionals, labeled }
        | TypeData::TupleFromPacks { positionals, labeled }
        | TypeData::PackFromPacks { positionals, labeled } => {
            collect_impl_params_in_type_controlled(store, *positionals, impl_id, out, control, depth + 1, peak)?;
            collect_impl_params_in_type_controlled(store, *labeled, impl_id, out, control, depth + 1, peak)?;
        }
        TypeData::Pack(pack) => {
            for e in pack.elements.iter() {
                collect_impl_params_in_type_controlled(store, e.ty, impl_id, out, control, depth + 1, peak)?;
            }
        }
        TypeData::TypePackConcat(segments) | TypeData::LabeledTypePackConcat(segments) => {
            for &segment in segments.iter() {
                collect_impl_params_in_type_controlled(store, segment, impl_id, out, control, depth + 1, peak)?;
            }
        }
        TypeData::CallableFromPacks {
            positionals,
            labeled,
            return_type,
        } => {
            collect_impl_params_in_type_controlled(store, *positionals, impl_id, out, control, depth + 1, peak)?;
            collect_impl_params_in_type_controlled(store, *labeled, impl_id, out, control, depth + 1, peak)?;
            collect_impl_params_in_type_controlled(store, *return_type, impl_id, out, control, depth + 1, peak)?;
        }
        TypeData::Callable(c) => {
            for p in c.parameters.iter() {
                collect_impl_params_in_type_controlled(store, p.ty, impl_id, out, control, depth + 1, peak)?;
            }
            collect_impl_params_in_type_controlled(store, c.return_type, impl_id, out, control, depth + 1, peak)?;
        }
        TypeData::TypeMemberProjection(projection) => {
            match &projection.subject {
                crate::types::type_member::ProjectionSubject::Type(subject) => {
                    collect_impl_params_in_type_controlled(store, *subject, impl_id, out, control, depth + 1, peak)?
                }
                crate::types::type_member::ProjectionSubject::RecordRow(row) => {
                    collect_impl_params_in_row_controlled(store, *row, impl_id, out, control, depth + 1, peak)?
                }
            }
            for argument in projection.arguments.iter() {
                match argument {
                    crate::types::type_member::TypeMemberArgument::Type(argument) => {
                        collect_impl_params_in_type_controlled(store, *argument, impl_id, out, control, depth + 1, peak)?
                    }
                    crate::types::type_member::TypeMemberArgument::RecordRow(row) => {
                        collect_impl_params_in_row_controlled(store, *row, impl_id, out, control, depth + 1, peak)?
                    }
                    crate::types::type_member::TypeMemberArgument::Const(_) => {}
                }
            }
        }
        TypeData::AssociatedProjection(projection) => {
            collect_impl_params_in_type_controlled(store, projection.subject, impl_id, out, control, depth + 1, peak)?;
            for &argument in projection.trait_ref.arguments.iter() {
                collect_impl_params_in_type_controlled(store, argument, impl_id, out, control, depth + 1, peak)?;
            }
        }
        TypeData::StaticData(term) => {
            for argument in term.arguments.iter() {
                collect_impl_params_in_static_argument_controlled(store, *argument, impl_id, out, control, depth + 1, peak)?;
            }
        }
        TypeData::Family(family) => {
            for member in store.get_family(*family).members.iter() {
                collect_impl_params_in_type_controlled(store, member.ty, impl_id, out, control, depth + 1, peak)?;
            }
        }
        _ => {}
    }
    Ok(())
}

fn collect_impl_params_in_static_argument_controlled(
    store: &TypeStore,
    argument: StaticArgument,
    impl_id: &ImplId,
    out: &mut HashSet<TypeParameterId>,
    control: &mut DiscoveryControl<'_>,
    depth: u64,
    peak: &mut u16,
) -> Result<(), DiscoveryStop> {
    control.enter(depth, peak)?;
    match argument {
        StaticArgument::Term(ty) => collect_impl_params_in_type_controlled(store, ty, impl_id, out, control, depth, peak)?,
        StaticArgument::RecordRow(row) => collect_impl_params_in_row_controlled(store, row, impl_id, out, control, depth, peak)?,
        StaticArgument::DynamicType | StaticArgument::Value(_) => {}
    }
    Ok(())
}

fn collect_impl_params_in_row_controlled(
    store: &TypeStore,
    row: RecordRowId,
    impl_id: &ImplId,
    out: &mut HashSet<TypeParameterId>,
    control: &mut DiscoveryControl<'_>,
    depth: u64,
    peak: &mut u16,
) -> Result<(), DiscoveryStop> {
    control.enter(depth, peak)?;
    let row_data = store.record_row(row);
    for field in row_data.fields.iter() {
        collect_impl_params_in_type_controlled(store, field.ty, impl_id, out, control, depth + 1, peak)?;
    }
    match row_data.tail {
        RecordRowTail::Closed => {}
        RecordRowTail::Anonymous(crate::types::row::AnonymousRecordRemainder::Unconstrained { key_type }) => {
            collect_impl_params_in_type_controlled(store, key_type, impl_id, out, control, depth + 1, peak)?
        }
        RecordRowTail::Anonymous(crate::types::row::AnonymousRecordRemainder::Typed { key_type, value_type }) => {
            collect_impl_params_in_type_controlled(store, key_type, impl_id, out, control, depth + 1, peak)?;
            collect_impl_params_in_type_controlled(store, value_type, impl_id, out, control, depth + 1, peak)?;
        }
        RecordRowTail::Parameter(parameter) => {
            if matches!(&store.type_parameter(parameter).owner, TypeParameterOwner::Impl(owner) if owner == impl_id) {
                out.insert(parameter);
            }
        }
        RecordRowTail::Projection(ty) => collect_impl_params_in_type_controlled(store, ty, impl_id, out, control, depth + 1, peak)?,
    }
    Ok(())
}

/// Returns the impl-owned parameter represented directly by one static
/// generic argument. Row arguments remain row identities throughout this
/// correspondence check; a row parameter is never projected into a TypeId.
fn direct_impl_parameter_in_static_argument(store: &TypeStore, argument: StaticArgument, impl_id: &ImplId) -> Option<TypeParameterId> {
    let parameter = match argument {
        StaticArgument::Term(ty) => match store.get(ty) {
            TypeData::Parameter(parameter) => *parameter,
            TypeData::CompleteTypePack { positionals, labeled } => {
                let subject = store.canonical_complete_pack_subject(*positionals, *labeled)?;
                match store.get(subject) {
                    TypeData::Parameter(parameter) => *parameter,
                    _ => return None,
                }
            }
            _ => return None,
        },
        StaticArgument::RecordRow(row) => {
            let row = store.record_row(row);
            if !row.fields.is_empty() {
                return None;
            }
            match row.tail {
                RecordRowTail::Parameter(parameter) => parameter,
                RecordRowTail::Closed | RecordRowTail::Projection(_) | RecordRowTail::Anonymous(_) => return None,
            }
        }
        StaticArgument::DynamicType | StaticArgument::Value(_) => return None,
    };
    matches!(&store.type_parameter(parameter).owner, TypeParameterOwner::Impl(owner) if owner == impl_id).then_some(parameter)
}

/// Only the outer receiver equation of a sum-root head uses the enclosing
/// sum. Keep the original target in the witness, and keep nested equations
/// (including trait arguments and exact-case heads) invariant.
pub(crate) fn impl_head_receiver_view(store: &TypeStore, head: TypeId, mut receiver: TypeId) -> TypeId {
    if !matches!(store.get(head), TypeData::ExactCase { .. }) {
        while let TypeData::ExactCase { enum_type, .. } = store.get(receiver) {
            receiver = *enum_type;
        }
    }
    receiver
}

/// Matches a domain head type structurally against a receiver form and binds impl-owned parameters.
pub fn match_impl_domain_head(
    store: &mut TypeStore,
    domain_head: TypeId,
    receiver_form: TypeId,
    impl_id: &ImplId,
    bindings: &mut HashMap<TypeParameterId, TypeId>,
) -> bool {
    let receiver_form = impl_head_receiver_view(store, domain_head, receiver_form);
    let mut candidate = bindings.clone();
    if match_conformance_head_with_mode(
        store,
        domain_head,
        receiver_form,
        ConformanceMatchMode::Directional {
            impl_id,
            rigid_captures: false,
        },
        &mut candidate,
    ) {
        *bindings = candidate;
        true
    } else {
        false
    }
}

/// Discovery may admit a legacy structural match, but a failed match
/// excludes a candidate only when independent rigid disagreement is known.
/// In particular, an unnormalized projection or a classifier checked without
/// hierarchy authority is not a negative proof.
#[derive(Debug)]
enum DirectionalDiscoveryMatch {
    Matched(HashMap<TypeParameterId, TypeId>),
    Excluded,
    Unresolved,
}

#[cfg(test)]
fn match_directional_discovery(store: &mut TypeStore, impl_id: &ImplId, pairs: impl Iterator<Item = (TypeId, TypeId)> + Clone) -> DirectionalDiscoveryMatch {
    match_directional_discovery_controlled(store, impl_id, pairs, &mut DiscoveryControl::unbounded(), 0, &mut 0).expect("unbounded discovery cannot stop")
}

fn match_directional_discovery_controlled(
    store: &mut TypeStore,
    impl_id: &ImplId,
    pairs: impl Iterator<Item = (TypeId, TypeId)> + Clone,
    control: &mut DiscoveryControl<'_>,
    depth: u64,
    peak: &mut u16,
) -> Result<DirectionalDiscoveryMatch, DiscoveryStop> {
    let mut bindings = HashMap::new();
    let mode = ConformanceMatchMode::Directional { impl_id, rigid_captures: true };
    let mut matched = true;
    for (head, actual) in pairs.clone() {
        if !match_conformance_head_controlled(store, head, actual, mode, &mut bindings, control, depth, peak)? {
            matched = false;
            break;
        }
    }
    control.poll()?;
    if matched {
        return Ok(DirectionalDiscoveryMatch::Matched(bindings));
    }
    if certify_directional_disagreement_controlled(store, Some(impl_id), pairs, control)? {
        Ok(DirectionalDiscoveryMatch::Excluded)
    } else {
        Ok(DirectionalDiscoveryMatch::Unresolved)
    }
}

/// A conservative contradiction search, not a second positive matcher.
/// The worklist represents a conjunction of required identity equations.
/// An unsupported equation is not a contradiction, and does not prevent a
/// later rigid equation from excluding the candidate. Captured request
/// terms are never reinterpreted as fresh impl binders.
fn certify_directional_disagreement(store: &TypeStore, impl_id: Option<&ImplId>, pairs: impl Iterator<Item = (TypeId, TypeId)>) -> bool {
    certify_directional_disagreement_controlled(store, impl_id, pairs, &mut DiscoveryControl::unbounded()).expect("unbounded discovery cannot stop")
}

fn certify_directional_disagreement_controlled(
    store: &TypeStore,
    impl_id: Option<&ImplId>,
    pairs: impl Iterator<Item = (TypeId, TypeId)>,
    control: &mut DiscoveryControl<'_>,
) -> Result<bool, DiscoveryStop> {
    use crate::static_value::StaticValueData;
    use StaticArgument::{Term, Value};
    let mut pending: Vec<_> = pairs.map(|(left, right)| (Term(left), Term(right), true)).collect();
    let mut seen = HashSet::new();
    let mut captured = HashMap::new();
    while let Some((left, right, bind)) = pending.pop() {
        control.step()?;
        if !seen.insert((left, right, bind)) {
            continue;
        }
        if bind
            && let Term(ty) = left
            && let TypeData::Parameter(parameter) = store.get(ty)
            && impl_id.is_some_and(|id| store.type_parameter(*parameter).owner == TypeParameterOwner::Impl(id.clone()))
        {
            if let Some(previous) = captured.get(parameter).copied() {
                pending.push((previous, right, false));
            } else {
                captured.insert(*parameter, right);
            }
            continue;
        }
        let value_form = |arg| match arg {
            Term(ty) => match store.get(ty) {
                TypeData::Exact(value) => Value(*value),
                _ => arg,
            },
            _ => arg,
        };
        let (left, right) = (value_form(left), value_form(right));
        if let (Value(left), Value(right)) = (left, right) {
            // Only scalar domains with representation-exact identity are
            // admitted here. Aggregate and type-form values may require
            // semantic normalization, even with unequal interned IDs.
            match (store.value_data(left), store.value_data(right)) {
                (Some(StaticValueData::Int(a)), Some(StaticValueData::Int(b))) if a != b => return Ok(true),
                (Some(StaticValueData::Bool(a)), Some(StaticValueData::Bool(b))) if a != b => return Ok(true),
                (Some(StaticValueData::Char(a)), Some(StaticValueData::Char(b))) if a != b => return Ok(true),
                (Some(StaticValueData::String(a)), Some(StaticValueData::String(b))) if a != b => return Ok(true),
                (Some(StaticValueData::Symbol(a)), Some(StaticValueData::Symbol(b))) if a != b => return Ok(true),
                _ => {}
            }
            continue;
        }
        let (Term(left), Term(right)) = (left, right) else { continue };
        let push = |pending: &mut Vec<_>, left, right| pending.push((Term(left), Term(right), bind));
        match (store.get(left), store.get(right)) {
            (TypeData::Nominal { declaration: a }, TypeData::Nominal { declaration: b }) if a != b => return Ok(true),
            (TypeData::ConstInt(a), TypeData::ConstInt(b)) if a != b => return Ok(true),
            // This comparison is identity, not subtyping. The outer receiver
            // equation already uses the impl's owner view. In a trait argument
            // a case can never equal a rigid nominal root, even its own.
            (TypeData::ExactCase { .. }, TypeData::Nominal { .. }) | (TypeData::Nominal { .. }, TypeData::ExactCase { .. }) => return Ok(true),
            (TypeData::ExactCase { .. }, TypeData::Applied { origin, .. }) | (TypeData::Applied { origin, .. }, TypeData::ExactCase { .. })
                if matches!(store.get(*origin), TypeData::Nominal { .. }) =>
            {
                return Ok(true);
            }
            (TypeData::ExactCase { variant: a, enum_type: at }, TypeData::ExactCase { variant: b, enum_type: bt }) => {
                if a != b {
                    return Ok(true);
                }
                push(&mut pending, *at, *bt);
            }
            (TypeData::Applied { origin: a, arguments: aa }, TypeData::Applied { origin: b, arguments: ba }) => {
                // Constructor injectivity is available for fixed nominal
                // applications, not for arbitrary type-level functions.
                if let (TypeData::Nominal { declaration: ad }, TypeData::Nominal { declaration: bd }) = (store.get(*a), store.get(*b)) {
                    if ad != bd || aa.len() != ba.len() {
                        return Ok(true);
                    }
                    pending.extend(aa.iter().zip(ba.iter()).map(|(&a, &b)| (a, b, bind)));
                }
            }
            (TypeData::Tuple(a), TypeData::Tuple(b)) if a.is_closed() && b.is_closed() => {
                if a.elements.len() != b.elements.len() {
                    return Ok(true);
                }
                for (a, b) in a.elements.iter().zip(b.elements.iter()) {
                    if a.label != b.label {
                        return Ok(true);
                    }
                    push(&mut pending, a.ty, b.ty);
                }
            }
            (TypeData::TypePack(a), TypeData::TypePack(b)) => {
                if a.len() != b.len() {
                    return Ok(true);
                }
                for (&a, &b) in a.iter().zip(b.iter()) {
                    push(&mut pending, a, b);
                }
            }
            (TypeData::LabeledTypePack(a), TypeData::LabeledTypePack(b)) => {
                if a.len() != b.len() {
                    return Ok(true);
                }
                for (a, b) in a.iter().zip(b.iter()) {
                    if a.label != b.label {
                        return Ok(true);
                    }
                    push(&mut pending, a.element, b.element);
                }
            }
            (TypeData::Record(a), TypeData::Record(b)) => {
                let (a, b) = (store.record_row(*a), store.record_row(*b));
                if matches!(a.tail, RecordRowTail::Closed) && matches!(b.tail, RecordRowTail::Closed) {
                    if a.fields.len() != b.fields.len() {
                        return Ok(true);
                    }
                    for (a, b) in a.fields.iter().zip(b.fields.iter()) {
                        if a.key != b.key {
                            return Ok(true);
                        }
                        push(&mut pending, a.ty, b.ty);
                    }
                }
            }
            _ => {}
        }
    }
    control.poll()?;
    Ok(false)
}

/// A rigid identity disagreement between two already-instantiated terms.
pub(crate) fn type_terms_definitively_distinct(store: &TypeStore, left: TypeId, right: TypeId) -> bool {
    certify_directional_disagreement(store, None, std::iter::once((left, right)))
}

/// Instantiated trait applications have no fresh binders. Unequal
/// canonical IDs alone do not refute an implication involving a projection
/// or an open argument.
pub(crate) fn trait_applications_definitively_distinct(store: &TypeStore, left: &TraitRef, right: &TraitRef) -> bool {
    left.declaration != right.declaration
        || left.arguments.len() != right.arguments.len()
        || certify_directional_disagreement(store, None, left.arguments.iter().copied().zip(right.arguments.iter().copied()))
}

/// Matches a selected inherent owner against its receiver view. A sum-root
/// head matches the enclosing application; an exact-case head still matches
/// the case itself. The original receiver remains available for `Self`.
pub fn match_inherent_impl_owner_head(
    store: &mut TypeStore,
    domain_head: TypeId,
    receiver_view: TypeId,
    impl_id: &ImplId,
    bindings: &mut HashMap<TypeParameterId, TypeId>,
) -> bool {
    let owner_view = match (store.get(domain_head), store.get(receiver_view)) {
        (TypeData::Nominal { .. } | TypeData::Applied { .. }, TypeData::ExactCase { enum_type, .. }) => *enum_type,
        _ => receiver_view,
    };
    match_impl_domain_head(store, domain_head, owner_view, impl_id, bindings)
}

/// Outcome of checking all constraints belonging to one inherent impl domain.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum ImplConstraintResult {
    /// Every domain constraint was proven.
    Satisfied,
    /// At least one domain constraint was refuted.
    NotApplicable,
    /// The available type information is insufficient for a judgment.
    Unknown(UnknownReason),
    /// The semantic relation query could not complete soundly.
    Blocked(BlockReason),
    /// The constraint crosses an explicit dynamic boundary.
    Dynamic(DynamicBoundaryObligation),
    /// The query was cancelled.
    Cancelled,
    /// The query exhausted a bounded resource.
    BudgetExceeded(BudgetReport),
    /// The semantic relation engine reported an internal failure.
    InternalFailure(String),
}

fn contains_unresolved_applicability_type(store: &TypeStore, ty: TypeId) -> bool {
    match store.get(ty) {
        TypeData::Parameter(_) | TypeData::SelfType(_) | TypeData::Lambda(_) => true,
        TypeData::Applied { origin, arguments } => {
            contains_unresolved_applicability_type(store, *origin)
                || arguments.iter().any(|argument| {
                    argument
                        .as_type_id()
                        .is_some_and(|argument| contains_unresolved_applicability_type(store, argument))
                })
        }
        TypeData::ExactCase { enum_type, .. } => contains_unresolved_applicability_type(store, *enum_type),
        TypeData::Union(members) | TypeData::Intersection(members) => members.iter().any(|&member| contains_unresolved_applicability_type(store, member)),
        TypeData::Tuple(elements) => elements
            .elements
            .iter()
            .any(|element| contains_unresolved_applicability_type(store, element.ty)),
        TypeData::Record(row) => store
            .record_row(*row)
            .fields
            .iter()
            .any(|field| contains_unresolved_applicability_type(store, field.ty)),
        TypeData::Callable(callable) => {
            callable
                .parameters
                .iter()
                .any(|parameter| contains_unresolved_applicability_type(store, parameter.ty))
                || contains_unresolved_applicability_type(store, callable.return_type)
        }
        _ => false,
    }
}

fn relation_to_impl_constraint_result(outcome: RelationOutcome) -> ImplConstraintResult {
    match outcome.normalize_refutation() {
        RelationOutcome::Proven { .. } => ImplConstraintResult::Satisfied,
        RelationOutcome::Refuted(_) => ImplConstraintResult::NotApplicable,
        RelationOutcome::DynamicBoundary(obligation) => ImplConstraintResult::Dynamic(obligation),
        RelationOutcome::Blocked(reason) => ImplConstraintResult::Blocked(reason),
        RelationOutcome::Cancelled => ImplConstraintResult::Cancelled,
        RelationOutcome::BudgetExceeded(report) => ImplConstraintResult::BudgetExceeded(report),
        RelationOutcome::InternalFailure(message) => ImplConstraintResult::InternalFailure(message),
    }
}

/// Checks whether an inherent impl domain's substituted generic constraints are satisfied.
pub fn check_impl_domain_constraints(
    store: &mut TypeStore,
    hierarchy: &dyn TypeHierarchy,
    domain: &InherentImplDomain,
    bindings: &HashMap<TypeParameterId, TypeId>,
    ambient_constraints: &[GenericConstraint],
) -> ImplConstraintResult {
    let mut budget = QueryBudget::default();
    let cancellation = CancellationToken::new();
    check_impl_domain_constraints_with_control(store, hierarchy, domain, bindings, ambient_constraints, &mut budget, &cancellation)
}

pub fn check_impl_domain_constraints_with_control(
    store: &mut TypeStore,
    hierarchy: &dyn TypeHierarchy,
    domain: &InherentImplDomain,
    bindings: &HashMap<TypeParameterId, TypeId>,
    ambient_constraints: &[GenericConstraint],
    budget: &mut QueryBudget,
    cancellation: &CancellationToken,
) -> ImplConstraintResult {
    check_impl_domain_constraints_at_depth(store, hierarchy, domain, bindings, ambient_constraints, budget, cancellation, 0, &mut 0, false)
}

fn check_impl_domain_constraints_at_depth(
    store: &mut TypeStore,
    hierarchy: &dyn TypeHierarchy,
    domain: &InherentImplDomain,
    bindings: &HashMap<TypeParameterId, TypeId>,
    ambient_constraints: &[GenericConstraint],
    budget: &mut QueryBudget,
    cancellation: &CancellationToken,
    depth: u64,
    peak: &mut u16,
    preserve_relation_pairs: bool,
) -> ImplConstraintResult {
    if cancellation.is_cancelled() {
        return ImplConstraintResult::Cancelled;
    }
    if depth > u64::from(budget.max_type_depth) {
        return ImplConstraintResult::BudgetExceeded(BudgetReport::new(
            crate::types::outcome::BudgetKind::TypeDepth,
            budget.max_type_depth.into(),
            depth,
        ));
    }
    *peak = (*peak).max(depth as u16);
    let mut subst = TypeSubstitution::new();
    for (&p, &t) in bindings {
        subst.bind_classified_term(store, p, t);
    }
    if let Some(signature) = &domain.generic_signature {
        use crate::types::fits::{Fit, FitStop, value_bindings_fit_with_control};
        match value_bindings_fit_with_control(
            store,
            hierarchy,
            &signature.parameters,
            &subst,
            budget,
            cancellation,
            depth + 1,
            peak,
            preserve_relation_pairs,
        ) {
            Ok(Fit::Yes) => {}
            Ok(Fit::No(_)) => return ImplConstraintResult::NotApplicable,
            Ok(Fit::Unknown) => return ImplConstraintResult::Unknown(UnknownReason::UnderconstrainedTypeVariable),
            Err(FitStop::Cancelled) => return ImplConstraintResult::Cancelled,
            Err(FitStop::BudgetExceeded(report)) => return ImplConstraintResult::BudgetExceeded(report),
            Err(FitStop::InternalFailure(message)) => return ImplConstraintResult::InternalFailure(message),
        }
    }

    for constraint in domain.constraints.iter() {
        if cancellation.is_cancelled() {
            return ImplConstraintResult::Cancelled;
        }
        match constraint {
            GenericConstraint::Subtype { lower, upper } => {
                let lower_ty = match lower {
                    TypeTerm::Canonical(ty) => subst.apply(store, *ty),
                    _ => return ImplConstraintResult::Blocked(BlockReason::InvalidAnnotation(DiagnosticCode::AnnotationUnresolved)),
                };
                let upper_ty = match upper {
                    TypeTerm::Canonical(ty) => subst.apply(store, *ty),
                    _ => return ImplConstraintResult::Blocked(BlockReason::InvalidAnnotation(DiagnosticCode::AnnotationUnresolved)),
                };

                if lower_ty == upper_ty {
                    continue;
                }
                match relation_to_impl_constraint_result(check_impl_constraint_relation(
                    store,
                    hierarchy,
                    lower_ty,
                    upper_ty,
                    budget,
                    cancellation,
                    depth,
                    peak,
                    preserve_relation_pairs,
                )) {
                    ImplConstraintResult::Satisfied => continue,
                    terminal @ (ImplConstraintResult::Dynamic(_)
                    | ImplConstraintResult::Blocked(_)
                    | ImplConstraintResult::Cancelled
                    | ImplConstraintResult::BudgetExceeded(_)
                    | ImplConstraintResult::InternalFailure(_)) => return terminal,
                    ImplConstraintResult::NotApplicable | ImplConstraintResult::Unknown(_) => {}
                }
                let mut proven = false;
                let mut ambient_blocked: Option<ImplConstraintResult> = None;
                if let TypeData::Parameter(_p) = store.get(lower_ty) {
                    for amb in ambient_constraints {
                        match amb {
                            GenericConstraint::Subtype {
                                lower: amb_lower,
                                upper: amb_upper,
                            } => {
                                if let (TypeTerm::Canonical(al), TypeTerm::Canonical(au)) = (amb_lower, amb_upper)
                                    && *al == lower_ty
                                {
                                    match relation_to_impl_constraint_result(check_impl_constraint_relation(
                                        store,
                                        hierarchy,
                                        *au,
                                        upper_ty,
                                        budget,
                                        cancellation,
                                        depth,
                                        peak,
                                        preserve_relation_pairs,
                                    )) {
                                        ImplConstraintResult::Satisfied => {
                                            proven = true;
                                            break;
                                        }
                                        terminal @ (ImplConstraintResult::Cancelled
                                        | ImplConstraintResult::BudgetExceeded(_)
                                        | ImplConstraintResult::InternalFailure(_)) => return terminal,
                                        other @ (ImplConstraintResult::Blocked(_) | ImplConstraintResult::Dynamic(_)) => {
                                            ambient_blocked.get_or_insert(other);
                                        }
                                        ImplConstraintResult::NotApplicable | ImplConstraintResult::Unknown(_) => {}
                                    }
                                }
                            }
                            GenericConstraint::Equivalent {
                                left: amb_left,
                                right: amb_right,
                            } => {
                                if let (TypeTerm::Canonical(al), TypeTerm::Canonical(ar)) = (amb_left, amb_right) {
                                    for candidate in [(*al == lower_ty).then_some(*ar), (*ar == lower_ty).then_some(*al)].into_iter().flatten() {
                                        match relation_to_impl_constraint_result(check_impl_constraint_relation(
                                            store,
                                            hierarchy,
                                            candidate,
                                            upper_ty,
                                            budget,
                                            cancellation,
                                            depth,
                                            peak,
                                            preserve_relation_pairs,
                                        )) {
                                            ImplConstraintResult::Satisfied => {
                                                proven = true;
                                                break;
                                            }
                                            terminal @ (ImplConstraintResult::Cancelled
                                            | ImplConstraintResult::BudgetExceeded(_)
                                            | ImplConstraintResult::InternalFailure(_)) => return terminal,
                                            other @ (ImplConstraintResult::Blocked(_) | ImplConstraintResult::Dynamic(_)) => {
                                                ambient_blocked.get_or_insert(other);
                                            }
                                            ImplConstraintResult::NotApplicable | ImplConstraintResult::Unknown(_) => {}
                                        }
                                    }
                                    if proven {
                                        break;
                                    }
                                }
                            }
                            GenericConstraint::Conforms { .. } => {}
                        }
                    }
                }
                if !proven {
                    if let Some(blocked) = ambient_blocked {
                        return blocked;
                    }
                    return if contains_unresolved_applicability_type(store, lower_ty) || contains_unresolved_applicability_type(store, upper_ty) {
                        ImplConstraintResult::Unknown(UnknownReason::UnderconstrainedTypeVariable)
                    } else {
                        ImplConstraintResult::NotApplicable
                    };
                }
            }
            GenericConstraint::Equivalent { left, right } => {
                let left_ty = match left {
                    TypeTerm::Canonical(ty) => subst.apply(store, *ty),
                    _ => return ImplConstraintResult::Blocked(BlockReason::InvalidAnnotation(DiagnosticCode::AnnotationUnresolved)),
                };
                let right_ty = match right {
                    TypeTerm::Canonical(ty) => subst.apply(store, *ty),
                    _ => return ImplConstraintResult::Blocked(BlockReason::InvalidAnnotation(DiagnosticCode::AnnotationUnresolved)),
                };
                if left_ty == right_ty {
                    continue;
                }
                let mut proven = false;
                for amb in ambient_constraints {
                    if let GenericConstraint::Equivalent { left: al, right: ar } = amb {
                        if let (TypeTerm::Canonical(l), TypeTerm::Canonical(r)) = (al, ar) {
                            if (*l == left_ty && *r == right_ty) || (*l == right_ty && *r == left_ty) {
                                proven = true;
                                break;
                            }
                        }
                    }
                }
                if !proven {
                    return if contains_unresolved_applicability_type(store, left_ty) || contains_unresolved_applicability_type(store, right_ty) {
                        ImplConstraintResult::Unknown(UnknownReason::UnderconstrainedTypeVariable)
                    } else {
                        ImplConstraintResult::NotApplicable
                    };
                }
            }
            GenericConstraint::Conforms { subject, trait_ref } => {
                let subject_ty = match subject {
                    TypeTerm::Canonical(ty) => subst.apply(store, *ty),
                    _ => return ImplConstraintResult::Blocked(BlockReason::InvalidAnnotation(DiagnosticCode::AnnotationUnresolved)),
                };
                // Trait arguments mention impl parameters too (`T |= Add<T>`),
                // so they bind through the same head substitution.
                let trait_ref = crate::traits::TraitRef::new(
                    trait_ref.declaration.clone(),
                    trait_ref.arguments.iter().map(|&argument| subst.apply(store, argument)).collect::<Vec<_>>(),
                );
                let mut proven = false;
                for amb in ambient_constraints {
                    if let GenericConstraint::Conforms {
                        subject: TypeTerm::Canonical(s),
                        trait_ref: amb_trait,
                    } = amb
                        && *s == subject_ty
                        && *amb_trait == trait_ref
                    {
                        proven = true;
                        break;
                    }
                }
                if !proven {
                    return ImplConstraintResult::NotApplicable;
                }
            }
        }
    }
    ImplConstraintResult::Satisfied
}

fn check_impl_constraint_relation(
    store: &mut TypeStore,
    hierarchy: &dyn TypeHierarchy,
    lower: TypeId,
    upper: TypeId,
    budget: &mut QueryBudget,
    cancellation: &CancellationToken,
    depth: u64,
    peak: &mut u16,
    preserve_relation_pairs: bool,
) -> RelationOutcome {
    if !preserve_relation_pairs {
        budget.begin_relation_query();
    }
    // The domain entry already checked this coordinate.
    crate::types::relation::check_subtype_nested(store, hierarchy, lower, upper, budget, cancellation, depth as u16, peak)
}

/// Checks applicability of an inherent impl domain to a receiver and owner view.
pub fn check_impl_domain_applicability(
    store: &mut TypeStore,
    hierarchy: &dyn TypeHierarchy,
    domain: &InherentImplDomain,
    receiver: TypeId,
    owner_view: TypeId,
    ambient_constraints: &[GenericConstraint],
) -> ImplApplicabilityResult {
    let mut budget = QueryBudget::default();
    let cancellation = CancellationToken::new();
    check_impl_domain_applicability_with_control(store, hierarchy, domain, receiver, owner_view, ambient_constraints, &mut budget, &cancellation)
}

#[allow(clippy::too_many_arguments)]
pub fn check_impl_domain_applicability_with_control(
    store: &mut TypeStore,
    hierarchy: &dyn TypeHierarchy,
    domain: &InherentImplDomain,
    receiver: TypeId,
    owner_view: TypeId,
    ambient_constraints: &[GenericConstraint],
    budget: &mut QueryBudget,
    cancellation: &CancellationToken,
) -> ImplApplicabilityResult {
    check_impl_domain_applicability_at_depth(
        store,
        hierarchy,
        domain,
        receiver,
        owner_view,
        ambient_constraints,
        budget,
        cancellation,
        0,
        &mut 0,
        false,
    )
}

fn check_impl_domain_applicability_at_depth(
    store: &mut TypeStore,
    hierarchy: &dyn TypeHierarchy,
    domain: &InherentImplDomain,
    receiver: TypeId,
    owner_view: TypeId,
    ambient_constraints: &[GenericConstraint],
    budget: &mut QueryBudget,
    cancellation: &CancellationToken,
    depth: u64,
    peak: &mut u16,
    preserve_relation_pairs: bool,
) -> ImplApplicabilityResult {
    let mut bindings = HashMap::new();
    if !match_inherent_impl_owner_head(store, domain.head_type, owner_view, &domain.impl_id, &mut bindings) {
        return ImplApplicabilityResult::NotApplicable;
    }

    match check_impl_domain_constraints_at_depth(
        store,
        hierarchy,
        domain,
        &bindings,
        ambient_constraints,
        budget,
        cancellation,
        depth,
        peak,
        preserve_relation_pairs,
    ) {
        ImplConstraintResult::Satisfied => {}
        ImplConstraintResult::NotApplicable => return ImplApplicabilityResult::NotApplicable,
        ImplConstraintResult::Unknown(reason) => return ImplApplicabilityResult::Unknown(reason),
        ImplConstraintResult::Blocked(reason) => return ImplApplicabilityResult::Blocked(reason),
        ImplConstraintResult::Dynamic(obligation) => return ImplApplicabilityResult::Dynamic(obligation),
        ImplConstraintResult::Cancelled => return ImplApplicabilityResult::Cancelled,
        ImplConstraintResult::BudgetExceeded(report) => return ImplApplicabilityResult::BudgetExceeded(report),
        ImplConstraintResult::InternalFailure(message) => return ImplApplicabilityResult::InternalFailure(message),
    }

    let mut env = TypeEnvironment::new();
    for (&p, &t) in &bindings {
        bind_classified_environment_term(store, &mut env, p, t);
    }
    env.bind_self(owner_view).expect("new type environment is mutable");

    ImplApplicabilityResult::Applicable(InherentImplSpecialization {
        impl_id: domain.impl_id.clone(),
        receiver,
        owner_view,
        bindings: bindings.into(),
        environment: env,
        conformance_provenance: None,
    })
}

/// Explicit semantic authorities needed to turn a satisfied conditional impl
/// constraint into proof provenance. No runtime environment or caller slot is
/// represented here.
pub struct ConditionalImplProofContext<'a> {
    pub lexical_evidence: Option<&'a crate::generic_evidence::GenericEvidenceEnvironment>,
    pub conformance_index: Option<&'a ConformanceIndex>,
    pub witness_plans: Option<&'a ConformanceWitnessPlans>,
    pub trait_surfaces: Option<&'a TraitSurfaceTable>,
    pub derived_rules: Option<&'a crate::derived_conformance::DerivedConformanceRuleIndex>,
    pub declarations: Option<&'a DeclarationTypeTable>,
}

/// Checks conditional applicability while retaining the proof source for each
/// impl conformance constraint. The head substitution is still established by
/// `check_impl_domain_applicability`; this function only replaces its legacy
/// ambient-only conformance gate with the canonical proof query and attaches
/// those exact results to the same applicability product.
pub fn check_impl_domain_applicability_with_proofs(
    store: &mut TypeStore,
    hierarchy: &dyn TypeHierarchy,
    domain: &InherentImplDomain,
    receiver: TypeId,
    owner_view: TypeId,
    ambient_constraints: &[GenericConstraint],
    proof_context: &ConditionalImplProofContext<'_>,
) -> ImplApplicabilityResult {
    let mut budget = QueryBudget::default();
    let cancellation = CancellationToken::new();
    check_impl_domain_applicability_with_proofs_with_control(
        store,
        hierarchy,
        domain,
        receiver,
        owner_view,
        ambient_constraints,
        proof_context,
        &mut budget,
        &cancellation,
    )
}

#[allow(clippy::too_many_arguments)]
pub fn check_impl_domain_applicability_with_proofs_with_control(
    store: &mut TypeStore,
    hierarchy: &dyn TypeHierarchy,
    domain: &InherentImplDomain,
    receiver: TypeId,
    owner_view: TypeId,
    ambient_constraints: &[GenericConstraint],
    proof_context: &ConditionalImplProofContext<'_>,
    budget: &mut QueryBudget,
    cancellation: &CancellationToken,
) -> ImplApplicabilityResult {
    let mut applicability_domain = domain.clone();
    applicability_domain.constraints = domain
        .constraints
        .iter()
        .filter(|constraint| !matches!(constraint, GenericConstraint::Conforms { .. } | GenericConstraint::Equivalent { .. }))
        .cloned()
        .collect::<Vec<_>>()
        .into_boxed_slice();
    let mut specialization = match check_impl_domain_applicability_with_control(
        store,
        hierarchy,
        &applicability_domain,
        receiver,
        owner_view,
        ambient_constraints,
        budget,
        cancellation,
    ) {
        ImplApplicabilityResult::Applicable(specialization) => specialization,
        other => return other,
    };

    if let Some(signature) = domain.generic_signature.as_ref() {
        if signature.owner != TypeParameterOwner::Impl(domain.impl_id.clone()) {
            return ImplApplicabilityResult::InternalFailure("conditional impl generic signature has the wrong owner".into());
        }
        // Inside the impl's own bodies a receiver such as `Owner<K>` names the
        // impl's rigid binder itself; head matching leaves that identity
        // unbound. Bind it to itself so lexical evidence discharges its bounds.
        let mut mentioned = HashSet::new();
        collect_impl_params_in_type(store, receiver, &domain.impl_id, &mut mentioned);
        for &parameter in signature.parameters.iter() {
            if !specialization.bindings.contains_key(&parameter)
                && mentioned.contains(&parameter)
                && let Some(form) = store.find_parameter_form(parameter)
                && (specialization.bindings.insert_source(parameter, form).is_err() || specialization.environment.bind_param(parameter, form).is_err())
            {
                return ImplApplicabilityResult::Unknown(UnknownReason::UnderconstrainedTypeVariable);
            }
        }
        if signature.parameters.iter().any(|parameter| !specialization.bindings.contains_key(parameter)) {
            return ImplApplicabilityResult::Unknown(UnknownReason::UnderconstrainedTypeVariable);
        }
    }

    let mut substitution = TypeSubstitution::new();
    for (&parameter, &ty) in &specialization.bindings {
        substitution.bind_classified_term(store, parameter, ty);
    }
    let mut provenance = Vec::new();
    for constraint in domain.constraints.iter() {
        let GenericConstraint::Conforms { subject, trait_ref } = constraint else {
            continue;
        };
        let subject = match subject {
            TypeTerm::Canonical(ty) => TypeTerm::Canonical(substitution.apply(store, *ty)),
            TypeTerm::SelfType(self_ty) => TypeTerm::SelfType(self_ty.clone()),
            TypeTerm::Infer(_) => return ImplApplicabilityResult::Blocked(BlockReason::InvalidAnnotation(DiagnosticCode::AnnotationUnresolved)),
        };
        // A projection subject such as `<Temperature as PointKind>::Difference`
        // is proven against its normalized type. The binding key keeps the
        // substituted projection so runtime recipe lookup matches the callee's
        // evidence slots.
        let (proof_subject, normalization_terminal) = match &subject {
            TypeTerm::Canonical(ty) if matches!(store.get(*ty), crate::types::TypeData::AssociatedProjection(_)) => {
                match normalize_applicability_subject(store, hierarchy, *ty, proof_context) {
                    Ok(normalized) => (TypeTerm::Canonical(normalized), None),
                    // The raw projection stays queryable for lexical assumptions,
                    // but an unfinished normalization must never read as absence.
                    Err(terminal) => (subject.clone(), Some(terminal)),
                }
            }
            other => (other.clone(), None),
        };
        let arguments = trait_ref
            .arguments
            .iter()
            .map(|&argument| substitution.apply(store, argument))
            .collect::<Vec<_>>();
        let instantiated_trait_ref = TraitRef::new(trait_ref.declaration.clone(), arguments.into_boxed_slice());
        let proof = crate::generic_evidence::query_generic_conformance_proof(
            &proof_subject,
            &instantiated_trait_ref,
            proof_context.lexical_evidence,
            proof_context.conformance_index,
            proof_context.witness_plans,
            proof_context.trait_surfaces,
            proof_context.derived_rules,
            proof_context.declarations,
            Some(hierarchy),
            Some(store),
        );
        let key = crate::generic_evidence::GenericConformanceKey::new(subject, instantiated_trait_ref);
        if let Some(terminal) = normalization_terminal
            && !proof.is_proven()
        {
            return terminal;
        }
        let source = match proof {
            crate::generic_evidence::GenericConformanceProof::Proven(crate::generic_evidence::GenericConformanceEvidence::Exact(evidence)) => {
                crate::checker::analysis::GenericCallConformanceSource::Exact { evidence }
            }
            crate::generic_evidence::GenericConformanceProof::Proven(crate::generic_evidence::GenericConformanceEvidence::Assumed(assumed)) => {
                if !assumed.has_direct_runtime_authority() && !matches!(assumed.origin, crate::generic_evidence::AssumedConformanceOrigin::Packed) {
                    return ImplApplicabilityResult::Blocked(BlockReason::SuppressedDependency);
                }
                crate::checker::analysis::GenericCallConformanceSource::Forwarded {
                    caller_conformance: assumed.key,
                }
            }
            crate::generic_evidence::GenericConformanceProof::Proven(crate::generic_evidence::GenericConformanceEvidence::Derived(evidence)) => {
                crate::checker::analysis::GenericCallConformanceSource::Derived { evidence }
            }
            crate::generic_evidence::GenericConformanceProof::Proven(crate::generic_evidence::GenericConformanceEvidence::CompilerDerived(evidence)) => {
                crate::checker::analysis::GenericCallConformanceSource::CompilerDerived { evidence }
            }
            // `Missing` is the closed-world negative of the conformance query.
            // Its subjects are canonical types and rigid parameters, which carry
            // no inference variables, and the lexical evidence is the complete
            // assumption set. Open or unfinished subjects (unnormalized
            // projections) arrive here as terminal states instead; see
            // `normalize_applicability_subject`.
            crate::generic_evidence::GenericConformanceProof::Missing => return ImplApplicabilityResult::NotApplicable,
            crate::generic_evidence::GenericConformanceProof::Ambiguous(evidence) => return ImplApplicabilityResult::Ambiguous(evidence),
            crate::generic_evidence::GenericConformanceProof::Incomplete(impl_id) => return ImplApplicabilityResult::Incomplete(impl_id),
            crate::generic_evidence::GenericConformanceProof::CoherenceConflict(impls) => return ImplApplicabilityResult::CoherenceConflict(impls),
            crate::generic_evidence::GenericConformanceProof::Unknown(reason) => return ImplApplicabilityResult::Unknown(reason),
            crate::generic_evidence::GenericConformanceProof::Blocked(reason) => return ImplApplicabilityResult::Blocked(reason),
            crate::generic_evidence::GenericConformanceProof::Dynamic(obligation) => return ImplApplicabilityResult::Dynamic(obligation),
            crate::generic_evidence::GenericConformanceProof::Cancelled => return ImplApplicabilityResult::Cancelled,
            crate::generic_evidence::GenericConformanceProof::BudgetExceeded(report) => return ImplApplicabilityResult::BudgetExceeded(report),
            crate::generic_evidence::GenericConformanceProof::InternalFailure(message) => {
                return ImplApplicabilityResult::InternalFailure(message.to_string());
            }
        };
        provenance.push(crate::checker::analysis::GenericCallConformanceBinding {
            callee_conformance: key,
            source,
        });
    }
    // Associated specializations such as `Output = T` arrive as equivalence
    // constraints. Their projection side only becomes comparable after
    // normalization through the same evidence the conformance proofs used.
    for constraint in domain.constraints.iter() {
        let GenericConstraint::Equivalent { left, right } = constraint else {
            continue;
        };
        let (TypeTerm::Canonical(left), TypeTerm::Canonical(right)) = (left, right) else {
            return ImplApplicabilityResult::Blocked(BlockReason::InvalidAnnotation(DiagnosticCode::AnnotationUnresolved));
        };
        let left_ty = substitution.apply(store, *left);
        let right_ty = substitution.apply(store, *right);
        if left_ty == right_ty {
            continue;
        }
        let left_norm = match normalize_applicability_subject(store, hierarchy, left_ty, proof_context) {
            Ok(ty) => ty,
            Err(terminal) => return terminal,
        };
        let right_norm = match normalize_applicability_subject(store, hierarchy, right_ty, proof_context) {
            Ok(ty) => ty,
            Err(terminal) => return terminal,
        };
        if left_norm == right_norm {
            continue;
        }
        let proven = ambient_constraints.iter().any(|ambient| {
            let GenericConstraint::Equivalent {
                left: TypeTerm::Canonical(al),
                right: TypeTerm::Canonical(ar),
            } = ambient
            else {
                return false;
            };
            [(left_ty, right_ty), (left_norm, right_norm)]
                .iter()
                .any(|&(l, r)| (*al == l && *ar == r) || (*al == r && *ar == l))
        });
        if !proven {
            return if contains_unresolved_applicability_type(store, left_norm) || contains_unresolved_applicability_type(store, right_norm) {
                ImplApplicabilityResult::Unknown(UnknownReason::UnderconstrainedTypeVariable)
            } else {
                ImplApplicabilityResult::NotApplicable
            };
        }
    }
    specialization.conformance_provenance = Some(provenance.into_boxed_slice());
    ImplApplicabilityResult::Applicable(specialization)
}

/// Normalizes an associated-projection proof subject with the same evidence
/// the conformance proof uses. Unresolvable projections stay as written.
fn normalize_applicability_subject(
    store: &mut TypeStore,
    hierarchy: &dyn TypeHierarchy,
    ty: TypeId,
    proof_context: &ConditionalImplProofContext<'_>,
) -> Result<TypeId, ImplApplicabilityResult> {
    let (Some(trait_surfaces), Some(declarations)) = (proof_context.trait_surfaces, proof_context.declarations) else {
        return Ok(ty);
    };
    let empty_evidence = crate::generic_evidence::GenericEvidenceEnvironment::default();
    let mut budget = QueryBudget::default();
    let cancel = CancellationToken::new();
    let mut context = crate::types::ProjectionNormalizationContext::new(
        crate::types::ProjectionNormalizationMode::Generic {
            evidence: proof_context.lexical_evidence.unwrap_or(&empty_evidence),
            conformance_index: proof_context.conformance_index,
            witness_plans: proof_context.witness_plans,
            trait_surfaces,
            derived_rules: proof_context.derived_rules,
            declarations,
            hierarchy,
        },
        &mut budget,
        &cancel,
    );
    use crate::types::projection::ProjectionNormalizationResult as Normalization;
    match crate::types::normalize_type(store, ty, &mut context) {
        Normalization::Normalized(normalized) | Normalization::Symbolic(normalized) => Ok(normalized),
        // Every unfinished normalization is an unresolved subject. Falling back
        // to the raw projection here would let an open projection query read
        // as an unconditional absence.
        Normalization::Incomplete => Err(ImplApplicabilityResult::Unknown(UnknownReason::UnderconstrainedTypeVariable)),
        Normalization::Unknown(reason) => Err(ImplApplicabilityResult::Unknown(reason)),
        Normalization::Blocked(reason) => Err(ImplApplicabilityResult::Blocked(reason)),
        Normalization::Dynamic(obligation) => Err(ImplApplicabilityResult::Dynamic(obligation)),
        Normalization::Ambiguous(impls) => Err(ImplApplicabilityResult::CoherenceConflict(impls)),
        Normalization::Recursive => Err(ImplApplicabilityResult::Blocked(BlockReason::RecursiveFixpoint)),
        Normalization::Cancelled => Err(ImplApplicabilityResult::Cancelled),
        Normalization::BudgetExceeded(report) => Err(ImplApplicabilityResult::BudgetExceeded(report)),
        Normalization::InternalFailure(message) => Err(ImplApplicabilityResult::InternalFailure(message.into_string())),
    }
}

fn target_reference_decl(resolver: &dyn TypeResolver, module: &ModuleId, expr: &TypeAnnotationExpr) -> Option<DeclarationId> {
    match expr {
        TypeAnnotationExpr::Reference(ref_expr) => {
            let members: Vec<String> = ref_expr.members.iter().map(|m| m.name.clone()).collect();
            resolver.resolve_type_name(module, &ref_expr.root, &members)
        }
        TypeAnnotationExpr::Application { origin, .. } => target_reference_decl(resolver, module, &origin.expr),
        _ => None,
    }
}

/// Resolves the target of an `impl` statement.
pub fn resolve_inherent_impl_target(
    ctx: &mut CheckingContext<'_>,
    impl_id: &ImplId,
    impl_def: &ImplDef,
) -> Result<ResolvedInherentImplTarget, Vec<SemanticDiagnostic>> {
    let mut diagnostics = Vec::new();
    let source = SemanticSourceSpan::new(ctx.current_module.clone(), impl_def.range);

    let formation_site = TypeFormationSite::module(ctx.current_module.clone());
    let impl_generic_signature = if impl_def.generic_parameters.is_empty() && impl_def.where_clause.is_none() {
        None
    } else if let TypeFormationOutcome::Ready(sig) = resolve_generic_signature(
        ctx.store,
        ctx.declarations,
        &ctx.resolver,
        &formation_site,
        TypeParameterOwner::Impl(impl_id.clone()),
        GenericBinderSite::Impl,
        &impl_def.generic_parameters,
        impl_def.where_clause.as_ref(),
        &mut diagnostics,
    ) {
        Some(sig)
    } else {
        None
    };

    let mut impl_type_parameter_ids = Vec::new();
    let mut impl_type_parameter_map: HashMap<String, TypeLevelBinding> = HashMap::new();
    if let Some(signature) = &impl_generic_signature {
        impl_type_parameter_ids.extend(signature.parameters.iter().copied());
        for (parameter, &id) in impl_def.generic_parameters.iter().zip(signature.parameters.iter()) {
            impl_type_parameter_map.insert(parameter.name.clone(), type_level_binding_for_parameter(ctx.store, id));
        }
    }

    let constraints = impl_generic_signature.as_ref().map(|s| s.constraints.to_vec()).unwrap_or_default();

    let parent_resolver = ctx.resolver.clone();
    let impl_resolver = ScopedTypeResolver {
        parent: &parent_resolver,
        type_parameters: impl_type_parameter_map.clone(),
    };

    // Intrinsic structural kinds have source declarations so their type members
    // retain canonical owner identity. They are not proper value types, so admit
    // only type-member declarations here and use a kind-correct structural term
    // as the inert target head consumed by the existing contribution product.
    if let TypeAnnotationExpr::Reference(reference) = &impl_def.target.expr
        && let Some(owner) = ctx.resolver.resolve_type_name(
            &ctx.current_module,
            &reference.root,
            &reference.members.iter().map(|member| member.name.clone()).collect::<Vec<_>>(),
        )
        && let Some(kind) = ctx.declarations.intrinsic_static_domain_kind(&owner)
    {
        if owner.module != impl_id.module {
            diagnostics.push(SemanticDiagnostic::error_in(
                ctx.current_module.clone(),
                DiagnosticCode::ImplForeignTarget,
                format!("cannot define intrinsic type members for foreign structural domain `{}`", owner.name),
                impl_def.target.range,
            ));
            return Err(diagnostics);
        }
        if impl_generic_signature.is_some()
            || impl_def.members.iter().any(|member| {
                !matches!(member, ImplMember::TypeMember(definition) if definition.implementation == telos_common::modifier::ImplementationKind::Intrinsic)
            })
        {
            diagnostics.push(SemanticDiagnostic::error_in(
                ctx.current_module.clone(),
                DiagnosticCode::ImplSpecializedTargetUnsupported,
                "structural kind declarations may contain only non-generic intrinsic type members",
                impl_def.range,
            ));
            return Err(diagnostics);
        }
        let target_type = match kind {
            KindId::TYPE_PACK => ctx.store.type_pack(Box::new([])).ok(),
            KindId::LABELED_TYPE_PACK => ctx.store.labeled_type_pack(Box::new([])).ok(),
            KindId::COMPLETE_TYPE_PACK => {
                let positionals = ctx.store.type_pack(Box::new([])).ok();
                let labeled = ctx.store.labeled_type_pack(Box::new([])).ok();
                positionals
                    .zip(labeled)
                    .and_then(|(positionals, labeled)| ctx.store.complete_type_pack(positionals, labeled).ok())
            }
            KindId::RECORD_ROW => {
                let row = ctx.store.record_row_checked(Vec::new(), RecordRowTail::Closed).ok();
                row.map(|row| ctx.store.record_type(row)).map(|empty_record| {
                    let owner = universe_declaration(UniverseKey::Record);
                    let selector = crate::types::type_member::TypeMemberSelector::named("Fields");
                    ctx.store.type_member_projection(
                        crate::types::type_member::TypeLevelProjection {
                            subject: crate::types::type_member::ProjectionSubject::Type(empty_record),
                            selector,
                            arguments: Box::new([]),
                            source_declaration: Some(crate::types::type_member::TypeMemberDeclarationId::new(
                                owner,
                                crate::types::type_member::TypeMemberSelector::named("Fields"),
                            )),
                            viewer: None,
                        },
                        KindId::RECORD_ROW,
                    )
                })
            }
            _ => None,
        };
        let Some(target_type) = target_type else {
            diagnostics.push(SemanticDiagnostic::error_in(
                ctx.current_module.clone(),
                DiagnosticCode::ImplTargetNotNominal,
                "intrinsic structural kind has no canonical target form",
                impl_def.target.range,
            ));
            return Err(diagnostics);
        };
        return Ok(ResolvedInherentImplTarget {
            id: impl_id.clone(),
            target: InherentImplTarget::Declaration(owner),
            target_type,
            generic_signature: impl_generic_signature,
            applicability: InherentImplApplicability::Unconditional,
            source,
            diagnostics: diagnostics.into_boxed_slice(),
        });
    }

    // 3. Resolve target type annotation
    // Check for exact enum case target syntax
    if let TypeAnnotationExpr::ExactEnumCase {
        enum_target,
        variant_name,
        variant_name_range,
        generic_arguments,
        payload_shape,
        range,
    } = &impl_def.target.expr
    {
        let knowledge = resolve_type_annotation(ctx.store, ctx.declarations, &impl_resolver, &formation_site, enum_target, &mut diagnostics);
        let TypeKnowledge::Known(evidence) = knowledge else {
            diagnostics.push(SemanticDiagnostic::error_in(
                ctx.current_module.clone(),
                DiagnosticCode::ImplTargetNotNominal,
                "inherent impl target enum must be a nominal type declaration",
                enum_target.range,
            ));
            return Err(diagnostics);
        };
        let enum_ty = evidence.ty();
        let (enum_decl, enum_args) = match ctx.store.get(enum_ty).clone() {
            TypeData::Nominal { declaration } => (declaration, Vec::new()),
            TypeData::Applied { origin, arguments } => {
                let orig_decl = match ctx.store.get(origin) {
                    TypeData::Nominal { declaration } => declaration.clone(),
                    _ => {
                        diagnostics.push(SemanticDiagnostic::error_in(
                            ctx.current_module.clone(),
                            DiagnosticCode::ImplTargetNotNominal,
                            "inherent impl target enum must be a nominal type declaration",
                            enum_target.range,
                        ));
                        return Err(diagnostics);
                    }
                };
                (orig_decl, arguments.into_vec())
            }
            _ => {
                diagnostics.push(SemanticDiagnostic::error_in(
                    ctx.current_module.clone(),
                    DiagnosticCode::ImplTargetNotNominal,
                    "inherent impl target enum must be a nominal type declaration",
                    enum_target.range,
                ));
                return Err(diagnostics);
            }
        };

        // Same-module check
        if enum_decl.module != impl_id.module {
            diagnostics.push(SemanticDiagnostic::error_in(
                ctx.current_module.clone(),
                DiagnosticCode::ImplForeignTarget,
                format!(
                    "cannot define inherent impl for foreign declaration `{}` in module `{}`",
                    enum_decl.name, enum_decl.module
                ),
                enum_target.range,
            ));
            return Err(diagnostics);
        }

        // Type alias check
        if ctx.resolver.resolve_alias_form(&enum_decl).is_some() {
            diagnostics.push(SemanticDiagnostic::error_in(
                ctx.current_module.clone(),
                DiagnosticCode::ImplTargetTypeAlias,
                format!("cannot define inherent impl for type alias `{}`", enum_decl.name),
                enum_target.range,
            ));
            return Err(diagnostics);
        }

        // Must be an enum declaration
        let Some(enum_info) = ctx.enum_info(&enum_decl) else {
            diagnostics.push(SemanticDiagnostic::error_in(
                ctx.current_module.clone(),
                DiagnosticCode::ImplTargetNotNominal,
                format!("declaration `{}` is not an enum declaration", enum_decl.name),
                enum_target.range,
            ));
            return Err(diagnostics);
        };
        let enum_info = enum_info.clone();

        // Derive selector and VariantId
        let selector = telos_ast::selector::selector_from_exact_case_target(variant_name, payload_shape.as_ref());
        let variant_id = VariantId::new(enum_decl.clone(), selector.clone());

        // Check if variant exists
        let variant_info = ctx.variant_info(&variant_id).cloned();
        if variant_info.is_none() && !enum_info.variants.contains(&variant_id) {
            diagnostics.push(SemanticDiagnostic::error_in(
                ctx.current_module.clone(),
                DiagnosticCode::EnumRequirementMissing,
                format!("enum `{}` has no variant matching `{}`", enum_decl.name, selector.encode()),
                *variant_name_range,
            ));
            return Err(diagnostics);
        }

        let enum_decl_sig = ctx.declaration_generic_signature(&enum_decl);
        let empty_params: [TypeParameterId; 0] = [];
        let decl_params = enum_decl_sig.as_ref().map_or(&empty_params[..], |s| &s.parameters);
        let variant_constructor_sig = variant_info
            .as_ref()
            .and_then(|v| v.constructor.as_ref().and_then(|c| c.generic_signature.as_ref()));
        let variant_params = variant_constructor_sig.map_or(&empty_params[..], |s| &s.parameters);

        if enum_args.len() != decl_params.len() {
            diagnostics.push(SemanticDiagnostic::error_in(
                ctx.current_module.clone(),
                DiagnosticCode::ImplSpecializedTargetUnsupported,
                format!(
                    "generic arity mismatch for enum `{}` in exact-case target: expected {} arguments, got {}",
                    enum_decl.name,
                    decl_params.len(),
                    enum_args.len()
                ),
                enum_target.range,
            ));
            return Err(diagnostics);
        }

        if generic_arguments.len() != variant_params.len() {
            diagnostics.push(SemanticDiagnostic::error_in(
                ctx.current_module.clone(),
                DiagnosticCode::ImplSpecializedTargetUnsupported,
                format!(
                    "generic arity mismatch for variant `{}` in exact-case target: expected {} arguments, got {}",
                    variant_id.selector.encode(),
                    variant_params.len(),
                    generic_arguments.len()
                ),
                *range,
            ));
            return Err(diagnostics);
        }

        // Collect used impl params in target head
        let mut used_impl_params = HashSet::new();
        for arg_ty in &enum_args {
            if let Some(arg_ty) = arg_ty.as_type_id() {
                collect_impl_params_in_type(ctx.store, arg_ty, impl_id, &mut used_impl_params);
            }
        }

        let mut var_arg_types = Vec::new();
        for gen_arg_syntax in generic_arguments.iter() {
            let gen_arg_res = resolve_type_annotation(ctx.store, ctx.declarations, &impl_resolver, &formation_site, gen_arg_syntax, &mut diagnostics);
            let TypeKnowledge::Known(arg_ev) = gen_arg_res else {
                diagnostics.push(SemanticDiagnostic::error_in(
                    ctx.current_module.clone(),
                    DiagnosticCode::ImplSpecializedTargetUnsupported,
                    "invalid generic argument in exact case impl target",
                    gen_arg_syntax.range,
                ));
                return Err(diagnostics);
            };
            var_arg_types.push(arg_ev.ty());
            collect_impl_params_in_type(ctx.store, arg_ev.ty(), impl_id, &mut used_impl_params);
        }

        // Check for unused impl parameters
        for &impl_param in &impl_type_parameter_ids {
            if !used_impl_params.contains(&impl_param) {
                let p_name = &ctx.store.type_parameter(impl_param).name;
                diagnostics.push(SemanticDiagnostic::error_in(
                    ctx.current_module.clone(),
                    DiagnosticCode::ImplUnusedTypeParameter,
                    format!("type parameter `{}` is not used in inherent impl target", p_name),
                    impl_def.range,
                ));
                return Err(diagnostics);
            }
        }

        let total_target_params = decl_params.len() + variant_params.len();
        let target_type = match ctx.store.exact_case_type(&variant_id, enum_ty) {
            Ok(target_type) => target_type,
            Err(_) => variant_info.as_ref().map_or(enum_ty, |v| v.exact_case_template),
        };

        // Check if covering bijection or conditional
        let is_covering_bijection = constraints.is_empty()
            && total_target_params == impl_type_parameter_ids.len()
            && enum_args.iter().all(|a| a.as_type_id().is_some_and(|a| matches!(ctx.store.get(a), TypeData::Parameter(p) if matches!(&ctx.store.type_parameter(*p).owner, TypeParameterOwner::Impl(id) if id == impl_id))))
            && var_arg_types.iter().all(|&a| matches!(ctx.store.get(a), TypeData::Parameter(p) if matches!(&ctx.store.type_parameter(*p).owner, TypeParameterOwner::Impl(id) if id == impl_id)))
            && used_impl_params.len() == total_target_params;

        let applicability = if total_target_params == 0 && constraints.is_empty() {
            InherentImplApplicability::Unconditional
        } else if is_covering_bijection {
            let mut impl_to_decl = HashMap::new();
            let mut decl_to_impl = HashMap::new();
            for (i, arg_ty) in enum_args.iter().enumerate() {
                if let Some(arg_ty) = arg_ty.as_type_id() {
                    if let TypeData::Parameter(p_id) = ctx.store.get(arg_ty) {
                        impl_to_decl.insert(*p_id, decl_params[i]);
                        decl_to_impl.insert(decl_params[i], *p_id);
                    }
                }
            }
            for (i, &arg_ty) in var_arg_types.iter().enumerate() {
                if let TypeData::Parameter(p_id) = ctx.store.get(arg_ty) {
                    impl_to_decl.insert(*p_id, variant_params[i]);
                    decl_to_impl.insert(variant_params[i], *p_id);
                }
            }
            InherentImplApplicability::Covering(CoveringImplSubstitution::new(impl_to_decl, decl_to_impl))
        } else {
            let domain = Arc::new(InherentImplDomain {
                impl_id: impl_id.clone(),
                target: InherentImplTarget::ExactEnumCase(variant_id.clone()),
                head_type: target_type,
                generic_signature: impl_generic_signature.clone(),
                constraints: constraints.into_boxed_slice(),
            });
            InherentImplApplicability::Conditional(domain)
        };

        return Ok(ResolvedInherentImplTarget {
            id: impl_id.clone(),
            target: InherentImplTarget::ExactEnumCase(variant_id),
            target_type,
            generic_signature: impl_generic_signature,
            applicability,
            source,
            diagnostics: diagnostics.into_boxed_slice(),
        });
    }

    let knowledge = resolve_type_annotation(ctx.store, ctx.declarations, &impl_resolver, &formation_site, &impl_def.target, &mut diagnostics);

    let TypeKnowledge::Known(evidence) = knowledge else {
        diagnostics.push(SemanticDiagnostic::error_in(
            ctx.current_module.clone(),
            DiagnosticCode::ImplTargetNotNominal,
            "inherent impl target must be a nominal type declaration (class, data, or enum)",
            impl_def.target.range,
        ));
        return Err(diagnostics);
    };

    let target_type = evidence.ty();

    // Tuple and Record are structural values with canonical behavior owners.
    // The shape itself remains the target head, while its inherent members are
    // published under the corresponding Universe family declaration.
    if let Some(family) = structural_behavior_family(ctx.store, target_type) {
        let owner = family.declaration();
        if owner.module != impl_id.module {
            diagnostics.push(SemanticDiagnostic::error_in(
                ctx.current_module.clone(),
                DiagnosticCode::ImplForeignTarget,
                format!(
                    "cannot define inherent impl for structural family `{}` outside its canonical module `{}`",
                    owner.name, owner.module
                ),
                impl_def.target.range,
            ));
            return Err(diagnostics);
        }

        let mut used_impl_params = HashSet::new();
        collect_impl_params_in_type(ctx.store, target_type, impl_id, &mut used_impl_params);
        for &impl_param in &impl_type_parameter_ids {
            if !used_impl_params.contains(&impl_param) {
                let p_name = &ctx.store.type_parameter(impl_param).name;
                diagnostics.push(SemanticDiagnostic::error_in(
                    ctx.current_module.clone(),
                    DiagnosticCode::ImplUnusedTypeParameter,
                    format!("type parameter `{}` is not used in inherent impl target", p_name),
                    impl_def.range,
                ));
            }
        }
        if diagnostics.iter().any(|diagnostic| diagnostic.code == DiagnosticCode::ImplUnusedTypeParameter) {
            return Err(diagnostics);
        }

        let declaration_signature = ctx.declaration_generic_signature(&owner);
        let declaration_parameters = declaration_signature.as_ref().map(|signature| signature.parameters.as_ref()).unwrap_or(&[]);
        let mut covering_mapping = None;
        if constraints.is_empty() && declaration_parameters.len() == 1 && impl_type_parameter_ids.len() == 1 && used_impl_params.len() == 1 {
            let declaration_parameter = declaration_parameters[0];
            let impl_parameter = impl_type_parameter_ids[0];
            let declaration_parameter_data = ctx.store.type_parameter(declaration_parameter);
            let impl_parameter_data = ctx.store.type_parameter(impl_parameter);
            let parameter_contract_matches = declaration_parameter_data.kind == impl_parameter_data.kind
                && declaration_parameter_data.mode == impl_parameter_data.mode
                && matches!(&impl_parameter_data.owner, TypeParameterOwner::Impl(owner) if owner == impl_id);

            if parameter_contract_matches {
                let is_covering = match (family, ctx.store.get(target_type).clone()) {
                    (StructuralBehaviorFamily::Tuple, TypeData::TupleFromPacks { positionals, labeled })
                        if declaration_parameter_data.kind == KindId::COMPLETE_TYPE_PACK
                            && declaration_parameter_data.mode == GenericParameterMode::CompletePack =>
                    {
                        let parameter_form = ctx.store.parameter_form(impl_parameter);
                        let expected_positionals = ctx.store.project_positionals(parameter_form).ok();
                        let expected_labeled = ctx.store.project_labeled(parameter_form).ok();
                        expected_positionals == Some(positionals) && expected_labeled == Some(labeled)
                    }
                    (StructuralBehaviorFamily::Record, TypeData::Record(row))
                        if declaration_parameter_data.kind == KindId::RECORD_ROW && declaration_parameter_data.mode == GenericParameterMode::LabeledPack =>
                    {
                        let row = ctx.store.record_row(row);
                        row.fields.is_empty() && row.tail == RecordRowTail::Parameter(impl_parameter)
                    }
                    _ => false,
                };
                if is_covering {
                    covering_mapping = Some(CoveringImplSubstitution::new(
                        HashMap::from([(impl_parameter, declaration_parameter)]),
                        HashMap::from([(declaration_parameter, impl_parameter)]),
                    ));
                }
            }
        }

        let applicability = if let Some(covering) = covering_mapping {
            InherentImplApplicability::Covering(covering)
        } else {
            InherentImplApplicability::Conditional(Arc::new(InherentImplDomain {
                impl_id: impl_id.clone(),
                target: InherentImplTarget::Declaration(owner.clone()),
                head_type: target_type,
                generic_signature: impl_generic_signature.clone(),
                constraints: constraints.into_boxed_slice(),
            }))
        };

        return Ok(ResolvedInherentImplTarget {
            id: impl_id.clone(),
            target: InherentImplTarget::Declaration(owner),
            target_type,
            generic_signature: impl_generic_signature,
            applicability,
            source,
            diagnostics: diagnostics.into_boxed_slice(),
        });
    }

    if let Some(decl) = target_reference_decl(&ctx.resolver, &ctx.current_module, &impl_def.target.expr) {
        if ctx.resolver.resolve_alias_form(&decl).is_some() {
            diagnostics.push(SemanticDiagnostic::error_in(
                ctx.current_module.clone(),
                DiagnosticCode::ImplTargetTypeAlias,
                format!("cannot define inherent impl for type alias `{}`", decl.name),
                impl_def.target.range,
            ));
            return Err(diagnostics);
        }
    }

    // 4. Validate nominal declaration target and compute covering or conditional applicability
    let (target_decl, applicability) = match ctx.store.get(target_type).clone() {
        TypeData::Nominal { declaration } => {
            // Check same module rule
            if declaration.module != impl_id.module {
                diagnostics.push(SemanticDiagnostic::error_in(
                    ctx.current_module.clone(),
                    DiagnosticCode::ImplForeignTarget,
                    format!(
                        "cannot define inherent impl for foreign declaration `{}` in module `{}`",
                        declaration.name, declaration.module
                    ),
                    impl_def.target.range,
                ));
                return Err(diagnostics);
            }

            // Check type alias
            if ctx.resolver.resolve_alias_form(&declaration).is_some() {
                diagnostics.push(SemanticDiagnostic::error_in(
                    ctx.current_module.clone(),
                    DiagnosticCode::ImplTargetTypeAlias,
                    format!("cannot define inherent impl for type alias `{}`", declaration.name),
                    impl_def.target.range,
                ));
                return Err(diagnostics);
            }

            let decl_sig = ctx.declaration_generic_signature(&declaration);
            let decl_param_count = decl_sig.map_or(0, |s| s.parameters.len());

            if decl_param_count == 0 {
                if !impl_type_parameter_ids.is_empty() {
                    for &impl_param in &impl_type_parameter_ids {
                        let p_name = &ctx.store.type_parameter(impl_param).name;
                        diagnostics.push(SemanticDiagnostic::error_in(
                            ctx.current_module.clone(),
                            DiagnosticCode::ImplUnusedTypeParameter,
                            format!("type parameter `{}` is not used in inherent impl target", p_name),
                            impl_def.range,
                        ));
                    }
                    return Err(diagnostics);
                }
                if constraints.is_empty() {
                    (declaration, InherentImplApplicability::Unconditional)
                } else {
                    let domain = Arc::new(InherentImplDomain {
                        impl_id: impl_id.clone(),
                        target: InherentImplTarget::Declaration(declaration.clone()),
                        head_type: target_type,
                        generic_signature: impl_generic_signature.clone(),
                        constraints: constraints.into_boxed_slice(),
                    });
                    (declaration, InherentImplApplicability::Conditional(domain))
                }
            } else {
                diagnostics.push(SemanticDiagnostic::error_in(
                    ctx.current_module.clone(),
                    DiagnosticCode::ImplSpecializedTargetUnsupported,
                    format!("unapplied generic declaration `{}` in inherent impl target is invalid", declaration.name),
                    impl_def.target.range,
                ));
                return Err(diagnostics);
            }
        }
        TypeData::Applied { origin, arguments } => {
            let orig_decl = match ctx.store.get(origin) {
                TypeData::Nominal { declaration } => declaration.clone(),
                _ => {
                    diagnostics.push(SemanticDiagnostic::error_in(
                        ctx.current_module.clone(),
                        DiagnosticCode::ImplTargetNotNominal,
                        "inherent impl target must be a nominal type declaration",
                        impl_def.target.range,
                    ));
                    return Err(diagnostics);
                }
            };

            // Check same module rule
            if orig_decl.module != impl_id.module {
                diagnostics.push(SemanticDiagnostic::error_in(
                    ctx.current_module.clone(),
                    DiagnosticCode::ImplForeignTarget,
                    format!(
                        "cannot define inherent impl for foreign declaration `{}` in module `{}`",
                        orig_decl.name, orig_decl.module
                    ),
                    impl_def.target.range,
                ));
                return Err(diagnostics);
            }

            // Check type alias
            if ctx.resolver.resolve_alias_form(&orig_decl).is_some() {
                diagnostics.push(SemanticDiagnostic::error_in(
                    ctx.current_module.clone(),
                    DiagnosticCode::ImplTargetTypeAlias,
                    format!("cannot define inherent impl for type alias `{}`", orig_decl.name),
                    impl_def.target.range,
                ));
                return Err(diagnostics);
            }

            let decl_sig = ctx.declaration_generic_signature(&orig_decl);
            let Some(decl_sig) = decl_sig else {
                diagnostics.push(SemanticDiagnostic::error_in(
                    ctx.current_module.clone(),
                    DiagnosticCode::ImplSpecializedTargetUnsupported,
                    format!("declaration `{}` is not generic but received type arguments", orig_decl.name),
                    impl_def.target.range,
                ));
                return Err(diagnostics);
            };

            let decl_params = decl_sig.parameters.clone();

            if arguments.len() != decl_params.len() {
                diagnostics.push(SemanticDiagnostic::error_in(
                    ctx.current_module.clone(),
                    DiagnosticCode::ImplSpecializedTargetUnsupported,
                    format!(
                        "generic arity mismatch for inherent impl on `{}`: target has {} parameters, got {}",
                        orig_decl.name,
                        decl_params.len(),
                        arguments.len()
                    ),
                    impl_def.target.range,
                ));
                return Err(diagnostics);
            }

            // Collect used impl params across all arguments
            let mut used_impl_params = HashSet::new();
            collect_impl_params_in_type(ctx.store, target_type, impl_id, &mut used_impl_params);

            // Check for unused impl parameters
            for &impl_param in &impl_type_parameter_ids {
                if !used_impl_params.contains(&impl_param) {
                    let p_name = &ctx.store.type_parameter(impl_param).name;
                    diagnostics.push(SemanticDiagnostic::error_in(
                        ctx.current_module.clone(),
                        DiagnosticCode::ImplUnusedTypeParameter,
                        format!("type parameter `{}` is not used in inherent impl target", p_name),
                        impl_def.range,
                    ));
                    return Err(diagnostics);
                }
            }

            // Check if covering bijection
            let mut is_covering_bijection = arguments.len() == impl_type_parameter_ids.len();
            let mut impl_to_decl = HashMap::new();
            let mut decl_to_impl = HashMap::new();
            let mut seen_impl_params = HashSet::new();

            if is_covering_bijection {
                for (i, arg_ty) in arguments.iter().enumerate() {
                    let decl_param = decl_params[i];
                    let direct = direct_impl_parameter_in_static_argument(ctx.store, *arg_ty, impl_id);
                    if let Some(impl_parameter) = direct
                        && seen_impl_params.insert(impl_parameter)
                    {
                        let declaration_parameter = ctx.store.type_parameter(decl_param);
                        let implementation_parameter = ctx.store.type_parameter(impl_parameter);
                        if declaration_parameter.kind == implementation_parameter.kind && declaration_parameter.mode == implementation_parameter.mode {
                            impl_to_decl.insert(impl_parameter, decl_param);
                            decl_to_impl.insert(decl_param, impl_parameter);
                            continue;
                        }
                    }
                    is_covering_bijection = false;
                    break;
                }
            }

            if is_covering_bijection {
                let decl_constraints = decl_sig.constraints.as_ref();
                if constraints.is_empty() && decl_constraints.is_empty() {
                    // trivially covering
                } else if constraints.len() == decl_constraints.len() {
                    let covering = CoveringImplSubstitution::new(impl_to_decl.clone(), decl_to_impl.clone());
                    let subst = covering.to_type_substitution(ctx.store);
                    let all_matched = constraints.iter().all(|c| {
                        let translated = crate::types::parameter::map_generic_constraint(
                            c,
                            ctx.store,
                            |store, ty| subst.apply(store, ty),
                            |_store, term| crate::types::parameter::TypeTerm::SelfType(term.clone()),
                        );
                        decl_constraints.contains(&translated)
                    });
                    if !all_matched {
                        is_covering_bijection = false;
                    }
                } else {
                    is_covering_bijection = false;
                }
            }

            if is_covering_bijection {
                let covering = CoveringImplSubstitution::new(impl_to_decl, decl_to_impl);
                (orig_decl, InherentImplApplicability::Covering(covering))
            } else {
                let domain = Arc::new(InherentImplDomain {
                    impl_id: impl_id.clone(),
                    target: InherentImplTarget::Declaration(orig_decl.clone()),
                    head_type: target_type,
                    generic_signature: impl_generic_signature.clone(),
                    constraints: constraints.into_boxed_slice(),
                });
                (orig_decl, InherentImplApplicability::Conditional(domain))
            }
        }
        _ => {
            diagnostics.push(SemanticDiagnostic::error_in(
                ctx.current_module.clone(),
                DiagnosticCode::ImplTargetNotNominal,
                "inherent impl target must be a nominal type declaration (class, data, or enum)",
                impl_def.target.range,
            ));
            return Err(diagnostics);
        }
    };

    Ok(ResolvedInherentImplTarget {
        id: impl_id.clone(),
        target: InherentImplTarget::Declaration(target_decl),
        target_type,
        generic_signature: impl_generic_signature,
        applicability,
        source,
        diagnostics: diagnostics.into_boxed_slice(),
    })
}

/// Applies a type substitution to all types referenced in a `CallableSemanticSignature`.
pub fn apply_covering_to_signature(store: &mut TypeStore, subst: &TypeSubstitution, mut signature: CallableSemanticSignature) -> CallableSemanticSignature {
    if subst.is_empty() {
        return signature;
    }

    let mut new_params = Vec::with_capacity(signature.parameters.len());
    for mut param in signature.parameters.into_vec() {
        if let DeclaredTypeState::Known(TypeTerm::Canonical(ty)) = param.declared_type.state {
            let new_ty = subst.apply(store, ty);
            param.declared_type.state = DeclaredTypeState::Known(TypeTerm::Canonical(new_ty));
        }
        match &mut param.contract {
            crate::signature::ParameterContract::Fixed(fact) => {
                if let DeclaredTypeState::Known(TypeTerm::Canonical(ty)) = fact.state {
                    let new_ty = subst.apply(store, ty);
                    fact.state = DeclaredTypeState::Known(TypeTerm::Canonical(new_ty));
                }
            }
            crate::signature::ParameterContract::Rest { contract, .. } => match contract {
                crate::signature::RestValueContract::Element(fact) => {
                    if let DeclaredTypeState::Known(TypeTerm::Canonical(ty)) = fact.state {
                        let new_ty = subst.apply(store, ty);
                        fact.state = DeclaredTypeState::Known(TypeTerm::Canonical(new_ty));
                    }
                }
                crate::signature::RestValueContract::Lane(lane_id) => {
                    *lane_id = subst.apply(store, *lane_id);
                }
                crate::signature::RestValueContract::Unconstrained => {}
                crate::signature::RestValueContract::Invalid(_) => {}
            },
        }
        new_params.push(param);
    }
    signature.parameters = new_params.into_boxed_slice();

    if let DeclaredTypeState::Known(TypeTerm::Canonical(ret_ty)) = signature.declared_return.state {
        let new_ret_ty = subst.apply(store, ret_ty);
        signature.declared_return.state = DeclaredTypeState::Known(TypeTerm::Canonical(new_ret_ty));
    }

    if let Some(generics) = signature.generics.as_mut() {
        let mut map_term = |term: &TypeTerm| match term {
            TypeTerm::Canonical(ty) => TypeTerm::Canonical(subst.apply(store, *ty)),
            other => other.clone(),
        };
        let mut new_constraints = Vec::with_capacity(generics.constraints.len());
        for constraint in generics.constraints.iter() {
            let new_c = match constraint {
                crate::types::parameter::GenericConstraint::Subtype { lower, upper } => {
                    let new_l = map_term(lower);
                    let new_u = map_term(upper);
                    crate::types::parameter::GenericConstraint::Subtype { lower: new_l, upper: new_u }
                }
                crate::types::parameter::GenericConstraint::Equivalent { left, right } => {
                    let new_l = map_term(left);
                    let new_r = map_term(right);
                    crate::types::parameter::GenericConstraint::Equivalent { left: new_l, right: new_r }
                }
                crate::types::parameter::GenericConstraint::Conforms { subject, trait_ref } => {
                    let new_s = map_term(subject);
                    crate::types::parameter::GenericConstraint::Conforms {
                        subject: new_s,
                        trait_ref: trait_ref.clone(),
                    }
                }
            };
            new_constraints.push(new_c);
        }
        generics.constraints = new_constraints.into_boxed_slice();
    }

    signature
}

/// Applies a domain-aware covering instantiation to every canonical type in a
/// callable signature, preserving RecordFields as a row binding.
pub(crate) fn apply_covering_instantiation_to_signature(
    store: &mut TypeStore,
    instantiation: &GenericInstantiation,
    mut signature: CallableSemanticSignature,
) -> Result<CallableSemanticSignature, TypeMaterializationError> {
    let mut parameters = Vec::with_capacity(signature.parameters.len());
    for mut parameter in signature.parameters.into_vec() {
        if let DeclaredTypeState::Known(TypeTerm::Canonical(ty)) = parameter.declared_type.state {
            let materialized = materialize_type(store, ty, instantiation, RowMaterializationMode::PreserveUnboundStableTail)?;
            parameter.declared_type.state = DeclaredTypeState::Known(TypeTerm::Canonical(materialized));
        }
        match &mut parameter.contract {
            crate::signature::ParameterContract::Fixed(fact) => {
                if let DeclaredTypeState::Known(TypeTerm::Canonical(ty)) = fact.state {
                    let materialized = materialize_type(store, ty, instantiation, RowMaterializationMode::PreserveUnboundStableTail)?;
                    fact.state = DeclaredTypeState::Known(TypeTerm::Canonical(materialized));
                }
            }
            crate::signature::ParameterContract::Rest { contract, .. } => match contract {
                crate::signature::RestValueContract::Element(fact) => {
                    if let DeclaredTypeState::Known(TypeTerm::Canonical(ty)) = fact.state {
                        let materialized = materialize_type(store, ty, instantiation, RowMaterializationMode::PreserveUnboundStableTail)?;
                        fact.state = DeclaredTypeState::Known(TypeTerm::Canonical(materialized));
                    }
                }
                crate::signature::RestValueContract::Lane(lane_id) => {
                    *lane_id = materialize_type(store, *lane_id, instantiation, RowMaterializationMode::PreserveUnboundStableTail)?;
                }
                crate::signature::RestValueContract::Unconstrained => {}
                crate::signature::RestValueContract::Invalid(_) => {}
            },
        }
        parameters.push(parameter);
    }
    signature.parameters = parameters.into_boxed_slice();

    if let DeclaredTypeState::Known(TypeTerm::Canonical(ty)) = signature.declared_return.state {
        let materialized = materialize_type(store, ty, instantiation, RowMaterializationMode::PreserveUnboundStableTail)?;
        signature.declared_return.state = DeclaredTypeState::Known(TypeTerm::Canonical(materialized));
    }

    if let Some(generics) = signature.generics.as_mut() {
        let mut constraints = Vec::with_capacity(generics.constraints.len());
        for constraint in generics.constraints.iter() {
            let materialize_term = |store: &mut TypeStore, term: &TypeTerm| -> Result<TypeTerm, TypeMaterializationError> {
                match term {
                    TypeTerm::Canonical(ty) => Ok(TypeTerm::Canonical(materialize_type(
                        store,
                        *ty,
                        instantiation,
                        RowMaterializationMode::PreserveUnboundStableTail,
                    )?)),
                    other => Ok(other.clone()),
                }
            };
            constraints.push(match constraint {
                GenericConstraint::Subtype { lower, upper } => GenericConstraint::Subtype {
                    lower: materialize_term(store, lower)?,
                    upper: materialize_term(store, upper)?,
                },
                GenericConstraint::Equivalent { left, right } => GenericConstraint::Equivalent {
                    left: materialize_term(store, left)?,
                    right: materialize_term(store, right)?,
                },
                GenericConstraint::Conforms { subject, trait_ref } => {
                    let arguments = trait_ref
                        .arguments
                        .iter()
                        .map(|&argument| materialize_type(store, argument, instantiation, RowMaterializationMode::PreserveUnboundStableTail))
                        .collect::<Result<Vec<_>, _>>()?
                        .into_boxed_slice();
                    GenericConstraint::Conforms {
                        subject: materialize_term(store, subject)?,
                        trait_ref: TraitRef::new(trait_ref.declaration.clone(), arguments),
                    }
                }
            });
        }
        generics.constraints = constraints.into_boxed_slice();
    }

    Ok(signature)
}

/// Checks if a type contains any parameters owned by `impl_id`.
pub fn type_contains_impl_param(store: &TypeStore, ty: TypeId, impl_id: &ImplId) -> bool {
    let mut parameters = HashSet::new();
    collect_impl_params_in_type(store, ty, impl_id, &mut parameters);
    !parameters.is_empty()
}

/// Whether a bodyless `const native` member is a canonical classless
/// intrinsic-type facade. These declarations publish semantic callable
/// surfaces, but no Telos source body exists for them. They are privileged to
/// the Universe and fail closed at execution unless a compiler/runtime
/// implementation owns the selected operation.
fn is_classless_intrinsic_const_native_facade(ctx: &CheckingContext<'_>, declaration: &DeclarationId, syntax: &CallableSyntaxRef<'_>) -> bool {
    if !ctx.current_module.project.is_universe()
        || syntax.has_body()
        || !syntax.is_const()
        || syntax.implementation() != telos_common::modifier::ImplementationKind::Native
    {
        return false;
    }
    ctx.declarations.get(declaration).is_some_and(|info| {
        info.class_object_type.is_none()
            && matches!(ctx.store.get(info.form), crate::types::store::TypeData::Nominal { declaration: owner } if owner == declaration)
    })
}

/// Finds the exact-signature catalog row for a bodyless `native` inherent
/// member whose catalog callable carries no usable type information.
///
/// A row is untyped when any slot is `Unknown`, every slot is the ABI-erased `Object`, or
/// its selector spells a rest family (`name(_,***)`) with no rest parameter
/// metadata. The typed source declaration is then the checked signature and the
/// row supplies only native identity, effects, raises, flow and lifecycle.
/// The source selector is the canonical fixed-slot form, so a rest-family row
/// matches one slot short of its own spelling.
fn untyped_exact_catalog_record(
    owner: &DeclarationId,
    side: DispatchSide,
    source_selector: &telos_common::selector::Selector,
) -> Option<&'static telos_native_surface::NativeSurfaceRecord> {
    use telos_native_meta::TypeExprSpec;
    let erased = |ty: &TypeExprSpec| matches!(ty, TypeExprSpec::Unknown | TypeExprSpec::Universe(UniverseKey::Object));
    telos_native_surface::NATIVE_SURFACES.iter().find(|record| {
        if record.surface.signature_mode != telos_native_meta::NativeSignatureMode::Exact
            || universe_declaration(record.owner()) != *owner
            || !match record.side() {
                telos_native_meta::NativeDispatch::Instance => side == DispatchSide::Instance,
                telos_native_meta::NativeDispatch::Class => side == DispatchSide::Class,
            }
        {
            return false;
        }
        let Ok(selector) = telos_common::selector::Selector::try_decode_exact(record.selector()) else {
            return false;
        };
        let rest_family = record.selector().ends_with("***)");
        let selector_matches = selector == *source_selector
            || (rest_family
                && selector.kind == source_selector.kind
                && selector.base == source_selector.base
                && selector.slots.len() == source_selector.slots.len() + 1);
        if !selector_matches {
            return false;
        }
        let spec = record.callable();
        let params_erased = spec.params.positional.iter().all(&erased)
            && spec.params.labeled.iter().all(|parameter| erased(parameter.ty))
            && spec.params.rest.is_none_or(|rest| rest.ty.is_none_or(&erased));
        let any_unknown = spec.params.positional.iter().any(|ty| matches!(ty, TypeExprSpec::Unknown))
            || spec.params.labeled.iter().any(|parameter| matches!(parameter.ty, TypeExprSpec::Unknown))
            || spec
                .params
                .rest
                .is_some_and(|rest| rest.ty.is_none_or(|ty| matches!(ty, TypeExprSpec::Unknown)))
            || matches!(spec.return_type, TypeExprSpec::Unknown);
        any_unknown || (params_erased && erased(spec.return_type))
    })
}

fn abi_erased_native_anchor_error(
    store: &TypeStore,
    owner: &DeclarationId,
    side: DispatchSide,
    applicability: &InherentImplApplicability,
    visibility: MemberVisibility,
    signature: &CallableSemanticSignature,
    record: &telos_native_surface::NativeSurfaceRecord,
) -> Option<String> {
    if matches!(applicability, InherentImplApplicability::Conditional(_)) {
        return Some("source anchor does not match the unique required owner/side/selector ABI boundary".into());
    }
    abi_erased_native_source_anchor_error(store, owner, side, visibility, signature, record)
}

pub(crate) fn abi_erased_native_source_anchor_error(
    store: &TypeStore,
    owner: &DeclarationId,
    side: DispatchSide,
    visibility: MemberVisibility,
    signature: &CallableSemanticSignature,
    record: &telos_native_surface::NativeSurfaceRecord,
) -> Option<String> {
    let callable = record.callable();
    let object_type = |ty: &telos_native_meta::TypeExprSpec| matches!(ty, telos_native_meta::TypeExprSpec::Universe(UniverseKey::Object));
    let object_slots = callable.params.rest.is_none()
        && callable.params.positional.iter().all(object_type)
        && callable.params.labeled.iter().all(|parameter| object_type(parameter.ty));
    let source_slots_are_typed = signature.parameters.iter().all(|parameter| {
        parameter.rest == telos_ast::ast::RestMode::None && parameter.declared_type.canonical_type().is_some_and(|ty| store.kind_of(ty) == KindId::TYPE)
    });
    let source_return_is_typed = signature.declared_return.canonical_type().is_some_and(|ty| store.kind_of(ty) == KindId::TYPE);
    let record_owner = universe_declaration(record.owner());
    let record_side = match record.side() {
        telos_native_meta::NativeDispatch::Instance => DispatchSide::Instance,
        telos_native_meta::NativeDispatch::Class => DispatchSide::Class,
    };
    if record.surface.signature_mode != telos_native_meta::NativeSignatureMode::AbiErased
        || record.abi != telos_native_meta::PrimitiveAbi::Shape
        || record.anchor() != telos_native_meta::NativeAnchorPolicy::Required
        || record_owner != *owner
        || record_side != side
        || record.selector() != signature.selector.encode()
        || signature.owner != *owner
        || signature.side != side
        || signature.implementation != telos_common::modifier::ImplementationKind::Native
        || signature.parameters.len() != callable.params.positional.len() + callable.params.labeled.len()
        || !source_slots_are_typed
        || !source_return_is_typed
        || !object_slots
        || !object_type(callable.return_type)
        || callable.params.positional.len() + callable.params.labeled.len() != record.params().positional.len() + record.params().labeled.len()
        || callable.params.rest.is_some()
        || !callable.type_params.is_empty()
        || !callable.constraints.is_empty()
        || visibility != record.visibility()
    {
        return Some("source anchor does not match the unique required owner/side/selector ABI boundary".into());
    }
    if record.owner() == UniverseKey::Tuple && matches!(record.selector(), "at(_)" | "get(_)") {
        use crate::core_surface::tuple_calls::CanonicalTupleCallOperation as O;
        let expected = match record.selector() {
            "at(_)" => O::SafeIntegerLookup,
            "get(_)" => O::SafeSymbolLookup,
            _ => unreachable!("guarded Tuple safe lookup selector"),
        };
        let contract = crate::core_surface::tuple_calls::tuple_callable_contract(store, &signature.callable, signature);
        if !record.surface.key.arm.is_empty() || contract.as_ref().map(|contract| contract.operation()) != Some(expected) {
            return Some("Tuple safe lookup native ABI requires the exact source-owned key and dependent Option result contract".into());
        }
    }
    None
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum EnumRootBodylessMemberPolicy {
    Requirement,
    ConcreteImplementation,
    CatalogOwnedNative,
    Unsupported,
}

fn enum_root_bodyless_member_policy(
    implementation: telos_common::modifier::ImplementationKind,
    has_native_anchor: bool,
    native_catalog_owns: bool,
) -> EnumRootBodylessMemberPolicy {
    use telos_common::modifier::ImplementationKind;

    match implementation {
        ImplementationKind::Telos => EnumRootBodylessMemberPolicy::Requirement,
        ImplementationKind::Native if has_native_anchor => EnumRootBodylessMemberPolicy::ConcreteImplementation,
        ImplementationKind::Native if native_catalog_owns => EnumRootBodylessMemberPolicy::CatalogOwnedNative,
        ImplementationKind::Native | ImplementationKind::Intrinsic => EnumRootBodylessMemberPolicy::Unsupported,
        // LANG006 retains bodyless Foreign as a semantic callable and makes
        // lowering fail explicitly at the unsupported binding boundary.
        ImplementationKind::Foreign => EnumRootBodylessMemberPolicy::ConcreteImplementation,
    }
}

/// Bodyless non-enum inherent members are not requirements. A discovered
/// source-owned native anchor must reach signature formation and exact ABI
/// validation, rather than be rejected by the generic bodyless-member gate.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum InherentBodylessMemberPolicy {
    SourceSignature,
    CatalogOwnedNative,
    Unsupported,
}

fn inherent_bodyless_member_policy(
    implementation: telos_common::modifier::ImplementationKind,
    has_native_anchor: bool,
    has_typed_catalog_anchor: bool,
    native_catalog_owns: bool,
    classless_intrinsic_facade: bool,
) -> InherentBodylessMemberPolicy {
    use InherentBodylessMemberPolicy::*;
    use telos_common::modifier::ImplementationKind;
    if implementation == ImplementationKind::Native {
        if has_native_anchor || has_typed_catalog_anchor {
            return SourceSignature;
        }
        if native_catalog_owns {
            return CatalogOwnedNative;
        }
    }
    if classless_intrinsic_facade { SourceSignature } else { Unsupported }
}

/// Builds the canonical `InherentImplContribution` from an `ImplDef`.
pub fn build_inherent_impl_contribution(ctx: &mut CheckingContext<'_>, impl_id: &ImplId, impl_def: &ImplDef) -> InherentImplContribution {
    let resolved_target = resolve_inherent_impl_target(ctx, impl_id, impl_def);
    build_inherent_impl_contribution_with_prepared_target_and_record_keys(ctx, impl_id, impl_def, resolved_target, &BTreeMap::new())
}

/// Builds an inherent contribution from a selected target and owner-prepared
/// computed Record-key projections. The member index is only source-location
/// plumbing; canonical ownership remains the existing `CallableId`.
pub fn build_inherent_impl_contribution_with_prepared_target_and_record_keys(
    ctx: &mut CheckingContext<'_>,
    impl_id: &ImplId,
    impl_def: &ImplDef,
    resolved_target: Result<ResolvedInherentImplTarget, Vec<SemanticDiagnostic>>,
    projected_record_keys: &BTreeMap<usize, &crate::static_key::ProjectedRecordKeySet<'_>>,
) -> InherentImplContribution {
    let mut diagnostics = Vec::new();
    let source = SemanticSourceSpan::new(ctx.current_module.clone(), impl_def.range);

    let resolved_target = match resolved_target {
        Ok(target) => {
            diagnostics.extend(target.diagnostics.clone().into_vec());
            target
        }
        Err(diags) => {
            diagnostics.extend(diags);
            return InherentImplContribution {
                id: impl_id.clone(),
                target: InherentImplTarget::Declaration(DeclarationId::new(ctx.current_module.clone(), "_".into())),
                source_target_head: ctx.store.unit(),
                generic_signature: None,
                covering: None,
                is_conditionally_applicable: false,
                domain: None,
                members: Box::new([]),
                stored_properties: Box::new([]),
                source,
                diagnostics: diagnostics.into_boxed_slice(),
            };
        }
    };

    let target_owner = resolved_target.target.to_callable_owner();
    let is_conditionally_applicable = matches!(&resolved_target.applicability, InherentImplApplicability::Conditional(_));
    let is_exact_case = matches!(resolved_target.target, InherentImplTarget::ExactEnumCase(_));
    let is_enum_root = match &resolved_target.target {
        InherentImplTarget::Declaration(decl_id) => ctx.enum_info(decl_id).is_some(),
        InherentImplTarget::ExactEnumCase(_) => false,
    };
    // Only a class has instance receiver state; data, enum, and structural
    // Tuple/Record targets are value-like. Owner kind is known only after the
    // target resolves, so this cannot be decided from the impl syntax alone.
    let is_class_target = match &resolved_target.target {
        InherentImplTarget::Declaration(decl_id) => {
            ctx.declarations.get(decl_id).is_some_and(|info| info.class_object_type.is_some())
                && ctx.data_info(decl_id).is_none()
                && ctx.enum_info(decl_id).is_none()
                && structural_behavior_family(ctx.store, resolved_target.target_type).is_none()
        }
        InherentImplTarget::ExactEnumCase(_) => false,
    };

    // Build the impl-scoped resolver
    let mut impl_type_parameter_map: HashMap<String, TypeLevelBinding> = HashMap::new();
    if let Some(ref sig) = resolved_target.generic_signature {
        for &param_id in sig.parameters.iter() {
            let name = ctx.store.type_parameter(param_id).name.to_string();
            let binding = type_level_binding_for_parameter(ctx.store, param_id);
            impl_type_parameter_map.insert(name, binding);
        }
    }

    let parent_resolver = ctx.resolver.clone();
    let impl_resolver = ScopedTypeResolver {
        parent: &parent_resolver,
        type_parameters: impl_type_parameter_map,
    };

    let covering_instantiation = match &resolved_target.applicability {
        InherentImplApplicability::Covering(cov) => match cov.to_instantiation(ctx.store) {
            Ok(instantiation) => Some(instantiation),
            Err(error) => {
                diagnostics.push(SemanticDiagnostic::error_in(
                    ctx.current_module.clone(),
                    DiagnosticCode::ImplSpecializedTargetUnsupported,
                    format!("could not materialize covering inherent impl target: {error}"),
                    impl_def.target.range,
                ));
                None
            }
        },
        InherentImplApplicability::Unconditional | InherentImplApplicability::Conditional(_) => None,
    };

    let domain = match &resolved_target.applicability {
        InherentImplApplicability::Conditional(d) => Some(d.clone()),
        InherentImplApplicability::Unconditional | InherentImplApplicability::Covering(_) if is_exact_case => Some(Arc::new(InherentImplDomain {
            impl_id: impl_id.clone(),
            target: resolved_target.target.clone(),
            head_type: resolved_target.target_type,
            generic_signature: resolved_target.generic_signature.clone(),
            constraints: Box::new([]),
        })),
        _ => None,
    };

    let mut members = Vec::new();
    let mut stored_properties = Vec::new();
    let mut source_callable_ordinals = HashMap::<CallableId, u32>::new();

    for (source_member_idx, impl_member) in impl_def.members.iter().enumerate() {
        if let ImplMember::AssociatedTypeBinding(binding) = impl_member {
            diagnostics.push(SemanticDiagnostic::error_in(
                ctx.current_module.clone(),
                DiagnosticCode::AssociatedTypeInherentUnsupported,
                "associated type bindings are valid only in conformance implementations",
                binding.range,
            ));
            continue;
        }
        if let ImplMember::Delegation(delegation) = impl_member {
            if is_exact_case {
                diagnostics.push(SemanticDiagnostic::error_in(
                    ctx.current_module.clone(),
                    DiagnosticCode::DelegationFieldNotFound,
                    "delegation is not supported for exact enum-case targets",
                    delegation.range,
                ));
                continue;
            }
            let target_declaration = target_owner.declaration().clone();
            let generated = match delegated_accessor_contracts(ctx, &target_declaration, delegation) {
                Ok(contracts) => contracts,
                Err(error) => {
                    let (code, message, range) = match error {
                        DelegationError::FieldNotFound(range) => (
                            DiagnosticCode::DelegationFieldNotFound,
                            format!("delegation field `{}` was not found on `{}`", delegation.target_field, target_declaration.name),
                            range,
                        ),
                        DelegationError::FieldTypeRequired(range) => (
                            DiagnosticCode::DelegationFieldTypeRequired,
                            format!("delegation field `{}` requires an explicit usable type", delegation.target_field),
                            range,
                        ),
                        DelegationError::SetterRequiresMutableField(range) => (
                            DiagnosticCode::DelegationSetterRequiresMutableField,
                            format!("delegation field `{}` must be mutable for a setter", delegation.target_field),
                            range,
                        ),
                    };
                    diagnostics.push(SemanticDiagnostic::error_in(ctx.current_module.clone(), code, message, range));
                    continue;
                }
            };
            for contract in generated {
                let signature = contract.to_initial_effective_signature();
                let final_sig = if let Some(ref instantiation) = covering_instantiation {
                    match apply_covering_instantiation_to_signature(ctx.store, instantiation, signature) {
                        Ok(signature) => signature,
                        Err(error) => {
                            diagnostics.push(SemanticDiagnostic::error_in(
                                ctx.current_module.clone(),
                                DiagnosticCode::ImplSpecializedTargetUnsupported,
                                format!("could not materialize covering inherent member signature: {error}"),
                                delegation.range,
                            ));
                            continue;
                        }
                    }
                } else {
                    signature
                };
                members.push(InherentMemberContribution {
                    callable: final_sig.callable.clone(),
                    signature: final_sig,
                    visibility: delegated_member_visibility(&delegation.name, &delegation.attributes),
                    source_member: source_member_idx,
                    is_requirement: false,
                    has_executable_body_authority: true,
                    body_provenance: CallableDefinitionBodyProvenance::GeneratedDelegation {
                        target_field: delegation.target_field.clone().into_boxed_str(),
                    },
                });
            }
            continue;
        }
        if let ImplMember::StoredProperty(property) = impl_member {
            if is_exact_case {
                diagnostics.push(SemanticDiagnostic::error_in(
                    ctx.current_module.clone(),
                    DiagnosticCode::DelegationFieldNotFound,
                    "stored properties are not supported for exact enum-case targets",
                    property.range,
                ));
                continue;
            }
            if !matches!(&property.backing, telos_ast::ast::PropertyBackingSyntax::Existing { .. }) {
                diagnostics.push(SemanticDiagnostic::error_in(
                    ctx.current_module.clone(),
                    DiagnosticCode::DelegationFieldNotFound,
                    "inherent implementations may expose existing storage but cannot introduce backing fields",
                    property.range,
                ));
                continue;
            }
            let target_declaration = target_owner.declaration().clone();
            let (product, generated) = match crate::checker::declaration_signature::stored_property_products(ctx, &target_declaration, property) {
                Ok(products) => products,
                Err(error) => {
                    let (message, range) = match error {
                        crate::checker::declaration_signature::StoredPropertyError::BackingFieldNotFound(range) => {
                            (format!("stored property `{}` backing field was not found", property.name), range)
                        }
                        crate::checker::declaration_signature::StoredPropertyError::BackingFieldMustBeMutable(range) => {
                            (format!("stored property `{}` requires mutable backing storage", property.name), range)
                        }
                    };
                    diagnostics.push(SemanticDiagnostic::error_in(
                        ctx.current_module.clone(),
                        DiagnosticCode::DelegationSetterRequiresMutableField,
                        message,
                        range,
                    ));
                    continue;
                }
            };
            let mut property_admitted = true;
            for contract in generated {
                let signature = contract.to_initial_effective_signature();
                let final_sig = if let Some(ref instantiation) = covering_instantiation {
                    match apply_covering_instantiation_to_signature(ctx.store, instantiation, signature) {
                        Ok(signature) => signature,
                        Err(error) => {
                            diagnostics.push(SemanticDiagnostic::error_in(
                                ctx.current_module.clone(),
                                DiagnosticCode::ImplSpecializedTargetUnsupported,
                                format!("could not materialize covering stored-property signature: {error}"),
                                property.range,
                            ));
                            property_admitted = false;
                            continue;
                        }
                    }
                } else {
                    signature
                };
                members.push(InherentMemberContribution {
                    callable: final_sig.callable.clone(),
                    signature: final_sig,
                    visibility: property.visibility,
                    source_member: source_member_idx,
                    is_requirement: false,
                    has_executable_body_authority: true,
                    body_provenance: CallableDefinitionBodyProvenance::GeneratedDelegation {
                        target_field: product.backing_field.name.clone(),
                    },
                });
            }
            if property_admitted {
                stored_properties.push(product);
            }
            continue;
        }
        let Some(member) = impl_member.behavior() else {
            continue;
        };
        let syntax = CallableSyntaxRef::from(member);
        let visibility = behavior_member_visibility(member);

        let side = crate::semantic_shard::behavior_side(member);
        let source_callable = callable_id_for_syntax(&target_owner, syntax, side).map(|base| {
            let ordinal = source_callable_ordinals.entry(base.clone()).or_default();
            let callable = base.with_local(crate::identity::CallableLocalId(*ordinal));
            *ordinal = ordinal.saturating_add(1);
            callable
        });

        let native_anchor_record = if !syntax.has_body() && syntax.implementation() == telos_common::modifier::ImplementationKind::Native {
            // ABI-erased source anchors are not limited to intrinsic runtime
            // owners. Source-defined roots such as Option can own a native
            // catalog row while retaining their ordinary semantic identity.
            let candidates = telos_native_surface::NATIVE_SURFACES
                .iter()
                .filter(|record| {
                    record.surface.signature_mode == telos_native_meta::NativeSignatureMode::AbiErased
                        && universe_declaration(record.owner()) == *target_owner.declaration()
                        && match record.side() {
                            telos_native_meta::NativeDispatch::Instance => side == DispatchSide::Instance,
                            telos_native_meta::NativeDispatch::Class => side == DispatchSide::Class,
                        }
                })
                .filter_map(|record| {
                    telos_common::selector::Selector::try_decode_exact(record.selector())
                        .ok()
                        .map(|selector| (record, selector))
                })
                .collect::<Vec<_>>();
            let base_candidates = source_callable.as_ref().map_or_else(Vec::new, |source_callable| {
                candidates
                    .iter()
                    .filter(|(_, selector)| selector.kind == source_callable.selector.kind && selector.base == source_callable.selector.base)
                    .collect::<Vec<_>>()
            });
            if base_candidates.is_empty() {
                None
            } else if base_candidates.len() == 1 && source_callable.as_ref().is_some_and(|callable| base_candidates[0].1 == callable.selector) {
                Some(base_candidates[0].0)
            } else {
                let selector_text = source_callable
                    .as_ref()
                    .map_or_else(|| "<invalid selector>".to_string(), |callable| callable.selector.encode());
                diagnostics.push(SemanticDiagnostic::error_in(
                    ctx.current_module.clone(),
                    DiagnosticCode::NativeSignatureMismatch,
                    format!(
                        "native.signature_mismatch: {}::{} (source anchor selector is missing, incompatible, or ambiguous)",
                        target_owner.declaration().name,
                        selector_text
                    ),
                    syntax.range(),
                ));
                continue;
            }
        } else {
            None
        };

        // Exact-signature catalog rows own their checked signature and dispatch
        // descriptor outright, so a bodyless `native` source member whose
        // owner, side and selector match one is that row's source anchor.
        let exact_catalog_row_owns = native_anchor_record.is_none()
            && !syntax.has_body()
            && syntax.implementation() == telos_common::modifier::ImplementationKind::Native
            && source_callable.as_ref().is_some_and(|source_callable| {
                telos_native_surface::NATIVE_SURFACES.iter().any(|record| {
                    record.surface.signature_mode == telos_native_meta::NativeSignatureMode::Exact
                        && universe_declaration(record.owner()) == *target_owner.declaration()
                        && match record.side() {
                            telos_native_meta::NativeDispatch::Instance => side == DispatchSide::Instance,
                            telos_native_meta::NativeDispatch::Class => side == DispatchSide::Class,
                        }
                        && telos_common::selector::Selector::try_decode_exact(record.selector()).is_ok_and(|selector| selector == source_callable.selector)
                })
            });
        let has_typed_arm_candidates = exact_catalog_row_owns
            && source_callable.as_ref().is_some_and(|source_callable| {
                telos_native_surface::NATIVE_SURFACES.iter().any(|record| {
                    record.surface.key.is_typed_arm()
                        && record.surface.signature_mode == telos_native_meta::NativeSignatureMode::Exact
                        && universe_declaration(record.owner()) == *target_owner.declaration()
                        && match record.side() {
                            telos_native_meta::NativeDispatch::Instance => side == DispatchSide::Instance,
                            telos_native_meta::NativeDispatch::Class => side == DispatchSide::Class,
                        }
                        && telos_common::selector::Selector::try_decode_exact(record.selector()).is_ok_and(|selector| selector == source_callable.selector)
                })
            });

        let _is_class_side = syntax.dispatch_side() == DispatchSide::Class;
        let mut catalog_typed_record: Option<&'static telos_native_surface::NativeSurfaceRecord> = None;
        // A catalog row that carries no real type information (every slot
        // `Unknown` or the erased `Object`) cannot own the checked signature:
        // the typed source declaration is published instead, bound to the
        // row's native identity, effects, raises, flow and lifecycle.
        if !syntax.has_body() && syntax.implementation() == telos_common::modifier::ImplementationKind::Native && native_anchor_record.is_none() {
            catalog_typed_record = source_callable
                .as_ref()
                .and_then(|source| untyped_exact_catalog_record(target_owner.declaration(), side, &source.selector));
        }
        if is_exact_case {
            if side == DispatchSide::Class {
                diagnostics.push(SemanticDiagnostic::error_in(
                    ctx.current_module.clone(),
                    DiagnosticCode::EnumCaseStaticBehaviorUnsupported,
                    "case-local behavior on exact enum cases cannot be class-side",
                    syntax.range(),
                ));
                continue;
            }
            if !syntax.has_body() {
                diagnostics.push(SemanticDiagnostic::error_in(
                    ctx.current_module.clone(),
                    DiagnosticCode::EnumCaseDeclarationOnlyBehavior,
                    "case-local behavior on exact enum cases must have an executable body",
                    syntax.range(),
                ));
                continue;
            }
        }

        let classless_intrinsic_native_facade = is_classless_intrinsic_const_native_facade(ctx, target_owner.declaration(), &syntax);

        let is_requirement = if is_enum_root {
            if syntax.has_body() {
                false
            } else {
                let native_catalog_owns = syntax.implementation() == telos_common::modifier::ImplementationKind::Native
                    && (ctx.declarations.intrinsic_runtime_owner(target_owner.declaration()).is_some() || exact_catalog_row_owns)
                    && native_anchor_record.is_none();
                match enum_root_bodyless_member_policy(syntax.implementation(), native_anchor_record.is_some(), native_catalog_owns) {
                    EnumRootBodylessMemberPolicy::Requirement => {
                        if side == DispatchSide::Class {
                            diagnostics.push(SemanticDiagnostic::error_in(
                                ctx.current_module.clone(),
                                DiagnosticCode::EnumCaseStaticBehaviorUnsupported,
                                "class-side requirement is not supported on enums",
                                syntax.range(),
                            ));
                            continue;
                        }
                        true
                    }
                    EnumRootBodylessMemberPolicy::ConcreteImplementation => false,
                    EnumRootBodylessMemberPolicy::CatalogOwnedNative if catalog_typed_record.is_some() => false,
                    EnumRootBodylessMemberPolicy::CatalogOwnedNative => continue,
                    EnumRootBodylessMemberPolicy::Unsupported => {
                        diagnostics.push(SemanticDiagnostic::error_in(
                            ctx.current_module.clone(),
                            DiagnosticCode::ImplBodylessMemberUnsupported,
                            "bodyless enum-root behavior requires a Telos requirement, retained Foreign binding, or canonical native implementation",
                            syntax.range(),
                        ));
                        continue;
                    }
                }
            }
        } else if !is_exact_case {
            if !syntax.has_body() {
                match inherent_bodyless_member_policy(
                    syntax.implementation(),
                    native_anchor_record.is_some(),
                    catalog_typed_record.is_some() || has_typed_arm_candidates,
                    ctx.declarations.intrinsic_runtime_owner(target_owner.declaration()).is_some() || exact_catalog_row_owns,
                    classless_intrinsic_native_facade,
                ) {
                    InherentBodylessMemberPolicy::SourceSignature => {}
                    InherentBodylessMemberPolicy::CatalogOwnedNative => continue,
                    InherentBodylessMemberPolicy::Unsupported => {
                        diagnostics.push(SemanticDiagnostic::error_in(
                            ctx.current_module.clone(),
                            DiagnosticCode::ImplBodylessMemberUnsupported,
                            "bodyless member declarations in inherent impl blocks are not supported",
                            syntax.range(),
                        ));
                        continue;
                    }
                }
            }
            false
        } else {
            false
        };

        let diagnostic_start = ctx.diagnostics.len();
        let projected_resolver = projected_record_keys
            .get(&source_member_idx)
            .map(|projections| crate::types::annotation::ProjectedRecordKeyResolver {
                parent: &impl_resolver,
                projections,
            });
        let signature_resolver: &dyn TypeResolver = projected_resolver.as_ref().map_or(&impl_resolver, |resolver| resolver as &dyn TypeResolver);
        let Some(source_callable) = source_callable.clone() else {
            continue;
        };
        let raw_sig = crate::checker::declaration_signature::semantic_signature_for_impl_member_syntax_as(
            ctx,
            &target_owner,
            signature_resolver,
            resolved_target.generic_signature.as_ref(),
            is_exact_case.then_some(resolved_target.target_type),
            source_callable,
            syntax,
            side,
        );
        // Signature formation owns annotation errors even when the body never
        // reads the invalid parameter. Publish them with the contribution.
        diagnostics.extend(ctx.diagnostics[diagnostic_start..].iter().cloned());
        let Some(raw_sig) = raw_sig else {
            continue;
        };
        if is_class_target && side == DispatchSide::Instance && raw_sig.static_call_contract == StaticCallContract::DeclaredConst {
            diagnostics.push(SemanticDiagnostic::error_in(
                ctx.current_module.clone(),
                DiagnosticCode::ConstNoStaticReceiver,
                format!(
                    "instance member `{}` of class `{}` cannot be declared 'const'; use a `Self.` declaration",
                    raw_sig.selector.encode(),
                    target_owner.declaration().name
                ),
                syntax.range(),
            ));
            continue;
        }

        // Canonicalize signature into target declaration parameter space for covering impls
        let mut final_sig = if let Some(ref instantiation) = covering_instantiation {
            match apply_covering_instantiation_to_signature(ctx.store, instantiation, raw_sig) {
                Ok(signature) => signature,
                Err(error) => {
                    diagnostics.push(SemanticDiagnostic::error_in(
                        ctx.current_module.clone(),
                        DiagnosticCode::ImplSpecializedTargetUnsupported,
                        format!("could not materialize covering inherent member signature: {error}"),
                        syntax.range(),
                    ));
                    continue;
                }
            }
        } else {
            raw_sig
        };

        if let Some(record) = native_anchor_record {
            if let Some(reason) = abi_erased_native_anchor_error(
                ctx.store,
                target_owner.declaration(),
                side,
                &resolved_target.applicability,
                visibility,
                &final_sig,
                record,
            ) {
                diagnostics.push(SemanticDiagnostic::error_in(
                    ctx.current_module.clone(),
                    DiagnosticCode::NativeSignatureMismatch,
                    format!(
                        "native.signature_mismatch: {}::{} ({reason})",
                        target_owner.declaration().name,
                        final_sig.selector.encode()
                    ),
                    syntax.range(),
                ));
                continue;
            }
            final_sig.native_id = Some(record.id());
            final_sig.effects = record.effects();
            final_sig.raises = record.raises();
            final_sig.flow = record.flow();
            final_sig.lifecycle = record.lifecycle();
        }
        if let Some(record) = catalog_typed_record {
            final_sig.native_id = Some(record.id());
            final_sig.effects = record.effects();
            final_sig.raises = record.raises();
            final_sig.flow = record.flow();
            final_sig.lifecycle = record.lifecycle();
        }
        if has_typed_arm_candidates && native_anchor_record.is_none() && catalog_typed_record.is_none() {
            match crate::types::native::bind_native_typed_arm(ctx.store, ctx.declarations, &final_sig) {
                Ok(Some(record)) => {
                    final_sig.native_id = Some(record.id());
                    final_sig.effects = record.effects();
                    final_sig.raises = record.raises();
                    final_sig.flow = record.flow();
                    final_sig.lifecycle = record.lifecycle();
                }
                Ok(None) => {
                    diagnostics.push(SemanticDiagnostic::error_in(
                        ctx.current_module.clone(),
                        DiagnosticCode::NativeSignatureMismatch,
                        format!(
                            "native.signature_mismatch: {}::{} (typed native arm catalog row is unavailable)",
                            target_owner.declaration().name,
                            final_sig.selector.encode()
                        ),
                        syntax.range(),
                    ));
                    continue;
                }
                Err(reason) => {
                    diagnostics.push(SemanticDiagnostic::error_in(
                        ctx.current_module.clone(),
                        DiagnosticCode::NativeSignatureMismatch,
                        format!(
                            "native.signature_mismatch: {}::{} ({reason})",
                            target_owner.declaration().name,
                            final_sig.selector.encode()
                        ),
                        syntax.range(),
                    ));
                    continue;
                }
            }
        }

        // Invariant assertion: published unconditional surface signatures contain no free target-head TypeParameterOwner::Impl(current_impl)
        if domain.is_none() {
            for param in final_sig.parameters.iter() {
                if let DeclaredTypeState::Known(TypeTerm::Canonical(ty)) = param.declared_type.state {
                    debug_assert!(
                        !type_contains_impl_param(ctx.store, ty, impl_id),
                        "published signature parameter contains free impl parameter"
                    );
                }
            }
            if let DeclaredTypeState::Known(TypeTerm::Canonical(ret_ty)) = final_sig.declared_return.state {
                debug_assert!(
                    !type_contains_impl_param(ctx.store, ret_ty, impl_id),
                    "published signature return type contains free impl parameter"
                );
            }
        }

        members.push(InherentMemberContribution {
            callable: final_sig.callable.clone(),
            signature: final_sig,
            visibility,
            source_member: source_member_idx,
            is_requirement,
            has_executable_body_authority: !classless_intrinsic_native_facade,
            body_provenance: CallableDefinitionBodyProvenance::SourceBody,
        });
    }

    InherentImplContribution {
        id: impl_id.clone(),
        target: resolved_target.target,
        source_target_head: resolved_target.target_type,
        generic_signature: resolved_target.generic_signature,
        covering: match resolved_target.applicability {
            InherentImplApplicability::Covering(cov) => Some(cov),
            _ => None,
        },
        is_conditionally_applicable,
        domain,
        members: members.into_boxed_slice(),
        stored_properties: stored_properties.into_boxed_slice(),
        source,
        diagnostics: diagnostics.into_boxed_slice(),
    }
}

#[cfg(test)]
mod completeness_tests {
    use super::{ConformanceCompleteness, ConformanceFailure, ConformanceResolution, RequirementFailure};
    use crate::identity::{DeclarationId, ImplId, ImplLocalId, ModuleId};
    use crate::types::evidence::UnknownReason;
    use crate::types::outcome::{BlockReason, BudgetKind, BudgetReport, DynamicBoundaryObligation};
    use telos_modules::identity::{ModulePath, ResolvedProjectId};

    fn impl_id() -> ImplId {
        ImplId::new(ModuleId::resolved(ResolvedProjectId::from_raw(9), ModulePath::root()), ImplLocalId(4))
    }

    #[test]
    fn inherent_sum_root_matches_applied_case_without_erasing_variant_heads() {
        use super::{ImplApplicabilityResult, InherentImplDomain, InherentImplTarget, check_impl_domain_applicability};
        use crate::identity::VariantId;
        use crate::types::fits::NoHierarchy;
        use crate::types::id::KindId;
        use crate::types::parameter::{TypeParameterData, TypeParameterOwner};
        use crate::types::store::TypeStore;
        use telos_common::selector::Selector;

        let mut store = TypeStore::new();
        let id = impl_id();
        let owner = DeclarationId::new(id.module.clone(), "Sum".into());
        let kind = store.arrow_kind_from_kinds(&[KindId::TYPE], KindId::TYPE);
        let origin = store.nominal_form(owner.clone(), kind);
        let parameter = store.intern_type_parameter(TypeParameterData::new(TypeParameterOwner::Impl(id.clone()), 0, "T", KindId::TYPE));
        let param_form = store.parameter_form(parameter);
        let head_type = store.apply_type_form(origin, &[param_form]).unwrap();
        let concrete = store.unit();
        let root = store.apply_type_form(origin, &[concrete]).unwrap();
        let first = VariantId::new(owner.clone(), Selector::decode("First"));
        let second = VariantId::new(owner.clone(), Selector::decode("Second"));
        let receiver = store.exact_case_type(&first, root).unwrap();
        let sibling_head = store.exact_case_type(&second, head_type).unwrap();

        let domain = InherentImplDomain {
            impl_id: id,
            target: InherentImplTarget::Declaration(owner),
            head_type,
            generic_signature: None,
            constraints: Box::new([]),
        };
        let ImplApplicabilityResult::Applicable(proof) = check_impl_domain_applicability(&mut store, &NoHierarchy, &domain, receiver, receiver, &[]) else {
            panic!("applied sum case must match its root impl");
        };
        assert_eq!(proof.receiver, receiver);
        assert_eq!(proof.bindings.get(&parameter), Some(&concrete));

        let sibling = InherentImplDomain {
            target: InherentImplTarget::ExactEnumCase(second),
            head_type: sibling_head,
            ..domain
        };
        assert!(matches!(
            check_impl_domain_applicability(&mut store, &NoHierarchy, &sibling, receiver, receiver, &[]),
            ImplApplicabilityResult::NotApplicable
        ));
    }

    #[test]
    fn raw_conformance_candidate_reduction_retains_stronger_failures() {
        use super::{ConformanceResolution as R, classify_raw_conformance_candidates};
        let blocked = R::Blocked(BlockReason::UnknownType(UnknownReason::InferenceBlocked));
        let unknown = R::Unknown(UnknownReason::UnderconstrainedTypeVariable);
        let report = BudgetReport::new(BudgetKind::Steps, 3, 4);
        for failures in [vec![blocked.clone(), unknown.clone()], vec![unknown.clone(), blocked.clone()]] {
            assert_eq!(classify_raw_conformance_candidates(Vec::new(), failures), blocked);
        }
        assert_eq!(
            classify_raw_conformance_candidates(Vec::new(), vec![blocked.clone(), R::BudgetExceeded(report.clone())]),
            R::BudgetExceeded(report.clone())
        );
        assert_eq!(
            classify_raw_conformance_candidates(Vec::new(), vec![R::Blocked(BlockReason::BudgetExceeded(report.clone())), R::Cancelled]),
            R::Cancelled
        );
        assert_eq!(
            classify_raw_conformance_candidates(Vec::new(), vec![R::Cancelled, R::InternalFailure("test".into())]),
            R::InternalFailure("test".into())
        );
        assert_eq!(
            classify_raw_conformance_candidates(Vec::new(), vec![blocked, R::CoherenceConflict(Box::new([impl_id()]))]),
            R::CoherenceConflict(Box::new([impl_id()]))
        );
        assert_eq!(classify_raw_conformance_candidates(Vec::new(), vec![R::NotDeclared]), R::NotDeclared);
    }

    #[test]
    fn controlled_discovery_does_not_publish_partial_candidate_inventory() {
        use super::{ConformanceContribution, ConformanceIndex, ConformanceTarget, match_directional_discovery_controlled};
        use crate::diagnostic::SemanticSourceSpan;
        use crate::identity::ConformanceHeadId;
        use crate::traits::TraitRef;
        use crate::types::outcome::{CancellationToken, DiscoveryControl, DiscoveryStop, QueryBudget};
        use crate::types::store::TypeStore;
        use telos_common::range::SourceRange;
        let mut store = TypeStore::new();
        let base = impl_id();
        let target_decl = DeclarationId::new(base.module.clone(), "ControlSubject".into());
        let target = store.nominal(target_decl.clone());
        let other = store.nominal(DeclarationId::new(base.module.clone(), "ControlOther".into()));
        let tr = TraitRef::new(DeclarationId::new(base.module.clone(), "ControlTrait".into()), vec![]);
        let mut index = ConformanceIndex::new();
        for local in [4, 5] {
            let id = ImplId::new(base.module.clone(), ImplLocalId(local));
            index.insert(ConformanceContribution {
                head_id: ConformanceHeadId::new(id.clone(), 0),
                impl_id: id,
                source_module: base.module.clone(),
                trait_ref: tr.clone(),
                target: ConformanceTarget::Declaration(target_decl.clone()),
                target_head: target,
                generic_signature: None,
                authorized: true,
                eligible: true,
                source: SemanticSourceSpan::new(base.module.clone(), SourceRange::default()),
                diagnostics: Box::new([]),
            });
        }
        let cancellation = CancellationToken::new();
        for exact in [true, false] {
            let mut run = |budget: &mut QueryBudget| {
                let mut control = DiscoveryControl::new(budget, &cancellation);
                if exact {
                    index.query_exact_controlled(&mut store, target, &tr, None, &mut control, 0, &mut 0)
                } else {
                    index.query_target_controlled(&mut store, target, None, &mut control, 0, &mut 0)
                }
            };
            // The first candidate matches after contribution, matcher and
            // identity-parameter traversal entries. A second candidate is
            // still required before any inventory is usable.
            let mut budget = QueryBudget::new(3);
            assert!(matches!(run(&mut budget), Err(DiscoveryStop::BudgetExceeded(report))
                if report == BudgetReport::new(BudgetKind::Steps, 3, 4)));
            assert_eq!(budget.steps_taken, 4);
            let mut budget = QueryBudget::default();
            let complete = run(&mut budget).unwrap();
            assert_eq!(complete.matches.len(), 2);
            assert!(complete.unresolved.is_empty());
            assert_eq!(budget.steps_taken, 6);
        }
        let mut budget = QueryBudget::new(1);
        assert!(matches!(
            match_directional_discovery_controlled(&mut store, &base, std::iter::once((target, other)), &mut DiscoveryControl::new(&mut budget, &cancellation), 0, &mut 0),
            Err(DiscoveryStop::BudgetExceeded(report)) if report == BudgetReport::new(BudgetKind::Steps, 1, 2)
        ));
        cancellation.cancel();
        let mut budget = QueryBudget::default();
        assert!(matches!(
            index.query_exact_controlled(&mut store, target, &tr, None, &mut DiscoveryControl::new(&mut budget, &cancellation), 0, &mut 0),
            Err(DiscoveryStop::Cancelled)
        ));
        assert_eq!(budget.steps_taken, 0);
    }

    #[test]
    fn inherited_discovery_prunes_only_authenticated_leaf_contracts() {
        use super::{ConformanceContribution, ConformanceDiscoveryKey, ConformanceIndex, ConformanceTarget};
        use crate::diagnostic::SemanticSourceSpan;
        use crate::identity::ConformanceHeadId;
        use crate::traits::{TraitRef, TraitSurface, TraitSurfaceTable};
        use crate::types::outcome::{CancellationToken, DiscoveryControl, DiscoveryStop, QueryBudget};
        use crate::types::store::TypeStore;
        use std::collections::BTreeSet;
        use std::sync::Arc;
        use telos_common::range::SourceRange;

        let base = impl_id();
        let decl = |name: &str| DeclarationId::new(base.module.clone(), name.into());
        let mut store = TypeStore::new();
        let target_decl = decl("InheritedSubject");
        let target = store.nominal(target_decl.clone());
        let requested = decl("InheritedParent");
        let leaf = decl("InheritedLeaf");
        let child = decl("InheritedChild");
        let missing = decl("InheritedMissing");
        let malformed = decl("InheritedMalformed");
        let parent_ref = TraitRef::new(requested.clone(), vec![]);
        let mut surfaces = TraitSurfaceTable::new();
        for declaration in [&requested, &leaf, &malformed] {
            surfaces.insert(Arc::new(TraitSurface::new(declaration.clone(), None)));
        }
        let mut child_surface = TraitSurface::new(child.clone(), None);
        child_surface.direct_supertraits = Box::new([parent_ref.clone()]);
        surfaces.insert(Arc::new(child_surface));
        let mut index = ConformanceIndex::new();
        for (local, declaration) in [&requested, &leaf, &child, &missing, &malformed].into_iter().enumerate() {
            let id = ImplId::new(base.module.clone(), ImplLocalId(local as u32));
            let arguments = if declaration == &malformed { vec![target] } else { vec![] };
            index.insert(ConformanceContribution {
                head_id: ConformanceHeadId::new(id.clone(), 0),
                impl_id: id,
                source_module: base.module.clone(),
                trait_ref: TraitRef::new(declaration.clone(), arguments),
                target: ConformanceTarget::Declaration(target_decl.clone()),
                target_head: target,
                generic_signature: None,
                authorized: true,
                eligible: true,
                source: SemanticSourceSpan::new(base.module.clone(), SourceRange::default()),
                diagnostics: Box::new([]),
            });
        }
        let cancellation = CancellationToken::new();
        let mut reference_budget = QueryBudget::default();
        let reference = index
            .query_target_controlled(
                &mut store,
                target,
                None,
                &mut DiscoveryControl::new(&mut reference_budget, &cancellation),
                0,
                &mut 0,
            )
            .unwrap();
        assert_eq!(reference.matches.len(), 5);

        let mut run = |target, surfaces: &TraitSurfaceTable, budget: &mut QueryBudget, cancel: &CancellationToken| {
            let mut partitions = BTreeSet::new();
            let mut reads = BTreeSet::new();
            let result = index.query_inherited_target_controlled(
                &mut store,
                target,
                &requested,
                surfaces,
                Some(&mut partitions),
                Some(&mut reads),
                &mut DiscoveryControl::new(budget, cancel),
                0,
                &mut 0,
            );
            (result, partitions, reads)
        };
        let mut budget = QueryBudget::default();
        let (result, partitions, reads) = run(target, &surfaces, &mut budget, &cancellation);
        let result = result.unwrap();
        assert_eq!(
            result
                .matches
                .iter()
                .map(|head| head.exact_trait_ref.declaration.clone())
                .collect::<BTreeSet<_>>(),
            BTreeSet::from([child.clone(), missing.clone(), malformed.clone()])
        );
        assert!(result.unresolved.is_empty());
        assert!(budget.steps_taken < reference_budget.steps_taken);
        assert!(reads.contains(&leaf), "the exclusion must observe the leaf surface");
        assert_eq!(
            partitions,
            BTreeSet::from([ConformanceDiscoveryKey::Target {
                targets: Some(vec![ConformanceTarget::Declaration(target_decl.clone())]),
            }])
        );
        // The exact same source-head inventory must admit the former leaf
        // after its trait acquires a parent edge.
        let mut edited = TraitSurface::new(leaf.clone(), None);
        edited.direct_supertraits = Box::new([parent_ref]);
        surfaces.insert(Arc::new(edited));
        let (result, edited_partitions, _) = run(target, &surfaces, &mut QueryBudget::default(), &cancellation);
        assert_eq!(partitions, edited_partitions);
        assert!(result.unwrap().matches.iter().any(|head| head.exact_trait_ref.declaration == leaf));

        let (result, _, _) = run(target, &surfaces, &mut QueryBudget::new(0), &cancellation);
        assert!(matches!(result, Err(DiscoveryStop::BudgetExceeded(_))));
        cancellation.cancel();
        let mut budget = QueryBudget::default();
        let (result, _, _) = run(target, &surfaces, &mut budget, &cancellation);
        assert!(matches!(result, Err(DiscoveryStop::Cancelled)));
        assert_eq!(budget.steps_taken, 0);
    }

    #[test]
    fn directional_pack_projection_stop_cannot_become_candidate_mismatch() {
        use super::{DirectionalDiscoveryMatch as M, match_directional_discovery_controlled};
        use crate::types::id::KindId;
        use crate::types::outcome::{CancellationToken, DiscoveryControl, DiscoveryStop, QueryBudget};
        use crate::types::parameter::{TypeParameterData, TypeParameterOwner};
        use crate::types::store::{LabeledTypePackElement, TupleTypeElement, TypeStore};
        let mut store = TypeStore::new();
        let id = impl_id();
        let p = store.intern_type_parameter(TypeParameterData::new(TypeParameterOwner::Impl(id.clone()), 0, "P", KindId::TYPE_PACK));
        let l = store.intern_type_parameter(TypeParameterData::new(TypeParameterOwner::Impl(id.clone()), 1, "L", KindId::LABELED_TYPE_PACK));
        let p_form = store.parameter_form(p);
        let l_form = store.parameter_form(l);
        let pattern = store.tuple_from_packs(p_form, l_form).unwrap();
        let a = store.nominal(DeclarationId::new(id.module.clone(), "PackProjectionElement".into()));
        let request = store.tuple(Box::new([
            TupleTypeElement::unlabeled(a),
            TupleTypeElement::unlabeled(a),
            TupleTypeElement::labeled("named".into(), a),
        ]));
        let pos = store.type_pack(Box::new([a, a])).unwrap();
        let lab = store
            .labeled_type_pack(Box::new([LabeledTypePackElement {
                label: "named".into(),
                element: a,
            }]))
            .unwrap();
        let cancellation = CancellationToken::new();
        let mut run = |budget: &mut QueryBudget| {
            match_directional_discovery_controlled(
                &mut store,
                &id,
                std::iter::once((pattern, request)),
                &mut DiscoveryControl::new(budget, &cancellation),
                0,
                &mut 0,
            )
        };
        let mut budget = QueryBudget::default();
        assert!(matches!(run(&mut budget), Ok(M::Matched(bindings)) if bindings.get(&p) == Some(&pos) && bindings.get(&l) == Some(&lab)));
        let consumed = budget.steps_taken;
        // Entry into lane projection follows the head comparison. The scan
        // cannot be treated as a failed speculative comparison.
        assert!(consumed > 10);
        for limit in 0..consumed {
            let mut budget = QueryBudget::new(limit);
            assert!(matches!(run(&mut budget), Err(DiscoveryStop::BudgetExceeded(report)) if report == BudgetReport::new(BudgetKind::Steps, limit, limit + 1)));
        }
    }

    #[test]
    fn recursive_directional_matching_preserves_stops_and_absolute_depth() {
        use super::{DirectionalDiscoveryMatch as M, match_directional_discovery_controlled};
        use crate::types::id::KindId;
        use crate::types::outcome::{CancellationToken, DiscoveryControl, DiscoveryStop, QueryBudget};
        use crate::types::parameter::{TypeParameterData, TypeParameterOwner};
        use crate::types::store::TypeStore;
        let mut store = TypeStore::new();
        let id = impl_id();
        let a = store.nominal(DeclarationId::new(id.module.clone(), "RecursiveMatchA".into()));
        let b = store.nominal(DeclarationId::new(id.module.clone(), "RecursiveMatchB".into()));
        let parameter = store.intern_type_parameter(TypeParameterData::new(TypeParameterOwner::Impl(id.clone()), 0, "T", KindId::TYPE));
        let t = store.parameter_form(parameter);
        let kind = store.arrow_kind_from_kinds(&[KindId::TYPE], KindId::TYPE);
        let wrapper = store.nominal_form(DeclarationId::new(id.module.clone(), "RecursiveMatchWrapper".into()), kind);
        let nested = |store: &mut TypeStore, mut term| {
            for _ in 0..4 {
                term = store.apply_type_form(wrapper, &[term]).unwrap();
            }
            term
        };
        let pattern = nested(&mut store, t);
        let request = nested(&mut store, a);
        let distinct = nested(&mut store, b);
        let cancel = CancellationToken::new();
        let mut run = |left, right, budget: &mut QueryBudget, peak: &mut u16| {
            match_directional_discovery_controlled(
                &mut store,
                &id,
                std::iter::once((left, right)),
                &mut DiscoveryControl::new(budget, &cancel),
                5,
                peak,
            )
        };
        // Unequal structural matching, identical-composite parameter
        // collection, and binding occurs checks all require recursive work.
        for (left, right, expected) in [(pattern, request, a), (pattern, pattern, t), (t, request, request)] {
            let mut budget = QueryBudget::default();
            let mut peak = 0;
            assert!(matches!(run(left, right, &mut budget, &mut peak), Ok(M::Matched(bindings)) if bindings.get(&parameter) == Some(&expected)));
            let consumed = budget.steps_taken;
            assert!(consumed > 4);
            assert!(peak >= 9);
            for limit in 0..consumed {
                let mut budget = QueryBudget::new(limit);
                assert!(matches!(run(left, right, &mut budget, &mut 0), Err(DiscoveryStop::BudgetExceeded(report))
                    if report == BudgetReport::new(BudgetKind::Steps, limit, limit + 1)));
                assert_eq!(budget.steps_taken, limit + 1);
            }
            let mut budget = QueryBudget {
                max_type_depth: peak - 1,
                ..QueryBudget::default()
            };
            assert!(matches!(run(left, right, &mut budget, &mut 0), Err(DiscoveryStop::BudgetExceeded(report))
                if report == BudgetReport::new(BudgetKind::TypeDepth, u64::from(peak - 1), u64::from(peak))));
        }
        // A stopped positive traversal must not fall through into a rigid
        // negative certificate. With sufficient allowance the same pair is
        // definitively excluded.
        let mut budget = QueryBudget {
            max_type_depth: 7,
            ..QueryBudget::default()
        };
        assert!(matches!(run(request, distinct, &mut budget, &mut 0), Err(DiscoveryStop::BudgetExceeded(report))
            if report == BudgetReport::new(BudgetKind::TypeDepth, 7, 8)));
        assert!(matches!(run(request, distinct, &mut QueryBudget::default(), &mut 0), Ok(M::Excluded)));
        cancel.cancel();
        let mut budget = QueryBudget::default();
        assert!(matches!(run(pattern, request, &mut budget, &mut 0), Err(DiscoveryStop::Cancelled)));
        assert_eq!(budget.steps_taken, 0);
    }

    #[test]
    fn directional_discovery_requires_rigid_disagreement_and_keeps_bindings_atomic() {
        use super::{DirectionalDiscoveryMatch as M, match_directional_discovery};
        use crate::types::id::KindId;
        use crate::types::parameter::{TypeParameterData, TypeParameterOwner};
        use crate::types::store::TypeStore;

        let mut store = TypeStore::new();
        let id = impl_id();
        let a = store.nominal(DeclarationId::new(id.module.clone(), "A".into()));
        let b = store.nominal(DeclarationId::new(id.module.clone(), "B".into()));
        let parameter = store.intern_type_parameter(TypeParameterData::new(TypeParameterOwner::Impl(id.clone()), 0, "T", KindId::TYPE));
        let t = store.parameter_form(parameter);
        let sibling = store.intern_type_parameter(TypeParameterData::new(TypeParameterOwner::Impl(id.clone()), 1, "V", KindId::TYPE));
        let v = store.parameter_form(sibling);
        let external = store.intern_type_parameter(TypeParameterData::new(
            TypeParameterOwner::Declaration(DeclarationId::new(id.module.clone(), "External".into())),
            0,
            "U",
            KindId::TYPE,
        ));
        let u = store.parameter_form(external);
        let projection = store.associated_projection(
            a,
            crate::traits::TraitRef::new(DeclarationId::new(id.module.clone(), "Family".into()), vec![]),
            crate::traits::AssociatedTypeRequirementId::new(DeclarationId::new(id.module.clone(), "Family".into()), 0),
        );
        let mut decide =
            |equations: &[(crate::types::id::TypeId, crate::types::id::TypeId)]| match_directional_discovery(&mut store, &id, equations.iter().copied());
        for equations in [
            vec![(a, u)],
            vec![(projection, a)],
            vec![(t, u), (t, a)],
            vec![(t, t), (t, a)],
            vec![(t, v), (t, a)],
        ] {
            assert!(matches!(decide(&equations), M::Unresolved), "{equations:?}");
        }
        for equations in [vec![(a, b)], vec![(t, a), (t, b)], vec![(projection, a), (a, b)], vec![(a, b), (projection, a)]] {
            assert!(matches!(decide(&equations), M::Excluded), "{equations:?}");
        }
        assert!(matches!(decide(&[(t, a), (t, a)]), M::Matched(bindings) if bindings.get(&parameter) == Some(&a)));
    }

    #[test]
    fn directional_classifier_uses_caller_resource_authority() {
        use super::{DirectionalDiscoveryMatch as M, match_directional_discovery_controlled};
        use crate::types::id::KindId;
        use crate::types::outcome::{CancellationToken, DiscoveryControl, DiscoveryStop, QueryBudget};
        use crate::types::parameter::{TypeParameterData, TypeParameterOwner};
        use crate::types::store::TypeStore;
        let mut store = TypeStore::new();
        let id = impl_id();
        let three = store.exact_int(3);
        let four = store.exact_int(4);
        let int = store.nominal(crate::core_surface::universe_declaration(telos_native_meta::UniverseKey::Int));
        let classifier = store.intersection(&[three, int]);
        let p =
            store.intern_type_parameter(TypeParameterData::new(TypeParameterOwner::Impl(id.clone()), 0, "N", KindId::TYPE).with_value_classifier(classifier));
        let n = store.parameter_form(p);
        let cancel = CancellationToken::new();
        let mut run = |actual, budget: &mut QueryBudget, peak: &mut u16| {
            match_directional_discovery_controlled(
                &mut store,
                &id,
                std::iter::once((n, actual)),
                &mut DiscoveryControl::new(budget, &cancel),
                4,
                peak,
            )
        };
        let mut budget = QueryBudget::default();
        let mut peak = 0;
        assert!(matches!(run(three, &mut budget, &mut peak), Ok(M::Matched(bindings)) if bindings.get(&p) == Some(&three)));
        let consumed = budget.steps_taken;
        assert!(consumed >= 5);
        assert!(peak >= 6);
        for limit in 0..consumed {
            let mut budget = QueryBudget::new(limit);
            assert!(
                matches!(run(three, &mut budget, &mut 0), Err(DiscoveryStop::BudgetExceeded(report)) if report == BudgetReport::new(BudgetKind::Steps, limit, limit + 1))
            );
            assert_eq!(budget.steps_taken, limit + 1);
        }
        // The fit's own depth is part of the caller's absolute coordinate.
        let mut budget = QueryBudget {
            max_type_depth: 5,
            ..QueryBudget::default()
        };
        assert!(
            matches!(run(three, &mut budget, &mut 0), Err(DiscoveryStop::BudgetExceeded(report)) if report == BudgetReport::new(BudgetKind::TypeDepth, 5, 6))
        );
        // An exhausted fit does not fall through to ordinary candidate
        // mismatch or retain a value binding, even for a mismatching value.
        let mut budget = QueryBudget::new(1);
        assert!(matches!(run(four, &mut budget, &mut 0), Err(DiscoveryStop::BudgetExceeded(report)) if report == BudgetReport::new(BudgetKind::Steps, 1, 2)));
        assert!(!matches!(run(four, &mut QueryBudget::default(), &mut 0), Ok(M::Matched(_))));
        cancel.cancel();
        let mut budget = QueryBudget::default();
        assert!(matches!(run(three, &mut budget, &mut 0), Err(DiscoveryStop::Cancelled)));
        assert_eq!(budget.steps_taken, 0);
    }

    #[test]
    fn directional_value_binder_is_rigid_and_candidate_failure_is_atomic() {
        use crate::static_value::StaticInt;
        use crate::types::id::KindId;
        use crate::types::parameter::{TypeParameterData, TypeParameterOwner};
        use crate::types::store::{StaticArgument, TypeData, TypeStore};
        use std::collections::HashMap;

        let mut store = TypeStore::new();
        let id = impl_id();
        let classifier = store.nominal(crate::core_surface::universe_declaration(telos_native_meta::UniverseKey::Int));
        let n =
            store.intern_type_parameter(TypeParameterData::new(TypeParameterOwner::Impl(id.clone()), 0, "N", KindId::TYPE).with_value_classifier(classifier));
        let m =
            store.intern_type_parameter(TypeParameterData::new(TypeParameterOwner::Impl(id.clone()), 1, "M", KindId::TYPE).with_value_classifier(classifier));
        let n_form = store.parameter_form(n);
        let m_form = store.parameter_form(m);
        let StaticArgument::Value(three) = store.int_argument(StaticInt::new(3.into())) else {
            panic!("expected exact Int")
        };
        let StaticArgument::Value(four) = store.int_argument(StaticInt::new(4.into())) else {
            panic!("expected exact Int")
        };
        let three = store.intern_with_kind(TypeData::Exact(three), KindId::TYPE);
        let four = store.intern_with_kind(TypeData::Exact(four), KindId::TYPE);

        let mut symbolic = HashMap::new();
        assert!(super::match_impl_domain_head(&mut store, n_form, m_form, &id, &mut symbolic));
        assert!(!super::match_impl_domain_head(&mut store, n_form, three, &id, &mut symbolic));
        assert_eq!(symbolic.get(&n), Some(&m_form));
        assert!(!symbolic.contains_key(&m));

        let mut concrete = HashMap::new();
        assert!(super::match_impl_domain_head(&mut store, n_form, three, &id, &mut concrete));
        assert!(super::match_impl_domain_head(&mut store, n_form, three, &id, &mut concrete));
        assert!(!super::match_impl_domain_head(&mut store, n_form, four, &id, &mut concrete));
        assert_eq!(concrete.get(&n), Some(&three));
        let substitution = super::ConformanceMatchMode::Directional {
            impl_id: &id,
            rigid_captures: false,
        };
        assert!(!super::match_conformance_head_with_mode(
            &mut store,
            three,
            four,
            substitution,
            &mut HashMap::new()
        ));
        assert!(!super::unify_conformance_head(&mut store, three, four, &mut HashMap::new()));
        assert!(super::unify_conformance_head(&mut store, n_form, three, &mut HashMap::new()));

        // The same value equation can occur in opposite order in the target
        // and trait heads. It still permits a shared implementation domain.
        for (left, right) in [(n_form, m_form), (m_form, n_form)] {
            let mut overlap = HashMap::new();
            assert!(super::unify_conformance_head(&mut store, left, right, &mut overlap));
            assert!(super::unify_conformance_head(&mut store, right, left, &mut overlap));
            assert!(super::unify_conformance_head(&mut store, right, three, &mut overlap));
            assert!(!super::unify_conformance_head(&mut store, left, four, &mut overlap));
        }
    }

    #[test]
    fn inherent_native_anchor_reaches_source_signature_validation() {
        use super::{InherentBodylessMemberPolicy as P, inherent_bodyless_member_policy as policy};
        use telos_common::modifier::ImplementationKind as I;
        // Tuple and ordinary non-intrinsic owners both need the exact
        // source-owned anchor to survive the bodyless-member gate.
        for catalog_owned in [false, true] {
            assert_eq!(policy(I::Native, true, false, catalog_owned, false), P::SourceSignature);
            assert_eq!(policy(I::Native, false, true, catalog_owned, false), P::SourceSignature);
        }
        assert_eq!(policy(I::Native, false, false, true, false), P::CatalogOwnedNative);
        assert_eq!(policy(I::Native, false, false, false, false), P::Unsupported);
        assert_eq!(policy(I::Telos, false, false, false, false), P::Unsupported);
        assert_eq!(policy(I::Foreign, false, false, false, false), P::Unsupported);
        assert_eq!(policy(I::Intrinsic, false, false, false, false), P::Unsupported);
        assert_eq!(policy(I::Native, false, false, false, true), P::SourceSignature);
    }

    #[test]
    fn enum_root_native_anchor_is_concrete_behavior_not_requirement() {
        use super::EnumRootBodylessMemberPolicy;
        use telos_common::modifier::ImplementationKind;

        assert_eq!(
            super::enum_root_bodyless_member_policy(ImplementationKind::Telos, false, false),
            EnumRootBodylessMemberPolicy::Requirement
        );
        assert_eq!(
            super::enum_root_bodyless_member_policy(ImplementationKind::Native, true, false),
            EnumRootBodylessMemberPolicy::ConcreteImplementation
        );
        assert_eq!(
            super::enum_root_bodyless_member_policy(ImplementationKind::Native, false, true),
            EnumRootBodylessMemberPolicy::CatalogOwnedNative
        );
        assert_eq!(
            super::enum_root_bodyless_member_policy(ImplementationKind::Native, false, false),
            EnumRootBodylessMemberPolicy::Unsupported
        );
        assert_eq!(
            super::enum_root_bodyless_member_policy(ImplementationKind::Foreign, false, false),
            EnumRootBodylessMemberPolicy::ConcreteImplementation
        );
        assert_eq!(
            super::enum_root_bodyless_member_policy(ImplementationKind::Intrinsic, false, false),
            EnumRootBodylessMemberPolicy::Unsupported
        );
    }

    #[test]
    fn completeness_maps_each_non_proven_state_without_collapsing_it() {
        let id = impl_id();
        let failure = RequirementFailure {
            requirement: crate::traits::TraitRequirementId::new(
                DeclarationId::new(id.module.clone(), "Trait".into()),
                telos_common::selector::Selector::getter("value").expect("selector"),
                crate::identity::DispatchSide::Instance,
            ),
            reason: "missing witness".into(),
        };
        let cases: &[(ConformanceCompleteness, fn(ConformanceResolution) -> bool)] = &[
            (
                ConformanceCompleteness::Incomplete {
                    failures: vec![ConformanceFailure::Behavioral(failure)].into_boxed_slice(),
                },
                |r| matches!(r, ConformanceResolution::Incomplete(_)),
            ),
            (ConformanceCompleteness::Unknown(UnknownReason::NoTypeEvidence), |r| {
                matches!(r, ConformanceResolution::Unknown(_))
            }),
            (ConformanceCompleteness::Blocked(BlockReason::RecursiveFixpoint), |r| {
                matches!(r, ConformanceResolution::Blocked(_))
            }),
            (ConformanceCompleteness::Dynamic(DynamicBoundaryObligation { reason: "dynamic".into() }), |r| {
                matches!(r, ConformanceResolution::Dynamic(_))
            }),
            (ConformanceCompleteness::Cancelled, |r| matches!(r, ConformanceResolution::Cancelled)),
            (ConformanceCompleteness::BudgetExceeded(BudgetReport::new(BudgetKind::Steps, 1, 2)), |r| {
                matches!(r, ConformanceResolution::BudgetExceeded(_))
            }),
            (ConformanceCompleteness::InternalFailure("internal".into()), |r| {
                matches!(r, ConformanceResolution::InternalFailure(_))
            }),
        ];
        for (completeness, predicate) in cases {
            assert!(predicate(completeness.clone().into_resolution(id.clone()).expect("non-complete resolution")));
        }
        assert!(ConformanceCompleteness::Complete.into_resolution(id).is_none());
    }

    #[test]
    fn terminal_state_retains_the_stronger_query_outcome() {
        let mut state = Some(ConformanceCompleteness::Unknown(UnknownReason::NoTypeEvidence));
        super::retain_stronger_terminal_state(&mut state, ConformanceCompleteness::Blocked(BlockReason::RecursiveFixpoint));
        assert!(matches!(state, Some(ConformanceCompleteness::Blocked(_))));
    }

    #[test]
    fn conformance_index_differential_and_scaling_parity() {
        use super::{ConformanceContribution, ConformanceHeadId, ConformanceIndex, ConformanceTarget, TraitRef};
        use crate::identity::{DeclarationId, ImplId, ImplLocalId};
        use crate::types::id::KindId;
        use crate::types::store::{TypeData, TypeStore};
        use telos_modules::identity::{ModuleId, ModulePath, ResolvedProjectId};

        fn make_contrib(store: &mut TypeStore, module: &ModuleId, local: u32, trait_name: &str, target_name: &str, eligible: bool) -> ConformanceContribution {
            let impl_id = ImplId::new(module.clone(), ImplLocalId(local));
            let trait_decl = DeclarationId::new(module.clone(), trait_name.into());
            let target_decl = DeclarationId::new(module.clone(), target_name.into());
            let target_head = store.intern_with_kind(
                TypeData::Nominal {
                    declaration: target_decl.clone(),
                },
                KindId::TYPE,
            );
            let trait_ref = TraitRef::new(trait_decl, *Box::new([]));
            let head_id = ConformanceHeadId::new(impl_id.clone(), 0);
            ConformanceContribution {
                head_id,
                impl_id,
                source_module: module.clone(),
                trait_ref,
                target: ConformanceTarget::Declaration(target_decl),
                target_head,
                generic_signature: None,
                authorized: true,
                eligible,
                source: crate::diagnostic::SemanticSourceSpan::new(module.clone(), telos_common::range::SourceRange::new(0, 0)),
                diagnostics: Box::new([]),
            }
        }

        fn measure_with_unrelated(unrelated: usize) -> u64 {
            let mut store = TypeStore::new();
            let mod_a = ModuleId::resolved(ResolvedProjectId::from_raw(1), ModulePath::root());
            let mod_b = ModuleId::resolved(ResolvedProjectId::from_raw(2), ModulePath::root());

            let mut parent = ConformanceIndex::new();
            parent.insert(make_contrib(&mut store, &mod_a, 0, "Show", "Int", true));
            parent.insert(make_contrib(&mut store, &mod_a, 1, "Show", "Int", false));
            let mut index = ConformanceIndex::with_parent(std::sync::Arc::new(parent));

            for i in 0..unrelated {
                index.insert(make_contrib(
                    &mut store,
                    &mod_b,
                    i as u32 + 10,
                    &format!("OtherTrait{i}"),
                    &format!("OtherType{i}"),
                    true,
                ));
            }
            let extra_mod = ModuleId::resolved(ResolvedProjectId::from_raw(3), ModulePath::root());
            index.insert(make_contrib(&mut store, &extra_mod, 1, "Show", "Int", true));
            index.remove_source(&extra_mod);

            let target_decl = DeclarationId::new(mod_a.clone(), "Int".into());
            let target = store.intern_with_kind(TypeData::Nominal { declaration: target_decl }, KindId::TYPE);
            let trait_ref = TraitRef::new(DeclarationId::new(mod_a, "Show".into()), *Box::new([]));

            let ref_matches = index.query_exact_reference(&mut store, target, &trait_ref);

            #[cfg(feature = "perf-observability")]
            let recorder = telos_observability::PerfRecorder::new(telos_observability::PerfRunMetadata::new(
                "conformance_index_test",
                telos_observability::ObservabilityLevel::Summary,
            ));
            #[cfg(feature = "perf-observability")]
            let _guard = recorder.context().install_current_thread();

            let idx_matches = index.query_exact(&mut store, target, &trait_ref);
            assert_eq!(idx_matches, ref_matches, "indexed query_exact must match reference scan");
            assert_eq!(idx_matches.len(), 1);

            let ref_target = index.query_target(&mut store, target);
            assert_eq!(ref_target.len(), 1);

            #[cfg(feature = "perf-observability")]
            {
                return recorder
                    .report()
                    .counters
                    .get(&telos_observability::PerfCounter::ConformanceContributionsExamined)
                    .copied()
                    .unwrap_or(0);
            }
            #[cfg(not(feature = "perf-observability"))]
            0
        }

        let examined_10 = measure_with_unrelated(10);
        let examined_1000 = measure_with_unrelated(1000);
        assert_eq!(examined_10, examined_1000, "unrelated impls must not be examined");
        #[cfg(feature = "perf-observability")]
        assert!(examined_1000 <= 2, "expected O(1) examined contributions, got {examined_1000}");
    }
}
