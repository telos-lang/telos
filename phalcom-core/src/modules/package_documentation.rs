//! Optional, source-free loading of retained package documentation (`DOCS003.C4`).
//!
//! The `PRESENTATION` section is presentation-only (`TLD-I1`): the compiler,
//! the package loaders, and the runtime never read it. This module is the one
//! reader, and it reads only when the caller asks for documentation
//! (`TLD-I6`). It needs no package source (`TLD-I8`).

use phalcom_compiler_artifact::container::TeloscContainerView;
use phalcom_compiler_artifact::error::{ArtifactError, ValidationError};
use phalcom_compiler_artifact::header::TeloscCapabilities as HeaderCapabilities;
use phalcom_compiler_artifact::limits::ValidationLimits;
use phalcom_compiler_artifact::presentation::PresentationSectionV1;
use phalcom_compiler_artifact::section::SectionKind;
use phalcom_modules::{ProjectUniverse, ResolvedProjectId};
use phalcom_semantic::artifact::documentation::documentation_index_from_records;
use phalcom_semantic::documentation::DocumentationIndex;
use phalcom_semantic::metadata::stable_identity::artifact_scope::ArtifactIdentityScope;
use phalcom_type_meta::allocation::AllocationBudget;
use phalcom_type_meta::identity::StableProjectRef;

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
    Ok(Some(PresentationSectionV1::decode_with_allocation_budget(payload, limits, &mut budget)?))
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
