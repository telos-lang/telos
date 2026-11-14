//! Explicit resource, lifetime, query, execution, and snapshot bounds for Archon System.

use std::time::Duration;

/// Operational limits applied across a running `archon system` host instance.
#[derive(Debug, Clone)]
pub struct HostLimits {
    /// Maximum live active sessions at any moment.
    pub max_active_sessions: usize,
    /// Maximum staged sessions being initialized concurrently.
    pub max_pending_sessions: usize,
    /// Duration of inactivity after which a session is evicted.
    pub session_idle_ttl: Duration,
    /// Maximum accepted HTTP JSON request body size in bytes.
    pub max_request_body_bytes: usize,
    /// Maximum cell source size accepted in a single evaluation request.
    pub max_cell_source_bytes: usize,
    /// Maximum retained idempotent cell records per session.
    pub max_cell_idempotency_entries: usize,
    /// Execution bounds for each `POST /cells` evaluation.
    pub cell_max_steps: u64,
    pub cell_max_allocated_bytes: u64,
    pub cell_timeout: Duration,
    /// Query bounds for `POST /queries`.
    pub query_timeout: Duration,
    pub query_max_ops: usize,
    /// Passive runtime inspection snapshot caps.
    pub runtime_max_classes: usize,
    pub runtime_max_objects: usize,
    pub runtime_max_slots_per_object: usize,
    pub runtime_max_depth: usize,
    pub runtime_max_string_bytes: usize,
    pub runtime_max_total_bytes: usize,
}

impl Default for HostLimits {
    fn default() -> Self {
        Self {
            max_active_sessions: 16,
            max_pending_sessions: 8,
            session_idle_ttl: Duration::from_secs(30 * 60),
            max_request_body_bytes: 256 * 1024,
            max_cell_source_bytes: 64 * 1024,
            max_cell_idempotency_entries: 64,
            cell_max_steps: 2_000_000,
            cell_max_allocated_bytes: 16 * 1024 * 1024,
            cell_timeout: Duration::from_secs(5),
            query_timeout: Duration::from_secs(2),
            query_max_ops: 20_000,
            runtime_max_classes: 1024,
            runtime_max_objects: 512,
            runtime_max_slots_per_object: 64,
            runtime_max_depth: 6,
            runtime_max_string_bytes: 256,
            runtime_max_total_bytes: 512 * 1024,
        }
    }
}
