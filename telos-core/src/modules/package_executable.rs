//! Executable package artifacts: `slotmap.telosc` over `universe.telosc`.
//!
//! A full package artifact is the compiler-only package container
//! ([`super::package_artifact`]) plus one `EXECUTABLE` section holding the
//! portable bytecode of exactly the package-owned modules. Its lifecycle is:
//!
//! ```text
//! build:   PackageCompilerImage ─► compiler sections
//!          package program over Universe + dependency VM ─► ExecutableImageV1 (package scope)
//! load:    dependency + package containers ─► prefix-admitted composition over Universe
//!          EXECUTABLE ─► package-scoped executable validation
//! install: Universe VM ─► package module objects from loaded linkage
//!          ─► initializers from portable prototypes ─► Universe → dependencies → package
//! ```
//!
//! Stable owners inside the executable resolve through an
//! [`ArtifactIdentityScope`] bound to the composed project catalog, so Universe
//! references land on generation-zero objects and package references on the
//! package generation. No package source is read after `build`.

mod portable_decode;
pub use portable_decode::ArtifactDecodeTransaction;

use super::canonical_artifact::{LoadedUniverseArtifact, ProgramCompilationFailure, TeloscArtifactError, TeloscCapabilities};
use super::compile::{CompiledModule, CompiledProgram};
use super::package_artifact::{
    BuiltPackageTelosc, PackageBuildOptions, build_package_telosc_with_options, build_package_telosc_with_options_target_and_compiled,
};
use super::package_image::PackageCompilerImage;
use super::telosc_compiler_wire::{ComposedArtifactSemanticBase, StagedTeloscCompilerWire};
use crate::artifact::capture::{ExecutableImageCapture, PackageCaptureSource};
use crate::artifact::validate::ValidatedExecutableImage;
use crate::vm::VM;
use std::collections::{BTreeMap, BTreeSet};
use std::io::Write as _;
use std::path::Path;
use std::sync::Arc;
use telos_compiler_artifact::attribute::{
    AttributeArtifactSectionV1, AttributeSectionLimitsV1, PortableExecutableAttributeSectionV1, attribute_section_schema,
};
use telos_compiler_artifact::container::{TeloscContainerBuilder, TeloscContainerView};
use telos_compiler_artifact::digest::ArtifactDigest;
use telos_compiler_artifact::executable::image::{ExecutableImageLimitsV1, ExecutableImageV1};
use telos_compiler_artifact::executable::staging::StagedExecutableSectionV1;
use telos_compiler_artifact::header::TeloscCapabilities as HeaderCapabilities;
use telos_compiler_artifact::identity::TeloscPackageIdentity;
use telos_compiler_artifact::limits::ValidationLimits;
use telos_compiler_artifact::section::{SectionFlags, SectionKind};
use telos_modules::ExternalModuleAuthority as _;
use telos_modules::{ModuleComponent, ModuleId, ProjectUniverse, ResolvedProjectId, TrustedPackageResolver, ValidatedPackageAuthorityReceipt};
use telos_semantic::metadata::stable_identity::artifact_scope::ArtifactIdentityScope;
use telos_semantic::metadata::stable_identity::{StableIdentityContext, to_stable_callable_with_context, to_stable_module};
use telos_type_meta::allocation::AllocationBudget;
use telos_type_meta::identity::{StableModuleRef, StableProjectRef};

fn total_budget(limits: &ValidationLimits) -> AllocationBudget {
    AllocationBudget::new(usize::try_from(limits.max_total_allocation_bytes).unwrap_or(usize::MAX))
}

/// Builds a full compiler + executable package artifact for `project_root`.
///
/// Package source is read here and only here. Universe authority comes from
/// `universe` and each dependency package from its artifact bytes in
/// `dependencies`, both for compilation and for the disposable capture VM. A
/// `Archon.toml` dependency binds to the dependency artifact of the same
/// package name, never to its source. The package's own captured bytecode is
/// never executed during the build; dependency initializers run once in the
/// capture VM so their runtime objects exist.
pub fn build_full_package_telosc(
    project_root: impl AsRef<Path>,
    universe: &LoadedUniverseArtifact,
    dependencies: &[Vec<u8>],
    limits: &ValidationLimits,
) -> Result<BuiltPackageTelosc, TeloscArtifactError> {
    build_full_package_telosc_with_options(project_root, universe, dependencies, limits, &PackageBuildOptions::default())
}

/// Like [`build_full_package_telosc`], with explicit presentation `options`.
pub fn build_full_package_telosc_with_options(
    project_root: impl AsRef<Path>,
    universe: &LoadedUniverseArtifact,
    dependencies: &[Vec<u8>],
    limits: &ValidationLimits,
    options: &PackageBuildOptions,
) -> Result<BuiltPackageTelosc, TeloscArtifactError> {
    let project_root = project_root.as_ref();
    let dep_refs = dependencies.iter().map(Vec::as_slice).collect::<Vec<_>>();
    let prefix = admit_package_set(&dep_refs, universe, limits)?;
    let image = PackageCompilerImage::capture_from_base(
        project_root,
        Arc::clone(&prefix.base),
        Arc::new(universe.header().clone()),
        Arc::clone(universe.availability()),
        limits,
    )
    .map_err(TeloscArtifactError::PackageCompilerImage)?;
    freeze_full_package(image, prefix, universe, limits, options, None)
}

/// A package graph resolved before compilation.
///
/// Built by the toolchain plan executor from a validated plan: Archon already
/// chose every package, version, alias, and source-versus-artifact realization.
/// Building from it never reads a `Archon.toml` or resolves a dependency.
#[derive(Clone, Debug)]
pub(crate) struct SharedDependencyArtifact {
    bytes: Arc<Vec<u8>>,
    artifact_digest: ArtifactDigest,
    interface_digest: ArtifactDigest,
}

impl SharedDependencyArtifact {
    pub(crate) fn new(bytes: Vec<u8>, artifact_digest: ArtifactDigest, interface_digest: ArtifactDigest) -> Self {
        Self {
            bytes: Arc::new(bytes),
            artifact_digest,
            interface_digest,
        }
    }

    pub(crate) fn as_bytes(&self) -> &[u8] {
        self.bytes.as_slice()
    }

    pub(crate) fn artifact_digest(&self) -> ArtifactDigest {
        self.artifact_digest
    }

    pub(crate) fn interface_digest(&self) -> ArtifactDigest {
        self.interface_digest
    }
}

#[derive(Clone, Debug, Default)]
pub(crate) struct DependencyArtifactSet {
    artifacts: Arc<[SharedDependencyArtifact]>,
}

impl DependencyArtifactSet {
    pub(crate) fn new(artifacts: Vec<SharedDependencyArtifact>) -> Self {
        Self {
            artifacts: Arc::from(artifacts),
        }
    }

    pub(crate) fn iter(&self) -> std::slice::Iter<'_, SharedDependencyArtifact> {
        self.artifacts.iter()
    }

    pub(crate) fn as_slices(&self) -> Vec<&[u8]> {
        self.artifacts.iter().map(SharedDependencyArtifact::as_bytes).collect()
    }
}

pub(crate) struct ResolvedPackageGraph {
    /// Every node of the graph; edge targets index this list.
    pub(crate) specs: Vec<telos_modules::ResolvedProjectSpec>,
    /// Position of the package to build in `specs`. Must be source-realized.
    pub(crate) root: usize,
    /// Shared immutable bytes and verified digests of every artifact node.
    pub(crate) dependency_artifacts: DependencyArtifactSet,
    /// Logical target role used to scope stable testing identity.
    pub(crate) test_target_role: Option<telos_compiler_artifact::test_catalog_v2::TestTargetRoleV2>,
    /// Effective compilation mode from the validated build plan.
    pub(crate) compile_mode: crate::compiler::attributes::CompileMode,
}

/// Outcome of one in-process, already resolved check.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum CheckDisposition {
    /// Ordinary one-shot analysis.
    #[default]
    Cold,
    /// Initialized a working session over the current project graph.
    Initialized,
    /// All discovered inputs matched a completed check.
    Exact,
    /// Applied a batch of changed sources to the existing session.
    Updated,
}

/// The base belongs to a single loaded Universe and one exact ordered plan.
pub(crate) struct CheckClosure {
    pub(crate) artifacts: DependencyArtifactSet,
    base: Arc<ComposedArtifactSemanticBase>,
    root: super::package_image::ResolvedPackageRoot,
    frameworks: Vec<(telos_modules::TestingFrameworkPackage, ArtifactDigest, bool)>,
    revision: super::package_image::CheckRevision,
}

impl CheckClosure {
    pub(crate) fn admit(graph: &ResolvedPackageGraph, universe: &LoadedUniverseArtifact, limits: &ValidationLimits) -> Result<Self, TeloscArtifactError> {
        let (admitted, root) = admit_and_register_root(graph, universe, limits)?;
        Ok(Self {
            artifacts: graph.dependency_artifacts.clone(),
            base: admitted.base,
            root,
            frameworks: admitted.packages.iter().filter_map(|package| package.framework).collect(),
            revision: Default::default(),
        })
    }

    pub(crate) fn matches(&self, graph: &ResolvedPackageGraph, universe: &LoadedUniverseArtifact) -> bool {
        self.artifacts
            .iter()
            .map(SharedDependencyArtifact::as_bytes)
            .eq(graph.dependency_artifacts.iter().map(SharedDependencyArtifact::as_bytes))
            && self.receipts_match(universe)
    }

    pub(crate) fn receipts_match(&self, universe: &LoadedUniverseArtifact) -> bool {
        self.frameworks
            .iter()
            .all(|&(kind, digest, present)| universe.testing_framework_authority.contains(kind, digest) == present)
    }

    pub(crate) fn sources_match(&self) -> bool {
        self.revision
            .successful
            .as_ref()
            .is_some_and(|old| self.root.discover(&self.base).is_ok_and(|current| old.same_inputs(&current)))
    }

    pub(crate) fn check(&mut self, universe: &LoadedUniverseArtifact, limits: &ValidationLimits) -> Result<CheckDisposition, TeloscArtifactError> {
        let sources = self.root.discover(&self.base)?;
        let result = self.check_sources(universe, limits, &sources, &telos_semantic::db::CancellationToken::new())?;
        self.revision.successful = Some(sources);
        Ok(result)
    }

    /// Keep the attempted inputs local until the second scan agrees. This
    /// also protects diagnostics from a failed edit that was already reverted.
    pub(crate) fn resume(
        &mut self,
        universe: &LoadedUniverseArtifact,
        limits: &ValidationLimits,
        cancel: &telos_semantic::db::CancellationToken,
        dependencies_current: impl FnOnce() -> bool,
    ) -> Option<Result<CheckDisposition, TeloscArtifactError>> {
        let sources = self.root.discover(&self.base).ok()?;
        if cancel.is_cancelled() {
            return None;
        }
        let result = self.check_sources(universe, limits, &sources, cancel);
        if cancel.is_cancelled() || !dependencies_current() || !self.receipts_match(universe) || !self.root.sources_still_match(&self.base, &sources) || cancel.is_cancelled()
        {
            self.revision.working = None;
            return None;
        }
        if result.is_ok() {
            self.revision.successful = Some(sources);
        }
        Some(result)
    }

    fn check_sources(
        &mut self,
        universe: &LoadedUniverseArtifact,
        limits: &ValidationLimits,
        sources: &super::compile::DiscoveredProgramClosure,
        cancel: &telos_semantic::db::CancellationToken,
    ) -> Result<CheckDisposition, TeloscArtifactError> {
        PackageCompilerImage::check_resolved_root_with_seed(
            self.root.clone(),
            Arc::clone(&self.base),
            Arc::new(universe.header().clone()),
            Arc::clone(universe.availability()),
            limits,
            super::package_image::PackageSemanticSessionSeed::Retained {
                state: &mut self.revision,
                sources,
                cancel,
            },
        )?;
        Ok(self.revision.disposition)
    }
}

/// Admits the graph's dependency artifacts and registers the root project.
fn admit_and_register_root(
    graph: &ResolvedPackageGraph,
    universe: &LoadedUniverseArtifact,
    limits: &ValidationLimits,
) -> Result<(AdmittedPackageSet, super::package_image::ResolvedPackageRoot), TeloscArtifactError> {
    let dep_refs = graph.dependency_artifacts.as_slices();
    let prefix = crate::perf_span_result!(
        telos_observability::PerfPhase::PackageDependencyAdmission,
        || admit_package_set(&dep_refs, universe, limits),
        |_| telos_observability::PerfOutcome::OtherFailure,
    )?;
    let root_spec = graph
        .specs
        .get(graph.root)
        .ok_or(TeloscArtifactError::Capability("resolved package graph has no root node"))?;
    let telos_modules::ResolvedProjectRealization::Source { source_root, entry, .. } = &root_spec.realization else {
        return Err(TeloscArtifactError::Capability("resolved package graph root must be realized from source"));
    };
    let entry_path = entry.clone().unwrap_or_else(telos_modules::ModulePath::root);
    let (package_name, package_version, source_root) = (root_spec.name.clone(), root_spec.version.clone(), source_root.clone());

    let mut projects = prefix.base.projects().as_ref().clone();
    let ids = projects.register_resolved_project_graph(&graph.specs).map_err(TeloscArtifactError::Project)?;
    let project = ids[graph.root];
    Ok((
        prefix,
        super::package_image::ResolvedPackageRoot {
            projects,
            project,
            package_name,
            package_version,
            entry_path,
            source_root,
        },
    ))
}

/// Admits the graph's dependency artifacts and captures the root package's
/// compiler image over them, reading source only for the root.
fn capture_resolved_graph(
    graph: &ResolvedPackageGraph,
    universe: &LoadedUniverseArtifact,
    limits: &ValidationLimits,
) -> Result<(PackageCompilerImage, AdmittedPackageSet), TeloscArtifactError> {
    let (prefix, root) = admit_and_register_root(graph, universe, limits)?;
    let image = crate::perf_span_result!(
        telos_observability::PerfPhase::PackageCapture,
        || {
            PackageCompilerImage::capture_from_resolved_root(
                root,
                Arc::clone(&prefix.base),
                Arc::new(universe.header().clone()),
                Arc::clone(universe.availability()),
                limits,
            )
            .map_err(TeloscArtifactError::PackageCompilerImage)
        },
        |_| telos_observability::PerfOutcome::OtherFailure,
    )?;
    Ok((image, prefix))
}

/// Builds a full package artifact from an already-resolved package graph.
///
/// Equivalent to [`build_full_package_telosc`] for the same Universe, source,
/// and dependency artifacts, except that the project graph comes from `graph`
/// instead of a `Archon.toml` and dependency resolution.
pub(crate) fn build_full_package_telosc_from_resolved_graph(
    graph: ResolvedPackageGraph,
    universe: &LoadedUniverseArtifact,
    limits: &ValidationLimits,
    options: &PackageBuildOptions,
) -> Result<BuiltPackageTelosc, TeloscArtifactError> {
    let target_role = graph.test_target_role.clone();
    let (image, prefix) = capture_resolved_graph(&graph, universe, limits)?;
    freeze_full_package(image, prefix, universe, limits, options, target_role.as_ref())
}

/// Experimental compiler-only library product. Callers must independently
/// admit the result against the same dependency bytes before publication.
/// No VM is created; actual executable emission/validation is not performed.
pub(crate) fn build_compiler_package_telosc_from_resolved_graph(
    graph: ResolvedPackageGraph,
    universe: &LoadedUniverseArtifact,
    limits: &ValidationLimits,
    options: &PackageBuildOptions,
) -> Result<BuiltPackageTelosc, TeloscArtifactError> {
    let root = &graph.specs[graph.root];
    if super::testing_framework_authority::framework_for_package(&root.name, root.namespace.as_str()).is_some() {
        return Err(TeloscArtifactError::CompilerOnlyUnsupported(
            "testing framework requires full executable products",
        ));
    }
    let target_role = graph.test_target_role.clone();
    let (mut image, _prefix) = capture_resolved_graph(&graph, universe, limits)?;
    let _intrinsic_scope = telos_semantic::runtime_intrinsic::VerifiedArtifactIntrinsicAuthority::scope(
        telos_semantic::RuntimeIntrinsicRegistry::verified_artifact_authority(&universe.formal_image),
    );
    let (compiler, compiled) = prepare_package_compiler(&mut image, universe, limits, options, target_role.as_ref())?;
    validate_compiler_only_sections(&TeloscContainerView::parse(&compiler.bytes, limits)?)?;
    // Inherited publication chains can belong to a different source owner.
    // Check lowered, package-owned modules as well as the portable sections.
    // Plain declaration reflection is generated even for unannotated classes.
    // It is executable-only metadata, omitted along with the executable itself;
    // actual attribute publications, configurations and recipes remain excluded.
    if compiled
        .modules
        .values()
        .filter(|module| module.id.project == compiled.entry.project)
        .any(|module| {
            let lowering = &module.lowering;
            !lowering.attribute_configurations.is_empty()
                || !lowering.attribute_plans.plans.is_empty()
                || !lowering.attribute_plans.failures.is_empty()
                || !lowering.attribute_plans.pending.is_empty()
                || !lowering.attribute_representations.is_empty()
                || !lowering.attribute_chains.is_empty()
                || !lowering.attribute_publication_chains.is_empty()
                || !lowering.inherited_direct_aliases.is_empty()
                || !lowering.attribute_registrations.is_empty()
        })
    {
        return Err(TeloscArtifactError::CompilerOnlyUnsupported(
            "library has unqualified executable attribute lowering requirements",
        ));
    }
    Ok(compiler)
}

