//! Dispatch models, callable signatures, and selector resolution.

use crate::identity::{CallableId, DeclarationId, ImplId, ModuleId};

pub use crate::identity::DispatchSide;
use crate::surface::DeclarationSurface;
use crate::types::environment::TypeEnvironment;
use crate::types::evidence::TypeKnowledge;
use crate::types::id::TypeId;
use crate::types::relation::TypeHierarchy;
use crate::types::specialization::ReceiverSpecializationStep;
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use telos_common::selector::Selector;
use telos_type_meta::allocation::{AllocationBudget, AllocationError};

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct DispatchTarget {
    pub selector: Selector,
    pub side: DispatchSide,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum DispatchLookup {
    Normal,
    Super { defining_class: DeclarationId, side: DispatchSide },
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct DispatchOwner {
    pub declaration: DeclarationId,
    pub side: DispatchSide,
}

use telos_ast::ast::RestMode;

/// Caller-facing parameter contract representation in dispatch signatures.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum CallableParameterContract {
    Fixed(TypeKnowledge),
    Rest { mode: RestMode, contract: RestValueContractKnowledge },
}

/// The value contract governing a rest parameter's lane or elements in dispatch signatures.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum RestValueContractKnowledge {
    Unconstrained,
    Element(TypeKnowledge),
    Lane(TypeId),
    Invalid(crate::types::evidence::UnknownReason),
}

impl CallableParameterContract {
    pub fn rest_mode(&self) -> RestMode {
        match self {
            Self::Fixed(_) => RestMode::None,
            Self::Rest { mode, .. } => *mode,
        }
    }

    pub fn ty(&self) -> TypeKnowledge {
        match self {
            Self::Fixed(ty) => ty.clone(),
            Self::Rest {
                contract: RestValueContractKnowledge::Element(ty),
                ..
            } => ty.clone(),
            Self::Rest {
                contract: RestValueContractKnowledge::Invalid(reason),
                ..
            } => TypeKnowledge::Unknown(reason.clone()),
            Self::Rest { .. } => TypeKnowledge::Unknown(crate::types::evidence::UnknownReason::NoTypeEvidence),
        }
    }
}

/// Parameter in a callable signature.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CallableParameter {
    pub external_label: Option<String>,
    pub local_name: String,
    pub ty: TypeKnowledge,
    pub rest: RestMode,
    pub contract: CallableParameterContract,
}

impl CallableParameter {
    pub fn new(local_name: impl Into<String>, ty: TypeKnowledge) -> Self {
        Self {
            external_label: None,
            local_name: local_name.into(),
            contract: CallableParameterContract::Fixed(ty.clone()),
            ty,
            rest: RestMode::None,
        }
    }

    pub fn with_contract(mut self, contract: CallableParameterContract) -> Self {
        self.rest = contract.rest_mode();
        self.ty = contract.ty();
        self.contract = contract;
        self
    }

    pub fn with_label(mut self, label: impl Into<String>) -> Self {
        self.external_label = Some(label.into());
        self
    }

    pub fn with_rest(mut self, rest: RestMode) -> Self {
        self.rest = rest;
        if self.contract.rest_mode() != rest {
            self.contract = if rest == RestMode::None {
                CallableParameterContract::Fixed(self.ty.clone())
            } else {
                CallableParameterContract::Rest {
                    mode: rest,
                    contract: RestValueContractKnowledge::Element(self.ty.clone()),
                }
            };
        }
        self
    }

    /// Lossless structural projection of the declaration-owned value contract.
    pub fn structural_type(&self, store: &mut crate::types::store::TypeStore) -> Option<crate::types::store::CallableParameterType> {
        use telos_type_meta::declaration::RestValueKindRef as R;
        let (ty, rest_value) = match &self.contract {
            CallableParameterContract::Fixed(knowledge) => (knowledge.ty()?, None),
            CallableParameterContract::Rest { mode, contract } => match contract {
                RestValueContractKnowledge::Unconstrained => (store.any(), Some(R::Unconstrained)),
                RestValueContractKnowledge::Element(knowledge) => (knowledge.ty()?, Some(R::Element)),
                RestValueContractKnowledge::Lane(lane) => {
                    let ty = if store.is_proper_type(*lane) {
                        *lane
                    } else {
                        let pos = if matches!(mode, RestMode::Positional | RestMode::Complete) {
                            store.project_positionals(*lane).ok()?
                        } else {
                            store.type_pack(Box::new([])).ok()?
                        };
                        let lab = if matches!(mode, RestMode::Labeled | RestMode::Complete) {
                            store.project_labeled(*lane).ok()?
                        } else {
                            store.labeled_type_pack(Box::new([])).ok()?
                        };
                        store.pack_from_packs(pos, lab).ok()?
                    };
                    if !store.is_structural_rest_lane_operand(ty) {
                        return None;
                    }
                    (ty, Some(R::Lane))
                }
                RestValueContractKnowledge::Invalid(_) => return None,
            },
        };
        if self.rest != self.contract.rest_mode() || !store.is_proper_type(ty) {
            return None;
        }
        Some(crate::types::store::CallableParameterType {
            label: self.external_label.clone().map(Into::into),
            ty,
            rest: self.rest,
            rest_value,
        })
    }

    pub fn is_rest(&self) -> bool {
        self.rest != RestMode::None
    }
}

/// Complete callable contract for a method, getter, setter, or indexer.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum CallableSemanticKind {
    Ordinary,
    Constructor,
    Native,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CallableSignature {
    pub selector: Selector,
    pub parameters: Vec<CallableParameter>,
    pub return_type: TypeKnowledge,
    pub generics: Option<crate::types::parameter::GenericSignature>,
    /// Callable-owned type parameters that receiver specialization dropped because
    /// the signature never mentions them. They cannot be inferred, but an explicit
    /// `m<T>()` call may still supply them.
    pub phantom_generic_arity: usize,
    pub kind: CallableSemanticKind,
    /// Certified typed route when this surface row has several typed arms.
    ///
    /// `None` for ordinary one-arm behavior. When present, `parameters` and
    /// `return_type` are the sound entry-level projection (per-slot unions);
    /// route-aware consumers must apply the route instead of the projection.
    pub route: Option<std::sync::Arc<crate::routes::DeclaredRouteSet>>,
}

