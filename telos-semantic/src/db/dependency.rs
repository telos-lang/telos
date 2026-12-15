//! Dynamic query dependency recording and reverse invalidation indexing.
//!
//! Forward edges preserve the product fingerprints actually observed by a
//! provider; reverse rows identify live consumers, not the values they read.
//! Recording and indexing do not themselves validate current semantic authority.
//! Exact duplicates normalize away, but conflicting reads remain available to
//! the live publication validator.
//!
//! Architecture: `docs/spec/arch/semantic/queries/dependency-observation.md`.

use crate::db::key::{ProductFingerprint, QueryKey};
use std::collections::{BTreeMap, BTreeSet, VecDeque};

/// Exact dependency evidence captured when a semantic provider consumes a query.
///
/// An observation is independent of the eventual dependent query identity. It
/// can therefore be transported through checker/provider layers without
/// manufacturing a newer fingerprint at publication time.
/// A captured fingerprint must still be validated against current authority.
#[derive(Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct SemanticObservation {
    pub dependency: QueryKey,
    pub observed_fingerprint: ProductFingerprint,
}

/// Failure to observe current semantic authority.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum ObservationError {
    /// No current dependency fingerprint exists for the requested query.
    Unavailable { dependency: QueryKey },
    /// Current fingerprint evidence exists, but no typed product is published
    /// for consumers that requested the product itself.
    ProductUnavailable { dependency: QueryKey },
}

/// An observation qualified by the dependent query that consumed it.
/// The fingerprint is the captured product identity, not the latest value
/// retrieved when the edge is installed.
#[derive(Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct DependencyEdge {
    pub dependent: QueryKey,
    pub dependency: QueryKey,
    pub observed_fingerprint: ProductFingerprint,
}

/// Owner-bound accumulation of dependency evidence during a query.
/// Recording trusts the supplied observation; normalization and live
/// publication are separate steps.
#[derive(Clone, Debug)]
pub struct DependencyRecorder {
    dependent: QueryKey,
    edges: Vec<DependencyEdge>,
}

impl DependencyRecorder {
    pub fn new(dependent: QueryKey) -> Self {
        Self { dependent, edges: Vec::new() }
    }

    /// Appends the supplied fingerprint without consulting the database.
    pub fn record(&mut self, dependency: QueryKey, observed_fingerprint: ProductFingerprint) {
        self.record_observation(SemanticObservation {
            dependency,
            observed_fingerprint,
        });
    }

    /// Attaches this recorder's dependent to an existing observation.
    pub fn record_observation(&mut self, observation: SemanticObservation) {
        self.edges.push(DependencyEdge {
            dependent: self.dependent.clone(),
            dependency: observation.dependency,
            observed_fingerprint: observation.observed_fingerprint,
        });
    }

    pub(super) fn finish_ordered(self) -> (QueryKey, Vec<DependencyEdge>) {
        let key = self.dependent;
        (key, normalize(self.edges))
    }

    /// Returns ordered edges, deduplicating only identical observations.
    pub fn finish(self) -> Vec<DependencyEdge> {
        self.finish_ordered().1
    }
}

/// Sorts by full edge identity, preserving different fingerprints of one key.
pub(super) fn normalize(mut edges: Vec<DependencyEdge>) -> Vec<DependencyEdge> {
    // Preserve conflicting reads for the live publication validator.
    edges.sort_unstable();
    edges.dedup();
    edges
}

/// Two-way index of exact forward evidence and live reverse membership.
///
/// Immutable leaves may retain forward edges without reverse memberships.
/// The index does not authenticate observations or decide semantic currentness.
/// A transaction journals changed forward rows and reverse memberships.
#[derive(Clone, Debug, Default)]
pub struct DependencyIndex {
    forward: BTreeMap<QueryKey, Vec<DependencyEdge>>,
    reverse: BTreeMap<QueryKey, BTreeSet<QueryKey>>,
    transaction: Option<DependencyIndexUndo>,
}

/// First-write undo state for dependency changes within one transaction.
#[derive(Clone, Debug, Default)]
struct DependencyIndexUndo {
    forward: BTreeMap<QueryKey, Option<Vec<DependencyEdge>>>,
    reverse: BTreeMap<QueryKey, ReverseUndo>,
}

/// Original row existence and original values of individually touched memberships.
/// Avoids cloning a producer's entire reverse set on a single-consumer edit.
#[derive(Clone, Debug)]
struct ReverseUndo {
    existed: bool,
    memberships: BTreeMap<QueryKey, bool>,
}