/// The initial product excludes all attribute/test publication sections,
/// including semantic-only attributes, until executable obligations are proven.
pub(crate) fn validate_compiler_only_sections(view: &TeloscContainerView<'_>) -> Result<(), TeloscArtifactError> {
    if view.header().capabilities.contains(HeaderCapabilities::PORTABLE_EXECUTABLE) || view.get_section(SectionKind::Executable).is_some() {
        return Err(TeloscArtifactError::Capability(
            "compiler-only product unexpectedly contains executable products",
        ));
    }
    if [
        SectionKind::Attributes,
        SectionKind::TestCatalog,
        SectionKind::TestCatalogV2,
        SectionKind::TestEntries,
    ]
    .iter()
    .any(|kind| view.get_section(*kind).is_some())
    {
        return Err(TeloscArtifactError::CompilerOnlyUnsupported(
            "library has unqualified attribute or testing products",
        ));
    }
    Ok(())
}

/// Incrementally rebuilds a full package artifact from a resolved package graph
/// over a validated prior build of the same package and dependency prefix.
pub(crate) fn build_incremental_package_telosc_from_resolved_graph(
    graph: ResolvedPackageGraph,
    universe: &LoadedUniverseArtifact,
    limits: &ValidationLimits,
    options: &PackageBuildOptions,
    prior_loaded: &LoadedPackageArtifact,
    prior_incremental_graph: Option<&telos_semantic::incremental::IncrementalQueryGraphV1>,
) -> Result<(BuiltPackageTelosc, super::package_image::PackageIncrementalCaptureStats), TeloscArtifactError> {
    let target_role = graph.test_target_role.clone();
    let (prefix, root, seed, project_mismatch_reason) = prepare_incremental_package_capture(&graph, universe, limits, prior_loaded, prior_incremental_graph)?;
    let compile_mode = graph.compile_mode;
    let (image, mut capture_stats) = PackageCompilerImage::capture_from_resolved_root_with_seed_in_mode(
        root,
        Arc::clone(&prefix.base),
        Arc::new(universe.header().clone()),
        Arc::clone(universe.availability()),
        limits,
        seed,
        compile_mode,
    )
    .map_err(TeloscArtifactError::PackageCompilerImage)?;
    if capture_stats.warm_start_rejection.is_none() {
        capture_stats.warm_start_rejection = project_mismatch_reason;
    }
    let built = freeze_full_package(image, prefix, universe, limits, options, target_role.as_ref())?;
    Ok((built, capture_stats))
}

// The prior has been independently admitted against the exact current
// dependency closure. Reuse the existing native-store lineage and seed path.
fn prepare_incremental_package_capture<'a>(
    graph: &ResolvedPackageGraph,
    universe: &LoadedUniverseArtifact,
    limits: &ValidationLimits,
    prior_loaded: &'a LoadedPackageArtifact,
    prior_incremental_graph: Option<&'a telos_semantic::incremental::IncrementalQueryGraphV1>,
) -> Result<
    (
        AdmittedPackageSet,
        super::package_image::ResolvedPackageRoot,
        super::package_image::PackageSemanticSessionSeed<'a>,
        Option<String>,
    ),
    TeloscArtifactError,
> {
    let dep_refs = graph.dependency_artifacts.as_slices();
    let (prefix, mut projects) = if let Some((reused_prefix, reused_projects)) = prior_loaded.reuse_dependency_prefix(universe, &dep_refs, limits)? {
        (reused_prefix, reused_projects)
    } else {
        let mut prefix = admit_package_set(&dep_refs, universe, limits)?;
        let projects = prefix.base.projects().as_ref().clone();
        let prefix_base = Arc::new(
            prior_loaded
                .set
                .base
                .prefix_without_project(prior_loaded.project, limits)
                .map_err(TeloscArtifactError::Staging)?,
        );
        prefix.base = prefix_base;
        (prefix, projects)
    };
    let root_spec = graph
        .specs
        .get(graph.root)
        .ok_or(TeloscArtifactError::Capability("resolved package graph has no root node"))?;
    let telos_modules::ResolvedProjectRealization::Source { source_root, entry, .. } = &root_spec.realization else {
        return Err(TeloscArtifactError::Capability("resolved package graph root must be realized from source"));
    };
    let entry_path = entry.clone().unwrap_or_else(telos_modules::ModulePath::root);
    let (package_name, package_version, source_root) = (root_spec.name.clone(), root_spec.version.clone(), source_root.clone());

    let ids = projects.register_resolved_project_graph(&graph.specs).map_err(TeloscArtifactError::Project)?;
    let project = ids[graph.root];

    let prior_gen = prior_loaded
        .set
        .base
        .generations()
        .iter()
        .find(|generation| generation.modules.owns_project(telos_modules::ProjectIdentity::Resolved(prior_loaded.project)));

    let (seed, project_mismatch_reason) = if project != prior_loaded.project {
        (
            super::package_image::PackageSemanticSessionSeed::Cold,
            Some("prior package project identity does not match current dependency prefix".to_owned()),
        )
    } else if let Some(prior_gen) = prior_gen {
        (
            super::package_image::PackageSemanticSessionSeed::Resumed {
                prior_queries: &prior_gen.queries,
                prior_world: &prior_gen.world,
                type_store: Arc::clone(prior_loaded.set.base.type_store()),
                static_values: Arc::clone(prior_loaded.set.base.static_values()),
                prior_modules: &prior_gen.modules,
                incremental_graph: prior_incremental_graph,
            },
            None,
        )
    } else {
        (
            super::package_image::PackageSemanticSessionSeed::Cold,
            Some("prior package artifact lacks semantic generation".to_owned()),
        )
    };

    let root = super::package_image::ResolvedPackageRoot {
        projects,
        project,
        package_name,
        package_version,
        entry_path,
        source_root,
    };
    Ok((prefix, root, seed, project_mismatch_reason))
}

/// Check changed source using an independently admitted prior semantic seed.
/// No root artifact is written and no executable or portable graph is built.
pub(crate) fn check_incremental_package_from_resolved_graph(
    graph: ResolvedPackageGraph,
    universe: &LoadedUniverseArtifact,
    limits: &ValidationLimits,
    prior_loaded: &LoadedPackageArtifact,
) -> Result<(), TeloscArtifactError> {
    let Ok((prefix, root, seed, _)) = prepare_incremental_package_capture(&graph, universe, limits, prior_loaded, None) else {
        return check_package_from_resolved_graph(graph, universe, limits);
    };
    let compile_mode = graph.compile_mode;
    crate::perf_span_result!(
        telos_observability::PerfPhase::PackageCapture,
        || PackageCompilerImage::check_resolved_root_with_seed_in_mode(
            root,
            Arc::clone(&prefix.base),
            Arc::new(universe.header().clone()),
            Arc::clone(universe.availability()),
            limits,
            seed,
            compile_mode,
        )
        .map_err(TeloscArtifactError::PackageCompilerImage),
        |_| telos_observability::PerfOutcome::OtherFailure,
    )
}

/// Extracts the documentation and documentation diagnostics of a resolved
/// package graph's root package.
///
/// Runs the same capture as a build and retains every documented declaration,
/// but compiles no executable. The returned section is exactly what an
/// artifact built with [`DocumentationRetentionV1::All`] would embed.
pub(crate) fn document_package_from_resolved_graph(
    graph: ResolvedPackageGraph,
    universe: &LoadedUniverseArtifact,
    limits: &ValidationLimits,
) -> Result<super::package_documentation::PackageDocumentation, TeloscArtifactError> {
    use super::package_documentation::{ArtifactPresentationPolicy, PackageDocDiagnostic, PackageDocumentation, line_column, load_artifact_presentation};
    use telos_compiler_artifact::presentation::DocumentationRetentionV1;

    let (image, _prefix) = capture_resolved_graph(&graph, universe, limits)?;
    let built = build_package_telosc_with_options(
        &image,
        limits,
        &PackageBuildOptions {
            documentation: DocumentationRetentionV1::All,
        },
    )?;
    let section = load_artifact_presentation(&built.bytes, ArtifactPresentationPolicy::Documentation, limits)?
        .ok_or(TeloscArtifactError::Capability("documentation build produced no presentation section"))?;
    let mut diagnostics = Vec::new();
    for (module, module_diagnostics) in image.documentation.diagnostics() {
        let text = image.sources.get(module).map(|unit| unit.text.as_ref()).unwrap_or("");
        let path = module.path.components().iter().map(ToString::to_string).collect::<Vec<_>>().join(".");
        let mut ordered = module_diagnostics.iter().collect::<Vec<_>>();
        ordered.sort_by_key(|diagnostic| diagnostic.range.start);
        for diagnostic in ordered {
            let (line, column) = line_column(text, diagnostic.range.start);
            diagnostics.push(PackageDocDiagnostic {
                module: path.clone(),
                code: diagnostic.code.as_str().to_owned(),
                severity: format!("{:?}", diagnostic.severity).to_lowercase(),
                message: diagnostic.message.to_string(),
                line,
                column,
            });
        }
    }
    Ok(PackageDocumentation { section, diagnostics })
}

/// Semantically checks a resolved package graph without building an artifact.
///
/// Capture parses, links, and analyzes the root package over the admitted
/// dependency artifacts and rejects any owned semantic error; nothing is
/// compiled to bytecode or encoded.
pub(crate) fn check_package_from_resolved_graph(
    graph: ResolvedPackageGraph,
    universe: &LoadedUniverseArtifact,
    limits: &ValidationLimits,
) -> Result<(), TeloscArtifactError> {
    let (admitted, root) = admit_and_register_root(&graph, universe, limits)?;
    let compile_mode = graph.compile_mode;
    crate::perf_span_result!(
        telos_observability::PerfPhase::PackageCapture,
        || {
            PackageCompilerImage::check_resolved_root_with_seed_in_mode(
                root,
                Arc::clone(&admitted.base),
                Arc::new(universe.header().clone()),
                Arc::clone(universe.availability()),
                limits,
                super::package_image::PackageSemanticSessionSeed::Cold,
                compile_mode,
            )
            .map_err(TeloscArtifactError::PackageCompilerImage)
        },
        |_| telos_observability::PerfOutcome::OtherFailure,
    )
}

/// Captures and returns the validated `PackageCompilerImage` for a resolved
/// package graph without freezing an artifact or initializing root source.
pub(crate) fn analyze_package_from_resolved_graph(
    graph: ResolvedPackageGraph,
    universe: &LoadedUniverseArtifact,
    limits: &ValidationLimits,
) -> Result<PackageCompilerImage, TeloscArtifactError> {
    let (image, _admitted) = capture_resolved_graph(&graph, universe, limits)?;
    Ok(image)
}

/// Shared compiler preparation. Both products retain the normal identity
/// convergence, wrapper authority, compiler metadata and semantic lowering.
fn prepare_package_compiler(
    image: &mut PackageCompilerImage,
    universe: &LoadedUniverseArtifact,
    limits: &ValidationLimits,
    options: &PackageBuildOptions,
    target_role: Option<&telos_compiler_artifact::test_catalog_v2::TestTargetRoleV2>,
) -> Result<(BuiltPackageTelosc, CompiledProgram), TeloscArtifactError> {
    if let Some(exec) = universe.executable() {
        image.set_certified_wrappers(exec.wrapper_authority());
    }
    crate::perf_span_result!(
        telos_observability::PerfPhase::PackageCompilerProjection,
        || build_package_telosc_with_options_target_and_compiled(image, limits, options, target_role),
        |_| telos_observability::PerfOutcome::OtherFailure,
    )
}

/// Compiles and captures the executable half of a package and assembles the
/// full artifact from the already-built compiler `image`.
///
/// Both manifest-driven and resolved-graph builds use the lowering inputs
/// already projected from the package image's semantic generation.
fn freeze_full_package(
    mut image: PackageCompilerImage,
    prefix: AdmittedPackageSet,
    universe: &LoadedUniverseArtifact,
    limits: &ValidationLimits,
    options: &PackageBuildOptions,
    target_role: Option<&telos_compiler_artifact::test_catalog_v2::TestTargetRoleV2>,
) -> Result<BuiltPackageTelosc, TeloscArtifactError> {
    let _intrinsic_scope = telos_semantic::runtime_intrinsic::VerifiedArtifactIntrinsicAuthority::scope(
        telos_semantic::RuntimeIntrinsicRegistry::verified_artifact_authority(&universe.formal_image),
    );
    let (compiler, compiled) = prepare_package_compiler(&mut image, universe, limits, options, target_role)?;

    let compiled = &compiled;
    let project = match &compiled.entry.project {
        telos_modules::ProjectIdentity::Resolved(project) => *project,
        _ => return Err(TeloscArtifactError::Capability("package executable entry is not a resolved package project")),
    };
    let scope = compiled
        .modules
        .keys()
        .filter(|id| id.project == compiled.entry.project)
        .cloned()
        .collect::<BTreeSet<_>>();
    let (captured_executable, admitted) = {
        let mut vm = crate::perf_span_result!(
            telos_observability::PerfPhase::PackageVmCreate,
            || universe.new_vm().map_err(TeloscArtifactError::VmBootstrap),
            |_| telos_observability::PerfOutcome::OtherFailure,
        )?;
        crate::perf_span_result!(
            telos_observability::PerfPhase::PackagePrefixInstall,
            || prefix.install_into(&mut vm).map_err(TeloscArtifactError::DriveExecution),
            |_| telos_observability::PerfOutcome::OtherFailure,
        )?;
        // Publishing scope: package-owned identities export as the exact
        // published package identity; upstream identities stay as published.
        let _identity = ArtifactIdentityScope::enter_with_aliases(
            compiled.project_universe.as_ref(),
            Some((project, compiler.identity.clone())),
            vec![image.project],
        );
        let captured = crate::perf_span_result!(
            telos_observability::PerfPhase::PackageExecutableCapture,
            || capture_package_executable(&mut vm, compiled, scope, Arc::clone(&image.snapshot)),
            |_| telos_observability::PerfOutcome::OtherFailure,
        )?;
        // Admitted owners are named under the same publishing scope as the
        // captured image, so both sides agree on package identities.
        let admitted = crate::artifact::validate::admitted_conformance_owners(
            prefix
                .base
                .generations()
                .iter()
                .map(|generation| generation.snapshot.as_ref())
                .chain(std::iter::once(image.snapshot.as_ref())),
        );
        (captured, admitted)
    };
    let staged = captured_executable.executable;

    let mut budget = total_budget(limits);
    crate::perf_span_result!(
        telos_observability::PerfPhase::PackageExecutableValidate,
        || {
            let executable_limits = ExecutableImageLimitsV1::default();
            let decoded = Arc::new(ExecutableImageV1::decode(staged.payload(), limits, &executable_limits, &mut budget)?);
            let expected = decoded.modules.iter().map(|module| module.identity.clone()).collect::<BTreeSet<_>>();
            let prefixes = prefix.executable_prefixes(universe, None)?;
            {
                // Validation resolves package-owned stable class identities back to
                // native declarations of `image.snapshot` (class policy authority), so
                // it needs a publishing scope too. The capture scope above has already
                // dropped; this one binds the published identity to the snapshot's own
                // project id, with the compiled project as an alias of it.
                let _identity = ArtifactIdentityScope::enter_with_aliases(
                    compiled.project_universe.as_ref(),
                    Some((image.project, compiler.identity.clone())),
                    vec![project],
                );
                crate::artifact::validate::validate_package_executable_image_with_proof_snapshot(
                    decoded,
                    &expected,
                    &prefixes,
                    &admitted,
                    &image.snapshot,
                    &image.snapshot,
                    &executable_limits,
                    universe.executable().map(ValidatedExecutableImage::wrapper_authority),
                )
                .and_then(|validated| {
                    validated.with_attributes(
                        captured_executable.attributes.as_ref().cloned().map(Arc::new),
                        Some(&image.snapshot.attribute_publications),
                    )
                })
                .map_err(|error| TeloscArtifactError::GeneratedExecutableValidation(error.into()))?;
            }

            Ok::<(), TeloscArtifactError>(())
        },
        |_| telos_observability::PerfOutcome::OtherFailure,
    )?;

    crate::perf_span_result!(
        telos_observability::PerfPhase::PackageExecutableAttach,
        || attach_package_executable(compiler, staged, captured_executable.attributes, &image, universe, limits, &mut budget),
        |_| telos_observability::PerfOutcome::OtherFailure,
    )
}

