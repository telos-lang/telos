//! Shared route-resolution kernel (DSP-ROUTE-KERNEL).
//!
//! One semantic authority picks the arm of a typed route set. Ordinary sends,
//! proxy stubs, reflective `DynamicRoute.resolve` and equivalent tooling queries
//! project it; none of them may keep an independent arm loop
//! (DSP-REFLECTION-NO-SIGNATURE-LOOP).
//!
//! # Layers
//!
//! The kernel has two layers so that runtime and semantic consumers cannot
//! disagree about *which* arm wins even though they test admission differently.
//!
//! 1. **Selection core** ([`select_least_arm`]): the arm-choice algorithm over
//!    an abstract admission oracle. Arms are in canonical order, a linear
//!    extension of specificity; coherence guarantees a unique least admitting
//!    arm, so the first arm that admits every discriminating slot *is* the least
//!    arm. A miss reports the *frontier*: the first slot at which the arms that
//!    survived every earlier slot stop admitting. The core is allocation-free on
//!    a hit. The VM adapts runtime class-ancestry predicates to this core; it
//!    needs no [`TypeStore`](crate::types::store::TypeStore).
//! 2. **Typed resolution** ([`select_route_arm`], [`resolve_dynamic_route`]):
//!    exact argument [`TypeId`]s against a [`DeclaredRouteSet`], with the route's
//!    generic arguments `G` either supplied (fixed-`G`) or inferred once
//!    (Dynamic-`G`). This layer is pure: it builds no `Message`, performs no
//!    dNU and invokes nothing, so reflection can share dispatch semantics
//!    without pretending to be a send.
//!
//! # Phases
//!
//! The result types keep the failure phases distinct and never collapse them
//! into one "not found" (DSP-FAILURE-PHASES, DSP-NO-ARM-NOT-MISS):
//!
//! ```text
//! selector/declaration absent      -> before the kernel (not representable here)
//! invalid supplied fixed G         -> GenericInstantiationFailure
//! Dynamic G cannot be inferred     -> GenericInferenceFailure
//! G established, no arm admits     -> NoAdmittingArm(RouteMismatch)
//! arm chosen                       -> Selected
//! ```
//!
//! Selected-result checking against the caller's contract stays at the send
//! boundary (DSP-RESULT-EXPECTS) and is deliberately outside the kernel.
//!
//! # Boundary
//!
//! The kernel receives an already-resolved exact-selector route instantiation.
//! Exact-before-rest declaration lookup, access checking, conditional-arm
//! filtering and handler invocation all happen outside it. Every call is
//! evaluated against the single world snapshot the caller captured; the kernel
//! never fetches a "latest" world.
//!
//! # Generic phase
//!
//! Dynamic inference follows DSP-DYNAMIC-GENERIC-INFER: observe each parameter
//! through matching outer constructors of every arm template, aggregate across
//! the whole set (order independent), take the unique observation or else the
//! declared bound (`Any` when unbounded, `any Tr` for a trait bound), validate
//! the bounds once, and fix `G`. Arm selection then runs on the instantiated
//! arms and never retries a different `G` (DSP-DYNAMIC-G-ONCE).

use std::collections::HashMap;
use std::sync::Arc;

use telos_ast::ast::RestMode;
use telos_common::selector::Selector;

use crate::identity::DispatchEntryId;
use crate::routes::{DeclaredRouteSet, ROUTE_ARM_LIMIT, RouteArm, RouteArmId, RouteRelationEnv, SubOutcome};
use crate::traits::TraitRef;
use crate::types::id::TypeId;
use crate::types::parameter::{GenericConstraint, GenericSignature, TypeTerm};
use crate::types::store::{AnonymousTupleRemainder, StaticArgument, TypeData};
use crate::types::substitution::{TypeSubstitution, TypeSubstitutionError};

// ---------------------------------------------------------------------------
// Selection core
// ---------------------------------------------------------------------------

/// Verdict of one arm on one discriminating slot.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Admission {
    /// The arm admits the argument at this slot.
    Admits,
    /// The arm provably rejects the argument at this slot.
    Rejects,
    /// The relation could not be decided; selection stops without a verdict.
    Undecided,
}

/// Admission oracle consulted by [`select_least_arm`].
///
/// Implementations close over the actual arguments, the instantiated route and
/// any world context. The core only asks about discriminating slots.
pub trait ArmAdmission {
    /// Whether the arm at canonical `rank` admits the argument at `slot`.
    fn admits(&mut self, rank: u16, slot: u16) -> Admission;
}

impl<F: FnMut(u16, u16) -> Admission> ArmAdmission for F {
    fn admits(&mut self, rank: u16, slot: u16) -> Admission {
        self(rank, slot)
    }
}

/// First slot at which the arms viable so far stop admitting the call.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct FrontierMiss {
    /// Selector slot that emptied the viable set.
    pub slot: u16,
    /// Canonical ranks of the arms that admitted every preceding slot, ascending.
    pub viable_ranks: Vec<u16>,
}

/// A route whose shape the core cannot select over.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum RouteShapeError {
    /// The route has no arms.
    NoArms,
    /// The route exceeds [`ROUTE_ARM_LIMIT`].
    TooManyArms {
        /// Number of arms supplied.
        count: usize,
    },
}

/// Outcome of [`select_least_arm`].
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum LeastArm {
    /// Canonical rank of the least admitting arm.
    Selected(u16),
    /// No arm admits the call; the frontier explains where selection stopped.
    Miss(FrontierMiss),
    /// The oracle could not decide `rank` at `slot`.
    Undecided {
        /// Arm whose admission was undecided.
        rank: u16,
        /// Slot at which it was undecided.
        slot: u16,
    },
    /// The route shape is not selectable.
    Invalid(RouteShapeError),
}

const RANK_WORDS: usize = ROUTE_ARM_LIMIT.div_ceil(64);

/// Fixed-capacity set of canonical arm ranks; keeps selection allocation-free.
#[derive(Clone, Copy)]
struct RankSet([u64; RANK_WORDS]);

impl RankSet {
    fn full(count: usize) -> Self {
        let mut words = [0u64; RANK_WORDS];
        for rank in 0..count {
            words[rank / 64] |= 1 << (rank % 64);
        }
        Self(words)
    }

    fn contains(&self, rank: usize) -> bool {
        self.0[rank / 64] & (1 << (rank % 64)) != 0
    }

    fn remove(&mut self, rank: usize) {
        self.0[rank / 64] &= !(1 << (rank % 64));
    }

    fn is_empty(&self) -> bool {
        self.0.iter().all(|word| *word == 0)
    }

    fn first(&self) -> Option<u16> {
        self.0
            .iter()
            .enumerate()
            .find(|(_, word)| **word != 0)
            .map(|(index, word)| (index * 64) as u16 + word.trailing_zeros() as u16)
    }

    fn ranks(&self, count: usize) -> Vec<u16> {
        (0..count).filter(|rank| self.contains(*rank)).map(|rank| rank as u16).collect()
    }
}

/// Selects the least admitting arm of a canonically ordered route.
///
/// `discriminating_slots` lists, in ascending order and without repeats, the
/// slots whose types differ between arms; nondiscriminating slots are never
/// tested. Slots are narrowed one at a time so the first slot that empties the
/// viable set is reported as the miss frontier. Because canonical order is a
/// linear extension of specificity and coherence makes the least admitting arm
/// unique, the lowest surviving rank is the semantic selection.
///
/// A hit allocates nothing; a miss allocates only the frontier's rank list.
pub fn select_least_arm(arm_count: usize, discriminating_slots: &[u16], oracle: &mut impl ArmAdmission) -> LeastArm {
    if arm_count == 0 {
        return LeastArm::Invalid(RouteShapeError::NoArms);
    }
    if arm_count > ROUTE_ARM_LIMIT {
        return LeastArm::Invalid(RouteShapeError::TooManyArms { count: arm_count });
    }
    debug_assert!(
        discriminating_slots.windows(2).all(|pair| pair[0] < pair[1]),
        "discriminating slots must be strictly ascending"
    );
    let mut viable = RankSet::full(arm_count);
    for &slot in discriminating_slots {
        let before = viable;
        for rank in 0..arm_count {
            if !viable.contains(rank) {
                continue;
            }
            match oracle.admits(rank as u16, slot) {
                Admission::Admits => {}
                Admission::Rejects => viable.remove(rank),
                Admission::Undecided => return LeastArm::Undecided { rank: rank as u16, slot },
            }
        }
        if viable.is_empty() {
            return LeastArm::Miss(FrontierMiss {
                slot,
                viable_ranks: before.ranks(arm_count),
            });
        }
    }
    match viable.first() {
        Some(rank) => LeastArm::Selected(rank),
        None => LeastArm::Invalid(RouteShapeError::NoArms),
    }
}

// ---------------------------------------------------------------------------
// Typed resolution: inputs
// ---------------------------------------------------------------------------

/// Effective route instantiation handed to the kernel.
///
/// The route is already resolved to the exact selector: exact-versus-rest
/// declaration selection and conditional filtering happened earlier.
#[derive(Clone, Copy)]
pub struct RouteInstantiation<'a> {
    /// Canonical route set; arms are in canonical order.
    pub route: &'a DeclaredRouteSet,
    /// Exact selector the route was specialized to. For a rest-backed
    /// declaration this is the requested selector, not the declared pattern.
    pub exact_selector: &'a Selector,
    /// The route's shared generic binder, or `None` for a monomorphic route.
    ///
    /// Arm parameter templates mention exactly these parameters
    /// (ROUTE-GENERIC-UNIFORM); alpha-normalization is the formation layer's job.
    pub generics: Option<&'a GenericSignature>,
}

