//! End-to-end behavior of the `telos` driver over a real Universe artifact.
//!
//! The driver is exercised through its public entry point with explicit
//! inputs only: no package here has a manifest of any kind.

use std::ffi::OsString;
use std::path::{Path, PathBuf};
use std::process::Command as ProcessCommand;
use std::sync::OnceLock;
use telos_compiler_artifact::limits::ValidationLimits;
use telos_core::modules::canonical_artifact::{build_full_universe_telosc, write_full_universe_telosc};
use telos_core::modules::canonical_universe::canonical_universe_program;

/// The Universe all tests share. `TELOS_TEST_FULL_TELOSC_PATH` names a
/// reusable location: it is used if present and written if absent.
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

fn write_generation_fixture(root: &Path, telos_binary: &Path) {
    let bin = root.join("bin");
    let universe = root.join("lib/telos/universe.telosc");
    std::fs::create_dir_all(&bin).unwrap();
    std::fs::create_dir_all(universe.parent().unwrap()).unwrap();
    let archon_component = executable_component("archon");
    let telos_component = executable_component("telos");
    std::fs::write(bin.join(&archon_component), b"archon fixture bytes").unwrap();
    std::fs::copy(telos_binary, bin.join(&telos_component)).unwrap();
    std::fs::copy(universe_path(), &universe).unwrap();
    let manifest = telos_toolchain_info::build_manifest(
        root,
        telos_toolchain_info::GenerationVersions {
            toolchain: "0.1.0-test.1".into(),
            archon: "0.1.0".into(),
            telos: env!("CARGO_PKG_VERSION").into(),
        },
        "aarch64-apple-darwin".into(),
        "b".repeat(40),
        telos_toolchain_info::ComponentPaths {
            archon: format!("bin/{archon_component}"),
            telos: format!("bin/{telos_component}"),
            universe: "lib/telos/universe.telosc".into(),
        },
    )
    .unwrap();
    std::fs::write(
        root.join("toolchain.toml"),
        format!(
            "id = \"{}\"\ncompatibility = \"{}\"\nuniverse = \"{}\"\n",
            manifest.versions.toolchain, manifest.digests.compatibility, manifest.components.universe
        ),
    )
    .unwrap();
    telos_toolchain_info::write_generation_manifest(root, &manifest).unwrap();
}

fn executable_component(name: &str) -> String {
    format!("{name}{}", std::env::consts::EXE_SUFFIX)
}

#[test]
fn version_output_is_multiline_and_reports_build_provenance() {
    let scratch = tempfile::tempdir().unwrap();
    let basic = ProcessCommand::new(env!("CARGO_BIN_EXE_telos"))
        .args(["--version"])
        .current_dir(scratch.path())
        .env_remove("ARCHON_TOOLCHAIN")
        .output()
        .unwrap();
    assert!(basic.status.success());
    let lines = String::from_utf8(basic.stdout).unwrap().lines().map(str::to_owned).collect::<Vec<_>>();
    assert_eq!(lines[0], format!("telos {}", env!("CARGO_PKG_VERSION")));
    let built_at = lines[1].strip_prefix("Built at: ").expect("labeled build timestamp");
    assert!(built_at.contains('T') && built_at.ends_with('Z'), "{built_at}");
    if let Ok(epoch) = std::env::var("SOURCE_DATE_EPOCH") {
        let expected = telos_toolchain_info::format_epoch_utc(epoch.parse().unwrap()).unwrap();
        assert_eq!(built_at, expected);
    }
    assert!(lines[2] == "Universe: live" || lines[2] == "Universe: embedded");

    let verbose = ProcessCommand::new(env!("CARGO_BIN_EXE_telos"))
        .args(["--version", "--verbose"])
        .current_dir(scratch.path())
        .env_remove("ARCHON_TOOLCHAIN")
        .output()
        .unwrap();
    assert!(verbose.status.success());
    let verbose = String::from_utf8(verbose.stdout).unwrap();
    assert!(verbose.contains("Toolchain version: unavailable"));
    assert!(verbose.contains("Source revision:"));
    assert!(verbose.contains("Host target:"));
}

