//! Verification tests for producer fingerprints (PROD-01 through PROD-08).

use std::collections::{BTreeSet, HashSet};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use telos_producer_fingerprint::{
    PRODUCER, ProducerFamily, ProducerImpact, UnclassifiedCrateError, compute_family_digest, family_crates, family_for_crate, impact_for_crate,
};

fn workspace_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).parent().unwrap().to_path_buf()
}

fn copy_crate_for_mock(ws: &Path, dst_root: &Path, crate_name: &str) {
    let src = ws.join(crate_name);
    let dst = dst_root.join(crate_name);
    fs::create_dir_all(dst.join("src")).unwrap();
    if src.join("Cargo.toml").exists() {
        fs::copy(src.join("Cargo.toml"), dst.join("Cargo.toml")).unwrap();
    }
    if src.join("src/lib.rs").exists() {
        fs::copy(src.join("src/lib.rs"), dst.join("src/lib.rs")).unwrap();
    } else if src.join("src/main.rs").exists() {
        fs::copy(src.join("src/main.rs"), dst.join("src/main.rs")).unwrap();
    }
}

/// PROD-01: Every production compiler workspace dependency is explicitly classified.
#[test]
fn prod_01_every_production_dependency_classified() {
    let output = Command::new("cargo")
        .args(["metadata", "--format-version", "1"])
        .current_dir(workspace_root())
        .output()
        .expect("run cargo metadata");
    assert!(output.status.success(), "cargo metadata must succeed");

    let metadata: serde_json::Value = serde_json::from_slice(&output.stdout).expect("parse metadata JSON");

    let packages = metadata["packages"].as_array().expect("packages array");
    let resolve_nodes = metadata["resolve"]["nodes"].as_array().expect("resolve nodes");

    // Find the package node for telos-core (the primary producer entry)
    let core_pkg = packages.iter().find(|p| p["name"] == "telos-core").expect("telos-core package");
    let core_id = core_pkg["id"].as_str().expect("core package id");

    // Traverse the normal (non-dev) dependency closure of telos-core
    let mut visited = HashSet::new();
    let mut to_visit = vec![core_id];

    while let Some(current_id) = to_visit.pop() {
        if !visited.insert(current_id) {
            continue;
        }
        if let Some(node) = resolve_nodes.iter().find(|n| n["id"] == current_id) {
            // In cargo metadata, deps contains dependency kind info
            if let Some(deps) = node["deps"].as_array() {
                for dep in deps {
                    let is_normal_dep = dep["dep_kinds"].as_array().is_none_or(|kinds| kinds.iter().any(|k| k["kind"].is_null()));
                    if is_normal_dep {
                        if let Some(pkg_id) = dep["pkg"].as_str() {
                            to_visit.push(pkg_id);
                        }
                    }
                }
            } else if let Some(deps) = node["dependencies"].as_array() {
                for dep in deps {
                    if let Some(dep_str) = dep.as_str() {
                        to_visit.push(dep_str);
                    }
                }
            }
        }
    }

    // Identify all workspace crates in that production closure
    let mut closure_workspace_crates = BTreeSet::new();
    for pkg in packages {
        let pkg_id = pkg["id"].as_str().unwrap();
        if visited.contains(pkg_id) {
            let manifest_path = pkg["manifest_path"].as_str().unwrap();
            if manifest_path.contains("telos") || manifest_path.contains("telos") {
                let name = pkg["name"].as_str().unwrap();
                closure_workspace_crates.insert(name.to_string());
            }
        }
    }

    // Verify each workspace crate in the closure has an explicit classification
    for crate_name in &closure_workspace_crates {
        let impact = impact_for_crate(crate_name).unwrap_or_else(|_| {
            panic!("production crate '{crate_name}' must be classified in PRODUCER_INPUTS");
        });
        let family = family_for_crate(crate_name).unwrap_or_else(|_| {
            panic!("production crate '{crate_name}' must have a valid primary family");
        });
        assert_ne!(impact, ProducerImpact::NONE);
        println!("Crate {crate_name} -> family {family}, impact {:?}", impact);
    }

    // The producer families partition must cover all core dependencies
    assert!(closure_workspace_crates.contains("telos-ast"));
    assert!(closure_workspace_crates.contains("telos-modules"));
    assert!(closure_workspace_crates.contains("telos-semantic"));
    assert!(closure_workspace_crates.contains("telos-core"));
    assert!(closure_workspace_crates.contains("telos-compiler-artifact"));
    assert!(closure_workspace_crates.contains("telos-doc"));
    assert!(closure_workspace_crates.contains("telos-native-surface"));
}