/// Trait-bound authority consulted for generic bounds the kernel cannot decide
/// from the type relations alone.
pub trait RouteTraitAuthority {
    /// Whether `subject` conforms to `bound`; `None` when it cannot be decided.
    fn conforms(&mut self, env: &mut RouteRelationEnv<'_>, subject: TypeId, bound: &TraitRef) -> Option<bool>;

    /// The existential type `any Tr` for `bound` (GEN-INFER-ANY), when dispatchable.
    fn existential(&mut self, env: &mut RouteRelationEnv<'_>, bound: &TraitRef) -> Option<TypeId>;
}

/// Authority with no trait knowledge: every trait bound is undecidable.
#[derive(Clone, Copy, Debug, Default)]
pub struct NoTraitAuthority;

impl RouteTraitAuthority for NoTraitAuthority {
    fn conforms(&mut self, _env: &mut RouteRelationEnv<'_>, _subject: TypeId, _bound: &TraitRef) -> Option<bool> {
        None
    }

    fn existential(&mut self, _env: &mut RouteRelationEnv<'_>, _bound: &TraitRef) -> Option<TypeId> {
        None
    }
}

// ---------------------------------------------------------------------------
// Typed resolution: outputs
// ---------------------------------------------------------------------------

/// Stable declaration identity plus exact selector specialization.
///
/// The declared arm id stays finite for rest declarations; every resolved exact
/// selector still has its own semantic arm key. Fixed `G` is carried separately.
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub struct ResolvedRouteArmKey {
    /// Declaration-level arm identity (`DeclaredRouteArmId`).
    pub declared: RouteArmId,
    /// Exact selector the arm was specialized to.
    pub selector: Selector,
}

/// The arm chosen by the kernel.
#[derive(Clone, Debug)]
pub struct SelectedRouteArm {
    /// Canonical rank of the arm in the route; maps directly to the captured
    /// implementation binding without a second signature search.
    pub rank: u16,
    /// Resolved semantic arm key.
    pub key: ResolvedRouteArmKey,
    /// The selected arm record.
    pub arm: Arc<RouteArm>,
}

/// Structured evidence for a route that no arm admits.
///
/// Carries ids and types only; rendering is the consumer's business.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct RouteMismatch {
    /// Dispatch entry of the route, for provenance.
    pub entry: DispatchEntryId,
    /// Exact selector the route was specialized to.
    pub selector: Selector,
    /// Fixed (or inferred) route generic arguments, empty for monomorphic routes.
    pub generics: Box<[TypeId]>,
    /// Exact argument types in selector slot order.
    pub arguments: Box<[TypeId]>,
    /// First discriminating slot at which the viable arms stopped admitting.
    pub slot: u16,
    /// The exact argument type at that slot.
    pub actual: TypeId,
    /// Canonical ranks of the arms that admitted every earlier slot.
    pub viable_ranks: Box<[u16]>,
    /// Instantiated slot domains of the viable arms, distinct, in canonical
    /// arm order: the admitted domain the argument failed to satisfy.
    pub expected: Box<[TypeId]>,
}

/// Why supplied generic arguments could not instantiate the route.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum GenericInstantiationFailure {
    /// Wrong number of generic arguments.
    Arity {
        /// Binder arity of the route.
        expected: usize,
        /// Number of arguments supplied.
        actual: usize,
    },
    /// An argument's kind differs from its parameter's kind.
    KindMismatch {
        /// Parameter position.
        index: usize,
    },
    /// Substituting the arguments into the route failed.
    Substitution(TypeSubstitutionError),
    /// A declared bound is provably violated.
    BoundViolated {
        /// Index into the binder's constraint list.
        constraint: usize,
    },
    /// A declared bound could not be decided.
    BoundUndecided {
        /// Index into the binder's constraint list.
        constraint: usize,
    },
    /// A constraint mentions a term the kernel cannot instantiate (`Self`, inference variable).
    UnsupportedConstraint {
        /// Index into the binder's constraint list.
        constraint: usize,
    },
}

/// Why Dynamic generic inference could not fix `G`.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum GenericInferenceFailure {
    /// A parameter has no unique observation and its bound cannot stand in for it.
    UnresolvableBound {
        /// Parameter position.
        index: usize,
    },
    /// The inferred arguments violate or cannot satisfy the uniform bounds.
    Instantiation(GenericInstantiationFailure),
}

/// Result of fixed-`G` route resolution.
#[derive(Clone, Debug)]
pub enum FixedRouteResolution {
    /// An arm was selected.
    Selected(SelectedRouteArm),
    /// The supplied `G` could not instantiate the route; no arm was tested.
    GenericInstantiationFailure(GenericInstantiationFailure),
    /// `G` is valid but no arm admits the arguments.
    NoAdmittingArm(RouteMismatch),
}

/// Result of Dynamic-`G` route resolution.
#[derive(Clone, Debug)]
pub enum DynamicRouteSelection {
    /// `G` was inferred once and an arm was selected under it.
    Selected {
        /// The inferred route generic arguments.
        generics: Box<[TypeId]>,
        /// The selected arm.
        arm: SelectedRouteArm,
    },
    /// `G` could not be inferred; no arm was tested.
    GenericInferenceFailure(GenericInferenceFailure),
    /// `G` was inferred but no arm admits the arguments. The mismatch carries `G`.
    NoAdmittingArm(RouteMismatch),
}

/// Kernel invocation that cannot produce a semantic verdict.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum RouteKernelError {
    /// The route shape is not selectable.
    Shape(RouteShapeError),
    /// The argument list does not match the route's slot count.
    ArgumentCount {
        /// Slots in the route's parameter pack.
        expected: usize,
        /// Argument types supplied.
        actual: usize,
    },
    /// A relation query could not be decided within budget.
    Undecided {
        /// Arm whose admission was undecided.
        rank: u16,
        /// Slot at which it was undecided.
        slot: u16,
    },
    /// The route's generic binder is inconsistent with its arms.
    MalformedGenerics,
}

// ---------------------------------------------------------------------------
// Typed resolution: generics
// ---------------------------------------------------------------------------

fn substitution_for(generics: &GenericSignature, arguments: &[TypeId]) -> TypeSubstitution {
    let bindings = generics.parameters.iter().copied().zip(arguments.iter().copied()).collect::<HashMap<_, _>>();
    TypeSubstitution::from_bindings(bindings)
}

fn substitute_term(env: &mut RouteRelationEnv<'_>, substitution: &TypeSubstitution, term: &TypeTerm) -> Option<Result<TypeId, TypeSubstitutionError>> {
    match term {
        TypeTerm::Canonical(ty) => Some(substitution.try_apply(env.store, *ty)),
        TypeTerm::SelfType(_) | TypeTerm::Infer(_) => None,
    }
}

fn sub_to_option(outcome: SubOutcome) -> Option<bool> {
    match outcome {
        SubOutcome::Proven => Some(true),
        SubOutcome::Refuted => Some(false),
        SubOutcome::Undecided => None,
    }
}

// ---------------------------------------------------------------------------
// Generic phase: representation-independent core (DYN-G-SHARED-KERNEL)
// ---------------------------------------------------------------------------

/// Structural view of one type term, exactly as far as Dynamic-`G`
/// observation and validation need it.
///
/// The inference algorithm (observe, aggregate, bound fallback, validate once)
/// is written once over this view. The semantic checker projects its
/// [`TypeStore`](crate::types::store::TypeStore) through it, and the VM projects
/// runtime type handles through it, so a Dynamic send, `MethodTable.resolveDynamic`
/// and every reflective query run the same algorithm whatever type
/// representation they hold (DSP-DYNAMIC-INFER-SHARED). Adapters only translate
/// representations; they never decide observations or fallbacks themselves.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum GenericShape<T, C, K> {
    /// The parameter of the route binder at this binder position.
    Parameter(usize),
    /// An applied constructor; non-term static arguments are `None` and never observe.
    Applied {
        /// Canonical constructor identity of the application's origin.
        constructor: C,
        /// Static arguments in declaration order.
        arguments: Vec<Option<T>>,
    },
    /// A tuple whose labels and remainder shape form `key`, with element types in order.
    Tuple {
        /// Exact label/remainder shape; tuples observe only through equal keys.
        key: K,
        /// Element types in order.
        elements: Vec<T>,
    },
    /// Any other form; it observes nothing.
    Opaque,
}

/// One declared bound of a binder parameter, as seen by the bound fallback.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum GenericParameterBound<T, R> {
    /// `T <: upper`.
    Upper(T),
    /// `T |= trait_ref`.
    Trait(R),
}

/// Representation adapter for the shared Dynamic-`G` kernel.
///
/// Every query is answered exactly by the adapter's own authority. A relation
/// the adapter cannot decide is `None`; the core turns that into an explicit
/// failure and never guesses (DSP-DYNAMIC-ENTRY-CHECKED).
pub trait GenericAlgebra {
    /// A closed or template type term.
    type Type: Copy + Eq;
    /// Canonical constructor identity of an applied type.
    type Constructor: Eq;
    /// Exact tuple shape (labels and remainders).
    type TupleKey: Eq;
    /// A trait reference carried by a conformance bound.
    type TraitRef;

    /// Binder arity, or `None` for a monomorphic route.
    fn binder_arity(&self) -> Option<usize>;

    /// Structural view of `ty`. Binder parameters are reported by position.
    fn shape(&mut self, ty: Self::Type) -> GenericShape<Self::Type, Self::Constructor, Self::TupleKey>;

    /// Whether two observed types are the same canonical type.
    fn same_type(&mut self, left: Self::Type, right: Self::Type) -> bool;

    /// Declared bounds whose subject is exactly the parameter at `index`.
    ///
    /// `Err(())` when a bound exists in a form the adapter cannot express;
    /// the parameter then has no fallback.
    #[allow(clippy::result_unit_err)]
    fn parameter_bounds(&mut self, index: usize) -> Result<Vec<GenericParameterBound<Self::Type, Self::TraitRef>>, ()>;

