//! Source-backed capture of package-owned semantic products over a loaded artifact base.

use super::canonical_artifact::LoadedUniverseArtifact;
use super::compile::{
    DiscoveryPurpose, ProgramCompileError, ProgramSemanticDiagnostics, discover_reachable_dependencies_with_purpose, link_analyze_finalize_for_package_image,
    link_and_analyze_for_verification,
};
use super::package_identity::package_source_digest;
use super::telosc_compiler_wire::{ComposedArtifactSemanticBase, StagedTeloscCompilerWire};
use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;
use std::sync::Arc;
use telos_compiler_artifact::header::TeloscHeaderV2;
use telos_compiler_artifact::identity::{PackageIdentityAbi, package_identity_fingerprint};
use telos_compiler_artifact::limits::ValidationLimits;
use telos_modules::{
    CanonicalExternalModuleWorld, ExternalModuleAuthority, FilesystemSourceProvider, ModuleId, ModuleLinker, ModulePath, ModuleResolutionError, ModuleResolver,
    ProjectUniverse, ResolvedProject, ResolverGeneration, SourceError, SourceId, SourceProvider, SourceUnit, TrustedPackageResolver,
};
use telos_semantic::artifact::projection::ArtifactProjectionScope;
use telos_semantic::canonical_image::{
    CanonicalDependencyFingerprints, CanonicalSemanticQueryImage, CanonicalSemanticWorldId, aggregate_dependency_fingerprints_scoped,
};
use telos_semantic::metadata::stable_identity::{StableIdentityContext, to_stable_project_with_context};
use telos_semantic::snapshot::SemanticSnapshot;
use telos_type_meta::identity::StableProjectRef;
use thiserror::Error;

/// A package's owned semantic products captured over one immutable artifact base.
pub struct PackageCompilerImage {
    /// Resolved project owner in `projects`.
    pub project: telos_modules::ResolvedProjectId,
    /// Stable, path-free identity used when this package is published.
    pub identity: StableProjectRef,
    /// Exact set of modules owned by the package artifact.
    pub scope: ArtifactProjectionScope,
    /// Project registry used to resolve stable module and project references.
    pub projects: Arc<ProjectUniverse>,
    /// Source-free linked module authority for the package-owned modules.
    pub modules: Arc<CanonicalExternalModuleWorld>,
    /// Executable linked package program.
    pub linked: Arc<telos_modules::ExecutableLinkedProgram>,
    /// Completed semantic snapshot for package compilation.
    pub snapshot: Arc<SemanticSnapshot>,
    /// Frozen package-owned semantic query products.
    pub queries: Arc<CanonicalSemanticQueryImage>,
    /// Owned query fingerprints and immutable external dependency evidence.
    pub dependency_fingerprints: Arc<CanonicalDependencyFingerprints>,
    /// Compiler-owned documentation for the package-owned modules.
    pub documentation: Arc<telos_semantic::documentation::DocumentationIndex>,
    /// Immutable external module authority used during this capture.
    pub external: Arc<dyn ExternalModuleAuthority>,
    /// Path-free digest of all package-owned module paths and source text.
    pub source_digest: telos_compiler_artifact::ArtifactDigest,
    pub(crate) entry: ModuleId,
    pub(crate) sources: BTreeMap<ModuleId, Arc<telos_modules::source::ParsedModuleUnit>>,
    /// Incremental evidence captured from the package semantic session under
    /// the publishing identity scope; its producer is zero until stamped.
    pub(crate) incremental_graph: Arc<telos_semantic::incremental::IncrementalQueryGraphV1>,
    pub(crate) identity_external_projects: Vec<StableProjectRef>,
    base_header: Arc<TeloscHeaderV2>,
    pub(crate) certified_wrappers: BTreeMap<telos_semantic::identity::CallableId, super::semantic_lowering::CertifiedWrapperLoweringEntry>,
    pub(crate) compile_mode: crate::compiler::attributes::CompileMode,
    /// Keeps the composed external artifact authorities alive with this image.
    _base: Arc<ComposedArtifactSemanticBase>,
    availability: Arc<telos_modules::AvailabilityContract>,
}

/// A package whose native project graph was resolved before capture.
#[derive(Clone)]
pub(crate) struct ResolvedPackageRoot {
    /// Complete native project graph, including the package itself.
    pub(crate) projects: telos_modules::ProjectUniverse,
    /// The package to capture within `projects`.
    pub(crate) project: telos_modules::ResolvedProjectId,
    /// Exact package name used for the published identity.
    pub(crate) package_name: String,
    /// Exact package version used for the published identity.
    pub(crate) package_version: String,
    /// Project-relative entry module.
    pub(crate) entry_path: ModulePath,
    /// Directory holding the package source tree.
    pub(crate) source_root: std::path::PathBuf,
}

/// What a package capture must retain once semantic validation has passed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum PackageCaptureMode {
    /// Validate only: no documentation, incremental graph, or retained image.
    CheckOnly,
    /// Retain the complete compiler image for lowering, freezing, or resume.
    CompilerImage,
}

impl PackageCaptureMode {
    fn semantic_product_request(self) -> telos_semantic::request::SemanticProductRequest {
        match self {
            Self::CheckOnly => telos_semantic::request::SemanticProductRequest::check_minimal(),
            Self::CompilerImage => telos_semantic::request::SemanticProductRequest::canonical_compiler_image(),
        }
    }
}

/// A successful source generation and an optional live working session.
/// An unsuccessful update drops its working state before it can be reused.
#[derive(Default)]
pub(crate) struct CheckRevision {
    pub(super) successful: Option<super::compile::DiscoveredProgramClosure>,
    pub(super) working: Option<telos_semantic::SemanticWorkspaceSession>,
    pub(crate) disposition: super::package_executable::CheckDisposition,
}

