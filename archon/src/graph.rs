//! Canonical resolved package graph representation.
//!
//! Conforms to WS-I13, WS-I14, and WS-I16:
//! Supports both multi-root workspaces and single-root standalone packages.
//! Separates logical graph resolution from source realization and build execution.

use crate::manifest::Manifest;
use crate::registry::{RegistryId, SourceDigest};
use crate::workspace::WorkspaceMemberId;
use std::collections::{BTreeMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use telos_modules::identity::ModuleComponent;
use telos_modules::manifest::{DependencyKind, ManifestResolutionDigest, PackageName};

/// Stable identifier for a resolved node in the graph.
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd, serde::Serialize, serde::Deserialize)]
pub struct NodeId(pub u32);

impl NodeId {
    pub const fn index(self) -> usize {
        self.0 as usize
    }
}

/// Provenance authority for a resolved package.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum ResolvedPackageSource {
    /// A member package declared in the workspace.
    WorkspaceMember {
        member: WorkspaceMemberId,
        canonical_root: PathBuf,
    },
    /// The root package of a standalone project.
    StandaloneRoot {
        canonical_root: PathBuf,
    },
    /// An external local path dependency.
    Path {
        canonical_root: PathBuf,
        lock_source: String,
        resolution_digest: ManifestResolutionDigest,
    },
    /// An authenticated immutable registry release.
    Registry {
        registry: RegistryId,
        version: semver::Version,
        source_digest: SourceDigest,
    },
}

impl ResolvedPackageSource {
    /// Returns the canonical directory on disk, if known prior to realization.
    pub fn canonical_root(&self) -> Option<&Path> {
        match self {
            Self::WorkspaceMember { canonical_root, .. } => Some(canonical_root),
            Self::StandaloneRoot { canonical_root } => Some(canonical_root),
            Self::Path { canonical_root, .. } => Some(canonical_root),
            Self::Registry { .. } => None,
        }
    }
}

/// A directed edge from a dependent node to a dependency node.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ResolvedEdge {
    pub alias: ModuleComponent,
    pub target: NodeId,
    pub kind: DependencyKind,
}

/// A reverse dependency edge from a dependency back to its importer.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ReverseEdge {
    pub dependent: NodeId,
    pub alias: ModuleComponent,
    pub kind: DependencyKind,
}

/// A resolved package node in the logical graph.
#[derive(Clone, Debug)]
pub struct ResolvedNode {
    pub id: NodeId,
    pub name: PackageName,
    pub namespace: ModuleComponent,
    pub version: semver::Version,
    pub source: ResolvedPackageSource,
    /// Loaded manifest (always present for local nodes; loaded upon realization for registry nodes).
    pub manifest: Option<Manifest>,
    /// Physical source root on disk (present for local nodes, or when realized for registry nodes).
    pub physical_root: Option<PathBuf>,
    pub edges: Vec<ResolvedEdge>,
    pub reverse_edges: Vec<ReverseEdge>,
}

impl ResolvedNode {
    /// Iterates over normal (production) dependencies: `(alias, target_id)`.
    pub fn dependencies(&self) -> impl Iterator<Item = (&ModuleComponent, NodeId)> {
        self.edges.iter().filter_map(|e| {
            if e.kind == DependencyKind::Normal {
                Some((&e.alias, e.target))
            } else {
                None
            }
        })
    }

    /// Iterates over development dependencies: `(alias, target_id)`.
    pub fn dev_dependencies(&self) -> impl Iterator<Item = (&ModuleComponent, NodeId)> {
        self.edges.iter().filter_map(|e| {
            if e.kind == DependencyKind::Dev {
                Some((&e.alias, e.target))
            } else {
                None
            }
        })
    }
}

/// The canonical resolved package graph for a workspace or standalone project.
#[derive(Clone, Debug)]
pub struct ResolvedPackageGraph {
    pub nodes: Vec<ResolvedNode>,
    pub member_roots: BTreeMap<WorkspaceMemberId, NodeId>,
    pub standalone_root: Option<NodeId>,
    pub by_package: BTreeMap<PackageName, NodeId>,
    /// Normal-dependency topological post-order (dependencies before dependents).
    pub normal_topo_order: Vec<NodeId>,
}

impl ResolvedPackageGraph {
    /// Returns the node corresponding to `id`.
    pub fn node(&self, id: NodeId) -> &ResolvedNode {
        &self.nodes[id.index()]
    }

    /// Primary root node (standalone root or first workspace member root).
    pub fn root(&self) -> NodeId {
        self.standalone_root
            .or_else(|| self.member_roots.values().next().copied())
            .unwrap_or(NodeId(0))
    }

    /// Looks up a node by normalized package name.
    pub fn find_by_package_name(&self, name: &str) -> Option<NodeId> {
        let pkg = PackageName::parse(name).ok()?;
        self.by_package.get(&pkg).copied()
    }

    /// Looks up a node by canonical root path.
    pub fn find_by_root(&self, path: &Path) -> Option<NodeId> {
        self.nodes.iter().find_map(|node| {
            if node.source.canonical_root() == Some(path) || node.physical_root.as_deref() == Some(path) {
                Some(node.id)
            } else {
                None
            }
        })
    }

