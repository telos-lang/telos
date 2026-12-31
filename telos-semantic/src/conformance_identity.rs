//! Portable semantic identity for conformance witness plans.
//!
//! A witness plan is compared across artifact generations. Every arena id it
//! reaches (`TypeId`, `KindId`, `TypeParameterId`, record rows, families,
//! lambdas, scoped types, variants, static domains, and static constructors)
//! is renumbered when a store is rebuilt from an artifact, so this module
//! digests the structure those ids denote instead of the ids themselves.
//! Identities the artifact preserves (modules, impls, declarations, callables,
//! requirements) are hashed directly.
//!
//! Source spans, provenance text, and diagnostics are excluded because they
//! describe how a plan was written, not what it means. Every structural match
//! names its fields exhaustively, so a new semantic field or variant stops
//! compiling until this digest accounts for it.

use std::cell::RefCell;
use std::collections::HashMap;
use std::hash::{Hash, Hasher};
use telos_type_meta::stable_hash::StableHasher;

use crate::db::ProductFingerprint;
use crate::declaration_type::{DeclaredTypeFact, DeclaredTypeState};

use crate::checker::analysis_map::AnalysisMap;
use crate::derived_conformance::DerivedConformanceRule;
use crate::impls::ExactAssociatedTypeBinding;
use crate::impls::{
    AssociatedTypeBindingFailure, AssociatedTypeBindingTemplate, AssociatedTypeBindingValue, ConformanceAssociatedTypePlan, ConformanceCompleteness,
    ConformanceFailure, ConformanceWitnessPlan, EffectiveInherentWitness, EffectiveWitnessRouteCandidate, EffectiveWitnessRouteFact, InherentImplDomain,
    InherentImplSpecialization, RequirementSelectionTemplate,
};
use crate::signature::{CallableParameterSemantic, CallableSemanticSignature, ParameterContract, RestValueContract, ReturnContractValidation};
use crate::traits::{AssociatedTypeRequirementId, InstantiatedTraitRequirement, TraitRef, TraitRequirementId};
use crate::types::environment::TypeEnvironment;
use crate::types::evidence::TypeKnowledge;
use crate::types::family::FamilyTypeId;
use crate::types::family::{FamilyMemberType, FamilyType};
use crate::types::id::{AlgebraicStaticConstructorId, KindId, RecordRowId, ScopedTypeId, StaticDomainId, TypeId, TypeLambdaId, TypeParameterId, VariantTypeId};

use crate::static_domain::StaticValueDomain;
use crate::types::constraint::TypeConstraint;
use crate::types::kind::{KindData, PackLane};
use crate::types::outcome::{BlockReason, BudgetReport, DynamicBoundaryObligation};
use crate::types::parameter::{GenericBinderHeader, GenericConstraint, GenericSignature, TypeParameterData, TypeTerm};
use crate::types::rigid::{LocalConstraint, LocalType};
use crate::types::row::{AnonymousRecordRemainder, RecordRowData, RecordRowField, RecordRowTail};
use crate::types::store::{
    AlgebraicStaticConstructorData, AlgebraicStaticTerm, AnonymousTupleRemainder, CallableParameterType, CallableType, PackType, StaticArgument,
    StaticDomainData, TupleType, TupleTypeElement, TypeData, TypeStore,
};
use crate::types::type_lambda::{
    ScopedCallableParameter, ScopedCallableType, ScopedLabeledTypePackElement, ScopedOpenRecord, ScopedPackRemainder, ScopedPackType, ScopedRecordField,
    ScopedRecordRow, ScopedRecordRowTail, ScopedRecordTail, ScopedTupleElement, ScopedTypeData, TypeLambdaData,
};
use crate::types::type_member::{ProjectionSubject, TypeLevelProjection, TypeMemberArgument};

/// Hashes an ordered sequence of already-computed digests, length first.
pub(crate) fn sequence<I>(digests: I) -> u64
where
    I: IntoIterator<Item = u64>,
    I::IntoIter: ExactSizeIterator,
{
    let digests = digests.into_iter();
    let len = digests.len();
    let mut hasher = StableHasher::new();
    len.hash(&mut hasher);
    for digest in digests {
        digest.hash(&mut hasher);
    }
    hasher.finish()
}

/// Hashes a multiset of digests independently of iteration order.
///
/// Used for collections whose storage order follows arena ids, such as type
/// unions and map-shaped environments, which renumber across generations.
const INLINE_UNORDERED_DIGESTS: usize = 256;

pub(crate) fn unordered<I>(digests: I) -> u64
where
    I: IntoIterator<Item = u64>,
    I::IntoIter: ExactSizeIterator + Clone,
{
    let digests = digests.into_iter();
    let len = digests.len();
    let mut hasher = StableHasher::new();
    len.hash(&mut hasher);

    // Preserve the exact legacy sorted-multiset byte sequence without heap
    // allocation. The previous implementation repeatedly rescanned and
    // recomputed the iterator to select each minimum, making ordinary
    // conformance fingerprints quadratic in requirement count. Nearly all
    // semantic sets fit this bounded stack buffer; sort them once instead.
    if len <= INLINE_UNORDERED_DIGESTS {
        let mut sorted = [0u64; INLINE_UNORDERED_DIGESTS];
        for (index, digest) in digests.enumerate() {
            sorted[index] = digest;
        }
        sorted[..len].sort_unstable();
        for digest in &sorted[..len] {
            digest.hash(&mut hasher);
        }
        return hasher.finish();
    }

    // Oversized sets retain the allocation-free legacy fallback. They are
    // deliberately rare and can be given a separately budgeted scratch arena
    // later without changing the portable fingerprint format.
    let mut emitted = 0;
    let mut previous = None;
    while emitted < len {
        let minimum = digests
            .clone()
            .filter(|digest| previous.is_none_or(|previous| *digest > previous))
            .min()
            .expect("the number of emitted digests is bounded by the exact iterator length");
        let occurrences = digests.clone().filter(|digest| *digest == minimum).count();
        for _ in 0..occurrences {
            minimum.hash(&mut hasher);
        }
        emitted += occurrences;
        previous = Some(minimum);
    }
    hasher.finish()
}

/// Digests a keyed entry from its portable key and the digest of its value.
pub(crate) fn keyed(key: &impl Hash, value: u64) -> u64 {
    let mut hasher = StableHasher::new();
    key.hash(&mut hasher);
    value.hash(&mut hasher);
    hasher.finish()
}

/// Digests an optional value, distinguishing absence from every present value.
fn optional(value: Option<u64>) -> u64 {
    let mut hasher = StableHasher::new();
    match value {
        Some(digest) => {
            1u8.hash(&mut hasher);
            digest.hash(&mut hasher);
        }
        None => 0u8.hash(&mut hasher),
    }
    hasher.finish()
}

/// Digests a value by its stable `Hash` representation.
fn hashed(value: &impl Hash) -> u64 {
    let mut hasher = StableHasher::new();
    value.hash(&mut hasher);
    hasher.finish()
}

/// Digests an anonymous record remainder whose key and value types are
/// `T`-indexed arena ids, using `digest` to canonicalize each one.
fn anonymous_record_remainder<T: Copy>(remainder: &AnonymousRecordRemainder<T>, digest: impl Fn(T) -> u64) -> u64 {
    let mut hasher = StableHasher::new();
    match remainder {
        AnonymousRecordRemainder::Unconstrained { key_type } => {
            0u8.hash(&mut hasher);
            digest(*key_type).hash(&mut hasher);
        }
        AnonymousRecordRemainder::Typed { key_type, value_type } => {
            1u8.hash(&mut hasher);
            digest(*key_type).hash(&mut hasher);
            digest(*value_type).hash(&mut hasher);
        }
    }
    hasher.finish()
}

/// Digests a pack remainder in the scoped (lambda-body) arena.
fn scoped_pack_remainder(remainder: &ScopedPackRemainder, digest: impl Fn(ScopedTypeId) -> u64) -> u64 {
    let mut hasher = StableHasher::new();
    match remainder {
        ScopedPackRemainder::None => 0u8.hash(&mut hasher),
        ScopedPackRemainder::Unconstrained => 1u8.hash(&mut hasher),
        ScopedPackRemainder::Typed(ty) => {
            2u8.hash(&mut hasher);
            digest(*ty).hash(&mut hasher);
        }
    }
    hasher.finish()
}

/// Canonical digest source for one compilation store.
///
/// Type digests are memoized per [`TypeId`]. Type graphs are acyclic because
/// every node is interned after its children, so recursion terminates.
const INLINE_TYPE_DIGEST_CACHE: usize = 64;

pub(crate) struct PortableIdentity<'store> {
    store: &'store TypeStore,
    types: RefCell<HashMap<TypeId, u64>>,
    /// Allocation-free memo used by artifact-import identity reconstruction.
    /// A direct-mapped cache is sufficient here: misses only recompute a pure
    /// digest, while hits avoid repeatedly traversing shared type subgraphs.
    inline_types: RefCell<[Option<(TypeId, u64)>; INLINE_TYPE_DIGEST_CACHE]>,
    memoize_types: bool,
    /// Whether type parameter names are left out of their digests.
    abstract_parameter_names: bool,
}

impl<'store> PortableIdentity<'store> {
    /// Creates a digest source over `store`.
    pub(crate) fn new(store: &'store TypeStore) -> Self {
        Self {
            store,
            types: RefCell::new(HashMap::new()),
            inline_types: RefCell::new([None; INLINE_TYPE_DIGEST_CACHE]),
            memoize_types: true,
            abstract_parameter_names: false,
        }
    }

    /// Creates a scratch-free digest source for allocation-accounted artifact
    /// import. The recomputation must not allocate an untracked memo table.
    pub(crate) fn new_uncached(store: &'store TypeStore) -> Self {
        Self {
            store,
            types: RefCell::new(HashMap::new()),
            inline_types: RefCell::new([None; INLINE_TYPE_DIGEST_CACHE]),
            memoize_types: false,
            abstract_parameter_names: false,
        }
    }

    /// Creates a digest source that ignores type parameter names, so renaming
    /// a parameter does not change any digest taken through it.
    pub(crate) fn alpha_equivalent(store: &'store TypeStore) -> Self {
        Self {
            abstract_parameter_names: true,
            ..Self::new(store)
        }
    }

    /// Creates an uncached digest source that ignores type parameter names,
    /// so artifact import recomputations do not allocate an untracked memo table.
    pub(crate) fn alpha_equivalent_uncached(store: &'store TypeStore) -> Self {
        Self {
            abstract_parameter_names: true,
            ..Self::new_uncached(store)
        }
    }

    /// Digests one canonical type by structure.
    pub(crate) fn ty(&self, id: TypeId) -> u64 {
        let inline_slot = (id.0 as usize) % INLINE_TYPE_DIGEST_CACHE;
        let cached = if self.memoize_types {
            self.types.borrow().get(&id).copied()
        } else {
            self.inline_types.borrow()[inline_slot]
                .filter(|(cached_id, _)| *cached_id == id)
                .map(|(_, digest)| digest)
        };
        if let Some(digest) = cached {
            return digest;
        }
        let digest = match self.store.try_get(id) {
            Some(data) => self.type_data(data),
            None => unresolved("type", id.0),
        };
        if self.memoize_types {
            self.types.borrow_mut().insert(id, digest);
        } else {
            self.inline_types.borrow_mut()[inline_slot] = Some((id, digest));
        }
        digest
    }

