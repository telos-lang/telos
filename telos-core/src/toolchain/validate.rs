//! Fail-closed validation of a [`ResolvedBuildPlan`] as an authority graph.
//!
//! Validation checks structure and internal consistency only. It never touches
//! the filesystem, a registry, or a cache: byte-level checks of source and
//! artifact objects belong to execution, which also fails closed.

use super::plan::{
    BuildAction, DependencyKind, OutputRequest, PackageOrigin, PlanProjectId, ProjectInputAuthority, RequestedTarget, ResolvedBuildPlan,
    ResolvedPackageIdentity, UniverseAuthority,
};
use std::collections::BTreeMap;
use telos_compiler_artifact::digest::ArtifactDigest;
use thiserror::Error;

/// Reason a [`ResolvedBuildPlan`] is not an executable authority graph.
#[derive(Clone, Debug, Eq, PartialEq, Error)]
pub enum PlanValidationError {
    /// A toolchain field is empty.
    #[error("toolchain authority has an empty {0}")]
    EmptyToolchainField(&'static str),
    /// The Universe authority is incomplete.
    #[error("universe authority is incomplete: {0}")]
    IncompleteUniverse(&'static str),
    /// The Universe artifact was resolved under a different compatibility model.
    #[error("universe artifact compatibility `{universe}` differs from toolchain compatibility `{toolchain}`")]
    UniverseCompatibilityMismatch {
        /// Compatibility recorded on the toolchain.
        toolchain: String,
        /// Compatibility recorded on the Universe artifact.
        universe: String,
    },
    /// The plan has no project nodes.
    #[error("plan has no projects")]
    NoProjects,
    /// A node's recorded id differs from its position, which also catches duplicate ids.
    #[error("project at position {position} carries id {recorded:?}")]
    NodeIdMismatch {
        /// Position in the node list.
        position: usize,
        /// Id the node carries.
        recorded: PlanProjectId,
    },
    /// A reference names a node that does not exist.
    #[error("{context} references absent project {id:?}")]
    AbsentProject {
        /// Where the reference occurs.
        context: &'static str,
        /// The dangling reference.
        id: PlanProjectId,
    },
    /// A package field is malformed.
    #[error("package `{package}` has an invalid {field}")]
    InvalidPackageField {
        /// Package name as recorded.
        package: String,
        /// Offending field.
        field: &'static str,
    },
    /// A version is a requirement or otherwise not one exact version.
    #[error("package `{package}` version `{version}` is not an exact version")]
    UnresolvedVersion {
        /// Package name.
        package: String,
        /// Offending version text.
        version: String,
    },
    /// Two nodes carry the same package identity instead of sharing one node.
    #[error("package `{0}` appears as more than one node")]
    DuplicatePackage(String),
    /// Two nodes claim the same name and version with different authority.
    #[error("package `{name}` {version} has conflicting authority across nodes")]
    ConflictingPackageAuthority {
        /// Package name.
        name: String,
        /// Package version.
        version: String,
    },
    /// A node declares two dependencies under one alias.
    #[error("package `{package}` declares alias `{alias}` more than once")]
    DuplicateAlias {
        /// Depending package.
        package: String,
        /// Repeated alias.
        alias: String,
    },
    /// An alias collides with a reserved or own root.
    #[error("package `{package}` uses reserved import alias `{alias}`")]
    ReservedAlias {
        /// Depending package.
        package: String,
        /// Reserved alias.
        alias: String,
    },
    /// A node's input authority is incomplete.
    #[error("package `{package}` has incomplete input authority: {reason}")]
    IncompleteInput {
        /// Package name.
        package: String,
        /// What is missing.
        reason: &'static str,
    },
    /// The artifact is authorized for a different package than the node.
    #[error("artifact authority for `{package}` is authorized for `{authorized_name}` {authorized_version}")]
    ArtifactAuthorityMismatch {
        /// Node's package.
        package: String,
        /// Name the artifact is authorized for.
        authorized_name: String,
        /// Version the artifact is authorized for.
        authorized_version: String,
    },
    /// The root package is not compiled from source.
    #[error("root package `{0}` must be realized from source")]
    RootNotSource(String),
    /// The dependency graph has a cycle.
    #[error("dependency cycle through `{0}`")]
    DependencyCycle(String),
    /// A node cannot be reached from the root.
    #[error("package `{0}` is unreachable from the root")]
    UnreachableProject(String),
    /// A development dependency appears where no development target is requested.
    #[error("development dependency `{alias}` of `{package}` in a production-only plan")]
    DevDependencyInProductionPlan {
        /// Depending package.
        package: String,
        /// Development alias.
        alias: String,
    },
    /// A development dependency is declared by a package other than the root.
    #[error("development dependency `{alias}` declared by non-root package `{package}`")]
    DevDependencyOfDependency {
        /// Declaring package.
        package: String,
        /// Development alias.
        alias: String,
    },
    /// The selected target is not owned by the plan root.
    #[error("selected target belongs to a package other than the plan root")]
    TargetOwnerNotRoot,
    /// The selected target's entry module is missing or unexpected.
    #[error("selected target entry is {0}")]
    TargetEntry(&'static str),
    /// A target name is empty.
    #[error("selected target has an empty name")]
    EmptyTargetName,
    /// The action cannot act on the selected target kind.
    #[error("action {action:?} cannot act on the selected target")]
    ActionTargetMismatch {
        /// Requested action.
        action: BuildAction,
    },
    /// The output request does not fit the action or target.
    #[error("output request is inconsistent with the request: {0}")]
    OutputMismatch(&'static str),
}

/// A [`ResolvedBuildPlan`] that passed validation.
///
/// Execution accepts only this type, so an unvalidated plan cannot be run.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ValidatedBuildPlan(ResolvedBuildPlan);

impl ValidatedBuildPlan {
    /// Validates `plan` as an authority graph.
    ///
    /// # Errors
    ///
    /// Returns the first structural or consistency violation found.
    pub fn new(plan: ResolvedBuildPlan) -> Result<Self, PlanValidationError> {
        validate(&plan)?;
        Ok(Self(plan))
    }

    /// The validated plan.
    pub fn plan(&self) -> &ResolvedBuildPlan {
        &self.0
    }

    /// Consumes the wrapper.
    pub fn into_plan(self) -> ResolvedBuildPlan {
        self.0
    }
}

fn validate(plan: &ResolvedBuildPlan) -> Result<(), PlanValidationError> {
    validate_toolchain_and_universe(plan)?;
    validate_nodes(plan)?;
    validate_graph(plan)?;
    validate_request(plan)?;
    Ok(())
}

fn validate_toolchain_and_universe(plan: &ResolvedBuildPlan) -> Result<(), PlanValidationError> {
    if plan.toolchain.id.is_empty() {
        return Err(PlanValidationError::EmptyToolchainField("id"));
    }
    if plan.toolchain.compatibility.is_empty() {
        return Err(PlanValidationError::EmptyToolchainField("compatibility"));
    }
    match &plan.universe {
        UniverseAuthority::Artifact(universe) => {
            if universe.path.as_os_str().is_empty() {
                return Err(PlanValidationError::IncompleteUniverse("artifact path is empty"));
            }
            if universe.digest == ArtifactDigest::ZERO {
                return Err(PlanValidationError::IncompleteUniverse("artifact digest is zero"));
            }
            if universe.compatibility != plan.toolchain.compatibility {
                return Err(PlanValidationError::UniverseCompatibilityMismatch {
                    toolchain: plan.toolchain.compatibility.clone(),
                    universe: universe.compatibility.clone(),
                });
            }
        }
        UniverseAuthority::BootstrapSource { canonical_source } => {
            if canonical_source.as_os_str().is_empty() {
                return Err(PlanValidationError::IncompleteUniverse("bootstrap source is empty"));
            }
        }
    }
    Ok(())
}

/// An exact version names one release: it starts with a digit and contains no
/// requirement operators or whitespace.
fn is_exact_version(version: &str) -> bool {
    version.chars().next().is_some_and(|first| first.is_ascii_digit())
        && !version
            .chars()
            .any(|c| c.is_whitespace() || matches!(c, '^' | '~' | '*' | '<' | '>' | '=' | ',' | '|'))
}

fn validate_nodes(plan: &ResolvedBuildPlan) -> Result<(), PlanValidationError> {
    if plan.projects.is_empty() {
        return Err(PlanValidationError::NoProjects);
    }
    let count = plan.projects.len();
    if plan.root.index() >= count {
        return Err(PlanValidationError::AbsentProject {
            context: "plan root",
            id: plan.root,
        });
    }
    // Ids must be checked for every node before any edge is resolved through them.
    for (position, node) in plan.projects.iter().enumerate() {
        if node.id.index() != position {
            return Err(PlanValidationError::NodeIdMismatch { position, recorded: node.id });
        }
    }
    let mut claimed: BTreeMap<(&str, &str), &ResolvedPackageIdentity> = BTreeMap::new();
    for node in &plan.projects {
        let package = &node.package;
        if package.name.is_empty() {
            return Err(PlanValidationError::InvalidPackageField {
                package: package.name.clone(),
                field: "name",
            });
        }
        if !is_exact_version(&package.version) {
            return Err(PlanValidationError::UnresolvedVersion {
                package: package.name.clone(),
                version: package.version.clone(),
            });
        }
        if let PackageOrigin::Registry { registry, source_digest } = &package.origin
            && (registry.is_empty() || source_digest == &[0u8; 32])
        {
            return Err(PlanValidationError::InvalidPackageField {
                package: package.name.clone(),
                field: "registry release authority",
            });
        }
        match claimed.insert((package.name.as_str(), package.version.as_str()), package) {
            Some(previous) if previous == package => return Err(PlanValidationError::DuplicatePackage(package.name.clone())),
            Some(_) => {
                return Err(PlanValidationError::ConflictingPackageAuthority {
                    name: package.name.clone(),
                    version: package.version.clone(),
                });
            }
            None => {}
        }
        validate_input(node)?;
        validate_aliases(plan, node)?;
    }
    let root = &plan.projects[plan.root.index()];
    if !matches!(root.input, ProjectInputAuthority::Source(_)) {
        return Err(PlanValidationError::RootNotSource(root.package.name.clone()));
    }
    Ok(())
}

fn validate_input(node: &super::plan::ResolvedProjectNode) -> Result<(), PlanValidationError> {
    let package = &node.package;
    match &node.input {
        ProjectInputAuthority::Source(source) => {
            if source.source_root.as_os_str().is_empty() {
                return Err(PlanValidationError::IncompleteInput {
                    package: package.name.clone(),
                    reason: "source root is empty",
                });
            }
        }
        ProjectInputAuthority::Artifact(artifact) => {
            if artifact.path.as_os_str().is_empty() {
                return Err(PlanValidationError::IncompleteInput {
                    package: package.name.clone(),
                    reason: "artifact path is empty",
                });
            }
            if artifact.digest == ArtifactDigest::ZERO {
                return Err(PlanValidationError::IncompleteInput {
                    package: package.name.clone(),
                    reason: "artifact digest is zero",
                });
            }
            if artifact.authorized_name != package.name || artifact.authorized_version != package.version {
                return Err(PlanValidationError::ArtifactAuthorityMismatch {
                    package: package.name.clone(),
                    authorized_name: artifact.authorized_name.clone(),
                    authorized_version: artifact.authorized_version.clone(),
                });
            }
        }
    }
    Ok(())
}

fn validate_aliases(plan: &ResolvedBuildPlan, node: &super::plan::ResolvedProjectNode) -> Result<(), PlanValidationError> {
    let mut seen = std::collections::BTreeSet::new();
    for edge in &node.dependencies {
        if plan.project(edge.target).is_none() {
            return Err(PlanValidationError::AbsentProject {
                context: "dependency edge",
                id: edge.target,
            });
        }
        if edge.alias.as_str() == "universe" || edge.alias == node.package.namespace {
            return Err(PlanValidationError::ReservedAlias {
                package: node.package.name.clone(),
                alias: edge.alias.to_string(),
            });
        }
        if !seen.insert(&edge.alias) {
            return Err(PlanValidationError::DuplicateAlias {
                package: node.package.name.clone(),
                alias: edge.alias.to_string(),
            });
        }
    }
    Ok(())
}

fn validate_graph(plan: &ResolvedBuildPlan) -> Result<(), PlanValidationError> {
    #[derive(Clone, Copy, PartialEq)]
    enum Mark {
        Unvisited,
        Active,
        Done,
    }
    fn visit(plan: &ResolvedBuildPlan, index: usize, marks: &mut [Mark]) -> Result<(), PlanValidationError> {
        marks[index] = Mark::Active;
        for edge in &plan.projects[index].dependencies {
            let next = edge.target.index();
            match marks[next] {
                Mark::Active => return Err(PlanValidationError::DependencyCycle(plan.projects[next].package.name.clone())),
                Mark::Unvisited => visit(plan, next, marks)?,
                Mark::Done => {}
            }
        }
        marks[index] = Mark::Done;
        Ok(())
    }
    let mut marks = vec![Mark::Unvisited; plan.projects.len()];
    visit(plan, plan.root.index(), &mut marks)?;
    if let Some(orphan) = marks.iter().position(|mark| *mark == Mark::Unvisited) {
        return Err(PlanValidationError::UnreachableProject(plan.projects[orphan].package.name.clone()));
    }

    let allows_dev = plan.request.target.target.allows_dev_dependencies();
    for node in &plan.projects {
        for edge in node.dependencies.iter().filter(|edge| edge.kind == DependencyKind::Dev) {
            if node.id != plan.root {
                return Err(PlanValidationError::DevDependencyOfDependency {
                    package: node.package.name.clone(),
                    alias: edge.alias.to_string(),
                });
            }
            if !allows_dev {
                return Err(PlanValidationError::DevDependencyInProductionPlan {
                    package: node.package.name.clone(),
                    alias: edge.alias.to_string(),
                });
            }
        }
    }
    Ok(())
}

fn validate_request(plan: &ResolvedBuildPlan) -> Result<(), PlanValidationError> {
    let request = &plan.request;
    let selected = &request.target;
    if selected.owner != plan.root {
        return Err(PlanValidationError::TargetOwnerNotRoot);
    }
    match &selected.target {
        RequestedTarget::Package => {
            if selected.entry.is_some() {
                return Err(PlanValidationError::TargetEntry("present for a package-wide request"));
            }
        }
        RequestedTarget::Library | RequestedTarget::LibraryUnit => {
            if selected.entry.is_none() {
                return Err(PlanValidationError::TargetEntry("missing"));
            }
        }
        RequestedTarget::Binary(name)
        | RequestedTarget::BinaryUnit(name)
        | RequestedTarget::Test(name)
        | RequestedTarget::Example(name)
        | RequestedTarget::Bench(name) => {
            if name.0.is_empty() {
                return Err(PlanValidationError::EmptyTargetName);
            }
            if selected.entry.is_none() {
                return Err(PlanValidationError::TargetEntry("missing"));
            }
        }
    }

    let runnable = matches!(
        selected.target,
        RequestedTarget::Binary(_)
            | RequestedTarget::BinaryUnit(_)
            | RequestedTarget::LibraryUnit
            | RequestedTarget::Example(_)
            | RequestedTarget::Test(_)
            | RequestedTarget::Bench(_)
    );
    let compatible = match request.action {
        BuildAction::Check | BuildAction::Build => true,
        BuildAction::Run => matches!(selected.target, RequestedTarget::Binary(_) | RequestedTarget::Example(_)),
        BuildAction::Test => matches!(
            selected.target,
            RequestedTarget::Test(_) | RequestedTarget::LibraryUnit | RequestedTarget::BinaryUnit(_)
        ),
        BuildAction::Bench => matches!(selected.target, RequestedTarget::Bench(_)),
    };
    if !compatible {
        return Err(PlanValidationError::ActionTargetMismatch { action: request.action });
    }

    if matches!(&plan.outputs, OutputRequest::FreezeCompilerPackageArtifact { .. })
        && (request.action != BuildAction::Build || selected.target != RequestedTarget::Library)
    {
        return Err(PlanValidationError::OutputMismatch("compiler-only artifacts require an ordinary library build"));
    }

    let (freezes, emits, check_only) = match &plan.outputs {
        OutputRequest::CheckOnly => (false, false, true),
        OutputRequest::FreezePackageArtifact { .. } | OutputRequest::FreezeCompilerPackageArtifact { .. } => (true, false, false),
        OutputRequest::EmitExecutable { .. } => (false, true, false),
        OutputRequest::FreezeArtifactAndEmitExecutable { .. } => (true, true, false),
    };
    if (request.action == BuildAction::Check) != check_only {
        return Err(PlanValidationError::OutputMismatch("check-only output must pair with the check action exactly"));
    }
    if emits && !runnable {
        return Err(PlanValidationError::OutputMismatch("an executable needs a runnable target"));
    }
    if freezes && selected.target.allows_dev_dependencies() {
        return Err(PlanValidationError::OutputMismatch(
            "a development overlay or unit-test variant must not replace the production package artifact",
        ));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::super::plan::*;
    use super::*;
    use crate::compiler::attributes::CompileMode;
    use std::path::PathBuf;
    use telos_modules::{ModuleComponent, ModulePath};

    fn component(name: &str) -> ModuleComponent {
        ModuleComponent::from_identifier(name).expect("test component")
    }

    fn identity(name: &str, version: &str, origin: PackageOrigin) -> ResolvedPackageIdentity {
        ResolvedPackageIdentity {
            name: name.into(),
            namespace: component(&name.replace('-', "_")),
            version: version.into(),
            origin,
        }
    }

    fn source(path: &str) -> ProjectInputAuthority {
        ProjectInputAuthority::Source(ResolvedSourceAuthority {
            source_root: PathBuf::from(path),
            entry: ModulePath::root(),
        })
    }

    fn artifact(name: &str, version: &str) -> ProjectInputAuthority {
        ProjectInputAuthority::Artifact(ResolvedArtifactAuthority {
            path: PathBuf::from(format!("/objects/{name}.telosc")),
            digest: ArtifactDigest([7; 32]),
            authorized_name: name.into(),
            authorized_version: version.into(),
        })
    }

    fn registry(digest: u8) -> PackageOrigin {
        PackageOrigin::Registry {
            registry: "local".into(),
            source_digest: [digest; 32],
        }
    }

    fn edge(alias: &str, target: u32, kind: DependencyKind) -> ResolvedDependencyEdge {
        ResolvedDependencyEdge {
            alias: component(alias),
            target: PlanProjectId::new(target),
            kind,
        }
    }

    /// root `atlas` -> `parse` (artifact) -> `text` (artifact); root -> `text`.
    fn plan() -> ResolvedBuildPlan {
        let root = ResolvedProjectNode {
            id: PlanProjectId::new(0),
            package: identity("atlas", "1.0.0", PackageOrigin::Workspace),
            input: source("/ws/atlas"),
            dependencies: vec![edge("parse", 1, DependencyKind::Normal), edge("text", 2, DependencyKind::Normal)],
        };
        let parse = ResolvedProjectNode {
            id: PlanProjectId::new(1),
            package: identity("parse", "1.4.1", registry(1)),
            input: artifact("parse", "1.4.1"),
            dependencies: vec![edge("text", 2, DependencyKind::Normal)],
        };
        let text = ResolvedProjectNode {
            id: PlanProjectId::new(2),
            package: identity("text", "1.2.0", registry(2)),
            input: artifact("text", "1.2.0"),
            dependencies: vec![],
        };
        ResolvedBuildPlan {
            toolchain: ResolvedToolchainAuthority {
                id: "nightly-2026-07-10".into(),
                compatibility: "compat-1".into(),
            },
            universe: UniverseAuthority::Artifact(ResolvedUniverseArtifact {
                path: PathBuf::from("/tc/universe.telosc"),
                digest: ArtifactDigest([9; 32]),
                compatibility: "compat-1".into(),
            }),
            root: PlanProjectId::new(0),
            projects: vec![root, parse, text],
            request: BuildRequest {
                action: BuildAction::Build,
                target: SelectedTarget {
                    owner: PlanProjectId::new(0),
                    target: RequestedTarget::Binary(TargetName("server".into())),
                    entry: Some(ModulePath::root()),
                },
            },
            configuration: ResolvedCompilationConfiguration {
                compile_mode: CompileMode::Debug,
            },
            outputs: OutputRequest::FreezeArtifactAndEmitExecutable {
                artifact: PathBuf::from("/out/atlas.telosc"),
                executable: PathBuf::from("/out/server"),
            },
        }
    }

    fn rejected(mutate: impl FnOnce(&mut ResolvedBuildPlan)) -> PlanValidationError {
        let mut plan = plan();
        mutate(&mut plan);
        ValidatedBuildPlan::new(plan).expect_err("plan must be rejected")
    }

    #[test]
    fn well_formed_plan_validates() {
        ValidatedBuildPlan::new(plan()).expect("valid");
    }

    #[test]
    fn plan_numbering_does_not_change_normalized_identity() {
        let original = plan();
        // Reverse node order and remap every id.
        let remap = |id: PlanProjectId| PlanProjectId::new(2 - id.index() as u32);
        let mut permuted = original.clone();
        permuted.projects.reverse();
        for node in &mut permuted.projects {
            node.id = remap(node.id);
            for edge in &mut node.dependencies {
                edge.target = remap(edge.target);
            }
        }
        permuted.root = remap(permuted.root);
        permuted.request.target.owner = remap(permuted.request.target.owner);
        ValidatedBuildPlan::new(permuted.clone()).expect("permuted plan is still valid");
        assert_ne!(original.root, permuted.root);
        assert_eq!(original.normalized_graph(), permuted.normalized_graph());
    }

    #[test]
    fn dangling_edge_is_rejected() {
        let error = rejected(|plan| plan.projects[1].dependencies[0].target = PlanProjectId::new(9));
        assert!(matches!(error, PlanValidationError::AbsentProject { .. }), "{error}");
    }

    #[test]
    fn duplicate_plan_ids_are_rejected() {
        let error = rejected(|plan| plan.projects[2].id = PlanProjectId::new(1));
        assert!(matches!(error, PlanValidationError::NodeIdMismatch { position: 2, .. }), "{error}");
    }

    #[test]
    fn cycles_are_rejected() {
        let error = rejected(|plan| plan.projects[2].dependencies.push(edge("parse", 1, DependencyKind::Normal)));
        assert!(matches!(error, PlanValidationError::DependencyCycle(_)), "{error}");
    }

    #[test]
    fn unreachable_nodes_are_rejected() {
        let error = rejected(|plan| {
            plan.projects[0].dependencies.truncate(1);
            plan.projects[1].dependencies.clear();
        });
        assert_eq!(error, PlanValidationError::UnreachableProject("text".into()));
    }

    #[test]
    fn duplicate_aliases_are_rejected() {
        let error = rejected(|plan| plan.projects[0].dependencies.push(edge("parse", 2, DependencyKind::Normal)));
        assert!(matches!(error, PlanValidationError::DuplicateAlias { .. }), "{error}");
    }

    #[test]
    fn version_requirements_are_rejected() {
        let error = rejected(|plan| plan.projects[1].package.version = "^1.4".into());
        assert!(matches!(error, PlanValidationError::UnresolvedVersion { .. }), "{error}");
    }

    #[test]
    fn same_release_with_different_authority_conflicts() {
        let error = rejected(|plan| {
            plan.projects[2].package = identity("parse", "1.4.1", registry(3));
            plan.projects[2].input = artifact("parse", "1.4.1");
        });
        assert!(matches!(error, PlanValidationError::ConflictingPackageAuthority { .. }), "{error}");
    }

    #[test]
    fn identical_package_in_two_nodes_must_be_shared() {
        let error = rejected(|plan| {
            plan.projects[2].package = plan.projects[1].package.clone();
            plan.projects[2].input = artifact("parse", "1.4.1");
        });
        assert_eq!(error, PlanValidationError::DuplicatePackage("parse".into()));
    }

    #[test]
    fn artifact_for_another_package_fails_closed() {
        let error = rejected(|plan| plan.projects[1].input = artifact("other", "1.4.1"));
        assert!(matches!(error, PlanValidationError::ArtifactAuthorityMismatch { .. }), "{error}");
    }

    #[test]
    fn root_must_be_source() {
        let error = rejected(|plan| plan.projects[0].input = artifact("atlas", "1.0.0"));
        assert_eq!(error, PlanValidationError::RootNotSource("atlas".into()));
    }

    #[test]
    fn normal_plan_without_exact_universe_is_rejected_not_bootstrapped() {
        let error = rejected(|plan| {
            if let UniverseAuthority::Artifact(universe) = &mut plan.universe {
                universe.digest = ArtifactDigest::ZERO;
            }
        });
        assert!(matches!(error, PlanValidationError::IncompleteUniverse(_)), "{error}");
        let error = rejected(|plan| {
            if let UniverseAuthority::Artifact(universe) = &mut plan.universe {
                universe.compatibility = "compat-2".into();
            }
        });
        assert!(matches!(error, PlanValidationError::UniverseCompatibilityMismatch { .. }), "{error}");
    }

    #[test]
    fn dev_dependencies_need_a_development_target() {
        let error = rejected(|plan| plan.projects[0].dependencies[0].kind = DependencyKind::Dev);
        assert!(matches!(error, PlanValidationError::DevDependencyInProductionPlan { .. }), "{error}");

        let mut dev = plan();
        dev.projects[0].dependencies[0].kind = DependencyKind::Dev;
        dev.request = BuildRequest {
            action: BuildAction::Test,
            target: SelectedTarget {
                owner: PlanProjectId::new(0),
                target: RequestedTarget::Test(TargetName("parser".into())),
                entry: Some(ModulePath::root()),
            },
        };
        dev.outputs = OutputRequest::EmitExecutable {
            executable: PathBuf::from("/out/parser-test"),
        };
        ValidatedBuildPlan::new(dev).expect("dev edge is valid with a test target");

        let error = rejected(|plan| {
            plan.projects[1].dependencies[0].kind = DependencyKind::Dev;
            plan.request.target.target = RequestedTarget::Test(TargetName("parser".into()));
            plan.request.action = BuildAction::Test;
            plan.outputs = OutputRequest::EmitExecutable {
                executable: PathBuf::from("/out/t"),
            };
        });
        assert!(matches!(error, PlanValidationError::DevDependencyOfDependency { .. }), "{error}");
    }

    #[test]
    fn target_must_be_exact_and_owned_by_root() {
        let error = rejected(|plan| plan.request.target.owner = PlanProjectId::new(1));
        assert_eq!(error, PlanValidationError::TargetOwnerNotRoot);
        let error = rejected(|plan| plan.request.target.entry = None);
        assert!(matches!(error, PlanValidationError::TargetEntry(_)), "{error}");
        let error = rejected(|plan| plan.request.action = BuildAction::Test);
        assert!(matches!(error, PlanValidationError::ActionTargetMismatch { .. }), "{error}");
    }

    #[test]
    fn outputs_must_fit_the_request() {
        let error = rejected(|plan| plan.outputs = OutputRequest::CheckOnly);
        assert!(matches!(error, PlanValidationError::OutputMismatch(_)), "{error}");
        let error = rejected(|plan| {
            plan.request.target.target = RequestedTarget::Library;
            plan.outputs = OutputRequest::EmitExecutable {
                executable: PathBuf::from("/out/x"),
            };
        });
        assert!(matches!(error, PlanValidationError::OutputMismatch(_)), "{error}");
    }

    #[test]
    fn development_overlay_cannot_freeze_the_package_artifact() {
        let error = rejected(|plan| {
            plan.request.action = BuildAction::Test;
            plan.request.target.target = RequestedTarget::Test(TargetName("parser".into()));
        });
        assert!(matches!(error, PlanValidationError::OutputMismatch(_)), "{error}");
    }
}