impl CallableSignature {
    pub(crate) fn clone_with_allocation_budget(&self, allocations: &mut AllocationBudget) -> Result<Self, AllocationError> {
        let mut parameters = allocations.vector(self.parameters.len())?;
        for parameter in &self.parameters {
            let contract = match &parameter.contract {
                CallableParameterContract::Fixed(ty) => CallableParameterContract::Fixed(ty.clone_with_allocation_budget(allocations)?),
                CallableParameterContract::Rest { mode, contract } => CallableParameterContract::Rest {
                    mode: *mode,
                    contract: match contract {
                        RestValueContractKnowledge::Unconstrained => RestValueContractKnowledge::Unconstrained,
                        RestValueContractKnowledge::Element(ty) => RestValueContractKnowledge::Element(ty.clone_with_allocation_budget(allocations)?),
                        RestValueContractKnowledge::Lane(ty) => RestValueContractKnowledge::Lane(*ty),
                        RestValueContractKnowledge::Invalid(reason) => RestValueContractKnowledge::Invalid(reason.clone_with_allocation_budget(allocations)?),
                    },
                },
            };
            parameters.push(CallableParameter {
                external_label: parameter.external_label.as_ref().map(|label| allocations.string(label)).transpose()?,
                local_name: allocations.string(&parameter.local_name)?,
                ty: parameter.ty.clone_with_allocation_budget(allocations)?,
                rest: parameter.rest,
                contract,
            });
        }
        Ok(Self {
            selector: crate::traits::clone_selector_with_allocation_budget(&self.selector, allocations)?,
            parameters,
            return_type: self.return_type.clone_with_allocation_budget(allocations)?,
            generics: self
                .generics
                .as_ref()
                .map(|generics| generics.clone_with_allocation_budget(allocations))
                .transpose()?,
            phantom_generic_arity: self.phantom_generic_arity,
            kind: self.kind,
            route: self.route.clone(),
        })
    }

    pub fn new(selector: Selector, parameters: Vec<CallableParameter>, return_type: TypeKnowledge) -> Self {
        Self {
            selector,
            parameters,
            return_type,
            generics: None,
            phantom_generic_arity: 0,
            kind: CallableSemanticKind::Ordinary,
            route: None,
        }
    }

    pub fn with_generics(mut self, generics: crate::types::parameter::GenericSignature) -> Self {
        self.generics = Some(generics);
        self
    }

    pub fn with_kind(mut self, kind: CallableSemanticKind) -> Self {
        self.kind = kind;
        self
    }

    /// Returns whether every slot in this compatibility dispatch projection
    /// currently has a known type. Canonical signature publication does not
    /// depend on this predicate; partial declarations are first-class products.
    pub fn has_complete_types(&self) -> bool {
        self.return_type.ty().is_some() && self.parameters.iter().all(|parameter| parameter.ty.ty().is_some())
    }

    /// Symbolic declaration domain shared by acquisition and selector matching.
    pub fn selector_domain(&self) -> telos_common::selector::SelectorDomain {
        let positional = self.parameters.iter().any(|p| matches!(p.rest, RestMode::Positional | RestMode::Complete));
        let labeled = self.parameters.iter().any(|p| matches!(p.rest, RestMode::Labeled | RestMode::Complete));
        if positional || labeled {
            telos_common::selector::SelectorDomain::with_rest(self.selector.clone(), positional, labeled)
        } else {
            telos_common::selector::SelectorDomain::exact(self.selector.clone())
        }
    }

    pub fn intersects_selector_pattern(&self, pattern: &telos_common::selector::SelectorPattern) -> bool {
        self.selector_domain().intersects(pattern)
    }

    pub fn accepts_selector(&self, selector: &Selector) -> bool {
        self.selector_domain().contains(selector)
    }
}

/// Complete result of resolving dispatch, capturing visited hierarchy trace.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct DispatchSignatureSpecialization {
    pub receiver: TypeId,
    pub declaring_owner: DeclarationId,
    pub environment: TypeEnvironment,
    pub path: Box<[ReceiverSpecializationStep]>,
    pub unspecialized_return: TypeKnowledge,
    pub receiver_parameters_unsaturated: bool,
}

/// Canonical evidence that a dispatch result came from a conditional
/// inherent member.  Consumers may carry this selection through lowering,
/// but must not re-run the domain matcher.
#[derive(Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct ConditionalDispatchSelection {
    pub impl_id: ImplId,
    pub callable: CallableId,
    pub declaring_owner: DeclarationId,
    pub side: DispatchSide,
}

/// Proof-bearing authority for executing one selected conditional inherent
/// callable. The applicability product owns exact impl substitutions and the
/// evidence provenance for its conformance requirements.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ConditionalSelectedCallCapability {
    pub selection: ConditionalDispatchSelection,
    pub applicability: crate::impls::InherentImplSpecialization,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ResolvedDispatch {
    pub callable: CallableId,
    pub signature: CallableSignature,
    pub visibility: telos_common::modifier::Visibility,
    pub access_denied: bool,
    pub specialization: Option<DispatchSignatureSpecialization>,
    pub conditional: Option<ConditionalDispatchSelection>,
    /// Published capability for a selected conditional implementation.
    pub conditional_capability: Option<ConditionalSelectedCallCapability>,
    pub trait_dispatch: Option<crate::trait_dispatch::TraitDispatchSite>,
    /// True when the result is a semantic trait-contract lookup rather than
    /// executable nominal/conditional dispatch.
    pub abstract_contract: bool,
    pub visited_owners: Box<[DeclarationId]>,
}

