//! Deterministic `universe.telosc` builder, atomic writer, and source-free loader (`PERF003.C2.P7.T10/T11/T12`).

pub use super::telosc_staging::TeloscStagingError;
use crate::artifact::capture::ExecutableCaptureError;
use crate::artifact::validate::{ExecutableValidationError, ExecutableValidationFailure};
use crate::compiler::lib::CompilerError;
use crate::error::{PhError, VmBootstrapError};
use crate::modules::canonical_universe::{CanonicalCompilerImageView, CanonicalUniverseBuildError};
use crate::modules::compile::{CompiledProgram, EntrySelection, ProgramCompilationOptions, ProgramCompileError, ProgramCompiler};
use crate::modules::package_image::PackageCompilerImageError;
#[cfg(test)]
use std::cell::Cell;
use std::collections::{BTreeMap, BTreeSet};
use std::fs::File;
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::sync::Arc;
#[cfg(feature = "allocation-diagnostics")]
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::{Duration, Instant};
use telos_compiler_artifact::attribute::{AttributeArtifactSectionV1, AttributeSectionLimitsV1, attribute_section_schema};
use telos_compiler_artifact::container::{TeloscContainerBuilder, TeloscContainerView};
use telos_compiler_artifact::digest::{
    ArtifactDigest, ArtifactHasher, DOMAIN_METADATA, DOMAIN_MODULE_WORLD, DOMAIN_QUERY_IMAGE, DOMAIN_SEMANTIC_WORLD, DOMAIN_SOURCE,
};
use telos_compiler_artifact::executable::image::{ExecutableImageLimitsV1, ExecutableImageV1};
use telos_compiler_artifact::header::{
    MODULE_SEMANTIC_ABI_V3, QUERY_FINGERPRINT_ABI_CURRENT, SEMANTIC_ARTIFACT_ABI_CURRENT, STABLE_IDENTITY_SCHEMA_V1, TELOSC_CONTAINER_SCHEMA_V2,
    TELOSC_MIN_READER_SCHEMA_V2, TeloscHeaderV2,
};
use telos_compiler_artifact::identity::TeloscPackageIdentity;
use telos_compiler_artifact::limits::ValidationLimits;
use telos_compiler_artifact::metadata::{METADATA_SECTION_SCHEMA_V1, MetadataPreflightLimits, MetadataSectionError, MetadataSectionV1};
use telos_compiler_artifact::module_world::{ArtifactModuleId, AvailabilityAuthorityV1, AvailabilityProductV1, AvailabilityTimingV1, TargetV1};
use telos_compiler_artifact::module_world_v5::ModuleWorldV5;
use telos_compiler_artifact::module_world_v8::{MODULE_WORLD_SCHEMA_V8, ModuleWorldV8};
use telos_compiler_artifact::presentation::{DocumentationCoverageV1, DocumentationRetentionV1, PRESENTATION_SCHEMA_V2, PresentationSectionV1};
use telos_compiler_artifact::query::{QUERY_IMAGE_SCHEMA_V4, QueryImageV4};
use telos_compiler_artifact::section::{SectionFlags, SectionKind};
use telos_compiler_artifact::semantic::world::{SEMANTIC_WORLD_SCHEMA_CURRENT, SemanticWorldV4};
use telos_modules::{ModuleId, PackageAuthorityRegistrationError, ProjectError};
use telos_native_meta::NATIVE_SURFACE_SCHEMA_VERSION;
use telos_semantic::artifact::documentation::{owner_declaration_name, owner_module, project_documentation_records};
use telos_semantic::artifact::export::{export_query_image_v4, export_semantic_world_v4_with_runtime_requirements};
use telos_semantic::artifact::import::validate_and_import_semantic_world_with_attributes_and_module_world_and_project_universe_and_allocation_budget;
use telos_semantic::artifact::query::reconstruct_query_image_v4_with_allocation_budget;
use telos_semantic::canonical_image::{CanonicalImageError, CanonicalSemanticWorldId, CanonicalUniverseFormalImage, CanonicalWorldProvenance};
use telos_semantic::documentation::DocumentationOwnerId;
use telos_semantic::static_value::StaticExportContext;
use telos_semantic::types::store::artifact::TypeExportContext;
use telos_type_meta::allocation::{AllocationBudget, AllocationError};
use telos_type_meta::{SEMANTIC_MODEL_VERSION, SemanticMetadataBundle, TYPE_METADATA_SCHEMA_VERSION};

#[cfg(feature = "allocation-diagnostics")]
const LOAD_ALLOCATION_DIAGNOSTIC_STAGE_NAMES: [&str; 15] = [
    "container and provenance",
    "module DTO decode",
    "module materialization",
    "semantic DTO decode",
    "query DTO decode",
    "query DTO validation",
    "query product-reference validation",
    "query portable structural fingerprint validation",
    "semantic import",
    "metadata DTO decode",
    "semantic world identity",
    "query reconstruction",
    "metadata bundle materialization",
    "formal image publication",
    "loaded artifact publication",
];

#[cfg(feature = "allocation-diagnostics")]
static LOAD_ALLOCATION_DIAGNOSTIC_OBSERVED: [AtomicUsize; LOAD_ALLOCATION_DIAGNOSTIC_STAGE_NAMES.len()] =
    [const { AtomicUsize::new(usize::MAX) }; LOAD_ALLOCATION_DIAGNOSTIC_STAGE_NAMES.len()];
#[cfg(feature = "allocation-diagnostics")]
static LOAD_ALLOCATION_DIAGNOSTIC_LEDGER: [AtomicUsize; LOAD_ALLOCATION_DIAGNOSTIC_STAGE_NAMES.len()] =
    [const { AtomicUsize::new(usize::MAX) }; LOAD_ALLOCATION_DIAGNOSTIC_STAGE_NAMES.len()];

/// One cumulative boundary in the canonical Universe loader's allocation census.
#[cfg(feature = "allocation-diagnostics")]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct LoaderAllocationDiagnosticStage {
    pub name: &'static str,
    pub observed_bytes: usize,
    pub ledger_bytes: usize,
}

/// Clears cumulative loader allocation boundaries for the next focused measurement.
#[cfg(feature = "allocation-diagnostics")]
pub fn reset_loader_allocation_diagnostics() {
    for observed in &LOAD_ALLOCATION_DIAGNOSTIC_OBSERVED {
        observed.store(usize::MAX, Ordering::Relaxed);
    }
    for ledger in &LOAD_ALLOCATION_DIAGNOSTIC_LEDGER {
        ledger.store(usize::MAX, Ordering::Relaxed);
    }
}

/// Returns recorded cumulative loader allocation boundaries.
#[cfg(feature = "allocation-diagnostics")]
pub fn loader_allocation_diagnostic_stages() -> Vec<LoaderAllocationDiagnosticStage> {
    LOAD_ALLOCATION_DIAGNOSTIC_STAGE_NAMES
        .iter()
        .enumerate()
        .filter_map(|(index, name)| {
            let observed_bytes = LOAD_ALLOCATION_DIAGNOSTIC_OBSERVED[index].load(Ordering::Relaxed);
            let ledger_bytes = LOAD_ALLOCATION_DIAGNOSTIC_LEDGER[index].load(Ordering::Relaxed);
            (observed_bytes != usize::MAX && ledger_bytes != usize::MAX).then_some(LoaderAllocationDiagnosticStage {
                name,
                observed_bytes,
                ledger_bytes,
            })
        })
        .collect()
}

#[cfg(feature = "allocation-diagnostics")]
fn record_loader_allocation_diagnostic_stage(index: usize, allocations: &AllocationBudget) {
    let observed_bytes = telos_type_meta::allocation::current_observed_bytes().unwrap_or(usize::MAX);
    LOAD_ALLOCATION_DIAGNOSTIC_OBSERVED[index].store(observed_bytes, Ordering::Relaxed);
    LOAD_ALLOCATION_DIAGNOSTIC_LEDGER[index].store(allocations.requested(), Ordering::Relaxed);
}

#[cfg(not(feature = "allocation-diagnostics"))]
#[inline(always)]
fn record_loader_allocation_diagnostic_stage(_index: usize, _allocations: &AllocationBudget) {}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct TeloscCapabilities {
    pub module_world: bool,
    pub semantic_world: bool,
    pub query_image: bool,
    pub runtime_public_metadata: bool,
    pub portable_executable: bool,
    pub attribute_publication: bool,
    pub cli_schema: bool,
    pub registration_entries: bool,
}

impl TeloscCapabilities {
    pub const fn compiler_only_v1() -> Self {
        Self {
            module_world: true,
            semantic_world: true,
            query_image: true,
            runtime_public_metadata: true,
            portable_executable: false,
            attribute_publication: false,
            cli_schema: false,
            registration_entries: false,
        }
    }