fn discover_package_sources_with_purpose(
    projects: &telos_modules::ProjectUniverse,
    project: telos_modules::ResolvedProjectId,
    entry: ModuleId,
    source_root: std::path::PathBuf,
    external_modules: Arc<dyn ExternalModuleAuthority>,
    purpose: DiscoveryPurpose,
) -> Result<super::compile::DiscoveredProgramClosure, PackageCompilerImageError> {
    let provider = PackageOwnedSourceProvider {
        project,
        source_root,
        filesystem: FilesystemSourceProvider::new(),
    };
    let mut module_resolver = ModuleResolver::with_external_modules(projects, &provider, external_modules);
    let mut pending = vec![entry.clone(), ModuleId::resolved(project, ModulePath::root())];
    pending.sort_unstable();
    pending.dedup();
    Ok(crate::perf_span_result!(
        telos_observability::PerfPhase::SourceDiscovery,
        || {
            discover_reachable_dependencies_with_purpose(
                &mut module_resolver,
                projects,
                BTreeMap::new(),
                BTreeMap::new(),
                BTreeMap::new(),
                pending,
                None,
                purpose,
            )
        },
        |_| telos_observability::PerfOutcome::OtherFailure,
    )?)
}

fn discover_package_sources(
    projects: &telos_modules::ProjectUniverse,
    project: telos_modules::ResolvedProjectId,
    entry: ModuleId,
    source_root: std::path::PathBuf,
    external_modules: Arc<dyn ExternalModuleAuthority>,
) -> Result<super::compile::DiscoveredProgramClosure, PackageCompilerImageError> {
    discover_package_sources_with_purpose(projects, project, entry, source_root, external_modules, DiscoveryPurpose::PublishPackage)
}

impl ResolvedPackageRoot {
    pub(super) fn discover(&self, base: &ComposedArtifactSemanticBase) -> Result<super::compile::DiscoveredProgramClosure, PackageCompilerImageError> {
        let entry = ModuleId::resolved(self.project, self.entry_path.clone());
        discover_package_sources(&self.projects, self.project, entry, self.source_root.clone(), base.modules().clone())
    }

    /// Raw byte-inventory BLAKE3 check replacing a second AST parse in `CheckClosure::resume`.
    pub(super) fn same_raw_sources(&self, prior: &super::compile::DiscoveredProgramClosure) -> bool {
        let mut known_files = std::collections::HashSet::with_capacity(prior.sources.len());
        for unit in prior.sources.values() {
            let Some(loc) = &unit.source else {
                return false;
            };
            let Ok(bytes) = std::fs::read(&loc.display_path) else {
                return false;
            };
            if blake3::hash(&bytes) != blake3::hash(unit.text.as_bytes()) {
                return false;
            }
            if let Ok(canon) = loc.display_path.canonicalize() {
                known_files.insert(canon);
            } else {
                known_files.insert(loc.display_path.clone());
            }
        }
        let mut stack = vec![self.source_root.clone()];
        let mut discovered_telos_files = 0usize;
        while let Some(dir) = stack.pop() {
            let Ok(entries) = std::fs::read_dir(&dir) else {
                return false;
            };
            for entry in entries {
                let Ok(entry) = entry else {
                    return false;
                };
                let path = entry.path();
                if path.is_dir() {
                    stack.push(path);
                } else if path.extension().and_then(|e| e.to_str()) == Some("telos") {
                    let canon = path.canonicalize().unwrap_or(path);
                    if !known_files.contains(&canon) {
                        return false;
                    }
                    discovered_telos_files += 1;
                }
            }
        }
        discovered_telos_files <= known_files.len()
    }
}

impl super::compile::DiscoveredProgramClosure {
    fn same_graph(&self, current: &Self) -> bool {
        self.resolved == current.resolved
            && self.sources.len() == current.sources.len()
            && current
                .sources
                .iter()
                .all(|(id, unit)| self.sources.get(id).is_some_and(|prior| unit.kind == prior.kind && unit.source == prior.source))
    }

    pub(super) fn same_inputs(&self, current: &Self) -> bool {
        self.same_graph(current) && current.sources.iter().all(|(id, source)| source.text == self.sources[id].text)
    }
}

/// Seed for constructing a package's semantic workspace session.
pub(crate) enum PackageSemanticSessionSeed<'a> {
    Retained {
        state: &'a mut CheckRevision,
        sources: &'a super::compile::DiscoveredProgramClosure,
        cancel: &'a telos_semantic::db::CancellationToken,
    },
    Cold,
    Resumed {
        prior_queries: &'a telos_semantic::canonical_image::CanonicalSemanticQueryImage,
        prior_world: &'a telos_semantic::canonical_image::CanonicalSemanticWorldId,
        type_store: Arc<telos_semantic::types::store::TypeStore>,
        static_values: Arc<telos_semantic::static_value::StaticValueStore>,
        prior_modules: &'a CanonicalExternalModuleWorld,
        incremental_graph: Option<&'a telos_semantic::incremental::IncrementalQueryGraphV1>,
    },
}

/// Incremental query stats collected from a resumed package capture.
#[derive(Debug, Default)]
pub(crate) struct PackageIncrementalCaptureStats {
    pub(crate) queries_recomputed: BTreeMap<telos_semantic::db::QueryKind, usize>,
    pub(crate) queries_revalidated: BTreeMap<telos_semantic::db::QueryKind, usize>,
    pub(crate) queries_reused: BTreeMap<telos_semantic::db::QueryKind, usize>,
    pub(crate) queries_retired: BTreeMap<telos_semantic::db::QueryKind, usize>,
    pub(crate) provider_invocations: BTreeMap<telos_semantic::db::QueryKind, u64>,
    pub(crate) provider_wall_time_ns: BTreeMap<telos_semantic::db::QueryKind, u64>,
    pub(crate) time_before_reuse_ns: BTreeMap<telos_semantic::db::QueryKind, u64>,
    pub(crate) invalidation_reasons: telos_semantic::db::InvalidationReasonCounts,
    pub(crate) warm_start_rejection: Option<String>,
}

