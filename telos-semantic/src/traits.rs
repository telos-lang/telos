//! Canonical semantic products owned by first-class trait declarations.
//!
//! Traits are behavioral declarations, not nominal runtime types. This module
//! therefore stores only the declaration identity, generic contract metadata,
//! and source provenance needed by later C3 trait products.

use crate::declaration_type::{DeclaredTypeBasis, DeclaredTypeFact, DeclaredTypeState};
use crate::diagnostic::SemanticSourceSpan;
use crate::identity::{CallableId, CallableOwnerId, DeclarationId, DispatchSide, ModuleId};
use crate::ordered_map::{FrozenOrderedMapError, OrderedMap};
use crate::parent_map::{FrozenParentMapError, ParentMap};
use crate::signature::{CallableParameterSemantic, CallableSemanticSignature};
use crate::surface::MemberVisibility;
use crate::types::environment::{TypeEnvironment, TypeView};
use crate::types::fits::{Fit, FitFailure, argument_fits};
use crate::types::id::{KindId, TypeId, TypeParameterId};
use crate::types::parameter::GenericSignature;
use crate::types::parameter::{GenericConstraint, TypeTerm};
use crate::types::relation::TypeHierarchy;
use crate::types::store::{StaticArgument, TypeData, TypeStore};
use std::collections::BTreeMap;
use std::sync::Arc;
use telos_ast::ast::{BehaviorMember, TraitDef, TraitMember, TraitPropertyRequirement};
use telos_common::selector::Selector;

/// A canonical reference to an instantiated trait contract.
///
/// A trait reference deliberately is not a [`TypeId`]. It carries contract
/// identity and canonical arguments without introducing a nominal value type,
/// class object, runtime descriptor, or conformance evidence product.
#[derive(Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct TraitRef {
    pub declaration: DeclarationId,
    pub arguments: Box<[TypeId]>,
}

/// Formation failures for a canonical [`TraitRef`].
#[derive(Clone, Debug, Eq, PartialEq, thiserror::Error)]
pub enum TraitRefFormationError {
    #[error("declaration {0:?} is not a trait")]
    NotTrait(DeclarationId),
    #[error("trait {declaration:?} expects {expected} type arguments, got {actual}")]
    Arity {
        declaration: DeclarationId,
        expected: usize,
        actual: usize,
    },
    #[error("trait argument kind mismatch at index {index}: expected {expected:?}, got {actual:?}")]
    Kind { index: usize, expected: KindId, actual: KindId },
    #[error("trait argument at index {index} does not inhabit classifier {expected:?}")]
    Classifier { index: usize, expected: TypeId },
    #[error("trait argument at index {index} is not a valid canonical type")]
    InvalidArgument { index: usize },
    #[error("trait generic constraint {index} is not satisfied")]
    ConstraintUnsatisfied { index: usize },
    #[error("trait generic constraint {index} could not be evaluated due to resource or semantic blocking")]
    ConstraintEvaluationBlocked { index: usize },
    #[error("trait generic constraint {index} cannot be evaluated")]
    ConstraintNotCanonical { index: usize },
}

impl TraitRef {
    pub fn new(declaration: DeclarationId, arguments: impl Into<Box<[TypeId]>>) -> Self {
        Self {
            declaration,
            arguments: arguments.into(),
        }
    }

    pub(crate) fn clone_with_allocation_budget(
        &self,
        allocations: &mut telos_type_meta::allocation::AllocationBudget,
    ) -> Result<Self, telos_type_meta::allocation::AllocationError> {
        let declaration = self.declaration.clone_with_allocation_budget(allocations)?;
        let mut arguments = allocations.vector(self.arguments.len())?;
        arguments.extend_from_slice(&self.arguments);
        let arguments = allocations.boxed_slice(arguments)?;
        Ok(Self { declaration, arguments })
    }

    /// Forms a canonical trait reference verifying declaration identity, arity,
    /// and argument kinds without checking or discharging trait generic constraints.
    pub fn form_identity(
        store: &mut TypeStore,
        headers: &TraitHeaderTable,
        declaration: DeclarationId,
        arguments: &[TypeId],
    ) -> Result<Self, TraitRefFormationError> {
        Self::form_identity_with_hierarchy(store, headers, &crate::types::fits::NoHierarchy, declaration, arguments)
    }

    fn form_identity_with_hierarchy(
        store: &mut TypeStore,
        headers: &TraitHeaderTable,
        hierarchy: &dyn TypeHierarchy,
        declaration: DeclarationId,
        arguments: &[TypeId],
    ) -> Result<Self, TraitRefFormationError> {
        let Some(header) = headers.get(&declaration) else {
            return Err(TraitRefFormationError::NotTrait(declaration));
        };

        Self::form_identity_from_header(store, hierarchy, header, arguments)
    }

    pub(crate) fn form_identity_from_header(
        store: &mut TypeStore,
        hierarchy: &dyn TypeHierarchy,
        header: &TraitHeader,
        arguments: &[TypeId],
    ) -> Result<Self, TraitRefFormationError> {
        let declaration = header.declaration.clone();
        for (index, &argument) in arguments.iter().enumerate() {
            if argument.index() >= store.type_count() {
                return Err(TraitRefFormationError::InvalidArgument { index });
            }
        }

        let expected = header.generic_signature.as_ref().map_or(0, GenericSignature::parameter_count);
        if arguments.len() != expected {
            return Err(TraitRefFormationError::Arity {
                declaration,
                expected,
                actual: arguments.len(),
            });
        }

        if let Some(signature) = &header.generic_signature {
            let mut preceding = crate::types::substitution::TypeSubstitution::new();
            for (index, (&parameter, &identity_argument)) in signature.parameters.iter().zip(arguments.iter()).enumerate() {
                let parameter_data = store.type_parameter(parameter).clone();
                let classifier = parameter_data.value_classifier.unwrap_or_else(|| store.classifier_of_kind(parameter_data.kind));
                let classifier = preceding
                    .try_apply(store, classifier)
                    .map_err(|_| TraitRefFormationError::ConstraintNotCanonical { index })?;
                let argument = trait_argument_for_parameter(store, parameter, identity_argument);
                match argument_fits(store, hierarchy, argument, classifier) {
                    Fit::Yes | Fit::Unknown => {}
                    Fit::No(FitFailure::KindMismatch { expected, actual }) => {
                        return Err(TraitRefFormationError::Kind { index, expected, actual });
                    }
                    Fit::No(FitFailure::NotInClassifier { expected }) => {
                        return Err(TraitRefFormationError::Classifier { index, expected });
                    }
                }
                preceding.bind_classified_term(store, parameter, identity_argument);
            }
        }

        Ok(Self::new(declaration, arguments.to_vec().into_boxed_slice()))
    }

    /// Forms a trait reference from already-resolved canonical type arguments.
    ///
    /// Named declaration resolution remains the caller's responsibility: this
    /// API starts at the canonical `DeclarationId` boundary and verifies that
    /// the id belongs to a published trait header before accepting arguments.
    pub fn form(
        store: &mut TypeStore,
        headers: &TraitHeaderTable,
        hierarchy: &dyn TypeHierarchy,
        declaration: DeclarationId,
        arguments: &[TypeId],
    ) -> Result<Self, TraitRefFormationError> {
        let mut budget = crate::types::outcome::QueryBudget::default();
        let cancellation = crate::types::outcome::CancellationToken::new();
        Self::form_with_control(store, headers, hierarchy, declaration, arguments, &mut budget, &cancellation)
    }

    pub fn form_with_control(
        store: &mut TypeStore,
        headers: &TraitHeaderTable,
        hierarchy: &dyn TypeHierarchy,
        declaration: DeclarationId,
        arguments: &[TypeId],
        budget: &mut crate::types::outcome::QueryBudget,
        cancellation: &crate::types::outcome::CancellationToken,
    ) -> Result<Self, TraitRefFormationError> {
        let identity = Self::form_identity_with_hierarchy(store, headers, hierarchy, declaration.clone(), arguments)?;
        let header = headers.get(&declaration).expect("header was verified by form_identity");
        if let Some(signature) = &header.generic_signature {
            validate_constraints(store, hierarchy, signature, arguments, budget, cancellation)?;
        }
        Ok(identity)
    }
}

/// Stable identity for one behavioral requirement owned by a trait.
#[derive(Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct TraitRequirementId {
    pub owner: DeclarationId,
    pub selector: Selector,
    pub side: DispatchSide,
}

impl TraitRequirementId {
    pub(crate) fn clone_with_allocation_budget(
        &self,
        allocations: &mut telos_type_meta::allocation::AllocationBudget,
    ) -> Result<Self, telos_type_meta::allocation::AllocationError> {
        Ok(Self {
            owner: self.owner.clone_with_allocation_budget(allocations)?,
            selector: clone_selector_with_allocation_budget(&self.selector, allocations)?,
            side: self.side,
        })
    }
}

pub(crate) fn clone_selector_with_allocation_budget(
    selector: &Selector,
    allocations: &mut telos_type_meta::allocation::AllocationBudget,
) -> Result<Selector, telos_type_meta::allocation::AllocationError> {
    use telos_common::selector::{SelectorBase, SelectorSlot};

    let base = match &selector.base {
        SelectorBase::Named(name) => SelectorBase::Named(allocations.string(name)?),
        SelectorBase::Subscript => SelectorBase::Subscript,
    };
    let mut slots = allocations.vector(selector.slots.len())?;
    for slot in selector.slots.iter() {
        slots.push(match slot {
            SelectorSlot::Positional => SelectorSlot::Positional,
            SelectorSlot::Label(label) => SelectorSlot::Label(allocations.string(label)?),
        });
    }
    let slots = allocations.boxed_slice(slots)?;
    Ok(Selector {
        base,
        kind: selector.kind,
        slots,
    })
}

pub(crate) fn clone_selector_pattern_with_allocation_budget(
    pattern: &telos_common::selector::SelectorPattern,
    allocations: &mut telos_type_meta::allocation::AllocationBudget,
) -> Result<telos_common::selector::SelectorPattern, telos_type_meta::allocation::AllocationError> {
    use telos_common::selector::{SelectorBasePattern, SelectorPattern, SelectorSlot};

    let base = match &pattern.base {
        SelectorBasePattern::Named(name) => SelectorBasePattern::Named(allocations.string(name)?),
        SelectorBasePattern::Subscript => SelectorBasePattern::Subscript,
        SelectorBasePattern::Any => SelectorBasePattern::Any,
    };
    let mut prefix = allocations.vector(pattern.prefix.len())?;
    for slot in pattern.prefix.iter() {
        prefix.push(match slot {
            SelectorSlot::Positional => SelectorSlot::Positional,
            SelectorSlot::Label(label) => SelectorSlot::Label(allocations.string(label)?),
        });
    }
    let prefix = allocations.boxed_slice(prefix)?;
    let mut suffix = allocations.vector(pattern.suffix.len())?;
    for slot in pattern.suffix.iter() {
        suffix.push(match slot {
            SelectorSlot::Positional => SelectorSlot::Positional,
            SelectorSlot::Label(label) => SelectorSlot::Label(allocations.string(label)?),
        });
    }
    let suffix = allocations.boxed_slice(suffix)?;
    Ok(SelectorPattern {
        base,
        kind: pattern.kind.clone(),
        prefix,
        suffix,
        has_gap: pattern.has_gap,
    })
}

/// Stable identity for one associated type declaration owned by a trait.
///
/// The source-order index, rather than the spelling, is canonical so that
/// declarations with the same name in different traits (or future repeated
/// declarations diagnosed by the surface builder) cannot alias a behavioral
/// requirement or a type parameter.
#[derive(Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct AssociatedTypeRequirementId {
    pub owner: DeclarationId,
    pub index: u32,
}

impl AssociatedTypeRequirementId {
    pub fn new(owner: DeclarationId, index: u32) -> Self {
        Self { owner, index }
    }

    pub(crate) fn clone_with_allocation_budget(
        &self,
        allocations: &mut telos_type_meta::allocation::AllocationBudget,
    ) -> Result<Self, telos_type_meta::allocation::AllocationError> {
        Ok(Self {
            owner: self.owner.clone_with_allocation_budget(allocations)?,
            index: self.index,
        })
    }
}

/// One associated type requirement published by a trait (e.g. `type Name` or `type Shape: ProductShape`).
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct TraitAssociatedTypeRequirement {
    pub requirement: AssociatedTypeRequirementId,
    pub name: Box<str>,
    pub domain: crate::types::type_member::TypeMemberDomain,
    pub source: SemanticSourceSpan,
}

impl TraitAssociatedTypeRequirement {
    pub fn kind(&self) -> Option<KindId> {
        self.domain.as_kind()
    }
}