/// Trace-aware result of resolving a message send selector against a receiver.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum ResolvedDispatchResult {
    Found(Box<ResolvedDispatch>),
    Ambiguous(Vec<ResolvedDispatch>),
    Missing {
        visited_owners: Box<[DeclarationId]>,
    },
    /// A trait candidate existed, but exact conformance proof terminated
    /// without an executable selection. This is not runtime-dynamic dispatch.
    TraitTerminal(crate::trait_dispatch::TraitDispatchTerminal),
    Dynamic,
}

/// The result of resolving a message send selector against a receiver.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum DispatchResult {
    Found(Box<CallableSignature>),
    Ambiguous(Vec<CallableSignature>),
    Missing,
    Dynamic,
}

impl DispatchResult {
    pub fn is_found(&self) -> bool {
        matches!(self, Self::Found(_))
    }

    pub fn signature(&self) -> Option<&CallableSignature> {
        match self {
            Self::Found(sig) => Some(sig),
            _ => None,
        }
    }
}

use crate::impls::{ConditionalInherentMemberSet, InherentImplTarget};
use std::sync::Arc;

/// Trait for querying semantic dispatch targets.
pub trait DispatchResolver {
    fn resolve_dispatch(&self, receiver: TypeId, selector: &Selector, lookup: DispatchLookup) -> DispatchResult;
}

/// A concrete dispatch resolver backed by nominal class surfaces and type interning.
#[derive(Clone, Debug, Default)]
pub struct SurfaceDispatchResolver {
    surfaces: Arc<crate::parent_map::ParentMap<DeclarationId, DeclarationSurface>>,
    effective_routes: Arc<crate::parent_map::ParentMap<crate::routes::EffectiveRouteKey, Arc<crate::routes::EffectiveRouteSet>>>,
    conditional_members: Arc<crate::parent_map::ParentMap<InherentImplTarget, Arc<ConditionalInherentMemberSet>>>,
    conditional_targets_by_owner: HashMap<DeclarationId, BTreeSet<InherentImplTarget>>,
    type_declarations: Arc<crate::parent_map::ParentMap<TypeId, DeclarationId>>,
    inherent_impl_domains: Arc<crate::parent_map::ParentMap<crate::identity::ImplId, Arc<crate::impls::InherentImplDomain>>>,
    module_surfaces: HashMap<ModuleId, BTreeSet<DeclarationId>>,
    declaration_types: HashMap<DeclarationId, BTreeSet<TypeId>>,
}

impl SurfaceDispatchResolver {
    pub fn new() -> Self {
        Self::default()
    }

    /// Builds the immutable dispatch authority retained by an imported
    /// semantic snapshot without growing source-oriented native maps.
    pub(crate) fn from_frozen_import_entries_with_allocation_budget(
        surfaces: Vec<(DeclarationId, DeclarationSurface)>,
        type_declarations: Vec<(TypeId, DeclarationId)>,
        effective_routes: Vec<(crate::routes::EffectiveRouteKey, Arc<crate::routes::EffectiveRouteSet>)>,
        allocations: &mut telos_type_meta::allocation::AllocationBudget,
    ) -> Result<Self, FrozenDispatchImportError> {
        let surfaces = crate::parent_map::ParentMap::from_frozen_entries_with_allocation_budget(surfaces, allocations).map_err(|error| match error {
            crate::parent_map::FrozenParentMapError::Allocation(error) => FrozenDispatchImportError::Allocation(error),
            crate::parent_map::FrozenParentMapError::DuplicateKey => FrozenDispatchImportError::DuplicateOwner,
        })?;
        let type_declarations =
            crate::parent_map::ParentMap::from_frozen_entries_with_allocation_budget(type_declarations, allocations).map_err(|error| match error {
                crate::parent_map::FrozenParentMapError::Allocation(error) => FrozenDispatchImportError::Allocation(error),
                crate::parent_map::FrozenParentMapError::DuplicateKey => FrozenDispatchImportError::DuplicateType,
            })?;
        let effective_routes =
            crate::parent_map::ParentMap::from_frozen_entries_with_allocation_budget(effective_routes, allocations).map_err(|error| match error {
                crate::parent_map::FrozenParentMapError::Allocation(error) => FrozenDispatchImportError::Allocation(error),
                crate::parent_map::FrozenParentMapError::DuplicateKey => FrozenDispatchImportError::DuplicateEffectiveRoute,
            })?;
        Ok(Self {
            surfaces: allocations.arc(surfaces).map_err(FrozenDispatchImportError::Allocation)?,
            effective_routes: allocations.arc(effective_routes).map_err(FrozenDispatchImportError::Allocation)?,
            conditional_members: allocations
                .arc(crate::parent_map::ParentMap::default())
                .map_err(FrozenDispatchImportError::Allocation)?,
            type_declarations: allocations.arc(type_declarations).map_err(FrozenDispatchImportError::Allocation)?,
            inherent_impl_domains: allocations
                .arc(crate::parent_map::ParentMap::default())
                .map_err(FrozenDispatchImportError::Allocation)?,
            conditional_targets_by_owner: HashMap::new(),
            module_surfaces: HashMap::new(),
            declaration_types: HashMap::new(),
        })
    }

