//! Executes a [`ValidatedBuildPlan`] against the compiler.
//!
//! Execution only realizes what the plan states. It never consults a
//! `Archon.toml`, a lockfile, a registry, or a cache, never searches for a
//! Universe, and never substitutes source for an artifact that fails
//! validation: any mismatch between the plan and the bytes it names fails the
//! whole execution.

use super::plan::{OutputRequest, ProjectInputAuthority, UniverseAuthority};
use super::validate::ValidatedBuildPlan;
use crate::modules::canonical_artifact::{LoadedUniverseArtifact, TeloscArtifactError};
use crate::modules::package_artifact::BuiltPackageTelosc;
use crate::modules::PackageBuildOptions;
use crate::modules::package_documentation::PackageDocumentation;
use crate::modules::package_executable::{
    ResolvedPackageGraph, build_full_package_telosc_from_resolved_graph, check_package_from_resolved_graph, document_package_from_resolved_graph,
};
use phalcom_compiler_artifact::container::TeloscContainerView;
use phalcom_compiler_artifact::limits::ValidationLimits;
use phalcom_modules::{ResolvedProjectRealization, ResolvedProjectSpec};
use std::path::PathBuf;
use thiserror::Error;

/// Why a validated plan could not be executed.
#[derive(Debug, Error)]
pub enum PlanExecutionError {
    /// The plan does not ask for a package artifact.
    #[error("the plan does not request a frozen package artifact")]
    NoPackageArtifactRequested,
    /// The plan does not ask for an executable product.
    #[error("the plan does not request an executable product")]
    NoExecutableRequested,
    /// The plan selects Universe bootstrap, which this entry point does not run.
    #[error("universe bootstrap plans are not executed by package freezing")]
    BootstrapNotSupported,
    /// The supplied Universe is not the one the plan names.
    #[error("loaded universe artifact digest differs from the digest named by the plan")]
    UniverseDigestMismatch,
    /// A dependency is realized from source, which needs its own earlier build step.
    #[error("dependency `{package}` is realized from source; freeze it in a separate plan first")]
    SourceDependencyUnsupported {
        /// Package realized from source.
        package: String,
    },
    /// An artifact named by the plan could not be read.
    #[error("cannot read artifact for `{package}` at {path}: {error}")]
    ArtifactRead {
        /// Package the artifact is for.
        package: String,
        /// Path named by the plan.
        path: PathBuf,
        /// Underlying I/O failure.
        error: std::io::Error,
    },
    /// An artifact's authenticated digest differs from the plan's authority.
    #[error("artifact for `{package}` does not have the digest named by the plan")]
    ArtifactDigestMismatch {
        /// Package the artifact is for.
        package: String,
    },
    /// The compiler rejected the build.
    #[error(transparent)]
    Build(#[from] TeloscArtifactError),
}

/// Freezes the plan's root package into a full `.telosc` over `universe`.
///
/// `universe` must be the artifact the plan names; its digest is checked
/// against the plan before anything is compiled. Dependencies must all be
/// realized as artifacts: each is read from the path the plan names and its
/// authenticated digest must equal the plan's. The result is identical to what
/// the manifest-driven build produces for the same inputs.
///
/// # Errors
///
/// Fails closed on any mismatch between the plan and the objects it names.
pub fn freeze_package_artifact(
    plan: &ValidatedBuildPlan,
    universe: &LoadedUniverseArtifact,
    limits: &ValidationLimits,
) -> Result<BuiltPackageTelosc, PlanExecutionError> {
    freeze_package_artifact_with_options(plan, universe, limits, &PackageBuildOptions::default())
}

/// Like [`freeze_package_artifact`], with explicit presentation `options`.
///
/// # Errors
///
/// Fails exactly as [`freeze_package_artifact`] does.
pub fn freeze_package_artifact_with_options(
    plan: &ValidatedBuildPlan,
    universe: &LoadedUniverseArtifact,
    limits: &ValidationLimits,
    options: &PackageBuildOptions,
) -> Result<BuiltPackageTelosc, PlanExecutionError> {
    let graph = realize_graph(plan, universe, limits)?;
    if !matches!(plan.plan().outputs, OutputRequest::FreezePackageArtifact { .. } | OutputRequest::FreezeArtifactAndEmitExecutable { .. }) {
        return Err(PlanExecutionError::NoPackageArtifactRequested);
    }
    Ok(build_full_package_telosc_from_resolved_graph(graph, universe, limits, options)?)
}

/// Builds the runnable product of the plan's selected target over `universe`.
///
/// The product is a full `.telosc` of the root world that the runtime loads
/// and installs; for a development overlay (test, example, bench) the root
/// world is the overlay and the package under test is one of its artifact
/// dependencies. Unlike [`freeze_package_artifact`] this is the only output a
/// development overlay may request, so an overlay can never be mistaken for
/// the production package artifact.
///
/// # Errors
///
/// Fails closed on any mismatch between the plan and the objects it names, and
/// when the plan does not request an executable.
pub fn emit_executable(plan: &ValidatedBuildPlan, universe: &LoadedUniverseArtifact, limits: &ValidationLimits) -> Result<BuiltPackageTelosc, PlanExecutionError> {
    let graph = realize_graph(plan, universe, limits)?;
    if !matches!(plan.plan().outputs, OutputRequest::EmitExecutable { .. } | OutputRequest::FreezeArtifactAndEmitExecutable { .. }) {
        return Err(PlanExecutionError::NoExecutableRequested);
    }
    Ok(build_full_package_telosc_from_resolved_graph(graph, universe, limits, &PackageBuildOptions::default())?)
}

/// Semantically checks the plan's root package without freezing an artifact.
///
/// Runs the same parse, link, and semantic analysis as a freeze over the same
/// resolved graph and rejects the package if any owned module has an error,
/// but encodes nothing. Dependencies are still admitted from the artifacts the
/// plan names, and are authenticated exactly as for a freeze.
///
/// # Errors
///
/// Fails closed on any mismatch between the plan and the objects it names, and
/// with the package's diagnostics when it does not analyze cleanly.
pub fn check_package(plan: &ValidatedBuildPlan, universe: &LoadedUniverseArtifact, limits: &ValidationLimits) -> Result<(), PlanExecutionError> {
    let graph = realize_graph(plan, universe, limits)?;
    check_package_from_resolved_graph(graph, universe, limits)?;
    Ok(())
}

/// Extracts the plan's root package documentation and documentation diagnostics.
///
/// Authenticates the Universe and every named artifact exactly as a freeze does,
/// captures the root package, and retains all documentation without compiling
/// an executable.
///
/// # Errors
///
/// Fails closed on any mismatch between the plan and the objects it names, and
/// with the package's diagnostics when it does not analyze cleanly.
pub fn document_package(plan: &ValidatedBuildPlan, universe: &LoadedUniverseArtifact, limits: &ValidationLimits) -> Result<PackageDocumentation, PlanExecutionError> {
    let graph = realize_graph(plan, universe, limits)?;
    Ok(document_package_from_resolved_graph(graph, universe, limits)?)
}

/// Turns a validated plan into the compiler's resolved package graph,
/// authenticating the Universe and every artifact the plan names.
fn realize_graph(plan: &ValidatedBuildPlan, universe: &LoadedUniverseArtifact, limits: &ValidationLimits) -> Result<ResolvedPackageGraph, PlanExecutionError> {
    let plan = plan.plan();
    match &plan.universe {
        UniverseAuthority::Artifact(named) => {
            if universe.header().artifact_digest != named.digest {
                return Err(PlanExecutionError::UniverseDigestMismatch);
            }
        }
        UniverseAuthority::BootstrapSource { .. } => return Err(PlanExecutionError::BootstrapNotSupported),
    }

    let mut specs = Vec::with_capacity(plan.projects.len());
    let mut dependency_artifacts = Vec::new();
    for node in &plan.projects {
        let realization = match &node.input {
            ProjectInputAuthority::Source(source) if node.id == plan.root => ResolvedProjectRealization::Source {
                root_dir: source.source_root.clone(),
                source_root: source.source_root.clone(),
                entry: Some(source.entry.clone()),
            },
            ProjectInputAuthority::Source(_) => {
                return Err(PlanExecutionError::SourceDependencyUnsupported {
                    package: node.package.name.clone(),
                });
            }
            ProjectInputAuthority::Artifact(artifact) => {
                let bytes = std::fs::read(&artifact.path).map_err(|error| PlanExecutionError::ArtifactRead {
                    package: node.package.name.clone(),
                    path: artifact.path.clone(),
                    error,
                })?;
                // Parsing recomputes and checks the container digest, so the
                // header digest compared here is the bytes' own.
                let view = TeloscContainerView::parse(&bytes, limits).map_err(TeloscArtifactError::from)?;
                if view.header().artifact_digest != artifact.digest {
                    return Err(PlanExecutionError::ArtifactDigestMismatch {
                        package: node.package.name.clone(),
                    });
                }
                dependency_artifacts.push(bytes);
                ResolvedProjectRealization::Artifact
            }
        };
        specs.push(ResolvedProjectSpec {
            name: node.package.name.clone(),
            version: node.package.version.clone(),
            namespace: node.package.namespace.clone(),
            realization,
            dependencies: node.dependencies.iter().map(|edge| (edge.alias.clone(), edge.target.index())).collect(),
        });
    }

    Ok(ResolvedPackageGraph {
        specs,
        root: plan.root.index(),
        dependency_artifacts,
    })
}
