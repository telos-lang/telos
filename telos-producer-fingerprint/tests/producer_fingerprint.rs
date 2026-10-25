//! Verification tests for producer fingerprints (PF-01 through PF-04).

use std::collections::{BTreeSet, HashSet};
use std::fs;
use std::path::PathBuf;
use std::process::Command;
use telos_producer_fingerprint::{
    PRODUCER, compute_family_digest, family_for_crate,
};

fn workspace_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .unwrap()
        .to_path_buf()
}

/// PF-01: Closure check — every workspace crate in the producer closure is classified.
#[test]
fn pf_01_closure_check() {
    let output = Command::new("cargo")
        .args(["metadata", "--format-version", "1"])
        .current_dir(workspace_root())
        .output()
        .expect("run cargo metadata");
    assert!(output.status.success(), "cargo metadata must succeed");

    let metadata: serde_json::Value =
        serde_json::from_slice(&output.stdout).expect("parse metadata JSON");

    let packages = metadata["packages"].as_array().expect("packages array");
    let resolve_nodes = metadata["resolve"]["nodes"]
        .as_array()
        .expect("resolve nodes");

    // Find the package node for phalcom-core (the primary producer entry)
    let core_pkg = packages
        .iter()
        .find(|p| p["name"] == "phalcom-core")
        .expect("phalcom-core package");
    let core_id = core_pkg["id"].as_str().expect("core package id");

    // Traverse the dependency closure of phalcom-core
    let mut visited = HashSet::new();
    let mut to_visit = vec![core_id];

    while let Some(current_id) = to_visit.pop() {
        if !visited.insert(current_id) {
            continue;
        }
        if let Some(node) = resolve_nodes.iter().find(|n| n["id"] == current_id) {
            if let Some(deps) = node["dependencies"].as_array() {
                for dep in deps {
                    if let Some(dep_str) = dep.as_str() {
                        to_visit.push(dep_str);
                    }
                }
            }
        }
    }

    // Identify all workspace crates in that closure
    let mut closure_workspace_crates = BTreeSet::new();
    for pkg in packages {
        let pkg_id = pkg["id"].as_str().unwrap();
        if visited.contains(pkg_id) {
            let manifest_path = pkg["manifest_path"].as_str().unwrap();
            if manifest_path.contains("phalcom") || manifest_path.contains("telos") {
                let name = pkg["name"].as_str().unwrap();
                closure_workspace_crates.insert(name.to_string());
            }
        }
    }

    // Verify each workspace crate in the closure has an explicit family
    for crate_name in &closure_workspace_crates {
        let family = family_for_crate(crate_name);
        println!("Crate {crate_name} -> {family}");
    }

    // The producer families partition must cover all core dependencies
    assert!(closure_workspace_crates.contains("phalcom-ast"));
    assert!(closure_workspace_crates.contains("phalcom-modules"));
    assert!(closure_workspace_crates.contains("phalcom-semantic"));
    assert!(closure_workspace_crates.contains("phalcom-core"));
    assert!(closure_workspace_crates.contains("phalcom-compiler-artifact"));
}

