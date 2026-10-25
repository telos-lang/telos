//! End-to-end behavior of the `telos` driver over a real Universe artifact.
//!
//! The driver is exercised through its public entry point with explicit
//! inputs only: no package here has a manifest of any kind.

use phalcom_compiler_artifact::limits::ValidationLimits;
use phalcom_core::modules::canonical_artifact::{build_full_universe_telosc, write_full_universe_telosc};
use phalcom_core::modules::canonical_universe::canonical_universe_program;
use std::ffi::OsString;
use std::path::{Path, PathBuf};
use std::sync::OnceLock;

/// The Universe all tests share. `PHALCOM_TEST_FULL_TELOSC_PATH` names a
/// reusable location: it is used if present and written if absent.
fn universe_path() -> &'static Path {
    static UNIVERSE: OnceLock<(Option<tempfile::TempDir>, PathBuf)> = OnceLock::new();
    &UNIVERSE
        .get_or_init(|| {
            let (directory, path) = match std::env::var_os("PHALCOM_TEST_FULL_TELOSC_PATH") {
                Some(path) => (None, PathBuf::from(path)),
                None => {
                    let directory = tempfile::tempdir().expect("universe directory");
                    let path = directory.path().join("universe.telosc");
                    (Some(directory), path)
                }
            };
            if !path.is_file() {
                let limits = ValidationLimits::default();
                let program = canonical_universe_program().expect("canonical universe program");
                let built = build_full_universe_telosc(program, &limits).expect("build Universe");
                write_full_universe_telosc(&path, &built).expect("write Universe");
            }
            (directory, path)
        })
        .1
}

fn telos(args: &[&str]) -> u8 {
    telos_cli::execute(std::iter::once("telos").chain(args.iter().copied()).map(OsString::from))
}

fn write_package(root: &Path, name: &str, files: &[(&str, &str)]) -> PathBuf {
    let source = root.join(name).join("src");
    std::fs::create_dir_all(&source).expect("create package source");
    for (file, text) in files {
        std::fs::write(source.join(file), text).expect("write package source");
    }
    source
}

fn path(path: &Path) -> &str {
    path.to_str().expect("utf-8 path")
}

#[test]
fn compile_check_inspect_verify_and_run_from_explicit_inputs() {
    let universe = universe_path();
    let scratch = tempfile::tempdir().expect("scratch");
    let keys_source = write_package(
        scratch.path(),
        "keys",
        &[
            ("package.ph", "expose .key\nexpose .main\n"),
            ("key.ph", "class Key {\n  mut _n: Int\n\n  @constructor\n  call(_ n: Int) {\n    _n = n\n  }\n\n  value -> Int { _n }\n}\n\nexport Key\n"),
            ("main.ph", "System.print(\"keys loaded\")\n"),
        ],
    );
    let app_source = write_package(
        scratch.path(),
        "app",
        &[
            ("package.ph", "expose .main\n"),
            ("main.ph", "from keys.key import Key\n\nSystem.print(\"app \\(Key.call(3).value)\")\n"),
        ],
    );
    let keys_artifact = scratch.path().join("keys.telosc");
    let app_artifact = scratch.path().join("app.telosc");

    // check: semantic analysis only, nothing written.
    assert_eq!(
        telos(&["check", "--package-root", path(&keys_source), "--name", "keys", "--version", "0.1.0", "--entry", "main", "--universe", path(universe)]),
        0
    );

    // compile keys, then app over keys.
    assert_eq!(
        telos(&[
            "compile", "--package-root", path(&keys_source), "--name", "keys", "--version", "0.1.0", "--entry", "main", "--universe", path(universe),
            "--output", path(&keys_artifact),
        ]),
        0
    );
    let keys_spec = format!("keys@0.1.0={}", path(&keys_artifact));
    assert_eq!(
        telos(&[
            "compile", "--package-root", path(&app_source), "--name", "app", "--version", "0.1.0", "--entry", "main", "--universe", path(universe),
            "--dependency", &keys_spec, "--output", path(&app_artifact),
        ]),
        0
    );

    // verify: internal validity, then composition over the Universe.
    assert_eq!(telos(&["verify", path(&app_artifact)]), 0);
    assert_eq!(
        telos(&["verify", path(&app_artifact), "--universe", path(universe), "--with-artifact", path(&keys_artifact)]),
        0
    );

    // inspect: the structured report is real and renderable both ways.
    assert_eq!(telos(&["inspect", path(&app_artifact)]), 0);
    assert_eq!(telos(&["inspect", path(&app_artifact), "header", "--format", "json"]), 0);
    let report = telos_cli::inspect::report(&std::fs::read(&app_artifact).expect("read app"), &ValidationLimits::default()).expect("report");
    assert!(report.header.package.contains("app"));
    assert!(report.sections.iter().any(|section| section.kind == "executable"), "sections: {:?}", report.sections);
    assert!(report.render_json(telos_cli::cli::Topic::All).starts_with("{\"header\":"));

    // run executes from artifacts alone: remove all package source first.
    std::fs::remove_dir_all(scratch.path().join("app")).expect("remove app source");
    std::fs::remove_dir_all(scratch.path().join("keys")).expect("remove keys source");
    assert_eq!(telos(&["run", path(&app_artifact), "--universe", path(universe), "--with-artifact", path(&keys_artifact)]), 0);
}