    /// Digests one type node, recursing into its children.
    fn type_data(&self, data: &TypeData) -> u64 {
        let mut hasher = StableHasher::new();
        match data {
            TypeData::Never => 0u8.hash(&mut hasher),
            TypeData::Unit => 1u8.hash(&mut hasher),
            TypeData::Any => 33u8.hash(&mut hasher),
            TypeData::ClassObject { declaration } => {
                2u8.hash(&mut hasher);
                declaration.hash(&mut hasher);
            }
            TypeData::Nominal { declaration } => {
                3u8.hash(&mut hasher);
                declaration.hash(&mut hasher);
            }
            TypeData::StaticDomainForm { domain } => {
                4u8.hash(&mut hasher);
                self.static_domain(*domain).hash(&mut hasher);
            }
            TypeData::Applied { origin, arguments } => {
                5u8.hash(&mut hasher);
                self.ty(*origin).hash(&mut hasher);
                self.static_arguments(arguments).hash(&mut hasher);
            }
            TypeData::StaticApplication {
                definition,
                arguments,
                result_kind,
            } => {
                41u8.hash(&mut hasher);
                definition.hash(&mut hasher);
                self.static_arguments(arguments).hash(&mut hasher);
                self.kind(*result_kind).hash(&mut hasher);
            }
            TypeData::ExactCase { variant, enum_type } => {
                6u8.hash(&mut hasher);
                self.variant(*variant).hash(&mut hasher);
                self.ty(*enum_type).hash(&mut hasher);
            }
            TypeData::Union(members) => {
                7u8.hash(&mut hasher);
                unordered(members.iter().map(|member| self.ty(*member))).hash(&mut hasher);
            }
            TypeData::Intersection(members) => {
                46u8.hash(&mut hasher);
                unordered(members.iter().map(|member| self.ty(*member))).hash(&mut hasher);
            }
            TypeData::Tuple(tuple) => {
                8u8.hash(&mut hasher);
                self.tuple_type(tuple).hash(&mut hasher);
            }
            TypeData::Record(row) => {
                9u8.hash(&mut hasher);
                self.record_row(*row).hash(&mut hasher);
            }
            TypeData::Surface(row) => {
                42u8.hash(&mut hasher);
                self.surface_row(*row).hash(&mut hasher);
            }
            TypeData::SurfaceRow(row) => {
                43u8.hash(&mut hasher);
                self.surface_row(*row).hash(&mut hasher);
            }
            TypeData::RecursiveSurface(row) => {
                44u8.hash(&mut hasher);
                self.surface_row(*row).hash(&mut hasher);
            }
            TypeData::SurfaceSelf(binder) => {
                45u8.hash(&mut hasher);
                binder.hash(&mut hasher);
            }
            TypeData::TypePack(elements) => {
                10u8.hash(&mut hasher);
                sequence(elements.iter().map(|element| self.ty(*element))).hash(&mut hasher);
            }
            TypeData::OpenTypePack { fixed, remainder } => {
                47u8.hash(&mut hasher);
                sequence(fixed.iter().map(|element| self.ty(*element))).hash(&mut hasher);
                self.anonymous_tuple_remainder(remainder).hash(&mut hasher);
            }
            TypeData::LabeledTypePack(elements) => {
                11u8.hash(&mut hasher);
                sequence(elements.iter().map(|element| {
                    let mut entry = StableHasher::new();
                    element.label.hash(&mut entry);
                    self.ty(element.element).hash(&mut entry);
                    entry.finish()
                }))
                .hash(&mut hasher);
            }
            TypeData::OpenLabeledTypePack { fixed, remainder } => {
                48u8.hash(&mut hasher);
                sequence(fixed.iter().map(|element| {
                    let mut entry = StableHasher::new();
                    element.label.hash(&mut entry);
                    self.ty(element.element).hash(&mut entry);
                    entry.finish()
                }))
                .hash(&mut hasher);
                self.anonymous_tuple_remainder(remainder).hash(&mut hasher);
            }
            TypeData::CompleteTypePack { positionals, labeled } => {
                12u8.hash(&mut hasher);
                self.ty(*positionals).hash(&mut hasher);
                self.ty(*labeled).hash(&mut hasher);
            }
            TypeData::TypePackConcat(elements) => {
                13u8.hash(&mut hasher);
                sequence(elements.iter().map(|element| self.ty(*element))).hash(&mut hasher);
            }
            TypeData::LabeledTypePackConcat(elements) => {
                14u8.hash(&mut hasher);
                sequence(elements.iter().map(|element| self.ty(*element))).hash(&mut hasher);
            }
            TypeData::TupleFromPacks { positionals, labeled } => {
                15u8.hash(&mut hasher);
                self.ty(*positionals).hash(&mut hasher);
                self.ty(*labeled).hash(&mut hasher);
            }
            TypeData::Pack(pack) => {
                16u8.hash(&mut hasher);
                self.pack_type(pack).hash(&mut hasher);
            }
            TypeData::PackFromPacks { positionals, labeled } => {
                17u8.hash(&mut hasher);
                self.ty(*positionals).hash(&mut hasher);
                self.ty(*labeled).hash(&mut hasher);
            }
            TypeData::CallableFromPacks {
                positionals,
                labeled,
                return_type,
            } => {
                18u8.hash(&mut hasher);
                self.ty(*positionals).hash(&mut hasher);
                self.ty(*labeled).hash(&mut hasher);
                self.ty(*return_type).hash(&mut hasher);
            }
            TypeData::Callable(callable) => {
                19u8.hash(&mut hasher);
                self.callable_type(callable).hash(&mut hasher);
            }
            TypeData::Family(family) => {
                20u8.hash(&mut hasher);
                self.family(*family).hash(&mut hasher);
            }
            TypeData::Parameter(parameter) => {
                21u8.hash(&mut hasher);
                self.type_parameter(*parameter).hash(&mut hasher);
            }
            TypeData::Lambda(lambda) => {
                22u8.hash(&mut hasher);
                self.lambda(*lambda).hash(&mut hasher);
            }
            TypeData::SelfType(term) => {
                23u8.hash(&mut hasher);
                term.hash(&mut hasher);
            }
            TypeData::AssociatedProjection(projection) => {
                24u8.hash(&mut hasher);
                self.ty(projection.subject).hash(&mut hasher);
                self.trait_ref(&projection.trait_ref).hash(&mut hasher);
                projection.requirement.hash(&mut hasher);
            }
            TypeData::TypeMemberProjection(projection) => {
                25u8.hash(&mut hasher);
                self.type_level_projection(projection).hash(&mut hasher);
            }
            TypeData::ConstInt(value) => {
                26u8.hash(&mut hasher);
                value.hash(&mut hasher);
            }
            TypeData::Exact(value) => {
                40u8.hash(&mut hasher);
                self.static_value(*value).hash(&mut hasher);
            }
            TypeData::Existential { trait_ref, associated } => {
                42u8.hash(&mut hasher);
                self.trait_ref(trait_ref).hash(&mut hasher);
                sequence(associated.iter().map(|(requirement, ty)| {
                    let mut pair = StableHasher::new();
                    requirement.hash(&mut pair);
                    self.ty(*ty).hash(&mut pair);
                    pair.finish()
                }))
                .hash(&mut hasher);
            }
            TypeData::StaticData(term) => {
                27u8.hash(&mut hasher);
                self.algebraic_static_term(term).hash(&mut hasher);
            }
            TypeData::TypeForm(kind) => {
                28u8.hash(&mut hasher);
                self.kind(*kind).hash(&mut hasher);
            }
            TypeData::BoundType(level) => {
                29u8.hash(&mut hasher);
                level.hash(&mut hasher);
            }
        }
        hasher.finish()
    }

    /// Digests a tuple's labeled elements, in order, plus both remainders.
    fn tuple_type(&self, tuple: &TupleType) -> u64 {
        let TupleType {
            elements,
            positional_remainder,
            labeled_remainder,
        } = tuple;
        let mut hasher = StableHasher::new();
        sequence(elements.iter().map(|element| self.tuple_element(element))).hash(&mut hasher);
        self.anonymous_tuple_remainder(positional_remainder).hash(&mut hasher);
        self.anonymous_tuple_remainder(labeled_remainder).hash(&mut hasher);
        hasher.finish()
    }

    /// Digests one tuple or pack element: its optional label and its type.
    fn tuple_element(&self, element: &TupleTypeElement) -> u64 {
        let TupleTypeElement { label, ty } = element;
        let mut hasher = StableHasher::new();
        label.hash(&mut hasher);
        self.ty(*ty).hash(&mut hasher);
        hasher.finish()
    }

    /// Digests an anonymous tuple remainder.
    fn anonymous_tuple_remainder(&self, remainder: &AnonymousTupleRemainder) -> u64 {
        let mut hasher = StableHasher::new();
        match remainder {
            AnonymousTupleRemainder::None => 0u8.hash(&mut hasher),
            AnonymousTupleRemainder::Unconstrained => 1u8.hash(&mut hasher),
            AnonymousTupleRemainder::Typed(ty) => {
                2u8.hash(&mut hasher);
                self.ty(*ty).hash(&mut hasher);
            }
        }
        hasher.finish()
    }

    /// Digests a first-class pack type.
    fn pack_type(&self, pack: &PackType) -> u64 {
        let PackType {
            elements,
            positional_remainder,
            labeled_remainder,
        } = pack;
        let mut hasher = StableHasher::new();
        sequence(elements.iter().map(|element| self.tuple_element(element))).hash(&mut hasher);
        self.anonymous_tuple_remainder(positional_remainder).hash(&mut hasher);
        self.anonymous_tuple_remainder(labeled_remainder).hash(&mut hasher);
        hasher.finish()
    }

    /// Digests a callable type: ordered parameters and the return type.
    fn callable_type(&self, callable: &CallableType) -> u64 {
        let CallableType { parameters, return_type } = callable;
        let mut hasher = StableHasher::new();
        sequence(parameters.iter().map(|parameter| {
            let CallableParameterType { label, ty, rest, rest_value } = parameter;
            let mut entry = StableHasher::new();
            label.hash(&mut entry);
            self.ty(*ty).hash(&mut entry);
            rest.hash(&mut entry);
            if let Some(role) = rest_value {
                role.hash(&mut entry);
            }
            entry.finish()
        }))
        .hash(&mut hasher);
        self.ty(*return_type).hash(&mut hasher);
        hasher.finish()
    }

    /// Digests a static domain. An id missing from the store is hashed raw:
    /// that mismatch fails closed instead of matching by accident.
    pub(crate) fn static_domain(&self, id: StaticDomainId) -> u64 {
        match self.store.static_domain(id) {
            Some(domain) => {
                let mut hasher = StableHasher::new();
                match domain {
                    StaticDomainData::ConstInt => 0u8.hash(&mut hasher),
                    StaticDomainData::Nominal { declaration } => {
                        1u8.hash(&mut hasher);
                        declaration.hash(&mut hasher);
                    }
                    StaticDomainData::Associated { declaration, owner_arguments } => {
                        2u8.hash(&mut hasher);
                        declaration.hash(&mut hasher);
                        self.static_arguments(owner_arguments).hash(&mut hasher);
                    }
                }
                hasher.finish()
            }
            None => unresolved("static domain", id.0),
        }
    }

    /// Digests a static algebraic constructor.
    pub(crate) fn static_constructor(&self, id: AlgebraicStaticConstructorId) -> u64 {
        match self.store.static_constructor(id) {
            Some(constructor) => {
                let AlgebraicStaticConstructorData {
                    domain,
                    declaration,
                    case_name,
                    parameter_kinds,
                } = constructor;
                let mut hasher = StableHasher::new();
                self.static_domain(*domain).hash(&mut hasher);
                declaration.hash(&mut hasher);
                case_name.hash(&mut hasher);
                sequence(parameter_kinds.iter().map(|kind| self.kind(*kind))).hash(&mut hasher);
                hasher.finish()
            }
            None => unresolved("static constructor", id.0),
        }
    }

    /// Digests a static algebraic term.
    fn algebraic_static_term(&self, term: &AlgebraicStaticTerm) -> u64 {
        let AlgebraicStaticTerm {
            domain,
            constructor,
            arguments,
        } = term;
        let mut hasher = StableHasher::new();
        self.static_domain(*domain).hash(&mut hasher);
        self.static_constructor(*constructor).hash(&mut hasher);
        self.static_arguments(arguments).hash(&mut hasher);
        hasher.finish()
    }

