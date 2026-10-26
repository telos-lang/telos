//! Freshness of the committed `artifacts/universe.telosc`.
//!
//! Every test process bootstraps Universe from that file, so it must be exactly
//! what this binary would build from source. The load-time check only compares
//! source digests and reader schema; this test also catches compiler changes
//! that alter the artifact bytes without touching Universe source.

use phalcom_compiler_artifact::TeloscContainerView;
use phalcom_compiler_artifact::limits::ValidationLimits;
use phalcom_core::modules::canonical_artifact::build_full_universe_telosc;
use phalcom_core::modules::canonical_universe::canonical_universe_program;
#[allow(deprecated)]
use phalcom_core::modules::universe_artifact_store::embedded_universe_source_digest;
use phalcom_core::modules::universe_artifact_store::{
    UNIVERSE_ARTIFACT_STRICT_ENV, configured_universe_artifact_path, regenerate_universe_artifact, universe_source_digest,
};

#[test]
fn committed_universe_artifact_is_current() {
    let path = configured_universe_artifact_path().expect("PHALCOM_UNIVERSE_ARTIFACT must point at the committed artifact (see .cargo/config.toml)");
    let limits = ValidationLimits::default();
    let program = canonical_universe_program().expect("canonical Universe program");
    let built = build_full_universe_telosc(program, &limits).expect("build Universe artifact from source");

    let header = TeloscContainerView::parse(&built.bytes, &limits)
        .expect("parse source-built artifact")
        .header()
        .clone();
    assert_eq!(
        header.source_digest,
        universe_source_digest(),
        "universe_source_digest must reproduce the digest a source build records, or every load is reported stale"
    );
    #[allow(deprecated)]
    let embedded = embedded_universe_source_digest();
    assert_eq!(
        universe_source_digest(),
        embedded,
        "deprecated embedded_universe_source_digest alias must agree with universe_source_digest"
    );

    let committed = std::fs::read(&path).unwrap_or_default();
    if committed == built.bytes {
        return;
    }
    let strict = std::env::var_os(UNIVERSE_ARTIFACT_STRICT_ENV).is_some_and(|value| !value.is_empty() && value != "0");
    if !strict {
        regenerate_universe_artifact(&path).expect("rewrite committed Universe artifact");
    }
    panic!(
        "{} differs from the artifact this binary builds from source ({} committed bytes, {} built bytes); {}",
        path.display(),
        committed.len(),
        built.bytes.len(),
        if strict {
            "regenerate and commit it"
        } else {
            "it has been regenerated in place: commit it"
        }
    );
}