    pub(crate) fn with_frozen_conditional_import_entries(
        mut self,
        conditional_members: Vec<(InherentImplTarget, Arc<ConditionalInherentMemberSet>)>,
        inherent_impl_domains: Vec<(crate::identity::ImplId, Arc<crate::impls::InherentImplDomain>)>,
        allocations: &mut telos_type_meta::allocation::AllocationBudget,
    ) -> Result<Self, FrozenDispatchImportError> {
        let conditional_members =
            crate::parent_map::ParentMap::from_frozen_entries_with_allocation_budget(conditional_members, allocations).map_err(|error| match error {
                crate::parent_map::FrozenParentMapError::Allocation(error) => FrozenDispatchImportError::Allocation(error),
                crate::parent_map::FrozenParentMapError::DuplicateKey => FrozenDispatchImportError::DuplicateConditionalTarget,
            })?;
        let inherent_impl_domains =
            crate::parent_map::ParentMap::from_frozen_entries_with_allocation_budget(inherent_impl_domains, allocations).map_err(|error| match error {
                crate::parent_map::FrozenParentMapError::Allocation(error) => FrozenDispatchImportError::Allocation(error),
                crate::parent_map::FrozenParentMapError::DuplicateKey => FrozenDispatchImportError::DuplicateDomain,
            })?;
        self.conditional_members = allocations.arc(conditional_members).map_err(FrozenDispatchImportError::Allocation)?;
        self.inherent_impl_domains = allocations.arc(inherent_impl_domains).map_err(FrozenDispatchImportError::Allocation)?;
        Ok(self)
    }

    /// Attaches canonical dispatch products without copying surfaces or registrations.
    pub fn with_parent(parent: Arc<Self>) -> Self {
        Self {
            surfaces: Arc::new(crate::parent_map::ParentMap::with_parent(parent.surfaces.clone())),
            effective_routes: Arc::new(crate::parent_map::ParentMap::with_parent(parent.effective_routes.clone())),
            conditional_members: Arc::new(crate::parent_map::ParentMap::with_parent(parent.conditional_members.clone())),
            type_declarations: Arc::new(crate::parent_map::ParentMap::with_parent(parent.type_declarations.clone())),
            inherent_impl_domains: Arc::new(crate::parent_map::ParentMap::with_parent(parent.inherent_impl_domains.clone())),
            ..Self::default()
        }
    }

    pub fn register_conditional_members(&mut self, target: InherentImplTarget, members: Arc<ConditionalInherentMemberSet>) {
        self.conditional_targets_by_owner
            .entry(target.declaration().clone())
            .or_default()
            .insert(target.clone());
        let domain_map = Arc::make_mut(&mut self.inherent_impl_domains);
        for member in &members.members {
            if !domain_map.contains_key(&member.impl_id) {
                domain_map.insert(member.impl_id.clone(), member.domain.clone());
            }
        }
        Arc::make_mut(&mut self.conditional_members).insert(target, members);
    }

    pub fn inherent_impl_domain(&self, impl_id: &crate::identity::ImplId) -> Option<&Arc<crate::impls::InherentImplDomain>> {
        self.inherent_impl_domains.get(impl_id)
    }

    /// Exact type-to-declaration registrations owned by this dispatch authority.
    /// Used when composing immutable artifact generations; callers must retain
    /// declaration ownership checks rather than inferring registrations from
    /// nominal forms.
    pub(crate) fn type_declarations(&self) -> &crate::parent_map::ParentMap<TypeId, DeclarationId> {
        &self.type_declarations
    }

    /// Receiver-relative effective routes retained by this authority.
    ///
    /// Immutable multi-artifact composition uses this census to preserve
    /// generation-owned route products without reconstructing them from
    /// declaration surfaces.
    pub(crate) fn effective_routes(&self) -> &crate::parent_map::ParentMap<crate::routes::EffectiveRouteKey, Arc<crate::routes::EffectiveRouteSet>> {
        &self.effective_routes
    }

    /// Exact inherent-implementation domains retained by this authority.
    pub(crate) fn inherent_impl_domains(&self) -> &crate::parent_map::ParentMap<crate::identity::ImplId, Arc<crate::impls::InherentImplDomain>> {
        &self.inherent_impl_domains
    }

    /// Installs one already-validated inherent implementation domain.
    /// Conditional member registration may subsequently reference the same
    /// domain without duplicating it.
    pub(crate) fn register_inherent_impl_domain(&mut self, impl_id: crate::identity::ImplId, domain: Arc<crate::impls::InherentImplDomain>) {
        Arc::make_mut(&mut self.inherent_impl_domains).insert(impl_id, domain);
    }

    pub fn get_conditional_members(&self, target: &InherentImplTarget) -> Option<&Arc<ConditionalInherentMemberSet>> {
        self.conditional_members.get(target)
    }

    pub fn conditional_members(&self) -> &crate::parent_map::ParentMap<InherentImplTarget, Arc<ConditionalInherentMemberSet>> {
        &self.conditional_members
    }

    pub fn register_surface(&mut self, decl: DeclarationId, surface: DeclarationSurface) {
        self.module_surfaces.entry(decl.module.clone()).or_default().insert(decl.clone());
        Arc::make_mut(&mut self.surfaces).insert(decl, surface);
    }

    /// Publishes a receiver-relative route product owned by this dispatch
    /// authority.  Consumers must not reconstruct inherited route order from
    /// declaration surfaces once this product exists.
    pub fn register_effective_route(&mut self, route: crate::routes::EffectiveRouteSet) {
        let key = route.key.clone();
        Arc::make_mut(&mut self.effective_routes).insert(key, Arc::new(route));
    }

    pub(crate) fn replace_effective_routes(&mut self, owner: &DeclarationId, routes: &[Arc<crate::routes::EffectiveRouteSet>]) {
        let effective = Arc::make_mut(&mut self.effective_routes);
        effective.retain(|key, _| &key.receiver != owner);
        for route in routes {
            debug_assert_eq!(&route.key.receiver, owner);
            effective.insert(route.key.clone(), Arc::clone(route));
        }
    }

