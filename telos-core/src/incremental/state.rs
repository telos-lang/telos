//! Package-local `.telos/` state directory layout, locking, manifest storage, and source stat index.

use super::manifest::{GenerationManifest, ManifestError};
use fs2::FileExt;
use std::collections::BTreeMap;
use std::fs::{self, File, OpenOptions};
use std::io::Write as _;
use std::path::{Path, PathBuf};
use telos_compiler_artifact::digest::ArtifactDigest;
use telos_semantic::incremental::{IncrementalGraphBudget, IncrementalQueryGraphV1};
use thiserror::Error;

/// Schema version for the package state directory layout.
pub const STATE_SCHEMA_VERSION: u32 = 1;

/// Digest domain for content-addressed incremental evidence graphs.
pub const QUERY_GRAPH_DIGEST_DOMAIN: &str = "telos.incremental.query-graph.v1";

/// Errors arising from package state directory management.
#[derive(Debug, Error)]
pub enum StateDirError {
    /// File I/O failure.
    #[error("state directory I/O error: {0}")]
    Io(#[from] std::io::Error),
    /// Lock acquisition failure.
    #[error("cannot acquire state lock {path}: {error}")]
    Lock {
        /// Lock file path.
        path: PathBuf,
        /// Underlying error description.
        error: String,
    },
    /// Manifest parsing or validation failure.
    #[error("manifest error: {0}")]
    Manifest(#[from] ManifestError),
}

/// An exclusive advisory lock guard over `<package>/.telos/lock`.
pub struct StateLockGuard {
    _file: File,
}

/// Active staging transaction under `<package>/.telos/staging/<txn>/`.
pub struct StagingTxn {
    /// Directory assigned to this transaction.
    pub path: PathBuf,
    committed: bool,
}

impl StagingTxn {
    /// Commits this transaction, preventing its cleanup on drop.
    pub fn commit(mut self) {
        self.committed = true;
    }
}

impl Drop for StagingTxn {
    fn drop(&mut self) {
        if !self.committed && self.path.exists() {
            let _ = fs::remove_dir_all(&self.path);
        }
    }
}

/// Entry in the source stat index.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SourceStatEntry {
    /// File size in bytes.
    pub size: u64,
    /// Modification time in nanoseconds since UNIX epoch.
    pub mtime_ns: u64,
    /// File inode on Unix.
    pub inode: u64,
    /// Cached source content digest.
    pub digest: ArtifactDigest,
}

/// Source stat cache mapping relative paths to stat tuples and digests.
#[derive(Clone, Debug, Default)]
pub struct SourceStatIndex {
    /// The timestamp (ns) when this index was persisted to disk.
    pub index_write_time_ns: u64,
    /// Indexed source entries.
    pub entries: BTreeMap<String, SourceStatEntry>,
}

impl SourceStatIndex {
    /// Loads a source stat index from disk, if present and valid.
    pub fn load(path: &Path) -> Result<Self, StateDirError> {
        Self::load_with_health(path).map(|(index, _)| index)
    }

    /// Loads a source stat index and reports whether the on-disk record was
    /// complete, canonical (sorted, unique keys), and free of trailing or
    /// malformed bytes. Only a healthy record may suppress an unchanged rewrite.
    pub fn load_with_health(path: &Path) -> Result<(Self, bool), StateDirError> {
        if !path.exists() {
            return Ok((Self::default(), false));
        }
        let bytes = fs::read(path)?;
        if bytes.len() < 16 {
            return Ok((Self::default(), false));
        }
        if &bytes[0..8] != b"TELOSIDX" {
            return Ok((Self::default(), false));
        }
        let index_write_time_ns = u64::from_le_bytes(bytes[8..16].try_into().unwrap());
        let mut pos = 16;
        let mut entries = BTreeMap::new();
        let mut healthy = true;
        let mut prev_key: Option<String> = None;

        while pos < bytes.len() {
            if pos + 4 > bytes.len() {
                healthy = false;
                break;
            }
            let path_len = u32::from_le_bytes(bytes[pos..pos + 4].try_into().unwrap()) as usize;
            pos += 4;
            if pos + path_len > bytes.len() {
                healthy = false;
                break;
            }
            let Ok(rel_path) = std::str::from_utf8(&bytes[pos..pos + path_len]) else {
                healthy = false;
                break;
            };
            let rel_path = rel_path.to_string();
            pos += path_len;

            if pos + 8 + 8 + 8 + 32 > bytes.len() {
                healthy = false;
                break;
            }
            let size = u64::from_le_bytes(bytes[pos..pos + 8].try_into().unwrap());
            pos += 8;
            let mtime_ns = u64::from_le_bytes(bytes[pos..pos + 8].try_into().unwrap());
            pos += 8;
            let inode = u64::from_le_bytes(bytes[pos..pos + 8].try_into().unwrap());
            pos += 8;
            let digest = ArtifactDigest(bytes[pos..pos + 32].try_into().unwrap());
            pos += 32;

            if prev_key.as_deref().is_some_and(|prev| rel_path.as_str() <= prev) {
                healthy = false;
            }
            prev_key = Some(rel_path.clone());
            if entries.insert(rel_path, SourceStatEntry { size, mtime_ns, inode, digest }).is_some() {
                healthy = false;
            }
        }

        Ok((Self { index_write_time_ns, entries }, healthy))
    }

