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
use std::collections::BTreeSet;
use std::io::Write as _;
use std::path::Path;
use std::sync::Arc;
use telos_compiler_artifact::attribute::{
    ATTRIBUTE_SECTION_SCHEMA_V1, AttributeArtifactSectionV1, AttributeSectionLimitsV1, PortableExecutableAttributeSectionV1,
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
use telos_semantic::metadata::stable_identity::{StableIdentityContext, to_stable_module};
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
    let prefix = admit_package_set(dependencies, universe, limits)?;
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
pub(crate) struct ResolvedPackageGraph {
    /// Every node of the graph; edge targets index this list.
    pub(crate) specs: Vec<telos_modules::ResolvedProjectSpec>,
    /// Position of the package to build in `specs`. Must be source-realized.
    pub(crate) root: usize,
    /// Bytes of every artifact node, authenticated by the caller.
    pub(crate) dependency_artifacts: Vec<Vec<u8>>,
    /// Logical target role used to scope stable testing identity.
    pub(crate) test_target_role: Option<telos_compiler_artifact::test_catalog_v2::TestTargetRoleV2>,
}

/// Admits the graph's dependency artifacts and captures the root package's
/// compiler image over them, reading source only for the root.
fn capture_resolved_graph(
    graph: &ResolvedPackageGraph,
    universe: &LoadedUniverseArtifact,
    limits: &ValidationLimits,
) -> Result<(PackageCompilerImage, AdmittedPackageSet), TeloscArtifactError> {
    let prefix = admit_package_set(&graph.dependency_artifacts, universe, limits)?;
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
    let image = PackageCompilerImage::capture_from_resolved_root(
        super::package_image::ResolvedPackageRoot {
            projects,
            project,
            package_name,
            package_version,
            entry_path,
            source_root,
        },
        Arc::clone(&prefix.base),
        Arc::new(universe.header().clone()),
        Arc::clone(universe.availability()),
        limits,
    )
    .map_err(TeloscArtifactError::PackageCompilerImage)?;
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
    capture_resolved_graph(&graph, universe, limits).map(|_| ())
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

/// Compiles and captures the executable half of a package and assembles the
/// full artifact from the already-built compiler `image`.
///
/// Both manifest-driven and resolved-graph builds use the lowering inputs
/// already projected from the package image's semantic generation.
fn freeze_full_package(
    image: PackageCompilerImage,
    prefix: AdmittedPackageSet,
    universe: &LoadedUniverseArtifact,
    limits: &ValidationLimits,
    options: &PackageBuildOptions,
    target_role: Option<&telos_compiler_artifact::test_catalog_v2::TestTargetRoleV2>,
) -> Result<BuiltPackageTelosc, TeloscArtifactError> {
    let (compiler, compiled) = build_package_telosc_with_options_target_and_compiled(&image, limits, options, target_role)?;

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
        let mut vm = universe.new_vm().map_err(TeloscArtifactError::VmBootstrap)?;
        prefix.install_into(&mut vm).map_err(TeloscArtifactError::DriveExecution)?;
        // Publishing scope: package-owned identities export as the exact
        // published package identity; upstream identities stay as published.
        let _identity = ArtifactIdentityScope::enter_with_aliases(
            compiled.project_universe.as_ref(),
            Some((project, compiler.identity.clone())),
            vec![image.project],
        );
        let captured = capture_package_executable(&mut vm, compiled, scope, Arc::clone(&image.snapshot))?;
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

    let executable_limits = ExecutableImageLimitsV1::default();
    let mut budget = total_budget(limits);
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
        crate::artifact::validate::validate_package_executable_image(decoded, &expected, &prefixes, &admitted, &image.snapshot, &executable_limits)
            .and_then(|validated| {
                validated.with_attributes(
                    captured_executable.attributes.as_ref().cloned().map(Arc::new),
                    Some(&image.snapshot.attribute_publications),
                )
            })
            .map_err(|error| TeloscArtifactError::GeneratedExecutableValidation(error.into()))?;
    }

    let view = TeloscContainerView::parse(&compiler.bytes, limits)?;
    let existing_attributes = view.get_section(SectionKind::Attributes);
    let merged_attributes_bytes = if let Some(executable_attributes) = captured_executable.attributes {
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
    let rebound_test_catalog_v2_bytes = if let Some(bytes) = existing_test_catalog_v2 {
        let catalog = telos_compiler_artifact::test_catalog_v2::TestCatalogSectionV2::decode(bytes, limits)?;
        let executable_digest = ArtifactDigest::digest_domain("telos.telosc.v1.executable", staged.payload());
        let rebound = catalog.with_artifact_identity(catalog.artifact_identity.with_executable(&executable_digest));
        Some(rebound.encode()?)
    } else {
        None
    };

    let mut header = view.header().clone();
    header.capabilities |= HeaderCapabilities::PORTABLE_EXECUTABLE;
    if merged_attributes_bytes.is_some() {
        header.capabilities |= HeaderCapabilities::ATTRIBUTE_PUBLICATION;
    }
    header.artifact_digest = ArtifactDigest::ZERO;
    let added_sections = 1u32 + u32::from(merged_attributes_bytes.is_some() && existing_attributes.is_none());
    header.section_count = header
        .section_count
        .checked_add(added_sections)
        .ok_or(TeloscArtifactError::Capability("section count overflow"))?;
    let mut builder = TeloscContainerBuilder::new(header);
    for entry in view.directory() {
        if entry.kind == SectionKind::Attributes && merged_attributes_bytes.is_some() {
            continue;
        }
        if entry.kind == SectionKind::TestCatalogV2 && rebound_test_catalog_v2_bytes.is_some() {
            continue;
        }
        let payload = view.require_section(entry.kind).map_err(telos_compiler_artifact::ArtifactError::from)?;
        builder.add_section(entry.kind, entry.schema_version, entry.flags, payload.to_vec());
    }
    if let Some(bytes) = rebound_test_catalog_v2_bytes {
        builder.add_section(
            SectionKind::TestCatalogV2,
            telos_compiler_artifact::test_catalog_v2::TEST_CATALOG_V2_SCHEMA_V3,
            SectionFlags::empty(),
            bytes,
        );
    }
    let final_attributes_bytes = if let Some(bytes) = merged_attributes_bytes {
        let len = bytes.len();
        builder.add_section(SectionKind::Attributes, ATTRIBUTE_SECTION_SCHEMA_V1, SectionFlags::REQUIRED, bytes);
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
    summary.attributes_bytes = final_attributes_bytes;
    summary.executable_bytes = staged.payload().len();
    summary.artifact_digest = *parsed.header().artifact_digest.as_bytes();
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

/// One package of an admitted package set.
struct AdmittedPackage {
    identity: StableProjectRef,
    project: ResolvedProjectId,
    metadata: Arc<telos_type_meta::SemanticMetadataBundle>,
    test_catalog_v2: Option<telos_compiler_artifact::test_catalog_v2::TestCatalogSectionV2>,
    executable: Option<ValidatedExecutableImage>,
}

/// Package artifacts composed over one loaded Universe as a single immutable
/// semantic base. `packages` is in dependency (installation) order.
struct AdmittedPackageSet {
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
        for package in &self.packages {
            install_package(&self.base, package, vm)?;
        }
        Ok(())
    }
}

/// Receipt issuer for artifacts whose bytes this process just authenticated
/// by digest; each binds exactly one stable identity to one project.
struct ArtifactDigestResolver {
    claims: Vec<(StableProjectRef, ArtifactDigest, ResolvedProjectId)>,
}

impl TrustedPackageResolver for ArtifactDigestResolver {
    fn package_authority_receipt(&self, stable_project: &StableProjectRef) -> Option<ValidatedPackageAuthorityReceipt> {
        self.claims
            .iter()
            .find(|(identity, ..)| identity == stable_project)
            .and_then(|(identity, digest, project)| ValidatedPackageAuthorityReceipt::from_trusted_resolver(identity.clone(), *digest, *project))
    }
}

/// Admits package artifacts over `universe` without reading package source.
///
/// Every artifact receives a project in one catalog extending Universe's and
/// a digest-bound authority receipt; the compiler sections are then composed
/// in dependency order, each resolving external owners only against the
/// generations before it. Each `EXECUTABLE` section is validated against its
/// exact module scope and against Universe plus the other packages' images.
fn admit_package_set(blobs: &[Vec<u8>], universe: &LoadedUniverseArtifact, limits: &ValidationLimits) -> Result<AdmittedPackageSet, TeloscArtifactError> {
    struct Claim {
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
        .map(|bytes| StagedTeloscCompilerWire::decode(bytes, limits, &mut budget).map_err(TeloscArtifactError::Staging))
        .collect::<Result<Vec<_>, _>>()?;
    let order = admission_order(&decoded_wires)?;
    let publishing_index = order.iter().position(|index| *index + 1 == blobs.len());
    let blobs = order.iter().map(|index| &blobs[*index]).collect::<Vec<_>>();
    let mut decoded_wires = decoded_wires.into_iter().map(Some).collect::<Vec<_>>();
    let mut wires = Vec::with_capacity(blobs.len());
    let mut claims = Vec::with_capacity(blobs.len());
    let mut resolver = ArtifactDigestResolver {
        claims: Vec::with_capacity(blobs.len()),
    };
    for index in &order {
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
        let project = projects
            .register_artifact_package(&package, &version, namespace, &uri)
            .map_err(TeloscArtifactError::Project)?;
        if claims.iter().any(|claim: &Claim| claim.project == project || claim.identity == identity) {
            return Err(TeloscArtifactError::Capability("package artifact set admits one artifact twice"));
        }
        resolver.claims.push((identity.clone(), digest, project));
        claims.push(Claim { identity, project, scope });
        wires.push(wire);
    }
    for (identity, digest, _) in &resolver.claims {
        projects
            .register_trusted_package_authority(identity, Some(*digest), &resolver)
            .map_err(TeloscArtifactError::PackageAuthority)?;
    }

    // The last blob is the publishing package (the run target, or the
    // nearest dependency of a build); admission order may have moved it.
    let publishing = publishing_index
        .and_then(|index| claims.get(index))
        .map(|claim| (claim.project, claim.identity.clone()));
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
    for bytes in blobs.iter().copied() {
        let container = TeloscContainerView::parse(bytes, limits)?;
        let metadata = {
            use telos_compiler_artifact::metadata::{MetadataPreflightLimits, MetadataSectionV1};
            let payload = container
                .require_section(SectionKind::Metadata)
                .map_err(telos_compiler_artifact::ArtifactError::from)?;
            let section = MetadataSectionV1::decode_with_allocation_budget(payload, limits, &mut budget)?;
            let preflight = MetadataPreflightLimits {
                max_metadata_bytes: usize::try_from(limits.max_metadata_bytes).unwrap_or(usize::MAX),
                max_token_count: u32::try_from(limits.max_semantic_entries_per_family).unwrap_or(u32::MAX),
                max_container_count: u32::try_from(limits.max_semantic_entries_per_family).unwrap_or(u32::MAX),
                max_nesting_depth: u16::try_from(limits.max_recursion_depth).unwrap_or(u16::MAX),
            };
            let digest = *container.header().package_identity.digest().as_bytes();
            Arc::new(section.decode_bundle_with_allocation_budget(&preflight, &telos_type_meta::ValidationLimits::default(), &digest, &mut budget)?)
        };
        let executable = if container.header().capabilities.contains(HeaderCapabilities::PORTABLE_EXECUTABLE) {
            let payload = container
                .require_section(SectionKind::Executable)
                .map_err(telos_compiler_artifact::ArtifactError::from)?;
            Some(Arc::new(ExecutableImageV1::decode(
                payload,
                limits,
                &ExecutableImageLimitsV1::default(),
                &mut budget,
            )?))
        } else {
            None
        };
        decoded.push((metadata, executable));
    }

    let root = universe.executable().ok_or(TeloscArtifactError::Capability(
        "package executable requires a Universe artifact with a portable executable",
    ))?;
    let admitted = crate::artifact::validate::admitted_conformance_owners(base.generations().iter().map(|generation| generation.snapshot.as_ref()));
    let mut packages = Vec::with_capacity(blobs.len());
    for (index, (claim, (metadata, executable))) in claims.iter().zip(&decoded).enumerate() {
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
                            .filter_map(|(_, (_, image))| image.as_deref()),
                    )
                    .collect::<Vec<_>>();
                let snapshot = generation.snapshot.as_ref();
                Some(
                    crate::artifact::validate::validate_package_executable_image(
                        Arc::clone(image),
                        &claim.scope,
                        &prefixes,
                        &admitted,
                        snapshot,
                        &ExecutableImageLimitsV1::default(),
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
        packages.push(AdmittedPackage {
            identity: claim.identity.clone(),
            project: claim.project,
            metadata: Arc::clone(metadata),
            test_catalog_v2: generation.test_catalog_v2.clone(),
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
    Ok(AdmittedPackageSet {
        base: Arc::new(base),
        packages: ordered.into_iter().map(|(_, package)| package).collect(),
    })
}

/// Orders decoded package wires so every package is admitted after the
/// packages it references, ties broken by stable project identity.
///
/// Project ids come from package identity, not from this order; the order
/// only makes admission deterministic and independent of `--dep` order.
fn admission_order(wires: &[StagedTeloscCompilerWire]) -> Result<Vec<usize>, TeloscArtifactError> {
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
            true,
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
        lowerings.insert(id.clone(), (static_constants, route_arms));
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
                    let (static_constants, route_arms) = lowerings
                        .remove(id)
                        .ok_or_else(|| crate::error::RuntimeError::Internal(format!("artifact lowering is missing for package module {id}")))?;
                    lowering.static_constants = static_constants;
                    lowering.route_arms = route_arms;
                }
                let lowering = Arc::new(lowering);
                Ok((id.clone(), super::compile::compile_module(id.clone(), module, None, None, lowering)))
            })
            .collect::<Result<std::collections::BTreeMap<ModuleId, CompiledModule>, crate::error::RuntimeError>>()?,
        entry: linked.entry.clone(),
        initialization_order: linked.initialization_order.clone(),
        semantic_metadata: Some(Arc::clone(&package.metadata)),
    };
    let _identity = ArtifactIdentityScope::enter(base.projects().as_ref(), Some((package.project, package.identity.clone())));
    vm.materialize_program(&program)?;
    crate::artifact::materialize::install_package_executable(vm, executable)?;
    for (id, compiled_mod) in &program.modules {
        vm.materialize_module_function_routes_for_module(id, &compiled_mod.interface)?;
    }
    Ok(())
}

/// Receiver contract of one authenticated direct test entry.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum DirectTestReceiverMode {
    /// Receiverless source callable; the VM supplies the owning module object.
    ModuleFunction,
    /// Declaration-owned callable; a library/runtime adapter must supply a receiver.
    Explicit,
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

/// One package artifact admitted over a loaded Universe artifact and the
/// dependency package artifacts it was compiled against.
pub struct LoadedPackageArtifact {
    /// Exact stable package identity bound by the artifact digest.
    pub identity: StableProjectRef,
    /// Native project allocated for the package in the composed catalog.
    pub project: ResolvedProjectId,
    set: AdmittedPackageSet,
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
    let mut blobs = dependencies.to_vec();
    blobs.push(bytes.to_vec());
    let set = admit_package_set(&blobs, universe, limits)?;
    let target = {
        let mut budget = total_budget(limits);
        let wire = StagedTeloscCompilerWire::decode(bytes, limits, &mut budget).map_err(TeloscArtifactError::Staging)?;
        let world = wire.module_world();
        world
            .modules
            .get(world.entry.0 as usize)
            .ok_or(TeloscArtifactError::Capability("package artifact has no root module"))?
            .identity
            .project
            .clone()
    };
    let project = set
        .packages
        .iter()
        .find(|package| package.identity == target)
        .map(|package| package.project)
        .ok_or(TeloscArtifactError::Capability("admitted package set lost its target artifact"))?;
    Ok(LoadedPackageArtifact {
        identity: target,
        project,
        set,
    })
}

impl LoadedPackageArtifact {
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
        let package = self.target();
        let generation = self.set.base.generations().iter().find(|generation| {
            generation
                .modules
                .interfaces()
                .keys()
                .any(|id| id.project == telos_modules::ProjectIdentity::Resolved(package.project))
        })?;
        let (selector, local) = telos_semantic::identity::split_source_callable_selector(&entry.selector)?;
        let expected_kind = match entry.kind {
            telos_compiler_artifact::test_catalog_v2::TestRegistrationKindV2::Test => telos_semantic::testing_attribute::TestRegistrationKind::Test,
            telos_compiler_artifact::test_catalog_v2::TestRegistrationKindV2::Property => telos_semantic::testing_attribute::TestRegistrationKind::Property,
        };
        let mut matches = generation.snapshot.testing_registrations.entries.iter().filter(|registration| {
            registration.kind == expected_kind
                && registration.callable.local == local
                && registration.callable.selector.encode() == selector
                && registration
                    .module
                    .path
                    .components()
                    .iter()
                    .map(|component| component.as_str())
                    .collect::<Vec<_>>()
                    .join("/")
                    == entry.module
                && registration.owner.name.as_ref() == entry.owner
                && registration.occurrence == entry.occurrence
                && registration.parameter_count == entry.parameter_count as usize
        });
        let registration = matches.next()?;
        matches.next().is_none().then(|| registration.callable.clone())
    }

    /// Resolves one V2 catalog row to the artifact-local direct-entry contract.
    ///
    /// Module functions can be invoked receiverlessly by the host. Declaration
    /// methods retain an explicit receiver requirement so receiver construction
    /// remains library-owned rather than being invented by Archon.
    pub fn resolve_direct_test_catalog_entry(
        &self,
        entry: &telos_compiler_artifact::test_catalog_v2::TestCatalogEntryV2,
    ) -> Option<ResolvedDirectTestEntry> {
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
            DirectTestReceiverMode::Explicit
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
        self.set.install_into(vm)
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
