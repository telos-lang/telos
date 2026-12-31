//! Compiler-owned staged semantic database with dynamic dependencies,
//! deterministic scheduling, cancellation, and immutable snapshots.

pub mod budget;
pub mod dependency;
pub mod fingerprint;
pub mod key;
pub mod metrics;
pub mod product;
pub mod query;
pub mod scheduler;
pub mod state;
pub(crate) mod static_fingerprint;

pub use budget::{BudgetKind, BudgetReport, CancellationToken, QueryBudget};
pub use dependency::{DependencyEdge, DependencyIndex, DependencyRecorder, ObservationError, SemanticObservation};
pub use key::{InputFingerprint, ProductFingerprint, QueryFingerprint, QueryKey, QueryKind};
pub use metrics::{InvalidationReason, InvalidationReasonCounts, QueryMetrics};
pub use product::SemanticProduct;
pub use query::{
    CallableBodyQuery, DeclarationSurfaceQuery, FormalQueryInputs, bootstrap_advisory_callable, query_advisory_callable, query_advisory_module,
    query_attribute_argument, query_attribute_publication, query_bootstrap_trait_header, query_bootstrap_trait_surface, query_callable_body,
    query_callable_body_with_formal_inputs, query_callable_expression_body, query_callable_signature, query_declaration_shell, query_declaration_surface,
    query_hierarchy_edge, query_signatureless_callable_body, query_source_formal_attachment, query_source_structure, query_type_member_declaration,
};
pub use scheduler::QueryScheduler;
pub use state::{LivePublicationError, PublishError, QueryOutcome, QueryState, QueryValue};

use crate::diagnostic::SemanticDiagnostic;
use crate::identity::{CallableId, ModuleId, SemanticRevision, WorkspaceId};
use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;
use std::time::Instant;

/// Current owner-local diagnostics keyed by the semantic product that emitted
/// them. Aggregate module-diagnostic rows are deliberately excluded.
pub type QueryDiagnosticIndex = BTreeMap<QueryKey, Arc<[SemanticDiagnostic]>>;

#[derive(Clone, Copy)]
enum QueryLifecycleEvent {
    Request,
    DirectReuse,
    RevalidatedReuse,
    Recomputed,
    Invalidated,
    Blocked,
    Cancelled,
    BudgetExceeded,
    Failed,
}

#[cfg(feature = "perf-observability")]
fn record_semantic_db_counter(counter: telos_observability::PerfCounter, amount: usize) {
    telos_observability::PerfContext::current_thread().record_counter(counter, amount as u64);
}

/// Authority/lifetime domain of a typed query read.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum SemanticProductOrigin {
    /// Immutable closed canonical world, accessible through its separate reader.
    Canonical(crate::canonical_image::CanonicalSemanticWorldId),
    /// Mutable workspace database; ordinary revision validation still applies.
    Workspace(WorkspaceId),
}

/// One authoritative publication transition, not a provider execution event.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ProductChange {
    pub key: QueryKey,
    pub previous: Option<ProductFingerprint>,
    pub current: Option<ProductFingerprint>,
}

/// Immutable native-catalog binding admitted by the session's canonical baseline.
/// It carries no callable types or body evidence; source contract formation
/// remains the owner of those facts.
#[derive(Clone, Copy, Debug, Hash)]
pub(super) struct SourceNativeCallableBinding {
    native_id: telos_native_surface::NativeSurfaceId,
    effects: telos_native_meta::EffectSpec,
    raises: telos_native_meta::RaisesSpec,
    flow: telos_native_meta::ReturnFlowSpec,
    lifecycle: telos_native_meta::NativeLifecycleSpec,
}

impl SourceNativeCallableBinding {
    pub(super) fn apply(self, contract: &mut crate::signature::CallableDeclarationContract) {
        if contract.implementation == telos_common::modifier::ImplementationKind::Native && contract.native_id.is_none() {
            contract.native_id = Some(self.native_id);
            contract.effects = self.effects;
            contract.raises = self.raises;
            contract.flow = self.flow;
            contract.lifecycle = self.lifecycle;
        }
    }
}

/// Compiler-owned staged semantic database for incremental analysis.
///
/// Local states, typed payloads, historical fallback and immutable roots are
/// distinct authorities. Ready does not imply current validation. Workspace
/// commit is separate from the publication of individual query rows.
///
/// Architecture: `docs/spec/arch/semantic/queries/query-publication.md`.
#[derive(Debug)]
pub struct SemanticDb {
    workspace: WorkspaceId,
    canonical: Option<crate::canonical_image::ImmutableSemanticQueryAuthority>,
    source_native_callable_bindings: BTreeMap<CallableId, SourceNativeCallableBinding>,
    revision: SemanticRevision,
    query_states: BTreeMap<QueryKey, QueryState>,
    query_keys_by_module: BTreeMap<ModuleId, BTreeSet<QueryKey>>,
    products: BTreeMap<QueryKey, Arc<SemanticProduct>>,
    // Exact bytes associated with the currently materialized local body, not
    // with a source shard from an arbitrary previous workspace revision.
    callable_body_sources: BTreeMap<QueryKey, Arc<str>>,
    last_known_good: BTreeMap<QueryKey, Arc<SemanticProduct>>,
    index: DependencyIndex,
    scheduler: QueryScheduler,
    metrics: Arc<QueryMetrics>,
    revision_recomputed: BTreeSet<QueryKey>,
    revision_revalidated: BTreeSet<QueryKey>,
    // Counts only successful noncurrent-to-current reuse, not cache hits.
    revision_validation_transitions: usize,
    product_changes: Vec<ProductChange>,
    pending_replacements: BTreeMap<QueryKey, ProductFingerprint>,
    // Retained products whose current-revision validation was revoked by a
    // publication. This is not eviction and is not a provider worklist.
    dirty_current: BTreeSet<QueryKey>,
    transaction: Option<SemanticDbUndoJournal>,
    query_recompute_started: BTreeMap<QueryKey, Instant>,
    incremental: Option<crate::incremental::IncrementalRevision>,
    execution_mode: crate::attribute_analysis::AttributeExecutionMode,
}

#[derive(Debug)]
struct SemanticDbUndoJournal {
    revision: SemanticRevision,
    revision_recomputed: BTreeSet<QueryKey>,
    revision_revalidated: BTreeSet<QueryKey>,
    // Counts only successful noncurrent-to-current reuse, not cache hits.
    revision_validation_transitions: usize,
    product_changes: Vec<ProductChange>,
    pending_replacements: BTreeMap<QueryKey, ProductFingerprint>,
    // Delta log of dirty_current membership changes (true = was present before tx).
    dirty_current_undo: BTreeMap<QueryKey, bool>,
    query_states: BTreeMap<QueryKey, Option<QueryState>>,
    query_keys_by_module: BTreeMap<ModuleId, Option<BTreeSet<QueryKey>>>,
    products: BTreeMap<QueryKey, Option<Arc<SemanticProduct>>>,
    callable_body_sources: BTreeMap<QueryKey, Option<Arc<str>>>,
    last_known_good: BTreeMap<QueryKey, Option<Arc<SemanticProduct>>>,
    scheduler: Option<QueryScheduler>,
}

impl SemanticDbUndoJournal {
    fn new(db: &mut SemanticDb) -> Self {
        Self {
            revision: db.revision,
            revision_recomputed: std::mem::take(&mut db.revision_recomputed),
            revision_revalidated: std::mem::take(&mut db.revision_revalidated),
            revision_validation_transitions: std::mem::take(&mut db.revision_validation_transitions),
            product_changes: std::mem::take(&mut db.product_changes),
            pending_replacements: std::mem::take(&mut db.pending_replacements),
            dirty_current_undo: BTreeMap::new(),
            query_states: BTreeMap::new(),
            query_keys_by_module: BTreeMap::new(),
            products: BTreeMap::new(),
            callable_body_sources: BTreeMap::new(),
            last_known_good: BTreeMap::new(),
            scheduler: None,
        }
    }
}

impl Default for SemanticDb {
    fn default() -> Self {
        Self::new()
    }
}

impl SemanticDb {
    pub fn new() -> Self {
        Self {
            canonical: None,
            source_native_callable_bindings: BTreeMap::new(),
            workspace: WorkspaceId::from_raw(1),
            revision: SemanticRevision::from_raw(1),
            query_states: BTreeMap::new(),
            query_keys_by_module: BTreeMap::new(),
            products: BTreeMap::new(),
            callable_body_sources: BTreeMap::new(),
            last_known_good: BTreeMap::new(),
            index: DependencyIndex::new(),
            scheduler: QueryScheduler::new(),
            metrics: Arc::new(QueryMetrics::new()),
            revision_recomputed: BTreeSet::new(),
            revision_revalidated: BTreeSet::new(),
            revision_validation_transitions: 0,
            product_changes: Vec::new(),
            pending_replacements: BTreeMap::new(),
            dirty_current: BTreeSet::new(),
            transaction: None,
            query_recompute_started: BTreeMap::new(),
            incremental: None,
            execution_mode: crate::attribute_analysis::AttributeExecutionMode::Debug,
        }
    }

    pub fn with_workspace(workspace: WorkspaceId) -> Self {
        Self {
            workspace,
            canonical: None,
            source_native_callable_bindings: BTreeMap::new(),
            revision: SemanticRevision::from_raw(1),
            query_states: BTreeMap::new(),
            query_keys_by_module: BTreeMap::new(),
            products: BTreeMap::new(),
            callable_body_sources: BTreeMap::new(),
            last_known_good: BTreeMap::new(),
            index: DependencyIndex::new(),
            scheduler: QueryScheduler::new(),
            metrics: Arc::new(QueryMetrics::new()),
            revision_recomputed: BTreeSet::new(),
            revision_revalidated: BTreeSet::new(),
            revision_validation_transitions: 0,
            product_changes: Vec::new(),
            pending_replacements: BTreeMap::new(),
            dirty_current: BTreeSet::new(),
            transaction: None,
            query_recompute_started: BTreeMap::new(),
            incremental: None,
            execution_mode: crate::attribute_analysis::AttributeExecutionMode::Debug,
        }
    }

    pub fn execution_mode(&self) -> crate::attribute_analysis::AttributeExecutionMode {
        self.execution_mode
    }

    pub fn set_execution_mode(&mut self, mode: crate::attribute_analysis::AttributeExecutionMode) {
        self.execution_mode = mode;
    }

    /// Supplies the immutable native binding environment at session construction.
    /// This is catalog metadata, not a second declaration-contract producer.
    pub(crate) fn with_source_native_callable_bindings(mut self, signatures: &crate::signature::CallableSignatureTable) -> Self {
        self.source_native_callable_bindings = signatures
            .iter()
            .filter_map(|(callable, signature)| {
                if signature.implementation != telos_common::modifier::ImplementationKind::Native {
                    return None;
                }
                Some((
                    callable.clone(),
                    SourceNativeCallableBinding {
                        native_id: signature.native_id?,
                        effects: signature.effects,
                        raises: signature.raises,
                        flow: signature.flow,
                        lifecycle: signature.lifecycle,
                    },
                ))
            })
            .collect();
        self
    }

    pub(super) fn source_native_callable_binding(&self, callable: &CallableId) -> Option<SourceNativeCallableBinding> {
        self.source_native_callable_bindings.get(callable).copied()
    }

    /// Restores validated persisted rows into an ordinary mutable database.
    /// Seeding is neither query computation nor reuse in the next revision.
    pub(crate) fn from_prior_queries(workspace: WorkspaceId, queries: &crate::canonical_image::CanonicalSemanticQueryImage) -> Self {
        let mut db = Self::with_workspace(workspace);
        db.seed_prior_queries(queries);
        db
    }

    /// Seeds validated persisted rows into this mutable database while
    /// preserving any immutable external query authority already attached.
    /// Seeding is neither query computation nor reuse in the next revision.
    pub(crate) fn seed_prior_queries(&mut self, queries: &crate::canonical_image::CanonicalSemanticQueryImage) {
        self.revision = SemanticRevision::from_raw(0);
        for (key, entry) in queries.entries() {
            self.index_query_key(key);
            let immutable = self.canonical.as_ref();
            self.index
                .replace_dependencies_with_leaves(key.clone(), entry.dependencies.iter().cloned(), |dep| {
                    queries.entry(dep).is_none() && immutable.is_some_and(|image| image.dependency_fingerprint(dep).is_some())
                });
            self.query_states.insert(
                key.clone(),
                QueryState::Ready {
                    revision: self.revision,
                    validated_revision: self.revision,
                    input_fingerprint: entry.input_fingerprint,
                    product_fingerprint: entry.product_fingerprint,
                    value: entry.product.to_query_value(),
                },
            );
            self.products.insert(key.clone(), entry.product.clone());
            self.last_known_good.insert(key.clone(), entry.product.clone());
        }
    }

