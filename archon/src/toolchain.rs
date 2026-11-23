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
use telos_compiler_artifact::container::TeloscContainerView;
use telos_compiler_artifact::limits::ValidationLimits;
use telos_core::modules::canonical_artifact::{LoadedUniverseArtifact, load_universe_telosc};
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
        let definition_path = directory.join(TOOLCHAIN_FILE);
        let text = std::fs::read_to_string(&definition_path).map_err(|error| ToolchainError::Unreadable {
            path: definition_path.clone(),
            error: error.to_string(),
        })?;
        let raw: RawToolchain = toml::from_str(&text).map_err(|error| ToolchainError::Invalid(error.message().to_owned()))?;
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
        let bytes = std::fs::read(&universe_path).map_err(|error| universe_error(error.to_string()))?;
        let digest = TeloscContainerView::parse(&bytes, &limits)
            .map_err(|error| universe_error(error.to_string()))?
            .header()
            .artifact_digest;
        let universe = load_universe_telosc(&universe_path, &limits).map_err(|error| universe_error(error.to_string()))?;
        let docsite = raw.docsite.map(|path| if path.is_absolute() { path } else { directory.join(path) });
        Ok(Self {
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
            limits,
            docsite,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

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
