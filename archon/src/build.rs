//! Project graph loading, plan construction, and build orchestration.
//!
//! Archon resolves path dependencies into an exact package graph, builds
//! each dependency to an artifact in dependency order, and then hands the
//! compiler a [`ResolvedBuildPlan`] in which every dependency is an artifact.
//! The compiler never learns that a path or a manifest was involved.

use crate::manifest::{DependencySpec, Manifest, ManifestError, TargetKind};
use crate::target::SelectedBuildTarget;
use crate::toolchain::Toolchain;
use phalcom_compiler_artifact::digest::ArtifactDigest;
use phalcom_core::compiler::attributes::CompileMode;
use phalcom_core::modules::canonical_artifact::TeloscArtifactError;
use phalcom_core::modules::write_full_package_telosc;
use phalcom_core::toolchain::{
    BuildAction, BuildRequest, DependencyKind, OutputRequest, PackageOrigin, PlanExecutionError, PlanProjectId, PlanValidationError, ProjectInputAuthority,
    ResolvedArtifactAuthority, ResolvedBuildPlan, ResolvedCompilationConfiguration, ResolvedDependencyEdge, ResolvedPackageIdentity, ResolvedProjectNode,
    ResolvedSourceAuthority, SelectedTarget, UniverseAuthority, ValidatedBuildPlan, check_package, emit_executable, freeze_package_artifact,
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
    /// A development overlay would import the package under test and a dependency under one alias.
    #[error("`{package}` imports the package under test as `{alias}`, which a dependency also uses")]
    OverlayAliasConflict {
        /// Package whose targets are being built.
        package: String,
        /// The colliding alias.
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
    /// Development dependency edges; resolved for the root package only,
    /// because a dependency's own development world is never built.
    pub dev_dependencies: Vec<(ModuleComponent, usize)>,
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
    /// Production dependencies are followed transitively; development
    /// dependencies only for the root, since only the root's development
    /// targets are ever built. Registry dependencies are a clear error rather
    /// than being reinterpreted as paths.
    ///
    /// # Errors
    ///
    /// Fails on unreadable or invalid manifests, cycles, and registry dependencies.
    pub fn load(manifest_path: &Path) -> Result<Self, BuildError> {
        let mut graph = Self { nodes: Vec::new() };
        let mut positions = BTreeMap::new();
        let mut stack = Vec::new();
        graph.visit(manifest_path, &mut positions, &mut stack, true)?;
        Ok(graph)
    }

    fn visit(&mut self, manifest_path: &Path, positions: &mut BTreeMap<PathBuf, usize>, stack: &mut Vec<PathBuf>, is_root: bool) -> Result<usize, BuildError> {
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
        let dependencies = self.resolve_dependencies(&manifest, &root_dir, &manifest.dependencies, positions, stack)?;
        let dev_dependencies = if is_root {
            self.resolve_dependencies(&manifest, &root_dir, &manifest.dev_dependencies, positions, stack)?
        } else {
            Vec::new()
        };
        stack.pop();
        let position = self.nodes.len();
        self.nodes.push(GraphNode {
            root_dir: root_dir.clone(),
            manifest,
            dependencies,
            dev_dependencies,
        });
        positions.insert(root_dir, position);
        Ok(position)
    }

    /// Resolves one dependency table of `manifest` to graph positions.
    fn resolve_dependencies(
        &mut self,
        manifest: &Manifest,
        root_dir: &Path,
        table: &BTreeMap<ModuleComponent, DependencySpec>,
        positions: &mut BTreeMap<PathBuf, usize>,
        stack: &mut Vec<PathBuf>,
    ) -> Result<Vec<(ModuleComponent, usize)>, BuildError> {
        let mut resolved = Vec::new();
        for (alias, spec) in table {
            match spec {
                DependencySpec::Path { path } => {
                    let location = if path.is_absolute() { path.clone() } else { root_dir.join(path) };
                    let position = self.visit(&location.join(crate::discovery::MANIFEST_NAME), positions, stack, false)?;
                    if self.nodes[position].manifest.lib.is_none() {
                        return Err(BuildError::DependencyWithoutLibrary {
                            package: manifest.package.name.clone(),
                            alias: alias.to_string(),
                        });
                    }
                    resolved.push((alias.clone(), position));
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
        Ok(resolved)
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

/// The root node of a plan before its dependency closure is attached.
struct RootShape {
    package: ResolvedPackageIdentity,
    input: ProjectInputAuthority,
    /// `(import alias, graph position, kind)` of the root's direct dependencies.
    edges: Vec<(ModuleComponent, usize, DependencyKind)>,
}

/// Source directory below the package root of a development target kind.
fn overlay_directory(kind: TargetKind) -> &'static str {
    match kind {
        TargetKind::Test => "tests",
        TargetKind::Example => "examples",
        TargetKind::Bench => "benches",
        TargetKind::Bin | TargetKind::Lib => unreachable!("only development targets are built as overlays"),
    }
}

/// Graph positions the root of an overlay plan imports directly: the package under test, its dependencies, and its development dependencies.
fn plan_dependencies(node: &GraphNode, root: usize) -> Vec<usize> {
    let own = node.manifest.lib.is_some().then_some(root);
    own.into_iter().chain(node.dependencies.iter().chain(&node.dev_dependencies).map(|(_, position)| *position)).collect()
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

    /// Closure of `targets` themselves plus everything they depend on, ascending.
    fn closure_of(&self, targets: impl IntoIterator<Item = usize>) -> BTreeSet<usize> {
        let mut seen = BTreeSet::new();
        for target in targets {
            seen.insert(target);
            seen.extend(self.closure(target));
        }
        seen
    }

    /// The compiler plan rooted at `position`, with every dependency an artifact.
    ///
    /// All of `position`'s dependencies must already be built.
    fn plan(&self, position: usize, action: BuildAction, target: &SelectedBuildTarget, outputs: OutputRequest, origin: PackageOrigin) -> ResolvedBuildPlan {
        let node = &self.graph.nodes[position];
        let root = RootShape {
            package: identity(&node.manifest, origin),
            input: ProjectInputAuthority::Source(ResolvedSourceAuthority {
                source_root: node.root_dir.join(SOURCE_DIRECTORY),
                entry: target.entry.clone(),
            }),
            edges: node.dependencies.iter().map(|(alias, dependency)| (alias.clone(), *dependency, DependencyKind::Normal)).collect(),
        };
        self.assemble(root, action, target, outputs)
    }

    /// The plan for a development target of the root package.
    ///
    /// The root of the plan is the overlay (`<ns>_tests`, ...) realized from
    /// its own source directory. The package under test is an ordinary
    /// artifact dependency imported under its namespace, so tests see the
    /// library surface only, next to the package's dependencies and its
    /// development dependencies. Everything it imports must already be built.
    fn overlay_plan(&self, action: BuildAction, target: &SelectedBuildTarget, outputs: OutputRequest) -> Result<ResolvedBuildPlan, BuildError> {
        let root = self.graph.root();
        let node = &self.graph.nodes[root];
        let package = &node.manifest.package;
        let mut edges = Vec::new();
        if node.manifest.lib.is_some() {
            if node.dependencies.iter().chain(&node.dev_dependencies).any(|(alias, _)| alias == &package.namespace) {
                return Err(BuildError::OverlayAliasConflict {
                    package: package.name.clone(),
                    alias: package.namespace.to_string(),
                });
            }
            edges.push((package.namespace.clone(), root, DependencyKind::Normal));
        }
        edges.extend(node.dependencies.iter().map(|(alias, dependency)| (alias.clone(), *dependency, DependencyKind::Normal)));
        edges.extend(node.dev_dependencies.iter().map(|(alias, dependency)| (alias.clone(), *dependency, DependencyKind::Dev)));
        let directory = overlay_directory(target.id.kind);
        let shape = RootShape {
            package: ResolvedPackageIdentity {
                // The compiler requires a package name that is itself a valid
                // namespace, so the overlay is named for its module world.
                name: target.entry_namespace.to_string(),
                namespace: target.entry_namespace.clone(),
                version: package.version.to_string(),
                origin: PackageOrigin::Workspace,
            },
            input: ProjectInputAuthority::Source(ResolvedSourceAuthority {
                source_root: node.root_dir.join(directory),
                entry: target.entry.clone(),
            }),
            edges,
        };
        Ok(self.assemble(shape, action, target, outputs))
    }

    /// Assembles a plan from a root shape; every package the shape reaches is an artifact.
    fn assemble(&self, root: RootShape, action: BuildAction, target: &SelectedBuildTarget, outputs: OutputRequest) -> ResolvedBuildPlan {
        let dependencies = self.closure_of(root.edges.iter().map(|(_, dependency, _)| *dependency));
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
            package: root.package,
            input: root.input,
            dependencies: root
                .edges
                .iter()
                .map(|(alias, dependency, kind)| ResolvedDependencyEdge {
                    alias: alias.clone(),
                    target: ids[dependency],
                    kind: *kind,
                })
                .collect(),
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

    /// Builds the library artifact of every package in `positions`, dependencies first.
    fn build_libraries(&mut self, positions: BTreeSet<usize>, root_origin: PackageOrigin) -> Result<(), BuildError> {
        let root = self.graph.root();
        for position in positions {
            if self.built.contains_key(&position) {
                continue;
            }
            // The set is ascending and the graph is stored dependencies-first,
            // so everything a node needs is already built when it is reached.
            let node = &self.graph.nodes[position];
            let target = crate::target::library_target(&node.manifest).expect("graph loading requires dependencies to declare a library");
            let destination = self.artifact_path(&node.manifest);
            let origin = if position == root { root_origin.clone() } else { PackageOrigin::Path };
            let built = self.freeze(position, BuildAction::Build, &target, destination, origin)?;
            self.built.insert(position, built);
        }
        Ok(())
    }

    /// Builds every dependency of the root, dependencies first.
    fn build_dependencies(&mut self) -> Result<(), BuildError> {
        let root = self.graph.root();
        self.build_libraries(self.closure(root), PackageOrigin::Workspace)
    }

    /// Where the executable of a development target is written.
    ///
    /// Always apart from the production `<name>-<version>.telosc`, and keyed
    /// by target kind and name, so an overlay can never replace the package.
    pub fn executable_path(&self, target: &SelectedBuildTarget) -> PathBuf {
        let manifest = &self.graph.nodes[self.graph.root()].manifest;
        let kind = match target.id.kind {
            TargetKind::Test => "test",
            TargetKind::Example => "example",
            TargetKind::Bench => "bench",
            TargetKind::Bin | TargetKind::Lib => "bin",
        };
        self.output_dir
            .join("dev")
            .join(format!("{}-{}", manifest.package.name, manifest.package.version))
            .join(format!("{kind}-{}.telosc", target.id.name))
    }

    /// Checks or builds one development target of the root package.
    ///
    /// The package under test and its dependencies are frozen first; the
    /// overlay is then compiled against those artifacts and written as an
    /// executable.
    fn run_overlay(&mut self, request: &RootRequest) -> Result<RootOutcome, BuildError> {
        let root = self.graph.root();
        let node = &self.graph.nodes[root];
        let package = node.manifest.package.name.clone();
        let mut needed = self.closure(root);
        for (_, dependency) in &node.dev_dependencies {
            needed.insert(*dependency);
            needed.extend(self.closure(*dependency));
        }
        if node.manifest.lib.is_some() {
            needed.insert(root);
        }
        self.build_libraries(needed.clone(), PackageOrigin::Workspace)?;
        let compile = |error| BuildError::Compile { package: package.clone(), error };
        if request.action == BuildAction::Check {
            let plan = ValidatedBuildPlan::new(self.overlay_plan(BuildAction::Check, &request.target, OutputRequest::CheckOnly)?)?;
            check_package(&plan, &self.toolchain.universe, &self.toolchain.limits).map_err(compile)?;
            return Ok(RootOutcome { artifact: None, dependency_artifacts: Vec::new() });
        }
        let destination = self.executable_path(&request.target);
        let plan = ValidatedBuildPlan::new(self.overlay_plan(request.action, &request.target, OutputRequest::EmitExecutable { executable: destination.clone() })?)?;
        let built = emit_executable(&plan, &self.toolchain.universe, &self.toolchain.limits).map_err(compile)?;
        let dependency_artifacts = self.closure_of(plan_dependencies(&self.graph.nodes[root], root)).iter().map(|position| self.built[position].artifact.clone()).collect::<Vec<_>>();
        let dependency_bytes = dependency_artifacts
            .iter()
            .map(|artifact| std::fs::read(artifact).map_err(|error| BuildError::Read { path: artifact.clone(), error: error.to_string() }))
            .collect::<Result<Vec<_>, _>>()?;
        if let Some(parent) = destination.parent() {
            std::fs::create_dir_all(parent).map_err(|error| BuildError::Write { path: parent.to_path_buf(), error: error.to_string() })?;
        }
        write_full_package_telosc(&destination, &self.toolchain.universe, &dependency_bytes, &built)
            .map_err(|error: TeloscArtifactError| compile(PlanExecutionError::Build(error)))?;
        Ok(RootOutcome {
            artifact: Some(destination),
            dependency_artifacts,
        })
    }

    /// Acts on the root package: checks it, freezes its artifact, or builds a development target.
    ///
    /// # Errors
    ///
    /// Fails when a dependency or the root cannot be built or checked.
    pub fn run(&mut self, request: &RootRequest) -> Result<RootOutcome, BuildError> {
        if request.target.requested.is_development() {
            return self.run_overlay(request);
        }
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
