//! Lazy source realization for resolved package graphs.
//!
//! Conforms to WS-I10: Only packages in the selected execution closure
//! are materialized into the cache on disk.

use crate::cache::{PackageSourceCache, ReleaseCacheKey};
use crate::graph::{NodeId, ResolvedPackageGraph, ResolvedPackageSource};
use crate::manifest::Manifest;
use crate::registry::RegistryManager;
use crate::resolve::ResolveError;
use std::collections::BTreeMap;
use std::fs;
use std::path::PathBuf;
use telos_modules::identity::ModuleComponent;
use telos_modules::manifest::PackageName;

/// A materialized package ready for compilation.
#[derive(Clone, Debug)]
pub struct RealizedNode {
    pub node_id: NodeId,
    pub name: PackageName,
    pub namespace: ModuleComponent,
    pub version: semver::Version,
    pub physical_root: PathBuf,
    pub state_dir: PathBuf,
    pub manifest: Manifest,
}

/// Map of all realized nodes in the execution closure.
#[derive(Clone, Debug, Default)]
pub struct RealizedPackageMap {
    pub nodes: BTreeMap<NodeId, RealizedNode>,
}

impl RealizedPackageMap {
    pub fn get(&self, id: NodeId) -> Option<&RealizedNode> {
        self.nodes.get(&id)
    }

    pub fn node_count(&self) -> usize {
        self.nodes.len()
    }
}

