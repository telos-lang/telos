//! Disk-backed canonical Universe authority shared by every process.
//!
//! Building the canonical Universe program from embedded source (verify native
//! contracts, link, analyze, lower, run initializers) is the single most
//! expensive step of a full [`VM`](crate::vm::VM) bootstrap. The in-process
//! [`canonical_universe_program`](crate::modules::canonical_universe_program)
//! cache amortizes it only within one process, which a process-per-test runner
//! such as `cargo nextest` defeats.
//!
//! When [`UNIVERSE_ARTIFACT_ENV`] names a `universe.telosc` file, full VM
//! bootstrap and default-mode entry compilation load the Universe from that
//! file instead. The workspace's `.cargo/config.toml` points it at the
//! repository's committed `artifacts/universe.telosc`, so every test process
//! loads the same artifact from disk and none of them compiles Universe source.
//!
//! # Freshness
//!
//! A committed artifact is only reusable while it still describes the running
//! binary. Each process checks, once, that:
//!
//! - the container, every section, and the executable image validate under the
//!   running reader (schema/ABI drift fails here), and
//! - the artifact's recorded source digest equals the digest of the Universe
//!   source embedded in this binary ([`embedded_universe_source_digest`]).
//!
//! On a mismatch the artifact is rebuilt from source under an exclusive lock
//! file and atomically replaced, so concurrent test processes build it at most
//! once and the refreshed file shows up as a diff to commit. Setting
//! [`UNIVERSE_ARTIFACT_STRICT_ENV`] (as CI should) turns a stale or missing
//! artifact into a hard failure instead.
//!
//! Compiler changes that alter the artifact without touching Universe source
//! or the reader schema are not detectable from the header; the
//! `committed_universe_artifact_is_current` integration test rebuilds the
//! artifact from source and compares bytes to guard that case.

use crate::incremental::engine::{BuildError, BuildReport, BuildRequest, IncrementalBuilder};
use crate::incremental::state::PackageStateDir;
use crate::modules::canonical_artifact::{LoadedUniverseArtifact, build_full_universe_telosc, load_universe_telosc};
use phalcom_compiler_artifact::digest::{ArtifactDigest, ArtifactHasher, DOMAIN_SOURCE};
use phalcom_compiler_artifact::limits::ValidationLimits;
use phalcom_modules::{ModuleComponent, ModuleId, ModulePath, UniverseSourceProvider};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::{Arc, OnceLock};
use telos_producer_fingerprint::PRODUCER;

/// Environment variable naming the shared `universe.telosc` file.
///
/// Unset or empty means no disk authority: bootstrap and compilation use the
/// in-process source-built canonical program, exactly as before.
pub const UNIVERSE_ARTIFACT_ENV: &str = "PHALCOM_UNIVERSE_ARTIFACT";

/// Environment variable that forbids regenerating a stale or missing artifact.
///
/// Any non-empty value other than `0` makes freshness failures panic with a
/// regeneration hint instead of rebuilding the file.
pub const UNIVERSE_ARTIFACT_STRICT_ENV: &str = "PHALCOM_UNIVERSE_ARTIFACT_STRICT";

/// Environment variable naming the package-local `.telos` state directory for Universe.
pub const UNIVERSE_STATE_ENV: &str = "PHALCOM_UNIVERSE_STATE";

/// Returns the configured Universe `.telos` state directory.
///
/// Defaults to `packages/universe/.telos` when [`UNIVERSE_STATE_ENV`] is unset or empty.
pub fn configured_universe_state_path() -> PathBuf {
    std::env::var_os(UNIVERSE_STATE_ENV)
        .filter(|v| !v.is_empty())
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("packages/universe/.telos"))
}

/// Returns the configured Universe `.telos` state directory, if [`UNIVERSE_STATE_ENV`] is explicitly set.
pub fn configured_universe_state_dir() -> Option<PathBuf> {
    std::env::var_os(UNIVERSE_STATE_ENV).filter(|v| !v.is_empty()).map(PathBuf::from)
}

static CONFIGURED_UNIVERSE_ARTIFACT: OnceLock<Option<Arc<LoadedUniverseArtifact>>> = OnceLock::new();

