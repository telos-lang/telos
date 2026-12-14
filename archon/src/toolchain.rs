//! The installed toolchain a build resolves under.
//!
//! A toolchain is a directory holding `toolchain.toml` and its Universe
//! artifact. It is always selected explicitly (`--toolchain` or
//! `ARCHON_TOOLCHAIN`); nothing searches `target/`, `/tmp`, the working
//! directory, or a cache for a Universe, and a missing Universe is an error,
//! never a trigger to rebuild one.

use serde::Deserialize;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use telos_compiler_artifact::limits::ValidationLimits;
use telos_core::modules::canonical_artifact::{LoadedUniverseArtifact, load_universe_telosc_with_input};
use telos_core::toolchain::{ResolvedToolchainAuthority, ResolvedUniverseArtifact};
use thiserror::Error;

/// File naming a toolchain's identity and Universe.
pub const TOOLCHAIN_FILE: &str = "toolchain.toml";

/// Why a toolchain could not be selected or loaded.
#[derive(Debug, Error)]
pub enum ToolchainError {
    /// No toolchain was selected.
    #[error("no toolchain selected: pass `--toolchain <dir>` or set ARCHON_TOOLCHAIN")]
    NotSelected,
    /// The selected directory has no readable definition.
    #[error("cannot read {path}: {error}")]
    Unreadable {
        /// The file that could not be read.
        path: PathBuf,
        /// Underlying failure.
        error: String,
    },
    /// The definition is malformed.
    #[error("invalid {TOOLCHAIN_FILE}: {0}")]
    Invalid(String),
    /// The Universe artifact is corrupt or not loadable by this compiler.
    #[error("universe artifact {path}: {error}")]
    Universe {
        /// The Universe artifact path.
        path: PathBuf,
        /// Validation failure.
        error: String,
    },
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RawToolchain {
    id: String,
    compatibility: String,
    universe: PathBuf,
    /// Prepared documentation renderer supplied by this toolchain.
    docsite: Option<PathBuf>,
    /// Exact artifact digests distributed by the trusted toolchain owner.
    #[serde(default, rename = "testing-framework-artifacts")]
    testing_framework_artifacts: RawTestingFrameworkArtifacts,
}

#[derive(Default, Deserialize)]
#[serde(deny_unknown_fields)]
struct RawTestingFrameworkArtifacts {
    #[serde(default)]
    testkit: Vec<String>,
    #[serde(default)]
    hypothesis: Vec<String>,
}

fn parse_framework_digest(text: &str) -> Result<telos_compiler_artifact::digest::ArtifactDigest, ToolchainError> {
    if text.len() != 64 || !text.bytes().all(|byte| byte.is_ascii_hexdigit()) {
        return Err(ToolchainError::Invalid(
            "testing-framework-artifacts entries must be 64 hexadecimal digits".into(),
        ));
    }
    let mut bytes = [0u8; 32];
    for (index, byte) in bytes.iter_mut().enumerate() {
        *byte = u8::from_str_radix(&text[index * 2..index * 2 + 2], 16)
            .map_err(|_| ToolchainError::Invalid("malformed testing framework artifact digest".into()))?;
    }
    Ok(telos_compiler_artifact::digest::ArtifactDigest::from_bytes(bytes))
}

/// A selected toolchain with its Universe loaded and authenticated.
pub struct Toolchain {
    /// Toolchain directory on disk.
    pub directory: PathBuf,
    /// Toolchain authority as handed to the compiler.
    pub authority: ResolvedToolchainAuthority,
    /// Exact Universe authority as handed to the compiler.
    pub universe_authority: ResolvedUniverseArtifact,
    /// The loaded Universe artifact.
    pub universe: Arc<LoadedUniverseArtifact>,
    pub(crate) decodes: telos_core::toolchain::ArtifactDecodeTransaction,
    /// Limits every artifact is validated under.
    pub limits: ValidationLimits,
    /// Optional prepared `telos-docs` renderer, resolved from the selected toolchain.
    pub docsite: Option<PathBuf>,
}

impl Toolchain {
    /// Resolves the `archon` binary path used for `@isolate(Subprocess)` execution.
    pub fn archon_executable(&self) -> Result<PathBuf, String> {
        let name = if cfg!(windows) { "archon.exe" } else { "archon" };
        let bundled = self.directory.join("bin").join(name);
        if bundled.is_file() {
            return Ok(bundled);
        }
        if let Ok(current) = std::env::current_exe()
            && current.file_stem().and_then(|stem| stem.to_str()) == Some("archon")
        {
            return Ok(current);
        }
        Err("subprocess test isolation requires an `archon` executable path".to_string())
    }
    /// Resolves the toolchain directory from the explicit flag, else the environment.
    ///
    /// # Errors
    ///
    /// Fails with [`ToolchainError::NotSelected`] when neither names one.
    pub fn select(explicit: Option<&Path>, environment: Option<PathBuf>) -> Result<PathBuf, ToolchainError> {
        explicit.map(Path::to_path_buf).or(environment).ok_or(ToolchainError::NotSelected)
    }

    /// Loads the toolchain in `directory`, authenticating its Universe by digest.
    ///
    /// # Errors
    ///
    /// Fails when the definition or Universe is unreadable, malformed, or invalid.
    pub fn load(directory: &Path) -> Result<Self, ToolchainError> {
        crate::archon_perf_span_result!(telos_observability::PerfPhase::ArchonToolchainLoad, || Self::load_inner(directory)
            .map(|(toolchain, _, _)| toolchain),)
    }

