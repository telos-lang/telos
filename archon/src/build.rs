//! Project graph loading, plan construction, and build orchestration.
//!
//! Archon resolves path dependencies into an exact package graph, builds
//! each dependency to an artifact in dependency order, and then hands the
//! compiler a [`ResolvedBuildPlan`] in which every dependency is an artifact.
//! The compiler never learns that a path or a manifest was involved.

mod retained;
pub use retained::{ResidentToolchain, StandaloneCheck};

pub use crate::graph::ProjectGraph;
use crate::graph::{GraphNode, ResolvedPackageSource};
use crate::manifest::{Manifest, ManifestError, TargetKind, World};
use crate::target::{SelectedBuildTarget, TargetError};
use crate::toolchain::Toolchain;
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use telos_compiler_artifact::container::TeloscContainerView;
use telos_compiler_artifact::digest::ArtifactDigest;
use telos_core::compiler::attributes::CompileMode;
use telos_core::modules::canonical_artifact::TeloscArtifactError;
use telos_core::modules::{PackageBuildOptions, PackageCompilerImage, PackageDocumentation};
use telos_core::toolchain::{
    BuildAction, BuildRequest, DependencyKind, OutputRequest, PackageOrigin, PlanExecutionError, PlanProjectId, PlanValidationError, ProjectInputAuthority,
    ResolvedArtifactAuthority, ResolvedBuildPlan, ResolvedCompilationConfiguration, ResolvedDependencyEdge, ResolvedPackageIdentity, ResolvedProjectNode,
    ResolvedSourceAuthority, SelectedTarget, UniverseAuthority, ValidatedBuildPlan, analyze_package, build_package_artifact_incremental,
    check_package_with_state, document_package,
};
use telos_modules::ModuleComponent;
use thiserror::Error;

pub use crate::graph::{GraphIndex, ReverseDependencyEdge};
pub use crate::manifest::SOURCE_DIRECTORY;