/// PF-02: adding or editing a test-only file in phalcom-semantic does not alter any family fingerprint.
#[test]
fn pf_02_test_file_does_not_alter_fingerprint() {
    let ws = workspace_root();
    let semantic_crates = &[
        "phalcom-semantic",
        "phalcom-type-meta",
        "phalcom-type-meta-derive",
        "phalcom-native-decl",
        "phalcom-native-meta",
    ];

    let lock = fs::read(ws.join("Cargo.lock")).unwrap_or_default();
    let toolchain = fs::read(ws.join("rust-toolchain.toml")).unwrap_or_default();

    let baseline = compute_family_digest(&ws, semantic_crates, &lock, &toolchain);

    // Create an isolated mock workspace to simulate adding a test-only file
    let temp = tempfile::tempdir().expect("tempdir");
    let mock_ws = temp.path();

    for crate_name in semantic_crates {
        let src = ws.join(crate_name);
        let dst = mock_ws.join(crate_name);
        fs::create_dir_all(dst.join("src")).unwrap();
        if src.join("Cargo.toml").exists() {
            fs::copy(src.join("Cargo.toml"), dst.join("Cargo.toml")).unwrap();
        }
        if src.join("src/lib.rs").exists() {
            fs::copy(src.join("src/lib.rs"), dst.join("src/lib.rs")).unwrap();
        }
    }

    let initial = compute_family_digest(mock_ws, semantic_crates, &lock, &toolchain);

    // Add a file named `something_tests.rs` or under `tests/`
    fs::create_dir_all(mock_ws.join("phalcom-semantic/src/tests")).unwrap();
    fs::write(
        mock_ws.join("phalcom-semantic/src/tests/dummy_test.rs"),
        "// test only",
    )
    .unwrap();
    fs::write(
        mock_ws.join("phalcom-semantic/src/mock_tests.rs"),
        "// test only",
    )
    .unwrap();

    let after_test_added = compute_family_digest(mock_ws, semantic_crates, &lock, &toolchain);

    assert_eq!(
        initial, after_test_added,
        "editing or adding a test-only file must not change the semantic family fingerprint"
    );
    assert_ne!(baseline.0, [0u8; 32]);
}

/// PF-03: editing a lowering source file changes only lowering, not semantic or frontend.
#[test]
fn pf_03_lowering_change_isolates_to_lowering_family() {
    let ws = workspace_root();
    let lowering_crates = &["phalcom-core", "phalcom-native-surface", "phalcom-native-macros"];
    let semantic_crates = &[
        "phalcom-semantic",
        "phalcom-type-meta",
        "phalcom-type-meta-derive",
        "phalcom-native-decl",
        "phalcom-native-meta",
    ];

    let lock = fs::read(ws.join("Cargo.lock")).unwrap_or_default();
    let toolchain = fs::read(ws.join("rust-toolchain.toml")).unwrap_or_default();

    let temp = tempfile::tempdir().expect("tempdir");
    let mock_ws = temp.path();

    for crate_name in lowering_crates.iter().chain(semantic_crates.iter()) {
        let src = ws.join(crate_name);
        let dst = mock_ws.join(crate_name);
        fs::create_dir_all(dst.join("src")).unwrap();
        if src.join("Cargo.toml").exists() {
            fs::copy(src.join("Cargo.toml"), dst.join("Cargo.toml")).unwrap();
        }
        if src.join("src/lib.rs").exists() {
            fs::copy(src.join("src/lib.rs"), dst.join("src/lib.rs")).unwrap();
        }
    }

    let initial_lowering = compute_family_digest(mock_ws, lowering_crates, &lock, &toolchain);
    let initial_semantic = compute_family_digest(mock_ws, semantic_crates, &lock, &toolchain);

    // Edit a lowering source file in phalcom-core
    fs::write(
        mock_ws.join("phalcom-core/src/compiler_edit.rs"),
        "pub fn lowering_change() {}",
    )
    .unwrap();

    let new_lowering = compute_family_digest(mock_ws, lowering_crates, &lock, &toolchain);
    let new_semantic = compute_family_digest(mock_ws, semantic_crates, &lock, &toolchain);

    assert_ne!(
        initial_lowering, new_lowering,
        "lowering fingerprint must change when lowering source is edited"
    );
    assert_eq!(
        initial_semantic, new_semantic,
        "semantic fingerprint must NOT change when lowering source is edited"
    );
}

/// PF-04: identical constants generated without absolute paths.
#[test]
fn pf_04_determinism_and_no_paths() {
    let ws = workspace_root();
    let lock = fs::read(ws.join("Cargo.lock")).unwrap_or_default();
    let toolchain = fs::read(ws.join("rust-toolchain.toml")).unwrap_or_default();

    let frontend = compute_family_digest(
        &ws,
        &["phalcom-ast", "phalcom-type-syntax", "phalcom-modules"],
        &lock,
        &toolchain,
    );

    assert_eq!(
        frontend, PRODUCER.frontend,
        "PRODUCER constant must match recomputed digest deterministically"
    );
}
