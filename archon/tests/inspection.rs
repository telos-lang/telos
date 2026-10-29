use std::fs;
use std::path::{Path, PathBuf};

fn run_archon(dir: &Path, args: &[&str]) -> (u8, String, String) {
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
    let (code, _, _) = run_archon(dir, &["new", name, if is_lib { "--lib" } else { "--bin" }, "--no-git"]);
    assert_eq!(code, 0);
    pkg
}

struct TestProjectGraph {
    _temp: tempfile::TempDir,
    app: PathBuf,
}

fn setup_project_graph() -> TestProjectGraph {
    let temp = tempfile::tempdir().expect("tempdir");
    let root = temp.path();

    let app = create_pkg(root, "app", false);
    let lib_a = create_pkg(root, "lib_a", true);
    let _lib_b = create_pkg(root, "lib_b", true);
    let _testkit = create_pkg(root, "testkit", true);

    // lib_a depends on lib_b
    let (code_ab, _, stderr_ab) = run_archon(&lib_a, &["add", "../lib_b"]);
    assert_eq!(code_ab, 0, "add lib_b failed: {stderr_ab}");

    // app depends on lib_a and dev-depends on testkit
    let (code_a, _, stderr_a) = run_archon(&app, &["add", "../lib_a"]);
    assert_eq!(code_a, 0, "add lib_a failed: {stderr_a}");

    let (code_dev, _, stderr_dev) = run_archon(&app, &["add", "../testkit", "--dev"]);
    assert_eq!(code_dev, 0, "add testkit failed: {stderr_dev}");

    TestProjectGraph { _temp: temp, app }
}

#[test]
fn tree_renders_text_with_hierarchy() {
    let graph = setup_project_graph();

    let (code, stdout, stderr) = run_archon(&graph.app, &["tree"]);
    assert_eq!(code, 0, "tree failed: {stderr}");

    assert!(stdout.contains("app v0.1.0"), "{stdout}");
    assert!(stdout.contains("lib_a v0.1.0"), "{stdout}");
    assert!(stdout.contains("lib_b v0.1.0"), "{stdout}");
    assert!(stdout.contains("[dev-dependencies]"), "{stdout}");
    assert!(stdout.contains("testkit v0.1.0"), "{stdout}");
    // Unicode connectors
    assert!(stdout.contains("├── ") || stdout.contains("└── "), "{stdout}");
}

#[test]
fn tree_no_dev_flag_excludes_dev_dependencies() {
    let graph = setup_project_graph();

    let (code, stdout, stderr) = run_archon(&graph.app, &["tree", "--no-dev"]);
    assert_eq!(code, 0, "tree --no-dev failed: {stderr}");

    assert!(stdout.contains("lib_a v0.1.0"), "{stdout}");
    assert!(stdout.contains("lib_b v0.1.0"), "{stdout}");
    assert!(!stdout.contains("testkit"), "dev-dependencies must be excluded: {stdout}");
    assert!(!stdout.contains("[dev-dependencies]"), "{stdout}");
}

#[test]
fn tree_depth_limits_transitive_expansion() {
    let graph = setup_project_graph();

    let (code, stdout, stderr) = run_archon(&graph.app, &["tree", "--depth", "1", "--no-dev"]);
    assert_eq!(code, 0, "tree --depth 1 failed: {stderr}");

    assert!(stdout.contains("lib_a v0.1.0"), "{stdout}");
    assert!(
        !stdout.contains("lib_b v0.1.0"),
        "transitive dependency lib_b must be excluded at depth 1: {stdout}"
    );
}

#[test]
fn tree_json_format_emits_valid_json() {
    let graph = setup_project_graph();

    let (code, stdout, stderr) = run_archon(&graph.app, &["tree", "--format", "json"]);
    assert_eq!(code, 0, "tree --format json failed: {stderr}");

    let val: serde_json::Value = serde_json::from_str(&stdout).expect("valid JSON from archon tree --format json");

    assert_eq!(val["name"], "app");
    assert_eq!(val["version"], "0.1.0");

    let deps = val["dependencies"].as_array().expect("dependencies array");
    let has_lib_a = deps.iter().any(|d| d["name"] == "lib_a" && d["kind"] == "normal");
    let has_testkit = deps.iter().any(|d| d["name"] == "testkit" && d["kind"] == "dev");
    assert!(has_lib_a, "missing lib_a in {val:#?}");
    assert!(has_testkit, "missing testkit in {val:#?}");
}