/// Attach the independently validated executable and bind executable-specific
/// test/attribute identities. The compiler-only product never enters here.
fn attach_package_executable(
    compiler: BuiltPackageTelosc,
    staged: StagedExecutableSectionV1,
    attributes: Option<PortableExecutableAttributeSectionV1>,
    image: &PackageCompilerImage,
    universe: &LoadedUniverseArtifact,
    limits: &ValidationLimits,
    budget: &mut AllocationBudget,
) -> Result<BuiltPackageTelosc, TeloscArtifactError> {
    let view = TeloscContainerView::parse(&compiler.bytes, limits)?;
    let registration_entries = if let Some(exec) = attributes.as_ref().filter(|a| a.registrations.iter().any(|r| !r.specs.is_empty())) {
        let bytes = view
            .require_section(SectionKind::SemanticWorld)
            .map_err(telos_compiler_artifact::ArtifactError::from)?;
        let world = telos_compiler_artifact::semantic::world::SemanticWorldV4::decode_with_allocation_budget(bytes, limits, budget)?;
        Some(telos_compiler_artifact::registration_entries_v1::RegistrationEntriesSectionV1::project(
            exec,
            &world,
            |s| telos_semantic::identity::split_source_callable_selector(s).map(|(_, arm)| arm.0),
        )?)
    } else {
        None
    };
    let existing_attributes = view.get_section(SectionKind::Attributes);
    let merged_attributes_bytes = if let Some(executable_attributes) = attributes {
        let mut attr_section = match existing_attributes {
            Some(bytes) => AttributeArtifactSectionV1::decode(bytes, limits, &AttributeSectionLimitsV1::default())?,
            None => AttributeArtifactSectionV1::default(),
        };
        attr_section.executable = Some(executable_attributes);
        Some(attr_section.encode()?)
    } else {
        None
    };

    let existing_test_catalog_v2 = view.get_section(SectionKind::TestCatalogV2);
    let rebound_test_catalog_v2 = if let Some(bytes) = existing_test_catalog_v2 {
        let catalog = telos_compiler_artifact::test_catalog_v2::TestCatalogSectionV2::decode(bytes, limits)?;
        let executable_digest = ArtifactDigest::digest_domain("telos.telosc.v1.executable", staged.payload());
        Some(catalog.with_artifact_identity(catalog.artifact_identity.with_executable(&executable_digest)))
    } else {
        None
    };
    let existing_test_entries = view.get_section(SectionKind::TestEntries);
    let rebound_test_entries = match (existing_test_entries, rebound_test_catalog_v2.as_ref()) {
        (Some(bytes), Some(catalog)) => {
            let private = telos_compiler_artifact::test_entries_v1::TestEntryAuthoritySectionV1::decode_with_allocation_budget(bytes, limits, budget)?;
            Some(private.rebind_to_catalog(catalog, limits)?)
        }
        (None, _) => None,
        (Some(_), None) => {
            return Err(TeloscArtifactError::Capability("private test entry authority exists without TEST_CATALOG_V2"));
        }
    };

    let mut header = view.header().clone();
    header.capabilities |= HeaderCapabilities::PORTABLE_EXECUTABLE;
    if merged_attributes_bytes.is_some() {
        header.capabilities |= HeaderCapabilities::ATTRIBUTE_PUBLICATION;
    }
    if rebound_test_catalog_v2
        .as_ref()
        .is_some_and(|catalog| catalog.schema_version >= telos_compiler_artifact::test_catalog_v2::TEST_CATALOG_V2_SCHEMA_V3)
        && rebound_test_entries.is_some()
    {
        header.capabilities |= HeaderCapabilities::DIRECT_ENTRIES_V2;
    } else {
        header.capabilities.remove(HeaderCapabilities::DIRECT_ENTRIES_V2);
    }
    header.artifact_digest = ArtifactDigest::ZERO;
    if registration_entries.is_some() {
        header.capabilities |= HeaderCapabilities::REGISTRATION_ENTRIES;
    }
    let added_sections = 1u32 + u32::from(registration_entries.is_some()) + u32::from(merged_attributes_bytes.is_some() && existing_attributes.is_none());
    header.section_count = header
        .section_count
        .checked_add(added_sections)
        .ok_or(TeloscArtifactError::Capability("section count overflow"))?;
    let mut builder = TeloscContainerBuilder::new(header);
    for entry in view.directory() {
        if entry.kind == SectionKind::Attributes && merged_attributes_bytes.is_some() {
            continue;
        }
        if entry.kind == SectionKind::TestCatalogV2 && rebound_test_catalog_v2.is_some() {
            continue;
        }
        if entry.kind == SectionKind::TestEntries && rebound_test_entries.is_some() {
            continue;
        }
        let payload = view.require_section(entry.kind).map_err(telos_compiler_artifact::ArtifactError::from)?;
        builder.add_section(entry.kind, entry.schema_version, entry.flags, payload.to_vec());
    }
    if let Some(entries) = registration_entries {
        builder.add_section(
            SectionKind::RegistrationEntries,
            telos_compiler_artifact::registration_entries_v1::REGISTRATION_ENTRIES_SCHEMA_V1,
            SectionFlags::empty(),
            entries.encode()?,
        );
    }
    if let Some(catalog) = rebound_test_catalog_v2 {
        let schema = catalog.schema_version;
        builder.add_section(SectionKind::TestCatalogV2, schema, SectionFlags::empty(), catalog.encode()?);
    }
    if let Some(entries) = rebound_test_entries {
        builder.add_section(
            SectionKind::TestEntries,
            telos_compiler_artifact::test_entries_v1::TEST_ENTRIES_SCHEMA_V1,
            SectionFlags::empty(),
            entries.encode()?,
        );
    }
    let final_attributes_bytes = if let Some(bytes) = merged_attributes_bytes {
        let len = bytes.len();
        builder.add_section(SectionKind::Attributes, attribute_section_schema(&bytes)?, SectionFlags::REQUIRED, bytes);
        len
    } else {
        existing_attributes.map_or(0, <[u8]>::len)
    };
    builder.add_section(
        SectionKind::Executable,
        staged.schema_version(),
        SectionFlags::REQUIRED,
        staged.payload().to_vec(),
    );
    let bytes = builder.build()?;
    let parsed = TeloscContainerView::parse(&bytes, limits)?;
    let mut summary = compiler.summary.clone();
    summary.capabilities = TeloscCapabilities::full_v1();
    summary.capabilities.attribute_publication = final_attributes_bytes > 0;
    summary.capabilities.cli_schema = parsed.header().capabilities.contains(HeaderCapabilities::CLI_SCHEMA);
    summary.capabilities.registration_entries = parsed.header().capabilities.contains(HeaderCapabilities::REGISTRATION_ENTRIES);
    summary.attributes_bytes = final_attributes_bytes;
    summary.executable_bytes = staged.payload().len();
    summary.artifact_digest = *parsed.header().artifact_digest.as_bytes();
    // Issue provenance from the actual resolved source root and completed
    // compiler output, not from an artifact's source digest claim.
    if let Some(project) = image.projects.get_project(image.project)
        && let Some(kind) = super::testing_framework_authority::framework_for_source(&project.name, project.namespace.as_str(), &project.source_root)
        && image.projects.testing_framework_projects(kind).any(|owner| owner == image.project)
    {
        universe
            .testing_framework_authority
            .record_compiler_output(kind, parsed.header().artifact_digest)?;
    }
    Ok(BuiltPackageTelosc {
        bytes,
        summary,
        identity: compiler.identity,
        incremental_graph: compiler.incremental_graph,
    })
}

struct CapturedPackageExecutable {
    executable: StagedExecutableSectionV1,
    attributes: Option<PortableExecutableAttributeSectionV1>,
}

/// Compiles every package module closure in `vm` (Universe plus installed
/// dependencies) and records the emitted bytecode without running any
/// package initializer.
fn capture_package_executable(
    vm: &mut VM,
    compiled: &CompiledProgram,
    scope: BTreeSet<ModuleId>,
    snapshot: Arc<telos_semantic::snapshot::SemanticSnapshot>,
) -> Result<CapturedPackageExecutable, TeloscArtifactError> {
    vm.materialize_program(compiled).map_err(TeloscArtifactError::ProgramExecution)?;
    let source = PackageCaptureSource {
        program: compiled,
        scope: scope.clone(),
        snapshot,
    };
    let mut capture = ExecutableImageCapture::new(&source);
    for id in compiled.initialization_order.iter().filter(|id| scope.contains(*id)) {
        let module = compiled
            .modules
            .get(id)
            .ok_or(TeloscArtifactError::Capability("package module has no source text to compile"))?;
        let text = module
            .source_text
            .as_ref()
            .ok_or(TeloscArtifactError::Capability("package module has no source text to compile"))?;
        let source_path = module.source.as_ref().map(|source| source.display_path.clone());
        let closure = vm.compile_program_module_closure(id, text, compiled).map_err(|error| match error {
            crate::error::PhError::Compile(error) => TeloscArtifactError::ProgramCompilation(Box::new(ProgramCompilationFailure {
                error,
                module: id.clone(),
                source_text: Arc::clone(text),
                source_path,
            })),
            crate::error::PhError::Parse(error) => TeloscArtifactError::ProgramCompilation(Box::new(ProgramCompilationFailure {
                error: crate::compiler::lib::CompilerError::Parse(error),
                module: id.clone(),
                source_text: Arc::clone(text),
                source_path,
            })),
            error => TeloscArtifactError::ProgramExecution(error),
        })?;
        capture.capture_module(vm, &source, id, closure);
        capture.capture_class_layouts(vm, id);
    }
    capture.capture_detached_methods(vm);
    let (image, attributes) = capture.finish_with_attributes(vm, &source).map_err(TeloscArtifactError::from)?;
    let executable = StagedExecutableSectionV1::from_image(&image).map_err(TeloscArtifactError::Artifact)?;
    Ok(CapturedPackageExecutable { executable, attributes })
}

/// Atomically writes a full package artifact after re-validating its bytes
/// over `universe` and the same `dependencies` it was built against.
pub fn write_full_package_telosc(
    path: &Path,
    universe: &LoadedUniverseArtifact,
    dependencies: &[Vec<u8>],
    built: &BuiltPackageTelosc,
) -> Result<(), TeloscArtifactError> {
    load_package_telosc_from_bytes(&built.bytes, universe, dependencies, &ValidationLimits::default())?;
    let parent = path.parent().filter(|parent| !parent.as_os_str().is_empty()).unwrap_or_else(|| Path::new("."));
    let mut temporary = tempfile::NamedTempFile::new_in(parent)?;
    temporary.write_all(&built.bytes)?;
    temporary.as_file().sync_all()?;
    temporary.persist(path).map_err(|error| error.error)?;
    Ok(())
}

#[derive(Clone, Debug)]
struct AdmittedTestEntryAuthority {
    test_id: telos_compiler_artifact::test_catalog_v2::StableTestId,
    kind: telos_compiler_artifact::test_catalog_v2::TestRegistrationKindV2,
    parameter_count: u32,
    callable: telos_semantic::identity::CallableId,
}

/// One package of an admitted package set.
#[derive(Clone)]
struct AdmittedPackage {
    registration_entries: Option<Arc<telos_compiler_artifact::registration_entries_v1::RegistrationEntriesSectionV1>>,
    framework: Option<(telos_modules::TestingFrameworkPackage, ArtifactDigest, bool)>,
    identity: StableProjectRef,
    project: ResolvedProjectId,
    metadata: Arc<telos_type_meta::SemanticMetadataBundle>,
    test_catalog_v2: Option<telos_compiler_artifact::test_catalog_v2::TestCatalogSectionV2>,
    test_entries: BTreeMap<telos_compiler_artifact::test_catalog_v2::TestEntryId, AdmittedTestEntryAuthority>,
    executable: Option<ValidatedExecutableImage>,
}

/// Package artifacts composed over one loaded Universe as a single immutable
/// semantic base. `packages` is in dependency (installation) order.
pub(crate) struct AdmittedPackageSet {
    base: Arc<ComposedArtifactSemanticBase>,
    packages: Vec<AdmittedPackage>,
}

impl AdmittedPackageSet {
    /// Universe's executable image followed by every package image except
    /// `excluded`, the prefix a package executable resolves upstream owners in.
    fn executable_prefixes<'a>(
        &'a self,
        universe: &'a LoadedUniverseArtifact,
        excluded: Option<ResolvedProjectId>,
    ) -> Result<Vec<&'a ExecutableImageV1>, TeloscArtifactError> {
        let root = universe.executable().ok_or(TeloscArtifactError::Capability(
            "package executable requires a Universe artifact with a portable executable",
        ))?;
        Ok(std::iter::once(root.image())
            .chain(
                self.packages
                    .iter()
                    .filter(|package| Some(package.project) != excluded)
                    .filter_map(|package| package.executable.as_ref().map(ValidatedExecutableImage::image)),
            )
            .collect())
    }

    /// Installs and initializes every package in dependency order.
    fn install_into(&self, vm: &mut VM) -> crate::error::VmDriveResult<()> {
        let _intrinsic_scope = telos_semantic::runtime_intrinsic::VerifiedArtifactIntrinsicAuthority::scope(vm.artifact_intrinsic_authority.clone());
        for package in &self.packages {
            if vm.exit_status().is_some() {
                break;
            }
            install_package(&self.base, package, vm)?;
        }
        Ok(())
    }
}

/// Receipt issuer for artifacts whose bytes this process just authenticated
/// by digest; each binds exactly one stable identity to one project and
/// carries an authenticated testing-framework designation only when the
/// package's exact stable identity matches the toolchain's canonical framework.
struct ArtifactDigestResolver {
    claims: Vec<(
        StableProjectRef,
        ArtifactDigest,
        ResolvedProjectId,
        Option<telos_modules::TestingFrameworkPackage>,
    )>,
}

impl TrustedPackageResolver for ArtifactDigestResolver {
    fn package_authority_receipt(&self, stable_project: &StableProjectRef) -> Option<ValidatedPackageAuthorityReceipt> {
        self.claims
            .iter()
            .find(|(identity, ..)| identity == stable_project)
            .and_then(|(identity, digest, project, framework)| {
                let receipt = ValidatedPackageAuthorityReceipt::from_trusted_resolver(identity.clone(), *digest, *project)?;
                Some(match framework {
                    Some(kind) => receipt.with_testing_framework(*kind),
                    None => receipt,
                })
            })
    }
}

/// Admits package artifacts over `universe` without reading package source.
///
/// Every artifact receives a project in one catalog extending Universe's and
/// a digest-bound authority receipt; the compiler sections are then composed
/// in dependency order, each resolving external owners only against the
/// generations before it. Each `EXECUTABLE` section is validated against its
/// exact module scope and against Universe plus the other packages' images.
fn admit_package_set(blobs: &[&[u8]], universe: &LoadedUniverseArtifact, limits: &ValidationLimits) -> Result<AdmittedPackageSet, TeloscArtifactError> {
    admit_package_set_with_target(blobs, universe, limits, false).map(|(set, _, _)| set)
}

fn admit_package_set_with_target(
    blobs: &[&[u8]],
    universe: &LoadedUniverseArtifact,
    limits: &ValidationLimits,
    retain_dependency_projects: bool,
) -> Result<
    (
        AdmittedPackageSet,
        Option<(StableProjectRef, ResolvedProjectId, telos_compiler_artifact::header::TeloscCapabilities)>,
        Option<Arc<ProjectUniverse>>,
    ),
    TeloscArtifactError,
