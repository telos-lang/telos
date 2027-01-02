use super::evidence::TypeKnowledge;
use super::id::{RecordRowId, TypeId};
use super::outcome::{BlockReason, BudgetReport, CancellationToken, DynamicBoundaryObligation, QueryBudget, RelationFailure, RelationOutcome};
use super::row::{AnonymousRecordRemainder, RecordRowTail, StructuralMemberPresence};
use super::specialization::project_direct_supertype;
use super::store::{AnonymousTupleRemainder, TupleTypeElement, TypeData, TypeStore};
use super::variance::Variance;
use crate::core_surface::CoreDeclarationIds;
use crate::declarations::GenericSupertypeTemplate;
use crate::field_key::FieldKey;
use crate::identity::{DeclarationId, ModuleId};
use std::collections::{BTreeSet, HashMap, HashSet};
use std::sync::Arc;
use telos_type_meta::allocation::{AllocationBudget, AllocationError, BudgetedSortedMap, SortedMapEntriesError};

/// Environment for querying class hierarchies and module declaration relations.
pub trait TypeHierarchy {
    /// Returns the immediate superclass of a class declaration, if any.
    fn superclass(&self, declaration: &DeclarationId) -> Option<&DeclarationId>;

    /// Returns whether `sub` is identical to or inherits from `sup`.
    fn is_subclass(&self, sub: &DeclarationId, sup: &DeclarationId) -> bool;

    /// Returns the generic supertype template for a class, if registered.
    fn supertype_template(&self, _declaration: &DeclarationId) -> Option<&GenericSupertypeTemplate> {
        None
    }

    /// Returns the published class-subclassing policy of a declaration, when
    /// this hierarchy records one.
    fn inheritance_policy(&self, _declaration: &DeclarationId) -> Option<ClassInheritancePolicy> {
        None
    }

    /// Returns the trait-surface and conformance authority used to relate
    /// existential types (`any Tr`), when the caller has one.
    ///
    /// Without an authority the relation engine still decides identity, bottom,
    /// top, and class-hierarchy cases; an existential relation requiring
    /// unavailable proof tables remains blocked, not definitively refuted.
    fn trait_authority(&self) -> Option<TraitAuthority<'_>> {
        None
    }

    /// Contextually assumed upper bounds for an abstract type such as an
    /// enclosing generic parameter `where P <: Bound`.
    fn generic_upper_bounds(&self, _sub: TypeId) -> Vec<TypeId> {
        Vec::new()
    }

    /// Contextually assumed lower bounds for an abstract type such as
    /// `where Bound <: P` or `where P == Bound`.
    fn generic_lower_bounds(&self, _sup: TypeId) -> Vec<TypeId> {
        Vec::new()
    }

    /// The behavioral surface (`T::Surface`) of a ground nominal subject as a
    /// `Surface` protocol form, when this hierarchy can see its members.
    ///
    /// `None` means the surface is unknown here, so surface relations over
    /// the subject cannot be proven.
    fn behavioral_surface(&self, _store: &mut TypeStore, _subject: TypeId) -> Option<TypeId> {
        None
    }

    /// Published declaration member surfaces visible to this hierarchy, used
    /// by wrappers that compute behavioral surfaces.
    fn member_surfaces(&self) -> Option<&Arc<crate::parent_map::ParentMap<DeclarationId, crate::surface::DeclarationSurface>>> {
        None
    }
}

/// Subclassing policy attached to a canonical class hierarchy declaration.
///
/// `is_base` is independent from openness/reopening and from abstractness:
/// it controls whether the declaration may be selected as a superclass.
/// `is_sealed` further restricts direct subclasses to the declaring module.
#[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq)]
pub struct ClassInheritancePolicy {
    pub is_base: bool,
    pub is_sealed: bool,
}

/// Borrowed immutable trait and conformance products consulted by existential
/// relations (`any C <: any P` and `T <: any Tr`).
///
/// The bundle carries no lexical evidence: a subject whose conformance is only
/// assumed by an enclosing generic bound is not provable here and the relation
/// reports a refutation that callers soften for open parameters.
#[derive(Clone, Copy)]
pub struct TraitAuthority<'a> {
    /// Exact conformance heads visible to the proof query.
    pub conformance_index: &'a crate::impls::ConformanceIndex,
    /// Witness plans that decide whether a head is complete.
    pub witness_plans: &'a crate::impls::ConformanceWitnessPlans,
    /// Elaborated trait surfaces, including supertrait closures.
    pub trait_surfaces: &'a crate::traits::TraitSurfaceTable,
    /// Guarded derived conformance rules.
    pub derived_rules: &'a crate::derived_conformance::DerivedConformanceRuleIndex,
    /// Declaration types used to resolve nominal subjects.
    pub declarations: &'a crate::declarations::DeclarationTypeTable,
}

/// A simple hierarchy based on direct parent maps and supertype templates.
#[derive(Clone, Debug, Default)]
pub struct MapTypeHierarchy {
    parent: Option<Arc<MapTypeHierarchy>>,
    pub superclasses: std::collections::HashMap<DeclarationId, DeclarationId>,
    pub templates: std::collections::HashMap<DeclarationId, GenericSupertypeTemplate>,
    inheritance_policies: HashMap<DeclarationId, ClassInheritancePolicy>,
    frozen_superclasses: Option<Arc<BudgetedSortedMap<DeclarationId, DeclarationId>>>,
    frozen_templates: Option<Arc<BudgetedSortedMap<DeclarationId, GenericSupertypeTemplate>>>,
    frozen_inheritance_policies: Option<Arc<BudgetedSortedMap<DeclarationId, ClassInheritancePolicy>>>,
    frozen_declaration_count: usize,
    module_declarations: HashMap<ModuleId, BTreeSet<DeclarationId>>,
}

impl MapTypeHierarchy {
    pub fn new() -> Self {
        Self::default()
    }

    /// Creates an overlay hierarchy referencing an immutable parent authority.
    pub fn with_parent(parent: Arc<Self>) -> Self {
        Self {
            parent: Some(parent),
            superclasses: HashMap::new(),
            templates: HashMap::new(),
            inheritance_policies: HashMap::new(),
            frozen_superclasses: None,
            frozen_templates: None,
            frozen_inheritance_policies: None,
            frozen_declaration_count: 0,
            module_declarations: HashMap::new(),
        }
    }

    pub(crate) fn from_frozen_entries_with_allocation_budget(
        mut superclasses: Vec<(DeclarationId, DeclarationId)>,
        mut templates: Vec<(DeclarationId, GenericSupertypeTemplate)>,
        mut inheritance_policies: Vec<(DeclarationId, ClassInheritancePolicy)>,
        declaration_count: usize,
        allocations: &mut AllocationBudget,
    ) -> Result<Self, FrozenTypeHierarchyError> {
        superclasses.sort_unstable_by(|left, right| left.0.cmp(&right.0));
        templates.sort_unstable_by(|left, right| left.0.cmp(&right.0));
        inheritance_policies.sort_unstable_by(|left, right| left.0.cmp(&right.0));
        let superclasses = BudgetedSortedMap::from_sorted_entries(superclasses).map_err(|error| match error {
            SortedMapEntriesError::DuplicateKey => FrozenTypeHierarchyError::DuplicateSuperclass,
            SortedMapEntriesError::OutOfOrder => unreachable!("entries were sorted before frozen construction"),
        })?;
        let templates = BudgetedSortedMap::from_sorted_entries(templates).map_err(|error| match error {
            SortedMapEntriesError::DuplicateKey => FrozenTypeHierarchyError::DuplicateTemplate,
            SortedMapEntriesError::OutOfOrder => unreachable!("entries were sorted before frozen construction"),
        })?;
        let inheritance_policies = BudgetedSortedMap::from_sorted_entries(inheritance_policies).map_err(|error| match error {
            SortedMapEntriesError::DuplicateKey => FrozenTypeHierarchyError::DuplicateInheritancePolicy,
            SortedMapEntriesError::OutOfOrder => unreachable!("entries were sorted before frozen construction"),
        })?;
        Ok(Self {
            parent: None,
            superclasses: HashMap::new(),
            templates: HashMap::new(),
            inheritance_policies: HashMap::new(),
            frozen_superclasses: Some(allocations.arc(superclasses).map_err(FrozenTypeHierarchyError::Allocation)?),
            frozen_templates: Some(allocations.arc(templates).map_err(FrozenTypeHierarchyError::Allocation)?),
            frozen_inheritance_policies: Some(allocations.arc(inheritance_policies).map_err(FrozenTypeHierarchyError::Allocation)?),
            frozen_declaration_count: declaration_count,
            module_declarations: HashMap::new(),
        })
    }

    pub fn parent(&self) -> Option<&Arc<Self>> {
        self.parent.as_ref()
    }

    pub fn local_len(&self) -> usize {
        self.frozen_declaration_count + self.module_declarations.values().map(BTreeSet::len).sum::<usize>()
    }

    pub fn len(&self) -> usize {
        self.local_len() + self.parent.as_ref().map_or(0, |parent| parent.len())
    }

    pub fn is_empty(&self) -> bool {
        self.local_len() == 0 && self.parent.as_ref().is_none_or(|parent| parent.is_empty())
    }

    pub fn superclass(&self, declaration: &DeclarationId) -> Option<&DeclarationId> {
        self.superclasses
            .get(declaration)
            .or_else(|| self.frozen_superclasses.as_ref().and_then(|entries| entries.get(declaration)))
            .or_else(|| self.parent.as_ref().and_then(|parent| parent.superclass(declaration)))
    }

    pub fn supertype_template(&self, declaration: &DeclarationId) -> Option<&GenericSupertypeTemplate> {
        self.templates
            .get(declaration)
            .or_else(|| self.frozen_templates.as_ref().and_then(|entries| entries.get(declaration)))
            .or_else(|| self.parent.as_ref().and_then(|parent| parent.supertype_template(declaration)))
    }

    /// Returns the exact class-subclassing policy contributed by this
    /// declaration or inherited from an immutable parent hierarchy.
    pub fn inheritance_policy(&self, declaration: &DeclarationId) -> Option<ClassInheritancePolicy> {
        self.inheritance_policies
            .get(declaration)
            .copied()
            .or_else(|| self.frozen_inheritance_policies.as_ref().and_then(|entries| entries.get(declaration).copied()))
            .or_else(|| self.parent.as_ref().and_then(|parent| parent.inheritance_policy(declaration)))
    }

    /// Iterates every policy contribution in the full hierarchy authority.
    pub fn iter_inheritance_policies(&self) -> Box<dyn Iterator<Item = (&DeclarationId, &ClassInheritancePolicy)> + '_> {
        let mut hierarchies = Vec::new();
        let mut current = Some(self);
        while let Some(hierarchy) = current {
            hierarchies.push(hierarchy);
            current = hierarchy.parent.as_deref();
        }
        Box::new(hierarchies.into_iter().rev().flat_map(|hierarchy| {
            let local = hierarchy.inheritance_policies.iter();
            let frozen = hierarchy.frozen_inheritance_policies.iter().flat_map(|entries| entries.iter());
            local.chain(frozen)
        }))
    }

    pub fn iter_superclasses(&self) -> Box<dyn Iterator<Item = (&DeclarationId, &DeclarationId)> + '_> {
        let mut hierarchies = Vec::new();
        let mut current = Some(self);
        while let Some(hierarchy) = current {
            hierarchies.push(hierarchy);
            current = hierarchy.parent.as_deref();
        }
        Box::new(hierarchies.into_iter().rev().flat_map(|hierarchy| {
            let local = hierarchy.superclasses.iter();
            let frozen = hierarchy.frozen_superclasses.iter().flat_map(|entries| entries.iter());
            local.chain(frozen)
        }))
    }

    fn track_declaration(&mut self, declaration: &DeclarationId) {
        self.module_declarations
            .entry(declaration.module.clone())
            .or_default()
            .insert(declaration.clone());
    }

    fn maybe_untrack_declaration(&mut self, declaration: &DeclarationId) {
        if self.superclasses.contains_key(declaration) || self.templates.contains_key(declaration) || self.inheritance_policies.contains_key(declaration) {
            return;
        }

        if let Some(declarations) = self.module_declarations.get_mut(&declaration.module) {
            declarations.remove(declaration);
            if declarations.is_empty() {
                self.module_declarations.remove(&declaration.module);
            }
        }
    }

    /// Registers the direct superclass contribution for a declaration.
    pub fn insert(&mut self, class: DeclarationId, superclass: DeclarationId) {
        debug_assert!(
            self.parent.as_ref().is_none_or(|parent| parent.superclass(&class).is_none())
                && self.frozen_superclasses.as_ref().is_none_or(|entries| !entries.contains_key(&class)),
            "local mutation cannot overwrite canonical parent superclass: {class:?}"
        );
        self.track_declaration(&class);
        self.superclasses.insert(class, superclass);
    }

    /// Registers a source or bootstrap declaration's subclassing policy.
    pub fn insert_inheritance_policy(&mut self, declaration: DeclarationId, policy: ClassInheritancePolicy) {
        debug_assert!(
            self.parent.as_ref().is_none_or(|parent| parent.inheritance_policy(&declaration).is_none())
                && self
                    .frozen_inheritance_policies
                    .as_ref()
                    .is_none_or(|entries| !entries.contains_key(&declaration)),
            "local mutation cannot overwrite canonical parent inheritance policy: {declaration:?}"
        );
        self.track_declaration(&declaration);
        self.inheritance_policies.insert(declaration, policy);
    }

    /// Registers a direct superclass edge and its declaration-owned policy.
    pub fn insert_with_inheritance_policy(&mut self, class: DeclarationId, superclass: DeclarationId, policy: ClassInheritancePolicy) {
        let policy_owner = class.clone();
        self.insert(class, superclass);
        self.insert_inheritance_policy(policy_owner, policy);
    }

    /// Registers the declaration-shell-owned generic supertype template.
    pub fn insert_template(&mut self, template: GenericSupertypeTemplate) {
        debug_assert!(
            self.parent
                .as_ref()
                .is_none_or(|parent| parent.supertype_template(&template.declaration).is_none())
                && self
                    .frozen_templates
                    .as_ref()
                    .is_none_or(|entries| !entries.contains_key(&template.declaration)),
            "local mutation cannot overwrite canonical parent supertype template: {:?}",
            template.declaration
        );
        self.track_declaration(&template.declaration);
        self.templates.insert(template.declaration.clone(), template);
    }

    /// Removes direct hierarchy contributions owned by one source module.
    pub fn remove_module(&mut self, module: &telos_modules::identity::ModuleId) {
        let declarations = self.module_declarations.remove(module).unwrap_or_default();
        for declaration in declarations {
            self.remove(&declaration);
        }
    }

    /// Retracts only the direct-superclass contribution for a declaration.
    pub fn remove_superclass(&mut self, declaration: &DeclarationId) {
        self.superclasses.remove(declaration);
        self.maybe_untrack_declaration(declaration);
    }

    /// Retracts only the generic-supertype-template contribution for a declaration.
    pub fn remove_template(&mut self, declaration: &DeclarationId) {
        self.templates.remove(declaration);
        self.maybe_untrack_declaration(declaration);
    }

    /// Fully retires all hierarchy contributions for a declaration.
    pub fn remove(&mut self, declaration: &DeclarationId) {
        self.superclasses.remove(declaration);
        self.templates.remove(declaration);
        self.inheritance_policies.remove(declaration);
        if let Some(declarations) = self.module_declarations.get_mut(&declaration.module) {
            declarations.remove(declaration);
            if declarations.is_empty() {
                self.module_declarations.remove(&declaration.module);
            }
        }
    }
}

#[derive(Debug)]
pub(crate) enum FrozenTypeHierarchyError {
    Allocation(AllocationError),
    DuplicateSuperclass,
    DuplicateTemplate,
    DuplicateInheritancePolicy,
}

impl TypeHierarchy for MapTypeHierarchy {
    fn superclass(&self, declaration: &DeclarationId) -> Option<&DeclarationId> {
        MapTypeHierarchy::superclass(self, declaration)
    }

    fn supertype_template(&self, declaration: &DeclarationId) -> Option<&GenericSupertypeTemplate> {
        MapTypeHierarchy::supertype_template(self, declaration)
    }

    fn inheritance_policy(&self, declaration: &DeclarationId) -> Option<ClassInheritancePolicy> {
        MapTypeHierarchy::inheritance_policy(self, declaration)
    }

    fn is_subclass(&self, sub: &DeclarationId, sup: &DeclarationId) -> bool {
        if sub == sup {
            return true;
        }
        let mut curr = sub;
        let mut visited = HashSet::new();
        visited.insert(curr);
        while let Some(parent) = self.superclass(curr) {
            if parent == sup {
                return true;
            }
            if !visited.insert(parent) {
                // Inheritance cycle detected
                return false;
            }
            curr = parent;
        }
        false
    }
}

/// The result of checking whether `actual` is assignable to `expected`.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum Assignability {
    /// Soundly proven to satisfy the relation.
    Assignable,
    /// Soundly refuted: provable type mismatch / contradiction.
    Refuted {
        actual: TypeId,
        expected: TypeId,
        reason: RefutationReason,
    },
    /// Dynamic boundary requiring runtime check/coercion.
    DynamicBoundary(DynamicBoundaryObligation),
    /// Query is blocked awaiting resolution or cycle breaking.
    Blocked(BlockReason),
    /// Request was cancelled.
    Cancelled,
    /// Query budget was exceeded.
    BudgetExceeded(BudgetReport),
    /// Internal failure occurred.
    InternalFailure(String),
    /// Epistemically uncertain.
    Uncertain,
}

impl Assignability {
    #[inline]
    pub fn is_assignable(&self) -> bool {
        matches!(self, Self::Assignable)
    }

    #[inline]
    pub fn is_refuted(&self) -> bool {
        matches!(self, Self::Refuted { .. })
    }

    #[inline]
    pub fn is_uncertain(&self) -> bool {
        matches!(self, Self::Uncertain | Self::Blocked(_) | Self::Cancelled | Self::BudgetExceeded(_))
    }

    #[inline]
    pub fn is_cancelled(&self) -> bool {
        matches!(self, Self::Cancelled)
    }

    #[inline]
    pub fn is_budget_exceeded(&self) -> bool {
        matches!(self, Self::BudgetExceeded(_))
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum RefutationReason {
    IncompatibleNominal,
    TypeMismatch,
    UnionMemberMismatch,
}

/// Evaluates subtyping with explicit budgets, cancellation, and cycle detection.
#[derive(Clone, Debug)]
enum RelationMemoEntry {
    InProgress,
    Proven,
    Refuted(RelationFailure),
}

/// One traversal's ordered-pair memo; no embedded authority or depth key.
/// The caller must keep the store and environment compatible.
#[derive(Clone, Debug, Default)]
pub struct RelationMemo {
    entries: HashMap<(TypeId, TypeId), RelationMemoEntry>,
    // Peak entered relation depth, independent of the retained memo width.
    // Includes fast paths, memo hits and branches whose entries are removed.
    max_depth_used: u16,
}

impl RelationMemo {
    pub fn new() -> Self {
        Self::default()
    }

    fn get(&self, key: &(TypeId, TypeId)) -> Option<&RelationMemoEntry> {
        self.entries.get(key)
    }

    fn insert(&mut self, key: (TypeId, TypeId), value: RelationMemoEntry) -> Option<RelationMemoEntry> {
        self.entries.insert(key, value)
    }

    fn remove(&mut self, key: &(TypeId, TypeId)) -> Option<RelationMemoEntry> {
        self.entries.remove(key)
    }
}

/// Caller-supplied local authority key for definitive relation reuse (`SCN-009`).
/// Not a portable identity or independent authentication of the environment.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub struct RelationAuthorityKey {
    pub store_id: crate::types::id::TypeStoreId,
    pub variance_epoch: u64,
    /// Explicit generation of the checker hierarchy and attached read authority.
    pub hierarchy_token: u64,
    /// Exact contextual constraint identity; zero denotes the bare path.
    pub assumptions_token: u64,
}

#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub struct DefinitiveRelationKey {
    pub authority: RelationAuthorityKey,
    pub sub: TypeId,
    pub sup: TypeId,
}

#[derive(Clone, Debug)]
pub enum DefinitiveRelationValue {
    Proven { evidence: crate::types::outcome::RelationEvidence },
    Refuted(RelationFailure),
}

#[derive(Clone, Debug)]
pub struct DefinitiveRelationEntry<D = ()> {
    pub value: DefinitiveRelationValue,
    /// Greatest relation-entry depth reached by the successful traversal.
    pub max_depth_used: u16,
    pub extra: D,
}

/// Bounded checker-control definitive subtype cache (`SCN-009`).
/// The bounded wrapper admits final Proven or definitive mismatch outcomes;
/// it does not independently track whether a blocked recursive branch was
/// encountered. Caller-supplied authority and scope govern reuse.
///
/// Architecture: `docs/spec/arch/semantic/foundations/relation-outcomes.md`.
#[derive(Clone, Debug)]
pub struct ScopedRelationCache<D = ()> {
    entries: HashMap<DefinitiveRelationKey, DefinitiveRelationEntry<D>>,
    order: std::collections::VecDeque<DefinitiveRelationKey>,
    max_entries: usize,
    pub lookups: u64,
    pub hits: u64,
    pub misses: u64,
}

impl<D> Default for ScopedRelationCache<D> {
    fn default() -> Self {
        Self::with_capacity(4096)
    }
}

impl<D> ScopedRelationCache<D> {
    pub fn with_capacity(max_entries: usize) -> Self {
        Self {
            entries: HashMap::new(),
            order: std::collections::VecDeque::new(),
            max_entries: max_entries.max(1),
            lookups: 0,
            hits: 0,
            misses: 0,
        }
    }

    pub fn get(&mut self, key: &DefinitiveRelationKey) -> Option<&DefinitiveRelationEntry<D>> {
        self.lookups += 1;
        match self.entries.get(key) {
            Some(entry) => {
                self.hits += 1;
                Some(entry)
            }
            None => {
                self.misses += 1;
                None
            }
        }
    }

