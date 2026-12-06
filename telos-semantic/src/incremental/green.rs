//! Persisted red/green evaluation (ARTF003 S5).
//!
//! An [`IncrementalRevision`] pairs the immutable evidence graph of the
//! previous generation with a builder for the current one. Asking whether a
//! demanded query is still valid ([`IncrementalRevision::try_mark_green`])
//! never runs the query's own provider: it compares the current direct input
//! with the recorded one, then validates every recorded dependency edge by
//! comparing the dependency's current product fingerprint with the observed
//! one. A dependency is first marked green recursively; only when that fails
//! is its provider executed through the [`GreenOracle`], which gives early
//! cutoff when the recomputed product is unchanged.
//!
//! Green queries copy their previous evidence into the current builder; red
//! queries are recorded with the fresh evidence the caller produced.

use super::format::{IncrementalDependencyEdgeV1, IncrementalQueryEvidenceV1, IncrementalQueryGraphV1, StableQueryKeyV1};
use crate::db::QueryFingerprint;
use crate::db::metrics::InvalidationReason;
use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;

/// Whether a green query's typed value can be served without its provider.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum CachedValueAvailability {
    /// A cached value object with this digest was recorded.
    Cached([u8; 32]),
    /// Only evidence persisted; the value must be re-read from its source or
    /// recomputed, but dependents may still rely on the product fingerprint.
    EvidenceOnly,
}

/// Outcome of [`IncrementalRevision::try_mark_green`].
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum GreenResult {
    /// The previous product is still valid; no provider work was needed.
    Green {
        /// Product fingerprint carried over from the previous generation.
        product_fingerprint: QueryFingerprint,
        /// Whether the typed value itself is cached.
        value: CachedValueAvailability,
    },
    /// The query must be evaluated, for the stated reason.
    NeedsEvaluation(InvalidationReason),
}

/// Fresh evidence produced by running one query's provider.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ExecutedQuery {
    /// Direct input fingerprint the provider consumed.
    pub input_fingerprint: QueryFingerprint,
    /// Fingerprint of the produced value.
    pub product_fingerprint: QueryFingerprint,
    /// Dependencies the provider observed.
    pub dependencies: Vec<IncrementalDependencyEdgeV1>,
}

/// Caller-side access to current inputs and providers during green marking.
pub trait GreenOracle {
    /// Current direct input fingerprint of `key`, or `None` when the query no
    /// longer exists or its input cannot be derived without the provider.
    fn current_input(&mut self, key: &StableQueryKeyV1) -> Option<QueryFingerprint>;

    /// Runs the provider for `key`, or returns `None` when it cannot run
    /// (the query no longer exists).
    fn execute(&mut self, key: &StableQueryKeyV1) -> Option<ExecutedQuery>;
}

/// Accumulates evidence for the generation being built.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct IncrementalGraphBuilder {
    nodes: BTreeMap<StableQueryKeyV1, IncrementalQueryEvidenceV1>,
}

impl IncrementalGraphBuilder {
    /// Records (or replaces) the evidence for one query.
    pub fn record(&mut self, evidence: IncrementalQueryEvidenceV1) {
        self.nodes.insert(evidence.key.clone(), evidence);
    }

    /// Returns the evidence recorded for `key` in this generation.
    pub fn get(&self, key: &StableQueryKeyV1) -> Option<&IncrementalQueryEvidenceV1> {
        self.nodes.get(key)
    }

    /// Number of recorded queries.
    pub fn len(&self) -> usize {
        self.nodes.len()
    }

    /// Whether nothing has been recorded.
    pub fn is_empty(&self) -> bool {
        self.nodes.is_empty()
    }

    /// Canonicalizes the builder into an immutable graph for `producer`.
    pub fn finish(self, producer: [u8; 32]) -> IncrementalQueryGraphV1 {
        IncrementalQueryGraphV1::new(producer, self.nodes.into_values())
    }
}

/// Per-revision verdict for one stable query.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Verdict {
    /// Green or recomputed; the current product fingerprint is known.
    Settled(QueryFingerprint),
    /// Could be neither marked green nor executed.
    Missing,
}

