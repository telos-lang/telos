//! Unified dependency graph resolution combining manifests, lockfiles, and registries.

use crate::build::{BuildError, GraphNode, ProjectGraph};
use crate::lockfile::{LockedPackage, LockedRoot, Lockfile, remove_lockfile};
use crate::registry::{LocalRegistry, RegistrySource};
use phalcom_modules::identity::ModuleComponent;
use phalcom_modules::manifest::{DependencySpec, Manifest};
use std::collections::{BTreeMap, HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use thiserror::Error;

/// Configuration for dependency resolution.
#[derive(Clone, Default)]
pub struct ResolveOptions {
    /// Enforce exact adherence to `Archon.lock`.
    pub locked: bool,
    /// Do not contact network or unmaterialized sources.
    pub offline: bool,
    /// Do not mutate `Archon.lock` on disk (used by read-only inspection commands).
    pub read_only: bool,
    /// Optional registry source override.
    pub registry: Option<Arc<dyn RegistrySource>>,
    /// Root directory for registry cache.
    pub cache_root: Option<PathBuf>,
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
    VersionConflict { package: String, reasons: String },

    #[error("package `{0}` was not found in registry")]
    PackageNotFound(String),

    #[error("registry error: {0}")]
    Registry(#[from] crate::registry::RegistryError),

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
            Self::PackageNotFound(_) => "ARCHON-DEP-NOT-FOUND",
            Self::Registry(reg_err) => reg_err.code(),
            Self::Build(BuildError::Cycle(_)) => "ARCHON-DEP-CYCLE",
            Self::Build(BuildError::DependencyWithoutLibrary { .. }) => "ARCHON-DEP-NO-LIBRARY",
            _ => "ARCHON-RESOLVE-ERROR",
        }
    }
}

/// Resolves the full dependency graph for the package at `manifest_path`.
pub fn resolve_project_graph(manifest_path: &Path, options: &ResolveOptions) -> Result<ProjectGraph, ResolveError> {
    let canonical_manifest = manifest_path.canonicalize().map_err(|e| ResolveError::Manifest {
        path: manifest_path.to_path_buf(),
        message: e.to_string(),
    })?;
    let root_dir = canonical_manifest.parent().expect("manifest has parent directory").to_path_buf();

    let root_manifest = Manifest::load_file(&canonical_manifest).map_err(|e| ResolveError::Manifest {
        path: canonical_manifest.clone(),
        message: e.to_string(),
    })?;

    let existing_lockfile = Lockfile::load_from_dir(&root_dir).map_err(|e| ResolveError::Manifest {
        path: canonical_manifest.clone(),
        message: e.to_string(),
    })?;

    if options.locked {
        if let Some(lock) = &existing_lockfile {
            if lock.root.name != root_manifest.package.name.spelling() || lock.root.version != root_manifest.package.version.to_string() {
                return Err(ResolveError::LockfileOutdated);
            }
            for (alias, spec) in root_manifest.dependencies.iter().chain(root_manifest.dev_dependencies.iter()) {
                let (dep_name, req_opt) = match spec {
                    DependencySpec::Path { path } => {
                        let loc = if path.is_absolute() { path.clone() } else { root_dir.join(path) };
                        if let Ok(m) = Manifest::load_file(loc.join(crate::discovery::MANIFEST_NAME)) {
                            (m.package.name.spelling().to_string(), None)
                        } else {
                            (alias.to_string(), None)
                        }
                    }
                    DependencySpec::Registry { package, requirement } => (package.to_string(), Some(requirement)),
                };
                let Some(locked_pkg) = lock.packages.iter().find(|p| p.name == dep_name) else {
                    return Err(ResolveError::LockfileOutdated);
                };
                if let Some(req) = req_opt {
                    if let Ok(ver) = semver::Version::parse(&locked_pkg.version) {
                        if !req.matches(&ver) {
                            return Err(ResolveError::LockfileOutdated);
                        }
                    } else {
                        return Err(ResolveError::LockfileOutdated);
                    }
                }
            }
        } else if !root_manifest.dependencies.is_empty() || !root_manifest.dev_dependencies.is_empty() {
            return Err(ResolveError::LockfileOutdated);
        }
    }

    let cache_root = options.cache_root.clone().unwrap_or_else(|| root_dir.join(".telos"));

    // Registry discovery: option override, ARCHON_REGISTRY env var, or local fallback
    let registry: Option<Arc<dyn RegistrySource>> = if let Some(reg) = &options.registry {
        Some(reg.clone())
    } else if let Some(reg_env) = std::env::var_os("ARCHON_REGISTRY") {
        let p = PathBuf::from(reg_env);
        if p.is_dir() {
            LocalRegistry::new(p).ok().map(|r| Arc::new(r) as Arc<dyn RegistrySource>)
        } else {
            None
        }
    } else {
        None
    };

    // State for resolution
    let mut resolved_nodes: Vec<GraphNode> = Vec::new();
    let mut positions: BTreeMap<PathBuf, usize> = BTreeMap::new();
    let mut visiting_stack: Vec<PathBuf> = Vec::new();
    let mut locked_packages: Vec<LockedPackage> = Vec::new();
    let mut package_versions: HashMap<String, semver::Version> = HashMap::new();

    // Visit root package
    visit_node(
        &canonical_manifest,
        &root_manifest,
        &root_dir,
        &root_dir,
        true,
        None,
        &mut resolved_nodes,
        &mut positions,
        &mut visiting_stack,
        &mut locked_packages,
        &mut package_versions,
        options,
        registry.as_deref(),
        existing_lockfile.as_ref(),
        &cache_root,
    )?;

    // Handle lockfile updates
    if !options.read_only {
        let has_any_deps = !root_manifest.dependencies.is_empty() || !root_manifest.dev_dependencies.is_empty();
        if has_any_deps {
            if !options.locked {
                let mut reachable_names = HashSet::new();
                for node in &resolved_nodes {
                    if node.root_dir != root_dir {
                        reachable_names.insert(node.manifest.package.name.spelling().to_string());
                    }
                }
                let mut new_lockfile = Lockfile {
                    version: 1,
                    root: LockedRoot {
                        name: root_manifest.package.name.spelling().to_string(),
                        namespace: root_manifest.package.namespace.to_string(),
                        version: root_manifest.package.version.to_string(),
                    },
                    packages: locked_packages,
                };
                new_lockfile.prune_unreachable(&reachable_names);
                let _ = new_lockfile.save_to_dir(&root_dir);
            }
        } else {
            let _ = remove_lockfile(&root_dir);
        }
    }

    Ok(ProjectGraph { nodes: resolved_nodes })
}

