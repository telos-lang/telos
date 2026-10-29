//! Transactional filesystem primitives: advisory package lock and atomic writes.

use std::fs::File;
use std::io::{Result, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

/// Advisory exclusive file lock on a package directory (`<root>/.telos/lock`).
pub struct PackageLock {
    _file: File,
    lock_path: PathBuf,
}

impl PackageLock {
    /// Acquires an advisory exclusive file lock for the package at `root`.
    pub fn acquire(root: &Path) -> Result<Self> {
        let telos_dir = root.join(".telos");
        std::fs::create_dir_all(&telos_dir)?;
        let lock_path = telos_dir.join("lock");
        let file = std::fs::OpenOptions::new()
            .read(true)
            .write(true)
            .create(true)
            .truncate(false)
            .open(&lock_path)?;

        #[cfg(unix)]
        {
            use std::os::unix::io::AsRawFd;
            unsafe extern "C" {
                fn flock(fd: std::os::raw::c_int, operation: std::os::raw::c_int) -> std::os::raw::c_int;
            }
            const LOCK_EX: std::os::raw::c_int = 2;
            const LOCK_NB: std::os::raw::c_int = 4;

            let nonblocking_ret = unsafe { flock(file.as_raw_fd(), LOCK_EX | LOCK_NB) };
            if nonblocking_ret != 0 {
                // If contended, block until acquired
                let blocking_ret = unsafe { flock(file.as_raw_fd(), LOCK_EX) };
                if blocking_ret != 0 {
                    return Err(std::io::Error::last_os_error());
                }
            }
        }

        Ok(Self { _file: file, lock_path })
    }

    /// Path to the lock file.
    pub fn lock_path(&self) -> &Path {
        &self.lock_path
    }
}

/// Atomically writes `bytes` to `path` via a temporary file in the same directory,
/// calling `sync_all()` before renaming into place.
pub fn atomic_write(path: &Path, bytes: &[u8]) -> Result<()> {
    let parent = path.parent().unwrap_or(Path::new("."));
    std::fs::create_dir_all(parent)?;

    static COUNTER: AtomicU64 = AtomicU64::new(0);
    let nonce = COUNTER.fetch_add(1, Ordering::Relaxed);
    let file_name = path.file_name().and_then(|n| n.to_str()).unwrap_or("tmp");
    let tmp_path = parent.join(format!(".{file_name}.tmp.{}.{nonce}", std::process::id()));

    {
        let mut file = File::create(&tmp_path)?;
        file.write_all(bytes)?;
        file.sync_all()?;
    }

    if let Err(err) = std::fs::rename(&tmp_path, path) {
        let _ = std::fs::remove_file(&tmp_path);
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
        // Can re-acquire after drop
        let lock2 = PackageLock::acquire(root).expect("lock re-acquire");
        assert!(lock2.lock_path().is_file());
    }

    #[test]
    fn test_atomic_write() {
        let temp = tempfile::tempdir().expect("tempdir");
        let file = temp.path().join("sub/test.txt");
        atomic_write(&file, b"hello world").expect("atomic write");
        assert_eq!(std::fs::read_to_string(&file).expect("read"), "hello world");
    }
}