#[test]
fn version_verbose_reads_a_published_generation() {
    let scratch = tempfile::tempdir().unwrap();
    let root = scratch.path().join("0.1.0-test.1/aarch64-apple-darwin");
    write_generation_fixture(&root, Path::new(env!("CARGO_BIN_EXE_telos")));
    let executable = root.join("bin").join(executable_component("telos"));
    let output = ProcessCommand::new(&executable).args(["--version", "--verbose"]).output().unwrap();
    assert!(output.status.success(), "{}", String::from_utf8_lossy(&output.stderr));
    let stdout = String::from_utf8(output.stdout).unwrap();
    assert!(stdout.contains("Toolchain version: 0.1.0-test.1"));
    assert!(stdout.contains("Archon version: 0.1.0"));
    assert!(stdout.contains("Generation digest: blake3:"));
    assert!(stdout.contains("Compatibility digest: blake3:"));
    assert!(stdout.contains("Universe artifact digest: blake3:"));
    assert!(stdout.contains("Installed path:"));
}

#[test]
fn compile_state_reuses_generation_and_preserves_output_on_failure() {
    let scratch = tempfile::tempdir().expect("scratch");
    let source = write_package(scratch.path(), "solo", &[(".telos", "expose .main\n"), ("main.telos", "print(\"one\")\n")]);
    let output = scratch.path().join("solo.telosc");
    let state = scratch.path().join("state");
    let args = [
        "compile",
        "--package-root",
        path(&source),
        "--name",
        "solo",
        "--version",
        "0.1.0",
        "--entry",
        "main",
        "--universe",
        path(universe_path()),
        "--output",
        path(&output),
        "--state",
        path(&state),
        "--explain",
    ];
    assert_eq!(telos(&args), 0, "initial build");
    let initial = std::fs::read(&output).unwrap();
    let modified = std::fs::metadata(&output).unwrap().modified().unwrap();
    assert_eq!(telos(&args), 0, "unchanged build");
    assert_eq!(
        std::fs::metadata(&output).unwrap().modified().unwrap(),
        modified,
        "unchanged output must not be rewritten"
    );
    assert!(state.join("SCHEMA").is_file());
    std::fs::write(source.join("main.telos"), "class Broken {\n").unwrap();
    assert_ne!(telos(&args), 0, "invalid source must fail");
    assert_eq!(std::fs::read(&output).unwrap(), initial, "failure preserves the published artifact");
    std::fs::write(source.join("main.telos"), "print(\"two\")\n").unwrap();
    assert_eq!(telos(&args), 0, "source update");
    let updated = std::fs::read(&output).unwrap();
    assert_ne!(updated, initial);
    let fresh = args.into_iter().chain(["--fresh"]).collect::<Vec<_>>();
    assert_eq!(telos(&fresh), 0, "forced cold build");
    assert_eq!(std::fs::read(&output).unwrap(), updated, "cached-state build and cold build agree");
}

