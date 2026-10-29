//! Transactional filesystem primitives: cross-platform authority & package locks,
//! atomic file replacement, and multi-file authority transaction journals with digest-verified recovery.
//!
//! Conforms to INV-T1, INV-T2, INV-L1, and WS-I14.

use fs2::FileExt;
use std::fs::{self, File, OpenOptions};
use std::io::{Result, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use thiserror::Error;

const TRANSACTIONS_DIR: &str = ".telos/transactions";
const AUTHORITY_LOCKS_DIR: &str = ".telos/locks";
const AUTHORITY_LOCK_FILE: &str = "authority.lock";
const JOURNAL_FILE: &str = "journal.json";
const JOURNAL_SCHEMA_V2: u32 = 2;

/// Errors occurring during transactional project or workspace authority mutations.
#[derive(Debug, Error)]
pub enum TxError {
    #[error("failed to acquire authority lock: {0}")]
    Lock(std::io::Error),

    #[error("mutation commit failed: {0}")]
    CommitFailed(String),

    #[error("mutation recovery failed: {0}")]
    RecoveryFailed(String),

    #[error("concurrent authority mutation detected: {0}")]
    ConcurrentMutation(String),

    #[error("I/O error during transaction: {0}")]
    Io(#[from] std::io::Error),
}

impl TxError {
    pub fn code(&self) -> &'static str {
        match self {
            Self::CommitFailed(_) => "ARCHON-MUTATION-COMMIT-FAILED",
            Self::RecoveryFailed(_) => "ARCHON-MUTATION-RECOVERY-FAILED",
            Self::ConcurrentMutation(_) => "ARCHON-WORKSPACE-CONCURRENT-MUTATION",
            _ => "ARCHON-TX-ERROR",
        }
    }
}

/// Advisory exclusive file lock on a package directory (`<root>/.telos/lock`).
///
/// Used for package-local compiler/build state. Distinct from [`AuthorityLock`].
pub struct PackageLock {
    _file: File,
    lock_path: PathBuf,
}

impl PackageLock {
    /// Acquires an advisory exclusive file lock for the package at `root`.
    pub fn acquire(root: &Path) -> Result<Self> {
        let telos_dir = root.join(".telos");
        fs::create_dir_all(&telos_dir)?;
        let lock_path = telos_dir.join("lock");
        let file = OpenOptions::new().read(true).write(true).create(true).truncate(false).open(&lock_path)?;

        file.lock_exclusive()?;
        Ok(Self { _file: file, lock_path })
    }

    /// Path to the lock file.
    pub fn lock_path(&self) -> &Path {
        &self.lock_path
    }
}

/// Advisory exclusive file lock on a resolution domain's authority (`<domain_root>/.telos/locks/authority.lock`).
///
/// Protects root `Archon.toml`, member `Archon.toml` mutations, root `Archon.lock`, and transaction journals
/// without blocking package-local compiler `.telos/lock` locks.
pub struct AuthorityLock {
    _file: File,
    lock_path: PathBuf,
}

impl AuthorityLock {
    /// Acquires an advisory exclusive authority lock for the domain at `domain_root`.
    pub fn acquire(domain_root: &Path) -> Result<Self> {
        let locks_dir = domain_root.join(AUTHORITY_LOCKS_DIR);
        fs::create_dir_all(&locks_dir)?;
        let lock_path = locks_dir.join(AUTHORITY_LOCK_FILE);
        let file = OpenOptions::new().read(true).write(true).create(true).truncate(false).open(&lock_path)?;

        file.lock_exclusive()?;
        Ok(Self { _file: file, lock_path })
    }

    /// Path to the authority lock file.
    pub fn lock_path(&self) -> &Path {
        &self.lock_path
    }
}

/// Domain-separated BLAKE3 digest of a single file's contents.
pub fn file_digest(path: &Path) -> Result<Option<String>> {
    if !path.is_file() {
        return Ok(None);
    }
    let bytes = fs::read(path)?;
    Ok(Some(bytes_digest(&bytes)))
}

/// Computes the canonical `blake3:<hex>` digest for `bytes`.
pub fn bytes_digest(bytes: &[u8]) -> String {
    let mut hasher = blake3::Hasher::new();
    hasher.update(b"telos.archon.tx-file.v1\0");
    hasher.update(bytes);
    format!("blake3:{}", hasher.finalize().to_hex())
}

/// Snapshot generation of a set of authority files (`Archon.toml`s and `Archon.lock`)
/// used to detect concurrent modifications across optimistic solve phases.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct AuthorityGeneration {
    tracked_files: Vec<(PathBuf, Option<String>)>,
    digest: String,
}