    /// Persists the index to disk atomically using the racy-mtime protocol.
    pub fn save(&self, path: &Path) -> Result<(), StateDirError> {
        let parent = path.parent().unwrap_or_else(|| Path::new("."));
        let temp_path = parent.join(format!(".sources.idx.tmp.{}", std::process::id()));

        let mut bytes = Vec::new();
        bytes.extend_from_slice(b"TELOSIDX");
        // Placeholder for index_write_time_ns; will patch after write
        bytes.extend_from_slice(&0u64.to_le_bytes());

        for (rel_path, entry) in &self.entries {
            bytes.extend_from_slice(&(rel_path.len() as u32).to_le_bytes());
            bytes.extend_from_slice(rel_path.as_bytes());
            bytes.extend_from_slice(&entry.size.to_le_bytes());
            bytes.extend_from_slice(&entry.mtime_ns.to_le_bytes());
            bytes.extend_from_slice(&entry.inode.to_le_bytes());
            bytes.extend_from_slice(&entry.digest.0);
        }

        let mut file = OpenOptions::new().create(true).write(true).truncate(true).open(&temp_path)?;
        file.write_all(&bytes)?;
        file.sync_all()?;

        let metadata = file.metadata()?;
        let mtime_ns = metadata
            .modified()
            .ok()
            .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
            .map(|d| d.as_nanos() as u64)
            .unwrap_or(0);

        // Patch timestamp and re-sync
        file.seek(std::io::SeekFrom::Start(8))?;
        file.write_all(&mtime_ns.to_le_bytes())?;
        file.sync_all()?;
        drop(file);

        fs::rename(temp_path, path)?;
        Ok(())
    }

    /// Queries the index for a cached digest, enforcing the racy-mtime rule.
    pub fn query(&self, rel_path: &str, size: u64, mtime_ns: u64, inode: u64) -> Option<ArtifactDigest> {
        // Racy timestamp rule: if file mtime is not strictly older than index write time, rehash
        if mtime_ns >= self.index_write_time_ns && self.index_write_time_ns > 0 {
            return None;
        }
        let entry = self.entries.get(rel_path)?;
        if entry.size == size && entry.mtime_ns == mtime_ns && entry.inode == inode {
            Some(entry.digest)
        } else {
            None
        }
    }

    /// Records or updates an entry in the index.
    pub fn update(&mut self, rel_path: String, size: u64, mtime_ns: u64, inode: u64, digest: ArtifactDigest) {
        self.entries.insert(rel_path, SourceStatEntry { size, mtime_ns, inode, digest });
    }
}

use std::io::Seek as _;

/// Manager for a package state directory (`<package>/.telos/`).
pub struct PackageStateDir {
    root: PathBuf,
}

/// Formats an ArtifactDigest as a 64-character lowercase hex string.
pub fn digest_to_hex(digest: &ArtifactDigest) -> String {
    format!("{digest}")
}

/// Parses an ArtifactDigest from a 64-character hex string.
pub fn digest_from_hex(hex: &str) -> Option<ArtifactDigest> {
    if hex.len() != 64 {
        return None;
    }
    let mut bytes = [0u8; 32];
    for i in 0..32 {
        bytes[i] = u8::from_str_radix(&hex[i * 2..i * 2 + 2], 16).ok()?;
    }
    Some(ArtifactDigest(bytes))
}

impl PackageStateDir {
    /// Opens or initializes a package state directory at `path`.
    ///
    /// If `SCHEMA` is absent or mismatches [`STATE_SCHEMA_VERSION`], disposable state is
    /// discarded and rebuilt.
    pub fn open(path: &Path) -> Result<Self, StateDirError> {
        fs::create_dir_all(path)?;
        let state = Self { root: path.to_path_buf() };

        // Acquire lock during layout verification/reset
        let _lock = state.lock()?;
        state.ensure_layout_under_lock()?;
        state.clean_staging()?;

        Ok(state)
    }