/// One published abstract contract member and its optional default source.
///
/// A member of an elaborated surface is either declared by the surface's own
/// trait or inherited through its supertrait closure. Requirement identity is
/// always trait-owned: an inherited member keeps the [`TraitRequirementId`] of
/// the trait that declared it, while [`TraitSurfaceMember::origin`] records the
/// exact supertrait applications whose contracts the member stands for.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct TraitSurfaceMember {
    /// Trait-owned requirement identity.
    pub requirement: TraitRequirementId,
    /// Canonical source callable declared by the requirement owner.
    pub callable: CallableId,
    /// Contract in the surface trait's parameter terms. For an inherited
    /// member this is the contract of its primary application.
    pub signature: CallableSemanticSignature,
    /// Promised access of the requirement.
    pub visibility: MemberVisibility,
    /// Source of the requirement declaration in its owning trait.
    pub source: SemanticSourceSpan,
    /// Zero-based member position in the owning trait declaration. Generated
    /// property accessors share the property's source member index.
    pub source_member_index: usize,
    /// Whether the owning trait supplies a default implementation.
    pub default_present: bool,
    /// Source of that default implementation.
    pub default_source: Option<SemanticSourceSpan>,
    /// Whether this member is declared here or inherited through supertraits.
    pub origin: TraitRequirementOrigin,
}

/// Provenance of one requirement in an elaborated trait surface.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub enum TraitRequirementOrigin {
    /// Declared by the trait that owns the surface.
    #[default]
    Declared,
    /// Inherited from a supertrait application in the elaborated closure.
    ///
    /// Boxed so that declared members, the common case, stay compact.
    Inherited(Box<InheritedRequirementOrigin>),
}

/// The exact supertrait applications that contribute one inherited requirement.
///
/// A diamond that reaches the same exact trait reference twice contributes one
/// application. Distinct applications of one generic parent, such as
/// `Parent<Int>` and `Parent<String>`, are distinct obligations sharing one
/// trait-owned requirement identity: a conformance selects one witness per
/// selector, and that witness must be compatible with every contract.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct InheritedRequirementOrigin {
    /// First application in canonical closure order. Its contract is
    /// [`TraitSurfaceMember::signature`].
    pub application: TraitRef,
    /// Contracts of the remaining distinct applications, in closure order.
    pub additional: Box<[InheritedRequirementContract]>,
}

/// One additional supertrait application of an inherited requirement.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct InheritedRequirementContract {
    /// Exact supertrait application in the surface trait's parameter terms.
    pub application: TraitRef,
    /// Requirement contract specialized for that application.
    pub signature: CallableSemanticSignature,
}

impl TraitRequirementOrigin {
    /// Returns whether the requirement is declared by the surface's own trait.
    pub fn is_declared(&self) -> bool {
        matches!(self, Self::Declared)
    }

    /// Returns the inherited provenance, if any.
    pub fn inherited(&self) -> Option<&InheritedRequirementOrigin> {
        match self {
            Self::Declared => None,
            Self::Inherited(origin) => Some(origin),
        }
    }

    /// Returns whether more than one distinct supertrait application
    /// contributes this requirement.
    pub fn has_multiple_applications(&self) -> bool {
        self.inherited().is_some_and(|origin| !origin.additional.is_empty())
    }
}

impl TraitSurfaceMember {
    /// Iterates every contract this member stands for: the primary contract
    /// followed by any additional application contracts.
    pub fn contracts(&self) -> impl Iterator<Item = &CallableSemanticSignature> {
        std::iter::once(&self.signature).chain(
            self.origin
                .inherited()
                .into_iter()
                .flat_map(|origin| origin.additional.iter().map(|contract| &contract.signature)),
        )
    }

    /// Returns a copy of this member whose primary contract is `signature`.
    /// Used to instantiate an additional application contract through the
    /// same path as the primary one.
    pub fn with_contract(&self, signature: CallableSemanticSignature) -> Self {
        Self {
            signature,
            origin: TraitRequirementOrigin::Declared,
            ..self.clone()
        }
    }
}

/// Immutable trait requirement view after binding the trait parameters and
/// abstract `Self` for one source or exact conformance environment.
///
/// This is a projection of the canonical trait surface. It does not create a
/// new callable identity, alter the published trait surface, or re-run
/// requirement selection. Callable-local generic parameters remain owned by
/// their original callable because materialization only traverses canonical
/// type terms.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct InstantiatedTraitRequirement {
    pub requirement: TraitRequirementId,
    pub callable: CallableId,
    pub signature: CallableSemanticSignature,
    pub visibility: MemberVisibility,
    pub default_callable: Option<CallableId>,
}

pub(crate) fn instantiate_declared_type_fact(store: &mut TypeStore, environment: &TypeEnvironment, fact: &DeclaredTypeFact) -> DeclaredTypeFact {
    let Some(ty) = fact.canonical_type() else {
        return fact.clone();
    };
    let specialized = TypeView::new(ty, environment.clone()).materialize(store);
    match &fact.state {
        DeclaredTypeState::Known(TypeTerm::Canonical(_)) => DeclaredTypeFact::known(TypeTerm::Canonical(specialized), fact.basis),
        DeclaredTypeState::Known(TypeTerm::SelfType(_) | TypeTerm::Infer(_)) | DeclaredTypeState::Dynamic(_) | DeclaredTypeState::Unknown(_) => fact.clone(),
    }
}

impl TraitSurfaceMember {
    /// Materializes this requirement under a bounded canonical environment.
    pub fn instantiate(&self, store: &mut TypeStore, environment: &TypeEnvironment) -> InstantiatedTraitRequirement {
        let mut signature = self.signature.clone();
        let parameters = signature
            .parameters
            .into_vec()
            .into_iter()
            .map(|mut parameter| {
                parameter.declared_type = instantiate_declared_type_fact(store, environment, &parameter.declared_type);
                parameter.contract = match parameter.contract {
                    crate::signature::ParameterContract::Fixed(_) => crate::signature::ParameterContract::Fixed(parameter.declared_type.clone()),
                    crate::signature::ParameterContract::Rest { mode, contract } => crate::signature::ParameterContract::Rest {
                        mode,
                        contract: match contract {
                            crate::signature::RestValueContract::Unconstrained => crate::signature::RestValueContract::Unconstrained,
                            crate::signature::RestValueContract::Element(fact) => {
                                crate::signature::RestValueContract::Element(instantiate_declared_type_fact(store, environment, &fact))
                            }
                            crate::signature::RestValueContract::Lane(lane) => {
                                crate::signature::RestValueContract::Lane(TypeView::new(lane, environment.clone()).materialize(store))
                            }
                            crate::signature::RestValueContract::Invalid(reason) => crate::signature::RestValueContract::Invalid(reason),
                        },
                    },
                };
                parameter.rest = parameter.contract.rest_mode();
                parameter
            })
            .collect::<Vec<_>>();
        signature.parameters = parameters.into_boxed_slice();
        signature.declared_return = instantiate_declared_type_fact(store, environment, &signature.declared_return);
        if let Some(inferred_return) = &mut signature.inferred_return {
            *inferred_return = inferred_return.map_type(|ty| TypeView::new(ty, environment.clone()).materialize(store));
        }
        // A method-level clause such as `<J as Iterator>::Item == Self::Item`
        // is discharged at the call site, where only the method's own binders
        // are still bound, so `Self` and the trait's parameters must be
        // substituted here along with the rest of the signature.
        if let Some(generics) = &mut signature.generics {
            generics.constraints = generics
                .constraints
                .iter()
                .map(|constraint| {
                    crate::types::parameter::map_generic_constraint(
                        constraint,
                        store,
                        |store, ty| TypeView::new(ty, environment.clone()).materialize(store),
                        |store, self_term| {
                            let ty = store.self_type(self_term.clone());
                            TypeTerm::Canonical(TypeView::new(ty, environment.clone()).materialize(store))
                        },
                    )
                })
                .collect();
        }
        InstantiatedTraitRequirement {
            requirement: self.requirement.clone(),
            callable: self.callable.clone(),
            signature,
            visibility: self.visibility,
            default_callable: self.default_present.then(|| self.callable.clone()),
        }
    }
}

/// Precomputed trait requirement layout in canonical BTree key order.
/// Enables O(1) requirement slot lookup for backend lowering without
/// snapshot-wide trait table enumeration.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct TraitRequirementLayout {
    slots: OrderedMap<TraitRequirementId, u32>,
    ordered: Arc<[TraitRequirementId]>,
}

impl TraitRequirementLayout {
    pub fn from_members(members: &OrderedMap<TraitRequirementId, TraitSurfaceMember>) -> Self {
        let mut slots = BTreeMap::new();
        let mut ordered = Vec::with_capacity(members.len());
        for (slot, requirement) in members.keys().enumerate() {
            slots.insert(requirement.clone(), slot as u32);
            ordered.push(requirement.clone());
        }
        Self {
            slots: slots.into(),
            ordered: Arc::from(ordered.into_boxed_slice()),
        }
    }

    pub fn slot(&self, requirement: &TraitRequirementId) -> Option<u32> {
        self.slots.get(requirement).copied()
    }

    pub fn ordered_requirements(&self) -> &[TraitRequirementId] {
        &self.ordered
    }

    pub fn slots(&self) -> &OrderedMap<TraitRequirementId, u32> {
        &self.slots
    }

    fn from_frozen_members_with_allocation_budget(
        members: &OrderedMap<TraitRequirementId, TraitSurfaceMember>,
        allocations: &mut telos_type_meta::allocation::AllocationBudget,
    ) -> Result<Self, FrozenOrderedMapError> {
        let mut slots = allocations.vector(members.len()).map_err(FrozenOrderedMapError::Allocation)?;
        let mut ordered = allocations.vector(members.len()).map_err(FrozenOrderedMapError::Allocation)?;
        for (slot, requirement) in members.keys().enumerate() {
            let slot = u32::try_from(slot).map_err(|_| FrozenOrderedMapError::Allocation(telos_type_meta::allocation::AllocationError::Overflow))?;
            slots.push((
                requirement
                    .clone_with_allocation_budget(allocations)
                    .map_err(FrozenOrderedMapError::Allocation)?,
                slot,
            ));
            ordered.push(
                requirement
                    .clone_with_allocation_budget(allocations)
                    .map_err(FrozenOrderedMapError::Allocation)?,
            );
        }
        let slots = OrderedMap::from_frozen_entries_with_allocation_budget(slots, allocations)?;
        let ordered = allocations.arc_slice(ordered).map_err(FrozenOrderedMapError::Allocation)?;
        Ok(Self { slots, ordered })
    }
}

/// Complete, body-independent behavioral surface for one trait declaration.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct TraitSurface {
    pub declaration: DeclarationId,
    pub generic_signature: Option<GenericSignature>,
    pub direct_supertraits: Box<[TraitRef]>,
    pub transitive_supertraits: Box<[TraitRef]>,
    pub members: OrderedMap<TraitRequirementId, TraitSurfaceMember>,
    pub associated_types: OrderedMap<AssociatedTypeRequirementId, TraitAssociatedTypeRequirement>,
    pub diagnostics: Box<[crate::diagnostic::SemanticDiagnostic]>,
    pub requirement_layout: TraitRequirementLayout,
}

impl TraitSurface {
    pub fn new(declaration: DeclarationId, generic_signature: Option<GenericSignature>) -> Self {
        Self {
            declaration,
            generic_signature,
            direct_supertraits: Box::new([]),
            transitive_supertraits: Box::new([]),
            members: OrderedMap::default(),
            associated_types: OrderedMap::default(),
            diagnostics: Box::new([]),
            requirement_layout: TraitRequirementLayout::default(),
        }
    }

    pub fn requirement_slot(&self, requirement: &TraitRequirementId) -> Option<u32> {
        self.requirement_layout.slot(requirement)
    }

    pub fn requirement_layout(&self) -> &TraitRequirementLayout {
        &self.requirement_layout
    }

    pub fn finalize_requirement_layout(&mut self) {
        self.requirement_layout = TraitRequirementLayout::from_members(&self.members);
    }

    #[allow(clippy::too_many_arguments)]
    pub(crate) fn from_frozen_import_parts(
        declaration: DeclarationId,
        generic_signature: Option<GenericSignature>,
        direct_supertraits: Box<[TraitRef]>,
        transitive_supertraits: Box<[TraitRef]>,
        members: OrderedMap<TraitRequirementId, TraitSurfaceMember>,
        associated_types: OrderedMap<AssociatedTypeRequirementId, TraitAssociatedTypeRequirement>,
        diagnostics: Box<[crate::diagnostic::SemanticDiagnostic]>,
        allocations: &mut telos_type_meta::allocation::AllocationBudget,
    ) -> Result<Self, FrozenOrderedMapError> {
        let requirement_layout = TraitRequirementLayout::from_frozen_members_with_allocation_budget(&members, allocations)?;
        Ok(Self {
            declaration,
            generic_signature,
            direct_supertraits,
            transitive_supertraits,
            members,
            associated_types,
            diagnostics,
            requirement_layout,
        })
    }

