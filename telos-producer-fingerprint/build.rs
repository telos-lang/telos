//! Generates compile-time producer fingerprints for each compiler family.

use phalcom_compiler_artifact::digest::ArtifactHasher;
use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

#[path = "src/manifest.rs"]
mod manifest;

use manifest::{ProducerImpact, PRODUCER_INPUTS};

const DOMAIN_PRODUCER: &str = "telos:producer-fingerprint";

struct FamilyConfig {
    name: &'static str,
    crates: Vec<&'static str>,
}

fn derive_families() -> Vec<FamilyConfig> {
    let frontend_crates: Vec<&'static str> = PRODUCER_INPUTS
        .iter()
        .filter(|entry| {
            entry.impact.contains(ProducerImpact::FRONTEND) && entry.impact != ProducerImpact::SHARED
        })
        .map(|entry| entry.name)
        .collect();

    let semantic_crates: Vec<&'static str> = PRODUCER_INPUTS
        .iter()
        .filter(|entry| {
            entry.impact.contains(ProducerImpact::SEMANTIC) && entry.impact != ProducerImpact::SHARED
        })
        .map(|entry| entry.name)
        .collect();

    let lowering_crates: Vec<&'static str> = PRODUCER_INPUTS
        .iter()
        .filter(|entry| {
            entry.impact.contains(ProducerImpact::LOWERING) && entry.impact != ProducerImpact::SHARED
        })
        .map(|entry| entry.name)
        .collect();

    let container_crates: Vec<&'static str> = PRODUCER_INPUTS
        .iter()
        .filter(|entry| {
            entry.impact.contains(ProducerImpact::CONTAINER) && entry.impact != ProducerImpact::SHARED
        })
        .map(|entry| entry.name)
        .collect();

    let shared_crates: Vec<&'static str> = PRODUCER_INPUTS
        .iter()
        .filter(|entry| entry.impact == ProducerImpact::SHARED)
        .map(|entry| entry.name)
        .collect();

    vec![
        FamilyConfig {
            name: "FRONTEND",
            crates: frontend_crates,
        },
        FamilyConfig {
            name: "SEMANTIC",
            crates: semantic_crates,
        },
        FamilyConfig {
            name: "LOWERING",
            crates: lowering_crates,
        },
        FamilyConfig {
            name: "CONTAINER",
            crates: container_crates,
        },
        FamilyConfig {
            name: "SHARED",
            crates: shared_crates,
        },
    ]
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
        let content = fs::read(&cargo_toml).expect("read Cargo.toml");
        files.insert(format!("{crate_name}/Cargo.toml"), content);
    }

    let build_rs = crate_dir.join("build.rs");
    if build_rs.exists() {
        let content = fs::read(&build_rs).expect("read build.rs");
        files.insert(format!("{crate_name}/build.rs"), content);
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
            let rel = path.strip_prefix(root).unwrap().to_string_lossy().replace('\\', "/");
            if !is_excluded(&rel) {
                let content = fs::read(&path).expect("read rs file");
                files.insert(format!("{crate_name}/src/{rel}"), content);
            }
        }
    }
}

fn digest_family(
    workspace_root: &Path,
    crates: &[&str],
    cargo_lock: &[u8],
    rust_toolchain: &[u8],
) -> [u8; 32] {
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

    // Every family also digests Cargo.lock and rust-toolchain.toml
    hasher.write_u64("Cargo.lock".len() as u64);
    hasher.write(b"Cargo.lock");
    hasher.write_u64(cargo_lock.len() as u64);
    hasher.write(cargo_lock);

    hasher.write_u64("rust-toolchain.toml".len() as u64);
    hasher.write(b"rust-toolchain.toml");
    hasher.write_u64(rust_toolchain.len() as u64);
    hasher.write(rust_toolchain);

    hasher.finalize().0
}

fn main() {
    let manifest_dir = PathBuf::from(std::env::var("CARGO_MANIFEST_DIR").unwrap());
    let workspace_root = manifest_dir.parent().unwrap().to_path_buf();

    let cargo_lock_path = workspace_root.join("Cargo.lock");
    let rust_toolchain_path = workspace_root.join("rust-toolchain.toml");

    println!("cargo:rerun-if-changed={}", cargo_lock_path.display());
    println!("cargo:rerun-if-changed={}", rust_toolchain_path.display());
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-changed=src/manifest.rs");

    let cargo_lock = fs::read(&cargo_lock_path).unwrap_or_default();
    let rust_toolchain = fs::read(&rust_toolchain_path).unwrap_or_default();

    let families = derive_families();
    let mut generated = String::new();

    for family in &families {
        for crate_name in &family.crates {
            let crate_dir = workspace_root.join(crate_name);
            println!("cargo:rerun-if-changed={}", crate_dir.display());
        }

        let digest = digest_family(&workspace_root, &family.crates, &cargo_lock, &rust_toolchain);
        generated.push_str(&format!(
            "pub const PRODUCER_{}: [u8; 32] = {:?};\n",
            family.name, digest
        ));
    }

    let out_dir = PathBuf::from(std::env::var("OUT_DIR").unwrap());
    fs::write(out_dir.join("producer_fingerprints.rs"), generated)
        .expect("write producer_fingerprints.rs");
}