    /// Digests an ordered list of static arguments.
    pub(crate) fn static_arguments(&self, arguments: &[StaticArgument]) -> u64 {
        sequence(arguments.iter().map(|argument| self.static_argument(argument)))
    }

    /// Digests one static argument by its category and canonical content.
    pub(crate) fn static_argument(&self, argument: &StaticArgument) -> u64 {
        let mut hasher = StableHasher::new();
        match argument {
            StaticArgument::Term(ty) => {
                0u8.hash(&mut hasher);
                self.ty(*ty).hash(&mut hasher);
            }
            StaticArgument::RecordRow(row) => {
                1u8.hash(&mut hasher);
                self.record_row(*row).hash(&mut hasher);
            }
            StaticArgument::DynamicType => 2u8.hash(&mut hasher),
            StaticArgument::Value(value) => {
                3u8.hash(&mut hasher);
                self.static_value(*value).hash(&mut hasher);
            }
        }
        hasher.finish()
    }

    /// Digests one canonical static value in the paired store.
    pub(crate) fn static_value(&self, id: crate::static_value::StaticValueId) -> u64 {
        use crate::static_value::StaticValueData;

        let Some(data) = self.store.value_data(id) else {
            return unresolved("static value", id.raw());
        };
        let mut hasher = StableHasher::new();
        match data {
            StaticValueData::Unit => 0u8.hash(&mut hasher),
            StaticValueData::Bool(value) => {
                1u8.hash(&mut hasher);
                value.hash(&mut hasher);
            }
            StaticValueData::Char(value) => {
                2u8.hash(&mut hasher);
                value.hash(&mut hasher);
            }
            StaticValueData::Int(value) => {
                3u8.hash(&mut hasher);
                value.hash(&mut hasher);
            }
            StaticValueData::Float(value) => {
                4u8.hash(&mut hasher);
                value.hash(&mut hasher);
            }
            StaticValueData::Range(value) => {
                18u8.hash(&mut hasher);
                value.hash(&mut hasher);
            }
            StaticValueData::String(sid) => match self.store.values().get_string(*sid) {
                Some(text) => {
                    5u8.hash(&mut hasher);
                    text.hash(&mut hasher);
                }
                None => return unresolved("static string", sid.raw()),
            },
            StaticValueData::Symbol(sid) => match self.store.values().get_symbol(*sid) {
                Some(text) => {
                    6u8.hash(&mut hasher);
                    text.hash(&mut hasher);
                }
                None => return unresolved("static symbol", sid.raw()),
            },
            StaticValueData::SelectorPattern(pattern) => {
                16u8.hash(&mut hasher);
                pattern.encode().hash(&mut hasher);
            }
            StaticValueData::Type(ty) => {
                7u8.hash(&mut hasher);
                self.ty(*ty).hash(&mut hasher);
            }
            StaticValueData::TestCarrier(ty) => {
                17u8.hash(&mut hasher);
                self.ty(*ty).hash(&mut hasher);
            }
            StaticValueData::Tuple(tid) => {
                let values = self.store.values();
                let (Ok(positionals), Ok(labeled)) = (values.tuple_positionals(*tid), values.tuple_labeled(*tid)) else {
                    return unresolved("static tuple", tid.raw());
                };
                // Keep the historical positional-only digest. Labeled values
                // have a distinct domain and ordered label/value identity.
                if labeled.is_empty() {
                    8u8.hash(&mut hasher);
                } else {
                    19u8.hash(&mut hasher);
                }
                sequence(positionals.iter().map(|elem| self.static_value(elem.value_id()))).hash(&mut hasher);
                if !labeled.is_empty() {
                    let mut entries = Vec::with_capacity(labeled.len());
                    for (label, elem) in labeled {
                        let Some(label) = values.get_symbol(label) else {
                            return unresolved("static tuple label", tid.raw());
                        };
                        entries.push(hashed(&(label, self.static_value(elem.value_id()))));
                    }
                    sequence(entries).hash(&mut hasher);
                }
            }
            StaticValueData::Data(did) => match self.store.values().get_data(*did) {
                Ok(data) => {
                    9u8.hash(&mut hasher);
                    data.owner.hash(&mut hasher);
                    data.constructor.hash(&mut hasher);
                    self.ty(data.result_type).hash(&mut hasher);
                    sequence(data.components.iter().map(|(name, elem)| {
                        let mut entry = StableHasher::new();
                        name.hash(&mut entry);
                        self.static_value(elem.value_id()).hash(&mut entry);
                        entry.finish()
                    }))
                    .hash(&mut hasher);
                }
                Err(_) => return unresolved("static data", did.raw()),
            },
            StaticValueData::Variant(vid) => match self.store.values().get_variant(*vid) {
                Ok(variant) => {
                    10u8.hash(&mut hasher);
                    variant.variant.hash(&mut hasher);
                    self.ty(variant.result_type).hash(&mut hasher);
                    sequence(variant.fields.iter().map(|(label, elem)| {
                        let mut entry = StableHasher::new();
                        label.hash(&mut entry);
                        self.static_value(elem.value_id()).hash(&mut entry);
                        entry.finish()
                    }))
                    .hash(&mut hasher);
                }
                Err(_) => return unresolved("static variant", vid.raw()),
            },
            StaticValueData::Sequence(_)
            | StaticValueData::Record(_)
            | StaticValueData::Pack(_)
            | StaticValueData::LayoutSlot(_)
            | StaticValueData::BoundFamily(_) => {
                return unresolved("static value", id.raw());
            }
        }
        hasher.finish()
    }

    /// Digests a record row: its canonically ordered fields and its tail.
    pub(crate) fn record_row(&self, id: RecordRowId) -> u64 {
        let RecordRowData { fields, tail } = self.store.record_row(id);
        let mut hasher = StableHasher::new();
        sequence(fields.iter().map(|field| self.record_field(field))).hash(&mut hasher);
        self.record_row_tail(tail).hash(&mut hasher);
        hasher.finish()
    }

    /// Digests one record field, keyed by its canonical field key.
    fn record_field(&self, field: &RecordRowField) -> u64 {
        let RecordRowField { key, ty, presence } = field;
        let mut hasher = StableHasher::new();
        key.hash(&mut hasher);
        self.ty(*ty).hash(&mut hasher);
        presence.hash(&mut hasher);
        hasher.finish()
    }

    /// Digests a record row tail.
    fn record_row_tail(&self, tail: &RecordRowTail) -> u64 {
        let mut hasher = StableHasher::new();
        match tail {
            RecordRowTail::Closed => 0u8.hash(&mut hasher),
            RecordRowTail::Anonymous(remainder) => {
                1u8.hash(&mut hasher);
                anonymous_record_remainder(remainder, |ty| self.ty(ty)).hash(&mut hasher);
            }
            RecordRowTail::Parameter(parameter) => {
                2u8.hash(&mut hasher);
                self.type_parameter(*parameter).hash(&mut hasher);
            }
            RecordRowTail::Projection(ty) => {
                3u8.hash(&mut hasher);
                self.ty(*ty).hash(&mut hasher);
            }
        }
        hasher.finish()
    }

    fn surface_row(&self, id: crate::types::id::SurfaceRowId) -> u64 {
        let mut hasher = StableHasher::new();
        let row = self.store.surface_row(id);
        sequence(row.entries.iter().map(|entry| {
            let mut h = StableHasher::new();
            entry.selector.hash(&mut h);
            entry.optional.hash(&mut h);
            sequence(entry.arms.iter().map(|arm| {
                let mut ah = StableHasher::new();
                self.ty(arm.signature).hash(&mut ah);
                arm.is_final.hash(&mut ah);
                arm.routable.hash(&mut ah);
                ah.finish()
            }))
            .hash(&mut h);
            h.finish()
        }))
        .hash(&mut hasher);
        sequence(row.rest_entries.iter().map(|entry| {
            let mut h = StableHasher::new();
            match &entry.domain {
                telos_common::selector::SurfaceRestDomain::LegacyPattern(pattern) => pattern.hash(&mut h),
                domain => domain.hash(&mut h),
            }
            entry.optional.hash(&mut h);
            sequence(entry.arms.iter().map(|arm| {
                let mut ah = StableHasher::new();
                self.ty(arm.signature).hash(&mut ah);
                arm.is_final.hash(&mut ah);
                arm.routable.hash(&mut ah);
                ah.finish()
            }))
            .hash(&mut h);
            h.finish()
        }))
        .hash(&mut hasher);
        match &row.tail {
            crate::types::row::SurfaceRowTail::Closed => 0u8.hash(&mut hasher),
            crate::types::row::SurfaceRowTail::Open => 1u8.hash(&mut hasher),
            crate::types::row::SurfaceRowTail::Parameter(parameter) => {
                2u8.hash(&mut hasher);
                self.type_parameter(*parameter).hash(&mut hasher);
            }
            crate::types::row::SurfaceRowTail::Projection(ty) => {
                3u8.hash(&mut hasher);
                self.ty(*ty).hash(&mut hasher);
            }
        }
        hasher.finish()
    }

    /// Digests a kind by its structure.
    pub(crate) fn kind(&self, id: KindId) -> u64 {
        let mut hasher = StableHasher::new();
        match self.store.get_kind(id) {
            KindData::Type => 0u8.hash(&mut hasher),
            KindData::SelectorRow => 10u8.hash(&mut hasher),
            KindData::Row { field } => {
                1u8.hash(&mut hasher);
                self.ty(*field).hash(&mut hasher);
            }
            KindData::PackRepr { lane, element } => {
                let tag = match lane {
                    PackLane::Positional => 2u8,
                    PackLane::Labeled => 3u8,
                    PackLane::Complete => 4u8,
                };
                tag.hash(&mut hasher);
                self.ty(*element).hash(&mut hasher);
            }
            KindData::Arrow { parameters, result } => {
                5u8.hash(&mut hasher);
                sequence(parameters.iter().map(|p| {
                    let mut p_hasher = StableHasher::new();
                    (p.mode as u8).hash(&mut p_hasher);
                    self.ty(p.element).hash(&mut p_hasher);
                    p_hasher.finish()
                }))
                .hash(&mut hasher);
                self.ty(*result).hash(&mut hasher);
            }
            KindData::StaticDomain(domain) => {
                6u8.hash(&mut hasher);
                self.static_domain(*domain).hash(&mut hasher);
            }
            KindData::Bound { level } => {
                7u8.hash(&mut hasher);
                level.hash(&mut hasher);
            }
            KindData::Parameter(p) => {
                8u8.hash(&mut hasher);
                p.index().hash(&mut hasher);
            }
        }
        hasher.finish()
    }

    /// Digests a type parameter by owner, position, name, kind, variance, and
    /// mode. The declaration span is excluded.
    pub(crate) fn type_parameter(&self, id: TypeParameterId) -> u64 {
        match self.store.try_type_parameter(id) {
            Some(parameter) => {
                let TypeParameterData {
                    owner,
                    index,
                    name,
                    kind,
                    value_classifier,
                    variance,
                    mode,
                    source: _,
                } = parameter;
                let mut hasher = StableHasher::new();
                owner.hash(&mut hasher);
                index.hash(&mut hasher);
                if !self.abstract_parameter_names {
                    name.hash(&mut hasher);
                }
                self.kind(*kind).hash(&mut hasher);
                optional(value_classifier.map(|ty| self.ty(ty))).hash(&mut hasher);
                variance.hash(&mut hasher);
                mode.hash(&mut hasher);
                hasher.finish()
            }
            None => unresolved("type parameter", id.0),
        }
    }

    /// Digests a family: its members in canonical operation order.
    fn family(&self, id: FamilyTypeId) -> u64 {
        let FamilyType { members } = self.store.get_family(id);
        sequence(members.iter().map(|member| self.family_member(member)))
    }