    pub fn get(&self, requirement: &TraitRequirementId) -> Option<&TraitSurfaceMember> {
        self.members.get(requirement)
    }

    /// Returns some requirement with this selector, in canonical requirement
    /// order. Use it only for existence checks: an elaborated surface may hold
    /// several distinct requirements with one selector. Use
    /// [`Self::members_for_selector`] whenever the choice matters.
    pub fn get_by_selector(&self, selector: &Selector, side: DispatchSide) -> Option<&TraitSurfaceMember> {
        self.members
            .values()
            .find(|member| member.requirement.selector == *selector && member.requirement.side == side)
    }

    /// Iterates every requirement accepting this selector and side (either by
    /// exact selector match, or via a rest requirement's [`SelectorDomain`]
    /// when no exact requirement owned by the same trait shadows it). More than
    /// one arises when distinct traits in the supertrait closure accept the
    /// same call selector; their requirements remain separate obligations.
    pub fn members_for_selector<'a>(&'a self, selector: &'a Selector, side: DispatchSide) -> impl Iterator<Item = &'a TraitSurfaceMember> + 'a {
        self.members.values().filter(move |member| {
            member.requirement.side == side
                && (member.requirement.selector == *selector
                    || (member.signature.selector_domain().contains(selector)
                        && !self.members.values().any(|exact| {
                            exact.requirement.side == side
                                && exact.requirement.owner == member.requirement.owner
                                && exact.requirement.selector == *selector
                        })))
        })
    }

    pub fn iter(&self) -> impl Iterator<Item = (&TraitRequirementId, &TraitSurfaceMember)> {
        self.members.iter()
    }

    pub fn associated_type(&self, requirement: &AssociatedTypeRequirementId) -> Option<&TraitAssociatedTypeRequirement> {
        self.associated_types.get(requirement)
    }

    /// Resolves an associated-type name in this trait context.
    ///
    /// Associated types stay trait-owned, so a supertrait closure may supply
    /// one name from several traits. Contextual lookup is then ambiguous
    /// (`type-members.md` §4) and this returns `None`; callers that report
    /// diagnostics distinguish the cases with [`Self::associated_types_by_name`].
    pub fn associated_type_by_name(&self, name: &str) -> Option<&TraitAssociatedTypeRequirement> {
        let mut matches = self.associated_types.values().filter(|requirement| requirement.name.as_ref() == name);
        let first = matches.next()?;
        matches.next().is_none().then_some(first)
    }

    /// Iterates every associated-type requirement with this name.
    pub fn associated_types_by_name<'a>(&'a self, name: &'a str) -> impl Iterator<Item = &'a TraitAssociatedTypeRequirement> + 'a {
        self.associated_types.values().filter(move |requirement| requirement.name.as_ref() == name)
    }

    /// Materializes every requirement in stable requirement-id order.
    pub fn instantiate(&self, store: &mut TypeStore, environment: &TypeEnvironment) -> BTreeMap<TraitRequirementId, InstantiatedTraitRequirement> {
        self.members
            .iter()
            .map(|(requirement, member)| (requirement.clone(), member.instantiate(store, environment)))
            .collect()
    }
}

/// Why a trait cannot be formed as the dispatchable existential `any Tr`.
///
/// Rejections name the offending requirement so the formation site can point
/// at it. An undispatchable trait is never repaired by falling back to
/// `Dynamic`.
#[derive(Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub enum ExistentialRejection {
    /// A class-side requirement has no instance receiver to dispatch on.
    ClassSideRequirement {
        /// The class-side requirement.
        requirement: TraitRequirementId,
    },
    /// `Self` appears in an input position (parameter type or method constraint),
    /// so a call could pass a value of the hidden concrete type.
    SelfInInput {
        /// The requirement mentioning `Self` in an input.
        requirement: TraitRequirementId,
    },
    /// An associated type the existential leaves unbound is reachable through
    /// the trait surface.
    UnboundAssociatedType {
        /// The unbound associated-type requirement.
        requirement: AssociatedTypeRequirementId,
    },
}

/// Single dispatchability predicate for `any Tr`, evaluated over the elaborated
/// trait surface (including inherited requirements).
///
/// `bound` lists the associated types the existential fixes. The result is
/// empty exactly when `any Tr` may be formed.
pub fn existential_dispatchability(surface: &TraitSurface, store: &TypeStore, bound: &[(AssociatedTypeRequirementId, TypeId)]) -> Vec<ExistentialRejection> {
    let mut rejections = Vec::new();
    for (requirement, member) in surface.members.iter() {
        if requirement.side == DispatchSide::Class {
            rejections.push(ExistentialRejection::ClassSideRequirement {
                requirement: requirement.clone(),
            });
            continue;
        }
        let in_parameters = member.signature.parameters.iter().any(|parameter| match &parameter.declared_type.state {
            DeclaredTypeState::Known(term) => term_mentions_self(store, term),
            DeclaredTypeState::Dynamic(_) | DeclaredTypeState::Unknown(_) => false,
        });
        let in_constraints = member.signature.generics.as_ref().is_some_and(|generics| {
            generics.constraints.iter().any(|constraint| match constraint {
                GenericConstraint::Subtype { lower, upper } => term_mentions_self(store, lower) || term_mentions_self(store, upper),
                GenericConstraint::Equivalent { left, right } => term_mentions_self(store, left) || term_mentions_self(store, right),
                GenericConstraint::Conforms { subject, trait_ref } => {
                    term_mentions_self(store, subject) || trait_ref.arguments.iter().any(|&argument| type_mentions_self(store, argument))
                }
            })
        });
        if in_parameters || in_constraints {
            rejections.push(ExistentialRejection::SelfInInput {
                requirement: requirement.clone(),
            });
        }
    }
    for requirement in surface.associated_types.keys() {
        if !bound.iter().any(|(fixed, _)| fixed == requirement) {
            rejections.push(ExistentialRejection::UnboundAssociatedType {
                requirement: requirement.clone(),
            });
        }
    }
    rejections
}

fn term_mentions_self(store: &TypeStore, term: &TypeTerm) -> bool {
    match term {
        TypeTerm::SelfType(_) => true,
        TypeTerm::Canonical(ty) => type_mentions_self(store, *ty),
        TypeTerm::Infer(_) => false,
    }
}

#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
enum SelfPolarity {
    Covariant,
    Contravariant,
    Invariant,
}

impl SelfPolarity {
    fn flip(self) -> Self {
        match self {
            Self::Covariant => Self::Contravariant,
            Self::Contravariant => Self::Covariant,
            Self::Invariant => Self::Invariant,
        }
    }

    fn combine(self, variance: crate::types::variance::Variance) -> Self {
        use crate::types::variance::Variance;
        match variance {
            Variance::Covariant => self,
            Variance::Contravariant => self.flip(),
            Variance::Invariant => Self::Invariant,
        }
    }
}

/// Returns whether a sum-root conformance (`impl Tr for Sum`) may soundly
/// discharge a conformance obligation for an exact case (`Sum::Case |= Tr`).
///
/// Sound iff no bare `Self` appears in a covariant or invariant position across
/// the trait's elaborated requirements, constraints, or prerequisite `Self`
/// bounds. Purely contravariant occurrences (such as `Equatable`'s
/// `==(_ other: Self) -> Bool`) and `Self`-free traits (such as `Show`) remain
/// sound because `Sum::Case <: Sum`.
pub fn trait_allows_exact_case_inheritance(surface: &TraitSurface, surfaces: Option<&TraitSurfaceTable>, store: &TypeStore) -> bool {
    let mut visited_traits = std::collections::BTreeSet::new();
    trait_allows_exact_case_inheritance_inner(surface, surfaces, store, &mut visited_traits)
}

fn trait_allows_exact_case_inheritance_inner(
    surface: &TraitSurface,
    surfaces: Option<&TraitSurfaceTable>,
    store: &TypeStore,
    visited_traits: &mut std::collections::BTreeSet<DeclarationId>,
) -> bool {
    if !visited_traits.insert(surface.declaration.clone()) {
        return true;
    }
    let mut seen = std::collections::HashSet::new();
    if let Some(generics) = &surface.generic_signature
        && !constraints_allow_exact_case_inheritance(&generics.constraints, surfaces, store, &mut seen, visited_traits)
    {
        return false;
    }
    for member in surface.members.values() {
        for signature in member.contracts() {
            if let Some(ret_ty) = signature.declared_return.canonical_type()
                && !type_self_polarity_allowed(store, ret_ty, SelfPolarity::Covariant, &mut seen)
            {
                return false;
            }
            if matches!(signature.declared_return.state, DeclaredTypeState::Known(TypeTerm::SelfType(_))) {
                return false;
            }
            if let Some(inferred) = &signature.inferred_return
                && let Some(ret_ty) = inferred.ty()
                && !type_self_polarity_allowed(store, ret_ty, SelfPolarity::Covariant, &mut seen)
            {
                return false;
            }
            for parameter in &signature.parameters {
                if !declared_fact_self_polarity_allowed(store, &parameter.declared_type, SelfPolarity::Contravariant, &mut seen) {
                    return false;
                }
                match &parameter.contract {
                    crate::signature::ParameterContract::Fixed(fact) => {
                        if !declared_fact_self_polarity_allowed(store, fact, SelfPolarity::Contravariant, &mut seen) {
                            return false;
                        }
                    }
                    crate::signature::ParameterContract::Rest { contract, .. } => match contract {
                        crate::signature::RestValueContract::Element(fact) => {
                            if !declared_fact_self_polarity_allowed(store, fact, SelfPolarity::Contravariant, &mut seen) {
                                return false;
                            }
                        }
                        crate::signature::RestValueContract::Lane(lane_ty) => {
                            if !type_self_polarity_allowed(store, *lane_ty, SelfPolarity::Contravariant, &mut seen) {
                                return false;
                            }
                        }
                        crate::signature::RestValueContract::Unconstrained | crate::signature::RestValueContract::Invalid(_) => {}
                    },
                }
            }
            if let Some(generics) = &signature.generics
                && !constraints_allow_exact_case_inheritance(&generics.constraints, surfaces, store, &mut seen, visited_traits)
            {
                return false;
            }
        }
    }
    true
}

fn declared_fact_self_polarity_allowed(
    store: &TypeStore,
    fact: &DeclaredTypeFact,
    polarity: SelfPolarity,
    seen: &mut std::collections::HashSet<(TypeId, SelfPolarity)>,
) -> bool {
    match &fact.state {
        DeclaredTypeState::Known(term) => term_self_polarity_allowed(store, term, polarity, seen),
        DeclaredTypeState::Dynamic(_) | DeclaredTypeState::Unknown(_) => true,
    }
}

fn term_self_polarity_allowed(
    store: &TypeStore,
    term: &TypeTerm,
    polarity: SelfPolarity,
    seen: &mut std::collections::HashSet<(TypeId, SelfPolarity)>,
) -> bool {
    match term {
        TypeTerm::SelfType(_) => polarity == SelfPolarity::Contravariant,
        TypeTerm::Canonical(ty) => type_self_polarity_allowed(store, *ty, polarity, seen),
        TypeTerm::Infer(_) => true,
    }
}

fn constraints_allow_exact_case_inheritance(
    constraints: &[GenericConstraint],
    surfaces: Option<&TraitSurfaceTable>,
    store: &TypeStore,
    seen: &mut std::collections::HashSet<(TypeId, SelfPolarity)>,
    visited_traits: &mut std::collections::BTreeSet<DeclarationId>,
) -> bool {
    for constraint in constraints {
        match constraint {
            GenericConstraint::Subtype { lower, upper } => {
                if !term_self_polarity_allowed(store, lower, SelfPolarity::Contravariant, seen)
                    || !term_self_polarity_allowed(store, upper, SelfPolarity::Covariant, seen)
                {
                    return false;
                }
            }
            GenericConstraint::Equivalent { left, right } => {
                if !term_self_polarity_allowed(store, left, SelfPolarity::Invariant, seen)
                    || !term_self_polarity_allowed(store, right, SelfPolarity::Invariant, seen)
                {
                    return false;
                }
            }
            GenericConstraint::Conforms { subject, trait_ref } => {
                if trait_ref
                    .arguments
                    .iter()
                    .any(|&arg| !type_self_polarity_allowed(store, arg, SelfPolarity::Invariant, seen))
                {
                    return false;
                }
                let subject_is_bare_self = match subject {
                    TypeTerm::SelfType(_) => true,
                    TypeTerm::Canonical(ty) => matches!(store.get(*ty), crate::types::store::TypeData::SelfType(_)),
                    TypeTerm::Infer(_) => false,
                };
                if subject_is_bare_self {
                    let Some(other_surface) = surfaces.and_then(|table| table.get(&trait_ref.declaration)) else {
                        return false;
                    };
                    if !trait_allows_exact_case_inheritance_inner(other_surface, surfaces, store, visited_traits) {
                        return false;
                    }
                } else if !term_self_polarity_allowed(store, subject, SelfPolarity::Invariant, seen) {
                    return false;
                }
            }
        }
    }
    true
}