impl AuthorityGeneration {
    /// Captures the current authority generation for `paths`.
    pub fn snapshot(paths: impl IntoIterator<Item = PathBuf>) -> Result<Self> {
        let mut tracked_files: Vec<(PathBuf, Option<String>)> = Vec::new();
        for path in paths {
            let digest = file_digest(&path)?;
            tracked_files.push((path, digest));
        }
        tracked_files.sort_by(|a, b| a.0.cmp(&b.0));
        tracked_files.dedup_by(|a, b| a.0 == b.0);

        let digest = Self::compute_composite_digest(&tracked_files);
        Ok(Self { tracked_files, digest })
    }

    fn compute_composite_digest(tracked_files: &[(PathBuf, Option<String>)]) -> String {
        let mut hasher = blake3::Hasher::new();
        hasher.update(b"telos.archon.authority-generation.v1\0");
        hasher.update(&(tracked_files.len() as u64).to_le_bytes());
        for (path, file_dig) in tracked_files {
            let p_str = path.to_string_lossy();
            hasher.update(&(p_str.len() as u64).to_le_bytes());
            hasher.update(p_str.as_bytes());
            match file_dig {
                Some(d) => {
                    hasher.update(&[1u8]);
                    hasher.update(&(d.len() as u64).to_le_bytes());
                    hasher.update(d.as_bytes());
                }
                None => {
                    hasher.update(&[0u8]);
                }
            }
        }
        format!("blake3:{}", hasher.finalize().to_hex())
    }

    /// Returns the composite generation digest string.
    pub fn as_str(&self) -> &str {
        &self.digest
    }

    /// Verifies that every tracked file still has the exact same digest as when snapshotted.
    pub fn verify_current(&self) -> std::result::Result<(), TxError> {
        for (path, expected) in &self.tracked_files {
            let current = file_digest(path)?;
            if &current != expected {
                return Err(TxError::ConcurrentMutation(format!(
                    "authority file `{}` changed concurrently (expected {:?}, found {:?})",
                    path.display(),
                    expected,
                    current
                )));
            }
        }
        Ok(())
    }
}

/// Cross-platform atomic file replacement (`staged` -> `target`).
///
/// Replaces `target` if it already exists and syncs the containing directory where supported.
pub fn atomic_replace_file(staged: &Path, target: &Path) -> Result<()> {
    if let Some(parent) = target.parent() {
        fs::create_dir_all(parent)?;
    }

    #[cfg(windows)]
    {
        if target.exists() {
            if let Ok(meta) = fs::metadata(target) {
                let mut perms = meta.permissions();
                if perms.readonly() {
                    perms.set_readonly(false);
                    let _ = fs::set_permissions(target, perms);
                }
            }
        }
    }

    fs::rename(staged, target)?;
    sync_parent_dir(target);
    Ok(())
}

fn sync_parent_dir(target: &Path) {
    #[cfg(unix)]
    {
        if let Some(parent) = target.parent() {
            if let Ok(dir) = File::open(parent) {
                let _ = dir.sync_all();
            }
        }
    }
    #[cfg(not(unix))]
    {
        let _ = target;
    }
}

/// Action to perform on an authority file in a transaction.
#[derive(Clone, Copy, Debug, Eq, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum FileAction {
    Replace,
    Remove,
}

/// Phase of a durable transaction journal.
#[derive(Clone, Copy, Debug, Eq, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum TransactionPhase {
    Prepared,
}

#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
struct JournalOperation {
    target: PathBuf,
    action: FileAction,
    staged: Option<PathBuf>,
    old_digest: Option<String>,
    new_digest: Option<String>,
    #[serde(default)]
    is_lockfile: bool,
}

#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
struct TransactionJournal {
    #[serde(default = "default_schema")]
    schema: u32,
    #[serde(default)]
    txid: String,
    #[serde(default)]
    expected_generation: String,
    #[serde(default = "default_phase")]
    phase: TransactionPhase,
    #[serde(default)]
    operations: Vec<JournalOperation>,
    // Legacy v1 fields for backwards-compatible recovery if an older journal exists:
    #[serde(default)]
    manifest_action: Option<String>,
    #[serde(default)]
    staged_manifest: Option<PathBuf>,
    #[serde(default)]
    target_manifest: Option<PathBuf>,
    #[serde(default)]
    lockfile_action: Option<String>,
    #[serde(default)]
    staged_lockfile: Option<PathBuf>,
    #[serde(default)]
    target_lockfile: Option<PathBuf>,
}

fn default_schema() -> u32 {
    1
}

fn default_phase() -> TransactionPhase {
    TransactionPhase::Prepared
}

