//! Unified, pure dependency graph resolution combining manifests, lockfiles, and registries.
//!
//! Conforms to INV-R1, INV-R2, INV-R3, INV-R4, INV-C1, INV-P1.
//!
//! Dependency resolution computes an exact `ProjectGraph`, a candidate `Archon.lock`,
//! and a `ResolutionChanges` delta. It never modifies `Archon.lock` or `Archon.toml` on disk.

use crate::build::BuildError;
use crate::cache::{CacheError, PackageSourceCache};
use crate::graph::{GraphNode, ProjectGraph, ResolvedPackageSource};
use crate::lockfile::{LockIndex, Lockfile, LockfileError};
use crate::registry::{PackageRegistry, PackageReleaseCoordinate, RegistryError, RegistryId, RegistryManager, ReleaseMetadataV1, SourceDigest};
use phalcom_modules::identity::ModuleComponent;
use phalcom_modules::manifest::{DependencySpec, Manifest, PackageName};
use std::collections::{BTreeSet, HashMap};
use std::path::{Path, PathBuf};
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

/// Input request passed to the pure dependency resolver.
pub struct ResolveRequest<'a> {
    /// Canonical directory of the root package.
    pub root_dir: &'a Path,
    /// Path to the root `Archon.toml`.
    pub manifest_path: &'a Path,
    /// The root manifest. Can be an in-memory candidate during `add` or `remove`.
    pub root_manifest: &'a Manifest,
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
    /// The resolved package graph, topologically ordered (dependencies first, root last).
    pub graph: ProjectGraph,
    /// The projected candidate lockfile, if the project has dependencies.
    pub lockfile: Option<Lockfile>,
    /// Summary of changes relative to the existing lockfile snapshot.
    pub changes: ResolutionChanges,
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

/// Resolves the exact dependency graph for a project without modifying disk state.
pub fn resolve_project_graph(request: &ResolveRequest<'_>) -> Result<ResolutionResult, ResolveError> {
    let lock_index = LockIndex::build(request.existing_lock).map_err(|e| match e {
        LockfileError::DuplicatePackage(p) => ResolveError::DuplicateLockedPackage(p),
        other => ResolveError::Lockfile(other),
    })?;

    let resolver = Resolver {
        request,
        nodes: Vec::new(),
        positions: HashMap::new(),
        package_versions: HashMap::new(),
        visiting: Vec::new(),
        lock_index,
    };

    resolver.resolve()
}

struct Resolver<'a> {
    request: &'a ResolveRequest<'a>,
    nodes: Vec<GraphNode>,
    positions: HashMap<PathBuf, usize>,
    package_versions: HashMap<PackageName, (semver::Version, PathBuf)>,
    visiting: Vec<PathBuf>,
    lock_index: LockIndex<'a>,
}

impl<'a> Resolver<'a> {
    fn resolve(mut self) -> Result<ResolutionResult, ResolveError> {
        self.visit_root()?;

        let graph = ProjectGraph { nodes: self.nodes };

        // Generate projected candidate lockfile
        let candidate_lock = Lockfile::candidate_from_graph(&graph)?;

        // If locked mode is enforced, verify exact adherence
        if self.request.policy.locked {
            if let Some(existing) = self.request.existing_lock {
                existing.verify_exact_graph(&graph).map_err(|_| ResolveError::LockfileOutdated)?;
            } else if candidate_lock.is_some() {
                return Err(ResolveError::LockfileOutdated);
            }
        }

        // Compute resolution changes
        let changes = compute_changes(self.request.existing_lock, &candidate_lock);

        Ok(ResolutionResult {
            graph,
            lockfile: candidate_lock,
            changes,
        })
    }

    fn visit_root(&mut self) -> Result<usize, ResolveError> {
        let root_dir = self.request.root_dir.to_path_buf();
        self.visiting.push(root_dir.clone());

        let mut dependencies = Vec::new();
        for (alias, spec) in &self.request.root_manifest.dependencies {
            let dep_idx = self.resolve_edge(alias, spec, &root_dir)?;
            dependencies.push((alias.clone(), dep_idx));
        }

        let mut dev_dependencies = Vec::new();
        for (alias, spec) in &self.request.root_manifest.dev_dependencies {
            let dep_idx = self.resolve_edge(alias, spec, &root_dir)?;
            dev_dependencies.push((alias.clone(), dep_idx));
        }

        self.visiting.pop();

        let pos = self.nodes.len();
        self.nodes.push(GraphNode {
            root_dir: root_dir.clone(),
            manifest: self.request.root_manifest.clone(),
            source: ResolvedPackageSource::Workspace,
            dependencies,
            dev_dependencies,
        });
        self.positions.insert(root_dir, pos);
        Ok(pos)
    }

