//! Typed authority model of a [`ResolvedBuildPlan`].
//!
//! Every type here is resolved input: no version requirement, no search path,
//! no "artifact or source" fallback, and no target ambiguity can be expressed.

use crate::compiler::attributes::CompileMode;
use std::collections::BTreeMap;
use std::path::PathBuf;
use telos_compiler_artifact::digest::ArtifactDigest;
use telos_modules::{ModuleComponent, ModulePath};

/// Dense index of a project node inside one [`ResolvedBuildPlan`].
///
/// This is a plan-local graph reference only. It never participates in
/// `.telosc` identity, query fingerprints, or artifact fingerprints; renumbering
/// a plan must not change any durable identity (see [`NormalizedPlanGraph`]).
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct PlanProjectId(u32);

impl PlanProjectId {
    /// Creates the reference to the node at `index` of [`ResolvedBuildPlan::projects`].
    pub const fn new(index: u32) -> Self {
        Self(index)
    }

    /// Position of the referenced node in [`ResolvedBuildPlan::projects`].
    pub const fn index(self) -> usize {
        self.0 as usize
    }
}

/// Exact toolchain the plan was resolved against.
///
/// Archon selects artifacts under one compatibility model; this value lets the
/// executing compiler check that it is the same model.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ResolvedToolchainAuthority {
    /// Installed toolchain identifier.
    pub id: String,
    /// Compiler/artifact compatibility identity every selected artifact was
    /// resolved under, including the Universe artifact.
    pub compatibility: String,
}

/// Exact Universe artifact selected by Archon for a normal build.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ResolvedUniverseArtifact {
    /// Location of the `universe.telosc` object. A location is an access handle,
    /// not identity.
    pub path: PathBuf,
    /// Full artifact digest the object must have.
    pub digest: ArtifactDigest,
    /// Compatibility identity this artifact was installed under. Must equal
    /// [`ResolvedToolchainAuthority::compatibility`].
    pub compatibility: String,
}

/// How the plan supplies Universe authority.
///
/// A missing installed Universe is never a reason to take the bootstrap
/// variant; bootstrap is its own explicit mode.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum UniverseAuthority {
    /// Normal builds import this exact installed artifact.
    Artifact(ResolvedUniverseArtifact),
    /// Universe rebuild: compile the canonical Universe source.
    BootstrapSource {
        /// Canonical Universe package source root.
        canonical_source: PathBuf,
    },
}

/// Where a resolved package release came from.
///
/// Registry release authority and path (mutable development source) authority
/// stay distinct; neither is an artifact fingerprint.
#[derive(Clone, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub enum PackageOrigin {
    /// The workspace package being built.
    Workspace,
    /// Mutable development source selected by a path dependency.
    Path,
    /// An exact registry release.
    Registry {
        /// Registry name.
        registry: String,
        /// Registry source digest of the release snapshot. This is the registry's
        /// canonical snapshot digest, not the compiler's module-only package
        /// source digest.
        source_digest: [u8; 32],
    },
}

/// Persistent, plan-numbering-independent identity of one resolved package.
#[derive(Clone, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub struct ResolvedPackageIdentity {
    /// Package name (may contain `-`), distinct from its module namespace.
    pub name: String,
    /// Canonical module namespace of the package.
    pub namespace: ModuleComponent,
    /// Exact version. Never a requirement.
    pub version: String,
    /// Release/source authority class.
    pub origin: PackageOrigin,
}

/// Mutable or snapshot source compiled by the executing compiler.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ResolvedSourceAuthority {
    /// Canonical host directory of the package source root. An access handle,
    /// not package identity.
    pub source_root: PathBuf,
    /// Project-relative entry module of the package world.
    pub entry: ModulePath,
}