/// Fault injection points for deterministic transaction crash/recovery testing.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum CommitFaultPoint {
    /// Fail after staging files, before writing `journal.json`.
    BeforeJournal,
    /// Fail immediately after writing and syncing `journal.json`, before replacing any target.
    AfterJournal,
    /// Fail immediately after replacing the Nth (0-indexed) non-lockfile manifest operation.
    AfterManifestReplace(usize),
    /// Fail immediately before replacing/removing the lockfile.
    BeforeLockReplace,
    /// Fail immediately after replacing/removing the lockfile, before removing `journal.json`.
    AfterLockReplace,
}

#[derive(Clone, Debug)]
struct PlannedOperation {
    target: PathBuf,
    action: FileAction,
    new_bytes: Option<Vec<u8>>,
    is_lockfile: bool,
}

/// Generic multi-file authority transaction for workspace and standalone mutations.
///
/// Guarantees that once `journal.json` is written, staged payload files are never deleted on `Drop`,
/// allowing subsequent startup recovery to deterministically complete the candidate generation.
pub struct AuthorityTransaction {
    domain_root: PathBuf,
    txid: String,
    expected_generation: Option<AuthorityGeneration>,
    planned: Vec<PlannedOperation>,
    staged_paths: Vec<PathBuf>,
    journal_written: bool,
    committed: bool,
    _lock: AuthorityLock,
}

impl AuthorityTransaction {
    /// Acquires the domain [`AuthorityLock`], recovers any incomplete transaction journal,
    /// and begins a new authority transaction rooted at `domain_root`.
    pub fn begin(domain_root: &Path) -> std::result::Result<Self, TxError> {
        let lock = AuthorityLock::acquire(domain_root).map_err(TxError::Lock)?;
        Self::recover_if_needed_locked(domain_root)?;

        static TX_COUNTER: AtomicU64 = AtomicU64::new(0);
        let seq = TX_COUNTER.fetch_add(1, Ordering::Relaxed);
        let txid = format!("tx-{}-{seq}", std::process::id());

        Ok(Self {
            domain_root: domain_root.to_path_buf(),
            txid,
            expected_generation: None,
            planned: Vec::new(),
            staged_paths: Vec::new(),
            journal_written: false,
            committed: false,
            _lock: lock,
        })
    }

    /// Acquires the domain [`AuthorityLock`] and recovers any pending journal without starting a new mutation.
    pub fn recover_pending(domain_root: &Path) -> std::result::Result<(), TxError> {
        let _lock = AuthorityLock::acquire(domain_root).map_err(TxError::Lock)?;
        Self::recover_if_needed_locked(domain_root)
    }

    fn journal_path(domain_root: &Path) -> PathBuf {
        domain_root.join(TRANSACTIONS_DIR).join(JOURNAL_FILE)
    }

    fn recover_if_needed_locked(domain_root: &Path) -> std::result::Result<(), TxError> {
        let journal_path = Self::journal_path(domain_root);
        if journal_path.is_file() {
            Self::recover(&journal_path)?;
        }
        Ok(())
    }

    /// Attaches an expected [`AuthorityGeneration`] that must still hold when `commit` runs.
    pub fn with_expected_generation(mut self, generation: AuthorityGeneration) -> Self {
        self.expected_generation = Some(generation);
        self
    }

    /// Queues a manifest or authority file replacement.
    pub fn replace_file(&mut self, target: impl Into<PathBuf>, new_bytes: Vec<u8>) {
        self.planned.push(PlannedOperation {
            target: target.into(),
            action: FileAction::Replace,
            new_bytes: Some(new_bytes),
            is_lockfile: false,
        });
    }

    /// Queues a lockfile replacement.
    pub fn replace_lockfile(&mut self, target: impl Into<PathBuf>, new_bytes: Vec<u8>) {
        self.planned.push(PlannedOperation {
            target: target.into(),
            action: FileAction::Replace,
            new_bytes: Some(new_bytes),
            is_lockfile: true,
        });
    }

    /// Queues a file/lockfile removal.
    pub fn remove_file(&mut self, target: impl Into<PathBuf>, is_lockfile: bool) {
        self.planned.push(PlannedOperation {
            target: target.into(),
            action: FileAction::Remove,
            new_bytes: None,
            is_lockfile,
        });
    }

    /// Applies `LockfileCommit` to `lockfile_path`.
    pub fn apply_lockfile_commit(&mut self, lockfile_path: impl Into<PathBuf>, commit: LockfileCommit<'_>) {
        let path = lockfile_path.into();
        match commit {
            LockfileCommit::Unchanged => {}
            LockfileCommit::Modified(bytes) => self.replace_lockfile(path, bytes.to_vec()),
            LockfileCommit::Remove => self.remove_file(path, true),
        }
    }