> {
    let _intrinsic_scope = telos_semantic::runtime_intrinsic::VerifiedArtifactIntrinsicAuthority::scope(
        telos_semantic::RuntimeIntrinsicRegistry::verified_artifact_authority(&universe.formal_image),
    );
    #[cfg(feature = "perf-observability")]
    let mut admission_span = telos_observability::PerfContext::current_thread().span(telos_observability::PerfPhase::ArtifactAdmissionSet);
    #[cfg(feature = "perf-observability")]
    let admission_context = admission_span.child_context().install_current_thread();
    #[cfg(feature = "perf-observability")]
    if telos_observability::PerfContext::current_thread().collects_details() {
        admission_span.tag("universe_digest", universe.artifact_digest().to_string());
        admission_span.tag("limits", format!("{limits:?}"));
        admission_span.tag("artifact_count", blobs.len().to_string());
    }
    struct Claim {
        registration_entries: Option<Arc<telos_compiler_artifact::registration_entries_v1::RegistrationEntriesSectionV1>>,
        framework: Option<(telos_modules::TestingFrameworkPackage, ArtifactDigest, bool)>,
        identity: StableProjectRef,
        project: ResolvedProjectId,
        scope: BTreeSet<StableModuleRef>,
    }
    let mut budget = total_budget(limits);
    let mut projects: ProjectUniverse = universe.formal_image.modules().projects().as_ref().clone();
    // Package projects, admitted here or compiled later over this base, are
    // numbered by package identity so fingerprints match their builds.
    let decoded_wires = blobs
        .iter()
        .map(|bytes| {
            #[cfg(feature = "perf-observability")]
            let mut span = telos_observability::PerfContext::current_thread().span(telos_observability::PerfPhase::ArtifactAdmissionDecode);
            let (decoded, _disposition) = portable_decode::decode(bytes, limits, &mut budget);
            let result = decoded.map_err(TeloscArtifactError::Staging);
            #[cfg(feature = "perf-observability")]
            {
                if telos_observability::PerfContext::current_thread().collects_details() {
                    span.tag("portable_decode", _disposition);
                    span.tag("retained_charge_bytes", portable_decode::retained_charge().to_string());
                    span.tag("bytes", bytes.len().to_string());
                    if let Ok((wire, _)) = &result {
                        span.tag("artifact_digest", wire.artifact_digest().to_string());
                        span.tag("package", format!("{:?}", wire.package_identity()));
                    }
                }
                span.finish(if result.is_ok() {
                    telos_observability::PerfOutcome::Success
                } else {
                    telos_observability::PerfOutcome::OtherFailure
                });
            }
            result
        })
        .collect::<Result<Vec<_>, _>>()?;
    let (decoded_wires, sections): (Vec<_>, Vec<_>) = decoded_wires.into_iter().unzip();
    let order = admission_order(&decoded_wires)?;
    let publishing_index = order.iter().position(|index| *index + 1 == blobs.len());
    #[cfg(feature = "perf-observability")]
    if telos_observability::PerfContext::current_thread().collects_details() {
        admission_span.tag(
            "input_order",
            decoded_wires
                .iter()
                .map(|wire| wire.artifact_digest().to_string())
                .collect::<Vec<_>>()
                .join(","),
        );
        admission_span.tag(
            "admission_order",
            order
                .iter()
                .map(|index| decoded_wires[*index].artifact_digest().to_string())
                .collect::<Vec<_>>()
                .join(","),
        );
        if let Some(wire) = decoded_wires.last() {
            admission_span.tag("publishing_digest", wire.artifact_digest().to_string());
        }
    }
    // Section slices and package digests are from the same successful
    // budgeted decode, ordered together with the compiler wires. They borrow
    // the original immutable bytes for this admission only.
    let ordered_transport = order
        .iter()
        .map(|index| (&sections[*index], *decoded_wires[*index].package_identity().digest().as_bytes()))
        .collect::<Vec<_>>();
    let mut decoded_wires = decoded_wires.into_iter().map(Some).collect::<Vec<_>>();
    let mut wires = Vec::with_capacity(blobs.len());
    let mut claims = Vec::with_capacity(blobs.len());
    let mut resolver = ArtifactDigestResolver {
        claims: Vec::with_capacity(blobs.len()),
    };
    let mut target_info = None;
    // The prior root need not be last in topological order (unused declared
    // dependencies can be independent). Retain a separate registry only if
    // no other admitted wire names the target as an upstream owner. Stable
    // package IDs are independent of registration order.
    let mut dependency_projects = if retain_dependency_projects
        && let Some(target) = decoded_wires.last().and_then(Option::as_ref)
        && let Some(root) = target.module_world().modules.get(target.module_world().entry.0 as usize)
        && decoded_wires.iter().take(blobs.len().saturating_sub(1)).all(|wire| {
            wire.as_ref()
                .is_some_and(|wire| !wire.module_world().external_projects.contains(&root.identity.project))
        }) {
        Some(projects.clone())
    } else {
        None
    };
    for (order_pos, index) in order.iter().enumerate() {
        let wire = decoded_wires[*index]
            .take()
            .ok_or(TeloscArtifactError::Capability("package artifact admitted twice"))?;
        let (package, version) = match wire.package_identity() {
            TeloscPackageIdentity::Package { package, version } => (package.to_string(), version.to_string()),
            _ => return Err(TeloscArtifactError::Capability("package artifact must carry a package identity")),
        };
        let world = wire.module_world();
        let root = world
            .modules
            .get(world.entry.0 as usize)
            .ok_or(TeloscArtifactError::Capability("package artifact has no root module"))?;
        let identity = root.identity.project.clone();
        let capabilities = wire.capabilities();
        let scope = world
            .modules
            .iter()
            .map(|module| module.identity.clone())
            .collect::<BTreeSet<StableModuleRef>>();
        let digest = wire.artifact_digest();
        let namespace = ModuleComponent::from_identifier(&package).map_err(|_| TeloscArtifactError::Capability("package name is not a valid namespace"))?;
        let uri = format!(
            "telos-artifact://{package}@{version}/{}",
            digest.as_bytes().iter().map(|byte| format!("{byte:02x}")).collect::<String>()
        );
        let framework = super::testing_framework_authority::framework_for_package(&package, namespace.as_str())
            .map(|kind| (kind, digest, universe.testing_framework_authority.contains(kind, digest)));
        let testing_framework = framework.and_then(|(kind, _, present)| present.then_some(kind));
        let project = projects
            .register_artifact_package(&package, &version, namespace.clone(), &uri)
            .map_err(TeloscArtifactError::Project)?;
        if Some(order_pos) != publishing_index
            && let Some(prefix) = dependency_projects.as_mut()
        {
            let prefix_project = prefix
                .register_artifact_package(&package, &version, namespace, &uri)
                .map_err(TeloscArtifactError::Project)?;
            if prefix_project != project {
                return Err(TeloscArtifactError::Capability(
                    "admitted dependency project identity changed in retained prefix",
                ));
            }
        }
        if claims.iter().any(|claim: &Claim| claim.project == project || claim.identity == identity) {
            return Err(TeloscArtifactError::Capability("package artifact set admits one artifact twice"));
        }
        resolver.claims.push((identity.clone(), digest, project, testing_framework));
        if Some(order_pos) == publishing_index {
            target_info = Some((identity.clone(), project, capabilities));
        }
        claims.push(Claim {
            registration_entries: wire.registration_entries.clone(),
            identity,
            project,
            scope,
            framework,
        });
        wires.push(wire);
    }
    for (identity, digest, project, _) in &resolver.claims {
        projects
            .register_trusted_package_authority(identity, Some(*digest), &resolver)
            .map_err(TeloscArtifactError::PackageAuthority)?;
        if let Some(prefix) = dependency_projects.as_mut()
            && !target_info.as_ref().is_some_and(|(_, target, _)| target == project)
        {
            prefix
                .register_trusted_package_authority(identity, Some(*digest), &resolver)
                .map_err(TeloscArtifactError::PackageAuthority)?;
        }
    }

    // The last blob is the publishing package (the run target, or the
    // nearest dependency of a build); admission order may have moved it.
    let publishing = publishing_index
        .and_then(|index| claims.get(index))
        .map(|claim| (claim.project, claim.identity.clone()));
    #[cfg(feature = "perf-observability")]
    if telos_observability::PerfContext::current_thread().collects_details() {
        admission_span.tag("project_claims", format!("{:?}", resolver.claims));
    }
    let _identity = ArtifactIdentityScope::enter(&projects, publishing);
    let base = StagedTeloscCompilerWire::compose_artifact_semantic_base_over_projects(
        wires,
        Arc::clone(&universe.formal_image),
        &projects,
        &resolver,
        limits,
        &mut budget,
    )
    .map_err(TeloscArtifactError::Staging)?;

    let mut decoded = Vec::with_capacity(blobs.len());
    for (transport, digest) in ordered_transport {
        // No second container authentication: the compiler staging result
        // carries these exact slices from its successful bounded parse.
        // Metadata, executable and private-entry validation remain unchanged.
        let metadata = {
            use telos_compiler_artifact::metadata::{MetadataPreflightLimits, MetadataSectionV1};
            let section = MetadataSectionV1::decode_with_allocation_budget(transport.metadata, limits, &mut budget)?;
            let preflight = MetadataPreflightLimits {
                max_metadata_bytes: usize::try_from(limits.max_metadata_bytes).unwrap_or(usize::MAX),
                max_token_count: u32::try_from(limits.max_semantic_entries_per_family).unwrap_or(u32::MAX),
                max_container_count: u32::try_from(limits.max_semantic_entries_per_family).unwrap_or(u32::MAX),
                max_nesting_depth: u16::try_from(limits.max_recursion_depth).unwrap_or(u16::MAX),
            };
            Arc::new(section.decode_bundle_with_allocation_budget(&preflight, &telos_type_meta::ValidationLimits::default(), &digest, &mut budget)?)
        };
        let executable = if let Some(payload) = transport.executable {
            Some(Arc::new(ExecutableImageV1::decode(
                payload,
                limits,
                &ExecutableImageLimitsV1::default(),
                &mut budget,
            )?))
        } else {
            None
        };
        let test_entries = transport
            .test_entries
            .map(|payload| telos_compiler_artifact::test_entries_v1::TestEntryAuthoritySectionV1::decode_with_allocation_budget(payload, limits, &mut budget))
            .transpose()?;
        decoded.push((metadata, executable, test_entries));
    }

    #[cfg(feature = "perf-observability")]
    if telos_observability::PerfContext::current_thread().collects_details() {
        admission_span.tag("authenticated_transport_reuses", decoded.len().to_string());
    }
    let root = universe.executable().ok_or(TeloscArtifactError::Capability(
        "package executable requires a Universe artifact with a portable executable",
    ))?;
    let admitted = crate::artifact::validate::admitted_conformance_owners(base.generations().iter().map(|generation| generation.snapshot.as_ref()));
    let mut packages = Vec::with_capacity(blobs.len());
    for (index, (claim, (metadata, executable, private_entries))) in claims.iter().zip(&decoded).enumerate() {
        let generation = base
            .generations()
            .iter()
            .find(|generation| {
                generation
                    .modules
                    .interfaces()
                    .keys()
                    .any(|module| module.project == telos_modules::ProjectIdentity::Resolved(claim.project))
            })
            .ok_or(TeloscArtifactError::Capability("composed base has no package semantic snapshot"))?;
        let executable = match executable {
            Some(image) => {
                let prefixes = std::iter::once(root.image())
                    .chain(
                        decoded
                            .iter()
                            .enumerate()
                            .filter(|(other, _)| *other != index)
                            .filter_map(|(_, (_, image, _))| image.as_deref()),
                    )
                    .collect::<Vec<_>>();
                let snapshot = generation.snapshot.as_ref();
                // The local body census is intentionally separate from the
                // complete signature/trait layout authority. Compose only the
                // already authenticated semantic prefix through this package,
                // never a later dependent or host source snapshot.
                let proof_snapshot = if image.requires_executable_schema_v53()
                    || image.requires_executable_schema_v52()
                    || image.requires_executable_schema_v33()
                    || image.requires_executable_schema_v41()
                    || image.requires_executable_schema_v42()
                    || image.requires_executable_schema_v43()
                    || image.requires_executable_schema_v44()
                    || telos_semantic::core_surface::tuple_calls::has_tuple_at_observations(snapshot)
                {
                    let mut proof_generations = Vec::new();
                    for admitted_generation in base.generations() {
                        proof_generations.push(Arc::clone(&admitted_generation.snapshot));
                        if Arc::ptr_eq(&admitted_generation.snapshot, &generation.snapshot) {
                            break;
                        }
                    }
                    telos_semantic::ExternalSemanticSessionSeed::compose_artifact_prefix_snapshot(&generation.snapshot, &proof_generations)
                } else {
                    Arc::clone(&generation.snapshot)
                };
                Some(
                    crate::artifact::validate::validate_package_executable_image_with_proof_snapshot(
                        Arc::clone(image),
                        &claim.scope,
                        &prefixes,
                        &admitted,
                        snapshot,
                        &proof_snapshot,
                        &ExecutableImageLimitsV1::default(),
                        Some(root.wrapper_authority()),
                    )
                    .and_then(|validated| {
                        validated.with_attributes(
                            generation.executable_attributes.as_ref().cloned().map(Arc::new),
                            Some(&snapshot.attribute_publications),
                        )
                    })
                    .map_err(|error| TeloscArtifactError::ExecutableValidation(error.into()))?,
                )
            }
            None => {
                if generation.executable_attributes.is_some() {
                    return Err(TeloscArtifactError::Capability(
                        "compiler-only package artifact must not carry executable attribute recipes",
                    ));
                }
                None
            }
        };
        let test_catalog_v2 = generation.test_catalog_v2.clone();
        let test_entries = match (test_catalog_v2.as_ref(), private_entries.as_ref()) {
            (Some(catalog), Some(private)) => {
                private.validate_against_catalog(catalog, limits)?;
                let identity_context = StableIdentityContext::publishing(&projects, claim.project, &claim.identity);
                let mut callables = BTreeMap::new();
                for (callable, _) in generation.snapshot.callable_signatures.iter() {
                    if callable.module().project != telos_modules::ProjectIdentity::Resolved(claim.project) {
                        continue;
                    }
                    let stable = to_stable_callable_with_context(callable, &identity_context);
                    if callables.insert(stable, callable.clone()).is_some() {
                        return Err(TeloscArtifactError::Capability(
                            "package semantic snapshot has duplicate stable callable authority",
                        ));
                    }
                }
                let mut admitted_entries = BTreeMap::new();
                for entry in &private.entries {
                    let callable = callables.get(&entry.callable).cloned().ok_or(TeloscArtifactError::Capability(
                        "private test entry stable callable does not resolve in the owning package",
                    ))?;
                    if admitted_entries
                        .insert(
                            entry.entry_id,
                            AdmittedTestEntryAuthority {
                                test_id: entry.test_id,
                                kind: entry.kind,
                                parameter_count: entry.parameter_count,
                                callable,
                            },
                        )
                        .is_some()
                    {
                        return Err(TeloscArtifactError::Capability("duplicate admitted private test entry id"));
                    }
                }
                admitted_entries
            }
            (None, Some(_)) => {
                return Err(TeloscArtifactError::Capability(
                    "private test entry authority exists without an imported TEST_CATALOG_V2",
                ));
            }
            (_, None) => BTreeMap::new(),
        };
        packages.push(AdmittedPackage {
            registration_entries: claim.registration_entries.clone(),
            framework: claim.framework,
            identity: claim.identity.clone(),
            project: claim.project,
            metadata: Arc::clone(metadata),
            test_catalog_v2,
            test_entries,
            executable,
        });
    }

    let generation_of = |project: ResolvedProjectId| {
        base.generations().iter().position(|generation| {
            generation
                .modules
                .interfaces()
                .keys()
                .any(|id| id.project == telos_modules::ProjectIdentity::Resolved(project))
        })
    };
    let mut ordered = Vec::with_capacity(packages.len());
    for package in packages {
        let generation = generation_of(package.project).ok_or(TeloscArtifactError::Capability("composed base has no package generation"))?;
        ordered.push((generation, package));
    }
    ordered.sort_by_key(|(generation, _)| *generation);
    #[cfg(feature = "perf-observability")]
    drop(admission_context);
    #[cfg(feature = "perf-observability")]
    admission_span.finish(telos_observability::PerfOutcome::Success);
    Ok((
        AdmittedPackageSet {
            base: Arc::new(base),
            packages: ordered.into_iter().map(|(_, package)| package).collect(),
        },
        target_info,
        dependency_projects.map(Arc::new),
    ))
}

/// Orders decoded package wires so every package is admitted after the
/// packages it references, ties broken by stable project identity.
///
/// Project ids come from package identity, not from this order; the order
/// only makes admission deterministic and independent of `--dep` order.
fn admission_order(wires: &[Arc<StagedTeloscCompilerWire>]) -> Result<Vec<usize>, TeloscArtifactError> {
    let identities = wires
        .iter()
        .map(|wire| {
            let world = wire.module_world();
            world
                .modules
                .get(world.entry.0 as usize)
                .map(|root| root.identity.project.clone())
                .ok_or(TeloscArtifactError::Capability("package artifact has no root module"))
        })
        .collect::<Result<Vec<_>, _>>()?;
    let dependencies = wires
        .iter()
        .map(|wire| {
            let external = &wire.module_world().external_projects;
            (0..identities.len()).filter(|other| external.contains(&identities[*other])).collect::<Vec<_>>()
        })
        .collect::<Vec<_>>();
    let mut order = Vec::with_capacity(wires.len());
    let mut admitted = vec![false; wires.len()];
    while order.len() < wires.len() {
        let next = (0..wires.len())
            .filter(|index| !admitted[*index] && dependencies[*index].iter().all(|dependency| admitted[*dependency]))
            .min_by(|left, right| identities[*left].cmp(&identities[*right]))
            .ok_or(TeloscArtifactError::Capability("package artifact set has a dependency cycle"))?;
        admitted[next] = true;
        order.push(next);
    }
    Ok(order)
}