    /// Digests one family member.
    fn family_member(&self, member: &FamilyMemberType) -> u64 {
        let FamilyMemberType { operation, member_kind, ty } = member;
        let mut hasher = StableHasher::new();
        operation.hash(&mut hasher);
        member_kind.hash(&mut hasher);
        self.ty(*ty).hash(&mut hasher);
        hasher.finish()
    }

    /// Digests a type lambda: parameter kinds and modes, body, and result kind.
    fn lambda(&self, id: TypeLambdaId) -> u64 {
        let TypeLambdaData {
            parameter_kinds,
            parameter_modes,
            body,
            result_kind,
        } = self.store.arena().get_lambda(id);
        let mut hasher = StableHasher::new();
        sequence(parameter_kinds.iter().map(|kind| self.kind(*kind))).hash(&mut hasher);
        parameter_modes.hash(&mut hasher);
        self.scoped(*body).hash(&mut hasher);
        self.kind(*result_kind).hash(&mut hasher);
        hasher.finish()
    }

    /// Digests a scoped type node inside a lambda body.
    fn scoped(&self, id: ScopedTypeId) -> u64 {
        let mut hasher = StableHasher::new();
        match self.store.arena().get_scoped(id) {
            ScopedTypeData::Bound { depth, index } => {
                0u8.hash(&mut hasher);
                depth.hash(&mut hasher);
                index.hash(&mut hasher);
            }
            ScopedTypeData::Free(ty) => {
                1u8.hash(&mut hasher);
                self.ty(*ty).hash(&mut hasher);
            }
            ScopedTypeData::Applied { origin, arguments } => {
                2u8.hash(&mut hasher);
                self.scoped(*origin).hash(&mut hasher);
                sequence(arguments.iter().map(|argument| self.scoped(*argument))).hash(&mut hasher);
            }
            ScopedTypeData::StaticApplication {
                definition,
                arguments,
                result_kind,
            } => {
                20u8.hash(&mut hasher);
                definition.hash(&mut hasher);
                sequence(arguments.iter().map(|argument| match argument {
                    crate::types::type_lambda::ScopedStaticArgument::Term(ty) => hashed(&(0u8, self.scoped(*ty))),
                    crate::types::type_lambda::ScopedStaticArgument::RecordRow(row) => hashed(&(1u8, self.record_row(*row))),
                    crate::types::type_lambda::ScopedStaticArgument::DynamicType => hashed(&2u8),
                    crate::types::type_lambda::ScopedStaticArgument::Value(value) => hashed(&(3u8, self.static_value(*value))),
                }))
                .hash(&mut hasher);
                self.kind(*result_kind).hash(&mut hasher);
            }
            ScopedTypeData::Union(members) => {
                3u8.hash(&mut hasher);
                unordered(members.iter().map(|member| self.scoped(*member))).hash(&mut hasher);
            }
            ScopedTypeData::Tuple(elements) => {
                4u8.hash(&mut hasher);
                sequence(elements.iter().map(|element| self.scoped_tuple_element(element))).hash(&mut hasher);
            }
            ScopedTypeData::Record(fields) => {
                5u8.hash(&mut hasher);
                sequence(fields.iter().map(|field| self.scoped_record_field(field))).hash(&mut hasher);
            }
            ScopedTypeData::OpenRecord(record) => {
                6u8.hash(&mut hasher);
                self.scoped_open_record(record).hash(&mut hasher);
            }
            ScopedTypeData::RecordRow(row) => {
                7u8.hash(&mut hasher);
                self.scoped_record_row(row).hash(&mut hasher);
            }
            ScopedTypeData::Callable(callable) => {
                8u8.hash(&mut hasher);
                self.scoped_callable(callable).hash(&mut hasher);
            }
            ScopedTypeData::OpenTuple(tuple) => {
                25u8.hash(&mut hasher);
                self.scoped_pack(tuple).hash(&mut hasher);
            }
            ScopedTypeData::Pack(pack) => {
                9u8.hash(&mut hasher);
                self.scoped_pack(pack).hash(&mut hasher);
            }
            ScopedTypeData::TypePack(elements) => {
                10u8.hash(&mut hasher);
                sequence(elements.iter().map(|element| self.scoped(*element))).hash(&mut hasher);
            }
            ScopedTypeData::OpenTypePack { fixed, remainder } => {
                26u8.hash(&mut hasher);
                sequence(fixed.iter().map(|element| self.scoped(*element))).hash(&mut hasher);
                scoped_pack_remainder(remainder, |ty| self.scoped(ty)).hash(&mut hasher);
            }
            ScopedTypeData::LabeledTypePack(elements) => {
                11u8.hash(&mut hasher);
                sequence(elements.iter().map(|element| self.scoped_labeled_pack_element(element))).hash(&mut hasher);
            }
            ScopedTypeData::OpenLabeledTypePack { fixed, remainder } => {
                27u8.hash(&mut hasher);
                sequence(fixed.iter().map(|element| self.scoped_labeled_pack_element(element))).hash(&mut hasher);
                scoped_pack_remainder(remainder, |ty| self.scoped(ty)).hash(&mut hasher);
            }
            ScopedTypeData::CompleteTypePack { positionals, labeled } => {
                12u8.hash(&mut hasher);
                self.scoped(*positionals).hash(&mut hasher);
                self.scoped(*labeled).hash(&mut hasher);
            }
            ScopedTypeData::TypePackConcat(elements) => {
                13u8.hash(&mut hasher);
                sequence(elements.iter().map(|element| self.scoped(*element))).hash(&mut hasher);
            }
            ScopedTypeData::LabeledTypePackConcat(elements) => {
                14u8.hash(&mut hasher);
                sequence(elements.iter().map(|element| self.scoped(*element))).hash(&mut hasher);
            }
            ScopedTypeData::TupleFromPacks { positionals, labeled } => {
                15u8.hash(&mut hasher);
                self.scoped(*positionals).hash(&mut hasher);
                self.scoped(*labeled).hash(&mut hasher);
            }
            ScopedTypeData::PackFromPacks { positionals, labeled } => {
                16u8.hash(&mut hasher);
                self.scoped(*positionals).hash(&mut hasher);
                self.scoped(*labeled).hash(&mut hasher);
            }
            ScopedTypeData::CallableFromPacks {
                positionals,
                labeled,
                return_type,
            } => {
                17u8.hash(&mut hasher);
                self.scoped(*positionals).hash(&mut hasher);
                self.scoped(*labeled).hash(&mut hasher);
                self.scoped(*return_type).hash(&mut hasher);
            }
            ScopedTypeData::PackProjection { subject, lane } => {
                18u8.hash(&mut hasher);
                self.scoped(*subject).hash(&mut hasher);
                lane.hash(&mut hasher);
            }
            ScopedTypeData::TypeMemberProjection(proj) => {
                20u8.hash(&mut hasher);
                match proj.subject {
                    crate::types::type_lambda::ScopedProjectionSubject::Type(ty) => {
                        0u8.hash(&mut hasher);
                        self.scoped(ty).hash(&mut hasher);
                    }
                    crate::types::type_lambda::ScopedProjectionSubject::RecordRow(row) => {
                        1u8.hash(&mut hasher);
                        self.scoped(row).hash(&mut hasher);
                    }
                }
                proj.selector.hash(&mut hasher);
                sequence(proj.arguments.iter().map(|arg| match arg {
                    crate::types::type_lambda::ScopedTypeMemberArgument::Type(ty) => hashed(&(0u8, self.scoped(*ty))),
                    crate::types::type_lambda::ScopedTypeMemberArgument::Const(val) => hashed(&(1u8, val)),
                    crate::types::type_lambda::ScopedTypeMemberArgument::RecordRow(row) => hashed(&(2u8, self.scoped(*row))),
                }))
                .hash(&mut hasher);
                if let Some(source) = &proj.source_declaration {
                    source.owner.module.project.hash(&mut hasher);
                    source.owner.module.path.hash(&mut hasher);
                    source.owner.name.hash(&mut hasher);
                    source.selector.hash(&mut hasher);
                }
                if let Some(viewer) = &proj.viewer {
                    1u8.hash(&mut hasher);
                    viewer.hash(&mut hasher);
                } else {
                    0u8.hash(&mut hasher);
                }
                self.kind(proj.result_kind).hash(&mut hasher);
            }
            ScopedTypeData::Surface(row) => {
                21u8.hash(&mut hasher);
                self.scoped_surface_row(row).hash(&mut hasher);
            }
            ScopedTypeData::SurfaceRow(row) => {
                22u8.hash(&mut hasher);
                self.scoped_surface_row(row).hash(&mut hasher);
            }
            ScopedTypeData::RecursiveSurface(row) => {
                23u8.hash(&mut hasher);
                self.scoped_surface_row(row).hash(&mut hasher);
            }
            ScopedTypeData::SurfaceSelf(binder) => {
                24u8.hash(&mut hasher);
                binder.hash(&mut hasher);
            }
            ScopedTypeData::ExactCase { variant, enum_type } => {
                25u8.hash(&mut hasher);
                self.variant(*variant).hash(&mut hasher);
                self.scoped(*enum_type).hash(&mut hasher);
            }
            ScopedTypeData::Lambda(lambda) => {
                19u8.hash(&mut hasher);
                self.lambda(*lambda).hash(&mut hasher);
            }
        }
        hasher.finish()
    }

    fn scoped_surface_row(&self, row: &crate::types::type_lambda::ScopedSurfaceRow) -> u64 {
        let mut hasher = StableHasher::new();
        sequence(row.entries.iter().map(|e| {
            let mut h = StableHasher::new();
            e.selector.hash(&mut h);
            e.optional.hash(&mut h);
            sequence(e.arms.iter().map(|a| hashed(&(self.scoped(a.signature), a.is_final, a.routable)))).hash(&mut h);
            h.finish()
        }))
        .hash(&mut hasher);
        sequence(row.rest_entries.iter().map(|e| {
            let mut h = StableHasher::new();
            match &e.domain {
                telos_common::selector::SurfaceRestDomain::LegacyPattern(pattern) => pattern.hash(&mut h),
                domain => domain.hash(&mut h),
            }
            e.optional.hash(&mut h);
            sequence(e.arms.iter().map(|a| hashed(&(self.scoped(a.signature), a.is_final, a.routable)))).hash(&mut h);
            h.finish()
        }))
        .hash(&mut hasher);
        match row.tail {
            crate::types::type_lambda::ScopedSurfaceRowTail::Closed => 0u8.hash(&mut hasher),
            crate::types::type_lambda::ScopedSurfaceRowTail::Open => 1u8.hash(&mut hasher),
            crate::types::type_lambda::ScopedSurfaceRowTail::Bound { depth, index } => (2u8, depth, index).hash(&mut hasher),
            crate::types::type_lambda::ScopedSurfaceRowTail::FreeParameter(p) => (3u8, self.type_parameter(p)).hash(&mut hasher),
            crate::types::type_lambda::ScopedSurfaceRowTail::Projection(ty) => (4u8, self.scoped(ty)).hash(&mut hasher),
        }
        hasher.finish()
    }

    /// Digests a scoped tuple element.
    fn scoped_tuple_element(&self, element: &ScopedTupleElement) -> u64 {
        let ScopedTupleElement { label, ty } = element;
        let mut hasher = StableHasher::new();
        label.hash(&mut hasher);
        self.scoped(*ty).hash(&mut hasher);
        hasher.finish()
    }

    /// Digests a scoped record field.
    fn scoped_record_field(&self, field: &ScopedRecordField) -> u64 {
        let ScopedRecordField { key, ty, presence } = field;
        let mut hasher = StableHasher::new();
        key.hash(&mut hasher);
        self.scoped(*ty).hash(&mut hasher);
        presence.hash(&mut hasher);
        hasher.finish()
    }