    /// Creates a local database over the immutable Universe image. This
    /// compatibility constructor preserves the existing API while routing all
    /// immutable reads through the generic authority layer.
    pub fn with_canonical_image(workspace: WorkspaceId, image: Arc<crate::canonical_image::CanonicalUniverseFormalImage>) -> Self {
        let mut db = Self::with_workspace(workspace);
        db.canonical = Some(crate::canonical_image::ImmutableSemanticQueryAuthority::from_universe(image));
        db
    }

    /// Creates a local database over a validated multi-artifact immutable query
    /// catalogue. No external query is copied into local state, journals, or
    /// scheduler queues.
    pub fn with_external_query_catalogue(workspace: WorkspaceId, catalogue: Arc<crate::canonical_image::ExternalSemanticQueryCatalogue>) -> Self {
        let mut db = Self::with_workspace(workspace);
        db.canonical = Some(crate::canonical_image::ImmutableSemanticQueryAuthority::from_external(catalogue));
        db
    }

    /// Legacy Universe-image accessor. External package catalogues deliberately
    /// return None; generic callers should use immutable_query_authority().
    pub fn canonical_image(&self) -> Option<&Arc<crate::canonical_image::CanonicalUniverseFormalImage>> {
        self.canonical.as_ref()?.as_universe()
    }

    pub fn immutable_query_authority(&self) -> Option<&crate::canonical_image::ImmutableSemanticQueryAuthority> {
        self.canonical.as_ref()
    }

    fn canonical_entry(&self, key: &QueryKey) -> Option<&crate::canonical_image::CanonicalQueryEntry> {
        self.canonical.as_ref()?.entry(key)
    }

    /// Whether this exact query root is owned by the immutable canonical image.
    ///
    /// Dependency-only evidence is deliberately excluded: only an admitted
    /// canonical query entry owns a reusable typed query product.
    pub(crate) fn is_canonical_query(&self, key: &QueryKey) -> bool {
        self.canonical_entry(key).is_some()
    }

    /// Direct input fingerprint recorded for an immutable canonical query root.
    pub(crate) fn canonical_query_input_fingerprint(&self, key: &QueryKey) -> Option<InputFingerprint> {
        self.canonical_entry(key).map(|entry| entry.input_fingerprint)
    }

    /// Product fingerprint recorded for an immutable canonical query root.
    pub(crate) fn canonical_query_product_fingerprint(&self, key: &QueryKey) -> Option<ProductFingerprint> {
        self.canonical_entry(key).map(|entry| entry.product_fingerprint)
    }

    /// Canonical dependencies are immutable leaves; local dependencies need
    /// current-revision validation even when their fingerprint did not change.
    pub fn is_current(&self, key: &QueryKey) -> bool {
        if let Some(state) = self.query_states.get(key) {
            return state.is_ready() && state.validated_revision() == Some(self.revision) && !self.dirty_current.contains(key);
        }
        self.canonical_entry(key).is_some()
    }

    /// Current dependency evidence from a local query or exact immutable image product.
    /// This does not make aggregate-only products reusable database queries.
    /// A noncurrent local row shadows immutable evidence of the same key.
    ///
    /// Architecture: `docs/spec/arch/semantic/queries/dependency-observation.md`.
    pub fn dependency_fingerprint(&self, key: &QueryKey) -> Option<ProductFingerprint> {
        if let Some(state) = self.query_states.get(key) {
            return (state.is_ready() && state.validated_revision() == Some(self.revision) && !self.dirty_current.contains(key))
                .then(|| state.product_fingerprint())
                .flatten();
        }
        self.canonical.as_ref()?.dependency_fingerprint(key)
    }

    /// Whether current-revision dependency evidence exists for this key.
    ///
    /// Unlike reusable query-root ownership, canonical dependency evidence may
    /// come from an aggregate-only image product such as a structural
    /// hierarchy edge. Such evidence is immutable and may be recorded as a
    /// leaf without creating local query state.
    pub(crate) fn is_dependency_current(&self, key: &QueryKey) -> bool {
        self.dependency_fingerprint(key).is_some()
    }

    /// A current-revision product may be retained but no longer authoritative.
    pub(crate) fn needs_current_revalidation(&self, key: &QueryKey) -> bool {
        self.dirty_current.contains(key)
    }

    fn dependency_matches(&self, edge: &DependencyEdge) -> bool {
        self.dependency_fingerprint(&edge.dependency) == Some(edge.observed_fingerprint)
    }

    /// Returns true if `key` has any recorded dependency edge whose current
    /// ready fingerprint differs from the fingerprint observed when `key` was
    /// last computed (for example, when a callee's `return_validation` updated
    /// later in the same revision).
    pub(crate) fn has_stale_dependency_edge(&self, key: &QueryKey) -> bool {
        self.index
            .dependencies_of(key)
            .is_some_and(|deps| deps.iter().any(|edge| !self.dependency_matches(edge)))
    }

    /// Returns true if `key` has any recorded dependency edge whose stored
    /// product fingerprint no longer matches the observed fingerprint, is
    /// missing/not-ready, or is marked `dirty_current`. Unlike
    /// `has_stale_dependency_edge`, this does not treat unvisited demand-driven
    /// dependencies from unchanged modules as stale merely because they have
    /// not yet been revalidated at the current revision.
    pub(crate) fn has_changed_or_dirty_dependency_edge(&self, key: &QueryKey) -> bool {
        self.index.dependencies_of(key).is_some_and(|deps| {
            deps.iter().any(|edge| {
                if self.dirty_current.contains(&edge.dependency) {
                    return true;
                }
                if let Some(state) = self.query_states.get(&edge.dependency) {
                    if !state.is_ready() {
                        return true;
                    }
                    state.product_fingerprint() != Some(edge.observed_fingerprint)
                } else {
                    self.canonical.as_ref().and_then(|canonical| canonical.dependency_fingerprint(&edge.dependency)) != Some(edge.observed_fingerprint)
                }
            })
        })
    }

    pub fn workspace(&self) -> WorkspaceId {
        self.workspace
    }

    pub fn revision(&self) -> SemanticRevision {
        self.revision
    }

    /// Starts a per-key undo journal for one semantic publication attempt.
    /// Saves revision accounting and journals local rows on first mutation.
    /// This is not a nested, durable or all-process transaction.
    pub(crate) fn begin_transaction(&mut self) {
        assert!(self.transaction.is_none(), "semantic database transactions cannot nest");
        self.index.begin_transaction();
        self.transaction = Some(SemanticDbUndoJournal::new(self));
    }

    /// Whether a publication transaction is still open (freeze must reject it).
    pub(crate) fn has_open_transaction(&self) -> bool {
        self.transaction.is_some()
    }

    /// Keeps the current database roots and discards their undo journal.
    pub(crate) fn commit_transaction(&mut self) {
        self.index.commit_transaction();
        self.transaction.take();
    }

    /// Restores the journaled regions to their pre-attempt values.
    /// Metrics, timing starts and persisted incremental evaluation state
    /// are not part of this undo journal.
    pub(crate) fn rollback_transaction(&mut self) {
        let Some(undo) = self.transaction.take() else {
            return;
        };
        self.index.rollback_transaction();
        for (key, old) in undo.query_states {
            match old {
                Some(state) => {
                    self.query_states.insert(key, state);
                }
                None => {
                    self.query_states.remove(&key);
                }
            }
        }
        for (module, old) in undo.query_keys_by_module {
            match old {
                Some(keys) => {
                    self.query_keys_by_module.insert(module, keys);
                }
                None => {
                    self.query_keys_by_module.remove(&module);
                }
            }
        }
        restore_query_products(&mut self.products, undo.products);
        for (key, source) in undo.callable_body_sources {
            match source {
                Some(source) => {
                    self.callable_body_sources.insert(key, source);
                }
                None => {
                    self.callable_body_sources.remove(&key);
                }
            }
        }
        restore_query_products(&mut self.last_known_good, undo.last_known_good);
        self.revision = undo.revision;
        self.revision_recomputed = undo.revision_recomputed;
        self.revision_revalidated = undo.revision_revalidated;
        self.revision_validation_transitions = undo.revision_validation_transitions;
        self.product_changes = undo.product_changes;
        self.pending_replacements = undo.pending_replacements;
        for (key, was_present) in undo.dirty_current_undo {
            if was_present {
                self.dirty_current.insert(key);
            } else {
                self.dirty_current.remove(&key);
            }
        }
        if let Some(scheduler) = undo.scheduler {
            self.scheduler = scheduler;
        }
    }

    fn insert_dirty_current(&mut self, key: QueryKey) {
        if self.dirty_current.insert(key.clone())
            && let Some(undo) = &mut self.transaction
        {
            undo.dirty_current_undo.entry(key).or_insert(false);
        }
    }

    fn remove_dirty_current(&mut self, key: &QueryKey) {
        if self.dirty_current.remove(key)
            && let Some(undo) = &mut self.transaction
        {
            undo.dirty_current_undo.entry(key.clone()).or_insert(true);
        }
    }

    fn clear_dirty_current(&mut self) {
        if let Some(undo) = &mut self.transaction {
            for key in std::mem::take(&mut self.dirty_current) {
                undo.dirty_current_undo.entry(key).or_insert(true);
            }
        } else {
            self.dirty_current.clear();
        }
    }

    fn remember_query_state(&mut self, key: &QueryKey) {
        if self.transaction.as_ref().is_none_or(|transaction| transaction.query_states.contains_key(key)) {
            return;
        }
        let old = self.query_states.get(key).cloned();
        self.transaction.as_mut().expect("transaction checked").query_states.insert(key.clone(), old);
        #[cfg(feature = "perf-observability")]
        record_semantic_db_counter(telos_observability::PerfCounter::SemanticDbUndoQueryStateEntries, 1);
    }

    fn remember_query_products(&mut self, key: &QueryKey) {
        // All replacement/retirement paths pass through this boundary.
        // Never let an old source attachment authenticate a new body.
        if matches!(key, QueryKey::CallableBody(_)) {
            let old = self.callable_body_sources.remove(key);
            if let Some(transaction) = self.transaction.as_mut() {
                transaction.callable_body_sources.entry(key.clone()).or_insert(old);
            }
        }
        if self.transaction.as_ref().is_none_or(|transaction| transaction.products.contains_key(key)) {
            return;
        }
        let old = self.products.get(key).cloned();
        self.transaction.as_mut().expect("transaction checked").products.insert(key.clone(), old);
        #[cfg(feature = "perf-observability")]
        record_semantic_db_counter(telos_observability::PerfCounter::SemanticDbUndoProductEntries, 1);
    }

    fn remember_last_known_good(&mut self, key: &QueryKey) {
        if self
            .transaction
            .as_ref()
            .is_none_or(|transaction| transaction.last_known_good.contains_key(key))
        {
            return;
        }
        let old = self.last_known_good.get(key).cloned();
        self.transaction.as_mut().expect("transaction checked").last_known_good.insert(key.clone(), old);
        #[cfg(feature = "perf-observability")]
        record_semantic_db_counter(telos_observability::PerfCounter::SemanticDbUndoLastKnownGoodEntries, 1);
    }

    fn remember_module_query_keys(&mut self, module: &ModuleId) {
        if self
            .transaction
            .as_ref()
            .is_none_or(|transaction| transaction.query_keys_by_module.contains_key(module))
        {
            return;
        }
        let old = self.query_keys_by_module.get(module).cloned();
        self.transaction
            .as_mut()
            .expect("transaction checked")
            .query_keys_by_module
            .insert(module.clone(), old);
        #[cfg(feature = "perf-observability")]
        record_semantic_db_counter(telos_observability::PerfCounter::SemanticDbUndoModuleKeyEntries, 1);
    }

    pub fn begin_revision(&mut self) -> SemanticRevision {
        self.revision = self.revision.next();
        self.revision_recomputed.clear();
        self.revision_revalidated.clear();
        self.revision_validation_transitions = 0;
        self.product_changes.clear();
        self.pending_replacements.clear();
        self.clear_dirty_current();
        self.revision
    }

    /// Query products computed or validated during the current revision.
    ///
    /// These event-local sets let publication metrics describe actual query
    /// work without rescanning every cached product at the end of an update.
    pub fn revision_recomputed_keys(&self) -> impl Iterator<Item = &QueryKey> {
        self.revision_recomputed.iter()
    }

    /// Whether a provider executed at least once in this revision, including
    /// replacement of another product already computed in the same revision.
    pub(crate) fn recomputed_this_revision(&self, key: &QueryKey) -> bool {
        self.revision_recomputed.contains(key)
    }

    /// Query products reused after dependency validation during the current revision.
    pub fn revision_revalidated_keys(&self) -> impl Iterator<Item = &QueryKey> {
        self.revision_revalidated.iter()
    }

    /// Number of successful currentness restorations by reuse this revision.
    /// Unlike the revalidated-key metrics set, repeated direct hits do not
    /// advance this cursor. It is a convergence signal, not a product change.
    pub(crate) fn revision_validation_transitions(&self) -> usize {
        self.revision_validation_transitions
    }