fn query_kind_counts<'a>(keys: impl IntoIterator<Item = &'a telos_semantic::db::QueryKey>) -> BTreeMap<telos_semantic::db::QueryKind, usize> {
    let mut counts = BTreeMap::new();
    for key in keys {
        *counts.entry(key.kind()).or_default() += 1;
    }
    counts
}

impl PackageCompilerImage {
    /// Captures a project over the already-loaded Universe artifact.
    ///
    /// Source reads are limited to `project_root`; Universe modules and semantic
    /// products come from `universe`. Package dependencies must already be part
    /// of the composed artifact base; this entry point composes the Universe-only
    /// base and therefore accepts projects whose external authority is Universe.
    pub fn capture_from_universe(
        project_root: impl AsRef<Path>,
        universe: &LoadedUniverseArtifact,
        limits: &ValidationLimits,
    ) -> Result<Self, PackageCompilerImageError> {
        let mut allocations = telos_type_meta::allocation::AllocationBudget::new(usize::try_from(limits.max_total_allocation_bytes).unwrap_or(usize::MAX));
        let resolver = NoPackageResolver;
        let base =
            StagedTeloscCompilerWire::compose_artifact_semantic_base(Vec::new(), Arc::clone(&universe.formal_image), &resolver, limits, &mut allocations)
                .map_err(|error| PackageCompilerImageError::ArtifactBase(error.to_string()))?;
        let mut image = Self::capture_from_base(
            project_root.as_ref(),
            Arc::new(base),
            Arc::new(universe.header().clone()),
            Arc::clone(universe.availability()),
            limits,
        )?;
        if let Some(exec) = universe.executable() {
            image.set_certified_wrappers(exec.wrapper_authority());
        }
        Ok(image)
    }

    pub(crate) fn set_certified_wrappers(&mut self, authority: crate::artifact::validate::AuthenticatedWrapperAuthority<'_>) {
        self.certified_wrappers.clear();
        for (certificate, shape) in authority.certificates() {
            if let (Ok(wrapper), Ok(delegated_callable)) = (
                crate::artifact::semantic_materialize::materialize_runtime_intrinsic_callable(&certificate.callable),
                crate::artifact::semantic_materialize::materialize_runtime_intrinsic_callable(&certificate.delegated_callable),
            ) {
                self.certified_wrappers.insert(
                    wrapper,
                    super::semantic_lowering::CertifiedWrapperLoweringEntry {
                        certificate,
                        delegated_callable,
                        shape,
                    },
                );
            }
        }
    }

    pub(crate) fn capture_from_base(
        project_root: &Path,
        base: Arc<ComposedArtifactSemanticBase>,
        base_header: Arc<TeloscHeaderV2>,
        availability: Arc<telos_modules::AvailabilityContract>,
        limits: &ValidationLimits,
    ) -> Result<Self, PackageCompilerImageError> {
        let manifest_path = project_root.to_path_buf();
        let mut project_universe = base.projects().as_ref().clone();
        // A published package is numbered by its package identity, the id it
        // takes when loaded as an artifact.
        let project = project_universe.load_root(&manifest_path).map_err(ProgramCompileError::Project)?;
        let resolved_project = project_universe
            .get_project(project)
            .ok_or_else(|| PackageCompilerImageError::Project("loaded package project was not registered".into()))?;
        let manifest = resolved_project
            .manifest
            .as_ref()
            .ok_or_else(|| PackageCompilerImageError::Project("package publication requires a validated project manifest".into()))?;
        let package_name = manifest.name.clone();
        let package_version = manifest
            .version
            .as_deref()
            .ok_or_else(|| PackageCompilerImageError::Project("package publication requires a version".into()))?
            .to_owned();
        let entry_path = resolved_project.entry.clone().unwrap_or_else(telos_modules::ModulePath::root);
        let source_root = resolved_project.source_root.clone();
        Self::capture_from_resolved_root(
            ResolvedPackageRoot {
                projects: project_universe,
                project,
                package_name,
                package_version,
                entry_path,
                source_root,
            },
            base,
            base_header,
            availability,
            limits,
        )
    }

    /// Captures a package whose project graph the caller has already resolved.
    ///
    /// No manifest is read and no dependency is resolved here: `root.projects`
    /// is the complete native graph and `root.project` is the package to
    /// capture. [`Self::capture_from_base`] and the toolchain plan executor
    /// both reach this body, so both produce the same image for the same graph.
    pub(crate) fn capture_from_resolved_root(
        root: ResolvedPackageRoot,
        base: Arc<ComposedArtifactSemanticBase>,
        base_header: Arc<TeloscHeaderV2>,
        availability: Arc<telos_modules::AvailabilityContract>,
        limits: &ValidationLimits,
    ) -> Result<Self, PackageCompilerImageError> {
        let (image, _) = Self::capture_from_resolved_root_with_seed(root, base, base_header, availability, limits, PackageSemanticSessionSeed::Cold)?;
        Ok(image)
    }

    pub(crate) fn capture_from_resolved_root_with_seed(
        root: ResolvedPackageRoot,
        base: Arc<ComposedArtifactSemanticBase>,
        base_header: Arc<TeloscHeaderV2>,
        availability: Arc<telos_modules::AvailabilityContract>,
        limits: &ValidationLimits,
        session_seed: PackageSemanticSessionSeed<'_>,
    ) -> Result<(Self, PackageIncrementalCaptureStats), PackageCompilerImageError> {
        Self::capture_from_resolved_root_with_seed_in_mode(
            root,
            base,
            base_header,
            availability,
            limits,
            session_seed,
            crate::compiler::attributes::CompileMode::Debug,
        )
    }

