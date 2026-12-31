//! Bounded parallel executor and scheduler for multi-root workspace operations.
//!
//! Conforms to WS-I11, WS-I12:
//! Executes independent package compilation tasks across up to `--jobs N` threads.
//! Compiles any shared library dependency at most once per command invocation,
//! caching and sharing its build receipt across all dependent members.

use crate::build::{Builder, BuiltPackage, package_origin};
use crate::graph::{NodeId, ProjectGraph, ResolvedPackageGraph};
use crate::realize::RealizedPackageMap;
use crate::toolchain::Toolchain;
use crate::workspace::{Workspace, WorkspaceMemberId};
use std::collections::{BTreeMap, BTreeSet, HashSet, VecDeque};
use std::path::PathBuf;
use std::sync::{Arc, Condvar, Mutex};

/// A library plan includes all transitive production dependencies. Workspace
/// overlay ordering can also name dev edges, but those never enter this plan.
fn library_prerequisites(graph: &ResolvedPackageGraph, node: NodeId) -> impl Iterator<Item = NodeId> {
    graph.production_closure(&[node]).into_iter().filter(move |id| *id != node)
}

/// Operation kind dispatched through the workspace executor.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum WorkspaceOperation {
    Check,
    Build,
    Test,
    Bench,
    Doc,
}

/// Summary of a completed workspace command execution.
#[derive(Clone, Debug, Default)]
pub struct WorkspaceExecutionSummary {
    pub members_processed: usize,
    pub libraries_built: usize,
    pub failures: Vec<(String, String)>,
}

/// Shared scheduler managing multi-root workspace compilation.
pub struct WorkspaceBuildExecutor<'a> {
    pub toolchain: &'a Toolchain,
    pub graph: Arc<ResolvedPackageGraph>,
    pub realized: RealizedPackageMap,
    pub workspace: &'a Workspace,
    pub jobs: usize,
    pub output_dir: PathBuf,
}

impl<'a> WorkspaceBuildExecutor<'a> {
    /// Creates a new workspace build executor.
    pub fn new(
        toolchain: &'a Toolchain,
        graph: Arc<ResolvedPackageGraph>,
        realized: RealizedPackageMap,
        workspace: &'a Workspace,
        jobs: usize,
        output_dir: PathBuf,
    ) -> Self {
        let actual_jobs = if jobs == 0 {
            std::thread::available_parallelism().map(|n| n.get()).unwrap_or(4)
        } else {
            jobs
        };
        Self {
            toolchain,
            graph,
            realized,
            workspace,
            jobs: actual_jobs,
            output_dir,
        }
    }

    /// Computes the union of required library `NodeId`s across `members` for `op`.
    pub fn compute_required_libraries(&self, members: &[WorkspaceMemberId], op: WorkspaceOperation) -> Vec<NodeId> {
        Self::compute_required_libraries_for_graph(&self.graph, members, op)
    }

    /// Computes the union of required library `NodeId`s across `members` for `op` directly from a graph.
    pub fn compute_required_libraries_for_graph(graph: &ResolvedPackageGraph, members: &[WorkspaceMemberId], op: WorkspaceOperation) -> Vec<NodeId> {
        let mut required = HashSet::new();

        for &m_id in members {
            let root_id = graph.member_roots[&m_id];
            match op {
                WorkspaceOperation::Check | WorkspaceOperation::Build | WorkspaceOperation::Doc => {
                    let closure = graph.production_closure(&[root_id]);
                    for id in closure {
                        if id != root_id {
                            required.insert(id);
                        }
                    }
                }
                WorkspaceOperation::Test | WorkspaceOperation::Bench => {
                    let closure = graph.dev_overlay_closure(root_id);
                    for id in closure {
                        if id != root_id {
                            required.insert(id);
                        }
                    }
                }
            }
        }

        graph.normal_topo_order.iter().copied().filter(|id| required.contains(id)).collect()
    }