    /// Returns the root path of this state directory.
    pub fn root(&self) -> &Path {
        &self.root
    }

    /// Path to the advisory lock file.
    pub fn lock_path(&self) -> PathBuf {
        self.root.join("lock")
    }

    /// Path to the source stat index file.
    pub fn sources_index_path(&self) -> PathBuf {
        self.root.join("sources.idx")
    }

    /// Acquires an exclusive advisory file lock on `<package>/.telos/lock`.
    pub fn lock(&self) -> Result<StateLockGuard, StateDirError> {
        let lock_path = self.lock_path();
        let file = OpenOptions::new()
            .create(true)
            .write(true)
            .truncate(false)
            .open(&lock_path)
            .map_err(|error| StateDirError::Lock {
                path: lock_path.clone(),
                error: error.to_string(),
            })?;
        file.lock_exclusive().map_err(|error| StateDirError::Lock {
            path: lock_path.clone(),
            error: error.to_string(),
        })?;
        Ok(StateLockGuard { _file: file })
    }

    fn ensure_layout_under_lock(&self) -> Result<(), StateDirError> {
        let schema_path = self.root.join("SCHEMA");
        let mut rebuild_needed = true;

        if schema_path.exists() {
            if let Ok(content) = fs::read_to_string(&schema_path) {
                if let Ok(version) = content.trim().parse::<u32>() {
                    if version == STATE_SCHEMA_VERSION {
                        rebuild_needed = false;
                    }
                }
            }
        }

        if rebuild_needed {
            // Discard disposable contents
            for entry in fs::read_dir(&self.root)?.flatten() {
                let name = entry.file_name();
                if name != "lock" {
                    let path = entry.path();
                    if path.is_dir() {
                        let _ = fs::remove_dir_all(&path);
                    } else {
                        let _ = fs::remove_file(&path);
                    }
                }
            }
            fs::write(&schema_path, format!("{STATE_SCHEMA_VERSION}\n"))?;
        }

        // Ensure all required directories exist
        fs::create_dir_all(self.root.join("index"))?;
        fs::create_dir_all(self.root.join("generations"))?;
        fs::create_dir_all(self.root.join("current"))?;
        fs::create_dir_all(self.root.join("objects"))?;
        fs::create_dir_all(self.root.join("staging"))?;
        fs::create_dir_all(self.root.join("build"))?;

        Ok(())
    }

    /// Cleans any leftover staging transactions in `<package>/.telos/staging/`.
    pub fn clean_staging(&self) -> Result<(), StateDirError> {
        let staging_dir = self.root.join("staging");
        if staging_dir.exists() {
            for entry in fs::read_dir(&staging_dir)?.flatten() {
                let path = entry.path();
                if path.is_dir() {
                    let _ = fs::remove_dir_all(&path);
                }
            }
        }
        Ok(())
    }

    /// Creates a unique staging transaction directory under `staging/<txn>/`.
    pub fn create_staging_txn(&self) -> Result<StagingTxn, StateDirError> {
        let txn_id = format!(
            "{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map(|d| d.as_nanos())
                .unwrap_or(0)
        );
        let path = self.root.join("staging").join(txn_id);
        fs::create_dir_all(&path)?;
        Ok(StagingTxn { path, committed: false })
    }

    /// Reads the current pointer for `profile`, returning the current generation's BuildKey.
    pub fn read_current(&self, profile: &str) -> Option<ArtifactDigest> {
        let current_path = self.root.join("current").join(profile);
        let text = fs::read_to_string(current_path).ok()?;
        let hex = text.trim();
        digest_from_hex(hex)
    }

