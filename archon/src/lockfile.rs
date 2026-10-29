//! `Archon.lock`: deterministic lockfile representing the resolved package graph.
//!
//! Conforms to INV-R2, INV-L1, and the clean lockfile schema in Section 27.

use crate::graph::{ProjectGraph, ResolvedPackageSource};
use crate::tx::atomic_write;
use std::collections::{HashMap, HashSet};
use std::fs;
use std::path::{Path, PathBuf};
use thiserror::Error;

pub const LOCKFILE_NAME: &str = "Archon.lock";
pub const LOCKFILE_SCHEMA_VERSION: u32 = 1;

/// A parsed `Archon.lock` file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Lockfile {
    pub version: u32,
    pub root: LockedRoot,
    pub packages: Vec<LockedPackage>,
}

/// The root package declaration in `Archon.lock`.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct LockedRoot {
    pub name: String,
    pub namespace: String,
    pub version: String,
}

/// One resolved package pinned in `Archon.lock`.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct LockedPackage {
    pub name: String,
    pub namespace: String,
    pub version: String,
    pub source: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub checksum: Option<String>,
    #[serde(default, rename = "source-digest", skip_serializing_if = "Option::is_none")]
    pub source_digest: Option<String>,
    #[serde(default)]
    pub dependencies: Vec<String>,
}

impl LockedPackage {
    /// Returns the source digest / checksum representation.
    pub fn digest(&self) -> Option<&str> {
        self.source_digest.as_deref().or(self.checksum.as_deref())
    }
}

#[derive(serde::Deserialize)]
struct RawLockfile {
    version: u32,
    root: LockedRoot,
    #[serde(default, rename = "package")]
    packages: Vec<LockedPackage>,
}

#[derive(Debug, Error)]
pub enum LockfileError {
    #[error("failed to read lockfile `{path}`: {source}")]
    Io {
        path: PathBuf,
        #[source]
        source: std::io::Error,
    },

    #[error("unsupported lockfile schema version `{0}`; expected version {LOCKFILE_SCHEMA_VERSION}")]
    UnsupportedVersion(u32),

    #[error("invalid lockfile syntax: {0}")]
    Syntax(String),

    #[error("duplicate package identity `{0}` found in lockfile")]
    DuplicatePackage(String),

    #[error("lockfile is out of sync with manifest: {0}")]
    OutOfSync(String),
}

impl LockfileError {
    pub fn code(&self) -> &'static str {
        match self {
            Self::OutOfSync(_) => "ARCHON-LOCKFILE-OUTDATED",
            Self::DuplicatePackage(_) => "ARCHON-LOCKFILE-INVALID",
            _ => "ARCHON-LOCKFILE-INVALID",
        }
    }
}

/// Fast lookup index for locked packages built at resolver startup.
#[derive(Clone, Debug, Default)]
pub struct LockIndex<'a> {
    pub by_package: HashMap<String, &'a LockedPackage>,
}

impl<'a> LockIndex<'a> {
    /// Builds a lock index from an optional parsed lockfile.
    pub fn build(lockfile: Option<&'a Lockfile>) -> Result<Self, LockfileError> {
        let mut by_package = HashMap::new();
        if let Some(lock) = lockfile {
            for pkg in &lock.packages {
                if by_package.insert(pkg.name.clone(), pkg).is_some() {
                    return Err(LockfileError::DuplicatePackage(pkg.name.clone()));
                }
            }
        }
        Ok(Self { by_package })
    }

    /// Looks up a locked package by its package name.
    pub fn get(&self, package_name: &str) -> Option<&'a LockedPackage> {
        self.by_package.get(package_name).copied()
    }
}

impl Lockfile {
    /// Parses an `Archon.lock` string.
    pub fn parse(text: &str) -> Result<Self, LockfileError> {
        let raw: RawLockfile = toml::from_str(text).map_err(|e| LockfileError::Syntax(e.to_string()))?;
        if raw.version != LOCKFILE_SCHEMA_VERSION {
            return Err(LockfileError::UnsupportedVersion(raw.version));
        }
        Ok(Self {
            version: raw.version,
            root: raw.root,
            packages: raw.packages,
        })
    }

    /// Loads `Archon.lock` from the given package root directory, if present.
    pub fn load_from_dir(dir: &Path) -> Result<Option<Self>, LockfileError> {
        let path = dir.join(LOCKFILE_NAME);
        if !path.is_file() {
            return Ok(None);
        }
        let text = fs::read_to_string(&path).map_err(|e| LockfileError::Io { path: path.clone(), source: e })?;
        Self::parse(&text).map(Some)
    }