    pub(crate) fn capture_from_resolved_root_with_seed_in_mode(
        root: ResolvedPackageRoot,
        base: Arc<ComposedArtifactSemanticBase>,
        base_header: Arc<TeloscHeaderV2>,
        availability: Arc<telos_modules::AvailabilityContract>,
        limits: &ValidationLimits,
        session_seed: PackageSemanticSessionSeed<'_>,
        compile_mode: crate::compiler::attributes::CompileMode,
    ) -> Result<(Self, PackageIncrementalCaptureStats), PackageCompilerImageError> {
        let (image, stats) = Self::capture_resolved_root_in_mode(
            root,
            base,
            base_header,
            availability,
            limits,
            session_seed,
            PackageCaptureMode::CompilerImage,
            compile_mode,
        )?;
        let image = image.ok_or_else(|| PackageCompilerImageError::SemanticImage("compiler-image capture produced no image".into()))?;
        Ok((image, stats))
    }

    /// Semantically validates a resolved package root for `CheckOnly`.
    ///
    /// Runs the same discovery, linking, analysis, query-terminal and
    /// owned-error rejection as [`Self::capture_from_resolved_root`], but
    /// requests only the check-required semantic products and never builds
    /// package documentation, the portable incremental graph, or an image.
    #[allow(dead_code)]
    pub(crate) fn check_resolved_root(
        root: ResolvedPackageRoot,
        base: Arc<ComposedArtifactSemanticBase>,
        base_header: Arc<TeloscHeaderV2>,
        availability: Arc<telos_modules::AvailabilityContract>,
        limits: &ValidationLimits,
    ) -> Result<(), PackageCompilerImageError> {
        Self::check_resolved_root_with_seed(root, base, base_header, availability, limits, PackageSemanticSessionSeed::Cold)
    }

    pub(crate) fn check_resolved_root_with_seed(
        root: ResolvedPackageRoot,
        base: Arc<ComposedArtifactSemanticBase>,
        base_header: Arc<TeloscHeaderV2>,
        availability: Arc<telos_modules::AvailabilityContract>,
        limits: &ValidationLimits,
        session_seed: PackageSemanticSessionSeed<'_>,
    ) -> Result<(), PackageCompilerImageError> {
        Self::check_resolved_root_with_seed_in_mode(
            root,
            base,
            base_header,
            availability,
            limits,
            session_seed,
            crate::compiler::attributes::CompileMode::Debug,
        )
    }

    pub(crate) fn check_resolved_root_with_seed_in_mode(
        root: ResolvedPackageRoot,
        base: Arc<ComposedArtifactSemanticBase>,
        base_header: Arc<TeloscHeaderV2>,
        availability: Arc<telos_modules::AvailabilityContract>,
        limits: &ValidationLimits,
        session_seed: PackageSemanticSessionSeed<'_>,
        compile_mode: crate::compiler::attributes::CompileMode,
    ) -> Result<(), PackageCompilerImageError> {
        Self::capture_resolved_root_in_mode(
            root,
            base,
            base_header,
            availability,
            limits,
            session_seed,
            PackageCaptureMode::CheckOnly,
            compile_mode,
        )
        .map(|_| ())
    }

