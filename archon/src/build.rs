//! Project graph loading, plan construction, and build orchestration.
//!
//! Archon resolves path dependencies into an exact package graph, builds
//! each dependency to an artifact in dependency order, and then hands the
//! compiler a [`ResolvedBuildPlan`] in which every dependency is an artifact.
//! The compiler never learns that a path or a manifest was involved.

use crate::manifest::{DependencySpec, Manifest, ManifestError};
use crate::target::SelectedBuildTarget;
use crate::toolchain::Toolchain;
use phalcom_compiler_artifact::digest::ArtifactDigest;
use phalcom_core::compiler::attributes::CompileMode;
use phalcom_core::modules::canonical_artifact::TeloscArtifactError;
use phalcom_core::modules::write_full_package_telosc;
use phalcom_core::toolchain::{
    BuildAction, BuildRequest, DependencyKind, OutputRequest, PackageOrigin, PlanExecutionError, PlanProjectId, PlanValidationError, ProjectInputAuthority,
    ResolvedArtifactAuthority, ResolvedBuildPlan, ResolvedCompilationConfiguration, ResolvedDependencyEdge, ResolvedPackageIdentity, ResolvedProjectNode,
    ResolvedSourceAuthority, SelectedTarget, UniverseAuthority, ValidatedBuildPlan, check_package, freeze_package_artifact,
};
use phalcom_modules::ModuleComponent;
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use thiserror::Error;

/// Directory below a package root that holds its sources.
pub const SOURCE_DIRECTORY: &str = "src";

/// Why a project graph could not be resolved or built.
#[derive(Debug, Error)]
pub enum BuildError {
    /// A manifest or dependency path could not be read.
    #[error("cannot read {path}: {error}")]
    Read {
        /// The path.
        path: PathBuf,
        /// Underlying failure.
        error: String,
    },
    /// A manifest is invalid.
    #[error("{path}: {error}")]
    Manifest {
        /// The manifest.
        path: PathBuf,
        /// What is wrong with it.
        error: ManifestError,
    },
    /// A registry dependency was declared but registry resolution is not available.
    #[error("dependency `{alias}` of `{package}` requires registry package `{registry_package}`; registry resolution is not available yet")]
    RegistryUnavailable {
        /// Depending package.
        package: String,
        /// Import alias.
        alias: String,
        /// Registry package requested.
        registry_package: String,
    },
    /// Path dependencies form a cycle.
    #[error("dependency cycle: {0}")]
    Cycle(String),
    /// A dependency has no library to import.
    #[error("dependency `{alias}` of `{package}` has no `[lib]` to import")]
    DependencyWithoutLibrary {
        /// Depending package.
        package: String,
        /// Import alias.
        alias: String,
    },
    /// The assembled plan was not a consistent authority graph.
    #[error(transparent)]
    Plan(#[from] PlanValidationError),
    /// The compiler rejected the plan or the package.
    #[error("{package}: {error}")]
    Compile {
        /// Package being compiled.
        package: String,
        /// Compiler failure.
        error: PlanExecutionError,
    },
    /// An output could not be written.
    #[error("cannot write {path}: {error}")]
    Write {
        /// Destination.
        path: PathBuf,
        /// Underlying failure.
        error: String,
    },
}

/// One package of the resolved path graph.
#[derive(Debug)]
pub struct GraphNode {
    /// Canonical package root (the directory holding `Archon.toml`).
    pub root_dir: PathBuf,
    /// The validated manifest.
    pub manifest: Manifest,
    /// Production dependency edges `(import alias, node position)`.
    pub dependencies: Vec<(ModuleComponent, usize)>,
}

/// The resolved path-dependency graph, dependencies before dependents.
#[derive(Debug)]
pub struct ProjectGraph {
    /// Nodes in dependency order; the last is the root.
    pub nodes: Vec<GraphNode>,
}

impl ProjectGraph {
    /// Position of the root package.
    pub fn root(&self) -> usize {
        self.nodes.len() - 1
    }

    /// Resolves the package at `manifest_path` and its path dependencies.
    ///
    /// Only production dependencies are followed. Registry dependencies are a
    /// clear error rather than being reinterpreted as paths.
    ///
    /// # Errors
    ///
    /// Fails on unreadable or invalid manifests, cycles, and registry dependencies.
    pub fn load(manifest_path: &Path) -> Result<Self, BuildError> {
        let mut graph = Self { nodes: Vec::new() };
        let mut positions = BTreeMap::new();
        let mut stack = Vec::new();
        graph.visit(manifest_path, &mut positions, &mut stack)?;
        Ok(graph)
    }