#[allow(clippy::too_many_arguments)]
fn visit_node(
    _manifest_path: &Path,
    manifest: &Manifest,
    root_dir: &Path,
    project_root_dir: &Path,
    is_root: bool,
    locked_source_info: Option<(String, Option<String>)>,
    nodes: &mut Vec<GraphNode>,
    positions: &mut BTreeMap<PathBuf, usize>,
    stack: &mut Vec<PathBuf>,
    locked_packages: &mut Vec<LockedPackage>,
    package_versions: &mut HashMap<String, semver::Version>,
    options: &ResolveOptions,
    registry: Option<&dyn RegistrySource>,
    existing_lockfile: Option<&Lockfile>,
    cache_root: &Path,
) -> Result<usize, ResolveError> {
    if let Some(pos) = positions.get(root_dir) {
        return Ok(*pos);
    }

    if let Some(start) = stack.iter().position(|visiting| visiting == root_dir) {
        let chain = stack[start..]
            .iter()
            .map(|p| p.as_path())
            .chain(std::iter::once(root_dir))
            .map(|path| path.display().to_string())
            .collect::<Vec<_>>();
        return Err(BuildError::Cycle(chain.join(" -> ")).into());
    }

    if !is_root {
        let pkg_id = manifest.package.name.as_str().to_string();
        if let Some(existing_ver) = package_versions.get(&pkg_id) {
            if existing_ver != &manifest.package.version {
                return Err(ResolveError::VersionConflict {
                    package: manifest.package.name.spelling().to_string(),
                    reasons: format!("resolved both v{existing_ver} and v{}", manifest.package.version),
                });
            }
        } else {
            package_versions.insert(pkg_id, manifest.package.version.clone());
        }
    }

    stack.push(root_dir.to_path_buf());

    let mut dependencies = Vec::new();
    for (alias, spec) in &manifest.dependencies {
        let (dep_pos, locked_dep_info) = resolve_dependency_edge(
            alias,
            spec,
            root_dir,
            project_root_dir,
            manifest,
            nodes,
            positions,
            stack,
            locked_packages,
            package_versions,
            options,
            registry,
            existing_lockfile,
            cache_root,
        )?;
        dependencies.push((alias.clone(), dep_pos));
        let _ = locked_dep_info;
    }

    let mut dev_dependencies = Vec::new();
    if is_root {
        for (alias, spec) in &manifest.dev_dependencies {
            let (dep_pos, _) = resolve_dependency_edge(
                alias,
                spec,
                root_dir,
                project_root_dir,
                manifest,
                nodes,
                positions,
                stack,
                locked_packages,
                package_versions,
                options,
                registry,
                existing_lockfile,
                cache_root,
            )?;
            dev_dependencies.push((alias.clone(), dep_pos));
        }
    }

    stack.pop();

    let pos = nodes.len();
    nodes.push(GraphNode {
        root_dir: root_dir.to_path_buf(),
        manifest: manifest.clone(),
        dependencies,
        dev_dependencies,
    });
    positions.insert(root_dir.to_path_buf(), pos);

    if !is_root {
        // Record locked package entry
        let pkg_name = manifest.package.name.spelling().to_string();
        if !locked_packages.iter().any(|p| p.name == pkg_name) {
            let (source_str, checksum) = locked_source_info.unwrap_or_else(|| (format!("path+{}", root_dir.display()), None));
            let mut dep_strings = Vec::new();
            for (_alias, dep_node_idx) in &nodes[pos].dependencies {
                let dep_pkg = &nodes[*dep_node_idx].manifest.package;
                dep_strings.push(format!("{} {}", dep_pkg.name.spelling(), dep_pkg.version));
            }
            locked_packages.push(LockedPackage {
                name: pkg_name,
                namespace: manifest.package.namespace.to_string(),
                version: manifest.package.version.to_string(),
                source: source_str,
                checksum,
                dependencies: dep_strings,
            });
        }
    }

    Ok(pos)
}

