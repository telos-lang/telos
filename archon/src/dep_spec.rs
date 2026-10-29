//! Typed dependency specification parsing, classification, and path normalization.

use phalcom_modules::identity::ModuleComponent;
use phalcom_modules::manifest::PackageName;
use std::path::{Path, PathBuf};
use thiserror::Error;

/// Target section of `Archon.toml`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DependencySection {
    Production,  // [dependencies]
    Development, // [dev-dependencies] (--dev)
}

impl DependencySection {
    pub fn table_name(self) -> &'static str {
        match self {
            Self::Production => "dependencies",
            Self::Development => "dev-dependencies",
        }
    }
}

/// A parsed written dependency alias.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RawDependencyKey {
    pub spelling: Box<str>,
    pub component: ModuleComponent,
}

/// Where the requested dependency is sourced from.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DependencySourceRequest {
    /// Local filesystem path.
    Path { raw_path: PathBuf },
    /// Registry package and optional requirement.
    Registry {
        package: PackageName,
        requirement: Option<semver::VersionReq>,
    },
    /// Git dependency (rejected with helpful diagnostic in v1).
    UnsupportedGit { raw: String },
}

/// A fully typed request to add a dependency.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DependencyRequest {
    pub alias_override: Option<RawDependencyKey>,
    pub section: DependencySection,
    pub source: DependencySourceRequest,
}

/// Errors parsing dependency specifications.
#[derive(Debug, Error)]
pub enum DepSpecError {
    #[error("`{0}` is not a valid package name: {1}")]
    InvalidPackageName(String, String),

    #[error("`{0}` is not a valid dependency alias: {1}")]
    InvalidAlias(String, String),

    #[error("`{0}` is not a valid version requirement: {1}")]
    InvalidVersionReq(String, String),

    #[error("wildcard `*` version requirements are not permitted in Archon manifests")]
    WildcardVersionDisallowed,

    #[error("git dependencies are not supported in Archon v1; clone the repository locally and use `archon add <path>`")]
    UnsupportedGit(String),

    #[error("package cannot depend on itself")]
    SelfDependency,

    #[error("dependency path `{}` does not exist", .0.display())]
    PathNotFound(PathBuf),

    #[error("dependency path `{}` is not a package directory (missing `Archon.toml`)", .0.display())]
    PathNotPackage(PathBuf),

    #[error("dependency package at `{}` has no `[lib]` target to import", .0.display())]
    NoLibraryTarget(PathBuf),
}

impl DepSpecError {
    pub fn code(&self) -> &'static str {
        match self {
            Self::InvalidPackageName(..) => "ARCHON-MANIFEST-INVALID-NAME",
            Self::InvalidAlias(..) => "ARCHON-MANIFEST-INVALID-NAME",
            Self::InvalidVersionReq(..) => "ARCHON-DEP-INVALID-SPEC",
            Self::WildcardVersionDisallowed => "ARCHON-MANIFEST-WILDCARD-VERSION",
            Self::UnsupportedGit(_) => "ARCHON-DEP-GIT-UNSUPPORTED",
            Self::SelfDependency => "ARCHON-DEP-SELF",
            Self::PathNotFound(_) => "ARCHON-DEP-PATH-NOT-FOUND",
            Self::PathNotPackage(_) => "ARCHON-DEP-PATH-NOT-PACKAGE",
            Self::NoLibraryTarget(_) => "ARCHON-DEP-NO-LIBRARY",
        }
    }
}

