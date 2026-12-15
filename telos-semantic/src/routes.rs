//! Typed dispatch route model: route arms, declared route sets, coherence
//! certification, and caller-side route application.
//!
//! A selector is one behavior row ([`DispatchEntryId`]). Several typed source
//! callables ([`SourceCallableId`]) may contribute to that row. Route formation
//! turns their completed semantic signatures into canonical [`RouteArm`]s keyed
//! by [`RouteArmId`] (entry plus alpha-normalized parameter domain; the result
//! type is excluded), checks the formation and coherence laws, and publishes
//! one [`DeclaredRouteSet`] per multi-arm entry.
//!
//! Semantics are type semantics, never source order:
//!
//! - arm identity is `(entry, binder, complete parameter pack)`;
//! - arms are stored in a canonical order that is a linear extension of
//!   pointwise specificity (more specific first), tie-broken by the canonical
//!   domain spelling — never by source position;
//! - every pair of overlapping, unordered arms must have an explicit meet arm,
//!   so every admitted runtime argument state has a unique least admitting arm;
//! - more-specific arms return subtypes of less-specific arms;
//! - every discriminating slot must be runtime testable through the canonical
//!   reified type-test evidence ([`RouteSlotPredicate`]).
//!
//! Because canonical order is a linear extension of specificity and coherence
//! guarantees a unique least admitting arm, the first admitting arm in
//! canonical order *is* the least admitting arm. The runtime route head and the
//! reference selector therefore agree by construction.
//!
//! A one-arm entry is ordinary behavior: it never produces a route set.

use std::sync::Arc;

use telos_ast::ast::RestMode;
use telos_common::range::SourceRange;
use telos_type_meta::declaration::RestValueKindRef;

use crate::dispatch::{CallableParameter, CallableSignature};
use crate::identity::{CallableId, DeclarationId, DispatchSide, ImplId};
pub use crate::identity::{CallableLocalId, DispatchEntryId, SourceCallableId};
use crate::types::evidence::{EvidenceOrigin, TypeKnowledge, UnknownReason};
use crate::types::id::TypeId;
use crate::types::outcome::{CancellationToken, QueryBudget, RelationOutcome};
use crate::types::relation::{self, TypeHierarchy};
use crate::types::store::{TypeData, TypeStore};

/// Upper bound on argument atoms examined by one coverage proof. Exceeding it
/// fails predictably instead of exploding (TD-COVER-LIMIT, ROUTE-SPLIT-LIMIT).
pub const ROUTE_COVERAGE_ATOM_LIMIT: usize = 64;

/// Upper bound on arms admitted into one declared route set (TD-REL-BUDGET).
pub const ROUTE_ARM_LIMIT: usize = 256;

/// Alpha-normalized route generic binder.
///
/// Every arm of one multi-arm entry shares one binder shape. Non-generic arms
/// use [`RouteBinder::EMPTY`].
#[derive(Clone, Copy, Debug, Default, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct RouteBinder {
    /// Number of method generic parameters bound by the route.
    pub arity: u32,
}

impl RouteBinder {
    /// Canonical empty binder of a non-generic arm.
    pub const EMPTY: Self = Self { arity: 0 };
}

/// One canonical slot of a complete route parameter pack.
#[derive(Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct RouteSlot {
    /// External label fixed by the selector, if any.
    pub label: Option<Box<str>>,
    /// Rest shape of the slot; rest slots never discriminate arms.
    pub rest: RestMode,
    /// Canonical fixed type or rest-value contract operand.
    pub ty: TypeId,
    /// The exact value role, independent of the capture mode.
    pub rest_value: Option<RestValueKindRef>,
}

/// Route-domain identity: alpha-normalized binder plus complete parameter pack.
///
/// Slot type operands are relative to the canonical type authority; raw
/// equality is not a cross-store portable domain comparison.
#[derive(Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct RouteDomainId {
    /// Alpha-normalized route binder.
    pub binder: RouteBinder,
    /// Canonical complete parameter pack in selector slot order.
    pub parameters: Box<[RouteSlot]>,
}

/// Semantic route-arm identity: entry plus canonical domain. The result type
/// is deliberately excluded. The source-callable local ordinal and provenance
/// are also excluded; reordering contributions does not change the canonical
/// domain under unchanged type authority.
///
/// Architecture: `docs/spec/arch/semantic/foundations/semantic-identity.md`.
#[derive(Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct RouteArmId {
    /// Dispatch entry the arm belongs to.
    pub entry: DispatchEntryId,
    /// Canonical arm domain.
    pub domain: RouteDomainId,
}

/// Certified runtime membership test for one discriminating route slot.
///
/// Predicates reuse the canonical reified type-test authority: an argument is
/// admitted iff its runtime class inherits from one of the certified classes.
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub enum RouteSlotPredicate {
    /// The slot admits every value the static send contract can deliver.
    Always,
    /// Runtime class ancestry against these canonical class declarations.
    NominalAncestry {
        /// First admitted runtime class; a nominal predicate cannot be empty.
        first: DeclarationId,
        /// Additional admitted runtime classes.
        rest: Box<[DeclarationId]>,
    },
}

/// Non-identifying provenance of one route arm.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct RouteArmProvenance {
    /// Range of the authored declaration, when source-backed.
    pub declaration_range: Option<SourceRange>,
}

/// One admitted typed callable contract inside a dispatch entry.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct RouteArm {
    /// Semantic arm identity.
    pub id: RouteArmId,
    /// Source callable realizing the arm.
    pub source_callable: SourceCallableId,
    /// Caller-facing signature projection of the arm.
    pub signature: CallableSignature,
    /// Declared result contract; not part of arm identity.
    pub result: TypeKnowledge,
    /// Finality of the originating declaration, retained across composition.
    pub is_final: bool,
    /// Whether the originating declaration is compiler-owned intrinsic behavior.
    pub is_intrinsic: bool,
    /// Runtime predicates, one per selector slot, in slot order.
    pub predicates: Box<[RouteSlotPredicate]>,
    /// Non-identifying provenance for diagnostics.
    pub provenance: RouteArmProvenance,
}

/// A normalized atomic slot type and certified relations to other atoms.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct RouteExpectedAtom {
    /// Canonical semantic type, projected into a runtime descriptor during lowering.
    pub ty: TypeId,
    /// Indices of atoms this atom is proven to be a subtype of.
    pub subtype_of: Box<[u16]>,
}

/// Semantic authority for composing the expected type of a route-miss frontier.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct RouteExpectedSlot {
    /// Selector slot in declaration order.
    pub slot: u16,
    /// Canonically ordered, distinct atomic domain types.
    pub atoms: Box<[RouteExpectedAtom]>,
    /// Atomic domain indices for each arm, in canonical arm-rank order.
    pub arm_atoms: Box<[Box<[u16]>]>,
    /// Arms whose slot is the unconditional top domain.
    pub arm_always: Box<[bool]>,
}

/// Canonical set of arms directly contributed to one dispatch entry.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct DeclaredRouteSet {
    /// Entry the set belongs to.
    pub entry: DispatchEntryId,
    /// Shared alpha-normalized binder.
    pub binder: RouteBinder,
    /// Arms in canonical order: a linear extension of pointwise specificity
    /// (more specific first), tie-broken by canonical domain spelling.
    pub arms: Box<[Arc<RouteArm>]>,
    /// Slots whose types differ between arms; only these are tested at runtime.
    pub discriminating_slots: Box<[u16]>,
    /// Certified expected-type components for route-miss diagnostics.
    pub expected_slots: Box<[RouteExpectedSlot]>,
}

