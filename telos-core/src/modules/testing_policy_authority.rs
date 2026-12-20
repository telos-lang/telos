//! Core-owned authenticated module-test policy authority (TelosDoc A1–A2).
//!
//! `telos_modules::testing_header` performs source-only lexical decoding.
//! This module binds a recovered request to an exact source identity,
//! revision, header digest, and admitted testing framework authority before
//! compilation or verification consumes it.

use crate::compiler::attributes::CompileMode;
use telos_compiler_artifact::digest::ArtifactDigest;
use telos_modules::identity::{ModuleId, SourceId};
use telos_modules::session::SourceRevision;
use telos_modules::testing_header::{
    RecoveredModuleTestPolicyRequest, RequestedMode, RequestedPhase, RequestedRegistration,
};

/// Authenticated module-test policy admitted for verification.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct AuthenticatedModuleTestPolicy {
    pub(crate) module: ModuleId,
    pub(crate) source: SourceId,
    pub(crate) revision: SourceRevision,
    pub(crate) source_digest: ArtifactDigest,
    pub(crate) header_digest: ArtifactDigest,
    pub(crate) registration: RequestedRegistration,
    pub(crate) compile_mode: CompileMode,
    pub(crate) phase: RequestedPhase,
}

#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
pub(crate) enum PolicyAuthorityError {
    #[error("recovered test header does not match current module/source/revision/text")]
    StaleOrMismatchedSource,
    #[error("recovered test header digest mismatch")]
    DigestMismatch,
    #[error("testkit framework authority is required for module-test policy")]
    MissingFrameworkAuthority,
    #[error("testing policy feature `{0}` is not yet admitted in A1")]
    UnsupportedPolicyFeature(&'static str),
}

/// Authenticates a recovered header request against the exact live source
/// identity and framework admission state.
pub(crate) fn authenticate_module_test_policy(
    recovered: &RecoveredModuleTestPolicyRequest,
    module: &ModuleId,
    source: &SourceId,
    revision: SourceRevision,
    text: &str,
    framework_admitted: bool,
) -> Result<AuthenticatedModuleTestPolicy, PolicyAuthorityError> {
    if !recovered.matches_source(module, source, revision, text) {
        return Err(PolicyAuthorityError::StaleOrMismatchedSource);
    }
    let expected_source_digest = ArtifactDigest::digest_domain("telos.testing.header-source.v1", text.as_bytes());
    if recovered.identity().digest() != expected_source_digest {
        return Err(PolicyAuthorityError::DigestMismatch);
    }
    let prefix = text
        .get(..recovered.header().body_start)
        .ok_or(PolicyAuthorityError::DigestMismatch)?;
    let expected_header_digest = ArtifactDigest::digest_domain("telos.testing.header-prefix.v1", prefix.as_bytes());
    if recovered.header_digest() != expected_header_digest {
        return Err(PolicyAuthorityError::DigestMismatch);
    }
    if !framework_admitted {
        return Err(PolicyAuthorityError::MissingFrameworkAuthority);
    }

    let req = recovered.request();
    if req.retain_contract_metadata.is_some() {
        return Err(PolicyAuthorityError::UnsupportedPolicyFeature("retain_contract_metadata"));
    }
    if req.forbid_warnings.is_some() {
        return Err(PolicyAuthorityError::UnsupportedPolicyFeature("forbid_warnings"));
    }
    if !req.allow_errors.is_empty() {
        return Err(PolicyAuthorityError::UnsupportedPolicyFeature("allow_errors"));
    }
    if req.timeout_nanoseconds.is_some() {
        return Err(PolicyAuthorityError::UnsupportedPolicyFeature("timeout"));
    }
    if req.isolation.is_some() {
        return Err(PolicyAuthorityError::UnsupportedPolicyFeature("isolate"));
    }
    if req.skip_reason.is_some() {
        return Err(PolicyAuthorityError::UnsupportedPolicyFeature("skip"));
    }

    let phase = match req.phase.unwrap_or(RequestedPhase::Auto) {
        phase @ (RequestedPhase::Auto | RequestedPhase::Check) => phase,
        RequestedPhase::Parse => return Err(PolicyAuthorityError::UnsupportedPolicyFeature("phase.parse")),
        RequestedPhase::Compile => return Err(PolicyAuthorityError::UnsupportedPolicyFeature("phase.compile")),
        RequestedPhase::Run => return Err(PolicyAuthorityError::UnsupportedPolicyFeature("phase.run")),
    };

    let compile_mode = match req.mode.unwrap_or(RequestedMode::Debug) {
        RequestedMode::Debug => CompileMode::Debug,
        RequestedMode::Release => CompileMode::Release,
        RequestedMode::Unchecked => CompileMode::Unchecked,
    };

    Ok(AuthenticatedModuleTestPolicy {
        module: module.clone(),
        source: source.clone(),
        revision,
        source_digest: recovered.identity().digest(),
        header_digest: recovered.header_digest(),
        registration: req.registration,
        compile_mode,
        phase,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Arc;
    use telos_modules::ModulePath;

    #[test]
    fn authenticates_module_test_and_phase_check_and_rejects_stale_or_unadmitted() {
        let module = ModuleId::resolved(telos_modules::ResolvedProjectId::ephemeral(1), ModulePath::root());
        let source = SourceId(Box::from("test.telos"));
        let rev = SourceRevision(1);
        let text: Arc<str> = Arc::from("@!test\n@!phase.check\nclass MyNone is None {}\n");
        let recovered = RecoveredModuleTestPolicyRequest::recover(module.clone(), source.clone(), rev, Arc::clone(&text))
            .expect("valid header");

        let auth = authenticate_module_test_policy(&recovered, &module, &source, rev, &text, true)
            .expect("authenticated policy");
        assert_eq!(auth.registration, RequestedRegistration::ModuleTest);
        assert_eq!(auth.phase, RequestedPhase::Check);
        assert_eq!(auth.compile_mode, CompileMode::Debug);

        assert_eq!(
            authenticate_module_test_policy(&recovered, &module, &source, SourceRevision(2), &text, true),
            Err(PolicyAuthorityError::StaleOrMismatchedSource)
        );
        assert_eq!(
            authenticate_module_test_policy(&recovered, &module, &source, rev, &text, false),
            Err(PolicyAuthorityError::MissingFrameworkAuthority)
        );

        let unsupported_text: Arc<str> = Arc::from("@!test\n@!phase.run\nfn main() -> Unit = ()\n");
        let unsupported_rec =
            RecoveredModuleTestPolicyRequest::recover(module.clone(), source.clone(), rev, Arc::clone(&unsupported_text)).unwrap();
        assert_eq!(
            authenticate_module_test_policy(&unsupported_rec, &module, &source, rev, &unsupported_text, true),
            Err(PolicyAuthorityError::UnsupportedPolicyFeature("phase.run"))
        );
    }
}
