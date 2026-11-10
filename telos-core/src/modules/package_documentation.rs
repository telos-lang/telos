//! Optional, source-free loading of retained package documentation (`DOCS003.C4`).
//!
//! The `PRESENTATION` section is presentation-only (`TLD-I1`): the compiler,
//! the package loaders, and the runtime never read it. This module is the one
//! reader, and it reads only when the caller asks for documentation
//! (`TLD-I6`). It needs no package source (`TLD-I8`).

use telos_compiler_artifact::container::TeloscContainerView;
use telos_compiler_artifact::error::{ArtifactError, ValidationError};
use telos_compiler_artifact::header::TeloscCapabilities as HeaderCapabilities;
use telos_compiler_artifact::limits::ValidationLimits;
use telos_compiler_artifact::module_world_v8::ModuleWorldV8;
use telos_compiler_artifact::presentation::PresentationSectionV1;
use telos_compiler_artifact::section::SectionKind;
use telos_compiler_artifact::BinaryReader;
use telos_modules::{ProjectUniverse, ResolvedProjectId};
use telos_semantic::artifact::documentation::documentation_index_from_records;
use telos_semantic::documentation::DocumentationIndex;
use telos_semantic::metadata::stable_identity::artifact_scope::ArtifactIdentityScope;
use telos_type_meta::allocation::AllocationBudget;
use telos_type_meta::identity::StableProjectRef;

use super::canonical_artifact::TeloscArtifactError;

/// Whether a reader wants an artifact's `PRESENTATION` section.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ArtifactPresentationPolicy {
    /// Do not read the section. Its payload is never decoded, even when present.
    Ignore,
    /// Decode retained documentation if the artifact carries any.
    Documentation,
}

/// Decodes the artifact's `PRESENTATION` section under `policy`.
///
/// Returns `Ok(None)` under [`ArtifactPresentationPolicy::Ignore`], and when
/// the artifact does not declare the `PRESENTATION` capability. The container
/// is authenticated (section and artifact digests) either way, but under
/// `Ignore` the presentation payload itself is not touched.
///
/// # Errors
///
/// Fails when the container is invalid, when the declared section is missing,
/// or when the payload is malformed or exceeds `limits`.
pub fn load_artifact_presentation(
    bytes: &[u8],
    policy: ArtifactPresentationPolicy,
    limits: &ValidationLimits,
) -> Result<Option<PresentationSectionV1>, TeloscArtifactError> {
    let container = TeloscContainerView::parse(bytes, limits)?;
    if policy == ArtifactPresentationPolicy::Ignore || !container.header().capabilities.contains(HeaderCapabilities::PRESENTATION) {
        return Ok(None);
    }
    let payload = container.require_section(SectionKind::Presentation).map_err(ArtifactError::from)?;
    let mut budget = AllocationBudget::new(usize::try_from(limits.max_total_allocation_bytes).unwrap_or(usize::MAX));
    let section = PresentationSectionV1::decode_with_allocation_budget(payload, limits, &mut budget)?;
    let module_payload = container.require_section(SectionKind::ModuleWorld).map_err(ArtifactError::from)?;
    let payload_schema = BinaryReader::new(module_payload).read_u32().map_err(ArtifactError::from)?;
    let directory_schema = container
        .directory()
        .iter()
        .find(|entry| entry.kind == SectionKind::ModuleWorld)
        .map(|entry| entry.schema_version)
        .ok_or_else(|| {
            ArtifactError::from(ValidationError::ReferentialIntegrity(
                "module-world section schema is missing".into(),
            ))
        })?;
    if payload_schema != directory_schema {
        let error = ValidationError::IncompatibleAbi {
            kind: "module_world_section_schema",
            found: payload_schema,
            expected: directory_schema,
        };
        return Err(ArtifactError::from(error).into());
    }
    let world = ModuleWorldV8::decode_any_with_allocation_budget(module_payload, limits, &mut budget)?
        .module_world
        .module_world;
    section.validate_project_admission(|project| {
        world.modules.iter().any(|module| &module.identity.project == project) || world.external_projects.contains(project)
    })?;
    Ok(Some(section))
}

/// Decodes retained documentation and resolves it to canonical owners.
///
/// `projects` and `publishing` supply the identity authority used to turn
/// stable project references back into project ids: `publishing` names the
/// artifact's own project and its published identity, and every other project
/// must be registered in `projects`. Source-site bindings, which never leave
/// the compiler, are not part of the result.
///
/// # Errors
///
/// Fails like [`load_artifact_presentation`], and when a retained owner cannot
/// be resolved or appears twice.
pub fn load_artifact_documentation_index(
    bytes: &[u8],
    policy: ArtifactPresentationPolicy,
    limits: &ValidationLimits,
    projects: &ProjectUniverse,
    publishing: Option<(ResolvedProjectId, StableProjectRef)>,
) -> Result<Option<DocumentationIndex>, TeloscArtifactError> {
    let Some(section) = load_artifact_presentation(bytes, policy, limits)? else {
        return Ok(None);
    };
    let _identity = ArtifactIdentityScope::enter(projects, publishing);
    documentation_index_from_records(&section.records)
        .map(Some)
        .map_err(|message| ArtifactError::from(ValidationError::ReferentialIntegrity(message)).into())
}

/// One documentation diagnostic reported for package source.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct PackageDocDiagnostic {
    /// Dot-separated module path within the package.
    pub module: String,
    /// Stable diagnostic code, for example `telosdoc.dangling`.
    pub code: String,
    /// Lower-case severity: `error`, `warning`, `info`, or `hint`.
    pub severity: String,
    /// Human-readable message.
    pub message: String,
    /// One-based source line.
    pub line: u32,
    /// One-based source column, in characters.
    pub column: u32,
}

/// Everything `telos doc` shows for a package built from source.
#[derive(Clone, Debug)]
pub struct PackageDocumentation {
    /// Documentation of every documented declaration, exported or not.
    pub section: PresentationSectionV1,
    /// Documentation diagnostics, ordered by module and source position.
    pub diagnostics: Vec<PackageDocDiagnostic>,
}

/// One-based `(line, column)` of byte offset `offset` in `text`.
pub(crate) fn line_column(text: &str, offset: usize) -> (u32, u32) {
    let offset = offset.min(text.len());
    let mut end = offset;
    while !text.is_char_boundary(end) {
        end -= 1;
    }
    let before = &text[..end];
    let line = before.bytes().filter(|byte| *byte == b'\n').count() + 1;
    let column = before.rsplit('\n').next().map_or(0, |tail| tail.chars().count()) + 1;
    (u32::try_from(line).unwrap_or(u32::MAX), u32::try_from(column).unwrap_or(u32::MAX))
}
