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

use crate::modules::canonical_artifact::{LoadedUniverseArtifact, build_full_universe_telosc, load_universe_telosc, write_full_universe_telosc};
use phalcom_compiler_artifact::digest::{ArtifactDigest, ArtifactHasher, DOMAIN_SOURCE};
use phalcom_compiler_artifact::limits::ValidationLimits;
use phalcom_modules::{ModuleComponent, ModuleId, ModulePath, UniverseSourceProvider};
use std::collections::BTreeMap;
use std::fs::{File, OpenOptions};
use std::path::{Path, PathBuf};
use std::sync::{Arc, OnceLock};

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

/// Rebuilds the canonical Universe artifact from embedded source and
/// atomically writes it to `path`, returning the written bytes.
///
/// # Errors
///
/// Returns a description of the failing canonical build, artifact build, or
/// write step.
pub fn regenerate_universe_artifact(path: &Path) -> Result<Vec<u8>, String> {
    let limits = ValidationLimits::default();
    let canonical = crate::modules::canonical_universe_program().map_err(|error| format!("canonical Universe build failed: {error}"))?;
    let built = build_full_universe_telosc(canonical, &limits).map_err(|error| format!("Universe artifact build failed: {error}"))?;
    if let Some(parent) = path.parent().filter(|parent| !parent.as_os_str().is_empty()) {
        std::fs::create_dir_all(parent).map_err(|error| format!("create {}: {error}", parent.display()))?;
    }
    write_full_universe_telosc(path, &built).map_err(|error| format!("write {}: {error}", path.display()))?;
    Ok(built.bytes)
}

fn strict_mode() -> bool {
    std::env::var_os(UNIVERSE_ARTIFACT_STRICT_ENV).is_some_and(|value| !value.is_empty() && value != "0")
}

fn regeneration_hint(path: &Path) -> String {
    format!(
        "regenerate it with `cargo run -p phalcom-core --bin phalcom -- artifact universe --output {}` and commit the result",
        path.display()
    )
}

/// Loads `path` and reports why it cannot serve this binary, if it cannot.
fn load_fresh(path: &Path, expected_source: ArtifactDigest) -> Result<Arc<LoadedUniverseArtifact>, String> {
    let artifact = load_universe_telosc(path, &ValidationLimits::default()).map_err(|error| format!("cannot load {}: {error}", path.display()))?;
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
    Ok(artifact)
}

fn resolve_configured_universe_artifact() -> Option<Arc<LoadedUniverseArtifact>> {
    let path = configured_universe_artifact_path()?;
    let expected_source = universe_source_digest();
    let stale = match load_fresh(&path, expected_source) {
        Ok(artifact) => return Some(artifact),
        Err(reason) => reason,
    };
    if strict_mode() {
        panic!(
            "{UNIVERSE_ARTIFACT_ENV} artifact is not usable: {stale}; {} ({UNIVERSE_ARTIFACT_STRICT_ENV} forbids regenerating it here)",
            regeneration_hint(&path)
        );
    }

    // Serialize regeneration across processes. Whoever wins the lock rebuilds;
    // everyone else re-checks after acquiring it and finds the fresh file.
    let lock_path = path.with_extension("telosc.lock");
    if let Some(parent) = lock_path.parent().filter(|parent| !parent.as_os_str().is_empty()) {
        let _ = std::fs::create_dir_all(parent);
    }
    let lock = OpenOptions::new()
        .create(true)
        .truncate(false)
        .write(true)
        .open(&lock_path)
        .unwrap_or_else(|error| panic!("cannot open Universe artifact lock {}: {error}", lock_path.display()));
    File::lock(&lock).unwrap_or_else(|error| panic!("cannot lock {}: {error}", lock_path.display()));
    if let Ok(artifact) = load_fresh(&path, expected_source) {
        return Some(artifact);
    }
    eprintln!("[phalcom] {stale}; rebuilding {} from Universe source", path.display());
    let bytes = regenerate_universe_artifact(&path).unwrap_or_else(|error| panic!("cannot regenerate {}: {error}", path.display()));
    drop(lock);
    let artifact = crate::modules::canonical_artifact::load_universe_telosc_from_bytes(&bytes, &ValidationLimits::default())
        .unwrap_or_else(|error| panic!("regenerated {} does not load: {error}", path.display()));
    Some(artifact)
}