/// Installs and initializes one admitted package generation in `vm`.
///
/// Package module objects are rebuilt from the loaded linked authority;
/// initializers come only from the portable executable image.
fn install_package(base: &Arc<ComposedArtifactSemanticBase>, package: &AdmittedPackage, vm: &mut VM) -> crate::error::VmDriveResult<()> {
    let executable = package
        .executable
        .as_ref()
        .ok_or_else(|| crate::error::RuntimeError::Internal("package artifact has no executable section".into()))?;
    let (generation_index, generation) = base
        .generations()
        .iter()
        .enumerate()
        .find(|(_, generation)| {
            generation
                .modules
                .interfaces()
                .keys()
                .any(|id| id.project == telos_modules::ProjectIdentity::Resolved(package.project))
        })
        .ok_or_else(|| crate::error::RuntimeError::Internal("composed base has no package generation".into()))?;
    let upstream_static_contracts = super::telosc_compiler_wire::AdmittedPrefixStaticContracts::new(&base.generations()[..generation_index]);
    let linked = generation.modules.linked();
    let identity = StableIdentityContext::publishing(base.projects().as_ref(), package.project, &package.identity);
    let mut lowerings = std::collections::BTreeMap::new();
    for id in linked.modules.keys() {
        if id.project != telos_modules::ProjectIdentity::Resolved(package.project) {
            continue;
        }
        let runtime_data_type_roots =
            super::semantic_lowering::runtime_data_type_roots_from_metadata(id, &generation.snapshot, &identity, &package.metadata)
                .map_err(|error| crate::error::RuntimeError::Internal(format!("artifact Data type-root projection failed for {id}: {error}")))?;
        let static_constants = super::semantic_lowering::project_static_constants(
            id,
            &generation.snapshot,
            base.projects().as_ref(),
            &runtime_data_type_roots,
            &upstream_static_contracts,
            Some(executable.static_getters()),
        )
        .map_err(|error| crate::error::RuntimeError::Internal(format!("artifact static-constant projection failed for {id}: {error}")))?;
        // Typed route arms are executable authority: the validator recertified
        // every package arm against this snapshot, and materialization binds
        // each runtime arm to its lowering by source callable and canonical
        // rank. Project the complete arm table from the admitted snapshot and
        // the artifact's route expected-type roots, failing closed on any
        // missing root, exactly as the Universe artifact path does.
        let runtime_route_type_roots = super::semantic_lowering::runtime_route_type_roots_from_metadata(id, &generation.snapshot, &identity, &package.metadata)
            .map_err(|error| crate::error::RuntimeError::Internal(format!("artifact route type-root projection failed for {id}: {error}")))?;
        let route_arms = super::semantic_lowering::project_route_arms(&generation.snapshot, id, &runtime_route_type_roots)
            .map_err(|error| crate::error::RuntimeError::Internal(format!("artifact typed-route projection failed for {id}: {error}")))?;
        let (effective_route_arms, inherited_route_aliases) = super::semantic_lowering::project_effective_route_arms(
            &generation.snapshot,
            id,
            &runtime_route_type_roots,
            &route_arms,
            &std::collections::BTreeMap::new(),
        )
        .map_err(|error| crate::error::RuntimeError::Internal(format!("artifact effective typed-route projection failed for {id}: {error}")))?;
        lowerings.insert(id.clone(), (static_constants, route_arms, effective_route_arms, inherited_route_aliases));
    }
    let program = CompiledProgram {
        compile_mode: crate::compiler::attributes::CompileMode::Debug,
        project_universe: Arc::clone(base.projects()),
        linked: Arc::new(telos_modules::ExecutableLinkedProgram::from_artifact_generation(linked.as_ref().clone())),
        modules: linked
            .modules
            .iter()
            .map(|(id, module)| {
                let mut lowering = super::semantic_lowering::ModuleLoweringSemantics::new(id.clone());
                if id.project == telos_modules::ProjectIdentity::Resolved(package.project) {
                    let (static_constants, route_arms, effective_route_arms, inherited_route_aliases) = lowerings
                        .remove(id)
                        .ok_or_else(|| crate::error::RuntimeError::Internal(format!("artifact lowering is missing for package module {id}")))?;
                    lowering.static_constants = static_constants;
                    lowering.route_arms = route_arms;
                    lowering.effective_route_arms = effective_route_arms;
                    lowering.inherited_route_aliases = inherited_route_aliases;
                    lowering.callable_signatures = Arc::clone(&generation.snapshot.callable_signatures);
                }
                let lowering = Arc::new(lowering);
                Ok((id.clone(), super::compile::compile_module(id.clone(), module, None, None, lowering)))
            })
            .collect::<Result<std::collections::BTreeMap<ModuleId, CompiledModule>, crate::error::RuntimeError>>()?,
        entry: linked.entry.clone(),
        initialization_order: linked.initialization_order.clone(),
        semantic_metadata: Some(Arc::clone(&package.metadata)),
        semantic_snapshot: Some(Arc::clone(&generation.snapshot)),
        observe_expectations: false,
    };
    let _identity = ArtifactIdentityScope::enter(base.projects().as_ref(), Some((package.project, package.identity.clone())));
    // Build an owner-routed view over the installed prefix only. Every
    // hierarchy template and callable definition retains its original owner;
    // validate their arena lineage against the anchor before publication.
    let mut owners = std::collections::HashMap::new();
    let mut generations = Vec::with_capacity(generation_index + 1);
    for upstream in &base.generations()[..=generation_index] {
        upstream
            .queries
            .reader(&upstream.world, &generation.snapshot.store, &generation.snapshot.static_values)
            .map_err(|error| crate::error::RuntimeError::Internal(format!("artifact receiver authority lineage: {error}")))?;
        generations.push(Arc::clone(&upstream.snapshot));
        for module in upstream.modules.interfaces().keys() {
            let owner = owners.entry(module.project).or_insert_with(|| Arc::clone(&upstream.snapshot));
            if !Arc::ptr_eq(owner, &upstream.snapshot) {
                return Err(crate::error::RuntimeError::Internal("duplicate artifact receiver authority owner".into()).into());
            }
        }
    }
    vm.materialize_program(&program)?;
    for id in linked
        .modules
        .keys()
        .filter(|id| id.project == telos_modules::ProjectIdentity::Resolved(package.project))
    {
        let object = vm
            .module_registry
            .get(id)
            .ok_or_else(|| crate::error::RuntimeError::Internal("missing package registration owner".into()))?
            .object;
        vm.heap.module_mut(object).registration_authority = Some(package.registration_entries.clone());
    }
    vm.typing_registry
        .publish_artifact_receiver_authority(crate::typing::registry::ArtifactReceiverAuthority {
            anchor: Arc::clone(&generation.snapshot),
            owners,
            generations: generations.into_boxed_slice(),
            composed: Arc::new(std::sync::OnceLock::new()),
        })
        .map_err(|error| crate::error::RuntimeError::Internal(error.into()))?;
    crate::artifact::materialize::install_package_executable(vm, executable)?;
    for (id, compiled_mod) in &program.modules {
        vm.materialize_module_function_routes_for_module(id, &compiled_mod.interface)?;
    }
    Ok(())
}

/// Private execution adapter sealed inside `LoadedPackageArtifact`.
///
/// Archon and public reflection descriptors hold only `(StableTestId, TestEntryId)`
/// and never receive raw callable or receiver-construction authority.
#[derive(Clone, Debug)]
enum PrivateTestAdapter {
    ModuleFunction(telos_semantic::identity::CallableId),
    FreshInstanceMethod {
        callable: telos_semantic::identity::CallableId,
        declaration: telos_modules::DeclarationId,
    },
    ClassMethod {
        callable: telos_semantic::identity::CallableId,
        declaration: telos_modules::DeclarationId,
    },
    Property {
        callable: telos_semantic::identity::CallableId,
        parameter_count: u32,
    },
    Bench {
        callable: telos_semantic::identity::CallableId,
    },
}

/// Host-visible measurement produced by one direct benchmark invocation.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct DirectBenchmarkMeasurement {
    pub warmup_iterations: u64,
    pub measured_iterations: u64,
    pub elapsed_nanoseconds: u128,
}

impl DirectBenchmarkMeasurement {
    pub fn nanoseconds_per_iteration(self) -> u128 {
        self.elapsed_nanoseconds / u128::from(self.measured_iterations.max(1))
    }
}

/// Typed completion payload of one private direct-entry adapter.
#[derive(Debug)]
pub enum DirectTestExecutionOutput {
    Completed,
    Benchmark(DirectBenchmarkMeasurement),
}

/// One validated and adapter-bound entry inside [`PreparedDirectTestExecution`].
#[derive(Clone, Debug)]
pub struct PreparedDirectTestEntry {
    pub entry: telos_compiler_artifact::test_catalog_v2::TestCatalogEntryV2,
    pub ordinal: u64,
    pub seed: u64,
    adapter: PrivateTestAdapter,
}

/// Validated positive selected-entry execution plan for one loaded artifact.
#[derive(Clone, Debug)]
pub struct PreparedDirectTestExecution {
    pub run_identity: String,
    pub artifact_identity: telos_compiler_artifact::test_catalog_v2::ArtifactIdentity,
    pub target_identity: telos_compiler_artifact::test_catalog_v2::TestTargetIdentityV2,
    pub entries: Vec<PreparedDirectTestEntry>,
}

/// Protocol validation failure before any test body or initialization runs.
#[derive(Clone, Debug, Eq, PartialEq, thiserror::Error)]
pub enum DirectTestProtocolError {
    #[error("unsupported test execution protocol version {0}")]
    UnsupportedProtocolVersion(u32),
    #[error("artifact does not declare DirectEntriesV2 execution capability")]
    MissingDirectEntryCapability,
    #[error("stale test execution request: artifact identity mismatch")]
    ArtifactIdentityMismatch,
    #[error("stale test execution request: target identity mismatch")]
    TargetIdentityMismatch,
    #[error("requested stable test id `{0}` does not exist in this artifact's catalog")]
    UnknownTestId(String),
    #[error("stale test execution request: entry id mismatch for test `{0}`")]
    EntryIdMismatch(String),
    #[error("duplicate test execution request for test `{0}` at ordinal {1}")]
    DuplicateSelectedInstance(String, u64),
    #[error("test entry `{0}` does not resolve to one canonical private adapter")]
    UnresolvedPrivateAdapter(String),
}

/// Receiver contract of one authenticated direct test entry.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum DirectTestReceiverMode {
    /// Receiverless source callable; the VM supplies the owning module object.
    ModuleFunction,
    /// Declaration-owned callable; construct a fresh receiver with the
    /// declaration class's ordinary zero-argument `call()` semantics.
    ZeroArgumentDeclaration,
}

/// Artifact-local execution descriptor for one V2 test registration.
///
/// This pairs the authenticated wire registration with the canonical semantic
/// callable identity admitted from the same artifact. It deliberately carries
/// no fabricated receiver or executable metadata for catalog-only imports.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ResolvedDirectTestEntry {
    /// Stable logical test identity from the V2 artifact catalog.
    pub test_id: telos_compiler_artifact::test_catalog_v2::StableTestId,
    /// Artifact-bound execution entry identity from the same catalog.
    pub entry_id: telos_compiler_artifact::test_catalog_v2::TestEntryId,
    /// Build-generation identity that scopes `entry_id`.
    pub artifact_identity: telos_compiler_artifact::test_catalog_v2::ArtifactIdentity,
    /// Primary registration kind that owns execution semantics.
    pub kind: telos_compiler_artifact::test_catalog_v2::TestRegistrationKindV2,
    /// Canonical semantic callable admitted from the artifact.
    pub callable: telos_semantic::identity::CallableId,
    /// Receiver contract the host/runtime adapter must satisfy.
    pub receiver_mode: DirectTestReceiverMode,
    /// Checked source parameter count retained by the registration.
    pub parameter_count: u32,
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct AdmissionProvenance {
    universe_digest: ArtifactDigest,
    ordered_dependency_digests: Box<[ArtifactDigest]>,
    limits: ValidationLimits,
}

impl AdmissionProvenance {
    fn from_inputs(universe: &LoadedUniverseArtifact, dependencies: &[&[u8]], limits: &ValidationLimits) -> Self {
        let ordered_dependency_digests = dependencies
            .iter()
            .map(|bytes| ArtifactDigest::digest(bytes))
            .collect::<Vec<_>>()
            .into_boxed_slice();
        Self {
            universe_digest: universe.artifact_digest(),
            ordered_dependency_digests,
            limits: *limits,
        }
    }
}

/// One package artifact admitted over a loaded Universe artifact and the
/// dependency package artifacts it was compiled against.
pub struct LoadedPackageArtifact {
    /// Exact stable package identity bound by the artifact digest.
    pub identity: StableProjectRef,
    /// Native project allocated for the package in the composed catalog.
    pub project: ResolvedProjectId,
    capabilities: telos_compiler_artifact::header::TeloscCapabilities,
    set: AdmittedPackageSet,
    provenance: AdmissionProvenance,
    dependency_projects: Option<Arc<ProjectUniverse>>,
}

/// Reads and admits a package artifact from disk; see [`load_package_telosc_from_bytes`].
pub fn load_package_telosc(
    path: &Path,
    universe: &LoadedUniverseArtifact,
    dependencies: &[std::path::PathBuf],
    limits: &ValidationLimits,
) -> Result<LoadedPackageArtifact, TeloscArtifactError> {
    let dependencies = dependencies.iter().map(std::fs::read).collect::<Result<Vec<_>, _>>()?;
    load_package_telosc_from_bytes(&std::fs::read(path)?, universe, &dependencies, limits)
}

/// Admits a package artifact over `universe` and borrowed `dependencies` slices
/// without reading package source.
pub fn load_package_telosc_from_slices(
    bytes: &[u8],
    universe: &LoadedUniverseArtifact,
    dependencies: &[&[u8]],
    limits: &ValidationLimits,
) -> Result<LoadedPackageArtifact, TeloscArtifactError> {
    load_package_telosc_from_slices_impl(bytes, universe, dependencies, limits, false)
}

/// Retain the dependency registry only for callers that may resume the prior
/// root; ordinary execution and exact check admission need no extra clone.
pub(crate) fn load_package_telosc_for_prior_reuse(
    bytes: &[u8],
    universe: &LoadedUniverseArtifact,
    dependencies: &[&[u8]],
    limits: &ValidationLimits,
) -> Result<LoadedPackageArtifact, TeloscArtifactError> {
    load_package_telosc_from_slices_impl(bytes, universe, dependencies, limits, true)
}

fn load_package_telosc_from_slices_impl(
    bytes: &[u8],
    universe: &LoadedUniverseArtifact,
    dependencies: &[&[u8]],
    limits: &ValidationLimits,
    retain_dependency_projects: bool,
) -> Result<LoadedPackageArtifact, TeloscArtifactError> {
    let provenance = AdmissionProvenance::from_inputs(universe, dependencies, limits);
    let mut blobs = Vec::with_capacity(dependencies.len() + 1);
    blobs.extend_from_slice(dependencies);
    blobs.push(bytes);
    let (set, target_info, dependency_projects) =
        admit_package_set_with_target(&blobs, universe, limits, retain_dependency_projects && !dependencies.is_empty())?;
    let (identity, project, capabilities) = target_info.ok_or(TeloscArtifactError::Capability("admitted package set lost its target artifact"))?;
    let dependency_projects = if dependencies.is_empty() {
        Some(Arc::clone(universe.formal_image.modules().projects()))
    } else {
        dependency_projects
    };
    Ok(LoadedPackageArtifact {
        identity,
        project,
        capabilities,
        set,
        provenance,
        dependency_projects,
    })
}

/// Admits a package artifact over `universe` and its `dependencies` without
/// reading package source.
///
/// The compiler sections of all artifacts are composed with Universe through
/// prefix authority; a present `EXECUTABLE` section is validated against the
/// package's exact module scope and its upstream images.
pub fn load_package_telosc_from_bytes(
    bytes: &[u8],
    universe: &LoadedUniverseArtifact,
    dependencies: &[Vec<u8>],
    limits: &ValidationLimits,
) -> Result<LoadedPackageArtifact, TeloscArtifactError> {
    let dep_slices = dependencies.iter().map(Vec::as_slice).collect::<Vec<_>>();
    load_package_telosc_from_slices(bytes, universe, &dep_slices, limits)
}