    /// Whether `ty` still mentions any type parameter.
    fn contains_parameters(&mut self, ty: Self::Type) -> bool;

    /// Whether any argument of `trait_ref` still mentions a type parameter.
    fn trait_contains_parameters(&mut self, trait_ref: &Self::TraitRef) -> bool;

    /// The existential `any Tr` for `trait_ref` (GEN-INFER-ANY), when dispatchable.
    fn existential(&mut self, trait_ref: &Self::TraitRef) -> Option<Self::Type>;

    /// The top type `Any`.
    fn any(&mut self) -> Self::Type;

    /// Whether `argument` has the kind of the parameter at `index`.
    fn kind_matches(&mut self, index: usize, argument: Self::Type) -> bool;

    /// Number of constraints in the binder.
    fn constraint_count(&self) -> usize;

    /// Decides the constraint at `index` with `arguments` substituted for the binder.
    fn check_constraint(&mut self, index: usize, arguments: &[Self::Type]) -> Result<Option<bool>, GenericInstantiationFailure>;
}

/// Validates fixed generic arguments against a binder: arity, kinds, then every
/// declared bound with `G` substituted. Shared by fixed-`G` resolution and by
/// the one-shot validation of an inferred `G`.
pub fn validate_generic_arguments<A: GenericAlgebra>(algebra: &mut A, arguments: &[A::Type]) -> Result<(), GenericInstantiationFailure> {
    let Some(arity) = algebra.binder_arity() else {
        return if arguments.is_empty() {
            Ok(())
        } else {
            Err(GenericInstantiationFailure::Arity {
                expected: 0,
                actual: arguments.len(),
            })
        };
    };
    if arity != arguments.len() {
        return Err(GenericInstantiationFailure::Arity {
            expected: arity,
            actual: arguments.len(),
        });
    }
    for (index, argument) in arguments.iter().enumerate() {
        if !algebra.kind_matches(index, *argument) {
            return Err(GenericInstantiationFailure::KindMismatch { index });
        }
    }
    for constraint in 0..algebra.constraint_count() {
        match algebra.check_constraint(constraint, arguments)? {
            Some(true) => {}
            Some(false) => return Err(GenericInstantiationFailure::BoundViolated { constraint }),
            None => return Err(GenericInstantiationFailure::BoundUndecided { constraint }),
        }
    }
    Ok(())
}

/// Structural observation of the binder's parameters through matching outer
/// constructors (DYN-G-OBSERVE). A bare parameter observes the whole argument
/// type; `List<T>` against `List<Int>` observes `T = Int`; `Set<T>` against
/// `List<Int>` observes nothing.
fn observe_generic<A: GenericAlgebra>(algebra: &mut A, template: A::Type, actual: A::Type, observations: &mut [Vec<A::Type>]) {
    match algebra.shape(template) {
        GenericShape::Parameter(index) => {
            let Some(observed) = observations.get(index) else {
                return;
            };
            let mut known = false;
            for existing in observed.clone() {
                if algebra.same_type(existing, actual) {
                    known = true;
                    break;
                }
            }
            if !known {
                observations[index].push(actual);
            }
        }
        GenericShape::Applied { constructor, arguments } => {
            if let GenericShape::Applied {
                constructor: actual_constructor,
                arguments: actual_arguments,
            } = algebra.shape(actual)
                && constructor == actual_constructor
                && arguments.len() == actual_arguments.len()
            {
                for (template_argument, actual_argument) in arguments.into_iter().zip(actual_arguments) {
                    if let (Some(template_term), Some(actual_term)) = (template_argument, actual_argument) {
                        observe_generic(algebra, template_term, actual_term, observations);
                    }
                }
            }
        }
        GenericShape::Tuple { key, elements } => {
            if let GenericShape::Tuple {
                key: actual_key,
                elements: actual_elements,
            } = algebra.shape(actual)
                && key == actual_key
                && elements.len() == actual_elements.len()
            {
                for (template_element, actual_element) in elements.into_iter().zip(actual_elements) {
                    observe_generic(algebra, template_element, actual_element, observations);
                }
            }
        }
        GenericShape::Opaque => {}
    }
}

/// Type standing in for a parameter that has no unique observation: its declared
/// bound, `Any` when unbounded, `any Tr` for a trait bound. Never a union.
fn generic_bound_fallback<A: GenericAlgebra>(algebra: &mut A, index: usize) -> Result<A::Type, GenericInferenceFailure> {
    let failure = GenericInferenceFailure::UnresolvableBound { index };
    let bounds = algebra.parameter_bounds(index).map_err(|()| failure.clone())?;
    let mut bounds = bounds.into_iter();
    match (bounds.next(), bounds.next()) {
        (None, _) => Ok(algebra.any()),
        (Some(GenericParameterBound::Upper(upper)), None) => {
            if algebra.contains_parameters(upper) {
                Err(failure)
            } else {
                Ok(upper)
            }
        }
        (Some(GenericParameterBound::Trait(trait_ref)), None) => {
            if algebra.trait_contains_parameters(&trait_ref) {
                return Err(failure);
            }
            algebra.existential(&trait_ref).ok_or(failure)
        }
        _ => Err(failure),
    }
}

/// Fixes one `G` from `(template, actual)` slot observations (DSP-DYNAMIC-GENERIC-INFER).
///
/// `observations` lists, for every surviving arm, each non-rest slot's
/// uninstantiated parameter template paired with the exact argument type.
/// Observations aggregate across the whole set, so source and canonical order
/// cannot change the result (DYN-G-ORDER-INDEPENDENT). One distinct observation
/// is the argument; none or conflicting observations use the parameter's bound.
/// The uniform bounds are validated once and a failure is final: no other `G`
/// is tried (DYN-G-NO-BACKTRACK).
pub fn infer_generic_arguments<A: GenericAlgebra>(
    algebra: &mut A,
    observations: impl IntoIterator<Item = (A::Type, A::Type)>,
) -> Result<Box<[A::Type]>, GenericInferenceFailure> {
    let Some(arity) = algebra.binder_arity() else {
        return Ok(Box::default());
    };
    let mut observed = vec![Vec::<A::Type>::new(); arity];
    for (template, actual) in observations {
        observe_generic(algebra, template, actual, &mut observed);
    }
    let mut inferred = Vec::with_capacity(arity);
    for (index, candidates) in observed.iter().enumerate() {
        match candidates.as_slice() {
            [only] => inferred.push(*only),
            _ => inferred.push(generic_bound_fallback(algebra, index)?),
        }
    }
    validate_generic_arguments(algebra, &inferred).map_err(GenericInferenceFailure::Instantiation)?;
    Ok(inferred.into_boxed_slice())
}

// ---------------------------------------------------------------------------
// Generic phase: semantic TypeStore adapter
// ---------------------------------------------------------------------------

/// Exact tuple shape key of a semantic tuple type.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct StoreTupleKey {
    labels: Vec<Option<Box<str>>>,
    positional_remainder: AnonymousTupleRemainder,
    labeled_remainder: AnonymousTupleRemainder,
}

/// [`GenericAlgebra`] over the semantic [`TypeStore`](crate::types::store::TypeStore).
struct StoreAlgebra<'e, 'r, 't> {
    env: &'e mut RouteRelationEnv<'r>,
    traits: &'t mut dyn RouteTraitAuthority,
    generics: Option<&'e GenericSignature>,
}