/// Behaviour-relative identity of a composed receiver route.
///
/// Unlike [`DispatchEntryId`], this key identifies the receiver whose effective
/// dispatch row is being described.  The contributing declaration may be an
/// ancestor of `receiver`.
#[derive(Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct EffectiveRouteKey {
    pub receiver: DeclarationId,
    pub side: DispatchSide,
    pub selector: telos_common::selector::Selector,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum EffectiveRouteArmOrigin {
    Local,
    Inherent { implementation: ImplId },
    Inherited { from: DeclarationId },
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum EffectiveRouteArmBinding {
    Local { callable: CallableId },
    Inherited { parent: EffectiveRouteKey, parent_rank: u16 },
}

/// One arm in a receiver-relative effective route.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct EffectiveRouteArm {
    pub rank: u16,
    pub arm: Arc<RouteArm>,
    pub origin: EffectiveRouteArmOrigin,
    pub binding: EffectiveRouteArmBinding,
}

/// Canonical route after superclass composition and local shadowing.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct EffectiveRouteSet {
    pub key: EffectiveRouteKey,
    pub arms: Box<[EffectiveRouteArm]>,
    pub discriminating_slots: Box<[u16]>,
    pub expected_slots: Box<[RouteExpectedSlot]>,
}

impl DeclaredRouteSet {
    /// Canonical rank of the arm realized by `callable`.
    pub fn rank_of(&self, callable: &CallableId) -> Option<usize> {
        self.arms.iter().position(|arm| &arm.source_callable == callable)
    }

    /// Arm realized by `callable`.
    pub fn arm_for(&self, callable: &CallableId) -> Option<&Arc<RouteArm>> {
        self.arms.iter().find(|arm| &arm.source_callable == callable)
    }
}

/// One completed source-callable contribution offered to route formation.
#[derive(Clone, Debug)]
pub struct RouteCandidate {
    /// Source callable identity.
    pub callable: SourceCallableId,
    /// Caller-facing signature projection.
    pub signature: CallableSignature,
    /// Whether the declaration is `final`.
    pub is_final: bool,
    /// Whether the declaration is compiler-owned intrinsic behavior.
    pub is_intrinsic: bool,
    /// Whether the result type was written explicitly (or is native-declared).
    pub declared_result: bool,
    /// Declaration range used for diagnostics.
    pub range: Option<SourceRange>,
}

/// Formation or coherence violation of one route entry.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum RouteFormationError {
    /// Zero-slot selectors cannot be multi-arm.
    ZeroSlot,
    /// The member kind cannot be multi-arm.
    IneligibleKind,
    /// Arms disagree on method generic arity, or generic multi-arm routes.
    GenericBinder,
    /// Rest slots differ between arms.
    RestMismatch,
    /// `final` is not uniform across the entry.
    FinalityMismatch,
    /// A local contribution would extend or replace a protected superclass selector.
    ProtectedInheritedArm { parent_rank: usize },
    /// Intrinsic selectors are singular.
    Intrinsic,
    /// An arm lacks a declared result contract.
    MissingResult,
    /// A slot has no completed semantic type.
    IncompleteSlot,
    /// Two declarations have the same canonical domain.
    Duplicate {
        /// Index of the earlier duplicate candidate.
        first: usize,
        /// Index of the later duplicate candidate.
        second: usize,
    },
    /// A discriminating slot type has no sound runtime test.
    Untestable {
        /// Offending candidate.
        arm: usize,
        /// Offending slot.
        slot: usize,
    },
    /// Two arms overlap without order and without an explicit meet arm.
    MissingMeet {
        /// First arm.
        left: usize,
        /// Second arm.
        right: usize,
    },
    /// A more specific arm's result is not a subtype of a less specific arm's.
    NonMonotoneResult {
        /// More specific arm.
        specific: usize,
        /// Less specific arm.
        general: usize,
    },
    /// A relation query could not be decided within budget.
    Undecided {
        /// First arm.
        left: usize,
        /// Second arm.
        right: usize,
    },
    /// Too many arms.
    TooManyArms,
}

/// Relation of two route domains under pointwise parameter-pack subtyping.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum DomainOrder {
    /// Equivalent packs.
    Equivalent,
    /// Left is strictly more specific.
    LeftMoreSpecific,
    /// Right is strictly more specific.
    RightMoreSpecific,
    /// Some slot is provably disjoint; no runtime state admits both.
    Disjoint,
    /// Overlap without order (or overlap not refuted).
    Unordered,
}

/// Static environment needed by route relations.
pub struct RouteRelationEnv<'a> {
    /// Canonical type store.
    pub store: &'a mut TypeStore,
    /// Class/trait hierarchy authority.
    pub hierarchy: &'a dyn TypeHierarchy,
}

/// Outcome of a bounded subtype query used by route relations.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum SubOutcome {
    /// Subtype proven.
    Proven,
    /// Subtype refuted.
    Refuted,
    /// Static order is not established (including dynamic or blocked evidence).
    Undecided,
}

/// Preserve operational stops inside order reduction, even though the
/// compatibility SubOutcome API projects them to Undecided.
fn classify_route_subtype(outcome: RelationOutcome) -> Result<SubOutcome, ()> {
    match outcome {
        RelationOutcome::Proven { .. } => Ok(SubOutcome::Proven),
        outcome if outcome.is_definitively_refuted() => Ok(SubOutcome::Refuted),
        RelationOutcome::Cancelled | RelationOutcome::BudgetExceeded(_) | RelationOutcome::InternalFailure(_)
        | RelationOutcome::Blocked(crate::types::outcome::BlockReason::BudgetExceeded(_)) => Err(()),
        _ => Ok(SubOutcome::Undecided),
    }
}

// Route ordering asks for two independent conjunctions of slot relations.
// An unresolved slot cannot prove order, but another slot can refute it.
fn conjoin_route_subtype(left: SubOutcome, right: SubOutcome) -> SubOutcome {
    use SubOutcome::{Proven, Refuted, Undecided};
    match (left, right) {
        (Refuted, _) | (_, Refuted) => Refuted,
        (Proven, Proven) => Proven,
        _ => Undecided,
    }
}