    /// Ordered semantic transitions, including a change back to an earlier
    /// fingerprint within one revision. Equal replacements emit no event.
    pub fn revision_product_changes(&self) -> &[ProductChange] {
        &self.product_changes
    }

    /// Direct clients of changed publications since a caller-owned cursor.
    /// Compare against the latest publication, not intermediate transitions
    /// that a client may already have consumed or that have since settled.
    /// This is a provider-candidate frontier; it never expands transitively.
    pub(crate) fn changed_direct_consumers_since(&self, cursor: &mut usize) -> BTreeSet<QueryKey> {
        let roots = self.product_changes[*cursor..].iter().map(|change| &change.key).collect::<BTreeSet<_>>();
        *cursor = self.product_changes.len();
        let mut consumers = BTreeSet::new();
        #[cfg(feature = "perf-observability")]
        let mut wake_span = {
            let perf = telos_observability::PerfContext::current_thread();
            perf.collects_details()
                .then(|| perf.span(telos_observability::PerfPhase::CallableBodyWakeRoots))
        };
        #[cfg(feature = "perf-observability")]
        let mut wake_counts = std::collections::BTreeMap::<crate::db::key::QueryKind, u64>::new();
        for root in roots {
            let current = self.ready_product_fingerprint(root);
            for dependent in self.index.dependents_of(root).into_iter().flatten() {
                if self
                    .index
                    .dependencies_of(dependent)
                    .is_some_and(|edges| edges.iter().any(|edge| &edge.dependency == root && Some(edge.observed_fingerprint) != current))
                {
                    #[cfg(feature = "perf-observability")]
                    if wake_span.is_some() && matches!(dependent, QueryKey::CallableBody(_)) {
                        *wake_counts.entry(root.kind()).or_default() += 1;
                    }
                    consumers.insert(dependent.clone());
                }
            }
        }
        #[cfg(feature = "perf-observability")]
        if let Some(mut span) = wake_span.take() {
            for (kind, count) in wake_counts {
                span.tag(kind.as_str(), count.to_string());
            }
            span.finish(telos_observability::PerfOutcome::Success);
        }
        consumers
    }

    /// Validation-only candidates revoked within the current revision.
    pub(crate) fn current_revalidation_candidates(&self) -> impl Iterator<Item = &QueryKey> {
        self.dirty_current.iter()
    }

    fn remember_pending_replacement(&mut self, key: &QueryKey) {
        if let Some(previous) = self.query_states.get(key).and_then(QueryState::product_fingerprint) {
            self.pending_replacements.entry(key.clone()).or_insert(previous);
        }
    }

    fn record_product_transition(&mut self, key: &QueryKey, current: Option<ProductFingerprint>) {
        let previous = self
            .pending_replacements
            .remove(key)
            .or_else(|| self.query_states.get(key).and_then(QueryState::product_fingerprint));
        if previous != current {
            self.product_changes.push(ProductChange {
                key: key.clone(),
                previous,
                current,
            });
            self.revoke_dependent_validation(key, current);
        }
    }

    /// Revokes validation, not computation, along the live reverse graph.
    /// A changed direct observation makes descendants provisional even before
    /// the intermediate provider has had an opportunity to evaluate. Stop at
    /// old-revision and already-dirty rows: neither can furnish new current
    /// evidence through the normal dependency recorder.
    fn revoke_dependent_validation(&mut self, root: &QueryKey, current: Option<ProductFingerprint>) {
        let mut work: Vec<QueryKey> = self
            .index
            .dependents_of(root)
            .into_iter()
            .flatten()
            .filter(|dependent| {
                self.index
                    .dependencies_of(dependent)
                    .is_some_and(|edges| edges.iter().any(|edge| &edge.dependency == root && Some(edge.observed_fingerprint) != current))
            })
            .cloned()
            .collect();
        while let Some(key) = work.pop() {
            if &key == root || !self.is_current(&key) {
                continue;
            }
            self.insert_dirty_current(key.clone());
            work.extend(self.index.dependents_of(&key).into_iter().flatten().cloned());
        }
    }

    pub fn index(&self) -> &DependencyIndex {
        &self.index
    }

    pub fn scheduler_mut(&mut self) -> &mut QueryScheduler {
        if let Some(undo) = &mut self.transaction
            && undo.scheduler.is_none()
        {
            #[cfg(feature = "perf-observability")]
            let scheduler = {
                use telos_observability::{PerfContext, PerfCounter, PerfOutcome, PerfPhase};
                let context = PerfContext::current_thread();
                let span = context.span(PerfPhase::SemanticDbSchedulerSnapshot);
                let scheduler = self.scheduler.clone();
                span.finish(PerfOutcome::Success);
                context.record_counter(PerfCounter::SemanticDbSchedulerSnapshotEntries, scheduler.len() as u64);
                scheduler
            };
            #[cfg(not(feature = "perf-observability"))]
            let scheduler = self.scheduler.clone();
            undo.scheduler = Some(scheduler);
        }
        &mut self.scheduler
    }

    pub fn metrics(&self) -> &QueryMetrics {
        &self.metrics
    }

    fn record_query_event(&self, key: &QueryKey, event: QueryLifecycleEvent, duration_ns: Option<u64>) {
        #[cfg(feature = "perf-observability")]
        {
            use telos_observability::{PerfAttribution, PerfContext, PerfQueryEvent, PerfScope};
            let context = PerfContext::current_thread();
            let context = if let Some(module) = query_key_module(key) {
                context.with_attribution(PerfAttribution::module(PerfScope::Workspace, format!("{module:?}")))
            } else {
                context.with_attribution(PerfAttribution::entity(PerfScope::Workspace, None, format!("{key:?}")))
            };
            let event = match event {
                QueryLifecycleEvent::Request => PerfQueryEvent::Request,
                QueryLifecycleEvent::DirectReuse => PerfQueryEvent::DirectReuse,
                QueryLifecycleEvent::RevalidatedReuse => PerfQueryEvent::RevalidatedReuse,
                QueryLifecycleEvent::Recomputed => PerfQueryEvent::Recomputed,
                QueryLifecycleEvent::Invalidated => PerfQueryEvent::Invalidated,
                QueryLifecycleEvent::Blocked => PerfQueryEvent::Blocked,
                QueryLifecycleEvent::Cancelled => PerfQueryEvent::Cancelled,
                QueryLifecycleEvent::BudgetExceeded => PerfQueryEvent::BudgetExceeded,
                QueryLifecycleEvent::Failed => PerfQueryEvent::Failed,
            };
            context.record_query_event(key.kind().as_str(), event, duration_ns);
        }
        #[cfg(not(feature = "perf-observability"))]
        let _ = (key, event, duration_ns);
    }

    /// Marks the beginning of query computation after reuse validation failed.
    pub(crate) fn record_query_recompute_start(&mut self, key: &QueryKey) {
        self.query_recompute_started.insert(key.clone(), Instant::now());
    }

    fn record_query_recompute_finish(&mut self, key: &QueryKey, event: QueryLifecycleEvent) {
        self.metrics.record_miss();
        let started = self.query_recompute_started.remove(key);
        let elapsed = started.map(|started| {
            let ns = u64::try_from(started.elapsed().as_nanos()).unwrap_or(u64::MAX);
            self.metrics.record_provider_invocation(key.kind(), ns);
            ns
        });
        #[cfg(feature = "perf-observability")]
        self.record_query_event(key, event, elapsed);
        #[cfg(not(feature = "perf-observability"))]
        let _ = (key, event, elapsed);
    }

    /// Local mutable state only; canonical readers never synthesize a Ready row.
    pub fn local_query_state(&self, key: &QueryKey) -> Option<&QueryState> {
        self.query_states.get(key)
    }

    /// Origin of a typed product. Local origin does not assert revision currentness.
    pub fn product_origin(&self, key: &QueryKey) -> Option<SemanticProductOrigin> {
        if self.query_states.contains_key(key) {
            return self.product(key).map(|_| SemanticProductOrigin::Workspace(self.workspace));
        }
        self.canonical_entry(key)
            .and_then(|_| self.canonical.as_ref()?.world_for_query(key).cloned().map(SemanticProductOrigin::Canonical))
    }

    pub fn query_state(&self, key: &QueryKey) -> Option<&QueryState> {
        self.query_states.get(key)
    }

    /// Returns all cached query identities in deterministic order.
    pub fn query_keys(&self) -> impl Iterator<Item = &QueryKey> {
        self.query_states.keys()
    }

    /// Returns cached query identities owned by one module.
    ///
    /// The index is maintained at query publication/state creation time so an
    /// incremental update can seed exact product worklists from changed module
    /// owners without scanning the entire database.
    pub fn query_keys_for_module(&self, module: &ModuleId) -> impl Iterator<Item = &QueryKey> {
        self.query_keys_by_module.get(module).into_iter().flat_map(|keys| keys.iter())
    }

    /// Returns the typed product published for a ready query.
    /// This does not check current-revision validation or dirty revocation;
    /// use `observe_product` when current typed authority is required.
    pub fn product(&self, key: &QueryKey) -> Option<&Arc<SemanticProduct>> {
        if let Some(state) = self.query_states.get(key) {
            return if state.is_ready() { self.products.get(key) } else { None };
        }
        let entry = self.canonical_entry(key)?;
        #[cfg(feature = "perf-observability")]
        record_semantic_db_counter(telos_observability::PerfCounter::CanonicalQueryImmutableHits, 1);
        Some(&entry.product)
    }

    /// Collects diagnostics from current workspace-owned semantic products.
    ///
    /// Query identity is retained so diagnostic retirement follows query
    /// retirement/replacement automatically. Immutable canonical products and
    /// aggregate `ModuleDiagnostics` rows are not projected through this
    /// workspace diagnostic index.
    pub fn current_query_diagnostics(&self) -> QueryDiagnosticIndex {
        let mut diagnostics = BTreeMap::new();
        for key in self.query_keys() {
            if matches!(key, QueryKey::ModuleDiagnostics(_)) || !self.is_current(key) {
                continue;
            }
            let Some(product) = self.product(key) else {
                continue;
            };
            let owned = product.owned_diagnostics();
            if !owned.is_empty() {
                diagnostics.insert(key.clone(), Arc::from(owned.to_vec().into_boxed_slice()));
            }
        }
        diagnostics
    }

    /// Captures current dependency evidence at the same semantic read boundary
    /// that will be used for later publication validation.
    /// The returned observation must be carried unchanged across the provider
    /// boundary; acquiring a new fingerprint at publication is a different read.
    pub fn observe_dependency(&self, key: &QueryKey) -> Result<SemanticObservation, ObservationError> {
        let Some(observed_fingerprint) = self.dependency_fingerprint(key) else {
            return Err(ObservationError::Unavailable { dependency: key.clone() });
        };
        Ok(SemanticObservation {
            dependency: key.clone(),
            observed_fingerprint,
        })
    }

    /// Returns a typed current product and the exact fingerprint observed with
    /// that read. Aggregate-only dependency evidence is intentionally rejected
    /// because callers requested a semantic product, not only a leaf fact.
    pub fn observe_product(&self, key: &QueryKey) -> Result<(Arc<SemanticProduct>, SemanticObservation), ObservationError> {
        let observation = self.observe_dependency(key)?;
        let Some(product) = self.product(key).cloned() else {
            return Err(ObservationError::ProductUnavailable { dependency: key.clone() });
        };
        Ok((product, observation))
    }

    /// Returns the last typed product that reached `Ready` for this key.
    ///
    /// This intentionally differs from [`Self::product`]: a failed or
    /// cancelled refresh must not replace a published good product, while
    /// current-generation query consumers still need an explicit way to ask
    /// for that last-known-good value.
    /// Historical local typed payload retained across ordinary invalidation
    /// and non-ready outcomes. Does not establish current authority or
    /// complete/diagnostic-free semantic analysis.
    pub fn last_known_good_product(&self, key: &QueryKey) -> Option<&Arc<SemanticProduct>> {
        self.last_known_good.get(key)
    }

    /// Low-level local state transition, not live observed publication.
    /// Does not validate supplied revision or observations, install a typed
    /// payload, or establish a new dependency frontier.
    pub fn set_state(&mut self, key: QueryKey, state: QueryState) {
        assert!(self.canonical_entry(&key).is_none(), "cannot mutate an immutable canonical query");
        let terminal_event = match &state {
            QueryState::Blocked { .. } => Some(QueryLifecycleEvent::Blocked),
            QueryState::Cancelled { .. } => Some(QueryLifecycleEvent::Cancelled),
            QueryState::BudgetExceeded { .. } => Some(QueryLifecycleEvent::BudgetExceeded),
            QueryState::Failed { .. } => Some(QueryLifecycleEvent::Failed),
            _ => None,
        };
        if let Some(event) = terminal_event {
            self.record_query_recompute_finish(&key, event);
        }
        self.remember_query_state(&key);
        self.remember_query_products(&key);
        self.index_query_key(&key);
        if matches!(&state, QueryState::Computing { .. }) {
            self.remember_pending_replacement(&key);
        } else {
            self.record_product_transition(&key, state.product_fingerprint());
        }
        if !state.is_ready() {
            self.products.remove(&key);
        }
        self.remove_dirty_current(&key);
        self.query_states.insert(key, state);
    }