/// PROD-02: `telos-doc` source edit changes semantic producer identity.
#[test]
fn prod_02_telos_doc_source_edit_changes_semantic_identity() {
    let ws = workspace_root();
    let semantic_crates = family_crates(ProducerFamily::Semantic);
    assert!(semantic_crates.contains(&"telos-doc"), "telos-doc must belong to Semantic family");

    let lock = fs::read(ws.join("Cargo.lock")).unwrap_or_default();
    let toolchain = fs::read(ws.join("rust-toolchain.toml")).unwrap_or_default();

    let temp = tempfile::tempdir().expect("tempdir");
    let mock_ws = temp.path();

    for &crate_name in &semantic_crates {
        copy_crate_for_mock(&ws, mock_ws, crate_name);
    }

    let initial = compute_family_digest(mock_ws, &semantic_crates, &lock, &toolchain);

    // Edit a source file in telos-doc
    fs::write(mock_ws.join("telos-doc/src/doc_change.rs"), "pub fn new_doc_fn() {}").unwrap();

    let after_edit = compute_family_digest(mock_ws, &semantic_crates, &lock, &toolchain);

    assert_ne!(initial, after_edit, "editing telos-doc source must change semantic producer identity");
}

/// The actual generic binder default lives in a nested production source file.
#[test]
fn labeled_capture_default_cutover_changes_semantic_producer_identity() {
    let ws = workspace_root();
    let crates = family_crates(ProducerFamily::Semantic);
    assert!(crates.contains(&"telos-semantic"));

    let temp = tempfile::tempdir().expect("tempdir");
    let mock_ws = temp.path();
    let relative = "telos-semantic/src/types/parameter.rs";
    let current = fs::read_to_string(ws.join(relative)).expect("read binder implementation");
    let new_default = "Self::LabeledPack => KindId::LABELED_TYPE_PACK,";
    let old_default = "Self::LabeledPack => KindId::RECORD_ROW,";
    assert_eq!(current.matches(new_default).count(), 1);
    let previous = current.replacen(new_default, old_default, 1);

    let path = mock_ws.join(relative);
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(&path, &previous).unwrap();
    let before = compute_family_digest(mock_ws, &crates, b"", b"");
    fs::write(&path, &current).unwrap();
    let after = compute_family_digest(mock_ws, &crates, b"", b"");
    assert_ne!(before, after, "the labeled capture default changes semantic producer identity");

    fs::write(&path, &previous).unwrap();
    assert_eq!(before, compute_family_digest(mock_ws, &crates, b"", b""));
}

