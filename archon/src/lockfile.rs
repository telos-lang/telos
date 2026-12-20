//! `Archon.lock`: deterministic lockfile representing the resolved package graph.
//!
//! Conforms to INV-R2, INV-L1, and the clean lockfile schema in Section 22–27:
//! Supports both standalone schema v1 and multi-root workspace schema v2.

use crate::graph::{ProjectGraph, ResolvedPackageGraph, ResolvedPackageSource};
use crate::tx::atomic_write;
use crate::workspace::Workspace;
use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use telos_modules::manifest::{ManifestResolutionDigest, PackageName};
use thiserror::Error;

pub const LOCKFILE_NAME: &str = "Archon.lock";
pub const LOCKFILE_VERSION_V1: u32 = 1;
pub const LOCKFILE_VERSION_V2: u32 = 2;
pub const LOCKFILE_SCHEMA_VERSION: u32 = 1;

/// The workspace header table in `Archon.lock` v2.
#[derive(Clone, Debug, Eq, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct LockedWorkspaceHeader {
    #[serde(rename = "resolution-digest")]
    pub resolution_digest: String,
}

/// A pinned workspace member in `Archon.lock` v2.
#[derive(Clone, Debug, Eq, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct LockedMember {
    pub name: String,
    pub namespace: String,
    pub version: String,
    pub path: String,
    #[serde(rename = "resolution-digest")]
    pub resolution_digest: String,
}

/// A dependency reference pinned in `Archon.lock` v2.
#[derive(Clone, Debug, Eq, PartialEq, Ord, PartialOrd, serde::Serialize, serde::Deserialize)]
pub struct LockedDependencyRef {
    pub package: String,
    pub version: String,
}

/// Helper for deserializing legacy string dependency `"name 1.0.0"` or v2 structured table.
#[derive(Clone, Debug, Eq, PartialEq, Ord, PartialOrd, serde::Serialize, serde::Deserialize)]
#[serde(untagged)]
pub enum RawLockedDep {
    Structured(LockedDependencyRef),
    Legacy(String),
}

impl RawLockedDep {
    pub fn package_name(&self) -> &str {
        match self {
            Self::Structured(s) => &s.package,
            Self::Legacy(l) => l.split_whitespace().next().unwrap_or(""),
        }
    }

    pub fn version_str(&self) -> &str {
        match self {
            Self::Structured(s) => &s.version,
            Self::Legacy(l) => l.split_whitespace().nth(1).unwrap_or(""),
        }
    }

    pub fn to_structured(&self) -> LockedDependencyRef {
        LockedDependencyRef {
            package: self.package_name().to_string(),
            version: self.version_str().to_string(),
        }
    }
}

/// A parsed `Archon.lock` file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Lockfile {
    pub version: u32,
    pub workspace: Option<LockedWorkspaceHeader>,
    pub members: Vec<LockedMember>,
    pub root: Option<LockedRoot>,
    pub packages: Vec<LockedPackage>,
}

/// The root package declaration in `Archon.lock` v1.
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
    #[serde(default, rename = "resolution-digest", skip_serializing_if = "Option::is_none")]
    pub resolution_digest: Option<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub dependencies: Vec<RawLockedDep>,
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
    workspace: Option<LockedWorkspaceHeader>,
    #[serde(default, rename = "member")]
    members: Vec<LockedMember>,
    root: Option<LockedRoot>,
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

    #[error("unsupported lockfile schema version `{0}`; expected version 1 or 2")]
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

/// Fast lookup index for locked packages keyed by normalized `PackageName`.
#[derive(Clone, Debug, Default)]
pub struct LockIndex<'a> {
    pub by_coordinate: BTreeMap<(PackageName, semver::Version), &'a LockedPackage>,
    pub by_name: BTreeMap<PackageName, Vec<&'a LockedPackage>>,
}