#[allow(clippy::too_many_arguments)]
fn resolve_dependency_edge(
    alias: &ModuleComponent,
    spec: &DependencySpec,
    parent_root_dir: &Path,
    project_root_dir: &Path,
    parent_manifest: &Manifest,
    nodes: &mut Vec<GraphNode>,
    positions: &mut BTreeMap<PathBuf, usize>,
    stack: &mut Vec<PathBuf>,
    locked_packages: &mut Vec<LockedPackage>,
    package_versions: &mut HashMap<String, semver::Version>,
    options: &ResolveOptions,
    registry: Option<&dyn RegistrySource>,
    existing_lockfile: Option<&Lockfile>,
    cache_root: &Path,
) -> Result<(usize, Option<String>), ResolveError> {
    match spec {
        DependencySpec::Path { path } => {
            let dep_dir = if path.is_absolute() { path.clone() } else { parent_root_dir.join(path) };
            let dep_canon = dep_dir.canonicalize().map_err(|e| ResolveError::Manifest {
                path: dep_dir.clone(),
                message: e.to_string(),
            })?;
            let dep_manifest_path = dep_canon.join(crate::discovery::MANIFEST_NAME);
            let dep_manifest = Manifest::load_file(&dep_manifest_path).map_err(|e| ResolveError::Manifest {
                path: dep_manifest_path.clone(),
                message: e.to_string(),
            })?;

            if dep_manifest.lib.is_none() {
                return Err(BuildError::DependencyWithoutLibrary {
                    package: parent_manifest.package.name.to_string(),
                    alias: alias.to_string(),
                }
                .into());
            }

            let rel_str =
                crate::dep_spec::normalize_relative_dep_path(project_root_dir, &dep_canon).unwrap_or_else(|_| path.to_string_lossy().replace('\\', "/"));
            let source = format!("path+{rel_str}");

            let pos = visit_node(
                &dep_manifest_path,
                &dep_manifest,
                &dep_canon,
                project_root_dir,
                false,
                Some((source, None)),
                nodes,
                positions,
                stack,
                locked_packages,
                package_versions,
                options,
                registry,
                existing_lockfile,
                cache_root,
            )?;
            Ok((pos, None))
        }
        DependencySpec::Registry { package, requirement } => {
            // Check if existing lockfile has this package
            let locked_entry = existing_lockfile.and_then(|lock| {
                lock.packages
                    .iter()
                    .find(|p| p.name == package.as_str() || p.name == package.spelling())
                    .and_then(|p| semver::Version::parse(&p.version).ok().map(|v| (v, p.checksum.clone())))
            });
            let locked_ver = locked_entry.as_ref().map(|(v, _)| v);

            if options.offline || registry.is_none() {
                if let Some((cached_path, ver)) = find_cached_registry_package(cache_root, package, requirement, locked_ver) {
                    let dep_manifest_path = cached_path.join(crate::discovery::MANIFEST_NAME);
                    let dep_manifest = Manifest::load_file(&dep_manifest_path).map_err(|e| ResolveError::Manifest {
                        path: dep_manifest_path.clone(),
                        message: e.to_string(),
                    })?;
                    let cksum = locked_entry.and_then(|(lv, c)| if lv == ver { c } else { None });
                    let pos = visit_node(
                        &dep_manifest_path,
                        &dep_manifest,
                        &cached_path,
                        project_root_dir,
                        false,
                        Some(("registry+default".to_string(), cksum)),
                        nodes,
                        positions,
                        stack,
                        locked_packages,
                        package_versions,
                        options,
                        registry,
                        existing_lockfile,
                        cache_root,
                    )?;
                    return Ok((pos, Some(ver.to_string())));
                } else if options.offline {
                    return Err(ResolveError::OfflineMiss {
                        package: package.to_string(),
                        version: requirement.to_string(),
                    });
                }
            }

            let Some(reg) = registry else {
                return Err(BuildError::RegistryUnavailable {
                    package: parent_manifest.package.name.to_string(),
                    alias: alias.to_string(),
                    registry_package: package.to_string(),
                }
                .into());
            };

            let entries = reg.query_package(package)?;
            let chosen_entry = if let Some(lver) = locked_ver {
                if requirement.matches(lver) {
                    entries.iter().find(|e| &e.version == lver).cloned()
                } else if options.locked {
                    return Err(ResolveError::LockfileOutdated);
                } else {
                    None
                }
            } else if options.locked {
                return Err(ResolveError::LockfileOutdated);
            } else {
                None
            };

            let chosen_entry = match chosen_entry {
                Some(e) => e,
                None => {
                    // Pick highest matching non-yanked version
                    entries
                        .iter()
                        .filter(|e| !e.yanked && requirement.matches(&e.version))
                        .max_by_key(|e| &e.version)
                        .cloned()
                        .ok_or_else(|| {
                            ResolveError::Registry(crate::registry::RegistryError::VersionNotFound(
                                requirement.to_string(),
                                package.spelling().to_string(),
                                reg.registry_id().to_string(),
                            ))
                        })?
                }
            };

            // Materialize
            let materialized = reg.materialize(&chosen_entry, cache_root)?;
            let dep_manifest_path = materialized.path.join(crate::discovery::MANIFEST_NAME);
            let dep_manifest = Manifest::load_file(&dep_manifest_path).map_err(|e| ResolveError::Manifest {
                path: dep_manifest_path.clone(),
                message: e.to_string(),
            })?;

            let source = format!("registry+{}", reg.registry_id());
            let checksum = if chosen_entry.checksum.is_empty() {
                None
            } else {
                Some(chosen_entry.checksum.clone())
            };

            let pos = visit_node(
                &dep_manifest_path,
                &dep_manifest,
                &materialized.path,
                project_root_dir,
                false,
                Some((source, checksum)),
                nodes,
                positions,
                stack,
                locked_packages,
                package_versions,
                options,
                Some(reg),
                existing_lockfile,
                cache_root,
            )?;

            Ok((pos, Some(chosen_entry.version.to_string())))
        }
    }
}

