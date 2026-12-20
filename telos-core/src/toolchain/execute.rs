//! Executes a [`ValidatedBuildPlan`] against the compiler.
//!
//! Execution only realizes what the plan states. It never consults a
//! `Archon.toml`, a lockfile, a registry, or a cache, never searches for a
//! Universe, and never substitutes source for an artifact that fails
//! validation: any mismatch between the plan and the bytes it names fails the
//! whole execution.

use super::plan::{OutputRequest, ProjectInputAuthority, UniverseAuthority};
use super::validate::ValidatedBuildPlan;
use crate::modules::PackageBuildOptions;
use crate::modules::canonical_artifact::{LoadedUniverseArtifact, TeloscArtifactError};
use crate::modules::package_artifact::BuiltPackageTelosc;
use crate::modules::package_documentation::PackageDocumentation;
use crate::modules::package_executable::{
    ResolvedPackageGraph, analyze_package_from_resolved_graph, build_compiler_package_telosc_from_resolved_graph,
    build_full_package_telosc_from_resolved_graph, check_package_from_resolved_graph, document_package_from_resolved_graph,
};
use crate::modules::package_image::PackageCompilerImage;
use std::path::{Path, PathBuf};
use telos_compiler_artifact::container::TeloscContainerView;
use telos_compiler_artifact::limits::ValidationLimits;
use telos_modules::{ResolvedProjectRealization, ResolvedProjectSpec};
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
    /// The package-local incremental engine could not publish a build.
    #[error(transparent)]
    Incremental(#[from] crate::incremental::BuildError<TeloscArtifactError>),
}

