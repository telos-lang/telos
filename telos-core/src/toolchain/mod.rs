//! Compiler-facing toolchain contract: the [`ResolvedBuildPlan`].
//!
//! Archon decides which exact package world should exist; Telos realizes that
//! already-resolved world. This module is the typed boundary between the two:
//! it carries resolved authority (exact packages, exact Universe, explicit
//! source-versus-artifact realization, one selected target) and contains no
//! package resolution, registry access, manifest parsing, or cache policy.
//!
//! * [`plan`] defines the authority model.
//! * [`execute`] realizes a validated plan through the compiler.
//! * [`validate`] checks a plan as an authority graph before any execution and
//!   fails closed; nothing here ever falls back from an artifact to source.
//!
//! The in-plan graph index [`PlanProjectId`] is deliberately not a persistent
//! identity. Anything durable is derived from [`NormalizedPlanGraph`], which
//! is keyed by [`ResolvedPackageIdentity`] and is independent of plan
//! numbering.

pub mod execute;
pub mod plan;
pub mod validate;

pub use crate::modules::package_executable::{ArtifactDecodeTransaction, CheckDisposition};
pub use execute::RetainedPackageCheck;
pub use execute::{
    PlanExecutionError, analyze_package, build_package_artifact_incremental, check_package, check_package_with_state, check_package_with_state_and_prior_reuse,
    document_package, emit_executable, freeze_package_artifact, freeze_package_artifact_with_options,
};
pub use plan::{
    BuildAction, BuildRequest, DependencyKind, NormalizedPlanEdge, NormalizedPlanGraph, NormalizedPlanNode, OutputRequest, PackageOrigin, PlanProjectId,
    ProjectInputAuthority, RequestedTarget, ResolvedArtifactAuthority, ResolvedBuildPlan, ResolvedCompilationConfiguration, ResolvedDependencyEdge,
    ResolvedPackageIdentity, ResolvedProjectNode, ResolvedSourceAuthority, ResolvedToolchainAuthority, ResolvedUniverseArtifact, SelectedTarget, TargetName,
    UniverseAuthority,
};
pub use validate::{PlanValidationError, ValidatedBuildPlan};
