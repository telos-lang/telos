//! Package-scoped compiler artifact projection and `.telosc` writing.

use super::canonical_artifact::{TeloscArtifactError, TeloscBuildSummary, TeloscCapabilities};
use super::compile::{AnalyzedProgram, CompiledProgram, ProgramCompilationOptions, ProgramCompiler};
use super::package_image::PackageCompilerImage;
use std::collections::{BTreeMap, BTreeSet};
use telos_compiler_artifact::attribute::{AttributeArtifactSectionV1, attribute_section_schema};
use telos_compiler_artifact::container::{TeloscContainerBuilder, TeloscContainerView};
use telos_compiler_artifact::digest::{ArtifactDigest, DOMAIN_METADATA, DOMAIN_MODULE_WORLD, DOMAIN_QUERY_IMAGE, DOMAIN_SEMANTIC_WORLD};
use telos_compiler_artifact::header::{TELOSC_CONTAINER_SCHEMA_V2, TELOSC_MIN_READER_SCHEMA_V2};
use telos_compiler_artifact::identity::{PackageIdentityAbi, TeloscPackageIdentity, package_identity_fingerprint};
use telos_compiler_artifact::limits::ValidationLimits;
use telos_compiler_artifact::metadata::{METADATA_SECTION_SCHEMA_V1, MetadataPreflightLimits, MetadataSectionV1};
use telos_compiler_artifact::module_world_v5::ModuleWorldV5;
use telos_compiler_artifact::module_world_v8::MODULE_WORLD_SCHEMA_V8;
use telos_compiler_artifact::presentation::{DocumentationCoverageV1, DocumentationRetentionV1, PRESENTATION_SCHEMA_V2, PresentationSectionV1};
use telos_compiler_artifact::query::QUERY_IMAGE_SCHEMA_V4;
use telos_compiler_artifact::section::{SectionFlags, SectionKind};
use telos_compiler_artifact::semantic::world::SEMANTIC_WORLD_SCHEMA_V19;
use telos_compiler_artifact::test_catalog::{TEST_CATALOG_SCHEMA_V1, TestCatalogSectionV1};
use telos_compiler_artifact::test_catalog_v2::{
    ArtifactIdentity, StableTestId, TEST_CATALOG_V2_SCHEMA_V4, TestCatalogEntryInputV2, TestCatalogSectionV2, TestIsolationV2, TestRegistrationKindV2,
    TestTargetIdentityV2, TestTargetRoleV2,
};
use telos_compiler_artifact::test_entries_v1::{TEST_ENTRIES_SCHEMA_V1, TestEntryAuthoritySectionV1, TestEntryAuthorityV1};
use telos_modules::compiler_artifact::project_package_module_world_v8;
use telos_semantic::artifact::documentation::{owner_declaration_name, owner_module, project_documentation_records};
use telos_semantic::artifact::export::{export_query_image_v4_scoped, export_semantic_world_v4_scoped};
use telos_semantic::artifact::projection::ArtifactSemanticProjection;
use telos_semantic::documentation::DocumentationOwnerId;
use telos_semantic::metadata::stable_identity::{StableIdentityContext, to_stable_callable_with_context, to_stable_module_with_context};
use telos_semantic::static_value::StaticExportContext;
use telos_semantic::types::store::artifact::TypeExportContext;
use telos_type_meta::fingerprint::Fingerprint128;
use telos_type_meta::identity::StableProjectRef;

/// A compiler-only `.telosc` artifact published for one package identity.
#[derive(Clone, Debug)]
pub struct BuiltPackageTelosc {
    /// Encoded artifact bytes.
    pub bytes: Vec<u8>,
    /// Encoded section sizes and final artifact digest.
    pub summary: TeloscBuildSummary,
    /// Stable package identity embedded in the artifact header.
    pub identity: StableProjectRef,
    /// Incremental evidence graph captured from the package's semantic
    /// session, with a zero producer the caller stamps before encoding.
    /// Kept beside the artifact; it never changes [`Self::bytes`].
    pub incremental_graph: Option<std::sync::Arc<telos_semantic::incremental::IncrementalQueryGraphV1>>,
}

/// Presentation choices for one package artifact build.
///
/// Presentation never participates in semantic fingerprints, interface
/// digests, or executable hashes (`TLD-I1`): two builds that differ only in
/// these options agree on every section other than `PRESENTATION`.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct PackageBuildOptions {
    /// Which documentation the artifact retains. [`DocumentationRetentionV1::None`]
    /// writes no `PRESENTATION` section.
    pub documentation: DocumentationRetentionV1,
}

/// Builds a deterministic package compiler artifact from a captured image.
///
/// Equivalent to [`build_package_telosc_with_options`] with default options,
/// so the artifact carries no documentation.
pub fn build_package_telosc(image: &PackageCompilerImage, limits: &ValidationLimits) -> Result<BuiltPackageTelosc, TeloscArtifactError> {
    build_package_telosc_with_options(image, limits, &PackageBuildOptions::default())
}

/// Builds a deterministic package compiler artifact from a captured image.
///
/// The builder projects the module, semantic, query, metadata, and optional
/// presentation sections with one publishing identity context. If projection
/// discovers additional external owners, it retries once with the expanded
/// identity input set.
pub fn build_package_telosc_with_options(
    image: &PackageCompilerImage,
    limits: &ValidationLimits,
    options: &PackageBuildOptions,
) -> Result<BuiltPackageTelosc, TeloscArtifactError> {
    build_package_telosc_with_options_and_compiled(image, limits, options).map(|(artifact, _)| artifact)
}

pub(crate) fn build_package_telosc_with_options_and_compiled(
    image: &PackageCompilerImage,
    limits: &ValidationLimits,
    options: &PackageBuildOptions,
) -> Result<(BuiltPackageTelosc, CompiledProgram), TeloscArtifactError> {
    build_package_telosc_with_options_target_and_compiled(image, limits, options, None)
}

pub(crate) fn build_package_telosc_with_options_target_and_compiled(
    image: &PackageCompilerImage,
    limits: &ValidationLimits,
    options: &PackageBuildOptions,
    target_role: Option<&TestTargetRoleV2>,
) -> Result<(BuiltPackageTelosc, CompiledProgram), TeloscArtifactError> {
    let (identity, projection) = project_converged_package(image, limits, options, target_role)?;
    build_container(image, identity, projection, limits)
}

/// Keep the bounded identity retry and all projection checks ahead of
/// container construction. Only the converged, owned projection escapes.
fn project_converged_package(
    image: &PackageCompilerImage,
    limits: &ValidationLimits,
    options: &PackageBuildOptions,
    target_role: Option<&TestTargetRoleV2>,
) -> Result<(StableProjectRef, PackageProjection), TeloscArtifactError> {
    let (package, version) = match &image.identity {
        StableProjectRef::Package { package, version, .. } => (package.as_ref(), version.as_ref()),
        _ => return Err(incomplete("package compiler image has a non-package publishing identity")),
    };
    let mut identity_inputs = image.identity_external_projects.iter().cloned().collect::<BTreeSet<_>>();

    for pass in 0..2 {
        let fingerprint = package_identity_fingerprint(
            package,
            version,
            image.source_digest,
            &identity_inputs.iter().cloned().collect::<Vec<_>>(),
            &PackageIdentityAbi::from_header(image.base_header()),
        )?;
        let identity = StableProjectRef::Package {
            package: package.into(),
            version: version.into(),
            artifact_fingerprint: fingerprint,
        };
        let identity_context = StableIdentityContext::publishing(image.projects.as_ref(), image.project, &identity);
        let projection = project_package_sections(image, &identity_context, &identity_inputs, limits, options, target_role, &fingerprint)?;
        let actual_external = collect_external_projects(
            &identity,
            &projection.module_world,
            &projection.semantic_project_refs,
            &projection.attribute_project_refs,
            &projection.query_image,
            &projection.metadata,
            projection.presentation.as_ref(),
        )?;
        let new_inputs = actual_external.difference(&identity_inputs).cloned().collect::<Vec<_>>();
        if new_inputs.is_empty() {
            return Ok((identity, projection));
        }
        if pass == 1 {
            return Err(incomplete("package projection external-owner closure changed after the bounded identity retry"));
        }
        identity_inputs.extend(new_inputs);
    }

    Err(incomplete("package identity projection did not converge"))
}

/// Compiler-identity digests of the exact encoded section buffers. These
/// are not the directory's DOMAIN_SECTION digests or the artifact digest.
/// Constructed once per projection pass; never reused across identity retry.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct CompilerSectionDigests {
    interface: ArtifactDigest,
    semantic: ArtifactDigest,
    query: ArtifactDigest,
    metadata: ArtifactDigest,
}