/// Why a project graph could not be resolved or built.
#[derive(Debug, Error)]
pub enum BuildError {
    /// Documentation target selection failed.
    #[error(transparent)]
    Target(#[from] TargetError),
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
        error: Box<PlanExecutionError>,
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

pub fn package_state_dir(node: &GraphNode, output_dir: &Path) -> PathBuf {
    match &node.source {
        ResolvedPackageSource::Registry {
            registry,
            version,
            source_digest,
            ..
        } => {
            let digest_hex = format!("{:02x}", source_digest);
            output_dir
                .join("build-state")
                .join("registry")
                .join(registry.as_str())
                .join(node.manifest.package.name.as_str())
                .join(version.to_string())
                .join(digest_hex)
        }
        _ => node.root_dir.join(".telos"),
    }
}

pub(crate) fn package_origin(node: &GraphNode) -> PackageOrigin {
    match &node.source {
        ResolvedPackageSource::WorkspaceMember { .. } | ResolvedPackageSource::StandaloneRoot { .. } => PackageOrigin::Workspace,
        ResolvedPackageSource::Path { .. } => PackageOrigin::Path,
        ResolvedPackageSource::Registry { registry, source_digest, .. } => PackageOrigin::Registry {
            registry: registry.as_str().to_owned(),
            source_digest: source_digest.into_bytes(),
        },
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

#[derive(Clone, Copy)]
enum PackageProductDemand {
    Full,
    CompilerOnly,
}

/// Builds a project graph under one toolchain.
pub struct Builder<'a> {
    toolchain: &'a Toolchain,
    graph: &'a ProjectGraph,
    output_dir: PathBuf,
    built: BTreeMap<usize, BuiltPackage>,
    decodes: telos_core::toolchain::ArtifactDecodeTransaction,
}

/// The root node of a plan before its dependency closure is attached.
struct RootShape {
    package: ResolvedPackageIdentity,
    input: ProjectInputAuthority,
    /// `(import alias, graph position, kind)` of the root's direct dependencies.
    edges: Vec<(ModuleComponent, usize, DependencyKind)>,
}

/// Graph positions the root of an overlay plan imports directly: the package under test, its dependencies, and its development dependencies.
fn plan_dependencies(node: &GraphNode, root: usize) -> Vec<usize> {
    let own = node.manifest.lib.is_some().then_some(root);
    own.into_iter()
        .chain(node.dependencies.iter().chain(&node.dev_dependencies).map(|(_, position)| *position))
        .collect()
}

fn identity(manifest: &Manifest, origin: PackageOrigin) -> ResolvedPackageIdentity {
    ResolvedPackageIdentity {
        name: manifest.package.name.as_str().to_owned(),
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
            decodes: toolchain.decodes.clone(),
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
            edges: node
                .dependencies
                .iter()
                .map(|(alias, dependency)| (alias.clone(), *dependency, DependencyKind::Normal))
                .collect(),
        };
        self.assemble(root, action, target, outputs)
    }

    /// The plan for a development target of the root package.
    ///
    /// The root of the plan is the overlay (the declared `[tests]` world, ...) realized from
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
            if node
                .dependencies
                .iter()
                .chain(&node.dev_dependencies)
                .any(|(alias, _)| alias == &package.namespace)
            {
                return Err(BuildError::OverlayAliasConflict {
                    package: package.name.to_string(),
                    alias: package.namespace.to_string(),
                });
            }
            edges.push((package.namespace.clone(), root, DependencyKind::Normal));
        }
        edges.extend(
            node.dependencies
                .iter()
                .map(|(alias, dependency)| (alias.clone(), *dependency, DependencyKind::Normal)),
        );
        edges.extend(
            node.dev_dependencies
                .iter()
                .map(|(alias, dependency)| (alias.clone(), *dependency, DependencyKind::Dev)),
        );
        let directory = node
            .manifest
            .source_directory(World::Development(
                target.id.kind.development_kind().expect("only development targets are built as overlays"),
            ))
            .expect("a parsed manifest declares the world of each development target");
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
                package: identity(&dependency.manifest, package_origin(dependency)),
                input: ProjectInputAuthority::Artifact(ResolvedArtifactAuthority {
                    path: built.artifact.clone(),
                    digest: built.digest,
                    authorized_name: dependency.manifest.package.name.as_str().to_owned(),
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
            configuration: ResolvedCompilationConfiguration {
                compile_mode: CompileMode::Debug,
            },
            outputs,
        }
    }

    fn artifact_path(&self, position: usize) -> PathBuf {
        let node = &self.graph.nodes[position];
        let directory = if position == self.graph.root() {
            self.output_dir.clone()
        } else {
            node.root_dir.join(".telos").join("build").join("debug")
        };
        directory.join(format!("{}-{}.telosc", node.manifest.package.name.as_str(), node.manifest.package.version))
    }

    /// Freezes `position` to `destination` and returns the artifact record.
    fn freeze(
        &self,
        position: usize,
        action: BuildAction,
        target: &SelectedBuildTarget,
        destination: PathBuf,
        origin: PackageOrigin,
    ) -> Result<BuiltPackage, BuildError> {
        self.freeze_with_demand(position, action, target, destination, origin, PackageProductDemand::Full)
    }

    fn freeze_with_demand(
        &self,
        position: usize,
        action: BuildAction,
        target: &SelectedBuildTarget,
        destination: PathBuf,
        origin: PackageOrigin,
        demand: PackageProductDemand,
    ) -> Result<BuiltPackage, BuildError> {
        let plan = self.freeze_plan(position, action, target, destination, origin, demand)?;
        self.freeze_validated(position, &plan).map(|(built, _)| built)
    }

    fn freeze_plan(
        &self,
        position: usize,
        action: BuildAction,
        target: &SelectedBuildTarget,
        destination: PathBuf,
        origin: PackageOrigin,
        demand: PackageProductDemand,
    ) -> Result<ValidatedBuildPlan, BuildError> {
        let outputs = match demand {
            PackageProductDemand::Full => OutputRequest::FreezePackageArtifact { artifact: destination },
            PackageProductDemand::CompilerOnly => OutputRequest::FreezeCompilerPackageArtifact { artifact: destination },
        };
        Ok(ValidatedBuildPlan::new(self.plan(position, action, target, outputs, origin))?)
    }

    fn freeze_validated(&self, position: usize, plan: &ValidatedBuildPlan) -> Result<(BuiltPackage, telos_core::incremental::BuildReport), BuildError> {
        let destination = match &plan.plan().outputs {
            OutputRequest::FreezePackageArtifact { artifact } | OutputRequest::FreezeCompilerPackageArtifact { artifact } => artifact.clone(),
            _ => unreachable!("freeze plan"),
        };
        let _decode_scope = self.decodes.enter();
        let package = self.graph.nodes[position].manifest.package.name.to_string();
        let compile = |error| BuildError::Compile {
            package: package.clone(),
            error: Box::new(error),
        };
        let state = package_state_dir(&self.graph.nodes[position], &self.output_dir);
        let _ = std::fs::create_dir_all(&state);
        let report = build_package_artifact_incremental(
            plan,
            &self.toolchain.universe,
            &self.toolchain.limits,
            &PackageBuildOptions::default(),
            &state,
            false,
        )
        .map_err(compile)?;
        let bytes = std::fs::read(&destination).map_err(|error| BuildError::Read {
            path: destination.clone(),
            error: error.to_string(),
        })?;
        let view = TeloscContainerView::parse(&bytes, &self.toolchain.limits).map_err(|error| compile(PlanExecutionError::Build(error.into())))?;
        let built = BuiltPackage {
            artifact: destination,
            digest: view.header().artifact_digest,
        };
        Ok((built, report))
    }

    /// Builds the library artifact of every package in `positions`, dependencies first.
    fn build_libraries(&mut self, positions: BTreeSet<usize>, root_origin: PackageOrigin) -> Result<(), BuildError> {
        self.build_libraries_recording(positions, root_origin, |_, _, _| {})
    }

    fn library_order(&self, positions: &BTreeSet<usize>) -> Vec<usize> {
        self.graph
            .resolved
            .normal_topo_order
            .iter()
            .map(|id| id.index())
            .filter(|pos| positions.contains(pos))
            .collect()
    }

    fn library_plan(&self, position: usize, root_origin: &PackageOrigin) -> Result<ValidatedBuildPlan, BuildError> {
        let node = &self.graph.nodes[position];
        let target = crate::target::library_target(&node.manifest).expect("graph loading requires dependencies to declare a library");
        let origin = if position == self.graph.root() {
            root_origin.clone()
        } else {
            package_origin(node)
        };
        self.freeze_plan(
            position,
            BuildAction::Build,
            &target,
            self.artifact_path(position),
            origin,
            PackageProductDemand::Full,
        )
    }

    fn build_libraries_recording(
        &mut self,
        positions: BTreeSet<usize>,
        root_origin: PackageOrigin,
        mut record: impl FnMut(usize, ValidatedBuildPlan, telos_core::incremental::BuildReport),
    ) -> Result<(), BuildError> {
        for position in self.library_order(&positions) {
            if self.built.contains_key(&position) {
                continue;
            }
            // Node indices are discovery order; the resolved topological order
            // ensures dependencies have already been built.
            let plan = self.library_plan(position, &root_origin)?;
            let (built, report) = self.freeze_validated(position, &plan)?;
            record(position, plan, report);
            self.built.insert(position, built);
        }
        Ok(())
    }

    /// Opt-in standalone check only. Consume the builder so its compiler-only
    /// records can never be reused by a later executable request.
    /// Every dependency consumed by another library must support a possible
    /// full freeze of that consumer, including a late attribute fallback.
    pub(crate) fn run_with_compiler_only_dependencies(mut self, request: &RootRequest) -> Result<RootOutcome, BuildError> {
        let positions = self.closure(self.graph.root());
        if request.action != BuildAction::Check
            || request.target.requested.is_development()
            || request.target.requested.is_unit_test()
            || !self.built.is_empty()
        {
            return self.run(request);
        }
        let full_demand = positions
            .iter()
            .flat_map(|&position| self.graph.nodes[position].dependencies.iter().map(|(_, dependency)| *dependency))
            .collect::<BTreeSet<_>>();
        for position in self
            .graph
            .resolved
            .normal_topo_order
            .iter()
            .map(|id| id.index())
            .filter(|position| positions.contains(position))
        {
            let node = &self.graph.nodes[position];
            let target = crate::target::library_target(&node.manifest).expect("graph loading requires dependencies to declare a library");
            let origin = package_origin(node);
            let full_destination = self.artifact_path(position);
            if full_demand.contains(&position) {
                let built = self.freeze(position, BuildAction::Build, &target, full_destination, origin)?;
                self.built.insert(position, built);
                continue;
            }
            let destination = full_destination
                .parent()
                .expect("package artifact directory")
                .join("compiler-only")
                .join(full_destination.file_name().expect("package artifact filename"));
            let built = match self.freeze_with_demand(
                position,
                BuildAction::Build,
                &target,
                destination,
                origin.clone(),
                PackageProductDemand::CompilerOnly,
            ) {
                Ok(built) => built,
                Err(BuildError::Compile { error, .. })
                    if matches!(
                        error.as_ref(),
                        PlanExecutionError::Build(TeloscArtifactError::CompilerOnlyUnsupported(_))
                            | PlanExecutionError::Incremental(telos_core::incremental::BuildError::Compilation(TeloscArtifactError::CompilerOnlyUnsupported(
                                _
                            )))
                    ) =>
                {
                    eprintln!(
                        "experimental compiler-only check: {}; using full freeze for {}",
                        error, node.manifest.package.name
                    );
                    self.freeze(position, BuildAction::Build, &target, full_destination, origin)?
                }
                Err(error) => return Err(error),
            };
            self.built.insert(position, built);
        }
        self.run(request)
    }

    /// Builds every dependency of the root, dependencies first.
    fn build_dependencies(&mut self) -> Result<(), BuildError> {
        let root = self.graph.root();
        self.build_libraries(self.closure(root), PackageOrigin::Workspace)
    }

    /// Injects an already built package into this builder's cache.
    pub fn inject_built_package(&mut self, position: usize, built: BuiltPackage) {
        self.built.insert(position, built);
    }

    /// Builds the library artifact of a single node in the graph.
    pub fn build_single_library(&mut self, position: usize, origin: PackageOrigin) -> Result<BuiltPackage, BuildError> {
        let node = &self.graph.nodes[position];
        let target = crate::target::library_target(&node.manifest).expect("graph loading requires dependencies to declare a library");
        let destination = self.artifact_path(position);
        let built = self.freeze(position, BuildAction::Build, &target, destination, origin)?;
        self.built.insert(position, built.clone());
        Ok(built)
    }

    /// Where the executable of a development or unit-test target is written.
    ///
    /// Always apart from the production `<name>-<version>.telosc`, and keyed
    /// by target kind and name, so an overlay or unit-test variant can never
    /// replace the production package artifact.
    pub fn executable_path(&self, target: &SelectedBuildTarget) -> PathBuf {
        let manifest = &self.graph.nodes[self.graph.root()].manifest;
        let kind = match &target.requested {
            telos_core::toolchain::RequestedTarget::LibraryUnit => "unit-lib",
            telos_core::toolchain::RequestedTarget::BinaryUnit(_) => "unit-bin",
            _ => match target.id.kind {
                TargetKind::Test => "test",
                TargetKind::Example => "example",
                TargetKind::Bench => "bench",
                TargetKind::Bin | TargetKind::Lib => "bin",
            },
        };
        self.output_dir
            .join("dev")
            .join(format!("{}-{}", manifest.package.name.as_str(), manifest.package.version))
            .join(format!("{kind}-{}.telosc", target.id.name))
    }

    /// Plan for a synthesized production unit-test variant (`LibraryUnit` or
    /// `BinaryUnit`). Reuses the canonical production module graph, identity,
    /// and internal visibility while adding `[dev-dependencies]`.
    fn unit_test_plan(&self, action: BuildAction, target: &SelectedBuildTarget, outputs: OutputRequest) -> ResolvedBuildPlan {
        let root = self.graph.root();
        let node = &self.graph.nodes[root];
        let mut edges: Vec<(ModuleComponent, usize, DependencyKind)> = node
            .dependencies
            .iter()
            .map(|(alias, dependency)| (alias.clone(), *dependency, DependencyKind::Normal))
            .collect();
        edges.extend(
            node.dev_dependencies
                .iter()
                .map(|(alias, dependency)| (alias.clone(), *dependency, DependencyKind::Dev)),
        );
        let shape = RootShape {
            package: identity(&node.manifest, PackageOrigin::Workspace),
            input: ProjectInputAuthority::Source(ResolvedSourceAuthority {
                source_root: node.root_dir.join(SOURCE_DIRECTORY),
                entry: target.entry.clone(),
            }),
            edges,
        };
        self.assemble(shape, action, target, outputs)
    }

    /// Checks or builds one synthesized unit-test variant of a production target.
    fn run_unit_test(&mut self, request: &RootRequest) -> Result<RootOutcome, BuildError> {
        let root = self.graph.root();
        let node = &self.graph.nodes[root];
        let package = node.manifest.package.name.to_string();
        let mut needed = self.closure(root);
        for (_, dependency) in &node.dev_dependencies {
            needed.insert(*dependency);
            needed.extend(self.closure(*dependency));
        }
        self.build_libraries(needed, PackageOrigin::Workspace)?;
        let compile = |error| BuildError::Compile {
            package: package.clone(),
            error: Box::new(error),
        };
        if request.action == BuildAction::Check {
            let plan = ValidatedBuildPlan::new(self.unit_test_plan(BuildAction::Check, &request.target, OutputRequest::CheckOnly))?;
            let state = package_state_dir(&self.graph.nodes[root], &self.output_dir);
            check_package_with_state(&plan, &self.toolchain.universe, &self.toolchain.limits, &state).map_err(compile)?;
            return Ok(RootOutcome {
                artifact: None,
                dependency_artifacts: Vec::new(),
            });
        }
        let destination = self.executable_path(&request.target);
        let plan = ValidatedBuildPlan::new(self.unit_test_plan(
            request.action,
            &request.target,
            OutputRequest::EmitExecutable {
                executable: destination.clone(),
            },
        ))?;
        let state = package_state_dir(&self.graph.nodes[root], &self.output_dir);
        let _ = std::fs::create_dir_all(&state);
        build_package_artifact_incremental(
            &plan,
            &self.toolchain.universe,
            &self.toolchain.limits,
            &PackageBuildOptions::default(),
            &state,
            false,
        )
        .map_err(compile)?;
        let node = &self.graph.nodes[root];
        let direct_deps = node.dependencies.iter().chain(&node.dev_dependencies).map(|(_, position)| *position);
        let dependency_artifacts = self
            .closure_of(direct_deps)
            .iter()
            .map(|position| self.built[position].artifact.clone())
            .collect::<Vec<_>>();
        Ok(RootOutcome {
            artifact: Some(destination),
            dependency_artifacts,
        })
    }

    /// Checks or builds one development target of the root package.
    ///
    /// The package under test and its dependencies are frozen first; the
    /// overlay is then compiled against those artifacts and written as an
    /// executable.
    fn run_overlay(&mut self, request: &RootRequest) -> Result<RootOutcome, BuildError> {
        let root = self.graph.root();
        let node = &self.graph.nodes[root];
        let package = node.manifest.package.name.to_string();
        let mut needed = self.closure(root);
        for (_, dependency) in &node.dev_dependencies {
            needed.insert(*dependency);
            needed.extend(self.closure(*dependency));
        }
        if node.manifest.lib.is_some() {
            needed.insert(root);
        }
        self.build_libraries(needed.clone(), PackageOrigin::Workspace)?;
        let compile = |error| BuildError::Compile {
            package: package.clone(),
            error: Box::new(error),
        };
        if request.action == BuildAction::Check {
            let plan = ValidatedBuildPlan::new(self.overlay_plan(BuildAction::Check, &request.target, OutputRequest::CheckOnly)?)?;
            let state = node.root_dir.join(".telos");
            check_package_with_state(&plan, &self.toolchain.universe, &self.toolchain.limits, &state).map_err(compile)?;
            return Ok(RootOutcome {
                artifact: None,
                dependency_artifacts: Vec::new(),
            });
        }
        let destination = self.executable_path(&request.target);
        let plan = ValidatedBuildPlan::new(self.overlay_plan(
            request.action,
            &request.target,
            OutputRequest::EmitExecutable {
                executable: destination.clone(),
            },
        )?)?;
        let state = node.root_dir.join(".telos");
        build_package_artifact_incremental(
            &plan,
            &self.toolchain.universe,
            &self.toolchain.limits,
            &PackageBuildOptions::default(),
            &state,
            false,
        )
        .map_err(compile)?;
        let dependency_artifacts = self
            .closure_of(plan_dependencies(&self.graph.nodes[root], root))
            .iter()
            .map(|position| self.built[position].artifact.clone())
            .collect::<Vec<_>>();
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
        let _decode_scope = self.decodes.enter();
        if request.target.requested.is_development() {
            return self.run_overlay(request);
        }
        if request.target.requested.is_unit_test() {
            return self.run_unit_test(request);
        }
        self.build_dependencies()?;
        let root = self.graph.root();
        let package = self.graph.nodes[root].manifest.package.name.to_string();
        let dependency_artifacts = self.closure(root).iter().map(|position| self.built[position].artifact.clone()).collect();
        let artifact = match request.action {
            BuildAction::Check => {
                let plan = self.check_plan(request)?;
                let state = package_state_dir(&self.graph.nodes[root], &self.output_dir);
                check_package_with_state(&plan, &self.toolchain.universe, &self.toolchain.limits, &state).map_err(|error| BuildError::Compile {
                    package,
                    error: Box::new(error),
                })?;
                None
            }
            action => {
                let destination = self.artifact_path(root);
                Some(self.freeze(root, action, &request.target, destination, PackageOrigin::Workspace)?.artifact)
            }
        };
        Ok(RootOutcome {
            artifact,
            dependency_artifacts,
        })
    }

    /// Extracts the root package's documentation after authenticating its resolved dependencies.
    ///
    /// # Errors
    ///
    /// Fails when a dependency cannot be frozen or the compiler rejects the
    /// same resolved package world that normal Archon builds use.
    pub fn document(&mut self, target: &SelectedBuildTarget) -> Result<PackageDocumentation, BuildError> {
        self.build_dependencies()?;
        let root = self.graph.root();
        let package = self.graph.nodes[root].manifest.package.name.to_string();
        let plan = ValidatedBuildPlan::new(self.plan(root, BuildAction::Check, target, OutputRequest::CheckOnly, PackageOrigin::Workspace))?;
        document_package(&plan, &self.toolchain.universe, &self.toolchain.limits).map_err(|error| BuildError::Compile {
            package,
            error: Box::new(error),
        })
    }

    /// Extracts documentation for every package in the resolved production graph.
    pub fn document_all(&mut self) -> Result<Vec<(String, String, PackageDocumentation)>, BuildError> {
        self.build_dependencies()?;
        let mut documents = Vec::with_capacity(self.graph.nodes.len());
        for position in 0..self.graph.nodes.len() {
            let node = &self.graph.nodes[position];
            let target = crate::target::select_build_target(&node.manifest, None)?;
            let package = node.manifest.package.name.to_string();
            let version = node.manifest.package.version.to_string();
            let origin = if position == self.graph.root() {
                PackageOrigin::Workspace
            } else {
                PackageOrigin::Path
            };
            let plan = ValidatedBuildPlan::new(self.plan(position, BuildAction::Check, &target, OutputRequest::CheckOnly, origin))?;
            let documentation = document_package(&plan, &self.toolchain.universe, &self.toolchain.limits).map_err(|error| BuildError::Compile {
                package: package.clone(),
                error: Box::new(error),
            })?;
            documents.push((package, version, documentation));
        }
        Ok(documents)
    }

    /// Analyzes the selected package node after authenticating and building its
    /// dependency closure, returning the retained [`PackageCompilerImage`]
    /// without freezing a root artifact or running source initializers.
    pub fn analyze(&mut self, root: usize, target: &SelectedBuildTarget) -> Result<PackageCompilerImage, BuildError> {
        let closure = self.closure(root);
        self.build_libraries(closure, PackageOrigin::Workspace)?;
        let node = &self.graph.nodes[root];
        let package = node.manifest.package.name.to_string();
        let origin = if root == self.graph.root() {
            PackageOrigin::Workspace
        } else {
            package_origin(node)
        };
        let plan = ValidatedBuildPlan::new(self.plan(root, BuildAction::Check, target, OutputRequest::CheckOnly, origin))?;
        analyze_package(&plan, &self.toolchain.universe, &self.toolchain.limits).map_err(|error| BuildError::Compile {
            package,
            error: Box::new(error),
        })
    }
}
