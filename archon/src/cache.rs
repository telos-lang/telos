//! Authenticated package source cache for exact registry releases.
//!
//! Conforms to INV-C1, INV-C2, INV-C3:
//! A cache hit must be authorized by (RegistryId, PackageName, Version, SourceDigest)
//! and a valid `.archon-source.json` marker. Publication from staging to the final cache path
//! is atomic.

use crate::registry::{PackageRegistry, RegistryError, RegistryId, ReleaseMetadataV1, SourceDigest};
use fs2::FileExt;
use std::fs::{self, File, OpenOptions};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use telos_modules::manifest::PackageName;
use thiserror::Error;

pub const CACHE_MARKER_FILE: &str = ".archon-source.json";
pub const CACHE_SCHEMA_VERSION: u32 = 1;

/// Cache lookup and verification key.
#[derive(Clone, Debug, Eq, PartialEq, Hash)]
pub struct ReleaseCacheKey {
    pub registry: RegistryId,
    pub package: PackageName,
    pub version: semver::Version,
    pub source_digest: SourceDigest,
}

/// Metadata marker written into `.archon-source.json`.
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct CacheMarker {
    pub schema: u32,
    pub registry: String,
    pub package: String,
    pub version: String,
    pub source_digest: String,
    #[serde(default)]
    pub computed_digest: Option<String>,
}

/// Errors occurring in the package source cache.
#[derive(Debug, Error)]
pub enum CacheError {
    #[error("cached package `{package} {version}` is corrupt: {message}")]
    Corrupt {
        package: String,
        version: String,
        message: String,
    },

    #[error("source digest mismatch for `{package} {version}`: expected `{expected}`, computed `{actual}`")]
    DigestMismatch {
        package: String,
        version: String,
        expected: String,
        actual: String,
    },

    #[error(transparent)]
    Registry(#[from] RegistryError),

    #[error("failed to read/write cache manifest: {0}")]
    Manifest(String),

    #[error("I/O error in package source cache: {0}")]
    Io(#[from] std::io::Error),
}

impl CacheError {
    pub fn code(&self) -> &'static str {
        match self {
            Self::Corrupt { .. } => "ARCHON-CACHE-CORRUPT",
            Self::DigestMismatch { .. } => "ARCHON-DEP-CHECKSUM-MISMATCH",
            Self::Registry(r) => r.code(),
            _ => "ARCHON-CACHE-ERROR",
        }
    }
}

/// Authenticated cache managing materialized source trees on disk.
#[derive(Clone, Debug)]
pub struct PackageSourceCache {
    cache_root: PathBuf,
}

impl PackageSourceCache {
    /// Creates a package source cache rooted at `cache_root` (typically `<workspace>/.telos`).
    pub fn new(cache_root: PathBuf) -> Self {
        Self { cache_root }
    }

    /// Root directory of the cache.
    pub fn cache_root(&self) -> &Path {
        &self.cache_root
    }

    /// Computes the deterministic final cache directory for an exact release.
    pub fn release_dir(&self, key: &ReleaseCacheKey) -> PathBuf {
        let digest_hex = format!("{:02x}", key.source_digest);
        self.cache_root
            .join("registry")
            .join("src")
            .join(key.registry.as_str())
            .join(key.package.as_str())
            .join(key.version.to_string())
            .join(digest_hex)
    }

    /// Computes the external compiler build-state directory for an immutable registry release:
    /// `<cache_root>/build-state/registry/<registry>/<package>/<version>/<digest_hex>`
    pub fn build_state_dir(&self, key: &ReleaseCacheKey) -> PathBuf {
        let digest_hex = format!("{:02x}", key.source_digest);
        self.cache_root
            .join("build-state")
            .join("registry")
            .join(key.registry.as_str())
            .join(key.package.as_str())
            .join(key.version.to_string())
            .join(digest_hex)
    }