    /// Digests an open scoped record.
    fn scoped_open_record(&self, record: &ScopedOpenRecord) -> u64 {
        let ScopedOpenRecord { fields, tail } = record;
        let mut hasher = StableHasher::new();
        sequence(fields.iter().map(|field| self.scoped_record_field(field))).hash(&mut hasher);
        match tail {
            ScopedRecordTail::Bound { depth, index } => {
                0u8.hash(&mut hasher);
                depth.hash(&mut hasher);
                index.hash(&mut hasher);
            }
            ScopedRecordTail::FreeParameter(parameter) => {
                1u8.hash(&mut hasher);
                self.type_parameter(*parameter).hash(&mut hasher);
            }
            ScopedRecordTail::Anonymous(remainder) => {
                2u8.hash(&mut hasher);
                anonymous_record_remainder(remainder, |ty| self.scoped(ty)).hash(&mut hasher);
            }
        }
        hasher.finish()
    }

    /// Digests a scoped record row.
    fn scoped_record_row(&self, row: &ScopedRecordRow) -> u64 {
        let ScopedRecordRow { fields, tail } = row;
        let mut hasher = StableHasher::new();
        sequence(fields.iter().map(|field| self.scoped_record_field(field))).hash(&mut hasher);
        match tail {
            ScopedRecordRowTail::Closed => 0u8.hash(&mut hasher),
            ScopedRecordRowTail::Anonymous(remainder) => {
                1u8.hash(&mut hasher);
                anonymous_record_remainder(remainder, |ty| self.scoped(ty)).hash(&mut hasher);
            }
            ScopedRecordRowTail::Bound { depth, index } => {
                2u8.hash(&mut hasher);
                depth.hash(&mut hasher);
                index.hash(&mut hasher);
            }
            ScopedRecordRowTail::FreeParameter(parameter) => {
                3u8.hash(&mut hasher);
                self.type_parameter(*parameter).hash(&mut hasher);
            }
            ScopedRecordRowTail::Projection(ty) => {
                4u8.hash(&mut hasher);
                self.ty(*ty).hash(&mut hasher);
            }
        }
        hasher.finish()
    }

    /// Digests a scoped callable type.
    fn scoped_callable(&self, callable: &ScopedCallableType) -> u64 {
        let ScopedCallableType { parameters, return_type } = callable;
        let mut hasher = StableHasher::new();
        sequence(parameters.iter().map(|parameter| {
            let ScopedCallableParameter { label, ty, rest, rest_value } = parameter;
            let mut entry = StableHasher::new();
            label.hash(&mut entry);
            self.scoped(*ty).hash(&mut entry);
            match rest {
                telos_ast::ast::RestMode::None => false.hash(&mut entry),
                telos_ast::ast::RestMode::Positional => true.hash(&mut entry),
                telos_ast::ast::RestMode::Labeled => 2u8.hash(&mut entry),
                telos_ast::ast::RestMode::Complete => 3u8.hash(&mut entry),
            }
            if let Some(role) = rest_value {
                role.hash(&mut entry);
            }
            entry.finish()
        }))
        .hash(&mut hasher);
        self.scoped(*return_type).hash(&mut hasher);
        hasher.finish()
    }

    /// Digests a scoped pack type.
    fn scoped_pack(&self, pack: &ScopedPackType) -> u64 {
        let ScopedPackType {
            elements,
            positional_remainder,
            labeled_remainder,
        } = pack;
        let mut hasher = StableHasher::new();
        sequence(elements.iter().map(|element| self.scoped_tuple_element(element))).hash(&mut hasher);
        scoped_pack_remainder(positional_remainder, |ty| self.scoped(ty)).hash(&mut hasher);
        scoped_pack_remainder(labeled_remainder, |ty| self.scoped(ty)).hash(&mut hasher);
        hasher.finish()
    }

    /// Digests a scoped labeled pack element.
    fn scoped_labeled_pack_element(&self, element: &ScopedLabeledTypePackElement) -> u64 {
        let ScopedLabeledTypePackElement { label, element } = element;
        let mut hasher = StableHasher::new();
        label.hash(&mut hasher);
        self.scoped(*element).hash(&mut hasher);
        hasher.finish()
    }

    /// Digests a variant identity. Variant ids are arena-relative, so the
    /// stable identity is looked up and hashed.
    fn variant(&self, id: VariantTypeId) -> u64 {
        hashed(self.store.variant_identity(id))
    }

    /// Digests a trait reference: its declaration and canonical arguments.
    pub(crate) fn trait_ref(&self, trait_ref: &TraitRef) -> u64 {
        let TraitRef { declaration, arguments } = trait_ref;
        let mut hasher = StableHasher::new();
        declaration.hash(&mut hasher);
        sequence(arguments.iter().map(|argument| self.ty(*argument))).hash(&mut hasher);
        hasher.finish()
    }

    /// Digests a type-level projection.
    fn type_level_projection(&self, projection: &TypeLevelProjection) -> u64 {
        let TypeLevelProjection {
            subject,
            selector,
            arguments,
            source_declaration,
            viewer,
        } = projection;
        let mut hasher = StableHasher::new();
        match subject {
            ProjectionSubject::Type(ty) => {
                0u8.hash(&mut hasher);
                self.ty(*ty).hash(&mut hasher);
            }
            ProjectionSubject::RecordRow(row) => {
                1u8.hash(&mut hasher);
                self.record_row(*row).hash(&mut hasher);
            }
        }
        selector.hash(&mut hasher);
        sequence(arguments.iter().map(|argument| match argument {
            TypeMemberArgument::Type(ty) => {
                let mut entry = StableHasher::new();
                0u8.hash(&mut entry);
                self.ty(*ty).hash(&mut entry);
                entry.finish()
            }
            TypeMemberArgument::Const(value) => hashed(&(1u8, value)),
            TypeMemberArgument::RecordRow(row) => {
                let mut entry = StableHasher::new();
                2u8.hash(&mut entry);
                self.record_row(*row).hash(&mut entry);
                entry.finish()
            }
        }))
        .hash(&mut hasher);
        source_declaration.hash(&mut hasher);
        viewer.hash(&mut hasher);
        hasher.finish()
    }

    /// Digests a type term: a canonical type, a `Self` term, or an inference
    /// variable. Inference variables should not reach a plan; hashing the raw
    /// id keeps any that do from matching by accident.
    pub(crate) fn type_term(&self, term: &TypeTerm) -> u64 {
        let mut hasher = StableHasher::new();
        match term {
            TypeTerm::Canonical(ty) => {
                0u8.hash(&mut hasher);
                self.ty(*ty).hash(&mut hasher);
            }
            TypeTerm::SelfType(self_term) => {
                1u8.hash(&mut hasher);
                self_term.hash(&mut hasher);
            }
            TypeTerm::Infer(variable) => {
                2u8.hash(&mut hasher);
                variable.hash(&mut hasher);
            }
        }
        hasher.finish()
    }

    /// Digests a generic signature. Parameter order is the declaration order.
    /// Constraints are a conjunction, so they hash as a multiset.
    pub(crate) fn generic_signature(&self, signature: &GenericSignature) -> u64 {
        let GenericSignature {
            owner,
            parameters,
            parameter_kinds,
            parameter_kind_shapes,
            parameter_variances,
            parameter_modes,
            constraint_shapes,
            constraints,
        } = signature;
        let mut hasher = StableHasher::new();
        owner.hash(&mut hasher);
        sequence(parameters.iter().map(|parameter| self.type_parameter(*parameter))).hash(&mut hasher);
        sequence(parameter_kinds.iter().map(|kind| self.kind(*kind))).hash(&mut hasher);
        parameter_kind_shapes.hash(&mut hasher);
        parameter_variances.hash(&mut hasher);
        parameter_modes.hash(&mut hasher);
        constraint_shapes.hash(&mut hasher);
        unordered(constraints.iter().map(|constraint| self.generic_constraint(constraint))).hash(&mut hasher);
        hasher.finish()
    }

    /// Digests a generic binder header, ensuring all parameters and kinds are hashed portably.
    #[expect(dead_code, reason = "reserved for stable identity encoding of generic binder headers")]
    pub(crate) fn generic_binder_header(&self, header: &GenericBinderHeader) -> u64 {
        let GenericBinderHeader {
            owner,
            parameters,
            parameter_kinds,
            parameter_variances,
            parameter_modes,
        } = header;
        let mut hasher = StableHasher::new();
        owner.hash(&mut hasher);
        sequence(parameters.iter().map(|parameter| self.type_parameter(*parameter))).hash(&mut hasher);
        sequence(parameter_kinds.iter().map(|kind| self.kind(*kind))).hash(&mut hasher);
        parameter_variances.hash(&mut hasher);
        parameter_modes.hash(&mut hasher);
        hasher.finish()
    }

    /// Digests one generic constraint.
    pub(crate) fn generic_constraint(&self, constraint: &GenericConstraint) -> u64 {
        let mut hasher = StableHasher::new();
        match constraint {
            GenericConstraint::Subtype { lower, upper } => {
                0u8.hash(&mut hasher);
                self.type_term(lower).hash(&mut hasher);
                self.type_term(upper).hash(&mut hasher);
            }
            GenericConstraint::Equivalent { left, right } => {
                1u8.hash(&mut hasher);
                let (left, right) = (self.type_term(left), self.type_term(right));
                left.min(right).hash(&mut hasher);
                left.max(right).hash(&mut hasher);
            }
            GenericConstraint::Conforms { subject, trait_ref } => {
                2u8.hash(&mut hasher);
                self.type_term(subject).hash(&mut hasher);
                self.trait_ref(trait_ref).hash(&mut hasher);
            }
        }
        hasher.finish()
    }

    /// Digests a declared type fact. The declaration basis is part of the fact.
    fn declared_type_fact(&self, fact: &DeclaredTypeFact) -> u64 {
        let DeclaredTypeFact { state, basis } = fact;
        let mut hasher = StableHasher::new();
        match state {
            DeclaredTypeState::Known(term) => {
                0u8.hash(&mut hasher);
                self.type_term(term).hash(&mut hasher);
            }
            DeclaredTypeState::Dynamic(reason) => {
                1u8.hash(&mut hasher);
                reason.hash(&mut hasher);
            }
            DeclaredTypeState::Unknown(reason) => {
                2u8.hash(&mut hasher);
                reason.hash(&mut hasher);
            }
        }
        basis.hash(&mut hasher);
        hasher.finish()
    }

    /// Digests type knowledge. Evidence provenance is excluded: it names
    /// source ranges and descriptions rather than the type relation.
    pub(crate) fn type_knowledge(&self, knowledge: &TypeKnowledge) -> u64 {
        let mut hasher = StableHasher::new();
        match knowledge {
            TypeKnowledge::Known(evidence) => {
                0u8.hash(&mut hasher);
                self.ty(evidence.ty()).hash(&mut hasher);
                evidence.status().hash(&mut hasher);
                evidence.origin().hash(&mut hasher);
            }
            TypeKnowledge::Unknown(reason) => {
                1u8.hash(&mut hasher);
                reason.hash(&mut hasher);
            }
            TypeKnowledge::Dynamic(reason) => {
                2u8.hash(&mut hasher);
                reason.hash(&mut hasher);
            }
        }
        hasher.finish()
    }

    /// Digests a parameter contract.
    fn parameter_contract(&self, contract: &ParameterContract) -> u64 {
        let mut hasher = StableHasher::new();
        match contract {
            ParameterContract::Fixed(fact) => {
                0u8.hash(&mut hasher);
                self.declared_type_fact(fact).hash(&mut hasher);
            }
            ParameterContract::Rest { mode, contract } => {
                1u8.hash(&mut hasher);
                mode.hash(&mut hasher);
                match contract {
                    RestValueContract::Unconstrained => 0u8.hash(&mut hasher),
                    RestValueContract::Element(fact) => {
                        1u8.hash(&mut hasher);
                        self.declared_type_fact(fact).hash(&mut hasher);
                    }
                    RestValueContract::Lane(ty) => {
                        2u8.hash(&mut hasher);
                        self.ty(*ty).hash(&mut hasher);
                    }
                    RestValueContract::Invalid(reason) => {
                        3u8.hash(&mut hasher);
                        reason.hash(&mut hasher);
                    }
                }
            }
        }
        hasher.finish()
    }