    fn visit(&mut self, manifest_path: &Path, positions: &mut BTreeMap<PathBuf, usize>, stack: &mut Vec<PathBuf>) -> Result<usize, BuildError> {
        let canonical = manifest_path.canonicalize().map_err(|error| BuildError::Read {
            path: manifest_path.to_path_buf(),
            error: error.to_string(),
        })?;
        let root_dir = canonical.parent().expect("a manifest file has a parent directory").to_path_buf();
        if let Some(position) = positions.get(&root_dir) {
            return Ok(*position);
        }
        if let Some(start) = stack.iter().position(|visiting| visiting == &root_dir) {
            let chain = stack[start..].iter().chain(std::iter::once(&root_dir)).map(|path| path.display().to_string()).collect::<Vec<_>>();
            return Err(BuildError::Cycle(chain.join(" -> ")));
        }
        let text = std::fs::read_to_string(&canonical).map_err(|error| BuildError::Read {
            path: canonical.clone(),
            error: error.to_string(),
        })?;
        let manifest = Manifest::parse(&text).map_err(|error| BuildError::Manifest {
            path: canonical.clone(),
            error,
        })?;
        stack.push(root_dir.clone());
        let mut dependencies = Vec::new();
        for (alias, spec) in &manifest.dependencies {
            match spec {
                DependencySpec::Path { path } => {
                    let location = if path.is_absolute() { path.clone() } else { root_dir.join(path) };
                    let position = self.visit(&location.join(crate::discovery::MANIFEST_NAME), positions, stack)?;
                    if self.nodes[position].manifest.lib.is_none() {
                        return Err(BuildError::DependencyWithoutLibrary {
                            package: manifest.package.name.clone(),
                            alias: alias.to_string(),
                        });
                    }
                    dependencies.push((alias.clone(), position));
                }
                DependencySpec::Registry { package, .. } => {
                    return Err(BuildError::RegistryUnavailable {
                        package: manifest.package.name.clone(),
                        alias: alias.to_string(),
                        registry_package: package.clone(),
                    });
                }
            }
        }
        stack.pop();
        let position = self.nodes.len();
        self.nodes.push(GraphNode { root_dir: root_dir.clone(), manifest, dependencies });
        positions.insert(root_dir, position);
        Ok(position)
    }
}

/// A dependency frozen to an artifact on disk.
#[derive(Clone, Debug)]
pub struct BuiltPackage {
    /// Where the artifact was written.
    pub artifact: PathBuf,
    /// Its authenticated digest.
    pub digest: ArtifactDigest,
}

/// What the caller wants done with the root package.
pub struct RootRequest {
    /// Check, build, or run.
    pub action: BuildAction,
    /// The exact selected target.
    pub target: SelectedBuildTarget,
}

/// The result of acting on the root package.
pub struct RootOutcome {
    /// The root artifact when one was frozen.
    pub artifact: Option<PathBuf>,
    /// Every artifact needed to load the root (dependencies, transitively), in plan order.
    pub dependency_artifacts: Vec<PathBuf>,
}

/// Builds a project graph under one toolchain.
pub struct Builder<'a> {
    toolchain: &'a Toolchain,
    graph: &'a ProjectGraph,
    output_dir: PathBuf,
    built: BTreeMap<usize, BuiltPackage>,
}

fn identity(manifest: &Manifest, origin: PackageOrigin) -> ResolvedPackageIdentity {
    ResolvedPackageIdentity {
        name: manifest.package.name.clone(),
        namespace: manifest.package.namespace.clone(),
        version: manifest.package.version.to_string(),
        origin,
    }
}

impl<'a> Builder<'a> {
    /// A builder writing artifacts below `output_dir`.
    pub fn new(toolchain: &'a Toolchain, graph: &'a ProjectGraph, output_dir: PathBuf) -> Self {
        Self {
            toolchain,
            graph,
            output_dir,
            built: BTreeMap::new(),
        }
    }

    /// Positions of `position`'s transitive dependencies, ascending (deterministic).
    fn closure(&self, position: usize) -> BTreeSet<usize> {
        let mut seen = BTreeSet::new();
        let mut pending = vec![position];
        while let Some(next) = pending.pop() {
            for (_, dependency) in &self.graph.nodes[next].dependencies {
                if seen.insert(*dependency) {
                    pending.push(*dependency);
                }
            }
        }
        seen
    }