    /// Computes the production closure for a set of root nodes along `DependencyKind::Normal` edges.
    /// Returns nodes in deterministic topological post-order (dependencies before dependents).
    pub fn production_closure(&self, roots: &[NodeId]) -> Vec<NodeId> {
        let mut visited = HashSet::new();
        let mut queue = Vec::new();
        for &r in roots {
            if visited.insert(r) {
                queue.push(r);
            }
        }

        while let Some(curr) = queue.pop() {
            for edge in &self.nodes[curr.index()].edges {
                if edge.kind == DependencyKind::Normal && visited.insert(edge.target) {
                    queue.push(edge.target);
                }
            }
        }

        self.normal_topo_order
            .iter()
            .copied()
            .filter(|id| visited.contains(id))
            .collect()
    }

    /// Computes the test/dev overlay closure for a root package:
    /// the package itself, its production closure, plus direct dev dependencies and their production closures.
    pub fn dev_overlay_closure(&self, root: NodeId) -> Vec<NodeId> {
        let mut visited = HashSet::new();
        visited.insert(root);
        let mut queue = vec![root];

        // Direct normal and dev edges from root
        for edge in &self.nodes[root.index()].edges {
            if visited.insert(edge.target) {
                queue.push(edge.target);
            }
        }

        // Transitive dependencies from targets are followed via Normal edges only
        while let Some(curr) = queue.pop() {
            for edge in &self.nodes[curr.index()].edges {
                if edge.kind == DependencyKind::Normal && visited.insert(edge.target) {
                    queue.push(edge.target);
                }
            }
        }

        let mut order: Vec<NodeId> = self
            .normal_topo_order
            .iter()
            .copied()
            .filter(|id| visited.contains(id))
            .collect();

        if !order.contains(&root) && visited.contains(&root) {
            order.push(root);
        }

        order
    }
}

/// Scoped view of a `ResolvedPackageGraph` focused on a specific root node.
#[derive(Clone, Copy, Debug)]
pub struct PackageGraphView<'a> {
    pub graph: &'a ResolvedPackageGraph,
    pub root: NodeId,
}

// ---------------------------------------------------------------------------
// Backwards-Compatibility Layer: ProjectGraph & GraphNode
// ---------------------------------------------------------------------------

/// One package node of the resolved project graph (backwards compatibility).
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
    /// Development dependency edges.
    pub dev_dependencies: Vec<(ModuleComponent, usize)>,
}

/// The resolved dependency graph, dependencies before dependents (backwards compatibility).
#[derive(Clone, Debug)]
pub struct ProjectGraph {
    /// Nodes in dependency order; the last is the root.
    pub nodes: Vec<GraphNode>,
    /// The underlying canonical resolved graph.
    pub resolved: Arc<ResolvedPackageGraph>,
    /// Explicitly active root node index (when focusing on a specific workspace member).
    pub active_root: Option<usize>,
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
    /// Constructs a `ProjectGraph` from a `ResolvedPackageGraph`.
    pub fn from_resolved(resolved: ResolvedPackageGraph) -> Self {
        let nodes: Vec<GraphNode> = resolved
            .nodes
            .iter()
            .map(|node| {
                let mut dependencies = Vec::new();
                let mut dev_dependencies = Vec::new();
                for edge in &node.edges {
                    match edge.kind {
                        DependencyKind::Normal => dependencies.push((edge.alias.clone(), edge.target.index())),
                        DependencyKind::Dev => dev_dependencies.push((edge.alias.clone(), edge.target.index())),
                    }
                }
                GraphNode {
                    root_dir: node
                        .physical_root
                        .clone()
                        .or_else(|| node.source.canonical_root().map(|p| p.to_path_buf()))
                        .unwrap_or_default(),
                    manifest: node.manifest.clone().unwrap_or_else(|| {
                        Manifest {
                            package: telos_modules::manifest::PackageDecl {
                                name: node.name.clone(),
                                namespace: node.namespace.clone(),
                                version: node.version.clone(),
                                default_run: None,
                                metadata: telos_modules::manifest::PackageMetadata::default(),
                            },
                            lib: Some(node.namespace.clone()),
                            bins: Vec::new(),
                            tests: Vec::new(),
                            examples: Vec::new(),
                            benches: Vec::new(),
                            development_worlds: Default::default(),
                            dependencies: Default::default(),
                            dev_dependencies: Default::default(),
                            dependency_entries: Vec::new(),
                            dev_dependency_entries: Vec::new(),
                        }
                    }),
                    source: node.source.clone(),
                    dependencies,
                    dev_dependencies,
                }
            })
            .collect();

        Self {
            nodes,
            resolved: Arc::new(resolved),
            active_root: None,
        }
    }

    /// Sets the active root node index.
    pub fn with_root(mut self, root: usize) -> Self {
        self.active_root = Some(root);
        self
    }

    /// Position of the root package (the active root, or standalone root, or last node).
    pub fn root(&self) -> usize {
        if let Some(active) = self.active_root {
            active
        } else if let Some(standalone) = self.resolved.standalone_root {
            standalone.index()
        } else {
            self.nodes.len().saturating_sub(1)
        }
    }

    /// Finds a node index by canonical root path.
    pub fn find_by_root(&self, path: &Path) -> Option<usize> {
        self.nodes.iter().position(|node| node.root_dir == path)
    }

    /// Finds a node index by package name.
    pub fn find_by_package_name(&self, name: &str) -> Option<usize> {
        self.nodes
            .iter()
            .position(|node| node.manifest.package.name.as_str() == name)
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
        let manifest = telos_modules::manifest::Manifest::load_file(&manifest_path).map_err(|e| crate::resolve::ResolveError::Manifest {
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
            workspace: None,
            existing_lock: existing_lock.as_ref(),
            policy: &policy,
            registries: &registries,
            cache: &cache,
        };
        let res = crate::resolve::resolve_project_graph(&req)?;
        Ok(res.graph)
    }
}