/// One incremental revision: the previous generation's evidence and the
/// current generation's builder.
///
/// The previous graph is shared and never mutated.
#[derive(Clone, Debug)]
pub struct IncrementalRevision {
    /// Evidence graph of the previous generation; immutable.
    pub previous: Arc<IncrementalQueryGraphV1>,
    /// Evidence for the generation being built.
    pub current: IncrementalGraphBuilder,
    verdicts: BTreeMap<StableQueryKeyV1, Verdict>,
    in_progress: BTreeSet<StableQueryKeyV1>,
    providers_executed: usize,
    green_without_provider: usize,
    evidence_only_green: usize,
    early_cutoff: usize,
}

impl IncrementalRevision {
    /// Starts a revision over `previous`.
    pub fn new(previous: Arc<IncrementalQueryGraphV1>) -> Self {
        Self {
            previous,
            current: IncrementalGraphBuilder::default(),
            verdicts: BTreeMap::new(),
            in_progress: BTreeSet::new(),
            providers_executed: 0,
            green_without_provider: 0,
            evidence_only_green: 0,
            early_cutoff: 0,
        }
    }

    /// Starts a revision with an empty previous graph (cold build).
    pub fn cold(producer: [u8; 32]) -> Self {
        Self::new(Arc::new(IncrementalQueryGraphV1::new(producer, [])))
    }

    /// Number of dependency providers this revision executed through an
    /// oracle while validating edges.
    pub const fn providers_executed(&self) -> usize {
        self.providers_executed
    }

    /// Number of queries settled green for the first time in this revision without running their provider.
    pub const fn green_without_provider(&self) -> usize {
        self.green_without_provider
    }

    /// Number of green settlements in this revision where only evidence persisted (no cached value).
    pub const fn evidence_only_green(&self) -> usize {
        self.evidence_only_green
    }

    /// Number of provider executions in this revision whose recomputed product matched the prior fingerprint.
    pub const fn early_cutoff(&self) -> usize {
        self.early_cutoff
    }

    /// Decides whether `key` is still valid without running its provider.
    ///
    /// Returns `NeedsEvaluation(NoPrior)` when the previous graph has no node,
    /// `InputChanged` when `current_input` differs from the recorded input,
    /// and `DependencyChanged` when any recorded dependency (validated
    /// recursively, executing dependency providers through `oracle` only when
    /// they cannot be marked green) now has a different product, cannot be
    /// produced, or is part of a cycle under validation. On success the
    /// previous evidence is copied into [`Self::current`].
    pub fn try_mark_green(&mut self, key: &StableQueryKeyV1, current_input: QueryFingerprint, oracle: &mut dyn GreenOracle) -> GreenResult {
        if let Some(Verdict::Settled(product)) = self.verdicts.get(key)
            && let Some(evidence) = self.current.get(key)
            && evidence.input_fingerprint == current_input
        {
            return GreenResult::Green {
                product_fingerprint: *product,
                value: availability(evidence.value),
            };
        }
        let Some(previous) = self.previous.get(key).cloned() else {
            return GreenResult::NeedsEvaluation(InvalidationReason::NoPrior);
        };
        if previous.input_fingerprint != current_input {
            return GreenResult::NeedsEvaluation(InvalidationReason::InputChanged);
        }
        if !self.in_progress.insert(key.clone()) {
            return GreenResult::NeedsEvaluation(InvalidationReason::DependencyChanged);
        }
        let all_green = previous
            .dependencies
            .iter()
            .all(|edge| self.dependency_product(&edge.dependency, oracle) == Some(edge.observed_fingerprint));
        self.in_progress.remove(key);
        if !all_green {
            return GreenResult::NeedsEvaluation(InvalidationReason::DependencyChanged);
        }
        let value = availability(previous.value);
        let result = GreenResult::Green {
            product_fingerprint: previous.product_fingerprint,
            value,
        };
        if self.verdicts.insert(key.clone(), Verdict::Settled(previous.product_fingerprint)).is_none() {
            self.green_without_provider += 1;
            if matches!(value, CachedValueAvailability::EvidenceOnly) {
                self.evidence_only_green += 1;
            }
        }
        self.current.record(previous);
        result
    }

    /// Records fresh evidence for a query the caller evaluated (red path).
    pub fn record_executed(&mut self, key: StableQueryKeyV1, executed: ExecutedQuery) {
        self.verdicts.insert(key.clone(), Verdict::Settled(executed.product_fingerprint));
        self.current.record(IncrementalQueryEvidenceV1 {
            key,
            input_fingerprint: executed.input_fingerprint,
            product_fingerprint: executed.product_fingerprint,
            dependencies: executed.dependencies.into_boxed_slice(),
            value: None,
        });
    }

