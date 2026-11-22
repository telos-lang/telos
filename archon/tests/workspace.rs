//! Workspace mode through the real `archon` binary: discovery from the root
//! and from inside members, member selection, the multi-root graph and
//! metadata JSON, scoped clean, membership edits, dependency edits, and
//! shared-library compilation during check and build.

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::OnceLock;

use telos_compiler_artifact::limits::ValidationLimits;
use telos_core::modules::canonical_artifact::{build_full_universe_telosc, write_full_universe_telosc};
use telos_core::modules::canonical_universe::canonical_universe_program;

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

fn json(stdout: &str) -> serde_json::Value {
    serde_json::from_str(stdout).unwrap_or_else(|error| panic!("invalid JSON ({error}): {stdout}"))
}

fn names(array: &serde_json::Value) -> Vec<String> {
    array
        .as_array()
        .expect("array")
        .iter()
        .map(|v| v.as_str().expect("string").to_string())
        .collect()
}

fn write(root: &Path, relative: &str, text: &str) {
    let file = root.join(relative);
    fs::create_dir_all(file.parent().expect("parent")).expect("create directories");
    fs::write(file, text).expect("write file");
}

fn lib_manifest(name: &str) -> String {
    format!("[package]\nname = \"{name}\"\nnamespace = \"{name}\"\nversion = \"0.1.0\"\n\n[lib]\n")
}

fn bin_manifest(name: &str, dependencies: &str) -> String {
    format!(
        "[package]\nname = \"{name}\"\nnamespace = \"{name}\"\nversion = \"0.1.0\"\n\n[[bin]]\nname = \"{name}\"\nentry = \"{name}.main\"\n\n[dependencies]\n{dependencies}"
    )
}

/// Writes a library with no exports. Importing exported statics or classes
/// across packages does not resolve against the current compiler, so these
/// fixtures test only the dependency edge and its single compilation.
fn write_lib(root: &Path, relative: &str, name: &str) {
    write(root, &format!("{relative}/Archon.toml"), &lib_manifest(name));
    write(root, &format!("{relative}/src/.telos"), "expose .lib\n");
    write(root, &format!("{relative}/src/lib.telos"), "// library without exports\n");
}

fn write_bin(root: &Path, relative: &str, name: &str, dependencies: &str, source: &str) {
    write(root, &format!("{relative}/Archon.toml"), &bin_manifest(name, dependencies));
    write(root, &format!("{relative}/src/.telos"), "expose .main\n");
    write(root, &format!("{relative}/src/main.telos"), source);
}

/// A Universe built from the current compiler, shared by every test here.
/// `TELOS_TEST_FULL_TELOSC_PATH` names a reusable location, as in `vertical.rs`.
/// The committed `artifacts/universe.telosc` predates the compiler's native
/// catalog and fails authentication, so it is not used.
fn universe_path() -> &'static Path {
    static UNIVERSE: OnceLock<(Option<tempfile::TempDir>, PathBuf)> = OnceLock::new();
    &UNIVERSE
        .get_or_init(|| {
            let (directory, path) = match std::env::var_os("TELOS_TEST_FULL_TELOSC_PATH") {
                Some(path) => (None, PathBuf::from(path)),
                None => {
                    let directory = tempfile::tempdir().expect("universe directory");
                    let path = directory.path().join("universe.telosc");
                    (Some(directory), path)
                }
            };
            if !path.is_file() {
                let program = canonical_universe_program().expect("canonical universe program");
                let built = build_full_universe_telosc(program, &ValidationLimits::default()).expect("build Universe");
                write_full_universe_telosc(&path, &built).expect("write Universe");
            }
            (directory, path)
        })
        .1
}

/// A workspace with a shared library, two binaries that depend on it, and a
/// binary with no dependencies. Every package lives under `packages/`.
struct Fixture {
    _temp: tempfile::TempDir,
    ws: PathBuf,
    toolchain: PathBuf,
}

fn fixture() -> Fixture {
    let temp = tempfile::tempdir().expect("tempdir");
    let ws = temp.path().join("ws");
    let toolchain = temp.path().join("toolchain");

    write(
        &toolchain,
        "toolchain.toml",
        &format!(
            "id = \"test-toolchain\"\ncompatibility = \"test-compat\"\nuniverse = \"{}\"\n",
            universe_path().display()
        ),
    );

    write(&ws, "Archon.toml", "[workspace]\nmembers = [\"packages/*\"]\n");
    write_lib(&ws, "packages/shared", "shared");
    let shared_dep = "shared = { path = \"../shared\" }\n";
    write_bin(&ws, "packages/app_a", "app_a", shared_dep, "System.print(\"app_a\")\n");
    write_bin(&ws, "packages/app_b", "app_b", shared_dep, "System.print(\"app_b\")\n");
    write_bin(&ws, "packages/tools", "tools", "", "System.print(\"tools\")\n");

    Fixture { _temp: temp, ws, toolchain }
}