    pub fn effective_route(&self, receiver: &DeclarationId, side: DispatchSide, selector: &Selector) -> Option<&Arc<crate::routes::EffectiveRouteSet>> {
        self.effective_routes.get(&crate::routes::EffectiveRouteKey {
            receiver: receiver.clone(),
            side,
            selector: selector.clone(),
        })
    }

    /// Returns all frozen effective routes for one receiver and dispatch side
    /// in key order. This is the only enumeration surface for consumers that
    /// need to derive receiver-relative closures; they must not reconstruct
    /// inherited routes from declaration members.
    pub fn effective_routes_for(&self, receiver: &DeclarationId, side: DispatchSide) -> Vec<Arc<crate::routes::EffectiveRouteSet>> {
        self.effective_routes
            .iter()
            .filter(|(key, _)| &key.receiver == receiver && key.side == side)
            .map(|(_, route)| Arc::clone(route))
            .collect()
    }

    /// Returns the receiver-relative ordinary callable closure for one dispatch
    /// side, excluding selectors governed by a canonical effective route.
    ///
    /// Lookup remains receiver-first and selector-shadowing: the first
    /// declaration row wins. Class-side traversal stops before the separate
    /// Class-instance fallback root, which is not part of a user declaration's
    /// publication closure.
    pub fn effective_direct_callables(&self, hierarchy: &dyn TypeHierarchy, receiver: &DeclarationId, side: DispatchSide) -> Vec<CallableId> {
        let mut seen = BTreeSet::new();
        let mut selected = BTreeMap::<Selector, CallableId>::new();

        for owner in self.dispatch_owners(hierarchy, receiver, side) {
            if owner.side != side {
                break;
            }
            let Some(surface) = self.surfaces.get(&owner.declaration) else {
                continue;
            };
            for (selector, signature) in surface.surface(owner.side).callable_signatures.iter() {
                if !seen.insert(selector.clone()) {
                    continue;
                }
                // A compiler image can certify a declaration-local route
                // without publishing its inherited effective bindings.
                if signature.route.is_some() || self.effective_route(receiver, side, selector).is_some() {
                    continue;
                }
                if let Some(callable) = surface.get_callable_id(owner.side, selector) {
                    selected.insert(selector.clone(), callable.clone());
                }
            }
        }

        selected.into_values().collect()
    }

    pub fn register_type(&mut self, ty: TypeId, decl: DeclarationId) {
        self.declaration_types.entry(decl.clone()).or_default().insert(ty);
        Arc::make_mut(&mut self.type_declarations).insert(ty, decl);
    }

    /// Clears local impl domains before rebuilding their owning source module.
    /// Canonical parent entries are immutable and remain untouched.
    pub(crate) fn remove_inherent_impl_domains_for_module(&mut self, module: &telos_modules::identity::ModuleId) {
        Arc::make_mut(&mut self.inherent_impl_domains).retain(|impl_id, _| &impl_id.module != module);
    }

    /// Removes declaration-owned dispatch surfaces and type registrations.
    pub fn remove_module(&mut self, module: &telos_modules::identity::ModuleId) {
        self.remove_inherent_impl_domains_for_module(module);
        let removed = self.module_surfaces.remove(module).unwrap_or_default();
        for declaration in removed {
            self.remove_surface(&declaration);
        }
    }

    /// Removes one declaration surface and only the type registrations owned
    /// by that declaration.
    pub fn remove_surface(&mut self, declaration: &DeclarationId) {
        // Effective routes are receiver-relative publication products. Remove
        // the local products owned by a replaced declaration together with its
        // surface; otherwise an incremental rebuild can retain stale inherited
        // rows even after the declaration no longer exists.
        Arc::make_mut(&mut self.effective_routes).retain(|key, _| &key.receiver != declaration);
        if let Some(targets) = self.conditional_targets_by_owner.remove(declaration) {
            for target in targets {
                Arc::make_mut(&mut self.conditional_members).remove(&target);
            }
        } else {
            Arc::make_mut(&mut self.conditional_members).remove(&InherentImplTarget::Declaration(declaration.clone()));
        }
        let Some(_) = Arc::make_mut(&mut self.surfaces).remove(declaration) else {
            return;
        };
        if let Some(declarations) = self.module_surfaces.get_mut(&declaration.module) {
            declarations.remove(declaration);
            if declarations.is_empty() {
                self.module_surfaces.remove(&declaration.module);
            }
        }
        if let Some(types) = self.declaration_types.remove(declaration) {
            for ty in types {
                Arc::make_mut(&mut self.type_declarations).remove(&ty);
            }
        }
    }

    pub fn get_surface(&self, decl: &DeclarationId) -> Option<&DeclarationSurface> {
        self.surfaces.get(decl)
    }

    pub fn get_surface_mut(&mut self, decl: &DeclarationId) -> Option<&mut DeclarationSurface> {
        Arc::make_mut(&mut self.surfaces).get_mut(decl)
    }

    /// Synchronizes the effective return knowledge of an exact source callable
    /// while retaining its parameters, selector, and declaration identity.
    pub fn update_callable_return_type(&mut self, callable: &CallableId, return_type: TypeKnowledge) -> bool {
        if callable.try_declaration_owner().is_none() {
            // Conformance-local witnesses are semantic proof products, not
            // members of a target-owned inherent dispatch surface.
            return false;
        }
        let Some(surface) = Arc::make_mut(&mut self.surfaces).get_mut(callable.declaration_owner()) else {
            return false;
        };
        let member_surface = surface.surface_mut(callable.side);
        // A case-local or conditional callable must not change a different
        // declaration's ordinary selector row. Require the exact entry.
        if member_surface.callables_by_selector.get(&callable.selector) != Some(callable) {
            return false;
        }
        let Some(signature) = member_surface.callable_signatures.get_mut(&callable.selector) else {
            return false;
        };
        // The selector row belongs to the primary callable. A typed-route row
        // publishes the union of every arm's result; letting one arm replace it
        // would make the published row depend on which arm reported last.
        //
        // A certified route's entry row is the union of every arm result
        // (`route_entry_signature`). Every arm shares the entry selector, so
        // writing one arm's return here would make the row depend on body
        // analysis order and unsoundly narrow it to that arm.
        if !callable.local.is_primary() || signature.route.is_some() {
            return false;
        }
        if signature.return_type == return_type {
            return false;
        }
        signature.return_type = return_type.clone();
        if let Some(id) = member_surface.callables_by_selector.get(&callable.selector).cloned() {
            member_surface.callables.insert(id, return_type);
        }
        true
    }