    pub fn insert(&mut self, key: DefinitiveRelationKey, entry: DefinitiveRelationEntry<D>) {
        if let std::collections::hash_map::Entry::Occupied(mut e) = self.entries.entry(key) {
            e.insert(entry);
            return;
        }
        while self.entries.len() >= self.max_entries {
            if let Some(evicted) = self.order.pop_front() {
                self.entries.remove(&evicted);
            } else {
                break;
            }
        }
        self.order.push_back(key);
        self.entries.insert(key, entry);
    }

    /// Retires an entry rejected by its caller's evidence merge.
    pub(crate) fn remove(&mut self, key: &DefinitiveRelationKey) {
        if self.entries.remove(key).is_some() {
            self.order.retain(|queued| queued != key);
        }
    }

    pub fn len(&self) -> usize {
        self.entries.len()
    }

    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }
}

pub fn check_subtype_bounded(
    store: &mut TypeStore,
    hierarchy: &dyn TypeHierarchy,
    sub: TypeId,
    sup: TypeId,
    budget: &mut QueryBudget,
    cancellation: &CancellationToken,
) -> RelationOutcome {
    #[cfg(feature = "perf-observability")]
    telos_observability::PerfContext::current_thread().record_counter(telos_observability::PerfCounter::TypeRelationSubtypeChecks, 1);
    let mut visited = RelationMemo::new();
    budget.begin_relation_query();
    check_subtype_impl(store, hierarchy, sub, sup, budget, cancellation, &mut visited, 0).normalize_refutation()
}

/// A subtype obligation inside an active relation/proof traversal. Do not
/// reset the enclosing pair counter; report the entered depth to its owner.
pub(crate) fn check_subtype_nested(
    store: &mut TypeStore,
    hierarchy: &dyn TypeHierarchy,
    sub: TypeId,
    sup: TypeId,
    budget: &mut QueryBudget,
    cancellation: &CancellationToken,
    depth: u16,
    peak: &mut u16,
) -> RelationOutcome {
    let mut memo = RelationMemo::new();
    let outcome = check_subtype_impl(store, hierarchy, sub, sup, budget, cancellation, &mut memo, depth);
    *peak = (*peak).max(memo.max_depth_used);
    outcome.normalize_refutation()
}

/// Checks `sub <: sup` using a query-scoped definitive relation cache (`SCN-009`).
///
/// Polls cancellation and charges one step on an accepted hit. The depth
/// guard uses the greatest entered relation depth, including memo hits.
/// Only admits final Proven or definitive Refuted outcomes.
pub fn check_subtype_bounded_with_cache<D>(
    store: &mut TypeStore,
    hierarchy: &dyn TypeHierarchy,
    sub: TypeId,
    sup: TypeId,
    budget: &mut QueryBudget,
    cancellation: &CancellationToken,
    cache: &mut ScopedRelationCache<D>,
    authority: RelationAuthorityKey,
    capture_extra: impl FnOnce() -> D,
    replay_extra: impl FnOnce(&D),
) -> RelationOutcome {
    #[cfg(feature = "perf-observability")]
    telos_observability::PerfContext::current_thread().record_counter(telos_observability::PerfCounter::TypeRelationSubtypeChecks, 1);
    if cancellation.is_cancelled() {
        return RelationOutcome::Cancelled;
    }
    let key = DefinitiveRelationKey { authority, sub, sup };
    if let Some(entry) = cache.get(&key)
        && entry.max_depth_used <= budget.max_type_depth
    {
        if let Err(report) = budget.charge_step() {
            return RelationOutcome::BudgetExceeded(report);
        }
        #[cfg(feature = "perf-observability")]
        telos_observability::PerfContext::current_thread().record_counter(telos_observability::PerfCounter::RelationScopedCacheHits, 1);
        replay_extra(&entry.extra);
        return match &entry.value {
            DefinitiveRelationValue::Proven { evidence } => {
                #[cfg(feature = "perf-observability")]
                if !evidence.notes.is_empty() {
                    telos_observability::PerfContext::current_thread().record_counter(telos_observability::PerfCounter::RelationHitEvidenceClones, 1);
                }
                RelationOutcome::Proven {
                    value: (),
                    evidence: evidence.clone(),
                }
            }
            DefinitiveRelationValue::Refuted(failure) => RelationOutcome::Refuted(failure.clone()).normalize_refutation(),
        };
    }

    #[cfg(feature = "perf-observability")]
    telos_observability::PerfContext::current_thread().record_counter(telos_observability::PerfCounter::RelationScopedCacheMisses, 1);

    let mut visited = RelationMemo::new();
    budget.begin_relation_query();
    let outcome = check_subtype_impl(store, hierarchy, sub, sup, budget, cancellation, &mut visited, 0).normalize_refutation();
    let max_depth_used = visited.max_depth_used;
    let definitive = match &outcome {
        RelationOutcome::Proven { evidence, .. } => Some(DefinitiveRelationValue::Proven { evidence: evidence.clone() }),
        RelationOutcome::Refuted(failure) if is_definitive_mismatch(failure) => Some(DefinitiveRelationValue::Refuted(failure.clone())),
        _ => None,
    };
    if let Some(value) = definitive {
        let extra = capture_extra();
        cache.insert(key, DefinitiveRelationEntry { value, max_depth_used, extra });
    }
    outcome
}

/// Logical quantifier combining the branch relations of one compound judgment.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum RelationConnective {
    /// Conjunction: every branch must be proven (source unions, generic
    /// arguments, callable parameters, family members).
    All,
    /// Disjunction: one proven branch suffices (target unions).
    Any,
}

/// Returns `true` only for definitive subtype refutations, never for
/// non-definitive limits/cycles or opaque failures.
pub(crate) fn is_definitive_mismatch(failure: &RelationFailure) -> bool {
    failure.is_definitive_mismatch()
}

/// The single authority for folding branch outcomes of a quantified relation.
///
/// `Blocked`, non-definitive failures (`CycleDetected`, `DepthExceeded`,
/// `Custom`), and `DynamicBoundary` are epistemic: they are recorded and the
/// fold continues, so an unresolved early branch never hides a later decisive
/// one (a definitive refutation for [`RelationConnective::All`], `Proven` for
/// [`RelationConnective::Any`]). Operational terminals (`Cancelled`,
/// `BudgetExceeded`, `InternalFailure`) stop the fold immediately because the
/// computation itself cannot validly continue.
///
/// Unresolved precedence is isolated in [`RelationReducer::finish`]: a
/// `Blocked` branch dominates a non-definitive failure, which in turn
/// dominates a `DynamicBoundary` one, since a runtime check cannot discharge a
/// branch whose static relation is still undecided.
struct RelationReducer {
    connective: RelationConnective,
    /// Failure published when the connective decides falsity via definitive mismatches.
    failure: RelationFailure,
    non_definitive: Option<RelationFailure>,
    blocked: Option<BlockReason>,
    dynamic: Option<DynamicBoundaryObligation>,
}

impl RelationReducer {
    fn new(connective: RelationConnective, failure: RelationFailure) -> Self {
        Self {
            connective,
            failure,
            non_definitive: None,
            blocked: None,
            dynamic: None,
        }
    }

    /// Folds one branch outcome; `Break` carries the decided aggregate.
    fn observe(&mut self, outcome: RelationOutcome) -> std::ops::ControlFlow<RelationOutcome> {
        use std::ops::ControlFlow::{Break, Continue};
        match (self.connective, outcome) {
            (RelationConnective::All, RelationOutcome::Proven { .. }) => Continue(()),
            (RelationConnective::All, RelationOutcome::Refuted(failure)) => {
                if is_definitive_mismatch(&failure) {
                    Break(RelationOutcome::Refuted(self.failure.clone()))
                } else {
                    if self.non_definitive.is_none() {
                        self.non_definitive = Some(failure);
                    }
                    Continue(())
                }
            }
            (RelationConnective::Any, proven @ RelationOutcome::Proven { .. }) => Break(proven),
            (RelationConnective::Any, RelationOutcome::Refuted(failure)) => {
                if !is_definitive_mismatch(&failure) && self.non_definitive.is_none() {
                    self.non_definitive = Some(failure);
                }
                Continue(())
            }
            (_, RelationOutcome::Blocked(reason)) => {
                self.blocked = Some(match self.blocked.take() {
                    Some(previous) => previous.join(reason),
                    None => reason,
                });
                Continue(())
            }
            (_, RelationOutcome::DynamicBoundary(obligation)) => {
                if self.dynamic.is_none() {
                    self.dynamic = Some(obligation);
                }
                Continue(())
            }
            (_, terminal @ (RelationOutcome::Cancelled | RelationOutcome::BudgetExceeded(_) | RelationOutcome::InternalFailure(_))) => Break(terminal),
        }
    }

    /// Publishes the aggregate once every branch was observed without a break.
    fn finish(self) -> RelationOutcome {
        if let Some(reason) = self.blocked {
            return RelationOutcome::Blocked(reason);
        }
        if let Some(failure) = self.non_definitive {
            return RelationOutcome::Refuted(failure);
        }
        if let Some(obligation) = self.dynamic {
            return RelationOutcome::DynamicBoundary(obligation);
        }
        match self.connective {
            RelationConnective::All => RelationOutcome::proven(()),
            RelationConnective::Any => RelationOutcome::Refuted(self.failure),
        }
    }
}

/// Folds `outcome` into `reducer`, returning from the enclosing function when
/// the quantified relation is decided.
macro_rules! observe_branch {
    ($reducer:expr, $outcome:expr) => {
        if let std::ops::ControlFlow::Break(decided) = $reducer.observe($outcome) {
            return decided;
        }
    };
}

/// One ordered structural lane of a Tuple or Pack: required fixed entries
/// followed by an anonymous remainder admitting zero or more further entries.
struct OrderedLane<'a> {
    fixed: Vec<&'a TupleTypeElement>,
    remainder: AnonymousTupleRemainder,
}

/// The positional and labeled lanes of a Tuple or Pack, compared lane-locally.
struct OrderedProduct<'a> {
    positional: OrderedLane<'a>,
    labeled: OrderedLane<'a>,
}

impl<'a> OrderedProduct<'a> {
    /// Tuple admission treats an explicitly typed Any tail like an
    /// unconstrained tail without changing canonical declaration identity.
    fn tuple(elements: &'a [TupleTypeElement], positional_remainder: AnonymousTupleRemainder, labeled_remainder: AnonymousTupleRemainder, any: TypeId) -> Self {
        let bound = |remainder| match remainder {
            AnonymousTupleRemainder::Typed(ty) if ty == any => AnonymousTupleRemainder::Unconstrained,
            remainder => remainder,
        };
        Self::of(elements, bound(positional_remainder), bound(labeled_remainder))
    }

    fn empty() -> Self {
        Self::of(&[], AnonymousTupleRemainder::None, AnonymousTupleRemainder::None)
    }

    fn of(elements: &'a [TupleTypeElement], positional_remainder: AnonymousTupleRemainder, labeled_remainder: AnonymousTupleRemainder) -> Self {
        Self {
            positional: OrderedLane {
                fixed: elements.iter().filter(|element| element.label.is_none()).collect(),
                remainder: positional_remainder,
            },
            labeled: OrderedLane {
                fixed: elements.iter().filter(|element| element.label.is_some()).collect(),
                remainder: labeled_remainder,
            },
        }
    }
}

/// Relates two ordered products (`docs/spec/lang/product/recognized-products.md` §4).
///
/// Both lanes are ordered: target fixed entry `i` is compared with source
/// fixed entry `i` only, and labeled entries must agree on the label at that
/// position. A source remainder may hold zero entries, so it never satisfies
/// a target fixed-entry deficit. Surplus source fixed entries are admitted
/// only by the target remainder, and remainders then relate lane-locally.
/// Shape refutations are decisive before any element relation runs, and the
/// element relations fold through one [`RelationConnective::All`] reducer.
#[allow(clippy::too_many_arguments)]
fn check_ordered_product_subtype(
    store: &mut TypeStore,
    hierarchy: &dyn TypeHierarchy,
    source: OrderedProduct<'_>,
    target: OrderedProduct<'_>,
    failure: RelationFailure,
    budget: &mut QueryBudget,
    cancellation: &CancellationToken,
    visited: &mut RelationMemo,
    depth: u16,
) -> RelationOutcome {
    let lanes = [(&source.positional, &target.positional), (&source.labeled, &target.labeled)];
    for (source_lane, target_lane) in lanes {
        if !ordered_lane_shape_compatible(source_lane, target_lane) {
            return RelationOutcome::Refuted(failure);
        }
    }
    let mut reducer = RelationReducer::new(RelationConnective::All, failure);
    for (source_lane, target_lane) in lanes {
        for (source_entry, target_entry) in source_lane.fixed.iter().zip(target_lane.fixed.iter()) {
            observe_branch!(
                reducer,
                check_subtype_impl(store, hierarchy, source_entry.ty, target_entry.ty, budget, cancellation, visited, depth + 1)
            );
        }
        let surplus = &source_lane.fixed[target_lane.fixed.len()..];
        if !surplus.is_empty()
            && let AnonymousTupleRemainder::Typed(target_elem) = target_lane.remainder
        {
            for entry in surplus {
                observe_branch!(
                    reducer,
                    check_subtype_impl(store, hierarchy, entry.ty, target_elem, budget, cancellation, visited, depth + 1)
                );
            }
        }
        if let (AnonymousTupleRemainder::Typed(source_elem), AnonymousTupleRemainder::Typed(target_elem)) = (source_lane.remainder, target_lane.remainder) {
            observe_branch!(
                reducer,
                check_subtype_impl(store, hierarchy, source_elem, target_elem, budget, cancellation, visited, depth + 1)
            );
        }
    }
    reducer.finish()
}

/// Returns `true` when the lane shapes are compatible (before checking element subtyping).
fn ordered_lane_shape_compatible(source: &OrderedLane<'_>, target: &OrderedLane<'_>) -> bool {
    use AnonymousTupleRemainder::{None as Closed, Typed, Unconstrained};
    // Fixed-prefix rule: a remainder cannot establish a required entry.
    if source.fixed.len() < target.fixed.len() {
        return false;
    }
    for (source_entry, target_entry) in source.fixed.iter().zip(target.fixed.iter()) {
        if source_entry.label != target_entry.label {
            return false;
        }
    }
    let surplus = &source.fixed[target.fixed.len()..];
    if !surplus.is_empty() && matches!(target.remainder, Closed) {
        return false;
    }
    match (source.remainder, target.remainder) {
        (Closed, _) | (_, Unconstrained) | (Typed(_), Typed(_)) => true,
        (Typed(_) | Unconstrained, Closed) | (Unconstrained, Typed(_)) => false,
    }
}

/// Normalize an exact rest value role to the Pack of values it admits.
/// This only proves same-mode callable relations; selector-domain coverage
/// across differing layouts remains a separate relation.
fn callable_rest_capture_domain(store: &mut TypeStore, parameter: &super::store::CallableParameterType) -> Option<TypeId> {
    use AnonymousTupleRemainder::{None as Closed, Typed, Unconstrained};
    use telos_ast::ast::RestMode as M;
    use telos_type_meta::declaration::RestValueKindRef as R;
    let remainder = match parameter.rest_value? {
        R::Lane => {
            // Compare capture domains in the same internal ordered product as
            // element rests. This conversion is local to callable variance.
            if let Some(shape) = store.tuple_shape(parameter.ty) {
                let elements = shape.positional_fixed.iter().chain(shape.labeled_fixed).cloned().collect();
                return store.open_pack(elements, shape.positional_tail, shape.labeled_tail).ok();
            }
            return store.is_structural_rest_lane_operand(parameter.ty).then_some(parameter.ty);
        }
        R::Unconstrained if parameter.ty == store.any() => Unconstrained,
        R::Unconstrained => return None,
        R::Element if parameter.ty == store.any() => Unconstrained,
        R::Element if store.is_proper_type(parameter.ty) => Typed(parameter.ty),
        R::Element => return None,
    };
    let (positionals, labeled) = match parameter.rest {
        M::Positional => (remainder, Closed),
        M::Labeled => (Closed, remainder),
        M::Complete => (remainder, remainder),
        M::None => return None,
    };
    store.open_pack(Box::new([]), positionals, labeled).ok()
}

/// Normalize a concrete declaration's raw argument product independently
/// of its physical rest binding layout. A complete capture is decomposed
/// only when its contract is a concrete ordered Pack; symbolic correlations
/// are not approximated by independent element constraints.
fn declared_argument_pack(
    store: &mut TypeStore,
    domain: &telos_common::selector::SurfaceRestDomain,
    callable: &super::store::CallableType,
) -> Result<TypeId, super::row::RestSpecializationError> {
    use super::row::{RestSpecializationError as E, declared_rest_domain};
    use AnonymousTupleRemainder::{None as Closed, Typed, Unconstrained};
    use telos_ast::ast::RestMode as M;
    use telos_common::selector::SurfaceRestDomain;
    let SurfaceRestDomain::Declared(declared) = domain else {
        return Err(E::InvalidDeclaration);
    };
    if declared_rest_domain(declared.fixed().clone(), &callable.parameters).as_ref() != Some(domain) {
        return Err(E::InvalidDeclaration);
    }
    let mut fixed_pos = Vec::new();
    let mut fixed_lab = Vec::new();
    let mut capture_pos = Vec::new();
    let mut capture_lab = Vec::new();
    let mut pos_remainder = Closed;
    let mut lab_remainder = Closed;
    for parameter in callable.parameters.iter() {
        if !store.is_proper_type(parameter.ty) {
            return Err(E::InvalidDeclaration);
        }
        if parameter.rest == M::None {
            let element = TupleTypeElement {
                label: parameter.label.clone(),
                ty: parameter.ty,
            };
            if element.label.is_none() {
                fixed_pos.push(element);
            } else {
                fixed_lab.push(element);
            }
            continue;
        }
        let capture = callable_rest_capture_domain(store, parameter).ok_or(E::InvalidDeclaration)?;
        let TypeData::Pack(pack) = store.get(capture) else {
            return Err(E::Unresolved);
        };
        let pos = matches!(parameter.rest, M::Positional | M::Complete);
        let lab = matches!(parameter.rest, M::Labeled | M::Complete);
        // A capture can never contain slots belonging to the opposite lane.
        // A mandatory opposite-lane element therefore cannot be normalized.
        for element in pack.elements.iter() {
            if element.label.is_none() && pos {
                capture_pos.push(element.clone());
            } else if element.label.is_some() && lab {
                capture_lab.push(element.clone());
            } else {
                return Err(E::Unresolved);
            }
        }
        let normalize_remainder = |remainder| match remainder {
            Typed(ty) if ty == store.any() => Unconstrained,
            other => other,
        };
        if pos {
            pos_remainder = normalize_remainder(pack.positional_remainder);
        }
        if lab {
            lab_remainder = normalize_remainder(pack.labeled_remainder);
        }
    }
    fixed_pos.extend(capture_pos);
    fixed_lab.extend(capture_lab);
    fixed_pos.extend(fixed_lab);
    store
        .open_pack(fixed_pos.into_boxed_slice(), pos_remainder, lab_remainder)
        .map_err(|_| E::Unresolved)
}