    /// Atomically updates the current pointer for `profile` (Step 11 commit point).
    pub fn write_current(&self, profile: &str, build_key: &ArtifactDigest) -> Result<(), StateDirError> {
        let current_dir = self.root.join("current");
        fs::create_dir_all(&current_dir)?;
        let target_path = current_dir.join(profile);
        let temp_path = current_dir.join(format!("{profile}.tmp.{}", std::process::id()));

        let mut file = OpenOptions::new().create(true).write(true).truncate(true).open(&temp_path)?;
        writeln!(file, "{}", digest_to_hex(build_key))?;
        file.sync_all()?;
        drop(file);

        fs::rename(temp_path, target_path)?;
        Ok(())
    }

    /// Reads the generation manifest for `build_key`.
    pub fn read_manifest(&self, build_key: &ArtifactDigest) -> Result<GenerationManifest, StateDirError> {
        let manifest_path = self.root.join("generations").join(digest_to_hex(build_key)).join("manifest");
        let bytes = fs::read(&manifest_path)?;
        let manifest = GenerationManifest::decode(&bytes)?;
        Ok(manifest)
    }

    /// Writes a generation manifest under `generations/<build-key>/manifest`.
    pub fn write_manifest(&self, manifest: &GenerationManifest) -> Result<(), StateDirError> {
        let gen_dir = self.root.join("generations").join(digest_to_hex(&manifest.build_key));
        fs::create_dir_all(&gen_dir)?;
        let manifest_path = gen_dir.join("manifest");
        let temp_path = gen_dir.join(format!(".manifest.tmp.{}", std::process::id()));

        let bytes = manifest.encode();
        let mut file = OpenOptions::new().create(true).write(true).truncate(true).open(&temp_path)?;
        file.write_all(&bytes)?;
        file.sync_all()?;
        drop(file);

        fs::rename(temp_path, manifest_path)?;
        Ok(())
    }

    /// Returns the content-addressed object path `objects/<ab>/<digest>`.
    pub fn object_path(&self, digest: &ArtifactDigest) -> PathBuf {
        let hex = digest_to_hex(digest);
        let prefix = &hex[0..2];
        self.root.join("objects").join(prefix).join(&hex)
    }

    /// Returns whether the content-addressed object exists.
    pub fn has_object(&self, digest: &ArtifactDigest) -> bool {
        self.object_path(digest).exists()
    }

    /// Atomically publishes a staged candidate file into content-addressed
    /// storage, falling back to a sibling temporary file only if renaming
    /// across paths fails (for example, cross-device links).
    pub fn publish_object_from_staged(
        &self,
        digest: &ArtifactDigest,
        staged_path: &Path,
        staged_file: std::fs::File,
        bytes: &[u8],
    ) -> Result<PathBuf, StateDirError> {
        let dest = self.object_path(digest);
        if fs::read(&dest).is_ok_and(|stored| ArtifactDigest::digest(&stored) == *digest) {
            // A corrupt object at the same address must be replaced, including
            // when a cold rebuild reproduces the original artifact bytes.
            drop(staged_file);
            let _ = fs::remove_file(staged_path);
            return Ok(dest);
        }
        let parent = dest.parent().unwrap();
        fs::create_dir_all(parent)?;
        if staged_file.sync_all().is_ok() {
            drop(staged_file);
            if fs::rename(staged_path, &dest).is_ok() {
                return Ok(dest);
            }
        } else {
            drop(staged_file);
        }
        self.publish_object(digest, bytes)
    }

    /// Atomically publishes an object into content-addressed storage.
    pub fn publish_object(&self, digest: &ArtifactDigest, bytes: &[u8]) -> Result<PathBuf, StateDirError> {
        let dest = self.object_path(digest);
        if fs::read(&dest).is_ok_and(|stored| ArtifactDigest::digest(&stored) == *digest) {
            // A corrupt object at the same address must be replaced, including
            // when a cold rebuild reproduces the original artifact bytes.
            return Ok(dest);
        }
        let parent = dest.parent().unwrap();
        fs::create_dir_all(parent)?;
        let temp_path = parent.join(format!(".tmp.{}.{}", digest_to_hex(digest), std::process::id()));

        let mut file = OpenOptions::new().create(true).write(true).truncate(true).open(&temp_path)?;
        file.write_all(bytes)?;
        file.sync_all()?;
        drop(file);

        fs::rename(temp_path, &dest)?;
        Ok(dest)
    }

    /// Returns the content-addressed evidence graph path `query-graphs/<digest>`.
    pub fn query_graph_path(&self, digest: &ArtifactDigest) -> PathBuf {
        self.root.join("query-graphs").join(digest_to_hex(digest))
    }