    fn resolve_edge(&mut self, alias: &ModuleComponent, spec: &DependencySpec, parent_root: &Path) -> Result<usize, ResolveError> {
        match spec {
            DependencySpec::Path { path } => self.resolve_path_edge(alias, path, parent_root),
            DependencySpec::Registry { package, requirement } => self.resolve_registry_edge(alias, package, requirement),
        }
    }

    fn resolve_path_edge(&mut self, alias: &ModuleComponent, rel_path: &Path, parent_root: &Path) -> Result<usize, ResolveError> {
        let target_dir = if rel_path.is_absolute() {
            rel_path.to_path_buf()
        } else {
            parent_root.join(rel_path)
        };

        let canonical_target = target_dir.canonicalize().map_err(|e| ResolveError::Manifest {
            path: target_dir.clone(),
            message: e.to_string(),
        })?;

        if let Some(pos) = self.positions.get(&canonical_target) {
            return Ok(*pos);
        }

        // Cycle check
        if let Some(start) = self.visiting.iter().position(|p| p == &canonical_target) {
            let chain = self.visiting[start..]
                .iter()
                .map(|p| p.display().to_string())
                .chain(std::iter::once(canonical_target.display().to_string()))
                .collect::<Vec<_>>();
            return Err(BuildError::Cycle(chain.join(" -> ")).into());
        }

        let manifest_path = canonical_target.join(crate::discovery::MANIFEST_NAME);
        let manifest = Manifest::load_file(&manifest_path).map_err(|e| ResolveError::Manifest {
            path: manifest_path.clone(),
            message: e.to_string(),
        })?;

        if manifest.lib.is_none() {
            return Err(BuildError::DependencyWithoutLibrary {
                package: self.request.root_manifest.package.name.to_string(),
                alias: alias.to_string(),
            }
            .into());
        }

        // Single-version rule check
        let pkg_name = manifest.package.name.clone();
        if let Some((existing_ver, existing_root)) = self.package_versions.get(&pkg_name) {
            if existing_ver != &manifest.package.version || existing_root != &canonical_target {
                return Err(ResolveError::VersionConflict {
                    package: pkg_name.as_str().to_string(),
                    reasons: format!(
                        "resolved v{existing_ver} from `{}` and v{} from `{}`",
                        existing_root.display(),
                        manifest.package.version,
                        canonical_target.display()
                    ),
                });
            }
        } else {
            self.package_versions
                .insert(pkg_name, (manifest.package.version.clone(), canonical_target.clone()));
        }

        // Lossless lock source computation
        let lock_source = compute_lossless_relative_path(self.request.root_dir, &canonical_target)?;

        self.visiting.push(canonical_target.clone());

        let mut dependencies = Vec::new();
        for (child_alias, child_spec) in &manifest.dependencies {
            let dep_idx = self.resolve_edge(child_alias, child_spec, &canonical_target)?;
            dependencies.push((child_alias.clone(), dep_idx));
        }

        self.visiting.pop();

        let pos = self.nodes.len();
        self.nodes.push(GraphNode {
            root_dir: canonical_target.clone(),
            manifest,
            source: ResolvedPackageSource::Path {
                canonical_root: canonical_target.clone(),
                lock_source,
            },
            dependencies,
            dev_dependencies: Vec::new(),
        });
        self.positions.insert(canonical_target, pos);
        Ok(pos)
    }