impl GenericAlgebra for StoreAlgebra<'_, '_, '_> {
    type Type = TypeId;
    type Constructor = TypeId;
    type TupleKey = StoreTupleKey;
    type TraitRef = TraitRef;

    fn binder_arity(&self) -> Option<usize> {
        self.generics.map(|generics| generics.parameters.len())
    }

    fn shape(&mut self, ty: TypeId) -> GenericShape<TypeId, TypeId, StoreTupleKey> {
        match self.env.store.get(ty) {
            TypeData::Parameter(parameter) => match self
                .generics
                .and_then(|generics| generics.parameters.iter().position(|candidate| candidate == parameter))
            {
                Some(index) => GenericShape::Parameter(index),
                None => GenericShape::Opaque,
            },
            TypeData::Applied { origin, arguments } => GenericShape::Applied {
                constructor: *origin,
                arguments: arguments
                    .iter()
                    .map(|argument| match argument {
                        StaticArgument::Term(term) => Some(*term),
                        _ => None,
                    })
                    .collect(),
            },
            TypeData::Tuple(tuple) => GenericShape::Tuple {
                key: StoreTupleKey {
                    labels: tuple.elements.iter().map(|element| element.label.clone()).collect(),
                    positional_remainder: tuple.positional_remainder,
                    labeled_remainder: tuple.labeled_remainder,
                },
                elements: tuple.elements.iter().map(|element| element.ty).collect(),
            },
            _ => GenericShape::Opaque,
        }
    }

    fn same_type(&mut self, left: TypeId, right: TypeId) -> bool {
        left == right
    }

    fn parameter_bounds(&mut self, index: usize) -> Result<Vec<GenericParameterBound<TypeId, TraitRef>>, ()> {
        let Some(generics) = self.generics else {
            return Ok(Vec::new());
        };
        let Some(parameter) = generics.parameters.get(index).copied() else {
            return Err(());
        };
        let Some(form) = self.env.store.find_parameter_form(parameter) else {
            return Ok(Vec::new());
        };
        generics
            .constraints
            .iter()
            .filter_map(|constraint| match constraint {
                GenericConstraint::Subtype {
                    lower: TypeTerm::Canonical(lower),
                    upper,
                } if *lower == form => Some(match upper {
                    TypeTerm::Canonical(upper) => Ok(GenericParameterBound::Upper(*upper)),
                    _ => Err(()),
                }),
                GenericConstraint::Conforms {
                    subject: TypeTerm::Canonical(subject),
                    trait_ref,
                } if *subject == form => Some(Ok(GenericParameterBound::Trait(trait_ref.clone()))),
                _ => None,
            })
            .collect::<Result<Vec<_>, ()>>()
    }

    fn contains_parameters(&mut self, ty: TypeId) -> bool {
        self.env.store.contains_any_type_parameter(ty)
    }

    fn trait_contains_parameters(&mut self, trait_ref: &TraitRef) -> bool {
        trait_ref.arguments.iter().any(|argument| self.env.store.contains_any_type_parameter(*argument))
    }

    fn existential(&mut self, trait_ref: &TraitRef) -> Option<TypeId> {
        self.traits.existential(self.env, trait_ref)
    }

    fn any(&mut self) -> TypeId {
        self.env.store.any()
    }

    fn kind_matches(&mut self, index: usize, argument: TypeId) -> bool {
        match self.generics.and_then(|generics| generics.parameter_kinds.get(index)) {
            Some(kind) => self.env.store.kind_of(argument) == *kind,
            None => true,
        }
    }

    fn constraint_count(&self) -> usize {
        self.generics.map_or(0, |generics| generics.constraints.len())
    }

    fn check_constraint(&mut self, index: usize, arguments: &[TypeId]) -> Result<Option<bool>, GenericInstantiationFailure> {
        let Some(generics) = self.generics else {
            return Ok(Some(true));
        };
        let Some(constraint) = generics.constraints.get(index) else {
            return Err(GenericInstantiationFailure::UnsupportedConstraint { constraint: index });
        };
        let substitution = substitution_for(generics, arguments);
        let env = &mut *self.env;
        let unsupported = GenericInstantiationFailure::UnsupportedConstraint { constraint: index };
        Ok(match constraint {
            GenericConstraint::Subtype { lower, upper } => {
                let lower = substitute_term(env, &substitution, lower)
                    .ok_or_else(|| unsupported.clone())?
                    .map_err(GenericInstantiationFailure::Substitution)?;
                let upper = substitute_term(env, &substitution, upper)
                    .ok_or_else(|| unsupported.clone())?
                    .map_err(GenericInstantiationFailure::Substitution)?;
                sub_to_option(env.subtype(lower, upper))
            }
            GenericConstraint::Equivalent { left, right } => {
                let left = substitute_term(env, &substitution, left)
                    .ok_or_else(|| unsupported.clone())?
                    .map_err(GenericInstantiationFailure::Substitution)?;
                let right = substitute_term(env, &substitution, right)
                    .ok_or_else(|| unsupported.clone())?
                    .map_err(GenericInstantiationFailure::Substitution)?;
                match (sub_to_option(env.subtype(left, right)), sub_to_option(env.subtype(right, left))) {
                    (Some(true), Some(true)) => Some(true),
                    (Some(false), _) | (_, Some(false)) => Some(false),
                    _ => None,
                }
            }
            GenericConstraint::Conforms { subject, trait_ref } => {
                let subject = substitute_term(env, &substitution, subject)
                    .ok_or_else(|| unsupported.clone())?
                    .map_err(GenericInstantiationFailure::Substitution)?;
                let mut trait_arguments = Vec::with_capacity(trait_ref.arguments.len());
                for argument in trait_ref.arguments.iter() {
                    trait_arguments.push(
                        substitution
                            .try_apply(env.store, *argument)
                            .map_err(GenericInstantiationFailure::Substitution)?,
                    );
                }
                self.traits
                    .conforms(env, subject, &TraitRef::new(trait_ref.declaration.clone(), trait_arguments.into_boxed_slice()))
            }
        })
    }
}

/// Validates fixed generic arguments against the route's uniform binder: arity,
/// kinds, then every declared bound with `G` substituted.
pub fn instantiate_route_generics(
    env: &mut RouteRelationEnv<'_>,
    traits: &mut dyn RouteTraitAuthority,
    generics: Option<&GenericSignature>,
    arguments: &[TypeId],
) -> Result<(), GenericInstantiationFailure> {
    validate_generic_arguments(&mut StoreAlgebra { env, traits, generics }, arguments)
}

/// Fixes one `G` for the whole effective route (DSP-DYNAMIC-GENERIC-INFER)
/// through the shared core. Rest slots never discriminate and contribute no
/// observations.
pub fn infer_route_generics(
    env: &mut RouteRelationEnv<'_>,
    traits: &mut dyn RouteTraitAuthority,
    instantiation: &RouteInstantiation<'_>,
    arguments: &[TypeId],
) -> Result<Box<[TypeId]>, GenericInferenceFailure> {
    let mut pairs = Vec::new();
    for arm in instantiation.route.arms.iter() {
        for (slot, parameter) in arm.id.domain.parameters.iter().enumerate() {
            if parameter.rest != RestMode::None {
                continue;
            }
            if let Some(actual) = arguments.get(slot) {
                pairs.push((parameter.ty, *actual));
            }
        }
    }
    infer_generic_arguments(
        &mut StoreAlgebra {
            env,
            traits,
            generics: instantiation.generics,
        },
        pairs,
    )
}

// ---------------------------------------------------------------------------
// Typed resolution: selection
// ---------------------------------------------------------------------------

/// Slot domains of every arm, with `G` substituted when the route is generic.
enum SlotDomains<'a> {
    Declared(&'a DeclaredRouteSet),
    Instantiated(Vec<Box<[TypeId]>>),
}

impl SlotDomains<'_> {
    fn ty(&self, rank: usize, slot: usize) -> TypeId {
        match self {
            Self::Declared(route) => route.arms[rank].id.domain.parameters[slot].ty,
            Self::Instantiated(domains) => domains[rank][slot],
        }
    }
}

fn instantiate_domains<'a>(
    env: &mut RouteRelationEnv<'_>,
    instantiation: &RouteInstantiation<'a>,
    generics: &[TypeId],
) -> Result<SlotDomains<'a>, GenericInstantiationFailure> {
    let Some(signature) = instantiation.generics.filter(|signature| !signature.parameters.is_empty()) else {
        return Ok(SlotDomains::Declared(instantiation.route));
    };
    let substitution = substitution_for(signature, generics);
    let mut domains = Vec::with_capacity(instantiation.route.arms.len());
    for arm in instantiation.route.arms.iter() {
        let mut slots = Vec::with_capacity(arm.id.domain.parameters.len());
        for parameter in arm.id.domain.parameters.iter() {
            slots.push(
                substitution
                    .try_apply(env.store, parameter.ty)
                    .map_err(GenericInstantiationFailure::Substitution)?,
            );
        }
        domains.push(slots.into_boxed_slice());
    }
    Ok(SlotDomains::Instantiated(domains))
}

fn select_under_generics(
    env: &mut RouteRelationEnv<'_>,
    instantiation: &RouteInstantiation<'_>,
    generics: &[TypeId],
    domains: &SlotDomains<'_>,
    arguments: &[TypeId],
) -> Result<Result<SelectedRouteArm, RouteMismatch>, RouteKernelError> {
    let route = instantiation.route;
    // Full arm admission is pointwise across every fixed parameter slot.
    // `discriminating_slots` remains the specificity/planning optimization,
    // but it is not by itself an entry-contract check: a shared slot can reject
    // the call before any discriminating slot is considered.
    let selection_slots = route
        .arms
        .first()
        .map(|arm| {
            arm.id
                .domain
                .parameters
                .iter()
                .enumerate()
                .filter_map(|(slot, parameter)| (parameter.rest == RestMode::None).then_some(slot as u16))
                .collect::<Vec<_>>()
        })
        .unwrap_or_default();
    let outcome = {
        let mut oracle = |rank: u16, slot: u16| match env.subtype(arguments[usize::from(slot)], domains.ty(usize::from(rank), usize::from(slot))) {
            SubOutcome::Proven => Admission::Admits,
            SubOutcome::Refuted => Admission::Rejects,
            SubOutcome::Undecided => Admission::Undecided,
        };
        select_least_arm(route.arms.len(), &selection_slots, &mut oracle)
    };
    match outcome {
        LeastArm::Selected(rank) => {
            let arm = Arc::clone(&route.arms[usize::from(rank)]);
            Ok(Ok(SelectedRouteArm {
                rank,
                key: ResolvedRouteArmKey {
                    declared: arm.id.clone(),
                    selector: instantiation.exact_selector.clone(),
                },
                arm,
            }))
        }
        LeastArm::Miss(frontier) => {
            let slot = usize::from(frontier.slot);
            let mut expected = Vec::new();
            for rank in &frontier.viable_ranks {
                let ty = domains.ty(usize::from(*rank), slot);
                if !expected.contains(&ty) {
                    expected.push(ty);
                }
            }
            Ok(Err(RouteMismatch {
                entry: route.entry.clone(),
                selector: instantiation.exact_selector.clone(),
                generics: generics.into(),
                arguments: arguments.into(),
                slot: frontier.slot,
                actual: arguments[slot],
                viable_ranks: frontier.viable_ranks.into_boxed_slice(),
                expected: expected.into_boxed_slice(),
            }))
        }
        LeastArm::Undecided { rank, slot } => Err(RouteKernelError::Undecided { rank, slot }),
        LeastArm::Invalid(shape) => Err(RouteKernelError::Shape(shape)),
    }
}