impl<'a> LockIndex<'a> {
    /// Builds a lock index from an optional parsed lockfile.
    pub fn build(lockfile: Option<&'a Lockfile>) -> Result<Self, LockfileError> {
        let mut by_coordinate = BTreeMap::new();
        let mut by_name = BTreeMap::new();
        if let Some(lock) = lockfile {
            for pkg in &lock.packages {
                let pkg_name = PackageName::parse(&pkg.name).map_err(|_| LockfileError::Syntax(format!("invalid package name in lockfile: {}", pkg.name)))?;
                let version =
                    semver::Version::parse(&pkg.version).map_err(|_| LockfileError::Syntax(format!("invalid semver in lockfile: {}", pkg.version)))?;
                if by_coordinate.insert((pkg_name.clone(), version), pkg).is_some() {
                    return Err(LockfileError::DuplicatePackage(format!("{} {}", pkg.name, pkg.version)));
                }
                by_name.entry(pkg_name).or_insert_with(Vec::new).push(pkg);
            }
        }
        Ok(Self { by_coordinate, by_name })
    }

    /// Looks up a locked package by exact coordinate.
    pub fn get_exact(&self, name: &PackageName, version: &semver::Version) -> Option<&'a LockedPackage> {
        self.by_coordinate.get(&(name.clone(), version.clone())).copied()
    }

    /// Looks up a locked package by its normalized package name.
    pub fn get(&self, package_name: &PackageName) -> Option<&'a LockedPackage> {
        self.by_name.get(package_name).and_then(|v| v.first().copied())
    }
}

/// Determines the transaction commit action for `Archon.lock`.
pub fn lockfile_commit<'a>(existing: Option<&Lockfile>, candidate: Option<&'a Lockfile>, candidate_bytes: Option<&'a [u8]>) -> crate::tx::LockfileCommit<'a> {
    match (existing, candidate, candidate_bytes) {
        (None, None, _) => crate::tx::LockfileCommit::Unchanged,
        (Some(_), None, _) => crate::tx::LockfileCommit::Remove,
        (None, Some(_), Some(bytes)) => crate::tx::LockfileCommit::Modified(bytes),
        (Some(old), Some(new), Some(bytes)) => {
            if old == new {
                crate::tx::LockfileCommit::Unchanged
            } else {
                crate::tx::LockfileCommit::Modified(bytes)
            }
        }
        (_, Some(_), None) => crate::tx::LockfileCommit::Unchanged,
    }
}

impl Lockfile {
    /// Parses an `Archon.lock` string.
    pub fn parse(text: &str) -> Result<Self, LockfileError> {
        let raw: RawLockfile = toml::from_str(text).map_err(|e| LockfileError::Syntax(e.to_string()))?;
        if raw.version != LOCKFILE_VERSION_V1 && raw.version != LOCKFILE_VERSION_V2 {
            return Err(LockfileError::UnsupportedVersion(raw.version));
        }
        Ok(Self {
            version: raw.version,
            workspace: raw.workspace,
            members: raw.members,
            root: raw.root,
            packages: raw.packages,
        })
    }

    /// Loads `Archon.lock` from the given package or workspace root directory, if present.
    pub fn load_from_dir(dir: &Path) -> Result<Option<Self>, LockfileError> {
        let path = dir.join(LOCKFILE_NAME);
        if !path.is_file() {
            return Ok(None);
        }
        let text = fs::read_to_string(&path).map_err(|e| LockfileError::Io { path: path.clone(), source: e })?;
        Self::parse(&text).map(Some)
    }

    /// Projects a candidate lockfile from a resolved project graph (backwards compatibility).
    pub fn candidate_from_graph(graph: &ProjectGraph) -> Result<Option<Self>, LockfileError> {
        Self::candidate_from_resolved_graph(&graph.resolved)
    }