fn check_subtype_impl(
    store: &mut TypeStore,
    hierarchy: &dyn TypeHierarchy,
    sub: TypeId,
    sup: TypeId,
    budget: &mut QueryBudget,
    cancellation: &CancellationToken,
    visited: &mut RelationMemo,
    depth: u16,
) -> RelationOutcome {
    #[cfg(feature = "perf-observability")]
    telos_observability::PerfContext::current_thread().record_counter(telos_observability::PerfCounter::TypeRelationSteps, 1);
    if cancellation.is_cancelled() {
        return RelationOutcome::Cancelled;
    }
    visited.max_depth_used = visited.max_depth_used.max(depth);
    let memo_entry = visited.get(&(sub, sup));
    // Reuse is not another pair expansion, but it still occurs at a
    // recursive relation entry and must respect the current depth cap.
    // Preserve existing step/pair charge precedence on a cold miss.
    if memo_entry.is_some() && depth > budget.max_type_depth {
        return RelationOutcome::BudgetExceeded(BudgetReport::new(
            crate::types::outcome::BudgetKind::TypeDepth,
            budget.max_type_depth.into(),
            depth.into(),
        ));
    }
    match memo_entry {
        Some(RelationMemoEntry::InProgress) => return RelationOutcome::Blocked(BlockReason::RecursiveFixpoint),
        Some(RelationMemoEntry::Proven) => {
            #[cfg(feature = "perf-observability")]
            telos_observability::PerfContext::current_thread().record_counter(telos_observability::PerfCounter::TypeRelationMemoHits, 1);
            return RelationOutcome::proven(());
        }
        Some(RelationMemoEntry::Refuted(failure)) => {
            #[cfg(feature = "perf-observability")]
            telos_observability::PerfContext::current_thread().record_counter(telos_observability::PerfCounter::TypeRelationMemoHits, 1);
            return RelationOutcome::Refuted(failure.clone());
        }
        None => {
            #[cfg(feature = "perf-observability")]
            {
                let perf = telos_observability::PerfContext::current_thread();
                perf.record_counter(telos_observability::PerfCounter::TypeRelationMemoMisses, 1);
                perf.record_counter(telos_observability::PerfCounter::TypeRelationPairsEvaluated, 1);
            }
        }
    }
    if let Err(report) = budget.charge_step() {
        return RelationOutcome::BudgetExceeded(report);
    }
    if let Err(report) = budget.charge_pair() {
        return RelationOutcome::BudgetExceeded(report);
    }
    if depth > budget.max_type_depth {
        return RelationOutcome::BudgetExceeded(BudgetReport::new(
            crate::types::outcome::BudgetKind::TypeDepth,
            budget.max_type_depth.into(),
            depth.into(),
        ));
    }

    if sub == sup {
        return RelationOutcome::proven(());
    }

    // Only proper `Type` forms participate in ordinary value subtyping. An
    // unsaturated constructor or type lambda may be equal to itself, but it
    // must not inherit the blanket `Object` relation or bottom relation just
    // because its representation lives in the canonical type store.
    if store.kind_of(sub) != super::id::KindId::TYPE || store.kind_of(sup) != super::id::KindId::TYPE {
        return RelationOutcome::Refuted(RelationFailure::TypeMismatch { actual: sub, expected: sup });
    }

    // A required literal Never component gives a Tuple an empty domain,
    // without erasing the canonical shape or proving any slot is readable.
    if sub == store.never()
        || matches!(store.get(sub), TypeData::Tuple(tuple)
            if tuple.elements.iter().any(|element| element.ty == store.never()))
    {
        return RelationOutcome::proven(());
    }

    if sup == store.any() {
        return RelationOutcome::proven(());
    }

    if sub == store.any() {
        return RelationOutcome::Refuted(RelationFailure::TypeMismatch { actual: sub, expected: sup });
    }

    visited.insert((sub, sup), RelationMemoEntry::InProgress);

    let res = (|| {
        // T1083–T1086: the intrinsic type-value lattice is semantic,
        // not a chain of ordinary nominal class inheritance. Bound checks
        // use the same bounded relation and keep its terminal outcomes.
        use super::classifier::{TypeValueCarrier, type_value_carrier};
        if let Some(target) = type_value_carrier(store, sup) {
            let source = type_value_carrier(store, sub).or_else(|| {
                // A class object denotes its instance family. A non-generic
                // class has its exact nominal proper type; for a generic
                // origin without a proper nominal form, only Any is certified
                // here. Do not fabricate an applied instance type.
                if let TypeData::ClassObject { declaration } = store.get(sub).clone() {
                    Some(TypeValueCarrier::Meta(store.nominal_type_id(&declaration).unwrap_or_else(|| store.any())))
                } else {
                    None
                }
            });
            if let Some(source) = source {
                let mismatch = || RelationOutcome::Refuted(RelationFailure::TypeMismatch { actual: sub, expected: sup });
                return match (source, target) {
                    (_, TypeValueCarrier::AnyForm) => RelationOutcome::proven(()),
                    (TypeValueCarrier::Form(actual), TypeValueCarrier::Form(expected)) => {
                        if actual == expected {
                            RelationOutcome::proven(())
                        } else {
                            mismatch()
                        }
                    }
                    _ => match (source.proper_bound(store.any()), target.proper_bound(store.any())) {
                        (Some((actual, actual_strength)), Some((expected, expected_strength))) if actual_strength >= expected_strength => {
                            check_subtype_impl(store, hierarchy, actual, expected, budget, cancellation, visited, depth + 1)
                        }
                        _ => mismatch(),
                    },
                };
            }
            // An exact proper type value carries its denotation; this proves
            // SubtypeOf bounds, but does not by itself certify a TestOf witness.
            if let TypeData::Exact(value) = store.get(sub)
                && let TypeValueCarrier::SubtypeOf(bound) = target
                && let Some(crate::static_value::StaticValueData::Type(term)) = store.value_data(*value).cloned()
                && store.kind_of(term) == super::id::KindId::TYPE
            {
                return check_subtype_impl(store, hierarchy, term, bound, budget, cancellation, visited, depth + 1);
            }
        }

        // Borrowed fast-path for common leaf/nominal comparisons without cloning TypeData.
        if let (TypeData::Nominal { declaration: sub_decl }, TypeData::Nominal { declaration: sup_decl }) = (store.get(sub), store.get(sup)) {
            return if hierarchy.is_subclass(sub_decl, sup_decl) {
                RelationOutcome::proven(())
            } else {
                RelationOutcome::Refuted(RelationFailure::IncompatibleNominal {
                    actual: sub_decl.clone(),
                    expected: sup_decl.clone(),
                })
            };
        }

        let sub_data = store.get(sub).clone();
        let sup_data = store.get(sup).clone();
        let any = store.any();

        match (sub_data, sup_data) {
            (TypeData::Union(members), _) => {
                // Source union is ALL: `A | B <: T` iff `A <: T` and `B <: T`.
                let mut reducer = RelationReducer::new(RelationConnective::All, RelationFailure::UnionMemberMismatch { actual: sub, expected: sup });
                for &m in members.iter() {
                    observe_branch!(reducer, check_subtype_impl(store, hierarchy, m, sup, budget, cancellation, visited, depth + 1));
                }
                reducer.finish()
            }
            (_, TypeData::Union(members)) => {
                // Target union is ANY: `T <: A | B` iff `T <: A` or `T <: B`.
                let mut reducer = RelationReducer::new(RelationConnective::Any, RelationFailure::TypeMismatch { actual: sub, expected: sup });
                for &m in members.iter() {
                    observe_branch!(reducer, check_subtype_impl(store, hierarchy, sub, m, budget, cancellation, visited, depth + 1));
                }
                reducer.finish()
            }
            (_, TypeData::Intersection(members)) => {
                // Target intersection is ALL: `T <: A & B` requires both
                // `T <: A` and `T <: B` (T0508).
                let mut reducer = RelationReducer::new(RelationConnective::All, RelationFailure::TypeMismatch { actual: sub, expected: sup });
                for &m in members.iter() {
                    observe_branch!(reducer, check_subtype_impl(store, hierarchy, sub, m, budget, cancellation, visited, depth + 1));
                }
                reducer.finish()
            }
            (TypeData::Intersection(members), _) => {
                // Every intersection is contained in each factor. Therefore a
                // single factor known to be below `T` proves `A & B <: T`.
                // This rule is deliberately proof-conservative: failure to
                // find such a factor is not a proof that the intersection is
                // nonempty or unrelated.
                let mut reducer = RelationReducer::new(RelationConnective::Any, RelationFailure::TypeMismatch { actual: sub, expected: sup });
                for &m in members.iter() {
                    observe_branch!(reducer, check_subtype_impl(store, hierarchy, m, sup, budget, cancellation, visited, depth + 1));
                }
                reducer.finish()
            }
            (TypeData::ClassObject { declaration: sub_decl }, TypeData::ClassObject { declaration: sup_decl }) => {
                if hierarchy.is_subclass(&sub_decl, &sup_decl) {
                    RelationOutcome::proven(())
                } else {
                    RelationOutcome::Refuted(RelationFailure::IncompatibleNominal {
                        actual: sub_decl,
                        expected: sup_decl,
                    })
                }
            }
            (TypeData::Nominal { declaration: sub_decl }, TypeData::Nominal { declaration: sup_decl }) => {
                if hierarchy.is_subclass(&sub_decl, &sup_decl) {
                    RelationOutcome::proven(())
                } else {
                    RelationOutcome::Refuted(RelationFailure::IncompatibleNominal {
                        actual: sub_decl,
                        expected: sup_decl,
                    })
                }
            }
            (TypeData::Nominal { declaration: sub_decl }, TypeData::Applied { .. }) => {
                if let Some(template) = hierarchy.supertype_template(&sub_decl) {
                    check_subtype_impl(store, hierarchy, template.supertype, sup, budget, cancellation, visited, depth + 1)
                } else {
                    RelationOutcome::Refuted(RelationFailure::TypeMismatch { actual: sub, expected: sup })
                }
            }
            (TypeData::Applied { .. }, TypeData::Nominal { .. }) => match project_direct_supertype(store, hierarchy, sub) {
                Some(supertype) => check_subtype_impl(store, hierarchy, supertype, sup, budget, cancellation, visited, depth + 1),
                None => RelationOutcome::Refuted(RelationFailure::TypeMismatch { actual: sub, expected: sup }),
            },

            (
                TypeData::Applied {
                    origin: sub_orig,
                    arguments: sub_args,
                },
                TypeData::Applied {
                    origin: sup_orig,
                    arguments: sup_args,
                },
            ) => {
                if sub_orig == sup_orig {
                    // If origins match, check arguments against declaration variance
                    if sub_args.len() == sup_args.len() {
                        let origin_decl = match store.get(sub_orig) {
                            TypeData::Nominal { declaration } => Some(declaration.clone()),
                            _ => None,
                        };

                        // Argument-wise conjunction: every argument must relate
                        // under its declared variance.
                        let mut reducer = RelationReducer::new(RelationConnective::All, RelationFailure::TypeMismatch { actual: sub, expected: sup });
                        for (idx, (&a_sub, &a_sup)) in sub_args.iter().zip(sup_args.iter()).enumerate() {
                            let (Some(a_sub), Some(a_sup)) = (a_sub.as_type_id(), a_sup.as_type_id()) else {
                                if a_sub == a_sup {
                                    continue;
                                }
                                return RelationOutcome::Refuted(RelationFailure::TypeMismatch { actual: sub, expected: sup });
                            };
                            let variance = origin_decl
                                .as_ref()
                                .and_then(|decl| store.get_parameter_variance(decl, idx as u32))
                                .unwrap_or(Variance::Invariant);

                            match variance {
                                Variance::Covariant => {
                                    // Covariant: a_sub <: a_sup
                                    observe_branch!(
                                        reducer,
                                        check_subtype_impl(store, hierarchy, a_sub, a_sup, budget, cancellation, visited, depth + 1)
                                    );
                                }
                                Variance::Contravariant => {
                                    // Contravariant: a_sup <: a_sub
                                    observe_branch!(
                                        reducer,
                                        check_subtype_impl(store, hierarchy, a_sup, a_sub, budget, cancellation, visited, depth + 1)
                                    );
                                }
                                // Invariant: a_sub == a_sup (fast-path TypeId identity or
                                // bounded semantic equality as both directions).
                                Variance::Invariant if a_sub == a_sup => {}
                                Variance::Invariant => {
                                    observe_branch!(
                                        reducer,
                                        check_subtype_impl(store, hierarchy, a_sub, a_sup, budget, cancellation, visited, depth + 1)
                                    );
                                    observe_branch!(
                                        reducer,
                                        check_subtype_impl(store, hierarchy, a_sup, a_sub, budget, cancellation, visited, depth + 1)
                                    );
                                }
                            }
                        }
                        reducer.finish()
                    } else {
                        RelationOutcome::Refuted(RelationFailure::TypeMismatch { actual: sub, expected: sup })
                    }
                } else {
                    match project_direct_supertype(store, hierarchy, sub) {
                        Some(supertype) => check_subtype_impl(store, hierarchy, supertype, sup, budget, cancellation, visited, depth + 1),
                        None => RelationOutcome::Refuted(RelationFailure::TypeMismatch { actual: sub, expected: sup }),
                    }
                }
            }

            (
                TypeData::ExactCase {
                    variant: sub_var,
                    enum_type: sub_enum,
                },
                TypeData::ExactCase {
                    variant: sup_var,
                    enum_type: sup_enum,
                },
            ) => {
                if sub_var == sup_var {
                    check_subtype_impl(store, hierarchy, sub_enum, sup_enum, budget, cancellation, visited, depth + 1)
                } else {
                    RelationOutcome::Refuted(RelationFailure::TypeMismatch { actual: sub, expected: sup })
                }
            }
            (TypeData::ExactCase { enum_type, .. }, _) => check_subtype_impl(store, hierarchy, enum_type, sup, budget, cancellation, visited, depth + 1),

            (TypeData::Exact(sub_val), TypeData::Exact(sup_val)) => {
                if sub_val == sup_val {
                    RelationOutcome::proven(())
                } else {
                    RelationOutcome::Refuted(RelationFailure::TypeMismatch { actual: sub, expected: sup })
                }
            }
            (TypeData::Exact(sub_val), TypeData::TypeForm(expected_kind)) => {
                if let Some(crate::static_value::StaticValueData::Type(term)) = store.value_data(sub_val).cloned()
                    && store.kind_of(term) == expected_kind
                {
                    RelationOutcome::proven(())
                } else {
                    RelationOutcome::Refuted(RelationFailure::TypeMismatch { actual: sub, expected: sup })
                }
            }
            (TypeData::Exact(sub_val), _) => {
                if let Some(classifier) = store.value_classifier(sub_val) {
                    check_subtype_impl(store, hierarchy, classifier, sup, budget, cancellation, visited, depth + 1)
                } else {
                    RelationOutcome::Refuted(RelationFailure::TypeMismatch { actual: sub, expected: sup })
                }
            }

            (TypeData::AssociatedProjection(sub_projection), TypeData::AssociatedProjection(sup_projection)) => {
                if sub_projection == sup_projection {
                    RelationOutcome::proven(())
                } else {
                    RelationOutcome::Blocked(BlockReason::RecursiveFixpoint)
                }
            }
            (TypeData::AssociatedProjection(_), _) | (_, TypeData::AssociatedProjection(_)) => RelationOutcome::Blocked(BlockReason::RecursiveFixpoint),

            // `S <: S::Surface`, and so `X <: S::Surface` whenever `X <: S`.
            (_, TypeData::TypeMemberProjection(_)) if super::projection::behavioral_surface_subject(store, sup).is_some_and(|subject| subject == sub) => {
                RelationOutcome::proven(())
            }
            (_, TypeData::TypeMemberProjection(_))
                if let Some(subject) = super::projection::behavioral_surface_subject(store, sup)
                    && check_subtype_impl(store, hierarchy, sub, subject, budget, cancellation, visited, depth + 1).is_proven() =>
            {
                RelationOutcome::proven(())
            }
            // A ground nominal surface projection relates through its computed row.
            (TypeData::TypeMemberProjection(_), _)
                if let Some(subject) = super::projection::behavioral_surface_subject(store, sub)
                    && let Some(surface) = hierarchy.behavioral_surface(store, subject) =>
            {
                check_subtype_impl(store, hierarchy, surface, sup, budget, cancellation, visited, depth + 1)
            }
            (_, TypeData::TypeMemberProjection(_))
                if let Some(subject) = super::projection::behavioral_surface_subject(store, sup)
                    && let Some(surface) = hierarchy.behavioral_surface(store, subject) =>
            {
                check_subtype_impl(store, hierarchy, sub, surface, budget, cancellation, visited, depth + 1)
            }
            (TypeData::TypeMemberProjection(sub_projection), TypeData::TypeMemberProjection(sup_projection)) => {
                if sub_projection == sup_projection {
                    RelationOutcome::proven(())
                } else {
                    RelationOutcome::Blocked(BlockReason::RecursiveFixpoint)
                }
            }
            (TypeData::TypeMemberProjection(_), _) | (_, TypeData::TypeMemberProjection(_)) => RelationOutcome::Blocked(BlockReason::RecursiveFixpoint),

            (TypeData::Tuple(sub_tuple), TypeData::Tuple(sup_tuple)) => check_ordered_product_subtype(
                store,
                hierarchy,
                OrderedProduct::tuple(&sub_tuple.elements, sub_tuple.positional_remainder, sub_tuple.labeled_remainder, any),
                OrderedProduct::tuple(&sup_tuple.elements, sup_tuple.positional_remainder, sup_tuple.labeled_remainder, any),
                RelationFailure::TypeMismatch { actual: sub, expected: sup },
                budget,
                cancellation,
                visited,
                depth,
            ),
            (TypeData::Unit, TypeData::Tuple(sup_tuple)) => check_ordered_product_subtype(
                store,
                hierarchy,
                OrderedProduct::empty(),
                OrderedProduct::tuple(&sup_tuple.elements, sup_tuple.positional_remainder, sup_tuple.labeled_remainder, any),
                RelationFailure::TypeMismatch { actual: sub, expected: sup },
                budget,
                cancellation,
                visited,
                depth,
            ),
            (TypeData::Tuple(sub_tuple), TypeData::Unit) => check_ordered_product_subtype(
                store,
                hierarchy,
                OrderedProduct::tuple(&sub_tuple.elements, sub_tuple.positional_remainder, sub_tuple.labeled_remainder, any),
                OrderedProduct::empty(),
                RelationFailure::TypeMismatch { actual: sub, expected: sup },
                budget,
                cancellation,
                visited,
                depth,
            ),
            (TypeData::Record(sub_row_id), TypeData::Record(sup_row_id)) => {
                check_record_row_subtype(store, hierarchy, sub_row_id, sup_row_id, sub, sup, budget, cancellation, visited, depth)
            }
            (TypeData::TypePack(sub_elems), TypeData::TypePack(sup_elems)) => {
                if sub_elems == sup_elems {
                    RelationOutcome::proven(())
                } else {
                    RelationOutcome::Refuted(RelationFailure::TypeMismatch { actual: sub, expected: sup })
                }
            }
            (TypeData::LabeledTypePack(sub_elems), TypeData::LabeledTypePack(sup_elems)) => {
                if sub_elems == sup_elems {
                    RelationOutcome::proven(())
                } else {
                    RelationOutcome::Refuted(RelationFailure::TypeMismatch { actual: sub, expected: sup })
                }
            }
            // Pack shares Tuple's ordered-lane relation mechanics, not its identity.
            (TypeData::Pack(sub_pack), TypeData::Pack(sup_pack)) => check_ordered_product_subtype(
                store,
                hierarchy,
                OrderedProduct::of(&sub_pack.elements, sub_pack.positional_remainder, sub_pack.labeled_remainder),
                OrderedProduct::of(&sup_pack.elements, sup_pack.positional_remainder, sup_pack.labeled_remainder),
                RelationFailure::TypeMismatch { actual: sub, expected: sup },
                budget,
                cancellation,
                visited,
                depth,
            ),
            (
                TypeData::PackFromPacks {
                    positionals: sub_p,
                    labeled: sub_l,
                },
                TypeData::PackFromPacks {
                    positionals: sup_p,
                    labeled: sup_l,
                },
            ) => {
                if sub_p == sup_p && sub_l == sup_l {
                    RelationOutcome::proven(())
                } else {
                    RelationOutcome::Blocked(BlockReason::RecursiveFixpoint)
                }
            }
            (
                TypeData::TupleFromPacks {
                    positionals: sub_p,
                    labeled: sub_l,
                },
                TypeData::TupleFromPacks {
                    positionals: sup_p,
                    labeled: sup_l,
                },
            ) => {
                if sub_p == sup_p && sub_l == sup_l {
                    RelationOutcome::proven(())
                } else {
                    RelationOutcome::Blocked(BlockReason::RecursiveFixpoint)
                }
            }
            (
                TypeData::CallableFromPacks {
                    positionals: sub_p,
                    labeled: sub_l,
                    return_type: sub_r,
                },
                TypeData::CallableFromPacks {
                    positionals: sup_p,
                    labeled: sup_l,
                    return_type: sup_r,
                },
            ) => {
                if sub_p == sup_p && sub_l == sup_l && sub_r == sup_r {
                    RelationOutcome::proven(())
                } else {
                    RelationOutcome::Blocked(BlockReason::RecursiveFixpoint)
                }
            }
            (
                TypeData::CompleteTypePack {
                    positionals: sub_p,
                    labeled: sub_l,
                },
                TypeData::CompleteTypePack {
                    positionals: sup_p,
                    labeled: sup_l,
                },
            ) => {
                if sub_p == sup_p && sub_l == sup_l {
                    RelationOutcome::proven(())
                } else {
                    RelationOutcome::Blocked(BlockReason::RecursiveFixpoint)
                }
            }
            (TypeData::Callable(sub_call), TypeData::Callable(sup_call)) => {
                if sub_call.parameters.len() == sup_call.parameters.len() {
                    // Callable shape is decisive before any type relation runs.
                    if sub_call
                        .parameters
                        .iter()
                        .zip(sup_call.parameters.iter())
                        .any(|(sub_p, sup_p)| sub_p.label != sup_p.label || sub_p.rest != sup_p.rest)
                    {
                        return RelationOutcome::Refuted(RelationFailure::TypeMismatch { actual: sub, expected: sup });
                    }
                    let mut reducer = RelationReducer::new(RelationConnective::All, RelationFailure::TypeMismatch { actual: sub, expected: sup });
                    for (sub_p, sup_p) in sub_call.parameters.iter().zip(sup_call.parameters.iter()) {
                        // Equal-mode rest captures compare value domains, not
                        // the unrelated operands of element and lane contracts.
                        let (source, target) = if sub_p.is_rest() {
                            let Some(source) = callable_rest_capture_domain(store, sup_p) else {
                                observe_branch!(
                                    reducer,
                                    RelationOutcome::Blocked(BlockReason::UnknownType(super::evidence::UnknownReason::NoTypeEvidence))
                                );
                                continue;
                            };
                            let Some(target) = callable_rest_capture_domain(store, sub_p) else {
                                observe_branch!(
                                    reducer,
                                    RelationOutcome::Blocked(BlockReason::UnknownType(super::evidence::UnknownReason::NoTypeEvidence))
                                );
                                continue;
                            };
                            (source, target)
                        } else {
                            if sub_p.rest_value.is_some() || sup_p.rest_value.is_some() {
                                return RelationOutcome::Refuted(RelationFailure::TypeMismatch { actual: sub, expected: sup });
                            }
                            (sup_p.ty, sub_p.ty)
                        };
                        // Contravariance: every source-callable capture must
                        // be admitted by the implementing callable.
                        observe_branch!(
                            reducer,
                            check_subtype_impl(store, hierarchy, source, target, budget, cancellation, visited, depth + 1)
                        );
                    }
                    // Covariant return type: sub_call.return_type <: sup_call.return_type
                    observe_branch!(
                        reducer,
                        check_subtype_impl(
                            store,
                            hierarchy,
                            sub_call.return_type,
                            sup_call.return_type,
                            budget,
                            cancellation,
                            visited,
                            depth + 1
                        )
                    );
                    reducer.finish()
                } else {
                    RelationOutcome::Refuted(RelationFailure::TypeMismatch { actual: sub, expected: sup })
                }
            }
            (TypeData::Callable(_), TypeData::Nominal { declaration: sup_decl }) => {
                let core_ids = CoreDeclarationIds::default();
                if core_ids.is_callable_supertype(&sup_decl) {
                    RelationOutcome::proven(())
                } else {
                    RelationOutcome::Refuted(RelationFailure::TypeMismatch { actual: sub, expected: sup })
                }
            }
            (TypeData::Family(sub_fid), TypeData::Family(sup_fid)) => {
                let sub_family = store.get_family(sub_fid).clone();
                let sup_family = store.get_family(sup_fid).clone();
                // Width subtyping: every required member in sup_family must be present in sub_family
                let mut reducer = RelationReducer::new(RelationConnective::All, RelationFailure::TypeMismatch { actual: sub, expected: sup });
                for sup_m in sup_family.members.iter() {
                    let Some(sub_m) = sub_family.find_operation(&sup_m.operation) else {
                        return RelationOutcome::Refuted(RelationFailure::TypeMismatch { actual: sub, expected: sup });
                    };
                    if sub_m.member_kind != sup_m.member_kind {
                        return RelationOutcome::Refuted(RelationFailure::TypeMismatch { actual: sub, expected: sup });
                    }
                    // Member subtyping: sub_m.ty <: sup_m.ty
                    observe_branch!(
                        reducer,
                        check_subtype_impl(store, hierarchy, sub_m.ty, sup_m.ty, budget, cancellation, visited, depth + 1)
                    );
                }
                reducer.finish()
            }
            (
                TypeData::Existential {
                    trait_ref: sub_ref,
                    associated: sub_associated,
                },
                TypeData::Existential {
                    trait_ref: sup_ref,
                    associated: sup_associated,
                },
            ) => check_existential_upcast(store, hierarchy, sub, sup, &sub_ref, &sub_associated, &sup_ref, &sup_associated),
            (_, TypeData::Existential { trait_ref, associated }) => {
                check_existential_pack(store, hierarchy, sub, sup, &trait_ref, &associated, budget, cancellation, visited, depth)
            }
            (TypeData::Unit, TypeData::Unit) => RelationOutcome::proven(()),
            (TypeData::Surface(sub_row) | TypeData::RecursiveSurface(sub_row), TypeData::Surface(sup_row) | TypeData::RecursiveSurface(sup_row)) => {
                check_surface_row_subtype(store, hierarchy, sub_row, sup_row, sub, sup, budget, cancellation, visited, depth)
            }
            // Nominal behavior relates to protocols through its viewer surface
            // (PROT-NOT-CONFORMANCE: `<:` only, never `|=`).
            (TypeData::Nominal { .. } | TypeData::Applied { .. }, TypeData::Surface(_) | TypeData::RecursiveSurface(_)) => {
                match hierarchy.behavioral_surface(store, sub) {
                    Some(surface) if surface != sub => check_subtype_impl(store, hierarchy, surface, sup, budget, cancellation, visited, depth + 1),
                    _ => RelationOutcome::Refuted(RelationFailure::TypeMismatch { actual: sub, expected: sup }),
                }
            }
            (TypeData::Parameter(_) | TypeData::SelfType(_), _) => {
                // Collect the transitive parameter/Self upper-bound closure so
                // symmetric equivalences (`T == U`) cannot bounce back into
                // `(sub, sup)` as a spurious `InProgress` cycle.
                let mut seen_abstract = HashSet::from([sub]);
                let mut worklist = vec![sub];
                let mut concrete_bounds = Vec::new();
                while let Some(current) = worklist.pop() {
                    for bound in hierarchy.generic_upper_bounds(current) {
                        if bound == sup {
                            return RelationOutcome::proven(());
                        }
                        if matches!(store.get(bound), TypeData::Parameter(_) | TypeData::SelfType(_)) {
                            if seen_abstract.insert(bound) {
                                worklist.push(bound);
                            }
                        } else if !concrete_bounds.contains(&bound) {
                            concrete_bounds.push(bound);
                        }
                    }
                }
                if concrete_bounds.is_empty() {
                    RelationOutcome::Refuted(RelationFailure::TypeMismatch { actual: sub, expected: sup })
                } else {
                    let mut reducer = RelationReducer::new(RelationConnective::Any, RelationFailure::TypeMismatch { actual: sub, expected: sup });
                    for bound in concrete_bounds {
                        observe_branch!(
                            reducer,
                            check_subtype_impl(store, hierarchy, bound, sup, budget, cancellation, visited, depth + 1)
                        );
                    }
                    reducer.finish()
                }
            }
            (_, TypeData::Parameter(_) | TypeData::SelfType(_)) => {
                let mut seen_abstract = HashSet::from([sup]);
                let mut worklist = vec![sup];
                let mut concrete_bounds = Vec::new();
                while let Some(current) = worklist.pop() {
                    for bound in hierarchy.generic_lower_bounds(current) {
                        if bound == sub {
                            return RelationOutcome::proven(());
                        }
                        if matches!(store.get(bound), TypeData::Parameter(_) | TypeData::SelfType(_)) {
                            if seen_abstract.insert(bound) {
                                worklist.push(bound);
                            }
                        } else if !concrete_bounds.contains(&bound) {
                            concrete_bounds.push(bound);
                        }
                    }
                }
                if concrete_bounds.is_empty() {
                    RelationOutcome::Refuted(RelationFailure::TypeMismatch { actual: sub, expected: sup })
                } else {
                    let mut reducer = RelationReducer::new(RelationConnective::Any, RelationFailure::TypeMismatch { actual: sub, expected: sup });
                    for bound in concrete_bounds {
                        observe_branch!(
                            reducer,
                            check_subtype_impl(store, hierarchy, sub, bound, budget, cancellation, visited, depth + 1)
                        );
                    }
                    reducer.finish()
                }
            }
            _ => RelationOutcome::Refuted(RelationFailure::TypeMismatch { actual: sub, expected: sup }),
        }
    })();

    match &res {
        RelationOutcome::Proven { .. } => {
            visited.insert((sub, sup), RelationMemoEntry::Proven);
        }
        RelationOutcome::Refuted(failure) if is_definitive_mismatch(failure) => {
            visited.insert((sub, sup), RelationMemoEntry::Refuted(failure.clone()));
        }
        _ => {
            visited.remove(&(sub, sup));
        }
    }
    res
}