    /// Shared capture body. Returns `None` only for [`PackageCaptureMode::CheckOnly`].
    #[allow(clippy::too_many_arguments)]
    fn capture_resolved_root_in_mode(
        root: ResolvedPackageRoot,
        base: Arc<ComposedArtifactSemanticBase>,
        base_header: Arc<TeloscHeaderV2>,
        availability: Arc<telos_modules::AvailabilityContract>,
        limits: &ValidationLimits,
        session_seed: PackageSemanticSessionSeed<'_>,
        mode: PackageCaptureMode,
        compile_mode: crate::compiler::attributes::CompileMode,
    ) -> Result<(Option<Self>, PackageIncrementalCaptureStats), PackageCompilerImageError> {
        let product_request = mode.semantic_product_request();
        let ResolvedPackageRoot {
            projects: project_universe,
            project,
            package_name,
            package_version,
            entry_path,
            source_root: package_source_root,
        } = root;
        let entry = ModuleId::resolved(project, entry_path);
        let projects = Arc::new(project_universe);

        let external_modules: Arc<dyn ExternalModuleAuthority> = base.modules().clone();
        let fresh;
        let discovered = match &session_seed {
            PackageSemanticSessionSeed::Retained { sources, .. } => *sources,
            _ => {
                fresh = discover_package_sources(&projects, project, entry.clone(), package_source_root, Arc::clone(&external_modules))?;
                &fresh
            }
        };
        let runtime_modules = discovered.interfaces.keys().cloned().collect::<BTreeSet<_>>();
        if runtime_modules.is_empty()
            || runtime_modules
                .iter()
                .any(|module| module.project != telos_modules::ProjectIdentity::Resolved(project))
        {
            return Err(PackageCompilerImageError::Project(
                "package discovery did not produce a nonempty package-owned module set".into(),
            ));
        }
        let scope = ArtifactProjectionScope::new(runtime_modules.iter().cloned());

        let linker = ModuleLinker::new(Arc::clone(&projects), discovered.interfaces.clone()).with_external_modules(external_modules.clone());
        if let Some(universe_snapshot) = base.universe_snapshot() {
            telos_semantic::prelude::PreludeTypeMap::initialize_from_snapshot(universe_snapshot);
        } else {
            return Err(PackageCompilerImageError::ArtifactBase(
                "composed package base has no Universe semantic generation".into(),
            ));
        }
        let mut capture_stats = PackageIncrementalCaptureStats::default();
        let mut revision = None;
        let mut module_update = None;
        let (mut semantic_session, prior_queries_for_stats) = match session_seed {
            PackageSemanticSessionSeed::Retained { state, cancel, .. } => {
                use super::package_executable::CheckDisposition;
                let same_graph = state.successful.as_ref().is_some_and(|old| old.same_graph(discovered));
                if state.successful.as_ref().is_some_and(|old| old.same_inputs(discovered)) {
                    state.disposition = CheckDisposition::Exact;
                    return Ok((None, capture_stats));
                }
                let new_session = || {
                    base.semantic_session(telos_semantic::identity::WorkspaceId::from_raw(1))
                        .map(|session| session.with_product_request(product_request))
                        .map_err(|error| PackageCompilerImageError::SemanticImage(error.to_string()))
                };
                let working = state.working.take().filter(|_| same_graph);
                let resumed = working.is_some();
                let mut session = match working {
                    Some(session) => session,
                    None => new_session()?,
                };
                // Ordinary discovery remains the oracle. Any disagreement about
                // ownership, imports or interfaces takes the ordinary cold path.
                let candidate = session
                    .module_session_mut()
                    .apply_resolved_package_sources(&projects, project, &discovered.sources);
                if let Ok(update) = candidate
                    && update.blocked_modules.is_empty()
                    && update.diagnostics.values().all(Vec::is_empty)
                    && session.module_session().resolved_imports() == &discovered.resolved
                    && update.interfaces.len() == discovered.interfaces.len()
                    && discovered
                        .interfaces
                        .iter()
                        .all(|(id, interface)| update.interfaces.get(id).is_some_and(|row| row.as_ref() == interface))
                {
                    module_update = Some(update);
                    state.disposition = if resumed { CheckDisposition::Updated } else { CheckDisposition::Initialized };
                } else {
                    state.disposition = CheckDisposition::Cold;
                    session = new_session()?;
                }
                revision = Some((state, cancel));
                (session.with_query_budget(super::compile::package_semantic_query_budget()), None)
            }
            PackageSemanticSessionSeed::Cold => (
                crate::perf_span_result!(
                    telos_observability::PerfPhase::SemanticSessionInit,
                    || {
                        base.semantic_session(telos_semantic::identity::WorkspaceId::from_raw(1))
                            .map_err(|error| PackageCompilerImageError::SemanticImage(error.to_string()))
                    },
                    |_| telos_observability::PerfOutcome::OtherFailure,
                )?
                .with_product_request(product_request)
                .with_query_budget(super::compile::package_semantic_query_budget()),
                None,
            ),
            PackageSemanticSessionSeed::Resumed {
                prior_queries,
                prior_world,
                type_store,
                static_values,
                prior_modules,
                incremental_graph,
            } => {
                let deleted_modules = prior_modules
                    .linked()
                    .modules
                    .keys()
                    .filter(|module| !runtime_modules.contains(*module))
                    .cloned()
                    .collect::<Vec<_>>();
                let external_seed = telos_semantic::ExternalSemanticSessionSeed::from_validated_authorities(
                    Arc::clone(base.modules()),
                    Arc::clone(base.query_catalogue()),
                    type_store,
                    static_values,
                )
                .map_err(|error| PackageCompilerImageError::SemanticImage(error.to_string()))?;
                match telos_semantic::SemanticWorkspaceSession::resume_external_artifact_base(
                    telos_semantic::identity::WorkspaceId::from_raw(1),
                    Arc::new(external_seed),
                    prior_queries,
                    prior_world,
                    &deleted_modules,
                ) {
                    Ok(mut session) => {
                        session = session
                            .with_product_request(product_request)
                            .with_query_budget(super::compile::package_semantic_query_budget());
                        if let Some(previous) = incremental_graph {
                            session.db_mut().begin_incremental_revision(Arc::new(previous.clone()));
                        }
                        (session, Some(prior_queries))
                    }
                    Err(rejected) => {
                        capture_stats.warm_start_rejection = Some(rejected.to_string());
                        (
                            crate::perf_span_result!(
                                telos_observability::PerfPhase::SemanticSessionInit,
                                || {
                                    base.semantic_session(telos_semantic::identity::WorkspaceId::from_raw(1))
                                        .map_err(|error| PackageCompilerImageError::SemanticImage(error.to_string()))
                                },
                                |_| telos_observability::PerfOutcome::OtherFailure,
                            )?
                            .with_product_request(product_request)
                            .with_query_budget(super::compile::package_semantic_query_budget()),
                            None,
                        )
                    }
                }
            }
        };
        let (linked, snapshot) = crate::perf_span_result!(
            telos_observability::PerfPhase::Compilation,
            || {
                if let (Some(update), Some((_, cancel))) = (module_update, &revision) {
                    let semantic = Arc::new(linker.link_semantic(entry.clone(), &discovered.resolved)?);
                    let snapshot = crate::perf_span_result!(
                        telos_observability::PerfPhase::SemanticUpdate,
                        || semantic_session.update_executable_module_workspace(
                            update,
                            Arc::clone(&semantic),
                            super::compile::semantic_attribute_execution_mode(compile_mode),
                            cancel,
                        ),
                        |_| telos_observability::PerfOutcome::SemanticError,
                    )?
                    .snapshot;
                    let executable = super::compile::finalize_analyzed_link_with_availability(
                        &linker,
                        &semantic,
                        &snapshot,
                        &discovered.sources,
                        &runtime_modules,
                        Some(&availability),
                    )?;
                    return Ok::<_, ProgramCompileError>((executable, snapshot));
                }
                link_analyze_finalize_for_package_image(
                    &linker,
                    entry.clone(),
                    &discovered.resolved,
                    &discovered.sources,
                    &runtime_modules,
                    &mut semantic_session,
                    &availability,
                    compile_mode,
                )
            },
            |_| telos_observability::PerfOutcome::OtherFailure,
        )?;

        let source_digest = package_source_digest(project, discovered.sources.iter().map(|(module, source)| (module, source.text.as_ref())));
        let identity_external_projects = discovered
            .resolved
            .values()
            .filter(|module| module.project != telos_modules::ProjectIdentity::Resolved(project))
            .map(|module| module.project)
            .collect::<BTreeSet<_>>()
            .into_iter()
            .map(|project| to_stable_project_with_context(&project, &StableIdentityContext::new(projects.as_ref())))
            .collect::<Vec<_>>();
        let package_fingerprint = package_identity_fingerprint(
            &package_name,
            &package_version,
            source_digest,
            &identity_external_projects,
            &PackageIdentityAbi::from_header(&base_header),
        )
        .map_err(|error| PackageCompilerImageError::Identity(error.to_string()))?;
        let identity = StableProjectRef::Package {
            package: package_name.into(),
            version: package_version.into(),
            artifact_fingerprint: package_fingerprint,
        };
        let linked_modules = linked.as_program().modules.keys().cloned().collect::<BTreeSet<_>>();
        if linked_modules != runtime_modules {
            return Err(PackageCompilerImageError::ModuleWorld(
                "package linked module set differs from discovered package interfaces".into(),
            ));
        }
        let source_locations = discovered
            .sources
            .iter()
            .filter_map(|(module, source)| source.source.clone().map(|location| (module.clone(), location)))
            .collect::<BTreeMap<_, _>>();
        let topology = Arc::new(telos_modules::ModuleTopology::from_parts(
            ResolverGeneration(0),
            &projects,
            &discovered.interfaces,
            &source_locations,
        ));
        let interfaces = discovered
            .interfaces
            .iter()
            .map(|(module, interface)| (module.clone(), Arc::new(interface.clone())))
            .collect::<BTreeMap<_, _>>();
        let modules = Arc::new(
            CanonicalExternalModuleWorld::from_parts(Arc::new(linked.as_program().clone()), interfaces, topology)
                .map_err(PackageCompilerImageError::ModuleWorld)?,
        );
        let world_sources = discovered
            .sources
            .iter()
            .filter(|(module, _)| scope.owns_module(module))
            .map(|(module, source)| (module.clone(), Arc::<str>::from(source.text.as_ref())))
            .collect::<BTreeMap<_, _>>();
        let world_fingerprint = u64::from_le_bytes(source_digest.as_bytes()[..8].try_into().expect("digest prefix is 8 bytes"));
        let world = CanonicalSemanticWorldId::for_source_world(world_fingerprint, Arc::new(world_sources));
        let queries = Arc::new(crate::perf_span_result!(
            telos_observability::PerfPhase::PackageQueryFreeze,
            || {
                CanonicalSemanticQueryImage::freeze_scoped(semantic_session.db(), world, &snapshot, &modules, &scope, base.query_catalogue().as_ref())
                    .map_err(|error| PackageCompilerImageError::SemanticImage(error.to_string()))
            },
            |_| telos_observability::PerfOutcome::OtherFailure,
        )?);
        reject_owned_query_terminals(&queries)?;
        let dependency_fingerprints = Arc::new(crate::perf_span_result!(
            telos_observability::PerfPhase::PackageDependencyFingerprints,
            || {
                aggregate_dependency_fingerprints_scoped(semantic_session.db(), &snapshot, &queries, &scope, base.query_catalogue().as_ref())
                    .map_err(|error| PackageCompilerImageError::SemanticImage(error.to_string()))
            },
            |_| telos_observability::PerfOutcome::OtherFailure,
        )?);

        reject_owned_errors(&snapshot, &scope)?;
        #[cfg(feature = "perf-observability")]
        let collect_execution_metrics = telos_observability::PerfContext::current_thread().is_enabled() || prior_queries_for_stats.is_some();
        #[cfg(not(feature = "perf-observability"))]
        let collect_execution_metrics = prior_queries_for_stats.is_some();
        if collect_execution_metrics {
            capture_semantic_execution_metrics(semantic_session.db(), &mut capture_stats);
        }
        if mode == PackageCaptureMode::CheckOnly {
            if let Some((state, _)) = revision {
                if state.disposition != super::package_executable::CheckDisposition::Cold && semantic_session.module_session().generation() < 64 {
                    state.working = Some(semantic_session);
                }
            }
            return Ok((None, capture_stats));
        }
        let sources = discovered.sources.clone();
        let documentation = Arc::new(crate::perf_span!(telos_observability::PerfPhase::PackageDocumentation, || {
            telos_semantic::documentation::DocumentationIndex::build_from_sources(
                sources.iter().filter(|(module, _)| scope.owns_module(module)),
                snapshot.source_index(),
                snapshot.callable_signatures(),
            )
        },));
        let incremental_graph = Arc::new(crate::perf_span!(telos_observability::PerfPhase::PackageIncrementalGraph, || {
            telos_semantic::incremental::capture_incremental_graph(semantic_session.db(), projects.as_ref(), [0; 32])
        },));
        if let Some(prior_queries) = prior_queries_for_stats {
            capture_semantic_revision_statistics(semantic_session.db(), &queries, prior_queries, &mut capture_stats);
        }

        Ok((
            Some(Self {
                project,
                identity,
                scope,
                projects,
                modules,
                linked,
                snapshot,
                queries,
                dependency_fingerprints,
                documentation,
                external: external_modules,
                source_digest,
                entry,
                sources,
                incremental_graph,
                identity_external_projects,
                base_header,
                certified_wrappers: BTreeMap::new(),
                compile_mode,
                _base: base,
                availability,
            }),
            capture_stats,
        ))
    }

