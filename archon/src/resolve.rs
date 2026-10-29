//! Unified, deterministic 4-phase dependency graph resolution.
//!
//! Conforms to WS-I7 through WS-I16:
//! Phase A — Local Topology & Authority Seeding
//! Phase B — Global Deterministic Backtracking Solver over ReleaseMetadataV1
//! Phase C — Logical Graph Construction & Lock Projection

use crate::build::BuildError;
use crate::cache::{CacheError, PackageSourceCache};
use crate::graph::{NodeId, ProjectGraph, ResolvedEdge, ResolvedNode, ResolvedPackageGraph, ResolvedPackageSource, ReverseEdge};
use crate::lockfile::{LockIndex, Lockfile, LockfileError};
use crate::registry::{PackageReleaseCoordinate, RegistryError, RegistryId, RegistryManager, ReleaseMetadataV1};
use crate::workspace::{Workspace, WorkspaceMemberId};
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use telos_modules::identity::ModuleComponent;
use telos_modules::manifest::{DependencyKind, DependencySpec, Manifest, PackageName};
use thiserror::Error;

/// Policy controlling dependency resolution.
#[derive(Clone, Debug, Default)]
pub struct ResolvePolicy {
    /// Enforce exact adherence to `Archon.lock`.
    pub locked: bool,
    /// Do not contact network or unmaterialized sources.
    pub offline: bool,
    /// Packages allowed to leave their locked version selection (used by selective or full `archon update`).
    pub unlock: BTreeSet<PackageName>,
}

/// Input request passed to the dependency resolver.
pub struct ResolveRequest<'a> {
    /// Canonical directory of the root package (or workspace root).
    pub root_dir: &'a Path,
    /// Path to the root `Archon.toml`.
    pub manifest_path: &'a Path,
    /// The root manifest (standalone mode).
    pub root_manifest: &'a Manifest,
    /// The workspace topology (workspace mode).
    pub workspace: Option<&'a Workspace>,
    /// Current on-disk lockfile snapshot, if present.
    pub existing_lock: Option<&'a Lockfile>,
    /// Active resolution policy (`--locked`, `--offline`, `unlock`).
    pub policy: &'a ResolvePolicy,
    /// Configured registry manager.
    pub registries: &'a RegistryManager,
    /// Authenticated package source cache.
    pub cache: &'a PackageSourceCache,
}

/// Difference between original lockfile state and resolved candidate state.
#[derive(Clone, Debug, Default)]
pub struct ResolutionChanges {
    pub selected: Vec<SelectedReleaseChange>,
    pub removed: Vec<PackageName>,
    pub lockfile_changed: bool,
}

/// A selected version update or addition.
#[derive(Clone, Debug)]
pub struct SelectedReleaseChange {
    pub package: PackageName,
    pub previous_version: Option<semver::Version>,
    pub selected_version: semver::Version,
}

/// Result of pure dependency resolution.
#[derive(Clone, Debug)]
pub struct ResolutionResult {
    /// Backwards-compatible project graph.
    pub graph: ProjectGraph,
    /// Canonical multi-root / standalone resolved package graph.
    pub resolved_graph: Arc<ResolvedPackageGraph>,
    /// Projected candidate lockfile.
    pub candidate_lock: Option<Lockfile>,
    /// Projected lockfile alias for backwards compatibility.
    pub lockfile: Option<Lockfile>,
    /// Summary of changes relative to the existing lockfile snapshot.
    pub changes: ResolutionChanges,
}

/// Provenance node key for tracking which entity introduced a dependency constraint.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum ResolutionNodeKey {
    WorkspaceMember(WorkspaceMemberId),
    StandaloneRoot(PackageName),
    PathPackage(PackageName),
    RegistryRelease(PackageReleaseCoordinate),
}

/// Detailed provenance of a version requirement.
#[derive(Clone, Debug)]
pub struct RequirementOrigin {
    pub dependent: ResolutionNodeKey,
    pub dependent_display: String,
    pub member: Option<WorkspaceMemberId>,
    pub manifest_path: Option<PathBuf>,
    pub span: Option<std::ops::Range<usize>>,
    pub alias: ModuleComponent,
    pub requirement: semver::VersionReq,
    pub kind: DependencyKind,
}

/// Origin authority key for verifying that each package has a single distinct authority.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum ResolutionSourceKey {
    WorkspaceMember(WorkspaceMemberId),
    StandaloneRoot(PathBuf),
    Path(PathBuf),
    Registry(RegistryId),
}

/// Authority bound to a package identity during resolution.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ResolvedPackageAuthority {
    pub version: semver::Version,
    pub source: ResolutionSourceKey,
}

/// Errors occurring during graph resolution.
#[derive(Debug, Error)]
pub enum ResolveError {
    #[error("failed to read manifest `{path}`: {message}")]
    Manifest { path: PathBuf, message: String },

    #[error("lockfile is missing or out of date with Archon.toml (run `archon update` to update)")]
    LockfileOutdated,

    #[error("cannot fetch `{package} {version}` while in offline mode")]
    OfflineMiss { package: String, version: String },

    #[error("incompatible version requirements for package `{package}`: {reasons}")]
    VersionConflict {
        package: String,
        reasons: String,
        origins: Vec<RequirementOrigin>,
    },

    #[error("authority conflict for package `{package}`: already provided by `{first_source}`, but also requested by `{second_source}`")]
    AuthorityConflict {
        package: String,
        first_source: String,
        second_source: String,
    },

    #[error("dependency graph contains a cycle: {}", .chain.join(" -> "))]
    DependencyCycle { chain: Vec<String> },

