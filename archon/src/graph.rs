//! Resolved package graph data representation.
//!
//! Separated from build execution and graph solving so that neither
//! the resolver nor the graph representation depends on compilation orchestration.

use crate::manifest::Manifest;
use crate::registry::{RegistryId, SourceDigest};
use phalcom_modules::identity::ModuleComponent;
use std::path::{Path, PathBuf};

/// Where and how a resolved package node was authorized.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum ResolvedPackageSource {
    /// The workspace root package.
    Workspace,

    /// A local path dependency.
    Path {
        /// Canonical directory holding `Archon.toml`.
        canonical_root: PathBuf,
        /// Normalized lock source string (e.g. `../util`).
        lock_source: String,
    },

    /// An exact, authenticated registry release.
    Registry {
        /// Logical registry authority (e.g. `RegistryId::local()`).
        registry: RegistryId,
        /// Exact resolved version.
        version: semver::Version,
        /// Authenticated canonical release source digest.
        source_digest: SourceDigest,
        /// Canonical directory where the release source is materialized in cache.
        materialized_root: PathBuf,
    },
}

/// One package node of the resolved project graph.
#[derive(Clone, Debug)]
pub struct GraphNode {
    /// Canonical package root (the directory holding `Archon.toml`).
    pub root_dir: PathBuf,
    /// The validated manifest.
    pub manifest: Manifest,
    /// Provenance authority for this package.
    pub source: ResolvedPackageSource,
    /// Production dependency edges `(import alias, node position)`.
    pub dependencies: Vec<(ModuleComponent, usize)>,
    /// Development dependency edges; resolved for the root package only.
    pub dev_dependencies: Vec<(ModuleComponent, usize)>,
}

/// The resolved dependency graph, dependencies before dependents.
#[derive(Clone, Debug)]
pub struct ProjectGraph {
    /// Nodes in dependency order; the last is the root.
    pub nodes: Vec<GraphNode>,
}

/// Reverse dependency edge pointing from a child to a parent importing it.
#[derive(Clone, Debug)]
pub struct ReverseDependencyEdge {
    /// Graph index of the parent node.
    pub parent: usize,
    /// Import alias used by the parent.
    pub alias: ModuleComponent,
    /// Whether this is a development-only dependency.
    pub is_dev: bool,
}

/// Precomputed reverse adjacency index for efficient bottom-up graph inspection (`tree --invert`).
#[derive(Clone, Debug)]
pub struct GraphIndex {
    /// Parents for each node index `0..nodes.len()`.
    pub parents: Vec<Vec<ReverseDependencyEdge>>,
}

impl ProjectGraph {
    /// Position of the root package (the last node in topological order).
    pub fn root(&self) -> usize {
        self.nodes.len().saturating_sub(1)
    }

    /// Finds a node index by canonical root path.
    pub fn find_by_root(&self, path: &Path) -> Option<usize> {
        self.nodes.iter().position(|node| node.root_dir == path)
    }

    /// Finds a node index by package name.
    pub fn find_by_package_name(&self, name: &str) -> Option<usize> {
        self.nodes.iter().position(|node| node.manifest.package.name.as_str() == name)
    }

    /// Builds a reverse adjacency index mapping each node to the parents that import it.
    pub fn index(&self) -> GraphIndex {
        let mut parents = vec![Vec::new(); self.nodes.len()];
        for (parent_idx, node) in self.nodes.iter().enumerate() {
            for (alias, dep_idx) in &node.dependencies {
                if *dep_idx < parents.len() {
                    parents[*dep_idx].push(ReverseDependencyEdge {
                        parent: parent_idx,
                        alias: alias.clone(),
                        is_dev: false,
                    });
                }
            }
            for (alias, dep_idx) in &node.dev_dependencies {
                if *dep_idx < parents.len() {
                    parents[*dep_idx].push(ReverseDependencyEdge {
                        parent: parent_idx,
                        alias: alias.clone(),
                        is_dev: true,
                    });
                }
            }
        }
        GraphIndex { parents }
    }

    /// Convenience loader that resolves the project graph using the canonical pure resolver.
    pub fn load(manifest_path: &Path) -> Result<Self, crate::resolve::ResolveError> {
        let manifest_path = manifest_path.canonicalize().unwrap_or_else(|_| manifest_path.to_path_buf());
        let root_dir = manifest_path.parent().unwrap_or_else(|| Path::new(".")).to_path_buf();
        let manifest = phalcom_modules::manifest::Manifest::load_file(&manifest_path).map_err(|e| crate::resolve::ResolveError::Manifest {
            path: manifest_path.clone(),
            message: e.to_string(),
        })?;
        let existing_lock = crate::lockfile::Lockfile::load_from_dir(&root_dir).ok().flatten();
        let policy = crate::resolve::ResolvePolicy {
            locked: false,
            offline: false,
            unlock: std::collections::BTreeSet::new(),
        };
        let registries = crate::registry::RegistryManager::empty();
        let cache = crate::cache::PackageSourceCache::new(root_dir.join(".telos"));
        let req = crate::resolve::ResolveRequest {
            root_dir: &root_dir,
            manifest_path: &manifest_path,
            root_manifest: &manifest,
            existing_lock: existing_lock.as_ref(),
            policy: &policy,
            registries: &registries,
            cache: &cache,
        };
        let res = crate::resolve::resolve_project_graph(&req)?;
        Ok(res.graph)
    }
}
