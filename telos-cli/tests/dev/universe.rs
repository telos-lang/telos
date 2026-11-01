//! `telos dev run` over a project directory bootstraps the canonical Universe.

use std::fs;
use std::process::Command;
use tempfile::TempDir;

fn minimal_compile_project() -> TempDir {
    let temp = TempDir::new().expect("temporary project");
    let source = temp.path().join("src");
    fs::create_dir_all(&source).expect("create source directory");
    fs::write(
        temp.path().join("Archon.toml"),
        "[package]\nname = \"minimal_compile\"\nnamespace = \"minimal_compile\"\nversion = \"0.1.0\"\n[lib]\n[[bin]]\nname = \"minimal_compile\"\nentry = \"minimal_compile.main\"\n",
    )
    .expect("project manifest");
    fs::write(source.join(".telos"), "expose .main\n").expect("package source");
    fs::write(source.join("main.telos"), "let value = 1\nexport value\n").expect("entry source");
    temp
}

#[test]
fn dependency_free_minimal_project_bootstraps_canonical_universe() {
    let temp = minimal_compile_project();
    let output = Command::new(env!("CARGO_BIN_EXE_telos"))
        .args(["dev", "run"])
        .arg(temp.path())
        .env("TELOS_TRACE_SEMANTIC_BOOTSTRAP", "1")
        .output()
        .expect("launch CLI bootstrap regression");
    let stderr = String::from_utf8_lossy(&output.stderr);
    let stderr_tail = stderr
        .lines()
        .rev()
        .take(60)
        .collect::<Vec<_>>()
        .into_iter()
        .rev()
        .collect::<Vec<_>>()
        .join("\n");
    assert!(
        output.status.success(),
        "minimal project failed during canonical Universe bootstrap; status={:?}\nstdout:\n{}\nstderr tail:\n{}",
        output.status,
        String::from_utf8_lossy(&output.stdout),
        stderr_tail
    );
}