/// Returns the process-shared disk Universe artifact, if one is configured.
///
/// The first call resolves [`UNIVERSE_ARTIFACT_ENV`], validates the file, and
/// regenerates it when stale (see the [module docs](self)). Later calls return
/// the same loaded artifact.
///
/// # Panics
///
/// Panics when the artifact is stale or unreadable and either strict mode is
/// enabled or regeneration itself fails. A configured-but-unusable authority is
/// never silently replaced by source bootstrap.
pub fn configured_universe_artifact() -> Option<&'static Arc<LoadedUniverseArtifact>> {
    CONFIGURED_UNIVERSE_ARTIFACT.get_or_init(resolve_configured_universe_artifact).as_ref()
}

/// Returns the configured artifact path, if [`UNIVERSE_ARTIFACT_ENV`] is set.
pub fn configured_universe_artifact_path() -> Option<PathBuf> {
    std::env::var_os(UNIVERSE_ARTIFACT_ENV).filter(|value| !value.is_empty()).map(PathBuf::from)
}

/// Digest of the canonical Universe source served by this binary's provider.
///
/// Matches the `source_digest` a source-built `universe.telosc` records in its
/// header: every Universe module with source text, in module-id order, hashed
/// as length-prefixed module id and source text under [`DOMAIN_SOURCE`].
pub fn universe_source_digest() -> ArtifactDigest {
    let provider = UniverseSourceProvider::new();
    let sources = provider
        .nodes()
        .iter()
        .filter_map(|node| {
            let path = ModulePath::from_components(
                node.path
                    .iter()
                    .map(|component| ModuleComponent::from_identifier(component).expect("canonical Universe component"))
                    .collect::<Vec<_>>(),
            );
            let module = ModuleId::universe(path);
            provider.source_text(&module).ok().map(|text| (module, text))
        })
        .collect::<BTreeMap<_, _>>();
    let mut hasher = ArtifactHasher::new_domain(DOMAIN_SOURCE);
    for (module, source) in &sources {
        let module = module.to_string();
        hasher.write_u64(module.len() as u64);
        hasher.write(module.as_bytes());
        hasher.write_u64(source.len() as u64);
        hasher.write(source.as_bytes());
    }
    hasher.finalize()
}

/// Deprecated alias for [`universe_source_digest`].
#[deprecated(note = "use universe_source_digest instead")]
pub fn embedded_universe_source_digest() -> ArtifactDigest {
    universe_source_digest()
}

/// Builds the Universe artifact using the incremental engine.
///
/// When `force_cold` is false, runs `ensure` semantics (disposition `Unchanged` if fresh).
pub fn build_universe_artifact(
    state_dir: &Path,
    output: &Path,
    force_cold: bool,
    explain: bool,
) -> Result<BuildReport, BuildError> {
    let universe_root = PathBuf::from(phalcom_modules::builtin::UNIVERSE_ROOT_PATH);
    let request = BuildRequest {
        package_root: &universe_root,
        package_name: "universe".to_string(),
        package_namespace: Some("universe".to_string()),
        package_version: "0.1.0".to_string(),
        profile: "debug".to_string(),
        state_dir,
        projection: Some(output),
        dependencies: &[],
        force_cold,
        producer_override: None,
    };
    let builder = IncrementalBuilder::new();
    let report = builder.build_with_compiler(&request, |_req, _staging| {
        let limits = ValidationLimits::default();
        let canonical = crate::modules::canonical_universe_program()
            .map_err(|error| format!("canonical Universe build failed: {error}"))?;
        let built = build_full_universe_telosc(canonical, &limits)
            .map_err(|error| format!("Universe artifact build failed: {error}"))?;
        Ok(built.bytes)
    })?;

    if explain {
        eprintln!("universe: {:?} (generation {})", report.disposition, report.generation);
    }

    Ok(report)
}

/// Ensures the Universe artifact is up to date at `output`, building only if stale.
pub fn ensure_universe_artifact(
    state_dir: &Path,
    output: &Path,
    explain: bool,
) -> Result<BuildReport, BuildError> {
    build_universe_artifact(state_dir, output, false, explain)
}

/// Rebuilds the canonical Universe artifact via the incremental engine and
/// atomically writes it to `path`, returning the written bytes.
///
/// # Errors
///
/// Returns a description of the failing canonical build, artifact build, or
/// write step.
pub fn regenerate_universe_artifact(path: &Path) -> Result<Vec<u8>, String> {
    let state_dir = configured_universe_state_path();
    let _report = build_universe_artifact(&state_dir, path, true, false)
        .map_err(|error| format!("cannot regenerate Universe artifact: {error}"))?;
    std::fs::read(path).map_err(|error| format!("cannot read regenerated {}: {error}", path.display()))
}

