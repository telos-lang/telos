//! Incremental compilation engine, package state directory, and generation management.

pub mod engine;
pub mod manifest;
pub mod state;

pub use engine::{
    BuildError, BuildReport, BuildRequest, BuildStats, ColdCause, CompiledArtifact, Disposition, FailPoint, IncrementalBuilder, PhaseTimings, PriorBuild,
    DependencyChange, ResolvedDependencyArtifact, SemanticPrior, classify_dependency_changes, set_failpoint,
};
pub use manifest::{GenerationManifest, MANIFEST_MAGIC, MANIFEST_SCHEMA_VERSION, ManifestError};
pub use state::{PackageStateDir, QUERY_GRAPH_DIGEST_DOMAIN, STATE_SCHEMA_VERSION, SourceStatEntry, SourceStatIndex, StateDirError, StateLockGuard};