#[test]
fn authority_and_usage_failures_have_distinct_statuses() {
    let universe = universe_path();
    let scratch = tempfile::tempdir().expect("scratch");
    let source = write_package(scratch.path(), "solo", &[("package.ph", "expose .main\n"), ("main.ph", "System.print(\"solo\")\n")]);
    let artifact = scratch.path().join("solo.telosc");
    let common = ["--package-root", path(&source), "--name", "solo", "--version", "0.1.0", "--entry", "main", "--universe", path(universe)];

    // Usage: no subcommand arguments, and options the driver does not own.
    assert_eq!(telos(&["compile"]), 2);
    assert_eq!(telos(&["inspect", "x.telosc", "modules"]), 2);

    // A Universe digest that is not the named file's is refused before compiling.
    let zero_digest = "11".repeat(32);
    let mut wrong = vec!["check"];
    wrong.extend(common);
    wrong.extend(["--universe-digest", &zero_digest]);
    assert_eq!(telos(&wrong), 4);

    // A dependency digest that does not match its file fails closed (artifact class).
    let mut compile = vec!["compile"];
    compile.extend(common);
    compile.extend(["--output", path(&artifact)]);
    assert_eq!(telos(&compile), 0);
    let bad_spec = format!("solo@0.1.0={}#{}", path(&artifact), "11".repeat(32));
    let other = write_package(scratch.path(), "other", &[("package.ph", "expose .main\n"), ("main.ph", "System.print(\"other\")\n")]);
    assert_eq!(
        telos(&["check", "--package-root", path(&other), "--name", "other", "--version", "0.1.0", "--entry", "main", "--universe", path(universe), "--dependency", &bad_spec]),
        4
    );

    // A malformed spec is a usage error; a missing file is an I/O error.
    assert_eq!(
        telos(&["check", "--package-root", path(&other), "--name", "other", "--version", "0.1.0", "--entry", "main", "--universe", path(universe), "--dependency", "nonsense"]),
        2
    );
    assert_eq!(telos(&["verify", path(&scratch.path().join("absent.telosc"))]), 6);

    // Verify is read-only and rejects corruption without repairing it.
    let mut bytes = std::fs::read(&artifact).expect("read artifact");
    let middle = bytes.len() / 2;
    bytes[middle] ^= 0xff;
    let corrupt = scratch.path().join("corrupt.telosc");
    std::fs::write(&corrupt, &bytes).expect("write corrupt artifact");
    assert_eq!(telos(&["verify", path(&corrupt)]), 4);
    assert_eq!(std::fs::read(&corrupt).expect("re-read"), bytes, "verify must not modify the artifact");

    // Program arguments are not silently dropped.
    assert_eq!(telos(&["run", path(&artifact), "--universe", path(universe), "--", "arg"]), 2);
}