impl CompilerSectionDigests {
    fn compute(module: &[u8], semantic: &[u8], query: &[u8], metadata: &[u8]) -> Self {
        Self {
            interface: ArtifactDigest::digest_domain(DOMAIN_MODULE_WORLD, module),
            semantic: ArtifactDigest::digest_domain(DOMAIN_SEMANTIC_WORLD, semantic),
            query: ArtifactDigest::digest_domain(DOMAIN_QUERY_IMAGE, query),
            metadata: ArtifactDigest::digest_domain(DOMAIN_METADATA, metadata),
        }
    }
}

struct PackageProjection {
    compiler_digests: CompilerSectionDigests,
    module_world: ModuleWorldV5,
    module_world_bytes: Vec<u8>,
    semantic_world_bytes: Vec<u8>,
    semantic_project_refs: BTreeSet<StableProjectRef>,
    attributes_bytes: Option<Vec<u8>>,
    attribute_project_refs: BTreeSet<StableProjectRef>,
    query_image: telos_compiler_artifact::query::QueryImageV4,
    query_image_bytes: Vec<u8>,
    metadata: std::sync::Arc<telos_type_meta::SemanticMetadataBundle>,
    metadata_bytes: Vec<u8>,
    presentation: Option<PresentationSectionV1>,
    presentation_bytes: Option<Vec<u8>>,
    test_catalog_bytes: Option<Vec<u8>>,
    test_catalog_v2_bytes: Option<Vec<u8>>,
    test_entry_authority_bytes: Option<Vec<u8>>,
    cli_schema_bytes: Option<Vec<u8>>,
    compiled: CompiledProgram,
}

fn project_package_sections(
    image: &PackageCompilerImage,
    identity_context: &StableIdentityContext<'_>,
    identity_inputs: &BTreeSet<StableProjectRef>,
    limits: &ValidationLimits,
    options: &PackageBuildOptions,
    target_role: Option<&TestTargetRoleV2>,
    artifact_fingerprint: &Fingerprint128,
) -> Result<PackageProjection, TeloscArtifactError> {
    let stable_module = |module: &telos_modules::ModuleId| to_stable_module_with_context(module, identity_context);
    let mut module_world_v8 = project_package_module_world_v8(
        &image.modules,
        &image.linked,
        image.external.as_ref(),
        &stable_module,
        image.availability(),
        limits,
    )
    .map_err(|error| incomplete(error.to_string()))?;
    module_world_v8
        .module_world
        .module_world
        .external_projects
        .extend(identity_inputs.iter().cloned());
    module_world_v8.module_world.module_world.external_projects.sort_unstable();
    module_world_v8.module_world.module_world.external_projects.dedup();
    module_world_v8.module_world.module_world.refresh_portable_topology_fingerprint()?;
    module_world_v8.validate(limits)?;
    let module_world_bytes = module_world_v8.encode()?;
    let module_world = module_world_v8.module_world.module_world.clone();

    let projection = ArtifactSemanticProjection::new(&image.snapshot, &image.scope, *identity_context);
    let mut types = TypeExportContext::new(&image.snapshot.store, *identity_context);
    let mut statics = StaticExportContext::new(image.snapshot.static_values.as_ref());
    crate::perf_span_result!(
        telos_observability::PerfPhase::PackageTypeRootRegistration,
        || {
            telos_semantic::artifact::roots::register_semantic_world_roots_scoped(projection, &mut types, &mut statics)?;
            statics.register_type_roots(&image.snapshot.static_values, &mut types, limits)?;
            Ok::<(), TeloscArtifactError>(())
        },
        |_| telos_observability::PerfOutcome::OtherFailure,
    )?;
    types.close_graph(&image.snapshot.store, limits)?;
    statics
        .close_graph(image.snapshot.static_values.as_ref(), &types, limits)
        .map_err(|error| incomplete(error.to_string()))?;
    let semantic_world = export_semantic_world_v4_scoped(projection, &types, &statics, &module_world, image.linked.runtime_requirements(), limits)
        .map_err(|error| incomplete(error.to_string()))?;
    let (semantic_world_bytes, semantic_project_refs) = semantic_world.encode_with_project_inventory()?;

    let semantic_attributes = telos_semantic::artifact::attribute_export::export_semantic_attributes(&image.snapshot, &image.scope, &types, limits)
        .map_err(|error| incomplete(error.to_string()))?;
    let attributes_section = AttributeArtifactSectionV1 {
        semantic_modules: semantic_attributes,
        executable: None,
    };
    let (attributes_bytes, attribute_project_refs) = if attributes_section.is_empty() {
        (None, BTreeSet::new())
    } else {
        let (bytes, refs) = attributes_section.encode_with_project_inventory()?;
        (Some(bytes), refs)
    };

    let query_image = export_query_image_v4_scoped(
        &image.scope,
        &image.queries,
        &image.dependency_fingerprints,
        &module_world,
        &semantic_world,
        types.identity_context(),
        limits,
    )
    .map_err(|error| incomplete(error.to_string()))?;
    let query_image_bytes = query_image.encode()?;

    let analyzed = AnalyzedProgram {
        compile_mode: image.compile_mode,
        project_universe: image.projects.clone(),
        linked: image.linked.clone(),
        semantic: image.snapshot.clone(),
        sources: image.sources.clone(),
        runtime_modules: image
            .scope
            .owned_modules()
            .ok_or_else(|| incomplete("package image has no explicit module scope"))?
            .clone(),
        entry: image.entry.clone(),
    };
    let source_fingerprint = Fingerprint128(image.source_digest.as_bytes()[..16].try_into().expect("digest prefix is 16 bytes"));
    let compile_options = ProgramCompilationOptions {
        certified_wrappers: image.certified_wrappers.clone(),
        ..ProgramCompilationOptions::default()
    };
    let compiled = ProgramCompiler::project_analyzed_for_package_image(&analyzed, &compile_options, &image.scope, *identity_context, source_fingerprint)
        .map_err(|error| incomplete(error.to_string()))?;
    let metadata = compiled
        .semantic_metadata
        .clone()
        .ok_or_else(|| incomplete("package metadata projection returned no bundle"))?;
    let preflight_limits = MetadataPreflightLimits {
        max_metadata_bytes: usize::try_from(limits.max_metadata_bytes).unwrap_or(usize::MAX),
        max_token_count: u32::try_from(limits.max_semantic_entries_per_family).unwrap_or(u32::MAX),
        max_container_count: u32::try_from(limits.max_semantic_entries_per_family).unwrap_or(u32::MAX),
        max_nesting_depth: u16::try_from(limits.max_recursion_depth).unwrap_or(u16::MAX),
    };
    let metadata_section = MetadataSectionV1::from_bundle(
        &metadata,
        package_identity_digest(image)?,
        &preflight_limits,
        &telos_type_meta::ValidationLimits::default(),
    )?;
    let metadata_bytes = metadata_section.encode()?;

    let presentation = project_documentation_section(image, &module_world, options.documentation, identity_context, limits)?;
    let presentation_bytes = presentation.as_ref().map(PresentationSectionV1::encode).transpose()?;
    if let Some(bytes) = &presentation_bytes
        && bytes.len() as u64 > limits.max_presentation_bytes
    {
        return Err(incomplete(format!(
            "presentation section is {} bytes, above the {} byte limit",
            bytes.len(),
            limits.max_presentation_bytes
        )));
    }

    let test_catalog_bytes = project_test_catalog_section(image)?;
    let package_digest = package_identity_digest(image)?;
    let target_identity = TestTargetIdentityV2 {
        package_digest,
        role: target_role.cloned().unwrap_or(TestTargetRoleV2::LibraryUnit),
    };
    let compiler_digests = CompilerSectionDigests::compute(&module_world_bytes, &semantic_world_bytes, &query_image_bytes, &metadata_bytes);
    let artifact_identity = ArtifactIdentity::derive_compiler(
        &package_digest,
        &target_identity,
        &image.source_digest,
        &compiler_digests.interface,
        &compiler_digests.semantic,
        &compiler_digests.query,
        &compiler_digests.metadata,
        &artifact_fingerprint.0,
    );
    let test_catalog_v2 = project_test_catalog_v2_section(image, &target_identity, artifact_identity)?;
    let test_entry_authority_bytes = test_catalog_v2
        .as_ref()
        .map(|catalog| project_test_entry_authority_section(image, catalog, identity_context, limits))
        .transpose()?;
    let test_catalog_v2_bytes = test_catalog_v2.as_ref().map(TestCatalogSectionV2::encode).transpose()?;
    let cli_schema_bytes = project_cli_schema_section(image)?;

    Ok(PackageProjection {
        compiler_digests,
        module_world,
        module_world_bytes,
        semantic_world_bytes,
        semantic_project_refs,
        attributes_bytes,
        attribute_project_refs,
        query_image,
        query_image_bytes,
        metadata,
        metadata_bytes,
        presentation,
        presentation_bytes,
        test_catalog_bytes,
        test_catalog_v2_bytes,
        test_entry_authority_bytes,
        cli_schema_bytes,
        compiled,
    })
}

