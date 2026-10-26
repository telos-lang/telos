//! Compile-time and runtime producer fingerprints identifying compiler implementation stages.

pub mod manifest;
pub use manifest::{ProducerCrateEntry, ProducerImpact, PRODUCER_INPUTS};

use phalcom_compiler_artifact::digest::{ArtifactDigest, ArtifactHasher};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

include!(concat!(env!("OUT_DIR"), "/producer_fingerprints.rs"));

/// The domain separator used for hashing producer implementation files.
pub const DOMAIN_PRODUCER: &str = "telos:producer-fingerprint";

/// The compiler implementation producer family partition.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash, Serialize, Deserialize)]
pub enum ProducerFamily {
    /// Front-end syntax, AST, and module resolution. Changes invalidate all products.
    Frontend,
    /// Semantic analysis, type checking, native metadata. Invalidate semantic products and below.
    Semantic,
    /// Bytecode lowering and VM emission. Reuses semantic products; invalidates executable products.
    Lowering,
    /// Artifact container encoding. Reuses all products; re-encodes artifact container.
    Container,
    /// Shared runtime/diagnostics fingerprint. Invalidates all products.
    Shared,
}

impl std::fmt::Display for ProducerFamily {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Frontend => write!(f, "frontend"),
            Self::Semantic => write!(f, "semantic"),
            Self::Lowering => write!(f, "lowering"),
            Self::Container => write!(f, "container"),
            Self::Shared => write!(f, "shared"),
        }
    }
}

/// The set of fingerprints for all producer families in the running compiler.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash, Serialize, Deserialize)]
pub struct ProducerFingerprints {
    /// Front-end fingerprint.
    pub frontend: ArtifactDigest,
    /// Semantic analysis fingerprint.
    pub semantic: ArtifactDigest,
    /// Lowering and bytecode generation fingerprint.
    pub lowering: ArtifactDigest,
    /// Container encoding fingerprint.
    pub container: ArtifactDigest,
    /// Shared runtime/diagnostics fingerprint.
    pub shared: ArtifactDigest,
}

impl ProducerFingerprints {
    /// Returns the fingerprint for the given family.
    pub fn for_family(&self, family: ProducerFamily) -> ArtifactDigest {
        match family {
            ProducerFamily::Frontend => self.frontend,
            ProducerFamily::Semantic => self.semantic,
            ProducerFamily::Lowering => self.lowering,
            ProducerFamily::Container => self.container,
            ProducerFamily::Shared => self.shared,
        }
    }
}

/// The current running compiler's producer fingerprints.
pub const PRODUCER: ProducerFingerprints = ProducerFingerprints {
    frontend: ArtifactDigest(PRODUCER_FRONTEND),
    semantic: ArtifactDigest(PRODUCER_SEMANTIC),
    lowering: ArtifactDigest(PRODUCER_LOWERING),
    container: ArtifactDigest(PRODUCER_CONTAINER),
    shared: ArtifactDigest(PRODUCER_SHARED),
};

/// Error returned when a crate is not classified in the producer manifest.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct UnclassifiedCrateError {
    pub crate_name: String,
}

impl std::fmt::Display for UnclassifiedCrateError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "crate '{}' is not classified in compiler PRODUCER_INPUTS manifest",
            self.crate_name
        )
    }
}

impl std::error::Error for UnclassifiedCrateError {}

/// Returns the assigned producer impact flags for a workspace crate name.
pub fn impact_for_crate(crate_name: &str) -> Result<ProducerImpact, UnclassifiedCrateError> {
    for entry in PRODUCER_INPUTS {
        if entry.name == crate_name {
            return Ok(entry.impact);
        }
    }
    Err(UnclassifiedCrateError {
        crate_name: crate_name.to_string(),
    })
}

/// Returns the primary assigned producer family for a known workspace crate name.
pub fn family_for_crate(crate_name: &str) -> Result<ProducerFamily, UnclassifiedCrateError> {
    let impact = impact_for_crate(crate_name)?;
    if impact == ProducerImpact::SHARED {
        Ok(ProducerFamily::Shared)
    } else if impact.contains(ProducerImpact::FRONTEND) {
        Ok(ProducerFamily::Frontend)
    } else if impact.contains(ProducerImpact::SEMANTIC) {
        Ok(ProducerFamily::Semantic)
    } else if impact.contains(ProducerImpact::LOWERING) {
        Ok(ProducerFamily::Lowering)
    } else if impact.contains(ProducerImpact::CONTAINER) {
        Ok(ProducerFamily::Container)
    } else {
        Ok(ProducerFamily::Shared)
    }
}