    /// Projects a candidate lockfile from a resolved project graph.
    ///
    /// If the project has no dependencies, returns `None`.
    pub fn candidate_from_graph(graph: &ProjectGraph) -> Result<Option<Self>, LockfileError> {
        if graph.nodes.is_empty() {
            return Ok(None);
        }

        let root_idx = graph.root();
        let root_node = &graph.nodes[root_idx];

        let mut locked_packages = Vec::new();
        for (idx, node) in graph.nodes.iter().enumerate() {
            if idx == root_idx {
                continue;
            }

            let source = match &node.source {
                ResolvedPackageSource::Workspace => continue,
                ResolvedPackageSource::Path { lock_source, .. } => format!("path+{lock_source}"),
                ResolvedPackageSource::Registry { registry, .. } => format!("registry+{registry}"),
            };

            let checksum = match &node.source {
                ResolvedPackageSource::Registry { source_digest, .. } => Some(source_digest.to_string()),
                _ => None,
            };

            let mut dependencies = Vec::new();
            for (alias, dep_pos) in &node.dependencies {
                let dep_node = &graph.nodes[*dep_pos];
                dependencies.push(format!("{} {}", dep_node.manifest.package.name, dep_node.manifest.package.version));
                let _ = alias;
            }
            dependencies.sort();

            locked_packages.push(LockedPackage {
                name: node.manifest.package.name.spelling().to_string(),
                namespace: node.manifest.package.namespace.to_string(),
                version: node.manifest.package.version.to_string(),
                source,
                checksum: checksum.clone(),
                source_digest: checksum,
                dependencies,
            });
        }

        if locked_packages.is_empty() && root_node.dependencies.is_empty() && root_node.dev_dependencies.is_empty() {
            return Ok(None);
        }

        locked_packages.sort_by(|a, b| a.name.cmp(&b.name).then(a.version.cmp(&b.version)));

        Ok(Some(Self {
            version: LOCKFILE_SCHEMA_VERSION,
            root: LockedRoot {
                name: root_node.manifest.package.name.spelling().to_string(),
                namespace: root_node.manifest.package.namespace.to_string(),
                version: root_node.manifest.package.version.to_string(),
            },
            packages: locked_packages,
        }))
    }

    /// Verifies exact adherence of a candidate resolved graph to this lockfile (`--locked` mode).
    ///
    /// Rejects any deviation in root identity, package set (missing or extra stale packages),
    /// version, source, checksum/digest, or dependencies.
    pub fn verify_exact_graph(&self, graph: &ProjectGraph) -> Result<(), LockfileError> {
        let candidate = Self::candidate_from_graph(graph)?
            .ok_or_else(|| LockfileError::OutOfSync("candidate graph has no dependencies, but lockfile is present".into()))?;

        if self.root.name != candidate.root.name {
            return Err(LockfileError::OutOfSync(format!(
                "root package name changed: expected `{}`, found `{}`",
                self.root.name, candidate.root.name
            )));
        }
        if self.root.namespace != candidate.root.namespace {
            return Err(LockfileError::OutOfSync(format!(
                "root namespace changed: expected `{}`, found `{}`",
                self.root.namespace, candidate.root.namespace
            )));
        }
        if self.root.version != candidate.root.version {
            return Err(LockfileError::OutOfSync(format!(
                "root version changed: expected `{}`, found `{}`",
                self.root.version, candidate.root.version
            )));
        }

        let existing_index = LockIndex::build(Some(self))?;
        let candidate_index = LockIndex::build(Some(&candidate))?;

        // Check for missing packages
        for (name, locked_pkg) in &existing_index.by_package {
            let Some(cand_pkg) = candidate_index.get(name) else {
                return Err(LockfileError::OutOfSync(format!("package `{name}` is locked but no longer reachable")));
            };
            if locked_pkg.version != cand_pkg.version {
                return Err(LockfileError::OutOfSync(format!(
                    "version mismatch for `{name}`: locked `{}`, candidate `{}`",
                    locked_pkg.version, cand_pkg.version
                )));
            }
            if locked_pkg.source != cand_pkg.source {
                return Err(LockfileError::OutOfSync(format!(
                    "source mismatch for `{name}`: locked `{}`, candidate `{}`",
                    locked_pkg.source, cand_pkg.source
                )));
            }
            if let (Some(l_dig), Some(c_dig)) = (locked_pkg.digest(), cand_pkg.digest()) {
                if l_dig != c_dig {
                    return Err(LockfileError::OutOfSync(format!(
                        "checksum mismatch for `{name}`: locked `{l_dig}`, candidate `{c_dig}`"
                    )));
                }
            }
            if locked_pkg.dependencies != cand_pkg.dependencies {
                return Err(LockfileError::OutOfSync(format!("dependency closure changed for `{name}`")));
            }
        }

        // Check for extra stale packages
        for name in candidate_index.by_package.keys() {
            if existing_index.get(name).is_none() {
                return Err(LockfileError::OutOfSync(format!("new package `{name}` is not in Archon.lock")));
            }
        }

        Ok(())
    }