/// Precompiled package input selected by Archon.
///
/// Validation failure of this input fails the plan; it never licenses reading
/// source for the same node.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ResolvedArtifactAuthority {
    /// Location of the `.telosc` object (access handle, not identity).
    pub path: PathBuf,
    /// Full artifact digest the object must have.
    pub digest: ArtifactDigest,
    /// Package name the artifact is authorized for. Must equal the node's package.
    pub authorized_name: String,
    /// Package version the artifact is authorized for. Must equal the node's package.
    pub authorized_version: String,
}

/// Explicit realization of one project node: compile source or import an artifact.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum ProjectInputAuthority {
    /// Compile this source.
    Source(ResolvedSourceAuthority),
    /// Import this artifact.
    Artifact(ResolvedArtifactAuthority),
}

/// Whether a dependency participates in production worlds.
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub enum DependencyKind {
    /// `[dependencies]`: part of the production package world.
    Normal,
    /// `[dev-dependencies]`: only valid in plans with a development target.
    Dev,
}

/// One exact dependency edge of a project node.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ResolvedDependencyEdge {
    /// Import alias in the depending package's import environment.
    pub alias: ModuleComponent,
    /// Target node.
    pub target: PlanProjectId,
    /// Production or development edge.
    pub kind: DependencyKind,
}

/// One node of the resolved package graph.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ResolvedProjectNode {
    /// This node's index in the plan.
    pub id: PlanProjectId,
    /// Persistent package identity.
    pub package: ResolvedPackageIdentity,
    /// Explicit source-versus-artifact realization.
    pub input: ProjectInputAuthority,
    /// Exact outgoing dependency edges.
    pub dependencies: Vec<ResolvedDependencyEdge>,
}

/// Name of a target within its kind.
#[derive(Clone, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub struct TargetName(pub String);

/// Exact target the plan asks the compiler to act on.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum RequestedTarget {
    /// Package-wide operation without a runnable target.
    Package,
    /// The package library.
    Library,
    /// A synthesized unit-test variant of the package library.
    LibraryUnit,
    /// A named binary.
    Binary(TargetName),
    /// A synthesized unit-test variant of a named binary.
    BinaryUnit(TargetName),
    /// A named integration test (Archon-managed harness).
    Test(TargetName),
    /// A named example.
    Example(TargetName),
    /// A named benchmark (Archon-managed harness).
    Bench(TargetName),
}

impl RequestedTarget {
    /// Whether this target belongs to a development overlay rather than the
    /// production package world.
    pub const fn is_development(&self) -> bool {
        matches!(self, Self::Test(_) | Self::Example(_) | Self::Bench(_))
    }

    /// Whether this target is a synthesized unit-test variant of a production target.
    pub const fn is_unit_test(&self) -> bool {
        matches!(self, Self::LibraryUnit | Self::BinaryUnit(_))
    }

    /// Whether this target is authorized to consume `[dev-dependencies]`.
    pub const fn allows_dev_dependencies(&self) -> bool {
        self.is_development() || self.is_unit_test()
    }
}

/// What the compiler is asked to do.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum BuildAction {
    /// Semantic check only.
    Check,
    /// Build products.
    Build,
    /// Build and run a runnable target.
    Run,
    /// Build test targets.
    Test,
    /// Build benchmark targets.
    Bench,
}

/// One selected target with its owner and entry module.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SelectedTarget {
    /// Package owning the target. Must be the plan root.
    pub owner: PlanProjectId,
    /// Target kind and name.
    pub target: RequestedTarget,
    /// Project-relative entry module. Required for every target except
    /// [`RequestedTarget::Package`].
    pub entry: Option<ModulePath>,
}

/// Action plus the one selected target.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct BuildRequest {
    /// Requested action.
    pub action: BuildAction,
    /// Exact target; selection ambiguity has already been resolved.
    pub target: SelectedTarget,
}

/// Normalized compiler-level settings relevant to semantic output.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct ResolvedCompilationConfiguration {
    /// Contract weaving mode.
    pub compile_mode: CompileMode,
}

