//! Incremental compilation engine coordinating package state, freshness authorities, and publication.

use super::manifest::{GenerationManifest, MANIFEST_SCHEMA_VERSION};
use super::state::{PackageStateDir, SourceStatIndex, StateDirError};
use phalcom_compiler_artifact::digest::{ArtifactDigest, ArtifactHasher, DOMAIN_SOURCE};
use std::collections::BTreeMap;
use std::fs::{self, OpenOptions};
use std::io::Write as _;
use std::path::Path;
use telos_producer_fingerprint::{PRODUCER, ProducerFamily, ProducerFingerprints};
use thiserror::Error;

const DOMAIN_BUILD_KEY: &str = "telos:build-key";

/// Failpoint hook for crash injection testing.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum FailPoint {
    /// Before invoking compiler build step.
    BeforeBuild,
    /// After compiler build step.
    AfterBuild,
    /// After candidate encode.
    AfterEncode,
    /// After candidate validation.
    AfterValidate,
    /// Before committing current pointer (Steps 6-10).
    BeforeCommit,
    /// After committing current pointer, before projection.
    AfterCommitBeforeProjection,
    /// Before writing output projection.
    BeforeProjection,
}

thread_local! {
    static ACTIVE_FAILPOINT: std::cell::Cell<Option<FailPoint>> = const { std::cell::Cell::new(None) };
}

/// Sets the thread-local active failpoint for crash injection testing.
pub fn set_failpoint(point: Option<FailPoint>) {
    ACTIVE_FAILPOINT.with(|cell| cell.set(point));
}

fn check_failpoint(point: FailPoint) -> Result<(), BuildError> {
    let active = ACTIVE_FAILPOINT.with(|cell| cell.get());
    if active == Some(point) {
        ACTIVE_FAILPOINT.with(|cell| cell.set(None));
        return Err(BuildError::InjectedCrash(point));
    }
    Ok(())
}

/// Errors arising during an incremental or cold build.
#[derive(Debug, Error)]
pub enum BuildError {
    /// State directory operation failure.
    #[error("state error: {0}")]
    State(#[from] StateDirError),
    /// File I/O failure.
    #[error("I/O error: {0}")]
    Io(#[from] std::io::Error),
    /// The compilation step failed.
    #[error("compilation failed: {0}")]
    Compilation(String),
    /// Candidate validation failed.
    #[error("candidate artifact invalid: {0}")]
    Validation(String),
    /// Injected crash for verification.
    #[error("injected failpoint crash: {0:?}")]
    InjectedCrash(FailPoint),
}

/// Outcome classification of one build request.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum Disposition {
    /// Current generation is fresh. Nothing was compiled or written.
    Unchanged,
    /// Reassembled artifact from existing products (container change only).
    Reassembled,
    /// Re-lowered executable products from existing semantic world.
    Relowered,
    /// Incremental rebuild of invalidated products.
    Incremental,
    /// Cold build from source without reusing previous generation.
    Cold(ColdCause),
}

/// The specific reason a build ran cold.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum ColdCause {
    /// No usable previous generation or state found.
    NoState,
    /// Schema version mismatch forced full invalidation.
    Schema,
    /// A compiler producer family changed.
    Producer(ProducerFamily),
    /// Package source files changed.
    SourceChanged,
    /// Dependency artifacts changed.
    DependencyChanged,
    /// Warm start was rejected by reconstruction.
    WarmStartRejected(String),
    /// Cold build was explicitly forced.
    Forced,
}

impl std::fmt::Display for ColdCause {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::NoState => write!(f, "no-state"),
            Self::Schema => write!(f, "schema"),
            Self::Producer(family) => write!(f, "producer:{family}"),
            Self::SourceChanged => write!(f, "source-changed"),
            Self::DependencyChanged => write!(f, "dependency-changed"),
            Self::WarmStartRejected(reason) => write!(f, "warm-start-rejected:{reason}"),
            Self::Forced => write!(f, "forced"),
        }
    }
}