/// PROD-03: `telos-native-surface` source edit changes semantic and lowering identity.
#[test]
fn prod_03_native_surface_edit_changes_semantic_and_lowering() {
    let ws = workspace_root();
    let semantic_crates = family_crates(ProducerFamily::Semantic);
    let lowering_crates = family_crates(ProducerFamily::Lowering);

    assert!(
        semantic_crates.contains(&"telos-native-surface"),
        "telos-native-surface must be in Semantic family"
    );
    assert!(
        lowering_crates.contains(&"telos-native-surface"),
        "telos-native-surface must be in Lowering family"
    );

    let lock = fs::read(ws.join("Cargo.lock")).unwrap_or_default();
    let toolchain = fs::read(ws.join("rust-toolchain.toml")).unwrap_or_default();

    let temp = tempfile::tempdir().expect("tempdir");
    let mock_ws = temp.path();

    let all_crates: BTreeSet<&str> = semantic_crates.iter().chain(lowering_crates.iter()).copied().collect();

    for &crate_name in &all_crates {
        copy_crate_for_mock(&ws, mock_ws, crate_name);
    }

    let initial_semantic = compute_family_digest(mock_ws, &semantic_crates, &lock, &toolchain);
    let initial_lowering = compute_family_digest(mock_ws, &lowering_crates, &lock, &toolchain);

    // Edit a source file in telos-native-surface
    fs::write(mock_ws.join("telos-native-surface/src/surface_change.rs"), "pub fn surface_change() {}").unwrap();

    let new_semantic = compute_family_digest(mock_ws, &semantic_crates, &lock, &toolchain);
    let new_lowering = compute_family_digest(mock_ws, &lowering_crates, &lock, &toolchain);

    assert_ne!(
        initial_semantic, new_semantic,
        "telos-native-surface edit must change semantic producer identity"
    );
    assert_ne!(
        initial_lowering, new_lowering,
        "telos-native-surface edit must change lowering producer identity"
    );
}

/// PROD-04: Lowering-only edit does not change semantic identity.
#[test]
fn prod_04_lowering_only_edit_preserves_semantic_identity() {
    let ws = workspace_root();
    let semantic_crates = family_crates(ProducerFamily::Semantic);
    let lowering_crates = family_crates(ProducerFamily::Lowering);

    let lock = fs::read(ws.join("Cargo.lock")).unwrap_or_default();
    let toolchain = fs::read(ws.join("rust-toolchain.toml")).unwrap_or_default();

    let temp = tempfile::tempdir().expect("tempdir");
    let mock_ws = temp.path();

    let all_crates: BTreeSet<&str> = semantic_crates.iter().chain(lowering_crates.iter()).copied().collect();

    for &crate_name in &all_crates {
        copy_crate_for_mock(&ws, mock_ws, crate_name);
    }

    let initial_semantic = compute_family_digest(mock_ws, &semantic_crates, &lock, &toolchain);
    let initial_lowering = compute_family_digest(mock_ws, &lowering_crates, &lock, &toolchain);

    // Edit a lowering-only source file in telos-core
    fs::write(mock_ws.join("telos-core/src/lowering_edit.rs"), "pub fn lowering_change() {}").unwrap();

    let new_semantic = compute_family_digest(mock_ws, &semantic_crates, &lock, &toolchain);
    let new_lowering = compute_family_digest(mock_ws, &lowering_crates, &lock, &toolchain);

    assert_ne!(initial_lowering, new_lowering, "lowering fingerprint must change when telos-core is edited");
    assert_eq!(
        initial_semantic, new_semantic,
        "semantic fingerprint must NOT change when lowering-only crate is edited"
    );
}

/// PROD-05: Container-only edit does not change semantic or lowering identity.
#[test]
fn prod_05_container_only_edit_preserves_semantic_and_lowering() {
    let ws = workspace_root();
    let semantic_crates = family_crates(ProducerFamily::Semantic);
    let lowering_crates = family_crates(ProducerFamily::Lowering);
    let container_crates = family_crates(ProducerFamily::Container);

    let lock = fs::read(ws.join("Cargo.lock")).unwrap_or_default();
    let toolchain = fs::read(ws.join("rust-toolchain.toml")).unwrap_or_default();

    let temp = tempfile::tempdir().expect("tempdir");
    let mock_ws = temp.path();

    let all_crates: BTreeSet<&str> = semantic_crates
        .iter()
        .chain(lowering_crates.iter())
        .chain(container_crates.iter())
        .copied()
        .collect();

    for &crate_name in &all_crates {
        copy_crate_for_mock(&ws, mock_ws, crate_name);
    }

    let initial_semantic = compute_family_digest(mock_ws, &semantic_crates, &lock, &toolchain);
    let initial_lowering = compute_family_digest(mock_ws, &lowering_crates, &lock, &toolchain);
    let initial_container = compute_family_digest(mock_ws, &container_crates, &lock, &toolchain);

    // Edit a container-only source file in telos-compiler-artifact
    fs::write(mock_ws.join("telos-compiler-artifact/src/container_edit.rs"), "pub fn container_change() {}").unwrap();

    let new_semantic = compute_family_digest(mock_ws, &semantic_crates, &lock, &toolchain);
    let new_lowering = compute_family_digest(mock_ws, &lowering_crates, &lock, &toolchain);
    let new_container = compute_family_digest(mock_ws, &container_crates, &lock, &toolchain);

    assert_ne!(
        initial_container, new_container,
        "container fingerprint must change when container crate is edited"
    );
    assert_eq!(
        initial_semantic, new_semantic,
        "semantic fingerprint must NOT change when container-only crate is edited"
    );
    assert_eq!(
        initial_lowering, new_lowering,
        "lowering fingerprint must NOT change when container-only crate is edited"
    );
}

