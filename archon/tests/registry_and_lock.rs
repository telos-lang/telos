use std::fs;
use std::path::Path;

fn run_archon(dir: &Path, args: &[&str], reg: Option<&Path>) -> (u8, String, String) {
    let mut cmd = std::process::Command::new(env!("CARGO_BIN_EXE_archon"));
    cmd.current_dir(dir);
    cmd.args(["--color=never", "--plain"]);
    if let Some(r) = reg {
        cmd.env("ARCHON_REGISTRY", r);
    }
    cmd.args(args);
    let output = cmd.output().expect("run archon");
    let stdout = String::from_utf8_lossy(&output.stdout).to_string();
    let stderr = String::from_utf8_lossy(&output.stderr).to_string();
    (output.status.code().unwrap_or(1) as u8, stdout, stderr)
}

fn create_synthetic_registry(reg_root: &Path) {
    let index_dir = reg_root.join("index");
    fs::create_dir_all(&index_dir).unwrap();

    let write_pkg_release = |version: &str| -> String {
        let rel_dir = reg_root.join("releases").join("math").join(version);
        fs::create_dir_all(rel_dir.join("src")).unwrap();
        fs::write(
            rel_dir.join("Archon.toml"),
            format!("[package]\nname = \"math\"\nnamespace = \"math\"\nversion = \"{version}\"\n\n[lib]\n"),
        )
        .unwrap();
        fs::write(rel_dir.join("src/package.ph"), "// math package root\n").unwrap();
        fs::write(rel_dir.join("src/lib.ph"), "public fn version() -> String { \"math\" }\n").unwrap();
        archon::registry::SourceDigest::compute_dir(&rel_dir).unwrap().to_string()
    };

    let dig1 = write_pkg_release("1.0.0");
    let dig2 = write_pkg_release("1.1.0");

    let index_content = [
        format!(r#"{{"name":"math","vers":"1.0.0","namespace":"math","cksum":"{dig1}","yanked":false,"deps":[]}}"#),
        format!(r#"{{"name":"math","vers":"1.1.0","namespace":"math","cksum":"{dig2}","yanked":false,"deps":[]}}"#),
    ]
    .join("\n")
        + "\n";

    fs::write(index_dir.join("math.json"), index_content).unwrap();
}

fn append_registry_release(reg_root: &Path, version: &str, _cksum: &str) {
    let rel_dir = reg_root.join("releases").join("math").join(version);
    fs::create_dir_all(rel_dir.join("src")).unwrap();
    fs::write(
        rel_dir.join("Archon.toml"),
        format!("[package]\nname = \"math\"\nnamespace = \"math\"\nversion = \"{version}\"\n\n[lib]\n"),
    )
    .unwrap();
    fs::write(rel_dir.join("src/package.ph"), "// math package root\n").unwrap();
    fs::write(rel_dir.join("src/lib.ph"), "public fn version() -> String { \"math\" }\n").unwrap();
    let actual_dig = archon::registry::SourceDigest::compute_dir(&rel_dir).unwrap().to_string();

    let index_file = reg_root.join("index/math.json");
    let mut current = fs::read_to_string(&index_file).unwrap();
    current.push_str(&format!(
        "{{\"name\":\"math\",\"vers\":\"{version}\",\"namespace\":\"math\",\"cksum\":\"{actual_dig}\",\"yanked\":false,\"deps\":[]}}\n"
    ));
    fs::write(index_file, current).unwrap();
}

#[test]
fn registry_add_creates_lockfile_with_highest_matching_version() {
    let temp = tempfile::tempdir().expect("tempdir");
    let reg_dir = temp.path().join("registry");
    create_synthetic_registry(&reg_dir);

    let app_dir = temp.path().join("app");
    let (code, _, _) = run_archon(temp.path(), &["new", "app", "--bin", "--no-git"], None);
    assert_eq!(code, 0);

    // 1. Add math@^1.0.0 with registry configured
    let (add_code, add_stdout, add_stderr) = run_archon(&app_dir, &["add", "math@^1.0.0", "--registry", reg_dir.to_str().unwrap()], None);
    assert_eq!(add_code, 0, "add failed: {add_stderr}");
    assert!(add_stdout.contains("Adding math"));
    assert!(add_stdout.contains("Archon.lock"));

    // Verify Archon.toml
    let toml = fs::read_to_string(app_dir.join("Archon.toml")).unwrap();
    assert!(toml.contains("math = \"^1.0.0\""), "{toml}");

    // Verify Archon.lock
    let lock_path = app_dir.join("Archon.lock");
    assert!(lock_path.is_file(), "Archon.lock must exist");
    let lock_content = fs::read_to_string(&lock_path).unwrap();
    assert!(lock_content.contains("name = \"math\""), "{lock_content}");
    assert!(lock_content.contains("version = \"1.1.0\""), "{lock_content}");
    assert!(lock_content.contains("source = \"registry+local\""), "{lock_content}");
    assert!(lock_content.contains("checksum = \""), "{lock_content}");
}

#[test]
fn update_refreshes_lockfile_when_newer_version_published() {
    let temp = tempfile::tempdir().expect("tempdir");
    let reg_dir = temp.path().join("registry");
    create_synthetic_registry(&reg_dir);

    let app_dir = temp.path().join("app");
    run_archon(temp.path(), &["new", "app", "--bin", "--no-git"], None);
    run_archon(&app_dir, &["add", "math@^1.0.0", "--registry", reg_dir.to_str().unwrap()], None);

    // Publish math 1.2.0 to registry
    append_registry_release(&reg_dir, "1.2.0", "sha256:1200");

    // Run archon update
    let (up_code, up_stdout, up_stderr) = run_archon(&app_dir, &["update", "--registry", reg_dir.to_str().unwrap()], None);
    assert_eq!(up_code, 0, "update failed: {up_stderr}");
    assert!(up_stdout.contains("Updated"));

    // Verify Archon.lock has 1.2.0
    let lock_content = fs::read_to_string(app_dir.join("Archon.lock")).unwrap();
    assert!(lock_content.contains("version = \"1.2.0\""), "{lock_content}");
    assert!(lock_content.contains("checksum = \""), "{lock_content}");

    // Verify Archon.toml is unchanged
    let toml = fs::read_to_string(app_dir.join("Archon.toml")).unwrap();
    assert!(toml.contains("math = \"^1.0.0\""));
}

#[test]
fn locked_detects_manifest_drift() {
    let temp = tempfile::tempdir().expect("tempdir");
    let reg_dir = temp.path().join("registry");
    create_synthetic_registry(&reg_dir);

    let app_dir = temp.path().join("app");
    run_archon(temp.path(), &["new", "app", "--bin", "--no-git"], None);
    run_archon(&app_dir, &["add", "math@^1.0.0", "--registry", reg_dir.to_str().unwrap()], None);

    // 1. Fetch --locked passes when lockfile matches
    let (code1, _, stderr1) = run_archon(&app_dir, &["fetch", "--locked", "--registry", reg_dir.to_str().unwrap()], None);
    assert_eq!(code1, 0, "fetch --locked should pass: {stderr1}");

    // 2. Introduce drift in Archon.toml without updating lockfile
    let mut toml = fs::read_to_string(app_dir.join("Archon.toml")).unwrap();
    toml = toml.replace("\"^1.0.0\"", "\"^2.0.0\"");
    fs::write(app_dir.join("Archon.toml"), toml).unwrap();

    // 3. Fetch --locked fails with ARCHON-LOCKFILE-OUTDATED
    let (code2, _, stderr2) = run_archon(&app_dir, &["fetch", "--locked", "--registry", reg_dir.to_str().unwrap()], None);
    assert_eq!(code2, 1);
    assert!(stderr2.contains("ARCHON-LOCKFILE-OUTDATED"), "{stderr2}");

    // 4. Check --locked also fails with ARCHON-LOCKFILE-OUTDATED
    let (code3, _, stderr3) = run_archon(&app_dir, &["check", "--locked", "--registry", reg_dir.to_str().unwrap()], None);
    assert_eq!(code3, 1);
    assert!(stderr3.contains("ARCHON-LOCKFILE-OUTDATED"), "{stderr3}");
}

#[test]
fn offline_mode_succeeds_on_cache_hit_and_fails_on_cache_miss() {
    let temp = tempfile::tempdir().expect("tempdir");
    let reg_dir = temp.path().join("registry");
    create_synthetic_registry(&reg_dir);

    let app_dir = temp.path().join("app");
    run_archon(temp.path(), &["new", "app", "--bin", "--no-git"], None);

    // Fetch and populate cache
    let (add_code, _, _) = run_archon(&app_dir, &["add", "math@^1.0.0", "--registry", reg_dir.to_str().unwrap()], None);
    assert_eq!(add_code, 0);

    // 1. Offline resolution succeeds with cached package
    let (code1, _, stderr1) = run_archon(&app_dir, &["fetch", "--offline"], None);
    assert_eq!(code1, 0, "offline fetch with cache hit failed: {stderr1}");

    // 2. Clear cache to simulate cache miss
    let cache_dir = app_dir.join(".telos/registry");
    if cache_dir.exists() {
        fs::remove_dir_all(&cache_dir).unwrap();
    }

    // 3. Offline resolution fails with ARCHON-RESOLVE-OFFLINE-MISS
    let (code2, _, stderr2) = run_archon(&app_dir, &["fetch", "--offline"], None);
    assert_eq!(code2, 1);
    assert!(stderr2.contains("ARCHON-RESOLVE-OFFLINE-MISS"), "{stderr2}");

    // 4. Check --offline also fails with ARCHON-RESOLVE-OFFLINE-MISS
    let (code3, _, stderr3) = run_archon(&app_dir, &["check", "--offline"], None);
    assert_eq!(code3, 1);
    assert!(stderr3.contains("ARCHON-RESOLVE-OFFLINE-MISS"), "{stderr3}");
}

#[test]
fn fetch_pre_materializes_dependencies_into_local_cache() {
    let temp = tempfile::tempdir().expect("tempdir");
    let reg_dir = temp.path().join("registry");
    create_synthetic_registry(&reg_dir);

    let app_dir = temp.path().join("app");
    run_archon(temp.path(), &["new", "app", "--bin", "--no-git"], None);

    // Add dependency to manifest without pre-materializing (e.g. manually or via add)
    let (add_code, _, _) = run_archon(&app_dir, &["add", "math@^1.0.0", "--registry", reg_dir.to_str().unwrap()], None);
    assert_eq!(add_code, 0);

    // Remove cache to ensure fetch does the materialization
    let cache_dir = app_dir.join(".telos/registry/src");
    if cache_dir.exists() {
        fs::remove_dir_all(&cache_dir).unwrap();
    }
    assert!(!cache_dir.exists());

    // Run archon fetch
    let (fetch_code, fetch_stdout, fetch_stderr) = run_archon(&app_dir, &["fetch", "--registry", reg_dir.to_str().unwrap()], None);
    assert_eq!(fetch_code, 0, "fetch failed: {fetch_stderr}");
    assert!(fetch_stdout.contains("Fetched 1 package(s)"));

    // Verify materialized directory exists under .telos/registry/src/local/math/1.1.0
    let pkg_cache_dir = app_dir.join(".telos/registry/src/local/math/1.1.0");
    assert!(pkg_cache_dir.is_dir(), "materialized directory must exist under {}", pkg_cache_dir.display());
    let mut entries = fs::read_dir(&pkg_cache_dir).unwrap();
    let mat_dir = entries.next().expect("cached digest entry").unwrap().path();
    assert!(mat_dir.join("Archon.toml").is_file());
    assert!(mat_dir.join("src/package.ph").is_file());
    assert!(mat_dir.join(".archon-source.json").is_file());
}