    pub fn surfaces(&self) -> &Arc<crate::parent_map::ParentMap<DeclarationId, DeclarationSurface>> {
        &self.surfaces
    }

    pub fn surface(&self, decl_id: &DeclarationId) -> Option<&DeclarationSurface> {
        self.surfaces.get(decl_id)
    }

    /// Returns the declaration selected as the runtime/native owner for a registered type form.
    pub fn declaration_for_type(&self, ty: TypeId) -> Option<&DeclarationId> {
        self.type_declarations.get(&ty)
    }

    /// Returns the canonical owner/side traversal for one dispatch receiver.
    ///
    /// Class-object dispatch first walks the parallel class-side hierarchy.
    /// When that hierarchy is exhausted it enters the canonical `Class`
    /// instance behavior root, mirroring the runtime metaclass tower without
    /// materializing semantic metaclass objects.
    pub fn dispatch_owners(&self, hierarchy: &dyn TypeHierarchy, start_decl: &DeclarationId, side: DispatchSide) -> Vec<DispatchOwner> {
        let mut owners = Vec::new();
        let mut visited = HashSet::new();
        let mut current = Some(DispatchOwner {
            declaration: start_decl.clone(),
            side,
        });
        let mut entered_class_object_root = false;

        while let Some(owner) = current {
            if !visited.insert((owner.declaration.clone(), owner.side)) {
                break;
            }
            owners.push(owner.clone());
            current = if let Some(superclass) = hierarchy.superclass(&owner.declaration) {
                Some(DispatchOwner {
                    declaration: superclass.clone(),
                    side: owner.side,
                })
            } else if owner.side == DispatchSide::Class && !entered_class_object_root {
                entered_class_object_root = true;
                Some(DispatchOwner {
                    declaration: crate::core_surface::universe_declaration(telos_native_meta::UniverseKey::Class),
                    side: DispatchSide::Instance,
                })
            } else {
                None
            };
        }

        owners
    }

    pub fn resolve_dispatch_with_trace(
        &self,
        hierarchy: &dyn TypeHierarchy,
        start_decl: &DeclarationId,
        side: DispatchSide,
        selector: &Selector,
    ) -> ResolvedDispatchResult {
        let mut visited = Vec::new();
        for owner in self.dispatch_owners(hierarchy, start_decl, side) {
            visited.push(owner.declaration.clone());
            if let Some(surface) = self.surfaces.get(&owner.declaration) {
                if let Some(sig) = surface.get_callable(owner.side, selector) {
                    let callable_id = surface
                        .get_callable_id(owner.side, selector)
                        .cloned()
                        .unwrap_or_else(|| CallableId::new(owner.declaration.clone(), sig.selector.clone(), owner.side));
                    return ResolvedDispatchResult::Found(Box::new(ResolvedDispatch {
                        callable: callable_id,
                        signature: sig.clone(),
                        visibility: surface.surface(owner.side).callable_visibility.get(&sig.selector).copied().unwrap_or_default(),
                        access_denied: false,
                        specialization: None,
                        conditional: None,
                        conditional_capability: None,
                        trait_dispatch: None,
                        abstract_contract: false,
                        visited_owners: visited.into_boxed_slice(),
                    }));
                }
            }
        }
        ResolvedDispatchResult::Missing {
            visited_owners: visited.into_boxed_slice(),
        }
    }

    pub fn resolve_dispatch_on_owner(
        &self,
        hierarchy: &dyn TypeHierarchy,
        start_decl: &DeclarationId,
        side: DispatchSide,
        selector: &Selector,
    ) -> DispatchResult {
        match self.resolve_dispatch_with_trace(hierarchy, start_decl, side, selector) {
            ResolvedDispatchResult::Found(rd) => DispatchResult::Found(Box::new(rd.signature)),
            ResolvedDispatchResult::Ambiguous(amb) => DispatchResult::Ambiguous(amb.into_iter().map(|rd| rd.signature).collect()),
            ResolvedDispatchResult::Missing { .. } => DispatchResult::Missing,
            ResolvedDispatchResult::TraitTerminal(_) | ResolvedDispatchResult::Dynamic => DispatchResult::Dynamic,
        }
    }

    pub fn resolve_callable_id(
        &self,
        hierarchy: &dyn TypeHierarchy,
        start_decl: &DeclarationId,
        side: DispatchSide,
        selector: &Selector,
    ) -> Option<CallableId> {
        if let Some(route) = self.effective_route(start_decl, side, selector)
            && route.arms.len() == 1
        {
            return match &route.arms[0].binding {
                crate::routes::EffectiveRouteArmBinding::Local { callable } => Some(callable.clone()),
                crate::routes::EffectiveRouteArmBinding::Inherited { parent, parent_rank } => self
                    .effective_route(&parent.receiver, parent.side, &parent.selector)
                    .and_then(|parent_route| parent_route.arms.get(usize::from(*parent_rank)))
                    .map(|arm| arm.arm.source_callable.clone()),
            };
        }
        for owner in self.dispatch_owners(hierarchy, start_decl, side) {
            if let Some(surface) = self.surfaces.get(&owner.declaration) {
                if let Some(sig) = surface.get_callable(owner.side, selector) {
                    return Some(
                        surface
                            .get_callable_id(owner.side, selector)
                            .cloned()
                            .unwrap_or_else(|| CallableId::new(owner.declaration.clone(), sig.selector.clone(), owner.side)),
                    );
                }
            }
        }
        None
    }
}