fn type_self_polarity_allowed(
    store: &TypeStore,
    ty: TypeId,
    polarity: SelfPolarity,
    seen: &mut std::collections::HashSet<(TypeId, SelfPolarity)>,
) -> bool {
    use crate::types::store::{AnonymousTupleRemainder, StaticArgument, TypeData};
    use crate::types::variance::Variance;

    if !seen.insert((ty, polarity)) {
        return true;
    }
    match store.get(ty) {
        TypeData::SelfType(_) => polarity == SelfPolarity::Contravariant,
        TypeData::Applied { origin, arguments } => {
            if !type_self_polarity_allowed(store, *origin, polarity, seen) {
                return false;
            }
            let origin_decl = match store.get(*origin) {
                TypeData::Nominal { declaration } => Some(declaration),
                _ => None,
            };
            for (idx, argument) in arguments.iter().enumerate() {
                let variance = origin_decl
                    .and_then(|decl| store.get_parameter_variance(decl, idx as u32))
                    .unwrap_or(Variance::Invariant);
                let arg_polarity = polarity.combine(variance);
                match argument {
                    StaticArgument::Term(arg_ty) => {
                        if !type_self_polarity_allowed(store, *arg_ty, arg_polarity, seen) {
                            return false;
                        }
                    }
                    StaticArgument::RecordRow(row_id) => {
                        if !record_row_self_polarity_allowed(store, *row_id, arg_polarity, seen) {
                            return false;
                        }
                    }
                    StaticArgument::DynamicType | StaticArgument::Value(_) => {}
                }
            }
            true
        }
        TypeData::Callable(callable) => {
            let flipped = polarity.flip();
            callable
                .parameters
                .iter()
                .all(|parameter| type_self_polarity_allowed(store, parameter.ty, flipped, seen))
                && type_self_polarity_allowed(store, callable.return_type, polarity, seen)
        }
        TypeData::Union(members) | TypeData::Intersection(members) => members
            .iter()
            .all(|&member| type_self_polarity_allowed(store, member, polarity, seen)),
        TypeData::Tuple(tuple) => {
            let check_rem = |rem: AnonymousTupleRemainder, seen: &mut std::collections::HashSet<(TypeId, SelfPolarity)>| match rem {
                AnonymousTupleRemainder::Typed(rem_ty) => type_self_polarity_allowed(store, rem_ty, polarity, seen),
                AnonymousTupleRemainder::None | AnonymousTupleRemainder::Unconstrained => true,
            };
            tuple
                .elements
                .iter()
                .all(|element| type_self_polarity_allowed(store, element.ty, polarity, seen))
                && check_rem(tuple.positional_remainder, seen)
                && check_rem(tuple.labeled_remainder, seen)
        }
        TypeData::Pack(pack) => {
            let check_rem = |rem: AnonymousTupleRemainder, seen: &mut std::collections::HashSet<(TypeId, SelfPolarity)>| match rem {
                AnonymousTupleRemainder::Typed(rem_ty) => type_self_polarity_allowed(store, rem_ty, polarity, seen),
                AnonymousTupleRemainder::None | AnonymousTupleRemainder::Unconstrained => true,
            };
            pack.elements
                .iter()
                .all(|element| type_self_polarity_allowed(store, element.ty, polarity, seen))
                && check_rem(pack.positional_remainder, seen)
                && check_rem(pack.labeled_remainder, seen)
        }
        TypeData::Record(row_id) => record_row_self_polarity_allowed(store, *row_id, polarity, seen),
        TypeData::ExactCase { enum_type, .. } => type_self_polarity_allowed(store, *enum_type, polarity, seen),
        TypeData::AssociatedProjection(projection) => {
            // `Self::Assoc` evaluates under the sum impl's `Self = Sum`, so bare
            // `Self` as a projection subject never fabricates an exact-case type.
            let subject_ok = matches!(store.get(projection.subject), TypeData::SelfType(_))
                || type_self_polarity_allowed(store, projection.subject, SelfPolarity::Invariant, seen);
            subject_ok
                && projection
                    .trait_ref
                    .arguments
                    .iter()
                    .all(|&arg| type_self_polarity_allowed(store, arg, SelfPolarity::Invariant, seen))
        }
        TypeData::Existential { trait_ref, associated } => {
            trait_ref
                .arguments
                .iter()
                .all(|&arg| type_self_polarity_allowed(store, arg, SelfPolarity::Invariant, seen))
                && associated
                    .iter()
                    .all(|(_, arg)| type_self_polarity_allowed(store, *arg, SelfPolarity::Invariant, seen))
        }
        TypeData::TypePack(elements) | TypeData::TypePackConcat(elements) | TypeData::LabeledTypePackConcat(elements) => elements
            .iter()
            .all(|&element| type_self_polarity_allowed(store, element, polarity, seen)),
        TypeData::LabeledTypePack(elements) => elements
            .iter()
            .all(|element| type_self_polarity_allowed(store, element.element, polarity, seen)),
        TypeData::TupleFromPacks { positionals, labeled }
        | TypeData::PackFromPacks { positionals, labeled }
        | TypeData::CompleteTypePack { positionals, labeled } => {
            type_self_polarity_allowed(store, *positionals, polarity, seen)
                && type_self_polarity_allowed(store, *labeled, polarity, seen)
        }
        TypeData::CallableFromPacks {
            positionals,
            labeled,
            return_type,
        } => {
            let flipped = polarity.flip();
            type_self_polarity_allowed(store, *positionals, flipped, seen)
                && type_self_polarity_allowed(store, *labeled, flipped, seen)
                && type_self_polarity_allowed(store, *return_type, polarity, seen)
        }
        _ => !type_contains_self(store, ty),
    }
}

fn record_row_self_polarity_allowed(
    store: &TypeStore,
    row_id: crate::types::id::RecordRowId,
    polarity: SelfPolarity,
    seen: &mut std::collections::HashSet<(TypeId, SelfPolarity)>,
) -> bool {
    use crate::types::row::{AnonymousRecordRemainder, RecordRowTail};
    let row = store.record_row(row_id);
    let fields_ok = row
        .fields
        .iter()
        .all(|field| type_self_polarity_allowed(store, field.ty, polarity, seen));
    let tail_ok = match &row.tail {
        RecordRowTail::Closed | RecordRowTail::Parameter(_) => true,
        RecordRowTail::Projection(ty) => type_self_polarity_allowed(store, *ty, SelfPolarity::Invariant, seen),
        RecordRowTail::Anonymous(AnonymousRecordRemainder::Unconstrained { key_type }) => {
            type_self_polarity_allowed(store, *key_type, SelfPolarity::Invariant, seen)
        }
        RecordRowTail::Anonymous(AnonymousRecordRemainder::Typed { key_type, value_type }) => {
            type_self_polarity_allowed(store, *key_type, SelfPolarity::Invariant, seen)
                && type_self_polarity_allowed(store, *value_type, polarity, seen)
        }
    };
    fields_ok && tail_ok
}

/// Whether `ty` mentions the trait's own `Self` anywhere that is not a
/// projection subject. `Self::Item` is determined by the existential's bound
/// associated types, so only a bare `Self` in an input is unsound.
fn type_mentions_self(store: &TypeStore, ty: TypeId) -> bool {
    use crate::types::store::{StaticArgument, TypeData};
    let mut seen = std::collections::BTreeSet::new();
    let mut pending = vec![ty];
    while let Some(ty) = pending.pop() {
        if !seen.insert(ty) {
            continue;
        }
        match store.get(ty) {
            TypeData::SelfType(_) => return true,
            TypeData::Applied { origin, arguments } => {
                pending.push(*origin);
                pending.extend(arguments.iter().filter_map(|argument| match argument {
                    StaticArgument::Term(ty) => Some(*ty),
                    _ => None,
                }));
            }
            TypeData::Union(members) | TypeData::Intersection(members) => pending.extend(members.iter().copied()),
            TypeData::Tuple(tuple) => pending.extend(tuple.elements.iter().map(|element| element.ty)),
            TypeData::Callable(callable) => {
                pending.extend(callable.parameters.iter().map(|parameter| parameter.ty));
                pending.push(callable.return_type);
            }
            TypeData::Record(row) => pending.extend(store.record_row(*row).fields.iter().map(|field| field.ty)),
            TypeData::ExactCase { enum_type, .. } => pending.push(*enum_type),
            TypeData::AssociatedProjection(projection) => pending.extend(projection.trait_ref.arguments.iter().copied()),
            TypeData::Existential { trait_ref, associated } => {
                pending.extend(trait_ref.arguments.iter().copied());
                pending.extend(associated.iter().map(|(_, ty)| *ty));
            }
            _ => {}
        }
    }
    false
}

/// Trait declarations named by existential types reachable from `ty`.
pub(crate) fn existential_trait_declarations(store: &TypeStore, ty: TypeId) -> Vec<DeclarationId> {
    use crate::types::store::{StaticArgument, TypeData};
    let mut found = Vec::new();
    let mut seen = std::collections::BTreeSet::new();
    let mut pending = vec![ty];
    while let Some(ty) = pending.pop() {
        if !seen.insert(ty) {
            continue;
        }
        match store.get(ty) {
            TypeData::Existential { trait_ref, associated } => {
                if !found.contains(&trait_ref.declaration) {
                    found.push(trait_ref.declaration.clone());
                }
                pending.extend(trait_ref.arguments.iter().copied());
                pending.extend(associated.iter().map(|(_, ty)| *ty));
            }
            TypeData::Applied { origin, arguments } => {
                pending.push(*origin);
                pending.extend(arguments.iter().filter_map(|argument| match argument {
                    StaticArgument::Term(ty) => Some(*ty),
                    _ => None,
                }));
            }
            TypeData::Union(members) | TypeData::Intersection(members) => pending.extend(members.iter().copied()),
            TypeData::Tuple(tuple) => pending.extend(tuple.elements.iter().map(|element| element.ty)),
            TypeData::Callable(callable) => {
                pending.extend(callable.parameters.iter().map(|parameter| parameter.ty));
                pending.push(callable.return_type);
            }
            TypeData::Record(row) => pending.extend(store.record_row(*row).fields.iter().map(|field| field.ty)),
            _ => {}
        }
    }
    found
}

/// Diagnoses `any Tr` annotations in trait-member signatures whose `Tr` is not
/// dispatchable.
///
/// Trait-member annotations are formed while the surfaces are still being built,
/// so formation cannot consult the surface of `Tr`. This pass runs over the
/// finished, elaborated surfaces instead and reports at the member's source
/// range. Only members owned by the surface's own trait are checked, so an
/// inherited member is reported once, by its owner. Like supertrait
/// elaboration, it reports into the module diagnostics and leaves the published
/// surface untouched. `rebuilt_module` limits the pass to modules whose surfaces
/// were rebuilt in this run, so retained diagnostics are not duplicated.
pub(crate) fn check_member_existential_formation(
    store: &TypeStore,
    trait_surfaces: &TraitSurfaceTable,
    rebuilt_module: impl Fn(&ModuleId) -> bool,
    diagnostics_by_module: &mut std::collections::BTreeMap<ModuleId, Vec<crate::diagnostic::SemanticDiagnostic>>,
) {
    for (declaration, surface) in trait_surfaces.iter_local() {
        if !rebuilt_module(&declaration.module) {
            continue;
        }
        for (requirement, member) in surface.members.iter() {
            if requirement.owner != *declaration {
                continue;
            }
            let signature = &member.signature;
            let mut annotated = Vec::new();
            let mut note = |state: &DeclaredTypeState| {
                if let DeclaredTypeState::Known(TypeTerm::Canonical(ty)) = state {
                    annotated.push(*ty);
                }
            };
            for parameter in signature.parameters.iter() {
                note(&parameter.declared_type.state);
            }
            note(&signature.declared_return.state);
            let mut named = Vec::new();
            for ty in annotated {
                for trait_declaration in existential_trait_declarations(store, ty) {
                    if !named.contains(&trait_declaration) {
                        named.push(trait_declaration);
                    }
                }
            }
            for trait_declaration in named {
                let Some(target) = trait_surfaces.get(&trait_declaration) else { continue };
                let trait_ref = TraitRef::new(trait_declaration.clone(), Vec::new());
                for rejection in existential_dispatchability(target, store, &[]) {
                    diagnostics_by_module
                        .entry(member.source.module.clone())
                        .or_default()
                        .push(crate::diagnostic::SemanticDiagnostic::error_in(
                            member.source.module.clone(),
                            crate::diagnostic::DiagnosticCode::ExistentialNotDispatchable,
                            crate::types::annotation::existential_rejection_message(&trait_ref, &rejection),
                            member.source.range,
                        ));
                }
            }
        }
    }
}