impl LoadedPackageArtifact {
    pub(crate) fn admitted_source_digest(&self) -> Option<ArtifactDigest> {
        self.set
            .base
            .generations()
            .iter()
            .find(|generation| generation.modules.owns_project(telos_modules::ProjectIdentity::Resolved(self.project)))?
            .world
            .portable_compatibility()
            .map(|identity| identity.source_digest)
    }

    pub(crate) fn reuse_dependency_prefix(
        &self,
        universe: &LoadedUniverseArtifact,
        dependencies: &[&[u8]],
        limits: &ValidationLimits,
    ) -> Result<Option<(AdmittedPackageSet, ProjectUniverse)>, TeloscArtifactError> {
        let current = AdmissionProvenance::from_inputs(universe, dependencies, limits);
        if self.provenance != current {
            return Ok(None);
        }
        let Some(ref dep_projects) = self.dependency_projects else {
            return Ok(None);
        };
        let prefix_base = Arc::new(
            self.set
                .base
                .prefix_without_project(self.project, limits)
                .map_err(TeloscArtifactError::Staging)?,
        );
        let packages = self
            .set
            .packages
            .iter()
            .filter(|package| package.project != self.project)
            .cloned()
            .collect::<Vec<_>>();
        Ok(Some((AdmittedPackageSet { base: prefix_base, packages }, dep_projects.as_ref().clone())))
    }

    /// Explicit execution capability declared by the loaded artifact.
    pub fn execution_capability(&self) -> telos_compiler_artifact::test_catalog_v2::TestExecutionCapability {
        let target = self.target();
        if self
            .capabilities
            .contains(telos_compiler_artifact::header::TeloscCapabilities::DIRECT_ENTRIES_V2)
            && target.executable.is_some()
            && target.test_catalog_v2.is_some()
            && !target.test_entries.is_empty()
        {
            telos_compiler_artifact::test_catalog_v2::TestExecutionCapability::DirectEntriesV2
        } else if self.capabilities.contains(telos_compiler_artifact::header::TeloscCapabilities::TEST_CATALOG) {
            telos_compiler_artifact::test_catalog_v2::TestExecutionCapability::CatalogPlanningV1
        } else {
            telos_compiler_artifact::test_catalog_v2::TestExecutionCapability::LegacyHarnessV1
        }
    }

    /// Validates a host-to-runtime positive selected-entry request against the
    /// loaded artifact and binds each entry to its private execution adapter.
    pub fn prepare_direct_test_execution(
        &self,
        request: &telos_compiler_artifact::test_catalog_v2::TestExecutionRequestV1,
    ) -> Result<PreparedDirectTestExecution, DirectTestProtocolError> {
        use telos_compiler_artifact::test_catalog_v2::{
            TEST_EXECUTION_PROTOCOL_V1, TestExecutionCapability, TestRegistrationKindV2, derive_test_instance_seed,
        };

        if request.protocol_version != TEST_EXECUTION_PROTOCOL_V1 {
            return Err(DirectTestProtocolError::UnsupportedProtocolVersion(request.protocol_version));
        }
        if self.execution_capability() != TestExecutionCapability::DirectEntriesV2 {
            return Err(DirectTestProtocolError::MissingDirectEntryCapability);
        }
        let catalog = self.test_catalog_v2().ok_or(DirectTestProtocolError::MissingDirectEntryCapability)?;
        if request.artifact_identity != catalog.artifact_identity {
            return Err(DirectTestProtocolError::ArtifactIdentityMismatch);
        }
        if request.target_identity != catalog.target {
            return Err(DirectTestProtocolError::TargetIdentityMismatch);
        }

        let by_test_id: std::collections::BTreeMap<_, _> = catalog.registrations.iter().map(|entry| (entry.test_id, entry)).collect();
        let mut seen_instances = std::collections::BTreeSet::new();
        let mut entries = Vec::with_capacity(request.selected.len());
        for item in &request.selected {
            let entry = by_test_id
                .get(&item.stable_test_id)
                .copied()
                .ok_or_else(|| DirectTestProtocolError::UnknownTestId(item.stable_test_id.to_hex()))?;
            if entry.entry_id != item.test_entry_id {
                return Err(DirectTestProtocolError::EntryIdMismatch(item.stable_test_id.to_hex()));
            }
            if !seen_instances.insert((item.stable_test_id, item.ordinal)) {
                return Err(DirectTestProtocolError::DuplicateSelectedInstance(item.stable_test_id.to_hex(), item.ordinal));
            }
            let adapter = if entry.skip_reason.is_some() {
                let callable = self
                    .resolve_test_catalog_entry(entry)
                    .ok_or_else(|| DirectTestProtocolError::UnresolvedPrivateAdapter(item.stable_test_id.to_hex()))?;
                PrivateTestAdapter::ModuleFunction(callable)
            } else {
                let callable = self
                    .resolve_test_catalog_entry(entry)
                    .ok_or_else(|| DirectTestProtocolError::UnresolvedPrivateAdapter(item.stable_test_id.to_hex()))?;
                match entry.kind {
                    TestRegistrationKindV2::Property => PrivateTestAdapter::Property {
                        callable,
                        parameter_count: entry.parameter_count,
                    },
                    TestRegistrationKindV2::Bench => PrivateTestAdapter::Bench { callable },
                    TestRegistrationKindV2::Test | TestRegistrationKindV2::Example => {
                        if callable.is_module_function() {
                            PrivateTestAdapter::ModuleFunction(callable)
                        } else {
                            let declaration = callable
                                .owner
                                .try_declaration()
                                .cloned()
                                .ok_or_else(|| DirectTestProtocolError::UnresolvedPrivateAdapter(item.stable_test_id.to_hex()))?;
                            if callable.side.is_class() {
                                PrivateTestAdapter::ClassMethod { callable, declaration }
                            } else {
                                PrivateTestAdapter::FreshInstanceMethod { callable, declaration }
                            }
                        }
                    }
                }
            };
            entries.push(PreparedDirectTestEntry {
                entry: entry.clone(),
                ordinal: item.ordinal,
                seed: derive_test_instance_seed(request.root_seed, &item.stable_test_id, item.ordinal),
                adapter,
            });
        }

        Ok(PreparedDirectTestExecution {
            run_identity: request.run_identity.clone(),
            artifact_identity: catalog.artifact_identity,
            target_identity: catalog.target.clone(),
            entries,
        })
    }

    /// Executes one validated direct test entry inside `vm` through its private
    /// adapter authority.
    pub fn execute_direct_test_entry(&self, vm: &mut VM, prepared: &PreparedDirectTestEntry) -> crate::error::VmDriveResult<DirectTestExecutionOutput> {
        match &prepared.adapter {
            PrivateTestAdapter::ModuleFunction(callable) => vm.invoke_callable(callable, None, &[]).map(|_| DirectTestExecutionOutput::Completed),
            PrivateTestAdapter::FreshInstanceMethod { callable, declaration } => {
                let receiver = vm.construct_declaration_receiver(declaration)?;
                vm.invoke_callable(callable, Some(receiver), &[]).map(|_| DirectTestExecutionOutput::Completed)
            }
            PrivateTestAdapter::ClassMethod { callable, declaration } => {
                let class_id = vm.resolve_declaration_class(declaration)?;
                vm.invoke_callable(callable, Some(crate::value::Value::obj(class_id)), &[])
                    .map(|_| DirectTestExecutionOutput::Completed)
            }
            PrivateTestAdapter::Property { callable, parameter_count } => self
                .execute_property_direct_entry(vm, prepared, callable, *parameter_count)
                .map(|_| DirectTestExecutionOutput::Completed),
            PrivateTestAdapter::Bench { callable } => self.execute_bench_direct_entry(vm, callable).map(DirectTestExecutionOutput::Benchmark),
        }
    }

    fn invoke_nullary_target(vm: &mut VM, callable: &telos_semantic::identity::CallableId) -> crate::error::VmDriveResult<crate::value::Value> {
        if callable.is_module_function() {
            vm.invoke_callable(callable, None, &[])
        } else if let Some(declaration) = callable.owner.try_declaration() {
            if callable.side.is_class() {
                let class_id = vm.resolve_declaration_class(declaration)?;
                vm.invoke_callable(callable, Some(crate::value::Value::obj(class_id)), &[])
            } else {
                let receiver = vm.construct_declaration_receiver(declaration)?;
                vm.invoke_callable(callable, Some(receiver), &[])
            }
        } else {
            Err(crate::error::VmDriveError::from(crate::error::RuntimeError::Internal(
                "callable target has neither module-function nor declaration owner".into(),
            )))
        }
    }

    /// Measures the complete registered nullary invocation adapter. For an
    /// instance method this currently includes ordinary receiver construction
    /// on every warmup/measured iteration; setup-excluded benchmarks require a
    /// future explicit fixture/setup policy rather than hidden runner magic.
    fn execute_bench_direct_entry(
        &self,
        vm: &mut VM,
        callable: &telos_semantic::identity::CallableId,
    ) -> crate::error::VmDriveResult<DirectBenchmarkMeasurement> {
        const WARMUP_ITERATIONS: u64 = 3;
        for _ in 0..WARMUP_ITERATIONS {
            Self::invoke_nullary_target(vm, callable)?;
        }
        #[cfg(feature = "opcode-histogram")]
        crate::opcode_stats::reset();
        #[cfg(feature = "runtime-counters")]
        {
            vm.runtime_counters.reset();
            vm.heap.counters.reset();
        }
        let started = std::time::Instant::now();
        let mut iterations: u64 = 0;
        let min_window = std::time::Duration::from_millis(5);
        while iterations < 5 || (started.elapsed() < min_window && iterations < 5000) {
            Self::invoke_nullary_target(vm, callable)?;
            iterations += 1;
        }
        let elapsed_nanoseconds = started.elapsed().as_nanos();
        #[cfg(feature = "runtime-counters")]
        vm.runtime_counters.dump_summary(&vm.heap.counters, iterations, &format!("{callable:?}"));
        #[cfg(feature = "opcode-histogram")]
        crate::opcode_stats::dump();
        Ok(DirectBenchmarkMeasurement {
            warmup_iterations: WARMUP_ITERATIONS,
            measured_iterations: iterations,
            elapsed_nanoseconds,
        })
    }

    fn execute_property_direct_entry(
        &self,
        vm: &mut VM,
        prepared: &PreparedDirectTestEntry,
        callable: &telos_semantic::identity::CallableId,
        parameter_count: u32,
    ) -> crate::error::VmDriveResult<crate::value::Value> {
        let generations = self.set.base.generations();
        let owner_gen = generations
            .iter()
            .find(|generation| generation.snapshot.callable_signatures.get(callable).is_some())
            .ok_or_else(|| {
                crate::error::VmDriveError::from(crate::error::RuntimeError::Internal(format!(
                    "property callable `{}` missing from admitted snapshot generations",
                    prepared.entry.selector
                )))
            })?;
        let signature = owner_gen
            .snapshot
            .callable_signatures
            .get(callable)
            .ok_or_else(|| crate::error::VmDriveError::from(crate::error::RuntimeError::Internal("property callable signature missing".into())))?;
        let hypothesis_runtime = HypothesisPropertyRuntime::resolve(generations).map_err(crate::error::VmDriveError::from)?;
        let policy = &owner_gen
            .snapshot
            .testing_registrations
            .entries
            .iter()
            .find(|entry| entry.kind == telos_semantic::testing_attribute::TestRegistrationKind::Property && &entry.callable == callable)
            .ok_or_else(|| {
                crate::error::VmDriveError::from(crate::error::RuntimeError::Internal(format!(
                    "property registration `{}` missing from canonical testing registrations",
                    prepared.entry.selector
                )))
            })?
            .property_policy;

        let settings_val = if let Some(settings) = policy.settings {
            let args = [
                crate::value::Value::int(i64::try_from(settings.max_examples).unwrap_or(i64::MAX)),
                crate::value::Value::int(i64::try_from(settings.max_discards).unwrap_or(i64::MAX)),
                crate::value::Value::int(i64::try_from(settings.max_attempts).unwrap_or(i64::MAX)),
                crate::value::Value::int(i64::try_from(settings.max_shrink_evaluations).unwrap_or(i64::MAX)),
                crate::value::Value::int(i64::try_from(settings.max_accepted_shrinks).unwrap_or(i64::MAX)),
            ];
            vm.invoke_callable(&hypothesis_runtime.make_settings, None, &args)?
        } else {
            let settings_class = vm.resolve_declaration_class(&hypothesis_runtime.settings_decl)?;
            vm.invoke_callable(&hypothesis_runtime.settings_defaults, Some(crate::value::Value::obj(settings_class)), &[])?
        };
        vm.push_temp_root(settings_val);

        let semantic_seed = self
            .set
            .base
            .semantic_seed()
            .map_err(|error| crate::error::VmDriveError::from(crate::error::RuntimeError::Internal(error.to_string())))?;
        let provider_slots = semantic_seed
            .resolve_declaration_trait_slots(&hypothesis_runtime.boxed_provider_decl, "choices/provider", "ChoiceProvider")
            .ok_or_else(|| {
                crate::error::VmDriveError::from(crate::error::RuntimeError::Message("missing BoxedChoiceProvider ChoiceProvider witness".into()))
            })?;
        let provider_conformance_env = vm.intern_conformance_callable_slots(&provider_slots)?;

        let mut strategy_values = Vec::with_capacity(signature.parameters.len());
        for (idx, param) in signature.parameters.iter().enumerate() {
            let param_ty = match &param.declared_type.state {
                telos_semantic::declaration_type::DeclaredTypeState::Known(telos_semantic::types::parameter::TypeTerm::Canonical(ty)) => *ty,
                _ => {
                    return Err(crate::error::VmDriveError::from(crate::error::RuntimeError::Message(format!(
                        "`@property` parameter `{}` has non-canonical type",
                        param.local_name
                    ))));
                }
            };
            let bound_strategy = if let Some(&strategy_ref) = policy.parameter_strategies.get(&(idx as u32)) {
                let raw_strategy = materialize_static_value_in_vm(vm, &owner_gen.snapshot, generations, self.set.base.projects(), strategy_ref)
                    .map_err(crate::error::VmDriveError::from)?;
                vm.push_temp_root(raw_strategy);
                let strategy_ty = match owner_gen.snapshot.static_values.get(strategy_ref) {
                    Ok(telos_semantic::static_value::StaticValueData::Data(id)) => owner_gen.snapshot.static_values.get_data(*id).ok().map(|d| d.result_type),
                    Ok(telos_semantic::static_value::StaticValueData::Variant(id)) => {
                        owner_gen.snapshot.static_values.get_variant(*id).ok().map(|v| v.result_type)
                    }
                    _ => None,
                }
                .ok_or_else(|| {
                    crate::error::VmDriveError::from(crate::error::RuntimeError::Message(format!(
                        "`@strategy` for parameter `{}` is not a Strategy data/variant value",
                        param.local_name
                    )))
                })?;
                let draw_callable = semantic_seed.resolve_strategy_draw_callable(strategy_ty, param_ty).ok_or_else(|| {
                    crate::error::VmDriveError::from(crate::error::RuntimeError::Message(format!(
                        "missing `Strategy.draw` witness for `@strategy` on parameter `{}`",
                        param.local_name
                    )))
                })?;
                vm.bind_callable_with_conformance(&draw_callable, raw_strategy, provider_conformance_env)?
            } else {
                resolve_default_arbitrary_strategy(vm, &semantic_seed, &hypothesis_runtime, provider_conformance_env, param_ty)?
            };
            vm.push_temp_root(bound_strategy);
            strategy_values.push(bound_strategy);
        }
        let strategies_list = crate::value::Value::obj(vm.heap.alloc_list(strategy_values));
        vm.push_temp_root(strategies_list);

        let mut example_lists = Vec::with_capacity(policy.explicit_examples.len());
        for example_ref in &policy.explicit_examples {
            let args = if parameter_count == 1 {
                let single = materialize_static_value_in_vm(vm, &owner_gen.snapshot, generations, self.set.base.projects(), *example_ref)
                    .map_err(crate::error::VmDriveError::from)?;
                vm.push_temp_root(single);
                vec![single]
            } else {
                let tuple_items = match owner_gen.snapshot.static_values.get(*example_ref) {
                    Ok(telos_semantic::static_value::StaticValueData::Tuple(tid)) => owner_gen
                        .snapshot
                        .static_values
                        .get_tuple(*tid)
                        .map_err(|error| crate::error::RuntimeError::Internal(error.to_string()))?,
                    _ => {
                        return Err(crate::error::VmDriveError::from(crate::error::RuntimeError::Message(format!(
                            "`@example` on multi-parameter `@property` `{}` must be a {}-tuple",
                            prepared.entry.selector, parameter_count
                        ))));
                    }
                };
                let mut items = Vec::with_capacity(tuple_items.len());
                for item in tuple_items {
                    let val = materialize_static_value_in_vm(vm, &owner_gen.snapshot, generations, self.set.base.projects(), item)
                        .map_err(crate::error::VmDriveError::from)?;
                    vm.push_temp_root(val);
                    items.push(val);
                }
                items
            };
            let list_val = crate::value::Value::obj(vm.heap.alloc_list(args));
            vm.push_temp_root(list_val);
            example_lists.push(list_val);
        }
        let explicit_examples_list = crate::value::Value::obj(vm.heap.alloc_list(example_lists));
        vm.push_temp_root(explicit_examples_list);

        let replay_val = match vm.host_variables.get("ARCHON_TEST_REPLAY").cloned() {
            Some(token) => vm.alloc_string_value(token).wrap_some()?,
            None => crate::value::Value::none(),
        };
        vm.push_temp_root(replay_val);

        let test_id_hex = vm.alloc_string_value(prepared.entry.test_id.to_hex());
        vm.push_temp_root(test_id_hex);
        let seed_root = crate::value::Value::int((prepared.seed & 0x7fff_ffff_ffff_ffff) as i64);

        let session = vm.invoke_callable(
            &hypothesis_runtime.create_session,
            None,
            &[test_id_hex, seed_root, settings_val, strategies_list, explicit_examples_list, replay_val],
        )?;
        vm.push_temp_root(session);

        loop {
            let next = vm.invoke_callable(&hypothesis_runtime.next_attempt, Some(session), &[])?;
            let args_val = if next.is_none() {
                break;
            } else if let Some(val) = next.unwrap_some() {
                val
            } else {
                return Err(crate::error::VmDriveError::from(crate::error::RuntimeError::Internal(
                    "DynamicPropertySession.nextAttempt returned non-Option".into(),
                )));
            };
            let args_obj = args_val.as_obj().ok_or_else(|| {
                crate::error::VmDriveError::from(crate::error::RuntimeError::Internal(
                    "DynamicPropertySession.nextAttempt did not return a List".into(),
                ))
            })?;
            let mut args = vm.heap.list(args_obj).elements().to_vec();
            let core_decls = telos_semantic::core_surface::CoreDeclarationIds::default();
            for (arg, param) in args.iter_mut().zip(signature.parameters.iter()) {
                if let telos_semantic::declaration_type::DeclaredTypeState::Known(telos_semantic::types::parameter::TypeTerm::Canonical(param_ty)) =
                    &param.declared_type.state
                    && let telos_semantic::types::store::TypeData::Applied { origin, arguments } = semantic_seed.store().get(*param_ty)
                    && let telos_semantic::types::store::TypeData::Nominal { declaration } = semantic_seed.store().get(*origin)
                    && *declaration == core_decls.list
                    && arguments.len() == 1
                    && let Some(obj) = arg.as_obj()
                    && matches!(vm.heap.get(obj), crate::heap::Object::List(_))
                {
                    let elements = vm.heap.list(obj).elements().to_vec();
                    *arg = crate::value::Value::obj(vm.heap.alloc_list(elements));
                }
            }
            let receiver = if callable.is_module_function() {
                None
            } else {
                let declaration = callable.owner.try_declaration().ok_or_else(|| {
                    crate::error::VmDriveError::from(crate::error::RuntimeError::Internal("property callable has no owner declaration".into()))
                })?;
                if callable.side.is_class() {
                    Some(crate::value::Value::obj(vm.resolve_declaration_class(declaration)?))
                } else {
                    Some(vm.construct_declaration_receiver(declaration)?)
                }
            };
            let (passed, discarded, err_class, err_msg) = match vm.invoke_callable(callable, receiver, &args) {
                Ok(_) => (true, false, String::new(), String::new()),
                Err(crate::error::VmDriveError::Guest(ph_err)) => {
                    let (is_discard, class_name, msg) = classify_property_guest_error(vm, ph_err);
                    (false, is_discard, class_name, msg)
                }
                Err(other) => return Err(other),
            };
            let class_val = vm.alloc_string_value(err_class);
            vm.push_temp_root(class_val);
            let msg_val = vm.alloc_string_value(err_msg);
            vm.push_temp_root(msg_val);
            vm.invoke_callable(
                &hypothesis_runtime.record_attempt,
                Some(session),
                &[crate::value::Value::bool(passed), crate::value::Value::bool(discarded), class_val, msg_val],
            )?;
        }

        let outcome = vm.invoke_callable(&hypothesis_runtime.result_outcome, Some(session), &[])?;
        if outcome.is_none() {
            Ok(crate::value::Value::unit())
        } else if let Some(msg_val) = outcome.unwrap_some() {
            let msg = msg_val
                .as_obj()
                .and_then(|obj| vm.heap.as_string(obj).map(|s| s.as_str().to_string()))
                .unwrap_or_else(|| String::from("property check failed"));
            Err(crate::error::VmDriveError::from(crate::error::RuntimeError::Message(msg)))
        } else {
            Err(crate::error::VmDriveError::from(crate::error::RuntimeError::Internal(
                "DynamicPropertySession.resultOutcome returned non-Option".into(),
            )))
        }
    }