/// Projects compiler-proven `deriving CliArguments` declarations into a
/// bounded, descriptive `CLI_SCHEMA` section (C8).
///
/// Returns `None` when no owned module declares a canonical `CliArguments`
/// derivation, keeping non-CLI packages byte-identical.
fn project_cli_schema_section(image: &PackageCompilerImage) -> Result<Option<Vec<u8>>, TeloscArtifactError> {
    let owned = image
        .scope
        .owned_modules()
        .ok_or_else(|| incomplete("package image has no explicit module scope"))?;
    let Some(section) = telos_semantic::cli_schema::collect_cli_schema_section(&image.snapshot, |module| owned.contains(module)) else {
        return Ok(None);
    };
    let limits = telos_compiler_artifact::cli_schema::CliSchemaLimitsV1::default();
    let mut budget = telos_type_meta::allocation::AllocationBudget::new(limits.max_text_bytes.saturating_mul(2));
    section.validate(&limits, &mut budget)?;
    Ok(Some(section.encode(&limits)?))
}

/// Projects the package's `@test` registrations into a `TEST_CATALOG` section.
///
/// Returns `None` when the package registers no tests, so ordinary packages are
/// byte-identical to before.
fn project_test_catalog_section(image: &PackageCompilerImage) -> Result<Option<Vec<u8>>, TeloscArtifactError> {
    let owned = image
        .scope
        .owned_modules()
        .ok_or_else(|| incomplete("package image has no explicit module scope"))?;
    let targets = telos_semantic::testing_attribute::collect_test_targets(&image.snapshot, |module| owned.contains(module))
        .into_iter()
        .filter(|target| !target.is_module_function)
        .collect::<Vec<_>>();
    if targets.is_empty() {
        return Ok(None);
    }
    let section = TestCatalogSectionV1::from_targets(
        package_identity_digest(image)?,
        targets
            .into_iter()
            .map(|target| (target.module, target.owner, target.selector, target.occurrence)),
    );
    Ok(Some(section.encode()?))
}

fn project_test_catalog_v2_section(
    image: &PackageCompilerImage,
    target_identity: &TestTargetIdentityV2,
    artifact_identity: ArtifactIdentity,
) -> Result<Option<TestCatalogSectionV2>, TeloscArtifactError> {
    let owned = image
        .scope
        .owned_modules()
        .ok_or_else(|| incomplete("package image has no explicit module scope"))?;
    let entries = image
        .snapshot
        .testing_registrations
        .entries
        .iter()
        .filter(|entry| owned.contains(&entry.module))
        .map(|entry| {
            let kind = match entry.kind {
                telos_semantic::testing_attribute::TestRegistrationKind::Test => TestRegistrationKindV2::Test,
                telos_semantic::testing_attribute::TestRegistrationKind::Example => TestRegistrationKindV2::Example,
                telos_semantic::testing_attribute::TestRegistrationKind::Property => TestRegistrationKindV2::Property,
                telos_semantic::testing_attribute::TestRegistrationKind::Bench => TestRegistrationKindV2::Bench,
            };
            let module = entry.module.path.components().iter().map(|c| c.as_str()).collect::<Vec<_>>().join("/");
            TestCatalogEntryInputV2 {
                kind,
                module,
                owner: entry.owner.name.to_string(),
                selector: telos_semantic::identity::encode_source_callable_selector(&entry.callable.selector, entry.callable.local),
                occurrence: entry.occurrence,
                parameter_count: entry.parameter_count as u32,
                tags: entry.policy.tags.iter().map(|tag| tag.to_string()).collect::<Vec<_>>(),
                timeout_nanoseconds: entry.policy.timeout_nanoseconds,
                isolation: entry.policy.isolation.map(|isolation| match isolation {
                    telos_semantic::testing_attribute::TestIsolation::InProcess => TestIsolationV2::InProcess,
                    telos_semantic::testing_attribute::TestIsolation::VirtualMachine => TestIsolationV2::VirtualMachine,
                    telos_semantic::testing_attribute::TestIsolation::Subprocess => TestIsolationV2::Subprocess,
                }),
                skip_reason: entry.policy.skip_reason.as_deref().map(str::to_owned),
            }
        });
    let section = TestCatalogSectionV2::from_target_entries(target_identity.clone(), artifact_identity, entries);
    if section.registrations.is_empty() { Ok(None) } else { Ok(Some(section)) }
}

fn project_test_entry_authority_section(
    image: &PackageCompilerImage,
    catalog: &TestCatalogSectionV2,
    identity_context: &StableIdentityContext<'_>,
    limits: &ValidationLimits,
) -> Result<Vec<u8>, TeloscArtifactError> {
    let owned = image
        .scope
        .owned_modules()
        .ok_or_else(|| incomplete("package image has no explicit module scope"))?;
    let rows = catalog.registrations.iter().map(|row| (row.test_id, row)).collect::<BTreeMap<_, _>>();
    let mut entries = Vec::with_capacity(catalog.registrations.len());

    for registration in image
        .snapshot
        .testing_registrations
        .entries
        .iter()
        .filter(|entry| owned.contains(&entry.module))
    {
        let kind = match registration.kind {
            telos_semantic::testing_attribute::TestRegistrationKind::Test => TestRegistrationKindV2::Test,
            telos_semantic::testing_attribute::TestRegistrationKind::Example => TestRegistrationKindV2::Example,
            telos_semantic::testing_attribute::TestRegistrationKind::Property => TestRegistrationKindV2::Property,
            telos_semantic::testing_attribute::TestRegistrationKind::Bench => TestRegistrationKindV2::Bench,
        };
        let module = registration
            .module
            .path
            .components()
            .iter()
            .map(|component| component.as_str())
            .collect::<Vec<_>>()
            .join("/");
        let owner = registration.owner.name.to_string();
        let selector = telos_semantic::identity::encode_source_callable_selector(&registration.callable.selector, registration.callable.local);
        let test_id = StableTestId::derive(&catalog.target, kind, &module, &owner, &selector);
        let row = rows
            .get(&test_id)
            .ok_or_else(|| incomplete("testing registration has no matching public catalog row"))?;
        if row.kind != kind || row.parameter_count != registration.parameter_count as u32 {
            return Err(incomplete("testing registration shape disagrees with public catalog row"));
        }
        entries.push(TestEntryAuthorityV1 {
            test_id,
            entry_id: row.entry_id,
            kind,
            parameter_count: row.parameter_count,
            callable: to_stable_callable_with_context(&registration.callable, identity_context),
        });
    }

    entries.sort_by_key(|entry| entry.test_id);
    let section = TestEntryAuthoritySectionV1 {
        artifact_identity: catalog.artifact_identity,
        entries,
    };
    section
        .validate_against_catalog(catalog, limits)
        .map_err(|error| incomplete(error.to_string()))?;
    section.encode().map_err(|error| incomplete(error.to_string()))
}