impl DependencyIndex {
    pub fn new() -> Self {
        Self::default()
    }

    /// Starts an empty undo journal. Nested transactions are not supported.
    pub(crate) fn begin_transaction(&mut self) {
        assert!(self.transaction.is_none(), "dependency-index transactions cannot nest");
        self.transaction = Some(DependencyIndexUndo::default());
    }

    /// Discards the journal, retaining the installed dependency graph.
    pub(crate) fn commit_transaction(&mut self) {
        self.transaction.take();
    }

    /// Restores original rows and memberships, including absent versus empty rows.
    pub(crate) fn rollback_transaction(&mut self) {
        let Some(undo) = self.transaction.take() else {
            return;
        };
        for (key, old) in undo.forward {
            match old {
                Some(edges) => {
                    self.forward.insert(key, edges);
                }
                None => {
                    self.forward.remove(&key);
                }
            }
        }
        for (key, old) in undo.reverse {
            if !old.existed {
                self.reverse.remove(&key);
                continue;
            }
            let row = self.reverse.entry(key).or_default();
            for (dependent, present) in old.memberships {
                if present {
                    row.insert(dependent);
                } else {
                    row.remove(&dependent);
                }
            }
        }
    }

    fn remember_forward(&mut self, key: &QueryKey, old: Option<Vec<DependencyEdge>>) {
        let Some(transaction) = &mut self.transaction else {
            return;
        };
        if transaction.forward.contains_key(key) {
            return;
        }
        transaction.forward.insert(key.clone(), old);
        #[cfg(feature = "perf-observability")]
        {
            use telos_observability::{PerfContext, PerfCounter};
            let context = PerfContext::current_thread();
            context.record_counter(PerfCounter::SemanticDbUndoDependencyEntries, 1);
            context.record_counter(PerfCounter::SemanticDbUndoDependencyForwardEntries, 1);
        }
    }

    fn reverse_undo(&mut self, dependency: &QueryKey) -> Option<&mut ReverseUndo> {
        let transaction = self.transaction.as_mut()?;
        Some(transaction.reverse.entry(dependency.clone()).or_insert_with(|| {
            #[cfg(feature = "perf-observability")]
            {
                use telos_observability::{PerfContext, PerfCounter};
                let context = PerfContext::current_thread();
                context.record_counter(PerfCounter::SemanticDbUndoDependencyEntries, 1);
                context.record_counter(PerfCounter::SemanticDbUndoDependencyReverseEntries, 1);
            }
            ReverseUndo {
                existed: self.reverse.contains_key(dependency),
                memberships: BTreeMap::new(),
            }
        }))
    }

    /// Records only a changed membership's original state before updating it.
    fn set_membership(&mut self, dependency: &QueryKey, dependent: &QueryKey, present: bool) {
        let was_present = self.reverse.get(dependency).is_some_and(|row| row.contains(dependent));
        if was_present == present {
            return;
        }
        if let Some(undo) = self.reverse_undo(dependency) {
            undo.memberships.entry(dependent.clone()).or_insert(was_present);
        }
        if present {
            self.reverse.entry(dependency.clone()).or_default().insert(dependent.clone());
        } else if let Some(row) = self.reverse.get_mut(dependency) {
            row.remove(dependent);
        }
    }

    /// Replaces the dependent's forward evidence and reverse memberships.
    /// Supplied edges are normalized, not checked for live authority.
    pub fn replace_dependencies(&mut self, key: QueryKey, dependencies: impl IntoIterator<Item = DependencyEdge>) {
        self.replace_dependencies_with_leaves(key, dependencies, |_| false);
    }

    /// Retains forward observations of immutable roots without reverse edges.
    pub(crate) fn replace_dependencies_with_leaves(
        &mut self,
        key: QueryKey,
        dependencies: impl IntoIterator<Item = DependencyEdge>,
        is_immutable: impl Fn(&QueryKey) -> bool,
    ) {
        self.install_ordered(key, normalize(dependencies.into_iter().collect()), is_immutable);
    }