fn strict_mode() -> bool {
    std::env::var_os(UNIVERSE_ARTIFACT_STRICT_ENV).is_some_and(|value| !value.is_empty() && value != "0")
}

fn regeneration_hint(path: &Path, state_dir: &Path) -> String {
    format!(
        "refresh it with `telos universe ensure --state {} --output {}` and commit the result",
        state_dir.display(),
        path.display()
    )
}

/// Loads `path` and reports why it cannot serve this binary, if it cannot.
///
/// In addition to container validation and whole-package source digest comparison,
/// when `state_dir` contains a current generation manifest for this artifact, checks
/// that compiler producer fingerprints match the running binary.
pub fn load_fresh(
    path: &Path,
    expected_source: ArtifactDigest,
    state_dir: Option<&Path>,
) -> Result<Arc<LoadedUniverseArtifact>, String> {
    let artifact = load_universe_telosc(path, &ValidationLimits::default())
        .map_err(|error| format!("cannot load {}: {error}", path.display()))?;
    if !artifact.has_portable_executable() {
        return Err(format!("{} has no portable executable section", path.display()));
    }
    let recorded = artifact.header().source_digest;
    if recorded != expected_source {
        return Err(format!(
            "{} was built from different Universe source (artifact {recorded:?}, binary {expected_source:?})",
            path.display()
        ));
    }
    if let Some(state_path) = state_dir {
        if state_path.exists() {
            if let Ok(state) = PackageStateDir::open(state_path) {
                if let Some(current_id) = state.read_current("debug") {
                    if let Ok(manifest) = state.read_manifest(&current_id) {
                        if manifest.artifact_digest == artifact.artifact_digest() {
                            if manifest.producer_fingerprints != PRODUCER {
                                return Err(format!(
                                    "compiler producer fingerprints changed for {} (rebuild required)",
                                    path.display()
                                ));
                            }
                        } else {
                            return Err(format!(
                                "{} digest does not match current state generation artifact in {}",
                                path.display(),
                                state_path.display()
                            ));
                        }
                    }
                }
            }
        }
    }
    Ok(artifact)
}

/// Checks whether `path` is fresh according to Universe sources and state directory.
///
/// In strict mode, returns a formatted error containing the `telos universe ensure` hint.
pub fn check_universe_artifact_freshness(
    path: &Path,
    state_dir: Option<&Path>,
    strict: bool,
) -> Result<Arc<LoadedUniverseArtifact>, String> {
    let expected_source = universe_source_digest();
    let state_path = state_dir.map(PathBuf::from).unwrap_or_else(configured_universe_state_path);
    match load_fresh(path, expected_source, Some(&state_path)) {
        Ok(artifact) => Ok(artifact),
        Err(stale) => {
            if strict {
                Err(format!(
                    "{UNIVERSE_ARTIFACT_ENV} artifact is not usable: {stale}; {} ({UNIVERSE_ARTIFACT_STRICT_ENV} forbids regenerating it here)",
                    regeneration_hint(path, &state_path),
                ))
            } else {
                Err(stale)
            }
        }
    }
}

fn resolve_configured_universe_artifact() -> Option<Arc<LoadedUniverseArtifact>> {
    let path = configured_universe_artifact_path()?;
    let state_dir = configured_universe_state_path();
    let expected_source = universe_source_digest();
    let stale = match load_fresh(&path, expected_source, Some(&state_dir)) {
        Ok(artifact) => return Some(artifact),
        Err(reason) => reason,
    };
    if strict_mode() {
        panic!(
            "{UNIVERSE_ARTIFACT_ENV} artifact is not usable: {stale}; {} ({UNIVERSE_ARTIFACT_STRICT_ENV} forbids regenerating it here)",
            regeneration_hint(&path, &state_dir)
        );
    }

    eprintln!("[phalcom] {stale}; refreshing {} via incremental engine", path.display());
    ensure_universe_artifact(&state_dir, &path, false)
        .unwrap_or_else(|error| panic!("cannot refresh Universe artifact {}: {error}", path.display()));
    let artifact = load_universe_telosc(&path, &ValidationLimits::default())
        .unwrap_or_else(|error| panic!("regenerated {} does not load: {error}", path.display()));
    Some(artifact)
}
