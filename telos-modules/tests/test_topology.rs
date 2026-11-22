use std::fs;

use telos_modules::{Manifest, TestTargetProvenance, World};
use tempfile::tempdir;

fn manifest(extra: &str) -> Manifest {
    Manifest::parse(&format!(
        "[package]\nname = \"demo\"\nnamespace = \"demo\"\nversion = \"1.0.0\"\n[lib]\n{extra}"
    ))
    .expect("manifest")
}

#[test]
fn derives_default_tests_world_and_discovers_file_and_directory_roots() {
    let root = tempdir().expect("tempdir");
    fs::create_dir_all(root.path().join("tests/group")).expect("group");
    fs::write(root.path().join("tests/file.telos"), "").expect("file root");
    fs::write(root.path().join("tests/group/.telos"), "").expect("directory root");
    fs::write(root.path().join("tests/group/helper.telos"), "").expect("helper");

    let topology = manifest("").test_topology(root.path()).expect("topology");
    let world = topology.tests_world.expect("effective tests world");
    assert_eq!(world.namespace.as_str(), "demo_tests");
    assert_eq!(world.path, std::path::PathBuf::from("tests"));
    assert_eq!(topology.integration_targets.len(), 2);
    assert_eq!(topology.integration_targets[0].target.name, "file");
    assert_eq!(topology.integration_targets[1].target.name, "group");
    assert!(
        topology
            .integration_targets
            .iter()
            .all(|target| target.provenance == TestTargetProvenance::Inferred)
    );
}

#[test]
fn source_fixture_tree_is_not_an_inferred_runtime_target() {
    let root = tempdir().expect("tempdir");
    fs::create_dir_all(root.path().join("tests/source/example")).expect("source");
    fs::write(root.path().join("tests/source/example/fixture.toml"), "").expect("fixture");

    let topology = manifest("").test_topology(root.path()).expect("topology");
    assert!(topology.integration_targets.is_empty());
}

#[test]
fn autotests_false_keeps_explicit_targets_but_suppresses_inference() {
    let root = tempdir().expect("tempdir");
    fs::create_dir_all(root.path().join("tests")).expect("tests");
    fs::write(root.path().join("tests/inferred.telos"), "").expect("inferred");
    let manifest = Manifest::parse(
        "[package]\nname = \"demo\"\nnamespace = \"demo\"\nversion = \"1.0.0\"\nautotests = false\n[lib]\n[tests]\nnamespace = \"demo_tests\"\n[[test]]\nname = \"explicit\"\nentry = \"demo_tests.explicit\"\n",
    )
    .expect("manifest");

    let topology = manifest.test_topology(root.path()).expect("topology");
    assert_eq!(topology.integration_targets.len(), 1);
    assert_eq!(topology.integration_targets[0].target.name, "explicit");
    assert_eq!(topology.integration_targets[0].provenance, TestTargetProvenance::Explicit);
}

#[test]
fn explicit_and_inferred_targets_with_same_identity_are_rejected() {
    let root = tempdir().expect("tempdir");
    fs::create_dir_all(root.path().join("tests")).expect("tests");
    fs::write(root.path().join("tests/foo.telos"), "").expect("foo");
    let manifest = Manifest::parse(
        "[package]\nname = \"demo\"\nnamespace = \"demo\"\nversion = \"1.0.0\"\n[lib]\n[tests]\nnamespace = \"demo_tests\"\n[[test]]\nname = \"foo\"\nentry = \"demo_tests.foo\"\n",
    )
    .expect("manifest");

    let error = manifest.test_topology(root.path()).expect_err("collision");
    assert!(error.to_string().contains("foo"));
}

#[test]
fn effective_tests_world_is_used_by_world_view() {
    let manifest = manifest("");
    let view = manifest
        .world_view(World::Development(telos_modules::DevelopmentKind::Tests))
        .expect("tests view");
    assert_eq!(view.namespace.as_str(), "demo_tests");
    assert_eq!(view.source, std::path::PathBuf::from("tests"));
}
