//! Query and invalidation execution metrics.

use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::sync::Mutex;
use std::sync::atomic::{AtomicU64, Ordering};

use crate::db::QueryKind;

/// Categorization of reasons why a cached query cannot be reused.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash, Serialize, Deserialize)]
pub enum InvalidationReason {
    /// The direct input fingerprint differed from the cached input fingerprint.
    InputChanged,
    /// One or more dependency query products differed from the recorded edges.
    DependencyChanged,
    /// No prior cached state exists for this query key.
    NoPrior,
    /// Cached state exists but is in an unready or incompatible lifecycle state.
    Incompatible,
}

/// Invalidation reason counter snapshot.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq, Serialize, Deserialize)]
pub struct InvalidationReasonCounts {
    /// Count of [`InvalidationReason::InputChanged`] misses.
    pub input_changed: u64,
    /// Count of [`InvalidationReason::DependencyChanged`] misses.
    pub dependency_changed: u64,
    /// Count of [`InvalidationReason::NoPrior`] misses.
    pub no_prior: u64,
    /// Count of [`InvalidationReason::Incompatible`] misses.
    pub incompatible: u64,
}

/// Compatibility counters and per-kind timing metrics for query execution.
///
/// `hits` counts successful cached product retrievals at query call sites.
/// `misses` counts completed query recomputations, including terminal failed,
/// blocked, cancelled, or budget-exhausted attempts. Detailed per-kind lifecycle data
/// belongs to `telos-observability`; these aggregate counters remain available
/// to existing callers.
#[derive(Debug, Default)]
pub struct QueryMetrics {
    pub hits: AtomicU64,
    pub misses: AtomicU64,
    pub invalidations: AtomicU64,
    pub cancellations: AtomicU64,
    pub budget_exhaustions: AtomicU64,
    pub relation_steps: AtomicU64,
    pub scc_iterations: AtomicU64,

    /// Reuse misses caused by a changed direct input fingerprint.
    pub invalidations_input_changed: AtomicU64,
    /// Reuse misses caused by a changed dependency product.
    pub invalidations_dependency_changed: AtomicU64,
    /// Reuse misses for keys with no prior cached state.
    pub invalidations_no_prior: AtomicU64,
    /// Reuse misses for keys whose cached state is not reusable `Ready`.
    pub invalidations_incompatible: AtomicU64,

    provider_invocations: Mutex<BTreeMap<QueryKind, u64>>,
    provider_executions: Mutex<BTreeMap<QueryKind, u64>>,
    provider_wall_time_ns: Mutex<BTreeMap<QueryKind, u64>>,
    time_before_reuse_ns: Mutex<BTreeMap<QueryKind, u64>>,
}

impl QueryMetrics {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn record_hit(&self) {
        self.hits.fetch_add(1, Ordering::Relaxed);
    }

    pub fn record_miss(&self) {
        self.misses.fetch_add(1, Ordering::Relaxed);
    }

    pub fn record_invalidation(&self) {
        self.invalidations.fetch_add(1, Ordering::Relaxed);
    }

    pub fn record_cancellation(&self) {
        self.cancellations.fetch_add(1, Ordering::Relaxed);
    }

    pub fn record_budget_exhaustion(&self) {
        self.budget_exhaustions.fetch_add(1, Ordering::Relaxed);
    }

    pub fn record_relation_step(&self) {
        self.relation_steps.fetch_add(1, Ordering::Relaxed);
    }

    pub fn record_scc_iteration(&self) {
        self.scc_iterations.fetch_add(1, Ordering::Relaxed);
    }

    /// Increments the counter for one reuse-miss reason.
    pub fn record_invalidation_reason(&self, reason: InvalidationReason) {
        match reason {
            InvalidationReason::InputChanged => {
                self.invalidations_input_changed.fetch_add(1, Ordering::Relaxed);
            }
            InvalidationReason::DependencyChanged => {
                self.invalidations_dependency_changed.fetch_add(1, Ordering::Relaxed);
            }
            InvalidationReason::NoPrior => {
                self.invalidations_no_prior.fetch_add(1, Ordering::Relaxed);
            }
            InvalidationReason::Incompatible => {
                self.invalidations_incompatible.fetch_add(1, Ordering::Relaxed);
            }
        }
    }

    /// Records one execution of the expensive provider body of `kind`,
    /// whatever the reuse outcome afterwards.
    ///
    /// Unlike [`Self::record_provider_invocation`], this also counts a
    /// provider whose result is then found reusable, so it measures work done
    /// before reuse (the ARTF003 S6 gate).
    pub fn record_provider_execution(&self, kind: QueryKind) {
        *self
            .provider_executions
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .entry(kind)
            .or_default() += 1;
    }

    /// Snapshots provider body executions per query kind.
    pub fn provider_executions(&self) -> BTreeMap<QueryKind, u64> {
        self.provider_executions.lock().unwrap_or_else(std::sync::PoisonError::into_inner).clone()
    }

    /// Records one provider recomputation of `kind` taking `duration_ns`.
    pub fn record_provider_invocation(&self, kind: QueryKind, duration_ns: u64) {
        let mut invocations = self.provider_invocations.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
        *invocations.entry(kind).or_default() += 1;
        drop(invocations);
        let mut times = self.provider_wall_time_ns.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
        *times.entry(kind).or_default() += duration_ns;
    }

    /// Adds time spent before a reuse decision for `kind`.
    pub fn record_time_before_reuse(&self, kind: QueryKind, duration_ns: u64) {
        let mut times = self.time_before_reuse_ns.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
        *times.entry(kind).or_default() += duration_ns;
    }

    /// Snapshots the reuse-miss reason counters.
    pub fn invalidation_reason_counts(&self) -> InvalidationReasonCounts {
        InvalidationReasonCounts {
            input_changed: self.invalidations_input_changed.load(Ordering::Relaxed),
            dependency_changed: self.invalidations_dependency_changed.load(Ordering::Relaxed),
            no_prior: self.invalidations_no_prior.load(Ordering::Relaxed),
            incompatible: self.invalidations_incompatible.load(Ordering::Relaxed),
        }
    }

    /// Snapshots provider recomputation counts per query kind.
    pub fn provider_invocations(&self) -> BTreeMap<QueryKind, u64> {
        self.provider_invocations.lock().unwrap_or_else(std::sync::PoisonError::into_inner).clone()
    }

    /// Snapshots provider wall time per query kind, in nanoseconds.
    pub fn provider_wall_time_ns(&self) -> BTreeMap<QueryKind, u64> {
        self.provider_wall_time_ns.lock().unwrap_or_else(std::sync::PoisonError::into_inner).clone()
    }

    /// Snapshots pre-reuse-decision time per query kind, in nanoseconds.
    pub fn time_before_reuse_ns(&self) -> BTreeMap<QueryKind, u64> {
        self.time_before_reuse_ns.lock().unwrap_or_else(std::sync::PoisonError::into_inner).clone()
    }

    pub fn total_hits(&self) -> u64 {
        self.hits.load(Ordering::Relaxed)
    }

    pub fn total_misses(&self) -> u64 {
        self.misses.load(Ordering::Relaxed)
    }
}