#[derive(Debug)]
pub(crate) enum FrozenDispatchImportError {
    Allocation(telos_type_meta::allocation::AllocationError),
    DuplicateOwner,
    DuplicateType,
    DuplicateEffectiveRoute,
    DuplicateConditionalTarget,
    DuplicateDomain,
}

#[cfg(test)]
mod parent_tests {
    use super::*;

    #[test]
    fn selector_pattern_intersects_symbolic_rest_lanes() {
        use crate::types::evidence::EvidenceOrigin;
        use telos_common::selector::{SelectorPattern, SelectorSlot};
        let ty = TypeKnowledge::assumed(TypeId(1), EvidenceOrigin::CallableSignature);
        let fixed = CallableParameter::new("head", ty.clone());
        let label = CallableParameter::new("mode", ty.clone()).with_label("mode");
        let rest = |mode| CallableParameter::new("rest", ty.clone()).with_rest(mode);
        let signature = |parameters| {
            CallableSignature::new(
                Selector::method("select", [SelectorSlot::Positional, SelectorSlot::Label("mode".into())]).unwrap(),
                parameters,
                ty.clone(),
            )
        };
        let positional = signature(vec![fixed.clone(), label.clone(), rest(RestMode::Positional)]);
        let labeled = signature(vec![fixed.clone(), label.clone(), rest(RestMode::Labeled)]);
        let complete = signature(vec![fixed.clone(), label.clone(), rest(RestMode::Complete)]);
        let fixed = signature(vec![fixed, label]);
        let pattern = |prefix, suffix| SelectorPattern::named_method("select", prefix, suffix, true).unwrap();
        let pos = SelectorSlot::Positional;
        let extra = SelectorSlot::Label("extra".into());
        let more_positionals = pattern(vec![pos.clone(), pos.clone()], vec![]);
        let more_labels = pattern(vec![], vec![extra.clone()]);
        let both = pattern(vec![pos.clone(), pos], vec![extra.clone()]);
        let wrong_fixed_prefix = pattern(vec![SelectorSlot::Positional, extra], vec![]);
        assert!(positional.intersects_selector_pattern(&more_positionals));
        assert!(!labeled.intersects_selector_pattern(&more_positionals));
        assert!(labeled.intersects_selector_pattern(&more_labels));
        assert!(!positional.intersects_selector_pattern(&more_labels));
        assert!(complete.intersects_selector_pattern(&both));
        assert!(!positional.intersects_selector_pattern(&both));
        assert!(!labeled.intersects_selector_pattern(&both));
        assert!(!fixed.intersects_selector_pattern(&both));
        assert!(!complete.intersects_selector_pattern(&wrong_fixed_prefix));
        assert!(!complete.intersects_selector_pattern(&SelectorPattern::named_method("other", [], [], true).unwrap()));
    }

    #[test]
    fn effective_route_is_the_authoritative_dispatch_row() {
        use crate::routes::{
            EffectiveRouteArm, EffectiveRouteArmBinding, EffectiveRouteArmOrigin, EffectiveRouteKey, EffectiveRouteSet, RouteArm, RouteArmId,
            RouteArmProvenance, RouteBinder, RouteDomainId, RouteSlot, RouteSlotPredicate,
        };
        use crate::types::evidence::EvidenceOrigin;

        let parent = DeclarationId::new(ModuleId::universe_root(), "RouteParent".into());
        let child = DeclarationId::new(ModuleId::universe_root(), "RouteChild".into());
        let selector = Selector::method("choose", [telos_common::selector::SelectorSlot::Positional]).unwrap();
        let callable = CallableId::new(parent.clone(), selector.clone(), DispatchSide::Instance);
        let signature = CallableSignature::new(selector.clone(), vec![], TypeKnowledge::assumed(TypeId(1), EvidenceOrigin::CallableSignature));
        let mut parent_surface = DeclarationSurface::new(Some(parent.clone()));
        parent_surface.add_callable(DispatchSide::Instance, signature);

        let arm = Arc::new(RouteArm {
            id: RouteArmId {
                entry: callable.entry(),
                domain: RouteDomainId {
                    binder: RouteBinder::EMPTY,
                    parameters: Box::new([RouteSlot {
                        label: None,
                        rest: telos_ast::ast::RestMode::None,
                        rest_value: None,
                        ty: TypeId(1),
                    }]),
                },
            },
            source_callable: callable.clone(),
            signature: CallableSignature::new(selector.clone(), vec![], TypeKnowledge::assumed(TypeId(1), EvidenceOrigin::CallableSignature)),
            result: TypeKnowledge::assumed(TypeId(1), EvidenceOrigin::CallableSignature),
            is_final: false,
            is_intrinsic: false,
            predicates: Box::new([RouteSlotPredicate::Always]),
            provenance: RouteArmProvenance { declaration_range: None },
        });
        let effective = EffectiveRouteSet {
            key: EffectiveRouteKey {
                receiver: child.clone(),
                side: DispatchSide::Instance,
                selector: selector.clone(),
            },
            arms: Box::new([EffectiveRouteArm {
                rank: 0,
                arm,
                origin: EffectiveRouteArmOrigin::Inherited { from: parent.clone() },
                binding: EffectiveRouteArmBinding::Local { callable: callable.clone() },
            }]),
            discriminating_slots: Box::new([]),
            expected_slots: Box::new([]),
        };
        let mut dispatch = SurfaceDispatchResolver::new();
        dispatch.register_surface(parent, parent_surface);
        dispatch.register_effective_route(effective);
        let hierarchy = crate::types::relation::MapTypeHierarchy::new();
        assert_eq!(
            dispatch.resolve_callable_id(&hierarchy, &child, DispatchSide::Instance, &selector),
            Some(callable)
        );
    }