    /// Projects a candidate lockfile from a `ResolvedPackageGraph`.
    pub fn candidate_from_resolved_graph(graph: &ResolvedPackageGraph) -> Result<Option<Self>, LockfileError> {
        if graph.nodes.is_empty() {
            return Ok(None);
        }

        if let Some(standalone_id) = graph.standalone_root {
            // Standalone schema v1
            let root_node = graph.node(standalone_id);
            let mut locked_packages = Vec::new();

            for node in &graph.nodes {
                if node.id == standalone_id {
                    continue;
                }

                let source = match &node.source {
                    ResolvedPackageSource::StandaloneRoot { .. } | ResolvedPackageSource::WorkspaceMember { .. } => continue,
                    ResolvedPackageSource::Path { lock_source, .. } => format!("path+{lock_source}"),
                    ResolvedPackageSource::Registry { registry, .. } => format!("registry+{registry}"),
                };

                let checksum = match &node.source {
                    ResolvedPackageSource::Registry { source_digest, .. } => Some(source_digest.to_string()),
                    _ => None,
                };

                let res_digest = match &node.source {
                    ResolvedPackageSource::Path { resolution_digest, .. } => Some(resolution_digest.to_string()),
                    _ => None,
                };

                let mut dependencies = Vec::new();
                for edge in &node.edges {
                    if edge.kind == telos_modules::manifest::DependencyKind::Normal {
                        let target = graph.node(edge.target);
                        dependencies.push(RawLockedDep::Legacy(format!("{} {}", target.name.spelling(), target.version)));
                    }
                }
                dependencies.sort_by(|a, b| a.package_name().cmp(b.package_name()));

                locked_packages.push(LockedPackage {
                    name: node.name.spelling().to_string(),
                    namespace: node.namespace.to_string(),
                    version: node.version.to_string(),
                    source,
                    checksum: checksum.clone(),
                    source_digest: checksum,
                    resolution_digest: res_digest,
                    dependencies,
                });
            }

            if locked_packages.is_empty() && root_node.edges.is_empty() {
                return Ok(None);
            }

            locked_packages.sort_by(|a, b| a.name.cmp(&b.name).then(a.version.cmp(&b.version)));

            Ok(Some(Self {
                version: LOCKFILE_VERSION_V1,
                workspace: None,
                members: Vec::new(),
                root: Some(LockedRoot {
                    name: root_node.name.spelling().to_string(),
                    namespace: root_node.namespace.to_string(),
                    version: root_node.version.to_string(),
                }),
                packages: locked_packages,
            }))
        } else {
            // Workspace schema v2 candidate projected without workspace object
            Ok(None)
        }
    }