    /// Commits all queued operations atomically using the durable journal protocol.
    pub fn commit(self) -> std::result::Result<(), TxError> {
        self.commit_with_fault(None)
    }

    /// Commits all queued operations with an optional fault injection point for testing.
    pub fn commit_with_fault(mut self, fault: Option<CommitFaultPoint>) -> std::result::Result<(), TxError> {
        if let Some(expected_gen) = &self.expected_generation {
            expected_gen.verify_current()?;
        }

        if self.planned.is_empty() {
            self.committed = true;
            return Ok(());
        }

        static STAGE_COUNTER: AtomicU64 = AtomicU64::new(0);
        let mut journal_ops = Vec::with_capacity(self.planned.len());

        for op in &self.planned {
            let old_digest = file_digest(&op.target)?;
            match op.action {
                FileAction::Replace => {
                    let bytes = op.new_bytes.as_deref().unwrap_or(&[]);
                    let new_digest = bytes_digest(bytes);
                    let parent = op.target.parent().unwrap_or(Path::new("."));
                    fs::create_dir_all(parent)?;
                    let file_name = op.target.file_name().and_then(|n| n.to_str()).unwrap_or("file");
                    let nonce = STAGE_COUNTER.fetch_add(1, Ordering::Relaxed);
                    let staged = parent.join(format!(".{file_name}.candidate.{}.{nonce}", std::process::id()));
                    {
                        let mut f = File::create(&staged)?;
                        f.write_all(bytes)?;
                        f.sync_all()?;
                    }
                    self.staged_paths.push(staged.clone());
                    journal_ops.push(JournalOperation {
                        target: op.target.clone(),
                        action: FileAction::Replace,
                        staged: Some(staged),
                        old_digest,
                        new_digest: Some(new_digest),
                        is_lockfile: op.is_lockfile,
                    });
                }
                FileAction::Remove => {
                    journal_ops.push(JournalOperation {
                        target: op.target.clone(),
                        action: FileAction::Remove,
                        staged: None,
                        old_digest,
                        new_digest: None,
                        is_lockfile: op.is_lockfile,
                    });
                }
            }
        }

        if fault == Some(CommitFaultPoint::BeforeJournal) {
            return Err(TxError::CommitFailed("injected fault before journal write".into()));
        }

        let tx_dir = self.domain_root.join(TRANSACTIONS_DIR);
        fs::create_dir_all(&tx_dir)?;
        let journal_path = tx_dir.join(JOURNAL_FILE);

        let expected_gen_str = self
            .expected_generation
            .as_ref()
            .map(|g| g.as_str().to_owned())
            .unwrap_or_default();

        let journal = TransactionJournal {
            schema: JOURNAL_SCHEMA_V2,
            txid: self.txid.clone(),
            expected_generation: expected_gen_str,
            phase: TransactionPhase::Prepared,
            operations: journal_ops.clone(),
            manifest_action: None,
            staged_manifest: None,
            target_manifest: None,
            lockfile_action: None,
            staged_lockfile: None,
            target_lockfile: None,
        };

        let journal_bytes = serde_json::to_vec_pretty(&journal).map_err(|e| TxError::CommitFailed(e.to_string()))?;
        atomic_write(&journal_path, &journal_bytes).map_err(|e| TxError::CommitFailed(e.to_string()))?;
        sync_parent_dir(&journal_path);

        // Once the journal is durably on disk, staged files are owned by the journal and
        // MUST NOT be deleted on Drop if an error/fault occurs during target replacement.
        self.journal_written = true;

        if fault == Some(CommitFaultPoint::AfterJournal) {
            return Err(TxError::CommitFailed("injected fault after journal write".into()));
        }

        let mut manifest_replace_idx = 0usize;
        for op in &journal_ops {
            if op.is_lockfile && fault == Some(CommitFaultPoint::BeforeLockReplace) {
                return Err(TxError::CommitFailed("injected fault before lockfile replace".into()));
            }

            match op.action {
                FileAction::Replace => {
                    let staged = op.staged.as_ref().expect("replace op has staged path");
                    atomic_replace_file(staged, &op.target)
                        .map_err(|e| TxError::CommitFailed(format!("failed to replace {}: {e}", op.target.display())))?;
                }
                FileAction::Remove => {
                    if op.target.is_file() {
                        fs::remove_file(&op.target)
                            .map_err(|e| TxError::CommitFailed(format!("failed to remove {}: {e}", op.target.display())))?;
                        sync_parent_dir(&op.target);
                    }
                }
            }

            if op.is_lockfile {
                if fault == Some(CommitFaultPoint::AfterLockReplace) {
                    return Err(TxError::CommitFailed("injected fault after lockfile replace".into()));
                }
            } else if op.action == FileAction::Replace {
                if fault == Some(CommitFaultPoint::AfterManifestReplace(manifest_replace_idx)) {
                    return Err(TxError::CommitFailed(format!(
                        "injected fault after manifest replace #{manifest_replace_idx}"
                    )));
                }
                manifest_replace_idx += 1;
            }
        }

        fs::remove_file(&journal_path).map_err(TxError::Io)?;
        sync_parent_dir(&journal_path);
        self.committed = true;
        Ok(())
    }

