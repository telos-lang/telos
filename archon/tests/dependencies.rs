use std::fs;
use std::path::{Path, PathBuf};

fn run_archon_in(dir: &Path, args: &[&str]) -> (u8, String, String) {
    let mut cmd = std::process::Command::new(env!("CARGO_BIN_EXE_archon"));
    cmd.current_dir(dir);
    cmd.args(["--color=never", "--plain"]);
    cmd.args(args);
    let output = cmd.output().expect("run archon");
    let stdout = String::from_utf8_lossy(&output.stdout).to_string();
    let stderr = String::from_utf8_lossy(&output.stderr).to_string();
    (output.status.code().unwrap_or(1) as u8, stdout, stderr)
}

fn create_pkg(dir: &Path, name: &str, is_lib: bool) -> PathBuf {
    let pkg = dir.join(name);
    fs::create_dir_all(&pkg).unwrap();
    let (code, _, _) = run_archon_in(dir, &["new", name, if is_lib { "--lib" } else { "--bin" }, "--no-git"]);
    assert_eq!(code, 0);
    pkg
}

#[test]
fn add_and_remove_local_path_dependency() {
    let temp = tempfile::tempdir().expect("tempdir");
    let root = temp.path();

    let app = create_pkg(root, "app", false);
    let _lib = create_pkg(root, "my_lib", true);

    // 1. Add my_lib to app
    let (code, stdout, stderr) = run_archon_in(&app, &["add", "../my_lib"]);
    assert_eq!(code, 0, "add failed: {stderr}");
    assert!(stdout.contains("Adding my_lib"));

    let manifest = fs::read_to_string(app.join("Archon.toml")).unwrap();
    assert!(manifest.contains("[dependencies]"));
    assert!(manifest.contains("my_lib = { path = \"../my_lib\" }"));

    // 2. Duplicate add is a no-op
    let (code2, stdout2, _) = run_archon_in(&app, &["add", "../my_lib"]);
    assert_eq!(code2, 0);
    assert!(stdout2.contains("is already declared"));

    // 3. Remove my_lib
    let (code3, stdout3, stderr3) = run_archon_in(&app, &["remove", "my_lib"]);
    assert_eq!(code3, 0, "remove failed: {stderr3}");
    assert!(stdout3.contains("Removing my_lib"));

    let manifest_after = fs::read_to_string(app.join("Archon.toml")).unwrap();
    assert!(!manifest_after.contains("my_lib"));
}

#[test]
fn add_dev_dependency() {
    let temp = tempfile::tempdir().expect("tempdir");
    let root = temp.path();

    let app = create_pkg(root, "app", false);
    let _helper = create_pkg(root, "helper", true);

    let (code, _, stderr) = run_archon_in(&app, &["add", "../helper", "--dev"]);
    assert_eq!(code, 0, "add --dev failed: {stderr}");

    let manifest = fs::read_to_string(app.join("Archon.toml")).unwrap();
    assert!(manifest.contains("[dev-dependencies]"));
    assert!(manifest.contains("helper = { path = \"../helper\" }"));

    // Remove using `rm` alias
    let (rm_code, _, _) = run_archon_in(&app, &["rm", "helper", "--dev"]);
    assert_eq!(rm_code, 0);

    let manifest_after = fs::read_to_string(app.join("Archon.toml")).unwrap();
    assert!(!manifest_after.contains("helper"));
}

#[test]
fn add_from_nested_subdirectory() {
    let temp = tempfile::tempdir().expect("tempdir");
    let root = temp.path();

    let app = create_pkg(root, "app", false);
    let _lib = create_pkg(root, "my_lib", true);

    let nested = app.join("src/nested");
    fs::create_dir_all(&nested).unwrap();

    // From app/src/nested/, the relative path to root/my_lib is ../../../my_lib
    let (code, _, stderr) = run_archon_in(&nested, &["add", "../../../my_lib"]);
    assert_eq!(code, 0, "add from nested failed: {stderr}");

    let manifest = fs::read_to_string(app.join("Archon.toml")).unwrap();
    // Normalized path in Archon.toml must be relative to app root: "../my_lib"
    assert!(manifest.contains("my_lib = { path = \"../my_lib\" }"), "{manifest}");
}