/// Width subtyping over selector rows (SURF-WIDTH-SUB, SURF-OPTIONAL-SOUND,
/// SURF-ENTRY-FINAL). Declared rest clauses currently require equal selector
/// envelopes and compatible callable arms. Cross-layout coverage and exact
/// symbolic products and unrepresentable closed-domain restrictions remain conservative.
#[allow(clippy::too_many_arguments)]
fn check_surface_row_subtype(
    store: &mut TypeStore,
    hierarchy: &dyn TypeHierarchy,
    sub_row: crate::types::id::SurfaceRowId,
    sup_row: crate::types::id::SurfaceRowId,
    sub: TypeId,
    sup: TypeId,
    budget: &mut QueryBudget,
    cancellation: &CancellationToken,
    visited: &mut RelationMemo,
    depth: u16,
) -> RelationOutcome {
    use crate::types::row::{EffectiveSurfaceRoute, SurfaceRowTail};
    use telos_common::selector::SurfaceRestDomain;
    let mismatch = || RelationOutcome::Refuted(RelationFailure::TypeMismatch { actual: sub, expected: sup });
    if sub_row == sup_row {
        return RelationOutcome::proven(());
    }
    let sub_data = store.surface_row(sub_row).clone();
    let sup_data = store.surface_row(sup_row).clone();
    // Symbolic tails relate only to themselves; unknown entries cannot be proven.
    if matches!(sup_data.tail, SurfaceRowTail::Parameter(_) | SurfaceRowTail::Projection(_)) && sub_data.tail != sup_data.tail {
        return RelationOutcome::Blocked(BlockReason::RecursiveFixpoint);
    }
    let sub_closed = sub_data.tail == SurfaceRowTail::Closed;
    if sup_data.tail == SurfaceRowTail::Closed {
        // An exact override within an explicitly promised rest domain is
        // not an extra selector; its specialized contract is checked below.
        // Distinct symbolic identities still require a closed-domain proof.
        if !sub_closed
            || sub_data.entries.iter().any(|entry| {
                matches!(
                    sup_data.effective_route(&entry.selector),
                    EffectiveSurfaceRoute::Absent | EffectiveSurfaceRoute::Unresolved
                )
            })
            || sub_data
                .rest_entries
                .iter()
                .any(|rest| !sup_data.rest_entries.iter().any(|candidate| candidate.domain == rest.domain))
        {
            return mismatch();
        }
    }
    use super::row::{RestSpecializationError as E, specialize_declared_rest_arm};
    let blocked = || RelationOutcome::Blocked(BlockReason::UnknownType(super::evidence::UnknownReason::NoTypeEvidence));
    let mut reducer = RelationReducer::new(RelationConnective::All, RelationFailure::TypeMismatch { actual: sub, expected: sup });
    for sup_entry in sup_data.entries.iter() {
        let specialized;
        let (optional, arms) = match sub_data.effective_route(&sup_entry.selector) {
            EffectiveSurfaceRoute::Exact(entry) => (entry.optional, entry.arms.as_ref()),
            EffectiveSurfaceRoute::Declared(entry) if sub_closed && !entry.arms.is_empty() => {
                specialized = match entry
                    .arms
                    .iter()
                    .map(|arm| specialize_declared_rest_arm(store, &entry.domain, *arm, &sup_entry.selector))
                    .collect::<Result<Vec<_>, _>>()
                {
                    Ok(arms) => arms,
                    Err(E::Unresolved) => return blocked(),
                    Err(_) => return mismatch(),
                };
                (entry.optional, specialized.as_slice())
            }
            EffectiveSurfaceRoute::Absent if sup_entry.optional && sub_closed => continue,
            // An unknown tail supplies no evidence for an explicit required
            // or optional contract. Preserve the existing mismatch diagnostic.
            _ => return mismatch(),
        };
        if optional && !sup_entry.optional || arms.is_empty() || sup_entry.arms.is_empty() {
            return mismatch();
        }
        for sup_arm in sup_entry.arms.iter() {
            let arm_outcome = check_surface_arm_cover(store, hierarchy, arms, *sup_arm, sub, sup, budget, cancellation, visited, depth);
            observe_branch!(reducer, arm_outcome);
        }
    }
    for sup_rest in sup_data.rest_entries.iter() {
        let mut overlapping = sub_data.rest_entries.iter().filter(|candidate| candidate.domain.overlaps(&sup_rest.domain));
        let candidate = overlapping.next();
        if overlapping.next().is_some() {
            return mismatch();
        }
        // Exact entries win on both rows, including optional entries. Any
        // implementing exact route not explicitly promised by the source
        // must cover the source's specialized symbolic contract at that shape.
        for entry in sub_data
            .entries
            .iter()
            .filter(|entry| sup_rest.domain.contains(&entry.selector) && sup_data.find_entry(&entry.selector).is_none())
        {
            if let Err(report) = budget.charge_step() {
                return RelationOutcome::BudgetExceeded(report);
            }
            if cancellation.is_cancelled() {
                return RelationOutcome::Cancelled;
            }
            if sup_rest.arms.is_empty() || entry.arms.is_empty() {
                return mismatch();
            }
            let mut admitted = false;
            for arm in sup_rest.arms.iter() {
                let specialized = match specialize_declared_rest_arm(store, &sup_rest.domain, *arm, &entry.selector) {
                    Ok(arm) => arm,
                    Err(E::IncompatibleCapture) => continue,
                    Err(E::Unresolved) => return blocked(),
                    Err(_) => return mismatch(),
                };
                admitted = true;
                if entry.optional && !sup_rest.optional {
                    return mismatch();
                }
                let outcome = check_surface_arm_cover(store, hierarchy, &entry.arms, specialized, sub, sup, budget, cancellation, visited, depth);
                observe_branch!(reducer, outcome);
            }
            // Closed source surfaces cannot admit a genuinely extra route
            // outside the effective value domain of their symbolic promise.
            if !admitted && sup_data.tail == SurfaceRowTail::Closed {
                return mismatch();
            }
        }
        let Some(candidate) = candidate else {
            if sup_rest.optional && sub_closed && !sub_data.entries.iter().any(|entry| sup_rest.domain.contains(&entry.selector)) {
                continue;
            }
            // A finite whole-Pack promise may admit only explicitly known
            // exact selectors. Exact shadows were checked above, and a
            // source exact entry shadows the symbolic promise at that shape.
            // Never enumerate open lanes or assume an unresolved Pack is empty.
            let SurfaceRestDomain::Declared(declared) = &sup_rest.domain else {
                return mismatch();
            };
            if sup_rest.arms.is_empty() {
                return mismatch();
            }
            for arm in sup_rest.arms.iter() {
                if let Err(report) = budget.charge_step() {
                    return RelationOutcome::BudgetExceeded(report);
                }
                if cancellation.is_cancelled() {
                    return RelationOutcome::Cancelled;
                }
                let TypeData::Callable(callable) = store.get(arm.signature).clone() else {
                    return blocked();
                };
                let raw = match declared_argument_pack(store, &sup_rest.domain, &callable) {
                    Ok(raw) => raw,
                    Err(E::InvalidDeclaration) => return mismatch(),
                    Err(_) => return blocked(),
                };
                let TypeData::Pack(pack) = store.get(raw) else { return blocked() };
                if !pack.is_closed() {
                    return mismatch();
                }
                let slots = pack
                    .elements
                    .iter()
                    .map(|element| match &element.label {
                        None => telos_common::selector::SelectorSlot::Positional,
                        Some(label) => telos_common::selector::SelectorSlot::Label(label.to_string()),
                    })
                    .collect::<Vec<_>>();
                let Ok(selector) = telos_common::selector::Selector::new(declared.fixed().base.clone(), declared.fixed().kind, slots.into_boxed_slice()) else {
                    return blocked();
                };
                if !declared.contains(&selector) {
                    return blocked();
                }
                if sup_data.find_entry(&selector).is_some() {
                    continue;
                }
                match sub_data.effective_route(&selector) {
                    EffectiveSurfaceRoute::Exact(entry) if !entry.optional || sup_rest.optional => {}
                    EffectiveSurfaceRoute::Absent if sup_rest.optional && sub_closed => {}
                    EffectiveSurfaceRoute::Unresolved => return blocked(),
                    _ => return mismatch(),
                }
            }
            continue;
        };
        if candidate == sup_rest && matches!(sup_rest.domain, SurfaceRestDomain::LegacyPattern(_)) {
            continue;
        }
        if !matches!(sup_rest.domain, SurfaceRestDomain::Declared(_))
            || !matches!(candidate.domain, SurfaceRestDomain::Declared(_))
            || candidate.optional && !sup_rest.optional
            || candidate.arms.is_empty()
            || sup_rest.arms.is_empty()
        {
            return mismatch();
        }
        for sup_arm in sup_rest.arms.iter() {
            let arm_outcome = check_declared_rest_arm_cover(store, hierarchy, candidate, sup_rest, *sup_arm, sub, sup, budget, cancellation, visited, depth);
            observe_branch!(reducer, arm_outcome);
        }
    }
    reducer.finish()
}

/// Compare the raw argument products contravariantly and results
/// covariantly; physical split/complete layout does not determine coverage.
#[allow(clippy::too_many_arguments)]
fn check_declared_rest_arm_cover(
    store: &mut TypeStore,
    hierarchy: &dyn TypeHierarchy,
    implementation: &super::row::SurfaceRestEntry,
    promise: &super::row::SurfaceRestEntry,
    promised: super::row::SurfaceRouteArm,
    sub: TypeId,
    sup: TypeId,
    budget: &mut QueryBudget,
    cancellation: &CancellationToken,
    visited: &mut RelationMemo,
    depth: u16,
) -> RelationOutcome {
    use super::row::RestSpecializationError as E;
    let failure = RelationFailure::TypeMismatch { actual: sub, expected: sup };
    let blocked = || RelationOutcome::Blocked(BlockReason::UnknownType(super::evidence::UnknownReason::NoTypeEvidence));
    let TypeData::Callable(source) = store.get(promised.signature).clone() else {
        return blocked();
    };
    let source_pack = declared_argument_pack(store, &promise.domain, &source);
    if matches!(source_pack, Err(E::InvalidDeclaration)) {
        return RelationOutcome::Refuted(failure);
    }
    let mut arms = RelationReducer::new(RelationConnective::Any, failure.clone());
    for arm in implementation.arms.iter().filter(|arm| arm.routable || !promised.routable) {
        if let Err(report) = budget.charge_step() {
            return RelationOutcome::BudgetExceeded(report);
        }
        if cancellation.is_cancelled() {
            return RelationOutcome::Cancelled;
        }
        let TypeData::Callable(target) = store.get(arm.signature).clone() else {
            observe_branch!(arms, blocked());
            continue;
        };
        let target_pack = declared_argument_pack(store, &implementation.domain, &target);
        let outcome = match (source_pack, target_pack) {
            (_, Err(E::InvalidDeclaration)) => RelationOutcome::Refuted(failure.clone()),
            (Ok(source_pack), Ok(target_pack)) => {
                let mut parts = RelationReducer::new(RelationConnective::All, failure.clone());
                match parts.observe(check_subtype_impl(
                    store,
                    hierarchy,
                    source_pack,
                    target_pack,
                    budget,
                    cancellation,
                    visited,
                    depth + 1,
                )) {
                    std::ops::ControlFlow::Break(outcome) => outcome,
                    std::ops::ControlFlow::Continue(()) => match parts.observe(check_subtype_impl(
                        store,
                        hierarchy,
                        target.return_type,
                        source.return_type,
                        budget,
                        cancellation,
                        visited,
                        depth + 1,
                    )) {
                        std::ops::ControlFlow::Break(outcome) => outcome,
                        std::ops::ControlFlow::Continue(()) => parts.finish(),
                    },
                }
            }
            // Preserve existing same-envelope symbolic relations, but do not
            // extrapolate them across a different declaration envelope.
            _ if implementation.domain == promise.domain => {
                check_subtype_impl(store, hierarchy, arm.signature, promised.signature, budget, cancellation, visited, depth + 1)
            }
            _ => blocked(),
        };
        observe_branch!(arms, outcome);
    }
    arms.finish()
}

/// Whether some arm of the subtype entry covers `sup_arm`: its route is a
/// subtype. Finality is implementation metadata, not a structural obligation.
#[allow(clippy::too_many_arguments)]
fn check_surface_arm_cover(
    store: &mut TypeStore,
    hierarchy: &dyn TypeHierarchy,
    sub_arms: &[crate::types::row::SurfaceRouteArm],
    sup_arm: crate::types::row::SurfaceRouteArm,
    sub: TypeId,
    sup: TypeId,
    budget: &mut QueryBudget,
    cancellation: &CancellationToken,
    visited: &mut RelationMemo,
    depth: u16,
) -> RelationOutcome {
    let mut arms = RelationReducer::new(RelationConnective::Any, RelationFailure::TypeMismatch { actual: sub, expected: sup });
    for sub_arm in sub_arms.iter().filter(|arm| arm.routable || !sup_arm.routable) {
        observe_branch!(
            arms,
            check_subtype_impl(store, hierarchy, sub_arm.signature, sup_arm.signature, budget, cancellation, visited, depth + 1)
        );
    }
    arms.finish()
}

/// `any C <: any P` iff `P` is `C` or an instantiated supertrait of `C`,
/// compared by exact trait reference.
///
/// Associated-type bindings are not yet formable on an existential, so a
/// non-identical pair with bindings is refuted rather than approximated.
fn check_existential_upcast(
    store: &mut TypeStore,
    hierarchy: &dyn TypeHierarchy,
    sub: TypeId,
    sup: TypeId,
    sub_ref: &crate::traits::TraitRef,
    sub_associated: &[(crate::traits::AssociatedTypeRequirementId, TypeId)],
    sup_ref: &crate::traits::TraitRef,
    sup_associated: &[(crate::traits::AssociatedTypeRequirementId, TypeId)],
) -> RelationOutcome {
    let mismatch = RelationOutcome::Refuted(RelationFailure::TypeMismatch { actual: sub, expected: sup });
    if !sub_associated.is_empty() || !sup_associated.is_empty() {
        return mismatch;
    }
    if sub_ref == sup_ref {
        return RelationOutcome::proven(());
    }
    let Some(authority) = hierarchy.trait_authority() else {
        return RelationOutcome::Blocked(BlockReason::UnknownType(super::evidence::UnknownReason::NoTypeEvidence));
    };
    match crate::traits::instantiated_supertrait_closure(authority.trait_surfaces, sub_ref, store) {
        Some(closure) if closure.contains(sup_ref) => RelationOutcome::proven(()),
        Some(_) => mismatch,
        None => RelationOutcome::Blocked(BlockReason::UnknownType(super::evidence::UnknownReason::InferenceBlocked)),
    }
}