    /// Projects a candidate lockfile v2 for a workspace and its resolved graph.
    pub fn candidate_for_workspace(workspace: &Workspace, graph: &ResolvedPackageGraph) -> Result<Option<Self>, LockfileError> {
        let mut members = Vec::new();
        let mut member_digests = Vec::new();
        for m in workspace.members.iter() {
            let rel_path_str = m.relative_root.to_string_lossy().replace('\\', "/");
            member_digests.push((rel_path_str.clone(), m.resolution_digest.clone()));
            members.push(LockedMember {
                name: m.manifest.package.name.spelling().to_string(),
                namespace: m.manifest.package.namespace.to_string(),
                version: m.manifest.package.version.to_string(),
                path: rel_path_str,
                resolution_digest: m.resolution_digest.to_string(),
            });
        }
        members.sort_by(|a, b| a.name.cmp(&b.name).then(a.path.cmp(&b.path)));

        let mut external_paths = Vec::new();
        let mut locked_packages = Vec::new();

        for node in &graph.nodes {
            match &node.source {
                ResolvedPackageSource::WorkspaceMember { .. } | ResolvedPackageSource::StandaloneRoot { .. } => {
                    continue;
                }
                ResolvedPackageSource::Path {
                    lock_source,
                    resolution_digest,
                    ..
                } => {
                    external_paths.push((lock_source.clone(), resolution_digest.clone()));
                    let mut deps = Vec::new();
                    for edge in &node.edges {
                        if edge.kind == telos_modules::manifest::DependencyKind::Normal {
                            let target = graph.node(edge.target);
                            deps.push(RawLockedDep::Structured(LockedDependencyRef {
                                package: target.name.as_str().to_string(),
                                version: target.version.to_string(),
                            }));
                        }
                    }
                    deps.sort();

                    locked_packages.push(LockedPackage {
                        name: node.name.as_str().to_string(),
                        namespace: node.namespace.to_string(),
                        version: node.version.to_string(),
                        source: format!("path+{lock_source}"),
                        checksum: None,
                        source_digest: None,
                        resolution_digest: Some(resolution_digest.to_string()),
                        dependencies: deps,
                    });
                }
                ResolvedPackageSource::Registry {
                    registry,
                    version,
                    source_digest,
                } => {
                    let mut deps = Vec::new();
                    for edge in &node.edges {
                        if edge.kind == telos_modules::manifest::DependencyKind::Normal {
                            let target = graph.node(edge.target);
                            deps.push(RawLockedDep::Structured(LockedDependencyRef {
                                package: target.name.as_str().to_string(),
                                version: target.version.to_string(),
                            }));
                        }
                    }
                    deps.sort();

                    locked_packages.push(LockedPackage {
                        name: node.name.as_str().to_string(),
                        namespace: node.namespace.to_string(),
                        version: version.to_string(),
                        source: format!("registry+{registry}"),
                        checksum: Some(source_digest.to_string()),
                        source_digest: Some(source_digest.to_string()),
                        resolution_digest: None,
                        dependencies: deps,
                    });
                }
            }
        }

        locked_packages.sort_by(|a, b| a.name.cmp(&b.name).then(a.version.cmp(&b.version)));

        let ws_digest = ManifestResolutionDigest::for_workspace(
            member_digests.iter().map(|(p, d)| (p.as_str(), d)),
            external_paths.iter().map(|(p, d)| (p.as_str(), d)),
        );

        Ok(Some(Self {
            version: LOCKFILE_VERSION_V2,
            workspace: Some(LockedWorkspaceHeader {
                resolution_digest: ws_digest.to_string(),
            }),
            members,
            root: None,
            packages: locked_packages,
        }))
    }

    /// Verifies exact adherence of a candidate resolved graph to this lockfile in standalone mode.
    pub fn verify_exact_graph(&self, graph: &ResolvedPackageGraph) -> Result<(), LockfileError> {
        let candidate = Self::candidate_from_resolved_graph(graph)?
            .ok_or_else(|| LockfileError::OutOfSync("candidate graph has no dependencies, but lockfile is present".into()))?;

        if self.version != LOCKFILE_VERSION_V1 {
            return Err(LockfileError::OutOfSync(format!(
                "expected lockfile version 1 for standalone package, found version {}",
                self.version
            )));
        }

        let (Some(self_root), Some(cand_root)) = (&self.root, &candidate.root) else {
            return Err(LockfileError::OutOfSync("missing root package declaration in lockfile".into()));
        };

        if self_root.name != cand_root.name {
            return Err(LockfileError::OutOfSync(format!(
                "root package name changed: expected `{}`, found `{}`",
                self_root.name, cand_root.name
            )));
        }
        if self_root.namespace != cand_root.namespace {
            return Err(LockfileError::OutOfSync(format!(
                "root namespace changed: expected `{}`, found `{}`",
                self_root.namespace, cand_root.namespace
            )));
        }
        if self_root.version != cand_root.version {
            return Err(LockfileError::OutOfSync(format!(
                "root version changed: expected `{}`, found `{}`",
                self_root.version, cand_root.version
            )));
        }

        let existing_index = LockIndex::build(Some(self))?;
        let candidate_index = LockIndex::build(Some(&candidate))?;

        for (coord, locked_pkg) in &existing_index.by_coordinate {
            let cand_pkg = candidate_index
                .get_exact(&coord.0, &coord.1)
                .ok_or_else(|| LockfileError::OutOfSync(format!("package `{} {}` is locked but no longer reachable", coord.0, coord.1)))?;

            if locked_pkg.source != cand_pkg.source {
                return Err(LockfileError::OutOfSync(format!(
                    "source mismatch for `{}`: locked `{}`, candidate `{}`",
                    coord.0, locked_pkg.source, cand_pkg.source
                )));
            }
            if let (Some(l_dig), Some(c_dig)) = (locked_pkg.digest(), cand_pkg.digest()) {
                if l_dig != c_dig {
                    return Err(LockfileError::OutOfSync(format!(
                        "checksum mismatch for `{}`: locked `{l_dig}`, candidate `{c_dig}`",
                        coord.0
                    )));
                }
            }
        }

        for coord in candidate_index.by_coordinate.keys() {
            if existing_index.get_exact(&coord.0, &coord.1).is_none() {
                return Err(LockfileError::OutOfSync(format!("new package `{} {}` is not in Archon.lock", coord.0, coord.1)));
            }
        }

        Ok(())
    }