/// Builds the requested package product through package-local generation state.
/// Exact dependency artifacts are authenticated even on an unchanged build.
/// Container-only changes reuse validated compiler and executable sections.
/// Other changed inputs use the ordinary compiler until package-owned semantic
/// query rebasing is available and report that warm-start rejection explicitly.
pub fn build_package_artifact_incremental(
    plan: &ValidatedBuildPlan,
    universe: &LoadedUniverseArtifact,
    limits: &ValidationLimits,
    options: &PackageBuildOptions,
    state_dir: &Path,
    force_cold: bool,
) -> Result<crate::incremental::BuildReport, PlanExecutionError> {
    use crate::incremental::{BuildRequest, CompiledArtifact, Disposition, IncrementalBuilder, ResolvedDependencyArtifact};
    use telos_compiler_artifact::digest::{ArtifactDigest, ArtifactHasher};

    let graph = crate::perf_span_result!(
        telos_observability::PerfPhase::PackageGraphRealization,
        || realize_graph(plan, universe, limits),
        |_| telos_observability::PerfOutcome::OtherFailure,
    )?;
    let resolved = plan.plan();
    let compiler_only = matches!(&resolved.outputs, OutputRequest::FreezeCompilerPackageArtifact { .. });
    let root = resolved.project(resolved.root).expect("validated plan root");
    let ProjectInputAuthority::Source(source) = &root.input else {
        return Err(PlanExecutionError::NoPackageArtifactRequested);
    };
    let canonical_framework =
        crate::modules::testing_framework_authority::framework_for_source(&root.package.name, root.package.namespace.as_str(), &source.source_root);
    if compiler_only && crate::modules::testing_framework_authority::framework_for_package(&root.package.name, root.package.namespace.as_str()).is_some() {
        return Err(TeloscArtifactError::CompilerOnlyUnsupported("testing framework requires full executable products").into());
    }
    let destination = match &resolved.outputs {
        OutputRequest::FreezePackageArtifact { artifact } | OutputRequest::FreezeCompilerPackageArtifact { artifact } => artifact,
        OutputRequest::EmitExecutable { executable } => executable,
        OutputRequest::FreezeArtifactAndEmitExecutable { artifact, executable } if artifact == executable => artifact,
        _ => return Err(PlanExecutionError::NoPackageArtifactRequested),
    };
    // These values contain stable package identities and aliases, never plan
    // indexes, artifact locations or source-root host paths. Producer changes
    // invalidate this private configuration encoding automatically.
    let (profile, dependencies) = package_incremental_inputs(plan, &graph.dependency_artifacts, universe, options, source);
    let request = BuildRequest {
        package_root: &source.source_root,
        package_name: root.package.name.clone(),
        package_namespace: Some(root.package.namespace.to_string()),
        package_version: root.package.version.clone(),
        profile,
        state_dir,
        projection: Some(destination),
        dependencies: &dependencies,
        force_cold,
        producer_override: None,
    };
    struct ValidatedPriorPackage {
        loaded: crate::modules::LoadedPackageArtifact,
        header: telos_compiler_artifact::header::TeloscHeaderV2,
    }
    let dep_set = graph.dependency_artifacts.clone();
    let mut graph = Some(graph);
    let mut compile = |request: &crate::incremental::BuildRequest<'_>, _: &Path, prior: Option<&crate::incremental::PriorBuild<'_, ValidatedPriorPackage>>| {
        let mut rejection = None;
        let mut prior_loaded = None;
        let mut prior_graph_for_incremental = None;
        if let Some(prior) = prior {
            let loaded = &prior.validated.loaded;
            if compiler_only {
                // Exact validated hits are handled by the incremental engine.
                // Changed-source warm starts and reassembly remain unqualified.
                rejection = Some("compiler-only changed-input reuse is not yet supported".into());
            } else if canonical_framework.is_none() && loaded.is_executable() && prior.disposition == Disposition::Reassembled {
                let view = TeloscContainerView::parse(prior.bytes, limits).map_err(TeloscArtifactError::Artifact)?;
                let mut container = telos_compiler_artifact::container::TeloscContainerBuilder::new(prior.validated.header.clone());
                for section in view.directory() {
                    container.add_section(
                        section.kind,
                        section.schema_version,
                        section.flags,
                        view.require_section(section.kind)
                            .map_err(telos_compiler_artifact::ArtifactError::from)?
                            .to_vec(),
                    );
                }
                let bytes = container.build().map_err(TeloscArtifactError::Artifact)?;
                let dep_slices = dep_set.as_slices();
                crate::modules::package_executable::load_package_telosc_from_slices(&bytes, universe, &dep_slices, limits)?;
                return Ok(CompiledArtifact {
                    bytes,
                    source_digest: Some(prior.validated.header.source_digest),
                    stats: crate::incremental::BuildStats {
                        executable_modules_reused: loaded.modules().len(),
                        ..crate::incremental::BuildStats::default()
                    },
                    ..CompiledArtifact::default()
                });
            } else if !loaded.is_executable() {
                rejection = Some("prior package lacks executable products".into());
            } else if canonical_framework.is_some() {
                rejection = Some("canonical testing framework requires a cold build".into());
            } else {
                let dependency_change = crate::incremental::classify_dependency_changes(&prior.manifest.dependencies, request.dependencies);
                if dependency_change != crate::incremental::DependencyChange::Exact {
                    rejection = Some(format!("package dependencies changed: {dependency_change:?}"));
                } else {
                    prior_loaded = Some(loaded);
                    prior_graph_for_incremental = prior.incremental_graph;
                }
            }
        }
        let graph = graph
            .take()
            .ok_or(TeloscArtifactError::Capability("package graph consumed twice during incremental compilation"))?;
        let (built, capture_stats) = if compiler_only {
            (
                build_compiler_package_telosc_from_resolved_graph(graph, universe, limits, options)?,
                crate::modules::package_image::PackageIncrementalCaptureStats::default(),
            )
        } else if let Some(prior_loaded) = prior_loaded.as_ref() {
            crate::modules::package_executable::build_incremental_package_telosc_from_resolved_graph(
                graph,
                universe,
                limits,
                options,
                prior_loaded,
                prior_graph_for_incremental,
            )?
        } else {
            (
                build_full_package_telosc_from_resolved_graph(graph, universe, limits, options)?,
                crate::modules::package_image::PackageIncrementalCaptureStats::default(),
            )
        };
        if rejection.is_none() {
            rejection = capture_stats.warm_start_rejection;
        }
        let dep_slices = dep_set.as_slices();
        let loaded = crate::perf_span_result!(
            telos_observability::PerfPhase::PackagePublicationAdmission,
            || crate::modules::package_executable::load_package_telosc_from_slices(&built.bytes, universe, &dep_slices, limits),
            |_| telos_observability::PerfOutcome::OtherFailure,
        )?;
        if loaded.is_executable() == compiler_only {
            return Err(TeloscArtifactError::Capability("built package does not satisfy requested product"));
        }
        let source_digest = TeloscContainerView::parse(&built.bytes, limits)
            .map_err(TeloscArtifactError::Artifact)?
            .header()
            .source_digest;
        let incremental_graph = built
            .incremental_graph
            .as_ref()
            .map(|graph| graph.encode_with_producer(&request.producer_fingerprints().semantic.0));
        Ok(CompiledArtifact {
            bytes: built.bytes,
            source_digest: Some(source_digest),
            warm_start_rejection: rejection,
            incremental_graph,
            stats: crate::incremental::BuildStats {
                executable_modules_rebuilt: if compiler_only { 0 } else { loaded.modules().len() },
                queries_recomputed: capture_stats.queries_recomputed,
                queries_revalidated: capture_stats.queries_revalidated,
                queries_reused: capture_stats.queries_reused,
                queries_retired: capture_stats.queries_retired,
                provider_invocations: capture_stats.provider_invocations,
                provider_wall_time_ns: capture_stats.provider_wall_time_ns,
                time_before_reuse_ns: capture_stats.time_before_reuse_ns,
                invalidation_reasons: capture_stats.invalidation_reasons,
                ..crate::incremental::BuildStats::default()
            },
        })
    };
    let builder = IncrementalBuilder::new();
    let mut report = builder.build_with_typed_validated_incremental_compiler(
        &request,
        &mut compile,
        |manifest, bytes| {
            let view = TeloscContainerView::parse(bytes, limits).map_err(|error| error.to_string())?;
            if let Some(kind) = canonical_framework
                && !universe.testing_framework_authority.contains(kind, view.header().artifact_digest)
            {
                // A cache hit is not a compiler-issued framework receipt. Rebuild
                // the canonical source once instead of granting it authority from
                // an old manifest or from the source digest asserted by the bytes.
                return Err("cached testing framework artifact has no trusted compiler receipt".into());
            }
            let dep_slices = dep_set.as_slices();
            let loaded = if compiler_only {
                crate::modules::package_executable::validate_compiler_only_sections(&view).map_err(|error| error.to_string())?;
                crate::modules::package_executable::load_package_telosc_from_slices(bytes, universe, &dep_slices, limits)
            } else {
                crate::modules::package_executable::load_package_telosc_for_prior_reuse(bytes, universe, &dep_slices, limits)
            }
            .map_err(|error| error.to_string())?;
            if compiler_only {
                if loaded.is_executable() {
                    return Err("prior package is not compiler-only".into());
                }
            } else if !loaded.is_executable() {
                return Err("prior package lacks executable products".into());
            }
            if view.header().source_digest != manifest.source_digest {
                return Err("prior package source provenance disagrees with its source manifest".into());
            }
            Ok(ValidatedPriorPackage {
                loaded,
                header: view.header().clone(),
            })
        },
        |manifest, _disposition| {
            if compiler_only {
                return Err("compiler-only changed-input reuse is not yet supported".into());
            }
            if canonical_framework.is_some() {
                return Err("canonical testing framework requires a cold build".into());
            }
            let dependency_change = crate::incremental::classify_dependency_changes(&manifest.dependencies, &dependencies);
            if dependency_change != crate::incremental::DependencyChange::Exact {
                return Err(format!("package dependencies changed: {dependency_change:?}"));
            }
            Ok(())
        },
    )?;
    // The generic engine's exact-hit/restored statistics count source rows as
    // executable reuse. This product carries no executable modules at all.
    if compiler_only {
        report.stats.executable_modules_reused = 0;
        report.stats.executable_modules_rebuilt = 0;
    }
    Ok(report)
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
    if !matches!(
        plan.plan().outputs,
        OutputRequest::FreezePackageArtifact { .. } | OutputRequest::FreezeArtifactAndEmitExecutable { .. }
    ) {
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
pub fn emit_executable(
    plan: &ValidatedBuildPlan,
    universe: &LoadedUniverseArtifact,
    limits: &ValidationLimits,
) -> Result<BuiltPackageTelosc, PlanExecutionError> {
    let graph = realize_graph(plan, universe, limits)?;
    if !matches!(
        plan.plan().outputs,
        OutputRequest::EmitExecutable { .. } | OutputRequest::FreezeArtifactAndEmitExecutable { .. }
    ) {
        return Err(PlanExecutionError::NoExecutableRequested);
    }
    Ok(build_full_package_telosc_from_resolved_graph(
        graph,
        universe,
        limits,
        &PackageBuildOptions::default(),
    )?)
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
fn package_incremental_inputs(
    plan: &ValidatedBuildPlan,
    artifacts: &crate::modules::package_executable::DependencyArtifactSet,
    universe: &LoadedUniverseArtifact,
    options: &PackageBuildOptions,
    source: &super::plan::ResolvedSourceAuthority,
) -> (String, Vec<crate::incremental::ResolvedDependencyArtifact>) {
    use crate::incremental::ResolvedDependencyArtifact;
    use telos_compiler_artifact::digest::{ArtifactDigest, ArtifactHasher};

    let resolved = plan.plan();
    let mut configuration = ArtifactHasher::new_domain("telos:package-configuration:v1");
    configuration.write(
        format!(
            "{:?}",
            (
                resolved.normalized_graph(),
                &resolved.toolchain,
                &resolved.configuration,
                &resolved.request.target.target,
                &resolved.request.target.entry,
                &source.entry,
                options.documentation,
            )
        )
        .as_bytes(),
    );
    let compiler_only = matches!(&resolved.outputs, OutputRequest::FreezeCompilerPackageArtifact { .. });
    if compiler_only {
        configuration.write(b"compiler-only-package-product:v1");
    }
    let configuration = configuration.finalize();
    let target = ArtifactDigest::digest(
        format!(
            "{:?}",
            (
                &resolved.request.target.target,
                &resolved.request.target.entry,
                &source.entry,
                options.documentation,
            )
        )
        .as_bytes(),
    );
    let mut dependencies = vec![
        ResolvedDependencyArtifact {
            name: "@universe".into(),
            artifact_digest: universe.artifact_digest(),
            interface_digest: universe.header().interface_digest,
        },
        ResolvedDependencyArtifact {
            name: "@configuration".into(),
            artifact_digest: configuration,
            interface_digest: configuration,
        },
    ];
    let artifact_nodes = resolved.projects.iter().filter(|node| matches!(node.input, ProjectInputAuthority::Artifact(_)));
    for (node, dep) in artifact_nodes.zip(artifacts.iter()) {
        dependencies.push(ResolvedDependencyArtifact {
            name: format!("{}@{}", node.package.name, node.package.version),
            artifact_digest: dep.artifact_digest(),
            interface_digest: dep.interface_digest(),
        });
    }
    let mut profile = format!("{:?}-{target}", resolved.configuration.compile_mode).to_lowercase();
    if compiler_only {
        profile.push_str("-compiler-only");
    }
    (profile, dependencies)
}

mod retained;

fn eligible_check(request: &super::ResolvedBuildPlan) -> bool {
    request.request.action == super::BuildAction::Check
        && request.outputs == OutputRequest::CheckOnly
        && !request.request.target.target.allows_dev_dependencies()
        && request.project(request.root).is_some_and(|root| {
            crate::modules::testing_framework_authority::framework_for_package(&root.package.name, root.package.namespace.as_str()).is_none()
        })
}

/// In-process discriminator for production source checks. The caller owns
/// toolchain selection, package resolution and output repair on every request.
/// No successful check creates a build artifact or a freshness receipt.
pub struct RetainedPackageCheck<'a> {
    universe: &'a LoadedUniverseArtifact,
    limits: ValidationLimits,
    frozen: Option<Vec<retained::FrozenDependency>>,
    current: Option<(super::ResolvedBuildPlan, crate::modules::package_executable::CheckClosure)>,
}

impl<'a> RetainedPackageCheck<'a> {
    pub fn new(universe: &'a LoadedUniverseArtifact, limits: ValidationLimits) -> Self {
        Self {
            universe,
            limits,
            current: None,
            frozen: None,
        }
    }

    pub fn check(&mut self, plan: &ValidatedBuildPlan) -> Result<super::CheckDisposition, PlanExecutionError> {
        let request = plan.plan();
        if !eligible_check(request) {
            check_package(plan, self.universe, &self.limits)?;
            return Ok(super::CheckDisposition::Cold);
        }
        // Realization reopens and authenticates mutable inputs. The closure
        // compares the complete bytes, including bytes outside section digests.
        let graph = realize_graph(plan, self.universe, &self.limits)?;
        if let Some((previous, closure)) = &mut self.current
            && previous == request
            && closure.matches(&graph, self.universe)
        {
            return Ok(closure.check(self.universe, &self.limits)?);
        }
        let mut candidate = crate::modules::package_executable::CheckClosure::admit(&graph, self.universe, &self.limits)?;
        let disposition = candidate.check(self.universe, &self.limits)?;
        self.frozen = None;
        self.current = Some((request.clone(), candidate));
        Ok(disposition)
    }
}

pub fn check_package(plan: &ValidatedBuildPlan, universe: &LoadedUniverseArtifact, limits: &ValidationLimits) -> Result<(), PlanExecutionError> {
    crate::perf_span_result!(
        telos_observability::PerfPhase::PackageCheck,
        || {
            let graph = crate::perf_span_result!(
                telos_observability::PerfPhase::PackageGraphRealization,
                || realize_graph(plan, universe, limits),
                |_| telos_observability::PerfOutcome::OtherFailure,
            )?;
            check_package_from_resolved_graph(graph, universe, limits)?;
            Ok(())
        },
        |_| telos_observability::PerfOutcome::OtherFailure,
    )
}

/// Semantically checks the plan's root package, returning early without root
/// semantic capture when a prior validated package artifact in `state_dir`
/// proves exact semantic freshness.
pub fn check_package_with_state(
    plan: &ValidatedBuildPlan,
    universe: &LoadedUniverseArtifact,
    limits: &ValidationLimits,
    state_dir: &Path,
) -> Result<(), PlanExecutionError> {
    check_package_with_state_impl(plan, universe, limits, state_dir, false)
}

/// Experimental changed-source structural prior acquisition. An exact hit
/// behaves like `check_package_with_state`; edited source may reuse admitted
/// structural query values but must still be checked. Kept opt-in because the
/// additional admission cost exceeded the saved semantic work in the focused
/// Ecom debug measurement. Not used by the default Archon check path.
pub fn check_package_with_state_and_prior_reuse(
    plan: &ValidatedBuildPlan,
    universe: &LoadedUniverseArtifact,
    limits: &ValidationLimits,
    state_dir: &Path,
) -> Result<(), PlanExecutionError> {
    check_package_with_state_impl(plan, universe, limits, state_dir, true)
}

fn check_package_with_state_impl(
    plan: &ValidatedBuildPlan,
    universe: &LoadedUniverseArtifact,
    limits: &ValidationLimits,
    state_dir: &Path,
    allow_changed_sources: bool,
) -> Result<(), PlanExecutionError> {
    crate::perf_span_result!(
        telos_observability::PerfPhase::PackageCheck,
        || {
            let graph = crate::perf_span_result!(
                telos_observability::PerfPhase::PackageGraphRealization,
                || realize_graph(plan, universe, limits),
                |_| telos_observability::PerfOutcome::OtherFailure,
            )?;
            let resolved = plan.plan();
            if let Some(root) = resolved.project(resolved.root)
                && let ProjectInputAuthority::Source(source) = &root.input
                && crate::modules::testing_framework_authority::framework_for_source(&root.package.name, root.package.namespace.as_str(), &source.source_root)
                    .is_none()
            {
                let options = PackageBuildOptions::default();
                let (profile, dependencies) = package_incremental_inputs(plan, &graph.dependency_artifacts, universe, &options, source);
                let request = crate::incremental::BuildRequest {
                    package_root: &source.source_root,
                    package_name: root.package.name.clone(),
                    package_namespace: Some(root.package.namespace.to_string()),
                    package_version: root.package.version.clone(),
                    profile,
                    state_dir,
                    projection: None,
                    dependencies: &dependencies,
                    force_cold: false,
                    producer_override: None,
                };
                let dep_slices = graph.dependency_artifacts.as_slices();
                use crate::incremental::SemanticPrior;
                let prior = crate::incremental::IncrementalBuilder.probe_semantic_prior_impl(&request, allow_changed_sources, |manifest, bytes| {
                    let load = if allow_changed_sources {
                        crate::modules::package_executable::load_package_telosc_for_prior_reuse
                    } else {
                        crate::modules::package_executable::load_package_telosc_from_slices
                    };
                    let loaded = load(bytes, universe, &dep_slices, limits).map_err(|error| error.to_string())?;
                    if loaded.admitted_source_digest() != Some(manifest.source_digest) {
                        return Err("prior package source provenance disagrees with its source manifest".into());
                    }
                    match &loaded.identity {
                        telos_type_meta::identity::StableProjectRef::Package { package, version, .. }
                            if package.as_ref() == root.package.name.as_str() && version.as_ref() == root.package.version.as_str() => {}
                        _ => return Err("prior package identity disagrees with check root".into()),
                    }
                    Ok(loaded)
                });
                match prior {
                    Ok(SemanticPrior::Fresh(_)) => return Ok(()),
                    Ok(SemanticPrior::ChangedSources(loaded)) => {
                        crate::modules::package_executable::check_incremental_package_from_resolved_graph(graph, universe, limits, &loaded)?;
                        return Ok(());
                    }
                    _ => {}
                }
            }
            check_package_from_resolved_graph(graph, universe, limits)?;
            Ok(())
        },
        |_| telos_observability::PerfOutcome::OtherFailure,
    )
}

/// Semantically analyzes the plan's root package and returns its retained
/// [`PackageCompilerImage`] without freezing a root `.telosc` artifact or
/// executing source initializers.
pub fn analyze_package(
    plan: &ValidatedBuildPlan,
    universe: &LoadedUniverseArtifact,
    limits: &ValidationLimits,
) -> Result<PackageCompilerImage, PlanExecutionError> {
    let graph = realize_graph(plan, universe, limits)?;
    Ok(analyze_package_from_resolved_graph(graph, universe, limits)?)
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
pub fn document_package(
    plan: &ValidatedBuildPlan,
    universe: &LoadedUniverseArtifact,
    limits: &ValidationLimits,
) -> Result<PackageDocumentation, PlanExecutionError> {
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
                let (art_digest, iface_digest) = {
                    let view = TeloscContainerView::parse(&bytes, limits).map_err(TeloscArtifactError::from)?;
                    if view.header().artifact_digest != artifact.digest {
                        return Err(PlanExecutionError::ArtifactDigestMismatch {
                            package: node.package.name.clone(),
                        });
                    }
                    (view.header().artifact_digest, view.header().interface_digest)
                };
                dependency_artifacts.push(crate::modules::package_executable::SharedDependencyArtifact::new(
                    bytes,
                    art_digest,
                    iface_digest,
                ));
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

    let test_target_role = Some(match &plan.request.target.target {
        super::plan::RequestedTarget::Package | super::plan::RequestedTarget::Library | super::plan::RequestedTarget::LibraryUnit => {
            telos_compiler_artifact::test_catalog_v2::TestTargetRoleV2::LibraryUnit
        }
        super::plan::RequestedTarget::Binary(name) | super::plan::RequestedTarget::BinaryUnit(name) => {
            telos_compiler_artifact::test_catalog_v2::TestTargetRoleV2::BinaryUnit(name.0.clone())
        }
        super::plan::RequestedTarget::Test(name) => telos_compiler_artifact::test_catalog_v2::TestTargetRoleV2::Integration(name.0.clone()),
        super::plan::RequestedTarget::Example(name) => telos_compiler_artifact::test_catalog_v2::TestTargetRoleV2::Example(name.0.clone()),
        super::plan::RequestedTarget::Bench(name) => telos_compiler_artifact::test_catalog_v2::TestTargetRoleV2::Bench(name.0.clone()),
    });
    Ok(ResolvedPackageGraph {
        specs,
        root: plan.root.index(),
        dependency_artifacts: crate::modules::package_executable::DependencyArtifactSet::new(dependency_artifacts),
        test_target_role,
        compile_mode: plan.configuration.compile_mode,
    })
}