impl DependencyRequest {
    /// Parses CLI flags and positional argument into a `DependencyRequest`.
    pub fn parse(spec_arg: Option<&str>, path_flag: Option<&Path>, rename_flag: Option<&str>, dev: bool) -> Result<Self, DepSpecError> {
        let section = if dev { DependencySection::Development } else { DependencySection::Production };

        let alias_override = if let Some(rename) = rename_flag {
            let component = ModuleComponent::from_physical(rename).map_err(|e| DepSpecError::InvalidAlias(rename.to_string(), e.to_string()))?;
            Some(RawDependencyKey {
                spelling: rename.into(),
                component,
            })
        } else if let (Some(_), Some(alias)) = (path_flag, spec_arg) {
            let component = ModuleComponent::from_physical(alias).map_err(|e| DepSpecError::InvalidAlias(alias.to_string(), e.to_string()))?;
            Some(RawDependencyKey {
                spelling: alias.into(),
                component,
            })
        } else {
            None
        };

        if let Some(path) = path_flag {
            return Ok(Self {
                alias_override,
                section,
                source: DependencySourceRequest::Path { raw_path: path.to_path_buf() },
            });
        }

        let spec = spec_arg.ok_or_else(|| DepSpecError::InvalidPackageName("".into(), "expected dependency specification or --path".into()))?;

        // 1. Git detection
        if spec.starts_with("https://") || spec.starts_with("http://") || spec.starts_with("git@") || spec.starts_with("ssh://") || spec.ends_with(".git") {
            return Ok(Self {
                alias_override,
                section,
                source: DependencySourceRequest::UnsupportedGit { raw: spec.to_string() },
            });
        }

        // 2. Local path detection
        if spec.contains('/') || spec.contains('\\') || spec.starts_with('.') || spec.starts_with('~') {
            return Ok(Self {
                alias_override,
                section,
                source: DependencySourceRequest::Path { raw_path: PathBuf::from(spec) },
            });
        }

        // 3. Registry specification (`name` or `name@requirement`)
        let (pkg_str, req_str) = match spec.split_once('@') {
            Some((pkg, req)) => (pkg, Some(req)),
            None => (spec, None),
        };

        let package = PackageName::parse(pkg_str).map_err(|e| DepSpecError::InvalidPackageName(pkg_str.to_string(), e.to_string()))?;

        let requirement = if let Some(req_raw) = req_str {
            if req_raw == "*" {
                return Err(DepSpecError::WildcardVersionDisallowed);
            }
            // Prepend ^ if bare version number like 1.4 or 1.4.0
            let normalized_req = if req_raw.chars().next().is_some_and(|c| c.is_ascii_digit()) {
                format!("^{req_raw}")
            } else {
                req_raw.to_string()
            };
            let parsed_req = semver::VersionReq::parse(&normalized_req).map_err(|e| DepSpecError::InvalidVersionReq(req_raw.to_string(), e.to_string()))?;
            Some(parsed_req)
        } else {
            None
        };

        Ok(Self {
            alias_override,
            section,
            source: DependencySourceRequest::Registry { package, requirement },
        })
    }
}

/// Computes the relative path from `from_dir` to `to_path` using forward slashes `/`.
pub fn normalize_relative_dep_path(from_dir: &Path, to_path: &Path) -> Result<String, DepSpecError> {
    let from_canon = from_dir.canonicalize().map_err(|_| DepSpecError::PathNotFound(from_dir.to_path_buf()))?;
    let to_canon = to_path.canonicalize().map_err(|_| DepSpecError::PathNotFound(to_path.to_path_buf()))?;

    if from_canon == to_canon {
        return Err(DepSpecError::SelfDependency);
    }

    let from_comps: Vec<_> = from_canon.components().collect();
    let to_comps: Vec<_> = to_canon.components().collect();

    let mut common = 0;
    while common < from_comps.len() && common < to_comps.len() && from_comps[common] == to_comps[common] {
        common += 1;
    }

    let mut parts = Vec::new();
    for _ in common..from_comps.len() {
        parts.push("..".to_string());
    }
    for comp in &to_comps[common..] {
        parts.push(comp.as_os_str().to_string_lossy().to_string());
    }

    if parts.is_empty() { Ok(".".to_string()) } else { Ok(parts.join("/")) }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_bare_path_with_slashes() {
        let req = DependencyRequest::parse(Some("../geometry"), None, None, false).expect("parse");
        assert_eq!(
            req.source,
            DependencySourceRequest::Path {
                raw_path: PathBuf::from("../geometry")
            }
        );
        assert_eq!(req.section, DependencySection::Production);
    }

    #[test]
    fn parses_path_flag() {
        let req = DependencyRequest::parse(None, Some(Path::new("deps/foo")), None, true).expect("parse");
        assert_eq!(
            req.source,
            DependencySourceRequest::Path {
                raw_path: PathBuf::from("deps/foo")
            }
        );
        assert_eq!(req.section, DependencySection::Development);
    }

    #[test]
    fn parses_registry_name_and_version() {
        let req = DependencyRequest::parse(Some("collections@1.4.0"), None, None, false).expect("parse");
        match req.source {
            DependencySourceRequest::Registry { package, requirement } => {
                assert_eq!(package.as_str(), "collections");
                assert!(requirement.is_some());
                assert_eq!(requirement.unwrap().to_string(), "^1.4.0");
            }
            _ => panic!("expected registry"),
        }
    }

    #[test]
    fn rejects_wildcard_requirement() {
        let err = DependencyRequest::parse(Some("collections@*"), None, None, false).unwrap_err();
        assert!(matches!(err, DepSpecError::WildcardVersionDisallowed));
    }

    #[test]
    fn detects_unsupported_git() {
        let req = DependencyRequest::parse(Some("https://github.com/acme/geometry.git"), None, None, false).expect("parse");
        assert!(matches!(req.source, DependencySourceRequest::UnsupportedGit { .. }));
    }
}