    /// Digests a callable parameter: identity, names, rest mode, declared
    /// type, and contract. The source span is excluded.
    fn callable_parameter(&self, parameter: &CallableParameterSemantic) -> u64 {
        let CallableParameterSemantic {
            id,
            local_name,
            external_label,
            rest,
            declared_type,
            contract,
            source: _,
        } = parameter;
        let mut hasher = StableHasher::new();
        id.hash(&mut hasher);
        local_name.hash(&mut hasher);
        external_label.hash(&mut hasher);
        rest.hash(&mut hasher);
        self.declared_type_fact(declared_type).hash(&mut hasher);
        self.parameter_contract(contract).hash(&mut hasher);
        hasher.finish()
    }

    /// Digests a callable semantic signature, excluding its source span.
    fn callable_signature(&self, signature: &CallableSemanticSignature) -> u64 {
        let CallableSemanticSignature {
            callable,
            owner,
            side,
            selector,
            generics,
            parameters,
            declared_return,
            return_validation,
            inferred_return,
            source: _,
            implementation,
            native_id,
            effects,
            raises,
            flow,
            lifecycle,
            static_call_contract,
            is_final,
            is_intrinsic,
        } = signature;
        let mut hasher = StableHasher::new();
        callable.hash(&mut hasher);
        owner.hash(&mut hasher);
        side.hash(&mut hasher);
        selector.hash(&mut hasher);
        optional(generics.as_ref().map(|generics| self.generic_signature(generics))).hash(&mut hasher);
        sequence(parameters.iter().map(|parameter| self.callable_parameter(parameter))).hash(&mut hasher);
        self.declared_type_fact(declared_return).hash(&mut hasher);
        return_validation_digest(return_validation).hash(&mut hasher);
        optional(inferred_return.as_ref().map(|knowledge| self.type_knowledge(knowledge))).hash(&mut hasher);
        implementation.hash(&mut hasher);
        native_id.hash(&mut hasher);
        effects.hash(&mut hasher);
        raises.hash(&mut hasher);
        flow.hash(&mut hasher);
        lifecycle.hash(&mut hasher);
        static_call_contract.hash(&mut hasher);
        is_final.hash(&mut hasher);
        is_intrinsic.hash(&mut hasher);
        hasher.finish()
    }

    /// Digests an instantiated trait requirement view.
    pub(crate) fn requirement_view(&self, view: &InstantiatedTraitRequirement) -> u64 {
        let InstantiatedTraitRequirement {
            requirement,
            callable,
            signature,
            visibility,
            default_callable,
        } = view;
        let mut hasher = StableHasher::new();
        requirement.hash(&mut hasher);
        callable.hash(&mut hasher);
        self.callable_signature(signature).hash(&mut hasher);
        visibility.hash(&mut hasher);
        default_callable.hash(&mut hasher);
        hasher.finish()
    }

    /// Digests a type environment. Its maps are keyed by arena ids, so each
    /// entry is digested by content and the entries are combined as a multiset.
    pub(crate) fn type_environment(&self, environment: &TypeEnvironment) -> u64 {
        let TypeEnvironment {
            bindings,
            value_bindings,
            dynamic_bindings,
            row_bindings,
            self_binding,
        } = environment;
        let mut hasher = StableHasher::new();
        unordered(bindings.iter().map(|(parameter, ty)| {
            let mut entry = StableHasher::new();
            self.type_parameter(*parameter).hash(&mut entry);
            self.ty(*ty).hash(&mut entry);
            entry.finish()
        }))
        .hash(&mut hasher);
        unordered(value_bindings.iter().map(|(parameter, value)| {
            let mut entry = StableHasher::new();
            self.type_parameter(*parameter).hash(&mut entry);
            self.static_value(*value).hash(&mut entry);
            entry.finish()
        }))
        .hash(&mut hasher);
        unordered(dynamic_bindings.iter().map(|parameter| self.type_parameter(*parameter))).hash(&mut hasher);
        unordered(row_bindings.iter().map(|(parameter, row)| {
            let mut entry = StableHasher::new();
            self.type_parameter(*parameter).hash(&mut entry);
            self.record_row(*row).hash(&mut entry);
            entry.finish()
        }))
        .hash(&mut hasher);
        optional(self_binding.map(|ty| self.ty(ty))).hash(&mut hasher);
        hasher.finish()
    }

    /// Digests a type substitution. Its entries are keyed by parameter arena
    /// ids, so each entry is digested by content and the entries are combined
    /// as a multiset.
    pub(crate) fn type_substitution(&self, bindings: &AnalysisMap<TypeParameterId, TypeId>) -> u64 {
        unordered(bindings.iter().map(|(parameter, ty)| keyed(&self.type_parameter(*parameter), self.ty(*ty))))
    }

    /// Digests an inherent impl domain. Its constraints are a conjunction.
    fn inherent_domain(&self, domain: &InherentImplDomain) -> u64 {
        let InherentImplDomain {
            impl_id,
            target,
            head_type,
            generic_signature,
            constraints,
        } = domain;
        let mut hasher = StableHasher::new();
        impl_id.hash(&mut hasher);
        target.hash(&mut hasher);
        self.ty(*head_type).hash(&mut hasher);
        optional(generic_signature.as_ref().map(|signature| self.generic_signature(signature))).hash(&mut hasher);
        unordered(constraints.iter().map(|constraint| self.generic_constraint(constraint))).hash(&mut hasher);
        hasher.finish()
    }

    /// Digests an inherent specialization. Conformance provenance contributes
    /// its callee keys and source kinds. Evidence payloads are identified by
    /// their own dependency keys, not re-digested here.
    pub(crate) fn inherent_specialization(&self, specialization: &InherentImplSpecialization) -> u64 {
        let InherentImplSpecialization {
            impl_id,
            receiver,
            owner_view,
            bindings,
            environment,
            conformance_provenance,
        } = specialization;
        let mut hasher = StableHasher::new();
        impl_id.hash(&mut hasher);
        self.ty(*receiver).hash(&mut hasher);
        self.ty(*owner_view).hash(&mut hasher);
        unordered(bindings.iter().map(|(parameter, ty)| {
            let mut entry = StableHasher::new();
            self.type_parameter(*parameter).hash(&mut entry);
            self.ty(*ty).hash(&mut entry);
            entry.finish()
        }))
        .hash(&mut hasher);
        self.type_environment(environment).hash(&mut hasher);
        optional(conformance_provenance.as_ref().map(|bindings| {
            sequence(bindings.iter().map(|binding| {
                let mut entry = StableHasher::new();
                self.generic_conformance_key(&binding.callee_conformance).hash(&mut entry);
                conformance_source_kind(&binding.source).hash(&mut entry);
                entry.finish()
            }))
        }))
        .hash(&mut hasher);
        hasher.finish()
    }

    /// Digests a generic conformance key: its subject term and trait reference.
    pub(crate) fn generic_conformance_key(&self, key: &crate::generic_evidence::GenericConformanceKey) -> u64 {
        let mut hasher = StableHasher::new();
        self.type_term(&key.subject).hash(&mut hasher);
        self.trait_ref(&key.trait_ref).hash(&mut hasher);
        hasher.finish()
    }

    /// Digests a resolved inherent witness candidate.
    fn inherent_witness(&self, witness: &EffectiveInherentWitness) -> u64 {
        let EffectiveInherentWitness {
            callable,
            signature,
            visibility,
            owner,
            conditional_impl,
            applicability,
            conditional_domain,
        } = witness;
        let mut hasher = StableHasher::new();
        callable.hash(&mut hasher);
        self.callable_signature(signature).hash(&mut hasher);
        visibility.hash(&mut hasher);
        owner.hash(&mut hasher);
        conditional_impl.hash(&mut hasher);
        optional(applicability.as_ref().map(|specialization| self.inherent_specialization(specialization))).hash(&mut hasher);
        optional(conditional_domain.as_ref().map(|domain| self.inherent_domain(domain))).hash(&mut hasher);
        hasher.finish()
    }

    /// Digests a requirement selection template.
    pub(crate) fn requirement_selection(&self, selection: &RequirementSelectionTemplate) -> u64 {
        let mut hasher = StableHasher::new();
        match selection {
            RequirementSelectionTemplate::ConformanceCallable { callable } => {
                0u8.hash(&mut hasher);
                callable.hash(&mut hasher);
            }
            RequirementSelectionTemplate::InherentCallable {
                callable,
                conditional_impl,
                applicability,
            } => {
                1u8.hash(&mut hasher);
                callable.hash(&mut hasher);
                conditional_impl.hash(&mut hasher);
                optional(applicability.as_ref().map(|specialization| self.inherent_specialization(specialization))).hash(&mut hasher);
            }
            RequirementSelectionTemplate::ConditionalInherent { candidate, pending, fallback } => {
                2u8.hash(&mut hasher);
                self.inherent_witness(candidate).hash(&mut hasher);
                self.completeness(pending).hash(&mut hasher);
                optional(fallback.as_ref().map(|fallback| self.requirement_selection(fallback))).hash(&mut hasher);
            }
            RequirementSelectionTemplate::DataComponent { component, specialized_type } => {
                3u8.hash(&mut hasher);
                component.hash(&mut hasher);
                self.ty(*specialized_type).hash(&mut hasher);
            }
            RequirementSelectionTemplate::TraitDefault { callable } => {
                4u8.hash(&mut hasher);
                callable.hash(&mut hasher);
            }
        }
        hasher.finish()
    }

    /// Digests a conformance completeness state.
    fn completeness(&self, completeness: &ConformanceCompleteness) -> u64 {
        let mut hasher = StableHasher::new();
        match completeness {
            ConformanceCompleteness::Complete => 0u8.hash(&mut hasher),
            ConformanceCompleteness::Incomplete { failures } => {
                1u8.hash(&mut hasher);
                sequence(failures.iter().map(|failure| self.conformance_failure(failure))).hash(&mut hasher);
            }
            ConformanceCompleteness::Unknown(reason) => {
                2u8.hash(&mut hasher);
                reason.hash(&mut hasher);
            }
            ConformanceCompleteness::Blocked(reason) => {
                3u8.hash(&mut hasher);
                self.block_reason(reason).hash(&mut hasher);
            }
            ConformanceCompleteness::Dynamic(obligation) => {
                4u8.hash(&mut hasher);
                self.dynamic_obligation(obligation).hash(&mut hasher);
            }
            ConformanceCompleteness::Cancelled => 5u8.hash(&mut hasher),
            ConformanceCompleteness::BudgetExceeded(report) => {
                6u8.hash(&mut hasher);
                budget_report(report).hash(&mut hasher);
            }
            ConformanceCompleteness::InternalFailure(message) => {
                7u8.hash(&mut hasher);
                message.hash(&mut hasher);
            }
            ConformanceCompleteness::CoherenceConflict(impls) => {
                8u8.hash(&mut hasher);
                sequence(impls.iter().map(hashed)).hash(&mut hasher);
            }
        }
        hasher.finish()
    }

    /// Digests one conformance failure.
    fn conformance_failure(&self, failure: &ConformanceFailure) -> u64 {
        let mut hasher = StableHasher::new();
        match failure {
            ConformanceFailure::Behavioral(requirement) => {
                0u8.hash(&mut hasher);
                requirement.requirement.hash(&mut hasher);
                requirement.reason.hash(&mut hasher);
            }
            ConformanceFailure::AssociatedType(binding) => {
                1u8.hash(&mut hasher);
                associated_type_failure(binding).hash(&mut hasher);
            }
        }
        hasher.finish()
    }

