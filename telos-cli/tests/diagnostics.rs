use serde_json::Value;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

fn universe_path() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../artifacts/universe.telosc")
}

fn invalid_package() -> (tempfile::TempDir, PathBuf) {
    let scratch = tempfile::tempdir().expect("create source package");
    let source = scratch.path().join("src");
    std::fs::create_dir_all(&source).expect("create source directory");
    std::fs::write(source.join(".telos"), "expose .main\n").expect("write package descriptor");
    std::fs::write(source.join("main.telos"), "const count: String = 1\n").expect("write invalid source");
    (scratch, source)
}

fn check(source: &Path, format: &str, detail: Option<&str>) -> Output {
    let format_flag = format!("--diagnostic-format={format}");
    let detail_flag = detail.map(|detail| format!("--diagnostic-detail={detail}"));
    let mut args = vec!["--color=never", "--plain", format_flag.as_str()];
    if let Some(detail_flag) = detail_flag.as_deref() {
        args.push(detail_flag);
    }
    let universe = universe_path();
    args.extend([
        "check",
        "--package-root",
        source.to_str().expect("utf-8 source path"),
        "--name",
        "diag",
        "--namespace",
        "diag",
        "--version",
        "0.1.0",
        "--entry",
        "main",
        "--universe",
        universe.to_str().expect("utf-8 Universe path"),
    ]);
    Command::new(env!("CARGO_BIN_EXE_telos")).args(args).output().expect("run telos")
}

fn json_diagnostic(stderr: &[u8]) -> Value {
    let text = std::str::from_utf8(stderr).expect("diagnostic is UTF-8");
    assert_eq!(text.lines().count(), 1, "one logical diagnostic per JSON line: {text}");
    serde_json::from_str(text.trim()).expect("structured diagnostic JSON")
}

#[test]
fn semantic_json_retains_source_type_evidence_and_one_diagnostic() {
    let (_scratch, source) = invalid_package();
    let output = check(&source, "json", Some("explain"));

    assert_eq!(output.status.code(), Some(3), "source compilation errors keep Telos' exit class");
    assert!(output.stdout.is_empty());
    let diagnostic = json_diagnostic(&output.stderr);
    assert_eq!(diagnostic["family"], "semantic");
    assert_eq!(diagnostic["code"], "type.binding.initializer_mismatch");
    assert!(diagnostic["primary"]["source"].as_str().is_some());
    assert!(diagnostic["primary"]["range"]["start"]["line"].as_u64().is_some());
    assert!(!diagnostic["types"].as_array().expect("type comparisons").is_empty());
    assert!(!diagnostic["explanation"].as_array().expect("causal explanation").is_empty());
}

#[test]
fn incremental_compile_path_preserves_the_typed_semantic_diagnostic() {
    let (scratch, source) = invalid_package();
    let output_path = scratch.path().join("diag.telosc");
    let state_path = scratch.path().join(".telos");
    let output = Command::new(env!("CARGO_BIN_EXE_telos"))
        .args([
            "--color=never",
            "--plain",
            "--diagnostic-detail=explain",
            "--diagnostic-format=json",
            "compile",
            "--package-root",
            source.to_str().expect("utf-8 source path"),
            "--name",
            "diag",
            "--namespace",
            "diag",
            "--version",
            "0.1.0",
            "--entry",
            "main",
            "--universe",
            universe_path().to_str().expect("utf-8 Universe path"),
            "--output",
            output_path.to_str().expect("utf-8 output path"),
            "--state",
            state_path.to_str().expect("utf-8 state path"),
        ])
        .output()
        .expect("run incremental telos compile");

    assert_eq!(output.status.code(), Some(3));
    let diagnostic = json_diagnostic(&output.stderr);
    assert_eq!(diagnostic["code"], "type.binding.initializer_mismatch");
    assert_eq!(diagnostic["family"], "semantic");
    assert!(!diagnostic["explanation"].as_array().expect("causal explanation").is_empty());
    assert!(!output_path.exists(), "failed compilation must not publish an artifact");
}