/// Returns the crates assigned to a given producer family.
pub fn family_crates(family: ProducerFamily) -> Vec<&'static str> {
    match family {
        ProducerFamily::Frontend => PRODUCER_INPUTS
            .iter()
            .filter(|e| {
                e.impact.contains(ProducerImpact::FRONTEND) && e.impact != ProducerImpact::SHARED
            })
            .map(|e| e.name)
            .collect(),
        ProducerFamily::Semantic => PRODUCER_INPUTS
            .iter()
            .filter(|e| {
                e.impact.contains(ProducerImpact::SEMANTIC) && e.impact != ProducerImpact::SHARED
            })
            .map(|e| e.name)
            .collect(),
        ProducerFamily::Lowering => PRODUCER_INPUTS
            .iter()
            .filter(|e| {
                e.impact.contains(ProducerImpact::LOWERING) && e.impact != ProducerImpact::SHARED
            })
            .map(|e| e.name)
            .collect(),
        ProducerFamily::Container => PRODUCER_INPUTS
            .iter()
            .filter(|e| {
                e.impact.contains(ProducerImpact::CONTAINER) && e.impact != ProducerImpact::SHARED
            })
            .map(|e| e.name)
            .collect(),
        ProducerFamily::Shared => PRODUCER_INPUTS
            .iter()
            .filter(|e| e.impact == ProducerImpact::SHARED)
            .map(|e| e.name)
            .collect(),
    }
}

/// Computes the producer fingerprint for a set of crates rooted at `workspace_root`.
pub fn compute_family_digest(
    workspace_root: &Path,
    crates: &[&str],
    cargo_lock: &[u8],
    rust_toolchain: &[u8],
) -> ArtifactDigest {
    let mut files = BTreeMap::new();
    for crate_name in crates {
        let crate_dir = workspace_root.join(crate_name);
        collect_crate_files(&crate_dir, crate_name, &mut files);
    }

    let mut hasher = ArtifactHasher::new_domain(DOMAIN_PRODUCER);
    for (rel_path, content) in &files {
        hasher.write_u64(rel_path.len() as u64);
        hasher.write(rel_path.as_bytes());
        hasher.write_u64(content.len() as u64);
        hasher.write(content);
    }

    hasher.write_u64("Cargo.lock".len() as u64);
    hasher.write(b"Cargo.lock");
    hasher.write_u64(cargo_lock.len() as u64);
    hasher.write(cargo_lock);

    hasher.write_u64("rust-toolchain.toml".len() as u64);
    hasher.write(b"rust-toolchain.toml");
    hasher.write_u64(rust_toolchain.len() as u64);
    hasher.write(rust_toolchain);

    hasher.finalize()
}

fn is_excluded(rel_path: &str) -> bool {
    let components: Vec<&str> = rel_path.split('/').collect();
    if components.contains(&"tests") || components.contains(&"benches") {
        return true;
    }
    if let Some(file_name) = components.last() {
        if *file_name == "tests.rs" || file_name.ends_with("_tests.rs") {
            return true;
        }
    }
    false
}

fn collect_crate_files(crate_dir: &Path, crate_name: &str, files: &mut BTreeMap<String, Vec<u8>>) {
    let cargo_toml = crate_dir.join("Cargo.toml");
    if cargo_toml.exists() {
        if let Ok(content) = fs::read(&cargo_toml) {
            files.insert(format!("{crate_name}/Cargo.toml"), content);
        }
    }

    let build_rs = crate_dir.join("build.rs");
    if build_rs.exists() {
        if let Ok(content) = fs::read(&build_rs) {
            files.insert(format!("{crate_name}/build.rs"), content);
        }
    }

    let src_dir = crate_dir.join("src");
    if src_dir.exists() {
        walk_src(&src_dir, &src_dir, crate_name, files);
    }
}

fn walk_src(root: &Path, current: &Path, crate_name: &str, files: &mut BTreeMap<String, Vec<u8>>) {
    let Ok(entries) = fs::read_dir(current) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            let dir_name = path.file_name().unwrap_or_default().to_string_lossy();
            if dir_name == "tests" || dir_name == "benches" {
                continue;
            }
            walk_src(root, &path, crate_name, files);
        } else if path.extension().and_then(|ext| ext.to_str()) == Some("rs") {
            let rel = path
                .strip_prefix(root)
                .unwrap_or(&path)
                .to_string_lossy()
                .replace('\\', "/");
            if !is_excluded(&rel) {
                if let Ok(content) = fs::read(&path) {
                    files.insert(format!("{crate_name}/src/{rel}"), content);
                }
            }
        }
    }
}