/// Projects the package's documentation into a `PRESENTATION` section.
///
/// Returns `None` for [`DocumentationRetentionV1::None`]. Under
/// [`DocumentationRetentionV1::Public`] a record is kept when its owner is a
/// module, or when the declaration it belongs to is exported by its module;
/// [`DocumentationRetentionV1::All`] keeps every record. Coverage counts the
/// documentable symbols that pass the same filter. Records whose owners have
/// no portable identity (source-site bindings) are omitted.
pub fn project_documentation_section(
    image: &PackageCompilerImage,
    module_world: &ModuleWorldV5,
    retention: DocumentationRetentionV1,
    identity_context: &StableIdentityContext<'_>,
    limits: &ValidationLimits,
) -> Result<Option<PresentationSectionV1>, TeloscArtifactError> {
    if retention == DocumentationRetentionV1::None {
        return Ok(None);
    }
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
        if retention == DocumentationRetentionV1::All {
            return true;
        }
        let Some(module) = owner_module(owner) else {
            return false;
        };
        let Some(name) = owner_declaration_name(owner) else {
            // Module-level documentation has no declaration to hide behind.
            return matches!(owner, DocumentationOwnerId::Module(_));
        };
        exported
            .get(&to_stable_module_with_context(&module, identity_context))
            .is_some_and(|names| names.contains(name.as_ref()))
    };

    let records = project_documentation_records(&image.documentation, identity_context, &keep);
    let owned_modules: Vec<telos_modules::ModuleId> = match image.scope.owned_modules() {
        Some(set) => set.iter().cloned().collect(),
        None => image.sources.keys().cloned().collect(),
    };
    let is_exported = |mod_id: &telos_modules::ModuleId, name: &str| -> bool {
        exported
            .get(&to_stable_module_with_context(mod_id, identity_context))
            .is_some_and(|names| names.contains(name))
    };
    let api_surface = telos_semantic::api_surface::build_api_surface(&image.snapshot, &owned_modules, retention, &is_exported, identity_context)
        .map_err(|error| incomplete(error.to_string()))?;
    let total_symbols = api_surface.total_eligible;
    let coverage = DocumentationCoverageV1 {
        documented_symbols: u32::try_from(records.len()).map_err(|_| incomplete("documentation record count exceeds u32"))?,
        total_symbols: u32::try_from(total_symbols.max(records.len())).map_err(|_| incomplete("documentable symbol count exceeds u32"))?,
    };
    let type_projection =
        telos_semantic::api_surface::build_api_declaration_type_graph(&image.snapshot, &owned_modules, &api_surface.symbols, identity_context, limits)
            .map_err(|error| incomplete(error.to_string()))?;
    let mut section = PresentationSectionV1::with_api_surface(
        retention,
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
    Ok(Some(section))
}

fn build_container(
    image: &PackageCompilerImage,
    identity: StableProjectRef,
    projection: PackageProjection,
    limits: &ValidationLimits,
) -> Result<(BuiltPackageTelosc, CompiledProgram), TeloscArtifactError> {
    let package_identity = match &identity {
        StableProjectRef::Package { package, version, .. } => TeloscPackageIdentity::Package {
            package: package.clone(),
            version: version.clone(),
        },
        _ => return Err(incomplete("final package identity is not persistent")),
    };
    let mut header = image.base_header().as_ref().clone();
    header.container_schema = TELOSC_CONTAINER_SCHEMA_V2;
    header.minimum_reader_schema = TELOSC_MIN_READER_SCHEMA_V2;
    header.package_identity = package_identity.clone();
    header.capabilities = telos_compiler_artifact::header::TeloscCapabilities::CANONICAL_COMPILER_IMAGE_V1
        | telos_compiler_artifact::header::TeloscCapabilities::RUNTIME_PUBLIC_METADATA;
    header.source_digest = image.source_digest;
    header.interface_digest = projection.compiler_digests.interface;
    header.semantic_digest = projection.compiler_digests.semantic;
    header.query_digest = projection.compiler_digests.query;
    header.metadata_digest = projection.compiler_digests.metadata;
    header.artifact_digest = ArtifactDigest::ZERO;
    header.section_count = 4;
    if projection.attributes_bytes.is_some() {
        header.capabilities |= telos_compiler_artifact::header::TeloscCapabilities::ATTRIBUTE_PUBLICATION;
        header.section_count += 1;
    }
    if projection.presentation_bytes.is_some() {
        header.capabilities |= telos_compiler_artifact::header::TeloscCapabilities::PRESENTATION;
        header.section_count += 1;
    }
    if projection.test_catalog_bytes.is_some() {
        header.capabilities |= telos_compiler_artifact::header::TeloscCapabilities::TEST_CATALOG;
        header.section_count += 1;
    }
    if projection.test_catalog_v2_bytes.is_some() {
        // Compiler-only artifacts are statically plannable. Direct execution
        // becomes authoritative only after executable attachment rebinds this
        // catalog together with TEST_ENTRIES_V1.
        header
            .capabilities
            .remove(telos_compiler_artifact::header::TeloscCapabilities::DIRECT_ENTRIES_V2);
        header.section_count += 1;
    }
    if projection.test_entry_authority_bytes.is_some() {
        header.section_count += 1;
    }
    if projection.cli_schema_bytes.is_some() {
        header.capabilities |= telos_compiler_artifact::header::TeloscCapabilities::CLI_SCHEMA;
        header.section_count += 1;
    }

    let module_world_bytes = projection.module_world_bytes.len();
    let semantic_world_bytes = projection.semantic_world_bytes.len();
    let query_image_bytes = projection.query_image_bytes.len();
    let metadata_bytes = projection.metadata_bytes.len();
    let attributes_bytes_len = projection.attributes_bytes.as_ref().map_or(0, Vec::len);

    let mut builder = TeloscContainerBuilder::new(header);
    builder.add_section(
        SectionKind::ModuleWorld,
        MODULE_WORLD_SCHEMA_V8,
        SectionFlags::REQUIRED,
        projection.module_world_bytes,
    );
    builder.add_section(
        SectionKind::SemanticWorld,
        SEMANTIC_WORLD_SCHEMA_V19,
        SectionFlags::REQUIRED,
        projection.semantic_world_bytes,
    );
    builder.add_section(
        SectionKind::QueryImage,
        QUERY_IMAGE_SCHEMA_V4,
        SectionFlags::REQUIRED,
        projection.query_image_bytes,
    );
    builder.add_section(
        SectionKind::Metadata,
        METADATA_SECTION_SCHEMA_V1,
        SectionFlags::REQUIRED,
        projection.metadata_bytes,
    );
    if let Some(bytes) = projection.attributes_bytes {
        builder.add_section(SectionKind::Attributes, attribute_section_schema(&bytes)?, SectionFlags::REQUIRED, bytes);
    }
    // Optional: a reader that ignores presentation still reads every required section.
    if let Some(bytes) = projection.presentation_bytes {
        builder.add_section(SectionKind::Presentation, PRESENTATION_SCHEMA_V2, SectionFlags::empty(), bytes);
    }
    if let Some(bytes) = projection.test_catalog_bytes {
        builder.add_section(SectionKind::TestCatalog, TEST_CATALOG_SCHEMA_V1, SectionFlags::empty(), bytes);
    }
    if let Some(bytes) = projection.test_catalog_v2_bytes {
        builder.add_section(SectionKind::TestCatalogV2, TEST_CATALOG_V2_SCHEMA_V4, SectionFlags::empty(), bytes);
    }
    if let Some(bytes) = projection.test_entry_authority_bytes {
        builder.add_section(SectionKind::TestEntries, TEST_ENTRIES_SCHEMA_V1, SectionFlags::empty(), bytes);
    }
    let cli_schema_bytes = projection.cli_schema_bytes.as_ref().map_or(0, Vec::len);
    if let Some(bytes) = projection.cli_schema_bytes {
        builder.add_section(
            SectionKind::CliSchema,
            telos_compiler_artifact::cli_schema::CLI_SCHEMA_SCHEMA_V2,
            SectionFlags::empty(),
            bytes,
        );
    }
    let bytes = builder.build().map_err(|error| incomplete(error.to_string()))?;
    let container = TeloscContainerView::parse(&bytes, limits).map_err(|error| incomplete(error.to_string()))?;
    let mut capabilities = TeloscCapabilities::compiler_only_v1();
    capabilities.attribute_publication = attributes_bytes_len > 0;
    capabilities.cli_schema = cli_schema_bytes > 0;
    let summary = TeloscBuildSummary {
        capabilities,
        module_world_bytes,
        semantic_world_bytes,
        query_image_bytes,
        metadata_bytes,
        attributes_bytes: attributes_bytes_len,
        executable_bytes: 0,
        cli_schema_bytes,
        artifact_digest: *container.header().artifact_digest.as_bytes(),
    };
    Ok((
        BuiltPackageTelosc {
            bytes,
            summary,
            identity,
            incremental_graph: Some(std::sync::Arc::clone(&image.incremental_graph)),
        },
        projection.compiled,
    ))
}