#[test]
fn add_rejects_self_dependency() {
    let temp = tempfile::tempdir().expect("tempdir");
    let root = temp.path();
    let app = create_pkg(root, "app", false);

    let (code, _, stderr) = run_archon_in(&app, &["add", "."]);
    assert_eq!(code, 1);
    assert!(stderr.contains("ARCHON-DEP-SELF"), "{stderr}");
}

#[test]
fn add_rejects_dependency_without_library() {
    let temp = tempfile::tempdir().expect("tempdir");
    let root = temp.path();

    let app1 = create_pkg(root, "app1", false);
    let _app2 = create_pkg(root, "app2", false); // bin only, no lib

    let (code, _, stderr) = run_archon_in(&app1, &["add", "../app2"]);
    assert_eq!(code, 1);
    assert!(stderr.contains("ARCHON-DEP-NO-LIBRARY"), "{stderr}");

    // Verify manifest is untouched
    let manifest = fs::read_to_string(app1.join("Archon.toml")).unwrap();
    assert!(!manifest.contains("app2"));
}

#[test]
fn add_rejects_dependency_cycle_and_rolls_back() {
    let temp = tempfile::tempdir().expect("tempdir");
    let root = temp.path();

    let lib_a = create_pkg(root, "lib_a", true);
    let lib_b = create_pkg(root, "lib_b", true);

    // lib_a -> lib_b
    let (code1, _, _) = run_archon_in(&lib_a, &["add", "../lib_b"]);
    assert_eq!(code1, 0);

    let initial_b_manifest = fs::read_to_string(lib_b.join("Archon.toml")).unwrap();

    // lib_b -> lib_a (would cause cycle: lib_b -> lib_a -> lib_b)
    let (code2, _, stderr2) = run_archon_in(&lib_b, &["add", "../lib_a"]);
    assert_eq!(code2, 1);
    assert!(stderr2.contains("ARCHON-DEP-CYCLE"), "{stderr2}");

    // Verify lib_b Archon.toml is byte-for-byte unchanged
    let current_b_manifest = fs::read_to_string(lib_b.join("Archon.toml")).unwrap();
    assert_eq!(initial_b_manifest, current_b_manifest);
}

#[test]
fn remove_suggests_closest_name_on_typo() {
    let temp = tempfile::tempdir().expect("tempdir");
    let root = temp.path();

    let app = create_pkg(root, "app", false);
    let _lib = create_pkg(root, "geometry", true);

    run_archon_in(&app, &["add", "../geometry"]);

    let (code, _, stderr) = run_archon_in(&app, &["remove", "geometyr"]);
    assert_eq!(code, 1);
    assert!(stderr.contains("ARCHON-DEP-NOT-DECLARED"), "{stderr}");
    assert!(stderr.contains("did you mean `geometry`?"), "{stderr}");
}

#[test]
fn remove_identifies_transitive_dependency() {
    let temp = tempfile::tempdir().expect("tempdir");
    let root = temp.path();

    let app = create_pkg(root, "app", false);
    let lib_a = create_pkg(root, "lib_a", true);
    let _lib_b = create_pkg(root, "lib_b", true);

    // lib_a depends on lib_b
    run_archon_in(&lib_a, &["add", "../lib_b"]);
    // app depends on lib_a
    run_archon_in(&app, &["add", "../lib_a"]);

    // Attempting to remove transitive dep lib_b from app
    let (code, _, stderr) = run_archon_in(&app, &["remove", "lib_b"]);
    assert_eq!(code, 1);
    assert!(stderr.contains("ARCHON-DEP-NOT-DIRECT"), "{stderr}");
    assert!(stderr.contains("transitive dependency"), "{stderr}");
}