impl RouteRelationEnv<'_> {
    /// Bounded subtype query.
    pub fn subtype(&mut self, sub: TypeId, sup: TypeId) -> SubOutcome {
        self.subtype_for_order(sub, sup).unwrap_or(SubOutcome::Undecided)
    }

    fn subtype_for_order(&mut self, sub: TypeId, sup: TypeId) -> Result<SubOutcome, ()> {
        if sub == sup {
            return Ok(SubOutcome::Proven);
        }
        let mut budget = QueryBudget::default();
        let cancellation = CancellationToken::new();
        classify_route_subtype(relation::check_subtype_bounded(self.store, self.hierarchy, sub, sup, &mut budget, &cancellation))
    }

    /// Result order with a `Self` result read through its upper bound.
    ///
    /// `Self` denotes the receiver's own type, which is always a subtype of
    /// the declaring owner, so `Self <: T` holds whenever the owner's type is
    /// a subtype of `T`. A general `Self` result is left to the relation: no
    /// other type is a subtype of every receiver's own type.
    pub fn result_subtype(&mut self, specific: TypeId, general: TypeId) -> SubOutcome {
        if specific == general {
            return SubOutcome::Proven;
        }
        let general_is_self = matches!(self.store.get(general), TypeData::SelfType(_));
        let owner = match self.store.get(specific) {
            TypeData::SelfType(term) if !general_is_self && term.role == crate::types::parameter::SelfRole::InstanceType => Some(term.owner.clone()),
            _ => None,
        };
        let specific = owner.map_or(specific, |owner| self.store.nominal(owner));
        self.subtype(specific, general)
    }

    /// Conservative disjointness: `true` only with proof.
    pub fn disjoint(&self, left: TypeId, right: TypeId) -> bool {
        crate::checker::type_test::prove_disjoint(self.store, self.hierarchy, left, right)
    }

    /// Pointwise order of two equal-shape domains.
    pub fn domain_order(&mut self, left: &RouteDomainId, right: &RouteDomainId) -> Result<DomainOrder, ()> {
        if left.binder != right.binder
            || left.parameters.len() != right.parameters.len()
            || left.parameters.iter().zip(right.parameters.iter()).any(|(l, r)| !route_slot_shapes_agree(l, r))
        {
            return Err(());
        }
        let mut left_le = SubOutcome::Proven;
        let mut right_le = SubOutcome::Proven;
        for (l, r) in left.parameters.iter().zip(right.parameters.iter()) {
            if l.rest != RestMode::None {
                continue;
            }
            if self.disjoint(l.ty, r.ty) {
                return Ok(DomainOrder::Disjoint);
            }
            if left_le != SubOutcome::Refuted {
                left_le = conjoin_route_subtype(left_le, self.subtype_for_order(l.ty, r.ty)?);
            }
            if right_le != SubOutcome::Refuted {
                right_le = conjoin_route_subtype(right_le, self.subtype_for_order(r.ty, l.ty)?);
            }
        }
        use SubOutcome::{Proven, Refuted, Undecided};
        Ok(match (left_le, right_le) {
            (Proven, Proven) => DomainOrder::Equivalent,
            (Proven, Refuted) => DomainOrder::LeftMoreSpecific,
            (Refuted, Proven) => DomainOrder::RightMoreSpecific,
            (Refuted, Refuted) => DomainOrder::Unordered,
            (Undecided, _) | (_, Undecided) => return Err(()),
        })
    }

    /// Runtime-testable predicate for a slot type, reusing type-test evidence.
    pub fn slot_predicate(&mut self, ty: TypeId) -> Option<RouteSlotPredicate> {
        let any = self.any_type();
        if any.is_some_and(|any| any == ty) {
            return Some(RouteSlotPredicate::Always);
        }
        let members = match self.store.get(ty) {
            TypeData::Union(members) => members.to_vec(),
            _ => vec![ty],
        };
        let mut classes = Vec::<DeclarationId>::new();
        for member in members {
            let declaration = match self.store.get(member).clone() {
                TypeData::Never => continue,
                TypeData::Nominal { declaration } => declaration,
                _ => return None,
            };
            if !crate::checker::type_test::is_runtime_class(self.hierarchy, &declaration) {
                return None;
            }
            if !classes.contains(&declaration) {
                classes.push(declaration);
            }
        }
        let mut classes = classes.into_iter();
        let first = classes.next()?;
        Some(RouteSlotPredicate::NominalAncestry {
            first,
            rest: classes.collect(),
        })
    }

    /// Meet of two slot types as atoms whose union denotes `left & right`.
    ///
    /// Each side is split into its union members. Two members meet in the
    /// more specific one when they are ordered and in nothing when they are
    /// provably disjoint, which decides every pair of runtime classes under
    /// single inheritance. `None` means some member pair is neither ordered
    /// nor provably disjoint, so the meet is unknown. An empty list is a
    /// proof that the slots share no value.
    pub fn slot_meet(&mut self, left: TypeId, right: TypeId) -> Option<Vec<TypeId>> {
        let mut meet = Vec::new();
        for l in self.atoms(left) {
            for r in self.atoms(right) {
                let atom = if self.subtype(l, r) == SubOutcome::Proven {
                    l
                } else if self.subtype(r, l) == SubOutcome::Proven {
                    r
                } else if self.disjoint(l, r) {
                    continue;
                } else {
                    return None;
                };
                if !meet.contains(&atom) {
                    meet.push(atom);
                }
            }
        }
        Some(meet)
    }

    fn any_type(&mut self) -> Option<TypeId> {
        let any = crate::core_surface::universe_declaration(telos_native_meta::UniverseKey::Any);
        Some(self.store.nominal(any))
    }

    /// Splits a static argument type into canonical coverage atoms.
    fn atoms(&self, ty: TypeId) -> Vec<TypeId> {
        match self.store.get(ty) {
            TypeData::Union(members) => members.to_vec(),
            TypeData::Never => Vec::new(),
            _ => vec![ty],
        }
    }
}

/// Rest captures do not discriminate arms. Only identical, available
/// rest contracts may be skipped by the fixed-slot route order kernel.
fn route_slot_shapes_agree(left: &RouteSlot, right: &RouteSlot) -> bool {
    left.label == right.label
        && left.rest == right.rest
        && if left.rest == RestMode::None {
            left.rest_value.is_none() && right.rest_value.is_none()
        } else {
            left.rest_value.is_some() && left.rest_value == right.rest_value && left.ty == right.ty
        }
}

fn candidate_domain(store: &mut TypeStore, candidate: &RouteCandidate) -> Result<RouteDomainId, RouteFormationError> {
    let mut parameters = Vec::with_capacity(candidate.signature.parameters.len());
    for parameter in &candidate.signature.parameters {
        let (ty, rest_value) = if parameter.rest == RestMode::None {
            (parameter.ty.ty().ok_or(RouteFormationError::IncompleteSlot)?, None)
        } else {
            let structural = parameter.structural_type(store).ok_or(RouteFormationError::IncompleteSlot)?;
            (structural.ty, structural.rest_value)
        };
        parameters.push(RouteSlot {
            label: parameter.external_label.as_deref().map(Box::from),
            rest: parameter.rest,
            ty,
            rest_value,
        });
    }
    let arity = candidate
        .signature
        .generics
        .as_ref()
        .map_or(0, |generics| u32::try_from(generics.parameters.len()).unwrap_or(u32::MAX));
    Ok(RouteDomainId {
        binder: RouteBinder { arity },
        parameters: parameters.into_boxed_slice(),
    })
}

/// Whether a selector's member kind may be multi-arm.
pub fn selector_is_route_eligible(selector: &telos_common::selector::Selector) -> bool {
    use telos_common::selector::SelectorKind;
    if selector.slots.is_empty() {
        return false;
    }
    if matches!(selector.encode().as_str(), "===(_)" | "is(_)" | "doesNotUnderstand(_)") {
        return false;
    }
    matches!(
        selector.kind,
        SelectorKind::Method | SelectorKind::Setter | SelectorKind::SubscriptGet | SelectorKind::SubscriptSet
    )
}

/// Forms and certifies the declared route set of one multi-arm entry.
///
/// `candidates` must all contribute to `entry` and number at least two.
/// Returns the canonical set, or every violation found with candidate indices.
pub fn form_declared_route_set(
    env: &mut RouteRelationEnv<'_>,
    entry: DispatchEntryId,
    candidates: &[RouteCandidate],
) -> Result<DeclaredRouteSet, Vec<RouteFormationError>> {
    debug_assert!(candidates.len() >= 2, "a declared route set requires several source arms");
    certify_route_contract(env, entry, candidates, None).map(|(route, _)| route)
}

/// Forms one local route contribution for composition with an inherited
/// receiver-relative route. A singleton contribution is meaningful here:
/// inheritance, not declaration-local multiplicity, makes the selector a route.
pub(crate) fn form_declared_route_contribution(
    env: &mut RouteRelationEnv<'_>,
    entry: DispatchEntryId,
    candidates: &[RouteCandidate],
) -> Result<DeclaredRouteSet, Vec<RouteFormationError>> {
    debug_assert!(!candidates.is_empty(), "an inherited route contribution must contain at least one arm");
    certify_route_contract(env, entry, candidates, None).map(|(route, _)| route)
}