/// `T <: any Tr` iff `any Tr` is dispatchable and `T |= Tr` is proven.
///
/// Packing needs runtime evidence, so the checker records the coercion where
/// it consumes this relation; the relation itself only decides admissibility.
fn check_existential_pack(
    store: &mut TypeStore,
    hierarchy: &dyn TypeHierarchy,
    sub: TypeId,
    sup: TypeId,
    trait_ref: &crate::traits::TraitRef,
    associated: &[(crate::traits::AssociatedTypeRequirementId, TypeId)],
    budget: &mut QueryBudget,
    cancellation: &CancellationToken,
    visited: &mut RelationMemo,
    depth: u16,
) -> RelationOutcome {
    use crate::generic_evidence::GenericConformanceProof as Proof;
    let mismatch = RelationOutcome::Refuted(RelationFailure::TypeMismatch { actual: sub, expected: sup });
    // A protocol promises selectors, never a conformance, so there is no witness
    // to pack even when the surface was taken from a conforming type.
    if super::projection::is_protocol_form(store, sub) {
        return mismatch;
    }
    let Some(authority) = hierarchy.trait_authority() else {
        return RelationOutcome::Blocked(BlockReason::UnknownType(super::evidence::UnknownReason::NoTypeEvidence));
    };
    let Some(surface) = authority.trait_surfaces.get(&trait_ref.declaration) else {
        return RelationOutcome::Blocked(BlockReason::UnknownType(super::evidence::UnknownReason::NoTypeEvidence));
    };
    if !crate::traits::existential_dispatchability(surface, store, associated).is_empty() {
        return mismatch;
    }
    let Some(proof_depth) = depth.checked_add(1) else {
        return RelationOutcome::BudgetExceeded(BudgetReport::new(
            crate::types::outcome::BudgetKind::TypeDepth,
            budget.max_type_depth.into(),
            u64::from(depth) + 1,
        ));
    };
    let key = crate::generic_evidence::GenericConformanceKey::new(crate::types::TypeTerm::Canonical(sub), trait_ref.clone());
    let mut context = crate::generic_evidence::ConformanceProofContext::new(
        None,
        Some(authority.conformance_index),
        Some(authority.witness_plans),
        Some(authority.trait_surfaces),
        Some(authority.declarations),
        Some(hierarchy),
        Some(store),
    )
    .with_derived_rules(Some(authority.derived_rules))
    .with_budget_and_cancellation(*budget, cancellation.clone())
    .with_enclosing_relation_depth(proof_depth);
    let proof = crate::generic_evidence::prove_conformance_with_context(&key, &mut context);
    *budget = context.budget;
    visited.max_depth_used = visited.max_depth_used.max(context.relation_peak_depth);

    match proof {
        Proof::Proven(_) => RelationOutcome::proven(()),
        Proof::Missing => mismatch,
        Proof::Ambiguous(_) | Proof::CoherenceConflict(_) => {
            RelationOutcome::Blocked(BlockReason::UnknownType(super::evidence::UnknownReason::InferenceAmbiguous))
        }
        Proof::Incomplete(_) => RelationOutcome::Blocked(BlockReason::UnknownType(super::evidence::UnknownReason::InferenceBlocked)),
        Proof::Unknown(reason) => RelationOutcome::Blocked(BlockReason::UnknownType(reason)),
        Proof::Blocked(reason) => RelationOutcome::Blocked(reason),
        Proof::Dynamic(obligation) => RelationOutcome::DynamicBoundary(obligation),
        Proof::Cancelled => RelationOutcome::Cancelled,
        Proof::BudgetExceeded(report) => RelationOutcome::BudgetExceeded(report),
        Proof::InternalFailure(message) => RelationOutcome::InternalFailure(message.into_string()),
    }
}

/// Check whether `sub` is a canonical subtype of `sup` (`sub <: sup`).
pub fn is_subtype(store: &mut TypeStore, hierarchy: &dyn TypeHierarchy, sub: TypeId, sup: TypeId) -> bool {
    let mut budget = QueryBudget::default();
    let cancellation = CancellationToken::new();
    check_subtype_bounded(store, hierarchy, sub, sup, &mut budget, &cancellation).is_proven()
}

/// Proves that an explicit family-capability restriction can expose `target`
/// from `source`. This does not change ordinary closed-surface subtyping.
/// A consumer of this proof must enforce the target selector restriction when
/// constructing the attenuated capability.
pub fn check_family_fragment_attenuation(
    store: &mut TypeStore,
    hierarchy: &dyn TypeHierarchy,
    source: TypeId,
    target: TypeId,
    budget: &mut QueryBudget,
    cancellation: &CancellationToken,
) -> RelationOutcome {
    if !matches!(store.get(source), TypeData::Surface(_)) {
        return RelationOutcome::Refuted(RelationFailure::Custom(
            "Family restriction source must be a normalized protocol surface".into(),
        ));
    }
    let TypeData::Surface(target_row) = store.get(target) else {
        return RelationOutcome::Refuted(RelationFailure::Custom(
            "Family restriction target must be a normalized protocol surface".into(),
        ));
    };
    let target_row = store.surface_row(*target_row).clone();
    // The requested shape must be enumerable as a closed row. Captured tails
    // require instantiation before a new capability is materialized.
    if !matches!(
        target_row.tail,
        crate::types::row::SurfaceRowTail::Closed | crate::types::row::SurfaceRowTail::Open
    ) {
        return RelationOutcome::Blocked(BlockReason::OpaqueNative(
            "Family restriction requires a normalized closed/open target tail before certification".into(),
        ));
    }
    let Some(confined) = target_row.confined_requirements() else {
        return RelationOutcome::Blocked(BlockReason::OpaqueNative(
            "Family restriction requirements cannot yet be confined without losing optional/rest overlap information".into(),
        ));
    };
    let coverage = store.surface(target_row.requirements().with_tail(crate::types::row::SurfaceRowTail::Open));
    let coverage_outcome = check_subtype_bounded(store, hierarchy, source, coverage, budget, cancellation);
    if !coverage_outcome.is_proven() {
        return coverage_outcome;
    }
    let result = store.surface(confined);
    let promised = store.surface(target_row.with_tail(crate::types::row::SurfaceRowTail::Closed));
    check_subtype_bounded(store, hierarchy, result, promised, budget, cancellation)
}

/// Evaluates assignability with bounded queries, cancellation, and cycle tracking.
pub fn check_assignability_bounded(
    store: &mut TypeStore,
    hierarchy: &dyn TypeHierarchy,
    actual: &TypeKnowledge,
    expected: &TypeKnowledge,
    budget: &mut QueryBudget,
    cancellation: &CancellationToken,
) -> RelationOutcome {
    #[cfg(feature = "perf-observability")]
    telos_observability::PerfContext::current_thread().record_counter(telos_observability::PerfCounter::TypeRelationAssignabilityChecks, 1);
    if cancellation.is_cancelled() {
        return RelationOutcome::Cancelled;
    }

    if actual.is_dynamic() || expected.is_dynamic() {
        return RelationOutcome::DynamicBoundary(DynamicBoundaryObligation {
            reason: "dynamic boundary".into(),
        });
    }

    match expected {
        TypeKnowledge::Known(expected_evidence) => check_knowledge_against_type_bounded(store, hierarchy, actual, expected_evidence.ty(), budget, cancellation),
        TypeKnowledge::Unknown(reason) => RelationOutcome::Blocked(BlockReason::UnknownType(reason.clone())),
        TypeKnowledge::Dynamic(_) => RelationOutcome::DynamicBoundary(DynamicBoundaryObligation {
            reason: "dynamic boundary".into(),
        }),
    }
}

/// Checks formal knowledge against a canonical contract type without first
/// manufacturing an expected `TypeKnowledge` value.
pub fn check_knowledge_against_type_bounded(
    store: &mut TypeStore,
    hierarchy: &dyn TypeHierarchy,
    actual: &TypeKnowledge,
    expected: TypeId,
    budget: &mut QueryBudget,
    cancellation: &CancellationToken,
) -> RelationOutcome {
    if cancellation.is_cancelled() {
        return RelationOutcome::Cancelled;
    }
    if actual.is_dynamic() {
        return RelationOutcome::DynamicBoundary(DynamicBoundaryObligation {
            reason: "dynamic boundary".into(),
        });
    }
    let TypeKnowledge::Known(actual_evidence) = actual else {
        return match actual {
            TypeKnowledge::Unknown(reason) => RelationOutcome::Blocked(BlockReason::UnknownType(reason.clone())),
            TypeKnowledge::Dynamic(_) => RelationOutcome::DynamicBoundary(DynamicBoundaryObligation {
                reason: "dynamic boundary".into(),
            }),
            TypeKnowledge::Known(_) => unreachable!("known knowledge matched above"),
        };
    };

    if actual_evidence.ty() == expected {
        return RelationOutcome::proven(());
    }

    // Formal Known values are already restricted to Established/Assumed. Both
    // are valid static premises; advisory evidence must not enter this path.
    //
    // `TypeData::Parameter(_)` represents a rigid type parameter owned by a
    // declaration (never a solver-owned `InferVarId`, which stays in
    // `InferenceTerm`). Contextual generic bounds (`where T <: U`, `T == U`,
    // and GADT branch refinements) are supplied through `hierarchy`, so any
    // unprovable relation involving a rigid parameter is genuinely refuted.
    check_subtype_bounded(store, hierarchy, actual_evidence.ty(), expected, budget, cancellation).normalize_refutation()
}

/// Unbounded convenience wrapper for knowledge-to-contract checking.
pub fn check_knowledge_against_type(store: &mut TypeStore, hierarchy: &dyn TypeHierarchy, actual: &TypeKnowledge, expected: TypeId) -> Assignability {
    let mut budget = QueryBudget::default();
    let cancellation = CancellationToken::new();
    let outcome = check_knowledge_against_type_bounded(store, hierarchy, actual, expected, &mut budget, &cancellation);
    relation_to_assignability(outcome, actual.ty(), Some(expected))
}

pub(crate) fn relation_to_assignability(outcome: RelationOutcome, actual: Option<TypeId>, expected: Option<TypeId>) -> Assignability {
    match outcome.normalize_refutation() {
        RelationOutcome::Proven { .. } => Assignability::Assignable,
        RelationOutcome::Refuted(failure) => {
            let (failure_actual, failure_expected, reason) = match failure {
                RelationFailure::IncompatibleNominal { .. } => (actual, expected, RefutationReason::IncompatibleNominal),
                RelationFailure::UnionMemberMismatch { actual, expected } => (Some(actual), Some(expected), RefutationReason::UnionMemberMismatch),
                RelationFailure::TypeMismatch { actual, expected } => (Some(actual), Some(expected), RefutationReason::TypeMismatch),
                RelationFailure::CycleDetected { .. } | RelationFailure::DepthExceeded | RelationFailure::Custom(_) => {
                    unreachable!("legacy unresolved refutations normalized above")
                }
            };
            let (Some(actual), Some(expected)) = (failure_actual, failure_expected) else {
                return Assignability::Blocked(BlockReason::RecursiveFixpoint);
            };
            Assignability::Refuted { actual, expected, reason }
        }
        RelationOutcome::DynamicBoundary(obligation) => Assignability::DynamicBoundary(obligation),
        RelationOutcome::Blocked(reason) => Assignability::Blocked(reason),
        RelationOutcome::Cancelled => Assignability::Cancelled,
        RelationOutcome::BudgetExceeded(report) => Assignability::BudgetExceeded(report),
        RelationOutcome::InternalFailure(message) => Assignability::InternalFailure(message),
    }
}

/// Checks assignability from an expression's type knowledge to an expected type knowledge.
pub fn check_assignability(store: &mut TypeStore, hierarchy: &dyn TypeHierarchy, actual: &TypeKnowledge, expected: &TypeKnowledge) -> Assignability {
    let mut budget = QueryBudget::default();
    let cancellation = CancellationToken::new();
    let outcome = check_assignability_bounded(store, hierarchy, actual, expected, &mut budget, &cancellation);
    relation_to_assignability(outcome, actual.ty(), expected.ty())
}

// Recursive record checking carries shared query state explicitly for budget and cycle control.
#[allow(clippy::too_many_arguments)]
pub fn check_record_row_subtype(
    store: &mut TypeStore,
    hierarchy: &dyn TypeHierarchy,
    sub_row_id: RecordRowId,
    sup_row_id: RecordRowId,
    sub_ty: TypeId,
    sup_ty: TypeId,
    budget: &mut QueryBudget,
    cancellation: &CancellationToken,
    visited: &mut RelationMemo,
    depth: u16,
) -> RelationOutcome<()> {
    let sub_row = store.record_row(sub_row_id).clone();
    let sup_row = store.record_row(sup_row_id).clone();

    // Both fixed prefixes are stored in canonical FieldKey order. A single
    // merge walk classifies equal, source-only, and target-only keys.
    let mut reducer = RelationReducer::new(
        RelationConnective::All,
        RelationFailure::TypeMismatch {
            actual: sub_ty,
            expected: sup_ty,
        },
    );
    let (mut sub_index, mut sup_index) = (0, 0);
    while sub_index < sub_row.fields.len() && sup_index < sup_row.fields.len() {
        let source_field = &sub_row.fields[sub_index];
        let target_field = &sup_row.fields[sup_index];
        match source_field.key.canonical_cmp(&target_field.key) {
            std::cmp::Ordering::Less => {
                let outcome = check_fixed_field_against_tail(
                    store,
                    hierarchy,
                    &source_field.key,
                    source_field.ty,
                    sup_row.tail,
                    sub_ty,
                    sup_ty,
                    budget,
                    cancellation,
                    visited,
                    depth + 1,
                );
                observe_branch!(reducer, outcome);
                sub_index += 1;
            }
            std::cmp::Ordering::Greater => {
                let outcome = check_absent_optional_field(
                    store,
                    hierarchy,
                    &target_field.key,
                    target_field.ty,
                    target_field.presence,
                    sub_row.tail,
                    sub_ty,
                    sup_ty,
                    budget,
                    cancellation,
                    visited,
                    depth + 1,
                );
                observe_branch!(reducer, outcome);
                sup_index += 1;
            }
            std::cmp::Ordering::Equal => {
                if target_field.presence.is_required() && source_field.presence.is_optional() {
                    return record_row_mismatch(sub_ty, sup_ty);
                }
                let outcome = check_subtype_impl(store, hierarchy, source_field.ty, target_field.ty, budget, cancellation, visited, depth + 1);
                observe_branch!(reducer, outcome);
                sub_index += 1;
                sup_index += 1;
            }
        }
    }

    for source_field in sub_row.fields[sub_index..].iter() {
        let outcome = check_fixed_field_against_tail(
            store,
            hierarchy,
            &source_field.key,
            source_field.ty,
            sup_row.tail,
            sub_ty,
            sup_ty,
            budget,
            cancellation,
            visited,
            depth + 1,
        );
        observe_branch!(reducer, outcome);
    }
    for target_field in sup_row.fields[sup_index..].iter() {
        let outcome = check_absent_optional_field(
            store,
            hierarchy,
            &target_field.key,
            target_field.ty,
            target_field.presence,
            sub_row.tail,
            sub_ty,
            sup_ty,
            budget,
            cancellation,
            visited,
            depth + 1,
        );
        observe_branch!(reducer, outcome);
    }

    let tail = check_record_tail_subtype(
        store,
        hierarchy,
        sub_row.tail,
        sup_row.tail,
        sub_ty,
        sup_ty,
        budget,
        cancellation,
        visited,
        depth + 1,
    );
    observe_branch!(reducer, tail);
    reducer.finish()
}

fn record_row_mismatch(sub_ty: TypeId, sup_ty: TypeId) -> RelationOutcome {
    RelationOutcome::Refuted(RelationFailure::TypeMismatch {
        actual: sub_ty,
        expected: sup_ty,
    })
}

fn field_key_type(store: &mut TypeStore, key: &FieldKey) -> TypeId {
    let core = CoreDeclarationIds::default();
    let declaration = match key {
        FieldKey::Symbol(_) => core.symbol,
        FieldKey::String(_) => core.string,
        FieldKey::Int(_) => core.int,
        FieldKey::Bool(_) => core.bool_,
    };
    store.nominal_type(declaration)
}

fn key_domain_contains_unresolved_parameter(store: &TypeStore, key_type: TypeId) -> bool {
    match store.get(key_type) {
        TypeData::Parameter(_) => true,
        TypeData::Union(members) | TypeData::Intersection(members) => members.iter().any(|&member| key_domain_contains_unresolved_parameter(store, member)),
        _ => false,
    }
}

fn preserve_unknown_key_membership(store: &TypeStore, key_type: TypeId, outcome: RelationOutcome) -> RelationOutcome {
    match outcome.normalize_refutation() {
        RelationOutcome::Refuted(_) if key_domain_contains_unresolved_parameter(store, key_type) => {
            RelationOutcome::Blocked(BlockReason::UnknownType(super::evidence::UnknownReason::InferenceBlocked))
        }
        other => other,
    }
}

/// Checks a concrete Record key against a key-domain type using the ordinary
/// relation engine. Every non-refutation outcome is retained for callers.
pub fn check_field_key_domain_membership(
    store: &mut TypeStore,
    hierarchy: &dyn TypeHierarchy,
    key: &FieldKey,
    key_type: TypeId,
    budget: &mut QueryBudget,
    cancellation: &CancellationToken,
) -> RelationOutcome {
    let concrete_type = field_key_type(store, key);
    let outcome = check_subtype_bounded(store, hierarchy, concrete_type, key_type, budget, cancellation);
    preserve_unknown_key_membership(store, key_type, outcome)
}

fn check_field_key_domain_membership_impl(
    store: &mut TypeStore,
    hierarchy: &dyn TypeHierarchy,
    key: &FieldKey,
    key_type: TypeId,
    budget: &mut QueryBudget,
    cancellation: &CancellationToken,
    visited: &mut RelationMemo,
    depth: u16,
) -> RelationOutcome {
    let concrete_type = field_key_type(store, key);
    let outcome = check_subtype_impl(store, hierarchy, concrete_type, key_type, budget, cancellation, visited, depth);
    preserve_unknown_key_membership(store, key_type, outcome)
}

#[allow(clippy::too_many_arguments)]
fn check_fixed_field_against_tail(
    store: &mut TypeStore,
    hierarchy: &dyn TypeHierarchy,
    key: &FieldKey,
    value_type: TypeId,
    target_tail: RecordRowTail,
    sub_ty: TypeId,
    sup_ty: TypeId,
    budget: &mut QueryBudget,
    cancellation: &CancellationToken,
    visited: &mut RelationMemo,
    depth: u16,
) -> RelationOutcome {
    match target_tail {
        RecordRowTail::Closed => record_row_mismatch(sub_ty, sup_ty),
        RecordRowTail::Anonymous(remainder) => {
            let key_outcome = check_field_key_domain_membership_impl(store, hierarchy, key, remainder.key_type(), budget, cancellation, visited, depth);
            if !key_outcome.is_proven() {
                return key_outcome;
            }
            match remainder {
                AnonymousRecordRemainder::Unconstrained { .. } => RelationOutcome::proven(()),
                AnonymousRecordRemainder::Typed { value_type: expected, .. } => {
                    check_subtype_impl(store, hierarchy, value_type, expected, budget, cancellation, visited, depth + 1)
                }
            }
        }
        RecordRowTail::Parameter(_) | RecordRowTail::Projection(_) => RelationOutcome::Blocked(BlockReason::RecursiveFixpoint),
    }
}

#[allow(clippy::too_many_arguments)]
fn check_absent_optional_field(
    store: &mut TypeStore,
    hierarchy: &dyn TypeHierarchy,
    key: &FieldKey,
    target_type: TypeId,
    presence: StructuralMemberPresence,
    source_tail: RecordRowTail,
    sub_ty: TypeId,
    sup_ty: TypeId,
    budget: &mut QueryBudget,
    cancellation: &CancellationToken,
    visited: &mut RelationMemo,
    depth: u16,
) -> RelationOutcome {
    if presence.is_required() {
        return record_row_mismatch(sub_ty, sup_ty);
    }
    match source_tail {
        RecordRowTail::Closed => RelationOutcome::proven(()),
        RecordRowTail::Anonymous(remainder) => {
            let membership = check_field_key_domain_membership_impl(store, hierarchy, key, remainder.key_type(), budget, cancellation, visited, depth);
            match membership.normalize_refutation() {
                RelationOutcome::Refuted(_) => RelationOutcome::proven(()),
                RelationOutcome::Proven { .. } => match remainder {
                    AnonymousRecordRemainder::Typed { value_type, .. } => {
                        check_subtype_impl(store, hierarchy, value_type, target_type, budget, cancellation, visited, depth + 1)
                    }
                    AnonymousRecordRemainder::Unconstrained { .. } => record_row_mismatch(sub_ty, sup_ty),
                },
                other => other,
            }
        }
        RecordRowTail::Parameter(_) | RecordRowTail::Projection(_) => RelationOutcome::Blocked(BlockReason::RecursiveFixpoint),
    }
}

#[allow(clippy::too_many_arguments)]
fn check_record_tail_subtype(
    store: &mut TypeStore,
    hierarchy: &dyn TypeHierarchy,
    sub_tail: RecordRowTail,
    sup_tail: RecordRowTail,
    sub_ty: TypeId,
    sup_ty: TypeId,
    budget: &mut QueryBudget,
    cancellation: &CancellationToken,
    visited: &mut RelationMemo,
    depth: u16,
) -> RelationOutcome {
    match sup_tail {
        RecordRowTail::Closed => match sub_tail {
            RecordRowTail::Closed => RelationOutcome::proven(()),
            _ => record_row_mismatch(sub_ty, sup_ty),
        },
        RecordRowTail::Anonymous(sup_remainder) => match sub_tail {
            RecordRowTail::Closed => RelationOutcome::proven(()),
            RecordRowTail::Anonymous(sub_remainder) => {
                let keys = check_subtype_impl(
                    store,
                    hierarchy,
                    sub_remainder.key_type(),
                    sup_remainder.key_type(),
                    budget,
                    cancellation,
                    visited,
                    depth,
                );
                let mut reducer = RelationReducer::new(
                    RelationConnective::All,
                    RelationFailure::TypeMismatch {
                        actual: sub_ty,
                        expected: sup_ty,
                    },
                );
                observe_branch!(reducer, keys);
                let values = match (sub_remainder, sup_remainder) {
                    (AnonymousRecordRemainder::Typed { value_type: sub_value, .. }, AnonymousRecordRemainder::Typed { value_type: sup_value, .. }) => {
                        check_subtype_impl(store, hierarchy, sub_value, sup_value, budget, cancellation, visited, depth + 1)
                    }
                    (AnonymousRecordRemainder::Typed { .. }, AnonymousRecordRemainder::Unconstrained { .. })
                    | (AnonymousRecordRemainder::Unconstrained { .. }, AnonymousRecordRemainder::Unconstrained { .. }) => RelationOutcome::proven(()),
                    (AnonymousRecordRemainder::Unconstrained { .. }, AnonymousRecordRemainder::Typed { .. }) => record_row_mismatch(sub_ty, sup_ty),
                };
                observe_branch!(reducer, values);
                reducer.finish()
            }
            RecordRowTail::Parameter(_) | RecordRowTail::Projection(_) => RelationOutcome::Blocked(BlockReason::RecursiveFixpoint),
        },
        RecordRowTail::Parameter(required_tail) => match sub_tail {
            RecordRowTail::Parameter(actual_tail) if actual_tail == required_tail => RelationOutcome::proven(()),
            _ => RelationOutcome::Blocked(BlockReason::RecursiveFixpoint),
        },
        RecordRowTail::Projection(required_projection) => match sub_tail {
            RecordRowTail::Projection(actual_projection) if actual_projection == required_projection => RelationOutcome::proven(()),
            _ => RelationOutcome::Blocked(BlockReason::RecursiveFixpoint),
        },
    }
}