    fn recover(journal_path: &Path) -> std::result::Result<(), TxError> {
        let content = fs::read_to_string(journal_path).map_err(|e| TxError::RecoveryFailed(e.to_string()))?;
        let journal: TransactionJournal = serde_json::from_str(&content).map_err(|e| TxError::RecoveryFailed(e.to_string()))?;

        if journal.schema >= JOURNAL_SCHEMA_V2 || !journal.operations.is_empty() {
            for op in &journal.operations {
                let current_digest = file_digest(&op.target).map_err(|e| TxError::RecoveryFailed(e.to_string()))?;
                match op.action {
                    FileAction::Replace => {
                        if current_digest == op.new_digest {
                            // Already committed; remove leftover staged file if any
                            if let Some(staged) = &op.staged
                                && staged.is_file()
                            {
                                let _ = fs::remove_file(staged);
                            }
                        } else if current_digest == op.old_digest {
                            // Needs staged replacement applied
                            let staged = op.staged.as_ref().ok_or_else(|| {
                                TxError::RecoveryFailed(format!("journal operation for `{}` is missing staged path", op.target.display()))
                            })?;
                            if !staged.is_file() {
                                return Err(TxError::RecoveryFailed(format!(
                                    "staged payload `{}` for `{}` is missing while target still matches pre-transaction state",
                                    staged.display(),
                                    op.target.display()
                                )));
                            }
                            let staged_digest = file_digest(staged).map_err(|e| TxError::RecoveryFailed(e.to_string()))?;
                            if staged_digest != op.new_digest {
                                return Err(TxError::RecoveryFailed(format!(
                                    "staged payload `{}` digest {:?} does not match expected {:?}",
                                    staged.display(),
                                    staged_digest,
                                    op.new_digest
                                )));
                            }
                            atomic_replace_file(staged, &op.target).map_err(|e| {
                                TxError::RecoveryFailed(format!("failed to apply staged replacement for `{}`: {e}", op.target.display()))
                            })?;
                        } else {
                            return Err(TxError::RecoveryFailed(format!(
                                "recovery conflict on `{}`: target digest {:?} matches neither old digest {:?} nor new digest {:?}",
                                op.target.display(),
                                current_digest,
                                op.old_digest,
                                op.new_digest
                            )));
                        }
                    }
                    FileAction::Remove => {
                        if current_digest.is_none() {
                            // Already removed
                        } else if current_digest == op.old_digest {
                            fs::remove_file(&op.target)
                                .map_err(|e| TxError::RecoveryFailed(format!("failed to remove `{}`: {e}", op.target.display())))?;
                            sync_parent_dir(&op.target);
                        } else {
                            return Err(TxError::RecoveryFailed(format!(
                                "recovery conflict on `{}`: target digest {:?} does not match expected old digest {:?} before removal",
                                op.target.display(),
                                current_digest,
                                op.old_digest
                            )));
                        }
                    }
                }
            }
        } else {
            // Legacy v1 recovery fallback
            if journal.manifest_action.as_deref() == Some("replace")
                && let (Some(staged), Some(target)) = (&journal.staged_manifest, &journal.target_manifest)
                && staged.is_file()
            {
                atomic_replace_file(staged, target).map_err(|e| TxError::RecoveryFailed(e.to_string()))?;
            }
            if journal.lockfile_action.as_deref() == Some("replace") {
                if let (Some(staged), Some(target)) = (&journal.staged_lockfile, &journal.target_lockfile)
                    && staged.is_file()
                {
                    atomic_replace_file(staged, target).map_err(|e| TxError::RecoveryFailed(e.to_string()))?;
                }
            } else if journal.lockfile_action.as_deref() == Some("remove")
                && let Some(target) = &journal.target_lockfile
                && target.is_file()
            {
                fs::remove_file(target).map_err(|e| TxError::RecoveryFailed(e.to_string()))?;
            }
        }

        fs::remove_file(journal_path).map_err(|e| TxError::RecoveryFailed(e.to_string()))?;
        sync_parent_dir(journal_path);
        Ok(())
    }
}