    fn resolve_registry_edge(&mut self, alias: &ModuleComponent, package: &PackageName, requirement: &semver::VersionReq) -> Result<usize, ResolveError> {
        let registry_id = RegistryId::local();
        let maybe_registry = self.request.registries.get(&registry_id);
        let is_unlocked = self.request.policy.unlock.contains(package);
        let locked_entry = self.lock_index.get(package.as_str());

        let mut cached_path: Option<PathBuf> = None;
        let selected_release: ReleaseMetadataV1;

        if !is_unlocked && let Some(locked) = locked_entry {
            let locked_ver = semver::Version::parse(&locked.version).map_err(|e| ResolveError::Manifest {
                path: self.request.manifest_path.to_path_buf(),
                message: format!("invalid locked semver for `{}`: {e}", locked.name),
            })?;

            if requirement.matches(&locked_ver) {
                let digest_opt = locked.digest().and_then(|d| SourceDigest::parse(d).ok());
                if let Some(digest) = &digest_opt {
                    let key = crate::cache::ReleaseCacheKey {
                        registry: registry_id.clone(),
                        package: package.clone(),
                        version: locked_ver.clone(),
                        source_digest: *digest,
                    };
                    if let Some(dir) = self.request.cache.probe(&key) {
                        cached_path = Some(dir);
                    }
                }

                if let Some(path) = cached_path {
                    cached_path = Some(path);
                    selected_release = ReleaseMetadataV1 {
                        schema: 1,
                        coordinate: PackageReleaseCoordinate {
                            registry: registry_id.clone(),
                            package: package.clone(),
                            version: locked_ver.clone(),
                        },
                        namespace: package.identity().clone(),
                        source_digest: digest_opt.unwrap_or_else(|| SourceDigest::compute(locked_ver.to_string().as_bytes())),
                        dependencies: Vec::new(),
                        yanked: false,
                    };
                } else if self.request.policy.offline {
                    return Err(ResolveError::OfflineMiss {
                        package: package.to_string(),
                        version: locked_ver.to_string(),
                    });
                } else if let Some(registry) = maybe_registry {
                    selected_release = registry.exact_release(package, &locked_ver)?;
                } else {
                    return Err(ResolveError::RegistryUnavailable {
                        alias: alias.to_string(),
                        registry: registry_id.to_string(),
                    });
                }
            } else if self.request.policy.locked {
                return Err(ResolveError::LockfileOutdated);
            } else if self.request.policy.offline {
                return Err(ResolveError::OfflineMiss {
                    package: package.to_string(),
                    version: requirement.to_string(),
                });
            } else if let Some(registry) = maybe_registry {
                selected_release = self.solve_newest_release(package, requirement, registry.as_ref())?;
            } else {
                return Err(ResolveError::RegistryUnavailable {
                    alias: alias.to_string(),
                    registry: registry_id.to_string(),
                });
            }
        } else if self.request.policy.locked {
            return Err(ResolveError::LockfileOutdated);
        } else if self.request.policy.offline {
            if let Some((ver, digest, dir)) = self.request.cache.find_highest_cached(&registry_id, package, requirement) {
                cached_path = Some(dir);
                selected_release = ReleaseMetadataV1 {
                    schema: 1,
                    coordinate: PackageReleaseCoordinate {
                        registry: registry_id.clone(),
                        package: package.clone(),
                        version: ver,
                    },
                    namespace: package.identity().clone(),
                    source_digest: digest,
                    dependencies: Vec::new(),
                    yanked: false,
                };
            } else {
                return Err(ResolveError::OfflineMiss {
                    package: package.to_string(),
                    version: requirement.to_string(),
                });
            }
        } else if let Some(registry) = maybe_registry {
            selected_release = self.solve_newest_release(package, requirement, registry.as_ref())?;
        } else {
            return Err(ResolveError::RegistryUnavailable {
                alias: alias.to_string(),
                registry: registry_id.to_string(),
            });
        }

        let materialized_dir = match cached_path {
            Some(dir) => dir,
            None => {
                let registry = maybe_registry.ok_or_else(|| ResolveError::RegistryUnavailable {
                    alias: alias.to_string(),
                    registry: registry_id.to_string(),
                })?;
                self.request.cache.materialize(registry.as_ref(), &selected_release)?
            }
        };
        let canonical_root = materialized_dir.canonicalize().map_err(|e| ResolveError::Manifest {
            path: materialized_dir.clone(),
            message: e.to_string(),
        })?;

        if let Some(pos) = self.positions.get(&canonical_root) {
            return Ok(*pos);
        }

        // Cycle check
        if let Some(start) = self.visiting.iter().position(|p| p == &canonical_root) {
            let chain = self.visiting[start..]
                .iter()
                .map(|p| p.display().to_string())
                .chain(std::iter::once(canonical_root.display().to_string()))
                .collect::<Vec<_>>();
            return Err(BuildError::Cycle(chain.join(" -> ")).into());
        }

        let manifest_path = canonical_root.join(crate::discovery::MANIFEST_NAME);
        let manifest = Manifest::load_file(&manifest_path).map_err(|e| ResolveError::Manifest {
            path: manifest_path.clone(),
            message: e.to_string(),
        })?;

        if manifest.lib.is_none() {
            return Err(BuildError::DependencyWithoutLibrary {
                package: self.request.root_manifest.package.name.to_string(),
                alias: alias.to_string(),
            }
            .into());
        }

        // Single-version rule check
        let pkg_name = manifest.package.name.clone();
        if let Some((existing_ver, existing_root)) = self.package_versions.get(&pkg_name) {
            if existing_ver != &manifest.package.version {
                return Err(ResolveError::VersionConflict {
                    package: pkg_name.as_str().to_string(),
                    reasons: format!(
                        "resolved v{existing_ver} from `{}` and v{} from `{}`",
                        existing_root.display(),
                        manifest.package.version,
                        canonical_root.display()
                    ),
                });
            }
        } else {
            self.package_versions
                .insert(pkg_name, (manifest.package.version.clone(), canonical_root.clone()));
        }

        self.visiting.push(canonical_root.clone());

        let mut dependencies = Vec::new();
        for (child_alias, child_spec) in &manifest.dependencies {
            let dep_idx = self.resolve_edge(child_alias, child_spec, &canonical_root)?;
            dependencies.push((child_alias.clone(), dep_idx));
        }

        self.visiting.pop();

        let pos = self.nodes.len();
        self.nodes.push(GraphNode {
            root_dir: canonical_root.clone(),
            manifest,
            source: ResolvedPackageSource::Registry {
                registry: selected_release.coordinate.registry,
                version: selected_release.coordinate.version,
                source_digest: selected_release.source_digest,
                materialized_root: canonical_root.clone(),
            },
            dependencies,
            dev_dependencies: Vec::new(),
        });
        self.positions.insert(canonical_root, pos);
        Ok(pos)
    }