    /// Returns the recorded product fingerprint for a query if it is in the `Ready` state.
    /// This may be retained but noncurrent; use `dependency_fingerprint` for
    /// current dependency authority.
    pub fn ready_product_fingerprint(&self, key: &QueryKey) -> Option<ProductFingerprint> {
        if let Some(state) = self.query_states.get(key) {
            return state.product_fingerprint();
        }
        self.canonical_entry(key).map(|entry| entry.product_fingerprint)
    }

    /// Checks whether a stored query product is eligible for reuse.
    ///
    /// Reuse requires an unchanged direct input plus dependency products that
    /// have already been validated in the current semantic revision. The
    /// dependency's computation revision is deliberately irrelevant: an older
    /// product remains reusable after current-revision validation if its semantic
    /// product fingerprint is unchanged.
    /// Evaluates the reason why a cached query cannot be reused.
    ///
    /// Returns `None` if the query is reusable.
    pub fn reuse_failure_reason(&self, key: &QueryKey, input_fingerprint: InputFingerprint) -> Option<InvalidationReason> {
        let Some(state) = self.query_states.get(key) else {
            if let Some(entry) = self.canonical_entry(key) {
                if entry.input_fingerprint != input_fingerprint {
                    return Some(InvalidationReason::InputChanged);
                }
                return None;
            }
            return Some(InvalidationReason::NoPrior);
        };
        let QueryState::Ready {
            input_fingerprint: stored_input_fp,
            ..
        } = state
        else {
            return Some(InvalidationReason::Incompatible);
        };
        if *stored_input_fp != input_fingerprint {
            return Some(InvalidationReason::InputChanged);
        }

        let deps = self.index.dependencies_of(key)?;
        for edge in deps {
            if !self.dependency_matches(edge) {
                return Some(InvalidationReason::DependencyChanged);
            }
        }
        None
    }

    /// Starts persisted red/green evaluation over the previous generation's
    /// evidence graph, replacing any revision already in progress.
    pub fn begin_incremental_revision(&mut self, previous: Arc<crate::incremental::IncrementalQueryGraphV1>) {
        self.incremental = Some(crate::incremental::IncrementalRevision::new(previous));
    }

    /// The persisted red/green revision in progress, if any.
    pub fn incremental_revision(&self) -> Option<&crate::incremental::IncrementalRevision> {
        self.incremental.as_ref()
    }

    /// Ends the persisted red/green revision, returning it for publication.
    pub fn take_incremental_revision(&mut self) -> Option<crate::incremental::IncrementalRevision> {
        self.incremental.take()
    }

    /// Decides from the previous generation's evidence graph whether `key`
    /// is still valid, without running its provider.
    ///
    /// Without a revision in progress, for a session-only family
    /// ([`crate::incremental::incremental_query_persistence`]), or for a key
    /// with no portable encoding, the result is `NeedsEvaluation(NoPrior)`.
    /// Dependencies are validated recursively; `oracle` supplies their current
    /// inputs and runs their providers only when they cannot be marked green.
    pub fn try_mark_green(
        &mut self,
        key: &QueryKey,
        current_input: QueryFingerprint,
        identity: &crate::metadata::stable_identity::StableIdentityContext<'_>,
        oracle: &mut dyn crate::incremental::GreenOracle,
    ) -> crate::incremental::GreenResult {
        let no_prior = crate::incremental::GreenResult::NeedsEvaluation(InvalidationReason::NoPrior);
        if !crate::incremental::incremental_query_persistence(key.kind()).persists_evidence() {
            return no_prior;
        }
        let (Some(revision), Some(stable)) = (self.incremental.as_mut(), crate::incremental::StableQueryKeyV1::from_query_key(key, identity)) else {
            return no_prior;
        };
        revision.try_mark_green(&stable, current_input, oracle)
    }

