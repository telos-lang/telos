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

/// A located project and its context.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct DiscoveredProject {
    /// Root directory of the package (parent of `Archon.toml`).
    pub root_dir: PathBuf,
    /// Absolute or relative path to `Archon.toml`.
    pub manifest_path: PathBuf,
    /// Working directory from which the command was invoked.
    pub invoked_dir: PathBuf,
}

/// The nearest `Archon.toml` at or above `start`, if any.
pub fn discover(start: &Path) -> Option<PathBuf> {
    start
        .ancestors()
        .map(|directory| directory.join(MANIFEST_NAME))
        .find(|candidate| candidate.is_file())
}

/// Locates the project and its `Archon.toml` for a command.
///
/// An explicit path is authoritative: it is never replaced by an ancestor's
/// manifest, and a missing file is an error rather than a prompt to search.
///
/// # Errors
///
/// Fails when the explicit path is not a file, or discovery finds nothing.
pub fn locate_project(explicit: Option<&Path>, current_dir: &Path) -> Result<DiscoveredProject, DiscoveryError> {
    let manifest_path = match explicit {
        Some(path) => {
            let candidate = if path.is_relative() { current_dir.join(path) } else { path.to_path_buf() };
            if !candidate.is_file() {
                return Err(DiscoveryError::ExplicitPathMissing(path.to_path_buf()));
            }
            candidate
        }
        None => discover(current_dir).ok_or_else(|| DiscoveryError::NotFound(current_dir.to_path_buf()))?,
    };
    let root_dir = manifest_path.parent().unwrap_or(Path::new("")).to_path_buf();
    Ok(DiscoveredProject {
        root_dir,
        manifest_path,
        invoked_dir: current_dir.to_path_buf(),
    })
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
    locate_project(explicit, current_dir).map(|proj| proj.manifest_path)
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