/// Realizes the given target nodes from `graph`.
pub fn realize_nodes(
    graph: &ResolvedPackageGraph,
    nodes_to_realize: &[NodeId],
    registries: &RegistryManager,
    cache: &PackageSourceCache,
    offline: bool,
) -> Result<RealizedPackageMap, ResolveError> {
    let mut realized = RealizedPackageMap::default();

    for &id in nodes_to_realize {
        if realized.nodes.contains_key(&id) {
            continue;
        }

        let node = graph.node(id);
        match &node.source {
            ResolvedPackageSource::WorkspaceMember { canonical_root, .. }
            | ResolvedPackageSource::StandaloneRoot { canonical_root } => {
                let manifest = node.manifest.clone().expect("local node has manifest");
                let state_dir = canonical_root.join(".telos");
                realized.nodes.insert(
                    id,
                    RealizedNode {
                        node_id: id,
                        name: node.name.clone(),
                        namespace: node.namespace.clone(),
                        version: node.version.clone(),
                        physical_root: canonical_root.clone(),
                        state_dir,
                        manifest,
                    },
                );
            }
            ResolvedPackageSource::Path { canonical_root, .. } => {
                let manifest = node.manifest.clone().expect("path node has manifest");
                let state_dir = canonical_root.join(".telos");
                realized.nodes.insert(
                    id,
                    RealizedNode {
                        node_id: id,
                        name: node.name.clone(),
                        namespace: node.namespace.clone(),
                        version: node.version.clone(),
                        physical_root: canonical_root.clone(),
                        state_dir,
                        manifest,
                    },
                );
            }
            ResolvedPackageSource::Registry {
                registry,
                version,
                source_digest,
            } => {
                let key = ReleaseCacheKey {
                    registry: registry.clone(),
                    package: node.name.clone(),
                    version: version.clone(),
                    source_digest: *source_digest,
                };

                let materialized_root = if offline {
                    cache.probe_verified(&key)?.ok_or_else(|| ResolveError::OfflineMiss {
                        package: node.name.as_str().to_string(),
                        version: version.to_string(),
                    })?
                } else if let Some(existing) = cache.probe(&key) {
                    existing
                } else {
                    let reg_backend = registries.get(registry).or_else(|| registries.default_registry()).ok_or_else(|| {
                        ResolveError::RegistryUnavailable {
                            alias: node.name.as_str().to_string(),
                            registry: registry.to_string(),
                        }
                    })?;
                    let release_meta = reg_backend.exact_release(&node.name, version)?;
                    cache.materialize(reg_backend.as_ref(), &release_meta)?
                };

                let manifest_path = materialized_root.join(crate::discovery::MANIFEST_NAME);
                let manifest = Manifest::load_file(&manifest_path).map_err(|e| ResolveError::Manifest {
                    path: manifest_path.clone(),
                    message: e.to_string(),
                })?;

                if manifest.lib.is_none() {
                    return Err(ResolveError::DependencyWithoutLibrary {
                        parent_package: node.name.as_str().to_string(),
                        parent_manifest: manifest_path,
                        dependency_alias: node.name.as_str().to_string(),
                        dependency_path: materialized_root.clone(),
                        span: None,
                    });
                }

                let state_dir = cache.build_state_dir(&key);
                fs::create_dir_all(&state_dir)?;

                realized.nodes.insert(
                    id,
                    RealizedNode {
                        node_id: id,
                        name: node.name.clone(),
                        namespace: manifest.package.namespace.clone(),
                        version: version.clone(),
                        physical_root: materialized_root,
                        state_dir,
                        manifest,
                    },
                );
            }
        }
    }

    Ok(realized)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cache::PackageSourceCache;
    use crate::graph::{NodeId, ResolvedNode, ResolvedPackageGraph, ResolvedPackageSource};
    use crate::registry::RegistryManager;
    use std::collections::BTreeMap;
    use std::fs;
    use crate::registry::SourceDigest;
    use tempfile::tempdir;

    #[test]
    fn local_workspace_member_realized_without_registry() {
        let dir = tempdir().unwrap();
        let member_dir = dir.path().join("member_a");
        fs::create_dir_all(&member_dir).unwrap();
        let manifest_content = r#"
[package]
name = "member_a"
namespace = "member_a"
version = "0.1.0"

[lib]
root = "member_a"
"#;
        fs::write(member_dir.join("Archon.toml"), manifest_content).unwrap();
        let manifest = Manifest::load_file(&member_dir.join("Archon.toml")).unwrap();

        let node = ResolvedNode {
            id: NodeId(0),
            name: PackageName::new("member_a"),
            namespace: manifest.package.namespace.clone(),
            version: manifest.package.version.clone(),
            source: ResolvedPackageSource::WorkspaceMember {
                member: crate::workspace::WorkspaceMemberId(0),
                canonical_root: member_dir.clone(),
            },
            manifest: Some(manifest),
            physical_root: Some(member_dir.clone()),
            edges: vec![],
            reverse_edges: vec![],
        };

        let graph = ResolvedPackageGraph {
            nodes: vec![node],
            member_roots: BTreeMap::from([(crate::workspace::WorkspaceMemberId(0), NodeId(0))]),
            standalone_root: None,
            by_package: BTreeMap::from([(PackageName::new("member_a"), NodeId(0))]),
            normal_topo_order: vec![NodeId(0)],
        };

        let cache = PackageSourceCache::new(dir.path().join(".telos"));
        let reg_manager = RegistryManager::empty();

        let realized = realize_nodes(&graph, &[NodeId(0)], &reg_manager, &cache, false).unwrap();
        assert_eq!(realized.nodes.len(), 1);
        let realized_node = realized.get(NodeId(0)).unwrap();
        assert_eq!(realized_node.name.as_str(), "member_a");
        assert_eq!(realized_node.physical_root, member_dir);
        assert_eq!(realized_node.state_dir, member_dir.join(".telos"));
    }

    #[test]
    fn unrequested_nodes_are_not_realized() {
        let dir = tempdir().unwrap();
        let member_dir = dir.path().join("member_a");
        fs::create_dir_all(&member_dir).unwrap();
        let manifest_content = r#"
[package]
name = "member_a"
namespace = "member_a"
version = "0.1.0"
[lib]
root = "member_a"
"#;
        fs::write(member_dir.join("Archon.toml"), manifest_content).unwrap();
        let manifest = Manifest::load_file(&member_dir.join("Archon.toml")).unwrap();

        let node0 = ResolvedNode {
            id: NodeId(0),
            name: PackageName::new("member_a"),
            namespace: manifest.package.namespace.clone(),
            version: manifest.package.version.clone(),
            source: ResolvedPackageSource::WorkspaceMember {
                member: crate::workspace::WorkspaceMemberId(0),
                canonical_root: member_dir.clone(),
            },
            manifest: Some(manifest),
            physical_root: Some(member_dir),
            edges: vec![],
            reverse_edges: vec![],
        };

        // Node 1 is an unmaterialized registry release
        let node1 = ResolvedNode {
            id: NodeId(1),
            name: PackageName::new("unmaterialized_pkg"),
            namespace: ModuleComponent::from_physical("unmaterialized_pkg").unwrap(),
            version: semver::Version::new(1, 0, 0),
            source: ResolvedPackageSource::Registry {
                registry: crate::registry::RegistryId::local(),
                version: semver::Version::new(1, 0, 0),
                source_digest: SourceDigest::from_bytes([1; 32]),
            },
            manifest: None,
            physical_root: None,
            edges: vec![],
            reverse_edges: vec![],
        };

        let graph = ResolvedPackageGraph {
            nodes: vec![node0, node1],
            member_roots: BTreeMap::from([(crate::workspace::WorkspaceMemberId(0), NodeId(0))]),
            standalone_root: None,
            by_package: BTreeMap::from([
                (PackageName::new("member_a"), NodeId(0)),
                (PackageName::new("unmaterialized_pkg"), NodeId(1)),
            ]),
            normal_topo_order: vec![NodeId(1), NodeId(0)],
        };

        let cache = PackageSourceCache::new(dir.path().join(".telos"));
        let reg_manager = RegistryManager::empty();

        // Only realize NodeId(0)
        let realized = realize_nodes(&graph, &[NodeId(0)], &reg_manager, &cache, false).unwrap();
        assert_eq!(realized.nodes.len(), 1);
        assert!(realized.get(NodeId(0)).is_some());
        assert!(realized.get(NodeId(1)).is_none());
    }
}