    /// Ready local query states with their recorded dependency edges, in key
    /// order. Canonical (immutable) queries are not included. This inventory
    /// is not restricted to current validation; consumers establish their
    /// own persistence and validation policy.
    pub fn ready_query_evidence(&self) -> impl Iterator<Item = (&QueryKey, InputFingerprint, ProductFingerprint, &[DependencyEdge])> + '_ {
        self.query_states.iter().filter_map(|(key, state)| match state {
            QueryState::Ready {
                input_fingerprint,
                product_fingerprint,
                ..
            } => Some((key, *input_fingerprint, *product_fingerprint, self.index.dependencies_of(key).unwrap_or(&[]))),
            _ => None,
        })
    }

    /// Checks if a query is reusable for the current revision.
    ///
    /// Reusable requires matching input fingerprint and all dependency edges
    /// have already been validated in the current semantic revision. The
    /// dependency's computation revision is deliberately irrelevant: an older
    /// product remains reusable after current-revision validation if its semantic
    /// product fingerprint is unchanged.
    pub fn is_reusable(&self, key: &QueryKey, input_fingerprint: InputFingerprint) -> bool {
        self.reuse_failure_reason(key, input_fingerprint).is_none()
    }

    /// Validates a cached query for the current revision and marks it reusable.
    ///
    /// This advances only the query's validation revision. The original
    /// computation revision and product fingerprint remain unchanged.
    pub fn validate_reuse(&mut self, key: &QueryKey, input_fingerprint: InputFingerprint) -> bool {
        self.record_query_event(key, QueryLifecycleEvent::Request, None);
        let was_current = self.is_current(key);
        if let Some(reason) = self.reuse_failure_reason(key, input_fingerprint) {
            self.metrics.record_invalidation_reason(reason);
            self.record_query_recompute_start(key);
            return false;
        }

        if !self.query_states.contains_key(key) {
            #[cfg(feature = "perf-observability")]
            record_semantic_db_counter(telos_observability::PerfCounter::CanonicalQueryImmutableHits, 1);
            return true;
        }
        self.remember_query_state(key);
        let current_revision = self.revision;
        let Some(QueryState::Ready { validated_revision, .. }) = self.query_states.get_mut(key) else {
            self.metrics.record_invalidation_reason(InvalidationReason::Incompatible);
            self.record_query_recompute_start(key);
            return false;
        };
        *validated_revision = current_revision;
        self.remove_dirty_current(key);
        self.revision_revalidated.insert(key.clone());
        if !was_current {
            self.revision_validation_transitions += 1;
        }
        self.record_query_event(
            key,
            if was_current {
                QueryLifecycleEvent::DirectReuse
            } else {
                QueryLifecycleEvent::RevalidatedReuse
            },
            None,
        );
        true
    }

    /// Marks a ready product current after its exact dependencies have already
    /// been revalidated by the caller and confirmed matching observed fingerprints.
    /// Direct input authority is the caller's responsibility: this entry
    /// point has no current-input argument, unlike `validate_reuse`.
    pub fn validate_ready(&mut self, key: &QueryKey) -> bool {
        self.record_query_event(key, QueryLifecycleEvent::Request, None);
        let was_current = self.is_current(key);
        if let Some(deps) = self.index.dependencies_of(key) {
            for edge in deps {
                if !self.dependency_matches(edge) {
                    self.metrics.record_invalidation_reason(InvalidationReason::DependencyChanged);
                    self.record_query_recompute_start(key);
                    return false;
                }
            }
        }
        if !self.query_states.contains_key(key) {
            if self.canonical_entry(key).is_some() {
                return true;
            }
            self.metrics.record_invalidation_reason(InvalidationReason::NoPrior);
            self.record_query_recompute_start(key);
            return false;
        }

        self.remember_query_state(key);
        let current_revision = self.revision;
        let Some(QueryState::Ready { validated_revision, .. }) = self.query_states.get_mut(key) else {
            self.metrics.record_invalidation_reason(InvalidationReason::Incompatible);
            self.record_query_recompute_start(key);
            return false;
        };
        *validated_revision = current_revision;
        self.remove_dirty_current(key);
        self.revision_revalidated.insert(key.clone());
        if !was_current {
            self.revision_validation_transitions += 1;
        }
        self.record_query_event(
            key,
            if was_current {
                QueryLifecycleEvent::DirectReuse
            } else {
                QueryLifecycleEvent::RevalidatedReuse
            },
            None,
        );
        true
    }

    /// Records one provider recomputation of `kind` taking `duration_ns`.
    pub fn record_provider_invocation(&self, kind: QueryKind, duration_ns: u64) {
        self.metrics.record_provider_invocation(kind, duration_ns);
    }

    /// Adds time spent before a reuse decision for `kind`.
    pub fn record_time_before_reuse(&self, kind: QueryKind, duration_ns: u64) {
        self.metrics.record_time_before_reuse(kind, duration_ns);
    }

    /// Records an edge to a dependency validated for the current revision.
    ///
    /// A stored `Ready` product from an older revision is insufficient until its
    /// own query has been revalidated. This prevents a dependent from observing
    /// stale transitive state merely because an old product fingerprint is still
    /// present in the cache.
    pub fn record_dependency(&self, recorder: &mut DependencyRecorder, dependency: QueryKey) -> Result<(), String> {
        let observation = self.observe_dependency(&dependency).map_err(|error| match error {
            ObservationError::Unavailable { dependency } => format!("query dependency {dependency:?} is not current"),
            ObservationError::ProductUnavailable { dependency } => {
                format!("query dependency {dependency:?} has no typed product")
            }
        })?;
        recorder.record_observation(observation);
        Ok(())
    }

    /// Installs supplied edges after normalization and target checks.
    /// This lower-level API does not validate observed fingerprints; live
    /// providers with captured evidence use the observed publication APIs.
    pub fn publish_ready(
        &mut self,
        key: QueryKey,
        revision: SemanticRevision,
        input_fingerprint: InputFingerprint,
        product_fingerprint: ProductFingerprint,
        value: QueryValue,
        dependencies: impl IntoIterator<Item = DependencyEdge>,
    ) -> Result<(), PublishError> {
        self.publish_ordered_ready(
            key,
            revision,
            input_fingerprint,
            product_fingerprint,
            value,
            dependency::normalize(dependencies.into_iter().collect()),
        )
    }

    fn publish_ordered_ready(
        &mut self,
        key: QueryKey,
        revision: SemanticRevision,
        input_fingerprint: InputFingerprint,
        product_fingerprint: ProductFingerprint,
        value: QueryValue,
        dependencies: Vec<DependencyEdge>,
    ) -> Result<(), PublishError> {
        if self.canonical_entry(&key).is_some() {
            return Err(PublishError::immutable(self.revision));
        }
        if revision != self.revision {
            return Err(PublishError::stale(self.revision, revision));
        }

        self.remember_query_state(&key);
        self.remember_query_products(&key);
        self.index_query_key(&key);
        let immutable = self.canonical.as_ref();
        let local_states = &self.query_states;
        self.index.install_ordered(key.clone(), dependencies, |dependency| {
            !local_states.contains_key(dependency) && immutable.is_some_and(|image| image.dependency_fingerprint(dependency).is_some())
        });
        self.record_product_transition(&key, Some(product_fingerprint));
        self.remove_dirty_current(&key);
        self.query_states.insert(
            key.clone(),
            QueryState::Ready {
                revision,
                validated_revision: revision,
                input_fingerprint,
                product_fingerprint,
                value,
            },
        );
        self.products.remove(&key);
        self.record_query_recompute_finish(&key, QueryLifecycleEvent::Recomputed);
        self.revision_recomputed.insert(key);
        Ok(())
    }

    /// Discards one query so it can be recomputed without eagerly deleting dependents.
    ///
    /// Incoming reverse-dependency edges are intentionally preserved. Dependents retain
    /// their previous ready products until they are queried, at which point generic
    /// dependency-fingerprint validation decides whether they can be revalidated or
    /// must recompute. This is the product-stability propagation primitive: if this
    /// query republishes the same product fingerprint, downstream queries can reuse
    /// their existing products even though this query was recomputed in a newer revision.
    ///
    /// The last-known-good product is also preserved for cancellation/failure fallback.
    /// Temporary removal is not a product transition; retained dependent
    /// validation flags may survive until replacement or edge validation.
    /// Callers must preserve the ordinary provider sequencing contract.
    pub fn discard_for_recompute(&mut self, key: &QueryKey) -> bool {
        if self.canonical_entry(key).is_some() {
            return false;
        }
        self.remember_query_state(key);
        self.remember_query_products(key);
        self.remember_pending_replacement(key);
        self.remove_dirty_current(key);
        let had_state = self.query_states.remove(key).is_some();
        let had_product = self.products.remove(key).is_some();
        self.index.remove_dependencies(key);
        if had_state || had_product {
            self.metrics.record_invalidation();
            self.record_query_event(key, QueryLifecycleEvent::Invalidated, None);
            true
        } else {
            false
        }
    }

    /// Validates a detached candidate's original observations against the
    /// receiving generation without publishing or mutating query state.
    ///
    /// This deliberately shares the live-publication validator: an explicitly
    /// current empty product is valid negative evidence, while missing or
    /// noncurrent authority yields a stale observation with `current: None`.
    #[allow(dead_code)]
    pub(crate) fn validate_observations_for_acquisition(
        &self,
        dependent: &QueryKey,
        observations: impl IntoIterator<Item = SemanticObservation>,
    ) -> Result<(), LivePublicationError> {
        self.checked_observation_edges(dependent, self.revision, observations).map(|_| ())
    }

    fn validate_publication_target(&self, key: &QueryKey, revision: SemanticRevision) -> Result<(), LivePublicationError> {
        if self.canonical_entry(key).is_some() {
            return Err(LivePublicationError::ImmutableCanonical { key: key.clone() });
        }
        if revision != self.revision {
            return Err(LivePublicationError::StaleRevision {
                expected: self.revision,
                actual: revision,
            });
        }

        Ok(())
    }

    /// Validates target, shape and then currentness without mutating the database.
    /// Exact duplicate reads are allowed; self-reads and conflicts are invalid
    /// before stale fingerprints are considered.
    fn checked_observation_edges(
        &self,
        key: &QueryKey,
        revision: SemanticRevision,
        observations: impl IntoIterator<Item = SemanticObservation>,
    ) -> Result<Vec<DependencyEdge>, LivePublicationError> {
        self.validate_publication_target(key, revision)?;
        let mut unique = BTreeMap::<QueryKey, ProductFingerprint>::new();
        for observation in observations {
            if observation.dependency == *key {
                return Err(LivePublicationError::InvalidObservation {
                    dependent: key.clone(),
                    message: "provider observed itself".into(),
                });
            }
            if let Some(previous) = unique.insert(observation.dependency.clone(), observation.observed_fingerprint)
                && previous != observation.observed_fingerprint
            {
                return Err(LivePublicationError::InvalidObservation {
                    dependent: key.clone(),
                    message: format!(
                        "conflicting observations for {:?}: {previous:?} and {:?}",
                        observation.dependency, observation.observed_fingerprint
                    ),
                });
            }
        }

        let mut edges = Vec::with_capacity(unique.len());
        for (dependency, observed_fingerprint) in unique {
            let current = self.dependency_fingerprint(&dependency);
            if current != Some(observed_fingerprint) {
                return Err(LivePublicationError::StaleObservation {
                    dependency,
                    observed: observed_fingerprint,
                    current,
                });
            }
            edges.push(DependencyEdge {
                dependent: key.clone(),
                dependency,
                observed_fingerprint,
            });
        }
        Ok(edges)
    }

    /// Publishes an open-world/live query state after validating the exact
    /// semantic observations consumed by its provider.
    pub fn publish_observed_ready(
        &mut self,
        key: QueryKey,
        revision: SemanticRevision,
        input_fingerprint: InputFingerprint,
        product_fingerprint: ProductFingerprint,
        value: QueryValue,
        observations: impl IntoIterator<Item = SemanticObservation>,
    ) -> Result<(), LivePublicationError> {
        let edges = self.checked_observation_edges(&key, revision, observations)?;
        self.publish_ready(key.clone(), revision, input_fingerprint, product_fingerprint, value, edges)
            .map_err(|error| {
                if error.is_immutable() {
                    LivePublicationError::ImmutableCanonical { key }
                } else {
                    LivePublicationError::StaleRevision {
                        expected: error.expected_revision(),
                        actual: error.actual_revision(),
                    }
                }
            })
    }

    /// Publishes a live blocked/suspended state together with the exact
    /// observations that can make the provider runnable again. Unlike
    /// `discard_for_recompute`, this retains an outgoing wake-up frontier even
    /// though no semantic product is currently publishable.
    pub(crate) fn publish_observed_blocked(
        &mut self,
        key: QueryKey,
        revision: SemanticRevision,
        reason: crate::types::outcome::BlockReason,
        observations: impl IntoIterator<Item = SemanticObservation>,
    ) -> Result<(), LivePublicationError> {
        let edges = self.checked_observation_edges(&key, revision, observations)?;
        self.remember_query_state(&key);
        self.remember_query_products(&key);
        self.index_query_key(&key);
        let immutable = self.canonical.as_ref();
        let local_states = &self.query_states;
        self.index.replace_dependencies_with_leaves(key.clone(), edges, |dependency| {
            !local_states.contains_key(dependency) && immutable.is_some_and(|image| image.dependency_fingerprint(dependency).is_some())
        });
        self.record_product_transition(&key, None);
        self.remove_dirty_current(&key);
        self.products.remove(&key);
        self.query_states.insert(key.clone(), QueryState::Blocked { revision, reason });
        self.record_query_recompute_finish(&key, QueryLifecycleEvent::Blocked);
        Ok(())
    }

    /// A recorder owns one dependent and sorts by dependency, then fingerprint.
    /// Check the whole shape before consulting live authority, just as the
    /// general validator does. A later conflict must win over a stale read.
    fn checked_recorded_edges(
        &self,
        recorder: DependencyRecorder,
        revision: SemanticRevision,
    ) -> Result<(QueryKey, Vec<DependencyEdge>), LivePublicationError> {
        let (key, edges) = recorder.finish_ordered();
        self.validate_publication_target(&key, revision)?;
        for (index, edge) in edges.iter().enumerate() {
            if edge.dependency == key {
                return Err(LivePublicationError::InvalidObservation {
                    dependent: key,
                    message: "provider observed itself".into(),
                });
            }
            if index > 0 && edges[index - 1].dependency == edge.dependency {
                return Err(LivePublicationError::InvalidObservation {
                    dependent: key,
                    message: format!(
                        "conflicting observations for {:?}: {:?} and {:?}",
                        edge.dependency,
                        edges[index - 1].observed_fingerprint,
                        edge.observed_fingerprint
                    ),
                });
            }
        }
        for edge in &edges {
            let current = self.dependency_fingerprint(&edge.dependency);
            if current != Some(edge.observed_fingerprint) {
                return Err(LivePublicationError::StaleObservation {
                    dependency: edge.dependency.clone(),
                    observed: edge.observed_fingerprint,
                    current,
                });
            }
        }
        Ok((key, edges))
    }

    fn publish_recorded_product_ready(
        &mut self,
        revision: SemanticRevision,
        input_fingerprint: InputFingerprint,
        product_fingerprint: ProductFingerprint,
        product: SemanticProduct,
        recorder: DependencyRecorder,
    ) -> Result<(), LivePublicationError> {
        let (key, edges) = self.checked_recorded_edges(recorder, revision)?;
        self.publish_validated_product(key, revision, input_fingerprint, product_fingerprint, product, edges)
    }

    /// Publishes a mutable live semantic product only if every supplied
    /// observation still names the exact current product fingerprint consumed
    /// by the provider. Validation is mutation-free.
    pub fn publish_observed_product_ready(
        &mut self,
        key: QueryKey,
        revision: SemanticRevision,
        input_fingerprint: InputFingerprint,
        product_fingerprint: ProductFingerprint,
        product: SemanticProduct,
        observations: impl IntoIterator<Item = SemanticObservation>,
    ) -> Result<(), LivePublicationError> {
        let edges = self.checked_observation_edges(&key, revision, observations)?;
        self.publish_validated_product(key, revision, input_fingerprint, product_fingerprint, product, edges)
    }

    fn publish_validated_product(
        &mut self,
        key: QueryKey,
        revision: SemanticRevision,
        input_fingerprint: InputFingerprint,
        product_fingerprint: ProductFingerprint,
        product: SemanticProduct,
        edges: Vec<DependencyEdge>,
    ) -> Result<(), LivePublicationError> {
        self.publish_ordered_product_ready(key.clone(), revision, input_fingerprint, product_fingerprint, product, edges)
            .map_err(|error| {
                if error.is_immutable() {
                    LivePublicationError::ImmutableCanonical { key }
                } else {
                    LivePublicationError::StaleRevision {
                        expected: error.expected_revision(),
                        actual: error.actual_revision(),
                    }
                }
            })
    }

    /// Publishes a typed product whose dependency closure has already been
    /// authenticated by an immutable artifact/bootstrap boundary.
    ///
    /// Live providers must use [`Self::publish_observed_product_ready`] or
    /// the equivalent recorded-observation path. This trusted entry point
    /// does not independently authenticate its supplied closure.
    pub fn publish_trusted_product_ready(
        &mut self,
        key: QueryKey,
        revision: SemanticRevision,
        input_fingerprint: InputFingerprint,
        product_fingerprint: ProductFingerprint,
        product: SemanticProduct,
        dependencies: impl IntoIterator<Item = DependencyEdge>,
    ) -> Result<(), PublishError> {
        self.publish_ordered_product_ready(
            key,
            revision,
            input_fingerprint,
            product_fingerprint,
            product,
            dependency::normalize(dependencies.into_iter().collect()),
        )
    }

    /// Installs Ready, typed payload and historical fallback as one exclusive
    /// mutable operation after the caller's evidence checks. The enclosing
    /// workspace transaction controls candidate commit.
    fn publish_ordered_product_ready(
        &mut self,
        key: QueryKey,
        revision: SemanticRevision,
        input_fingerprint: InputFingerprint,
        product_fingerprint: ProductFingerprint,
        product: SemanticProduct,
        dependencies: Vec<DependencyEdge>,
    ) -> Result<(), PublishError> {
        let query_value = product.to_query_value();
        let product = Arc::new(product);
        self.publish_ordered_ready(key.clone(), revision, input_fingerprint, product_fingerprint, query_value, dependencies)?;
        self.remember_last_known_good(&key);
        self.products.insert(key.clone(), product);
        if let Some(product) = self.products.get(&key) {
            self.last_known_good.insert(key, product.clone());
        }
        Ok(())
    }

    /// Reuse an effective signature's stored portable product fingerprint only
    /// when the exact signature value, diagnostics, input and dependency
    /// observations are current and still own the committed DB row.
    pub(crate) fn retained_callable_signature_product_fingerprint(
        &self,
        key: &QueryKey,
        input_fingerprint: InputFingerprint,
        signature: &crate::signature::CallableSemanticSignature,
        diagnostics: &[SemanticDiagnostic],
    ) -> Option<ProductFingerprint> {
        let QueryKey::CallableSignature(callable) = key else { return None };
        let contract_key = QueryKey::CallableDeclarationContract(callable.clone());
        if self.canonical_entry(key).is_some()
            || signature.callable != *callable
            || !self
                .index
                .dependencies_of(key)
                .is_some_and(|edges| edges.len() == 1 && edges[0].dependency == contract_key && self.dependency_matches(&edges[0]))
        {
            return None;
        }
        let QueryState::Ready {
            input_fingerprint: previous_input,
            product_fingerprint,
            ..
        } = self.query_states.get(key)?
        else {
            return None;
        };
        if *previous_input != input_fingerprint || !self.is_reusable(key, input_fingerprint) {
            return None;
        }
        let product = self.products.get(key)?;
        let previous = product.as_callable_signature()?;
        if previous.as_ref() != signature
            || !product
                .as_callable_signature_diagnostics()
                .is_some_and(|previous_diagnostics| previous_diagnostics.as_ref() == diagnostics)
            || !self.last_known_good.get(key).is_some_and(|good| Arc::ptr_eq(product, good))
        {
            return None;
        }
        Some(*product_fingerprint)
    }

    /// Refresh the effective signature's declaration-owned source projection
    /// without executing a new semantic computation. Only the canonical
    /// contract composition path may use this: the retained signature must
    /// observe exactly the current declaration contract, and every field
    /// except the explicit source spans must compare equal.
    pub(crate) fn refresh_callable_signature_provenance(
        &mut self,
        key: &QueryKey,
        current_input: InputFingerprint,
        product_fingerprint: ProductFingerprint,
        signature: Arc<crate::signature::CallableSemanticSignature>,
        diagnostics: Arc<[SemanticDiagnostic]>,
    ) -> bool {
        let QueryKey::CallableSignature(callable) = key else { return false };
        let contract_key = QueryKey::CallableDeclarationContract(callable.clone());
        if self.canonical_entry(key).is_some()
            || &signature.callable != callable
            || !self
                .index
                .dependencies_of(key)
                .is_some_and(|edges| edges.len() == 1 && edges[0].dependency == contract_key && self.dependency_matches(&edges[0]))
        {
            return false;
        }
        let Some(QueryState::Ready {
            input_fingerprint: previous_input,
            product_fingerprint: previous_product,
            ..
        }) = self.query_states.get(key)
        else {
            return false;
        };
        let previous_input = *previous_input;
        if *previous_product != product_fingerprint || !self.is_reusable(key, previous_input) {
            return false;
        }
        let Some(product) = self.products.get(key) else {
            return false;
        };
        let Some(previous) = product.as_callable_signature() else {
            return false;
        };
        let Some(contract) = self.product(&contract_key).and_then(|product| product.as_callable_declaration_contract()) else {
            return false;
        };
        if !contract.matches_effective_signature(&signature) || previous.parameters.len() != signature.parameters.len() {
            return false;
        }
        // Most baseline signatures survive an unrelated body edit verbatim.
        // Revalidate the row, but avoid journaling and replacing two identical
        // products. A provenance or diagnostic change still needs projection.
        if previous_input == current_input
            && previous == &signature
            && product.as_callable_signature_diagnostics() == Some(&diagnostics)
            && self.last_known_good.get(key).is_some_and(|good| Arc::ptr_eq(product, good))
        {
            return self.validate_reuse(key, current_input);
        }
        // Do not infer equivalence from a matching digest alone. This also
        // excludes changes to inferred return evidence and validation state.
        let mut projected = (**previous).clone();
        projected.source = signature.source.clone();
        for (parameter, current) in projected.parameters.iter_mut().zip(signature.parameters.iter()) {
            parameter.source = current.source.clone();
        }
        if projected != *signature {
            return false;
        }

        if !self.validate_reuse(key, previous_input) {
            return false;
        }
        self.remember_query_state(key);
        self.remember_query_products(key);
        self.remember_last_known_good(key);
        let product = Arc::new(SemanticProduct::CallableSignature(Arc::new(crate::db::product::CallableSignatureProduct::new(
            signature,
            diagnostics,
        ))));
        let Some(QueryState::Ready { input_fingerprint, value, .. }) = self.query_states.get_mut(key) else {
            unreachable!("validated signature must remain ready");
        };
        *input_fingerprint = current_input;
        *value = product.to_query_value();
        self.products.insert(key.clone(), product.clone());
        self.last_known_good.insert(key.clone(), product);
        true
    }

    /// Exact source slice retained by the ordinary source-backed provider.
    /// Imported or externally replaced bodies deliberately have no attachment.
    pub(crate) fn callable_body_source(&self, key: &QueryKey) -> Option<&str> {
        self.callable_body_sources.get(key).map(AsRef::as_ref)
    }

    pub(crate) fn remember_published_callable_body_source(&mut self, key: &QueryKey, source: &str) {
        debug_assert!(matches!(key, QueryKey::CallableBody(_)));
        debug_assert!(self.is_current(key));
        if let Some(transaction) = self.transaction.as_mut() {
            transaction
                .callable_body_sources
                .entry(key.clone())
                .or_insert_with(|| self.callable_body_sources.get(key).cloned());
        }
        self.callable_body_sources.insert(key.clone(), Arc::from(source));
    }

    /// Replace only the materialized source attachment of a validated local
    /// body. The provider has proved exact source correspondence and checked
    /// the newly materialized product fingerprint. Preserve computation
    /// revision, dependency edges and semantic change frontier.
    pub(crate) fn refresh_callable_body_provenance(
        &mut self,
        key: &QueryKey,
        previous_input: InputFingerprint,
        current_input: InputFingerprint,
        analysis: Arc<crate::checker::CallableAnalysis>,
        current_source: &str,
    ) -> bool {
        self.refresh_callable_body_provenance_from_source(key, previous_input, current_input, analysis, current_source, current_source)
    }

    /// The query provider has already established structural and token-site
    /// correspondence. Authenticate the actual retained bytes again before
    /// replacing the source attachment and preserve the same rollback rules.
    pub(crate) fn refresh_callable_body_provenance_from_source(
        &mut self,
        key: &QueryKey,
        previous_input: InputFingerprint,
        current_input: InputFingerprint,
        analysis: Arc<crate::checker::CallableAnalysis>,
        previous_source: &str,
        current_source: &str,
    ) -> bool {
        let QueryKey::CallableBody(callable) = key else { return false };
        if self.canonical_entry(key).is_some()
            || &analysis.callable != callable
            || self.callable_body_source(key) != Some(previous_source)
            || !matches!(self.query_states.get(key), Some(QueryState::Ready { input_fingerprint, product_fingerprint, .. })
                if *input_fingerprint == previous_input && *product_fingerprint == analysis.dependency_fingerprint)
            || self.products.get(key).and_then(|p| p.as_callable_body()).is_none()
            || !self.is_reusable(key, previous_input)
        {
            return false;
        }
        if !self.validate_reuse(key, previous_input) {
            return false;
        }
        self.remember_query_state(key);
        self.remember_query_products(key);
        self.remember_last_known_good(key);
        let product = Arc::new(SemanticProduct::CallableBody(analysis));
        let Some(QueryState::Ready { input_fingerprint, value, .. }) = self.query_states.get_mut(key) else {
            unreachable!("validated local body must remain ready");
        };
        *input_fingerprint = current_input;
        *value = product.to_query_value();
        self.products.insert(key.clone(), product.clone());
        self.last_known_good.insert(key.clone(), product);
        self.remember_published_callable_body_source(key, current_source);
        true
    }

    /// Specialized body replacement, not general live provider publication.
    /// Supplied edges and payload are caller-authorized; this does not check
    /// observations or create a missing Ready row. Changed product content
    /// zeros the retained input fingerprint to require normal recomputation.
    pub fn update_callable_body_product(
        &mut self,
        callable: &crate::identity::CallableId,
        analysis: Arc<crate::checker::CallableAnalysis>,
        dependencies: Vec<crate::db::DependencyEdge>,
    ) {
        let key = QueryKey::CallableBody(callable.clone());
        self.remember_query_state(&key);
        self.remember_query_products(&key);
        self.remember_last_known_good(&key);
        let canonical_image = self.canonical.clone();
        let local_states = &self.query_states;
        self.index.replace_dependencies_with_leaves(key.clone(), dependencies, |dependency| {
            !local_states.contains_key(dependency) && canonical_image.as_ref().is_some_and(|image| image.dependency_fingerprint(dependency).is_some())
        });
        let fp = analysis.dependency_fingerprint;
        if self.query_states.get(&key).is_some_and(QueryState::is_ready) {
            self.record_product_transition(&key, Some(fp));
        }
        let query_value = crate::db::product::SemanticProduct::CallableBody(analysis.clone()).to_query_value();
        let mut changed = true;
        if let Some(QueryState::Ready {
            input_fingerprint,
            product_fingerprint,
            value,
            ..
        }) = self.query_states.get_mut(&key)
        {
            changed = *product_fingerprint != fp;
            if changed {
                // The replacement was analyzed outside the query that owns this
                // input identity (without the module value environment), so
                // the stored input no longer describes the product. Force the
                // next query request to recompute rather than reuse it.
                *input_fingerprint = InputFingerprint::ZERO;
            }
            *product_fingerprint = fp;
            *value = query_value;
        }
        let product = Arc::new(SemanticProduct::CallableBody(analysis));
        self.products.insert(key.clone(), product.clone());
        self.last_known_good.insert(key.clone(), product);
        if changed {
            self.record_query_recompute_finish(&key, QueryLifecycleEvent::Recomputed);
            self.revision_recomputed.insert(key);
        }
    }

    /// Invalidates the live reverse closure of mutable seeds and removes its
    /// outgoing dependency rows. This is stronger than validation revocation.
    pub fn invalidate(&mut self, seeds: impl IntoIterator<Item = QueryKey>) -> BTreeSet<QueryKey> {
        let seeds = seeds.into_iter().filter(|key| self.canonical_entry(key).is_none());
        let closure = self.index.reverse_closure(seeds);
        for key in &closure {
            self.remember_query_state(key);
            self.remember_query_products(key);
            self.remember_pending_replacement(key);
            self.remove_dirty_current(key);
            self.query_states.remove(key);
            self.products.remove(key);
            self.index.remove_dependencies(key);
            self.metrics.record_invalidation();
            self.record_query_event(key, QueryLifecycleEvent::Invalidated, None);
        }
        closure
    }

    /// Invalidates only supplied query roots, preserving cached dependents until
    /// the refreshed root product proves whether their fingerprints changed.
    pub fn invalidate_roots(&mut self, roots: impl IntoIterator<Item = QueryKey>) -> BTreeSet<QueryKey> {
        let roots: BTreeSet<_> = roots.into_iter().filter(|key| self.canonical_entry(key).is_none()).collect();
        for key in &roots {
            self.remember_query_state(key);
            self.remember_query_products(key);
            self.remember_pending_replacement(key);
            self.remove_dirty_current(key);
            self.query_states.remove(key);
            self.products.remove(key);
            self.index.remove_dependencies(key);
            self.metrics.record_invalidation();
            self.record_query_event(key, QueryLifecycleEvent::Invalidated, None);
        }
        roots
    }

    /// Permanently removes one obsolete query identity and all of its cached state.
    ///
    /// Unlike ordinary invalidation, retirement also drops the last-known-good
    /// product so a later re-addition cannot reuse a prior incarnation.
    pub fn retire_query(&mut self, key: &QueryKey) -> usize {
        if self.canonical_entry(key).is_some() {
            return 0;
        }
        let dependents = self.index.reverse_closure([key.clone()]);
        let mut retired = 0;
        for dependent in dependents.iter().filter(|dependent| *dependent != key) {
            self.remember_query_state(dependent);
            self.remember_query_products(dependent);
            self.remember_pending_replacement(dependent);
            self.remove_dirty_current(dependent);
            retired += usize::from(self.query_states.remove(dependent).is_some());
            retired += usize::from(self.products.remove(dependent).is_some());
            self.index.remove_dependencies(dependent);
            self.metrics.record_invalidation();
            self.record_query_event(dependent, QueryLifecycleEvent::Invalidated, None);
        }
        self.remember_query_state(key);
        self.remember_query_products(key);
        self.remember_last_known_good(key);
        self.record_product_transition(key, None);
        self.remove_dirty_current(key);
        retired += usize::from(self.query_states.remove(key).is_some());
        retired += usize::from(self.products.remove(key).is_some());
        retired += usize::from(self.last_known_good.remove(key).is_some());
        if retired > 0 {
            self.record_query_event(key, QueryLifecycleEvent::Invalidated, None);
        }
        if let Some(module) = query_key_module(key) {
            self.remember_module_query_keys(module);
            if let Some(module_keys) = self.query_keys_by_module.get_mut(module) {
                module_keys.remove(key);
                if module_keys.is_empty() {
                    self.query_keys_by_module.remove(module);
                }
            }
        }
        self.index.remove_dependencies(key);
        self.index.purge_keys(&BTreeSet::from([key.clone()]));
        retired
    }

    /// Retires an aggregate root while retaining incoming observations from
    /// live consumers. The missing product is itself a semantic transition.
    /// This differs from retiring a deleted source identity and its closure.
    pub(crate) fn retire_aggregate_root(&mut self, key: &QueryKey) {
        if self.canonical_entry(key).is_some() {
            return;
        }
        self.remember_query_state(key);
        self.remember_query_products(key);
        self.remember_last_known_good(key);
        self.record_product_transition(key, None);
        self.remove_dirty_current(key);
        let removed = self.query_states.remove(key).is_some();
        self.products.remove(key);
        self.last_known_good.remove(key);
        if removed {
            self.record_query_event(key, QueryLifecycleEvent::Invalidated, None);
        }
        if let Some(module) = query_key_module(key) {
            self.remember_module_query_keys(module);
            if let Some(keys) = self.query_keys_by_module.get_mut(module) {
                keys.remove(key);
                if keys.is_empty() {
                    self.query_keys_by_module.remove(module);
                }
            }
        }
        // Remove outgoing edges only. Clients still need their observations
        // to discover the disappearance (or a later reappearance) of this root.
        self.index.remove_dependencies(key);
    }

    /// Permanently removes every cached query product owned by one obsolete module.
    ///
    /// This is intentionally separate from invalidation: cancellation and ordinary
    /// recomputation retain last-known-good products, while deleted/reidentified
    /// module identities must not survive in a long-lived workspace session.
    pub fn purge_module(&mut self, module: &ModuleId) -> usize {
        let keys: BTreeSet<QueryKey> = self
            .query_states
            .keys()
            .chain(self.products.keys())
            .chain(self.last_known_good.keys())
            .filter(|key| query_key_module(key) == Some(module))
            .cloned()
            .collect();

        let mut purged = 0;
        for key in &keys {
            self.remember_query_state(key);
            self.remember_query_products(key);
            self.remember_last_known_good(key);
            self.record_product_transition(key, None);
            self.remove_dirty_current(key);
            purged += usize::from(self.query_states.remove(key).is_some());
            purged += usize::from(self.products.remove(key).is_some());
            purged += usize::from(self.last_known_good.remove(key).is_some());
            self.record_query_event(key, QueryLifecycleEvent::Invalidated, None);
        }
        self.remember_module_query_keys(module);
        self.query_keys_by_module.remove(module);
        self.index.purge_keys(&keys);
        purged
    }

    fn index_query_key(&mut self, key: &QueryKey) {
        if let Some(module) = query_key_module(key) {
            self.remember_module_query_keys(module);
            self.query_keys_by_module.entry(module.clone()).or_default().insert(key.clone());
        }
    }
}