#[test]
fn info_outputs_human_readable_summary() {
    let graph = setup_project_graph();

    let (code, stdout, stderr) = run_archon(&graph.app, &["info"]);
    assert_eq!(code, 0, "info failed: {stderr}");

    assert!(stdout.contains("Package:      app"), "{stdout}");
    assert!(stdout.contains("Namespace:    app"), "{stdout}");
    assert!(stdout.contains("Version:      0.1.0"), "{stdout}");
    assert!(stdout.contains("Binary:       app (app.main)"), "{stdout}");
    assert!(stdout.contains("Dependencies:"), "{stdout}");
    assert!(stdout.contains("lib_a = { path = \"../lib_a\" }"), "{stdout}");
    assert!(stdout.contains("Dev Dependencies:"), "{stdout}");
    assert!(stdout.contains("testkit = { path = \"../testkit\" }"), "{stdout}");
}

#[test]
fn info_outputs_json_with_flags() {
    let graph = setup_project_graph();

    // 1. Using --json
    let (code1, stdout1, stderr1) = run_archon(&graph.app, &["info", "--json"]);
    assert_eq!(code1, 0, "info --json failed: {stderr1}");

    let val1: serde_json::Value = serde_json::from_str(&stdout1).expect("valid JSON from info --json");
    assert_eq!(val1["name"], "app");
    assert_eq!(val1["namespace"], "app");
    assert_eq!(val1["version"], "0.1.0");
    assert_eq!(val1["has_lib"], false);
    assert_eq!(val1["binaries"], serde_json::json!(["app"]));

    // 2. Using --format json
    let (code2, stdout2, stderr2) = run_archon(&graph.app, &["info", "--format", "json"]);
    assert_eq!(code2, 0, "info --format json failed: {stderr2}");

    let val2: serde_json::Value = serde_json::from_str(&stdout2).expect("valid JSON from info --format json");
    assert_eq!(val2["name"], "app");
}

#[test]
fn metadata_outputs_machine_readable_graph() {
    let graph = setup_project_graph();

    // 1. Full metadata with dependencies
    let (code, stdout, stderr) = run_archon(&graph.app, &["metadata"]);
    assert_eq!(code, 0, "metadata failed: {stderr}");

    let val: serde_json::Value = serde_json::from_str(&stdout).expect("valid JSON from metadata");
    assert_eq!(val["version"], 2);
    assert_eq!(val["workspace_members"], serde_json::json!([]));

    let packages = val["packages"].as_array().expect("packages array");
    assert!(packages.iter().any(|p| p["name"] == "app"));
    assert!(packages.iter().any(|p| p["name"] == "lib_a"));
    assert!(packages.iter().any(|p| p["name"] == "lib_b"));

    let resolve = &val["resolve"];
    assert!(resolve.is_object(), "resolve must be present by default");
    assert_eq!(resolve["root"], "app");

    // 2. Metadata with --no-deps
    let (code_nd, stdout_nd, stderr_nd) = run_archon(&graph.app, &["metadata", "--no-deps"]);
    assert_eq!(code_nd, 0, "metadata --no-deps failed: {stderr_nd}");

    let val_nd: serde_json::Value = serde_json::from_str(&stdout_nd).expect("valid JSON from metadata --no-deps");
    assert_eq!(val_nd["version"], 2);
    assert_eq!(val_nd["workspace_members"], serde_json::json!([]));
    let packages_nd = val_nd["packages"].as_array().expect("packages array");
    assert_eq!(packages_nd.len(), 1, "only root package should be present with --no-deps");
    assert!(val_nd["resolve"].is_null(), "resolve should be null with --no-deps");
}