/// Result of looking up one exact key in a canonical unordered Record row.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum UnorderedFieldLookup {
    Required(TypeId),
    Optional(TypeId),
    Absent,
    Unknown(RelationOutcome),
}

/// Looks up one FieldKey using canonical row fields and anonymous-tail key
/// domains. Unresolved captured tails remain explicitly unknown.
pub fn lookup_unordered_field(
    store: &mut TypeStore,
    hierarchy: &dyn TypeHierarchy,
    row_id: RecordRowId,
    key: &FieldKey,
    budget: &mut QueryBudget,
    cancellation: &CancellationToken,
) -> UnorderedFieldLookup {
    let row = store.record_row(row_id).clone();
    if let Some(field) = row.find_field_entry(key) {
        return match field.presence {
            StructuralMemberPresence::Required => UnorderedFieldLookup::Required(field.ty),
            StructuralMemberPresence::Optional => UnorderedFieldLookup::Optional(field.ty),
        };
    }
    match row.tail {
        RecordRowTail::Closed => UnorderedFieldLookup::Absent,
        RecordRowTail::Anonymous(remainder) => {
            match check_field_key_domain_membership(store, hierarchy, key, remainder.key_type(), budget, cancellation).normalize_refutation() {
                RelationOutcome::Refuted(_) => UnorderedFieldLookup::Absent,
                RelationOutcome::Proven { .. } => match remainder {
                    AnonymousRecordRemainder::Typed { value_type, .. } => UnorderedFieldLookup::Optional(value_type),
                    AnonymousRecordRemainder::Unconstrained { .. } => UnorderedFieldLookup::Unknown(RelationOutcome::Blocked(BlockReason::UnknownType(
                        super::evidence::UnknownReason::NoTypeEvidence,
                    ))),
                },
                other => UnorderedFieldLookup::Unknown(other),
            }
        }
        RecordRowTail::Parameter(_) | RecordRowTail::Projection(_) => UnorderedFieldLookup::Unknown(RelationOutcome::Blocked(BlockReason::RecursiveFixpoint)),
    }
}

#[cfg(test)]
#[path = "family_variance_tests.rs"]
mod family_variance_tests;

#[cfg(test)]
mod tests {
    use super::*;
    use crate::field_key::FieldKey;
    use crate::types::evidence::EvidenceOrigin;
    use crate::types::id::KindId;
    use crate::types::store::TupleTypeElement;
    use telos_modules::identity::ModuleId;

    fn test_decl(name: &str) -> DeclarationId {
        let module = ModuleId::universe_root();
        DeclarationId::new(module, name.into())
    }

    /// An associated projection over a concrete subject: relating it to a
    /// distinct nominal is undecided (`Blocked`), relating it to itself is proven.
    fn blocked_witness(store: &mut TypeStore, subject: TypeId) -> TypeId {
        let owner = test_decl("Abstract");
        let trait_ref = crate::traits::TraitRef::new(owner.clone(), Vec::<TypeId>::new());
        store.associated_projection(subject, trait_ref, crate::traits::AssociatedTypeRequirementId::new(owner, 0))
    }

    fn relate(store: &mut TypeStore, hier: &MapTypeHierarchy, sub: TypeId, sup: TypeId) -> RelationOutcome {
        let mut budget = QueryBudget::default();
        check_subtype_bounded(store, hier, sub, sup, &mut budget, &CancellationToken::new())
    }

    #[test]
    fn declared_rest_coverage_checks_variance_and_exact_overrides() {
        use crate::types::row::{SurfaceRestEntry, SurfaceRouteArm, SurfaceRowData, SurfaceRowEntry, SurfaceRowTail, declared_rest_domain};
        use crate::types::store::{CallableParameterType, CallableType};
        use telos_ast::ast::RestMode;
        use telos_common::selector::Selector;
        use telos_type_meta::declaration::RestValueKindRef as R;
        let mut store = TypeStore::new();
        let hierarchy = MapTypeHierarchy::new();
        let any = store.any();
        let unit = store.unit();
        let fixed = Selector::try_decode_exact("r()").unwrap();
        let rest = |store: &mut TypeStore, parameter, result, optional| {
            let parameters = Box::new([CallableParameterType::new(parameter).with_rest_value(RestMode::Positional, R::Element)]);
            let domain = declared_rest_domain(fixed.clone(), parameters.as_ref()).unwrap();
            let signature = store.callable(CallableType {
                parameters,
                return_type: result,
            });
            SurfaceRestEntry {
                domain,
                optional,
                arms: Box::new([SurfaceRouteArm {
                    signature,
                    is_final: false,
                    routable: true,
                }]),
            }
        };
        let required = rest(&mut store, unit, any, false);
        let wide = rest(&mut store, any, unit, false);
        let optional = rest(&mut store, any, unit, true);
        let make = |store: &mut TypeStore, entries, rest_entries, tail| store.surface(SurfaceRowData::new(entries, rest_entries, tail).unwrap());
        let sup = make(&mut store, vec![], vec![required.clone()], SurfaceRowTail::Open);
        let sub = make(&mut store, vec![], vec![wide.clone()], SurfaceRowTail::Closed);
        assert!(relate(&mut store, &hierarchy, sub, sup).is_proven());
        // Finality describes the declaration, not the structural caller contract.
        let mut final_required = required.clone();
        final_required.arms[0].is_final = true;
        let final_sup = make(&mut store, vec![], vec![final_required], SurfaceRowTail::Open);
        assert!(relate(&mut store, &hierarchy, sub, final_sup).is_proven());
        let opt = make(&mut store, vec![], vec![optional], SurfaceRowTail::Closed);
        assert!(!relate(&mut store, &hierarchy, opt, sup).is_proven());
        let signature = store.callable(CallableType {
            parameters: Box::new([]),
            return_type: unit,
        });
        let shadow = SurfaceRowEntry {
            selector: fixed,
            optional: true,
            arms: Box::new([SurfaceRouteArm {
                signature,
                is_final: false,
                routable: true,
            }]),
        };
        let shadowed = make(&mut store, vec![shadow], vec![wide], SurfaceRowTail::Closed);
        assert!(!relate(&mut store, &hierarchy, shadowed, sup).is_proven());
        let opt_requirement = SurfaceRestEntry { optional: true, ..required };
        let opt_sup = make(&mut store, vec![], vec![opt_requirement], SurfaceRowTail::Open);
        let absent = make(&mut store, vec![], vec![], SurfaceRowTail::Closed);
        assert!(relate(&mut store, &hierarchy, absent, opt_sup).is_proven());
    }

    #[test]
    fn declared_rest_coverage_normalizes_split_complete_and_finite_domains() {
        use crate::types::row::{SurfaceRestEntry, SurfaceRouteArm, SurfaceRowData, SurfaceRowTail, declared_rest_domain};
        use crate::types::store::{CallableParameterType as P, CallableType, PackTypeElement};
        use telos_ast::ast::RestMode as M;
        use telos_common::selector::Selector;
        use telos_type_meta::declaration::RestValueKindRef as R;
        let mut store = TypeStore::new();
        let hierarchy = MapTypeHierarchy::new();
        let any = store.any();
        let unit = store.unit();
        let make = |store: &mut TypeStore, fixed: &str, parameters: Vec<P>, tail| {
            let domain = declared_rest_domain(Selector::try_decode_exact(fixed).unwrap(), &parameters).unwrap();
            let signature = store.callable(CallableType {
                parameters: parameters.into_boxed_slice(),
                return_type: unit,
            });
            store.surface(
                SurfaceRowData::new(
                    vec![],
                    vec![SurfaceRestEntry {
                        domain,
                        optional: false,
                        arms: Box::new([SurfaceRouteArm {
                            signature,
                            is_final: false,
                            routable: true,
                        }]),
                    }],
                    tail,
                )
                .unwrap(),
            )
        };
        let element = |ty, mode| P::new(ty).with_rest_value(mode, R::Element);
        let split = |ty| vec![element(ty, M::Positional), element(ty, M::Labeled)];
        let complete = |ty| vec![element(ty, M::Complete)];
        let narrow_complete = make(&mut store, "r()", complete(unit), SurfaceRowTail::Open);
        let wide_split = make(&mut store, "r()", split(any), SurfaceRowTail::Closed);
        assert!(relate(&mut store, &hierarchy, wide_split, narrow_complete).is_proven());
        let wide_complete = make(&mut store, "r()", complete(any), SurfaceRowTail::Open);
        let narrow_split = make(&mut store, "r()", split(unit), SurfaceRowTail::Closed);
        assert!(!relate(&mut store, &hierarchy, narrow_split, wide_complete).is_proven());
        let same_split = make(&mut store, "r()", split(unit), SurfaceRowTail::Open);
        let same_complete = make(&mut store, "r()", complete(unit), SurfaceRowTail::Closed);
        assert!(relate(&mut store, &hierarchy, same_complete, same_split).is_proven());
        assert!(relate(&mut store, &hierarchy, narrow_split, narrow_complete).is_proven());

        // The complete source envelope is geometrically wider, but the
        // finite product requires exactly one positional and one named slot.
        let finite = store
            .pack(Box::new([PackTypeElement::unlabeled(unit), PackTypeElement::labeled("name".into(), unit)]))
            .unwrap();
        let finite_source = make(
            &mut store,
            "r()",
            vec![P::new(finite).with_rest_value(M::Complete, R::Lane)],
            SurfaceRowTail::Open,
        );
        let narrow_envelope = make(
            &mut store,
            "r(name)",
            vec![element(any, M::Positional), P::new(any).with_label("name")],
            SurfaceRowTail::Closed,
        );
        assert!(relate(&mut store, &hierarchy, narrow_envelope, finite_source).is_proven());
        assert!(!relate(&mut store, &hierarchy, narrow_envelope, narrow_complete).is_proven());
        let exact = store.callable(CallableType {
            parameters: Box::new([P::new(any), P::new(any).with_label("name")]),
            return_type: unit,
        });
        let exact_only = store.surface(
            SurfaceRowData::closed(vec![crate::types::row::SurfaceRowEntry {
                selector: Selector::try_decode_exact("r(_,name)").unwrap(),
                optional: false,
                arms: Box::new([SurfaceRouteArm {
                    signature: exact,
                    is_final: false,
                    routable: true,
                }]),
            }])
            .unwrap(),
        );
        let tuple = store.tuple(Box::new([PackTypeElement::unlabeled(unit), PackTypeElement::labeled("name".into(), unit)]));
        let tuple_source = make(
            &mut store,
            "r()",
            vec![P::new(tuple).with_rest_value(M::Complete, R::Lane)],
            SurfaceRowTail::Open,
        );
        assert!(relate(&mut store, &hierarchy, narrow_envelope, tuple_source).is_proven());
        assert!(relate(&mut store, &hierarchy, exact_only, tuple_source).is_proven());
        assert!(!relate(&mut store, &hierarchy, tuple, finite).is_proven());
        assert!(relate(&mut store, &hierarchy, exact_only, finite_source).is_proven());
        assert!(!relate(&mut store, &hierarchy, exact_only, narrow_complete).is_proven());
    }

    #[test]
    fn declared_rest_coverage_checks_compatible_exact_shadows() {
        use crate::types::row::{SurfaceRestEntry, SurfaceRouteArm, SurfaceRowData, SurfaceRowEntry, SurfaceRowTail, declared_rest_domain};
        use crate::types::store::{CallableParameterType as P, CallableType};
        use telos_ast::ast::RestMode as M;
        use telos_common::selector::Selector;
        use telos_type_meta::declaration::RestValueKindRef as R;
        let mut store = TypeStore::new();
        let hierarchy = MapTypeHierarchy::new();
        let any = store.any();
        let unit = store.unit();
        let route = |store: &mut TypeStore, parameter, result| {
            let parameters = Box::new([P::new(parameter).with_rest_value(M::Positional, R::Element)]);
            let domain = declared_rest_domain(Selector::try_decode_exact("r()").unwrap(), parameters.as_ref()).unwrap();
            let signature = store.callable(CallableType {
                parameters,
                return_type: result,
            });
            SurfaceRestEntry {
                domain,
                optional: false,
                arms: Box::new([SurfaceRouteArm {
                    signature,
                    is_final: false,
                    routable: true,
                }]),
            }
        };
        let promised = route(&mut store, unit, unit);
        let implementing = route(&mut store, any, unit);
        let sup = store.surface(SurfaceRowData::new(vec![], vec![promised], SurfaceRowTail::Closed).unwrap());
        let shadow = |store: &mut TypeStore, result, optional| {
            let selector = Selector::try_decode_exact("r(_)").unwrap();
            let signature = store.callable(CallableType {
                parameters: Box::new([P::new(any)]),
                return_type: result,
            });
            let entry = SurfaceRowEntry {
                selector,
                optional,
                arms: Box::new([SurfaceRouteArm {
                    signature,
                    is_final: false,
                    routable: true,
                }]),
            };
            store.surface(SurfaceRowData::new(vec![entry], vec![implementing.clone()], SurfaceRowTail::Closed).unwrap())
        };
        let compatible = shadow(&mut store, unit, false);
        let wrong_result = shadow(&mut store, any, false);
        let optional = shadow(&mut store, unit, true);
        assert!(relate(&mut store, &hierarchy, compatible, sup).is_proven());
        assert!(!relate(&mut store, &hierarchy, wrong_result, sup).is_proven());
        assert!(!relate(&mut store, &hierarchy, optional, sup).is_proven());

        // A concrete rest route also implements an exact promise on an open row.
        let exact_signature = store.callable(CallableType {
            parameters: Box::new([P::new(unit), P::new(unit)]),
            return_type: unit,
        });
        let exact_promise = store.surface(
            SurfaceRowData::open(vec![SurfaceRowEntry {
                selector: Selector::try_decode_exact("r(_,_)").unwrap(),
                optional: false,
                arms: Box::new([SurfaceRouteArm {
                    signature: exact_signature,
                    is_final: false,
                    routable: true,
                }]),
            }])
            .unwrap(),
        );
        let rest_only = store.surface(SurfaceRowData::new(vec![], vec![implementing], SurfaceRowTail::Closed).unwrap());
        assert!(relate(&mut store, &hierarchy, rest_only, exact_promise).is_proven());
    }

    #[test]
    fn type_value_lattice_uses_canonical_carriers_and_bounded_relation() {
        let builtins = crate::typing_builtins::TypingBuiltins::shared().expect("canonical typing identities");
        let mut store = TypeStore::new();
        let hierarchy = MapTypeHierarchy::new();
        let unit = store.unit();
        let any = store.any();
        let plain_type = store.type_classifier();
        let other_kind = store.arrow_kind(Box::new([KindId::TYPE]), KindId::TYPE);
        let constructor_form = store.classifier_of_kind(other_kind);
        let any_form = store.nominal_type(builtins.any_form.clone());
        let apply = |store: &mut TypeStore, declaration: DeclarationId, bound: TypeId| {
            let origin = store.nominal_form(declaration, other_kind);
            store.apply_type_form(origin, &[bound]).unwrap()
        };
        let subtype_unit = apply(&mut store, builtins.subtype_of.clone(), unit);
        let subtype_any = apply(&mut store, builtins.subtype_of.clone(), any);
        let test_unit = apply(&mut store, builtins.test_of.clone(), unit);
        let test_any = apply(&mut store, builtins.test_of.clone(), any);
        let meta_unit = apply(&mut store, builtins.meta.clone(), unit);
        let meta_any = apply(&mut store, builtins.meta.clone(), any);
        let user_test = apply(&mut store, test_decl("TestOf"), unit);
        for (source, target) in [
            (meta_unit, test_unit),
            (meta_unit, meta_any),
            (meta_unit, subtype_any),
            (test_unit, test_any),
            (test_unit, subtype_unit),
            (subtype_unit, subtype_any),
            (subtype_any, plain_type),
            (plain_type, subtype_any),
            (meta_unit, plain_type),
            (constructor_form, any_form),
            (test_unit, any_form),
        ] {
            assert!(relate(&mut store, &hierarchy, source, target).is_proven(), "{source:?} <: {target:?}");
        }
        for (source, target) in [
            (subtype_unit, test_unit),
            (test_unit, meta_unit),
            (plain_type, test_any),
            (test_any, test_unit),
            (constructor_form, plain_type),
            (user_test, test_any),
            (any_form, plain_type),
        ] {
            assert!(relate(&mut store, &hierarchy, source, target).is_refuted(), "{source:?} !<: {target:?}");
        }
        let mut budget = QueryBudget {
            max_relation_pairs: 1,
            ..QueryBudget::default()
        };
        assert!(matches!(
            check_subtype_bounded(&mut store, &hierarchy, meta_unit, test_any, &mut budget, &CancellationToken::new()),
            RelationOutcome::BudgetExceeded(_)
        ));
    }

    #[test]
    fn class_object_type_refines_testable_instance_bound() {
        let builtins = crate::typing_builtins::TypingBuiltins::shared().expect("canonical typing identities");
        let mut store = TypeStore::new();
        let hierarchy = MapTypeHierarchy::new();
        let declaration = test_decl("CarrierProbe");
        let instance = store.nominal_type(declaration.clone());
        let object = store.class_object_type(declaration);
        let kind = store.arrow_kind(Box::new([KindId::TYPE]), KindId::TYPE);
        let origin = store.nominal_form(builtins.test_of.clone(), kind);
        let target = store.apply_type_form(origin, &[instance]).unwrap();
        let plain = store.type_classifier();
        assert!(relate(&mut store, &hierarchy, object, target).is_proven());
        assert!(relate(&mut store, &hierarchy, object, plain).is_proven());
        assert!(relate(&mut store, &hierarchy, instance, target).is_refuted());
    }

    #[test]
    fn inc003_target_union_proof_survives_earlier_blocked_member() {
        let mut store = TypeStore::new();
        let hier = MapTypeHierarchy::new();
        let int = store.nominal(test_decl("Int"));
        let projection = blocked_witness(&mut store, int);
        assert!(relate(&mut store, &hier, projection, int).is_blocked(), "witness must block against a nominal");

        for members in [[int, projection], [projection, int]] {
            let union = store.union(&members);
            let outcome = relate(&mut store, &hier, projection, union);
            assert!(outcome.is_proven(), "P <: N | P must be proven for {members:?}: {outcome:?}");
        }
    }

    #[test]
    fn inc003_target_union_without_proof_stays_blocked() {
        let mut store = TypeStore::new();
        let hier = MapTypeHierarchy::new();
        let int = store.nominal(test_decl("Int"));
        let string = store.nominal(test_decl("String"));
        let projection = blocked_witness(&mut store, int);
        for members in [[int, projection], [projection, int]] {
            let union = store.union(&members);
            let outcome = relate(&mut store, &hier, string, union);
            assert!(outcome.is_blocked(), "refuted + blocked alternatives must stay unresolved: {outcome:?}");
        }
    }

    #[test]
    fn inc008_source_union_refutation_survives_earlier_blocked_member() {
        let mut store = TypeStore::new();
        let hier = MapTypeHierarchy::new();
        let int = store.nominal(test_decl("Int"));
        // Allocate the blocked member first so canonical union order visits it
        // before the refuted one.
        let projection = blocked_witness(&mut store, int);
        let string = store.nominal(test_decl("String"));
        for members in [[projection, string], [string, projection]] {
            let union = store.union(&members);
            let outcome = relate(&mut store, &hier, union, int);
            assert!(
                matches!(outcome, RelationOutcome::Refuted(RelationFailure::UnionMemberMismatch { .. })),
                "a refuted member decides ALL regardless of order: {outcome:?}"
            );
        }
    }

    #[test]
    fn conjunction_refutation_survives_earlier_blocked_tuple_element() {
        let mut store = TypeStore::new();
        let hier = MapTypeHierarchy::new();
        let int = store.nominal(test_decl("Int"));
        let string = store.nominal(test_decl("String"));
        let projection = blocked_witness(&mut store, int);
        // Tuple element relations fold through the same ALL reducer.
        let actual = store.tuple(vec![TupleTypeElement::unlabeled(projection), TupleTypeElement::unlabeled(string)].into_boxed_slice());
        let expected = store.tuple(vec![TupleTypeElement::unlabeled(int), TupleTypeElement::unlabeled(int)].into_boxed_slice());
        let outcome = relate(&mut store, &hier, actual, expected);
        assert!(
            outcome.is_refuted(),
            "later refuted element must not be hidden by an earlier blocked one: {outcome:?}"
        );
    }

    #[test]
    fn inc002_labeled_tuple_lane_is_ordered() {
        let mut store = TypeStore::new();
        let hier = MapTypeHierarchy::new();
        let int = store.nominal(test_decl("Int"));
        let string = store.nominal(test_decl("String"));
        let a_then_b = store.tuple(vec![TupleTypeElement::labeled("a".into(), int), TupleTypeElement::labeled("b".into(), string)].into_boxed_slice());
        let b_then_a = store.tuple(vec![TupleTypeElement::labeled("b".into(), string), TupleTypeElement::labeled("a".into(), int)].into_boxed_slice());
        assert!(relate(&mut store, &hier, a_then_b, a_then_b).is_proven());
        assert!(
            relate(&mut store, &hier, a_then_b, b_then_a).is_refuted(),
            "labels must match at corresponding positions"
        );
        assert!(relate(&mut store, &hier, b_then_a, a_then_b).is_refuted());
    }