fn restore_query_products(current: &mut BTreeMap<QueryKey, Arc<SemanticProduct>>, undo: BTreeMap<QueryKey, Option<Arc<SemanticProduct>>>) {
    for (key, old) in undo {
        match old {
            Some(product) => {
                current.insert(key, product);
            }
            None => {
                current.remove(&key);
            }
        }
    }
}

pub(crate) fn query_key_module(key: &QueryKey) -> Option<&ModuleId> {
    match key {
        QueryKey::ParsedModule(module)
        | QueryKey::UnlinkedInterface(module)
        | QueryKey::ResolvedImports(module)
        | QueryKey::LinkedInterface(module)
        | QueryKey::SemanticComponent(module)
        | QueryKey::ConformanceCandidateCatalog(module)
        | QueryKey::SourceStructure(module)
        | QueryKey::AdvisoryModule(module)
        | QueryKey::ModuleDiagnostics(module)
        | QueryKey::ModuleMetadata(module)
        | QueryKey::ModuleStaticBindingCatalog(module)
        | QueryKey::ModuleStaticBindings(module)
        | QueryKey::ModuleBehaviorCatalog(module)
        | QueryKey::ModuleBehaviorRoute(module, _) => Some(module),
        QueryKey::DeclarationShell(declaration)
        | QueryKey::HierarchyEdge(declaration)
        | QueryKey::DeclarationSurface(declaration)
        | QueryKey::TraitHeader(declaration)
        | QueryKey::TraitSurface(declaration)
        | QueryKey::DataDeclaration(declaration)
        | QueryKey::EnumDeclaration(declaration)
        | QueryKey::EnumRequirements(declaration)
        | QueryKey::ConstructorInitialization(declaration)
        | QueryKey::AssociatedSurface(declaration)
        | QueryKey::StaticDefinition(declaration)
        | QueryKey::AttributePublication(declaration) => Some(&declaration.module),
        QueryKey::StaticConstant(constant) => Some(&constant.0.module),
        QueryKey::CheckedStaticBody(body) => Some(&body.0.module),
        QueryKey::AttributeArgument(argument) => Some(argument.module()),
        QueryKey::AssociatedStaticDomainDeclaration(domain) => Some(&domain.owner.module),
        QueryKey::StaticDomainCaseCatalog(domain) => Some(match domain {
            crate::identity::StaticDomainDeclarationId::Nominal(declaration) => &declaration.module,
            crate::identity::StaticDomainDeclarationId::Associated(declaration) => &declaration.owner.module,
        }),
        QueryKey::StaticCaseSignature(case) => Some(match &case.domain {
            crate::identity::StaticDomainDeclarationId::Nominal(declaration) => &declaration.module,
            crate::identity::StaticDomainDeclarationId::Associated(declaration) => &declaration.owner.module,
        }),
        QueryKey::TypeMemberDeclaration(member) => Some(&member.owner.module),
        QueryKey::ResolvedImport(site) => Some(&site.importer),
        QueryKey::LinkedName(module, _) | QueryKey::PublicExport(module, _) => Some(module),
        QueryKey::FieldSignature(field) => Some(&field.owner.module),
        QueryKey::CallableDefinition(callable)
        | QueryKey::CallableDeclarationContract(callable)
        | QueryKey::CallableSignature(callable)
        | QueryKey::CallableBody(callable)
        | QueryKey::CallableEffects(callable)
        | QueryKey::CallableControl(callable)
        | QueryKey::CallableTermination(callable)
        | QueryKey::CallableContracts(callable)
        | QueryKey::VerificationConditions(callable)
        | QueryKey::SourceFormalAttachment(callable)
        | QueryKey::AdvisoryCallable(callable) => Some(callable.module()),
        QueryKey::ConformanceDispatch(impl_id) => Some(&impl_id.source_impl.module),
        QueryKey::EffectiveWitnessRoute(route) => Some(&route.head.source_impl.module),
        QueryKey::GenericConformance(key) => Some(&key.trait_ref.declaration.module),
        QueryKey::DerivedDispatchCandidates(..) | QueryKey::ConformanceDiscovery(_) => None,
        QueryKey::TraitDispatchBucket(bucket) => match &bucket.target_family {
            crate::trait_dispatch::TraitDispatchTargetFamily::Declaration(decl) => Some(&decl.module),
            crate::trait_dispatch::TraitDispatchTargetFamily::ExactEnumCase(variant) => Some(&variant.owner.module),
        },
    }
}

