//! Transactional filesystem primitives: cross-platform package lock, atomic writes,
//! and project-state mutation journals.
//!
//! Conforms to INV-T1, INV-T2, INV-L1.

use fs2::FileExt;
use std::fs::{self, File, OpenOptions};
use std::io::{Result, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use thiserror::Error;

const TRANSACTIONS_DIR: &str = ".telos/transactions";
const JOURNAL_FILE: &str = "journal.json";

/// Errors occurring during transactional project mutations.
#[derive(Debug, Error)]
pub enum TxError {
    #[error("failed to acquire project lock: {0}")]
    Lock(std::io::Error),

    #[error("mutation commit failed: {0}")]
    CommitFailed(String),

    #[error("mutation recovery failed: {0}")]
    RecoveryFailed(String),

    #[error("I/O error during transaction: {0}")]
    Io(#[from] std::io::Error),
}

impl TxError {
    pub fn code(&self) -> &'static str {
        match self {
            Self::CommitFailed(_) => "ARCHON-MUTATION-COMMIT-FAILED",
            Self::RecoveryFailed(_) => "ARCHON-MUTATION-RECOVERY-FAILED",
            _ => "ARCHON-TX-ERROR",
        }
    }
}

/// Advisory exclusive file lock on a package directory (`<root>/.telos/lock`).
///
/// Uses `fs2::FileExt` for true cross-platform exclusive file locking on both Unix and Windows.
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
pub enum LockfileCommit<'a> {
    Unchanged,
    Modified(&'a [u8]),
    Remove,
}

#[derive(serde::Serialize, serde::Deserialize)]
struct TransactionJournal {
    manifest_action: String,
    staged_manifest: Option<PathBuf>,
    target_manifest: PathBuf,
    lockfile_action: String,
    staged_lockfile: Option<PathBuf>,
    target_lockfile: PathBuf,
}

/// A transactional boundary around project manifest and lockfile mutations.
pub struct ProjectMutation {
    root: PathBuf,
    manifest_path: PathBuf,
    lockfile_path: PathBuf,
    _lock: PackageLock,
    original: ProjectStateSnapshot,
    committed: bool,
    staged_manifest: Option<PathBuf>,
    staged_lockfile: Option<PathBuf>,
}

impl ProjectMutation {
    /// Begins a project mutation under an exclusive package lock, recovering any pending journal.
    pub fn begin(root: &Path, manifest_path: &Path) -> std::result::Result<Self, TxError> {
        let lock = PackageLock::acquire(root).map_err(TxError::Lock)?;

        // Check for and recover any pending journal
        let journal_path = root.join(TRANSACTIONS_DIR).join(JOURNAL_FILE);
        if journal_path.is_file() {
            Self::recover(&journal_path)?;
        }

        let manifest_bytes = fs::read(manifest_path)?;
        let lockfile_path = root.join(crate::lockfile::LOCKFILE_NAME);
        let lockfile_bytes = if lockfile_path.is_file() { Some(fs::read(&lockfile_path)?) } else { None };

        let original = ProjectStateSnapshot {
            manifest_bytes,
            lockfile_bytes,
        };

        Ok(Self {
            root: root.to_path_buf(),
            manifest_path: manifest_path.to_path_buf(),
            lockfile_path,
            _lock: lock,
            original,
            committed: false,
            staged_manifest: None,
            staged_lockfile: None,
        })
    }

    /// Accesses the pre-mutation snapshot.
    pub fn original(&self) -> &ProjectStateSnapshot {
        &self.original
    }

    /// Commits candidate changes atomically using a durable intent journal.
    pub fn commit(mut self, manifest: ManifestCommit<'_>, lockfile: LockfileCommit<'_>) -> std::result::Result<(), TxError> {
        let mut manifest_action = "none".to_string();
        let mut lockfile_action = "none".to_string();

        let parent = self.manifest_path.parent().unwrap_or(Path::new("."));
        static PID_COUNTER: AtomicU64 = AtomicU64::new(0);
        let nonce = PID_COUNTER.fetch_add(1, Ordering::Relaxed);

        if let ManifestCommit::Modified(bytes) = manifest {
            manifest_action = "replace".to_string();
            let staged = parent.join(format!(".Archon.toml.candidate.{}.{nonce}", std::process::id()));
            let mut file = File::create(&staged)?;
            file.write_all(bytes)?;
            file.sync_all()?;
            self.staged_manifest = Some(staged);
        }

        match lockfile {
            LockfileCommit::Modified(bytes) => {
                lockfile_action = "replace".to_string();
                let staged = self.root.join(format!(".Archon.lock.candidate.{}.{nonce}", std::process::id()));
                let mut file = File::create(&staged)?;
                file.write_all(bytes)?;
                file.sync_all()?;
                self.staged_lockfile = Some(staged);
            }
            LockfileCommit::Remove => {
                lockfile_action = "remove".to_string();
            }
            LockfileCommit::Unchanged => {}
        }

        // If no mutations requested, finish cleanly
        if manifest_action == "none" && lockfile_action == "none" {
            self.committed = true;
            return Ok(());
        }

        // Write commit-intent journal
        let tx_dir = self.root.join(TRANSACTIONS_DIR);
        fs::create_dir_all(&tx_dir)?;
        let journal_path = tx_dir.join(JOURNAL_FILE);

        let journal = TransactionJournal {
            manifest_action: manifest_action.clone(),
            staged_manifest: self.staged_manifest.clone(),
            target_manifest: self.manifest_path.clone(),
            lockfile_action: lockfile_action.clone(),
            staged_lockfile: self.staged_lockfile.clone(),
            target_lockfile: self.lockfile_path.clone(),
        };

        let journal_bytes = serde_json::to_vec_pretty(&journal).map_err(|e| TxError::CommitFailed(e.to_string()))?;
        atomic_write(&journal_path, &journal_bytes).map_err(|e| TxError::CommitFailed(e.to_string()))?;

        // Execute commit actions
        if let Some(staged) = &self.staged_manifest {
            fs::rename(staged, &self.manifest_path).map_err(|e| TxError::CommitFailed(format!("failed to rename manifest: {e}")))?;
            self.staged_manifest = None;
        }

        if lockfile_action == "replace" {
            if let Some(staged) = &self.staged_lockfile {
                fs::rename(staged, &self.lockfile_path).map_err(|e| TxError::CommitFailed(format!("failed to rename lockfile: {e}")))?;
                self.staged_lockfile = None;
            }
        } else if lockfile_action == "remove" && self.lockfile_path.is_file() {
            fs::remove_file(&self.lockfile_path).map_err(|e| TxError::CommitFailed(format!("failed to remove lockfile: {e}")))?;
        }

        // Remove journal upon completion
        fs::remove_file(&journal_path).map_err(TxError::Io)?;
        self.committed = true;
        Ok(())
    }

    fn recover(journal_path: &Path) -> std::result::Result<(), TxError> {
        let content = fs::read_to_string(journal_path).map_err(|e| TxError::RecoveryFailed(e.to_string()))?;
        let journal: TransactionJournal = serde_json::from_str(&content).map_err(|e| TxError::RecoveryFailed(e.to_string()))?;

        // Complete commit actions idempotently
        if journal.manifest_action == "replace" {
            if let Some(staged) = &journal.staged_manifest {
                if staged.is_file() {
                    fs::rename(staged, &journal.target_manifest).map_err(|e| TxError::RecoveryFailed(e.to_string()))?;
                }
            }
        }

        if journal.lockfile_action == "replace" {
            if let Some(staged) = &journal.staged_lockfile {
                if staged.is_file() {
                    fs::rename(staged, &journal.target_lockfile).map_err(|e| TxError::RecoveryFailed(e.to_string()))?;
                }
            }
        } else if journal.lockfile_action == "remove" && journal.target_lockfile.is_file() {
            fs::remove_file(&journal.target_lockfile).map_err(|e| TxError::RecoveryFailed(e.to_string()))?;
        }

        fs::remove_file(journal_path).map_err(|e| TxError::RecoveryFailed(e.to_string()))?;
        Ok(())
    }
}

impl Drop for ProjectMutation {
    fn drop(&mut self) {
        if !self.committed {
            if let Some(staged) = &self.staged_manifest {
                let _ = fs::remove_file(staged);
            }
            if let Some(staged) = &self.staged_lockfile {
                let _ = fs::remove_file(staged);
            }
        }
    }
}

/// Atomically writes `bytes` to `path` via a temporary file in the same directory,
/// calling `sync_all()` before renaming into place.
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

    if let Err(err) = fs::rename(&tmp_path, path) {
        let _ = fs::remove_file(&tmp_path);
        return Err(err);
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_package_lock_acquisition_and_release() {
        let temp = tempfile::tempdir().expect("tempdir");
        let root = temp.path();
        {
            let lock = PackageLock::acquire(root).expect("lock acquire");
            assert!(lock.lock_path().is_file());
        }
        let lock2 = PackageLock::acquire(root).expect("lock re-acquire");
        assert!(lock2.lock_path().is_file());
    }

    #[test]
    fn test_atomic_write() {
        let temp = tempfile::tempdir().expect("tempdir");
        let file = temp.path().join("sub/test.txt");
        atomic_write(&file, b"hello world").expect("atomic write");
        assert_eq!(fs::read_to_string(&file).expect("read"), "hello world");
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
            // Drop without committing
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
}