fn collect_external_projects(
    identity: &StableProjectRef,
    module_world: &ModuleWorldV5,
    semantic_project_refs: &BTreeSet<StableProjectRef>,
    attribute_project_refs: &BTreeSet<StableProjectRef>,
    query_image: &telos_compiler_artifact::query::QueryImageV4,
    metadata: &telos_type_meta::SemanticMetadataBundle,
    presentation: Option<&PresentationSectionV1>,
) -> Result<BTreeSet<StableProjectRef>, TeloscArtifactError> {
    let mut projects = module_world.external_projects.iter().cloned().collect::<BTreeSet<_>>();
    projects.extend(module_world.external_modules.iter().map(|module| module.project.clone()));
    projects.extend(semantic_project_refs.iter().cloned());
    projects.extend(attribute_project_refs.iter().cloned());
    for root in &query_image.supported_roots {
        collect_query_owner_project(&root.key.owner, &mut projects);
    }
    for evidence in &query_image.dependency_evidence {
        collect_query_owner_project(&evidence.key.owner, &mut projects);
        collect_query_owner_project(&evidence.stable_aggregate_owner, &mut projects);
    }
    let metadata_json = serde_json::to_value(metadata).map_err(|error| incomplete(error.to_string()))?;
    collect_metadata_projects(&metadata_json, &mut projects);
    if let Some(presentation) = presentation {
        presentation.collect_external_projects(&mut projects)?;
    }
    projects.remove(identity);
    if projects
        .iter()
        .any(|project| matches!(project, StableProjectRef::SourceArtifact { .. } | StableProjectRef::Session { .. }))
    {
        return Err(incomplete("package projection contains a non-persistent external project identity"));
    }
    Ok(projects)
}

fn collect_metadata_projects(value: &serde_json::Value, projects: &mut BTreeSet<StableProjectRef>) {
    match value {
        serde_json::Value::Object(object) => {
            if let Some(project) = object.get("project")
                && let Ok(project) = serde_json::from_value::<StableProjectRef>(project.clone())
            {
                projects.insert(project);
            }
            for child in object.values() {
                collect_metadata_projects(child, projects);
            }
        }
        serde_json::Value::Array(items) => {
            for child in items {
                collect_metadata_projects(child, projects);
            }
        }
        _ => {}
    }
}

fn collect_query_owner_project(owner: &telos_compiler_artifact::query::PortableQueryOwnerKeyV1, projects: &mut BTreeSet<StableProjectRef>) {
    projects.insert(owner.project().clone());
}

fn package_identity_digest(image: &PackageCompilerImage) -> Result<[u8; 32], TeloscArtifactError> {
    match &image.identity {
        StableProjectRef::Package { package, version, .. } => Ok(TeloscPackageIdentity::Package {
            package: package.clone(),
            version: version.clone(),
        }
        .digest()
        .as_bytes()
        .to_owned()),
        _ => Err(incomplete("package compiler image has a non-package publishing identity")),
    }
}