#[cfg(test)]
mod transaction_tests {
    use super::{DependencyEdge, InputFingerprint, ProductFingerprint, QueryKey, SemanticDb, SemanticProduct};
    use crate::db::QueryState;
    use crate::identity::ModuleId;
    use std::collections::BTreeSet;
    use std::sync::Arc;

    fn empty_diagnostics() -> SemanticProduct {
        SemanticProduct::ModuleDiagnostics(Arc::from([]))
    }

    #[test]
    fn recorded_publication_preserves_validation_and_error_precedence() {
        let module = ModuleId::universe_root();
        let key = QueryKey::ModuleDiagnostics(module.clone());
        let a = QueryKey::PublicExport(module.clone(), "a".into());
        let b = QueryKey::PublicExport(module, "b".into());
        let mut db = SemanticDb::new();
        let revision = db.begin_revision();
        db.publish_ready(
            a.clone(),
            revision,
            InputFingerprint::ZERO,
            ProductFingerprint::new(1),
            super::QueryValue::from_bytes([]),
            [],
        )
        .unwrap();
        for reads in [
            vec![],
            vec![(&a, 1), (&a, 1)],
            vec![(&a, 2)],
            vec![(&a, 2), (&b, 4), (&b, 3)],
            vec![(&key, 1), (&a, 2)],
            vec![(&b, 3), (&a, 2)],
        ] {
            let mut recorder = super::DependencyRecorder::new(key.clone());
            for (dependency, fp) in reads {
                recorder.record(dependency.clone(), ProductFingerprint::new(fp));
            }
            let observations = recorder.clone().finish().into_iter().map(|edge| super::SemanticObservation {
                dependency: edge.dependency,
                observed_fingerprint: edge.observed_fingerprint,
            });
            let expected = db.checked_observation_edges(&key, revision, observations);
            assert_eq!(db.checked_recorded_edges(recorder, revision).map(|(_, edges)| edges), expected);
        }
    }

    #[test]
    fn observed_publication_rejection_preserves_retained_state_and_edges() {
        use super::{LivePublicationError, SemanticObservation};
        let module = ModuleId::universe_root();
        let producer = QueryKey::PublicExport(module.clone(), "producer".into());
        let dependent = QueryKey::ModuleDiagnostics(module);
        let mut db = SemanticDb::new();
        let revision = db.begin_revision();
        let input = InputFingerprint::new(1);
        let first = ProductFingerprint::new(11);
        let second = ProductFingerprint::new(22);
        let retained_fp = ProductFingerprint::new(33);
        db.publish_ready(producer.clone(), revision, input, first, super::QueryValue::from_bytes([]), [])
            .unwrap();
        let captured = db.observe_dependency(&producer).unwrap();
        db.publish_observed_product_ready(
            dependent.clone(),
            revision,
            input,
            retained_fp,
            empty_diagnostics(),
            [captured.clone(), captured.clone()],
        )
        .unwrap();
        let retained = db.product(&dependent).unwrap().clone();
        let edges = db.index().dependencies_of(&dependent).unwrap().to_vec();
        assert_eq!(edges.len(), 1);
        let conflict = SemanticObservation {
            dependency: producer.clone(),
            observed_fingerprint: second,
        };
        assert!(matches!(
            db.publish_observed_product_ready(dependent.clone(), revision, input, second, empty_diagnostics(), [captured.clone(), conflict]),
            Err(LivePublicationError::InvalidObservation { .. })
        ));
        assert!(db.is_current(&dependent));
        assert!(Arc::ptr_eq(db.product(&dependent).unwrap(), &retained));
        assert_eq!(db.index().dependencies_of(&dependent), Some(edges.as_slice()));

        db.publish_ready(producer.clone(), revision, input, second, super::QueryValue::from_bytes([]), [])
            .unwrap();
        assert!(matches!(
            db.publish_observed_product_ready(
                dependent.clone(), revision, input, second, empty_diagnostics(), [captured]
            ),
            Err(LivePublicationError::StaleObservation { dependency, observed, current: Some(actual) })
                if dependency == producer && observed == first && actual == second
        ));
        assert!(!db.is_current(&dependent));
        assert_eq!(db.ready_product_fingerprint(&dependent), Some(retained_fp));
        assert!(Arc::ptr_eq(db.product(&dependent).unwrap(), &retained));
        assert!(Arc::ptr_eq(db.last_known_good_product(&dependent).unwrap(), &retained));
        assert_eq!(db.index().dependencies_of(&dependent), Some(edges.as_slice()));
        assert!(db.index().dependents_of(&producer).unwrap().contains(&dependent));
    }

    #[test]
    fn typed_absence_is_not_missing_or_fingerprint_only_authority() {
        use super::{ObservationError, QueryValue};
        use crate::db::product::{PublicExportFact, PublicExportProduct};
        let module = ModuleId::universe_root();
        let selector = telos_common::selector::Selector::getter("absent").unwrap();
        let key = QueryKey::PublicExport(module.clone(), selector.encode());
        let mut db = SemanticDb::new();
        let revision = db.begin_revision();
        let input = InputFingerprint::new(1);
        let fingerprint = ProductFingerprint::new(11);
        assert!(matches!(db.observe_dependency(&key), Err(ObservationError::Unavailable { .. })));
        db.publish_ready(key.clone(), revision, input, fingerprint, QueryValue::from_bytes([]), [])
            .unwrap();
        assert_eq!(db.observe_dependency(&key).unwrap().observed_fingerprint, fingerprint);
        assert!(matches!(db.observe_product(&key), Err(ObservationError::ProductUnavailable { .. })));
        db.publish_observed_product_ready(
            key.clone(),
            revision,
            input,
            fingerprint,
            SemanticProduct::PublicExport(Arc::new(PublicExportProduct {
                module,
                selector,
                fact: PublicExportFact::Absent,
            })),
            [],
        )
        .unwrap();
        let (product, observation) = db.observe_product(&key).unwrap();
        assert!(matches!(product.as_ref(), SemanticProduct::PublicExport(row) if row.fact == PublicExportFact::Absent));
        assert_eq!(observation.observed_fingerprint, fingerprint);
        db.begin_revision();
        assert!(db.product(&key).is_some(), "retained product is not necessarily current");
        assert!(matches!(db.observe_product(&key), Err(ObservationError::Unavailable { .. })));
    }

    #[test]
    fn product_owned_diagnostics_retire_with_their_query() {
        use crate::diagnostic::{DiagnosticCode, SemanticDiagnostic};
        use crate::identity::DeclarationId;
        use crate::traits::TraitSurface;
        use telos_common::range::SourceRange;

        let module = ModuleId::universe_root();
        let declaration = DeclarationId::new(module.clone(), "DiagnosticOwner".into());
        let key = QueryKey::TraitSurface(declaration.clone());
        let diagnostic = SemanticDiagnostic::error_in(module, DiagnosticCode::TraitMemberConflict, "owned diagnostic", SourceRange::new(0, 1));
        let mut surface = TraitSurface::new(declaration, None);
        surface.diagnostics = vec![diagnostic.clone()].into_boxed_slice();

        let mut db = SemanticDb::new();
        let revision = db.begin_revision();
        db.publish_trusted_product_ready(
            key.clone(),
            revision,
            InputFingerprint::new(1),
            ProductFingerprint::new(11),
            SemanticProduct::TraitSurface(Arc::new(surface)),
            [],
        )
        .expect("trait surface publishes");

        let diagnostics = db.current_query_diagnostics();
        assert_eq!(diagnostics.get(&key).map(|items| items.as_ref()), Some(&[diagnostic][..]));

        db.retire_query(&key);
        assert!(
            !db.current_query_diagnostics().contains_key(&key),
            "retiring the owner product must retire its diagnostics without a separate cleanup pass"
        );
    }