    /// Installs normalized edges, preserving unchanged reverse memberships.
    /// Dependency ordering enables binary-search removal of obsolete edges;
    /// immutable-leaf classification is supplied by the caller.
    pub(super) fn install_ordered(&mut self, key: QueryKey, edges: Vec<DependencyEdge>, is_immutable: impl Fn(&QueryKey) -> bool) {
        debug_assert!(edges.windows(2).all(|pair| pair[0] < pair[1]));
        let old = self.forward.remove(&key);
        // Live rows have a single dependent and are ordered by dependency.
        // General callers can also supply heterogeneous edges.
        let ordered = edges.windows(2).all(|pair| pair[0].dependency <= pair[1].dependency);
        for edge in old.iter().flatten() {
            if !ordered || edges.binary_search_by(|new| new.dependency.cmp(&edge.dependency)).is_err() {
                self.set_membership(&edge.dependency, &key, false);
            }
        }
        for edge in &edges {
            self.set_membership(&edge.dependency, &key, !is_immutable(&edge.dependency));
        }
        self.remember_forward(&key, old);
        self.forward.insert(key, edges);
    }

    /// Removes outgoing observations; reverse rows may remain empty.
    pub fn remove_dependencies(&mut self, key: &QueryKey) {
        let old = self.forward.remove(key);
        for edge in old.iter().flatten() {
            self.set_membership(&edge.dependency, key, false);
        }
        self.remember_forward(key, old);
    }

    /// Removes obsolete query identities from both dependency directions.
    /// Surviving forward rows naming retired producers are not rewritten;
    /// their consumer lifecycle is owned by database retirement/invalidation.
    pub fn purge_keys(&mut self, keys: &BTreeSet<QueryKey>) {
        for key in keys {
            self.remove_dependencies(key);
        }
        // Removal already detached every outgoing edge. Retiring a producer
        // also drops its incoming row, including any surviving consumers.
        let retired = self
            .reverse
            .iter()
            .filter(|(dependency, row)| keys.contains(*dependency) || row.is_empty())
            .map(|(dependency, _)| dependency.clone())
            .collect::<Vec<_>>();
        for dependency in retired {
            self.reverse_undo(&dependency);
            if let Some(row) = self.reverse.remove(&dependency)
                && let Some(undo) = self.transaction.as_mut().and_then(|tx| tx.reverse.get_mut(&dependency))
            {
                for dependent in row {
                    undo.memberships.entry(dependent).or_insert(true);
                }
            }
        }
    }

    /// Returns recorded forward evidence, not necessarily current evidence.
    pub fn dependencies_of(&self, key: &QueryKey) -> Option<&[DependencyEdge]> {
        self.forward.get(key).map(|v| v.as_slice())
    }

    /// Returns live reverse memberships; immutable leaves are excluded.
    pub fn dependents_of(&self, key: &QueryKey) -> Option<&BTreeSet<QueryKey>> {
        self.reverse.get(key)
    }