fn incomplete(message: impl Into<String>) -> TeloscArtifactError {
    TeloscArtifactError::CanonicalImage(telos_semantic::canonical_image::CanonicalImageError::IncompletePublication(message.into()))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::modules::canonical_artifact::{build_full_universe_telosc, load_universe_telosc_from_bytes};
    use crate::modules::canonical_universe::canonical_universe_program;
    use crate::modules::package_executable::build_full_package_telosc;
    use telos_compiler_artifact::test_catalog_v2::{TestCatalogSectionV2, TestIsolationV2};

    #[test]
    fn converged_package_projection_preserves_bytes_and_moves_compiled_program() {
        let limits = ValidationLimits::default();
        // Pin the checked-in artifact rather than rebuild Universe for each arm.
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap();
        let universe =
            crate::modules::canonical_artifact::load_universe_telosc(&root.join("artifacts/universe.telosc"), &limits).expect("admit pinned Universe");
        let temp = tempfile::tempdir().unwrap();
        let pkg = temp.path().join("projection_sample");
        std::fs::create_dir_all(pkg.join("src")).unwrap();
        std::fs::write(
            pkg.join("Archon.toml"),
            "[package]\nname = \"projection_sample\"\nnamespace = \"projection_sample\"\nversion = \"0.1.0\"\n\n[lib]\n",
        )
        .unwrap();
        std::fs::write(pkg.join("src/.telos"), "expose .values\n").unwrap();
        std::fs::write(
            pkg.join("src/values.telos"),
            "/// A sample value.\nclass Sample {\n  /// Reads the value.\n  Self.value() -> Int { 42 }\n}\nexport Sample\n",
        )
        .unwrap();
        let image = PackageCompilerImage::capture_from_universe(&pkg, &universe, &limits).expect("capture package");
        for documentation in [DocumentationRetentionV1::None, DocumentationRetentionV1::All] {
            let options = PackageBuildOptions { documentation };
            let (identity, projection) = project_converged_package(&image, &limits, &options, None).expect("converged projection");
            let expected_identity = identity.clone();
            let expected_digests = CompilerSectionDigests {
                interface: ArtifactDigest::digest_domain(DOMAIN_MODULE_WORLD, &projection.module_world_bytes),
                semantic: ArtifactDigest::digest_domain(DOMAIN_SEMANTIC_WORLD, &projection.semantic_world_bytes),
                query: ArtifactDigest::digest_domain(DOMAIN_QUERY_IMAGE, &projection.query_image_bytes),
                metadata: ArtifactDigest::digest_domain(DOMAIN_METADATA, &projection.metadata_bytes),
            };
            assert_eq!(projection.compiler_digests, expected_digests);
            // The original clone would allocate distinct BTreeMap nodes.
            let entry = projection.compiled.entry.clone();
            let original = projection.compiled.modules.get(&entry).expect("entry module") as *const _;
            let (built, compiled) = build_container(&image, identity, projection, &limits).expect("assemble");
            assert_eq!(built.identity, expected_identity);
            assert_eq!(compiled.entry, entry);
            assert_eq!(compiled.modules.get(&entry).unwrap() as *const _, original);
            let view = TeloscContainerView::parse(&built.bytes, &limits).unwrap();
            let mut header = view.header().clone();
            // Independent old-path digest computation over encoded payloads.
            header.interface_digest = ArtifactDigest::digest_domain(DOMAIN_MODULE_WORLD, view.require_section(SectionKind::ModuleWorld).unwrap());
            header.semantic_digest = ArtifactDigest::digest_domain(DOMAIN_SEMANTIC_WORLD, view.require_section(SectionKind::SemanticWorld).unwrap());
            header.query_digest = ArtifactDigest::digest_domain(DOMAIN_QUERY_IMAGE, view.require_section(SectionKind::QueryImage).unwrap());
            header.metadata_digest = ArtifactDigest::digest_domain(DOMAIN_METADATA, view.require_section(SectionKind::Metadata).unwrap());
            header.artifact_digest = ArtifactDigest::ZERO;
            let mut reference = TeloscContainerBuilder::new(header);
            for section in view.directory() {
                reference.add_section(
                    section.kind,
                    section.schema_version,
                    section.flags,
                    view.require_section(section.kind).unwrap().to_vec(),
                );
            }
            assert_eq!(reference.build().unwrap(), built.bytes);
            let public = build_package_telosc_with_options(&image, &limits, &options).unwrap();
            assert_eq!(public.bytes, built.bytes);
            assert_eq!(public.summary, built.summary);
            assert_eq!(public.identity, built.identity);
        }
    }

    #[test]
    #[ignore = "explicit debug qualification of redundant compiler-domain hashing"]
    fn compiler_section_digest_debug_scale() {
        use std::time::Instant;
        let limits = ValidationLimits::default();
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap();
        let bytes = std::fs::read(root.join("artifacts/universe.telosc")).unwrap();
        let view = TeloscContainerView::parse(&bytes, &limits).unwrap();
        let module = view.require_section(SectionKind::ModuleWorld).unwrap();
        let semantic = view.require_section(SectionKind::SemanticWorld).unwrap();
        let query = view.require_section(SectionKind::QueryImage).unwrap();
        let metadata = view.require_section(SectionKind::Metadata).unwrap();
        let size = module.len() + semantic.len() + query.len() + metadata.len();
        let run = |repeat: bool| {
            let start = Instant::now();
            let d = std::hint::black_box(CompilerSectionDigests::compute(module, semantic, query, metadata));
            let h = if repeat {
                std::hint::black_box(CompilerSectionDigests::compute(module, semantic, query, metadata))
            } else {
                std::hint::black_box(d)
            };
            assert_eq!(d, h);
            (h, start.elapsed().as_secs_f64() * 1000.0)
        };
        let mut samples = Vec::new();
        for i in 0..7 {
            let (a, b) = if i % 2 == 0 {
                (run(true), run(false))
            } else {
                let b = run(false);
                (run(true), b)
            };
            assert_eq!(a.0, b.0);
            samples.push((a.1, b.1));
        }
        eprintln!("compiler-domain digest calls=8/4 bytes={}/{} baseline/candidate ms={samples:?}", size * 2, size);
    }

    #[test]
    fn test_catalog_v2_end_to_end_captures_skip_and_isolate() {
        let limits = ValidationLimits::default();
        let universe_built = build_full_universe_telosc(canonical_universe_program().unwrap(), &limits).unwrap();
        let universe = load_universe_telosc_from_bytes(&universe_built.bytes, &limits).unwrap();

        let testkit_root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap().join("packages/testkit");
        let testkit_built = build_full_package_telosc(&testkit_root, &universe, &[], &limits).unwrap();

        let temp = tempfile::tempdir().unwrap();
        let pkg = temp.path().join("sample");
        std::fs::create_dir_all(pkg.join("src")).unwrap();
        std::fs::write(
            pkg.join("Archon.toml"),
            format!(
                "[package]\nname = \"sample\"\nnamespace = \"sample\"\nversion = \"0.1.0\"\n\n[lib]\n\n[dependencies]\ntestkit = {{ path = \"{}\" }}\n",
                testkit_root.display()
            ),
        )
        .unwrap();
        std::fs::write(pkg.join("src/.telos"), "expose .checks\n").unwrap();
        std::fs::write(
            pkg.join("src/checks.telos"),
            "from testkit import TestIsolation, isolate, skip, test\n\nclass Checks {\n  @test\n  alpha() -> Unit { let _ = 1 }\n}\n\n@test\n@isolate(TestIsolation::Subprocess)\n@skip(\"pending\")\nfn beta() -> Unit { let _ = 2 }\n",
        )
        .unwrap();

        let built = build_full_package_telosc(&pkg, &universe, std::slice::from_ref(&testkit_built.bytes), &limits).unwrap();
        let catalog = TestCatalogSectionV2::read_from_artifact(&built.bytes, &limits)
            .unwrap()
            .expect("expected TEST_CATALOG_V2 section");
        let view = TeloscContainerView::parse(&built.bytes, &limits).unwrap();
        let private_payload = view
            .get_section(SectionKind::TestEntries)
            .expect("direct-entry artifact carries TEST_ENTRIES_V1");
        let mut private_budget = telos_type_meta::allocation::AllocationBudget::new(usize::try_from(limits.max_total_allocation_bytes).unwrap_or(usize::MAX));
        let private =
            telos_compiler_artifact::test_entries_v1::TestEntryAuthoritySectionV1::decode_with_allocation_budget(private_payload, &limits, &mut private_budget)
                .unwrap();
        private.validate_against_catalog(&catalog, &limits).unwrap();
        assert_eq!(private.entries.len(), 2);
        assert_eq!(catalog.registrations.len(), 2, "{catalog:#?}");
        let beta = catalog.registrations.iter().find(|r| r.selector.starts_with("beta")).unwrap();
        assert_eq!(beta.isolation, Some(TestIsolationV2::Subprocess));
        assert_eq!(beta.skip_reason.as_deref(), Some("pending"));

        // An otherwise structurally valid catalog must not override the
        // typed policy that the compiler persisted in attribute publications.
        let mut tampered_catalog = catalog.clone();
        tampered_catalog
            .registrations
            .iter_mut()
            .find(|row| row.selector.starts_with("beta"))
            .unwrap()
            .skip_reason = Some("substituted policy".into());
        let mut header = view.header().clone();
        header.artifact_digest = telos_compiler_artifact::digest::ArtifactDigest::ZERO;
        let mut builder = TeloscContainerBuilder::new(header);
        for entry in view.directory() {
            let payload = if entry.kind == SectionKind::TestCatalogV2 {
                tampered_catalog.encode().unwrap()
            } else {
                view.require_section(entry.kind).unwrap().to_vec()
            };
            builder.add_section(entry.kind, entry.schema_version, entry.flags, payload);
        }
        let tampered = builder.build().unwrap();
        assert!(
            crate::modules::load_package_telosc_from_bytes(&tampered, &universe, std::slice::from_ref(&testkit_built.bytes), &limits,).is_err(),
            "catalog metadata cannot replace typed registration policy",
        );

        let mut header = view.header().clone();
        header.artifact_digest = telos_compiler_artifact::digest::ArtifactDigest::ZERO;
        header.section_count -= 1;
        let mut builder = TeloscContainerBuilder::new(header);
        for entry in view.directory() {
            if entry.kind != SectionKind::TestEntries {
                builder.add_section(
                    entry.kind,
                    entry.schema_version,
                    entry.flags,
                    view.require_section(entry.kind).unwrap().to_vec(),
                );
            }
        }
        // Either the container writer or the loader must reject this capability
        // claim; it must never fall back to legacy/descriptive authority.
        if let Ok(missing_private) = builder.build() {
            assert!(
                crate::modules::load_package_telosc_from_bytes(&missing_private, &universe, std::slice::from_ref(&testkit_built.bytes), &limits,).is_err(),
                "direct capability requires private entries",
            );
        }

        // A source-free receiver must obtain explicit framework provenance:
        // no authority is reconstructed from the bytes' claimed source digest.
        let receiver = load_universe_telosc_from_bytes(&universe_built.bytes, &limits).unwrap();
        assert!(
            crate::modules::load_package_telosc_from_bytes(&built.bytes, &receiver, std::slice::from_ref(&testkit_built.bytes), &limits,).is_err(),
            "untrusted framework dependency cannot authenticate typed registrations"
        );
        receiver.pin_testing_framework_artifact(
            telos_modules::TestingFrameworkPackage::Testkit,
            telos_compiler_artifact::digest::ArtifactDigest::from_bytes(testkit_built.summary.artifact_digest),
        );
        assert!(
            crate::modules::load_package_telosc_from_bytes(&built.bytes, &receiver, std::slice::from_ref(&testkit_built.bytes), &limits,).is_ok(),
            "exact toolchain pin permits source-free admission"
        );

        // T15 protocol validation and private adapter execution
        let loaded = crate::modules::load_package_telosc_from_bytes(&built.bytes, &universe, &[testkit_built.bytes], &limits).unwrap();
        assert_eq!(
            loaded.execution_capability(),
            telos_compiler_artifact::test_catalog_v2::TestExecutionCapability::DirectEntriesV2
        );
        let alpha = catalog.registrations.iter().find(|r| r.selector.starts_with("alpha")).unwrap();
        let valid_req = telos_compiler_artifact::test_catalog_v2::TestExecutionRequestV1 {
            protocol_version: telos_compiler_artifact::test_catalog_v2::TEST_EXECUTION_PROTOCOL_V1,
            run_identity: "unit".into(),
            artifact_identity: catalog.artifact_identity,
            target_identity: catalog.target.clone(),
            root_seed: 7,
            selected: vec![telos_compiler_artifact::test_catalog_v2::SelectedTestEntryRequestV1 {
                stable_test_id: alpha.test_id,
                test_entry_id: alpha.entry_id,
                ordinal: 0,
            }],
        };
        let prepared = loaded.prepare_direct_test_execution(&valid_req).unwrap();
        let mut vm = universe.new_vm().unwrap();
        loaded.install_into(&mut vm).unwrap();
        loaded.execute_direct_test_entry(&mut vm, &prepared.entries[0]).unwrap();

        let mut bad_proto = valid_req.clone();
        bad_proto.protocol_version = 99;
        assert!(matches!(
            loaded.prepare_direct_test_execution(&bad_proto),
            Err(crate::modules::DirectTestProtocolError::UnsupportedProtocolVersion(99))
        ));

        let mut bad_artifact = valid_req.clone();
        bad_artifact.artifact_identity = ArtifactIdentity([0xff; 32]);
        assert!(matches!(
            loaded.prepare_direct_test_execution(&bad_artifact),
            Err(crate::modules::DirectTestProtocolError::ArtifactIdentityMismatch)
        ));

        let mut bad_entry = valid_req.clone();
        bad_entry.selected[0].test_entry_id = telos_compiler_artifact::test_catalog_v2::TestEntryId([0xaa; 16]);
        assert!(matches!(
            loaded.prepare_direct_test_execution(&bad_entry),
            Err(crate::modules::DirectTestProtocolError::EntryIdMismatch(_))
        ));

        let mut dup_instance = valid_req;
        dup_instance.selected.push(dup_instance.selected[0].clone());
        assert!(matches!(
            loaded.prepare_direct_test_execution(&dup_instance),
            Err(crate::modules::DirectTestProtocolError::DuplicateSelectedInstance(_, 0))
        ));
    }

    #[test]
    fn custom_attribute_publishing_test_registration_key_rejects_invalid_shapes_semantically() {
        let limits = ValidationLimits::default();
        let universe_built = build_full_universe_telosc(canonical_universe_program().unwrap(), &limits).unwrap();
        let universe = load_universe_telosc_from_bytes(&universe_built.bytes, &limits).unwrap();

        let testkit_root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap().join("packages/testkit");
        let testkit_built = build_full_package_telosc(&testkit_root, &universe, &[], &limits).unwrap();

        let temp = tempfile::tempdir().unwrap();
        let pkg = temp.path().join("custom_marker");
        std::fs::create_dir_all(pkg.join("src")).unwrap();
        std::fs::write(
            pkg.join("Archon.toml"),
            format!(
                "[package]\nname = \"custom_marker\"\nnamespace = \"custom_marker\"\nversion = \"0.1.0\"\n\n[lib]\n\n[dependencies]\ntestkit = {{ path = \"{}\" }}\n",
                testkit_root.display()
            ),
        )
        .unwrap();
        std::fs::write(pkg.join("src/.telos"), "expose .bad_fn\nexpose .bad_class\n").unwrap();
        std::fs::write(
            pkg.join("src/bad_fn.telos"),
            r#"from universe.attribute import Attribute, CallableTarget, RegistrationContext, RegistrationDerive
from testkit.registration import TestRegistrationKey, TestRegistrationMetadata

data customTestMarker()
impl Attribute for customTestMarker {}

impl<R, A, Out> RegistrationDerive<CallableTarget<R, A, Out>> for customTestMarker {
  register(
    _ target: CallableTarget<R, A, Out>,
    _ context: RegistrationContext<CallableTarget<R, A, Out>>,
  ) -> Unit {
    context.publish(TestRegistrationKey(), target, metadata: TestRegistrationMetadata())
  }
}

@customTestMarker
fn bad(_ x: Int) -> Int { x }
"#,
        )
        .unwrap();
        std::fs::write(
            pkg.join("src/bad_class.telos"),
            r#"from universe.attribute import Attribute, ClassTarget, RegistrationContext, RegistrationDerive
from testkit.registration import TestRegistrationKey, TestRegistrationMetadata

data customClassMarker()
impl Attribute for customClassMarker {}

impl<R> RegistrationDerive<ClassTarget<R>> for customClassMarker {
  register(
    _ target: ClassTarget<R>,
    _ context: RegistrationContext<ClassTarget<R>>,
  ) -> Unit {
    context.publish(TestRegistrationKey(), target, metadata: TestRegistrationMetadata())
  }
}

@customClassMarker
class NotACallable {}
"#,
        )
        .unwrap();

        let err = build_full_package_telosc(&pkg, &universe, std::slice::from_ref(&testkit_built.bytes), &limits)
            .expect_err("custom attribute publishing TestRegistrationKey on invalid targets must fail semantically");
        let rendered = err.to_string();
        assert!(
            rendered.contains("must take no parameters") && rendered.contains("applies to callables, not a type declaration"),
            "unexpected semantic error: {rendered}"
        );
    }

    #[test]
    fn custom_attribute_publishing_test_registration_key_checks_published_return_type() {
        let limits = ValidationLimits::default();
        let universe_built = build_full_universe_telosc(canonical_universe_program().unwrap(), &limits).unwrap();
        let universe = load_universe_telosc_from_bytes(&universe_built.bytes, &limits).unwrap();

        let testkit_root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap().join("packages/testkit");
        let testkit_built = build_full_package_telosc(&testkit_root, &universe, &[], &limits).unwrap();

        let temp = tempfile::tempdir().unwrap();
        let accepted_pkg = temp.path().join("accepted_pkg");
        std::fs::create_dir_all(accepted_pkg.join("src")).unwrap();
        std::fs::write(
            accepted_pkg.join("Archon.toml"),
            format!(
                "[package]\nname = \"accepted_pkg\"\nnamespace = \"accepted_pkg\"\nversion = \"0.1.0\"\n\n[lib]\n\n[dependencies]\ntestkit = {{ path = \"{}\" }}\n",
                testkit_root.display()
            ),
        )
        .unwrap();
        std::fs::write(accepted_pkg.join("src/.telos"), "expose .checks\n").unwrap();
        std::fs::write(
            accepted_pkg.join("src/checks.telos"),
            r#"from universe.attribute import Attribute, CallableTarget, RegistrationContext, RegistrationDerive
from testkit.registration import TestRegistrationKey, TestRegistrationMetadata

data customTest()
impl Attribute for customTest {}

impl<R, A, Out> RegistrationDerive<CallableTarget<R, A, Out>> for customTest {
  register(
    _ target: CallableTarget<R, A, Out>,
    _ context: RegistrationContext<CallableTarget<R, A, Out>>,
  ) -> Unit {
    context.publish(TestRegistrationKey(), target, metadata: TestRegistrationMetadata())
  }
}

@customTest
fn accepted() -> Unit {
  ()
}
"#,
        )
        .unwrap();
        let built = build_full_package_telosc(&accepted_pkg, &universe, std::slice::from_ref(&testkit_built.bytes), &limits)
            .expect("Unit-returning custom test must be accepted");
        let catalog = TestCatalogSectionV2::read_from_artifact(&built.bytes, &limits)
            .unwrap()
            .expect("accepted callable must enter TEST_CATALOG_V2");
        assert!(catalog.registrations.iter().any(|entry| entry.selector.starts_with("accepted")));

        let rejected_pkg = temp.path().join("rejected_pkg");
        std::fs::create_dir_all(rejected_pkg.join("src")).unwrap();
        std::fs::write(
            rejected_pkg.join("Archon.toml"),
            format!(
                "[package]\nname = \"rejected_pkg\"\nnamespace = \"rejected_pkg\"\nversion = \"0.1.0\"\n\n[lib]\n\n[dependencies]\ntestkit = {{ path = \"{}\" }}\n",
                testkit_root.display()
            ),
        )
        .unwrap();
        std::fs::write(rejected_pkg.join("src/.telos"), "expose .checks\n").unwrap();
        std::fs::write(
            rejected_pkg.join("src/checks.telos"),
            r#"from universe.attribute import Attribute, CallableTarget, RegistrationContext, RegistrationDerive
from testkit.registration import TestRegistrationKey, TestRegistrationMetadata

data customTest()
impl Attribute for customTest {}

impl<R, A, Out> RegistrationDerive<CallableTarget<R, A, Out>> for customTest {
  register(
    _ target: CallableTarget<R, A, Out>,
    _ context: RegistrationContext<CallableTarget<R, A, Out>>,
  ) -> Unit {
    context.publish(TestRegistrationKey(), target, metadata: TestRegistrationMetadata())
  }
}

@customTest
fn rejected() -> Int {
  42
}
"#,
        )
        .unwrap();
        let err = build_full_package_telosc(&rejected_pkg, &universe, std::slice::from_ref(&testkit_built.bytes), &limits)
            .expect_err("Int-returning callable must be rejected");
        assert!(
            err.to_string().contains("must return `Unit`"),
            "expected non-Unit return diagnostic, got: {err}"
        );
    }

    #[test]
    fn property_policy_roundtrips_through_package_artifact_import() {
        let limits = ValidationLimits::default();
        let universe_built = build_full_universe_telosc(canonical_universe_program().unwrap(), &limits).unwrap();
        let universe = load_universe_telosc_from_bytes(&universe_built.bytes, &limits).unwrap();

        let workspace_root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap();
        let testkit_root = workspace_root.join("packages/testkit");
        let hypothesis_root = workspace_root.join("packages/hypothesis");
        let testkit_built = build_full_package_telosc(&testkit_root, &universe, &[], &limits).unwrap();
        let hypothesis_built = build_full_package_telosc(&hypothesis_root, &universe, std::slice::from_ref(&testkit_built.bytes), &limits).unwrap();

        let temp = tempfile::tempdir().unwrap();
        let pkg = temp.path().join("prop_pkg");
        std::fs::create_dir_all(pkg.join("src")).unwrap();
        std::fs::write(
            pkg.join("Archon.toml"),
            format!(
                "[package]\nname = \"prop_pkg\"\nnamespace = \"prop_pkg\"\nversion = \"0.1.0\"\n\n[lib]\n\n[dependencies]\nhypothesis = {{ path = \"{}\" }}\ntestkit = {{ path = \"{}\" }}\n",
                hypothesis_root.display(),
                testkit_root.display()
            ),
        )
        .unwrap();
        std::fs::write(pkg.join("src/.telos"), "expose .props\n").unwrap();
        std::fs::write(
            pkg.join("src/props.telos"),
            r#"from hypothesis import example, property, propertyOptions
from hypothesis.core.settings import Settings

@property
@propertyOptions(Settings(maxExamples: 25, maxDiscards: 10, maxAttempts: 50, maxShrinkEvaluations: 100, maxAcceptedShrinks: 12))
@example(42)
fn propCheck(_ value: Int) -> Unit {
  ()
}
"#,
        )
        .unwrap();
        let built = build_full_package_telosc(&pkg, &universe, &[testkit_built.bytes.clone(), hypothesis_built.bytes.clone()], &limits).unwrap();
        let loaded = crate::modules::load_package_telosc_from_bytes(&built.bytes, &universe, &[testkit_built.bytes, hypothesis_built.bytes], &limits).unwrap();
        let entry = loaded
            .testing_registrations()
            .entries
            .iter()
            .find(|entry| entry.callable.selector.encode().starts_with("propCheck"))
            .expect("imported snapshot must preserve property registration");
        assert_eq!(entry.kind, telos_semantic::testing_attribute::TestRegistrationKind::Property);
        assert_eq!(
            entry.property_policy.settings,
            Some(telos_semantic::testing_attribute::PropertySettingsPolicy {
                max_examples: 25,
                max_discards: 10,
                max_attempts: 50,
                max_shrink_evaluations: 100,
                max_accepted_shrinks: 12,
            })
        );
        assert_eq!(entry.property_policy.explicit_examples.len(), 1);
    }

    #[test]
    fn spoof_testkit_package_cannot_register_compiler_test_catalog() {
        let limits = ValidationLimits::default();
        let universe_built = build_full_universe_telosc(canonical_universe_program().unwrap(), &limits).unwrap();
        let universe = load_universe_telosc_from_bytes(&universe_built.bytes, &limits).unwrap();

        let temp = tempfile::tempdir().unwrap();
        let spoof_testkit = temp.path().join("testkit");
        std::fs::create_dir_all(spoof_testkit.join("src")).unwrap();
        std::fs::write(
            spoof_testkit.join("Archon.toml"),
            "[package]\nname = \"testkit\"\nnamespace = \"testkit\"\nversion = \"0.1.0\"\n\n[lib]\n",
        )
        .unwrap();
        std::fs::write(spoof_testkit.join("src/.telos"), "expose .registration\n").unwrap();
        std::fs::write(
            spoof_testkit.join("src/registration.telos"),
            r#"from universe.attribute import Attribute, CallableTarget, RegistrationContext, RegistrationDerive

export data TestRegistrationKey()
export data TestRegistrationMetadata()
export data test()
impl Attribute for test {}

impl<R, A, Out> RegistrationDerive<CallableTarget<R, A, Out>> for test {
  register(
    _ target: CallableTarget<R, A, Out>,
    _ context: RegistrationContext<CallableTarget<R, A, Out>>,
  ) -> Unit {
    context.publish(TestRegistrationKey(), target, metadata: TestRegistrationMetadata())
  }
}

@test
fn fakeTest() -> Unit { () }
"#,
        )
        .unwrap();
        let built = build_full_package_telosc(&spoof_testkit, &universe, &[], &limits).expect("spoof package compiles as an ordinary package");
        let catalog = TestCatalogSectionV2::read_from_artifact(&built.bytes, &limits).unwrap();
        assert!(
            catalog.is_none(),
            "spoof package named testkit must not receive compiler testing registration authority"
        );

        // Source-free artifact admission path (REG-01): admitting the spoof
        // testkit artifact as a dependency must never escalate it to canonical
        // testing-framework authority for a downstream consumer.
        let consumer = temp.path().join("spoof_consumer");
        std::fs::create_dir_all(consumer.join("src")).unwrap();
        std::fs::write(
            consumer.join("Archon.toml"),
            format!(
                "[package]\nname = \"spoof_consumer\"\nnamespace = \"spoof_consumer\"\nversion = \"0.1.0\"\n\n[lib]\n\n[dependencies]\ntestkit = {{ path = \"{}\" }}\n",
                spoof_testkit.display()
            ),
        )
        .unwrap();
        std::fs::write(consumer.join("src/.telos"), "expose .suite\n").unwrap();
        std::fs::write(
            consumer.join("src/suite.telos"),
            "from testkit.registration import test\n\n@test\nfn fakeConsumerTest() -> Unit { () }\n",
        )
        .unwrap();
        let consumer_built = build_full_package_telosc(&consumer, &universe, std::slice::from_ref(&built.bytes), &limits)
            .expect("consumer over spoof testkit compiles as an ordinary package");
        let consumer_catalog = TestCatalogSectionV2::read_from_artifact(&consumer_built.bytes, &limits).unwrap();
        assert!(
            consumer_catalog.is_none(),
            "admitted spoof testkit artifact must not grant testing registration authority to downstream consumers"
        );
        let consumer_loaded = crate::modules::load_package_telosc_from_bytes(&consumer_built.bytes, &universe, &[built.bytes], &limits)
            .expect("admit consumer over spoof artifact");
        assert!(
            consumer_loaded.testing_registrations().entries.is_empty(),
            "source-free imported consumer must contain zero testing registrations from spoof testkit"
        );
    }

    #[test]
    fn custom_test_attribute_enforces_unit_return_contract_end_to_end() {
        let limits = ValidationLimits::default();
        let universe_built = build_full_universe_telosc(canonical_universe_program().unwrap(), &limits).unwrap();
        let universe = load_universe_telosc_from_bytes(&universe_built.bytes, &limits).unwrap();

        let testkit_root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap().join("packages/testkit");
        let testkit_built = build_full_package_telosc(&testkit_root, &universe, &[], &limits).unwrap();

        let build_with = |body: &str| {
            let temp = tempfile::tempdir().unwrap();
            let pkg = temp.path().join("custom_reg");
            std::fs::create_dir_all(pkg.join("src")).unwrap();
            std::fs::write(
                pkg.join("Archon.toml"),
                format!(
                    "[package]\nname = \"custom_reg\"\nnamespace = \"custom_reg\"\nversion = \"0.1.0\"\n\n[lib]\n\n[dependencies]\ntestkit = {{ path = \"{}\" }}\n",
                    testkit_root.display()
                ),
            )
            .unwrap();
            std::fs::write(pkg.join("src/.telos"), "expose .checks\n").unwrap();
            std::fs::write(
                pkg.join("src/checks.telos"),
                format!(
                    r#"from universe.attribute import Attribute, CallableTarget, RegistrationContext, RegistrationDerive
from testkit.registration import TestRegistrationKey, TestRegistrationMetadata

data customTest()
impl Attribute for customTest {{}}

impl<R, A, Out> RegistrationDerive<CallableTarget<R, A, Out>> for customTest {{
  register(
    _ target: CallableTarget<R, A, Out>,
    _ context: RegistrationContext<CallableTarget<R, A, Out>>,
  ) -> Unit {{
    context.publish(TestRegistrationKey(), target, metadata: TestRegistrationMetadata())
  }}
}}

{body}
"#
                ),
            )
            .unwrap();
            build_full_package_telosc(&pkg, &universe, std::slice::from_ref(&testkit_built.bytes), &limits)
        };

        // Explicit Unit succeeds and registers cleanly.
        let ok = build_with("@customTest\nfn accepted() -> Unit { () }\n").expect("explicit Unit custom test should compile");
        let catalog = TestCatalogSectionV2::read_from_artifact(&ok.bytes, &limits)
            .unwrap()
            .expect("accepted custom test must emit TEST_CATALOG_V2");
        assert_eq!(catalog.registrations.len(), 1);
        assert_eq!(catalog.registrations[0].selector, "accepted()");

        // Inferred Unit is accepted under exactly the same published-result
        // contract; inferred Int does not become a test registration.
        let inferred = build_with("@customTest\nfn inferredUnit() { () }\n").expect("inferred Unit custom test should compile");
        let inferred_catalog = TestCatalogSectionV2::read_from_artifact(&inferred.bytes, &limits)
            .unwrap()
            .expect("inferred Unit must emit TEST_CATALOG_V2");
        assert_eq!(inferred_catalog.registrations.len(), 1);
        assert_eq!(inferred_catalog.registrations[0].selector, "inferredUnit()");
        assert!(build_with("@customTest\nfn inferredInt() { 42 }\n").is_err());

        // Explicit Int is rejected.
        assert!(
            build_with("@customTest\nfn badInt() -> Int { 42 }\n").is_err(),
            "custom test returning Int must be rejected"
        );

        // Explicit Dynamic is rejected.
        assert!(
            build_with("@customTest\nfn badDynamic() -> Dynamic { () }\n").is_err(),
            "custom test returning Dynamic must be rejected"
        );

        // Invalid annotated Unit body fails compilation.
        assert!(
            build_with("@customTest\nfn badBody() -> Unit { 42 }\n").is_err(),
            "custom test with invalid Unit body must fail compilation"
        );
    }
}