fn canonical(path: &Path) -> String {
    fs::canonicalize(path).expect("canonicalize").display().to_string()
}

#[test]
fn workspace_discovery_from_root_and_subdirectories() {
    let fx = fixture();
    let expected = ["app_a", "app_b", "shared", "tools"];

    for dir in [fx.ws.clone(), fx.ws.join("packages/app_a/src")] {
        let (code, stdout, stderr) = run_archon(&dir, &["workspace", "list", "--json"]);
        assert_eq!(code, 0, "workspace list failed from {}: {stderr}", dir.display());
        let members = json(&stdout);
        let listed: Vec<String> = members
            .as_array()
            .expect("array")
            .iter()
            .map(|m| m["name"].as_str().unwrap().to_string())
            .collect();
        assert_eq!(listed, expected, "from {}", dir.display());
    }

    let (code, stdout, stderr) = run_archon(&fx.ws.join("packages/app_a/src"), &["workspace", "info", "--json"]);
    assert_eq!(code, 0, "workspace info failed: {stderr}");
    let info = json(&stdout);
    assert_eq!(info["root"], canonical(&fx.ws));
    assert_eq!(info["members_count"], 4);
}

#[test]
fn workspace_selection_flags() {
    let fx = fixture();

    let (code, stdout, stderr) = run_archon(&fx.ws, &["metadata", "-p", "app_a"]);
    assert_eq!(code, 0, "metadata -p failed: {stderr}");
    assert_eq!(names(&json(&stdout)["selected_members"]), ["app_a"]);

    let (code, stdout, stderr) = run_archon(&fx.ws, &["metadata", "--workspace"]);
    assert_eq!(code, 0, "metadata --workspace failed: {stderr}");
    let all = json(&stdout);
    assert_eq!(names(&all["selected_members"]), ["app_a", "app_b", "shared", "tools"]);

    let (code, stdout, stderr) = run_archon(&fx.ws, &["metadata", "--workspace", "--exclude", "app_b"]);
    assert_eq!(code, 0, "metadata --exclude failed: {stderr}");
    let excluded = names(&json(&stdout)["selected_members"]);
    assert!(excluded.contains(&"app_a".to_string()), "{excluded:?}");
    assert!(!excluded.contains(&"app_b".to_string()), "{excluded:?}");

    let (code, _, stderr) = run_archon(&fx.ws, &["metadata", "-p", "app_a", "--workspace"]);
    assert_ne!(code, 0, "-p with --workspace must be rejected");
    assert!(stderr.contains("cannot be used with"), "{stderr}");

    let (code, _, stderr) = run_archon(&fx.ws, &["metadata", "-p", "app_z"]);
    assert_ne!(code, 0, "unknown member must be rejected");
    assert!(stderr.contains("ARCHON-WORKSPACE-MEMBER-NOT-FOUND"), "{stderr}");
}

#[test]
fn workspace_graph_and_metadata_json() {
    let fx = fixture();

    let (code, stdout, stderr) = run_archon(&fx.ws, &["workspace", "graph", "--json"]);
    assert_eq!(code, 0, "workspace graph failed: {stderr}");
    let graph = json(&stdout);
    let nodes = graph["nodes"].as_array().expect("nodes array");
    let app_a = nodes.iter().find(|n| n["id"] == "app_a").expect("app_a node");
    assert!(app_a["dependencies"].as_array().unwrap().iter().any(|d| d["name"] == "shared"), "{app_a:#?}");
    assert_eq!(names(&graph["roots"]), ["app_a", "app_b", "shared", "tools"]);

    let (code, stdout, stderr) = run_archon(&fx.ws, &["metadata", "--workspace"]);
    assert_eq!(code, 0, "metadata failed: {stderr}");
    let metadata = json(&stdout);
    assert_eq!(metadata["version"], 2);
    assert_eq!(metadata["workspace_root"], canonical(&fx.ws));
    let members: Vec<&str> = metadata["workspace_members"]
        .as_array()
        .expect("array")
        .iter()
        .map(|m| m["name"].as_str().expect("name"))
        .collect();
    assert_eq!(members, ["app_a", "app_b", "shared", "tools"]);
    assert!(metadata["selected_members"].is_array());
}