    #[test]
    fn inc002_source_remainder_cannot_supply_required_labeled_entry() {
        let mut store = TypeStore::new();
        let hier = MapTypeHierarchy::new();
        let int = store.nominal(test_decl("Int"));
        let open_source = store.intern_with_kind(
            TypeData::Tuple(super::super::store::TupleType {
                elements: Box::new([]),
                positional_remainder: AnonymousTupleRemainder::None,
                labeled_remainder: AnonymousTupleRemainder::Typed(int),
            }),
            KindId::TYPE,
        );
        let required = store.tuple(vec![TupleTypeElement::labeled("a".into(), int)].into_boxed_slice());
        assert!(
            relate(&mut store, &hier, open_source, required).is_refuted(),
            "a remainder may hold zero entries"
        );
    }

    fn open_parameter(store: &mut TypeStore) -> TypeId {
        use crate::types::parameter::{TypeParameterData, TypeParameterOwner};
        let id = store.intern_type_parameter(TypeParameterData::new(
            TypeParameterOwner::Declaration(test_decl("Owner")),
            0,
            "T".to_string(),
            KindId::TYPE,
        ));
        store.parameter_form(id)
    }

    fn knowledge_relation(store: &mut TypeStore, hier: &MapTypeHierarchy, actual: TypeId, expected: TypeId) -> RelationOutcome {
        let actual = TypeKnowledge::established(actual, EvidenceOrigin::Syntax);
        let mut budget = QueryBudget::default();
        check_knowledge_against_type_bounded(store, hier, &actual, expected, &mut budget, &CancellationToken::new())
    }

    #[test]
    fn inc010_canonical_proof_precedes_parameter_uncertainty() {
        let mut store = TypeStore::new();
        let hier = MapTypeHierarchy::new();
        let parameter = open_parameter(&mut store);
        let int = store.nominal(test_decl("Int"));
        let never = store.never();
        let parameter_or_int = store.union(&[parameter, int]);
        assert!(
            knowledge_relation(&mut store, &hier, never, parameter).is_proven(),
            "Never is the bottom proper type"
        );
        assert!(knowledge_relation(&mut store, &hier, parameter, parameter_or_int).is_proven(), "T <: T | Int");
    }

    #[test]
    fn rigid_parameter_mismatches_are_refuted_while_bounded_relations_are_proven() {
        struct BoundedHierarchy {
            inner: MapTypeHierarchy,
            upper: HashMap<TypeId, Vec<TypeId>>,
            lower: HashMap<TypeId, Vec<TypeId>>,
        }
        impl TypeHierarchy for BoundedHierarchy {
            fn superclass(&self, declaration: &DeclarationId) -> Option<&DeclarationId> {
                self.inner.superclass(declaration)
            }
            fn is_subclass(&self, sub: &DeclarationId, sup: &DeclarationId) -> bool {
                self.inner.is_subclass(sub, sup)
            }
            fn generic_upper_bounds(&self, sub: TypeId) -> Vec<TypeId> {
                self.upper.get(&sub).cloned().unwrap_or_default()
            }
            fn generic_lower_bounds(&self, sup: TypeId) -> Vec<TypeId> {
                self.lower.get(&sup).cloned().unwrap_or_default()
            }
        }

        let mut store = TypeStore::new();
        let mut inner = MapTypeHierarchy::new();
        let animal_decl = test_decl("Animal");
        let dog_decl = test_decl("Dog");
        inner.insert(dog_decl.clone(), animal_decl.clone());
        let animal = store.nominal(animal_decl);
        let dog = store.nominal(dog_decl);
        let int = store.nominal(test_decl("Int"));
        let param_t = open_parameter(&mut store);
        let param_u = {
            use crate::types::parameter::{TypeParameterData, TypeParameterOwner};
            let id = store.intern_type_parameter(TypeParameterData::new(
                TypeParameterOwner::Declaration(test_decl("Owner")),
                1,
                "U".to_string(),
                KindId::TYPE,
            ));
            store.parameter_form(id)
        };

        // Unbounded rigid parameter mismatches must refute in both directions.
        for (actual, expected) in [(param_t, int), (int, param_t), (param_t, param_u)] {
            let outcome = knowledge_relation(&mut store, &inner, actual, expected);
            assert!(outcome.is_refuted(), "unbounded rigid parameter mismatch must refute: {outcome:?}");
        }

        // Upper, lower, and symmetric equivalence bounds must prove valid relations
        // and still refute unrelated targets without cycling into Blocked.
        let bounded = BoundedHierarchy {
            inner,
            upper: HashMap::from([(param_t, vec![param_u]), (param_u, vec![param_t, animal])]),
            lower: HashMap::from([(param_t, vec![param_u, animal]), (param_u, vec![param_t])]),
        };
        let check = |store: &mut TypeStore, actual: TypeId, expected: TypeId| {
            let actual = TypeKnowledge::established(actual, EvidenceOrigin::Syntax);
            let mut budget = QueryBudget::default();
            check_knowledge_against_type_bounded(store, &bounded, &actual, expected, &mut budget, &CancellationToken::new())
        };
        assert!(check(&mut store, param_t, animal).is_proven(), "T == U <: Animal implies T <: Animal");
        assert!(check(&mut store, dog, param_t).is_proven(), "Dog <: Animal == T implies Dog <: T");
        assert!(check(&mut store, param_t, int).is_refuted(), "symmetric T == U must refute T <: Int");
        assert!(check(&mut store, int, param_t).is_refuted(), "symmetric T == U must refute Int <: T");
    }

    #[test]
    fn block_reason_join_is_commutative() {
        let reasons = [
            BlockReason::RecursiveFixpoint,
            BlockReason::SuppressedDependency,
            BlockReason::OpaqueNative("a".into()),
            BlockReason::OpaqueNative("b".into()),
            BlockReason::InferenceDidNotConverge,
        ];
        for left in &reasons {
            for right in &reasons {
                assert_eq!(left.clone().join(right.clone()), right.clone().join(left.clone()), "{left:?} vs {right:?}");
            }
        }
    }

    #[test]
    fn intersection_representation_and_glb_laws_are_conservative() {
        let mut store = TypeStore::new();
        let mut hierarchy = MapTypeHierarchy::new();

        let animal_decl = test_decl("Animal");
        let dog_decl = test_decl("Dog");
        let cat_decl = test_decl("Cat");
        let poodle_decl = test_decl("Poodle");
        hierarchy.insert(dog_decl.clone(), animal_decl.clone());
        hierarchy.insert(cat_decl.clone(), animal_decl.clone());
        hierarchy.insert(poodle_decl.clone(), dog_decl.clone());

        let animal = store.nominal(animal_decl);
        let dog = store.nominal(dog_decl);
        let cat = store.nominal(cat_decl);
        let poodle = store.nominal(poodle_decl);
        let any = store.any();
        let never = store.never();

        assert_eq!(store.intersection(&[]), any);
        assert_eq!(store.intersection(&[dog]), dog);
        assert_eq!(store.intersection(&[dog, dog]), dog);
        assert_eq!(store.intersection(&[dog, any]), dog);
        assert_eq!(store.intersection(&[dog, never]), never);

        let dog_animal = store.intersection(&[dog, animal]);
        assert!(matches!(store.get(dog_animal), TypeData::Intersection(members) if members.len() == 2));
        assert!(relate(&mut store, &hierarchy, dog_animal, dog).is_proven());
        assert!(relate(&mut store, &hierarchy, dog_animal, animal).is_proven());
        assert!(
            relate(&mut store, &hierarchy, dog, dog_animal).is_proven(),
            "subtype absorption must make Dog equivalent to Dog & Animal"
        );
        assert!(
            relate(&mut store, &hierarchy, poodle, dog_animal).is_proven(),
            "GLB introduction: L <: A and L <: B implies L <: A & B"
        );

        let nested = store.intersection(&[dog_animal, cat]);
        assert!(matches!(store.get(nested), TypeData::Intersection(members) if members.len() == 3));
        assert!(relate(&mut store, &hierarchy, nested, animal).is_proven());

        let siblings = store.intersection(&[dog, cat]);
        assert!(matches!(store.get(siblings), TypeData::Intersection(members) if members.len() == 2));
        assert!(
            !relate(&mut store, &hierarchy, siblings, never).is_proven(),
            "unproved disjointness must not collapse to Never"
        );
    }

    #[test]
    fn subtype_relations_hold() {
        let mut store = TypeStore::new();
        let mut hier = MapTypeHierarchy::new();

        let object = test_decl("Object");
        let number = test_decl("Number");
        let int = test_decl("Int");
        let string = test_decl("String");

        hier.insert(number.clone(), object.clone());
        hier.insert(int.clone(), number.clone());
        hier.insert(string.clone(), object.clone());

        let t_obj = store.nominal(object);
        let t_num = store.nominal(number);
        let t_int = store.nominal(int);
        let t_str = store.nominal(string);

        // Int <: Int
        assert!(is_subtype(&mut store, &hier, t_int, t_int));
        // Never <: Int
        let never = store.never();
        assert!(is_subtype(&mut store, &hier, never, t_int));
        // Int <: Number

        assert!(is_subtype(&mut store, &hier, t_int, t_num));
        // Int <: Object
        assert!(is_subtype(&mut store, &hier, t_int, t_obj));
        // String !<: Int
        assert!(!is_subtype(&mut store, &hier, t_str, t_int));

        // Int <: (Int | String)
        let int_or_str = store.union(&[t_int, t_str]);
        assert!(is_subtype(&mut store, &hier, t_int, int_or_str));
        // (Int | String) <: Object
        assert!(is_subtype(&mut store, &hier, int_or_str, t_obj));
        // (Int | String) !<: Number
        assert!(!is_subtype(&mut store, &hier, int_or_str, t_num));
    }

    #[test]
    fn assignability_rejects_sound_contradiction() {
        let mut store = TypeStore::new();
        let hier = MapTypeHierarchy::new();

        let t_int = store.nominal(test_decl("Int"));
        let t_str = store.nominal(test_decl("String"));

        let actual = TypeKnowledge::established(t_int, EvidenceOrigin::Syntax);
        let expected = TypeKnowledge::assumed(t_str, EvidenceOrigin::DeveloperAnnotation);

        let res = check_assignability(&mut store, &hier, &actual, &expected);
        assert!(res.is_refuted());
    }

    #[test]
    fn knowledge_to_contract_relation_preserves_real_operands() {
        let mut store = TypeStore::new();
        let hier = MapTypeHierarchy::new();
        let actual_ty = store.nominal(test_decl("Int"));
        let expected_ty = store.nominal(test_decl("String"));
        let actual = TypeKnowledge::established(actual_ty, super::super::evidence::EvidenceOrigin::Syntax);

        let result = check_knowledge_against_type(&mut store, &hier, &actual, expected_ty);
        assert_eq!(
            result,
            Assignability::Refuted {
                actual: actual_ty,
                expected: expected_ty,
                reason: RefutationReason::IncompatibleNominal,
            }
        );
    }