    #[test]
    fn removing_a_surface_removes_its_effective_route_products() {
        let owner = DeclarationId::new(ModuleId::universe_root(), "RouteOwner".into());
        let selector = Selector::method("choose", [telos_common::selector::SelectorSlot::Positional]).unwrap();
        let mut dispatch = SurfaceDispatchResolver::new();
        dispatch.register_surface(owner.clone(), DeclarationSurface::new(Some(owner.clone())));
        dispatch.register_effective_route(crate::routes::EffectiveRouteSet {
            key: crate::routes::EffectiveRouteKey {
                receiver: owner.clone(),
                side: DispatchSide::Instance,
                selector: selector.clone(),
            },
            arms: Box::new([]),
            discriminating_slots: Box::new([]),
            expected_slots: Box::new([]),
        });

        assert!(dispatch.effective_route(&owner, DispatchSide::Instance, &selector).is_some());
        dispatch.remove_surface(&owner);
        assert!(dispatch.effective_route(&owner, DispatchSide::Instance, &selector).is_none());
    }

    #[test]
    fn arm_return_updates_leave_selector_rows_they_do_not_own_unchanged() {
        use crate::identity::CallableLocalId;
        use crate::types::evidence::EvidenceOrigin;

        let owner = DeclarationId::new(ModuleId::universe_root(), "Routed".into());
        let selector = Selector::method("pick", [telos_common::selector::SelectorSlot::Label("from".into())]).unwrap();
        let primary = CallableId::new(owner.clone(), selector.clone(), DispatchSide::Instance);
        let union = TypeKnowledge::assumed(TypeId(40), EvidenceOrigin::CallableSignature);
        let arm_return = TypeKnowledge::assumed(TypeId(41), EvidenceOrigin::CallableSignature);

        let mut row = CallableSignature::new(selector.clone(), vec![], union.clone());
        row.route = Some(Arc::new(crate::routes::DeclaredRouteSet {
            entry: primary.entry(),
            binder: crate::routes::RouteBinder { arity: 0 },
            arms: Box::new([]),
            discriminating_slots: Box::new([]),
            expected_slots: Box::new([]),
        }));
        let mut surface = DeclarationSurface::new(Some(owner.clone()));
        surface.add_callable(DispatchSide::Instance, row);
        let mut dispatch = SurfaceDispatchResolver::new();
        dispatch.register_surface(owner.clone(), surface);

        // Neither the primary arm nor a sibling arm may replace the route-entry union.
        assert!(!dispatch.update_callable_return_type(&primary, arm_return.clone()));
        assert!(!dispatch.update_callable_return_type(&primary.with_local(CallableLocalId(2)), arm_return.clone()));
        let published = dispatch.get_surface(&owner).unwrap().get_callable(DispatchSide::Instance, &selector).unwrap();
        assert_eq!(published.return_type, union);

        // A plain row still follows its primary callable, but not a sibling contribution.
        let mut plain = DeclarationSurface::new(Some(owner.clone()));
        plain.add_callable(DispatchSide::Instance, CallableSignature::new(selector.clone(), vec![], union.clone()));
        dispatch.register_surface(owner.clone(), plain);
        assert!(!dispatch.update_callable_return_type(&primary.with_local(CallableLocalId(1)), arm_return.clone()));
        assert!(dispatch.update_callable_return_type(&primary, arm_return.clone()));
        let published = dispatch.get_surface(&owner).unwrap().get_callable(DispatchSide::Instance, &selector).unwrap();
        assert_eq!(published.return_type, arm_return);
    }

    #[test]
    fn dispatch_overlay_resolves_parent_members_and_removes_only_local_registrations() {
        let canonical = DeclarationId::new(ModuleId::universe_root(), "Canonical".into());
        let local = DeclarationId::new(ModuleId::universe_root(), "Local".into());
        let selector = Selector::method("value", []).unwrap();
        let mut surface = DeclarationSurface::new(Some(canonical.clone()));
        surface.add_callable(
            DispatchSide::Instance,
            CallableSignature::new(
                selector.clone(),
                vec![],
                TypeKnowledge::Unknown(crate::types::evidence::UnknownReason::NoTypeEvidence),
            ),
        );
        let mut parent = SurfaceDispatchResolver::new();
        parent.register_surface(canonical.clone(), surface);
        parent.register_type(TypeId(1), canonical.clone());
        let parent = Arc::new(parent);
        let mut overlay = SurfaceDispatchResolver::with_parent(parent.clone());
        assert_eq!(overlay.surfaces().local_len(), 0);
        assert_eq!(overlay.declaration_for_type(TypeId(1)), Some(&canonical));
        assert!(overlay.get_surface_mut(&canonical).is_none());
        let hierarchy = crate::types::relation::MapTypeHierarchy::new();
        assert!(
            overlay
                .resolve_dispatch_on_owner(&hierarchy, &canonical, DispatchSide::Instance, &selector)
                .is_found()
        );
        overlay.register_surface(local.clone(), DeclarationSurface::new(Some(local.clone())));
        overlay.register_type(TypeId(2), local.clone());
        let published = overlay.clone();
        overlay.remove_module(&canonical.module);
        assert!(overlay.get_surface(&local).is_none());
        assert!(published.get_surface(&local).is_some());
        assert!(std::ptr::eq(overlay.get_surface(&canonical).unwrap(), parent.get_surface(&canonical).unwrap()));
        assert_eq!(overlay.declaration_for_type(TypeId(2)), None);
        assert_eq!(overlay.declaration_for_type(TypeId(1)), Some(&canonical));
        assert_eq!(parent.surfaces().len(), 1);
    }
}