    pub const fn full_v1() -> Self {
        Self {
            module_world: true,
            semantic_world: true,
            query_image: true,
            runtime_public_metadata: true,
            portable_executable: true,
            attribute_publication: false,
            cli_schema: false,
            registration_entries: false,
        }
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct TeloscBuildSummary {
    pub capabilities: TeloscCapabilities,
    pub module_world_bytes: usize,
    pub semantic_world_bytes: usize,
    pub query_image_bytes: usize,
    pub metadata_bytes: usize,
    pub attributes_bytes: usize,
    pub executable_bytes: usize,
    pub cli_schema_bytes: usize,
    pub artifact_digest: [u8; 32],
}

#[derive(Clone, Debug)]
pub struct BuiltUniverseTelosc {
    pub bytes: Vec<u8>,
    pub summary: TeloscBuildSummary,
}

#[derive(Clone, Copy, Debug, Default)]
pub struct TeloscLoadTimings {
    pub file_read: Duration,
    pub container_validation: Duration,
    pub section_validation: Duration,
    pub relocation: Duration,
    pub publication: Duration,
}

/// Typed compiler failure together with the source view retained at package capture.
#[derive(Debug, thiserror::Error)]
#[error("module `{module}` could not be compiled: {error}")]
pub struct ProgramCompilationFailure {
    /// Original typed compiler error.
    #[source]
    pub error: CompilerError,
    /// Canonical module identity.
    pub module: ModuleId,
    /// Source text available to the compiler.
    pub source_text: Arc<str>,
    /// Display path captured from the compiled module, when available.
    pub source_path: Option<PathBuf>,
}

#[derive(Debug, thiserror::Error)]
pub enum TeloscArtifactError {
    #[error("artifact validation error: {0}")]
    Artifact(#[from] telos_compiler_artifact::ArtifactError),
    #[error("artifact io error: {0}")]
    Io(#[from] std::io::Error),
    #[error("metadata transport error: {0}")]
    Metadata(#[from] telos_compiler_artifact::metadata::MetadataTransportError),
    #[error("canonical image error: {0}")]
    CanonicalImage(#[from] CanonicalImageError),
    #[error("capability error: {0}")]
    Capability(&'static str),
    /// An experimental compiler-only product has an unqualified obligation.
    #[error("compiler-only product unsupported: {0}")]
    CompilerOnlyUnsupported(&'static str),
    #[error("allocation budget exceeded: limit {limit_bytes} bytes")]
    BudgetExceeded { limit_bytes: usize },
    #[error("package compiler image error: {0}")]
    PackageCompilerImage(#[from] PackageCompilerImageError),
    #[error("VM bootstrap error: {0}")]
    VmBootstrap(#[from] VmBootstrapError),
    #[error("package compilation or materialization error: {0}")]
    ProgramExecution(#[from] PhError),
    #[error("package execution failed: {0}")]
    DriveExecution(#[from] crate::error::VmDriveError),
    /// Compiler failure with the source view available at executable capture.
    #[error(transparent)]
    ProgramCompilation(Box<ProgramCompilationFailure>),
    #[error("executable capture error: {0}")]
    ExecutableCapture(#[source] Box<ExecutableCaptureError>),
    #[error("executable validation error: {0}")]
    ExecutableValidation(#[from] ExecutableValidationFailure),
    #[error("compiler-generated executable validation error: {0}")]
    GeneratedExecutableValidation(#[source] ExecutableValidationFailure),
    #[error("compiler artifact staging error: {0}")]
    Staging(#[from] TeloscStagingError),
    #[error("project graph registration error: {0}")]
    Project(#[from] ProjectError),
    #[error("package authority registration error: {0}")]
    PackageAuthority(#[from] PackageAuthorityRegistrationError),
    #[error("compiler-generated executable invariant failed: {0}")]
    ExecutableInvariant(&'static str),
    #[error("canonical Universe construction error: {0}")]
    CanonicalUniverse(#[from] CanonicalUniverseBuildError),
}

impl From<ExecutableValidationError> for TeloscArtifactError {
    fn from(error: ExecutableValidationError) -> Self {
        Self::ExecutableValidation(error.into())
    }
}

impl From<ExecutableCaptureError> for TeloscArtifactError {
    fn from(error: ExecutableCaptureError) -> Self {
        Self::ExecutableCapture(Box::new(error))
    }
}

fn allocation_error(error: AllocationError, limit_bytes: usize) -> TeloscArtifactError {
    match error {
        AllocationError::Exhausted | AllocationError::Overflow | AllocationError::Failed => TeloscArtifactError::BudgetExceeded { limit_bytes },
        AllocationError::UnaccountedBoundary => TeloscArtifactError::Artifact(telos_compiler_artifact::ArtifactError::Allocation(error)),
    }
}

impl From<MetadataSectionError> for TeloscArtifactError {
    fn from(err: MetadataSectionError) -> Self {
        Self::Metadata(telos_compiler_artifact::metadata::MetadataTransportError::Envelope(err))
    }
}

/// Immutable loaded Universe compiler artifact (`PERF003.C2.P7.T12`).
pub struct LoadedUniverseArtifact {
    pub capabilities: TeloscCapabilities,
    header: TeloscHeaderV2,
    pub formal_image: Arc<CanonicalUniverseFormalImage>,
    pub metadata: Arc<SemanticMetadataBundle>,
    pub timings: TeloscLoadTimings,
    availability: Arc<telos_modules::AvailabilityContract>,
    executable: Option<crate::artifact::validate::ValidatedExecutableImage>,
    pub(crate) testing_framework_authority: super::testing_framework_authority::TestingFrameworkArtifactAuthority,
}

impl LoadedUniverseArtifact {
    /// Pins one exact testing-framework artifact digest at the trusted caller
    /// boundary. A package or artifact cannot designate itself.
    pub fn pin_testing_framework_artifact(&self, kind: telos_modules::TestingFrameworkPackage, digest: ArtifactDigest) {
        self.testing_framework_authority.pin(kind, digest);
    }

    /// Configure persistent compiler-issued receipts under a trusted toolchain
    /// directory. The caller must protect this directory as toolchain state.
    /// Universe identity scopes the receipts independently of host paths.
    pub fn configure_testing_framework_receipts(&self, trusted_root: &Path) -> Result<(), &'static str> {
        self.testing_framework_authority
            .set_receipt_root(trusted_root.join(self.artifact_digest().to_string()))
    }

    pub(crate) fn header(&self) -> &TeloscHeaderV2 {
        &self.header
    }

    /// Full digest of the artifact this Universe was loaded from, as
    /// authenticated by the container parser.
    pub fn artifact_digest(&self) -> telos_compiler_artifact::digest::ArtifactDigest {
        self.header.artifact_digest
    }

    pub(crate) fn availability(&self) -> &Arc<telos_modules::AvailabilityContract> {
        &self.availability
    }

    pub fn has_portable_executable(&self) -> bool {
        self.executable.is_some()
    }

    /// Constructs a fresh VM entirely from the validated artifact topology,
    /// metadata, native ABI, and portable executable image.
    pub fn new_vm(&self) -> Result<crate::vm::VM, crate::error::VmBootstrapError> {
        crate::artifact::materialize::bootstrap_vm(self)
    }

    pub(crate) fn executable(&self) -> Option<&crate::artifact::validate::ValidatedExecutableImage> {
        self.executable.as_ref()
    }

    pub fn compile_user_entry(&self, entry: EntrySelection) -> Result<CompiledProgram, ProgramCompileError> {
        self.compile_user_entry_with_options(entry, &ProgramCompilationOptions::default())
    }

    pub fn compile_user_entry_with_options(&self, entry: EntrySelection, options: &ProgramCompilationOptions) -> Result<CompiledProgram, ProgramCompileError> {
        let _intrinsic_scope = telos_semantic::runtime_intrinsic::VerifiedArtifactIntrinsicAuthority::scope(
            telos_semantic::RuntimeIntrinsicRegistry::verified_artifact_authority(&self.formal_image),
        );
        let populated;
        let effective_options = if options.enable_certified_wrapper_intrinsics
            && options.certified_wrappers.is_empty()
            && let Some(exec) = self.executable()
        {
            populated = options.with_universe_wrapper_authority(exec.wrapper_authority());
            &populated
        } else {
            options
        };
        ProgramCompiler::compile_entry_selection_with_options_image_and_availability(
            entry,
            self.formal_image.clone(),
            Arc::clone(&self.availability),
            effective_options,
        )
    }
}

#[cfg(test)]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum LoaderTestBoundary {
    ModuleImport,
    SemanticImport,
    QueryImport,
    MetadataValidation,
}

#[cfg(test)]
impl LoaderTestBoundary {
    const fn error_message(self) -> &'static str {
        match self {
            Self::ModuleImport => "test failure after module import",
            Self::SemanticImport => "test failure after semantic import",
            Self::QueryImport => "test failure after query import",
            Self::MetadataValidation => "test failure after metadata validation",
        }
    }
}

#[cfg(test)]
std::thread_local! {
    static LOADER_TEST_FAILURE_BOUNDARY: Cell<Option<LoaderTestBoundary>> = const { Cell::new(None) };
}

#[cfg(test)]
struct LoaderTestFailureGuard;

#[cfg(test)]
impl LoaderTestFailureGuard {
    fn after(boundary: LoaderTestBoundary) -> Self {
        LOADER_TEST_FAILURE_BOUNDARY.with(|slot| {
            assert!(slot.get().is_none(), "loader test failpoints cannot be nested");
            slot.set(Some(boundary));
        });
        Self
    }
}

#[cfg(test)]
impl Drop for LoaderTestFailureGuard {
    fn drop(&mut self) {
        LOADER_TEST_FAILURE_BOUNDARY.with(|slot| slot.set(None));
    }
}

#[cfg(test)]
fn maybe_fail_after(boundary: LoaderTestBoundary) -> Result<(), TeloscArtifactError> {
    let should_fail = LOADER_TEST_FAILURE_BOUNDARY.with(|slot| slot.get() == Some(boundary));
    if should_fail {
        Err(TeloscArtifactError::Capability(boundary.error_message()))
    } else {
        Ok(())
    }
}

/// Builds a deterministic `universe.telosc` compilation artifact from a canonical compiler image view (`PERF003.C2.P7.T11`).
pub fn build_universe_telosc(view: &CanonicalCompilerImageView<'_>, limits: &ValidationLimits) -> Result<BuiltUniverseTelosc, TeloscArtifactError> {
    let mut capabilities = TeloscCapabilities::compiler_only_v1();

    // 1. MODULE_WORLD
    let module_world = telos_modules::compiler_artifact::project_executable_module_world_v8(
        view.formal.modules(),
        view.linked,
        view.bootstrap_order,
        view.availability_after_bootstrap,
        limits,
    )
    .map_err(|e| TeloscArtifactError::CanonicalImage(CanonicalImageError::IncompletePublication(e.to_string())))?;
    let module_world_bytes = module_world
        .encode()
        .map_err(|e| TeloscArtifactError::CanonicalImage(CanonicalImageError::IncompletePublication(e.to_string())))?;
    // The Universe writes schema 8 so selector-aware imports, exports, and
    // linked routes survive publication; export reads the embedded V5 rows.
    let module_world = module_world.module_world.module_world;

    // 2. SEMANTIC_WORLD
    let snapshot = view.formal.snapshot();
    let identity = telos_semantic::metadata::stable_identity::StableIdentityContext::new(&snapshot.module_products.universe);
    let presentation = project_universe_documentation(snapshot, view.formal, &module_world, &identity, limits)?;
    let presentation_bytes = presentation
        .encode()
        .map_err(|error| TeloscArtifactError::CanonicalImage(CanonicalImageError::IncompletePublication(error.to_string())))?;
    let mut types = TypeExportContext::new(&snapshot.store, identity);
    let mut statics = StaticExportContext::new(view.formal.snapshot().static_values.as_ref());
    telos_semantic::artifact::roots::register_semantic_world_roots(snapshot, &mut types, &mut statics)?;
    statics.register_type_roots(&view.formal.snapshot().static_values, &mut types, limits)?;
    types.close_graph(&snapshot.store, limits)?;
    statics
        .close_graph(view.formal.snapshot().static_values.as_ref(), &types, limits)
        .map_err(|e| TeloscArtifactError::CanonicalImage(CanonicalImageError::IncompletePublication(e.to_string())))?;
    let semantic_world =
        export_semantic_world_v4_with_runtime_requirements(snapshot, &types, &statics, &module_world, view.linked.runtime_requirements(), limits)
            .map_err(|e| TeloscArtifactError::CanonicalImage(CanonicalImageError::IncompletePublication(e.to_string())))?;
    let semantic_world_bytes = semantic_world
        .encode()
        .map_err(|e| TeloscArtifactError::CanonicalImage(CanonicalImageError::IncompletePublication(e.to_string())))?;

    // 3. ATTRIBUTES (semantic publication)
    let semantic_attributes = telos_semantic::artifact::attribute_export::export_semantic_attributes(
        snapshot,
        &telos_semantic::artifact::projection::ArtifactProjectionScope::whole_image(),
        &types,
        limits,
    )
    .map_err(|e| TeloscArtifactError::CanonicalImage(CanonicalImageError::IncompletePublication(e.to_string())))?;
    let attributes_section = AttributeArtifactSectionV1 {
        error_recipes: telos_semantic::artifact::attribute_export::export_error_recipes(
            snapshot,
            &telos_semantic::artifact::projection::ArtifactProjectionScope::whole_image(),
            &types,
        ),
        semantic_modules: semantic_attributes,
        executable: None,
    };
    let attributes_bytes = if attributes_section.is_empty() {
        None
    } else {
        Some(
            attributes_section
                .encode()
                .map_err(|e| TeloscArtifactError::CanonicalImage(CanonicalImageError::IncompletePublication(e.to_string())))?,
        )
    };
    capabilities.attribute_publication = attributes_bytes.is_some();

    // 4. QUERY_IMAGE
    let query_image = export_query_image_v4(
        view.formal.query_image(),
        view.formal.dependency_fingerprints(),
        &module_world,
        &semantic_world,
        types.identity_context(),
        limits,
    )
    .map_err(|e| TeloscArtifactError::CanonicalImage(CanonicalImageError::IncompletePublication(e.to_string())))?;
    let query_image_bytes = query_image
        .encode()
        .map_err(|e| TeloscArtifactError::CanonicalImage(CanonicalImageError::IncompletePublication(e.to_string())))?;

    // 5. METADATA
    let package_identity = TeloscPackageIdentity::universe();
    let metadata_bytes = encode_universe_metadata(view.metadata, limits)?;

    // Header:
    let source_digest = canonical_source_digest(view.formal)?;
    let mut header_capabilities = telos_compiler_artifact::header::TeloscCapabilities::CANONICAL_COMPILER_IMAGE_V1
        | telos_compiler_artifact::header::TeloscCapabilities::RUNTIME_PUBLIC_METADATA
        | telos_compiler_artifact::header::TeloscCapabilities::PRESENTATION;
    if attributes_bytes.is_some() {
        header_capabilities |= telos_compiler_artifact::header::TeloscCapabilities::ATTRIBUTE_PUBLICATION;
    }
    let header = TeloscHeaderV2 {
        container_schema: TELOSC_CONTAINER_SCHEMA_V2,
        minimum_reader_schema: TELOSC_MIN_READER_SCHEMA_V2,
        package_identity,
        semantic_model_version: SEMANTIC_MODEL_VERSION,
        stable_identity_schema: STABLE_IDENTITY_SCHEMA_V1,
        module_semantic_abi: MODULE_SEMANTIC_ABI_V3,
        semantic_artifact_abi: SEMANTIC_ARTIFACT_ABI_CURRENT,
        query_fingerprint_abi: QUERY_FINGERPRINT_ABI_CURRENT,
        native_surface_schema_version: NATIVE_SURFACE_SCHEMA_VERSION,
        native_catalog_fingerprint: view.compatibility.native_catalog_fingerprint,
        type_metadata_schema_version: TYPE_METADATA_SCHEMA_VERSION,
        capabilities: header_capabilities,
        source_digest,
        interface_digest: ArtifactDigest::digest_domain(DOMAIN_MODULE_WORLD, &module_world_bytes),
        semantic_digest: ArtifactDigest::digest_domain(DOMAIN_SEMANTIC_WORLD, &semantic_world_bytes),
        query_digest: ArtifactDigest::digest_domain(DOMAIN_QUERY_IMAGE, &query_image_bytes),
        metadata_digest: ArtifactDigest::digest_domain(DOMAIN_METADATA, &metadata_bytes),
        artifact_digest: ArtifactDigest::ZERO,
        section_count: 5 + u32::from(attributes_bytes.is_some()),
    };

    let mut builder = TeloscContainerBuilder::new(header);
    builder.add_section(
        SectionKind::ModuleWorld,
        MODULE_WORLD_SCHEMA_V8,
        SectionFlags::REQUIRED,
        module_world_bytes.clone(),
    );
    builder.add_section(
        SectionKind::SemanticWorld,
        SEMANTIC_WORLD_SCHEMA_CURRENT,
        SectionFlags::REQUIRED,
        semantic_world_bytes.clone(),
    );
    builder.add_section(
        SectionKind::QueryImage,
        QUERY_IMAGE_SCHEMA_V4,
        SectionFlags::REQUIRED,
        query_image_bytes.clone(),
    );
    builder.add_section(
        SectionKind::Metadata,
        METADATA_SECTION_SCHEMA_V1,
        SectionFlags::REQUIRED,
        metadata_bytes.clone(),
    );
    let attributes_len = attributes_bytes.as_ref().map_or(0, Vec::len);
    if let Some(bytes) = attributes_bytes {
        builder.add_section(SectionKind::Attributes, attribute_section_schema(&bytes)?, SectionFlags::REQUIRED, bytes);
    }
    builder.add_section(SectionKind::Presentation, PRESENTATION_SCHEMA_V2, SectionFlags::empty(), presentation_bytes);

    let built_bytes = builder
        .build()
        .map_err(|e| TeloscArtifactError::CanonicalImage(CanonicalImageError::IncompletePublication(e.to_string())))?;

    // Self-validate output bytes
    let container_view = TeloscContainerView::parse(&built_bytes, limits)
        .map_err(|e| TeloscArtifactError::CanonicalImage(CanonicalImageError::IncompletePublication(e.to_string())))?;

    let summary = TeloscBuildSummary {
        capabilities,
        module_world_bytes: module_world_bytes.len(),
        semantic_world_bytes: semantic_world_bytes.len(),
        query_image_bytes: query_image_bytes.len(),
        metadata_bytes: metadata_bytes.len(),
        attributes_bytes: attributes_len,
        executable_bytes: 0,
        cli_schema_bytes: 0,
        artifact_digest: *container_view.header().artifact_digest.as_bytes(),
    };

    Ok(BuiltUniverseTelosc { bytes: built_bytes, summary })
}

fn project_universe_documentation(
    snapshot: &telos_semantic::snapshot::SemanticSnapshot,
    formal: &CanonicalUniverseFormalImage,
    module_world: &ModuleWorldV5,
    identity_context: &telos_semantic::metadata::stable_identity::StableIdentityContext<'_>,
    limits: &ValidationLimits,
) -> Result<PresentationSectionV1, TeloscArtifactError> {
    // Canonical compiler-image requests intentionally omit editor presentation
    // products, including the snapshot's cached documentation index. Rebuild
    // that presentation product from the retained canonical source units at
    // the artifact boundary so it is published without changing compiler
    // authority or requiring the semantic session to retain editor products.
    let documentation = Arc::new(telos_semantic::documentation::DocumentationIndex::build_from_sources(
        formal.sources().iter(),
        snapshot.source_index(),
        snapshot.callable_signatures(),
    ));
    let snapshot = snapshot.clone().with_documentation(Arc::clone(&documentation));

    let exported = module_world
        .modules
        .iter()
        .map(|row| {
            (
                row.identity.clone(),
                row.exports.iter().map(|export| export.internal_name.as_str()).collect::<BTreeSet<_>>(),
            )
        })
        .collect::<BTreeMap<_, _>>();
    let keep = |owner: &DocumentationOwnerId| -> bool {
        let Some(module) = owner_module(owner) else {
            return false;
        };
        let Some(name) = owner_declaration_name(owner) else {
            return matches!(owner, DocumentationOwnerId::Module(_));
        };
        exported
            .get(&telos_semantic::metadata::stable_identity::to_stable_module_with_context(
                &module,
                identity_context,
            ))
            .is_some_and(|names| names.contains(name.as_ref()))
    };
    let records = project_documentation_records(&documentation, identity_context, &keep);
    let owned_modules = formal.sources().keys().cloned().collect::<Vec<_>>();
    let is_exported = |module: &telos_modules::ModuleId, name: &str| -> bool {
        exported
            .get(&telos_semantic::metadata::stable_identity::to_stable_module_with_context(
                module,
                identity_context,
            ))
            .is_some_and(|names| names.contains(name))
    };
    let api_surface =
        telos_semantic::api_surface::build_api_surface(&snapshot, &owned_modules, DocumentationRetentionV1::Public, &is_exported, identity_context)
            .map_err(|error| TeloscArtifactError::CanonicalImage(CanonicalImageError::IncompletePublication(error.to_string())))?;
    let coverage = DocumentationCoverageV1 {
        documented_symbols: u32::try_from(records.len()).map_err(|_| {
            TeloscArtifactError::CanonicalImage(CanonicalImageError::IncompletePublication(
                "Universe documentation record count exceeds u32".into(),
            ))
        })?,
        total_symbols: u32::try_from(api_surface.total_eligible.max(records.len()))
            .map_err(|_| TeloscArtifactError::CanonicalImage(CanonicalImageError::IncompletePublication("Universe API symbol count exceeds u32".into())))?,
    };
    let type_projection =
        telos_semantic::api_surface::build_api_declaration_type_graph(&snapshot, &owned_modules, &api_surface.symbols, identity_context, limits)
            .map_err(|error| TeloscArtifactError::CanonicalImage(CanonicalImageError::IncompletePublication(error.to_string())))?;
    let mut section = PresentationSectionV1::with_api_surface(
        DocumentationRetentionV1::Public,
        coverage,
        api_surface.symbols,
        api_surface.signatures,
        api_surface.relationships,
        records,
    )
    .with_references(api_surface.references);
    section.type_graph = type_projection.graph;
    section.type_roots = type_projection.roots;
    section.type_facts = type_projection.facts;
    section.parameters = type_projection.parameters;
    section.constraints = type_projection.constraints;
    Ok(section)
}

fn encode_universe_metadata(metadata: &SemanticMetadataBundle, limits: &ValidationLimits) -> Result<Vec<u8>, TeloscArtifactError> {
    let preflight_limits = MetadataPreflightLimits {
        max_metadata_bytes: limits.max_metadata_bytes as usize,
        max_token_count: u32::try_from(limits.max_semantic_entries_per_family).unwrap_or(u32::MAX),
        max_container_count: u32::try_from(limits.max_semantic_entries_per_family).unwrap_or(u32::MAX),
        max_nesting_depth: u16::try_from(limits.max_recursion_depth).unwrap_or(u16::MAX),
    };
    let bundle_limits = telos_type_meta::ValidationLimits::default();
    let package_identity = TeloscPackageIdentity::universe();
    let package_digest = *package_identity.digest().as_bytes();
    let metadata_section =
        MetadataSectionV1::from_bundle(metadata, package_digest, &preflight_limits, &bundle_limits).map_err(TeloscArtifactError::Metadata)?;
    let metadata_bytes = metadata_section
        .encode()
        .map_err(|e| TeloscArtifactError::CanonicalImage(CanonicalImageError::IncompletePublication(e.to_string())))?;

    Ok(metadata_bytes)
}

/// Builds a deterministic compiler+executable Universe artifact from one
/// canonical source product. The executable capability is granted only after
/// core validation against that same product's compiler authority.
pub fn build_full_universe_telosc(
    canonical: &crate::modules::CanonicalUniverseProgram,
    limits: &ValidationLimits,
) -> Result<BuiltUniverseTelosc, TeloscArtifactError> {
    let view = canonical
        .compiler_image_view()
        .ok_or(TeloscArtifactError::Capability("canonical Universe product has no compiler image"))?;
    let compiler = build_universe_telosc(&view, limits)?;
    // Executable evidence slots must use the published graph's coordinates,
    // including on a cold build. Source-arena allocation order is not an ABI.
    let loaded = load_universe_telosc_from_bytes(&compiler.bytes, limits)?;
    let published = crate::modules::canonical_universe::build_canonical_universe_program_with_image(Some(loaded.formal_image.clone()))
        .map_err(TeloscArtifactError::CanonicalUniverse)?;
    relower_full_universe_telosc(&published, &compiler.bytes, limits)
}

#[cfg(test)]
pub(crate) fn build_full_universe_telosc_with_provider_and_case_capture_policy_for_test(
    provider: &telos_modules::UniverseSourceProvider,
    policy: crate::artifact::capture::CaseCapturePolicy,
    limits: &ValidationLimits,
    expected_selector: &str,
) -> Result<(BuiltUniverseTelosc, crate::modules::CanonicalUniverseProgram), TeloscArtifactError> {
    let canonical =
        crate::modules::canonical_universe::build_canonical_universe_program_with_provider(provider).map_err(TeloscArtifactError::CanonicalUniverse)?;
    let check_case_projection = |stage: &str, program: &crate::modules::CanonicalUniverseProgram| {
        let module = telos_modules::ModuleId::universe(telos_modules::ModulePath::from_components(vec![
            telos_modules::ModuleComponent::from_identifier("object").expect("object module name"),
        ]));
        let snapshot = program.formal_image().snapshot();
        let operations = &program
            .program()
            .modules
            .get(&module)
            .expect("Object module compiled")
            .lowering
            .case_trait_invocations;
        assert!(
            operations.values().any(|operation| operation.callable.selector.encode() == expected_selector),
            "{stage}: case fixture {expected_selector} was not projected; Object diagnostics: {:?}",
            snapshot.diagnostics.get(&module)
        );
    };
    check_case_projection("source analysis", &canonical);
    let view = canonical
        .compiler_image_view()
        .ok_or(TeloscArtifactError::Capability("canonical Universe product has no compiler image"))?;
    let compiler = build_universe_telosc(&view, limits)?;
    // Use the loaded compiler artifact's coordinates, while retaining the
    // provider graph for the source ASTs used by executable capture.
    let loaded = load_universe_telosc_from_bytes(&compiler.bytes, limits)?;
    let published = crate::modules::canonical_universe::build_canonical_universe_program_with_provider_and_formal_image(provider, loaded.formal_image.clone())
        .map_err(TeloscArtifactError::CanonicalUniverse)?;
    check_case_projection("loaded authority", &published);
    let built = relower_full_universe_telosc_with_capture_policy(&published, &compiler.bytes, limits, policy)?;
    Ok((built, published))
}

/// Reuses validated semantic compiler sections while regenerating metadata
/// and bytecode from their reconstructed formal world and current source ASTs.
/// Loaded formal images intentionally lack source-only export attachments.
pub(crate) fn relower_full_universe_telosc(
    canonical: &crate::modules::CanonicalUniverseProgram,
    compiler_bytes: &[u8],
    limits: &ValidationLimits,
) -> Result<BuiltUniverseTelosc, TeloscArtifactError> {
    relower_full_universe_telosc_with_capture_policy(
        canonical,
        compiler_bytes,
        limits,
        crate::artifact::capture::CaseCapturePolicy::PreserveForValidation,
    )
}

fn relower_full_universe_telosc_with_capture_policy(
    canonical: &crate::modules::CanonicalUniverseProgram,
    compiler_bytes: &[u8],
    limits: &ValidationLimits,
    policy: crate::artifact::capture::CaseCapturePolicy,
) -> Result<BuiltUniverseTelosc, TeloscArtifactError> {
    let view = canonical
        .compiler_image_view()
        .ok_or(TeloscArtifactError::Capability("canonical Universe product has no compiler image"))?;
    let compiler_view = TeloscContainerView::parse(compiler_bytes, limits)?;
    let metadata_bytes = encode_universe_metadata(view.metadata, limits)?;
    let (staged, executable_attributes) = match policy {
        crate::artifact::capture::CaseCapturePolicy::PreserveForValidation => {
            crate::artifact::capture::capture_canonical_universe_executable_with_attributes(canonical)
        }
        #[cfg(test)]
        crate::artifact::capture::CaseCapturePolicy::Reject => {
            crate::artifact::capture::capture_canonical_universe_executable_with_attributes_for_test(canonical, policy)
        }
        #[cfg(not(test))]
        crate::artifact::capture::CaseCapturePolicy::Reject => {
            return Err(TeloscArtifactError::Capability("case-trait capture is rejected by policy"));
        }
    }
    .map_err(TeloscArtifactError::from)?;
    let executable_limits = ExecutableImageLimitsV1::default();
    let mut budget = AllocationBudget::new(usize::try_from(limits.max_total_allocation_bytes).unwrap_or(usize::MAX));
    let image = Arc::new(ExecutableImageV1::decode(staged.payload(), limits, &executable_limits, &mut budget)?);
    #[cfg(test)]
    let fixture_image = (policy == crate::artifact::capture::CaseCapturePolicy::PreserveForValidation).then(|| Arc::clone(&image));
    crate::artifact::validate::validate_executable_image(image, view.linked.as_program(), view.formal, view.metadata, &executable_limits)
        .and_then(|validated| {
            validated.with_attributes(
                executable_attributes.as_ref().cloned().map(Arc::new),
                Some(&view.formal.snapshot().attribute_publications),
            )
        })
        .map_err(|error| {
            #[cfg(test)]
            if let (
                Some(image),
                ExecutableValidationError::UnknownSemanticIdentity {
                    pool,
                    family: "call environment",
                    row,
                },
            ) = (&fixture_image, &error)
            {
                let environment = image.semantic_pools.get(*pool).and_then(|pool| pool.call_environments.get(*row));
                eprintln!(
                    "provider fixture: rejected call environment {pool}:{row}, callable {:?}",
                    environment.map(|row| &row.callable)
                );
            }
            TeloscArtifactError::GeneratedExecutableValidation(error.into())
        })?;

    let existing_attributes_bytes = compiler_view.get_section(SectionKind::Attributes);
    let merged_attributes_bytes = if let Some(executable_attributes) = executable_attributes {
        let mut attr_section = match existing_attributes_bytes {
            Some(bytes) => AttributeArtifactSectionV1::decode(bytes, limits, &AttributeSectionLimitsV1::default())?,
            None => AttributeArtifactSectionV1::default(),
        };
        attr_section.executable = Some(executable_attributes);
        Some(attr_section.encode()?)
    } else {
        existing_attributes_bytes.map(|bytes| bytes.to_vec())
    };
    let attributes_len = merged_attributes_bytes.as_ref().map_or(0, Vec::len);

    let mut header = compiler_view.header().clone();
    header.capabilities |= telos_compiler_artifact::header::TeloscCapabilities::PORTABLE_EXECUTABLE;
    if merged_attributes_bytes.is_some() {
        header.capabilities |= telos_compiler_artifact::header::TeloscCapabilities::ATTRIBUTE_PUBLICATION;
    }
    header.artifact_digest = ArtifactDigest::ZERO;
    let presentation_bytes = compiler_view.get_section(SectionKind::Presentation);
    header.section_count = 5 + u32::from(presentation_bytes.is_some()) + u32::from(merged_attributes_bytes.is_some());
    header.metadata_digest = ArtifactDigest::digest_domain(DOMAIN_METADATA, &metadata_bytes);
    let mut builder = TeloscContainerBuilder::new(header);
    for (kind, schema) in [
        (SectionKind::ModuleWorld, MODULE_WORLD_SCHEMA_V8),
        (SectionKind::SemanticWorld, SEMANTIC_WORLD_SCHEMA_CURRENT),
        (SectionKind::QueryImage, QUERY_IMAGE_SCHEMA_V4),
    ] {
        let payload = compiler_view.require_section(kind).map_err(telos_compiler_artifact::ArtifactError::from)?;
        // Preserve the payload schema when attaching executable sections.
        // In particular, do not relabel an older semantic world as current.
        let schema = match kind {
            SectionKind::ModuleWorld => module_world_payload_schema(payload).unwrap_or(schema),
            SectionKind::SemanticWorld => payload
                .get(..4)
                .and_then(|prefix| <[u8; 4]>::try_from(prefix).ok())
                .map(u32::from_le_bytes)
                .unwrap_or(schema),
            _ => schema,
        };
        builder.add_section(kind, schema, SectionFlags::REQUIRED, payload.to_vec());
    }
    builder.add_section(
        SectionKind::Metadata,
        METADATA_SECTION_SCHEMA_V1,
        SectionFlags::REQUIRED,
        metadata_bytes.clone(),
    );
    if let Some(bytes) = merged_attributes_bytes {
        builder.add_section(SectionKind::Attributes, attribute_section_schema(&bytes)?, SectionFlags::REQUIRED, bytes);
    }
    builder.add_section(
        SectionKind::Executable,
        staged.schema_version(),
        SectionFlags::REQUIRED,
        staged.payload().to_vec(),
    );
    if let Some(bytes) = presentation_bytes {
        builder.add_section(SectionKind::Presentation, PRESENTATION_SCHEMA_V2, SectionFlags::empty(), bytes.to_vec());
    }
    let bytes = builder.build()?;
    let parsed = TeloscContainerView::parse(&bytes, limits)?;
    let mut capabilities = TeloscCapabilities::full_v1();
    capabilities.attribute_publication = attributes_len > 0;
    Ok(BuiltUniverseTelosc {
        summary: TeloscBuildSummary {
            capabilities,
            module_world_bytes: compiler_view
                .require_section(SectionKind::ModuleWorld)
                .map_err(telos_compiler_artifact::ArtifactError::from)?
                .len(),
            semantic_world_bytes: compiler_view
                .require_section(SectionKind::SemanticWorld)
                .map_err(telos_compiler_artifact::ArtifactError::from)?
                .len(),
            query_image_bytes: compiler_view
                .require_section(SectionKind::QueryImage)
                .map_err(telos_compiler_artifact::ArtifactError::from)?
                .len(),
            metadata_bytes: metadata_bytes.len(),
            attributes_bytes: attributes_len,
            executable_bytes: staged.payload().len(),
            cli_schema_bytes: 0,
            artifact_digest: *parsed.header().artifact_digest.as_bytes(),
        },
        bytes,
    })
}

/// Atomically writes `universe.telosc` via a same-directory temporary file (`PERF003.C2.P7.T11`).
pub fn write_universe_telosc(path: &Path, built: &BuiltUniverseTelosc) -> Result<(), TeloscArtifactError> {
    if built.summary.capabilities.portable_executable {
        return Err(TeloscArtifactError::Capability(
            "P7 compiler-only artifact must not declare PORTABLE_EXECUTABLE",
        ));
    }
    // The public build product is mutable: validate the actual bytes, including
    // every owner section, before touching the previous destination.
    load_universe_telosc_from_bytes(&built.bytes, &ValidationLimits::default())?;
    let parent = path.parent().filter(|p| !p.as_os_str().is_empty()).unwrap_or_else(|| Path::new("."));
    let mut temporary = tempfile::NamedTempFile::new_in(parent)?;
    temporary.write_all(&built.bytes)?;
    temporary.as_file().sync_all()?;
    temporary.persist(path).map_err(|error| error.error)?;
    Ok(())
}

/// Atomically writes a full compiler+executable Universe artifact.
pub fn write_full_universe_telosc(path: &Path, built: &BuiltUniverseTelosc) -> Result<(), TeloscArtifactError> {
    if !built.summary.capabilities.portable_executable {
        return Err(TeloscArtifactError::Capability("full writer requires PORTABLE_EXECUTABLE"));
    }
    load_universe_telosc_from_bytes(&built.bytes, &ValidationLimits::default())?;
    let parent = path.parent().filter(|p| !p.as_os_str().is_empty()).unwrap_or_else(|| Path::new("."));
    let mut temporary = tempfile::NamedTempFile::new_in(parent)?;
    temporary.write_all(&built.bytes)?;
    temporary.as_file().sync_all()?;
    temporary.persist(path).map_err(|error| error.error)?;
    Ok(())
}

/// Loads a compiled `universe.telosc` artifact from disk (`PERF003.C2.P7.T12`).
pub fn load_universe_telosc(path: &Path, limits: &ValidationLimits) -> Result<Arc<LoadedUniverseArtifact>, TeloscArtifactError> {
    load_universe_telosc_with_input(path, limits).map(|(loaded, _)| loaded)
}

/// Return the exact file input consumed under the normal loader budget so a
/// resident toolchain can compare later selections without a second open.
pub fn load_universe_telosc_with_input(path: &Path, limits: &ValidationLimits) -> Result<(Arc<LoadedUniverseArtifact>, Vec<u8>), TeloscArtifactError> {
    let t0 = Instant::now();
    #[cfg(feature = "perf-observability")]
    let perf_file_read = telos_observability::PerfContext::current_thread().span(telos_observability::PerfPhase::UniverseArtifactFileRead);
    let transaction_limit = usize::try_from(limits.max_total_allocation_bytes).map_err(|_| TeloscArtifactError::BudgetExceeded { limit_bytes: usize::MAX })?;
    let mut allocations = AllocationBudget::new(transaction_limit);
    let mut file = File::open(path)?;
    let file_len = file.metadata()?.len();
    if file_len > limits.max_artifact_bytes {
        return Err(TeloscArtifactError::BudgetExceeded {
            limit_bytes: limits.max_artifact_bytes as usize,
        });
    }
    let capacity = usize::try_from(file_len).map_err(|_| TeloscArtifactError::BudgetExceeded { limit_bytes: usize::MAX })?;
    let mut bytes = allocations.vector::<u8>(capacity).map_err(|error| allocation_error(error, transaction_limit))?;
    let mut chunk = [0u8; 8192];
    loop {
        let read = file.read(&mut chunk)?;
        if read == 0 {
            break;
        }
        let next = bytes
            .len()
            .checked_add(read)
            .filter(|len| *len as u64 <= limits.max_artifact_bytes)
            .ok_or(TeloscArtifactError::BudgetExceeded {
                limit_bytes: limits.max_artifact_bytes as usize,
            })?;
        let additional = next - bytes.len();
        allocations
            .grow_vector_exact(&mut bytes, additional)
            .map_err(|error| allocation_error(error, transaction_limit))?;
        bytes.extend_from_slice(&chunk[..read]);
    }
    let mut timings = TeloscLoadTimings {
        file_read: t0.elapsed(),
        ..Default::default()
    };
    #[cfg(feature = "perf-observability")]
    perf_file_read.finish(telos_observability::PerfOutcome::Success);
    let loaded = load_universe_telosc_from_bytes_with_timings_and_budget(&bytes, limits, &mut timings, &mut allocations)?;
    Ok((loaded, bytes))
}

/// Loads a compiled `universe.telosc` artifact from an in-memory buffer (`PERF003.C2.P7.T12`).
pub fn load_universe_telosc_from_bytes(bytes: &[u8], limits: &ValidationLimits) -> Result<Arc<LoadedUniverseArtifact>, TeloscArtifactError> {
    let mut timings = TeloscLoadTimings::default();
    let transaction_limit = usize::try_from(limits.max_total_allocation_bytes).map_err(|_| TeloscArtifactError::BudgetExceeded { limit_bytes: usize::MAX })?;
    let mut allocations = AllocationBudget::new(transaction_limit);
    load_universe_telosc_from_bytes_with_timings_and_budget(bytes, limits, &mut timings, &mut allocations)
}

/// Test-only/internal helper reporting load outcome and cumulative requested budget bytes.
#[doc(hidden)]
pub fn load_universe_telosc_from_bytes_with_allocation_summary(
    bytes: &[u8],
    limits: &ValidationLimits,
) -> (Result<Arc<LoadedUniverseArtifact>, TeloscArtifactError>, usize) {
    let mut timings = TeloscLoadTimings::default();
    let transaction_limit = usize::try_from(limits.max_total_allocation_bytes).unwrap_or(usize::MAX);
    let mut allocations = AllocationBudget::new(transaction_limit);
    let result = load_universe_telosc_from_bytes_with_timings_and_budget(bytes, limits, &mut timings, &mut allocations);
    let requested = allocations.requested();
    (result, requested)
}

/// Reads the schema prefix of a module-world payload.
fn module_world_payload_schema(payload: &[u8]) -> Option<u32> {
    payload.get(0..4).and_then(|bytes| bytes.try_into().ok()).map(u32::from_le_bytes)
}

/// Decodes a Universe module world: schema 8 directly, older schemas lifted
/// with empty linked-route and selector-import tables.
fn decode_universe_module_world(
    bytes: &[u8],
    limits: &ValidationLimits,
    allocations: &mut AllocationBudget,
) -> Result<ModuleWorldV8, telos_compiler_artifact::ArtifactError> {
    if module_world_payload_schema(bytes) == Some(MODULE_WORLD_SCHEMA_V8) {
        return ModuleWorldV8::decode_with_allocation_budget(bytes, limits, allocations);
    }
    let legacy = ModuleWorldV5::decode_any_with_allocation_budget(bytes, limits, allocations)?;
    Ok(ModuleWorldV8 {
        module_world: telos_compiler_artifact::module_world_v7::ModuleWorldV7::lift_v6(telos_compiler_artifact::module_world_v6::ModuleWorldV6 {
            module_world: legacy,
            function_exports: Vec::new(),
        })?,
        linked_routes: Vec::new(),
        selector_imports: Vec::new(),
    })
}

/// Materializes a decoded Universe module world. Schema-8 worlds keep their
/// linked routes and selector imports; lifted legacy worlds use the V7 loader.
fn load_universe_module_world(
    wire: &ModuleWorldV8,
    limits: &ValidationLimits,
    allocations: &mut AllocationBudget,
) -> Result<telos_modules::CanonicalExternalModuleWorld, telos_compiler_artifact::ArtifactError> {
    let projects = Arc::new(telos_modules::ProjectUniverse::new());
    // A schema-8 Universe always carries linked routes; empty tables mean the
    // world was lifted from a legacy V4 payload.
    if wire.linked_routes.is_empty() && wire.selector_imports.is_empty() {
        return telos_modules::compiler_artifact::load_module_world_v7_with_project_catalog_and_allocation_budget(
            &wire.module_world,
            limits,
            allocations,
            projects,
        );
    }
    telos_modules::compiler_artifact::load_module_world_v8_with_project_catalog_and_allocation_budget(wire, limits, allocations, projects)
}

fn load_universe_telosc_from_bytes_with_timings_and_budget(
    bytes: &[u8],
    limits: &ValidationLimits,
    timings: &mut TeloscLoadTimings,
    allocations: &mut AllocationBudget,
) -> Result<Arc<LoadedUniverseArtifact>, TeloscArtifactError> {
    macro_rules! universe_stage {
        ($phase:ident, $operation:expr) => {{
            #[cfg(feature = "perf-observability")]
            let result = {
                let perf = telos_observability::PerfContext::current_thread();
                if perf.collects_details() {
                    perf.with_span_result(
                        telos_observability::PerfPhase::$phase,
                        |_| $operation,
                        |_| telos_observability::PerfOutcome::OtherFailure,
                    )
                } else {
                    $operation
                }
            };
            #[cfg(not(feature = "perf-observability"))]
            let result = $operation;
            result
        }};
    }
    let transaction_limit = usize::try_from(limits.max_total_allocation_bytes).unwrap_or(usize::MAX);
    let t_container = Instant::now();
    #[cfg(feature = "perf-observability")]
    let perf_container = telos_observability::PerfContext::current_thread().span(telos_observability::PerfPhase::UniverseArtifactContainerValidation);
    let container = TeloscContainerView::parse_with_allocation_budget(bytes, limits, allocations)?;
    validate_reader_header(container.header())?;
    let header = container
        .header()
        .clone_with_allocation_budget(allocations)
        .map_err(|error| allocation_error(error, transaction_limit))?;
    timings.container_validation = t_container.elapsed();
    #[cfg(feature = "perf-observability")]
    perf_container.finish(telos_observability::PerfOutcome::Success);

    let t_section = Instant::now();
    #[cfg(feature = "perf-observability")]
    let mut perf_sections = telos_observability::PerfContext::current_thread().span(telos_observability::PerfPhase::UniverseArtifactSectionValidation);
    #[cfg(feature = "perf-observability")]
    if telos_observability::PerfContext::current_thread().collects_details() {
        perf_sections.tag("artifact_digest", header.artifact_digest.to_string());
        perf_sections.tag("limits", format!("{limits:?}"));
    }
    #[cfg(feature = "perf-observability")]
    let perf_sections_context = perf_sections.child_context().install_current_thread();
    // Stage generic transport without allocating or relocating native products.
    // Universe bootstrap semantics remain a separate publication policy.
    let staged = universe_stage!(
        UniverseArtifactSectionStaging,
        super::telosc_staging::StagedCompilerSections::from_compatible_container(&container)
    )?;
    let module_world_sec = staged.module_world;
    let semantic_world_sec = staged.semantic_world;
    let query_image_sec = staged.query_image;
    let metadata_sec = staged.metadata;
    let attributes_sec = staged.attributes;
    let executable_sec = staged.executable;
    let portable_executable = executable_sec.is_some();
    record_loader_allocation_diagnostic_stage(0, allocations);

    let module_world_v8 = universe_stage!(
        UniverseArtifactModuleDecode,
        decode_universe_module_world(module_world_sec, limits, allocations)
    )?;
    record_loader_allocation_diagnostic_stage(1, allocations);
    let modules = universe_stage!(
        UniverseArtifactModuleMaterialize,
        load_universe_module_world(&module_world_v8, limits, allocations)
    )?;
    let module_world_v4 = module_world_v8.module_world.module_world;
    record_loader_allocation_diagnostic_stage(2, allocations);
    #[cfg(test)]
    maybe_fail_after(LoaderTestBoundary::ModuleImport)?;

    let semantic_world_v4 = universe_stage!(
        UniverseArtifactSemanticDecode,
        SemanticWorldV4::decode_with_allocation_budget(semantic_world_sec, limits, allocations)
    )?;
    universe_stage!(
        UniverseArtifactExecutionAuthority,
        module_world_v4.validate_execution_authority_with_allocation_budget(&semantic_world_v4.module_execution_authority, allocations)
    )?;
    record_loader_allocation_diagnostic_stage(3, allocations);
    let attributes_section = universe_stage!(
        UniverseArtifactAttributesDecode,
        attributes_sec
            .map(|bytes| AttributeArtifactSectionV1::decode_with_allocation_budget(bytes, limits, &AttributeSectionLimitsV1::default(), allocations))
            .transpose()
    )?;
    let query_v4 = universe_stage!(
        UniverseArtifactQueryDecode,
        QueryImageV4::decode_with_allocation_budget(query_image_sec, limits, allocations)
    )?;
    record_loader_allocation_diagnostic_stage(4, allocations);
    // `decode_with_allocation_budget` already executed `validate(limits)`
    // before committing its child budget; preserve the stage accounting line
    // without running the identical structural pass a second time.
    record_loader_allocation_diagnostic_stage(5, allocations);
    universe_stage!(
        UniverseArtifactQueryReferences,
        query_v4.validate_product_references(&module_world_v4, &semantic_world_v4)
    )?;
    record_loader_allocation_diagnostic_stage(6, allocations);
    universe_stage!(
        UniverseArtifactQueryFingerprints,
        query_v4.validate_portable_structural_fingerprints_v4(&semantic_world_v4)
    )?;
    record_loader_allocation_diagnostic_stage(7, allocations);

    let parts = universe_stage!(
        UniverseArtifactSemanticImport,
        validate_and_import_semantic_world_with_attributes_and_module_world_and_project_universe_and_allocation_budget(
            semantic_world_v4,
            attributes_section.as_ref(),
            &module_world_v4,
            modules.linked().universe.as_ref(),
            limits,
            allocations,
        )
    )?;
    record_loader_allocation_diagnostic_stage(8, allocations);
    #[cfg(test)]
    maybe_fail_after(LoaderTestBoundary::SemanticImport)?;

    let meta_v1 = universe_stage!(
        UniverseArtifactMetadataDecode,
        MetadataSectionV1::decode_with_allocation_budget(metadata_sec, limits, allocations)
    )?;
    record_loader_allocation_diagnostic_stage(9, allocations);
    timings.section_validation = t_section.elapsed();
    #[cfg(feature = "perf-observability")]
    drop(perf_sections_context);
    #[cfg(feature = "perf-observability")]
    perf_sections.finish(telos_observability::PerfOutcome::Success);

    let t_reloc = Instant::now();
    #[cfg(feature = "perf-observability")]
    let perf_relocation = telos_observability::PerfContext::current_thread().span(telos_observability::PerfPhase::UniverseArtifactRelocation);
    #[cfg(feature = "perf-observability")]
    let perf_relocation_context = perf_relocation.child_context().install_current_thread();
    let package = container
        .header()
        .package_identity
        .clone_with_allocation_budget(allocations)
        .map_err(|error| allocation_error(error, transaction_limit))?;
    let compatibility = telos_compiler_artifact::CanonicalCompatibilityIdentity {
        package,
        source_digest: container.header().source_digest,
        interface_digest: container.header().interface_digest,
        semantic_digest: container.header().semantic_digest,
        semantic_model_version: container.header().semantic_model_version,
        stable_identity_schema: container.header().stable_identity_schema,
        module_semantic_abi: container.header().module_semantic_abi,
        semantic_artifact_abi: container.header().semantic_artifact_abi,
        query_fingerprint_abi: container.header().query_fingerprint_abi,
        native_surface_schema_version: container.header().native_surface_schema_version,
        native_catalog_fingerprint: container.header().native_catalog_fingerprint,
        type_metadata_schema_version: container.header().type_metadata_schema_version,
    };
    let world_id = CanonicalSemanticWorldId::for_artifact_world(1, container.header().source_digest, compatibility);
    record_loader_allocation_diagnostic_stage(10, allocations);

    let (query_image, fingerprints) = universe_stage!(
        UniverseArtifactQueryReconstruct,
        reconstruct_query_image_v4_with_allocation_budget(query_v4, &parts.snapshot, &world_id, &modules, limits, allocations)
    )?;
    record_loader_allocation_diagnostic_stage(11, allocations);
    #[cfg(test)]
    maybe_fail_after(LoaderTestBoundary::QueryImport)?;

    let preflight_limits = MetadataPreflightLimits {
        max_metadata_bytes: limits.max_metadata_bytes as usize,
        max_token_count: u32::try_from(limits.max_semantic_entries_per_family).unwrap_or(u32::MAX),
        max_container_count: u32::try_from(limits.max_semantic_entries_per_family).unwrap_or(u32::MAX),
        max_nesting_depth: u16::try_from(limits.max_recursion_depth).unwrap_or(u16::MAX),
    };
    let bundle_limits = telos_type_meta::ValidationLimits::default();
    let expected_package_digest = *container.header().package_identity.digest().as_bytes();
    let metadata_bundle = universe_stage!(
        UniverseArtifactMetadataMaterialize,
        meta_v1.decode_bundle_with_allocation_budget(&preflight_limits, &bundle_limits, &expected_package_digest, allocations)
    )?;
    validate_bootstrap_availability_contract(&module_world_v4, &metadata_bundle)?;
    let availability = import_bootstrap_availability_contract_with_budget(&module_world_v4, &modules, allocations)?;
    record_loader_allocation_diagnostic_stage(12, allocations);
    #[cfg(test)]
    maybe_fail_after(LoaderTestBoundary::MetadataValidation)?;

    let modules = allocations.arc(modules).map_err(|error| allocation_error(error, transaction_limit))?;
    let formal_image = universe_stage!(
        UniverseArtifactFormalImage,
        CanonicalUniverseFormalImage::from_loaded_artifact(world_id, modules, parts.snapshot, query_image, fingerprints, allocations)
    )?;
    record_loader_allocation_diagnostic_stage(13, allocations);

    timings.relocation = t_reloc.elapsed();
    #[cfg(feature = "perf-observability")]
    drop(perf_relocation_context);
    #[cfg(feature = "perf-observability")]
    perf_relocation.finish(telos_observability::PerfOutcome::Success);

    let _intrinsic_scope = telos_semantic::runtime_intrinsic::VerifiedArtifactIntrinsicAuthority::scope(
        telos_semantic::RuntimeIntrinsicRegistry::verified_artifact_authority(&formal_image),
    );
    let metadata_bundle = allocations.arc(metadata_bundle).map_err(|error| allocation_error(error, transaction_limit))?;
    let executable_attributes = attributes_section.as_ref().and_then(|section| section.executable.clone());
    let executable = if let Some(bytes) = executable_sec {
        let executable_limits = ExecutableImageLimitsV1::default();
        let decoded = universe_stage!(
            UniverseArtifactExecutableDecode,
            ExecutableImageV1::decode(bytes, limits, &executable_limits, allocations)
        )?;
        let image = allocations.arc(decoded).map_err(|error| allocation_error(error, transaction_limit))?;
        validate_executable_bootstrap_schedule(&module_world_v4, &image)?;
        let executable_attributes = executable_attributes
            .map(|attr| allocations.arc(attr).map_err(|error| allocation_error(error, transaction_limit)))
            .transpose()?;
        Some(
            universe_stage!(
                UniverseArtifactExecutableValidate,
                crate::artifact::validate::validate_executable_image(image, formal_image.linked(), &formal_image, &metadata_bundle, &executable_limits)
                    .and_then(|validated| validated.with_attributes(executable_attributes, Some(&formal_image.snapshot().attribute_publications)))
            )
            .map_err(|error| TeloscArtifactError::ExecutableValidation(error.into()))?,
        )
    } else {
        if executable_attributes.is_some() {
            return Err(TeloscArtifactError::Capability(
                "compiler-only Universe artifact must not carry executable attribute recipes",
            ));
        }
        None
    };
    let mut capabilities = if portable_executable {
        TeloscCapabilities::full_v1()
    } else {
        TeloscCapabilities::compiler_only_v1()
    };
    capabilities.attribute_publication = attributes_section.is_some();
    let loaded = finish_loaded_universe_telosc(
        capabilities,
        &meta_v1,
        &preflight_limits,
        &expected_package_digest,
        allocations,
        header,
        formal_image,
        metadata_bundle,
        availability,
        executable,
        *timings,
    )?;
    record_loader_allocation_diagnostic_stage(14, allocations);
    Ok(loaded)
}

/// Validates metadata section preflight and constructs `Arc<LoadedUniverseArtifact>` (`PERF003.C2.P7.T10/T12`).
#[allow(
    clippy::too_many_arguments,
    reason = "Publication consumes separately validated sections, runtime authority, allocation, and timing state"
)]
pub(crate) fn finish_loaded_universe_telosc(
    capabilities: TeloscCapabilities,
    _metadata_section: &MetadataSectionV1,
    _metadata_limits: &MetadataPreflightLimits,
    _expected_package_digest: &[u8; 32],
    allocation_budget: &mut AllocationBudget,
    header: TeloscHeaderV2,
    formal_image: Arc<CanonicalUniverseFormalImage>,
    metadata: Arc<SemanticMetadataBundle>,
    availability: Arc<telos_modules::AvailabilityContract>,
    executable: Option<crate::artifact::validate::ValidatedExecutableImage>,
    mut timings: TeloscLoadTimings,
) -> Result<Arc<LoadedUniverseArtifact>, TeloscArtifactError> {
    if !capabilities.module_world || !capabilities.semantic_world || !capabilities.query_image || !capabilities.runtime_public_metadata {
        return Err(TeloscArtifactError::Capability("missing required compiler-only capability"));
    }
    let t_pub = Instant::now();
    #[cfg(feature = "perf-observability")]
    let perf_publication = telos_observability::PerfContext::current_thread().span(telos_observability::PerfPhase::UniverseArtifactPublication);
    let transaction_limit = allocation_budget.remaining().saturating_add(allocation_budget.requested());
    let artifact = allocation_budget
        .arc(LoadedUniverseArtifact {
            capabilities,
            header,
            formal_image,
            metadata,
            availability,
            timings: {
                timings.publication = t_pub.elapsed();
                timings
            },
            executable,
            testing_framework_authority: Default::default(),
        })
        .map_err(|error| allocation_error(error, transaction_limit))?;
    #[cfg(feature = "perf-observability")]
    perf_publication.finish(telos_observability::PerfOutcome::Success);
    Ok(artifact)
}

fn availability_error(message: impl Into<String>) -> TeloscArtifactError {
    TeloscArtifactError::CanonicalImage(CanonicalImageError::IncompletePublication(message.into()))
}

fn has_bootstrap_proof(
    module_world: &ModuleWorldV5,
    module: ArtifactModuleId,
    binding: Option<&str>,
    product: AvailabilityProductV1,
    authority: AvailabilityAuthorityV1,
    available_at: AvailabilityTimingV1,
) -> bool {
    module_world.bootstrap_availability.iter().any(|proof| {
        let target_matches = match (&proof.target, binding) {
            (TargetV1::Module { module: candidate }, None) => *candidate == module,
            (TargetV1::Binding { module: candidate, name }, Some(binding)) => *candidate == module && name == binding,
            _ => false,
        };
        target_matches && proof.product == product && proof.authority == authority && proof.available_at == available_at
    })
}

fn module_for_native_binding(module_world: &ModuleWorldV5, binding: &telos_native_meta::UniverseBindingSpec) -> Option<ArtifactModuleId> {
    let path = binding.key.source_path();
    module_world
        .modules
        .iter()
        .position(|row| row.identity.path.len() == path.len() && row.identity.path.iter().zip(path.iter()).all(|(left, right)| left.as_ref() == *right))
        .and_then(|index| u32::try_from(index).ok())
        .map(ArtifactModuleId)
}

fn proof_targets_native_binding(module_world: &ModuleWorldV5, module: ArtifactModuleId, name: &str) -> bool {
    telos_native_meta::UNIVERSE_BINDINGS
        .iter()
        .any(|binding| binding.name == name && module_for_native_binding(module_world, binding).is_some_and(|candidate| candidate == module))
}

/// Cross-validates the complete reusable V4 contract against independent module
/// slots, the native binding catalog, metadata roots and the transported
/// bootstrap schedule. V3 requirement witnesses are intentionally not used as
/// a source of reusable availability authority.
fn validate_bootstrap_availability_contract(module_world: &ModuleWorldV5, metadata: &SemanticMetadataBundle) -> Result<(), TeloscArtifactError> {
    use telos_compiler_artifact::module_world::{AvailabilityAuthorityV1 as Authority, AvailabilityProductV1 as Product, AvailabilityTimingV1 as Timing};

    // Every transported proof must name a product independently justified by
    // one of the canonical authorities.
    for proof in &module_world.bootstrap_availability {
        let (module, binding) = match &proof.target {
            TargetV1::Module { module } => (*module, None),
            TargetV1::Binding { module, name } => (*module, Some(name.as_str())),
        };
        let row = module_world
            .modules
            .get(module.0 as usize)
            .ok_or_else(|| availability_error("bootstrap availability target module is absent"))?;
        let is_local_global = |name: &str| row.globals.iter().any(|global| global.name == name);

        let justified = match (&proof.authority, &proof.product, binding) {
            (Authority::SemanticIdentityCatalog, Product::CanonicalIdentity, None) => true,
            (Authority::SemanticIdentityCatalog, Product::CanonicalIdentity, Some(name)) => is_local_global(name),
            (Authority::NativeModuleMaterialization, Product::RuntimeObject, None) => true,
            (Authority::NativeBindingCatalog, Product::RuntimeObject, Some(name)) => proof_targets_native_binding(module_world, module, name),
            (Authority::FullyInitializedUniverse, Product::RuntimeObject | Product::SourceInitializedValue, None) => {
                module_world.bootstrap_modules.contains(&module)
            }
            (Authority::FullyInitializedUniverse, Product::SourceInitializedValue, Some(name)) => {
                module_world.bootstrap_modules.contains(&module) && is_local_global(name)
            }
            (Authority::FullyInitializedUniverse, Product::MetadataDescriptor, None) => metadata.module_roots.iter().any(|root| root.module == row.identity),
            _ => false,
        };
        if !justified {
            return Err(availability_error(format!(
                "bootstrap availability proof has no independent authority: {proof:?}"
            )));
        }
    }

    // Native floor completeness.
    for (index, row) in module_world.modules.iter().enumerate() {
        let module = ArtifactModuleId(u32::try_from(index).map_err(|_| availability_error("module index exceeds u32"))?);
        for (product, authority) in [
            (Product::CanonicalIdentity, Authority::SemanticIdentityCatalog),
            (Product::RuntimeObject, Authority::NativeModuleMaterialization),
        ] {
            if !has_bootstrap_proof(module_world, module, None, product, authority, Timing::BeforeSourceExecution) {
                return Err(availability_error(format!(
                    "bootstrap availability is missing native-floor module proof for {:?}",
                    row.identity
                )));
            }
        }
        for global in &row.globals {
            if !has_bootstrap_proof(
                module_world,
                module,
                Some(&global.name),
                Product::CanonicalIdentity,
                Authority::SemanticIdentityCatalog,
                Timing::BeforeSourceExecution,
            ) {
                return Err(availability_error(format!(
                    "bootstrap availability is missing canonical identity proof for {:?}::{}",
                    row.identity, global.name
                )));
            }
        }
    }

    for binding in telos_native_meta::UNIVERSE_BINDINGS {
        let module = module_for_native_binding(module_world, binding)
            .ok_or_else(|| availability_error(format!("native binding module is outside the closed module world: {:?}", binding.key)))?;
        if !has_bootstrap_proof(
            module_world,
            module,
            Some(binding.name),
            Product::RuntimeObject,
            Authority::NativeBindingCatalog,
            Timing::BeforeSourceExecution,
        ) {
            return Err(availability_error(format!(
                "bootstrap availability is missing native binding proof for {}",
                binding.name
            )));
        }
    }

    // Post-bootstrap source/runtime completeness.
    for module in &module_world.bootstrap_modules {
        let row = module_world
            .modules
            .get(module.0 as usize)
            .ok_or_else(|| availability_error("bootstrap module is absent"))?;
        for product in [Product::RuntimeObject, Product::SourceInitializedValue] {
            if !has_bootstrap_proof(
                module_world,
                *module,
                None,
                product,
                Authority::FullyInitializedUniverse,
                Timing::AfterBootstrap,
            ) {
                return Err(availability_error(format!(
                    "bootstrap availability is missing post-bootstrap module proof for {:?}",
                    row.identity
                )));
            }
        }
        for global in &row.globals {
            if !has_bootstrap_proof(
                module_world,
                *module,
                Some(&global.name),
                Product::SourceInitializedValue,
                Authority::FullyInitializedUniverse,
                Timing::AfterBootstrap,
            ) {
                return Err(availability_error(format!(
                    "bootstrap availability is missing source-initialized binding proof for {:?}::{}",
                    row.identity, global.name
                )));
            }
        }
    }

    // Metadata roots are independent of whether the owning source initializer
    // appears in the eager source-bootstrap schedule.
    for root in metadata.module_roots.iter() {
        let index = module_world
            .modules
            .iter()
            .position(|row| row.identity == root.module)
            .ok_or_else(|| availability_error(format!("metadata root module is outside the closed module world: {:?}", root.module)))?;
        let module = ArtifactModuleId(u32::try_from(index).map_err(|_| availability_error("module index exceeds u32"))?);
        if !has_bootstrap_proof(
            module_world,
            module,
            None,
            Product::MetadataDescriptor,
            Authority::FullyInitializedUniverse,
            Timing::AfterBootstrap,
        ) {
            return Err(availability_error(format!(
                "bootstrap availability is missing metadata descriptor proof for {:?}",
                root.module
            )));
        }
    }

    Ok(())
}

fn live_module_id_with_budget(
    module_world: &ModuleWorldV5,
    modules: &telos_modules::CanonicalExternalModuleWorld,
    id: ArtifactModuleId,
    allocations: &mut AllocationBudget,
) -> Result<telos_modules::ModuleId, TeloscArtifactError> {
    let row = module_world
        .modules
        .get(id.0 as usize)
        .ok_or_else(|| availability_error("bootstrap availability module is absent"))?;
    let live = modules
        .linked()
        .modules
        .keys()
        .find(|candidate| {
            candidate.project.is_universe()
                && candidate.path.components().len() == row.path.len()
                && candidate
                    .path
                    .components()
                    .iter()
                    .zip(row.path.iter())
                    .all(|(left, right)| left.as_str() == right.as_str())
        })
        .ok_or_else(|| availability_error("bootstrap availability module has no exact live identity"))?;
    let transaction_limit = allocations.remaining().saturating_add(allocations.requested());
    live.clone_with_allocation_budget(allocations)
        .map_err(|error| allocation_error(error, transaction_limit))
}

fn import_bootstrap_availability_contract_with_budget(
    module_world: &ModuleWorldV5,
    modules: &telos_modules::CanonicalExternalModuleWorld,
    allocations: &mut AllocationBudget,
) -> Result<Arc<telos_modules::AvailabilityContract>, TeloscArtifactError> {
    use telos_modules::{AvailabilityAuthority, AvailabilityProof, RuntimeRequirementProduct, RuntimeRequirementTarget, RuntimeRequirementTiming};

    let transaction_limit = allocations.remaining().saturating_add(allocations.requested());
    let mut proofs = allocations
        .vector::<AvailabilityProof>(module_world.bootstrap_availability.len())
        .map_err(|error| allocation_error(error, transaction_limit))?;

    for wire in &module_world.bootstrap_availability {
        let target = match &wire.target {
            TargetV1::Module { module } => RuntimeRequirementTarget::Module(live_module_id_with_budget(module_world, modules, *module, allocations)?),
            TargetV1::Binding { module, name } => RuntimeRequirementTarget::Binding {
                module: live_module_id_with_budget(module_world, modules, *module, allocations)?,
                name: allocations.boxed_str(name).map_err(|error| allocation_error(error, transaction_limit))?,
            },
        };
        let product = match wire.product {
            AvailabilityProductV1::CanonicalIdentity => RuntimeRequirementProduct::CanonicalIdentity,
            AvailabilityProductV1::MetadataDescriptor => RuntimeRequirementProduct::MetadataDescriptor,
            AvailabilityProductV1::RuntimeObject => RuntimeRequirementProduct::RuntimeObject,
            AvailabilityProductV1::SourceInitializedValue => RuntimeRequirementProduct::SourceInitializedValue,
        };
        let authority = match wire.authority {
            AvailabilityAuthorityV1::SemanticIdentityCatalog => AvailabilityAuthority::SemanticIdentityCatalog,
            AvailabilityAuthorityV1::NativeBindingCatalog => AvailabilityAuthority::NativeBindingCatalog,
            AvailabilityAuthorityV1::NativeModuleMaterialization => AvailabilityAuthority::NativeModuleMaterialization,
            AvailabilityAuthorityV1::SemanticMetadataBundle => AvailabilityAuthority::SemanticMetadataBundle,
            AvailabilityAuthorityV1::CanonicalSourceInitializer => AvailabilityAuthority::CanonicalSourceInitializer,
            AvailabilityAuthorityV1::FullyInitializedUniverse => AvailabilityAuthority::FullyInitializedUniverse,
        };
        let available_at = match wire.available_at {
            AvailabilityTimingV1::BeforeSourceExecution => RuntimeRequirementTiming::BeforeSourceExecution,
            AvailabilityTimingV1::DuringModuleInitializer => RuntimeRequirementTiming::DuringModuleInitializer,
            AvailabilityTimingV1::AfterBootstrap => RuntimeRequirementTiming::AfterBootstrap,
        };
        proofs.push(AvailabilityProof {
            target,
            product,
            authority,
            available_at,
        });
    }

    let contract = telos_modules::AvailabilityContract::from_canonical_proofs(proofs).map_err(availability_error)?;
    allocations.arc(contract).map_err(|error| allocation_error(error, transaction_limit))
}

fn validate_executable_bootstrap_schedule(module_world: &ModuleWorldV5, image: &ExecutableImageV1) -> Result<(), TeloscArtifactError> {
    if module_world.bootstrap_modules.len() != image.bootstrap.eager_modules.len() {
        return Err(TeloscArtifactError::ExecutableInvariant(
            "executable eager bootstrap schedule length disagrees with ModuleWorldV4",
        ));
    }
    for (module, eager) in module_world.bootstrap_modules.iter().zip(image.bootstrap.eager_modules.iter()) {
        let identity = &module_world
            .modules
            .get(module.0 as usize)
            .ok_or(TeloscArtifactError::ExecutableInvariant("ModuleWorldV4 bootstrap module is absent"))?
            .identity;
        if identity != &eager.module {
            return Err(TeloscArtifactError::ExecutableInvariant(
                "executable eager bootstrap schedule identity/order disagrees with ModuleWorldV4",
            ));
        }
    }
    Ok(())
}

/// Universe identity and bootstrap capability policy. Shared ABI and section
/// provenance checks live in the package-neutral transport staging layer.
fn validate_reader_header(header: &TeloscHeaderV2) -> Result<(), TeloscArtifactError> {
    use telos_compiler_artifact::ValidationError;
    use telos_compiler_artifact::header::TeloscCapabilities as WireCapabilities;
    if !header.package_identity.is_exact_universe() {
        return Err(telos_compiler_artifact::ArtifactError::from(ValidationError::IncompatibleWorld("unsupported Universe package identity".into())).into());
    }
    super::telosc_staging::validate_compiler_header_abi(header)?;
    let compiler = WireCapabilities::CANONICAL_COMPILER_IMAGE_V1 | WireCapabilities::RUNTIME_PUBLIC_METADATA;
    let allowed = compiler | WireCapabilities::PORTABLE_EXECUTABLE | WireCapabilities::PRESENTATION | WireCapabilities::ATTRIBUTE_PUBLICATION;
    if !header.capabilities.contains(compiler) || (header.capabilities & !allowed) != WireCapabilities::empty() {
        return Err(TeloscArtifactError::Capability("unsupported Universe artifact capability set"));
    }
    Ok(())
}

/// Computes source provenance from the exact source-authority map retained by
/// a source-built canonical image. Artifact-loaded images preserve the original
/// digest in their provenance identity and can therefore be republished without
/// access to source text.
fn canonical_source_digest(formal: &CanonicalUniverseFormalImage) -> Result<ArtifactDigest, TeloscArtifactError> {
    match formal.world().provenance() {
        CanonicalWorldProvenance::Source(sources) => {
            let mut hasher = ArtifactHasher::new_domain(DOMAIN_SOURCE);
            for (module, source) in sources.iter() {
                let module = module.to_string();
                hasher.write_u64(module.len() as u64);
                hasher.write(module.as_bytes());
                hasher.write_u64(source.len() as u64);
                hasher.write(source.as_bytes());
            }
            Ok(hasher.finalize())
        }
        CanonicalWorldProvenance::Artifact { source_digest, .. } => Ok(*source_digest),
    }
}

#[cfg(test)]
mod temporary_loaded_publication_allocation_census {
    use super::*;
    use std::alloc::{GlobalAlloc, Layout, System};
    use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
    use telos_semantic::artifact::import::validate_and_import_semantic_world_with_attributes_and_module_world_and_project_universe_and_allocation_budget;

    struct CountingAllocator;

    static MEASURING: AtomicBool = AtomicBool::new(false);
    static REQUESTED_BYTES: AtomicUsize = AtomicUsize::new(0);
    thread_local! {
        static IN_MEASURE_THREAD: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
    }

    fn record_request(bytes: usize) {
        if MEASURING.load(Ordering::Relaxed) && IN_MEASURE_THREAD.try_with(std::cell::Cell::get).unwrap_or(false) {
            REQUESTED_BYTES.fetch_add(bytes, Ordering::Relaxed);
        }
    }

    fn observed_requested_bytes() -> usize {
        REQUESTED_BYTES.load(Ordering::Relaxed)
    }

    // SAFETY: The wrapper forwards every original allocator operation unchanged
    // and records only the requested layout size while the census is enabled.
    unsafe impl GlobalAlloc for CountingAllocator {
        unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
            record_request(layout.size());
            unsafe { System.alloc(layout) }
        }

        unsafe fn dealloc(&self, pointer: *mut u8, layout: Layout) {
            unsafe { System.dealloc(pointer, layout) }
        }

        unsafe fn realloc(&self, pointer: *mut u8, layout: Layout, new_size: usize) -> *mut u8 {
            record_request(new_size);
            unsafe { System.realloc(pointer, layout, new_size) }
        }
    }

    #[global_allocator]
    static GLOBAL: CountingAllocator = CountingAllocator;

    fn measure_stage<T>(name: &'static str, allocations: &mut AllocationBudget, operation: impl FnOnce(&mut AllocationBudget) -> T) -> (T, usize, isize) {
        let ledger_before = allocations.requested();
        REQUESTED_BYTES.store(0, Ordering::Relaxed);
        IN_MEASURE_THREAD.with(|active| active.set(true));
        MEASURING.store(true, Ordering::Relaxed);
        let output = operation(allocations);
        MEASURING.store(false, Ordering::Relaxed);
        IN_MEASURE_THREAD.with(|active| active.set(false));
        let observed = observed_requested_bytes();
        let ledger_delta = allocations.requested() - ledger_before;
        let signed_delta = observed as isize - ledger_delta as isize;
        eprintln!(
            "CENSUS {name}: ledger_before={ledger_before} ledger_after={} ledger_delta={ledger_delta} allocator_before=0 allocator_after={observed} allocator_delta={observed} signed_delta={signed_delta} output_retained=yes",
            allocations.requested()
        );
        (output, observed, signed_delta)
    }

    fn print_query_row(name: &str, row: telos_semantic::artifact::query::QueryReconstructionCensusRow) -> isize {
        let signed = row.observed_bytes as isize - row.ledger_bytes as isize;
        eprintln!(
            "  CENSUS {name}: ledger_before={} ledger_after={} ledger_delta={} allocator_before={} allocator_after={} allocator_delta={} signed_delta={signed}",
            row.ledger_before, row.ledger_after, row.ledger_bytes, row.allocator_before, row.allocator_after, row.observed_bytes,
        );
        signed
    }

    #[test]
    fn temporary_current_loaded_publication_allocation_census() {
        let limits = ValidationLimits::default();
        let artifact_bytes = if let Some(path) = std::env::var_os("TELOS_UNIVERSE_TELOSC_FOR_TEST") {
            std::fs::read(path).expect("read prebuilt canonical Universe artifact")
        } else {
            let program = crate::modules::canonical_universe::canonical_universe_program().expect("canonical Universe program must compile");
            let view = program.compiler_image_view().expect("compiler image view must be present");
            build_universe_telosc(&view, &limits).expect("build canonical Universe artifact").bytes
        };
        assert!(!artifact_bytes.is_empty());
        let budget_limit = usize::try_from(limits.max_total_allocation_bytes).unwrap_or(usize::MAX);

        let mut allocations = AllocationBudget::new(budget_limit);
        let mut independent_total = 0usize;
        let mut signed_stage_total = 0isize;
        let mut container = None;

        let (container_result, observed, signed) = measure_stage("A container/root + header/provenance", &mut allocations, |budget| {
            let parsed = TeloscContainerView::parse_with_allocation_budget(&artifact_bytes, &limits, budget)?;
            validate_reader_header(parsed.header())?;
            let module = parsed
                .require_section(SectionKind::ModuleWorld)
                .map_err(|_| TeloscArtifactError::Capability("missing MODULE_WORLD section"))?;
            let semantic = parsed
                .require_section(SectionKind::SemanticWorld)
                .map_err(|_| TeloscArtifactError::Capability("missing SEMANTIC_WORLD section"))?;
            let query = parsed
                .require_section(SectionKind::QueryImage)
                .map_err(|_| TeloscArtifactError::Capability("missing QUERY_IMAGE section"))?;
            let metadata = parsed
                .require_section(SectionKind::Metadata)
                .map_err(|_| TeloscArtifactError::Capability("missing METADATA section"))?;
            crate::modules::telosc_staging::validate_section_provenance(parsed.header(), module, semantic, query, metadata)?;
            container = Some(parsed);
            Ok::<_, TeloscArtifactError>(())
        });
        independent_total += observed;
        signed_stage_total += signed;
        container_result.expect("container parse and provenance validation must succeed");
        let parsed = container.as_ref().expect("container retained for census");
        let module_bytes = parsed.require_section(SectionKind::ModuleWorld).expect("MODULE_WORLD section");
        let semantic_bytes = parsed.require_section(SectionKind::SemanticWorld).expect("SEMANTIC_WORLD section");
        let query_bytes = parsed.require_section(SectionKind::QueryImage).expect("QUERY_IMAGE section");
        let attributes_bytes = parsed.get_section(SectionKind::Attributes);
        let metadata_bytes = parsed.require_section(SectionKind::Metadata).expect("METADATA section");

        let (module_dto_result, observed, signed) = measure_stage("B MODULE_WORLD DTO decode", &mut allocations, |budget| {
            decode_universe_module_world(module_bytes, &limits, budget)
        });
        independent_total += observed;
        signed_stage_total += signed;
        let module_dto = module_dto_result.expect("MODULE_WORLD DTO decode must succeed");

        let (module_result, observed, signed) = measure_stage("C module native materialization", &mut allocations, |budget| {
            load_universe_module_world(&module_dto, &limits, budget)
        });
        independent_total += observed;
        signed_stage_total += signed;
        let modules = module_result.expect("MODULE_WORLD materialization must succeed");

        let (semantic_dto_result, observed, signed) = measure_stage("D SEMANTIC_WORLD DTO decode", &mut allocations, |budget| {
            SemanticWorldV4::decode_with_allocation_budget(semantic_bytes, &limits, budget)
        });
        independent_total += observed;
        signed_stage_total += signed;
        let semantic_dto = semantic_dto_result.expect("SEMANTIC_WORLD DTO decode must succeed");

        let (attributes_dto_result, observed, signed) = measure_stage("D2 execution authority + ATTRIBUTES decode", &mut allocations, |budget| {
            module_dto
                .module_world
                .module_world
                .validate_execution_authority_with_allocation_budget(&semantic_dto.module_execution_authority, budget)?;
            attributes_bytes
                .map(|bytes| AttributeArtifactSectionV1::decode_with_allocation_budget(bytes, &limits, &AttributeSectionLimitsV1::default(), budget))
                .transpose()
                .map_err(TeloscArtifactError::from)
        });
        independent_total += observed;
        signed_stage_total += signed;
        let attributes_dto = attributes_dto_result.expect("ATTRIBUTES DTO decode must succeed");

        let (query_dto_result, observed, signed) = measure_stage("F QUERY_IMAGE DTO decode", &mut allocations, |budget| {
            QueryImageV4::decode_with_allocation_budget(query_bytes, &limits, budget)
        });
        independent_total += observed;
        signed_stage_total += signed;
        let query_dto = query_dto_result.expect("QUERY_IMAGE DTO decode must succeed");
        query_dto.validate(&limits).expect("query_dto validate must succeed");
        query_dto
            .validate_product_references(&module_dto.module_world.module_world, &semantic_dto)
            .expect("query_dto product references must succeed");
        query_dto
            .validate_portable_structural_fingerprints_v4(&semantic_dto)
            .expect("query_dto portable fingerprints must succeed");

        let (semantic_result, observed, signed) = measure_stage("E semantic native import", &mut allocations, |budget| {
            validate_and_import_semantic_world_with_attributes_and_module_world_and_project_universe_and_allocation_budget(
                semantic_dto,
                attributes_dto.as_ref(),
                &module_dto.module_world.module_world,
                modules.linked().universe.as_ref(),
                &limits,
                budget,
            )
        });
        independent_total += observed;
        signed_stage_total += signed;
        let parts = semantic_result.expect("SEMANTIC_WORLD import must succeed");

        let (metadata_dto_result, observed, signed) = measure_stage("G METADATA DTO decode", &mut allocations, |budget| {
            MetadataSectionV1::decode_with_allocation_budget(metadata_bytes, &limits, budget)
        });
        independent_total += observed;
        signed_stage_total += signed;
        let metadata_dto = metadata_dto_result.expect("METADATA DTO decode must succeed");

        telos_type_meta::allocation::register_allocation_probe(observed_requested_bytes);
        telos_semantic::artifact::query::reset_query_reconstruction_census();
        let (world_result, observed, signed) = measure_stage("H0 query semantic-world identity setup", &mut allocations, |budget| {
            let header = parsed.header();
            let package = header
                .package_identity
                .clone_with_allocation_budget(budget)
                .map_err(|e| TeloscArtifactError::CanonicalImage(CanonicalImageError::IncompletePublication(e.to_string())))?;
            let compatibility = telos_compiler_artifact::CanonicalCompatibilityIdentity {
                package,
                source_digest: header.source_digest,
                interface_digest: header.interface_digest,
                semantic_digest: header.semantic_digest,
                semantic_model_version: header.semantic_model_version,
                stable_identity_schema: header.stable_identity_schema,
                module_semantic_abi: header.module_semantic_abi,
                semantic_artifact_abi: header.semantic_artifact_abi,
                query_fingerprint_abi: header.query_fingerprint_abi,
                native_surface_schema_version: header.native_surface_schema_version,
                native_catalog_fingerprint: header.native_catalog_fingerprint,
                type_metadata_schema_version: header.type_metadata_schema_version,
            };
            Ok::<_, TeloscArtifactError>(CanonicalSemanticWorldId::for_artifact_world(1, header.source_digest, compatibility))
        });
        independent_total += observed;
        signed_stage_total += signed;
        let world = world_result.expect("artifact semantic world identity must be constructed");
        let query_ledger_before = allocations.requested();
        let (query_result, observed, signed) = measure_stage("H-K query reconstruction", &mut allocations, |budget| {
            reconstruct_query_image_v4_with_allocation_budget(query_dto, &parts.snapshot, &world, &modules, &limits, budget)
        });
        independent_total += observed;
        signed_stage_total += signed;
        let (query_image, fingerprints) = query_result.expect("query reconstruction must succeed");
        let query_ledger_delta = allocations.requested() - query_ledger_before;
        let query_census = telos_semantic::artifact::query::take_query_reconstruction_census();
        signed_stage_total -= signed;
        let mut query_rows_observed = 0usize;
        let mut query_rows_ledger = 0usize;
        for (name, row) in [
            ("Q0 closure/root validation", query_census.closure_and_roots),
            ("Q1 owner decode + QueryKey reconstruction", query_census.owner_key_resolution),
            ("Q2 product_and_fingerprints", query_census.product_reconstruction),
            ("Q3 dependency/entry/fingerprint assembly", query_census.entry_assembly),
            ("Q4 CanonicalSemanticQueryImage loaded validation", query_census.loaded_validation),
            ("Q5 query image Arc publication", query_census.query_image_publication),
        ] {
            query_rows_observed += row.observed_bytes;
            query_rows_ledger += row.ledger_bytes;
            signed_stage_total += print_query_row(name, row);
        }
        for row in &query_census.product_by_kind {
            eprintln!(
                "  CENSUS Q2 {:?}: ledger={} observed={} signed_delta={}",
                row.kind,
                row.ledger_bytes,
                row.observed_bytes,
                row.observed_bytes as isize - row.ledger_bytes as isize
            );
        }
        let query_x_observed = observed - query_rows_observed;
        let query_x_ledger = query_ledger_delta - query_rows_ledger;
        let query_x_signed = query_x_observed as isize - query_x_ledger as isize;
        eprintln!("  CENSUS QX boundary/unclassified: ledger_delta={query_x_ledger} allocator_delta={query_x_observed} signed_delta={query_x_signed}");
        assert_eq!(0, query_x_observed, "query census allocator boundary must be zero");
        assert_eq!(0, query_x_ledger, "query census ledger boundary must be zero");
        assert_eq!(0, query_x_signed, "query census signed boundary must be zero");

        let preflight_limits = MetadataPreflightLimits {
            max_metadata_bytes: limits.max_metadata_bytes as usize,
            max_token_count: u32::try_from(limits.max_semantic_entries_per_family).unwrap_or(u32::MAX),
            max_container_count: u32::try_from(limits.max_semantic_entries_per_family).unwrap_or(u32::MAX),
            max_nesting_depth: u16::try_from(limits.max_recursion_depth).unwrap_or(u16::MAX),
        };
        let bundle_limits = telos_type_meta::ValidationLimits::default();
        let expected_package_digest = *parsed.header().package_identity.digest().as_bytes();
        let (bundle_result, observed, signed) = measure_stage("M metadata bundle decode/materialization", &mut allocations, |budget| {
            metadata_dto.decode_bundle_with_allocation_budget(&preflight_limits, &bundle_limits, &expected_package_digest, budget)
        });
        independent_total += observed;
        signed_stage_total += signed;
        let metadata_bundle = bundle_result.expect("metadata bundle decode must succeed");

        let (availability_result, observed, signed) = measure_stage("M2 availability contract import", &mut allocations, |budget| {
            validate_bootstrap_availability_contract(&module_dto.module_world.module_world, &metadata_bundle)?;
            import_bootstrap_availability_contract_with_budget(&module_dto.module_world.module_world, &modules, budget)
        });
        independent_total += observed;
        signed_stage_total += signed;
        let availability = availability_result.expect("availability contract import must succeed");

        telos_semantic::canonical_image::reset_loaded_publication_census();
        let mut module_arc_observed = 0usize;
        let formal_ledger_before = allocations.requested();
        let (formal_result, observed, signed) = measure_stage("N-P formal image/module-query publication", &mut allocations, |budget| {
            let before_arc = observed_requested_bytes();
            let modules = budget.arc(modules).map_err(|error| allocation_error(error, budget_limit))?;
            module_arc_observed = observed_requested_bytes().saturating_sub(before_arc);
            CanonicalUniverseFormalImage::from_loaded_artifact(world, modules, parts.snapshot, query_image, fingerprints, budget)
                .map_err(TeloscArtifactError::from)
        });
        independent_total += observed;
        signed_stage_total += signed;
        let formal_image = formal_result.expect("formal image publication must succeed");
        let formal_ledger_delta = allocations.requested() - formal_ledger_before;
        let publication = telos_semantic::canonical_image::take_loaded_publication_census();
        let publication_rows = [
            ("P1 snapshot clone", publication.snapshot_clone, publication.snapshot_clone_ledger),
            ("P2 status/content promotion", publication.status_promotion, publication.status_promotion_ledger),
            (
                "P3 ModuleQueryProducts reconstruction",
                publication.module_query_products,
                publication.module_query_products_ledger,
            ),
            (
                "P4 ModuleQueryProducts Arc/publication",
                publication.module_query_products_publication,
                publication.module_query_products_publication_ledger,
            ),
            (
                "P5 source-free completeness",
                publication.source_free_completeness,
                publication.source_free_completeness_ledger,
            ),
            (
                "P6 advisory validation",
                publication.advisory_validation,
                publication.advisory_validation_ledger,
            ),
            (
                "P7 query reader validation",
                publication.query_reader_validation,
                publication.query_reader_validation_ledger,
            ),
            (
                "P8 fingerprint validation",
                publication.fingerprint_validation,
                publication.fingerprint_validation_ledger,
            ),
            ("P9 final Arc<SemanticSnapshot>", publication.snapshot_arc, publication.snapshot_arc_ledger),
            (
                "P10 Arc<CanonicalUniverseFormalImage>",
                publication.formal_image_arc,
                publication.formal_image_arc_ledger,
            ),
        ];
        let publication_observed = publication_rows.iter().map(|(_, observed, _)| *observed).sum::<usize>();
        let publication_ledger = publication_rows.iter().map(|(_, _, ledger)| *ledger).sum::<usize>();
        assert_eq!(
            publication_observed + module_arc_observed,
            observed,
            "formal publication sub-census must match its outer stage"
        );
        assert_eq!(
            publication_ledger + 64,
            formal_ledger_delta,
            "formal publication sub-ledger must match its outer stage"
        );
        let mut module_query_signed = 0isize;
        for (name, observed, ledger) in publication_rows {
            let signed = observed as isize - ledger as isize;
            eprintln!("  CENSUS {name}: ledger={ledger} observed={observed} signed_delta={signed}");
            if name.starts_with("P3 ") || name.starts_with("P4 ") {
                module_query_signed += signed;
            }
        }
        eprintln!(
            "  CENSUS formal image module Arc: ledger=64 observed={module_arc_observed} signed_delta={}",
            module_arc_observed as isize - 64
        );
        let formal_module_query_signed = module_query_signed;
        let formal_remaining_signed = signed - formal_module_query_signed;
        eprintln!("  CENSUS M ModuleQueryProducts reconstruction/publication: signed_delta={formal_module_query_signed}");
        eprintln!("  CENSUS N remaining formal publication: signed_delta={formal_remaining_signed}");
        signed_stage_total -= signed;
        signed_stage_total += formal_module_query_signed + formal_remaining_signed;

        let fixture_header = TeloscContainerView::parse(&artifact_bytes, &limits)
            .expect("measured fixture container remains valid")
            .header()
            .clone();
        let (loaded_result, observed, signed) = measure_stage("O final LoadedUniverseArtifact publication", &mut allocations, |budget| {
            let metadata = budget.arc(metadata_bundle).map_err(|error| allocation_error(error, budget_limit))?;
            let header = fixture_header
                .clone_with_allocation_budget(budget)
                .expect("measured fixture header clone fits allocation budget");
            finish_loaded_universe_telosc(
                TeloscCapabilities::compiler_only_v1(),
                &metadata_dto,
                &preflight_limits,
                &expected_package_digest,
                budget,
                header,
                formal_image,
                metadata,
                availability,
                None,
                TeloscLoadTimings::default(),
            )
        });
        independent_total += observed;
        signed_stage_total += signed;
        let loaded = loaded_result.expect("final artifact publication must succeed");

        let stage_ledger_total = allocations.requested();
        eprintln!(
            "CURRENT STAGE CENSUS TOTAL: ledger={stage_ledger_total} observed={independent_total} signed_delta={}",
            independent_total as isize - stage_ledger_total as isize
        );
        drop(loaded);

        REQUESTED_BYTES.store(0, Ordering::Relaxed);
        IN_MEASURE_THREAD.with(|active| active.set(true));
        MEASURING.store(true, Ordering::Relaxed);
        let (production_result, production_ledger) = load_universe_telosc_from_bytes_with_allocation_summary(&artifact_bytes, &limits);
        MEASURING.store(false, Ordering::Relaxed);
        IN_MEASURE_THREAD.with(|active| active.set(false));
        let production_observed = observed_requested_bytes();
        drop(production_result.expect("production whole load must succeed"));
        let whole_signed = production_observed as isize - production_ledger as isize;
        let boundary_signed = whole_signed - signed_stage_total;
        eprintln!(
            "WHOLE LOAD: ledger={production_ledger} observed={production_observed} signed_delta={whole_signed}\nSTAGE SIGNED DELTA SUM={signed_stage_total}\nO UNCLASSIFIED/BOUNDARY={boundary_signed}\nRECONCILED={}",
            signed_stage_total + boundary_signed
        );
        assert_eq!(stage_ledger_total, production_ledger, "manual stage ledger must equal production ledger");
        assert_eq!(
            signed_stage_total + boundary_signed,
            whole_signed,
            "stage deltas plus boundary must exactly reconcile"
        );
    }

    #[test]
    fn loaded_artifact_prepublication_failures_are_retryable() {
        use crate::modules::canonical_universe::canonical_universe_program;

        let limits = ValidationLimits::default();
        let program = canonical_universe_program().expect("canonical universe program must build");
        let view = program.compiler_image_view().expect("canonical compiler image view must exist");
        let artifact = build_universe_telosc(&view, &limits).expect("canonical artifact must build");

        let control = load_universe_telosc_from_bytes(&artifact.bytes, &limits).expect("control artifact load must succeed");
        let control_world = control.formal_image.world().clone();
        let control_query_identity = control
            .formal_image
            .query_image()
            .entries()
            .map(|(key, entry)| (key.clone(), entry.product_fingerprint))
            .collect::<Vec<_>>();
        let control_dependency_identity = control
            .formal_image
            .dependency_fingerprints()
            .iter()
            .map(|(key, fingerprint)| (key.clone(), *fingerprint))
            .collect::<Vec<_>>();
        assert!(control.formal_image.sources().is_empty());
        assert!(control.formal_image.snapshot().is_source_free_artifact_complete());
        assert!(control.formal_image.reader().is_ok());

        for boundary in [
            LoaderTestBoundary::ModuleImport,
            LoaderTestBoundary::SemanticImport,
            LoaderTestBoundary::QueryImport,
            LoaderTestBoundary::MetadataValidation,
        ] {
            let failure_guard = LoaderTestFailureGuard::after(boundary);
            let failed = load_universe_telosc_from_bytes(&artifact.bytes, &limits);
            drop(failure_guard);
            match failed {
                Err(TeloscArtifactError::Capability(message)) => assert_eq!(message, boundary.error_message()),
                Err(error) => panic!("injected {boundary:?} failure returned the wrong error: {error}"),
                Ok(_) => panic!("injected {boundary:?} failure returned a LoadedUniverseArtifact"),
            }

            let retry = load_universe_telosc_from_bytes(&artifact.bytes, &limits)
                .unwrap_or_else(|error| panic!("clean retry after {boundary:?} must succeed: {error}"));
            assert_eq!(
                retry.formal_image.world(),
                &control_world,
                "retry must retain the artifact's canonical world identity"
            );
            assert_eq!(
                retry
                    .formal_image
                    .query_image()
                    .entries()
                    .map(|(key, entry)| (key.clone(), entry.product_fingerprint))
                    .collect::<Vec<_>>(),
                control_query_identity,
                "retry must reconstruct the same semantic query identities"
            );
            assert_eq!(
                retry
                    .formal_image
                    .dependency_fingerprints()
                    .iter()
                    .map(|(key, fingerprint)| (key.clone(), *fingerprint))
                    .collect::<Vec<_>>(),
                control_dependency_identity,
                "retry must reconstruct the same dependency fingerprints"
            );
            assert!(retry.formal_image.sources().is_empty());
            assert!(retry.formal_image.snapshot().is_source_free_artifact_complete());
            assert!(retry.formal_image.reader().is_ok());
        }
    }
}

#[cfg(test)]
mod source_free_direct_case_artifact {
    use super::*;
    use crate::artifact::capture::CaseCapturePolicy;
    use std::sync::Arc;
    use telos_compiler_artifact::executable::image::{ExecutableImageLimitsV1, ExecutableImageV1};
    use telos_compiler_artifact::executable::instruction::PortableInstructionV1 as I;
    use telos_compiler_artifact::executable::prototype::{PortableCaseAnchorKindV1 as Anchor, PrototypeOwnerV1};
    use telos_compiler_artifact::section::SectionKind;
    use telos_modules::{ModuleComponent, ModuleId, ModulePath, UniverseSourceProvider};

    const ARTIFACT_PATH_ENV: &str = "TELOS_CASE_ARTIFACT_FOR_SOURCE_DENIED_TEST";

    fn object_module() -> ModuleId {
        ModuleId::universe(ModulePath::from_components(vec![
            ModuleComponent::from_identifier("object").expect("object is an identifier"),
        ]))
    }

    fn direct_case_provider() -> UniverseSourceProvider {
        let module = object_module();
        let base_provider = UniverseSourceProvider::new();
        let source = base_provider.source_text(&module).expect("canonical Object source is available");
        assert!(
            !source.contains("sourceFreeCaseGreater"),
            "test provider starts from the canonical Object source"
        );
        let source = format!(
            "{source}\n\
trait SourceFreeCaseOrder {{ >(_ other: Self) -> Bool }}\n\
data SourceFreeCasePrice(_ amount: Int)\n\
impl SourceFreeCaseOrder for SourceFreeCasePrice {{ >(_ other: SourceFreeCasePrice) -> Bool = self.amount > other.amount }}\n\
data SourceFreeCaseComparison {{\n\
    Greater<X>(_ left: X, _ right: X) -> SourceFreeCaseComparison where X |= SourceFreeCaseOrder\n\
}}\n\
fn sourceFreeCaseGreater(_ comparison: SourceFreeCaseComparison) -> Bool {{\n\
    match comparison {{\n\
        SourceFreeCaseComparison::Greater(left, right) => left > right\n\
    }}\n\
}}\n\
export fn sourceFreeCaseProbe(_ left: Int, _ right: Int) -> Bool {{\n\
    sourceFreeCaseGreater(SourceFreeCaseComparison::Greater(SourceFreeCasePrice(left), SourceFreeCasePrice(right)))\n\
}}\n"
        );
        UniverseSourceProvider::with_test_source_override(module, Arc::from(source)).expect("override canonical Object source")
    }

    fn carrier_case_provider() -> UniverseSourceProvider {
        let module = object_module();
        let source = UniverseSourceProvider::new()
            .source_text(&module)
            .expect("canonical Object source is available");
        let source = format!(
            "{source}\n\
trait CarrierCaseOrder {{ >(_ other: Self) -> Bool }}\n\
data CarrierCasePrice(_ amount: Int)\n\
impl CarrierCaseOrder for CarrierCasePrice {{ >(_ other: CarrierCasePrice) -> Bool = self.amount > other.amount }}\n\
data CarrierCaseValue<T>(_ value: T)\n\
data CarrierCaseComparison {{\n\
    Greater<X>(_ left: CarrierCaseValue<X>, _ right: CarrierCaseValue<X>) -> CarrierCaseComparison where X |= CarrierCaseOrder\n\
}}\n\
fn carrierCaseEvaluate<T>(_ value: CarrierCaseValue<T>, on context: Int) -> T {{ value.value }}\n\
fn carrierCaseGreater(_ comparison: CarrierCaseComparison, on context: Int) -> Bool {{\n\
    match comparison {{\n\
        CarrierCaseComparison::Greater(left, right) => carrierCaseEvaluate(left, on: context) > carrierCaseEvaluate(right, on: context)\n\
    }}\n\
}}\n\
export fn carrierCaseProbe(_ left: Int, _ right: Int) -> Bool {{\n\
    carrierCaseGreater(CarrierCaseComparison::Greater(CarrierCaseValue(CarrierCasePrice(left)), CarrierCaseValue(CarrierCasePrice(right))), on: 0)\n\
}}\n"
        );
        UniverseSourceProvider::with_test_source_override(module, Arc::from(source)).expect("override canonical Object source")
    }

    fn decode_executable(bytes: &[u8], limits: &ValidationLimits) -> ExecutableImageV1 {
        let container = TeloscContainerView::parse(bytes, limits).expect("full artifact container is valid");
        let payload = container
            .require_section(SectionKind::Executable)
            .expect("full artifact contains executable image");
        let executable_limits = ExecutableImageLimitsV1::default();
        let mut allocations = AllocationBudget::new(usize::try_from(limits.max_total_allocation_bytes).unwrap_or(usize::MAX));
        ExecutableImageV1::decode(payload, limits, &executable_limits, &mut allocations).expect("captured executable image decodes")
    }

    fn direct_case_prototype(image: &ExecutableImageV1) -> usize {
        let matches = image
            .prototypes
            .iter()
            .enumerate()
            .filter(|(_, prototype)| {
                matches!(
                    &prototype.owner,
                    PrototypeOwnerV1::Callable { callable }
                        if callable.selector.as_ref().starts_with("sourceFreeCaseGreater(")
                ) && prototype
                    .code
                    .iter()
                    .any(|instruction| matches!(instruction, I::InvokeCaseTraitRequirement { .. }))
            })
            .map(|(index, _)| index)
            .collect::<Vec<_>>();
        assert_eq!(matches.len(), 1, "fixture emits exactly one direct case-trait callable");
        matches[0]
    }

    fn verify_formal_rejection(
        image: ExecutableImageV1,
        canonical: &crate::modules::CanonicalUniverseProgram,
        label: &str,
        expected_operand: &str,
    ) -> Result<(), String> {
        let view = canonical.compiler_image_view().expect("published canonical compiler view");
        match crate::artifact::validate::validate_executable_image(
            Arc::new(image),
            view.linked.as_program(),
            view.formal,
            view.metadata,
            &ExecutableImageLimitsV1::default(),
        ) {
            Err(ExecutableValidationError::InvalidInstruction { operand, .. }) if operand == expected_operand => Ok(()),
            Err(error) => Err(format!("{label}: expected rejection at {expected_operand}, got {error:?}")),
            Ok(_) => Err(format!("{label}: malformed image received executable authority")),
        }
    }

    fn case_call_instruction(prototype: &telos_compiler_artifact::executable::prototype::PortablePrototypeV1) -> (usize, u16, u16, u16) {
        let calls = prototype
            .code
            .iter()
            .enumerate()
            .filter_map(|(index, instruction)| match instruction {
                I::InvokeCaseTraitRequirement { slot, case_local, variant } => Some((index, *slot, *case_local, *variant)),
                _ => None,
            })
            .collect::<Vec<_>>();
        assert_eq!(calls.len(), 1, "direct case callable has one case-trait call");
        calls[0]
    }

    fn adjust_relative_branch(instruction: &mut I, source: usize, insertion: usize, count: usize) {
        fn adjusted(offset: &mut i32, source: usize, insertion: usize, count: usize) {
            let old_target = i64::try_from(source).expect("source index fits i64") + 1 + i64::from(*offset);
            let source_after = source + if source >= insertion { count } else { 0 };
            let target_after = old_target
                + if old_target >= insertion as i64 {
                    i64::try_from(count).expect("insertion count fits i64")
                } else {
                    0
                };
            *offset = i32::try_from(target_after - (i64::try_from(source_after).expect("source index fits i64") + 1)).expect("adjusted branch offset fits i32");
        }
        match instruction {
            I::Jump { operand0 }
            | I::JumpIfFalse { operand0 }
            | I::JumpIfNone { operand0 }
            | I::GuardBool { operand0 }
            | I::GuardBlock { operand0 }
            | I::Loop { operand0 } => {
                adjusted(operand0, source, insertion, count);
            }
            I::TryInvokeExact { missing_offset, .. } => adjusted(missing_offset, source, insertion, count),
            I::TryRuntimeIntrinsic { miss_offset, .. } => adjusted(miss_offset, source, insertion, count),
            I::JumpIfUnsupported { operand0 } => adjusted(operand0, source, insertion, count),
            I::ArmBilateralCandidate { decline_offset, .. } => adjusted(decline_offset, source, insertion, count),
            _ => {}
        }
    }

    fn first_case_operand_local(prototype: &telos_compiler_artifact::executable::prototype::PortablePrototypeV1) -> (usize, u16) {
        let (call_index, _, case_local, _) = case_call_instruction(prototype);
        let mut reads = prototype
            .case_provenance_anchors
            .iter()
            .enumerate()
            .filter_map(|(anchor_index, anchor)| {
                ((anchor.instruction as usize) < call_index && matches!(anchor.kind, Anchor::BindingRead { .. }))
                    .then_some((anchor_index, anchor.instruction as usize))
            })
            .collect::<Vec<_>>();
        reads.sort_by_key(|(_, instruction)| *instruction);
        assert!(reads.len() >= 2, "direct call has two compiler-derived binding-read anchors");
        let insertion = reads[reads.len() - 2].1;
        let other_local = match prototype.code.get(insertion) {
            Some(I::GetLocal { operand0 }) if *operand0 != case_local => *operand0,
            instruction => panic!("first direct-call binding read is a distinct local load: {instruction:?}"),
        };
        (insertion, other_local)
    }

    fn insert_before_case_operands(prototype: &mut telos_compiler_artifact::executable::prototype::PortablePrototypeV1, inserted: &[I]) -> usize {
        let (insertion, _) = first_case_operand_local(prototype);
        let count = inserted.len();
        for (index, instruction) in prototype.code.iter_mut().enumerate() {
            adjust_relative_branch(instruction, index, insertion, count);
        }
        prototype.code.splice(insertion..insertion, inserted.iter().cloned());
        for site in &mut prototype.case_trait_sites {
            if site.instruction as usize >= insertion {
                site.instruction += count as u32;
            }
        }
        for anchor in &mut prototype.case_provenance_anchors {
            if anchor.instruction as usize >= insertion {
                anchor.instruction += count as u32;
            }
        }
        prototype.spans.splice(
            insertion..insertion,
            std::iter::repeat_n(telos_compiler_artifact::module_world::SpanV1 { start: 0, end: 0 }, count),
        );
        insertion
    }

    fn shift_locals_after_releasing(prototype: &mut telos_compiler_artifact::executable::prototype::PortablePrototypeV1, after: usize, released: u16) {
        for instruction in prototype.code.iter_mut().skip(after) {
            let local = match instruction {
                I::GetLocal { operand0 } | I::SetLocal { operand0 } | I::ReserveScratchLocal { operand0 } | I::ReleaseScratchLocal { operand0 } => operand0,
                _ => continue,
            };
            if *local > released {
                *local -= 1;
            }
        }
    }

    #[test]
    fn provider_built_direct_case_image_admits_then_loads_and_executes_without_source() {
        let limits = ValidationLimits::default();
        let provider = direct_case_provider();
        let (built, canonical) = build_full_universe_telosc_with_provider_and_case_capture_policy_for_test(
            &provider,
            CaseCapturePolicy::PreserveForValidation,
            &limits,
            "sourceFreeCaseGreater(_)",
        )
        .expect("provider-built direct case artifact follows ordinary compiler, capture, P7, and serialization path");
        assert!(built.summary.capabilities.portable_executable);
        assert!(
            canonical.formal_image().sources().is_empty(),
            "the rebuilt capture authority uses loaded artifact coordinates without sources"
        );
        assert!(
            canonical.formal_image().snapshot().is_source_free_artifact_complete(),
            "the rebuilt canonical formal image is complete before mutation admission checks"
        );

        let image = decode_executable(&built.bytes, &limits);
        assert_eq!(
            image.compatibility.executable_schema,
            telos_compiler_artifact::executable::EXECUTABLE_SCHEMA_V49,
            "compiler-derived direct-case rows use the V49 executable schema"
        );
        let case_prototype_index = direct_case_prototype(&image);
        let case_prototype = &image.prototypes[case_prototype_index];
        assert!(!case_prototype.case_trait_sites.is_empty(), "captured exact operation rows are present");
        assert!(
            !case_prototype.case_provenance_anchors.is_empty(),
            "captured operand provenance anchors are present"
        );

        let scratch = tempfile::tempdir().expect("artifact scratch directory");
        let artifact_path = scratch.path().join("source-free-direct-case.telosc");
        std::fs::write(&artifact_path, &built.bytes).expect("write complete artifact for child loader");
        let output = std::process::Command::new(std::env::current_exe().expect("test binary path"))
            .arg("--exact")
            .arg("modules::canonical_artifact::source_free_direct_case_artifact::source_denied_child_loads_and_executes")
            .arg("--nocapture")
            .env("TELOS_DENY_SOURCE_BOOTSTRAP", "1")
            .env(ARTIFACT_PATH_ENV, &artifact_path)
            .output()
            .expect("launch source-denied child test process");
        assert!(
            output.status.success(),
            "source-denied child failed\nstdout:\n{}\nstderr:\n{}",
            String::from_utf8_lossy(&output.stdout),
            String::from_utf8_lossy(&output.stderr)
        );
        assert!(
            String::from_utf8_lossy(&output.stdout).contains("1 passed"),
            "child test filter selected the intended test"
        );

        let mut discrepancies = Vec::new();
        let mut check_rejection = |image, label, operand| {
            if let Err(error) = verify_formal_rejection(image, &canonical, label, operand) {
                discrepancies.push(error);
            }
        };
        let prototype = &image.prototypes[case_prototype_index];
        let invoke_index = case_call_instruction(prototype).0;
        assert_eq!(
            prototype.case_trait_sites.len(),
            1,
            "the formal fixture has exactly one semantic operation ordinal"
        );
        assert_eq!(
            prototype.case_trait_sites[0].instruction as usize, invoke_index,
            "the operation ordinal is attached to the direct case invocation"
        );

        let mut wrong_operation = image.clone();
        let operation = &mut wrong_operation.prototypes[case_prototype_index].case_trait_sites[0].operation;
        *operation = operation.wrapping_add(1);
        check_rejection(wrong_operation, "operation ordinal", "case operation");

        let mut wrong_slot = image.clone();
        let (_, slot, case_local, variant) = case_call_instruction(&wrong_slot.prototypes[case_prototype_index]);
        wrong_slot.prototypes[case_prototype_index].code[invoke_index] = I::InvokeCaseTraitRequirement {
            slot: slot.wrapping_add(1),
            case_local,
            variant,
        };
        check_rejection(wrong_slot, "out-of-range invocation index", "trait-requirement invocation reference");

        let mut wrong_variant = image.clone();
        let (_, slot, case_local, variant) = case_call_instruction(&wrong_variant.prototypes[case_prototype_index]);
        wrong_variant.prototypes[case_prototype_index].code[invoke_index] = I::InvokeCaseTraitRequirement {
            slot,
            case_local,
            variant: variant.wrapping_add(1),
        };
        check_rejection(wrong_variant, "out-of-range variant index", "variant target reference");

        let mut wrong_witness = image.clone();
        let (_, slot, case_local, variant) = case_call_instruction(&wrong_witness.prototypes[case_prototype_index]);
        wrong_witness.prototypes[case_prototype_index].code[invoke_index] = I::InvokeCaseTraitRequirement {
            slot,
            case_local: case_local.wrapping_add(1),
            variant,
        };
        check_rejection(wrong_witness, "witness local", "case variant test");

        let payload_anchors = case_prototype
            .case_provenance_anchors
            .iter()
            .enumerate()
            .filter_map(|(index, anchor)| matches!(anchor.kind, Anchor::Payload { .. }).then_some(index))
            .collect::<Vec<_>>();
        assert!(payload_anchors.len() >= 2, "two compiler-derived payload bindings are present");
        let first_payload_index = payload_anchors[0];
        let second_payload_index = payload_anchors[1];
        let mut wrong_payload_field = image.clone();
        let payload_instruction = wrong_payload_field.prototypes[case_prototype_index].case_provenance_anchors[first_payload_index].instruction as usize;
        let Anchor::Payload {
            match_expression,
            arm,
            binding,
            field,
        } = wrong_payload_field.prototypes[case_prototype_index].case_provenance_anchors[first_payload_index].kind
        else {
            unreachable!();
        };
        let wrong_field = if field == 0 { 1 } else { 0 };
        wrong_payload_field.prototypes[case_prototype_index].case_provenance_anchors[first_payload_index].kind = Anchor::Payload {
            match_expression,
            arm,
            binding,
            field: wrong_field,
        };
        match &mut wrong_payload_field.prototypes[case_prototype_index].code[payload_instruction] {
            I::GetVariantPayload { operand0 } => *operand0 = u16::try_from(wrong_field).expect("variant payload field fits u16"),
            other => panic!("compiler payload anchor names a payload projection: {other:?}"),
        }
        check_rejection(wrong_payload_field, "payload field", "case payload");

        let mut wrong_payload_binding = image.clone();
        let Anchor::Payload {
            match_expression: _,
            arm: _,
            binding: second_binding,
            ..
        } = wrong_payload_binding.prototypes[case_prototype_index].case_provenance_anchors[second_payload_index].kind
        else {
            unreachable!();
        };
        let Anchor::Payload {
            match_expression, arm, field, ..
        } = wrong_payload_binding.prototypes[case_prototype_index].case_provenance_anchors[first_payload_index].kind
        else {
            unreachable!();
        };
        wrong_payload_binding.prototypes[case_prototype_index].case_provenance_anchors[first_payload_index].kind = Anchor::Payload {
            match_expression,
            arm,
            binding: second_binding,
            field,
        };
        check_rejection(wrong_payload_binding, "payload binding", "case payload");

        let mut wrong_binding_read = image.clone();
        let mut operand_reads = wrong_binding_read.prototypes[case_prototype_index]
            .case_provenance_anchors
            .iter()
            .enumerate()
            .filter_map(|(anchor_index, anchor)| {
                ((anchor.instruction as usize) < invoke_index && matches!(anchor.kind, Anchor::BindingRead { .. }))
                    .then_some((anchor.instruction as usize, anchor_index))
            })
            .collect::<Vec<_>>();
        operand_reads.sort_by_key(|(instruction, _)| *instruction);
        assert!(operand_reads.len() >= 2, "the direct case invocation has two operand binding-read anchors");
        let (_, binding_read_index) = operand_reads[operand_reads.len() - 1];
        let binding_read = &mut wrong_binding_read.prototypes[case_prototype_index].case_provenance_anchors[binding_read_index];
        let Anchor::BindingRead { expression } = binding_read.kind else {
            unreachable!()
        };
        binding_read.kind = Anchor::BindingRead {
            expression: expression.wrapping_add(1),
        };
        check_rejection(wrong_binding_read, "binding-read anchor", "case binding read");

        let mut bypassed_guard = image.clone();
        let prototype = &mut bypassed_guard.prototypes[case_prototype_index];
        let variant_test = prototype
            .case_provenance_anchors
            .iter()
            .find_map(|anchor| matches!(anchor.kind, Anchor::VariantTest { .. }).then_some(anchor.instruction as usize))
            .expect("captured variant-test anchor");
        let branch = (variant_test + 1..invoke_index)
            .find(|index| matches!(&prototype.code[*index], I::JumpIfFalse { .. }))
            .expect("compiler emits a guarded conditional edge");
        assert_eq!(branch, variant_test + 1, "the selected conditional is the case variant guard");
        // A zero relative offset sends the failed-case edge to the same
        // successor as the successful fallthrough, merging before payload reads.
        prototype.code[branch] = I::JumpIfFalse { operand0: 0 };
        check_rejection(bypassed_guard, "CFG bypass/join", "case payload");

        let mut overwritten_witness = image.clone();
        let witness_prototype = &mut overwritten_witness.prototypes[case_prototype_index];
        let (insert_at, other_local) = first_case_operand_local(witness_prototype);
        let (_, _, case_local, _) = case_call_instruction(witness_prototype);
        let inserted = [I::GetLocal { operand0: other_local }, I::SetLocal { operand0: case_local }];
        let observed_insert_at = insert_before_case_operands(witness_prototype, &inserted);
        assert_eq!(observed_insert_at, insert_at, "overwrite inserted immediately before direct operands");
        assert!(insert_at < witness_prototype.code.len(), "witness overwrite is inserted before direct operands");
        check_rejection(overwritten_witness, "witness overwrite", "case binding read");

        let mut released_witness = image.clone();
        let witness_prototype = &mut released_witness.prototypes[case_prototype_index];
        let (_, _, case_local, _) = case_call_instruction(witness_prototype);
        let release_at = insert_before_case_operands(witness_prototype, &[I::Nil {}, I::ReleaseScratchLocal { operand0: case_local }]);
        shift_locals_after_releasing(witness_prototype, release_at + 2, case_local);
        check_rejection(released_witness, "witness release", "case binding read");

        let mut swapped_operands = image.clone();
        let prototype = &mut swapped_operands.prototypes[case_prototype_index];
        let mut reads = prototype
            .case_provenance_anchors
            .iter()
            .enumerate()
            .filter_map(|(anchor_index, anchor)| {
                ((anchor.instruction as usize) < invoke_index && matches!(anchor.kind, Anchor::BindingRead { .. }))
                    .then_some((anchor_index, anchor.instruction as usize))
            })
            .collect::<Vec<_>>();
        reads.sort_by_key(|(_, instruction)| *instruction);
        let (left_anchor, left_instruction) = reads[reads.len() - 2];
        let (right_anchor, right_instruction) = reads[reads.len() - 1];
        assert_eq!(
            right_instruction,
            left_instruction + 1,
            "direct operand reads are adjacent bytecode instructions"
        );
        prototype.code.swap(left_instruction, right_instruction);
        prototype.case_provenance_anchors.swap(left_anchor, right_anchor);
        prototype.case_provenance_anchors[left_anchor].instruction = left_instruction as u32;
        prototype.case_provenance_anchors[right_anchor].instruction = right_instruction as u32;
        check_rejection(swapped_operands, "operand ordering", "case operands");
        assert!(discrepancies.is_empty(), "formal validator matrix:\n{}", discrepancies.join("\n"));
    }

    #[test]
    fn source_denied_child_loads_and_executes() {
        let Some(path) = std::env::var_os(ARTIFACT_PATH_ENV) else {
            return;
        };
        let limits = ValidationLimits::default();
        assert_eq!(telos_semantic::canonical_image::canonical_universe_formal_image_build_count(), 0);
        let bytes = std::fs::read(path).expect("source-denied artifact bytes");
        let loaded = load_universe_telosc_from_bytes(&bytes, &limits).expect("load full artifact without source bootstrap");
        assert!(loaded.formal_image.sources().is_empty(), "loaded formal image retains no provider source");
        assert!(
            loaded.formal_image.snapshot().is_source_free_artifact_complete(),
            "imported semantic authority is complete"
        );
        assert!(loaded.formal_image.reader().is_ok(), "loaded formal image publishes a valid reader");
        assert_eq!(telos_semantic::canonical_image::canonical_universe_formal_image_build_count(), 0);

        let image = decode_executable(&bytes, &limits);
        let stable_callable = image
            .prototypes
            .iter()
            .find_map(|prototype| match &prototype.owner {
                PrototypeOwnerV1::Callable { callable } if callable.selector.as_ref().split('\u{1f}').next() == Some("sourceFreeCaseProbe(_,_)") => {
                    Some(callable.clone())
                }
                _ => None,
            })
            .expect("captured probe callable identity");
        let callable =
            telos_semantic::metadata::stable_identity::from_stable_callable(&stable_callable).expect("captured portable callable converts to runtime identity");
        let mut vm = crate::artifact::materialize::bootstrap_vm_with_output(&loaded, Box::new(crate::vm::BufferedOutput::new()))
            .expect("materialize full artifact with source bootstrap denied");
        for (left, right, expected) in [(3, 1, true), (1, 3, false)] {
            let args = [crate::value::Value::int(left), crate::value::Value::int(right)];
            let result = vm.invoke_callable(&callable, None, &args).expect("invoke captured direct-case probe");
            assert_eq!(result.as_bool(), Some(expected), "captured V31 ordering for {left} > {right}");
        }
        assert_eq!(telos_semantic::canonical_image::canonical_universe_formal_image_build_count(), 0);
    }

    #[test]
    fn provider_built_carrier_case_image_loads_and_executes_without_source() {
        let limits = ValidationLimits::default();
        let (built, canonical) = build_full_universe_telosc_with_provider_and_case_capture_policy_for_test(
            &carrier_case_provider(),
            CaseCapturePolicy::PreserveForValidation,
            &limits,
            "carrierCaseGreater(_,on)",
        )
        .expect("capture and admit the generic carrier case through the formal image");
        assert!(canonical.formal_image().sources().is_empty());
        let image = decode_executable(&built.bytes, &limits);
        let prototype = image.prototypes.iter().find(|prototype| {
            matches!(&prototype.owner, PrototypeOwnerV1::Callable { callable } if callable.selector.as_ref().starts_with("carrierCaseGreater("))
        }).expect("captured carrier case callable");
        assert!(!prototype.case_trait_sites.is_empty());
        assert_eq!(
            prototype
                .case_provenance_anchors
                .iter()
                .filter(|anchor| matches!(anchor.kind, Anchor::CheckedCall { .. }))
                .count(),
            2
        );

        let scratch = tempfile::tempdir().expect("artifact scratch directory");
        let artifact_path = scratch.path().join("source-free-carrier-case.telosc");
        std::fs::write(&artifact_path, &built.bytes).expect("write carrier artifact");
        let output = std::process::Command::new(std::env::current_exe().expect("test binary path"))
            .arg("--exact")
            .arg("modules::canonical_artifact::source_free_direct_case_artifact::source_denied_carrier_case_child")
            .arg("--nocapture")
            .env("TELOS_DENY_SOURCE_BOOTSTRAP", "1")
            .env(ARTIFACT_PATH_ENV, &artifact_path)
            .output()
            .expect("launch source-denied carrier test");
        assert!(
            output.status.success(),
            "source-denied carrier child failed\nstdout:\n{}\nstderr:\n{}",
            String::from_utf8_lossy(&output.stdout),
            String::from_utf8_lossy(&output.stderr)
        );
        assert!(String::from_utf8_lossy(&output.stdout).contains("1 passed"));
    }

    #[test]
    fn labeled_carrier_case_provenance_formal_admission_matrix() {
        let limits = ValidationLimits::default();
        let (built, canonical) = build_full_universe_telosc_with_provider_and_case_capture_policy_for_test(
            &carrier_case_provider(),
            CaseCapturePolicy::PreserveForValidation,
            &limits,
            "carrierCaseGreater(_,on)",
        )
        .expect("positive compiler-captured carrier image must be admitted");
        let image = decode_executable(&built.bytes, &limits);
        let prototype_index = image.prototypes.iter().position(|prototype| {
            matches!(&prototype.owner, PrototypeOwnerV1::Callable { callable } if callable.selector.as_ref().starts_with("carrierCaseGreater("))
        }).expect("captured carrier case callable");

        // Use the same hostile cases as package admission, but exercise the
        // ordinary compiler-captured formal Universe image and its P7 authority.
        let view = canonical.compiler_image_view().expect("canonical compiler view");
        crate::artifact::validate::exercise_carrier_case_hostile_matrix(&image, prototype_index, view.formal.snapshot(), |label, corrupt| {
            let result = crate::artifact::validate::validate_executable_image(
                Arc::new(corrupt),
                view.linked.as_program(),
                view.formal,
                view.metadata,
                &ExecutableImageLimitsV1::default(),
            );
            assert!(result.is_err(), "formal admission accepted hostile carrier mutation: {label}");
        });
    }

    #[test]
    fn source_denied_carrier_case_child() {
        let Some(path) = std::env::var_os(ARTIFACT_PATH_ENV) else { return };
        let limits = ValidationLimits::default();
        assert_eq!(telos_semantic::canonical_image::canonical_universe_formal_image_build_count(), 0);
        let bytes = std::fs::read(path).expect("source-denied carrier artifact bytes");
        let loaded = load_universe_telosc_from_bytes(&bytes, &limits).expect("load carrier artifact without source bootstrap");
        assert!(loaded.formal_image.sources().is_empty());
        assert!(loaded.formal_image.snapshot().is_source_free_artifact_complete());
        let image = decode_executable(&bytes, &limits);
        let stable = image
            .prototypes
            .iter()
            .find_map(|prototype| match &prototype.owner {
                PrototypeOwnerV1::Callable { callable } if callable.selector.as_ref().split('\u{1f}').next() == Some("carrierCaseProbe(_,_)") => Some(callable),
                _ => None,
            })
            .expect("captured carrier probe identity");
        let callable = telos_semantic::metadata::stable_identity::from_stable_callable(stable).expect("portable carrier probe identity");
        let mut vm = crate::artifact::materialize::bootstrap_vm_with_output(&loaded, Box::new(crate::vm::BufferedOutput::new()))
            .expect("materialize carrier artifact without source");
        for (left, right, expected) in [(3, 1, true), (1, 3, false)] {
            let result = vm
                .invoke_callable(&callable, None, &[crate::value::Value::int(left), crate::value::Value::int(right)])
                .expect("invoke captured carrier probe");
            assert_eq!(result.as_bool(), Some(expected));
        }
        assert_eq!(telos_semantic::canonical_image::canonical_universe_formal_image_build_count(), 0);
    }
}

#[cfg(test)]
mod stable_tuple_g5_rebuilt_prefix_artifact {
    use super::*;
    use crate::modules::{build_full_package_telosc, load_package_telosc_from_bytes};
    use telos_compiler_artifact::executable::instruction::PortableInstructionV1;
    use telos_modules::{ModuleComponent, ModulePath, UniverseSourceProvider};

    const FIXTURE_DIR_ENV: &str = "TELOS_G5_REBUILT_PREFIX_FIXTURE_DIR";

    // Inherent Tuple implementations belong to universe.tuple, not an
    // arbitrary dependency package. Override that canonical module in the
    // test provider only; never modify the repository's Universe artifact.
    fn rebuilt_prefix(source_suffix: &str, limits: &ValidationLimits) -> BuiltUniverseTelosc {
        let module = ModuleId::universe(ModulePath::from_components(vec![ModuleComponent::from_identifier("tuple").unwrap()]));
        let source = UniverseSourceProvider::new().source_text(&module).expect("canonical Tuple source");
        let provider = UniverseSourceProvider::with_test_source_override(module, Arc::from(format!("{source}\n{source_suffix}\n")))
            .expect("isolated canonical Tuple provider");
        let canonical =
            crate::modules::canonical_universe::build_canonical_universe_program_with_provider(&provider).expect("build changed canonical Tuple source");
        let compiler =
            build_universe_telosc(&canonical.compiler_image_view().expect("compiler image"), limits).expect("publish changed canonical compiler image");
        let imported = load_universe_telosc_from_bytes(&compiler.bytes, limits).expect("import changed compiler image");
        let published =
            crate::modules::canonical_universe::build_canonical_universe_program_with_provider_and_formal_image(&provider, imported.formal_image.clone())
                .expect("re-lower changed provider in published coordinates");
        relower_full_universe_telosc(&published, &compiler.bytes, limits).expect("publish changed executable prefix")
    }

    #[test]
    fn rebuilt_canonical_getter_prefix_rejects_stale_projection() {
        let limits = ValidationLimits::default();
        let scratch = tempfile::tempdir().unwrap();
        let root = scratch.path();
        let baseline_path = std::env::var_os("TELOS_TEST_FULL_TELOSC_PATH")
            .map(PathBuf::from)
            .unwrap_or_else(|| Path::new(env!("CARGO_MANIFEST_DIR")).join("../artifacts/universe.telosc"));
        let baseline_bytes = std::fs::read(&baseline_path).expect("existing full Universe artifact");
        let baseline = load_universe_telosc_from_bytes(&baseline_bytes, &limits).expect("load baseline canonical prefix");
        std::fs::write(root.join("baseline.telosc"), &baseline_bytes).unwrap();
        let project = root.join("consumer");
        std::fs::create_dir_all(project.join("src")).unwrap();
        std::fs::write(
            project.join("Archon.toml"),
            "[package]\nname = \"g5prefixconsumer\"\nnamespace = \"g5prefixconsumer\"\nversion = \"0.1.0\"\n[lib]\n[[bin]]\nname = \"g5prefixconsumer\"\nentry = \"g5prefixconsumer.main\"\n",
        )
        .unwrap();
        std::fs::write(project.join("src/.telos"), "expose .main\n").unwrap();
        std::fs::write(
            project.join("src/main.telos"),
            "class Probe { Self.read(_ t: (Int, ready: Bool)) -> Bool { t.ready } }\nprint(Probe.read((7, ready: true)))\n",
        )
        .unwrap();
        let consumer = build_full_package_telosc(&project, &baseline, &[], &limits).expect("build consumer against unchanged canonical prefix");
        let view = TeloscContainerView::parse(&consumer.bytes, &limits).unwrap();
        let mut allocations = AllocationBudget::new(usize::try_from(limits.max_total_allocation_bytes).unwrap());
        let executable = ExecutableImageV1::decode(
            view.require_section(SectionKind::Executable).unwrap(),
            &limits,
            &ExecutableImageLimitsV1::default(),
            &mut allocations,
        )
        .expect("consumer executable");
        assert!(
            executable
                .prototypes
                .iter()
                .flat_map(|p| &p.code)
                .any(|op| matches!(op, PortableInstructionV1::GetTupleSlot { labeled: true, index: 0 }))
        );
        std::fs::write(root.join("consumer.telosc"), &consumer.bytes).unwrap();
        std::fs::remove_dir_all(&project).unwrap();
        assert!(!project.exists());

        for (name, suffix) in [
            ("applicable", "impl<***Es> Tuple<***Es> { ready -> Bool { false } }"),
            (
                "conditional",
                "trait G5PrefixGate {}\nimpl<***Es> Tuple<***Es> where Tuple<***Es> |= G5PrefixGate { ready -> Bool { false } }",
            ),
        ] {
            eprintln!("building {name} canonical prefix");
            let changed = rebuilt_prefix(suffix, &limits);
            assert_ne!(changed.bytes, baseline_bytes, "{name} must change the prefix");
            std::fs::write(root.join(format!("{name}.telosc")), changed.bytes).unwrap();
        }

        let output = std::process::Command::new(std::env::current_exe().unwrap())
            .args([
                "--exact",
                "modules::canonical_artifact::stable_tuple_g5_rebuilt_prefix_artifact::source_denied_child",
                "--nocapture",
            ])
            .env("TELOS_DENY_SOURCE_BOOTSTRAP", "1")
            .env("TELOS_UNIVERSE_ARTIFACT_STRICT", "1")
            .env(FIXTURE_DIR_ENV, root)
            .output()
            .expect("launch fresh source-denied child");
        assert!(
            output.status.success(),
            "source-denied child failed\nstdout:\n{}\nstderr:\n{}",
            String::from_utf8_lossy(&output.stdout),
            String::from_utf8_lossy(&output.stderr)
        );
        assert!(String::from_utf8_lossy(&output.stdout).contains("1 passed"), "child must select its regression");
    }

    #[test]
    fn source_denied_child() {
        let Some(root) = std::env::var_os(FIXTURE_DIR_ENV).map(PathBuf::from) else {
            return;
        };
        assert_eq!(std::env::var("TELOS_DENY_SOURCE_BOOTSTRAP").as_deref(), Ok("1"));
        assert_eq!(telos_semantic::canonical_image::canonical_universe_formal_image_build_count(), 0);
        assert!(!root.join("consumer").exists(), "consumer source must be absent");
        let limits = ValidationLimits::default();
        let consumer = std::fs::read(root.join("consumer.telosc")).unwrap();
        let baseline = load_universe_telosc(&root.join("baseline.telosc"), &limits).expect("load unchanged prefix without source");
        let loaded = load_package_telosc_from_bytes(&consumer, &baseline, &[], &limits).expect("admit unchanged consumer before testing changed prefixes");
        let mut vm = baseline.new_vm().unwrap();
        let output = crate::vm::BufferedOutput::new();
        let captured = output.handle();
        vm.set_output(Box::new(output));
        loaded.install_into(&mut vm).unwrap();
        assert_eq!(captured.bytes(), b"true\n");
        for (name, expected) in [
            ("applicable", "Tuple behavior shadows imported projection"),
            ("conditional", "Tuple getter miss could not be authenticated"),
        ] {
            let prefix = load_universe_telosc(&root.join(format!("{name}.telosc")), &limits).expect("load rebuilt canonical prefix without source");
            assert_ne!(prefix.artifact_digest(), baseline.artifact_digest());
            assert!(prefix.formal_image.sources().is_empty());
            let err = load_package_telosc_from_bytes(&consumer, &prefix, &[], &limits)
                .err()
                .expect("stale projection must be rejected");
            assert!(format!("{err:?}").contains(expected), "{name}: expected {expected}, got {err:?}");
        }
        assert_eq!(telos_semantic::canonical_image::canonical_universe_formal_image_build_count(), 0);
    }
}