    pub(crate) fn base_header(&self) -> &Arc<TeloscHeaderV2> {
        &self.base_header
    }

    pub(crate) fn availability(&self) -> &Arc<telos_modules::AvailabilityContract> {
        &self.availability
    }
}

/// Outcome of verifying a single independent module's semantics without
/// building a publishable executable image or starting a VM.
pub struct VerifiedModuleCheckResult {
    pub entry: ModuleId,
    pub parsed: Arc<telos_modules::source::ParsedModuleUnit>,
    pub snapshot: Arc<SemanticSnapshot>,
    pub compile_mode: crate::compiler::attributes::CompileMode,
    pub guest_started: bool,
    pub discovered_modules: BTreeSet<ModuleId>,
}

/// Verifies a single module in isolation using `DiscoveryPurpose::VerifyIndependentModule`,
/// retaining its `SemanticSnapshot` and source index for post-check TelosDoc expectations.
pub(crate) fn verify_independent_module_semantics(
    mut root: ResolvedPackageRoot,
    entry_path: ModulePath,
    base: Arc<ComposedArtifactSemanticBase>,
    compile_mode: crate::compiler::attributes::CompileMode,
) -> Result<VerifiedModuleCheckResult, PackageCompilerImageError> {
    root.entry_path = entry_path.clone();
    let entry = ModuleId::resolved(root.project, entry_path);
    let projects = Arc::new(root.projects);
    let external_modules: Arc<dyn ExternalModuleAuthority> = base.modules().clone();
    let discovered = discover_package_sources_with_purpose(
        &projects,
        root.project,
        entry.clone(),
        root.source_root,
        Arc::clone(&external_modules),
        DiscoveryPurpose::VerifyIndependentModule { entry: entry.clone() },
    )?;
    let parsed = discovered
        .sources
        .get(&entry)
        .cloned()
        .ok_or_else(|| PackageCompilerImageError::Project("verified entry module was not loaded".into()))?;
    let linker = ModuleLinker::new(Arc::clone(&projects), discovered.interfaces.clone()).with_external_modules(external_modules);
    if let Some(universe_snapshot) = base.universe_snapshot() {
        telos_semantic::prelude::PreludeTypeMap::initialize_from_snapshot(universe_snapshot);
    } else {
        return Err(PackageCompilerImageError::ArtifactBase(
            "composed package base has no Universe semantic generation".into(),
        ));
    }
    let mut semantic_session = base
        .semantic_session(telos_semantic::identity::WorkspaceId::from_raw(1))
        .map_err(|error| PackageCompilerImageError::SemanticImage(error.to_string()))?
        .with_product_request(telos_semantic::request::SemanticProductRequest::canonical_compiler_image());
    let (_semantic, snapshot) = link_and_analyze_for_verification(
        &linker,
        entry.clone(),
        &discovered.resolved,
        &discovered.sources,
        &mut semantic_session,
        compile_mode,
    )?;
    let discovered_modules = discovered.interfaces.keys().cloned().collect();
    Ok(VerifiedModuleCheckResult {
        entry,
        parsed,
        snapshot,
        compile_mode,
        guest_started: false,
        discovered_modules,
    })
}