/// Certifies contracts without changing the identities of inherited arms.
fn certify_route_contract(
    env: &mut RouteRelationEnv<'_>,
    entry: DispatchEntryId,
    candidates: &[RouteCandidate],
    identities: Option<&[RouteArmId]>,
) -> Result<(DeclaredRouteSet, Vec<usize>), Vec<RouteFormationError>> {
    debug_assert!(!candidates.is_empty());
    let mut errors = Vec::new();
    if candidates.len() > ROUTE_ARM_LIMIT {
        return Err(vec![RouteFormationError::TooManyArms]);
    }
    if entry.selector.slots.is_empty() {
        return Err(vec![RouteFormationError::ZeroSlot]);
    }
    if !selector_is_route_eligible(&entry.selector) {
        return Err(vec![RouteFormationError::IneligibleKind]);
    }
    if candidates.iter().any(|candidate| candidate.is_intrinsic) {
        errors.push(RouteFormationError::Intrinsic);
    }
    if candidates.iter().any(|candidate| candidate.is_final) != candidates.iter().all(|candidate| candidate.is_final) {
        errors.push(RouteFormationError::FinalityMismatch);
    }
    if candidates
        .iter()
        .any(|candidate| !candidate.declared_result || candidate.signature.return_type.ty().is_none())
    {
        errors.push(RouteFormationError::MissingResult);
    }

    let mut domains = Vec::with_capacity(candidates.len());
    for candidate in candidates {
        match candidate_domain(env.store, candidate) {
            Ok(domain) => domains.push(domain),
            Err(error) => {
                errors.push(error);
                return Err(errors);
            }
        }
    }
    // TD-BINDER-UNIFORM. Generic multi-arm binders need alpha-normalized bound
    // comparison and family-wide inference; until that lands the route layer
    // admits only the canonical empty binder rather than guessing.
    if domains.iter().any(|domain| domain.binder != RouteBinder::EMPTY) {
        errors.push(RouteFormationError::GenericBinder);
        return Err(errors);
    }
    // Shape: identical slot labels/rest layout follow from the exact selector;
    // rest slot types must be equal across arms (TD-DOMAIN-REST).
    let shape = &domains[0];
    for domain in &domains[1..] {
        if domain.parameters.len() != shape.parameters.len() {
            errors.push(RouteFormationError::RestMismatch);
            return Err(errors);
        }
        for (left, right) in shape.parameters.iter().zip(domain.parameters.iter()) {
            if !route_slot_shapes_agree(left, right) {
                errors.push(RouteFormationError::RestMismatch);
                return Err(errors);
            }
        }
    }

    // Pairwise relations (TD-SCALE-PAIR: bounded by ROUTE_ARM_LIMIT²).
    let count = candidates.len();
    let mut order = vec![vec![DomainOrder::Unordered; count]; count];
    for left in 0..count {
        for right in (left + 1)..count {
            let relation = match env.domain_order(&domains[left], &domains[right]) {
                Ok(relation) => relation,
                Err(()) => {
                    errors.push(RouteFormationError::Undecided { left, right });
                    continue;
                }
            };
            if relation == DomainOrder::Equivalent || domains[left] == domains[right] {
                errors.push(RouteFormationError::Duplicate { first: left, second: right });
            }
            order[left][right] = relation;
            order[right][left] = match relation {
                DomainOrder::LeftMoreSpecific => DomainOrder::RightMoreSpecific,
                DomainOrder::RightMoreSpecific => DomainOrder::LeftMoreSpecific,
                other => other,
            };
        }
    }
    if !errors.is_empty() {
        return Err(errors);
    }

    // Coherence (TD-MEET-PAIR): unordered overlapping arms need an explicit
    // meet arm M with M <= both and M covering their pointwise meet. The store
    // has no intersection type, so a slot meet is kept as a list of atoms
    // whose union denotes it (see `slot_meet`). A slot whose meet cannot be
    // computed leaves the pair without a meet (TD-MEET-UNKNOWN).
    for left in 0..count {
        for right in (left + 1)..count {
            if order[left][right] != DomainOrder::Unordered {
                continue;
            }
            let mut meet = Vec::with_capacity(domains[left].parameters.len());
            let mut computable = true;
            let mut overlapping = true;
            for (l, r) in domains[left].parameters.iter().zip(domains[right].parameters.iter()) {
                if l.rest != RestMode::None {
                    meet.push(vec![l.ty]);
                    continue;
                }
                match env.slot_meet(l.ty, r.ty) {
                    Some(atoms) => {
                        overlapping &= !atoms.is_empty();
                        meet.push(atoms);
                    }
                    None => {
                        computable = false;
                        break;
                    }
                }
            }
            // A slot with an empty meet admits no common runtime value, so the
            // arms never compete and need no meet arm.
            let has_meet =
                computable
                    && (!overlapping
                        || (0..count).any(|candidate| {
                            candidate != left
                                && candidate != right
                                && domains[candidate].parameters.iter().zip(meet.iter()).all(|(slot, atoms)| {
                                    slot.rest != RestMode::None || atoms.iter().all(|&atom| env.subtype(atom, slot.ty) == SubOutcome::Proven)
                                })
                                && matches!(order[candidate][left], DomainOrder::LeftMoreSpecific)
                                && matches!(order[candidate][right], DomainOrder::LeftMoreSpecific)
                        }));
            if !has_meet {
                errors.push(RouteFormationError::MissingMeet { left, right });
            }
        }
    }

    // Result monotonicity (TD-MONOTONE).
    for specific in 0..count {
        for general in 0..count {
            if order[specific][general] != DomainOrder::LeftMoreSpecific {
                continue;
            }
            let (Some(specific_result), Some(general_result)) =
                (candidates[specific].signature.return_type.ty(), candidates[general].signature.return_type.ty())
            else {
                continue;
            };
            match env.result_subtype(specific_result, general_result) {
                SubOutcome::Proven => {}
                SubOutcome::Refuted => errors.push(RouteFormationError::NonMonotoneResult { specific, general }),
                SubOutcome::Undecided => errors.push(RouteFormationError::Undecided {
                    left: specific,
                    right: general,
                }),
            }
        }
    }

    // Runtime-tested fixed slots and the discriminating subset.
    //
    // The route-selection kernel may optimize specificity work to the
    // discriminating subset only after the entry contract has admitted every
    // shared fixed slot. Until runtime membership plans can encode every Telos
    // type shape, route formation fails closed when any fixed slot lacks a
    // complete runtime predicate (TD-TESTABLE-REJECT).
    let slot_count = shape.parameters.len();
    let runtime_tested = (0..slot_count)
        .filter(|&slot| shape.parameters[slot].rest == RestMode::None)
        .collect::<Vec<_>>();
    let discriminating = runtime_tested
        .iter()
        .copied()
        .filter(|&slot| domains.iter().any(|domain| domain.parameters[slot].ty != shape.parameters[slot].ty))
        .collect::<Vec<_>>();
    let mut predicates = vec![Vec::with_capacity(slot_count); count];
    for (arm, domain) in domains.iter().enumerate() {
        for slot in 0..slot_count {
            let predicate = if runtime_tested.contains(&slot) && matches!(env.store.get(domain.parameters[slot].ty), TypeData::Never) {
                errors.push(RouteFormationError::Untestable { arm, slot });
                RouteSlotPredicate::Always
            } else if runtime_tested.contains(&slot) {
                match env.slot_predicate(domain.parameters[slot].ty) {
                    Some(predicate) => predicate,
                    None => {
                        errors.push(RouteFormationError::Untestable { arm, slot });
                        RouteSlotPredicate::Always
                    }
                }
            } else {
                RouteSlotPredicate::Always
            };
            predicates[arm].push(predicate);
        }
    }
    if !errors.is_empty() {
        return Err(errors);
    }

    // Canonical order: repeatedly take the minimal remaining arms (no other
    // remaining arm is strictly more specific), tie-broken by canonical domain
    // spelling. This is a linear extension of specificity.
    let spelling = domains
        .iter()
        .map(|domain| {
            domain
                .parameters
                .iter()
                .map(|slot| env.store.format_type(slot.ty))
                .collect::<Vec<_>>()
                .join(",")
        })
        .collect::<Vec<_>>();
    let mut remaining = (0..count).collect::<Vec<_>>();
    let mut canonical = Vec::with_capacity(count);
    while !remaining.is_empty() {
        let mut minimal = remaining
            .iter()
            .copied()
            .filter(|&arm| {
                !remaining
                    .iter()
                    .any(|&other| other != arm && order[other][arm] == DomainOrder::LeftMoreSpecific)
            })
            .collect::<Vec<_>>();
        minimal.sort_by(|&left, &right| spelling[left].cmp(&spelling[right]));
        let next = minimal[0];
        canonical.push(next);
        remaining.retain(|&arm| arm != next);
    }

    let mut predicates = predicates.into_iter().map(Some).collect::<Vec<_>>();
    let mut domains = domains.into_iter().map(Some).collect::<Vec<_>>();
    let arms = canonical
        .iter()
        .map(|&index| {
            let candidate = &candidates[index];
            Arc::new(RouteArm {
                id: match identities {
                    Some(ids) => ids[index].clone(),
                    None => RouteArmId {
                        entry: entry.clone(),
                        domain: domains[index].take().expect("each domain is consumed once"),
                    },
                },
                source_callable: candidate.callable.clone(),
                signature: candidate.signature.clone(),
                result: candidate.signature.return_type.clone(),
                is_final: candidate.is_final,
                is_intrinsic: candidate.is_intrinsic,
                predicates: predicates[index].take().expect("each predicate row is consumed once").into_boxed_slice(),
                provenance: RouteArmProvenance {
                    declaration_range: candidate.range,
                },
            })
        })
        .collect::<Vec<_>>();
    // The runtime composes a miss frontier from these semantic atoms and
    // certified relations; it never asks the VM to solve subtype relations.
    let mut expected_slots = Vec::with_capacity(runtime_tested.len());
    for &slot in &runtime_tested {
        let mut atom_types = Vec::new();
        let mut arm_types = Vec::with_capacity(arms.len());
        let mut arm_always = Vec::with_capacity(arms.len());
        for (rank, arm) in arms.iter().enumerate() {
            let always = matches!(arm.predicates[slot], RouteSlotPredicate::Always);
            arm_always.push(always);
            if always {
                arm_types.push(Vec::new());
                continue;
            }
            let types = env.atoms(arm.id.domain.parameters[slot].ty);
            if types.is_empty() || types.iter().any(|ty| !matches!(env.store.get(*ty), TypeData::Nominal { .. })) {
                return Err(vec![RouteFormationError::Untestable { arm: rank, slot }]);
            }
            atom_types.extend(types.iter().copied());
            arm_types.push(types);
        }
        atom_types.sort_unstable_by(|left, right| {
            let TypeData::Nominal { declaration: left } = env.store.get(*left) else {
                unreachable!("atoms checked above")
            };
            let TypeData::Nominal { declaration: right } = env.store.get(*right) else {
                unreachable!("atoms checked above")
            };
            left.cmp(right)
        });
        atom_types.dedup();
        if atom_types.len() > usize::from(u16::MAX) {
            return Err(vec![RouteFormationError::Untestable { arm: 0, slot }]);
        }
        let mut atoms = Vec::with_capacity(atom_types.len());
        for &ty in &atom_types {
            let mut subtype_of = Vec::new();
            for (index, &other) in atom_types.iter().enumerate() {
                match env.subtype(ty, other) {
                    SubOutcome::Proven => subtype_of.push(index as u16),
                    SubOutcome::Refuted => {}
                    SubOutcome::Undecided => return Err(vec![RouteFormationError::Untestable { arm: 0, slot }]),
                }
            }
            atoms.push(RouteExpectedAtom {
                ty,
                subtype_of: subtype_of.into_boxed_slice(),
            });
        }
        let arm_atoms = arm_types
            .into_iter()
            .map(|types| {
                types
                    .into_iter()
                    .map(|ty| atom_types.iter().position(|atom| *atom == ty).expect("atom collected above") as u16)
                    .collect::<Vec<_>>()
                    .into_boxed_slice()
            })
            .collect::<Vec<_>>()
            .into_boxed_slice();
        expected_slots.push(RouteExpectedSlot {
            slot: slot as u16,
            atoms: atoms.into_boxed_slice(),
            arm_atoms,
            arm_always: arm_always.into_boxed_slice(),
        });
    }
    Ok((
        DeclaredRouteSet {
            entry,
            binder: RouteBinder::EMPTY,
            arms: arms.into_boxed_slice(),
            discriminating_slots: discriminating
                .into_iter()
                .map(|slot| u16::try_from(slot).unwrap_or(u16::MAX))
                .collect::<Vec<_>>()
                .into_boxed_slice(),
            expected_slots: expected_slots.into_boxed_slice(),
        },
        canonical,
    ))
}