#[test]
fn exact_error_handlers_agree_across_a_provider_export_edit() {
    let scratch = tempfile::tempdir().unwrap();
    let provider = r#"from universe.diagnostic.protocol import Error, AnyError
from universe.text.format import Display
from universe.text.writer import TextWriter

export data Failure {
  Miss(_ code: Int)
  Miss(named name: String)
}
impl Display for Failure {
  format(_ writer: any TextWriter) -> Unit { writer.write("miss") }
}
impl Error for Failure {}

export fn make() -> AnyError { Failure::Miss(named: "absent") }
export fn local(_ value: AnyError) -> Int {
  try { throw value } on Failure::Miss(named: _) matched, event {
    if matched === event.error { 1 } else { 0 }
  }
}
"#;
    let consumer = r#"from .provider import Failure, make(), local(_)
from universe.diagnostic.protocol import AnyError
fn imported(_ value: AnyError) -> Int {
  try { throw value } on Failure::Miss(_) other { 0 } on Failure::Miss(named: _) matched, event {
    if matched === event.error { 1 } else { 0 }
  }
}
let value = make()
print(local(value))
print(imported(value))
"#;
    let source = write_package(
        scratch.path(),
        "capture",
        &[
            (".telos", "expose .main\nexpose .provider\n"),
            ("provider.telos", provider),
            ("main.telos", consumer),
        ],
    );
    let output = scratch.path().join("capture.telosc");
    let state = scratch.path().join("state");
    let args = [
        "compile",
        "--package-root",
        path(&source),
        "--name",
        "capture",
        "--version",
        "0.1.0",
        "--entry",
        "main",
        "--universe",
        path(universe_path()),
        "--output",
        path(&output),
        "--state",
        path(&state),
    ];
    let run = |expected: &[u8]| {
        let child = ProcessCommand::new(env!("CARGO_BIN_EXE_telos"))
            .args(["run", "--universe", path(universe_path()), path(&output)])
            .output()
            .unwrap();
        assert!(child.status.success(), "{}", String::from_utf8_lossy(&child.stderr));
        assert!(child.stderr.is_empty());
        assert_eq!(child.stdout, expected, "only visible exact cases may match");
    };
    assert_eq!(telos(&args), 0);
    run(b"1\n1\n");
    let initial = std::fs::read(&output).unwrap();
    let file = source.join("provider.telos");
    std::fs::write(&file, provider.replace("export data Failure", "data Failure")).unwrap();
    let rejected = ProcessCommand::new(env!("CARGO_BIN_EXE_telos")).args(args).output().unwrap();
    assert!(!rejected.status.success());
    let stderr = String::from_utf8_lossy(&rejected.stderr);
    assert!(
        stderr.contains("module.link.failed") && stderr.contains("does not export route 'Failure'"),
        "{stderr}"
    );
    assert_eq!(std::fs::read(&output).unwrap(), initial, "failed edit replaced the last valid artifact");

    // Keep the owner hidden. Only the provider may still name the case.
    let main = source.join("main.telos");
    std::fs::write(&main, "from .provider import make(), local(_)\nprint(local(make()))\n").unwrap();
    assert_eq!(telos(&args), 0);
    run(b"1\n");
    std::fs::write(&main, consumer).unwrap();

    // Keep the owner private and expose the two exact cases independently.
    // Removing the labelled alias must preserve the positional case and the
    // provider's local access to both. The direct constructor must still pack.
    let aliases = provider.replace("export data Failure", "data Failure").replace(
        "export fn make()",
        "export type PublicMiss = Failure::Miss(named: _)\nexport type OtherMiss = Failure::Miss(_)\nexport fn make()",
    );
    let alias_client = consumer
        .replace("import Failure,", "import PublicMiss, OtherMiss,")
        .replace("Failure::Miss(named: _)", "PublicMiss")
        .replace("Failure::Miss(_)", "OtherMiss");
    std::fs::write(&file, &aliases).unwrap();
    std::fs::write(&main, &alias_client).unwrap();
    assert_eq!(telos(&args), 0);
    run(b"1\n1\n");
    let good = std::fs::read(&output).unwrap();
    std::fs::write(&file, aliases.replace("export type PublicMiss", "type PublicMiss")).unwrap();
    let denied = ProcessCommand::new(env!("CARGO_BIN_EXE_telos")).args(args).output().unwrap();
    let stderr = String::from_utf8_lossy(&denied.stderr);
    assert!(!denied.status.success() && stderr.contains("does not export route 'PublicMiss'"), "{stderr}");
    assert_eq!(std::fs::read(&output).unwrap(), good);
    std::fs::write(
        &main,
        "from .provider import OtherMiss, make(), local(_)\nlet value = make()\nprint(local(value))\ntry { throw value } on OtherMiss other { print(0) } catch rest { print(2) }\n",
    ).unwrap();
    assert_eq!(telos(&args), 0);
    run(b"1\n2\n");
    std::fs::write(&file, aliases).unwrap();
    std::fs::write(&main, alias_client).unwrap();
    assert_eq!(telos(&args), 0);
    run(b"1\n1\n");
    std::fs::write(&main, consumer).unwrap();

    // Shift the provider ranges to force a new generation on restoration.
    std::fs::write(&file, format!("// restored export\n{provider}")).unwrap();
    assert_eq!(telos(&args), 0);
    let restored = std::fs::read(&output).unwrap();
    let fresh = args.into_iter().chain(["--fresh"]).collect::<Vec<_>>();
    assert_eq!(telos(&fresh), 0);
    assert_eq!(std::fs::read(&output).unwrap(), restored, "restored and fresh artifacts differ");
    std::fs::remove_dir_all(source).unwrap();
    run(b"1\n1\n");
}