fn check_arguments(instantiation: &RouteInstantiation<'_>, arguments: &[TypeId]) -> Result<(), RouteKernelError> {
    let Some(first) = instantiation.route.arms.first() else {
        return Err(RouteKernelError::Shape(RouteShapeError::NoArms));
    };
    let expected = first.id.domain.parameters.len();
    if expected != arguments.len() || instantiation.route.arms.iter().any(|arm| arm.id.domain.parameters.len() != expected) {
        return Err(RouteKernelError::ArgumentCount {
            expected,
            actual: arguments.len(),
        });
    }
    if instantiation.route.discriminating_slots.iter().any(|slot| usize::from(*slot) >= expected) {
        return Err(RouteKernelError::MalformedGenerics);
    }
    Ok(())
}

/// Fixed-`G` arm selection.
///
/// Validates the supplied `generic_arguments` against the route's binder, then
/// selects the least admitting arm for the exact `arguments` (one type per
/// selector slot, in slot order). Argument absence, the receiver and the
/// expected result type never participate (TD-RESULT-NEVER-SELECT).
pub fn select_route_arm(
    env: &mut RouteRelationEnv<'_>,
    traits: &mut dyn RouteTraitAuthority,
    instantiation: &RouteInstantiation<'_>,
    generic_arguments: &[TypeId],
    arguments: &[TypeId],
) -> Result<FixedRouteResolution, RouteKernelError> {
    check_arguments(instantiation, arguments)?;
    if let Err(failure) = instantiate_route_generics(env, traits, instantiation.generics, generic_arguments) {
        return Ok(FixedRouteResolution::GenericInstantiationFailure(failure));
    }
    let domains = match instantiate_domains(env, instantiation, generic_arguments) {
        Ok(domains) => domains,
        Err(failure) => return Ok(FixedRouteResolution::GenericInstantiationFailure(failure)),
    };
    Ok(match select_under_generics(env, instantiation, generic_arguments, &domains, arguments)? {
        Ok(selected) => FixedRouteResolution::Selected(selected),
        Err(mismatch) => FixedRouteResolution::NoAdmittingArm(mismatch),
    })
}