    /// The authenticated typed registration catalog carried by the target package.
    ///
    /// The catalog is retained separately from executable installation so a host
    /// runner can plan direct entries before guest code starts.
    pub fn test_catalog_v2(&self) -> Option<&telos_compiler_artifact::test_catalog_v2::TestCatalogSectionV2> {
        self.target().test_catalog_v2.as_ref()
    }

    /// Resolves one authenticated catalog row against the admitted semantic
    /// registration product. This deliberately returns the canonical callable
    /// identity; callers must not reconstruct one from display strings.
    pub fn resolve_test_catalog_entry(
        &self,
        entry: &telos_compiler_artifact::test_catalog_v2::TestCatalogEntryV2,
    ) -> Option<telos_semantic::identity::CallableId> {
        let authority = self.target().test_entries.get(&entry.entry_id)?;
        (authority.test_id == entry.test_id && authority.kind == entry.kind && authority.parameter_count == entry.parameter_count)
            .then(|| authority.callable.clone())
    }

    /// Resolves one V2 catalog row to the artifact-local direct-entry contract.
    ///
    /// Module functions can be invoked receiverlessly by the host. Declaration
    /// methods retain an explicit receiver requirement so receiver construction
    /// remains library-owned rather than being invented by Archon.
    pub fn resolve_direct_test_catalog_entry(&self, entry: &telos_compiler_artifact::test_catalog_v2::TestCatalogEntryV2) -> Option<ResolvedDirectTestEntry> {
        let catalog = self.test_catalog_v2()?;
        if !catalog
            .registrations
            .iter()
            .any(|row| row.test_id == entry.test_id && row.entry_id == entry.entry_id && row == entry)
        {
            return None;
        }
        let callable = self.resolve_test_catalog_entry(entry)?;
        let receiver_mode = if callable.is_module_function() {
            DirectTestReceiverMode::ModuleFunction
        } else {
            callable.owner.try_declaration()?;
            DirectTestReceiverMode::ZeroArgumentDeclaration
        };
        Some(ResolvedDirectTestEntry {
            test_id: entry.test_id,
            entry_id: entry.entry_id,
            artifact_identity: catalog.artifact_identity,
            kind: entry.kind,
            callable,
            receiver_mode,
            parameter_count: entry.parameter_count,
        })
    }

    /// Whether the artifact carries installable package bytecode.
    pub fn is_executable(&self) -> bool {
        self.target().executable.is_some()
    }

    #[cfg(test)]
    pub(crate) fn testing_registrations(&self) -> &telos_semantic::testing_attribute::TestRegistrationProduct {
        let generation = self
            .set
            .base
            .generations()
            .iter()
            .find(|generation| generation.modules.owns_project(telos_modules::ProjectIdentity::Resolved(self.project)))
            .expect("admitted base contains target generation");
        &generation.snapshot.testing_registrations
    }

    fn target(&self) -> &AdmittedPackage {
        self.set
            .packages
            .iter()
            .find(|package| package.project == self.project)
            .expect("admitted package set contains its target")
    }

    /// Installs and initializes the dependency packages and then this
    /// package in `vm`.
    ///
    /// `vm` must come from [`LoadedUniverseArtifact::new_vm`]: Universe is
    /// already initialized, so every package initializes strictly after its
    /// dependencies.
    pub fn install_into(&self, vm: &mut VM) -> crate::error::VmDriveResult<()> {
        vm.reject_if_not_live()?;
        self.set.install_into(vm)
    }

    /// Process-aware package installation and execution entry point.
    ///
    /// Distinguishes normal completion, requested `System.exit(code)`, and
    /// drive failures without treating valid exit as an error.
    pub fn install_into_execution(&self, vm: &mut VM) -> crate::error::VmExecutionResult<()> {
        vm.reject_if_not_live()?;
        let result = self.set.install_into(vm);
        if let Some(fault) = vm.fatal_fault() {
            return Err(crate::error::VmDriveError::Fatal(fault.clone()));
        }
        if let Some(status) = vm.exit_status() {
            return Ok(crate::error::VmExecutionOutcome::Exit(status));
        }
        result.map(crate::error::VmExecutionOutcome::Completed)
    }

    /// Resolves the documentation retained in `bytes`, the artifact this
    /// package was loaded from, to canonical owners.
    ///
    /// Reads nothing under [`super::package_documentation::ArtifactPresentationPolicy::Ignore`].
    /// Never needs package source: the section is self-contained (`TLD-I8`).
    ///
    /// # Errors
    ///
    /// Fails like [`super::package_documentation::load_artifact_documentation_index`].
    pub fn documentation(
        &self,
        bytes: &[u8],
        policy: super::package_documentation::ArtifactPresentationPolicy,
        limits: &ValidationLimits,
    ) -> Result<Option<telos_semantic::documentation::DocumentationIndex>, TeloscArtifactError> {
        super::package_documentation::load_artifact_documentation_index(
            bytes,
            policy,
            limits,
            self.set.base.projects().as_ref(),
            Some((self.project, self.identity.clone())),
        )
    }

    /// Stable identities of the package modules this artifact owns.
    pub fn modules(&self) -> Vec<StableModuleRef> {
        let target = self.target();
        target
            .executable
            .as_ref()
            .map(|executable| executable.image().modules.iter().map(|module| module.identity.clone()).collect())
            .unwrap_or_else(|| {
                let _identity = ArtifactIdentityScope::enter(self.set.base.projects().as_ref(), Some((self.project, self.identity.clone())));
                self.set
                    .base
                    .generations()
                    .iter()
                    .flat_map(|generation| {
                        generation
                            .modules
                            .interfaces()
                            .keys()
                            .filter(|id| id.project == telos_modules::ProjectIdentity::Resolved(self.project))
                            .map(to_stable_module)
                            .collect::<Vec<_>>()
                    })
                    .collect()
            })
    }
}

struct HypothesisPropertyRuntime {
    create_session: telos_semantic::identity::CallableId,
    next_attempt: telos_semantic::identity::CallableId,
    record_attempt: telos_semantic::identity::CallableId,
    result_outcome: telos_semantic::identity::CallableId,
    make_settings: telos_semantic::identity::CallableId,
    make_bool_strategy: telos_semantic::identity::CallableId,
    make_optional_strategy: telos_semantic::identity::CallableId,
    make_list_strategy: telos_semantic::identity::CallableId,
    boxed_provider_decl: telos_semantic::identity::DeclarationId,
    bool_strategy_decl: telos_semantic::identity::DeclarationId,
    optional_strategy_decl: telos_semantic::identity::DeclarationId,
    list_strategy_decl: telos_semantic::identity::DeclarationId,
    settings_decl: telos_semantic::identity::DeclarationId,
    settings_defaults: telos_semantic::identity::CallableId,
}

impl HypothesisPropertyRuntime {
    fn resolve(generations: &[super::telosc_compiler_wire::StagedArtifactSemanticGeneration]) -> Result<Self, crate::error::RuntimeError> {
        let mut create_session = None;
        let mut next_attempt = None;
        let mut record_attempt = None;
        let mut result_outcome = None;
        let mut make_settings = None;
        let mut make_bool_strategy = None;
        let mut make_optional_strategy = None;
        let mut make_list_strategy = None;
        let mut boxed_provider_decl = None;
        let mut bool_strategy_decl = None;
        let mut optional_strategy_decl = None;
        let mut list_strategy_decl = None;
        let mut settings_decl = None;
        let mut settings_defaults = None;

        for generation in generations {
            for (decl, _) in generation.snapshot.declarations.iter() {
                let path = decl.module.path.components().iter().map(|c| c.as_str()).collect::<Vec<_>>().join("/");
                if path == "property/dynamic" {
                    match decl.name.as_ref() {
                        "BoxedChoiceProvider" => boxed_provider_decl = Some(decl.clone()),
                        "DynamicOptionalStrategy" => optional_strategy_decl = Some(decl.clone()),
                        "DynamicListStrategy" => list_strategy_decl = Some(decl.clone()),
                        _ => {}
                    }
                } else if path == "strategies/primitives" && decl.name.as_ref() == "BoolStrategy" {
                    bool_strategy_decl = Some(decl.clone());
                }
            }
            for (callable, sig) in generation.snapshot.callable_signatures.iter() {
                let path = callable.module().path.components().iter().map(|c| c.as_str()).collect::<Vec<_>>().join("/");
                let selector = callable.selector.encode();
                if path == "property/dynamic" {
                    if callable.is_module_function() {
                        match selector.as_str() {
                            "createDynamicPropertySession(testIdHex,seedRoot,settings,strategies,explicitExamples,replayToken)" => {
                                create_session = Some(callable.clone());
                            }
                            "makeDynamicSettings(maxExamples,maxDiscards,maxAttempts,maxShrinkEvaluations,maxAcceptedShrinks)" => {
                                make_settings = Some(callable.clone());
                            }
                            "makeDynamicBoolStrategy()" => make_bool_strategy = Some(callable.clone()),
                            "makeDynamicOptionalStrategy(_)" => make_optional_strategy = Some(callable.clone()),
                            "makeDynamicListStrategy(_)" => make_list_strategy = Some(callable.clone()),
                            _ => {}
                        }
                    } else if sig.owner.name.as_ref() == "DynamicPropertySession" && !sig.side.is_class() {
                        match selector.as_str() {
                            "nextAttempt" | "nextAttempt()" => next_attempt = Some(callable.clone()),
                            "recordAttempt(passed,discarded,errorClass,errorMessage)" => record_attempt = Some(callable.clone()),
                            "resultOutcome" | "resultOutcome()" => result_outcome = Some(callable.clone()),
                            _ => {}
                        }
                    }
                } else if path == "core/settings" && sig.owner.name.as_ref() == "Settings" && sig.side.is_class() && selector == "defaults" {
                    settings_decl = Some(sig.owner.clone());
                    settings_defaults = Some(callable.clone());
                }
            }
        }

        Ok(Self {
            create_session: create_session.ok_or_else(|| crate::error::RuntimeError::Message("hypothesis dynamic property runtime is not loaded".into()))?,
            next_attempt: next_attempt.ok_or_else(|| crate::error::RuntimeError::Message("DynamicPropertySession.nextAttempt is missing".into()))?,
            record_attempt: record_attempt.ok_or_else(|| crate::error::RuntimeError::Message("DynamicPropertySession.recordAttempt is missing".into()))?,
            result_outcome: result_outcome.ok_or_else(|| crate::error::RuntimeError::Message("DynamicPropertySession.resultOutcome is missing".into()))?,
            make_settings: make_settings.ok_or_else(|| crate::error::RuntimeError::Message("hypothesis makeDynamicSettings is missing".into()))?,
            make_bool_strategy: make_bool_strategy
                .ok_or_else(|| crate::error::RuntimeError::Message("hypothesis makeDynamicBoolStrategy is missing".into()))?,
            make_optional_strategy: make_optional_strategy
                .ok_or_else(|| crate::error::RuntimeError::Message("hypothesis makeDynamicOptionalStrategy is missing".into()))?,
            make_list_strategy: make_list_strategy
                .ok_or_else(|| crate::error::RuntimeError::Message("hypothesis makeDynamicListStrategy is missing".into()))?,
            boxed_provider_decl: boxed_provider_decl
                .ok_or_else(|| crate::error::RuntimeError::Message("hypothesis BoxedChoiceProvider declaration is missing".into()))?,
            bool_strategy_decl: bool_strategy_decl
                .ok_or_else(|| crate::error::RuntimeError::Message("hypothesis BoolStrategy declaration is missing".into()))?,
            optional_strategy_decl: optional_strategy_decl
                .ok_or_else(|| crate::error::RuntimeError::Message("hypothesis DynamicOptionalStrategy declaration is missing".into()))?,
            list_strategy_decl: list_strategy_decl
                .ok_or_else(|| crate::error::RuntimeError::Message("hypothesis DynamicListStrategy declaration is missing".into()))?,
            settings_decl: settings_decl.ok_or_else(|| crate::error::RuntimeError::Message("hypothesis Settings declaration is missing".into()))?,
            settings_defaults: settings_defaults.ok_or_else(|| crate::error::RuntimeError::Message("hypothesis Settings.defaults is missing".into()))?,
        })
    }
}