impl Drop for AuthorityTransaction {
    fn drop(&mut self) {
        // Staged payloads may ONLY be cleaned up if the journal has NOT been written yet.
        // Once the journal is on disk, recovery owns the staged payloads.
        if !self.committed && !self.journal_written {
            for staged in &self.staged_paths {
                let _ = fs::remove_file(staged);
            }
        }
    }
}

/// Snapshot of pre-operation project state for atomicity and rollback verification.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ProjectStateSnapshot {
    pub manifest_bytes: Vec<u8>,
    pub lockfile_bytes: Option<Vec<u8>>,
}

/// Desired mutation to `Archon.toml`.
pub enum ManifestCommit<'a> {
    Unchanged,
    Modified(&'a [u8]),
}

/// Desired mutation to `Archon.lock`.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum LockfileCommit<'a> {
    Unchanged,
    Modified(&'a [u8]),
    Remove,
}

/// A transactional boundary around single-package manifest and lockfile mutations,
/// backed by [`AuthorityTransaction`].
pub struct ProjectMutation {
    tx: AuthorityTransaction,
    manifest_path: PathBuf,
    lockfile_path: PathBuf,
    original: ProjectStateSnapshot,
}

impl ProjectMutation {
    /// Begins a project mutation under an exclusive authority lock, recovering any pending journal.
    pub fn begin(root: &Path, manifest_path: &Path) -> std::result::Result<Self, TxError> {
        let tx = AuthorityTransaction::begin(root)?;

        let manifest_bytes = fs::read(manifest_path)?;
        let lockfile_path = root.join(crate::lockfile::LOCKFILE_NAME);
        let lockfile_bytes = if lockfile_path.is_file() { Some(fs::read(&lockfile_path)?) } else { None };

        let original = ProjectStateSnapshot {
            manifest_bytes,
            lockfile_bytes,
        };

        let generation = AuthorityGeneration::snapshot([manifest_path.to_path_buf(), lockfile_path.clone()])?;
        let tx = tx.with_expected_generation(generation);

        Ok(Self {
            tx,
            manifest_path: manifest_path.to_path_buf(),
            lockfile_path,
            original,
        })
    }

    /// Accesses the pre-mutation snapshot.
    pub fn original(&self) -> &ProjectStateSnapshot {
        &self.original
    }

    /// Commits candidate changes atomically using a durable intent journal.
    pub fn commit(mut self, manifest: ManifestCommit<'_>, lockfile: LockfileCommit<'_>) -> std::result::Result<(), TxError> {
        if let ManifestCommit::Modified(bytes) = manifest {
            self.tx.replace_file(self.manifest_path.clone(), bytes.to_vec());
        }
        self.tx.apply_lockfile_commit(self.lockfile_path.clone(), lockfile);
        self.tx.commit()
    }
}