fn plant_state(dir: &Path) {
    write(dir, ".telos/build/debug/marker.txt", "state");
}

#[test]
fn workspace_clean_semantics() {
    let fx = fixture();
    let member = |name: &str| fx.ws.join("packages").join(name).join(".telos");
    let root_state = |sub: &str| fx.ws.join(".telos").join(sub);

    let reset = || {
        for name in ["app_a", "app_b"] {
            plant_state(&fx.ws.join("packages").join(name));
        }
        for sub in ["build-state", "receipts", "explain"] {
            write(&fx.ws, &format!(".telos/{sub}/marker.txt"), "state");
        }
    };

    reset();
    let (code, _, stderr) = run_archon(&fx.ws, &["clean", "-p", "app_a"]);
    assert_eq!(code, 0, "clean -p failed: {stderr}");
    assert!(!member("app_a").exists(), "-p must clean the selected member");
    assert!(member("app_b").exists(), "-p must leave other members alone");
    assert!(root_state("build-state").exists(), "-p must leave workspace state alone");

    reset();
    let (code, _, stderr) = run_archon(&fx.ws, &["clean", "--workspace-state"]);
    assert_eq!(code, 0, "clean --workspace-state failed: {stderr}");
    for sub in ["build-state", "receipts", "explain"] {
        assert!(!root_state(sub).exists(), "--workspace-state must clean .telos/{sub}");
    }
    assert!(member("app_a").exists(), "--workspace-state must not touch member .telos");
    assert!(member("app_b").exists(), "--workspace-state must not touch member .telos");

    reset();
    let (code, _, stderr) = run_archon(&fx.ws, &["clean", "--workspace"]);
    assert_eq!(code, 0, "clean --workspace failed: {stderr}");
    assert!(!member("app_a").exists(), "--workspace must clean every member");
    assert!(!member("app_b").exists(), "--workspace must clean every member");
    assert!(!root_state("build-state").exists(), "--workspace must clean root workspace state");
}

#[test]
fn workspace_add_and_remove_member() {
    let fx = fixture();
    write_lib(&fx.ws, "libs/extra", "extra");

    let (code, _, stderr) = run_archon(&fx.ws, &["workspace", "add", "libs/extra"]);
    assert_eq!(code, 0, "workspace add failed: {stderr}");

    let manifest = fs::read_to_string(fx.ws.join("Archon.toml")).expect("root manifest");
    assert!(manifest.contains("libs/extra"), "{manifest}");
    let lock = fs::read_to_string(fx.ws.join("Archon.lock")).expect("root lock");
    assert!(lock.contains("name = \"extra\""), "{lock}");

    let (code, _, stderr) = run_archon(&fx.ws, &["workspace", "remove", "extra"]);
    assert_eq!(code, 0, "workspace remove failed: {stderr}");

    let manifest = fs::read_to_string(fx.ws.join("Archon.toml")).expect("root manifest");
    assert!(!manifest.contains("libs/extra"), "{manifest}");
    let lock = fs::read_to_string(fx.ws.join("Archon.lock")).expect("root lock");
    assert!(!lock.contains("name = \"extra\""), "{lock}");
}

#[test]
fn workspace_package_add_and_remove_dependency() {
    let fx = fixture();
    let tools_manifest = fx.ws.join("packages/tools/Archon.toml");
    let before = fs::read_to_string(&tools_manifest).expect("tools manifest");
    assert!(!before.contains("shared"), "{before}");

    // Dependency paths are taken relative to the invoking directory, as with
    // standalone `archon add`; the stored value is relative to the member.
    let (code, _, stderr) = run_archon(&fx.ws, &["add", "-p", "tools", "packages/shared"]);
    assert_eq!(code, 0, "add -p failed: {stderr}");
    let after_add = fs::read_to_string(&tools_manifest).expect("tools manifest");
    assert!(after_add.contains("shared = { path = \"../shared\" }"), "{after_add}");
    let lock = fs::read_to_string(fx.ws.join("Archon.lock")).expect("root lock");
    assert!(lock.contains("name = \"tools\""), "{lock}");

    let (code, _, stderr) = run_archon(&fx.ws, &["remove", "-p", "tools", "shared"]);
    assert_eq!(code, 0, "remove -p failed: {stderr}");
    let after_remove = fs::read_to_string(&tools_manifest).expect("tools manifest");
    assert!(!after_remove.contains("shared"), "{after_remove}");
}