fn classify_property_guest_error(vm: &VM, err: crate::error::PhError) -> (bool, String, String) {
    fn unwrap_raise(err: &crate::error::PhError) -> Option<(crate::value::Value, &str)> {
        match err {
            crate::error::PhError::Runtime(crate::error::RuntimeError::Raise { error, rendered, .. }) => Some((*error, rendered.as_str())),
            crate::error::PhError::NativeOrigin { source, .. } => unwrap_raise(source),
            _ => None,
        }
    }
    if let Some((exc_val, rendered)) = unwrap_raise(&err) {
        let mut class_name = String::from("Error");
        let mut is_discard = false;
        if let Some(obj_ref) = exc_val.as_obj()
            && let Some(crate::heap::Object::Instance(inst)) = vm.heap.try_get(obj_ref)
        {
            let mut cur = Some(inst.class);
            let mut first = true;
            while let Some(cid) = cur {
                let cls = vm.heap.class(cid);
                if first {
                    class_name = cls.name.clone();
                    first = false;
                }
                if cls.name == "Discard" {
                    is_discard = true;
                    break;
                }
                cur = cls.superclass;
            }
        }
        return (is_discard, class_name, rendered.to_string());
    }
    (false, String::from("RuntimeError"), err.to_string())
}

fn resolve_default_arbitrary_strategy(
    vm: &mut VM,
    seed: &telos_semantic::ExternalSemanticSessionSeed,
    runtime: &HypothesisPropertyRuntime,
    provider_conformance_env: crate::typing::RuntimeConformanceEnvironmentId,
    param_ty: telos_semantic::types::id::TypeId,
) -> crate::error::VmDriveResult<crate::value::Value> {
    use telos_semantic::types::store::TypeData;

    let core_declarations = telos_semantic::core_surface::CoreDeclarationIds::default();
    if let TypeData::Nominal { declaration } = seed.store().get(param_ty)
        && *declaration == core_declarations.bool_
    {
        let raw = vm.invoke_callable(&runtime.make_bool_strategy, None, &[])?;
        vm.push_temp_root(raw);
        let draw_callable = seed
            .resolve_declaration_trait_requirement(&runtime.bool_strategy_decl, "strategies/strategy", "Strategy")
            .ok_or_else(|| crate::error::VmDriveError::from(crate::error::RuntimeError::Message("missing Strategy.draw witness for BoolStrategy".into())))?;
        return vm
            .bind_callable_with_conformance(&draw_callable, raw, provider_conformance_env)
            .map_err(crate::error::VmDriveError::from);
    }
    if let TypeData::Applied { origin, arguments } = seed.store().get(param_ty)
        && let TypeData::Nominal { declaration } = seed.store().get(*origin)
        && arguments.len() == 1
        && let Some(inner_ty) = arguments[0].as_type_id()
    {
        if *declaration == core_declarations.option {
            let inner = resolve_default_arbitrary_strategy(vm, seed, runtime, provider_conformance_env, inner_ty)?;
            vm.push_temp_root(inner);
            let raw = vm.invoke_callable(&runtime.make_optional_strategy, None, &[inner])?;
            vm.push_temp_root(raw);
            let draw_callable = seed
                .resolve_declaration_trait_requirement(&runtime.optional_strategy_decl, "strategies/strategy", "Strategy")
                .ok_or_else(|| {
                    crate::error::VmDriveError::from(crate::error::RuntimeError::Message(
                        "missing Strategy.draw witness for DynamicOptionalStrategy".into(),
                    ))
                })?;
            return vm
                .bind_callable_with_conformance(&draw_callable, raw, provider_conformance_env)
                .map_err(crate::error::VmDriveError::from);
        }
        if *declaration == core_declarations.list {
            let element = resolve_default_arbitrary_strategy(vm, seed, runtime, provider_conformance_env, inner_ty)?;
            vm.push_temp_root(element);
            let raw = vm.invoke_callable(&runtime.make_list_strategy, None, &[element])?;
            vm.push_temp_root(raw);
            let draw_callable = seed
                .resolve_declaration_trait_requirement(&runtime.list_strategy_decl, "strategies/strategy", "Strategy")
                .ok_or_else(|| {
                    crate::error::VmDriveError::from(crate::error::RuntimeError::Message(
                        "missing Strategy.draw witness for DynamicListStrategy".into(),
                    ))
                })?;
            return vm
                .bind_callable_with_conformance(&draw_callable, raw, provider_conformance_env)
                .map_err(crate::error::VmDriveError::from);
        }
    }

    let arbitrary_decl = seed
        .trait_surfaces()
        .iter()
        .find(|(decl, _)| {
            let path = decl.module.path.components().iter().map(|c| c.as_str()).collect::<Vec<_>>().join("/");
            path == "strategies/arbitrary" && decl.name.as_ref() == "Arbitrary"
        })
        .map(|(decl, _)| decl.clone())
        .ok_or_else(|| crate::error::VmDriveError::from(crate::error::RuntimeError::Message("hypothesis Arbitrary trait surface is unavailable".into())))?;
    let trait_ref = telos_semantic::traits::TraitRef {
        declaration: arbitrary_decl,
        arguments: Box::new([]),
    };
    let evidence = match seed.resolve_conformance_evidence(param_ty, &trait_ref) {
        telos_semantic::impls::ConformanceResolution::Proven(ev) => ev,
        _ => {
            return Err(crate::error::VmDriveError::from(crate::error::RuntimeError::Message(format!(
                "type `{}` does not conform to `Arbitrary`",
                seed.store().format_type(param_ty)
            ))));
        }
    };
    let strategy_ty = evidence
        .associated_types
        .values()
        .find_map(|binding| match binding.value {
            telos_semantic::impls::AssociatedTypeBindingValue::Type(ty) => Some(ty),
            telos_semantic::impls::AssociatedTypeBindingValue::Dynamic => None,
        })
        .ok_or_else(|| {
            crate::error::VmDriveError::from(crate::error::RuntimeError::Message(format!(
                "missing `Arbitrary.Strategy` type for `{}`",
                seed.store().format_type(param_ty)
            )))
        })?;
    let witness_callable = evidence
        .requirements
        .values()
        .find_map(|selection| match selection {
            telos_semantic::impls::RequirementSelectionTemplate::ConformanceCallable { callable } => Some(callable.clone()),
            telos_semantic::impls::RequirementSelectionTemplate::InherentCallable { callable, .. } => Some(callable.clone()),
            _ => None,
        })
        .ok_or_else(|| {
            crate::error::VmDriveError::from(crate::error::RuntimeError::Message(format!(
                "missing `Arbitrary.strategy` witness for `{}`",
                seed.store().format_type(param_ty)
            )))
        })?;
    let declaration = witness_callable
        .owner
        .try_declaration()
        .cloned()
        .or_else(|| match seed.store().get(param_ty) {
            TypeData::Nominal { declaration } => Some(declaration.clone()),
            TypeData::Applied { origin, .. } => match seed.store().get(*origin) {
                TypeData::Nominal { declaration } => Some(declaration.clone()),
                _ => None,
            },
            _ => None,
        })
        .ok_or_else(|| {
            crate::error::VmDriveError::from(crate::error::RuntimeError::Internal(
                "Arbitrary.strategy witness has no declaration owner".into(),
            ))
        })?;
    let receiver_class = vm.resolve_declaration_class(&declaration)?;
    let raw_strategy = vm.invoke_callable(&witness_callable, Some(crate::value::Value::obj(receiver_class)), &[])?;
    vm.push_temp_root(raw_strategy);
    let draw_callable = seed.resolve_strategy_draw_callable(strategy_ty, param_ty).ok_or_else(|| {
        crate::error::VmDriveError::from(crate::error::RuntimeError::Message(format!(
            "missing `Strategy.draw` witness for `{}`",
            seed.store().format_type(param_ty)
        )))
    })?;
    vm.bind_callable_with_conformance(&draw_callable, raw_strategy, provider_conformance_env)
        .map_err(crate::error::VmDriveError::from)
}

fn materialize_static_value_in_vm(
    vm: &mut VM,
    owner_snapshot: &telos_semantic::SemanticSnapshot,
    generations: &[super::telosc_compiler_wire::StagedArtifactSemanticGeneration],
    projects: &Arc<ProjectUniverse>,
    value_ref: telos_semantic::static_value::StaticValueRef,
) -> Result<crate::value::Value, crate::error::RuntimeError> {
    use telos_semantic::materialization::MaterializationDescriptor;
    use telos_semantic::static_value::{StaticSequenceFamily, StaticValueData};

    let store = owner_snapshot.static_values();
    let data = store.get(value_ref).map_err(|error| crate::error::RuntimeError::Internal(error.to_string()))?;
    let val = match data {
        StaticValueData::Tuple(id) => {
            let elements = store
                .tuple_positionals(*id)
                .map_err(|error| crate::error::RuntimeError::Internal(error.to_string()))?;
            let mut values = Vec::with_capacity(elements.len());
            for element in elements {
                let item = materialize_static_value_in_vm(vm, owner_snapshot, generations, projects, element)?;
                vm.push_temp_root(item);
                values.push(item);
            }
            let mut labeled = Vec::new();
            for (label, element) in store
                .tuple_labeled(*id)
                .map_err(|error| crate::error::RuntimeError::Internal(error.to_string()))?
            {
                let symbol = vm.interner.intern(
                    store
                        .get_symbol(label)
                        .ok_or_else(|| crate::error::RuntimeError::Internal("missing static Tuple label".into()))?,
                );
                let item = materialize_static_value_in_vm(vm, owner_snapshot, generations, projects, element)?;
                vm.push_temp_root(item);
                labeled.push((symbol, item));
            }
            crate::product::finish_tuple(vm, values, labeled).map_err(|error| crate::error::RuntimeError::Internal(format!("{error:?}")))?
        }
        StaticValueData::Sequence(id) => {
            let sequence = store
                .get_sequence(*id)
                .map_err(|error| crate::error::RuntimeError::Internal(error.to_string()))?;
            let mut values = Vec::with_capacity(sequence.elements().len());
            for element in sequence.elements() {
                let item = materialize_static_value_in_vm(vm, owner_snapshot, generations, projects, *element)?;
                vm.push_temp_root(item);
                values.push(item);
            }
            let object = match sequence.family() {
                StaticSequenceFamily::Vector => crate::heap::Object::Vector(crate::heap::VectorObject::new(values.into_boxed_slice())),
                StaticSequenceFamily::Array => crate::heap::Object::Array(crate::heap::ArrayObject::from_vec_frozen(values)),
            };
            crate::value::Value::obj(vm.heap.alloc(object))
        }
        StaticValueData::Record(id) => {
            let record = store.get_record(*id).map_err(|error| crate::error::RuntimeError::Internal(error.to_string()))?;
            let mut values = Vec::with_capacity(record.len());
            for field in record.iter() {
                let val = materialize_static_value_in_vm(vm, owner_snapshot, generations, projects, field.value)?;
                vm.push_temp_root(val);
                values.push((field.key.clone(), val));
            }
            crate::product::finish_record(vm, values).map_err(|error| crate::error::RuntimeError::Internal(format!("{error:?}")))?
        }
        StaticValueData::Pack(id) => {
            let positionals = store
                .pack_positionals(*id)
                .map_err(|error| crate::error::RuntimeError::Internal(error.to_string()))?;
            let mut pos_vals = Vec::with_capacity(positionals.len());
            for element in positionals {
                let val = materialize_static_value_in_vm(vm, owner_snapshot, generations, projects, *element)?;
                vm.push_temp_root(val);
                pos_vals.push(val);
            }
            let labeled = store
                .pack_labeled(*id)
                .map_err(|error| crate::error::RuntimeError::Internal(error.to_string()))?;
            let mut lab_vals = Vec::with_capacity(labeled.len());
            for (symbol, element) in labeled {
                let label = store
                    .get_symbol(symbol)
                    .ok_or_else(|| crate::error::RuntimeError::Internal("static Pack label missing".into()))?;
                let sym = vm.interner.intern(label);
                let val = materialize_static_value_in_vm(vm, owner_snapshot, generations, projects, element)?;
                vm.push_temp_root(val);
                lab_vals.push((sym, val));
            }
            crate::product::finish_pack(vm, pos_vals, lab_vals).map_err(|error| crate::error::RuntimeError::Internal(format!("{error:?}")))?
        }
        StaticValueData::Variant(id) => {
            let variant = store
                .get_variant(*id)
                .map_err(|error| crate::error::RuntimeError::Internal(error.to_string()))?;
            let runtime_variant = vm
                .adt_registry
                .variant_by_semantic(&variant.variant)
                .ok_or_else(|| crate::error::RuntimeError::Internal(format!("static property value names unregistered variant {:?}", variant.variant)))?;
            let mut fields = variant.fields.iter().collect::<Vec<_>>();
            fields.sort_by_key(|(field, _)| field.index);
            let mut payload = Vec::with_capacity(fields.len());
            for (_, field_val) in fields {
                let val = materialize_static_value_in_vm(vm, owner_snapshot, generations, projects, *field_val)?;
                vm.push_temp_root(val);
                payload.push(val);
            }
            vm.construct_variant_value(runtime_variant, payload)?
        }
        StaticValueData::Data(id) => {
            let data = store.get_data(*id).map_err(|error| crate::error::RuntimeError::Internal(error.to_string()))?;
            let info = generations
                .iter()
                .find_map(|generation| generation.snapshot.data_semantics.data_info(&data.owner))
                .ok_or_else(|| crate::error::RuntimeError::Internal(format!("missing DataInfo for {:?}", data.owner)))?;
            let arity = u8::try_from(data.components.len()).map_err(|_| crate::error::RuntimeError::Internal("static Data arity overflow".into()))?;
            let declared_component_mapping = data
                .components
                .iter()
                .map(|(component, _)| component.index)
                .collect::<Vec<_>>()
                .into_boxed_slice();
            let mut spec = (*super::semantic_lowering::build_data_construction_spec_with_info(
                owner_snapshot,
                projects.as_ref(),
                &data.constructor,
                info.as_ref(),
                data.result_type,
                arity,
                Some(declared_component_mapping),
                None,
            )
            .map_err(|error| crate::error::RuntimeError::Internal(format!("{error:?}")))?)
            .clone();
            let actual_component_ids = data.components.iter().map(|(component, _)| component.clone()).collect::<Vec<_>>();
            let canonical_component_ids = info.components.iter().map(|component| component.id.clone()).collect::<Vec<_>>();
            let constructor_parameter_ids = info
                .constructor
                .parameters
                .iter()
                .map(|parameter| parameter.component.clone())
                .collect::<Vec<_>>();
            spec.argument_to_component = super::semantic_lowering::static_data_argument_mapping(
                &data.owner,
                &data.constructor,
                &actual_component_ids,
                &canonical_component_ids,
                &constructor_parameter_ids,
                &spec.component_to_logical,
                spec.layout.components.len(),
            )
            .map_err(|error| crate::error::RuntimeError::Internal(format!("{error:?}")))?;
            let mut args = Vec::with_capacity(data.components.len());
            for (_, component_val) in data.components.iter() {
                let val = materialize_static_value_in_vm(vm, owner_snapshot, generations, projects, *component_val)?;
                vm.push_temp_root(val);
                args.push(val);
            }
            vm.drive_construct_data_from_spec(&spec, args).map_err(|error| match error {
                crate::error::VmDriveError::Guest(crate::error::PhError::Runtime(rt)) => rt,
                crate::error::VmDriveError::Guest(other) => crate::error::RuntimeError::Message(other.to_string()),
                _ => crate::error::RuntimeError::Internal("static Data construction interrupted".into()),
            })?
        }
        _ => {
            let descriptor = MaterializationDescriptor::from_static_value(store, value_ref)
                .ok_or_else(|| crate::error::RuntimeError::Internal("unsupported static value in property metadata".into()))?;
            vm.materialize_descriptor(&descriptor, &"property-metadata").map_err(|error| match error {
                crate::error::PhError::Runtime(rt) => rt,
                other => crate::error::RuntimeError::Message(other.to_string()),
            })?
        }
    };
    vm.push_temp_root(val);
    Ok(val)
}