    /// Canonicalizes the current builder into this generation's graph.
    pub fn finish(self, producer: [u8; 32]) -> IncrementalQueryGraphV1 {
        self.current.finish(producer)
    }

    /// Current product fingerprint of a dependency: green from the previous
    /// graph when possible, else executed through `oracle`.
    fn dependency_product(&mut self, key: &StableQueryKeyV1, oracle: &mut dyn GreenOracle) -> Option<QueryFingerprint> {
        match self.verdicts.get(key) {
            Some(Verdict::Settled(product)) => return Some(*product),
            Some(Verdict::Missing) => return None,
            None => {}
        }
        if self.in_progress.contains(key) {
            return None;
        }
        if let Some(input) = oracle.current_input(key)
            && let GreenResult::Green { product_fingerprint, .. } = self.try_mark_green(key, input, oracle)
        {
            return Some(product_fingerprint);
        }
        self.in_progress.insert(key.clone());
        let executed = oracle.execute(key);
        self.in_progress.remove(key);
        let Some(executed) = executed else {
            self.verdicts.insert(key.clone(), Verdict::Missing);
            return None;
        };
        self.providers_executed += 1;
        let product = executed.product_fingerprint;
        if self.previous.get(key).is_some_and(|prev| prev.product_fingerprint == product) {
            self.early_cutoff += 1;
        }
        self.record_executed(key.clone(), executed);
        Some(product)
    }
}

