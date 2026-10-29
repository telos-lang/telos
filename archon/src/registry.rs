//! Package registry abstraction and local filesystem registry implementation.

use phalcom_modules::identity::ModuleComponent;
use phalcom_modules::manifest::PackageName;
use std::fs;
use std::path::{Path, PathBuf};
use thiserror::Error;

/// A queried release entry from a package registry index.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RegistryEntry {
    pub name: String,
    pub version: semver::Version,
    pub namespace: String,
    pub dependencies: Vec<RegistryDep>,
    pub checksum: String,
    pub yanked: bool,
}

/// A declared dependency requirement in a published registry entry.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RegistryDep {
    pub name: String,
    pub requirement: semver::VersionReq,
}

/// A materialized package ready for compilation.
#[derive(Debug, Clone)]
pub struct MaterializedPackage {
    pub name: String,
    pub version: semver::Version,
    pub path: PathBuf,
}

/// Trait implemented by package registries.
pub trait RegistrySource {
    fn registry_id(&self) -> &str;
    fn query_package(&self, name: &PackageName) -> Result<Vec<RegistryEntry>, RegistryError>;
    fn materialize(&self, entry: &RegistryEntry, cache_root: &Path) -> Result<MaterializedPackage, RegistryError>;
    fn all_package_names(&self) -> Result<Vec<PackageName>, RegistryError>;
}

/// Errors occurring during registry operations.
#[derive(Debug, Error)]
pub enum RegistryError {
    #[error("registry at `{path}` is invalid: {message}")]
    InvalidRegistry { path: PathBuf, message: String },

    #[error("package `{0}` was not found in registry `{1}`")]
    PackageNotFound(String, String),

    #[error("no version matching `{0}` found for package `{1}` in registry `{2}`")]
    VersionNotFound(String, String, String),

    #[error("checksum mismatch for `{package}`: expected `{expected}`, found `{actual}`")]
    ChecksumMismatch { package: String, expected: String, actual: String },

    #[error("I/O error accessing registry: {0}")]
    Io(#[from] std::io::Error),
}

impl RegistryError {
    pub fn code(&self) -> &'static str {
        match self {
            Self::PackageNotFound(..) => "ARCHON-DEP-NOT-FOUND",
            Self::VersionNotFound(..) => "ARCHON-DEP-VERSION-NOT-FOUND",
            Self::ChecksumMismatch { .. } => "ARCHON-DEP-CHECKSUM-MISMATCH",
            _ => "ARCHON-REGISTRY-ERROR",
        }
    }
}

/// A local filesystem package registry conforming to `local-registry.md`.
#[derive(Debug, Clone)]
pub struct LocalRegistry {
    pub root: PathBuf,
    pub id: String,
}

impl LocalRegistry {
    pub fn new(root: PathBuf) -> Result<Self, RegistryError> {
        if !root.is_dir() {
            return Err(RegistryError::InvalidRegistry {
                path: root.clone(),
                message: "directory does not exist".into(),
            });
        }
        let id = "default".to_string();
        Ok(Self { root, id })
    }
}

impl RegistrySource for LocalRegistry {
    fn registry_id(&self) -> &str {
        &self.id
    }

