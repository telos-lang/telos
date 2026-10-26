use serde_json::Value;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

struct Fixture {
    _scratch: tempfile::TempDir,
    manifest: PathBuf,
    toolchain: PathBuf,
}

fn invalid_package() -> Fixture {
    let scratch = tempfile::tempdir().expect("create package fixture");
    let root = scratch.path().join("diag");
    let source = root.join("src");
    std::fs::create_dir_all(&source).expect("create source directory");
    std::fs::write(
        root.join("Archon.toml"),
        "[package]\nname = \"diag\"\nnamespace = \"diag\"\nversion = \"0.1.0\"\n\n[[bin]]\nname = \"diag\"\nentry = \"diag.main\"\n",
    )
    .expect("write package manifest");
    std::fs::write(source.join("package.ph"), "expose .main\n").expect("write package descriptor");
    std::fs::write(source.join("main.ph"), "const count: String = 1\n").expect("write invalid source");

    let toolchain = scratch.path().join("toolchain");
    std::fs::create_dir_all(&toolchain).expect("create toolchain directory");
    let universe = Path::new(env!("CARGO_MANIFEST_DIR")).join("../artifacts/universe.telosc");
    std::fs::write(
        toolchain.join("toolchain.toml"),
        format!(
            "id = \"test-toolchain\"\ncompatibility = \"test-compat\"\nuniverse = \"{}\"\n",
            universe.display()
        ),
    )
    .expect("write toolchain manifest");

    Fixture {
        _scratch: scratch,
        manifest: root.join("Archon.toml"),
        toolchain,
    }
}

fn run(fixture: &Fixture, format: &str) -> Output {
    Command::new(env!("CARGO_BIN_EXE_archon"))
        .args([
            "--color=never",
            "--plain",
            "--diagnostic-detail=explain",
            &format!("--diagnostic-format={format}"),
            "check",
            "--manifest-path",
            fixture.manifest.to_str().expect("utf-8 manifest path"),
            "--toolchain",
            fixture.toolchain.to_str().expect("utf-8 toolchain path"),
        ])
        .output()
        .expect("run archon")
}

fn run_uuid_build(format: &str) -> Output {
    let scratch = tempfile::tempdir().expect("create UUID build scratch directory");
    let toolchain = scratch.path().join("toolchain");
    let target = scratch.path().join("target");
    std::fs::create_dir_all(&toolchain).expect("create toolchain directory");
    std::fs::create_dir_all(&target).expect("create target directory");
    let universe = Path::new(env!("CARGO_MANIFEST_DIR")).join("../artifacts/universe.telosc");
    std::fs::write(
        toolchain.join("toolchain.toml"),
        format!(
            "id = \"test-toolchain\"\ncompatibility = \"test-compat\"\nuniverse = \"{}\"\n",
            universe.display()
        ),
    )
    .expect("write toolchain manifest");
    let manifest = Path::new(env!("CARGO_MANIFEST_DIR")).join("../packages/uuid/Archon.toml");
    let format_flag = format!("--diagnostic-format={format}");
    Command::new(env!("CARGO_BIN_EXE_archon"))
        .args([
            "--color=never",
            "--plain",
            "--diagnostic-detail=explain",
            format_flag.as_str(),
            "build",
            "--manifest-path",
            manifest.to_str().expect("utf-8 UUID manifest path"),
            "--toolchain",
            toolchain.to_str().expect("utf-8 toolchain path"),
            "--target-dir",
            target.to_str().expect("utf-8 target path"),
        ])
        .output()
        .expect("build UUID package")
}

fn json_diagnostic(stderr: &[u8]) -> Value {
    let text = std::str::from_utf8(stderr).expect("diagnostic is UTF-8");
    assert_eq!(text.lines().count(), 1, "one logical diagnostic per JSON line: {text}");
    serde_json::from_str(text.trim()).expect("structured diagnostic JSON")
}

#[test]
fn archon_emits_one_rich_diagnostic_with_subordinate_package_context() {
    let fixture = invalid_package();
    let output = run(&fixture, "text");

    assert_eq!(output.status.code(), Some(65), "source compilation errors use the data-error exit class");
    let text = String::from_utf8(output.stderr).expect("diagnostic is UTF-8");
    assert!(text.contains("error[type.binding.initializer_mismatch]"), "{text}");
    assert!(text.contains("const count: String = 1"), "{text}");
    assert!(text.contains("context: while building `diag`"), "{text}");
    assert_eq!(text.matches("error[").count(), 1, "one logical error heading: {text}");
    assert!(!text.contains("archon:"), "frontend must not append a second error sentence: {text}");
}

#[test]
fn archon_json_uses_the_shared_rich_semantic_diagnostic_contract() {
    let fixture = invalid_package();
    let archon = run(&fixture, "json");
    assert_eq!(archon.status.code(), Some(65));
    let diagnostic = json_diagnostic(&archon.stderr);
    assert_eq!(diagnostic["family"], "semantic");
    assert_eq!(diagnostic["code"], "type.binding.initializer_mismatch");
    assert!(diagnostic["primary"]["source"].as_str().is_some());
    assert!(!diagnostic["types"].as_array().expect("type comparisons").is_empty());
    assert!(!diagnostic["explanation"].as_array().expect("causal explanation").is_empty());
    assert_eq!(diagnostic["context"], serde_json::json!(["while building `diag`", "phase: semantic analysis"]));
}

#[test]
fn uuid_build_emits_one_source_diagnostic_with_source_and_range() {
    let text_output = run_uuid_build("text");
    assert_eq!(text_output.status.code(), Some(65));
    let text = String::from_utf8(text_output.stderr).expect("diagnostic is UTF-8");
    assert!(text.contains("error[compiler.field_requires_class_context]"), "{text}");
    assert!(text.contains("packages/uuid/src/uuid.ph"), "{text}");
    assert!(text.contains("self._high"), "{text}");
    assert!(text.contains("while building `uuid`"), "{text}");
    assert!(text.contains("phase: lowering"), "{text}");
    assert_eq!(text.matches("error[").count(), 1, "one logical error heading: {text}");
    assert!(!text.contains("archon:"), "frontend must not append a wrapper: {text}");

    let json_output = run_uuid_build("json");
    assert_eq!(json_output.status.code(), Some(65));
    let diagnostic = json_diagnostic(&json_output.stderr);
    assert_eq!(diagnostic["family"], "compiler");
    assert_eq!(diagnostic["class"], "UserSource");
    assert_eq!(diagnostic["code"], "compiler.field_requires_class_context");
    assert!(diagnostic["primary"]["source"].as_str().unwrap().ends_with("packages/uuid/src/uuid.ph"));
    assert_eq!(diagnostic["primary"]["range"]["start"]["line"], 45);
    assert!(diagnostic["primary"]["range"]["start"]["column"].as_u64().is_some());
    assert!(diagnostic["module"].as_str().is_some());
    assert_eq!(diagnostic["context"], serde_json::json!(["while building `uuid`", "phase: lowering"]));
}
