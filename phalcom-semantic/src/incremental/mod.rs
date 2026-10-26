//! Compiler-private incremental evidence persisted beside, never inside, `.telosc`.
//!
//! The evidence graph records, for each reusable query, its portable key, the
//! 128-bit input and product fingerprints, and the product fingerprints it
//! observed from its dependencies. A later process can use it to decide reuse
//! without re-executing providers. It is advisory: any decode, schema,
//! producer, or budget failure discards the graph and the build continues cold.

pub mod format;
pub mod green;
pub mod policy;

pub use format::{
    INCREMENTAL_GRAPH_MAGIC, INCREMENTAL_GRAPH_SCHEMA_V1, IncrementalDependencyEdgeV1, IncrementalGraphBudget, IncrementalGraphError,
    IncrementalQueryEvidenceV1, IncrementalQueryGraphV1, StableQueryKeyV1, capture_incremental_graph,
};
pub use policy::{IncrementalQueryPersistence, incremental_query_persistence};
pub use green::{CachedValueAvailability, ExecutedQuery, GreenOracle, GreenResult, IncrementalGraphBuilder, IncrementalRevision};