    pub(crate) fn load_inner(directory: &Path) -> Result<(Self, String, Vec<u8>), ToolchainError> {
        let definition_path = directory.join(TOOLCHAIN_FILE);
        let (raw, definition): (RawToolchain, String) = crate::archon_perf_span_result!(telos_observability::PerfPhase::ArchonToolchainDefinition, || {
            let text = std::fs::read_to_string(&definition_path).map_err(|error| ToolchainError::Unreadable {
                path: definition_path.clone(),
                error: error.to_string(),
            })?;
            toml::from_str(&text)
                .map(|raw| (raw, text))
                .map_err(|error| ToolchainError::Invalid(error.message().to_owned()))
        },)?;
        if raw.id.is_empty() || raw.compatibility.is_empty() {
            return Err(ToolchainError::Invalid("`id` and `compatibility` must not be empty".into()));
        }
        let universe_path = if raw.universe.is_absolute() {
            raw.universe
        } else {
            directory.join(raw.universe)
        };
        let limits = ValidationLimits::default();
        let universe_error = |error: String| ToolchainError::Universe {
            path: universe_path.clone(),
            error,
        };
        let (universe, input) = crate::archon_perf_span_result!(telos_observability::PerfPhase::ArchonUniverseLoad, || load_universe_telosc_with_input(
            &universe_path,
            &limits
        )
        .map_err(|error| universe_error(error.to_string())),)?;
        // Use the authenticated header of the very artifact we loaded. Reading
        // and parsing the path again is redundant and can race replacement.
        let digest = universe.artifact_digest();
        for (kind, digests) in [
            (telos_modules::TestingFrameworkPackage::Testkit, raw.testing_framework_artifacts.testkit),
            (telos_modules::TestingFrameworkPackage::Hypothesis, raw.testing_framework_artifacts.hypothesis),
        ] {
            for digest in digests {
                universe.pin_testing_framework_artifact(kind, parse_framework_digest(&digest)?);
            }
        }
        // Local compiler receipts live under the explicitly selected, trusted
        // toolchain, not a dependency-controlled project or build directory.
        // Loading a toolchain is read-only; a canonical framework build may
        // create a receipt, and subprocesses can subsequently read it.
        let receipt_root = directory
            .canonicalize()
            .map_err(|error| ToolchainError::Invalid(error.to_string()))?
            .join(".telos")
            .join("testing-framework-receipts-v1");
        universe
            .configure_testing_framework_receipts(&receipt_root)
            .map_err(|error| ToolchainError::Invalid(error.into()))?;
        let docsite = raw.docsite.map(|path| if path.is_absolute() { path } else { directory.join(path) });
        Ok((
            Self {
                directory: directory.to_path_buf(),
                authority: ResolvedToolchainAuthority {
                    id: raw.id,
                    compatibility: raw.compatibility.clone(),
                },
                universe_authority: ResolvedUniverseArtifact {
                    path: universe_path,
                    digest,
                    compatibility: raw.compatibility,
                },
                universe,
                decodes: Default::default(),
                limits,
                docsite,
            },
            definition,
            input,
        ))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn framework_pins_require_exact_container_digest() {
        let hex = "ab".repeat(32);
        assert_eq!(parse_framework_digest(&hex).unwrap().as_bytes(), &[0xab; 32]);
        assert!(parse_framework_digest("abcd").is_err());
        assert!(parse_framework_digest(&"g".repeat(64)).is_err());
    }

    #[test]
    fn selection_is_explicit_and_never_searched() {
        assert!(matches!(Toolchain::select(None, None), Err(ToolchainError::NotSelected)));
        assert_eq!(
            Toolchain::select(Some(Path::new("/a")), Some(PathBuf::from("/b"))).unwrap(),
            PathBuf::from("/a"),
            "the flag beats the environment"
        );
        assert_eq!(Toolchain::select(None, Some(PathBuf::from("/b"))).unwrap(), PathBuf::from("/b"));
    }

    #[test]
    fn a_missing_or_malformed_toolchain_fails_without_bootstrapping() {
        let temp = tempfile::tempdir().expect("tempdir");
        assert!(matches!(Toolchain::load(temp.path()), Err(ToolchainError::Unreadable { .. })));
        std::fs::write(
            temp.path().join(TOOLCHAIN_FILE),
            "id = \"t\"\ncompatibility = \"c\"\nuniverse = \"absent.telosc\"\n",
        )
        .expect("definition");
        assert!(
            matches!(Toolchain::load(temp.path()), Err(ToolchainError::Universe { .. })),
            "a missing Universe is an error, not a rebuild"
        );
        std::fs::write(temp.path().join(TOOLCHAIN_FILE), "id = \"t\"\nextra = 1\n").expect("definition");
        assert!(matches!(Toolchain::load(temp.path()), Err(ToolchainError::Invalid(_))));
        std::fs::write(temp.path().join("bad.telosc"), b"not an artifact").expect("bad universe");
        std::fs::write(
            temp.path().join(TOOLCHAIN_FILE),
            "id = \"t\"\ncompatibility = \"c\"\nuniverse = \"bad.telosc\"\n",
        )
        .expect("definition");
        assert!(matches!(Toolchain::load(temp.path()), Err(ToolchainError::Universe { .. })));
    }
}