/// Composes one receiver-relative route from a superclass effective route and
/// the receiver's local declared route. The shared certification kernel retains
/// each contribution's existing arm identity.
pub fn compose_effective_route(
    env: &mut RouteRelationEnv<'_>,
    receiver: DeclarationId,
    side: DispatchSide,
    selector: telos_common::selector::Selector,
    parent: Option<&EffectiveRouteSet>,
    local: &DeclaredRouteSet,
) -> Result<EffectiveRouteSet, Vec<RouteFormationError>> {
    let key = EffectiveRouteKey {
        receiver: receiver.clone(),
        side,
        selector: selector.clone(),
    };
    let mut inherited = parent.map(|route| route.arms.iter().enumerate().collect::<Vec<_>>()).unwrap_or_default();
    let local_arms = local.arms.iter().collect::<Vec<_>>();
    // Finality protects the entire selector, not only domains a local arm
    // would shadow. Intrinsic selectors likewise cannot be extended.
    if !local_arms.is_empty()
        && let Some((parent_rank, _)) = inherited.iter().find(|(_, arm)| arm.arm.is_final || arm.arm.is_intrinsic)
    {
        return Err(vec![RouteFormationError::ProtectedInheritedArm { parent_rank: *parent_rank }]);
    }
    let mut errors = Vec::new();

    // ROUTE-SHADOW: remove inherited arms whose domains are covered by a
    // local arm, while checking covariance against every removed result.
    inherited.retain(|(_, inherited_arm)| {
        let mut shadowed = false;
        for local_arm in &local_arms {
            let relation = match env.domain_order(&inherited_arm.arm.id.domain, &local_arm.id.domain) {
                Ok(relation) => relation,
                Err(()) => {
                    errors.push(RouteFormationError::Undecided { left: 0, right: 0 });
                    continue;
                }
            };
            if matches!(relation, DomainOrder::LeftMoreSpecific | DomainOrder::Equivalent) {
                shadowed = true;
                match (local_arm.result.ty(), inherited_arm.arm.result.ty()) {
                    (Some(local_result), Some(inherited_result)) => match env.result_subtype(local_result, inherited_result) {
                        SubOutcome::Proven => {}
                        SubOutcome::Refuted => errors.push(RouteFormationError::NonMonotoneResult { specific: 0, general: 0 }),
                        SubOutcome::Undecided => errors.push(RouteFormationError::Undecided { left: 0, right: 0 }),
                    },
                    _ => errors.push(RouteFormationError::MissingResult),
                }
            }
        }
        !shadowed
    });
    if !errors.is_empty() {
        return Err(errors);
    }

    let candidates = inherited
        .iter()
        .map(|(_, arm)| RouteCandidate {
            callable: arm.arm.source_callable.clone(),
            signature: arm.arm.signature.clone(),
            is_final: arm.arm.is_final,
            is_intrinsic: arm.arm.is_intrinsic,
            declared_result: arm.arm.result.ty().is_some(),
            range: arm.arm.provenance.declaration_range,
        })
        .chain(local_arms.iter().map(|arm| RouteCandidate {
            callable: arm.source_callable.clone(),
            signature: arm.signature.clone(),
            is_final: arm.is_final,
            is_intrinsic: arm.is_intrinsic,
            declared_result: arm.result.ty().is_some(),
            range: arm.provenance.declaration_range,
        }))
        .collect::<Vec<_>>();
    let identities = inherited
        .iter()
        .map(|(_, arm)| arm.arm.id.clone())
        .chain(local_arms.iter().map(|arm| arm.id.clone()))
        .collect::<Vec<_>>();
    // With no local contribution the parent's ordering and slot proofs still
    // apply. Only the receiver key and immediate-parent bindings change.
    let inherited_only = parent.filter(|_| local_arms.is_empty());
    let certified = if inherited_only.is_none() && candidates.len() >= 2 {
        let entry = DispatchEntryId::new(receiver.clone(), selector.clone(), side);
        Some(certify_route_contract(env, entry, &candidates, Some(&identities))?)
    } else {
        None
    };

    let source_arms = inherited
        .iter()
        .map(|(parent_rank, arm)| (arm.arm.clone(), Some(*parent_rank)))
        .chain(local_arms.iter().map(|arm| ((*arm).clone(), None)))
        .collect::<Vec<_>>();
    let order = certified
        .as_ref()
        .map(|(_, order)| order.clone())
        .unwrap_or_else(|| (0..source_arms.len()).collect());
    let mut effective_arms = Vec::with_capacity(order.len());
    for (rank, index) in order.into_iter().enumerate() {
        let (source, inherited_rank) = &source_arms[index];
        let (origin, binding) = if inherited_rank.is_none() {
            (
                EffectiveRouteArmOrigin::Local,
                EffectiveRouteArmBinding::Local {
                    callable: source.source_callable.clone(),
                },
            )
        } else {
            let parent = parent.ok_or_else(|| vec![RouteFormationError::Undecided { left: rank, right: rank }])?;
            let parent_rank = inherited_rank.expect("inherited source retains its parent position");
            let from = source
                .source_callable
                .try_declaration_owner()
                .cloned()
                .ok_or_else(|| vec![RouteFormationError::Undecided { left: rank, right: rank }])?;
            (
                EffectiveRouteArmOrigin::Inherited { from },
                EffectiveRouteArmBinding::Inherited {
                    parent: parent.key.clone(),
                    parent_rank: u16::try_from(parent_rank).unwrap_or(u16::MAX),
                },
            )
        };
        let arm = certified.as_ref().map_or_else(|| source.clone(), |(route, _)| route.arms[rank].clone());
        effective_arms.push(EffectiveRouteArm {
            rank: u16::try_from(rank).unwrap_or(u16::MAX),
            arm,
            origin,
            binding,
        });
    }
    Ok(EffectiveRouteSet {
        key,
        arms: effective_arms.into_boxed_slice(),
        discriminating_slots: certified
            .as_ref()
            .map(|(route, _)| route.discriminating_slots.clone())
            .or_else(|| inherited_only.map(|route| route.discriminating_slots.clone()))
            .unwrap_or_default(),
        expected_slots: certified
            .as_ref()
            .map(|(route, _)| route.expected_slots.clone())
            .or_else(|| inherited_only.map(|route| route.expected_slots.clone()))
            .unwrap_or_default(),
    })
}

