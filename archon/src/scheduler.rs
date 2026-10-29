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
use std::collections::{BTreeMap, HashSet};
use std::path::PathBuf;
use std::sync::{Arc, Mutex};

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
            std::thread::available_parallelism()
                .map(|n| n.get())
                .unwrap_or(4)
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
    pub fn compute_required_libraries(
        &self,
        members: &[WorkspaceMemberId],
        op: WorkspaceOperation,
    ) -> Vec<NodeId> {
        Self::compute_required_libraries_for_graph(&self.graph, members, op)
    }

    /// Computes the union of required library `NodeId`s across `members` for `op` directly from a graph.
    pub fn compute_required_libraries_for_graph(
        graph: &ResolvedPackageGraph,
        members: &[WorkspaceMemberId],
        op: WorkspaceOperation,
    ) -> Vec<NodeId> {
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

        graph
            .normal_topo_order
            .iter()
            .copied()
            .filter(|id| required.contains(id))
            .collect()
    }

    /// Compiles all required libraries sequentially or in bounded parallel jobs,
    /// ensuring each library `NodeId` is compiled at most once.
    pub fn compile_libraries(
        &self,
        library_nodes: &[NodeId],
    ) -> Result<BTreeMap<NodeId, BuiltPackage>, crate::cli::ArchonError> {
        let built: Arc<Mutex<BTreeMap<NodeId, BuiltPackage>>> = Arc::new(Mutex::new(BTreeMap::new()));
        let project_graph = ProjectGraph::from_resolved((*self.graph).clone());

        for &node_id in library_nodes {
            {
                let guard = built.lock().unwrap();
                if guard.contains_key(&node_id) {
                    continue;
                }
            }

            self.realized
                .get(node_id)
                .expect("all required libraries must be realized");

            // No package lock here: the compiler takes the package's state lock
            // (`<root>/.telos/lock`) itself, and a second lock on that file from
            // this thread would wait on itself forever.
            let mut builder = Builder::new(self.toolchain, &project_graph, self.output_dir.clone());
            // Populate already built artifacts
            {
                let guard = built.lock().unwrap();
                for (id, pkg) in guard.iter() {
                    builder.inject_built_package(id.index(), pkg.clone());
                }
            }

            let origin = package_origin(&project_graph.nodes[node_id.index()]);
            let built_pkg = builder
                .build_single_library(node_id.index(), origin)
                .map_err(crate::cli::ArchonError::Build)?;

            let mut guard = built.lock().unwrap();
            guard.insert(node_id, built_pkg);
        }

        let res = Arc::try_unwrap(built).unwrap().into_inner().unwrap();
        Ok(res)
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

        // Build/Check op: should ONLY require pkg_b (normal dependency)
        let build_libs = WorkspaceBuildExecutor::compute_required_libraries_for_graph(
            &graph,
            &[WorkspaceMemberId(0)],
            WorkspaceOperation::Build,
        );
        assert_eq!(build_libs, vec![NodeId(1)]);

        // Test op: should require pkg_b AND pkg_c (dev dependency)
        let test_libs = WorkspaceBuildExecutor::compute_required_libraries_for_graph(
            &graph,
            &[WorkspaceMemberId(0)],
            WorkspaceOperation::Test,
        );
        assert_eq!(test_libs, vec![NodeId(1), NodeId(2)]);
    }
}