#[test]
fn workspace_check_and_build_compile_shared_library_once() {
    let fx = fixture();
    let toolchain = fx.toolchain.display().to_string();
    let shared_artifact = fx.ws.join("packages/shared/.telos/build/debug/shared-0.1.0.telosc");

    // Both dependents need `shared`; the executor must compile it exactly once.
    let (code, stdout, stderr) = run_archon(&fx.ws, &["check", "--workspace", "--toolchain", &toolchain]);
    assert_eq!(code, 0, "check --workspace failed: {stderr}");
    assert!(stdout.contains("checked app_a"), "{stdout}");
    assert!(stdout.contains("checked app_b"), "{stdout}");
    assert_eq!(stdout.matches("compiled shared 0.1.0").count(), 1, "{stdout}");
    assert!(shared_artifact.is_file(), "shared library artifact missing");

    let (code, stdout, stderr) = run_archon(&fx.ws, &["build", "--workspace", "--toolchain", &toolchain]);
    assert_eq!(code, 0, "build --workspace failed: {stderr}");
    assert!(stdout.contains("built app_a"), "{stdout}");
    assert!(stdout.contains("built app_b"), "{stdout}");
    assert_eq!(stdout.matches("compiled shared 0.1.0").count(), 1, "{stdout}");
    assert!(fx.ws.join("packages/app_a/.telos/build/debug/app_a-0.1.0.telosc").is_file());
    assert!(fx.ws.join("packages/app_b/.telos/build/debug/app_b-0.1.0.telosc").is_file());
}

#[test]
fn test_lane_matrix_matches_standalone_and_workspace() {
    let temp = tempfile::tempdir().expect("lane matrix");
    let root = temp.path();
    let workspace = root.join("workspace");
    let toolchain = root.join("toolchain");
    write(
        &toolchain,
        "toolchain.toml",
        &format!(
            "id = \"test-toolchain\"\ncompatibility = \"test-compat\"\nuniverse = \"{}\"\n",
            universe_path().display()
        ),
    );

    fn write_test_package(package: &Path, name: &str, runtime: bool, source: bool) {
        write_lib(package, ".", name);
        if runtime {
            let manifest = format!(
                "{}\n[tests]\nnamespace = \"{name}_tests\"\npath = \"tests/runtime/src\"\n\n[[test]]\nname = \"runtime\"\nentry = \"{name}_tests.main\"\n",
                lib_manifest(name),
            );
            write(package, "Archon.toml", &manifest);
            write(package, "tests/runtime/src/.telos", "expose .main\n");
            write(
                package,
                "tests/runtime/src/main.telos",
                "System.print(\"runtime case executed\")\nSystem.print(\"##archon-test\\tpass\\tlane\\tcase\\t\")\n",
            );
        }
        if source {
            let fixture = package.join("tests/source/pass/trivial");
            write(&fixture, "fixture.toml", "mode = \"pass\"\n");
            write(&fixture, "src/.telos", "expose .main\n");
            write(&fixture, "src/main.telos", "const value: Int = 1\n");
        }
    }

    write(&workspace, "Archon.toml", "[workspace]\nmembers = [\"packages/*\"]\n");
    let standalone = root.join("standalone");
    write_test_package(&standalone, "standalone", true, true);
    write_test_package(&workspace.join("packages/both"), "both", true, true);
    write_test_package(&workspace.join("packages/only_runtime"), "only_runtime", true, false);
    write_test_package(&workspace.join("packages/only_source"), "only_source", false, true);

    let toolchain = toolchain.to_str().expect("toolchain path");
    for (directory, selection, runtime_total, source_total) in [
        (standalone.as_path(), &[][..], 1, 1),
        (workspace.as_path(), &["-p", "both"], 1, 1),
        (workspace.as_path(), &["--workspace"], 2, 2),
        (workspace.as_path(), &["-p", "only_runtime"], 1, 0),
        (workspace.as_path(), &["-p", "only_source"], 0, 1),
    ] {
        for (lane, runtime, source) in [("runtime", runtime_total, 0), ("source", 0, source_total), ("all", runtime_total, source_total)] {
            let mut args = vec!["test", "--toolchain", toolchain, "--lane", lane];
            args.extend_from_slice(selection);
            let (code, stdout, stderr) = run_archon(directory, &args);
            assert_eq!(code, 0, "{args:?}: {stderr}\n{stdout}");
            assert_eq!(stdout.matches("runtime case executed").count(), runtime, "{args:?}: {stdout}");
            assert_eq!(stdout.matches("source: 1 passed").count(), source, "{args:?}: {stdout}");
            assert!(stdout.contains(&format!("test result: ok. {} passed", runtime + source)), "{args:?}: {stdout}");
        }
    }
}
