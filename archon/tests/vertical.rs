//! Archon end to end over a real Universe: discovery, targets, toolchain,
//! path dependencies, plan construction, and execution through the compiler.
//!
//! No package here has a `project.toml`; the compiler is only ever given the
//! plan Archon builds.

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
                let program = canonical_universe_program().expect("canonical universe program");
                let built = build_full_universe_telosc(program, &ValidationLimits::default()).expect("build Universe");
                write_full_universe_telosc(&path, &built).expect("write Universe");
            }
            (directory, path)
        })
        .1
}

fn archon(args: &[&str]) -> u8 {
    archon::cli::execute(std::iter::once("archon").chain(args.iter().copied()).map(OsString::from))
}

fn path(path: &Path) -> &str {
    path.to_str().expect("utf-8 path")
}

fn write(root: &Path, relative: &str, text: &str) {
    let file = root.join(relative);
    std::fs::create_dir_all(file.parent().expect("parent")).expect("create directories");
    std::fs::write(file, text).expect("write file");
}

fn toolchain(root: &Path) -> PathBuf {
    let directory = root.join("toolchain");
    write(
        &directory,
        "toolchain.toml",
        &format!("id = \"test-toolchain\"\ncompatibility = \"test-compat\"\nuniverse = \"{}\"\n", path(universe_path())),
    );
    directory
}

const UTIL_KEY: &str = "class Key {\n  mut _n: Int\n\n  @constructor\n  call(_ n: Int) {\n    _n = n\n  }\n\n  value -> Int { _n }\n}\n\nexport Key\n";

fn standalone_app(root: &Path) -> PathBuf {
    write(
        root,
        "solo/Archon.toml",
        "[package]\nname = \"solo\"\nnamespace = \"solo\"\nversion = \"0.1.0\"\n\n[[bin]]\nname = \"solo\"\nentry = \"solo.main\"\n",
    );
    write(root, "solo/src/package.ph", "expose .main\n");
    write(root, "solo/src/main.ph", "System.print(\"solo ran\")\n");
    root.join("solo/Archon.toml")
}

fn app_with_path_dependency(root: &Path) -> PathBuf {
    write(
        root,
        "util/Archon.toml",
        "[package]\nname = \"util\"\nnamespace = \"util\"\nversion = \"0.2.0\"\n\n[lib]\nroot = \"util\"\n",
    );
    write(root, "util/src/package.ph", "expose .key\n");
    write(root, "util/src/key.ph", UTIL_KEY);
    write(
        root,
        "app/Archon.toml",
        "[package]\nname = \"app\"\nnamespace = \"app\"\nversion = \"0.1.0\"\n\n[[bin]]\nname = \"app\"\nentry = \"app.main\"\n\n[dependencies]\nutil = { path = \"../util\" }\n",
    );
    write(root, "app/src/package.ph", "expose .main\n");
    write(root, "app/src/main.ph", "from util.key import Key\n\nSystem.print(\"app \\(Key.call(3).value)\")\n");
    root.join("app/Archon.toml")
}

#[test]
fn a_package_without_dependencies_checks_builds_and_runs() {
    let scratch = tempfile::tempdir().expect("scratch");
    let manifest = standalone_app(scratch.path());
    let toolchain = toolchain(scratch.path());
    let common = ["--manifest-path", path(&manifest), "--toolchain", path(&toolchain)];
    for command in ["check", "build", "run"] {
        let mut args = vec![command];
        args.extend(common);
        assert_eq!(archon(&args), 0, "archon {command}");
    }
    let artifact = scratch.path().join("solo/target/archon/solo-0.1.0.telosc");
    assert!(artifact.is_file(), "build wrote its artifact below the manifest's target directory");
}

#[test]
fn a_path_dependency_is_built_first_and_imported_as_an_artifact() {
    let scratch = tempfile::tempdir().expect("scratch");
    let manifest = app_with_path_dependency(scratch.path());
    let toolchain = toolchain(scratch.path());
    let common = ["--manifest-path", path(&manifest), "--toolchain", path(&toolchain)];
    let mut run = vec!["run"];
    run.extend(common);
    assert_eq!(archon(&run), 0);
    assert!(scratch.path().join("app/target/archon/util-0.2.0.telosc").is_file(), "the dependency was frozen to its own artifact");
    assert!(scratch.path().join("app/target/archon/app-0.1.0.telosc").is_file());

    // Source is irrelevant to the second build of an unchanged graph's plan:
    // the dependency artifact is what the compiler imports.
    let mut check = vec!["check"];
    check.extend(common);
    assert_eq!(archon(&check), 0);
}

#[test]
fn resolution_and_selection_failures_stop_before_the_compiler() {
    let scratch = tempfile::tempdir().expect("scratch");
    let manifest = standalone_app(scratch.path());
    let toolchain = toolchain(scratch.path());

    // No toolchain selected: nothing is searched for.
    assert_eq!(archon(&["build", "--manifest-path", path(&manifest)]), 1);

    // A toolchain whose Universe is absent fails; it never rebuilds one.
    let empty = scratch.path().join("empty-toolchain");
    write(&empty, "toolchain.toml", "id = \"t\"\ncompatibility = \"c\"\nuniverse = \"missing.telosc\"\n");
    assert_eq!(archon(&["build", "--manifest-path", path(&manifest), "--toolchain", path(&empty)]), 1);

    // An unknown binary is an Archon error.
    assert_eq!(archon(&["run", "--manifest-path", path(&manifest), "--toolchain", path(&toolchain), "--bin", "ghost"]), 1);

    // A registry dependency is reported, not reinterpreted as a path.
    write(
        scratch.path(),
        "reg/Archon.toml",
        "[package]\nname = \"reg\"\nnamespace = \"reg\"\nversion = \"0.1.0\"\n\n[[bin]]\nname = \"reg\"\nentry = \"reg.main\"\n\n[dependencies]\nparse = \"^1.0\"\n",
    );
    let registry = scratch.path().join("reg/Archon.toml");
    assert_eq!(archon(&["check", "--manifest-path", path(&registry), "--toolchain", path(&toolchain)]), 1);

    // A missing explicit manifest never falls back to discovery.
    assert_eq!(archon(&["check", "--manifest-path", path(&scratch.path().join("nope/Archon.toml")), "--toolchain", path(&toolchain)]), 1);
}
