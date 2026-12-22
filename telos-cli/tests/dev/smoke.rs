use std::path::{Path, PathBuf};
use std::process::{Command, Output};

fn telos_bin() -> PathBuf {
    PathBuf::from(env!("CARGO_BIN_EXE_telos"))
}

/// The language corpus fixtures, which `telos-core` owns.
fn language_fixtures() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../telos-core/tests/fixtures/language")
}

fn fixture(path: &str) -> PathBuf {
    language_fixtures().join(path)
}

fn run(path: &Path) -> Output {
    Command::new(telos_bin())
        .args(["dev", "run"])
        .arg(path)
        .output()
        .expect("telos subprocess starts")
}

#[test]
fn successful_file_run_preserves_stdout_and_status() {
    let path = fixture("system/system_print_string.telos");
    let source = std::fs::read_to_string(&path).expect("read fixture source");
    let (expected_str, exact) = telos_doc::extract_module_stdout_expectation(&source)
        .expect("parse stdout expectation")
        .expect("expected //! @expect.stdout in system_print_string.telos");
    let expected = expected_str.into_bytes();
    let output = run(&path);
    assert!(
        output.status.success(),
        "status: {}\nstderr: {}",
        output.status,
        String::from_utf8_lossy(&output.stderr)
    );
    let mut actual = output.stdout;
    if !exact && actual.ends_with(b"\n") {
        actual.pop();
        if actual.ends_with(b"\r") {
            actual.pop();
        }
    }
    assert_eq!(actual, expected);
}

#[test]
fn syntax_failure_preserves_compile_status_and_diagnostic() {
    let path = fixture("lexical/negative/syntax_missing_paren.telos");
    let output = run(&path);
    assert_eq!(output.status.code(), Some(65));
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(stderr.contains("syntax.unrecognized_eof"), "stderr:\n{stderr}");
    assert!(stderr.contains(r#"expected: ")"#), "stderr:\n{stderr}");
}

#[test]
fn missing_file_preserves_io_status() {
    let path = language_fixtures().join("does-not-exist.telos");
    let output = run(&path);
    assert_eq!(output.status.code(), Some(66));
}