    #[test]
    fn existential_pack_charges_caller_and_preserves_depth_on_cache_hits() {
        struct AuthorityHierarchy<'a>(TraitAuthority<'a>);
        impl TypeHierarchy for AuthorityHierarchy<'_> {
            fn superclass(&self, _: &DeclarationId) -> Option<&DeclarationId> {
                None
            }
            fn is_subclass(&self, sub: &DeclarationId, sup: &DeclarationId) -> bool {
                sub == sup
            }
            fn trait_authority(&self) -> Option<TraitAuthority<'_>> {
                Some(self.0)
            }
        }
        // A compiler-derived Behavioral proof requires no explicit impl
        // fixture but still enters the generic conformance proof engine.
        let trait_decl = crate::core_surface::identity::DispatchUniverseIds::new().behavioral;
        let mut surfaces = crate::traits::TraitSurfaceTable::new();
        surfaces.insert(Arc::new(crate::traits::TraitSurface::new(trait_decl.clone(), None)));
        let index = crate::impls::ConformanceIndex::new();
        let plans = crate::impls::ConformanceWitnessPlans::default();
        let rules = crate::derived_conformance::DerivedConformanceRuleIndex::new();
        let declarations = crate::declarations::DeclarationTypeTable::new();
        let hierarchy = AuthorityHierarchy(TraitAuthority {
            conformance_index: &index,
            witness_plans: &plans,
            trait_surfaces: &surfaces,
            derived_rules: &rules,
            declarations: &declarations,
        });
        let mut store = TypeStore::new();
        let sub = store.nominal(test_decl("PackSubject"));
        let sup = store.existential(crate::traits::TraitRef::new(trait_decl, Vec::<TypeId>::new()), []);
        let token = CancellationToken::new();
        let mut budget = QueryBudget::new(1);
        assert_eq!(
            check_subtype_bounded(&mut store, &hierarchy, sub, sup, &mut budget, &token),
            RelationOutcome::BudgetExceeded(BudgetReport::new(crate::types::outcome::BudgetKind::Steps, 1, 2))
        );
        assert_eq!(budget.steps_taken, 2);
        assert_eq!(budget.pairs_checked, 1);
        let authority = RelationAuthorityKey {
            store_id: store.id(),
            variance_epoch: store.variance_epoch(),
            hierarchy_token: 1,
            assumptions_token: 0,
        };
        let mut cache = ScopedRelationCache::default();
        let mut budget = QueryBudget::new(2);
        assert!(check_subtype_bounded_with_cache(&mut store, &hierarchy, sub, sup, &mut budget, &token, &mut cache, authority, || (), |_| {},).is_proven());
        assert_eq!(budget.steps_taken, 2);
        assert_eq!(cache.get(&DefinitiveRelationKey { authority, sub, sup }).unwrap().max_depth_used, 1);
        let mut tight = QueryBudget {
            max_type_depth: 0,
            ..QueryBudget::default()
        };
        assert_eq!(
            check_subtype_bounded_with_cache(
                &mut store,
                &hierarchy,
                sub,
                sup,
                &mut tight,
                &token,
                &mut cache,
                authority,
                || panic!("depth failure cannot be cached"),
                |_| panic!("nested proof exceeds cap"),
            ),
            RelationOutcome::BudgetExceeded(BudgetReport::new(crate::types::outcome::BudgetKind::TypeDepth, 0, 1))
        );
        token.cancel();
        assert!(check_subtype_bounded(&mut store, &hierarchy, sub, sup, &mut tight, &token).is_cancelled());
    }

    #[test]
    fn bounded_relation_handles_budget_and_cancellation() {
        let mut store = TypeStore::new();
        let hier = MapTypeHierarchy::new();
        let t_int = store.nominal(test_decl("Int"));
        let t_str = store.nominal(test_decl("String"));

        let token = CancellationToken::new();
        token.cancel();
        let mut budget = QueryBudget::new(10);
        let res = check_subtype_bounded(&mut store, &hier, t_int, t_str, &mut budget, &token);
        assert!(res.is_cancelled());

        let uncancelled = CancellationToken::new();
        let mut tiny_budget = QueryBudget::new(0);
        let res = check_subtype_bounded(&mut store, &hier, t_int, t_str, &mut tiny_budget, &uncancelled);
        assert!(res.is_budget_exceeded());
    }

    #[test]
    fn nested_structural_relation_preserves_terminal_outcomes() {
        let mut store = TypeStore::new();
        let mut hier = MapTypeHierarchy::new();
        let int_ty = store.nominal(test_decl("Int"));
        let number_ty = store.nominal(test_decl("Number"));
        let string_ty = store.nominal(test_decl("String"));
        hier.insert(test_decl("Int"), test_decl("Number"));
        let actual = store.tuple(vec![TupleTypeElement::unlabeled(int_ty), TupleTypeElement::unlabeled(string_ty)].into_boxed_slice());
        let expected = store.tuple(vec![TupleTypeElement::unlabeled(number_ty), TupleTypeElement::unlabeled(string_ty)].into_boxed_slice());

        let token = CancellationToken::new();
        let mut tiny_budget = QueryBudget::new(2);
        let exhausted = check_subtype_bounded(&mut store, &hier, actual, expected, &mut tiny_budget, &token);
        assert!(
            matches!(exhausted, RelationOutcome::BudgetExceeded(_)),
            "nested exhaustion was flattened: {exhausted:#?}"
        );

        token.cancel();
        let mut budget = QueryBudget::default();
        let cancelled = check_subtype_bounded(&mut store, &hier, actual, expected, &mut budget, &token);
        assert_eq!(cancelled, RelationOutcome::Cancelled);
    }

    #[test]
    fn dynamic_boundary_obligation_survives_assignability_projection() {
        let mut store = TypeStore::new();
        let hier = MapTypeHierarchy::new();
        let int_ty = store.nominal(test_decl("Int"));
        let actual = TypeKnowledge::Dynamic(super::super::evidence::DynamicReason::RuntimeReflection);
        let expected = TypeKnowledge::assumed(int_ty, EvidenceOrigin::DeveloperAnnotation);

        let mut budget = QueryBudget::default();
        let token = CancellationToken::new();
        let bounded = check_assignability_bounded(&mut store, &hier, &actual, &expected, &mut budget, &token);
        let RelationOutcome::DynamicBoundary(obligation) = bounded else {
            panic!("expected dynamic boundary, got {bounded:#?}");
        };
        assert_eq!(obligation.reason, "dynamic boundary");

        let projected = check_assignability(&mut store, &hier, &actual, &expected);
        assert!(matches!(projected, Assignability::DynamicBoundary(ref obligation) if obligation.reason == "dynamic boundary"));
        assert!(!projected.is_assignable(), "dynamic boundary is not static proof");
    }

    fn template(declaration: DeclarationId, supertype: TypeId) -> GenericSupertypeTemplate {
        GenericSupertypeTemplate {
            declaration,
            supertype,
            structural_form: Some("Base".into()),
        }
    }

    #[test]
    fn direct_superclass_retraction_preserves_generic_template() {
        let mut store = TypeStore::new();
        let child = test_decl("Child");
        let base = test_decl("Base");
        let template = template(child.clone(), store.nominal(base.clone()));
        let mut hierarchy = MapTypeHierarchy::new();

        hierarchy.insert(child.clone(), base.clone());
        hierarchy.insert_template(template.clone());
        hierarchy.remove_superclass(&child);

        assert_eq!(hierarchy.superclass(&child), None);
        assert_eq!(hierarchy.supertype_template(&child), Some(&template));
    }

    #[test]
    fn template_retraction_preserves_direct_superclass() {
        let mut store = TypeStore::new();
        let child = test_decl("Child");
        let base = test_decl("Base");
        let template = template(child.clone(), store.nominal(base.clone()));
        let mut hierarchy = MapTypeHierarchy::new();

        hierarchy.insert(child.clone(), base.clone());
        hierarchy.insert_template(template);
        hierarchy.remove_template(&child);

        assert_eq!(hierarchy.superclass(&child), Some(&base));
        assert_eq!(hierarchy.supertype_template(&child), None);
    }

    #[test]
    fn template_insertion_does_not_manufacture_direct_superclass() {
        let mut store = TypeStore::new();
        let child = test_decl("Child");
        let base = test_decl("Base");
        let template = template(child.clone(), store.nominal(base));
        let mut hierarchy = MapTypeHierarchy::new();

        hierarchy.insert_template(template.clone());

        assert_eq!(hierarchy.superclass(&child), None);
        assert_eq!(hierarchy.supertype_template(&child), Some(&template));
    }

    #[test]
    fn active_pair_is_removed_after_terminal_nested_relation() {
        let mut store = TypeStore::new();
        let mut hierarchy = MapTypeHierarchy::new();
        let int = store.nominal(test_decl("Int"));
        let number = store.nominal(test_decl("Number"));
        let string = store.nominal(test_decl("String"));
        hierarchy.insert(test_decl("Int"), test_decl("Number"));
        let expected = store.union(&[number, string]);
        let actual = store.tuple(Box::new([TupleTypeElement::unlabeled(int), TupleTypeElement::unlabeled(int)]));
        let required = store.tuple(Box::new([TupleTypeElement::unlabeled(expected), TupleTypeElement::unlabeled(expected)]));

        let mut budget = QueryBudget::default();
        let token = CancellationToken::new();
        assert!(check_subtype_bounded(&mut store, &hierarchy, actual, required, &mut budget, &token).is_proven());
    }

    #[test]
    fn cv07_tuple_lane_independence() {
        let mut store = TypeStore::new();
        let hier = MapTypeHierarchy::new();
        let int = store.nominal(test_decl("Int"));
        let float = store.nominal(test_decl("Float"));
        let string = store.nominal(test_decl("String"));

        // Open positional only: (Int, *: ..., name: String)
        let open_pos_target = store.intern_with_kind(
            TypeData::Tuple(super::super::store::TupleType {
                elements: Box::new([TupleTypeElement::unlabeled(int), TupleTypeElement::labeled("name".into(), string)]),
                positional_remainder: super::super::store::AnonymousTupleRemainder::Unconstrained,
                labeled_remainder: super::super::store::AnonymousTupleRemainder::None,
            }),
            KindId::TYPE,
        );

        // Source has extra positional: (Int, Float, name: String)
        let src_extra_pos = store.intern_with_kind(
            TypeData::Tuple(super::super::store::TupleType {
                elements: Box::new([
                    TupleTypeElement::unlabeled(int),
                    TupleTypeElement::unlabeled(float),
                    TupleTypeElement::labeled("name".into(), string),
                ]),
                positional_remainder: super::super::store::AnonymousTupleRemainder::None,
                labeled_remainder: super::super::store::AnonymousTupleRemainder::None,
            }),
            KindId::TYPE,
        );
        assert!(
            is_subtype(&mut store, &hier, src_extra_pos, open_pos_target),
            "Extra positional accepted by open positional lane"
        );

        // Source has extra labeled: (Int, name: String, age: Int) -> Rejected because labeled lane is closed!
        let src_extra_lab = store.intern_with_kind(
            TypeData::Tuple(super::super::store::TupleType {
                elements: Box::new([
                    TupleTypeElement::unlabeled(int),
                    TupleTypeElement::labeled("name".into(), string),
                    TupleTypeElement::labeled("age".into(), int),
                ]),
                positional_remainder: super::super::store::AnonymousTupleRemainder::None,
                labeled_remainder: super::super::store::AnonymousTupleRemainder::None,
            }),
            KindId::TYPE,
        );
        assert!(
            !is_subtype(&mut store, &hier, src_extra_lab, open_pos_target),
            "Extra labeled rejected when labeled lane is closed"
        );

        // Open labeled only: (Int, name: String, **: ...)
        let open_lab_target = store.intern_with_kind(
            TypeData::Tuple(super::super::store::TupleType {
                elements: Box::new([TupleTypeElement::unlabeled(int), TupleTypeElement::labeled("name".into(), string)]),
                positional_remainder: super::super::store::AnonymousTupleRemainder::None,
                labeled_remainder: super::super::store::AnonymousTupleRemainder::Unconstrained,
            }),
            KindId::TYPE,
        );
        assert!(
            is_subtype(&mut store, &hier, src_extra_lab, open_lab_target),
            "Extra labeled accepted by open labeled lane"
        );
        assert!(
            !is_subtype(&mut store, &hier, src_extra_pos, open_lab_target),
            "Extra positional rejected when positional lane is closed"
        );
    }

    #[test]
    fn cv08_structural_canonicalization() {
        let mut store = TypeStore::new();
        let hier = MapTypeHierarchy::new();
        let int = store.nominal(test_decl("Int"));
        let string = store.nominal(test_decl("String"));

        let r1 = store.record(Box::new([
            crate::types::row::RecordRowField::required(FieldKey::symbol("a"), int),
            crate::types::row::RecordRowField::required(FieldKey::symbol("b"), string),
        ]));
        let r2 = store.record(Box::new([
            crate::types::row::RecordRowField::required(FieldKey::symbol("b"), string),
            crate::types::row::RecordRowField::required(FieldKey::symbol("a"), int),
        ]));
        assert_eq!(r1, r2, "Unordered record fields canonicalize to identical TypeId");
        assert!(is_subtype(&mut store, &hier, r1, r2));
        assert!(is_subtype(&mut store, &hier, r2, r1));
    }

    #[test]
    fn cv09_proper_type_boundary_packs() {
        let mut store = TypeStore::new();
        let hier = MapTypeHierarchy::new();
        let int = store.nominal(test_decl("Int"));
        let string = store.nominal(test_decl("String"));

        let p1 = store.type_pack(vec![int].into_boxed_slice()).unwrap();
        let p2 = store.type_pack(vec![string].into_boxed_slice()).unwrap();
        assert!(!is_subtype(&mut store, &hier, p1, p2), "Unequal TypePacks do not have subtype relation");
    }

    #[test]
    fn unavailable_existential_authority_is_not_a_definitive_refutation() {
        let mut store = TypeStore::new();
        let hierarchy = MapTypeHierarchy::new();
        let subject = store.nominal(test_decl("Subject"));
        let target = store.existential(crate::traits::TraitRef::new(test_decl("Target"), vec![]), []);
        let source = store.existential(crate::traits::TraitRef::new(test_decl("Source"), vec![]), []);
        assert!(relate(&mut store, &hierarchy, subject, target).is_blocked());
        assert!(relate(&mut store, &hierarchy, source, target).is_blocked());
        assert!(relate(&mut store, &hierarchy, target, target).is_proven());
        let authority = RelationAuthorityKey {
            store_id: store.id(),
            variance_epoch: store.variance_epoch(),
            hierarchy_token: 1,
            assumptions_token: 0,
        };
        let mut cache = ScopedRelationCache::default();
        let mut budget = QueryBudget::default();
        assert!(
            check_subtype_bounded_with_cache(
                &mut store,
                &hierarchy,
                subject,
                target,
                &mut budget,
                &CancellationToken::new(),
                &mut cache,
                authority,
                || (),
                |_| {},
            )
            .is_blocked()
        );
        assert_eq!(cache.len(), 0);
    }

    #[test]
    fn legacy_refutations_are_not_negative_authority() {
        let mut store = TypeStore::new();
        let actual = store.nominal(test_decl("Actual"));
        let expected = store.nominal(test_decl("Expected"));
        let opaque = "unresolved relation";
        for (failure, reason) in [
            (RelationFailure::CycleDetected { sub: actual, sup: expected }, BlockReason::RecursiveFixpoint),
            (RelationFailure::DepthExceeded, BlockReason::RecursiveFixpoint),
            (RelationFailure::Custom(opaque.into()), BlockReason::OpaqueNative(opaque.into())),
        ] {
            let raw = RelationOutcome::Refuted(failure);
            assert!(raw.is_refuted());
            assert!(!raw.is_definitively_refuted());
            assert_eq!(raw.clone().normalize_refutation(), RelationOutcome::Blocked(reason.clone()));
            assert_eq!(relation_to_assignability(raw, Some(actual), Some(expected)), Assignability::Blocked(reason));
        }
        let mismatch: RelationOutcome = RelationOutcome::Refuted(RelationFailure::TypeMismatch { actual, expected });
        assert!(mismatch.is_definitively_refuted());
        assert_eq!(mismatch.clone().normalize_refutation(), mismatch);
    }

    #[test]
    fn record_conjunction_preserves_later_definitive_mismatch_after_blocked_field() {
        use crate::types::row::RecordRowField;
        let mut store = TypeStore::new();
        let hierarchy = MapTypeHierarchy::new();
        let int = store.nominal(test_decl("Int"));
        let string = store.nominal(test_decl("String"));
        let blocked = blocked_witness(&mut store, int);
        let source = store
            .record_row_type_checked(
                vec![RecordRowField::symbol_required("a", blocked), RecordRowField::symbol_required("z", int)],
                RecordRowTail::Closed,
            )
            .unwrap();
        let incompatible = store
            .record_row_type_checked(
                vec![RecordRowField::symbol_required("a", int), RecordRowField::symbol_required("z", string)],
                RecordRowTail::Closed,
            )
            .unwrap();
        let unresolved = store
            .record_row_type_checked(
                vec![RecordRowField::symbol_required("a", int), RecordRowField::symbol_required("z", int)],
                RecordRowTail::Closed,
            )
            .unwrap();
        assert!(relate(&mut store, &hierarchy, blocked, int).is_blocked());
        assert!(relate(&mut store, &hierarchy, source, incompatible).is_definitively_refuted());
        assert!(relate(&mut store, &hierarchy, source, unresolved).is_blocked());
    }

    #[test]
    fn r07_relation_reducer_preserves_non_definitive_failures() {
        let mut store = TypeStore::new();
        let int = store.nominal(test_decl("Int"));
        let string = store.nominal(test_decl("String"));
        let default_mismatch = RelationFailure::TypeMismatch { actual: int, expected: string };

        // All: non-definitive failure is preserved, never overwritten by self.failure.
        let mut all_depth = RelationReducer::new(RelationConnective::All, default_mismatch.clone());
        assert!(all_depth.observe(RelationOutcome::proven(())).is_continue());
        assert!(all_depth.observe(RelationOutcome::Refuted(RelationFailure::DepthExceeded)).is_continue());
        assert_eq!(all_depth.finish(), RelationOutcome::Refuted(RelationFailure::DepthExceeded));

        // All: a later definitive mismatch still refutes the conjunction.
        let mut all_definitive = RelationReducer::new(RelationConnective::All, default_mismatch.clone());
        assert!(all_definitive.observe(RelationOutcome::Refuted(RelationFailure::DepthExceeded)).is_continue());
        let decided = all_definitive.observe(RelationOutcome::Refuted(RelationFailure::IncompatibleNominal {
            actual: test_decl("Int"),
            expected: test_decl("String"),
        }));
        assert_eq!(decided, std::ops::ControlFlow::Break(RelationOutcome::Refuted(default_mismatch.clone())));

        // Any: non-definitive failure prevents fabricating TypeMismatch when no branch proves.
        let mut any_cycle = RelationReducer::new(RelationConnective::Any, default_mismatch.clone());
        assert!(any_cycle.observe(RelationOutcome::Refuted(default_mismatch.clone())).is_continue());
        assert!(
            any_cycle
                .observe(RelationOutcome::Refuted(RelationFailure::CycleDetected { sub: int, sup: string }))
                .is_continue()
        );
        assert_eq!(
            any_cycle.finish(),
            RelationOutcome::Refuted(RelationFailure::CycleDetected { sub: int, sup: string })
        );

        // Any: a later Proven branch still proves the disjunction.
        let mut any_proven = RelationReducer::new(RelationConnective::Any, default_mismatch.clone());
        assert!(any_proven.observe(RelationOutcome::Refuted(RelationFailure::DepthExceeded)).is_continue());
        assert!(any_proven.observe(RelationOutcome::proven(())).is_break());

        // Assignability: CycleDetected and DepthExceeded stay Blocked, never Refuted.
        assert_eq!(
            relation_to_assignability(
                RelationOutcome::Refuted(RelationFailure::CycleDetected { sub: int, sup: string }),
                Some(int),
                Some(string),
            ),
            Assignability::Blocked(BlockReason::RecursiveFixpoint)
        );
        assert_eq!(
            relation_to_assignability(RelationOutcome::Refuted(RelationFailure::DepthExceeded), Some(int), Some(string)),
            Assignability::Blocked(BlockReason::RecursiveFixpoint)
        );
    }

    #[test]
    fn r07_cycle_in_subtype_check_returns_blocked_not_definitive_mismatch() {
        let mut store = TypeStore::new();
        let hier = MapTypeHierarchy::new();
        let int = store.nominal(test_decl("Int"));
        let string = store.nominal(test_decl("String"));

        let mut visited = RelationMemo::new();
        visited.insert((int, string), RelationMemoEntry::InProgress);
        let mut budget = QueryBudget::default();
        let cancellation = CancellationToken::new();
        let outcome = check_subtype_impl(&mut store, &hier, int, string, &mut budget, &cancellation, &mut visited, 0);
        assert_eq!(outcome, RelationOutcome::Blocked(BlockReason::RecursiveFixpoint));
    }

    #[test]
    fn sco003_diamond_dag_reuses_definitive_relation_memo_without_reexpanding_pairs() {
        let mut store = TypeStore::new();
        let hier = MapTypeHierarchy::new();
        let int = store.nominal(test_decl("Int"));
        let string = store.nominal(test_decl("String"));

        // Build a 12-level diamond tuple DAG where each level pairs the previous
        // level with itself: without memoization, comparing two 12-level
        // mismatches/subtypes with distinct leaf pairs would traverse 2^12 = 4096
        // pairs and exceed `max_relation_pairs = 1000`. With memoization, each
        // level is evaluated once (~13 pairs).
        let mut lhs = int;
        let mut rhs = store.any();
        for _ in 0..12 {
            lhs = store.tuple(Box::new([
                crate::types::store::TupleTypeElement { label: None, ty: lhs },
                crate::types::store::TupleTypeElement { label: None, ty: lhs },
            ]));
            rhs = store.tuple(Box::new([
                crate::types::store::TupleTypeElement { label: None, ty: rhs },
                crate::types::store::TupleTypeElement { label: None, ty: rhs },
            ]));
        }

        let mut budget = QueryBudget::default();
        let cancellation = CancellationToken::new();
        let outcome = check_subtype_bounded(&mut store, &hier, lhs, rhs, &mut budget, &cancellation);
        assert!(outcome.is_proven());
        assert!(
            budget.pairs_checked < 100,
            "expected memoized diamond DAG to check <100 pairs, checked {}",
            budget.pairs_checked
        );

        // Now test definitive refutation memoization on the same diamond shape.
        let mut bad_rhs = string;
        for _ in 0..12 {
            bad_rhs = store.tuple(Box::new([
                crate::types::store::TupleTypeElement { label: None, ty: bad_rhs },
                crate::types::store::TupleTypeElement { label: None, ty: bad_rhs },
            ]));
        }
        let mut memo = RelationMemo::new();
        let mut budget2 = QueryBudget::default();
        budget2.begin_relation_query();
        let outcome2 = check_subtype_impl(&mut store, &hier, lhs, bad_rhs, &mut budget2, &cancellation, &mut memo, 0);
        assert!(matches!(outcome2, RelationOutcome::Refuted(_)));
        let first_pairs = budget2.pairs_checked;
        let outcome3 = check_subtype_impl(&mut store, &hier, lhs, bad_rhs, &mut budget2, &cancellation, &mut memo, 0);
        assert_eq!(outcome2, outcome3);
        assert_eq!(budget2.pairs_checked, first_pairs, "cached refutation must not expand pairs again");
    }

    #[test]
    fn scoped_relation_cache_depth_tracks_shallow_width_and_rejects_deep_reuse() {
        let mut store = TypeStore::new();
        let mut hierarchy = MapTypeHierarchy::new();
        let mut left = Vec::new();
        let mut right = Vec::new();
        for i in 0..16 {
            let child = test_decl(&format!("Child{i}"));
            let parent = test_decl(&format!("Parent{i}"));
            hierarchy.insert(child.clone(), parent.clone());
            left.push(TupleTypeElement::unlabeled(store.nominal(child)));
            right.push(TupleTypeElement::unlabeled(store.nominal(parent)));
        }
        let wide = store.tuple(left.into_boxed_slice());
        let wide_bound = store.tuple(right.into_boxed_slice());
        let authority = RelationAuthorityKey {
            store_id: store.id(),
            variance_epoch: store.variance_epoch(),
            hierarchy_token: 1,
            assumptions_token: 0,
        };
        let cancellation = CancellationToken::new();
        let mut cache = ScopedRelationCache::default();
        let mut budget = QueryBudget {
            max_type_depth: 1,
            ..QueryBudget::default()
        };
        assert!(
            check_subtype_bounded_with_cache(
                &mut store,
                &hierarchy,
                wide,
                wide_bound,
                &mut budget,
                &cancellation,
                &mut cache,
                authority,
                || (),
                |_| {},
            )
            .is_proven()
        );
        let key = DefinitiveRelationKey {
            authority,
            sub: wide,
            sup: wide_bound,
        };
        assert_eq!(cache.get(&key).unwrap().max_depth_used, 1, "width is not depth");
        let mut replayed = false;
        assert!(
            check_subtype_bounded_with_cache(
                &mut store,
                &hierarchy,
                wide,
                wide_bound,
                &mut budget,
                &cancellation,
                &mut cache,
                authority,
                || panic!("shallow proof must be reused"),
                |_| replayed = true,
            )
            .is_proven()
        );
        assert!(replayed);

        let mut deep = wide;
        let mut deep_bound = wide_bound;
        for _ in 0..3 {
            deep = store.tuple(Box::new([TupleTypeElement::unlabeled(deep)]));
            deep_bound = store.tuple(Box::new([TupleTypeElement::unlabeled(deep_bound)]));
        }
        let mut warm = QueryBudget::default();
        assert!(
            check_subtype_bounded_with_cache(
                &mut store,
                &hierarchy,
                deep,
                deep_bound,
                &mut warm,
                &cancellation,
                &mut cache,
                authority,
                || (),
                |_| {},
            )
            .is_proven()
        );
        let key = DefinitiveRelationKey {
            authority,
            sub: deep,
            sup: deep_bound,
        };
        assert_eq!(cache.get(&key).unwrap().max_depth_used, 4);
        let mut cold = QueryBudget {
            max_type_depth: 3,
            ..QueryBudget::default()
        };
        let mut cached = cold;
        let expected = check_subtype_bounded(&mut store, &hierarchy, deep, deep_bound, &mut cold, &cancellation);
        assert!(matches!(
            expected,
            RelationOutcome::BudgetExceeded(BudgetReport {
                kind: crate::types::outcome::BudgetKind::TypeDepth,
                limit: 3,
                used: 4,
            })
        ));
        assert_eq!(
            check_subtype_bounded_with_cache(
                &mut store,
                &hierarchy,
                deep,
                deep_bound,
                &mut cached,
                &cancellation,
                &mut cache,
                authority,
                || panic!("nondefinitive result must not be captured"),
                |_| panic!("too-deep proof must not be replayed"),
            ),
            expected
        );
    }

    #[test]
    fn scoped_relation_cache_depth_includes_discarded_blocked_branches() {
        let mut store = TypeStore::new();
        let hierarchy = MapTypeHierarchy::new();
        let int = store.nominal(test_decl("DepthInt"));
        let mut blocked_target = int;
        for _ in 0..3 {
            blocked_target = store.tuple(Box::new([TupleTypeElement::unlabeled(blocked_target)]));
        }
        let mut source = blocked_witness(&mut store, int);
        for _ in 0..3 {
            source = store.tuple(Box::new([TupleTypeElement::unlabeled(source)]));
        }
        assert!(blocked_target < source, "blocked alternative must precede identity");
        assert!(relate(&mut store, &hierarchy, source, blocked_target).is_blocked());
        let target = store.union(&[blocked_target, source]);
        let authority = RelationAuthorityKey {
            store_id: store.id(),
            variance_epoch: store.variance_epoch(),
            hierarchy_token: 1,
            assumptions_token: 0,
        };
        let cancellation = CancellationToken::new();
        let mut cache = ScopedRelationCache::default();
        let mut warm = QueryBudget::default();
        assert!(
            check_subtype_bounded_with_cache(
                &mut store,
                &hierarchy,
                source,
                target,
                &mut warm,
                &cancellation,
                &mut cache,
                authority,
                || (),
                |_| {},
            )
            .is_proven()
        );
        let key = DefinitiveRelationKey {
            authority,
            sub: source,
            sup: target,
        };
        assert_eq!(cache.get(&key).unwrap().max_depth_used, 4);
        let mut cold = QueryBudget {
            max_type_depth: 1,
            ..QueryBudget::default()
        };
        let mut cached = cold;
        let expected = check_subtype_bounded(&mut store, &hierarchy, source, target, &mut cold, &cancellation);
        assert!(expected.is_budget_exceeded());
        assert_eq!(
            check_subtype_bounded_with_cache(
                &mut store,
                &hierarchy,
                source,
                target,
                &mut cached,
                &cancellation,
                &mut cache,
                authority,
                || panic!("budget failure must not be cached"),
                |_| panic!("discarded branch depth must prevent reuse"),
            ),
            expected
        );
    }

    #[test]
    fn relation_memo_hit_obeys_current_depth_cap() {
        let mut store = TypeStore::new();
        let hierarchy = MapTypeHierarchy::new();
        let sub = store.nominal(test_decl("MemoSub"));
        let sup = store.nominal(test_decl("MemoSup"));
        let mut memo = RelationMemo::new();
        memo.insert((sub, sup), RelationMemoEntry::Proven);
        let mut budget = QueryBudget {
            max_type_depth: 1,
            ..QueryBudget::default()
        };
        let cancellation = CancellationToken::new();
        let outcome = check_subtype_impl(&mut store, &hierarchy, sub, sup, &mut budget, &cancellation, &mut memo, 2);
        assert_eq!(
            outcome,
            RelationOutcome::BudgetExceeded(BudgetReport::new(crate::types::outcome::BudgetKind::TypeDepth, 1, 2,))
        );
        assert_eq!(budget.pairs_checked, 0, "memo hits do not expand a pair");
    }

    #[test]
    fn scoped_relation_cache_hit_replays_extra_without_cloning_entry() {
        struct NonCloneExtra(u32);

        let mut store = TypeStore::new();
        let hier = MapTypeHierarchy::new();
        let int = store.nominal(test_decl("Int"));
        let mut budget = QueryBudget::default();
        let cancellation = CancellationToken::new();
        let mut cache: ScopedRelationCache<NonCloneExtra> = ScopedRelationCache::default();
        let authority = RelationAuthorityKey {
            store_id: store.id(),
            variance_epoch: store.variance_epoch(),
            hierarchy_token: 1,
            assumptions_token: 0,
        };

        let mut replayed = 0u32;
        let miss = check_subtype_bounded_with_cache(
            &mut store,
            &hier,
            int,
            int,
            &mut budget,
            &cancellation,
            &mut cache,
            authority,
            || NonCloneExtra(42),
            |extra| replayed += extra.0,
        );
        assert!(miss.is_proven());
        assert_eq!(replayed, 0);
        assert_eq!(cache.misses, 1);
        assert_eq!(cache.hits, 0);

        #[cfg(feature = "perf-observability")]
        let recorder = telos_observability::PerfRecorder::new(telos_observability::PerfRunMetadata::new(
            "relation_hit_test",
            telos_observability::ObservabilityLevel::Summary,
        ));
        #[cfg(feature = "perf-observability")]
        let _guard = recorder.context().install_current_thread();

        for _ in 0..5 {
            let hit = check_subtype_bounded_with_cache(
                &mut store,
                &hier,
                int,
                int,
                &mut budget,
                &cancellation,
                &mut cache,
                authority,
                || unreachable!("capture_extra must not run on hit"),
                |extra| replayed += extra.0,
            );
            assert_eq!(hit, miss);
        }
        assert_eq!(replayed, 42 * 5);
        assert_eq!(cache.hits, 5);
        #[cfg(feature = "perf-observability")]
        {
            let report = recorder.report();
            assert_eq!(
                report
                    .counters
                    .get(&telos_observability::PerfCounter::RelationScopedCacheHits)
                    .copied()
                    .unwrap_or(0),
                5
            );
            assert_eq!(
                report
                    .counters
                    .get(&telos_observability::PerfCounter::RelationHitEvidenceClones)
                    .copied()
                    .unwrap_or(0),
                0
            );
        }
    }
}