/// Counts and metrics for a completed build.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct BuildStats {
    /// Number of source modules changed.
    pub sources_changed: usize,
    /// Number of source modules added.
    pub sources_added: usize,
    /// Number of source modules deleted.
    pub sources_deleted: usize,
    /// Whether an artifact file was written to disk.
    pub artifact_written: bool,
}

/// A resolved dependency passed to the build request.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ResolvedDependencyArtifact {
    /// Dependency package name.
    pub name: String,
    /// Exact artifact digest.
    pub artifact_digest: ArtifactDigest,
    /// Interface digest.
    pub interface_digest: ArtifactDigest,
}

/// Build request specifying inputs, options, and target directories.
#[derive(Clone, Debug)]
pub struct BuildRequest<'a> {
    /// Directory holding the package's sources and manifests.
    pub package_root: &'a Path,
    /// Exact package name.
    pub package_name: String,
    /// Optional package namespace.
    pub package_namespace: Option<String>,
    /// Package version.
    pub package_version: String,
    /// Build profile (e.g. "debug", "release").
    pub profile: String,
    /// Path to `<package>/.telos/`.
    pub state_dir: &'a Path,
    /// Optional output projection path (e.g. `artifacts/universe.telosc`).
    pub projection: Option<&'a Path>,
    /// Resolved dependency artifacts.
    pub dependencies: &'a [ResolvedDependencyArtifact],
    /// Whether to force a cold build.
    pub force_cold: bool,
    /// Optional producer fingerprint override (for testing invalidations).
    pub producer_override: Option<ProducerFingerprints>,
}

/// Result report produced by a build execution.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct BuildReport {
    /// Reported outcome disposition.
    pub disposition: Disposition,
    /// Satisfied generation BuildKey.
    pub generation: ArtifactDigest,
    /// Published `.telosc` artifact digest.
    pub artifact_digest: ArtifactDigest,
    /// Execution statistics.
    pub stats: BuildStats,
}

/// Incremental build coordinator.
#[derive(Default)]
pub struct IncrementalBuilder;

impl IncrementalBuilder {
    /// Creates a new builder instance.
    pub fn new() -> Self {
        Self
    }