impl EffectiveRouteSet {
    /// Projects this receiver-relative authority into the route contract carried
    /// by a callable surface row. Arm identities remain those of the source
    /// declarations; only the entry owner is receiver-relative.
    pub fn surface_route(&self) -> Arc<DeclaredRouteSet> {
        let binder = self.arms.first().map(|arm| arm.arm.id.domain.binder).unwrap_or(RouteBinder::EMPTY);
        Arc::new(DeclaredRouteSet {
            entry: DispatchEntryId::new(self.key.receiver.clone(), self.key.selector.clone(), self.key.side),
            binder,
            arms: self.arms.iter().map(|arm| Arc::clone(&arm.arm)).collect::<Vec<_>>().into_boxed_slice(),
            discriminating_slots: self.discriminating_slots.clone(),
            expected_slots: self.expected_slots.clone(),
        })
    }
}

/// Entry-row projection of a route set used by route-unaware consumers.
///
/// Parameters are the per-slot unions of arm parameter types and the result is
/// the union of arm results. This is a sound over-approximation of the route
/// intersection type; it never silently selects one arm (TD-SURFACE-LEGACY).
pub fn route_entry_signature(store: &mut TypeStore, route: &Arc<DeclaredRouteSet>) -> CallableSignature {
    let first = &route.arms[0].signature;
    let parameters = (0..first.parameters.len())
        .map(|slot| {
            let template = &first.parameters[slot];
            let types = route
                .arms
                .iter()
                .filter_map(|arm| arm.signature.parameters.get(slot).and_then(|parameter| parameter.ty.ty()))
                .collect::<Vec<_>>();
            let ty = store.union(&types);
            let mut parameter =
                CallableParameter::new(template.local_name.clone(), TypeKnowledge::assumed(ty, EvidenceOrigin::CallableSignature)).with_rest(template.rest);
            if template.rest != RestMode::None {
                parameter = parameter.with_contract(template.contract.clone());
            }
            parameter.external_label = template.external_label.clone();
            parameter
        })
        .collect::<Vec<_>>();
    let results = route.arms.iter().filter_map(|arm| arm.result.ty()).collect::<Vec<_>>();
    let return_type = if results.len() == route.arms.len() {
        TypeKnowledge::assumed(store.union(&results), EvidenceOrigin::CallableSignature)
    } else {
        TypeKnowledge::Unknown(UnknownReason::NoTypeEvidence)
    };
    let mut signature = CallableSignature::new(first.selector.clone(), parameters, return_type).with_kind(first.kind);
    signature.route = Some(Arc::clone(route));
    signature
}

/// Projects the canonical receiver-relative route into the ordinary callable
/// surface. Route-aware checking then consumes the exact same composed arm set
/// that ordinary dispatch published.
pub fn effective_route_entry_signature(store: &mut TypeStore, route: &EffectiveRouteSet) -> CallableSignature {
    route_entry_signature(store, &route.surface_route())
}

/// Static argument fact for one bound route slot.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum RouteArgument {
    /// Statically known argument type.
    Static(TypeId),
    /// Dynamic argument lane: an open runtime region.
    Dynamic,
    /// Not a discriminating input (rest lane, unbound).
    Ignored,
}

/// Semantic route application product for one send site.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum RouteApplication {
    /// One arm is selected for every admitted runtime state.
    Static {
        /// Canonical rank of the selected arm.
        arm: usize,
    },
    /// Runtime selection among the listed canonical arm ranks.
    Residual {
        /// Candidate arms that some admitted runtime state may select.
        candidates: Box<[usize]>,
        /// Ranks of arms that are the least covering arm of some static atom,
        /// plus every candidate reachable through a dynamic lane.
        results: Box<[usize]>,
        /// Whether a dynamic argument lane makes the region open.
        dynamic: bool,
    },
}