    fn query_package(&self, name: &PackageName) -> Result<Vec<RegistryEntry>, RegistryError> {
        let index_dir = self.root.join("index");
        let pkg_ident = name.identity().as_str();

        // 1. Try index/<name>.json
        let json_index_file = index_dir.join(format!("{pkg_ident}.json"));
        if json_index_file.is_file() {
            let content = fs::read_to_string(&json_index_file)?;
            let mut entries = Vec::new();
            for line in content.lines() {
                let trimmed = line.trim();
                if trimmed.is_empty() {
                    continue;
                }
                if let Ok(val) = serde_json::from_str::<serde_json::Value>(trimmed) {
                    if let (Some(name_str), Some(vers_str)) = (val.get("name").and_then(|v| v.as_str()), val.get("vers").and_then(|v| v.as_str())) {
                        if let Ok(version) = semver::Version::parse(vers_str) {
                            let namespace = val.get("namespace").and_then(|v| v.as_str()).unwrap_or(pkg_ident).to_string();
                            let cksum = val.get("cksum").and_then(|v| v.as_str()).unwrap_or("").to_string();
                            let yanked = val.get("yanked").and_then(|v| v.as_bool()).unwrap_or(false);

                            let mut deps = Vec::new();
                            if let Some(dep_arr) = val.get("deps").and_then(|v| v.as_array()) {
                                for dep_val in dep_arr {
                                    if let (Some(d_name), Some(d_req)) =
                                        (dep_val.get("name").and_then(|v| v.as_str()), dep_val.get("req").and_then(|v| v.as_str()))
                                    {
                                        if let Ok(requirement) = semver::VersionReq::parse(d_req) {
                                            deps.push(RegistryDep {
                                                name: d_name.to_string(),
                                                requirement,
                                            });
                                        }
                                    }
                                }
                            }

                            entries.push(RegistryEntry {
                                name: name_str.to_string(),
                                version,
                                namespace,
                                dependencies: deps,
                                checksum: cksum,
                                yanked,
                            });
                        }
                    }
                }
            }
            if !entries.is_empty() {
                return Ok(entries);
            }
        }

        // 2. Try releases/<name>/ directory scan
        let releases_dir = self.root.join("releases").join(pkg_ident);
        if releases_dir.is_dir() {
            let mut entries = Vec::new();
            if let Ok(vers_dirs) = fs::read_dir(&releases_dir) {
                for vers_entry in vers_dirs.flatten() {
                    let vers_str = vers_entry.file_name().to_string_lossy().to_string();
                    if let Ok(version) = semver::Version::parse(&vers_str) {
                        entries.push(RegistryEntry {
                            name: name.spelling().to_string(),
                            version,
                            namespace: pkg_ident.to_string(),
                            dependencies: Vec::new(),
                            checksum: String::new(),
                            yanked: false,
                        });
                    }
                }
            }
            if !entries.is_empty() {
                return Ok(entries);
            }
        }

        Err(RegistryError::PackageNotFound(name.spelling().to_string(), self.id.clone()))
    }

    fn materialize(&self, entry: &RegistryEntry, cache_root: &Path) -> Result<MaterializedPackage, RegistryError> {
        let dest = cache_root
            .join("registry")
            .join("src")
            .join(&self.id)
            .join(format!("{}-{}", entry.name, entry.version));

        if dest.join(crate::discovery::MANIFEST_NAME).is_file() {
            return Ok(MaterializedPackage {
                name: entry.name.clone(),
                version: entry.version.clone(),
                path: dest,
            });
        }

        fs::create_dir_all(&dest)?;

        // Find release files in <root>/releases/<name>/<vers>/ or <root>/archives/
        let pkg_ident = ModuleComponent::from_physical(&entry.name)
            .map(|c| c.as_str().to_string())
            .unwrap_or_else(|_| entry.name.clone());
        let vers_str = entry.version.to_string();

        let candidates = [
            self.root.join("releases").join(&pkg_ident).join(&vers_str),
            self.root.join("releases").join(&entry.name).join(&vers_str),
            self.root.join("packages").join(&pkg_ident).join(&vers_str),
            self.root.join("packages").join(&entry.name).join(&vers_str),
        ];

        let mut copied = false;
        for cand in &candidates {
            if cand.is_dir() {
                // Check if cand has Archon.toml directly or in source/
                let source_dir = if cand.join(crate::discovery::MANIFEST_NAME).is_file() {
                    cand.clone()
                } else if cand.join("source").join(crate::discovery::MANIFEST_NAME).is_file() {
                    cand.join("source")
                } else {
                    cand.clone()
                };

                copy_dir_recursive(&source_dir, &dest)?;
                copied = true;
                break;
            }
        }

        if !copied {
            return Err(RegistryError::PackageNotFound(entry.name.clone(), self.id.clone()));
        }

        Ok(MaterializedPackage {
            name: entry.name.clone(),
            version: entry.version.clone(),
            path: dest,
        })
    }

    fn all_package_names(&self) -> Result<Vec<PackageName>, RegistryError> {
        let mut names = Vec::new();
        let index_dir = self.root.join("index");
        if let Ok(entries) = fs::read_dir(index_dir) {
            for entry in entries.flatten() {
                let file_name = entry.file_name().to_string_lossy().to_string();
                if let Some(stem) = file_name.strip_suffix(".json") {
                    if let Ok(name) = PackageName::parse(stem) {
                        names.push(name);
                    }
                }
            }
        }
        Ok(names)
    }
}

fn copy_dir_recursive(src: &Path, dst: &Path) -> std::io::Result<()> {
    fs::create_dir_all(dst)?;
    for entry in fs::read_dir(src)? {
        let entry = entry?;
        let ty = entry.file_type()?;
        let dest_child = dst.join(entry.file_name());
        if ty.is_dir() {
            copy_dir_recursive(&entry.path(), &dest_child)?;
        } else {
            fs::copy(entry.path(), dest_child)?;
        }
    }
    Ok(())
}