type SelectorRequirementBucket = BTreeMap<(Selector, DispatchSide), BTreeMap<DeclarationId, Vec<TraitRequirementId>>>;
type RestRequirementEntry = (TraitRequirementId, telos_common::selector::SelectorDomain);
type RestRequirementBucket = BTreeMap<(telos_common::selector::SelectorBase, DispatchSide), BTreeMap<DeclarationId, Vec<RestRequirementEntry>>>;

fn index_trait_surface(exact_index: &mut SelectorRequirementBucket, rest_index: &mut RestRequirementBucket, surface: &TraitSurface) {
    for (requirement_id, member) in surface.iter() {
        exact_index
            .entry((member.requirement.selector.clone(), member.requirement.side))
            .or_default()
            .entry(surface.declaration.clone())
            .or_default()
            .push(requirement_id.clone());
        if member
            .signature
            .parameters
            .iter()
            .any(|parameter| parameter.rest != telos_ast::ast::RestMode::None)
        {
            let domain = member.signature.selector_domain();
            rest_index
                .entry((member.requirement.selector.base.clone(), member.requirement.side))
                .or_default()
                .entry(surface.declaration.clone())
                .or_default()
                .push((requirement_id.clone(), domain));
        }
    }
}

fn unindex_trait_declaration(exact_index: &mut SelectorRequirementBucket, rest_index: &mut RestRequirementBucket, declaration: &DeclarationId) {
    exact_index.retain(|_, by_trait| {
        by_trait.remove(declaration);
        !by_trait.is_empty()
    });
    rest_index.retain(|_, by_trait| {
        by_trait.remove(declaration);
        !by_trait.is_empty()
    });
}

/// Snapshot-owned trait surfaces keyed by canonical declaration identity.
#[derive(Clone, Debug, Default)]
pub struct TraitSurfaceTable {
    parent: Option<Arc<Self>>,
    entries: ParentMap<DeclarationId, Arc<TraitSurface>>,
    frozen_selector_index: SelectorRequirementBucket,
    local_selector_index: SelectorRequirementBucket,
    frozen_rest_index: RestRequirementBucket,
    local_rest_index: RestRequirementBucket,
}

impl PartialEq for TraitSurfaceTable {
    fn eq(&self, other: &Self) -> bool {
        self.parent == other.parent && self.entries == other.entries
    }
}

impl Eq for TraitSurfaceTable {}

/// Returns the supertrait applications implied by one exact trait reference.
///
/// Each edge is substituted using the exact arguments of the trait that owns
/// that edge before traversal continues. This matters for transitive generic
/// hierarchies such as `Child<T> |= Middle<T>` and `Middle<U> |= Parent<U>`:
/// the parent application is `Parent<T>` for `Child<T>`, then `Parent<Int>`
/// for an exact `Child<Int>` reference.
pub(crate) fn instantiated_supertrait_closure(surfaces: &TraitSurfaceTable, trait_ref: &TraitRef, store: &mut TypeStore) -> Option<Vec<TraitRef>> {
    instantiated_supertrait_closure_observed(surfaces, trait_ref, store, None)
}

/// Collect the existing contracts actually traversed, including unsuccessful
/// implication searches. Missing surfaces require separate absence authority.
pub(crate) fn instantiated_supertrait_closure_observed(
    surfaces: &TraitSurfaceTable,
    trait_ref: &TraitRef,
    store: &mut TypeStore,
    reads: Option<&mut std::collections::BTreeSet<DeclarationId>>,
) -> Option<Vec<TraitRef>> {
    instantiated_supertrait_closure_controlled(
        surfaces,
        trait_ref,
        store,
        reads,
        &mut crate::types::outcome::DiscoveryControl::unbounded(),
        0,
        &mut 0,
    )
    .expect("unbounded discovery cannot stop")
}

/// A complete closure, an unavailable implication graph, or an operational
/// interruption. No partial closure is returned on either failure path.
pub(crate) fn instantiated_supertrait_closure_controlled(
    surfaces: &TraitSurfaceTable,
    trait_ref: &TraitRef,
    store: &mut TypeStore,
    mut reads: Option<&mut std::collections::BTreeSet<DeclarationId>>,
    control: &mut crate::types::outcome::DiscoveryControl<'_>,
    depth: u64,
    peak: &mut u16,
) -> Result<Option<Vec<TraitRef>>, crate::types::outcome::DiscoveryStop> {
    use crate::types::outcome::{DiscoveryControl, DiscoveryStop};
    #[allow(clippy::too_many_arguments)]
    fn visit(
        surfaces: &TraitSurfaceTable,
        current: &TraitRef,
        store: &mut TypeStore,
        path: &mut Vec<DeclarationId>,
        seen: &mut std::collections::BTreeSet<TraitRef>,
        closure: &mut Vec<TraitRef>,
        reads: &mut Option<&mut std::collections::BTreeSet<DeclarationId>>,
        control: &mut DiscoveryControl<'_>,
        depth: u64,
        peak: &mut u16,
    ) -> Result<bool, DiscoveryStop> {
        control.enter(depth, peak)?;
        if path.contains(&current.declaration) {
            return Ok(false);
        }
        if let Some(reads) = reads.as_deref_mut() {
            reads.insert(current.declaration.clone());
        }
        let Some(surface) = surfaces.get(&current.declaration) else {
            return Ok(false);
        };
        let parameters = surface.generic_signature.as_ref().map_or(&[][..], |signature| signature.parameters.as_ref());
        if parameters.len() != current.arguments.len() {
            return Ok(false);
        }

        let mut substitution = crate::types::substitution::TypeSubstitution::new();
        for (&parameter, &argument) in parameters.iter().zip(current.arguments.iter()) {
            control.step()?;
            substitution.bind_classified_term(store, parameter, argument);
        }

        path.push(current.declaration.clone());
        for direct in surface.direct_supertraits.iter() {
            control.step()?;
            let mut arguments = Vec::with_capacity(direct.arguments.len());
            for &argument in direct.arguments.iter() {
                control.step()?;
                let instantiated = match substitution.try_apply_controlled(store, argument, control, depth + 1, peak) {
                    Ok(instantiated) => instantiated,
                    Err(crate::types::substitution::ControlledSubstitutionError::Formation(_)) => {
                        path.pop();
                        return Ok(false);
                    }
                    Err(crate::types::substitution::ControlledSubstitutionError::Stopped(stop)) => return Err(stop),
                };
                arguments.push(instantiated);
            }
            let instantiated = TraitRef::new(direct.declaration.clone(), arguments);
            if path.contains(&instantiated.declaration) {
                path.pop();
                return Ok(false);
            }
            if seen.insert(instantiated.clone()) {
                closure.push(instantiated.clone());
                if !visit(surfaces, &instantiated, store, path, seen, closure, reads, control, depth + 1, peak)? {
                    path.pop();
                    return Ok(false);
                }
            }
        }
        path.pop();
        Ok(true)
    }

    let mut closure = Vec::new();
    let mut seen = std::collections::BTreeSet::new();
    let mut path = Vec::new();
    let complete = visit(surfaces, trait_ref, store, &mut path, &mut seen, &mut closure, &mut reads, control, depth, peak)?;
    control.poll()?;
    Ok(complete.then_some(closure))
}

impl TraitSurfaceTable {
    pub fn new() -> Self {
        Self::default()
    }

    /// Shares immutable canonical trait contracts with a local workspace.
    pub fn with_parent(parent: Arc<Self>) -> Self {
        Self {
            parent: Some(parent),
            ..Self::default()
        }
    }

    pub(crate) fn from_frozen_entries_with_allocation_budget(
        entries: Vec<(DeclarationId, Arc<TraitSurface>)>,
        allocations: &mut telos_type_meta::allocation::AllocationBudget,
    ) -> Result<Self, FrozenParentMapError> {
        let mut frozen_selector_index = SelectorRequirementBucket::new();
        let mut frozen_rest_index = RestRequirementBucket::new();
        for (_, surface) in &entries {
            index_trait_surface(&mut frozen_selector_index, &mut frozen_rest_index, surface);
        }
        Ok(Self {
            entries: ParentMap::from_frozen_entries_with_allocation_budget(entries, allocations)?,
            frozen_selector_index,
            frozen_rest_index,
            ..Self::default()
        })
    }

    /// Number of workspace-owned contracts.
    pub fn local_len(&self) -> usize {
        self.entries.len()
    }

    /// Number of immutable canonical trait contracts.
    pub fn parent_len(&self) -> usize {
        self.parent.as_ref().map_or(0, |parent| parent.len())
    }

    /// Number of visible canonical and workspace trait contracts.
    pub fn len(&self) -> usize {
        self.local_len() + self.parent_len()
    }

    /// Whether the visible trait surface contains no contracts.
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    /// Iterates only workspace-owned trait contracts.
    pub fn iter_local(&self) -> impl Iterator<Item = (&DeclarationId, &Arc<TraitSurface>)> {
        self.entries.iter_local()
    }

    pub fn insert(&mut self, surface: Arc<TraitSurface>) {
        assert!(
            !self.parent.as_ref().is_some_and(|parent| parent.contains(&surface.declaration)),
            "cannot overwrite a canonical trait surface"
        );
        if self.entries.get(&surface.declaration).is_some() {
            unindex_trait_declaration(&mut self.local_selector_index, &mut self.local_rest_index, &surface.declaration);
        }
        index_trait_surface(&mut self.local_selector_index, &mut self.local_rest_index, &surface);
        self.entries.insert(surface.declaration.clone(), surface);
    }

    pub fn get(&self, declaration: &DeclarationId) -> Option<&Arc<TraitSurface>> {
        self.entries
            .get(declaration)
            .or_else(|| self.parent.as_ref().and_then(|parent| parent.get(declaration)))
    }

    pub fn contains(&self, declaration: &DeclarationId) -> bool {
        self.get(declaration).is_some()
    }

    pub fn remove_module(&mut self, module: &ModuleId) {
        self.entries.retain(|declaration, _| &declaration.module != module);
        self.local_selector_index.retain(|_, by_trait| {
            by_trait.retain(|declaration, _| &declaration.module != module);
            !by_trait.is_empty()
        });
        self.local_rest_index.retain(|_, by_trait| {
            by_trait.retain(|declaration, _| &declaration.module != module);
            !by_trait.is_empty()
        });
    }

    pub(crate) fn requirements_for_selector(&self, selector: &Selector, side: DispatchSide) -> Vec<(DeclarationId, Vec<TraitRequirementId>)> {
        let mut out = Vec::new();
        if let Some(parent) = &self.parent {
            out.extend(parent.requirements_for_selector(selector, side));
        }
        let collect_layer = |exact_index: &SelectorRequirementBucket,
                             rest_index: &RestRequirementBucket,
                             out: &mut Vec<(DeclarationId, Vec<TraitRequirementId>)>| {
            let mut merged: BTreeMap<DeclarationId, Vec<TraitRequirementId>> = BTreeMap::new();
            let exact_key = (selector.clone(), side);
            if let Some(by_trait) = exact_index.get(&exact_key) {
                for (decl, reqs) in by_trait {
                    merged.entry(decl.clone()).or_default().extend(reqs.iter().cloned());
                }
            }
            let rest_key = (selector.base.clone(), side);
            if let Some(by_trait) = rest_index.get(&rest_key) {
                for (decl, entries) in by_trait {
                    for (req, domain) in entries {
                        if domain.contains(selector) {
                            let reqs = merged.entry(decl.clone()).or_default();
                            let shadowed_by_same_owner_exact = reqs
                                .iter()
                                .any(|existing| existing.owner == req.owner && existing.selector == *selector);
                            if !shadowed_by_same_owner_exact && !reqs.contains(req) {
                                reqs.push(req.clone());
                            }
                        }
                    }
                }
            }
            out.extend(merged);
        };
        collect_layer(&self.frozen_selector_index, &self.frozen_rest_index, &mut out);
        collect_layer(&self.local_selector_index, &self.local_rest_index, &mut out);
        out
    }

    pub fn iter(&self) -> Box<dyn Iterator<Item = (&DeclarationId, &Arc<TraitSurface>)> + '_> {
        match &self.parent {
            Some(parent) => Box::new(parent.iter().chain(self.entries.iter_local())),
            None => Box::new(self.entries.iter()),
        }
    }
}