#[test]
fn compile_check_inspect_verify_and_run_from_explicit_inputs() {
    let universe = universe_path();
    let scratch = tempfile::tempdir().expect("scratch");
    let keys_source = write_package(
        scratch.path(),
        "keys",
        &[
            (".telos", "expose .key\nexpose .main\n"),
            (
                "key.telos",
                "class Key {\n  mut _n: Int\n\n  init Self(_ n: Int) {\n    _n = n\n  }\n\n  value -> Int = _n\n}\n\nexport Key\n",
            ),
            ("main.telos", "print(\"keys loaded\")\n"),
        ],
    );
    let app_source = write_package(
        scratch.path(),
        "app",
        &[
            (".telos", "expose .main\n"),
            ("main.telos", "from keys.key import Key\n\nprint(\"app \\(Key.call(3).value)\")\n"),
        ],
    );
    let keys_artifact = scratch.path().join("keys.telosc");
    let app_artifact = scratch.path().join("app.telosc");
    let keys_state = scratch.path().join("keys-state");
    let app_state = scratch.path().join("app-state");

    // check: semantic analysis only, nothing written.
    assert_eq!(
        telos(&[
            "check",
            "--package-root",
            path(&keys_source),
            "--name",
            "keys",
            "--version",
            "0.1.0",
            "--entry",
            "main",
            "--universe",
            path(universe)
        ]),
        0
    );

    // compile keys, then app over keys.
    assert_eq!(
        telos(&[
            "compile",
            "--package-root",
            path(&keys_source),
            "--name",
            "keys",
            "--version",
            "0.1.0",
            "--entry",
            "main",
            "--universe",
            path(universe),
            "--output",
            path(&keys_artifact),
            "--state",
            path(&keys_state),
        ]),
        0
    );
    let keys_spec = format!("keys@0.1.0={}", path(&keys_artifact));
    assert_eq!(
        telos(&[
            "compile",
            "--package-root",
            path(&app_source),
            "--name",
            "app",
            "--version",
            "0.1.0",
            "--entry",
            "main",
            "--universe",
            path(universe),
            "--dependency",
            &keys_spec,
            "--output",
            path(&app_artifact),
            "--state",
            path(&app_state),
        ]),
        0
    );

    // verify: internal validity, then composition over the Universe.
    assert_eq!(telos(&["verify", path(&app_artifact)]), 0);
    assert_eq!(
        telos(&[
            "verify",
            path(&app_artifact),
            "--universe",
            path(universe),
            "--with-artifact",
            path(&keys_artifact)
        ]),
        0
    );

    // inspect: the structured report is real and renderable both ways.
    assert_eq!(telos(&["inspect", path(&app_artifact)]), 0);
    assert_eq!(telos(&["inspect", path(&app_artifact), "header", "--format", "json"]), 0);
    let report = telos_cli::inspect::report(&std::fs::read(&app_artifact).expect("read app"), &ValidationLimits::default()).expect("report");
    assert!(report.header.package.contains("app"));
    assert!(
        report.sections.iter().any(|section| section.kind == "executable"),
        "sections: {:?}",
        report.sections
    );
    assert!(report.render_json(telos_cli::cli::Topic::All).starts_with("{\"header\":"));

    // run executes from artifacts alone: remove all package source first.
    std::fs::remove_dir_all(scratch.path().join("app")).expect("remove app source");
    std::fs::remove_dir_all(scratch.path().join("keys")).expect("remove keys source");
    assert_eq!(
        telos(&[
            "run",
            path(&app_artifact),
            "--universe",
            path(universe),
            "--with-artifact",
            path(&keys_artifact)
        ]),
        0
    );
}

