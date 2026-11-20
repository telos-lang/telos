//! Archon: the Telos package manager and build orchestrator.
//!
//! Archon decides what exact package world should exist; the compiler realizes
//! that already-resolved world. Archon reads `Archon.toml`, discovers the
//! project, selects the toolchain and target, resolves the dependency graph,
//! and calls the compiler in-process with a
//! [`telos_core::toolchain::ResolvedBuildPlan`]. It contains no compiler
//! semantics: every check, build, and run goes through the same plan executor
//! the `telos` driver uses.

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