/// Products Archon needs from this plan. Destinations are placement handles,
/// not product identity.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum OutputRequest {
    /// Semantic completion and diagnostics only.
    CheckOnly,
    /// Freeze the package `.telosc` at `artifact`.
    FreezePackageArtifact {
        /// Destination of the artifact.
        artifact: PathBuf,
    },
    /// Freeze compiler authority only, without an installable executable.
    /// Experimental, explicit library product; not a runnable artifact.
    FreezeCompilerPackageArtifact {
        /// Destination, distinct from the full artifact's projection.
        artifact: PathBuf,
    },
    /// Emit the runnable product of the selected target.
    EmitExecutable {
        /// Destination of the executable product.
        executable: PathBuf,
    },
    /// Freeze the package artifact and emit the selected target's executable.
    FreezeArtifactAndEmitExecutable {
        /// Destination of the artifact.
        artifact: PathBuf,
        /// Destination of the executable product.
        executable: PathBuf,
    },
}

/// One complete requested compilation realization.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ResolvedBuildPlan {
    /// Toolchain the plan was resolved against.
    pub toolchain: ResolvedToolchainAuthority,
    /// Exact Universe authority.
    pub universe: UniverseAuthority,
    /// Root package node.
    pub root: PlanProjectId,
    /// Resolved package graph, indexed by [`PlanProjectId`].
    pub projects: Vec<ResolvedProjectNode>,
    /// Action and selected target.
    pub request: BuildRequest,
    /// Normalized compilation configuration.
    pub configuration: ResolvedCompilationConfiguration,
    /// Requested outputs.
    pub outputs: OutputRequest,
}

/// Plan-numbering-independent edge.
#[derive(Clone, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub struct NormalizedPlanEdge {
    /// Import alias.
    pub alias: ModuleComponent,
    /// Production or development edge.
    pub kind: DependencyKind,
    /// Target package identity.
    pub target: ResolvedPackageIdentity,
}

/// Plan-numbering-independent node.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct NormalizedPlanNode {
    /// Whether this node is compiled from source (otherwise imported as artifact).
    pub from_source: bool,
    /// Outgoing edges sorted by alias.
    pub dependencies: Vec<NormalizedPlanEdge>,
}

/// The package graph of a plan keyed by persistent identity.
///
/// Two plans differing only in [`PlanProjectId`] numbering or node order have
/// equal normalized graphs. Durable identities derive from this form, never
/// from plan indexes.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct NormalizedPlanGraph {
    /// Root package identity.
    pub root: ResolvedPackageIdentity,
    /// Nodes keyed by package identity.
    pub nodes: BTreeMap<ResolvedPackageIdentity, NormalizedPlanNode>,
}

impl ResolvedBuildPlan {
    /// Looks up a node by plan index.
    pub fn project(&self, id: PlanProjectId) -> Option<&ResolvedProjectNode> {
        self.projects.get(id.index()).filter(|node| node.id == id)
    }

    /// Projects the graph onto persistent package identities.
    ///
    /// Returns `None` when the plan references an absent node; validate with
    /// [`super::ValidatedBuildPlan::new`] first to learn why.
    pub fn normalized_graph(&self) -> Option<NormalizedPlanGraph> {
        let mut nodes = BTreeMap::new();
        for node in &self.projects {
            let mut dependencies = node
                .dependencies
                .iter()
                .map(|edge| {
                    Some(NormalizedPlanEdge {
                        alias: edge.alias.clone(),
                        kind: edge.kind,
                        target: self.project(edge.target)?.package.clone(),
                    })
                })
                .collect::<Option<Vec<_>>>()?;
            dependencies.sort();
            nodes.insert(
                node.package.clone(),
                NormalizedPlanNode {
                    from_source: matches!(node.input, ProjectInputAuthority::Source(_)),
                    dependencies,
                },
            );
        }
        Some(NormalizedPlanGraph {
            root: self.project(self.root)?.package.clone(),
            nodes,
        })
    }
}