/// Builds a complete trait contract surface without analyzing any member body.
pub(crate) fn build_trait_surface(ctx: &mut crate::checker::CheckingContext<'_>, header: &TraitHeader, trait_def: &TraitDef) -> TraitSurface {
    let mut surface = TraitSurface::new(header.declaration.clone(), header.generic_signature.clone());
    let owner = CallableOwnerId::Declaration(header.declaration.clone());
    let parent_resolver = ctx.resolver.clone();
    let declaration_resolver = crate::types::annotation::ScopedTypeResolver {
        parent: &parent_resolver,
        type_parameters: header
            .generic_signature
            .as_ref()
            .map(|signature| {
                signature
                    .parameters
                    .iter()
                    .map(|&parameter| {
                        let data = ctx.store.type_parameter(parameter);
                        (
                            data.name.to_string(),
                            crate::types::annotation::type_level_binding_for_parameter(ctx.store, parameter),
                        )
                    })
                    .collect()
            })
            .unwrap_or_default(),
    };

    let mut diagnostics = Vec::new();
    let site = crate::types::annotation::TypeFormationSite::member(ctx.current_module.clone(), header.declaration.clone(), DispatchSide::Instance);
    let mut direct_supertraits = Vec::new();
    for supertrait_syntax in &trait_def.supertraits {
        if let crate::types::annotation::TypeFormationOutcome::Ready(trait_ref) = crate::types::annotation::resolve_trait_ref_for_conformance(
            ctx.store,
            ctx.declarations,
            &declaration_resolver,
            &site,
            &supertrait_syntax.trait_type,
            &mut diagnostics,
        ) {
            if trait_ref.declaration == header.declaration {
                diagnostics.push(crate::diagnostic::SemanticDiagnostic::error_in(
                    ctx.current_module.clone(),
                    crate::diagnostic::DiagnosticCode::SupertraitCycle,
                    format!("trait `{}` cannot have itself as a supertrait", header.declaration.name),
                    supertrait_syntax.range,
                ));
                continue;
            }
            if direct_supertraits.iter().any(|t: &TraitRef| t == &trait_ref) {
                diagnostics.push(crate::diagnostic::SemanticDiagnostic::error_in(
                    ctx.current_module.clone(),
                    crate::diagnostic::DiagnosticCode::SupertraitCycle,
                    format!("duplicate supertrait `{}` on trait `{}`", trait_ref.declaration.name, header.declaration.name),
                    supertrait_syntax.range,
                ));
                continue;
            }
            direct_supertraits.push(trait_ref);
        }
    }
    surface.direct_supertraits = direct_supertraits.into_boxed_slice();

    let mut associated_type_index = 0u32;
    for trait_member in &trait_def.members {
        let TraitMember::AssociatedType(declaration) = trait_member else { continue };
        let requirement = AssociatedTypeRequirementId::new(header.declaration.clone(), associated_type_index);
        associated_type_index += 1;
        if surface.associated_types.values().any(|existing| existing.name.as_ref() == declaration.name) {
            diagnostics.push(crate::diagnostic::SemanticDiagnostic::error_in(
                ctx.current_module.clone(),
                crate::diagnostic::DiagnosticCode::AssociatedTypeDuplicate,
                format!("duplicate associated type declaration `{}`", declaration.name),
                declaration.range,
            ));
            continue;
        }
        let domain = if let Some(result_domain) = &declaration.result_domain {
            let formation_site =
                crate::types::annotation::TypeFormationSite::member(ctx.current_module.clone(), header.declaration.clone(), DispatchSide::Instance);
            match crate::static_domain::resolve_static_domain(
                ctx.store,
                ctx.declarations,
                &declaration_resolver,
                &formation_site,
                result_domain,
                &mut diagnostics,
            ) {
                crate::types::annotation::TypeFormationOutcome::Ready(d) => d.into(),
                _ => crate::types::type_member::TypeMemberDomain::Kind(KindId::TYPE),
            }
        } else {
            crate::types::type_member::TypeMemberDomain::Kind(KindId::TYPE)
        };
        surface.associated_types.insert(
            requirement.clone(),
            TraitAssociatedTypeRequirement {
                requirement,
                name: declaration.name.clone().into_boxed_str(),
                domain,
                source: SemanticSourceSpan::new(ctx.current_module.clone(), declaration.range),
            },
        );
    }

    let trait_ref = TraitRef::new(
        header.declaration.clone(),
        header
            .generic_signature
            .as_ref()
            .map(|signature| {
                signature
                    .parameters
                    .iter()
                    .map(|&parameter| ctx.store.parameter_form(parameter))
                    .collect::<Vec<_>>()
            })
            .unwrap_or_default()
            .into_boxed_slice(),
    );
    let associated_type_context = surface
        .associated_types
        .values()
        .map(|requirement| (requirement.name.to_string(), requirement.requirement.clone()))
        .collect::<BTreeMap<_, _>>();

    for (source_member_index, trait_member) in trait_def.members.iter().enumerate() {
        if let TraitMember::Property(property) = trait_member {
            let side = crate::checker::declaration::syntax_side(property.side);
            let mut property_diagnostics = Vec::new();
            let formation_site = crate::types::annotation::TypeFormationSite::trait_member(
                ctx.current_module.clone(),
                header.declaration.clone(),
                side,
                trait_ref.clone(),
                associated_type_context.clone(),
            );
            let declared_type = crate::types::annotation::resolve_type_annotation(
                ctx.store,
                ctx.declarations,
                &declaration_resolver,
                &formation_site,
                &property.annotation,
                &mut property_diagnostics,
            );
            diagnostics.extend(property_diagnostics);
            let declared_type = DeclaredTypeFact::from_knowledge_with_basis(&declared_type, DeclaredTypeBasis::SourceAnnotation);
            let source = SemanticSourceSpan::new(ctx.current_module.clone(), property.range);
            let visibility = trait_property_visibility(property);
            let mut generated = Vec::with_capacity(if property.mutable { 2 } else { 1 });
            generated.push(trait_property_signature(ctx, &header.declaration, property, &declared_type, side, false));
            if property.mutable {
                generated.push(trait_property_signature(ctx, &header.declaration, property, &declared_type, side, true));
            }
            for signature in generated {
                let requirement = TraitRequirementId::new(header.declaration.clone(), signature.selector.clone(), side);
                if surface.members.contains_key(&requirement) {
                    diagnostics.push(crate::diagnostic::SemanticDiagnostic::error_in(
                        ctx.current_module.clone(),
                        crate::diagnostic::DiagnosticCode::TraitMemberConflict,
                        format!("duplicate trait member selector `{}`", requirement.selector.encode()),
                        property.range,
                    ));
                    continue;
                }
                let callable = signature.callable.clone();
                surface.members.insert(
                    requirement.clone(),
                    TraitSurfaceMember {
                        requirement,
                        callable,
                        signature,
                        visibility,
                        source: source.clone(),
                        source_member_index,
                        default_present: false,
                        default_source: None,
                        origin: crate::traits::TraitRequirementOrigin::Declared,
                    },
                );
            }
            continue;
        }
        if matches!(trait_member, TraitMember::AssociatedType(_)) {
            continue;
        }
        let Some(member) = trait_member.behavior() else {
            continue;
        };
        let syntax = crate::checker::declaration_signature::CallableSyntaxRef::from(member);
        let side = crate::semantic_shard::behavior_side(member);
        if matches!(member, BehaviorMember::Index(_)) && side == DispatchSide::Class {
            diagnostics.push(crate::diagnostic::SemanticDiagnostic::error_in(
                ctx.current_module.clone(),
                crate::diagnostic::DiagnosticCode::TraitMemberConflict,
                "class-side index requirements are not supported",
                trait_member.range(),
            ));
            continue;
        }
        let Some(callable) = crate::checker::declaration_signature::callable_id_for_syntax(&owner, syntax, side) else {
            diagnostics.push(crate::diagnostic::SemanticDiagnostic::error_in(
                ctx.current_module.clone(),
                crate::diagnostic::DiagnosticCode::AnnotationUnresolved,
                "trait member has no valid canonical callable selector",
                trait_member.range(),
            ));
            continue;
        };
        let requirement = TraitRequirementId::new(header.declaration.clone(), callable.selector.clone(), side);
        if surface.members.contains_key(&requirement) {
            diagnostics.push(crate::diagnostic::SemanticDiagnostic::error_in(
                ctx.current_module.clone(),
                crate::diagnostic::DiagnosticCode::TraitMemberConflict,
                format!("duplicate trait member selector `{}`", requirement.selector.encode()),
                trait_member.range(),
            ));
            continue;
        }
        let formation_site = crate::types::annotation::TypeFormationSite::trait_member(
            ctx.current_module.clone(),
            header.declaration.clone(),
            side,
            trait_ref.clone(),
            associated_type_context.clone(),
        );
        let Some(signature) = crate::checker::declaration_signature::semantic_signature_for_syntax_with_owner_and_site(
            ctx,
            &owner,
            &header.declaration,
            &declaration_resolver,
            &formation_site,
            syntax,
            side,
        ) else {
            continue;
        };
        let source = signature
            .source
            .clone()
            .unwrap_or_else(|| SemanticSourceSpan::new(ctx.current_module.clone(), trait_member.range()));
        let default_present = syntax.has_body() || (syntax.implementation() == telos_common::modifier::ImplementationKind::Native && signature.is_final);
        let default_source = default_present.then(|| source.clone());
        surface.members.insert(
            requirement.clone(),
            TraitSurfaceMember {
                requirement,
                callable,
                signature,
                visibility: behavior_member_visibility(member),
                source,
                source_member_index,
                default_present,
                default_source,
                origin: crate::traits::TraitRequirementOrigin::Declared,
            },
        );
    }
    diagnostics.extend(ctx.diagnostics.iter().cloned());
    surface.diagnostics = diagnostics.into_boxed_slice();
    surface.finalize_requirement_layout();
    surface
}

/// Validates supertrait cycles across the trait graph, computes the transitive supertrait
/// closure for each trait surface, and inherits effective requirements and associated types
/// from ancestor supertraits into the child surface.
pub(crate) fn elaborate_supertrait_closures(
    store: &mut TypeStore,
    trait_surfaces: &mut TraitSurfaceTable,
    diagnostics_by_module: &mut std::collections::BTreeMap<ModuleId, Vec<crate::diagnostic::SemanticDiagnostic>>,
) {
    let trait_decls: Vec<DeclarationId> = trait_surfaces.iter_local().map(|(d, _)| d.clone()).collect();
    let mut updated_surfaces = Vec::new();

    for decl in &trait_decls {
        let Some(surface) = trait_surfaces.get(decl).cloned() else { continue };
        fn find_cycle(current: &DeclarationId, trait_surfaces: &TraitSurfaceTable, path: &mut Vec<DeclarationId>) -> Option<Vec<DeclarationId>> {
            let surface = trait_surfaces.get(current)?;
            for supertrait in surface.direct_supertraits.iter() {
                if let Some(position) = path.iter().position(|item| item == &supertrait.declaration) {
                    let mut cycle = path[position..].to_vec();
                    cycle.push(supertrait.declaration.clone());
                    return Some(cycle);
                }
                path.push(supertrait.declaration.clone());
                if let Some(cycle) = find_cycle(&supertrait.declaration, trait_surfaces, path) {
                    return Some(cycle);
                }
                path.pop();
            }
            None
        }
        if let Some(cycle) = find_cycle(decl, trait_surfaces, &mut vec![decl.clone()]) {
            let cycle_str = cycle.iter().map(|item| item.name.as_ref()).collect::<Vec<_>>().join(" -> ");
            diagnostics_by_module
                .entry(decl.module.clone())
                .or_default()
                .push(crate::diagnostic::SemanticDiagnostic::error_in(
                    decl.module.clone(),
                    crate::diagnostic::DiagnosticCode::SupertraitCycle,
                    format!("supertrait cycle detected: {cycle_str}"),
                    telos_common::range::SourceRange::default(),
                ));
            continue;
        }
        let root_arguments = surface
            .generic_signature
            .as_ref()
            .map(|signature| {
                signature
                    .parameters
                    .iter()
                    .map(|&parameter| store.parameter_form(parameter))
                    .collect::<Vec<_>>()
            })
            .unwrap_or_default();
        let root_ref = TraitRef::new(decl.clone(), root_arguments);
        let Some(closure) = instantiated_supertrait_closure(trait_surfaces, &root_ref, store) else {
            diagnostics_by_module
                .entry(decl.module.clone())
                .or_default()
                .push(crate::diagnostic::SemanticDiagnostic::error_in(
                    decl.module.clone(),
                    crate::diagnostic::DiagnosticCode::SupertraitCycle,
                    format!("supertrait cycle or invalid generic application detected for trait `{}`", decl.name),
                    telos_common::range::SourceRange::default(),
                ));
            continue;
        };

        let mut new_surface = (*surface).clone();
        new_surface.transitive_supertraits = closure.clone().into_boxed_slice();

        inherit_supertrait_contracts(store, trait_surfaces, &closure, &mut new_surface);
        new_surface.finalize_requirement_layout();
        updated_surfaces.push(Arc::new(new_surface));
    }

    for updated in updated_surfaces {
        trait_surfaces.insert(updated);
    }
}