    /// Compiles all required libraries sequentially or in bounded parallel jobs,
    /// ensuring each library `NodeId` is compiled at most once.
    pub fn compile_libraries(&self, library_nodes: &[NodeId]) -> Result<BTreeMap<NodeId, BuiltPackage>, crate::cli::ArchonError> {
        let project_graph = ProjectGraph::from_resolved((*self.graph).clone());
        if self.jobs <= 1 || library_nodes.len() <= 1 {
            let mut built: BTreeMap<NodeId, BuiltPackage> = BTreeMap::new();
            for &node_id in library_nodes {
                if built.contains_key(&node_id) {
                    continue;
                }
                self.realized.get(node_id).expect("all required libraries must be realized");
                let mut builder = Builder::new(self.toolchain, &project_graph, self.output_dir.clone());
                for id in library_prerequisites(&self.graph, node_id) {
                    builder.inject_built_package(id.index(), built[&id].clone());
                }
                let origin = package_origin(&project_graph.nodes[node_id.index()]);
                let built_pkg = builder.build_single_library(node_id.index(), origin).map_err(crate::cli::ArchonError::Build)?;
                built.insert(node_id, built_pkg);
            }
            return Ok(built);
        }

        let required: BTreeSet<NodeId> = library_nodes.iter().copied().collect();
        let mut pending_deps: BTreeMap<NodeId, usize> = BTreeMap::new();
        let mut dependents: BTreeMap<NodeId, Vec<NodeId>> = BTreeMap::new();
        let mut ready = VecDeque::new();

        for &node_id in library_nodes {
            if pending_deps.contains_key(&node_id) {
                continue;
            }
            self.realized.get(node_id).expect("all required libraries must be realized");
            let deps: BTreeSet<NodeId> = self.graph.nodes[node_id.index()]
                .edges
                .iter()
                .map(|edge| edge.target)
                .filter(|target| *target != node_id && required.contains(target))
                .collect();
            for dep in &deps {
                dependents.entry(*dep).or_default().push(node_id);
            }
            if deps.is_empty() {
                ready.push_back(node_id);
            }
            pending_deps.insert(node_id, deps.len());
        }

        struct DagState {
            ready: VecDeque<NodeId>,
            pending_deps: BTreeMap<NodeId, usize>,
            dependents: BTreeMap<NodeId, Vec<NodeId>>,
            built: BTreeMap<NodeId, BuiltPackage>,
            in_flight: usize,
            failure: Option<crate::cli::ArchonError>,
        }

        let state = Mutex::new(DagState {
            ready,
            pending_deps,
            dependents,
            built: BTreeMap::new(),
            in_flight: 0,
            failure: None,
        });
        let condvar = Condvar::new();
        let worker_count = self.jobs.min(required.len()).max(1);

        #[cfg(feature = "perf-observability")]
        let scheduler_perf = telos_observability::PerfContext::current_thread();
        std::thread::scope(|scope| {
            for _ in 0..worker_count {
                let state = &state;
                let condvar = &condvar;
                let project_graph = &project_graph;
                let executor = self;
                #[cfg(feature = "perf-observability")]
                let worker_perf = scheduler_perf.clone();
                std::thread::Builder::new()
                    .name("archon-build-worker".into())
                    .stack_size(32 * 1024 * 1024)
                    .spawn_scoped(scope, move || {
                        #[cfg(feature = "perf-observability")]
                        let _perf_guard = worker_perf.install_current_thread();
                        loop {
                            let node_id = {
                                let mut guard = state.lock().unwrap();
                                while guard.failure.is_none() && guard.ready.is_empty() && guard.in_flight > 0 {
                                    guard = condvar.wait(guard).unwrap();
                                }
                                if guard.failure.is_some() || (guard.ready.is_empty() && guard.in_flight == 0) {
                                    return;
                                }
                                let node_id = guard.ready.pop_front().unwrap();
                                guard.in_flight += 1;
                                node_id
                            };

                            let mut builder = Builder::new(executor.toolchain, project_graph, executor.output_dir.clone());
                            let prerequisites = library_prerequisites(&executor.graph, node_id);
                            {
                                let guard = state.lock().unwrap();
                                for id in prerequisites {
                                    builder.inject_built_package(id.index(), guard.built[&id].clone());
                                }
                            }
                            let origin = package_origin(&project_graph.nodes[node_id.index()]);
                            let result = builder.build_single_library(node_id.index(), origin);

                            let mut guard = state.lock().unwrap();
                            guard.in_flight -= 1;
                            match result {
                                Ok(built_pkg) => {
                                    guard.built.insert(node_id, built_pkg);
                                    let waiters = guard.dependents.remove(&node_id).unwrap_or_default();
                                    for dependent in waiters {
                                        if let Some(count) = guard.pending_deps.get_mut(&dependent) {
                                            *count = count.saturating_sub(1);
                                            if *count == 0 && guard.failure.is_none() {
                                                guard.ready.push_back(dependent);
                                            }
                                        }
                                    }
                                }
                                Err(err) => {
                                    if guard.failure.is_none() {
                                        guard.failure = Some(crate::cli::ArchonError::Build(err));
                                    }
                                }
                            }
                            condvar.notify_all();
                        }
                    })
                    .expect("spawn archon build worker");
            }
        });

        let state = state.into_inner().unwrap();
        if let Some(failure) = state.failure {
            return Err(failure);
        }
        Ok(state.built)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::graph::{ResolvedEdge, ResolvedNode, ResolvedPackageSource};
    use crate::manifest::Manifest;
    use crate::registry::PackageName;
    use telos_modules::identity::ModuleComponent;
    use telos_modules::manifest::DependencyKind;

    #[test]
    fn compute_required_libraries_respects_operation_mode() {
        // Node 0: Member A
        // Node 1: Lib B (normal dep of A)
        // Node 2: Lib C (dev dep of A)
        let manifest_a = Manifest::parse(
            r#"
[package]
name = "pkg_a"
namespace = "pkg_a"
version = "0.1.0"

[lib]
root = "pkg_a"
"#,
        )
        .unwrap();

        let node_a = ResolvedNode {
            id: NodeId(0),
            name: PackageName::new("pkg_a"),
            namespace: ModuleComponent::from_physical("pkg_a").unwrap(),
            version: semver::Version::new(0, 1, 0),
            source: ResolvedPackageSource::WorkspaceMember {
                member: WorkspaceMemberId(0),
                canonical_root: PathBuf::from("/pkg_a"),
            },
            manifest: Some(manifest_a),
            physical_root: Some(PathBuf::from("/pkg_a")),
            edges: vec![
                ResolvedEdge {
                    target: NodeId(1),
                    alias: ModuleComponent::from_physical("pkg_b").unwrap(),
                    kind: DependencyKind::Normal,
                },
                ResolvedEdge {
                    target: NodeId(2),
                    alias: ModuleComponent::from_physical("pkg_c").unwrap(),
                    kind: DependencyKind::Dev,
                },
            ],
            reverse_edges: vec![],
        };

        let node_b = ResolvedNode {
            id: NodeId(1),
            name: PackageName::new("pkg_b"),
            namespace: ModuleComponent::from_physical("pkg_b").unwrap(),
            version: semver::Version::new(0, 1, 0),
            source: ResolvedPackageSource::WorkspaceMember {
                member: WorkspaceMemberId(1),
                canonical_root: PathBuf::from("/pkg_b"),
            },
            manifest: None,
            physical_root: Some(PathBuf::from("/pkg_b")),
            edges: vec![],
            reverse_edges: vec![],
        };

        let node_c = ResolvedNode {
            id: NodeId(2),
            name: PackageName::new("pkg_c"),
            namespace: ModuleComponent::from_physical("pkg_c").unwrap(),
            version: semver::Version::new(0, 1, 0),
            source: ResolvedPackageSource::WorkspaceMember {
                member: WorkspaceMemberId(2),
                canonical_root: PathBuf::from("/pkg_c"),
            },
            manifest: None,
            physical_root: Some(PathBuf::from("/pkg_c")),
            edges: vec![],
            reverse_edges: vec![],
        };

        let graph = Arc::new(ResolvedPackageGraph {
            nodes: vec![node_a, node_b, node_c],
            member_roots: BTreeMap::from([
                (WorkspaceMemberId(0), NodeId(0)),
                (WorkspaceMemberId(1), NodeId(1)),
                (WorkspaceMemberId(2), NodeId(2)),
            ]),
            standalone_root: None,
            by_package: BTreeMap::from([
                (PackageName::new("pkg_a"), NodeId(0)),
                (PackageName::new("pkg_b"), NodeId(1)),
                (PackageName::new("pkg_c"), NodeId(2)),
            ]),
            normal_topo_order: vec![NodeId(1), NodeId(2), NodeId(0)],
        });

        assert_eq!(library_prerequisites(&graph, NodeId(0)).collect::<Vec<_>>(), vec![NodeId(1)]);
        assert!(library_prerequisites(&graph, NodeId(2)).next().is_none());

        // Build/Check op: should ONLY require pkg_b (normal dependency)
        let build_libs = WorkspaceBuildExecutor::compute_required_libraries_for_graph(&graph, &[WorkspaceMemberId(0)], WorkspaceOperation::Build);
        assert_eq!(build_libs, vec![NodeId(1)]);

        // Test op: should require pkg_b AND pkg_c (dev dependency)
        let test_libs = WorkspaceBuildExecutor::compute_required_libraries_for_graph(&graph, &[WorkspaceMemberId(0)], WorkspaceOperation::Test);
        assert_eq!(test_libs, vec![NodeId(1), NodeId(2)]);
    }
}