/// Dynamic-`G` resolution: infer `G` once, then select under that fixed `G`.
///
/// A failed selection never retries another `G` (DSP-DYNAMIC-G-ONCE), and the
/// inferred `G` is returned with the selected arm so dispatch and reflection
/// report equivalent results (DSP-DYNAMIC-G-SHARED).
pub fn resolve_dynamic_route(
    env: &mut RouteRelationEnv<'_>,
    traits: &mut dyn RouteTraitAuthority,
    instantiation: &RouteInstantiation<'_>,
    arguments: &[TypeId],
) -> Result<DynamicRouteSelection, RouteKernelError> {
    check_arguments(instantiation, arguments)?;
    let generics = match infer_route_generics(env, traits, instantiation, arguments) {
        Ok(generics) => generics,
        Err(failure) => return Ok(DynamicRouteSelection::GenericInferenceFailure(failure)),
    };
    let domains = match instantiate_domains(env, instantiation, &generics) {
        Ok(domains) => domains,
        Err(failure) => return Ok(DynamicRouteSelection::GenericInferenceFailure(GenericInferenceFailure::Instantiation(failure))),
    };
    Ok(match select_under_generics(env, instantiation, &generics, &domains, arguments)? {
        Ok(arm) => DynamicRouteSelection::Selected { generics, arm },
        Err(mismatch) => DynamicRouteSelection::NoAdmittingArm(mismatch),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn run(arm_count: usize, slots: &[u16], table: &[&[bool]]) -> LeastArm {
        // table[rank][position in `slots`] == admits
        let mut oracle = |rank: u16, slot: u16| {
            let position = slots.iter().position(|candidate| *candidate == slot).unwrap();
            if table[usize::from(rank)][position] {
                Admission::Admits
            } else {
                Admission::Rejects
            }
        };
        select_least_arm(arm_count, slots, &mut oracle)
    }

    #[test]
    fn single_arm_without_discriminating_slots_selects_rank_zero() {
        assert_eq!(run(1, &[], &[&[]]), LeastArm::Selected(0));
    }

    #[test]
    fn first_admitting_arm_in_canonical_order_wins() {
        // ranks 1 and 2 both admit; canonical order makes rank 1 the least arm.
        assert_eq!(run(3, &[0], &[&[false], &[true], &[true]]), LeastArm::Selected(1));
    }

    #[test]
    fn miss_reports_the_first_emptying_slot_and_prior_survivors() {
        // slot 0 keeps ranks 0 and 2; slot 2 then rejects both.
        let outcome = run(3, &[0, 2], &[&[true, false], &[false, true], &[true, false]]);
        assert_eq!(
            outcome,
            LeastArm::Miss(FrontierMiss {
                slot: 2,
                viable_ranks: vec![0, 2]
            })
        );
    }

    #[test]
    fn undecided_admission_stops_without_a_verdict() {
        let mut oracle = |rank: u16, _slot: u16| if rank == 0 { Admission::Rejects } else { Admission::Undecided };
        assert_eq!(select_least_arm(2, &[0], &mut oracle), LeastArm::Undecided { rank: 1, slot: 0 });
    }

    #[test]
    fn invalid_shapes_are_reported() {
        let mut oracle = |_: u16, _: u16| Admission::Admits;
        assert_eq!(select_least_arm(0, &[], &mut oracle), LeastArm::Invalid(RouteShapeError::NoArms));
        assert_eq!(
            select_least_arm(ROUTE_ARM_LIMIT + 1, &[], &mut oracle),
            LeastArm::Invalid(RouteShapeError::TooManyArms { count: ROUTE_ARM_LIMIT + 1 })
        );
    }

    #[test]
    fn nondiscriminating_slots_are_never_tested() {
        let mut tested = Vec::new();
        let mut oracle = |rank: u16, slot: u16| {
            tested.push((rank, slot));
            Admission::Admits
        };
        assert_eq!(select_least_arm(2, &[1], &mut oracle), LeastArm::Selected(0));
        assert!(tested.iter().all(|(_, slot)| *slot == 1));
    }

    #[test]
    fn arms_beyond_the_first_word_are_ranked_correctly() {
        let count = 200;
        let mut oracle = |rank: u16, _: u16| if rank >= 150 { Admission::Admits } else { Admission::Rejects };
        assert_eq!(select_least_arm(count, &[0], &mut oracle), LeastArm::Selected(150));
    }
}

#[cfg(test)]
mod typed_tests {
    use super::*;
    use crate::core_surface::CoreDeclarationIds;
    use crate::dispatch::{CallableParameter, CallableSignature};
    use crate::identity::{CallableLocalId, DeclarationId, DispatchSide, ModuleId};
    use crate::routes::{RouteArmProvenance, RouteBinder, RouteCandidate, RouteDomainId, RouteSlot, RouteSlotPredicate, form_declared_route_set};
    use crate::types::evidence::{EvidenceOrigin, TypeKnowledge};
    use crate::types::id::KindId;
    use crate::types::id::TypeParameterId;
    use crate::types::parameter::{TypeParameterData, TypeParameterOwner};
    use crate::types::relation::MapTypeHierarchy;
    use crate::types::store::{TupleTypeElement, TypeStore};
    use telos_common::selector::SelectorSlot;

    struct World {
        store: TypeStore,
        hierarchy: MapTypeHierarchy,
        any: TypeId,
        animal: TypeId,
        dog: TypeId,
        cat: TypeId,
        rock: TypeId,
        owner: DeclarationId,
    }

    fn decl(name: &str) -> DeclarationId {
        DeclarationId::new(ModuleId::universe_root(), name.into())
    }

    fn world() -> World {
        let mut store = TypeStore::new();
        let mut hierarchy = MapTypeHierarchy::new();
        let any_decl = CoreDeclarationIds::default().any;
        let (animal_decl, dog_decl, cat_decl, rock_decl) = (decl("KAnimal"), decl("KDog"), decl("KCat"), decl("KRock"));
        hierarchy.insert(animal_decl.clone(), any_decl.clone());
        hierarchy.insert(dog_decl.clone(), animal_decl.clone());
        hierarchy.insert(cat_decl.clone(), animal_decl.clone());
        hierarchy.insert(rock_decl.clone(), any_decl.clone());
        World {
            any: store.nominal(any_decl),
            animal: store.nominal(animal_decl),
            dog: store.nominal(dog_decl),
            cat: store.nominal(cat_decl),
            rock: store.nominal(rock_decl),
            owner: decl("KReceiver"),
            store,
            hierarchy,
        }
    }

    fn known(ty: TypeId) -> TypeKnowledge {
        TypeKnowledge::established(ty, EvidenceOrigin::Syntax)
    }

    fn selector(slots: usize) -> Selector {
        Selector::method("f", vec![SelectorSlot::Positional; slots]).unwrap()
    }

    fn entry(world: &World, slots: usize) -> DispatchEntryId {
        DispatchEntryId::new(world.owner.clone(), selector(slots), DispatchSide::Instance)
    }

    /// Formed (certified, canonically ordered) route over the given per-arm slot types.
    fn formed(world: &mut World, domains: &[Vec<TypeId>]) -> DeclaredRouteSet {
        let slots = domains[0].len();
        let entry = entry(world, slots);
        let selector = selector(slots);
        let any = world.any;
        let candidates = domains
            .iter()
            .enumerate()
            .map(|(ordinal, slots)| RouteCandidate {
                callable: entry.source_callable(CallableLocalId(ordinal as u32)),
                signature: CallableSignature::new(
                    selector.clone(),
                    slots.iter().map(|ty| CallableParameter::new("x", known(*ty))).collect(),
                    known(any),
                ),
                is_final: false,
                is_intrinsic: false,
                declared_result: true,
                range: None,
            })
            .collect::<Vec<_>>();
        let mut env = RouteRelationEnv {
            store: &mut world.store,
            hierarchy: &world.hierarchy,
        };
        form_declared_route_set(&mut env, entry, &candidates).expect("route forms")
    }

    /// Hand-built route in the given order; used for generic binders, which formation does not yet admit.
    fn manual(world: &World, binder: u32, domains: &[Vec<TypeId>]) -> DeclaredRouteSet {
        let slots = domains[0].len();
        let entry = entry(world, slots);
        let selector = selector(slots);
        let arms = domains
            .iter()
            .enumerate()
            .map(|(ordinal, types)| {
                Arc::new(RouteArm {
                    id: RouteArmId {
                        entry: entry.clone(),
                        domain: RouteDomainId {
                            binder: RouteBinder { arity: binder },
                            parameters: types
                                .iter()
                                .map(|ty| RouteSlot {
                                    label: None,
                                    rest: RestMode::None,
                                    rest_value: None,
                                    ty: *ty,
                                })
                                .collect(),
                        },
                    },
                    source_callable: entry.source_callable(CallableLocalId(ordinal as u32)),
                    signature: CallableSignature::new(
                        selector.clone(),
                        types.iter().map(|ty| CallableParameter::new("x", known(*ty))).collect(),
                        known(world.any),
                    ),
                    result: known(world.any),
                    is_final: false,
                    is_intrinsic: false,
                    predicates: vec![RouteSlotPredicate::Always; slots].into_boxed_slice(),
                    provenance: RouteArmProvenance { declaration_range: None },
                })
            })
            .collect::<Vec<_>>();
        let discriminating = (0..slots)
            .filter(|slot| domains.iter().any(|domain| domain[*slot] != domains[0][*slot]))
            .map(|slot| slot as u16)
            .collect::<Vec<_>>();
        DeclaredRouteSet {
            entry,
            binder: RouteBinder { arity: binder },
            arms: arms.into_boxed_slice(),
            discriminating_slots: discriminating.into_boxed_slice(),
            expected_slots: Box::default(),
        }
    }

    fn fixed(world: &mut World, route: &DeclaredRouteSet, generics: Option<&GenericSignature>, g: &[TypeId], args: &[TypeId]) -> FixedRouteResolution {
        let selector = selector(args.len());
        let instantiation = RouteInstantiation {
            route,
            exact_selector: &selector,
            generics,
        };
        let mut env = RouteRelationEnv {
            store: &mut world.store,
            hierarchy: &world.hierarchy,
        };
        select_route_arm(&mut env, &mut NoTraitAuthority, &instantiation, g, args).expect("kernel verdict")
    }

    fn dynamic(world: &mut World, route: &DeclaredRouteSet, generics: Option<&GenericSignature>, args: &[TypeId]) -> DynamicRouteSelection {
        let selector = selector(args.len());
        let instantiation = RouteInstantiation {
            route,
            exact_selector: &selector,
            generics,
        };
        let mut env = RouteRelationEnv {
            store: &mut world.store,
            hierarchy: &world.hierarchy,
        };
        resolve_dynamic_route(&mut env, &mut NoTraitAuthority, &instantiation, args).expect("kernel verdict")
    }

    #[test]
    fn effective_route_preserves_parent_rank_when_local_arm_reorders_inherited_arms() {
        let mut world = world();
        let animal = world.animal;
        let any = world.any;
        let base = formed(&mut world, &[vec![animal], vec![any]]);
        let child = decl("KChild");
        let local = manual(&world, 0, &[vec![world.dog]]);
        let selector = selector(1);
        let parent = crate::routes::EffectiveRouteSet {
            key: crate::routes::EffectiveRouteKey {
                receiver: world.owner.clone(),
                side: DispatchSide::Instance,
                selector: selector.clone(),
            },
            arms: base
                .arms
                .iter()
                .enumerate()
                .map(|(rank, arm)| crate::routes::EffectiveRouteArm {
                    rank: rank as u16,
                    arm: arm.clone(),
                    origin: crate::routes::EffectiveRouteArmOrigin::Local,
                    binding: crate::routes::EffectiveRouteArmBinding::Local {
                        callable: arm.source_callable.clone(),
                    },
                })
                .collect::<Vec<_>>()
                .into_boxed_slice(),
            discriminating_slots: base.discriminating_slots.clone(),
            expected_slots: base.expected_slots.clone(),
        };
        let mut env = RouteRelationEnv {
            store: &mut world.store,
            hierarchy: &world.hierarchy,
        };
        let effective =
            crate::routes::compose_effective_route(&mut env, child, DispatchSide::Instance, selector, Some(&parent), &local).expect("effective route forms");
        assert_eq!(effective.arms.len(), 3);
        let inherited = effective
            .arms
            .iter()
            .filter_map(|arm| match &arm.binding {
                crate::routes::EffectiveRouteArmBinding::Inherited { parent_rank, .. } => Some((*parent_rank, arm.rank)),
                crate::routes::EffectiveRouteArmBinding::Local { .. } => None,
            })
            .collect::<Vec<_>>();
        assert_eq!(inherited, vec![(0, 1), (1, 2)]);
    }

    #[test]
    fn effective_route_single_local_contribution_reorders_inherited_arms_without_rebinding_them() {
        use crate::routes::{EffectiveRouteArmBinding, compose_effective_route, form_declared_route_contribution};

        let mut w = world();
        let (dog, animal, any) = (w.dog, w.animal, w.any);
        let base = formed(&mut w, &[vec![animal], vec![any]]);
        let child = decl("KChild");
        let child_entry = DispatchEntryId::new(child.clone(), selector(1), DispatchSide::Instance);
        let candidate = RouteCandidate {
            callable: child_entry.primary_callable(),
            signature: CallableSignature::new(selector(1), vec![CallableParameter::new("x", known(dog))], known(dog)),
            is_final: false,
            is_intrinsic: false,
            declared_result: true,
            range: None,
        };
        let mut env = RouteRelationEnv {
            store: &mut w.store,
            hierarchy: &w.hierarchy,
        };
        let parent = compose_effective_route(&mut env, w.owner, DispatchSide::Instance, selector(1), None, &base).unwrap();
        let local = form_declared_route_contribution(&mut env, child_entry, &[candidate]).unwrap();
        let effective = compose_effective_route(&mut env, child, DispatchSide::Instance, selector(1), Some(&parent), &local).unwrap();

        assert_eq!(effective.arms.len(), 3);
        assert!(matches!(effective.arms[0].binding, EffectiveRouteArmBinding::Local { .. }));
        assert_eq!(
            effective.arms[1].binding,
            EffectiveRouteArmBinding::Inherited {
                parent: parent.key.clone(),
                parent_rank: 0
            },
        );
        assert_eq!(
            effective.arms[2].binding,
            EffectiveRouteArmBinding::Inherited {
                parent: parent.key.clone(),
                parent_rank: 1
            },
        );
        assert_eq!(effective.arms[1].rank, 1);
        assert_eq!(effective.arms[2].rank, 2);

        let surface = effective.surface_route();
        assert_eq!(
            surface.entry,
            DispatchEntryId::new(effective.key.receiver.clone(), selector(1), DispatchSide::Instance)
        );
        assert_eq!(surface.arms.len(), effective.arms.len());
        assert_eq!(surface.discriminating_slots, effective.discriminating_slots);
        assert_eq!(surface.expected_slots, effective.expected_slots);
    }

    #[test]
    fn effective_route_inherited_only_retains_certification_and_immediate_parent_ranks() {
        use crate::routes::{EffectiveRouteArmBinding, compose_effective_route};

        let mut w = world();
        let (animal, any) = (w.animal, w.any);
        let base = formed(&mut w, &[vec![animal], vec![any]]);
        let mut env = RouteRelationEnv {
            store: &mut w.store,
            hierarchy: &w.hierarchy,
        };
        let selector = selector(1);
        let side = DispatchSide::Instance;
        let mut parent = compose_effective_route(&mut env, w.owner, side, selector.clone(), None, &base).unwrap();
        let ancestor_arms = parent.arms.iter().map(|arm| arm.arm.clone()).collect::<Vec<_>>();

        for name in ["KChild", "KGrandchild"] {
            let receiver = decl(name);
            let empty = DeclaredRouteSet {
                entry: DispatchEntryId::new(receiver.clone(), selector.clone(), side),
                binder: RouteBinder::EMPTY,
                arms: Box::new([]),
                discriminating_slots: Box::new([]),
                expected_slots: Box::new([]),
            };
            let child = compose_effective_route(&mut env, receiver, side, selector.clone(), Some(&parent), &empty).unwrap();
            assert_eq!(child.discriminating_slots, parent.discriminating_slots);
            assert_eq!(child.expected_slots, parent.expected_slots);
            assert_eq!(child.arms.len(), ancestor_arms.len());
            for (rank, (arm, ancestor)) in child.arms.iter().zip(&ancestor_arms).enumerate() {
                assert!(Arc::ptr_eq(&arm.arm, ancestor), "reuse the inherited arm's certification");
                assert_eq!(usize::from(arm.rank), rank);
                assert_eq!(
                    arm.binding,
                    EffectiveRouteArmBinding::Inherited {
                        parent: parent.key.clone(),
                        parent_rank: arm.rank
                    }
                );
            }
            parent = child;
        }
    }

    #[test]
    fn effective_route_rejects_extension_of_a_final_selector() {
        let mut w = world();
        let (dog, animal) = (w.dog, w.animal);
        let mut base = manual(&w, 0, &[vec![animal]]);
        Arc::make_mut(&mut base.arms[0]).is_final = true;
        let mut local = manual(&w, 0, &[vec![dog]]);
        let child = decl("KChild");
        local.entry = DispatchEntryId::new(child.clone(), selector(1), DispatchSide::Instance);
        let arm = Arc::make_mut(&mut local.arms[0]);
        arm.is_final = true;
        arm.id.entry = local.entry.clone();
        arm.source_callable = local.entry.primary_callable();

        let mut env = RouteRelationEnv {
            store: &mut w.store,
            hierarchy: &w.hierarchy,
        };
        let parent = crate::routes::compose_effective_route(&mut env, w.owner, DispatchSide::Instance, selector(1), None, &base)
            .expect("the final singleton is valid on its declaring receiver");
        let result = crate::routes::compose_effective_route(&mut env, child, DispatchSide::Instance, selector(1), Some(&parent), &local);
        assert!(matches!(result, Err(errors) if errors == [crate::routes::RouteFormationError::ProtectedInheritedArm { parent_rank: 0 }]));
    }

    #[test]
    fn effective_route_rejects_non_covariant_shadow_of_inherited_arm() {
        let mut w = world();
        let (dog, animal, any) = (w.dog, w.animal, w.any);
        let mut base = formed(&mut w, &[vec![dog], vec![animal]]);
        for arm in base.arms.iter_mut() {
            let arm = Arc::make_mut(arm);
            arm.result = known(dog);
            arm.signature.return_type = known(dog);
        }
        let parent = crate::routes::EffectiveRouteSet {
            key: crate::routes::EffectiveRouteKey {
                receiver: w.owner.clone(),
                side: DispatchSide::Instance,
                selector: selector(1),
            },
            arms: base
                .arms
                .iter()
                .enumerate()
                .map(|(rank, arm)| crate::routes::EffectiveRouteArm {
                    rank: rank as u16,
                    arm: arm.clone(),
                    origin: crate::routes::EffectiveRouteArmOrigin::Local,
                    binding: crate::routes::EffectiveRouteArmBinding::Local {
                        callable: arm.source_callable.clone(),
                    },
                })
                .collect::<Vec<_>>()
                .into_boxed_slice(),
            discriminating_slots: base.discriminating_slots.clone(),
            expected_slots: base.expected_slots.clone(),
        };
        let local = manual(&w, 0, &[vec![any]]);
        let mut env = RouteRelationEnv {
            store: &mut w.store,
            hierarchy: &w.hierarchy,
        };
        let result = crate::routes::compose_effective_route(&mut env, decl("KChild"), DispatchSide::Instance, selector(1), Some(&parent), &local);
        assert!(matches!(result, Err(errors) if errors.iter().any(|error| matches!(error, crate::routes::RouteFormationError::NonMonotoneResult { .. }))));
    }

    fn selected_rank(resolution: &FixedRouteResolution) -> u16 {
        match resolution {
            FixedRouteResolution::Selected(arm) => arm.rank,
            other => panic!("expected a selected arm, got {other:?}"),
        }
    }

    fn arm_domain(route: &DeclaredRouteSet, rank: u16) -> TypeId {
        route.arms[usize::from(rank)].id.domain.parameters[0].ty
    }

    #[test]
    fn fixed_g_selects_the_least_admitting_arm() {
        let mut w = world();
        let (any, animal, dog, cat, rock) = (w.any, w.animal, w.dog, w.cat, w.rock);
        let route = formed(&mut w, &[vec![any], vec![animal], vec![dog]]);
        // Canonical order is most specific first.
        assert_eq!([arm_domain(&route, 0), arm_domain(&route, 1), arm_domain(&route, 2)], [dog, animal, any]);
        for (argument, expected) in [(dog, dog), (cat, animal), (animal, animal), (rock, any), (any, any)] {
            let rank = selected_rank(&fixed(&mut w, &route, None, &[], &[argument]));
            assert_eq!(arm_domain(&route, rank), expected);
        }
    }

    #[test]
    fn selection_is_independent_of_candidate_order() {
        let mut w = world();
        let (any, animal, dog, cat) = (w.any, w.animal, w.dog, w.cat);
        let forward = formed(&mut w, &[vec![dog], vec![animal], vec![any]]);
        let reverse = formed(&mut w, &[vec![any], vec![animal], vec![dog]]);
        let ids = |route: &DeclaredRouteSet| route.arms.iter().map(|arm| arm.id.domain.clone()).collect::<Vec<_>>();
        assert_eq!(ids(&forward), ids(&reverse), "canonical order must not depend on candidate order");
        for argument in [dog, cat, animal] {
            let left = fixed(&mut w, &forward, None, &[], &[argument]);
            let right = fixed(&mut w, &reverse, None, &[], &[argument]);
            assert_eq!(selected_rank(&left), selected_rank(&right));
        }
    }

    #[test]
    fn selected_arm_key_carries_declared_identity_and_exact_selector() {
        let mut w = world();
        let (any, dog) = (w.any, w.dog);
        let route = formed(&mut w, &[vec![dog], vec![any]]);
        let FixedRouteResolution::Selected(selected) = fixed(&mut w, &route, None, &[], &[dog]) else {
            panic!("selected")
        };
        assert_eq!(selected.key.declared, route.arms[0].id);
        assert_eq!(selected.key.selector, selector(1));
        assert!(Arc::ptr_eq(&selected.arm, &route.arms[0]));
    }

    #[test]
    fn shared_fixed_slot_is_part_of_arm_admission() {
        let mut w = world();
        let (animal, dog, cat) = (w.animal, w.dog, w.cat);
        // Slot 0 is shared (Dog) and therefore nondiscriminating. It is still
        // part of the route entry contract: Animal must not reach either arm.
        let route = formed(&mut w, &[vec![dog, animal], vec![dog, cat]]);
        assert_eq!(&*route.discriminating_slots, &[1]);
        let resolution = fixed(&mut w, &route, None, &[], &[animal, animal]);
        let FixedRouteResolution::NoAdmittingArm(mismatch) = resolution else {
            panic!("shared slot mismatch must reject before arm activation");
        };
        assert_eq!(mismatch.slot, 0);
        assert_eq!(mismatch.actual, animal);
        assert_eq!(&*mismatch.expected, &[dog]);
        assert_eq!(&*mismatch.viable_ranks, &[0, 1]);
    }

    #[test]
    fn disjoint_arms_admit_exactly_their_own_domain() {
        let mut w = world();
        let (dog, cat, rock) = (w.dog, w.cat, w.rock);
        let route = formed(&mut w, &[vec![dog], vec![cat]]);
        assert_eq!(arm_domain(&route, selected_rank(&fixed(&mut w, &route, None, &[], &[dog]))), dog);
        assert_eq!(arm_domain(&route, selected_rank(&fixed(&mut w, &route, None, &[], &[cat]))), cat);
        assert!(matches!(fixed(&mut w, &route, None, &[], &[rock]), FixedRouteResolution::NoAdmittingArm(_)));
    }

    #[test]
    fn no_admitting_arm_reports_slot_viable_arms_and_expected_domains() {
        let mut w = world();
        let (animal, dog, cat, rock) = (w.animal, w.dog, w.cat, w.rock);
        // f(Dog, Dog) / f(Cat, Cat) with an unrelated second argument: slot 0 narrows, slot 1 empties.
        let route = formed(&mut w, &[vec![dog, dog], vec![cat, cat]]);
        let FixedRouteResolution::NoAdmittingArm(mismatch) = fixed(&mut w, &route, None, &[], &[dog, rock]) else {
            panic!("mismatch")
        };
        assert_eq!(mismatch.slot, 1);
        assert_eq!(mismatch.actual, rock);
        assert_eq!(&*mismatch.arguments, &[dog, rock]);
        assert_eq!(mismatch.viable_ranks.len(), 1);
        assert_eq!(&*mismatch.expected, &[dog]);
        assert_eq!(mismatch.entry, route.entry);
        assert!(mismatch.generics.is_empty());
        // The first slot rejecting everything reports slot 0 with every arm viable.
        let FixedRouteResolution::NoAdmittingArm(first) = fixed(&mut w, &route, None, &[], &[rock, dog]) else {
            panic!("mismatch")
        };
        assert_eq!(first.slot, 0);
        assert_eq!(&*first.viable_ranks, &[0, 1]);
        assert_eq!(first.expected.len(), 2);
        assert!(first.expected.contains(&dog) && first.expected.contains(&cat));
        let _ = animal;
    }

    #[test]
    fn argument_count_must_match_the_route() {
        let mut w = world();
        let (dog, cat) = (w.dog, w.cat);
        let route = formed(&mut w, &[vec![dog], vec![cat]]);
        let selector = selector(2);
        let instantiation = RouteInstantiation {
            route: &route,
            exact_selector: &selector,
            generics: None,
        };
        let mut env = RouteRelationEnv {
            store: &mut w.store,
            hierarchy: &w.hierarchy,
        };
        let error = select_route_arm(&mut env, &mut NoTraitAuthority, &instantiation, &[], &[dog, dog]).unwrap_err();
        assert_eq!(error, RouteKernelError::ArgumentCount { expected: 1, actual: 2 });
    }

    #[test]
    fn supplied_generics_on_a_monomorphic_route_fail_instantiation_not_selection() {
        let mut w = world();
        let (dog, cat) = (w.dog, w.cat);
        let route = formed(&mut w, &[vec![dog], vec![cat]]);
        // Arguments that no arm admits: the failure must still be the generic phase.
        let rock = w.rock;
        match fixed(&mut w, &route, None, &[dog], &[rock]) {
            FixedRouteResolution::GenericInstantiationFailure(GenericInstantiationFailure::Arity { expected: 0, actual: 1 }) => {}
            other => panic!("expected an arity failure, got {other:?}"),
        }
    }

    struct Generic {
        signature: GenericSignature,
        param: TypeId,
        id: TypeParameterId,
    }

    fn generic(w: &mut World, bound: Option<TypeId>) -> Generic {
        let owner = TypeParameterOwner::Declaration(decl("KGenericOwner"));
        let id = w.store.intern_type_parameter(TypeParameterData::new(owner.clone(), 0, "T", KindId::TYPE));
        let param = w.store.parameter_form(id);
        let constraints = bound
            .map(|upper| {
                vec![GenericConstraint::Subtype {
                    lower: TypeTerm::Canonical(param),
                    upper: TypeTerm::Canonical(upper),
                }]
            })
            .unwrap_or_default();
        let signature = GenericSignature::with_constraints(owner, vec![id].into_boxed_slice(), constraints.into_boxed_slice());
        Generic { signature, param, id }
    }

    #[test]
    fn fixed_g_substitutes_before_testing_arguments() {
        let mut w = world();
        let (animal, dog, cat, rock) = (w.animal, w.dog, w.cat, w.rock);
        let g = generic(&mut w, None);
        // f(Cat) | f(T): T = Animal makes the second arm admit every Animal; Rock stays rejected.
        let route = manual(&w, 1, &[vec![cat], vec![g.param]]);
        let selected = |w: &mut World, generics: &[TypeId], args: &[TypeId]| fixed(w, &route, Some(&g.signature), generics, args);
        assert_eq!(selected_rank(&selected(&mut w, &[animal], &[cat])), 0);
        assert_eq!(selected_rank(&selected(&mut w, &[animal], &[dog])), 1);
        let FixedRouteResolution::NoAdmittingArm(mismatch) = selected(&mut w, &[animal], &[rock]) else {
            panic!("rock is not an Animal")
        };
        assert_eq!(mismatch.slot, 0);
        assert_eq!(&*mismatch.generics, &[animal]);
        assert_eq!(
            &*mismatch.expected,
            &[cat, animal],
            "expected domains are the instantiated slot types of the viable arms"
        );
        // The same arguments select differently under another G: T = Dog rejects Cat's sibling Animal, T = Any admits Rock.
        assert!(matches!(selected(&mut w, &[dog], &[animal]), FixedRouteResolution::NoAdmittingArm(_)));
        let any = w.any;
        assert_eq!(selected_rank(&selected(&mut w, &[any], &[rock])), 1);
    }

    #[test]
    fn fixed_g_failures_are_distinct_from_no_admitting_arm() {
        let mut w = world();
        let (animal, dog, cat, rock) = (w.animal, w.dog, w.cat, w.rock);
        let g = generic(&mut w, Some(animal));
        let route = manual(&w, 1, &[vec![g.param, dog], vec![g.param, cat]]);
        // Wrong arity.
        assert!(matches!(
            fixed(&mut w, &route, Some(&g.signature), &[], &[dog, dog]),
            FixedRouteResolution::GenericInstantiationFailure(GenericInstantiationFailure::Arity { expected: 1, actual: 0 })
        ));
        // Bound `T <: Animal` violated by Rock.
        assert!(matches!(
            fixed(&mut w, &route, Some(&g.signature), &[rock], &[dog, dog]),
            FixedRouteResolution::GenericInstantiationFailure(GenericInstantiationFailure::BoundViolated { constraint: 0 })
        ));
        // Valid G, arguments rejected by every arm: the arm phase.
        assert!(matches!(
            fixed(&mut w, &route, Some(&g.signature), &[animal], &[dog, rock]),
            FixedRouteResolution::NoAdmittingArm(_)
        ));
    }

    #[test]
    fn dynamic_g_infers_the_unique_observation_then_selects() {
        let mut w = world();
        let (dog, cat) = (w.dog, w.cat);
        let g = generic(&mut w, None);
        // f(T, Dog) | f(T, Cat); T is observed only through the bare parameter.
        let route = manual(&w, 1, &[vec![g.param, dog], vec![g.param, cat]]);
        let DynamicRouteSelection::Selected { generics, arm } = dynamic(&mut w, &route, Some(&g.signature), &[cat, cat]) else {
            panic!("selected")
        };
        assert_eq!(&*generics, &[cat]);
        assert_eq!(arm.rank, 1);
    }

    #[test]
    fn dynamic_g_conflicting_observations_use_the_bound_once_without_backtracking() {
        let mut w = world();
        let (any, animal, dog, cat) = (w.any, w.animal, w.dog, w.cat);
        let tuple = |w: &mut World, left: TypeId, right: TypeId| {
            w.store
                .tuple(vec![TupleTypeElement::unlabeled(left), TupleTypeElement::unlabeled(right)].into_boxed_slice())
        };
        for (bound, expected) in [(None, any), (Some(animal), animal)] {
            let g = generic(&mut w, bound);
            let (first, second, actual) = (tuple(&mut w, g.param, cat), tuple(&mut w, dog, g.param), tuple(&mut w, dog, cat));
            // Arm one observes T = Dog, arm two observes T = Cat: conflict, so the bound is used.
            let route = manual(&w, 1, &[vec![first], vec![second]]);
            let reversed = manual(&w, 1, &[vec![second], vec![first]]);
            for route in [&route, &reversed] {
                let DynamicRouteSelection::Selected { generics, .. } = dynamic(&mut w, route, Some(&g.signature), &[actual]) else {
                    panic!("selected")
                };
                assert_eq!(&*generics, &[expected], "G is fixed by the bound, whatever the arm order");
            }
        }
    }

    #[test]
    fn dynamic_g_failures_carry_their_own_phase() {
        let mut w = world();
        let (animal, dog, cat, rock) = (w.animal, w.dog, w.cat, w.rock);
        let g = generic(&mut w, Some(animal));
        let route = manual(&w, 1, &[vec![g.param, dog], vec![g.param, cat]]);
        // The unique observation Rock violates `T <: Animal`: inference failure, no arm tested.
        assert!(matches!(
            dynamic(&mut w, &route, Some(&g.signature), &[rock, dog]),
            DynamicRouteSelection::GenericInferenceFailure(GenericInferenceFailure::Instantiation(GenericInstantiationFailure::BoundViolated {
                constraint: 0
            }))
        ));
        // A trait bound with no authority cannot stand in for a missing observation.
        let owner = TypeParameterOwner::Declaration(decl("KGenericOwner"));
        let conforming = GenericSignature::with_constraints(
            owner,
            vec![g.id].into_boxed_slice(),
            vec![GenericConstraint::Conforms {
                subject: TypeTerm::Canonical(g.param),
                trait_ref: TraitRef::new(decl("KTrait"), Vec::<TypeId>::new()),
            }]
            .into_boxed_slice(),
        );
        let unobserved = manual(&w, 1, &[vec![dog, dog]]);
        assert!(matches!(
            dynamic(&mut w, &unobserved, Some(&conforming), &[dog, dog]),
            DynamicRouteSelection::GenericInferenceFailure(GenericInferenceFailure::UnresolvableBound { index: 0 })
        ));
        // G inferred, arguments rejected: the arm phase, and the mismatch carries G.
        let DynamicRouteSelection::NoAdmittingArm(mismatch) = dynamic(&mut w, &route, Some(&g.signature), &[dog, rock]) else {
            panic!("no arm")
        };
        assert_eq!(&*mismatch.generics, &[dog]);
        assert_eq!(mismatch.slot, 1);
    }

    #[test]
    fn dynamic_resolution_agrees_with_fixed_resolution_under_the_inferred_g() {
        let mut w = world();
        let (dog, cat) = (w.dog, w.cat);
        let g = generic(&mut w, None);
        let route = manual(&w, 1, &[vec![g.param, dog], vec![g.param, cat]]);
        for args in [[dog, dog], [cat, cat], [cat, dog], [dog, cat]] {
            let DynamicRouteSelection::Selected { generics, arm } = dynamic(&mut w, &route, Some(&g.signature), &args) else {
                panic!("selected")
            };
            let fixed = fixed(&mut w, &route, Some(&g.signature), &generics, &args);
            assert_eq!(selected_rank(&fixed), arm.rank);
        }
    }

    #[test]
    fn dynamic_resolution_of_a_monomorphic_route_has_empty_g() {
        let mut w = world();
        let (dog, cat) = (w.dog, w.cat);
        let route = formed(&mut w, &[vec![dog], vec![cat]]);
        let DynamicRouteSelection::Selected { generics, arm } = dynamic(&mut w, &route, None, &[cat]) else {
            panic!("selected")
        };
        assert!(generics.is_empty());
        assert_eq!(arm_domain(&route, arm.rank), cat);
    }

    #[test]
    fn structural_observation_matches_only_equal_outer_constructors() {
        let mut w = world();
        let (any, dog) = (w.any, w.dog);
        let kind = w.store.arrow_kind_from_kinds(&[KindId::TYPE], KindId::TYPE);
        let list = w.store.nominal_form(decl("KList"), kind);
        let set = w.store.nominal_form(decl("KSet"), kind);
        let g = generic(&mut w, None);
        let list_t = w.store.apply_type_form(list, &[g.param]).expect("List<T>");
        let list_dog = w.store.apply_type_form(list, &[dog]).expect("List<Dog>");
        let set_t = w.store.apply_type_form(set, &[g.param]).expect("Set<T>");
        let observed = |w: &mut World, template: TypeId, actual: TypeId| {
            let route = manual(w, 1, &[vec![template]]);
            let selector = selector(1);
            let instantiation = RouteInstantiation {
                route: &route,
                exact_selector: &selector,
                generics: Some(&g.signature),
            };
            let mut env = RouteRelationEnv {
                store: &mut w.store,
                hierarchy: &w.hierarchy,
            };
            infer_route_generics(&mut env, &mut NoTraitAuthority, &instantiation, &[actual]).expect("inference")
        };
        assert_eq!(&*observed(&mut w, list_t, list_dog), &[dog], "List<T> against List<Dog> observes Dog");
        assert_eq!(
            &*observed(&mut w, set_t, list_dog),
            &[any],
            "Set<T> against List<Dog> observes nothing, so the bound (Any) is used"
        );
    }
}