/// PROD-06: Adding an unclassified compiler dependency fails the classification test.
#[test]
fn prod_06_unclassified_dependency_fails() {
    let unclassified = "unclassified-hypothetical-crate";
    let impact_result = impact_for_crate(unclassified);
    assert_eq!(
        impact_result,
        Err(UnclassifiedCrateError {
            crate_name: unclassified.to_string(),
        })
    );

    let family_result = family_for_crate(unclassified);
    assert_eq!(
        family_result,
        Err(UnclassifiedCrateError {
            crate_name: unclassified.to_string(),
        })
    );
}

/// PROD-07: Identical source tree gives identical producer identities.
#[test]
fn prod_07_identical_source_identical_fingerprints() {
    let ws = workspace_root();
    let lock = fs::read(ws.join("Cargo.lock")).unwrap_or_default();
    let toolchain = fs::read(ws.join("rust-toolchain.toml")).unwrap_or_default();

    let frontend = compute_family_digest(&ws, &family_crates(ProducerFamily::Frontend), &lock, &toolchain);
    assert_eq!(
        frontend, PRODUCER.frontend,
        "frontend PRODUCER constant must deterministically match computed digest"
    );

    let semantic = compute_family_digest(&ws, &family_crates(ProducerFamily::Semantic), &lock, &toolchain);
    assert_eq!(
        semantic, PRODUCER.semantic,
        "semantic PRODUCER constant must deterministically match computed digest"
    );

    let lowering = compute_family_digest(&ws, &family_crates(ProducerFamily::Lowering), &lock, &toolchain);
    assert_eq!(
        lowering, PRODUCER.lowering,
        "lowering PRODUCER constant must deterministically match computed digest"
    );

    let container = compute_family_digest(&ws, &family_crates(ProducerFamily::Container), &lock, &toolchain);
    assert_eq!(
        container, PRODUCER.container,
        "container PRODUCER constant must deterministically match computed digest"
    );

    let shared = compute_family_digest(&ws, &family_crates(ProducerFamily::Shared), &lock, &toolchain);
    assert_eq!(shared, PRODUCER.shared, "shared PRODUCER constant must deterministically match computed digest");
}

/// PROD-08: Absolute checkout path does not affect identity.
#[test]
fn prod_08_absolute_path_invariance() {
    let ws = workspace_root();
    let lock = fs::read(ws.join("Cargo.lock")).unwrap_or_default();
    let toolchain = fs::read(ws.join("rust-toolchain.toml")).unwrap_or_default();
    let frontend_crates = family_crates(ProducerFamily::Frontend);

    let temp_a = tempfile::tempdir().expect("tempdir A");
    let temp_b = tempfile::tempdir().expect("tempdir B");

    for &crate_name in &frontend_crates {
        copy_crate_for_mock(&ws, temp_a.path(), crate_name);
        copy_crate_for_mock(&ws, temp_b.path(), crate_name);
    }

    let digest_a = compute_family_digest(temp_a.path(), &frontend_crates, &lock, &toolchain);
    let digest_b = compute_family_digest(temp_b.path(), &frontend_crates, &lock, &toolchain);

    assert_eq!(digest_a, digest_b, "digests computed at different absolute directory paths must be identical");
}