    /// Executes the 14-step incremental build protocol with a supplied compilation closure.
    pub fn build_with_compiler<F>(
        &self,
        request: &BuildRequest<'_>,
        compiler: F,
    ) -> Result<BuildReport, BuildError>
    where
        F: FnOnce(&BuildRequest<'_>, &Path) -> Result<Vec<u8>, String>,
    {
        // 1. Acquire <package>/.telos/lock
        let state = PackageStateDir::open(request.state_dir)?;
        let _lock = state.lock()?;

        // 2. Read current pointer -> previous generation
        let previous_generation_id = state.read_current(&request.profile);
        let previous_manifest = previous_generation_id
            .as_ref()
            .and_then(|id| state.read_manifest(id).ok());

        // 3. Compute inputs: source fingerprints (via sources.idx), producer fingerprints, BuildKey
        let (source_digest, module_fingerprints, stat_changes) =
            self.scan_and_hash_sources(request, &state)?;
        let producer_fps = request.producer_override.unwrap_or(PRODUCER);
        let build_key = self.compute_build_key(request, &source_digest, &module_fingerprints, &producer_fps);

        // 4. Freshness check: if fresh -> Unchanged
        if !request.force_cold {
            if let Some(prev) = &previous_manifest {
                if prev.build_key == build_key
                    && prev.source_digest == source_digest
                    && prev.producer_fingerprints == producer_fps
                    && state.has_object(&prev.artifact_digest)
                {
                    // Ensure output projection is synchronized if requested
                    if let Some(proj_path) = request.projection {
                        if !proj_path.exists()
                            || fs::read(proj_path).ok().map(|b| ArtifactDigest::digest(&b)) != Some(prev.artifact_digest)
                        {
                            let obj_path = state.object_path(&prev.artifact_digest);
                            let bytes = fs::read(obj_path)?;
                            write_projection(proj_path, &bytes)?;
                        }
                    }

                    return Ok(BuildReport {
                        disposition: Disposition::Unchanged,
                        generation: build_key,
                        artifact_digest: prev.artifact_digest,
                        stats: BuildStats::default(),
                    });
                }
            }
        }

        // 5. Choose disposition from differences (S2: Cold only)
        let cold_cause = if request.force_cold {
            ColdCause::Forced
        } else if previous_manifest.is_none() {
            ColdCause::NoState
        } else if let Some(prev) = &previous_manifest {
            if prev.producer_fingerprints.frontend != producer_fps.frontend {
                ColdCause::Producer(ProducerFamily::Frontend)
            } else if prev.producer_fingerprints.semantic != producer_fps.semantic {
                ColdCause::Producer(ProducerFamily::Semantic)
            } else if prev.producer_fingerprints.lowering != producer_fps.lowering {
                ColdCause::Producer(ProducerFamily::Lowering)
            } else if prev.producer_fingerprints.container != producer_fps.container {
                ColdCause::Producer(ProducerFamily::Container)
            } else if prev.producer_fingerprints.shared != producer_fps.shared {
                ColdCause::Producer(ProducerFamily::Shared)
            } else if prev.source_digest != source_digest {
                ColdCause::SourceChanged
            } else {
                ColdCause::DependencyChanged
            }
        } else {
            ColdCause::SourceChanged
        };

        // 6. Create staging/<txn>/
        let staging = state.create_staging_txn()?;
        check_failpoint(FailPoint::BeforeBuild)?;

        // 7. Build (cold compilation)
        let candidate_bytes = compiler(request, &staging.path)
            .map_err(BuildError::Compilation)?;
        check_failpoint(FailPoint::AfterBuild)?;

        // 8. Encode candidate into staging
        let candidate_path = staging.path.join("candidate.telosc");
        fs::write(&candidate_path, &candidate_bytes)?;
        check_failpoint(FailPoint::AfterEncode)?;

        // 9. Validate candidate artifact
        if candidate_bytes.is_empty() {
            return Err(BuildError::Validation("candidate bytes are empty".to_string()));
        }
        let artifact_digest = ArtifactDigest::digest(&candidate_bytes);
        check_failpoint(FailPoint::AfterValidate)?;

        // First-generation adoption / divergence check (D9)
        if previous_manifest.is_none() {
            if let Some(proj_path) = request.projection {
                if proj_path.exists() {
                    if let Ok(existing_bytes) = fs::read(proj_path) {
                        if existing_bytes == candidate_bytes {
                            // Adopted existing file; byte equality confirmed.
                        } else {
                            eprintln!(
                                "[telos] note: candidate artifact diverges from existing {}",
                                proj_path.display()
                            );
                        }
                    }
                }
            }
        }

        // 10. Publish artifact to objects/<ab>/<artifact-digest>
        state.publish_object(&artifact_digest, &candidate_bytes)?;

        // Create and write generation manifest
        let manifest = GenerationManifest {
            schema_version: MANIFEST_SCHEMA_VERSION,
            package_name: request.package_name.clone(),
            package_namespace: request.package_namespace.clone(),
            package_version: request.package_version.clone(),
            profile: request.profile.clone(),
            build_key,
            artifact_digest,
            source_digest,
            module_fingerprints,
            producer_fingerprints: producer_fps,
            dependencies: request
                .dependencies
                .iter()
                .map(|d| super::manifest::DependencyManifestEntry {
                    name: d.name.clone(),
                    artifact_digest: d.artifact_digest,
                    interface_digest: d.interface_digest,
                })
                .collect(),
            objects: vec![artifact_digest],
        };
        state.write_manifest(&manifest)?;
        check_failpoint(FailPoint::BeforeCommit)?;

        // 11. Atomic rename over current/<profile> (THE COMMIT POINT)
        state.write_current(&request.profile, &build_key)?;
        check_failpoint(FailPoint::AfterCommitBeforeProjection)?;

        // 12. Update index/<profile>
        state.update_index(&request.profile, &build_key)?;

        // 13. Refresh output projection if requested
        if let Some(proj_path) = request.projection {
            check_failpoint(FailPoint::BeforeProjection)?;
            write_projection(proj_path, &candidate_bytes)?;
        }

        // 14. Transaction complete; clean staging and return
        staging.commit();

        Ok(BuildReport {
            disposition: Disposition::Cold(cold_cause),
            generation: build_key,
            artifact_digest,
            stats: BuildStats {
                sources_changed: stat_changes.0,
                sources_added: stat_changes.1,
                sources_deleted: stat_changes.2,
                artifact_written: true,
            },
        })
    }

    fn scan_and_hash_sources(
        &self,
        request: &BuildRequest<'_>,
        state: &PackageStateDir,
    ) -> Result<(ArtifactDigest, BTreeMap<String, ArtifactDigest>, (usize, usize, usize)), BuildError> {
        let index_path = state.sources_index_path();
        let mut stat_index = SourceStatIndex::load(&index_path).unwrap_or_default();

        if request.package_name == "universe" {
            let provider = phalcom_modules::UniverseSourceProvider::new();
            let mut module_fingerprints = BTreeMap::new();
            let mut changed_count = 0;
            let mut added_count = 0;

            for node in provider.nodes() {
                let path = phalcom_modules::ModulePath::from_components(
                    node.path
                        .iter()
                        .map(|c| phalcom_modules::ModuleComponent::from_identifier(c).expect("canonical Universe component"))
                        .collect::<Vec<_>>(),
                );
                let module = phalcom_modules::ModuleId::universe(path);
                let module_name = module.to_string();
                if let Ok(source) = provider.source_text(&module) {
                    let mut hasher = ArtifactHasher::new_domain(DOMAIN_SOURCE);
                    hasher.write(source.as_bytes());
                    let computed = hasher.finalize();

                    if let Some(prev) = stat_index.entries.get(&module_name) {
                        if prev.digest != computed {
                            changed_count += 1;
                        }
                    } else {
                        added_count += 1;
                    }
                    stat_index.update(module_name.clone(), source.len() as u64, 0, 0, computed);
                    module_fingerprints.insert(module_name, computed);
                }
            }

            let deleted_count = stat_index
                .entries
                .keys()
                .filter(|k| !module_fingerprints.contains_key(*k))
                .count();

            stat_index.entries.retain(|k, _| module_fingerprints.contains_key(k));
            let _ = stat_index.save(&index_path);

            let whole_source_digest = crate::modules::universe_artifact_store::universe_source_digest();
            return Ok((
                whole_source_digest,
                module_fingerprints,
                (changed_count, added_count, deleted_count),
            ));
        }

        let mut module_fingerprints = BTreeMap::new();

        let mut scanned_files = Vec::new();
        walk_source_files(request.package_root, request.package_root, &mut scanned_files)?;
        scanned_files.sort();

        let mut changed_count = 0;
        let mut added_count = 0;

        for rel_path in &scanned_files {
            let full_path = request.package_root.join(rel_path);
            let metadata = fs::metadata(&full_path)?;
            let size = metadata.len();
            let mtime_ns = metadata
                .modified()
                .ok()
                .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
                .map(|d| d.as_nanos() as u64)
                .unwrap_or(0);

            #[cfg(unix)]
            let inode = {
                use std::os::unix::fs::MetadataExt;
                metadata.ino()
            };
            #[cfg(not(unix))]
            let inode = 0u64;

            let digest = if let Some(cached) = stat_index.query(rel_path, size, mtime_ns, inode) {
                cached
            } else {
                let content = fs::read(&full_path)?;
                let mut hasher = ArtifactHasher::new_domain(DOMAIN_SOURCE);
                hasher.write(&content);
                let computed = hasher.finalize();
                if stat_index.entries.contains_key(rel_path) {
                    changed_count += 1;
                } else {
                    added_count += 1;
                }
                stat_index.update(rel_path.clone(), size, mtime_ns, inode, computed);
                computed
            };

            module_fingerprints.insert(rel_path.clone(), digest);
        }

        let deleted_count = stat_index
            .entries
            .keys()
            .filter(|k| !module_fingerprints.contains_key(*k))
            .count();

        // Prune deleted from stat index and save
        stat_index.entries.retain(|k, _| module_fingerprints.contains_key(k));
        let _ = stat_index.save(&index_path);

        // Whole-package source digest is hash of sorted module_id -> content_digest
        let mut pkg_hasher = ArtifactHasher::new_domain(DOMAIN_SOURCE);
        for (module_id, digest) in &module_fingerprints {
            pkg_hasher.write_u64(module_id.len() as u64);
            pkg_hasher.write(module_id.as_bytes());
            pkg_hasher.write(&digest.0);
        }
        let whole_source_digest = pkg_hasher.finalize();

        Ok((
            whole_source_digest,
            module_fingerprints,
            (changed_count, added_count, deleted_count),
        ))
    }

    fn compute_build_key(
        &self,
        request: &BuildRequest<'_>,
        source_digest: &ArtifactDigest,
        module_fingerprints: &BTreeMap<String, ArtifactDigest>,
        producer_fps: &ProducerFingerprints,
    ) -> ArtifactDigest {
        let mut hasher = ArtifactHasher::new_domain(DOMAIN_BUILD_KEY);
        write_hasher_str(&mut hasher, &request.package_name);
        if let Some(ns) = &request.package_namespace {
            write_hasher_str(&mut hasher, ns);
        }
        write_hasher_str(&mut hasher, &request.package_version);
        write_hasher_str(&mut hasher, &request.profile);

        hasher.write(&source_digest.0);
        for (k, v) in module_fingerprints {
            write_hasher_str(&mut hasher, k);
            hasher.write(&v.0);
        }

        hasher.write(&producer_fps.frontend.0);
        hasher.write(&producer_fps.semantic.0);
        hasher.write(&producer_fps.lowering.0);
        hasher.write(&producer_fps.container.0);
        hasher.write(&producer_fps.shared.0);

        for dep in request.dependencies {
            write_hasher_str(&mut hasher, &dep.name);
            hasher.write(&dep.artifact_digest.0);
            hasher.write(&dep.interface_digest.0);
        }

        hasher.finalize()
    }
}

fn write_hasher_str(hasher: &mut ArtifactHasher, s: &str) {
    hasher.write_u64(s.len() as u64);
    hasher.write(s.as_bytes());
}

fn walk_source_files(root: &Path, current: &Path, files: &mut Vec<String>) -> Result<(), std::io::Error> {
    for entry in fs::read_dir(current)? {
        let entry = entry?;
        let path = entry.path();
        let name = entry.file_name().to_string_lossy().into_owned();

        if path.is_dir() {
            if name == ".telos" || name == "target" || name.starts_with('.') {
                continue;
            }
            walk_source_files(root, &path, files)?;
        } else if name.ends_with(".ph") {
            let rel = path.strip_prefix(root).unwrap().to_string_lossy().replace('\\', "/");
            files.push(rel);
        }
    }
    Ok(())
}

fn write_projection(dest: &Path, bytes: &[u8]) -> Result<(), std::io::Error> {
    if let Some(parent) = dest.parent().filter(|p| !p.as_os_str().is_empty()) {
        fs::create_dir_all(parent)?;
    }
    let parent = dest.parent().unwrap_or_else(|| Path::new("."));
    let temp = parent.join(format!(".tmp.projection.{}", std::process::id()));

    let mut file = OpenOptions::new()
        .create(true)
        .write(true)
        .truncate(true)
        .open(&temp)?;
    file.write_all(bytes)?;
    file.sync_all()?;
    drop(file);

    fs::rename(temp, dest)?;
    Ok(())
}