    #[test]
    fn observed_blocked_state_retains_wakeup_dependencies() {
        use crate::db::state::QueryValue;
        use crate::types::outcome::BlockReason;

        let module = ModuleId::universe_root();
        let dependency = QueryKey::PublicExport(module.clone(), "proof-authority".to_owned());
        let suspended = QueryKey::PublicExport(module, "suspended-proof".to_owned());
        let mut db = SemanticDb::new();
        let revision = db.begin_revision();

        db.publish_ready(
            dependency.clone(),
            revision,
            InputFingerprint::new(1),
            ProductFingerprint::new(11),
            QueryValue::from_bytes([]),
            [],
        )
        .expect("authority publishes");
        let observation = db.observe_dependency(&dependency).expect("current authority observation");
        db.publish_observed_blocked(suspended.clone(), revision, BlockReason::RecursiveFixpoint, [observation])
            .expect("suspended query publishes observations");

        assert!(matches!(
            db.query_state(&suspended),
            Some(QueryState::Blocked {
                reason: BlockReason::RecursiveFixpoint,
                ..
            })
        ));
        let edges = db.index().dependencies_of(&suspended).expect("suspension dependency frontier");
        assert_eq!(edges.len(), 1);
        assert_eq!(edges[0].dependency, dependency);
        assert_eq!(edges[0].observed_fingerprint, ProductFingerprint::new(11));

        let mut cursor = db.revision_product_changes().len();
        db.publish_ready(
            dependency,
            revision,
            InputFingerprint::new(1),
            ProductFingerprint::new(12),
            QueryValue::from_bytes([]),
            [],
        )
        .expect("authority transition publishes");

        assert_eq!(
            db.changed_direct_consumers_since(&mut cursor),
            BTreeSet::from([suspended]),
            "an observed authority transition must wake the suspended provider"
        );
    }

    #[test]
    fn rollback_restores_query_products_dependencies_indexes_revision_and_scheduler() {
        let module = ModuleId::universe_root();
        let key = QueryKey::ModuleDiagnostics(module.clone());
        let dependent = QueryKey::PublicExport(module.clone(), "existing".to_owned());
        let added = QueryKey::PublicExport(module.clone(), "transient".to_owned());
        let mut db = SemanticDb::new();
        let published_revision = db.begin_revision();

        db.publish_trusted_product_ready(
            key.clone(),
            published_revision,
            InputFingerprint::new(1),
            ProductFingerprint::new(11),
            empty_diagnostics(),
            [],
        )
        .expect("initial product publishes");
        db.publish_trusted_product_ready(
            dependent.clone(),
            published_revision,
            InputFingerprint::new(2),
            ProductFingerprint::new(22),
            empty_diagnostics(),
            [DependencyEdge {
                dependent: dependent.clone(),
                dependency: key.clone(),
                observed_fingerprint: ProductFingerprint::new(11),
            }],
        )
        .expect("dependent product publishes");
        db.scheduler_mut().enqueue(key.clone());

        let original_revision = db.revision();
        let original_recomputed = db.revision_recomputed_keys().cloned().collect::<BTreeSet<_>>();
        let original_revalidated = db.revision_revalidated_keys().cloned().collect::<BTreeSet<_>>();
        let original_module_keys = db.query_keys_for_module(&module).cloned().collect::<BTreeSet<_>>();
        let original_key_state = db.query_state(&key).cloned().expect("root state exists");
        let original_dependent_state = db.query_state(&dependent).cloned().expect("dependent state exists");
        let original_product = db.product(&key).expect("root product exists").clone();
        let original_last_known_good = db.last_known_good_product(&key).expect("last good exists").clone();
        let original_dependent_edges = db.index().dependencies_of(&dependent).expect("dependency edges exist").to_vec();
        let original_invalidations = db.metrics().invalidations.load(std::sync::atomic::Ordering::Relaxed);

        db.begin_transaction();
        db.begin_revision();
        db.retire_query(&key);
        db.publish_trusted_product_ready(
            added.clone(),
            db.revision(),
            InputFingerprint::new(3),
            ProductFingerprint::new(33),
            empty_diagnostics(),
            [],
        )
        .expect("candidate product publishes");
        db.scheduler_mut().clear();
        db.scheduler_mut().enqueue(added.clone());
        db.purge_module(&module);

        db.rollback_transaction();

        assert_eq!(db.revision(), original_revision);
        assert_eq!(db.query_state(&key), Some(&original_key_state));
        assert_eq!(db.query_state(&dependent), Some(&original_dependent_state));
        assert!(Arc::ptr_eq(db.product(&key).expect("root product restored"), &original_product));
        assert!(Arc::ptr_eq(
            db.last_known_good_product(&key).expect("last good product restored"),
            &original_last_known_good
        ));
        assert_eq!(db.index().dependencies_of(&dependent), Some(original_dependent_edges.as_slice()));
        assert!(db.index().dependents_of(&key).is_some_and(|keys| keys.contains(&dependent)));
        assert_eq!(db.query_keys_for_module(&module).cloned().collect::<BTreeSet<_>>(), original_module_keys);
        assert_eq!(db.revision_recomputed_keys().cloned().collect::<BTreeSet<_>>(), original_recomputed);
        assert_eq!(db.revision_revalidated_keys().cloned().collect::<BTreeSet<_>>(), original_revalidated);
        assert!(db.query_state(&added).is_none());
        assert_eq!(db.scheduler_mut().len(), 1);
        assert_eq!(db.scheduler_mut().pop_next(), Some(key));
        assert!(db.metrics().invalidations.load(std::sync::atomic::Ordering::Relaxed) > original_invalidations);
    }

    #[test]
    fn publication_changes_distinguish_equal_replacements_and_same_revision_transitions() {
        let key = QueryKey::ModuleDiagnostics(ModuleId::universe_root());
        let mut db = SemanticDb::new();
        let revision = db.begin_revision();
        let publish = |db: &mut SemanticDb, fingerprint| {
            db.publish_trusted_product_ready(key.clone(), db.revision(), InputFingerprint::new(1), fingerprint, empty_diagnostics(), [])
                .unwrap();
        };
        let a = ProductFingerprint::new(11);
        let b = ProductFingerprint::new(22);
        publish(&mut db, a);
        db.begin_transaction();
        db.begin_revision();
        db.discard_for_recompute(&key);
        publish(&mut db, a);
        assert!(db.revision_product_changes().is_empty());
        assert!(db.revision_recomputed_keys().any(|changed| changed == &key));
        publish(&mut db, b);
        db.discard_for_recompute(&key);
        publish(&mut db, a);
        assert_eq!(
            db.revision_product_changes(),
            &[
                super::ProductChange {
                    key: key.clone(),
                    previous: Some(a),
                    current: Some(b)
                },
                super::ProductChange {
                    key: key.clone(),
                    previous: Some(b),
                    current: Some(a)
                },
            ]
        );
        db.retire_query(&key);
        assert_eq!(db.revision_product_changes().last().unwrap().current, None);
        db.rollback_transaction();
        assert_eq!(db.revision(), revision);
        assert_eq!(db.ready_product_fingerprint(&key), Some(a));
        assert_eq!(
            db.revision_product_changes(),
            &[super::ProductChange {
                key,
                previous: None,
                current: Some(a)
            }]
        );
    }

    #[test]
    fn same_revision_changes_revoke_transitive_validation_without_eviction() {
        let module = ModuleId::universe_root();
        let root = QueryKey::PublicExport(module.clone(), "root".to_owned());
        let middle = QueryKey::PublicExport(module.clone(), "middle".to_owned());
        let leaf = QueryKey::PublicExport(module, "leaf".to_owned());
        let mut db = SemanticDb::new();
        let revision = db.begin_revision();
        let input = InputFingerprint::new(1);
        let a = ProductFingerprint::new(11);
        let b = ProductFingerprint::new(22);
        let m = ProductFingerprint::new(33);
        let l = ProductFingerprint::new(44);
        let edge = |dependent: &QueryKey, dependency: &QueryKey, observed_fingerprint| DependencyEdge {
            dependent: dependent.clone(),
            dependency: dependency.clone(),
            observed_fingerprint,
        };
        db.publish_trusted_product_ready(root.clone(), revision, input, a, empty_diagnostics(), [])
            .unwrap();
        db.publish_trusted_product_ready(middle.clone(), revision, input, m, empty_diagnostics(), [edge(&middle, &root, a)])
            .unwrap();
        db.publish_trusted_product_ready(leaf.clone(), revision, input, l, empty_diagnostics(), [edge(&leaf, &middle, m)])
            .unwrap();
        let retained_leaf = db.product(&leaf).unwrap().clone();

        db.discard_for_recompute(&root);
        db.publish_trusted_product_ready(root.clone(), revision, input, a, empty_diagnostics(), [])
            .unwrap();
        assert!(db.is_current(&middle));
        assert!(db.is_current(&leaf));

        db.begin_transaction();
        let mut cursor = db.revision_product_changes().len();
        db.publish_trusted_product_ready(root.clone(), revision, input, b, empty_diagnostics(), [])
            .unwrap();
        assert_eq!(db.changed_direct_consumers_since(&mut cursor), BTreeSet::from([middle.clone()]));
        assert!(db.current_revalidation_candidates().any(|key| key == &leaf));
        assert!(db.changed_direct_consumers_since(&mut cursor).is_empty());
        assert!(!db.is_current(&middle));
        assert!(!db.is_current(&leaf));
        assert_eq!(db.ready_product_fingerprint(&middle), Some(m));
        assert_eq!(db.ready_product_fingerprint(&leaf), Some(l));
        assert_eq!(db.dependency_fingerprint(&middle), None);
        assert_eq!(db.dependency_fingerprint(&leaf), None);
        let mut recorder = super::DependencyRecorder::new(root.clone());
        assert!(db.record_dependency(&mut recorder, leaf.clone()).is_err());
        assert!(!db.validate_ready(&middle));
        assert!(!db.validate_ready(&leaf));

        db.publish_trusted_product_ready(middle.clone(), revision, input, m, empty_diagnostics(), [edge(&middle, &root, b)])
            .unwrap();
        assert!(db.is_current(&middle));
        assert!(
            db.changed_direct_consumers_since(&mut cursor).is_empty(),
            "stable intermediate must not schedule its consumers for execution"
        );
        assert!(db.validate_ready(&leaf));
        assert!(Arc::ptr_eq(db.product(&leaf).unwrap(), &retained_leaf));
        assert_eq!(db.query_state(&leaf).and_then(QueryState::revision), Some(revision));
        assert!(!db.revision_recomputed_keys().any(|key| key == &leaf));

        db.rollback_transaction();
        assert!(db.is_current(&middle));
        assert!(db.is_current(&leaf));
        assert_eq!(db.dependency_fingerprint(&root), Some(a));
        assert_eq!(db.index().dependencies_of(&middle).unwrap()[0].observed_fingerprint, a);
    }

    #[test]
    fn detached_observation_validation_distinguishes_current_stale_and_unavailable_authority() {
        use crate::db::SemanticObservation;
        use crate::db::state::{LivePublicationError, QueryValue};

        let module = ModuleId::universe_root();
        let authority = QueryKey::PublicExport(module.clone(), "frontier-authority".to_owned());
        let missing = QueryKey::PublicExport(module.clone(), "frontier-missing".to_owned());
        let dependent = QueryKey::PublicExport(module, "detached-body".to_owned());
        let mut db = SemanticDb::new();
        let revision = db.begin_revision();
        let input = InputFingerprint::new(1);
        let current = ProductFingerprint::new(11);
        let stale = ProductFingerprint::new(12);

        // An explicitly published empty product is authoritative negative
        // evidence; absence of a product is not.
        db.publish_ready(authority.clone(), revision, input, current, QueryValue::from_bytes([]), [])
            .expect("empty authority publishes");

        db.validate_observations_for_acquisition(
            &dependent,
            [SemanticObservation {
                dependency: authority.clone(),
                observed_fingerprint: current,
            }],
        )
        .expect("exact current observation validates");

        assert!(matches!(
            db.validate_observations_for_acquisition(
                &dependent,
                [SemanticObservation {
                    dependency: authority.clone(),
                    observed_fingerprint: stale,
                }],
            ),
            Err(LivePublicationError::StaleObservation {
                dependency,
                observed,
                current: Some(actual),
            }) if dependency == authority && observed == stale && actual == current
        ));

        assert!(matches!(
            db.validate_observations_for_acquisition(
                &dependent,
                [SemanticObservation {
                    dependency: missing.clone(),
                    observed_fingerprint: current,
                }],
            ),
            Err(LivePublicationError::StaleObservation {
                dependency,
                current: None,
                ..
            }) if dependency == missing
        ));

        db.begin_revision();
        assert!(matches!(
            db.validate_observations_for_acquisition(
                &dependent,
                [SemanticObservation {
                    dependency: authority.clone(),
                    observed_fingerprint: current,
                }],
            ),
            Err(LivePublicationError::StaleObservation {
                dependency,
                current: None,
                ..
            }) if dependency == authority
        ));
    }

    #[test]
    fn commit_keeps_candidate_database_roots() {
        let module = ModuleId::universe_root();
        let key = QueryKey::ModuleDiagnostics(module);
        let mut db = SemanticDb::new();
        db.begin_transaction();
        let revision = db.begin_revision();
        db.publish_trusted_product_ready(
            key.clone(),
            revision,
            InputFingerprint::new(1),
            ProductFingerprint::new(10),
            empty_diagnostics(),
            [],
        )
        .expect("candidate product publishes");

        db.commit_transaction();

        assert_eq!(db.revision(), revision);
        assert!(db.query_state(&key).is_some_and(QueryState::is_ready));
        assert!(db.product(&key).is_some());
    }
}
