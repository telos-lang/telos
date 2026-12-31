//! Archon: the Telos package manager and build orchestrator.
//!
//! Archon decides what exact package world should exist; the compiler realizes
//! that already-resolved world. Archon reads `Archon.toml`, discovers the
//! project, selects the toolchain and target, resolves the dependency graph,
//! and calls the compiler in-process with a
//! [`telos_core::toolchain::ResolvedBuildPlan`]. It contains no compiler
//! semantics: every check, build, and run goes through the same plan executor
//! the `telos` driver uses.

#![allow(clippy::large_enum_variant)]
#![allow(clippy::result_large_err)]
#![allow(clippy::too_many_arguments)]
#![allow(clippy::type_complexity)]

pub mod build;
pub mod cache;
pub mod cli;
pub mod dep_spec;
pub mod diagnostics;
pub mod discovery;
pub mod graph;
pub mod harness;
pub mod lockfile;
pub mod manifest;
pub mod project_session;
pub mod realize;
pub mod registry;
pub mod resolve;
pub mod scaffold;
pub mod scheduler;
pub mod source_test;
pub mod supervise;
pub mod system;
pub mod target;
pub mod test_identity;
pub mod test_plan;
pub mod toolchain;
pub mod tx;
pub mod workspace;

/// Records a synchronous successful Archon phase when performance observability is enabled.
#[macro_export]
macro_rules! archon_perf_span {
    ($phase:expr, $operation:expr $(,)?) => {{
        #[cfg(feature = "perf-observability")]
        {
            ::telos_observability::PerfContext::current_thread().with_span($phase, |_| ($operation)())
        }
        #[cfg(not(feature = "perf-observability"))]
        {
            ($operation)()
        }
    }};
}

/// Records a fallible Archon phase. Errors are classified as generic failures;
/// lower layers retain their more specific semantic/compiler outcomes.
#[macro_export]
macro_rules! archon_perf_span_result {
    ($phase:expr, $operation:expr $(,)?) => {{
        #[cfg(feature = "perf-observability")]
        {
            ::telos_observability::PerfContext::current_thread().with_span_result(
                $phase,
                |_| ($operation)(),
                |_| ::telos_observability::PerfOutcome::OtherFailure,
            )
        }
        #[cfg(not(feature = "perf-observability"))]
        {
            ($operation)()
        }
    }};
}