/// Adds the requirements and associated types of every supertrait application
/// in `closure` to `surface`.
///
/// Inheritance is keyed by trait-owned identity, never by selector: two traits
/// that both declare `tag` contribute two requirements, and neither default
/// takes precedence. Only members *declared* by each parent are read, because
/// the closure is already transitive; reading a parent's own inherited members
/// would revisit the same applications under a second substitution.
///
/// When distinct applications of one generic parent reach the same
/// requirement, the first application in closure order supplies the primary
/// contract and later ones are recorded as additional contracts. The order
/// picks only a storage position; conformance checking validates the witness
/// against every contract and unqualified dispatch treats them as ambiguous.
fn inherit_supertrait_contracts(store: &mut TypeStore, trait_surfaces: &TraitSurfaceTable, closure: &[TraitRef], surface: &mut TraitSurface) {
    for application in closure {
        let Some(super_surface) = trait_surfaces.get(&application.declaration) else {
            continue;
        };
        let mut environment = TypeEnvironment::new();
        match &super_surface.generic_signature {
            Some(signature) => {
                if signature.parameters.len() != application.arguments.len() {
                    continue;
                }
                for (&parameter, &argument) in signature.parameters.iter().zip(application.arguments.iter()) {
                    environment.bind_param(parameter, argument).expect("new supertrait environment is mutable");
                }
            }
            None if !application.arguments.is_empty() => continue,
            None => {}
        }

        for (requirement, member) in super_surface.members.iter() {
            if !member.origin.is_declared() {
                continue;
            }
            let signature = member.instantiate(store, &environment).signature;
            match surface.members.get_mut(requirement) {
                None => {
                    let mut inherited = member.clone();
                    inherited.signature = signature;
                    inherited.origin = TraitRequirementOrigin::Inherited(Box::new(InheritedRequirementOrigin {
                        application: application.clone(),
                        additional: Box::new([]),
                    }));
                    surface.members.insert(requirement.clone(), inherited);
                }
                Some(existing) => {
                    let TraitRequirementOrigin::Inherited(origin) = &mut existing.origin else {
                        // Requirement ids are owner-qualified, so a declared
                        // member can never share an id with a parent's member.
                        continue;
                    };
                    if origin.application == *application || origin.additional.iter().any(|contract| contract.application == *application) {
                        continue;
                    }
                    let mut additional = std::mem::take(&mut origin.additional).into_vec();
                    additional.push(InheritedRequirementContract {
                        application: application.clone(),
                        signature,
                    });
                    origin.additional = additional.into_boxed_slice();
                }
            }
        }

        // Associated types follow the same trait-owned identity rule. A
        // binding is shared by every application, exactly like a witness.
        for (requirement, associated) in super_surface.associated_types.iter() {
            if requirement.owner != super_surface.declaration || surface.associated_types.get(requirement).is_some() {
                continue;
            }
            surface.associated_types.insert(requirement.clone(), associated.clone());
        }
    }
}

fn trait_property_visibility(_property: &TraitPropertyRequirement) -> MemberVisibility {
    MemberVisibility::Public
}

#[cfg(test)]
mod supertrait_overlay_tests {
    use super::*;

    #[test]
    fn elaboration_preserves_immutable_parent_surfaces() {
        let module = ModuleId::universe_root();
        let parent_id = DeclarationId::new(module.clone(), "Parent".into());
        let child_id = DeclarationId::new(module, "Child".into());
        let parent_surface = Arc::new(TraitSurface::new(parent_id.clone(), None));
        let mut parent = TraitSurfaceTable::new();
        parent.insert(parent_surface.clone());
        let mut overlay = TraitSurfaceTable::with_parent(Arc::new(parent));
        let mut child = TraitSurface::new(child_id.clone(), None);
        child.direct_supertraits = vec![TraitRef::new(parent_id.clone(), Vec::new())].into_boxed_slice();
        overlay.insert(Arc::new(child));

        elaborate_supertrait_closures(&mut TypeStore::new(), &mut overlay, &mut BTreeMap::new());

        assert!(Arc::ptr_eq(overlay.get(&parent_id).unwrap(), &parent_surface));
        assert_eq!(
            overlay.get(&child_id).unwrap().transitive_supertraits.as_ref(),
            &[TraitRef::new(parent_id, Vec::new())]
        );
    }

    #[test]
    fn type_mentions_self_traverses_intersection_members() {
        use crate::types::parameter::{SelfRole, SelfTypeTerm};

        let mut store = TypeStore::new();
        let owner = DeclarationId::new(ModuleId::universe_root(), "Owner".into());
        let self_ty = store.self_type(SelfTypeTerm {
            owner,
            side: DispatchSide::Instance,
            role: SelfRole::InstanceType,
        });
        let other = store.nominal(DeclarationId::new(ModuleId::universe_root(), "Other".into()));
        let intersection = store.intersection(&[self_ty, other]);

        assert!(type_mentions_self(&store, intersection));
    }

    #[test]
    fn existential_trait_declarations_traverse_intersection_members() {
        let mut store = TypeStore::new();
        let trait_id = DeclarationId::new(ModuleId::universe_root(), "Capability".into());
        let existential = store.existential(TraitRef::new(trait_id.clone(), Vec::<TypeId>::new().into_boxed_slice()), std::iter::empty());
        let other = store.nominal(DeclarationId::new(ModuleId::universe_root(), "Other".into()));
        let intersection = store.intersection(&[existential, other]);

        assert_eq!(existential_trait_declarations(&store, intersection), vec![trait_id]);
    }
}

fn trait_property_signature(
    ctx: &mut crate::checker::CheckingContext<'_>,
    owner: &DeclarationId,
    property: &TraitPropertyRequirement,
    declared_type: &DeclaredTypeFact,
    side: DispatchSide,
    setter: bool,
) -> CallableSemanticSignature {
    let selector = if setter {
        Selector::setter(&property.name).expect("parser guarantees a valid property setter selector")
    } else {
        Selector::getter(&property.name).expect("parser guarantees a valid property getter selector")
    };
    let callable = CallableId::new(CallableOwnerId::Declaration(owner.clone()), selector.clone(), side);
    let source = SemanticSourceSpan::new(ctx.current_module.clone(), property.range);
    let parameters = if setter {
        vec![
            CallableParameterSemantic::new(crate::identity::CallableParameterId::new(callable.clone(), 0), "_", declared_type.clone())
                .with_source(source.clone()),
        ]
        .into_boxed_slice()
    } else {
        Box::new([])
    };
    let declared_return = if setter {
        DeclaredTypeFact::known(TypeTerm::Canonical(ctx.store.unit()), DeclaredTypeBasis::DeclarationSemantics)
    } else {
        declared_type.clone()
    };
    CallableSemanticSignature {
        static_call_contract: crate::signature::StaticCallContract::RuntimeOrdinary,
        callable,
        owner: owner.clone(),
        side,
        selector,
        generics: None,
        parameters,
        declared_return,
        return_validation: crate::signature::ReturnContractValidation::NotApplicable,
        inferred_return: None,
        source: Some(source),
        implementation: telos_common::modifier::ImplementationKind::Telos,
        native_id: None,
        effects: telos_native_meta::EffectSpec::Unknown,
        raises: telos_native_meta::RaisesSpec::Unknown,
        flow: telos_native_meta::ReturnFlowSpec::Value,
        lifecycle: telos_native_meta::NativeLifecycleSpec::UNKNOWN,
        is_final: false,
        is_intrinsic: false,
    }
}

pub(crate) fn behavior_member_visibility(member: &BehaviorMember) -> MemberVisibility {
    member.visibility()
}

impl TraitRequirementId {
    pub fn new(owner: DeclarationId, selector: Selector, side: DispatchSide) -> Self {
        Self { owner, selector, side }
    }

    /// Returns the canonical source callable identity for this requirement.
    ///
    /// The returned `CallableId` is intentionally a separate semantic product
    /// from the requirement id. Future witness callables may use other owners.
    pub fn source_callable(&self) -> CallableId {
        CallableId::new(CallableOwnerId::Declaration(self.owner.clone()), self.selector.clone(), self.side)
    }
}

fn trait_argument_for_parameter(store: &TypeStore, parameter: TypeParameterId, argument: TypeId) -> StaticArgument {
    if store.type_parameter(parameter).value_classifier.is_some()
        && let TypeData::Exact(value) = store.get(argument)
    {
        StaticArgument::Value(*value)
    } else {
        StaticArgument::Term(argument)
    }
}

fn bind_trait_argument(substitution: &mut crate::types::substitution::TypeSubstitution, store: &TypeStore, parameter: TypeParameterId, argument: TypeId) {
    substitution.bind_classified_term(store, parameter, argument);
}

fn validate_constraints(
    store: &mut TypeStore,
    hierarchy: &dyn TypeHierarchy,
    signature: &GenericSignature,
    arguments: &[TypeId],
    budget: &mut crate::types::outcome::QueryBudget,
    cancellation: &crate::types::outcome::CancellationToken,
) -> Result<(), TraitRefFormationError> {
    let mut substitution = crate::types::substitution::TypeSubstitution::new();
    for (&parameter, &argument) in signature.parameters.iter().zip(arguments.iter()) {
        bind_trait_argument(&mut substitution, store, parameter, argument);
    }

    for (index, constraint) in signature.constraints.iter().enumerate() {
        match constraint {
            GenericConstraint::Subtype { lower, upper } => {
                let left = match substitute_constraint_term(store, &substitution, lower, index) {
                    Ok(ty) => ty,
                    Err(TraitRefFormationError::ConstraintNotCanonical { .. }) => continue,
                    Err(err) => return Err(err),
                };
                let right = match substitute_constraint_term(store, &substitution, upper, index) {
                    Ok(ty) => ty,
                    Err(TraitRefFormationError::ConstraintNotCanonical { .. }) => continue,
                    Err(err) => return Err(err),
                };
                match crate::types::relation::check_subtype_bounded(store, hierarchy, left, right, budget, cancellation) {
                    crate::types::outcome::RelationOutcome::Proven { .. } => {}
                    crate::types::outcome::RelationOutcome::Refuted(_) => {
                        return Err(TraitRefFormationError::ConstraintUnsatisfied { index });
                    }
                    crate::types::outcome::RelationOutcome::Blocked(_)
                    | crate::types::outcome::RelationOutcome::DynamicBoundary(_)
                    | crate::types::outcome::RelationOutcome::Cancelled
                    | crate::types::outcome::RelationOutcome::BudgetExceeded(_)
                    | crate::types::outcome::RelationOutcome::InternalFailure(_) => {
                        return Err(TraitRefFormationError::ConstraintEvaluationBlocked { index });
                    }
                }
            }
            GenericConstraint::Equivalent { left, right } => {
                let left_ty = match substitute_constraint_term(store, &substitution, left, index) {
                    Ok(ty) => ty,
                    Err(TraitRefFormationError::ConstraintNotCanonical { .. }) => continue,
                    Err(err) => return Err(err),
                };
                let right_ty = match substitute_constraint_term(store, &substitution, right, index) {
                    Ok(ty) => ty,
                    Err(TraitRefFormationError::ConstraintNotCanonical { .. }) => continue,
                    Err(err) => return Err(err),
                };
                for (a, b) in [(left_ty, right_ty), (right_ty, left_ty)] {
                    match crate::types::relation::check_subtype_bounded(store, hierarchy, a, b, budget, cancellation) {
                        crate::types::outcome::RelationOutcome::Proven { .. } => {}
                        crate::types::outcome::RelationOutcome::Refuted(_) => {
                            return Err(TraitRefFormationError::ConstraintUnsatisfied { index });
                        }
                        crate::types::outcome::RelationOutcome::Blocked(_)
                        | crate::types::outcome::RelationOutcome::DynamicBoundary(_)
                        | crate::types::outcome::RelationOutcome::Cancelled
                        | crate::types::outcome::RelationOutcome::BudgetExceeded(_)
                        | crate::types::outcome::RelationOutcome::InternalFailure(_) => {
                            return Err(TraitRefFormationError::ConstraintEvaluationBlocked { index });
                        }
                    }
                }
            }
            GenericConstraint::Conforms { .. } => {
                // Direct conformance obligations on trait formation are handled by generic proof query
            }
        }
    }
    Ok(())
}