    /// Digests a block reason.
    fn block_reason(&self, reason: &BlockReason) -> u64 {
        let mut hasher = StableHasher::new();
        match reason {
            BlockReason::UnknownType(unknown) => {
                0u8.hash(&mut hasher);
                unknown.hash(&mut hasher);
            }
            BlockReason::UnresolvedDependency(module) => {
                1u8.hash(&mut hasher);
                module.hash(&mut hasher);
            }
            BlockReason::InvalidAnnotation(code) => {
                2u8.hash(&mut hasher);
                code.hash(&mut hasher);
            }
            BlockReason::RecursiveFixpoint => 3u8.hash(&mut hasher),
            BlockReason::InferenceDidNotConverge => 4u8.hash(&mut hasher),
            BlockReason::OpaqueNative(name) => {
                5u8.hash(&mut hasher);
                name.hash(&mut hasher);
            }
            BlockReason::ReflectionBoundary => 6u8.hash(&mut hasher),
            BlockReason::UnavailableSemanticOwner(key) => {
                7u8.hash(&mut hasher);
                key.hash(&mut hasher);
            }
            BlockReason::BudgetExceeded(report) => {
                8u8.hash(&mut hasher);
                budget_report(report).hash(&mut hasher);
            }
            BlockReason::SuppressedDependency => 9u8.hash(&mut hasher),
        }
        hasher.finish()
    }

    /// Digests a dynamic boundary obligation by its reason text.
    fn dynamic_obligation(&self, obligation: &DynamicBoundaryObligation) -> u64 {
        let DynamicBoundaryObligation { reason } = obligation;
        hashed(reason)
    }

    /// Digests a witness plan's associated-type binding value.
    pub(crate) fn associated_binding_value(&self, value: &AssociatedTypeBindingValue) -> u64 {
        let mut hasher = StableHasher::new();
        match value {
            AssociatedTypeBindingValue::Type(ty) => {
                0u8.hash(&mut hasher);
                self.ty(*ty).hash(&mut hasher);
            }
            AssociatedTypeBindingValue::Dynamic => 1u8.hash(&mut hasher),
        }
        hasher.finish()
    }

    /// Digests one associated-type binding template, excluding its source span.
    pub(crate) fn associated_binding(&self, binding: &AssociatedTypeBindingTemplate) -> u64 {
        let AssociatedTypeBindingTemplate {
            requirement,
            value_template,
            source_impl,
            source: _,
        } = binding;
        let mut hasher = StableHasher::new();
        requirement.hash(&mut hasher);
        self.associated_binding_value(value_template).hash(&mut hasher);
        source_impl.hash(&mut hasher);
        hasher.finish()
    }
}

impl PortableIdentity<'_> {
    /// Digests a local type: canonical leaves by meaning, rigid variables by
    /// their proof ordinal (already alpha-stable), unions as a set.
    pub(crate) fn local_type<R: Hash, K: Hash>(&self, local: &LocalType<R, K>) -> u64 {
        let mut hasher = StableHasher::new();
        match local {
            LocalType::Canonical(ty) => {
                0u8.hash(&mut hasher);
                self.ty(*ty).hash(&mut hasher);
            }
            LocalType::Rigid(rigid) => {
                1u8.hash(&mut hasher);
                rigid.hash(&mut hasher);
            }
            LocalType::Applied { origin, arguments } => {
                2u8.hash(&mut hasher);
                self.local_type(origin).hash(&mut hasher);
                sequence(arguments.iter().map(|argument| self.local_type(argument))).hash(&mut hasher);
            }
            LocalType::ExactCase { variant, enum_type } => {
                3u8.hash(&mut hasher);
                variant.hash(&mut hasher);
                self.local_type(enum_type).hash(&mut hasher);
            }
            LocalType::Union(members) => {
                4u8.hash(&mut hasher);
                unordered(members.iter().map(|member| self.local_type(member))).hash(&mut hasher);
            }
            LocalType::Intersection(members) => {
                8u8.hash(&mut hasher);
                unordered(members.iter().map(|member| self.local_type(member))).hash(&mut hasher);
            }
            LocalType::Tuple(elements) => {
                5u8.hash(&mut hasher);
                sequence(elements.iter().map(|element| keyed(&element.label, self.local_type(&element.ty)))).hash(&mut hasher);
            }
            LocalType::Record(fields) => {
                6u8.hash(&mut hasher);
                sequence(fields.iter().map(|field| keyed(&field.key, self.local_type(&field.ty)))).hash(&mut hasher);
            }
            LocalType::Callable { parameters, return_type } => {
                7u8.hash(&mut hasher);
                sequence(
                    parameters
                        .iter()
                        .map(|parameter| keyed(&(&parameter.label, parameter.rest), self.local_type(&parameter.ty))),
                )
                .hash(&mut hasher);
                self.local_type(return_type).hash(&mut hasher);
            }
        }
        hasher.finish()
    }

    /// Digests a local constraint; equivalence is symmetric, so its sides are
    /// combined as a set.
    pub(crate) fn local_constraint<R: Hash, K: Hash>(&self, constraint: &LocalConstraint<R, K>) -> u64 {
        let mut hasher = StableHasher::new();
        match constraint {
            LocalConstraint::Subtype { lower, upper } => {
                0u8.hash(&mut hasher);
                self.local_type(lower).hash(&mut hasher);
                self.local_type(upper).hash(&mut hasher);
            }
            LocalConstraint::Equivalent { left, right } => {
                1u8.hash(&mut hasher);
                unordered([self.local_type(left), self.local_type(right)]).hash(&mut hasher);
            }
            LocalConstraint::Conforms { subject, trait_ref } => {
                2u8.hash(&mut hasher);
                self.local_type(subject).hash(&mut hasher);
                trait_ref.declaration.hash(&mut hasher);
                sequence(trait_ref.arguments.iter().map(|argument| self.local_type(argument))).hash(&mut hasher);
            }
        }
        hasher.finish()
    }

    /// Digests a branch-proof type constraint.
    pub(crate) fn type_constraint(&self, constraint: &TypeConstraint) -> u64 {
        let mut hasher = StableHasher::new();
        match constraint {
            TypeConstraint::Equal(left, right) => {
                0u8.hash(&mut hasher);
                self.ty(*left).hash(&mut hasher);
                self.ty(*right).hash(&mut hasher);
            }
            TypeConstraint::Subtype(lower, upper) => {
                1u8.hash(&mut hasher);
                self.ty(*lower).hash(&mut hasher);
                self.ty(*upper).hash(&mut hasher);
            }
            TypeConstraint::HasMember(ty, selector) => {
                2u8.hash(&mut hasher);
                self.ty(*ty).hash(&mut hasher);
                selector.hash(&mut hasher);
            }
        }
        hasher.finish()
    }

    /// Digests one type-member argument.
    pub(crate) fn type_member_argument(&self, argument: &TypeMemberArgument) -> u64 {
        let mut hasher = StableHasher::new();
        match argument {
            TypeMemberArgument::Type(ty) => {
                0u8.hash(&mut hasher);
                self.ty(*ty).hash(&mut hasher);
            }
            TypeMemberArgument::Const(value) => {
                1u8.hash(&mut hasher);
                value.hash(&mut hasher);
            }
            TypeMemberArgument::RecordRow(row) => {
                2u8.hash(&mut hasher);
                self.record_row(*row).hash(&mut hasher);
            }
        }
        hasher.finish()
    }

    /// Digests the domain a static value inhabits.
    pub(crate) fn static_value_domain(&self, domain: &StaticValueDomain) -> u64 {
        let mut hasher = StableHasher::new();
        match domain {
            StaticValueDomain::Kind(kind) => {
                0u8.hash(&mut hasher);
                self.kind(*kind).hash(&mut hasher);
            }
            StaticValueDomain::ValueType(ty) => {
                1u8.hash(&mut hasher);
                self.ty(*ty).hash(&mut hasher);
            }
        }
        hasher.finish()
    }
}

/// Stands in for a store entry that does not exist. Hashing the raw id keeps
/// the mismatch visible instead of silently equal.
fn unresolved(kind: &str, raw: u32) -> u64 {
    let mut hasher = StableHasher::new();
    0xDEAD_u32.hash(&mut hasher);
    kind.hash(&mut hasher);
    raw.hash(&mut hasher);
    hasher.finish()
}

/// Digests a return-contract validation state.
fn return_validation_digest(validation: &ReturnContractValidation) -> u64 {
    let mut hasher = StableHasher::new();
    match validation {
        ReturnContractValidation::NotApplicable => 0u8.hash(&mut hasher),
        ReturnContractValidation::Unchecked => 1u8.hash(&mut hasher),
        ReturnContractValidation::Satisfied(status) => {
            2u8.hash(&mut hasher);
            status.hash(&mut hasher);
        }
        ReturnContractValidation::Refuted => 3u8.hash(&mut hasher),
        ReturnContractValidation::Blocked => 4u8.hash(&mut hasher),
        ReturnContractValidation::DynamicBoundary => 5u8.hash(&mut hasher),
    }
    hasher.finish()
}

/// Digests a budget report.
fn budget_report(report: &BudgetReport) -> u64 {
    let BudgetReport { kind, limit, used } = report;
    let mut hasher = StableHasher::new();
    kind.hash(&mut hasher);
    limit.hash(&mut hasher);
    used.hash(&mut hasher);
    hasher.finish()
}

/// Digests an associated-type binding failure, excluding its source span.
fn associated_type_failure(failure: &AssociatedTypeBindingFailure) -> u64 {
    let AssociatedTypeBindingFailure {
        kind,
        name,
        reason,
        source: _,
        requirement,
    } = failure;
    let mut hasher = StableHasher::new();
    kind.hash(&mut hasher);
    name.hash(&mut hasher);
    reason.hash(&mut hasher);
    requirement.hash(&mut hasher);
    hasher.finish()
}

/// Digests the kind of conformance source behind a provenance binding.
fn conformance_source_kind(source: &crate::checker::analysis::GenericCallConformanceSource) -> u64 {
    use crate::checker::analysis::GenericCallConformanceSource;
    let mut hasher = StableHasher::new();
    match source {
        GenericCallConformanceSource::Exact { .. } => 0u8.hash(&mut hasher),
        GenericCallConformanceSource::Forwarded { .. } => 1u8.hash(&mut hasher),
        GenericCallConformanceSource::Derived { .. } => 2u8.hash(&mut hasher),
        GenericCallConformanceSource::CompilerDerived { .. } => 3u8.hash(&mut hasher),
    }
    hasher.finish()
}

fn witness_route_candidate_identity(candidate: &EffectiveWitnessRouteCandidate, identity: &PortableIdentity<'_>) -> u64 {
    let mut hasher = StableHasher::new();
    candidate.callable.hash(&mut hasher);
    candidate.visibility.hash(&mut hasher);
    candidate.owner.hash(&mut hasher);
    candidate.conditional_impl.hash(&mut hasher);
    optional(
        candidate
            .applicability
            .as_ref()
            .map(|specialization| identity.inherent_specialization(specialization)),
    )
    .hash(&mut hasher);
    optional(candidate.conditional_domain.as_ref().map(|domain| identity.inherent_domain(domain))).hash(&mut hasher);
    hasher.finish()
}