    /// The compiler plan rooted at `position`, with every dependency an artifact.
    ///
    /// All of `position`'s dependencies must already be built.
    fn plan(&self, position: usize, action: BuildAction, target: &SelectedBuildTarget, outputs: OutputRequest, origin: PackageOrigin) -> ResolvedBuildPlan {
        let node = &self.graph.nodes[position];
        let dependencies = self.closure(position);
        let ids = dependencies
            .iter()
            .enumerate()
            .map(|(index, graph_position)| (*graph_position, PlanProjectId::new(u32::try_from(index + 1).expect("graph size fits u32"))))
            .collect::<BTreeMap<_, _>>();
        let edges = |node: &GraphNode| {
            node.dependencies
                .iter()
                .map(|(alias, dependency)| ResolvedDependencyEdge {
                    alias: alias.clone(),
                    target: ids[dependency],
                    kind: DependencyKind::Normal,
                })
                .collect::<Vec<_>>()
        };
        let root_id = PlanProjectId::new(0);
        let mut projects = vec![ResolvedProjectNode {
            id: root_id,
            package: identity(&node.manifest, origin),
            input: ProjectInputAuthority::Source(ResolvedSourceAuthority {
                source_root: node.root_dir.join(SOURCE_DIRECTORY),
                entry: target.entry.clone(),
            }),
            dependencies: edges(node),
        }];
        for graph_position in &dependencies {
            let dependency = &self.graph.nodes[*graph_position];
            let built = &self.built[graph_position];
            projects.push(ResolvedProjectNode {
                id: ids[graph_position],
                package: identity(&dependency.manifest, PackageOrigin::Path),
                input: ProjectInputAuthority::Artifact(ResolvedArtifactAuthority {
                    path: built.artifact.clone(),
                    digest: built.digest,
                    authorized_name: dependency.manifest.package.name.clone(),
                    authorized_version: dependency.manifest.package.version.to_string(),
                }),
                dependencies: edges(dependency),
            });
        }
        ResolvedBuildPlan {
            toolchain: self.toolchain.authority.clone(),
            universe: UniverseAuthority::Artifact(self.toolchain.universe_authority.clone()),
            root: root_id,
            projects,
            request: BuildRequest {
                action,
                target: SelectedTarget {
                    owner: root_id,
                    target: target.requested.clone(),
                    entry: Some(target.entry.clone()),
                },
            },
            configuration: ResolvedCompilationConfiguration { compile_mode: CompileMode::Debug },
            outputs,
        }
    }

    fn artifact_path(&self, manifest: &Manifest) -> PathBuf {
        self.output_dir.join(format!("{}-{}.telosc", manifest.package.name, manifest.package.version))
    }

    /// Freezes `position` to `destination` and returns the artifact record.
    fn freeze(&self, position: usize, action: BuildAction, target: &SelectedBuildTarget, destination: PathBuf, origin: PackageOrigin) -> Result<BuiltPackage, BuildError> {
        let package = self.graph.nodes[position].manifest.package.name.clone();
        let plan = ValidatedBuildPlan::new(self.plan(position, action, target, OutputRequest::FreezePackageArtifact { artifact: destination.clone() }, origin))?;
        let compile = |error| BuildError::Compile { package: package.clone(), error };
        let built = freeze_package_artifact(&plan, &self.toolchain.universe, &self.toolchain.limits).map_err(compile)?;
        let dependency_bytes = self
            .closure(position)
            .iter()
            .map(|dependency| {
                let artifact = &self.built[dependency].artifact;
                std::fs::read(artifact).map_err(|error| BuildError::Read { path: artifact.clone(), error: error.to_string() })
            })
            .collect::<Result<Vec<_>, _>>()?;
        if let Some(parent) = destination.parent() {
            std::fs::create_dir_all(parent).map_err(|error| BuildError::Write { path: parent.to_path_buf(), error: error.to_string() })?;
        }
        write_full_package_telosc(&destination, &self.toolchain.universe, &dependency_bytes, &built)
            .map_err(|error: TeloscArtifactError| compile(PlanExecutionError::Build(error)))?;
        Ok(BuiltPackage {
            artifact: destination,
            digest: ArtifactDigest(built.summary.artifact_digest),
        })
    }

    /// Builds every dependency of the root, dependencies first.
    fn build_dependencies(&mut self) -> Result<(), BuildError> {
        let root = self.graph.root();
        for position in self.closure(root) {
            // `closure` is ascending and the graph is stored dependencies-first,
            // so everything a node needs is already built when it is reached.
            let node = &self.graph.nodes[position];
            let target = crate::target::library_target(&node.manifest).expect("graph loading requires dependencies to declare a library");
            let destination = self.artifact_path(&node.manifest);
            let built = self.freeze(position, BuildAction::Build, &target, destination, PackageOrigin::Path)?;
            self.built.insert(position, built);
        }
        Ok(())
    }

    /// Acts on the root package: checks it, or freezes its artifact.
    ///
    /// # Errors
    ///
    /// Fails when a dependency or the root cannot be built or checked.
    pub fn run(&mut self, request: &RootRequest) -> Result<RootOutcome, BuildError> {
        self.build_dependencies()?;
        let root = self.graph.root();
        let package = self.graph.nodes[root].manifest.package.name.clone();
        let dependency_artifacts = self.closure(root).iter().map(|position| self.built[position].artifact.clone()).collect();
        let artifact = match request.action {
            BuildAction::Check => {
                let plan = ValidatedBuildPlan::new(self.plan(root, BuildAction::Check, &request.target, OutputRequest::CheckOnly, PackageOrigin::Workspace))?;
                check_package(&plan, &self.toolchain.universe, &self.toolchain.limits).map_err(|error| BuildError::Compile { package, error })?;
                None
            }
            action => {
                let destination = self.artifact_path(&self.graph.nodes[root].manifest);
                Some(self.freeze(root, action, &request.target, destination, PackageOrigin::Workspace)?.artifact)
            }
        };
        Ok(RootOutcome { artifact, dependency_artifacts })
    }
}