fn type_contains_self(store: &TypeStore, ty: TypeId) -> bool {
    match store.get(ty) {
        crate::types::store::TypeData::SelfType(_) => true,
        crate::types::store::TypeData::AssociatedProjection(p) => {
            type_contains_self(store, p.subject) || p.trait_ref.arguments.iter().any(|&arg| type_contains_self(store, arg))
        }
        crate::types::store::TypeData::TypeMemberProjection(p) => {
            let sub_has = match &p.subject {
                crate::types::type_member::ProjectionSubject::Type(ty) => type_contains_self(store, *ty),
                crate::types::type_member::ProjectionSubject::RecordRow(_) => false,
            };
            sub_has
                || p.arguments.iter().any(|arg| match arg {
                    crate::types::type_member::TypeMemberArgument::Type(ty) => type_contains_self(store, *ty),
                    _ => false,
                })
        }
        crate::types::store::TypeData::Applied { origin, arguments } => {
            type_contains_self(store, *origin) || arguments.iter().any(|arg| arg.as_type_id().is_some_and(|arg| type_contains_self(store, arg)))
        }
        crate::types::store::TypeData::ExactCase { enum_type, .. } => type_contains_self(store, *enum_type),
        crate::types::store::TypeData::Union(types) | crate::types::store::TypeData::Intersection(types) => types.iter().any(|&t| type_contains_self(store, t)),
        crate::types::store::TypeData::Tuple(elems) => elems.elements.iter().any(|e| type_contains_self(store, e.ty)),
        crate::types::store::TypeData::Callable(c) => type_contains_self(store, c.return_type) || c.parameters.iter().any(|p| type_contains_self(store, p.ty)),
        _ => false,
    }
}

fn substitute_constraint_term(
    store: &mut TypeStore,
    substitution: &crate::types::substitution::TypeSubstitution,
    term: &TypeTerm,
    index: usize,
) -> Result<TypeId, TraitRefFormationError> {
    match term {
        TypeTerm::Canonical(ty) => {
            let applied = substitution.apply(store, *ty);
            if type_contains_self(store, applied) {
                return Err(TraitRefFormationError::ConstraintNotCanonical { index });
            }
            Ok(applied)
        }
        TypeTerm::SelfType(_) | TypeTerm::Infer(_) => Err(TraitRefFormationError::ConstraintNotCanonical { index }),
    }
}

/// The published generic header for one trait declaration.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct TraitHeader {
    pub declaration: DeclarationId,
    pub generic_signature: Option<GenericSignature>,
    pub source: SemanticSourceSpan,
}

/// Immutable-by-publication collection of trait headers for one snapshot.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct TraitHeaderTable {
    parent: Option<Arc<Self>>,
    entries: ParentMap<DeclarationId, Arc<TraitHeader>>,
}

impl TraitHeaderTable {
    pub fn new() -> Self {
        Self::default()
    }

    /// Shares immutable canonical trait headers with a local workspace.
    pub fn with_parent(parent: Arc<Self>) -> Self {
        Self {
            parent: Some(parent),
            ..Self::default()
        }
    }

    pub(crate) fn from_frozen_entries_with_allocation_budget(
        entries: Vec<(DeclarationId, Arc<TraitHeader>)>,
        allocations: &mut telos_type_meta::allocation::AllocationBudget,
    ) -> Result<Self, FrozenParentMapError> {
        Ok(Self {
            entries: ParentMap::from_frozen_entries_with_allocation_budget(entries, allocations)?,
            ..Self::default()
        })
    }

    /// Number of workspace-owned headers.
    pub fn local_len(&self) -> usize {
        self.entries.len()
    }

    /// Number of immutable canonical trait headers.
    pub fn parent_len(&self) -> usize {
        self.parent.as_ref().map_or(0, |parent| parent.len())
    }

    /// Number of visible canonical and workspace trait headers.
    pub fn len(&self) -> usize {
        self.local_len() + self.parent_len()
    }

    /// Whether the visible trait header table contains no contracts.
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    /// Iterates only workspace-owned trait headers.
    pub fn iter_local(&self) -> impl Iterator<Item = (&DeclarationId, &Arc<TraitHeader>)> {
        self.entries.iter_local()
    }

    pub fn insert(&mut self, header: impl Into<Arc<TraitHeader>>) {
        let header = header.into();
        assert!(
            !self.parent.as_ref().is_some_and(|parent| parent.contains(&header.declaration)),
            "cannot overwrite a canonical trait header"
        );
        self.entries.insert(header.declaration.clone(), header);
    }

    pub fn get(&self, declaration: &DeclarationId) -> Option<&Arc<TraitHeader>> {
        self.entries
            .get(declaration)
            .or_else(|| self.parent.as_ref().and_then(|parent| parent.get(declaration)))
    }

    pub fn contains(&self, declaration: &DeclarationId) -> bool {
        self.get(declaration).is_some()
    }

    pub fn remove(&mut self, declaration: &DeclarationId) {
        self.entries.remove(declaration);
    }

    pub fn remove_module(&mut self, module: &ModuleId) {
        self.entries.retain(|declaration, _| &declaration.module != module);
    }

    pub fn iter(&self) -> Box<dyn Iterator<Item = (&DeclarationId, &Arc<TraitHeader>)> + '_> {
        match &self.parent {
            Some(parent) => Box::new(parent.iter().chain(self.entries.iter_local())),
            None => Box::new(self.entries.iter()),
        }
    }
}

/// Materializes a trait's canonical generic signature constraints for a given subject and trait application.
pub fn instantiate_trait_generic_contract(
    store: &mut TypeStore,
    signature: &GenericSignature,
    subject: TypeId,
    trait_ref: &TraitRef,
) -> Vec<GenericConstraint> {
    instantiate_trait_generic_contract_for_term(store, signature, &TypeTerm::Canonical(subject), trait_ref)
}

/// Materializes a trait's generic contract for a subject `TypeTerm`.
pub fn instantiate_trait_generic_contract_for_term(
    store: &mut TypeStore,
    signature: &GenericSignature,
    subject: &TypeTerm,
    trait_ref: &TraitRef,
) -> Vec<GenericConstraint> {
    let mut subst = crate::types::substitution::TypeSubstitution::new();
    for (&param_id, &arg) in signature.parameters.iter().zip(trait_ref.arguments.iter()) {
        bind_trait_argument(&mut subst, store, param_id, arg);
    }
    signature
        .constraints
        .iter()
        .map(|c| substitute_generic_constraint_self_and_params(store, c, subject, &subst))
        .collect()
}

fn term_to_type_id(store: &mut TypeStore, term: TypeTerm) -> TypeId {
    match term {
        TypeTerm::Canonical(t) => t,
        TypeTerm::SelfType(s) => store.self_type(s),
        TypeTerm::Infer(_) => panic!("inference variables must not appear in instantiated generic contracts"),
    }
}

fn substitute_term_self_and_params(
    store: &mut TypeStore,
    term: &TypeTerm,
    subject: &TypeTerm,
    subst: &crate::types::substitution::TypeSubstitution,
) -> TypeTerm {
    match term {
        TypeTerm::Canonical(ty) => substitute_type_id_self_and_params(store, *ty, subject, subst),
        TypeTerm::SelfType(_) => subject.clone(),
        TypeTerm::Infer(i) => TypeTerm::Infer(*i),
    }
}

fn substitute_type_id_self_and_params(store: &mut TypeStore, ty: TypeId, subject: &TypeTerm, subst: &crate::types::substitution::TypeSubstitution) -> TypeTerm {
    match store.get(ty).clone() {
        crate::types::store::TypeData::SelfType(_) => subject.clone(),
        crate::types::store::TypeData::Parameter(p) => {
            if let Some(replacement) = subst.get(p) {
                TypeTerm::Canonical(replacement)
            } else if let Some(value) = subst.get_value(p) {
                TypeTerm::Canonical(store.intern_with_kind(TypeData::Exact(value), KindId::TYPE))
            } else {
                TypeTerm::Canonical(ty)
            }
        }
        crate::types::store::TypeData::AssociatedProjection(projection) => {
            let subst_subject = substitute_type_id_self_and_params(store, projection.subject, subject, subst);
            let subst_args: Box<[TypeId]> = projection
                .trait_ref
                .arguments
                .iter()
                .map(|&arg| {
                    let term = substitute_type_id_self_and_params(store, arg, subject, subst);
                    term_to_type_id(store, term)
                })
                .collect();
            let trait_ref = TraitRef::new(projection.trait_ref.declaration, subst_args);
            let subject_ty = term_to_type_id(store, subst_subject);
            TypeTerm::Canonical(store.associated_projection(subject_ty, trait_ref, projection.requirement))
        }
        crate::types::store::TypeData::TypeMemberProjection(projection) => {
            let kind = store.kind_of(ty);
            let new_subject = match &projection.subject {
                crate::types::type_member::ProjectionSubject::Type(sub_ty) => {
                    let term = substitute_type_id_self_and_params(store, *sub_ty, subject, subst);
                    crate::types::type_member::ProjectionSubject::Type(term_to_type_id(store, term))
                }
                crate::types::type_member::ProjectionSubject::RecordRow(row_id) => crate::types::type_member::ProjectionSubject::RecordRow(*row_id),
            };
            let arguments = projection
                .arguments
                .iter()
                .map(|arg| match arg {
                    crate::types::type_member::TypeMemberArgument::Type(arg_ty) => {
                        let term = substitute_type_id_self_and_params(store, *arg_ty, subject, subst);
                        crate::types::type_member::TypeMemberArgument::Type(term_to_type_id(store, term))
                    }
                    crate::types::type_member::TypeMemberArgument::Const(c) => crate::types::type_member::TypeMemberArgument::Const(c.clone()),
                    crate::types::type_member::TypeMemberArgument::RecordRow(row_id) => crate::types::type_member::TypeMemberArgument::RecordRow(*row_id),
                })
                .collect::<Vec<_>>()
                .into_boxed_slice();
            TypeTerm::Canonical(store.type_member_projection(
                crate::types::type_member::TypeLevelProjection {
                    subject: new_subject,
                    selector: projection.selector.clone(),
                    arguments,
                    source_declaration: projection.source_declaration.clone(),
                    viewer: projection.viewer.clone(),
                },
                kind,
            ))
        }
        crate::types::store::TypeData::Applied { origin, arguments } => {
            let origin_term = substitute_type_id_self_and_params(store, origin, subject, subst);
            let origin_ty = term_to_type_id(store, origin_term);
            let mut args = Vec::with_capacity(arguments.len());
            for argument in arguments {
                let Some(argument) = argument.as_type_id() else {
                    return TypeTerm::Canonical(ty);
                };
                let substituted = substitute_type_id_self_and_params(store, argument, subject, subst);
                args.push(term_to_type_id(store, substituted));
            }
            TypeTerm::Canonical(store.apply_type_form(origin_ty, &args).unwrap_or(ty))
        }
        crate::types::store::TypeData::Tuple(elements) => {
            let subst_elements: Vec<crate::types::store::TupleTypeElement> = elements
                .elements
                .iter()
                .map(|elem| {
                    let term = substitute_type_id_self_and_params(store, elem.ty, subject, subst);
                    crate::types::store::TupleTypeElement {
                        label: elem.label.clone(),
                        ty: term_to_type_id(store, term),
                    }
                })
                .collect();
            TypeTerm::Canonical(store.tuple(subst_elements.into_boxed_slice()))
        }
        crate::types::store::TypeData::Callable(callable) => {
            let params: Vec<crate::types::store::CallableParameterType> = callable
                .parameters
                .iter()
                .map(|p| {
                    let term = substitute_type_id_self_and_params(store, p.ty, subject, subst);
                    crate::types::store::CallableParameterType {
                        label: p.label.clone(),
                        ty: term_to_type_id(store, term),
                        rest: p.rest,
                        rest_value: p.rest_value,
                    }
                })
                .collect();
            let return_term = substitute_type_id_self_and_params(store, callable.return_type, subject, subst);
            let return_type = term_to_type_id(store, return_term);
            TypeTerm::Canonical(store.callable(crate::types::store::CallableType {
                parameters: params.into_boxed_slice(),
                return_type,
            }))
        }
        _ => TypeTerm::Canonical(subst.apply(store, ty)),
    }
}

fn substitute_generic_constraint_self_and_params(
    store: &mut TypeStore,
    constraint: &GenericConstraint,
    subject: &TypeTerm,
    subst: &crate::types::substitution::TypeSubstitution,
) -> GenericConstraint {
    match constraint {
        GenericConstraint::Conforms { subject: term, trait_ref } => {
            let subst_term = substitute_term_self_and_params(store, term, subject, subst);
            let subst_args: Vec<TypeId> = trait_ref
                .arguments
                .iter()
                .map(|&a| {
                    let t = substitute_type_id_self_and_params(store, a, subject, subst);
                    term_to_type_id(store, t)
                })
                .collect();
            GenericConstraint::Conforms {
                subject: subst_term,
                trait_ref: TraitRef::new(trait_ref.declaration.clone(), subst_args),
            }
        }
        GenericConstraint::Equivalent { left, right } => {
            let subst_left = substitute_term_self_and_params(store, left, subject, subst);
            let subst_right = substitute_term_self_and_params(store, right, subject, subst);
            let (left, right) = if subst_left <= subst_right {
                (subst_left, subst_right)
            } else {
                (subst_right, subst_left)
            };
            GenericConstraint::Equivalent { left, right }
        }
        GenericConstraint::Subtype { lower, upper } => GenericConstraint::Subtype {
            lower: substitute_term_self_and_params(store, lower, subject, subst),
            upper: substitute_term_self_and_params(store, upper, subject, subst),
        },
    }
}