    fn solve_newest_release(
        &self,
        package: &PackageName,
        requirement: &semver::VersionReq,
        registry: &dyn PackageRegistry,
    ) -> Result<ReleaseMetadataV1, ResolveError> {
        if self.request.policy.offline {
            if let Some((ver, digest, _)) = self.request.cache.find_highest_cached(registry.id(), package, requirement) {
                return Ok(ReleaseMetadataV1 {
                    schema: 1,
                    coordinate: PackageReleaseCoordinate {
                        registry: registry.id().clone(),
                        package: package.clone(),
                        version: ver,
                    },
                    namespace: package.identity().clone(),
                    source_digest: digest,
                    dependencies: Vec::new(),
                    yanked: false,
                });
            } else {
                return Err(ResolveError::OfflineMiss {
                    package: package.as_str().to_string(),
                    version: requirement.to_string(),
                });
            }
        }

        let releases = registry.query_releases(package)?;
        let matched = releases
            .into_iter()
            .filter(|r| !r.yanked && requirement.matches(&r.coordinate.version))
            .max_by(|a, b| a.coordinate.version.cmp(&b.coordinate.version));

        matched.ok_or_else(|| {
            ResolveError::Registry(RegistryError::VersionNotFound(
                requirement.to_string(),
                package.as_str().to_string(),
                registry.id().to_string(),
            ))
        })
    }
}

fn compute_changes(existing: Option<&Lockfile>, candidate_lock: &Option<Lockfile>) -> ResolutionChanges {
    let mut changes = ResolutionChanges::default();

    let cand_packages = candidate_lock.as_ref().map(|l| l.packages.as_slice()).unwrap_or(&[]);
    let exist_packages = existing.map(|l| l.packages.as_slice()).unwrap_or(&[]);

    let mut exist_map: HashMap<&str, semver::Version> = HashMap::new();
    for p in exist_packages {
        if let Ok(v) = semver::Version::parse(&p.version) {
            exist_map.insert(p.name.as_str(), v);
        }
    }

    let mut seen_in_cand = BTreeSet::new();
    for cand_pkg in cand_packages {
        seen_in_cand.insert(cand_pkg.name.as_str());
        if let Ok(cand_ver) = semver::Version::parse(&cand_pkg.version) {
            let prev_ver = exist_map.get(cand_pkg.name.as_str()).cloned();
            if prev_ver.as_ref() != Some(&cand_ver) {
                changes.lockfile_changed = true;
                if let Ok(pkg_name) = PackageName::parse(&cand_pkg.name) {
                    changes.selected.push(SelectedReleaseChange {
                        package: pkg_name,
                        previous_version: prev_ver,
                        selected_version: cand_ver,
                    });
                }
            }
        }
    }

    for exist_pkg in exist_packages {
        if !seen_in_cand.contains(exist_pkg.name.as_str()) {
            changes.lockfile_changed = true;
            if let Ok(pkg_name) = PackageName::parse(&exist_pkg.name) {
                changes.removed.push(pkg_name);
            }
        }
    }

    changes
}