/// Convenience helper to verify a single module inside a package root against
/// a loaded Universe artifact without building a full package image.
pub fn verify_package_module_semantics(
    project_root: &Path,
    entry_path: ModulePath,
    universe: &LoadedUniverseArtifact,
    compile_mode: crate::compiler::attributes::CompileMode,
) -> Result<VerifiedModuleCheckResult, PackageCompilerImageError> {
    let limits = ValidationLimits::default();
    let mut allocations = telos_type_meta::allocation::AllocationBudget::new(usize::try_from(limits.max_total_allocation_bytes).unwrap_or(usize::MAX));
    let resolver = NoPackageResolver;
    let base = StagedTeloscCompilerWire::compose_artifact_semantic_base(Vec::new(), Arc::clone(&universe.formal_image), &resolver, &limits, &mut allocations)
        .map_err(|error| PackageCompilerImageError::ArtifactBase(error.to_string()))?;
    let mut project_universe = base.projects().as_ref().clone();
    let project = project_universe.load_root(project_root).map_err(ProgramCompileError::Project)?;
    let resolved_project = project_universe
        .get_project(project)
        .ok_or_else(|| PackageCompilerImageError::Project("loaded package project was not registered".into()))?;
    let manifest = resolved_project
        .manifest
        .as_ref()
        .ok_or_else(|| PackageCompilerImageError::Project("module verification requires a valid project manifest".into()))?;
    let package_name = manifest.name.clone();
    let package_version = manifest.version.as_deref().unwrap_or("0.0.0").to_owned();
    let source_root = resolved_project.source_root.clone();
    verify_independent_module_semantics(
        ResolvedPackageRoot {
            projects: project_universe,
            project,
            package_name,
            package_version,
            entry_path: entry_path.clone(),
            source_root,
        },
        entry_path,
        Arc::new(base),
        compile_mode,
    )
}

fn reject_owned_errors(snapshot: &Arc<SemanticSnapshot>, scope: &ArtifactProjectionScope) -> Result<(), PackageCompilerImageError> {
    let by_module = snapshot
        .diagnostics
        .iter()
        .filter(|(module, _)| scope.owns_module(module))
        .map(|(module, diagnostics)| (module.clone(), diagnostics.to_vec()))
        .collect::<BTreeMap<_, _>>();
    let has_errors = by_module
        .values()
        .flatten()
        .any(|diagnostic| diagnostic.severity == telos_semantic::DiagnosticSeverity::Error);
    if has_errors {
        return Err(ProgramCompileError::Semantic(ProgramSemanticDiagnostics {
            by_module,
            snapshot: Some(Arc::clone(snapshot)),
        })
        .into());
    }
    Ok(())
}

fn reject_owned_query_terminals(queries: &CanonicalSemanticQueryImage) -> Result<(), PackageCompilerImageError> {
    let terminals = &queries.census().terminal_diagnostics;
    if !terminals.is_empty() {
        let details = terminals
            .iter()
            .map(|(key, reason)| format!("{key:?}: {reason}"))
            .collect::<Vec<_>>()
            .join("; ");
        return Err(PackageCompilerImageError::SemanticImage(format!(
            "package capture rejected owned Failed/Blocked query products: {details}"
        )));
    }
    Ok(())
}

/// Source access restricted to one package owner during artifact capture.
struct PackageOwnedSourceProvider {
    project: telos_modules::ResolvedProjectId,
    source_root: std::path::PathBuf,
    filesystem: FilesystemSourceProvider,
}