#[test]
fn semantic_text_renders_shared_source_snippet_and_explanation() {
    let (_scratch, source) = invalid_package();
    let output = check(&source, "text", None);
    assert_eq!(output.status.code(), Some(3));
    let text = String::from_utf8(output.stderr).expect("diagnostic is UTF-8");
    assert!(text.contains("error[type.binding.initializer_mismatch]"), "{text}");
    assert!(text.contains("const count: String = 1"), "{text}");
    assert!(text.contains("types:"), "expected type comparison evidence: {text}");
    assert!(text.contains("because:"), "expected causal explanation: {text}");
    assert!(!text.contains("type trace:"), "trace details are opt-in: {text}");
    assert_eq!(text.matches("error[").count(), 1, "one logical error heading: {text}");
}

#[test]
fn trace_detail_adds_derivation_metadata_without_changing_the_root_code() {
    let (_scratch, source) = invalid_package();
    std::fs::write(
        source.join("main.telos"),
        "class Diagnostic {\n  Self.run() -> String {\n    let count: String = 1\n    return \"ok\"\n  }\n}\n",
    )
    .expect("write callable mismatch fixture");
    let output = check(&source, "json", Some("trace"));
    let diagnostic = json_diagnostic(&output.stderr);
    assert_eq!(diagnostic["code"], "type.binding.initializer_mismatch");
    assert!(!diagnostic["trace"].as_array().expect("trace array").is_empty());
    assert!(diagnostic["trace"][0]["rule"].as_str().is_some());
    assert!(diagnostic["trace"][0]["status"].as_str().is_some());
}

#[test]
fn package_compile_renders_the_field_failure_from_source_evidence() {
    let scratch = tempfile::tempdir().expect("create field failure package");
    let source = scratch.path().join("src");
    std::fs::create_dir_all(&source).expect("create source directory");
    std::fs::write(source.join(".telos"), "expose .main\n").expect("write package descriptor");
    std::fs::write(
        source.join("main.telos"),
        "data Pair(high: Int, low: Int)\n\nimpl Pair {\n  read() -> Int {\n    return self._missing\n  }\n}\n",
    )
    .expect("write field failure source");
    let universe = universe_path();
    let output_path = scratch.path().join("field_fail.telosc");
    let state_path = scratch.path().join("state");

    let run_compile = |format: &str| {
        Command::new(env!("CARGO_BIN_EXE_telos"))
            .args([
                "--color=never",
                "--plain",
                "--diagnostic-detail=explain",
                &format!("--diagnostic-format={format}"),
                "compile",
                "--package-root",
                source.to_str().expect("utf-8 source path"),
                "--name",
                "field_fail",
                "--version",
                "0.1.0",
                "--namespace",
                "field_fail",
                "--entry",
                "main",
                "--universe",
                universe.to_str().expect("utf-8 Universe path"),
                "--output",
                output_path.to_str().expect("utf-8 output path"),
                "--state",
                state_path.to_str().expect("utf-8 state path"),
            ])
            .output()
            .expect("compile field_fail package")
    };

    let text_output = run_compile("text");
    assert_eq!(text_output.status.code(), Some(3));
    let text = String::from_utf8(text_output.stderr).expect("diagnostic is UTF-8");
    assert!(text.contains("error[compiler.field_requires_class_context]"), "{text}");
    assert!(text.contains("main.telos"), "{text}");
    assert!(text.contains("self._missing"), "{text}");
    assert_eq!(text.matches("error[").count(), 1, "one logical error heading: {text}");

    let json_output = run_compile("json");
    assert_eq!(json_output.status.code(), Some(3));
    let diagnostic = json_diagnostic(&json_output.stderr);
    assert_eq!(diagnostic["family"], "compiler");
    assert_eq!(diagnostic["class"], "UserSource");
    assert_eq!(diagnostic["code"], "compiler.field_requires_class_context");
    assert!(diagnostic["primary"]["source"].as_str().unwrap().ends_with("main.telos"));
    assert_eq!(diagnostic["primary"]["range"]["start"]["line"], 5);
    assert!(
        diagnostic["module"].as_str().is_some_and(|module| module.contains("field_fail") || module.contains("main")),
        "unexpected module field in {diagnostic}"
    );
}