    /// Computes deterministic reverse reachability, including the seeds.
    /// Visited membership terminates cycles; reachability is not proof of a
    /// changed product fingerprint.
    pub fn reverse_closure(&self, seeds: impl IntoIterator<Item = QueryKey>) -> BTreeSet<QueryKey> {
        let mut closure = BTreeSet::new();
        let mut worklist: VecDeque<QueryKey> = seeds.into_iter().collect();
        let seed_count = worklist.len() as u64;
        let mut nodes_visited = 0u64;
        let mut edges_considered = 0u64;

        while let Some(current) = worklist.pop_front() {
            if closure.insert(current.clone()) {
                nodes_visited = nodes_visited.saturating_add(1);
                if let Some(dependents) = self.reverse.get(&current) {
                    edges_considered = edges_considered.saturating_add(dependents.len() as u64);
                    for dep in dependents {
                        if !closure.contains(dep) {
                            worklist.push_back(dep.clone());
                        }
                    }
                }
            }
        }

        #[cfg(feature = "perf-observability")]
        {
            use telos_observability::{PerfContext, PerfCounter};
            let context = PerfContext::current_thread();
            context.record_counter(PerfCounter::SemanticReverseClosureSeeds, seed_count);
            context.record_counter(PerfCounter::SemanticReverseClosureNodesVisited, nodes_visited);
            context.record_counter(PerfCounter::SemanticReverseClosureEdgesConsidered, edges_considered);
        }
        #[cfg(not(feature = "perf-observability"))]
        let _ = (seed_count, nodes_visited, edges_considered);

        closure
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::identity::ModuleId;

    fn key(name: &str) -> QueryKey {
        QueryKey::PublicExport(ModuleId::universe_root(), name.to_owned())
    }

    fn edge(from: &QueryKey, to: &QueryKey, fp: u64) -> DependencyEdge {
        DependencyEdge {
            dependent: from.clone(),
            dependency: to.clone(),
            observed_fingerprint: ProductFingerprint::new(fp),
        }
    }

    #[test]
    fn immutable_leaf_evidence_survives_without_reverse_membership() {
        let (consumer, leaf, live) = (key("consumer"), key("leaf"), key("live"));
        let mut index = DependencyIndex::new();
        index.replace_dependencies_with_leaves(
            consumer.clone(),
            [edge(&consumer, &leaf, 11), edge(&consumer, &live, 22)],
            |dependency| dependency == &leaf,
        );
        assert_eq!(index.dependencies_of(&consumer).unwrap().len(), 2);
        assert!(index.dependencies_of(&consumer).unwrap().contains(&edge(&consumer, &leaf, 11)));
        assert!(index.dependents_of(&leaf).is_none());
        assert_eq!(index.reverse_closure([leaf.clone()]), BTreeSet::from([leaf.clone()]));
        assert_eq!(index.reverse_closure([live.clone()]), BTreeSet::from([live.clone(), consumer.clone()]));

        index.begin_transaction();
        index.replace_dependencies(
            consumer.clone(),
            [edge(&consumer, &leaf, 11), edge(&consumer, &live, 22)],
        );
        assert_eq!(index.reverse_closure([leaf.clone()]), BTreeSet::from([leaf.clone(), consumer.clone()]));
        index.rollback_transaction();
        assert!(index.dependents_of(&leaf).is_none());
        assert!(index.dependencies_of(&consumer).unwrap().contains(&edge(&consumer, &leaf, 11)));
    }

    #[test]
    fn reverse_journal_fan_in() {
        let producer = key("producer");
        let edited = key("consumer-0");
        for fan_in in [1, 64, 1024, 16384] {
            let mut index = DependencyIndex::new();
            for ordinal in 0..fan_in {
                let dependent = key(&format!("consumer-{ordinal}"));
                index.replace_dependencies(dependent.clone(), [edge(&dependent, &producer, 1)]);
            }
            index.begin_transaction();
            let start = std::time::Instant::now();
            index.remove_dependencies(&edited);
            index.replace_dependencies(edited.clone(), [edge(&edited, &producer, 2)]);
            let elapsed = start.elapsed();
            let saved = index.transaction.as_ref().unwrap().reverse[&producer].memberships.len();
            eprintln!("fan_in={fan_in} saved_members={saved} edit_us={}", elapsed.as_micros());
            assert_eq!(saved, 1);
            index.rollback_transaction();
            assert_eq!(index.dependencies_of(&edited).unwrap(), &[edge(&edited, &producer, 1)]);
            assert_eq!(index.reverse_closure([producer.clone()]).len(), fan_in + 1);
        }
    }

    #[test]
    fn journal_restores_empty_absent_and_republished_rows() {
        let (a, b, c, d) = (key("a"), key("b"), key("c"), key("d"));
        let mut index = DependencyIndex::new();
        index.replace_dependencies(a.clone(), [edge(&a, &b, 1), edge(&a, &c, 1)]);
        index.replace_dependencies(a.clone(), [edge(&a, &b, 1)]);
        index.replace_dependencies(d.clone(), [edge(&d, &b, 1)]);
        assert!(index.reverse[&c].is_empty());
        let before = index.clone();
        let mutate = |index: &mut DependencyIndex| {
            index.replace_dependencies(a.clone(), [edge(&a, &b, 2)]);
            assert_eq!(index.dependencies_of(&a).unwrap()[0].observed_fingerprint, ProductFingerprint::new(2));
            index.remove_dependencies(&a);
            index.replace_dependencies(a.clone(), [edge(&a, &d, 1)]);
            index.purge_keys(&BTreeSet::from([b.clone()]));
            index.replace_dependencies_with_leaves(a.clone(), [edge(&a, &b, 3), edge(&a, &d, 2)], |key| key == &d);
            assert!(!index.reverse.contains_key(&c));
            assert_eq!(index.reverse[&b], BTreeSet::from([a.clone()]));
            assert!(index.reverse[&d].is_empty());
        };
        index.begin_transaction();
        mutate(&mut index);
        index.rollback_transaction();
        assert_eq!(index.forward, before.forward);
        assert_eq!(index.reverse, before.reverse);
        let mut expected = before;
        mutate(&mut expected);
        index.begin_transaction();
        mutate(&mut index);
        index.commit_transaction();
        assert_eq!(index.forward, expected.forward);
        assert_eq!(index.reverse, expected.reverse);
    }
}