impl SourceProvider for PackageOwnedSourceProvider {
    fn locate(&self, project: &ResolvedProject, path: &ModulePath) -> Result<SourceUnit, ModuleResolutionError> {
        if project.id != self.project {
            return Err(SourceError::CapabilityUnavailable {
                module: ModuleId::resolved(project.id, path.clone()),
            }
            .into());
        }
        self.filesystem.locate(project, path)
    }

    fn read(&self, source: &SourceId) -> Result<Arc<str>, SourceError> {
        let path = Path::new(&*source.0);
        let source_root = telos_modules::source::canonicalize_path(&self.source_root);
        if !path.starts_with(&source_root) {
            return Err(SourceError::NotFound(format!(
                "package capture denied source outside its owner: {}",
                path.display()
            )));
        }
        self.filesystem.read(source)
    }

    fn read_uncached(&self, source: &SourceId) -> Result<Arc<str>, SourceError> {
        let path = Path::new(&*source.0);
        let source_root = telos_modules::source::canonicalize_path(&self.source_root);
        if !path.starts_with(&source_root) {
            return Err(SourceError::NotFound(format!(
                "package capture denied source outside its owner: {}",
                path.display()
            )));
        }
        self.filesystem.read_uncached(source)
    }
}

struct NoPackageResolver;

impl TrustedPackageResolver for NoPackageResolver {
    fn package_authority_receipt(&self, _stable_project: &StableProjectRef) -> Option<telos_modules::ValidatedPackageAuthorityReceipt> {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn package_capture_rejects_foreign_dependency_source_before_parsing() {
        let temp = tempfile::tempdir().expect("temporary package roots");
        let own_root = write_project(temp.path(), "owner");
        let dependency_root = write_project(temp.path(), "dependency");
        let mut projects = ProjectUniverse::new();
        let owner = projects.load_root(&own_root).expect("load owner project");
        let dependency = projects.load_root(&dependency_root).expect("load local dependency project");
        let owner_source_root = projects.get_project(owner).expect("owner project").source_root.clone();
        let provider = PackageOwnedSourceProvider {
            project: owner,
            source_root: owner_source_root,
            filesystem: FilesystemSourceProvider::new(),
        };
        let mut resolver = ModuleResolver::new(&projects, &provider);

        let error = resolver
            .load_parsed(&ModuleId::resolved(dependency, ModulePath::root()))
            .expect_err("a missing external artifact must not fall back to dependency source");
        assert!(matches!(
            error,
            telos_modules::ModuleLoadError::Resolution(ModuleResolutionError::Source(SourceError::CapabilityUnavailable { .. }))
        ));
    }

    fn write_project(parent: &Path, name: &str) -> std::path::PathBuf {
        let root = parent.join(name);
        let source = root.join("src");
        std::fs::create_dir_all(&source).expect("create package source root");
        std::fs::write(
            root.join("Archon.toml"),
            format!("[package]\nname = \"{name}\"\nnamespace = \"{name}\"\nversion = \"0.1.0\"\n[lib]\n[[bin]]\nname = \"{name}\"\nentry = \"{name}.main\"\n"),
        )
        .expect("write project manifest");
        std::fs::write(source.join(".telos"), "expose .main\n").expect("write package descriptor");
        std::fs::write(source.join("main.telos"), "export value\nlet value = 1\n").expect("write dependency source");
        root
    }
}

/// Failures while capturing an owned package image over immutable artifacts.
#[derive(Debug, Error)]
pub enum PackageCompilerImageError {
    /// Source compilation or semantic linking failed.
    #[error(transparent)]
    Compile(#[from] ProgramCompileError),
    /// The composed external artifact base was invalid or incomplete.
    #[error("artifact base error: {0}")]
    ArtifactBase(String),
    /// Package identity inputs could not be computed.
    #[error("package identity error: {0}")]
    Identity(String),
    /// Package discovery or ownership was inconsistent.
    #[error("package image project error: {0}")]
    Project(String),
    /// Linked, interface, and topology module sets disagreed.
    #[error("package module world error: {0}")]
    ModuleWorld(String),
    /// Canonical semantic query or fingerprint publication failed.
    #[error("package semantic image error: {0}")]
    SemanticImage(String),
}

fn capture_semantic_execution_metrics(db: &telos_semantic::db::SemanticDb, capture_stats: &mut PackageIncrementalCaptureStats) {
    let metrics = db.metrics();
    capture_stats.provider_invocations = metrics.provider_invocations();
    capture_stats.provider_wall_time_ns = metrics.provider_wall_time_ns();
    capture_stats.time_before_reuse_ns = metrics.time_before_reuse_ns();
    capture_stats.invalidation_reasons = metrics.invalidation_reason_counts();
}

fn capture_semantic_revision_statistics(
    db: &telos_semantic::db::SemanticDb,
    queries: &CanonicalSemanticQueryImage,
    prior_queries: &CanonicalSemanticQueryImage,
    capture_stats: &mut PackageIncrementalCaptureStats,
) {
    let recomputed = db.revision_recomputed_keys().cloned().collect::<BTreeSet<_>>();
    let revalidated = db.revision_revalidated_keys().cloned().collect::<BTreeSet<_>>();
    let current = queries.entries().map(|(key, _)| key.clone()).collect::<BTreeSet<_>>();
    capture_stats.queries_recomputed = query_kind_counts(recomputed.iter());
    capture_stats.queries_revalidated = query_kind_counts(revalidated.iter());
    capture_stats.queries_reused = query_kind_counts(
        prior_queries
            .entries()
            .map(|(key, _)| key)
            .filter(|key| current.contains(*key) && !recomputed.contains(*key) && !revalidated.contains(*key)),
    );
    capture_stats.queries_retired = query_kind_counts(prior_queries.entries().map(|(key, _)| key).filter(|key| !current.contains(*key)));
}