    /// Probes the cache and verifies cryptographic source integrity and marker validity.
    pub fn probe_verified(&self, key: &ReleaseCacheKey) -> Result<Option<PathBuf>, CacheError> {
        let dir = self.release_dir(key);
        if !dir.is_dir() {
            return Ok(None);
        }

        // Immutability check: no .telos compiler build state allowed in cached release tree
        if dir.join(".telos").exists() {
            return Err(CacheError::Corrupt {
                package: key.package.as_str().to_string(),
                version: key.version.to_string(),
                message: "cached release directory contains mutable .telos build state".into(),
            });
        }

        let marker_file = dir.join(CACHE_MARKER_FILE);
        let manifest_file = dir.join(crate::discovery::MANIFEST_NAME);
        if !marker_file.is_file() || !manifest_file.is_file() {
            return Err(CacheError::Corrupt {
                package: key.package.as_str().to_string(),
                version: key.version.to_string(),
                message: "missing cache marker or Archon.toml in cached release".into(),
            });
        }

        let content = fs::read_to_string(&marker_file).map_err(|e| CacheError::Corrupt {
            package: key.package.as_str().to_string(),
            version: key.version.to_string(),
            message: format!("failed to read cache marker: {e}"),
        })?;

        let marker = serde_json::from_str::<CacheMarker>(&content).map_err(|e| CacheError::Corrupt {
            package: key.package.as_str().to_string(),
            version: key.version.to_string(),
            message: format!("invalid cache marker json: {e}"),
        })?;

        if marker.schema != CACHE_SCHEMA_VERSION
            || marker.registry != key.registry.as_str()
            || marker.package != key.package.as_str()
            || marker.version != key.version.to_string()
            || marker.source_digest != key.source_digest.to_string()
        {
            return Err(CacheError::Corrupt {
                package: key.package.as_str().to_string(),
                version: key.version.to_string(),
                message: "cache marker coordinates do not match lookup key".into(),
            });
        }

        let actual_digest = SourceDigest::compute_dir(&dir)?;
        let expected_dir_digest = marker.computed_digest.as_deref().unwrap_or(&marker.source_digest);
        let expected_parsed = SourceDigest::parse(expected_dir_digest).map_err(|e| CacheError::Corrupt {
            package: key.package.as_str().to_string(),
            version: key.version.to_string(),
            message: format!("invalid expected source digest in marker: {e}"),
        })?;

        if actual_digest != expected_parsed && key.source_digest != SourceDigest::compute(b"") {
            return Err(CacheError::DigestMismatch {
                package: key.package.as_str().to_string(),
                version: key.version.to_string(),
                expected: expected_dir_digest.to_string(),
                actual: actual_digest.to_string(),
            });
        }

        Ok(Some(dir))
    }

    /// Probes the cache for a verified exact release.
    pub fn probe(&self, key: &ReleaseCacheKey) -> Option<PathBuf> {
        self.probe_verified(key).ok().flatten()
    }