/// Portable semantic identity of one exact inherent-witness route result.
///
/// Effective callable signature state is intentionally excluded. Consumers
/// that compare behavioral compatibility observe `CallableSignature` as a
/// separate dependency, so route invalidation is about selection/applicability
/// only—including the transition from `NotFound` to a candidate.
pub(crate) fn witness_route_identity(
    key: &crate::db::key::EffectiveWitnessRouteKey,
    fact: &EffectiveWitnessRouteFact,
    store: &TypeStore,
) -> ProductFingerprint {
    let identity = PortableIdentity::new(store);
    let mut hasher = StableHasher::new();
    "EffectiveWitnessRoute/v1".hash(&mut hasher);
    key.head.hash(&mut hasher);
    key.requirement.hash(&mut hasher);
    match fact {
        EffectiveWitnessRouteFact::Candidate(candidate) => {
            0u8.hash(&mut hasher);
            witness_route_candidate_identity(candidate, &identity).hash(&mut hasher);
        }
        EffectiveWitnessRouteFact::Deferred { candidate, state } => {
            1u8.hash(&mut hasher);
            witness_route_candidate_identity(candidate, &identity).hash(&mut hasher);
            identity.completeness(state).hash(&mut hasher);
        }
        EffectiveWitnessRouteFact::NotFound => 2u8.hash(&mut hasher),
        EffectiveWitnessRouteFact::Terminal(state) => {
            3u8.hash(&mut hasher);
            identity.completeness(state).hash(&mut hasher);
        }
    }
    ProductFingerprint::from_fingerprint(crate::db::QueryFingerprint::new(hasher.finish128()))
}

/// Portable semantic fingerprint of one conformance witness plan.
///
/// Stored and loaded plans for the same impl produce equal values whenever
/// they describe the same semantic witness, regardless of arena numbering.
pub(crate) fn witness_plan_identity(plan: &ConformanceWitnessPlan, store: &TypeStore) -> ProductFingerprint {
    let identity = PortableIdentity::new(store);
    witness_plan_identity_with(plan, &identity)
}

pub(crate) fn witness_plan_identity_uncached(plan: &ConformanceWitnessPlan, store: &TypeStore) -> ProductFingerprint {
    let identity = PortableIdentity::new_uncached(store);
    witness_plan_identity_with(plan, &identity)
}

fn witness_plan_identity_with(plan: &ConformanceWitnessPlan, identity: &PortableIdentity<'_>) -> ProductFingerprint {
    let ConformanceWitnessPlan {
        head_id,
        impl_id,
        source_module,
        target_template,
        trait_ref_template,
        generic_signature,
        requirement_views,
        requirements,
        associated_type_plan,
        fingerprint: _,
        invalid_explicit_members,
        completeness,
        diagnostics: _,
    } = plan;
    let mut hasher = StableHasher::new();
    head_id.hash(&mut hasher);
    impl_id.hash(&mut hasher);
    source_module.hash(&mut hasher);
    identity.ty(*target_template).hash(&mut hasher);
    identity.trait_ref(trait_ref_template).hash(&mut hasher);
    optional(generic_signature.as_ref().map(|signature| identity.generic_signature(signature))).hash(&mut hasher);
    unordered(requirement_views.iter().map(|(requirement, view)| {
        let mut entry = StableHasher::new();
        requirement.hash(&mut entry);
        identity.requirement_view(view).hash(&mut entry);
        entry.finish()
    }))
    .hash(&mut hasher);
    unordered(requirements.iter().map(|(requirement, selection)| {
        let mut entry = StableHasher::new();
        requirement.hash(&mut entry);
        identity.requirement_selection(selection).hash(&mut entry);
        entry.finish()
    }))
    .hash(&mut hasher);
    associated_plan_identity(associated_type_plan, identity).hash(&mut hasher);
    invalid_explicit_members.hash(&mut hasher);
    identity.completeness(completeness).hash(&mut hasher);
    ProductFingerprint::from_fingerprint(crate::db::QueryFingerprint::new(hasher.finish128()))
}

/// Portable semantic fingerprint of one associated-type binding plan.
pub(crate) fn associated_plan_fingerprint(plan: &ConformanceAssociatedTypePlan, store: &TypeStore) -> ProductFingerprint {
    let identity = PortableIdentity::new(store);
    associated_plan_fingerprint_with(plan, &identity)
}

pub(crate) fn associated_plan_fingerprint_uncached(plan: &ConformanceAssociatedTypePlan, store: &TypeStore) -> ProductFingerprint {
    let identity = PortableIdentity::new_uncached(store);
    associated_plan_fingerprint_with(plan, &identity)
}

fn associated_plan_fingerprint_with(plan: &ConformanceAssociatedTypePlan, identity: &PortableIdentity<'_>) -> ProductFingerprint {
    ProductFingerprint::new(associated_plan_identity(plan, identity))
}

/// Digests an associated-type plan within an existing identity source.
fn associated_plan_identity(plan: &ConformanceAssociatedTypePlan, identity: &PortableIdentity<'_>) -> u64 {
    let ConformanceAssociatedTypePlan {
        impl_id,
        bindings,
        failures,
        diagnostics: _,
        fingerprint: _,
    } = plan;
    let mut hasher = StableHasher::new();
    impl_id.hash(&mut hasher);
    unordered(bindings.iter().map(|(requirement, binding)| {
        let mut entry = StableHasher::new();
        requirement.hash(&mut entry);
        identity.associated_binding(binding).hash(&mut entry);
        entry.finish()
    }))
    .hash(&mut hasher);
    sequence(failures.iter().map(associated_type_failure)).hash(&mut hasher);
    hasher.finish()
}

/// Portable semantic fingerprint of one guarded derived conformance rule.
///
/// Parameter names are abstracted, so alpha-equivalent rules agree. The impl
/// and source module stay out of the digest: the rule index already keys each
/// rule by its impl, and the dispatch fingerprint carries that key.
pub(crate) fn derived_rule_identity(rule: &DerivedConformanceRule, store: &TypeStore) -> ProductFingerprint {
    let identity = PortableIdentity::alpha_equivalent(store);
    derived_rule_identity_with_identity(rule, &identity)
}

pub(crate) fn derived_rule_identity_uncached(rule: &DerivedConformanceRule, store: &TypeStore) -> ProductFingerprint {
    let identity = PortableIdentity::alpha_equivalent_uncached(store);
    derived_rule_identity_with_identity(rule, &identity)
}

fn derived_rule_identity_with_identity(rule: &DerivedConformanceRule, identity: &PortableIdentity<'_>) -> ProductFingerprint {
    let DerivedConformanceRule {
        head_id: _,
        impl_id: _,
        source_module: _,
        target_parameter,
        target_template,
        trait_ref,
        generic_signature,
        associated_type_plan,
        requirement_views,
        requirements,
        fingerprint: _,
        source: _,
    } = rule;
    let mut hasher = StableHasher::new();
    identity.type_parameter(*target_parameter).hash(&mut hasher);
    identity.ty(*target_template).hash(&mut hasher);
    identity.trait_ref(trait_ref).hash(&mut hasher);
    unordered(generic_signature.constraints.iter().map(|constraint| identity.generic_constraint(constraint))).hash(&mut hasher);
    unordered(
        requirement_views
            .iter()
            .map(|(requirement, view)| keyed(requirement, identity.requirement_view(view))),
    )
    .hash(&mut hasher);
    unordered(
        requirements
            .iter()
            .map(|(requirement, selection)| keyed(requirement, identity.requirement_selection(selection))),
    )
    .hash(&mut hasher);
    unordered(
        associated_type_plan
            .bindings
            .iter()
            .map(|(requirement, binding)| keyed(requirement, identity.associated_binding(binding))),
    )
    .hash(&mut hasher);
    ProductFingerprint::from_fingerprint(crate::db::QueryFingerprint::new(hasher.finish128()))
}

/// Portable semantic fingerprint of one exact conformance evidence record.
///
/// The source plan identity already covers the impl contract. The remaining
/// inputs are digested by the structure of the ids they reference.
pub(crate) fn conformance_evidence_identity(
    source_plan: ProductFingerprint,
    target: TypeId,
    trait_ref: &TraitRef,
    environment: &TypeEnvironment,
    requirement_views: &AnalysisMap<TraitRequirementId, InstantiatedTraitRequirement>,
    requirements: &AnalysisMap<TraitRequirementId, RequirementSelectionTemplate>,
    associated_types: &AnalysisMap<AssociatedTypeRequirementId, ExactAssociatedTypeBinding>,
    trait_header_contract: &[GenericConstraint],
    store: &TypeStore,
) -> ProductFingerprint {
    let identity = PortableIdentity::new(store);
    conformance_evidence_identity_with_identity(
        source_plan,
        target,
        trait_ref,
        environment,
        requirement_views,
        requirements,
        associated_types,
        trait_header_contract,
        &identity,
    )
}

#[allow(dead_code)]
pub(crate) fn conformance_evidence_identity_uncached(
    source_plan: ProductFingerprint,
    target: TypeId,
    trait_ref: &TraitRef,
    environment: &TypeEnvironment,
    requirement_views: &AnalysisMap<TraitRequirementId, InstantiatedTraitRequirement>,
    requirements: &AnalysisMap<TraitRequirementId, RequirementSelectionTemplate>,
    associated_types: &AnalysisMap<AssociatedTypeRequirementId, ExactAssociatedTypeBinding>,
    trait_header_contract: &[GenericConstraint],
    store: &TypeStore,
) -> ProductFingerprint {
    let identity = PortableIdentity::new_uncached(store);
    conformance_evidence_identity_with_identity(
        source_plan,
        target,
        trait_ref,
        environment,
        requirement_views,
        requirements,
        associated_types,
        trait_header_contract,
        &identity,
    )
}

pub(crate) fn conformance_evidence_identity_with_identity(
    source_plan: ProductFingerprint,
    target: TypeId,
    trait_ref: &TraitRef,
    environment: &TypeEnvironment,
    requirement_views: &AnalysisMap<TraitRequirementId, InstantiatedTraitRequirement>,
    requirements: &AnalysisMap<TraitRequirementId, RequirementSelectionTemplate>,
    associated_types: &AnalysisMap<AssociatedTypeRequirementId, ExactAssociatedTypeBinding>,
    trait_header_contract: &[GenericConstraint],
    identity: &PortableIdentity<'_>,
) -> ProductFingerprint {
    let mut hasher = StableHasher::new();
    source_plan.hash(&mut hasher);
    identity.ty(target).hash(&mut hasher);
    identity.trait_ref(trait_ref).hash(&mut hasher);
    identity.type_environment(environment).hash(&mut hasher);
    unordered(
        requirement_views
            .iter()
            .map(|(requirement, view)| keyed(requirement, identity.requirement_view(view))),
    )
    .hash(&mut hasher);
    unordered(
        requirements
            .iter()
            .map(|(requirement, selection)| keyed(requirement, identity.requirement_selection(selection))),
    )
    .hash(&mut hasher);
    unordered(associated_types.iter().map(|(requirement, binding)| {
        let mut entry = StableHasher::new();
        requirement.hash(&mut entry);
        identity.associated_binding_value(&binding.value).hash(&mut entry);
        binding.source_impl.hash(&mut entry);
        entry.finish()
    }))
    .hash(&mut hasher);
    unordered(trait_header_contract.iter().map(|constraint| identity.generic_constraint(constraint))).hash(&mut hasher);
    ProductFingerprint::from_fingerprint(crate::db::QueryFingerprint::new(hasher.finish128()))
}

#[cfg(test)]
mod tests {
    use super::{StableHasher, sequence, unordered};
    use std::hash::{Hash, Hasher};

    fn legacy_sequence(digests: &[u64]) -> u64 {
        let mut hasher = StableHasher::new();
        digests.len().hash(&mut hasher);
        for digest in digests {
            digest.hash(&mut hasher);
        }
        hasher.finish()
    }

    #[test]
    fn streaming_digest_helpers_preserve_the_legacy_hash_sequence() {
        for values in [
            vec![],
            vec![7],
            vec![5, 1, 5, 9, 1],
            (0..31).rev().collect(),
            (0..256).rev().collect(),
            (0..257).rev().collect(),
        ] {
            assert_eq!(sequence(values.iter().copied()), legacy_sequence(&values));

            let mut sorted = values.clone();
            sorted.sort_unstable();
            assert_eq!(unordered(values.iter().copied()), legacy_sequence(&sorted));
        }
    }
}