const fn availability(value: Option<[u8; 32]>) -> CachedValueAvailability {
    match value {
        Some(digest) => CachedValueAvailability::Cached(digest),
        None => CachedValueAvailability::EvidenceOnly,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use telos_compiler_artifact::query::PortableQueryKindV1;

    const PRODUCER: [u8; 32] = [7; 32];

    fn key(name: &str) -> StableQueryKeyV1 {
        StableQueryKeyV1 {
            kind: PortableQueryKindV1::DeclarationShell,
            owner: name.into(),
        }
    }

    fn fp(byte: u8) -> QueryFingerprint {
        QueryFingerprint::new([byte; 16])
    }

    /// Synthetic world: each query has a current input and a provider that
    /// yields a fixed product; `deps` names its dependencies.
    struct World {
        nodes: BTreeMap<StableQueryKeyV1, (QueryFingerprint, QueryFingerprint, Vec<StableQueryKeyV1>)>,
        executed: Vec<StableQueryKeyV1>,
    }

    impl World {
        /// A→B→C with input `i*` and product `p*` per node.
        fn chain() -> Self {
            let mut nodes = BTreeMap::new();
            nodes.insert(key("A"), (fp(1), fp(11), vec![key("B")]));
            nodes.insert(key("B"), (fp(2), fp(12), vec![key("C")]));
            nodes.insert(key("C"), (fp(3), fp(13), vec![]));
            Self { nodes, executed: Vec::new() }
        }

        fn run(&mut self, key: &StableQueryKeyV1) -> Option<ExecutedQuery> {
            let (input, product, deps) = self.nodes.get(key)?.clone();
            self.executed.push(key.clone());
            let dependencies = deps
                .into_iter()
                .map(|dependency| {
                    let observed_fingerprint = self.nodes[&dependency].1;
                    IncrementalDependencyEdgeV1 {
                        dependency,
                        observed_fingerprint,
                    }
                })
                .collect();
            Some(ExecutedQuery {
                input_fingerprint: input,
                product_fingerprint: product,
                dependencies,
            })
        }

        /// Cold build of every node, captured as the previous graph.
        fn graph(&mut self) -> Arc<IncrementalQueryGraphV1> {
            let mut builder = IncrementalGraphBuilder::default();
            for key in self.nodes.keys().cloned().collect::<Vec<_>>() {
                let executed = self.run(&key).unwrap();
                builder.record(IncrementalQueryEvidenceV1 {
                    key,
                    input_fingerprint: executed.input_fingerprint,
                    product_fingerprint: executed.product_fingerprint,
                    dependencies: executed.dependencies.into_boxed_slice(),
                    value: None,
                });
            }
            self.executed.clear();
            Arc::new(builder.finish(PRODUCER))
        }

        /// Demands `key` as a root: marks green or runs its provider.
        fn demand(&mut self, revision: &mut IncrementalRevision, key: &StableQueryKeyV1) -> GreenResult {
            let input = self.nodes[key].0;
            let result = revision.try_mark_green(key, input, self);
            if let GreenResult::NeedsEvaluation(_) = result {
                let executed = self.run(key).unwrap();
                revision.record_executed(key.clone(), executed);
            }
            result
        }
    }

    impl GreenOracle for World {
        fn current_input(&mut self, key: &StableQueryKeyV1) -> Option<QueryFingerprint> {
            self.nodes.get(key).map(|node| node.0)
        }

        fn execute(&mut self, key: &StableQueryKeyV1) -> Option<ExecutedQuery> {
            self.run(key)
        }
    }

    fn is_green(result: GreenResult) -> bool {
        matches!(result, GreenResult::Green { .. })
    }

    #[test]
    fn rg01_unchanged_tree_runs_no_providers() {
        let mut world = World::chain();
        let mut revision = IncrementalRevision::new(world.graph());
        assert!(is_green(world.demand(&mut revision, &key("A"))));
        assert!(world.executed.is_empty());
        assert_eq!(revision.current.len(), 3, "green evidence is copied forward");
    }

    #[test]
    fn rg02_leaf_input_change_with_same_product_cuts_off() {
        let mut world = World::chain();
        let mut revision = IncrementalRevision::new(world.graph());
        world.nodes.get_mut(&key("C")).unwrap().0 = fp(33);
        assert!(is_green(world.demand(&mut revision, &key("A"))));
        assert_eq!(world.executed, vec![key("C")]);
        assert_eq!(revision.current.get(&key("C")).unwrap().input_fingerprint, fp(33));
    }

    #[test]
    fn rg03_leaf_product_change_reruns_parent_and_cuts_off_at_root() {
        let mut world = World::chain();
        let mut revision = IncrementalRevision::new(world.graph());
        world.nodes.get_mut(&key("C")).unwrap().0 = fp(33);
        world.nodes.get_mut(&key("C")).unwrap().1 = fp(43);
        assert!(is_green(world.demand(&mut revision, &key("A"))));
        assert_eq!(world.executed, vec![key("C"), key("B")]);
        let b = revision.current.get(&key("B")).unwrap();
        assert_eq!(b.dependencies[0].observed_fingerprint, fp(43), "red B records fresh evidence");
    }

    #[test]
    fn rg04_middle_product_change_reruns_root() {
        let mut world = World::chain();
        let mut revision = IncrementalRevision::new(world.graph());
        world.nodes.get_mut(&key("B")).unwrap().0 = fp(22);
        world.nodes.get_mut(&key("B")).unwrap().1 = fp(42);
        assert_eq!(
            world.demand(&mut revision, &key("A")),
            GreenResult::NeedsEvaluation(InvalidationReason::DependencyChanged)
        );
        assert_eq!(world.executed, vec![key("B"), key("A")]);
    }

    #[test]
    fn rg05_new_query_runs_provider() {
        let mut world = World::chain();
        let mut revision = IncrementalRevision::new(world.graph());
        world.nodes.insert(key("D"), (fp(4), fp(14), vec![key("C")]));
        assert_eq!(
            world.demand(&mut revision, &key("D")),
            GreenResult::NeedsEvaluation(InvalidationReason::NoPrior)
        );
        assert_eq!(world.executed, vec![key("D")]);
    }

    #[test]
    fn cycle_edge_is_red_and_forces_recompute() {
        let mut world = World::chain();
        world.nodes.get_mut(&key("C")).unwrap().2 = vec![key("A")];
        // Previous graph observed the cycle; validation must not recurse forever.
        let previous = {
            let mut builder = IncrementalGraphBuilder::default();
            for (name, deps) in [("A", "B"), ("B", "C"), ("C", "A")] {
                let (input, product, _) = world.nodes[&key(name)].clone();
                builder.record(IncrementalQueryEvidenceV1 {
                    key: key(name),
                    input_fingerprint: input,
                    product_fingerprint: product,
                    dependencies: vec![IncrementalDependencyEdgeV1 {
                        dependency: key(deps),
                        observed_fingerprint: world.nodes[&key(deps)].1,
                    }]
                    .into_boxed_slice(),
                    value: None,
                });
            }
            Arc::new(builder.finish(PRODUCER))
        };
        let mut revision = IncrementalRevision::new(previous);
        let input = world.nodes[&key("A")].0;
        // The edge back into in-progress A is red, so C recomputes instead of
        // recursing; its product is unchanged, so B and A stay green.
        assert!(is_green(revision.try_mark_green(&key("A"), input, &mut world)));
        assert_eq!(world.executed, vec![key("C")]);
    }
}
