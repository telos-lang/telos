//! Testing framework artifact provenance at the trusted toolchain boundary.
//!
//! A source digest supplied by an artifact is not evidence that the compiler
//! produced that artifact. Authority is attached only to an exact container
//! digest explicitly pinned by the toolchain owner, or issued by the compiler
//! after successfully freezing the canonical local framework source.
//!
//! The optional receipt directory belongs to the selected trusted toolchain,
//! never the dependency or workspace being compiled. Its contents are local
//! trust state, not portable artifact metadata. The directory must be protected
//! by the same host permissions as the toolchain definition and executables.

use std::collections::BTreeSet;
use std::io;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, OnceLock};
use telos_compiler_artifact::digest::ArtifactDigest;
use telos_modules::TestingFrameworkPackage;

pub(crate) fn framework_for_package(package: &str, namespace: &str) -> Option<TestingFrameworkPackage> {
    match (package, namespace) {
        ("testkit", "testkit") => Some(TestingFrameworkPackage::Testkit),
        ("hypothesis", "hypothesis") => Some(TestingFrameworkPackage::Hypothesis),
        _ => None,
    }
}

fn framework_name(kind: TestingFrameworkPackage) -> &'static str {
    match kind {
        TestingFrameworkPackage::Testkit => "testkit",
        TestingFrameworkPackage::Hypothesis => "hypothesis",
    }
}

/// Classify actual source input, never an identity claimed by portable bytes.
pub(crate) fn framework_for_source(
    package: &str,
    namespace: &str,
    source_root: &Path,
) -> Option<TestingFrameworkPackage> {
    let kind = framework_for_package(package, namespace)?;
    let expected = telos_modules::canonical_testing_framework_source_root(kind)?.canonicalize().ok()?;
    (source_root.canonicalize().ok()? == expected).then_some(kind)
}

#[derive(Default)]
pub(crate) struct TestingFrameworkArtifactAuthority {
    exact: Mutex<BTreeSet<(TestingFrameworkPackage, ArtifactDigest)>>,
    receipt_root: OnceLock<PathBuf>,
}

impl TestingFrameworkArtifactAuthority {
    /// Configured only by the caller that selected and trusts the toolchain.
    pub(crate) fn set_receipt_root(&self, root: PathBuf) -> Result<(), &'static str> {
        self.receipt_root.set(root).map_err(|_| "testing framework receipt root already configured")
    }

    pub(crate) fn pin(&self, kind: TestingFrameworkPackage, digest: ArtifactDigest) {
        self.exact.lock().expect("framework authority lock poisoned").insert((kind, digest));
    }

    fn receipt_path(&self, kind: TestingFrameworkPackage, digest: ArtifactDigest) -> Option<PathBuf> {
        Some(self.receipt_root.get()?.join(framework_name(kind)).join(digest.to_string()))
    }

    pub(crate) fn contains(&self, kind: TestingFrameworkPackage, digest: ArtifactDigest) -> bool {
        if self.exact.lock().expect("framework authority lock poisoned").contains(&(kind, digest)) {
            return true;
        }
        // The digest-named file is itself the receipt. Its creation is atomic;
        // it has no artifact-supplied contents to parse or trust.
        self.receipt_path(kind, digest).is_some_and(|path| {
            std::fs::symlink_metadata(path).is_ok_and(|metadata| metadata.file_type().is_file())
        })
    }

    /// Issue a receipt only after the compiler has successfully produced and
    /// validated the complete container. Never call this on imported bytes.
    pub(crate) fn record_compiler_output(&self, kind: TestingFrameworkPackage, digest: ArtifactDigest) -> io::Result<()> {
        if let Some(path) = self.receipt_path(kind, digest) {
            let parent = path.parent().expect("digest receipt has a parent");
            std::fs::create_dir_all(parent)?;
            match std::fs::OpenOptions::new().write(true).create_new(true).open(&path) {
                Ok(_) => {}
                Err(error) if error.kind() == io::ErrorKind::AlreadyExists
                    && std::fs::symlink_metadata(&path).is_ok_and(|metadata| metadata.file_type().is_file()) => {}
                Err(error) => return Err(error),
            }
        }
        self.pin(kind, digest);
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn receipts_are_exact_kind_and_digest_and_survive_a_new_authority_instance() {
        let root = tempfile::tempdir().unwrap();
        let first = TestingFrameworkArtifactAuthority::default();
        let digest = ArtifactDigest::digest(b"canonical compiler output");
        let other = ArtifactDigest::digest(b"other artifact");
        let kind = TestingFrameworkPackage::Testkit;
        first.set_receipt_root(root.path().to_owned()).unwrap();
        assert!(!first.contains(kind, digest));
        first.record_compiler_output(kind, digest).unwrap();

        let second = TestingFrameworkArtifactAuthority::default();
        second.set_receipt_root(root.path().to_owned()).unwrap();
        assert!(second.contains(kind, digest));
        assert!(!second.contains(kind, other));
        assert!(!second.contains(TestingFrameworkPackage::Hypothesis, digest));
        second.pin(TestingFrameworkPackage::Hypothesis, other);
        assert!(second.contains(TestingFrameworkPackage::Hypothesis, other));
        assert!(!first.contains(TestingFrameworkPackage::Hypothesis, other));
    }
}