    /// Atomically publishes encoded evidence graph bytes and returns their digest.
    pub fn publish_query_graph(&self, bytes: &[u8]) -> Result<ArtifactDigest, StateDirError> {
        let digest = ArtifactDigest::digest_domain(QUERY_GRAPH_DIGEST_DOMAIN, bytes);
        let dest = self.query_graph_path(&digest);
        if fs::read(&dest).is_ok_and(|stored| ArtifactDigest::digest_domain(QUERY_GRAPH_DIGEST_DOMAIN, &stored) == digest) {
            return Ok(digest);
        }
        let parent = dest.parent().unwrap();
        fs::create_dir_all(parent)?;
        let temp_path = parent.join(format!(".tmp.{}.{}", digest_to_hex(&digest), std::process::id()));
        let mut file = OpenOptions::new().create(true).write(true).truncate(true).open(&temp_path)?;
        file.write_all(bytes)?;
        file.sync_all()?;
        drop(file);
        fs::rename(temp_path, &dest)?;
        Ok(digest)
    }

    /// Loads and validates the evidence graph a manifest names.
    ///
    /// Every failure is reported as a reason string rather than an error: the
    /// graph is advisory, so a missing, corrupt, foreign-producer, or
    /// over-budget graph only means the build proceeds without it.
    pub fn load_query_graph(&self, digest: &ArtifactDigest, producer: &[u8; 32], budget: IncrementalGraphBudget) -> Result<IncrementalQueryGraphV1, String> {
        let path = self.query_graph_path(digest);
        let bytes = fs::read(&path).map_err(|error| format!("incremental graph {} unreadable: {error}", path.display()))?;
        if ArtifactDigest::digest_domain(QUERY_GRAPH_DIGEST_DOMAIN, &bytes) != *digest {
            return Err(format!("incremental graph {} does not match its digest", path.display()));
        }
        IncrementalQueryGraphV1::decode(&bytes, producer, budget).map_err(|error| format!("incremental graph {} rejected: {error}", path.display()))
    }

    /// Updates `index/<profile>` mapping profile to current build key.
    pub fn update_index(&self, profile: &str, build_key: &ArtifactDigest) -> Result<(), StateDirError> {
        let index_dir = self.root.join("index");
        fs::create_dir_all(&index_dir)?;
        let path = index_dir.join(profile);
        let temp_path = index_dir.join(format!("{profile}.tmp.{}", std::process::id()));

        let mut file = OpenOptions::new().create(true).write(true).truncate(true).open(&temp_path)?;
        writeln!(file, "{}", digest_to_hex(build_key))?;
        file.sync_all()?;
        drop(file);

        fs::rename(temp_path, path)?;
        Ok(())
    }

    /// Performs garbage collection, retaining current profile generations and the most recent `keep` generations.
    pub fn collect_garbage(&self, keep: usize) -> Result<(), StateDirError> {
        let mut active_generations = BTreeMap::new();

        // 1. Current pointers
        let current_dir = self.root.join("current");
        if current_dir.exists() {
            for entry in fs::read_dir(&current_dir)?.flatten() {
                if let Ok(content) = fs::read_to_string(entry.path()) {
                    if let Some(digest) = digest_from_hex(content.trim()) {
                        active_generations.insert(digest, true);
                    }
                }
            }
        }

        // 2. Scan generations by creation mtime
        let gen_dir = self.root.join("generations");
        if gen_dir.exists() {
            let mut all_gens = Vec::new();
            for entry in fs::read_dir(&gen_dir)?.flatten() {
                let name = entry.file_name().to_string_lossy().into_owned();
                if let Some(digest) = digest_from_hex(&name) {
                    let mtime = entry.metadata().and_then(|m| m.modified()).unwrap_or(std::time::SystemTime::UNIX_EPOCH);
                    all_gens.push((mtime, digest, entry.path()));
                }
            }
            all_gens.sort_by_key(|generation| std::cmp::Reverse(generation.0)); // newest first

            for (i, (_, digest, _)) in all_gens.iter().enumerate() {
                if i < keep {
                    active_generations.insert(*digest, true);
                }
            }

            // Remove unreferenced generations
            for (_, digest, path) in all_gens {
                if !active_generations.contains_key(&digest) {
                    let _ = fs::remove_dir_all(path);
                }
            }
        }

        Ok(())
    }
}