fn compute_lossless_relative_path(root: &Path, target: &Path) -> Result<String, ResolveError> {
    // Losslessly compute relative path from root to target
    let rel = match pathdiff::diff_paths(target, root) {
        Some(p) => p,
        None => target.to_path_buf(),
    };
    let s = rel.to_str().ok_or_else(|| ResolveError::NonUtf8Path(rel.clone()))?;
    Ok(s.replace('\\', "/"))
}

mod pathdiff {
    use std::path::{Component, Path, PathBuf};

    pub fn diff_paths(path: &Path, base: &Path) -> Option<PathBuf> {
        if path.is_absolute() != base.is_absolute() {
            if path.is_absolute() { Some(PathBuf::from(path)) } else { None }
        } else {
            let mut ita = path.components();
            let mut itb = base.components();
            let mut comps: Vec<Component> = vec![];
            loop {
                match (ita.next(), itb.next()) {
                    (None, None) => break,
                    (Some(a), None) => {
                        comps.push(a);
                        comps.extend(ita.by_ref());
                        break;
                    }
                    (None, _) => comps.push(Component::ParentDir),
                    (Some(a), Some(b)) if comps.is_empty() && a == b => (),
                    (Some(a), Some(Component::CurDir)) => comps.push(a),
                    (Some(_), Some(Component::ParentDir)) => return None,
                    (Some(a), Some(_)) => {
                        comps.push(Component::ParentDir);
                        for _ in itb {
                            comps.push(Component::ParentDir);
                        }
                        comps.push(a);
                        comps.extend(ita.by_ref());
                        break;
                    }
                }
            }
            Some(comps.iter().map(|c| c.as_os_str()).collect())
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cache::{CacheMarker, PackageSourceCache, ReleaseCacheKey};
    use crate::lockfile::{LockedPackage, LockedRoot, Lockfile};
    use crate::registry::{RegistryId, SourceDigest};
    use phalcom_core::toolchain::plan::PackageOrigin;
    use phalcom_modules::manifest::PackageName;
    use std::fs;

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
        let marker = CacheMarker {
            schema: 1,
            registry: "local".into(),
            package: pkg_str.into(),
            version: ver_str.into(),
            source_digest: digest.to_string(),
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
            root: LockedRoot {
                name: "app".into(),
                namespace: "app".into(),
                version: "0.1.0".into(),
            },
            packages: vec![LockedPackage {
                name: "foo".into(),
                namespace: "foo".into(),
                version: "1.2.0".into(),
                source: "registry+local".into(),
                checksum: Some(digest_120.to_string()),
                source_digest: Some(digest_120.to_string()),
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
            existing_lock: Some(&lock),
            policy: &policy,
            registries: &registries,
            cache: &cache,
        };

        let res = resolve_project_graph(&req).expect("resolve succeeds");
        assert_eq!(res.graph.nodes.len(), 2);
        let foo_node = &res.graph.nodes[0];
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
            existing_lock: None,
            policy: &policy,
            registries: &registries,
            cache: &cache,
        };

        let build_res = resolve_project_graph(&req).expect("build resolve succeeds");
        let tree_res = resolve_project_graph(&req).expect("tree resolve succeeds");

        assert_eq!(build_res.graph.nodes.len(), tree_res.graph.nodes.len());
        assert_eq!(
            build_res.graph.nodes[0].manifest.package.version,
            tree_res.graph.nodes[0].manifest.package.version
        );
        assert_eq!(build_res.graph.nodes[0].source, tree_res.graph.nodes[0].source);
        match &build_res.graph.nodes[0].source {
            ResolvedPackageSource::Registry { registry, source_digest, .. } => {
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
            existing_lock: None,
            policy: &policy,
            registries: &registries,
            cache: &cache,
        };

        let err = resolve_project_graph(&req).expect_err("conflict expected");
        match err {
            ResolveError::VersionConflict { package, reasons } => {
                assert_eq!(package, "common");
                assert!(reasons.contains("1.0.0"));
                assert!(reasons.contains("2.0.0"));
            }
            other => panic!("expected VersionConflict, got {other:?}"),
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
                materialized_root: temp.path().to_path_buf(),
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
            },
            dependencies: vec![],
            dev_dependencies: vec![],
        };

        let origin = crate::build::package_origin(&node);
        assert_eq!(origin, PackageOrigin::Path);
    }
}
