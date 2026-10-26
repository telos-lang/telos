//! Locating the `Archon.toml` a command operates on.

use std::path::{Path, PathBuf};
use thiserror::Error;

/// File name of a package manifest.
pub const MANIFEST_NAME: &str = phalcom_modules::manifest::MANIFEST_FILE_NAME;

/// Why no manifest could be located.
#[derive(Debug, Error, PartialEq, Eq)]
pub enum DiscoveryError {
    /// `--manifest-path` names something that is not a manifest file.
    #[error("manifest path {0} is not a file")]
    ExplicitPathMissing(PathBuf),
    /// No ancestor directory holds an `Archon.toml`.
    #[error("no {MANIFEST_NAME} found in {0} or any parent directory")]
    NotFound(PathBuf),
}

/// The nearest `Archon.toml` at or above `start`, if any.
pub fn discover(start: &Path) -> Option<PathBuf> {
    start
        .ancestors()
        .map(|directory| directory.join(MANIFEST_NAME))
        .find(|candidate| candidate.is_file())
}

/// Resolves the manifest for a command.
///
/// An explicit path is authoritative: it is never replaced by an ancestor's
/// manifest, and a missing file is an error rather than a prompt to search.
///
/// # Errors
///
/// Fails when the explicit path is not a file, or discovery finds nothing.
pub fn locate(explicit: Option<&Path>, current_dir: &Path) -> Result<PathBuf, DiscoveryError> {
    match explicit {
        Some(path) if path.is_file() => Ok(path.to_path_buf()),
        Some(path) => Err(DiscoveryError::ExplicitPathMissing(path.to_path_buf())),
        None => discover(current_dir).ok_or_else(|| DiscoveryError::NotFound(current_dir.to_path_buf())),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn discovers_the_nearest_ancestor_manifest() {
        let temp = tempfile::tempdir().expect("tempdir");
        let outer = temp.path().to_path_buf();
        let inner = outer.join("member");
        let deep = inner.join("src/deep");
        std::fs::create_dir_all(&deep).expect("dirs");
        std::fs::write(outer.join(MANIFEST_NAME), "").expect("outer");
        assert_eq!(discover(&deep), Some(outer.join(MANIFEST_NAME)));
        std::fs::write(inner.join(MANIFEST_NAME), "").expect("inner");
        assert_eq!(discover(&deep), Some(inner.join(MANIFEST_NAME)), "nearest wins");
    }

    #[test]
    fn an_explicit_path_is_never_overridden_by_discovery() {
        let temp = tempfile::tempdir().expect("tempdir");
        let here = temp.path().join("here");
        let elsewhere = temp.path().join("elsewhere");
        std::fs::create_dir_all(&here).expect("here");
        std::fs::create_dir_all(&elsewhere).expect("elsewhere");
        std::fs::write(here.join(MANIFEST_NAME), "").expect("here manifest");
        std::fs::write(elsewhere.join(MANIFEST_NAME), "").expect("elsewhere manifest");
        assert_eq!(locate(Some(&elsewhere.join(MANIFEST_NAME)), &here), Ok(elsewhere.join(MANIFEST_NAME)));
        let missing = here.join("nope").join(MANIFEST_NAME);
        assert_eq!(
            locate(Some(&missing), &here),
            Err(DiscoveryError::ExplicitPathMissing(missing)),
            "a bad explicit path does not fall back to discovery"
        );
        assert!(matches!(locate(None, temp.path().join("none").as_path()), Err(DiscoveryError::NotFound(_))));
    }
}
