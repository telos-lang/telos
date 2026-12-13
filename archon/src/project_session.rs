//! Reusable Archon project resolution and toolchain context.

use crate::build::Builder;
use crate::cli::{ArchonError, Common, ProjectCommon, TOOLCHAIN_ENV};
use crate::discovery;
use crate::graph::ProjectGraph;
use crate::manifest::Manifest;
use crate::toolchain::Toolchain;
use std::path::{Path, PathBuf};

/// Everything one Archon frontend needs: the resolved graph, loaded toolchain, and output directory.
pub struct ProjectContext {
    pub graph: ProjectGraph,
    pub toolchain: Toolchain,
    pub output_dir: PathBuf,
}

/// Builds the registry manager from an explicit path or `ARCHON_REGISTRY`.
pub fn build_registry_manager(explicit_reg: Option<&Path>) -> Result<crate::registry::RegistryManager, ArchonError> {
    let mut manager = crate::registry::RegistryManager::empty();
    if let Some(reg_path) = explicit_reg {
        let local = crate::registry::LocalRegistry::new(reg_path.to_path_buf()).map_err(|e| ArchonError::Run(e.to_string()))?;
        manager.register(std::sync::Arc::new(local));
    } else if let Some(reg_env) = std::env::var_os("ARCHON_REGISTRY") {
        let local = crate::registry::LocalRegistry::new(PathBuf::from(reg_env)).map_err(|e| ArchonError::Run(e.to_string()))?;
        manager.register(std::sync::Arc::new(local));
    }
    Ok(manager)
}

/// Opens a resolved project context using the standard Archon manifest, lockfile, registry, and toolchain policy.
pub fn open_project_context_with_details(
    manifest_path_opt: Option<&Path>,
    toolchain_opt: Option<&Path>,
    target_dir_opt: Option<&Path>,
    registry_opt: Option<&Path>,
    locked: bool,
    offline: bool,
) -> Result<ProjectContext, ArchonError> {
    let graph = resolve_standalone(manifest_path_opt, registry_opt, locked, offline)?;
    let toolchain_dir = Toolchain::select(toolchain_opt, std::env::var_os(TOOLCHAIN_ENV).map(PathBuf::from))?;
    let toolchain = Toolchain::load(&toolchain_dir)?;
    let root = &graph.nodes[graph.root()];
    let output_dir = target_dir_opt
        .map(Path::to_path_buf)
        .unwrap_or_else(|| root.root_dir.join(".telos").join("build").join("debug"));

    Ok(ProjectContext {
        graph,
        toolchain,
        output_dir,
    })
}

/// Run the same discovery, lockfile policy and resolver for resident checks.
pub(crate) fn resolve_standalone(
    manifest_path_opt: Option<&Path>,
    registry_opt: Option<&Path>,
    locked: bool,
    offline: bool,
) -> Result<ProjectGraph, ArchonError> {
    let current_dir = std::env::current_dir().map_err(|error| ArchonError::Run(error.to_string()))?;
    let (manifest_path, root_manifest) = crate::archon_perf_span_result!(
        telos_observability::PerfPhase::ArchonProjectDiscovery,
        || {
            let manifest_path = discovery::locate(manifest_path_opt, &current_dir)?;
            let root_manifest = telos_modules::manifest::Manifest::load_file(&manifest_path).map_err(|e| ArchonError::Manifest {
                path: manifest_path.clone(),
                error: telos_modules::manifest::ManifestError::Syntax(e.to_string()),
            })?;
            Ok::<_, ArchonError>((manifest_path, root_manifest))
        },
    )?;
    let root_dir = manifest_path.parent().unwrap_or_else(|| Path::new(".")).to_path_buf();
    let existing_lock = crate::lockfile::Lockfile::load_from_dir(&root_dir)
        .map_err(|e| ArchonError::custom(crate::diagnostics::ArchonDiagnostic::new(e.code(), e.to_string())))?;

    let reg_manager = build_registry_manager(registry_opt)?;
    let cache = crate::cache::PackageSourceCache::new(root_dir.join(".telos"));

    let policy = crate::resolve::ResolvePolicy {
        locked,
        offline,
        unlock: std::collections::BTreeSet::new(),
    };
    let resolve_req = crate::resolve::ResolveRequest {
        root_dir: &root_dir,
        manifest_path: &manifest_path,
        root_manifest: &root_manifest,
        workspace: None,
        existing_lock: existing_lock.as_ref(),
        policy: &policy,
        registries: &reg_manager,
        cache: &cache,
    };
    let res = crate::archon_perf_span_result!(
        telos_observability::PerfPhase::ArchonDependencyResolution,
        || {
            crate::resolve::resolve_project_graph(&resolve_req).map_err(|e| match e {
                crate::resolve::ResolveError::Build(b) => ArchonError::Build(b),
                other => ArchonError::custom(crate::diagnostics::ArchonDiagnostic::new(other.code(), other.to_string())),
            })
        },
    )?;

    if !locked && res.changes.lockfile_changed {
        if let Some(candidate_lock) = &res.lockfile {
            let mutation = crate::tx::ProjectMutation::begin(&root_dir, &manifest_path).map_err(|e| ArchonError::Run(e.to_string()))?;
            let s = candidate_lock.render();
            mutation
                .commit(crate::tx::ManifestCommit::Unchanged, crate::tx::LockfileCommit::Modified(s.as_bytes()))
                .map_err(|e| ArchonError::Run(e.to_string()))?;
        }
    }

    Ok(res.graph)
}

impl ProjectContext {
    pub fn open(common: &Common) -> Result<Self, ArchonError> {
        open_project_context_with_details(
            common.manifest_path.as_deref(),
            common.toolchain.as_deref(),
            common.target_dir.as_deref(),
            common.registry.as_deref(),
            common.locked,
            common.offline,
        )
    }

    pub fn open_project(common: &ProjectCommon) -> Result<Self, ArchonError> {
        open_project_context_with_details(
            common.manifest_path.as_deref(),
            common.toolchain.as_deref(),
            common.target_dir.as_deref(),
            common.registry.as_deref(),
            common.locked,
            common.offline,
        )
    }

    pub fn manifest(&self) -> &Manifest {
        &self.graph.nodes[self.graph.root()].manifest
    }

    pub fn builder(&self) -> Builder<'_> {
        Builder::new(&self.toolchain, &self.graph, self.output_dir.clone())
    }
}