/// Atomically writes `bytes` to `path` via a temporary file in the same directory,
/// calling `sync_all()` before replacing `path`.
pub fn atomic_write(path: &Path, bytes: &[u8]) -> Result<()> {
    let parent = path.parent().unwrap_or(Path::new("."));
    fs::create_dir_all(parent)?;

    static COUNTER: AtomicU64 = AtomicU64::new(0);
    let nonce = COUNTER.fetch_add(1, Ordering::Relaxed);
    let file_name = path.file_name().and_then(|n| n.to_str()).unwrap_or("tmp");
    let tmp_path = parent.join(format!(".{file_name}.tmp.{}.{nonce}", std::process::id()));

    {
        let mut file = File::create(&tmp_path)?;
        file.write_all(bytes)?;
        file.sync_all()?;
    }

    if let Err(err) = atomic_replace_file(&tmp_path, path) {
        let _ = fs::remove_file(&tmp_path);
        return Err(err);
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_package_and_authority_locks_are_distinct() {
        let temp = tempfile::tempdir().expect("tempdir");
        let root = temp.path();
        let pkg_lock = PackageLock::acquire(root).expect("pkg lock");
        let auth_lock = AuthorityLock::acquire(root).expect("authority lock");
        assert!(pkg_lock.lock_path().is_file());
        assert!(auth_lock.lock_path().is_file());
        assert_ne!(pkg_lock.lock_path(), auth_lock.lock_path());
    }

    #[test]
    fn test_atomic_write_and_existing_file_replacement_works_on_windows() {
        let temp = tempfile::tempdir().expect("tempdir");
        let file = temp.path().join("sub/Archon.toml");
        atomic_write(&file, b"version 1").expect("initial write");
        assert_eq!(fs::read_to_string(&file).expect("read"), "version 1");

        // Replace existing file via atomic_replace_file
        let staged = temp.path().join("sub/.Archon.toml.candidate");
        fs::write(&staged, b"version 2").expect("write staged");
        atomic_replace_file(&staged, &file).expect("replace existing file");
        assert_eq!(fs::read_to_string(&file).expect("read"), "version 2");
        assert!(!staged.exists());
    }

    #[test]
    fn test_project_mutation_rollback_on_drop() {
        let temp = tempfile::tempdir().expect("tempdir");
        let root = temp.path();
        let manifest = root.join("Archon.toml");
        let lockfile = root.join("Archon.lock");

        fs::write(&manifest, "original manifest").unwrap();
        fs::write(&lockfile, "original lockfile").unwrap();

        {
            let mutation = ProjectMutation::begin(root, &manifest).unwrap();
            assert_eq!(mutation.original().manifest_bytes, b"original manifest");
            assert_eq!(mutation.original().lockfile_bytes.as_deref(), Some(b"original lockfile".as_slice()));
        }

        assert_eq!(fs::read_to_string(&manifest).unwrap(), "original manifest");
        assert_eq!(fs::read_to_string(&lockfile).unwrap(), "original lockfile");
    }

    #[test]
    fn test_project_mutation_commit() {
        let temp = tempfile::tempdir().expect("tempdir");
        let root = temp.path();
        let manifest = root.join("Archon.toml");
        let lockfile = root.join("Archon.lock");

        fs::write(&manifest, "original manifest").unwrap();

        {
            let mutation = ProjectMutation::begin(root, &manifest).unwrap();
            mutation
                .commit(ManifestCommit::Modified(b"new manifest"), LockfileCommit::Modified(b"new lockfile"))
                .unwrap();
        }

        assert_eq!(fs::read_to_string(&manifest).unwrap(), "new manifest");
        assert_eq!(fs::read_to_string(&lockfile).unwrap(), "new lockfile");
    }

    #[test]
    fn failure_before_journal() {
        let temp = tempfile::tempdir().expect("tempdir");
        let root = temp.path();
        let m1 = root.join("Archon.toml");
        let lock = root.join("Archon.lock");
        fs::write(&m1, "m1-old").unwrap();
        fs::write(&lock, "lock-old").unwrap();

        let mut tx = AuthorityTransaction::begin(root).unwrap();
        tx.replace_file(&m1, b"m1-new".to_vec());
        tx.replace_lockfile(&lock, b"lock-new".to_vec());
        let err = tx.commit_with_fault(Some(CommitFaultPoint::BeforeJournal)).unwrap_err();
        assert_eq!(err.code(), "ARCHON-MUTATION-COMMIT-FAILED");

        // No journal written -> staged files cleaned up on drop, original files intact
        assert!(!AuthorityTransaction::journal_path(root).exists());
        assert_eq!(fs::read_to_string(&m1).unwrap(), "m1-old");
        assert_eq!(fs::read_to_string(&lock).unwrap(), "lock-old");
    }

    #[test]
    fn failure_after_journal_and_staged_payload_is_never_deleted_while_live_journal_references_it() {
        let temp = tempfile::tempdir().expect("tempdir");
        let root = temp.path();
        let m1 = root.join("Archon.toml");
        let lock = root.join("Archon.lock");
        fs::write(&m1, "m1-old").unwrap();
        fs::write(&lock, "lock-old").unwrap();

        let mut tx = AuthorityTransaction::begin(root).unwrap();
        tx.replace_file(&m1, b"m1-new".to_vec());
        tx.replace_lockfile(&lock, b"lock-new".to_vec());
        let _ = tx.commit_with_fault(Some(CommitFaultPoint::AfterJournal)).unwrap_err();

        // Journal exists AND staged payloads still exist on disk
        let journal_path = AuthorityTransaction::journal_path(root);
        assert!(journal_path.is_file());
        let journal: TransactionJournal = serde_json::from_str(&fs::read_to_string(&journal_path).unwrap()).unwrap();
        for op in &journal.operations {
            assert!(op.staged.as_ref().unwrap().is_file(), "staged file must not be deleted on drop");
        }

        // Next transaction recovers and completes candidate generation
        let _tx2 = AuthorityTransaction::begin(root).unwrap();
        assert!(!journal_path.exists());
        assert_eq!(fs::read_to_string(&m1).unwrap(), "m1-new");
        assert_eq!(fs::read_to_string(&lock).unwrap(), "lock-new");
    }

    #[test]
    fn failure_after_first_and_nth_manifest_replace_recovers_to_new_generation() {
        for fault_idx in [0usize, 1usize] {
            let temp = tempfile::tempdir().expect("tempdir");
            let root = temp.path();
            let m1 = root.join("m1.toml");
            let m2 = root.join("m2.toml");
            let lock = root.join("Archon.lock");
            fs::write(&m1, "m1-old").unwrap();
            fs::write(&m2, "m2-old").unwrap();
            fs::write(&lock, "lock-old").unwrap();

            let mut tx = AuthorityTransaction::begin(root).unwrap();
            tx.replace_file(&m1, b"m1-new".to_vec());
            tx.replace_file(&m2, b"m2-new".to_vec());
            tx.replace_lockfile(&lock, b"lock-new".to_vec());
            let _ = tx
                .commit_with_fault(Some(CommitFaultPoint::AfterManifestReplace(fault_idx)))
                .unwrap_err();

            assert_eq!(fs::read_to_string(&m1).unwrap(), "m1-new");
            if fault_idx == 0 {
                assert_eq!(fs::read_to_string(&m2).unwrap(), "m2-old");
            } else {
                assert_eq!(fs::read_to_string(&m2).unwrap(), "m2-new");
            }
            assert_eq!(fs::read_to_string(&lock).unwrap(), "lock-old");

            // Recover
            AuthorityTransaction::recover_pending(root).unwrap();
            assert_eq!(fs::read_to_string(&m1).unwrap(), "m1-new");
            assert_eq!(fs::read_to_string(&m2).unwrap(), "m2-new");
            assert_eq!(fs::read_to_string(&lock).unwrap(), "lock-new");
        }
    }

    #[test]
    fn failure_before_and_after_lock_replace_recovers_cleanly() {
        for fault in [CommitFaultPoint::BeforeLockReplace, CommitFaultPoint::AfterLockReplace] {
            let temp = tempfile::tempdir().expect("tempdir");
            let root = temp.path();
            let m1 = root.join("Archon.toml");
            let lock = root.join("Archon.lock");
            fs::write(&m1, "m1-old").unwrap();
            fs::write(&lock, "lock-old").unwrap();

            let mut tx = AuthorityTransaction::begin(root).unwrap();
            tx.replace_file(&m1, b"m1-new".to_vec());
            tx.replace_lockfile(&lock, b"lock-new".to_vec());
            let _ = tx.commit_with_fault(Some(fault)).unwrap_err();

            assert!(AuthorityTransaction::journal_path(root).is_file());
            AuthorityTransaction::recover_pending(root).unwrap();
            assert!(!AuthorityTransaction::journal_path(root).exists());
            assert_eq!(fs::read_to_string(&m1).unwrap(), "m1-new");
            assert_eq!(fs::read_to_string(&lock).unwrap(), "lock-new");
        }
    }

    #[test]
    fn unexpected_target_digest_causes_recovery_conflict() {
        let temp = tempfile::tempdir().expect("tempdir");
        let root = temp.path();
        let m1 = root.join("Archon.toml");
        let lock = root.join("Archon.lock");
        fs::write(&m1, "m1-old").unwrap();
        fs::write(&lock, "lock-old").unwrap();

        let mut tx = AuthorityTransaction::begin(root).unwrap();
        tx.replace_file(&m1, b"m1-new".to_vec());
        tx.replace_lockfile(&lock, b"lock-new".to_vec());
        let _ = tx.commit_with_fault(Some(CommitFaultPoint::BeforeLockReplace)).unwrap_err();

        // Tamper with lockfile so it matches neither old nor new digest
        fs::write(&lock, "lock-tampered-by-third-party").unwrap();

        let err = AuthorityTransaction::recover_pending(root).unwrap_err();
        assert_eq!(err.code(), "ARCHON-MUTATION-RECOVERY-FAILED");
        assert!(err.to_string().contains("recovery conflict"));
    }

    #[test]
    fn concurrent_authority_mutation_detects_generation_change() {
        let temp = tempfile::tempdir().expect("tempdir");
        let root = temp.path();
        let m1 = root.join("Archon.toml");
        fs::write(&m1, "v1").unwrap();

        let snap = AuthorityGeneration::snapshot([m1.clone()]).unwrap();
        // Simulate concurrent writer modifying m1 before commit
        fs::write(&m1, "v2-concurrent").unwrap();

        let mut tx = AuthorityTransaction::begin(root).unwrap().with_expected_generation(snap);
        tx.replace_file(&m1, b"v3".to_vec());
        let err = tx.commit().unwrap_err();
        assert_eq!(err.code(), "ARCHON-WORKSPACE-CONCURRENT-MUTATION");
        assert_eq!(fs::read_to_string(&m1).unwrap(), "v2-concurrent");
    }
}