/// Why a route application was rejected.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum RouteApplicationError {
    /// No arm admits any argument state.
    NoArm,
    /// Some static argument atom has no covering arm.
    Uncovered {
        /// Formatted uncovered atom tuple.
        atom: Box<[TypeId]>,
    },
    /// Coverage exceeded [`ROUTE_COVERAGE_ATOM_LIMIT`].
    AtomLimit,
    /// A relation query could not be decided.
    Undecided,
}

/// Applies a certified route to caller argument facts (TD-APP-PRODUCT).
///
/// `arguments` is in selector slot order. Expected result type never
/// participates (TD-RESULT-NEVER-SELECT).
pub fn apply_route(env: &mut RouteRelationEnv<'_>, route: &DeclaredRouteSet, arguments: &[RouteArgument]) -> Result<RouteApplication, RouteApplicationError> {
    #[derive(Clone, Copy, PartialEq)]
    enum Fit {
        Covers,
        Overlaps,
        Disjoint,
    }
    let arm_count = route.arms.len();
    let mut fits = vec![Fit::Covers; arm_count];
    let mut dynamic = false;
    for (arm_index, arm) in route.arms.iter().enumerate() {
        for (slot, argument) in arguments.iter().enumerate() {
            let Some(parameter) = arm.id.domain.parameters.get(slot) else { continue };
            if parameter.rest != RestMode::None {
                continue;
            }
            match *argument {
                RouteArgument::Ignored => {}
                RouteArgument::Dynamic => {
                    dynamic = true;
                    if fits[arm_index] == Fit::Covers {
                        fits[arm_index] = Fit::Overlaps;
                    }
                }
                RouteArgument::Static(ty) => {
                    if env.disjoint(ty, parameter.ty) {
                        fits[arm_index] = Fit::Disjoint;
                        break;
                    }
                    match env.subtype(ty, parameter.ty) {
                        SubOutcome::Proven => {}
                        SubOutcome::Refuted => {
                            if fits[arm_index] == Fit::Covers {
                                fits[arm_index] = Fit::Overlaps;
                            }
                        }
                        SubOutcome::Undecided => return Err(RouteApplicationError::Undecided),
                    }
                }
            }
        }
    }
    let candidates = (0..arm_count).filter(|&arm| fits[arm] != Fit::Disjoint).collect::<Vec<_>>();
    if candidates.is_empty() {
        return Err(RouteApplicationError::NoArm);
    }
    // Canonical order is a linear extension of specificity, so the first
    // covering candidate is the least covering arm. It is statically selected
    // iff every other candidate is strictly less specific than it.
    if let Some(&least) = candidates.iter().find(|&&arm| fits[arm] == Fit::Covers) {
        let mut uniform = true;
        for &other in &candidates {
            if other == least {
                continue;
            }
            match env.domain_order(&route.arms[least].id.domain, &route.arms[other].id.domain) {
                Ok(DomainOrder::LeftMoreSpecific) => {}
                Ok(_) => {
                    uniform = false;
                    break;
                }
                Err(()) => return Err(RouteApplicationError::Undecided),
            }
        }
        if uniform {
            return Ok(RouteApplication::Static { arm: least });
        }
    }

    // Coverage over static atoms (TD-COVER): every atom tuple needs a covering
    // arm; its least covering arm contributes the caller-visible result.
    let mut slot_atoms = Vec::with_capacity(arguments.len());
    let mut total = 1usize;
    for argument in arguments {
        let atoms = match *argument {
            RouteArgument::Static(ty) => env.atoms(ty),
            RouteArgument::Dynamic | RouteArgument::Ignored => Vec::new(),
        };
        if !atoms.is_empty() {
            total = total.saturating_mul(atoms.len());
        }
        slot_atoms.push(atoms);
    }
    if total > ROUTE_COVERAGE_ATOM_LIMIT {
        return Err(RouteApplicationError::AtomLimit);
    }
    let mut results = Vec::<usize>::new();
    let mut cursor = vec![0usize; arguments.len()];
    loop {
        let atom = slot_atoms
            .iter()
            .zip(cursor.iter())
            .map(|(atoms, &index)| atoms.get(index).copied())
            .collect::<Vec<_>>();
        let mut covering = None;
        'arms: for &arm in &candidates {
            for (slot, atom_ty) in atom.iter().enumerate() {
                let Some(atom_ty) = atom_ty else { continue };
                let Some(parameter) = route.arms[arm].id.domain.parameters.get(slot) else {
                    continue;
                };
                if parameter.rest != RestMode::None {
                    continue;
                }
                match env.subtype(*atom_ty, parameter.ty) {
                    SubOutcome::Proven => {}
                    SubOutcome::Refuted => continue 'arms,
                    SubOutcome::Undecided => return Err(RouteApplicationError::Undecided),
                }
            }
            covering = Some(arm);
            break;
        }
        match covering {
            Some(arm) if !dynamic => {
                if !results.contains(&arm) {
                    results.push(arm);
                }
            }
            Some(_) => {}
            None if dynamic => {}
            None => {
                return Err(RouteApplicationError::Uncovered {
                    atom: atom.into_iter().flatten().collect::<Vec<_>>().into_boxed_slice(),
                });
            }
        }
        // Advance the mixed-radix cursor over non-empty atom lists.
        let mut slot = 0;
        loop {
            if slot == cursor.len() {
                let results = if dynamic { candidates.clone() } else { results };
                let mut results = results;
                results.sort_unstable();
                return Ok(RouteApplication::Residual {
                    candidates: candidates.into_boxed_slice(),
                    results: results.into_boxed_slice(),
                    dynamic,
                });
            }
            if slot_atoms[slot].is_empty() {
                slot += 1;
                continue;
            }
            cursor[slot] += 1;
            if cursor[slot] < slot_atoms[slot].len() {
                break;
            }
            cursor[slot] = 0;
            slot += 1;
        }
    }
}

/// Human-readable spelling of a route formation error for diagnostics.
pub fn describe_formation_error(store: &TypeStore, entry: &DispatchEntryId, candidates: &[RouteCandidate], error: &RouteFormationError) -> String {
    let selector = entry.selector.encode();
    let domain = |index: usize| -> String {
        candidates
            .get(index)
            .map(|candidate| {
                candidate
                    .signature
                    .parameters
                    .iter()
                    .map(|parameter| parameter.ty.ty().map_or_else(|| "?".to_owned(), |ty| store.format_type(ty)))
                    .collect::<Vec<_>>()
                    .join(", ")
            })
            .unwrap_or_default()
    };
    match error {
        RouteFormationError::ZeroSlot => format!("selector `{selector}` has no argument slots and cannot have several typed arms"),
        RouteFormationError::IneligibleKind => format!("member kind of `{selector}` cannot have several typed arms"),
        RouteFormationError::GenericBinder => format!("typed arms of `{selector}` must share one non-generic binder"),
        RouteFormationError::RestMismatch => format!("typed arms of `{selector}` must have identical rest and label layout"),
        RouteFormationError::FinalityMismatch => format!("`final` must apply to every typed arm of `{selector}` or to none"),
        RouteFormationError::ProtectedInheritedArm { parent_rank } => {
            format!("typed route `{selector}` cannot extend or replace the protected superclass selector (arm {parent_rank})")
        }
        RouteFormationError::Intrinsic => format!("intrinsic selector `{selector}` cannot have several typed arms"),
        RouteFormationError::MissingResult => format!("every typed arm of `{selector}` requires a declared result type"),
        RouteFormationError::IncompleteSlot => format!("a typed arm of `{selector}` has a parameter without a completed type"),
        RouteFormationError::Duplicate { first, second } => format!(
            "duplicate typed arm `{selector}` with domain ({}); first declared as ({})",
            domain(*second),
            domain(*first)
        ),
        RouteFormationError::Untestable { arm, slot } => format!(
            "typed arm `{selector}` ({}) discriminates on slot {} whose type has no sound runtime test",
            domain(*arm),
            slot + 1
        ),
        RouteFormationError::MissingMeet { left, right } => format!(
            "typed arms `{selector}` ({}) and ({}) overlap without order; declare an explicit arm for their meet",
            domain(*left),
            domain(*right)
        ),
        RouteFormationError::NonMonotoneResult { specific, general } => format!(
            "typed arm `{selector}` ({}) is more specific than ({}) but its result is not a subtype of that arm's result",
            domain(*specific),
            domain(*general)
        ),
        RouteFormationError::Undecided { left, right } => format!(
            "typed arms `{selector}` ({}) and ({}) could not be related within the relation budget",
            domain(*left),
            domain(*right)
        ),
        RouteFormationError::TooManyArms => format!("selector `{selector}` exceeds {ROUTE_ARM_LIMIT} typed arms"),
    }
}