    /// Renders the lockfile text deterministically.
    pub fn render(&self) -> String {
        self.serialize_deterministic()
    }

    /// Serializes the lockfile deterministically with sorted packages and header comments.
    pub fn serialize_deterministic(&self) -> String {
        let mut out = String::new();
        out.push_str("# This file is automatically @generated by Archon.\n");
        out.push_str("# It is not intended for manual editing.\n");
        out.push_str(&format!("version = {}\n\n", self.version));
        out.push_str("[root]\n");
        out.push_str(&format!("name = \"{}\"\n", self.root.name));
        out.push_str(&format!("namespace = \"{}\"\n", self.root.namespace));
        out.push_str(&format!("version = \"{}\"\n", self.root.version));

        let mut sorted_packages = self.packages.clone();
        sorted_packages.sort_by(|a, b| a.name.cmp(&b.name).then(a.version.cmp(&b.version)));

        for pkg in sorted_packages {
            out.push_str("\n[[package]]\n");
            out.push_str(&format!("name = \"{}\"\n", pkg.name));
            out.push_str(&format!("namespace = \"{}\"\n", pkg.namespace));
            out.push_str(&format!("version = \"{}\"\n", pkg.version));
            out.push_str(&format!("source = \"{}\"\n", pkg.source));
            if let Some(cksum) = pkg.digest() {
                out.push_str(&format!("checksum = \"{}\"\n", cksum));
            }
            if pkg.dependencies.is_empty() {
                out.push_str("dependencies = []\n");
            } else {
                out.push_str("dependencies = [\n");
                let mut deps = pkg.dependencies.clone();
                deps.sort();
                for dep in deps {
                    out.push_str(&format!("    \"{}\",\n", dep));
                }
                out.push_str("]\n");
            }
        }

        out
    }

    /// Returns deterministic bytes representation.
    pub fn deterministic_bytes(&self) -> Vec<u8> {
        self.serialize_deterministic().into_bytes()
    }

    /// Saves the lockfile atomically to `dir/Archon.lock`.
    pub fn save_to_dir(&self, dir: &Path) -> std::result::Result<(), std::io::Error> {
        let path = dir.join(LOCKFILE_NAME);
        let content = self.serialize_deterministic();
        atomic_write(&path, content.as_bytes())
    }

    /// Prunes packages that are no longer reachable from direct or transitive dependencies.
    pub fn prune_unreachable(&mut self, reachable_names: &HashSet<String>) {
        self.packages.retain(|pkg| reachable_names.contains(&pkg.name));
    }
}

/// Removes `dir/Archon.lock` if it exists.
pub fn remove_lockfile(dir: &Path) -> std::result::Result<(), std::io::Error> {
    let path = dir.join(LOCKFILE_NAME);
    if path.is_file() {
        fs::remove_file(path)?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_and_serializes_round_trip() {
        let lock_text = r#"# This file is automatically @generated by Archon.
# It is not intended for manual editing.
version = 1

[root]
name = "atlas"
namespace = "atlas"
version = "0.1.0"

[[package]]
name = "collections"
namespace = "collections"
version = "1.4.2"
source = "registry+local"
checksum = "blake3:e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855"
dependencies = []

[[package]]
name = "geometry"
namespace = "geometry"
version = "0.8.2"
source = "path+../geometry"
dependencies = [
    "collections 1.4.2",
]
"#;
        let lockfile = Lockfile::parse(lock_text).expect("valid lockfile");
        assert_eq!(lockfile.version, 1);
        assert_eq!(lockfile.root.name, "atlas");
        assert_eq!(lockfile.packages.len(), 2);

        let serialized = lockfile.serialize_deterministic();
        assert_eq!(serialized, lock_text);
    }

    #[test]
    fn rejects_unsupported_version() {
        let bad = "version = 2\n\n[root]\nname = \"a\"\nnamespace = \"a\"\nversion = \"0.1.0\"\n";
        let err = Lockfile::parse(bad).unwrap_err();
        assert!(matches!(err, LockfileError::UnsupportedVersion(2)));
    }
}