    #[error("package `{parent_package}` depends on `{dependency_alias}` at `{}`, but target package does not declare a library", .dependency_path.display())]
    DependencyWithoutLibrary {
        parent_package: String,
        parent_manifest: PathBuf,
        dependency_alias: String,
        dependency_path: PathBuf,
        span: Option<std::ops::Range<usize>>,
    },

    #[error("dependency path `{}` does not exist", .0.display())]
    PathNotFound(PathBuf),

    #[error("dependency path `{}` does not contain Archon.toml", .0.display())]
    PathNotPackage(PathBuf),

    #[error("package `{0}` was not found in any configured registry")]
    PackageNotFound(String),

    #[error("registry dependency `{alias}` requires registry `{registry}`; registry is not configured or unavailable")]
    RegistryUnavailable { alias: String, registry: String },

    #[error("duplicate package in lockfile: {0}")]
    DuplicateLockedPackage(String),

    #[error("dependency path `{0}` contains invalid non-UTF-8 characters")]
    NonUtf8Path(PathBuf),

    #[error(transparent)]
    Lockfile(#[from] LockfileError),

    #[error(transparent)]
    Cache(#[from] CacheError),

    #[error(transparent)]
    Registry(#[from] RegistryError),

    #[error(transparent)]
    Build(#[from] BuildError),

    #[error("I/O error during resolution: {0}")]
    Io(#[from] std::io::Error),
}

impl ResolveError {
    pub fn code(&self) -> &'static str {
        match self {
            Self::LockfileOutdated => "ARCHON-LOCKFILE-OUTDATED",
            Self::OfflineMiss { .. } => "ARCHON-RESOLVE-OFFLINE-MISS",
            Self::VersionConflict { .. } => "ARCHON-RESOLVE-CONFLICT",
            Self::AuthorityConflict { .. } => "ARCHON-WORKSPACE-AUTHORITY-CONFLICT",
            Self::DependencyCycle { .. } => "ARCHON-DEP-CYCLE",
            Self::DependencyWithoutLibrary { .. } => "ARCHON-DEP-NO-LIBRARY",
            Self::PathNotFound(_) => "ARCHON-DEP-PATH-NOT-FOUND",
            Self::PathNotPackage(_) => "ARCHON-DEP-PATH-NOT-PACKAGE",
            Self::PackageNotFound(_) => "ARCHON-DEP-NOT-FOUND",
            Self::RegistryUnavailable { .. } => "ARCHON-REGISTRY-UNAVAILABLE",
            Self::NonUtf8Path(_) => "ARCHON-DEP-PATH-NON-UTF8",
            Self::Lockfile(e) => e.code(),
            Self::Cache(e) => e.code(),
            Self::Registry(e) => e.code(),
            Self::Build(BuildError::Cycle(_)) => "ARCHON-DEP-CYCLE",
            Self::Build(BuildError::DependencyWithoutLibrary { .. }) => "ARCHON-DEP-NO-LIBRARY",
            _ => "ARCHON-RESOLVE-ERROR",
        }
    }
}

/// Resolves the exact dependency graph for a standalone package or workspace.
pub fn resolve_project_graph(request: &ResolveRequest<'_>) -> Result<ResolutionResult, ResolveError> {
    let lock_index = LockIndex::build(request.existing_lock)?;

    // =========================================================================
    // Phase A — Local Topology & Authority Seeding
    // =========================================================================
    let mut local_authorities: BTreeMap<PackageName, (NodeId, ResolvedPackageAuthority, PathBuf)> = BTreeMap::new();
    let mut nodes: Vec<ResolvedNode> = Vec::new();
    let mut by_package: BTreeMap<PackageName, NodeId> = BTreeMap::new();
    let mut member_roots: BTreeMap<WorkspaceMemberId, NodeId> = BTreeMap::new();
    let mut standalone_root: Option<NodeId> = None;

    if let Some(ws) = request.workspace {
        for member in ws.members.iter() {
            let id = NodeId(nodes.len() as u32);
            let auth = ResolvedPackageAuthority {
                version: member.manifest.package.version.clone(),
                source: ResolutionSourceKey::WorkspaceMember(member.id),
            };
            local_authorities.insert(member.manifest.package.name.clone(), (id, auth, member.canonical_root.clone()));
            by_package.insert(member.manifest.package.name.clone(), id);
            member_roots.insert(member.id, id);

            nodes.push(ResolvedNode {
                id,
                name: member.manifest.package.name.clone(),
                namespace: member.manifest.package.namespace.clone(),
                version: member.manifest.package.version.clone(),
                source: ResolvedPackageSource::WorkspaceMember {
                    member: member.id,
                    canonical_root: member.canonical_root.clone(),
                },
                manifest: Some(member.manifest.clone()),
                physical_root: Some(member.canonical_root.clone()),
                edges: Vec::new(),
                reverse_edges: Vec::new(),
            });
        }
    } else {
        let id = NodeId(0);
        let canonical_root = request.root_dir.canonicalize().unwrap_or_else(|_| request.root_dir.to_path_buf());
        let auth = ResolvedPackageAuthority {
            version: request.root_manifest.package.version.clone(),
            source: ResolutionSourceKey::StandaloneRoot(canonical_root.clone()),
        };
        local_authorities.insert(request.root_manifest.package.name.clone(), (id, auth, canonical_root.clone()));
        by_package.insert(request.root_manifest.package.name.clone(), id);
        standalone_root = Some(id);

        nodes.push(ResolvedNode {
            id,
            name: request.root_manifest.package.name.clone(),
            namespace: request.root_manifest.package.namespace.clone(),
            version: request.root_manifest.package.version.clone(),
            source: ResolvedPackageSource::StandaloneRoot {
                canonical_root: canonical_root.clone(),
            },
            manifest: Some(request.root_manifest.clone()),
            physical_root: Some(canonical_root),
            edges: Vec::new(),
            reverse_edges: Vec::new(),
        });
    }

    // Traverse local path edges
    let mut explore_queue: Vec<NodeId> = (0..nodes.len()).map(|i| NodeId(i as u32)).collect();
    let mut queue_idx = 0;

    while queue_idx < explore_queue.len() {
        let curr_id = explore_queue[queue_idx];
        queue_idx += 1;

        let curr_manifest = nodes[curr_id.index()].manifest.clone().unwrap();
        let curr_root = nodes[curr_id.index()].physical_root.clone().unwrap();
        let is_root_or_member = member_roots.values().any(|&id| id == curr_id) || standalone_root == Some(curr_id);

        let mut deps_to_process = Vec::new();
        for (alias, spanned_spec) in &curr_manifest.dependencies {
            deps_to_process.push((alias.clone(), spanned_spec.clone(), false));
        }
        if is_root_or_member {
            for (alias, spanned_spec) in &curr_manifest.dev_dependencies {
                deps_to_process.push((alias.clone(), spanned_spec.clone(), true));
            }
        }

        for (alias, spec, is_dev) in deps_to_process {
            if let DependencySpec::Path { path } = spec {
                if path.as_os_str().is_empty() {
                    return Err(ResolveError::PathNotFound(PathBuf::from("")));
                }
                let target_dir = curr_root.join(&path);
                if !target_dir.is_dir() {
                    return Err(ResolveError::PathNotFound(target_dir));
                }
                let dep_manifest_path = target_dir.join(crate::discovery::MANIFEST_NAME);
                if !dep_manifest_path.is_file() {
                    return Err(ResolveError::PathNotPackage(target_dir));
                }
                let canonical_target = target_dir.canonicalize()?;

                let target_node_id = if let Some(ws) = request.workspace {
                    if let Some(&member_id) = ws.by_root.get(&canonical_target) {
                        member_roots[&member_id]
                    } else {
                        resolve_external_path_package(
                            &canonical_target,
                            &dep_manifest_path,
                            &curr_manifest.package.name,
                            &curr_root.join(crate::discovery::MANIFEST_NAME),
                            &alias,
                            &path,
                            &mut local_authorities,
                            &mut nodes,
                            &mut by_package,
                            &mut explore_queue,
                        )?
                    }
                } else {
                    if canonical_target == curr_root && standalone_root == Some(curr_id) {
                        return Err(ResolveError::AuthorityConflict {
                            package: curr_manifest.package.name.as_str().to_string(),
                            first_source: "root package".into(),
                            second_source: "path dependency".into(),
                        });
                    }
                    resolve_external_path_package(
                        &canonical_target,
                        &dep_manifest_path,
                        &curr_manifest.package.name,
                        &curr_root.join(crate::discovery::MANIFEST_NAME),
                        &alias,
                        &path,
                        &mut local_authorities,
                        &mut nodes,
                        &mut by_package,
                        &mut explore_queue,
                    )?
                };

                let kind = if is_dev {
                    DependencyKind::Dev
                } else {
                    DependencyKind::Normal
                };
                nodes[curr_id.index()].edges.push(ResolvedEdge {
                    alias,
                    target: target_node_id,
                    kind,
                });
            }
        }
    }

    // Cycle detection on DependencyKind::Normal edges only
    check_normal_cycles(&nodes)?;

    // =========================================================================
    // Phase B — Global Deterministic Backtracking Solver over ReleaseMetadataV1
    // =========================================================================
    let mut active_origins: BTreeMap<PackageName, Vec<RequirementOrigin>> = BTreeMap::new();

    for node in &nodes {
        let manifest = node.manifest.as_ref().unwrap();
        let is_root_or_member = member_roots.values().any(|&id| id == node.id) || standalone_root == Some(node.id);

        for (alias, spec) in &manifest.dependencies {
            if let DependencySpec::Registry { package, requirement } = spec {
                if let Some((_, auth, _)) = local_authorities.get(package) {
                    return Err(ResolveError::AuthorityConflict {
                        package: package.as_str().to_string(),
                        first_source: format!("{:?}", auth.source),
                        second_source: format!("registry dependency `{package} = \"{requirement}\"` in `{}`", node.name),
                    });
                }

                let origin = RequirementOrigin {
                    dependent: match &node.source {
                        ResolvedPackageSource::WorkspaceMember { member, .. } => ResolutionNodeKey::WorkspaceMember(*member),
                        ResolvedPackageSource::StandaloneRoot { .. } => ResolutionNodeKey::StandaloneRoot(node.name.clone()),
                        ResolvedPackageSource::Path { .. } => ResolutionNodeKey::PathPackage(node.name.clone()),
                        _ => unreachable!(),
                    },
                    dependent_display: node.name.as_str().to_string(),
                    member: if let ResolvedPackageSource::WorkspaceMember { member, .. } = node.source {
                        Some(member)
                    } else {
                        None
                    },
                    manifest_path: node.physical_root.as_ref().map(|p| p.join(crate::discovery::MANIFEST_NAME)),
                    span: None,
                    alias: alias.clone(),
                    requirement: requirement.clone(),
                    kind: DependencyKind::Normal,
                };
                active_origins.entry(package.clone()).or_insert_with(Vec::new).push(origin);
            }
        }

        if is_root_or_member {
            for (alias, spec) in &manifest.dev_dependencies {
                if let DependencySpec::Registry { package, requirement } = spec {
                    if let Some((_, auth, _)) = local_authorities.get(package) {
                        return Err(ResolveError::AuthorityConflict {
                            package: package.as_str().to_string(),
                            first_source: format!("{:?}", auth.source),
                            second_source: format!("registry dev-dependency `{package} = \"{requirement}\"` in `{}`", node.name),
                        });
                    }

                    let origin = RequirementOrigin {
                        dependent: match &node.source {
                            ResolvedPackageSource::WorkspaceMember { member, .. } => ResolutionNodeKey::WorkspaceMember(*member),
                            ResolvedPackageSource::StandaloneRoot { .. } => ResolutionNodeKey::StandaloneRoot(node.name.clone()),
                            _ => unreachable!(),
                        },
                        dependent_display: node.name.as_str().to_string(),
                        member: if let ResolvedPackageSource::WorkspaceMember { member, .. } = node.source {
                            Some(member)
                        } else {
                            None
                        },
                        manifest_path: node.physical_root.as_ref().map(|p| p.join(crate::discovery::MANIFEST_NAME)),
                        span: None,
                        alias: alias.clone(),
                        requirement: requirement.clone(),
                        kind: DependencyKind::Dev,
                    };
                    active_origins.entry(package.clone()).or_insert_with(Vec::new).push(origin);
                }
            }
        }
    }

    let mut memoized_releases: HashMap<(RegistryId, PackageName), Vec<ReleaseMetadataV1>> = HashMap::new();
    let mut selected: BTreeMap<PackageName, ReleaseMetadataV1> = BTreeMap::new();

    solve_backtracking(
        &mut selected,
        &mut active_origins,
        &local_authorities,
        &lock_index,
        request.policy,
        request.registries,
        request.cache,
        &mut memoized_releases,
    )?;

    // =========================================================================
    // Phase C — Logical Graph Construction & Lock Projection
    // =========================================================================
    for (pkg, release) in &selected {
        let node_id = NodeId(nodes.len() as u32);
        by_package.insert(pkg.clone(), node_id);
        nodes.push(ResolvedNode {
            id: node_id,
            name: pkg.clone(),
            namespace: release.namespace.clone(),
            version: release.coordinate.version.clone(),
            source: ResolvedPackageSource::Registry {
                registry: release.coordinate.registry.clone(),
                version: release.coordinate.version.clone(),
                source_digest: release.source_digest,
            },
            manifest: None,
            physical_root: None,
            edges: Vec::new(),
            reverse_edges: Vec::new(),
        });
    }

    // Wire registry dependencies
    for (pkg, release) in &selected {
        let node_id = by_package[pkg];
        for dep in &release.dependencies {
            if !dep.is_dev {
                let target_id = by_package[&dep.package];
                nodes[node_id.index()].edges.push(ResolvedEdge {
                    alias: dep.alias.clone(),
                    target: target_id,
                    kind: DependencyKind::Normal,
                });
            }
        }
    }

    // Wire registry edges from local nodes
    for node_idx in 0..nodes.len() {
        if let Some(manifest) = nodes[node_idx].manifest.clone() {
            let is_root_or_member = member_roots.values().any(|&id| id == NodeId(node_idx as u32)) || standalone_root == Some(NodeId(node_idx as u32));
            for (alias, spec) in &manifest.dependencies {
                if let DependencySpec::Registry { package, .. } = spec {
                    let target_id = by_package[package];
                    nodes[node_idx].edges.push(ResolvedEdge {
                        alias: alias.clone(),
                        target: target_id,
                        kind: DependencyKind::Normal,
                    });
                }
            }
            if is_root_or_member {
                for (alias, spec) in &manifest.dev_dependencies {
                    if let DependencySpec::Registry { package, .. } = spec {
                        let target_id = by_package[package];
                        nodes[node_idx].edges.push(ResolvedEdge {
                            alias: alias.clone(),
                            target: target_id,
                            kind: DependencyKind::Dev,
                        });
                    }
                }
            }
        }
    }

    // Wire reverse edges
    for u in 0..nodes.len() {
        let edges = nodes[u].edges.clone();
        for edge in edges {
            nodes[edge.target.index()].reverse_edges.push(ReverseEdge {
                dependent: NodeId(u as u32),
                alias: edge.alias,
                kind: edge.kind,
            });
        }
    }

    // Compute topological post-order over normal edges
    let normal_topo_order = compute_normal_topo_order(&nodes);

    let resolved_graph = ResolvedPackageGraph {
        nodes,
        member_roots,
        standalone_root,
        by_package,
        normal_topo_order,
    };

    // Project candidate lockfile
    let candidate_lock = if let Some(ws) = request.workspace {
        Lockfile::candidate_for_workspace(ws, &resolved_graph)?
    } else {
        Lockfile::candidate_from_resolved_graph(&resolved_graph)?
    };

    // Enforce --locked if active
    if request.policy.locked {
        if let Some(existing) = request.existing_lock {
            if let Some(ws) = request.workspace {
                existing.verify_workspace_against_graph(&resolved_graph, ws)?;
            } else {
                existing.verify_exact_graph(&resolved_graph)?;
            }
        } else {
            return Err(ResolveError::LockfileOutdated);
        }
    }

    let project_graph = ProjectGraph::from_resolved(resolved_graph.clone());
    let lockfile_changed = request.existing_lock != candidate_lock.as_ref();

    Ok(ResolutionResult {
        graph: project_graph,
        resolved_graph: Arc::new(resolved_graph),
        candidate_lock: candidate_lock.clone(),
        lockfile: candidate_lock,
        changes: ResolutionChanges {
            lockfile_changed,
            selected: Vec::new(),
            removed: Vec::new(),
        },
    })
}

fn resolve_external_path_package(
    canonical_target: &Path,
    dep_manifest_path: &Path,
    parent_name: &PackageName,
    parent_manifest: &Path,
    alias: &ModuleComponent,
    rel_path: &Path,
    local_authorities: &mut BTreeMap<PackageName, (NodeId, ResolvedPackageAuthority, PathBuf)>,
    nodes: &mut Vec<ResolvedNode>,
    by_package: &mut BTreeMap<PackageName, NodeId>,
    explore_queue: &mut Vec<NodeId>,
) -> Result<NodeId, ResolveError> {
    let dep_manifest = Manifest::load_file(dep_manifest_path).map_err(|e| ResolveError::Manifest {
        path: dep_manifest_path.to_path_buf(),
        message: e.to_string(),
    })?;

    if dep_manifest.lib.is_none() {
        return Err(ResolveError::DependencyWithoutLibrary {
            parent_package: parent_name.as_str().to_string(),
            parent_manifest: parent_manifest.to_path_buf(),
            dependency_alias: alias.to_string(),
            dependency_path: canonical_target.to_path_buf(),
            span: None,
        });
    }

    if let Some((existing_id, existing_auth, existing_path)) = local_authorities.get(&dep_manifest.package.name) {
        if existing_path != canonical_target {
            return Err(ResolveError::AuthorityConflict {
                package: dep_manifest.package.name.as_str().to_string(),
                first_source: format!("{}", existing_path.display()),
                second_source: format!("{}", canonical_target.display()),
            });
        }
        if existing_auth.version != dep_manifest.package.version {
            return Err(ResolveError::VersionConflict {
                package: dep_manifest.package.name.as_str().to_string(),
                reasons: format!(
                    "conflicting versions for path package `{}`: `{}` vs `{}`",
                    dep_manifest.package.name, existing_auth.version, dep_manifest.package.version
                ),
                origins: Vec::new(),
            });
        }
        return Ok(*existing_id);
    }

    let new_id = NodeId(nodes.len() as u32);
    let lock_source = rel_path.to_string_lossy().replace('\\', "/");
    let res_digest = dep_manifest.resolution_digest();
    let authority = ResolvedPackageAuthority {
        version: dep_manifest.package.version.clone(),
        source: ResolutionSourceKey::Path(canonical_target.to_path_buf()),
    };

    local_authorities.insert(dep_manifest.package.name.clone(), (new_id, authority, canonical_target.to_path_buf()));
    by_package.insert(dep_manifest.package.name.clone(), new_id);

    nodes.push(ResolvedNode {
        id: new_id,
        name: dep_manifest.package.name.clone(),
        namespace: dep_manifest.package.namespace.clone(),
        version: dep_manifest.package.version.clone(),
        source: ResolvedPackageSource::Path {
            canonical_root: canonical_target.to_path_buf(),
            lock_source,
            resolution_digest: res_digest,
        },
        manifest: Some(dep_manifest),
        physical_root: Some(canonical_target.to_path_buf()),
        edges: Vec::new(),
        reverse_edges: Vec::new(),
    });

    explore_queue.push(new_id);
    Ok(new_id)
}

fn check_normal_cycles(nodes: &[ResolvedNode]) -> Result<(), ResolveError> {
    let mut state = vec![0u8; nodes.len()]; // 0: unvisited, 1: visiting, 2: visited
    let mut parent = vec![None; nodes.len()];

    for i in 0..nodes.len() {
        if state[i] == 0 {
            let mut stack = vec![(i, 0usize)];
            state[i] = 1;

            while let Some(&(u, edge_idx)) = stack.last() {
                let normal_edges: Vec<NodeId> = nodes[u]
                    .edges
                    .iter()
                    .filter(|e| e.kind == DependencyKind::Normal)
                    .map(|e| e.target)
                    .collect();

                if edge_idx < normal_edges.len() {
                    let v = normal_edges[edge_idx].index();
                    stack.last_mut().unwrap().1 += 1;

                    if state[v] == 1 {
                        // Cycle detected
                        let mut chain = vec![nodes[v].name.as_str().to_string()];
                        let mut curr = u;
                        while curr != v {
                            chain.push(nodes[curr].name.as_str().to_string());
                            if let Some(p) = parent[curr] {
                                curr = p;
                            } else {
                                break;
                            }
                        }
                        chain.push(nodes[v].name.as_str().to_string());
                        chain.reverse();
                        return Err(ResolveError::DependencyCycle { chain });
                    } else if state[v] == 0 {
                        state[v] = 1;
                        parent[v] = Some(u);
                        stack.push((v, 0));
                    }
                } else {
                    state[u] = 2;
                    stack.pop();
                }
            }
        }
    }
    Ok(())
}

fn query_releases_memoized(
    registries: &RegistryManager,
    cache: &PackageSourceCache,
    offline: bool,
    pkg: &PackageName,
    memo: &mut HashMap<(RegistryId, PackageName), Vec<ReleaseMetadataV1>>,
) -> Result<Vec<ReleaseMetadataV1>, ResolveError> {
    let reg_id = RegistryId::local();
    let key = (reg_id.clone(), pkg.clone());
    if let Some(cached) = memo.get(&key) {
        return Ok(cached.clone());
    }

    let releases = if offline {
        let cached = cache.list_cached_releases(&reg_id, pkg);
        if cached.is_empty() {
            return Err(ResolveError::OfflineMiss {
                package: pkg.as_str().to_string(),
                version: "any".into(),
            });
        }
        cached
    } else if let Some(reg) = registries.default_registry() {
        match reg.query_releases(pkg) {
            Ok(rels) => rels,
            Err(RegistryError::PackageNotFound(_, _)) => {
                let cached = cache.list_cached_releases(&reg_id, pkg);
                if !cached.is_empty() {
                    cached
                } else {
                    return Err(ResolveError::PackageNotFound(pkg.as_str().to_string()));
                }
            }
            Err(e) => return Err(ResolveError::Registry(e)),
        }
    } else {
        let cached = cache.list_cached_releases(&reg_id, pkg);
        if !cached.is_empty() {
            cached
        } else {
            return Err(ResolveError::PackageNotFound(pkg.as_str().to_string()));
        }
    };

    memo.insert(key, releases.clone());
    Ok(releases)
}

fn solve_backtracking(
    selected: &mut BTreeMap<PackageName, ReleaseMetadataV1>,
    active_origins: &mut BTreeMap<PackageName, Vec<RequirementOrigin>>,
    local_authorities: &BTreeMap<PackageName, (NodeId, ResolvedPackageAuthority, PathBuf)>,
    lock_index: &LockIndex<'_>,
    policy: &ResolvePolicy,
    registries: &RegistryManager,
    cache: &PackageSourceCache,
    memo: &mut HashMap<(RegistryId, PackageName), Vec<ReleaseMetadataV1>>,
) -> Result<(), ResolveError> {
    let next_pkg = active_origins.keys().find(|k| !selected.contains_key(*k)).cloned();
    let Some(pkg) = next_pkg else {
        return Ok(());
    };

    let all_candidates = query_releases_memoized(registries, cache, policy.offline, &pkg, memo)?;
    let origins = active_origins[&pkg].clone();

    // Filter compatible non-yanked releases satisfying all requirements
    let mut compatible: Vec<ReleaseMetadataV1> = all_candidates
        .into_iter()
        .filter(|cand| {
            if cand.yanked {
                if let Some(locked) = lock_index.get(&pkg) {
                    if locked.version == cand.coordinate.version.to_string() {
                        return origins.iter().all(|o| o.requirement.matches(&cand.coordinate.version));
                    }
                }
                return false;
            }
            origins.iter().all(|o| o.requirement.matches(&cand.coordinate.version))
        })
        .collect();

    if policy.locked {
        if let Some(locked) = lock_index.get(&pkg) {
            let matches_locked = origins.iter().all(|o| {
                semver::Version::parse(&locked.version)
                    .map(|v| o.requirement.matches(&v))
                    .unwrap_or(false)
            });
            if !matches_locked {
                return Err(ResolveError::LockfileOutdated);
            }
            compatible.retain(|c| c.coordinate.version.to_string() == locked.version);
            if compatible.is_empty() {
                return Err(ResolveError::LockfileOutdated);
            }
        } else {
            return Err(ResolveError::LockfileOutdated);
        }
    }

    // Order candidates: locked version first if valid and not unlocked
    let locked_cand = if !policy.unlock.contains(&pkg) {
        lock_index.get(&pkg).and_then(|lp| {
            compatible
                .iter()
                .position(|c| c.coordinate.version.to_string() == lp.version)
                .map(|pos| compatible.remove(pos))
        })
    } else {
        None
    };

    compatible.sort_by(|a, b| b.coordinate.version.cmp(&a.coordinate.version));
    if let Some(locked) = locked_cand {
        compatible.insert(0, locked);
    }

    if compatible.is_empty() {
        let reasons: Vec<String> = origins
            .iter()
            .map(|o| format!("`{}` requires `{}`", o.dependent_display, o.requirement))
            .collect();
        return Err(ResolveError::VersionConflict {
            package: pkg.as_str().to_string(),
            reasons: reasons.join("; "),
            origins: origins.clone(),
        });
    }

    for candidate in compatible {
        let mut conflicts = false;
        for dep in &candidate.dependencies {
            if !dep.is_dev {
                if local_authorities.contains_key(&dep.package) {
                    conflicts = true;
                    break;
                }
                if let Some(already_sel) = selected.get(&dep.package) {
                    if !dep.requirement.matches(&already_sel.coordinate.version) {
                        conflicts = true;
                        break;
                    }
                }
            }
        }
        if conflicts {
            continue;
        }

        selected.insert(pkg.clone(), candidate.clone());
        let mut pushed = Vec::new();
        for dep in &candidate.dependencies {
            if !dep.is_dev {
                let origin = RequirementOrigin {
                    dependent: ResolutionNodeKey::RegistryRelease(candidate.coordinate.clone()),
                    dependent_display: format!("{} {}", candidate.coordinate.package, candidate.coordinate.version),
                    member: None,
                    manifest_path: None,
                    span: None,
                    alias: dep.alias.clone(),
                    requirement: dep.requirement.clone(),
                    kind: DependencyKind::Normal,
                };
                active_origins.entry(dep.package.clone()).or_insert_with(Vec::new).push(origin);
                pushed.push(dep.package.clone());
            }
        }

        if solve_backtracking(
            selected,
            active_origins,
            local_authorities,
            lock_index,
            policy,
            registries,
            cache,
            memo,
        )
        .is_ok()
        {
            return Ok(());
        }

        selected.remove(&pkg);
        for p in pushed {
            if let Some(list) = active_origins.get_mut(&p) {
                list.pop();
                if list.is_empty() {
                    active_origins.remove(&p);
                }
            }
        }
    }

    let reasons: Vec<String> = origins
        .iter()
        .map(|o| format!("`{}` requires `{}`", o.dependent_display, o.requirement))
        .collect();
    Err(ResolveError::VersionConflict {
        package: pkg.as_str().to_string(),
        reasons: reasons.join("; "),
        origins: origins.clone(),
    })
}

fn compute_normal_topo_order(nodes: &[ResolvedNode]) -> Vec<NodeId> {
    let mut visited = vec![false; nodes.len()];
    let mut order = Vec::with_capacity(nodes.len());

    fn dfs(u: usize, nodes: &[ResolvedNode], visited: &mut [bool], order: &mut Vec<NodeId>) {
        visited[u] = true;
        for edge in &nodes[u].edges {
            if edge.kind == DependencyKind::Normal {
                let v = edge.target.index();
                if !visited[v] {
                    dfs(v, nodes, visited, order);
                }
            }
        }
        order.push(NodeId(u as u32));
    }

    for i in 0..nodes.len() {
        if !visited[i] {
            dfs(i, nodes, &mut visited, &mut order);
        }
    }

    order
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cache::{CacheMarker, PackageSourceCache, ReleaseCacheKey};
    use crate::graph::GraphNode;
    use crate::lockfile::{LockedPackage, LockedRoot, Lockfile};
    use crate::registry::{RegistryId, SourceDigest};
    use std::fs;
    use telos_core::toolchain::plan::PackageOrigin;
    use telos_modules::manifest::{ManifestResolutionDigest, PackageName};

    fn populate_cached_release(cache: &PackageSourceCache, pkg_str: &str, ver_str: &str) -> SourceDigest {
        let digest = SourceDigest::compute(format!("{pkg_str} {ver_str}").as_bytes());
        let key = ReleaseCacheKey {
            registry: RegistryId::local(),
            package: PackageName::new(pkg_str),
            version: semver::Version::parse(ver_str).unwrap(),
            source_digest: digest,
        };
        let dir = cache.release_dir(&key);
        fs::create_dir_all(dir.join("src")).unwrap();
        fs::write(
            dir.join("Archon.toml"),
            format!("[package]\nname = \"{pkg_str}\"\nnamespace = \"{pkg_str}\"\nversion = \"{ver_str}\"\n\n[lib]\n"),
        )
        .unwrap();
        let computed = SourceDigest::compute_dir(&dir).unwrap();
        let marker = CacheMarker {
            schema: 1,
            registry: "local".into(),
            package: pkg_str.into(),
            version: ver_str.into(),
            source_digest: digest.to_string(),
            computed_digest: Some(computed.to_string()),
        };
        fs::write(dir.join(".archon-source.json"), serde_json::to_string(&marker).unwrap()).unwrap();
        digest
    }

    #[test]
    fn locked_build_uses_exact_locked_release_when_multiple_versions_are_cached() {
        let temp = tempfile::tempdir().unwrap();
        let root = temp.path().join("app");
        fs::create_dir_all(&root).unwrap();

        let cache = PackageSourceCache::new(root.join(".telos"));
        populate_cached_release(&cache, "foo", "1.1.0");
        let digest_120 = populate_cached_release(&cache, "foo", "1.2.0");
        populate_cached_release(&cache, "foo", "1.3.0");

        let manifest_content = r#"
[package]
name = "app"
namespace = "app"
version = "0.1.0"

[lib]

[dependencies]
foo = "^1"
"#;
        let manifest_path = root.join("Archon.toml");
        fs::write(&manifest_path, manifest_content).unwrap();
        let manifest = Manifest::parse(manifest_content).unwrap();

        let lock = Lockfile {
            version: 1,
            workspace: None,
            members: Vec::new(),
            root: Some(LockedRoot {
                name: "app".into(),
                namespace: "app".into(),
                version: "0.1.0".into(),
            }),
            packages: vec![LockedPackage {
                name: "foo".into(),
                namespace: "foo".into(),
                version: "1.2.0".into(),
                source: "registry+local".into(),
                checksum: Some(digest_120.to_string()),
                source_digest: Some(digest_120.to_string()),
                resolution_digest: None,
                dependencies: vec![],
            }],
        };

        let policy = ResolvePolicy {
            locked: false,
            offline: true,
            unlock: BTreeSet::new(),
        };
        let registries = RegistryManager::empty();
        let req = ResolveRequest {
            root_dir: &root,
            manifest_path: &manifest_path,
            root_manifest: &manifest,
            workspace: None,
            existing_lock: Some(&lock),
            policy: &policy,
            registries: &registries,
            cache: &cache,
        };

        let res = resolve_project_graph(&req).expect("resolve succeeds");
        assert_eq!(res.graph.nodes.len(), 2);
        let foo_node = &res.graph.nodes[1];
        assert_eq!(foo_node.manifest.package.name.as_str(), "foo");
        assert_eq!(foo_node.manifest.package.version, semver::Version::parse("1.2.0").unwrap());
        match &foo_node.source {
            ResolvedPackageSource::Registry {
                registry,
                version,
                source_digest,
                ..
            } => {
                assert_eq!(registry.as_str(), "local");
                assert_eq!(*version, semver::Version::parse("1.2.0").unwrap());
                assert_eq!(*source_digest, digest_120);
            }
            other => panic!("expected ResolvedPackageSource::Registry, got {other:?}"),
        }
    }

    #[test]
    fn normal_build_and_tree_use_same_resolved_versions() {
        let temp = tempfile::tempdir().unwrap();
        let root = temp.path().join("app");
        fs::create_dir_all(&root).unwrap();

        let cache = PackageSourceCache::new(root.join(".telos"));
        let digest = populate_cached_release(&cache, "bar", "2.1.0");

        let manifest_content = r#"
[package]
name = "app"
namespace = "app"
version = "0.1.0"

[lib]

[dependencies]
bar = "^2.0"
"#;
        let manifest_path = root.join("Archon.toml");
        fs::write(&manifest_path, manifest_content).unwrap();
        let manifest = Manifest::parse(manifest_content).unwrap();

        let policy = ResolvePolicy {
            locked: false,
            offline: true,
            unlock: BTreeSet::new(),
        };
        let registries = RegistryManager::empty();
        let req = ResolveRequest {
            root_dir: &root,
            manifest_path: &manifest_path,
            root_manifest: &manifest,
            workspace: None,
            existing_lock: None,
            policy: &policy,
            registries: &registries,
            cache: &cache,
        };

        let build_res = resolve_project_graph(&req).expect("build resolve succeeds");
        let tree_res = resolve_project_graph(&req).expect("tree resolve succeeds");

        assert_eq!(build_res.graph.nodes.len(), tree_res.graph.nodes.len());
        assert_eq!(
            build_res.graph.nodes[1].manifest.package.version,
            tree_res.graph.nodes[1].manifest.package.version
        );
        assert_eq!(build_res.graph.nodes[1].source, tree_res.graph.nodes[1].source);
        match &build_res.graph.nodes[1].source {
            ResolvedPackageSource::Registry {
                registry,
                source_digest,
                ..
            } => {
                assert_eq!(registry.as_str(), "local");
                assert_eq!(*source_digest, digest);
            }
            other => panic!("expected ResolvedPackageSource::Registry, got {other:?}"),
        }
    }

    #[test]
    fn single_version_conflict_reaches_normal_build_path() {
        let temp = tempfile::tempdir().unwrap();
        let root = temp.path().join("app");
        let dep1_dir = temp.path().join("dep1");
        let dep2_dir = temp.path().join("dep2");
        let common1 = temp.path().join("common1");
        let common2 = temp.path().join("common2");

        fs::create_dir_all(&root).unwrap();
        fs::create_dir_all(&dep1_dir).unwrap();
        fs::create_dir_all(&dep2_dir).unwrap();
        fs::create_dir_all(&common1).unwrap();
        fs::create_dir_all(&common2).unwrap();

        fs::write(
            common1.join("Archon.toml"),
            "[package]\nname = \"common\"\nnamespace = \"common\"\nversion = \"1.0.0\"\n\n[lib]\n",
        )
        .unwrap();
        fs::write(
            common2.join("Archon.toml"),
            "[package]\nname = \"common\"\nnamespace = \"common\"\nversion = \"2.0.0\"\n\n[lib]\n",
        )
        .unwrap();

        fs::write(
            dep1_dir.join("Archon.toml"),
            "[package]\nname = \"dep1\"\nnamespace = \"dep1\"\nversion = \"0.1.0\"\n\n[lib]\n\n[dependencies]\ncommon = { path = \"../common1\" }\n",
        )
        .unwrap();
        fs::write(
            dep2_dir.join("Archon.toml"),
            "[package]\nname = \"dep2\"\nnamespace = \"dep2\"\nversion = \"0.1.0\"\n\n[lib]\n\n[dependencies]\ncommon = { path = \"../common2\" }\n",
        )
        .unwrap();

        let manifest_content = r#"
[package]
name = "app"
namespace = "app"
version = "0.1.0"

[lib]

[dependencies]
dep1 = { path = "../dep1" }
dep2 = { path = "../dep2" }
"#;
        let manifest_path = root.join("Archon.toml");
        fs::write(&manifest_path, manifest_content).unwrap();
        let manifest = Manifest::parse(manifest_content).unwrap();

        let policy = ResolvePolicy {
            locked: false,
            offline: false,
            unlock: BTreeSet::new(),
        };
        let registries = RegistryManager::empty();
        let cache = PackageSourceCache::new(root.join(".telos"));
        let req = ResolveRequest {
            root_dir: &root,
            manifest_path: &manifest_path,
            root_manifest: &manifest,
            workspace: None,
            existing_lock: None,
            policy: &policy,
            registries: &registries,
            cache: &cache,
        };

        let err = resolve_project_graph(&req).expect_err("conflict expected");
        match err {
            ResolveError::AuthorityConflict { package, .. } => {
                assert_eq!(package, "common");
            }
            other => panic!("expected AuthorityConflict, got {other:?}"),
        }
    }

    #[test]
    fn registry_node_build_plan_uses_package_origin_registry() {
        let temp = tempfile::tempdir().unwrap();
        let manifest = Manifest::parse("[package]\nname = \"net\"\nnamespace = \"net\"\nversion = \"1.0.0\"\n\n[lib]\n").unwrap();
        let digest = SourceDigest::compute(b"raw-digest-bytes");
        let node = GraphNode {
            manifest,
            root_dir: temp.path().to_path_buf(),
            source: ResolvedPackageSource::Registry {
                registry: RegistryId::local(),
                version: semver::Version::parse("1.0.0").unwrap(),
                source_digest: digest,
            },
            dependencies: vec![],
            dev_dependencies: vec![],
        };

        let origin = crate::build::package_origin(&node);
        match origin {
            PackageOrigin::Registry { registry, source_digest } => {
                assert_eq!(registry, "local");
                assert_eq!(source_digest, digest.into_bytes());
            }
            other => panic!("expected PackageOrigin::Registry, got {other:?}"),
        }
    }

    #[test]
    fn path_node_build_plan_uses_package_origin_path() {
        let temp = tempfile::tempdir().unwrap();
        let manifest = Manifest::parse("[package]\nname = \"local_lib\"\nnamespace = \"local_lib\"\nversion = \"1.0.0\"\n\n[lib]\n").unwrap();
        let node = GraphNode {
            manifest,
            root_dir: temp.path().to_path_buf(),
            source: ResolvedPackageSource::Path {
                canonical_root: temp.path().to_path_buf(),
                lock_source: "../local_lib".into(),
                resolution_digest: ManifestResolutionDigest("blake3:00".into()),
            },
            dependencies: vec![],
            dev_dependencies: vec![],
        };

        let origin = crate::build::package_origin(&node);
        assert_eq!(origin, PackageOrigin::Path);
    }
}