    /// Verifies exact adherence of a candidate resolved graph and workspace to this lockfile in workspace mode.
    pub fn verify_workspace_against_graph(&self, graph: &ResolvedPackageGraph, workspace: &Workspace) -> Result<(), LockfileError> {
        if self.version != LOCKFILE_VERSION_V2 {
            return Err(LockfileError::OutOfSync(format!(
                "expected workspace lockfile version 2, found version {}",
                self.version
            )));
        }

        let header = self
            .workspace
            .as_ref()
            .ok_or_else(|| LockfileError::OutOfSync("missing [workspace] header table in workspace lockfile".into()))?;

        let candidate = Self::candidate_for_workspace(workspace, graph)?
            .ok_or_else(|| LockfileError::OutOfSync("failed to compute candidate lockfile from workspace graph".into()))?;

        let cand_header = candidate.workspace.as_ref().unwrap();
        if header.resolution_digest != cand_header.resolution_digest {
            return Err(LockfileError::OutOfSync(format!(
                "workspace resolution digest mismatch: locked `{}`, candidate `{}`",
                header.resolution_digest, cand_header.resolution_digest
            )));
        }

        if self.members != candidate.members {
            return Err(LockfileError::OutOfSync("workspace member declarations changed".into()));
        }

        let existing_index = LockIndex::build(Some(self))?;
        let candidate_index = LockIndex::build(Some(&candidate))?;

        for (coord, locked_pkg) in &existing_index.by_coordinate {
            let cand_pkg = candidate_index
                .get_exact(&coord.0, &coord.1)
                .ok_or_else(|| LockfileError::OutOfSync(format!("package `{} {}` is locked but no longer reachable", coord.0, coord.1)))?;

            if locked_pkg.source != cand_pkg.source {
                return Err(LockfileError::OutOfSync(format!(
                    "source mismatch for `{}`: locked `{}`, candidate `{}`",
                    coord.0, locked_pkg.source, cand_pkg.source
                )));
            }
            if let (Some(l_dig), Some(c_dig)) = (locked_pkg.digest(), cand_pkg.digest()) {
                if l_dig != c_dig {
                    return Err(LockfileError::OutOfSync(format!(
                        "checksum mismatch for `{}`: locked `{l_dig}`, candidate `{c_dig}`",
                        coord.0
                    )));
                }
            }
        }

        for coord in candidate_index.by_coordinate.keys() {
            if existing_index.get_exact(&coord.0, &coord.1).is_none() {
                return Err(LockfileError::OutOfSync(format!("new package `{} {}` is not in Archon.lock", coord.0, coord.1)));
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

        if self.version == LOCKFILE_VERSION_V1 {
            if let Some(root) = &self.root {
                out.push_str("[root]\n");
                out.push_str(&format!("name = \"{}\"\n", root.name));
                out.push_str(&format!("namespace = \"{}\"\n", root.namespace));
                out.push_str(&format!("version = \"{}\"\n", root.version));
            }
        } else if self.version == LOCKFILE_VERSION_V2 {
            if let Some(ws) = &self.workspace {
                out.push_str("[workspace]\n");
                out.push_str(&format!("resolution-digest = \"{}\"\n", ws.resolution_digest));
            }

            for member in &self.members {
                out.push_str("\n[[member]]\n");
                out.push_str(&format!("name = \"{}\"\n", member.name));
                out.push_str(&format!("namespace = \"{}\"\n", member.namespace));
                out.push_str(&format!("version = \"{}\"\n", member.version));
                out.push_str(&format!("path = \"{}\"\n", member.path));
                out.push_str(&format!("resolution-digest = \"{}\"\n", member.resolution_digest));
            }
        }

        let mut sorted_packages = self.packages.clone();
        sorted_packages.sort_by(|a, b| a.name.cmp(&b.name).then(a.version.cmp(&b.version)));

        for pkg in sorted_packages {
            out.push_str("\n[[package]]\n");
            out.push_str(&format!("name = \"{}\"\n", pkg.name));
            out.push_str(&format!("namespace = \"{}\"\n", pkg.namespace));
            out.push_str(&format!("version = \"{}\"\n", pkg.version));
            out.push_str(&format!("source = \"{}\"\n", pkg.source));

            if let Some(digest) = pkg.digest() {
                if self.version == LOCKFILE_VERSION_V1 {
                    out.push_str(&format!("checksum = \"{digest}\"\n"));
                } else {
                    out.push_str(&format!("source-digest = \"{digest}\"\n"));
                }
            }
            if let Some(res_digest) = &pkg.resolution_digest {
                out.push_str(&format!("resolution-digest = \"{res_digest}\"\n"));
            }

            if !pkg.dependencies.is_empty() {
                out.push_str("dependencies = [\n");
                for dep in &pkg.dependencies {
                    if self.version == LOCKFILE_VERSION_V1 {
                        out.push_str(&format!("    \"{} {}\",\n", dep.package_name(), dep.version_str()));
                    } else {
                        out.push_str(&format!(
                            "    {{ package = \"{}\", version = \"{}\" }},\n",
                            dep.package_name(),
                            dep.version_str()
                        ));
                    }
                }
                out.push_str("]\n");
            }
        }

        out
    }

    /// Atomically writes the serialized lockfile to `dir/Archon.lock`.
    pub fn write_to_dir(&self, dir: &Path) -> Result<PathBuf, LockfileError> {
        let path = dir.join(LOCKFILE_NAME);
        let text = self.serialize_deterministic();
        atomic_write(&path, text.as_bytes()).map_err(|e| LockfileError::Io { path: path.clone(), source: e })?;
        Ok(path)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn v1_lockfile_roundtrips_deterministically() {
        let text = r#"# This file is automatically @generated by Archon.
# It is not intended for manual editing.
version = 1

[root]
name = "my_app"
namespace = "my_app"
version = "0.1.0"

[[package]]
name = "bar"
namespace = "bar"
version = "2.0.0"
source = "registry+local"
checksum = "blake3:1234"

[[package]]
name = "foo"
namespace = "foo"
version = "1.0.0"
source = "registry+local"
checksum = "blake3:abcd"
dependencies = [
    "bar 2.0.0",
]
"#;
        let lock = Lockfile::parse(text).expect("v1 parses");
        assert_eq!(lock.version, 1);
        assert_eq!(lock.packages.len(), 2);
        assert_eq!(lock.render(), text);
    }

    #[test]
    fn v1_lockfile_accepts_source_digest_alias_and_renders_checksum() {
        let text = r#"# This file is automatically @generated by Archon.
# It is not intended for manual editing.
version = 1

[root]
name = "my_app"
namespace = "my_app"
version = "0.1.0"

[[package]]
name = "foo"
namespace = "foo"
version = "1.0.0"
source = "registry+local"
source-digest = "blake3:abcd"
"#;
        let lock = Lockfile::parse(text).expect("v1 accepts source-digest alias");
        assert_eq!(lock.version, 1);
        assert_eq!(lock.packages.len(), 1);
        assert_eq!(lock.packages[0].digest(), Some("blake3:abcd"));
        let rendered = lock.render();
        assert!(rendered.contains("checksum = \"blake3:abcd\""), "expected v1 checksum field in:\n{rendered}");
        assert!(!rendered.contains("source-digest"), "unexpected source-digest in v1 output:\n{rendered}");
    }

    #[test]
    fn v2_workspace_lockfile_roundtrips_deterministically() {
        let text = r#"# This file is automatically @generated by Archon.
# It is not intended for manual editing.
version = 2

[workspace]
resolution-digest = "blake3:9999"

[[member]]
name = "member_a"
namespace = "member_a"
version = "0.1.0"
path = "packages/member_a"
resolution-digest = "blake3:aaaa"

[[member]]
name = "member_b"
namespace = "member_b"
version = "0.2.0"
path = "packages/member_b"
resolution-digest = "blake3:bbbb"

[[package]]
name = "shared_dep"
namespace = "shared_dep"
version = "1.0.0"
source = "registry+local"
source-digest = "blake3:dddd"
dependencies = [
    { package = "transitive", version = "0.5.0" },
]
"#;
        let lock = Lockfile::parse(text).expect("v2 parses");
        assert_eq!(lock.version, 2);
        assert_eq!(lock.members.len(), 2);
        assert_eq!(lock.packages.len(), 1);
        assert_eq!(lock.render(), text);
    }

    #[test]
    fn lock_index_normalizes_package_names() {
        let text = r#"
version = 1

[root]
name = "app"
namespace = "app"
version = "0.1.0"

[[package]]
name = "foo-bar"
namespace = "foo_bar"
version = "1.0.0"
source = "registry+local"
"#;
        let lock = Lockfile::parse(text).unwrap();
        let index = LockIndex::build(Some(&lock)).unwrap();

        // Looking up with hyphen, underscore, or different case matches!
        assert!(index.get(&PackageName::parse("foo-bar").unwrap()).is_some());
        assert!(index.get(&PackageName::parse("foo_bar").unwrap()).is_some());
        assert!(index.get(&PackageName::parse("FooBar").unwrap()).is_some());
    }

    #[test]
    fn lockfile_commit_detects_transitions() {
        let text = r#"
version = 1

[root]
name = "app"
namespace = "app"
version = "0.1.0"
"#;
        let lock1 = Lockfile::parse(text).unwrap();
        let mut lock2 = lock1.clone();
        lock2.packages.push(LockedPackage {
            name: "dep".into(),
            namespace: "dep".into(),
            version: "1.0.0".into(),
            source: "registry+local".into(),
            checksum: None,
            source_digest: None,
            resolution_digest: None,
            dependencies: vec![],
        });

        let bytes2 = lock2.render().into_bytes();

        // Unchanged
        assert!(matches!(
            lockfile_commit(Some(&lock1), Some(&lock1), Some(text.as_bytes())),
            crate::tx::LockfileCommit::Unchanged
        ));

        // Modified
        assert!(matches!(
            lockfile_commit(Some(&lock1), Some(&lock2), Some(&bytes2)),
            crate::tx::LockfileCommit::Modified(_)
        ));

        // Removed
        assert!(matches!(lockfile_commit(Some(&lock1), None, None), crate::tx::LockfileCommit::Remove));
    }
}