impl RouteFormationError {
    /// Diagnostic code reporting this violation.
    pub fn diagnostic_code(&self) -> crate::diagnostic::DiagnosticCode {
        use crate::diagnostic::DiagnosticCode;
        match self {
            Self::Duplicate { .. } => DiagnosticCode::RouteDuplicateArm,
            Self::MissingMeet { .. } | Self::Undecided { .. } => DiagnosticCode::RouteIncoherent,
            Self::NonMonotoneResult { .. } => DiagnosticCode::RouteNonMonotoneResult,
            Self::Untestable { .. } => DiagnosticCode::RouteUntestable,
            Self::ZeroSlot
            | Self::IneligibleKind
            | Self::GenericBinder
            | Self::RestMismatch
            | Self::FinalityMismatch
            | Self::ProtectedInheritedArm { .. }
            | Self::Intrinsic
            | Self::MissingResult
            | Self::IncompleteSlot
            | Self::TooManyArms => DiagnosticCode::RouteMalformed,
        }
    }

    /// Candidate whose declaration best locates this violation.
    pub fn primary_candidate(&self) -> usize {
        match self {
            Self::Duplicate { second, .. } => *second,
            Self::Untestable { arm, .. } => *arm,
            Self::MissingMeet { right, .. } | Self::Undecided { right, .. } => *right,
            Self::NonMonotoneResult { specific, .. } => *specific,
            _ => 1,
        }
    }
}

#[cfg(test)]
mod rest_domain_identity_tests {
    use super::*;
    use crate::types::relation::MapTypeHierarchy;

    #[test]
    fn route_order_never_skips_distinct_rest_value_roles() {
        let mut store = TypeStore::new();
        let any = store.any();
        let pack = store.pack(Box::new([])).unwrap();
        let domain = |role, ty| RouteDomainId {
            binder: RouteBinder::EMPTY,
            parameters: Box::new([RouteSlot {
                label: None,
                rest: RestMode::Complete,
                ty,
                rest_value: role,
            }]),
        };
        let element = domain(Some(RestValueKindRef::Element), pack);
        let lane = domain(Some(RestValueKindRef::Lane), pack);
        let legacy = domain(None, pack);
        let unconstrained = domain(Some(RestValueKindRef::Unconstrained), any);
        let hierarchy = MapTypeHierarchy::default();
        let mut env = RouteRelationEnv {
            store: &mut store,
            hierarchy: &hierarchy,
        };
        assert_ne!(element, lane);
        assert_eq!(env.domain_order(&element, &element), Ok(DomainOrder::Equivalent));
        assert_eq!(env.domain_order(&lane, &lane), Ok(DomainOrder::Equivalent));
        assert_eq!(env.domain_order(&element, &lane), Err(()));
        assert_eq!(env.domain_order(&legacy, &legacy), Err(()));
        assert_eq!(env.domain_order(&lane, &unconstrained), Err(()));
    }
}

#[cfg(test)]
mod relation_authority_tests {
    use super::*;
    use crate::types::outcome::{BlockReason, BudgetKind, BudgetReport, DynamicBoundaryObligation, RelationFailure};

    #[test]
    fn route_subtype_requires_definitive_negative_authority() {
        let mut store = TypeStore::new();
        let actual = store.unit();
        let expected = store.never();
        assert_eq!(classify_route_subtype(RelationOutcome::proven(())), Ok(SubOutcome::Proven));
        assert_eq!(classify_route_subtype(RelationOutcome::Refuted(RelationFailure::TypeMismatch { actual, expected })), Ok(SubOutcome::Refuted));
        for outcome in [
            RelationOutcome::Refuted(RelationFailure::DepthExceeded),
            RelationOutcome::Refuted(RelationFailure::Custom("opaque".into())),
            RelationOutcome::DynamicBoundary(DynamicBoundaryObligation { reason: "runtime".into() }),
            RelationOutcome::Blocked(BlockReason::RecursiveFixpoint),
        ] {
            assert_eq!(classify_route_subtype(outcome), Ok(SubOutcome::Undecided));
        }
        for outcome in [
            RelationOutcome::Cancelled,
            RelationOutcome::BudgetExceeded(BudgetReport::new(BudgetKind::Steps, 1, 2)),
            RelationOutcome::Blocked(BlockReason::BudgetExceeded(BudgetReport::new(BudgetKind::Steps, 1, 2))),
            RelationOutcome::InternalFailure("internal".into()),
        ] {
            assert_eq!(classify_route_subtype(outcome), Err(()));
        }
    }

    #[test]
    fn route_product_order_does_not_hide_later_refutation() {
        use crate::identity::ModuleId;
        use crate::traits::{AssociatedTypeRequirementId, TraitRef};
        use crate::types::relation::MapTypeHierarchy;
        let mut store = TypeStore::new();
        let decl = |name: &str| DeclarationId::new(ModuleId::universe_root(), name.into());
        let left = store.nominal(decl("Left"));
        let right = store.nominal(decl("Right"));
        let shared = store.nominal(decl("Shared"));
        let left_union = store.union(&[left, shared]);
        let right_union = store.union(&[right, shared]);
        let owner = decl("ProjectionOwner");
        let open = store.associated_projection(left, TraitRef::new(owner.clone(), vec![]), AssociatedTypeRequirementId::new(owner, 0));
        let hierarchy = MapTypeHierarchy::new();
        let mut env = RouteRelationEnv { store: &mut store, hierarchy: &hierarchy };
        assert_eq!(env.subtype(open, left), SubOutcome::Undecided);
        let domain = |types: &[TypeId]| RouteDomainId {
            binder: RouteBinder::EMPTY,
            parameters: types.iter().map(|&ty| RouteSlot { label: None, rest: RestMode::None, ty, rest_value: None }).collect::<Vec<_>>().into_boxed_slice(),
        };
        // These unions overlap at Shared but neither contains the other.
        // The final pair refutes both ordering directions, independently
        // of the unresolved first slot.
        let a = domain(&[open, left_union]);
        let b = domain(&[left, right_union]);
        assert!(!env.disjoint(left_union, right_union));
        assert_eq!(env.subtype(left_union, right_union), SubOutcome::Refuted);
        assert_eq!(env.subtype(right_union, left_union), SubOutcome::Refuted);
        assert_eq!(env.domain_order(&a, &b), Ok(DomainOrder::Unordered));
        assert_eq!(env.domain_order(&b, &a), Ok(DomainOrder::Unordered));
        assert_eq!(env.domain_order(&domain(&[open]), &domain(&[left])), Err(()));
    }
}