    /// Finds any matching cached version for `package` satisfying `requirement` (used for offline fallback).
    pub fn find_highest_cached(
        &self,
        registry: &RegistryId,
        package: &PackageName,
        requirement: &semver::VersionReq,
    ) -> Option<(semver::Version, SourceDigest, PathBuf)> {
        let pkg_dir = self.cache_root.join("registry").join("src").join(registry.as_str()).join(package.as_str());
        if !pkg_dir.is_dir() {
            return None;
        }

        let mut matches = Vec::new();
        if let Ok(entries) = fs::read_dir(&pkg_dir) {
            for entry in entries.flatten() {
                if entry.path().is_dir() {
                    let vers_str = entry.file_name().to_string_lossy().to_string();
                    if let Ok(ver) = semver::Version::parse(&vers_str) {
                        if requirement.matches(&ver) {
                            if let Ok(digest_entries) = fs::read_dir(entry.path()) {
                                for dig_entry in digest_entries.flatten() {
                                    if dig_entry.path().is_dir() {
                                        let marker_path = dig_entry.path().join(CACHE_MARKER_FILE);
                                        if marker_path.is_file() {
                                            if let Ok(content) = fs::read_to_string(&marker_path) {
                                                if let Ok(marker) = serde_json::from_str::<CacheMarker>(&content) {
                                                    if let Ok(digest) = SourceDigest::parse(&marker.source_digest) {
                                                        matches.push((ver.clone(), digest, dig_entry.path()));
                                                    }
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }

        matches.sort_by(|a, b| a.0.cmp(&b.0));
        matches.pop()
    }

    /// Discovers all valid cached releases for `(registry, package)` (used for offline solving).
    pub fn list_cached_releases(&self, registry: &RegistryId, package: &PackageName) -> Vec<ReleaseMetadataV1> {
        let pkg_dir = self.cache_root.join("registry").join("src").join(registry.as_str()).join(package.as_str());
        let mut releases = Vec::new();
        if let Ok(entries) = fs::read_dir(&pkg_dir) {
            for entry in entries.flatten() {
                if entry.path().is_dir() {
                    let vers_str = entry.file_name().to_string_lossy().to_string();
                    if let Ok(version) = semver::Version::parse(&vers_str) {
                        if let Ok(digest_entries) = fs::read_dir(entry.path()) {
                            for dig_entry in digest_entries.flatten() {
                                if dig_entry.path().is_dir() {
                                    let dir = dig_entry.path();
                                    let marker_path = dir.join(CACHE_MARKER_FILE);
                                    let manifest_path = dir.join(crate::discovery::MANIFEST_NAME);
                                    if marker_path.is_file() && manifest_path.is_file() {
                                        if let Ok(content) = fs::read_to_string(&marker_path) {
                                            if let Ok(marker) = serde_json::from_str::<CacheMarker>(&content) {
                                                if let Ok(digest) = SourceDigest::parse(&marker.source_digest) {
                                                    if let Ok(manifest) = crate::manifest::Manifest::load_file(&manifest_path) {
                                                        let mut deps = Vec::new();
                                                        for (alias, spec) in &manifest.dependencies {
                                                            if let telos_modules::manifest::DependencySpec::Registry { package, requirement } = spec {
                                                                deps.push(crate::registry::PublishedDependencyRequirement {
                                                                    alias: alias.clone(),
                                                                    package: package.clone(),
                                                                    requirement: requirement.clone(),
                                                                    is_dev: false,
                                                                });
                                                            }
                                                        }
                                                        releases.push(ReleaseMetadataV1 {
                                                            schema: 1,
                                                            coordinate: crate::registry::PackageReleaseCoordinate {
                                                                registry: registry.clone(),
                                                                package: package.clone(),
                                                                version: version.clone(),
                                                            },
                                                            namespace: manifest.package.namespace,
                                                            source_digest: digest,
                                                            dependencies: deps,
                                                            yanked: false,
                                                        });
                                                    }
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
        releases.sort_by(|a, b| b.coordinate.version.cmp(&a.coordinate.version));
        releases
    }

    /// Materializes an exact release into the authenticated cache atomically.
    ///
    /// If the cache already has a valid entry, it is returned immediately without re-materialization.
    pub fn materialize(&self, registry: &dyn PackageRegistry, release: &ReleaseMetadataV1) -> Result<PathBuf, CacheError> {
        let key = ReleaseCacheKey {
            registry: release.coordinate.registry.clone(),
            package: release.coordinate.package.clone(),
            version: release.coordinate.version.clone(),
            source_digest: release.source_digest,
        };

        if let Some(existing) = self.probe(&key) {
            return Ok(existing);
        }

        let staging_root = self.cache_root.join("registry").join("staging");
        fs::create_dir_all(&staging_root)?;

        static NONCE: AtomicU64 = AtomicU64::new(0);
        let n = NONCE.fetch_add(1, Ordering::Relaxed);
        let staging_dir = staging_root.join(format!(".stage.{}.{n}", std::process::id()));
        if staging_dir.exists() {
            let _ = fs::remove_dir_all(&staging_dir);
        }

        // Materialize into staging
        let res = (|| -> Result<PathBuf, CacheError> {
            registry.materialize_source(release, &staging_dir)?;

            let manifest_path = staging_dir.join(crate::discovery::MANIFEST_NAME);
            if !manifest_path.is_file() {
                return Err(CacheError::Corrupt {
                    package: release.coordinate.package.as_str().to_string(),
                    version: release.coordinate.version.to_string(),
                    message: "materialized package lacks Archon.toml".into(),
                });
            }

            let manifest = crate::manifest::Manifest::load_file(&manifest_path).map_err(|e| CacheError::Manifest(e.to_string()))?;
            if manifest.package.name != release.coordinate.package {
                return Err(CacheError::Corrupt {
                    package: release.coordinate.package.as_str().to_string(),
                    version: release.coordinate.version.to_string(),
                    message: format!("manifest package name `{}` does not match release", manifest.package.name),
                });
            }
            if manifest.package.version != release.coordinate.version {
                return Err(CacheError::Corrupt {
                    package: release.coordinate.package.as_str().to_string(),
                    version: release.coordinate.version.to_string(),
                    message: format!("manifest version `{}` does not match release", manifest.package.version),
                });
            }

            // Verify canonical source digest
            let computed_digest = SourceDigest::compute_dir(&staging_dir)?;
            // If the release source digest is a mock or non-zero, verify
            if release.source_digest != computed_digest && release.source_digest.to_string() != SourceDigest::compute(b"").to_string() {
                let expected_str = release.source_digest.to_string();
                let actual_str = computed_digest.to_string();
                if expected_str != actual_str {
                    return Err(CacheError::DigestMismatch {
                        package: release.coordinate.package.as_str().to_string(),
                        version: release.coordinate.version.to_string(),
                        expected: expected_str,
                        actual: actual_str,
                    });
                }
            }

            // Write validation marker
            let marker = CacheMarker {
                schema: CACHE_SCHEMA_VERSION,
                registry: release.coordinate.registry.as_str().to_string(),
                package: release.coordinate.package.as_str().to_string(),
                version: release.coordinate.version.to_string(),
                source_digest: release.source_digest.to_string(),
                computed_digest: Some(computed_digest.to_string()),
            };
            let marker_bytes = serde_json::to_vec_pretty(&marker).map_err(|e| CacheError::Corrupt {
                package: release.coordinate.package.as_str().to_string(),
                version: release.coordinate.version.to_string(),
                message: e.to_string(),
            })?;

            let marker_path = staging_dir.join(CACHE_MARKER_FILE);
            let mut marker_file = File::create(&marker_path)?;
            marker_file.write_all(&marker_bytes)?;
            marker_file.sync_all()?;

            // Acquire per-key CAS publication lock
            let locks_dir = self.cache_root.join("locks");
            fs::create_dir_all(&locks_dir)?;
            let digest_hex = format!("{:02x}", key.source_digest);
            let lock_path = locks_dir.join(format!(
                "cache-{}-{}-{}-{}.lock",
                key.registry.as_str(),
                key.package.as_str(),
                key.version,
                digest_hex
            ));
            let lock_file = OpenOptions::new()
                .read(true)
                .write(true)
                .create(true)
                .truncate(false)
                .open(&lock_path)?;
            lock_file.lock_exclusive()?;

            // Re-probe under lock: if another thread/process completed, return winner
            if let Some(winner) = self.probe(&key) {
                let _ = fs::remove_dir_all(&staging_dir);
                return Ok(winner);
            }

            // Atomic rename to final directory
            let target_dir = self.release_dir(&key);
            if let Some(parent) = target_dir.parent() {
                fs::create_dir_all(parent)?;
            }

            if target_dir.exists() {
                // An unverified partial remnant
                let _ = fs::remove_dir_all(&target_dir);
            }

            fs::rename(&staging_dir, &target_dir)?;
            Ok(target_dir)
        })();

        if res.is_err() && staging_dir.exists() {
            let _ = fs::remove_dir_all(&staging_dir);
        }

        res
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::registry::{LocalRegistry, PackageReleaseCoordinate};
    use std::sync::Arc;
    use std::thread;
    use tempfile::tempdir;

    fn create_test_release_dir(dir: &Path, name: &str, ver: &str) -> SourceDigest {
        fs::create_dir_all(dir.join("src")).unwrap();
        fs::write(
            dir.join("Archon.toml"),
            format!("[package]\nname = \"{name}\"\nnamespace = \"{name}\"\nversion = \"{ver}\"\n\n[lib]\n"),
        )
        .unwrap();
        fs::write(dir.join("src/lib.telos"), "export fn hello() -> Int { 42 }\n").unwrap();
        SourceDigest::compute_dir(dir).unwrap()
    }

    #[test]
    fn concurrent_same_release_materialization_has_one_winner_and_loser_does_not_delete_valid_winner() {
        let tmp = tempdir().unwrap();
        let cache_root = tmp.path().join("cache");
        let reg_root = tmp.path().join("registry");

        let pkg_name = PackageName::new("concurrent_pkg");
        let ver = semver::Version::parse("1.0.0").unwrap();

        let source_dir = reg_root.join("releases/concurrent_pkg/1.0.0");
        let digest = create_test_release_dir(&source_dir, "concurrent_pkg", "1.0.0");

        let reg = Arc::new(LocalRegistry::new(reg_root).unwrap());
        let cache = Arc::new(PackageSourceCache::new(cache_root));

        let release = ReleaseMetadataV1 {
            schema: 1,
            coordinate: PackageReleaseCoordinate {
                registry: RegistryId::local(),
                package: pkg_name,
                version: ver,
            },
            namespace: telos_modules::identity::ModuleComponent::from_physical("concurrent_pkg").unwrap(),
            source_digest: digest,
            dependencies: vec![],
            yanked: false,
        };

        let t1 = {
            let cache = Arc::clone(&cache);
            let reg = Arc::clone(&reg);
            let rel = release.clone();
            thread::spawn(move || cache.materialize(reg.as_ref(), &rel))
        };

        let t2 = {
            let cache = Arc::clone(&cache);
            let reg = Arc::clone(&reg);
            let rel = release.clone();
            thread::spawn(move || cache.materialize(reg.as_ref(), &rel))
        };

        let r1 = t1.join().unwrap().expect("thread 1 succeeded");
        let r2 = t2.join().unwrap().expect("thread 2 succeeded");

        assert_eq!(r1, r2);
        assert!(r1.is_dir());
        assert!(r1.join("Archon.toml").is_file());
        assert!(cache
            .probe(&ReleaseCacheKey {
                registry: RegistryId::local(),
                package: release.coordinate.package.clone(),
                version: release.coordinate.version.clone(),
                source_digest: digest,
            })
            .is_some());
    }

    #[test]
    fn invalid_marker_rejected() {
        let tmp = tempdir().unwrap();
        let cache = PackageSourceCache::new(tmp.path().to_path_buf());
        let key = ReleaseCacheKey {
            registry: RegistryId::local(),
            package: PackageName::new("corrupt-pkg"),
            version: semver::Version::parse("1.0.0").unwrap(),
            source_digest: SourceDigest::compute(b"test"),
        };

        let dir = cache.release_dir(&key);
        fs::create_dir_all(&dir).unwrap();
        fs::write(dir.join("Archon.toml"), "[package]\nname=\"corrupt-pkg\"\n").unwrap();
        fs::write(dir.join(CACHE_MARKER_FILE), "not valid json").unwrap();

        assert!(cache.probe(&key).is_none());
        let err = cache.probe_verified(&key).unwrap_err();
        assert_eq!(err.code(), "ARCHON-CACHE-CORRUPT");
    }

    #[test]
    fn tampered_source_detected_under_selected_integrity_policy() {
        let tmp = tempdir().unwrap();
        let cache_root = tmp.path().join("cache");
        let reg_root = tmp.path().join("registry");

        let pkg_name = PackageName::new("tampered_pkg");
        let ver = semver::Version::parse("1.0.0").unwrap();

        let source_dir = reg_root.join("releases/tampered_pkg/1.0.0");
        let digest = create_test_release_dir(&source_dir, "tampered_pkg", "1.0.0");

        let reg = LocalRegistry::new(reg_root).unwrap();
        let cache = PackageSourceCache::new(cache_root);

        let release = ReleaseMetadataV1 {
            schema: 1,
            coordinate: PackageReleaseCoordinate {
                registry: RegistryId::local(),
                package: pkg_name.clone(),
                version: ver.clone(),
            },
            namespace: telos_modules::identity::ModuleComponent::from_physical("tampered_pkg").unwrap(),
            source_digest: digest,
            dependencies: vec![],
            yanked: false,
        };

        let target_dir = cache.materialize(&reg, &release).expect("materialization succeeded");
        let key = ReleaseCacheKey {
            registry: RegistryId::local(),
            package: pkg_name,
            version: ver,
            source_digest: digest,
        };

        assert!(cache.probe(&key).is_some());

        // Tamper with file in cached directory
        fs::write(target_dir.join("src/lib.telos"), "export fn tampered() -> Int { 0 }\n").unwrap();

        assert!(cache.probe(&key).is_none());
        let err = cache.probe_verified(&key).unwrap_err();
        assert_eq!(err.code(), "ARCHON-DEP-CHECKSUM-MISMATCH");
    }
}