fn find_cached_registry_package(
    cache_root: &Path,
    package: &phalcom_modules::manifest::PackageName,
    requirement: &semver::VersionReq,
    locked_ver: Option<&semver::Version>,
) -> Option<(PathBuf, semver::Version)> {
    let cache_src = cache_root.join("registry").join("src");
    if !cache_src.is_dir() {
        return None;
    }
    let mut matches = Vec::new();
    if let Ok(reg_dirs) = std::fs::read_dir(&cache_src) {
        for reg_dir in reg_dirs.flatten() {
            if let Ok(pkg_dirs) = std::fs::read_dir(reg_dir.path()) {
                for pkg_dir in pkg_dirs.flatten() {
                    let fname = pkg_dir.file_name().to_string_lossy().to_string();
                    let rest = fname
                        .strip_prefix(&format!("{}-", package.as_str()))
                        .or_else(|| fname.strip_prefix(&format!("{}-", package.spelling())));
                    if let Some(rest) = rest
                        && let Ok(ver) = semver::Version::parse(rest)
                        && requirement.matches(&ver)
                    {
                        matches.push((pkg_dir.path(), ver));
                    }
                }
            }
        }
    }
    if let Some(lver) = locked_ver
        && let Some(found) = matches.iter().find(|(_, v)| v == lver)
    {
        return Some(found.clone());
    }
    matches.into_iter().max_by(|a, b| a.1.cmp(&b.1))
}