#[test]
fn authority_and_usage_failures_have_distinct_statuses() {
    let universe = universe_path();
    let scratch = tempfile::tempdir().expect("scratch");
    let source = write_package(scratch.path(), "solo", &[(".telos", "expose .main\n"), ("main.telos", "print(\"solo\")\n")]);
    let artifact = scratch.path().join("solo.telosc");
    let common = [
        "--package-root",
        path(&source),
        "--name",
        "solo",
        "--version",
        "0.1.0",
        "--entry",
        "main",
        "--universe",
        path(universe),
    ];

    // Usage: no subcommand arguments, and options the driver does not own.
    assert_eq!(telos(&["compile"]), 2);
    assert_eq!(telos(&["inspect", "x.telosc", "unsupported"]), 2);

    // A Universe digest that is not the named file's is refused before compiling.
    let zero_digest = "11".repeat(32);
    let mut wrong = vec!["check"];
    wrong.extend(common);
    wrong.extend(["--universe-digest", &zero_digest]);
    assert_eq!(telos(&wrong), 4);

    // A dependency digest that does not match its file fails closed (artifact class).
    let state = scratch.path().join("solo-state");
    let mut compile = vec!["compile"];
    compile.extend(common);
    compile.extend(["--output", path(&artifact), "--state", path(&state)]);
    assert_eq!(telos(&compile), 0);
    let bad_spec = format!("solo@0.1.0={}#{}", path(&artifact), "11".repeat(32));
    let other = write_package(scratch.path(), "other", &[(".telos", "expose .main\n"), ("main.telos", "print(\"other\")\n")]);
    assert_eq!(
        telos(&[
            "check",
            "--package-root",
            path(&other),
            "--name",
            "other",
            "--version",
            "0.1.0",
            "--entry",
            "main",
            "--universe",
            path(universe),
            "--dependency",
            &bad_spec
        ]),
        4
    );

    // A malformed spec is a usage error; a missing file is an I/O error.
    assert_eq!(
        telos(&[
            "check",
            "--package-root",
            path(&other),
            "--name",
            "other",
            "--version",
            "0.1.0",
            "--entry",
            "main",
            "--universe",
            path(universe),
            "--dependency",
            "nonsense"
        ]),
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

const DOCUMENTED_COUNTER: &str = "//! Counting helpers.\n\n/// A counter that starts at a fixed value.\nclass Counter {\n  mut _n: Int\n\n  /// Creates a counter.\n  ///\n  /// @param n The initial count.\n  init Self(_ n: Int) {\n    _n = n\n  }\n\n  /// Reads the count.\n  ///\n  /// @returns The current count.\n  value -> Int = _n\n}\n\nexport Counter\n";

#[test]
fn doc_renders_from_artifact_without_source_and_from_source_with_checks() {
    let universe = universe_path();
    let scratch = tempfile::tempdir().expect("scratch");
    let source = write_package(
        scratch.path(),
        "counting",
        &[
            (".telos", "expose .counter\nexpose .main\n"),
            ("counter.telos", DOCUMENTED_COUNTER),
            ("main.telos", "print(\"counting\")\n"),
        ],
    );
    let input = [
        "--package-root",
        path(&source),
        "--name",
        "counting",
        "--version",
        "0.1.0",
        "--entry",
        "main",
        "--universe",
        path(universe),
    ];
    fn with<'a>(prefix: &[&'a str], input: &[&'a str]) -> Vec<&'a str> {
        let mut args = prefix.to_vec();
        args.extend(input);
        args
    }
    let with_input = |prefix: &[&str]| -> Vec<String> { with(prefix, &input).into_iter().map(str::to_owned).collect() };
    let run = |args: Vec<String>| telos(&args.iter().map(String::as_str).collect::<Vec<_>>());

    // A clean package passes the check and renders every format from source.
    assert_eq!(run(with_input(&["doc", "--check", "source"])), 0);
    let rendered = scratch.path().join("rendered");
    for (format, extension) in [("human", "txt"), ("markdown", "md"), ("json", "json"), ("html", "html")] {
        assert_eq!(
            run(with_input(&["doc", "--format", format, "--output", path(&rendered), "source"])),
            0,
            "doc --format {format}"
        );
        let text = std::fs::read_to_string(rendered.join(format!("documentation.{extension}"))).expect("rendered documentation");
        assert!(text.contains("A counter that starts at a fixed value."), "{format}: {text}");
        assert!(text.contains("The initial count."), "{format}: {text}");
    }
    let json: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(rendered.join("documentation.json")).unwrap()).expect("valid JSON");
    assert_eq!(json["retention"], "all");
    assert!(
        json["entries"]
            .as_array()
            .unwrap()
            .iter()
            .any(|entry| entry["kind"] == "module" && entry["summary"] == "Counting helpers.")
    );

    // Compile retains public documentation by default; it reads back with no source on disk.
    let artifact = scratch.path().join("counting.telosc");
    let state = scratch.path().join("counting-state");
    assert_eq!(run(with_input(&["compile", "--output", path(&artifact), "--state", path(&state)])), 0);
    std::fs::remove_dir_all(scratch.path().join("counting")).expect("remove package source");
    let markdown = scratch.path().join("counting.md");
    assert_eq!(
        telos(&["doc", "--format", "markdown", "--output", path(&markdown), "artifact", path(&artifact)]),
        0
    );
    let text = std::fs::read_to_string(&markdown).expect("markdown documentation");
    assert!(text.contains("A counter that starts at a fixed value."), "{text}");
    assert!(text.contains("**@returns** The current count."), "{text}");
    assert_eq!(telos(&["doc", "--check", "artifact", path(&artifact)]), 0);

    // `--documentation none` writes no section, so there is nothing to render.
    let bare = scratch.path().join("bare.telosc");
    let source = write_package(
        scratch.path(),
        "counting",
        &[
            (".telos", "expose .counter\nexpose .main\n"),
            ("counter.telos", DOCUMENTED_COUNTER),
            ("main.telos", "print(\"counting\")\n"),
        ],
    );
    let input = [
        "--package-root",
        path(&source),
        "--name",
        "counting",
        "--version",
        "0.1.0",
        "--entry",
        "main",
        "--universe",
        path(universe),
    ];
    let bare_state = scratch.path().join("bare-state");
    let mut compile = vec!["compile", "--documentation", "none", "--output", path(&bare), "--state", path(&bare_state)];
    compile.extend(input);
    assert_eq!(telos(&compile), 0);
    assert_eq!(telos(&["doc", "artifact", path(&bare)]), 4);
}

#[test]
fn doc_check_reports_dangling_unknown_parameter_and_unclosed_fence() {
    let universe = universe_path();
    let scratch = tempfile::tempdir().expect("scratch");
    let broken = "/// Detached from everything below.\n\nclass Plain {\n  /// Adds one.\n  ///\n  /// @param missing Not a parameter.\n  bump(_ n: Int) -> Int = n + 1\n\n  /// Shows a fence.\n  ///\n  /// ```telos\n  /// let x = 1\n  shown -> Int = 1\n}\n\nexport Plain\n";
    let source = write_package(
        scratch.path(),
        "broken",
        &[
            (".telos", "expose .plain\nexpose .main\n"),
            ("plain.telos", broken),
            ("main.telos", "print(\"broken\")\n"),
        ],
    );
    let input = [
        "--package-root",
        path(&source),
        "--name",
        "broken",
        "--version",
        "0.1.0",
        "--entry",
        "main",
        "--universe",
        path(universe),
    ];

    let report = scratch.path().join("report.json");
    let mut args = vec!["doc", "--check", "--format", "json", "--output", path(&report), "source"];
    args.extend(input);
    assert_eq!(telos(&args), 1, "documentation diagnostics exit with status 1");
    let json: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(&report).unwrap()).expect("valid JSON");
    let codes = json["diagnostics"]
        .as_array()
        .unwrap()
        .iter()
        .map(|d| d["code"].as_str().unwrap().to_owned())
        .collect::<Vec<_>>();
    for expected in ["telosdoc.dangling", "telosdoc.unknown_parameter", "telosdoc.unclosed_fence"] {
        assert!(codes.iter().any(|code| code == expected), "missing {expected} in {codes:?}");
    }
    assert!(json["diagnostics"][0]["line"].as_u64().unwrap() >= 1);
}
